use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    game::{
        log::LogEntry,
        player::PlayerId,
        role::Role,
        settings::RoomSettings,
        state::{Game, Phase, Winner},
    },
    lobby::{Nickname, RoomCode},
    secret::SecretMode,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameId(Uuid);

impl GameId {
    pub fn generate() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    Rules,
    Moderator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoggedEntry {
    pub at: DateTime<Utc>,
    pub entry: LogEntry,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameTimeline {
    pub id: GameId,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub ended_by: EndReason,
    pub events: Vec<LoggedEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerRecord {
    pub player: PlayerId,
    pub seat: u8,
    pub nickname: Nickname,
    pub role: Role,
    pub turned: bool,
    pub alive_at_end: bool,
    pub lover: bool,
    pub won: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRecord {
    pub id: GameId,
    pub room_code: RoomCode,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub settings: RoomSettings,
    pub secret_mode: Option<SecretMode>,
    pub winner: Option<Winner>,
    pub ended_by: EndReason,
    pub nights: u16,
    pub players: Vec<PlayerRecord>,
    pub events: Vec<LoggedEntry>,
}

impl GameRecord {
    pub fn from_finished(
        game: &Game,
        room_code: RoomCode,
        timeline: GameTimeline,
        nickname_of: impl Fn(PlayerId) -> Option<Nickname>,
    ) -> Option<Self> {
        let Phase::GameOver(result) = game.phase() else {
            return None;
        };
        let lovers = game.lovers();
        let players = game
            .seats()
            .iter()
            .enumerate()
            .map(|(seat, player)| {
                Some(PlayerRecord {
                    player: player.id,
                    seat: u8::try_from(seat).ok()?,
                    nickname: nickname_of(player.id)?,
                    role: player.role,
                    turned: player.turned,
                    alive_at_end: player.alive,
                    lover: lovers.is_some_and(|pair| pair.contains(&player.id)),
                    won: result.winners.contains(&player.id),
                })
            })
            .collect::<Option<Vec<_>>>()?;

        Some(Self {
            id: timeline.id,
            room_code,
            started_at: timeline.started_at,
            ended_at: timeline.ended_at,
            settings: *game.settings(),
            secret_mode: None,
            winner: result.winner,
            ended_by: timeline.ended_by,
            nights: game.nights_started(),
            players,
            events: timeline.events,
        })
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    fn timeline() -> GameTimeline {
        GameTimeline {
            id: GameId::generate(),
            started_at: DateTime::UNIX_EPOCH,
            ended_at: DateTime::UNIX_EPOCH,
            ended_by: EndReason::Moderator,
            events: Vec::new(),
        }
    }

    fn started_game() -> (Game, Vec<PlayerId>) {
        let players: Vec<PlayerId> = (0..5).map(|_| PlayerId::generate()).collect();
        let game = Game::start(
            &players,
            &[],
            RoomSettings::default(),
            &mut StdRng::seed_from_u64(5),
        )
        .expect("đủ người");
        (game, players)
    }

    fn code() -> RoomCode {
        RoomCode::parse("123456").expect("mã hợp lệ")
    }

    fn nickname(index: usize) -> Nickname {
        Nickname::parse(&format!("P{index}")).expect("hợp lệ")
    }

    #[test]
    fn unfinished_game_has_no_record() {
        let (game, players) = started_game();
        let record = GameRecord::from_finished(&game, code(), timeline(), |id| {
            players.iter().position(|&p| p == id).map(nickname)
        });
        assert_eq!(record, None);
    }

    #[test]
    fn finished_game_records_every_seat_in_order() {
        let (mut game, players) = started_game();
        game.end_game().expect("chưa kết thúc");
        let record = GameRecord::from_finished(&game, code(), timeline(), |id| {
            players.iter().position(|&p| p == id).map(nickname)
        })
        .expect("đã kết thúc");

        assert_eq!(record.winner, None);
        assert_eq!(record.ended_by, EndReason::Moderator);
        assert_eq!(record.nights, 0);
        assert_eq!(record.room_code, code());
        let seated: Vec<PlayerId> = record.players.iter().map(|player| player.player).collect();
        assert_eq!(seated, players);
        for (index, player) in record.players.iter().enumerate() {
            assert_eq!(usize::from(player.seat), index);
            assert_eq!(player.nickname, nickname(index));
            assert_eq!(Some(player.role), game.role_of(player.player));
            assert!(player.alive_at_end && !player.lover && !player.won);
        }
    }

    #[test]
    fn missing_nickname_drops_the_record() {
        let (mut game, _) = started_game();
        game.end_game().expect("chưa kết thúc");
        assert_eq!(
            GameRecord::from_finished(&game, code(), timeline(), |_| None),
            None
        );
    }
}
