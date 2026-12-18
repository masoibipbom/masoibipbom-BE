# Cấu trúc dự án

## Cây thư mục

```text
.
├── Cargo.toml / Cargo.lock    # dependency; lockfile được commit vì đây là ứng dụng
├── rust-toolchain.toml        # cố định Rust 1.100 + rustfmt/clippy
├── build.rs                   # rebuild khi migrations/ đổi (migration được nhúng vào binary)
├── .cargo/config.toml         # biến môi trường cho ts-rs khi chạy test (thư mục xuất, số nguyên lớn → number)
├── bindings/                  # kiểu TypeScript cho FE, sinh bởi `cargo test` (ts-rs); được commit, không sửa tay
├── .env.example               # mẫu biến môi trường; .env thật bị git ignore
├── migrations/                # SQL migration của SQLx: <YYYYMMDDHHMMSS>_<ten>.sql
├── src/
│   ├── main.rs                # entrypoint: nạp .env → Config → telemetry → server::run
│   ├── lib.rs                 # khai báo module để integration test dùng lại
│   ├── config.rs              # đọc + kiểm tra biến môi trường; Secret che giá trị nhạy cảm
│   ├── telemetry.rs           # khởi tạo tracing (pretty / json, RUST_LOG)
│   ├── server.rs              # lắp router + middleware, nối bộ ghi lịch sử, bind, graceful shutdown
│   ├── state.rs               # AppState dùng chung (PgPool, RoomRegistry)
│   ├── db.rs                  # tạo pool, MIGRATOR, chạy migration
│   ├── error.rs               # AppError → JSON lỗi chuẩn + mã HTTP
│   ├── domain/                # quy tắc nghiệp vụ thuần, không biết HTTP/SQL
│   │   ├── mod.rs             #   ValidationError
│   │   ├── disguise.rs        #   Disguise, Lens: bản tráo danh tính cho chế độ tráo tên
│   │   ├── secret.rs          #   túi mù: SecretMode, SecretPool, SecretRun, FakeNames, FAKE_NAMES
│   │   ├── game/              #   bộ máy luật chơi, xem docs/game-rules.md
│   │   │   ├── mod.rs         #     GameError
│   │   │   ├── flow.rs        #     chuyển pha, bỏ phiếu, chết dây chuyền (người yêu, Thợ săn), điều kiện thắng
│   │   │   ├── log.rs         #     LogEntry: nhật ký ván (đêm, phiếu, cặp đôi, mục tiêu của Thợ săn người)
│   │   │   ├── player.rs      #     PlayerId
│   │   │   ├── role.rs        #     Role, Alignment, RoleToggles
│   │   │   ├── settings.rs    #     RoomSettings, bộ vai gợi ý, RoleSetup
│   │   │   ├── state.rs       #     Game, Phase: chia vai, trạng thái người chơi
│   │   │   └── night.rs       #     các bước đêm, prompt, thao tác giả, tổng kết đêm
│   │   ├── face.rs            #   FacePhoto, Face: ảnh mặt JPEG của người chơi
│   │   ├── history.rs         #   GameRecord: bản ghi ván đã kết thúc để lưu DB
│   │   └── lobby.rs           #   Nickname, RoomCode, PlayerToken, Lobby (thành viên, ảnh mặt, kick, rời, nhượng host, chọn vai cheat j97, bắt đầu/kết thúc ván)
│   ├── repository/            # SQL, nhận impl PgExecutor
│   │   └── games.rs           #   ghi games, game_players, game_events
│   ├── service/               # logic nhiều bước quanh DB
│   │   └── history.rs         #   task nền lưu lịch sử ván: transaction, thử lại
│   ├── realtime/              # phòng trong RAM + WebSocket, xem docs/features/realtime-protocol.md
│   │   ├── mod.rs             #   RoomRegistry, RealtimeTimeouts, Session, GameArchive
│   │   ├── room.rs            #   task của từng phòng: lệnh, quyền quản trò, kết nối, broadcast state, đồng hồ ván, đồng hồ xóa phòng
│   │   ├── game.rs            #   GameSession: đồng hồ ván, tạm dừng/chơi tiếp, ánh xạ sự kiện → cutscene
│   │   ├── chat.rs            #   ChatPhrase: danh sách câu chat mẫu
│   │   ├── film.rs            #   FilmView: diễn biến thật gửi khi hết ván
│   │   ├── connection.rs      #   vòng đời một kết nối WS: auth, heartbeat, giới hạn kích thước/tần suất
│   │   ├── protocol.rs        #   parse lệnh client, message server, mã lỗi, mã đóng
│   │   └── view.rs            #   dựng state theo góc nhìn từng người (ẩn vai, prompt, bảng quản trò)
│   └── routes/                # lớp HTTP: route, DTO, handler
│       ├── mod.rs             #   ghép router, nest /api/v1, fallback 404
│       ├── health.rs          #   /health/live, /health/ready
│       └── rooms.rs           #   /api/v1/rooms, ảnh mặt /face và upgrade /api/v1/rooms/{code}/ws
├── tests/
│   ├── common/mod.rs          # helper: dựng app, chạy server thật, gửi request, đọc JSON
│   ├── common/ws_client.rs    # client WebSocket cho test: TestServer, send, next_of, wait_state
│   ├── http.rs                # test HTTP không cần DB
│   ├── faces.rs               # test HTTP ảnh mặt người chơi, không cần DB
│   ├── cheat_code.rs          # test WebSocket cheat code j97, không cần DB
│   ├── secret_mode.rs         # chơi mỗi mode túi mù một ván, không cần DB
│   ├── ws.rs                  # test WebSocket lobby trên server thật, không cần DB
│   ├── game.rs                # nhiều client giả chơi trọn ván với đồng hồ chạy nhanh, không cần DB
│   ├── health_db.rs           # test với PostgreSQL thật (#[ignore] mặc định)
│   └── history_db.rs          # lưu lịch sử ván vào PostgreSQL thật (#[ignore] mặc định)
├── docs/                      # tài liệu chi tiết (file này, shared-functions, features/; plans/ là kế hoạch chưa triển khai)
├── Dockerfile                 # multi-stage → distroless/cc, user nonroot
├── docker-compose.yml         # Postgres local (+ API)
├── render.yaml                # Render Blueprint: service production, auto-deploy sau khi CI xanh (docs/deployment.md)
└── .github/workflows/
    ├── ci.yml                 # fmt + clippy + test (kèm Postgres service)
    └── auto-assign.yml        # tự gán issue mới cho tykyfatkie
```

## Phân lớp

```mermaid
flowchart LR
    routes["routes (HTTP)"] --> realtime["realtime (phòng trong RAM)"]
    routes --> domain["domain (nghiệp vụ)"]
    realtime --> domain
    realtime -. "GameRecord qua kênh GameArchive" .-> service["service::history (task nền)"]
    service --> repository["repository (SQL)"]
    repository --> domain
    service --> domain
```

- **`domain`**: không import `axum`, `sqlx`, `tokio` hay các lớp khác. Giá trị chỉ được tạo qua constructor có kiểm tra, nên nhận được kiểu domain là tin được bất biến. Được dùng `rand` để sinh mã phòng, token, chia vai.
- **`realtime`**: giữ phòng trong RAM. Mỗi phòng một tokio task nhận lệnh qua mpsc; `RoomRegistry` ánh xạ mã phòng sang kênh lệnh. Mỗi kết nối WebSocket chạy trong task riêng (`connection.rs`): gửi lệnh vào kênh của phòng, nhận message gửi xuống qua một mpsc riêng của kết nối. Chỉ task phòng được sửa `Lobby` và ván (`GameSession`), nên không cần khóa. Đồng hồ ván cũng chạy trong task phòng: vòng `tokio::select!` chờ lệnh, mốc `GameSession::next_wake()` và đồng hồ xóa phòng.
- **`routes`**: parse input → tạo kiểu domain → gọi `realtime` → trả DTO. DTO (`*Request`, `*Response`) tách khỏi kiểu domain.
- **`repository`**: SQL thuần, mỗi hàm nhận `impl PgExecutor`. Hiện chỉ có [games.rs](../src/repository/games.rs) để ghi lịch sử ván (M4). Chưa có hàm đọc nên chưa có struct `*Row`; khi thêm hàm đọc thì theo quy ước AGENTS.md: đọc vào `*Row` rồi `TryFrom` sang domain.
- **`service`**: chỉ có [history.rs](../src/service/history.rs), vì lưu một ván là transaction ghi 3 bảng, kèm task nền và thử lại. `realtime` không gọi `service` hay `repository`: task phòng chỉ đẩy `GameRecord` vào kênh `GameArchive`, còn `server::run` nối kênh đó với bộ ghi. Nhờ vậy `realtime` không phụ thuộc `sqlx`.

## Luồng khởi động

1. `main` nạp `.env` (nếu có), gọi `Config::from_env()`. Thiếu hoặc sai biến thì dừng với thông báo, không in giá trị.
2. `telemetry::init` đăng ký subscriber theo `LOG_FORMAT` và `RUST_LOG`.
3. `server::run` kết nối DB (fail fast), chạy migration nếu `DATABASE_RUN_MIGRATIONS=true`, mở task ghi lịch sử ván (`service::history::spawn_writer`) và tạo `RoomRegistry::with_archive` nối vào task đó (kèm `with_cheat_code` theo `CHEAT_CODE_ENABLED`), dựng router, bind `APP_HOST:APP_PORT`.
4. Khi nhận Ctrl+C hoặc SIGTERM: ngừng nhận kết nối mới, chờ request đang chạy, dừng task ghi lịch sử, đóng pool. Các phòng trong RAM và bản ghi lịch sử chưa ghi xong mất theo tiến trình.

## Luồng một request

Middleware xếp từ ngoài vào trong, xem `build_router` trong [src/server.rs](../src/server.rs):

1. `SetRequestId`: sinh `x-request-id` (UUID) nếu client không gửi.
2. `Trace`: mở span `http_request` gồm method, path, request_id; log response ở mức INFO.
3. `PropagateRequestId`: trả `x-request-id` về client.
4. `CatchPanic`: panic trong handler thành 500 JSON `internal_error`.
5. `Cors`: chỉ các origin trong `CORS_ALLOWED_ORIGINS`.
6. `Timeout`: quá `HTTP_REQUEST_TIMEOUT_SECS` thì trả 408.
7. `RequestBodyLimit`: body vượt `HTTP_BODY_LIMIT_BYTES` thì trả 413.
8. Router → handler → `AppResult<T>`. Lỗi được đổi sang JSON bởi `AppError::into_response`.

## Thêm một tính năng mới (ví dụ `players`)

Quy trình dưới đây dành cho tính năng lưu DB; [game-history.md](features/game-history.md) là ví dụ thật. Tính năng chỉ chạy trong RAM thì bỏ qua bước 1 và 3, đặt trạng thái và tác vụ nền trong `src/realtime/`.

1. **Migration**: tạo file mới `migrations/<YYYYMMDDHHMMSS>_create_players.sql`. Thêm ràng buộc `CHECK` khớp quy tắc domain. Không sửa migration đã áp dụng.
2. **Domain**: viết `src/domain/player.rs` gồm kiểu có kiểm tra và unit test. Thêm biến thể vào `ValidationError` nếu cần.
3. **Repository**: viết `src/repository/player.rs` gồm `PlayerRow`, `TryFrom<PlayerRow> for Player` và các hàm query. SQL viết dạng literal, ghép cột bằng `concat!`, giá trị truyền qua `.bind`.
4. **Routes**: viết `src/routes/players.rs` gồm DTO, handler và `pub fn router()`. Sau đó gọi `.merge(players::router())` trong `api_v1()`.
5. **Test**:
   - Case không cần DB: thêm vào `tests/http.rs` hoặc một file mới.
   - Case cần DB: đặt trong file `tests/*_db.rs`, đánh dấu `#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]` và tự dọn dữ liệu.
6. **Tài liệu**:
   - Viết `docs/features/players.md`.
   - Cập nhật cây thư mục ở trên và [shared-functions.md](shared-functions.md) nếu có thành phần dùng chung mới.
   - Thêm link vào README.
