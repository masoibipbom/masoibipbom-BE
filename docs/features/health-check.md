# Health check

## Mục đích

Cho load balancer / orchestrator (Docker, Kubernetes…) biết tiến trình còn sống và đã sẵn sàng nhận traffic. Không yêu cầu xác thực. Mã nguồn: [routes/health.rs](../../src/routes/health.rs).

## API

| Method | Path | Kiểm tra | Kết quả |
| --- | --- | --- | --- |
| GET | `/health/live` | Chỉ cần tiến trình trả lời, không chạm DB | `200 {"status":"ok"}` |
| GET | `/health/ready` | Chạy `SELECT 1` qua pool | `200 {"status":"ok"}` hoặc `503 {"status":"unavailable"}` |

- Khi DB lỗi, `/health/ready` ghi log WARN kèm nguyên nhân, nhưng response không chứa chi tiết.
- Thời gian chờ tối đa phụ thuộc `DATABASE_ACQUIRE_TIMEOUT_SECS` và `HTTP_REQUEST_TIMEOUT_SECS`.
- Dùng `live` cho liveness probe. Dùng `ready` cho readiness probe; không dùng `ready` làm liveness, kẻo DB chập chờn làm container bị restart liên tục.

## Kiểm thử

- [tests/http.rs](../../tests/http.rs): `live` trả 200 kèm `x-request-id`; `ready` trả 503 khi không có DB.
- [tests/health_db.rs](../../tests/health_db.rs): `ready` trả 200 khi có DB (test `--ignored`).
