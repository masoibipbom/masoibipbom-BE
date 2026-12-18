use std::{net::SocketAddr, time::Duration};

use futures_util::{SinkExt, StreamExt};
use masoibipbom::{
    domain::lobby::{Credentials, Nickname, RoomCode},
    realtime::{RealtimeTimeouts, RoomRegistry},
};
use serde_json::{Value, json};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{self, Message, client::IntoClientRequest, http::HeaderValue},
};

pub const ORIGIN: &str = "http://localhost:5173";
pub const WAIT: Duration = Duration::from_secs(5);

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub struct TestServer {
    pub addr: SocketAddr,
    pub rooms: RoomRegistry,
}

impl TestServer {
    pub async fn start() -> Self {
        Self::with_timeouts(RealtimeTimeouts::default()).await
    }

    pub async fn with_timeouts(timeouts: RealtimeTimeouts) -> Self {
        Self::with_registry(RoomRegistry::new(timeouts)).await
    }

    pub async fn with_registry(rooms: RoomRegistry) -> Self {
        let addr = super::spawn_server(super::app_with_registry(rooms.clone())).await;
        Self { addr, rooms }
    }

    pub fn create(&self, nickname: &str) -> (RoomCode, Credentials) {
        self.rooms.create(nick(nickname)).expect("tạo phòng")
    }

    pub async fn join(&self, code: &RoomCode, nickname: &str) -> Credentials {
        self.rooms
            .join(code, nick(nickname))
            .await
            .expect("vào phòng")
    }

    pub async fn open(
        &self,
        code: &str,
        origin: Option<&str>,
    ) -> Result<Socket, tungstenite::Error> {
        let mut request = format!("ws://{}/api/v1/rooms/{code}/ws", self.addr)
            .into_client_request()
            .expect("URL hợp lệ");
        if let Some(origin) = origin {
            request.headers_mut().insert(
                "origin",
                HeaderValue::from_str(origin).expect("origin hợp lệ"),
            );
        }
        connect_async(request).await.map(|(socket, _)| socket)
    }

    pub async fn connect(&self, code: &RoomCode, credentials: &Credentials) -> (Socket, Value) {
        let mut socket = self
            .open(code.as_str(), Some(ORIGIN))
            .await
            .expect("upgrade thành công");
        send(&mut socket, auth(credentials)).await;
        let welcome = next_json(&mut socket).await;
        assert_eq!(welcome["type"], "welcome", "{welcome}");
        let state = next_json(&mut socket).await;
        assert_eq!(state["type"], "state", "{state}");
        (socket, state["data"].clone())
    }
}

pub fn nick(raw: &str) -> Nickname {
    Nickname::parse(raw).expect("nickname hợp lệ")
}

pub fn id(credentials: &Credentials) -> String {
    credentials.player_id.as_uuid().to_string()
}

pub fn auth(credentials: &Credentials) -> Value {
    json!({
        "type": "auth",
        "data": {"token": credentials.token.expose(), "protocol_version": 1}
    })
}

pub async fn send(socket: &mut Socket, value: Value) {
    send_text(socket, value.to_string()).await;
}

pub async fn send_text(socket: &mut Socket, text: String) {
    socket
        .send(Message::text(text))
        .await
        .expect("gửi được message");
}

pub async fn next_json(socket: &mut Socket) -> Value {
    loop {
        let message = timeout(WAIT, socket.next())
            .await
            .expect("không chờ quá lâu")
            .expect("kết nối còn mở")
            .expect("đọc được frame");
        match message {
            Message::Text(text) => return serde_json::from_str(text.as_str()).expect("JSON"),
            Message::Ping(_) | Message::Pong(_) => continue,
            other => panic!("frame không mong đợi: {other:?}"),
        }
    }
}

pub async fn next_of(socket: &mut Socket, kind: &str) -> Value {
    loop {
        let message = next_json(socket).await;
        if message["type"] == kind {
            return message;
        }
    }
}

pub async fn wait_state(socket: &mut Socket, accept: impl Fn(&Value) -> bool) -> Value {
    loop {
        let message = next_of(socket, "state").await;
        if accept(&message["data"]) {
            return message["data"].clone();
        }
    }
}

pub async fn expect_close(socket: &mut Socket) -> (u16, String) {
    let mut announced = None;
    loop {
        let message = timeout(WAIT, socket.next())
            .await
            .expect("không chờ quá lâu")
            .expect("server gửi close frame trước khi ngắt")
            .expect("đọc được frame");
        match message {
            Message::Text(text) => {
                let value: Value = serde_json::from_str(text.as_str()).expect("JSON");
                if value["type"] == "closing" {
                    announced = Some(value["data"].clone());
                }
            }
            Message::Close(frame) => {
                let frame = frame.expect("có mã đóng");
                let code = u16::from(frame.code);
                let reason = frame.reason.as_str().to_owned();
                assert_eq!(
                    announced,
                    Some(json!({"code": code, "reason": reason})),
                    "server phải gửi `closing` cùng mã trước close frame"
                );
                return (code, reason);
            }
            _ => {}
        }
    }
}

pub fn http_status(result: Result<Socket, tungstenite::Error>) -> u16 {
    match result {
        Err(tungstenite::Error::Http(response)) => response.status().as_u16(),
        Err(other) => panic!("lỗi không mong đợi: {other}"),
        Ok(_) => panic!("upgrade lẽ ra bị từ chối"),
    }
}
