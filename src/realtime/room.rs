use std::time::Duration;

use tokio::{
    sync::{mpsc, oneshot},
    time::sleep,
};

use crate::domain::lobby::{Credentials, Lobby, LobbyError, Nickname, RoomInfo};

use super::RoomRegistry;

const COMMAND_BUFFER: usize = 64;

pub(super) enum RoomCommand {
    Join {
        nickname: Nickname,
        reply: oneshot::Sender<Result<Credentials, LobbyError>>,
    },
    Info {
        reply: oneshot::Sender<RoomInfo>,
    },
}

pub(super) struct RoomHandle {
    sender: mpsc::Sender<RoomCommand>,
}

impl RoomHandle {
    pub(super) fn sender(&self) -> mpsc::Sender<RoomCommand> {
        self.sender.clone()
    }
}

pub(super) fn spawn(lobby: Lobby, registry: RoomRegistry, idle_timeout: Duration) -> RoomHandle {
    let (sender, receiver) = mpsc::channel(COMMAND_BUFFER);
    tokio::spawn(run(lobby, receiver, registry, idle_timeout));
    RoomHandle { sender }
}

async fn run(
    mut lobby: Lobby,
    mut commands: mpsc::Receiver<RoomCommand>,
    registry: RoomRegistry,
    idle_timeout: Duration,
) {
    let code = lobby.code().clone();
    tracing::info!(room = %code, "đã mở phòng");
    let idle = sleep(idle_timeout);
    tokio::pin!(idle);

    loop {
        tokio::select! {
            command = commands.recv() => match command {
                Some(command) => handle(&mut lobby, command),
                None => break,
            },
            () = &mut idle => {
                tracing::info!(room = %code, "đóng phòng vì không còn ai kết nối");
                break;
            }
        }
    }

    registry.remove(&code);
}

fn handle(lobby: &mut Lobby, command: RoomCommand) {
    match command {
        RoomCommand::Join { nickname, reply } => {
            let result = lobby.join(nickname, &mut rand::rng());
            if let Ok(credentials) = &result {
                tracing::info!(room = %lobby.code(), player = %credentials.player_id.as_uuid(), "người chơi vào phòng");
            }
            let _ = reply.send(result);
        }
        RoomCommand::Info { reply } => {
            let _ = reply.send(lobby.info());
        }
    }
}
