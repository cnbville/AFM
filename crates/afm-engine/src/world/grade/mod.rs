//! The combined draft grade (Cain, 2026-12-24/25): what a college player did,
//! read off his film and his stat line, against whom, at what level, his
//! test day, his age and his awards, added up with fixed weights that were
//! learned from trial games. 60 is the average man who might be drafted at
//! his position, 3 points are one spread among them. It is not the game's
//! overall and must never be shown as one. It grades the draft while the
//! observed draft is on (`observed::on`): in every Open development career
//! from its start ([`start`]), and in one begun before the grade was part of
//! the game from the end of its next draft ([`draft_over`]). A standard
//! career never reads it.
//! The spec, every weight and how it was tested are in the project folder
//! (`afm/draft-grade/tests/build/grade-spec.md`); how the game uses it is in
//! `docs/reference/how-it-works/draft.md`, "The combined draft grade".
//!
//! Cain's rule: "Under no circumstances reintroduce hidden ceilings,
//! potential, true overall or hidden attributes into draft evaluation,
//! including indirect calculations and fallbacks." So the parts are kept
//! apart, and only one of them ever sees a person:
//!
//! - `formula`: a card in, a grade out; the tables.
//! - `duels`: who beat whom, everywhere at once.
//! - `film`: what every snap of a season came to.
//! - `season`: what a career keeps of it, in the save.
//! - `cards`: a man's card from what anyone can see. The one door.
//! - `prices`: what a grade goes for, by its place at its position.
//! - `board`: the public's read of a class and each club's own.

pub mod board;
pub mod cards;
pub mod duels;
pub mod film;
pub mod formula;
#[cfg(test)]
mod golden;
pub mod prices;
pub mod season;
pub mod skills;

pub use cards::Past;
pub use formula::{Grade, Parts};
pub use season::Store;

use super::World;
use super::scouting::Kind;
use super::scouting::file::tests;

/// Whether this world's draft reads the combined grade.
pub fn on(w: &World) -> bool {
    super::observed::on(w)
}

/// This world's draft reads the combined grade from today: whoever the
/// public has a read on is read again by what he has done, and so are the
/// lists the clubs' scouts work from.
pub(crate) fn start(w: &mut World) {
    if on(w) {
        return;
    }
    w.options.observed_draft = true;
    board::read_again(w);
    super::pro::scout_year::lists_again(w);
}

/// Draft day of a draft year, for an age: the grade reads years on that day.
pub(crate) fn draft_day(year: i32) -> crate::calendar::Date {
    crate::calendar::Date::ymd(year, 4, 24)
}

/// The men here test today: what each of them runs, jumps, lifts and
/// measures goes on his card. A man tests once.
pub(crate) fn test_day(w: &mut World, who: &[usize], kind: Kind) {
    if !on(w) {
        return;
    }
    let year = w.year;
    for &i in who {
        let p = &w.people[i].player;
        w.draft_film
            .marks
            .entry(p.id)
            .or_insert_with(|| cards::marks(&tests(p, kind, year), &crate::body::body_now(p)));
    }
}

/// The men of a class who tested before their marks were kept (a career
/// whose draft was switched on in the spring): the clubs' files say who has
/// and where.
pub(crate) fn tested_before(w: &mut World, people: &[usize]) {
    let left: Vec<usize> =
        people.iter().copied().filter(|&i| !w.draft_film.marks.contains_key(&w.people[i].player.id)).collect();
    for kind in [Kind::Combine, Kind::ProDay] {
        let here: Vec<usize> =
            left.iter().copied().filter(|&i| super::pro::scouts::tested(w, i) == Some(kind)).collect();
        test_day(w, &here, kind);
    }
}

/// The draft is over: its class's test days go, and its boards join the ones
/// that say what a typical class looks like. An Open development career from
/// before the combined grade was part of the game takes it up here, so no
/// draft changes its scale halfway and the next season is filmed whole.
pub(crate) fn draft_over(w: &mut World) {
    w.draft_film.marks.clear();
    w.draft_film.market.close();
    if w.open_development() {
        start(w);
    }
}

/// One of the grade's data files as shipped, or the one of that name in the
/// folder a check tries in its place (`AFM_GRADE=<folder>`; trial tooling
/// only).
pub(crate) fn data(name: &str, shipped: &'static str) -> std::borrow::Cow<'static, str> {
    #[cfg(feature = "debug")]
    if let Some(s) =
        std::env::var_os("AFM_GRADE").and_then(|d| std::fs::read_to_string(std::path::Path::new(&d).join(name)).ok())
    {
        return s.into();
    }
    let _ = name;
    shipped.into()
}

/// A size of the grade's draft, or what a check tries in its place
/// (`AFM_DRAFT_TRY="LOOK=3.2,NEED=0.2"`; trial tooling only).
pub(crate) fn size(name: &str, as_is: f64) -> f64 {
    #[cfg(feature = "debug")]
    {
        use std::collections::HashMap;
        static TRIED: std::sync::OnceLock<HashMap<String, f64>> = std::sync::OnceLock::new();
        let tried = TRIED.get_or_init(|| {
            let v = std::env::var("AFM_DRAFT_TRY").unwrap_or_default();
            v.split(',')
                .filter_map(|x| x.split_once('='))
                .filter_map(|(k, x)| Some((k.to_string(), x.parse().ok()?)))
                .collect()
        });
        if let Some(&x) = tried.get(name) {
            return x;
        }
    }
    let _ = name;
    as_is
}
