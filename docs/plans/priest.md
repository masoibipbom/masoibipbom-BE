# Kế hoạch: thêm Mục Sư

> **Trạng thái (2026-12-17): BE và FE đã code xong, chưa commit. Đã có video và ảnh thẻ. Còn chạy migration và thử trên iPhone.** Anh trai duyệt cả 9 đề xuất ngày 2026-12-17. Luật đang áp dụng nằm ở [game-rules.md](../game-rules.md#nước-thánh-của-mục-sư), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md); file này chỉ theo dõi phần còn lại.

Mô tả gốc anh trai đưa: Mục Sư, phe Dân, Thiện. "Bạn có thể vẩy nước thánh lên một người chơi. Nếu người đấy là Ma Sói, người đó chết; Nếu người đấy không phải Ma Sói, bạn chết."

Mã vai: `priest`. Lệnh: `priest_splash {target}`. Cutscene mới: `holy_water`.

## Luật đã chốt

Anh trai chốt ngày 2026-12-17:

1. Vẩy trong pha **thảo luận**. Chỉ máy của Mục Sư có khung này.
2. **Một lần cả ván.** Chưa dùng thì để dành cho ngày sau, máy không vẩy thay.
3. Trúng **Sói thật** thì người đó chết: Sói, Sói Pháp Sư, Sói Đầu Đàn, Bán sói đã hóa. Mọi người khác, kể cả Kẻ phản bội và Bán sói chưa hóa, thì **Mục Sư chết**.
4. Cả làng **chỉ được báo ai chết** vì nước thánh, không biết đó là Sói bị trúng hay Mục Sư vẩy trượt. Phòng bật lộ vai người chết thì vẫn thấy vai như thường.
5. Có **một video mới** dùng chung cho cả trúng lẫn trượt. Đồng hồ thảo luận dừng lúc chiếu, chiếu xong chạy tiếp phần còn lại.
6. Chết theo (người yêu, mục tiêu của Thợ săn) công bố **như lúc treo cổ**: chiếu tiếp `lover_died`, `hunter_shot`.
7. Làng treo Già làng thì Mục Sư **mất năng lực**, chưa vẩy thì không vẩy được nữa.
8. Chọn người rồi bấm Vẩy là gửi luôn, không hỏi lại.

## Đề xuất đã được duyệt

Claude suy ra từ luật của các vai hiện có, anh trai duyệt hết ngày 2026-12-17:

1. Tiên tri soi ra **Tốt** (theo chữ "Thiện" trong mô tả). Thám tử tính là phe Dân. Có thể là mục tiêu của Thợ săn người.
2. Không nằm trong bộ gợi ý, chủ phòng tự bật. Tính là một vai đặc biệt khi kiểm tra "còn ít nhất 1 Dân".
3. Được vẩy từ ngày 1. Không vẩy được chính mình hay người đã chết. Được vẩy người yêu của mình.
4. Có người chết là xét thắng ngay. Ví dụ còn 1 Sói và 3 người khác: vẩy trượt thì còn 1 Sói và 2 người, ván chơi tiếp; còn 1 Sói và 2 người khác mà vẩy trượt thì Sói thắng liền.
5. Chưa ai thắng thì thảo luận tiếp rồi bỏ phiếu như thường. Người vừa chết không được bỏ phiếu.
6. Chết vì nước thánh **không phải treo cổ**: Gã hề không thắng, Già làng không gây mất năng lực. Mục tiêu của Thợ săn người chết kiểu này thì Thợ săn người về phe Dân.
7. Ban ngày không gì chặn được nước thánh: Bảo vệ, bình cứu, bẫy đều không có tác dụng.
8. Sói Pháp Sư yểm không ảnh hưởng: vẩy trúng Dân đang bị yểm thì Mục Sư vẫn chết. Sói Pháp Sư chết vì nước thánh sau khi đã yểm thì bùa vẫn còn đêm đó; chết trước khi yểm thì mất lượt. Người bị yểm chết thì không được yểm lại người khác.
9. Quản trò đứng ngoài thấy Mục Sư đã vẩy ai. Mục Sư thấy mình đã dùng nước thánh hay chưa và đã vẩy ai.

## BE (đã xong)

- Luật, lệnh `priest_splash`, góc nhìn, đồng hồ, phim, lịch sử, `bindings/` và tài liệu đã có, kèm unit test và test chơi qua WebSocket.
- Migration [`20261217150000_add_priest.sql`](../../migrations/20261217150000_add_priest.sql) **chưa chạy** trên DB nào, test cần DB cũng chưa chạy.
- `HOLY_WATER_SECS` trong [game.rs](../../src/realtime/game.rs) là 11 giây, theo video thật dài 10,03 giây.

## FE (đã xong)

Nằm ở repo `masoibipbom-FE`, mô tả ở mục _Mục Sư vẩy nước thánh_ trong `docs/features/in-game.md` của repo đó.

## Anh trai cần chuẩn bị

| File | Ghi chú |
| --- | --- |
| `holy_water.mp4` | Đã có, 720×1280, 10,03 giây, 6,97 MB |
| `priest.webp` | Đã có, 1024×1536, 287 KB |

Prompt video: mục 5.16 của [cutscene-prompt.md](../cutscene-prompt.md).

Prompt thẻ, dán sau khối style và `LAYOUT` ở `docs/card-art-prompt.md` của FE. Nét riêng là bình nước bạc và tia nước vàng; không có quả cầu (Tiên tri) hay lọ thuốc, vạc (Phù thủy):

```text
SCENE: A solemn village priest in a long cream-white hooded robe with faded gold trim, face completely lost in the shadow of the hood, standing in front of the stone doorway of a small old mountain chapel at night. At chest height, in the center of the card, the left hand holds an ornate round silver flask; the right hand sweeps forward, scattering a bright arc of holy water across the upper half of the card, every droplet glowing soft gold (#F4C97A) in the dark. Where the droplets touch the cold mist, the mist burns away in thin pale steam. A row of small candles flickers on the stone ledge beside the door, the full moon behind the bell tower. Devout, brave, desperate, quiet, not gory.
```

Negative prompt thêm: `crystal orb, potion vials, cauldron, wand, wizard hat, weapon, wolf, readable symbols`.

## Thứ tự làm

1. ~~Anh trai duyệt 9 đề xuất.~~ Xong.
2. ~~BE: luật và test, realtime, lịch sử, migration, tài liệu.~~ Xong.
3. ~~FE: đồng bộ kiểu, khung vẩy, thông báo, phim, thư viện vai.~~ Xong.
4. Chơi thử: đã thử trên trình duyệt với BE không nối DB (2 ván, vẩy trúng và vẩy trượt). Chưa thử trên iPhone.
5. Chạy migration và test cần DB khi anh trai cho phép, rồi đưa BE và FE lên cùng lúc.

## Rủi ro

- **Dễ lộ vì ngồi cạnh nhau:** Mục Sư cầm máy chọn người giữa lúc cả làng đang nói chuyện, rồi ngay sau đó có người chết. Sói Pháp Sư cũng thao tác lúc này nên có thêm người để nghi, nhưng phòng không bật Sói Pháp Sư thì chỉ một người bấm máy.
- **Bấm nhầm là chết:** anh trai chọn không hỏi lại, nên chỉ có bước chọn tên rồi bấm Vẩy để chặn lỡ tay.
- **Cân bằng:** một lần vẩy đúng là Dân được thêm một mạng Sói mà không cần bỏ phiếu. Phòng chỉ có 1 Sói thì vẩy đúng là thắng ngay từ ngày 1.
- **Phải lên cùng lúc:** FE cũ không biết vai, lệnh, field và video mới.
