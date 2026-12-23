//! Lane commands: views (docs/final-build/plan.md). `call` answers the
//! commands this lane owns and returns None for any other.
//!
//! The film room (later extras topics 2 and 3, screens topic 12): one of
//! your kept games played again from its seed with frames on, kept only
//! while you watch it, and handed to the 2D and 3D views a snap at a time.
//! A period of your practice is watched the same way (training topic 8).

mod film;
pub mod numbers;
mod venue;

use std::sync::Mutex;

use afm_engine::world::seat::FilmMark;
use serde_json::{Value, json};

use crate::lane_training::days::Period;
use crate::{Game, Reply};

pub use film::Film;

/// The film being watched (one game at a time; freed when you leave).
static FILM: Mutex<Option<Film>> = Mutex::new(None);
/// The game you are playing live, as far as it has gone: built again when
/// you have answered since (your answers so far are its key).
static LIVE: Mutex<Option<(LiveKey, Film)>> = Mutex::new(None);

/// The week of practice being watched, by its Monday and its film.
static PRACTICE: Mutex<Option<((i32, u64), Film)>> = Mutex::new(None);

type LiveKey = (u32, [usize; 2], usize, u32);

fn game_index(args: &Value) -> Result<usize, String> {
    args.get("index").and_then(Value::as_u64).map(|v| v as usize).ok_or_else(|| "Missing index.".to_string())
}

/// The film of one of your games, played again if it isn't the one open.
fn with_film<T>(game: &Game, k: usize, f: impl FnOnce(&Film) -> Result<T, String>) -> Result<T, String> {
    let w = game.world.as_ref().ok_or("No world is loaded.")?;
    let g = w.seat_games().get(k).ok_or("That game is not kept.")?;
    let key = (g.date.0 as u32, g.teams);
    let mut slot = FILM.lock().map_err(|_| "The film room is busy.".to_string())?;
    if slot.as_ref().is_none_or(|x| x.key != key) {
        *slot = None;
        *slot = Some(Film::open(w, g)?);
    }
    f(slot.as_ref().unwrap())
}

/// The live game's film, played again only when the game has moved on.
fn with_live<T>(
    game: &Game,
    f: impl FnOnce(&Film, &afm_engine::world::World) -> Result<T, String>,
) -> Result<T, String> {
    let w = game.world.as_ref().ok_or("No world is loaded.")?;
    let l = w.live.as_ref().ok_or("No game is being played.")?;
    let key: LiveKey = (l.date.0 as u32, l.teams, l.game.ctl.inputs.len(), l.game.ctl.frontier);
    let mut slot = LIVE.lock().map_err(|_| "The film room is busy.".to_string())?;
    if slot.as_ref().is_none_or(|x| x.0 != key) {
        *slot = None;
        *slot = Some((key, Film::open_live(w)?));
    }
    f(&slot.as_ref().unwrap().1, w)
}

/// A period of one of your practices that is over, with its week's film.
fn with_practice<T>(
    game: &Game,
    args: &Value,
    f: impl FnOnce(&Film, &afm_engine::world::World, &Period) -> Result<T, String>,
) -> Result<T, String> {
    use std::hash::{Hash, Hasher};
    let w = game.world.as_ref().ok_or("No world is loaded.")?;
    let day = args.get("day").and_then(Value::as_i64).ok_or("Missing day.")? as i32;
    let at = args.get("period").and_then(Value::as_u64).ok_or("Missing period.")? as usize;
    let p = Period::find(w, day, at).ok_or("Your staff charted no snaps in that period.")?;
    let mut h = std::hash::DefaultHasher::new();
    p.week.film.hash(&mut h);
    let key = (p.week.monday.0, h.finish());
    let mut slot = PRACTICE.lock().map_err(|_| "The film room is busy.".to_string())?;
    if slot.as_ref().is_none_or(|x| x.0 != key) {
        *slot = None;
        *slot = Some((key, Film::open_practice(w, p.week)?));
    }
    f(&slot.as_ref().unwrap().1, w, &p)
}

fn plays_arg(args: &Value) -> Vec<u32> {
    args.get("n")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).map(|v| v as u32).collect())
        .unwrap_or_default()
}

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    Some(match cmd {
        // The film's index: teams, venue, players, every play and its tags.
        "film" => (|| {
            let k = game_index(args)?;
            let w = game.world.as_ref().ok_or("No world is loaded.")?;
            let g = w.seat_games().get(k).ok_or("That game is not kept.")?;
            with_film(game, k, |f| Ok(f.index(w, Some(k), &g.marks)))
        })(),
        // One snap's frames, in the stadium's frame.
        "film_play" => (|| {
            let k = game_index(args)?;
            let n = args.get("n").and_then(Value::as_u64).ok_or("Missing play.")? as u32;
            with_film(game, k, |f| f.play(n))
        })(),
        // Several snaps at once (a cut-up loads ahead).
        "film_plays" => (|| {
            let k = game_index(args)?;
            let ns = plays_arg(args);
            with_film(game, k, |f| Ok(Value::Array(ns.iter().filter_map(|&n| f.play(n).ok()).collect())))
        })(),
        // The game you are playing live: the index of every snap so far, and
        // their film (the 2D view of the snap just played, and any before).
        "film_live" => with_live(game, |f, w| Ok(f.index(w, None, &[]))),
        "film_live_plays" => {
            let ns = plays_arg(args);
            with_live(game, |f, _| Ok(Value::Array(ns.iter().filter_map(|&n| f.play(n).ok()).collect())))
        }
        // Your position coaches' grade sheet for the whole game.
        "film_grades" => (|| {
            let k = game_index(args)?;
            with_film(game, k, |f| Ok(f.grade_sheet()))
        })(),
        "film_live_grades" => with_live(game, |f, _| Ok(f.grade_sheet())),
        // A period of a practice that is over (training topic 8): its
        // charted snaps, their film and its grade sheet.
        "film_practice" => with_practice(game, args, |f, w, p| Ok(f.practice_index(w, p.log, p.date, &p.title()))),
        "film_practice_plays" => {
            let ns = plays_arg(args);
            with_practice(game, args, |f, _, p| {
                Ok(Value::Array(ns.iter().filter(|&&n| p.has(n)).filter_map(|&n| f.play(n).ok()).collect()))
            })
        }
        "film_practice_grades" => with_practice(game, args, |f, _, p| Ok(f.grade_sheet_of(|n| p.has(n)))),
        // Your drawings on the film, saved with the game.
        "film_marks" => (|| {
            let k = game_index(args)?;
            let marks: Vec<FilmMark> = args
                .get("marks")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|m| {
                            Some(FilmMark {
                                play: m.get("play")?.as_u64()? as u32,
                                t: m.get("t")?.as_f64()? as f32,
                                kind: m.get("kind")?.as_u64()?.min(3) as u8,
                                color: m.get("color")?.as_u64()?.min(3) as u8,
                                pts: m
                                    .get("pts")?
                                    .as_array()?
                                    .iter()
                                    .filter_map(|p| Some((p.get(0)?.as_f64()? as f32, p.get(1)?.as_f64()? as f32)))
                                    .take(400)
                                    .collect(),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let w = game.world.as_mut().ok_or("No world is loaded.")?;
            if !w.set_film_marks(k, marks) {
                return Err("That game is not kept.".into());
            }
            Ok(json!({ "saved": w.seat_games()[k].marks.len() }))
        })(),
        // Leaving the film room frees the film.
        "film_close" => {
            if let Ok(mut s) = FILM.lock() {
                *s = None;
            }
            if let Ok(mut s) = LIVE.lock() {
                *s = None;
            }
            if let Ok(mut s) = PRACTICE.lock() {
                *s = None;
            }
            Ok(json!({ "closed": true }))
        }
        _ => return None,
    })
}
