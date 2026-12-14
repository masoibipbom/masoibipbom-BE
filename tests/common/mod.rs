#![allow(dead_code)]

pub mod ws_client;

use std::{net::SocketAddr, time::Duration};

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use masoibipbom::{
    config::{DatabaseConfig, HttpConfig, Secret},
    db,
    realtime::{RealtimeTimeouts, RoomRegistry},
    server::build_router,
    state::AppState,
};
use serde_json::Value;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tower::ServiceExt;

const UNREACHABLE_DB: &str = "postgres://test:test@127.0.0.1:1/test";

pub fn http_config() -> HttpConfig {
    HttpConfig {
        cors_allowed_origins: vec!["http://localhost:5173".to_owned()],
        ..HttpConfig::default()
    }
}

pub fn app_without_db() -> Router {
    app_with_pool(lazy_pool())
}

pub fn app_with_pool(pool: PgPool) -> Router {
    app_with(pool, RoomRegistry::new(RealtimeTimeouts::default()))
}

pub fn app_with_registry(rooms: RoomRegistry) -> Router {
    app_with(lazy_pool(), rooms)
}

fn app_with(pool: PgPool, rooms: RoomRegistry) -> Router {
    build_router(AppState::new(pool, rooms), &http_config()).expect("router hợp lệ")
}

fn lazy_pool() -> PgPool {
    let config = DatabaseConfig {
        url: Secret::new(UNREACHABLE_DB),
        max_connections: 1,
        acquire_timeout: Duration::from_millis(500),
        run_migrations: false,
    };
    db::connect_lazy(&config).expect("URL test hợp lệ")
}

pub async fn spawn_server(app: Router) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind cổng test");
    let addr = listener.local_addr().expect("đọc địa chỉ");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("server test chạy");
    });
    addr
}

pub async fn test_pool() -> PgPool {
    let _ = dotenvy::dotenv();
    let url = std::env::var("TEST_DATABASE_URL")
        .expect("đặt TEST_DATABASE_URL để chạy test cần database (cargo test -- --ignored)");
    let config = DatabaseConfig {
        url: Secret::new(url),
        max_connections: 2,
        acquire_timeout: Duration::from_secs(10),
        run_migrations: true,
    };
    let pool = db::connect(&config)
        .await
        .expect("kết nối TEST_DATABASE_URL");
    db::migrate(&pool).await.expect("chạy migration");
    pool
}

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

pub async fn send(app: &Router, request: Request<Body>) -> TestResponse {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("router là Infallible");

    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("đọc body")
        .to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };

    TestResponse {
        status,
        headers,
        body,
    }
}

pub fn get(uri: &str) -> Request<Body> {
    Request::get(uri)
        .body(Body::empty())
        .expect("request hợp lệ")
}

pub fn json(method: Method, uri: &str, body: &Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("request hợp lệ")
}

pub fn error_code(response: &TestResponse) -> &str {
    response.body["error"]["code"].as_str().unwrap_or_default()
}
