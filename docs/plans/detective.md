# Kế hoạch: thêm Thám tử

> **Trạng thái (2026-12-16): mã BE, FE và ảnh thẻ đã xong, chưa chạy migration.** Anh trai duyệt 8 đề xuất ngày 2026-12-16. Luật nằm ở [game-rules.md](../game-rules.md#cùng-phe-với-thám-tử), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md), nhật ký ở [game-history.md](../features/game-history.md) và [truth-film.md](../features/truth-film.md). Các tài liệu đó là nguồn chính; file này chỉ theo dõi phần còn lại và sẽ được xóa khi xong hết.

Mã vai: `detective`. Lệnh: `detective_check {targets: [a, b]}`.

## Việc còn lại

1. Chạy migration `20261216220000_add_detective.sql` trên DB, sau `20261216190000_add_headhunter.sql`. Migration này chưa chạy trên DB nào và cần anh trai cho phép.
2. Chạy `cargo test -- --ignored` (ghi vào DB, cần anh trai cho phép). Lệnh này gồm cả test mới `detective_role_and_check_are_saved`.
3. Chơi thử trên trình duyệt, rồi trên iPhone.
4. Đưa BE và FE lên cùng lúc.

## FE (repo `masoibipbom-FE`)

Đã code ngày 2026-12-16:

- công tắc ở phòng chờ;
- thư viện vai trò;
- khung chọn 2 người, hiện "Cùng phe" hoặc "Khác phe" ngay sau khi gửi;
- dòng "Kết quả điều tra" ở phần Chi tiết;
- bảng của quản trò đứng ngoài;
- cảnh trong cuốn phim sự thật.

Chi tiết ở `docs/features/in-game.md` và `docs/features/truth-film.md` của repo đó. Mới qua typecheck, lint, test và build, chưa chơi thử trên trình duyệt.

## Rủi ro

- **Phải lên cùng lúc:** FE cũ không biết vai, lệnh và field mới (`detective_results`, `detective_check`), nên BE và FE phải lên cùng lúc.
