# Mode vòng quay

> **Trạng thái (2026-12-18):** backend đã triển khai; FE đã code ngày 2026-12-18 (chưa chơi thử với BE thật, chưa thử trên iPhone). Kế hoạch và các quyết định gốc: [plans/spin-mode.md](../plans/spin-mode.md).

## Mục đích

Vòng quay là một mode của [túi mù](secret-mode.md), mã `spin`. Khi túi mù bốc ra mode này, ban đêm không ai được tự chọn người: mỗi người bấm **quay**, server bốc ngẫu nhiên mục tiêu và áp dụng ngay. Anh trai chốt luật ngày 2026-12-18.

## Quy tắc

- **Phạm vi:**
  - Mọi thao tác đêm có chọn người đều thay bằng vòng quay: Cupid, Bảo vệ, Thợ săn quái thú, Thợ săn, Sói, bình độc của Phù thủy, Tiên tri, Thám tử, Kẻ thổi sáo, và thao tác giả.
  - Bỏ phiếu ban ngày, Sói Pháp Sư yểm và Mục Sư vẩy nước thánh vẫn chọn tay.
- **Quay 1 lần, kết quả là bắt buộc.**
  - Không quay lại được: lần quay thứ hai trả `already_submitted`.
  - Hết giờ (hoặc quản trò bỏ qua bước) mà chưa quay thì máy quay thay mọi người, **trừ bình độc**.
- **Vòng quay chỉ gồm mục tiêu mà vai đó được phép chọn tay** (luật ở [game-rules.md](../game-rules.md)):

  | Vai | Ô trên vòng quay | Số người ra |
  | --- | --- | --- |
  | Cupid | mọi người còn sống, kể cả mình | 2 người khác nhau |
  | Bảo vệ | mọi người còn sống trừ người bảo vệ đêm trước | 1 |
  | Thợ săn quái thú | mọi người còn sống trừ người đặt bẫy đêm trước | 1 |
  | Thợ săn, Tiên tri | mọi người còn sống trừ mình | 1 |
  | Thám tử | mọi người còn sống trừ mình | 2 người khác nhau |
  | Kẻ thổi sáo | người còn sống, chưa bị mê hoặc, không phải mình | 2, hoặc 1 nếu chỉ còn 1 |
  | Sói | mọi người còn sống, kể cả Sói và chính mình | 1 |
  | Phù thủy (bình độc) | mọi người còn sống trừ mình | 1 |
  | Thao tác giả | mọi người còn sống, kể cả mình | 1 |

  Ví dụ Tiên tri **được** quay trúng người vừa soi đêm trước, vì chọn tay cũng được.
- **Bầy Sói quay chung một lần.**
  - Sói nào quay trước thì kết quả là con mồi của cả bầy.
  - Mọi Sói còn sống được ghi là đã chọn người đó, nên không còn bỏ phiếu, và các Sói khác quay sẽ nhận `already_submitted`.
- **Phù thủy:**
  - Bình cứu vẫn gửi tay bằng `witch_act {save}`.
  - Muốn độc thì gửi `spin` **trước** `witch_act`: quay ra ai thì độc người đó, bình độc bị đánh dấu đã dùng ngay.
  - Bước Phù thủy chỉ xong khi đã gửi `witch_act`; hết giờ thì không độc, không cứu.
- **Thợ săn đêm nào cũng quay mới,** không giữ mục tiêu đêm trước. Không quay thì máy quay thay.
- **Thao tác giả cũng quay.** Màn hình mọi người giống nhau, và "ai bị nghi nhất" thành ngẫu nhiên.
- **Mất năng lực** (sau khi Già làng bị treo): người giữ vai nhận thao tác giả và quay như mọi người.
- Kết quả soi của Tiên tri và Thám tử có ngay khi quay, như khi chọn tay.

## API

Chi tiết ở [realtime-protocol.md](realtime-protocol.md).

```jsonc
{ "type": "spin", "req_id": "s-1" }        // data bỏ trống hoặc {}
```

- `spin` chỉ dùng được ở bước đêm của ván đang chạy mode vòng quay; ngoài ra trả `invalid_phase`.
- Ở mode vòng quay, các lệnh chọn tay trả `invalid_phase`: `cupid_pair`, `guard_protect`, `beast_hunter_trap`, `hunter_aim`, `wolf_choose`, `seer_check`, `detective_check`, `piper_charm`, `decoy`, và `witch_act` có `poison`.
- `prompt.spin_mode: boolean` (thêm ngày 2026-12-18, anh trai chốt để FE biết phải hiện nút quay trước khi quay):
  - `true` ở mọi prompt ban đêm của ván đang chạy mode vòng quay.
  - `false` ở prompt ban ngày (bỏ phiếu, yểm, vẩy nước thánh), ở `role_reveal` và ở mọi ván khác.
  - Không lộ thêm gì, vì ở mode này ai cũng phải bấm quay.
- `prompt.targets` là **các ô trên vòng quay** (bảng trên); ngoài mode này vẫn là mọi người còn sống.
- `prompt.spin_result: string[] | null`:
  - Là kết quả quay của chính người xem ở bước hiện tại.
  - Bầy Sói đều thấy kết quả chung của cả bầy.
  - `null` khi chưa quay, khi sang bước mới, và với mọi prompt ngoài mode vòng quay.
  - FE vẽ vòng quay từ `prompt.targets` và cho dừng ở `spin_result`.
- `moderator.secret_mode` là `"spin"` với quản trò đứng ngoài và người cheat; `film.secret_mode` là `"spin"` khi hết ván.

## Dữ liệu

- `games.settings.secret_pool.spin` và `secret_mode_drawn: "spin"`. Không cần migration.
- Nhật ký và phim ghi thao tác thật như ván thường, không đánh dấu là do quay. Với Sói, `wolf_choices` ghi mọi Sói cùng chọn con mồi đã quay.

## Mã nguồn

- [domain/secret.rs](../../src/domain/secret.rs): `SecretMode::Spin`, `SecretPool.spin`, `SecretRun::Spin`.
- [domain/game/state.rs](../../src/domain/game/state.rs): `Game::enable_spin_mode`, `Game::spin_mode`.
- [domain/game/night.rs](../../src/domain/game/night.rs):
  - `Game::spin_night_action(player, rng)` bốc trong `spin_candidates` rồi áp dụng qua cùng hàm xử lý với lệnh chọn tay (`apply_night_action`), nên mọi luật sau khi chọn giữ nguyên.
  - `submit_night_action` từ chối lệnh chọn tay khi bật mode.
  - `advance_night` gọi `spin_for_idle` trước khi chốt bước.
  - `Night::spin_result(player)` giữ kết quả quay, xóa khi sang bước mới.
- [realtime/room.rs](../../src/realtime/room.rs): `RoomAction::StartGame` bật mode khi túi mù ra `spin`; `RoomAction::Spin` gọi `spin_night_action`.
- [realtime/view.rs](../../src/realtime/view.rs): `PromptView.spin_result` và `PromptView.spin_mode` (lấy từ `Game::spin_mode`).

## Kiểm thử

- **Unit test** `night.rs`:
  - Mode vòng quay từ chối chọn tay.
  - `spin` cần mode vòng quay và chỉ quay được một lần.
  - Qua 40 seed, mọi kết quả nằm trong tập hợp lệ của vai.
  - Một Sói quay là chốt cho cả bầy.
  - Hết giờ thì máy quay thay mọi người trừ bình độc.
  - Phù thủy không quay độc hai lần, và `witch_act` không xóa độc đã quay.
- **Unit test** `view.rs`: `spin_result` chỉ tới người quay, `moderator.secret_mode = "spin"` chỉ tới người cheat, mọi người đều nhận `spin_mode: true`; ván thường nhận `spin_mode: false`.
- **Test WebSocket** [tests/secret_mode.rs](../../tests/secret_mode.rs): ván 5 người với pool chỉ bật `spin`. Kiểm tra:
  - Mọi người nhận `prompt.spin_mode: true` ở bước Sói.
  - Chọn tay bị từ chối, quay lần hai bị từ chối.
  - Người quay trúng bị cắn.
  - `film.secret_mode = "spin"`.
