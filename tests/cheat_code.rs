mod common;

use common::ws_client::*;
use masoibipbom::{
    domain::lobby::RoomCode,
    realtime::{RealtimeTimeouts, RoomRegistry},
};
use serde_json::{Value, json};

const NAMES: [&str; 5] = ["P0", "Phatj97", "P2", "P3", "P4"];
const CHEATER: usize = 1;

async fn table(server: &TestServer) -> (RoomCode, Vec<Socket>) {
    let (code, host) = server.create(NAMES[0]);
    let mut credentials = vec![host];
    for name in &NAMES[1..] {
        credentials.push(server.join(&code, name).await);
    }
    let mut sockets = Vec::new();
    for credentials in &credentials {
        let (socket, _) = server.connect(&code, credentials).await;
        sockets.push(socket);
    }
    (code, sockets)
}

fn pick(role: Value, req_id: &str) -> Value {
    json!({"type": "pick_role", "req_id": req_id, "data": {"role": role}})
}

async fn expect_error(socket: &mut Socket, code: &str) {
    let error = next_of(socket, "error").await;
    assert_eq!(error["data"]["code"], code, "{error}");
}

fn visible_roles(state: &Value) -> usize {
    state["players"]
        .as_array()
        .expect("mảng")
        .iter()
        .filter(|player| player["role"].is_string())
        .count()
}

#[tokio::test]
async fn cheater_picks_a_role_and_sees_everything_while_others_see_nothing() {
    let server = TestServer::with_registry(
        RoomRegistry::new(RealtimeTimeouts::default()).with_cheat_code(true),
    )
    .await;
    let (_, mut sockets) = table(&server).await;

    send(&mut sockets[2], pick(json!("seer"), "honest")).await;
    expect_error(&mut sockets[2], "invalid_target").await;

    send(&mut sockets[CHEATER], pick(json!("witch"), "not_in_deck")).await;
    expect_error(&mut sockets[CHEATER], "invalid_target").await;

    send(&mut sockets[CHEATER], pick(json!("seer"), "pick")).await;
    let ack = next_of(&mut sockets[CHEATER], "ack").await;
    assert_eq!(ack["data"]["req_id"], "pick");
    let state = wait_state(&mut sockets[CHEATER], |state| {
        state["you"]["cheat"]["picked_role"] == "seer"
    })
    .await;
    assert_eq!(state["phase"]["kind"], "lobby");

    send(&mut sockets[0], json!({"type": "start_game"})).await;
    let in_game = |state: &Value| state["phase"]["kind"] == "role_reveal";

    let cheater = wait_state(&mut sockets[CHEATER], in_game).await;
    assert_eq!(cheater["you"]["role"], "seer");
    assert_eq!(cheater["you"]["cheat"], json!({"picked_role": null}));
    assert_eq!(visible_roles(&cheater), NAMES.len());
    assert!(cheater["moderator"].is_object());

    for (index, socket) in sockets.iter_mut().enumerate() {
        if index == CHEATER {
            continue;
        }
        let state = wait_state(socket, in_game).await;
        assert_eq!(state["you"]["cheat"], Value::Null);
        assert_eq!(state["moderator"], Value::Null);
        assert_eq!(visible_roles(&state), 1, "chỉ thấy vai của mình");
        assert_ne!(state["you"]["role"], "seer");
    }

    send(&mut sockets[CHEATER], pick(Value::Null, "late")).await;
    expect_error(&mut sockets[CHEATER], "invalid_phase").await;
}

#[tokio::test]
async fn cheat_code_is_rejected_when_switched_off() {
    let server = TestServer::start().await;
    let (_, mut sockets) = table(&server).await;

    send(&mut sockets[CHEATER], pick(json!("seer"), "off")).await;
    expect_error(&mut sockets[CHEATER], "invalid_target").await;

    send(&mut sockets[0], json!({"type": "start_game"})).await;
    let state = wait_state(&mut sockets[CHEATER], |state| {
        state["phase"]["kind"] == "role_reveal"
    })
    .await;
    assert_eq!(state["you"]["cheat"], Value::Null);
    assert_eq!(state["moderator"], Value::Null);
    assert_eq!(visible_roles(&state), 1);
}
