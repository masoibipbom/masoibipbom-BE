# Cheat code "j97"

> **Trạng thái (2026-12-18):** backend đã triển khai; FE đã code ngày 2026-12-18 (chưa chơi thử với BE thật, chưa thử trên iPhone). Kế hoạch và các quyết định gốc: [plans/cheat-code-j97.md](../plans/cheat-code-j97.md).

## Mục đích

Người có `j97` trong nickname được chọn trước vai của mình và thấy mọi thứ như quản trò trong suốt ván. Anh trai chốt luật ngày 2026-12-18.

## Quy tắc

- **Ai là người cheat:**
  - Server bật `CHEAT_CODE_ENABLED=true`. Mặc định là `false`; khi tắt thì không ai là người cheat.
  - Nickname chứa `j97` ở bất kỳ vị trí nào, không phân biệt hoa/thường. Ví dụ `Phatj97`, `phj97at`, `J97` đều được.
  - Người đó không phải chủ phòng đang đứng ngoài (`host_spectates`). Quản trò đứng ngoài vốn đã thấy hết và không được chia vai.
- **Chọn vai:**
  - Chỉ chọn được ở lobby, bằng lệnh `pick_role`.
  - Vai phải có trong bộ bài xem trước của phòng tại lúc chọn (`RoomSettings::preview`): `werewolf` khi còn chỗ Sói thường, `villager` khi còn chỗ Dân, vai đặc biệt khi đang bật.
  - Chọn lại thì thay lựa chọn cũ, và thứ tự ưu tiên tính theo lần chọn mới nhất. Gửi `role: null` để hủy.
- **Lúc bắt đầu ván** (`Game::start`):
  - Duyệt lựa chọn theo thứ tự thời gian. Mỗi lựa chọn rút một lá đúng vai ra khỏi bộ bài nếu lá đó còn.
  - Phần bài còn lại được xáo rồi chia cho những người còn lại.
  - Bộ bài không đổi, nên số Sói và cơ cấu vai giữ nguyên.
  - Lựa chọn không còn hợp lệ thì bị bỏ qua và người đó được chia ngẫu nhiên. Ván vẫn bắt đầu bình thường. Ví dụ: vai đã bị tắt, số người đổi làm mất lá, hoặc người chọn trước đã lấy lá duy nhất.
  - Mục tiêu của Thợ săn người vẫn bốc ngẫu nhiên như thường.
- **Sau khi bắt đầu ván,** mọi lựa chọn bị xóa. Người rời phòng hoặc bị kick cũng mất lựa chọn.
- **Thấy như quản trò:** trong ván, người cheat thấy `players[].role` (kèm `turned`) của mọi người và nhận bảng `moderator` đầy đủ như quản trò đứng ngoài. `you.role`, `you.knowledge` và `prompt` của họ vẫn như người chơi bình thường, vì họ vẫn đang chơi.
- **Giấu hoàn toàn:**
  - State của người khác không có dấu hiệu nào về người cheat hay vai đã chọn: `you.cheat` luôn `null` và `players[]` không có trường riêng.
  - Khi người cheat gửi `pick_role`, chỉ người đó nhận `ack` và `state`. Người khác không nhận message nào.
  - `version` vẫn tăng một đơn vị, nên `state` kế tiếp mà người khác nhận có `version` nhảy 2. Client chỉ bỏ qua `version` nhỏ hơn bản đang có nên không bị ảnh hưởng.
- **Không lưu vết:** không ghi gì vào lịch sử ván (DB) hay [cuốn phim sự thật](truth-film.md).

## Giao thức

Lệnh client, chỉ dùng ở lobby:

| `type` | `data` | Ghi chú |
| --- | --- | --- |
| `pick_role` | `{role}` | `role` là mã vai như `players[].role`, hoặc `null` để hủy. Thiếu field `role` cũng được hiểu là hủy, giống `vote` |

Lỗi (`error.code`), chỉ gửi về người gửi lệnh:

| Tình huống | `code` |
| --- | --- |
| Không ở lobby | `invalid_phase` |
| Công tắc tắt, tên không có `j97`, người gửi là quản trò đứng ngoài, hoặc vai không có trong bộ bài xem trước | `invalid_target` |
| `role` không phải mã vai | `bad_message` |

Trường mới trong `state`:

```jsonc
"you": {
  // ...
  "cheat": { "picked_role": "seer" }   // chỉ người cheat; người khác luôn null
}
```

- Ở lobby, `picked_role` là vai đang chọn, `null` nếu chưa chọn.
- Trong ván và sau ván, `picked_role` luôn là `null` vì lựa chọn đã bị xóa lúc bắt đầu ván. `you.cheat` khác `null` là cách FE biết người này đang có quyền cheat.
- `moderator` có giá trị với người cheat khi đang có ván. FE không được dựa vào `moderator` khác `null` để hiện nút quản trò (`mod_skip`, `mod_pause`...): quyền đó vẫn chỉ của chủ phòng, server từ chối người khác bằng `not_host`.

Kiểu TypeScript: `PickRoleData` và `CheatView` trong `bindings/`.

## Cấu hình

| Biến | Mặc định | Ý nghĩa |
| --- | --- | --- |
| `CHEAT_CODE_ENABLED` | `false` | `true` thì bật cheat code cho mọi phòng. Chỉ nhận `true` hoặc `false`; giá trị khác làm server dừng lúc khởi động. Khi bật, server ghi một dòng log WARN lúc khởi động |

Biến này không khai báo trong `render.yaml`, nên production trên Render đang tắt. Muốn bật thì thêm biến trên Render.

## Mã nguồn

- Phát hiện `j97`: `Nickname::has_cheat_code` trong [domain/lobby.rs](../../src/domain/lobby.rs).
- Lựa chọn trong lobby: `Lobby::pick_role`, `Lobby::picked_role`, `Lobby::has_cheat_code`. Danh sách lựa chọn có thứ tự là `Vec<RolePick>`, bị xóa trong `start_game`, `kick`, `leave`.
- Vai có trong bộ bài xem trước: `RolePreview::contains` trong [domain/game/settings.rs](../../src/domain/game/settings.rs).
- Chia bài: `Game::start(players, picks, settings, rng)` trong [domain/game/state.rs](../../src/domain/game/state.rs).
- Công tắc: `Config::cheat_code_enabled` → `RoomRegistry::with_cheat_code` → task phòng ([realtime/room.rs](../../src/realtime/room.rs)) → `ViewContext::cheat_code`.
- Quyền xem: `room_state` trong [realtime/view.rs](../../src/realtime/view.rs).

## Kiểm thử

- Unit test:
  - `lobby.rs`: phát hiện `j97`, quyền chọn, xóa lựa chọn.
  - `state.rs`: chia bài theo lựa chọn, người chọn trước thắng, lựa chọn sai bị bỏ qua.
  - `settings.rs`: `RolePreview::contains`.
  - `view.rs`: người cheat thấy hết, người khác không thấy dấu vết, công tắc tắt.
  - `protocol.rs`: parse `pick_role`.
  - `config.rs`: đọc `CHEAT_CODE_ENABLED`.
- Test WebSocket trên server thật: [tests/cheat_code.rs](../../tests/cheat_code.rs).
- Không cần DB.
