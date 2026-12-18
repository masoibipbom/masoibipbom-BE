use std::collections::BTreeMap;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::{
    disguise::Lens,
    game::{
        night::{NightStep, PromptAction},
        player::PlayerId,
        role::{Alignment, Role, RoleToggles},
        settings::{ModeratorMode, RoomSettings},
        state::{
            DetectiveResult, Game, HeadhunterContract, Phase, PhaseKind, Seat, SeerResult,
            TrapOutcome, Winner, WitchPotions,
        },
    },
    lobby::{Lobby, RoomStatus},
    secret::{FakeNames, SecretMode, SecretPool, SecretRun},
};

use super::game::GameSession;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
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
#[cfg_attr(test, derive(ts_rs::TS))]
struct RoomView {
    code: String,
    status: RoomStatusView,
    host_id: Uuid,
    settings: SettingsView,
    role_setup: RoleSetupView,
    paused: Option<PausedView>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct PausedView {
    disconnected: Vec<Uuid>,
    resume_votes: Vec<Uuid>,
    by_moderator: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct SettingsView {
    max_players: u8,
    moderator_mode: ModeratorModeView,
    roles: RolesView,
    roles_customized: bool,
    wolves_customized: bool,
    night_step_secs: u16,
    discussion_secs: u16,
    vote_secs: u16,
    reveal_role_on_death: bool,
    witch_sees_bite_after_save: bool,
    announce_suspects: bool,
    secret_mode: bool,
    secret_pool: SecretPoolView,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct SecretPoolView {
    shuffle_names: bool,
    fake_names: bool,
    spin: bool,
    lone_alpha: bool,
}

impl From<SecretPool> for SecretPoolView {
    fn from(pool: SecretPool) -> Self {
        Self {
            shuffle_names: pool.shuffle_names,
            fake_names: pool.fake_names,
            spin: pool.spin,
            lone_alpha: pool.lone_alpha,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub(super) enum SecretModeView {
    ShuffleNames,
    FakeNames,
    Spin,
    LoneAlpha,
}

impl From<SecretMode> for SecretModeView {
    fn from(mode: SecretMode) -> Self {
        match mode {
            SecretMode::ShuffleNames => Self::ShuffleNames,
            SecretMode::FakeNames => Self::FakeNames,
            SecretMode::Spin => Self::Spin,
            SecretMode::LoneAlpha => Self::LoneAlpha,
        }
    }
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct RolesView {
    seer: bool,
    guard: bool,
    witch: bool,
    hunter: bool,
    cupid: bool,
    half_wolf: bool,
    fool: bool,
    traitor: bool,
    bear_tamer: bool,
    elder: bool,
    piper: bool,
    beast_hunter: bool,
    headhunter: bool,
    detective: bool,
    wolf_shaman: bool,
    alpha_wolf: bool,
    priest: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct RoleSetupView {
    wolves: u8,
    max_wolves: u8,
    villagers: u8,
    valid: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct PlayerView {
    id: Uuid,
    nickname: String,
    real_nickname: Option<String>,
    seat: usize,
    connected: bool,
    alive: bool,
    is_host: bool,
    is_spectator: bool,
    role: Option<RoleView>,
    turned: bool,
    face: Option<u32>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct YouView {
    player_id: Uuid,
    role: Option<RoleView>,
    turned: bool,
    alive: bool,
    lover_id: Option<Uuid>,
    knowledge: Option<KnowledgeView>,
    cheat: Option<CheatView>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct CheatView {
    picked_role: Option<RoleView>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct KnowledgeView {
    seer_results: Vec<SeerResultView>,
    detective_results: Vec<DetectiveResultView>,
    wolf_team: Vec<Uuid>,
    wolf_roles: BTreeMap<Uuid, RoleView>,
    hexed: Option<Uuid>,
    witch: Option<WitchView>,
    guard_last_target: Option<Uuid>,
    cupid_pair: Option<[Uuid; 2]>,
    elder_bitten: Option<bool>,
    charmed: Vec<Uuid>,
    hunter_target: Option<Uuid>,
    trap_target: Option<Uuid>,
    trap_outcome: Option<TrapOutcomeView>,
    headhunter: Option<HeadhunterView>,
    holy_water_target: Option<Uuid>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct HeadhunterView {
    target: Uuid,
    joined_village: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub(super) struct SeerResultView {
    target: Uuid,
    alignment: AlignmentView,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub(super) struct DetectiveResultView {
    targets: [Uuid; 2],
    same_side: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct WitchView {
    save_used: bool,
    poison_used: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct PhaseView {
    kind: PhaseKindView,
    night: Option<u16>,
    step: Option<NightStepView>,
    deadline_at: Option<String>,
    cutscene_until: Option<String>,
    last_deaths: Vec<Uuid>,
    holy_water_deaths: Vec<Uuid>,
    suspects: Vec<Uuid>,
    bear_growl: bool,
    powers_lost: bool,
    votes: Option<BTreeMap<Uuid, Option<Uuid>>>,
    result: Option<ResultView>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct ResultView {
    winner: Option<WinnerView>,
    winners: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct PromptView {
    action: PromptActionView,
    targets: Vec<Uuid>,
    submitted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    bitten_id: Option<Option<Uuid>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    wolf_choices: Option<BTreeMap<Uuid, Uuid>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    wolf_second_choices: Option<BTreeMap<Uuid, Uuid>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    charm_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    bite_count: Option<usize>,
    spin_result: Option<Vec<Uuid>>,
    spin_mode: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct ModeratorView {
    secret_mode: Option<SecretModeView>,
    lovers: Option<[Uuid; 2]>,
    witch: WitchView,
    guard_last_target: Option<Uuid>,
    seer_results: Vec<SeerResultView>,
    detective_results: Vec<DetectiveResultView>,
    charmed: Vec<Uuid>,
    hunter_target: Option<Uuid>,
    trap_target: Option<Uuid>,
    headhunter: Option<HeadhunterView>,
    hexed: Option<Uuid>,
    holy_water_target: Option<Uuid>,
    night: Option<ModeratorNightView>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct ModeratorNightView {
    submitted: Vec<Uuid>,
    wolf_choices: BTreeMap<Uuid, Uuid>,
    wolf_second_choices: BTreeMap<Uuid, Uuid>,
    cupid_pair: Option<[Uuid; 2]>,
    guard_target: Option<Uuid>,
    trap_target: Option<Uuid>,
    bitten: Option<Uuid>,
    second_bitten: Option<Uuid>,
    witch_save: bool,
    witch_poison: Option<Uuid>,
    piper_targets: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RoomStatusView {
    Lobby,
    InGame,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum ModeratorModeView {
    HostPlays,
    HostSpectates,
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub(super) enum RoleView {
    Werewolf,
    Villager,
    Seer,
    Guard,
    Witch,
    Hunter,
    Cupid,
    HalfWolf,
    Fool,
    Traitor,
    BearTamer,
    Elder,
    Piper,
    BeastHunter,
    Headhunter,
    Detective,
    WolfShaman,
    AlphaWolf,
    Priest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub(super) enum AlignmentView {
    Good,
    Evil,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum TrapOutcomeView {
    KilledWolf,
    BlockedKill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum PhaseKindView {
    Lobby,
    RoleReveal,
    Night,
    Dawn,
    Discussion,
    Vote,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum NightStepView {
    Cupid,
    Guard,
    BeastHunter,
    Hunter,
    Wolves,
    Witch,
    Seer,
    Detective,
    Piper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum PromptActionView {
    Ready,
    CupidPair,
    GuardProtect,
    BeastHunterTrap,
    HunterAim,
    WolfChoose,
    WitchAct,
    SeerCheck,
    DetectiveCheck,
    PiperCharm,
    Decoy,
    ShamanHex,
    PriestSplash,
    Vote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum WinnerView {
    Village,
    Werewolves,
    Lovers,
    Fool,
    Piper,
    Headhunter,
}

pub struct ViewContext<'a> {
    pub lobby: &'a Lobby,
    pub game: Option<&'a GameSession>,
    pub version: u64,
    pub server_time: DateTime<Utc>,
    pub cheat_code: bool,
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
    let cheating = is_cheating(context, viewer);
    let sees_all = spectating || cheating;
    let lens = viewer_lens(context, viewer);
    let fake_names = session
        .filter(|session| session.game().phase().kind() != PhaseKind::GameOver)
        .and_then(GameSession::secret)
        .and_then(SecretRun::fake_names);
    let names = NameSource {
        fake_names,
        reveal_real: sees_all,
    };

    StateView {
        version: context.version,
        server_time: timestamp(context.server_time),
        room: RoomView {
            code: lobby.code().to_string(),
            status: lobby.status().into(),
            host_id: shown(lens, lobby.host()),
            settings: settings_view(settings, preview.specials),
            role_setup: RoleSetupView {
                wolves: preview.wolves,
                max_wolves: preview.max_wolves,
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
                        .map(|id| shown(lens, id))
                        .collect(),
                    resume_votes: pause
                        .resume_votes()
                        .iter()
                        .map(|&id| shown(lens, id))
                        .collect(),
                    by_moderator: pause.by_moderator(),
                }),
        },
        players: players_view(lobby, game, viewer, sees_all, lens, names, &is_connected),
        you: YouView {
            player_id: viewer.as_uuid(),
            role: viewer_seat.map(|seat| seat.role.into()),
            turned: viewer_seat.is_some_and(|seat| seat.turned),
            alive: viewer_seat.is_none_or(|seat| seat.alive),
            lover_id: game
                .and_then(|game| game.lover_of(viewer))
                .map(|id| shown(lens, id)),
            knowledge: game
                .zip(viewer_seat)
                .map(|(game, seat)| knowledge(game, seat, lens)),
            cheat: cheating.then(|| CheatView {
                picked_role: lobby.picked_role(viewer).map(Into::into),
            }),
        },
        phase: match session {
            Some(session) => phase_view(session, context.server_time, lens),
            None => lobby_phase(),
        },
        prompt: game
            .zip(viewer_seat)
            .and_then(|(game, seat)| prompt(game, seat, lens)),
        moderator: session.filter(|_| sees_all).map(moderator_view),
    }
}

pub fn viewer_lens<'a>(context: &ViewContext<'a>, viewer: PlayerId) -> Lens<'a> {
    let Some(session) = context.game else {
        return Lens::identity();
    };
    let sees_truth = context.lobby.is_spectator(viewer)
        || is_cheating(context, viewer)
        || session.game().phase().kind() == PhaseKind::GameOver;
    match session.secret().and_then(SecretRun::disguise) {
        Some(disguise) if !sees_truth => disguise.lens(viewer),
        _ => Lens::identity(),
    }
}

fn is_cheating(context: &ViewContext<'_>, viewer: PlayerId) -> bool {
    context.cheat_code
        && context.lobby.has_cheat_code(viewer)
        && !context.lobby.is_spectator(viewer)
}

fn shown(lens: Lens<'_>, id: PlayerId) -> Uuid {
    lens.show(id).as_uuid()
}

#[derive(Clone, Copy)]
struct NameSource<'a> {
    fake_names: Option<&'a FakeNames>,
    reveal_real: bool,
}

fn players_view(
    lobby: &Lobby,
    game: Option<&Game>,
    viewer: PlayerId,
    sees_all: bool,
    lens: Lens<'_>,
    names: NameSource<'_>,
    is_connected: &impl Fn(PlayerId) -> bool,
) -> Vec<PlayerView> {
    let members = lobby.members();
    let mut players: Vec<PlayerView> = members
        .iter()
        .enumerate()
        .map(|(own_seat, member)| {
            let alias_id = lens.show(member.id);
            let (seat_number, alias) = members
                .iter()
                .enumerate()
                .find(|(_, other)| other.id == alias_id)
                .unwrap_or((own_seat, member));
            let seat = game.and_then(|game| game.seat(member.id));
            let visible_seat = match (game, seat) {
                (Some(game), Some(seat)) if role_visible(game, viewer, sees_all, seat) => {
                    Some(seat)
                }
                _ => None,
            };
            let real_nickname = alias.nickname.as_str().to_owned();
            let fake_name = names.fake_names.and_then(|fakes| fakes.name_of(alias.id));
            PlayerView {
                id: alias.id.as_uuid(),
                nickname: fake_name.map_or_else(|| real_nickname.clone(), str::to_owned),
                real_nickname: fake_name
                    .filter(|_| names.reveal_real)
                    .map(|_| real_nickname),
                seat: seat_number,
                connected: is_connected(member.id),
                alive: seat.is_none_or(|seat| seat.alive),
                is_host: member.id == lobby.host(),
                is_spectator: lobby.is_spectator(member.id),
                role: visible_seat.map(|seat| seat.role.into()),
                turned: visible_seat.is_some_and(|seat| seat.turned),
                face: alias.face.as_ref().map(|face| face.revision),
            }
        })
        .collect();
    players.sort_by_key(|player| player.seat);
    players
}

fn role_visible(game: &Game, viewer: PlayerId, sees_all: bool, seat: &Seat) -> bool {
    game.phase().kind() == PhaseKind::GameOver
        || sees_all
        || seat.id == viewer
        || (!seat.alive && game.settings().reveal_role_on_death())
}

fn knowledge(game: &Game, seat: &Seat, lens: Lens<'_>) -> KnowledgeView {
    let show = |id: PlayerId| shown(lens, id);
    KnowledgeView {
        seer_results: if seat.role == Role::Seer {
            game.seer_results()
                .iter()
                .map(|&result| SeerResultView {
                    target: show(result.target),
                    ..result.into()
                })
                .collect()
        } else {
            Vec::new()
        },
        detective_results: if seat.role == Role::Detective {
            game.detective_results()
                .iter()
                .map(|&result| DetectiveResultView {
                    targets: result.targets.map(show),
                    ..result.into()
                })
                .collect()
        } else {
            Vec::new()
        },
        wolf_team: if seat.is_wolf() || seat.role == Role::Traitor {
            game.seats()
                .iter()
                .filter(|other| other.is_wolf() && other.id != seat.id)
                .map(|other| show(other.id))
                .collect()
        } else {
            Vec::new()
        },
        wolf_roles: if seat.is_wolf() {
            game.seats()
                .iter()
                .filter(|other| matches!(other.role, Role::WolfShaman | Role::AlphaWolf))
                .map(|other| (show(other.id), other.role.into()))
                .collect()
        } else {
            BTreeMap::new()
        },
        hexed: game.hexed().filter(|_| seat.is_wolf()).map(show),
        witch: (seat.role == Role::Witch).then(|| witch_view(game.witch_potions())),
        guard_last_target: if seat.role == Role::Guard {
            game.guard_last_target().map(show)
        } else {
            None
        },
        cupid_pair: if seat.role == Role::Cupid {
            game.lovers().map(|pair| pair.map(show))
        } else {
            None
        },
        elder_bitten: (seat.role == Role::Elder).then(|| game.elder_bitten()),
        charmed: if seat.charmed || seat.role == Role::Piper {
            game.charmed().map(show).collect()
        } else {
            Vec::new()
        },
        hunter_target: game
            .hunter_target()
            .filter(|_| seat.role == Role::Hunter)
            .map(show),
        trap_target: game
            .trap_target()
            .filter(|_| seat.role == Role::BeastHunter)
            .map(show),
        trap_outcome: game
            .trap_outcome()
            .filter(|_| seat.role == Role::BeastHunter)
            .map(Into::into),
        headhunter: game
            .headhunter()
            .filter(|_| seat.role == Role::Headhunter)
            .map(|contract| HeadhunterView {
                target: show(contract.target),
                ..contract.into()
            }),
        holy_water_target: game
            .holy_water_target()
            .filter(|_| seat.role == Role::Priest)
            .map(show),
    }
}

fn prompt(game: &Game, seat: &Seat, lens: Lens<'_>) -> Option<PromptView> {
    let show = |id: PlayerId| shown(lens, id);
    match game.phase() {
        Phase::RoleReveal { ready } => Some(PromptView {
            action: PromptActionView::Ready,
            targets: Vec::new(),
            submitted: ready.contains(&seat.id),
            bitten_id: None,
            wolf_choices: None,
            wolf_second_choices: None,
            charm_count: None,
            bite_count: None,
            spin_result: None,
            spin_mode: false,
        }),
        Phase::Night(_) => game.night_prompt(seat.id).map(|prompt| PromptView {
            action: prompt.action.into(),
            targets: prompt.targets.into_iter().map(show).collect(),
            submitted: prompt.submitted,
            bitten_id: (prompt.action == PromptAction::WitchAct).then(|| prompt.bitten.map(show)),
            wolf_choices: (prompt.action == PromptAction::WolfChoose).then(|| {
                prompt
                    .wolf_choices
                    .into_iter()
                    .map(|(wolf, target)| (show(wolf), show(target)))
                    .collect()
            }),
            wolf_second_choices: (prompt.action == PromptAction::WolfChoose
                && prompt.bite_count.is_some())
            .then(|| {
                prompt
                    .wolf_second_choices
                    .into_iter()
                    .map(|(wolf, target)| (show(wolf), show(target)))
                    .collect()
            }),
            charm_count: prompt.charm_count,
            bite_count: prompt.bite_count,
            spin_result: prompt
                .spin_result
                .map(|targets| targets.into_iter().map(show).collect()),
            spin_mode: game.spin_mode(),
        }),
        Phase::Discussion if seat.role == Role::Priest => {
            game.splash_targets(seat.id).map(|targets| PromptView {
                action: PromptActionView::PriestSplash,
                targets: targets.into_iter().map(show).collect(),
                submitted: false,
                bitten_id: None,
                wolf_choices: None,
                wolf_second_choices: None,
                charm_count: None,
                bite_count: None,
                spin_result: None,
                spin_mode: false,
            })
        }
        Phase::Discussion => game.hex_prompt(seat.id).map(|prompt| PromptView {
            action: PromptActionView::ShamanHex,
            targets: prompt.targets.into_iter().map(show).collect(),
            submitted: prompt.submitted,
            bitten_id: None,
            wolf_choices: None,
            wolf_second_choices: None,
            charm_count: None,
            bite_count: None,
            spin_result: None,
            spin_mode: false,
        }),
        Phase::Vote { votes } if seat.alive => Some(PromptView {
            action: PromptActionView::Vote,
            targets: game
                .alive_ids()
                .filter(|&target| target != seat.id)
                .map(show)
                .collect(),
            submitted: votes.contains_key(&seat.id),
            bitten_id: None,
            wolf_choices: None,
            wolf_second_choices: None,
            charm_count: None,
            bite_count: None,
            spin_result: None,
            spin_mode: false,
        }),
        _ => None,
    }
}

fn phase_view(session: &GameSession, now: DateTime<Utc>, lens: Lens<'_>) -> PhaseView {
    let show = |id: PlayerId| shown(lens, id);
    let game = session.game();
    let phase = game.phase();
    PhaseView {
        kind: phase.kind().into(),
        night: game.night().map(|night| night.number()),
        step: game.night().map(|night| night.step().into()),
        deadline_at: session.deadline(now).map(timestamp),
        cutscene_until: session.cutscene_until(now).map(timestamp),
        last_deaths: game.last_deaths().iter().copied().map(show).collect(),
        holy_water_deaths: game.holy_water_deaths().iter().copied().map(show).collect(),
        suspects: game.suspects().iter().copied().map(show).collect(),
        bear_growl: game.bear_growl(),
        powers_lost: game.powers_lost(),
        votes: game.votes().map(|votes| {
            votes
                .iter()
                .map(|(voter, target)| (show(*voter), target.map(show)))
                .collect()
        }),
        result: match phase {
            Phase::GameOver(result) => Some(ResultView {
                winner: result.winner.map(Into::into),
                winners: result.winners.iter().copied().map(show).collect(),
            }),
            _ => None,
        },
    }
}

fn lobby_phase() -> PhaseView {
    PhaseView {
        kind: PhaseKindView::Lobby,
        night: None,
        step: None,
        deadline_at: None,
        cutscene_until: None,
        last_deaths: Vec::new(),
        holy_water_deaths: Vec::new(),
        suspects: Vec::new(),
        bear_growl: false,
        powers_lost: false,
        votes: None,
        result: None,
    }
}

fn moderator_view(session: &GameSession) -> ModeratorView {
    let game = session.game();
    ModeratorView {
        secret_mode: session.secret().map(|secret| secret.mode().into()),
        lovers: game.lovers().map(|pair| pair.map(PlayerId::as_uuid)),
        witch: witch_view(game.witch_potions()),
        guard_last_target: game.guard_last_target().map(PlayerId::as_uuid),
        seer_results: seer_results(game),
        detective_results: detective_results(game),
        charmed: charmed(game),
        hunter_target: game.hunter_target().map(PlayerId::as_uuid),
        trap_target: game.trap_target().map(PlayerId::as_uuid),
        headhunter: game.headhunter().map(Into::into),
        hexed: game.hexed().map(PlayerId::as_uuid),
        holy_water_target: game.holy_water_target().map(PlayerId::as_uuid),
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
            wolf_second_choices: night
                .wolf_second_choices()
                .iter()
                .map(|(wolf, target)| (wolf.as_uuid(), target.as_uuid()))
                .collect(),
            cupid_pair: night.cupid_pair().map(|pair| pair.map(PlayerId::as_uuid)),
            guard_target: night.guard_target().map(PlayerId::as_uuid),
            trap_target: night.trap_target().map(PlayerId::as_uuid),
            bitten: night.bitten().map(PlayerId::as_uuid),
            second_bitten: night.second_bitten().map(PlayerId::as_uuid),
            witch_save: night.witch_save(),
            witch_poison: night.witch_poison().map(PlayerId::as_uuid),
            piper_targets: night
                .piper_targets()
                .iter()
                .copied()
                .map(PlayerId::as_uuid)
                .collect(),
        }),
    }
}

fn seer_results(game: &Game) -> Vec<SeerResultView> {
    game.seer_results()
        .iter()
        .copied()
        .map(Into::into)
        .collect()
}

fn detective_results(game: &Game) -> Vec<DetectiveResultView> {
    game.detective_results()
        .iter()
        .copied()
        .map(Into::into)
        .collect()
}

fn charmed(game: &Game) -> Vec<Uuid> {
    game.charmed().map(PlayerId::as_uuid).collect()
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
            ModeratorMode::HostPlays => ModeratorModeView::HostPlays,
            ModeratorMode::HostSpectates => ModeratorModeView::HostSpectates,
            ModeratorMode::Auto => ModeratorModeView::Auto,
        },
        roles: RolesView {
            seer: roles.seer,
            guard: roles.guard,
            witch: roles.witch,
            hunter: roles.hunter,
            cupid: roles.cupid,
            half_wolf: roles.half_wolf,
            fool: roles.fool,
            traitor: roles.traitor,
            bear_tamer: roles.bear_tamer,
            elder: roles.elder,
            piper: roles.piper,
            beast_hunter: roles.beast_hunter,
            headhunter: roles.headhunter,
            detective: roles.detective,
            wolf_shaman: roles.wolf_shaman,
            alpha_wolf: roles.alpha_wolf,
            priest: roles.priest,
        },
        roles_customized: settings.roles_customized(),
        wolves_customized: settings.wolves_customized(),
        night_step_secs: settings.night_step_secs(),
        discussion_secs: settings.discussion_secs(),
        vote_secs: settings.vote_secs(),
        reveal_role_on_death: settings.reveal_role_on_death(),
        witch_sees_bite_after_save: settings.witch_sees_bite_after_save(),
        announce_suspects: settings.announce_suspects(),
        secret_mode: settings.secret_mode(),
        secret_pool: settings.secret_pool().into(),
    }
}

pub fn timestamp(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(SecondsFormat::Millis, true)
}

impl From<RoomStatus> for RoomStatusView {
    fn from(status: RoomStatus) -> Self {
        match status {
            RoomStatus::Lobby => Self::Lobby,
            RoomStatus::InGame => Self::InGame,
            RoomStatus::GameOver => Self::GameOver,
        }
    }
}

impl From<Role> for RoleView {
    fn from(role: Role) -> Self {
        match role {
            Role::Werewolf => Self::Werewolf,
            Role::Villager => Self::Villager,
            Role::Seer => Self::Seer,
            Role::Guard => Self::Guard,
            Role::Witch => Self::Witch,
            Role::Hunter => Self::Hunter,
            Role::Cupid => Self::Cupid,
            Role::HalfWolf => Self::HalfWolf,
            Role::Fool => Self::Fool,
            Role::Traitor => Self::Traitor,
            Role::BearTamer => Self::BearTamer,
            Role::Elder => Self::Elder,
            Role::Piper => Self::Piper,
            Role::BeastHunter => Self::BeastHunter,
            Role::Headhunter => Self::Headhunter,
            Role::Detective => Self::Detective,
            Role::WolfShaman => Self::WolfShaman,
            Role::AlphaWolf => Self::AlphaWolf,
            Role::Priest => Self::Priest,
        }
    }
}

impl From<RoleView> for Role {
    fn from(role: RoleView) -> Self {
        match role {
            RoleView::Werewolf => Self::Werewolf,
            RoleView::Villager => Self::Villager,
            RoleView::Seer => Self::Seer,
            RoleView::Guard => Self::Guard,
            RoleView::Witch => Self::Witch,
            RoleView::Hunter => Self::Hunter,
            RoleView::Cupid => Self::Cupid,
            RoleView::HalfWolf => Self::HalfWolf,
            RoleView::Fool => Self::Fool,
            RoleView::Traitor => Self::Traitor,
            RoleView::BearTamer => Self::BearTamer,
            RoleView::Elder => Self::Elder,
            RoleView::Piper => Self::Piper,
            RoleView::BeastHunter => Self::BeastHunter,
            RoleView::Headhunter => Self::Headhunter,
            RoleView::Detective => Self::Detective,
            RoleView::WolfShaman => Self::WolfShaman,
            RoleView::AlphaWolf => Self::AlphaWolf,
            RoleView::Priest => Self::Priest,
        }
    }
}

impl From<SeerResult> for SeerResultView {
    fn from(result: SeerResult) -> Self {
        Self {
            target: result.target.as_uuid(),
            alignment: match result.alignment {
                Alignment::Good => AlignmentView::Good,
                Alignment::Evil => AlignmentView::Evil,
                Alignment::Unknown => AlignmentView::Unknown,
            },
        }
    }
}

impl From<DetectiveResult> for DetectiveResultView {
    fn from(result: DetectiveResult) -> Self {
        Self {
            targets: result.targets.map(PlayerId::as_uuid),
            same_side: result.same_side,
        }
    }
}

impl From<TrapOutcome> for TrapOutcomeView {
    fn from(outcome: TrapOutcome) -> Self {
        match outcome {
            TrapOutcome::KilledWolf => Self::KilledWolf,
            TrapOutcome::BlockedKill => Self::BlockedKill,
        }
    }
}

impl From<PhaseKind> for PhaseKindView {
    fn from(kind: PhaseKind) -> Self {
        match kind {
            PhaseKind::RoleReveal => Self::RoleReveal,
            PhaseKind::Night => Self::Night,
            PhaseKind::Dawn => Self::Dawn,
            PhaseKind::Discussion => Self::Discussion,
            PhaseKind::Vote => Self::Vote,
            PhaseKind::GameOver => Self::GameOver,
        }
    }
}

impl From<NightStep> for NightStepView {
    fn from(step: NightStep) -> Self {
        match step {
            NightStep::Cupid => Self::Cupid,
            NightStep::Guard => Self::Guard,
            NightStep::BeastHunter => Self::BeastHunter,
            NightStep::Hunter => Self::Hunter,
            NightStep::Wolves => Self::Wolves,
            NightStep::Witch => Self::Witch,
            NightStep::Seer => Self::Seer,
            NightStep::Detective => Self::Detective,
            NightStep::Piper => Self::Piper,
        }
    }
}

impl From<PromptAction> for PromptActionView {
    fn from(action: PromptAction) -> Self {
        match action {
            PromptAction::CupidPair => Self::CupidPair,
            PromptAction::GuardProtect => Self::GuardProtect,
            PromptAction::BeastHunterTrap => Self::BeastHunterTrap,
            PromptAction::HunterAim => Self::HunterAim,
            PromptAction::WolfChoose => Self::WolfChoose,
            PromptAction::WitchAct => Self::WitchAct,
            PromptAction::SeerCheck => Self::SeerCheck,
            PromptAction::DetectiveCheck => Self::DetectiveCheck,
            PromptAction::PiperCharm => Self::PiperCharm,
            PromptAction::Decoy => Self::Decoy,
        }
    }
}

impl From<Winner> for WinnerView {
    fn from(winner: Winner) -> Self {
        match winner {
            Winner::Village => Self::Village,
            Winner::Werewolves => Self::Werewolves,
            Winner::Lovers => Self::Lovers,
            Winner::Fool => Self::Fool,
            Winner::Piper => Self::Piper,
            Winner::Headhunter => Self::Headhunter,
        }
    }
}

impl From<HeadhunterContract> for HeadhunterView {
    fn from(contract: HeadhunterContract) -> Self {
        Self {
            target: contract.target.as_uuid(),
            joined_village: contract.joined_village,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rand::{SeedableRng, rngs::StdRng};
    use serde_json::{Value, json};

    use super::*;
    use crate::domain::{
        game::{
            night::NightAction,
            role::RoleTogglesPatch,
            settings::{RolesPatch, SettingsPatch},
        },
        lobby::{Credentials, Nickname, RoomCode},
        secret::{FAKE_NAMES, SecretPoolPatch},
    };

    #[test]
    fn view_enums_serialize_as_protocol_strings() {
        let text = |value: Value| value.as_str().map(str::to_owned).expect("chuỗi");
        let cases = [
            (json!(RoomStatusView::Lobby), "lobby"),
            (json!(RoomStatusView::InGame), "in_game"),
            (json!(RoomStatusView::GameOver), "game_over"),
            (json!(ModeratorModeView::HostPlays), "host_plays"),
            (json!(ModeratorModeView::HostSpectates), "host_spectates"),
            (json!(ModeratorModeView::Auto), "auto"),
            (json!(RoleView::Werewolf), "werewolf"),
            (json!(RoleView::Villager), "villager"),
            (json!(RoleView::Seer), "seer"),
            (json!(RoleView::Guard), "guard"),
            (json!(RoleView::Witch), "witch"),
            (json!(RoleView::Hunter), "hunter"),
            (json!(RoleView::Cupid), "cupid"),
            (json!(RoleView::HalfWolf), "half_wolf"),
            (json!(RoleView::Fool), "fool"),
            (json!(RoleView::Traitor), "traitor"),
            (json!(RoleView::BearTamer), "bear_tamer"),
            (json!(RoleView::Elder), "elder"),
            (json!(RoleView::Piper), "piper"),
            (json!(RoleView::BeastHunter), "beast_hunter"),
            (json!(RoleView::Headhunter), "headhunter"),
            (json!(RoleView::Detective), "detective"),
            (json!(RoleView::WolfShaman), "wolf_shaman"),
            (json!(RoleView::AlphaWolf), "alpha_wolf"),
            (json!(TrapOutcomeView::KilledWolf), "killed_wolf"),
            (json!(TrapOutcomeView::BlockedKill), "blocked_kill"),
            (json!(AlignmentView::Good), "good"),
            (json!(AlignmentView::Evil), "evil"),
            (json!(AlignmentView::Unknown), "unknown"),
            (json!(PhaseKindView::Lobby), "lobby"),
            (json!(PhaseKindView::RoleReveal), "role_reveal"),
            (json!(PhaseKindView::Night), "night"),
            (json!(PhaseKindView::Dawn), "dawn"),
            (json!(PhaseKindView::Discussion), "discussion"),
            (json!(PhaseKindView::Vote), "vote"),
            (json!(PhaseKindView::GameOver), "game_over"),
            (json!(NightStepView::Cupid), "cupid"),
            (json!(NightStepView::Guard), "guard"),
            (json!(NightStepView::BeastHunter), "beast_hunter"),
            (json!(NightStepView::Hunter), "hunter"),
            (json!(NightStepView::Wolves), "wolves"),
            (json!(NightStepView::Witch), "witch"),
            (json!(NightStepView::Seer), "seer"),
            (json!(NightStepView::Detective), "detective"),
            (json!(NightStepView::Piper), "piper"),
            (json!(PromptActionView::Ready), "ready"),
            (json!(PromptActionView::CupidPair), "cupid_pair"),
            (json!(PromptActionView::GuardProtect), "guard_protect"),
            (
                json!(PromptActionView::BeastHunterTrap),
                "beast_hunter_trap",
            ),
            (json!(PromptActionView::HunterAim), "hunter_aim"),
            (json!(PromptActionView::WolfChoose), "wolf_choose"),
            (json!(PromptActionView::WitchAct), "witch_act"),
            (json!(PromptActionView::SeerCheck), "seer_check"),
            (json!(PromptActionView::DetectiveCheck), "detective_check"),
            (json!(PromptActionView::PiperCharm), "piper_charm"),
            (json!(PromptActionView::Decoy), "decoy"),
            (json!(PromptActionView::ShamanHex), "shaman_hex"),
            (json!(PromptActionView::PriestSplash), "priest_splash"),
            (json!(PromptActionView::Vote), "vote"),
            (json!(WinnerView::Village), "village"),
            (json!(WinnerView::Werewolves), "werewolves"),
            (json!(WinnerView::Lovers), "lovers"),
            (json!(WinnerView::Fool), "fool"),
            (json!(WinnerView::Piper), "piper"),
            (json!(WinnerView::Headhunter), "headhunter"),
        ];
        for (value, expected) in cases {
            assert_eq!(text(value), expected);
        }
    }

    fn nick(raw: &str) -> Nickname {
        Nickname::parse(raw).expect("hợp lệ")
    }

    fn render(lobby: &Lobby, game: Option<&GameSession>, viewer: PlayerId) -> Value {
        render_with(lobby, game, viewer, false)
    }

    fn render_with(
        lobby: &Lobby,
        game: Option<&GameSession>,
        viewer: PlayerId,
        cheat_code: bool,
    ) -> Value {
        let context = ViewContext {
            lobby,
            game,
            version: 7,
            server_time: DateTime::UNIX_EPOCH,
            cheat_code,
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
            json!({"seer": true, "guard": true, "witch": false, "hunter": false, "cupid": false, "half_wolf": false, "fool": false,
                   "traitor": false, "bear_tamer": false, "elder": false, "piper": false, "beast_hunter": false, "headhunter": false,
                   "detective": false, "wolf_shaman": false, "alpha_wolf": false, "priest": false})
        );
        assert_eq!(
            state["room"]["role_setup"],
            json!({"wolves": 1, "max_wolves": 2, "villagers": 2, "valid": true})
        );
        assert_eq!(state["players"][0]["id"], host_id.as_str());
        assert_eq!(state["players"][1]["seat"], 1);
        assert_eq!(state["players"][1]["role"], Value::Null);
        assert_eq!(
            state["you"],
            json!({"player_id": guest_id, "role": null, "turned": false, "alive": true, "lover_id": null, "knowledge": null, "cheat": null})
        );
        assert_eq!(
            state["phase"],
            json!({"kind": "lobby", "night": null, "step": null, "deadline_at": null,
                   "cutscene_until": null, "last_deaths": [], "holy_water_deaths": [], "suspects": [], "bear_growl": false,
                   "powers_lost": false, "votes": null, "result": null})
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
            let own_role = serde_json::to_value(RoleView::from(
                session.game().role_of(member.player_id).expect("có ghế"),
            ))
            .expect("serialize được");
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
    fn traitor_sees_the_pack_and_only_the_elder_learns_about_the_bite() {
        let (mut lobby, members, mut rng) = lobby_of(7);
        let host = members[0].player_id;
        let roles = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                guard: Some(false),
                witch: Some(false),
                traitor: Some(true),
                elder: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, roles).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let session = GameSession::start(game, Duration::from_secs(1));
        let holder = |role: Role| -> Vec<PlayerId> {
            session
                .game()
                .seats()
                .iter()
                .filter(|seat| seat.role == role)
                .map(|seat| seat.id)
                .collect()
        };
        let wolves = holder(Role::Werewolf);
        let (traitor, elder) = (holder(Role::Traitor)[0], holder(Role::Elder)[0]);
        let ids = |list: &Value| -> Vec<String> {
            let mut ids: Vec<String> = list
                .as_array()
                .expect("mảng")
                .iter()
                .map(|id| id.as_str().expect("uuid").to_owned())
                .collect();
            ids.sort();
            ids
        };
        let mut pack: Vec<String> = wolves.iter().map(|id| id.as_uuid().to_string()).collect();
        pack.sort();

        let traitor_state = render(&lobby, Some(&session), traitor);
        assert_eq!(ids(&traitor_state["you"]["knowledge"]["wolf_team"]), pack);
        let wolf_state = render(&lobby, Some(&session), wolves[0]);
        assert_eq!(
            wolf_state["you"]["knowledge"]["wolf_team"],
            json!([wolves[1].as_uuid()]),
            "Sói không thấy Kẻ phản bội"
        );

        for member in &members {
            let state = render(&lobby, Some(&session), member.player_id);
            let expected = if member.player_id == elder {
                json!(false)
            } else {
                Value::Null
            };
            assert_eq!(state["you"]["knowledge"]["elder_bitten"], expected);
            assert_eq!(state["phase"]["bear_growl"], false);
            assert_eq!(state["phase"]["powers_lost"], false);
        }
    }

    #[test]
    fn only_cupid_sees_the_whole_couple() {
        let (mut lobby, members, mut rng) = lobby_of(9);
        let game = lobby
            .start_game(members[0].player_id, &mut rng)
            .expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        let cupid = session
            .game()
            .seats()
            .iter()
            .find(|seat| seat.role == Role::Cupid)
            .expect("9 người có Cupid")
            .id;
        let before = render(&lobby, Some(&session), cupid);
        assert_eq!(before["you"]["knowledge"]["cupid_pair"], Value::Null);

        for _ in 0..4 {
            if session.game().lovers().is_none() {
                session.skip(&mut rng).expect("bỏ qua được");
            }
        }
        let pair = session.game().lovers().expect("máy đã ghép đôi");
        for member in &members {
            let state = render(&lobby, Some(&session), member.player_id);
            let expected = if member.player_id == cupid {
                json!(pair.map(PlayerId::as_uuid))
            } else {
                Value::Null
            };
            assert_eq!(state["you"]["knowledge"]["cupid_pair"], expected);
        }
    }

    fn secret_session(
        lobby: &mut Lobby,
        host: PlayerId,
        mode: SecretMode,
        rng: &mut StdRng,
    ) -> GameSession {
        let only = |wanted| Some(mode == wanted);
        let secret = SettingsPatch {
            secret_mode: Some(true),
            secret_pool: Some(SecretPoolPatch {
                shuffle_names: only(SecretMode::ShuffleNames),
                fake_names: only(SecretMode::FakeNames),
                spin: only(SecretMode::Spin),
                lone_alpha: only(SecretMode::LoneAlpha),
            }),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, secret).expect("hợp lệ");
        let mut game = if mode == SecretMode::LoneAlpha {
            lobby.start_lone_alpha_game(host, rng)
        } else {
            lobby.start_game(host, rng)
        }
        .expect("đủ người");
        let seated: Vec<(PlayerId, &str)> = game
            .seats()
            .iter()
            .map(|seat| {
                let member = lobby
                    .members()
                    .iter()
                    .find(|member| member.id == seat.id)
                    .expect("có trong phòng");
                (seat.id, member.nickname.as_str())
            })
            .collect();
        let run = SecretRun::draw(lobby.settings().secret_pool(), &seated, rng);
        assert_eq!(run.as_ref().map(SecretRun::mode), Some(mode));
        if run == Some(SecretRun::Spin) {
            game.enable_spin_mode();
        }
        GameSession::start(game, Duration::from_secs(1)).with_secret(run)
    }

    fn disguised_session(lobby: &mut Lobby, host: PlayerId, rng: &mut StdRng) -> GameSession {
        secret_session(lobby, host, SecretMode::ShuffleNames, rng)
    }

    fn host_entry_id(state: &Value) -> Value {
        state["players"]
            .as_array()
            .expect("mảng")
            .iter()
            .find(|player| player["is_host"] == true)
            .map(|player| player["id"].clone())
            .expect("có chủ phòng")
    }

    #[test]
    fn players_see_disguised_ids_but_cheater_sees_real_ones() {
        let (mut lobby, members, mut rng) = lobby_with_cheater();
        let host = members[0].player_id;
        let session = disguised_session(&mut lobby, host, &mut rng);
        let host_uuid = json!(host.as_uuid());

        let cheater = render_with(&lobby, Some(&session), members[1].player_id, true);
        assert_eq!(host_entry_id(&cheater), host_uuid);
        assert_eq!(cheater["room"]["host_id"], host_uuid);

        for member in &members[2..] {
            let state = render_with(&lobby, Some(&session), member.player_id, true);
            assert_ne!(host_entry_id(&state), host_uuid);
            assert_eq!(state["room"]["host_id"], host_entry_id(&state));
            assert_eq!(state["you"]["player_id"], json!(member.player_id.as_uuid()));
        }

        let off = render_with(&lobby, Some(&session), members[1].player_id, false);
        assert_ne!(
            host_entry_id(&off),
            host_uuid,
            "tắt cheat thì bị tráo như thường"
        );
    }

    #[test]
    fn spectating_host_sees_real_ids_and_is_never_disguised() {
        let (mut lobby, members, mut rng) = lobby_of(6);
        let host = members[0].player_id;
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, spectate).expect("hợp lệ");
        let session = disguised_session(&mut lobby, host, &mut rng);

        let moderator = render(&lobby, Some(&session), host);
        for (index, player) in moderator["players"]
            .as_array()
            .expect("mảng")
            .iter()
            .enumerate()
        {
            assert_eq!(player["id"], json!(members[index].player_id.as_uuid()));
        }
        let player = render(&lobby, Some(&session), members[1].player_id);
        assert_eq!(host_entry_id(&player), json!(host.as_uuid()));
    }

    fn names_by_id(state: &Value) -> BTreeMap<String, (Value, Value)> {
        state["players"]
            .as_array()
            .expect("mảng")
            .iter()
            .map(|player| {
                (
                    player["id"].as_str().expect("id").to_owned(),
                    (player["nickname"].clone(), player["real_nickname"].clone()),
                )
            })
            .collect()
    }

    #[test]
    fn fake_names_are_shared_by_everyone_and_only_cheater_sees_real_names() {
        let (mut lobby, members, mut rng) = lobby_with_cheater();
        let host = members[0].player_id;
        let cheater = members[1].player_id;
        let session = secret_session(&mut lobby, host, SecretMode::FakeNames, &mut rng);
        let real_names = ["P0", "Phatj97", "P2", "P3", "P4"];

        let players = render_with(&lobby, Some(&session), members[2].player_id, true);
        let shared = names_by_id(&players);
        for (nickname, real_nickname) in shared.values() {
            let nickname = nickname.as_str().expect("tên");
            assert!(FAKE_NAMES.contains(&nickname), "{nickname}");
            assert!(!real_names.contains(&nickname));
            assert_eq!(*real_nickname, Value::Null);
        }
        assert_eq!(players["moderator"], Value::Null);
        for member in &members[3..] {
            let state = render_with(&lobby, Some(&session), member.player_id, true);
            assert_eq!(
                names_by_id(&state),
                shared,
                "cả phòng thấy chung một tên giả"
            );
        }

        let cheating = render_with(&lobby, Some(&session), cheater, true);
        assert_eq!(cheating["moderator"]["secret_mode"], "fake_names");
        for (index, member) in members.iter().enumerate() {
            let (nickname, real_nickname) =
                &names_by_id(&cheating)[&member.player_id.as_uuid().to_string()];
            assert_eq!(*nickname, shared[&member.player_id.as_uuid().to_string()].0);
            assert_eq!(*real_nickname, json!(real_names[index]));
        }
    }

    #[test]
    fn fake_names_skip_the_spectating_host_and_vanish_at_game_over() {
        let (mut lobby, members, mut rng) = lobby_of(6);
        let host = members[0].player_id;
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, spectate).expect("hợp lệ");
        let mut session = secret_session(&mut lobby, host, SecretMode::FakeNames, &mut rng);
        let host_key = host.as_uuid().to_string();

        let moderator = render(&lobby, Some(&session), host);
        assert_eq!(moderator["moderator"]["secret_mode"], "fake_names");
        let player = render(&lobby, Some(&session), members[1].player_id);
        assert_eq!(names_by_id(&player)[&host_key].0, "P0");
        assert_ne!(
            names_by_id(&player)[&members[1].player_id.as_uuid().to_string()].0,
            "P1"
        );

        session.end().expect("kết thúc được");
        let over = render(&lobby, Some(&session), members[1].player_id);
        for (index, member) in members.iter().enumerate() {
            let (nickname, real_nickname) =
                &names_by_id(&over)[&member.player_id.as_uuid().to_string()];
            assert_eq!(*nickname, json!(format!("P{index}")));
            assert_eq!(*real_nickname, Value::Null);
        }
    }

    #[test]
    fn spin_result_reaches_only_the_spinner_and_the_mode_only_the_cheater() {
        let (mut lobby, members, mut rng) = lobby_with_cheater();
        let host = members[0].player_id;
        let cheater = members[1].player_id;
        let mut session = secret_session(&mut lobby, host, SecretMode::Spin, &mut rng);
        while session.game().night().map(|night| night.step()) != Some(NightStep::Wolves) {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let wolf = session
            .game()
            .seats()
            .iter()
            .find(|seat| seat.role == Role::Werewolf)
            .map(|seat| seat.id)
            .expect("có Sói");
        let picked = session
            .game_mut()
            .spin_night_action(wolf, &mut rng)
            .expect("Sói quay được");

        let wolf_view = render_with(&lobby, Some(&session), wolf, true);
        assert_eq!(
            wolf_view["prompt"]["spin_result"],
            json!(picked.iter().map(|id| id.as_uuid()).collect::<Vec<_>>())
        );
        assert_eq!(
            wolf_view["prompt"]["targets"].as_array().map(Vec::len),
            Some(5)
        );
        for member in members.iter().filter(|member| member.player_id != wolf) {
            let state = render_with(&lobby, Some(&session), member.player_id, true);
            assert_eq!(state["prompt"]["spin_result"], Value::Null);
            assert_eq!(state["prompt"]["spin_mode"], true, "ai cũng biết phải quay");
            let expected = if member.player_id == cheater {
                json!("spin")
            } else {
                Value::Null
            };
            assert_eq!(state["moderator"]["secret_mode"], expected);
        }
    }

    #[test]
    fn lone_alpha_sees_both_bites_and_the_moderator_panel_shows_them_apart() {
        let (mut lobby, members, mut rng) = lobby_with_cheater();
        let host = members[0].player_id;
        let cheater = members[1].player_id;
        let mut session = secret_session(&mut lobby, host, SecretMode::LoneAlpha, &mut rng);
        while session.game().night().map(|night| night.step()) != Some(NightStep::Wolves) {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let alpha = session
            .game()
            .seats()
            .iter()
            .find(|seat| seat.role == Role::AlphaWolf)
            .map(|seat| seat.id)
            .expect("có Sói Đầu Đàn");
        let prey: Vec<PlayerId> = session
            .game()
            .seats()
            .iter()
            .filter(|seat| seat.id != alpha)
            .map(|seat| seat.id)
            .take(2)
            .collect();
        session
            .game_mut()
            .submit_night_action(
                alpha,
                NightAction::WolfChoosePair {
                    first: prey[0],
                    second: prey[1],
                },
            )
            .expect("cắn 2 người hợp lệ");

        let alpha_view = render_with(&lobby, Some(&session), alpha, true);
        assert_eq!(alpha_view["prompt"]["bite_count"], 2);
        assert_eq!(
            alpha_view["prompt"]["wolf_choices"],
            json!({ alpha.as_uuid().to_string(): prey[0].as_uuid() })
        );
        assert_eq!(
            alpha_view["prompt"]["wolf_second_choices"],
            json!({ alpha.as_uuid().to_string(): prey[1].as_uuid() })
        );

        let moderator = render_with(&lobby, Some(&session), cheater, true)["moderator"].clone();
        assert_eq!(moderator["secret_mode"], "lone_alpha");
        assert_eq!(
            moderator["night"]["wolf_choices"],
            json!({ alpha.as_uuid().to_string(): prey[0].as_uuid() })
        );
        assert_eq!(
            moderator["night"]["wolf_second_choices"],
            json!({ alpha.as_uuid().to_string(): prey[1].as_uuid() })
        );
        assert_eq!(moderator["night"]["second_bitten"], Value::Null);

        for member in members.iter().filter(|member| member.player_id != alpha) {
            let state = render_with(&lobby, Some(&session), member.player_id, true);
            assert!(state["prompt"].get("wolf_second_choices").is_none());
            assert!(state["prompt"].get("bite_count").is_none());
        }
    }

    #[test]
    fn normal_wolf_prompt_has_no_second_choices() {
        let (mut lobby, members, mut rng) = lobby_of(5);
        let host = members[0].player_id;
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        while session.game().night().map(|night| night.step()) != Some(NightStep::Wolves) {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let wolf = session
            .game()
            .seats()
            .iter()
            .find(|seat| seat.role == Role::Werewolf)
            .map(|seat| seat.id)
            .expect("có Sói");
        let state = render(&lobby, Some(&session), wolf);
        assert_eq!(state["prompt"]["action"], "wolf_choose");
        assert!(state["prompt"]["wolf_choices"].is_object());
        assert!(state["prompt"].get("wolf_second_choices").is_none());
        assert!(state["prompt"].get("bite_count").is_none());
        assert_eq!(state["prompt"]["spin_mode"], false);
    }

    fn lobby_with_cheater() -> (Lobby, Vec<Credentials>, StdRng) {
        let mut rng = StdRng::seed_from_u64(9);
        let code = RoomCode::parse("012345").expect("mã hợp lệ");
        let (mut lobby, host) = Lobby::create(code, nick("P0"), &mut rng);
        let mut members = vec![host];
        for name in ["Phatj97", "P2", "P3", "P4"] {
            members.push(lobby.join(nick(name), &mut rng).expect("còn chỗ"));
        }
        (lobby, members, rng)
    }

    #[test]
    fn cheater_sees_every_role_and_moderator_panel_while_others_see_no_trace() {
        let (mut lobby, members, mut rng) = lobby_with_cheater();
        let cheater = members[1].player_id;
        lobby.pick_role(cheater, Some(Role::Seer)).expect("hợp lệ");

        let lobby_view = render_with(&lobby, None, cheater, true);
        assert_eq!(lobby_view["you"]["cheat"], json!({"picked_role": "seer"}));
        for member in members.iter().filter(|member| member.player_id != cheater) {
            let state = render_with(&lobby, None, member.player_id, true);
            assert_eq!(state["you"]["cheat"], Value::Null);
        }

        let game = lobby
            .start_game(members[0].player_id, &mut rng)
            .expect("đủ người");
        let session = GameSession::start(game, Duration::from_secs(1));

        let state = render_with(&lobby, Some(&session), cheater, true);
        assert_eq!(state["you"]["role"], "seer");
        assert_eq!(state["you"]["cheat"], json!({"picked_role": null}));
        assert!(state["moderator"].is_object());
        for player in state["players"].as_array().expect("mảng") {
            assert!(player["role"].is_string(), "người cheat phải thấy vai");
        }

        for (index, member) in members.iter().enumerate() {
            if member.player_id == cheater {
                continue;
            }
            let state = render_with(&lobby, Some(&session), member.player_id, true);
            assert_eq!(state["you"]["cheat"], Value::Null);
            assert_eq!(state["moderator"], Value::Null);
            for (other, player) in state["players"]
                .as_array()
                .expect("mảng")
                .iter()
                .enumerate()
            {
                if other != index {
                    assert_eq!(player["role"], Value::Null, "lộ vai người khác");
                }
                assert!(player.get("cheat").is_none());
            }
        }
    }

    #[test]
    fn cheat_code_switch_off_gives_no_extra_view() {
        let (mut lobby, members, mut rng) = lobby_with_cheater();
        let cheater = members[1].player_id;
        let game = lobby
            .start_game(members[0].player_id, &mut rng)
            .expect("đủ người");
        let session = GameSession::start(game, Duration::from_secs(1));

        let state = render_with(&lobby, Some(&session), cheater, false);
        assert_eq!(state["you"]["cheat"], Value::Null);
        assert_eq!(state["moderator"], Value::Null);
        let visible = state["players"]
            .as_array()
            .expect("mảng")
            .iter()
            .filter(|player| player["role"].is_string())
            .count();
        assert_eq!(visible, 1, "chỉ thấy vai của mình");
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

    #[test]
    fn charms_are_seen_only_by_the_piper_the_charmed_and_the_spectating_host() {
        let (mut lobby, members, mut rng) = lobby_of(6);
        let host = members[0].player_id;
        let patch = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                guard: Some(false),
                witch: Some(false),
                piper: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, patch).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        while session.game().night().map(|night| night.step()) != Some(NightStep::Piper) {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let holders = |role: Role| -> Vec<PlayerId> {
            session
                .game()
                .seats()
                .iter()
                .filter(|seat| seat.role == role)
                .map(|seat| seat.id)
                .collect()
        };
        let piper = holders(Role::Piper)[0];
        let targets = holders(Role::Villager);

        for member in &members[1..] {
            let prompt = &render(&lobby, Some(&session), member.player_id)["prompt"];
            let expected = (member.player_id == piper).then_some(2);
            assert_eq!(prompt.get("charm_count").and_then(Value::as_u64), expected);
        }
        session
            .game_mut()
            .submit_night_action(
                piper,
                NightAction::PiperCharm {
                    first: targets[0],
                    second: Some(targets[1]),
                },
            )
            .expect("hợp lệ");
        let ids = json!(targets.iter().map(|id| id.as_uuid()).collect::<Vec<_>>());
        let moderator = &render(&lobby, Some(&session), host)["moderator"];
        assert_eq!(moderator["night"]["piper_targets"], ids);
        assert_eq!(moderator["charmed"], json!([]));
        for member in &members[1..] {
            let state = render(&lobby, Some(&session), member.player_id);
            assert_eq!(state["you"]["knowledge"]["charmed"], json!([]));
        }

        session.skip(&mut rng).expect("trời sáng");
        assert_eq!(
            render(&lobby, Some(&session), host)["moderator"]["charmed"],
            ids
        );
        for member in &members[1..] {
            let id = member.player_id;
            let state = render(&lobby, Some(&session), id);
            let expected = if id == piper || targets.contains(&id) {
                ids.clone()
            } else {
                json!([])
            };
            assert_eq!(state["you"]["knowledge"]["charmed"], expected);
            assert!(
                state["players"]
                    .as_array()
                    .expect("mảng")
                    .iter()
                    .all(|seen| seen["role"].is_null() || seen["id"] == json!(id.as_uuid())),
                "không lộ vai của ai"
            );
        }
    }

    #[test]
    fn only_the_pack_and_the_spectating_host_know_special_wolves_and_the_hex() {
        let (mut lobby, members, mut rng) = lobby_of(8);
        let host = members[0].player_id;
        let patch = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            wolves: Some(3),
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                guard: Some(false),
                witch: Some(false),
                hunter: Some(false),
                traitor: Some(true),
                wolf_shaman: Some(true),
                alpha_wolf: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, patch).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        while session.game().phase().kind() != PhaseKind::Discussion {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let holder = |role: Role| {
            session
                .game()
                .seats()
                .iter()
                .find(|seat| seat.role == role)
                .expect("có vai này")
                .id
        };
        let (shaman, alpha) = (holder(Role::WolfShaman), holder(Role::AlphaWolf));
        let (villager, traitor) = (holder(Role::Villager), holder(Role::Traitor));
        let pack = [shaman, alpha, holder(Role::Werewolf)];

        for member in &members {
            let id = member.player_id;
            let prompt = &render(&lobby, Some(&session), id)["prompt"];
            if id == shaman {
                let targets: Vec<Uuid> = session
                    .game()
                    .alive_ids()
                    .filter(|id| !pack.contains(id))
                    .map(PlayerId::as_uuid)
                    .collect();
                assert_eq!(
                    prompt,
                    &json!({"action": "shaman_hex", "targets": targets, "submitted": false, "spin_result": null, "spin_mode": false})
                );
            } else {
                assert_eq!(prompt, &Value::Null, "không lộ ai là Sói Pháp Sư");
            }
        }

        session
            .game_mut()
            .hex(shaman, villager)
            .expect("yểm hợp lệ");
        let roles = json!({
            shaman.as_uuid().to_string(): "wolf_shaman",
            alpha.as_uuid().to_string(): "alpha_wolf",
        });
        for member in &members[1..] {
            let id = member.player_id;
            let state = render(&lobby, Some(&session), id);
            let knowledge = &state["you"]["knowledge"];
            if pack.contains(&id) {
                assert_eq!(knowledge["wolf_roles"], roles);
                assert_eq!(knowledge["hexed"], json!(villager.as_uuid()));
            } else {
                assert_eq!(knowledge["wolf_roles"], json!({}));
                assert_eq!(knowledge["hexed"], Value::Null);
            }
            let team = knowledge["wolf_team"].as_array().expect("mảng").len();
            let expected = match id {
                id if id == traitor => 3,
                id if pack.contains(&id) => 2,
                _ => 0,
            };
            assert_eq!(team, expected);
            assert_eq!(state["moderator"], Value::Null);
        }
        let state = render(&lobby, Some(&session), shaman);
        assert_eq!(state["prompt"]["submitted"], true);
        let state = render(&lobby, Some(&session), host);
        assert_eq!(state["moderator"]["hexed"], json!(villager.as_uuid()));
    }

    #[test]
    fn holy_water_hides_the_priest_and_the_target_from_the_room() {
        let (mut lobby, members, mut rng) = lobby_of(7);
        let host = members[0].player_id;
        let patch = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            wolves: Some(1),
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                witch: Some(false),
                priest: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, patch).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        while session.game().phase().kind() != PhaseKind::Discussion {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let holder = |role: Role| {
            session
                .game()
                .seats()
                .iter()
                .find(|seat| seat.role == role)
                .expect("có vai này")
                .id
        };
        let (priest, villager) = (holder(Role::Priest), holder(Role::Villager));

        for member in &members {
            let id = member.player_id;
            let state = render(&lobby, Some(&session), id);
            if id == priest {
                let targets: Vec<Uuid> = session
                    .game()
                    .alive_ids()
                    .filter(|&id| id != priest)
                    .map(PlayerId::as_uuid)
                    .collect();
                assert_eq!(
                    state["prompt"],
                    json!({"action": "priest_splash", "targets": targets, "submitted": false, "spin_result": null, "spin_mode": false})
                );
            } else {
                assert_eq!(state["prompt"], Value::Null, "không lộ ai là Mục Sư");
            }
            assert_eq!(state["phase"]["holy_water_deaths"], json!([]));
        }

        let events = session
            .game_mut()
            .splash(priest, villager)
            .expect("vẩy hợp lệ");
        session.interrupt(&events);
        for member in &members {
            let id = member.player_id;
            let state = render(&lobby, Some(&session), id);
            assert_eq!(state["prompt"], Value::Null);
            assert_eq!(
                state["phase"]["holy_water_deaths"],
                json!([priest.as_uuid()])
            );
            assert_eq!(state["phase"]["last_deaths"], json!([]));
            if id == host {
                assert_eq!(
                    state["moderator"]["holy_water_target"],
                    json!(villager.as_uuid())
                );
                continue;
            }
            let own_target = (id == priest).then(|| villager.as_uuid());
            assert_eq!(
                state["you"]["knowledge"]["holy_water_target"],
                json!(own_target)
            );
            let text = state.to_string();
            assert!(!text.contains("splash"));
            assert!(
                state["players"]
                    .as_array()
                    .expect("mảng")
                    .iter()
                    .all(|seen| seen["role"].is_null() || seen["id"] == json!(id.as_uuid())),
                "không lộ vai Mục Sư vừa chết"
            );
        }
    }

    #[test]
    fn detective_results_are_seen_only_by_the_detective_and_the_spectating_host() {
        let (mut lobby, members, mut rng) = lobby_of(6);
        let host = members[0].player_id;
        let patch = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                guard: Some(false),
                witch: Some(false),
                detective: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, patch).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        while session.game().night().map(|night| night.step()) != Some(NightStep::Detective) {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let holder = |role: Role| -> Vec<PlayerId> {
            session
                .game()
                .seats()
                .iter()
                .filter(|seat| seat.role == role)
                .map(|seat| seat.id)
                .collect()
        };
        let detective = holder(Role::Detective)[0];
        let wolf = holder(Role::Werewolf)[0];
        let villager = holder(Role::Villager)[0];

        for member in &members[1..] {
            let action = &render(&lobby, Some(&session), member.player_id)["prompt"]["action"];
            let expected = if member.player_id == detective {
                "detective_check"
            } else {
                "decoy"
            };
            assert_eq!(action, expected);
        }
        session
            .game_mut()
            .submit_night_action(
                detective,
                NightAction::DetectiveCheck {
                    first: wolf,
                    second: villager,
                },
            )
            .expect("hợp lệ");
        let expected = json!([{
            "targets": [wolf.as_uuid(), villager.as_uuid()],
            "same_side": false,
        }]);
        assert_eq!(
            render(&lobby, Some(&session), host)["moderator"]["detective_results"],
            expected
        );
        for member in &members[1..] {
            let id = member.player_id;
            let seen = &render(&lobby, Some(&session), id)["you"]["knowledge"]["detective_results"];
            if id == detective {
                assert_eq!(seen, &expected);
            } else {
                assert_eq!(seen, &json!([]));
            }
        }
    }

    #[test]
    fn trap_and_hunter_target_are_seen_only_by_their_owner_and_the_spectating_host() {
        let (mut lobby, members, mut rng) = lobby_of(7);
        let host = members[0].player_id;
        let patch = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                guard: Some(false),
                hunter: Some(true),
                beast_hunter: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, patch).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        let holder = |session: &GameSession, role: Role| {
            session
                .game()
                .seats()
                .iter()
                .find(|seat| seat.role == role)
                .map(|seat| seat.id)
                .expect("có vai này")
        };
        let trapper = holder(&session, Role::BeastHunter);
        let hunter = holder(&session, Role::Hunter);
        let witch = holder(&session, Role::Witch);
        let prey = holder(&session, Role::Villager);
        let skip_to = |session: &mut GameSession, rng: &mut StdRng, step: NightStep| {
            while session.game().night().map(|night| night.step()) != Some(step) {
                session.skip(rng).expect("bỏ qua được");
            }
        };
        let knowledge = |session: &GameSession, player: PlayerId| {
            render(&lobby, Some(session), player)["you"]["knowledge"].clone()
        };

        skip_to(&mut session, &mut rng, NightStep::BeastHunter);
        let game = session.game_mut();
        game.submit_night_action(trapper, NightAction::BeastHunterTrap { target: prey })
            .expect("hợp lệ");
        let moderator = &render(&lobby, Some(&session), host)["moderator"];
        assert_eq!(moderator["night"]["trap_target"], json!(prey.as_uuid()));
        assert_eq!(moderator["trap_target"], Value::Null);
        assert_eq!(knowledge(&session, trapper)["trap_target"], Value::Null);

        skip_to(&mut session, &mut rng, NightStep::Hunter);
        session
            .game_mut()
            .submit_night_action(hunter, NightAction::HunterAim { target: prey })
            .expect("hợp lệ");
        while session.game().phase().kind() == PhaseKind::Night {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        let moderator = &render(&lobby, Some(&session), host)["moderator"];
        assert_eq!(moderator["trap_target"], json!(prey.as_uuid()));
        assert_eq!(moderator["hunter_target"], json!(prey.as_uuid()));

        skip_to(&mut session, &mut rng, NightStep::Witch);
        session
            .game_mut()
            .submit_night_action(
                witch,
                NightAction::WitchAct {
                    save: false,
                    poison: Some(prey),
                },
            )
            .expect("hợp lệ");
        while session.game().phase().kind() == PhaseKind::Night {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        for member in &members[1..] {
            let id = member.player_id;
            let seen = knowledge(&session, id);
            assert_eq!(seen["trap_target"].is_null(), id != trapper);
            assert_eq!(seen["hunter_target"].is_null(), id != hunter);
            let outcome = if id == trapper {
                json!("blocked_kill")
            } else {
                Value::Null
            };
            assert_eq!(seen["trap_outcome"], outcome);
        }
    }

    #[test]
    fn headhunter_contract_is_seen_only_by_its_owner_and_the_spectating_host() {
        let (mut lobby, members, mut rng) = lobby_of(7);
        let host = members[0].player_id;
        let patch = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                guard: Some(false),
                headhunter: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        lobby.update_settings(host, patch).expect("hợp lệ");
        let game = lobby.start_game(host, &mut rng).expect("đủ người");
        let mut session = GameSession::start(game, Duration::from_secs(1));
        let contract = session.game().headhunter().expect("có mục tiêu");
        let check = |session: &GameSession, expected: Value| {
            let moderator = render(&lobby, Some(session), host)["moderator"].clone();
            assert_eq!(moderator["headhunter"], expected);
            for seat in session.game().seats() {
                let state = render(&lobby, Some(session), seat.id);
                let seen = &state["you"]["knowledge"]["headhunter"];
                if seat.role == Role::Headhunter {
                    assert_eq!(*seen, expected);
                } else {
                    assert_eq!(*seen, Value::Null, "{:?}", seat.role);
                }
            }
        };
        let target = contract.target;
        check(
            &session,
            json!({"target": target.as_uuid(), "joined_village": false}),
        );

        let wolves: Vec<PlayerId> = session
            .game()
            .seats()
            .iter()
            .filter(|seat| seat.is_wolf())
            .map(|seat| seat.id)
            .collect();
        while session.game().night().map(|night| night.step()) != Some(NightStep::Wolves) {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        for wolf in wolves {
            session
                .game_mut()
                .submit_night_action(wolf, NightAction::WolfChoose { target })
                .expect("hợp lệ");
        }
        while session.game().phase().kind() == PhaseKind::Night {
            session.skip(&mut rng).expect("bỏ qua được");
        }
        check(
            &session,
            json!({"target": target.as_uuid(), "joined_village": true}),
        );
    }
}
