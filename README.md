# masoibipbom-BE

Backend cho game **Ma Sói Bịp Bợm**, viết bằng Rust.

| Thành phần   | Lựa chọn                                                         |
|--------------|------------------------------------------------------------------|
| Ngôn ngữ     | Rust 1.100 (edition 2024), cố định qua `rust-toolchain.toml`     |
| Web          | [Axum 0.8](https://docs.rs/axum) + [tower-http 0.7](https://docs.rs/tower-http) trên Tokio |
| Database     | PostgreSQL qua [SQLx 0.9](https://docs.rs/sqlx) (TLS bằng rustls) |
| Log/Trace    | `tracing` + `tracing-subscriber` (pretty hoặc JSON)               |
| Lỗi          | `thiserror` cho lỗi có kiểu, `anyhow` cho lỗi khởi động            |

---

## 1. Cài đặt môi trường

### Linux / macOS
Chỉ cần [rustup](https://rustup.rs). Lần đầu chạy `cargo` trong repo, rustup tự cài đúng phiên bản theo `rust-toolchain.toml`.

### Windows
Rust cần C toolchain để link và build crate có mã C (`ring`). Chọn **một** trong hai:

- **GNU (không cần quyền admin)** — cách máy dev hiện tại đang dùng:
  ```powershell
  winget install --id Rustlang.Rustup -e --source winget
  winget install --id BrechtSanders.WinLibs.POSIX.UCRT -e --source winget   # GCC, dlltool, as
  rustup set default-host x86_64-pc-windows-gnu
  rustup default stable-x86_64-pc-windows-gnu
  ```
- **MSVC**: cài *Visual Studio Build Tools* với workload *Desktop development with C++* (cần admin), rồi cài rustup mặc định.

Mở terminal **mới** sau khi cài để PATH có hiệu lực, kiểm tra bằng `cargo -V` và `gcc --version` (nếu dùng GNU).

### Database
- Dùng PostgreSQL có sẵn (ví dụ Neon), **hoặc**
- Chạy local bằng Docker: `docker compose up -d db`.

---

## 2. Chạy nhanh

```bash
cp .env.example .env        # rồi sửa DATABASE_URL (và TEST_DATABASE_URL nếu chạy test DB)
cargo run                   # migration tự chạy nếu DATABASE_RUN_MIGRATIONS=true
```

```bash
curl localhost:8080/health/ready
curl -X POST localhost:8080/api/v1/rooms \
     -H 'content-type: application/json' \
     -d '{"name":"Làng Sói","max_players":12}'
```

---

## 3. Cấu trúc thư mục

```
.
├── Cargo.toml / Cargo.lock    # dependency (lockfile được commit vì đây là ứng dụng)
├── rust-toolchain.toml        # cố định phiên bản Rust + rustfmt/clippy
├── build.rs                   # rebuild khi migrations/ đổi (vì migration được nhúng vào binary)
├── .env.example               # mẫu biến môi trường — .env thật KHÔNG commit
├── migrations/                # SQL migration của SQLx: <timestamp>_<tên>.sql
├── src/
│   ├── main.rs                # entrypoint: nạp .env → Config → telemetry → server::run
│   ├── lib.rs                 # khai báo module (để integration test dùng lại được)
│   ├── config.rs              # đọc + kiểm tra biến môi trường, Secret che giá trị nhạy cảm
│   ├── telemetry.rs           # khởi tạo tracing (pretty / json, RUST_LOG)
│   ├── server.rs              # router + middleware, bind, graceful shutdown
│   ├── state.rs               # AppState dùng chung (PgPool)
│   ├── db.rs                  # tạo pool, chạy migration
│   ├── error.rs               # AppError → JSON lỗi chuẩn + mã HTTP
│   ├── domain/                # quy tắc nghiệp vụ thuần (không biết HTTP/SQL)
│   │   ├── mod.rs             #   ValidationError
│   │   ├── pagination.rs      #   Page (limit/offset có giới hạn)
│   │   └── room.rs            #   RoomName, MaxPlayers, RoomStatus, NewRoom, Room
│   ├── repository/            # truy cập PostgreSQL (SQLx, query có tham số)
│   │   └── room.rs
│   └── routes/                # lớp HTTP: route, DTO, handler
│       ├── mod.rs             #   ghép router, /api/v1, fallback 404
│       ├── health.rs          #   /health/live, /health/ready
│       └── rooms.rs           #   /api/v1/rooms
├── tests/
│   ├── common/mod.rs          # helper: dựng app, gửi request, đọc JSON
│   ├── http.rs                # test HTTP không cần DB (middleware, lỗi, validation)
│   └── rooms_db.rs            # test với PostgreSQL thật (#[ignore] mặc định)
├── Dockerfile                 # multi-stage → distroless, chạy nonroot
├── docker-compose.yml         # Postgres local (+ API)
└── .github/workflows/ci.yml   # fmt + clippy + test (kèm Postgres service)
```

### Luồng phụ thuộc giữa các lớp

```
routes  ──►  domain  ◄──  repository
   │                          ▲
   └──────────────────────────┘
```

- **`domain`** không import gì từ `routes`, `repository`, `axum` hay `sqlx`. Giá trị domain chỉ tạo được qua constructor có kiểm tra (`RoomName::parse`, `MaxPlayers::new`…), nên đã cầm được kiểu domain là tin được dữ liệu hợp lệ.
- **`repository`** nhận `impl PgExecutor` (dùng được với pool lẫn transaction), đọc vào struct `*Row` rồi chuyển sang kiểu domain.
- **`routes`** parse input → tạo kiểu domain → gọi repository → trả DTO. DTO (`*Request`, `*Response`) tách khỏi kiểu domain để đổi API không kéo theo đổi nghiệp vụ.
- Khi logic nghiệp vụ của một tính năng phình ra (nhiều bước, transaction, gọi dịch vụ ngoài), tách thêm `src/service/<feature>.rs` giữa `routes` và `repository`. Không cần làm trước khi có nhu cầu thật.

---

## 4. Thêm một tính năng mới (ví dụ `players`)

1. **Migration**: tạo `migrations/<YYYYMMDDHHMMSS>_create_players.sql` (hoặc `sqlx migrate add create_players` nếu có `sqlx-cli`). Thêm ràng buộc `CHECK` khớp quy tắc domain.
2. **Domain**: `src/domain/player.rs` — kiểu có kiểm tra + unit test; thêm biến thể vào `ValidationError` nếu cần.
3. **Repository**: `src/repository/player.rs` — struct `PlayerRow`, `TryFrom<PlayerRow> for Player`, các hàm query. SQL phải là literal (`&'static str`); dùng `concat!` để ghép cột, **không** `format!` đầu vào người dùng.
4. **Routes**: `src/routes/players.rs` — DTO + handler + `pub fn router()`, rồi `.merge(players::router())` trong `api_v1()`.
5. **Test**: case không cần DB vào `tests/http.rs` (hoặc file mới); case cần DB vào file `tests/*_db.rs` với `#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]` và tự dọn dữ liệu.

---

## 5. API

### Định dạng lỗi chung

```json
{ "error": { "code": "validation_error", "message": "tên phòng không được để trống" } }
```

| HTTP | `code`             | Khi nào                                                     |
|------|--------------------|-------------------------------------------------------------|
| 400 / 415 / 422 | `bad_request` | JSON hỏng, sai kiểu, thừa field, path/query sai định dạng |
| 413  | *(body rỗng)*      | Body vượt `HTTP_BODY_LIMIT_BYTES`                            |
| 408  | *(body rỗng)*      | Xử lý quá `HTTP_REQUEST_TIMEOUT_SECS`                        |
| 404  | `not_found`        | Route hoặc tài nguyên không tồn tại                          |
| 422  | `validation_error` | Vi phạm quy tắc nghiệp vụ                                   |
| 500  | `internal_error`   | Lỗi nội bộ — chi tiết chỉ nằm trong log, không trả cho client |

`code` là hợp đồng ổn định cho client; `message` có thể thay đổi.
Mọi response có header `x-request-id` (sinh mới hoặc giữ nguyên nếu client gửi lên) để đối chiếu log.

### Endpoint

| Method | Path                 | Mô tả |
|--------|----------------------|-------|
| GET    | `/health/live`       | Tiến trình còn sống → `200 {"status":"ok"}` |
| GET    | `/health/ready`      | DB phản hồi → `200`, ngược lại `503 {"status":"unavailable"}` |
| POST   | `/api/v1/rooms`      | Tạo phòng. Body `{"name": string(1..=50 ký tự), "max_players": 5..=20}` → `201` + header `Location` |
| GET    | `/api/v1/rooms`      | Danh sách, mới nhất trước. Query `limit` (1..=100, mặc định 20), `offset` (mặc định 0) |
| GET    | `/api/v1/rooms/{id}` | Chi tiết phòng theo UUID |

Ví dụ response phòng:

```json
{
  "id": "019b1a2e-7c4d-7f00-9a1b-3c2d4e5f6a7b",
  "name": "Làng Sói",
  "max_players": 12,
  "status": "waiting",
  "created_at": "2026-12-14T02:53:25.777595Z"
}
```

---

## 6. Cấu hình

Đọc từ biến môi trường (dev: file `.env`), kiểm tra ngay khi khởi động — sai là dừng với thông báo rõ ràng, **không** in giá trị secret. Danh sách đầy đủ và mặc định: [.env.example](.env.example).

Ghi chú khi dùng **Neon**:
- Phải có `sslmode=verify-full` (hoặc `require`).
- Migration cần kết nối **trực tiếp** (host không có `-pooler`) vì SQLx dùng advisory lock theo session. Nếu app chạy qua pooler, hãy chạy migration riêng bằng URL trực tiếp và đặt `DATABASE_RUN_MIGRATIONS=false` cho app.
- SQLx chưa hỗ trợ `channel_binding`; bỏ tham số này khỏi URL.

---

## 7. Kiểm tra chất lượng

```bash
cargo fmt --all -- --check          # định dạng
cargo clippy --all-targets          # lint
cargo test                          # unit + integration không cần DB
cargo test -- --ignored             # chỉ test cần DB (đọc TEST_DATABASE_URL)
cargo test -- --include-ignored     # tất cả
```

`TEST_DATABASE_URL` cố ý tách khỏi `DATABASE_URL` để test không vô tình ghi vào DB của app. Test DB tự chạy migration và xóa các dòng nó tạo.

CI (`.github/workflows/ci.yml`) chạy đủ các bước trên với Postgres service.

---

## 8. Docker

```bash
docker compose up --build           # Postgres + API ở http://localhost:8080
# hoặc chỉ build image:
docker build -t masoibipbom .
docker run --rm -p 8080:8080 -e DATABASE_URL=... masoibipbom
```

Image runtime là `distroless/cc` (không shell, user `nonroot`), log mặc định dạng JSON.

---

## 9. Quy ước

- Không `unwrap()`/`expect()` trong luồng chạy thường; dùng `?` với lỗi có ngữ cảnh. Được dùng trong test.
- Không log secret, token, mật khẩu hay payload nhạy cảm. Bọc giá trị nhạy cảm trong `config::Secret`.
- SQL luôn có tham số (`.bind`). Không giữ transaction khi gọi mạng ra ngoài.
- Thông điệp lỗi/log viết tiếng Việt; `code` lỗi, tên field JSON và tên route dùng tiếng Anh `snake_case`.
- Thay đổi hợp đồng API → cập nhật mục 5 của README.
- Trước khi commit: `cargo fmt --all && cargo clippy --all-targets && cargo test`.
