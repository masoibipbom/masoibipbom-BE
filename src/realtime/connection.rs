use std::time::Duration;

use axum::extract::ws::{CloseFrame, Message, Utf8Bytes, WebSocket};
use tokio::{
    sync::mpsc,
    time::{Instant, sleep_until, timeout},
};

use crate::domain::lobby::RoomCode;

use super::{
    ConnectError, RoomRegistry, Session,
    protocol::{
        self, ClientCommand, ClientRequest, CloseReason, ErrorCode, MAX_TEXT_BYTES,
        PROTOCOL_VERSION, ServerMessage,
    },
    room::Outbound,
};

pub const MAX_FRAME_BYTES: usize = 64 * 1024;
pub const MESSAGES_PER_SECOND: u32 = 10;
const OUTBOUND_BUFFER: usize = 64;
const CLOSE_GRACE: Duration = Duration::from_secs(1);
const RATE_WINDOW: Duration = Duration::from_secs(1);

pub async fn serve(socket: WebSocket, registry: RoomRegistry, code: RoomCode) {
    let timeouts = registry.timeouts();
    let mut connection = Connection {
        socket,
        limiter: RateLimiter::new(Instant::now()),
    };

    let Some(token) = connection.await_auth(timeouts.auth).await else {
        return;
    };

    let (outbound, inbox) = mpsc::channel(OUTBOUND_BUFFER);
    match registry.connect(&code, token, outbound).await {
        Ok(session) => connection.run(&session, inbox, timeouts.heartbeat).await,
        Err(ConnectError::AuthFailed) => connection.close(CloseReason::AuthFailed).await,
        Err(ConnectError::RoomNotFound) => connection.close(CloseReason::RoomClosed).await,
    }
}

struct Connection {
    socket: WebSocket,
    limiter: RateLimiter,
}

enum Incoming {
    Request(ClientRequest),
    Handled,
    Closed,
}

impl Connection {
    async fn await_auth(&mut self, auth_timeout: Duration) -> Option<String> {
        let deadline = Instant::now() + auth_timeout;
        loop {
            let incoming = tokio::select! {
                incoming = self.socket.recv() => incoming,
                () = sleep_until(deadline) => {
                    self.close(CloseReason::AuthFailed).await;
                    return None;
                }
            };

            let request = match self.screen(incoming).await {
                Incoming::Request(request) => request,
                Incoming::Handled => continue,
                Incoming::Closed => return None,
            };

            match request.command {
                ClientCommand::Auth {
                    token,
                    protocol_version,
                } => {
                    if protocol_version != PROTOCOL_VERSION {
                        self.close(CloseReason::UnsupportedProtocolVersion).await;
                        return None;
                    }
                    return Some(token);
                }
                ClientCommand::Ping | ClientCommand::Room(_) => {
                    let message = ServerMessage::error(
                        request.req_id,
                        ErrorCode::NotAuthenticated,
                        "cần gửi `auth` trước",
                    );
                    if !self.send(&message).await {
                        return None;
                    }
                }
            }
        }
    }

    async fn run(
        &mut self,
        session: &Session,
        mut inbox: mpsc::Receiver<Outbound>,
        heartbeat_timeout: Duration,
    ) {
        let mut heartbeat_deadline = Instant::now() + heartbeat_timeout;
        loop {
            tokio::select! {
                incoming = self.socket.recv() => {
                    heartbeat_deadline = Instant::now() + heartbeat_timeout;
                    let request = match self.screen(incoming).await {
                        Incoming::Request(request) => request,
                        Incoming::Handled => continue,
                        Incoming::Closed => break,
                    };
                    let delivered = match request.command {
                        ClientCommand::Ping => self.send(&ServerMessage::Pong).await,
                        ClientCommand::Auth { .. } => {
                            let message = ServerMessage::error(
                                request.req_id,
                                ErrorCode::BadMessage,
                                "kết nối này đã xác thực",
                            );
                            self.send(&message).await
                        }
                        ClientCommand::Room(action) => {
                            if session.act(request.req_id, action).await.is_err() {
                                self.close(CloseReason::RoomClosed).await;
                                return;
                            }
                            true
                        }
                    };
                    if !delivered {
                        break;
                    }
                }
                outbound = inbox.recv() => match outbound {
                    Some(Outbound::Text(text)) => {
                        if self.socket.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    Some(Outbound::Close(reason)) => {
                        self.close(reason).await;
                        return;
                    }
                    None => {
                        self.close(CloseReason::Overloaded).await;
                        break;
                    }
                },
                () = sleep_until(heartbeat_deadline) => {
                    self.close(CloseReason::HeartbeatTimeout).await;
                    break;
                }
            }
        }
        session.disconnect().await;
    }

    async fn screen(&mut self, incoming: Option<Result<Message, axum::Error>>) -> Incoming {
        let text = match incoming {
            None | Some(Err(_)) | Some(Ok(Message::Close(_))) => return Incoming::Closed,
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => return Incoming::Handled,
            Some(Ok(Message::Binary(_))) => None,
            Some(Ok(Message::Text(text))) => Some(text),
        };

        let parsed = match &text {
            None => Err(protocol::Rejected {
                req_id: None,
                message: String::from("chỉ nhận text frame chứa JSON"),
            }),
            Some(text) if text.len() > MAX_TEXT_BYTES => Err(protocol::Rejected {
                req_id: None,
                message: format!("message tối đa {MAX_TEXT_BYTES} byte"),
            }),
            Some(text) => protocol::parse(text.as_str()),
        };

        let reply = if !self.limiter.allow(Instant::now()) {
            let req_id = parsed.ok().and_then(|request| request.req_id);
            ServerMessage::error(req_id, ErrorCode::RateLimited, "gửi quá nhanh")
        } else {
            match parsed {
                Ok(request) => return Incoming::Request(request),
                Err(rejected) => {
                    ServerMessage::error(rejected.req_id, ErrorCode::BadMessage, rejected.message)
                }
            }
        };

        if self.send(&reply).await {
            Incoming::Handled
        } else {
            Incoming::Closed
        }
    }

    async fn send(&mut self, message: &ServerMessage) -> bool {
        self.socket
            .send(Message::Text(message.to_text().into()))
            .await
            .is_ok()
    }

    async fn close(&mut self, reason: CloseReason) {
        if !self.send(&ServerMessage::closing(reason)).await {
            return;
        }
        let frame = CloseFrame {
            code: reason.code(),
            reason: Utf8Bytes::from_static(reason.reason()),
        };
        if self.socket.send(Message::Close(Some(frame))).await.is_err() {
            return;
        }
        let _ = timeout(CLOSE_GRACE, async {
            while let Some(Ok(_)) = self.socket.recv().await {}
        })
        .await;
    }
}

struct RateLimiter {
    window_start: Instant,
    count: u32,
}

impl RateLimiter {
    fn new(now: Instant) -> Self {
        Self {
            window_start: now,
            count: 0,
        }
    }

    fn allow(&mut self, now: Instant) -> bool {
        if now.duration_since(self.window_start) >= RATE_WINDOW {
            self.window_start = now;
            self.count = 0;
        }
        self.count += 1;
        self.count <= MESSAGES_PER_SECOND
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limiter_allows_ten_messages_per_window() {
        let start = Instant::now();
        let mut limiter = RateLimiter::new(start);
        for n in 0..MESSAGES_PER_SECOND {
            assert!(limiter.allow(start), "message {n}");
        }
        assert!(!limiter.allow(start + Duration::from_millis(999)));
        assert!(limiter.allow(start + RATE_WINDOW));
    }
}
