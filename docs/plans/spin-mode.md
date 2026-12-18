# Kế hoạch: mode vòng quay (túi mù)

> **Trạng thái (2026-12-18): BE đã code xong và commit; FE đã code ngày 2026-12-18, chưa chơi thử với BE thật.** Anh trai chốt luật và duyệt cả 9 đề xuất ngày 2026-12-18. Hành vi đang áp dụng nằm ở [spin-mode.md](../features/spin-mode.md); file này chỉ giữ lại quyết định gốc.

Mô tả gốc anh trai đưa: thêm mode vòng quay; thay vì tới tối chọn một người để thao tác thì thay bằng spin.

## Luật đã chốt

Anh trai chốt ngày 2026-12-18.

1. Vòng quay là **một mode trong [túi mù](../features/secret-mode.md)**, cạnh tráo tên và đổi tên giả. Pool có 3 mode thì mỗi mode 1/3.
2. **Mọi thao tác đêm có chọn người** đều thay bằng vòng quay. Bỏ phiếu ban ngày, Sói Pháp Sư yểm và Mục Sư vẩy nước thánh (đều ban ngày) vẫn chọn tay.
3. **Quay 1 lần, kết quả là bắt buộc.**
   - Server bốc ngẫu nhiên trong các mục tiêu hợp lệ và áp dụng thao tác luôn.
   - Không quay lại được.
   - Hết giờ mà chưa quay thì server tự quay thay.
4. **Vòng quay chỉ gồm những người vai đó được phép chọn theo luật hiện tại**, ví dụ Bảo vệ không bảo vệ cùng một người hai đêm liền, Tiên tri không soi chính mình.
5. **Phù thủy:**
   - Bình cứu vẫn bấm tay như cũ.
   - Muốn dùng bình độc thì bấm quay; quay ra ai thì độc người đó, không quay trúng chính mình.
   - Không bấm thì không độc.
6. **Bầy Sói quay chung một lần:**
   - Sói nào bấm quay trước thì kết quả là con mồi của cả bầy.
   - Không còn bỏ phiếu giữa các Sói.
7. **Thao tác giả cũng quay.**
   - Ai cũng bấm quay, nên màn hình mọi người giống nhau và không lộ ai có vai đêm.
   - "Ai bị nghi nhất" khi đó thành ngẫu nhiên.
8. **Thợ săn đêm nào cũng quay mới.** Không bấm thì máy quay thay, không giữ mục tiêu cũ.

## Đề xuất đã được duyệt

Claude Opus 5.5 suy ra, anh trai duyệt hết ngày 2026-12-18. Khác biệt nhỏ lúc code: `prompt.spin_result` xóa khi sang bước mới; bước Phù thủy hết giờ thì không quay độc thay.

1. **Mã mode và pool:**
   - Mode có mã `spin`.
   - `secret_pool` thêm trường `spin`, mặc định bật như hai mode kia.
   - Phòng đang bật túi mù sẽ tự có thêm vòng quay trong pool.
2. **Lệnh mới `spin`** (`data: {}`), dùng cho mọi bước đêm có chọn người, kể cả thao tác giả và bình độc.
   - Gửi `spin` khi ván không ở mode vòng quay thì trả `invalid_phase`.
   - Ở mode vòng quay, lệnh chọn tay cũ bị từ chối bằng `invalid_phase`: `cupid_pair`, `guard_protect`, `beast_hunter_trap`, `hunter_aim`, `wolf_choose`, `seer_check`, `detective_check`, `piper_charm`, `decoy` và `witch_act` có `poison`.
   - Không thêm mã lỗi mới.
3. **Phù thủy dùng hai lệnh trong cùng một bước:**
   - `witch_act {save}` cho bình cứu.
   - `spin` cho bình độc.
   - Bước Phù thủy coi như xong khi đã gửi `witch_act`. Muốn độc thì phải `spin` **trước** `witch_act`.
   - Hết giờ thì không độc, không cứu.
4. **Vai cần 2 người** (Cupid, Thám tử; Kẻ thổi sáo khi cần 2) quay một lần ra đủ 2 người khác nhau. Kẻ thổi sáo chỉ còn 1 người hợp lệ thì ra 1.
5. **Tập mục tiêu hợp lệ của từng vai** dùng đúng điều kiện đang kiểm khi chọn tay.
   - Ví dụ Tiên tri **được** quay trúng người vừa soi đêm trước, vì chọn tay cũng được.
   - Sói được quay trúng Sói và chính mình, theo luật Sói hiện tại.
   - Thợ săn không quay trúng chính mình.
   - Thao tác giả quay trong mọi người còn sống, kể cả chính mình.
6. **Kết quả quay gửi trong `state`:**
   - Thêm `prompt.spin_result: string[] | null`, là danh sách id kết quả.
   - Kết quả chỉ người quay thấy. Riêng bầy Sói đều thấy kết quả của cả bầy.
   - FE vẽ vòng quay từ `prompt.targets` (đổi nghĩa thành "các ô trên vòng quay" khi ở mode này) và cho dừng ở `spin_result`.
   - Tiên tri và Thám tử nhận kết quả soi ngay như khi chọn tay.
7. **Bước đêm kết thúc sớm** khi mọi người phải thao tác đã quay (Sói: một Sói quay là đủ cho cả bầy), giống luật hiện tại.
8. **Mất năng lực** (sau khi Già làng bị treo): vai đó nhận thao tác giả và quay như mọi người.
9. **Phim cuối ván và lịch sử:**
   - Ghi thao tác thật như hiện tại, không ghi riêng là do quay.
   - `film.secret_mode` và `secret_mode_drawn` là `"spin"`.
   - Không cần migration.

## Thiết kế dự kiến

Tên kiểu và hàm dưới đây là dự kiến, sẽ chốt lúc code.

- `domain/secret.rs`:
  - `SecretMode::Spin`, `SecretPool.spin`, `SecretPoolPatch.spin`.
  - `SecretRun::Spin` không mang dữ liệu.
- **Domain luật chơi** (`night.rs`):
  - Thêm `Game::spin_night_action(player, rng)`, trả `NightAction` đã bốc rồi gọi `submit_night_action` như hiện tại. Nhờ vậy mọi luật áp dụng sau khi chọn đều giữ nguyên.
  - Thêm hàm tính tập mục tiêu hợp lệ theo vai, dùng chung với kiểm tra lúc chọn tay.
  - Thêm cờ chế độ vòng quay cho Sói: con mồi chốt ngay lần quay đầu.
  - Hết giờ: bước bổ sung quay thay cho người chưa quay (kể cả Sói và thao tác giả), trừ bình độc.
- **Realtime:**
  - Lệnh `spin` trong `protocol.rs`.
  - `room.rs` kiểm mode trước khi nhận lệnh chọn tay hay `spin`.
  - `view.rs` thêm `prompt.spin_result`.
  - Cập nhật `bindings/`.
- **Settings và lịch sử:** thêm trường `spin` trong `secret_pool`, `settings_json`.

## Kiểm thử dự kiến

- **Unit test domain:**
  - Kết quả quay luôn thuộc tập hợp lệ của từng vai, qua nhiều seed.
  - Bầy Sói chốt ở lần quay đầu.
  - Hết giờ thì máy quay thay mọi người trừ bình độc.
  - Phù thủy quay độc không trúng mình.
- **Unit test protocol và view:**
  - Parse `spin`.
  - Lệnh chọn tay bị từ chối ở mode vòng quay.
  - `spin_result` chỉ người quay (và bầy Sói) thấy.
- **Test WebSocket:** pool chỉ bật `spin`, chơi một đêm. Mọi người gửi `spin`, kiểm tra người chết đúng là kết quả quay của Sói, và lệnh chọn tay bị từ chối.

## Tài liệu cần cập nhật khi code

- [secret-mode.md](../features/secret-mode.md): thêm mode vòng quay.
- [realtime-protocol.md](../features/realtime-protocol.md): lệnh `spin`, `prompt.spin_result`, `secret_pool.spin`.
- [game-rules.md](../game-rules.md): luật đêm ở mode vòng quay.
- [truth-film.md](../features/truth-film.md), [game-history.md](../features/game-history.md).
- [shared-functions.md](../shared-functions.md).
