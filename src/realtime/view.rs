use serde::Serialize;
use uuid::Uuid;

use crate::domain::{
    game::{
        player::PlayerId,
        role::RoleToggles,
        settings::{ModeratorMode, RoomSettings},
    },
    lobby::Lobby,
};

#[derive(Debug, Serialize)]
pub struct StateView {
    version: u64,
    server_time: String,
    room: RoomView,
    players: Vec<PlayerView>,
    you: YouView,
    phase: PhaseView,
    prompt: (),
}

#[derive(Debug, Serialize)]
struct RoomView {
    code: String,
    status: &'static str,
    host_id: Uuid,
    settings: SettingsView,
    role_setup: RoleSetupView,
    paused: (),
}

#[derive(Debug, Serialize)]
struct SettingsView {
    max_players: u8,
    moderator_mode: &'static str,
    roles: RolesView,
    roles_customized: bool,
    night_step_secs: u16,
    discussion_secs: u16,
    vote_secs: u16,
    reveal_role_on_death: bool,
    witch_sees_bite_after_save: bool,
}

#[derive(Debug, Serialize)]
struct RolesView {
    seer: bool,
    guard: bool,
    witch: bool,
    hunter: bool,
    cupid: bool,
}

#[derive(Debug, Serialize)]
struct RoleSetupView {
    wolves: u8,
    villagers: u8,
    valid: bool,
}

#[derive(Debug, Serialize)]
struct PlayerView {
    id: Uuid,
    nickname: String,
    seat: usize,
    connected: bool,
    alive: bool,
    is_host: bool,
    is_spectator: bool,
    role: Option<&'static str>,
}

#[derive(Debug, Serialize)]
struct YouView {
    player_id: Uuid,
    role: Option<&'static str>,
    alive: bool,
    lover_id: Option<Uuid>,
    knowledge: (),
}

#[derive(Debug, Serialize)]
struct PhaseView {
    kind: &'static str,
    night: Option<u8>,
    step: Option<&'static str>,
    deadline_at: Option<String>,
    last_deaths: Vec<Uuid>,
    votes: (),
    result: (),
}

pub fn lobby_state(
    lobby: &Lobby,
    viewer: PlayerId,
    is_connected: impl Fn(PlayerId) -> bool,
    version: u64,
    server_time: String,
) -> StateView {
    let settings = lobby.settings();
    let preview = settings.preview(lobby.player_count());

    StateView {
        version,
        server_time,
        room: RoomView {
            code: lobby.code().to_string(),
            status: lobby.status().as_str(),
            host_id: lobby.host().as_uuid(),
            settings: settings_view(settings, preview.specials),
            role_setup: RoleSetupView {
                wolves: preview.wolves,
                villagers: preview.villagers,
                valid: preview.valid,
            },
            paused: (),
        },
        players: lobby
            .members()
            .iter()
            .enumerate()
            .map(|(seat, member)| PlayerView {
                id: member.id.as_uuid(),
                nickname: member.nickname.as_str().to_owned(),
                seat,
                connected: is_connected(member.id),
                alive: true,
                is_host: member.id == lobby.host(),
                is_spectator: lobby.is_spectator(member.id),
                role: None,
            })
            .collect(),
        you: YouView {
            player_id: viewer.as_uuid(),
            role: None,
            alive: true,
            lover_id: None,
            knowledge: (),
        },
        phase: PhaseView {
            kind: "lobby",
            night: None,
            step: None,
            deadline_at: None,
            last_deaths: Vec::new(),
            votes: (),
            result: (),
        },
        prompt: (),
    }
}

fn settings_view(settings: &RoomSettings, roles: RoleToggles) -> SettingsView {
    SettingsView {
        max_players: settings.max_players(),
        moderator_mode: match settings.moderator_mode() {
            ModeratorMode::HostPlays => "host_plays",
            ModeratorMode::HostSpectates => "host_spectates",
            ModeratorMode::Auto => "auto",
        },
        roles: RolesView {
            seer: roles.seer,
            guard: roles.guard,
            witch: roles.witch,
            hunter: roles.hunter,
            cupid: roles.cupid,
        },
        roles_customized: settings.roles_customized(),
        night_step_secs: settings.night_step_secs(),
        discussion_secs: settings.discussion_secs(),
        vote_secs: settings.vote_secs(),
        reveal_role_on_death: settings.reveal_role_on_death(),
        witch_sees_bite_after_save: settings.witch_sees_bite_after_save(),
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};
    use serde_json::{Value, json};

    use super::*;
    use crate::domain::lobby::{Nickname, RoomCode};

    fn render(lobby: &Lobby, viewer: PlayerId, connected: &[PlayerId]) -> Value {
        let view = lobby_state(
            lobby,
            viewer,
            |id| connected.contains(&id),
            7,
            "2026-12-14T13:00:00.000Z".to_owned(),
        );
        serde_json::to_value(view).expect("serialize được")
    }

    #[test]
    fn lobby_state_matches_protocol_shape() {
        let mut rng = StdRng::seed_from_u64(9);
        let code = RoomCode::parse("012345").expect("mã hợp lệ");
        let nick = |raw| Nickname::parse(raw).expect("hợp lệ");
        let (mut lobby, host) = Lobby::create(code, nick("An"), &mut rng);
        let guest = lobby.join(nick("Bình"), &mut rng).expect("còn chỗ");

        let state = render(&lobby, guest.player_id, &[host.player_id]);
        let host_id = host.player_id.as_uuid().to_string();
        let guest_id = guest.player_id.as_uuid().to_string();

        assert_eq!(state["version"], 7);
        assert_eq!(state["room"]["code"], "012345");
        assert_eq!(state["room"]["status"], "lobby");
        assert_eq!(state["room"]["host_id"], host_id.as_str());
        assert_eq!(state["room"]["paused"], Value::Null);
        assert_eq!(state["room"]["settings"]["moderator_mode"], "auto");
        assert_eq!(state["room"]["settings"]["roles_customized"], false);
        assert_eq!(
            state["room"]["settings"]["roles"],
            json!({"seer": true, "guard": true, "witch": false, "hunter": false, "cupid": false})
        );
        assert_eq!(
            state["room"]["role_setup"],
            json!({"wolves": 1, "villagers": 2, "valid": true})
        );
        assert_eq!(
            state["players"],
            json!([
                {"id": host_id, "nickname": "An", "seat": 0, "connected": true, "alive": true,
                 "is_host": true, "is_spectator": false, "role": null},
                {"id": guest_id, "nickname": "Bình", "seat": 1, "connected": false, "alive": true,
                 "is_host": false, "is_spectator": false, "role": null}
            ])
        );
        assert_eq!(
            state["you"],
            json!({"player_id": guest_id, "role": null, "alive": true, "lover_id": null, "knowledge": null})
        );
        assert_eq!(
            state["phase"],
            json!({"kind": "lobby", "night": null, "step": null, "deadline_at": null,
                   "last_deaths": [], "votes": null, "result": null})
        );
        assert_eq!(state["prompt"], Value::Null);
    }
}
