//! Kiểu dữ liệu và quy tắc nghiệp vụ thuần.
//!
//! Module này không phụ thuộc HTTP hay SQL: giá trị chỉ được tạo qua constructor
//! có kiểm tra, nên mọi nơi nhận được kiểu domain đều có thể tin bất biến của nó.

pub mod pagination;
pub mod room;

/// Lỗi dữ liệu đầu vào vi phạm quy tắc nghiệp vụ.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("tên phòng không được để trống")]
    RoomNameEmpty,
    #[error("tên phòng tối đa {max} ký tự")]
    RoomNameTooLong { max: usize },
    #[error("số người chơi tối đa phải nằm trong khoảng {min}..={max}")]
    MaxPlayersOutOfRange { min: u8, max: u8 },
    #[error("`limit` phải nằm trong khoảng 1..={max}")]
    PageLimitOutOfRange { max: u32 },
}
