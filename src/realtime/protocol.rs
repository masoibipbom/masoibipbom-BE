use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::{
    game::{
        night::{CHARMS_PER_NIGHT, DETECTIVE_TARGETS, NightAction},
        player::PlayerId,
        role::{Role, RoleTogglesPatch},
        settings::{ModeratorMode, RolesPatch, SettingsPatch},
        state::LONE_ALPHA_BITES,
    },
    secret::SecretPoolPatch,
};

use super::{
    chat::ChatPhrase,
    film::FilmView,
    game::Cutscene,
    view::{RoleView, StateView},
};

pub const PROTOCOL_VERSION: u64 = 1;
pub const MAX_TEXT_BYTES: usize = 4 * 1024;
pub const MAX_REQ_ID_CHARS: usize = 32;
pub const MOD_EXTEND_SECS: std::ops::RangeInclusive<u16> = 1..=300;
const INTERNAL_ERROR_FALLBACK: &str =
    r#"{"type":"error","data":{"code":"internal_error","message":"đã xảy ra lỗi nội bộ"}}"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientCommand {
    Auth {
        token: String,
        protocol_version: u64,
    },
    Ping,
    Room(RoomAction),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoomAction {
    Leave,
    UpdateSettings(SettingsPatch),
    Kick(PlayerId),
    TransferHost(PlayerId),
    StartGame,
    ReturnToLobby,
    Ready,
    Night(NightAction),
    Vote(Option<PlayerId>),
    Hex(PlayerId),
    Splash(PlayerId),
    ModSkip,
    ModExtend(u16),
    ModPause,
    ModResume,
    EndGame,
    VoteResume,
    Chat(ChatPhrase),
    PickRole(Option<Role>),
    Spin,
}

impl RoomAction {
    pub fn map_players(self, map: impl Fn(PlayerId) -> PlayerId) -> Self {
        match self {
            Self::Kick(target) => Self::Kick(map(target)),
            Self::TransferHost(target) => Self::TransferHost(map(target)),
            Self::Night(action) => Self::Night(action.map_players(map)),
            Self::Vote(target) => Self::Vote(target.map(map)),
            Self::Hex(target) => Self::Hex(map(target)),
            Self::Splash(target) => Self::Splash(map(target)),
            Self::Leave
            | Self::UpdateSettings(_)
            | Self::StartGame
            | Self::ReturnToLobby
            | Self::Ready
            | Self::ModSkip
            | Self::ModExtend(_)
            | Self::ModPause
            | Self::ModResume
            | Self::EndGame
            | Self::VoteResume
            | Self::Chat(_)
            | Self::PickRole(_)
            | Self::Spin => self,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientRequest {
    pub req_id: Option<String>,
    pub command: ClientCommand,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub req_id: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    BadMessage,
    NotAuthenticated,
    NotHost,
    InvalidPhase,
    NotYourTurn,
    InvalidTarget,
    AlreadySubmitted,
    InvalidSettings,
    NotEnoughPlayers,
    GamePaused,
    RateLimited,
    InternalError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseReason {
    AuthFailed,
    Kicked,
    SessionReplaced,
    RoomClosed,
    UnsupportedProtocolVersion,
    Left,
    HeartbeatTimeout,
    Overloaded,
}

impl CloseReason {
    pub fn code(self) -> u16 {
        match self {
            Self::AuthFailed => 4001,
            Self::Kicked => 4002,
            Self::SessionReplaced => 4003,
            Self::RoomClosed => 4004,
            Self::UnsupportedProtocolVersion => 4005,
            Self::Left => 4006,
            Self::HeartbeatTimeout => 1000,
            Self::Overloaded => 1013,
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            Self::AuthFailed => "auth_failed",
            Self::Kicked => "kicked",
            Self::SessionReplaced => "session_replaced",
            Self::RoomClosed => "room_closed",
            Self::UnsupportedProtocolVersion => "unsupported_protocol_version",
            Self::Left => "left",
            Self::HeartbeatTimeout => "heartbeat_timeout",
            Self::Overloaded => "try_again_later",
        }
    }
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum ServerMessage {
    Welcome {
        protocol_version: u64,
        player_id: Uuid,
    },
    State(Box<StateView>),
    Cutscene {
        id: Cutscene,
    },
    Chat {
        player_id: Uuid,
        phrase: ChatPhrase,
    },
    Film(FilmView),
    Ack {
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        req_id: Option<String>,
    },
    Error {
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        req_id: Option<String>,
        code: ErrorCode,
        message: String,
    },
    Pong,
    Closing {
        code: u16,
        reason: String,
    },
}

impl ServerMessage {
    pub fn closing(reason: CloseReason) -> Self {
        Self::Closing {
            code: reason.code(),
            reason: reason.reason().to_owned(),
        }
    }

    pub fn error(req_id: Option<String>, code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Error {
            req_id,
            code,
            message: message.into(),
        }
    }

    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|error| {
            tracing::error!(%error, "không serialize được message gửi xuống client");
            String::from(INTERNAL_ERROR_FALLBACK)
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    req_id: Option<String>,
    #[serde(default)]
    data: Option<Value>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct AuthData {
    token: String,
    protocol_version: u64,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct TargetPlayerData {
    player_id: Uuid,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct TargetData {
    target: Uuid,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct OptionalTargetData {
    target: Option<Uuid>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct ExtendData {
    seconds: u64,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct PairData {
    a: Uuid,
    b: Uuid,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct TargetsData {
    targets: Vec<Uuid>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(untagged)]
enum WolfChooseData {
    One(TargetData),
    Many(TargetsData),
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct ChatData {
    phrase: ChatPhrase,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct PickRoleData {
    role: Option<RoleView>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(deny_unknown_fields)]
struct WitchData {
    #[serde(default)]
    #[cfg_attr(test, ts(as = "Option<bool>", optional))]
    save: bool,
    #[serde(default)]
    #[cfg_attr(test, ts(optional = nullable))]
    poison: Option<Uuid>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[cfg_attr(test, ts(optional_fields = nullable))]
#[serde(deny_unknown_fields)]
struct SettingsData {
    max_players: Option<u64>,
    moderator_mode: Option<ModeratorModeData>,
    roles: Option<RolesData>,
    wolves: Option<u64>,
    night_step_secs: Option<u64>,
    discussion_secs: Option<u64>,
    vote_secs: Option<u64>,
    reveal_role_on_death: Option<bool>,
    witch_sees_bite_after_save: Option<bool>,
    announce_suspects: Option<bool>,
    secret_mode: Option<bool>,
    secret_pool: Option<SecretPoolData>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[cfg_attr(test, ts(optional_fields = nullable))]
#[serde(deny_unknown_fields)]
struct SecretPoolData {
    shuffle_names: Option<bool>,
    fake_names: Option<bool>,
    spin: Option<bool>,
    lone_alpha: Option<bool>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum ModeratorModeData {
    HostPlays,
    HostSpectates,
    Auto,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(untagged)]
enum RolesData {
    Keyword(RolesKeyword),
    Custom(RoleTogglesData),
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum RolesKeyword {
    Suggested,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize, ts_rs::TS))]
#[cfg_attr(test, ts(optional_fields = nullable))]
#[serde(deny_unknown_fields)]
struct RoleTogglesData {
    seer: Option<bool>,
    guard: Option<bool>,
    witch: Option<bool>,
    hunter: Option<bool>,
    cupid: Option<bool>,
    half_wolf: Option<bool>,
    fool: Option<bool>,
    traitor: Option<bool>,
    bear_tamer: Option<bool>,
    elder: Option<bool>,
    piper: Option<bool>,
    beast_hunter: Option<bool>,
    headhunter: Option<bool>,
    detective: Option<bool>,
    wolf_shaman: Option<bool>,
    alpha_wolf: Option<bool>,
    priest: Option<bool>,
}

pub fn parse(text: &str) -> Result<ClientRequest, Rejected> {
    let envelope: Envelope = serde_json::from_str(text).map_err(|error| Rejected {
        req_id: None,
        message: format!("message không đúng định dạng: {error}"),
    })?;

    if let Some(req_id) = &envelope.req_id
        && req_id.chars().count() > MAX_REQ_ID_CHARS
    {
        return Err(Rejected {
            req_id: None,
            message: format!("req_id tối đa {MAX_REQ_ID_CHARS} ký tự"),
        });
    }

    let req_id = envelope.req_id;
    let reject = |message: String| Rejected {
        req_id: req_id.clone(),
        message,
    };
    let data = envelope.data;

    let command = match envelope.kind.as_str() {
        "auth" => {
            let auth: AuthData = required(data).map_err(&reject)?;
            ClientCommand::Auth {
                token: auth.token,
                protocol_version: auth.protocol_version,
            }
        }
        "ping" => {
            no_data(data).map_err(&reject)?;
            ClientCommand::Ping
        }
        "leave" => {
            no_data(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::Leave)
        }
        "update_settings" => {
            let settings: SettingsData = required(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::UpdateSettings(settings.into()))
        }
        "kick" => {
            let target: TargetPlayerData = required(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::Kick(PlayerId::from_uuid(target.player_id)))
        }
        "transfer_host" => {
            let target: TargetPlayerData = required(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::TransferHost(PlayerId::from_uuid(
                target.player_id,
            )))
        }
        "start_game" => {
            no_data(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::StartGame)
        }
        "return_to_lobby" => {
            no_data(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::ReturnToLobby)
        }
        "ready" => {
            no_data(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::Ready)
        }
        "cupid_pair" => {
            let pair: PairData = required(data).map_err(&reject)?;
            night(NightAction::CupidPair {
                a: PlayerId::from_uuid(pair.a),
                b: PlayerId::from_uuid(pair.b),
            })
        }
        "guard_protect" => {
            let target = target(data).map_err(&reject)?;
            night(NightAction::GuardProtect { target })
        }
        "beast_hunter_trap" => {
            let target = target(data).map_err(&reject)?;
            night(NightAction::BeastHunterTrap { target })
        }
        "hunter_aim" => {
            let target = target(data).map_err(&reject)?;
            night(NightAction::HunterAim { target })
        }
        "wolf_choose" => match required(data).map_err(&reject)? {
            WolfChooseData::One(choice) => night(NightAction::WolfChoose {
                target: PlayerId::from_uuid(choice.target),
            }),
            WolfChooseData::Many(choice) => {
                let [first, second] = choice.targets[..] else {
                    return Err(reject(format!(
                        "`targets` phải có đúng {LONE_ALPHA_BITES} người"
                    )));
                };
                night(NightAction::WolfChoosePair {
                    first: PlayerId::from_uuid(first),
                    second: PlayerId::from_uuid(second),
                })
            }
        },
        "witch_act" => {
            let witch: WitchData = required(data).map_err(&reject)?;
            night(NightAction::WitchAct {
                save: witch.save,
                poison: witch.poison.map(PlayerId::from_uuid),
            })
        }
        "seer_check" => {
            let target = target(data).map_err(&reject)?;
            night(NightAction::SeerCheck { target })
        }
        "detective_check" => {
            let check: TargetsData = required(data).map_err(&reject)?;
            let [first, second] = check.targets[..] else {
                return Err(reject(format!(
                    "`targets` phải có đúng {DETECTIVE_TARGETS} người"
                )));
            };
            night(NightAction::DetectiveCheck {
                first: PlayerId::from_uuid(first),
                second: PlayerId::from_uuid(second),
            })
        }
        "piper_charm" => {
            let charm: TargetsData = required(data).map_err(&reject)?;
            let (first, second) = match charm.targets[..] {
                [first] => (first, None),
                [first, second] => (first, Some(second)),
                _ => {
                    return Err(reject(format!(
                        "`targets` phải có từ 1 tới {CHARMS_PER_NIGHT} người"
                    )));
                }
            };
            night(NightAction::PiperCharm {
                first: PlayerId::from_uuid(first),
                second: second.map(PlayerId::from_uuid),
            })
        }
        "decoy" => {
            let target = target(data).map_err(&reject)?;
            night(NightAction::Decoy { target })
        }
        "shaman_hex" => {
            let target = target(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::Hex(target))
        }
        "priest_splash" => {
            let target = target(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::Splash(target))
        }
        "vote" => {
            let vote: OptionalTargetData = required(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::Vote(vote.target.map(PlayerId::from_uuid)))
        }
        "mod_skip" => no_data_action(data, RoomAction::ModSkip).map_err(&reject)?,
        "mod_extend" => {
            let extend: ExtendData = required(data).map_err(&reject)?;
            let seconds = u16::try_from(extend.seconds)
                .ok()
                .filter(|seconds| MOD_EXTEND_SECS.contains(seconds))
                .ok_or_else(|| {
                    reject(format!(
                        "`seconds` phải trong khoảng {}..={}",
                        MOD_EXTEND_SECS.start(),
                        MOD_EXTEND_SECS.end()
                    ))
                })?;
            ClientCommand::Room(RoomAction::ModExtend(seconds))
        }
        "mod_pause" => no_data_action(data, RoomAction::ModPause).map_err(&reject)?,
        "mod_resume" => no_data_action(data, RoomAction::ModResume).map_err(&reject)?,
        "end_game" => no_data_action(data, RoomAction::EndGame).map_err(&reject)?,
        "vote_resume" => no_data_action(data, RoomAction::VoteResume).map_err(&reject)?,
        "spin" => no_data_action(data, RoomAction::Spin).map_err(&reject)?,
        "chat" => {
            let chat: ChatData = required(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::Chat(chat.phrase))
        }
        "pick_role" => {
            let pick: PickRoleData = required(data).map_err(&reject)?;
            ClientCommand::Room(RoomAction::PickRole(pick.role.map(Role::from)))
        }
        other => return Err(reject(format!("không hỗ trợ lệnh `{other}`"))),
    };

    Ok(ClientRequest { req_id, command })
}

fn required<T: DeserializeOwned>(data: Option<Value>) -> Result<T, String> {
    let data = data.ok_or_else(|| String::from("lệnh này cần `data`"))?;
    serde_json::from_value(data).map_err(|error| format!("`data` không hợp lệ: {error}"))
}

fn target(data: Option<Value>) -> Result<PlayerId, String> {
    let data: TargetData = required(data)?;
    Ok(PlayerId::from_uuid(data.target))
}

fn night(action: NightAction) -> ClientCommand {
    ClientCommand::Room(RoomAction::Night(action))
}

fn no_data_action(data: Option<Value>, action: RoomAction) -> Result<ClientCommand, String> {
    no_data(data)?;
    Ok(ClientCommand::Room(action))
}

fn no_data(data: Option<Value>) -> Result<(), String> {
    match data {
        None | Some(Value::Null) => Ok(()),
        Some(Value::Object(fields)) if fields.is_empty() => Ok(()),
        Some(_) => Err(String::from("lệnh này không nhận `data`")),
    }
}

impl From<SettingsData> for SettingsPatch {
    fn from(data: SettingsData) -> Self {
        Self {
            max_players: data.max_players.map(saturate_u8),
            moderator_mode: data.moderator_mode.map(|mode| match mode {
                ModeratorModeData::HostPlays => ModeratorMode::HostPlays,
                ModeratorModeData::HostSpectates => ModeratorMode::HostSpectates,
                ModeratorModeData::Auto => ModeratorMode::Auto,
            }),
            roles: data.roles.map(|roles| match roles {
                RolesData::Keyword(RolesKeyword::Suggested) => RolesPatch::Suggested,
                RolesData::Custom(toggles) => RolesPatch::Custom(RoleTogglesPatch {
                    seer: toggles.seer,
                    guard: toggles.guard,
                    witch: toggles.witch,
                    hunter: toggles.hunter,
                    cupid: toggles.cupid,
                    half_wolf: toggles.half_wolf,
                    fool: toggles.fool,
                    traitor: toggles.traitor,
                    bear_tamer: toggles.bear_tamer,
                    elder: toggles.elder,
                    piper: toggles.piper,
                    beast_hunter: toggles.beast_hunter,
                    headhunter: toggles.headhunter,
                    detective: toggles.detective,
                    wolf_shaman: toggles.wolf_shaman,
                    alpha_wolf: toggles.alpha_wolf,
                    priest: toggles.priest,
                }),
            }),
            wolves: data.wolves.map(saturate_u8),
            night_step_secs: data.night_step_secs.map(saturate_u16),
            discussion_secs: data.discussion_secs.map(saturate_u16),
            vote_secs: data.vote_secs.map(saturate_u16),
            reveal_role_on_death: data.reveal_role_on_death,
            witch_sees_bite_after_save: data.witch_sees_bite_after_save,
            announce_suspects: data.announce_suspects,
            secret_mode: data.secret_mode,
            secret_pool: data.secret_pool.map(|pool| SecretPoolPatch {
                shuffle_names: pool.shuffle_names,
                fake_names: pool.fake_names,
                spin: pool.spin,
                lone_alpha: pool.lone_alpha,
            }),
        }
    }
}

fn saturate_u8(value: u64) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

fn saturate_u16(value: u64) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[derive(Serialize, ts_rs::TS)]
    #[ts(export)]
    #[serde(tag = "type", content = "data", rename_all = "snake_case")]
    enum ClientMessage {
        Auth(AuthData),
        Ping,
        Leave,
        UpdateSettings(SettingsData),
        Kick(TargetPlayerData),
        TransferHost(TargetPlayerData),
        StartGame,
        ReturnToLobby,
        Ready,
        CupidPair(PairData),
        GuardProtect(TargetData),
        BeastHunterTrap(TargetData),
        HunterAim(TargetData),
        WolfChoose(WolfChooseData),
        WitchAct(WitchData),
        SeerCheck(TargetData),
        DetectiveCheck(TargetsData),
        PiperCharm(TargetsData),
        Decoy(TargetData),
        ShamanHex(TargetData),
        PriestSplash(TargetData),
        Vote(OptionalTargetData),
        ModSkip,
        ModExtend(ExtendData),
        ModPause,
        ModResume,
        EndGame,
        VoteResume,
        Chat(ChatData),
        PickRole(PickRoleData),
        Spin,
    }

    fn parse_value(value: Value) -> Result<ClientRequest, Rejected> {
        parse(&value.to_string())
    }

    #[test]
    fn every_client_message_binding_parses_to_its_command() {
        let a = Uuid::now_v7();
        let b = Uuid::now_v7();
        let id = PlayerId::from_uuid;
        let room = ClientCommand::Room;
        let night = |action| ClientCommand::Room(RoomAction::Night(action));
        let cases = [
            (
                ClientMessage::Auth(AuthData {
                    token: String::from("t"),
                    protocol_version: PROTOCOL_VERSION,
                }),
                ClientCommand::Auth {
                    token: String::from("t"),
                    protocol_version: PROTOCOL_VERSION,
                },
            ),
            (ClientMessage::Ping, ClientCommand::Ping),
            (ClientMessage::Leave, room(RoomAction::Leave)),
            (
                ClientMessage::UpdateSettings(SettingsData {
                    max_players: Some(9),
                    moderator_mode: Some(ModeratorModeData::HostPlays),
                    roles: Some(RolesData::Custom(RoleTogglesData {
                        seer: Some(true),
                        guard: None,
                        witch: Some(false),
                        hunter: None,
                        cupid: None,
                        half_wolf: None,
                        fool: Some(true),
                        traitor: Some(true),
                        bear_tamer: Some(false),
                        elder: None,
                        piper: Some(true),
                        beast_hunter: Some(true),
                        headhunter: Some(true),
                        detective: Some(true),
                        wolf_shaman: Some(true),
                        alpha_wolf: None,
                        priest: Some(true),
                    })),
                    wolves: Some(2),
                    night_step_secs: Some(20),
                    discussion_secs: None,
                    vote_secs: Some(40),
                    reveal_role_on_death: Some(true),
                    witch_sees_bite_after_save: None,
                    announce_suspects: Some(false),
                    secret_mode: Some(true),
                    secret_pool: Some(SecretPoolData {
                        shuffle_names: None,
                        fake_names: Some(false),
                        spin: Some(true),
                        lone_alpha: Some(false),
                    }),
                }),
                room(RoomAction::UpdateSettings(SettingsPatch {
                    max_players: Some(9),
                    moderator_mode: Some(ModeratorMode::HostPlays),
                    roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                        seer: Some(true),
                        guard: None,
                        witch: Some(false),
                        hunter: None,
                        cupid: None,
                        half_wolf: None,
                        fool: Some(true),
                        traitor: Some(true),
                        bear_tamer: Some(false),
                        elder: None,
                        piper: Some(true),
                        beast_hunter: Some(true),
                        headhunter: Some(true),
                        detective: Some(true),
                        wolf_shaman: Some(true),
                        alpha_wolf: None,
                        priest: Some(true),
                    })),
                    wolves: Some(2),
                    night_step_secs: Some(20),
                    discussion_secs: None,
                    vote_secs: Some(40),
                    reveal_role_on_death: Some(true),
                    witch_sees_bite_after_save: None,
                    announce_suspects: Some(false),
                    secret_mode: Some(true),
                    secret_pool: Some(SecretPoolPatch {
                        shuffle_names: None,
                        fake_names: Some(false),
                        spin: Some(true),
                        lone_alpha: Some(false),
                    }),
                })),
            ),
            (
                ClientMessage::UpdateSettings(SettingsData {
                    max_players: None,
                    moderator_mode: None,
                    roles: Some(RolesData::Keyword(RolesKeyword::Suggested)),
                    wolves: None,
                    night_step_secs: None,
                    discussion_secs: None,
                    vote_secs: None,
                    reveal_role_on_death: None,
                    witch_sees_bite_after_save: None,
                    announce_suspects: None,
                    secret_mode: None,
                    secret_pool: None,
                }),
                room(RoomAction::UpdateSettings(SettingsPatch {
                    roles: Some(RolesPatch::Suggested),
                    ..SettingsPatch::default()
                })),
            ),
            (
                ClientMessage::Kick(TargetPlayerData { player_id: a }),
                room(RoomAction::Kick(id(a))),
            ),
            (
                ClientMessage::TransferHost(TargetPlayerData { player_id: a }),
                room(RoomAction::TransferHost(id(a))),
            ),
            (ClientMessage::StartGame, room(RoomAction::StartGame)),
            (
                ClientMessage::ReturnToLobby,
                room(RoomAction::ReturnToLobby),
            ),
            (ClientMessage::Ready, room(RoomAction::Ready)),
            (
                ClientMessage::CupidPair(PairData { a, b }),
                night(NightAction::CupidPair { a: id(a), b: id(b) }),
            ),
            (
                ClientMessage::GuardProtect(TargetData { target: a }),
                night(NightAction::GuardProtect { target: id(a) }),
            ),
            (
                ClientMessage::BeastHunterTrap(TargetData { target: a }),
                night(NightAction::BeastHunterTrap { target: id(a) }),
            ),
            (
                ClientMessage::HunterAim(TargetData { target: a }),
                night(NightAction::HunterAim { target: id(a) }),
            ),
            (
                ClientMessage::WolfChoose(WolfChooseData::One(TargetData { target: a })),
                night(NightAction::WolfChoose { target: id(a) }),
            ),
            (
                ClientMessage::WolfChoose(WolfChooseData::Many(TargetsData {
                    targets: vec![a, b],
                })),
                night(NightAction::WolfChoosePair {
                    first: id(a),
                    second: id(b),
                }),
            ),
            (
                ClientMessage::WitchAct(WitchData {
                    save: true,
                    poison: Some(b),
                }),
                night(NightAction::WitchAct {
                    save: true,
                    poison: Some(id(b)),
                }),
            ),
            (
                ClientMessage::SeerCheck(TargetData { target: a }),
                night(NightAction::SeerCheck { target: id(a) }),
            ),
            (
                ClientMessage::DetectiveCheck(TargetsData {
                    targets: vec![a, b],
                }),
                night(NightAction::DetectiveCheck {
                    first: id(a),
                    second: id(b),
                }),
            ),
            (
                ClientMessage::PiperCharm(TargetsData {
                    targets: vec![a, b],
                }),
                night(NightAction::PiperCharm {
                    first: id(a),
                    second: Some(id(b)),
                }),
            ),
            (
                ClientMessage::PiperCharm(TargetsData { targets: vec![a] }),
                night(NightAction::PiperCharm {
                    first: id(a),
                    second: None,
                }),
            ),
            (
                ClientMessage::Decoy(TargetData { target: a }),
                night(NightAction::Decoy { target: id(a) }),
            ),
            (
                ClientMessage::ShamanHex(TargetData { target: a }),
                room(RoomAction::Hex(id(a))),
            ),
            (
                ClientMessage::PriestSplash(TargetData { target: a }),
                room(RoomAction::Splash(id(a))),
            ),
            (
                ClientMessage::Vote(OptionalTargetData { target: Some(a) }),
                room(RoomAction::Vote(Some(id(a)))),
            ),
            (
                ClientMessage::Vote(OptionalTargetData { target: None }),
                room(RoomAction::Vote(None)),
            ),
            (ClientMessage::ModSkip, room(RoomAction::ModSkip)),
            (
                ClientMessage::ModExtend(ExtendData { seconds: 60 }),
                room(RoomAction::ModExtend(60)),
            ),
            (ClientMessage::ModPause, room(RoomAction::ModPause)),
            (ClientMessage::ModResume, room(RoomAction::ModResume)),
            (ClientMessage::EndGame, room(RoomAction::EndGame)),
            (ClientMessage::VoteResume, room(RoomAction::VoteResume)),
            (ClientMessage::Spin, room(RoomAction::Spin)),
            (
                ClientMessage::Chat(ChatData {
                    phrase: ChatPhrase::TrustMe,
                }),
                room(RoomAction::Chat(ChatPhrase::TrustMe)),
            ),
            (
                ClientMessage::PickRole(PickRoleData {
                    role: Some(RoleView::AlphaWolf),
                }),
                room(RoomAction::PickRole(Some(Role::AlphaWolf))),
            ),
            (
                ClientMessage::PickRole(PickRoleData { role: None }),
                room(RoomAction::PickRole(None)),
            ),
        ];
        for (message, expected) in cases {
            let text = serde_json::to_string(&message).expect("serialize được");
            let request = parse(&text).unwrap_or_else(|rejected| panic!("{text}: {rejected:?}"));
            assert_eq!(request.command, expected, "{text}");
        }
    }

    #[test]
    fn internal_error_fallback_matches_error_code() {
        let fallback: Value = serde_json::from_str(INTERNAL_ERROR_FALLBACK).expect("JSON hợp lệ");
        let message = ServerMessage::error(None, ErrorCode::InternalError, "đã xảy ra lỗi nội bộ");
        assert_eq!(
            serde_json::to_value(&message).expect("serialize được"),
            fallback
        );
    }

    fn settings_patch(data: Value) -> SettingsPatch {
        match parse_value(json!({"type": "update_settings", "data": data})) {
            Ok(ClientRequest {
                command: ClientCommand::Room(RoomAction::UpdateSettings(patch)),
                ..
            }) => patch,
            other => panic!("kết quả không mong đợi: {other:?}"),
        }
    }

    #[test]
    fn parses_auth_with_req_id() {
        let request = parse_value(json!({
            "type": "auth",
            "req_id": "c-1",
            "data": {"token": "abc", "protocol_version": 1}
        }))
        .expect("hợp lệ");
        assert_eq!(request.req_id.as_deref(), Some("c-1"));
        assert_eq!(
            request.command,
            ClientCommand::Auth {
                token: "abc".to_owned(),
                protocol_version: 1
            }
        );
    }

    #[test]
    fn commands_without_parameters_accept_missing_null_or_empty_data() {
        for message in [
            json!({"type": "ping"}),
            json!({"type": "ping", "data": null}),
            json!({"type": "ping", "data": {}}),
        ] {
            assert_eq!(
                parse_value(message).map(|request| request.command),
                Ok(ClientCommand::Ping)
            );
        }
        let rejected = parse_value(json!({"type": "leave", "req_id": "x", "data": {"a": 1}}))
            .expect_err("không nhận data");
        assert_eq!(rejected.req_id.as_deref(), Some("x"));
    }

    #[test]
    fn rejects_malformed_messages() {
        let cases = [
            String::from("không phải json"),
            json!({"data": {}}).to_string(),
            json!({"type": "ping", "extra": 1}).to_string(),
            json!({"type": "fly_away"}).to_string(),
            json!({"type": "mod_extend", "data": {"seconds": 0}}).to_string(),
            json!({"type": "mod_extend", "data": {"seconds": 301}}).to_string(),
            json!({"type": "mod_extend", "data": {"seconds": 70000}}).to_string(),
            json!({"type": "mod_extend"}).to_string(),
            json!({"type": "mod_skip", "data": {"now": true}}).to_string(),
            json!({"type": "vote", "data": {"target": 5}}).to_string(),
            json!({"type": "witch_act", "data": {"save": "có"}}).to_string(),
            json!({"type": "kick", "data": {"player_id": "không-phải-uuid"}}).to_string(),
            json!({"type": "kick"}).to_string(),
            json!({"type": "chat"}).to_string(),
            json!({"type": "chat", "data": {"phrase": "tự gõ"}}).to_string(),
            json!({"type": "chat", "data": {"phrase": "agree", "text": "tự gõ"}}).to_string(),
            json!({"type": "pick_role"}).to_string(),
            json!({"type": "pick_role", "data": {"role": "god"}}).to_string(),
            json!({"type": "ping", "req_id": "x".repeat(MAX_REQ_ID_CHARS + 1)}).to_string(),
        ];
        for text in cases {
            assert!(parse(&text).is_err(), "{text}");
        }
    }

    #[test]
    fn parses_game_commands() {
        let a = Uuid::now_v7();
        let b = Uuid::now_v7();
        let (pa, pb) = (PlayerId::from_uuid(a), PlayerId::from_uuid(b));
        let cases = [
            (json!({"type": "start_game"}), RoomAction::StartGame),
            (
                json!({"type": "return_to_lobby"}),
                RoomAction::ReturnToLobby,
            ),
            (json!({"type": "ready"}), RoomAction::Ready),
            (
                json!({"type": "cupid_pair", "data": {"a": a, "b": b}}),
                RoomAction::Night(NightAction::CupidPair { a: pa, b: pb }),
            ),
            (
                json!({"type": "guard_protect", "data": {"target": a}}),
                RoomAction::Night(NightAction::GuardProtect { target: pa }),
            ),
            (
                json!({"type": "wolf_choose", "data": {"target": a}}),
                RoomAction::Night(NightAction::WolfChoose { target: pa }),
            ),
            (
                json!({"type": "witch_act", "data": {"save": true, "poison": b}}),
                RoomAction::Night(NightAction::WitchAct {
                    save: true,
                    poison: Some(pb),
                }),
            ),
            (
                json!({"type": "witch_act", "data": {}}),
                RoomAction::Night(NightAction::WitchAct {
                    save: false,
                    poison: None,
                }),
            ),
            (
                json!({"type": "seer_check", "data": {"target": a}}),
                RoomAction::Night(NightAction::SeerCheck { target: pa }),
            ),
            (
                json!({"type": "decoy", "data": {"target": a}}),
                RoomAction::Night(NightAction::Decoy { target: pa }),
            ),
            (
                json!({"type": "hunter_aim", "data": {"target": a}}),
                RoomAction::Night(NightAction::HunterAim { target: pa }),
            ),
            (
                json!({"type": "vote", "data": {"target": a}}),
                RoomAction::Vote(Some(pa)),
            ),
            (
                json!({"type": "vote", "data": {"target": null}}),
                RoomAction::Vote(None),
            ),
            (json!({"type": "mod_skip"}), RoomAction::ModSkip),
            (
                json!({"type": "mod_extend", "data": {"seconds": 1}}),
                RoomAction::ModExtend(1),
            ),
            (
                json!({"type": "mod_extend", "data": {"seconds": 300}}),
                RoomAction::ModExtend(300),
            ),
            (json!({"type": "mod_pause"}), RoomAction::ModPause),
            (json!({"type": "mod_resume"}), RoomAction::ModResume),
            (json!({"type": "end_game"}), RoomAction::EndGame),
            (json!({"type": "vote_resume"}), RoomAction::VoteResume),
            (json!({"type": "spin"}), RoomAction::Spin),
        ];
        for (message, expected) in cases {
            assert_eq!(
                parse_value(message.clone()).map(|request| request.command),
                Ok(ClientCommand::Room(expected)),
                "{message}"
            );
        }
    }

    #[test]
    fn keeps_req_id_when_data_is_invalid() {
        let rejected = parse_value(json!({"type": "kick", "req_id": "k-1", "data": {}}))
            .expect_err("thiếu player_id");
        assert_eq!(rejected.req_id.as_deref(), Some("k-1"));
    }

    #[test]
    fn parses_secret_settings_and_rejects_unknown_modes() {
        let patch = settings_patch(json!({"secret_pool": {"shuffle_names": false}}));
        assert_eq!(patch.secret_mode, None);
        assert_eq!(
            patch.secret_pool,
            Some(SecretPoolPatch {
                shuffle_names: Some(false),
                fake_names: None,
                spin: None,
                lone_alpha: None,
            })
        );
        for data in [
            json!({"secret_pool": {"fake_names": true, "x": true}}),
            json!({"shuffle_names": true}),
            json!({"secret_mode": "on"}),
        ] {
            assert!(
                parse_value(json!({"type": "update_settings", "data": data})).is_err(),
                "{data}"
            );
        }
    }

    #[test]
    fn parses_partial_settings() {
        let patch = settings_patch(json!({
            "vote_secs": 45,
            "moderator_mode": "host_spectates",
            "roles": {"cupid": true, "half_wolf": true, "bear_tamer": true, "elder": false}
        }));
        assert_eq!(patch.vote_secs, Some(45));
        assert_eq!(patch.moderator_mode, Some(ModeratorMode::HostSpectates));
        assert_eq!(
            patch.roles,
            Some(RolesPatch::Custom(RoleTogglesPatch {
                cupid: Some(true),
                half_wolf: Some(true),
                bear_tamer: Some(true),
                elder: Some(false),
                ..RoleTogglesPatch::default()
            }))
        );
        assert_eq!(patch.max_players, None);
    }

    #[test]
    fn parses_suggested_roles_keyword() {
        let patch = settings_patch(json!({"roles": "suggested"}));
        assert_eq!(patch.roles, Some(RolesPatch::Suggested));
    }

    #[test]
    fn map_players_rewrites_every_target_and_nothing_else() {
        let [a, b, c] = [
            PlayerId::generate(),
            PlayerId::generate(),
            PlayerId::generate(),
        ];
        let swap = |id| if id == a { c } else { id };
        let cases = [
            (RoomAction::Vote(Some(a)), RoomAction::Vote(Some(c))),
            (RoomAction::Vote(None), RoomAction::Vote(None)),
            (RoomAction::Hex(a), RoomAction::Hex(c)),
            (RoomAction::Splash(a), RoomAction::Splash(c)),
            (RoomAction::Kick(a), RoomAction::Kick(c)),
            (RoomAction::TransferHost(a), RoomAction::TransferHost(c)),
            (
                RoomAction::Night(NightAction::CupidPair { a, b }),
                RoomAction::Night(NightAction::CupidPair { a: c, b }),
            ),
            (
                RoomAction::Night(NightAction::WitchAct {
                    save: true,
                    poison: Some(a),
                }),
                RoomAction::Night(NightAction::WitchAct {
                    save: true,
                    poison: Some(c),
                }),
            ),
            (
                RoomAction::Night(NightAction::PiperCharm {
                    first: b,
                    second: Some(a),
                }),
                RoomAction::Night(NightAction::PiperCharm {
                    first: b,
                    second: Some(c),
                }),
            ),
            (
                RoomAction::Night(NightAction::DetectiveCheck {
                    first: a,
                    second: b,
                }),
                RoomAction::Night(NightAction::DetectiveCheck {
                    first: c,
                    second: b,
                }),
            ),
            (RoomAction::StartGame, RoomAction::StartGame),
        ];
        for (action, expected) in cases {
            assert_eq!(action.map_players(swap), expected);
        }
    }

    #[test]
    fn huge_numbers_saturate_so_domain_reports_range() {
        let patch = settings_patch(json!({"max_players": 300, "discussion_secs": 70000}));
        assert_eq!(patch.max_players, Some(u8::MAX));
        assert_eq!(patch.discussion_secs, Some(u16::MAX));
    }

    #[test]
    fn rejects_read_only_and_unknown_settings() {
        for data in [
            json!({"roles_customized": true}),
            json!({"wolves_customized": true}),
            json!({"wolves": -1}),
            json!({"roles": "random"}),
            json!({"roles": {"wolf": true}}),
            json!({"moderator_mode": "robot"}),
            json!({"max_players": -1}),
        ] {
            assert!(
                parse_value(json!({"type": "update_settings", "data": data.clone()})).is_err(),
                "{data}"
            );
        }
    }

    #[test]
    fn serializes_server_messages() {
        assert_eq!(ServerMessage::Pong.to_text(), r#"{"type":"pong"}"#);
        assert_eq!(
            ServerMessage::closing(CloseReason::Left).to_text(),
            r#"{"type":"closing","data":{"code":4006,"reason":"left"}}"#
        );
        assert_eq!(
            ServerMessage::Ack { req_id: None }.to_text(),
            r#"{"type":"ack","data":{}}"#
        );
        let error: Value = serde_json::from_str(
            &ServerMessage::error(Some("r".to_owned()), ErrorCode::NotHost, "x").to_text(),
        )
        .expect("JSON hợp lệ");
        assert_eq!(
            error,
            json!({"type": "error", "data": {"req_id": "r", "code": "not_host", "message": "x"}})
        );
    }

    #[test]
    fn close_codes_match_protocol() {
        let cases = [
            (CloseReason::AuthFailed, 4001),
            (CloseReason::Kicked, 4002),
            (CloseReason::SessionReplaced, 4003),
            (CloseReason::RoomClosed, 4004),
            (CloseReason::UnsupportedProtocolVersion, 4005),
            (CloseReason::Left, 4006),
        ];
        for (reason, code) in cases {
            assert_eq!(reason.code(), code, "{reason:?}");
        }
    }

    #[test]
    fn piper_charm_takes_one_or_two_targets() {
        let id = Uuid::now_v7();
        for targets in [vec![], vec![id; 3]] {
            let request =
                json!({"type": "piper_charm", "req_id": "r", "data": {"targets": targets}});
            let rejected = parse_value(request).expect_err("sai số người");
            assert_eq!(rejected.req_id.as_deref(), Some("r"));
        }
    }

    #[test]
    fn wolf_choose_takes_one_target_or_exactly_two() {
        let id = Uuid::now_v7();
        for data in [
            json!({"targets": []}),
            json!({"targets": [id]}),
            json!({"targets": [id, id, id]}),
            json!({"target": id, "targets": [id, id]}),
        ] {
            let request = json!({"type": "wolf_choose", "req_id": "r", "data": data});
            let rejected = parse_value(request).expect_err("sai dạng");
            assert_eq!(rejected.req_id.as_deref(), Some("r"));
        }
    }

    #[test]
    fn detective_check_takes_exactly_two_targets() {
        let id = Uuid::now_v7();
        for targets in [vec![], vec![id], vec![id; 3]] {
            let request =
                json!({"type": "detective_check", "req_id": "r", "data": {"targets": targets}});
            let rejected = parse_value(request).expect_err("sai số người");
            assert_eq!(rejected.req_id.as_deref(), Some("r"));
        }
    }
}
