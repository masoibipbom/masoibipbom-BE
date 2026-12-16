# Luật chơi Ma Sói Bịp Bợm

> **Trạng thái: đang triển khai.** Anh trai đã chốt các luật dưới đây ngày 2026-12-14. Phần nào đã có trong mã xem mục [Trạng thái triển khai](#trạng-thái-triển-khai); phần còn lại vẫn là đặc tả.

## Bối cảnh

- Một nhóm bạn **ngồi chung một chỗ**, nói chuyện trực tiếp. Mỗi người dùng một điện thoại (iOS hoặc Android) để nhận vai, hành động ban đêm và bỏ phiếu. Game không có voice và không có chat tự gõ, chỉ có các câu chat mẫu bấm là gửi cho cả phòng (anh trai chốt ngày 2026-12-15): [quick-chat.md](features/quick-chat.md).
- "Bịp Bợm" là tên game. Cơ chế riêng so với Ma Sói thường: [linh cảm của làng](features/village-hunch.md) mỗi sáng và [cuốn phim sự thật](features/truth-film.md) khi hết ván (anh trai chốt ngày 2026-12-15).

## Phòng

| Quy tắc | Giá trị |
| --- | --- |
| Số người chơi | 5..=15, không tính quản trò đứng ngoài |
| Vào phòng | Mã phòng 6 chữ số hoặc quét QR. Không có danh sách phòng công khai |
| Danh tính | Chỉ cần nhập nickname (1..=10 ký tự), không cần đăng nhập |

## Quản trò

Người tạo phòng là **chủ phòng** và chọn một trong các chế độ sau:

| Chế độ | Có chơi không | Thấy thông tin bí mật | Quyền |
| --- | --- | --- | --- |
| Quản trò chơi cùng | Có | Không | Toàn quyền điều khiển luồng chơi: chuyển pha, gia hạn hoặc bỏ qua đồng hồ, kick (chỉ ở lobby), kết thúc ván, đổi cài đặt, tạm dừng hoặc tiếp tục |
| Quản trò đứng ngoài | Không | Thấy tất cả | Như trên |
| Máy làm quản trò (**mặc định**) | Chủ phòng vẫn chơi | Không | Hệ thống tự chuyển pha theo đồng hồ. Chủ phòng chỉ được bỏ qua hoặc gia hạn pha thảo luận và bỏ phiếu, bấm chơi tiếp khi có người rớt mạng, và kết thúc ván |

- Quyền quản trò có thể nhượng cho người khác.
- Đồng hồ luôn chạy ở mọi chế độ. Giới hạn chỉnh giờ: bước đêm 10–120 giây, thảo luận 30 giây–15 phút, bỏ phiếu 10–120 giây; mỗi lần gia hạn 1–300 giây.
- Quản trò là người mà rớt mạng thì **máy tự lên làm quản trò**. Khi người đó vào lại thì lấy lại quyền ngay.

## Vai và chia vai

Bộ vai: Sói, Dân, Tiên tri, Bảo vệ, Phù thủy, Thợ săn, Cupid, Bán sói (thêm ngày 2026-12-14), Gã hề, Kẻ phản bội, Người nuôi gấu, Già làng (thêm ngày 2026-12-15), Kẻ thổi sáo (thêm ngày 2026-12-16). Luật từng vai ở bảng dưới.

- Bán sói, Gã hề, Kẻ phản bội, Người nuôi gấu, Già làng và Kẻ thổi sáo **không có trong bộ gợi ý**: chủ phòng tự bật như một vai đặc biệt. Các vai này tính là vai đặc biệt khi kiểm tra "còn ít nhất 1 Dân", **không** tính vào số Sói.

- Số Sói mặc định: 5–6 người có 1 Sói, 7–10 người có 2 Sói, 11–15 người có 3 Sói.
- Chủ phòng được **tự chọn số Sói** (anh trai chốt ngày 2026-12-15), từ 1 tới **ít hơn một nửa** số người chơi: 5–6 người tối đa 2, 7–8 người 3, 9–10 người 4, 11–12 người 5, 13–14 người 6, 15 người 7. Ví dụ 6 người, 2 Sói: thêm Tiên tri, Bảo vệ, Phù thủy và 1 Dân. Đã chọn thì số Sói giữ nguyên khi số người thay đổi; vượt mức thì báo `invalid_settings` lúc bấm bắt đầu. Bấm "Dùng bộ gợi ý" thì số Sói cũng về tự động.
- Hệ thống gợi ý bộ vai theo số người (bảng dưới). Chủ phòng bật/tắt từng vai đặc biệt. Chỗ còn thiếu tự điền Dân.
- Chủ phòng được **bật thêm** vai ngoài bộ gợi ý, nhưng phải **còn ít nhất 1 Dân**: số Sói + số vai đặc biệt ≤ số người − 1. Vi phạm thì báo lỗi `invalid_settings` **lúc bấm bắt đầu**. Lúc bật/tắt vai thì luôn được nhận, vì số người còn thay đổi.
- Ở lobby, khi số người thay đổi:
  - Chủ phòng **chưa chỉnh tay** bộ vai thì bộ vai tự cập nhật theo gợi ý.
  - Chủ phòng **đã chỉnh tay** thì giữ nguyên lựa chọn, chỉ kiểm tra hợp lệ lúc bấm bắt đầu.
  - Chủ phòng bấm **"Dùng bộ gợi ý"** thì quay lại chế độ tự cập nhật.
- Lobby chưa đủ 5 người chơi thì hiển thị bộ gợi ý của 5 người.

Bộ vai gợi ý:

| Số người | Sói | Vai đặc biệt | Dân |
| --- | --- | --- | --- |
| 5 | 1 | Tiên tri, Bảo vệ | 2 |
| 6 | 1 | Tiên tri, Bảo vệ, Phù thủy | 2 |
| 7 | 2 | Tiên tri, Bảo vệ, Phù thủy | 2 |
| 8 | 2 | Tiên tri, Bảo vệ, Phù thủy, Thợ săn | 2 |
| 9 | 2 | Đủ 5 vai (thêm Cupid) | 2 |
| 10 | 2 | Đủ 5 vai | 3 |
| 11–15 | 3 | Đủ 5 vai | 3–7 |

| Vai | Luật |
| --- | --- |
| Sói | Các Sói thấy lựa chọn của nhau và **phải thống nhất** cùng một mục tiêu mới được xác nhận. Tất cả Sói còn sống chọn trùng một người thì mục tiêu được chốt ngay, không cần bấm xác nhận thêm. Hết giờ mà chưa thống nhất thì đêm đó không ai bị cắn. Sói **được** cắn một Sói, kể cả chính mình |
| Tiên tri | Mỗi đêm soi 1 người, chỉ biết người đó **Tốt** hay **Xấu** (Sói là Xấu). Biết kết quả **ngay khi gửi**. **Không** được soi chính mình. Hết giờ mà chưa soi thì máy soi ngẫu nhiên một người còn sống, trừ chính mình và trừ người vừa soi đêm ngay trước; kết quả có khi bước kết thúc (anh trai chốt ngày 2026-12-16) |
| Bảo vệ | Mỗi đêm bảo vệ 1 người, được tự bảo vệ, **không** được bảo vệ cùng một người 2 đêm liền. Chỉ so với đêm ngay trước. Chỉ chặn Sói cắn, **không chặn độc**. Hết giờ mà chưa chọn thì máy bảo vệ ngẫu nhiên một người còn sống, có thể là chính Bảo vệ, trừ người vừa bảo vệ đêm ngay trước (anh trai chốt ngày 2026-12-16) |
| Phù thủy | Có 1 bình cứu và 1 bình độc cho cả ván. Được biết ai vừa bị Sói cắn, **kể cả khi Bảo vệ đã đỡ đúng người đó** (nên có thể dùng phí bình cứu). Mặc định vẫn biết ai bị cắn sau khi đã dùng bình cứu; phòng có tùy chọn tắt điều này. Được dùng cả 2 bình trong cùng 1 đêm. Được tự cứu, **không** được tự đầu độc |
| Thợ săn | Chết vì **bất kỳ lý do gì** thì **bắt buộc** bắn 1 người, có 20 giây. Hết giờ mà chưa chọn thì hệ thống chọn ngẫu nhiên |
| Cupid | Đêm 1 ghép 2 người yêu, được ghép chính mình. Hết giờ mà chưa ghép thì máy ghép ngẫu nhiên 2 người khác nhau trong số người còn sống, có thể gồm Cupid. Hai người yêu biết nhau là ai nhưng không biết vai của nhau. Cupid biết cặp đôi gồm ai, kể cả khi máy ghép. Một người chết thì người kia chết theo |
| Dân | Không có hành động |
| Bán sói | Bắt đầu thuộc **phe Dân**, ban đêm chỉ nhận thao tác giả. Bị Sói cắn mà **không** được Bảo vệ đỡ hay Phù thủy cứu thì **không chết** mà **hóa Sói**: từ đêm sau thức dậy cùng bầy Sói, phải thống nhất mục tiêu cùng bầy, thuộc phe Sói và được tính là Sói khi kiểm tra thắng. Đêm hóa Sói, cả làng chỉ thấy không ai chết. Sáng hôm sau Bán sói được báo mình đã hóa Sói kèm danh sách đồng đội, các Sói thấy người này trong bầy. Tiên tri soi trước khi hóa ra **Tốt**, sau khi hóa ra **Xấu**. Phù thủy vẫn được biết ai bị cắn như thường. Đã hóa Sói mà bị bầy cắn tiếp thì chết như Sói thường. Cùng đêm bị cắn và bị đầu độc thì chết, không hóa Sói (Claude chọn, anh trai chưa duyệt) |
| Gã hề | Chơi một mình, không thuộc phe nào. Ban đêm chỉ nhận thao tác giả, Tiên tri soi ra **Tốt**. **Bị làng treo cổ thì thắng một mình và ván kết thúc ngay**, kể cả ngày đầu. Chết kiểu khác (bị cắn, đầu độc, Thợ săn bắn, chết theo người yêu bị treo) thì không thắng. Anh trai chốt ngày 2026-12-15 |
| Kẻ phản bội | Thắng cùng **phe Sói**, kể cả khi đã chết. **Không** thức dậy cùng Sói và không được cắn, ban đêm chỉ nhận thao tác giả. Biết ai là Sói (kể cả Bán sói đã hóa, ngay từ sáng hôm hóa), nhưng **Sói không biết** ai là Kẻ phản bội, nên có thể cắn nhầm. Tiên tri soi ra **Tốt**. Anh trai chốt ngày 2026-12-15 |
| Người nuôi gấu | Phe Dân, ban đêm chỉ nhận thao tác giả. Mỗi sáng, nếu một trong **đúng hai ghế sát bên** là Sói còn sống thì cả làng được báo **gấu gầm**, không kèm tên ai. Ghế là thứ tự vào phòng (ghế cuối sát ghế đầu), mọi người tự ngồi theo số ghế trên màn hình. Quản trò đứng ngoài không chiếm ghế: hai người chơi hai bên quản trò được tính là sát nhau. Ghế sát bên đã chết thì bên đó không tính, **không** xét sang người kế tiếp. Kẻ phản bội ngồi sát bên thì gấu không gầm; Bán sói vừa hóa Sói trong đêm thì được tính là Sói ngay sáng đó. Gấu xét lúc trời sáng, sau khi tính người chết trong đêm và **trước** khi Thợ săn bắn; Người nuôi gấu chết trong đêm đó thì không gầm. Gấu không gầm thì không báo gì. Anh trai chốt ngày 2026-12-15 |
| Già làng | Phe Dân, ban đêm chỉ nhận thao tác giả. Sống sót qua **lần bị Sói cắn trúng đầu tiên**: được Bảo vệ đỡ hay Phù thủy cứu thì chưa tính là trúng. Đêm đó cả làng thấy không ai chết, sáng hôm sau Già làng được **báo riêng**. Lần cắn trúng thứ hai thì chết. Cùng đêm bị cắn lần đầu và bị đầu độc thì chết vì độc. **Bị làng treo cổ** thì Tiên tri, Bảo vệ, Phù thủy, Thợ săn và Người nuôi gấu **mất năng lực tới hết ván**, cả làng được báo kể cả khi phòng tắt lộ vai người chết. Mất năng lực được tính **trước** khi xử lý chết dây chuyền, nên Thợ săn là người yêu của Già làng chết theo thì không được bắn. Chết vì độc, bị Thợ săn bắn hay chết theo người yêu bị treo thì **không** phạt. Anh trai chốt ngày 2026-12-15 |
| Kẻ thổi sáo | Chơi một mình, không thuộc phe nào. Mỗi đêm, sau Tiên tri, mê hoặc **2 người** còn sống, chưa bị mê hoặc, không phải chính mình; chỉ còn 1 người như vậy thì chọn 1. Hết giờ mà chưa chọn thì máy chọn ngẫu nhiên. Trời sáng, người bị mê hoặc được **báo riêng** và thấy danh sách mọi người đã bị mê hoặc, nhưng không biết ai là Kẻ thổi sáo; cả làng không được báo gì. Mê hoặc không chặn được (Bảo vệ, Phù thủy), không hết, và không đổi vai hay năng lực. **Thắng một mình** khi còn sống và mọi người khác còn sống đều đã bị mê hoặc. Chết ngay trong đêm thì những người vừa chọn vẫn bị mê hoặc. Tiên tri soi ra **Tốt**. Anh trai chốt ngày 2026-12-16 |

**Mất năng lực** (sau khi Già làng bị treo): bước đêm của vai đó vẫn chạy, người giữ vai nhận thao tác giả như mọi người nên nhịp ván không đổi. Tiên tri vẫn xem lại được các kết quả đã soi. Phù thủy không dùng được bình nào và không còn thấy ai bị cắn. Thợ săn chết thì không bắn. Người nuôi gấu không gầm nữa. Cupid, Bán sói, Kẻ phản bội và Kẻ thổi sáo không bị ảnh hưởng.

## Luồng một ván

1. **Chia vai**: mỗi người xem vai của mình rồi bấm sẵn sàng. Đủ người sẵn sàng thì sang đêm ngay; tối đa **30 giây**.
2. **Đêm**: gọi lần lượt Cupid (chỉ đêm 1) → Bảo vệ → Sói → Phù thủy → Tiên tri → Kẻ thổi sáo.
   - Ban đêm **ai cũng phải bấm** trên điện thoại. Người không có hành động thật thì nhận một thao tác giả, để không ai đoán được vai qua việc người khác đang cầm máy. Thao tác giả là chọn người mình nghi ngờ; sáng ra cả làng biết **ai bị nghi nhất** (không có số phiếu), chủ phòng tắt được: [village-hunch.md](features/village-hunch.md).
   - Danh sách mục tiêu trên màn hình **giống nhau cho mọi người**: tất cả người còn sống, kể cả chính mình. Chọn sai luật thì bị từ chối.
   - Mỗi người chỉ gửi **1 lần** mỗi bước. Riêng Sói được đổi lựa chọn tới khi hết giờ.
   - Hết giờ mà chưa gửi thì Sói, Phù thủy và thao tác giả coi như bỏ qua; Cupid, Bảo vệ, Tiên tri và Kẻ thổi sáo thì **máy chọn ngẫu nhiên thay**. Quản trò bỏ qua bước cũng xử lý như hết giờ. Máy không chọn thay người đã chết hoặc đã mất năng lực.
3. **Sáng**: công bố ai chết, **không** nói nguyên nhân. Thợ săn chết thì bắn ngay lúc này.
4. **Thảo luận**: mọi người nói chuyện trực tiếp với nhau.
5. **Bỏ phiếu**:
   - Phiếu **công khai theo thời gian thực**: ai cũng thấy ai đang vote ai và đổi phiếu.
   - Được quyền không vote.
   - Người có **nhiều phiếu nhất, tối thiểu 1 phiếu**, bị treo.
   - **Hòa phiếu thì không ai bị treo.**
   - **Không** được vote chính mình.
   - Pha bỏ phiếu chỉ kết thúc khi hết giờ, kể cả khi mọi người đã vote.
   - Người bị treo là Thợ săn thì bắn ngay, rồi mới kiểm tra thắng.
   - Người bị treo là Gã hề thì ván kết thúc ngay. Người yêu vẫn chết theo, nhưng nếu người yêu là Thợ săn thì **không** được bắn.
   - Người bị treo là Già làng thì phe Dân mất năng lực tới hết ván, trước khi xử lý người yêu chết theo.
6. Kiểm tra điều kiện thắng sau mỗi lần có người chết. Nếu chưa ai thắng thì quay lại bước 2.

Người chết lúc trời sáng được công bố **theo thứ tự ghế**, kể cả người yêu chết theo, để thứ tự không làm lộ ai chết vì ai.

Thời gian mặc định (chủ phòng chỉnh được): mỗi bước đêm 25 giây, thảo luận 3 phút, bỏ phiếu 30 giây.

Đồng hồ của mỗi pha chỉ bắt đầu chạy khi cutscene chiếu xong; lệnh gửi trong lúc chiếu vẫn được nhận. Pha sáng kéo dài bằng video công bố + 5 giây (anh trai chốt ngày 2026-12-14).

## Lộ vai và thông tin

- Có tùy chọn phòng **lộ vai người chết**, mặc định **không lộ**. Khi bật, chỉ lộ **vai** của người chết, ngay lúc công bố. Không lộ người đó có phải người yêu hay không.
- Người chết **không** được xem vai của người khác. Hết ván thì mọi người thấy hết vai và xem lại toàn bộ diễn biến thật: [truth-film.md](features/truth-film.md).
- Bán sói đã hóa Sói được hiển thị là **"Bán sói (đã hóa Sói)"** khi lộ vai người chết và lúc hết ván; chưa hóa thì hiển thị "Bán sói" (anh trai chốt ngày 2026-12-14).
- Làng treo Già làng thì cả làng biết phe Dân đã mất năng lực, nên biết người vừa bị treo là Già làng, kể cả khi phòng tắt lộ vai người chết (anh trai chốt ngày 2026-12-15).

## Điều kiện thắng

| Phe | Thắng khi |
| --- | --- |
| Dân | Hết Sói, kể cả Sói đang là người yêu |
| Sói (gồm Kẻ phản bội) | Số Sói còn sống ≥ số người **không phải Sói** còn sống |
| Cặp đôi khác phe (1 Sói + 1 người không phải Sói) | Chỉ còn 2 người họ sống. **Cupid thắng cùng**, kể cả khi Cupid đã chết |
| Gã hề | Chính Gã hề bị làng treo cổ. Chỉ một mình Gã hề thắng, người yêu và Cupid cũng thua |
| Kẻ thổi sáo | Kẻ thổi sáo còn sống và mọi người khác còn sống đều đã bị mê hoặc, kể cả khi chỉ còn một mình. Chỉ một mình Kẻ thổi sáo thắng |

- Phe của mỗi người tính theo **vai hiện tại**: Bán sói đã hóa Sói được tính là Sói, kể cả khi xét cặp đôi cùng phe hay khác phe (anh trai chốt ngày 2026-12-14). Ví dụ Bán sói ghép với một Dân, sau đó hóa Sói, thì từ lúc đó thành cặp đôi khác phe.
- **Cặp đôi cùng phe** (2 người không phải Sói, hoặc 2 Sói): vẫn thuộc phe gốc và thắng cùng phe gốc, chỉ thêm luật một người chết thì người kia chết theo. Cupid vẫn thuộc phe Dân.
- **Cặp đôi khác phe** là phe thứ ba, gồm 2 người yêu và Cupid.
  - Khi đếm để kiểm tra Dân thắng hay Sói thắng, vẫn tính theo **vai gốc**: người yêu là Sói vẫn thức dậy cùng Sói và vẫn được tính là Sói.
  - Dân thắng hay Sói thắng thì 2 người yêu và Cupid đều **thua**, không nằm trong danh sách người thắng.
- Chỉ kiểm tra điều kiện thắng **sau khi đã xử lý hết các cái chết dây chuyền**: người yêu chết theo, Thợ săn bắn.
- Nếu nhiều phe cùng thỏa điều kiện thì ưu tiên: **Gã hề > Kẻ thổi sáo > Cặp đôi > Sói > Dân**.
- Gã hề còn sống được đếm là người **không phải Sói**, ví dụ còn 1 Sói và 1 Gã hề thì Sói thắng. Dân thắng thì Gã hề **thua**, dù còn sống. Khi xét cặp đôi, Gã hề cũng là người không phải Sói: ghép với Sói thì thành cặp đôi khác phe và thắng theo luật cặp đôi như thường.
- Kẻ phản bội (anh trai chốt ngày 2026-12-15):
  - Khi đếm "số Sói còn sống ≥ số người còn lại", Kẻ phản bội tính vào bên **người còn lại**, ví dụ còn 1 Sói và 1 Kẻ phản bội thì Sói thắng.
  - Sói thắng thì Kẻ phản bội thắng cùng, kể cả khi đã chết. Hết Sói thì Dân thắng và Kẻ phản bội **thua**, dù còn sống.
  - Bị Cupid ghép đôi thì **ai theo phe nấy**, không bao giờ thành cặp đôi khác phe. Ghép với Sói thì cả hai thắng cùng phe Sói. Ghép với người không phải Sói thì mỗi người thắng thua theo phe mình, chỉ thêm luật chết theo nhau; Cupid vẫn thắng cùng Dân.
- Kẻ thổi sáo (anh trai chốt ngày 2026-12-16):
  - Được đếm là người **không phải Sói**. Hết Sói mà chưa mê hoặc đủ người thì Dân thắng, Kẻ thổi sáo **thua** dù còn sống.
  - Bị Cupid ghép đôi thì **ai theo phe nấy** như Kẻ phản bội, không bao giờ thành cặp đôi khác phe. Kẻ thổi sáo thắng thì người yêu không thắng cùng.
- Sói chỉ thắng khi còn **ít nhất 1 Sói** sống.
- Mọi người còn lại cùng chết một lúc thì **không ai thắng**.
- Phe thắng thì **mọi thành viên** của phe đều thắng, kể cả người đã chết.

## Mất kết nối và sự cố

- Một người chơi rớt mạng giữa ván thì **ván tạm dừng** chờ người đó vào lại. Chủ phòng có nút **chơi tiếp**, kể cả khi máy đang làm quản trò. Người rớt mạng tới lượt mà chưa hành động thì xử lý như hết giờ.
- Nếu chính chủ phòng rớt mạng, máy lên làm quản trò. Khi ván đang tạm dừng, **quá bán số người đang kết nối** bấm "chơi tiếp" thì ván chạy tiếp.
- Chỉ người **còn sống** rớt mạng mới làm ván tạm dừng. Riêng Thợ săn đã chết nhưng đang tới lượt bắn thì vẫn làm ván tạm dừng. Sau khi chơi tiếp, có người còn sống **mới** rớt mạng thì ván tạm dừng lại; danh sách tạm dừng liệt kê mọi người đang rớt mạng (anh trai chốt ngày 2026-12-14). Chi tiết giao thức: [realtime-protocol.md](features/realtime-protocol.md#hành-vi-đã-triển-khai-m32).
- Trạng thái ván nằm trong RAM. Server khởi động lại thì **mất ván đang chơi**; anh trai đã chấp nhận điều này.

## Âm thanh và cutscene

- **Máy nào cũng phát đầy đủ** lời dẫn, nhạc và tiếng video. Mỗi người tự chỉnh âm lượng.
- Cutscene là video MP4 (H.264 + AAC), dọc 720×1280, 30fps, dài 5–10 giây, bật faststart, dưới 4 MB/file. Anh trai tự tạo video. Video không được lộ thông tin bí mật, ví dụ không có video riêng cho "chết vì độc".
- Có 14 cutscene, gồm cả `no_winner` cho ván không ai thắng, `win_jester` cho Gã hề (thêm ngày 2026-12-15) và `win_piper` cho Kẻ thổi sáo (thêm ngày 2026-12-16, chưa có video). Phong cách điện ảnh chân thực, tông đêm xanh lam + ngày vàng hổ phách, chỉ có nhạc và tiếng động, không lời (anh trai chốt ngày 2026-12-14). Bộ nhận diện và prompt từng video: [cutscene-prompt.md](cutscene-prompt.md).
- `lover_died` chỉ phát ban ngày, sau khi treo cổ hoặc sau phát bắn của Thợ săn. Buổi sáng không phát, để không lộ cặp đôi (anh trai chốt ngày 2026-12-14).

## Trạng thái triển khai

Lộ trình anh trai chốt ngày 2026-12-14:

| Mốc | Nội dung | Trạng thái |
| --- | --- | --- |
| M1 | Bộ máy luật thuần trong [src/domain/game/](../src/domain/game/), chỉ có unit test | Xong |
| M2 | Phòng trong RAM, HTTP, WebSocket lobby; gỡ API rooms cũ | Xong: M2.1 (HTTP, phòng trong RAM, gỡ API cũ) và M2.2 (WebSocket lobby, xem [realtime-protocol.md](features/realtime-protocol.md#hành-vi-đã-triển-khai-m22)) |
| M3 | Vòng lặp ván qua WebSocket: pha, đồng hồ, cutscene, tạm dừng | Xong: M3.1 (bắt đầu ván, đồng hồ, mọi pha và lệnh trong ván, cutscene, góc nhìn riêng, `return_to_lobby`; xem [M3.1](features/realtime-protocol.md#hành-vi-đã-triển-khai-m31)) và M3.2 (tạm dừng khi rớt mạng, quyền quản trò, `vote_resume`; xem [M3.2](features/realtime-protocol.md#hành-vi-đã-triển-khai-m32)) |
| M4 | Lưu lịch sử ván vào Postgres | Xong: tóm tắt ván, người chơi và nhật ký diễn biến, chưa có API đọc (xem [game-history.md](features/game-history.md)) |

Đã có trong mã (M1.1):

- Cài đặt phòng và giới hạn từng trường: `RoomSettings::apply` trong [settings.rs](../src/domain/game/settings.rs).
  - Nhận `members` là số người trong phòng, **tính cả chủ phòng**. Số người chơi do `player_count` tính, bỏ quản trò đứng ngoài.
  - Kiểm tra toàn bộ thay đổi rồi mới ghi. Có lỗi thì cài đặt giữ nguyên, không ghi một nửa.
  - Đổi chế độ quản trò có thể làm đổi số người chơi, nên giới hạn `max_players` được kiểm tra theo chế độ mới.
  - Bộ vai không bị kiểm tra lúc chỉnh.
- Bảng số Sói mặc định, mức tối đa và bộ vai gợi ý: `wolves_for`, `max_wolves_for`, `suggested_roles`. Số chủ phòng chọn: `RoomSettings::wolves`. Dưới 5 người dùng mức của 5 người.
- Kiểm tra bộ vai lúc bắt đầu (đủ 5 người, không vượt `max_players`, Sói ít hơn một nửa, còn ít nhất 1 Dân): `RoomSettings::role_setup`. Kết quả `RoleSetup::deck()` là danh sách vai chưa xáo, đủ cho mọi người chơi.
- Vai và phe Tốt/Xấu: [role.rs](../src/domain/game/role.rs).
- Lỗi của bộ máy luật: `GameError` trong [mod.rs](../src/domain/game/mod.rs). Lớp realtime ([room.rs](../src/realtime/room.rs)) đổi sang `code` lỗi như sau:

| `GameError` | `code` |
| --- | --- |
| `SettingOutOfRange`, `MaxPlayersBelowPlayerCount`, `NoVillagerLeft`, `TooManyWolves` | `invalid_settings` |
| `NotEnoughPlayers` | `not_enough_players` |
| `InvalidPhase` | `invalid_phase` |
| `NotYourTurn` | `not_your_turn` |
| `AlreadySubmitted` | `already_submitted` |
| `TargetNotAlive`, `TargetIsSelf`, `GuardRepeatTarget`, `PotionUsed`, `NothingToSave`, `LoversMustDiffer`, `CharmCount`, `AlreadyCharmed` | `invalid_target` |

Đã có trong mã (M1.2, M1.3):

- `PlayerId` bọc UUID: [player.rs](../src/domain/game/player.rs).
- Trạng thái ván `Game` trong [state.rs](../src/domain/game/state.rs):
  - `Game::start(players, settings, rng)` kiểm tra bộ vai bằng `role_setup`, xáo vai bằng `rand`, rồi vào pha xem vai. `players` chỉ gồm người chơi (không có quản trò đứng ngoài), theo thứ tự ghế, không trùng nhau; bên gọi phải bảo đảm điều này.
  - `phase()` trả pha hiện tại; `Phase::kind()` khớp `phase.kind` của giao thức (trừ `lobby`, thuộc phòng chứ không thuộc ván).
  - Đọc trạng thái: vai, còn sống, người yêu, bình thuốc Phù thủy, người Bảo vệ đêm trước, kết quả soi, `last_deaths` (người chết ở lần công bố gần nhất).
- Bộ máy pha trong [flow.rs](../src/domain/game/flow.rs). Bộ máy luật **không có đồng hồ**: lớp realtime (M3) giữ đồng hồ và gọi các hàm sau.
  - `advance(rng)`: kết thúc pha hoặc bước hiện tại, khi hết giờ hoặc khi `phase_complete()` báo xong sớm. Trả danh sách `GameEvent` để lớp realtime chọn cutscene. Ở `GameOver` thì trả `InvalidPhase`.
  - `phase_complete()`: đúng khi mọi người đã sẵn sàng (xem vai) hoặc bước đêm đã xong. Thảo luận, bỏ phiếu và pha sáng luôn trả `false`, vì chỉ kết thúc theo giờ hoặc theo lệnh quản trò.
  - `mark_ready`, `cast_vote`, `hunter_shoot`, `end_game`: lệnh của người chơi và quản trò. `end_game` kết thúc ván, không ai thắng.
  - Hằng số thời gian: `ROLE_REVEAL_SECS = 30`, `HUNTER_SHOT_SECS = 20`.
  - Thứ tự pha: xem vai → đêm → sáng → (Thợ săn) → thảo luận → bỏ phiếu → (Thợ săn) → đêm… Sau mỗi lần có người chết (kể cả chết dây chuyền và phát bắn của Thợ săn) mới kiểm tra thắng.
  - Người chết đi qua một hàng đợi: người yêu còn sống chết theo, Thợ săn chết thì phải bắn. Hết giờ mà Thợ săn chưa bắn thì máy chọn ngẫu nhiên một người còn sống.
  - Gã hề thắng được xử lý ngay lúc tổng kết phiếu (`resolve_vote`), không qua `check_win()`, vì chỉ lúc đó mới biết ai bị treo.
  - Treo Già làng: `resolve_vote` bật `powers_lost` **trước** khi gọi `kill`, nên trong cùng hàng đợi Thợ săn chết theo đã không còn quyền bắn. `Game::has_power(role)` trả `false` cho các vai có `Role::loses_power_when_elder_lynched()` khi `powers_lost` đang bật.
  - Phe Sói khi xét thắng là `Seat::sides_with_wolves()` (Sói, Bán sói đã hóa, Kẻ phản bội); đếm số Sói vẫn dùng `Seat::is_wolf()`. `cross_faction_lovers()` luôn trả `None` khi một người yêu có `Role::pairs_without_third_party()` (Kẻ phản bội, Kẻ thổi sáo).
  - Kẻ thổi sáo được xét đầu tiên trong `check_win()`; Gã hề vẫn đứng trước vì đã kết thúc ván trong `resolve_vote`.
  - `check_win()` theo mục [Điều kiện thắng](#điều-kiện-thắng). `GameResult.winner = None` nghĩa là không ai thắng.
- Ban đêm trong [night.rs](../src/domain/game/night.rs):
  - Bước của vai có trong ván **luôn chạy**, kể cả khi người giữ vai đã chết; Cupid chỉ chạy đêm 1.
  - `night_prompt(player)`: prompt của từng người còn sống. Người không giữ vai của bước đó, hoặc giữ vai nhưng đã mất năng lực, nhận `Decoy`. `targets` luôn là mọi người còn sống. `bitten` chỉ có ở prompt Phù thủy, `wolf_choices` chỉ có ở prompt Sói, `charm_count` chỉ có ở prompt Kẻ thổi sáo.
  - `submit_night_action`: kiểm tra đúng pha, đúng lượt, mục tiêu hợp lệ. Kết quả soi được ghi ngay. Bình thuốc bị đánh dấu đã dùng ngay khi Phù thủy gửi.
  - Hết bước: Cupid chưa ghép thì máy ghép ngẫu nhiên; Bảo vệ, Tiên tri, Kẻ thổi sáo còn sống, còn năng lực mà chưa gửi thì máy chọn thay (`actor_is_idle`, `random_alive_except`); Sói chưa thống nhất thì không ai bị cắn. Không có dấu hiệu nào trong nhật ký hay phim cho biết lựa chọn của ba vai này là do máy.
  - Tổng kết đêm: người bị cắn chết nếu không được Bảo vệ đỡ và không được Phù thủy cứu, trừ Bán sói chưa hóa (hóa Sói) và Già làng chưa từng bị cắn trúng (sống sót); người bị đầu độc luôn chết; sau đó xử lý người yêu chết theo. `DeathCause` chỉ dùng nội bộ, không được gửi cho client.
  - Mê hoặc: lựa chọn nằm ở `Night::piper_targets()` tới lúc tổng kết đêm mới ghi vào `Seat::charmed`, nên không ai thấy trước khi trời sáng. Số người mỗi đêm là `CHARMS_PER_NIGHT`.
  - Gấu gầm (`Game::bear_growl()`) được tính sau khi xử lý người chết trong đêm, giữ tới khi đêm sau bắt đầu (`begin_night` tắt). Ghế sát bên là chỉ số liền trước và liền sau trong `seats`, vòng tròn.

M1 đã xong. Phòng, kết nối (M2), đồng hồ, góc nhìn riêng trong `state`, tạm dừng khi rớt mạng và quyền quản trò (M3) nằm ở [src/realtime/](../src/realtime/).
