# masoibipbom-BE

Backend cho game **Ma Sói Bịp Bợm**, viết bằng Rust: Axum 0.8, SQLx 0.9 với PostgreSQL, Tokio.

## Tài liệu

- [Luật chơi](docs/game-rules.md): đặc tả đã chốt; bộ máy luật đã có, vòng lặp ván qua WebSocket đã xong (M3)
- [Giao thức realtime](docs/features/realtime-protocol.md): đặc tả WebSocket; đã có lobby, vòng lặp ván, tạm dừng và quyền quản trò
- [Prompt tạo video cutscene](docs/cutscene-prompt.md): bộ nhận diện chung và prompt cho 13 video
- [Cấu trúc dự án và luồng xử lý](docs/project-structure.md)
- [Triển khai lên Render](docs/deployment.md): `render.yaml`, CI/CD, biến môi trường production
- [Thành phần dùng chung](docs/shared-functions.md): cấu hình, lỗi, DB, hạ tầng test
- Tính năng:
  - [Phòng chơi](docs/features/rooms.md): `/api/v1/rooms`
  - [Chat mẫu](docs/features/quick-chat.md): câu có sẵn gửi cho cả phòng qua WebSocket
  - [Linh cảm của làng](docs/features/village-hunch.md): mỗi sáng công bố ai bị nghi nhất đêm qua
  - [Cuốn phim sự thật](docs/features/truth-film.md): gửi toàn bộ diễn biến thật khi hết ván
  - [Health check](docs/features/health-check.md): `/health/live`, `/health/ready`
  - [Lịch sử ván](docs/features/game-history.md): lưu ván đã kết thúc vào PostgreSQL
  - [Cheat code j97](docs/features/cheat-code.md): tên có `j97` được chọn vai và thấy vai mọi người, bật bằng `CHEAT_CODE_ENABLED`
  - [Secret mode (túi mù)](docs/features/secret-mode.md): mỗi ván bốc ngẫu nhiên một mode bí mật, gồm tráo tên, đổi tên giả, vòng quay ([spin-mode.md](docs/features/spin-mode.md)) và Sói Đầu Đàn đơn độc ([lone-alpha-mode.md](docs/features/lone-alpha-mode.md))
  - [Tráo tên](docs/features/shuffle-names.md): chủ phòng bật để mỗi người thấy người khác dưới tên, ảnh, ghế của người khác
- [Hướng dẫn cho AI agent và quy ước dự án](AGENTS.md)

## 1. Cài đặt môi trường

### Linux / macOS

Chỉ cần [rustup](https://rustup.rs). Phiên bản Rust được cố định trong `rust-toolchain.toml`; rustup tự cài khi chạy `cargo` lần đầu.

### Windows

Rust cần C toolchain để link và build crate có mã C (`ring`). Chọn **một** trong hai cách:

- **GNU, không cần quyền admin** (máy dev hiện tại đang dùng cách này):

  ```powershell
  winget install --id Rustlang.Rustup -e --source winget
  winget install --id BrechtSanders.WinLibs.POSIX.UCRT -e --source winget
  rustup set default-host x86_64-pc-windows-gnu
  rustup default stable-x86_64-pc-windows-gnu
  ```

- **MSVC**: cài *Visual Studio Build Tools* với workload *Desktop development with C++* (cần admin), rồi cài rustup với cấu hình mặc định.

Sau khi cài, mở terminal **mới** và kiểm tra bằng `cargo -V` và `gcc --version` (nếu dùng GNU).

### Database

Dùng PostgreSQL có sẵn (ví dụ Neon), hoặc chạy local bằng `docker compose up -d db`.

## 2. Chạy

```bash
cp .env.example .env        # rồi điền DATABASE_URL (và TEST_DATABASE_URL nếu chạy test DB)
cargo run
```

```bash
curl localhost:8080/health/ready
curl -X POST localhost:8080/api/v1/rooms \
     -H 'content-type: application/json' \
     -d '{"nickname":"An"}'
```

Danh sách biến môi trường và giá trị mặc định nằm trong [.env.example](.env.example). Cấu hình được kiểm tra ngay khi khởi động: sai là dừng kèm thông báo, không in giá trị secret.

Lưu ý khi dùng **Neon**:

- Giữ `sslmode=verify-full`.
- Chạy migration bằng host **không** có `-pooler`.
- Bỏ tham số `channel_binding` khỏi URL vì SQLx chưa hỗ trợ.

## 3. Kiểm tra chất lượng

```bash
cargo fmt --all -- --check          # định dạng
cargo clippy --all-targets          # lint
cargo test                          # unit + integration không cần DB; đồng thời sinh lại bindings/ (kiểu TypeScript cho FE)
cargo test -- --ignored             # chỉ test cần DB (đọc TEST_DATABASE_URL)
cargo test -- --include-ignored     # tất cả, giống CI
```

`TEST_DATABASE_URL` cố ý tách khỏi `DATABASE_URL` để test không vô tình ghi vào DB của app. Test DB tự chạy migration và xóa các dòng nó tạo. CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) chạy đủ các bước trên với một Postgres service.

## 4. Docker

```bash
docker compose up --build           # Postgres + API ở http://localhost:8080
docker build -t masoibipbom .       # chỉ build image
docker run --rm -p 8080:8080 -e DATABASE_URL=... masoibipbom
```

Image runtime dùng `distroless/cc`: không có shell, chạy bằng user `nonroot`, log mặc định dạng JSON.

## 5. Triển khai

Production chạy trên Render, cấu hình trong [render.yaml](render.yaml). Merge vào `main` và CI xanh thì Render tự deploy. Chi tiết: [docs/deployment.md](docs/deployment.md).

## 6. Thêm tính năng mới

Quy trình từng bước (migration → domain → repository hoặc realtime → routes → test → tài liệu) và quy ước code nằm trong [docs/project-structure.md](docs/project-structure.md#thêm-một-tính-năng-mới-ví-dụ-players) và [AGENTS.md](AGENTS.md). Mỗi tính năng cần có file tài liệu riêng trong `docs/features/`.
