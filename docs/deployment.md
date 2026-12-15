# Triển khai lên Render

## Mục đích và phạm vi

Backend chạy trên [Render](https://render.com) dưới dạng một web service Docker. Cấu hình service nằm trong repo tại [render.yaml](../render.yaml) (Render Blueprint), nên thay đổi hạ tầng đi qua review như mã. Chưa có môi trường staging: chỉ nhánh `main` được deploy.

## Luồng CI/CD

```mermaid
flowchart LR
    push["push / merge vào main"] --> ci["GitHub Actions: fmt, clippy, test"]
    ci -- "mọi check qua" --> render["Render build Dockerfile và deploy"]
    ci -- "có check fail" --> stop["không deploy"]
```

1. Push hoặc merge vào `main` kích hoạt [CI](../.github/workflows/ci.yml).
2. `autoDeployTrigger: checksPass` khiến Render chỉ deploy khi **mọi** GitHub check của commit đó có kết quả `success`, `neutral` hoặc `skipped`. Commit không có check nào, hoặc có check fail, sẽ không được deploy ([tài liệu Render](https://render.com/docs/deploys)).
3. Render build [Dockerfile](../Dockerfile) rồi chạy container, dùng `GET /health/live` làm health check của service.
4. Khi khởi động, app tự chạy migration vì `DATABASE_RUN_MIGRATIONS=true`.

Push lên `dev` không chạy CI và không deploy.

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

## Thiết lập lần đầu

Service cũ (`https://masoibipbom-be.onrender.com`) được tạo tay trên dashboard. Cách đã chốt: tạo service mới từ Blueprint, chạy ổn rồi mới xóa service cũ. Các bước làm trên dashboard Render và Vercel:

1. Merge `render.yaml` vào `main`. Render đọc Blueprint từ nhánh này.
2. Trên dashboard Render, tạo Blueprint mới từ repo `masoibipbom/masoibipbom-BE`, nhánh `main`.
3. Render báo trùng với tài nguyên có sẵn thì chọn tạo mới. Tên `masoibipbom-be` đã bị service cũ dùng, nên service mới nhận tên có hậu tố và URL `*.onrender.com` khác.
4. Nhập giá trị `DATABASE_URL` khi được hỏi.
5. Chờ deploy xong, kiểm tra `GET <URL mới>/health/ready` trả `{"status":"ok"}`.
6. Cập nhật URL backend trong FE trên Vercel sang URL mới, rồi thử tạo phòng và chơi một ván.
7. Xóa service cũ trên dashboard.

## Vận hành

- **Bỏ qua deploy cho một commit:** thêm `[skip render]` hoặc `[render skip]` vào commit message.
- **Push liên tiếp lên `main`:** CI đặt `cancel-in-progress`, nên lượt CI của commit cũ bị hủy và commit đó không được deploy. Commit mới nhất vẫn deploy bình thường.
- **Deploy làm mất phòng đang chơi:** phòng nằm trong RAM, xem [realtime-protocol.md](features/realtime-protocol.md). Mỗi lần deploy là một tiến trình mới, nên các phòng và ván đang diễn ra trên bản cũ không còn.
- **Migration:** chạy lúc khởi động trên DB của production. Không sửa migration đã áp dụng (xem [AGENTS.md](../AGENTS.md)), nếu không app sẽ không khởi động được và deploy sẽ fail health check.

## Giới hạn hiện tại

- Chưa có môi trường staging cho `dev`.
- Gói free: ngủ khi không có traffic, 1 instance, không có `preDeployCommand`.
