//! Your men's five-season forecasts beside the game (Cain, 2026-12-13: no
//! delay). Once a day, while the sandbox truth switch is on, the roster's
//! forecasts are worked out on a thread of their own from a copy of what
//! they need (`afm_engine::world::forecast`), and kept here. The player page
//! and the squad's Development view only read what is kept: a page never
//! waits on the copies, and the world never waits either.
//!
//! The work runs again when the day, the roster or the career changes;
//! a change you make to his plan today shows in tomorrow's forecast.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use afm_engine::world::forecast::{self, Forecast, Input};
use afm_engine::world::norms::Rated;
use afm_engine::world::{DayKey, World};
use serde_json::{Value, json};

use crate::{Game, Reply};

/// What starts a new run: the career, the day (and your edits that day,
/// `World::moment`) and the roster.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Key {
    career: (u32, i32),
    day: DayKey,
    roster: u64,
}

#[derive(Default)]
pub struct Store {
    /// The key of the kept forecasts, and of the run in flight.
    kept: Option<Key>,
    running: Option<Key>,
    by_id: HashMap<u32, Forecast>,
    /// The day they were made and how long the run took.
    made: Option<afm_engine::calendar::Date>,
    seconds: f64,
}

pub type Shared = Arc<Mutex<Store>>;

fn key(w: &World) -> Option<Key> {
    let c = w.career.as_ref()?;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &i in forecast::roster_ids(w).iter() {
        h = (h ^ i as u64).wrapping_mul(0x100_0000_01b3);
    }
    Some(Key { career: (c.seed, c.started.0), day: w.moment(), roster: h })
}

/// The inputs for your roster: your level's marks and his position's key
/// ratings, as the squad boards read them.
pub fn inputs(w: &World) -> Vec<Input> {
    let Some(t) = crate::views::mine(w) else { return Vec::new() };
    let marks = |pos| crate::lane_squadboards::marks(w, t, pos, Rated::Overall).map(|m| (m.backup, m.starter));
    forecast::inputs(w, &marks, &crate::lane_squadboards::key_attrs)
}

/// Works out every input's forecast on this thread.
pub fn work(inputs: &[Input]) -> HashMap<u32, Forecast> {
    inputs.iter().map(|x| (x.id, forecast::run(x))).collect()
}

/// Starts a run beside the game when the kept forecasts are out of date
/// and none is in flight.
fn kick(store: &Shared, w: &World) {
    let Some(k) = key(w) else { return };
    {
        let Ok(mut s) = store.lock() else { return };
        if s.kept == Some(k) || s.running.is_some() {
            return;
        }
        s.running = Some(k);
    }
    let made = w.today;
    let ins = inputs(w);
    let shared = store.clone();
    let spawned = std::thread::Builder::new().name("forecast".into()).spawn(move || {
        let t = Instant::now();
        let out = work(&ins);
        if let Ok(mut s) = shared.lock() {
            // A forecast for another career than the one now open is never
            // kept over it (a new career or load bumps the key anyway).
            s.by_id = out;
            s.kept = Some(k);
            s.running = None;
            s.made = Some(made);
            s.seconds = t.elapsed().as_secs_f64();
        }
    });
    if spawned.is_err()
        && let Ok(mut s) = store.lock()
    {
        s.running = None;
    }
}

fn band(b: &forecast::Band) -> Value {
    json!({ "low": b.low.round(), "mid": b.mid.round(), "high": b.high.round() })
}

fn pct(x: Option<f32>) -> Value {
    x.map_or(Value::Null, |v| json!((v * 100.0).round()))
}

/// One player's forecast for his page.
fn page(f: &Forecast, s: &Store) -> Value {
    json!({
        "made": s.made.map(|d| d.to_string()),
        "copies": forecast::COPIES,
        "seconds": s.seconds,
        "now": { "overall": f.overall_now.round(), "keys": f.keys.iter().zip(&f.keys_now).map(|(a, v)| json!({ "label": a.label(), "v": v.round() })).collect::<Vec<_>>() },
        "marks": { "backup": f.backup_mark.map(|v| v.round()), "starter": f.starter_mark.map(|v| v.round()) },
        "seasons": f.seasons.iter().map(|x| json!({
            "year": x.year,
            "age": x.age,
            "overall": band(&x.overall),
            "keys": x.keys.iter().map(band).collect::<Vec<_>>(),
            "backup": pct(x.backup),
            "starter": pct(x.starter),
            "gone": x.gone,
        })).collect::<Vec<_>>(),
    })
}

/// His squad row's cell: his overall five seasons on, and the first season
/// most of his copies are at starter level.
fn cell(f: &Forecast) -> Value {
    let last = f.seasons.last();
    let first_starter = f.seasons.iter().find(|x| x.starter.is_some_and(|v| v >= 0.5)).map(|x| x.year);
    json!({
        "mid": last.map(|x| x.overall.mid.round()),
        "low": last.map(|x| x.overall.low.round()),
        "high": last.map(|x| x.overall.high.round()),
        "year": last.map(|x| x.year),
        "starter": last.and_then(|x| x.starter).map(|v| (v * 100.0).round()),
        "starter_by": first_starter,
        "now": f.overall_now.round(),
    })
}

/// After every command: start the day's run when it's due, and put the kept
/// forecasts on the player page and the squad's rows. Nothing while the
/// truth switch is off.
pub fn after(g: &mut Game, cmd: &str, r: &mut Reply) {
    let Some(w) = g.world.as_ref() else { return };
    if !w.truth_on() {
        return;
    }
    kick(&g.forecast, w);
    let Ok(v) = r.as_mut() else { return };
    let Ok(s) = g.forecast.lock() else { return };
    let fresh = s.kept.is_some();
    match cmd {
        "profile" => {
            let Some(id) = v.get("id").and_then(Value::as_u64) else { return };
            let mine = forecast::roster_ids(w).contains(&(id as u32));
            if !mine {
                return;
            }
            v["forecast"] = match s.by_id.get(&(id as u32)) {
                Some(f) => page(f, &s),
                None => json!({ "pending": true, "made": s.made.map(|d| d.to_string()), "fresh": fresh }),
            };
        }
        "squad" => {
            v["forecast_on"] = json!(true);
            if let Some(rows) = v.get_mut("rows").and_then(Value::as_array_mut) {
                for row in rows {
                    let Some(id) = row.get("id").and_then(Value::as_u64) else { continue };
                    if let Some(f) = s.by_id.get(&(id as u32)) {
                        row["forecast"] = cell(f);
                    }
                }
            }
        }
        _ => {}
    }
}

/// `forecast_status`: whether the day's run is kept or in flight.
pub fn status(g: &Game) -> Reply {
    let s = g.forecast.lock().map_err(|_| "The forecasts are broken.")?;
    Ok(json!({
        "kept": s.by_id.len(),
        "running": s.running.is_some(),
        "made": s.made.map(|d| d.to_string()),
        "seconds": s.seconds,
    }))
}

/// Waits for a run in flight (tests and tools only).
pub fn wait(g: &Game) {
    for _ in 0..6000 {
        if g.forecast.lock().map(|s| s.running.is_none()).unwrap_or(true) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use afm_engine::world::seat::{Job, You};
    use afm_engine::world::{World, WorldOptions};

    fn you() -> You {
        let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
        serde_json::from_value(serde_json::json!({
            "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
            "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
            "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
            "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
            "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
        }))
        .unwrap()
    }

    /// A tiny world with your career at the NFL club with the most men.
    fn club() -> World {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let t = (0..w.clubs.len())
            .filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year))
            .max_by_key(|&t| w.clubs[t].roster.len())
            .unwrap();
        w.start_career(&you(), Job::Nfl(t), 7);
        w
    }

    /// Every store's fingerprint, as the world log checks a world.
    fn print(w: &World) -> Vec<(&'static str, String)> {
        afm_engine::world::wlog::why::fingerprints(w)
    }

    /// The same day gives the same forecast, its bands are in order, and a
    /// world that forecast every day has every store's fingerprint of the
    /// world that never did. Prints the time a man takes on one core.
    #[test]
    fn forecasts_repeat_and_leave_the_world_alone() {
        let mut a = club();
        let mut b = club();
        assert_eq!(print(&a), print(&b), "two worlds from the same seed match");
        let ins = super::inputs(&a);
        assert!(ins.len() >= 40, "{} men", ins.len());
        let t = std::time::Instant::now();
        let one = super::work(&ins);
        let took = t.elapsed().as_secs_f64();
        eprintln!(
            "forecast: {} men in {:.2} s on one core, {:.1} ms a man",
            ins.len(),
            took,
            1000.0 * took / ins.len() as f64
        );
        assert_eq!(one, super::work(&super::inputs(&a)), "the same day, the same forecast");
        for f in one.values() {
            assert_eq!(f.seasons.len(), super::forecast::SEASONS);
            for s in &f.seasons {
                assert!(s.overall.low <= s.overall.mid && s.overall.mid <= s.overall.high);
                let (bk, st) = (s.backup.unwrap_or(0.0), s.starter.unwrap_or(0.0));
                assert!(st <= bk && bk <= 1.0);
            }
        }
        assert_eq!(print(&a), print(&b), "a forecast changed the world on the day");
        for _ in 0..3 {
            let _ = super::work(&super::inputs(&a));
            a.advance_day();
            b.advance_day();
        }
        assert_eq!(print(&a), print(&b), "a forecast changed the world");
    }

    /// With the truth switch on, a command starts the day's run beside the
    /// game, the page reads it once it's kept, and nothing is sent with the
    /// switch off.
    #[test]
    fn the_page_reads_the_kept_forecast_only_in_truth() {
        let home = std::env::temp_dir().join(format!("afm-forecast-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let mut g = crate::Game::new(home);
        g.world = Some(club());
        let id = super::forecast::roster_ids(g.world.as_ref().unwrap())[0];
        let off = g.call("profile", &serde_json::json!({ "id": id })).unwrap();
        assert!(off.get("forecast").is_none(), "no forecast with the switch off");
        g.world.as_mut().unwrap().set_sandbox_switch(afm_engine::world::sandbox::Switch::Truth, true);
        let _ = g.call("profile", &serde_json::json!({ "id": id })).unwrap();
        super::wait(&g);
        let on = g.call("profile", &serde_json::json!({ "id": id })).unwrap();
        let f = &on["forecast"];
        assert_eq!(f["seasons"].as_array().map(|v| v.len()), Some(super::forecast::SEASONS), "{f}");
        let sq = g.call("squad", &serde_json::json!({})).unwrap();
        assert_eq!(sq["forecast_on"], serde_json::json!(true));
        assert!(sq["rows"].as_array().unwrap().iter().any(|r| r["forecast"]["mid"].is_number()));
    }
}
