use std::collections::{BTreeMap, BTreeSet};

use rand::{
    Rng,
    seq::{IteratorRandom, SliceRandom},
};

use super::{
    GameError,
    log::LogEntry,
    night::Night,
    player::PlayerId,
    role::{Alignment, Role},
    settings::RoomSettings,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub id: PlayerId,
    pub role: Role,
    pub alive: bool,
    pub turned: bool,
    pub charmed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RolePick {
    pub player: PlayerId,
    pub role: Role,
}

pub const ALPHA_WOLF_BITE_VOTES: u32 = 2;

impl Seat {
    pub fn new(id: PlayerId, role: Role) -> Self {
        Self {
            id,
            role,
            alive: true,
            turned: false,
            charmed: false,
        }
    }

    pub fn is_wolf(&self) -> bool {
        self.role.is_werewolf() || (self.role == Role::HalfWolf && self.turned)
    }

    pub fn sides_with_wolves(&self) -> bool {
        self.is_wolf() || self.role == Role::Traitor
    }

    pub fn alignment(&self) -> Alignment {
        if self.role == Role::HalfWolf && self.turned {
            Alignment::Evil
        } else {
            self.role.alignment()
        }
    }

    pub fn bite_votes(&self) -> u32 {
        match self.role {
            Role::AlphaWolf => ALPHA_WOLF_BITE_VOTES,
            _ => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeerResult {
    pub target: PlayerId,
    pub alignment: Alignment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetectiveResult {
    pub targets: [PlayerId; 2],
    pub same_side: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Village,
    Wolves,
    Alone(PlayerId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WitchPotions {
    pub save_used: bool,
    pub poison_used: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathCause {
    Bitten,
    Poisoned,
    Heartbreak,
    Shot,
    Lynched,
    Trapped,
    HolyWater,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrapOutcome {
    KilledWolf,
    BlockedKill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadhunterContract {
    pub target: PlayerId,
    pub joined_village: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Death {
    pub player: PlayerId,
    pub cause: DeathCause,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winner {
    Village,
    Werewolves,
    Lovers,
    Fool,
    Piper,
    Headhunter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameResult {
    pub winner: Option<Winner>,
    pub winners: Vec<PlayerId>,
}

#[derive(Debug, Clone)]
#[expect(
    clippy::large_enum_variant,
    reason = "mỗi ván chỉ giữ một Phase và ván ở pha đêm nhiều nhất"
)]
pub enum Phase {
    RoleReveal {
        ready: BTreeSet<PlayerId>,
    },
    Night(Night),
    Dawn {
        deaths: Vec<PlayerId>,
    },
    Discussion,
    Vote {
        votes: BTreeMap<PlayerId, Option<PlayerId>>,
    },
    GameOver(GameResult),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseKind {
    RoleReveal,
    Night,
    Dawn,
    Discussion,
    Vote,
    GameOver,
}

impl Phase {
    pub fn kind(&self) -> PhaseKind {
        match self {
            Self::RoleReveal { .. } => PhaseKind::RoleReveal,
            Self::Night(_) => PhaseKind::Night,
            Self::Dawn { .. } => PhaseKind::Dawn,
            Self::Discussion => PhaseKind::Discussion,
            Self::Vote { .. } => PhaseKind::Vote,
            Self::GameOver(_) => PhaseKind::GameOver,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Game {
    pub(super) settings: RoomSettings,
    pub(super) seats: Vec<Seat>,
    pub(super) lovers: Option<[PlayerId; 2]>,
    pub(super) witch: WitchPotions,
    pub(super) guard_last_target: Option<PlayerId>,
    pub(super) hunter_target: Option<PlayerId>,
    pub(super) trap: Option<PlayerId>,
    pub(super) trap_outcome: Option<TrapOutcome>,
    pub(super) headhunter: Option<HeadhunterContract>,
    pub(super) hexed: Option<PlayerId>,
    pub(super) holy_water_target: Option<PlayerId>,
    pub(super) holy_water_deaths: Vec<PlayerId>,
    pub(super) seer_results: Vec<SeerResult>,
    pub(super) detective_results: Vec<DetectiveResult>,
    pub(super) nights_started: u16,
    pub(super) last_deaths: Vec<PlayerId>,
    pub(super) suspects: Vec<PlayerId>,
    pub(super) bear_growl: bool,
    pub(super) elder_bitten: bool,
    pub(super) powers_lost: bool,
    pub(super) phase: Phase,
    pub(super) log: Vec<LogEntry>,
    pub(super) spin_mode: bool,
    pub(super) bites_per_night: usize,
}

pub const LONE_ALPHA_BITES: usize = 2;

pub fn lone_alpha_deck(players: usize) -> Vec<Role> {
    let mut deck = vec![Role::AlphaWolf, Role::Priest];
    deck.extend(std::iter::repeat_n(
        Role::Villager,
        players.saturating_sub(deck.len()),
    ));
    deck
}

impl Game {
    pub fn start<R>(
        players: &[PlayerId],
        picks: &[RolePick],
        settings: RoomSettings,
        rng: &mut R,
    ) -> Result<Self, GameError>
    where
        R: Rng + ?Sized,
    {
        let count = u8::try_from(players.len()).unwrap_or(u8::MAX);
        let deck = settings.role_setup(count)?.deck();
        Ok(Self::deal(players, picks, settings, deck, rng))
    }

    pub fn start_lone_alpha<R>(
        players: &[PlayerId],
        picks: &[RolePick],
        settings: RoomSettings,
        rng: &mut R,
    ) -> Result<Self, GameError>
    where
        R: Rng + ?Sized,
    {
        let count = u8::try_from(players.len()).unwrap_or(u8::MAX);
        settings.role_setup(count)?;
        let deck = lone_alpha_deck(players.len());
        let mut game = Self::deal(players, picks, settings, deck, rng);
        game.bites_per_night = LONE_ALPHA_BITES;
        Ok(game)
    }

    fn deal<R>(
        players: &[PlayerId],
        picks: &[RolePick],
        settings: RoomSettings,
        mut deck: Vec<Role>,
        rng: &mut R,
    ) -> Self
    where
        R: Rng + ?Sized,
    {
        let mut granted: Vec<RolePick> = Vec::new();
        for pick in picks {
            let eligible = players.contains(&pick.player)
                && !granted.iter().any(|done| done.player == pick.player);
            if !eligible {
                continue;
            }
            if let Some(index) = deck.iter().position(|&role| role == pick.role) {
                deck.swap_remove(index);
                granted.push(*pick);
            }
        }
        deck.shuffle(rng);
        let mut rest = deck.into_iter();
        let seats = players
            .iter()
            .filter_map(|&id| {
                granted
                    .iter()
                    .find(|pick| pick.player == id)
                    .map(|pick| pick.role)
                    .or_else(|| rest.next())
                    .map(|role| Seat::new(id, role))
            })
            .collect();
        let mut game = Self::with_seats(settings, seats);
        game.assign_headhunter_target(rng);
        game
    }

    pub fn bites_per_night(&self) -> usize {
        self.bites_per_night
    }

    pub(super) fn assign_headhunter_target<R>(&mut self, rng: &mut R)
    where
        R: Rng + ?Sized,
    {
        if !self.has_role(Role::Headhunter) {
            return;
        }
        let target = self
            .seats
            .iter()
            .filter(|seat| seat.role.starts_in_village())
            .map(|seat| seat.id)
            .choose(rng);
        if let Some(target) = target {
            self.headhunter = Some(HeadhunterContract {
                target,
                joined_village: false,
            });
            self.log.push(LogEntry::HeadhunterTarget { target });
        }
    }

    pub fn enable_spin_mode(&mut self) {
        self.spin_mode = true;
    }

    pub fn spin_mode(&self) -> bool {
        self.spin_mode
    }

    pub(super) fn with_seats(settings: RoomSettings, seats: Vec<Seat>) -> Self {
        Self {
            settings,
            seats,
            lovers: None,
            witch: WitchPotions::default(),
            guard_last_target: None,
            hunter_target: None,
            trap: None,
            trap_outcome: None,
            headhunter: None,
            hexed: None,
            holy_water_target: None,
            holy_water_deaths: Vec::new(),
            seer_results: Vec::new(),
            detective_results: Vec::new(),
            nights_started: 0,
            last_deaths: Vec::new(),
            suspects: Vec::new(),
            bear_growl: false,
            elder_bitten: false,
            powers_lost: false,
            log: Vec::new(),
            spin_mode: false,
            bites_per_night: 1,
            phase: Phase::RoleReveal {
                ready: BTreeSet::new(),
            },
        }
    }

    pub fn settings(&self) -> &RoomSettings {
        &self.settings
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn last_deaths(&self) -> &[PlayerId] {
        &self.last_deaths
    }

    pub fn suspects(&self) -> &[PlayerId] {
        &self.suspects
    }

    pub fn bear_growl(&self) -> bool {
        self.bear_growl
    }

    pub fn elder_bitten(&self) -> bool {
        self.elder_bitten
    }

    pub fn powers_lost(&self) -> bool {
        self.powers_lost
    }

    pub fn has_power(&self, role: Role) -> bool {
        !(self.powers_lost && role.loses_power_when_elder_lynched())
    }

    pub fn seats(&self) -> &[Seat] {
        &self.seats
    }

    pub fn seat(&self, id: PlayerId) -> Option<&Seat> {
        self.seats.iter().find(|seat| seat.id == id)
    }

    pub fn role_of(&self, id: PlayerId) -> Option<Role> {
        self.seat(id).map(|seat| seat.role)
    }

    pub fn is_alive(&self, id: PlayerId) -> bool {
        self.seat(id).is_some_and(|seat| seat.alive)
    }

    pub fn alive_ids(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.seats
            .iter()
            .filter(|seat| seat.alive)
            .map(|seat| seat.id)
    }

    pub fn has_role(&self, role: Role) -> bool {
        self.seats.iter().any(|seat| seat.role == role)
    }

    pub fn lovers(&self) -> Option<[PlayerId; 2]> {
        self.lovers
    }

    pub fn lover_of(&self, id: PlayerId) -> Option<PlayerId> {
        match self.lovers {
            Some([a, b]) if a == id => Some(b),
            Some([a, b]) if b == id => Some(a),
            _ => None,
        }
    }

    pub fn witch_potions(&self) -> WitchPotions {
        self.witch
    }

    pub fn guard_last_target(&self) -> Option<PlayerId> {
        self.guard_last_target
    }

    pub fn hunter_target(&self) -> Option<PlayerId> {
        self.hunter_target
            .filter(|&target| self.has_power(Role::Hunter) && self.is_alive(target))
    }

    pub fn trap_target(&self) -> Option<PlayerId> {
        self.trap.filter(|_| self.has_power(Role::BeastHunter))
    }

    pub fn trap_outcome(&self) -> Option<TrapOutcome> {
        self.trap_outcome
    }

    pub fn headhunter(&self) -> Option<HeadhunterContract> {
        self.headhunter
    }

    pub fn hexed(&self) -> Option<PlayerId> {
        self.hexed
    }

    pub fn holy_water_target(&self) -> Option<PlayerId> {
        self.holy_water_target
    }

    pub fn holy_water_deaths(&self) -> &[PlayerId] {
        &self.holy_water_deaths
    }

    pub fn seer_results(&self) -> &[SeerResult] {
        &self.seer_results
    }

    pub fn detective_results(&self) -> &[DetectiveResult] {
        &self.detective_results
    }

    pub(super) fn side_of(&self, id: PlayerId) -> Option<Side> {
        let seat = self.seat(id)?;
        let headhunter_joined = self
            .headhunter
            .is_some_and(|contract| contract.joined_village);
        Some(if seat.sides_with_wolves() {
            Side::Wolves
        } else {
            match seat.role {
                Role::Fool | Role::Piper => Side::Alone(id),
                Role::Headhunter if !headhunter_joined => Side::Alone(id),
                _ => Side::Village,
            }
        })
    }

    pub fn nights_started(&self) -> u16 {
        self.nights_started
    }

    pub fn take_log(&mut self) -> Vec<LogEntry> {
        std::mem::take(&mut self.log)
    }

    pub(super) fn require_alive(&self, id: PlayerId) -> Result<(), GameError> {
        if self.is_alive(id) {
            Ok(())
        } else {
            Err(GameError::TargetNotAlive)
        }
    }

    pub fn is_wolf(&self, id: PlayerId) -> bool {
        self.seat(id).is_some_and(Seat::is_wolf)
    }

    pub fn charmed(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.seats
            .iter()
            .filter(|seat| seat.charmed)
            .map(|seat| seat.id)
    }

    pub(super) fn turn_into_wolf(&mut self, id: PlayerId) {
        if let Some(seat) = self.seats.iter_mut().find(|seat| seat.id == id) {
            seat.turned = true;
        }
    }

    pub(super) fn mark_dead(&mut self, id: PlayerId) {
        if let Some(seat) = self.seats.iter_mut().find(|seat| seat.id == id) {
            seat.alive = false;
        }
    }

    #[cfg(test)]
    pub(super) fn for_test(roles: &[Role], settings: RoomSettings) -> (Self, Vec<PlayerId>) {
        let ids: Vec<PlayerId> = roles.iter().map(|_| PlayerId::generate()).collect();
        let seats = ids
            .iter()
            .zip(roles)
            .map(|(&id, &role)| Seat::new(id, role))
            .collect();
        let mut game = Self::with_seats(settings, seats);
        game.begin_night().expect("đêm đầu tiên luôn bắt đầu được");
        (game, ids)
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    fn ids(count: usize) -> Vec<PlayerId> {
        (0..count).map(|_| PlayerId::generate()).collect()
    }

    #[test]
    fn start_deals_exactly_the_role_setup() {
        let settings = RoomSettings::default();
        let players = ids(9);
        let mut rng = StdRng::seed_from_u64(7);
        let game = Game::start(&players, &[], settings, &mut rng).expect("9 người hợp lệ");

        let mut dealt: Vec<Role> = game.seats().iter().map(|seat| seat.role).collect();
        let mut expected = settings.role_setup(9).expect("hợp lệ").deck();
        dealt.sort();
        expected.sort();
        assert_eq!(dealt, expected);

        let seated: Vec<PlayerId> = game.seats().iter().map(|seat| seat.id).collect();
        assert_eq!(seated, players, "giữ thứ tự ghế");
        assert!(game.seats().iter().all(|seat| seat.alive));
    }

    #[test]
    fn start_shuffles_roles() {
        let players = ids(15);
        let deal = |seed| {
            let mut rng = StdRng::seed_from_u64(seed);
            Game::start(&players, &[], RoomSettings::default(), &mut rng)
                .expect("hợp lệ")
                .seats()
                .iter()
                .map(|seat| seat.role)
                .collect::<Vec<_>>()
        };
        let first = deal(1);
        assert!(
            (2..20).any(|seed| deal(seed) != first),
            "các seed khác nhau phải cho cách chia khác nhau"
        );
    }

    fn dealt(game: &Game) -> Vec<Role> {
        let mut roles: Vec<Role> = game.seats().iter().map(|seat| seat.role).collect();
        roles.sort();
        roles
    }

    #[test]
    fn lone_alpha_deals_one_alpha_one_priest_and_villagers_for_every_room_size() {
        for count in 5..=15 {
            let players = ids(count);
            let mut rng = StdRng::seed_from_u64(3);
            let game = Game::start_lone_alpha(&players, &[], RoomSettings::default(), &mut rng)
                .expect("hợp lệ");
            let roles = dealt(&game);
            let mut expected = vec![Role::AlphaWolf, Role::Priest];
            expected.extend(std::iter::repeat_n(Role::Villager, count - 2));
            expected.sort();
            assert_eq!(roles, expected, "{count} người");
            assert_eq!(game.bites_per_night(), 2);
        }
        let normal = Game::start(
            &ids(5),
            &[],
            RoomSettings::default(),
            &mut StdRng::seed_from_u64(3),
        )
        .expect("hợp lệ");
        assert_eq!(normal.bites_per_night(), 1);
    }

    #[test]
    fn lone_alpha_keeps_picks_only_for_roles_in_its_deck() {
        let players = ids(7);
        let picks = [
            RolePick {
                player: players[0],
                role: Role::Seer,
            },
            RolePick {
                player: players[1],
                role: Role::Priest,
            },
        ];
        for seed in 0..30 {
            let mut rng = StdRng::seed_from_u64(seed);
            let game = Game::start_lone_alpha(&players, &picks, RoomSettings::default(), &mut rng)
                .expect("hợp lệ");
            assert_eq!(game.role_of(players[1]), Some(Role::Priest));
            assert_ne!(game.role_of(players[0]), Some(Role::Seer));
        }
    }

    #[test]
    fn lone_alpha_still_checks_the_host_role_setup() {
        let mut rng = StdRng::seed_from_u64(1);
        assert!(matches!(
            Game::start_lone_alpha(&ids(4), &[], RoomSettings::default(), &mut rng),
            Err(GameError::NotEnoughPlayers { .. })
        ));
    }

    #[test]
    fn picked_roles_are_dealt_to_their_players_without_changing_the_deck() {
        let settings = RoomSettings::default();
        let players = ids(9);
        let picks = [
            RolePick {
                player: players[3],
                role: Role::Seer,
            },
            RolePick {
                player: players[0],
                role: Role::Werewolf,
            },
        ];
        let mut expected = settings.role_setup(9).expect("hợp lệ").deck();
        expected.sort();
        for seed in 0..50 {
            let mut rng = StdRng::seed_from_u64(seed);
            let game = Game::start(&players, &picks, settings, &mut rng).expect("hợp lệ");
            assert_eq!(game.role_of(players[3]), Some(Role::Seer));
            assert_eq!(game.role_of(players[0]), Some(Role::Werewolf));
            assert_eq!(dealt(&game), expected);
        }
    }

    #[test]
    fn earlier_pick_wins_the_only_card_and_later_pick_is_dealt_randomly() {
        let players = ids(9);
        let picks = [
            RolePick {
                player: players[1],
                role: Role::Witch,
            },
            RolePick {
                player: players[2],
                role: Role::Witch,
            },
        ];
        for seed in 0..50 {
            let mut rng = StdRng::seed_from_u64(seed);
            let game =
                Game::start(&players, &picks, RoomSettings::default(), &mut rng).expect("hợp lệ");
            assert_eq!(game.role_of(players[1]), Some(Role::Witch));
            assert_ne!(game.role_of(players[2]), Some(Role::Witch));
        }
    }

    #[test]
    fn picks_outside_the_deck_or_the_table_are_ignored() {
        let settings = RoomSettings::default();
        let players = ids(5);
        let outsider = PlayerId::generate();
        let picks = [
            RolePick {
                player: players[0],
                role: Role::Piper,
            },
            RolePick {
                player: outsider,
                role: Role::Seer,
            },
        ];
        let mut expected = settings.role_setup(5).expect("hợp lệ").deck();
        expected.sort();
        let mut rng = StdRng::seed_from_u64(9);
        let game = Game::start(&players, &picks, settings, &mut rng).expect("hợp lệ");
        assert_ne!(game.role_of(players[0]), Some(Role::Piper));
        assert_eq!(game.seat(outsider), None);
        assert_eq!(dealt(&game), expected);
    }

    #[test]
    fn start_rejects_invalid_setup() {
        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(
            Game::start(&ids(4), &[], RoomSettings::default(), &mut rng).map(|_| ()),
            Err(GameError::NotEnoughPlayers { min: 5, players: 4 })
        );
    }

    #[test]
    fn start_begins_with_role_reveal() {
        let mut rng = StdRng::seed_from_u64(3);
        let game = Game::start(&ids(9), &[], RoomSettings::default(), &mut rng).expect("hợp lệ");
        assert_eq!(game.phase().kind(), PhaseKind::RoleReveal);
    }

    #[test]
    fn lover_of_returns_partner() {
        let (mut game, ids) = Game::for_test(
            &[
                Role::Werewolf,
                Role::Villager,
                Role::Villager,
                Role::Villager,
                Role::Seer,
            ],
            RoomSettings::default(),
        );
        game.lovers = Some([ids[0], ids[1]]);
        assert_eq!(game.lover_of(ids[0]), Some(ids[1]));
        assert_eq!(game.lover_of(ids[1]), Some(ids[0]));
        assert_eq!(game.lover_of(ids[2]), None);
    }

    const EVERY_ROLE: [Role; 17] = [
        Role::Werewolf,
        Role::Villager,
        Role::Seer,
        Role::Guard,
        Role::Witch,
        Role::Hunter,
        Role::Cupid,
        Role::HalfWolf,
        Role::Fool,
        Role::Traitor,
        Role::BearTamer,
        Role::Elder,
        Role::Piper,
        Role::BeastHunter,
        Role::Headhunter,
        Role::WolfShaman,
        Role::AlphaWolf,
    ];

    #[test]
    fn headhunter_target_is_always_on_the_village_side_and_can_be_any_of_them() {
        let mut targeted = BTreeSet::new();
        for seed in 0..500 {
            let (mut game, _) = Game::for_test(&EVERY_ROLE, RoomSettings::default());
            game.assign_headhunter_target(&mut StdRng::seed_from_u64(seed));
            let contract = game.headhunter().expect("có Thợ săn người");
            assert!(!contract.joined_village);
            assert_eq!(
                game.take_log(),
                [LogEntry::HeadhunterTarget {
                    target: contract.target
                }]
            );
            targeted.insert(game.role_of(contract.target).expect("có trong ván"));
        }
        assert_eq!(
            targeted,
            BTreeSet::from([
                Role::Villager,
                Role::Seer,
                Role::Guard,
                Role::Witch,
                Role::Hunter,
                Role::Cupid,
                Role::HalfWolf,
                Role::BearTamer,
                Role::Elder,
                Role::BeastHunter,
            ])
        );
    }

    #[test]
    fn no_target_is_picked_without_a_headhunter() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut game =
            Game::start(&ids(9), &[], RoomSettings::default(), &mut rng).expect("hợp lệ");
        assert_eq!(game.headhunter(), None);
        assert!(game.take_log().is_empty());
    }
}
