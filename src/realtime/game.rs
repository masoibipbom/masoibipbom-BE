use std::time::Duration;

use chrono::{DateTime, Utc};
use rand::Rng;
use tokio::time::Instant;

use crate::domain::game::{
    flow::{GameEvent, HUNTER_SHOT_SECS, ROLE_REVEAL_SECS},
    state::{Game, Phase, PhaseKind, Winner},
};

pub const CUTSCENE_SECS: u32 = 10;
pub const DAWN_HOLD_SECS: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cutscene {
    NightFalls,
    DawnNoDeath,
    DawnDeaths,
    Lynch,
    NoLynch,
    HunterShot,
    CupidPair,
    LoverDied,
    WinWerewolves,
    WinVillage,
    WinLovers,
    NoWinner,
}

impl Cutscene {
    pub fn id(self) -> &'static str {
        match self {
            Self::NightFalls => "night_falls",
            Self::DawnNoDeath => "dawn_no_death",
            Self::DawnDeaths => "dawn_deaths",
            Self::Lynch => "lynch",
            Self::NoLynch => "no_lynch",
            Self::HunterShot => "hunter_shot",
            Self::CupidPair => "cupid_pair",
            Self::LoverDied => "lover_died",
            Self::WinWerewolves => "win_werewolves",
            Self::WinVillage => "win_village",
            Self::WinLovers => "win_lovers",
            Self::NoWinner => "no_winner",
        }
    }

    pub fn secs(self) -> u32 {
        CUTSCENE_SECS
    }
}

pub fn cutscenes_for(events: &[GameEvent]) -> Vec<Cutscene> {
    let mut cutscenes = Vec::new();
    for event in events {
        match event {
            GameEvent::NightFell { .. } => cutscenes.push(Cutscene::NightFalls),
            GameEvent::LoversPaired => cutscenes.push(Cutscene::CupidPair),
            GameEvent::Dawn { deaths } => cutscenes.push(if deaths.is_empty() {
                Cutscene::DawnNoDeath
            } else {
                Cutscene::DawnDeaths
            }),
            GameEvent::Lynched { player, deaths } => {
                cutscenes.push(Cutscene::Lynch);
                if deaths.iter().any(|death| death != player) {
                    cutscenes.push(Cutscene::LoverDied);
                }
            }
            GameEvent::NoLynch => cutscenes.push(Cutscene::NoLynch),
            GameEvent::HunterShot { target, deaths, .. } => {
                cutscenes.push(Cutscene::HunterShot);
                if deaths.iter().any(|death| Some(*death) != *target) {
                    cutscenes.push(Cutscene::LoverDied);
                }
            }
            GameEvent::GameOver(result) => cutscenes.push(match result.winner {
                Some(Winner::Werewolves) => Cutscene::WinWerewolves,
                Some(Winner::Village) => Cutscene::WinVillage,
                Some(Winner::Lovers) => Cutscene::WinLovers,
                None => Cutscene::NoWinner,
            }),
            GameEvent::NightStep(_)
            | GameEvent::HunterMustShoot { .. }
            | GameEvent::DiscussionStarted
            | GameEvent::VoteStarted => {}
        }
    }
    cutscenes
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Moment {
    instant: Instant,
    utc: DateTime<Utc>,
}

impl Moment {
    fn now() -> Self {
        Self {
            instant: Instant::now(),
            utc: Utc::now(),
        }
    }

    fn after(self, duration: Duration) -> Self {
        Self {
            instant: self.instant + duration,
            utc: self.utc + duration,
        }
    }
}

pub struct GameSession {
    game: Game,
    second: Duration,
    cutscene_until: Option<Moment>,
    deadline: Option<Moment>,
}

impl GameSession {
    pub fn start(game: Game, second: Duration) -> Self {
        let mut session = Self {
            game,
            second,
            cutscene_until: None,
            deadline: None,
        };
        session.schedule(0);
        session
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn game_mut(&mut self) -> &mut Game {
        &mut self.game
    }

    pub fn is_over(&self) -> bool {
        self.game.phase().kind() == PhaseKind::GameOver
    }

    pub fn cutscene_until(&self) -> Option<DateTime<Utc>> {
        self.cutscene_until.map(|moment| moment.utc)
    }

    pub fn deadline(&self) -> Option<DateTime<Utc>> {
        self.deadline.map(|moment| moment.utc)
    }

    pub fn next_wake(&self) -> Option<Instant> {
        self.cutscene_until
            .or(self.deadline)
            .map(|moment| moment.instant)
    }

    pub fn on_timer<R>(&mut self, now: Instant, rng: &mut R) -> Vec<Cutscene>
    where
        R: Rng + ?Sized,
    {
        if let Some(until) = self.cutscene_until {
            if until.instant > now {
                return Vec::new();
            }
            self.cutscene_until = None;
        }
        let expired = self
            .deadline
            .is_some_and(|deadline| deadline.instant <= now);
        if expired || self.game.phase_complete() {
            self.advance(rng)
        } else {
            Vec::new()
        }
    }

    pub fn after_command<R>(&mut self, rng: &mut R) -> Vec<Cutscene>
    where
        R: Rng + ?Sized,
    {
        if self.cutscene_until.is_none() && self.game.phase_complete() {
            self.advance(rng)
        } else {
            Vec::new()
        }
    }

    pub fn apply_events(&mut self, events: &[GameEvent]) -> Vec<Cutscene> {
        let cutscenes = cutscenes_for(events);
        self.schedule(cutscenes.iter().map(|cutscene| cutscene.secs()).sum());
        cutscenes
    }

    fn advance<R>(&mut self, rng: &mut R) -> Vec<Cutscene>
    where
        R: Rng + ?Sized,
    {
        match self.game.advance(rng) {
            Ok(events) => self.apply_events(&events),
            Err(error) => {
                tracing::error!(%error, "không chuyển được pha của ván");
                self.deadline = None;
                Vec::new()
            }
        }
    }

    fn schedule(&mut self, cutscene_secs: u32) {
        let start = Moment::now().after(self.second * cutscene_secs);
        self.cutscene_until = (cutscene_secs > 0).then_some(start);
        self.deadline = phase_secs(&self.game).map(|secs| start.after(self.second * secs));
    }
}

fn phase_secs(game: &Game) -> Option<u32> {
    let settings = game.settings();
    match game.phase() {
        Phase::RoleReveal { .. } => Some(ROLE_REVEAL_SECS.into()),
        Phase::Night(_) => Some(settings.night_step_secs().into()),
        Phase::Dawn { .. } => Some(DAWN_HOLD_SECS),
        Phase::HunterShot { .. } => Some(HUNTER_SHOT_SECS.into()),
        Phase::Discussion => Some(settings.discussion_secs().into()),
        Phase::Vote { .. } => Some(settings.vote_secs().into()),
        Phase::GameOver(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::game::{night::NightStep, player::PlayerId, state::GameResult};

    #[test]
    fn maps_events_to_cutscenes_in_order() {
        let (a, b) = (PlayerId::generate(), PlayerId::generate());
        let events = [
            GameEvent::Lynched {
                player: a,
                deaths: vec![a, b],
            },
            GameEvent::NightFell {
                night: 2,
                step: NightStep::Wolves,
            },
        ];
        assert_eq!(
            cutscenes_for(&events),
            [Cutscene::Lynch, Cutscene::LoverDied, Cutscene::NightFalls]
        );
    }

    #[test]
    fn dawn_never_plays_lover_died() {
        let (a, b) = (PlayerId::generate(), PlayerId::generate());
        assert_eq!(
            cutscenes_for(&[GameEvent::Dawn { deaths: vec![a, b] }]),
            [Cutscene::DawnDeaths]
        );
        assert_eq!(
            cutscenes_for(&[GameEvent::Dawn { deaths: Vec::new() }]),
            [Cutscene::DawnNoDeath]
        );
    }

    #[test]
    fn hunter_shot_plays_lover_died_only_for_chain_deaths() {
        let (hunter, a, b) = (
            PlayerId::generate(),
            PlayerId::generate(),
            PlayerId::generate(),
        );
        assert_eq!(
            cutscenes_for(&[GameEvent::HunterShot {
                hunter,
                target: Some(a),
                deaths: vec![a],
            }]),
            [Cutscene::HunterShot]
        );
        assert_eq!(
            cutscenes_for(&[GameEvent::HunterShot {
                hunter,
                target: Some(a),
                deaths: vec![a, b],
            }]),
            [Cutscene::HunterShot, Cutscene::LoverDied]
        );
    }

    #[test]
    fn game_over_picks_winner_cutscene() {
        let cases = [
            (Some(Winner::Werewolves), Cutscene::WinWerewolves),
            (Some(Winner::Village), Cutscene::WinVillage),
            (Some(Winner::Lovers), Cutscene::WinLovers),
            (None, Cutscene::NoWinner),
        ];
        for (winner, expected) in cases {
            let event = GameEvent::GameOver(GameResult {
                winner,
                winners: Vec::new(),
            });
            assert_eq!(cutscenes_for(&[event]), [expected]);
        }
    }
}
