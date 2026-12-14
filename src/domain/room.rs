//! Phòng chơi Ma Sói — module mẫu thể hiện đủ các lớp domain → repository → route.

use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::ValidationError;

/// Tên phòng đã được chuẩn hóa (trim) và kiểm tra độ dài.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomName(String);

impl RoomName {
    /// Giới hạn tính theo ký tự Unicode, khớp với `char_length` ở PostgreSQL.
    pub const MAX_CHARS: usize = 50;

    pub fn parse(raw: &str) -> Result<Self, ValidationError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(ValidationError::RoomNameEmpty);
        }
        if name.chars().count() > Self::MAX_CHARS {
            return Err(ValidationError::RoomNameTooLong {
                max: Self::MAX_CHARS,
            });
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Số người chơi tối đa của một phòng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaxPlayers(u8);

impl MaxPlayers {
    pub const MIN: u8 = 5;
    pub const MAX: u8 = 20;

    pub fn new(value: u8) -> Result<Self, ValidationError> {
        if (Self::MIN..=Self::MAX).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ValidationError::MaxPlayersOutOfRange {
                min: Self::MIN,
                max: Self::MAX,
            })
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

/// Trạng thái vòng đời của phòng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomStatus {
    Waiting,
    Playing,
    Finished,
}

impl RoomStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Playing => "playing",
            Self::Finished => "finished",
        }
    }
}

impl fmt::Display for RoomStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("trạng thái phòng không xác định: `{0}`")]
pub struct UnknownRoomStatus(pub String);

impl FromStr for RoomStatus {
    type Err = UnknownRoomStatus;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "waiting" => Ok(Self::Waiting),
            "playing" => Ok(Self::Playing),
            "finished" => Ok(Self::Finished),
            other => Err(UnknownRoomStatus(other.to_owned())),
        }
    }
}

/// Dữ liệu hợp lệ để tạo phòng mới.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRoom {
    pub name: RoomName,
    pub max_players: MaxPlayers,
}

impl NewRoom {
    pub fn new(name: &str, max_players: u8) -> Result<Self, ValidationError> {
        Ok(Self {
            name: RoomName::parse(name)?,
            max_players: MaxPlayers::new(max_players)?,
        })
    }
}

/// Phòng đã được lưu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub id: Uuid,
    pub name: RoomName,
    pub max_players: MaxPlayers,
    pub status: RoomStatus,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_name_is_trimmed() {
        let name = RoomName::parse("  Làng Sói  ").expect("hợp lệ");
        assert_eq!(name.as_str(), "Làng Sói");
    }

    #[test]
    fn room_name_rejects_blank() {
        assert_eq!(RoomName::parse("   "), Err(ValidationError::RoomNameEmpty));
    }

    #[test]
    fn room_name_length_counts_unicode_chars_not_bytes() {
        // "ố" chiếm nhiều byte nhưng chỉ là 1 ký tự.
        let at_limit = "ố".repeat(RoomName::MAX_CHARS);
        assert!(RoomName::parse(&at_limit).is_ok());

        let over_limit = "a".repeat(RoomName::MAX_CHARS + 1);
        assert_eq!(
            RoomName::parse(&over_limit),
            Err(ValidationError::RoomNameTooLong {
                max: RoomName::MAX_CHARS
            })
        );
    }

    #[test]
    fn max_players_bounds() {
        assert!(MaxPlayers::new(MaxPlayers::MIN).is_ok());
        assert!(MaxPlayers::new(MaxPlayers::MAX).is_ok());
        assert!(MaxPlayers::new(MaxPlayers::MIN - 1).is_err());
        assert!(MaxPlayers::new(MaxPlayers::MAX + 1).is_err());
    }

    #[test]
    fn room_status_round_trips_through_str() {
        for status in [
            RoomStatus::Waiting,
            RoomStatus::Playing,
            RoomStatus::Finished,
        ] {
            assert_eq!(status.as_str().parse::<RoomStatus>(), Ok(status));
        }
        assert!("lobby".parse::<RoomStatus>().is_err());
    }
}
