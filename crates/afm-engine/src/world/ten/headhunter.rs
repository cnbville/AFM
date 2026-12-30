use super::archetype::{Gift, Kind, Step};
use super::sizes;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Hunter {}

pub static KIND: Kind = Kind { key: "headhunter", name: "Headhunter", line: "", strong: "", price: "", like: "", start: sizes::HEADHUNTER_START, gifts: [&FIRST_CALL, &FIRST_CALL] };
pub static FIRST_CALL: Gift = Gift { key: "first_call", name: "First Call", line: "", steps: [const { Step { college: "", nfl: "", earn_college: "", earn_nfl: "" } }; 3] };
