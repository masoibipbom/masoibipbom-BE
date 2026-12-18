use std::collections::BTreeMap;

use super::{
    player::PlayerId,
    state::{Death, DetectiveResult, SeerResult},
};

#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "mỗi ván chỉ có vài chục mục và mục đêm chiếm đa số"
)]
pub enum LogEntry {
    HeadhunterTarget {
        target: PlayerId,
    },
    LoversPaired {
        lovers: [PlayerId; 2],
        random: bool,
    },
    NightResolved {
        night: u16,
        guard_target: Option<PlayerId>,
        trap_target: Option<PlayerId>,
        hunter_target: Option<PlayerId>,
        wolf_choices: BTreeMap<PlayerId, PlayerId>,
        bitten: Option<PlayerId>,
        second_bitten: Option<PlayerId>,
        witch_saved: bool,
        witch_poison: Option<PlayerId>,
        hexed: Option<PlayerId>,
        seer_check: Option<SeerResult>,
        detective_check: Option<DetectiveResult>,
        turned: Option<PlayerId>,
        elder_survived: Option<PlayerId>,
        bear_growl: bool,
        charmed: Vec<PlayerId>,
        trapped_wolf: Option<PlayerId>,
        trap_saved: Option<PlayerId>,
        suspicions: BTreeMap<PlayerId, PlayerId>,
        deaths: Vec<Death>,
    },
    HolyWater {
        day: u16,
        priest: PlayerId,
        target: PlayerId,
        deaths: Vec<Death>,
    },
    VoteResolved {
        day: u16,
        votes: BTreeMap<PlayerId, Option<PlayerId>>,
        lynched: Option<PlayerId>,
        powers_lost: bool,
        deaths: Vec<Death>,
    },
}
