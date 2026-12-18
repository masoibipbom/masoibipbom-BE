# Mode Sói Đầu Đàn đơn độc

> **Trạng thái (2026-12-18):** backend đã triển khai; FE đã code ngày 2026-12-18 (chưa chơi thử với BE thật, chưa thử trên iPhone). Kế hoạch và các quyết định gốc: [plans/lone-alpha-mode.md](../plans/lone-alpha-mode.md).

## Mục đích

Sói Đầu Đàn đơn độc là một mode của [túi mù](secret-mode.md), mã `lone_alpha`. Khi túi mù bốc ra mode này, cả làng chỉ có 1 Sói Đầu Đàn, 1 Mục Sư, còn lại là Dân, và mỗi đêm Sói cắn 2 người. Anh trai chốt luật ngày 2026-12-18.

## Quy tắc

- **Bộ vai bị thay.**
  - Bộ vai của chủ phòng được thay bằng: 1 Sói Đầu Đàn, 1 Mục Sư, còn lại là Dân.
  - Chơi được với 5–15 người như phòng thường. Ví dụ 5 người thì có 1 Sói Đầu Đàn, 1 Mục Sư và 3 Dân.
- **Bộ vai của chủ phòng vẫn được kiểm tra trước.**
  - Bộ vai sai thì `start_game` trả `invalid_settings` như thường, dù túi mù có thể ra `lone_alpha`.
  - Nhờ vậy ván không có lúc bắt đầu được, lúc không, và không lộ mode.
- **Bốc mode trước khi chia vai.**
  - Túi mù bốc mode trước, rồi mới chia vai theo bộ vai của mode đó.
  - Ba mode còn lại không bị ảnh hưởng, vì chúng chỉ cần danh sách người có ghế.
- **Cheat `j97`** ([cheat-code.md](cheat-code.md)):
  - Vai đã chọn chỉ được cấp khi bộ vai mới có vai đó (Dân, Mục Sư, Sói Đầu Đàn). Không có thì người cheat được chia ngẫu nhiên như mọi người.
  - Vì `pick_role` chỉ cho chọn vai có trong bộ của chủ phòng, người cheat chỉ chọn được Sói Đầu Đàn hay Mục Sư khi bộ của chủ phòng có vai đó.
- **Sói cắn 2 người mỗi đêm.**
  - Phải là 2 người còn sống, khác nhau, và không phải chính mình. Sai thì trả `invalid_target`.
  - Sói được đổi lựa chọn tới khi hết giờ, như luật Sói hiện tại.
  - Vì chỉ có 1 Sói, gửi đủ 2 người là Sói đã chốt. Mọi người khác cũng đã gửi thao tác giả thì bước Sói kết thúc sớm.
  - Hết giờ mà chưa chọn thì máy chọn ngẫu nhiên 2 người không phải Sói.
- **Hòa phiếu** (khi có nhiều Sói cùng cắn 2; mode này chỉ có 1 Sói nên thực tế không xảy ra; anh trai chốt ngày 2026-12-18):
  - Người được chọn làm mục tiêu thứ nhất đứng trước, rồi tới mục tiêu thứ hai.
  - Cùng loại mục tiêu thì xếp theo thứ tự ghế của Sói đã chọn.
- **Hai người bị cắn chết cùng lúc** lúc trời sáng.
  - Cả hai nằm chung `phase.last_deaths`, xếp theo ghế.
  - Bộ vai này không có Bảo vệ, Phù thủy, bẫy, Già làng hay Bán sói, nên không ai được cứu.
- **Giữ nguyên luật hiện có:**
  - Mục Sư vẩy nước thánh một lần cả ván ([luật](../game-rules.md#nước-thánh-của-mục-sư)).
  - Điều kiện thắng như hiện tại.
- **Ẩn mode:** như các mode khác, chỉ quản trò đứng ngoài và người cheat biết qua `moderator.secret_mode`.
  - Người chơi có thể đoán ra khi thấy 2 người chết một đêm. Sói thì biết ngay khi thấy `bite_count: 2`.
  - `room.role_setup` ở lobby vẫn hiện bộ vai của chủ phòng.

Phòng 5 người rất khó cho làng. Đêm 1 Sói cắn 2 người thì còn Sói và 2 người. Ngày 1 làng treo nhầm một Dân thì còn Sói và 1 người, và Sói thắng ngay theo luật "số Sói ≥ số người không phải Sói". Làng chỉ có ngày 1 để treo trúng Sói, hoặc trông vào nước thánh của Mục Sư. Anh trai đã biết và vẫn chốt 5–15 người.

## API

Chi tiết ở [realtime-protocol.md](realtime-protocol.md).

```jsonc
{ "type": "wolf_choose", "req_id": "w-1", "data": { "targets": ["<id thứ nhất>", "<id thứ hai>"] } }
```

- **`wolf_choose` có thêm dạng `{targets: [id, id]}`:**
  - `targets` phải có đúng 2 phần tử, không thì trả `bad_message`.
  - Ở mode này, dạng cũ `{target}` trả `invalid_target`.
  - Ở ván thường, dạng `{targets}` trả `invalid_target`.
- **`prompt` của Sói ở bước `wolves`:**
  - `bite_count: 2`. Ván thường không có trường này.
  - `wolf_choices` (`{wolf_id: target_id}`) giữ mục tiêu thứ nhất, như ván thường.
  - `wolf_second_choices` (`{wolf_id: target_id}`) là mục tiêu thứ hai. Trường này chỉ có khi có `bite_count`. Anh trai chọn cách thêm trường mới ngày 2026-12-18 để không phá prompt của ván thường.
  - Người không phải Sói không nhận cả ba trường này.
- **`moderator.night`** (quản trò đứng ngoài và người cheat):
  - Có thêm `wolf_second_choices` (map rỗng ở ván thường).
  - Có thêm `second_bitten` (`null` ở ván thường).
  - Ở mode này, đêm chỉ có bước `wolves`, nên lúc bước Sói kết thúc thì trời sáng luôn và `moderator.night` thành `null`. Vì vậy thực tế quản trò thấy mục tiêu qua `wolf_choices` và `wolf_second_choices`, còn `second_bitten` luôn là `null`.
- **Phim cuối ván:**
  - `film.secret_mode` là `"lone_alpha"`.
  - Mục `night` có `bitten` là người thứ nhất và `second_bitten` là người thứ hai. Ván thường luôn có `second_bitten: null`.
  - `wolf_choices` trong phim chỉ ghi mục tiêu thứ nhất của từng Sói.
- `secret_pool.lone_alpha` (bool, mặc định `true`), như các mode khác.

## Dữ liệu

- `games.settings.secret_pool.lone_alpha` và `secret_mode_drawn: "lone_alpha"`.
- Sự kiện `night_resolved` có thêm `second_bitten` ([game-history.md](game-history.md#game_events)).
- Không cần migration vì cả hai đều lưu dạng JSON.
- `games.settings.roles` và `wolves` vẫn là bộ vai của chủ phòng, không phải bộ vai thật của ván. Vai thật của từng người nằm ở `game_players.role`. Vai `alpha_wolf`, `priest`, `villager` đã có trong `CHECK` của cột này.

## Mã nguồn

- [domain/secret.rs](../../src/domain/secret.rs):
  - `SecretMode::LoneAlpha`, `SecretPool.lone_alpha`, `SecretRun::LoneAlpha`.
  - `SecretRun::for_mode(mode, players, rng)` sinh dữ liệu cho một mode đã bốc.
- [domain/game/state.rs](../../src/domain/game/state.rs):
  - `Game::start_lone_alpha` kiểm tra bộ vai của chủ phòng, rồi chia theo `lone_alpha_deck(players)`.
  - `LONE_ALPHA_BITES` (2) và `Game::bites_per_night()` (mặc định 1).
- [domain/lobby.rs](../../src/domain/lobby.rs): `Lobby::start_lone_alpha_game`.
- [domain/game/night.rs](../../src/domain/game/night.rs):
  - `NightAction::WolfChoosePair { first, second }`.
  - `Night::wolf_second_choices()` và `Night::second_bitten()`.
  - `paired_bites` đếm phiếu cho 2 mục tiêu rồi bốc nốt khi thiếu.
  - `resolve_night` xử lý từng người bị cắn.
  - `GameError::BiteCount` và `GameError::BiteTargetsMustDiffer`, cả hai ánh xạ ra `invalid_target`.
- [realtime/room.rs](../../src/realtime/room.rs): `RoomAction::StartGame` bốc mode trước, ra `lone_alpha` thì gọi `start_lone_alpha_game`.
- [realtime/protocol.rs](../../src/realtime/protocol.rs): `WolfChooseData` nhận `{target}` hoặc `{targets}`.
- [realtime/view.rs](../../src/realtime/view.rs):
  - `PromptView.bite_count` và `PromptView.wolf_second_choices`.
  - `ModeratorNightView.wolf_second_choices` và `ModeratorNightView.second_bitten`.
- [realtime/film.rs](../../src/realtime/film.rs) và [repository/games.rs](../../src/repository/games.rs): `second_bitten`.

## Kiểm thử

- **Unit test:**
  - `state.rs`:
    - Bộ vai đúng với mọi số người 5–15.
    - Cheat chỉ được giữ khi vai có trong bộ vai mới.
    - Bộ vai sai của chủ phòng vẫn bị chặn.
  - `night.rs`:
    - Sói phải cắn 2 người khác nhau, còn sống, không phải mình.
    - Cả 2 người cùng chết, và nhật ký ghi `bitten` cùng `second_bitten`.
    - Hết giờ thì máy cắn 2 người không phải Sói, kiểm tra qua 30 seed.
    - Sói ván thường không cắn 2 được.
  - `protocol.rs`: `wolf_choose` nhận 1 người hoặc đúng 2 người.
  - `view.rs`:
    - Sói thấy `bite_count`, `wolf_choices` và `wolf_second_choices` tách riêng.
    - Người cheat thấy `moderator.secret_mode = "lone_alpha"` và lựa chọn của Sói.
    - Người khác và Sói ván thường không có hai trường mới.
- **Test WebSocket** [tests/secret_mode.rs](../../tests/secret_mode.rs): ván 5 người, pool chỉ bật `lone_alpha`, bộ vai chủ phòng để mặc định. Kiểm tra:
  - Bộ vai bị thay.
  - `bite_count: 2`.
  - Các lệnh cắn sai bị trả `invalid_target`.
  - 2 người chết cùng sáng.
  - `film.secret_mode`, `bitten` và `second_bitten` đúng.
- **Test DB** [tests/history_db.rs](../../tests/history_db.rs): `second_bitten` (giá trị `null`) và `secret_pool.lone_alpha` được lưu. Cần `TEST_DATABASE_URL`. Đã chạy ngày 2026-12-18, qua.

## Giới hạn

- Test DB chỉ kiểm tra `second_bitten` là `null`. Trường hợp có giá trị được kiểm qua test phim cuối ván, vì phim và lịch sử ván dùng chung `LogEntry::NightResolved`.
