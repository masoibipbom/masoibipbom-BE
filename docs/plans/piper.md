# Kế hoạch: thêm Kẻ thổi sáo, máy chọn thay khi hết giờ

> **Trạng thái (2026-12-16): anh trai đã duyệt plan. Phần A tới E (BE) xong, trừ: migration và test cần DB chưa chạy, `win_piper` còn dùng thời lượng tạm. Phần F (FE) chưa làm.** Luật nằm ở [game-rules.md](../game-rules.md), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md); hai tài liệu đó là nguồn chính, file này chỉ còn để theo dõi phần FE. Xong FE thì xóa file này.

## Luật đã chốt

Anh trai chốt ngày 2026-12-16.

### Kẻ thổi sáo (`piper`)

- Chơi một mình. Mỗi đêm mê hoặc **2 người**, ở mọi cỡ phòng.
- Thắng khi còn sống và **mọi người khác còn sống đều đã bị mê hoặc**.
- Trời sáng, người bị mê hoặc được **báo riêng** và thấy danh sách tất cả người đã bị mê hoặc, nhưng không biết ai là Kẻ thổi sáo. Cả làng **không** được báo gì, kể cả số người.
- Hết giờ mà chưa chọn thì **máy chọn ngẫu nhiên**.
- Hết Sói thì **Dân thắng ngay**, Kẻ thổi sáo thua dù còn sống.
- Bị Cupid ghép đôi thì **ai theo phe nấy**, không bao giờ thành cặp đôi khác phe, chỉ thêm luật chết theo nhau.
- Ưu tiên khi nhiều phe cùng đủ điều kiện: **Gã hề > Kẻ thổi sáo > Cặp đôi > Sói > Dân**.
- Thắng thì chiếu video mới `win_piper`.

### Bảo vệ và Tiên tri hết giờ

- Hết giờ mà chưa chọn thì **máy chọn ngẫu nhiên một người khác người đêm trước**, thay cho việc bỏ qua như hiện nay.

## Claude đề xuất, anh trai đã duyệt

Kẻ thổi sáo:

1. Không có trong bộ gợi ý, chủ phòng tự bật. Tính là vai đặc biệt khi kiểm tra "còn ít nhất 1 Dân", không tính vào số Sói.
2. Tiên tri soi ra **Tốt**. Khi đếm số Sói với số người còn lại thì thuộc bên **người còn lại**.
3. Bước `piper` chạy **cuối đêm**, sau Tiên tri. Giống các vai khác, bước vẫn chạy khi Kẻ thổi sáo đã chết.
4. Phải chọn đúng 2 người khác nhau, còn sống, chưa bị mê hoặc, không phải chính mình. Chỉ còn 1 người chưa bị mê hoặc thì chọn 1.
5. Bảo vệ và Phù thủy **không** chặn được mê hoặc. Bị mê hoặc không làm mất vai hay năng lực, và không hết.
6. Kẻ thổi sáo chết ngay trong đêm thì 2 người vừa chọn vẫn bị mê hoặc và vẫn được báo.
7. Làng treo Già làng thì Kẻ thổi sáo **không** mất năng lực, vì không thuộc phe Dân.
8. Chỉ còn một mình Kẻ thổi sáo sống thì Kẻ thổi sáo thắng.

Máy chọn thay:

9. Bảo vệ: ngẫu nhiên trong số người còn sống, **có thể trúng chính mình**, trừ người vừa bảo vệ đêm trước.
10. Tiên tri: ngẫu nhiên trong số người còn sống, trừ chính mình và trừ người vừa soi **đêm ngay trước**. Có thể trúng người đã soi từ các đêm trước nữa.
11. Áp dụng cả khi quản trò bấm `mod_skip` và khi người giữ vai đang rớt mạng, giống Cupid hiện nay. Người đã chết hoặc mất năng lực thì máy không chọn thay. Sói và Phù thủy vẫn bỏ qua như cũ.

## Các bước

Mỗi phần là một thay đổi riêng, chạy đủ kiểm tra rồi mới sang phần sau.

### Phần A. Máy chọn thay cho Bảo vệ và Tiên tri (BE) — đã xong

| File | Việc |
| --- | --- |
| `src/domain/game/night.rs` | `advance_night`: ở bước Guard và Seer, nếu người giữ vai còn sống, còn năng lực và chưa gửi thì chọn bằng `rng`. Tách phần ghi kết quả soi để cả hai đường dùng chung |
| Test trong `night.rs`, `flow.rs` | Nhiều test tua đêm mà không gửi lệnh Bảo vệ, nên người bị cắn có thể được đỡ ngẫu nhiên. Sửa helper để gửi lệnh rõ ràng, không dựa vào seed |

Không đổi giao thức, không đổi database.

### Phần B. Bộ máy luật Kẻ thổi sáo (BE, `src/domain/game/`)

| File | Việc |
| --- | --- |
| `role.rs`, `settings.rs` | `Role::Piper`, công tắc `piper` trong `RoleToggles` và `RoleTogglesPatch`, mặc định tắt |
| `state.rs` | `Game` giữ danh sách người đã bị mê hoặc; `Winner::Piper` |
| `night.rs` | `NightStep::Piper` cuối `ORDER`, `PromptAction::PiperCharm`, `NightAction::PiperCharm`, kiểm tra lựa chọn, máy chọn thay, gộp vào danh sách lúc `resolve_night` |
| `flow.rs` | `check_win`: xét Kẻ thổi sáo trước cặp đôi, loại khỏi danh sách Dân thắng. `cross_faction_lovers`: trả `None` như Kẻ phản bội |
| `mod.rs` | `AlreadyCharmed` và `CharmCount`, đều trả `invalid_target` |
| `log.rs` | `NightResolved` thêm danh sách người bị mê hoặc đêm đó |

### Phần C. Giao thức (BE, `src/realtime/`)

| Thay đổi | Ai thấy | Nội dung |
| --- | --- | --- |
| Lệnh `piper_charm` | Kẻ thổi sáo gửi | `{"targets": ["…", "…"]}` |
| `prompt.charm_count` | Kẻ thổi sáo, ở bước của mình | Số người phải chọn: 2 hoặc 1 |
| `you.knowledge.charmed` | Kẻ thổi sáo và người đã bị mê hoặc | Toàn bộ người đã bị mê hoặc, cập nhật lúc trời sáng. Người khác nhận `[]` |
| `moderator.charmed`, `moderator.night.piper_targets` | Quản trò đứng ngoài | Giống các vai khác |
| `phase.step = "piper"`, `winner = "piper"`, `cutscene = "win_piper"` | Mọi người | Giá trị mới |
| `film`, mục `night` | Mọi người, khi hết ván | Thêm `charmed` |

- `Cutscene::secs` của `win_piper` dùng số tạm trong lúc code, thay bằng số đo từ file thật trước khi phát hành.
- Chạy `cargo test` để cập nhật `bindings/`.

### Phần D. Dữ liệu

- Migration mới `<YYYYMMDDHHMMSS>_add_piper.sql`: thêm `piper` vào `game_players_role_check` và `games_winner_check`.
- `night_resolved` và `games.settings` (JSONB) có thêm trường, không cần đổi bảng.
- Server chỉ chạy migration lúc khởi động khi `DATABASE_RUN_MIGRATIONS=true` (mặc định trong code là `false`). Migration phải có trên DB trước khi BE mới ghi ván có vai này. Chạy test ghi vào DB Neon thì Claude xin phép anh trai lúc đó.

### Phần E. Tài liệu (BE)

Cập nhật `game-rules.md`, `realtime-protocol.md`, `game-history.md`, `truth-film.md`. Số video trong `game-rules.md` đổi từ 13 thành 14. Prompt `win_piper` đã có trong `cutscene-prompt.md`; bỏ dòng trạng thái "chưa có trong mã" ở đó.

### Phần F. FE (repo `masoibipbom-FE`, sau khi BE xong)

- Công tắc trong cài đặt phòng, mục trong thư viện vai trò, ảnh thẻ.
- Thư viện vai trò (`src/game/role-guide.ts`): ghi thêm máy chọn thay khi hết giờ cho Bảo vệ và Tiên tri (phần A).
- Màn chọn 2 người; hiện chỉ Cupid được chọn 2, nên đổi `selectionLimit` để đọc `charm_count`.
- Thông báo riêng "bạn đã bị mê hoặc" lúc trời sáng, theo mẫu `ElderNotice`; danh sách trong phần Chi tiết.
- Cutscene, nhạc thắng và cảnh mê hoặc trong phim cuối ván.

## Kiểm thử

- **Máy chọn thay:** nhiều seed, Bảo vệ không trùng đêm trước, Tiên tri không trúng chính mình hay người đêm trước, người chết hoặc mất năng lực thì không chọn, đã gửi thì giữ nguyên.
- **Mê hoặc:** chọn trùng, chọn chính mình, người đã bị mê hoặc, người chết, sai số người, chỉ còn 1 người.
- **Thắng:** người chưa bị mê hoặc chết làm đủ điều kiện (do bị treo, bị bắn), Kẻ thổi sáo chết thì không thắng, từng cặp ưu tiên với Gã hề, Cặp đôi, Sói, Dân, hết Sói thì thua, ghép đôi với Sói và với Dân.
- **Không lộ thông tin:** người chưa bị mê hoặc luôn nhận `charmed: []`; người bị mê hoặc không nhận được vai của ai; danh sách chỉ đổi lúc trời sáng.
- **Ván thật qua WebSocket** tới `win_piper`, rồi lưu lịch sử (cần DB).
- Cuối mỗi phần: `cargo fmt --all -- --check`, `cargo clippy --all-targets`, `cargo test`.

## Rủi ro

- **Phòng 5 người:** có 4 người khác, mỗi đêm 2 người, nên Kẻ thổi sáo thắng chậm nhất vào sáng sau đêm 2 nếu còn sống và ván chưa kết thúc. Anh trai đã chọn luôn 2 người; nếu chơi thử thấy quá mạnh thì chỉ cần đổi số người mỗi đêm.
- **Đêm dài hơn:** bật vai này thì mỗi đêm thêm một bước, mặc định tối đa 25 giây.

## Anh trai cần chuẩn bị

- Video `win_piper.mp4` theo prompt ở mục 5.14 của [cutscene-prompt.md](../cutscene-prompt.md#514-win_piper-kẻ-thổi-sáo-thắng). Bắt buộc trước khi phát hành.
- Ảnh thẻ `piper.webp`, prompt ở `docs/card-art-prompt.md` của repo FE.
- Nhạc thắng cho Kẻ thổi sáo, hoặc chọn một bài có sẵn để dùng lại.
