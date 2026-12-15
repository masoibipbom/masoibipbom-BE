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
    Jester,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Good,
    Evil,
}

impl Role {
    pub fn alignment(self) -> Alignment {
        match self {
            Self::Werewolf => Alignment::Evil,
            _ => Alignment::Good,
        }
    }

    pub fn is_werewolf(self) -> bool {
        self == Self::Werewolf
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
    pub jester: bool,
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
            (self.jester, Role::Jester),
        ]
        .into_iter()
        .filter_map(|(on, role)| on.then_some(role))
    }

    pub fn count(self) -> u8 {
        self.enabled().count() as u8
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
    pub jester: Option<bool>,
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
            jester: self.jester.unwrap_or(base.jester),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_werewolf_is_evil() {
        for role in [
            Role::Villager,
            Role::Seer,
            Role::Guard,
            Role::Witch,
            Role::Hunter,
            Role::Cupid,
            Role::HalfWolf,
            Role::Jester,
        ] {
            assert_eq!(role.alignment(), Alignment::Good, "{role:?}");
        }
        assert_eq!(Role::Werewolf.alignment(), Alignment::Evil);
    }

    #[test]
    fn toggles_count_enabled_roles() {
        let toggles = RoleToggles {
            seer: true,
            witch: true,
            ..RoleToggles::default()
        };
        assert_eq!(toggles.count(), 2);
        assert_eq!(
            toggles.enabled().collect::<Vec<_>>(),
            [Role::Seer, Role::Witch]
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
