# Ảnh mặt người chơi (player faces)

## Mục đích và phạm vi

Người chơi tải lên một ảnh khuôn mặt đã crop sẵn. FE gắn ảnh này lên mặt nhân vật 3D của người đó và dùng làm chân dung. Server chỉ lưu và chuyển ảnh giữa những người trong cùng phòng; việc crop, nén và hiển thị là của FE.

Anh trai chốt ngày 2026-12-17:

- Người chơi tự căn mặt vào khung, không nhận diện mặt tự động.
- Server lưu ảnh **trong RAM** theo người chơi, qua HTTP riêng (không gửi ảnh qua WebSocket vì frame giới hạn 4 KiB). `state` chỉ báo người đó có ảnh hay không.
- **Chỉ đổi hoặc xóa ảnh khi phòng đang ở lobby.**
- Ảnh là ảnh người thật nên **không lưu lại sau khi phòng đóng** và **không đưa vào lịch sử ván** ([game-history.md](game-history.md)).

Mã nguồn:

- Quy tắc ảnh: [domain/face.rs](../../src/domain/face.rs) (`FacePhoto`, `Face`).
- Lưu theo thành viên: `Member::face`, `Lobby::set_face`, `Lobby::face` trong [domain/lobby.rs](../../src/domain/lobby.rs).
- Xác thực token và broadcast `state`: `RoomCommand::SetFace`, `RoomCommand::Face` trong [realtime/room.rs](../../src/realtime/room.rs); `RoomRegistry::set_face`, `RoomRegistry::face`, `FaceError` trong [realtime/mod.rs](../../src/realtime/mod.rs).
- HTTP: [routes/rooms.rs](../../src/routes/rooms.rs).

## Quy tắc

| Quy tắc | Giá trị | Nơi kiểm tra |
| --- | --- | --- |
| Định dạng | JPEG: bắt đầu bằng `FF D8 FF`, kết thúc bằng `FF D9`. Server không giải mã ảnh, chỉ kiểm tra chữ ký đầu và cuối | `FacePhoto::parse` |
| Kích thước | Tối đa **32 KiB** (`FacePhoto::MAX_BYTES`), nhỏ hơn giới hạn body chung `HTTP_BODY_LIMIT_BYTES` (mặc định 64 KiB) | `FacePhoto::parse` |
| Thời điểm | Chỉ khi `room.status = lobby`; `in_game` và `game_over` đều bị từ chối | `Lobby::set_face` |
| Quyền ghi | Chỉ chính người chơi, xác định bằng token | `Lobby::authenticate` |
| Quyền đọc | Bất kỳ ai có token thuộc phòng đó, kể cả quản trò đứng ngoài | `RoomCommand::Face` |

- Mỗi lần tải ảnh, phòng tăng một bộ đếm chung và gán số đó cho ảnh (`Face::revision`, bắt đầu từ 1). FE dùng số này để biết ảnh đã đổi và tải lại. Xóa ảnh thì `face` về `null`; bộ đếm không lùi.
- Ảnh gắn với thành viên: người bị kick hoặc rời phòng thì ảnh mất theo. Phòng đóng thì toàn bộ ảnh mất.
- Ảnh không đi vào `GameRecord`, `FilmView` hay log. Log chỉ ghi "người chơi đổi ảnh mặt" kèm mã phòng và id người chơi.
- Token gửi qua header `Authorization: Bearer <token>`, không đưa lên URL.

## API

Lỗi dùng định dạng chung `{"error":{"code","message"}}`.

### `PUT /api/v1/rooms/{code}/face`: tải ảnh của mình

- Header: `Authorization: Bearer <token>`, `Content-Type: image/jpeg` (cho phép tham số sau dấu `;`).
- Body: nguyên file JPEG.
- Thành công: `204 No Content`. Cả phòng nhận `state` mới với `players[].face` là số phiên bản mới.

### `DELETE /api/v1/rooms/{code}/face`: xóa ảnh của mình

- Header: `Authorization: Bearer <token>`.
- Thành công: `204 No Content`, kể cả khi chưa có ảnh. Cả phòng nhận `state` mới.

### `GET /api/v1/rooms/{code}/players/{player_id}/face`: tải ảnh của một người

- Header: `Authorization: Bearer <token>` của bất kỳ ai trong phòng.
- Thành công: `200`, body là file JPEG, kèm `Content-Type: image/jpeg`, `Cache-Control: private, no-store`, `X-Content-Type-Options: nosniff`.

### Lỗi

| Tình huống | HTTP | `code` |
| --- | --- | --- |
| Mã phòng không tồn tại hoặc sai định dạng | 404 | `not_found` |
| Người chơi chưa có ảnh, không tồn tại, hoặc `player_id` không phải UUID | 404 | `not_found` |
| Thiếu header `Authorization`, sai định dạng `Bearer`, hoặc token không thuộc phòng | 401 | `unauthorized` |
| Phòng không ở lobby | 409 | `not_in_lobby` |
| `Content-Type` không phải `image/jpeg` (chỉ `PUT`) | 415 | `bad_request` |
| Body không phải JPEG hoặc lớn hơn 32 KiB | 422 | `validation_error` |
| Body lớn hơn `HTTP_BODY_LIMIT_BYTES` | 413 | (body rỗng) |

CORS sẵn có đã cho phép `PUT`, `DELETE` và header `Authorization`, nên không phải đổi cấu hình.

## Trong `state`

`players[].face`: `number | null`. Là số phiên bản ảnh của người đó, `null` khi chưa có ảnh. Khi túi mù bốc ra [tráo tên](shuffle-names.md), trong ván đây là ảnh của người **được hiện ra**, và `player_id` trong API tải ảnh là id đã tráo. Xem [realtime-protocol.md](realtime-protocol.md#cấu-trúc-statedata). Mode [đổi tên giả](secret-mode.md#mode-đổi-tên-giả) không đổi ảnh.

## Dữ liệu

- Không lưu DB, không có migration, không thêm biến môi trường hay crate.
- Bộ nhớ: tối đa 32 KiB × 15 người ≈ 480 KiB mỗi phòng.

## Kiểm thử

- Unit test [domain/face.rs](../../src/domain/face.rs): nhận JPEG đúng giới hạn, từ chối ảnh quá lớn, ảnh không phải JPEG, ảnh thiếu đuôi; `Debug` không in nội dung ảnh.
- Unit test [domain/lobby.rs](../../src/domain/lobby.rs): số phiên bản tăng dần, xóa ảnh, chỉ đổi được ở lobby, bị kick thì mất ảnh.
- Unit test [realtime/mod.rs](../../src/realtime/mod.rs): tải ảnh thì `state` có `"face":1`, đọc lại đúng ảnh, token sai bị từ chối, xóa xong thì 404.
- [tests/faces.rs](../../tests/faces.rs), không cần DB: tải lên, tải xuống, header trả về, xóa; token thiếu, sai hoặc của phòng khác; sai `Content-Type`, không phải JPEG, quá 32 KiB, quá giới hạn body; phòng hoặc người chơi không tồn tại.

## Giới hạn

- Server không giải mã ảnh, nên một file có chữ ký JPEG nhưng nội dung hỏng vẫn được nhận. FE phải chịu được ảnh không vẽ được.
- HTTP không có giới hạn tần suất. Mỗi lần tải ảnh gửi `state` cho cả phòng.
- Chưa có test WebSocket đầu-cuối cho tình huống đổi ảnh khi đang trong ván; quy tắc này được kiểm tra ở unit test của `Lobby`.
