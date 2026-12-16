# Triển khai lên Render

## Mục đích và phạm vi

Backend chạy trên [Render](https://render.com) dưới dạng một web service Docker. Cấu hình service nằm trong repo tại [render.yaml](../render.yaml) (Render Blueprint), nên thay đổi hạ tầng đi qua review như mã. Chưa có môi trường staging: chỉ nhánh `main` được deploy.

| | |
| --- | --- |
| URL production | `https://masoibipbom-be-j0ok.onrender.com` |
| Service | `masoibipbom-be`, nhãn "Blueprint managed" trên dashboard |
| Blueprint | `masoibipbom`, liên kết repo `masoibipbom/masoibipbom-BE`, nhánh `main` |
| FE gọi tới | `https://masoibipbom.vercel.app` (khớp `CORS_ALLOWED_ORIGINS`) |

## Luồng CI/CD

```mermaid
flowchart LR
    push["merge PR vào main"] --> ci["GitHub Actions: fmt, clippy, test"]
    ci -- "mọi check qua" --> render["Render build Dockerfile và deploy"]
    ci -- "có check fail" --> stop["không deploy"]
```

1. Merge PR vào `main` kích hoạt [CI](../.github/workflows/ci.yml). Chỉ admin mới push thẳng được lên `main`, xem [Bảo vệ nhánh `main`](#bảo-vệ-nhánh-main).
2. `autoDeployTrigger: checksPass` khiến Render chỉ deploy khi **mọi** GitHub check của commit đó có kết quả `success`, `neutral` hoặc `skipped`. Commit không có check nào, hoặc có check fail, sẽ không được deploy ([tài liệu Render](https://render.com/docs/deploys)).
3. Render build [Dockerfile](../Dockerfile) rồi chạy container, dùng `GET /health/live` làm health check của service.
4. Khi khởi động, app tự chạy migration vì `DATABASE_RUN_MIGRATIONS=true`.

Push lên `dev` không chạy CI và không deploy.

## Bảo vệ nhánh `main`

`main` được bảo vệ bằng ruleset `protect-main` trên GitHub (tạo ngày 2026-12-16), xem và sửa tại **Settings > Rules > Rulesets** của repo. Ruleset nhắm vào default branch (`~DEFAULT_BRANCH`) thay vì ghi cứng tên `main`.

| Luật | Cấu hình |
| --- | --- |
| Bắt buộc qua Pull Request | Không push thẳng lên `main`. Số approve tối thiểu là `0`, vì GitHub không cho tác giả tự approve PR của mình |
| Status check bắt buộc | Job `check` trong [ci.yml](../.github/workflows/ci.yml), chỉ nhận kết quả từ app GitHub Actions. Không bắt branch phải cập nhật theo `main` trước khi merge |
| Chặn force push | Có |
| Chặn xóa nhánh | Có |
| Bypass | Role **Repository admin**, luôn được bypass |

Quy trình làm việc:

1. Tạo nhánh từ `main`, commit và push nhánh đó.
2. Mở PR vào `main`. CI chạy với sự kiện `pull_request`.
3. Job `check` xanh thì merge được. Merge xong, CI chạy lại trên `main` và Render deploy theo [Luồng CI/CD](#luồng-cicd).

Lưu ý:

- **Đổi tên job CI:** status check bắt buộc khớp theo tên job (`check`). Đổi tên job hay tách job trong `ci.yml` mà không cập nhật ruleset thì mọi PR bị treo ở trạng thái chờ check, không merge được.
- **Admin push thẳng lên `main`:** vẫn được vì có bypass. Render vẫn chỉ deploy khi CI của commit đó xanh.

Kiểm tra các luật đang áp lên `main` bằng GitHub CLI:

```bash
gh api repos/masoibipbom/masoibipbom-BE/rules/branches/main
```

## Cấu hình trong `render.yaml`

| Field | Giá trị | Ghi chú |
| --- | --- | --- |
| `type` / `runtime` | `web` / `docker` | Build từ `./Dockerfile`, context là gốc repo |
| `name` | `masoibipbom-be` | |
| `region` | `singapore` | Không đổi được sau khi tạo service |
| `plan` | `free` | Gói free không có `preDeployCommand`, nên migration chạy lúc app khởi động |
| `branch` | `main` | |
| `healthCheckPath` | `/health/live` | Không dùng `/health/ready` để DB chập chờn không làm service bị coi là hỏng, xem [health-check.md](features/health-check.md) |
| `autoDeployTrigger` | `checksPass` | Deploy sau khi CI xanh |

`APP_HOST=0.0.0.0` và `APP_PORT=8080` đã được đặt trong Dockerfile nên không khai báo lại.

### Biến môi trường

| Biến | Giá trị trên Render |
| --- | --- |
| `DATABASE_URL` | `sync: false`: nhập trên dashboard, không lưu trong repo. Neon: dùng host **không** có `-pooler`, giữ `sslmode=verify-full`, không có `channel_binding` |
| `DATABASE_RUN_MIGRATIONS` | `true` |
| `CORS_ALLOWED_ORIGINS` | `https://masoibipbom.vercel.app` |
| `LOG_FORMAT` | `json` |
| `RUST_LOG` | `masoibipbom=info,tower_http=info,sqlx=warn` |

Các biến còn lại dùng mặc định trong [src/config.rs](../src/config.rs). Ý nghĩa từng biến: [.env.example](../.env.example).

Đổi giá trị một biến có `value` thì sửa `render.yaml` rồi merge vào `main`. Sửa trực tiếp trên dashboard sẽ bị ghi đè ở lần sync Blueprint kế tiếp ([tài liệu Render](https://render.com/docs/infrastructure-as-code)).

## Tạo service từ Blueprint

Dùng khi cần dựng lại service, ví dụ chuyển workspace hoặc lỡ xóa service. Các bước trên dashboard Render:

1. Bấm **New > Blueprint**.
2. Bấm **Connect** cạnh repo `masoibipbom/masoibipbom-BE`.
3. Đặt tên Blueprint, chọn nhánh `main`. Để trống **Blueprint Path** vì `render.yaml` nằm ở gốc repo.
4. Xem danh sách thay đổi. Dòng phải là **Create web service**: Render tạo service mới, không nhận service có sẵn trùng tên. Nếu `render.yaml` có lỗi, trang này hiện chi tiết lỗi.
5. Bấm **Deploy Blueprint**, chờ sync xong.
6. Mở service mới, vào tab **Environment** kiểm tra `DATABASE_URL` đã có giá trị. Thiếu thì thêm vào, lưu rồi deploy lại: app dừng ngay khi thiếu biến này.
7. Kiểm tra `GET <URL service>/health/ready` trả `{"status":"ok"}`.
8. Service mới có thể nhận URL `*.onrender.com` kèm hậu tố khác, như lần tạo ngày 2026-12-15 nhận `-j0ok`. Cập nhật URL backend trong FE trên Vercel và bảng ở đầu tài liệu này.

### Lịch sử

- 2026-12-15: chuyển từ service tạo tay trên dashboard (`masoibipbom-BE`, URL `https://masoibipbom-be.onrender.com`) sang service do Blueprint quản lý. Service mới giữ tên `masoibipbom-be` nhưng URL có hậu tố `-j0ok`. Service cũ đã bị xóa, URL cũ không còn dùng được.

## Vận hành

- **Bỏ qua deploy cho một commit:** thêm `[skip render]` hoặc `[render skip]` vào commit message.
- **Push liên tiếp lên `main`:** CI đặt `cancel-in-progress`, nên lượt CI của commit cũ bị hủy và commit đó không được deploy. Commit mới nhất vẫn deploy bình thường.
- **Deploy làm mất phòng đang chơi:** phòng nằm trong RAM, xem [realtime-protocol.md](features/realtime-protocol.md). Mỗi lần deploy là một tiến trình mới, nên các phòng và ván đang diễn ra trên bản cũ không còn.
- **Migration:** chạy lúc khởi động trên DB của production. Không sửa migration đã áp dụng (xem [AGENTS.md](../AGENTS.md)), nếu không app sẽ không khởi động được và deploy sẽ fail health check.

## Giới hạn hiện tại

- Chưa có môi trường staging cho `dev`.
- Gói free: ngủ khi không có traffic, 1 instance, không có `preDeployCommand`.
