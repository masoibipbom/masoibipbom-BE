use std::ops::RangeInclusive;

use super::{
    GameError,
    role::{Role, RoleToggles, RoleTogglesPatch},
};
use crate::domain::secret::{SecretPool, SecretPoolPatch};

pub const MIN_PLAYERS: u8 = 5;
pub const MAX_PLAYERS: u8 = 15;
pub const MIN_WOLVES: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModeratorMode {
    HostPlays,
    HostSpectates,
    #[default]
    Auto,
}

impl ModeratorMode {
    pub fn host_is_player(self) -> bool {
        self != Self::HostSpectates
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleSelection {
    Suggested,
    Custom(RoleToggles),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RolesPatch {
    Suggested,
    Custom(RoleTogglesPatch),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SettingsPatch {
    pub max_players: Option<u8>,
    pub moderator_mode: Option<ModeratorMode>,
    pub roles: Option<RolesPatch>,
    pub wolves: Option<u8>,
    pub night_step_secs: Option<u16>,
    pub discussion_secs: Option<u16>,
    pub vote_secs: Option<u16>,
    pub reveal_role_on_death: Option<bool>,
    pub witch_sees_bite_after_save: Option<bool>,
    pub announce_suspects: Option<bool>,
    pub secret_mode: Option<bool>,
    pub secret_pool: Option<SecretPoolPatch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomSettings {
    max_players: u8,
    moderator_mode: ModeratorMode,
    roles: RoleSelection,
    wolves: Option<u8>,
    night_step_secs: u16,
    discussion_secs: u16,
    vote_secs: u16,
    reveal_role_on_death: bool,
    witch_sees_bite_after_save: bool,
    announce_suspects: bool,
    secret_mode: bool,
    secret_pool: SecretPool,
}

impl Default for RoomSettings {
    fn default() -> Self {
        Self {
            max_players: MAX_PLAYERS,
            moderator_mode: ModeratorMode::default(),
            roles: RoleSelection::Suggested,
            wolves: None,
            night_step_secs: 25,
            discussion_secs: 180,
            vote_secs: 30,
            reveal_role_on_death: false,
            witch_sees_bite_after_save: true,
            announce_suspects: true,
            secret_mode: false,
            secret_pool: SecretPool::all(),
        }
    }
}

impl RoomSettings {
    pub const MAX_PLAYERS_RANGE: RangeInclusive<u8> = MIN_PLAYERS..=MAX_PLAYERS;
    pub const WOLVES_RANGE: RangeInclusive<u8> = MIN_WOLVES..=max_wolves_for(MAX_PLAYERS);
    pub const NIGHT_STEP_SECS_RANGE: RangeInclusive<u16> = 10..=120;
    pub const DISCUSSION_SECS_RANGE: RangeInclusive<u16> = 30..=900;
    pub const VOTE_SECS_RANGE: RangeInclusive<u16> = 10..=120;

    pub fn max_players(&self) -> u8 {
        self.max_players
    }

    pub fn moderator_mode(&self) -> ModeratorMode {
        self.moderator_mode
    }

    pub fn role_selection(&self) -> RoleSelection {
        self.roles
    }

    pub fn roles_customized(&self) -> bool {
        matches!(self.roles, RoleSelection::Custom(_))
    }

    pub fn wolves_customized(&self) -> bool {
        self.wolves.is_some()
    }

    pub fn wolves(&self, players: u8) -> u8 {
        self.wolves.unwrap_or_else(|| wolves_for(players))
    }

    pub fn night_step_secs(&self) -> u16 {
        self.night_step_secs
    }

    pub fn discussion_secs(&self) -> u16 {
        self.discussion_secs
    }

    pub fn vote_secs(&self) -> u16 {
        self.vote_secs
    }

    pub fn reveal_role_on_death(&self) -> bool {
        self.reveal_role_on_death
    }

    pub fn witch_sees_bite_after_save(&self) -> bool {
        self.witch_sees_bite_after_save
    }

    pub fn announce_suspects(&self) -> bool {
        self.announce_suspects
    }

    pub fn secret_mode(&self) -> bool {
        self.secret_mode
    }

    pub fn secret_pool(&self) -> SecretPool {
        self.secret_pool
    }

    pub fn player_count(&self, members: u8) -> u8 {
        if self.moderator_mode.host_is_player() {
            members
        } else {
            members.saturating_sub(1)
        }
    }

    pub fn roles_for(&self, players: u8) -> RoleToggles {
        match self.roles {
            RoleSelection::Suggested => suggested_roles(players),
            RoleSelection::Custom(toggles) => toggles,
        }
    }

    pub fn apply(&mut self, patch: SettingsPatch, members: u8) -> Result<(), GameError> {
        let mut next = *self;

        if let Some(value) = patch.max_players {
            next.max_players = in_range("max_players", value, Self::MAX_PLAYERS_RANGE)?;
        }
        if let Some(mode) = patch.moderator_mode {
            next.moderator_mode = mode;
        }
        if let Some(value) = patch.night_step_secs {
            next.night_step_secs = in_range("night_step_secs", value, Self::NIGHT_STEP_SECS_RANGE)?;
        }
        if let Some(value) = patch.discussion_secs {
            next.discussion_secs = in_range("discussion_secs", value, Self::DISCUSSION_SECS_RANGE)?;
        }
        if let Some(value) = patch.vote_secs {
            next.vote_secs = in_range("vote_secs", value, Self::VOTE_SECS_RANGE)?;
        }
        if let Some(value) = patch.reveal_role_on_death {
            next.reveal_role_on_death = value;
        }
        if let Some(value) = patch.witch_sees_bite_after_save {
            next.witch_sees_bite_after_save = value;
        }
        if let Some(value) = patch.announce_suspects {
            next.announce_suspects = value;
        }
        if let Some(pool) = patch.secret_pool {
            next.secret_pool = pool.apply_to(next.secret_pool);
        }
        if let Some(value) = patch.secret_mode {
            next.secret_mode = value;
            if value && patch.secret_pool.is_none() && next.secret_pool.is_empty() {
                next.secret_pool = SecretPool::all();
            }
        }
        if next.secret_pool.is_empty() {
            next.secret_mode = false;
        }

        let players = next.player_count(members);
        if let Some(roles) = patch.roles {
            next.roles = match roles {
                RolesPatch::Suggested => RoleSelection::Suggested,
                RolesPatch::Custom(partial) => {
                    RoleSelection::Custom(partial.apply_to(self.roles_for(players)))
                }
            };
        }
        if patch.roles == Some(RolesPatch::Suggested) {
            next.wolves = None;
        }
        if let Some(value) = patch.wolves {
            next.wolves = Some(in_range("wolves", value, Self::WOLVES_RANGE)?);
        }
        if players > next.max_players {
            return Err(GameError::MaxPlayersBelowPlayerCount {
                max_players: next.max_players,
                players,
            });
        }

        *self = next;
        Ok(())
    }

    pub fn role_setup(&self, players: u8) -> Result<RoleSetup, GameError> {
        if players < MIN_PLAYERS {
            return Err(GameError::NotEnoughPlayers {
                min: MIN_PLAYERS,
                players,
            });
        }
        if players > self.max_players {
            return Err(GameError::MaxPlayersBelowPlayerCount {
                max_players: self.max_players,
                players,
            });
        }

        let wolves = self.wolves(players);
        let max = max_wolves_for(players);
        if wolves > max {
            return Err(GameError::TooManyWolves {
                wolves,
                max,
                players,
            });
        }
        let specials = self.roles_for(players);
        if specials.wolf_count() > wolves {
            return Err(GameError::WolfRolesExceedWolves {
                wolf_roles: specials.wolf_count(),
                wolves,
            });
        }
        if wolves + specials.non_wolf_count() > players - 1 {
            return Err(GameError::NoVillagerLeft {
                wolves,
                specials: specials.non_wolf_count(),
                players,
            });
        }

        Ok(RoleSetup {
            wolves,
            specials,
            villagers: players - wolves - specials.non_wolf_count(),
        })
    }

    pub fn preview(&self, players: u8) -> RolePreview {
        let players = players.max(MIN_PLAYERS);
        let wolves = self.wolves(players);
        let specials = self.roles_for(players);
        RolePreview {
            wolves,
            max_wolves: max_wolves_for(players),
            specials,
            villagers: players.saturating_sub(wolves + specials.non_wolf_count()),
            valid: self.role_setup(players).is_ok(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RolePreview {
    pub wolves: u8,
    pub max_wolves: u8,
    pub specials: RoleToggles,
    pub villagers: u8,
    pub valid: bool,
}

impl RolePreview {
    pub fn contains(&self, role: Role) -> bool {
        match role {
            Role::Werewolf => self.wolves > self.specials.wolf_count(),
            Role::Villager => self.villagers > 0,
            special => self.specials.enabled().any(|enabled| enabled == special),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleSetup {
    pub wolves: u8,
    pub specials: RoleToggles,
    pub villagers: u8,
}

impl RoleSetup {
    pub fn player_count(&self) -> u8 {
        self.wolves + self.specials.non_wolf_count() + self.villagers
    }

    pub fn deck(&self) -> Vec<Role> {
        let mut deck = Vec::with_capacity(usize::from(self.player_count()));
        deck.extend(std::iter::repeat_n(
            Role::Werewolf,
            usize::from(self.wolves.saturating_sub(self.specials.wolf_count())),
        ));
        deck.extend(self.specials.enabled());
        deck.extend(std::iter::repeat_n(
            Role::Villager,
            usize::from(self.villagers),
        ));
        deck
    }
}

pub fn wolves_for(players: u8) -> u8 {
    match players {
        ..=6 => 1,
        7..=10 => 2,
        _ => 3,
    }
}

pub const fn max_wolves_for(players: u8) -> u8 {
    players.saturating_sub(1) / 2
}

pub fn suggested_roles(players: u8) -> RoleToggles {
    RoleToggles {
        seer: true,
        guard: true,
        witch: players >= 6,
        hunter: players >= 8,
        cupid: players >= 9,
        half_wolf: false,
        fool: false,
        traitor: false,
        bear_tamer: false,
        elder: false,
        piper: false,
        beast_hunter: false,
        headhunter: false,
        detective: false,
        wolf_shaman: false,
        alpha_wolf: false,
        priest: false,
    }
}

fn in_range<T>(field: &'static str, value: T, range: RangeInclusive<T>) -> Result<T, GameError>
where
    T: PartialOrd + Copy + Into<u32>,
{
    if range.contains(&value) {
        Ok(value)
    } else {
        Err(GameError::SettingOutOfRange {
            field,
            min: (*range.start()).into(),
            max: (*range.end()).into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toggles(seer: bool, guard: bool, witch: bool, hunter: bool, cupid: bool) -> RoleToggles {
        RoleToggles {
            seer,
            guard,
            witch,
            hunter,
            cupid,
            half_wolf: false,
            fool: false,
            traitor: false,
            bear_tamer: false,
            elder: false,
            piper: false,
            beast_hunter: false,
            headhunter: false,
            detective: false,
            wolf_shaman: false,
            alpha_wolf: false,
            priest: false,
        }
    }

    #[test]
    fn suggested_setup_matches_rules_table() {
        let table = [
            (5, 1, toggles(true, true, false, false, false), 2),
            (6, 1, toggles(true, true, true, false, false), 2),
            (7, 2, toggles(true, true, true, false, false), 2),
            (8, 2, toggles(true, true, true, true, false), 2),
            (9, 2, toggles(true, true, true, true, true), 2),
            (10, 2, toggles(true, true, true, true, true), 3),
            (11, 3, toggles(true, true, true, true, true), 3),
            (15, 3, toggles(true, true, true, true, true), 7),
        ];
        let settings = RoomSettings::default();
        for (players, wolves, specials, villagers) in table {
            let setup = settings.role_setup(players).expect("bộ gợi ý luôn hợp lệ");
            assert_eq!(
                setup,
                RoleSetup {
                    wolves,
                    specials,
                    villagers
                },
                "{players} người"
            );
            assert_eq!(setup.deck().len(), usize::from(players));
        }
    }

    #[test]
    fn suggested_setup_is_valid_for_every_player_count() {
        let settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            let setup = settings.role_setup(players).expect("hợp lệ");
            assert!(setup.villagers >= 1, "{players} người");
            assert_eq!(setup.player_count(), players);
        }
    }

    #[test]
    fn below_five_players_shows_five_player_setup() {
        assert_eq!(wolves_for(3), wolves_for(5));
        assert_eq!(suggested_roles(3), suggested_roles(5));
    }

    #[test]
    fn deck_contains_each_role_once_per_slot() {
        let setup = RoomSettings::default().role_setup(9).expect("hợp lệ");
        let deck = setup.deck();
        let count = |role| deck.iter().filter(|&&r| r == role).count();
        assert_eq!(count(Role::Werewolf), 2);
        assert_eq!(count(Role::Villager), 2);
        for role in [
            Role::Seer,
            Role::Guard,
            Role::Witch,
            Role::Hunter,
            Role::Cupid,
        ] {
            assert_eq!(count(role), 1, "{role:?}");
        }
    }

    #[test]
    fn start_needs_five_players() {
        assert_eq!(
            RoomSettings::default().role_setup(4),
            Err(GameError::NotEnoughPlayers { min: 5, players: 4 })
        );
    }

    #[test]
    fn custom_roles_must_leave_one_villager() {
        let mut settings = RoomSettings::default();
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                witch: Some(true),
                hunter: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings
            .apply(patch, 5)
            .expect("không kiểm tra bộ vai lúc chỉnh");
        assert_eq!(
            settings.role_setup(5),
            Err(GameError::NoVillagerLeft {
                wolves: 1,
                specials: 4,
                players: 5
            })
        );
        let setup = settings.role_setup(6).expect("hợp lệ");
        assert_eq!(setup.villagers, 1);
    }

    #[test]
    fn preview_contains_only_roles_in_the_deck() {
        let settings = RoomSettings::default();
        let five = settings.preview(5);
        assert!(five.contains(Role::Werewolf));
        assert!(five.contains(Role::Villager));
        assert!(five.contains(Role::Seer));
        assert!(!five.contains(Role::Witch));
        assert!(!five.contains(Role::Piper));
        assert!(settings.preview(6).contains(Role::Witch));

        let mut alpha_only = RoomSettings::default();
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                alpha_wolf: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        alpha_only.apply(patch, 5).expect("hợp lệ");
        let preview = alpha_only.preview(5);
        assert!(preview.contains(Role::AlphaWolf));
        assert!(
            !preview.contains(Role::Werewolf),
            "Sói duy nhất là Sói Đầu Đàn"
        );
    }

    #[test]
    fn suggested_roles_follow_player_count_until_customized() {
        let mut settings = RoomSettings::default();
        assert!(!settings.roles_customized());
        assert!(!settings.roles_for(5).cupid);
        assert!(settings.roles_for(9).cupid);

        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                guard: Some(false),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 5).expect("hợp lệ");
        assert!(settings.roles_customized());
        let custom = toggles(true, false, false, false, false);
        assert_eq!(settings.roles_for(5), custom);
        assert_eq!(settings.roles_for(9), custom, "không tự cập nhật nữa");

        let reset = SettingsPatch {
            roles: Some(RolesPatch::Suggested),
            ..SettingsPatch::default()
        };
        settings.apply(reset, 5).expect("hợp lệ");
        assert!(!settings.roles_customized());
        assert_eq!(settings.roles_for(9), suggested_roles(9));
    }

    #[test]
    fn rejects_out_of_range_values_without_changing_anything() {
        let cases = [
            (
                SettingsPatch {
                    max_players: Some(4),
                    ..SettingsPatch::default()
                },
                "max_players",
            ),
            (
                SettingsPatch {
                    max_players: Some(16),
                    ..SettingsPatch::default()
                },
                "max_players",
            ),
            (
                SettingsPatch {
                    night_step_secs: Some(9),
                    ..SettingsPatch::default()
                },
                "night_step_secs",
            ),
            (
                SettingsPatch {
                    discussion_secs: Some(901),
                    ..SettingsPatch::default()
                },
                "discussion_secs",
            ),
            (
                SettingsPatch {
                    vote_secs: Some(121),
                    ..SettingsPatch::default()
                },
                "vote_secs",
            ),
            (
                SettingsPatch {
                    wolves: Some(0),
                    ..SettingsPatch::default()
                },
                "wolves",
            ),
            (
                SettingsPatch {
                    wolves: Some(8),
                    ..SettingsPatch::default()
                },
                "wolves",
            ),
        ];
        for (patch, expected_field) in cases {
            let mut settings = RoomSettings::default();
            let patch = SettingsPatch {
                reveal_role_on_death: Some(true),
                ..patch
            };
            match settings.apply(patch, 5) {
                Err(GameError::SettingOutOfRange { field, .. }) => {
                    assert_eq!(field, expected_field);
                }
                other => panic!("{expected_field}: kết quả không mong đợi {other:?}"),
            }
            assert_eq!(settings, RoomSettings::default());
        }
    }

    #[test]
    fn accepts_boundary_values() {
        let mut settings = RoomSettings::default();
        let patch = SettingsPatch {
            max_players: Some(5),
            moderator_mode: Some(ModeratorMode::HostPlays),
            night_step_secs: Some(10),
            discussion_secs: Some(900),
            vote_secs: Some(120),
            reveal_role_on_death: Some(true),
            witch_sees_bite_after_save: Some(false),
            announce_suspects: Some(false),
            roles: None,
            wolves: Some(7),
            secret_mode: Some(true),
            secret_pool: None,
        };
        settings.apply(patch, 5).expect("hợp lệ");
        assert_eq!(settings.max_players(), 5);
        assert_eq!(settings.wolves(15), 7);
        assert_eq!(settings.moderator_mode(), ModeratorMode::HostPlays);
        assert_eq!(settings.night_step_secs(), 10);
        assert_eq!(settings.discussion_secs(), 900);
        assert_eq!(settings.vote_secs(), 120);
        assert!(settings.reveal_role_on_death());
        assert!(!settings.witch_sees_bite_after_save());
        assert!(!settings.announce_suspects());
        assert!(settings.secret_mode());
        assert_eq!(settings.secret_pool(), SecretPool::all());
    }

    #[test]
    fn preview_uses_five_players_below_minimum() {
        let settings = RoomSettings::default();
        let preview = settings.preview(2);
        assert_eq!(preview, settings.preview(5));
        assert_eq!(preview.wolves, 1);
        assert_eq!(preview.specials, suggested_roles(5));
        assert_eq!(preview.villagers, 2);
        assert!(preview.valid);
    }

    #[test]
    fn preview_flags_invalid_custom_roles() {
        let mut settings = RoomSettings::default();
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                witch: Some(true),
                hunter: Some(true),
                cupid: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 5).expect("chỉnh được");
        let preview = settings.preview(5);
        assert!(!preview.valid);
        assert_eq!(preview.villagers, 0);
        assert!(!settings.preview(7).valid);
        assert!(settings.preview(8).valid);
    }

    #[test]
    fn extra_rules_are_on_by_default() {
        assert!(!RoomSettings::default().secret_mode());
        assert_eq!(RoomSettings::default().secret_pool(), SecretPool::all());
        assert!(RoomSettings::default().witch_sees_bite_after_save());
        assert!(RoomSettings::default().announce_suspects());
    }

    fn secret(
        mode: Option<bool>,
        shuffle: Option<bool>,
        fake: Option<bool>,
        rest: Option<bool>,
    ) -> SettingsPatch {
        let pool =
            (shuffle.is_some() || fake.is_some() || rest.is_some()).then_some(SecretPoolPatch {
                shuffle_names: shuffle,
                fake_names: fake,
                spin: rest,
                lone_alpha: rest,
            });
        SettingsPatch {
            secret_mode: mode,
            secret_pool: pool,
            ..SettingsPatch::default()
        }
    }

    #[test]
    fn turning_off_the_last_secret_mode_turns_secret_mode_off() {
        let mut settings = RoomSettings::default();
        settings
            .apply(secret(Some(true), None, Some(false), Some(false)), 5)
            .expect("hợp lệ");
        assert!(settings.secret_mode());
        settings
            .apply(secret(None, Some(false), None, None), 5)
            .expect("hợp lệ");
        assert!(!settings.secret_mode());
        assert!(settings.secret_pool().is_empty());
    }

    #[test]
    fn turning_secret_mode_on_with_an_empty_pool_refills_the_pool() {
        let mut settings = RoomSettings::default();
        settings
            .apply(secret(None, Some(false), Some(false), Some(false)), 5)
            .expect("hợp lệ");
        settings
            .apply(secret(Some(true), None, None, None), 5)
            .expect("hợp lệ");
        assert!(settings.secret_mode());
        assert_eq!(settings.secret_pool(), SecretPool::all());

        let mut settings = RoomSettings::default();
        settings
            .apply(secret(Some(true), Some(false), Some(false), Some(false)), 5)
            .expect("hợp lệ");
        assert!(
            !settings.secret_mode(),
            "tắt hết mode cùng lúc thì túi mù tắt"
        );
    }

    #[test]
    fn max_players_cannot_go_below_current_players() {
        let mut settings = RoomSettings::default();
        let patch = SettingsPatch {
            max_players: Some(8),
            ..SettingsPatch::default()
        };
        assert_eq!(
            settings.apply(patch, 10),
            Err(GameError::MaxPlayersBelowPlayerCount {
                max_players: 8,
                players: 10
            })
        );
        assert_eq!(settings.max_players(), MAX_PLAYERS);
        settings
            .apply(patch, 8)
            .expect("bằng số người hiện có thì được");
    }

    #[test]
    fn spectating_host_is_not_counted_as_player() {
        let mut settings = RoomSettings::default();
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        settings
            .apply(spectate, 16)
            .expect("15 người chơi + quản trò đứng ngoài");
        assert_eq!(settings.player_count(16), 15);

        let play = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostPlays),
            ..SettingsPatch::default()
        };
        assert_eq!(
            settings.apply(play, 16),
            Err(GameError::MaxPlayersBelowPlayerCount {
                max_players: 15,
                players: 16
            })
        );
        assert_eq!(settings.moderator_mode(), ModeratorMode::HostSpectates);
    }

    fn with_wolves(wolves: u8) -> RoomSettings {
        let mut settings = RoomSettings::default();
        let patch = SettingsPatch {
            wolves: Some(wolves),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 5).expect("trong khoảng cho phép");
        settings
    }

    #[test]
    fn six_players_can_play_with_two_wolves() {
        let settings = with_wolves(2);
        assert!(settings.wolves_customized());
        assert!(!settings.roles_customized(), "bộ vai vẫn theo gợi ý");
        let setup = settings.role_setup(6).expect("hợp lệ");
        assert_eq!(
            setup,
            RoleSetup {
                wolves: 2,
                specials: suggested_roles(6),
                villagers: 1
            }
        );
        let wolves = setup
            .deck()
            .iter()
            .filter(|&&role| role == Role::Werewolf)
            .count();
        assert_eq!(wolves, 2);
        assert_eq!(setup.deck().len(), 6);
    }

    #[test]
    fn wolves_must_be_fewer_than_half_of_the_players() {
        for (players, max) in [(5, 2), (6, 2), (7, 3), (8, 3), (9, 4), (10, 4), (15, 7)] {
            assert_eq!(max_wolves_for(players), max, "{players} người");
            assert!(max < players - max, "{players} người: Sói không thắng ngay");
        }
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(wolves_for(players) <= max_wolves_for(players));
        }
        assert_eq!(
            with_wolves(3).role_setup(6),
            Err(GameError::TooManyWolves {
                wolves: 3,
                max: 2,
                players: 6
            })
        );
        let preview = with_wolves(3).preview(6);
        assert!(!preview.valid);
        assert_eq!((preview.wolves, preview.max_wolves), (3, 2));
    }

    #[test]
    fn chosen_wolves_stay_until_the_suggested_setup_is_restored() {
        let mut settings = with_wolves(2);
        assert_eq!(settings.wolves(5), 2);
        assert_eq!(settings.wolves(12), 2, "không tự cập nhật nữa");

        let toggle = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                witch: Some(false),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(toggle, 6).expect("hợp lệ");
        assert!(settings.wolves_customized(), "đổi vai không đụng số Sói");

        let reset = SettingsPatch {
            roles: Some(RolesPatch::Suggested),
            ..SettingsPatch::default()
        };
        settings.apply(reset, 6).expect("hợp lệ");
        assert!(!settings.wolves_customized());
        assert_eq!(settings.wolves(6), 1);
        assert_eq!(settings.wolves(12), 3);
    }

    #[test]
    fn fool_is_off_until_the_host_enables_it() {
        let mut settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(!settings.roles_for(players).fool, "{players} người");
        }
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                fool: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 5).expect("hợp lệ");
        let setup = settings.role_setup(5).expect("còn 1 Dân");
        assert_eq!(setup.villagers, 1);
        let fools = setup.deck().iter().filter(|&&r| r == Role::Fool).count();
        assert_eq!(fools, 1);
    }

    #[test]
    fn traitor_bear_tamer_and_elder_are_off_until_enabled_and_count_as_specials() {
        let mut settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            let roles = settings.roles_for(players);
            assert!(
                !roles.traitor && !roles.bear_tamer && !roles.elder,
                "{players} người"
            );
        }
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                seer: Some(false),
                guard: Some(false),
                traitor: Some(true),
                bear_tamer: Some(true),
                elder: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 5).expect("hợp lệ");
        let setup = settings
            .role_setup(5)
            .expect("1 Sói + 3 vai đặc biệt, còn 1 Dân");
        assert_eq!(setup.wolves, 1);
        assert_eq!(setup.villagers, 1);
        let deck = setup.deck();
        for role in [Role::Traitor, Role::BearTamer, Role::Elder] {
            assert_eq!(deck.iter().filter(|&&r| r == role).count(), 1, "{role:?}");
        }

        let one_more = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                seer: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(one_more, 5).expect("lúc chỉnh luôn nhận");
        assert_eq!(
            settings.role_setup(5),
            Err(GameError::NoVillagerLeft {
                wolves: 1,
                specials: 4,
                players: 5
            })
        );
    }

    #[test]
    fn piper_is_off_until_enabled_and_counts_as_a_special() {
        let mut settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(!settings.roles_for(players).piper, "{players} người");
        }
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                piper: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 5).expect("hợp lệ");
        let setup = settings
            .role_setup(5)
            .expect("1 Sói + 3 vai đặc biệt, còn 1 Dân");
        assert_eq!((setup.wolves, setup.villagers), (1, 1));
        assert!(setup.deck().contains(&Role::Piper));
    }

    #[test]
    fn beast_hunter_is_off_until_enabled_and_counts_as_a_special() {
        let mut settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(!settings.roles_for(players).beast_hunter, "{players} người");
        }
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                beast_hunter: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 6).expect("hợp lệ");
        let setup = settings.role_setup(6).expect("còn Dân");
        assert_eq!(setup.villagers, 1);
        assert!(setup.deck().contains(&Role::BeastHunter));
    }

    #[test]
    fn headhunter_is_off_until_enabled_and_counts_as_a_special() {
        let mut settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(!settings.roles_for(players).headhunter, "{players} người");
        }
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                headhunter: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 6).expect("hợp lệ");
        let setup = settings.role_setup(6).expect("còn Dân");
        assert_eq!(setup.villagers, 1);
        assert!(setup.deck().contains(&Role::Headhunter));
    }

    #[test]
    fn detective_is_off_until_enabled_and_counts_as_a_special() {
        let mut settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(!settings.roles_for(players).detective, "{players} người");
        }
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                detective: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 6).expect("hợp lệ");
        let setup = settings.role_setup(6).expect("còn Dân");
        assert_eq!(setup.villagers, 1);
        assert!(setup.deck().contains(&Role::Detective));
    }

    #[test]
    fn priest_is_off_until_enabled_and_counts_as_a_special() {
        let mut settings = RoomSettings::default();
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(!settings.roles_for(players).priest, "{players} người");
        }
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                priest: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 6).expect("hợp lệ");
        let setup = settings.role_setup(6).expect("còn Dân");
        assert_eq!(setup.villagers, 1);
        assert!(setup.deck().contains(&Role::Priest));
    }

    fn with_wolf_roles(wolves: u8) -> RoomSettings {
        let mut settings = with_wolves(wolves);
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                wolf_shaman: Some(true),
                alpha_wolf: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 5).expect("hợp lệ");
        settings
    }

    #[test]
    fn special_wolves_are_off_until_enabled() {
        for players in MIN_PLAYERS..=MAX_PLAYERS {
            assert_eq!(suggested_roles(players).wolf_count(), 0, "{players} người");
        }
    }

    #[test]
    fn special_wolves_replace_plain_wolves_without_taking_other_seats() {
        for (wolves, plain) in [(2, 0), (3, 1)] {
            let settings = with_wolf_roles(wolves);
            let setup = settings.role_setup(9).expect("hợp lệ");
            assert_eq!(setup.wolves, wolves);
            assert_eq!(setup.villagers, 9 - wolves - 2, "Tiên tri và Bảo vệ");
            assert_eq!(setup.player_count(), 9);
            let deck = setup.deck();
            assert_eq!(deck.len(), 9);
            let count = |role| deck.iter().filter(|&&dealt| dealt == role).count();
            assert_eq!(count(Role::Werewolf), plain);
            assert_eq!(count(Role::WolfShaman), 1);
            assert_eq!(count(Role::AlphaWolf), 1);

            let preview = settings.preview(9);
            assert_eq!(preview.villagers, setup.villagers);
            assert!(preview.valid);
        }
    }

    #[test]
    fn special_wolves_cannot_exceed_the_wolf_count() {
        let settings = with_wolf_roles(1);
        assert_eq!(
            settings.role_setup(6),
            Err(GameError::WolfRolesExceedWolves {
                wolf_roles: 2,
                wolves: 1
            })
        );
        assert!(!settings.preview(6).valid);
    }
}
