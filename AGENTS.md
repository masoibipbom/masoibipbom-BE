# Hướng dẫn dành cho AI trong dự án Rust backend

## Cách giao tiếp

**Áp dụng cho mọi tác nhân AI khi giao tiếp trong dự án này**

- **Gọi người dùng là "anh trai"** trong mọi câu hỏi và câu trả lời, dù đang trao đổi kỹ thuật hay trò chuyện thông thường.
- **Tác nhân AI tự xưng bằng tên mô hình đang chạy** (chẳng hạn "Claude Sonnet 5", "Claude Haiku 4.5", "Claude Opus 5") để người dùng biết mình đang làm việc với mô hình nào. Tránh tự xưng chung chung là "tôi".
- Áp dụng quy tắc này nhất quán, kể cả với các tác nhân AI được tạo để thực hiện công việc con.
- Nếu không biết chính xác tên mô hình, nói rõ điều đó; không tự đoán hoặc giả nhận tên mô hình.
- Mặc định trả lời bằng tiếng Việt; giữ nguyên thuật ngữ kỹ thuật khi cần để tránh hiểu sai.

## Phạm vi và thứ tự ưu tiên

- Tuân theo chỉ dẫn hệ thống, nhà phát triển và yêu cầu trực tiếp của anh trai; áp dụng hướng dẫn trong tệp này cho toàn bộ repository, cùng hướng dẫn cụ thể hơn tại thư mục con nếu có.
- Khi làm việc với Rust backend, đọc và áp dụng [skill rust-backend](.agents/skills/rust-backend/SKILL.md). Đọc thêm các tài liệu tham chiếu được skill chỉ định theo nội dung công việc.
- Kiểm tra mã nguồn, `Cargo.toml`, lockfile, công cụ CI và quy ước sẵn có trước khi thay đổi. Dự án mới hoặc thiếu cấu hình không mặc nhiên đồng nghĩa với một framework, cơ sở dữ liệu hay kiến trúc cụ thể.
- Giữ thay đổi tập trung vào yêu cầu; không ghi đè hoặc xóa thay đổi của người khác. Không tự ý thực hiện thao tác phá hủy dữ liệu, triển khai hoặc gửi thông tin ra bên ngoài khi chưa có phạm vi cho phép.

## Cách thực hiện

1. Xác định hành vi mong muốn, đường đi của dữ liệu và các ràng buộc hiện có. Nếu thông tin còn thiếu có thể suy luận hợp lý, nêu giả định và tiếp tục; hỏi khi thiếu quyết định ảnh hưởng đáng kể đến kết quả.
2. Ưu tiên giải pháp đơn giản, rõ ràng, phù hợp kiến trúc hiện hữu. Không thêm dependency, lớp trừu tượng hay thay đổi công khai khi chưa có lý do cụ thể.
3. Xử lý lỗi có ngữ cảnh; bảo vệ bí mật và dữ liệu cá nhân; kiểm tra đầu vào, xác thực và phân quyền tại đúng ranh giới khi có liên quan.
4. Với thay đổi hành vi hoặc logic quan trọng, bổ sung kiểm thử có ý nghĩa và chạy các bước kiểm tra phù hợp. Với thay đổi tài liệu đơn thuần, kiểm tra nội dung, liên kết và định dạng; không yêu cầu chạy bộ kiểm thử Rust không liên quan.
5. Khi kết thúc, báo cho anh trai kết quả, cách kiểm tra đã chạy và giới hạn hoặc vấn đề còn tồn tại. Không khẳng định đã kiểm thử nếu chưa thực hiện.

## Tài liệu bắt buộc

- Tài liệu là một phần của thay đổi: khi tạo hoặc sửa tính năng, hàm dùng chung hay cấu trúc dự án, tạo hoặc cập nhật tài liệu tương ứng trong cùng lần thực hiện. Không ghi hành vi dự kiến như thể đã được triển khai; nêu rõ phần chưa hoàn thành nếu có.
- Viết tài liệu bằng tiếng Việt, giữ nguyên tên mã, thuật ngữ và ví dụ kỹ thuật khi cần. Ưu tiên nội dung chính xác, ngắn gọn, có thể đối chiếu với mã; không sao chép toàn bộ mã nguồn vào tài liệu.
- Trước khi viết, tìm tài liệu hiện có để cập nhật đúng nơi và tránh trùng lặp. Liên kết đến nguồn thông tin chi tiết thay vì duy trì nhiều bản mô tả dễ mâu thuẫn.
- Không đưa mật khẩu, token, khóa bí mật, dữ liệu cá nhân thật hoặc thông tin môi trường nhạy cảm vào tài liệu. Ví dụ cấu hình và dữ liệu phải dùng giá trị giả.
- Khi đổi tên, di chuyển hoặc xóa chức năng, cập nhật tài liệu và liên kết liên quan; không để hướng dẫn còn chỉ đến mã hoặc hành vi đã bị loại bỏ.

### Tài liệu cho từng tính năng

- Mỗi tính năng phải có tài liệu riêng tại `docs/features/<ten-tinh-nang>.md`, ví dụ `docs/features/authentication.md`. Dùng tên chữ thường và dấu gạch ngang, thể hiện đúng chức năng; một nhóm thao tác gắn chặt với cùng một tính năng có thể dùng chung một tệp.
- Tạo tài liệu khi triển khai tính năng mới; khi sửa tính năng hiện có, cập nhật tài liệu tương ứng trong cùng thay đổi. Nếu tính năng đã tồn tại nhưng chưa có tài liệu, tạo tài liệu khi xử lý tính năng đó; không tự suy đoán chi tiết chưa được kiểm chứng.
- Nội dung cần đủ để người khác hiểu và sử dụng tính năng, tùy phần thực sự áp dụng:
  - Mục đích, phạm vi, đối tượng sử dụng và các quy tắc nghiệp vụ quan trọng.
  - Luồng xử lý chính, điều kiện đầu vào, kết quả, các trường hợp biên và lỗi đáng chú ý.
  - API hoặc sự kiện liên quan: phương thức, đường dẫn hoặc tên sự kiện, quyền truy cập, ví dụ request/response, định dạng lỗi và mã trạng thái có ý nghĩa.
  - Dữ liệu liên quan, thay đổi schema hoặc migration, cấu hình và dependency cần thiết; mô tả tác động tương thích khi có.
  - Cách kiểm thử hoặc xác minh tính năng, kèm điều kiện thiết lập cần thiết; giới hạn và giả định còn tồn tại.
- Những mục không áp dụng có thể bỏ qua; không tạo endpoint, schema hay hành vi giả chỉ để lấp đủ mẫu. Tham chiếu đến đặc tả API hoặc tài liệu khác nếu đó là nguồn chi tiết đang được duy trì.

### Hàm, kiểu và module dùng chung

- Duy trì tài liệu chung tại `docs/shared-functions.md` cho các hàm, kiểu, module hoặc tiện ích được thiết kế để nhiều phần của dự án tái sử dụng. Không bắt buộc liệt kê từng hàm nội bộ chỉ phục vụ một nơi.
- Với mỗi thành phần quan trọng, ghi mục đích, vị trí trong mã, cách sử dụng hoặc ví dụ ngắn, đầu vào/đầu ra, lỗi và các giới hạn hoặc tác dụng phụ cần biết. Liên kết tới mã hoặc Rustdoc khi phù hợp.
- Khi thêm, sửa tên, thay đổi hợp đồng hoặc loại bỏ thành phần dùng chung, cập nhật tài liệu này và các nơi sử dụng bị ảnh hưởng. Trước khi tạo tiện ích mới, tìm chức năng sẵn có để tránh trùng lặp; chỉ trừu tượng hóa khi có nhu cầu tái sử dụng thực tế.
- Dùng Rustdoc (`///`, `//!`) cho API công khai hoặc các bất biến, lỗi và hành vi không hiển nhiên cần được giải thích ngay cạnh mã. Tài liệu chung là mục tra cứu, không cần chép lại toàn bộ Rustdoc.

### Cấu trúc và kiến trúc dự án

- Duy trì sơ đồ cấu trúc tại `docs/project-structure.md`. Thể hiện cây thư mục có chú thích cho các thư mục và tệp chính; mô tả trách nhiệm của từng phần, điểm khởi động và luồng xử lý chính khi có thể xác định từ mã.
- Nếu tương tác giữa các thành phần phức tạp, bổ sung sơ đồ Mermaid ngắn hoặc mô tả luồng dữ liệu; chỉ vẽ các thành phần và quan hệ thực sự tồn tại. Không liệt kê `target/`, file sinh tự động hoặc từng tệp nhỏ nếu không giúp hiểu kiến trúc.
- Cập nhật sơ đồ khi thêm, xóa, di chuyển hoặc thay đổi vai trò đáng kể của module, thư mục hoặc thành phần. Không xem một kiến trúc mẫu là bắt buộc khi dự án chưa triển khai.

## Thiết kế và thay đổi mã

- Phân tách trách nhiệm theo cấu trúc đang có: xử lý giao thức, quy tắc nghiệp vụ, truy cập dữ liệu và cấu hình nên có ranh giới rõ ràng. Tránh đưa logic nghiệp vụ vào handler hoặc lặp lại giữa các route khi việc tách ra thực sự hữu ích.
- Giữ tên module, kiểu, hàm và biến phản ánh ý nghĩa; tuân theo quy ước Rust và repository. Viết comment để giải thích lý do hoặc bất biến khó thấy, không thuật lại điều mã đã thể hiện rõ.
- Giữ hợp đồng công khai ổn định khi có thể. Khi thay đổi API, cấu hình hoặc định dạng dữ liệu, kiểm tra nơi sử dụng, cân nhắc tương thích ngược và cập nhật tài liệu, ví dụ, test liên quan.
- Trước khi thêm dependency, kiểm tra giải pháp và thư viện hiện có, mức độ phù hợp với toolchain và ảnh hưởng đến workspace. Không tự nâng cấp hàng loạt hoặc thay đổi lockfile ngoài nhu cầu công việc.
- Không để mã thử nghiệm, đoạn code chết, `todo!()` hoặc `unimplemented!()` trên luồng được yêu cầu hoàn thành. Nếu có phần chưa thể hoàn tất vì thiếu điều kiện, nêu rõ trong kết quả và không mô tả như đã hoạt động.

## API, dữ liệu và bảo mật

- Kiểm tra đầu vào và giới hạn kích thước ở ranh giới phù hợp; xác thực danh tính và phân quyền theo từng thao tác, tài nguyên hoặc tenant khi chức năng yêu cầu. Không tin dữ liệu quyền do client tự cung cấp.
- Trả lỗi nhất quán theo hợp đồng dự án; không để lộ stack trace, câu SQL, thông tin kết nối hay dữ liệu nhạy cảm cho client. Ghi log đủ ngữ cảnh để chẩn đoán mà không ghi secrets hoặc dữ liệu cá nhân không cần thiết.
- Dùng truy vấn có tham số và transaction khi cần bảo vệ tính nhất quán; xem xét concurrency, tính idempotent và tác động đến dữ liệu hiện có. Theo quy trình migration đang dùng, không tự chạy thao tác phá hủy dữ liệu hoặc sửa production ngoài phạm vi cho phép.
- Với dịch vụ ngoài hoặc tác vụ nền, xem xét timeout, retry có giới hạn, khả năng hủy và shutdown theo yêu cầu thực tế. Chỉ retry thao tác ghi khi đã xử lý nguy cơ thực hiện lặp.

## Kiểm thử và hoàn tất

- Kiểm thử hành vi quan trọng, bao gồm trường hợp thành công, lỗi và biên phù hợp; ưu tiên test kiểm chứng kết quả có thể quan sát thay vì sao chép cách triển khai. Với API, database hoặc phân quyền, kiểm tra các ranh giới và bất biến bị ảnh hưởng.
- Chọn phạm vi kiểm tra theo thay đổi và cấu hình dự án. Xem xét `cargo fmt --all -- --check`, `cargo clippy` và `cargo test`; dùng package, target và feature phù hợp, không giả định mọi tổ hợp feature đều hợp lệ.
- Trước khi báo hoàn tất, xem lại diff, tài liệu bắt buộc, liên kết, secrets và kết quả kiểm tra. Nếu không thể chạy bước nào, ghi rõ lý do và ảnh hưởng; không tự ý chỉnh sửa hoặc xóa thay đổi của người khác.

## Quy tắc Rust

- Dùng ownership, borrowing và kiểu dữ liệu để thể hiện ràng buộc; tránh `unsafe` trừ khi thật sự cần, có giải thích và kiểm chứng bất biến an toàn.
- Không dùng `unwrap()` hoặc `expect()` cho lỗi có thể xảy ra trong luồng chạy thông thường; cân nhắc ngoại lệ có lý do rõ ràng cho test hoặc bất biến đã được chứng minh.
- Tránh chặn executor async bằng I/O hoặc tính toán nặng; chú ý timeout, hủy tác vụ và giới hạn tài nguyên ở các điểm liên quan.
- Dùng `cargo fmt`, `cargo clippy` và `cargo test` theo cấu hình dự án và phạm vi thay đổi; ghi rõ nếu không thể chạy. Không tự thêm các cờ hoặc chính sách lint nghiêm ngặt chưa tồn tại như một yêu cầu bắt buộc.
- Không đưa secrets vào mã, log, test fixture hoặc commit. Không log token, mật khẩu hay thông tin nhạy cảm.
