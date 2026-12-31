//! Why a man stands where he does in the coming draft class (Cain,
//! 2026-12-24: "Every grade shows those four parts on his page, so you see
//! why he's 5th or 84th"): his film, his production, his tests and body and
//! what he can still learn, each as his place among the men at his position,
//! beside his place in the whole class.
//!
//! It is the public's read of him (`recruiting::public_read`), errors and
//! all, so every seat sees the same case. A club's own board reads the same
//! four things with its own eye (`pro::scouts::read_src`).

use super::draft_scale::{DraftScale, pro_spot};
use super::{DraftParts, DraftRead, Stage, World};
use crate::calendar::YearDates;
use crate::links;
use crate::positions::Position;

/// A prospect's case: places count from 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub year: i32,
    /// The spot the scouts list him at.
    pub position: Position,
    /// His place in the class, and how many are in it.
    pub place: usize,
    pub class: usize,
    /// His place among the men at his spot, and how many they are.
    pub at_spot: usize,
    pub spot: usize,
    /// His place at his spot by each part alone. No production in a world
    /// that keeps no box scores. In a standard career no body for a man
    /// without a trait that stands out.
    pub film: usize,
    pub made: Option<usize>,
    pub body: Option<usize>,
    pub room: usize,
    /// Whether `room` is his age alone, all the combined grade lets anyone say
    /// of what is still to come (`grade::on`), and not a forecast.
    pub by_age: bool,
    /// Where his film alone would put him in the class.
    pub on_film: usize,
    /// Where he would stand with nothing on his record; None for a man who
    /// has been in no trouble (`red_flags`).
    pub clean: Option<usize>,
}

/// His case in the class that is out now, from the December reads to the
/// draft: the men who are in, and until the deadline everyone who could be.
/// None for anyone else, or for a read made before the parts were kept.
pub fn of(w: &World, i: usize) -> Option<Case> {
    let year = super::scouting::public::draft_year(w);
    let before_draft = w.today <= w.dates.draft[2].date;
    if !before_draft && w.today <= w.dates.fbs_regular_end {
        return None;
    }
    let deciding = w.today <= YearDates::new(year - 1).declare_deadline;
    let read = |k: usize| -> Option<(Position, DraftRead, DraftParts)> {
        let p = &w.people[k];
        let in_it = p.stage == Stage::Declared || (deciding && p.stage == Stage::College);
        p.cal.draft_read.filter(|_| in_it).zip(p.cal.draft_parts).map(|(r, parts)| (pro_spot(p), r, parts))
    };
    let (position, his, parts) = read(i)?;
    let class: Vec<(usize, Position, DraftRead, DraftParts)> =
        (0..w.people.len()).filter_map(|k| read(k).map(|(pos, r, parts)| (k, pos, r, parts))).collect();
    let spot: Vec<&(usize, Position, DraftRead, DraftParts)> = class.iter().filter(|x| x.1 == position).collect();
    let at = |part: fn(&DraftParts) -> f32| 1 + spot.iter().filter(|x| part(&x.3) > part(&parts)).count();
    // The combined grade says nothing of a specialist's body, and no gift is
    // read beside it.
    let graded = super::grade::on(w);
    let open = (w.open_development() || graded) && !position.is_specialist();
    let body = |k: usize, x: &DraftParts| match (open, graded) {
        (true, _) => f64::from(x.tests),
        (_, true) => 0.0,
        _ => links::gift(&links::links_at(&w.people[k].player, position)),
    };
    let his_body = body(i, &parts);
    // The class on film alone, on the scale its boards read.
    let films: Vec<(Position, f64)> = class.iter().map(|x| (x.1, f64::from(x.3.film))).collect();
    let scale = DraftScale::of(w, &films, super::recruiting::read_slots(w));
    let on = |pos: Position, film: f64| scale.score(pos, scale.grade(pos, film));
    let mine = on(position, f64::from(parts.film));
    // The combined grade has no trouble in it, only his number does.
    let trouble = super::red_flags::points(&w.people[i]);
    let clean = if graded { scale.grade(position, his.grade) } else { his.score + trouble };
    Some(Case {
        year,
        position,
        place: 1 + class.iter().filter(|x| x.2.score > his.score).count(),
        class: class.len(),
        at_spot: 1 + spot.iter().filter(|x| x.2.score > his.score).count(),
        spot: spot.len(),
        film: at(|x| x.film),
        made: class.iter().any(|x| x.3.made != 0.0).then(|| at(|x| x.made)),
        body: (open || his_body > 0.0).then(|| 1 + spot.iter().filter(|x| body(x.0, &x.3) > his_body).count()),
        room: at(|x| x.room),
        by_age: graded,
        on_film: 1 + films.iter().filter(|&&(pos, film)| on(pos, film) > mine).count(),
        clean: (trouble > 0.0).then(|| 1 + class.iter().filter(|x| x.0 != i && x.2.score > clean).count()),
    })
}

/// What is on his college record that a club holds against him, newest
/// first, a few words each ("a DUI, sat 1 game"). The matters
/// `red_flags::cost` charges, and public: his stories and seasons.
pub fn record_words(p: &crate::world::Person) -> Vec<String> {
    let words = |m: super::red_flags::Matter| {
        let games = match m.games {
            _ if m.sent_off => Some("sent off the team".to_string()),
            0 => None,
            12.. => Some("sat a season".to_string()),
            n => Some(format!("sat {n} game{}", if n == 1 { "" } else { "s" })),
        };
        match (m.what.is_empty(), games) {
            (false, Some(g)) => format!("{}, {g}", m.what),
            (false, None) => m.what,
            (true, g) => g.unwrap_or_else(|| "a suspension".to_string()),
        }
    };
    super::red_flags::matters(p).into_iter().rev().map(words).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldOptions;

    #[test]
    fn a_case_says_what_puts_him_where_he_is() {
        let options = WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() };
        let mut w = World::empty(options);
        let men: Vec<usize> = (0..w.people.len()).filter(|&i| pro_spot(&w.people[i]) == Position::WR).take(4).collect();
        assert_eq!(men.len(), 4);
        // A great season, the best film, and the one with the most to learn.
        for (&i, (film, made, room)) in men.iter().zip([(60.0, 5.0, 3.0), (64.0, 0.5, 2.0), (56.0, 1.0, 6.0)]) {
            let p = &mut w.people[i];
            p.stage = Stage::Declared;
            let grade = f64::from(film + made + room);
            p.cal.draft_read = Some(DraftRead { grade, score: grade, round: 1 });
            p.cal.draft_parts = Some(DraftParts { film, made, room, tests: 0.0 });
        }
        let star = of(&w, men[0]).unwrap();
        assert_eq!((star.year, star.position), (super::super::scouting::public::draft_year(&w), Position::WR));
        assert_eq!((star.place, star.class, star.at_spot, star.spot), (1, 3, 1, 3));
        assert_eq!((star.film, star.made, star.room), (2, Some(1), 2));
        assert_eq!(star.on_film, 2, "his season lifts him over the best film");
        assert_eq!(star.clean, None, "nothing on his record to say");
        let film = of(&w, men[1]).unwrap();
        assert_eq!((film.place, film.film, film.made, film.room, film.on_film), (2, 1, Some(3), 3, 1));
        // Nobody else has one, nor does a read from before the parts were kept.
        assert!(of(&w, men[3]).is_none());
        w.people[men[2]].cal.draft_parts = None;
        assert!(of(&w, men[2]).is_none());
        // A world that keeps no box scores has no production to show.
        for &i in &men[..2] {
            w.people[i].cal.draft_parts.as_mut().unwrap().made = 0.0;
        }
        assert_eq!(of(&w, men[0]).unwrap().made, None);
    }
}
