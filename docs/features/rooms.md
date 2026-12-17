# Phòng chơi (rooms)

## Mục đích và phạm vi

Tạo phòng, vào phòng bằng mã 6 chữ số và tra cứu thông tin phòng. Phòng chỉ nằm trong RAM của server; server khởi động lại thì mất hết phòng. Không cần đăng nhập: người chơi chỉ nhập nickname và nhận một token dùng riêng cho phòng đó.

Đã triển khai: 3 API HTTP dưới đây (M2.1); kết nối WebSocket `GET /api/v1/rooms/{code}/ws` và các lệnh lobby (đổi cài đặt, kick, nhượng chủ phòng, rời phòng) (M2.2). Phần WebSocket mô tả ở [realtime-protocol.md](realtime-protocol.md#hành-vi-đã-triển-khai-m22). Ảnh mặt người chơi (`/api/v1/rooms/{code}/face`) mô tả ở [player-faces.md](player-faces.md).

Mã nguồn:

- Quy tắc: [domain/lobby.rs](../../src/domain/lobby.rs) (`Nickname`, `RoomCode`, `PlayerToken`, `Lobby`).
- Phòng trong RAM: [realtime/mod.rs](../../src/realtime/mod.rs) (`RoomRegistry`), [realtime/room.rs](../../src/realtime/room.rs) (task của từng phòng).
- HTTP: [routes/rooms.rs](../../src/routes/rooms.rs).

## Quy tắc nghiệp vụ

| Trường | Quy tắc | Nơi kiểm tra |
| --- | --- | --- |
| `nickname` | Trim hai đầu; dài 1..=10 ký tự Unicode; không trùng trong phòng, không phân biệt hoa thường | `Nickname::parse`, `Lobby::join` |
| `code` | 6 chữ số `000000`–`999999`, xử lý dạng chuỗi để giữ số 0 ở đầu, không trùng phòng đang mở | `RoomCode::parse`, `RoomRegistry::create` |
| `token` | 32 byte ngẫu nhiên từ CSPRNG (`rand::rng()`), mã hóa hex 64 ký tự, chỉ có hiệu lực trong phòng đó | `PlayerToken::generate` |
| Sức chứa | Theo `max_players` của phòng (mặc định 15), chỉ đếm người chơi, không tính quản trò đứng ngoài | `Lobby::join` |
| Chủ phòng | Người tạo phòng tự vào phòng và là chủ phòng | `Lobby::create` |

- Token là bí mật: không ghi vào log, `Debug` của `PlayerToken` luôn in `PlayerToken(***)`. Chỉ trả cho client đúng một lần trong response tạo/vào phòng.
- Phòng bị xóa khỏi RAM sau **15 phút** không còn ai kết nối WebSocket (`RealtimeTimeouts::room_idle`). Phòng vừa tạo mà chưa ai kết nối cũng tính như vậy. Người cuối cùng `leave` thì phòng bị xóa ngay.
- Mỗi phòng chạy trong một tokio task riêng, nhận lệnh qua kênh mpsc nên các lệnh vào cùng một phòng được xử lý tuần tự, không cần lock. `RoomRegistry` chỉ khóa `HashMap` mã phòng trong thời gian rất ngắn, không giữ lock qua `.await`.
- Thử tối đa 64 mã ngẫu nhiên khi tạo phòng; không tìm được mã trống thì trả 500 `internal_error`. Với quy mô vài phòng cùng lúc, trường hợp này gần như không xảy ra.

## API

Lỗi dùng định dạng chung `{"error":{"code","message"}}`, xem mục *Lỗi* trong [shared-functions.md](../shared-functions.md). Body JSON không chấp nhận field thừa.

### `POST /api/v1/rooms`: tạo phòng

```json
{ "nickname": "An" }
```

Response `201 Created`:

```json
{ "code": "482915", "player_id": "019b1a2e-7c4d-7f00-9a1b-3c2d4e5f6a7b", "token": "<64 ký tự hex>" }
```

### `POST /api/v1/rooms/{code}/players`: vào phòng

Request giống tạo phòng. Response `201 Created`:

```json
{ "player_id": "019b1a2e-…", "token": "<64 ký tự hex>" }
```

### `GET /api/v1/rooms/{code}`: thông tin phòng

FE dùng để kiểm tra mã phòng trước khi cho nhập nickname.

```json
{ "code": "482915", "status": "lobby", "player_count": 3, "max_players": 15 }
```

`status`: `lobby` | `in_game` | `game_over`. `player_count` không tính quản trò đứng ngoài.

### Lỗi

| Tình huống | HTTP | `code` |
| --- | --- | --- |
| Mã phòng không tồn tại, hoặc không phải 6 chữ số | 404 | `not_found` |
| Phòng đủ người | 409 | `room_full` |
| Nickname đã có người dùng trong phòng | 409 | `nickname_taken` |
| Phòng đang chơi (chưa xảy ra cho tới M3) | 409 | `game_in_progress` |
| Nickname rỗng hoặc quá 10 ký tự | 422 | `validation_error` |
| Sai kiểu, thiếu field, thừa field | 422 | `bad_request` |
| JSON hỏng cú pháp | 400 | `bad_request` |
| Thiếu `Content-Type: application/json` | 415 | `bad_request` |
| Body quá `HTTP_BODY_LIMIT_BYTES` | 413 | (body rỗng) |

## Dữ liệu

- Không lưu DB. Bảng `rooms` của API cũ bị xóa bởi [20261214150000_drop_rooms.sql](../../migrations/20261214150000_drop_rooms.sql). Migration này chạy khi app khởi động với `DATABASE_RUN_MIGRATIONS=true`, xóa luôn dữ liệu trong bảng; anh trai đã đồng ý ngày 2026-12-14.
- Không đổi biến môi trường.

## Thay đổi so với API cũ (không tương thích ngược)

- Bỏ `GET /api/v1/rooms` (danh sách phòng) và phòng định danh bằng UUID; thay bằng mã 6 chữ số.
- Body tạo phòng đổi từ `{name, max_players}` sang `{nickname}`; `max_players` giờ chỉnh qua lệnh WebSocket `update_settings`.

## Kiểm thử

- Unit test trong [domain/lobby.rs](../../src/domain/lobby.rs): nickname (trim, Unicode, so sánh không phân biệt hoa thường), mã phòng (giữ số 0 đầu, chỉ nhận chữ số ASCII), token (64 hex, ẩn trong `Debug`), vào phòng (trùng nickname, đủ người, đang chơi).
- Unit test trong [realtime/mod.rs](../../src/realtime/mod.rs): tạo, vào, xem phòng qua task; mã không tồn tại; phòng tự đóng sau thời gian chờ.
- [tests/http.rs](../../tests/http.rs), không cần DB: các API trên, các mã lỗi 404/409/422/400/415/413.
