# Giao thức realtime (WebSocket)

> **Trạng thái: đang triển khai.** Đã có phần HTTP (M2.1), kết nối WebSocket và các lệnh lobby (M2.2, xem [M2.2](#hành-vi-đã-triển-khai-m22)). Đã có vòng lặp ván: `start_game`, đồng hồ, mọi pha, lệnh trong ván, cutscene, góc nhìn riêng, `return_to_lobby` (M3.1, xem [M3.1](#hành-vi-đã-triển-khai-m31)). Đã có tạm dừng khi rớt mạng, quyền quản trò và `vote_resume` (M3.2, xem [M3.2](#hành-vi-đã-triển-khai-m32)). Lưu lịch sử ván khi kết thúc (M4): [game-history.md](game-history.md). Đã có chat mẫu: [quick-chat.md](quick-chat.md). Các quyết định nghiệp vụ đã được anh trai chốt ngày 2026-12-14. Luật chơi nằm ở [game-rules.md](../game-rules.md). Những chỗ ghi "Claude chọn" là chi tiết kỹ thuật. Khi triển khai, cập nhật tài liệu này cho khớp với mã.

## Mục đích và phạm vi

- Kết nối các điện thoại trong cùng một phòng: lobby, chia vai, hành động ban đêm, bỏ phiếu, cutscene, vào lại sau khi rớt mạng.
- **Server quyết định mọi thứ.** Mỗi client chỉ nhận đúng thông tin người đó được phép biết. Client không bao giờ nhận vai của người khác, trừ khi luật cho phép: người chết bị lộ vai khi bật tùy chọn, quản trò đứng ngoài, hoặc ván đã kết thúc.

Các quyết định đã chốt với anh trai ngày 2026-12-14:

- Phòng và ván chỉ nằm trong RAM. Postgres chỉ lưu lịch sử ván đã xong.
- Token theo phòng, giữ trong RAM. Không cần bảng sessions.
- Bỏ phiếu công khai theo thời gian thực.
- Kết nối mới thay thế kết nối cũ có cùng token.

## Tổng quan luồng

```mermaid
sequenceDiagram
    participant C as Client
    participant H as HTTP /api/v1
    participant W as WebSocket
    C->>H: POST /rooms {nickname} (tạo phòng)
    H-->>C: {code, player_id, token}
    Note over C: Người khác: POST /rooms/{code}/players {nickname}
    C->>W: GET /rooms/{code}/ws (upgrade)
    C->>W: auth {token, protocol_version}
    W-->>C: welcome + state (góc nhìn riêng)
    loop Mỗi thay đổi trạng thái
        C->>W: lệnh (vote, night_action...)
        W-->>C: ack | error
        W-->>C: state mới (+ cutscene nếu có)
    end
```

## Phần HTTP

Định dạng lỗi giữ hợp đồng chung `{"error":{"code","message"}}`. 3 endpoint đầu **đã triển khai ở M2.1**; chi tiết, ví dụ và mã lỗi đầy đủ nằm ở [rooms.md](rooms.md). Endpoint `/ws` đã triển khai ở M2.2. API `rooms` cũ (lưu DB) đã bị gỡ, bảng `rooms` bị xóa bằng migration `20261214150000_drop_rooms.sql` (anh trai đã đồng ý).

| Method | Path | Body | Kết quả |
| --- | --- | --- | --- |
| POST | `/api/v1/rooms` | `{"nickname":"An"}` | `201 {"code":"482915","player_id":"…","token":"…"}`. Người tạo tự vào phòng và là chủ phòng |
| POST | `/api/v1/rooms/{code}/players` | `{"nickname":"Bình"}` | `201 {"player_id":"…","token":"…"}` |
| GET | `/api/v1/rooms/{code}` | — | `200 {"code","status","player_count","max_players"}`. FE dùng để kiểm tra mã phòng trước khi nhập nickname |
| GET | `/api/v1/rooms/{code}/ws` | — | Upgrade lên WebSocket |
| PUT, DELETE | `/api/v1/rooms/{code}/face` | JPEG (chỉ `PUT`) | `204`. Đổi hoặc xóa ảnh mặt của mình, chỉ ở lobby. Xem [player-faces.md](player-faces.md) |
| GET | `/api/v1/rooms/{code}/players/{player_id}/face` | — | `200` JPEG. Ảnh mặt của một người trong phòng. Xem [player-faces.md](player-faces.md) |

| Tình huống | HTTP | `code` |
| --- | --- | --- |
| Mã phòng không tồn tại | 404 | `not_found` |
| Phòng đủ người | 409 | `room_full` |
| Nickname đã có người dùng trong phòng | 409 | `nickname_taken` |
| Phòng đang chơi; người mới không vào được, người cũ vào lại bằng token | 409 | `game_in_progress` |
| Nickname sai quy tắc | 422 | `validation_error` |
| Upgrade `/ws` thiếu header `Origin` hoặc Origin không nằm trong `CORS_ALLOWED_ORIGINS` (anh trai chốt ngày 2026-12-14) | 403 | `origin_not_allowed` |
| Upgrade `/ws` tới phòng không tồn tại hoặc mã sai định dạng | 404 | `not_found` |
| Gọi `/ws` mà không phải request upgrade WebSocket | 400 (hoặc mã của rejection) | `bad_request` |

**Quy tắc:**

- Nickname được trim, dài 1..=10 ký tự Unicode, không được trùng trong phòng (không phân biệt hoa thường).
- Mã phòng gồm **6 chữ số** (000000–999999), xử lý dạng chuỗi để giữ số 0 ở đầu, không trùng với phòng đang tồn tại. QR chứa link `<FE_ORIGIN>/join/{CODE}`.
- Phòng bị xóa khỏi RAM khi **15 phút** không còn ai kết nối.
- Token là 32 byte ngẫu nhiên từ CSPRNG (crate `rand`), mã hóa thành chuỗi hex 64 ký tự, chỉ có hiệu lực trong phòng đó. Anh trai chốt hex để không thêm crate mã hóa. Client lưu token trong `localStorage` theo mã phòng.

## Kết nối WebSocket

- Mỗi thiết bị mở 1 kết nối cho 1 phòng. Chỉ dùng **text frame chứa JSON**, mỗi frame tối đa **4 KiB**.
- **Kiểm tra `Origin`** khi upgrade, so khớp chính xác với `CORS_ALLOWED_ORIGINS`. CORS của trình duyệt không bảo vệ WebSocket nên server phải tự kiểm tra. Thiếu header `Origin` cũng bị từ chối 403.
- **Xác thực bằng message đầu tiên**, không đưa token lên URL để tránh lọt vào log của proxy. Sau khi upgrade, client có **10 giây** để gửi `auth`, quá hạn thì server đóng kết nối với mã 4001.
- Có kết nối mới dùng cùng token thì kết nối cũ bị đóng với mã 4003 `session_replaced`.
- **Heartbeat:** client gửi `ping` mỗi **25 giây**, server trả `pong`. Server không nhận được message nào trong **60 giây** thì coi người đó đã rớt mạng. Heartbeat cũng giúp server trên Render Free không bị ngủ giữa ván.
- **Giới hạn tần suất (đã chốt):** tối đa 10 message/giây cho mỗi kết nối. Đây là lưới an toàn chặn bug FE hoặc spam, chơi bình thường không chạm tới. Vượt thì server trả lỗi `rate_limited` cho message đó và **không** ngắt kết nối.

### Định dạng message

Client gửi lên:

```json
{ "type": "vote", "req_id": "c-42", "data": { "target": "019b…" } }
```

- `req_id` là chuỗi tùy chọn do client tự đặt, tối đa 32 ký tự. Server gửi lại `req_id` trong `ack` hoặc `error` để client biết lệnh nào thành công.
- `data` có thể bỏ nếu lệnh không có tham số.

Server gửi xuống:

```json
{ "type": "state", "data": { … } }
```

`PROTOCOL_VERSION = 1`. Client gửi kèm trong `auth`. Nếu không khớp, server đóng kết nối với mã 4005.

**Thay đổi phá vỡ tương thích ngày 2026-12-16:** bỏ lệnh `hunter_shoot`, pha `hunter_shot` và `moderator.hunter`; Thợ săn chọn trước bằng `hunter_aim`. `PROTOCOL_VERSION` vẫn là 1 (Claude chọn), nên BE và FE phải lên cùng lúc.

**Thay đổi phá vỡ tương thích ngày 2026-12-18:** bỏ cài đặt `shuffle_names` (có từ sáng cùng ngày), thay bằng `secret_mode` + `secret_pool` ([secret-mode.md](secret-mode.md)). FE chưa dùng cài đặt cũ. `PROTOCOL_VERSION` vẫn là 1.

Thêm ngày 2026-12-18 (không phá vỡ tương thích): lệnh `spin`, `prompt.spin_result`, `prompt.spin_mode`, `secret_pool.spin`, giá trị `"spin"` của `moderator.secret_mode` và `film.secret_mode`.

Thêm ngày 2026-12-18 cho mode [Sói Đầu Đàn đơn độc](lone-alpha-mode.md) (không phá vỡ tương thích):

- Dạng `wolf_choose {targets: [id, id]}`.
- `prompt.bite_count` và `prompt.wolf_second_choices`.
- `secret_pool.lone_alpha`.
- `moderator.night.wolf_second_choices` và `moderator.night.second_bitten`.
- `second_bitten` trong mục `night` của phim.
- Giá trị `"lone_alpha"` của `moderator.secret_mode` và `film.secret_mode`.

Kiểu TypeScript của mọi message hai chiều (`ServerMessage`, `ClientMessage`, `StateView`…) và DTO HTTP được sinh từ mã Rust vào thư mục `bindings/` bằng `ts-rs`; FE dùng các file này thay vì tự viết. Cách sinh và giới hạn: mục *Kiểu TypeScript cho FE* trong [shared-functions.md](../shared-functions.md).

## Mô hình đồng bộ: gửi lại toàn bộ trạng thái

Mỗi khi trạng thái phòng thay đổi, server gửi cho **từng người** một message `state` chứa **toàn bộ góc nhìn của người đó**, không gửi phần thay đổi (diff).

- Phòng tối đa 15 người nên mỗi message chỉ vài KB. Đổi lại, client không bao giờ bị lệch trạng thái, và vào lại phòng chỉ cần nhận một `state`.
- `state.version` tăng dần. Client bỏ qua message có `version` nhỏ hơn bản đang có.
- Mốc thời gian gửi dạng `deadline_at` (UTC, ISO 8601), kèm `server_time` để client tự bù lệch đồng hồ.
- Hiệu ứng tức thời (cutscene) gửi bằng message riêng `cutscene`. Message này không cần gửi lại cho người vào lại phòng.

### Cấu trúc `state.data`

```jsonc
{
  "version": 57,
  "server_time": "2026-12-14T13:00:00.000Z",
  "room": {
    "code": "482915",
    "status": "in_game",             // lobby | in_game | game_over
    "host_id": "…",
    "settings": { … },               // xem mục Cài đặt phòng
    "role_setup": { "wolves": 2, "villagers": 3, "valid": true },  // chỉ đọc, xem mục Cài đặt phòng
    "paused": null                   // hoặc {"disconnected":["…"],"resume_votes":["…"],"by_moderator":false}
  },
  "players": [
    {
      "id": "…", "nickname": "An", "seat": 0,
      "real_nickname": null,          // tên thật khi túi mù ra đổi tên giả; chỉ quản trò đứng ngoài và người cheat nhận
      "connected": true, "alive": true,
      "is_host": true, "is_spectator": false,
      "role": null,                   // chỉ có giá trị khi người xem được phép biết
      "turned": false,                // Bán sói đã hóa Sói; chỉ true khi role đang hiện là half_wolf
      "face": 3                       // số phiên bản ảnh mặt, null khi chưa có; xem player-faces.md
    }
  ],
  "you": {
    "player_id": "…",
    "role": "seer",                   // null khi đang ở lobby
    "turned": false,                 // true khi chính mình là Bán sói đã hóa Sói
    "alive": true,
    "lover_id": null,                 // chỉ 2 người yêu thấy nhau
    "knowledge": {
      "seer_results": [ { "target": "…", "alignment": "evil" } ],   // good | evil | unknown
      "detective_results": [ { "targets": ["…", "…"], "same_side": false } ],   // chỉ Thám tử
      "wolf_team": [],                // Sói (kể cả Bán sói đã hóa) thấy đồng đội; Kẻ phản bội thấy cả bầy
      "wolf_roles": {},               // chỉ bầy Sói: {id: "wolf_shaman" | "alpha_wolf"}
      "hexed": null,                  // chỉ bầy Sói: người đang bị yểm
      "holy_water_target": null,      // chỉ Mục Sư: người đã bị vẩy, null là chưa dùng
      "witch": { "save_used": false, "poison_used": false },
      "guard_last_target": null,
      "cupid_pair": null,             // chỉ Cupid thấy: hai người đã được ghép
      "elder_bitten": null,           // chỉ Già làng: true từ sáng sau lần bị cắn trúng đầu tiên
      "charmed": [],                  // Kẻ thổi sáo và người đã bị mê hoặc: mọi người đã bị mê hoặc
      "hunter_target": null,          // chỉ Thợ săn: người sẽ chết theo
      "trap_target": null,            // chỉ Thợ săn quái thú: người đang có bẫy
      "trap_outcome": null,           // chỉ Thợ săn quái thú: killed_wolf | blocked_kill
      "headhunter": null              // chỉ Thợ săn người: {"target": "…", "joined_village": false}
    },
    "cheat": null                     // chỉ người cheat j97: {"picked_role": "seer" | null}, xem cheat-code.md
  },
  "phase": {
    "kind": "night",                  // lobby | role_reveal | night | dawn | discussion | vote | game_over
    "night": 2,
    "step": "seer",                   // cupid | guard | beast_hunter | hunter | wolves | witch | seer | detective | piper, chỉ có khi kind = night
    "deadline_at": "2026-12-14T13:00:25.000Z",
    "cutscene_until": null,           // lúc cutscene đang chiếu xong; null nếu không có
    "last_deaths": [],                // ai chết ở lần công bố gần nhất (sáng, treo cổ)
    "holy_water_deaths": [],          // ai chết vì nước thánh hôm nay, kể cả người chết theo
    "suspects": [],                   // ai bị nghi nhất đêm qua, từ lúc trời sáng tới khi đêm sau bắt đầu; xem village-hunch.md
    "bear_growl": false,              // gấu gầm sáng nay, từ lúc trời sáng tới khi đêm sau bắt đầu
    "powers_lost": false,             // phe Dân đã mất năng lực vì làng treo Già làng, tới hết ván
    "votes": {},                      // chỉ có khi kind = vote: {voter_id: target_id | null}, công khai
    "result": null                    // chỉ có khi game_over: {"winner":"village|werewolves|lovers|fool|piper|headhunter"|null,"winners":[…]}; winner null là không ai thắng
  },
  "prompt": {                         // việc người này cần làm lúc này, null nếu không có
    "action": "seer_check",
    "targets": ["…", "…"],
    "submitted": false,
    "spin_result": null,              // chỉ mode vòng quay: kết quả quay của mình ở bước này
    "spin_mode": false                // true ở mọi prompt đêm khi ván đang ở mode vòng quay
  },
  "moderator": null                   // chỉ quản trò đứng ngoài (và người cheat j97), xem mục M3.1
}
```

**Quy tắc ẩn thông tin:**

- **Tráo tên:** khi túi mù bốc ra mode `shuffle_names`, mọi id người chơi trong `state` (trừ `you.player_id` và `moderator`) là id **đã tráo** theo người xem, và id trong lệnh gửi lên cũng phải là id đã tráo đó. Lấy id từ chính `state` thì luôn đúng. Chi tiết: [shuffle-names.md](shuffle-names.md).
- `players[].role` chỉ có giá trị khi thuộc một trong các trường hợp sau:
  - Đó là chính mình.
  - Người đó đã chết và phòng bật `reveal_role_on_death`.
  - Người xem là quản trò đứng ngoài.
  - Ván đã kết thúc.
  - Người xem là người cheat `j97` khi server bật `CHEAT_CODE_ENABLED` ([cheat-code.md](cheat-code.md)).
- `lover_id` không bao giờ bị lộ khi người đó chết, kể cả khi bật lộ vai.
- `role` có thể là `werewolf`, `villager`, `seer`, `guard`, `witch`, `hunter`, `cupid`, `half_wolf`, `fool`, `traitor`, `bear_tamer`, `elder`, `piper`, `beast_hunter`, `headhunter`, `detective`, `wolf_shaman`, `alpha_wolf`, `priest`. `players[].turned` đi cùng `players[].role`: chỉ có thể `true` khi `role` đang hiện là `half_wolf`, còn lại luôn `false`, nên không lộ việc hóa Sói khi vai còn bị ẩn. Luật Bán sói, Gã hề (`fool`), Kẻ phản bội (`traitor`), Người nuôi gấu (`bear_tamer`), Già làng (`elder`), Kẻ thổi sáo (`piper`), Thợ săn quái thú (`beast_hunter`), Thợ săn người (`headhunter`), Thám tử (`detective`), Sói Pháp Sư (`wolf_shaman`) và Sói Đầu Đàn (`alpha_wolf`): [game-rules.md](../game-rules.md).
- **Thao tác giả:** ở mỗi bước đêm, mọi người còn sống đều nhận `prompt` có cùng cấu trúc. Người không có vai thực hiện bước đó nhận `"action": "decoy"`, với nội dung "chọn người bạn nghi ngờ". Kết quả chỉ dùng để công bố `phase.suspects` ([village-hunch.md](village-hunch.md)) và cho phim cuối ván ([truth-film.md](truth-film.md)).
- **Không lộ thông tin qua thời gian:** một vai có trong ván thì bước đêm của vai đó **luôn chạy**, kể cả khi người giữ vai đã chết. Bước đêm chỉ kết thúc sớm khi **mọi người còn sống** đã gửi xong. Bước của vai bị tắt trong cài đặt thì bỏ qua hẳn, vì cài đặt là công khai.
  - Ở bước `wolves`, Sói được coi là đã gửi xong khi **tất cả Sói còn sống** chọn trùng một người. Nếu một Sói đổi lựa chọn làm mất sự thống nhất thì cả nhóm Sói trở lại trạng thái chưa gửi xong. Đây là điều kiện kết thúc bước; `prompt.submitted` của từng Sói là `true` ngay khi Sói đó đã chọn. Hết giờ mà còn lệch thì mục tiêu được [đếm theo phiếu](../game-rules.md#bầy-sói-bỏ-phiếu).
- `players[].seat` là số thứ tự theo lúc vào phòng, bắt đầu từ 0. Ở lobby, khi có người rời hoặc bị kick, số của những người vào sau được dồn lên để dãy số luôn liền mạch. Trong ván không ai rời phòng nên `seat` không đổi. Người nuôi gấu xét hai người chơi liền trước và liền sau theo thứ tự này, vòng tròn; quản trò đứng ngoài không phải người chơi nên bị bỏ qua khi xét ghế sát bên (anh trai chốt ngày 2026-12-15).
- `players[].real_nickname` chỉ khác `null` khi túi mù bốc ra [đổi tên giả](secret-mode.md#mode-đổi-tên-giả), ván chưa `game_over`, và người xem là quản trò đứng ngoài hoặc người cheat `j97`. Khi đó `nickname` là tên giả và `real_nickname` là tên thật.

## Lệnh client gửi lên

### Chung

| `type` | `data` | Ai gửi | Ghi chú |
| --- | --- | --- | --- |
| `auth` | `{token, protocol_version}` | Mọi người | Phải là message đầu tiên |
| `ping` | — | Mọi người | Server trả `pong` |
| `leave` | — | Mọi người | Rời phòng. Chỉ dùng được ở lobby. Server trả `ack` rồi đóng kết nối với mã 4006. Đang chơi thì đóng app sẽ được tính là rớt mạng |
| `chat` | `{phrase}` | Mọi người; trong ván chỉ người còn sống | Gửi một câu chat mẫu cho cả phòng. Quy tắc và danh sách câu: [quick-chat.md](quick-chat.md) |

### Lobby

| `type` | `data` | Ai gửi |
| --- | --- | --- |
| `update_settings` | object cài đặt (một phần hoặc đủ) | Chủ phòng |
| `kick` | `{player_id}` | Chủ phòng. Chỉ dùng được ở lobby |
| `transfer_host` | `{player_id}` | Chủ phòng, dùng được mọi lúc, trừ chế độ `host_spectates` khi đang trong ván (trả `invalid_phase`). Chỉ nhượng được cho người khác **đang kết nối**; người đang rớt mạng trả `invalid_target` (anh trai chốt ngày 2026-12-14) |
| `start_game` | — | Chủ phòng. Cần ít nhất 5 người chơi, không tính quản trò đứng ngoài, và bộ vai phải hợp lệ |
| `return_to_lobby` | — | Chủ phòng, sau khi ván kết thúc, để chơi ván mới |
| `pick_role` | `{role}` | Người cheat `j97`, chỉ ở lobby. Chọn trước vai của mình, `role: null` để hủy. Chỉ người gửi nhận `ack` và `state`. Chi tiết: [cheat-code.md](cheat-code.md) |

### Trong ván

| `type` | `data` | Khi nào |
| --- | --- | --- |
| `ready` | — | Ở `role_reveal`: đã xem vai xong. Đủ người sẵn sàng thì sang đêm ngay; tối đa 30 giây |
| `cupid_pair` | `{a, b}` | Bước `cupid` (đêm 1). Gửi một lần. Hai người khác nhau, được chọn chính mình. Hết giờ chưa gửi thì máy ghép ngẫu nhiên |
| `guard_protect` | `{target}` | Bước `guard`. Gửi một lần. Không được trùng người đã bảo vệ đêm ngay trước. Hết giờ chưa gửi thì máy chọn ngẫu nhiên thay |
| `beast_hunter_trap` | `{target}` | Bước `beast_hunter`. Gửi một lần. Được chọn chính mình, không được trùng `you.knowledge.trap_target`. Hết giờ chưa gửi thì máy đặt ngẫu nhiên thay |
| `hunter_aim` | `{target}` | Bước `hunter`. Gửi một lần. Không được chọn chính mình, được chọn lại người cũ. Hết giờ chưa gửi thì giữ `you.knowledge.hunter_target`; chưa có hoặc người đó đã chết thì máy chọn ngẫu nhiên |
| `wolf_choose` | `{target}` hoặc `{targets: [id, id]}` | Bước `wolves`. Được đổi lựa chọn. Được chọn Sói, kể cả chính mình. Tất cả Sói còn sống chọn trùng một người thì chốt mục tiêu; hết giờ mà còn lệch thì người nhiều phiếu nhất bị cắn (Sói Đầu Đàn tính 2 phiếu), hòa thì máy chọn ngẫu nhiên. Dạng `{targets}` chỉ dùng khi prompt có `bite_count: 2` (mode [Sói Đầu Đàn đơn độc](lone-alpha-mode.md)). Khi đó phải là 2 người còn sống, khác nhau, không phải chính mình, và dạng `{target}` trả `invalid_target`. Ở ván thường, `{targets}` trả `invalid_target`. Mảng không đúng 2 người trả `bad_message` |
| `witch_act` | `{save: bool, poison: id \| null}` | Bước `witch`. Gửi một lần. Prompt kèm `bitten_id` (có thể null). Không được đầu độc chính mình |
| `seer_check` | `{target}` | Bước `seer`. Gửi một lần. Không được soi chính mình. Kết quả xuất hiện ngay trong `you.knowledge.seer_results`. Hết giờ chưa gửi thì máy soi ngẫu nhiên thay, kết quả cũng nằm ở đó khi bước kết thúc |
| `detective_check` | `{targets: [id, id]}` | Bước `detective`. Gửi một lần. Hai người khác nhau, còn sống, không phải chính mình; sai thì trả `invalid_target`. Mảng không đúng 2 người trả `bad_message`. Kết quả xuất hiện ngay trong `you.knowledge.detective_results`. Hết giờ chưa gửi thì máy chọn ngẫu nhiên 2 người thay, kết quả cũng nằm ở đó khi bước kết thúc |
| `piper_charm` | `{targets: [id, …]}` | Bước `piper`. Gửi một lần. Phải đủ `prompt.charm_count` người khác nhau, chưa bị mê hoặc, không phải chính mình; sai thì trả `invalid_target`. Mảng rỗng hoặc quá 2 người trả `bad_message`. Hết giờ chưa gửi thì máy chọn ngẫu nhiên thay |
| `decoy` | `{target}` | Mọi bước đêm, với người nhận prompt giả. Gửi một lần |
| `spin` | không có hoặc `{}` | Chỉ khi túi mù ra [vòng quay](spin-mode.md), ở mọi bước đêm, thay cho mọi lệnh chọn người ở trên (kể cả `decoy` và bình độc của `witch_act`; lệnh chọn tay khi đó trả `invalid_phase`). Quay một lần, lần hai trả `already_submitted`. Kết quả ở `prompt.spin_result`. Ván không ở mode này thì trả `invalid_phase` |
| `shaman_hex` | `{target}` | Pha `discussion`, chỉ Sói Pháp Sư còn sống; người khác nhận `not_your_turn`. Mỗi ngày một lần, gửi lại trả `already_submitted`. Mục tiêu là Sói (kể cả chính mình) hoặc đã chết thì trả `invalid_target`. Hết pha mà chưa gửi thì bỏ qua |
| `priest_splash` | `{target}` | Pha `discussion`, chỉ Mục Sư còn sống và còn năng lực; người khác nhận `not_your_turn`. Một lần cả ván, gửi lại trả `already_submitted`. Mục tiêu là chính mình hoặc đã chết thì trả `invalid_target`. Luật: [Nước thánh của Mục Sư](../game-rules.md#nước-thánh-của-mục-sư) |
| `vote` | `{target: id \| null}` | Pha `vote`. `null` là bỏ phiếu trắng. Không được vote chính mình. Được đổi phiếu tới khi hết giờ |
| `vote_resume` | — | Khi ván tạm dừng **và chủ phòng đang rớt mạng**. Quá bán số người đang kết nối gửi lệnh này thì ván chạy tiếp |

`prompt.targets` ở mọi bước đêm đều là tất cả người còn sống, kể cả chính mình, để danh sách trên màn hình không làm lộ vai. Chọn sai luật thì server trả `invalid_target`.

Ở bước `wolves`, các Sói thấy lựa chọn hiện tại của nhau qua `prompt.wolf_choices` (`{wolf_id: target_id}`). Người không phải Sói không nhận trường này. Khi Sói cắn 2 người (`prompt.bite_count: 2`), `wolf_choices` là mục tiêu thứ nhất và `prompt.wolf_second_choices` (`{wolf_id: target_id}`) là mục tiêu thứ hai.

### Quyền quản trò

| `type` | `data` | Ghi chú |
| --- | --- | --- |
| `mod_skip` | — | Kết thúc ngay bước hoặc pha hiện tại |
| `mod_extend` | `{seconds}` | Cộng thêm thời gian, 1..=300 giây mỗi lần |
| `mod_pause` / `mod_resume` | — | Tạm dừng hoặc tiếp tục. `mod_resume` cũng là nút "chơi tiếp" khi có người rớt mạng |
| `end_game` | — | Kết thúc ván ngay, không ai thắng |

Ở `host_plays` và `host_spectates`, chủ phòng có đủ các lệnh trên. Ở chế độ `auto` (máy làm quản trò), trong ván chủ phòng chỉ có:

- `mod_skip` và `mod_extend`, **chỉ trong pha `discussion` và `vote`**. Dùng ở pha khác thì bị lỗi `invalid_phase`.
- `mod_resume` (chơi tiếp khi có người rớt mạng) và `end_game`.
- Không có `mod_pause`: gửi lệnh này thì bị lỗi `not_host`, vì ở chế độ này máy mới là quản trò (Claude chọn mã lỗi).

Đồng hồ **luôn chạy** ở mọi chế độ. Quản trò người chỉ có thêm quyền can thiệp. Hành vi chi tiết: [M3.2](#hành-vi-đã-triển-khai-m32).

## Sự kiện server gửi xuống

| `type` | `data` | Ghi chú |
| --- | --- | --- |
| `welcome` | `{protocol_version, player_id}` | Sau khi `auth` thành công. Ngay sau đó là một `state` |
| `state` | xem trên | Mỗi khi có thay đổi |
| `cutscene` | `{id}` | Client phát video tương ứng. Không gửi lại khi vào lại phòng |
| `chat` | `{player_id, phrase}` | Có người gửi chat mẫu. Không gửi lại khi vào lại phòng. Khi túi mù bốc ra mode `shuffle_names`, trong ván `player_id` được dịch theo người nhận |
| `film` | `{players, entries}` | Diễn biến thật của ván, chỉ gửi khi đã hết ván. Gửi lại khi vào lại phòng ở `game_over`: [truth-film.md](truth-film.md) |
| `ack` | `{req_id}` | Lệnh hợp lệ đã được nhận |
| `error` | `{req_id?, code, message}` | Lệnh bị từ chối, kết nối vẫn giữ |
| `pong` | — | Trả lời `ping` |
| `closing` | `{code, reason}` | Server sắp đóng kết nối này. Luôn là message cuối, gửi ngay trước close frame, cùng mã và lý do (bảng *Mã đóng kết nối* bên dưới). Thêm ngày 2026-12-18, xem ghi chú dưới bảng |

**Danh sách `cutscene.id`:** `night_falls`, `dawn_no_death`, `dawn_deaths`, `lynch`, `no_lynch`, `hunter_shot`, `cupid_pair`, `lover_died`, `holy_water`, `win_werewolves`, `win_village`, `win_lovers`, `win_fool`, `win_piper`, `win_headhunter`, `no_winner`. `holy_water` phát khi Mục Sư vẩy nước thánh, trúng hay trượt đều như nhau. `win_piper` phát khi Kẻ thổi sáo thắng. `win_headhunter` phát khi làng treo cổ đúng mục tiêu của Thợ săn người còn sống, sau `lynch` và các cutscene chết theo. `win_fool` phát khi Gã hề bị treo cổ, sau `lynch` (và `lover_died` nếu có người chết theo). `no_winner` phát khi ván kết thúc không ai thắng, kể cả do `end_game` (anh trai chốt ngày 2026-12-14). Mô tả từng video và prompt để tạo bằng AI: [cutscene-prompt.md](../cutscene-prompt.md).

Server chờ hết thời lượng cutscene rồi mới chuyển pha tiếp. Đồng hồ của pha chỉ bắt đầu chạy khi video chiếu xong; lệnh gửi trong lúc chiếu vẫn được nhận (anh trai chốt ngày 2026-12-14). Thời lượng từng video là hằng số phía server (`Cutscene::secs`), lấy theo file thật và làm tròn lên theo giây; bảng ở [M3.1](#hành-vi-đã-triển-khai-m31). Ánh xạ sự kiện sang cutscene: cũng xem M3.1.

## Cài đặt phòng

| Trường | Kiểu | Mặc định | Giới hạn |
| --- | --- | --- | --- |
| `max_players` | số | 15 | 5..=15. Chỉ đếm người chơi, không tính quản trò đứng ngoài. Không được nhỏ hơn số người chơi đang trong phòng; vi phạm thì trả `invalid_settings`, chủ phòng phải kick bớt người trước |
| `moderator_mode` | `host_plays` \| `host_spectates` \| `auto` | `auto` | — |
| `roles` | `{seer, guard, witch, hunter, cupid, half_wolf, fool, traitor, bear_tamer, elder, piper, beast_hunter, headhunter, detective, wolf_shaman, alpha_wolf, priest}` kiểu bool | theo gợi ý | Bộ vai theo [game-rules.md](../game-rules.md). Khi gửi lên được bỏ bớt trường; trường không gửi giữ theo bộ đang hiển thị. Gửi chuỗi `"suggested"` để quay lại bộ gợi ý. Bộ vai chỉ bị kiểm tra lúc `start_game` |
| `wolves` | số, chỉ gửi lên | theo số người | 1..=7. Số Sói chủ phòng tự chọn; ngoài khoảng thì trả `invalid_settings`. Phải ít hơn một nửa số người chơi, nhưng điều này chỉ bị kiểm tra lúc `start_game`. Gửi `roles: "suggested"` thì số Sói cũng về tự động. Số đang áp dụng đọc ở `role_setup.wolves`, gồm cả `wolf_shaman` và `alpha_wolf`; bật nhiều hơn số này thì `role_setup.valid = false` và `start_game` trả `invalid_settings` |
| `wolves_customized` | bool, chỉ đọc | false | `true` khi chủ phòng đã chỉnh tay số Sói. Gửi trường này lên thì bị `bad_message` |
| `roles_customized` | bool, chỉ đọc | false | `true` khi chủ phòng đã chỉnh tay bộ vai. Gửi trường này lên thì bị `bad_message` |
| `night_step_secs` | số | 25 | 10..=120 |
| `discussion_secs` | số | 180 | 30..=900 |
| `vote_secs` | số | 30 | 10..=120 |
| `reveal_role_on_death` | bool | false | — |
| `witch_sees_bite_after_save` | bool | true | `false` thì Phù thủy đã dùng bình cứu sẽ không còn thấy `bitten_id` ở các đêm sau |
| `announce_suspects` | bool | true | `false` thì không công bố ai bị nghi nhất đêm qua |
| `secret_mode` | bool | false | Túi mù: mỗi ván bốc đều một mode bí mật trong `secret_pool`. Tắt hết mode trong pool thì server tự đặt `false`; bật khi pool trống thì server bật lại cả pool. Xem [secret-mode.md](secret-mode.md) |
| `secret_pool` | `{shuffle_names, fake_names, spin, lone_alpha}` kiểu bool | bật hết | Mode nào có trong túi mù: [tráo tên](shuffle-names.md), [đổi tên giả](secret-mode.md#mode-đổi-tên-giả), [vòng quay](spin-mode.md), [Sói Đầu Đàn đơn độc](lone-alpha-mode.md). Khi gửi lên được bỏ bớt trường; trường lạ bị `bad_message` |

`settings.roles` trong `state` là bộ vai đặc biệt đang áp dụng cho số người chơi hiện tại (dưới 5 người thì theo bộ của 5 người). Server gửi kèm `room.role_setup` chỉ đọc (anh trai chốt ngày 2026-12-14) để FE không phải tự chép bảng số Sói:

| Trường | Ý nghĩa |
| --- | --- |
| `wolves` | Số Sói đang áp dụng: số chủ phòng chọn, hoặc theo số người chơi hiện tại (dưới 5 người thì tính như 5) |
| `max_wolves` | Số Sói tối đa với số người hiện tại, tức ít hơn một nửa |
| `villagers` | Số Dân còn lại sau Sói và vai đặc biệt; 0 khi bộ vai không hợp lệ |
| `valid` | `false` khi số Sói vượt `max_wolves`, hoặc Sói + vai đặc biệt không chừa được ít nhất 1 Dân. Không xét điều kiện đủ 5 người: thiếu người thì `start_game` báo `not_enough_players` |

Các số trong `update_settings` vượt quá kiểu dữ liệu (ví dụ `max_players: 300`) vẫn trả `invalid_settings` như số ngoài giới hạn; số âm hoặc sai kiểu thì trả `bad_message`. Trường có giá trị `null` được coi như không gửi.

## Mã lỗi

**Trong message `error`** (kết nối vẫn giữ):

| `code` | Ý nghĩa |
| --- | --- |
| `bad_message` | JSON sai cú pháp, sai `type`, sai `data`, hoặc frame quá 4 KiB |
| `not_authenticated` | Gửi lệnh trước `auth` |
| `not_host` | Lệnh chỉ dành cho chủ phòng hoặc quản trò |
| `invalid_phase` | Lệnh không hợp lệ ở pha hiện tại |
| `not_your_turn` | Không có prompt tương ứng cho người này, hoặc người này không được `chat` trong ván |
| `invalid_target` | Mục tiêu không hợp lệ: đã chết, trùng người bảo vệ đêm trước, chọn chính mình khi luật cấm… |
| `already_submitted` | Đã gửi hành động một lần ở bước chỉ cho gửi một lần |
| `invalid_settings` | Cài đặt ngoài giới hạn, hoặc bộ vai không hợp lệ với số người |
| `not_enough_players` | Bắt đầu ván khi chưa đủ 5 người chơi |
| `game_paused` | Lệnh của người chơi hoặc `mod_skip` gửi khi ván đang tạm dừng (Claude chọn thêm mã này, xem [M3.2](#hành-vi-đã-triển-khai-m32)) |
| `rate_limited` | Gửi quá nhanh, hoặc gửi `chat` khi chưa hết 2 giây chờ |
| `internal_error` | Lỗi phía server. Chi tiết chỉ ghi vào log |

**Mã đóng kết nối** (dải 4000–4999 dành cho ứng dụng):

| Mã | Lý do | Client nên |
| --- | --- | --- |
| 4001 | `auth_failed`: token sai hoặc quá 10 giây không gửi `auth` | Xóa token, về màn hình vào phòng |
| 4002 | `kicked` | Báo bị kick, về màn hình chính |
| 4003 | `session_replaced` | Báo "đang mở ở thiết bị khác", **không** tự kết nối lại |
| 4004 | `room_closed` | Về màn hình chính |
| 4005 | `unsupported_protocol_version` | Yêu cầu tải lại trang |
| 4006 | `left`: chính người này vừa gửi `leave` (anh trai chốt ngày 2026-12-14) | Xóa token, về màn hình chính, **không** tự kết nối lại |

**Message `closing` trước khi đóng** (anh trai chốt ngày 2026-12-18): trên server production (Render), close frame do server gửi không tới được client, trong khi text frame vẫn tới. Đã đo ngày 2026-12-18 bằng cả client Node lẫn .NET: sau `leave` và sau `auth` sai đều không nhận được mã đóng; chạy server ở máy thì nhận đúng. Chưa rõ nguyên nhân phía Render. Vì vậy mọi lần server chủ động đóng (`Connection::close` trong [connection.rs](../../src/realtime/connection.rs)) đều gửi trước `{"type":"closing","data":{"code":4006,"reason":"left"}}` với mã và lý do giống close frame. Client nên xử lý `closing` như khi nhận close frame cùng mã, rồi tự đóng socket, không chờ close frame. Gửi `closing` thất bại thì server bỏ qua close frame vì kết nối đã hỏng.

Các trường hợp đóng khác (mất mạng, server khởi động lại, mã 1000 `heartbeat_timeout`, mã 1013 `try_again_later`): client tự kết nối lại theo backoff (1s, 2s, 4s… tối đa 15s) rồi gửi lại `auth` bằng token cũ. Nếu upgrade trả 404 thì phòng không còn (ví dụ server đã khởi động lại, phòng trong RAM bị mất): client về màn hình chính.

## Rớt mạng và vào lại

- Đang ở lobby: người rớt mạng vẫn giữ chỗ cho tới khi chủ phòng kick hoặc phòng bị xóa.
- Đang trong ván: theo [game-rules.md](../game-rules.md#mất-kết-nối-và-sự-cố).
  - Ván **tạm dừng**. Đồng hồ đứng yên và `room.paused` liệt kê những người đang mất kết nối.
  - Tất cả vào lại thì ván tự chạy tiếp.
  - Chủ phòng có thể `mod_resume`.
  - Nếu chủ phòng cũng đang rớt mạng thì dùng `vote_resume`.
- Quản trò đứng ngoài rớt mạng thì ván **không** tạm dừng; máy tạm thời làm quản trò. Khi chủ phòng vào lại thì lấy lại quyền ngay.
- Vào lại phòng chỉ cần gửi `auth` với token cũ, server trả `welcome` và `state` đầy đủ.
- Quy tắc chi tiết (ai làm ván tạm dừng, bỏ qua người rớt mạng sau khi chơi tiếp, đếm phiếu `vote_resume`): [M3.2](#hành-vi-đã-triển-khai-m32).

## Hành vi đã triển khai (M2.2)

Phần này mô tả đúng mã hiện tại: [src/realtime/](../../src/realtime/) và route `/ws` trong [src/routes/rooms.rs](../../src/routes/rooms.rs). Chỗ ghi "Claude chọn" là chi tiết kỹ thuật chưa có trong đặc tả gốc.

**Upgrade.** Thứ tự kiểm tra: Origin (403), mã phòng và phòng còn mở (404), rồi mới upgrade. Phòng đóng trong lúc đang upgrade thì kết nối bị đóng với 4004 sau `auth`.

**Trước `auth`:**

- Mọi lệnh khác `auth`, kể cả `ping`, đều nhận `error` mã `not_authenticated` và kết nối vẫn giữ tới hết 10 giây.
- Token sai hoặc của người đã bị kick/đã rời thì đóng 4001. `protocol_version` khác 1 thì đóng 4005.
- `auth` thành công: server gửi `welcome`, rồi `state` cho người này, đồng thời gửi `state` mới cho mọi người khác (trường `connected` đổi).
- Gửi `auth` lần nữa trên kết nối đã xác thực thì nhận `bad_message`.

**Thứ tự phản hồi.** Lệnh hợp lệ: `ack` trước, sau đó `state` mới cho mọi người đang kết nối. Riêng `chat` không kèm `state`: sau `ack` là message `chat` cho mọi người. Lệnh bị từ chối: chỉ người gửi nhận `error`, không ai nhận `state`. `ack` không có `req_id` khi client không gửi `req_id` (`{"type":"ack","data":{}}`). `pong` không kèm `req_id`.

**`state` ở lobby.** `phase.kind = "lobby"`; `night`, `step`, `deadline_at`, `votes`, `result` là `null`; `last_deaths`, `holy_water_deaths` và `suspects` là `[]`; `bear_growl` và `powers_lost` là `false`. `prompt`, `room.paused`, `you.role`, `you.lover_id`, `you.knowledge` và `players[].role` là `null`; `alive` luôn `true`. `players[].is_spectator` là `true` với chủ phòng khi `moderator_mode = host_spectates`. Mọi thay đổi (người vào phòng qua HTTP, kết nối, mất kết nối, lệnh lobby) đều tăng `version` một đơn vị cho cả phòng. Riêng `pick_role` cũng tăng `version` nhưng chỉ gửi `state` cho người gửi lệnh ([cheat-code.md](cheat-code.md)). Token không bao giờ xuất hiện trong `state`.

**Lệnh không tồn tại.** `type` không có trong giao thức trả `bad_message` "không hỗ trợ lệnh".

**Kick và rời phòng.**

- `kick`: chủ phòng nhận `ack`; người bị kick bị đóng 4002, token mất hiệu lực, có thể vào lại bằng `POST /rooms/{code}/players`. Kick chính mình hoặc người không có trong phòng trả `invalid_target`.
- `leave`: người rời nhận `ack` rồi bị đóng 4006. Chủ phòng rời thì người vào sớm nhất còn lại thành chủ phòng. Người cuối cùng rời thì phòng bị xóa ngay.

**Giới hạn (Claude chọn phần chi tiết):**

- Text frame tối đa 4 KiB. Lớn hơn thì trả `bad_message`, kết nối vẫn giữ. Frame vượt **64 KiB** thì thư viện ngắt kết nối luôn.
- Binary frame trả `bad_message`. Frame ping/pong cấp giao thức WebSocket được chấp nhận và tính là có hoạt động, nhưng không thay cho `ping` JSON của client.
- Giới hạn tần suất đếm theo cửa sổ cố định 1 giây, tính mọi text/binary frame (kể cả trước `auth` và `ping`). Message thứ 11 trở đi trong cửa sổ nhận `rate_limited`, kèm `req_id` nếu message parse được.
- 60 giây không nhận frame nào thì server đóng với mã **1000** `heartbeat_timeout`. Client nên kết nối lại như trường hợp mất mạng.
- Mỗi kết nối có hàng đợi gửi 64 message. Client nhận không kịp làm đầy hàng đợi thì bị đóng với mã **1013** `try_again_later` và được coi là mất kết nối.
- Server khởi động lại thì mọi phòng trong RAM mất; kết nối bị ngắt không có close frame và lần upgrade sau trả 404.

**Đồng hồ xóa phòng.** Chỉ chạy khi phòng không còn kết nối nào, tính lại từ đầu mỗi lần người cuối cùng ngắt. Phòng vừa tạo qua HTTP mà chưa ai kết nối cũng bị xóa sau 15 phút.

## Hành vi đã triển khai (M3.1)

Mã: [src/realtime/game.rs](../../src/realtime/game.rs) (đồng hồ ván, ánh xạ cutscene), [src/realtime/room.rs](../../src/realtime/room.rs) (xử lý lệnh), [src/realtime/view.rs](../../src/realtime/view.rs) (góc nhìn từng người). Luật nằm ở bộ máy luật M1 ([game-rules.md](../game-rules.md)). Chỗ ghi "Claude chọn" là chi tiết Claude tự quyết theo lời anh trai "em cứ tự làm theo cách em tự đề xuất" (2026-12-14); anh trai có thể đổi.

**Bắt đầu và kết thúc ván.**

- `start_game`: không phải chủ phòng trả `not_host`; không ở lobby trả `invalid_phase`; dưới 5 người chơi trả `not_enough_players`; bộ vai không hợp lệ trả `invalid_settings`. Người chơi là mọi thành viên trừ quản trò đứng ngoài, giữ thứ tự ghế. Thành công thì `room.status = in_game`, pha `role_reveal`, chưa có cutscene.
- Đang trong ván hoặc đã `game_over`: `update_settings`, `kick`, `leave` trả `invalid_phase`.
- Ván kết thúc thì `room.status = game_over`, `phase.result` có kết quả, `deadline_at = null` và mọi người thấy hết vai.
- `return_to_lobby`: chỉ chủ phòng (`not_host`), chỉ khi `game_over` (`invalid_phase`). Ván bị xóa, phòng về `lobby`, giữ nguyên thành viên và cài đặt.
- Lệnh trong ván gửi khi không có ván thì trả `invalid_phase`. Quản trò đứng ngoài gửi lệnh của người chơi thì bị bộ máy luật từ chối (ví dụ `ready` trả `not_your_turn`).

**Thứ tự message.**

- Lệnh hợp lệ: `ack` cho người gửi, rồi các `cutscene` (nếu lệnh làm chuyển pha), rồi `state` mới cho mọi người.
- Đồng hồ hết giờ: các `cutscene`, rồi `state`.
- Một lần chuyển pha có thể sinh nhiều cutscene, ví dụ `lynch` + `lover_died` + `win_village`. Server gửi liền nhau theo đúng thứ tự cần phát; FE tự xếp hàng phát lần lượt (Claude chọn).

**Đồng hồ và cutscene.**

- Thời lượng mỗi cutscene lấy từ `Cutscene::secs` (bảng dưới). Khi một lần chuyển pha sinh cutscene, server đặt `phase.cutscene_until` = lúc chuyển + tổng thời lượng các cutscene, và `deadline_at` = `cutscene_until` + thời lượng pha. Không có cutscene thì `cutscene_until = null` và đồng hồ chạy ngay.
- Lệnh gửi trong lúc chiếu vẫn được nhận. Nếu pha xong sớm (mọi người đã sẵn sàng, bước đêm đủ người gửi) trong lúc chiếu, server đợi `cutscene_until` qua rồi mới chuyển.
- Thời lượng pha: `role_reveal` 30 giây; mỗi bước đêm `night_step_secs`; `dawn` **5 giây sau video** (`DAWN_HOLD_SECS`, anh trai chốt); `discussion` `discussion_secs`; `vote` `vote_secs`.
- Chuyển giữa các bước trong cùng một đêm không có cutscene.

Thời lượng cutscene (`Cutscene::secs`), đo từ header MP4 của file anh trai giao ngày 2026-12-14 (nằm ở repo FE, `public/cutscenes/`; `dawn_no_death`, `lynch`, `night_falls`, `no_lynch`, `win_werewolves` được thay bản mới cùng ngày và đo lại; `win_fool` thêm và đo ngày 2026-12-15) rồi làm tròn lên theo giây để video chắc chắn chiếu xong trước khi đồng hồ pha chạy. Đổi video thì cập nhật bảng này và mã:

| `cutscene` | Video thật | Server chờ |
| --- | --- | --- |
| `night_falls` | 10,03 s | 11 s |
| `dawn_no_death` | 10,03 s | 11 s |
| `dawn_deaths` | 10,03 s | 11 s |
| `lynch` | 12,03 s | 13 s |
| `no_lynch` | 12,03 s | 13 s |
| `hunter_shot` | 12,03 s | 13 s |
| `cupid_pair` | 15,04 s | 16 s |
| `lover_died` | 8,04 s | 9 s |
| `holy_water` | 10,03 s | 11 s |
| `win_werewolves` | 10,03 s | 11 s |
| `win_village`, `win_lovers` | 8,04 s | 9 s |
| `win_fool` | 11,03 s | 12 s |
| `win_piper` | 10,03 s | 11 s |
| `win_headhunter` | 10,03 s | 11 s |
| `no_winner` | 6,04 s | 7 s |

| Khi | `cutscene` |
| --- | --- |
| Trời tối: sau `role_reveal`, sau khi bỏ phiếu xong | `night_falls` |
| Hết bước `cupid` và đã có cặp đôi | `cupid_pair` |
| Công bố buổi sáng | `dawn_deaths` hoặc `dawn_no_death` |
| Có người bị treo | `lynch`, rồi theo thứ tự chết: `lover_died` nếu có người yêu chết theo, `hunter_shot` nếu Thợ săn chết và kéo được người |
| Không ai bị treo | `no_lynch` |
| Mục Sư vẩy nước thánh giữa pha thảo luận | `holy_water`, rồi `lover_died`, `hunter_shot` theo thứ tự chết như lúc treo cổ, rồi cutscene thắng nếu ván kết thúc |
| Ván kết thúc | `win_village`, `win_werewolves`, `win_lovers`, `win_fool`, `win_piper`, `win_headhunter` hoặc `no_winner` |

`lover_died` chỉ phát ban ngày (anh trai chốt ngày 2026-12-14). Người yêu chết theo trong đêm đã nằm trong `dawn_deaths`, vì phát riêng sẽ làm lộ cặp đôi. `hunter_shot` cũng chỉ phát ban ngày; người bị Thợ săn kéo theo trong đêm nằm trong `dawn_deaths` (anh trai chốt ngày 2026-12-16).

**Nước thánh giữa pha thảo luận.** Lệnh `priest_splash` không chuyển pha. `deadline_at` được **cộng thêm** thời gian chiếu nên thảo luận chạy tiếp đúng phần còn lại; `cutscene_until` có giá trị trong lúc chiếu. Ván kết thúc thì vào `game_over` như thường.

**`state` trong ván.**

- `phase.night` và `phase.step` chỉ có giá trị khi `kind = night`. `phase.votes` chỉ có khi `kind = vote`. `phase.result` chỉ có khi `kind = game_over`.
- `phase.bear_growl`: mọi người thấy như nhau, `true` từ lúc trời sáng tới khi đêm sau bắt đầu nếu sáng đó gấu gầm. Không kèm tên ai. Gấu không gầm hoặc ván không có Người nuôi gấu thì luôn `false`, nên FE không báo gì.
- `phase.powers_lost`: mọi người thấy như nhau, `true` từ khi làng treo Già làng tới hết ván, kể cả khi phòng tắt lộ vai người chết. Khi đó Tiên tri, Bảo vệ, Phù thủy, Thợ săn, Thợ săn quái thú, Thám tử ở bước của mình nhận `"action": "decoy"` như người khác; `you.knowledge` giữ nguyên (Tiên tri vẫn xem lại `seer_results`, Thám tử vẫn xem lại `detective_results`). `hunter_target` và `trap_target` về `null`; Thợ săn chết thì không kéo ai. Không có cutscene riêng.
- `you.knowledge` là object với mọi người chơi, `null` với quản trò đứng ngoài và ở lobby:
  - `seer_results`: chỉ Tiên tri thấy; người khác nhận `[]`.
  - `detective_results`: chỉ Thám tử thấy, kể cả khi đã chết; người khác nhận `[]`. Mỗi mục là `{"targets": [a, b], "same_side": bool}` theo thứ tự điều tra; `targets` giữ đúng thứ tự Thám tử gửi. Cách tính phe: [game-rules.md](../game-rules.md#cùng-phe-với-thám-tử).
  - `wolf_team`: các Sói **khác**, không gồm chính mình (Claude chọn); người không phải Sói nhận `[]`. Bán sói đã hóa Sói được tính là Sói: từ sáng sau đêm hóa, họ thấy cả bầy và bầy thấy họ. Bán sói chưa hóa nhận `[]`. Kẻ phản bội nhận toàn bộ Sói (kể cả Bán sói đã hóa); danh sách của Sói **không** có Kẻ phản bội.
  - `wolf_roles`: chỉ Sói (kể cả Bán sói đã hóa) nhận, từ `role_reveal`. Ghi Sói Pháp Sư và Sói Đầu Đàn của ván, gồm cả chính mình và người đã chết; Sói thường và Bán sói đã hóa không có trong này. Người khác, gồm cả Kẻ phản bội, nhận `{}`. FE dùng để ghi x2 cạnh Sói Đầu Đàn. `players[].role` của đồng đội vẫn là `null`.
  - `holy_water_target`: chỉ Mục Sư nhận, giữ tới hết ván. Cả phòng chỉ thấy `phase.holy_water_deaths`: xếp theo thứ tự chết, có từ lúc vẩy tới khi đêm xuống, không kèm ai vẩy hay vẩy trúng ai.
  - `hexed`: chỉ Sói (kể cả Bán sói đã hóa) nhận, từ lúc Sói Pháp Sư gửi `shaman_hex` tới khi trời sáng, kể cả khi người yểm hoặc người bị yểm đã chết. Người khác luôn nhận `null`, nên FE không được hiện dấu hiệu nào cho người bị yểm hay Tiên tri.
  - `elder_bitten`: chỉ Già làng nhận bool, `true` từ sáng sau lần bị Sói cắn trúng đầu tiên (được Bảo vệ đỡ hay Phù thủy cứu thì không tính); người khác nhận `null`. Đêm Già làng sống sót không có người chết nên phát `dawn_no_death` như thường.
  - `charmed`: Kẻ thổi sáo và người đã bị mê hoặc (còn sống hay đã chết) nhận danh sách **mọi** người đã bị mê hoặc theo ghế, gồm cả chính mình; người khác nhận `[]`. Chỉ đổi lúc trời sáng. FE biết mình bị mê hoặc khi danh sách có `you.player_id`. Danh sách không cho biết ai là Kẻ thổi sáo.
  - `hunter_target`: chỉ Thợ săn; người khác nhận `null`. Đổi ngay khi gửi `hunter_aim` hoặc khi máy chọn thay. `null` khi chưa chọn hoặc người được chọn đã chết.
  - `trap_target`: chỉ Thợ săn quái thú; người khác nhận `null`. Là bẫy đặt **đêm trước**, đổi lúc trời sáng (gồm cả khi máy đặt thay), và là người không được chọn ở đêm tới. Bẫy vừa đặt trong đêm chưa hiện ở đây.
  - `trap_outcome`: chỉ Thợ săn quái thú, kể cả khi đã chết; người khác luôn nhận `null`. Từ lúc trời sáng tới khi đêm sau bắt đầu: `killed_wolf` (bẫy nổ trúng Sói) hoặc `blocked_kill` (bẫy chặn một đòn không phải của Sói), `null` khi bẫy không bị chạm tới.
  - `headhunter`: chỉ Thợ săn người, từ `role_reveal` tới hết ván, kể cả khi đã chết; người khác, gồm cả mục tiêu, luôn nhận `null`. `target` không đổi. `joined_village` thành `true` khi mục tiêu chết mà không phải do bị treo: từ lúc trời sáng nếu chết ban đêm, hoặc ngay sau bỏ phiếu nếu chết theo người bị treo. FE dùng để báo riêng đã về phe Dân.
  - `you.turned`: `true` từ sáng sau đêm Bán sói bị cắn và hóa Sói; FE dùng để báo cho người chơi. Đêm hóa Sói không có người chết nên phát `dawn_no_death` như thường.
  - `witch`: chỉ Phù thủy; người khác nhận `null`.
  - `guard_last_target`: chỉ Bảo vệ; người khác nhận `null`.
  - `cupid_pair`: chỉ Cupid, từ khi bước Cupid kết thúc (kể cả khi máy ghép ngẫu nhiên) tới hết ván; người khác nhận `null` (anh trai yêu cầu ngày 2026-12-15 để FE tô hồng tên cặp đôi). Hai người yêu vẫn chỉ thấy nhau qua `lover_id`.
- `prompt` theo pha:
  - `role_reveal`: mọi người chơi nhận `{"action":"ready","targets":[],"submitted":…}` (Claude chọn đưa `ready` vào `prompt`).
  - `night`: theo [Thao tác giả](#cấu-trúc-statedata). `bitten_id` chỉ xuất hiện ở `witch_act` (có thể `null`), `wolf_choices` chỉ xuất hiện ở `wolf_choose`, `charm_count` (số người phải chọn, 2 hoặc 1) chỉ xuất hiện ở `piper_charm`; `bite_count` (số người Sói phải cắn, hiện chỉ là 2) và `wolf_second_choices` chỉ xuất hiện ở `wolf_choose` khi Sói cắn 2 người ([Sói Đầu Đàn đơn độc](lone-alpha-mode.md)); ở prompt khác các trường này bị bỏ hẳn khỏi JSON. `spin_result` luôn có mặt trong mọi prompt: là mảng id khi đã quay ở bước hiện tại trong mode [vòng quay](spin-mode.md), còn lại `null`. Ở mode vòng quay, `targets` là các ô trên vòng quay chứ không phải mọi người còn sống. `spin_mode` luôn có mặt: `true` ở mọi prompt đêm khi ván đang ở mode vòng quay, để FE hiện nút quay thay cho chọn tay; còn lại `false`. Người chết không có prompt.
  - `vote`: người còn sống nhận `{"action":"vote","targets":[…],"submitted":…}`. `targets` là người còn sống **trừ chính mình**, vì luật cấm tự vote (Claude chọn).
  - `discussion`, Mục Sư: còn sống, còn năng lực và chưa dùng thì nhận `{"action":"priest_splash","targets":[…],"submitted":false}`; dùng rồi thì `null`. `targets` là mọi người còn sống trừ mình. FE cũng **không** được hiện nhãn "cần thao tác".
  - `discussion`, vai khác: chỉ Sói Pháp Sư còn sống nhận `{"action":"shaman_hex","targets":[…],"submitted":…}`, `targets` chỉ gồm người yểm được. Người khác nhận `null`. Vì ban ngày chỉ Sói Pháp Sư và Mục Sư có prompt, FE **không** được hiện nhãn "cần thao tác" cho prompt này, để người ngồi cạnh không đoán ra vai.
  - `dawn`, `game_over`: `null`.
- `moderator`: chỉ có giá trị khi đang có ván và người xem là chủ phòng ở chế độ `host_spectates` (anh trai chốt nội dung, Claude chọn hình dạng), hoặc người cheat `j97` ([cheat-code.md](cheat-code.md)). Các trường hợp khác luôn `null`.

```jsonc
"moderator": {
  "secret_mode": null,                // mode túi mù đã bốc: "shuffle_names" | "fake_names" | "spin" | "lone_alpha" | null
  "lovers": ["…", "…"],              // null nếu chưa ghép
  "witch": { "save_used": false, "poison_used": false },
  "guard_last_target": null,
  "seer_results": [ { "target": "…", "alignment": "good" } ],
  "detective_results": [ { "targets": ["…", "…"], "same_side": true } ],
  "charmed": [],                      // mọi người đã bị mê hoặc
  "hunter_target": null,              // người sẽ chết theo Thợ săn
  "trap_target": null,                // bẫy đang canh, đặt đêm trước
  "headhunter": null,                 // {"target", "joined_village"}, null nếu ván không có Thợ săn người
  "hexed": null,                      // người đang bị Sói Pháp Sư yểm
  "holy_water_target": null,          // người đã bị Mục Sư vẩy, null là chưa dùng
  "night": {                          // null khi không phải ban đêm
    "submitted": ["…"],               // ai đã gửi ở bước hiện tại
    "wolf_choices": { "wolf_id": "target_id" },
    "wolf_second_choices": {},        // mục tiêu thứ hai khi Sói cắn 2 người; ván thường luôn rỗng
    "cupid_pair": null,
    "guard_target": null,
    "trap_target": null,              // bẫy vừa đặt, canh từ đêm sau
    "bitten": null,                   // mục tiêu của bầy Sói, có khi bước Sói kết thúc
    "second_bitten": null,            // người bị cắn thứ hai khi Sói cắn 2 người; ván thường luôn null
    "witch_save": false,
    "witch_poison": null,
    "piper_targets": []               // Kẻ thổi sáo vừa chọn, có hiệu lực lúc trời sáng
  }
}
```

Quản trò đứng ngoài thấy `players[].role` của mọi người; `you.role`, `you.knowledge` và `prompt` của họ là `null`.

Người vào lại giữa ván nhận `welcome` + `state` đầy đủ nhưng không nhận lại cutscene đã phát.

## Hành vi đã triển khai (M3.2)

Mã: [src/realtime/game.rs](../../src/realtime/game.rs) (đồng hồ tạm dừng, quy tắc tạm dừng và chơi tiếp), [src/realtime/room.rs](../../src/realtime/room.rs) (quyền quản trò, đồng bộ kết nối), [src/realtime/view.rs](../../src/realtime/view.rs) (`room.paused`).

**Khi nào ván tạm dừng.**

- Server xét lại mỗi lần trạng thái phòng thay đổi: có người kết nối, mất kết nối, chuyển pha, hoặc có lệnh.
- Ván tạm dừng khi có người **phải giữ kết nối** đang rớt mạng. Người phải giữ kết nối là người chơi còn sống. Người chết và quản trò đứng ngoài rớt mạng thì không làm ván tạm dừng.
- Lúc `start_game` mà có người chơi chưa kết nối thì ván tạm dừng ngay ở `role_reveal`.
- Ván đã `game_over` thì không bao giờ tạm dừng.

**Hết tạm dừng.**

- Tạm dừng do rớt mạng: tự chạy tiếp khi mọi người phải giữ kết nối đã vào lại.
- `mod_resume` (chủ phòng, mọi chế độ) và `vote_resume` thành công đều cho ván chạy tiếp ngay. Người đang rớt mạng lúc đó được **bỏ qua**: họ không làm ván tạm dừng lại nữa. Khi họ vào lại thì hết được bỏ qua; nếu rớt mạng lần nữa thì tính là rớt mạng mới và ván lại tạm dừng (anh trai chốt ngày 2026-12-14).
- `vote_resume`: chỉ dùng được khi ván đang tạm dừng **và** chủ phòng đang rớt mạng; trường hợp khác trả `invalid_phase`. Ai đang kết nối cũng gửi được, kể cả người đã chết. Gửi lại nhiều lần vẫn chỉ tính một phiếu, và server vẫn trả `ack` (Claude chọn). Ván chạy tiếp khi số phiếu × 2 > số người đang kết nối. Người bỏ phiếu mà rớt mạng thì mất phiếu. Phiếu được xóa mỗi khi ván chạy tiếp.

**Đồng hồ khi tạm dừng.**

- Đồng hồ đứng yên, kể cả thời gian còn lại của cutscene. Khi chạy tiếp, `cutscene_until` và `deadline_at` được lùi đúng bằng thời gian đã dừng.
- Trong `state` lúc tạm dừng, `deadline_at` và `cutscene_until` được tính lại bằng `server_time` + thời gian còn lại. FE lấy `deadline_at - server_time` để hiện số giây còn lại đứng yên, không đếm ngược khi `room.paused` khác `null` (Claude chọn).
- Video đang phát trên máy client không bị dừng. Server vẫn chờ đủ phần thời lượng cutscene còn lại sau khi chạy tiếp.

**`room.paused`.**

```json
{ "disconnected": ["…"], "resume_votes": ["…"], "by_moderator": false }
```

- `disconnected`: **mọi** thành viên đang mất kết nối, theo thứ tự ghế, kể cả người chết và người đang được bỏ qua (anh trai chốt ngày 2026-12-14).
- `resume_votes`: những người đang kết nối đã gửi `vote_resume`.
- `by_moderator` (Claude chọn thêm trường này): `true` khi quản trò bấm `mod_pause`. Tạm dừng loại này **không** tự chạy tiếp khi mọi người vào lại; phải có `mod_resume` hoặc `vote_resume`. `mod_pause` khi ván đang tạm dừng do rớt mạng sẽ chuyển sang loại này.

**Lệnh khi đang tạm dừng.**

- `ready`, lệnh đêm, `vote` và `mod_skip` trả `game_paused`.
- `mod_extend`, `mod_resume`, `vote_resume`, `end_game`, `transfer_host` và `chat` vẫn dùng được.

**Quyền quản trò.** Chỉ chủ phòng dùng được (`not_host`). Không có ván hoặc ván đã kết thúc thì trả `invalid_phase`.

| Lệnh | `host_plays`, `host_spectates` | `auto` |
| --- | --- | --- |
| `mod_skip` | Mọi pha. Bỏ luôn phần cutscene còn lại, kết thúc bước/pha như khi hết giờ: bước đêm chưa gửi thì máy chọn thay cho Cupid, Bảo vệ, Thợ săn quái thú, Tiên tri, Thám tử, Kẻ thổi sáo; Thợ săn giữ mục tiêu cũ hoặc máy chọn; còn lại coi như bỏ qua. Cutscene của pha mới gửi như bình thường | Chỉ `discussion`, `vote`; pha khác trả `invalid_phase` |
| `mod_extend {seconds}` | Cộng vào `deadline_at` của pha hiện tại. `seconds` ngoài 1..=300 hoặc sai kiểu trả `bad_message` (Claude chọn) | Như cột bên, chỉ trong `discussion`, `vote` |
| `mod_pause` | Đang tạm dừng bởi quản trò thì trả `invalid_phase` | `not_host` |
| `mod_resume` | Không tạm dừng thì trả `invalid_phase` | Như cột bên |
| `end_game` | Kết thúc ngay, không ai thắng: phát `no_winner`, `room.status = game_over`, `phase.result = {"winner":null,"winners":[]}`, hết tạm dừng | Như cột bên |

`mod_skip` và `mod_extend` cũng tính theo `game_second` như các mốc giờ khác.

## Bảo mật và giới hạn

- Token là bí mật. Không ghi token vào log, không đưa lên URL.
- Kiểm tra `Origin` khi upgrade. Giới hạn kích thước frame và tần suất gửi.
- Mọi hành động đều được kiểm tra ở server: đúng pha, đúng vai, mục tiêu hợp lệ. Client có sửa JS cũng không gian lận được.
- Kết quả của thao tác giả không ảnh hưởng tới kết quả đêm hay phiếu treo cổ; chỉ tên người bị nghi nhất được công bố, ai nghi ai chỉ lộ khi hết ván.

## Kiểm thử

Đã có:

- Unit test bộ máy luật (M1), thao tác lobby ([src/domain/lobby.rs](../../src/domain/lobby.rs)), parse lệnh và mã đóng ([src/realtime/protocol.rs](../../src/realtime/protocol.rs)), hình dạng `state` ở lobby ([src/realtime/view.rs](../../src/realtime/view.rs)) và bộ giới hạn tần suất.
- Integration test [tests/ws.rs](../../tests/ws.rs) chạy server thật trên cổng ngẫu nhiên, client là `tokio-tungstenite`. Các ca: Origin thiếu/sai, phòng không tồn tại, `welcome` + `state`, token hoặc phiên bản sai, quá hạn `auth`, lệnh trước `auth`, `session_replaced`, message hỏng/quá lớn/binary, `rate_limited`, `update_settings`, `kick`, `transfer_host`, `leave`, heartbeat và đồng hồ xóa phòng. Chạy bằng `cargo test --test ws`, không cần DB.
- Unit test M3.1: thao tác `start_game`/`return_to_lobby`/chặn `transfer_host` ([src/domain/lobby.rs](../../src/domain/lobby.rs)), parse lệnh trong ván, ánh xạ cutscene ([src/realtime/game.rs](../../src/realtime/game.rs)), ẩn vai và bảng quản trò ([src/realtime/view.rs](../../src/realtime/view.rs)).
- Integration test [tests/game.rs](../../tests/game.rs): 5 client giả chơi trọn một ván tới `win_village` (mỗi người chỉ thấy vai mình, Tiên tri thấy kết quả soi, vào lại giữa ván, hết ván lộ mọi vai, `return_to_lobby`), thiếu người khi `start_game`, các bước không ai trả lời tự chuyển khi hết giờ, Kẻ thổi sáo mê hoặc hết làng rồi thắng một mình, bẫy đặt đêm trước giết Sói và chỉ người đặt được báo, Thợ săn bị cắn kéo Sói theo ngay trong đêm, làng treo mục tiêu thì Thợ săn người thắng một mình, Thám tử gửi sai bị từ chối, gửi đúng thì chỉ mình thấy kết quả, Sói Pháp Sư yểm thì đêm sau Tiên tri soi ra `evil`, Mục Sư vẩy trượt thì chết mà không lộ vai và thảo luận chạy tiếp, vẩy trúng Sói cuối thì Dân thắng ngay, bật nhiều vai Sói hơn số Sói thì không bắt đầu được. Đồng hồ chạy nhanh qua `RealtimeTimeouts::game_second` (30 ms cho mỗi giây). Chạy bằng `cargo test --test game`, không cần DB.

- M3.2: unit test quy tắc tạm dừng, bỏ qua người rớt mạng, `vote_resume`, `mod_extend`/`mod_skip`/`end_game` ([src/realtime/game.rs](../../src/realtime/game.rs)) và parse lệnh quản trò. Integration test trong [tests/game.rs](../../tests/game.rs): rớt mạng làm tạm dừng và vào lại thì chạy tiếp; `mod_resume` rồi `vote_resume` khi chủ phòng rớt mạng; giới hạn quyền ở `auto` và `end_game` ra `no_winner`; `host_plays` tạm dừng, gia hạn (thời gian còn lại tăng đúng 60 giây × `game_second`), chạy tiếp và bỏ qua pha.

## Còn chờ quyết định

- Một số video thật lệch quy cách trong [cutscene-prompt.md](../cutscene-prompt.md): `cupid_pair`, `lynch`, `no_lynch`, `hunter_shot` dài hơn 10 giây, và 10/12 file vượt 4 MB (lớn nhất `dawn_no_death` 7,9 MB, tổng khoảng 69 MB). Server vẫn chờ đúng thời lượng thật ở bảng M3.1.
