pub mod role;
pub mod settings;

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
    #[error("cần ít nhất {min} người chơi, hiện có {players}")]
    NotEnoughPlayers { min: u8, players: u8 },
}
