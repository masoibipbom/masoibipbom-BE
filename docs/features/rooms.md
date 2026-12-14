# Phòng chơi (rooms)

## Mục đích và phạm vi

Tạo và tra cứu phòng chơi Ma Sói. Hiện mới có tạo, xem chi tiết và danh sách. **Chưa có** tham gia phòng, đổi trạng thái, xóa phòng, xác thực hay phân quyền: mọi client đều gọi được.

Mã nguồn: [domain/room.rs](../../src/domain/room.rs), [repository/room.rs](../../src/repository/room.rs), [routes/rooms.rs](../../src/routes/rooms.rs).

## Quy tắc nghiệp vụ

| Trường | Quy tắc | Nơi kiểm tra |
| --- | --- | --- |
| `name` | Trim hai đầu; sau trim dài 1..=50 ký tự Unicode (không tính theo byte) | `RoomName::parse` + `CHECK (char_length(name) BETWEEN 1 AND 50)` |
| `max_players` | 5..=20 | `MaxPlayers::new` + `CHECK (max_players BETWEEN 5 AND 20)` |
| `status` | `waiting` \| `playing` \| `finished`; phòng mới luôn là `waiting` | `RoomStatus` + `CHECK (status IN (...))` |
| `id` | UUID v7 do app sinh (sắp xếp được theo thời gian) | `Uuid::now_v7()` |

Giới hạn 5..=20 người chơi là giả định ban đầu, có thể điều chỉnh theo luật chơi thực tế. Khi đổi, cập nhật **cả** hằng số trong domain lẫn migration mới.

## API

Lỗi dùng định dạng chung `{"error":{"code","message"}}`, xem mục *Lỗi* trong [shared-functions.md](../shared-functions.md).

### `POST /api/v1/rooms`: tạo phòng

Request (`Content-Type: application/json`, không chấp nhận field thừa):

```json
{ "name": "Làng Sói", "max_players": 12 }
```

Response `201 Created`, header `Location: /api/v1/rooms/{id}`:

```json
{
  "id": "019b1a2e-7c4d-7f00-9a1b-3c2d4e5f6a7b",
  "name": "Làng Sói",
  "max_players": 12,
  "status": "waiting",
  "created_at": "2026-12-14T02:53:25.777595Z"
}
```

| Tình huống | HTTP | `code` |
| --- | --- | --- |
| Tên rỗng / quá 50 ký tự, `max_players` ngoài 5..=20 | 422 | `validation_error` |
| Sai kiểu, thiếu field, thừa field | 422 | `bad_request` |
| JSON hỏng cú pháp | 400 | `bad_request` |
| Thiếu `Content-Type: application/json` | 415 | `bad_request` |
| Body quá `HTTP_BODY_LIMIT_BYTES` | 413 | (body rỗng) |

### `GET /api/v1/rooms`: danh sách

Query: `limit` (1..=100, mặc định 20), `offset` (≥ 0, mặc định 0). Sắp xếp phòng mới nhất trước, `id` giảm dần làm tiêu chí phụ.

```json
{ "items": [ { "id": "…", "name": "…", "max_players": 12, "status": "waiting", "created_at": "…" } ], "limit": 20, "offset": 0 }
```

- `limit=0` hoặc `limit>100` trả 422 `validation_error`.
- Giá trị không phải số nguyên không âm trả 400 `bad_request`.
- Phân trang bằng offset: nếu có phòng mới được tạo giữa hai lần gọi, trang sau có thể lặp phần tử. Khi danh sách lớn, cân nhắc chuyển sang cursor.

### `GET /api/v1/rooms/{id}`: chi tiết

- `200` trả về object phòng như trên.
- `id` không phải UUID trả 400 `bad_request`.
- Không tìm thấy trả 404 `not_found`.

## Dữ liệu

- Bảng `rooms`, tạo bởi [20261214000000_create_rooms.sql](../../migrations/20261214000000_create_rooms.sql).
- Index `rooms_created_at_id_idx (created_at DESC, id DESC)` phục vụ danh sách.

## Kiểm thử

- Unit test trong `domain/room.rs` và `domain/pagination.rs`: biên độ dài tên (kể cả ký tự Unicode nhiều byte), biên `max_players`, parse trạng thái.
- [tests/http.rs](../../tests/http.rs), không cần DB: validation, payload sai, 413, path/query sai.
- [tests/rooms_db.rs](../../tests/rooms_db.rs), cần `TEST_DATABASE_URL` và chạy `cargo test -- --ignored`: tạo rồi đọc lại, 404, thứ tự và `limit` của danh sách. Test tự xóa các dòng nó tạo.
