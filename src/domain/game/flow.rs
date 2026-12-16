use std::collections::{BTreeMap, BTreeSet, VecDeque};

use rand::{Rng, seq::IndexedRandom};

use super::{
    GameError,
    log::LogEntry,
    night::{NightProgress, NightStep},
    player::PlayerId,
    role::Role,
    state::{AfterShot, Death, DeathCause, Game, GameResult, Phase, PhaseKind, Seat, Winner},
};

pub const ROLE_REVEAL_SECS: u16 = 30;
pub const HUNTER_SHOT_SECS: u16 = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    NightFell {
        night: u16,
        step: NightStep,
    },
    NightStep(NightStep),
    LoversPaired,
    Dawn {
        deaths: Vec<PlayerId>,
    },
    HunterMustShoot {
        hunter: PlayerId,
    },
    HunterShot {
        hunter: PlayerId,
        target: Option<PlayerId>,
        deaths: Vec<PlayerId>,
    },
    DiscussionStarted,
    VoteStarted,
    Lynched {
        player: PlayerId,
        deaths: Vec<PlayerId>,
    },
    NoLynch,
    GameOver(GameResult),
}

pub(super) struct KillReport {
    pub(super) deaths: Vec<Death>,
    pub(super) hunter: Option<PlayerId>,
}

impl Game {
    pub fn phase_complete(&self) -> bool {
        match &self.phase {
            Phase::RoleReveal { ready } => self.seats.iter().all(|seat| ready.contains(&seat.id)),
            Phase::Night(_) => self.night_step_complete(),
            _ => false,
        }
    }

    pub fn votes(&self) -> Option<&BTreeMap<PlayerId, Option<PlayerId>>> {
        match &self.phase {
            Phase::Vote { votes } => Some(votes),
            _ => None,
        }
    }

    pub fn mark_ready(&mut self, player: PlayerId) -> Result<(), GameError> {
        if self.phase.kind() != PhaseKind::RoleReveal {
            return Err(GameError::InvalidPhase);
        }
        if self.seat(player).is_none() {
            return Err(GameError::NotYourTurn);
        }
        if let Phase::RoleReveal { ready } = &mut self.phase {
            ready.insert(player);
        }
        Ok(())
    }

    pub fn cast_vote(
        &mut self,
        voter: PlayerId,
        target: Option<PlayerId>,
    ) -> Result<(), GameError> {
        if self.phase.kind() != PhaseKind::Vote {
            return Err(GameError::InvalidPhase);
        }
        if !self.is_alive(voter) {
            return Err(GameError::NotYourTurn);
        }
        if let Some(target) = target {
            self.require_alive(target)?;
            if target == voter {
                return Err(GameError::TargetIsSelf);
            }
        }
        if let Phase::Vote { votes } = &mut self.phase {
            votes.insert(voter, target);
        }
        Ok(())
    }

    pub fn hunter_shoot(
        &mut self,
        player: PlayerId,
        target: PlayerId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Phase::HunterShot { hunter, then } = self.phase else {
            return Err(GameError::InvalidPhase);
        };
        if player != hunter {
            return Err(GameError::NotYourTurn);
        }
        self.require_alive(target)?;
        self.resolve_shot(hunter, Some(target), then, false)
    }

    pub fn end_game(&mut self) -> Result<Vec<GameEvent>, GameError> {
        if self.phase.kind() == PhaseKind::GameOver {
            return Err(GameError::InvalidPhase);
        }
        let result = GameResult {
            winner: None,
            winners: Vec::new(),
        };
        self.phase = Phase::GameOver(result.clone());
        Ok(vec![GameEvent::GameOver(result)])
    }

    pub fn advance<R>(&mut self, rng: &mut R) -> Result<Vec<GameEvent>, GameError>
    where
        R: Rng + ?Sized,
    {
        match &self.phase {
            Phase::RoleReveal { .. } => self.fall_night(),
            Phase::Night(night) => {
                let was_cupid = night.step() == NightStep::Cupid;
                let progress = self.advance_night(rng)?;
                let mut events = Vec::new();
                if was_cupid && self.lovers.is_some() {
                    events.push(GameEvent::LoversPaired);
                }
                events.push(match progress {
                    NightProgress::Step(step) => GameEvent::NightStep(step),
                    NightProgress::Dawn(outcome) => GameEvent::Dawn {
                        deaths: outcome.deaths.iter().map(|death| death.player).collect(),
                    },
                });
                Ok(events)
            }
            Phase::Dawn { pending_hunter, .. } => match *pending_hunter {
                Some(hunter) => {
                    self.phase = Phase::HunterShot {
                        hunter,
                        then: AfterShot::Discussion,
                    };
                    Ok(vec![GameEvent::HunterMustShoot { hunter }])
                }
                None => self.continue_after(AfterShot::Discussion),
            },
            Phase::HunterShot { hunter, then } => {
                let (hunter, then) = (*hunter, *then);
                let alive: Vec<PlayerId> = self.alive_ids().collect();
                let target = alive.choose(rng).copied();
                self.resolve_shot(hunter, target, then, true)
            }
            Phase::Discussion => {
                self.phase = Phase::Vote {
                    votes: BTreeMap::new(),
                };
                Ok(vec![GameEvent::VoteStarted])
            }
            Phase::Vote { votes } => {
                let votes = votes.clone();
                self.resolve_vote(votes)
            }
            Phase::GameOver(_) => Err(GameError::InvalidPhase),
        }
    }

    pub fn check_win(&self) -> Option<GameResult> {
        let alive: Vec<_> = self.seats.iter().filter(|seat| seat.alive).collect();
        if alive.is_empty() {
            return Some(GameResult {
                winner: None,
                winners: Vec::new(),
            });
        }

        if let Some(piper) = alive.iter().find(|seat| seat.role == Role::Piper)
            && alive.iter().all(|seat| seat.id == piper.id || seat.charmed)
        {
            return Some(self.result(Winner::Piper, |seat| seat.role == Role::Piper));
        }

        let cross = self.cross_faction_lovers();
        let in_cross = |id: PlayerId| cross.is_some_and(|pair| pair.contains(&id));

        if let Some(pair) = cross
            && alive.len() == 2
            && alive.iter().all(|seat| pair.contains(&seat.id))
        {
            return Some(self.result(Winner::Lovers, |seat| {
                pair.contains(&seat.id) || seat.role == Role::Cupid
            }));
        }

        let wolves = alive.iter().filter(|seat| seat.is_wolf()).count();
        let others = alive.len() - wolves;
        if wolves > 0 && wolves >= others {
            return Some(self.result(Winner::Werewolves, |seat| {
                seat.sides_with_wolves() && !in_cross(seat.id)
            }));
        }
        if wolves == 0 {
            return Some(self.result(Winner::Village, |seat| {
                !seat.sides_with_wolves()
                    && !matches!(seat.role, Role::Jester | Role::Piper)
                    && !in_cross(seat.id)
                    && !(cross.is_some() && seat.role == Role::Cupid)
            }));
        }
        None
    }

    pub(super) fn kill(&mut self, initial: Vec<Death>) -> KillReport {
        let mut queue: VecDeque<Death> = initial.into();
        let mut deaths = Vec::new();
        let mut hunter = None;
        while let Some(death) = queue.pop_front() {
            if !self.is_alive(death.player) {
                continue;
            }
            self.mark_dead(death.player);
            deaths.push(death);
            if self.role_of(death.player) == Some(Role::Hunter) && self.has_power(Role::Hunter) {
                hunter = Some(death.player);
            }
            if let Some(lover) = self.lover_of(death.player)
                && self.is_alive(lover)
            {
                queue.push_back(Death {
                    player: lover,
                    cause: DeathCause::Heartbreak,
                });
            }
        }
        KillReport { deaths, hunter }
    }

    fn fall_night(&mut self) -> Result<Vec<GameEvent>, GameError> {
        let step = self.begin_night()?;
        Ok(vec![GameEvent::NightFell {
            night: self.nights_started,
            step,
        }])
    }

    fn resolve_vote(
        &mut self,
        votes: BTreeMap<PlayerId, Option<PlayerId>>,
    ) -> Result<Vec<GameEvent>, GameError> {
        let lynched = tally(&votes);
        let day = self.nights_started;
        let Some(player) = lynched else {
            self.log.push(LogEntry::VoteResolved {
                day,
                votes,
                lynched: None,
                powers_lost: false,
                deaths: Vec::new(),
            });
            self.last_deaths.clear();
            let mut events = vec![GameEvent::NoLynch];
            events.extend(self.continue_after(AfterShot::Night)?);
            return Ok(events);
        };

        let elder_lynched = self.role_of(player) == Some(Role::Elder);
        if elder_lynched {
            self.powers_lost = true;
        }
        let report = self.kill(vec![Death {
            player,
            cause: DeathCause::Lynched,
        }]);
        self.log.push(LogEntry::VoteResolved {
            day,
            votes,
            lynched: Some(player),
            powers_lost: elder_lynched,
            deaths: report.deaths.clone(),
        });
        let deaths: Vec<PlayerId> = report.deaths.iter().map(|death| death.player).collect();
        self.last_deaths = deaths.clone();
        let mut events = vec![GameEvent::Lynched { player, deaths }];
        if self.role_of(player) == Some(Role::Jester) {
            let result = self.result(Winner::Jester, |seat| seat.id == player);
            self.phase = Phase::GameOver(result.clone());
            events.push(GameEvent::GameOver(result));
            return Ok(events);
        }
        events.extend(self.after_deaths(report.hunter, AfterShot::Night)?);
        Ok(events)
    }

    fn resolve_shot(
        &mut self,
        hunter: PlayerId,
        target: Option<PlayerId>,
        then: AfterShot,
        random: bool,
    ) -> Result<Vec<GameEvent>, GameError> {
        let report = match target {
            Some(player) => self.kill(vec![Death {
                player,
                cause: DeathCause::Shot,
            }]),
            None => KillReport {
                deaths: Vec::new(),
                hunter: None,
            },
        };
        self.log.push(LogEntry::HunterShot {
            hunter,
            target,
            random,
            deaths: report.deaths.clone(),
        });
        let deaths: Vec<PlayerId> = report.deaths.iter().map(|death| death.player).collect();
        self.last_deaths = deaths.clone();
        let mut events = vec![GameEvent::HunterShot {
            hunter,
            target,
            deaths,
        }];
        events.extend(self.after_deaths(report.hunter, then)?);
        Ok(events)
    }

    fn after_deaths(
        &mut self,
        hunter: Option<PlayerId>,
        then: AfterShot,
    ) -> Result<Vec<GameEvent>, GameError> {
        match hunter {
            Some(hunter) => {
                self.phase = Phase::HunterShot { hunter, then };
                Ok(vec![GameEvent::HunterMustShoot { hunter }])
            }
            None => self.continue_after(then),
        }
    }

    fn continue_after(&mut self, then: AfterShot) -> Result<Vec<GameEvent>, GameError> {
        if let Some(result) = self.check_win() {
            self.phase = Phase::GameOver(result.clone());
            return Ok(vec![GameEvent::GameOver(result)]);
        }
        match then {
            AfterShot::Discussion => {
                self.phase = Phase::Discussion;
                Ok(vec![GameEvent::DiscussionStarted])
            }
            AfterShot::Night => self.fall_night(),
        }
    }

    fn cross_faction_lovers(&self) -> Option<[PlayerId; 2]> {
        let [a, b] = self.lovers?;
        let (seat_a, seat_b) = (self.seat(a)?, self.seat(b)?);
        if seat_a.role.pairs_without_third_party() || seat_b.role.pairs_without_third_party() {
            return None;
        }
        (seat_a.is_wolf() != seat_b.is_wolf()).then_some([a, b])
    }

    fn result(&self, winner: Winner, wins: impl Fn(&Seat) -> bool) -> GameResult {
        GameResult {
            winner: Some(winner),
            winners: self
                .seats
                .iter()
                .filter(|seat| wins(seat))
                .map(|seat| seat.id)
                .collect(),
        }
    }
}

fn tally(votes: &BTreeMap<PlayerId, Option<PlayerId>>) -> Option<PlayerId> {
    let mut counts: BTreeMap<PlayerId, u32> = BTreeMap::new();
    for target in votes.values().flatten() {
        *counts.entry(*target).or_default() += 1;
    }
    let max = counts.values().copied().max()?;
    let leaders: BTreeSet<PlayerId> = counts
        .into_iter()
        .filter(|&(_, count)| count == max)
        .map(|(target, _)| target)
        .collect();
    match leaders.len() {
        1 => leaders.into_iter().next(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::domain::game::{night::NightAction, settings::RoomSettings, state::SeerResult};

    fn rng() -> StdRng {
        StdRng::seed_from_u64(11)
    }

    fn game(roles: &[Role]) -> (Game, Vec<PlayerId>) {
        Game::for_test(roles, RoomSettings::default())
    }

    fn start_vote(game: &mut Game) {
        game.phase = Phase::Vote {
            votes: BTreeMap::new(),
        };
    }

    fn vote_all(game: &mut Game, target: PlayerId) {
        let voters: Vec<PlayerId> = game.alive_ids().filter(|&id| id != target).collect();
        for voter in voters {
            game.cast_vote(voter, Some(target)).expect("phiếu hợp lệ");
        }
    }

    fn winner(events: &[GameEvent]) -> Option<&GameResult> {
        events.iter().find_map(|event| match event {
            GameEvent::GameOver(result) => Some(result),
            _ => None,
        })
    }

    const BASIC: [Role; 6] = [
        Role::Werewolf,
        Role::Werewolf,
        Role::Seer,
        Role::Hunter,
        Role::Villager,
        Role::Villager,
    ];

    #[test]
    fn role_reveal_waits_for_everyone_then_night_falls() {
        let players: Vec<PlayerId> = (0..5).map(|_| PlayerId::generate()).collect();
        let mut rng = rng();
        let mut game = Game::start(&players, RoomSettings::default(), &mut rng).expect("hợp lệ");
        assert_eq!(
            game.cast_vote(players[0], None),
            Err(GameError::InvalidPhase)
        );
        assert_eq!(
            game.mark_ready(PlayerId::generate()),
            Err(GameError::NotYourTurn)
        );
        for &player in &players[..4] {
            game.mark_ready(player).expect("hợp lệ");
        }
        assert!(!game.phase_complete());
        game.mark_ready(players[4]).expect("hợp lệ");
        assert!(game.phase_complete());

        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::NightFell {
                night: 1,
                step: NightStep::Guard
            }])
        );
        assert_eq!(game.mark_ready(players[0]), Err(GameError::InvalidPhase));
    }

    #[test]
    fn full_day_cycle() {
        let (mut game, ids) = game(&BASIC);
        let mut rng = rng();
        for wolf in [0, 1] {
            game.submit_night_action(ids[wolf], NightAction::WolfChoose { target: ids[4] })
                .expect("hợp lệ");
        }
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::NightStep(NightStep::Seer)])
        );
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::Dawn {
                deaths: vec![ids[4]]
            }])
        );
        assert_eq!(game.last_deaths(), [ids[4]]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::DiscussionStarted])
        );
        assert!(!game.phase_complete(), "thảo luận chỉ hết khi hết giờ");
        assert_eq!(game.advance(&mut rng), Ok(vec![GameEvent::VoteStarted]));

        vote_all(&mut game, ids[0]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                GameEvent::Lynched {
                    player: ids[0],
                    deaths: vec![ids[0]]
                },
                GameEvent::NightFell {
                    night: 2,
                    step: NightStep::Wolves
                }
            ])
        );
    }

    #[test]
    fn vote_rules() {
        let (mut game, ids) = game(&BASIC);
        game.mark_dead(ids[5]);
        start_vote(&mut game);
        assert!(!game.phase_complete(), "bỏ phiếu chỉ hết khi hết giờ");
        assert_eq!(
            game.cast_vote(ids[0], Some(ids[0])),
            Err(GameError::TargetIsSelf)
        );
        assert_eq!(
            game.cast_vote(ids[5], Some(ids[0])),
            Err(GameError::NotYourTurn)
        );
        assert_eq!(
            game.cast_vote(ids[0], Some(ids[5])),
            Err(GameError::TargetNotAlive)
        );

        game.cast_vote(ids[0], Some(ids[2])).expect("hợp lệ");
        game.cast_vote(ids[0], Some(ids[3]))
            .expect("được đổi phiếu");
        game.cast_vote(ids[1], None).expect("phiếu trắng");
        assert_eq!(
            game.votes().map(|votes| votes.get(&ids[0]).copied()),
            Some(Some(Some(ids[3])))
        );
        assert_eq!(tally(game.votes().expect("đang bỏ phiếu")), Some(ids[3]));
    }

    #[test]
    fn tie_or_no_votes_means_no_lynch() {
        let (mut game, ids) = game(&BASIC);
        let mut rng = rng();
        start_vote(&mut game);
        game.cast_vote(ids[0], Some(ids[2])).expect("hợp lệ");
        game.cast_vote(ids[2], Some(ids[0])).expect("hợp lệ");
        let events = game.advance(&mut rng).expect("hợp lệ");
        assert_eq!(events[0], GameEvent::NoLynch);
        assert!(game.alive_ids().count() == BASIC.len());

        start_vote(&mut game);
        game.cast_vote(ids[0], None).expect("hợp lệ");
        let events = game.advance(&mut rng).expect("hợp lệ");
        assert_eq!(events[0], GameEvent::NoLynch);
    }

    #[test]
    fn lover_dies_with_partner_and_dawn_lists_deaths_in_seat_order() {
        let roles = [
            Role::Werewolf,
            Role::Seer,
            Role::Cupid,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.submit_night_action(
            ids[2],
            NightAction::CupidPair {
                a: ids[1],
                b: ids[4],
            },
        )
        .expect("hợp lệ");
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                GameEvent::LoversPaired,
                GameEvent::NightStep(NightStep::Wolves)
            ])
        );
        game.submit_night_action(ids[0], NightAction::WolfChoose { target: ids[4] })
            .expect("hợp lệ");
        game.advance(&mut rng).expect("sang bước Tiên tri");
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::Dawn {
                deaths: vec![ids[1], ids[4]]
            }])
        );
    }

    #[test]
    fn log_records_lovers_night_actions_and_death_causes() {
        let roles = [
            Role::Werewolf,
            Role::Seer,
            Role::Cupid,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.submit_night_action(
            ids[2],
            NightAction::CupidPair {
                a: ids[1],
                b: ids[4],
            },
        )
        .expect("hợp lệ");
        game.advance(&mut rng).expect("sang bước Sói");
        game.submit_night_action(ids[0], NightAction::WolfChoose { target: ids[4] })
            .expect("hợp lệ");
        game.advance(&mut rng).expect("sang bước Tiên tri");
        game.submit_night_action(ids[1], NightAction::SeerCheck { target: ids[0] })
            .expect("hợp lệ");
        game.advance(&mut rng).expect("trời sáng");

        assert_eq!(
            game.take_log(),
            [
                LogEntry::LoversPaired {
                    lovers: [ids[1], ids[4]],
                    random: false,
                },
                LogEntry::NightResolved {
                    night: 1,
                    guard_target: None,
                    wolf_choices: BTreeMap::from([(ids[0], ids[4])]),
                    bitten: Some(ids[4]),
                    witch_saved: false,
                    witch_poison: None,
                    seer_check: Some(SeerResult {
                        target: ids[0],
                        alignment: Role::Werewolf.alignment(),
                    }),
                    turned: None,
                    elder_survived: None,
                    bear_growl: false,
                    charmed: Vec::new(),
                    suspicions: BTreeMap::new(),
                    deaths: vec![
                        Death {
                            player: ids[1],
                            cause: DeathCause::Heartbreak,
                        },
                        Death {
                            player: ids[4],
                            cause: DeathCause::Bitten,
                        },
                    ],
                },
            ]
        );
        assert!(game.take_log().is_empty(), "đã lấy thì không còn");
    }

    #[test]
    fn log_records_votes_and_random_hunter_shot() {
        let (mut game, ids) = game(&BASIC);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[3]);
        let votes = game.votes().expect("đang bỏ phiếu").clone();
        game.advance(&mut rng).expect("treo Thợ săn");
        let events = game.advance(&mut rng).expect("hết giờ, máy bắn thay");
        let Some(GameEvent::HunterShot {
            target: Some(target),
            ..
        }) = events.first()
        else {
            panic!("phải có phát bắn: {events:?}");
        };

        assert_eq!(
            game.take_log(),
            [
                LogEntry::VoteResolved {
                    day: 1,
                    votes,
                    lynched: Some(ids[3]),
                    powers_lost: false,
                    deaths: vec![Death {
                        player: ids[3],
                        cause: DeathCause::Lynched,
                    }],
                },
                LogEntry::HunterShot {
                    hunter: ids[3],
                    target: Some(*target),
                    random: true,
                    deaths: vec![Death {
                        player: *target,
                        cause: DeathCause::Shot,
                    }],
                },
            ]
        );
    }

    #[test]
    fn hunter_killed_at_night_shoots_after_dawn() {
        let (mut game, ids) = game(&BASIC);
        let mut rng = rng();
        for wolf in [0, 1] {
            game.submit_night_action(ids[wolf], NightAction::WolfChoose { target: ids[3] })
                .expect("hợp lệ");
        }
        game.advance(&mut rng).expect("bước Tiên tri");
        game.advance(&mut rng).expect("trời sáng");
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::HunterMustShoot { hunter: ids[3] }])
        );
        assert_eq!(
            game.hunter_shoot(ids[2], ids[0]),
            Err(GameError::NotYourTurn)
        );
        assert_eq!(
            game.hunter_shoot(ids[3], ids[3]),
            Err(GameError::TargetNotAlive)
        );
        assert_eq!(
            game.hunter_shoot(ids[3], ids[0]),
            Ok(vec![
                GameEvent::HunterShot {
                    hunter: ids[3],
                    target: Some(ids[0]),
                    deaths: vec![ids[0]]
                },
                GameEvent::DiscussionStarted
            ])
        );
        assert_eq!(game.last_deaths(), [ids[0]]);
    }

    #[test]
    fn hunter_timeout_shoots_random_alive_player() {
        for seed in 0..10 {
            let (mut game, ids) = game(&BASIC);
            let mut rng = StdRng::seed_from_u64(seed);
            start_vote(&mut game);
            vote_all(&mut game, ids[3]);
            let events = game.advance(&mut rng).expect("hợp lệ");
            assert_eq!(
                events.last(),
                Some(&GameEvent::HunterMustShoot { hunter: ids[3] })
            );

            let events = game.advance(&mut rng).expect("hết giờ");
            let Some(GameEvent::HunterShot {
                target: Some(target),
                ..
            }) = events.first()
            else {
                panic!("phải có phát bắn: {events:?}");
            };
            assert_ne!(*target, ids[3]);
            assert!(!game.is_alive(*target));
            assert!(matches!(
                events.last(),
                Some(GameEvent::NightFell { .. } | GameEvent::GameOver(_))
            ));
        }
    }

    #[test]
    fn village_wins_when_no_wolf_left_and_dead_members_win_too() {
        let roles = [
            Role::Werewolf,
            Role::Seer,
            Role::Villager,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.mark_dead(ids[4]);
        start_vote(&mut game);
        vote_all(&mut game, ids[0]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        let result = winner(&events).expect("ván kết thúc");
        assert_eq!(result.winner, Some(Winner::Village));
        assert_eq!(result.winners, ids[1..].to_vec());
        assert_eq!(game.phase().kind(), PhaseKind::GameOver);
        assert_eq!(game.advance(&mut rng), Err(GameError::InvalidPhase));
    }

    #[test]
    fn wolves_win_when_they_match_the_others() {
        let (mut game, ids) = game(&BASIC);
        let mut rng = rng();
        game.mark_dead(ids[5]);
        start_vote(&mut game);
        vote_all(&mut game, ids[2]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        let result = winner(&events).expect("2 Sói, 2 người khác");
        assert_eq!(result.winner, Some(Winner::Werewolves));
        assert_eq!(result.winners, [ids[0], ids[1]]);
    }

    #[test]
    fn cross_faction_lovers_win_as_last_two_with_dead_cupid() {
        let roles = [
            Role::Werewolf,
            Role::Cupid,
            Role::Villager,
            Role::Villager,
            Role::Seer,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.lovers = Some([ids[0], ids[2]]);
        game.mark_dead(ids[1]);
        game.mark_dead(ids[3]);
        start_vote(&mut game);
        vote_all(&mut game, ids[4]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        let result = winner(&events).expect("chỉ còn cặp đôi");
        assert_eq!(
            result.winner,
            Some(Winner::Lovers),
            "ưu tiên Cặp đôi hơn Sói"
        );
        assert_eq!(result.winners, [ids[0], ids[1], ids[2]]);
    }

    #[test]
    fn cross_faction_lovers_and_cupid_lose_when_village_wins() {
        let roles = [
            Role::Werewolf,
            Role::Cupid,
            Role::Villager,
            Role::Villager,
            Role::Seer,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.lovers = Some([ids[0], ids[2]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[0]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        assert_eq!(
            events[0],
            GameEvent::Lynched {
                player: ids[0],
                deaths: vec![ids[0], ids[2]]
            }
        );
        let result = winner(&events).expect("hết Sói");
        assert_eq!(result.winner, Some(Winner::Village));
        assert_eq!(result.winners, [ids[3], ids[4]]);
    }

    #[test]
    fn same_faction_lovers_and_cupid_win_with_village() {
        let roles = [
            Role::Werewolf,
            Role::Cupid,
            Role::Villager,
            Role::Villager,
            Role::Seer,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.lovers = Some([ids[2], ids[3]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[0]);
        let result = winner(&game.advance(&mut rng).expect("hợp lệ"))
            .cloned()
            .expect("hết Sói");
        assert_eq!(result.winner, Some(Winner::Village));
        assert_eq!(result.winners, ids[1..].to_vec());
    }

    #[test]
    fn everyone_dying_at_once_is_a_draw() {
        let roles = [
            Role::Werewolf,
            Role::Hunter,
            Role::Villager,
            Role::Villager,
            Role::Seer,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.lovers = Some([ids[0], ids[2]]);
        game.mark_dead(ids[3]);
        game.mark_dead(ids[4]);
        start_vote(&mut game);
        game.cast_vote(ids[0], Some(ids[1])).expect("hợp lệ");
        game.cast_vote(ids[2], Some(ids[1])).expect("hợp lệ");
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                GameEvent::Lynched {
                    player: ids[1],
                    deaths: vec![ids[1]]
                },
                GameEvent::HunterMustShoot { hunter: ids[1] }
            ]),
            "chưa kiểm tra thắng trước khi Thợ săn bắn"
        );
        assert_eq!(
            game.hunter_shoot(ids[1], ids[0]),
            Ok(vec![
                GameEvent::HunterShot {
                    hunter: ids[1],
                    target: Some(ids[0]),
                    deaths: vec![ids[0], ids[2]]
                },
                GameEvent::GameOver(GameResult {
                    winner: None,
                    winners: Vec::new()
                })
            ])
        );
    }

    #[test]
    fn end_game_stops_with_no_winner() {
        let (mut game, _) = game(&BASIC);
        let mut rng = rng();
        assert_eq!(
            game.end_game(),
            Ok(vec![GameEvent::GameOver(GameResult {
                winner: None,
                winners: Vec::new()
            })])
        );
        assert_eq!(game.end_game(), Err(GameError::InvalidPhase));
        assert_eq!(game.advance(&mut rng), Err(GameError::InvalidPhase));
    }

    #[test]
    fn turned_half_wolf_counts_as_a_wolf_for_winning() {
        let roles = [
            Role::Werewolf,
            Role::HalfWolf,
            Role::Seer,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = game(&roles);
        game.mark_dead(ids[4]);
        assert_eq!(game.check_win(), None, "Bán sói chưa hóa thuộc phe Dân");

        game.turn_into_wolf(ids[1]);
        let result = game.check_win().expect("2 Sói, 2 người khác");
        assert_eq!(result.winner, Some(Winner::Werewolves));
        assert_eq!(result.winners, [ids[0], ids[1]]);
    }

    #[test]
    fn unturned_half_wolf_wins_with_the_village() {
        let roles = [
            Role::Werewolf,
            Role::HalfWolf,
            Role::Seer,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = game(&roles);
        game.mark_dead(ids[0]);
        let result = game.check_win().expect("hết Sói");
        assert_eq!(result.winner, Some(Winner::Village));
        assert_eq!(result.winners, [ids[1], ids[2], ids[3], ids[4]]);
    }

    #[test]
    fn lovers_become_cross_faction_when_half_wolf_turns() {
        let roles = [
            Role::Werewolf,
            Role::HalfWolf,
            Role::Cupid,
            Role::Villager,
            Role::Seer,
        ];
        let (mut game, ids) = game(&roles);
        game.lovers = Some([ids[1], ids[3]]);
        assert_eq!(game.cross_faction_lovers(), None, "lúc ghép cùng phe Dân");
        game.turn_into_wolf(ids[1]);
        assert_eq!(game.cross_faction_lovers(), Some([ids[1], ids[3]]));

        game.mark_dead(ids[0]);
        game.mark_dead(ids[2]);
        game.mark_dead(ids[4]);
        let result = game.check_win().expect("chỉ còn cặp đôi");
        assert_eq!(result.winner, Some(Winner::Lovers));
        assert_eq!(result.winners, [ids[1], ids[2], ids[3]]);
    }

    const WITH_JESTER: [Role; 6] = [
        Role::Werewolf,
        Role::Jester,
        Role::Hunter,
        Role::Cupid,
        Role::Villager,
        Role::Villager,
    ];

    #[test]
    fn lynched_jester_wins_alone_and_ends_the_game() {
        let (mut game, ids) = game(&WITH_JESTER);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[1]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                GameEvent::Lynched {
                    player: ids[1],
                    deaths: vec![ids[1]]
                },
                GameEvent::GameOver(GameResult {
                    winner: Some(Winner::Jester),
                    winners: vec![ids[1]]
                })
            ])
        );
        assert_eq!(game.phase().kind(), PhaseKind::GameOver);
        assert!(matches!(
            game.take_log().as_slice(),
            [LogEntry::VoteResolved { lynched: Some(player), .. }] if *player == ids[1]
        ));
    }

    #[test]
    fn lynched_jester_wins_without_lover_and_skips_the_hunter_shot() {
        let (mut game, ids) = game(&WITH_JESTER);
        let mut rng = rng();
        game.lovers = Some([ids[1], ids[2]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[1]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                GameEvent::Lynched {
                    player: ids[1],
                    deaths: vec![ids[1], ids[2]]
                },
                GameEvent::GameOver(GameResult {
                    winner: Some(Winner::Jester),
                    winners: vec![ids[1]]
                })
            ])
        );
    }

    #[test]
    fn lynched_jester_beats_every_other_win_condition() {
        let (mut game, ids) = game(&WITH_JESTER);
        let mut rng = rng();
        game.lovers = Some([ids[0], ids[1]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[1]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        let result = winner(&events).expect("ván kết thúc");
        assert!(!game.is_alive(ids[0]), "Sói chết theo nên làng hết Sói");
        assert_eq!(result.winner, Some(Winner::Jester));
        assert_eq!(result.winners, [ids[1]]);
    }

    #[test]
    fn jester_dying_with_a_lynched_lover_does_not_win() {
        let (mut game, ids) = game(&WITH_JESTER);
        let mut rng = rng();
        game.lovers = Some([ids[1], ids[4]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[4]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        assert!(!game.is_alive(ids[1]));
        assert_eq!(winner(&events), None);
        assert!(matches!(
            events.last(),
            Some(GameEvent::NightFell { night: 2, .. })
        ));
    }

    #[test]
    fn jester_shot_by_the_hunter_does_not_win() {
        let (mut game, ids) = game(&WITH_JESTER);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[2]);
        game.advance(&mut rng).expect("treo Thợ săn");
        let events = game.hunter_shoot(ids[2], ids[1]).expect("bắn Gã hề");
        assert!(!game.is_alive(ids[1]));
        assert_eq!(winner(&events), None);
    }

    #[test]
    fn bitten_jester_dies_without_winning() {
        let (mut game, ids) = game(&WITH_JESTER);
        let mut rng = rng();
        game.submit_night_action(
            ids[3],
            NightAction::CupidPair {
                a: ids[4],
                b: ids[5],
            },
        )
        .expect("hợp lệ");
        game.advance(&mut rng).expect("sang bước Sói");
        game.submit_night_action(ids[0], NightAction::WolfChoose { target: ids[1] })
            .expect("hợp lệ");
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::Dawn {
                deaths: vec![ids[1]]
            }])
        );
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::DiscussionStarted])
        );
    }

    #[test]
    fn jester_loses_when_the_village_wins() {
        let (mut game, ids) = game(&WITH_JESTER);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[0]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        let result = winner(&events).expect("hết Sói");
        assert!(game.is_alive(ids[1]));
        assert_eq!(result.winner, Some(Winner::Village));
        assert_eq!(result.winners, ids[2..].to_vec());
    }

    #[test]
    fn jester_counts_as_a_non_wolf_for_the_wolves_win() {
        let (mut game, ids) = game(&WITH_JESTER);
        for &dead in &ids[2..5] {
            game.mark_dead(dead);
        }
        assert_eq!(game.check_win(), None, "1 Sói, 2 người khác");
        game.mark_dead(ids[5]);
        let result = game.check_win().expect("1 Sói, 1 Gã hề");
        assert_eq!(result.winner, Some(Winner::Werewolves));
        assert_eq!(result.winners, [ids[0]]);
    }

    const WITH_TRAITOR: [Role; 6] = [
        Role::Werewolf,
        Role::Traitor,
        Role::Cupid,
        Role::Seer,
        Role::Villager,
        Role::Villager,
    ];

    #[test]
    fn traitor_counts_with_the_others_and_wins_with_the_wolves() {
        let (mut game, ids) = game(&WITH_TRAITOR);
        for &dead in &ids[2..5] {
            game.mark_dead(dead);
        }
        assert_eq!(game.check_win(), None, "1 Sói với Kẻ phản bội và 1 Dân");
        game.mark_dead(ids[5]);
        let result = game.check_win().expect("1 Sói, 1 Kẻ phản bội");
        assert_eq!(result.winner, Some(Winner::Werewolves));
        assert_eq!(result.winners, [ids[0], ids[1]]);
    }

    #[test]
    fn dead_traitor_still_wins_with_the_wolves() {
        let (mut game, ids) = game(&WITH_TRAITOR);
        let mut rng = rng();
        game.mark_dead(ids[1]);
        game.mark_dead(ids[2]);
        game.mark_dead(ids[4]);
        start_vote(&mut game);
        vote_all(&mut game, ids[3]);
        let result = winner(&game.advance(&mut rng).expect("hợp lệ"))
            .cloned()
            .expect("1 Sói, 1 Dân");
        assert_eq!(result.winner, Some(Winner::Werewolves));
        assert_eq!(result.winners, [ids[0], ids[1]]);
    }

    #[test]
    fn living_traitor_loses_when_the_wolves_are_gone() {
        let (mut game, ids) = game(&WITH_TRAITOR);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[0]);
        let result = winner(&game.advance(&mut rng).expect("hợp lệ"))
            .cloned()
            .expect("hết Sói");
        assert!(game.is_alive(ids[1]));
        assert_eq!(result.winner, Some(Winner::Village));
        assert_eq!(result.winners, ids[2..].to_vec());
    }

    #[test]
    fn traitor_paired_with_a_wolf_wins_with_the_pack() {
        let (mut game, ids) = game(&WITH_TRAITOR);
        game.lovers = Some([ids[0], ids[1]]);
        assert_eq!(game.cross_faction_lovers(), None);
        for &dead in &ids[2..] {
            game.mark_dead(dead);
        }
        let result = game.check_win().expect("chỉ còn cặp Sói và Kẻ phản bội");
        assert_eq!(result.winner, Some(Winner::Werewolves));
        assert_eq!(result.winners, [ids[0], ids[1]]);
    }

    #[test]
    fn traitor_paired_with_a_villager_never_forms_a_cross_faction_couple() {
        let (mut game, ids) = game(&WITH_TRAITOR);
        game.lovers = Some([ids[1], ids[4]]);
        assert_eq!(game.cross_faction_lovers(), None);

        game.mark_dead(ids[0]);
        game.mark_dead(ids[2]);
        game.mark_dead(ids[3]);
        game.mark_dead(ids[5]);
        let result = game.check_win().expect("chỉ còn cặp đôi, hết Sói");
        assert_eq!(result.winner, Some(Winner::Village), "không phải Cặp đôi");
        assert_eq!(
            result.winners,
            [ids[2], ids[3], ids[4], ids[5]],
            "Dân trong cặp và Cupid thắng cùng làng, Kẻ phản bội thua"
        );
    }

    #[test]
    fn traitor_and_villager_lovers_split_when_the_wolves_win() {
        let (mut game, ids) = game(&WITH_TRAITOR);
        game.lovers = Some([ids[1], ids[4]]);
        for &dead in &ids[1..5] {
            game.mark_dead(dead);
        }
        let result = game.check_win().expect("1 Sói, 1 Dân");
        assert_eq!(result.winner, Some(Winner::Werewolves));
        assert_eq!(
            result.winners,
            [ids[0], ids[1]],
            "người yêu là Dân thì thua"
        );
    }

    const WITH_ELDER: [Role; 7] = [
        Role::Werewolf,
        Role::Elder,
        Role::Hunter,
        Role::Seer,
        Role::BearTamer,
        Role::Villager,
        Role::Villager,
    ];
    const ELDER: usize = 1;
    const HUNTER: usize = 2;

    fn vote_log(game: &mut Game) -> bool {
        game.take_log()
            .into_iter()
            .rev()
            .find_map(|entry| match entry {
                LogEntry::VoteResolved { powers_lost, .. } => Some(powers_lost),
                _ => None,
            })
            .expect("có bản ghi bỏ phiếu")
    }

    #[test]
    fn lynching_the_elder_strips_village_powers_for_the_rest_of_the_game() {
        let (mut game, ids) = game(&WITH_ELDER);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[ELDER]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        assert!(matches!(
            events.as_slice(),
            [GameEvent::Lynched { .. }, GameEvent::NightFell { .. }]
        ));
        assert!(game.powers_lost());
        assert!(vote_log(&mut game));
        for role in [
            Role::Seer,
            Role::Guard,
            Role::Witch,
            Role::Hunter,
            Role::BearTamer,
        ] {
            assert!(!game.has_power(role), "{role:?}");
        }
        for role in [Role::Werewolf, Role::Cupid, Role::HalfWolf, Role::Traitor] {
            assert!(game.has_power(role), "{role:?}");
        }

        start_vote(&mut game);
        vote_all(&mut game, ids[HUNTER]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, GameEvent::HunterMustShoot { .. })),
            "Thợ săn mất năng lực thì không bắn: {events:?}"
        );
        assert!(game.powers_lost(), "mất tới hết ván");
        assert!(!vote_log(&mut game), "chỉ lần treo Già làng mới ghi");
    }

    #[test]
    fn hunter_lover_dying_with_the_lynched_elder_cannot_shoot() {
        let (mut game, ids) = game(&WITH_ELDER);
        let mut rng = rng();
        game.lovers = Some([ids[ELDER], ids[HUNTER]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[ELDER]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                GameEvent::Lynched {
                    player: ids[ELDER],
                    deaths: vec![ids[ELDER], ids[HUNTER]]
                },
                GameEvent::NightFell {
                    night: 2,
                    step: NightStep::Wolves
                }
            ])
        );
    }

    #[test]
    fn elder_dying_with_a_lynched_lover_brings_no_penalty() {
        let (mut game, ids) = game(&WITH_ELDER);
        let mut rng = rng();
        game.lovers = Some([ids[ELDER], ids[5]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[5]);
        game.advance(&mut rng).expect("hợp lệ");
        assert!(!game.is_alive(ids[ELDER]));
        assert!(!game.powers_lost());
        assert!(!vote_log(&mut game));
    }

    #[test]
    fn elder_shot_by_the_hunter_brings_no_penalty() {
        let (mut game, ids) = game(&WITH_ELDER);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[HUNTER]);
        game.advance(&mut rng).expect("treo Thợ săn");
        game.hunter_shoot(ids[HUNTER], ids[ELDER])
            .expect("bắn Già làng");
        assert!(!game.is_alive(ids[ELDER]));
        assert!(!game.powers_lost());
    }

    #[test]
    fn bear_growl_is_decided_before_the_hunter_shoots() {
        let roles = [
            Role::Hunter,
            Role::BearTamer,
            Role::Werewolf,
            Role::Seer,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = game(&roles);
        let mut rng = rng();
        game.submit_night_action(ids[2], NightAction::WolfChoose { target: ids[0] })
            .expect("hợp lệ");
        game.advance(&mut rng).expect("bước Tiên tri");
        game.advance(&mut rng).expect("trời sáng");
        assert!(game.bear_growl());
        game.advance(&mut rng).expect("Thợ săn tới lượt");
        let events = game.hunter_shoot(ids[0], ids[2]).expect("bắn Sói");
        assert_eq!(
            winner(&events).map(|result| result.winner),
            Some(Some(Winner::Village))
        );
        assert!(game.bear_growl(), "không tính lại sau phát bắn");
    }

    const WITH_PIPER: [Role; 6] = [
        Role::Piper,
        Role::Werewolf,
        Role::Jester,
        Role::Seer,
        Role::Villager,
        Role::Villager,
    ];

    fn piper_table(roles: &[Role], charmed: &[usize], dead: &[usize]) -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = game(roles);
        for &index in charmed {
            game.seats[index].charmed = true;
        }
        for &index in dead {
            game.mark_dead(ids[index]);
        }
        (game, ids)
    }

    fn piper_alone(ids: &[PlayerId]) -> Option<GameResult> {
        Some(GameResult {
            winner: Some(Winner::Piper),
            winners: vec![ids[0]],
        })
    }

    #[test]
    fn piper_wins_alone_once_every_other_living_player_is_charmed() {
        let (game, ids) = piper_table(&WITH_PIPER, &[1, 2, 3, 4, 5], &[]);
        assert_eq!(game.check_win(), piper_alone(&ids));
        let (game, _) = piper_table(&WITH_PIPER, &[1, 2, 3, 4], &[]);
        assert_eq!(game.check_win(), None, "còn một người chưa bị mê hoặc");
        let (game, ids) = piper_table(&WITH_PIPER, &[1, 2, 3, 4], &[5]);
        assert_eq!(game.check_win(), piper_alone(&ids), "người chết không tính");
        let (game, ids) = piper_table(&WITH_PIPER, &[], &[1, 2, 3, 4, 5]);
        assert_eq!(game.check_win(), piper_alone(&ids), "chỉ còn một mình");
    }

    #[test]
    fn lynching_the_last_uncharmed_player_hands_the_win_to_the_piper() {
        let (mut game, ids) = piper_table(&WITH_PIPER, &[1, 2, 3, 4], &[]);
        start_vote(&mut game);
        vote_all(&mut game, ids[5]);
        let events = game.advance(&mut rng()).expect("hợp lệ");
        assert_eq!(winner(&events).cloned(), piper_alone(&ids));
    }

    #[test]
    fn charming_the_last_players_wins_after_dawn() {
        let (mut game, ids) = piper_table(&WITH_PIPER, &[1, 2, 3], &[]);
        let mut rng = rng();
        while game.night().is_some_and(|n| n.step() != NightStep::Piper) {
            game.advance(&mut rng).expect("hợp lệ");
        }
        game.submit_night_action(
            ids[0],
            NightAction::PiperCharm {
                first: ids[4],
                second: Some(ids[5]),
            },
        )
        .expect("hợp lệ");
        let events = game.advance(&mut rng).expect("trời sáng");
        assert_eq!(events, [GameEvent::Dawn { deaths: Vec::new() }]);
        let events = game.advance(&mut rng).expect("hết pha sáng");
        assert_eq!(winner(&events).cloned(), piper_alone(&ids));
    }

    #[test]
    fn dead_piper_never_wins() {
        let (game, _) = piper_table(&WITH_PIPER, &[1, 2, 3, 4, 5], &[0]);
        assert_eq!(game.check_win(), None);
    }

    #[test]
    fn piper_beats_wolves_and_village_but_not_the_lynched_jester() {
        let (game, ids) = piper_table(&WITH_PIPER, &[1], &[2, 3, 4, 5]);
        assert_eq!(game.check_win(), piper_alone(&ids), "Sói cũng đủ điều kiện");
        let (game, ids) = piper_table(&WITH_PIPER, &[3, 4], &[1, 2, 5]);
        assert_eq!(game.check_win(), piper_alone(&ids), "Dân cũng đủ điều kiện");

        let (mut game, ids) = piper_table(&WITH_PIPER, &[1, 3, 4, 5], &[]);
        start_vote(&mut game);
        vote_all(&mut game, ids[2]);
        let events = game.advance(&mut rng()).expect("hợp lệ");
        assert_eq!(
            winner(&events).map(|result| result.winner),
            Some(Some(Winner::Jester))
        );
    }

    #[test]
    fn unfinished_piper_loses_to_the_village_and_counts_against_the_wolves() {
        let (game, ids) = piper_table(&WITH_PIPER, &[3], &[1]);
        assert_eq!(
            game.check_win(),
            Some(GameResult {
                winner: Some(Winner::Village),
                winners: vec![ids[3], ids[4], ids[5]],
            })
        );
        let (game, ids) = piper_table(&WITH_PIPER, &[], &[2, 3, 4, 5]);
        assert_eq!(
            game.check_win(),
            Some(GameResult {
                winner: Some(Winner::Werewolves),
                winners: vec![ids[1]],
            })
        );
    }

    #[test]
    fn piper_lovers_stay_on_their_own_sides() {
        for partner in [1, 3] {
            let (mut game, ids) = piper_table(&WITH_PIPER, &[1, 2, 3, 4, 5], &[]);
            game.lovers = Some([ids[0], ids[partner]]);
            assert_eq!(game.cross_faction_lovers(), None);
            assert_eq!(game.check_win(), piper_alone(&ids));
        }
        let (mut game, ids) = piper_table(&WITH_PIPER, &[], &[2, 3, 4, 5]);
        game.lovers = Some([ids[0], ids[1]]);
        assert_eq!(
            game.check_win().map(|result| result.winner),
            Some(Some(Winner::Werewolves)),
            "chỉ còn cặp đôi Sói và Kẻ thổi sáo thì Sói thắng"
        );
    }
}
