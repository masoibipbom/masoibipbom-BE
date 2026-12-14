//! Test API phòng với PostgreSQL thật.
//!
//! Mặc định bị `#[ignore]`. Chạy bằng:
//!
//! ```text
//! TEST_DATABASE_URL=postgres://... cargo test -- --ignored
//! ```
//!
//! Mỗi test tự xóa các dòng nó tạo ra để không để lại rác trong database.

mod common;

use axum::http::{Method, StatusCode, header};
use common::{app_with_pool, error_code, get, json, send, test_pool};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn delete_rooms(pool: &PgPool, ids: &[Uuid]) {
    sqlx::query("DELETE FROM rooms WHERE id = ANY($1)")
        .bind(ids)
        .execute(pool)
        .await
        .expect("dọn dữ liệu test");
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn readiness_is_ok_with_database() {
    let app = app_with_pool(test_pool().await);

    let res = send(&app, get("/health/ready")).await;
    assert_eq!(res.status, StatusCode::OK);
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn create_then_get_room() {
    let pool = test_pool().await;
    let app = app_with_pool(pool.clone());

    let created = send(
        &app,
        json(
            Method::POST,
            "/api/v1/rooms",
            &json!({ "name": "  Làng Sói [test]  ", "max_players": 12 }),
        ),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{:?}", created.body);

    let id: Uuid = created.body["id"].as_str().unwrap().parse().unwrap();
    assert_eq!(
        created.headers[header::LOCATION],
        format!("/api/v1/rooms/{id}")
    );
    assert_eq!(created.body["name"], "Làng Sói [test]");
    assert_eq!(created.body["max_players"], 12);
    assert_eq!(created.body["status"], "waiting");

    let fetched = send(&app, get(&format!("/api/v1/rooms/{id}"))).await;
    delete_rooms(&pool, &[id]).await;

    assert_eq!(fetched.status, StatusCode::OK);
    assert_eq!(fetched.body, created.body);
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn get_missing_room_returns_404() {
    let app = app_with_pool(test_pool().await);

    let res = send(&app, get(&format!("/api/v1/rooms/{}", Uuid::now_v7()))).await;
    assert_eq!(res.status, StatusCode::NOT_FOUND);
    assert_eq!(error_code(&res), "not_found");
}

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn list_rooms_newest_first_with_limit() {
    let pool = test_pool().await;
    let app = app_with_pool(pool.clone());

    let mut ids = Vec::new();
    for n in 0..2 {
        let res = send(
            &app,
            json(
                Method::POST,
                "/api/v1/rooms",
                &json!({ "name": format!("list-test-{n}"), "max_players": 8 }),
            ),
        )
        .await;
        assert_eq!(res.status, StatusCode::CREATED);
        ids.push(res.body["id"].as_str().unwrap().parse::<Uuid>().unwrap());
    }

    let limited = send(&app, get("/api/v1/rooms?limit=1")).await;
    let all = send(&app, get("/api/v1/rooms?limit=100")).await;
    delete_rooms(&pool, &ids).await;

    assert_eq!(limited.status, StatusCode::OK);
    assert_eq!(limited.body["limit"], 1);
    assert_eq!(limited.body["offset"], 0);
    assert_eq!(limited.body["items"].as_array().unwrap().len(), 1);

    // Phòng tạo sau phải đứng trước phòng tạo trước.
    let listed: Vec<Uuid> = all.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap().parse().unwrap())
        .collect();
    let position = |id: &Uuid| {
        listed
            .iter()
            .position(|x| x == id)
            .expect("phòng vừa tạo phải có trong danh sách")
    };
    assert!(position(&ids[1]) < position(&ids[0]));
}
