mod common;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use common::{TestResponse, app_without_db, error_code, get, json, send};
use serde_json::{Value, json};

#[tokio::test]
async fn liveness_is_ok_and_sets_request_id() {
    let app = app_without_db();
    let res = send(&app, get("/health/live")).await;

    assert_eq!(res.status, StatusCode::OK);
    assert_eq!(res.body, json!({ "status": "ok" }));
    assert!(res.headers.contains_key("x-request-id"));
}

#[tokio::test]
async fn incoming_request_id_is_propagated() {
    let app = app_without_db();
    let request = Request::get("/health/live")
        .header("x-request-id", "abc-123")
        .body(Body::empty())
        .unwrap();

    let res = send(&app, request).await;
    assert_eq!(res.headers["x-request-id"], "abc-123");
}

#[tokio::test]
async fn readiness_reports_unavailable_when_database_is_down() {
    let app = app_without_db();
    let res = send(&app, get("/health/ready")).await;

    assert_eq!(res.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(res.body, json!({ "status": "unavailable" }));
}

#[tokio::test]
async fn unknown_route_returns_json_404() {
    let app = app_without_db();
    let res = send(&app, get("/khong-ton-tai")).await;

    assert_eq!(res.status, StatusCode::NOT_FOUND);
    assert_eq!(error_code(&res), "not_found");
}

async fn create_room(app: &Router, nickname: &str) -> TestResponse {
    send(
        app,
        json(
            Method::POST,
            "/api/v1/rooms",
            &json!({ "nickname": nickname }),
        ),
    )
    .await
}

async fn join_room(app: &Router, code: &str, nickname: &str) -> TestResponse {
    send(
        app,
        json(
            Method::POST,
            &format!("/api/v1/rooms/{code}/players"),
            &json!({ "nickname": nickname }),
        ),
    )
    .await
}

fn room_code(res: &TestResponse) -> String {
    res.body["code"].as_str().expect("có mã phòng").to_owned()
}

fn assert_credentials(body: &Value) {
    let player_id = body["player_id"].as_str().expect("có player_id");
    assert!(player_id.parse::<uuid::Uuid>().is_ok(), "{player_id}");
    let token = body["token"].as_str().expect("có token");
    assert_eq!(token.len(), 64);
    assert!(token.bytes().all(|byte| byte.is_ascii_hexdigit()));
}

#[tokio::test]
async fn create_room_returns_code_and_credentials() {
    let app = app_without_db();
    let res = create_room(&app, "  An  ").await;

    assert_eq!(res.status, StatusCode::CREATED, "{:?}", res.body);
    let code = room_code(&res);
    assert_eq!(code.len(), 6);
    assert!(code.bytes().all(|byte| byte.is_ascii_digit()));
    assert_credentials(&res.body);

    let info = send(&app, get(&format!("/api/v1/rooms/{code}"))).await;
    assert_eq!(info.status, StatusCode::OK);
    assert_eq!(
        info.body,
        json!({ "code": code, "status": "lobby", "player_count": 1, "max_players": 15 })
    );
}

#[tokio::test]
async fn join_room_returns_new_credentials() {
    let app = app_without_db();
    let created = create_room(&app, "An").await;
    let code = room_code(&created);

    let joined = join_room(&app, &code, "Bình").await;
    assert_eq!(joined.status, StatusCode::CREATED, "{:?}", joined.body);
    assert_credentials(&joined.body);
    assert_ne!(joined.body["player_id"], created.body["player_id"]);
    assert_ne!(joined.body["token"], created.body["token"]);

    let info = send(&app, get(&format!("/api/v1/rooms/{code}"))).await;
    assert_eq!(info.body["player_count"], 2);
}

#[tokio::test]
async fn join_rejects_taken_nickname_ignoring_case() {
    let app = app_without_db();
    let code = room_code(&create_room(&app, "An").await);

    let res = join_room(&app, &code, " aN ").await;
    assert_eq!(res.status, StatusCode::CONFLICT);
    assert_eq!(error_code(&res), "nickname_taken");
}

#[tokio::test]
async fn join_rejects_when_room_is_full() {
    let app = app_without_db();
    let code = room_code(&create_room(&app, "P0").await);
    for n in 1..15 {
        let res = join_room(&app, &code, &format!("P{n}")).await;
        assert_eq!(res.status, StatusCode::CREATED, "người thứ {n}");
    }

    let res = join_room(&app, &code, "Thừa").await;
    assert_eq!(res.status, StatusCode::CONFLICT);
    assert_eq!(error_code(&res), "room_full");
}

#[tokio::test]
async fn unknown_or_malformed_room_code_is_not_found() {
    let app = app_without_db();
    let created = room_code(&create_room(&app, "An").await);
    let unknown = if created == "000000" {
        "000001"
    } else {
        "000000"
    };

    for code in [unknown, "abc", "1234567"] {
        let res = send(&app, get(&format!("/api/v1/rooms/{code}"))).await;
        assert_eq!(res.status, StatusCode::NOT_FOUND, "{code}");
        assert_eq!(error_code(&res), "not_found");

        let res = join_room(&app, code, "Bình").await;
        assert_eq!(res.status, StatusCode::NOT_FOUND, "{code}");
    }
}

#[tokio::test]
async fn nickname_rules_are_validated() {
    let app = app_without_db();
    for nickname in ["   ".to_owned(), "a".repeat(11)] {
        let res = create_room(&app, &nickname).await;
        assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY, "{nickname:?}");
        assert_eq!(error_code(&res), "validation_error");
    }
    assert_eq!(
        create_room(&app, &"ố".repeat(10)).await.status,
        StatusCode::CREATED
    );
}

#[tokio::test]
async fn create_room_rejects_malformed_payloads() {
    let app = app_without_db();

    let request = Request::post("/api/v1/rooms")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{ not json"))
        .unwrap();
    let res = send(&app, request).await;
    assert_eq!(res.status, StatusCode::BAD_REQUEST);
    assert_eq!(error_code(&res), "bad_request");

    for body in [
        json!({ "nickname": 5 }),
        json!({}),
        json!({ "nickname": "An", "is_admin": true }),
    ] {
        let res = send(&app, json(Method::POST, "/api/v1/rooms", &body)).await;
        assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY, "body: {body}");
        assert_eq!(error_code(&res), "bad_request", "body: {body}");
    }

    let request = Request::post("/api/v1/rooms")
        .body(Body::from(r#"{"nickname":"An"}"#))
        .unwrap();
    let res = send(&app, request).await;
    assert_eq!(res.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[tokio::test]
async fn oversized_body_is_rejected() {
    let app = app_without_db();
    let limit = common::http_config().body_limit_bytes;
    let body = json!({ "nickname": "a".repeat(limit) });

    let res = send(&app, json(Method::POST, "/api/v1/rooms", &body)).await;
    assert_eq!(res.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn cors_allows_only_configured_origins() {
    let app = app_without_db();
    let preflight = |origin: &str| {
        Request::builder()
            .method(Method::OPTIONS)
            .uri("/api/v1/rooms")
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .body(Body::empty())
            .unwrap()
    };

    let allowed = send(&app, preflight("http://localhost:5173")).await;
    assert_eq!(
        allowed.headers[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://localhost:5173"
    );

    let denied = send(&app, preflight("https://evil.example")).await;
    assert!(
        !denied
            .headers
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );
}
