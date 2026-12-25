//! The no-fire override (Settings, a test switch): the world's reviews still
//! decide to end your job, but with the override on you keep it, and the
//! day and the reason are kept on your career and told in your inbox. Off,
//! nothing changes.

use crate::world::coach::Employer;
use crate::world::front_office::your_deal::{self, Which, Why, price};
use crate::world::seat::{Job, You};
use crate::world::staff::{Scope, carousel};
use crate::world::{World, WorldOptions};

/// A bar of 3 a season under it: the review reads the season against the
/// program's or club's bar (lane PB2), so the bad season is booked as heat.
fn bar_of(books: &mut Vec<crate::world::bar::Book>, id: usize) {
    if books.len() <= id {
        books.resize(id + 1, Default::default());
    }
    books[id].bar = Some(3.0);
}

fn you() -> You {
    let teaching = vec![12.0; crate::world::coach::GROUP_COUNT];
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

fn tiny() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// Runs the same review on two copies of one world, the override off and
/// on, and checks the first loses the job and the second keeps it with one
/// kept reason. `make` builds the world the same way each time.
fn both_ways(make: impl Fn() -> (World, usize), scope: Scope) {
    let (mut off, c) = make();
    let job = off.coaches[c].job.expect("you start with a job");
    carousel(&mut off, scope);
    assert_eq!(off.coaches[c].job, None, "off: the review ends your job");
    let why = off.coaches[c].history.last().map(|s| s.ended).unwrap();
    assert!(off.career.as_ref().unwrap().spared.is_empty());

    let (mut on, _) = make();
    on.set_no_fire(true);
    let since = on.career.as_ref().unwrap().no_fire_since;
    assert_eq!(since, Some(on.today), "the career is marked the day it goes on");
    carousel(&mut on, scope);
    assert_eq!(on.coaches[c].job, Some(job), "on: you keep the job");
    let k = on.career.as_ref().unwrap();
    assert_eq!(k.spared.len(), 1, "{:?}", k.spared);
    assert_eq!(k.spared[0].2, why, "the world's own reason is kept");
    assert!(!k.spared[0].1.is_empty(), "where it happened");
    // The mark stays after the override goes off.
    on.set_no_fire(false);
    let k = on.career.as_ref().unwrap();
    assert!(!k.no_fire && k.no_fire_since == since);
}

fn tiny_seeded(seed: u32) -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, seed, ..Default::default() })
}

#[test]
fn an_nfl_owner_would_fire_you_but_the_override_keeps_you() {
    // Four seasons in, a 2-15 season a club's bar of 3 above, two without a
    // win, an impatient owner. The owner's call is a roll (at most 0.9), so
    // the test takes the first world seed whose roll fires, whatever else in
    // the carousel draws from the world's stream before it.
    let make = |seed: u32| {
        move || {
            let mut w = tiny_seeded(seed);
            let t = (0..w.clubs.len()).find(|&t| crate::world::franchise::active(t, w.year)).unwrap();
            let c = w.start_career(&you(), Job::Nfl(t), 7);
            let year = w.year;
            let j = w.coaches[c].job.as_mut().unwrap();
            j.since = year - 4;
            j.first = year - 3;
            w.coaches[c].recent = vec![-0.4, -0.4];
            w.nfl[t].win_share = vec![0.0, 0.0];
            w.clubs[t].office.owner.patience = 0.0;
            w.nfl_seasons.push(crate::world::nfl_year::NflTeamSeason {
                year,
                team: t,
                wins: 2,
                losses: 15,
                ties: 0,
                coach: Some(c),
                round: 0,
                division_title: false,
                sides: None,
            });
            bar_of(&mut w.bars.nfl, t);
            assert_eq!(w.coaches[c].job.unwrap().employer, Employer::Nfl(t));
            (w, c)
        }
    };
    let seed = (0..64)
        .find(|&s| {
            let (mut w, c) = make(s)();
            carousel(&mut w, Scope::NflFirings);
            w.coaches[c].job.is_none()
        })
        .expect("a seed whose owner fires");
    both_ways(make(seed), Scope::NflFirings);
}

/// Six seasons in, a 2-10 season under the program's bar and a deal that
/// ends this year, with the review's dice drawn from `seed`.
fn deal_runs_out(seed: u32) -> (World, usize) {
    let mut w = tiny();
    let p = (0..w.programs.len()).find(|&p| w.programs[p].plays(w.year) && w.programs[p].plays(w.year + 1)).unwrap();
    let c = w.start_career(&you(), Job::College(p), 7);
    let year = w.year;
    let j = w.coaches[c].job.as_mut().unwrap();
    j.since = year - 6;
    j.first = year - 5;
    w.coaches[c].recent = vec![-0.5, -0.5];
    w.coaches[c].prove_it = None;
    if let Some(k) = w.coaches[c].contract.as_mut() {
        k.through = year;
    }
    w.programs[p].seasons.push(super::program_heat::season(year, 2, 10, c, Default::default()));
    bar_of(&mut w.bars.college, p);
    w.rng = crate::rng::Rng::new(seed);
    (w, c)
}

/// The review's end on one draw: the reason if the job ended (none if you
/// were kept), the last season of the deal then laid on your table, the
/// season reviewed and your pay before and in it.
fn deal_outcome(seed: u32) -> (Option<&'static str>, i32, i32, (f64, f64)) {
    let (mut w, c) = deal_runs_out(seed);
    let year = w.year;
    let old = w.coaches[c].contract;
    carousel(&mut w, Scope::College);
    let why = w.coaches[c].job.is_none().then(|| w.coaches[c].history.last().map(|s| s.ended).unwrap());
    let t = your_deal::table(&w, Which::Home);
    if why.is_none() {
        assert_eq!(w.coaches[c].contract, old, "seed {seed}: nothing is signed for you");
        assert_eq!(t.as_ref().map(|t| &t.why), Some(&Why::Expired), "seed {seed}");
    }
    let (through, pay) = t.map_or((0, 0.0), |t| (your_deal::through(&w, &t, t.now.years), t.now.salary));
    (why, through, year, (old.map_or(0.0, |k| k.salary), pay))
}

#[test]
fn a_college_that_lets_your_deal_run_out_keeps_you_under_the_override() {
    // A deal that runs out is read through the firing fit, so take a draw
    // where the school lets it go.
    let seed = (0..200)
        .find(|&s| deal_outcome(s).0 == Some("not retained when his contract ran out"))
        .expect("some draw lets a 2-10 coach's deal run out");
    both_ways(|| deal_runs_out(seed), Scope::College);
}

#[test]
fn a_deal_that_runs_out_after_a_down_year_is_the_fits_call() {
    // Real FBS schools extend the head coaches they keep and fire the rest
    // (one of 188 forced out, 2010-2025, was a deal not renewed): an
    // expiring deal after a season under the bar is not a sure end. The
    // same draw decides as for a firing, and a kept coach is offered a new
    // one.
    let (mut gone, mut kept) = (0, 0);
    for s in 0..40 {
        match deal_outcome(s) {
            (Some(why), _, _, _) => {
                assert_eq!(why, "not retained when his contract ran out", "seed {s}");
                gone += 1;
            }
            (None, through, year, (before, after)) => {
                // Kept through a down year: a year or two past the coming
                // season, not a full new deal, at the same pay.
                assert!(
                    through == year + 2 || through == year + 3,
                    "seed {s}: kept with a deal through {through} in {year}"
                );
                assert_eq!(price::said(before).max(before), after, "seed {s}: the pay is held");
                kept += 1;
            }
        }
    }
    assert!(gone > 0 && kept > 0, "both ends happen: {gone} let go, {kept} renewed");
}

#[test]
fn a_kept_coachs_new_term_follows_his_read() {
    use crate::world::staff::kept_term;
    // Just under the bar: two seasons added past the coming one.
    assert_eq!(kept_term(0.12, 6), 3);
    // Deep under it, kept anyway: one more past the coming season.
    assert_eq!(kept_term(1.0, 6), 2);
    // Never past the program's usual term (a junior college's two).
    assert_eq!(kept_term(0.12, 2), 2);
}
