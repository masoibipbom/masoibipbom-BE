use std::sync::Arc;

use sqlx::PgPool;

use crate::realtime::RoomRegistry;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub rooms: RoomRegistry,
    ws_allowed_origins: Arc<[String]>,
}

impl AppState {
    pub fn new(db: PgPool, rooms: RoomRegistry) -> Self {
        Self {
            db,
            rooms,
            ws_allowed_origins: Arc::from([]),
        }
    }

    pub fn with_ws_allowed_origins(mut self, origins: &[String]) -> Self {
        self.ws_allowed_origins = Arc::from(origins);
        self
    }

    pub fn ws_origin_allowed(&self, origin: Option<&str>) -> bool {
        origin.is_some_and(|origin| {
            self.ws_allowed_origins
                .iter()
                .any(|allowed| allowed == origin)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{
        config::{DatabaseConfig, Secret},
        db,
        realtime::RealtimeTimeouts,
    };

    #[tokio::test]
    async fn ws_origin_must_match_exactly() {
        let config = DatabaseConfig {
            url: Secret::new("postgres://u:p@127.0.0.1:1/db"),
            max_connections: 1,
            acquire_timeout: Duration::from_millis(100),
            run_migrations: false,
        };
        let pool = db::connect_lazy(&config).expect("URL hợp lệ");
        let state = AppState::new(pool, RoomRegistry::new(RealtimeTimeouts::default()))
            .with_ws_allowed_origins(&["http://localhost:5173".to_owned()]);

        assert!(state.ws_origin_allowed(Some("http://localhost:5173")));
        assert!(!state.ws_origin_allowed(Some("http://localhost:5174")));
        assert!(!state.ws_origin_allowed(Some("http://localhost:5173/")));
        assert!(!state.ws_origin_allowed(None));
    }
}
