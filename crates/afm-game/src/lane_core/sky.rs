//! The sky over your seat's town (the Rive scenes' feed, `docs/reference/how-it-works/rive.md`):
//! today's date and your local hour, and the weather the world draws for
//! that town at that hour. It only reads: the same `weather_in` the games
//! and the practice week draw from, so a scene shows what a game would play in.

use afm_engine::calendar::Level;
use afm_engine::calendar::weather::{Severe, weather_in};
use afm_engine::world::World;
use serde_json::{Value, json};

/// Your seat's town: state index, state code and town, or none (no seat, or
/// a league with no town table).
fn town(w: &World) -> Option<(usize, String, String)> {
    let (level, t) = w.seat_team()?;
    match level {
        Level::College => {
            let p = w.programs.get(t)?;
            Some((p.state, w.states[p.state].code.clone(), p.city.clone()))
        }
        Level::HighSchool => {
            let h = w.high_schools.get(t)?;
            Some((h.state, w.states[h.state].code.clone(), h.town.clone()))
        }
        Level::Nfl => {
            let (town, code) = afm_engine::world::finance::nfl::city(w, t, w.year);
            let code = if code.is_empty() { "NY".to_string() } else { code };
            Some((afm_engine::world::geo::state_index(&code)?, code, town))
        }
        _ => None,
    }
}

/// `{ month, day, hour, minute, weekday, season, weather }`: the date and
/// hour on your local clock, and `weather` (null where the seat has no
/// town): `temp` in degrees Fahrenheit, `wind` in mph, `rain`, `snow`,
/// `lightning` and `severe` ("hurricane", "blizzard" or null).
pub fn sky(w: &World) -> Value {
    let now = w.local_now();
    let hour = (now.minute / 60).min(23);
    let weather = town(w).map(|(state, code, town)| {
        let x = weather_in(w.options.seed as u64, state, &code, &town, now.date, u32::from(hour));
        json!({
            "place": town,
            "temp": x.temperature.round(),
            "wind": x.wind.round(),
            "rain": x.rain,
            "snow": x.snow,
            "lightning": x.lightning,
            "severe": x.severe.map(|s| match s {
                Severe::Hurricane => "hurricane",
                Severe::Blizzard => "blizzard",
            }),
        })
    });
    json!({
        "month": now.date.month(),
        "day": now.date.day(),
        "hour": hour,
        "minute": now.minute % 60,
        "weekday": format!("{:?}", now.date.weekday()),
        "season": w.year,
        "weather": weather,
    })
}
