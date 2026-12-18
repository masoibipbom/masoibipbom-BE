use std::collections::HashMap;

use rand::{
    Rng,
    seq::{IndexedRandom, SliceRandom},
};

use super::{disguise::Disguise, game::player::PlayerId};

pub const FAKE_NAMES: [&str; 20] = [
    "tao",
    "thằng đó",
    "nhỏ kia kìa",
    "mày",
    "bố",
    "ông nội",
    "bà già",
    "con kia",
    "đứa nào đó",
    "khứa này",
    "đại ca",
    "chị đại",
    "thằng nhóc",
    "hàng xóm",
    "người lạ",
    "sếp",
    "bồ tèo",
    "em út",
    "anh hai",
    "người yêu cũ",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretMode {
    ShuffleNames,
    FakeNames,
    Spin,
    LoneAlpha,
}

impl SecretMode {
    pub const ALL: [Self; 4] = [
        Self::ShuffleNames,
        Self::FakeNames,
        Self::Spin,
        Self::LoneAlpha,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ShuffleNames => "shuffle_names",
            Self::FakeNames => "fake_names",
            Self::Spin => "spin",
            Self::LoneAlpha => "lone_alpha",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretPool {
    pub shuffle_names: bool,
    pub fake_names: bool,
    pub spin: bool,
    pub lone_alpha: bool,
}

impl Default for SecretPool {
    fn default() -> Self {
        Self::all()
    }
}

impl SecretPool {
    pub fn all() -> Self {
        Self {
            shuffle_names: true,
            fake_names: true,
            spin: true,
            lone_alpha: true,
        }
    }

    pub fn contains(self, mode: SecretMode) -> bool {
        match mode {
            SecretMode::ShuffleNames => self.shuffle_names,
            SecretMode::FakeNames => self.fake_names,
            SecretMode::Spin => self.spin,
            SecretMode::LoneAlpha => self.lone_alpha,
        }
    }

    pub fn enabled(self) -> impl Iterator<Item = SecretMode> {
        SecretMode::ALL
            .into_iter()
            .filter(move |&mode| self.contains(mode))
    }

    pub fn is_empty(self) -> bool {
        self.enabled().next().is_none()
    }

    pub fn draw<R>(self, rng: &mut R) -> Option<SecretMode>
    where
        R: Rng + ?Sized,
    {
        let modes: Vec<SecretMode> = self.enabled().collect();
        modes.choose(rng).copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SecretPoolPatch {
    pub shuffle_names: Option<bool>,
    pub fake_names: Option<bool>,
    pub spin: Option<bool>,
    pub lone_alpha: Option<bool>,
}

impl SecretPoolPatch {
    pub fn apply_to(self, base: SecretPool) -> SecretPool {
        SecretPool {
            shuffle_names: self.shuffle_names.unwrap_or(base.shuffle_names),
            fake_names: self.fake_names.unwrap_or(base.fake_names),
            spin: self.spin.unwrap_or(base.spin),
            lone_alpha: self.lone_alpha.unwrap_or(base.lone_alpha),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeNames {
    names: HashMap<PlayerId, &'static str>,
}

impl FakeNames {
    pub fn generate<R>(players: &[PlayerId], real_names: &[&str], rng: &mut R) -> Self
    where
        R: Rng + ?Sized,
    {
        let real: Vec<String> = real_names.iter().map(|name| name.to_lowercase()).collect();
        let (mut fresh, mut clashing): (Vec<&'static str>, Vec<&'static str>) = FAKE_NAMES
            .into_iter()
            .partition(|fake| !real.contains(&fake.to_lowercase()));
        fresh.shuffle(rng);
        clashing.shuffle(rng);
        let names = players
            .iter()
            .copied()
            .zip(fresh.into_iter().chain(clashing))
            .collect();
        Self { names }
    }

    pub fn name_of(&self, id: PlayerId) -> Option<&'static str> {
        self.names.get(&id).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretRun {
    ShuffleNames(Disguise),
    FakeNames(FakeNames),
    Spin,
    LoneAlpha,
}

impl SecretRun {
    pub fn draw<R>(pool: SecretPool, players: &[(PlayerId, &str)], rng: &mut R) -> Option<Self>
    where
        R: Rng + ?Sized,
    {
        let mode = pool.draw(rng)?;
        Some(Self::for_mode(mode, players, rng))
    }

    pub fn for_mode<R>(mode: SecretMode, players: &[(PlayerId, &str)], rng: &mut R) -> Self
    where
        R: Rng + ?Sized,
    {
        let ids: Vec<PlayerId> = players.iter().map(|&(id, _)| id).collect();
        match mode {
            SecretMode::ShuffleNames => Self::ShuffleNames(Disguise::generate(&ids, rng)),
            SecretMode::FakeNames => {
                let names: Vec<&str> = players.iter().map(|&(_, name)| name).collect();
                Self::FakeNames(FakeNames::generate(&ids, &names, rng))
            }
            SecretMode::Spin => Self::Spin,
            SecretMode::LoneAlpha => Self::LoneAlpha,
        }
    }

    pub fn mode(&self) -> SecretMode {
        match self {
            Self::ShuffleNames(_) => SecretMode::ShuffleNames,
            Self::FakeNames(_) => SecretMode::FakeNames,
            Self::Spin => SecretMode::Spin,
            Self::LoneAlpha => SecretMode::LoneAlpha,
        }
    }

    pub fn disguise(&self) -> Option<&Disguise> {
        match self {
            Self::ShuffleNames(disguise) => Some(disguise),
            Self::FakeNames(_) | Self::Spin | Self::LoneAlpha => None,
        }
    }

    pub fn fake_names(&self) -> Option<&FakeNames> {
        match self {
            Self::ShuffleNames(_) | Self::Spin | Self::LoneAlpha => None,
            Self::FakeNames(names) => Some(names),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::domain::game::settings::MAX_PLAYERS;

    fn ids(count: usize) -> Vec<PlayerId> {
        (0..count).map(|_| PlayerId::generate()).collect()
    }

    #[test]
    fn fake_name_list_is_long_enough_unique_and_not_blank() {
        assert!(FAKE_NAMES.len() >= usize::from(MAX_PLAYERS));
        let unique: BTreeSet<String> = FAKE_NAMES.iter().map(|name| name.to_lowercase()).collect();
        assert_eq!(unique.len(), FAKE_NAMES.len());
        assert!(FAKE_NAMES.iter().all(|name| !name.trim().is_empty()));
    }

    #[test]
    fn every_player_gets_a_distinct_fake_name() {
        let players = ids(usize::from(MAX_PLAYERS));
        for seed in 0..50 {
            let fakes = FakeNames::generate(&players, &[], &mut StdRng::seed_from_u64(seed));
            let names: BTreeSet<&str> = players
                .iter()
                .map(|&id| fakes.name_of(id).expect("có tên giả"))
                .collect();
            assert_eq!(names.len(), players.len());
        }
        let fakes = FakeNames::generate(&players, &[], &mut StdRng::seed_from_u64(0));
        assert_eq!(fakes.name_of(PlayerId::generate()), None);
    }

    #[test]
    fn fake_names_avoid_real_nicknames_when_possible() {
        let players = ids(5);
        for seed in 0..50 {
            let fakes =
                FakeNames::generate(&players, &["Bố", "TAO"], &mut StdRng::seed_from_u64(seed));
            for &id in &players {
                let name = fakes.name_of(id).expect("có tên giả");
                assert!(name != "bố" && name != "tao", "{name}");
            }
        }
    }

    #[test]
    fn clashing_names_are_reused_only_when_fresh_ones_run_out() {
        let players = ids(15);
        let real: Vec<&str> = FAKE_NAMES[..10].to_vec();
        let fakes = FakeNames::generate(&players, &real, &mut StdRng::seed_from_u64(4));
        let used: Vec<&str> = players
            .iter()
            .map(|&id| fakes.name_of(id).expect("có tên giả"))
            .collect();
        let fresh_used = used.iter().filter(|name| !real.contains(name)).count();
        assert_eq!(fresh_used, 10, "dùng hết 10 tên không trùng trước");
    }

    #[test]
    fn draw_picks_only_enabled_modes_and_each_of_them() {
        let only_fake = SecretPool {
            shuffle_names: false,
            fake_names: true,
            spin: false,
            lone_alpha: false,
        };
        let mut rng = StdRng::seed_from_u64(2);
        for _ in 0..20 {
            assert_eq!(only_fake.draw(&mut rng), Some(SecretMode::FakeNames));
        }
        let drawn: BTreeSet<&str> = (0..100)
            .filter_map(|_| SecretPool::all().draw(&mut rng))
            .map(SecretMode::as_str)
            .collect();
        assert_eq!(
            drawn,
            BTreeSet::from(["fake_names", "lone_alpha", "shuffle_names", "spin"])
        );
        let empty = SecretPool {
            shuffle_names: false,
            fake_names: false,
            spin: false,
            lone_alpha: false,
        };
        assert!(empty.is_empty());
        assert_eq!(empty.draw(&mut rng), None);
    }

    #[test]
    fn run_follows_the_drawn_mode() {
        let players: Vec<(PlayerId, &str)> = ids(5).into_iter().map(|id| (id, "Ai")).collect();
        let mut rng = StdRng::seed_from_u64(9);
        let fake_only = SecretPool {
            shuffle_names: false,
            fake_names: true,
            spin: false,
            lone_alpha: false,
        };
        let run = SecretRun::draw(fake_only, &players, &mut rng).expect("có mode");
        assert_eq!(run.mode(), SecretMode::FakeNames);
        assert!(run.disguise().is_none());
        assert!(run.fake_names().is_some());
        let shuffle_only = SecretPool {
            shuffle_names: true,
            fake_names: false,
            spin: false,
            lone_alpha: false,
        };
        let run = SecretRun::draw(shuffle_only, &players, &mut rng).expect("có mode");
        assert_eq!(run.mode(), SecretMode::ShuffleNames);
        assert!(run.disguise().is_some());
        assert!(run.fake_names().is_none());
        let spin_only = SecretPool {
            shuffle_names: false,
            fake_names: false,
            spin: true,
            lone_alpha: false,
        };
        let run = SecretRun::draw(spin_only, &players, &mut rng).expect("có mode");
        assert_eq!(run, SecretRun::Spin);
        assert!(run.disguise().is_none() && run.fake_names().is_none());
    }

    #[test]
    fn pool_patch_changes_only_given_modes() {
        let patch = SecretPoolPatch {
            fake_names: Some(false),
            ..SecretPoolPatch::default()
        };
        assert_eq!(
            patch.apply_to(SecretPool::all()),
            SecretPool {
                shuffle_names: true,
                fake_names: false,
                spin: true,
                lone_alpha: true,
            }
        );
    }
}
