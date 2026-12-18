use std::{collections::HashMap, future::pending, time::Duration};

use chrono::Utc;
use tokio::{
    sync::{mpsc, oneshot},
    time::{Instant, sleep_until},
};

use crate::domain::{
    face::FacePhoto,
    game::{GameError, player::PlayerId, settings::ModeratorMode, state::PhaseKind},
    lobby::{
        Credentials, LeaveOutcome, Lobby, LobbyActionError, LobbyError, Nickname, RoomInfo,
        RoomStatus,
    },
    secret::{SecretMode, SecretRun},
};

use super::{
    FaceError, GameArchive, RealtimeTimeouts, RoomRegistry,
    chat::ChatPhrase,
    film::FilmPlayer,
    game::{Cutscene, GameSession, PauseChange, ResumeVote},
    protocol::{CloseReason, ErrorCode, PROTOCOL_VERSION, RoomAction, ServerMessage},
    view::{self, ViewContext},
};

const COMMAND_BUFFER: usize = 64;

pub(super) enum RoomCommand {
    Join {
        nickname: Nickname,
        reply: oneshot::Sender<Result<Credentials, LobbyError>>,
    },
    Info {
        reply: oneshot::Sender<RoomInfo>,
    },
    Connect {
        token: String,
        outbound: mpsc::Sender<Outbound>,
        reply: oneshot::Sender<Option<SessionKey>>,
    },
    Action {
        session: SessionKey,
        req_id: Option<String>,
        action: RoomAction,
    },
    Disconnect {
        session: SessionKey,
    },
    SetFace {
        token: String,
        photo: Option<FacePhoto>,
        reply: oneshot::Sender<Result<(), FaceError>>,
    },
    Face {
        token: String,
        player: PlayerId,
        reply: oneshot::Sender<Result<FacePhoto, FaceError>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionKey {
    pub player: PlayerId,
    connection: u64,
}

#[derive(Debug)]
pub enum Outbound {
    Text(String),
    Close(CloseReason),
}

pub(super) struct RoomHandle {
    sender: mpsc::Sender<RoomCommand>,
}

impl RoomHandle {
    pub(super) fn sender(&self) -> mpsc::Sender<RoomCommand> {
        self.sender.clone()
    }
}

pub(super) fn spawn(
    lobby: Lobby,
    registry: RoomRegistry,
    timeouts: RealtimeTimeouts,
    archive: Option<GameArchive>,
    cheat_code: bool,
) -> RoomHandle {
    let (sender, receiver) = mpsc::channel(COMMAND_BUFFER);
    let room = Room {
        lobby,
        game: None,
        film: None,
        connections: HashMap::new(),
        next_connection: 0,
        version: 0,
        idle_timeout: timeouts.room_idle,
        game_second: timeouts.game_second,
        chat_cooldown: timeouts.chat_cooldown,
        last_chats: HashMap::new(),
        archive,
        cheat_code,
        idle_deadline: Some(Instant::now() + timeouts.room_idle),
    };
    tokio::spawn(room.run(receiver, registry));
    RoomHandle { sender }
}

struct Connection {
    id: u64,
    outbound: mpsc::Sender<Outbound>,
}

struct Room {
    lobby: Lobby,
    game: Option<GameSession>,
    film: Option<String>,
    connections: HashMap<PlayerId, Connection>,
    next_connection: u64,
    version: u64,
    idle_timeout: Duration,
    game_second: Duration,
    chat_cooldown: Duration,
    last_chats: HashMap<PlayerId, Instant>,
    archive: Option<GameArchive>,
    cheat_code: bool,
    idle_deadline: Option<Instant>,
}

enum Flow {
    Continue,
    Close,
}

enum Effect {
    None,
    Kicked(PlayerId),
    Left(LeaveOutcome),
    Game(Vec<Cutscene>),
    Chat(ChatPhrase),
    PrivateState,
}

#[derive(Debug, thiserror::Error)]
enum ActionError {
    #[error(transparent)]
    Lobby(#[from] LobbyActionError),
    #[error(transparent)]
    Game(#[from] GameError),
    #[error("ván đang tạm dừng")]
    Paused,
    #[error("trong ván, chỉ người chơi còn sống được chat")]
    ChatNotAllowed,
    #[error("chat quá nhanh, chờ một chút rồi gửi tiếp")]
    ChatTooFast,
}

#[derive(Debug, Clone, Copy)]
enum ModeratorPower {
    Timer,
    Pause,
    Always,
}

impl Room {
    async fn run(mut self, mut commands: mpsc::Receiver<RoomCommand>, registry: RoomRegistry) {
        let code = self.lobby.code().clone();
        tracing::info!(room = %code, "đã mở phòng");

        loop {
            let idle = wait_until(self.idle_deadline);
            let game_timer = wait_until(self.game.as_ref().and_then(GameSession::next_wake));
            tokio::select! {
                command = commands.recv() => match command {
                    Some(command) => {
                        if let Flow::Close = self.handle(command) {
                            tracing::info!(room = %code, "đóng phòng vì không còn ai trong phòng");
                            break;
                        }
                    }
                    None => break,
                },
                () = game_timer => self.on_game_timer(),
                () = idle => {
                    tracing::info!(room = %code, "đóng phòng vì không còn ai kết nối");
                    break;
                }
            }
        }

        for connection in self.connections.values() {
            let _ = connection
                .outbound
                .try_send(Outbound::Close(CloseReason::RoomClosed));
        }
        registry.remove(&code);
    }

    fn handle(&mut self, command: RoomCommand) -> Flow {
        match command {
            RoomCommand::Join { nickname, reply } => {
                let result = self.lobby.join(nickname, &mut rand::rng());
                if let Ok(credentials) = &result {
                    tracing::info!(room = %self.lobby.code(), player = %credentials.player_id.as_uuid(), "người chơi vào phòng");
                    self.broadcast_state();
                }
                let _ = reply.send(result);
            }
            RoomCommand::Info { reply } => {
                let _ = reply.send(self.lobby.info());
            }
            RoomCommand::Connect {
                token,
                outbound,
                reply,
            } => self.connect(&token, outbound, reply),
            RoomCommand::Action {
                session,
                req_id,
                action,
            } => {
                if self.is_current(session) {
                    return self.act(session.player, req_id, action);
                }
            }
            RoomCommand::Disconnect { session } => {
                if self.is_current(session) {
                    self.connections.remove(&session.player);
                    tracing::info!(room = %self.lobby.code(), player = %session.player.as_uuid(), "người chơi mất kết nối");
                    self.refresh_idle();
                    self.broadcast_state();
                }
            }
            RoomCommand::SetFace {
                token,
                photo,
                reply,
            } => {
                let _ = reply.send(self.set_face(&token, photo));
            }
            RoomCommand::Face {
                token,
                player,
                reply,
            } => {
                let result = match self.lobby.authenticate(&token) {
                    None => Err(FaceError::Unauthorized),
                    Some(_) => self
                        .lobby
                        .face(player)
                        .map(|face| face.photo.clone())
                        .ok_or(FaceError::NoFace),
                };
                let _ = reply.send(result);
            }
        }
        Flow::Continue
    }

    fn set_face(&mut self, token: &str, photo: Option<FacePhoto>) -> Result<(), FaceError> {
        let player = self
            .lobby
            .authenticate(token)
            .ok_or(FaceError::Unauthorized)?;
        self.lobby
            .set_face(player, photo)
            .map_err(|error| match error {
                LobbyActionError::InvalidPhase => FaceError::NotInLobby,
                _ => FaceError::Unauthorized,
            })?;
        tracing::info!(room = %self.lobby.code(), player = %player.as_uuid(), "người chơi đổi ảnh mặt");
        self.broadcast_state();
        Ok(())
    }

    fn connect(
        &mut self,
        token: &str,
        outbound: mpsc::Sender<Outbound>,
        reply: oneshot::Sender<Option<SessionKey>>,
    ) {
        let Some(player) = self.lobby.authenticate(token) else {
            let _ = reply.send(None);
            return;
        };

        self.next_connection += 1;
        let session = SessionKey {
            player,
            connection: self.next_connection,
        };
        let connection = Connection {
            id: session.connection,
            outbound,
        };
        if let Some(replaced) = self.connections.insert(player, connection) {
            let _ = replaced
                .outbound
                .try_send(Outbound::Close(CloseReason::SessionReplaced));
        }

        if reply.send(Some(session)).is_err() {
            self.connections.remove(&player);
            self.refresh_idle();
            return;
        }

        tracing::info!(room = %self.lobby.code(), player = %player.as_uuid(), "người chơi đã kết nối");
        self.refresh_idle();
        self.send_to(
            player,
            &ServerMessage::Welcome {
                protocol_version: PROTOCOL_VERSION,
                player_id: player.as_uuid(),
            },
        );
        self.broadcast_state();
        if let (Some(text), Some(connection)) = (&self.film, self.connections.get(&player)) {
            let _ = connection.outbound.try_send(Outbound::Text(text.clone()));
        }
    }

    fn act(&mut self, actor: PlayerId, req_id: Option<String>, action: RoomAction) -> Flow {
        let lens = view::viewer_lens(&self.view_context(), actor);
        let action = action.map_players(|id| lens.real(id));
        let effect = match self.apply(actor, action) {
            Ok(effect) => effect,
            Err(error) => {
                self.send_to(actor, &action_error(req_id, &error));
                return Flow::Continue;
            }
        };

        self.send_to(actor, &ServerMessage::Ack { req_id });
        match effect {
            Effect::None => {}
            Effect::Kicked(target) => {
                tracing::info!(room = %self.lobby.code(), player = %target.as_uuid(), "người chơi bị kick");
                self.close_connection(target, CloseReason::Kicked);
            }
            Effect::Left(outcome) => {
                tracing::info!(room = %self.lobby.code(), player = %actor.as_uuid(), "người chơi rời phòng");
                self.close_connection(actor, CloseReason::Left);
                if outcome == LeaveOutcome::RoomEmpty {
                    return Flow::Close;
                }
            }
            Effect::Game(cutscenes) => self.after_game_change(&cutscenes),
            Effect::Chat(phrase) => {
                self.send_chat(actor, phrase);
                return Flow::Continue;
            }
            Effect::PrivateState => {
                self.send_state_to(actor);
                return Flow::Continue;
            }
        }
        self.broadcast_state();
        Flow::Continue
    }

    fn apply(&mut self, actor: PlayerId, action: RoomAction) -> Result<Effect, ActionError> {
        let mut rng = rand::rng();
        match action {
            RoomAction::UpdateSettings(patch) => {
                self.lobby.update_settings(actor, patch)?;
                Ok(Effect::None)
            }
            RoomAction::Kick(target) => {
                self.lobby.kick(actor, target)?;
                Ok(Effect::Kicked(target))
            }
            RoomAction::TransferHost(target) => {
                if actor == self.lobby.host() && !self.connections.contains_key(&target) {
                    return Err(LobbyActionError::InvalidTarget.into());
                }
                self.lobby.transfer_host(actor, target)?;
                Ok(Effect::None)
            }
            RoomAction::Leave => Ok(Effect::Left(self.lobby.leave(actor)?)),
            RoomAction::StartGame => {
                let settings = self.lobby.settings();
                let drawn = if settings.secret_mode() {
                    settings.secret_pool().draw(&mut rng)
                } else {
                    None
                };
                let mut game = if drawn == Some(SecretMode::LoneAlpha) {
                    self.lobby.start_lone_alpha_game(actor, &mut rng)?
                } else {
                    self.lobby.start_game(actor, &mut rng)?
                };
                tracing::info!(room = %self.lobby.code(), "bắt đầu ván");
                let secret = drawn.map(|mode| {
                    let seated: Vec<(PlayerId, &str)> = game
                        .seats()
                        .iter()
                        .filter_map(|seat| {
                            self.lobby
                                .members()
                                .iter()
                                .find(|member| member.id == seat.id)
                                .map(|member| (seat.id, member.nickname.as_str()))
                        })
                        .collect();
                    SecretRun::for_mode(mode, &seated, &mut rng)
                });
                if matches!(secret, Some(SecretRun::Spin)) {
                    game.enable_spin_mode();
                }
                self.game = Some(GameSession::start(game, self.game_second).with_secret(secret));
                self.film = None;
                Ok(Effect::Game(Vec::new()))
            }
            RoomAction::ReturnToLobby => {
                self.lobby.return_to_lobby(actor)?;
                self.game = None;
                self.film = None;
                Ok(Effect::None)
            }
            RoomAction::Ready => {
                let session = self.running_session()?;
                session.game_mut().mark_ready(actor)?;
                Ok(Effect::Game(session.after_command(&mut rng)))
            }
            RoomAction::Night(night_action) => {
                let session = self.running_session()?;
                session
                    .game_mut()
                    .submit_night_action(actor, night_action)?;
                Ok(Effect::Game(session.after_command(&mut rng)))
            }
            RoomAction::Spin => {
                let session = self.running_session()?;
                session.game_mut().spin_night_action(actor, &mut rng)?;
                Ok(Effect::Game(session.after_command(&mut rng)))
            }
            RoomAction::Vote(target) => {
                let session = self.running_session()?;
                session.game_mut().cast_vote(actor, target)?;
                Ok(Effect::Game(session.after_command(&mut rng)))
            }
            RoomAction::Hex(target) => {
                let session = self.running_session()?;
                session.game_mut().hex(actor, target)?;
                Ok(Effect::Game(session.after_command(&mut rng)))
            }
            RoomAction::Splash(target) => {
                let session = self.running_session()?;
                let events = session.game_mut().splash(actor, target)?;
                Ok(Effect::Game(session.interrupt(&events)))
            }
            RoomAction::ModSkip => {
                self.require_moderator(actor, ModeratorPower::Timer)?;
                let session = self.running_session()?;
                Ok(Effect::Game(session.skip(&mut rng)?))
            }
            RoomAction::ModExtend(seconds) => {
                self.require_moderator(actor, ModeratorPower::Timer)?;
                self.session()?.extend(seconds)?;
                Ok(Effect::None)
            }
            RoomAction::ModPause => {
                self.require_moderator(actor, ModeratorPower::Pause)?;
                self.session()?.moderator_pause()?;
                tracing::info!(room = %self.lobby.code(), "quản trò tạm dừng ván");
                Ok(Effect::None)
            }
            RoomAction::ModResume => {
                self.require_moderator(actor, ModeratorPower::Always)?;
                let connections = &self.connections;
                let session = self.game.as_mut().ok_or(GameError::InvalidPhase)?;
                session.moderator_resume(|id| connections.contains_key(&id))?;
                tracing::info!(room = %self.lobby.code(), "chủ phòng cho ván chạy tiếp");
                Ok(Effect::None)
            }
            RoomAction::EndGame => {
                self.require_moderator(actor, ModeratorPower::Always)?;
                Ok(Effect::Game(self.session()?.end()?))
            }
            RoomAction::VoteResume => {
                if self.connections.contains_key(&self.lobby.host()) {
                    return Err(GameError::InvalidPhase.into());
                }
                let connections = &self.connections;
                let session = self.game.as_mut().ok_or(GameError::InvalidPhase)?;
                let vote = session
                    .vote_resume(actor, connections.len(), |id| connections.contains_key(&id))?;
                if vote == ResumeVote::Resumed {
                    tracing::info!(room = %self.lobby.code(), "người chơi bỏ phiếu cho ván chạy tiếp");
                }
                Ok(Effect::None)
            }
            RoomAction::Chat(phrase) => {
                self.accept_chat(actor, Instant::now())?;
                if let Some(session) = &mut self.game {
                    session.remember_chat(actor, phrase);
                }
                Ok(Effect::Chat(phrase))
            }
            RoomAction::PickRole(role) => {
                if !self.cheat_code {
                    return Err(LobbyActionError::InvalidTarget.into());
                }
                self.lobby.pick_role(actor, role)?;
                Ok(Effect::PrivateState)
            }
        }
    }

    fn accept_chat(&mut self, actor: PlayerId, now: Instant) -> Result<(), ActionError> {
        let can_chat = self.lobby.status() != RoomStatus::InGame
            || self
                .game
                .as_ref()
                .is_some_and(|session| session.game().is_alive(actor));
        if !can_chat {
            return Err(ActionError::ChatNotAllowed);
        }
        if self
            .last_chats
            .get(&actor)
            .is_some_and(|&last| now.duration_since(last) < self.chat_cooldown)
        {
            return Err(ActionError::ChatTooFast);
        }
        self.last_chats.insert(actor, now);
        Ok(())
    }

    fn session(&mut self) -> Result<&mut GameSession, ActionError> {
        self.game
            .as_mut()
            .ok_or(ActionError::Game(GameError::InvalidPhase))
    }

    fn running_session(&mut self) -> Result<&mut GameSession, ActionError> {
        let session = self.session()?;
        if session.is_paused() {
            return Err(ActionError::Paused);
        }
        Ok(session)
    }

    fn require_moderator(&self, actor: PlayerId, power: ModeratorPower) -> Result<(), ActionError> {
        if actor != self.lobby.host() {
            return Err(LobbyActionError::NotHost.into());
        }
        let session = self.game.as_ref().ok_or(GameError::InvalidPhase)?;
        if self.lobby.settings().moderator_mode() != ModeratorMode::Auto {
            return Ok(());
        }
        match power {
            ModeratorPower::Always => Ok(()),
            ModeratorPower::Pause => Err(LobbyActionError::NotHost.into()),
            ModeratorPower::Timer => match session.game().phase().kind() {
                PhaseKind::Discussion | PhaseKind::Vote => Ok(()),
                _ => Err(GameError::InvalidPhase.into()),
            },
        }
    }

    fn sync_pause(&mut self) {
        let connections = &self.connections;
        let Some(session) = self.game.as_mut() else {
            return;
        };
        match session.sync_connections(|id| connections.contains_key(&id)) {
            PauseChange::Paused => {
                tracing::info!(room = %self.lobby.code(), "ván tạm dừng vì người chơi rớt mạng");
            }
            PauseChange::Resumed => {
                tracing::info!(room = %self.lobby.code(), "ván chạy tiếp");
            }
            PauseChange::Unchanged => {}
        }
    }

    fn on_game_timer(&mut self) {
        let Some(session) = self.game.as_mut() else {
            return;
        };
        let cutscenes = session.on_timer(Instant::now(), &mut rand::rng());
        self.after_game_change(&cutscenes);
        self.broadcast_state();
    }

    fn after_game_change(&mut self, cutscenes: &[Cutscene]) {
        for cutscene in cutscenes {
            self.broadcast(&ServerMessage::Cutscene { id: *cutscene });
        }
        if self.game.as_ref().is_some_and(GameSession::is_over)
            && self.lobby.status() == RoomStatus::InGame
        {
            tracing::info!(room = %self.lobby.code(), "ván kết thúc");
            self.lobby.finish_game();
            self.archive_game();
            self.publish_film();
        }
    }

    fn publish_film(&mut self) {
        let Some(session) = &self.game else {
            return;
        };
        let players = self
            .lobby
            .members()
            .iter()
            .enumerate()
            .filter_map(|(place, member)| {
                let seat = session.game().seat(member.id)?;
                Some(FilmPlayer::new(seat, &member.nickname, place))
            })
            .collect();
        self.film = session
            .film(players)
            .map(|film| ServerMessage::Film(film).to_text());
        if let Some(text) = &self.film {
            self.broadcast_text(text);
        }
    }

    fn archive_game(&self) {
        let (Some(archive), Some(session)) = (&self.archive, &self.game) else {
            return;
        };
        let nickname_of = |id| {
            self.lobby
                .members()
                .iter()
                .find(|member| member.id == id)
                .map(|member| member.nickname.clone())
        };
        match session.record(self.lobby.code().clone(), nickname_of) {
            Some(record) => archive.submit(record),
            None => {
                tracing::error!(room = %self.lobby.code(), "không dựng được bản ghi lịch sử ván");
            }
        }
    }

    fn is_current(&self, session: SessionKey) -> bool {
        self.connections
            .get(&session.player)
            .is_some_and(|connection| connection.id == session.connection)
    }

    fn close_connection(&mut self, player: PlayerId, reason: CloseReason) {
        self.last_chats.remove(&player);
        if let Some(connection) = self.connections.remove(&player) {
            let _ = connection.outbound.try_send(Outbound::Close(reason));
        }
        self.refresh_idle();
    }

    fn refresh_idle(&mut self) {
        self.idle_deadline = if self.connections.is_empty() {
            Some(Instant::now() + self.idle_timeout)
        } else {
            None
        };
    }

    fn send_to(&self, player: PlayerId, message: &ServerMessage) {
        if let Some(connection) = self.connections.get(&player) {
            let _ = connection
                .outbound
                .try_send(Outbound::Text(message.to_text()));
        }
    }

    fn broadcast(&self, message: &ServerMessage) {
        self.broadcast_text(&message.to_text());
    }

    fn broadcast_text(&self, text: &str) {
        for connection in self.connections.values() {
            let _ = connection
                .outbound
                .try_send(Outbound::Text(text.to_owned()));
        }
    }

    fn view_context(&self) -> ViewContext<'_> {
        ViewContext {
            lobby: &self.lobby,
            game: self.game.as_ref(),
            version: self.version,
            server_time: Utc::now(),
            cheat_code: self.cheat_code,
        }
    }

    fn send_chat(&self, sender: PlayerId, phrase: ChatPhrase) {
        let context = self.view_context();
        for (&player, connection) in &self.connections {
            let lens = view::viewer_lens(&context, player);
            let message = ServerMessage::Chat {
                player_id: lens.show(sender).as_uuid(),
                phrase,
            };
            let _ = connection
                .outbound
                .try_send(Outbound::Text(message.to_text()));
        }
    }

    fn send_state_to(&mut self, player: PlayerId) {
        self.version += 1;
        let state = view::room_state(&self.view_context(), player, |id| {
            self.connections.contains_key(&id)
        });
        self.send_to(player, &ServerMessage::State(Box::new(state)));
    }

    fn broadcast_state(&mut self) {
        loop {
            self.sync_pause();
            self.version += 1;
            let context = self.view_context();
            let stalled: Vec<PlayerId> = self
                .connections
                .iter()
                .filter_map(|(&player, connection)| {
                    let state =
                        view::room_state(&context, player, |id| self.connections.contains_key(&id));
                    let text = ServerMessage::State(Box::new(state)).to_text();
                    connection
                        .outbound
                        .try_send(Outbound::Text(text))
                        .is_err()
                        .then_some(player)
                })
                .collect();

            if stalled.is_empty() {
                return;
            }
            for player in stalled {
                tracing::warn!(room = %self.lobby.code(), player = %player.as_uuid(), "ngắt kết nối không nhận kịp message");
                self.connections.remove(&player);
            }
            self.refresh_idle();
        }
    }
}

async fn wait_until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => sleep_until(deadline).await,
        None => pending().await,
    }
}

fn action_error(req_id: Option<String>, error: &ActionError) -> ServerMessage {
    let code = match error {
        ActionError::Lobby(LobbyActionError::NotHost) => ErrorCode::NotHost,
        ActionError::Lobby(LobbyActionError::InvalidPhase) => ErrorCode::InvalidPhase,
        ActionError::Lobby(LobbyActionError::InvalidTarget) => ErrorCode::InvalidTarget,
        ActionError::Lobby(LobbyActionError::Rules(rule)) | ActionError::Game(rule) => {
            game_error_code(rule)
        }
        ActionError::Paused => ErrorCode::GamePaused,
        ActionError::ChatNotAllowed => ErrorCode::NotYourTurn,
        ActionError::ChatTooFast => ErrorCode::RateLimited,
    };
    ServerMessage::error(req_id, code, error.to_string())
}

fn game_error_code(error: &GameError) -> ErrorCode {
    match error {
        GameError::SettingOutOfRange { .. }
        | GameError::MaxPlayersBelowPlayerCount { .. }
        | GameError::NoVillagerLeft { .. }
        | GameError::TooManyWolves { .. }
        | GameError::WolfRolesExceedWolves { .. } => ErrorCode::InvalidSettings,
        GameError::NotEnoughPlayers { .. } => ErrorCode::NotEnoughPlayers,
        GameError::InvalidPhase => ErrorCode::InvalidPhase,
        GameError::NotYourTurn => ErrorCode::NotYourTurn,
        GameError::AlreadySubmitted => ErrorCode::AlreadySubmitted,
        GameError::TargetNotAlive
        | GameError::TargetIsSelf
        | GameError::GuardRepeatTarget
        | GameError::TrapRepeatTarget
        | GameError::PotionUsed
        | GameError::NothingToSave
        | GameError::LoversMustDiffer
        | GameError::CharmCount { .. }
        | GameError::AlreadyCharmed
        | GameError::DetectiveTargetsMustDiffer
        | GameError::HexTargetIsWolf
        | GameError::BiteCount { .. }
        | GameError::BiteTargetsMustDiffer => ErrorCode::InvalidTarget,
    }
}
