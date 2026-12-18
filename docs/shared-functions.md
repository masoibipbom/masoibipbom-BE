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
| `Face(FaceError)` | 401 / 409 / 404 | `unauthorized` \| `not_in_lobby` \| `not_found` |
| `Database(sqlx::Error)` | 500 | `internal_error` |
| `Internal(anyhow::Error)` | 500 | `internal_error` |

- Lỗi 5xx được log đầy đủ ở mức ERROR, client chỉ nhận thông điệp chung.
- `From<RegistryError>`: `NotFound` → 404 `not_found`, `Lobby(_)` → 409, `Face(_)` → `AppError::Face`, `NoCodeAvailable` → 500.
- `From<BytesRejection | JsonRejection | PathRejection | QueryRejection | WebSocketUpgradeRejection>` có sẵn. Trong handler, khai báo extractor dạng `Result<Json<T>, JsonRejection>` rồi dùng `?`.
- `code` là enum `HttpErrorCode` (serialize dạng `snake_case`); body lỗi là `ErrorBody`, sinh kiểu TypeScript tên `HttpErrorBody`.
- Thêm biến thể mới thì cập nhật `status_and_code`, `HttpErrorCode`, các test `maps_variants_to_status_codes`, `http_error_codes_serialize_as_contract_strings` và bảng trên.

## Kiểu TypeScript cho FE — crate `ts-rs`

FE (repo `masoibipbom-FE`) không tự viết kiểu cho hợp đồng với server mà dùng file `.ts` do `ts-rs` 12.0.1 sinh ra từ struct Rust (anh trai chốt ngày 2026-12-14).

- `ts-rs` chỉ là **dev-dependency**. Derive gắn bằng `#[cfg_attr(test, derive(ts_rs::TS))]`, nên binary release không mang theo.
- `cargo test` (cụ thể là unit test trong `--lib`) ghi file vào [bindings/](../bindings/) ở gốc repo. Cấu hình trong [.cargo/config.toml](../.cargo/config.toml): `TS_RS_EXPORT_DIR = bindings`, `TS_RS_LARGE_INT = "number"` (các `u64` như `version`, `protocol_version`, `seconds` là số JSON nhỏ, không cần `bigint`).
- Gốc được xuất (`#[ts(export)]`): `ServerMessage` (kéo theo `StateView` và mọi kiểu con), `ClientMessage`, `NicknameRequest`, `CreateRoomResponse`, `JoinRoomResponse`, `RoomInfoResponse`, `HttpErrorBody`. Kiểu con được xuất kèm, mỗi kiểu một file.
- Giá trị dạng chuỗi trong `state` (`status`, `kind`, `step`, `role`, `alignment`, `action`, `winner`, `moderator_mode`) và `cutscene.id` là enum `*View`/`Cutscene` serialize `snake_case`, nên TypeScript nhận union literal chính xác. Test `view_enums_serialize_as_protocol_strings`, `cutscenes_serialize_as_protocol_ids` giữ nguyên chuỗi trên dây.
- Field có `skip_serializing_if` phải kèm `#[cfg_attr(test, ts(optional))]` để TypeScript khai `field?: T` đúng với việc server bỏ hẳn key.
- **Lệnh client:** `protocol::parse` đọc tay từng lệnh nên không có kiểu serde chung. Kiểu `ClientMessage` cho FE được khai trong module test của [protocol.rs](../src/realtime/protocol.rs). Test `every_client_message_binding_parses_to_its_command` serialize một mẫu của mọi biến thể rồi kiểm tra `parse` nhận và ra đúng lệnh. **Giới hạn:** thêm lệnh mới vào `parse` mà quên thêm vào `ClientMessage` thì không test nào báo; phải tự thêm cả hai. `req_id` nằm ngoài `ClientMessage`, FE tự ghép vào phong bì.
- Đổi message, `state` hoặc DTO HTTP: chạy `cargo test`, commit cả `bindings/`, rồi bên FE chạy `pnpm sync:protocol`. Xóa `bindings/` trước khi chạy nếu có kiểu bị đổi tên hay bỏ đi, vì `ts-rs` không tự xóa file cũ.
- File sinh ra mở đầu bằng một dòng comment của `ts-rs` và import không có đuôi file.

## Domain — [src/domain/](../src/domain/)

- **`ValidationError`**: lỗi dữ liệu đầu vào (nickname, ảnh mặt), hiển thị bằng tiếng Việt, trả 422.
- **`face::FacePhoto`**: ảnh mặt JPEG đã kiểm tra chữ ký và giới hạn 32 KiB, giữ trong `Arc<[u8]>` nên clone rẻ; `Debug` chỉ in số byte. Quy tắc: [player-faces.md](features/player-faces.md).
- **`GameError`**: lỗi của bộ máy luật; bảng ánh xạ sang `code` nằm trong [game-rules.md](game-rules.md#trạng-thái-triển-khai).
- **`lobby::PlayerToken`**: token bí mật của người chơi. `Debug` in `PlayerToken(***)`; chỉ gọi `expose()` khi trả response hoặc so khớp lúc xác thực.
- **`game::player::PlayerId`**: định danh người chơi (UUID v7), dùng chung giữa lobby và ván.
- **`lobby::Lobby`**: trạng thái phòng. Thứ tự `members()` chính là `seat`. Các thao tác `update_settings`, `kick`, `transfer_host`, `leave`, `start_game`, `return_to_lobby` trả `LobbyActionError` (`NotHost`, `InvalidPhase`, `InvalidTarget`, `Rules(GameError)`) và không đổi gì khi lỗi.
  - `update_settings`, `kick`, `leave` chỉ dùng được ở lobby. `leave` trả `LeaveOutcome::RoomEmpty` khi người cuối cùng rời; chủ phòng rời thì người vào sớm nhất còn lại thành chủ phòng.
  - `transfer_host` ở domain không biết ai đang kết nối: luật "chỉ nhượng cho người đang kết nối" do task phòng kiểm tra. Đang trong ván mà chủ phòng là quản trò đứng ngoài thì trả `InvalidPhase`.
  - `start_game(actor, rng) -> Game`: chủ phòng, ở lobby; tạo `Game` từ các thành viên trừ quản trò đứng ngoài, theo thứ tự ghế, rồi chuyển sang `InGame`. Lỗi bộ vai/thiếu người trả `Rules(_)`.
  - `finish_game()`: `InGame` → `GameOver`; task phòng gọi khi ván vào pha `GameOver`. `return_to_lobby(actor)`: chủ phòng, chỉ từ `GameOver` về `Lobby`.
- **`game::night::Night`**: ngoài `number()`, `step()` còn có các getter chỉ đọc `submitted()`, `wolf_choices()`, `cupid_pair()`, `guard_target()`, `trap_target()`, `bitten()`, `witch_save()`, `witch_poison()`. Chỉ dùng cho bảng quản trò; không đưa vào `state` của người chơi.
- **`Role::is_werewolf()`**: đúng cho Sói, Sói Pháp Sư và Sói Đầu Đàn. Muốn tính cả Bán sói đã hóa thì dùng `Seat::is_wolf()` hoặc `Game::is_wolf(id)`; đừng so trực tiếp với `Role::Werewolf`.
- **`Game::splash_targets(player)`**, **`Game::splash(player, target)`**: vẩy nước thánh ban ngày của Mục Sư. `splash` trả `InvalidPhase`, `NotYourTurn`, `AlreadySubmitted`, `TargetNotAlive` hoặc `TargetIsSelf`, và không đổi gì khi lỗi. Thành công thì trả `GameEvent::HolyWater`, kèm `GameOver` nếu có phe thắng; bên gọi phải đưa các sự kiện này vào `GameSession::interrupt`. `Game::holy_water_target()` là bí mật: chỉ đưa cho Mục Sư và quản trò đứng ngoài. Luật: [game-rules.md](game-rules.md#nước-thánh-của-mục-sư).
- **`Game::hex_prompt(player)`**, **`Game::hex(player, target)`**: thao tác yểm ban ngày của Sói Pháp Sư. `hex` trả `InvalidPhase` ngoài pha thảo luận, `NotYourTurn`, `AlreadySubmitted`, `TargetNotAlive` hoặc `HexTargetIsWolf`, và không đổi gì khi lỗi. `Game::hexed()` là bí mật: chỉ đưa cho bầy Sói và quản trò đứng ngoài. Luật: [game-rules.md](game-rules.md#sói-pháp-sư-yểm).
- **`RoomSettings::preview(players)`**: bộ vai xem trước cho lobby (`wolves`, `specials`, `villagers`, `valid`). Dưới 5 người thì tính như 5 người. `wolves` gồm cả Sói Pháp Sư và Sói Đầu Đàn; `villagers` không trừ hai vai này lần nữa. `valid = false` khi `role_setup` báo lỗi: không còn chỗ cho ít nhất 1 Dân (khi đó `villagers` là 0), quá nhiều Sói, hoặc bật nhiều vai Sói đặc biệt hơn số Sói. `RolePreview::contains(role)` cho biết bộ bài xem trước có lá `role` hay không.

## Phòng trong RAM — [src/realtime/](../src/realtime/)

- **`RealtimeTimeouts`**: `room_idle` (mặc định 15 phút), `auth` (10 giây), `heartbeat` (60 giây), `game_second` (1 giây: độ dài thật của "một giây" trong đồng hồ ván, áp dụng cho mọi pha và cutscene), `chat_cooldown` (2 giây giữa hai câu chat của một người, không tính theo `game_second`). App thật dùng `RealtimeTimeouts::default()`; test truyền thời gian ngắn hơn. `deadline_at`/`cutscene_until` gửi cho client cũng tính theo `game_second`.
- **`game::GameSession`** (nội bộ `realtime`): bọc `Game` cùng đồng hồ và trạng thái tạm dừng. Chỉ task phòng gọi.
  - `interrupt(events)`: dùng cho sự kiện có cutscene nhưng **không chuyển pha** (nước thánh). Như `apply_events`, nhưng giữ hạn giờ cũ của pha và cộng thêm thời gian chiếu. `apply_events` luôn đặt lại hạn giờ từ đầu pha, nên đừng dùng cho trường hợp này.
  - `start`, `on_timer`, `after_command`, `apply_events`, `skip`, `end` trả danh sách `Cutscene` cần phát. `next_wake()` là mốc task phòng cần thức dậy, `None` khi đang tạm dừng. Lỗi khi chuyển pha chỉ được ghi log và đồng hồ dừng.
  - `deadline(now)`, `cutscene_until(now)`: mốc giờ gửi cho client. Khi tạm dừng, trả `now` + thời gian còn lại.
  - `sync_connections(is_connected) -> PauseChange`: áp quy tắc tạm dừng/tự chạy tiếp theo danh sách kết nối hiện tại. Task phòng gọi trước mỗi lần gửi `state`, nên mọi thay đổi đều được xét.
  - `moderator_pause`, `moderator_resume(is_connected)`, `vote_resume(voter, connected_count, is_connected) -> ResumeVote`, `extend(secs)`: trả `GameError::InvalidPhase` khi không áp dụng được. Kiểm tra quyền (chủ phòng, chế độ quản trò, chủ phòng có đang kết nối) do task phòng làm trước khi gọi.
  - `remember_chat(player, phrase)` giữ câu chat trong ván; `film(players)` dựng `FilmView`, trả `None` khi ván chưa kết thúc. Chi tiết: [truth-film.md](features/truth-film.md).
  - Hành vi chi tiết: [M3.1](features/realtime-protocol.md#hành-vi-đã-triển-khai-m31), [M3.2](features/realtime-protocol.md#hành-vi-đã-triển-khai-m32).
- **`chat::ChatPhrase`** (nội bộ `realtime`): enum các câu chat mẫu, dùng cho cả lệnh `chat` lẫn message `chat`. Chữ hiển thị do FE giữ. Cách thêm câu: [quick-chat.md](features/quick-chat.md#danh-sách-câu).
- **`secret::SecretRun`**, **`secret::SecretPool`**, **`secret::FakeNames`** ([src/domain/secret.rs](../src/domain/secret.rs)): [túi mù](features/secret-mode.md). `SecretRun::draw(pool, players, rng)` nhận `(id, tên thật)` của người có ghế, bốc đều một mode đang bật và sinh dữ liệu cho mode đó (`Spin` và `LoneAlpha` không có dữ liệu; bên gọi phải bật `Game::enable_spin_mode`); pool trống thì trả `None`. Khi mode ảnh hưởng tới việc chia vai, bên gọi bốc riêng bằng `SecretPool::draw(rng)` trước khi chia, rồi sinh dữ liệu bằng `SecretRun::for_mode(mode, players, rng)`. Ra `LoneAlpha` thì phải chia bằng `Lobby::start_lone_alpha_game` ([lone-alpha-mode.md](features/lone-alpha-mode.md)); `RoomAction::StartGame` đang làm đúng như vậy. `mode()` cho biết mode đã bốc; `disguise()` và `fake_names()` trả dữ liệu khi đúng mode, còn lại `None`. `FakeNames::generate` gán mỗi người một tên trong `FAKE_NAMES`, không trùng, ưu tiên tên không trùng tên thật; `name_of` trả `None` với người không có ghế. `GameSession::with_secret` gắn kết quả vào ván.
- **`disguise::Disguise`**, **`disguise::Lens`** ([src/domain/disguise.rs](../src/domain/disguise.rs)): bản tráo danh tính cho chế độ [tráo tên](features/shuffle-names.md). Chỉ được sinh qua `SecretRun::draw` khi túi mù bốc ra tráo tên. `Disguise::generate(players, rng)` sinh cho mỗi người chơi một hoán vị những người khác, không ai giữ đúng chỗ. `lens(viewer)` trả `Lens`; viewer không có bản tráo thì lens là đồng nhất. `Lens::show(real)` và `Lens::real(shown)` là hai phép ngược nhau; id lạ được giữ nguyên. Bên dựng view phải chọn lens qua `view::viewer_lens`, hàm này đã xét quản trò đứng ngoài, người cheat và `game_over`.
- **`RoomRegistry::new(timeouts)`**: tạo registry rỗng, không lưu lịch sử ván (dùng cho test không cần DB).
- **`RoomRegistry::with_archive(timeouts, archive)`** và **`GameArchive::channel(capacity)`**: registry mà mỗi ván kết thúc sẽ được dựng thành `GameRecord` và `try_send` vào kênh. Task phòng không chờ DB; kênh đầy hoặc đã đóng thì bản ghi bị bỏ, có log ERROR. Đầu nhận của kênh giao cho `service::history::spawn_writer`. Chi tiết: [game-history.md](features/game-history.md).
- **`RoomRegistry::with_cheat_code(enabled)`**: builder, gọi ngay sau `new` hoặc `with_archive`, trước khi tạo phòng. Phòng tạo sau đó nhận cờ cheat code `j97`. Mặc định tắt. Chi tiết: [cheat-code.md](features/cheat-code.md).
- **`create(nickname)`**: sinh mã phòng không trùng, mở task phòng, trả `(RoomCode, Credentials)`. Hàm đồng bộ nhưng phải gọi bên trong tokio runtime vì có `tokio::spawn`.
- **`join(&code, nickname)`**, **`info(&code)`**: gửi lệnh tới task phòng và chờ trả lời. Phòng không tồn tại hoặc vừa đóng thì trả `RegistryError::NotFound`.
- **`contains(&code)`**, **`room_count()`**: kiểm tra phòng còn mở và đếm số phòng; đọc trực tiếp bảng phòng, không đi qua task phòng.
- **`connection::serve(socket, registry, code)`**: chạy toàn bộ vòng đời một kết nối WebSocket (chờ `auth`, heartbeat, giới hạn kích thước và tần suất). Route gọi sau khi đã kiểm tra Origin và phòng tồn tại. Hằng `connection::MAX_FRAME_BYTES` (64 KiB) là giới hạn cứng của frame. Chi tiết hành vi: [realtime-protocol.md](features/realtime-protocol.md#hành-vi-đã-triển-khai-m22).
- **`protocol`**: parse lệnh client (`protocol::parse`) và dựng message gửi xuống (`ServerMessage`). `ErrorCode::InternalError` (`internal_error`) chỉ xuất hiện trong chuỗi dự phòng `INTERNAL_ERROR_FALLBACK` khi không serialize được message; test `internal_error_fallback_matches_error_code` giữ hai nơi khớp nhau. Hằng `PROTOCOL_VERSION = 1`, `MAX_TEXT_BYTES = 4096`, `MAX_REQ_ID_CHARS = 32`, `MOD_EXTEND_SECS = 1..=300`.

## Lịch sử ván — [src/domain/history.rs](../src/domain/history.rs), [src/service/history.rs](../src/service/history.rs), [src/repository/games.rs](../src/repository/games.rs)

- **`Game::take_log()`**: lấy và xóa các `LogEntry` bộ máy luật đã ghi kể từ lần lấy trước. `GameSession::apply_events` gọi hàm này lúc bắt đầu ván và sau mỗi lần chuyển pha, rồi gắn thời gian.
- **`GameRecord::from_finished(game, room_code, timeline, nickname_of)`**: trả `None` nếu ván chưa `GameOver` hoặc thiếu nickname của một ghế. `seat` là thứ tự trong ván, không tính quản trò đứng ngoài. `GameSession::record(room_code, nickname_of)` là cách gọi từ realtime.
- **`service::history::save_game(pool, &record) -> Result<bool, sqlx::Error>`**: ghi 3 bảng trong một transaction. Trả `false` (không lỗi) nếu `id` đã có, nên gọi lại an toàn.
- **`service::history::spawn_writer(pool, receiver) -> JoinHandle`**: task nền nhận `GameRecord` và gọi `save_game`, thử tối đa `MAX_ATTEMPTS = 3` lần, chờ `RETRY_DELAY` × số lần. Hết lượt thì log ERROR và bỏ bản ghi.
- **`repository::games::{insert_game, insert_players, insert_events}`**: SQL literal; nhiều dòng thì truyền mảng qua `UNNEST`; JSON được bind dạng `text` rồi cast `::jsonb` trong SQL (không cần feature `json` của SQLx). Giá trị chữ (`role`, `winner`, `cause`…) là hợp đồng với `CHECK` trong migration.

## Trạng thái app — [src/state.rs](../src/state.rs)

- **`AppState::new(db, rooms)`**: state dùng chung cho handler.
- **`with_ws_allowed_origins(&origins)`** / **`ws_origin_allowed(origin)`**: danh sách Origin được mở WebSocket. `build_router` tự nạp từ `HttpConfig::cors_allowed_origins`, nên không cần gọi tay. So khớp chính xác từng chuỗi; thiếu header `Origin` thì không được phép.

## Database — [src/db.rs](../src/db.rs)

- **`db::connect(&DatabaseConfig)`**: tạo pool và mở thử một kết nối (fail fast).
- **`db::connect_lazy(&DatabaseConfig)`**: tạo pool nhưng chưa kết nối, dùng cho test không cần DB.
- **`db::migrate(&PgPool)`** / **`db::MIGRATOR`**: chạy migration được nhúng từ `migrations/`.
- Lớp `repository` và `service`: xem mục Lịch sử ván ở trên và [project-structure.md](project-structure.md#phân-lớp).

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

## Client WebSocket cho test — [tests/common/ws_client.rs](../tests/common/ws_client.rs)

Dùng chung cho `tests/ws.rs` và `tests/game.rs`.

- **`TestServer::start()`** / **`with_timeouts(timeouts)`** / **`with_registry(rooms)`**: chạy server thật với `RoomRegistry` riêng; `with_registry` dùng khi test cần registry có `GameArchive`. `create(nickname)`, `join(&code, nickname)` gọi thẳng registry; `open(code, origin)` mở WebSocket, trả `Result` để test kiểm tra upgrade bị từ chối; `connect(&code, &credentials)` mở với `ORIGIN` hợp lệ, gửi `auth`, kiểm tra `welcome` rồi trả socket cùng `data` của `state` đầu tiên.
- **`send`**, **`send_text`**: gửi JSON hoặc chuỗi thô.
- **`next_json`**, **`next_of(socket, type)`**: chờ message tiếp theo, hoặc bỏ qua tới message có `type` cần tìm. Mỗi message chờ tối đa `WAIT` (5 giây), quá hạn thì test hỏng. Pha có thời lượng dài hơn `WAIT` theo `game_second` thì test phải rút ngắn cài đặt trước.
- **`wait_state(socket, accept)`**: bỏ qua các `state` tới khi `accept(&data)` đúng.
- **`expect_close(socket) -> (code, reason)`**: chờ close frame. **`http_status(result)`**: lấy status HTTP từ kết quả `open` bị từ chối.
- **`nick`**, **`id`**, **`auth`**: dựng `Nickname`, chuỗi `player_id` và message `auth` từ `Credentials`.
