use std::{collections::HashMap, future::pending, time::Duration};

use chrono::{SecondsFormat, Utc};
use tokio::{
    sync::{mpsc, oneshot},
    time::{Instant, sleep_until},
};

use crate::domain::{
    game::player::PlayerId,
    lobby::{Credentials, LeaveOutcome, Lobby, LobbyActionError, LobbyError, Nickname, RoomInfo},
};

use super::{
    RoomRegistry,
    protocol::{CloseReason, ErrorCode, PROTOCOL_VERSION, RoomAction, ServerMessage},
    view,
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

pub(super) fn spawn(lobby: Lobby, registry: RoomRegistry, idle_timeout: Duration) -> RoomHandle {
    let (sender, receiver) = mpsc::channel(COMMAND_BUFFER);
    let room = Room {
        lobby,
        connections: HashMap::new(),
        next_connection: 0,
        version: 0,
        idle_timeout,
        idle_deadline: Some(Instant::now() + idle_timeout),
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
    connections: HashMap<PlayerId, Connection>,
    next_connection: u64,
    version: u64,
    idle_timeout: Duration,
    idle_deadline: Option<Instant>,
}

enum Flow {
    Continue,
    Close,
}

impl Room {
    async fn run(mut self, mut commands: mpsc::Receiver<RoomCommand>, registry: RoomRegistry) {
        let code = self.lobby.code().clone();
        tracing::info!(room = %code, "đã mở phòng");

        loop {
            let idle_deadline = self.idle_deadline;
            let idle = async move {
                match idle_deadline {
                    Some(deadline) => sleep_until(deadline).await,
                    None => pending().await,
                }
            };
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
        }
        Flow::Continue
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
    }

    fn act(&mut self, actor: PlayerId, req_id: Option<String>, action: RoomAction) -> Flow {
        let result = match action {
            RoomAction::UpdateSettings(patch) => self
                .lobby
                .update_settings(actor, patch)
                .map(|()| Effect::None),
            RoomAction::Kick(target) => self
                .lobby
                .kick(actor, target)
                .map(|()| Effect::Kicked(target)),
            RoomAction::TransferHost(target) => {
                if actor == self.lobby.host() && !self.connections.contains_key(&target) {
                    Err(LobbyActionError::InvalidTarget)
                } else {
                    self.lobby
                        .transfer_host(actor, target)
                        .map(|()| Effect::None)
                }
            }
            RoomAction::Leave => self.lobby.leave(actor).map(Effect::Left),
        };

        let effect = match result {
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
        }
        self.broadcast_state();
        Flow::Continue
    }

    fn is_current(&self, session: SessionKey) -> bool {
        self.connections
            .get(&session.player)
            .is_some_and(|connection| connection.id == session.connection)
    }

    fn close_connection(&mut self, player: PlayerId, reason: CloseReason) {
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

    fn broadcast_state(&mut self) {
        loop {
            self.version += 1;
            let server_time = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
            let stalled: Vec<PlayerId> = self
                .connections
                .iter()
                .filter_map(|(&player, connection)| {
                    let state = view::lobby_state(
                        &self.lobby,
                        player,
                        |id| self.connections.contains_key(&id),
                        self.version,
                        server_time.clone(),
                    );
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

enum Effect {
    None,
    Kicked(PlayerId),
    Left(LeaveOutcome),
}

fn action_error(req_id: Option<String>, error: &LobbyActionError) -> ServerMessage {
    let code = match error {
        LobbyActionError::NotHost => ErrorCode::NotHost,
        LobbyActionError::InvalidPhase => ErrorCode::InvalidPhase,
        LobbyActionError::InvalidTarget => ErrorCode::InvalidTarget,
        LobbyActionError::InvalidSettings(_) => ErrorCode::InvalidSettings,
    };
    ServerMessage::error(req_id, code, error.to_string())
}
