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
| `Conflict(LobbyError)` | 409 | `room_full` \| `nickname_taken` \| `game_in_progress` |
| `Database(sqlx::Error)` | 500 | `internal_error` |
| `Internal(anyhow::Error)` | 500 | `internal_error` |

- Lỗi 5xx được log đầy đủ ở mức ERROR, client chỉ nhận thông điệp chung.
- `From<RegistryError>`: `NotFound` → 404 `not_found`, `Lobby(_)` → 409, `NoCodeAvailable` → 500.
- `From<JsonRejection | PathRejection | QueryRejection>` có sẵn. Trong handler, khai báo extractor dạng `Result<Json<T>, JsonRejection>` rồi dùng `?`.
- Thêm biến thể mới thì cập nhật `status_and_code`, test `maps_variants_to_status_codes` và bảng trên.

## Domain — [src/domain/](../src/domain/)

- **`ValidationError`**: lỗi dữ liệu đầu vào (hiện là nickname), hiển thị bằng tiếng Việt, trả 422.
- **`GameError`**: lỗi của bộ máy luật; bảng ánh xạ sang `code` nằm trong [game-rules.md](game-rules.md#trạng-thái-triển-khai).
- **`lobby::PlayerToken`**: token bí mật của người chơi. `Debug` in `PlayerToken(***)`; chỉ gọi `expose()` khi trả response hoặc so khớp lúc xác thực.
- **`game::player::PlayerId`**: định danh người chơi (UUID v7), dùng chung giữa lobby và ván.

## Phòng trong RAM — [src/realtime/mod.rs](../src/realtime/mod.rs)

- **`RoomRegistry::new(idle_timeout)`**: tạo registry rỗng. App thật dùng `ROOM_IDLE_TIMEOUT` (15 phút); test có thể truyền thời gian ngắn hơn.
- **`create(nickname)`**: sinh mã phòng không trùng, mở task phòng, trả `(RoomCode, Credentials)`. Hàm đồng bộ nhưng phải gọi bên trong tokio runtime vì có `tokio::spawn`.
- **`join(&code, nickname)`**, **`info(&code)`**: gửi lệnh tới task phòng và chờ trả lời. Phòng không tồn tại hoặc vừa đóng thì trả `RegistryError::NotFound`.
- **`room_count()`**: số phòng đang mở.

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
- **`send(&app, request) -> TestResponse`**: gửi request qua `oneshot`, trả về status, headers và body JSON.
- **`get(uri)`**, **`json(method, uri, &body)`**, **`error_code(&res)`**: helper dựng request và đọc `error.code`.
