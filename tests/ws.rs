mod common;

use std::{net::SocketAddr, time::Duration};

use futures_util::{SinkExt, StreamExt};
use masoibipbom::{
    domain::lobby::{Credentials, Nickname, RoomCode},
    realtime::{RealtimeTimeouts, RegistryError, RoomRegistry},
};
use serde_json::{Value, json};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{self, Message, client::IntoClientRequest, http::HeaderValue},
};

const ORIGIN: &str = "http://localhost:5173";
const WAIT: Duration = Duration::from_secs(5);

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

struct TestServer {
    addr: SocketAddr,
    rooms: RoomRegistry,
}

impl TestServer {
    async fn start() -> Self {
        Self::with_timeouts(RealtimeTimeouts::default()).await
    }

    async fn with_timeouts(timeouts: RealtimeTimeouts) -> Self {
        let rooms = RoomRegistry::new(timeouts);
        let addr = common::spawn_server(common::app_with_registry(rooms.clone())).await;
        Self { addr, rooms }
    }

    fn create(&self, nickname: &str) -> (RoomCode, Credentials) {
        self.rooms.create(nick(nickname)).expect("tạo phòng")
    }

    async fn join(&self, code: &RoomCode, nickname: &str) -> Credentials {
        self.rooms
            .join(code, nick(nickname))
            .await
            .expect("vào phòng")
    }

    async fn open(&self, code: &str, origin: Option<&str>) -> Result<Socket, tungstenite::Error> {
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

    async fn connect(&self, code: &RoomCode, credentials: &Credentials) -> (Socket, Value) {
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

fn nick(raw: &str) -> Nickname {
    Nickname::parse(raw).expect("nickname hợp lệ")
}

fn id(credentials: &Credentials) -> String {
    credentials.player_id.as_uuid().to_string()
}

fn auth(credentials: &Credentials) -> Value {
    json!({
        "type": "auth",
        "data": {"token": credentials.token.expose(), "protocol_version": 1}
    })
}

async fn send(socket: &mut Socket, value: Value) {
    send_text(socket, value.to_string()).await;
}

async fn send_text(socket: &mut Socket, text: String) {
    socket
        .send(Message::text(text))
        .await
        .expect("gửi được message");
}

async fn next_json(socket: &mut Socket) -> Value {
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

async fn next_of(socket: &mut Socket, kind: &str) -> Value {
    loop {
        let message = next_json(socket).await;
        if message["type"] == kind {
            return message;
        }
    }
}

async fn wait_state(socket: &mut Socket, accept: impl Fn(&Value) -> bool) -> Value {
    loop {
        let message = next_of(socket, "state").await;
        if accept(&message["data"]) {
            return message["data"].clone();
        }
    }
}

async fn expect_close(socket: &mut Socket) -> (u16, String) {
    loop {
        let message = timeout(WAIT, socket.next())
            .await
            .expect("không chờ quá lâu")
            .expect("server gửi close frame trước khi ngắt")
            .expect("đọc được frame");
        if let Message::Close(frame) = message {
            let frame = frame.expect("có mã đóng");
            return (u16::from(frame.code), frame.reason.as_str().to_owned());
        }
    }
}

fn http_status(result: Result<Socket, tungstenite::Error>) -> u16 {
    match result {
        Err(tungstenite::Error::Http(response)) => response.status().as_u16(),
        Err(other) => panic!("lỗi không mong đợi: {other}"),
        Ok(_) => panic!("upgrade lẽ ra bị từ chối"),
    }
}

#[tokio::test]
async fn upgrade_checks_origin_and_room() {
    let server = TestServer::start().await;
    let (code, _) = server.create("An");

    assert_eq!(http_status(server.open(code.as_str(), None).await), 403);
    assert_eq!(
        http_status(
            server
                .open(code.as_str(), Some("https://evil.example"))
                .await
        ),
        403
    );

    let unknown = if code.as_str() == "000000" {
        "000001"
    } else {
        "000000"
    };
    assert_eq!(http_status(server.open(unknown, Some(ORIGIN)).await), 404);
    assert_eq!(http_status(server.open("abc", Some(ORIGIN)).await), 404);
}

#[tokio::test]
async fn auth_sends_welcome_then_private_state() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");
    let guest = server.join(&code, "Bình").await;

    let mut host_socket = server
        .open(code.as_str(), Some(ORIGIN))
        .await
        .expect("upgrade");
    send(&mut host_socket, auth(&host)).await;

    let welcome = next_json(&mut host_socket).await;
    assert_eq!(
        welcome,
        json!({"type": "welcome", "data": {"protocol_version": 1, "player_id": id(&host)}})
    );

    let state = next_json(&mut host_socket).await;
    assert_eq!(state["type"], "state");
    let state = &state["data"];
    assert_eq!(state["room"]["code"], code.as_str());
    assert_eq!(state["room"]["status"], "lobby");
    assert_eq!(state["room"]["host_id"], id(&host));
    assert_eq!(state["you"]["player_id"], id(&host));
    assert_eq!(state["phase"]["kind"], "lobby");
    assert!(
        state["server_time"]
            .as_str()
            .is_some_and(|time| time.ends_with('Z'))
    );
    assert_eq!(state["players"][0]["connected"], true);
    assert_eq!(state["players"][1]["connected"], false);
    assert_eq!(state["players"][1]["nickname"], "Bình");
    let first_version = state["version"].as_u64().expect("version là số");

    let (_guest_socket, guest_state) = server.connect(&code, &guest).await;
    assert_eq!(guest_state["you"]["player_id"], id(&guest));

    let update = wait_state(&mut host_socket, |state| {
        state["players"][1]["connected"] == true
    })
    .await;
    assert!(update["version"].as_u64().expect("version") > first_version);

    let text = update.to_string() + &guest_state.to_string();
    assert!(!text.contains(host.token.expose()));
    assert!(!text.contains(guest.token.expose()));
}

#[tokio::test]
async fn wrong_token_or_protocol_version_closes_connection() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");

    let mut socket = server
        .open(code.as_str(), Some(ORIGIN))
        .await
        .expect("upgrade");
    send(
        &mut socket,
        json!({"type": "auth", "data": {"token": "sai", "protocol_version": 1}}),
    )
    .await;
    assert_eq!(expect_close(&mut socket).await.0, 4001);

    let mut socket = server
        .open(code.as_str(), Some(ORIGIN))
        .await
        .expect("upgrade");
    send(
        &mut socket,
        json!({"type": "auth", "data": {"token": host.token.expose(), "protocol_version": 2}}),
    )
    .await;
    assert_eq!(
        expect_close(&mut socket).await,
        (4005, "unsupported_protocol_version".to_owned())
    );
}

#[tokio::test]
async fn auth_must_arrive_before_deadline() {
    let server = TestServer::with_timeouts(RealtimeTimeouts {
        auth: Duration::from_millis(200),
        ..RealtimeTimeouts::default()
    })
    .await;
    let (code, _) = server.create("An");

    let mut socket = server
        .open(code.as_str(), Some(ORIGIN))
        .await
        .expect("upgrade");
    assert_eq!(
        expect_close(&mut socket).await,
        (4001, "auth_failed".to_owned())
    );
}

#[tokio::test]
async fn commands_before_auth_are_rejected() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");

    let mut socket = server
        .open(code.as_str(), Some(ORIGIN))
        .await
        .expect("upgrade");
    send(&mut socket, json!({"type": "ping"})).await;
    let error = next_json(&mut socket).await;
    assert_eq!(error["type"], "error");
    assert_eq!(error["data"]["code"], "not_authenticated");

    send(&mut socket, json!({"type": "leave", "req_id": "l-1"})).await;
    let error = next_json(&mut socket).await;
    assert_eq!(error["data"]["code"], "not_authenticated");
    assert_eq!(error["data"]["req_id"], "l-1");

    send(&mut socket, auth(&host)).await;
    assert_eq!(next_json(&mut socket).await["type"], "welcome");
}

#[tokio::test]
async fn new_connection_replaces_old_one() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");

    let (mut first, _) = server.connect(&code, &host).await;
    let (mut second, _) = server.connect(&code, &host).await;
    assert_eq!(
        expect_close(&mut first).await,
        (4003, "session_replaced".to_owned())
    );

    send(&mut second, json!({"type": "ping"})).await;
    assert_eq!(next_of(&mut second, "pong").await, json!({"type": "pong"}));
}

#[tokio::test]
async fn invalid_messages_are_rejected_without_closing() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");
    let (mut socket, _) = server.connect(&code, &host).await;

    send_text(&mut socket, "không phải json".to_owned()).await;
    assert_eq!(next_json(&mut socket).await["data"]["code"], "bad_message");

    let oversized = json!({"type": "ping", "data": {"pad": "a".repeat(5000)}});
    send(&mut socket, oversized).await;
    assert_eq!(next_json(&mut socket).await["data"]["code"], "bad_message");

    socket
        .send(Message::binary(vec![1, 2, 3]))
        .await
        .expect("gửi binary");
    assert_eq!(next_json(&mut socket).await["data"]["code"], "bad_message");

    send(&mut socket, json!({"type": "start_game", "req_id": "s-1"})).await;
    let error = next_json(&mut socket).await;
    assert_eq!(error["data"]["code"], "bad_message");
    assert_eq!(error["data"]["req_id"], "s-1");

    send(&mut socket, auth(&host)).await;
    assert_eq!(next_json(&mut socket).await["data"]["code"], "bad_message");

    send(&mut socket, json!({"type": "ping", "req_id": "p-1"})).await;
    assert_eq!(next_json(&mut socket).await, json!({"type": "pong"}));
}

#[tokio::test]
async fn burst_over_rate_limit_is_rejected_without_closing() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");
    let (mut socket, _) = server.connect(&code, &host).await;
    tokio::time::sleep(Duration::from_millis(1100)).await;

    for n in 0..15 {
        send(
            &mut socket,
            json!({"type": "ping", "req_id": format!("p-{n}")}),
        )
        .await;
    }
    let mut pongs = 0;
    let mut limited = 0;
    for _ in 0..15 {
        let message = next_json(&mut socket).await;
        match message["type"].as_str() {
            Some("pong") => pongs += 1,
            Some("error") if message["data"]["code"] == "rate_limited" => {
                assert!(message["data"]["req_id"].is_string());
                limited += 1;
            }
            _ => panic!("message không mong đợi: {message}"),
        }
    }
    assert_eq!((pongs, limited), (10, 5));

    tokio::time::sleep(Duration::from_millis(1100)).await;
    send(&mut socket, json!({"type": "ping"})).await;
    assert_eq!(next_json(&mut socket).await["type"], "pong");
}

#[tokio::test]
async fn host_updates_settings_for_everyone() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");
    let guest = server.join(&code, "Bình").await;
    let (mut host_socket, _) = server.connect(&code, &host).await;
    let (mut guest_socket, _) = server.connect(&code, &guest).await;

    send(
        &mut guest_socket,
        json!({"type": "update_settings", "req_id": "g", "data": {"vote_secs": 45}}),
    )
    .await;
    let error = next_of(&mut guest_socket, "error").await;
    assert_eq!(error["data"]["code"], "not_host");
    assert_eq!(error["data"]["req_id"], "g");

    send(
        &mut host_socket,
        json!({"type": "update_settings", "data": {"vote_secs": 5}}),
    )
    .await;
    let error = next_of(&mut host_socket, "error").await;
    assert_eq!(error["data"]["code"], "invalid_settings");

    send(
        &mut host_socket,
        json!({"type": "update_settings", "req_id": "u-1",
               "data": {"vote_secs": 45, "roles": {"cupid": true}}}),
    )
    .await;
    assert_eq!(
        next_of(&mut host_socket, "ack").await,
        json!({"type": "ack", "data": {"req_id": "u-1"}})
    );
    let state = next_json(&mut host_socket).await;
    assert_eq!(state["type"], "state");
    let settings = &state["data"]["room"]["settings"];
    assert_eq!(settings["vote_secs"], 45);
    assert_eq!(settings["roles"]["cupid"], true);
    assert_eq!(settings["roles_customized"], true);

    let guest_view = wait_state(&mut guest_socket, |state| {
        state["room"]["settings"]["vote_secs"] == 45
    })
    .await;
    assert_eq!(guest_view["room"]["settings"]["roles_customized"], true);

    send(
        &mut host_socket,
        json!({"type": "update_settings", "data": {"roles": "suggested"}}),
    )
    .await;
    let reset = wait_state(&mut host_socket, |state| {
        state["room"]["settings"]["roles_customized"] == false
    })
    .await;
    assert_eq!(reset["room"]["settings"]["roles"]["cupid"], false);
}

#[tokio::test]
async fn kicked_player_is_disconnected_and_can_rejoin_over_http() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");
    let guest = server.join(&code, "Bình").await;
    let (mut host_socket, _) = server.connect(&code, &host).await;
    let (mut guest_socket, _) = server.connect(&code, &guest).await;

    send(
        &mut guest_socket,
        json!({"type": "kick", "data": {"player_id": id(&host)}}),
    )
    .await;
    assert_eq!(
        next_of(&mut guest_socket, "error").await["data"]["code"],
        "not_host"
    );

    send(
        &mut host_socket,
        json!({"type": "kick", "data": {"player_id": id(&guest)}}),
    )
    .await;
    next_of(&mut host_socket, "ack").await;
    assert_eq!(
        expect_close(&mut guest_socket).await,
        (4002, "kicked".to_owned())
    );
    let state = wait_state(&mut host_socket, |state| {
        state["players"]
            .as_array()
            .is_some_and(|players| players.len() == 1)
    })
    .await;
    assert_eq!(state["players"][0]["id"], id(&host));

    let mut stale = server
        .open(code.as_str(), Some(ORIGIN))
        .await
        .expect("upgrade");
    send(&mut stale, auth(&guest)).await;
    assert_eq!(expect_close(&mut stale).await.0, 4001);

    server.join(&code, "Bình").await;
}

#[tokio::test]
async fn transfer_host_requires_connected_target() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");
    let guest = server.join(&code, "Bình").await;
    let (mut host_socket, _) = server.connect(&code, &host).await;

    let transfer = json!({"type": "transfer_host", "data": {"player_id": id(&guest)}});
    send(&mut host_socket, transfer.clone()).await;
    assert_eq!(
        next_of(&mut host_socket, "error").await["data"]["code"],
        "invalid_target"
    );

    let (mut guest_socket, _) = server.connect(&code, &guest).await;
    send(&mut host_socket, transfer).await;
    next_of(&mut host_socket, "ack").await;
    let state = wait_state(&mut guest_socket, |state| {
        state["room"]["host_id"] == id(&guest)
    })
    .await;
    assert_eq!(state["players"][1]["is_host"], true);

    send(
        &mut host_socket,
        json!({"type": "kick", "data": {"player_id": id(&guest)}}),
    )
    .await;
    assert_eq!(
        next_of(&mut host_socket, "error").await["data"]["code"],
        "not_host"
    );
}

#[tokio::test]
async fn leaving_passes_host_and_last_leave_closes_room() {
    let server = TestServer::start().await;
    let (code, host) = server.create("An");
    let guest = server.join(&code, "Bình").await;
    let (mut host_socket, _) = server.connect(&code, &host).await;
    let (mut guest_socket, _) = server.connect(&code, &guest).await;

    send(&mut host_socket, json!({"type": "leave", "req_id": "bye"})).await;
    assert_eq!(
        next_of(&mut host_socket, "ack").await["data"]["req_id"],
        "bye"
    );
    assert_eq!(
        expect_close(&mut host_socket).await,
        (4006, "left".to_owned())
    );

    let state = wait_state(&mut guest_socket, |state| {
        state["players"]
            .as_array()
            .is_some_and(|players| players.len() == 1)
    })
    .await;
    assert_eq!(state["room"]["host_id"], id(&guest));
    assert_eq!(state["players"][0]["seat"], 0);

    send(&mut guest_socket, json!({"type": "leave"})).await;
    assert_eq!(expect_close(&mut guest_socket).await.0, 4006);

    for _ in 0..50 {
        if server.rooms.info(&code).await == Err(RegistryError::NotFound) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("phòng trống lẽ ra bị xóa ngay");
}

#[tokio::test]
async fn silent_connection_times_out() {
    let server = TestServer::with_timeouts(RealtimeTimeouts {
        heartbeat: Duration::from_millis(300),
        ..RealtimeTimeouts::default()
    })
    .await;
    let (code, host) = server.create("An");
    let (mut socket, _) = server.connect(&code, &host).await;

    for _ in 0..4 {
        tokio::time::sleep(Duration::from_millis(150)).await;
        send(&mut socket, json!({"type": "ping"})).await;
        assert_eq!(next_of(&mut socket, "pong").await["type"], "pong");
    }

    assert_eq!(
        expect_close(&mut socket).await,
        (1000, "heartbeat_timeout".to_owned())
    );
}

#[tokio::test]
async fn idle_timer_only_runs_without_connections() {
    let server = TestServer::with_timeouts(RealtimeTimeouts {
        room_idle: Duration::from_millis(200),
        ..RealtimeTimeouts::default()
    })
    .await;
    let (code, host) = server.create("An");
    let (mut socket, _) = server.connect(&code, &host).await;

    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(server.rooms.contains(&code), "đang có người kết nối");

    socket.close(None).await.expect("đóng kết nối");
    for _ in 0..50 {
        if !server.rooms.contains(&code) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("phòng lẽ ra bị xóa sau khi hết người kết nối");
}
