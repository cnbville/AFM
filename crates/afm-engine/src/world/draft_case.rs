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
use super::{DraftRead, Stage, World};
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
    /// Where his film alone would put him in the class.
    pub on_film: usize,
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
    let read = |k: usize| -> Option<(Position, DraftRead)> {
        let p = &w.people[k];
        let in_it = p.stage == Stage::Declared || (deciding && p.stage == Stage::College);
        p.cal.draft_read.filter(|r| in_it && r.film > 0.0).map(|r| (pro_spot(p), r))
    };
    let (position, his) = read(i)?;
    let class: Vec<(usize, Position, DraftRead)> =
        (0..w.people.len()).filter_map(|k| read(k).map(|(pos, r)| (k, pos, r))).collect();
    let spot: Vec<&(usize, Position, DraftRead)> = class.iter().filter(|x| x.1 == position).collect();
    let at = |part: fn(&DraftRead) -> f32| 1 + spot.iter().filter(|x| part(&x.2) > part(&his)).count();
    let open = w.open_development() && !position.is_specialist();
    let body = |k: usize, r: &DraftRead| {
        if open { f64::from(r.tests) } else { links::gift(&links::links_at(&w.people[k].player, position)) }
    };
    let his_body = body(i, &his);
    // The class on film alone, on the scale its boards read.
    let films: Vec<(Position, f64)> = class.iter().map(|x| (x.1, f64::from(x.2.film))).collect();
    let scale = DraftScale::of(w, &films, super::recruiting::read_slots(w));
    let on = |pos: Position, film: f64| scale.score(pos, scale.grade(pos, film));
    let mine = on(position, f64::from(his.film));
    Some(Case {
        year,
        position,
        place: 1 + class.iter().filter(|x| x.2.score > his.score).count(),
        class: class.len(),
        at_spot: 1 + spot.iter().filter(|x| x.2.score > his.score).count(),
        spot: spot.len(),
        film: at(|r| r.film),
        made: class.iter().any(|x| x.2.made != 0.0).then(|| at(|r| r.made)),
        body: (open || his_body > 0.0).then(|| 1 + spot.iter().filter(|x| body(x.0, &x.2) > his_body).count()),
        room: at(|r| r.room),
        on_film: 1 + films.iter().filter(|&&(pos, film)| on(pos, film) > mine).count(),
    })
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
            p.cal.draft_read = Some(DraftRead { grade, score: grade, round: 1, film, made, room, tests: 0.0 });
        }
        let star = of(&w, men[0]).unwrap();
        assert_eq!((star.year, star.position), (super::super::scouting::public::draft_year(&w), Position::WR));
        assert_eq!((star.place, star.class, star.at_spot, star.spot), (1, 3, 1, 3));
        assert_eq!((star.film, star.made, star.room), (2, Some(1), 2));
        assert_eq!(star.on_film, 2, "his season lifts him over the best film");
        let film = of(&w, men[1]).unwrap();
        assert_eq!((film.place, film.film, film.made, film.room, film.on_film), (2, 1, Some(3), 3, 1));
        // Nobody else has one, nor does a read from before the parts were kept.
        assert!(of(&w, men[3]).is_none());
        w.people[men[2]].cal.draft_read.as_mut().unwrap().film = 0.0;
        assert!(of(&w, men[2]).is_none());
        // A world that keeps no box scores has no production to show.
        for &i in &men[..2] {
            w.people[i].cal.draft_read.as_mut().unwrap().made = 0.0;
        }
        assert_eq!(of(&w, men[0]).unwrap().made, None);
    }
}
