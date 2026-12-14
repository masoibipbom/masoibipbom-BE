# Kiểm thử và vận hành

## Chọn kiểm thử

- Xác định hành vi quan sát được và rủi ro của thay đổi. Với logic quan trọng, kiểm tra trường hợp thành công, dữ liệu biên và lỗi có ý nghĩa; test không nên chỉ lặp lại từng dòng triển khai.
- Dùng unit test cho logic độc lập; integration test cho ranh giới thực sự quan trọng như route, serialization, transaction hoặc adapter. Tái sử dụng fixture và hạ tầng test của dự án.
- Kiểm tra authorization trên tài nguyên và tenant khi liên quan; kiểm tra tính nguyên tử, xung đột hoặc idempotency khi thay đổi phụ thuộc các bất biến đó.
- Tránh phụ thuộc mạng bên ngoài, thời gian thực hoặc thứ tự chạy khi không cần thiết. Test cần dịch vụ thật phải có cách thiết lập rõ ràng; không tự xóa hoặc thay đổi dữ liệu thật để chạy test.

## Lệnh kiểm tra

- Kiểm tra `Cargo.toml`, workspace, toolchain và CI để chọn phạm vi. Các lệnh thường hữu ích khi dự án hỗ trợ: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets` và `cargo test --workspace`.
- Dùng package, target và feature tương ứng với phần đã sửa; chỉ chạy `--all-features` hoặc `--locked` khi phù hợp với cấu hình và chính sách dự án. Không coi mọi tổ hợp feature là tương thích nếu chưa xác minh.
- Khi thay đổi đơn giản hoặc tài liệu, chọn kiểm tra tương xứng. Nếu lệnh thất bại, xác định nguyên nhân, sửa lỗi liên quan và báo trung thực lỗi môi trường hoặc lỗi có sẵn chưa giải quyết.
- Với thay đổi dependency, migration hoặc cấu hình triển khai, kiểm tra thêm những bước riêng mà dự án quy định và nêu rõ các điều kiện chưa thể tái hiện.

## Vận hành

- Xác thực cấu hình bắt buộc khi khởi động; thông báo lỗi đủ hữu ích nhưng không in giá trị bí mật. Dùng giá trị mặc định an toàn và phù hợp môi trường khi có cơ sở.
- Theo quy ước log và tracing hiện có; ghi đủ ngữ cảnh như tên thao tác và mã tương quan khi cần, không ghi payload nhạy cảm. Tránh log lặp gây nhiễu hoặc độ lớn nhãn metric không kiểm soát.
- Với tác vụ nền hoặc kết nối dài, xem xét readiness, shutdown, dọn tài nguyên và khả năng phục hồi nếu thay đổi tác động đến chúng. Không tự triển khai hoặc thay đổi dịch vụ ngoài phạm vi yêu cầu.
