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

Bộ vai: Sói, Dân, Tiên tri, Bảo vệ, Phù thủy, Thợ săn, Cupid, Bán sói (thêm ngày 2026-12-14), Gã hề, Kẻ phản bội, Người nuôi gấu, Già làng (thêm ngày 2026-12-15), Kẻ thổi sáo, Thợ săn quái thú, Thợ săn người, Thám tử (thêm ngày 2026-12-16), Sói Pháp Sư, Sói Đầu Đàn, Mục Sư (thêm ngày 2026-12-17). Luật từng vai ở bảng dưới.

- Bán sói, Gã hề, Kẻ phản bội, Người nuôi gấu, Già làng, Kẻ thổi sáo, Thợ săn quái thú, Thợ săn người, Thám tử và Mục Sư **không có trong bộ gợi ý**: chủ phòng tự bật như một vai đặc biệt. Các vai này tính là vai đặc biệt khi kiểm tra "còn ít nhất 1 Dân", **không** tính vào số Sói.
- Sói Pháp Sư và Sói Đầu Đàn cũng không có trong bộ gợi ý, chủ phòng tự bật. Hai vai này **nằm trong số Sói**, thay chỗ Sói thường: phòng 3 Sói bật cả hai thì có 1 Sói thường, 1 Sói Pháp Sư, 1 Sói Đầu Đàn. Không chiếm chỗ của Dân và không tính vào số vai đặc biệt. Bật nhiều hơn số Sói thì báo `invalid_settings` lúc bấm bắt đầu (anh trai chốt ngày 2026-12-17).

- Số Sói mặc định: 5–6 người có 1 Sói, 7–10 người có 2 Sói, 11–15 người có 3 Sói.
- Chủ phòng được **tự chọn số Sói** (anh trai chốt ngày 2026-12-15), từ 1 tới **ít hơn một nửa** số người chơi: 5–6 người tối đa 2, 7–8 người 3, 9–10 người 4, 11–12 người 5, 13–14 người 6, 15 người 7. Ví dụ 6 người, 2 Sói: thêm Tiên tri, Bảo vệ, Phù thủy và 1 Dân. Đã chọn thì số Sói giữ nguyên khi số người thay đổi; vượt mức thì báo `invalid_settings` lúc bấm bắt đầu. Bấm "Dùng bộ gợi ý" thì số Sói cũng về tự động.
- Hệ thống gợi ý bộ vai theo số người (bảng dưới). Chủ phòng bật/tắt từng vai đặc biệt. Chỗ còn thiếu tự điền Dân.
- Chủ phòng được **bật thêm** vai ngoài bộ gợi ý, nhưng phải **còn ít nhất 1 Dân**: số Sói + số vai đặc biệt ≤ số người − 1. Vi phạm thì báo lỗi `invalid_settings` **lúc bấm bắt đầu**. Lúc bật/tắt vai thì luôn được nhận, vì số người còn thay đổi.
- Ở lobby, khi số người thay đổi:
  - Chủ phòng **chưa chỉnh tay** bộ vai thì bộ vai tự cập nhật theo gợi ý.
  - Chủ phòng **đã chỉnh tay** thì giữ nguyên lựa chọn, chỉ kiểm tra hợp lệ lúc bấm bắt đầu.
  - Chủ phòng bấm **"Dùng bộ gợi ý"** thì quay lại chế độ tự cập nhật.
- Lobby chưa đủ 5 người chơi thì hiển thị bộ gợi ý của 5 người.
- Túi mù bốc ra mode [Sói Đầu Đàn đơn độc](features/lone-alpha-mode.md) thì bộ vai bị thay bằng 1 Sói Đầu Đàn, 1 Mục Sư, còn lại là Dân. Bộ vai của chủ phòng vẫn phải hợp lệ thì mới bắt đầu được (anh trai chốt ngày 2026-12-18).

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
| Sói | Các Sói thấy lựa chọn của nhau. Tất cả Sói còn sống chọn trùng một người thì mục tiêu được chốt ngay, không cần bấm xác nhận thêm. Hết giờ mà còn lệch thì người **nhiều phiếu nhất** bị cắn, **hòa thì máy chọn ngẫu nhiên** trong những người đang hòa; không Sói nào chọn thì không ai bị cắn. Chi tiết ở mục [Bầy Sói bỏ phiếu](#bầy-sói-bỏ-phiếu). Sói **được** cắn một Sói, kể cả chính mình. Cả bầy biết ai là Sói Pháp Sư, ai là Sói Đầu Đàn và ai đang bị yểm |
| Sói Pháp Sư | Là Sói: thức dậy, cắn và thắng cùng bầy. Tiên tri soi ra **Xấu**. Ban ngày được yểm một người để Tiên tri soi ra Xấu đêm đó, xem mục [Sói Pháp Sư yểm](#sói-pháp-sư-yểm). Anh trai chốt ngày 2026-12-17 |
| Sói Đầu Đàn | Là Sói: thức dậy, cắn và thắng cùng bầy. Tiên tri soi ra **Không rõ**. Ban đêm lựa chọn cắn tính **2 phiếu**; bỏ phiếu ban ngày vẫn là 1 phiếu. Chết thì không ai thừa kế. Anh trai chốt ngày 2026-12-17 |
| Tiên tri | Mỗi đêm soi 1 người, chỉ biết người đó **Tốt**, **Xấu** hay **Không rõ**: Sói và Sói Pháp Sư là Xấu; Thợ săn, Thợ săn quái thú, Gã hề, Kẻ phản bội, Kẻ thổi sáo, Thợ săn người và Sói Đầu Đàn là Không rõ (cố định theo vai, anh trai chốt ngày 2026-12-16); các vai còn lại là Tốt. Người đang bị Sói Pháp Sư yểm luôn ra Xấu. Biết kết quả **ngay khi gửi**. **Không** được soi chính mình. Hết giờ mà chưa soi thì máy soi ngẫu nhiên một người còn sống, trừ chính mình và trừ người vừa soi đêm ngay trước; kết quả có khi bước kết thúc (anh trai chốt ngày 2026-12-16) |
| Bảo vệ | Mỗi đêm bảo vệ 1 người, được tự bảo vệ, **không** được bảo vệ cùng một người 2 đêm liền. Chỉ so với đêm ngay trước. Chỉ chặn Sói cắn, **không chặn độc**. Hết giờ mà chưa chọn thì máy bảo vệ ngẫu nhiên một người còn sống, có thể là chính Bảo vệ, trừ người vừa bảo vệ đêm ngay trước (anh trai chốt ngày 2026-12-16) |
| Phù thủy | Có 1 bình cứu và 1 bình độc cho cả ván. Được biết ai vừa bị Sói cắn, **kể cả khi Bảo vệ đã đỡ đúng người đó** (nên có thể dùng phí bình cứu). Mặc định vẫn biết ai bị cắn sau khi đã dùng bình cứu; phòng có tùy chọn tắt điều này. Được dùng cả 2 bình trong cùng 1 đêm. Được tự cứu, **không** được tự đầu độc |
| Thợ săn | Tiên tri soi ra **Không rõ**. Mỗi đêm chọn 1 người còn sống, không phải chính mình. Chết vì **bất kỳ lý do gì** thì người đang được chọn **chết theo ngay**. Lựa chọn có hiệu lực ngay trong đêm đó và cả ngày hôm sau. Các đêm sau được đổi người, được chọn lại người cũ; hết giờ mà không chọn thì **giữ mục tiêu cũ**. Đêm đầu chưa chọn, hoặc mục tiêu cũ đã chết, thì máy chọn ngẫu nhiên. Không còn pha bắn riêng. Chết ban đêm thì cả làng chỉ thấy danh sách người chết, không biết ai kéo ai. Anh trai chốt ngày 2026-12-16 |
| Thợ săn quái thú | Phe Dân, Tiên tri soi ra **Không rõ**. Mỗi đêm đặt bẫy lên 1 người còn sống, **kể cả chính mình**, không được đặt cùng một người 2 đêm liền. Hết giờ mà chưa đặt thì máy đặt ngẫu nhiên một người hợp lệ. Bẫy đặt đêm nay **chỉ canh đúng đêm sau**, không bị chạm tới thì tự mất; người đặt chết thì bẫy vẫn canh. Chi tiết ở mục [Bẫy của Thợ săn quái thú](#bẫy-của-thợ-săn-quái-thú). Anh trai chốt ngày 2026-12-16 |
| Cupid | Đêm 1 ghép 2 người yêu, được ghép chính mình. Hết giờ mà chưa ghép thì máy ghép ngẫu nhiên 2 người khác nhau trong số người còn sống, có thể gồm Cupid. Hai người yêu biết nhau là ai nhưng không biết vai của nhau. Cupid biết cặp đôi gồm ai, kể cả khi máy ghép. Một người chết thì người kia chết theo |
| Dân | Không có hành động |
| Bán sói | Bắt đầu thuộc **phe Dân**, ban đêm chỉ nhận thao tác giả. Bị Sói cắn mà **không** được Bảo vệ đỡ hay Phù thủy cứu thì **không chết** mà **hóa Sói**: từ đêm sau thức dậy cùng bầy Sói, bỏ phiếu cắn cùng bầy, thuộc phe Sói và được tính là Sói khi kiểm tra thắng. Đêm hóa Sói, cả làng chỉ thấy không ai chết. Sáng hôm sau Bán sói được báo mình đã hóa Sói kèm danh sách đồng đội, các Sói thấy người này trong bầy. Tiên tri soi trước khi hóa ra **Tốt**, sau khi hóa ra **Xấu**. Phù thủy vẫn được biết ai bị cắn như thường. Đã hóa Sói mà bị bầy cắn tiếp thì chết như Sói thường. Cùng đêm bị cắn và bị đầu độc thì chết, không hóa Sói (Claude chọn, anh trai chưa duyệt) |
| Gã hề | Chơi một mình, không thuộc phe nào. Ban đêm chỉ nhận thao tác giả, Tiên tri soi ra **Không rõ**. **Bị làng treo cổ thì thắng một mình và ván kết thúc ngay**, kể cả ngày đầu. Chết kiểu khác (bị cắn, đầu độc, Thợ săn kéo theo, chết theo người yêu bị treo) thì không thắng. Anh trai chốt ngày 2026-12-15 |
| Kẻ phản bội | Thắng cùng **phe Sói**, kể cả khi đã chết. **Không** thức dậy cùng Sói và không được cắn, ban đêm chỉ nhận thao tác giả. Biết ai là Sói (kể cả Bán sói đã hóa, ngay từ sáng hôm hóa) nhưng không biết vai cụ thể trong bầy hay ai bị yểm; ngược lại, **Sói không biết** ai là Kẻ phản bội, nên có thể cắn nhầm. Tiên tri soi ra **Không rõ**. Anh trai chốt ngày 2026-12-15 |
| Người nuôi gấu | Phe Dân, ban đêm chỉ nhận thao tác giả. Mỗi sáng, nếu một trong **đúng hai ghế sát bên** là Sói còn sống thì cả làng được báo **gấu gầm**, không kèm tên ai. Ghế là thứ tự vào phòng (ghế cuối sát ghế đầu), mọi người tự ngồi theo số ghế trên màn hình. Quản trò đứng ngoài không chiếm ghế: hai người chơi hai bên quản trò được tính là sát nhau. Ghế sát bên đã chết thì bên đó không tính, **không** xét sang người kế tiếp. Kẻ phản bội ngồi sát bên thì gấu không gầm; Bán sói vừa hóa Sói trong đêm thì được tính là Sói ngay sáng đó. Gấu xét lúc trời sáng, sau khi tính hết người chết trong đêm, kể cả người bị Thợ săn kéo theo; Người nuôi gấu chết trong đêm đó thì không gầm. Gấu không gầm thì không báo gì. Anh trai chốt ngày 2026-12-15 |
| Già làng | Phe Dân, ban đêm chỉ nhận thao tác giả. Sống sót qua **lần bị Sói cắn trúng đầu tiên**: được Bảo vệ đỡ hay Phù thủy cứu thì chưa tính là trúng. Đêm đó cả làng thấy không ai chết, sáng hôm sau Già làng được **báo riêng**. Lần cắn trúng thứ hai thì chết. Cùng đêm bị cắn lần đầu và bị đầu độc thì chết vì độc. **Bị làng treo cổ** thì Tiên tri, Bảo vệ, Phù thủy, Thợ săn, Người nuôi gấu, Thợ săn quái thú, Thám tử và Mục Sư **mất năng lực tới hết ván**, cả làng được báo kể cả khi phòng tắt lộ vai người chết. Mất năng lực được tính **trước** khi xử lý chết dây chuyền, nên Thợ săn là người yêu của Già làng chết theo thì không kéo ai. Chết vì độc, bị Thợ săn kéo theo hay chết theo người yêu bị treo thì **không** phạt. Anh trai chốt ngày 2026-12-15 |
| Kẻ thổi sáo | Chơi một mình, không thuộc phe nào. Mỗi đêm, sau Tiên tri, mê hoặc **2 người** còn sống, chưa bị mê hoặc, không phải chính mình; chỉ còn 1 người như vậy thì chọn 1. Hết giờ mà chưa chọn thì máy chọn ngẫu nhiên. Trời sáng, người bị mê hoặc được **báo riêng** và thấy danh sách mọi người đã bị mê hoặc, nhưng không biết ai là Kẻ thổi sáo; cả làng không được báo gì. Mê hoặc không chặn được (Bảo vệ, Phù thủy), không hết, và không đổi vai hay năng lực. **Thắng một mình** khi còn sống và mọi người khác còn sống đều đã bị mê hoặc. Chết ngay trong đêm thì những người vừa chọn vẫn bị mê hoặc. Tiên tri soi ra **Không rõ**. Anh trai chốt ngày 2026-12-16 |
| Thợ săn người | Có một **mục tiêu** do máy chọn ngẫu nhiên lúc chia vai, luôn thuộc phe Dân (Dân và các vai phe Dân, kể cả Cupid và Bán sói chưa hóa). Thấy tên mục tiêu ngay khi xem vai. Ban đêm chỉ nhận thao tác giả, Tiên tri soi ra **Không rõ**. Luật thắng ở mục [Mục tiêu của Thợ săn người](#mục-tiêu-của-thợ-săn-người). Anh trai chốt ngày 2026-12-16 |
| Thám tử | Phe Dân, Tiên tri soi ra **Tốt**. Mỗi đêm, sau Tiên tri, chọn **2 người khác nhau** còn sống, không phải chính mình, và biết **ngay khi gửi** hai người đó có **cùng phe** hay không. Được chọn lại người hoặc cặp đã chọn. Hết giờ mà chưa chọn thì máy chọn ngẫu nhiên 2 người hợp lệ; kết quả có khi bước kết thúc. Cách tính phe ở mục [Cùng phe với Thám tử](#cùng-phe-với-thám-tử). Anh trai chốt ngày 2026-12-16 |
| Mục Sư | Phe Dân, ban đêm chỉ nhận thao tác giả, Tiên tri soi ra **Tốt**. **Một lần cả ván**, trong pha thảo luận, vẩy nước thánh lên một người: người đó là Sói thì **chết**, không phải Sói thì **Mục Sư chết**. Chi tiết ở mục [Nước thánh của Mục Sư](#nước-thánh-của-mục-sư). Anh trai chốt ngày 2026-12-17 |

**Mất năng lực** (sau khi Già làng bị treo): bước đêm của vai đó vẫn chạy, người giữ vai nhận thao tác giả như mọi người nên nhịp ván không đổi. Tiên tri và Thám tử vẫn xem lại được các kết quả đã có. Phù thủy không dùng được bình nào và không còn thấy ai bị cắn. Thợ săn chết thì không kéo ai. Người nuôi gấu không gầm nữa. Bẫy đang chờ của Thợ săn quái thú mất tác dụng. Mục Sư chưa vẩy thì không vẩy được nữa. Cupid, Bán sói, Kẻ phản bội, Kẻ thổi sáo, Thợ săn người và mọi vai Sói không bị ảnh hưởng.

### Bầy Sói bỏ phiếu

Anh trai chốt ngày 2026-12-17, áp dụng cho **mọi ván**, thay luật "phải thống nhất" ngày 2026-12-14.

- Bước Sói chỉ kết thúc sớm khi mọi Sói còn sống chọn trùng một người (và mọi người khác đã bấm xong). Còn lệch thì chờ hết giờ, Sói vẫn đổi lựa chọn được.
- Hết giờ thì đếm phiếu: Sói Đầu Đàn 2 phiếu, mỗi Sói khác 1 phiếu, Sói chưa chọn không có phiếu. Nhiều phiếu nhất thì bị cắn.
- Hòa thì máy chọn ngẫu nhiên, chỉ trong những người hòa ở mức **cao nhất**.

| Bầy còn sống | Lựa chọn lúc hết giờ | Kết quả |
| --- | --- | --- |
| 2 Sói thường | A, B | Hòa 1–1, máy chọn A hoặc B |
| 2 Sói thường | A, chưa chọn | A bị cắn |
| 3 Sói thường | A, A, B | A bị cắn |
| 3 Sói thường | A, B, C | Hòa, máy chọn một trong ba |
| Đầu Đàn + 1 Sói | Đầu Đàn A, Sói B | A bị cắn |
| Đầu Đàn + 2 Sói | Đầu Đàn A, hai Sói B | Hòa 2–2, máy chọn A hoặc B |
| Bất kỳ | Không ai chọn | Không ai bị cắn |

**Sói cắn 2 người** (chỉ ở mode [Sói Đầu Đàn đơn độc](features/lone-alpha-mode.md), anh trai chốt ngày 2026-12-18):

- Mỗi đêm Sói chọn 2 người còn sống, khác nhau, không phải chính mình.
- Hết giờ mà chưa chọn thì máy chọn ngẫu nhiên 2 người không phải Sói.
- Hai người chết cùng lúc lúc trời sáng.
- Nếu có nhiều Sói và hòa phiếu: mục tiêu thứ nhất đứng trước mục tiêu thứ hai, cùng loại thì theo thứ tự ghế của Sói đã chọn. Mode hiện tại chỉ có 1 Sói nên không xảy ra.

### Sói Pháp Sư yểm

Anh trai chốt ngày 2026-12-17.

- Yểm trong pha **thảo luận**, lúc nào cũng được, mỗi ngày 1 lần, gửi rồi không đổi. Chỉ máy của Sói Pháp Sư có thao tác này.
- Chọn người còn sống và **không phải Sói** (Bán sói đã hóa cũng là Sói). Được yểm lại người cũ ngày sau.
- Đêm kế tiếp Tiên tri soi người đó ra **Xấu**, kể cả khi máy soi thay. Hết đêm thì bùa mất, nhưng kết quả soi sai vẫn giữ nguyên. Đêm 1 chưa có ai bị yểm.
- Bùa chỉ lừa Tiên tri. Thám tử, gấu gầm, điều kiện thắng và cặp đôi vẫn tính theo phe thật.
- Hết pha thảo luận (kể cả khi quản trò bỏ qua) mà chưa yểm thì mất lượt ngày đó, máy không chọn thay.
- Sói Pháp Sư chết trong ngày, sau khi đã yểm, thì bùa **vẫn còn** đêm đó.
- Không báo cho Tiên tri hay người bị yểm. Mọi người biết khi xem phim cuối ván.

### Nước thánh của Mục Sư

Anh trai chốt ngày 2026-12-17.

- Vẩy trong pha **thảo luận**, từ ngày 1. Chưa dùng thì để dành cho ngày sau, máy không vẩy thay. Gửi rồi không đổi.
- Chọn người còn sống, không phải chính mình; được chọn người yêu của mình. Chỉ máy của Mục Sư có thao tác này.
- Người bị vẩy là **Sói thật** (Sói, Sói Pháp Sư, Sói Đầu Đàn, Bán sói đã hóa) thì chết. Mọi người khác, kể cả Kẻ phản bội, Bán sói chưa hóa và người đang bị Sói Pháp Sư yểm, thì **Mục Sư chết** và người bị vẩy không sao.
- Cả làng **chỉ biết ai chết** vì nước thánh, không biết ai vẩy hay vẩy trúng ai. Phòng bật lộ vai người chết thì vẫn thấy vai.
- Chết theo (người yêu, mục tiêu của Thợ săn) xử lý và công bố như lúc treo cổ. Ban ngày không gì chặn được nước thánh.
- Xét thắng ngay sau khi vẩy. Chưa ai thắng thì thảo luận tiếp phần thời gian còn lại rồi bỏ phiếu; người vừa chết không được bỏ phiếu.
- **Không tính là treo cổ:** Gã hề không thắng, Già làng không làm ai mất năng lực, mục tiêu của Thợ săn người chết kiểu này thì Thợ săn người về phe Dân.
- Sói Pháp Sư chết vì nước thánh sau khi đã yểm thì bùa vẫn còn đêm đó; chưa yểm thì mất lượt. Người bị yểm chết thì không được yểm lại người khác.

### Mục tiêu của Thợ săn người

Anh trai chốt ngày 2026-12-16.

- Làng **treo cổ** đúng mục tiêu khi Thợ săn người **còn sống** thì Thợ săn người thắng một mình và ván kết thúc ngay, kể cả ngày đầu.
- "Còn sống" tính lúc chốt phiếu: mục tiêu bị treo mà kéo Thợ săn người chết theo (người yêu, hoặc mục tiêu là Thợ săn) thì Thợ săn người vẫn thắng. Đã chết từ trước thì ván chơi tiếp bình thường.
- Mục tiêu chết **kiểu khác** (bị cắn, đầu độc, chết theo người yêu, bị Thợ săn kéo theo, vì nước thánh, ban đêm hay ban ngày) thì Thợ săn người **về phe Dân** tới hết ván và thắng cùng Dân, kể cả khi đã chết. Không nhận mục tiêu mới.
- Mục tiêu là Bán sói rồi hóa Sói thì vẫn là mục tiêu, vì chưa chết. Mục tiêu là Già làng bị treo thì Thợ săn người thắng như thường.
- Mục tiêu **không** được báo. Chỉ Thợ săn người và quản trò đứng ngoài biết mục tiêu là ai và Thợ săn người đã về phe Dân hay chưa; những người khác biết khi xem phim cuối ván.

### Cùng phe với Thám tử

Anh trai chốt ngày 2026-12-16. Phe tính theo **phe thắng lúc Thám tử gửi** (hoặc lúc máy chọn thay):

- **Phe Sói**: Sói, Sói Pháp Sư, Sói Đầu Đàn, Bán sói đã hóa Sói, Kẻ phản bội.
- **Phe Dân**: Dân, các vai phe Dân (kể cả Cupid, Bán sói chưa hóa, Thám tử, Mục Sư) và Thợ săn người **đã về phe Dân**.
- **Phe riêng**: Gã hề, Kẻ thổi sáo, Thợ săn người chưa về phe Dân. Mỗi người một phe, nên luôn **khác phe** với người còn lại.
- **Không xét cặp đôi**: hai người yêu khác phe vẫn ra khác phe.
- Kết quả không đổi về sau, kể cả khi người được điều tra hóa Sói hay về phe Dân sau đó.

### Bẫy của Thợ săn quái thú

Anh trai chốt ngày 2026-12-16.

- Bầy Sói **cắn** người đang có bẫy (sau khi đã đếm phiếu và chọn ngẫu nhiên nếu hòa) thì người đó sống và **một Sói chết**, máy chọn ngẫu nhiên trong mọi Sói còn sống, gồm cả Bán sói đã hóa. Bầy cắn một Sói đang có bẫy thì cũng vậy, và Sói chết có thể chính là người đó.
- Người đang có bẫy bị giết trong đêm bởi đòn **không phải của Sói** (bình độc của Phù thủy, bị Thợ săn kéo theo) thì không chết và bẫy biến mất. Việc chặn cả Thợ săn là Claude suy ra từ luật "đòn không phải của Sói", **chờ anh trai xác nhận**. Bình độc vẫn tính là đã dùng, Phù thủy không được báo.
- Cùng đêm bị cả Sói lẫn đòn khác thì bẫy chặn hết, và một Sói chết.
- Bẫy **vẫn nổ** khi Bảo vệ đỡ hoặc Phù thủy cứu cùng người đó. Phù thủy vẫn thấy ai bị cắn. Không gì cứu được Sói dính bẫy.
- Người có bẫy bị cắn thì coi như được đỡ: Bán sói không hóa Sói, Già làng không mất lượt sống sót.
- Bẫy **không** chặn chết theo người yêu. Ban ngày không có bẫy nào hoạt động, nên treo cổ và bị Thợ săn kéo theo ban ngày vẫn chết.
- Sói chết vì bẫy được xử lý như mọi cái chết khác: người yêu chết theo, Thợ săn chết theo thì kéo tiếp mục tiêu.
- Sáng hôm sau chỉ Thợ săn quái thú được **báo riêng**, kể cả khi đã chết: bẫy nổ trúng Sói, hoặc bẫy mất vì chặn đòn khác. Báo không nói tên Sói hay loại đòn. Bẫy chặn cả hai thì chỉ báo nổ trúng Sói. Cả làng chỉ thấy danh sách người chết.

## Luồng một ván

1. **Chia vai**: mỗi người xem vai của mình rồi bấm sẵn sàng. Đủ người sẵn sàng thì sang đêm ngay; tối đa **30 giây**.
2. **Đêm**: gọi lần lượt Cupid (chỉ đêm 1) → Bảo vệ → Thợ săn quái thú → Thợ săn → Sói → Phù thủy → Tiên tri → Thám tử → Kẻ thổi sáo.
   - Ban đêm **ai cũng phải bấm** trên điện thoại. Người không có hành động thật thì nhận một thao tác giả, để không ai đoán được vai qua việc người khác đang cầm máy. Thao tác giả là chọn người mình nghi ngờ; sáng ra cả làng biết **ai bị nghi nhất** (không có số phiếu), chủ phòng tắt được: [village-hunch.md](features/village-hunch.md).
   - Danh sách mục tiêu trên màn hình **giống nhau cho mọi người**: tất cả người còn sống, kể cả chính mình. Chọn sai luật thì bị từ chối.
   - Mỗi người chỉ gửi **1 lần** mỗi bước. Riêng Sói được đổi lựa chọn tới khi hết giờ.
   - Hết giờ mà chưa gửi thì Sói (Sói đó không có phiếu), Phù thủy và thao tác giả coi như bỏ qua; Cupid, Bảo vệ, Tiên tri, Thám tử, Kẻ thổi sáo và Thợ săn quái thú thì **máy chọn ngẫu nhiên thay**; Thợ săn giữ mục tiêu cũ, không có thì máy chọn. Quản trò bỏ qua bước cũng xử lý như hết giờ. Máy không chọn thay người đã chết hoặc đã mất năng lực.
3. **Sáng**: công bố ai chết, **không** nói nguyên nhân. Người bị Thợ săn kéo theo trong đêm nằm chung danh sách này.
4. **Thảo luận**: mọi người nói chuyện trực tiếp với nhau. Sói Pháp Sư được yểm một người và Mục Sư được vẩy nước thánh trong lúc này.
5. **Bỏ phiếu**:
   - Phiếu **công khai theo thời gian thực**: ai cũng thấy ai đang vote ai và đổi phiếu.
   - Được quyền không vote.
   - Người có **nhiều phiếu nhất, tối thiểu 1 phiếu**, bị treo.
   - **Hòa phiếu thì không ai bị treo.**
   - **Không** được vote chính mình.
   - Pha bỏ phiếu chỉ kết thúc khi hết giờ, kể cả khi mọi người đã vote.
   - Người bị treo là Thợ săn thì mục tiêu đang chọn chết theo ngay, rồi mới kiểm tra thắng.
   - Người bị treo là Gã hề thì ván kết thúc ngay. Người yêu vẫn chết theo, và nếu người yêu là Thợ săn thì vẫn kéo theo mục tiêu (Claude suy ra từ luật "chết vì bất kỳ lý do gì", **chờ anh trai xác nhận**); kết quả ván không đổi.
   - Người bị treo là mục tiêu của Thợ săn người còn sống thì ván cũng kết thúc ngay, sau khi xử lý hết cái chết dây chuyền.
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
| Thợ săn người | Làng treo cổ đúng mục tiêu khi Thợ săn người còn sống. Chỉ một mình Thợ săn người thắng. Mục tiêu chết kiểu khác thì thắng cùng phe Dân |

- Phe của mỗi người tính theo **vai hiện tại**: Bán sói đã hóa Sói được tính là Sói, kể cả khi xét cặp đôi cùng phe hay khác phe (anh trai chốt ngày 2026-12-14). Ví dụ Bán sói ghép với một Dân, sau đó hóa Sói, thì từ lúc đó thành cặp đôi khác phe.
- **Cặp đôi cùng phe** (2 người không phải Sói, hoặc 2 Sói): vẫn thuộc phe gốc và thắng cùng phe gốc, chỉ thêm luật một người chết thì người kia chết theo. Cupid vẫn thuộc phe Dân.
- **Cặp đôi khác phe** là phe thứ ba, gồm 2 người yêu và Cupid.
  - Khi đếm để kiểm tra Dân thắng hay Sói thắng, vẫn tính theo **vai gốc**: người yêu là Sói vẫn thức dậy cùng Sói và vẫn được tính là Sói.
  - Dân thắng hay Sói thắng thì 2 người yêu và Cupid đều **thua**, không nằm trong danh sách người thắng.
- Chỉ kiểm tra điều kiện thắng **sau khi đã xử lý hết các cái chết dây chuyền**: người yêu chết theo, Thợ săn kéo người.
- Nếu nhiều phe cùng thỏa điều kiện thì ưu tiên: **Gã hề / Thợ săn người > Kẻ thổi sáo > Cặp đôi > Sói > Dân**. Gã hề và Thợ săn người không bao giờ cùng thắng, vì Gã hề không thể là mục tiêu.
- Gã hề còn sống được đếm là người **không phải Sói**, ví dụ còn 1 Sói và 1 Gã hề thì Sói thắng. Dân thắng thì Gã hề **thua**, dù còn sống. Khi xét cặp đôi, Gã hề cũng là người không phải Sói: ghép với Sói thì thành cặp đôi khác phe và thắng theo luật cặp đôi như thường.
- Kẻ phản bội (anh trai chốt ngày 2026-12-15):
  - Khi đếm "số Sói còn sống ≥ số người còn lại", Kẻ phản bội tính vào bên **người còn lại**, ví dụ còn 1 Sói và 1 Kẻ phản bội thì Sói thắng.
  - Sói thắng thì Kẻ phản bội thắng cùng, kể cả khi đã chết. Hết Sói thì Dân thắng và Kẻ phản bội **thua**, dù còn sống.
  - Bị Cupid ghép đôi thì **ai theo phe nấy**, không bao giờ thành cặp đôi khác phe. Ghép với Sói thì cả hai thắng cùng phe Sói. Ghép với người không phải Sói thì mỗi người thắng thua theo phe mình, chỉ thêm luật chết theo nhau; Cupid vẫn thắng cùng Dân.
- Kẻ thổi sáo (anh trai chốt ngày 2026-12-16):
  - Được đếm là người **không phải Sói**. Hết Sói mà chưa mê hoặc đủ người thì Dân thắng, Kẻ thổi sáo **thua** dù còn sống.
  - Bị Cupid ghép đôi thì **ai theo phe nấy** như Kẻ phản bội, không bao giờ thành cặp đôi khác phe. Kẻ thổi sáo thắng thì người yêu không thắng cùng.
- Thợ săn người (anh trai chốt ngày 2026-12-16):
  - Được đếm là người **không phải Sói**. Hết Sói mà mục tiêu còn sống thì Dân thắng, Thợ săn người **thua** dù còn sống.
  - Bị Cupid ghép đôi thì **ai theo phe nấy** như Kẻ thổi sáo, kể cả sau khi về phe Dân. Thợ săn người thắng một mình thì người yêu không thắng cùng.
- Sói chỉ thắng khi còn **ít nhất 1 Sói** sống.
- Mọi người còn lại cùng chết một lúc thì **không ai thắng**.
- Phe thắng thì **mọi thành viên** của phe đều thắng, kể cả người đã chết.

## Mất kết nối và sự cố

- Một người chơi rớt mạng giữa ván thì **ván tạm dừng** chờ người đó vào lại. Chủ phòng có nút **chơi tiếp**, kể cả khi máy đang làm quản trò. Người rớt mạng tới lượt mà chưa hành động thì xử lý như hết giờ.
- Nếu chính chủ phòng rớt mạng, máy lên làm quản trò. Khi ván đang tạm dừng, **quá bán số người đang kết nối** bấm "chơi tiếp" thì ván chạy tiếp.
- Chỉ người **còn sống** rớt mạng mới làm ván tạm dừng. Sau khi chơi tiếp, có người còn sống **mới** rớt mạng thì ván tạm dừng lại; danh sách tạm dừng liệt kê mọi người đang rớt mạng (anh trai chốt ngày 2026-12-14). Chi tiết giao thức: [realtime-protocol.md](features/realtime-protocol.md#hành-vi-đã-triển-khai-m32).
- Trạng thái ván nằm trong RAM. Server khởi động lại thì **mất ván đang chơi**; anh trai đã chấp nhận điều này.

## Âm thanh và cutscene

- **Máy nào cũng phát đầy đủ** lời dẫn, nhạc và tiếng video. Mỗi người tự chỉnh âm lượng.
- Cutscene là video MP4 (H.264 + AAC), dọc 720×1280, 30fps, dài 5–10 giây, bật faststart, dưới 4 MB/file. Anh trai tự tạo video. Video không được lộ thông tin bí mật, ví dụ không có video riêng cho "chết vì độc".
- Có 16 cutscene, gồm cả `no_winner` cho ván không ai thắng, `win_fool` cho Gã hề (thêm ngày 2026-12-15), `win_piper` cho Kẻ thổi sáo và `win_headhunter` cho Thợ săn người (thêm ngày 2026-12-16), `holy_water` khi có người chết vì nước thánh (thêm ngày 2026-12-17). Phong cách điện ảnh chân thực, tông đêm xanh lam + ngày vàng hổ phách, chỉ có nhạc và tiếng động, không lời (anh trai chốt ngày 2026-12-14). Bộ nhận diện và prompt từng video: [cutscene-prompt.md](cutscene-prompt.md).
- `lover_died` chỉ phát ban ngày, sau khi treo cổ hoặc sau `holy_water`. `hunter_shot` cũng vậy: chỉ phát khi Thợ săn chết ban ngày và kéo được người (anh trai chốt ngày 2026-12-16). Buổi sáng không phát, để không lộ cặp đôi (anh trai chốt ngày 2026-12-14).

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
- Kiểm tra bộ vai lúc bắt đầu (đủ 5 người, không vượt `max_players`, Sói ít hơn một nửa, vai Sói đặc biệt không nhiều hơn số Sói, còn ít nhất 1 Dân): `RoomSettings::role_setup`. `RoleSetup::wolves` gồm cả Sói Pháp Sư và Sói Đầu Đàn; `RoleToggles::wolf_count()` và `non_wolf_count()` tách hai loại vai khi tính chỗ. Kết quả `RoleSetup::deck()` là danh sách vai chưa xáo, đủ cho mọi người chơi.
- Vai và kết quả soi Tốt/Xấu/Không rõ: [role.rs](../src/domain/game/role.rs).
- Lỗi của bộ máy luật: `GameError` trong [mod.rs](../src/domain/game/mod.rs). Lớp realtime ([room.rs](../src/realtime/room.rs)) đổi sang `code` lỗi như sau:

| `GameError` | `code` |
| --- | --- |
| `SettingOutOfRange`, `MaxPlayersBelowPlayerCount`, `NoVillagerLeft`, `TooManyWolves`, `WolfRolesExceedWolves` | `invalid_settings` |
| `NotEnoughPlayers` | `not_enough_players` |
| `InvalidPhase` | `invalid_phase` |
| `NotYourTurn` | `not_your_turn` |
| `AlreadySubmitted` | `already_submitted` |
| `TargetNotAlive`, `TargetIsSelf`, `GuardRepeatTarget`, `TrapRepeatTarget`, `PotionUsed`, `NothingToSave`, `LoversMustDiffer`, `CharmCount`, `AlreadyCharmed`, `DetectiveTargetsMustDiffer`, `HexTargetIsWolf` | `invalid_target` |

Đã có trong mã (M1.2, M1.3):

- `PlayerId` bọc UUID: [player.rs](../src/domain/game/player.rs).
- Trạng thái ván `Game` trong [state.rs](../src/domain/game/state.rs):
  - `Game::start(players, picks, settings, rng)` kiểm tra bộ vai bằng `role_setup`, rút trước lá cho các lựa chọn hợp lệ trong `picks` (cheat code `j97`, xem [cheat-code.md](features/cheat-code.md); không có lựa chọn thì truyền `&[]`), xáo phần còn lại bằng `rand`, rồi vào pha xem vai. `players` chỉ gồm người chơi (không có quản trò đứng ngoài), theo thứ tự ghế, không trùng nhau; bên gọi phải bảo đảm điều này.
  - `phase()` trả pha hiện tại; `Phase::kind()` khớp `phase.kind` của giao thức (trừ `lobby`, thuộc phòng chứ không thuộc ván).
  - Đọc trạng thái: vai, còn sống, người yêu, bình thuốc Phù thủy, người Bảo vệ đêm trước, kết quả soi, `last_deaths` (người chết ở lần công bố gần nhất).
- Bộ máy pha trong [flow.rs](../src/domain/game/flow.rs). Bộ máy luật **không có đồng hồ**: lớp realtime (M3) giữ đồng hồ và gọi các hàm sau.
  - `advance(rng)`: kết thúc pha hoặc bước hiện tại, khi hết giờ hoặc khi `phase_complete()` báo xong sớm. Trả danh sách `GameEvent` để lớp realtime chọn cutscene. Ở `GameOver` thì trả `InvalidPhase`.
  - `phase_complete()`: đúng khi mọi người đã sẵn sàng (xem vai) hoặc bước đêm đã xong. Thảo luận, bỏ phiếu và pha sáng luôn trả `false`, vì chỉ kết thúc theo giờ hoặc theo lệnh quản trò.
  - `mark_ready`, `cast_vote`, `end_game`: lệnh của người chơi và quản trò. `end_game` kết thúc ván, không ai thắng.
  - Hằng số thời gian: `ROLE_REVEAL_SECS = 30`.
  - Thứ tự pha: xem vai → đêm → sáng → thảo luận → bỏ phiếu → đêm… Sau mỗi lần có người chết (kể cả chết dây chuyền) mới kiểm tra thắng.
  - Người chết đi qua một hàng đợi: Thợ săn chết thì `Game::hunter_target()` chết theo với `DeathCause::Shot`, rồi người yêu còn sống chết theo. `kill` nhận `shield` là người đang có bẫy trong đêm: `shield` không chết vì `Shot`, và `KillReport::shield_used` báo bẫy đã chặn. Ban ngày `shield` là `None`.
  - `GameEvent::Lynched` mang cả nguyên nhân chết, vì cutscene chọn theo nguyên nhân: `Heartbreak` → `lover_died`, `Shot` → `hunter_shot`.
  - Gã hề và Thợ săn người thắng được xử lý ngay lúc tổng kết phiếu (`resolve_vote`), không qua `check_win()`, vì chỉ lúc đó mới biết ai bị treo. `resolve_vote` xét Thợ săn người còn sống hay không **trước** khi gọi `kill`.
  - `Game::headhunter()` trả `HeadhunterContract`: mục tiêu và `joined_village`. `Game::start` bốc mục tiêu trong số người có `Role::starts_in_village()` và ghi `LogEntry::HeadhunterTarget`. Bộ vai hợp lệ luôn có ít nhất 1 Dân nên luôn có người để bốc. `kill` bật `joined_village` khi mục tiêu chết với nguyên nhân khác `Lynched`.
  - Treo Già làng: `resolve_vote` bật `powers_lost` **trước** khi gọi `kill`, nên trong cùng hàng đợi Thợ săn chết theo đã không còn kéo được ai. `Game::has_power(role)` trả `false` cho các vai có `Role::loses_power_when_elder_lynched()` khi `powers_lost` đang bật.
  - Phe Sói khi xét thắng là `Seat::sides_with_wolves()` (Sói, Bán sói đã hóa, Kẻ phản bội); đếm số Sói vẫn dùng `Seat::is_wolf()`. `cross_faction_lovers()` luôn trả `None` khi một người yêu có `Role::pairs_without_third_party()` (Kẻ phản bội, Kẻ thổi sáo, Thợ săn người).
  - Kẻ thổi sáo được xét đầu tiên trong `check_win()`; Gã hề và Thợ săn người vẫn đứng trước vì đã kết thúc ván trong `resolve_vote`.
  - `check_win()` theo mục [Điều kiện thắng](#điều-kiện-thắng). `GameResult.winner = None` nghĩa là không ai thắng.
- Yểm nằm trong [flow.rs](../src/domain/game/flow.rs) vì là thao tác ban ngày, không phải `NightAction`: `hex_prompt(player)` chỉ có giá trị với Sói Pháp Sư còn sống ở pha thảo luận, `hex(player, target)` ghi vào `Game::hexed()`. `learn_alignment` trả Xấu cho người này; `resolve_night` chuyển nó vào nhật ký đêm rồi xóa.
- Nước thánh cũng nằm trong [flow.rs](../src/domain/game/flow.rs): `splash_targets(player)` trả mục tiêu khi Mục Sư còn vẩy được, `splash(player, target)` gọi `kill` với `DeathCause::HolyWater`, ghi `LogEntry::HolyWater`, xét thắng và trả `GameEvent`. `Game::holy_water_target()` có giá trị nghĩa là đã dùng. `Game::holy_water_deaths()` tách khỏi `last_deaths()` và bị xóa khi đêm xuống.
- Ban đêm trong [night.rs](../src/domain/game/night.rs):
  - Bước của vai có trong ván **luôn chạy**, kể cả khi người giữ vai đã chết; Cupid chỉ chạy đêm 1.
  - `night_prompt(player)`: prompt của từng người còn sống. Người không giữ vai của bước đó, hoặc giữ vai nhưng đã mất năng lực, nhận `Decoy`. `targets` luôn là mọi người còn sống. `bitten` chỉ có ở prompt Phù thủy, `wolf_choices` chỉ có ở prompt Sói, `charm_count` chỉ có ở prompt Kẻ thổi sáo.
  - `Game::hunter_target()` chỉ trả mục tiêu còn sống khi Thợ săn còn năng lực. Lựa chọn được ghi ngay khi Thợ săn gửi, nên giữ qua các đêm.
  - `Game::trap_target()` là bẫy đặt đêm trước: vừa là bẫy đang canh, vừa là người không được chọn lại. Bẫy đặt đêm nay nằm ở `Night::trap_target()` tới khi tổng kết đêm xong mới thay bẫy cũ. Mất năng lực thì trả `None`.
  - `Game::trap_outcome()` giữ kết quả bẫy từ lúc trời sáng tới khi đêm sau bắt đầu.
  - `submit_night_action`: kiểm tra đúng pha, đúng lượt, mục tiêu hợp lệ. Kết quả soi được ghi ngay. Bình thuốc bị đánh dấu đã dùng ngay khi Phù thủy gửi.
  - Mode [vòng quay](features/spin-mode.md) (`Game::enable_spin_mode`): `submit_night_action` từ chối lệnh chọn tay trừ `WitchAct` không có `poison`; `spin_night_action` bốc mục tiêu trong `spin_candidates` rồi áp dụng qua `apply_night_action`; `advance_night` gọi `spin_for_idle` để máy quay thay người chưa quay (trừ bình độc) trước khi chốt bước. `night_prompt` trả `targets` là các ô trên vòng quay và `spin_result` là kết quả của người đó ở bước hiện tại.
  - Hết bước: Cupid chưa ghép thì máy ghép ngẫu nhiên; Bảo vệ, Thợ săn quái thú, Tiên tri, Thám tử, Kẻ thổi sáo còn sống, còn năng lực mà chưa gửi thì máy chọn thay (`actor_is_idle`, `random_alive_except`); mục tiêu của Sói do `most_voted_bite` đếm theo `Seat::bite_votes()` (Sói Đầu Đàn là `ALPHA_WOLF_BITE_VOTES`), hòa thì bốc ngẫu nhiên. `agreed_wolf_target` chỉ còn dùng để kết thúc bước sớm. Khi `Game::bites_per_night()` là 2 (mode [Sói Đầu Đàn đơn độc](features/lone-alpha-mode.md), `Game::start_lone_alpha`), Sói gửi `NightAction::WolfChoosePair`, mục tiêu thứ hai nằm ở `Night::wolf_second_choices()`, và `paired_bites` thay `most_voted_bite`: đếm phiếu cho cả hai mục tiêu, thiếu thì bốc nốt người không phải Sói. Kết quả ở `Night::bitten()` và `Night::second_bitten()`. `night_prompt` trả thêm `bite_count` và `wolf_second_choices` cho Sói. Không có dấu hiệu nào trong nhật ký hay phim cho biết lựa chọn của các vai này (và của Thợ săn) là do máy.
  - Tổng kết đêm: xét bẫy trước tiên. Người đang có bẫy không chết vì cắn, độc hay `Shot`; bị cắn thì thêm một Sói ngẫu nhiên chết với `DeathCause::Trapped`. Sau đó, người bị cắn chết nếu không được Bảo vệ đỡ và không được Phù thủy cứu, trừ Bán sói chưa hóa (hóa Sói) và Già làng chưa từng bị cắn trúng (sống sót); người bị đầu độc luôn chết; sau đó xử lý người yêu chết theo. Khi Sói cắn 2 người, mỗi người được xét như trên, nhưng bình cứu của Phù thủy chỉ áp dụng cho người thứ nhất (người Phù thủy thấy qua `bitten_id`). Bộ vai của mode cắn 2 hiện không có Bảo vệ, Phù thủy, bẫy, Bán sói hay Già làng, nên thực tế cả hai đều chết. `DeathCause` chỉ dùng nội bộ, không được gửi cho client.
  - Thám tử: kết quả được ghi vào `Game::detective_results()` ngay khi gửi (hoặc khi máy chọn thay lúc hết bước), giống kết quả soi. Phe so bằng `Game::side_of` (`Side::Wolves`, `Side::Village`, `Side::Alone(id)` cho vai chơi một mình), theo mục [Cùng phe với Thám tử](#cùng-phe-với-thám-tử). Số người mỗi lần là `DETECTIVE_TARGETS`.
  - Mê hoặc: lựa chọn nằm ở `Night::piper_targets()` tới lúc tổng kết đêm mới ghi vào `Seat::charmed`, nên không ai thấy trước khi trời sáng. Số người mỗi đêm là `CHARMS_PER_NIGHT`.
  - Gấu gầm (`Game::bear_growl()`) được tính sau khi xử lý người chết trong đêm, giữ tới khi đêm sau bắt đầu (`begin_night` tắt). Ghế sát bên là chỉ số liền trước và liền sau trong `seats`, vòng tròn.

M1 đã xong. Phòng, kết nối (M2), đồng hồ, góc nhìn riêng trong `state`, tạm dừng khi rớt mạng và quyền quản trò (M3) nằm ở [src/realtime/](../src/realtime/).
