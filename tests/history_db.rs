mod common;

use std::{collections::BTreeMap, time::Duration};

use chrono::{DateTime, Utc};
use common::{test_pool, ws_client::*};
use masoibipbom::{
    domain::{
        game::{
            log::LogEntry,
            player::PlayerId,
            role::Role,
            settings::RoomSettings,
            state::{Death, DeathCause, DetectiveResult, Winner},
        },
        history::{EndReason, GameId, GameRecord, LoggedEntry, PlayerRecord},
        lobby::{Nickname, RoomCode},
        secret::SecretMode,
    },
    realtime::{GameArchive, RealtimeTimeouts, RoomRegistry},
    service::history::{save_game, spawn_writer},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const ROLES: [Role; 5] = [
    Role::Werewolf,
    Role::Seer,
    Role::Guard,
    Role::Villager,
    Role::Villager,
];

fn sample_record() -> GameRecord {
    let players: Vec<PlayerId> = (0..5).map(|_| PlayerId::generate()).collect();
    let started_at = Utc::now();
    let wolf = players[0];
    let villager = players[3];
    GameRecord {
        id: GameId::generate(),
        room_code: RoomCode::parse("013579").expect("mã hợp lệ"),
        started_at,
        ended_at: started_at + Duration::from_secs(300),
        settings: RoomSettings::default(),
        secret_mode: Some(SecretMode::FakeNames),
        winner: Some(Winner::Village),
        ended_by: EndReason::Rules,
        nights: 1,
        players: players
            .iter()
            .zip(ROLES)
            .enumerate()
            .map(|(seat, (&player, role))| PlayerRecord {
                player,
                seat: u8::try_from(seat).expect("ít hơn 256 ghế"),
                nickname: Nickname::parse(&format!("Người {seat}")).expect("hợp lệ"),
                role,
                turned: false,
                alive_at_end: player != wolf && player != villager,
                lover: false,
                won: player != wolf,
            })
            .collect(),
        events: vec![
            LoggedEntry {
                at: started_at + Duration::from_secs(60),
                entry: LogEntry::NightResolved {
                    night: 1,
                    guard_target: None,
                    trap_target: None,
                    hunter_target: None,
                    wolf_choices: BTreeMap::from([(wolf, villager)]),
                    bitten: Some(villager),
                    second_bitten: None,
                    witch_saved: false,
                    witch_poison: None,
                    hexed: None,
                    seer_check: None,
                    detective_check: None,
                    turned: None,
                    elder_survived: None,
                    bear_growl: false,
                    charmed: Vec::new(),
                    trapped_wolf: None,
                    trap_saved: None,
                    suspicions: BTreeMap::new(),
                    deaths: vec![Death {
                        player: villager,
                        cause: DeathCause::Bitten,
                    }],
                },
            },
            LoggedEntry {
                at: started_at + Duration::from_secs(290),
                entry: LogEntry::VoteResolved {
                    day: 1,
                    votes: players[1..]
                        .iter()
                        .filter(|&&voter| voter != villager)
                        .map(|&voter| (voter, Some(wolf)))
                        .collect(),
                    lynched: Some(wolf),
                    powers_lost: false,
                    deaths: vec![Death {
                        player: wolf,
                        cause: DeathCause::Lynched,
                    }],
                },
            },
        ],
    }
}

async fn delete_game(pool: &PgPool, id: Uuid) {
    sqlx::query("DELETE FROM games WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .expect("dọn dữ liệu test");
}

async fn game_row(pool: &PgPool, id: Uuid) -> Option<(String, Option<String>, String, i16, i16)> {
    sqlx::query_as(
        "SELECT room_code, winner, ended_by, nights, player_count FROM games WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .expect("đọc games")
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn save_game_writes_summary_players_and_events_once() {
    let pool = test_pool().await;
    let record = sample_record();
    let id = record.id.as_uuid();

    let first = save_game(&pool, &record).await;
    let second = save_game(&pool, &record).await;
    let game = game_row(&pool, id).await;
    let players: Vec<(i16, String, String, bool, bool, bool)> = sqlx::query_as(concat!(
        "SELECT seat, nickname, role, alive_at_end, is_lover, won ",
        "FROM game_players WHERE game_id = $1 ORDER BY seat",
    ))
    .bind(id)
    .fetch_all(&pool)
    .await
    .expect("đọc game_players");
    let events: Vec<(i32, String, String)> = sqlx::query_as(
        "SELECT seq, kind, data::text FROM game_events WHERE game_id = $1 ORDER BY seq",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .expect("đọc game_events");
    let settings: (String,) = sqlx::query_as("SELECT settings::text FROM games WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .expect("đọc settings");
    delete_game(&pool, id).await;

    assert!(first.expect("ghi lần đầu"));
    assert!(!second.expect("ghi lại không lỗi"), "ghi trùng bị bỏ qua");
    assert_eq!(
        game,
        Some((
            "013579".to_owned(),
            Some("village".to_owned()),
            "rules".to_owned(),
            1,
            5
        ))
    );
    assert_eq!(players.len(), 5);
    assert_eq!(
        players[0],
        (
            0,
            "Người 0".to_owned(),
            "werewolf".to_owned(),
            false,
            false,
            false
        )
    );
    assert_eq!(players[3].2, "villager");
    assert!(!players[3].3, "Dân bị cắn đã chết");

    let kinds: Vec<&str> = events.iter().map(|(_, kind, _)| kind.as_str()).collect();
    assert_eq!(kinds, ["night_resolved", "vote_resolved"]);
    let night: Value = serde_json::from_str(&events[0].2).expect("JSON");
    assert_eq!(night["deaths"][0]["cause"], "bitten");
    assert_eq!(night["second_bitten"], Value::Null);
    let vote: Value = serde_json::from_str(&events[1].2).expect("JSON");
    assert_eq!(vote["deaths"][0]["cause"], "lynched");
    let settings: Value = serde_json::from_str(&settings.0).expect("JSON");
    assert_eq!(settings["moderator_mode"], "auto");
    assert_eq!(settings["discussion_secs"], 180);
    assert_eq!(settings["secret_mode"], false);
    assert_eq!(settings["secret_pool"]["shuffle_names"], true);
    assert_eq!(settings["secret_pool"]["fake_names"], true);
    assert_eq!(settings["secret_pool"]["spin"], true);
    assert_eq!(settings["secret_pool"]["lone_alpha"], true);
    assert_eq!(settings["secret_mode_drawn"], "fake_names");
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn ended_game_is_archived_from_the_room() {
    let pool = test_pool().await;
    let (archive, records) = GameArchive::channel(8);
    let writer = spawn_writer(pool.clone(), records);
    let server = TestServer::with_registry(RoomRegistry::with_archive(
        RealtimeTimeouts::default(),
        archive,
    ))
    .await;

    let (code, host) = server.create("Chủ");
    let mut guests = Vec::new();
    for n in 1..5 {
        guests.push(server.join(&code, &format!("Khách {n}")).await);
    }
    let (mut socket, _) = server.connect(&code, &host).await;
    let mut guest_sockets = Vec::new();
    for guest in &guests {
        guest_sockets.push(server.connect(&code, guest).await.0);
    }
    send(&mut socket, json!({"type": "start_game"})).await;
    next_of(&mut socket, "ack").await;
    send(&mut socket, json!({"type": "end_game"})).await;
    next_of(&mut socket, "ack").await;

    let started = tokio::time::Instant::now();
    let row: Option<(Uuid, DateTime<Utc>, DateTime<Utc>)> = loop {
        let row = sqlx::query_as(concat!(
            "SELECT id, started_at, ended_at FROM games ",
            "WHERE room_code = $1 AND ended_at > now() - interval '5 minutes' ",
            "ORDER BY ended_at DESC LIMIT 1",
        ))
        .bind(code.as_str())
        .fetch_optional(&pool)
        .await
        .expect("đọc games");
        if row.is_some() || started.elapsed() > WAIT {
            break row;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    let (id, started_at, ended_at) = row.expect("ván phải được lưu trong 5 giây");
    let game = game_row(&pool, id).await;
    let nicknames: Vec<(String,)> =
        sqlx::query_as("SELECT nickname FROM game_players WHERE game_id = $1 ORDER BY seat")
            .bind(id)
            .fetch_all(&pool)
            .await
            .expect("đọc game_players");
    delete_game(&pool, id).await;
    writer.abort();

    assert!(started_at <= ended_at);
    assert_eq!(
        game,
        Some((code.as_str().to_owned(), None, "moderator".to_owned(), 0, 5))
    );
    let nicknames: Vec<String> = nicknames.into_iter().map(|(name,)| name).collect();
    assert_eq!(
        nicknames,
        ["Chủ", "Khách 1", "Khách 2", "Khách 3", "Khách 4"]
    );
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn fool_win_is_saved() {
    let pool = test_pool().await;
    let mut record = sample_record();
    record.winner = Some(Winner::Fool);
    for player in &mut record.players {
        player.won = player.seat == 3;
        if player.won {
            player.role = Role::Fool;
        }
    }
    let id = record.id.as_uuid();

    let saved = save_game(&pool, &record).await;
    let game = game_row(&pool, id).await;
    let winners: Vec<(String,)> =
        sqlx::query_as("SELECT role FROM game_players WHERE game_id = $1 AND won")
            .bind(id)
            .fetch_all(&pool)
            .await
            .expect("đọc game_players");
    delete_game(&pool, id).await;

    assert!(saved.expect("ghi được"));
    assert_eq!(
        game.and_then(|(_, winner, ..)| winner).as_deref(),
        Some("fool")
    );
    assert_eq!(winners, [("fool".to_owned(),)]);
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn traitor_bear_tamer_elder_and_beast_hunter_roles_are_saved() {
    let pool = test_pool().await;
    let mut record = sample_record();
    let new_roles = [
        (1, Role::Traitor),
        (2, Role::BearTamer),
        (3, Role::Elder),
        (4, Role::BeastHunter),
    ];
    for player in &mut record.players {
        if let Some(&(_, role)) = new_roles.iter().find(|(seat, _)| *seat == player.seat) {
            player.role = role;
        }
    }
    let id = record.id.as_uuid();

    let saved = save_game(&pool, &record).await;
    let roles: Vec<(i16, String)> = sqlx::query_as(
        "SELECT seat, role FROM game_players WHERE game_id = $1 AND seat BETWEEN 1 AND 4 ORDER BY seat",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .expect("đọc game_players");
    delete_game(&pool, id).await;

    assert!(saved.expect("ghi được"));
    assert_eq!(
        roles,
        [
            (1, "traitor".to_owned()),
            (2, "bear_tamer".to_owned()),
            (3, "elder".to_owned()),
            (4, "beast_hunter".to_owned()),
        ]
    );
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn piper_win_is_saved() {
    let pool = test_pool().await;
    let mut record = sample_record();
    record.winner = Some(Winner::Piper);
    for player in &mut record.players {
        player.won = player.seat == 3;
        if player.won {
            player.role = Role::Piper;
        }
    }
    let id = record.id.as_uuid();

    let saved = save_game(&pool, &record).await;
    let game = game_row(&pool, id).await;
    let winners: Vec<(String,)> =
        sqlx::query_as("SELECT role FROM game_players WHERE game_id = $1 AND won")
            .bind(id)
            .fetch_all(&pool)
            .await
            .expect("đọc game_players");
    delete_game(&pool, id).await;

    assert!(saved.expect("ghi được"));
    assert_eq!(
        game.and_then(|(_, winner, ..)| winner).as_deref(),
        Some("piper")
    );
    assert_eq!(winners, [("piper".to_owned(),)]);
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn headhunter_win_and_target_are_saved() {
    let pool = test_pool().await;
    let mut record = sample_record();
    record.winner = Some(Winner::Headhunter);
    for player in &mut record.players {
        player.won = player.seat == 3;
        if player.won {
            player.role = Role::Headhunter;
        }
    }
    let target = record.players[4].player;
    record.events.insert(
        0,
        LoggedEntry {
            at: record.started_at,
            entry: LogEntry::HeadhunterTarget { target },
        },
    );
    let id = record.id.as_uuid();

    let saved = save_game(&pool, &record).await;
    let game = game_row(&pool, id).await;
    let winners: Vec<(String,)> =
        sqlx::query_as("SELECT role FROM game_players WHERE game_id = $1 AND won")
            .bind(id)
            .fetch_all(&pool)
            .await
            .expect("đọc game_players");
    let events: Vec<(String,)> = sqlx::query_as(
        "SELECT data ->> 'target' FROM game_events WHERE game_id = $1 AND kind = 'headhunter_target'",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .expect("đọc game_events");
    delete_game(&pool, id).await;

    assert!(saved.expect("ghi được"));
    assert_eq!(
        game.and_then(|(_, winner, ..)| winner).as_deref(),
        Some("headhunter")
    );
    assert_eq!(winners, [("headhunter".to_owned(),)]);
    assert_eq!(events, [(target.as_uuid().to_string(),)]);
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn detective_role_and_check_are_saved() {
    let pool = test_pool().await;
    let mut record = sample_record();
    for player in &mut record.players {
        if player.seat == 1 {
            player.role = Role::Detective;
        }
    }
    let pair = [record.players[0].player, record.players[3].player];
    if let Some(LoggedEntry {
        entry: LogEntry::NightResolved {
            detective_check, ..
        },
        ..
    }) = record.events.first_mut()
    {
        *detective_check = Some(DetectiveResult {
            targets: pair,
            same_side: false,
        });
    }
    let id = record.id.as_uuid();

    let saved = save_game(&pool, &record).await;
    let roles: Vec<(String,)> =
        sqlx::query_as("SELECT role FROM game_players WHERE game_id = $1 AND seat = 1")
            .bind(id)
            .fetch_all(&pool)
            .await
            .expect("đọc game_players");
    let checks: Vec<(Value,)> = sqlx::query_as(
        "SELECT data -> 'detective_check' FROM game_events WHERE game_id = $1 AND kind = 'night_resolved'",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .expect("đọc game_events");
    delete_game(&pool, id).await;

    assert!(saved.expect("ghi được"));
    assert_eq!(roles, [("detective".to_owned(),)]);
    assert_eq!(
        checks,
        [(json!({
            "targets": pair.map(PlayerId::as_uuid),
            "same_side": false,
        }),)]
    );
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn wolf_shaman_and_alpha_wolf_roles_and_the_hex_are_saved() {
    let pool = test_pool().await;
    let mut record = sample_record();
    for player in &mut record.players {
        match player.seat {
            1 => player.role = Role::WolfShaman,
            2 => player.role = Role::AlphaWolf,
            _ => {}
        }
    }
    let framed = record.players[3].player;
    if let Some(LoggedEntry {
        entry: LogEntry::NightResolved { hexed, .. },
        ..
    }) = record.events.first_mut()
    {
        *hexed = Some(framed);
    }
    let id = record.id.as_uuid();

    let saved = save_game(&pool, &record).await;
    let roles: Vec<(String,)> = sqlx::query_as(
        "SELECT role FROM game_players WHERE game_id = $1 AND seat IN (1, 2) ORDER BY seat",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .expect("đọc game_players");
    let hexes: Vec<(Value,)> = sqlx::query_as(
        "SELECT data -> 'hexed' FROM game_events WHERE game_id = $1 AND kind = 'night_resolved'",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .expect("đọc game_events");
    delete_game(&pool, id).await;

    assert!(saved.expect("ghi được"));
    assert_eq!(
        roles,
        [("wolf_shaman".to_owned(),), ("alpha_wolf".to_owned(),)]
    );
    assert_eq!(hexes, [(json!(framed.as_uuid()),)]);
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn priest_role_and_the_holy_water_are_saved() {
    let pool = test_pool().await;
    let mut record = sample_record();
    let (priest, target) = (record.players[1].player, record.players[2].player);
    record.players[1].role = Role::Priest;
    let at = record.ended_at;
    record.events.push(LoggedEntry {
        at,
        entry: LogEntry::HolyWater {
            day: 1,
            priest,
            target,
            deaths: vec![Death {
                player: priest,
                cause: DeathCause::HolyWater,
            }],
        },
    });
    let id = record.id.as_uuid();

    let saved = save_game(&pool, &record).await;
    let roles: Vec<(String,)> =
        sqlx::query_as("SELECT role FROM game_players WHERE game_id = $1 AND seat = 1")
            .bind(id)
            .fetch_all(&pool)
            .await
            .expect("đọc game_players");
    let splashes: Vec<(Value,)> =
        sqlx::query_as("SELECT data FROM game_events WHERE game_id = $1 AND kind = 'holy_water'")
            .bind(id)
            .fetch_all(&pool)
            .await
            .expect("đọc game_events");
    delete_game(&pool, id).await;

    assert!(saved.expect("ghi được"));
    assert_eq!(roles, [("priest".to_owned(),)]);
    assert_eq!(
        splashes,
        [(json!({
            "day": 1,
            "priest": priest.as_uuid(),
            "target": target.as_uuid(),
            "deaths": [{ "player": priest.as_uuid(), "cause": "holy_water" }],
        }),)]
    );
}
