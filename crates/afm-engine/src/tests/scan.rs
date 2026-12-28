//! The scan table beside the people list (`world/scan.rs`; Cain's long
//! loading screens, 2026-12-21): it holds what the people hold at every
//! read, and every walk that reads it finds the same men as a walk of
//! everyone, played day by day.

use super::legacy::seat;
use crate::same::Same;
use crate::world::scan::{Row, Use};
use crate::world::{Stage, World};

/// Every row as the people stand now, read person by person.
fn rows_now(w: &World) -> Vec<Row> {
    (0..w.people.len()).map(|i| Row::of(&w.people[i])).collect()
}

/// Played day by day with men changed one at a time and all at once, the
/// table read each day equals one built fresh from the people.
#[test]
fn the_table_holds_the_people_every_day() {
    let mut w = seat("scholarship");
    let j = crate::world::front_office::program(&w).expect("a college seat");
    assert_eq!(w.people.scan().rows(), rows_now(&w).as_slice(), "first read");
    let end = w.today.add(30);
    let mut day = 0;
    while w.today < end {
        day += 1;
        // One man at a time, as a screen's own move changes him.
        if let Some(i) = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool) {
            w.people[i].cal.commit = Some((j, w.today, false));
            w.people[i].stars = (day % 6) as u8;
        }
        assert_eq!(w.people.scan().rows(), rows_now(&w).as_slice(), "day {day}, one man changed");
        // Everyone at once, as the day's own steps change them.
        w.advance_day();
        assert_eq!(w.people.scan().rows(), rows_now(&w).as_slice(), "day {day}, a day played");
    }
}

/// With the table on, each walk the screens run finds what a walk of
/// everyone finds, read day by day.
#[test]
fn walks_find_the_same_men_with_the_table() {
    use crate::world::coach::Group;
    use crate::world::{counts, legacy, recruiting as rec};
    let mut w = seat("scholarship");
    let j = crate::world::front_office::program(&w).expect("a college seat");
    let bits = |m: &rec::Medians| m.iter().flatten().map(|x| x.same_bits()).collect::<Vec<_>>();
    let read = |w: &World| {
        let next = counts::next_fall(w);
        let mut out: Vec<String> = Vec::new();
        for y in next..next + 3 {
            out.push(format!("{:?}", counts::class(w, j, y)));
            out.push(format!("{:?}", counts::class_members(w, j, y)));
            out.push(format!("{:?}", counts::offers_out(w, j, y)));
            for s in 0..w.states.len() {
                out.push(format!("{:?}", legacy::college::state_top(w, s, y, 25)));
            }
        }
        out.push(format!("{:?}", counts::places_next(w, j, w.dates.season)));
        out.push(format!("{:?}", bits(&rec::fresh_medians(w))));
        out.push(format!("{:?}", rec::bid_lifts(w).iter().flatten().map(|x| x.same_bits()).collect::<Vec<_>>()));
        out.push(format!("{:?}", rec::class_outlook(w, j)));
        out.push(format!("{:?}", rec::college_men(w, &[j])));
        out.push(format!("{:?}", crate::world::front_office::class_places::read(w, j)));
        out.push(format!("{:?}", crate::world::scouting::dept::watch(w, j)));
        for g in Group::ALL {
            out.push(format!("{:?}", legacy::college::position_counts(w, g, w.year)));
        }
        out
    };
    let end = w.today.add(30);
    while w.today < end {
        let plain = read(&w);
        let scanned = {
            let _on = Use::on();
            read(&w)
        };
        assert_eq!(plain, scanned, "{:?}", w.today);
        w.advance_day();
    }
}
