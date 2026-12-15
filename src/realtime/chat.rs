use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ChatPhrase {
    NotWolf,
    TrustMe,
    IAmHuman,
    Crying,
    Suspicious,
    Liar,
    WhySilent,
    ShowProof,
    Agree,
    HoldVote,
    HurryUp,
    Laughing,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrases_use_protocol_ids_both_ways() {
        let cases = [
            (ChatPhrase::NotWolf, "not_wolf"),
            (ChatPhrase::TrustMe, "trust_me"),
            (ChatPhrase::IAmHuman, "i_am_human"),
            (ChatPhrase::Crying, "crying"),
            (ChatPhrase::Suspicious, "suspicious"),
            (ChatPhrase::Liar, "liar"),
            (ChatPhrase::WhySilent, "why_silent"),
            (ChatPhrase::ShowProof, "show_proof"),
            (ChatPhrase::Agree, "agree"),
            (ChatPhrase::HoldVote, "hold_vote"),
            (ChatPhrase::HurryUp, "hurry_up"),
            (ChatPhrase::Laughing, "laughing"),
        ];
        for (phrase, id) in cases {
            let value = serde_json::to_value(phrase).expect("serialize được");
            assert_eq!(value, id);
            assert_eq!(
                serde_json::from_value::<ChatPhrase>(value).expect("parse được"),
                phrase
            );
        }
    }
}
