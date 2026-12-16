# Kế hoạch: thêm Kẻ phản bội, Người nuôi gấu, Già làng

> **Trạng thái (2026-12-15): BE đã xong (bước 1, 2, 3, 5). FE (bước 4) đã code xong, chưa chạy thử ván thật với 3 vai mới; chưa có tiếng gấu gầm.** Anh trai duyệt hết 10 đề xuất ngày 2026-12-15. Luật đã chuyển sang [game-rules.md](../game-rules.md), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md), nhật ký ở [game-history.md](../features/game-history.md) và [truth-film.md](../features/truth-film.md); các tài liệu đó là nguồn chính, file này chỉ còn để theo dõi phần FE. Migration `20261215200000_add_traitor_bear_tamer_elder.sql` đã chạy trên DB Neon ngày 2026-12-15 (qua `cargo test -- --ignored`, anh trai cho phép). Chạy thử xong và anh trai đồng ý thì xóa file này.

## Luật đã chốt

Anh trai chốt ngày 2026-12-15.

### Kẻ phản bội (`traitor`)

- Thắng cùng phe Sói, kể cả khi đã chết. Không thức dậy cùng Sói, không được cắn.
- Biết ai là Sói. **Sói không biết** ai là Kẻ phản bội, nên có thể cắn nhầm.
- Tiên tri soi ra **Tốt** (Gã hề và Kẻ phản bội đổi thành **Không rõ** ngày 2026-12-16).
- Khi xét "số Sói còn sống ≥ số người còn lại", Kẻ phản bội tính vào **bên người còn lại**.
- Bị Cupid ghép đôi thì **ai theo phe nấy**: ghép với Sói là cùng phe, thắng cùng Sói; ghép với người không phải Sói thì mỗi người thắng thua theo phe mình, chỉ thêm luật chết theo nhau. Không bao giờ thành cặp đôi khác phe.

### Người nuôi gấu (`bear_tamer`)

- Phe Dân, không có hành động ban đêm.
- Mỗi sáng, nếu một trong **đúng hai ghế sát bên** là Sói còn sống thì cả làng được báo gấu gầm.
- Ghế sát bên đã chết thì bên đó không tính nữa, không xét sang người kế tiếp.
- Gấu không gầm thì **không báo gì**.
- Ghế trong game xếp theo thứ tự vào phòng như hiện nay. Mọi người tự ngồi theo số ghế trên màn hình, không làm tính năng đổi chỗ.

### Già làng (`elder`)

- Phe Dân, không có hành động ban đêm.
- Sống sót qua **lần bị Sói cắn đầu tiên**, sáng hôm sau được **báo riêng**.
- Bị làng **treo cổ** thì Tiên tri, Bảo vệ, Phù thủy, Thợ săn và Người nuôi gấu **mất năng lực tới hết ván**. Cả làng được báo, kể cả khi phòng tắt lộ vai người chết.
- Chết vì bình độc hoặc bị Thợ săn bắn thì không phạt.

## Claude đề xuất, chờ anh trai duyệt

1. Cả 3 vai không có trong bộ gợi ý, chủ phòng tự bật như Bán sói và Gã hề. Tính là vai đặc biệt khi kiểm tra "còn ít nhất 1 Dân", không tính vào số Sói.
2. Già làng chỉ mất mạng dự phòng khi vết cắn thật sự trúng. Được Bảo vệ đỡ hoặc Phù thủy cứu thì vẫn còn.
3. Già làng bị cắn lần đầu và bị đầu độc cùng đêm thì chết vì độc.
4. Già làng chết theo người yêu bị treo thì không phạt, vì làng không bỏ phiếu treo Già làng.
5. Thợ săn là người yêu của Già làng, chết theo khi Già làng bị treo, thì không được bắn.
6. Người mất năng lực vẫn có thao tác giả ở lượt của mình, nên nhịp ván không đổi. Kết quả Tiên tri đã soi trước đó vẫn xem lại được.
7. Gấu xét lúc trời sáng, sau khi tính người chết trong đêm và trước khi Thợ săn bắn. Người nuôi gấu chết đêm đó thì không gầm.
8. Bán sói hóa Sói trong đêm được tính là Sói ngay sáng đó: gấu gầm nếu ngồi sát bên, và Kẻ phản bội thấy người này trong bầy.
9. Kẻ phản bội ngồi sát bên thì gấu không gầm.
10. Hết Sói thì Dân thắng. Kẻ phản bội thua, dù còn sống.

## Các bước

### 1. Bộ máy luật (BE, `src/domain/game/`)

| File | Việc |
| --- | --- |
| `role.rs` | Thêm 3 giá trị `Role` và 3 công tắc trong `RoleToggles`, `RoleTogglesPatch` |
| `state.rs` | Trạng thái mới: Già làng đã dùng mạng dự phòng, phe Dân đã mất năng lực, gấu gầm sáng nay |
| `night.rs` | `resolve_night`: Già làng sống sót, tính gấu gầm. `night_prompt`: vai đã mất năng lực nhận thao tác giả |
| `flow.rs` | `resolve_vote`: treo Già làng thì đánh dấu mất năng lực **trước** khi xử lý chết dây chuyền. `kill`: Thợ săn mất năng lực thì không bắn. `check_win` và `cross_faction_lovers`: phe của Kẻ phản bội |
| `log.rs` | Ghi lại Già làng sống sót, gấu gầm và lúc mất năng lực, cho phim cuối ván và lịch sử |

### 2. Giao thức (BE, `src/realtime/`)

Thông tin dự kiến thêm vào `state`:

| Field | Ai thấy | Nội dung |
| --- | --- | --- |
| `you.knowledge.wolf_team` (có sẵn) | Thêm Kẻ phản bội | Toàn bộ Sói. Danh sách của Sói **không** có Kẻ phản bội |
| `you.knowledge.elder_bitten` | Chỉ Già làng | `true` từ sáng sau lần bị cắn đầu tiên; người khác nhận `null` |
| `phase.bear_growl` | Mọi người | `true` từ lúc trời sáng tới khi đêm sau bắt đầu, giống `phase.suspects` |
| `phase.powers_lost` | Mọi người | `true` từ khi Già làng bị treo tới hết ván |

- Không thêm cutscene. Già làng sống sót thì vẫn phát `dawn_no_death`, giống lúc Bảo vệ đỡ, Phù thủy cứu hay Bán sói hóa Sói.
- Chạy `cargo test` để cập nhật `bindings/`, FE chép bằng `pnpm sync:protocol`.

### 3. Dữ liệu

- Migration mới nới ràng buộc `game_players_role_check` thêm `traitor`, `bear_tamer`, `elder`. Danh sách phe thắng không đổi.
- Thứ tự triển khai: migration phải có trên DB **trước** khi BE mới ghi ván có vai mới, nếu không ván đó lưu lỗi.
- Chạy migration và test trên DB Neon cần anh trai cho phép lúc đó.

### 4. FE

- 3 công tắc trong cài đặt phòng, tên và mô tả vai, 3 mục trong thư viện vai trò.
- Màn trời sáng và thảo luận: báo gấu gầm. Sau khi treo: báo làng đã treo nhầm Già làng, phe Dân mất năng lực.
- Già làng thấy dòng báo riêng. Người mất năng lực được nhắc trong phần Chi tiết.
- Kẻ phản bội thấy tên Sói màu đỏ, dùng lại `nameColor`.
- Phim cuối ván: cảnh Già làng sống sót và gấu gầm.
- Ảnh thẻ: prompt ở `docs/card-art-prompt.md` của repo FE. Thiếu ảnh thì thẻ tự vẽ nền tạm, nên không chặn việc code.
- Tiếng gấu gầm: không bắt buộc, chờ anh trai có file.

### 5. Kiểm thử

- **Kẻ phản bội:** thắng cùng Sói khi sống và khi đã chết, cách đếm, ghép đôi với Sói và với Dân, hết Sói thì thua, Sói không thấy Kẻ phản bội.
- **Người nuôi gấu:** Sói ở ghế trái, ghế phải, đầu và cuối vòng ghế; ghế sát bên đã chết; Người nuôi gấu vừa chết; Bán sói vừa hóa.
- **Già làng:** cắn lần 1 và lần 2, được đỡ, được cứu, bị độc, bị bắn, bị treo, chết theo người yêu, Thợ săn là người yêu.
- **Không lộ thông tin:** `elder_bitten` chỉ tới Già làng; `bear_growl` không kèm tên ai.
- Chạy thử ván có bot cho từng vai, rồi cập nhật `game-rules.md`, `realtime-protocol.md`, `game-history.md`, `truth-film.md` và tài liệu FE.

## Anh trai cần chuẩn bị

- 3 ảnh thẻ: `traitor`, `bear_tamer`, `elder`.
- File tiếng gấu gầm ngắn, nếu muốn có.
- Không cần video mới.
