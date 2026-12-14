//! Truy cập dữ liệu PostgreSQL.
//!
//! Quy ước:
//! - Luôn dùng query có tham số (`.bind`), không nối chuỗi đầu vào vào SQL.
//! - Đọc vào struct `*Row` riêng rồi chuyển sang kiểu domain; dữ liệu sai bất biến
//!   được báo như lỗi decode thay vì bị bỏ qua.
//! - Hàm nhận `impl PgExecutor` để dùng được cả với pool lẫn transaction.

pub mod room;

/// Bọc lỗi chuyển đổi dòng dữ liệu thành `sqlx::Error::Decode`.
fn decode_error(error: impl std::error::Error + Send + Sync + 'static) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}
