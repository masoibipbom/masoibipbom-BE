use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::{Map, Value, json};
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::domain::{
    game::{
        log::LogEntry,
        player::PlayerId,
        role::{Alignment, Role},
        settings::ModeratorMode,
        state::{Death, DeathCause, DetectiveResult, SeerResult, Winner},
    },
    history::{EndReason, GameRecord},
    secret::SecretMode,
};

const INSERT_GAME: &str = concat!(
    "INSERT INTO games (id, room_code, started_at, ended_at, moderator_mode, settings, ",
    "winner, ended_by, nights, player_count) ",
    "VALUES ($1, $2, $3, $4, $5, $6::jsonb, $7, $8, $9, $10) ",
    "ON CONFLICT (id) DO NOTHING",
);

const INSERT_PLAYERS: &str = concat!(
    "INSERT INTO game_players (game_id, seat, player_id, nickname, role, turned, alive_at_end, is_lover, won) ",
    "SELECT $1, seat, player_id, nickname, role, turned, alive_at_end, is_lover, won ",
    "FROM UNNEST($2::smallint[], $3::uuid[], $4::text[], $5::text[], ",
    "$6::boolean[], $7::boolean[], $8::boolean[], $9::boolean[]) ",
    "AS player (seat, player_id, nickname, role, turned, alive_at_end, is_lover, won)",
);

const INSERT_EVENTS: &str = concat!(
    "INSERT INTO game_events (game_id, seq, at, kind, data) ",
    "SELECT $1, seq, at, kind, data::jsonb ",
    "FROM UNNEST($2::integer[], $3::timestamptz[], $4::text[], $5::text[]) ",
    "AS event (seq, at, kind, data)",
);

pub async fn insert_game(
    executor: impl PgExecutor<'_>,
    record: &GameRecord,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(INSERT_GAME)
        .bind(record.id.as_uuid())
        .bind(record.room_code.as_str())
        .bind(record.started_at)
        .bind(record.ended_at)
        .bind(moderator_mode_name(record.settings.moderator_mode()))
        .bind(settings_json(record).to_string())
        .bind(record.winner.map(winner_name))
        .bind(end_reason_name(record.ended_by))
        .bind(i16::try_from(record.nights).unwrap_or(i16::MAX))
        .bind(i16::try_from(record.players.len()).unwrap_or(i16::MAX))
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn insert_players(
    executor: impl PgExecutor<'_>,
    record: &GameRecord,
) -> Result<(), sqlx::Error> {
    let players = &record.players;
    sqlx::query(INSERT_PLAYERS)
        .bind(record.id.as_uuid())
        .bind(
            players
                .iter()
                .map(|player| i16::from(player.seat))
                .collect::<Vec<_>>(),
        )
        .bind(
            players
                .iter()
                .map(|player| player.player.as_uuid())
                .collect::<Vec<_>>(),
        )
        .bind(
            players
                .iter()
                .map(|player| player.nickname.as_str().to_owned())
                .collect::<Vec<_>>(),
        )
        .bind(
            players
                .iter()
                .map(|player| role_name(player.role))
                .collect::<Vec<_>>(),
        )
        .bind(
            players
                .iter()
                .map(|player| player.turned)
                .collect::<Vec<_>>(),
        )
        .bind(
            players
                .iter()
                .map(|player| player.alive_at_end)
                .collect::<Vec<_>>(),
        )
        .bind(
            players
                .iter()
                .map(|player| player.lover)
                .collect::<Vec<_>>(),
        )
        .bind(players.iter().map(|player| player.won).collect::<Vec<_>>())
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn insert_events(
    executor: impl PgExecutor<'_>,
    record: &GameRecord,
) -> Result<(), sqlx::Error> {
    let mut seqs: Vec<i32> = Vec::with_capacity(record.events.len());
    let mut times: Vec<DateTime<Utc>> = Vec::with_capacity(record.events.len());
    let mut kinds: Vec<&'static str> = Vec::with_capacity(record.events.len());
    let mut data: Vec<String> = Vec::with_capacity(record.events.len());
    for (seq, logged) in record.events.iter().enumerate() {
        let (kind, value) = event_json(&logged.entry);
        seqs.push(i32::try_from(seq).unwrap_or(i32::MAX));
        times.push(logged.at);
        kinds.push(kind);
        data.push(value.to_string());
    }
    sqlx::query(INSERT_EVENTS)
        .bind(record.id.as_uuid())
        .bind(seqs)
        .bind(times)
        .bind(kinds)
        .bind(data)
        .execute(executor)
        .await?;
    Ok(())
}

fn settings_json(record: &GameRecord) -> Value {
    let settings = &record.settings;
    let count = u8::try_from(record.players.len()).unwrap_or(u8::MAX);
    let roles = settings.roles_for(count);
    json!({
        "max_players": settings.max_players(),
        "moderator_mode": moderator_mode_name(settings.moderator_mode()),
        "roles": {
            "seer": roles.seer,
            "guard": roles.guard,
            "witch": roles.witch,
            "hunter": roles.hunter,
            "cupid": roles.cupid,
            "half_wolf": roles.half_wolf,
            "fool": roles.fool,
            "traitor": roles.traitor,
            "bear_tamer": roles.bear_tamer,
            "elder": roles.elder,
            "piper": roles.piper,
            "beast_hunter": roles.beast_hunter,
            "headhunter": roles.headhunter,
            "detective": roles.detective,
            "wolf_shaman": roles.wolf_shaman,
            "alpha_wolf": roles.alpha_wolf,
            "priest": roles.priest,
        },
        "roles_customized": settings.roles_customized(),
        "wolves": settings.wolves(count),
        "wolves_customized": settings.wolves_customized(),
        "night_step_secs": settings.night_step_secs(),
        "discussion_secs": settings.discussion_secs(),
        "vote_secs": settings.vote_secs(),
        "reveal_role_on_death": settings.reveal_role_on_death(),
        "witch_sees_bite_after_save": settings.witch_sees_bite_after_save(),
        "announce_suspects": settings.announce_suspects(),
        "secret_mode": settings.secret_mode(),
        "secret_pool": {
            "shuffle_names": settings.secret_pool().shuffle_names,
            "fake_names": settings.secret_pool().fake_names,
            "spin": settings.secret_pool().spin,
            "lone_alpha": settings.secret_pool().lone_alpha,
        },
        "secret_mode_drawn": record.secret_mode.map(SecretMode::as_str),
    })
}

fn event_json(entry: &LogEntry) -> (&'static str, Value) {
    match entry {
        LogEntry::HeadhunterTarget { target } => {
            ("headhunter_target", json!({ "target": target.as_uuid() }))
        }
        LogEntry::LoversPaired { lovers, random } => (
            "lovers_paired",
            json!({ "lovers": lovers.map(PlayerId::as_uuid), "random": random }),
        ),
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
            suspicions: _,
            deaths,
        } => (
            "night_resolved",
            json!({
                "night": night,
                "guard_target": uuid(*guard_target),
                "trap_target": uuid(*trap_target),
                "hunter_target": uuid(*hunter_target),
                "wolf_choices": id_map(wolf_choices.iter().map(|(wolf, target)| (*wolf, Some(*target)))),
                "bitten": uuid(*bitten),
                "second_bitten": uuid(*second_bitten),
                "witch_saved": witch_saved,
                "witch_poison": uuid(*witch_poison),
                "hexed": uuid(*hexed),
                "seer_check": seer_check.map(seer_check_json),
                "detective_check": detective_check.map(detective_check_json),
                "turned": uuid(*turned),
                "elder_survived": uuid(*elder_survived),
                "bear_growl": bear_growl,
                "charmed": charmed.iter().copied().map(PlayerId::as_uuid).collect::<Vec<_>>(),
                "trapped_wolf": uuid(*trapped_wolf),
                "trap_saved": uuid(*trap_saved),
                "deaths": deaths_json(deaths),
            }),
        ),
        LogEntry::HolyWater {
            day,
            priest,
            target,
            deaths,
        } => (
            "holy_water",
            json!({
                "day": day,
                "priest": priest.as_uuid(),
                "target": target.as_uuid(),
                "deaths": deaths_json(deaths),
            }),
        ),
        LogEntry::VoteResolved {
            day,
            votes,
            lynched,
            powers_lost,
            deaths,
        } => (
            "vote_resolved",
            json!({
                "day": day,
                "votes": votes_json(votes),
                "lynched": uuid(*lynched),
                "powers_lost": powers_lost,
                "deaths": deaths_json(deaths),
            }),
        ),
    }
}

fn uuid(player: Option<PlayerId>) -> Option<Uuid> {
    player.map(PlayerId::as_uuid)
}

fn id_map(pairs: impl Iterator<Item = (PlayerId, Option<PlayerId>)>) -> Value {
    Value::Object(
        pairs
            .map(|(key, value)| (key.as_uuid().to_string(), json!(uuid(value))))
            .collect::<Map<String, Value>>(),
    )
}

fn votes_json(votes: &BTreeMap<PlayerId, Option<PlayerId>>) -> Value {
    id_map(votes.iter().map(|(voter, target)| (*voter, *target)))
}

fn seer_check_json(check: SeerResult) -> Value {
    json!({
        "target": check.target.as_uuid(),
        "alignment": match check.alignment {
            Alignment::Good => "good",
            Alignment::Evil => "evil",
            Alignment::Unknown => "unknown",
        },
    })
}

fn detective_check_json(check: DetectiveResult) -> Value {
    json!({
        "targets": check.targets.map(PlayerId::as_uuid),
        "same_side": check.same_side,
    })
}

fn deaths_json(deaths: &[Death]) -> Value {
    Value::Array(
        deaths
            .iter()
            .map(|death| {
                json!({
                    "player": death.player.as_uuid(),
                    "cause": death_cause_name(death.cause),
                })
            })
            .collect(),
    )
}

fn death_cause_name(cause: DeathCause) -> &'static str {
    match cause {
        DeathCause::Bitten => "bitten",
        DeathCause::Poisoned => "poisoned",
        DeathCause::Heartbreak => "heartbreak",
        DeathCause::Shot => "shot",
        DeathCause::Lynched => "lynched",
        DeathCause::Trapped => "trapped",
        DeathCause::HolyWater => "holy_water",
    }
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
        Role::HalfWolf => "half_wolf",
        Role::Fool => "fool",
        Role::Traitor => "traitor",
        Role::BearTamer => "bear_tamer",
        Role::Elder => "elder",
        Role::Piper => "piper",
        Role::BeastHunter => "beast_hunter",
        Role::Headhunter => "headhunter",
        Role::Detective => "detective",
        Role::WolfShaman => "wolf_shaman",
        Role::AlphaWolf => "alpha_wolf",
        Role::Priest => "priest",
    }
}

fn winner_name(winner: Winner) -> &'static str {
    match winner {
        Winner::Village => "village",
        Winner::Werewolves => "werewolves",
        Winner::Lovers => "lovers",
        Winner::Fool => "fool",
        Winner::Piper => "piper",
        Winner::Headhunter => "headhunter",
    }
}

fn end_reason_name(reason: EndReason) -> &'static str {
    match reason {
        EndReason::Rules => "rules",
        EndReason::Moderator => "moderator",
    }
}

fn moderator_mode_name(mode: ModeratorMode) -> &'static str {
    match mode {
        ModeratorMode::HostPlays => "host_plays",
        ModeratorMode::HostSpectates => "host_spectates",
        ModeratorMode::Auto => "auto",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_event_keeps_actions_and_causes() {
        let (wolf, victim) = (PlayerId::generate(), PlayerId::generate());
        let (kind, data) = event_json(&LogEntry::NightResolved {
            night: 2,
            guard_target: None,
            trap_target: None,
            hunter_target: None,
            wolf_choices: BTreeMap::from([(wolf, victim)]),
            bitten: Some(victim),
            second_bitten: None,
            witch_saved: false,
            witch_poison: None,
            hexed: Some(victim),
            seer_check: Some(SeerResult {
                target: wolf,
                alignment: Alignment::Evil,
            }),
            detective_check: Some(DetectiveResult {
                targets: [wolf, victim],
                same_side: false,
            }),
            turned: None,
            elder_survived: None,
            bear_growl: true,
            charmed: vec![victim],
            trapped_wolf: None,
            trap_saved: None,
            suspicions: BTreeMap::from([(victim, wolf)]),
            deaths: vec![Death {
                player: victim,
                cause: DeathCause::Bitten,
            }],
        });
        assert_eq!(kind, "night_resolved");
        assert_eq!(
            data,
            json!({
                "night": 2,
                "guard_target": null,
                "trap_target": null,
                "hunter_target": null,
                "wolf_choices": { wolf.as_uuid().to_string(): victim.as_uuid() },
                "bitten": victim.as_uuid(),
                "second_bitten": null,
                "witch_saved": false,
                "witch_poison": null,
                "hexed": victim.as_uuid(),
                "seer_check": { "target": wolf.as_uuid(), "alignment": "evil" },
                "detective_check": { "targets": [wolf.as_uuid(), victim.as_uuid()], "same_side": false },
                "turned": null,
                "elder_survived": null,
                "bear_growl": true,
                "charmed": [victim.as_uuid()],
                "trapped_wolf": null,
                "trap_saved": null,
                "deaths": [ { "player": victim.as_uuid(), "cause": "bitten" } ],
            })
        );
    }

    #[test]
    fn elder_events_keep_survival_and_lost_powers() {
        let (wolf, elder) = (PlayerId::generate(), PlayerId::generate());
        let (_, night) = event_json(&LogEntry::NightResolved {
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
        });
        assert_eq!(night["elder_survived"], json!(elder.as_uuid()));
        let (_, vote) = event_json(&LogEntry::VoteResolved {
            day: 1,
            votes: BTreeMap::from([(wolf, Some(elder))]),
            lynched: Some(elder),
            powers_lost: true,
            deaths: vec![Death {
                player: elder,
                cause: DeathCause::Lynched,
            }],
        });
        assert_eq!(vote["powers_lost"], true);
    }

    #[test]
    fn vote_event_keeps_blank_votes() {
        let (a, b) = (PlayerId::generate(), PlayerId::generate());
        let (kind, data) = event_json(&LogEntry::VoteResolved {
            day: 1,
            votes: BTreeMap::from([(a, Some(b)), (b, None)]),
            lynched: None,
            powers_lost: false,
            deaths: Vec::new(),
        });
        assert_eq!(kind, "vote_resolved");
        assert_eq!(
            data["votes"],
            json!({ a.as_uuid().to_string(): b.as_uuid(), b.as_uuid().to_string(): null })
        );
        assert_eq!(data["lynched"], Value::Null);
    }

    #[test]
    fn holy_water_event_keeps_the_priest_the_target_and_the_deaths() {
        let (priest, wolf) = (PlayerId::generate(), PlayerId::generate());
        let (kind, data) = event_json(&LogEntry::HolyWater {
            day: 1,
            priest,
            target: wolf,
            deaths: vec![Death {
                player: wolf,
                cause: DeathCause::HolyWater,
            }],
        });
        assert_eq!(kind, "holy_water");
        assert_eq!(
            data,
            json!({
                "day": 1,
                "priest": priest.as_uuid(),
                "target": wolf.as_uuid(),
                "deaths": [{ "player": wolf.as_uuid(), "cause": "holy_water" }],
            })
        );
    }

    #[test]
    fn headhunter_target_event_keeps_the_target() {
        let target = PlayerId::generate();
        let (kind, data) = event_json(&LogEntry::HeadhunterTarget { target });
        assert_eq!(kind, "headhunter_target");
        assert_eq!(data, json!({ "target": target.as_uuid() }));
    }
}
