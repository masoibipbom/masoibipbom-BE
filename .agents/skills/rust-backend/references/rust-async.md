# Rust, async và xử lý lỗi

## Thiết kế Rust

- Đọc API hiện có và ràng buộc phiên bản Rust trước khi dùng tính năng ngôn ngữ hoặc crate mới. Ưu tiên kiểu cụ thể, `enum` cho trạng thái hữu hạn và giá trị mới có kiểm tra cho dữ liệu có bất biến quan trọng.
- Mượn dữ liệu khi vòng đời cho phép; dùng dữ liệu sở hữu khi cần lưu trữ hoặc chuyển qua ranh giới tác vụ. Không thêm `clone`, `Arc` hay lock chỉ để làm vừa compiler mà không hiểu chi phí và quyền sở hữu.
- Dùng iterator hoặc vòng lặp theo cách dễ đọc; tránh cấp phát và sao chép không cần thiết trên đường xử lý nóng. Chỉ tối ưu dựa trên yêu cầu hoặc đo đạc, không đánh đổi tính đúng đắn để dự đoán hiệu năng.
- Dùng `unsafe` chỉ khi cần thiết và giải thích bất biến an toàn tại chỗ; kiểm tra kỹ vòng đời, aliasing, đồng bộ và các tiền điều kiện. Ưu tiên API an toàn có sẵn.

## Lỗi và ranh giới

- Dùng `Result` cho lỗi có thể phục hồi và thêm ngữ cảnh giúp xác định thao tác thất bại. Chuyển đổi lỗi nội bộ thành lỗi công khai ổn định tại ranh giới phù hợp; không trả stack trace, câu SQL hoặc bí mật cho client.
- Tránh `unwrap`, `expect`, `panic` và indexing không kiểm tra đối với đầu vào hoặc lỗi vận hành thông thường. Trong test, các cách này có thể phù hợp khi làm rõ nguyên nhân thất bại; với bất biến nội bộ phải có lý do rõ ràng.
- Không âm thầm bỏ qua lỗi, retry mọi lỗi hoặc biến mọi lỗi thành cùng một trạng thái thành công. Phân biệt lỗi validation, không tìm thấy, xung đột, từ chối quyền và lỗi phụ thuộc khi hợp đồng cần điều đó.

## Async và concurrency

- Không giữ lock qua `.await` nếu có thể tránh; giảm phạm vi lock và xem xét thứ tự lấy lock để tránh deadlock. Chọn primitive async hay đồng bộ theo thời gian giữ lock và runtime thực tế.
- Không chạy I/O đồng bộ hoặc tác vụ CPU nặng trực tiếp trên executor; dùng phương án blocking phù hợp runtime, đồng thời giới hạn số tác vụ và tài nguyên.
- Xác định timeout, hủy, shutdown và giới hạn concurrency tại các điểm gọi ngoài hoặc xử lý nền có liên quan. Đảm bảo tác vụ bị hủy không để lại trạng thái nghiệp vụ dở dang; dùng transaction hoặc cơ chế khôi phục khi cần.
- Retry có giới hạn, backoff và chỉ áp dụng cho lỗi phù hợp; cân nhắc idempotency trước khi thử lại thao tác ghi. Tránh tạo vòng lặp retry vô hạn hoặc khuếch đại tải.

## Dependency

- Kiểm tra khả năng sẵn có trong standard library và dependency hiện hành. Nếu cần crate mới, chọn crate phù hợp yêu cầu, tính tương thích và cách bảo trì; giới hạn feature theo nhu cầu khi có ích.
- Tôn trọng chính sách lockfile và cấu hình workspace hiện hữu; xem lại thay đổi dependency, license và tác động bảo mật theo quy trình dự án. Không hứa hẹn tính an toàn chỉ dựa trên tên crate.
