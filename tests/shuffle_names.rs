mod common;

use std::{collections::BTreeMap, time::Duration};

use common::ws_client::*;
use masoibipbom::realtime::RealtimeTimeouts;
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
    let lobby_seat: BTreeMap<String, (usize, String)> = seats
        .iter()
        .enumerate()
        .map(|(index, seat)| (seat.id.clone(), (index, seat.nickname.clone())))
        .collect();
    let host_id = seats[0].id.clone();

    send(
        &mut seats[0].socket,
        json!({"type": "update_settings", "data": {
            "shuffle_names": true,
            "roles": {"seer": false, "guard": false}
        }}),
    )
    .await;
    next_of(&mut seats[0].socket, "ack").await;
    send(&mut seats[0].socket, json!({"type": "start_game"})).await;

    let mut roles = Vec::new();
    for seat in &mut seats {
        let state = wait_state(&mut seat.socket, phase_is("role_reveal")).await;
        assert_eq!(state["room"]["settings"]["shuffle_names"], true);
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
        let target = state["prompt"]["targets"][0]
            .as_str()
            .expect("có mục tiêu")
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
        let state = wait_state(&mut seat.socket, phase_is("game_over")).await;
        for player in entries(&state) {
            let (index, name) = &lobby_seat[player["id"].as_str().expect("id")];
            assert_eq!(player["nickname"], name.as_str(), "hết ván lộ tên thật");
            assert_eq!(player["seat"], *index);
        }
        assert_eq!(entry(&state, &dead_real)["alive"], false);
    }
}
