# API, dữ liệu và bảo mật

## Hợp đồng API

- Khảo sát route, schema, trạng thái HTTP và quy ước lỗi hiện có trước khi chỉnh sửa. Kiểm tra tương thích ngược với client và cập nhật tài liệu hoặc đặc tả API khi hợp đồng thay đổi.
- Xác thực dữ liệu bên ngoài tại ranh giới: định dạng, độ dài, phạm vi, kích thước payload và quan hệ nghiệp vụ. Dùng mã lỗi rõ ràng, không tiết lộ chi tiết nội bộ.
- Với danh sách hoặc dữ liệu lớn, cân nhắc phân trang, giới hạn và thứ tự ổn định. Xác định hành vi trùng lặp và idempotency khi thao tác có thể được gửi lại.
- Chỉ cấu hình CORS, cookie, cache và header liên quan theo mô hình triển khai thực tế; không mở rộng truy cập chỉ để vượt qua lỗi phát triển.

## Xác thực và phân quyền

- Xác định danh tính và quyền truy cập cho từng thao tác cần bảo vệ, kể cả quyền trên từng tài nguyên hoặc tenant. Không tin ID, vai trò hay tenant do client tự khai khi chưa được kiểm chứng.
- Dùng cơ chế hiện có để xử lý mật khẩu, token và secret; không tự xây thuật toán mật mã. Không log hoặc trả lại mật khẩu, token, khóa và thông tin cá nhân không cần thiết.
- Cấu hình secret qua cơ chế dự án hoặc môi trường phù hợp; không commit giá trị thật. Dùng fixture giả, không sao chép dữ liệu sản xuất vào test.

## Database và migration

- Kiểm tra schema, chỉ mục, transaction và công cụ migration hiện hành. Dùng query có tham số; không nối chuỗi từ đầu vào để tạo SQL.
- Xác định ranh giới transaction theo bất biến nghiệp vụ, mức cô lập và khả năng tranh chấp. Tránh giữ transaction trong lúc gọi mạng ngoài; xử lý lỗi và rollback theo cơ chế của thư viện.
- Xem xét số query, N+1, chỉ mục và giới hạn kết quả khi có nguy cơ thực tế. Không thêm chỉ mục hoặc thay đổi schema theo phỏng đoán mà không xem xét chi phí ghi và dữ liệu hiện tại.
- Thiết kế migration phù hợp dữ liệu đang tồn tại, thứ tự triển khai và khả năng khôi phục. Không tự chạy migration phá hủy hoặc sửa dữ liệu production nếu chưa được cho phép; nêu rõ tác động và điều kiện chạy.

## Tích hợp bên ngoài

- Kiểm tra timeout, giới hạn kích thước phản hồi, lỗi mạng và hành vi khi dịch vụ phụ thuộc không khả dụng. Retry có giới hạn và phù hợp với idempotency; không tiết lộ credential trong URL hoặc log.
- Kiểm soát đích truy cập khi người dùng có thể cung cấp URL; theo chính sách mạng của dự án để giảm nguy cơ truy cập tài nguyên nội bộ ngoài ý muốn.
