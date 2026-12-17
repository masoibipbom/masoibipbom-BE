mod common;

use std::time::Duration;

use common::ws_client::*;
use masoibipbom::{
    domain::lobby::{Credentials, RoomCode},
    realtime::RealtimeTimeouts,
};
use serde_json::{Value, json};

struct Player {
    credentials: Credentials,
    socket: Socket,
    role: String,
}

impl Player {
    fn id(&self) -> String {
        id(&self.credentials)
    }
}

async fn fast_server() -> TestServer {
    TestServer::with_timeouts(RealtimeTimeouts {
        game_second: Duration::from_millis(30),
        ..RealtimeTimeouts::default()
    })
    .await
}

fn phase_is(kind: &'static str) -> impl Fn(&Value) -> bool {
    move |state| state["phase"]["kind"] == kind
}

fn step_is(step: &'static str) -> impl Fn(&Value) -> bool {
    move |state| state["phase"]["kind"] == "night" && state["phase"]["step"] == step
}

fn find<'a>(players: &'a [Player], role: &str) -> &'a Player {
    players
        .iter()
        .find(|player| player.role == role)
        .expect("có vai này trong ván")
}

async fn play_night_step(
    players: &mut [Player],
    step: &'static str,
    choose: impl Fn(&str, &str) -> Option<Value>,
) {
    for player in players.iter_mut() {
        let state = wait_state(&mut player.socket, step_is(step)).await;
        let action = state["prompt"]["action"]
            .as_str()
            .expect("người còn sống có prompt")
            .to_owned();
        let message = choose(&player.role, &action).unwrap_or_else(|| {
            assert_eq!(action, "decoy", "{} ở bước {step}", player.role);
            json!({"type": "decoy", "data": {"target": state["prompt"]["targets"][0]}})
        });
        send(&mut player.socket, message).await;
    }
}

#[tokio::test]
async fn five_players_play_a_full_game() {
    let server = fast_server().await;
    let (code, host) = server.create("P0");
    let mut credentials = vec![host];
    for n in 1..5 {
        credentials.push(server.join(&code, &format!("P{n}")).await);
    }
    let mut players = Vec::new();
    for credentials in credentials {
        let (socket, _) = server.connect(&code, &credentials).await;
        players.push(Player {
            credentials,
            socket,
            role: String::new(),
        });
    }

    send(
        &mut players[1].socket,
        json!({"type": "start_game", "req_id": "s"}),
    )
    .await;
    assert_eq!(
        next_of(&mut players[1].socket, "error").await["data"]["code"],
        "not_host"
    );
    send(
        &mut players[0].socket,
        json!({"type": "update_settings", "req_id": "fast", "data": {"discussion_secs": 30}}),
    )
    .await;
    next_of(&mut players[0].socket, "ack").await;
    send(&mut players[0].socket, json!({"type": "start_game"})).await;
    next_of(&mut players[0].socket, "ack").await;

    for (index, player) in players.iter_mut().enumerate() {
        let state = wait_state(&mut player.socket, phase_is("role_reveal")).await;
        assert_eq!(state["room"]["status"], "in_game");
        assert_eq!(state["prompt"]["action"], "ready");
        player.role = state["you"]["role"].as_str().expect("có vai").to_owned();
        for (other, seen) in state["players"]
            .as_array()
            .expect("mảng")
            .iter()
            .enumerate()
        {
            if other == index {
                assert_eq!(seen["role"], player.role.as_str());
            } else {
                assert_eq!(seen["role"], Value::Null, "lộ vai người khác");
            }
        }
    }
    let mut roles: Vec<&str> = players.iter().map(|player| player.role.as_str()).collect();
    roles.sort_unstable();
    assert_eq!(roles, ["guard", "seer", "villager", "villager", "werewolf"]);

    send(
        &mut players[0].socket,
        json!({"type": "vote", "data": {"target": null}}),
    )
    .await;
    assert_eq!(
        next_of(&mut players[0].socket, "error").await["data"]["code"],
        "invalid_phase"
    );

    for player in &mut players {
        send(&mut player.socket, json!({"type": "ready"})).await;
    }
    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "night_falls"
        );
        let state = wait_state(&mut player.socket, step_is("guard")).await;
        assert!(state["phase"]["cutscene_until"].is_string());
        assert_eq!(state["phase"]["night"], 1);
    }

    let host_id = players[0].id();
    let seer_id = find(&players, "seer").id();
    let wolf_id = find(&players, "werewolf").id();
    let victim = players
        .iter()
        .find(|player| player.role == "villager")
        .expect("có Dân")
        .id();

    play_night_step(&mut players, "guard", |role, action| {
        (role == "guard").then(|| {
            assert_eq!(action, "guard_protect");
            json!({"type": "guard_protect", "data": {"target": seer_id}})
        })
    })
    .await;
    play_night_step(&mut players, "wolves", |role, action| {
        (role == "werewolf").then(|| {
            assert_eq!(action, "wolf_choose");
            json!({"type": "wolf_choose", "data": {"target": victim}})
        })
    })
    .await;
    play_night_step(&mut players, "seer", |role, action| {
        (role == "seer").then(|| {
            assert_eq!(action, "seer_check");
            json!({"type": "seer_check", "data": {"target": wolf_id}})
        })
    })
    .await;

    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "dawn_deaths"
        );
        let state = wait_state(&mut player.socket, phase_is("dawn")).await;
        assert_eq!(state["phase"]["last_deaths"], json!([victim]));
        assert_eq!(state["phase"]["suspects"], json!([host_id]));
        if player.role == "seer" {
            assert_eq!(
                state["you"]["knowledge"]["seer_results"],
                json!([{"target": wolf_id, "alignment": "evil"}])
            );
        } else {
            assert_eq!(state["you"]["knowledge"]["seer_results"], json!([]));
        }
        let dead = state["players"]
            .as_array()
            .expect("mảng")
            .iter()
            .find(|seen| seen["id"] == victim.as_str())
            .expect("có người chết");
        assert_eq!(dead["alive"], false);
        assert_eq!(
            dead["role"],
            if player.id() == victim {
                json!("villager")
            } else {
                Value::Null
            }
        );
    }

    let chat = json!({"type": "chat", "data": {"phrase": "crying"}});
    let dead = players
        .iter()
        .position(|player| player.id() == victim)
        .expect("có người chết");
    expect_error(&mut players[dead].socket, chat.clone(), "not_your_turn").await;
    let speaker = (dead + 1) % players.len();
    expect_ack(&mut players[speaker].socket, chat).await;
    let speaker_id = players[speaker].id();
    assert_eq!(
        next_of(&mut players[dead].socket, "chat").await["data"],
        json!({"player_id": speaker_id, "phrase": "crying"})
    );

    let reconnecting = players
        .iter()
        .position(|player| player.role == "villager" && player.id() != victim)
        .expect("còn một Dân sống");
    let (socket, state) = server
        .connect(&code, &players[reconnecting].credentials)
        .await;
    players[reconnecting].socket = socket;
    assert_eq!(state["you"]["role"], "villager");

    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("vote")).await;
        let alive = player.id() != victim;
        assert_eq!(state["prompt"].is_object(), alive, "{}", player.role);
    }
    for player in &mut players {
        if player.id() == victim {
            continue;
        }
        let target = if player.role == "werewolf" {
            &seer_id
        } else {
            &wolf_id
        };
        send(
            &mut player.socket,
            json!({"type": "vote", "data": {"target": target}}),
        )
        .await;
    }
    let host_votes = wait_state(&mut players[0].socket, |state| {
        state["phase"]["votes"]
            .as_object()
            .is_some_and(|votes| votes.len() == 4)
    })
    .await;
    assert_eq!(host_votes["phase"]["votes"][&wolf_id], json!(seer_id));

    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "lynch"
        );
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "win_village"
        );
        let film = next_of(&mut player.socket, "film").await;
        let entries = film["data"]["entries"].as_array().expect("mảng");
        let kinds: Vec<_> = entries.iter().map(|entry| &entry["kind"]).collect();
        assert_eq!(kinds, ["night", "chat", "vote"]);
        assert_eq!(
            entries[0]["deaths"],
            json!([{"player": victim, "cause": "bitten"}])
        );
        assert_eq!(entries[1]["at_night"], false);
        assert_eq!(entries[2]["lynched"], wolf_id.as_str());
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        assert_eq!(state["room"]["status"], "game_over");
        assert_eq!(state["phase"]["result"]["winner"], "village");
        assert_eq!(
            state["phase"]["result"]["winners"]
                .as_array()
                .expect("mảng")
                .len(),
            4
        );
        assert!(
            state["players"]
                .as_array()
                .expect("mảng")
                .iter()
                .all(|seen| seen["role"].is_string()),
            "hết ván thì thấy hết vai"
        );
        assert_eq!(state["phase"]["deadline_at"], Value::Null);
    }

    send(&mut players[0].socket, json!({"type": "return_to_lobby"})).await;
    let state = wait_state(&mut players[0].socket, phase_is("lobby")).await;
    assert_eq!(state["room"]["status"], "lobby");
    assert_eq!(state["you"]["role"], Value::Null);
}

#[tokio::test]
async fn start_game_reports_missing_players() {
    let server = fast_server().await;
    let (code, host) = server.create("An");
    server.join(&code, "Bình").await;
    let (mut socket, _) = server.connect(&code, &host).await;

    send(&mut socket, json!({"type": "start_game", "req_id": "s"})).await;
    let error = next_of(&mut socket, "error").await;
    assert_eq!(error["data"]["code"], "not_enough_players");
    assert_eq!(error["data"]["req_id"], "s");

    send(&mut socket, json!({"type": "ready"})).await;
    assert_eq!(
        next_of(&mut socket, "error").await["data"]["code"],
        "invalid_phase"
    );
}

#[tokio::test]
async fn unanswered_steps_advance_when_time_runs_out() {
    let server = fast_server().await;
    let (code, host) = server.create("P0");
    for n in 1..5 {
        server.join(&code, &format!("P{n}")).await;
    }
    let (mut socket, _) = server.connect(&code, &host).await;
    send(&mut socket, json!({"type": "start_game"})).await;

    let state = wait_state(&mut socket, phase_is("role_reveal")).await;
    assert_eq!(
        state["room"]["paused"]["disconnected"]
            .as_array()
            .expect("có người rớt mạng")
            .len(),
        4
    );
    send(&mut socket, json!({"type": "mod_resume"})).await;
    next_of(&mut socket, "ack").await;

    assert_eq!(
        next_of(&mut socket, "cutscene").await["data"]["id"],
        "night_falls"
    );
    let state = wait_state(&mut socket, phase_is("night")).await;
    assert_eq!(state["phase"]["step"], "guard");
    assert_eq!(
        next_of(&mut socket, "cutscene").await["data"]["id"],
        "dawn_no_death"
    );
    wait_state(&mut socket, phase_is("discussion")).await;
}

async fn five_connected(server: &TestServer) -> (RoomCode, Vec<Player>) {
    let (code, host) = server.create("P0");
    let mut credentials = vec![host];
    for n in 1..5 {
        credentials.push(server.join(&code, &format!("P{n}")).await);
    }
    let mut players = Vec::new();
    for credentials in credentials {
        let (socket, _) = server.connect(&code, &credentials).await;
        players.push(Player {
            credentials,
            socket,
            role: String::new(),
        });
    }
    (code, players)
}

async fn start(players: &mut [Player]) {
    send(&mut players[0].socket, json!({"type": "start_game"})).await;
    for player in players.iter_mut() {
        wait_state(&mut player.socket, phase_is("role_reveal")).await;
    }
}

async fn request(socket: &mut Socket, message: Value) -> Value {
    send(socket, message).await;
    loop {
        let reply = next_json(socket).await;
        if reply["type"] == "ack" || reply["type"] == "error" {
            return reply;
        }
    }
}

async fn expect_error(socket: &mut Socket, message: Value, code: &str) {
    let reply = request(socket, message.clone()).await;
    assert_eq!(reply["type"], "error", "{message} → {reply}");
    assert_eq!(reply["data"]["code"], code, "{message} → {reply}");
}

async fn expect_ack(socket: &mut Socket, message: Value) {
    let reply = request(socket, message.clone()).await;
    assert_eq!(reply["type"], "ack", "{message} → {reply}");
}

fn paused(state: &Value) -> bool {
    !state["room"]["paused"].is_null()
}

fn running(state: &Value) -> bool {
    state["room"]["paused"].is_null()
}

fn remaining_ms(state: &Value) -> i64 {
    let at = |field: &Value| {
        chrono::DateTime::parse_from_rfc3339(field.as_str().expect("có mốc giờ")).expect("ISO 8601")
    };
    (at(&state["phase"]["deadline_at"]) - at(&state["server_time"])).num_milliseconds()
}

#[tokio::test]
async fn disconnect_pauses_until_the_player_returns() {
    let server = fast_server().await;
    let (code, mut players) = five_connected(&server).await;
    start(&mut players).await;

    let gone = players.remove(3);
    drop(gone.socket);
    let state = wait_state(&mut players[0].socket, paused).await;
    assert_eq!(
        state["room"]["paused"],
        json!({"disconnected": [id(&gone.credentials)], "resume_votes": [], "by_moderator": false})
    );
    assert!(state["phase"]["deadline_at"].is_string());

    expect_error(
        &mut players[1].socket,
        json!({"type": "ready"}),
        "game_paused",
    )
    .await;

    let (_socket, state) = server.connect(&code, &gone.credentials).await;
    assert!(running(&state), "{state}");
    wait_state(&mut players[0].socket, running).await;
}

#[tokio::test]
async fn host_resume_and_resume_vote_restart_the_clock() {
    let server = fast_server().await;
    let (_code, mut players) = five_connected(&server).await;
    start(&mut players).await;

    let dropped = players.remove(2);
    drop(dropped.socket);
    wait_state(&mut players[0].socket, paused).await;
    expect_error(
        &mut players[1].socket,
        json!({"type": "vote_resume"}),
        "invalid_phase",
    )
    .await;
    expect_ack(&mut players[0].socket, json!({"type": "mod_resume"})).await;
    wait_state(&mut players[0].socket, running).await;
    expect_error(
        &mut players[0].socket,
        json!({"type": "mod_resume"}),
        "invalid_phase",
    )
    .await;

    let host = players.remove(0);
    drop(host.socket);
    let state = wait_state(&mut players[0].socket, paused).await;
    let mut disconnected: Vec<String> = state["room"]["paused"]["disconnected"]
        .as_array()
        .expect("mảng")
        .iter()
        .map(|id| id.as_str().expect("chuỗi").to_owned())
        .collect();
    disconnected.sort();
    let mut expected = vec![id(&host.credentials), id(&dropped.credentials)];
    expected.sort();
    assert_eq!(disconnected, expected);

    expect_ack(&mut players[0].socket, json!({"type": "vote_resume"})).await;
    let state = wait_state(&mut players[0].socket, |state| {
        state["room"]["paused"]["resume_votes"]
            .as_array()
            .is_some_and(|votes| !votes.is_empty())
    })
    .await;
    assert_eq!(
        state["room"]["paused"]["resume_votes"],
        json!([players[0].id()])
    );
    expect_ack(&mut players[1].socket, json!({"type": "vote_resume"})).await;
    wait_state(&mut players[0].socket, running).await;
}

#[tokio::test]
async fn auto_mode_limits_host_and_end_game_has_no_winner() {
    let server = fast_server().await;
    let (_code, mut players) = five_connected(&server).await;
    start(&mut players).await;

    expect_error(
        &mut players[1].socket,
        json!({"type": "mod_skip"}),
        "not_host",
    )
    .await;
    expect_error(
        &mut players[1].socket,
        json!({"type": "end_game"}),
        "not_host",
    )
    .await;
    expect_error(
        &mut players[0].socket,
        json!({"type": "mod_skip"}),
        "invalid_phase",
    )
    .await;
    expect_error(
        &mut players[0].socket,
        json!({"type": "mod_extend", "data": {"seconds": 10}}),
        "invalid_phase",
    )
    .await;
    expect_error(
        &mut players[0].socket,
        json!({"type": "mod_pause"}),
        "not_host",
    )
    .await;
    expect_error(
        &mut players[0].socket,
        json!({"type": "mod_extend", "data": {"seconds": 301}}),
        "bad_message",
    )
    .await;

    expect_ack(&mut players[0].socket, json!({"type": "end_game"})).await;
    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "no_winner"
        );
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        assert_eq!(state["room"]["status"], "game_over");
        assert_eq!(
            state["phase"]["result"],
            json!({"winner": null, "winners": []})
        );
    }
    expect_error(
        &mut players[0].socket,
        json!({"type": "end_game"}),
        "invalid_phase",
    )
    .await;
}

#[tokio::test]
async fn playing_host_can_pause_extend_and_skip() {
    let server = fast_server().await;
    let (_code, mut players) = five_connected(&server).await;
    expect_ack(
        &mut players[0].socket,
        json!({"type": "update_settings", "data": {"moderator_mode": "host_plays"}}),
    )
    .await;
    start(&mut players).await;

    expect_ack(&mut players[0].socket, json!({"type": "mod_pause"})).await;
    let before = wait_state(&mut players[0].socket, paused).await;
    assert_eq!(
        before["room"]["paused"],
        json!({"disconnected": [], "resume_votes": [], "by_moderator": true})
    );
    expect_error(
        &mut players[1].socket,
        json!({"type": "ready"}),
        "game_paused",
    )
    .await;
    expect_error(
        &mut players[0].socket,
        json!({"type": "mod_skip"}),
        "game_paused",
    )
    .await;
    expect_error(
        &mut players[0].socket,
        json!({"type": "mod_pause"}),
        "invalid_phase",
    )
    .await;

    expect_ack(
        &mut players[0].socket,
        json!({"type": "mod_extend", "data": {"seconds": 60}}),
    )
    .await;
    let after = wait_state(&mut players[0].socket, paused).await;
    let added = remaining_ms(&after) - remaining_ms(&before);
    assert!((1795..=1805).contains(&added), "cộng thêm {added} ms");

    expect_ack(&mut players[0].socket, json!({"type": "mod_resume"})).await;
    wait_state(&mut players[0].socket, running).await;
    expect_ack(&mut players[0].socket, json!({"type": "mod_skip"})).await;
    assert_eq!(
        next_of(&mut players[0].socket, "cutscene").await["data"]["id"],
        "night_falls"
    );
}

#[tokio::test]
async fn living_players_chat_at_night_but_spectator_waits_for_game_over() {
    let server = fast_server().await;
    let (code, mut players) = five_connected(&server).await;
    let sixth = server.join(&code, "P5").await;
    let (socket, _) = server.connect(&code, &sixth).await;
    players.push(Player {
        credentials: sixth,
        socket,
        role: String::new(),
    });
    expect_ack(
        &mut players[0].socket,
        json!({"type": "update_settings", "data": {"moderator_mode": "host_spectates"}}),
    )
    .await;
    start(&mut players).await;

    let chat = |phrase: &str| json!({"type": "chat", "data": {"phrase": phrase}});
    expect_error(&mut players[0].socket, chat("hurry_up"), "not_your_turn").await;
    expect_ack(&mut players[0].socket, json!({"type": "mod_skip"})).await;
    wait_state(&mut players[1].socket, phase_is("night")).await;
    expect_ack(&mut players[0].socket, json!({"type": "mod_pause"})).await;
    expect_ack(&mut players[1].socket, chat("suspicious")).await;
    let speaker = players[1].id();
    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "chat").await["data"],
            json!({"player_id": speaker, "phrase": "suspicious"})
        );
    }

    expect_ack(&mut players[0].socket, json!({"type": "end_game"})).await;
    for player in &mut players {
        let film = next_of(&mut player.socket, "film").await;
        assert_eq!(film["data"]["players"].as_array().map(Vec::len), Some(5));
        assert_eq!(film["data"]["players"][0]["seat"], 1);
        assert_eq!(
            film["data"]["entries"],
            json!([{"kind": "chat", "player": speaker, "phrase": "suspicious", "at_night": true}])
        );
    }
    expect_ack(&mut players[0].socket, chat("laughing")).await;

    let (mut again, _) = server.connect(&code, &players[2].credentials).await;
    let film = next_of(&mut again, "film").await;
    assert_eq!(
        film["data"]["entries"].as_array().map(Vec::len),
        Some(1),
        "chat sau khi hết ván không vào phim"
    );
}

#[tokio::test]
async fn lynched_fool_wins_alone() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    expect_ack(
        &mut players[0].socket,
        json!({"type": "update_settings", "data": {
            "discussion_secs": 30,
            "roles": {"guard": false, "fool": true}
        }}),
    )
    .await;
    send(&mut players[0].socket, json!({"type": "start_game"})).await;
    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("role_reveal")).await;
        player.role = state["you"]["role"].as_str().expect("có vai").to_owned();
    }
    let fool_id = find(&players, "fool").id();
    for player in &mut players {
        send(&mut player.socket, json!({"type": "ready"})).await;
    }

    for player in &mut players {
        wait_state(&mut player.socket, phase_is("vote")).await;
        if player.role != "fool" {
            send(
                &mut player.socket,
                json!({"type": "vote", "data": {"target": fool_id}}),
            )
            .await;
        }
    }

    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "lynch"
        );
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "win_fool"
        );
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        assert_eq!(
            state["phase"]["result"],
            json!({"winner": "fool", "winners": [fool_id]})
        );
    }
}

async fn start_with_roles(players: &mut [Player], roles: Value) -> Vec<Value> {
    expect_ack(
        &mut players[0].socket,
        json!({"type": "update_settings", "data": {"discussion_secs": 30, "roles": roles}}),
    )
    .await;
    send(&mut players[0].socket, json!({"type": "start_game"})).await;
    let mut states = Vec::new();
    for player in players.iter_mut() {
        let state = wait_state(&mut player.socket, phase_is("role_reveal")).await;
        player.role = state["you"]["role"].as_str().expect("có vai").to_owned();
        states.push(state);
    }
    for player in players.iter_mut() {
        send(&mut player.socket, json!({"type": "ready"})).await;
    }
    states
}

fn seat_of(players: &[Player], role: &str) -> usize {
    players
        .iter()
        .position(|player| player.role == role)
        .expect("có vai này trong ván")
}

#[tokio::test]
async fn elder_survives_the_first_bite_then_lynching_the_elder_strips_powers() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    start_with_roles(&mut players, json!({"guard": false, "elder": true})).await;
    let elder_id = find(&players, "elder").id();
    let wolf_id = find(&players, "werewolf").id();

    play_night_step(&mut players, "wolves", |role, _| {
        (role == "werewolf").then(|| json!({"type": "wolf_choose", "data": {"target": elder_id}}))
    })
    .await;
    play_night_step(&mut players, "seer", |role, _| {
        (role == "seer").then(|| json!({"type": "seer_check", "data": {"target": wolf_id}}))
    })
    .await;

    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "dawn_no_death"
        );
        let state = wait_state(&mut player.socket, phase_is("discussion")).await;
        assert_eq!(state["phase"]["last_deaths"], json!([]));
        let expected = if player.role == "elder" {
            json!(true)
        } else {
            Value::Null
        };
        assert_eq!(state["you"]["knowledge"]["elder_bitten"], expected);
        assert_eq!(state["phase"]["powers_lost"], false);
    }

    for player in &mut players {
        wait_state(&mut player.socket, phase_is("vote")).await;
        if player.role != "elder" {
            send(
                &mut player.socket,
                json!({"type": "vote", "data": {"target": elder_id}}),
            )
            .await;
        }
    }

    let elder_seat = seat_of(&players, "elder");
    for player in &mut players {
        let state = wait_state(&mut player.socket, |state| {
            state["phase"]["powers_lost"] == true
        })
        .await;
        assert_eq!(state["phase"]["last_deaths"], json!([elder_id]));
        if player.role != "elder" {
            assert_eq!(
                state["players"][elder_seat]["role"],
                Value::Null,
                "phòng tắt lộ vai thì vẫn không lộ vai"
            );
        }
    }

    let seer = players
        .iter_mut()
        .find(|player| player.role == "seer")
        .expect("có Tiên tri");
    let state = wait_state(&mut seer.socket, step_is("seer")).await;
    assert_eq!(state["phase"]["night"], 2);
    assert_eq!(state["prompt"]["action"], "decoy");
    assert_eq!(
        state["you"]["knowledge"]["seer_results"],
        json!([{"target": wolf_id, "alignment": "evil"}]),
        "kết quả soi cũ vẫn xem được"
    );
}

#[tokio::test]
async fn traitor_knows_the_pack_and_the_bear_growls_only_beside_a_wolf() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    let states = start_with_roles(
        &mut players,
        json!({"guard": false, "traitor": true, "bear_tamer": true}),
    )
    .await;
    let wolf_id = find(&players, "werewolf").id();
    for (player, state) in players.iter().zip(&states) {
        let expected = match player.role.as_str() {
            "traitor" => json!([wolf_id]),
            _ => json!([]),
        };
        assert_eq!(
            state["you"]["knowledge"]["wolf_team"], expected,
            "{}",
            player.role
        );
    }

    let (bear, wolf) = (
        seat_of(&players, "bear_tamer"),
        seat_of(&players, "werewolf"),
    );
    let count = players.len();
    let adjacent = (bear + 1) % count == wolf || (wolf + 1) % count == bear;
    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("discussion")).await;
        assert_eq!(state["phase"]["last_deaths"], json!([]));
        assert_eq!(state["phase"]["bear_growl"], adjacent);
    }
}

#[tokio::test]
async fn piper_charms_the_village_and_wins_alone() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    start_with_roles(&mut players, json!({"guard": false, "piper": true})).await;
    let piper_id = find(&players, "piper").id();
    let wolf_id = find(&players, "werewolf").id();
    let seer_id = find(&players, "seer").id();
    let villagers: Vec<String> = players
        .iter()
        .filter(|player| player.role == "villager")
        .map(Player::id)
        .collect();
    let (victim, survivor) = (&villagers[0], &villagers[1]);

    play_night_step(&mut players, "wolves", |role, _| {
        (role == "werewolf").then(|| json!({"type": "wolf_choose", "data": {"target": victim}}))
    })
    .await;
    play_night_step(&mut players, "seer", |role, _| {
        (role == "seer").then(|| json!({"type": "seer_check", "data": {"target": piper_id}}))
    })
    .await;
    play_night_step(&mut players, "piper", |role, action| {
        (role == "piper").then(|| {
            assert_eq!(action, "piper_charm");
            json!({"type": "piper_charm", "data": {"targets": [wolf_id, seer_id]}})
        })
    })
    .await;

    let mut charmed: Vec<(usize, &String)> = vec![
        (seat_of(&players, "werewolf"), &wolf_id),
        (seat_of(&players, "seer"), &seer_id),
    ];
    charmed.sort();
    let charmed: Vec<&String> = charmed.into_iter().map(|(_, id)| id).collect();
    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("dawn")).await;
        assert_eq!(state["phase"]["last_deaths"], json!([victim]));
        let expected = match player.role.as_str() {
            "villager" => json!([]),
            _ => json!(charmed),
        };
        assert_eq!(
            state["you"]["knowledge"]["charmed"], expected,
            "{}",
            player.role
        );
    }
    players.retain(|player| player.id() != *victim);

    play_night_step(&mut players, "wolves", |role, _| {
        (role == "werewolf").then(|| json!({"type": "wolf_choose", "data": {"target": seer_id}}))
    })
    .await;
    play_night_step(&mut players, "seer", |role, _| {
        (role == "seer").then(|| json!({"type": "seer_check", "data": {"target": wolf_id}}))
    })
    .await;
    let piper = seat_of(&players, "piper");
    let state = wait_state(&mut players[piper].socket, step_is("piper")).await;
    assert_eq!(state["prompt"]["charm_count"], 1);
    expect_error(
        &mut players[piper].socket,
        json!({"type": "piper_charm", "data": {"targets": [wolf_id]}}),
        "invalid_target",
    )
    .await;
    expect_ack(
        &mut players[piper].socket,
        json!({"type": "piper_charm", "data": {"targets": [survivor]}}),
    )
    .await;

    for player in &mut players {
        loop {
            let cutscene = next_of(&mut player.socket, "cutscene").await;
            if cutscene["data"]["id"] == "win_piper" {
                break;
            }
        }
        let film = next_of(&mut player.socket, "film").await;
        let nights: Vec<&Value> = film["data"]["entries"]
            .as_array()
            .expect("mảng")
            .iter()
            .filter(|entry| entry["kind"] == "night")
            .map(|entry| &entry["charmed"])
            .collect();
        assert_eq!(nights, [&json!(charmed), &json!([survivor])]);
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        assert_eq!(
            state["phase"]["result"],
            json!({"winner": "piper", "winners": [piper_id]})
        );
    }
}

#[tokio::test]
async fn detective_learns_whether_two_players_share_a_side() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    start_with_roles(&mut players, json!({"guard": false, "detective": true})).await;
    let wolf_id = find(&players, "werewolf").id();
    let seer_id = find(&players, "seer").id();
    let detective_id = find(&players, "detective").id();

    play_night_step(&mut players, "wolves", |role, _| {
        (role == "werewolf").then(|| json!({"type": "wolf_choose", "data": {"target": seer_id}}))
    })
    .await;
    play_night_step(&mut players, "seer", |role, _| {
        (role == "seer").then(|| json!({"type": "seer_check", "data": {"target": detective_id}}))
    })
    .await;

    let expected = json!([{"targets": [wolf_id, seer_id], "same_side": false}]);
    for player in &mut players {
        let state = wait_state(&mut player.socket, step_is("detective")).await;
        if player.role != "detective" {
            assert_eq!(state["prompt"]["action"], "decoy", "{}", player.role);
            send(
                &mut player.socket,
                json!({"type": "decoy", "data": {"target": state["prompt"]["targets"][0]}}),
            )
            .await;
            continue;
        }
        assert_eq!(state["prompt"]["action"], "detective_check");
        expect_error(
            &mut player.socket,
            json!({"type": "detective_check", "data": {"targets": [wolf_id]}}),
            "bad_message",
        )
        .await;
        expect_error(
            &mut player.socket,
            json!({"type": "detective_check", "data": {"targets": [wolf_id, wolf_id]}}),
            "invalid_target",
        )
        .await;
        expect_error(
            &mut player.socket,
            json!({"type": "detective_check", "data": {"targets": [wolf_id, detective_id]}}),
            "invalid_target",
        )
        .await;
        expect_ack(
            &mut player.socket,
            json!({"type": "detective_check", "data": {"targets": [wolf_id, seer_id]}}),
        )
        .await;
        let state = wait_state(&mut player.socket, |state| {
            state["you"]["knowledge"]["detective_results"] != json!([])
        })
        .await;
        assert_eq!(state["you"]["knowledge"]["detective_results"], expected);
    }

    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("dawn")).await;
        assert_eq!(state["phase"]["last_deaths"], json!([seer_id]));
        let seen = &state["you"]["knowledge"]["detective_results"];
        if player.role == "detective" {
            assert_eq!(seen, &expected);
        } else {
            assert_eq!(seen, &json!([]), "{}", player.role);
        }
    }
}

#[tokio::test]
async fn trap_set_last_night_kills_the_wolf_and_only_its_owner_is_told() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    start_with_roles(
        &mut players,
        json!({"guard": false, "seer": false, "beast_hunter": true}),
    )
    .await;
    let wolf_id = find(&players, "werewolf").id();
    let trapper_id = find(&players, "beast_hunter").id();
    let villagers: Vec<String> = players
        .iter()
        .filter(|player| player.role == "villager")
        .map(Player::id)
        .collect();
    let (victim, prey) = (&villagers[0], &villagers[1]);

    play_night_step(&mut players, "beast_hunter", |role, action| {
        (role == "beast_hunter").then(|| {
            assert_eq!(action, "beast_hunter_trap");
            json!({"type": "beast_hunter_trap", "data": {"target": prey}})
        })
    })
    .await;
    play_night_step(&mut players, "wolves", |role, _| {
        (role == "werewolf").then(|| json!({"type": "wolf_choose", "data": {"target": victim}}))
    })
    .await;
    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("dawn")).await;
        assert_eq!(state["phase"]["last_deaths"], json!([victim]));
        let expected = if player.role == "beast_hunter" {
            json!(prey)
        } else {
            Value::Null
        };
        assert_eq!(state["you"]["knowledge"]["trap_target"], expected);
    }
    players.retain(|player| player.id() != *victim);

    let trapper = seat_of(&players, "beast_hunter");
    wait_state(&mut players[trapper].socket, step_is("beast_hunter")).await;
    expect_error(
        &mut players[trapper].socket,
        json!({"type": "beast_hunter_trap", "data": {"target": prey}}),
        "invalid_target",
    )
    .await;
    expect_ack(
        &mut players[trapper].socket,
        json!({"type": "beast_hunter_trap", "data": {"target": trapper_id}}),
    )
    .await;
    play_night_step(&mut players, "wolves", |role, _| {
        (role == "werewolf").then(|| json!({"type": "wolf_choose", "data": {"target": prey}}))
    })
    .await;
    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("dawn")).await;
        assert_eq!(state["phase"]["last_deaths"], json!([wolf_id]));
        let expected = if player.role == "beast_hunter" {
            json!("killed_wolf")
        } else {
            Value::Null
        };
        assert_eq!(state["you"]["knowledge"]["trap_outcome"], expected);

        let film = next_of(&mut player.socket, "film").await;
        let night = film["data"]["entries"]
            .as_array()
            .expect("mảng")
            .iter()
            .find(|entry| entry["night"] == 2)
            .expect("có đêm 2");
        assert_eq!(night["trapped_wolf"], wolf_id.as_str());
        assert_eq!(
            night["deaths"],
            json!([{"player": wolf_id, "cause": "trapped"}])
        );
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        assert_eq!(state["phase"]["result"]["winner"], "village");
    }
}

#[tokio::test]
async fn bitten_hunter_drags_tonights_target_without_a_shooting_phase() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    start_with_roles(
        &mut players,
        json!({"guard": false, "seer": false, "hunter": true}),
    )
    .await;
    let wolf_id = find(&players, "werewolf").id();
    let hunter_id = find(&players, "hunter").id();

    play_night_step(&mut players, "hunter", |role, action| {
        (role == "hunter").then(|| {
            assert_eq!(action, "hunter_aim");
            json!({"type": "hunter_aim", "data": {"target": wolf_id}})
        })
    })
    .await;
    play_night_step(&mut players, "wolves", |role, _| {
        (role == "werewolf").then(|| json!({"type": "wolf_choose", "data": {"target": hunter_id}}))
    })
    .await;
    for player in &mut players {
        loop {
            let cutscene = next_of(&mut player.socket, "cutscene").await;
            let id = cutscene["data"]["id"].as_str().expect("chuỗi").to_owned();
            assert_ne!(id, "hunter_shot", "ban đêm không lộ ai kéo ai");
            if id == "win_village" {
                break;
            }
        }
        let film = next_of(&mut player.socket, "film").await;
        let night = &film["data"]["entries"][0];
        assert_eq!(night["hunter_target"], wolf_id.as_str());
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        let mut dead: Vec<&str> = state["phase"]["last_deaths"]
            .as_array()
            .expect("mảng")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let mut expected = [hunter_id.as_str(), wolf_id.as_str()];
        dead.sort_unstable();
        expected.sort_unstable();
        assert_eq!(dead, expected);
    }
}

#[tokio::test]
async fn headhunter_wins_alone_when_the_village_lynches_the_target() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    let states = start_with_roles(
        &mut players,
        json!({"guard": false, "seer": false, "headhunter": true}),
    )
    .await;
    let headhunter_id = find(&players, "headhunter").id();
    let seat = seat_of(&players, "headhunter");
    let contract = &states[seat]["you"]["knowledge"]["headhunter"];
    assert_eq!(contract["joined_village"], false);
    let target = contract["target"].as_str().expect("có mục tiêu").to_owned();
    let target_role = players
        .iter()
        .find(|player| player.id() == target)
        .map(|player| player.role.as_str());
    assert_eq!(target_role, Some("villager"));
    for (index, state) in states.iter().enumerate() {
        if index != seat {
            assert_eq!(state["you"]["knowledge"]["headhunter"], Value::Null);
        }
    }

    for player in &mut players {
        wait_state(&mut player.socket, phase_is("vote")).await;
        if player.id() != target {
            send(
                &mut player.socket,
                json!({"type": "vote", "data": {"target": target}}),
            )
            .await;
        }
    }

    for player in &mut players {
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "lynch"
        );
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "win_headhunter"
        );
        let film = next_of(&mut player.socket, "film").await;
        assert_eq!(
            film["data"]["entries"][0],
            json!({"kind": "headhunter_target", "target": target})
        );
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        assert_eq!(
            state["phase"]["result"],
            json!({"winner": "headhunter", "winners": [headhunter_id]})
        );
    }
}

#[tokio::test]
async fn hexed_villager_looks_evil_the_next_night_and_nobody_else_notices() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    start_with_roles(&mut players, json!({"guard": false, "wolf_shaman": true})).await;
    let shaman_id = find(&players, "wolf_shaman").id();
    let villagers: Vec<String> = players
        .iter()
        .filter(|player| player.role == "villager")
        .map(Player::id)
        .collect();
    let (framed, first, second) = (&villagers[0], &villagers[1], &villagers[2]);

    play_night_step(&mut players, "wolves", |role, action| {
        (role == "wolf_shaman").then(|| {
            assert_eq!(action, "wolf_choose");
            json!({"type": "wolf_choose", "data": {"target": first}})
        })
    })
    .await;
    play_night_step(&mut players, "seer", |role, _| {
        (role == "seer").then(|| json!({"type": "seer_check", "data": {"target": framed}}))
    })
    .await;
    for player in &mut players {
        wait_state(&mut player.socket, phase_is("dawn")).await;
    }
    players.retain(|player| player.id() != *first);

    let hex = |target: &str| json!({"type": "shaman_hex", "data": {"target": target}});
    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("discussion")).await;
        if player.role != "wolf_shaman" {
            assert_eq!(state["prompt"], Value::Null, "{}", player.role);
            expect_error(&mut player.socket, hex(framed), "not_your_turn").await;
            continue;
        }
        assert_eq!(state["prompt"]["action"], "shaman_hex");
        expect_error(&mut player.socket, hex(&shaman_id), "invalid_target").await;
        expect_error(&mut player.socket, hex(first), "invalid_target").await;
        expect_ack(&mut player.socket, hex(framed)).await;
        expect_error(&mut player.socket, hex(second), "already_submitted").await;
    }

    play_night_step(&mut players, "wolves", |role, _| {
        (role == "wolf_shaman").then(|| json!({"type": "wolf_choose", "data": {"target": second}}))
    })
    .await;
    play_night_step(&mut players, "seer", |role, _| {
        (role == "seer").then(|| json!({"type": "seer_check", "data": {"target": framed}}))
    })
    .await;
    for player in &mut players {
        let state = wait_state(&mut player.socket, |state| {
            state["phase"]["kind"] == "dawn" && state["phase"]["last_deaths"] == json!([second])
        })
        .await;
        let expected = if player.role == "seer" {
            json!([
                {"target": framed, "alignment": "good"},
                {"target": framed, "alignment": "evil"},
            ])
        } else {
            json!([])
        };
        assert_eq!(state["you"]["knowledge"]["seer_results"], expected);
        assert_eq!(state["you"]["knowledge"]["hexed"], Value::Null);
    }
}

#[tokio::test]
async fn game_does_not_start_with_more_special_wolves_than_wolves() {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    let host = &mut players[0].socket;
    expect_ack(
        host,
        json!({"type": "update_settings", "data": {"roles": {
            "guard": false, "seer": false, "wolf_shaman": true, "alpha_wolf": true,
        }}}),
    )
    .await;
    expect_error(host, json!({"type": "start_game"}), "invalid_settings").await;
    expect_ack(
        host,
        json!({"type": "update_settings", "data": {"wolves": 2}}),
    )
    .await;
    expect_ack(host, json!({"type": "start_game"})).await;
}

async fn priest_day() -> (TestServer, Vec<Player>) {
    let server = fast_server().await;
    let (_, mut players) = five_connected(&server).await;
    start_with_roles(&mut players, json!({"guard": false, "priest": true})).await;
    for player in &mut players {
        let state = wait_state(&mut player.socket, phase_is("discussion")).await;
        if player.role == "priest" {
            assert_eq!(state["prompt"]["action"], "priest_splash");
            assert_eq!(state["prompt"]["submitted"], false);
        } else {
            assert_eq!(state["prompt"], Value::Null, "{}", player.role);
        }
    }
    (server, players)
}

fn splash(target: &str) -> Value {
    json!({"type": "priest_splash", "data": {"target": target}})
}

async fn priest_splashes(players: &mut [Player], target: &str) {
    let priest = players
        .iter_mut()
        .find(|player| player.role == "priest")
        .expect("có Mục Sư");
    expect_ack(&mut priest.socket, splash(target)).await;
}

#[tokio::test]
async fn missed_holy_water_kills_the_priest_and_the_discussion_goes_on() {
    let (_server, mut players) = priest_day().await;
    let priest_id = find(&players, "priest").id();
    let wolf_id = find(&players, "werewolf").id();
    let villager_id = find(&players, "villager").id();

    for player in &mut players {
        if player.role == "priest" {
            expect_error(&mut player.socket, splash(&priest_id), "invalid_target").await;
        } else {
            expect_error(&mut player.socket, splash(&wolf_id), "not_your_turn").await;
        }
    }
    priest_splashes(&mut players, &villager_id).await;

    for player in &mut players {
        let state = wait_state(&mut player.socket, |state| {
            state["phase"]["holy_water_deaths"] == json!([priest_id])
        })
        .await;
        assert_eq!(state["phase"]["kind"], "discussion");
        assert_ne!(state["phase"]["cutscene_until"], Value::Null);
        assert_eq!(state["phase"]["last_deaths"], json!([]));
        let own_target = if player.role == "priest" {
            json!(villager_id)
        } else {
            Value::Null
        };
        assert_eq!(state["you"]["knowledge"]["holy_water_target"], own_target);
        if player.role != "priest" {
            let priest = state["players"]
                .as_array()
                .expect("mảng")
                .iter()
                .find(|seen| seen["id"] == json!(priest_id))
                .expect("còn trong danh sách");
            assert_eq!(priest["alive"], false);
            assert_eq!(priest["role"], Value::Null, "không lộ là Mục Sư");
        }
    }

    players.retain(|player| player.role != "priest");
    for player in &mut players {
        wait_state(&mut player.socket, phase_is("vote")).await;
        if player.id() != wolf_id {
            send(
                &mut player.socket,
                json!({"type": "vote", "data": {"target": wolf_id}}),
            )
            .await;
        }
    }
    for player in &mut players {
        let film = next_of(&mut player.socket, "film").await;
        let kinds: Vec<&str> = film["data"]["entries"]
            .as_array()
            .expect("mảng")
            .iter()
            .filter_map(|entry| entry["kind"].as_str())
            .collect();
        assert_eq!(kinds, ["night", "holy_water", "vote"]);
        assert_eq!(
            film["data"]["entries"][1],
            json!({
                "kind": "holy_water", "day": 1, "priest": priest_id, "target": villager_id,
                "deaths": [{"player": priest_id, "cause": "holy_water"}],
            })
        );
    }
}

#[tokio::test]
async fn holy_water_on_the_last_wolf_wins_the_game_at_once() {
    let (_server, mut players) = priest_day().await;
    let wolf_id = find(&players, "werewolf").id();
    priest_splashes(&mut players, &wolf_id).await;

    for player in &mut players {
        loop {
            let cutscene = next_of(&mut player.socket, "cutscene").await;
            if cutscene["data"]["id"] == "holy_water" {
                break;
            }
        }
        assert_eq!(
            next_of(&mut player.socket, "cutscene").await["data"]["id"],
            "win_village"
        );
        let state = wait_state(&mut player.socket, phase_is("game_over")).await;
        assert_eq!(state["phase"]["result"]["winner"], "village");
        assert_eq!(state["phase"]["holy_water_deaths"], json!([wolf_id]));
    }
}
