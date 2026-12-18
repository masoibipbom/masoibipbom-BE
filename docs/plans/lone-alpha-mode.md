# Kế hoạch: mode Sói Đầu Đàn đơn độc (túi mù)

> **Trạng thái (2026-12-18): backend đã triển khai; FE đã code ngày 2026-12-18, chưa chơi thử với BE thật.** Tài liệu tính năng: [lone-alpha-mode.md](../features/lone-alpha-mode.md). Luật ở mục *Luật đã chốt* do anh trai chốt ngày 2026-12-18. Mục *Đề xuất đã duyệt* do Claude Opus 5.5 đề xuất, anh trai duyệt hết cùng ngày. Mục *Thiết kế dự kiến* và *Kiểm thử dự kiến* giữ lại để đối chiếu; tên thật trong mã xem ở tài liệu tính năng.

Mô tả gốc anh trai đưa: thêm một chế độ là tất cả dân làng, chỉ có 1 Mục Sư và 1 Sói Đầu Đàn. Sói một đêm được cắn 2 người.

## Luật đã chốt

Anh trai chốt ngày 2026-12-18.

1. Là **một mode trong [túi mù](../features/secret-mode.md)**, cạnh tráo tên, đổi tên giả và vòng quay. Pool có 4 mode thì mỗi mode 1/4.
2. Bốc trúng mode này thì **bộ vai của chủ phòng bị thay** bằng: 1 Sói Đầu Đàn, 1 Mục Sư, còn lại là Dân.
3. **Sói cắn 2 người mỗi đêm.**
   - Phải là 2 người còn sống khác nhau, không phải chính mình.
   - Hết giờ mà chưa chọn đủ thì máy chọn nốt ngẫu nhiên.
4. **Giữ nguyên luật hiện có:**
   - Mục Sư vẩy nước thánh một lần cả ván.
   - Điều kiện thắng như hiện tại.
5. Chơi được với **5–15 người** như phòng thường: 5 người thì 1 Sói Đầu Đàn, 1 Mục Sư và 3 Dân.

## Đề xuất đã duyệt

Anh trai duyệt ngày 2026-12-18.

1. **Mã mode `lone_alpha`.**
   - `secret_pool.lone_alpha`, mặc định bật như các mode khác.
   - Phòng đang bật túi mù sẽ tự có thêm mode này trong pool.
2. **Bốc mode trước khi chia vai.**
   - Hiện tại túi mù bốc sau khi chia vai; mode này đổi bộ vai nên phải bốc trước.
   - Ba mode kia không bị ảnh hưởng, vì chúng chỉ cần danh sách người có ghế.
3. **Vẫn kiểm tra bộ vai của chủ phòng** trước khi bốc. Bộ vai sai thì `start_game` trả `invalid_settings` như thường, dù túi mù có thể ra `lone_alpha`. Nếu bỏ kiểm tra khi trúng `lone_alpha`, ván có lúc bắt đầu được, có lúc không, và sẽ lộ mode.
4. **Cheat `j97`:**
   - Vai đã chọn chỉ được cấp nếu có trong bộ vai mới (Dân, Mục Sư, Sói Đầu Đàn); không có thì chia ngẫu nhiên như hiện tại.
   - Vì `pick_role` chỉ cho chọn vai có trong bộ của chủ phòng, người cheat chỉ chọn được Sói Đầu Đàn hay Mục Sư khi bộ của chủ phòng có vai đó.
5. **Lệnh cắn:**
   - `prompt` của Sói ở bước `wolves` thêm `bite_count: 2` (ván thường không có trường này).
   - `wolf_choose` nhận thêm dạng `{targets: [id, id]}`.
   - Ở mode này phải gửi đủ 2 người khác nhau, không có chính mình; sai thì `invalid_target`. Dạng cũ `{target}` cũng trả `invalid_target`.
   - Ở ván thường, dạng `{targets}` trả `invalid_target`.
   - Sói được đổi lựa chọn tới khi hết giờ, như luật Sói hiện tại. Vì chỉ có 1 Sói, gửi đủ 2 người là bước Sói kết thúc sớm.
6. **Hai người bị cắn chết cùng lúc** lúc trời sáng, nằm chung `last_deaths`, xếp theo ghế. Không có Bảo vệ, Phù thủy, bẫy, Già làng hay Bán sói trong bộ vai này, nên không có trường hợp được cứu.
7. **Phim cuối ván và lịch sử ván:**
   - Mục `night` giữ `bitten` là người thứ nhất.
   - Thêm `second_bitten` (id hoặc `null`) cho người thứ hai. Ván thường luôn `null`.
   - Không cần migration, vì sự kiện lưu dạng JSON.
   - `film.secret_mode` và `secret_mode_drawn` là `"lone_alpha"`.
8. **Ẩn mode:** như các mode khác, chỉ quản trò đứng ngoài và người cheat biết qua `moderator.secret_mode`.
   - Người chơi có thể đoán ra khi thấy 2 người chết một đêm, hoặc khi Sói thấy `bite_count: 2`.
   - `room.role_setup` ở lobby vẫn hiện bộ vai của chủ phòng.

Anh trai chốt thêm khi code, ngày 2026-12-18:

- **Hiện mục tiêu thứ hai:** giữ `wolf_choices` là mục tiêu thứ nhất, thêm `prompt.wolf_second_choices` (chỉ có khi có `bite_count`). `moderator.night` thêm `wolf_second_choices` và `second_bitten`. Lý do: không phá prompt của ván thường.
- **Hòa phiếu khi cắn 2:** mục tiêu thứ nhất đứng trước, rồi theo thứ tự ghế. Mode này chỉ có 1 Sói nên thực tế không xảy ra.

## Điều cần anh trai biết (không phải câu hỏi)

- Phòng 5 người: đêm 1 Sói cắn 2 thì còn 3 người (Sói và 2 người). Ngày 1 làng treo một Dân thì còn Sói và 1 người, Sói thắng ngay theo luật "số Sói ≥ số người không phải Sói". Nghĩa là làng chỉ có đúng ngày 1 để treo trúng Sói, hoặc trông vào nước thánh của Mục Sư. Mode này rất khó cho làng ở phòng nhỏ.
- Đây là luật anh đã chốt (5–15 người); em chỉ nêu ra để anh biết.

## Thiết kế dự kiến

Tên kiểu và hàm dưới đây là dự kiến, sẽ chốt lúc code.

- **`domain/secret.rs`:**
  - `SecretMode::LoneAlpha`, `SecretPool.lone_alpha`, `SecretRun::LoneAlpha`.
  - Tách việc bốc mode (`SecretPool::draw`) khỏi việc sinh dữ liệu cho mode (tên giả, bản tráo cần danh sách ghế).
- **`domain/lobby.rs` và `domain/game/state.rs`:**
  - `Lobby::start_game` nhận thêm mode đã bốc.
  - `Game::start` nhận bộ vai thay thế, hoặc một cờ "Sói cắn 2", ví dụ `RoleSetup::lone_alpha(players)`.
  - Kiểm tra bộ vai của chủ phòng vẫn chạy trước.
- **`domain/game/night.rs`:**
  - `Game` có số người Sói phải cắn (`bites_per_night`, mặc định 1).
  - `Night` có `second_bitten`.
  - Lựa chọn của Sói thành danh sách mục tiêu.
  - `most_voted_bite` trả tới 2 người.
  - `resolve_night` xử lý từng người bị cắn.
  - Hết giờ thì bốc nốt.
  - `LogEntry::NightResolved` thêm `second_bitten`.
- **Realtime:** `room.rs` bốc mode trước khi gọi `start_game`; `protocol.rs` nhận `wolf_choose {targets}`; `view.rs` thêm `prompt.bite_count`; `film.rs` thêm `second_bitten`; cập nhật `bindings/`.
- **Repository:** `event_json` thêm `second_bitten`, `settings_json` thêm `secret_pool.lone_alpha`.

## Kiểm thử dự kiến

- **Unit test:**
  - Bộ vai `lone_alpha` đúng với mọi số người 5–15.
  - Sói cắn 2 người: kiểm tra hợp lệ, hết giờ bốc nốt, cả 2 cùng chết.
  - Mục Sư vẩy trúng Sói thì làng thắng.
  - Cheat bị bỏ qua khi vai không có trong bộ vai mới.
  - Bộ vai sai của chủ phòng vẫn bị chặn.
- **Test WebSocket:** pool chỉ bật `lone_alpha`, chơi một đêm. Kiểm tra bộ vai, `bite_count`, 2 người chết, và `film.secret_mode`.
- **Test DB:** `second_bitten` và `secret_pool.lone_alpha` được lưu.

## Tài liệu cần cập nhật khi code

- Tạo `docs/features/lone-alpha-mode.md`.
- Cập nhật:
  - [secret-mode.md](../features/secret-mode.md).
  - [realtime-protocol.md](../features/realtime-protocol.md).
  - [game-rules.md](../game-rules.md).
  - [truth-film.md](../features/truth-film.md).
  - [game-history.md](../features/game-history.md).
  - [shared-functions.md](../shared-functions.md).
  - README.
