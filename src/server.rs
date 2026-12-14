//! Lắp router + middleware và vòng đời HTTP server (khởi động, graceful shutdown).

use std::any::Any;

use anyhow::Context;
use axum::{
    Router,
    body::Body,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Method, Request, Response, StatusCode, header},
    response::IntoResponse,
};
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::CorsLayer,
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, RequestId, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::{Level, Span};

use crate::{
    config::{Config, HttpConfig},
    db,
    error::AppError,
    routes,
    state::AppState,
};

/// Chạy server cho tới khi nhận tín hiệu dừng.
pub async fn run(config: Config) -> anyhow::Result<()> {
    let pool = db::connect(&config.database)
        .await
        .context("không kết nối được PostgreSQL")?;

    if config.database.run_migrations {
        db::migrate(&pool)
            .await
            .context("chạy migration thất bại")?;
        tracing::info!("đã áp dụng migration");
    }

    let app = build_router(AppState::new(pool.clone()), &config.http)?;

    let addr = config.socket_addr();
    let listener = TcpListener::bind(addr)
        .await
        .with_context(|| format!("không bind được địa chỉ {addr}"))?;
    tracing::info!(%addr, "server đang lắng nghe");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("HTTP server dừng bất thường")?;

    pool.close().await;
    tracing::info!("server đã dừng");
    Ok(())
}

/// Router đầy đủ middleware. Được export để integration test dùng chung cấu hình thật.
pub fn build_router(state: AppState, http: &HttpConfig) -> anyhow::Result<Router> {
    let x_request_id = HeaderName::from_static("x-request-id");

    // ServiceBuilder: lớp khai báo trước bọc ngoài cùng (chạy trước với request).
    let middleware = ServiceBuilder::new()
        .layer(SetRequestIdLayer::new(
            x_request_id.clone(),
            MakeRequestUuid,
        ))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(make_span)
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(PropagateRequestIdLayer::new(x_request_id))
        .layer(CatchPanicLayer::custom(handle_panic))
        .layer(cors_layer(&http.cors_allowed_origins)?)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            http.request_timeout,
        ))
        .layer(RequestBodyLimitLayer::new(http.body_limit_bytes));

    Ok(routes::router()
        .with_state(state)
        // Giới hạn body do RequestBodyLimitLayer quản lý thống nhất cho mọi route.
        .layer(DefaultBodyLimit::disable())
        .layer(middleware))
}

fn cors_layer(origins: &[String]) -> anyhow::Result<CorsLayer> {
    let origins = origins
        .iter()
        .map(|origin| {
            HeaderValue::from_str(origin)
                .with_context(|| format!("CORS origin không hợp lệ: {origin}"))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    // Danh sách rỗng => không cho phép cross-origin nào.
    Ok(CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]))
}

/// Span cho mỗi request: chỉ ghi method, path và request id (không ghi query/body/header nhạy cảm).
fn make_span(request: &Request<Body>) -> Span {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .and_then(|id| id.header_value().to_str().ok())
        .unwrap_or("-");

    tracing::info_span!(
        "http_request",
        method = %request.method(),
        path = %request.uri().path(),
        request_id = %request_id,
    )
}

fn handle_panic(panic: Box<dyn Any + Send + 'static>) -> Response<Body> {
    let detail = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or("không rõ nguyên nhân");

    AppError::Internal(anyhow::anyhow!("handler panic: {detail}")).into_response()
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "không lắng nghe được Ctrl+C");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut sigterm) => {
                sigterm.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "không lắng nghe được SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("nhận tín hiệu dừng, đang graceful shutdown");
}
