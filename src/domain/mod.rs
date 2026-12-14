pub mod game;
pub mod pagination;
pub mod room;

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
