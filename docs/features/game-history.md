# Lịch sử ván (M4)

## Mục đích và phạm vi

Mỗi ván kết thúc được lưu một lần vào PostgreSQL: tóm tắt ván, người chơi và nhật ký diễn biến. Ván đang chơi vẫn chỉ nằm trong RAM ([realtime-protocol.md](realtime-protocol.md)).

Anh trai chốt ngày 2026-12-14:

- Lưu **tóm tắt + nhật ký** (ai chết đêm nào và vì sao, phiếu từng vòng, hành động đêm).
- Ván chủ phòng kết thúc bằng `end_game` cũng được lưu, đánh dấu `ended_by = 'moderator'`.
- **Chưa có API đọc.** M4 chỉ ghi. Màn hình lịch sử hoặc bảng xếp hạng làm ở mốc sau.

Chỗ ghi "Claude chọn" là chi tiết Claude tự quyết.

Mã nguồn:

- Nhật ký trong bộ máy luật: [domain/game/log.rs](../../src/domain/game/log.rs) (`LogEntry`), được ghi trong [flow.rs](../../src/domain/game/flow.rs) và [night.rs](../../src/domain/game/night.rs).
- Bản ghi ván: [domain/history.rs](../../src/domain/history.rs) (`GameRecord`, `GameId`, `EndReason`).
- Gom nhật ký và dựng bản ghi: [realtime/game.rs](../../src/realtime/game.rs) (`GameSession::record`), [realtime/room.rs](../../src/realtime/room.rs) (`archive_game`), [realtime/mod.rs](../../src/realtime/mod.rs) (`GameArchive`).
- Ghi DB: [service/history.rs](../../src/service/history.rs) (task nền, transaction, thử lại), [repository/games.rs](../../src/repository/games.rs) (SQL).
- Schema: [migrations/20261214200000_create_game_history.sql](../../migrations/20261214200000_create_game_history.sql), thêm vai Bán sói ở [migrations/20261214230000_add_half_wolf.sql](../../migrations/20261214230000_add_half_wolf.sql), thêm vai và phe thắng Gã hề ở [migrations/20261215100000_add_jester.sql](../../migrations/20261215100000_add_jester.sql), thêm vai Kẻ phản bội, Người nuôi gấu, Già làng ở [migrations/20261215200000_add_traitor_bear_tamer_elder.sql](../../migrations/20261215200000_add_traitor_bear_tamer_elder.sql), thêm vai Thợ săn quái thú ở [migrations/20261216150000_add_beast_hunter.sql](../../migrations/20261216150000_add_beast_hunter.sql), thêm vai, phe thắng và loại nhật ký của Thợ săn người ở [migrations/20261216190000_add_headhunter.sql](../../migrations/20261216190000_add_headhunter.sql).

## Luồng xử lý

```mermaid
sequenceDiagram
    participant G as Game (domain)
    participant S as GameSession (task phòng)
    participant A as GameArchive (kênh 64 chỗ)
    participant W as service::history (task nền)
    participant DB as PostgreSQL
    G->>G: luật xử lý xong đêm/phiếu/phát bắn → LogEntry
    S->>G: take_log() sau mỗi lần chuyển pha, gắn thời gian
    Note over S: Ván vào game_over
    S->>A: GameRecord (try_send, không chờ DB)
    A->>W: nhận lần lượt
    W->>DB: BEGIN; games; game_players; game_events; COMMIT
```

- Task phòng không bao giờ chờ DB. Kênh đầy (64 bản ghi chưa ghi) hoặc bộ ghi đã dừng thì bản ghi bị bỏ và có log ERROR (Claude chọn).
- Ghi trong một transaction. Lỗi thì thử lại tối đa 3 lần, chờ 1 giây rồi 2 giây; hết lượt thì log ERROR và bỏ bản ghi.
- Thử lại an toàn: `games.id` là UUID v7 sinh lúc `start_game`, và `INSERT … ON CONFLICT (id) DO NOTHING`. Nếu ván đã có, transaction bị rollback và coi như đã lưu.
- Thời điểm của mỗi mục nhật ký là lúc task phòng gom nhật ký sau khi chuyển pha, nên các mục sinh ra cùng một lần chuyển pha có chung `at`.
- Khi server tắt, task ghi bị dừng. Bản ghi còn trong kênh hoặc đang ghi dở sẽ mất, giống như ván đang chơi trong RAM.
- App không có DB (test không cần DB dùng `RoomRegistry::new`) thì không ghi gì.

## Dữ liệu

### `games`

| Cột | Ý nghĩa |
| --- | --- |
| `id` | UUID v7 của ván |
| `room_code` | Mã phòng 6 chữ số |
| `started_at`, `ended_at` | Lúc `start_game` và lúc vào `game_over` (UTC) |
| `moderator_mode` | `host_plays` \| `host_spectates` \| `auto` |
| `settings` | JSONB cài đặt lúc chơi: các trường như `room.settings` của giao thức, `roles` là bộ vai và `wolves` là số Sói đã áp dụng cho số người chơi thật (`wolves`, `wolves_customized` có từ 2026-12-15, ván cũ không có; `secret_mode`, `secret_pool` và `secret_mode_drawn` có từ 2026-12-18, `secret_pool.lone_alpha` có từ chiều cùng ngày, xem [secret-mode.md](secret-mode.md#dữ-liệu); một số ván cùng ngày có trường `shuffle_names` cũ) |
| `winner` | `village` \| `werewolves` \| `lovers` \| `fool` \| `piper` \| `headhunter` \| `NULL` (không ai thắng). Kẻ phản bội thắng cùng `werewolves`, không có giá trị riêng |
| `ended_by` | `rules` (luật kết thúc ván) \| `moderator` (`end_game`). `moderator` thì `winner` luôn `NULL` |
| `nights` | Số đêm đã bắt đầu |
| `player_count` | Số người chơi, không tính quản trò đứng ngoài |

### `game_players`

Khóa `(game_id, seat)`. `seat` là thứ tự trong ván, bắt đầu từ 0, **không tính quản trò đứng ngoài**, nên có thể khác `players[].seat` của giao thức (Claude chọn).

| Cột | Ý nghĩa |
| --- | --- |
| `player_id` | Id phiên trong phòng. Không phải tài khoản: cùng một người ở hai phòng có hai id khác nhau |
| `nickname` | Nickname lúc chơi |
| `role` | `werewolf`, `villager`, `seer`, `guard`, `witch`, `hunter`, `cupid`, `half_wolf`, `fool`, `traitor`, `bear_tamer`, `elder`, `piper`, `beast_hunter`, `headhunter`, `detective`, `wolf_shaman`, `alpha_wolf`, `priest` |
| `turned` | Bán sói đã hóa Sói lúc hết ván. Chỉ có thể `true` khi `role = half_wolf` |
| `alive_at_end`, `is_lover`, `won` | Còn sống lúc hết ván, là người yêu, nằm trong danh sách thắng |

### `game_events`

Khóa `(game_id, seq)`, `seq` tăng dần từ 0 theo thứ tự xảy ra. Mọi id trong `data` là `player_id`. `deaths` là `[{"player": id, "cause": …}]`, với `cause` là `bitten` | `poisoned` | `heartbreak` (chết theo người yêu) | `shot` (bị Thợ săn kéo theo) | `lynched` | `trapped` (Sói dính bẫy của Thợ săn quái thú) | `holy_water` (nước thánh của Mục Sư).

| `kind` | Khi nào | `data` |
| --- | --- | --- |
| `headhunter_target` | Lúc ván bắt đầu, chỉ khi có Thợ săn người | `{"target": player}`. Mục tiêu máy chọn lúc chia vai. Việc về phe Dân không ghi riêng, suy ra từ `deaths`: mục tiêu chết với `cause` khác `lynched` (từ 2026-12-16) |
| `lovers_paired` | Hết bước Cupid, đã có cặp đôi | `{"lovers": [a, b], "random": bool}`. `random` là máy ghép do Cupid không chọn |
| `night_resolved` | Trời sáng | `{"night", "guard_target", "trap_target", "hunter_target", "wolf_choices": {wolf: target}, "bitten", "second_bitten", "witch_saved", "witch_poison", "hexed", "seer_check": {"target", "alignment"} \| null, "detective_check": {"targets": [a, b], "same_side"} \| null, "turned", "elder_survived", "bear_growl", "charmed": [player], "trapped_wolf", "trap_saved", "deaths"}`. `hexed` là người bị Sói Pháp Sư yểm ban ngày trước đó, `null` nếu không có (từ 2026-12-17, ván cũ không có trường này); `seer_check` ghi kết quả Tiên tri **thấy**, nên soi trúng người này là `evil`. Yểm xong mà ván kết thúc ngay ban ngày thì không được ghi. `detective_check` là lượt điều tra của Thám tử đêm đó, gồm cả lựa chọn do máy chọn thay khi hết giờ, `null` nếu không có (từ 2026-12-16, ván cũ không có trường này). `trap_target` là bẫy đặt đêm đó, canh từ đêm sau; `hunter_target` là mục tiêu của Thợ săn lúc tổng kết đêm, `null` khi Thợ săn đã chết từ trước hoặc mất năng lực; `trapped_wolf` là Sói chết vì bẫy; `trap_saved` là người được bẫy cứu khỏi đòn không phải của Sói (bốn trường này có từ 2026-12-16, ván cũ không có). `charmed` là những người bị mê hoặc đêm đó, rỗng nếu không có (từ 2026-12-16, ván cũ không có trường này); `guard_target` và `seer_check` gồm cả lựa chọn do máy chọn thay khi hết giờ (từ 2026-12-16), không có cờ phân biệt; `seer_check.alignment` là `good`, `evil` hoặc `unknown` (`unknown` có từ 2026-12-16, ván cũ ghi các vai nay ra Không rõ là `good`); `wolf_choices` là lựa chọn cuối của từng Sói, gồm cả Bán sói đã hóa; `bitten` là người bị cắn sau khi đếm phiếu, `null` khi không Sói nào chọn (trước 2026-12-17: chỉ có khi Sói thống nhất), hòa phiếu thì không có cờ báo máy chọn; `second_bitten` là người bị cắn thứ hai khi Sói cắn 2 người ([Sói Đầu Đàn đơn độc](lone-alpha-mode.md)), ván thường luôn `null` (từ 2026-12-18, ván cũ không có trường này), và khi đó `wolf_choices` chỉ ghi mục tiêu thứ nhất; `turned` là Bán sói vừa hóa Sói đêm đó, `null` nếu không có; `elder_survived` là Già làng vừa sống sót qua lần bị cắn trúng đầu tiên, `null` nếu không có; `bear_growl` là sáng đó gấu có gầm không (từ 2026-12-15, ván cũ không có hai trường này) |
| `holy_water` | Mục Sư vẩy nước thánh, tối đa một mục mỗi ván | `{"day", "priest", "target", "deaths"}`. `day` bằng số đêm đã qua. Phần tử đầu của `deaths` là `target` nếu vẩy trúng Sói, là `priest` nếu trượt (từ 2026-12-17) |
| `vote_resolved` | Hết pha bỏ phiếu | `{"day", "votes": {voter: target \| null}, "lynched", "powers_lost", "deaths"}`. `day` bằng số đêm đã qua; người không bỏ phiếu không có trong `votes`; `powers_lost` là `true` khi người bị treo là Già làng, phe Dân mất năng lực từ lúc này (từ 2026-12-15, ván cũ không có) |
| `hunter_shot` | **Chỉ có ở ván cũ.** Thợ săn bắn sau khi chết. Từ 2026-12-16 không còn ghi: người bị kéo theo nằm trong `deaths` của `night_resolved` hoặc `vote_resolved` với `cause = "shot"` | `{"hunter", "target", "random", "deaths"}`. `random` là máy bắn thay khi hết giờ hoặc khi quản trò `mod_skip` |

Không ghi (Claude chọn): thao tác giả (ai nghi ai), câu chat, ai sẵn sàng, tạm dừng và lệnh quản trò (`mod_*`). Ván kết thúc bằng `end_game` chỉ có các mục nhật ký đã xảy ra trước đó.

## Cấu hình và triển khai

- Không có biến môi trường mới. Bộ ghi dùng chung pool với app.
- Migration chạy khi `DATABASE_RUN_MIGRATIONS=true`. Với Neon, chạy migration qua host **không** có `-pooler` (xem AGENTS.md).
- Migration `20261215100000_add_jester.sql` (Gã hề) phải chạy **trước khi** có phòng bật vai này. Thiếu migration thì `CHECK` của `role` từ chối và ván đó không được lưu.
- Tương tự, migration `20261215200000_add_traitor_bear_tamer_elder.sql` phải có trên DB **trước khi** BE mới ghi ván có Kẻ phản bội, Người nuôi gấu hoặc Già làng.
- Migration [`20261216100000_add_piper.sql`](../../migrations/20261216100000_add_piper.sql) thêm vai và phe thắng `piper`, cũng phải có trên DB **trước khi** BE mới ghi ván có Kẻ thổi sáo. Đã chạy trên DB Neon ngày 2026-12-16 (qua `cargo test -- --ignored`, anh trai cho phép).
- Migration [`20261216110000_rename_jester_to_fool.sql`](../../migrations/20261216110000_rename_jester_to_fool.sql) đổi tên mã của Gã hề từ `jester` sang `fool` (anh trai chốt ngày 2026-12-16), kể cả ván đã lưu: cột `role`, cột `winner` và khóa `roles.jester` trong `games.settings`. Phải chạy cùng lúc với việc đổi sang BE mới: BE cũ ghi `jester` và BE mới ghi `fool`, bản không khớp với DB sẽ không lưu được ván có Gã hề. Đã chạy trên DB Neon ngày 2026-12-16 (qua `cargo test -- --ignored`, anh trai cho phép).
- Migration [`20261216150000_add_beast_hunter.sql`](../../migrations/20261216150000_add_beast_hunter.sql) thêm vai `beast_hunter`, phải có trên DB **trước khi** BE mới ghi ván có vai này. Đã chạy trên DB Neon ngày 2026-12-16 (qua `cargo test -- --ignored`, anh trai cho phép).
- Migration [`20261216190000_add_headhunter.sql`](../../migrations/20261216190000_add_headhunter.sql) thêm vai và phe thắng `headhunter`, cùng `kind = 'headhunter_target'` của `game_events`. Phải có trên DB **trước khi** BE mới ghi ván có Thợ săn người. Đã chạy trên DB Neon ngày 2026-12-16 (qua `cargo test -- --ignored`, anh trai cho phép).
- Migration [`20261216220000_add_detective.sql`](../../migrations/20261216220000_add_detective.sql) thêm vai `detective`, chạy sau `20261216190000_add_headhunter.sql`. Phải có trên DB **trước khi** BE mới ghi ván có Thám tử. Đã chạy trên DB Neon ngày 2026-12-16 (qua `cargo test -- --ignored`, anh trai cho phép).
- Migration [`20261217100000_add_wolf_shaman_alpha_wolf.sql`](../../migrations/20261217100000_add_wolf_shaman_alpha_wolf.sql) thêm vai `wolf_shaman` và `alpha_wolf`, chạy sau `20261216220000_add_detective.sql`. Phải có trên DB **trước khi** BE mới ghi ván có hai vai này. **Chưa chạy** trên DB Neon.
- Migration [`20261217150000_add_priest.sql`](../../migrations/20261217150000_add_priest.sql) thêm vai `priest` và `kind = 'holy_water'`, chạy sau `20261217100000_add_wolf_shaman_alpha_wolf.sql`. Phải có trên DB **trước khi** BE mới ghi ván có Mục Sư. **Chưa chạy** trên DB Neon.
- **Lệch với production (2026-12-16):** DB Neon ở trên đang có 11 migration, còn nhánh `main` mà Render đang chạy chỉ biết 6 migration đầu. Cho tới khi BE mới lên `main`, BE production vẫn ghi `jester` nên không lưu được ván có Gã hề. Khi khởi động lại, BE đó có thể dừng ở bước chạy migration, vì DB có migration mà mã của nó không có. Anh trai chọn chạy và sẽ đưa nhánh `dev` lên `main` ngay sau.

## Kiểm thử

- Unit test (không cần DB):
  - nhật ký ghi đúng cặp đôi, hành động đêm và nguyên nhân chết; phiếu và người bị Thợ săn kéo theo ([flow.rs](../../src/domain/game/flow.rs));
  - dựng `GameRecord` chỉ khi ván đã kết thúc, đủ ghế theo thứ tự ([history.rs](../../src/domain/history.rs), [realtime/game.rs](../../src/realtime/game.rs));
  - JSON của nhật ký ([repository/games.rs](../../src/repository/games.rs)).
- Test cần DB, [tests/history_db.rs](../../tests/history_db.rs), chạy bằng `cargo test -- --ignored` (lần gần nhất: 2026-12-18, 9/9 qua, anh trai cho phép):
  - `save_game` ghi đủ 3 bảng; ghi lại cùng ván trả `false` và không lỗi; `settings` có `secret_pool.lone_alpha` và `night_resolved` có `second_bitten` (từ 2026-12-18);
  - ván kết thúc bằng `end_game` qua WebSocket được task nền lưu với `ended_by = 'moderator'` và đúng nickname theo ghế.
  - ván Gã hề thắng lưu đúng `winner = 'fool'` và vai `fool`.
  - vai `traitor`, `bear_tamer`, `elder`, `beast_hunter` được `CHECK` của `role` chấp nhận (`beast_hunter` thêm ngày 2026-12-16).
  - ván Kẻ thổi sáo thắng lưu đúng `winner = 'piper'` và vai `piper` (viết ngày 2026-12-16).
  - ván Thợ săn người thắng lưu đúng `winner = 'headhunter'`, vai `headhunter` và mục nhật ký `headhunter_target` (viết ngày 2026-12-16).
  - vai `detective` và `detective_check` trong `night_resolved` được lưu đúng (viết ngày 2026-12-16).
  - vai `wolf_shaman`, `alpha_wolf` và `hexed` trong `night_resolved` được lưu đúng (viết ngày 2026-12-17);
  - vai `priest` và nhật ký `holy_water` được lưu đúng (viết ngày 2026-12-17).
  - Mỗi test tự xóa ván nó tạo (`ON DELETE CASCADE` xóa luôn người chơi và nhật ký).

## Giới hạn

- Chưa có API đọc lịch sử.
- Không có định danh người chơi xuyên phòng; thống kê theo người sau này chỉ dựa được vào nickname.
- Bản ghi có thể mất khi DB lỗi liên tục quá 3 lần, khi kênh đầy, hoặc khi server tắt lúc đang ghi.
