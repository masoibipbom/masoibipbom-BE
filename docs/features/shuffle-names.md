# Tráo tên

> **Trạng thái (2026-12-18):** backend đã triển khai; FE đã code ngày 2026-12-18 (chưa chơi thử với BE thật, chưa thử trên iPhone). Kế hoạch và các quyết định gốc: [plans/shuffle-names.md](../plans/shuffle-names.md). Từ chiều 2026-12-18, tráo tên là một mode của [Secret mode (túi mù)](secret-mode.md), không còn bật riêng được.

## Mục đích

Khi túi mù ([secret-mode.md](secret-mode.md)) bốc ra mode `shuffle_names`, trong ván mỗi người chơi thấy những người khác dưới **danh tính của người khác**: id, tên, ảnh mặt và ghế. Ví dụ A, B, C đặt tên A, B, C. Vào ván thì A vẫn thấy mình tên A, nhưng B lại thấy A với tên C. Anh trai chốt luật ngày 2026-12-18.

## Quy tắc

- **Cách bật:** chủ phòng bật `secret_mode` và để `secret_pool.shuffle_names` bật. Muốn ván chắc chắn ra tráo tên thì tắt mọi mode khác trong pool.
- **Bản tráo:**
  - Sinh một lần lúc `start_game` và giữ nguyên tới hết ván.
  - Mỗi người chơi có một bản tráo riêng, nên hai người có thể thấy cùng một người dưới hai tên khác nhau.
- **Trong bản tráo của một người xem V:**
  - V thấy chính mình đúng.
  - Những người chơi khác được gán danh tính của nhau, kiểu hoán vị (`Disguise::generate`):
    - Không ai giữ đúng danh tính thật.
    - Không ai mang danh tính của V.
    - Không có hai người cùng một danh tính.
- **Chỉ tráo người có ghế trong ván.** Chủ phòng đứng ngoài (`host_spectates`) luôn hiện đúng với mọi người.
- **Ai thấy thật:**
  - Quản trò đứng ngoài.
  - Người cheat `j97` khi server bật cheat ([cheat-code.md](cheat-code.md)).
  - Mọi người khi ván đã sang `game_over`. Phim cuối ván và lịch sử ván luôn dùng tên thật.
- **Luật chơi không đổi.** Domain chỉ làm việc với id thật. Ví dụ Người nuôi gấu vẫn xét ghế thật, và tiếng gấu gầm không kèm tên.

## Dịch id

Mỗi lần dựng `state` cho người xem V, server thay mọi id người chơi R bằng `show(V, R)`. Mỗi lệnh V gửi lên, server dịch ngược id `real(V, id)` trước khi xử lý.

- **`players[]`:**
  - `id`, `nickname`, `face`, `seat` lấy theo **người được hiện ra**.
  - `alive`, `role`, `turned`, `connected`, `is_host`, `is_spectator` lấy theo **người thật**.
  - Mảng được sắp theo `seat` hiển thị, nên vị trí trong mảng không lộ người thật.
- **Các id khác cũng được dịch:**
  - `room.host_id`, `room.paused.disconnected`, `room.paused.resume_votes`.
  - `you.lover_id` và mọi id trong `you.knowledge`.
  - `phase.last_deaths`, `holy_water_deaths`, `suspects`, `votes` (cả khóa lẫn giá trị), `result.winners`.
  - `prompt.targets`, `prompt.bitten_id`, `prompt.wolf_choices`.
- **Không dịch:**
  - `you.player_id` và `welcome.player_id`: người xem luôn thấy chính mình đúng.
  - `moderator`: chỉ gửi cho người thấy thật.
- **Lệnh được dịch ngược:** `vote`, mọi lệnh đêm, `shaman_hex`, `priest_splash`, `kick`, `transfer_host`.
  - Id không có trong bản tráo thì giữ nguyên và được kiểm tra như thường, ví dụ trả `invalid_target`.
- **Chat:**
  - Trong ván, message `chat` được gửi riêng cho từng người, với `player_id` đã dịch theo người nhận.
  - Ở lobby và `game_over`, lens là đồng nhất nên mọi người nhận như nhau.
- **Ảnh mặt:**
  - `GET /api/v1/rooms/{code}/players/{player_id}/face` không đổi. Client hỏi id đang hiện, server trả ảnh của người mang id đó, khớp với tên đang hiện.
  - `players[].face` là số phiên bản ảnh của người được hiện ra. Bộ đếm này chung cho cả phòng nên không trùng giữa hai ảnh, và FE cache ảnh theo số này vẫn đúng.
- **Khi sang `game_over`,** state dùng id thật. Id trong `players[]` đổi ở thời điểm này; FE luôn thay toàn bộ state nên không bị ảnh hưởng.

## Dữ liệu

- `games.settings` (JSONB) ghi `secret_mode_drawn: "shuffle_names"` khi túi mù bốc ra mode này, xem [secret-mode.md](secret-mode.md#dữ-liệu). Ván lưu trong ngày 2026-12-18 trước khi có túi mù có thể còn trường `shuffle_names`.
- Bản tráo không được lưu.

## Mã nguồn

- Bật và bốc mode: xem [secret-mode.md](secret-mode.md#mã-nguồn). Bản tráo nằm trong `SecretRun::ShuffleNames`.
- Bản tráo:
  - `Disguise::generate`, `Disguise::lens`, `Lens::{show, real, identity}` trong [domain/disguise.rs](../../src/domain/disguise.rs).
  - Cách sinh: với mỗi người xem, xáo danh sách những người khác tới khi không ai trùng chỗ cũ. Sau 64 lần không được thì xoay vòng một bước, cách này luôn hợp lệ.
- Gắn vào ván: `GameSession::with_secret` trong [realtime/game.rs](../../src/realtime/game.rs). Task phòng bốc mode và sinh bản tráo trong `RoomAction::StartGame` ([realtime/room.rs](../../src/realtime/room.rs)).
- Chọn lens theo người xem: `view::viewer_lens` trong [realtime/view.rs](../../src/realtime/view.rs). Task phòng dùng cùng hàm này cho state, chat và để dịch lệnh, nên cả ba luôn khớp nhau.
- Dịch ngược lệnh: `RoomAction::map_players` ([realtime/protocol.rs](../../src/realtime/protocol.rs)) và `NightAction::map_players` ([domain/game/night.rs](../../src/domain/game/night.rs)).

## Kiểm thử

- Unit test:
  - `disguise.rs`: mỗi người thấy mình đúng, người khác đều bị đổi, không trùng; `real` là phép ngược của `show`; các người xem có bản tráo khác nhau.
  - `view.rs`: người chơi thấy id đã tráo, người cheat và quản trò đứng ngoài thấy id thật.
  - `protocol.rs`: `map_players` dịch đủ mọi id trong lệnh.
- Test WebSocket [tests/secret_mode.rs](../../tests/secret_mode.rs), chơi một ván 5 người trên server thật với pool chỉ có mode tráo tên:
  - Tên và ghế đi theo id, `players[]` sắp theo ghế.
  - Chủ phòng và người gửi chat bị tráo id.
  - Sói cắn bằng id đã tráo vẫn giết đúng người thật.
  - Người chơi không nhận `moderator`, nên không biết mode.
  - Hết ván thì lộ tên thật, và `film.secret_mode` là `shuffle_names`.
