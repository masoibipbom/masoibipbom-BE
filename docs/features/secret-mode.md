# Secret mode (túi mù)

> **Trạng thái (2026-12-18):** backend đã triển khai, FE chưa làm. Kế hoạch và các quyết định gốc: [plans/secret-mode.md](../plans/secret-mode.md).

## Mục đích

Chủ phòng bật **Secret mode (túi mù)** thì mỗi ván, server bốc ngẫu nhiên một mode bí mật trong **pool** để chạy suốt ván. Anh trai chốt luật ngày 2026-12-18.

Pool hiện có ba mode:

| Mode | Mã | Tác dụng |
| --- | --- | --- |
| Tráo tên | `shuffle_names` | Mỗi người thấy những người khác dưới id, tên, ảnh, ghế của người khác. Chi tiết: [shuffle-names.md](shuffle-names.md) |
| Đổi tên giả | `fake_names` | Cả phòng bị đổi tên thành tên giả như "tao", "thằng đó", "nhỏ kia kìa". Chi tiết ở mục *Mode đổi tên giả* bên dưới |
| Vòng quay | `spin` | Ban đêm không ai tự chọn người: bấm quay, server bốc mục tiêu. Chi tiết: [spin-mode.md](spin-mode.md) |

## Quy tắc túi mù

- **Cài đặt công khai,** chủ phòng đổi ở lobby bằng `update_settings`:
  - `secret_mode` (bool, mặc định `false`): bật/tắt túi mù.
  - `secret_pool` (`{shuffle_names, fake_names, spin}` kiểu bool, mặc định bật hết; `spin` có từ chiều 2026-12-18): mode nào được có trong túi. Gửi lên được bỏ bớt trường; trường không gửi giữ nguyên.
- **Pool không bao giờ trống khi túi mù bật:**
  - Tắt mode cuối cùng trong pool thì server tự đặt `secret_mode = false`. Kể cả khi cùng lệnh đó gửi `secret_mode: true`.
  - Bật `secret_mode` (không gửi kèm `secret_pool`) khi pool đang trống thì server bật lại mọi mode.
  - Hai trường hợp trên đều trả `ack` như thường.
- **Bốc mode:** lúc `start_game`, sau khi chia vai, server bốc **đều** một mode trong các mode đang bật: 2 mode thì 50/50, sau này 3 mode thì mỗi mode 1/3. Mỗi ván chạy đúng một mode, giữ tới hết ván.
- **Mode bốc được bị giấu:**
  - Chỉ quản trò đứng ngoài và người cheat `j97` ([cheat-code.md](cheat-code.md)) biết, qua `moderator.secret_mode`.
  - Với mode đổi tên giả, người chơi nhìn tên là đoán ra; giấu chỉ có tác dụng thật với mode tráo tên.
  - Hết ván, phim cuối ván (`film.secret_mode`) công bố mode cho cả phòng.
- Thêm mode mới vào code thì mode đó tự có trong pool, và tỉ lệ chia đều lại.

## Mode đổi tên giả

- **Danh sách tên giả cố định trong server,** 20 tên (`FAKE_NAMES` trong [domain/secret.rs](../../src/domain/secret.rs)). Anh trai đưa 5 tên đầu và duyệt 15 tên Claude Opus 5.5 đề xuất ngày 2026-12-18.
- **Mỗi người chơi có ghế nhận một tên giả, không trùng.**
  - Tên giả trùng (không phân biệt hoa thường) với tên thật của ai đó trong ván được dùng sau cùng, để tránh lẫn giữa tên thật và tên giả.
  - Chủ phòng đứng ngoài giữ tên thật.
- **Tên giả chung cả phòng:** ai cũng thấy A là "thằng đó", kể cả A.
- Tên giả dài tối đa 11 ký tự ("nhỏ kia kìa", "người yêu cũ"), không theo giới hạn 10 ký tự của tên thật.
- **Chỉ đổi `players[].nickname`.**
  - Id, ảnh mặt, ghế giữ nguyên, nên lệnh và chat không cần dịch id.
  - Quản trò đứng ngoài và người cheat thấy tên giả như mọi người, kèm `players[].real_nickname` là tên thật.
  - Với mọi người khác, và ở mode tráo tên, `real_nickname` luôn `null`.
- **Hết ván (`game_over`)** thì `nickname` về tên thật. Phim cuối ván và lịch sử ván luôn dùng tên thật.

## API

Hợp đồng chi tiết nằm ở [realtime-protocol.md](realtime-protocol.md). Phần riêng của túi mù:

```jsonc
{ "type": "update_settings", "data": { "secret_mode": true, "secret_pool": { "fake_names": false } } }
```

```jsonc
"settings": { …, "secret_mode": true, "secret_pool": { "shuffle_names": true, "fake_names": false, "spin": true } }
"players": [ { "id": "…", "nickname": "thằng đó", "real_nickname": null, … } ]
"moderator": { "secret_mode": "fake_names", … }   // chỉ quản trò đứng ngoài và người cheat
```

- Phim cuối ván: `film.secret_mode` là `"shuffle_names"`, `"fake_names"`, `"spin"` hoặc `null` khi ván không bật túi mù.
- Gửi `secret_pool` có trường lạ, hoặc gửi trường cũ `shuffle_names` ở cấp ngoài, thì bị `bad_message`.

**Thay đổi phá vỡ tương thích ngày 2026-12-18:** bỏ cài đặt `shuffle_names` đứng riêng (có từ sáng cùng ngày), thay bằng `secret_mode` + `secret_pool`. FE chưa dùng cài đặt cũ. `PROTOCOL_VERSION` vẫn là 1.

## Dữ liệu

- `games.settings` (JSONB) ghi thêm `secret_mode`, `secret_pool` và `secret_mode_drawn` (`"shuffle_names"`, `"fake_names"`, `"spin"` hoặc `null`). Không cần migration.
- Ván lưu trong ngày 2026-12-18 trước thay đổi này có thể còn trường `shuffle_names`.
- Tên giả từng người không được lưu.

## Mã nguồn

- [domain/secret.rs](../../src/domain/secret.rs):
  - `SecretMode`, `SecretPool` (`draw`, `enabled`, `is_empty`), `SecretPoolPatch`.
  - `FAKE_NAMES`, `FakeNames` (`generate`, `name_of`).
  - `SecretRun`: mode đã bốc cùng dữ liệu của nó (`Spin` không mang dữ liệu), với `draw`, `mode`, `disguise` và `fake_names`.
- [domain/game/settings.rs](../../src/domain/game/settings.rs): `RoomSettings::{secret_mode, secret_pool}` và quy tắc pool trống trong `apply`.
- [realtime/room.rs](../../src/realtime/room.rs): bốc `SecretRun` trong `RoomAction::StartGame`; ra `Spin` thì gọi `Game::enable_spin_mode`.
- [realtime/game.rs](../../src/realtime/game.rs):
  - `GameSession::{with_secret, secret}`.
  - `film` và `record` gắn mode đã bốc.
- [realtime/view.rs](../../src/realtime/view.rs):
  - `room_state` thay tên giả và thêm `real_nickname`.
  - `viewer_lens` chỉ tráo khi mode là tráo tên.
  - `moderator.secret_mode`.
- [repository/games.rs](../../src/repository/games.rs): `settings_json`.

## Kiểm thử

- **Unit test:**
  - `secret.rs`:
    - Danh sách tên đủ cho 15 người, không trùng.
    - Mỗi người một tên.
    - Tránh tên thật khi còn tên khác.
    - Chỉ bốc mode đang bật.
    - `SecretRun` đúng mode.
  - `settings.rs`: tắt mode cuối thì túi mù tắt; bật lại khi pool trống thì pool bật hết.
  - `protocol.rs`: parse `secret_pool`, từ chối trường lạ.
  - `view.rs`:
    - Mọi người thấy chung tên giả.
    - Chỉ người cheat và quản trò thấy `real_nickname` và `moderator.secret_mode`.
    - Quản trò giữ tên thật.
    - `game_over` lộ tên thật.
  - `game.rs`: phim và bản ghi có mode đã bốc.
- **Test WebSocket** [tests/secret_mode.rs](../../tests/secret_mode.rs): mỗi mode một ván 5 người, pool chỉ bật đúng mode đó để kết quả xác định. Kiểm tra cả `film.secret_mode`.
- **Test DB** [tests/history_db.rs](../../tests/history_db.rs): kiểm tra `secret_mode`, `secret_pool`, `secret_mode_drawn`. Cần `TEST_DATABASE_URL`.
