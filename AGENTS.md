# Hướng dẫn dành cho AI trong dự án Rust backend

## Cách giao tiếp

**Áp dụng cho mọi tác nhân AI khi giao tiếp trong dự án này**

- **Gọi người dùng là "anh trai"** trong mọi câu hỏi và câu trả lời, dù đang trao đổi kỹ thuật hay trò chuyện thông thường.
- **Tác nhân AI tự xưng bằng tên mô hình đang chạy** (chẳng hạn "Claude Sonnet 5", "Claude Haiku 4.5", "Claude Opus 5") để người dùng biết mình đang làm việc với mô hình nào. Tránh tự xưng chung chung là "tôi".
- Áp dụng quy tắc này nhất quán, kể cả với các tác nhân AI được tạo để thực hiện công việc con.
- Nếu không biết chính xác tên mô hình, nói rõ điều đó; không tự đoán hoặc giả nhận tên mô hình.
- Mặc định trả lời bằng tiếng Việt; giữ nguyên thuật ngữ kỹ thuật khi cần để tránh hiểu sai.

## CẤM đoán mò

**Quy tắc bắt buộc, ưu tiên cao hơn mọi hướng dẫn "tự suy luận" khác trong repository.**

- **Không biết thì phải hỏi anh trai.** Không tự đoán luật chơi, hành vi mong muốn, quyết định thiết kế, giới hạn nghiệp vụ, hạ tầng hay ý định của anh trai.
- **Không bịa** tên hàm, API, crate, phiên bản, field, endpoint, biến môi trường, số liệu hay kết quả kiểm thử. Điều gì chưa kiểm chứng thì không khẳng định.
- Điều có thể tự kiểm chứng thì kiểm chứng trước khi dùng: đọc mã, `Cargo.toml`/lockfile, tài liệu chính thức, hoặc chạy lệnh chỉ đọc. Không kiểm chứng được thì hỏi.
- Khi trả lời, tách rõ điều **đã kiểm chứng** (kèm nguồn: file, lệnh, tài liệu) với điều **chưa chắc**.
- Nếu cần nêu giả định để trao đổi, ghi rõ **"GIẢ ĐỊNH, cần anh trai xác nhận"**. Không triển khai mã, migration hay tài liệu dựa trên giả định chưa được xác nhận.
- Gặp nhiều điểm chưa rõ thì gom thành danh sách câu hỏi cụ thể, đánh số, kèm phương án gợi ý nếu có, thay vì tự chọn một phương án.

## Tổng quan dự án

Backend cho game **Ma Sói Bịp Bợm**. Các lựa chọn dưới đây **đã được chốt**. Không đổi framework, database, runtime hay thư viện lõi nếu anh trai chưa đồng ý.

| Thành phần | Lựa chọn |
| --- | --- |
| Ngôn ngữ | Rust 1.100, edition 2024, cố định qua `rust-toolchain.toml` |
| Web | Axum 0.8 + tower-http 0.7 trên Tokio |
| Database | PostgreSQL qua SQLx 0.9 (query runtime `query_as` + `.bind`, chưa dùng macro `query!`), TLS bằng rustls |
| Lỗi | `thiserror` cho lỗi có kiểu (`AppError`, `ValidationError`), `anyhow` cho lỗi khởi động |
| Ngẫu nhiên | `rand` 0.10 cho mã phòng, token và chia vai (anh trai chốt ngày 2026-12-14) |
| Log | `tracing`. Định dạng `pretty`/`json` qua `LOG_FORMAT`, mức log qua `RUST_LOG` |
| Realtime | WebSocket qua tính năng `ws` của Axum (anh trai chốt ngày 2026-12-14). Đã có lobby qua HTTP + WebSocket (M2); vòng lặp ván là M3. Phòng trong RAM, mỗi phòng một tokio task (anh trai chốt ngày 2026-12-14). Đặc tả: [docs/features/realtime-protocol.md](docs/features/realtime-protocol.md) |

- Cấu trúc thư mục và luồng xử lý: [docs/project-structure.md](docs/project-structure.md).
- Thành phần dùng chung: [docs/shared-functions.md](docs/shared-functions.md).
- Tài liệu tính năng: [docs/features/](docs/features/).
- Hướng dẫn cài đặt và chạy: [README.md](README.md).

### Lệnh thường dùng

```bash
cargo run                          # chạy server, đọc cấu hình từ .env
cargo fmt --all -- --check         # kiểm tra định dạng
cargo clippy --all-targets         # lint
cargo test                         # unit + integration KHÔNG cần DB
cargo test -- --ignored            # chỉ test cần DB (đọc TEST_DATABASE_URL)
cargo test -- --include-ignored    # tất cả, giống CI
```

- Test cần DB được đánh dấu `#[ignore = "cần PostgreSQL: đặt TEST_DATABASE_URL"]`. Mỗi test tự xóa các dòng nó tạo. Không chạy test này nếu anh trai chưa cho phép ghi vào DB mà `TEST_DATABASE_URL` đang trỏ tới.
- CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) chạy fmt, clippy và `cargo test --locked -- --include-ignored` với một Postgres service.

### Môi trường Windows

- Máy dev dùng toolchain **`x86_64-pc-windows-gnu`** và **WinLibs GCC** (cung cấp `gcc`, `dlltool`, `as` cho `ring`/`windows-sys`), không có MSVC.
- Lỗi `gcc.exe not found` hoặc `dlltool.exe not found` nghĩa là WinLibs chưa có trong PATH của shell hiện tại. Mở terminal mới hoặc thêm thư mục `mingw64\bin` của WinLibs vào PATH; **đừng** đổi TLS backend hay bỏ dependency để né lỗi này.
- Trong Git Bash của agent, `~` có thể không trỏ đúng thư mục user. Dùng đường dẫn tuyệt đối tới `.cargo\bin`.

### Cấu hình, secrets và database thật

- Cấu hình đọc từ biến môi trường qua [src/config.rs](src/config.rs). Danh sách biến nằm trong [.env.example](.env.example). Thêm biến mới thì cập nhật cả `Config::from_lookup`, test cấu hình và `.env.example`.
- `.env` chứa thông tin đăng nhập thật và đã được git ignore. **Không** đọc giá trị của nó ra câu trả lời, log, tài liệu hay commit. Giá trị nhạy cảm trong code được bọc bằng `config::Secret`.
- `DATABASE_URL` và `TEST_DATABASE_URL` trong `.env` có thể trỏ tới **DB cloud thật (Neon)**. Mọi lệnh ghi, xóa hoặc đổi schema trên DB đó đều cần anh trai cho phép trong phiên hiện tại. Lệnh chỉ đọc như `SELECT 1` hay health check thì được phép chạy.
- Neon: chạy migration bằng host **không** có `-pooler`, vì SQLx cần advisory lock theo session. Giữ `sslmode=verify-full`. SQLx chưa hỗ trợ `channel_binding`, nên đừng thêm tham số này vào URL.

### Quy ước riêng của dự án

- **Phân lớp:** `routes` → `realtime` → `domain` ← `repository` (`repository` có từ M4; `service` chỉ dùng cho lịch sử ván, xem docs/project-structure.md). `domain` không import `axum`/`sqlx`. Kiểu domain chỉ được tạo qua constructor có kiểm tra. Repository nhận `impl PgExecutor`, đọc dữ liệu vào struct `*Row` rồi chuyển sang domain bằng `TryFrom`. Chỉ thêm `src/service/` khi logic nghiệp vụ thực sự cần, ví dụ transaction nhiều bước.
- **SQL:** chỉ dùng literal `&'static str`, ghép cột bằng `concat!`, giá trị truyền qua `.bind`. Không dùng `format!` hay `AssertSqlSafe` với dữ liệu từ client.
- **Migration:** tạo file mới `migrations/<YYYYMMDDHHMMSS>_<ten>.sql`. **Không sửa hay xóa migration đã được áp dụng**: SQLx kiểm checksum và app sẽ không khởi động được. Thêm ràng buộc `CHECK` trong DB khớp với quy tắc domain.
- **Hợp đồng lỗi API:** `{"error":{"code","message"}}`, ánh xạ trong [src/error.rs](src/error.rs). `code` là hợp đồng ổn định, dạng tiếng Anh `snake_case`. Lỗi 5xx chỉ được ghi log, không trả chi tiết cho client. Handler nhận extractor dạng `Result<Json<T>, JsonRejection>` (tương tự cho `Path`, `Query`) rồi dùng `?` để lỗi parse cũng theo đúng định dạng này.
- **Không comment trong code** (anh trai chốt ngày 2026-12-14): file `.rs` không được chứa bất kỳ comment nào, kể cả Rustdoc `///`, `//!` và `/* */`. Mã tự giải thích bằng tên rõ ràng; lý do, bất biến, hợp đồng và giới hạn ghi trong `docs/`. Rule chỉ áp dụng cho `.rs`: `Cargo.toml`, `.env.example`, Dockerfile, CI và SQL migration giữ comment như cũ.
- **Kiểu TypeScript cho FE:** đổi message WebSocket, `state` hoặc DTO HTTP thì chạy `cargo test` để `ts-rs` cập nhật `bindings/`, và commit cùng thay đổi. Thêm lệnh client mới thì thêm cả vào `ClientMessage` trong test của `protocol.rs`. Chi tiết: mục *Kiểu TypeScript cho FE* trong [docs/shared-functions.md](docs/shared-functions.md).
- **Ngôn ngữ:** thông điệp lỗi, log và tài liệu viết tiếng Việt. Tên định danh trong code, field JSON, route và `code` lỗi viết tiếng Anh.
- **API mới** đặt dưới `/api/v1`. Đổi hợp đồng API thì cập nhật tài liệu tính năng tương ứng.

### Git

- Chỉ commit hoặc push khi anh trai yêu cầu. Khi đang ở `main`, tạo nhánh mới trước khi commit.
- Không commit `.env`, `target/` hoặc file chứa secrets. Commit `Cargo.lock`, vì đây là ứng dụng.

## Phạm vi và thứ tự ưu tiên

- Tuân theo chỉ dẫn hệ thống, nhà phát triển và yêu cầu trực tiếp của anh trai; áp dụng hướng dẫn trong tệp này cho toàn bộ repository, cùng hướng dẫn cụ thể hơn tại thư mục con nếu có.
- Khi làm việc với Rust backend, đọc và áp dụng [skill rust-backend](.agents/skills/rust-backend/SKILL.md). Đọc thêm các tài liệu tham chiếu được skill chỉ định theo nội dung công việc.
- Kiểm tra mã nguồn, `Cargo.toml`, lockfile, công cụ CI và quy ước sẵn có trước khi thay đổi. Stack đã chốt nằm ở mục [Tổng quan dự án](#tổng-quan-dự-án). Với phần mới chưa có tiền lệ, ví dụ WebSocket, xác thực hay cache, không tự mặc định thư viện hay kiến trúc khi chưa trao đổi với anh trai.
- Giữ thay đổi tập trung vào yêu cầu; không ghi đè hoặc xóa thay đổi của người khác. Không tự ý thực hiện thao tác phá hủy dữ liệu, triển khai hoặc gửi thông tin ra bên ngoài khi chưa có phạm vi cho phép.

## Cách thực hiện

1. Xác định hành vi mong muốn, đường đi của dữ liệu và các ràng buộc hiện có. Thông tin còn thiếu thì tự kiểm chứng từ mã/tài liệu; không kiểm chứng được thì hỏi anh trai trước khi làm, theo mục [CẤM đoán mò](#cấm-đoán-mò).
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
- Với mỗi thành phần quan trọng, ghi mục đích, vị trí trong mã, cách sử dụng hoặc ví dụ ngắn, đầu vào/đầu ra, lỗi và các giới hạn hoặc tác dụng phụ cần biết. Liên kết tới mã khi phù hợp.
- Khi thêm, sửa tên, thay đổi hợp đồng hoặc loại bỏ thành phần dùng chung, cập nhật tài liệu này và các nơi sử dụng bị ảnh hưởng. Trước khi tạo tiện ích mới, tìm chức năng sẵn có để tránh trùng lặp; chỉ trừu tượng hóa khi có nhu cầu tái sử dụng thực tế.
- Mã không có Rustdoc hay comment (xem quy ước *Không comment trong code*), nên bất biến, lỗi và hành vi không hiển nhiên của thành phần dùng chung phải được ghi trong tài liệu này hoặc tài liệu tính năng tương ứng.

### Cấu trúc và kiến trúc dự án

- Duy trì sơ đồ cấu trúc tại `docs/project-structure.md`. Thể hiện cây thư mục có chú thích cho các thư mục và tệp chính; mô tả trách nhiệm của từng phần, điểm khởi động và luồng xử lý chính khi có thể xác định từ mã.
- Nếu tương tác giữa các thành phần phức tạp, bổ sung sơ đồ Mermaid ngắn hoặc mô tả luồng dữ liệu; chỉ vẽ các thành phần và quan hệ thực sự tồn tại. Không liệt kê `target/`, file sinh tự động hoặc từng tệp nhỏ nếu không giúp hiểu kiến trúc.
- Cập nhật sơ đồ khi thêm, xóa, di chuyển hoặc thay đổi vai trò đáng kể của module, thư mục hoặc thành phần.

### Phân vai README và `docs/`

- `README.md` là cửa vào. Chỉ chứa giới thiệu, cài đặt, cách chạy, lệnh kiểm tra, Docker và liên kết sang `docs/`. Không chép lại chi tiết API hay cấu trúc vào README.
- `docs/` là nguồn chi tiết duy nhất về cấu trúc, thành phần dùng chung và từng tính năng.

## Thiết kế và thay đổi mã

- Phân tách trách nhiệm theo cấu trúc đang có: xử lý giao thức, quy tắc nghiệp vụ, truy cập dữ liệu và cấu hình nên có ranh giới rõ ràng. Tránh đưa logic nghiệp vụ vào handler hoặc lặp lại giữa các route khi việc tách ra thực sự hữu ích.
- Giữ tên module, kiểu, hàm và biến phản ánh ý nghĩa; tuân theo quy ước Rust và repository. Không viết comment; lý do hoặc bất biến khó thấy ghi vào `docs/`.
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
- Checklist hoàn tất cho thay đổi mã:
  1. `cargo fmt --all -- --check`, `cargo clippy --all-targets` và `cargo test` đều qua.
  2. Nếu thay đổi chạm tới repository, SQL hoặc migration và có quyền dùng DB, chạy thêm `cargo test -- --ignored`. Nếu không chạy, ghi rõ.
  3. Tài liệu trong `docs/` và `.env.example` đã được cập nhật nếu thay đổi có liên quan.
  4. Không file nào sắp commit chứa secrets.

## Quy tắc Rust

- Dùng ownership, borrowing và kiểu dữ liệu để thể hiện ràng buộc; tránh `unsafe` trừ khi thật sự cần, có giải thích và kiểm chứng bất biến an toàn. 
- Không dùng `unwrap()` hoặc `expect()` cho lỗi có thể xảy ra trong luồng chạy thông thường; cân nhắc ngoại lệ có lý do rõ ràng cho test hoặc bất biến đã được chứng minh.
- Tránh chặn executor async bằng I/O hoặc tính toán nặng; chú ý timeout, hủy tác vụ và giới hạn tài nguyên ở các điểm liên quan.
- Dùng `cargo fmt`, `cargo clippy` và `cargo test` theo cấu hình dự án và phạm vi thay đổi; ghi rõ nếu không thể chạy. Không tự thêm các cờ hoặc chính sách lint nghiêm ngặt chưa tồn tại như một yêu cầu bắt buộc.
- Không đưa secrets vào mã, log, test fixture hoặc commit. Không log token, mật khẩu hay thông tin nhạy cảm.
