# Chat mẫu

> **Trạng thái:** đã triển khai ở cả backend và FE. Giao diện: `docs/features/quick-chat.md` trong repo `masoibipbom-FE`.

## Mục đích

Người chơi bấm một câu có sẵn để gửi cho cả phòng, không tự gõ chữ. Câu chat hiện vài giây rồi biến mất. Anh trai chốt luật ngày 2026-12-15.

## Quy tắc

| Tình huống | Ai gửi được |
| --- | --- |
| Ở lobby hoặc đã hết ván (`lobby`, `game_over`) | Mọi người trong phòng |
| Đang trong ván (`in_game`), **kể cả ban đêm** | Chỉ người chơi còn sống. Người chết và quản trò đứng ngoài không gửi được |

- Mọi người đang kết nối đều **thấy** tin, kể cả người gửi, người chết và quản trò đứng ngoài.
- Mỗi người chờ **2 giây** giữa hai câu (`RealtimeTimeouts::chat_cooldown`). Câu bị từ chối không tính lại thời gian chờ; ngắt rồi kết nối lại cũng không xóa thời gian chờ.
- Ván đang tạm dừng vẫn chat được (Claude chọn).
- Tin không lưu vào `state` hay database. Người vào lại phòng không thấy tin cũ. Câu gửi trong ván được giữ trong RAM tới hết ván để đưa vào [cuốn phim sự thật](truth-film.md).
- Thợ săn đã chết đang tới lượt bắn được tính là người chết, nên không chat được.

## Danh sách câu

Server chỉ gửi `phrase`; FE giữ phần chữ hiển thị theo bảng này.

| `phrase` | Câu hiển thị |
| --- | --- |
| `not_wolf` | T không phải Sói! |
| `trust_me` | Duma tin t đi! |
| `i_am_human` | T là người mà |
| `crying` | Huhu |
| `suspicious` | Ê nghi lắm nha... |
| `liar` | Xạo quá ba ơi! |
| `why_silent` | Sao im re vậy? |
| `show_proof` | Bằng chứng đâu? |
| `agree` | Chuẩn luôn! |
| `hold_vote` | Khoan, đừng vote t! |
| `hurry_up` | Lẹ lẹ coi! |
| `laughing` | Há há há |

Chỉ đổi chữ thì sửa bảng này và FE. Thêm hoặc bỏ câu thì sửa enum `ChatPhrase` trong [chat.rs](../../src/realtime/chat.rs), test trong cùng file, bảng này, rồi chạy `cargo test` để cập nhật `bindings/`.

## Giao thức

Client gửi:

```json
{ "type": "chat", "req_id": "c-7", "data": { "phrase": "trust_me" } }
```

Người gửi nhận `ack`, sau đó mọi kết nối trong phòng nhận:

```json
{ "type": "chat", "data": { "player_id": "019b…", "phrase": "trust_me" } }
```

Chat không làm thay đổi trạng thái phòng, nên không có `state` mới và `version` không tăng.

| Lỗi | Khi nào |
| --- | --- |
| `not_your_turn` | Đang trong ván mà người gửi đã chết hoặc là quản trò đứng ngoài |
| `rate_limited` | Chưa hết 2 giây kể từ câu trước (dùng chung mã với giới hạn 10 message/giây của kết nối) |
| `bad_message` | Thiếu `phrase`, `phrase` không có trong danh sách, hoặc có trường lạ |

`PROTOCOL_VERSION` vẫn là 1 vì chỉ thêm message mới; message cũ không đổi.

## Mã nguồn

- [chat.rs](../../src/realtime/chat.rs): enum `ChatPhrase`.
- [protocol.rs](../../src/realtime/protocol.rs): parse lệnh `chat`, `ServerMessage::Chat`.
- [room.rs](../../src/realtime/room.rs): `Room::accept_chat` kiểm tra quyền và thời gian chờ.

## Kiểm thử

Không cần DB:

- `cargo test --lib`: mã từng câu trên dây, parse lệnh đúng và sai.
- `cargo test --test ws`: cả phòng nhận tin, không kèm `state`, thời gian chờ tính riêng từng người.
- `cargo test --test game`: người sống chat ban đêm và lúc tạm dừng; người chết và quản trò đứng ngoài bị từ chối trong ván; quản trò đứng ngoài chat lại được khi hết ván.

## Giới hạn

- Chat được ban đêm nên người chơi có thể dùng câu mẫu làm ám hiệu. Anh trai đã chọn chấp nhận điều này.
