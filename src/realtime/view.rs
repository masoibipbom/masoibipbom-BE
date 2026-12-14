use std::collections::BTreeMap;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::{
    game::{
        night::{NightStep, PromptAction},
        player::PlayerId,
        role::{Alignment, Role, RoleToggles},
        settings::{ModeratorMode, RoomSettings},
        state::{Game, Phase, PhaseKind, Seat, Winner, WitchPotions},
    },
    lobby::Lobby,
};

use super::game::GameSession;

#[derive(Debug, Serialize)]
pub struct StateView {
    version: u64,
    server_time: String,
    room: RoomView,
    players: Vec<PlayerView>,
    you: YouView,
    phase: PhaseView,
    prompt: Option<PromptView>,
    moderator: Option<ModeratorView>,
}

#[derive(Debug, Serialize)]
struct RoomView {
    code: String,
    status: &'static str,
    host_id: Uuid,
    settings: SettingsView,
    role_setup: RoleSetupView,
    paused: Option<PausedView>,
}

#[derive(Debug, Serialize)]
struct PausedView {
    disconnected: Vec<Uuid>,
    resume_votes: Vec<Uuid>,
    by_moderator: bool,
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
    knowledge: Option<KnowledgeView>,
}

#[derive(Debug, Serialize)]
struct KnowledgeView {
    seer_results: Vec<SeerResultView>,
    wolf_team: Vec<Uuid>,
    witch: Option<WitchView>,
    guard_last_target: Option<Uuid>,
}

#[derive(Debug, Serialize)]
struct SeerResultView {
    target: Uuid,
    alignment: &'static str,
}

#[derive(Debug, Serialize)]
struct WitchView {
    save_used: bool,
    poison_used: bool,
}

#[derive(Debug, Serialize)]
struct PhaseView {
    kind: &'static str,
    night: Option<u16>,
    step: Option<&'static str>,
    deadline_at: Option<String>,
    cutscene_until: Option<String>,
    last_deaths: Vec<Uuid>,
    votes: Option<BTreeMap<Uuid, Option<Uuid>>>,
    result: Option<ResultView>,
}

#[derive(Debug, Serialize)]
struct ResultView {
    winner: Option<&'static str>,
    winners: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
struct PromptView {
    action: &'static str,
    targets: Vec<Uuid>,
    submitted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    bitten_id: Option<Option<Uuid>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wolf_choices: Option<BTreeMap<Uuid, Uuid>>,
}

#[derive(Debug, Serialize)]
struct ModeratorView {
    lovers: Option<[Uuid; 2]>,
    witch: WitchView,
    guard_last_target: Option<Uuid>,
    seer_results: Vec<SeerResultView>,
    hunter: Option<Uuid>,
    night: Option<ModeratorNightView>,
}

#[derive(Debug, Serialize)]
struct ModeratorNightView {
    submitted: Vec<Uuid>,
    wolf_choices: BTreeMap<Uuid, Uuid>,
    cupid_pair: Option<[Uuid; 2]>,
    guard_target: Option<Uuid>,
    bitten: Option<Uuid>,
    witch_save: bool,
    witch_poison: Option<Uuid>,
}

pub struct ViewContext<'a> {
    pub lobby: &'a Lobby,
    pub game: Option<&'a GameSession>,
    pub version: u64,
    pub server_time: DateTime<Utc>,
}

pub fn room_state(
    context: &ViewContext<'_>,
    viewer: PlayerId,
    is_connected: impl Fn(PlayerId) -> bool,
) -> StateView {
    let lobby = context.lobby;
    let session = context.game;
    let game = session.map(GameSession::game);
    let settings = lobby.settings();
    let preview = settings.preview(lobby.player_count());
    let viewer_seat = game.and_then(|game| game.seat(viewer));
    let spectating = game.is_some() && lobby.is_spectator(viewer);

    StateView {
        version: context.version,
        server_time: timestamp(context.server_time),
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
            paused: session
                .and_then(GameSession::pause)
                .map(|pause| PausedView {
                    disconnected: lobby
                        .members()
                        .iter()
                        .map(|member| member.id)
                        .filter(|&id| !is_connected(id))
                        .map(PlayerId::as_uuid)
                        .collect(),
                    resume_votes: pause
                        .resume_votes()
                        .iter()
                        .copied()
                        .map(PlayerId::as_uuid)
                        .collect(),
                    by_moderator: pause.by_moderator(),
                }),
        },
        players: lobby
            .members()
            .iter()
            .enumerate()
            .map(|(seat_number, member)| {
                let seat = game.and_then(|game| game.seat(member.id));
                PlayerView {
                    id: member.id.as_uuid(),
                    nickname: member.nickname.as_str().to_owned(),
                    seat: seat_number,
                    connected: is_connected(member.id),
                    alive: seat.is_none_or(|seat| seat.alive),
                    is_host: member.id == lobby.host(),
                    is_spectator: lobby.is_spectator(member.id),
                    role: match (game, seat) {
                        (Some(game), Some(seat))
                            if role_visible(game, viewer, spectating, seat) =>
                        {
                            Some(role_name(seat.role))
                        }
                        _ => None,
                    },
                }
            })
            .collect(),
        you: YouView {
            player_id: viewer.as_uuid(),
            role: viewer_seat.map(|seat| role_name(seat.role)),
            alive: viewer_seat.is_none_or(|seat| seat.alive),
            lover_id: game
                .and_then(|game| game.lover_of(viewer))
                .map(PlayerId::as_uuid),
            knowledge: game
                .zip(viewer_seat)
                .map(|(game, seat)| knowledge(game, seat)),
        },
        phase: match session {
            Some(session) => phase_view(session, context.server_time),
            None => lobby_phase(),
        },
        prompt: game
            .zip(viewer_seat)
            .and_then(|(game, seat)| prompt(game, seat)),
        moderator: game.filter(|_| spectating).map(moderator_view),
    }
}

fn role_visible(game: &Game, viewer: PlayerId, spectating: bool, seat: &Seat) -> bool {
    game.phase().kind() == PhaseKind::GameOver
        || spectating
        || seat.id == viewer
        || (!seat.alive && game.settings().reveal_role_on_death())
}

fn knowledge(game: &Game, seat: &Seat) -> KnowledgeView {
    KnowledgeView {
        seer_results: if seat.role == Role::Seer {
            seer_results(game)
        } else {
            Vec::new()
        },
        wolf_team: if seat.role.is_werewolf() {
            game.seats()
                .iter()
                .filter(|other| other.role.is_werewolf() && other.id != seat.id)
                .map(|other| other.id.as_uuid())
                .collect()
        } else {
            Vec::new()
        },
        witch: (seat.role == Role::Witch).then(|| witch_view(game.witch_potions())),
        guard_last_target: if seat.role == Role::Guard {
            game.guard_last_target().map(PlayerId::as_uuid)
        } else {
            None
        },
    }
}

fn prompt(game: &Game, seat: &Seat) -> Option<PromptView> {
    let alive = || game.alive_ids().map(PlayerId::as_uuid);
    match game.phase() {
        Phase::RoleReveal { ready } => Some(PromptView {
            action: "ready",
            targets: Vec::new(),
            submitted: ready.contains(&seat.id),
            bitten_id: None,
            wolf_choices: None,
        }),
        Phase::Night(_) => game.night_prompt(seat.id).map(|prompt| PromptView {
            action: prompt_action(prompt.action),
            targets: prompt.targets.into_iter().map(PlayerId::as_uuid).collect(),
            submitted: prompt.submitted,
            bitten_id: (prompt.action == PromptAction::WitchAct)
                .then(|| prompt.bitten.map(PlayerId::as_uuid)),
            wolf_choices: (prompt.action == PromptAction::WolfChoose).then(|| {
                prompt
                    .wolf_choices
                    .into_iter()
                    .map(|(wolf, target)| (wolf.as_uuid(), target.as_uuid()))
                    .collect()
            }),
        }),
        Phase::HunterShot { hunter, .. } if *hunter == seat.id => Some(PromptView {
            action: "hunter_shoot",
            targets: alive().collect(),
            submitted: false,
            bitten_id: None,
            wolf_choices: None,
        }),
        Phase::Vote { votes } if seat.alive => Some(PromptView {
            action: "vote",
            targets: alive()
                .filter(|&target| target != seat.id.as_uuid())
                .collect(),
            submitted: votes.contains_key(&seat.id),
            bitten_id: None,
            wolf_choices: None,
        }),
        _ => None,
    }
}

fn phase_view(session: &GameSession, now: DateTime<Utc>) -> PhaseView {
    let game = session.game();
    let phase = game.phase();
    PhaseView {
        kind: phase_kind(phase.kind()),
        night: game.night().map(|night| night.number()),
        step: game.night().map(|night| step_name(night.step())),
        deadline_at: session.deadline(now).map(timestamp),
        cutscene_until: session.cutscene_until(now).map(timestamp),
        last_deaths: game
            .last_deaths()
            .iter()
            .copied()
            .map(PlayerId::as_uuid)
            .collect(),
        votes: game.votes().map(|votes| {
            votes
                .iter()
                .map(|(voter, target)| (voter.as_uuid(), target.map(PlayerId::as_uuid)))
                .collect()
        }),
        result: match phase {
            Phase::GameOver(result) => Some(ResultView {
                winner: result.winner.map(winner_name),
                winners: result
                    .winners
                    .iter()
                    .copied()
                    .map(PlayerId::as_uuid)
                    .collect(),
            }),
            _ => None,
        },
    }
}

fn lobby_phase() -> PhaseView {
    PhaseView {
        kind: "lobby",
        night: None,
        step: None,
        deadline_at: None,
        cutscene_until: None,
        last_deaths: Vec::new(),
        votes: None,
        result: None,
    }
}

fn moderator_view(game: &Game) -> ModeratorView {
    ModeratorView {
        lovers: game.lovers().map(|pair| pair.map(PlayerId::as_uuid)),
        witch: witch_view(game.witch_potions()),
        guard_last_target: game.guard_last_target().map(PlayerId::as_uuid),
        seer_results: seer_results(game),
        hunter: match game.phase() {
            Phase::HunterShot { hunter, .. } => Some(hunter.as_uuid()),
            _ => None,
        },
        night: game.night().map(|night| ModeratorNightView {
            submitted: night
                .submitted()
                .iter()
                .copied()
                .map(PlayerId::as_uuid)
                .collect(),
            wolf_choices: night
                .wolf_choices()
                .iter()
                .map(|(wolf, target)| (wolf.as_uuid(), target.as_uuid()))
                .collect(),
            cupid_pair: night.cupid_pair().map(|pair| pair.map(PlayerId::as_uuid)),
            guard_target: night.guard_target().map(PlayerId::as_uuid),
            bitten: night.bitten().map(PlayerId::as_uuid),
            witch_save: night.witch_save(),
            witch_poison: night.witch_poison().map(PlayerId::as_uuid),
        }),
    }
}

fn seer_results(game: &Game) -> Vec<SeerResultView> {
    game.seer_results()
        .iter()
        .map(|result| SeerResultView {
            target: result.target.as_uuid(),
            alignment: match result.alignment {
                Alignment::Good => "good",
                Alignment::Evil => "evil",
            },
        })
        .collect()
}

fn witch_view(potions: WitchPotions) -> WitchView {
    WitchView {
        save_used: potions.save_used,
        poison_used: potions.poison_used,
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

pub fn timestamp(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Werewolf => "werewolf",
        Role::Villager => "villager",
        Role::Seer => "seer",
        Role::Guard => "guard",
        Role::Witch => "witch",
        Role::Hunter => "hunter",
        Role::Cupid => "cupid",
    }
}

fn phase_kind(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::RoleReveal => "role_reveal",
        PhaseKind::Night => "night",
        PhaseKind::Dawn => "dawn",
        PhaseKind::HunterShot => "hunter_shot",
        PhaseKind::Discussion => "discussion",
        PhaseKind::Vote => "vote",
        PhaseKind::GameOver => "game_over",
    }
}

fn step_name(step: NightStep) -> &'static str {
    match step {
        NightStep::Cupid => "cupid",
        NightStep::Guard => "guard",
        NightStep::Wolves => "wolves",
        NightStep::Witch => "witch",
        NightStep::Seer => "seer",
    }
}

fn prompt_action(action: PromptAction) -> &'static str {
    match action {
        PromptAction::CupidPair => "cupid_pair",
        PromptAction::GuardProtect => "guard_protect",
        PromptAction::WolfChoose => "wolf_choose",
        PromptAction::WitchAct => "witch_act",
        PromptAction::SeerCheck => "seer_check",
        PromptAction::Decoy => "decoy",
    }
}

fn winner_name(winner: Winner) -> &'static str {
    match winner {
        Winner::Village => "village",
        Winner::Werewolves => "werewolves",
        Winner::Lovers => "lovers",
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rand::{SeedableRng, rngs::StdRng};
    use serde_json::{Value, json};

    use super::*;
    use crate::domain::{
        game::settings::SettingsPatch,
        lobby::{Credentials, Nickname, RoomCode},
    };

    fn nick(raw: &str) -> Nickname {
        Nickname::parse(raw).expect("hợp lệ")
    }

    fn render(lobby: &Lobby, game: Option<&GameSession>, viewer: PlayerId) -> Value {
        let context = ViewContext {
            lobby,
            game,
            version: 7,
            server_time: DateTime::UNIX_EPOCH,
        };
        let view = room_state(&context, viewer, |_| true);
        serde_json::to_value(view).expect("serialize được")
    }

    fn lobby_of(count: usize) -> (Lobby, Vec<Credentials>, StdRng) {
        let mut rng = StdRng::seed_from_u64(9);
        let code = RoomCode::parse("012345").expect("mã hợp lệ");
        let (mut lobby, host) = Lobby::create(code, nick("P0"), &mut rng);
        let mut members = vec![host];
        for n in 1..count {
            members.push(
                lobby
                    .join(nick(&format!("P{n}")), &mut rng)
                    .expect("còn chỗ"),
            );
        }
        (lobby, members, rng)
    }

    #[test]
    fn lobby_state_matches_protocol_shape() {
        let (lobby, members, _) = lobby_of(2);
        let (host, guest) = (&members[0], &members[1]);
        let state = render(&lobby, None, guest.player_id);
        let host_id = host.player_id.as_uuid().to_string();
        let guest_id = guest.player_id.as_uuid().to_string();

        assert_eq!(state["version"], 7);
        assert_eq!(state["server_time"], "1970-01-01T00:00:00.000Z");
        assert_eq!(state["room"]["code"], "012345");
        assert_eq!(state["room"]["status"], "lobby");
        assert_eq!(state["room"]["host_id"], host_id.as_str());
        assert_eq!(state["room"]["paused"], Value::Null);
        assert_eq!(state["room"]["settings"]["moderator_mode"], "auto");
        assert_eq!(
            state["room"]["settings"]["roles"],
            json!({"seer": true, "guard": true, "witch": false, "hunter": false, "cupid": false})
        );
        assert_eq!(
            state["room"]["role_setup"],
            json!({"wolves": 1, "villagers": 2, "valid": true})
        );
        assert_eq!(state["players"][0]["id"], host_id.as_str());
        assert_eq!(state["players"][1]["seat"], 1);
        assert_eq!(state["players"][1]["role"], Value::Null);
        assert_eq!(
            state["you"],
            json!({"player_id": guest_id, "role": null, "alive": true, "lover_id": null, "knowledge": null})
        );
        assert_eq!(
            state["phase"],
            json!({"kind": "lobby", "night": null, "step": null, "deadline_at": null,
                   "cutscene_until": null, "last_deaths": [], "votes": null, "result": null})
        );
        assert_eq!(state["prompt"], Value::Null);
        assert_eq!(state["moderator"], Value::Null);
    }

    #[test]
    fn players_only_see_their_own_role_during_game() {
        let (mut lobby, members, mut rng) = lobby_of(5);
        let game = lobby
            .start_game(members[0].player_id, &mut rng)
            .expect("đủ người");
        let session = GameSession::start(game, Duration::from_secs(1));

        for (index, member) in members.iter().enumerate() {
            let state = render(&lobby, Some(&session), member.player_id);
            let own_role = role_name(session.game().role_of(member.player_id).expect("có ghế"));
            assert_eq!(state["you"]["role"], own_role);
            for (other, player) in state["players"]
                .as_array()
                .expect("mảng")
                .iter()
                .enumerate()
            {
                if other == index {
                    assert_eq!(player["role"], own_role);
                } else {
                    assert_eq!(player["role"], Value::Null, "lộ vai người khác");
                }
            }
            assert_eq!(state["phase"]["kind"], "role_reveal");
            assert_eq!(state["prompt"]["action"], "ready");
            assert_eq!(state["moderator"], Value::Null);
            assert!(state["phase"]["deadline_at"].is_string());
        }
    }

    #[test]
    fn wolves_see_each_other_and_seer_sees_nothing_extra() {
        let (mut lobby, members, mut rng) = lobby_of(7);
        let game = lobby
            .start_game(members[0].player_id, &mut rng)
            .expect("đủ người");
        let session = GameSession::start(game, Duration::from_secs(1));
        let wolves: Vec<PlayerId> = session
            .game()
            .seats()
            .iter()
            .filter(|seat| seat.role.is_werewolf())
            .map(|seat| seat.id)
            .collect();
        assert_eq!(wolves.len(), 2);

        let wolf_state = render(&lobby, Some(&session), wolves[0]);
        assert_eq!(
            wolf_state["you"]["knowledge"]["wolf_team"],
            json!([wolves[1].as_uuid()])
        );

        let villager = session
            .game()
            .seats()
            .iter()
            .find(|seat| !seat.role.is_werewolf())
            .expect("có người tốt");
        let state = render(&lobby, Some(&session), villager.id);
        assert_eq!(state["you"]["knowledge"]["wolf_team"], json!([]));
    }

    #[test]
    fn spectating_host_sees_every_role_and_moderator_panel() {
        let (mut lobby, members, mut rng) = lobby_of(6);
        let host = members[0].player_id;
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, spectate).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let session = GameSession::start(game, Duration::from_secs(1));

        let state = render(&lobby, Some(&session), host);
        assert_eq!(state["players"][0]["is_spectator"], true);
        assert_eq!(state["players"][0]["role"], Value::Null);
        for player in &state["players"].as_array().expect("mảng")[1..] {
            assert!(player["role"].is_string());
        }
        assert_eq!(state["you"]["role"], Value::Null);
        assert_eq!(state["prompt"], Value::Null);
        assert!(state["moderator"].is_object());
    }
}
