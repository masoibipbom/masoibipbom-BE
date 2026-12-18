# Cuốn phim sự thật

Anh trai chốt ngày 2026-12-15.

## Mục đích

Hết ván, server gửi toàn bộ diễn biến thật của ván để FE chiếu lại trên cảnh làng 3D: vai, ai bị cắn và chết, hành động của từng vai, câu chat đã gửi, phiếu ban ngày và ai nghi ai mỗi đêm. BE chỉ gửi dữ liệu; cách dựng cảnh, tự chiếu, "Bỏ qua" và "Xem lại" do FE lo.

## Quy tắc

- Chỉ gửi khi ván đã vào `game_over`, vì phim lộ mọi vai và hành động. Ván kết thúc bằng `end_game` cũng có phim, gồm những gì đã xảy ra; đêm đang dở không có mục `night`.
- Phim được dựng **một lần** lúc hết ván và giữ trong RAM của phòng, nên người rời phòng sau đó vẫn có tên trong phim. Về lobby hoặc bắt đầu ván mới thì phim bị xóa.
- Mọi người trong phòng đều nhận, kể cả người chết và quản trò đứng ngoài.
- Chat sau khi hết ván không vào phim. Mỗi ván giữ tối đa **300** câu chat mới nhất (`MAX_FILM_CHATS`) để giới hạn bộ nhớ và kích thước message (Claude chọn).

## Giao thức

Message `film` được gửi:

- Lúc hết ván: sau các `cutscene`, trước `state` có `phase.kind = "game_over"`.
- Khi kết nối lại trong lúc phòng còn ở `game_over`: sau `welcome` và `state`.

```jsonc
{
  "type": "film",
  "data": {
    "players": [{ "id": "…", "nickname": "Bình", "seat": 1, "role": "werewolf" }],
    "secret_mode": null,
    "entries": [
      { "kind": "headhunter_target", "target": "…" },
      { "kind": "chat", "player": "…", "phrase": "trust_me", "at_night": true },
      { "kind": "lovers_paired", "lovers": ["…", "…"], "random": false },
      {
        "kind": "night", "night": 1,
        "guard_target": "…", "trap_target": null, "hunter_target": null, "wolf_choices": { "<wolf>": "<target>" }, "bitten": "…", "second_bitten": null,
        "witch_saved": false, "witch_poison": null, "hexed": null,
        "seer_check": { "target": "…", "alignment": "evil" },
        "detective_check": { "targets": ["…", "…"], "same_side": false },
        "turned": null, "elder_survived": null, "bear_growl": false, "charmed": [],
        "trapped_wolf": null, "trap_saved": null,
        "suspicions": { "<người nghi>": "<người bị nghi>" },
        "deaths": [{ "player": "…", "cause": "bitten" }]
      },
      { "kind": "holy_water", "day": 1, "priest": "…", "target": "…", "deaths": [{ "player": "…", "cause": "holy_water" }] },
      { "kind": "vote", "day": 1, "votes": { "<voter>": "<target> | null" }, "lynched": "…", "powers_lost": false, "deaths": [] }
    ]
  }
}
```

- `players` chỉ gồm người chơi, không có quản trò đứng ngoài. `seat` giống `state.players[].seat`. `nickname` luôn là tên thật, kể cả khi túi mù ra [đổi tên giả](secret-mode.md#mode-đổi-tên-giả).
- `secret_mode` là mode [túi mù](secret-mode.md) đã bốc cho ván: `"shuffle_names"`, `"fake_names"`, `"spin"`, `"lone_alpha"`, hoặc `null` khi không bật túi mù. Đây là lúc cả phòng biết mode.
- `role` là vai lúc chia. Bán sói hóa Sói từ mục `night` có `turned` là người đó. Già làng sống sót qua lần cắn đầu từ mục `night` có `elder_survived` là người đó; gấu gầm sáng nào thì mục `night` đó có `bear_growl: true`; `charmed` của mục `night` là những người Kẻ thổi sáo mê hoặc đêm đó; `detective_check` là hai người Thám tử điều tra đêm đó và kết quả, `null` nếu không có; `hexed` là người bị Sói Pháp Sư yểm ban ngày trước đó, nên `seer_check` trúng người này là `evil` dù không phải Sói; `trapped_wolf` là Sói chết vì bẫy và `trap_saved` là người được bẫy cứu khỏi đòn không phải của Sói; làng treo Già làng thì mục `vote` có `powers_lost: true`.
- `wolf_choices` là lựa chọn cuối của từng Sói và có thể khác nhau; `bitten` là người thật sự bị cắn sau khi [đếm phiếu](../game-rules.md#bầy-sói-bỏ-phiếu). Không có cờ báo mục tiêu do máy chọn khi hòa. `second_bitten` là người bị cắn thứ hai khi Sói cắn 2 người ([Sói Đầu Đàn đơn độc](lone-alpha-mode.md)), ván thường luôn `null`; khi đó `wolf_choices` chỉ ghi mục tiêu thứ nhất của từng Sói.
- `headhunter_target` là mục tiêu của Thợ săn người, chỉ có khi ván có vai này và luôn là mục **đầu tiên**. Thợ săn người về phe Dân từ mục `night` hoặc `vote` có mục tiêu trong `deaths` với `cause` khác `lynched`.
- `holy_water` nằm giữa mục `night` và mục `vote` của cùng ngày, chỉ có khi Mục Sư đã vẩy. Phần tử đầu của `deaths` là `target` nếu trúng Sói, là `priest` nếu trượt.
- Không còn mục `hunter_shot` (bỏ ngày 2026-12-16): người bị Thợ săn kéo theo nằm trong `deaths` của mục `night` hoặc `vote`, với `cause` là `shot`, ngay sau Thợ săn trong mục `vote`; mục `night` xếp `deaths` theo ghế.
- `entries` xếp theo thứ tự xảy ra. Câu chat nằm giữa hai sự kiện mà nó được gửi ở giữa; `at_night` là `true` khi gửi trong pha `night`.
- Ý nghĩa các trường còn lại giống nhật ký ở [game-history.md](game-history.md#game_events).

## Mã nguồn

- [film.rs](../../src/realtime/film.rs): `FilmView`, `FilmEntry`, ghép nhật ký với chat.
- [game.rs](../../src/realtime/game.rs): `GameSession::remember_chat`, `GameSession::film`.
- [room.rs](../../src/realtime/room.rs): `Room::publish_film`, gửi lại khi kết nối.

## Dữ liệu

Không thêm bảng hay migration. Chat và ai nghi ai chỉ nằm trong RAM tới khi phòng rời `game_over`.

## Kiểm thử

Không cần DB:

- `cargo test --lib`: thứ tự chat xen giữa sự kiện, hình dạng mục `night`, Già làng sống sót và mất năng lực trong phim, mục tiêu của Thợ săn người đứng trước chat đêm 1.
- `cargo test --test game`: phim của ván đủ và ván bị `end_game`, gửi lại khi kết nối lại, chat sau hết ván không lọt vào.

## Giới hạn

- Server khởi động lại thì mất phim, giống mọi dữ liệu phòng khác.
- Phim không có trong lịch sử ván ở database, nên chưa xem lại được phim của ván cũ.
