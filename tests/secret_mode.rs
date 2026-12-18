mod common;

use std::{collections::BTreeMap, time::Duration};

use common::ws_client::*;
use masoibipbom::{domain::secret::FAKE_NAMES, realtime::RealtimeTimeouts};
use serde_json::{Value, json};

struct Seat {
    id: String,
    nickname: String,
    socket: Socket,
}

const NAMES: [&str; 5] = ["An", "Bình", "Chi", "Dũng", "Em"];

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

async fn film_and_game_over(socket: &mut Socket) -> (Value, Value) {
    let (mut film, mut over) = (None, None);
    while film.is_none() || over.is_none() {
        let message = next_json(socket).await;
        if message["type"] == "film" {
            film = Some(message["data"].clone());
        } else if message["type"] == "state" && message["data"]["phase"]["kind"] == "game_over" {
            over = Some(message["data"].clone());
        }
    }
    (film.expect("có phim"), over.expect("có state game_over"))
}

async fn seated_room(server: &TestServer) -> Vec<Seat> {
    let (code, host) = server.create(NAMES[0]);
    let mut credentials = vec![host];
    for name in &NAMES[1..] {
        credentials.push(server.join(&code, name).await);
    }
    let mut seats = Vec::new();
    for (credentials, name) in credentials.iter().zip(NAMES) {
        let (socket, _) = server.connect(&code, credentials).await;
        seats.push(Seat {
            id: id(credentials),
            nickname: name.to_owned(),
            socket,
        });
    }
    seats
}

fn entries(state: &Value) -> &Vec<Value> {
    state["players"].as_array().expect("mảng")
}

fn entry<'a>(state: &'a Value, id: &str) -> &'a Value {
    entries(state)
        .iter()
        .find(|player| player["id"] == id)
        .expect("có người này trong danh sách")
}

#[tokio::test]
async fn shuffled_names_disguise_everyone_and_commands_still_hit_the_real_player() {
    let server = fast_server().await;
    let mut seats = seated_room(&server).await;
    let lobby_seat: BTreeMap<String, (usize, String)> = seats
        .iter()
        .enumerate()
        .map(|(index, seat)| (seat.id.clone(), (index, seat.nickname.clone())))
        .collect();
    let host_id = seats[0].id.clone();

    send(
        &mut seats[0].socket,
        json!({"type": "update_settings", "data": {
            "secret_mode": true,
            "secret_pool": {"fake_names": false, "spin": false, "lone_alpha": false},
            "roles": {"seer": false, "guard": false}
        }}),
    )
    .await;
    next_of(&mut seats[0].socket, "ack").await;
    send(&mut seats[0].socket, json!({"type": "start_game"})).await;

    let mut roles = Vec::new();
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, phase_is("role_reveal")).await;
        assert_eq!(state["room"]["settings"]["secret_mode"], true);
        assert_eq!(
            state["room"]["settings"]["secret_pool"],
            json!({"shuffle_names": true, "fake_names": false, "spin": false, "lone_alpha": false})
        );
        assert_eq!(
            state["moderator"],
            Value::Null,
            "người chơi không biết mode"
        );
        let own = entry(&state, &seat.id);
        assert_eq!(
            own["nickname"],
            seat.nickname.as_str(),
            "thấy tên mình đúng"
        );

        let shown: Vec<(usize, String, String)> = entries(&state)
            .iter()
            .map(|player| {
                (
                    player["seat"].as_u64().expect("số ghế") as usize,
                    player["id"].as_str().expect("id").to_owned(),
                    player["nickname"].as_str().expect("tên").to_owned(),
                )
            })
            .collect();
        for (index, (seat_number, shown_id, nickname)) in shown.iter().enumerate() {
            assert_eq!(*seat_number, index, "players[] sắp theo ghế hiển thị");
            let (lobby_index, lobby_name) = &lobby_seat[shown_id];
            assert_eq!(seat_number, lobby_index, "ghế đi theo tên");
            assert_eq!(nickname, lobby_name, "id và tên đi cùng nhau");
        }

        let host_entry = entries(&state)
            .iter()
            .find(|player| player["is_host"] == true)
            .expect("có chủ phòng");
        assert_eq!(state["room"]["host_id"], host_entry["id"]);
        if seat.id != host_id {
            assert_ne!(host_entry["id"], host_id.as_str(), "chủ phòng bị tráo id");
        }
        roles.push(state["you"]["role"].as_str().expect("có vai").to_owned());
    }

    send(
        &mut seats[1].socket,
        json!({"type": "chat", "data": {"phrase": "trust_me"}}),
    )
    .await;
    let speaker = seats[1].id.clone();
    for seat in &mut seats {
        let chat = next_of(&mut seat.socket, "chat").await;
        let sender = chat["data"]["player_id"].as_str().expect("id").to_owned();
        if seat.id == speaker {
            assert_eq!(sender, speaker);
        } else {
            assert_ne!(sender, speaker, "chat cũng bị tráo id");
        }
    }

    for seat in &mut seats {
        send(&mut seat.socket, json!({"type": "ready"})).await;
    }
    let wolf = roles
        .iter()
        .position(|role| role == "werewolf")
        .expect("có Sói");
    let mut wolf_choice = String::new();
    for (index, seat) in seats.iter_mut().enumerate() {
        let state = wait_state(&mut seat.socket, |state| {
            state["phase"]["step"] == "wolves" && state["prompt"].is_object()
        })
        .await;
        let target = state["prompt"]["targets"]
            .as_array()
            .expect("mảng")
            .iter()
            .filter_map(Value::as_str)
            .find(|&target| target != seat.id)
            .expect("có mục tiêu khác mình")
            .to_owned();
        let kind = if index == wolf {
            wolf_choice = target.clone();
            "wolf_choose"
        } else {
            "decoy"
        };
        send(
            &mut seat.socket,
            json!({"type": kind, "data": {"target": target}}),
        )
        .await;
    }

    let mut dead_real = None;
    let mut dawn_states = Vec::new();
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, phase_is("dawn")).await;
        if state["you"]["alive"] == false {
            dead_real = Some(seat.id.clone());
        }
        dawn_states.push(state);
    }
    let dead_real = dead_real.expect("Sói cắn chết một người");
    assert_ne!(dead_real, seats[wolf].id);
    assert_eq!(
        dawn_states[wolf]["phase"]["last_deaths"],
        json!([wolf_choice])
    );
    for (seat, state) in seats.iter().zip(&dawn_states) {
        let shown_dead = state["phase"]["last_deaths"][0]
            .as_str()
            .expect("có người chết");
        assert_eq!(entry(state, shown_dead)["alive"], false);
        if seat.id != dead_real {
            assert_ne!(shown_dead, dead_real, "id người chết cũng bị tráo");
        }
    }

    send(&mut seats[0].socket, json!({"type": "end_game"})).await;
    for seat in &mut seats {
        let (film, state) = film_and_game_over(&mut seat.socket).await;
        assert_eq!(film["secret_mode"], "shuffle_names");
        for player in entries(&state) {
            let (index, name) = &lobby_seat[player["id"].as_str().expect("id")];
            assert_eq!(player["nickname"], name.as_str(), "hết ván lộ tên thật");
            assert_eq!(player["seat"], *index);
        }
        assert_eq!(entry(&state, &dead_real)["alive"], false);
    }
}

#[tokio::test]
async fn fake_names_rename_everyone_the_same_way_until_the_game_ends() {
    let server = fast_server().await;
    let mut seats = seated_room(&server).await;

    send(
        &mut seats[0].socket,
        json!({"type": "update_settings", "data": {
            "secret_mode": true,
            "secret_pool": {"shuffle_names": false, "spin": false, "lone_alpha": false}
        }}),
    )
    .await;
    next_of(&mut seats[0].socket, "ack").await;
    send(&mut seats[0].socket, json!({"type": "start_game"})).await;

    let mut shared: Option<BTreeMap<String, String>> = None;
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, phase_is("role_reveal")).await;
        assert_eq!(
            state["moderator"],
            Value::Null,
            "người chơi không biết mode"
        );
        let names: BTreeMap<String, String> = entries(&state)
            .iter()
            .map(|player| {
                assert_eq!(player["real_nickname"], Value::Null);
                (
                    player["id"].as_str().expect("id").to_owned(),
                    player["nickname"].as_str().expect("tên").to_owned(),
                )
            })
            .collect();
        for name in names.values() {
            assert!(FAKE_NAMES.contains(&name.as_str()), "{name}");
            assert!(!NAMES.contains(&name.as_str()));
        }
        assert_ne!(names[&seat.id], seat.nickname, "thấy cả tên giả của mình");
        match &shared {
            Some(shared) => assert_eq!(shared, &names, "cả phòng thấy chung tên giả"),
            None => shared = Some(names),
        }
    }
    let shared = shared.expect("có người chơi");
    let real_ids: Vec<String> = seats.iter().map(|seat| seat.id.clone()).collect();
    assert_eq!(
        shared.keys().cloned().collect::<Vec<_>>(),
        {
            let mut ids = real_ids.clone();
            ids.sort();
            ids
        },
        "đổi tên giả không đụng tới id"
    );

    send(&mut seats[0].socket, json!({"type": "end_game"})).await;
    for seat in &mut seats {
        let (film, state) = film_and_game_over(&mut seat.socket).await;
        assert_eq!(film["secret_mode"], "fake_names");
        for (player, real) in seats_by_id(&state, &real_ids) {
            assert_eq!(player["nickname"], NAMES[real], "hết ván lộ tên thật");
        }
        for player in film["players"].as_array().expect("mảng") {
            assert!(NAMES.contains(&player["nickname"].as_str().expect("tên")));
        }
    }
}

fn seats_by_id<'a>(state: &'a Value, real_ids: &[String]) -> Vec<(&'a Value, usize)> {
    real_ids
        .iter()
        .enumerate()
        .map(|(index, id)| (entry(state, id), index))
        .collect()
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

#[tokio::test]
async fn spin_mode_replaces_night_choices_with_one_binding_spin() {
    let server = fast_server().await;
    let mut seats = seated_room(&server).await;

    send(
        &mut seats[0].socket,
        json!({"type": "update_settings", "data": {
            "secret_mode": true,
            "secret_pool": {"shuffle_names": false, "fake_names": false, "lone_alpha": false},
            "roles": {"seer": false, "guard": false}
        }}),
    )
    .await;
    next_of(&mut seats[0].socket, "ack").await;
    send(&mut seats[0].socket, json!({"type": "start_game"})).await;

    let mut roles = Vec::new();
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, phase_is("role_reveal")).await;
        assert_eq!(
            state["room"]["settings"]["secret_pool"],
            json!({"shuffle_names": false, "fake_names": false, "spin": true, "lone_alpha": false})
        );
        assert_eq!(
            state["moderator"],
            Value::Null,
            "người chơi không biết mode"
        );
        roles.push(state["you"]["role"].as_str().expect("có vai").to_owned());
    }
    for seat in &mut seats {
        send(&mut seat.socket, json!({"type": "ready"})).await;
    }
    let wolf = roles
        .iter()
        .position(|role| role == "werewolf")
        .expect("có Sói");
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, |state| {
            state["phase"]["step"] == "wolves" && state["prompt"].is_object()
        })
        .await;
        assert_eq!(state["prompt"]["spin_mode"], true);
    }

    let villager = seats[(wolf + 1) % seats.len()].id.clone();
    let manual = request(
        &mut seats[wolf].socket,
        json!({"type": "wolf_choose", "data": {"target": villager}}),
    )
    .await;
    assert_eq!(manual["data"]["code"], "invalid_phase", "{manual}");
    let spun = request(&mut seats[wolf].socket, json!({"type": "spin", "data": {}})).await;
    assert_eq!(spun["type"], "ack", "{spun}");
    let state = wait_state(&mut seats[wolf].socket, |state| {
        state["prompt"]["spin_result"].is_array()
    })
    .await;
    let prey = state["prompt"]["spin_result"][0]
        .as_str()
        .expect("có kết quả quay")
        .to_owned();
    let again = request(&mut seats[wolf].socket, json!({"type": "spin"})).await;
    assert_eq!(again["data"]["code"], "already_submitted", "{again}");

    for (index, seat) in seats.iter_mut().enumerate() {
        if index != wolf {
            send(&mut seat.socket, json!({"type": "spin"})).await;
        }
    }
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, |state| {
            state["phase"]["kind"] == "dawn" || state["phase"]["kind"] == "game_over"
        })
        .await;
        assert_eq!(
            entry(&state, &prey)["alive"],
            false,
            "người quay trúng bị cắn"
        );
        if state["phase"]["kind"] == "dawn" {
            assert_eq!(state["phase"]["last_deaths"], json!([prey]));
        }
    }

    send(&mut seats[0].socket, json!({"type": "end_game"})).await;
    let (film, _) = film_and_game_over(&mut seats[0].socket).await;
    assert_eq!(film["secret_mode"], "spin");
}

#[tokio::test]
async fn lone_alpha_replaces_the_deck_and_bites_two_players_a_night() {
    let server = fast_server().await;
    let mut seats = seated_room(&server).await;

    send(
        &mut seats[0].socket,
        json!({"type": "update_settings", "data": {
            "secret_mode": true,
            "secret_pool": {"shuffle_names": false, "fake_names": false, "spin": false}
        }}),
    )
    .await;
    next_of(&mut seats[0].socket, "ack").await;
    send(&mut seats[0].socket, json!({"type": "start_game"})).await;

    let mut roles = Vec::new();
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, phase_is("role_reveal")).await;
        assert_eq!(
            state["room"]["settings"]["secret_pool"],
            json!({"shuffle_names": false, "fake_names": false, "spin": false, "lone_alpha": true})
        );
        assert_eq!(state["room"]["settings"]["roles"]["seer"], true);
        assert_eq!(
            state["moderator"],
            Value::Null,
            "người chơi không biết mode"
        );
        roles.push(state["you"]["role"].as_str().expect("có vai").to_owned());
    }
    let mut deck = roles.clone();
    deck.sort();
    assert_eq!(
        deck,
        ["alpha_wolf", "priest", "villager", "villager", "villager"],
        "bộ vai của chủ phòng bị thay"
    );
    let alpha = roles
        .iter()
        .position(|role| role == "alpha_wolf")
        .expect("có Sói Đầu Đàn");

    for seat in &mut seats {
        send(&mut seat.socket, json!({"type": "ready"})).await;
    }
    for (index, seat) in seats.iter_mut().enumerate() {
        let state = wait_state(&mut seat.socket, |state| {
            state["phase"]["step"] == "wolves" && state["prompt"].is_object()
        })
        .await;
        if index == alpha {
            assert_eq!(state["prompt"]["action"], "wolf_choose");
            assert_eq!(state["prompt"]["bite_count"], 2);
        } else {
            assert!(state["prompt"].get("bite_count").is_none());
            assert!(state["prompt"].get("wolf_second_choices").is_none());
            let target = state["prompt"]["targets"][0].clone();
            send(
                &mut seat.socket,
                json!({"type": "decoy", "data": {"target": target}}),
            )
            .await;
        }
    }

    let others: Vec<String> = seats
        .iter()
        .enumerate()
        .filter(|&(index, _)| index != alpha)
        .map(|(_, seat)| seat.id.clone())
        .collect();
    let (first, second) = (others[0].clone(), others[1].clone());
    let alpha_id = seats[alpha].id.clone();
    for data in [
        json!({"target": first}),
        json!({"targets": [first, first]}),
        json!({"targets": [alpha_id, first]}),
    ] {
        let rejected = request(
            &mut seats[alpha].socket,
            json!({"type": "wolf_choose", "data": data}),
        )
        .await;
        assert_eq!(rejected["data"]["code"], "invalid_target", "{rejected}");
    }
    let bite = request(
        &mut seats[alpha].socket,
        json!({"type": "wolf_choose", "data": {"targets": [first, second]}}),
    )
    .await;
    assert_eq!(bite["type"], "ack", "{bite}");

    let mut expected_dead = vec![first.clone(), second.clone()];
    expected_dead.sort();
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, phase_is("dawn")).await;
        let mut last_deaths: Vec<String> = state["phase"]["last_deaths"]
            .as_array()
            .expect("mảng")
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        last_deaths.sort();
        assert_eq!(last_deaths, expected_dead, "2 người chết cùng một đêm");
        for dead in &expected_dead {
            assert_eq!(entry(&state, dead)["alive"], false);
        }
    }

    send(&mut seats[0].socket, json!({"type": "end_game"})).await;
    let (film, _) = film_and_game_over(&mut seats[0].socket).await;
    assert_eq!(film["secret_mode"], "lone_alpha");
    let night = film["entries"]
        .as_array()
        .expect("mảng")
        .iter()
        .find(|entry| entry["kind"] == "night")
        .expect("có đêm 1");
    assert_eq!(night["bitten"], first.as_str());
    assert_eq!(night["second_bitten"], second.as_str());
    assert_eq!(night["deaths"].as_array().map(Vec::len), Some(2));
}
