# Linh cảm của làng

Anh trai chốt ngày 2026-12-15.

## Mục đích

Thao tác giả "chọn người bạn nghi ngờ" ban đêm trở thành thông tin cho cả làng: mỗi sáng server công bố **ai bị nghi nhất đêm qua**.

## Quy tắc

- Mỗi người còn sống lúc chọn tính **một** phiếu nghi ngờ, theo lần chọn (`decoy`) **cuối cùng** trong đêm. Ai cũng nhận thao tác giả ở các bước không phải của vai mình, nên Sói và các vai đặc biệt cũng góp phiếu. Người chết ngay trong đêm đó vẫn được tính.
- Tự chọn mình không phải là nghi ngờ. Lần chọn cuối là chính mình thì phiếu trước đó trong đêm cũng bị bỏ (Claude chọn).
- Hòa phiếu thì công bố **mọi người** hòa nhau, theo thứ tự ghế. Không ai bị nghi thì không công bố gì.
- Chỉ công bố tên, **không** có số phiếu và không cho biết ai nghi ai. Chi tiết chỉ lộ khi hết ván, trong [cuốn phim sự thật](truth-film.md).
- Người bị nghi nhất vẫn được nêu tên dù vừa chết đêm đó.
- Linh cảm không ảnh hưởng tới kết quả đêm hay phiếu treo cổ.

## Cài đặt

`announce_suspects` (bool, mặc định `true`), chủ phòng đổi ở lobby bằng `update_settings`. Tắt thì `phase.suspects` luôn rỗng; phim cuối ván vẫn cho xem ai nghi ai.

## Giao thức

`state.phase.suspects`: danh sách `player_id`, có từ lúc trời sáng (`dawn`) tới khi đêm sau bắt đầu. Ban đêm và ở lobby là `[]`.

## Mã nguồn

- [night.rs](../../src/domain/game/night.rs): `Night::suspicions` giữ lần chọn cuối của từng người, `Game::most_suspected` đếm phiếu lúc trời sáng.
- [state.rs](../../src/domain/game/state.rs): `Game::suspects()`.
- [view.rs](../../src/realtime/view.rs): `PhaseView::suspects`.

## Dữ liệu

`games.settings` (JSONB) có thêm trường `announce_suspects`; ván cũ không có trường này. Không cần migration. Ai nghi ai **không** được lưu vào database.

## Kiểm thử

Không cần DB:

- `cargo test --lib`: lấy lần chọn cuối, hòa phiếu, tự chọn mình, tắt cài đặt, xóa khi đêm sau bắt đầu.
- `cargo test --test game`: `phase.suspects` trong ván thật qua WebSocket.

## Giới hạn

- Sói có thể cố ý chọn để đánh lạc hướng làng. Đó là chủ ý của luật.
- Phòng ít người dễ hòa phiếu, nên có thể nêu nhiều tên cùng lúc.
