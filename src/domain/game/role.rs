#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    Werewolf,
    Villager,
    Seer,
    Guard,
    Witch,
    Hunter,
    Cupid,
    HalfWolf,
    Fool,
    Traitor,
    BearTamer,
    Elder,
    Piper,
    BeastHunter,
    Headhunter,
    Detective,
    WolfShaman,
    AlphaWolf,
    Priest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Good,
    Evil,
    Unknown,
}

impl Role {
    pub fn alignment(self) -> Alignment {
        match self {
            Self::Werewolf | Self::WolfShaman => Alignment::Evil,
            Self::Hunter
            | Self::Fool
            | Self::Traitor
            | Self::Piper
            | Self::BeastHunter
            | Self::Headhunter
            | Self::AlphaWolf => Alignment::Unknown,
            Self::Villager
            | Self::Seer
            | Self::Guard
            | Self::Witch
            | Self::Cupid
            | Self::HalfWolf
            | Self::BearTamer
            | Self::Elder
            | Self::Detective
            | Self::Priest => Alignment::Good,
        }
    }

    pub fn is_werewolf(self) -> bool {
        matches!(self, Self::Werewolf | Self::WolfShaman | Self::AlphaWolf)
    }

    pub fn pairs_without_third_party(self) -> bool {
        matches!(self, Self::Traitor | Self::Piper | Self::Headhunter)
    }

    pub fn starts_in_village(self) -> bool {
        !self.is_werewolf()
            && !matches!(
                self,
                Self::Traitor | Self::Fool | Self::Piper | Self::Headhunter
            )
    }

    pub fn loses_power_when_elder_lynched(self) -> bool {
        matches!(
            self,
            Self::Seer
                | Self::Guard
                | Self::Witch
                | Self::Hunter
                | Self::BearTamer
                | Self::BeastHunter
                | Self::Detective
                | Self::Priest
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RoleToggles {
    pub seer: bool,
    pub guard: bool,
    pub witch: bool,
    pub hunter: bool,
    pub cupid: bool,
    pub half_wolf: bool,
    pub fool: bool,
    pub traitor: bool,
    pub bear_tamer: bool,
    pub elder: bool,
    pub piper: bool,
    pub beast_hunter: bool,
    pub headhunter: bool,
    pub detective: bool,
    pub wolf_shaman: bool,
    pub alpha_wolf: bool,
    pub priest: bool,
}

impl RoleToggles {
    pub fn enabled(self) -> impl Iterator<Item = Role> {
        [
            (self.seer, Role::Seer),
            (self.guard, Role::Guard),
            (self.witch, Role::Witch),
            (self.hunter, Role::Hunter),
            (self.cupid, Role::Cupid),
            (self.half_wolf, Role::HalfWolf),
            (self.fool, Role::Fool),
            (self.traitor, Role::Traitor),
            (self.bear_tamer, Role::BearTamer),
            (self.elder, Role::Elder),
            (self.piper, Role::Piper),
            (self.beast_hunter, Role::BeastHunter),
            (self.headhunter, Role::Headhunter),
            (self.detective, Role::Detective),
            (self.wolf_shaman, Role::WolfShaman),
            (self.alpha_wolf, Role::AlphaWolf),
            (self.priest, Role::Priest),
        ]
        .into_iter()
        .filter_map(|(on, role)| on.then_some(role))
    }

    pub fn wolf_count(self) -> u8 {
        self.enabled().filter(|role| role.is_werewolf()).count() as u8
    }

    pub fn non_wolf_count(self) -> u8 {
        self.enabled().filter(|role| !role.is_werewolf()).count() as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RoleTogglesPatch {
    pub seer: Option<bool>,
    pub guard: Option<bool>,
    pub witch: Option<bool>,
    pub hunter: Option<bool>,
    pub cupid: Option<bool>,
    pub half_wolf: Option<bool>,
    pub fool: Option<bool>,
    pub traitor: Option<bool>,
    pub bear_tamer: Option<bool>,
    pub elder: Option<bool>,
    pub piper: Option<bool>,
    pub beast_hunter: Option<bool>,
    pub headhunter: Option<bool>,
    pub detective: Option<bool>,
    pub wolf_shaman: Option<bool>,
    pub alpha_wolf: Option<bool>,
    pub priest: Option<bool>,
}

impl RoleTogglesPatch {
    pub fn apply_to(self, base: RoleToggles) -> RoleToggles {
        RoleToggles {
            seer: self.seer.unwrap_or(base.seer),
            guard: self.guard.unwrap_or(base.guard),
            witch: self.witch.unwrap_or(base.witch),
            hunter: self.hunter.unwrap_or(base.hunter),
            cupid: self.cupid.unwrap_or(base.cupid),
            half_wolf: self.half_wolf.unwrap_or(base.half_wolf),
            fool: self.fool.unwrap_or(base.fool),
            traitor: self.traitor.unwrap_or(base.traitor),
            bear_tamer: self.bear_tamer.unwrap_or(base.bear_tamer),
            elder: self.elder.unwrap_or(base.elder),
            piper: self.piper.unwrap_or(base.piper),
            beast_hunter: self.beast_hunter.unwrap_or(base.beast_hunter),
            headhunter: self.headhunter.unwrap_or(base.headhunter),
            detective: self.detective.unwrap_or(base.detective),
            wolf_shaman: self.wolf_shaman.unwrap_or(base.wolf_shaman),
            alpha_wolf: self.alpha_wolf.unwrap_or(base.alpha_wolf),
            priest: self.priest.unwrap_or(base.priest),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seer_sees_werewolf_as_evil_some_roles_as_unknown_and_the_rest_as_good() {
        for role in [
            Role::Villager,
            Role::Seer,
            Role::Guard,
            Role::Witch,
            Role::Cupid,
            Role::HalfWolf,
            Role::BearTamer,
            Role::Elder,
            Role::Detective,
            Role::Priest,
        ] {
            assert_eq!(role.alignment(), Alignment::Good, "{role:?}");
        }
        for role in [
            Role::Hunter,
            Role::Fool,
            Role::Traitor,
            Role::Piper,
            Role::BeastHunter,
            Role::Headhunter,
            Role::AlphaWolf,
        ] {
            assert_eq!(role.alignment(), Alignment::Unknown, "{role:?}");
        }
        for role in [Role::Werewolf, Role::WolfShaman] {
            assert_eq!(role.alignment(), Alignment::Evil, "{role:?}");
        }
    }

    #[test]
    fn only_village_power_roles_lose_power_when_elder_is_lynched() {
        let silenced: Vec<Role> = [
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
            Role::Detective,
            Role::WolfShaman,
            Role::AlphaWolf,
            Role::Priest,
        ]
        .into_iter()
        .filter(|role| role.loses_power_when_elder_lynched())
        .collect();
        assert_eq!(
            silenced,
            [
                Role::Seer,
                Role::Guard,
                Role::Witch,
                Role::Hunter,
                Role::BearTamer,
                Role::BeastHunter,
                Role::Detective,
                Role::Priest
            ]
        );
    }

    #[test]
    fn toggles_count_wolves_apart_from_the_other_roles() {
        let toggles = RoleToggles {
            seer: true,
            witch: true,
            alpha_wolf: true,
            ..RoleToggles::default()
        };
        assert_eq!(toggles.wolf_count(), 1);
        assert_eq!(toggles.non_wolf_count(), 2);
        assert_eq!(
            toggles.enabled().collect::<Vec<_>>(),
            [Role::Seer, Role::Witch, Role::AlphaWolf]
        );
    }

    #[test]
    fn patch_keeps_unset_fields() {
        let base = RoleToggles {
            seer: true,
            guard: true,
            ..RoleToggles::default()
        };
        let patch = RoleTogglesPatch {
            guard: Some(false),
            cupid: Some(true),
            ..RoleTogglesPatch::default()
        };
        assert_eq!(
            patch.apply_to(base),
            RoleToggles {
                seer: true,
                cupid: true,
                ..RoleToggles::default()
            }
        );
    }
}
