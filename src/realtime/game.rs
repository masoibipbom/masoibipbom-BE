use std::{
    collections::{BTreeSet, VecDeque},
    time::Duration,
};

use chrono::{DateTime, Utc};
use rand::Rng;
use serde::Serialize;
use tokio::time::Instant;

use super::{
    chat::ChatPhrase,
    film::{FilmChat, FilmPlayer, FilmView, MAX_FILM_CHATS},
};
use crate::domain::{
    game::{
        GameError,
        flow::{GameEvent, ROLE_REVEAL_SECS},
        player::PlayerId,
        state::{Death, DeathCause, Game, Phase, PhaseKind, Winner},
    },
    history::{EndReason, GameId, GameRecord, GameTimeline, LoggedEntry},
    lobby::{Nickname, RoomCode},
    secret::SecretRun,
};

pub const DAWN_HOLD_SECS: u32 = 5;
const HOLY_WATER_SECS: u32 = 11;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Cutscene {
    NightFalls,
    DawnNoDeath,
    DawnDeaths,
    Lynch,
    NoLynch,
    HunterShot,
    CupidPair,
    LoverDied,
    HolyWater,
    WinWerewolves,
    WinVillage,
    WinLovers,
    WinFool,
    WinPiper,
    WinHeadhunter,
    NoWinner,
}

impl Cutscene {
    pub fn secs(self) -> u32 {
        match self {
            Cutscene::NightFalls => 11,
            Cutscene::DawnNoDeath => 11,
            Cutscene::DawnDeaths => 11,
            Cutscene::Lynch => 13,
            Cutscene::NoLynch => 13,
            Cutscene::HunterShot => 13,
            Cutscene::CupidPair => 16,
            Cutscene::LoverDied => 9,
            Cutscene::HolyWater => HOLY_WATER_SECS,
            Cutscene::WinWerewolves => 11,
            Cutscene::WinVillage => 9,
            Cutscene::WinLovers => 9,
            Cutscene::WinFool => 12,
            Cutscene::WinPiper => 11,
            Cutscene::WinHeadhunter => 11,
            Cutscene::NoWinner => 7,
        }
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
            GameEvent::Lynched { deaths, .. } => {
                cutscenes.push(Cutscene::Lynch);
                cutscenes.extend(chained_by_day(deaths));
            }
            GameEvent::HolyWater { deaths } => {
                cutscenes.push(Cutscene::HolyWater);
                cutscenes.extend(chained_by_day(deaths));
            }
            GameEvent::NoLynch => cutscenes.push(Cutscene::NoLynch),
            GameEvent::GameOver(result) => cutscenes.push(match result.winner {
                Some(Winner::Werewolves) => Cutscene::WinWerewolves,
                Some(Winner::Village) => Cutscene::WinVillage,
                Some(Winner::Lovers) => Cutscene::WinLovers,
                Some(Winner::Fool) => Cutscene::WinFool,
                Some(Winner::Piper) => Cutscene::WinPiper,
                Some(Winner::Headhunter) => Cutscene::WinHeadhunter,
                None => Cutscene::NoWinner,
            }),
            GameEvent::NightStep(_) | GameEvent::DiscussionStarted | GameEvent::VoteStarted => {}
        }
    }
    cutscenes
}

fn chained_by_day(deaths: &[Death]) -> impl Iterator<Item = Cutscene> + '_ {
    deaths.iter().filter_map(|death| match death.cause {
        DeathCause::Heartbreak => Some(Cutscene::LoverDied),
        DeathCause::Shot => Some(Cutscene::HunterShot),
        _ => None,
    })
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pause {
    since: Moment,
    by_moderator: bool,
    resume_votes: BTreeSet<PlayerId>,
}

impl Pause {
    pub fn by_moderator(&self) -> bool {
        self.by_moderator
    }

    pub fn resume_votes(&self) -> &BTreeSet<PlayerId> {
        &self.resume_votes
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseChange {
    Unchanged,
    Paused,
    Resumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeVote {
    Counted,
    Resumed,
}

pub struct GameSession {
    game: Game,
    second: Duration,
    cutscene_until: Option<Moment>,
    deadline: Option<Moment>,
    pause: Option<Pause>,
    excused: BTreeSet<PlayerId>,
    id: GameId,
    started_at: DateTime<Utc>,
    ended_by: EndReason,
    journal: Vec<LoggedEntry>,
    chats: VecDeque<FilmChat>,
    secret: Option<SecretRun>,
}

impl GameSession {
    pub fn start(game: Game, second: Duration) -> Self {
        let mut session = Self {
            game,
            second,
            cutscene_until: None,
            deadline: None,
            pause: None,
            excused: BTreeSet::new(),
            id: GameId::generate(),
            started_at: Utc::now(),
            ended_by: EndReason::Rules,
            journal: Vec::new(),
            chats: VecDeque::new(),
            secret: None,
        };
        session.apply_events(&[]);
        session
    }

    pub fn with_secret(mut self, secret: Option<SecretRun>) -> Self {
        self.secret = secret;
        self
    }

    pub fn secret(&self) -> Option<&SecretRun> {
        self.secret.as_ref()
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

    pub fn pause(&self) -> Option<&Pause> {
        self.pause.as_ref()
    }

    pub fn is_paused(&self) -> bool {
        self.pause.is_some()
    }

    pub fn cutscene_until(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        self.shown(self.cutscene_until, now)
    }

    pub fn deadline(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        self.shown(self.deadline, now)
    }

    fn shown(&self, moment: Option<Moment>, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let moment = moment?;
        Some(match &self.pause {
            Some(pause) => {
                now + moment
                    .instant
                    .saturating_duration_since(pause.since.instant)
            }
            None => moment.utc,
        })
    }

    pub fn next_wake(&self) -> Option<Instant> {
        if self.pause.is_some() {
            return None;
        }
        self.cutscene_until
            .or(self.deadline)
            .map(|moment| moment.instant)
    }

    pub fn sync_connections(&mut self, is_connected: impl Fn(PlayerId) -> bool) -> PauseChange {
        self.excused.retain(|&player| !is_connected(player));
        if let Some(pause) = &mut self.pause {
            pause.resume_votes.retain(|&player| is_connected(player));
        }
        if self.is_over() {
            return if self.pause.take().is_some() {
                PauseChange::Resumed
            } else {
                PauseChange::Unchanged
            };
        }
        let blocked = self
            .game
            .alive_ids()
            .any(|player| !is_connected(player) && !self.excused.contains(&player));
        match &self.pause {
            None if blocked => {
                self.pause = Some(Pause {
                    since: Moment::now(),
                    by_moderator: false,
                    resume_votes: BTreeSet::new(),
                });
                PauseChange::Paused
            }
            Some(pause) if !blocked && !pause.by_moderator => {
                self.resume_clock();
                PauseChange::Resumed
            }
            _ => PauseChange::Unchanged,
        }
    }

    pub fn moderator_pause(&mut self) -> Result<(), GameError> {
        if self.is_over() {
            return Err(GameError::InvalidPhase);
        }
        match &mut self.pause {
            Some(pause) if pause.by_moderator => Err(GameError::InvalidPhase),
            Some(pause) => {
                pause.by_moderator = true;
                Ok(())
            }
            None => {
                self.pause = Some(Pause {
                    since: Moment::now(),
                    by_moderator: true,
                    resume_votes: BTreeSet::new(),
                });
                Ok(())
            }
        }
    }

    pub fn moderator_resume(
        &mut self,
        is_connected: impl Fn(PlayerId) -> bool,
    ) -> Result<(), GameError> {
        if self.pause.is_none() {
            return Err(GameError::InvalidPhase);
        }
        self.excuse_disconnected(is_connected);
        self.resume_clock();
        Ok(())
    }

    pub fn vote_resume(
        &mut self,
        voter: PlayerId,
        connected_count: usize,
        is_connected: impl Fn(PlayerId) -> bool,
    ) -> Result<ResumeVote, GameError> {
        let Some(pause) = &mut self.pause else {
            return Err(GameError::InvalidPhase);
        };
        pause.resume_votes.insert(voter);
        if pause.resume_votes.len() * 2 <= connected_count {
            return Ok(ResumeVote::Counted);
        }
        self.excuse_disconnected(is_connected);
        self.resume_clock();
        Ok(ResumeVote::Resumed)
    }

    pub fn extend(&mut self, secs: u16) -> Result<(), GameError> {
        let deadline = self.deadline.ok_or(GameError::InvalidPhase)?;
        self.deadline = Some(deadline.after(self.second * u32::from(secs)));
        Ok(())
    }

    pub fn skip<R>(&mut self, rng: &mut R) -> Result<Vec<Cutscene>, GameError>
    where
        R: Rng + ?Sized,
    {
        if self.is_over() {
            return Err(GameError::InvalidPhase);
        }
        self.cutscene_until = None;
        Ok(self.advance(rng))
    }

    pub fn end(&mut self) -> Result<Vec<Cutscene>, GameError> {
        let events = self.game.end_game()?;
        self.pause = None;
        self.excused.clear();
        self.ended_by = EndReason::Moderator;
        Ok(self.apply_events(&events))
    }

    pub fn record(
        &self,
        room_code: RoomCode,
        nickname_of: impl Fn(PlayerId) -> Option<Nickname>,
    ) -> Option<GameRecord> {
        let timeline = GameTimeline {
            id: self.id,
            started_at: self.started_at,
            ended_at: Utc::now(),
            ended_by: self.ended_by,
            events: self.journal.clone(),
        };
        GameRecord::from_finished(&self.game, room_code, timeline, nickname_of).map(|record| {
            GameRecord {
                secret_mode: self.secret.as_ref().map(SecretRun::mode),
                ..record
            }
        })
    }

    pub fn remember_chat(&mut self, player: PlayerId, phrase: ChatPhrase) {
        if self.is_over() {
            return;
        }
        if self.chats.len() == MAX_FILM_CHATS {
            self.chats.pop_front();
        }
        self.chats.push_back(FilmChat {
            after_events: self.journal.len(),
            player,
            phrase,
            at_night: self.game.phase().kind() == PhaseKind::Night,
        });
    }

    pub fn film(&self, players: Vec<FilmPlayer>) -> Option<FilmView> {
        self.is_over().then(|| {
            FilmView::new(players, &self.journal, &self.chats)
                .with_secret_mode(self.secret.as_ref().map(|secret| secret.mode().into()))
        })
    }

    fn excuse_disconnected(&mut self, is_connected: impl Fn(PlayerId) -> bool) {
        let disconnected: Vec<PlayerId> = self
            .game
            .seats()
            .iter()
            .map(|seat| seat.id)
            .filter(|&player| !is_connected(player))
            .collect();
        self.excused.extend(disconnected);
    }

    fn resume_clock(&mut self) {
        let Some(pause) = self.pause.take() else {
            return;
        };
        let frozen = Instant::now().saturating_duration_since(pause.since.instant);
        self.cutscene_until = self.cutscene_until.map(|moment| moment.after(frozen));
        self.deadline = self.deadline.map(|moment| moment.after(frozen));
    }

    pub fn on_timer<R>(&mut self, now: Instant, rng: &mut R) -> Vec<Cutscene>
    where
        R: Rng + ?Sized,
    {
        if self.pause.is_some() {
            return Vec::new();
        }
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
        if self.pause.is_none() && self.cutscene_until.is_none() && self.game.phase_complete() {
            self.advance(rng)
        } else {
            Vec::new()
        }
    }

    pub fn apply_events(&mut self, events: &[GameEvent]) -> Vec<Cutscene> {
        let at = Utc::now();
        self.journal.extend(
            self.game
                .take_log()
                .into_iter()
                .map(|entry| LoggedEntry { at, entry }),
        );
        let cutscenes = cutscenes_for(events);
        self.schedule(cutscenes.iter().map(|cutscene| cutscene.secs()).sum());
        cutscenes
    }

    pub fn interrupt(&mut self, events: &[GameEvent]) -> Vec<Cutscene> {
        let deadline = self.deadline;
        let cutscenes = self.apply_events(events);
        if !self.is_over() {
            let secs: u32 = cutscenes.iter().map(|cutscene| cutscene.secs()).sum();
            self.deadline = deadline.map(|moment| moment.after(self.second * secs));
        }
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
        Phase::Discussion => Some(settings.discussion_secs().into()),
        Phase::Vote { .. } => Some(settings.vote_secs().into()),
        Phase::GameOver(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::domain::{
        game::{night::NightStep, settings::RoomSettings, state::GameResult},
        secret::{SecretMode, SecretPool},
    };

    fn session_of_five() -> (GameSession, Vec<PlayerId>) {
        let players: Vec<PlayerId> = (0..5).map(|_| PlayerId::generate()).collect();
        let game = Game::start(
            &players,
            &[],
            RoomSettings::default(),
            &mut StdRng::seed_from_u64(3),
        )
        .expect("đủ người");
        (GameSession::start(game, Duration::from_secs(1)), players)
    }

    #[test]
    fn cutscenes_serialize_as_protocol_ids() {
        let cases = [
            (Cutscene::NightFalls, "night_falls"),
            (Cutscene::DawnNoDeath, "dawn_no_death"),
            (Cutscene::DawnDeaths, "dawn_deaths"),
            (Cutscene::Lynch, "lynch"),
            (Cutscene::NoLynch, "no_lynch"),
            (Cutscene::HunterShot, "hunter_shot"),
            (Cutscene::CupidPair, "cupid_pair"),
            (Cutscene::LoverDied, "lover_died"),
            (Cutscene::HolyWater, "holy_water"),
            (Cutscene::WinWerewolves, "win_werewolves"),
            (Cutscene::WinVillage, "win_village"),
            (Cutscene::WinLovers, "win_lovers"),
            (Cutscene::WinFool, "win_fool"),
            (Cutscene::WinPiper, "win_piper"),
            (Cutscene::WinHeadhunter, "win_headhunter"),
            (Cutscene::NoWinner, "no_winner"),
        ];
        for (cutscene, id) in cases {
            assert_eq!(serde_json::to_value(cutscene).expect("serialize được"), id);
        }
    }

    fn connected_except(missing: &[PlayerId]) -> impl Fn(PlayerId) -> bool + '_ {
        move |player| !missing.contains(&player)
    }

    #[test]
    fn living_player_disconnect_pauses_until_they_return() {
        let (mut session, players) = session_of_five();
        assert_eq!(
            session.sync_connections(connected_except(&[])),
            PauseChange::Unchanged
        );
        let missing = [players[2]];
        assert_eq!(
            session.sync_connections(connected_except(&missing)),
            PauseChange::Paused
        );
        assert!(session.next_wake().is_none());
        let now = DateTime::UNIX_EPOCH;
        let shown = session.deadline(now).expect("có hạn");
        assert!(shown > now && shown <= now + Duration::from_secs(30));
        assert_eq!(
            session.sync_connections(connected_except(&missing)),
            PauseChange::Unchanged
        );
        assert_eq!(
            session.sync_connections(connected_except(&[])),
            PauseChange::Resumed
        );
        assert!(session.next_wake().is_some());
    }

    #[test]
    fn moderator_resume_excuses_disconnects_until_they_reconnect() {
        let (mut session, players) = session_of_five();
        let missing = [players[1]];
        session.sync_connections(connected_except(&missing));
        assert!(session.is_paused());
        session
            .moderator_resume(connected_except(&missing))
            .expect("đang tạm dừng");
        assert_eq!(
            session.sync_connections(connected_except(&missing)),
            PauseChange::Unchanged
        );
        assert!(!session.is_paused());
        session.sync_connections(connected_except(&[]));
        assert_eq!(
            session.sync_connections(connected_except(&missing)),
            PauseChange::Paused
        );
        assert_eq!(session.moderator_resume(connected_except(&missing)), Ok(()));
        assert_eq!(
            session.moderator_resume(connected_except(&missing)),
            Err(GameError::InvalidPhase)
        );
    }

    #[test]
    fn moderator_pause_survives_reconnects() {
        let (mut session, players) = session_of_five();
        let missing = [players[3]];
        session.sync_connections(connected_except(&missing));
        session
            .moderator_pause()
            .expect("chuyển sang tạm dừng của quản trò");
        assert_eq!(session.moderator_pause(), Err(GameError::InvalidPhase));
        assert_eq!(
            session.sync_connections(connected_except(&[])),
            PauseChange::Unchanged
        );
        assert!(session.pause().is_some_and(Pause::by_moderator));
    }

    #[test]
    fn non_player_disconnect_never_pauses() {
        let (mut session, _) = session_of_five();
        let spectator = [PlayerId::generate()];
        assert_eq!(
            session.sync_connections(connected_except(&spectator)),
            PauseChange::Unchanged
        );
        assert!(!session.is_paused());
    }

    #[test]
    fn resume_vote_needs_more_than_half_of_connected() {
        let (mut session, players) = session_of_five();
        let missing = [players[0]];
        session.sync_connections(connected_except(&missing));
        let connected = 4;
        assert_eq!(
            session.vote_resume(players[1], connected, connected_except(&missing)),
            Ok(ResumeVote::Counted)
        );
        assert_eq!(
            session.vote_resume(players[1], connected, connected_except(&missing)),
            Ok(ResumeVote::Counted)
        );
        assert_eq!(
            session.vote_resume(players[2], connected, connected_except(&missing)),
            Ok(ResumeVote::Counted)
        );
        assert_eq!(
            session.pause().map(|pause| pause.resume_votes().len()),
            Some(2)
        );
        assert_eq!(
            session.vote_resume(players[3], connected, connected_except(&missing)),
            Ok(ResumeVote::Resumed)
        );
        assert!(!session.is_paused());
        assert_eq!(
            session.vote_resume(players[3], connected, connected_except(&missing)),
            Err(GameError::InvalidPhase)
        );
    }

    #[test]
    fn end_clears_pause_and_plays_no_winner() {
        let (mut session, players) = session_of_five();
        session.sync_connections(connected_except(&[players[4]]));
        assert_eq!(session.end(), Ok(vec![Cutscene::NoWinner]));
        assert!(session.is_over());
        assert!(!session.is_paused());
        assert_eq!(session.deadline(DateTime::UNIX_EPOCH), None);
        assert_eq!(session.end(), Err(GameError::InvalidPhase));
        assert_eq!(session.extend(10), Err(GameError::InvalidPhase));
        assert_eq!(
            session.skip(&mut StdRng::seed_from_u64(1)),
            Err(GameError::InvalidPhase)
        );
    }

    #[test]
    fn record_exists_only_after_the_game_ends() {
        let (mut session, players) = session_of_five();
        let code = RoomCode::parse("654321").expect("mã hợp lệ");
        let nickname_of = |id: PlayerId| {
            players
                .iter()
                .position(|&player| player == id)
                .and_then(|index| Nickname::parse(&format!("P{index}")).ok())
        };
        assert_eq!(session.record(code.clone(), nickname_of), None);

        session.end().expect("chưa kết thúc");
        let record = session
            .record(code.clone(), nickname_of)
            .expect("đã kết thúc");
        assert_eq!(record.ended_by, EndReason::Moderator);
        assert_eq!(record.winner, None);
        assert_eq!(record.room_code, code);
        assert_eq!(record.players.len(), 5);
        assert!(record.started_at <= record.ended_at);
        assert!(record.events.is_empty());
        assert_eq!(record.secret_mode, None);
    }

    #[test]
    fn film_and_record_carry_the_drawn_secret_mode() {
        let (session, players) = session_of_five();
        let named: Vec<(PlayerId, &str)> = players.iter().map(|&id| (id, "Ai")).collect();
        let pool = SecretPool {
            shuffle_names: false,
            fake_names: true,
            spin: false,
            lone_alpha: false,
        };
        let run = SecretRun::draw(pool, &named, &mut StdRng::seed_from_u64(1));
        let mut session = session.with_secret(run);
        session.end().expect("chưa kết thúc");
        let film = session.film(Vec::new()).expect("ván đã xong");
        let film = serde_json::to_value(film).expect("serialize được");
        assert_eq!(film["secret_mode"], "fake_names");
        let code = RoomCode::parse("654321").expect("mã hợp lệ");
        let record = session
            .record(code, |_| Nickname::parse("Ai").ok())
            .expect("đã kết thúc");
        assert_eq!(record.secret_mode, Some(SecretMode::FakeNames));
    }

    #[test]
    fn extend_and_skip_move_the_clock() {
        let (mut session, _) = session_of_five();
        let now = DateTime::UNIX_EPOCH;
        let before = session.deadline(now).expect("có hạn");
        session.extend(60).expect("có hạn");
        assert_eq!(
            session.deadline(now).expect("có hạn") - before,
            chrono::Duration::seconds(60)
        );
        let cutscenes = session
            .skip(&mut StdRng::seed_from_u64(1))
            .expect("chưa kết thúc");
        assert_eq!(cutscenes, [Cutscene::NightFalls]);
        assert_eq!(session.game().phase().kind(), PhaseKind::Night);
    }

    #[test]
    fn cutscene_secs_cover_the_real_videos() {
        assert_eq!(Cutscene::NightFalls.secs(), 11);
        assert_eq!(Cutscene::CupidPair.secs(), 16);
        assert_eq!(Cutscene::DawnNoDeath.secs(), 11);
        assert_eq!(Cutscene::NoLynch.secs(), 13);
        assert_eq!(Cutscene::WinWerewolves.secs(), 11);
        assert_eq!(Cutscene::WinVillage.secs(), 9);
        assert_eq!(Cutscene::WinFool.secs(), 12);
        assert_eq!(Cutscene::NoWinner.secs(), 7);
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

    #[test]
    fn maps_events_to_cutscenes_in_order() {
        let (a, b) = (PlayerId::generate(), PlayerId::generate());
        let events = [
            lynched(&[(a, DeathCause::Lynched), (b, DeathCause::Heartbreak)]),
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
    fn lynch_chain_plays_hunter_and_lover_scenes_in_death_order() {
        use DeathCause::{Heartbreak, Lynched, Shot};
        let [a, b, c] = std::array::from_fn(|_| PlayerId::generate());
        let cases = [
            (
                vec![(a, Lynched), (b, Shot)],
                vec![Cutscene::Lynch, Cutscene::HunterShot],
            ),
            (
                vec![(a, Lynched), (b, Shot), (c, Heartbreak)],
                vec![Cutscene::Lynch, Cutscene::HunterShot, Cutscene::LoverDied],
            ),
            (
                vec![(a, Lynched), (b, Heartbreak), (c, Shot)],
                vec![Cutscene::Lynch, Cutscene::LoverDied, Cutscene::HunterShot],
            ),
        ];
        for (deaths, expected) in cases {
            assert_eq!(cutscenes_for(&[lynched(&deaths)]), expected);
        }
    }

    #[test]
    fn holy_water_plays_one_scene_then_the_chain_then_the_winner() {
        use DeathCause::{Heartbreak, HolyWater, Shot};
        let [a, b, c] = std::array::from_fn(|_| PlayerId::generate());
        let events = [
            GameEvent::HolyWater {
                deaths: [(a, HolyWater), (b, Heartbreak), (c, Shot)]
                    .map(|(player, cause)| Death { player, cause })
                    .to_vec(),
            },
            GameEvent::GameOver(GameResult {
                winner: Some(Winner::Village),
                winners: Vec::new(),
            }),
        ];
        assert_eq!(
            cutscenes_for(&events),
            [
                Cutscene::HolyWater,
                Cutscene::LoverDied,
                Cutscene::HunterShot,
                Cutscene::WinVillage
            ]
        );
    }

    fn discussion() -> GameSession {
        let (mut session, _) = session_of_five();
        while session.game().phase().kind() != PhaseKind::Discussion {
            session
                .skip(&mut StdRng::seed_from_u64(1))
                .expect("chưa kết thúc");
        }
        session
    }

    fn holy_water_event() -> GameEvent {
        GameEvent::HolyWater { deaths: Vec::new() }
    }

    #[test]
    fn holy_water_keeps_the_rest_of_the_discussion() {
        let mut session = discussion();
        let mut rng = StdRng::seed_from_u64(1);
        session.extend(60).expect("có hạn");
        let before = session.deadline.expect("có hạn").instant;
        assert_eq!(
            session.interrupt(&[holy_water_event()]),
            [Cutscene::HolyWater]
        );
        let scene = Duration::from_secs(HOLY_WATER_SECS.into());
        let deadline = session.deadline.expect("có hạn").instant;
        assert_eq!(deadline, before + scene, "không tính lại từ đầu pha");

        let until = session.cutscene_until.expect("đang chiếu").instant;
        session.moderator_pause().expect("tạm dừng được");
        assert!(session.on_timer(deadline, &mut rng).is_empty());
        session
            .moderator_resume(connected_except(&[]))
            .expect("chơi tiếp được");
        let resumed_until = session.cutscene_until.expect("chiếu tiếp").instant;
        let resumed_deadline = session.deadline.expect("có hạn").instant;
        assert_eq!(resumed_deadline - resumed_until, deadline - until);

        assert!(session.on_timer(resumed_until, &mut rng).is_empty());
        assert_eq!(session.game().phase().kind(), PhaseKind::Discussion);
        assert_eq!(session.next_wake(), Some(resumed_deadline));
        session.on_timer(resumed_deadline, &mut rng);
        assert_eq!(session.game().phase().kind(), PhaseKind::Vote);
    }

    #[test]
    fn holy_water_that_ends_the_game_leaves_no_deadline() {
        let mut session = discussion();
        let mut events = vec![holy_water_event()];
        events.extend(session.game_mut().end_game().expect("chưa kết thúc"));
        assert_eq!(
            session.interrupt(&events),
            [Cutscene::HolyWater, Cutscene::NoWinner]
        );
        assert!(session.deadline.is_none());
    }

    #[test]
    fn game_over_picks_winner_cutscene() {
        let cases = [
            (Some(Winner::Werewolves), Cutscene::WinWerewolves),
            (Some(Winner::Village), Cutscene::WinVillage),
            (Some(Winner::Lovers), Cutscene::WinLovers),
            (Some(Winner::Fool), Cutscene::WinFool),
            (Some(Winner::Piper), Cutscene::WinPiper),
            (Some(Winner::Headhunter), Cutscene::WinHeadhunter),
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
