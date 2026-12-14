# Thành phần dùng chung

Mục tra cứu các thành phần dùng chung. Mã `.rs` không có comment hay Rustdoc, nên bất biến và giới hạn quan trọng được ghi tại đây.

## Cấu hình — [src/config.rs](../src/config.rs)

- **`Config::from_env()` / `Config::from_lookup(f)`**: đọc toàn bộ cấu hình. `from_lookup` nhận hàm tra cứu `Fn(&str) -> Option<String>` để test không phải sửa env toàn cục. Giá trị rỗng được coi như không đặt.
  - Lỗi `ConfigError::Missing(key)` hoặc `ConfigError::Invalid { key, reason }`. Không bao giờ chứa giá trị biến.
- **`Secret`**: bọc chuỗi nhạy cảm. `Debug` in ra `Secret(***)`. Chỉ gọi `expose()` đúng chỗ cần dùng, ví dụ khi mở kết nối DB.
- **`HttpConfig::default()`**: mặc định timeout 15 s, body 64 KiB, không cho cross-origin. Test dùng lại qua `tests/common`.

## Lỗi — [src/error.rs](../src/error.rs)

- **`AppError`** và **`AppResult<T>`**: kiểu trả về của mọi handler. Ánh xạ lỗi:

| Biến thể | HTTP | `code` |
| --- | --- | --- |
| `Validation(ValidationError)` | 422 | `validation_error` |
| `BadRequest { status, message }` | theo rejection (400/413/415/422) | `bad_request` |
| `NotFound(&'static str)` | 404 | `not_found` |
| `OriginNotAllowed` | 403 | `origin_not_allowed` |
| `Conflict(LobbyError)` | 409 | `room_full` \| `nickname_taken` \| `game_in_progress` |
| `Database(sqlx::Error)` | 500 | `internal_error` |
| `Internal(anyhow::Error)` | 500 | `internal_error` |

- Lỗi 5xx được log đầy đủ ở mức ERROR, client chỉ nhận thông điệp chung.
- `From<RegistryError>`: `NotFound` → 404 `not_found`, `Lobby(_)` → 409, `NoCodeAvailable` → 500.
- `From<JsonRejection | PathRejection | QueryRejection | WebSocketUpgradeRejection>` có sẵn. Trong handler, khai báo extractor dạng `Result<Json<T>, JsonRejection>` rồi dùng `?`.
- Thêm biến thể mới thì cập nhật `status_and_code`, test `maps_variants_to_status_codes` và bảng trên.

## Domain — [src/domain/](../src/domain/)

- **`ValidationError`**: lỗi dữ liệu đầu vào (hiện là nickname), hiển thị bằng tiếng Việt, trả 422.
- **`GameError`**: lỗi của bộ máy luật; bảng ánh xạ sang `code` nằm trong [game-rules.md](game-rules.md#trạng-thái-triển-khai).
- **`lobby::PlayerToken`**: token bí mật của người chơi. `Debug` in `PlayerToken(***)`; chỉ gọi `expose()` khi trả response hoặc so khớp lúc xác thực.
- **`game::player::PlayerId`**: định danh người chơi (UUID v7), dùng chung giữa lobby và ván.
- **`lobby::Lobby`**: trạng thái phòng chờ. Thứ tự `members()` chính là `seat`. Các thao tác `update_settings`, `kick`, `transfer_host`, `leave` trả `LobbyActionError` (`NotHost`, `InvalidPhase`, `InvalidTarget`, `InvalidSettings(GameError)`) và không đổi gì khi lỗi. `leave` trả `LeaveOutcome::RoomEmpty` khi người cuối cùng rời; chủ phòng rời thì người vào sớm nhất còn lại thành chủ phòng. `transfer_host` ở domain không biết ai đang kết nối: luật "chỉ nhượng cho người đang kết nối" do task phòng kiểm tra.
- **`RoomSettings::preview(players)`**: bộ vai xem trước cho lobby (`wolves`, `specials`, `villagers`, `valid`). Dưới 5 người thì tính như 5 người. `valid = false` khi bộ vai không đủ chỗ cho ít nhất 1 Dân; khi đó `villagers` là 0.

## Phòng trong RAM — [src/realtime/](../src/realtime/)

- **`RealtimeTimeouts`**: `room_idle` (mặc định 15 phút), `auth` (10 giây), `heartbeat` (60 giây). App thật dùng `RealtimeTimeouts::default()`; test truyền thời gian ngắn hơn.
- **`RoomRegistry::new(timeouts)`**: tạo registry rỗng.
- **`create(nickname)`**: sinh mã phòng không trùng, mở task phòng, trả `(RoomCode, Credentials)`. Hàm đồng bộ nhưng phải gọi bên trong tokio runtime vì có `tokio::spawn`.
- **`join(&code, nickname)`**, **`info(&code)`**: gửi lệnh tới task phòng và chờ trả lời. Phòng không tồn tại hoặc vừa đóng thì trả `RegistryError::NotFound`.
- **`contains(&code)`**, **`room_count()`**: kiểm tra phòng còn mở và đếm số phòng; đọc trực tiếp bảng phòng, không đi qua task phòng.
- **`connection::serve(socket, registry, code)`**: chạy toàn bộ vòng đời một kết nối WebSocket (chờ `auth`, heartbeat, giới hạn kích thước và tần suất). Route gọi sau khi đã kiểm tra Origin và phòng tồn tại. Hằng `connection::MAX_FRAME_BYTES` (64 KiB) là giới hạn cứng của frame. Chi tiết hành vi: [realtime-protocol.md](features/realtime-protocol.md#hành-vi-đã-triển-khai-m22).
- **`protocol`**: parse lệnh client (`protocol::parse`) và dựng message gửi xuống (`ServerMessage`). Hằng `PROTOCOL_VERSION = 1`, `MAX_TEXT_BYTES = 4096`, `MAX_REQ_ID_CHARS = 32`.

## Trạng thái app — [src/state.rs](../src/state.rs)

- **`AppState::new(db, rooms)`**: state dùng chung cho handler.
- **`with_ws_allowed_origins(&origins)`** / **`ws_origin_allowed(origin)`**: danh sách Origin được mở WebSocket. `build_router` tự nạp từ `HttpConfig::cors_allowed_origins`, nên không cần gọi tay. So khớp chính xác từng chuỗi; thiếu header `Origin` thì không được phép.

## Database — [src/db.rs](../src/db.rs)

- **`db::connect(&DatabaseConfig)`**: tạo pool và mở thử một kết nối (fail fast).
- **`db::connect_lazy(&DatabaseConfig)`**: tạo pool nhưng chưa kết nối, dùng cho test không cần DB.
- **`db::migrate(&PgPool)`** / **`db::MIGRATOR`**: chạy migration được nhúng từ `migrations/`.
- Hiện chưa có lớp `repository`; xem [project-structure.md](project-structure.md#phân-lớp).

## Server — [src/server.rs](../src/server.rs)

- **`server::build_router(AppState, &HttpConfig)`**: router đầy đủ middleware. Integration test dùng chính hàm này để test đúng cấu hình thật.
- **`server::run(Config)`**: vòng đời server (kết nối DB, migration, bind, graceful shutdown).

## Hạ tầng test — [tests/common/mod.rs](../tests/common/mod.rs)

- **`app_without_db()`**: app với pool lazy trỏ tới cổng không có DB và một `RoomRegistry` mới. Readiness trả 503 sau khoảng 0,5 s. API phòng chạy được vì không cần DB.
- **`app_with_pool(pool)`**, **`test_pool()`**: `test_pool` đọc `TEST_DATABASE_URL` (không dùng `DATABASE_URL`) và chạy migration.
- **`app_with_registry(rooms)`**: app không cần DB, dùng `RoomRegistry` do test tạo (để chỉnh timeout và gọi `create`/`join` trực tiếp).
- **`spawn_server(app) -> SocketAddr`**: chạy app trên `127.0.0.1` với cổng ngẫu nhiên. Test WebSocket cần server thật vì `oneshot` không upgrade được kết nối.
- **`send(&app, request) -> TestResponse`**: gửi request qua `oneshot`, trả về status, headers và body JSON.
- **`get(uri)`**, **`json(method, uri, &body)`**, **`error_code(&res)`**: helper dựng request và đọc `error.code`.
