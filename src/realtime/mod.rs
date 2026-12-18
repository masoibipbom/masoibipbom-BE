mod chat;
pub mod connection;
mod film;
mod game;
pub mod protocol;
mod room;
mod view;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use tokio::sync::{mpsc, oneshot};

use crate::domain::{
    face::FacePhoto,
    game::player::PlayerId,
    history::GameRecord,
    lobby::{Credentials, Lobby, LobbyError, Nickname, RoomCode, RoomInfo},
};

use protocol::RoomAction;
use room::{Outbound, RoomCommand, RoomHandle, SessionKey};
pub use view::RoomStatusView;

const MAX_CODE_ATTEMPTS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealtimeTimeouts {
    pub room_idle: Duration,
    pub auth: Duration,
    pub heartbeat: Duration,
    pub game_second: Duration,
    pub chat_cooldown: Duration,
}

impl Default for RealtimeTimeouts {
    fn default() -> Self {
        Self {
            room_idle: Duration::from_secs(15 * 60),
            auth: Duration::from_secs(10),
            heartbeat: Duration::from_secs(60),
            game_second: Duration::from_secs(1),
            chat_cooldown: Duration::from_secs(2),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RegistryError {
    #[error("không tìm thấy phòng")]
    NotFound,
    #[error(transparent)]
    Lobby(#[from] LobbyError),
    #[error(transparent)]
    Face(#[from] FaceError),
    #[error("không còn mã phòng trống")]
    NoCodeAvailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FaceError {
    #[error("thiếu token hoặc token không thuộc phòng này")]
    Unauthorized,
    #[error("chỉ đổi được ảnh mặt khi phòng đang ở sảnh chờ")]
    NotInLobby,
    #[error("không tìm thấy ảnh mặt")]
    NoFace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConnectError {
    AuthFailed,
    RoomNotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RoomGone;

pub(crate) struct Session {
    key: SessionKey,
    room: mpsc::Sender<RoomCommand>,
}

impl Session {
    async fn act(&self, req_id: Option<String>, action: RoomAction) -> Result<(), RoomGone> {
        self.room
            .send(RoomCommand::Action {
                session: self.key,
                req_id,
                action,
            })
            .await
            .map_err(|_| RoomGone)
    }

    async fn disconnect(&self) {
        let _ = self
            .room
            .send(RoomCommand::Disconnect { session: self.key })
            .await;
    }
}

#[derive(Clone)]
pub struct RoomRegistry {
    inner: Arc<Inner>,
    cheat_code: bool,
}

struct Inner {
    rooms: Mutex<HashMap<RoomCode, RoomHandle>>,
    timeouts: RealtimeTimeouts,
    archive: Option<GameArchive>,
}

#[derive(Clone)]
pub struct GameArchive {
    sender: mpsc::Sender<GameRecord>,
}

impl GameArchive {
    pub fn channel(capacity: usize) -> (Self, mpsc::Receiver<GameRecord>) {
        let (sender, receiver) = mpsc::channel(capacity);
        (Self { sender }, receiver)
    }

    fn submit(&self, record: GameRecord) {
        let game = record.id.as_uuid();
        match self.sender.try_send(record) {
            Ok(()) => {}
            Err(mpsc::error::TrySendError::Full(_)) => {
                tracing::error!(%game, "hàng đợi lưu lịch sử đầy, bỏ bản ghi ván");
            }
            Err(mpsc::error::TrySendError::Closed(_)) => {
                tracing::error!(%game, "bộ ghi lịch sử đã dừng, bỏ bản ghi ván");
            }
        }
    }
}

impl RoomRegistry {
    pub fn new(timeouts: RealtimeTimeouts) -> Self {
        Self::build(timeouts, None)
    }

    pub fn with_archive(timeouts: RealtimeTimeouts, archive: GameArchive) -> Self {
        Self::build(timeouts, Some(archive))
    }

    fn build(timeouts: RealtimeTimeouts, archive: Option<GameArchive>) -> Self {
        Self {
            inner: Arc::new(Inner {
                rooms: Mutex::new(HashMap::new()),
                timeouts,
                archive,
            }),
            cheat_code: false,
        }
    }

    pub fn with_cheat_code(mut self, enabled: bool) -> Self {
        self.cheat_code = enabled;
        self
    }

    pub fn timeouts(&self) -> RealtimeTimeouts {
        self.inner.timeouts
    }

    pub fn create(&self, host: Nickname) -> Result<(RoomCode, Credentials), RegistryError> {
        let mut rooms = self.lock();
        let mut rng = rand::rng();
        let code = (0..MAX_CODE_ATTEMPTS)
            .map(|_| RoomCode::random(&mut rng))
            .find(|code| !rooms.contains_key(code))
            .ok_or(RegistryError::NoCodeAvailable)?;

        let (lobby, credentials) = Lobby::create(code.clone(), host, &mut rng);
        let handle = room::spawn(
            lobby,
            self.clone(),
            self.inner.timeouts,
            self.inner.archive.clone(),
            self.cheat_code,
        );
        rooms.insert(code.clone(), handle);
        Ok((code, credentials))
    }

    pub async fn join(
        &self,
        code: &RoomCode,
        nickname: Nickname,
    ) -> Result<Credentials, RegistryError> {
        let result = self
            .request(code, |reply| RoomCommand::Join { nickname, reply })
            .await?;
        Ok(result?)
    }

    pub async fn info(&self, code: &RoomCode) -> Result<RoomInfo, RegistryError> {
        self.request(code, |reply| RoomCommand::Info { reply })
            .await
    }

    pub async fn set_face(
        &self,
        code: &RoomCode,
        token: String,
        photo: Option<FacePhoto>,
    ) -> Result<(), RegistryError> {
        let result = self
            .request(code, |reply| RoomCommand::SetFace {
                token,
                photo,
                reply,
            })
            .await?;
        Ok(result?)
    }

    pub async fn face(
        &self,
        code: &RoomCode,
        token: String,
        player: PlayerId,
    ) -> Result<FacePhoto, RegistryError> {
        let result = self
            .request(code, |reply| RoomCommand::Face {
                token,
                player,
                reply,
            })
            .await?;
        Ok(result?)
    }

    pub fn contains(&self, code: &RoomCode) -> bool {
        self.lock().contains_key(code)
    }

    pub fn room_count(&self) -> usize {
        self.lock().len()
    }

    async fn connect(
        &self,
        code: &RoomCode,
        token: String,
        outbound: mpsc::Sender<Outbound>,
    ) -> Result<Session, ConnectError> {
        let room = self.sender(code).ok_or(ConnectError::RoomNotFound)?;
        let (reply, response) = oneshot::channel();
        room.send(RoomCommand::Connect {
            token,
            outbound,
            reply,
        })
        .await
        .map_err(|_| ConnectError::RoomNotFound)?;
        let key = response
            .await
            .map_err(|_| ConnectError::RoomNotFound)?
            .ok_or(ConnectError::AuthFailed)?;
        Ok(Session { key, room })
    }

    async fn request<T>(
        &self,
        code: &RoomCode,
        command: impl FnOnce(oneshot::Sender<T>) -> RoomCommand,
    ) -> Result<T, RegistryError> {
        let sender = self.sender(code).ok_or(RegistryError::NotFound)?;
        let (reply, response) = oneshot::channel();
        sender
            .send(command(reply))
            .await
            .map_err(|_| RegistryError::NotFound)?;
        response.await.map_err(|_| RegistryError::NotFound)
    }

    fn sender(&self, code: &RoomCode) -> Option<mpsc::Sender<RoomCommand>> {
        self.lock().get(code).map(RoomHandle::sender)
    }

    fn remove(&self, code: &RoomCode) {
        self.lock().remove(code);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<RoomCode, RoomHandle>> {
        self.inner
            .rooms
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nick(raw: &str) -> Nickname {
        Nickname::parse(raw).expect("nickname hợp lệ")
    }

    fn registry_with_idle(room_idle: Duration) -> RoomRegistry {
        RoomRegistry::new(RealtimeTimeouts {
            room_idle,
            ..RealtimeTimeouts::default()
        })
    }

    #[tokio::test]
    async fn create_join_and_info() {
        let registry = RoomRegistry::new(RealtimeTimeouts::default());
        let (code, host) = registry.create(nick("An")).expect("tạo phòng");
        let guest = registry.join(&code, nick("Bình")).await.expect("vào phòng");
        assert_ne!(host.player_id, guest.player_id);

        let info = registry.info(&code).await.expect("phòng tồn tại");
        assert_eq!(info.player_count, 2);
        assert!(registry.contains(&code));
        assert_eq!(
            registry.join(&code, nick("AN")).await,
            Err(RegistryError::Lobby(LobbyError::NicknameTaken))
        );
    }

    #[tokio::test]
    async fn unknown_room_is_not_found() {
        let registry = RoomRegistry::new(RealtimeTimeouts::default());
        let code = RoomCode::parse("000000").expect("mã hợp lệ");
        assert!(!registry.contains(&code));
        assert_eq!(registry.info(&code).await, Err(RegistryError::NotFound));
        assert_eq!(
            registry.join(&code, nick("An")).await,
            Err(RegistryError::NotFound)
        );
    }

    #[tokio::test]
    async fn room_closes_after_idle_timeout_without_connections() {
        let registry = registry_with_idle(Duration::from_millis(50));
        let (code, _) = registry.create(nick("An")).expect("tạo phòng");
        assert_eq!(registry.room_count(), 1);

        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(registry.room_count(), 0);
        assert_eq!(registry.info(&code).await, Err(RegistryError::NotFound));
    }

    #[tokio::test]
    async fn connect_authenticates_by_token() {
        let registry = RoomRegistry::new(RealtimeTimeouts::default());
        let (code, host) = registry.create(nick("An")).expect("tạo phòng");
        let (outbound, mut inbox) = mpsc::channel(8);

        let wrong = registry
            .connect(&code, "sai".to_owned(), outbound.clone())
            .await;
        assert!(matches!(wrong, Err(ConnectError::AuthFailed)));

        let session = registry
            .connect(&code, host.token.expose().to_owned(), outbound)
            .await
            .expect("token đúng");
        assert_eq!(session.key.player, host.player_id);
        let welcome = inbox.recv().await.expect("có welcome");
        assert!(matches!(welcome, Outbound::Text(text) if text.contains("\"welcome\"")));
    }

    fn photo() -> FacePhoto {
        FacePhoto::parse(&crate::domain::face::sample_jpeg(64)).expect("JPEG hợp lệ")
    }

    #[tokio::test]
    async fn face_upload_is_broadcast_as_revision() {
        let registry = RoomRegistry::new(RealtimeTimeouts::default());
        let (code, host) = registry.create(nick("An")).expect("tạo phòng");
        let token = host.token.expose().to_owned();
        let (outbound, mut inbox) = mpsc::channel(8);
        let _session = registry
            .connect(&code, token.clone(), outbound)
            .await
            .expect("token đúng");
        while inbox.try_recv().is_ok() {}

        registry
            .set_face(&code, token.clone(), Some(photo()))
            .await
            .expect("đổi ảnh");
        let state = inbox.recv().await.expect("có state");
        assert!(matches!(&state, Outbound::Text(text) if text.contains("\"face\":1")));
        let stored = registry
            .face(&code, token.clone(), host.player_id)
            .await
            .expect("có ảnh");
        assert_eq!(stored, photo());

        assert_eq!(
            registry.face(&code, "sai".to_owned(), host.player_id).await,
            Err(RegistryError::Face(FaceError::Unauthorized))
        );
        registry
            .set_face(&code, token.clone(), None)
            .await
            .expect("xóa ảnh");
        assert_eq!(
            registry.face(&code, token, host.player_id).await,
            Err(RegistryError::Face(FaceError::NoFace))
        );
    }
}
