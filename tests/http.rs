//! Test lớp HTTP không cần database: middleware, định dạng lỗi, validation.

mod common;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use common::{app_without_db, error_code, get, json, send};
use serde_json::json;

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

#[tokio::test]
async fn create_room_rejects_invalid_domain_values() {
    let app = app_without_db();
    for body in [
        json!({ "name": "   ", "max_players": 10 }),
        json!({ "name": "x".repeat(51), "max_players": 10 }),
        json!({ "name": "Làng Sói", "max_players": 4 }),
        json!({ "name": "Làng Sói", "max_players": 21 }),
    ] {
        let res = send(&app, json(Method::POST, "/api/v1/rooms", &body)).await;
        assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY, "body: {body}");
        assert_eq!(error_code(&res), "validation_error", "body: {body}");
    }
}

#[tokio::test]
async fn create_room_rejects_malformed_payloads() {
    let app = app_without_db();

    // JSON hỏng cú pháp.
    let request = Request::post("/api/v1/rooms")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{ not json"))
        .unwrap();
    let res = send(&app, request).await;
    assert_eq!(res.status, StatusCode::BAD_REQUEST);
    assert_eq!(error_code(&res), "bad_request");

    // Sai kiểu / thừa field.
    for body in [
        json!({ "name": "Làng Sói", "max_players": "mười" }),
        json!({ "name": "Làng Sói", "max_players": 10, "is_admin": true }),
    ] {
        let res = send(&app, json(Method::POST, "/api/v1/rooms", &body)).await;
        assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY, "body: {body}");
        assert_eq!(error_code(&res), "bad_request", "body: {body}");
    }

    // Thiếu Content-Type.
    let request = Request::post("/api/v1/rooms")
        .body(Body::from(r#"{"name":"a","max_players":5}"#))
        .unwrap();
    let res = send(&app, request).await;
    assert_eq!(res.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[tokio::test]
async fn oversized_body_is_rejected() {
    let app = app_without_db();
    let limit = common::http_config().body_limit_bytes;
    let body = json!({ "name": "a".repeat(limit), "max_players": 10 });

    let res = send(&app, json(Method::POST, "/api/v1/rooms", &body)).await;
    assert_eq!(res.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn invalid_path_and_query_are_rejected() {
    let app = app_without_db();

    let res = send(&app, get("/api/v1/rooms/not-a-uuid")).await;
    assert_eq!(res.status, StatusCode::BAD_REQUEST);
    assert_eq!(error_code(&res), "bad_request");

    let res = send(&app, get("/api/v1/rooms?limit=0")).await;
    assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&res), "validation_error");

    let res = send(&app, get("/api/v1/rooms?limit=-1")).await;
    assert_eq!(res.status, StatusCode::BAD_REQUEST);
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
