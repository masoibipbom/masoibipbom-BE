mod room;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use tokio::sync::oneshot;

use crate::domain::lobby::{Credentials, Lobby, LobbyError, Nickname, RoomCode, RoomInfo};

use room::{RoomCommand, RoomHandle};

pub const ROOM_IDLE_TIMEOUT: Duration = Duration::from_secs(15 * 60);
const MAX_CODE_ATTEMPTS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RegistryError {
    #[error("không tìm thấy phòng")]
    NotFound,
    #[error(transparent)]
    Lobby(#[from] LobbyError),
    #[error("không còn mã phòng trống")]
    NoCodeAvailable,
}

#[derive(Clone)]
pub struct RoomRegistry {
    inner: Arc<Inner>,
}

struct Inner {
    rooms: Mutex<HashMap<RoomCode, RoomHandle>>,
    idle_timeout: Duration,
}

impl RoomRegistry {
    pub fn new(idle_timeout: Duration) -> Self {
        Self {
            inner: Arc::new(Inner {
                rooms: Mutex::new(HashMap::new()),
                idle_timeout,
            }),
        }
    }

    pub fn create(&self, host: Nickname) -> Result<(RoomCode, Credentials), RegistryError> {
        let mut rooms = self.lock();
        let mut rng = rand::rng();
        let code = (0..MAX_CODE_ATTEMPTS)
            .map(|_| RoomCode::random(&mut rng))
            .find(|code| !rooms.contains_key(code))
            .ok_or(RegistryError::NoCodeAvailable)?;

        let (lobby, credentials) = Lobby::create(code.clone(), host, &mut rng);
        let handle = room::spawn(lobby, self.clone(), self.inner.idle_timeout);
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

    pub fn room_count(&self) -> usize {
        self.lock().len()
    }

    async fn request<T>(
        &self,
        code: &RoomCode,
        command: impl FnOnce(oneshot::Sender<T>) -> RoomCommand,
    ) -> Result<T, RegistryError> {
        let sender = self
            .lock()
            .get(code)
            .map(|handle| handle.sender())
            .ok_or(RegistryError::NotFound)?;
        let (reply, response) = oneshot::channel();
        sender
            .send(command(reply))
            .await
            .map_err(|_| RegistryError::NotFound)?;
        response.await.map_err(|_| RegistryError::NotFound)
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

    #[tokio::test]
    async fn create_join_and_info() {
        let registry = RoomRegistry::new(ROOM_IDLE_TIMEOUT);
        let (code, host) = registry.create(nick("An")).expect("tạo phòng");
        let guest = registry.join(&code, nick("Bình")).await.expect("vào phòng");
        assert_ne!(host.player_id, guest.player_id);

        let info = registry.info(&code).await.expect("phòng tồn tại");
        assert_eq!(info.player_count, 2);
        assert_eq!(
            registry.join(&code, nick("AN")).await,
            Err(RegistryError::Lobby(LobbyError::NicknameTaken))
        );
    }

    #[tokio::test]
    async fn unknown_room_is_not_found() {
        let registry = RoomRegistry::new(ROOM_IDLE_TIMEOUT);
        let code = RoomCode::parse("000000").expect("mã hợp lệ");
        assert_eq!(registry.info(&code).await, Err(RegistryError::NotFound));
        assert_eq!(
            registry.join(&code, nick("An")).await,
            Err(RegistryError::NotFound)
        );
    }

    #[tokio::test]
    async fn room_closes_after_idle_timeout_without_connections() {
        let registry = RoomRegistry::new(Duration::from_millis(50));
        let (code, _) = registry.create(nick("An")).expect("tạo phòng");
        assert_eq!(registry.room_count(), 1);

        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(registry.room_count(), 0);
        assert_eq!(registry.info(&code).await, Err(RegistryError::NotFound));
    }
}
