# Kế hoạch: thêm Sói Pháp Sư và Sói Đầu Đàn

> **Trạng thái (2026-12-17): BE đã code xong, chưa commit. Migration chưa chạy trên DB Neon. FE chưa làm.** Anh trai duyệt hết các đề xuất ngày 2026-12-17. Luật nằm ở [game-rules.md](../game-rules.md#bầy-sói-bỏ-phiếu), giao thức ở [realtime-protocol.md](../features/realtime-protocol.md), nhật ký ở [game-history.md](../features/game-history.md) và [truth-film.md](../features/truth-film.md). Các tài liệu đó là nguồn chính; file này chỉ theo dõi phần còn lại và sẽ được xóa khi xong hết.

Mã vai: `wolf_shaman`, `alpha_wolf`. Lệnh: `shaman_hex {target}`.

## Việc còn lại

1. Chạy migration `20261217100000_add_wolf_shaman_alpha_wolf.sql` và `cargo test -- --ignored` trên DB, khi anh trai cho phép.
2. Làm FE theo mục dưới.
3. Chơi thử trên trình duyệt, rồi trên iPhone.
4. Đưa BE và FE lên cùng lúc.

## FE (repo `masoibipbom-FE`)

- Chạy `pnpm sync:protocol` để lấy kiểu mới từ `bindings/`.
- Thêm công tắc, tên, hướng dẫn và ảnh thẻ cho 2 vai. Ảnh thẻ chưa có.
- Khung yểm trong màn thảo luận, theo prompt `shaman_hex`.
- **Tránh lộ Sói Pháp Sư:** `GameScreen.tsx` hiện nhãn "Cần thao tác" và câu "Ván đang chờ bạn thao tác" khi có prompt chưa gửi. Ban ngày chỉ Sói Pháp Sư có prompt, nên phải tắt hai chỗ này cho `shaman_hex`, nếu không người ngồi cạnh liếc qua là biết.
- Màn cắn: bỏ câu "Cả bầy phải chọn trùng một người", ghi x2 cạnh Sói Đầu Đàn (`knowledge.wolf_roles`), đánh dấu người đang bị yểm (`knowledge.hexed`).
- Các chỗ đang so `role === 'werewolf'` phải tính cả hai vai mới: `role-review.ts` và cảnh liệt kê Sói trong `build-film.ts`.
- Phim: câu "Sói … cắn …" đang liệt kê mọi Sói đã chọn. Với luật mới phải chỉ nêu Sói chọn đúng người bị cắn. Câu "không chọn trùng một người nên không cắn được ai" không còn đúng, phải bỏ. Thêm cảnh yểm.

## Rủi ro

- **Phải lên cùng lúc:** FE cũ không biết vai, lệnh và field mới, nên BE và FE phải lên cùng lúc.
- **Cân bằng:** bầy Sói mạnh lên ở mọi ván từ 2 Sói, vì lệch ý không còn mất lượt: chỉ cần một Sói chọn là bầy có mục tiêu để cắn. Nên chơi thử trước khi chốt.
- **Phòng 1 Sói (mặc định 5–6 người):** bật Sói Đầu Đàn thì phiếu x2 vô dụng, chỉ còn lợi thế soi ra Không rõ. Bật cả hai vai thì phải tăng lên 2 Sói.
