//! The counts on screen (sanity check O4): each screen that shows how many
//! men are on a roster, how many places are taken under the limit or how
//! many are in a class reads the engine's one function for that kind of
//! count (`afm_engine::world::counts`) and hands the screen its number with
//! the words that say what it counts. A screen never filters a roster or
//! the world's people to count them itself.
//!
//! Every count reaches the screen as `{ n, label, words, ... }`: `n` the
//! number, `label` what it counts without the number ("on the roster",
//! "roster places taken for 2027"), `words` the two together with its parts.

use afm_engine::positions::Position;
use afm_engine::world::World;
use afm_engine::world::counts::{self, Class, Places, PlacesLeft, RosterCount};
use afm_engine::world::folk::Team;
use afm_engine::world::under_limit;
use serde_json::{Value, json};

use crate::views::TeamRef;

/// The engine's team for a screen's team.
pub fn team(t: TeamRef) -> Team {
    match t {
        TeamRef::Nfl(i) => Team::Nfl(i),
        TeamRef::College(i) => Team::College(i),
        TeamRef::HighSchool(i) => Team::High(i),
        TeamRef::Other(i) => Team::Other(i),
    }
}

/// A roster counted (`counts::roster_count`): everyone on the books, the
/// men still playing for the team, and the parts.
pub fn roster_json(c: &RosterCount) -> Value {
    json!({
        "n": c.on,
        "label": c.label(),
        "words": c.words(),
        "done": c.done,
        "portal": c.portal,
        "playing_on": c.playing_on(),
        "parts": c.parts().into_iter().map(|(n, t)| json!({ "n": n, "label": t })).collect::<Vec<_>>(),
        "nfl": c.nfl,
    })
}

/// A team's roster counted, for a screen.
pub fn roster_of(w: &World, t: TeamRef) -> Value {
    roster_json(&counts::roster_count(w, team(t)))
}

/// Places under the limit (`counts::places_used`, `counts::places_next`).
pub fn places_json(p: &Places) -> Value {
    json!({
        "n": p.used,
        "of": p.limit,
        "open": p.open(),
        "over": p.over(),
        "season": p.season,
        "whole": p.whole,
        "next": p.of == counts::PlacesFor::NextFall,
        "committed": p.committed,
        "planned": p.planned,
        "after_planned": p.after_planned(),
        "label": p.label(),
        "words": p.words(),
    })
}

/// A college program's roster count, the one every page leads with
/// (`under_limit::headline`): its places in the season that matters today,
/// where they stand against the limit in words, and why the limit is what
/// it is. The Roster count page takes it apart (`lane_roster_count`).
pub fn head_json(w: &World, j: usize) -> Value {
    let p = under_limit::headline(w, j);
    let l = under_limit::limit(w, j, p.season);
    let mut v = places_json(&p);
    v["standing"] = json!(under_limit::standing(&p, l.rule));
    v["why"] = json!(l.why);
    v
}

/// A recruiting class (`counts::class`).
pub fn class_json(c: &Class) -> Value {
    json!({
        "n": c.total(),
        "year": c.year,
        "committed": c.committed(),
        "signed": c.signed(),
        "enrolled": c.enrolled(),
        "walk_ons": c.walk_ons(),
        "early": c.early,
        "offers_out": c.offers_out(),
        "offers_words": offers_words(c.offers_out()),
        "label": c.label(),
        "words": c.words(),
        "parts": c.parts().into_iter().map(|(n, t)| json!({ "n": n, "label": t })).collect::<Vec<_>>(),
    })
}

/// A class's offers out in words: "12 offers out, not yet answered".
pub fn offers_words(n: usize) -> String {
    match n {
        0 => "No offers out".to_string(),
        1 => "1 offer out, not yet answered".to_string(),
        n => format!("{n} offers out, not yet answered"),
    }
}

/// The class's places still open, your staff's estimate
/// (`counts::places_left`).
pub fn left_json(l: &PlacesLeft) -> Value {
    json!({
        "n": l.open,
        "year": l.year,
        "label": l.label(),
        "words": l.words(),
        "planned": l.planned,
        "by_pos": Position::ALL.iter().map(|p| json!({ "pos": p.name(), "n": l.at[p.index()] })).collect::<Vec<_>>(),
    })
}

/// Your class today as the handbook and a new program's page say it: the
/// commitments to the class signing next, and the signees not yet on
/// campus, who arrive next fall (in the spring, after signing day, that is
/// the class before the one signing next).
pub fn commits_and_signees(w: &World, j: usize) -> (usize, usize) {
    let next = counts::class(w, j, afm_engine::world::front_office::college::next_class(w));
    let fall = counts::next_fall(w);
    let signed = if fall == next.year { next.signed() } else { counts::class(w, j, fall).signed() };
    (next.committed(), signed)
}
