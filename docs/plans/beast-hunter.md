# Kế hoạch: thêm Thợ săn quái thú, đổi cách chơi Thợ săn

> **Trạng thái (2026-12-16): BE đã code xong và commit trên nhánh `dev`. FE đã code xong, chưa commit; đã chơi thử 2 ván trên trình duyệt, chưa thử trên iPhone thật.** Anh trai duyệt hết 13 đề xuất và yêu cầu đổi luôn cách chơi Thợ săn. Luật đã chuyển sang [game-rules.md](../game-rules.md), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md), nhật ký ở [game-history.md](../features/game-history.md) và [truth-film.md](../features/truth-film.md); các tài liệu đó là nguồn chính, file này chỉ còn để theo dõi phần còn lại. Xong hết thì xóa file này.

## Việc còn lại

1. Chạy migration `20261216150000_add_beast_hunter.sql` trên DB trước khi BE mới ghi ván có vai này. Chưa chạy trên DB nào, cần anh trai cho phép.
2. Chạy `cargo test -- --ignored` (ghi vào DB, cần anh trai cho phép).
3. Đưa BE và FE lên **cùng lúc**: bản này bỏ lệnh `hunter_shoot` và pha `hunter_shot`, mà Thợ săn có trong bộ gợi ý, nên FE cũ không chơi được ván có Thợ săn.

Mã vai: `beast_hunter`. Tên này tách hẳn với Thợ săn đang có (`hunter`).

## Luật đã chốt

Nguồn: bảng mô tả vai anh trai gửi và các câu trả lời ngày 2026-12-16.

- Thuộc **phe Dân**. Mỗi đêm đặt bẫy lên 1 người còn sống, **kể cả chính mình**.
- Bẫy đặt đêm nay **chỉ canh đúng đêm sau**. Không nổ thì tự mất. Vì vậy đêm 1 chưa có bẫy nào hoạt động.
- Sói cắn trúng người đang có bẫy thì **người đó sống** và **một Sói chết**.
- Sói chết được chọn **ngẫu nhiên** trong số Sói còn sống. Bán sói đã hóa Sói ngang hàng với các Sói khác.
- **Không** được đặt lên cùng một người 2 đêm liền, kể cả chính mình. Chỉ so với đêm ngay trước, giống Bảo vệ.
- Hết giờ mà chưa đặt thì **máy đặt ngẫu nhiên** một người hợp lệ.
- Bảo vệ đỡ đúng người đang có bẫy thì bẫy **vẫn nổ**.
- Thợ săn quái thú chết thì bẫy đã đặt **vẫn canh** đêm sau.
- Người đang có bẫy bị giết bởi đòn **không phải của Sói**, ví dụ bình độc của Phù thủy, thì **không ai chết**: người đó sống, Phù thủy cũng không sao, và bẫy biến mất. Đây là nghĩa của câu "khi phe riêng giết" trong bảng mô tả.
- Cùng đêm vừa bị Sói cắn vừa bị đầu độc thì bẫy **chặn cả hai**: người đó sống và một Sói chết.
- Sáng hôm sau **chỉ Thợ săn quái thú** được báo riêng, với hai câu khác nhau: bẫy đã nổ trúng Sói, hoặc bẫy đã mất vì chặn một đòn không phải của Sói. Cả làng chỉ thấy danh sách người chết như thường.

Bảng mô tả ghi hào quang "Không rõ". Ngày 2026-12-16 anh trai chốt thêm kết quả soi **Không rõ**, Thợ săn quái thú ra Không rõ (xem [game-rules.md](../game-rules.md)), thay cho đề xuất 2.

## Claude đề xuất, anh trai đã duyệt

1. Không có trong bộ gợi ý, chủ phòng tự bật. Tính là vai đặc biệt khi kiểm tra "còn ít nhất 1 Dân".
2. Tiên tri soi ra **Tốt**. Đã đổi thành **Không rõ** ngày 2026-12-16.
3. Bước `beast_hunter` chạy **ngay sau Bảo vệ, trước Sói**. Thứ tự này không ảnh hưởng kết quả, vì bẫy đặt đêm nay chưa canh đêm nay. Giống các vai khác, bước vẫn chạy khi người giữ vai đã chết.
4. Sói phải **thống nhất cắn** đúng người đó thì bẫy mới nổ. Bình độc bị bẫy chặn thì vẫn tính là **đã dùng**, và Phù thủy không được báo. Bẫy chỉ canh ban đêm nên không chặn treo cổ. Chết theo người yêu không phải bị giết nên bẫy cũng không chặn.
5. Người có bẫy bị cắn thì coi như **được đỡ**: Bán sói không hóa Sói, Già làng không mất lượt sống sót.
6. Phù thủy **vẫn thấy** ai bị cắn và có thể phí bình cứu, giống khi Bảo vệ đỡ. Bình cứu không cứu được Sói dính bẫy, và Bảo vệ cũng không đỡ được cho Sói đó.
7. Sói dính bẫy chọn trong **mọi Sói còn sống** lúc tổng kết đêm, kể cả Sói vừa bị đầu độc đêm đó. Trúng cùng một Sói thì chỉ một người chết.
8. Sói cắn một Sói đang có bẫy thì vẫn theo luật trên: người bị cắn được đỡ, rồi máy chọn một Sói ngẫu nhiên, có thể trúng chính người đó.
9. Sói chết vì bẫy được xử lý như mọi cái chết khác: người yêu chết theo. Hết Sói thì Dân thắng sau pha sáng.
10. Thợ săn quái thú chết ngay trong đêm thì bẫy vừa đặt đêm đó vẫn canh đêm sau.
11. Làng treo Già làng thì Thợ săn quái thú **mất năng lực** như các vai phe Dân khác, và bẫy đang chờ cũng **mất tác dụng**.
12. Báo riêng **không** nói Sói nào chết vì bẫy, cũng không nói đòn bị chặn là bình độc. Bẫy chặn cả cắn lẫn độc thì chỉ báo câu "nổ trúng Sói". Người đặt đã chết vẫn nhận được báo.
13. Không thêm cutscene. Sáng đó dùng `dawn_deaths` như thường. Nguyên nhân chết `trapped` chỉ hiện trong phim cuối ván và lịch sử.

## Đổi cách chơi Thợ săn

Anh trai chốt ngày 2026-12-16.

- Thợ săn chọn mục tiêu **trong đêm**. Chết ngay đêm đó hoặc bị treo ngày hôm sau thì người được chọn chết theo.
- Các đêm sau được đổi mục tiêu; không chọn thì giữ người cũ. Người cũ đã chết mà hết giờ thì máy chọn ngẫu nhiên. Đêm đầu không chọn cũng vậy.
- Mọi lý do chết đều kéo người theo.
- Chết ban đêm thì cả làng chỉ thấy danh sách người chết.

Các hệ quả Claude tự suy ra, **chờ anh trai xác nhận**:

- Bẫy của Thợ săn quái thú chặn được cả việc bị Thợ săn kéo theo **ban đêm**, vì đó là đòn không phải của Sói. Ban ngày thì không chặn.
- Gã hề bị treo mà người yêu là Thợ săn thì mục tiêu của Thợ săn cũng chết. Gã hề vẫn thắng một mình.
- Gấu gầm xét sau khi Thợ săn kéo người, nên Sói sát bên bị kéo chết trong đêm thì gấu không gầm.

## FE (repo `masoibipbom-FE`)

Đã làm xong ngày 2026-12-16. Những gì đã xem và chưa xem ghi ở `docs/features/in-game.md` của repo FE.

- Chạy `pnpm sync:protocol` để lấy kiểu mới.
- Thợ săn: bỏ pha `hunter_shot`, lệnh `hunter_shoot` và `moderator.hunter`; thêm màn chọn `hunter_aim` ở bước `hunter`, khóa chính mình, hiện `you.knowledge.hunter_target` đang giữ; sửa mô tả vai trong thư viện. Cutscene `hunter_shot` vẫn dùng, nhưng chỉ phát ban ngày.
- `src/lobby/settings.ts`, `src/game/labels.ts`, `src/game/role-guide.ts`: công tắc, tên vai, thư viện vai trò cho `beast_hunter`.
- `src/game/prompt.ts`, `TargetPrompt.tsx`: màn đặt bẫy `beast_hunter_trap`, chọn 1 người. Khóa người ở `you.knowledge.trap_target`.
- `PhasePanels.tsx`: hai thông báo riêng theo `trap_outcome`, theo mẫu `ElderNotice`. `GameDetails.tsx`: người đang có bẫy và mục tiêu Thợ săn, cả cho quản trò đứng ngoài.
- `src/film/build-film.ts`: bỏ mục `hunter_shot`; thêm cảnh đặt bẫy (`trap_target`), bẫy nổ (`trapped_wolf`), bẫy cứu người (`trap_saved`), Thợ săn chọn mục tiêu (`hunter_target`), chữ cho nguyên nhân chết `trapped`.
- Ảnh thẻ `public/cards/beast_hunter.webp`: Claude viết prompt vào `docs/card-art-prompt.md`. Hình cần khác hẳn thẻ Thợ săn để không nhầm hai vai.

## Rủi ro

- **Phòng 5–6 người mặc định chỉ có 1 Sói:** bẫy nổ một lần là hết Sói và Dân thắng ngay. Nếu chơi thử thấy quá mạnh thì anh trai cân nhắc chỉ bật vai này ở phòng từ 2 Sói.
- **Đêm dài hơn:** mỗi đêm thêm một bước khi bật Thợ săn quái thú và một bước nữa khi bật Thợ săn, mặc định tối đa 25 giây mỗi bước.
- **Trùng tên gọi:** "Thợ săn" và "Thợ săn quái thú" dễ nhầm khi gọi vai. FE nên luôn ghi đủ tên và dùng hình thẻ khác hẳn.
