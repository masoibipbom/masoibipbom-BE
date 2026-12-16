# Kế hoạch: thêm Thợ săn người

> **Trạng thái (2026-12-16): BE và FE đã code xong, chưa commit. Còn thiếu ảnh thẻ và video.** Anh trai duyệt hết 15 đề xuất. Luật nằm ở [game-rules.md](../game-rules.md#mục-tiêu-của-thợ-săn-người), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md), nhật ký ở [game-history.md](../features/game-history.md) và [truth-film.md](../features/truth-film.md); các tài liệu đó là nguồn chính, file này chỉ theo dõi phần còn lại. Xong hết thì xóa file này.

Mã vai: `headhunter`. Đây là vai thứ ba có chữ "Thợ săn", tách hẳn với Thợ săn (`hunter`) và Thợ săn quái thú (`beast_hunter`).

## Việc còn lại

1. Anh trai tạo `public/cards/headhunter.webp` và `public/cutscenes/win_headhunter.mp4` ở repo FE. Chưa có ảnh thì thẻ 3D tự vẽ, ô trong lưới thư viện hiện ảnh vỡ. Chưa có video thì app bỏ qua, và test "mỗi cutscene có file video trong public/" của FE đỏ.
2. Có video `win_headhunter` thì đo độ dài, sửa `Cutscene::secs` (đang để tạm 16 giây) và bảng ở [realtime-protocol.md](../features/realtime-protocol.md). Prompt ở [cutscene-prompt.md](../cutscene-prompt.md#515-win_headhunter-thợ-săn-người-thắng).
3. Chạy migration `20261216190000_add_headhunter.sql` trên DB, sau `20261216150000_add_beast_hunter.sql`. Chưa chạy trên DB nào, cần anh trai cho phép.
4. Chạy `cargo test -- --ignored` (ghi vào DB, cần anh trai cho phép).
5. Đưa BE và FE lên cùng lúc.

## FE (repo `masoibipbom-FE`)

Đã xong ngày 2026-12-16: công tắc, thư viện vai trò, dòng mục tiêu, thông báo về phe Dân, bảng quản trò, cuốn phim, video và nhạc thắng. Chi tiết ở `docs/features/in-game.md` và `docs/features/truth-film.md` của repo đó. Prompt ảnh thẻ ở `docs/card-art-prompt.md`.

Đã chơi thử trên trình duyệt: một ván thắng nhờ treo mục tiêu, một ván về phe Dân rồi thắng cùng Dân, một ván có quản trò đứng ngoài. Chưa thử trên iPhone.

## Rủi ro

- **Ván kết thúc sớm:** treo đúng mục tiêu ngay ngày đầu là hết ván. Bật cùng Gã hề thì có hai cách kết thúc như vậy, phòng 5–6 người dễ thấy ngắn.
- **Ba vai tên gần giống nhau:** FE luôn ghi đủ tên. Thẻ mới không có súng và không có bẫy để khác hai thẻ kia.
- **Phải lên cùng lúc:** FE cũ không biết vai, phe thắng và video mới, nên đưa BE và FE lên cùng lúc.
