//! The kids who reach out to you (national recruiting NR7,
//! `world/scouting/reach.rs`): who sends his film and how many, how your
//! personnel staff sorts it, and what a flag leaves (a film look, a lead,
//! one letter).

use crate::calendar::{Date, Weekday};
use crate::same::Same;
use crate::world::background::Bloodline;
use crate::world::data::Division;
use crate::world::ground::leads::{self, Classes, How};
use crate::world::scouting::dept::{Assignment, Look, Target};
use crate::world::scouting::reach::{self, Channel, Sender};
use crate::world::scouting::{Kind, readers};
use crate::world::{Stage, World, WorldOptions};

#[test]
fn a_kid_aims_where_he_reads_himself() {
    // At or above a level he aims at it fully only at the top; below the
    // top he leans to the level above.
    assert_eq!(reach::aim(0.2, true), 1.0);
    assert_eq!(reach::aim(0.5, false), 0.5);
    assert_eq!(reach::aim(0.01, false), reach::AIM_FLOOR);
    assert_eq!(reach::aim(1.0, false), 1.0);
    // Reaching up, less the further it is.
    assert!((reach::aim(1.0 + reach::AIM_REACH, false) - 0.5).abs() < 1e-12);
    assert!(reach::aim(2.0, false) > reach::aim(4.0, false));
    // Film by mail before 2008, online from 2008, social messages too from 2012.
    assert!(reach::era(2005) < reach::era(2010) && reach::era(2010) < reach::era(2015));
    assert_eq!(reach::channel(2005, 0.0), Channel::Mail);
    assert_eq!(reach::channel(2010, 0.0), Channel::Email);
    assert_eq!(reach::channel(2015, 0.0), Channel::Message);
    assert_eq!(reach::channel(2015, reach::SOCIAL), Channel::Email);
}

/// A world with no history and two high school classes: next year's
/// seniors (17) and the juniors after them (16).
fn classes(scale: f64) -> World {
    let mut w = World::empty(WorldOptions { scale, history_years: 0, start_year: 2037, ..Default::default() });
    w.add_class_aged(17);
    w.add_class_aged(16);
    w
}

/// The kids who may reach out to a program in a week at full size: the sum
/// of their chances over the world's scale.
fn expected(w: &mut World, prog: usize, d: Date) -> f64 {
    reach::chances(w, prog, d).iter().map(|x| x.1).sum::<f64>() / w.options.scale
}

#[test]
fn more_kids_reach_out_to_a_bigger_name_and_in_the_winter() {
    let mut w = classes(0.002);
    let season = w.dates.season;
    let senders =
        w.people.iter().filter(|q| q.stage == Stage::HighSchool && (0..2).contains(&(q.class_of - season - 1))).count();
    assert!(senders > 400, "{senders} kids in the next two classes");
    let jan = Date::ymd(w.year + 1, 1, 12).on_or_after(Weekday::Mon);
    let aug = Date::ymd(w.year, 8, 3).on_or_after(Weekday::Mon);
    let prog = (0..w.programs.len())
        .filter(|&j| w.programs[j].division == Division::FBS && w.programs[j].plays(w.year))
        .min_by(|&a, &b| (w.programs[a].prestige_rel - 0.5).abs().same_cmp(&(w.programs[b].prestige_rel - 0.5).abs()))
        .unwrap();
    let mid = expected(&mut w, prog, jan);
    assert!(expected(&mut w, prog, aug) < mid, "August's camp is the quiet month");
    w.programs[prog].prestige_rel = 1.0;
    let big = expected(&mut w, prog, jan);
    w.programs[prog].prestige_rel = 0.0;
    let small = expected(&mut w, prog, jan);
    assert!(big > 2.0 * small && big > mid && mid > small, "{small:.0} {mid:.0} {big:.0}");
    // Keyed: the same week gives the same kids.
    let a: Vec<usize> = reach::weekly(&mut w, prog, jan).iter().map(|s| s.i).collect();
    let b: Vec<usize> = reach::weekly(&mut w, prog, jan).iter().map(|s| s.i).collect();
    assert_eq!(a, b);
    // Nobody yours already: an offer and he no longer sends you film.
    let some = reach::chances(&mut w, prog, jan);
    let (i, _) = some[0];
    w.people[i].cal.offers.push(prog);
    assert!(!reach::chances(&mut w, prog, jan).iter().any(|x| x.0 == i));
}

/// How many kids reach out to each level's programs in a week at full size,
/// January and August, and how many of them a perfect eye would put over
/// the program's floor on film. Printed for the docs; the order is held.
#[test]
fn the_weeks_by_level() {
    let mut w = classes(0.004);
    let jan = Date::ymd(w.year + 1, 1, 12).on_or_after(Weekday::Mon);
    let aug = Date::ymd(w.year, 8, 3).on_or_after(Weekday::Mon);
    let played = crate::world::recruiting::hs_played(&w);
    let mut tops = Vec::new();
    for d in Division::ALL {
        let progs: Vec<usize> =
            (0..w.programs.len()).filter(|&j| w.programs[j].division == d && w.programs[j].plays(w.year)).collect();
        if progs.is_empty() {
            continue;
        }
        let level = crate::world::folk::tips::rank(d);
        let floor = crate::world::folk::tips::floor(false, level);
        let mut v: Vec<(f64, f64, f64, usize)> = Vec::new();
        for &j in &progs {
            let c = reach::chances(&mut w, j, jan);
            let by = &w.ground.classes.by;
            let over: f64 = c
                .iter()
                .filter(|(i, _)| {
                    let q = &w.people[*i];
                    leads::percentile(by, q.class_of, crate::world::recruiting::film_raw(q, &played)) >= floor
                })
                .map(|x| x.1)
                .sum::<f64>()
                / w.options.scale;
            let jan_n = c.iter().map(|x| x.1).sum::<f64>() / w.options.scale;
            let aug_n = expected(&mut w, j, aug);
            v.push((jan_n, aug_n, over, j));
        }
        v.sort_by(|a, b| a.0.same_cmp(&b.0));
        let n = v.len() as f64;
        let mean = |k: usize| v.iter().map(|x| [x.0, x.1, x.2][k]).sum::<f64>() / n;
        let med = v[v.len() / 2];
        let p90 = v[v.len() * 9 / 10];
        let top = v[v.len() - 1];
        let skims = progs
            .iter()
            .map(|&j| readers::personnel(&w, j).iter().map(reach::skims).sum::<usize>() as f64)
            .sum::<f64>()
            / n;
        let names: Vec<String> =
            v.iter().rev().take(5).map(|x| format!("{} {:.0}", w.programs[x.3].real_name, x.0)).collect();
        println!(
            "{d:?}: {} programs; January mean {:.0}, median {:.0}, p90 {:.0}, top {:.0} ({}); August mean {:.0}; over the floor a January week, mean {:.1}, top {:.1}; staff skims {:.0} a week; top five {}",
            v.len(),
            mean(0),
            med.0,
            p90.0,
            top.0,
            w.programs[top.3].real_name,
            mean(1),
            mean(2),
            top.2,
            skims,
            names.join(", "),
        );
        tops.push((d, top.0, mean(0)));
    }
    let of = |d: Division| tops.iter().find(|x| x.0 == d).map_or(0.0, |x| x.1);
    // The biggest names hear from the most kids.
    assert!(of(Division::FBS) > of(Division::FCS) && of(Division::FCS) > of(Division::D3), "{tops:?}");
}

/// The tiny college seat with a class of next year's seniors, its tables
/// set so one kid's film is the best in his class and another's ceiling is
/// (with a parent who played: a true reason), his film the worst.
fn seat() -> (World, usize, usize, usize) {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    let season = w.dates.season;
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let q = &w.people[i];
            q.stage == Stage::HighSchool && !q.player.position.kicks()
        })
        .take(2)
        .collect();
    let (now, will) = (kids[0], kids[1]);
    w.people[now].class_of = season + 1;
    w.people[will].class_of = season + 2;
    w.people[will].family.bloodline = Bloodline::NflPlayer;
    let by = vec![(season + 1, vec![-1.0e9; 1000]), (season + 2, vec![1.0e9; 1000]), (season + 3, Vec::new())];
    let ceil = vec![(season + 1, vec![-1.0e9; 1000]), (season + 2, vec![-1.0e9; 1000]), (season + 3, Vec::new())];
    w.ground.classes = Classes { day: Some(w.today), by, ceil, kids: Default::default() };
    (w, prog, now, will)
}

fn senders(kids: &[usize]) -> Vec<Sender> {
    kids.iter().map(|&i| Sender { i, channel: Channel::Email }).collect()
}

fn film_by_personnel(w: &World, i: usize) -> bool {
    let id = w.people[i].player.id;
    w.scouting
        .dept
        .looks
        .get(&id)
        .is_some_and(|v| v.iter().any(|l| l.kind == Kind::HsFilm && l.who >= readers::PERSONNEL))
}

#[test]
fn the_best_now_flags_the_film_and_projection_flags_what_he_will_be() {
    let (mut w, prog, now, will) = seat();
    assert!(!readers::personnel(&w, prog).is_empty());
    let d = w.today.on_or_after(Weekday::Mon);
    reach::sort(&mut w, prog, d, &senders(&[now, will]));
    let week = w.scouting.dept.reached.last().unwrap().clone();
    assert_eq!((week.came, week.skimmed, week.known, week.cleared), (2, 2, 0, 1), "{week:?}");
    assert_eq!(week.look, Look::Now);
    assert_eq!(week.flagged.len(), 1);
    let f = week.flagged[0];
    assert_eq!(f.kid, w.people[now].player.id);
    assert_eq!((f.claim, f.projected), (2, false));
    assert!(film_by_personnel(&w, now) && !film_by_personnel(&w, will));
    // A lead that says he reached out, from the staffer who flagged him.
    let l = leads::lead(&w, f.kid).expect("a lead");
    assert_eq!(l.how, How::Reached);
    assert!(l.from.is_none() && l.tipper.is_some() && l.claim == Some(2) && !l.projected);
    // One letter on your desk, every fact filled in.
    let desk = &w.career.as_ref().unwrap().desk;
    let m = desk.mails.iter().find(|m| m.subject.starts_with("From the inbox")).expect("the letter");
    assert_eq!(m.ids, vec![f.kid]);
    assert_eq!(m.count, 2);
    assert!(m.body.iter().all(|b| !b.contains(['{', '}'])), "{:#?}", m.body);
    assert!(m.body.iter().any(|b| b.contains(&format!("[[p:{}|", f.kid))), "{:#?}", m.body);

    // Projection: the kid with nothing on his film today, flagged on what
    // he'll be with his reason.
    w.scouting.dept.reach_look = Look::Projection;
    let next = d.add(7);
    reach::sort(&mut w, prog, next, &senders(&[now, will]));
    let week = w.scouting.dept.reached.last().unwrap().clone();
    assert_eq!((week.known, week.cleared), (1, 1), "the first kid's tape is in his file: {week:?}");
    assert_eq!(week.flagged.len(), 1);
    let f = week.flagged[0];
    assert_eq!(f.kid, w.people[will].player.id);
    assert!(f.projected && f.claim == 2, "{f:?}");
    let l = leads::lead(&w, f.kid).expect("a lead");
    assert!(l.how == How::Reached && l.projected);
    let m = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.ids == vec![f.kid]).expect("the second letter");
    assert!(m.body.iter().all(|b| !b.contains(['{', '}'])), "{:#?}", m.body);
}

#[test]
fn only_free_staff_sort_and_the_screen_keeps_half_a_year() {
    let (mut w, prog, now, will) = seat();
    let n = readers::personnel(&w, prog).len() as u32;
    let d = w.today.on_or_after(Weekday::Mon);
    // Every personnel staffer on the road: nobody sorts the film.
    for k in 0..n {
        w.scouting.dept.assignments.push(Assignment {
            who: readers::PERSONNEL + k,
            target: Target::CrossCheck,
            since: d,
            look: Look::Now,
        });
    }
    reach::sort(&mut w, prog, d, &senders(&[now, will]));
    let week = w.scouting.dept.reached.last().unwrap();
    assert_eq!((week.sorters, week.skimmed, week.flagged.len()), (0, 0, 0));
    assert!(!film_by_personnel(&w, now));
    // A quiet week leaves no letter, and the screen keeps the last 26.
    w.scouting.dept.assignments.clear();
    for k in 0..30 {
        reach::sort(&mut w, prog, d.add(7 * (k + 1)), &[]);
    }
    assert_eq!(w.scouting.dept.reached.len(), reach::WEEKS);
    let desk = &w.career.as_ref().unwrap().desk;
    assert!(!desk.mails.iter().any(|m| m.subject.starts_with("From the inbox")));
}
