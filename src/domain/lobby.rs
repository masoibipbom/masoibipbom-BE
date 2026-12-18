use std::fmt;

use rand::{CryptoRng, Rng, RngExt};

use super::{
    ValidationError,
    face::{Face, FacePhoto},
    game::{
        GameError,
        player::PlayerId,
        role::Role,
        settings::{RoomSettings, SettingsPatch},
        state::{Game, RolePick},
    },
};

type DealFn<R> = fn(&[PlayerId], &[RolePick], RoomSettings, &mut R) -> Result<Game, GameError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nickname(String);

impl Nickname {
    pub const MAX_CHARS: usize = 10;
    pub const CHEAT_CODE: &str = "j97";

    pub fn parse(raw: &str) -> Result<Self, ValidationError> {
        let nickname = raw.trim();
        if nickname.is_empty() {
            return Err(ValidationError::NicknameEmpty);
        }
        if nickname.chars().count() > Self::MAX_CHARS {
            return Err(ValidationError::NicknameTooLong {
                max: Self::MAX_CHARS,
            });
        }
        Ok(Self(nickname.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn same_as(&self, other: &Self) -> bool {
        self.0.to_lowercase() == other.0.to_lowercase()
    }

    pub fn has_cheat_code(&self) -> bool {
        self.0.to_lowercase().contains(Self::CHEAT_CODE)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoomCode(String);

impl RoomCode {
    pub const LEN: usize = 6;

    pub fn parse(raw: &str) -> Option<Self> {
        (raw.len() == Self::LEN && raw.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| Self(raw.to_owned()))
    }

    pub fn random<R>(rng: &mut R) -> Self
    where
        R: Rng + ?Sized,
    {
        Self(format!("{:06}", rng.random_range(0..1_000_000u32)))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RoomCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PlayerToken(String);

impl PlayerToken {
    pub const BYTES: usize = 32;

    pub fn generate<R>(rng: &mut R) -> Self
    where
        R: CryptoRng + ?Sized,
    {
        let mut bytes = [0u8; Self::BYTES];
        rng.fill_bytes(&mut bytes);
        Self(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PlayerToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlayerToken(***)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomStatus {
    Lobby,
    InGame,
    GameOver,
}

impl RoomStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lobby => "lobby",
            Self::InGame => "in_game",
            Self::GameOver => "game_over",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub id: PlayerId,
    pub nickname: Nickname,
    pub face: Option<Face>,
    token: PlayerToken,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    pub player_id: PlayerId,
    pub token: PlayerToken,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomInfo {
    pub code: RoomCode,
    pub status: RoomStatus,
    pub player_count: u8,
    pub max_players: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LobbyError {
    #[error("phòng đã đủ người")]
    RoomFull,
    #[error("nickname đã có người dùng trong phòng")]
    NicknameTaken,
    #[error("phòng đang chơi, người mới không vào được")]
    GameInProgress,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LobbyActionError {
    #[error("chỉ chủ phòng được làm thao tác này")]
    NotHost,
    #[error("thao tác này không dùng được ở trạng thái hiện tại của phòng")]
    InvalidPhase,
    #[error("người được chọn không hợp lệ")]
    InvalidTarget,
    #[error(transparent)]
    Rules(GameError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveOutcome {
    Left,
    RoomEmpty,
}

#[derive(Debug, Clone)]
pub struct Lobby {
    code: RoomCode,
    members: Vec<Member>,
    host: PlayerId,
    settings: RoomSettings,
    status: RoomStatus,
    face_revisions: u32,
    role_picks: Vec<RolePick>,
}

impl Lobby {
    pub fn create<R>(code: RoomCode, host: Nickname, rng: &mut R) -> (Self, Credentials)
    where
        R: CryptoRng + ?Sized,
    {
        let member = new_member(host, rng);
        let credentials = member.credentials();
        let lobby = Self {
            code,
            host: member.id,
            members: vec![member],
            settings: RoomSettings::default(),
            status: RoomStatus::Lobby,
            face_revisions: 0,
            role_picks: Vec::new(),
        };
        (lobby, credentials)
    }

    pub fn join<R>(&mut self, nickname: Nickname, rng: &mut R) -> Result<Credentials, LobbyError>
    where
        R: CryptoRng + ?Sized,
    {
        if self.status != RoomStatus::Lobby {
            return Err(LobbyError::GameInProgress);
        }
        if self
            .members
            .iter()
            .any(|member| member.nickname.same_as(&nickname))
        {
            return Err(LobbyError::NicknameTaken);
        }
        let members_after = u8::try_from(self.members.len() + 1).unwrap_or(u8::MAX);
        if self.settings.player_count(members_after) > self.settings.max_players() {
            return Err(LobbyError::RoomFull);
        }

        let member = new_member(nickname, rng);
        let credentials = member.credentials();
        self.members.push(member);
        Ok(credentials)
    }

    pub fn authenticate(&self, token: &str) -> Option<PlayerId> {
        self.members
            .iter()
            .find(|member| member.token.expose() == token)
            .map(|member| member.id)
    }

    pub fn info(&self) -> RoomInfo {
        RoomInfo {
            code: self.code.clone(),
            status: self.status,
            player_count: self.player_count(),
            max_players: self.settings.max_players(),
        }
    }

    pub fn code(&self) -> &RoomCode {
        &self.code
    }

    pub fn host(&self) -> PlayerId {
        self.host
    }

    pub fn members(&self) -> &[Member] {
        &self.members
    }

    pub fn settings(&self) -> &RoomSettings {
        &self.settings
    }

    pub fn status(&self) -> RoomStatus {
        self.status
    }

    pub fn player_count(&self) -> u8 {
        self.settings.player_count(self.member_count())
    }

    pub fn is_member(&self, id: PlayerId) -> bool {
        self.position(id).is_some()
    }

    pub fn is_spectator(&self, id: PlayerId) -> bool {
        id == self.host && !self.settings.moderator_mode().host_is_player()
    }

    pub fn update_settings(
        &mut self,
        actor: PlayerId,
        patch: SettingsPatch,
    ) -> Result<(), LobbyActionError> {
        self.require_host_in_lobby(actor)?;
        self.settings
            .apply(patch, self.member_count())
            .map_err(LobbyActionError::Rules)
    }

    pub fn start_game<R>(&mut self, actor: PlayerId, rng: &mut R) -> Result<Game, LobbyActionError>
    where
        R: Rng + ?Sized,
    {
        self.begin_game(actor, Game::start, rng)
    }

    pub fn start_lone_alpha_game<R>(
        &mut self,
        actor: PlayerId,
        rng: &mut R,
    ) -> Result<Game, LobbyActionError>
    where
        R: Rng + ?Sized,
    {
        self.begin_game(actor, Game::start_lone_alpha, rng)
    }

    fn begin_game<R>(
        &mut self,
        actor: PlayerId,
        deal: DealFn<R>,
        rng: &mut R,
    ) -> Result<Game, LobbyActionError>
    where
        R: Rng + ?Sized,
    {
        self.require_host_in_lobby(actor)?;
        let players: Vec<PlayerId> = self
            .members
            .iter()
            .map(|member| member.id)
            .filter(|&id| !self.is_spectator(id))
            .collect();
        let game = deal(&players, &self.role_picks, self.settings, rng)
            .map_err(LobbyActionError::Rules)?;
        self.status = RoomStatus::InGame;
        self.role_picks.clear();
        Ok(game)
    }

    pub fn has_cheat_code(&self, id: PlayerId) -> bool {
        self.members
            .iter()
            .any(|member| member.id == id && member.nickname.has_cheat_code())
    }

    pub fn picked_role(&self, id: PlayerId) -> Option<Role> {
        self.role_picks
            .iter()
            .find(|pick| pick.player == id)
            .map(|pick| pick.role)
    }

    pub fn pick_role(
        &mut self,
        actor: PlayerId,
        role: Option<Role>,
    ) -> Result<(), LobbyActionError> {
        if self.status != RoomStatus::Lobby {
            return Err(LobbyActionError::InvalidPhase);
        }
        if !self.has_cheat_code(actor) || self.is_spectator(actor) {
            return Err(LobbyActionError::InvalidTarget);
        }
        if let Some(role) = role
            && !self.settings.preview(self.player_count()).contains(role)
        {
            return Err(LobbyActionError::InvalidTarget);
        }
        self.forget_pick(actor);
        if let Some(role) = role {
            self.role_picks.push(RolePick {
                player: actor,
                role,
            });
        }
        Ok(())
    }

    pub fn finish_game(&mut self) {
        if self.status == RoomStatus::InGame {
            self.status = RoomStatus::GameOver;
        }
    }

    pub fn return_to_lobby(&mut self, actor: PlayerId) -> Result<(), LobbyActionError> {
        if actor != self.host {
            return Err(LobbyActionError::NotHost);
        }
        if self.status != RoomStatus::GameOver {
            return Err(LobbyActionError::InvalidPhase);
        }
        self.status = RoomStatus::Lobby;
        Ok(())
    }

    pub fn kick(&mut self, actor: PlayerId, target: PlayerId) -> Result<(), LobbyActionError> {
        self.require_host_in_lobby(actor)?;
        if target == actor {
            return Err(LobbyActionError::InvalidTarget);
        }
        let index = self
            .position(target)
            .ok_or(LobbyActionError::InvalidTarget)?;
        self.members.remove(index);
        self.forget_pick(target);
        Ok(())
    }

    pub fn transfer_host(
        &mut self,
        actor: PlayerId,
        target: PlayerId,
    ) -> Result<(), LobbyActionError> {
        if actor != self.host {
            return Err(LobbyActionError::NotHost);
        }
        if self.status == RoomStatus::InGame && !self.settings.moderator_mode().host_is_player() {
            return Err(LobbyActionError::InvalidPhase);
        }
        if target == actor || !self.is_member(target) {
            return Err(LobbyActionError::InvalidTarget);
        }
        self.host = target;
        Ok(())
    }

    pub fn leave(&mut self, actor: PlayerId) -> Result<LeaveOutcome, LobbyActionError> {
        if self.status != RoomStatus::Lobby {
            return Err(LobbyActionError::InvalidPhase);
        }
        let index = self
            .position(actor)
            .ok_or(LobbyActionError::InvalidTarget)?;
        self.members.remove(index);
        self.forget_pick(actor);
        match self.members.first() {
            None => Ok(LeaveOutcome::RoomEmpty),
            Some(earliest) => {
                if self.host == actor {
                    self.host = earliest.id;
                }
                Ok(LeaveOutcome::Left)
            }
        }
    }

    pub fn set_face(
        &mut self,
        actor: PlayerId,
        photo: Option<FacePhoto>,
    ) -> Result<(), LobbyActionError> {
        if self.status != RoomStatus::Lobby {
            return Err(LobbyActionError::InvalidPhase);
        }
        let index = self
            .position(actor)
            .ok_or(LobbyActionError::InvalidTarget)?;
        let face = photo.map(|photo| {
            self.face_revisions = self.face_revisions.wrapping_add(1);
            Face {
                photo,
                revision: self.face_revisions,
            }
        });
        if let Some(member) = self.members.get_mut(index) {
            member.face = face;
        }
        Ok(())
    }

    pub fn face(&self, id: PlayerId) -> Option<&Face> {
        self.members
            .iter()
            .find(|member| member.id == id)
            .and_then(|member| member.face.as_ref())
    }

    fn require_host_in_lobby(&self, actor: PlayerId) -> Result<(), LobbyActionError> {
        if actor != self.host {
            return Err(LobbyActionError::NotHost);
        }
        if self.status != RoomStatus::Lobby {
            return Err(LobbyActionError::InvalidPhase);
        }
        Ok(())
    }

    fn forget_pick(&mut self, id: PlayerId) {
        self.role_picks.retain(|pick| pick.player != id);
    }

    fn position(&self, id: PlayerId) -> Option<usize> {
        self.members.iter().position(|member| member.id == id)
    }

    fn member_count(&self) -> u8 {
        u8::try_from(self.members.len()).unwrap_or(u8::MAX)
    }
}

impl Member {
    fn credentials(&self) -> Credentials {
        Credentials {
            player_id: self.id,
            token: self.token.clone(),
        }
    }
}

fn new_member<R>(nickname: Nickname, rng: &mut R) -> Member
where
    R: CryptoRng + ?Sized,
{
    Member {
        id: PlayerId::generate(),
        nickname,
        face: None,
        token: PlayerToken::generate(rng),
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;
    use crate::domain::game::settings::ModeratorMode;

    fn nick(raw: &str) -> Nickname {
        Nickname::parse(raw).expect("nickname hợp lệ")
    }

    fn lobby() -> (Lobby, Credentials, StdRng) {
        let mut rng = StdRng::seed_from_u64(5);
        let code = RoomCode::random(&mut rng);
        let (lobby, host) = Lobby::create(code, nick("An"), &mut rng);
        (lobby, host, rng)
    }

    #[test]
    fn nickname_is_trimmed_and_limited_by_unicode_chars() {
        assert_eq!(nick("  Bình  ").as_str(), "Bình");
        assert!(Nickname::parse(&"ố".repeat(Nickname::MAX_CHARS)).is_ok());
        assert_eq!(
            Nickname::parse(&"a".repeat(Nickname::MAX_CHARS + 1)),
            Err(ValidationError::NicknameTooLong {
                max: Nickname::MAX_CHARS
            })
        );
        assert_eq!(Nickname::parse("   "), Err(ValidationError::NicknameEmpty));
    }

    #[test]
    fn nickname_comparison_ignores_case() {
        assert!(nick("Đức").same_as(&nick("đỨC")));
        assert!(!nick("An").same_as(&nick("Ân")));
    }

    #[test]
    fn cheat_code_is_found_anywhere_in_nickname_ignoring_case() {
        for name in ["Phatj97", "phj97at", "J97", "xxJ97yy"] {
            assert!(nick(name).has_cheat_code(), "{name}");
        }
        for name in ["Phat", "j 97", "j9", "97j"] {
            assert!(!nick(name).has_cheat_code(), "{name}");
        }
    }

    #[test]
    fn only_cheaters_pick_roles_from_the_deck_in_lobby() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bìnhj97", "Chi", "Dũng", "Em"]);
        let cheater = guests[0].player_id;
        assert!(lobby.has_cheat_code(cheater));
        assert!(!lobby.has_cheat_code(host.player_id));

        assert_eq!(
            lobby.pick_role(host.player_id, Some(Role::Seer)),
            Err(LobbyActionError::InvalidTarget)
        );
        assert_eq!(
            lobby.pick_role(cheater, Some(Role::Witch)),
            Err(LobbyActionError::InvalidTarget),
            "5 người thì bộ gợi ý chưa có Phù thủy"
        );
        lobby.pick_role(cheater, Some(Role::Seer)).expect("hợp lệ");
        assert_eq!(lobby.picked_role(cheater), Some(Role::Seer));
        lobby.pick_role(cheater, None).expect("hủy được");
        assert_eq!(lobby.picked_role(cheater), None);

        lobby.status = RoomStatus::InGame;
        assert_eq!(
            lobby.pick_role(cheater, Some(Role::Seer)),
            Err(LobbyActionError::InvalidPhase)
        );
    }

    #[test]
    fn spectating_host_cannot_pick_a_role() {
        let mut rng = StdRng::seed_from_u64(6);
        let code = RoomCode::random(&mut rng);
        let (mut lobby, host) = Lobby::create(code, nick("Anj97"), &mut rng);
        lobby
            .pick_role(host.player_id, Some(Role::Seer))
            .expect("hợp lệ");
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        lobby
            .update_settings(host.player_id, spectate)
            .expect("hợp lệ");
        assert_eq!(
            lobby.pick_role(host.player_id, Some(Role::Guard)),
            Err(LobbyActionError::InvalidTarget)
        );
    }

    #[test]
    fn picked_role_is_dealt_then_cleared_after_start() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bìnhj97", "Chi", "Dũng", "Em"]);
        let cheater = guests[0].player_id;
        lobby
            .pick_role(cheater, Some(Role::Werewolf))
            .expect("hợp lệ");
        let mut rng = StdRng::seed_from_u64(21);
        let game = lobby
            .start_game(host.player_id, &mut rng)
            .expect("đủ 5 người");
        assert_eq!(game.role_of(cheater), Some(Role::Werewolf));
        assert_eq!(lobby.picked_role(cheater), None);
    }

    #[test]
    fn leaving_or_being_kicked_forgets_the_pick() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bìnhj97", "Chij97"]);
        lobby
            .pick_role(guests[0].player_id, Some(Role::Seer))
            .expect("hợp lệ");
        lobby
            .pick_role(guests[1].player_id, Some(Role::Guard))
            .expect("hợp lệ");
        lobby
            .kick(host.player_id, guests[0].player_id)
            .expect("kick được");
        lobby.leave(guests[1].player_id).expect("rời được");
        assert_eq!(lobby.picked_role(guests[0].player_id), None);
        assert_eq!(lobby.picked_role(guests[1].player_id), None);
        assert!(lobby.role_picks.is_empty());
    }

    #[test]
    fn room_code_is_six_digits_and_keeps_leading_zeros() {
        assert_eq!(
            RoomCode::parse("012345").map(|code| code.to_string()),
            Some("012345".to_owned())
        );
        for invalid in ["12345", "1234567", "12a456", "", "١٢٣٤٥٦"] {
            assert_eq!(RoomCode::parse(invalid), None, "{invalid}");
        }
        let mut rng = StdRng::seed_from_u64(1);
        for _ in 0..200 {
            let code = RoomCode::random(&mut rng);
            assert!(RoomCode::parse(code.as_str()).is_some(), "{code}");
        }
    }

    #[test]
    fn token_is_64_hex_chars_and_hidden_in_debug() {
        let mut rng = StdRng::seed_from_u64(2);
        let token = PlayerToken::generate(&mut rng);
        assert_eq!(token.expose().len(), PlayerToken::BYTES * 2);
        assert!(token.expose().bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(token, PlayerToken::generate(&mut rng));
        assert_eq!(format!("{token:?}"), "PlayerToken(***)");
    }

    #[test]
    fn creator_is_host_and_first_member() {
        let (lobby, host, _) = lobby();
        assert_eq!(lobby.host(), host.player_id);
        assert_eq!(lobby.members().len(), 1);
        assert_eq!(lobby.status(), RoomStatus::Lobby);
        assert_eq!(
            lobby.authenticate(host.token.expose()),
            Some(host.player_id)
        );
        assert_eq!(lobby.authenticate("sai"), None);
    }

    #[test]
    fn join_rejects_taken_nickname_ignoring_case() {
        let (mut lobby, _, mut rng) = lobby();
        let joined = lobby.join(nick("Bình"), &mut rng).expect("hợp lệ");
        assert_eq!(
            lobby.authenticate(joined.token.expose()),
            Some(joined.player_id)
        );
        assert_eq!(
            lobby.join(nick(" an "), &mut rng),
            Err(LobbyError::NicknameTaken)
        );
    }

    #[test]
    fn join_rejects_when_room_is_full() {
        let (mut lobby, _, mut rng) = lobby();
        for n in 1..lobby.settings().max_players() {
            lobby
                .join(nick(&format!("P{n}")), &mut rng)
                .expect("còn chỗ");
        }
        assert_eq!(lobby.player_count(), lobby.settings().max_players());
        assert_eq!(
            lobby.join(nick("Thừa"), &mut rng),
            Err(LobbyError::RoomFull)
        );
    }

    #[test]
    fn join_rejects_while_game_in_progress() {
        let (mut lobby, _, mut rng) = lobby();
        lobby.status = RoomStatus::InGame;
        assert_eq!(
            lobby.join(nick("Muộn"), &mut rng),
            Err(LobbyError::GameInProgress)
        );
    }

    fn lobby_with_guests(names: &[&str]) -> (Lobby, Credentials, Vec<Credentials>) {
        let (mut lobby, host, mut rng) = lobby();
        let guests = names
            .iter()
            .map(|name| lobby.join(nick(name), &mut rng).expect("còn chỗ"))
            .collect();
        (lobby, host, guests)
    }

    fn seats(lobby: &Lobby) -> Vec<&str> {
        lobby
            .members()
            .iter()
            .map(|member| member.nickname.as_str())
            .collect()
    }

    #[test]
    fn only_host_in_lobby_can_update_settings() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình"]);
        let patch = SettingsPatch {
            vote_secs: Some(60),
            ..SettingsPatch::default()
        };
        assert_eq!(
            lobby.update_settings(guests[0].player_id, patch),
            Err(LobbyActionError::NotHost)
        );
        lobby
            .update_settings(host.player_id, patch)
            .expect("chủ phòng chỉnh được");
        assert_eq!(lobby.settings().vote_secs(), 60);

        let invalid = SettingsPatch {
            vote_secs: Some(5),
            ..SettingsPatch::default()
        };
        assert!(matches!(
            lobby.update_settings(host.player_id, invalid),
            Err(LobbyActionError::Rules(GameError::SettingOutOfRange { .. }))
        ));

        lobby.status = RoomStatus::InGame;
        assert_eq!(
            lobby.update_settings(host.player_id, patch),
            Err(LobbyActionError::InvalidPhase)
        );
    }

    #[test]
    fn kick_removes_member_and_compacts_seats() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình", "Chi", "Dũng"]);
        assert_eq!(
            lobby.kick(guests[0].player_id, guests[1].player_id),
            Err(LobbyActionError::NotHost)
        );
        assert_eq!(
            lobby.kick(host.player_id, host.player_id),
            Err(LobbyActionError::InvalidTarget)
        );
        assert_eq!(
            lobby.kick(host.player_id, PlayerId::generate()),
            Err(LobbyActionError::InvalidTarget)
        );

        lobby
            .kick(host.player_id, guests[0].player_id)
            .expect("kick được");
        assert_eq!(seats(&lobby), ["An", "Chi", "Dũng"]);
        assert_eq!(lobby.authenticate(guests[0].token.expose()), None);
    }

    #[test]
    fn transfer_host_requires_other_member() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình"]);
        assert_eq!(
            lobby.transfer_host(host.player_id, host.player_id),
            Err(LobbyActionError::InvalidTarget)
        );
        assert_eq!(
            lobby.transfer_host(guests[0].player_id, host.player_id),
            Err(LobbyActionError::NotHost)
        );
        lobby
            .transfer_host(host.player_id, guests[0].player_id)
            .expect("nhượng được");
        assert_eq!(lobby.host(), guests[0].player_id);
    }

    #[test]
    fn host_leaving_passes_host_to_earliest_member() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình", "Chi"]);
        assert_eq!(lobby.leave(host.player_id), Ok(LeaveOutcome::Left));
        assert_eq!(lobby.host(), guests[0].player_id);
        assert_eq!(seats(&lobby), ["Bình", "Chi"]);

        assert_eq!(lobby.leave(guests[1].player_id), Ok(LeaveOutcome::Left));
        assert_eq!(lobby.host(), guests[0].player_id);
        assert_eq!(
            lobby.leave(guests[0].player_id),
            Ok(LeaveOutcome::RoomEmpty)
        );
    }

    #[test]
    fn leave_is_only_allowed_in_lobby() {
        let (mut lobby, host, _) = lobby_with_guests(&["Bình"]);
        lobby.status = RoomStatus::InGame;
        assert_eq!(
            lobby.leave(host.player_id),
            Err(LobbyActionError::InvalidPhase)
        );
    }

    #[test]
    fn spectating_host_is_marked_spectator() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình"]);
        assert!(!lobby.is_spectator(host.player_id));
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        lobby
            .update_settings(host.player_id, spectate)
            .expect("hợp lệ");
        assert!(lobby.is_spectator(host.player_id));
        assert!(!lobby.is_spectator(guests[0].player_id));
        assert_eq!(lobby.player_count(), 1);
    }

    #[test]
    fn start_game_needs_host_and_five_players() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình", "Chi", "Dũng"]);
        let mut rng = StdRng::seed_from_u64(11);
        assert_eq!(
            lobby.start_game(guests[0].player_id, &mut rng).err(),
            Some(LobbyActionError::NotHost)
        );
        assert_eq!(
            lobby.start_game(host.player_id, &mut rng).err(),
            Some(LobbyActionError::Rules(GameError::NotEnoughPlayers {
                min: 5,
                players: 4
            }))
        );
        assert_eq!(lobby.status(), RoomStatus::Lobby);
    }

    #[test]
    fn start_game_seats_players_in_join_order_without_spectator() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình", "Chi", "Dũng", "Em", "Gia"]);
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        lobby
            .update_settings(host.player_id, spectate)
            .expect("hợp lệ");

        let mut rng = StdRng::seed_from_u64(12);
        let game = lobby
            .start_game(host.player_id, &mut rng)
            .expect("đủ 5 người");
        let seated: Vec<PlayerId> = game.seats().iter().map(|seat| seat.id).collect();
        let expected: Vec<PlayerId> = guests.iter().map(|guest| guest.player_id).collect();
        assert_eq!(seated, expected);
        assert_eq!(lobby.status(), RoomStatus::InGame);
        assert_eq!(
            lobby.start_game(host.player_id, &mut rng).err(),
            Some(LobbyActionError::InvalidPhase)
        );
    }

    #[test]
    fn spectating_host_cannot_transfer_during_game() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình"]);
        let spectate = SettingsPatch {
            moderator_mode: Some(ModeratorMode::HostSpectates),
            ..SettingsPatch::default()
        };
        lobby
            .update_settings(host.player_id, spectate)
            .expect("hợp lệ");
        lobby.status = RoomStatus::InGame;
        assert_eq!(
            lobby.transfer_host(host.player_id, guests[0].player_id),
            Err(LobbyActionError::InvalidPhase)
        );
        lobby.finish_game();
        assert_eq!(lobby.status(), RoomStatus::GameOver);
        lobby
            .transfer_host(host.player_id, guests[0].player_id)
            .expect("hết ván thì được nhượng");
    }

    #[test]
    fn return_to_lobby_only_after_game_over() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình"]);
        assert_eq!(
            lobby.return_to_lobby(host.player_id),
            Err(LobbyActionError::InvalidPhase)
        );
        lobby.status = RoomStatus::GameOver;
        assert_eq!(
            lobby.return_to_lobby(guests[0].player_id),
            Err(LobbyActionError::NotHost)
        );
        lobby.return_to_lobby(host.player_id).expect("hợp lệ");
        assert_eq!(lobby.status(), RoomStatus::Lobby);
    }

    #[test]
    fn info_reports_players_and_limits() {
        let (mut lobby, _, mut rng) = lobby();
        lobby.join(nick("Bình"), &mut rng).expect("hợp lệ");
        let info = lobby.info();
        assert_eq!(info.code, *lobby.code());
        assert_eq!(info.status, RoomStatus::Lobby);
        assert_eq!(info.player_count, 2);
        assert_eq!(info.max_players, 15);
    }

    fn photo() -> FacePhoto {
        FacePhoto::parse(&crate::domain::face::sample_jpeg(64)).expect("JPEG hợp lệ")
    }

    #[test]
    fn face_revision_grows_and_clearing_removes_face() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình"]);
        assert_eq!(lobby.face(host.player_id), None);

        lobby
            .set_face(host.player_id, Some(photo()))
            .expect("hợp lệ");
        lobby
            .set_face(guests[0].player_id, Some(photo()))
            .expect("hợp lệ");
        lobby
            .set_face(host.player_id, Some(photo()))
            .expect("hợp lệ");
        let revision = |id| lobby.face(id).map(|face| face.revision);
        assert_eq!(revision(guests[0].player_id), Some(2));
        assert_eq!(revision(host.player_id), Some(3));

        lobby.set_face(host.player_id, None).expect("hợp lệ");
        assert_eq!(lobby.face(host.player_id), None);
        assert!(lobby.face(guests[0].player_id).is_some());
    }

    #[test]
    fn face_changes_only_in_lobby_and_leaves_with_member() {
        let (mut lobby, host, guests) = lobby_with_guests(&["Bình"]);
        let guest = guests[0].player_id;
        lobby.set_face(guest, Some(photo())).expect("hợp lệ");
        assert_eq!(
            lobby.set_face(PlayerId::generate(), Some(photo())),
            Err(LobbyActionError::InvalidTarget)
        );

        for status in [RoomStatus::InGame, RoomStatus::GameOver] {
            lobby.status = status;
            assert_eq!(
                lobby.set_face(guest, None),
                Err(LobbyActionError::InvalidPhase)
            );
        }
        assert!(lobby.face(guest).is_some());

        lobby.status = RoomStatus::Lobby;
        lobby.kick(host.player_id, guest).expect("hợp lệ");
        assert_eq!(lobby.face(guest), None);
    }
}
