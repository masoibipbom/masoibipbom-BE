mod common;

use std::time::Duration;

use common::app_with_registry;
use masoibipbom::realtime::{RealtimeTimeouts, RoomRegistry};

#[tokio::test]
async fn serve_for_manual_check() {
    let rooms = RoomRegistry::new(RealtimeTimeouts::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:5190")
        .await
        .expect("cổng trống");
    let server = async { axum::serve(listener, app_with_registry(rooms)).await };
    let _ = tokio::time::timeout(Duration::from_secs(900), server).await;
}
