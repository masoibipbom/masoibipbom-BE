# Kế hoạch: Secret mode (túi mù) và mode đổi tên giả

> **Trạng thái (2026-12-18): BE đã code xong và commit; FE đã code ngày 2026-12-18, chưa chơi thử với BE thật.** Anh trai chốt luật, duyệt cả 9 đề xuất, danh sách 20 tên giả và quy tắc tránh tên thật ngày 2026-12-18. Hành vi đang áp dụng nằm ở [secret-mode.md](../features/secret-mode.md); file này chỉ giữ lại quyết định gốc.

Mô tả gốc anh trai đưa:

- Tính năng đổi tên: ví dụ trò chơi có 10 người đặt tên bình thường, nhưng vào game thì tự nhiên bị đổi hết tên thành: "tao", "thằng đó", "nhỏ kia kìa", "mày", "bố",...
- Bật Secret mode (Túi mù) thì tỉ lệ 50% ván sẽ ra tráo tên người chơi và tỉ lệ 50% ra đổi tên người chơi. Sau này thêm mode thì tỉ lệ mỗi mode thay đổi (dựa theo pool).

## Luật đã chốt

Anh trai chốt ngày 2026-12-18.

### Túi mù

1. Chủ phòng bật/tắt **Secret mode (túi mù)** bằng cài đặt công khai ở lobby.
2. **Pool** gồm mọi mode có trong code. Hiện có hai mode: **tráo tên** (đã làm, [shuffle-names.md](../features/shuffle-names.md)) và **đổi tên giả** (mới).
3. Chủ phòng xem được pool và **bật/tắt từng mode** trong pool.
4. Mỗi ván, túi mù bốc **đều** một mode trong các mode đang bật: 2 mode thì 50/50, sau này 3 mode thì mỗi mode 1/3. Mỗi ván chỉ chạy một mode.
5. Tắt hết mode trong pool thì **Secret mode tự tắt**.
6. Cài đặt `shuffle_names` đứng riêng (vừa làm) **bị bỏ**. Tráo tên giờ là một mode trong pool.
7. Mode bốc được **giấu** với người chơi; chỉ quản trò đứng ngoài và người cheat `j97` biết.

### Mode đổi tên giả

8. Danh sách tên giả **cố định trong server**. Mỗi ván bốc ngẫu nhiên, mỗi người một tên, không trùng.
9. Tên giả **chung cả phòng**: ai cũng thấy A là "thằng đó".
10. Người chơi **thấy tên giả của chính mình**.
11. **Giữ ảnh mặt thật.**
12. Quản trò đứng ngoài và người cheat `j97` **thấy cả tên giả lẫn tên thật**.
13. Giữ **cả ván**; hết ván (`game_over`) thì lộ tên thật, phim cuối ván dùng tên thật.

## Danh sách tên giả (đã duyệt)

- **Danh sách tên giả đầy đủ.** Cần ít nhất 15 tên vì phòng tối đa 15 người (`MAX_PLAYERS`). Anh trai đưa 5 tên đầu, và bảo Claude Opus 5.5 đề xuất phần còn lại (2026-12-18). Anh trai duyệt danh sách dưới đây ngày 2026-12-18:

  | # | Tên | Nguồn |
  | --- | --- | --- |
  | 1 | tao | anh trai |
  | 2 | thằng đó | anh trai |
  | 3 | nhỏ kia kìa | anh trai |
  | 4 | mày | anh trai |
  | 5 | bố | anh trai |
  | 6 | ông nội | đề xuất |
  | 7 | bà già | đề xuất |
  | 8 | con kia | đề xuất |
  | 9 | đứa nào đó | đề xuất |
  | 10 | khứa này | đề xuất |
  | 11 | đại ca | đề xuất |
  | 12 | chị đại | đề xuất |
  | 13 | thằng nhóc | đề xuất |
  | 14 | hàng xóm | đề xuất |
  | 15 | người lạ | đề xuất |
  | 16 | sếp | đề xuất |
  | 17 | bồ tèo | đề xuất |
  | 18 | em út | đề xuất |
  | 19 | anh hai | đề xuất |
  | 20 | người yêu cũ | đề xuất |

  20 tên, nên phòng 15 người vẫn có tên khác nhau giữa các ván. Tên dài nhất là "người yêu cũ" và "nhỏ kia kìa", mỗi tên 11 ký tự; FE cần chừa chỗ hiển thị.

- **Đề xuất nhỏ đã duyệt cùng danh sách:** khi bốc tên giả, bỏ qua tên trùng (không phân biệt hoa thường) với tên thật của người trong phòng. Ví dụ phòng có người đặt tên thật là "Bố" thì không ai bị gán tên giả "bố", để không lẫn giữa tên thật và tên giả. Danh sách 20 tên trừ tối đa 15 tên trùng vẫn còn đủ cho trường hợp thường gặp; nếu không đủ thì dùng lại tên trùng.

## Đề xuất đã được duyệt

Claude Opus 5.5 suy ra, anh trai duyệt hết ngày 2026-12-18.

1. **Hình dạng cài đặt**, thay cho `shuffle_names`:

   ```jsonc
   "secret_mode": false,
   "secret_pool": { "shuffle_names": true, "fake_names": true }
   ```

   - Gửi qua `update_settings` như các cài đặt khác; `secret_pool` nhận một phần, giống `roles`.
   - Mặc định: túi mù tắt, mọi mode trong pool bật.
2. **Tắt mode cuối cùng** trong pool thì server đặt `secret_mode = false` (luật 5).
   - Bật `secret_mode` khi pool đang trống thì server bật lại mọi mode trong pool, để không bao giờ có túi mù bật mà pool trống.
   - Cả hai trường hợp đều trả `ack` như thường, không báo lỗi.
3. **Thời điểm bốc:** lúc `start_game`, ngay sau khi chia vai. Bốc bằng `rand`, giống chia vai.
4. **Đổi tên giả:**
   - Chỉ đổi tên người có ghế trong ván. Chủ phòng đứng ngoài giữ tên thật, giống chế độ tráo tên.
   - Id, ảnh và ghế giữ nguyên, nên không cần dịch id hay lệnh như chế độ tráo tên.
   - Tên giả không bị giới hạn 10 ký tự của `Nickname` (ví dụ "nhỏ kia kìa" có 11 ký tự); đây là danh sách server tự kiểm soát.
5. **Tên thật cho quản trò và người cheat:**
   - Thêm `players[].real_nickname: string | null`.
   - Có giá trị chỉ khi người xem là quản trò đứng ngoài hoặc người cheat, và mode đang chạy là đổi tên giả. Với mọi người khác luôn `null`.
   - Ở mode tráo tên, hai nhóm này vốn đã thấy thật nên không cần field này.
6. **Mode bốc được:**
   - Thêm `moderator.secret_mode: "shuffle_names" | "fake_names" | null`. Bảng `moderator` chỉ gửi cho quản trò đứng ngoài và người cheat, nên người chơi không biết (luật 7).
   - Ở mode đổi tên giả, người chơi nhìn tên là đoán ra; giấu chỉ có tác dụng thật với mode tráo tên.
7. **Phim cuối ván** (`film`) thêm `secret_mode`, để cả phòng biết túi mù đã bốc ra gì khi lộ tên thật. Ván không bật túi mù thì `null`.
8. **Lịch sử ván:**
   - `games.settings` (JSONB) ghi `secret_mode`, `secret_pool` và mode đã bốc `secret_mode_drawn`. Không cần migration.
   - Bỏ trường `shuffle_names`. Trường này mới có từ hôm nay, chỉ ở nhánh `dev`; ván cũ có thể còn trường này.
   - Không lưu tên giả từng người.
9. **Hợp đồng phá vỡ tương thích:** bỏ `room.settings.shuffle_names` và lệnh `update_settings {shuffle_names}`. FE chưa dùng nên không ảnh hưởng thật; `PROTOCOL_VERSION` giữ là 1.

## Thiết kế dự kiến

Tên kiểu và hàm dưới đây là dự kiến, sẽ chốt lúc code.

### Domain

- `settings.rs`:
  - Thay `shuffle_names` bằng `secret_mode: bool` và `secret_pool: SecretPool`.
  - `SecretPool` gồm một bool cho mỗi `SecretMode`, có `enabled()` và `patch`.
  - `apply` xử lý luật 5 và đề xuất 2.
- Module mới `src/domain/secret.rs`:
  - `enum SecretMode { ShuffleNames, FakeNames }` và `SecretMode::ALL`.
  - `SecretMode::draw(pool, rng)` bốc đều trong các mode đang bật.
  - `FAKE_NAMES: [&str; N]` và `FakeNames::generate(players, rng)`: mỗi người một tên, không trùng.
  - Test kiểm tra danh sách có ít nhất `MAX_PLAYERS` tên, không trùng, không rỗng.
- `disguise.rs` giữ nguyên, dùng cho mode tráo tên.

### Realtime

- `GameSession` thay `Option<Disguise>` bằng `Option<SecretRun>`, với `enum SecretRun { ShuffleNames(Disguise), FakeNames(FakeNames) }`.
- `room.rs`: trong `StartGame`, nếu `secret_mode` bật thì bốc mode rồi sinh `SecretRun` tương ứng.
- `view.rs`:
  - `viewer_lens` chỉ trả lens tráo khi mode là tráo tên.
  - `players_view` thay `nickname` bằng tên giả khi mode là đổi tên giả và chưa `game_over`, và thêm `real_nickname` (đề xuất 5).
  - `ModeratorView` thêm `secret_mode`.
- `film.rs` thêm `secret_mode`.
- `protocol.rs`, `SettingsView`, `SettingsData`: thay field; chạy `cargo test` để cập nhật `bindings/`.

### Repository

- `settings_json` theo đề xuất 8. Chạm SQL nên cần chạy `cargo test -- --ignored` (anh trai đã cho phép ở phiên này cho thay đổi trước; cần xác nhận lại cho lần này).

### Việc phía FE (repo riêng)

- Màn cài đặt: công tắc túi mù và danh sách mode trong pool, mỗi mode một công tắc.
- Màn của quản trò/người cheat: hiện `real_nickname` và `moderator.secret_mode`.
- Phim cuối ván: hiện mode đã bốc.

## Kiểm thử dự kiến

- **Unit test:**
  - Bốc mode: chỉ ra mode đang bật; với nhiều seed thì mỗi mode đều xuất hiện.
  - Tên giả: không trùng, đủ cho 15 người.
  - Settings: tắt mode cuối thì `secret_mode` tự tắt; bật lại khi pool trống thì pool bật hết.
  - View:
    - Mode đổi tên: mọi người thấy cùng tên giả, kể cả tên của mình.
    - Chỉ quản trò và người cheat có `real_nickname` và `moderator.secret_mode`.
    - `game_over` thì lộ tên thật.
- **Test WebSocket:** ván bật túi mù với pool chỉ một mode (để kết quả xác định), cho từng mode; kiểm tra film có `secret_mode`.
- **Test DB:** `settings` có `secret_mode`, `secret_pool`, `secret_mode_drawn`.

## Tài liệu cần cập nhật khi code

- Tạo `docs/features/secret-mode.md` gồm túi mù và mode đổi tên giả.
- Sửa [shuffle-names.md](../features/shuffle-names.md) thành một mode của túi mù.
- Cập nhật:
  - [realtime-protocol.md](../features/realtime-protocol.md): cài đặt, `real_nickname`, `moderator.secret_mode`.
  - [truth-film.md](../features/truth-film.md).
  - [game-history.md](../features/game-history.md).
  - [shared-functions.md](../shared-functions.md).
  - [project-structure.md](../project-structure.md).
  - README.
