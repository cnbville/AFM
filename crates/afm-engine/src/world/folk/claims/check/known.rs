//! What a player of yours knows as he sits down with you, in words for the
//! talk mind's picture (talk arguments lane WA4 on the mind, 2026-12-20).
//!
//! WA4 checked each fact you typed to your player against what he knows:
//! his own season and a teammate's, your record, the program's titles and
//! draft picks, its young men at his spot (`roster`). Since lane MT2 his
//! one-on-ones run on his own mind, with no ear to read the fact and no
//! weighing after it, and his picture held none of those facts. The mind's
//! rules make a fact he wasn't given one he doesn't know, so "you had 900
//! yards last year" to a man who had 300 was a claim he couldn't check, and
//! a true one moved him no more than a false one.
//!
//! Now his picture holds what he knows, read by the same readers the check
//! uses, so his picture and `roster::check` agree on every fact: his
//! seasons (the one the screens show and the one before it, his starts only
//! where the check knows them), his position room's season, your team's
//! record this season and its last seasons with their titles, the
//! program's titles and draft picks with those at his spot, and last
//! season's young men at his spot. He weighs what you argue himself, as
//! the mind's rules have him do with what he knows. Nothing here is a want,
//! a stance or an order: plain facts, so nothing steers him toward a goal.

use super::recruit::young_record;
use super::roster::{Season, season_in};
use crate::game::stats::StatLine;
use crate::positions::Position;
use crate::world::World;
use crate::world::folk::claims::Alumni;
use crate::world::folk::claims::PICK_YEARS;
use crate::world::folk::claims::words::spot;
use crate::world::folk::{Team, facts};
use crate::world::records::Stat as Book;

/// The most teammates at his position whose season he is given, the most
/// games first. Proposed, not confirmed.
pub const ROOM_MATES: usize = 6;
/// His team's finished seasons he is given. Proposed, not confirmed.
pub const TEAM_SEASONS: usize = 3;

/// What player `i` of yours knows of his season, his room, your team and
/// the program, one fact a line. Empty for a man who isn't on your team.
pub fn player(w: &World, i: usize) -> Vec<String> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    if super::super::team_of(w, i) != Some(team) {
        return Vec::new();
    }
    let pos = w.people[i].player.position;
    let shown = w.season_shown(team.level());
    let mut out = Vec::new();
    for s in [shown, shown - 1] {
        if let Some(x) = season_in(w, team, i, s) {
            out.push(format!("Your {s} season: {}.", line_words(&x, pos)));
        }
    }
    // His room: the men at his position and what they did this season.
    let mut mates: Vec<(u32, String)> = roster(w, team)
        .iter()
        .copied()
        .filter(|&k| k != i && w.people[k].player.position == pos)
        .filter_map(|k| {
            let x = season_in(w, team, k, shown)?;
            (x.games > 0).then(|| (x.games, format!("{}: {}", w.people[k].name, line_words(&x, pos))))
        })
        .collect();
    mates.sort_by_key(|m| std::cmp::Reverse(m.0));
    if !mates.is_empty() {
        let room: Vec<String> = mates.into_iter().take(ROOM_MATES).map(|x| x.1).collect();
        out.push(format!("The other {}s on your team in {shown}: {}.", spot(pos), room.join("; ")));
    }
    // Your team: this season once it has a game, and its last seasons.
    let now = facts::record_now(w, team);
    let rows = facts::seasons(w, team, TEAM_SEASONS);
    if now.0 + now.1 > 0 && rows.last().is_none_or(|r| r.year < w.season_now()) {
        out.push(format!("Your team this season: {}-{}.", now.0, now.1));
    }
    if !rows.is_empty() {
        let seasons: Vec<String> = rows.iter().rev().map(facts::season_words).collect();
        out.push(format!("Your team's last seasons: {}.", seasons.join("; ")));
    }
    if let Team::College(j) = team {
        let p = &w.programs[j];
        let first = p.draft_picks.iter().filter(|x| x.1 == 1).count();
        let at = Alumni::get(w).recent(j, pos, w.year).count();
        out.push(format!(
            "The program's record: {} national titles, {} conference titles, {} players drafted into the NFL ({first} in the first round), {at} of them at your position group in the last {PICK_YEARS} drafts.",
            p.titles,
            p.conference_titles,
            p.draft_picks.len(),
        ));
        if let Some((last, young, started, played)) = young_record(w, j, pos, Some(i))
            && young > 0
        {
            out.push(format!(
                "In {last}, {young} freshmen and sophomores at your position here: {started} started and {played} played."
            ));
        }
    }
    out
}

/// Your team's roster.
fn roster(w: &World, team: Team) -> &[usize] {
    match team {
        Team::College(p) => &w.programs[p].roster,
        Team::High(h) => &w.high_schools[h].roster,
        _ => &[],
    }
}

/// A season's line in words, by what his position does, with every number
/// as a figure so he can say it: "11 games, 9 starts, 41 catches for 612
/// yards on 63 targets, 5 receiving touchdowns, a grade of 71".
fn line_words(s: &Season, pos: Position) -> String {
    use Position as P;
    if s.games == 0 {
        return "no games played".into();
    }
    let n = |k: Book| s.get(k);
    let mut out = vec![format!("{} games", s.games)];
    if let Some((_, starts)) = s.seen {
        out.push(format!("{starts} starts"));
    }
    let snaps = n(Book::SnapsOff) + n(Book::SnapsDef) + n(Book::SnapsSt);
    if snaps > 0.0 {
        out.push(format!("{} snaps", snaps.round()));
    }
    // Every number the check reads that he has, his position's first: a
    // linebacker with a catch knows he had one.
    let passing = [
        (Book::Cmp, "passes completed"),
        (Book::Att, "passes thrown"),
        (Book::PassYds, "passing yards"),
        (Book::PassTd, "touchdown passes"),
        (Book::Int, "interceptions thrown"),
        (Book::Sacked, "times sacked"),
    ];
    let running = [(Book::Rush, "carries"), (Book::RushYds, "rushing yards"), (Book::RushTd, "rushing touchdowns")];
    let catching = [
        (Book::Targets, "targets"),
        (Book::Rec, "catches"),
        (Book::RecYds, "receiving yards"),
        (Book::RecTd, "receiving touchdowns"),
        (Book::Drops, "drops"),
    ];
    let blocking = [(Book::SacksAllowed, "sacks allowed"), (Book::PressuresAllowed, "pressures allowed")];
    let defense = [
        (Book::Tackles, "tackles"),
        (Book::Tfl, "tackles for loss"),
        (Book::Sacks, "sacks"),
        (Book::Pressures, "pressures"),
        (Book::Ints, "interceptions"),
        (Book::Pbus, "passes broken up"),
        (Book::ForcedFumbles, "forced fumbles"),
    ];
    let kicking = [(Book::FgMade, "field goals made"), (Book::FgAtt, "field goals tried"), (Book::Punts, "punts")];
    let groups: Vec<&[(Book, &str)]> = match pos {
        P::QB => vec![&passing, &running, &catching, &defense, &blocking, &kicking],
        P::RB => vec![&running, &catching, &passing, &defense, &blocking, &kicking],
        P::WR | P::TE => vec![&catching, &running, &passing, &blocking, &defense, &kicking],
        P::OT | P::IOL => vec![&blocking, &catching, &running, &passing, &defense, &kicking],
        P::EDGE | P::DT | P::LB | P::CB | P::S => vec![&defense, &catching, &running, &passing, &blocking, &kicking],
        P::K | P::P | P::LS => vec![&kicking, &passing, &running, &catching, &defense, &blocking],
    };
    for &(k, what) in groups.into_iter().flatten() {
        if n(k) > 0.0 {
            out.push(format!("{} {what}", figure(n(k))));
        }
    }
    let graded = n(Book::Graded);
    if graded > 0.0 {
        let g = StatLine { grade_sum: n(Book::GradeSum), graded: graded as u32, ..StatLine::default() }.grade();
        out.push(format!("a grade of {}", g.round()));
    }
    out.join(", ")
}

/// A count as he'd say it: whole, or a half sack.
fn figure(x: f64) -> String {
    if (x - x.round()).abs() < 0.05 { format!("{}", x.round()) } else { format!("{x:.1}") }
}
