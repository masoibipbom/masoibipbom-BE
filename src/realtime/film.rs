use std::collections::{BTreeMap, VecDeque};

use serde::Serialize;
use uuid::Uuid;

use crate::domain::{
    game::{
        log::LogEntry,
        player::PlayerId,
        state::{Death, DeathCause, Seat},
    },
    history::LoggedEntry,
    lobby::Nickname,
};

use super::{
    chat::ChatPhrase,
    view::{DetectiveResultView, RoleView, SecretModeView, SeerResultView},
};

pub(super) const MAX_FILM_CHATS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilmChat {
    pub after_events: usize,
    pub player: PlayerId,
    pub phrase: ChatPhrase,
    pub at_night: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct FilmView {
    players: Vec<FilmPlayer>,
    entries: Vec<FilmEntry>,
    secret_mode: Option<SecretModeView>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct FilmPlayer {
    id: Uuid,
    nickname: String,
    seat: usize,
    role: RoleView,
}

impl FilmPlayer {
    pub fn new(seat: &Seat, nickname: &Nickname, place: usize) -> Self {
        Self {
            id: seat.id.as_uuid(),
            nickname: nickname.as_str().to_owned(),
            seat: place,
            role: seat.role.into(),
        }
    }
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "snake_case")]
#[expect(
    clippy::large_enum_variant,
    reason = "mỗi ván chỉ có vài chục mục và mục đêm chiếm đa số"
)]
enum FilmEntry {
    Chat {
        player: Uuid,
        phrase: ChatPhrase,
        at_night: bool,
    },
    HeadhunterTarget {
        target: Uuid,
    },
    LoversPaired {
        lovers: [Uuid; 2],
        random: bool,
    },
    Night {
        night: u16,
        guard_target: Option<Uuid>,
        trap_target: Option<Uuid>,
        hunter_target: Option<Uuid>,
        wolf_choices: BTreeMap<Uuid, Uuid>,
        bitten: Option<Uuid>,
        second_bitten: Option<Uuid>,
        witch_saved: bool,
        witch_poison: Option<Uuid>,
        hexed: Option<Uuid>,
        seer_check: Option<SeerResultView>,
        detective_check: Option<DetectiveResultView>,
        turned: Option<Uuid>,
        elder_survived: Option<Uuid>,
        bear_growl: bool,
        charmed: Vec<Uuid>,
        trapped_wolf: Option<Uuid>,
        trap_saved: Option<Uuid>,
        suspicions: BTreeMap<Uuid, Uuid>,
        deaths: Vec<FilmDeath>,
    },
    HolyWater {
        day: u16,
        priest: Uuid,
        target: Uuid,
        deaths: Vec<FilmDeath>,
    },
    Vote {
        day: u16,
        votes: BTreeMap<Uuid, Option<Uuid>>,
        lynched: Option<Uuid>,
        powers_lost: bool,
        deaths: Vec<FilmDeath>,
    },
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
struct FilmDeath {
    player: Uuid,
    cause: DeathCauseView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
enum DeathCauseView {
    Bitten,
    Poisoned,
    Heartbreak,
    Shot,
    Lynched,
    Trapped,
    HolyWater,
}

impl FilmView {
    pub fn new(
        players: Vec<FilmPlayer>,
        journal: &[LoggedEntry],
        chats: &VecDeque<FilmChat>,
    ) -> Self {
        let mut entries = Vec::with_capacity(journal.len() + chats.len());
        let mut pending = chats.iter().peekable();
        for (index, logged) in journal.iter().enumerate() {
            while let Some(chat) = pending.next_if(|chat| chat.after_events <= index) {
                entries.push(chat.into());
            }
            entries.push((&logged.entry).into());
        }
        entries.extend(pending.map(FilmEntry::from));
        Self {
            players,
            entries,
            secret_mode: None,
        }
    }

    pub(super) fn with_secret_mode(mut self, mode: Option<SecretModeView>) -> Self {
        self.secret_mode = mode;
        self
    }
}

impl From<&FilmChat> for FilmEntry {
    fn from(chat: &FilmChat) -> Self {
        Self::Chat {
            player: chat.player.as_uuid(),
            phrase: chat.phrase,
            at_night: chat.at_night,
        }
    }
}

impl From<&LogEntry> for FilmEntry {
    fn from(entry: &LogEntry) -> Self {
        match entry {
            LogEntry::HeadhunterTarget { target } => Self::HeadhunterTarget {
                target: target.as_uuid(),
            },
            LogEntry::LoversPaired { lovers, random } => Self::LoversPaired {
                lovers: lovers.map(PlayerId::as_uuid),
                random: *random,
            },
            LogEntry::NightResolved {
                night,
                guard_target,
                trap_target,
                hunter_target,
                wolf_choices,
                bitten,
                second_bitten,
                witch_saved,
                witch_poison,
                hexed,
                seer_check,
                detective_check,
                turned,
                elder_survived,
                bear_growl,
                charmed,
                trapped_wolf,
                trap_saved,
                suspicions,
                deaths,
            } => Self::Night {
                night: *night,
                guard_target: uuid(*guard_target),
                trap_target: uuid(*trap_target),
                hunter_target: uuid(*hunter_target),
                wolf_choices: uuid_map(wolf_choices),
                bitten: uuid(*bitten),
                second_bitten: uuid(*second_bitten),
                witch_saved: *witch_saved,
                witch_poison: uuid(*witch_poison),
                hexed: uuid(*hexed),
                seer_check: seer_check.map(Into::into),
                detective_check: detective_check.map(Into::into),
                turned: uuid(*turned),
                elder_survived: uuid(*elder_survived),
                bear_growl: *bear_growl,
                charmed: charmed.iter().copied().map(PlayerId::as_uuid).collect(),
                trapped_wolf: uuid(*trapped_wolf),
                trap_saved: uuid(*trap_saved),
                suspicions: uuid_map(suspicions),
                deaths: film_deaths(deaths),
            },
            LogEntry::HolyWater {
                day,
                priest,
                target,
                deaths,
            } => Self::HolyWater {
                day: *day,
                priest: priest.as_uuid(),
                target: target.as_uuid(),
                deaths: film_deaths(deaths),
            },
            LogEntry::VoteResolved {
                day,
                votes,
                lynched,
                powers_lost,
                deaths,
            } => Self::Vote {
                day: *day,
                votes: votes
                    .iter()
                    .map(|(voter, target)| (voter.as_uuid(), uuid(*target)))
                    .collect(),
                lynched: uuid(*lynched),
                powers_lost: *powers_lost,
                deaths: film_deaths(deaths),
            },
        }
    }
}

impl From<DeathCause> for DeathCauseView {
    fn from(cause: DeathCause) -> Self {
        match cause {
            DeathCause::Bitten => Self::Bitten,
            DeathCause::Poisoned => Self::Poisoned,
            DeathCause::Heartbreak => Self::Heartbreak,
            DeathCause::Shot => Self::Shot,
            DeathCause::Lynched => Self::Lynched,
            DeathCause::Trapped => Self::Trapped,
            DeathCause::HolyWater => Self::HolyWater,
        }
    }
}

fn uuid(player: Option<PlayerId>) -> Option<Uuid> {
    player.map(PlayerId::as_uuid)
}

fn uuid_map(pairs: &BTreeMap<PlayerId, PlayerId>) -> BTreeMap<Uuid, Uuid> {
    pairs
        .iter()
        .map(|(from, to)| (from.as_uuid(), to.as_uuid()))
        .collect()
}

fn film_deaths(deaths: &[Death]) -> Vec<FilmDeath> {
    deaths
        .iter()
        .map(|death| FilmDeath {
            player: death.player.as_uuid(),
            cause: death.cause.into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use serde_json::json;

    use super::*;

    fn logged(entry: LogEntry) -> LoggedEntry {
        LoggedEntry {
            at: DateTime::UNIX_EPOCH,
            entry,
        }
    }

    fn blank_vote(day: u16) -> LoggedEntry {
        logged(LogEntry::VoteResolved {
            day,
            votes: BTreeMap::new(),
            lynched: None,
            powers_lost: false,
            deaths: Vec::new(),
        })
    }

    #[test]
    fn chats_stay_between_the_events_they_were_sent_between() {
        let player = PlayerId::generate();
        let chat = |after_events, phrase| FilmChat {
            after_events,
            player,
            phrase,
            at_night: after_events == 1,
        };
        let film = FilmView::new(
            Vec::new(),
            &[blank_vote(1), blank_vote(2)],
            &VecDeque::from([
                chat(0, ChatPhrase::TrustMe),
                chat(1, ChatPhrase::Liar),
                chat(1, ChatPhrase::Crying),
                chat(2, ChatPhrase::Laughing),
            ]),
        );
        let value = serde_json::to_value(film).expect("serialize được");
        let order: Vec<_> = value["entries"]
            .as_array()
            .expect("mảng")
            .iter()
            .map(|entry| match entry["kind"].as_str() {
                Some("chat") => entry["phrase"].clone(),
                _ => entry["day"].clone(),
            })
            .collect();
        assert_eq!(
            order,
            [
                json!("trust_me"),
                json!(1),
                json!("liar"),
                json!("crying"),
                json!(2),
                json!("laughing"),
            ]
        );
        assert_eq!(value["entries"][2]["at_night"], true);
    }

    #[test]
    fn night_entry_carries_actions_suspicions_and_causes() {
        use crate::domain::game::state::DetectiveResult;

        let (wolf, victim) = (PlayerId::generate(), PlayerId::generate());
        let film = FilmView::new(
            Vec::new(),
            &[logged(LogEntry::NightResolved {
                night: 2,
                guard_target: None,
                trap_target: Some(wolf),
                hunter_target: Some(victim),
                wolf_choices: BTreeMap::from([(wolf, victim)]),
                bitten: Some(victim),
                second_bitten: None,
                witch_saved: false,
                witch_poison: None,
                hexed: Some(victim),
                seer_check: None,
                detective_check: Some(DetectiveResult {
                    targets: [wolf, victim],
                    same_side: false,
                }),
                turned: None,
                elder_survived: None,
                bear_growl: true,
                charmed: vec![victim, wolf],
                trapped_wolf: None,
                trap_saved: Some(wolf),
                suspicions: BTreeMap::from([(victim, wolf)]),
                deaths: vec![Death {
                    player: victim,
                    cause: DeathCause::Bitten,
                }],
            })],
            &VecDeque::new(),
        );
        assert_eq!(
            serde_json::to_value(film).expect("serialize được"),
            json!({
                "players": [],
                "secret_mode": null,
                "entries": [{
                    "kind": "night",
                    "night": 2,
                    "guard_target": null,
                    "trap_target": wolf.as_uuid(),
                    "hunter_target": victim.as_uuid(),
                    "wolf_choices": { wolf.as_uuid().to_string(): victim.as_uuid() },
                    "bitten": victim.as_uuid(),
                    "second_bitten": null,
                    "witch_saved": false,
                    "witch_poison": null,
                    "hexed": victim.as_uuid(),
                    "seer_check": null,
                    "detective_check": {
                        "targets": [wolf.as_uuid(), victim.as_uuid()],
                        "same_side": false,
                    },
                    "turned": null,
                    "elder_survived": null,
                    "bear_growl": true,
                    "charmed": [victim.as_uuid(), wolf.as_uuid()],
                    "trapped_wolf": null,
                    "trap_saved": wolf.as_uuid(),
                    "suspicions": { victim.as_uuid().to_string(): wolf.as_uuid() },
                    "deaths": [{ "player": victim.as_uuid(), "cause": "bitten" }],
                }],
            })
        );
    }

    #[test]
    fn elder_survival_and_lost_powers_reach_the_film() {
        let (wolf, elder, hunter) = (
            PlayerId::generate(),
            PlayerId::generate(),
            PlayerId::generate(),
        );
        let film = FilmView::new(
            Vec::new(),
            &[
                logged(LogEntry::NightResolved {
                    night: 1,
                    guard_target: None,
                    trap_target: None,
                    hunter_target: None,
                    wolf_choices: BTreeMap::from([(wolf, elder)]),
                    bitten: Some(elder),
                    second_bitten: None,
                    witch_saved: false,
                    witch_poison: None,
                    hexed: None,
                    seer_check: None,
                    detective_check: None,
                    turned: None,
                    elder_survived: Some(elder),
                    bear_growl: false,
                    charmed: Vec::new(),
                    trapped_wolf: None,
                    trap_saved: None,
                    suspicions: BTreeMap::new(),
                    deaths: Vec::new(),
                }),
                logged(LogEntry::VoteResolved {
                    day: 1,
                    votes: BTreeMap::from([(wolf, Some(elder))]),
                    lynched: Some(elder),
                    powers_lost: true,
                    deaths: vec![
                        Death {
                            player: elder,
                            cause: DeathCause::Lynched,
                        },
                        Death {
                            player: hunter,
                            cause: DeathCause::Heartbreak,
                        },
                    ],
                }),
            ],
            &VecDeque::new(),
        );
        let value = serde_json::to_value(film).expect("serialize được");
        assert_eq!(
            value["entries"][0]["elder_survived"],
            json!(elder.as_uuid())
        );
        assert_eq!(value["entries"][0]["deaths"], json!([]));
        assert_eq!(value["entries"][1]["kind"], "vote");
        assert_eq!(value["entries"][1]["powers_lost"], true);
    }

    #[test]
    fn holy_water_shows_who_threw_it_at_whom() {
        let [priest, target] = std::array::from_fn(|_| PlayerId::generate());
        let film = FilmView::new(
            Vec::new(),
            &[logged(LogEntry::HolyWater {
                day: 2,
                priest,
                target,
                deaths: vec![Death {
                    player: priest,
                    cause: DeathCause::HolyWater,
                }],
            })],
            &VecDeque::new(),
        );
        let value = serde_json::to_value(film).expect("serialize được");
        assert_eq!(
            value["entries"],
            json!([{
                "kind": "holy_water",
                "day": 2,
                "priest": priest.as_uuid(),
                "target": target.as_uuid(),
                "deaths": [{ "player": priest.as_uuid(), "cause": "holy_water" }],
            }])
        );
    }

    #[test]
    fn headhunter_target_opens_the_film_before_first_night_chats() {
        use crate::{
            domain::game::{
                role::RoleTogglesPatch,
                settings::{RolesPatch, RoomSettings, SettingsPatch},
                state::Game,
            },
            realtime::game::GameSession,
        };
        use rand::{SeedableRng, rngs::StdRng};

        let players: Vec<PlayerId> = (0..6).map(|_| PlayerId::generate()).collect();
        let mut settings = RoomSettings::default();
        let patch = SettingsPatch {
            roles: Some(RolesPatch::Custom(RoleTogglesPatch {
                headhunter: Some(true),
                ..RoleTogglesPatch::default()
            })),
            ..SettingsPatch::default()
        };
        settings.apply(patch, 6).expect("hợp lệ");
        let game =
            Game::start(&players, &[], settings, &mut StdRng::seed_from_u64(4)).expect("đủ người");
        let target = game.headhunter().expect("có mục tiêu").target;
        let mut session = GameSession::start(game, std::time::Duration::from_secs(1));
        session.remember_chat(players[0], ChatPhrase::TrustMe);
        session.end().expect("kết thúc được");
        let film = session.film(Vec::new()).expect("ván đã xong");
        let value = serde_json::to_value(film).expect("serialize được");
        assert_eq!(
            value["entries"][0],
            json!({"kind": "headhunter_target", "target": target.as_uuid()})
        );
        assert_eq!(value["entries"][1]["kind"], "chat");
    }
}
