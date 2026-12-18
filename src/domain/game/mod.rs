pub mod flow;
pub mod log;
pub mod night;
pub mod player;
pub mod role;
pub mod settings;
pub mod state;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GameError {
    #[error("`{field}` phải nằm trong khoảng {min}..={max}")]
    SettingOutOfRange {
        field: &'static str,
        min: u32,
        max: u32,
    },
    #[error("số người chơi tối đa ({max_players}) nhỏ hơn số người chơi trong phòng ({players})")]
    MaxPlayersBelowPlayerCount { max_players: u8, players: u8 },
    #[error(
        "bộ vai phải còn ít nhất 1 Dân: {wolves} Sói + {specials} vai đặc biệt với {players} người chơi"
    )]
    NoVillagerLeft {
        wolves: u8,
        specials: u8,
        players: u8,
    },
    #[error(
        "số Sói phải ít hơn một nửa số người: {players} người chơi thì tối đa {max} Sói, đang chọn {wolves}"
    )]
    TooManyWolves { wolves: u8, max: u8, players: u8 },
    #[error(
        "bật {wolf_roles} vai Sói đặc biệt nhưng ván chỉ có {wolves} Sói: tăng số Sói hoặc tắt bớt vai"
    )]
    WolfRolesExceedWolves { wolf_roles: u8, wolves: u8 },
    #[error("cần ít nhất {min} người chơi, hiện có {players}")]
    NotEnoughPlayers { min: u8, players: u8 },
    #[error("lệnh không hợp lệ ở pha hiện tại")]
    InvalidPhase,
    #[error("bạn không có lượt hành động này")]
    NotYourTurn,
    #[error("bạn đã gửi hành động ở bước này")]
    AlreadySubmitted,
    #[error("mục tiêu không còn sống hoặc không có trong ván")]
    TargetNotAlive,
    #[error("không được chọn chính mình")]
    TargetIsSelf,
    #[error("không được bảo vệ cùng một người 2 đêm liền")]
    GuardRepeatTarget,
    #[error("không được đặt bẫy lên cùng một người 2 đêm liền")]
    TrapRepeatTarget,
    #[error("bình thuốc này đã được dùng")]
    PotionUsed,
    #[error("đêm nay không ai bị Sói cắn để cứu")]
    NothingToSave,
    #[error("phải ghép 2 người khác nhau")]
    LoversMustDiffer,
    #[error("phải mê hoặc đúng {needed} người khác nhau")]
    CharmCount { needed: usize },
    #[error("người này đã bị mê hoặc")]
    AlreadyCharmed,
    #[error("phải điều tra 2 người khác nhau")]
    DetectiveTargetsMustDiffer,
    #[error("không được yểm người trong bầy Sói")]
    HexTargetIsWolf,
    #[error("đêm nay Sói phải cắn đúng {needed} người")]
    BiteCount { needed: usize },
    #[error("phải cắn 2 người khác nhau")]
    BiteTargetsMustDiffer,
}
