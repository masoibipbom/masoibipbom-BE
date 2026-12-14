---
name: rust-backend
description: Thiết kế, triển khai, sửa lỗi và kiểm thử backend Rust trong repository; áp dụng khi thay đổi API, xử lý bất đồng bộ, dữ liệu hoặc vận hành dịch vụ Rust.
---

# Rust backend

## Giao tiếp bắt buộc

Trong mọi câu hỏi và câu trả lời, gọi người dùng là "anh trai" và tự xưng bằng tên mô hình đang chạy. Không tự đoán tên mô hình nếu không biết. Quy tắc này cũng áp dụng cho mọi tác nhân con nếu được phép sử dụng.

## Quy trình

1. Đọc `AGENTS.md` có hiệu lực và tìm hướng dẫn gần khu vực sửa đổi. Khảo sát workspace, `Cargo.toml`, phiên bản Rust, feature flags, cấu hình, mã liên quan, test và CI trước khi chọn giải pháp.
2. Làm rõ đầu vào, đầu ra, lỗi, hành vi biên và khả năng tương thích. Giữ nguyên framework và quy ước đang có; khi dự án chưa chọn công nghệ, không coi bất kỳ lựa chọn nào là mặc định. CẤM đoán mò: điều gì không kiểm chứng được từ mã, cấu hình hay tài liệu thì hỏi anh trai trước khi làm (xem mục "CẤM đoán mò" trong `AGENTS.md`).
3. Thực hiện thay đổi nhỏ nhất đáp ứng yêu cầu. Theo dõi dữ liệu qua ranh giới HTTP, nghiệp vụ và lưu trữ khi chúng liên quan; giữ logic nghiệp vụ độc lập với chi tiết giao thức ở mức phù hợp với dự án.
4. Chọn tài liệu chi tiết theo công việc:
   - [Rust, async và lỗi](references/rust-async.md): ownership, xử lý lỗi, concurrency, tài nguyên và dependency.
   - [API, dữ liệu và bảo mật](references/api-data-security.md): hợp đồng API, phân quyền, database, migration và dịch vụ ngoài.
   - [Kiểm thử và vận hành](references/testing-operations.md): chiến lược kiểm thử, lệnh xác minh, cấu hình và khả năng quan sát.
5. Kiểm chứng các nhánh quan trọng và các bất biến thay đổi; chạy các lệnh phù hợp với workspace và môi trường. Nếu thiếu dịch vụ, công cụ hay quyền truy cập, ghi rõ những gì chưa kiểm chứng và lý do.
6. Trình bày kết quả thực tế, kiểm tra đã chạy, rủi ro hoặc việc còn lại bằng ngôn ngữ rõ ràng. Không báo thành công dựa trên kiểm tra chưa chạy.

## Nguyên tắc áp dụng

- Tôn trọng yêu cầu trực tiếp và kiến trúc hiện có; không tự mở rộng phạm vi sang triển khai, thay đổi hệ thống ngoài hay xóa dữ liệu.
- Không giả định một phiên bản crate, API framework hoặc tính năng đang tồn tại. Xem cấu hình và tài liệu phù hợp khi cần; không nâng cấp dependency chỉ để giải quyết vấn đề không liên quan.
- Ưu tiên kiểu dữ liệu rõ ràng, lỗi có ngữ cảnh, tài nguyên có giới hạn và hành vi quan sát được. Không lộ secrets hoặc dữ liệu cá nhân qua lỗi, log hay fixture.
- Chỉ áp dụng các hướng dẫn chuyên sâu khi thực sự liên quan. Không thêm test máy móc cho thay đổi tài liệu hoặc các thay đổi đơn giản, dễ hoàn tác.
