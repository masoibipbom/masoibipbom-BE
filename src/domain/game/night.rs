use std::collections::{BTreeMap, BTreeSet};

use rand::{
    Rng,
    seq::{IndexedRandom, SliceRandom},
};

use super::{
    GameError,
    log::LogEntry,
    player::PlayerId,
    role::{Alignment, Role},
    state::{Death, DeathCause, DetectiveResult, Game, Phase, SeerResult, TrapOutcome},
};

pub const CHARMS_PER_NIGHT: usize = 2;
pub const DETECTIVE_TARGETS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightStep {
    Cupid,
    Guard,
    BeastHunter,
    Hunter,
    Wolves,
    Witch,
    Seer,
    Detective,
    Piper,
}

impl NightStep {
    const ORDER: [Self; 9] = [
        Self::Cupid,
        Self::Guard,
        Self::BeastHunter,
        Self::Hunter,
        Self::Wolves,
        Self::Witch,
        Self::Seer,
        Self::Detective,
        Self::Piper,
    ];

    pub fn actor_role(self) -> Role {
        match self {
            Self::Cupid => Role::Cupid,
            Self::Guard => Role::Guard,
            Self::BeastHunter => Role::BeastHunter,
            Self::Hunter => Role::Hunter,
            Self::Wolves => Role::Werewolf,
            Self::Witch => Role::Witch,
            Self::Seer => Role::Seer,
            Self::Detective => Role::Detective,
            Self::Piper => Role::Piper,
        }
    }

    fn action(self) -> PromptAction {
        match self {
            Self::Cupid => PromptAction::CupidPair,
            Self::Guard => PromptAction::GuardProtect,
            Self::BeastHunter => PromptAction::BeastHunterTrap,
            Self::Hunter => PromptAction::HunterAim,
            Self::Wolves => PromptAction::WolfChoose,
            Self::Witch => PromptAction::WitchAct,
            Self::Seer => PromptAction::SeerCheck,
            Self::Detective => PromptAction::DetectiveCheck,
            Self::Piper => PromptAction::PiperCharm,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptAction {
    CupidPair,
    GuardProtect,
    BeastHunterTrap,
    HunterAim,
    WolfChoose,
    WitchAct,
    SeerCheck,
    DetectiveCheck,
    PiperCharm,
    Decoy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightAction {
    CupidPair {
        a: PlayerId,
        b: PlayerId,
    },
    GuardProtect {
        target: PlayerId,
    },
    BeastHunterTrap {
        target: PlayerId,
    },
    HunterAim {
        target: PlayerId,
    },
    WolfChoose {
        target: PlayerId,
    },
    WolfChoosePair {
        first: PlayerId,
        second: PlayerId,
    },
    WitchAct {
        save: bool,
        poison: Option<PlayerId>,
    },
    SeerCheck {
        target: PlayerId,
    },
    DetectiveCheck {
        first: PlayerId,
        second: PlayerId,
    },
    PiperCharm {
        first: PlayerId,
        second: Option<PlayerId>,
    },
    Decoy {
        target: PlayerId,
    },
}

impl NightAction {
    pub fn map_players(self, map: impl Fn(PlayerId) -> PlayerId) -> Self {
        match self {
            Self::CupidPair { a, b } => Self::CupidPair {
                a: map(a),
                b: map(b),
            },
            Self::GuardProtect { target } => Self::GuardProtect {
                target: map(target),
            },
            Self::BeastHunterTrap { target } => Self::BeastHunterTrap {
                target: map(target),
            },
            Self::HunterAim { target } => Self::HunterAim {
                target: map(target),
            },
            Self::WolfChoose { target } => Self::WolfChoose {
                target: map(target),
            },
            Self::WolfChoosePair { first, second } => Self::WolfChoosePair {
                first: map(first),
                second: map(second),
            },
            Self::WitchAct { save, poison } => Self::WitchAct {
                save,
                poison: poison.map(&map),
            },
            Self::SeerCheck { target } => Self::SeerCheck {
                target: map(target),
            },
            Self::DetectiveCheck { first, second } => Self::DetectiveCheck {
                first: map(first),
                second: map(second),
            },
            Self::PiperCharm { first, second } => Self::PiperCharm {
                first: map(first),
                second: second.map(&map),
            },
            Self::Decoy { target } => Self::Decoy {
                target: map(target),
            },
        }
    }

    fn kind(self) -> PromptAction {
        match self {
            Self::CupidPair { .. } => PromptAction::CupidPair,
            Self::GuardProtect { .. } => PromptAction::GuardProtect,
            Self::BeastHunterTrap { .. } => PromptAction::BeastHunterTrap,
            Self::HunterAim { .. } => PromptAction::HunterAim,
            Self::WolfChoose { .. } | Self::WolfChoosePair { .. } => PromptAction::WolfChoose,
            Self::WitchAct { .. } => PromptAction::WitchAct,
            Self::SeerCheck { .. } => PromptAction::SeerCheck,
            Self::DetectiveCheck { .. } => PromptAction::DetectiveCheck,
            Self::PiperCharm { .. } => PromptAction::PiperCharm,
            Self::Decoy { .. } => PromptAction::Decoy,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NightPrompt {
    pub action: PromptAction,
    pub targets: Vec<PlayerId>,
    pub submitted: bool,
    pub bitten: Option<PlayerId>,
    pub wolf_choices: Vec<(PlayerId, PlayerId)>,
    pub wolf_second_choices: Vec<(PlayerId, PlayerId)>,
    pub charm_count: Option<usize>,
    pub bite_count: Option<usize>,
    pub spin_result: Option<Vec<PlayerId>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NightOutcome {
    pub night: u16,
    pub deaths: Vec<Death>,
    pub turned: Option<PlayerId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NightProgress {
    Step(NightStep),
    Dawn(NightOutcome),
}

#[derive(Debug, Clone)]
pub struct Night {
    number: u16,
    step: NightStep,
    submitted: BTreeSet<PlayerId>,
    wolf_choices: BTreeMap<PlayerId, PlayerId>,
    wolf_second_choices: BTreeMap<PlayerId, PlayerId>,
    cupid_pair: Option<[PlayerId; 2]>,
    guard_target: Option<PlayerId>,
    trap_target: Option<PlayerId>,
    bitten: Option<PlayerId>,
    second_bitten: Option<PlayerId>,
    witch_save: bool,
    witch_poison: Option<PlayerId>,
    seer_check: Option<SeerResult>,
    detective_check: Option<DetectiveResult>,
    piper_targets: Vec<PlayerId>,
    suspicions: BTreeMap<PlayerId, PlayerId>,
    spins: BTreeMap<PlayerId, Vec<PlayerId>>,
}

impl Night {
    pub fn spin_result(&self, player: PlayerId) -> Option<&[PlayerId]> {
        self.spins.get(&player).map(Vec::as_slice)
    }

    pub fn number(&self) -> u16 {
        self.number
    }

    pub fn step(&self) -> NightStep {
        self.step
    }

    pub fn submitted(&self) -> &BTreeSet<PlayerId> {
        &self.submitted
    }

    pub fn wolf_choices(&self) -> &BTreeMap<PlayerId, PlayerId> {
        &self.wolf_choices
    }

    pub fn wolf_second_choices(&self) -> &BTreeMap<PlayerId, PlayerId> {
        &self.wolf_second_choices
    }

    pub fn cupid_pair(&self) -> Option<[PlayerId; 2]> {
        self.cupid_pair
    }

    pub fn guard_target(&self) -> Option<PlayerId> {
        self.guard_target
    }

    pub fn trap_target(&self) -> Option<PlayerId> {
        self.trap_target
    }

    pub fn bitten(&self) -> Option<PlayerId> {
        self.bitten
    }

    pub fn second_bitten(&self) -> Option<PlayerId> {
        self.second_bitten
    }

    pub fn witch_save(&self) -> bool {
        self.witch_save
    }

    pub fn witch_poison(&self) -> Option<PlayerId> {
        self.witch_poison
    }

    pub fn piper_targets(&self) -> &[PlayerId] {
        &self.piper_targets
    }
}

impl Game {
    pub fn night(&self) -> Option<&Night> {
        match &self.phase {
            Phase::Night(night) => Some(night),
            _ => None,
        }
    }

    fn night_mut(&mut self) -> Option<&mut Night> {
        match &mut self.phase {
            Phase::Night(night) => Some(night),
            _ => None,
        }
    }

    pub(super) fn begin_night(&mut self) -> Result<NightStep, GameError> {
        if matches!(self.phase, Phase::Night(_) | Phase::GameOver(_)) {
            return Err(GameError::InvalidPhase);
        }
        self.nights_started += 1;
        self.suspects.clear();
        self.holy_water_deaths.clear();
        self.bear_growl = false;
        self.trap_outcome = None;
        let number = self.nights_started;
        let step = NightStep::ORDER
            .into_iter()
            .find(|&step| self.step_runs(step, number))
            .unwrap_or(NightStep::Wolves);
        self.phase = Phase::Night(Night {
            number,
            step,
            submitted: BTreeSet::new(),
            wolf_choices: BTreeMap::new(),
            wolf_second_choices: BTreeMap::new(),
            cupid_pair: None,
            guard_target: None,
            trap_target: None,
            bitten: None,
            second_bitten: None,
            witch_save: false,
            witch_poison: None,
            seer_check: None,
            detective_check: None,
            piper_targets: Vec::new(),
            suspicions: BTreeMap::new(),
            spins: BTreeMap::new(),
        });
        Ok(step)
    }

    pub fn night_prompt(&self, player: PlayerId) -> Option<NightPrompt> {
        let night = self.night()?;
        let seat = self.seat(player).filter(|seat| seat.alive)?;
        let step = night.step;
        let is_actor = match step {
            NightStep::Wolves => seat.is_wolf(),
            _ => seat.role == step.actor_role() && self.has_power(seat.role),
        };

        let submitted = if is_actor && step == NightStep::Wolves {
            night.wolf_choices.contains_key(&player)
        } else {
            night.submitted.contains(&player)
        };
        let bitten = if is_actor && step == NightStep::Witch && self.witch_sees_bite() {
            night.bitten
        } else {
            None
        };
        let sees_wolf_choices = is_actor && step == NightStep::Wolves;
        let listed = |choices: &BTreeMap<PlayerId, PlayerId>| -> Vec<(PlayerId, PlayerId)> {
            if sees_wolf_choices {
                choices
                    .iter()
                    .map(|(&wolf, &target)| (wolf, target))
                    .collect()
            } else {
                Vec::new()
            }
        };
        let wolf_choices = listed(&night.wolf_choices);
        let wolf_second_choices = listed(&night.wolf_second_choices);

        let action = if is_actor {
            step.action()
        } else {
            PromptAction::Decoy
        };
        Some(NightPrompt {
            action,
            targets: if self.spin_mode {
                self.spin_candidates(player, action)
            } else {
                self.alive_ids().collect()
            },
            submitted,
            bitten,
            wolf_choices,
            wolf_second_choices,
            charm_count: (is_actor && step == NightStep::Piper).then(|| self.charm_count()),
            bite_count: (is_actor && step == NightStep::Wolves && self.bites_per_night > 1)
                .then_some(self.bites_per_night),
            spin_result: night.spins.get(&player).cloned(),
        })
    }

    pub fn submit_night_action(
        &mut self,
        player: PlayerId,
        action: NightAction,
    ) -> Result<(), GameError> {
        let allowed_while_spinning = matches!(action, NightAction::WitchAct { poison: None, .. });
        if self.spin_mode && !allowed_while_spinning {
            return Err(GameError::InvalidPhase);
        }
        self.apply_night_action(player, action)
    }

    pub fn spin_night_action<R>(
        &mut self,
        player: PlayerId,
        rng: &mut R,
    ) -> Result<Vec<PlayerId>, GameError>
    where
        R: Rng + ?Sized,
    {
        if !self.spin_mode {
            return Err(GameError::InvalidPhase);
        }
        let Some(night) = self.night() else {
            return Err(GameError::InvalidPhase);
        };
        let prompt = self.night_prompt(player).ok_or(GameError::NotYourTurn)?;
        if prompt.submitted || night.spins.contains_key(&player) {
            return Err(GameError::AlreadySubmitted);
        }
        if prompt.action == PromptAction::WitchAct && self.witch.poison_used {
            return Err(GameError::PotionUsed);
        }
        let needed = match prompt.action {
            PromptAction::CupidPair | PromptAction::DetectiveCheck => DETECTIVE_TARGETS,
            PromptAction::PiperCharm => self.charm_count(),
            _ => 1,
        };
        let picked: Vec<PlayerId> = prompt.targets.sample(rng, needed).copied().collect();
        let action = match (prompt.action, picked.as_slice()) {
            (PromptAction::CupidPair, &[a, b]) => Some(NightAction::CupidPair { a, b }),
            (PromptAction::GuardProtect, &[target]) => Some(NightAction::GuardProtect { target }),
            (PromptAction::BeastHunterTrap, &[target]) => {
                Some(NightAction::BeastHunterTrap { target })
            }
            (PromptAction::HunterAim, &[target]) => Some(NightAction::HunterAim { target }),
            (PromptAction::WolfChoose, &[target]) => Some(NightAction::WolfChoose { target }),
            (PromptAction::SeerCheck, &[target]) => Some(NightAction::SeerCheck { target }),
            (PromptAction::DetectiveCheck, &[first, second]) => {
                Some(NightAction::DetectiveCheck { first, second })
            }
            (PromptAction::PiperCharm, &[first]) => Some(NightAction::PiperCharm {
                first,
                second: None,
            }),
            (PromptAction::PiperCharm, &[first, second]) => Some(NightAction::PiperCharm {
                first,
                second: Some(second),
            }),
            (PromptAction::Decoy, &[target]) => Some(NightAction::Decoy { target }),
            _ => None,
        };

        match (prompt.action, action) {
            (PromptAction::WitchAct, _) => {
                if let Some(&target) = picked.first() {
                    self.witch.poison_used = true;
                    if let Some(night) = self.night_mut() {
                        night.witch_poison = Some(target);
                    }
                }
            }
            (_, Some(action)) => self.apply_night_action(player, action)?,
            (_, None) => {
                if let Some(night) = self.night_mut() {
                    night.submitted.insert(player);
                }
            }
        }

        let spinners: Vec<PlayerId> = match action {
            Some(NightAction::WolfChoose { .. }) => self
                .seats
                .iter()
                .filter(|seat| seat.alive && seat.is_wolf())
                .map(|seat| seat.id)
                .collect(),
            _ => vec![player],
        };
        if let Some(night) = self.night_mut() {
            for spinner in spinners {
                if let Some(&target) = picked.first()
                    && prompt.action == PromptAction::WolfChoose
                {
                    night.wolf_choices.insert(spinner, target);
                }
                night.spins.insert(spinner, picked.clone());
            }
        }
        Ok(picked)
    }

    fn spin_for_idle<R>(&mut self, rng: &mut R)
    where
        R: Rng + ?Sized,
    {
        let idle: Vec<PlayerId> = self
            .alive_ids()
            .filter(|&id| {
                self.night_prompt(id).is_some_and(|prompt| {
                    !prompt.submitted && prompt.action != PromptAction::WitchAct
                })
            })
            .collect();
        for player in idle {
            let _ = self.spin_night_action(player, rng);
        }
    }

    fn spin_candidates(&self, player: PlayerId, action: PromptAction) -> Vec<PlayerId> {
        let alive = self.alive_ids();
        match action {
            PromptAction::CupidPair | PromptAction::WolfChoose | PromptAction::Decoy => {
                alive.collect()
            }
            PromptAction::GuardProtect => alive
                .filter(|&id| Some(id) != self.guard_last_target)
                .collect(),
            PromptAction::BeastHunterTrap => alive.filter(|&id| Some(id) != self.trap).collect(),
            PromptAction::HunterAim
            | PromptAction::WitchAct
            | PromptAction::SeerCheck
            | PromptAction::DetectiveCheck => alive.filter(|&id| id != player).collect(),
            PromptAction::PiperCharm => self.charm_candidates(),
        }
    }

    fn apply_night_action(
        &mut self,
        player: PlayerId,
        action: NightAction,
    ) -> Result<(), GameError> {
        let Some(night) = self.night() else {
            return Err(GameError::InvalidPhase);
        };
        let prompt = self.night_prompt(player).ok_or(GameError::NotYourTurn)?;
        if action.kind() != prompt.action {
            return Err(GameError::NotYourTurn);
        }
        if prompt.submitted && action.kind() != PromptAction::WolfChoose {
            return Err(GameError::AlreadySubmitted);
        }

        match action {
            NightAction::CupidPair { a, b } => {
                self.require_alive(a)?;
                self.require_alive(b)?;
                if a == b {
                    return Err(GameError::LoversMustDiffer);
                }
            }
            NightAction::GuardProtect { target } => {
                self.require_alive(target)?;
                if self.guard_last_target == Some(target) {
                    return Err(GameError::GuardRepeatTarget);
                }
            }
            NightAction::BeastHunterTrap { target } => {
                self.require_alive(target)?;
                if self.trap == Some(target) {
                    return Err(GameError::TrapRepeatTarget);
                }
            }
            NightAction::WitchAct { save, poison } => {
                if save {
                    if self.witch.save_used {
                        return Err(GameError::PotionUsed);
                    }
                    if night.bitten.is_none() {
                        return Err(GameError::NothingToSave);
                    }
                }
                if let Some(target) = poison {
                    if self.witch.poison_used {
                        return Err(GameError::PotionUsed);
                    }
                    self.require_alive(target)?;
                    if target == player {
                        return Err(GameError::TargetIsSelf);
                    }
                }
            }
            NightAction::SeerCheck { target } | NightAction::HunterAim { target } => {
                self.require_alive(target)?;
                if target == player {
                    return Err(GameError::TargetIsSelf);
                }
            }
            NightAction::DetectiveCheck { first, second } => {
                for target in [first, second] {
                    self.require_alive(target)?;
                    if target == player {
                        return Err(GameError::TargetIsSelf);
                    }
                }
                if first == second {
                    return Err(GameError::DetectiveTargetsMustDiffer);
                }
            }
            NightAction::PiperCharm { first, second } => {
                for target in std::iter::once(first).chain(second) {
                    self.require_alive(target)?;
                    if target == player {
                        return Err(GameError::TargetIsSelf);
                    }
                    if self.seat(target).is_some_and(|seat| seat.charmed) {
                        return Err(GameError::AlreadyCharmed);
                    }
                }
                let needed = self.charm_count();
                let chosen = 1 + usize::from(second.is_some());
                if chosen != needed || second == Some(first) {
                    return Err(GameError::CharmCount { needed });
                }
            }
            NightAction::WolfChoose { target } | NightAction::Decoy { target } => {
                self.require_alive(target)?;
                if action.kind() == PromptAction::WolfChoose && self.bites_per_night != 1 {
                    return Err(GameError::BiteCount {
                        needed: self.bites_per_night,
                    });
                }
            }
            NightAction::WolfChoosePair { first, second } => {
                if self.bites_per_night != 2 {
                    return Err(GameError::BiteCount {
                        needed: self.bites_per_night,
                    });
                }
                for target in [first, second] {
                    self.require_alive(target)?;
                    if target == player {
                        return Err(GameError::TargetIsSelf);
                    }
                }
                if first == second {
                    return Err(GameError::BiteTargetsMustDiffer);
                }
            }
        }

        let seer_result = match action {
            NightAction::SeerCheck { target } => self.learn_alignment(target),
            _ => None,
        };
        let detective_result = match action {
            NightAction::DetectiveCheck { first, second } => self.learn_sides([first, second]),
            _ => None,
        };
        if let NightAction::WitchAct { save, poison } = action {
            self.witch.save_used |= save;
            self.witch.poison_used |= poison.is_some();
        }
        if let NightAction::HunterAim { target } = action {
            self.hunter_target = Some(target);
        }

        let Some(night) = self.night_mut() else {
            return Err(GameError::InvalidPhase);
        };
        match action {
            NightAction::CupidPair { a, b } => night.cupid_pair = Some([a, b]),
            NightAction::GuardProtect { target } => night.guard_target = Some(target),
            NightAction::BeastHunterTrap { target } => night.trap_target = Some(target),
            NightAction::HunterAim { .. } => {}
            NightAction::WolfChoose { target } => {
                night.wolf_choices.insert(player, target);
            }
            NightAction::WolfChoosePair { first, second } => {
                night.wolf_choices.insert(player, first);
                night.wolf_second_choices.insert(player, second);
            }
            NightAction::WitchAct { save, poison } => {
                night.witch_save = save;
                night.witch_poison = poison.or(night.witch_poison);
            }
            NightAction::SeerCheck { .. } => night.seer_check = seer_result,
            NightAction::DetectiveCheck { .. } => night.detective_check = detective_result,
            NightAction::PiperCharm { first, second } => {
                night.piper_targets = std::iter::once(first).chain(second).collect();
            }
            NightAction::Decoy { target } if target == player => {
                night.suspicions.remove(&player);
            }
            NightAction::Decoy { target } => {
                night.suspicions.insert(player, target);
            }
        }
        if action.kind() != PromptAction::WolfChoose {
            night.submitted.insert(player);
        }
        Ok(())
    }

    pub fn night_step_complete(&self) -> bool {
        let Some(night) = self.night() else {
            return false;
        };
        let wolves_agreed = night.step == NightStep::Wolves && self.agreed_wolf_target().is_some();
        self.seats.iter().filter(|seat| seat.alive).all(|seat| {
            if night.step == NightStep::Wolves && seat.is_wolf() {
                wolves_agreed
            } else {
                night.submitted.contains(&seat.id)
            }
        })
    }

    pub(super) fn advance_night<R>(&mut self, rng: &mut R) -> Result<NightProgress, GameError>
    where
        R: Rng + ?Sized,
    {
        if self.spin_mode {
            self.spin_for_idle(rng);
        }
        let Some(night) = self.night() else {
            return Err(GameError::InvalidPhase);
        };
        let (step, number) = (night.step, night.number);

        match step {
            NightStep::Cupid => {
                let chosen = night.cupid_pair;
                let pair = match chosen {
                    Some(pair) => Some(pair),
                    None if self.has_alive(Role::Cupid) => {
                        let alive: Vec<PlayerId> = self.alive_ids().collect();
                        alive.sample_array::<_, 2>(rng)
                    }
                    None => None,
                };
                self.lovers = pair;
                if let Some(lovers) = pair {
                    self.log.push(LogEntry::LoversPaired {
                        lovers,
                        random: chosen.is_none(),
                    });
                }
            }
            NightStep::Wolves => {
                let (bitten, second_bitten) = if self.bites_per_night > 1 {
                    self.paired_bites(rng)
                } else {
                    (self.most_voted_bite(rng), None)
                };
                if let Some(night) = self.night_mut() {
                    night.bitten = bitten;
                    night.second_bitten = second_bitten;
                }
            }
            NightStep::Guard => {
                if self.actor_is_idle(Role::Guard) {
                    let target = self.random_alive_except(&[self.guard_last_target], rng);
                    if let Some(night) = self.night_mut() {
                        night.guard_target = target;
                    }
                }
            }
            NightStep::BeastHunter => {
                if self.actor_is_idle(Role::BeastHunter) {
                    let target = self.random_alive_except(&[self.trap], rng);
                    if let Some(night) = self.night_mut() {
                        night.trap_target = target;
                    }
                }
            }
            NightStep::Hunter => {
                if self.actor_is_idle(Role::Hunter) && self.hunter_target().is_none() {
                    let hunter = self.holder_of(Role::Hunter);
                    self.hunter_target = self.random_alive_except(&[hunter], rng);
                }
            }
            NightStep::Seer => {
                if self.actor_is_idle(Role::Seer) {
                    let seer = self.holder_of(Role::Seer);
                    let last_target = self.seer_results.last().map(|result| result.target);
                    let result = self
                        .random_alive_except(&[seer, last_target], rng)
                        .and_then(|target| self.learn_alignment(target));
                    if let Some(night) = self.night_mut() {
                        night.seer_check = result;
                    }
                }
            }
            NightStep::Detective => {
                if self.actor_is_idle(Role::Detective) {
                    let detective = self.holder_of(Role::Detective);
                    let candidates: Vec<PlayerId> = self
                        .alive_ids()
                        .filter(|&id| Some(id) != detective)
                        .collect();
                    let result = candidates
                        .sample_array::<_, DETECTIVE_TARGETS>(rng)
                        .and_then(|pair| self.learn_sides(pair));
                    if let Some(night) = self.night_mut() {
                        night.detective_check = result;
                    }
                }
            }
            NightStep::Piper => {
                if self.actor_is_idle(Role::Piper) {
                    let targets: Vec<PlayerId> = self
                        .charm_candidates()
                        .sample(rng, CHARMS_PER_NIGHT)
                        .copied()
                        .collect();
                    if let Some(night) = self.night_mut() {
                        night.piper_targets = targets;
                    }
                }
            }
            NightStep::Witch => {}
        }

        let next = NightStep::ORDER
            .into_iter()
            .skip_while(|&candidate| candidate != step)
            .skip(1)
            .find(|&candidate| self.step_runs(candidate, number));

        match (next, self.night_mut()) {
            (Some(next), Some(night)) => {
                night.step = next;
                night.submitted.clear();
                night.spins.clear();
                Ok(NightProgress::Step(next))
            }
            _ => self.resolve_night(rng).map(NightProgress::Dawn),
        }
    }

    fn resolve_night<R>(&mut self, rng: &mut R) -> Result<NightOutcome, GameError>
    where
        R: Rng + ?Sized,
    {
        let night = match std::mem::replace(&mut self.phase, Phase::Discussion) {
            Phase::Night(night) => night,
            other => {
                self.phase = other;
                return Err(GameError::InvalidPhase);
            }
        };

        let mut primary: Vec<Death> = Vec::new();
        let mut turned = None;
        let mut elder_survived = None;
        let hunter_target = self
            .hunter_target()
            .filter(|_| self.has_alive(Role::Hunter));
        let trap = self.trap_target();
        let trapped_wolf =
            if trap.is_some() && (night.bitten == trap || night.second_bitten == trap) {
                self.random_alive_wolf(rng)
            } else {
                None
            };
        if let Some(wolf) = trapped_wolf {
            primary.push(Death {
                player: wolf,
                cause: DeathCause::Trapped,
            });
        }
        let bites = [
            night.bitten.filter(|_| !night.witch_save),
            night.second_bitten,
        ];
        for bitten in bites.into_iter().flatten() {
            if trap == Some(bitten) || night.guard_target == Some(bitten) {
                continue;
            }
            let poisoned = night.witch_poison == Some(bitten);
            if turned.is_none() && self.turns_when_bitten(bitten) && !poisoned {
                turned = Some(bitten);
            } else if elder_survived.is_none() && self.survives_bite(bitten) {
                elder_survived = (!poisoned).then_some(bitten);
            } else {
                primary.push(Death {
                    player: bitten,
                    cause: DeathCause::Bitten,
                });
            }
        }
        if let Some(player) = turned {
            self.turn_into_wolf(player);
        }
        if elder_survived.is_some() {
            self.elder_bitten = true;
        }
        if let Some(poisoned) = night.witch_poison
            && trap != Some(poisoned)
            && primary.iter().all(|death| death.player != poisoned)
        {
            primary.push(Death {
                player: poisoned,
                cause: DeathCause::Poisoned,
            });
        }
        primary.sort_by_key(|death| self.seats.iter().position(|seat| seat.id == death.player));
        self.guard_last_target = night.guard_target;
        self.trap = night.trap_target;
        let mut charmed = Vec::with_capacity(night.piper_targets.len());
        for seat in &mut self.seats {
            if night.piper_targets.contains(&seat.id) {
                seat.charmed = true;
                charmed.push(seat.id);
            }
        }

        let report = self.kill(primary, trap);
        let trap_saved = trap.filter(|&player| {
            trapped_wolf != Some(player)
                && (report.shield_used || night.witch_poison == Some(player))
        });
        self.trap_outcome = if trapped_wolf.is_some() {
            Some(TrapOutcome::KilledWolf)
        } else {
            trap_saved.map(|_| TrapOutcome::BlockedKill)
        };
        let mut deaths = report.deaths;
        deaths.sort_by_key(|death| self.seats.iter().position(|seat| seat.id == death.player));
        let announced: Vec<PlayerId> = deaths.iter().map(|death| death.player).collect();
        self.last_deaths = announced.clone();
        if self.settings.announce_suspects() {
            self.suspects = self.most_suspected(&night.suspicions);
        }
        self.bear_growl = self.bear_growls();
        self.log.push(LogEntry::NightResolved {
            night: night.number,
            guard_target: night.guard_target,
            trap_target: night.trap_target,
            hunter_target,
            wolf_choices: night.wolf_choices,
            bitten: night.bitten,
            second_bitten: night.second_bitten,
            witch_saved: night.witch_save,
            witch_poison: night.witch_poison,
            hexed: self.hexed.take(),
            seer_check: night.seer_check,
            detective_check: night.detective_check,
            turned,
            elder_survived,
            bear_growl: self.bear_growl,
            charmed,
            trapped_wolf,
            trap_saved,
            suspicions: night.suspicions,
            deaths: deaths.clone(),
        });
        self.phase = Phase::Dawn { deaths: announced };

        Ok(NightOutcome {
            night: night.number,
            deaths,
            turned,
        })
    }

    fn most_suspected(&self, suspicions: &BTreeMap<PlayerId, PlayerId>) -> Vec<PlayerId> {
        let mut counts: BTreeMap<PlayerId, usize> = BTreeMap::new();
        for &target in suspicions.values() {
            *counts.entry(target).or_default() += 1;
        }
        let Some(most) = counts.values().copied().max() else {
            return Vec::new();
        };
        self.seats
            .iter()
            .map(|seat| seat.id)
            .filter(|id| counts.get(id) == Some(&most))
            .collect()
    }

    fn step_runs(&self, step: NightStep, night_number: u16) -> bool {
        match step {
            NightStep::Cupid => night_number == 1 && self.has_role(Role::Cupid),
            NightStep::Wolves => true,
            NightStep::Guard
            | NightStep::BeastHunter
            | NightStep::Hunter
            | NightStep::Witch
            | NightStep::Seer
            | NightStep::Detective
            | NightStep::Piper => self.has_role(step.actor_role()),
        }
    }

    fn has_alive(&self, role: Role) -> bool {
        self.seats
            .iter()
            .any(|seat| seat.alive && seat.role == role)
    }

    fn holder_of(&self, role: Role) -> Option<PlayerId> {
        self.seats
            .iter()
            .find(|seat| seat.role == role)
            .map(|seat| seat.id)
    }

    fn actor_is_idle(&self, role: Role) -> bool {
        self.has_power(role)
            && self
                .holder_of(role)
                .and_then(|holder| self.night_prompt(holder))
                .is_some_and(|prompt| !prompt.submitted)
    }

    fn random_alive_except<R>(&self, excluded: &[Option<PlayerId>], rng: &mut R) -> Option<PlayerId>
    where
        R: Rng + ?Sized,
    {
        let candidates: Vec<PlayerId> = self
            .alive_ids()
            .filter(|&id| !excluded.contains(&Some(id)))
            .collect();
        candidates.choose(rng).copied()
    }

    fn random_alive_wolf<R>(&self, rng: &mut R) -> Option<PlayerId>
    where
        R: Rng + ?Sized,
    {
        let wolves: Vec<PlayerId> = self
            .alive_ids()
            .filter(|&player| self.is_wolf(player))
            .collect();
        wolves.choose(rng).copied()
    }

    fn charm_candidates(&self) -> Vec<PlayerId> {
        self.seats
            .iter()
            .filter(|seat| seat.alive && !seat.charmed && seat.role != Role::Piper)
            .map(|seat| seat.id)
            .collect()
    }

    fn charm_count(&self) -> usize {
        self.charm_candidates().len().min(CHARMS_PER_NIGHT)
    }

    fn learn_alignment(&mut self, target: PlayerId) -> Option<SeerResult> {
        let alignment = if self.hexed == Some(target) {
            Alignment::Evil
        } else {
            self.seat(target)?.alignment()
        };
        let result = SeerResult { target, alignment };
        self.seer_results.push(result);
        Some(result)
    }

    fn learn_sides(&mut self, targets: [PlayerId; 2]) -> Option<DetectiveResult> {
        let [first, second] = targets;
        let result = DetectiveResult {
            targets,
            same_side: self.side_of(first)? == self.side_of(second)?,
        };
        self.detective_results.push(result);
        Some(result)
    }

    fn turns_when_bitten(&self, player: PlayerId) -> bool {
        self.seat(player)
            .is_some_and(|seat| seat.role == Role::HalfWolf && !seat.turned)
    }

    fn survives_bite(&self, player: PlayerId) -> bool {
        !self.elder_bitten && self.role_of(player) == Some(Role::Elder)
    }

    fn bear_growls(&self) -> bool {
        if !self.has_power(Role::BearTamer) {
            return false;
        }
        let count = self.seats.len();
        self.seats
            .iter()
            .enumerate()
            .filter(|(_, seat)| seat.alive && seat.role == Role::BearTamer)
            .any(|(index, _)| {
                [(index + count - 1) % count, (index + 1) % count]
                    .into_iter()
                    .filter(|&neighbor| neighbor != index)
                    .filter_map(|neighbor| self.seats.get(neighbor))
                    .any(|seat| seat.alive && seat.is_wolf())
            })
    }

    fn witch_sees_bite(&self) -> bool {
        !self.witch.save_used || self.settings.witch_sees_bite_after_save()
    }

    fn paired_bites<R>(&self, rng: &mut R) -> (Option<PlayerId>, Option<PlayerId>)
    where
        R: Rng + ?Sized,
    {
        let Some(night) = self.night() else {
            return (None, None);
        };
        let mut ranked: Vec<(PlayerId, u32)> = Vec::new();
        for choices in [&night.wolf_choices, &night.wolf_second_choices] {
            for seat in self
                .seats
                .iter()
                .filter(|seat| seat.alive && seat.is_wolf())
            {
                let Some(&target) = choices.get(&seat.id) else {
                    continue;
                };
                match ranked.iter_mut().find(|(chosen, _)| *chosen == target) {
                    Some((_, count)) => *count += seat.bite_votes(),
                    None => ranked.push((target, seat.bite_votes())),
                }
            }
        }
        ranked.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        let mut bites: Vec<PlayerId> = ranked.into_iter().map(|(target, _)| target).collect();
        bites.truncate(self.bites_per_night);
        let mut prey: Vec<PlayerId> = self
            .alive_ids()
            .filter(|&id| !self.is_wolf(id) && !bites.contains(&id))
            .collect();
        prey.shuffle(rng);
        let missing = self.bites_per_night.saturating_sub(bites.len());
        bites.extend(prey.into_iter().take(missing));
        (bites.first().copied(), bites.get(1).copied())
    }

    fn most_voted_bite<R>(&self, rng: &mut R) -> Option<PlayerId>
    where
        R: Rng + ?Sized,
    {
        let night = self.night()?;
        let mut votes: BTreeMap<PlayerId, u32> = BTreeMap::new();
        for seat in self
            .seats
            .iter()
            .filter(|seat| seat.alive && seat.is_wolf())
        {
            if let Some(&target) = night.wolf_choices.get(&seat.id) {
                *votes.entry(target).or_default() += seat.bite_votes();
            }
        }
        let most = votes.values().copied().max()?;
        let leaders: Vec<PlayerId> = votes
            .into_iter()
            .filter(|&(_, count)| count == most)
            .map(|(target, _)| target)
            .collect();
        leaders.choose(rng).copied()
    }

    fn agreed_wolf_target(&self) -> Option<PlayerId> {
        let night = self.night()?;
        let mut choices = self
            .seats
            .iter()
            .filter(|seat| seat.alive && seat.is_wolf())
            .map(|seat| night.wolf_choices.get(&seat.id).copied());
        let first = choices.next()??;
        choices.all(|choice| choice == Some(first)).then_some(first)
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::domain::game::{
        settings::{RoomSettings, SettingsPatch},
        state::{HeadhunterContract, Seat, Winner},
    };

    const FULL: [Role; 9] = [
        Role::Werewolf,
        Role::Werewolf,
        Role::Seer,
        Role::Guard,
        Role::Witch,
        Role::Hunter,
        Role::Cupid,
        Role::Villager,
        Role::Villager,
    ];
    const WOLF_A: usize = 0;
    const WOLF_B: usize = 1;
    const SEER: usize = 2;
    const GUARD: usize = 3;
    const WITCH: usize = 4;
    const CUPID: usize = 6;
    const VILLAGER: usize = 7;
    const PAIRED_VILLAGER: usize = 8;

    fn rng() -> StdRng {
        StdRng::seed_from_u64(42)
    }

    fn unpaired_game() -> (Game, Vec<PlayerId>) {
        Game::for_test(&FULL, RoomSettings::default())
    }

    fn paired_game(settings: RoomSettings) -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = Game::for_test(&FULL, settings);
        game.submit_night_action(
            ids[CUPID],
            NightAction::CupidPair {
                a: ids[CUPID],
                b: ids[PAIRED_VILLAGER],
            },
        )
        .expect("Cupid ghép hợp lệ");
        (game, ids)
    }

    fn full_game() -> (Game, Vec<PlayerId>) {
        paired_game(RoomSettings::default())
    }

    fn decoy_everyone_else(game: &mut Game) {
        let pending: Vec<PlayerId> = game
            .alive_ids()
            .filter(|&id| {
                game.night_prompt(id)
                    .is_some_and(|p| p.action == PromptAction::Decoy && !p.submitted)
            })
            .collect();
        for id in pending {
            game.submit_night_action(id, NightAction::Decoy { target: id })
                .expect("thao tác giả hợp lệ");
        }
    }

    fn decoy(game: &mut Game, player: PlayerId, target: PlayerId) {
        game.submit_night_action(player, NightAction::Decoy { target })
            .expect("thao tác giả hợp lệ");
    }

    fn pass_step_unguarded(game: &mut Game, rng: &mut StdRng) -> NightProgress {
        if step(game) == NightStep::Guard
            && let Some(guard) = game.holder_of(Role::Guard)
            && let Some(night) = game.night_mut()
        {
            night.submitted.insert(guard);
        }
        game.advance_night(rng).expect("đang là đêm")
    }

    fn reach_dawn(game: &mut Game, rng: &mut StdRng) {
        while game.night().is_some() {
            pass_step_unguarded(game, rng);
        }
    }

    #[test]
    fn last_decoy_of_the_night_is_the_suspicion_that_counts() {
        let (mut game, ids) = unpaired_game();
        let mut rng = rng();
        decoy(&mut game, ids[VILLAGER], ids[SEER]);
        decoy(&mut game, ids[WOLF_A], ids[SEER]);
        decoy(&mut game, ids[GUARD], ids[WOLF_A]);
        advance_to(&mut game, NightStep::Guard, &mut rng);
        decoy(&mut game, ids[VILLAGER], ids[WOLF_A]);
        assert!(game.suspects().is_empty(), "chưa sáng thì chưa công bố");

        reach_dawn(&mut game, &mut rng);
        assert_eq!(game.suspects(), [ids[WOLF_A]]);
        let suspicions = game
            .take_log()
            .into_iter()
            .find_map(|entry| match entry {
                LogEntry::NightResolved { suspicions, .. } => Some(suspicions),
                _ => None,
            })
            .expect("có bản ghi đêm");
        assert_eq!(
            suspicions,
            BTreeMap::from([
                (ids[VILLAGER], ids[WOLF_A]),
                (ids[WOLF_A], ids[SEER]),
                (ids[GUARD], ids[WOLF_A]),
            ])
        );
    }

    #[test]
    fn tied_suspects_are_all_named_in_seat_order() {
        let (mut game, ids) = unpaired_game();
        decoy(&mut game, ids[VILLAGER], ids[WITCH]);
        decoy(&mut game, ids[SEER], ids[WOLF_B]);
        reach_dawn(&mut game, &mut rng());
        assert_eq!(game.suspects(), [ids[WOLF_B], ids[WITCH]]);
    }

    #[test]
    fn picking_yourself_is_not_a_suspicion_and_clears_the_earlier_one() {
        let (mut game, ids) = unpaired_game();
        let mut rng = rng();
        decoy(&mut game, ids[VILLAGER], ids[SEER]);
        advance_to(&mut game, NightStep::Guard, &mut rng);
        decoy(&mut game, ids[VILLAGER], ids[VILLAGER]);
        reach_dawn(&mut game, &mut rng);
        assert!(game.suspects().is_empty());
    }

    #[test]
    fn suspects_are_hidden_when_the_room_turns_them_off() {
        let mut settings = RoomSettings::default();
        settings
            .apply(
                SettingsPatch {
                    announce_suspects: Some(false),
                    ..SettingsPatch::default()
                },
                9,
            )
            .expect("hợp lệ");
        let (mut game, ids) = Game::for_test(&FULL, settings);
        decoy(&mut game, ids[VILLAGER], ids[SEER]);
        reach_dawn(&mut game, &mut rng());
        assert!(game.suspects().is_empty());
    }

    #[test]
    fn suspects_are_forgotten_when_the_next_night_falls() {
        let (mut game, ids) = unpaired_game();
        decoy(&mut game, ids[VILLAGER], ids[SEER]);
        reach_dawn(&mut game, &mut rng());
        assert!(!game.suspects().is_empty());
        game.phase = Phase::Discussion;
        game.begin_night().expect("sang đêm 2");
        assert!(game.suspects().is_empty());
    }

    fn step(game: &Game) -> NightStep {
        game.night().expect("đang là đêm").step()
    }

    fn advance_to(game: &mut Game, target: NightStep, rng: &mut StdRng) {
        while step(game) != target {
            pass_step_unguarded(game, rng);
        }
    }

    fn finish_night(game: &mut Game, rng: &mut StdRng) -> NightOutcome {
        loop {
            if let NightProgress::Dawn(outcome) = pass_step_unguarded(game, rng) {
                return outcome;
            }
        }
    }

    fn deaths(outcome: &NightOutcome) -> Vec<PlayerId> {
        outcome.deaths.iter().map(|death| death.player).collect()
    }

    fn bite(game: &mut Game, ids: &[PlayerId], target: PlayerId, rng: &mut StdRng) {
        advance_to(game, NightStep::Wolves, rng);
        for wolf in [WOLF_A, WOLF_B] {
            game.submit_night_action(ids[wolf], NightAction::WolfChoose { target })
                .expect("Sói chọn hợp lệ");
        }
    }

    #[test]
    fn first_night_runs_every_step_in_order() {
        let (mut game, _) = full_game();
        let mut rng = rng();
        let mut seen = vec![step(&game)];
        while let NightProgress::Step(next) = game.advance_night(&mut rng).expect("đang là đêm")
        {
            seen.push(next);
        }
        assert_eq!(
            seen,
            [
                NightStep::Cupid,
                NightStep::Guard,
                NightStep::Hunter,
                NightStep::Wolves,
                NightStep::Witch,
                NightStep::Seer
            ]
        );
        assert!(game.night().is_none());
    }

    #[test]
    fn cupid_only_runs_on_first_night_and_disabled_roles_are_skipped() {
        let (mut game, _) = full_game();
        let mut rng = rng();
        finish_night(&mut game, &mut rng);
        assert_eq!(game.begin_night(), Ok(NightStep::Guard));

        let (game, _) = Game::for_test(
            &[
                Role::Werewolf,
                Role::Seer,
                Role::Villager,
                Role::Villager,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        assert_eq!(step(&game), NightStep::Wolves);
    }

    #[test]
    fn everyone_alive_gets_same_targets_and_non_actors_get_decoy() {
        let (game, ids) = full_game();
        let all_alive: Vec<PlayerId> = game.alive_ids().collect();
        for (index, &id) in ids.iter().enumerate() {
            let prompt = game.night_prompt(id).expect("ai còn sống cũng có prompt");
            assert_eq!(prompt.targets, all_alive);
            let expected = if index == CUPID {
                PromptAction::CupidPair
            } else {
                PromptAction::Decoy
            };
            assert_eq!(prompt.action, expected, "người thứ {index}");
        }
    }

    #[test]
    fn step_completes_only_when_every_alive_player_submitted() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Guard, &mut rng);
        assert!(!game.night_step_complete());
        game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[SEER] })
            .expect("hợp lệ");
        assert!(!game.night_step_complete());
        decoy_everyone_else(&mut game);
        assert!(game.night_step_complete());
    }

    #[test]
    fn wolves_end_the_step_early_only_by_agreeing_and_can_change_choice() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Wolves, &mut rng);
        decoy_everyone_else(&mut game);

        game.submit_night_action(ids[WOLF_A], NightAction::WolfChoose { target: ids[SEER] })
            .expect("hợp lệ");
        game.submit_night_action(ids[WOLF_B], NightAction::WolfChoose { target: ids[GUARD] })
            .expect("hợp lệ");
        assert!(!game.night_step_complete());

        game.submit_night_action(ids[WOLF_B], NightAction::WolfChoose { target: ids[SEER] })
            .expect("Sói được đổi lựa chọn");
        assert!(game.night_step_complete());

        game.submit_night_action(ids[WOLF_A], NightAction::WolfChoose { target: ids[WITCH] })
            .expect("hợp lệ");
        assert!(
            !game.night_step_complete(),
            "đổi lựa chọn làm mất thống nhất"
        );

        let prompt = game.night_prompt(ids[WOLF_A]).expect("có prompt");
        assert_eq!(
            prompt.wolf_choices,
            [(ids[WOLF_A], ids[WITCH]), (ids[WOLF_B], ids[SEER])]
                .into_iter()
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .collect::<Vec<_>>()
        );
        assert!(
            game.night_prompt(ids[VILLAGER])
                .expect("có prompt")
                .wolf_choices
                .is_empty(),
            "người không phải Sói không thấy lựa chọn của Sói"
        );
    }

    #[test]
    fn pack_bites_the_most_voted_target_and_ties_are_random() {
        const WOLF: Role = Role::Werewolf;
        const ALPHA: Role = Role::AlphaWolf;
        let (a, b, c) = (Some(0), Some(1), Some(2));
        let cases = [
            (vec![WOLF, WOLF], vec![a, a], vec![a]),
            (vec![WOLF, WOLF], vec![a, b], vec![a, b]),
            (vec![WOLF, WOLF], vec![a, None], vec![a]),
            (vec![WOLF, WOLF], vec![None, None], vec![None]),
            (vec![WOLF, WOLF, WOLF], vec![a, a, b], vec![a]),
            (vec![WOLF, WOLF, WOLF], vec![a, b, c], vec![a, b, c]),
            (vec![ALPHA, WOLF], vec![a, b], vec![a]),
            (vec![ALPHA, WOLF], vec![None, b], vec![b]),
            (vec![ALPHA, WOLF, WOLF], vec![a, b, b], vec![a, b]),
            (vec![ALPHA, WOLF, WOLF], vec![a, b, c], vec![a]),
            (vec![ALPHA, WOLF, WOLF, WOLF], vec![a, b, b, b], vec![b]),
            (
                vec![ALPHA, WOLF, WOLF, WOLF, WOLF],
                vec![a, b, b, c, None],
                vec![a, b],
            ),
        ];
        for (pack, choices, expected) in cases {
            let mut roles = pack.clone();
            roles.extend([Role::Villager; 6]);
            let mut bitten = BTreeSet::new();
            for seed in 0..60 {
                let (mut game, ids) = Game::for_test(&roles, RoomSettings::default());
                let prey = &ids[pack.len()..];
                for (&wolf, choice) in ids.iter().zip(&choices) {
                    if let Some(index) = *choice {
                        game.submit_night_action(
                            wolf,
                            NightAction::WolfChoose {
                                target: prey[index],
                            },
                        )
                        .expect("hợp lệ");
                    }
                }
                let outcome = finish_night(&mut game, &mut StdRng::seed_from_u64(seed));
                let dead = deaths(&outcome);
                assert!(dead.len() <= 1);
                bitten.insert(
                    dead.first()
                        .and_then(|dead| prey.iter().position(|id| id == dead)),
                );
            }
            assert_eq!(
                bitten,
                expected.into_iter().collect::<BTreeSet<_>>(),
                "{pack:?} chọn {choices:?}"
            );
        }
    }

    #[test]
    fn disagreeing_pack_waits_for_the_clock_even_with_an_alpha() {
        let (mut game, ids) = Game::for_test(
            &[
                Role::AlphaWolf,
                Role::Werewolf,
                Role::Villager,
                Role::Villager,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        decoy_everyone_else(&mut game);
        for (wolf, target) in [(0, 2), (1, 3)] {
            game.submit_night_action(
                ids[wolf],
                NightAction::WolfChoose {
                    target: ids[target],
                },
            )
            .expect("hợp lệ");
        }
        assert!(!game.night_step_complete());
        game.submit_night_action(ids[1], NightAction::WolfChoose { target: ids[2] })
            .expect("đổi được");
        assert!(game.night_step_complete());
    }

    #[test]
    fn single_submission_steps_reject_resubmit() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Guard, &mut rng);
        game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[SEER] })
            .expect("hợp lệ");
        assert_eq!(
            game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[WITCH] }),
            Err(GameError::AlreadySubmitted)
        );
        game.submit_night_action(ids[VILLAGER], NightAction::Decoy { target: ids[SEER] })
            .expect("hợp lệ");
        assert_eq!(
            game.submit_night_action(ids[VILLAGER], NightAction::Decoy { target: ids[SEER] }),
            Err(GameError::AlreadySubmitted)
        );
    }

    #[test]
    fn bite_kills_unless_guarded_or_saved() {
        let mut rng = rng();

        let (mut game, ids) = full_game();
        bite(&mut game, &ids, ids[VILLAGER], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(
            outcome.deaths,
            [Death {
                player: ids[VILLAGER],
                cause: DeathCause::Bitten
            }]
        );
        assert!(!game.is_alive(ids[VILLAGER]));

        let (mut game, ids) = full_game();
        advance_to(&mut game, NightStep::Guard, &mut rng);
        game.submit_night_action(
            ids[GUARD],
            NightAction::GuardProtect {
                target: ids[VILLAGER],
            },
        )
        .expect("hợp lệ");
        bite(&mut game, &ids, ids[VILLAGER], &mut rng);
        assert!(finish_night(&mut game, &mut rng).deaths.is_empty());

        let (mut game, ids) = full_game();
        bite(&mut game, &ids, ids[WITCH], &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        game.submit_night_action(
            ids[WITCH],
            NightAction::WitchAct {
                save: true,
                poison: None,
            },
        )
        .expect("Phù thủy được tự cứu");
        assert!(finish_night(&mut game, &mut rng).deaths.is_empty());
    }

    #[test]
    fn witch_sees_bite_even_when_guarded_and_guard_does_not_block_poison() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Guard, &mut rng);
        game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[SEER] })
            .expect("hợp lệ");
        bite(&mut game, &ids, ids[SEER], &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        assert_eq!(
            game.night_prompt(ids[WITCH]).expect("có prompt").bitten,
            Some(ids[SEER])
        );
        assert_eq!(
            game.night_prompt(ids[VILLAGER]).expect("có prompt").bitten,
            None
        );

        game.submit_night_action(
            ids[WITCH],
            NightAction::WitchAct {
                save: false,
                poison: Some(ids[SEER]),
            },
        )
        .expect("hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(
            outcome.deaths,
            [Death {
                player: ids[SEER],
                cause: DeathCause::Poisoned
            }]
        );
    }

    #[test]
    fn witch_can_use_both_potions_once_per_game() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        bite(&mut game, &ids, ids[SEER], &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        game.submit_night_action(
            ids[WITCH],
            NightAction::WitchAct {
                save: true,
                poison: Some(ids[VILLAGER]),
            },
        )
        .expect("được dùng cả 2 bình trong 1 đêm");
        assert_eq!(deaths(&finish_night(&mut game, &mut rng)), [ids[VILLAGER]]);
        assert_eq!(
            game.witch_potions(),
            crate::domain::game::state::WitchPotions {
                save_used: true,
                poison_used: true
            }
        );

        game.begin_night().expect("đêm 2");
        bite(&mut game, &ids, ids[SEER], &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        for action in [
            NightAction::WitchAct {
                save: true,
                poison: None,
            },
            NightAction::WitchAct {
                save: false,
                poison: Some(ids[GUARD]),
            },
        ] {
            assert_eq!(
                game.submit_night_action(ids[WITCH], action),
                Err(GameError::PotionUsed)
            );
        }
    }

    #[test]
    fn witch_target_rules() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Witch, &mut rng);
        assert_eq!(
            game.submit_night_action(
                ids[WITCH],
                NightAction::WitchAct {
                    save: true,
                    poison: None
                }
            ),
            Err(GameError::NothingToSave)
        );
        assert_eq!(
            game.submit_night_action(
                ids[WITCH],
                NightAction::WitchAct {
                    save: false,
                    poison: Some(ids[WITCH])
                }
            ),
            Err(GameError::TargetIsSelf)
        );
        game.submit_night_action(
            ids[WITCH],
            NightAction::WitchAct {
                save: false,
                poison: None,
            },
        )
        .expect("không dùng bình nào cũng hợp lệ");
        assert_eq!(game.witch_potions(), Default::default());
    }

    #[test]
    fn witch_bite_visibility_after_save_follows_setting() {
        for (sees, expected) in [(true, true), (false, false)] {
            let mut settings = RoomSettings::default();
            settings
                .apply(
                    SettingsPatch {
                        witch_sees_bite_after_save: Some(sees),
                        ..SettingsPatch::default()
                    },
                    9,
                )
                .expect("hợp lệ");
            let (mut game, ids) = paired_game(settings);
            let mut rng = rng();
            bite(&mut game, &ids, ids[SEER], &mut rng);
            advance_to(&mut game, NightStep::Witch, &mut rng);
            game.submit_night_action(
                ids[WITCH],
                NightAction::WitchAct {
                    save: true,
                    poison: None,
                },
            )
            .expect("hợp lệ");
            finish_night(&mut game, &mut rng);

            game.begin_night().expect("đêm 2");
            bite(&mut game, &ids, ids[GUARD], &mut rng);
            advance_to(&mut game, NightStep::Witch, &mut rng);
            let bitten = game.night_prompt(ids[WITCH]).expect("có prompt").bitten;
            assert_eq!(
                bitten.is_some(),
                expected,
                "witch_sees_bite_after_save = {sees}"
            );
        }
    }

    #[test]
    fn guard_cannot_protect_same_player_on_consecutive_nights() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        let protect = |game: &mut Game| {
            game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[SEER] })
        };

        advance_to(&mut game, NightStep::Guard, &mut rng);
        protect(&mut game).expect("đêm 1");
        finish_night(&mut game, &mut rng);

        game.begin_night().expect("đêm 2");
        assert_eq!(protect(&mut game), Err(GameError::GuardRepeatTarget));
        game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[GUARD] })
            .expect("được tự bảo vệ");
        finish_night(&mut game, &mut rng);

        game.begin_night().expect("đêm 3");
        protect(&mut game).expect("không liền đêm");
    }

    fn pass_night_idle(game: &mut Game, rng: &mut StdRng) {
        while game.night().is_some() {
            game.advance_night(rng).expect("đang là đêm");
        }
    }

    fn night_actions(game: &mut Game) -> (Option<PlayerId>, Option<SeerResult>) {
        game.take_log()
            .into_iter()
            .rev()
            .find_map(|entry| match entry {
                LogEntry::NightResolved {
                    guard_target,
                    seer_check,
                    ..
                } => Some((guard_target, seer_check)),
                _ => None,
            })
            .expect("có bản ghi đêm")
    }

    #[test]
    fn idle_guard_protects_a_random_player_other_than_last_night() {
        let mut protected_self = false;
        for seed in 0..50 {
            let (mut game, ids) = full_game();
            let mut rng = StdRng::seed_from_u64(seed);
            let mut previous = None;
            for _ in 0..4 {
                pass_night_idle(&mut game, &mut rng);
                let (target, _) = night_actions(&mut game);
                assert!(target.is_some_and(|id| game.is_alive(id)));
                assert_ne!(target, previous, "seed {seed}");
                assert_eq!(game.guard_last_target(), target);
                protected_self |= target == Some(ids[GUARD]);
                previous = target;
                next_night(&mut game);
            }
        }
        assert!(protected_self, "máy chọn được cả chính Bảo vệ");
    }

    #[test]
    fn idle_seer_checks_a_random_other_player_than_last_night() {
        for seed in 0..50 {
            let (mut game, ids) = full_game();
            let mut rng = StdRng::seed_from_u64(seed);
            let mut previous = None;
            for night in 1..=4 {
                pass_night_idle(&mut game, &mut rng);
                let (_, check) = night_actions(&mut game);
                let result = check.expect("máy đã soi thay");
                assert_eq!(game.seer_results().len(), night);
                assert_eq!(game.seer_results().last(), Some(&result));
                assert_eq!(
                    game.seat(result.target).map(Seat::alignment),
                    Some(result.alignment)
                );
                assert!(game.is_alive(result.target));
                assert_ne!(result.target, ids[SEER], "seed {seed}");
                assert_ne!(Some(result.target), previous, "seed {seed}");
                previous = Some(result.target);
                next_night(&mut game);
            }
        }
    }

    #[test]
    fn submitted_guard_and_seer_choices_are_never_replaced() {
        for seed in 0..20 {
            let (mut game, ids) = full_game();
            let mut rng = StdRng::seed_from_u64(seed);
            advance_to(&mut game, NightStep::Guard, &mut rng);
            game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[SEER] })
                .expect("hợp lệ");
            advance_to(&mut game, NightStep::Seer, &mut rng);
            game.submit_night_action(
                ids[SEER],
                NightAction::SeerCheck {
                    target: ids[WOLF_A],
                },
            )
            .expect("hợp lệ");
            pass_night_idle(&mut game, &mut rng);
            let (guarded, check) = night_actions(&mut game);
            assert_eq!(guarded, Some(ids[SEER]));
            assert_eq!(check.map(|result| result.target), Some(ids[WOLF_A]));
            assert_eq!(game.seer_results().len(), 1);
        }
    }

    #[test]
    fn nobody_acts_for_a_dead_or_powerless_guard_and_seer() {
        let (mut dead, ids) = full_game();
        dead.mark_dead(ids[GUARD]);
        dead.mark_dead(ids[SEER]);
        let (mut powerless, _) = full_game();
        powerless.powers_lost = true;
        for mut game in [dead, powerless] {
            pass_night_idle(&mut game, &mut rng());
            assert_eq!(night_actions(&mut game), (None, None));
            assert_eq!(game.guard_last_target(), None);
            assert!(game.seer_results().is_empty());
        }
    }

    #[test]
    fn idle_seer_never_knows_before_the_step_ends() {
        let (mut game, _) = full_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Seer, &mut rng);
        assert!(game.seer_results().is_empty());
        game.advance_night(&mut rng).expect("đang là đêm");
        assert_eq!(game.seer_results().len(), 1);
    }

    #[test]
    fn seer_learns_alignment_immediately_and_cannot_check_self() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Seer, &mut rng);
        assert_eq!(
            game.submit_night_action(ids[SEER], NightAction::SeerCheck { target: ids[SEER] }),
            Err(GameError::TargetIsSelf)
        );
        game.submit_night_action(
            ids[SEER],
            NightAction::SeerCheck {
                target: ids[WOLF_A],
            },
        )
        .expect("hợp lệ");
        assert_eq!(
            game.seer_results(),
            [SeerResult {
                target: ids[WOLF_A],
                alignment: Alignment::Evil
            }]
        );
    }

    #[test]
    fn wolves_may_bite_a_wolf() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        bite(&mut game, &ids, ids[WOLF_A], &mut rng);
        assert_eq!(deaths(&finish_night(&mut game, &mut rng)), [ids[WOLF_A]]);
    }

    #[test]
    fn cupid_pairs_lovers_or_server_pairs_randomly_on_timeout() {
        let (mut game, ids) = unpaired_game();
        let mut rng = rng();
        assert_eq!(
            game.submit_night_action(
                ids[CUPID],
                NightAction::CupidPair {
                    a: ids[SEER],
                    b: ids[SEER]
                }
            ),
            Err(GameError::LoversMustDiffer)
        );
        game.submit_night_action(
            ids[CUPID],
            NightAction::CupidPair {
                a: ids[CUPID],
                b: ids[WOLF_A],
            },
        )
        .expect("được ghép chính mình");
        game.advance_night(&mut rng).expect("đang là đêm");
        assert_eq!(game.lovers(), Some([ids[CUPID], ids[WOLF_A]]));

        for seed in 0..20 {
            let (mut game, _) = unpaired_game();
            let mut rng = StdRng::seed_from_u64(seed);
            game.advance_night(&mut rng).expect("đang là đêm");
            let [a, b] = game.lovers().expect("hết giờ thì máy tự ghép");
            assert_ne!(a, b);
            assert!(game.is_alive(a) && game.is_alive(b));
        }
    }

    #[test]
    fn dead_role_holder_still_gets_a_step_filled_with_decoys() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        bite(&mut game, &ids, ids[SEER], &mut rng);
        finish_night(&mut game, &mut rng);

        game.begin_night().expect("đêm 2");
        advance_to(&mut game, NightStep::Seer, &mut rng);
        assert!(
            game.night_prompt(ids[SEER]).is_none(),
            "người chết không có prompt"
        );
        assert_eq!(
            game.submit_night_action(
                ids[SEER],
                NightAction::SeerCheck {
                    target: ids[WOLF_A]
                }
            ),
            Err(GameError::NotYourTurn)
        );
        assert!(
            game.alive_ids()
                .all(|id| game.night_prompt(id).map(|p| p.action) == Some(PromptAction::Decoy))
        );
        decoy_everyone_else(&mut game);
        assert!(game.night_step_complete());
    }

    #[test]
    fn rejects_wrong_action_phase_and_dead_targets() {
        let (mut game, ids) = full_game();
        let mut rng = rng();
        assert_eq!(
            game.submit_night_action(ids[GUARD], NightAction::GuardProtect { target: ids[SEER] }),
            Err(GameError::NotYourTurn),
            "chưa tới bước Bảo vệ"
        );

        bite(&mut game, &ids, ids[VILLAGER], &mut rng);
        finish_night(&mut game, &mut rng);
        assert_eq!(
            game.submit_night_action(ids[SEER], NightAction::Decoy { target: ids[SEER] }),
            Err(GameError::InvalidPhase)
        );
        assert_eq!(game.advance_night(&mut rng), Err(GameError::InvalidPhase));

        game.begin_night().expect("đêm 2");
        assert_eq!(game.begin_night(), Err(GameError::InvalidPhase));
        assert_eq!(
            game.submit_night_action(
                ids[SEER],
                NightAction::Decoy {
                    target: ids[VILLAGER]
                }
            ),
            Err(GameError::TargetNotAlive)
        );
    }

    const HALF_GAME: [Role; 7] = [
        Role::Werewolf,
        Role::HalfWolf,
        Role::Seer,
        Role::Guard,
        Role::Witch,
        Role::Villager,
        Role::Villager,
    ];
    const LONE_WOLF: usize = 0;
    const HALF: usize = 1;
    const HALF_SEER: usize = 2;
    const HALF_GUARD: usize = 3;
    const HALF_WITCH: usize = 4;
    const HALF_VILLAGER: usize = 5;

    fn half_game() -> (Game, Vec<PlayerId>) {
        Game::for_test(&HALF_GAME, RoomSettings::default())
    }

    fn lone_bite(game: &mut Game, ids: &[PlayerId], target: PlayerId, rng: &mut StdRng) {
        advance_to(game, NightStep::Wolves, rng);
        game.submit_night_action(ids[LONE_WOLF], NightAction::WolfChoose { target })
            .expect("Sói chọn hợp lệ");
    }

    fn next_night(game: &mut Game) {
        game.begin_night().expect("sang đêm mới được");
    }

    #[test]
    fn bitten_half_wolf_turns_instead_of_dying_and_joins_the_pack() {
        let (mut game, ids) = half_game();
        let mut rng = rng();
        lone_bite(&mut game, &ids, ids[HALF], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert!(deaths(&outcome).is_empty(), "không ai chết");
        assert_eq!(outcome.turned, Some(ids[HALF]));
        assert!(game.is_alive(ids[HALF]));
        assert!(game.is_wolf(ids[HALF]));

        next_night(&mut game);
        advance_to(&mut game, NightStep::Wolves, &mut rng);
        let prompt = game.night_prompt(ids[HALF]).expect("còn sống");
        assert_eq!(prompt.action, PromptAction::WolfChoose);
        game.submit_night_action(
            ids[LONE_WOLF],
            NightAction::WolfChoose {
                target: ids[HALF_VILLAGER],
            },
        )
        .expect("Sói chọn hợp lệ");
        decoy_everyone_else(&mut game);
        assert!(
            !game.night_step_complete(),
            "Bán sói đã hóa phải thống nhất cùng bầy"
        );
        game.submit_night_action(
            ids[HALF],
            NightAction::WolfChoose {
                target: ids[HALF_VILLAGER],
            },
        )
        .expect("Bán sói chọn hợp lệ");
        assert!(game.night_step_complete());
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[HALF_VILLAGER]]);
        assert_eq!(outcome.turned, None);
    }

    #[test]
    fn unturned_half_wolf_only_gets_a_decoy_at_the_wolves_step() {
        let (mut game, ids) = half_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Wolves, &mut rng);
        let prompt = game.night_prompt(ids[HALF]).expect("còn sống");
        assert_eq!(prompt.action, PromptAction::Decoy);
        assert!(prompt.wolf_choices.is_empty());
    }

    #[test]
    fn guarded_or_saved_half_wolf_does_not_turn() {
        let (mut game, ids) = half_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Guard, &mut rng);
        game.submit_night_action(
            ids[HALF_GUARD],
            NightAction::GuardProtect { target: ids[HALF] },
        )
        .expect("Bảo vệ hợp lệ");
        lone_bite(&mut game, &ids, ids[HALF], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(outcome.turned, None);
        assert!(!game.is_wolf(ids[HALF]));

        let (mut game, ids) = half_game();
        lone_bite(&mut game, &ids, ids[HALF], &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        let prompt = game.night_prompt(ids[HALF_WITCH]).expect("còn sống");
        assert_eq!(
            prompt.bitten,
            Some(ids[HALF]),
            "Phù thủy vẫn thấy ai bị cắn"
        );
        game.submit_night_action(
            ids[HALF_WITCH],
            NightAction::WitchAct {
                save: true,
                poison: None,
            },
        )
        .expect("cứu hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(outcome.turned, None);
        assert!(deaths(&outcome).is_empty());
        assert!(!game.is_wolf(ids[HALF]));
    }

    #[test]
    fn bitten_and_poisoned_half_wolf_dies_without_turning() {
        let (mut game, ids) = half_game();
        let mut rng = rng();
        lone_bite(&mut game, &ids, ids[HALF], &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        game.submit_night_action(
            ids[HALF_WITCH],
            NightAction::WitchAct {
                save: false,
                poison: Some(ids[HALF]),
            },
        )
        .expect("độc hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(outcome.turned, None);
        assert_eq!(deaths(&outcome), [ids[HALF]]);
        assert!(!game.is_alive(ids[HALF]));
        assert!(!game.is_wolf(ids[HALF]));
    }

    #[test]
    fn seer_sees_half_wolf_as_good_before_and_evil_after_turning() {
        let (mut game, ids) = half_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Seer, &mut rng);
        game.submit_night_action(ids[HALF_SEER], NightAction::SeerCheck { target: ids[HALF] })
            .expect("soi hợp lệ");
        assert_eq!(
            game.seer_results().last().map(|result| result.alignment),
            Some(Alignment::Good)
        );

        let (mut game, ids) = half_game();
        lone_bite(&mut game, &ids, ids[HALF], &mut rng);
        finish_night(&mut game, &mut rng);
        next_night(&mut game);
        advance_to(&mut game, NightStep::Seer, &mut rng);
        game.submit_night_action(ids[HALF_SEER], NightAction::SeerCheck { target: ids[HALF] })
            .expect("soi hợp lệ");
        assert_eq!(
            game.seer_results().last().map(|result| result.alignment),
            Some(Alignment::Evil)
        );
    }

    #[test]
    fn turned_half_wolf_bitten_again_dies_like_a_wolf() {
        let (mut game, ids) = half_game();
        let mut rng = rng();
        lone_bite(&mut game, &ids, ids[HALF], &mut rng);
        finish_night(&mut game, &mut rng);
        next_night(&mut game);
        advance_to(&mut game, NightStep::Wolves, &mut rng);
        for wolf in [LONE_WOLF, HALF] {
            game.submit_night_action(ids[wolf], NightAction::WolfChoose { target: ids[HALF] })
                .expect("Sói chọn hợp lệ");
        }
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[HALF]]);
        assert_eq!(outcome.turned, None);
    }

    #[test]
    fn fool_only_gets_decoys_and_looks_unknown_to_the_seer() {
        let (mut game, ids) = Game::for_test(
            &[
                Role::Werewolf,
                Role::Fool,
                Role::Seer,
                Role::Villager,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        let mut rng = StdRng::seed_from_u64(1);
        let action = |game: &Game| game.night_prompt(ids[1]).map(|prompt| prompt.action);
        assert_eq!(action(&game), Some(PromptAction::Decoy), "bước Sói");
        game.advance(&mut rng).expect("sang bước Tiên tri");
        assert_eq!(action(&game), Some(PromptAction::Decoy), "bước Tiên tri");
        game.submit_night_action(ids[2], NightAction::SeerCheck { target: ids[1] })
            .expect("hợp lệ");
        assert_eq!(
            game.seer_results().last().map(|result| result.alignment),
            Some(Alignment::Unknown)
        );
    }

    #[test]
    fn traitor_only_gets_decoys_is_not_in_the_pack_and_looks_unknown_to_the_seer() {
        let (mut game, ids) = Game::for_test(
            &[
                Role::Werewolf,
                Role::Traitor,
                Role::Seer,
                Role::Villager,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        let mut rng = rng();
        let traitor_prompt = game.night_prompt(ids[1]).expect("còn sống");
        assert_eq!(traitor_prompt.action, PromptAction::Decoy, "bước Sói");
        assert!(traitor_prompt.wolf_choices.is_empty());
        game.submit_night_action(ids[0], NightAction::WolfChoose { target: ids[1] })
            .expect("Sói không biết ai là Kẻ phản bội nên cắn được");
        decoy_everyone_else(&mut game);
        assert!(
            game.night_step_complete(),
            "Kẻ phản bội không phải thống nhất cùng bầy"
        );
        advance_to(&mut game, NightStep::Seer, &mut rng);
        game.submit_night_action(ids[2], NightAction::SeerCheck { target: ids[1] })
            .expect("soi hợp lệ");
        assert_eq!(
            game.seer_results().last().map(|result| result.alignment),
            Some(Alignment::Unknown)
        );
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[1]], "Sói cắn nhầm đồng minh");
    }

    const ELDER_GAME: [Role; 6] = [
        Role::Werewolf,
        Role::Elder,
        Role::Guard,
        Role::Witch,
        Role::Villager,
        Role::Villager,
    ];
    const ELDER_WOLF: usize = 0;
    const ELDER: usize = 1;
    const ELDER_GUARD: usize = 2;
    const ELDER_WITCH: usize = 3;

    fn elder_game() -> (Game, Vec<PlayerId>) {
        Game::for_test(&ELDER_GAME, RoomSettings::default())
    }

    fn bite_elder(game: &mut Game, ids: &[PlayerId], rng: &mut StdRng) {
        advance_to(game, NightStep::Wolves, rng);
        game.submit_night_action(
            ids[ELDER_WOLF],
            NightAction::WolfChoose { target: ids[ELDER] },
        )
        .expect("Sói chọn hợp lệ");
    }

    fn night_log(game: &mut Game) -> (Option<PlayerId>, bool) {
        game.take_log()
            .into_iter()
            .rev()
            .find_map(|entry| match entry {
                LogEntry::NightResolved {
                    elder_survived,
                    bear_growl,
                    ..
                } => Some((elder_survived, bear_growl)),
                _ => None,
            })
            .expect("có bản ghi đêm")
    }

    #[test]
    fn elder_survives_the_first_bite_and_dies_on_the_second() {
        let (mut game, ids) = elder_game();
        let mut rng = rng();
        bite_elder(&mut game, &ids, &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert!(deaths(&outcome).is_empty(), "không ai chết");
        assert!(game.is_alive(ids[ELDER]));
        assert!(game.elder_bitten());
        assert_eq!(night_log(&mut game), (Some(ids[ELDER]), false));

        next_night(&mut game);
        bite_elder(&mut game, &ids, &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(
            outcome.deaths,
            [Death {
                player: ids[ELDER],
                cause: DeathCause::Bitten,
            }]
        );
        assert_eq!(night_log(&mut game).0, None);
    }

    #[test]
    fn guarded_or_saved_elder_keeps_the_spare_life() {
        let (mut game, ids) = elder_game();
        let mut rng = rng();
        game.submit_night_action(
            ids[ELDER_GUARD],
            NightAction::GuardProtect { target: ids[ELDER] },
        )
        .expect("Bảo vệ hợp lệ");
        bite_elder(&mut game, &ids, &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert!(deaths(&outcome).is_empty());
        assert!(!game.elder_bitten(), "vết cắn không trúng");
        assert_eq!(night_log(&mut game).0, None);

        let (mut game, ids) = elder_game();
        bite_elder(&mut game, &ids, &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        game.submit_night_action(
            ids[ELDER_WITCH],
            NightAction::WitchAct {
                save: true,
                poison: None,
            },
        )
        .expect("cứu hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert!(deaths(&outcome).is_empty());
        assert!(!game.elder_bitten(), "được cứu nên vẫn còn mạng dự phòng");

        next_night(&mut game);
        bite_elder(&mut game, &ids, &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert!(deaths(&outcome).is_empty(), "lần cắn trúng đầu tiên");
        assert!(game.elder_bitten());
    }

    #[test]
    fn elder_bitten_and_poisoned_the_same_night_dies_of_poison() {
        let (mut game, ids) = elder_game();
        let mut rng = rng();
        bite_elder(&mut game, &ids, &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        game.submit_night_action(
            ids[ELDER_WITCH],
            NightAction::WitchAct {
                save: false,
                poison: Some(ids[ELDER]),
            },
        )
        .expect("độc hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(
            outcome.deaths,
            [Death {
                player: ids[ELDER],
                cause: DeathCause::Poisoned,
            }]
        );
        assert!(!game.powers_lost(), "chết vì độc không bị phạt");
        assert_eq!(night_log(&mut game).0, None);
    }

    #[test]
    fn roles_without_power_get_decoys_but_keep_their_step_and_old_results() {
        let (mut game, ids) = Game::for_test(
            &[
                Role::Werewolf,
                Role::Seer,
                Role::Guard,
                Role::Witch,
                Role::Villager,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        let mut rng = rng();
        advance_to(&mut game, NightStep::Seer, &mut rng);
        game.submit_night_action(ids[1], NightAction::SeerCheck { target: ids[0] })
            .expect("soi hợp lệ");
        finish_night(&mut game, &mut rng);
        game.powers_lost = true;

        next_night(&mut game);
        let mut steps = Vec::new();
        loop {
            let step = step(&game);
            steps.push(step);
            if step != NightStep::Wolves {
                for actor in [1, 2, 3] {
                    let prompt = game.night_prompt(ids[actor]).expect("còn sống");
                    assert_eq!(prompt.action, PromptAction::Decoy, "{step:?}");
                    assert_eq!(prompt.bitten, None);
                }
            }
            if let NightProgress::Dawn(_) = game.advance_night(&mut rng).expect("đang là đêm") {
                break;
            }
        }
        assert_eq!(
            steps,
            [
                NightStep::Guard,
                NightStep::Wolves,
                NightStep::Witch,
                NightStep::Seer
            ],
            "nhịp ván không đổi"
        );
        assert_eq!(game.seer_results().len(), 1, "kết quả cũ vẫn còn");
    }

    #[test]
    fn witch_without_power_cannot_use_potions() {
        let (mut game, ids) = elder_game();
        let mut rng = rng();
        game.powers_lost = true;
        bite_elder(&mut game, &ids, &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        assert_eq!(
            game.submit_night_action(
                ids[ELDER_WITCH],
                NightAction::WitchAct {
                    save: true,
                    poison: None,
                },
            ),
            Err(GameError::NotYourTurn)
        );
    }

    fn growls(roles: &[Role], dead: &[usize]) -> bool {
        let (mut game, ids) = Game::for_test(roles, RoomSettings::default());
        for &index in dead {
            game.mark_dead(ids[index]);
        }
        reach_dawn(&mut game, &mut rng());
        game.bear_growl()
    }

    #[test]
    fn bear_growls_only_for_a_living_wolf_in_the_two_adjacent_seats() {
        use Role::{BearTamer as B, Traitor as T, Villager as V, Werewolf as W};
        assert!(growls(&[B, W, V, V, V], &[]), "ghế phải");
        assert!(growls(&[W, B, V, V, V], &[]), "ghế trái");
        assert!(growls(&[B, V, V, V, W], &[]), "ghế cuối sát ghế đầu");
        assert!(growls(&[W, V, V, V, B], &[]), "ghế đầu sát ghế cuối");
        assert!(!growls(&[B, V, W, V, V], &[]), "cách một ghế");
        assert!(
            !growls(&[V, B, T, W, V], &[]),
            "Kẻ phản bội không làm gấu gầm"
        );
        assert!(!growls(&[V, B, W, V, V], &[2]), "Sói sát bên đã chết");
        assert!(
            !growls(&[V, B, V, W, V], &[2]),
            "ghế sát bên đã chết thì không xét người kế tiếp"
        );
        assert!(!growls(&[W, V, V, V, V], &[]), "không có Người nuôi gấu");
    }

    #[test]
    fn bear_tamer_killed_tonight_does_not_growl() {
        let (mut game, ids) = Game::for_test(
            &[
                Role::Werewolf,
                Role::BearTamer,
                Role::Villager,
                Role::Villager,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        let mut rng = rng();
        game.submit_night_action(ids[0], NightAction::WolfChoose { target: ids[1] })
            .expect("Sói chọn hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[1]]);
        assert!(!game.bear_growl());
        assert!(!night_log(&mut game).1);
    }

    #[test]
    fn bear_growls_at_a_half_wolf_that_turned_tonight_until_the_next_night() {
        let (mut game, ids) = Game::for_test(
            &[
                Role::Werewolf,
                Role::Villager,
                Role::BearTamer,
                Role::HalfWolf,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        let mut rng = rng();
        game.submit_night_action(ids[0], NightAction::WolfChoose { target: ids[3] })
            .expect("Sói chọn hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(outcome.turned, Some(ids[3]));
        assert!(game.bear_growl());
        assert!(night_log(&mut game).1);

        game.phase = Phase::Discussion;
        next_night(&mut game);
        assert!(!game.bear_growl(), "đêm mới thì tắt");
    }

    #[test]
    fn bear_without_power_never_growls() {
        let (mut game, _) = Game::for_test(
            &[
                Role::BearTamer,
                Role::Werewolf,
                Role::Villager,
                Role::Villager,
                Role::Villager,
            ],
            RoomSettings::default(),
        );
        game.powers_lost = true;
        reach_dawn(&mut game, &mut rng());
        assert!(!game.bear_growl());
    }

    const PIPER_GAME: [Role; 7] = [
        Role::Werewolf,
        Role::Piper,
        Role::Seer,
        Role::Witch,
        Role::Villager,
        Role::Villager,
        Role::Villager,
    ];
    const PIPER_WOLF: usize = 0;
    const PIPER: usize = 1;
    const PIPER_SEER: usize = 2;
    const PIPER_WITCH: usize = 3;
    const PIPER_VILLAGER: usize = 4;

    fn piper_game() -> (Game, Vec<PlayerId>) {
        Game::for_test(&PIPER_GAME, RoomSettings::default())
    }

    fn charm(
        game: &mut Game,
        piper: PlayerId,
        first: PlayerId,
        second: Option<PlayerId>,
    ) -> Result<(), GameError> {
        game.submit_night_action(piper, NightAction::PiperCharm { first, second })
    }

    fn charmed(game: &Game) -> Vec<PlayerId> {
        game.charmed().collect()
    }

    fn charm_log(game: &mut Game) -> Vec<PlayerId> {
        game.take_log()
            .into_iter()
            .rev()
            .find_map(|entry| match entry {
                LogEntry::NightResolved { charmed, .. } => Some(charmed),
                _ => None,
            })
            .expect("có bản ghi đêm")
    }

    #[test]
    fn piper_acts_last_and_only_the_piper_gets_the_charm_prompt() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Piper, &mut rng);
        for (index, &id) in ids.iter().enumerate() {
            let prompt = game.night_prompt(id).expect("còn sống");
            assert_eq!(prompt.targets.len(), ids.len());
            if index == PIPER {
                assert_eq!(prompt.action, PromptAction::PiperCharm);
                assert_eq!(prompt.charm_count, Some(2));
            } else {
                assert_eq!(prompt.action, PromptAction::Decoy);
                assert_eq!(prompt.charm_count, None);
            }
        }
        assert!(matches!(
            game.advance_night(&mut rng),
            Ok(NightProgress::Dawn(_))
        ));
    }

    #[test]
    fn charm_takes_effect_at_dawn_and_is_logged_in_seat_order() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Piper, &mut rng);
        charm(
            &mut game,
            ids[PIPER],
            ids[PIPER_VILLAGER],
            Some(ids[PIPER_WOLF]),
        )
        .expect("hợp lệ");
        assert!(charmed(&game).is_empty(), "chưa sáng thì chưa ai biết");
        assert_eq!(
            charm(&mut game, ids[PIPER], ids[PIPER_SEER], Some(ids[5])),
            Err(GameError::AlreadySubmitted)
        );
        finish_night(&mut game, &mut rng);
        let expected = [ids[PIPER_WOLF], ids[PIPER_VILLAGER]];
        assert_eq!(charmed(&game), expected);
        assert_eq!(charm_log(&mut game), expected);
        assert_eq!(game.role_of(ids[PIPER_WOLF]), Some(Role::Werewolf));
    }

    #[test]
    fn charm_target_rules() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        game.seats[PIPER_SEER].charmed = true;
        game.mark_dead(ids[6]);
        advance_to(&mut game, NightStep::Piper, &mut rng);
        let (piper, a, b) = (ids[PIPER], ids[PIPER_WOLF], ids[PIPER_VILLAGER]);
        for (first, second, error) in [
            (piper, Some(a), GameError::TargetIsSelf),
            (a, Some(piper), GameError::TargetIsSelf),
            (a, Some(ids[PIPER_SEER]), GameError::AlreadyCharmed),
            (a, Some(ids[6]), GameError::TargetNotAlive),
            (a, Some(a), GameError::CharmCount { needed: 2 }),
            (a, None, GameError::CharmCount { needed: 2 }),
        ] {
            assert_eq!(charm(&mut game, piper, first, second), Err(error));
        }
        assert_eq!(charm(&mut game, a, b, None), Err(GameError::NotYourTurn));
        charm(&mut game, piper, a, Some(b)).expect("lệnh sai không làm mất lượt");
    }

    #[test]
    fn piper_charms_one_when_only_one_is_left() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        for index in [PIPER_WOLF, PIPER_SEER, PIPER_WITCH, 5, 6] {
            game.seats[index].charmed = true;
        }
        advance_to(&mut game, NightStep::Piper, &mut rng);
        let prompt = game.night_prompt(ids[PIPER]).expect("còn sống");
        assert_eq!(prompt.charm_count, Some(1));
        charm(&mut game, ids[PIPER], ids[PIPER_VILLAGER], None).expect("hợp lệ");
        finish_night(&mut game, &mut rng);
        assert_eq!(charmed(&game).len(), ids.len() - 1);
    }

    #[test]
    fn idle_piper_charms_random_uncharmed_players() {
        for seed in 0..50 {
            let (mut game, ids) = piper_game();
            let mut rng = StdRng::seed_from_u64(seed);
            for expected in [2, 4, 6] {
                pass_night_idle(&mut game, &mut rng);
                assert_eq!(charm_log(&mut game).len(), 2, "seed {seed}");
                assert_eq!(charmed(&game).len(), expected, "seed {seed}");
                assert!(!charmed(&game).contains(&ids[PIPER]));
                next_night(&mut game);
            }
        }
    }

    #[test]
    fn dead_piper_keeps_the_step_but_charms_nobody() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        game.mark_dead(ids[PIPER]);
        advance_to(&mut game, NightStep::Piper, &mut rng);
        assert!(
            game.alive_ids()
                .all(|id| game.night_prompt(id).map(|p| p.action) == Some(PromptAction::Decoy))
        );
        finish_night(&mut game, &mut rng);
        assert!(charmed(&game).is_empty());
    }

    #[test]
    fn piper_killed_tonight_still_charms() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        lone_bite(&mut game, &ids, ids[PIPER], &mut rng);
        advance_to(&mut game, NightStep::Piper, &mut rng);
        charm(&mut game, ids[PIPER], ids[PIPER_SEER], Some(ids[5])).expect("hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[PIPER]]);
        assert_eq!(charmed(&game), [ids[PIPER_SEER], ids[5]]);
    }

    #[test]
    fn piper_keeps_the_power_when_the_village_loses_theirs() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        game.powers_lost = true;
        advance_to(&mut game, NightStep::Piper, &mut rng);
        charm(&mut game, ids[PIPER], ids[PIPER_SEER], Some(ids[5])).expect("vẫn mê hoặc được");
    }

    #[test]
    fn piper_looks_unknown_to_the_seer() {
        let (mut game, ids) = piper_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Seer, &mut rng);
        game.submit_night_action(
            ids[PIPER_SEER],
            NightAction::SeerCheck { target: ids[PIPER] },
        )
        .expect("soi hợp lệ");
        assert_eq!(
            game.seer_results().last().map(|result| result.alignment),
            Some(Alignment::Unknown)
        );
    }

    const TRAP_GAME: [Role; 10] = [
        Role::Werewolf,
        Role::Werewolf,
        Role::BeastHunter,
        Role::Guard,
        Role::Witch,
        Role::Hunter,
        Role::HalfWolf,
        Role::Elder,
        Role::Villager,
        Role::Villager,
    ];
    const TRAPPER: usize = 2;
    const TRAP_GUARD: usize = 3;
    const TRAP_WITCH: usize = 4;
    const HUNTER: usize = 5;
    const HALF_WOLF: usize = 6;
    const TRAP_ELDER: usize = 7;
    const PREY: usize = 8;
    const BYSTANDER: usize = 9;

    fn trap_game() -> (Game, Vec<PlayerId>) {
        Game::for_test(&TRAP_GAME, RoomSettings::default())
    }

    fn armed_trap_game(target: usize) -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = trap_game();
        game.trap = Some(ids[target]);
        (game, ids)
    }

    fn set_trap(
        game: &mut Game,
        ids: &[PlayerId],
        target: usize,
        rng: &mut StdRng,
    ) -> Result<(), GameError> {
        advance_to(game, NightStep::BeastHunter, rng);
        game.submit_night_action(
            ids[TRAPPER],
            NightAction::BeastHunterTrap {
                target: ids[target],
            },
        )
    }

    fn aim(
        game: &mut Game,
        ids: &[PlayerId],
        target: usize,
        rng: &mut StdRng,
    ) -> Result<(), GameError> {
        advance_to(game, NightStep::Hunter, rng);
        game.submit_night_action(
            ids[HUNTER],
            NightAction::HunterAim {
                target: ids[target],
            },
        )
    }

    fn witch_acts(
        game: &mut Game,
        ids: &[PlayerId],
        save: bool,
        poison: Option<usize>,
        rng: &mut StdRng,
    ) {
        advance_to(game, NightStep::Witch, rng);
        game.submit_night_action(
            ids[TRAP_WITCH],
            NightAction::WitchAct {
                save,
                poison: poison.map(|index| ids[index]),
            },
        )
        .expect("Phù thủy hợp lệ");
    }

    fn trap_log(game: &mut Game) -> (Option<PlayerId>, Option<PlayerId>, Option<PlayerId>) {
        game.take_log()
            .into_iter()
            .rev()
            .find_map(|entry| match entry {
                LogEntry::NightResolved {
                    trap_target,
                    trapped_wolf,
                    trap_saved,
                    ..
                } => Some((trap_target, trapped_wolf, trap_saved)),
                _ => None,
            })
            .expect("có bản ghi đêm")
    }

    fn assert_one_wolf_trapped(game: &Game, ids: &[PlayerId], outcome: &NightOutcome) -> PlayerId {
        assert_eq!(outcome.deaths.len(), 1, "{:?}", outcome.deaths);
        let death = outcome.deaths[0];
        assert_eq!(death.cause, DeathCause::Trapped);
        assert!(game.is_wolf(death.player));
        assert!(ids.contains(&death.player));
        assert_eq!(game.trap_outcome(), Some(TrapOutcome::KilledWolf));
        death.player
    }

    #[test]
    fn trap_guards_only_the_night_after_it_was_set() {
        let mut rng = rng();

        let (mut game, ids) = trap_game();
        set_trap(&mut game, &ids, PREY, &mut rng).expect("hợp lệ");
        bite(&mut game, &ids, ids[PREY], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[PREY]], "đêm đặt thì chưa canh");
        assert_eq!(game.trap_outcome(), None);

        let (mut game, ids) = trap_game();
        set_trap(&mut game, &ids, PREY, &mut rng).expect("hợp lệ");
        finish_night(&mut game, &mut rng);
        assert_eq!(game.trap_target(), Some(ids[PREY]));
        next_night(&mut game);
        set_trap(&mut game, &ids, BYSTANDER, &mut rng).expect("hợp lệ");
        let mut idle = game.clone();
        bite(&mut game, &ids, ids[PREY], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        let wolf = assert_one_wolf_trapped(&game, &ids, &outcome);
        assert_eq!(
            trap_log(&mut game),
            (Some(ids[BYSTANDER]), Some(wolf), None)
        );

        finish_night(&mut idle, &mut rng);
        next_night(&mut idle);
        bite(&mut idle, &ids, ids[PREY], &mut rng);
        let outcome = finish_night(&mut idle, &mut rng);
        assert_eq!(deaths(&outcome), [ids[PREY]], "không nổ thì tự mất");
    }

    #[test]
    fn trap_target_rules() {
        let (mut game, ids) = trap_game();
        let mut rng = rng();
        game.mark_dead(ids[BYSTANDER]);
        assert_eq!(
            set_trap(&mut game, &ids, BYSTANDER, &mut rng),
            Err(GameError::TargetNotAlive)
        );
        set_trap(&mut game, &ids, TRAPPER, &mut rng).expect("được đặt lên chính mình");
        assert_eq!(
            set_trap(&mut game, &ids, PREY, &mut rng),
            Err(GameError::AlreadySubmitted)
        );
        assert_eq!(
            game.night_prompt(ids[PREY]).map(|prompt| prompt.action),
            Some(PromptAction::Decoy)
        );
        finish_night(&mut game, &mut rng);

        next_night(&mut game);
        assert_eq!(
            set_trap(&mut game, &ids, TRAPPER, &mut rng),
            Err(GameError::TrapRepeatTarget)
        );
        set_trap(&mut game, &ids, PREY, &mut rng).expect("đổi người thì được");
        finish_night(&mut game, &mut rng);

        next_night(&mut game);
        set_trap(&mut game, &ids, TRAPPER, &mut rng).expect("cách một đêm thì được");
    }

    #[test]
    fn idle_beast_hunter_traps_a_random_player_other_than_last_night() {
        let mut trapped_self = false;
        for seed in 0..50 {
            let (mut game, ids) = trap_game();
            let mut rng = StdRng::seed_from_u64(seed);
            let mut previous = None;
            for _ in 0..4 {
                finish_night(&mut game, &mut rng);
                let (target, ..) = trap_log(&mut game);
                assert!(target.is_some_and(|id| game.is_alive(id)));
                assert_ne!(target, previous, "seed {seed}");
                assert_eq!(game.trap_target(), target);
                trapped_self |= target == Some(ids[TRAPPER]);
                previous = target;
                next_night(&mut game);
            }
        }
        assert!(trapped_self, "máy chọn được cả chính Thợ săn quái thú");
    }

    #[test]
    fn nobody_sets_a_trap_or_aims_for_the_dead_or_powerless() {
        let (mut dead, ids) = trap_game();
        dead.mark_dead(ids[TRAPPER]);
        dead.mark_dead(ids[HUNTER]);
        let (mut powerless, _) = trap_game();
        powerless.powers_lost = true;
        for mut game in [dead, powerless] {
            finish_night(&mut game, &mut rng());
            assert_eq!(trap_log(&mut game).0, None);
            assert_eq!(game.trap_target(), None);
            assert_eq!(game.hunter_target(), None);
        }
    }

    #[test]
    fn any_living_wolf_can_be_caught_including_a_turned_half_wolf() {
        let mut caught = BTreeSet::new();
        for seed in 0..60 {
            let (mut game, ids) = armed_trap_game(PREY);
            let mut rng = StdRng::seed_from_u64(seed);
            game.turn_into_wolf(ids[HALF_WOLF]);
            bite(&mut game, &ids, ids[PREY], &mut rng);
            game.submit_night_action(
                ids[HALF_WOLF],
                NightAction::WolfChoose { target: ids[PREY] },
            )
            .expect("Bán sói đã hóa chọn cùng bầy");
            let outcome = finish_night(&mut game, &mut rng);
            let wolf = assert_one_wolf_trapped(&game, &ids, &outcome);
            caught.insert(ids.iter().position(|&id| id == wolf));
        }
        assert_eq!(
            caught,
            BTreeSet::from([Some(WOLF_A), Some(WOLF_B), Some(HALF_WOLF)])
        );
    }

    #[test]
    fn trap_springs_only_when_the_tied_bite_lands_on_the_prey() {
        let mut sprung = BTreeSet::new();
        for seed in 0..60 {
            let (mut game, ids) = armed_trap_game(PREY);
            let mut rng = StdRng::seed_from_u64(seed);
            advance_to(&mut game, NightStep::Wolves, &mut rng);
            for (wolf, target) in [(WOLF_A, PREY), (WOLF_B, BYSTANDER)] {
                game.submit_night_action(
                    ids[wolf],
                    NightAction::WolfChoose {
                        target: ids[target],
                    },
                )
                .expect("hợp lệ");
            }
            let outcome = finish_night(&mut game, &mut rng);
            if deaths(&outcome) == [ids[BYSTANDER]] {
                assert_eq!(game.trap_outcome(), None);
                sprung.insert(false);
            } else {
                assert_one_wolf_trapped(&game, &ids, &outcome);
                sprung.insert(true);
            }
        }
        assert_eq!(sprung.len(), 2, "cả hai kết quả đều xảy ra");
    }

    #[test]
    fn trap_springs_even_when_the_prey_is_guarded_or_saved() {
        let (mut game, ids) = armed_trap_game(PREY);
        let mut rng = rng();
        game.submit_night_action(
            ids[TRAP_GUARD],
            NightAction::GuardProtect { target: ids[PREY] },
        )
        .expect("hợp lệ");
        bite(&mut game, &ids, ids[PREY], &mut rng);
        advance_to(&mut game, NightStep::Witch, &mut rng);
        assert_eq!(
            game.night_prompt(ids[TRAP_WITCH])
                .and_then(|prompt| prompt.bitten),
            Some(ids[PREY]),
            "Phù thủy vẫn thấy ai bị cắn"
        );
        witch_acts(&mut game, &ids, true, None, &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_one_wolf_trapped(&game, &ids, &outcome);
    }

    #[test]
    fn trapped_half_wolf_does_not_turn_and_trapped_elder_keeps_the_spare_life() {
        for target in [HALF_WOLF, TRAP_ELDER] {
            let (mut game, ids) = armed_trap_game(target);
            let mut rng = rng();
            bite(&mut game, &ids, ids[target], &mut rng);
            let outcome = finish_night(&mut game, &mut rng);
            assert_one_wolf_trapped(&game, &ids, &outcome);
            assert_eq!(outcome.turned, None);
            assert!(!game.is_wolf(ids[target]));
            assert!(!game.elder_bitten());
        }
    }

    #[test]
    fn trap_blocks_poison_and_the_potion_is_still_spent() {
        let (mut game, ids) = armed_trap_game(PREY);
        let mut rng = rng();
        witch_acts(&mut game, &ids, false, Some(PREY), &mut rng);
        assert!(finish_night(&mut game, &mut rng).deaths.is_empty());
        assert!(game.witch_potions().poison_used);
        assert_eq!(game.trap_outcome(), Some(TrapOutcome::BlockedKill));
        let (_, wolf, saved) = trap_log(&mut game);
        assert_eq!((wolf, saved), (None, Some(ids[PREY])));

        next_night(&mut game);
        assert_eq!(game.trap_outcome(), None, "đêm mới thì tắt");
    }

    #[test]
    fn trap_blocks_a_bite_and_poison_on_the_same_night() {
        let (mut game, ids) = armed_trap_game(PREY);
        let mut rng = rng();
        bite(&mut game, &ids, ids[PREY], &mut rng);
        witch_acts(&mut game, &ids, false, Some(PREY), &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        let caught = assert_one_wolf_trapped(&game, &ids, &outcome);
        let (_, wolf, saved) = trap_log(&mut game);
        assert_eq!((wolf, saved), (Some(caught), Some(ids[PREY])));
    }

    #[test]
    fn trap_set_tonight_does_not_block_poison_tonight() {
        let (mut game, ids) = trap_game();
        let mut rng = rng();
        set_trap(&mut game, &ids, PREY, &mut rng).expect("hợp lệ");
        witch_acts(&mut game, &ids, false, Some(PREY), &mut rng);
        assert_eq!(deaths(&finish_night(&mut game, &mut rng)), [ids[PREY]]);
    }

    #[test]
    fn trap_blocks_the_hunter_dragging_someone_at_night() {
        let (mut game, ids) = armed_trap_game(PREY);
        let mut rng = rng();
        aim(&mut game, &ids, PREY, &mut rng).expect("hợp lệ");
        bite(&mut game, &ids, ids[HUNTER], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[HUNTER]]);
        assert_eq!(game.trap_outcome(), Some(TrapOutcome::BlockedKill));
        assert_eq!(trap_log(&mut game).2, Some(ids[PREY]));
    }

    #[test]
    fn trap_does_not_stop_a_lover_from_dying_of_heartbreak() {
        let (mut game, ids) = armed_trap_game(PREY);
        let mut rng = rng();
        game.lovers = Some([ids[PREY], ids[BYSTANDER]]);
        bite(&mut game, &ids, ids[BYSTANDER], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[PREY], ids[BYSTANDER]]);
        assert_eq!(game.trap_outcome(), None);
    }

    #[test]
    fn trap_outlives_its_owner_but_not_the_village_powers() {
        let mut rng = rng();
        let (mut game, ids) = armed_trap_game(PREY);
        game.mark_dead(ids[TRAPPER]);
        bite(&mut game, &ids, ids[PREY], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_one_wolf_trapped(&game, &ids, &outcome);

        let (mut game, ids) = armed_trap_game(PREY);
        game.powers_lost = true;
        assert_eq!(game.trap_target(), None);
        bite(&mut game, &ids, ids[PREY], &mut rng);
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(deaths(&outcome), [ids[PREY]]);
        assert_eq!(game.trap_outcome(), None);
    }

    #[test]
    fn trapped_wolf_dies_once_whatever_else_hits_the_pack() {
        for seed in 0..20 {
            let mut rng = StdRng::seed_from_u64(seed);
            let (mut game, ids) = armed_trap_game(WOLF_A);
            bite(&mut game, &ids, ids[WOLF_A], &mut rng);
            let outcome = finish_night(&mut game, &mut rng);
            assert_one_wolf_trapped(&game, &ids, &outcome);

            let (mut game, ids) = armed_trap_game(PREY);
            bite(&mut game, &ids, ids[PREY], &mut rng);
            witch_acts(&mut game, &ids, false, Some(WOLF_B), &mut rng);
            let outcome = finish_night(&mut game, &mut rng);
            let dead = deaths(&outcome);
            assert!(dead == [ids[WOLF_B]] || dead == [ids[WOLF_A], ids[WOLF_B]]);
            assert_eq!(game.trap_outcome(), Some(TrapOutcome::KilledWolf));
        }
    }

    #[test]
    fn trapped_wolf_takes_the_hunter_lover_and_the_hunter_target() {
        let (mut game, ids) = armed_trap_game(PREY);
        let mut rng = rng();
        game.mark_dead(ids[WOLF_B]);
        game.lovers = Some([ids[WOLF_A], ids[HUNTER]]);
        aim(&mut game, &ids, BYSTANDER, &mut rng).expect("hợp lệ");
        advance_to(&mut game, NightStep::Wolves, &mut rng);
        game.submit_night_action(ids[WOLF_A], NightAction::WolfChoose { target: ids[PREY] })
            .expect("hợp lệ");
        let outcome = finish_night(&mut game, &mut rng);
        assert_eq!(
            outcome.deaths,
            [
                (WOLF_A, DeathCause::Trapped),
                (HUNTER, DeathCause::Heartbreak),
                (BYSTANDER, DeathCause::Shot),
            ]
            .map(|(index, cause)| Death {
                player: ids[index],
                cause
            })
        );
        let result = game.check_win().expect("hết Sói");
        assert_eq!(result.winner, Some(Winner::Village));
        assert!(result.winners.contains(&ids[TRAPPER]));
    }

    #[test]
    fn hunter_aim_rules() {
        let (mut game, ids) = trap_game();
        let mut rng = rng();
        game.mark_dead(ids[BYSTANDER]);
        assert_eq!(
            aim(&mut game, &ids, HUNTER, &mut rng),
            Err(GameError::TargetIsSelf)
        );
        assert_eq!(
            aim(&mut game, &ids, BYSTANDER, &mut rng),
            Err(GameError::TargetNotAlive)
        );
        assert_eq!(
            game.submit_night_action(ids[PREY], NightAction::HunterAim { target: ids[0] }),
            Err(GameError::NotYourTurn)
        );
        aim(&mut game, &ids, PREY, &mut rng).expect("lệnh sai không làm mất lượt");
        assert_eq!(
            aim(&mut game, &ids, WOLF_A, &mut rng),
            Err(GameError::AlreadySubmitted)
        );
        finish_night(&mut game, &mut rng);
        next_night(&mut game);
        aim(&mut game, &ids, PREY, &mut rng).expect("được chọn lại người cũ");
    }

    #[test]
    fn hunter_dying_tonight_drags_the_target_chosen_tonight() {
        for poisoned in [false, true] {
            let (mut game, ids) = trap_game();
            let mut rng = rng();
            game.hunter_target = Some(ids[PREY]);
            aim(&mut game, &ids, BYSTANDER, &mut rng).expect("đổi mục tiêu");
            let cause = if poisoned {
                witch_acts(&mut game, &ids, false, Some(HUNTER), &mut rng);
                DeathCause::Poisoned
            } else {
                bite(&mut game, &ids, ids[HUNTER], &mut rng);
                DeathCause::Bitten
            };
            let outcome = finish_night(&mut game, &mut rng);
            assert_eq!(
                outcome.deaths,
                [(HUNTER, cause), (BYSTANDER, DeathCause::Shot)].map(|(index, cause)| Death {
                    player: ids[index],
                    cause
                })
            );
            assert!(matches!(
                game.take_log().last(),
                Some(LogEntry::NightResolved { hunter_target, .. })
                    if *hunter_target == Some(ids[BYSTANDER])
            ));
        }
    }

    #[test]
    fn idle_hunter_keeps_a_living_target_and_gets_a_random_one_otherwise() {
        for seed in 0..50 {
            let (mut game, ids) = trap_game();
            let mut rng = StdRng::seed_from_u64(seed);
            finish_night(&mut game, &mut rng);
            let first = game.hunter_target().expect("máy chọn thay ở đêm 1");
            assert_ne!(first, ids[HUNTER]);

            next_night(&mut game);
            finish_night(&mut game, &mut rng);
            assert_eq!(game.hunter_target(), Some(first), "giữ mục tiêu cũ");

            game.mark_dead(first);
            assert_eq!(game.hunter_target(), None);
            next_night(&mut game);
            finish_night(&mut game, &mut rng);
            let replaced = game.hunter_target().expect("máy chọn người mới");
            assert_ne!(replaced, first);
            assert_ne!(replaced, ids[HUNTER]);
        }
    }

    const DETECTIVE_GAME: [Role; 11] = [
        Role::Werewolf,
        Role::HalfWolf,
        Role::Traitor,
        Role::Detective,
        Role::Villager,
        Role::Fool,
        Role::Piper,
        Role::Headhunter,
        Role::Seer,
        Role::Elder,
        Role::Villager,
    ];
    const D_WOLF: usize = 0;
    const D_HALF: usize = 1;
    const D_TRAITOR: usize = 2;
    const DETECTIVE: usize = 3;
    const D_VILLAGER: usize = 4;
    const D_FOOL: usize = 5;
    const D_PIPER: usize = 6;
    const D_HEADHUNTER: usize = 7;
    const D_SEER: usize = 8;
    const D_ELDER: usize = 9;

    fn detective_game() -> (Game, Vec<PlayerId>) {
        Game::for_test(&DETECTIVE_GAME, RoomSettings::default())
    }

    fn same_side(game: &mut Game, ids: &[PlayerId], first: usize, second: usize) -> bool {
        game.learn_sides([ids[first], ids[second]])
            .expect("cả hai có trong ván")
            .same_side
    }

    #[test]
    fn detective_compares_winning_sides() {
        let (mut game, ids) = detective_game();
        let cases = [
            (D_VILLAGER, D_SEER, true),
            (D_ELDER, D_HALF, true),
            (D_WOLF, D_TRAITOR, true),
            (D_WOLF, D_VILLAGER, false),
            (D_TRAITOR, D_VILLAGER, false),
            (D_HALF, D_WOLF, false),
            (D_FOOL, D_VILLAGER, false),
            (D_FOOL, D_WOLF, false),
            (D_FOOL, D_PIPER, false),
            (D_PIPER, D_VILLAGER, false),
            (D_HEADHUNTER, D_VILLAGER, false),
            (D_HEADHUNTER, D_PIPER, false),
        ];
        for (first, second, expected) in cases {
            assert_eq!(
                same_side(&mut game, &ids, first, second),
                expected,
                "{:?} và {:?}",
                DETECTIVE_GAME[first],
                DETECTIVE_GAME[second]
            );
        }
    }

    #[test]
    fn detective_sees_turned_half_wolf_and_headhunter_who_joined_the_village() {
        let (mut game, ids) = detective_game();
        game.turn_into_wolf(ids[D_HALF]);
        assert!(same_side(&mut game, &ids, D_HALF, D_WOLF));
        assert!(same_side(&mut game, &ids, D_HALF, D_TRAITOR));
        assert!(!same_side(&mut game, &ids, D_HALF, D_VILLAGER));

        game.headhunter = Some(HeadhunterContract {
            target: ids[D_VILLAGER],
            joined_village: true,
        });
        assert!(same_side(&mut game, &ids, D_HEADHUNTER, D_SEER));
        assert!(!same_side(&mut game, &ids, D_HEADHUNTER, D_WOLF));
    }

    #[test]
    fn detective_ignores_lovers_when_comparing_sides() {
        let (mut game, ids) = detective_game();
        game.lovers = Some([ids[D_WOLF], ids[D_VILLAGER]]);
        assert!(!same_side(&mut game, &ids, D_WOLF, D_VILLAGER));
        assert!(same_side(&mut game, &ids, D_VILLAGER, D_SEER));
    }

    #[test]
    fn detective_step_runs_after_the_seer_and_learns_right_away() {
        let (mut game, ids) = detective_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Seer, &mut rng);
        pass_step_unguarded(&mut game, &mut rng);
        assert_eq!(step(&game), NightStep::Detective);
        for (index, &id) in ids.iter().enumerate() {
            let expected = if index == DETECTIVE {
                PromptAction::DetectiveCheck
            } else {
                PromptAction::Decoy
            };
            assert_eq!(
                game.night_prompt(id).map(|prompt| prompt.action),
                Some(expected)
            );
        }

        game.submit_night_action(
            ids[DETECTIVE],
            NightAction::DetectiveCheck {
                first: ids[D_WOLF],
                second: ids[D_TRAITOR],
            },
        )
        .expect("hợp lệ");
        let learned = DetectiveResult {
            targets: [ids[D_WOLF], ids[D_TRAITOR]],
            same_side: true,
        };
        assert_eq!(game.detective_results(), [learned]);
        assert_eq!(
            game.submit_night_action(
                ids[DETECTIVE],
                NightAction::DetectiveCheck {
                    first: ids[D_WOLF],
                    second: ids[D_SEER],
                },
            ),
            Err(GameError::AlreadySubmitted)
        );

        pass_step_unguarded(&mut game, &mut rng);
        assert_eq!(step(&game), NightStep::Piper);
        finish_night(&mut game, &mut rng);
        assert!(matches!(
            game.take_log().last(),
            Some(LogEntry::NightResolved { detective_check, .. })
                if *detective_check == Some(learned)
        ));
    }

    #[test]
    fn detective_must_pick_two_different_living_players_other_than_self() {
        let (mut game, ids) = detective_game();
        let mut rng = rng();
        game.mark_dead(ids[D_ELDER]);
        advance_to(&mut game, NightStep::Detective, &mut rng);
        let check = |first: usize, second: usize| NightAction::DetectiveCheck {
            first: ids[first],
            second: ids[second],
        };
        for (action, error) in [
            (check(DETECTIVE, D_WOLF), GameError::TargetIsSelf),
            (check(D_WOLF, DETECTIVE), GameError::TargetIsSelf),
            (check(D_WOLF, D_WOLF), GameError::DetectiveTargetsMustDiffer),
            (check(D_WOLF, D_ELDER), GameError::TargetNotAlive),
        ] {
            assert_eq!(game.submit_night_action(ids[DETECTIVE], action), Err(error));
        }
        assert!(game.detective_results().is_empty());
        assert_eq!(
            game.submit_night_action(ids[D_VILLAGER], check(D_WOLF, D_SEER)),
            Err(GameError::NotYourTurn)
        );
    }

    #[test]
    fn idle_detective_gets_two_random_living_players_other_than_self() {
        let mut picked = BTreeSet::new();
        for seed in 0..100 {
            let (mut game, ids) = detective_game();
            game.mark_dead(ids[D_ELDER]);
            let mut rng = StdRng::seed_from_u64(seed);
            finish_night(&mut game, &mut rng);
            let [result] = game.detective_results() else {
                panic!("máy phải điều tra thay đúng một lần");
            };
            let [first, second] = result.targets;
            assert_ne!(first, second);
            for target in result.targets {
                assert_ne!(target, ids[DETECTIVE]);
                assert_ne!(target, ids[D_ELDER]);
                picked.insert(ids.iter().position(|&id| id == target));
            }
            assert_eq!(
                result.same_side,
                game.side_of(first) == game.side_of(second)
            );
        }
        assert_eq!(
            picked.len(),
            DETECTIVE_GAME.len() - 2,
            "ai còn sống cũng có thể bị chọn"
        );
    }

    #[test]
    fn dead_or_powerless_detective_gets_no_automatic_check() {
        let (mut dead, ids) = detective_game();
        dead.mark_dead(ids[DETECTIVE]);
        finish_night(&mut dead, &mut rng());
        assert!(dead.detective_results().is_empty());

        let (mut powerless, ids) = detective_game();
        powerless.powers_lost = true;
        let mut rng = rng();
        advance_to(&mut powerless, NightStep::Detective, &mut rng);
        assert_eq!(
            powerless
                .night_prompt(ids[DETECTIVE])
                .map(|prompt| prompt.action),
            Some(PromptAction::Decoy)
        );
        finish_night(&mut powerless, &mut rng);
        assert!(powerless.detective_results().is_empty());
    }

    #[test]
    fn detective_looks_good_to_the_seer() {
        let (mut game, ids) = detective_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Seer, &mut rng);
        game.submit_night_action(
            ids[D_SEER],
            NightAction::SeerCheck {
                target: ids[DETECTIVE],
            },
        )
        .expect("soi hợp lệ");
        assert_eq!(
            game.seer_results().last().map(|result| result.alignment),
            Some(Alignment::Good)
        );
    }

    fn spinning_game() -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = unpaired_game();
        game.enable_spin_mode();
        (game, ids)
    }

    #[test]
    fn spin_needs_spin_mode_and_spin_mode_refuses_manual_choices() {
        let (mut game, ids) = unpaired_game();
        let mut rng = rng();
        assert_eq!(
            game.spin_night_action(ids[CUPID], &mut rng),
            Err(GameError::InvalidPhase)
        );
        game.enable_spin_mode();
        assert_eq!(
            game.submit_night_action(
                ids[CUPID],
                NightAction::CupidPair {
                    a: ids[CUPID],
                    b: ids[VILLAGER]
                }
            ),
            Err(GameError::InvalidPhase)
        );
        assert_eq!(
            game.submit_night_action(ids[VILLAGER], NightAction::Decoy { target: ids[SEER] }),
            Err(GameError::InvalidPhase)
        );
        game.spin_night_action(ids[VILLAGER], &mut rng)
            .expect("quay được");
        assert_eq!(
            game.spin_night_action(ids[VILLAGER], &mut rng),
            Err(GameError::AlreadySubmitted),
            "chỉ quay một lần"
        );
    }

    #[test]
    fn every_spin_lands_on_a_legal_target_of_that_role() {
        for seed in 0..40 {
            let (mut game, ids) = spinning_game();
            game.guard_last_target = Some(ids[VILLAGER]);
            let mut rng = StdRng::seed_from_u64(seed);
            while let Some(night) = game.night() {
                let current = night.step();
                let pending: Vec<PlayerId> = game
                    .alive_ids()
                    .filter(|&id| {
                        game.night_prompt(id)
                            .is_some_and(|prompt| !prompt.submitted)
                    })
                    .collect();
                for player in pending {
                    let Some(prompt) = game.night_prompt(player) else {
                        continue;
                    };
                    if prompt.submitted {
                        continue;
                    }
                    let picked = game.spin_night_action(player, &mut rng).expect("quay được");
                    assert!(picked.iter().all(|target| prompt.targets.contains(target)));
                    let after = game.night_prompt(player).expect("vẫn trong đêm");
                    assert_eq!(after.spin_result.as_deref(), Some(picked.as_slice()));
                    match prompt.action {
                        PromptAction::CupidPair | PromptAction::DetectiveCheck => {
                            assert_eq!(picked.len(), 2);
                            assert_ne!(picked[0], picked[1]);
                        }
                        PromptAction::GuardProtect => {
                            assert_ne!(picked, [ids[VILLAGER]], "không bảo vệ lại người cũ");
                        }
                        PromptAction::SeerCheck
                        | PromptAction::HunterAim
                        | PromptAction::WitchAct => assert!(!picked.contains(&player)),
                        _ => assert_eq!(picked.len(), 1),
                    }
                    if prompt.action == PromptAction::WitchAct {
                        game.submit_night_action(
                            player,
                            NightAction::WitchAct {
                                save: false,
                                poison: None,
                            },
                        )
                        .expect("Phù thủy chốt bước");
                        assert_eq!(
                            game.night().and_then(Night::witch_poison),
                            picked.first().copied(),
                            "witch_act không xóa độc đã quay"
                        );
                    }
                }
                assert!(game.night_step_complete(), "{current:?}");
                game.advance_night(&mut rng).expect("đang là đêm");
            }
            assert!(game.seer_results().len() == 1);
        }
    }

    #[test]
    fn one_wolf_spin_picks_the_prey_for_the_whole_pack() {
        let (mut game, ids) = spinning_game();
        let mut rng = rng();
        advance_to(&mut game, NightStep::Wolves, &mut rng);
        let picked = game
            .spin_night_action(ids[WOLF_A], &mut rng)
            .expect("Sói quay được");
        assert_eq!(
            game.spin_night_action(ids[WOLF_B], &mut rng),
            Err(GameError::AlreadySubmitted)
        );
        let partner = game.night_prompt(ids[WOLF_B]).expect("Sói còn sống");
        assert!(partner.submitted);
        assert_eq!(partner.spin_result, Some(picked.clone()));
        assert_eq!(game.agreed_wolf_target(), picked.first().copied());
    }

    #[test]
    fn timeout_spins_for_everyone_except_the_poison() {
        let (mut game, ids) = spinning_game();
        let mut rng = rng();
        while step(&game) != NightStep::Witch {
            game.advance_night(&mut rng).expect("đang là đêm");
        }
        let night = game.night().expect("đang là đêm");
        assert!(night.bitten().is_some(), "máy quay thay bầy Sói");
        assert!(game.lovers().is_some(), "máy quay thay Cupid");
        assert!(game.hunter_target().is_some());
        game.advance_night(&mut rng).expect("đang là đêm");
        assert_eq!(game.night().and_then(Night::witch_poison), None);
        assert!(!game.witch_potions().poison_used);
        assert_eq!(
            game.night()
                .and_then(|night| night.spin_result(ids[VILLAGER])),
            None,
            "bước mới chưa ai quay"
        );
    }

    #[test]
    fn witch_cannot_spin_poison_twice_or_after_using_it() {
        let (mut game, ids) = spinning_game();
        let mut rng = rng();
        while step(&game) != NightStep::Witch {
            game.advance_night(&mut rng).expect("đang là đêm");
        }
        game.spin_night_action(ids[WITCH], &mut rng)
            .expect("quay độc được");
        assert_eq!(
            game.spin_night_action(ids[WITCH], &mut rng),
            Err(GameError::AlreadySubmitted)
        );
        assert!(game.witch_potions().poison_used);
        assert_eq!(
            game.submit_night_action(
                ids[WITCH],
                NightAction::WitchAct {
                    save: false,
                    poison: Some(ids[SEER])
                }
            ),
            Err(GameError::InvalidPhase)
        );
    }
}

#[cfg(test)]
mod lone_alpha_tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::domain::game::{settings::RoomSettings, state::LONE_ALPHA_BITES};

    const LONE: [Role; 5] = [
        Role::AlphaWolf,
        Role::Priest,
        Role::Villager,
        Role::Villager,
        Role::Villager,
    ];
    const ALPHA: usize = 0;
    const PRIEST: usize = 1;

    fn lone_alpha_night() -> (Game, Vec<PlayerId>) {
        let (mut game, ids) = Game::for_test(&LONE, RoomSettings::default());
        game.bites_per_night = LONE_ALPHA_BITES;
        (game, ids)
    }

    fn dawn(game: &mut Game, rng: &mut StdRng) -> NightOutcome {
        loop {
            if let NightProgress::Dawn(outcome) = game.advance_night(rng).expect("đang là đêm")
            {
                return outcome;
            }
        }
    }

    fn pair(first: PlayerId, second: PlayerId) -> NightAction {
        NightAction::WolfChoosePair { first, second }
    }

    #[test]
    fn lone_alpha_must_bite_two_other_living_players() {
        let (mut game, ids) = lone_alpha_night();
        let bite_count = |game: &Game, player| {
            game.night_prompt(player)
                .and_then(|prompt| prompt.bite_count)
        };
        assert_eq!(bite_count(&game, ids[ALPHA]), Some(2));
        assert_eq!(bite_count(&game, ids[PRIEST]), None);
        assert_eq!(
            game.submit_night_action(ids[ALPHA], NightAction::WolfChoose { target: ids[2] }),
            Err(GameError::BiteCount { needed: 2 })
        );
        assert_eq!(
            game.submit_night_action(ids[ALPHA], pair(ids[ALPHA], ids[2])),
            Err(GameError::TargetIsSelf)
        );
        assert_eq!(
            game.submit_night_action(ids[ALPHA], pair(ids[2], ids[2])),
            Err(GameError::BiteTargetsMustDiffer)
        );
        game.submit_night_action(ids[ALPHA], pair(ids[3], ids[2]))
            .expect("cắn 2 người hợp lệ");
        assert!(
            game.night_prompt(ids[ALPHA])
                .is_some_and(|prompt| prompt.submitted),
            "Sói đã chọn đủ"
        );
        let choices = game
            .night_prompt(ids[ALPHA])
            .map(|prompt| (prompt.wolf_choices, prompt.wolf_second_choices))
            .unwrap_or_default();
        assert_eq!(
            choices,
            (vec![(ids[ALPHA], ids[3])], vec![(ids[ALPHA], ids[2])])
        );
        let night = game.night().expect("đang là đêm");
        assert_eq!(night.wolf_choices().get(&ids[ALPHA]), Some(&ids[3]));
        assert_eq!(night.wolf_second_choices().get(&ids[ALPHA]), Some(&ids[2]));

        let outcome = dawn(&mut game, &mut StdRng::seed_from_u64(1));
        assert_eq!(
            outcome.deaths,
            [ids[2], ids[3]].map(|player| Death {
                player,
                cause: DeathCause::Bitten,
            })
        );
        assert_eq!(game.last_deaths(), [ids[2], ids[3]]);
        let logged = game.take_log().into_iter().find_map(|entry| match entry {
            LogEntry::NightResolved {
                bitten,
                second_bitten,
                ..
            } => Some((bitten, second_bitten)),
            _ => None,
        });
        assert_eq!(logged, Some((Some(ids[3]), Some(ids[2]))));
    }

    #[test]
    fn lone_alpha_timeout_bites_two_random_non_wolves() {
        for seed in 0..30 {
            let (mut game, ids) = lone_alpha_night();
            let outcome = dawn(&mut game, &mut StdRng::seed_from_u64(seed));
            let dead: Vec<PlayerId> = outcome.deaths.iter().map(|death| death.player).collect();
            assert_eq!(dead.len(), 2, "seed {seed}");
            assert!(!dead.contains(&ids[ALPHA]));
            assert_ne!(dead[0], dead[1]);
        }
    }

    #[test]
    fn normal_wolves_cannot_bite_two() {
        let roles = [
            Role::Werewolf,
            Role::Seer,
            Role::Villager,
            Role::Villager,
            Role::Villager,
        ];
        let (mut game, ids) = Game::for_test(&roles, RoomSettings::default());
        assert_eq!(game.night_prompt(ids[0]).and_then(|p| p.bite_count), None);
        while game.night().map(Night::step) != Some(NightStep::Wolves) {
            game.advance_night(&mut StdRng::seed_from_u64(1))
                .expect("đang là đêm");
        }
        assert_eq!(
            game.submit_night_action(ids[0], pair(ids[1], ids[2])),
            Err(GameError::BiteCount { needed: 1 })
        );
    }
}
