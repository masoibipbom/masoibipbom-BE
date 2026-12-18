# Kế hoạch: chế độ tráo tên

> **Trạng thái (2026-12-18): BE đã code xong và commit; FE đã code ngày 2026-12-18, chưa chơi thử với BE thật.** Anh trai chốt luật và duyệt cả 10 đề xuất ngày 2026-12-18. Hành vi đang áp dụng nằm ở [shuffle-names.md](../features/shuffle-names.md); file này chỉ giữ lại quyết định gốc. Chiều cùng ngày, cài đặt `shuffle_names` đứng riêng bị bỏ: tráo tên thành một mode của túi mù ([secret-mode.md](secret-mode.md)).

Mô tả gốc anh trai đưa: chủ phòng có mode tự tráo tên. Ví dụ A đặt tên A, B đặt tên B, C đặt tên C; lúc vào game A vẫn thấy A tên A, nhưng B lại thấy A tên C.

## Luật đã chốt

Anh trai chốt ngày 2026-12-18:

1. **Riêng từng người xem.** Mỗi người có một bản tráo riêng: B thấy A tên C, còn D có thể thấy A tên B.
2. **Ai cũng thấy tên mình đúng.** Tên của người khác được tráo trong số tên của những người còn lại, nên trong mắt một người không có hai người trùng tên.
3. **Bắt buộc đổi hết.** Trong mắt người khác, không ai hiện đúng tên thật của mình.
4. **Ảnh mặt đi theo tên.** B thấy A tên C thì cũng thấy mặt C.
5. **Ghế đi theo tên.** B thấy A tên C thì A cũng nằm ở ghế của C. Luật Người nuôi gấu vẫn tính theo ghế thật, vì tiếng gấu gầm không kèm tên.
6. **Tráo cả id.** B thấy A với id, tên, ảnh và ghế của C. Server dịch mọi id gửi xuống và mọi id client gửi lên theo bản tráo của từng người.
7. **Cố định cả ván.** Tráo một lần lúc bắt đầu ván và giữ nguyên tới hết ván. Khi `game_over` thì mọi người thấy tên thật; phim cuối ván cũng dùng tên thật.
8. **Quản trò đứng ngoài và người cheat `j97`** (khi server bật cheat) **thấy tên thật.** Người chơi thường thì bị tráo.
9. **Công khai trong cài đặt phòng.** Chỉ chủ phòng đổi được, và chỉ ở lobby. Cả phòng biết chế độ đang bật.

## Đề xuất đã được duyệt

Claude Opus 5.5 suy ra, anh trai duyệt hết ngày 2026-12-18.

1. **Tên cài đặt:** `shuffle_names: bool`, mặc định `false`. Đổi qua `update_settings` như các cài đặt khác.
2. **Chỉ tráo người có ghế trong ván.** Chủ phòng đứng ngoài (`host_spectates`) không được chia vai và đã có cờ `is_spectator`, nên luôn hiện đúng tên với mọi người.
3. **Cách sinh bản tráo:**
   - Với mỗi người chơi V, lấy danh sách những người chơi khác rồi xáo đến khi không ai trùng vị trí cũ (derangement).
   - Ván có ít nhất 5 người, nên mỗi danh sách có ít nhất 4 người. Xáo ngẫu nhiên thì trung bình khoảng 3 lần là được.
   - Để chắc chắn vòng lặp kết thúc: sau 64 lần không được thì dùng phép xoay vòng (người thứ i nhận tên của người thứ i+1), cách này luôn hợp lệ.
4. **Phạm vi dịch id.** Mỗi lần dựng `state` cho người xem V, mọi id người chơi R được thay bằng `show(V, R)`, gồm:
   - Trong `room` và `players[]`:
     - `room.host_id`, `room.paused.disconnected`, `room.paused.resume_votes`.
     - `players[]`: `id`, `nickname`, `face` và `seat` lấy theo người được hiện ra. `alive`, `role`, `turned`, `connected`, `is_host`, `is_spectator` lấy theo người thật.
   - Trong `you`: `you.lover_id` và mọi id trong `you.knowledge`.
   - Trong `phase` và `prompt`:
     - `phase.last_deaths`, `holy_water_deaths`, `suspects`.
     - `phase.votes` (cả người bỏ phiếu lẫn người bị bỏ phiếu).
     - `phase.result.winners`.
     - `prompt.targets`.
   - `you.player_id` và `welcome.player_id` không đổi, vì người xem luôn thấy chính mình đúng.
   - `moderator` chỉ gửi cho người thấy tên thật, nên không cần dịch.
5. **Dịch lệnh client.** Id trong lệnh được dịch ngược `real(V, id)` trước khi xử lý: `vote`, mọi lệnh đêm, `shaman_hex`, `priest_splash`, và `transfer_host` khi chủ phòng đang chơi. Id không có trong bản tráo thì trả `invalid_target` như hiện nay.
6. **Chat trong ván.** Message `chat` được gửi riêng cho từng người, với `player_id` đã dịch theo người nhận. Ở lobby và `game_over` vẫn gửi chung như cũ.
7. **Thứ tự `players[]`** được sắp theo ghế hiển thị. Nếu giữ thứ tự ghế thật thì vị trí trong mảng sẽ lộ người thật.
8. **Ảnh mặt.** API `GET /players/{player_id}/face` giữ nguyên: vì id đã được tráo, client hỏi id nào thì nhận đúng mặt của người mang id đó, khớp với tên đang hiện.
9. **Khi hết ván,** state `game_over` dùng id và tên thật. FE phải chịu được việc id trong `players[]` đổi lúc này; state luôn được thay toàn bộ nên không vướng gì. Số `face` là bộ đếm chung của phòng nên không bị trùng giữa các ảnh, và FE cache ảnh theo số này vẫn đúng.
10. **Lịch sử ván:** ghi `shuffle_names` vào JSON `settings` của bảng `games`, không cần migration. Không lưu bản tráo.

## Thiết kế dự kiến

Tên kiểu và hàm dưới đây là dự kiến, sẽ chốt lúc code.

### Domain

- `RoomSettings::shuffle_names`, `SettingsPatch::shuffle_names`.
- Module mới `src/domain/disguise.rs`:
  - `Disguise::generate(players, rng)` sinh bản tráo cho từng người chơi.
  - `show(viewer, real) -> PlayerId` và `real(viewer, shown) -> Option<PlayerId>`.
  - Không có bản tráo cho viewer (quản trò, người cheat, ván không bật chế độ) thì cả hai hàm là ánh xạ đồng nhất.
- Unit test:
  - Mỗi người thấy mình đúng và người khác đều bị đổi.
  - Mỗi bản tráo là một hoán vị, không trùng tên.
  - `real` là phép ngược của `show`.
  - Các viewer khác nhau có bản tráo khác nhau, kiểm tra với nhiều seed.

### Realtime

- `GameSession` giữ `Option<Disguise>`, được sinh trong `RoomAction::StartGame` khi `shuffle_names` bật.
- `view.rs`:
  - Thêm một "lens" theo người xem (đồng nhất hoặc theo `Disguise`).
  - Thay các chỗ gọi `as_uuid()` cho id người chơi bằng `lens.show(...)`; hiện `view.rs` có 32 chỗ gọi `as_uuid()`.
  - `players[]` dựng theo người được hiện ra và sắp theo ghế hiển thị.
  - Lens đồng nhất khi: người xem là quản trò đứng ngoài, người cheat khi bật cheat, hoặc pha `game_over`.
- `room.rs`: dịch ngược id trong `RoomAction` trước khi gọi domain; gửi `chat` riêng từng người trong ván.
- `protocol.rs`, `SettingsView`, `SettingsData`: thêm `shuffle_names`. Chạy `cargo test` để cập nhật `bindings/`.

### Repository

- `settings_json` trong [games.rs](../../src/repository/games.rs) thêm `shuffle_names`.
- Hàm này chạm SQL nên cần chạy `cargo test -- --ignored`, nếu anh trai cho phép dùng DB test.

### Việc phía FE (repo riêng, ngoài phạm vi BE)

- Thêm công tắc `shuffle_names` trong màn cài đặt của chủ phòng.
- Gần như không phải sửa gì khác, vì mọi thứ FE nhận đã được dịch sẵn.

## Kiểm thử dự kiến

- **Unit test** cho `Disguise`, settings patch và protocol (parse `shuffle_names`).
- **Test view**:
  - B thấy A với id, tên, ảnh, ghế của người khác, và `players[]` được sắp theo ghế hiển thị.
  - Không lộ id thật ở đâu trong state của người chơi thường. Cách kiểm: serialize state thành chuỗi rồi kiểm tra không chứa UUID thật nào của người khác.
  - Quản trò đứng ngoài, người cheat và state `game_over` thấy id thật.
- **Test WebSocket** (`tests/game.rs` hoặc file mới): chơi trọn một ván có bật `shuffle_names`; vote, cắn, soi đều gửi bằng id đã tráo mà vẫn trúng đúng người thật.
- **Test DB** (nếu được phép): bản ghi lịch sử có `shuffle_names`.

## Tài liệu cần cập nhật khi code

- Tạo `docs/features/shuffle-names.md`.
- Cập nhật [realtime-protocol.md](../features/realtime-protocol.md) (cài đặt mới, quy tắc dịch id, chat).
- Cập nhật [player-faces.md](../features/player-faces.md) (ảnh khi tráo tên).
- Cập nhật [game-history.md](../features/game-history.md) (`settings.shuffle_names`).
- Cập nhật [shared-functions.md](../shared-functions.md) (`Disguise`).
- Cập nhật [project-structure.md](../project-structure.md) (module mới).
- Thêm link vào README.
