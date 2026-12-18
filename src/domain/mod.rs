pub mod disguise;
pub mod face;
pub mod game;
pub mod history;
pub mod lobby;
pub mod secret;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("nickname không được để trống")]
    NicknameEmpty,
    #[error("nickname tối đa {max} ký tự")]
    NicknameTooLong { max: usize },
    #[error("ảnh mặt phải là file JPEG")]
    FaceNotJpeg,
    #[error("ảnh mặt tối đa {max} byte")]
    FaceTooLarge { max: usize },
}
