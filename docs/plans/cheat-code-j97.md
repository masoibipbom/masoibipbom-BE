# Kế hoạch: cheat code "j97"

> **Trạng thái (2026-12-18): BE đã code xong và commit; FE đã code ngày 2026-12-18, chưa chơi thử với BE thật.** Anh trai chốt luật và duyệt cả 6 đề xuất ngày 2026-12-18. Hành vi đang áp dụng nằm ở [cheat-code.md](../features/cheat-code.md); file này chỉ giữ lại quyết định gốc.

Mô tả gốc anh trai đưa: tên có chữ "j97" (ví dụ `Phatj97`, `phj97at`) thì bật cheat code: xem được vai của mọi người và được chọn vai chỉ định.

## Luật đã chốt

Anh trai chốt ngày 2026-12-18:

1. Nickname chứa `j97` ở bất kỳ vị trí nào, **không phân biệt hoa/thường** (`J97` cũng được), thì người đó là người cheat.
2. **Chỉ chọn được vai có trong bộ bài** của ván, tức bộ bài tính từ cấu hình phòng và số người. Server đưa lá đó cho người cheat rồi xáo phần còn lại, nên số Sói và cơ cấu vai không đổi.
3. Người cheat **thấy như quản trò**: vai và cờ `turned` của mọi người, cộng thêm toàn bộ bảng `moderator` (cặp đôi, Sói cắn ai, Phù thủy cứu/độc, mục tiêu Bảo vệ...).
4. Người cheat chọn vai **ở lobby, trước khi bắt đầu ván**. Ai không chọn thì được chia ngẫu nhiên. Lựa chọn **bị xóa sau mỗi ván**.
5. **Giấu hoàn toàn**: state gửi cho người khác không có dấu hiệu cheat hay vai đã chọn. Tên chứa `j97` thì ai cũng thấy, chuyện đó không đổi.
6. Lúc bắt đầu ván, nếu vai đã chọn không còn trong bộ bài (vì đổi cấu hình hoặc số người) hoặc lá đó đã bị người cheat khác lấy, thì **bỏ qua lựa chọn và chia ngẫu nhiên**. Ván vẫn bắt đầu bình thường. **Ai chọn trước được ưu tiên.**
7. Có **công tắc bật/tắt bằng biến môi trường**.
8. **Không lưu vết**: không đổi schema, không có migration, film cuối ván giữ nguyên.

## Đề xuất đã được duyệt

Claude Opus 5.5 suy ra, anh trai duyệt hết ngày 2026-12-18.

1. **Mặc định của công tắc**: tên biến `CHEAT_CODE_ENABLED`, mặc định `false` (tắt). Muốn dùng ở môi trường nào thì bật ở môi trường đó, kể cả Render.
2. **Lệnh WebSocket**: `pick_role {role}` để chọn, `pick_role {role: null}` để hủy. Chỉ dùng được khi phòng đang ở lobby. Chọn lại thì thay lựa chọn cũ, và thời điểm ưu tiên tính theo lần chọn mới nhất.
3. **Khi lệnh bị từ chối** (công tắc tắt, tên không có `j97`, sai pha, vai không có trong bộ bài lúc chọn): trả `error` với mã `invalid_target` hoặc `invalid_phase` có sẵn, không thêm mã mới. Lỗi chỉ gửi về người gửi lệnh nên không lộ cho người khác.
4. **Kiểm tra lúc chọn**: vai phải có trong bộ bài xem trước (`RoomSettings::preview`) tại thời điểm chọn. Lúc bắt đầu ván vẫn kiểm tra lại theo luật 6.
5. **Rời phòng hoặc bị kick** thì lựa chọn của người đó bị xóa.
6. **Dữ liệu riêng của người cheat**: thêm `you.cheat: { picked_role } | null` vào state. Với người khác field này luôn là `null`, nên không lộ ai đang cheat.

## Thiết kế dự kiến

Tên kiểu và hàm dưới đây là dự kiến, sẽ chốt lúc code.

### Domain (`src/domain/`)

- `Nickname::has_cheat_code()` trong `lobby.rs` kiểm tra `to_lowercase().contains("j97")`. Không lưu cờ riêng, mỗi lần cần thì tính lại từ nickname.
- `Lobby` giữ danh sách lựa chọn có thứ tự `Vec<(PlayerId, Role)>`, cùng các hàm chọn, hủy và xóa khi người chơi rời phòng hoặc bị kick. Danh sách bị xóa trong `start_game`.
- `Game::start` nhận thêm danh sách lựa chọn. Khi chia vai: duyệt lựa chọn theo thứ tự, mỗi lựa chọn rút một lá đúng vai ra khỏi bộ bài nếu còn. Phần bài còn lại được xáo và chia cho người còn lại. Mục tiêu của Thợ săn người vẫn được chọn ngẫu nhiên như cũ.

### Realtime (`src/realtime/`)

- `protocol.rs`: thêm `ClientMessage::PickRole` và thêm vào test `ClientMessage` theo quy ước ts-rs.
- `room.rs`: xử lý lệnh, kiểm tra công tắc và nickname, rồi broadcast state.
- `view.rs`:
  - `role_visible` trả `true` khi người xem là người cheat.
  - `moderator` có dữ liệu cho người cheat như cho người xem ván.
  - Thêm `you.cheat`.
  - Thông tin "người cheat" chỉ dùng để dựng state cho chính người đó, không đưa vào `PlayerView`.
- Công tắc đi từ `Config` → `RoomRegistry` → task phòng, giống cách `RealtimeTimeouts` đang được truyền.

### Cấu hình

- Thêm `CHEAT_CODE_ENABLED` vào `Config::from_lookup`, test cấu hình và `.env.example`.

### Việc phía FE (repo riêng, ngoài phạm vi BE)

- Thêm UI chọn vai ở lobby. Chỉ hiện khi `you.cheat` khác `null`, hoặc khi tên có `j97`; cách nào thì chốt lúc làm FE.
- Trong ván, hiện vai của mọi người và bảng quản trò cho người cheat.
- Kiểu TypeScript tự cập nhật qua `bindings/` khi chạy `cargo test`.

## Kiểm thử dự kiến

- **Unit test domain**:
  - Phát hiện `j97`: chữ thường, chữ hoa, ở giữa tên, không có `j97`.
  - Chia bài theo lựa chọn: người cheat nhận đúng vai, bộ bài không đổi.
  - Vai không còn trong bộ bài thì bỏ qua lựa chọn.
  - Hai người cùng chọn vai chỉ có một lá thì người chọn trước được lá đó.
  - Lựa chọn bị xóa sau khi bắt đầu ván, khi rời phòng và khi bị kick.
- **Test view**:
  - Người cheat thấy vai mọi người và bảng `moderator`.
  - Người thường không thấy vai người khác, `you.cheat` là `null`, và state không có dấu hiệu ai đang cheat.
- **Test protocol**: parse `pick_role` với một vai và với `null`.
- **Test cấu hình**: đọc `CHEAT_CODE_ENABLED`, giá trị sai thì báo lỗi.
- **Test WebSocket** (`tests/ws.rs` hoặc `tests/game.rs`):
  - Người cheat chọn vai, bắt đầu ván và nhận đúng vai.
  - Khi công tắc tắt thì lệnh bị từ chối.
- Không cần test DB vì không đụng repository hay migration.

## Tài liệu cần cập nhật khi code

- Tạo `docs/features/cheat-code.md`.
- Cập nhật [realtime-protocol.md](../features/realtime-protocol.md) (lệnh `pick_role`, `you.cheat`, quyền xem).
- Cập nhật [game-rules.md](../game-rules.md) (chia vai).
- Thêm biến vào `.env.example`.
- Thêm link vào README.
