# Kế hoạch: thêm Sói Pháp Sư và Sói Đầu Đàn

> **Trạng thái (2026-12-17): BE đã commit và push lên `dev` (`7dee1f5`). FE đã code xong, chưa commit. Server chạy migration lúc khởi động nếu cấu hình bật; chưa kiểm tra DB Neon đã có migration này hay chưa. Hai lá thẻ chưa có ảnh.** Anh trai duyệt hết các đề xuất ngày 2026-12-17. Luật nằm ở [game-rules.md](../game-rules.md#bầy-sói-bỏ-phiếu), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md), nhật ký ở [game-history.md](../features/game-history.md) và [truth-film.md](../features/truth-film.md); phần FE ở `docs/features/in-game.md` của repo `masoibipbom-FE`. Các tài liệu đó là nguồn chính; file này chỉ theo dõi phần còn lại và sẽ được xóa khi xong hết.

Mã vai: `wolf_shaman`, `alpha_wolf`. Lệnh: `shaman_hex {target}`.

## Việc còn lại

1. Xác nhận migration `20261217100000_add_wolf_shaman_alpha_wolf.sql` đã áp dụng trên DB Neon, và chạy `cargo test -- --ignored` khi anh trai cho phép.
2. Ảnh thẻ `alpha_wolf.webp` và `wolf_shaman.webp` trong `public/cards/` của FE. Prompt tạo ảnh nằm ở `docs/card-art-prompt.md` của FE. Chưa có ảnh thì thẻ chỉ hiện khung và tên.
3. Chơi thử trên iPhone. Đã thử một ván 9 người trên Chromium khổ 390×844 với BE không nối DB.
4. Đưa BE và FE lên cùng lúc.

## Rủi ro

- **Phải lên cùng lúc:** FE cũ không biết vai, lệnh và field mới, nên BE và FE phải lên cùng lúc.
- **Cân bằng:** bầy Sói mạnh lên ở mọi ván từ 2 Sói, vì lệch ý không còn mất lượt: chỉ cần một Sói chọn là bầy có mục tiêu để cắn. Nên chơi thử trước khi chốt.
- **Phòng 1 Sói (mặc định 5–6 người):** bật Sói Đầu Đàn thì phiếu x2 vô dụng, chỉ còn lợi thế soi ra Không rõ. Bật cả hai vai thì phải tăng lên 2 Sói.
