mod common;

use axum::http::StatusCode;
use common::{app_with_pool, get, send, test_pool};

#[tokio::test]
#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]
async fn readiness_is_ok_with_database() {
    let app = app_with_pool(test_pool().await);

    let res = send(&app, get("/health/ready")).await;
    assert_eq!(res.status, StatusCode::OK);
}
