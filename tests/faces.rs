mod common;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use common::{TestResponse, app_without_db, error_code, json, send};
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;

const FACE_LIMIT: usize = 32 * 1024;

struct Player {
    id: String,
    token: String,
}

fn jpeg(len: usize) -> Vec<u8> {
    let mut bytes = vec![0x42; len];
    bytes[..3].copy_from_slice(&[0xFF, 0xD8, 0xFF]);
    bytes[len - 2..].copy_from_slice(&[0xFF, 0xD9]);
    bytes
}

fn player(res: &TestResponse) -> Player {
    Player {
        id: res.body["player_id"]
            .as_str()
            .expect("có player_id")
            .to_owned(),
        token: res.body["token"].as_str().expect("có token").to_owned(),
    }
}

async fn room_with_two(app: &Router) -> (String, Player, Player) {
    let created = send(
        app,
        json(Method::POST, "/api/v1/rooms", &json!({ "nickname": "An" })),
    )
    .await;
    let code = created.body["code"].as_str().expect("có mã").to_owned();
    let joined = send(
        app,
        json(
            Method::POST,
            &format!("/api/v1/rooms/{code}/players"),
            &json!({ "nickname": "Bình" }),
        ),
    )
    .await;
    (code, player(&created), player(&joined))
}

fn upload(code: &str, token: Option<&str>, content_type: &str, body: Vec<u8>) -> Request<Body> {
    let mut builder = Request::put(format!("/api/v1/rooms/{code}/face"))
        .header(header::CONTENT_TYPE, content_type);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(Body::from(body)).expect("request hợp lệ")
}

fn download(code: &str, player_id: &str, token: &str) -> Request<Body> {
    Request::get(format!("/api/v1/rooms/{code}/players/{player_id}/face"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .expect("request hợp lệ")
}

fn remove(code: &str, token: &str) -> Request<Body> {
    Request::delete(format!("/api/v1/rooms/{code}/face"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .expect("request hợp lệ")
}

async fn raw(app: &Router, request: Request<Body>) -> (StatusCode, header::HeaderMap, Vec<u8>) {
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
        .to_bytes()
        .to_vec();
    (status, headers, bytes)
}

#[tokio::test]
async fn member_uploads_and_others_download_then_delete() {
    let app = app_without_db();
    let (code, host, guest) = room_with_two(&app).await;
    let photo = jpeg(2048);

    let res = send(
        &app,
        upload(&code, Some(&host.token), "image/jpeg", photo.clone()),
    )
    .await;
    assert_eq!(res.status, StatusCode::NO_CONTENT, "{:?}", res.body);

    let (status, headers, body) = raw(&app, download(&code, &host.id, &guest.token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(headers[header::CACHE_CONTROL], "private, no-store");
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(body, photo);

    let res = send(&app, download(&code, &guest.id, &host.token)).await;
    assert_eq!(res.status, StatusCode::NOT_FOUND);
    assert_eq!(error_code(&res), "not_found");

    let res = send(&app, remove(&code, &host.token)).await;
    assert_eq!(res.status, StatusCode::NO_CONTENT);
    let res = send(&app, download(&code, &host.id, &guest.token)).await;
    assert_eq!(res.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn face_requires_token_of_the_same_room() {
    let app = app_without_db();
    let (code, host, _) = room_with_two(&app).await;
    let (other_code, other, _) = room_with_two(&app).await;
    assert_ne!(code, other_code);

    for token in [None, Some("sai"), Some(other.token.as_str())] {
        let res = send(&app, upload(&code, token, "image/jpeg", jpeg(64))).await;
        assert_eq!(res.status, StatusCode::UNAUTHORIZED, "{token:?}");
        assert_eq!(error_code(&res), "unauthorized");
    }

    let res = send(
        &app,
        upload(&code, Some(&host.token), "image/jpeg", jpeg(64)),
    )
    .await;
    assert_eq!(res.status, StatusCode::NO_CONTENT);
    let res = send(&app, download(&code, &host.id, &other.token)).await;
    assert_eq!(res.status, StatusCode::UNAUTHORIZED);
    let res = send(&app, remove(&code, "sai")).await;
    assert_eq!(res.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn face_upload_validates_content() {
    let app = app_without_db();
    let (code, host, _) = room_with_two(&app).await;
    let token = Some(host.token.as_str());

    let res = send(&app, upload(&code, token, "image/png", jpeg(64))).await;
    assert_eq!(res.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(error_code(&res), "bad_request");

    let res = send(
        &app,
        upload(&code, token, "image/jpeg", vec![0x89, b'P', 0]),
    )
    .await;
    assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&res), "validation_error");

    let res = send(
        &app,
        upload(&code, token, "image/jpeg", jpeg(FACE_LIMIT + 1)),
    )
    .await;
    assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&res), "validation_error");

    let limit = common::http_config().body_limit_bytes;
    let res = send(&app, upload(&code, token, "image/jpeg", jpeg(limit + 1))).await;
    assert_eq!(res.status, StatusCode::PAYLOAD_TOO_LARGE);

    let res = send(
        &app,
        upload(&code, token, "image/jpeg; charset=binary", jpeg(FACE_LIMIT)),
    )
    .await;
    assert_eq!(res.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn face_routes_reject_unknown_room_or_player() {
    let app = app_without_db();
    let (code, host, _) = room_with_two(&app).await;
    let unknown = if code == "000000" { "000001" } else { "000000" };

    let res = send(
        &app,
        upload(unknown, Some(&host.token), "image/jpeg", jpeg(64)),
    )
    .await;
    assert_eq!(res.status, StatusCode::NOT_FOUND);
    for player_id in ["khong-phai-uuid", "019b1a2e-7c4d-7f00-9a1b-3c2d4e5f6a7b"] {
        let res = send(&app, download(&code, player_id, &host.token)).await;
        assert_eq!(res.status, StatusCode::NOT_FOUND, "{player_id}");
    }
}
