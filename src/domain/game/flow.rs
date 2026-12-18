use std::collections::{BTreeMap, BTreeSet, VecDeque};

use rand::Rng;

use super::{
    GameError,
    log::LogEntry,
    night::{NightProgress, NightStep},
    player::PlayerId,
    role::Role,
    state::{Death, DeathCause, Game, GameResult, Phase, PhaseKind, Seat, Winner},
};

pub const ROLE_REVEAL_SECS: u16 = 30;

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
    DiscussionStarted,
    VoteStarted,
    HolyWater {
        deaths: Vec<Death>,
    },
    Lynched {
        player: PlayerId,
        deaths: Vec<Death>,
    },
    NoLynch,
    GameOver(GameResult),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexPrompt {
    pub targets: Vec<PlayerId>,
    pub submitted: bool,
}

pub(super) struct KillReport {
    pub(super) deaths: Vec<Death>,
    pub(super) shield_used: bool,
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

    pub fn hex_prompt(&self, player: PlayerId) -> Option<HexPrompt> {
        if self.phase.kind() != PhaseKind::Discussion {
            return None;
        }
        self.seat(player)
            .filter(|seat| seat.alive && seat.role == Role::WolfShaman)?;
        Some(HexPrompt {
            targets: self.alive_ids().filter(|&id| !self.is_wolf(id)).collect(),
            submitted: self.hexed.is_some(),
        })
    }

    pub fn hex(&mut self, player: PlayerId, target: PlayerId) -> Result<(), GameError> {
        if self.phase.kind() != PhaseKind::Discussion {
            return Err(GameError::InvalidPhase);
        }
        let prompt = self.hex_prompt(player).ok_or(GameError::NotYourTurn)?;
        if prompt.submitted {
            return Err(GameError::AlreadySubmitted);
        }
        self.require_alive(target)?;
        if self.is_wolf(target) {
            return Err(GameError::HexTargetIsWolf);
        }
        self.hexed = Some(target);
        Ok(())
    }

    pub fn splash_targets(&self, player: PlayerId) -> Option<Vec<PlayerId>> {
        if self.phase.kind() != PhaseKind::Discussion
            || !self.is_armed_priest(player)
            || self.holy_water_target.is_some()
        {
            return None;
        }
        Some(self.alive_ids().filter(|&id| id != player).collect())
    }

    pub fn splash(
        &mut self,
        player: PlayerId,
        target: PlayerId,
    ) -> Result<Vec<GameEvent>, GameError> {
        if self.phase.kind() != PhaseKind::Discussion {
            return Err(GameError::InvalidPhase);
        }
        if !self.is_armed_priest(player) {
            return Err(GameError::NotYourTurn);
        }
        if self.holy_water_target.is_some() {
            return Err(GameError::AlreadySubmitted);
        }
        self.require_alive(target)?;
        if target == player {
            return Err(GameError::TargetIsSelf);
        }

        self.holy_water_target = Some(target);
        let victim = if self.is_wolf(target) { target } else { player };
        let deaths = self
            .kill(
                vec![Death {
                    player: victim,
                    cause: DeathCause::HolyWater,
                }],
                None,
            )
            .deaths;
        self.holy_water_deaths = deaths.iter().map(|death| death.player).collect();
        self.log.push(LogEntry::HolyWater {
            day: self.nights_started,
            priest: player,
            target,
            deaths: deaths.clone(),
        });
        let mut events = vec![GameEvent::HolyWater { deaths }];
        events.extend(self.finish_if_won());
        Ok(events)
    }

    fn is_armed_priest(&self, player: PlayerId) -> bool {
        self.seat(player)
            .is_some_and(|seat| seat.alive && seat.role == Role::Priest)
            && self.has_power(Role::Priest)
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
            Phase::Dawn { .. } => {
                if let Some(game_over) = self.finish_if_won() {
                    return Ok(vec![game_over]);
                }
                self.phase = Phase::Discussion;
                Ok(vec![GameEvent::DiscussionStarted])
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
            let headhunter_joined = self
                .headhunter
                .is_some_and(|contract| contract.joined_village);
            return Some(self.result(Winner::Village, |seat| {
                !seat.sides_with_wolves()
                    && (seat.role.starts_in_village()
                        || (seat.role == Role::Headhunter && headhunter_joined))
                    && !in_cross(seat.id)
                    && !(cross.is_some() && seat.role == Role::Cupid)
            }));
        }
        None
    }

    pub(super) fn kill(&mut self, initial: Vec<Death>, shield: Option<PlayerId>) -> KillReport {
        let mut queue: VecDeque<Death> = initial.into();
        let mut deaths = Vec::new();
        let mut shield_used = false;
        while let Some(death) = queue.pop_front() {
            if !self.is_alive(death.player) {
                continue;
            }
            self.mark_dead(death.player);
            deaths.push(death);
            if let Some(contract) = &mut self.headhunter
                && contract.target == death.player
                && death.cause != DeathCause::Lynched
            {
                contract.joined_village = true;
            }
            if self.role_of(death.player) == Some(Role::Hunter)
                && let Some(target) = self.hunter_target()
            {
                if shield == Some(target) {
                    shield_used = true;
                } else {
                    queue.push_back(Death {
                        player: target,
                        cause: DeathCause::Shot,
                    });
                }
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
        KillReport {
            deaths,
            shield_used,
        }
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
            events.extend(self.finish_or_fall_night()?);
            return Ok(events);
        };

        let paid_headhunter = self.headhunter_paid_by(player);
        let elder_lynched = self.role_of(player) == Some(Role::Elder);
        if elder_lynched {
            self.powers_lost = true;
        }
        let report = self.kill(
            vec![Death {
                player,
                cause: DeathCause::Lynched,
            }],
            None,
        );
        self.log.push(LogEntry::VoteResolved {
            day,
            votes,
            lynched: Some(player),
            powers_lost: elder_lynched,
            deaths: report.deaths.clone(),
        });
        self.last_deaths = report.deaths.iter().map(|death| death.player).collect();
        let mut events = vec![GameEvent::Lynched {
            player,
            deaths: report.deaths,
        }];
        let lone_winner = if self.role_of(player) == Some(Role::Fool) {
            Some((Winner::Fool, player))
        } else {
            paid_headhunter.map(|headhunter| (Winner::Headhunter, headhunter))
        };
        if let Some((winner, winner_id)) = lone_winner {
            let result = self.result(winner, |seat| seat.id == winner_id);
            self.phase = Phase::GameOver(result.clone());
            events.push(GameEvent::GameOver(result));
            return Ok(events);
        }
        events.extend(self.finish_or_fall_night()?);
        Ok(events)
    }

    fn headhunter_paid_by(&self, lynched: PlayerId) -> Option<PlayerId> {
        self.headhunter
            .filter(|contract| contract.target == lynched)?;
        self.seats
            .iter()
            .find(|seat| seat.alive && seat.role == Role::Headhunter)
            .map(|seat| seat.id)
    }

    fn finish_if_won(&mut self) -> Option<GameEvent> {
        let result = self.check_win()?;
        self.phase = Phase::GameOver(result.clone());
        Some(GameEvent::GameOver(result))
    }

    fn finish_or_fall_night(&mut self) -> Result<Vec<GameEvent>, GameError> {
        match self.finish_if_won() {
            Some(game_over) => Ok(vec![game_over]),
            None => self.fall_night(),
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
    use crate::domain::game::{
        night::{NightAction, PromptAction},
        role::Alignment,
        settings::RoomSettings,
        state::{HeadhunterContract, SeerResult},
    };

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

    fn lynched(deaths: &[(PlayerId, DeathCause)]) -> GameEvent {
        GameEvent::Lynched {
            player: deaths[0].0,
            deaths: deaths
                .iter()
                .map(|&(player, cause)| Death { player, cause })
                .collect(),
        }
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
        let mut game =
            Game::start(&players, &[], RoomSettings::default(), &mut rng).expect("hợp lệ");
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
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::NightStep(NightStep::Wolves)])
        );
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
                lynched(&[(ids[0], DeathCause::Lynched)]),
                GameEvent::NightFell {
                    night: 2,
                    step: NightStep::Hunter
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
                    trap_target: None,
                    hunter_target: None,
                    wolf_choices: BTreeMap::from([(ids[0], ids[4])]),
                    bitten: Some(ids[4]),
                    second_bitten: None,
                    witch_saved: false,
                    witch_poison: None,
                    hexed: None,
                    seer_check: Some(SeerResult {
                        target: ids[0],
                        alignment: Role::Werewolf.alignment(),
                    }),
                    detective_check: None,
                    turned: None,
                    elder_survived: None,
                    bear_growl: false,
                    charmed: Vec::new(),
                    trapped_wolf: None,
                    trap_saved: None,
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
    fn lynched_hunter_drags_the_target_in_the_same_vote() {
        let (mut game, ids) = game(&BASIC);
        game.hunter_target = Some(ids[0]);
        start_vote(&mut game);
        vote_all(&mut game, ids[3]);
        let votes = game.votes().expect("đang bỏ phiếu").clone();
        let deaths = vec![
            Death {
                player: ids[3],
                cause: DeathCause::Lynched,
            },
            Death {
                player: ids[0],
                cause: DeathCause::Shot,
            },
        ];
        assert_eq!(
            game.advance(&mut rng()),
            Ok(vec![
                GameEvent::Lynched {
                    player: ids[3],
                    deaths: deaths.clone(),
                },
                GameEvent::NightFell {
                    night: 2,
                    step: NightStep::Hunter
                }
            ])
        );
        assert_eq!(game.last_deaths(), [ids[3], ids[0]]);
        assert_eq!(
            game.take_log(),
            [LogEntry::VoteResolved {
                day: 1,
                votes,
                lynched: Some(ids[3]),
                powers_lost: false,
                deaths,
            }]
        );
    }

    #[test]
    fn hunter_dying_with_a_lynched_lover_also_drags_the_target() {
        let (mut game, ids) = game(&BASIC);
        game.lovers = Some([ids[3], ids[4]]);
        game.hunter_target = Some(ids[5]);
        start_vote(&mut game);
        vote_all(&mut game, ids[4]);
        let events = game.advance(&mut rng()).expect("hợp lệ");
        assert_eq!(
            events[0],
            lynched(&[
                (ids[4], DeathCause::Lynched),
                (ids[3], DeathCause::Heartbreak),
                (ids[5], DeathCause::Shot),
            ])
        );
    }

    #[test]
    fn hunter_without_a_living_target_dies_alone() {
        let (mut game, ids) = game(&BASIC);
        game.hunter_target = Some(ids[5]);
        game.mark_dead(ids[5]);
        start_vote(&mut game);
        vote_all(&mut game, ids[3]);
        let events = game.advance(&mut rng()).expect("hợp lệ");
        assert_eq!(events[0], lynched(&[(ids[3], DeathCause::Lynched)]));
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
            lynched(&[
                (ids[0], DeathCause::Lynched),
                (ids[2], DeathCause::Heartbreak),
            ])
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
        game.hunter_target = Some(ids[0]);
        game.mark_dead(ids[3]);
        game.mark_dead(ids[4]);
        start_vote(&mut game);
        game.cast_vote(ids[0], Some(ids[1])).expect("hợp lệ");
        game.cast_vote(ids[2], Some(ids[1])).expect("hợp lệ");
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                lynched(&[
                    (ids[1], DeathCause::Lynched),
                    (ids[0], DeathCause::Shot),
                    (ids[2], DeathCause::Heartbreak),
                ]),
                GameEvent::GameOver(GameResult {
                    winner: None,
                    winners: Vec::new()
                })
            ]),
            "xử lý hết chết dây chuyền rồi mới kiểm tra thắng"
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

    const WITH_FOOL: [Role; 6] = [
        Role::Werewolf,
        Role::Fool,
        Role::Hunter,
        Role::Cupid,
        Role::Villager,
        Role::Villager,
    ];

    #[test]
    fn lynched_fool_wins_alone_and_ends_the_game() {
        let (mut game, ids) = game(&WITH_FOOL);
        let mut rng = rng();
        start_vote(&mut game);
        vote_all(&mut game, ids[1]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                lynched(&[(ids[1], DeathCause::Lynched)]),
                GameEvent::GameOver(GameResult {
                    winner: Some(Winner::Fool),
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
    fn lynched_fool_wins_alone_even_when_the_hunter_lover_drags_someone() {
        let (mut game, ids) = game(&WITH_FOOL);
        let mut rng = rng();
        game.lovers = Some([ids[1], ids[2]]);
        game.hunter_target = Some(ids[0]);
        start_vote(&mut game);
        vote_all(&mut game, ids[1]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                lynched(&[
                    (ids[1], DeathCause::Lynched),
                    (ids[2], DeathCause::Heartbreak),
                    (ids[0], DeathCause::Shot),
                ]),
                GameEvent::GameOver(GameResult {
                    winner: Some(Winner::Fool),
                    winners: vec![ids[1]]
                })
            ])
        );
    }

    #[test]
    fn lynched_fool_beats_every_other_win_condition() {
        let (mut game, ids) = game(&WITH_FOOL);
        let mut rng = rng();
        game.lovers = Some([ids[0], ids[1]]);
        start_vote(&mut game);
        vote_all(&mut game, ids[1]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        let result = winner(&events).expect("ván kết thúc");
        assert!(!game.is_alive(ids[0]), "Sói chết theo nên làng hết Sói");
        assert_eq!(result.winner, Some(Winner::Fool));
        assert_eq!(result.winners, [ids[1]]);
    }

    #[test]
    fn fool_dying_with_a_lynched_lover_does_not_win() {
        let (mut game, ids) = game(&WITH_FOOL);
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
    fn fool_dragged_by_the_hunter_does_not_win() {
        let (mut game, ids) = game(&WITH_FOOL);
        let mut rng = rng();
        game.hunter_target = Some(ids[1]);
        start_vote(&mut game);
        vote_all(&mut game, ids[2]);
        let events = game.advance(&mut rng).expect("treo Thợ săn");
        assert!(!game.is_alive(ids[1]));
        assert_eq!(winner(&events), None);
    }

    #[test]
    fn bitten_fool_dies_without_winning() {
        let (mut game, ids) = game(&WITH_FOOL);
        let mut rng = rng();
        game.submit_night_action(
            ids[3],
            NightAction::CupidPair {
                a: ids[4],
                b: ids[5],
            },
        )
        .expect("hợp lệ");
        game.advance(&mut rng).expect("sang bước Thợ săn");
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
    fn fool_loses_when_the_village_wins() {
        let (mut game, ids) = game(&WITH_FOOL);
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
    fn fool_counts_as_a_non_wolf_for_the_wolves_win() {
        let (mut game, ids) = game(&WITH_FOOL);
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
            Role::BeastHunter,
        ] {
            assert!(!game.has_power(role), "{role:?}");
        }
        for role in [Role::Werewolf, Role::Cupid, Role::HalfWolf, Role::Traitor] {
            assert!(game.has_power(role), "{role:?}");
        }

        game.hunter_target = Some(ids[5]);
        start_vote(&mut game);
        vote_all(&mut game, ids[HUNTER]);
        let events = game.advance(&mut rng).expect("hợp lệ");
        assert_eq!(
            events[0],
            lynched(&[(ids[HUNTER], DeathCause::Lynched)]),
            "Thợ săn mất năng lực thì không kéo ai"
        );
        assert!(game.powers_lost(), "mất tới hết ván");
        assert!(!vote_log(&mut game), "chỉ lần treo Già làng mới ghi");
    }

    #[test]
    fn hunter_lover_dying_with_the_lynched_elder_drags_nobody() {
        let (mut game, ids) = game(&WITH_ELDER);
        let mut rng = rng();
        game.lovers = Some([ids[ELDER], ids[HUNTER]]);
        game.hunter_target = Some(ids[5]);
        start_vote(&mut game);
        vote_all(&mut game, ids[ELDER]);
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![
                lynched(&[
                    (ids[ELDER], DeathCause::Lynched),
                    (ids[HUNTER], DeathCause::Heartbreak),
                ]),
                GameEvent::NightFell {
                    night: 2,
                    step: NightStep::Hunter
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
    fn elder_dragged_by_the_hunter_brings_no_penalty() {
        let (mut game, ids) = game(&WITH_ELDER);
        let mut rng = rng();
        game.hunter_target = Some(ids[ELDER]);
        start_vote(&mut game);
        vote_all(&mut game, ids[HUNTER]);
        game.advance(&mut rng).expect("treo Thợ săn");
        assert!(!game.is_alive(ids[ELDER]));
        assert!(!game.powers_lost());
    }

    #[test]
    fn bear_stays_quiet_when_the_hunter_drags_the_neighboring_wolf_at_night() {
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
        game.submit_night_action(ids[0], NightAction::HunterAim { target: ids[2] })
            .expect("hợp lệ");
        game.advance(&mut rng).expect("bước Sói");
        game.submit_night_action(ids[2], NightAction::WolfChoose { target: ids[0] })
            .expect("hợp lệ");
        game.advance(&mut rng).expect("bước Tiên tri");
        assert_eq!(
            game.advance(&mut rng),
            Ok(vec![GameEvent::Dawn {
                deaths: vec![ids[0], ids[2]]
            }])
        );
        assert!(!game.bear_growl(), "Sói sát bên đã chết trong đêm");
        let events = game.advance(&mut rng).expect("hết pha sáng");
        assert_eq!(
            winner(&events).map(|result| result.winner),
            Some(Some(Winner::Village))
        );
    }

    const WITH_PIPER: [Role; 6] = [
        Role::Piper,
        Role::Werewolf,
        Role::Fool,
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
    fn piper_beats_wolves_and_village_but_not_the_lynched_fool() {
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
            Some(Some(Winner::Fool))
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

    const WITH_HEADHUNTER: [Role; 7] = [
        Role::Headhunter,
        Role::Werewolf,
        Role::Villager,
        Role::Hunter,
        Role::Cupid,
        Role::Villager,
        Role::Elder,
    ];
    const MARK: usize = 2;

    fn contract_on(roles: &[Role], target: usize) -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = game(roles);
        game.headhunter = Some(HeadhunterContract {
            target: ids[target],
            joined_village: false,
        });
        (game, ids)
    }

    fn joined_village(game: &Game) -> bool {
        game.headhunter().expect("có Thợ săn người").joined_village
    }

    fn lynch(game: &mut Game, target: PlayerId) -> Vec<GameEvent> {
        start_vote(game);
        vote_all(game, target);
        game.advance(&mut rng()).expect("hợp lệ")
    }

    fn headhunter_alone(ids: &[PlayerId]) -> Option<GameResult> {
        Some(GameResult {
            winner: Some(Winner::Headhunter),
            winners: vec![ids[0]],
        })
    }

    #[test]
    fn lynching_the_target_hands_the_headhunter_a_lone_win() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        let events = lynch(&mut game, ids[MARK]);
        assert_eq!(events[0], lynched(&[(ids[MARK], DeathCause::Lynched)]));
        assert_eq!(winner(&events).cloned(), headhunter_alone(&ids));
        assert_eq!(game.phase().kind(), PhaseKind::GameOver);
        assert!(!joined_village(&game));
    }

    #[test]
    fn lynching_someone_else_keeps_the_game_going() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        let events = lynch(&mut game, ids[5]);
        assert_eq!(winner(&events), None);
        assert!(!joined_village(&game));
    }

    #[test]
    fn dead_headhunter_gets_nothing_from_the_lynch() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        game.mark_dead(ids[0]);
        let events = lynch(&mut game, ids[MARK]);
        assert_eq!(winner(&events), None);
        let events = lynch(&mut game, ids[1]);
        let result = winner(&events).expect("hết Sói");
        assert_eq!(result.winner, Some(Winner::Village));
        assert!(!result.winners.contains(&ids[0]));
    }

    #[test]
    fn headhunter_dragged_down_by_the_lynched_target_still_wins() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, 3);
        game.hunter_target = Some(ids[0]);
        let events = lynch(&mut game, ids[3]);
        assert!(!game.is_alive(ids[0]));
        assert_eq!(winner(&events).cloned(), headhunter_alone(&ids));

        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        game.lovers = Some([ids[0], ids[MARK]]);
        let events = lynch(&mut game, ids[MARK]);
        assert!(!game.is_alive(ids[0]));
        assert_eq!(winner(&events).cloned(), headhunter_alone(&ids));
    }

    #[test]
    fn lynched_target_beats_every_other_win_condition() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        game.lovers = Some([ids[1], ids[MARK]]);
        let events = lynch(&mut game, ids[MARK]);
        assert!(!game.is_alive(ids[1]), "Sói chết theo nên làng hết Sói");
        assert_eq!(winner(&events).cloned(), headhunter_alone(&ids));
    }

    #[test]
    fn lynched_elder_target_still_pays_the_headhunter() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, 6);
        let events = lynch(&mut game, ids[6]);
        assert_eq!(winner(&events).cloned(), headhunter_alone(&ids));
    }

    #[test]
    fn target_dying_any_other_way_sends_the_headhunter_to_the_village() {
        for cause in [
            DeathCause::Bitten,
            DeathCause::Poisoned,
            DeathCause::Heartbreak,
            DeathCause::Shot,
        ] {
            let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
            game.kill(
                vec![Death {
                    player: ids[MARK],
                    cause,
                }],
                None,
            );
            assert!(joined_village(&game), "{cause:?}");
            game.mark_dead(ids[0]);
            let events = lynch(&mut game, ids[1]);
            let result = winner(&events).expect("hết Sói");
            assert_eq!(result.winner, Some(Winner::Village));
            assert!(
                result.winners.contains(&ids[0]),
                "thắng cùng Dân dù đã chết"
            );
        }
    }

    #[test]
    fn target_dragged_by_day_sends_the_headhunter_to_the_village() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        game.hunter_target = Some(ids[MARK]);
        let events = lynch(&mut game, ids[3]);
        assert!(!game.is_alive(ids[MARK]));
        assert_eq!(winner(&events), None);
        assert!(joined_village(&game));

        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        game.lovers = Some([ids[MARK], ids[5]]);
        let events = lynch(&mut game, ids[5]);
        assert!(!game.is_alive(ids[MARK]));
        assert_eq!(winner(&events), None);
        assert!(joined_village(&game));
    }

    #[test]
    fn living_headhunter_loses_with_the_target_when_the_village_wins() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        let events = lynch(&mut game, ids[1]);
        let result = winner(&events).expect("hết Sói");
        assert!(game.is_alive(ids[0]));
        assert_eq!(result.winner, Some(Winner::Village));
        assert_eq!(result.winners, ids[2..].to_vec());
    }

    #[test]
    fn headhunter_counts_as_a_non_wolf_for_the_wolves_win() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        for &dead in &ids[3..] {
            game.mark_dead(dead);
        }
        assert_eq!(game.check_win(), None, "1 Sói, 2 người khác");
        game.mark_dead(ids[MARK]);
        assert_eq!(
            game.check_win(),
            Some(GameResult {
                winner: Some(Winner::Werewolves),
                winners: vec![ids[1]],
            })
        );
    }

    #[test]
    fn headhunter_lovers_stay_on_their_own_sides() {
        let (mut game, ids) = contract_on(&WITH_HEADHUNTER, MARK);
        game.lovers = Some([ids[0], ids[1]]);
        assert_eq!(game.cross_faction_lovers(), None);
        game.headhunter = Some(HeadhunterContract {
            target: ids[MARK],
            joined_village: true,
        });
        assert_eq!(game.cross_faction_lovers(), None);
        for &dead in &ids[2..] {
            game.mark_dead(dead);
        }
        assert_eq!(
            game.check_win().map(|result| result.winner),
            Some(Some(Winner::Werewolves))
        );
    }

    #[test]
    fn target_that_turned_into_a_wolf_is_still_the_target() {
        let roles = [
            Role::Headhunter,
            Role::Werewolf,
            Role::HalfWolf,
            Role::Villager,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = contract_on(&roles, 2);
        let mut rng = rng();
        game.submit_night_action(ids[1], NightAction::WolfChoose { target: ids[2] })
            .expect("hợp lệ");
        game.advance(&mut rng).expect("trời sáng");
        assert!(game.is_wolf(ids[2]));
        assert!(!joined_village(&game), "hóa Sói là chưa chết");
        let events = lynch(&mut game, ids[2]);
        assert_eq!(winner(&events).cloned(), headhunter_alone(&ids));
    }

    const WITH_SHAMAN: [Role; 9] = [
        Role::WolfShaman,
        Role::AlphaWolf,
        Role::Seer,
        Role::Detective,
        Role::Villager,
        Role::Villager,
        Role::HalfWolf,
        Role::Villager,
        Role::Villager,
    ];
    const SHAMAN: usize = 0;
    const ALPHA: usize = 1;
    const SEER: usize = 2;
    const SLEUTH: usize = 3;
    const FRAMED: usize = 4;
    const HALF: usize = 6;

    fn shaman_day() -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = game(&WITH_SHAMAN);
        game.phase = Phase::Discussion;
        (game, ids)
    }

    fn check_tonight(game: &mut Game, ids: &[PlayerId], target: usize) -> Alignment {
        let mut rng = rng();
        while game.night().expect("đang là đêm").step() != NightStep::Seer {
            game.advance(&mut rng).expect("sang bước sau");
        }
        game.submit_night_action(
            ids[SEER],
            NightAction::SeerCheck {
                target: ids[target],
            },
        )
        .expect("soi hợp lệ");
        game.seer_results().last().expect("vừa soi").alignment
    }

    fn end_night(game: &mut Game) {
        let mut rng = rng();
        while game.night().is_some() {
            game.advance(&mut rng).expect("sang bước sau");
        }
    }

    #[test]
    fn hexed_player_looks_evil_to_the_seer_for_one_night_only() {
        let (mut game, ids) = shaman_day();
        game.hex(ids[SHAMAN], ids[FRAMED]).expect("hợp lệ");
        assert_eq!(game.hexed(), Some(ids[FRAMED]));
        game.advance(&mut rng()).expect("sang bỏ phiếu");
        game.advance(&mut rng()).expect("sang đêm");

        assert_eq!(
            check_tonight(&mut game, &ids, FRAMED),
            Alignment::Evil,
            "bị yểm"
        );
        game.take_log();
        end_night(&mut game);
        assert!(matches!(
            game.take_log().last(),
            Some(LogEntry::NightResolved { hexed, .. }) if *hexed == Some(ids[FRAMED])
        ));
        assert_eq!(game.hexed(), None);

        game.phase = Phase::Discussion;
        game.fall_night().expect("đêm sau");
        assert_eq!(
            check_tonight(&mut game, &ids, FRAMED),
            Alignment::Good,
            "hết bùa"
        );
        assert_eq!(game.seer_results()[0].alignment, Alignment::Evil);
    }

    #[test]
    fn hex_fools_neither_the_detective_nor_checks_on_other_players() {
        let (mut game, ids) = shaman_day();
        game.hex(ids[SHAMAN], ids[FRAMED]).expect("hợp lệ");
        game.fall_night().expect("sang đêm");
        for (target, alignment) in [
            (SHAMAN, Alignment::Evil),
            (ALPHA, Alignment::Unknown),
            (SLEUTH, Alignment::Good),
        ] {
            let mut game = game.clone();
            assert_eq!(check_tonight(&mut game, &ids, target), alignment);
        }

        let mut rng = rng();
        while game.night().expect("đang là đêm").step() != NightStep::Detective {
            game.advance(&mut rng).expect("sang bước sau");
        }
        game.submit_night_action(
            ids[SLEUTH],
            NightAction::DetectiveCheck {
                first: ids[FRAMED],
                second: ids[SEER],
            },
        )
        .expect("hợp lệ");
        assert!(game.detective_results()[0].same_side);
    }

    #[test]
    fn hex_works_tonight_even_when_the_shaman_is_lynched_today() {
        let (mut game, ids) = shaman_day();
        game.hex(ids[SHAMAN], ids[FRAMED]).expect("hợp lệ");
        lynch(&mut game, ids[SHAMAN]);
        assert!(!game.is_alive(ids[SHAMAN]));
        assert_eq!(check_tonight(&mut game, &ids, FRAMED), Alignment::Evil);
    }

    #[test]
    fn hex_rules() {
        let (mut night, ids) = game(&WITH_SHAMAN);
        assert_eq!(
            night.hex(ids[SHAMAN], ids[FRAMED]),
            Err(GameError::InvalidPhase)
        );
        assert_eq!(night.hex_prompt(ids[SHAMAN]), None);
        start_vote(&mut night);
        assert_eq!(
            night.hex(ids[SHAMAN], ids[FRAMED]),
            Err(GameError::InvalidPhase)
        );

        let (mut game, ids) = shaman_day();
        game.mark_dead(ids[5]);
        game.turn_into_wolf(ids[HALF]);
        for (player, target, error) in [
            (ALPHA, FRAMED, GameError::NotYourTurn),
            (SEER, FRAMED, GameError::NotYourTurn),
            (SHAMAN, 5, GameError::TargetNotAlive),
            (SHAMAN, SHAMAN, GameError::HexTargetIsWolf),
            (SHAMAN, ALPHA, GameError::HexTargetIsWolf),
            (SHAMAN, HALF, GameError::HexTargetIsWolf),
        ] {
            assert_eq!(game.hex(ids[player], ids[target]), Err(error));
        }
        assert_eq!(
            game.hex_prompt(ids[SHAMAN]),
            Some(HexPrompt {
                targets: [SEER, SLEUTH, FRAMED, 7, 8]
                    .map(|index| ids[index])
                    .to_vec(),
                submitted: false,
            })
        );
        game.hex(ids[SHAMAN], ids[FRAMED])
            .expect("lệnh sai không làm mất lượt");
        assert_eq!(
            game.hex(ids[SHAMAN], ids[SEER]),
            Err(GameError::AlreadySubmitted)
        );
        assert!(
            game.hex_prompt(ids[SHAMAN])
                .is_some_and(|prompt| prompt.submitted)
        );

        let (mut dead, ids) = shaman_day();
        dead.mark_dead(ids[SHAMAN]);
        assert_eq!(dead.hex_prompt(ids[SHAMAN]), None);
        assert_eq!(
            dead.hex(ids[SHAMAN], ids[FRAMED]),
            Err(GameError::NotYourTurn)
        );
    }

    #[test]
    fn shaman_may_skip_a_day_and_repeat_a_target() {
        let (mut game, ids) = shaman_day();
        game.fall_night().expect("sang đêm");
        assert_eq!(check_tonight(&mut game, &ids, FRAMED), Alignment::Good);
        for _ in 0..2 {
            end_night(&mut game);
            game.phase = Phase::Discussion;
            game.hex(ids[SHAMAN], ids[FRAMED]).expect("được yểm lại");
            game.fall_night().expect("sang đêm");
            assert_eq!(check_tonight(&mut game, &ids, FRAMED), Alignment::Evil);
        }
    }

    #[test]
    fn special_wolves_hunt_count_and_win_with_the_pack() {
        let (mut game, ids) = game(&WITH_SHAMAN);
        for wolf in [SHAMAN, ALPHA] {
            let prompt = game.night_prompt(ids[wolf]).expect("có prompt");
            assert_eq!(prompt.action, PromptAction::WolfChoose);
        }
        for &dead in &ids[4..] {
            game.mark_dead(dead);
        }
        assert_eq!(
            game.check_win(),
            Some(GameResult {
                winner: Some(Winner::Werewolves),
                winners: vec![ids[SHAMAN], ids[ALPHA]],
            })
        );
    }

    #[test]
    fn alpha_wolf_has_one_vote_by_day() {
        let (mut game, ids) = game(&WITH_SHAMAN);
        start_vote(&mut game);
        game.cast_vote(ids[ALPHA], Some(ids[FRAMED]))
            .expect("hợp lệ");
        game.cast_vote(ids[FRAMED], Some(ids[ALPHA]))
            .expect("hợp lệ");
        let events = game.advance(&mut rng()).expect("hợp lệ");
        assert_eq!(events[0], GameEvent::NoLynch, "1–1 là hòa");
    }

    const PARISH: [Role; 13] = [
        Role::Werewolf,
        Role::WolfShaman,
        Role::AlphaWolf,
        Role::Priest,
        Role::Villager,
        Role::Traitor,
        Role::HalfWolf,
        Role::Hunter,
        Role::Headhunter,
        Role::Fool,
        Role::Elder,
        Role::Villager,
        Role::Villager,
    ];
    const PRIEST: usize = 3;
    const FARMER: usize = 4;
    const PARISH_HALF: usize = 6;
    const PARISH_HUNTER: usize = 7;
    const PARISH_HEADHUNTER: usize = 8;
    const PARISH_ELDER: usize = 10;

    fn parish_day() -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = game(&PARISH);
        game.phase = Phase::Discussion;
        game.take_log();
        (game, ids)
    }

    fn holy_water(deaths: &[(PlayerId, DeathCause)]) -> GameEvent {
        GameEvent::HolyWater {
            deaths: deaths
                .iter()
                .map(|&(player, cause)| Death { player, cause })
                .collect(),
        }
    }

    #[test]
    fn holy_water_kills_every_kind_of_wolf_and_spares_the_priest() {
        for wolf in [0, 1, 2, PARISH_HALF] {
            let (mut game, ids) = parish_day();
            game.turn_into_wolf(ids[PARISH_HALF]);
            assert_eq!(
                game.splash(ids[PRIEST], ids[wolf]),
                Ok(vec![holy_water(&[(ids[wolf], DeathCause::HolyWater)])])
            );
            assert!(!game.is_alive(ids[wolf]));
            assert!(game.is_alive(ids[PRIEST]));
            assert_eq!(game.phase().kind(), PhaseKind::Discussion);
            assert_eq!(game.holy_water_deaths(), [ids[wolf]]);
            assert!(
                game.last_deaths().is_empty(),
                "không lẫn với người chết đêm"
            );
            assert_eq!(
                game.take_log(),
                [LogEntry::HolyWater {
                    day: 1,
                    priest: ids[PRIEST],
                    target: ids[wolf],
                    deaths: vec![Death {
                        player: ids[wolf],
                        cause: DeathCause::HolyWater
                    }],
                }]
            );
        }
    }

    #[test]
    fn holy_water_on_anyone_else_kills_the_priest() {
        for target in (FARMER..PARISH.len()).filter(|&index| index != PRIEST) {
            let (mut game, ids) = parish_day();
            game.hex(ids[1], ids[FARMER]).expect("yểm hợp lệ");
            assert_eq!(
                game.splash(ids[PRIEST], ids[target]),
                Ok(vec![holy_water(&[(ids[PRIEST], DeathCause::HolyWater)])]),
                "{:?}",
                PARISH[target]
            );
            assert!(game.is_alive(ids[target]));
            assert!(!game.is_alive(ids[PRIEST]));
            assert_eq!(game.holy_water_target(), Some(ids[target]));
        }
    }

    #[test]
    fn holy_water_is_kept_until_used_and_works_once_per_game() {
        let (mut game, ids) = parish_day();
        let mut rng = rng();
        game.fall_night().expect("để dành qua đêm");
        while game.phase().kind() != PhaseKind::Discussion {
            game.advance(&mut rng).expect("sang pha sau");
        }
        assert!(game.splash_targets(ids[PRIEST]).is_some());
        game.splash(ids[PRIEST], ids[0]).expect("vẩy hợp lệ");
        assert_eq!(game.splash_targets(ids[PRIEST]), None);
        assert_eq!(
            game.splash(ids[PRIEST], ids[2]),
            Err(GameError::AlreadySubmitted)
        );

        game.fall_night().expect("đêm xuống");
        assert!(
            game.holy_water_deaths().is_empty(),
            "đêm xuống thì thôi báo"
        );
        while game.phase().kind() != PhaseKind::Discussion {
            game.advance(&mut rng).expect("sang pha sau");
        }
        if game.is_alive(ids[PRIEST]) {
            assert_eq!(
                game.splash(ids[PRIEST], ids[2]),
                Err(GameError::AlreadySubmitted)
            );
        }
    }

    #[test]
    fn splash_rules() {
        let (mut night, ids) = game(&PARISH);
        assert_eq!(night.splash_targets(ids[PRIEST]), None);
        assert_eq!(
            night.splash(ids[PRIEST], ids[0]),
            Err(GameError::InvalidPhase)
        );
        start_vote(&mut night);
        assert_eq!(
            night.splash(ids[PRIEST], ids[0]),
            Err(GameError::InvalidPhase)
        );

        let (mut game, ids) = parish_day();
        game.mark_dead(ids[FARMER]);
        for (player, target, error) in [
            (0, PRIEST, GameError::NotYourTurn),
            (PARISH_ELDER, 0, GameError::NotYourTurn),
            (PRIEST, FARMER, GameError::TargetNotAlive),
            (PRIEST, PRIEST, GameError::TargetIsSelf),
        ] {
            assert_eq!(game.splash(ids[player], ids[target]), Err(error));
        }
        let expected: Vec<PlayerId> = (0..PARISH.len())
            .filter(|index| ![PRIEST, FARMER].contains(index))
            .map(|index| ids[index])
            .collect();
        assert_eq!(game.splash_targets(ids[PRIEST]), Some(expected));
        assert_eq!(game.splash_targets(ids[0]), None);
        assert_eq!(game.holy_water_target(), None, "lệnh sai không mất lượt");

        let mut powerless = game.clone();
        lynch(&mut powerless, ids[PARISH_ELDER]);
        powerless.phase = Phase::Discussion;
        assert_eq!(powerless.splash_targets(ids[PRIEST]), None);
        assert_eq!(
            powerless.splash(ids[PRIEST], ids[0]),
            Err(GameError::NotYourTurn)
        );

        game.mark_dead(ids[PRIEST]);
        assert_eq!(
            game.splash(ids[PRIEST], ids[0]),
            Err(GameError::NotYourTurn)
        );
    }

    #[test]
    fn holy_water_drags_lovers_and_the_hunter_target() {
        use DeathCause::{Heartbreak, HolyWater, Shot};
        let (mut game, ids) = parish_day();
        game.lovers = Some([ids[PRIEST], ids[PARISH_HUNTER]]);
        game.hunter_target = Some(ids[FARMER]);
        let chain = [
            (ids[PRIEST], HolyWater),
            (ids[PARISH_HUNTER], Heartbreak),
            (ids[FARMER], Shot),
        ];
        assert_eq!(
            game.splash(ids[PRIEST], ids[PARISH_ELDER]),
            Ok(vec![holy_water(&chain)])
        );
        assert_eq!(game.holy_water_deaths(), chain.map(|(player, _)| player));

        let (mut game, ids) = parish_day();
        game.lovers = Some([ids[PRIEST], ids[0]]);
        assert_eq!(
            game.splash(ids[PRIEST], ids[0]),
            Ok(vec![holy_water(&[
                (ids[0], HolyWater),
                (ids[PRIEST], Heartbreak)
            ])]),
            "vẩy trúng người yêu là Sói thì chết theo"
        );
    }

    #[test]
    fn holy_water_is_not_a_lynching() {
        let (mut game, ids) = parish_day();
        game.lovers = Some([ids[PRIEST], ids[PARISH_ELDER]]);
        game.headhunter = Some(HeadhunterContract {
            target: ids[PRIEST],
            joined_village: false,
        });
        let events = game
            .splash(ids[PRIEST], ids[PARISH_HEADHUNTER])
            .expect("hợp lệ");
        assert!(!game.is_alive(ids[PARISH_ELDER]));
        assert!(!game.powers_lost());
        assert!(joined_village(&game));
        assert_eq!(winner(&events), None);
    }

    #[test]
    fn holy_water_ends_the_game_at_once_for_either_side() {
        let roles = [
            Role::Werewolf,
            Role::Priest,
            Role::Villager,
            Role::Villager,
            Role::Villager,
        ];
        let day = || {
            let (mut game, ids) = game(&roles);
            game.phase = Phase::Discussion;
            (game, ids)
        };

        let (mut hit, ids) = day();
        let events = hit.splash(ids[1], ids[0]).expect("hợp lệ");
        assert_eq!(
            winner(&events),
            Some(&GameResult {
                winner: Some(Winner::Village),
                winners: ids[1..].to_vec(),
            })
        );
        assert_eq!(hit.phase().kind(), PhaseKind::GameOver);

        let (mut missed, ids) = day();
        missed.mark_dead(ids[4]);
        let events = missed.splash(ids[1], ids[2]).expect("hợp lệ");
        assert_eq!(winner(&events), None, "còn 1 Sói và 2 Dân");

        let (mut lost, ids) = day();
        lost.mark_dead(ids[3]);
        lost.mark_dead(ids[4]);
        let events = lost.splash(ids[1], ids[2]).expect("hợp lệ");
        assert_eq!(
            winner(&events),
            Some(&GameResult {
                winner: Some(Winner::Werewolves),
                winners: vec![ids[0]],
            })
        );
    }

    #[test]
    fn hex_outlives_a_shaman_killed_by_holy_water() {
        let (mut game, ids) = parish_day();
        let mut unused = game.clone();
        unused.splash(ids[PRIEST], ids[1]).expect("hợp lệ");
        assert_eq!(
            unused.hex(ids[1], ids[FARMER]),
            Err(GameError::NotYourTurn),
            "chết trước khi yểm thì mất lượt"
        );

        game.hex(ids[1], ids[FARMER]).expect("hợp lệ");
        game.splash(ids[PRIEST], ids[1]).expect("hợp lệ");
        assert_eq!(game.hexed(), Some(ids[FARMER]));
    }
}
