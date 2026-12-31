//! A lift you see him skip is a lift his training doesn't have, one nobody
//! saw costs the same, and the league as a whole is as strong as before. On
//! the tiny seat worlds, so the quick check runs it.

use super::*;
use crate::attributes::Attr;
use crate::calendar::{Weekday, YearDates};
use crate::development::{SeasonContext, develop_season};
use crate::player::{Level, Player, PlayingTime};
use crate::rng::Rng;
use crate::tests::legacy::seat;
use crate::training::plan::neutral;
use crate::training::rules::Frame;
use crate::training::seat::SeatTraining;
use crate::training::week::{block_of_week, monday, staff_week, usual_games};
use crate::training::{close_year, prep};
use crate::world::folk::building::{self, Cause, Eye};
use crate::world::folk::life::{Event, Happening};
use crate::world::folk::{Team, check_in};
use crate::world::{Stage, World};

const STRENGTH: usize = Family::Strength as usize;

/// `n` new college men on program `j`, each with a year of work ahead.
pub(super) fn men(w: &mut World, j: usize, n: usize, open: bool) -> Vec<usize> {
    let before = w.people.len();
    w.add_class_aged(19);
    let new: Vec<usize> = (before..w.people.len()).take(n).collect();
    for &i in &new {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.college_seasons = 1;
        q.bg.gpa = 3.0;
        q.player.learning = open.then(Default::default);
        let mut ctx = SeasonContext::new(Level::FBS, 12.0, PlayingTime::Backup);
        ctx.defer = true;
        develop_season(&mut q.player, &ctx, &mut Rng::new(format!("attend-{i}")));
        assert!(q.player.train.pending());
        w.programs[j].roster.push(i);
    }
    new
}

pub(super) fn mine(w: &World) -> usize {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    j
}

fn lifts(p: &Player) -> f64 {
    p.attributes.get(Attr::Strength) + p.attributes.get(Attr::LowerBody)
}

/// A level's year of neutral weeks: each Monday, its block and shape.
fn year(tier: Tier) -> Vec<(Date, Block, Shape)> {
    let y = YearDates::new(2026);
    let f = match tier {
        Tier::Pro => Frame::pro(&y, false),
        Tier::College => Frame::college(&y, y.conference_championships, true),
        Tier::High => Frame::high(&y, Date::ymd(2026, 8, 28), Date::ymd(2026, 12, 12), true),
    };
    let first = f.start.on_or_after(Weekday::Mon);
    (0..50)
        .map(|k| first.add(7 * k))
        .take_while(|d| *d < f.end)
        .map(|d| {
            let b = block_of_week(&f, d);
            let wk = staff_week(tier, &f, d, &usual_games(tier, b, d), false, "", false, &|s| neutral(tier, s));
            (d, b, Shape::of(&wk, Role::Starter, b == Block::Camp, 1.0))
        })
        .collect()
}

#[test]
fn his_makeup_is_paid_for_once() {
    let w = {
        let mut w = seat("college");
        let j = mine(&w);
        men(&mut w, j, 400, false);
        w
    };
    let people: Vec<&Person> = w.people.iter().filter(|p| p.college.is_some()).collect();
    for tier in [Tier::High, Tier::College, Tier::Pro] {
        let weeks = year(tier);
        let (mut kept, mut lazy, mut n, mut m) = (0.0, 0.0, 0.0, 0.0);
        let (mut missed, mut all) = ([0u32; 2], [0u32; 2]);
        for p in &people {
            for (d, b, s) in weeks.iter().filter(|x| x.2.lifts != 0) {
                let c = chance(p, tier, *b, 0.0, 2026, *d);
                assert_eq!(c.usual, c.now, "nothing at home");
                let went = roll(p.player.id, c, s.on, s.lifts, prep::key(9, *d));
                let mut r = [1.0; FAMILIES];
                s.charge(&mut r, went, c.usual);
                assert!(r.iter().enumerate().all(|(f, x)| !prep::slows(f) || *x == 1.0), "his prep has those");
                let x = r[STRENGTH];
                (kept, n) = (kept + x, n + 1.0);
                if p.player.personality.work_ethic < 8.0 {
                    (lazy, m) = (lazy + x, m + 1.0);
                }
                let summer = usize::from(*b == Block::Summer);
                missed[summer] += (went.missed & s.lifts).count_ones();
                all[summer] += s.lifts.count_ones();
            }
        }
        let share_of = |k: usize| 100.0 * f64::from(missed[k]) / f64::from(all[k].max(1));
        println!(
            "{tier:?}: strength work kept {:.4}, by the lazy {:.4}; lifts missed {:.1}% in the year, {:.1}% in summer",
            kept / n,
            lazy / m,
            share_of(0),
            share_of(1)
        );
        assert!((kept / n - 1.0).abs() < 0.004 && (lazy / m - 1.0).abs() < 0.012, "{tier:?}");
        assert!((1.0..5.0).contains(&share_of(0)), "{tier:?}");
    }
}

#[test]
fn a_missed_lift_is_the_whole_lift() {
    for (d, b, s) in year(Tier::College).into_iter().filter(|x| x.2.lifts.count_ones() >= 2) {
        let one = 1u8 << s.lifts.trailing_zeros();
        let kept = |went| s.keeps(STRENGTH, went, 0.0);
        let full = kept(Went::default());
        let miss = kept(Went { missed: one, ..Default::default() });
        let late = kept(Went { late: one, ..Default::default() });
        let loose = kept(Went { loose: one, ..Default::default() });
        assert!(full == 1.0 && miss < loose && loose < late && late < 1.0, "{d:?} {b:?}: {miss} {loose} {late}");
        // Every day missed leaves nothing but the pad under the ratio.
        assert!(kept(Went { missed: 127, ..Default::default() }) < 0.1);
        assert!(s.load(Went { missed: one, ..Default::default() }) < 1.0);
    }
}

/// The days a staff-run summer loses go through his prep too, as a day
/// missed in the season does. Over a year that is next to nothing of what a
/// level's men learn: a few in a thousand of the technique at a high school,
/// where a man misses one day in eight all summer.
#[test]
fn a_summers_missed_days_hardly_slow_technique() {
    let mut w = seat("college");
    let j = mine(&w);
    let new = men(&mut w, j, 400, false);
    for tier in [Tier::High, Tier::College] {
        let weeks: Vec<_> = year(tier).into_iter().filter(|x| x.2.on != 0).collect();
        let grows = |summer: bool| {
            let (mut sum, mut n) = (0.0, 0.0);
            for &i in &new {
                let p = &w.people[i];
                let mut q = p.player.clone();
                q.train.prep = 0;
                for (d, b, s) in &weeks {
                    let c = if summer { chance(p, tier, *b, 0.0, 2026, *d) } else { ordinary(&q) };
                    let went = roll(q.id, c, s.on, s.lifts, prep::key(9, *d));
                    let days = s.on.count_ones() as u8;
                    let pr = prep::read(&q, &[1.0; 7], false, false, days, prep::Status::Full, tier, 2026, 1.0, went);
                    prep::record(&mut q, pr.word, pr.mental);
                    (sum, n) = (sum + prep::growth_factor(&q.train), n + 1.0);
                }
            }
            sum / n
        };
        let (before, now) = (grows(false), grows(true));
        println!("{tier:?}: a year's technique {before:.4} without a summer's own misses, {now:.4} with them");
        assert!((0.995..=1.0).contains(&(now / before)), "{tier:?}: {before:.4} {now:.4}");
    }
}

/// The Monday pass on your team and on another one, in both careers, played
/// twice on the same luck: once with every man's home quiet and once with a
/// parent ill, so some miss lifts they made the first time. The men who did
/// got less strength out of the same weeks, about as much less on either
/// team; the rest got exactly the same; and on yours the record says who.
#[test]
fn the_monday_pass_charges_every_team_the_same() {
    for open in [false, true] {
        let play = |ill: bool| {
            let mut w = seat("college");
            let me = mine(&w);
            if let Some(c) = w.career.as_mut() {
                c.open_development = open;
            }
            let other = (0..w.programs.len()).find(|&j| j != me && w.programs[j].division == w.programs[me].division);
            let teams = [me, other.expect("another program")].map(|j| men(&mut w, j, 120, open));
            let from = Date::ymd(w.year, 1, 14).on_or_after(Weekday::Mon);
            let frame = Frame::college(&w.dates, w.dates.conference_championships, true);
            if ill {
                for &i in teams.iter().flatten() {
                    let id = w.people[i].player.id;
                    w.folk.life.events.push(Happening { id, event: Event::ParentIll, date: from, told: false });
                }
            }
            // The part of a week's lifting each man missed, by the rolls
            // anyone can read again.
            let mut out = vec![0.0; w.people.len()];
            for k in 0..8 {
                let d = from.add(7 * k);
                w.today = d;
                let b = block_of_week(&frame, d);
                let style = Default::default();
                let (tw, _) =
                    crate::training::week::work_out(Tier::College, &frame, d, &style, &[], false, "", false, 0);
                let s = tw.shape[Role::Backup as usize];
                assert!(s.lifts != 0, "winter lifts");
                let key = prep::key(w.options.seed as u64, d);
                let rolled = |w: &World, i: usize| {
                    let p = &w.people[i];
                    let home = crate::training::hours::home_of(w, p.player.id, d);
                    let c = chance(p, Tier::College, b, home, w.year, d).led(rule::pull_one(w, p, d));
                    (roll(p.player.id, c, s.on, s.lifts, key), c.usual)
                };
                for &i in teams.iter().flatten() {
                    let (went, usual) = rolled(&w, i);
                    out[i] += 1.0 - s.keeps(STRENGTH, went, usual);
                }
                let mine: Vec<Went> = teams[0].iter().map(|&i| rolled(&w, i).0).collect();
                monday(&mut w, d);
                for (&i, went) in teams[0].iter().zip(mine) {
                    assert_eq!(w.training.week_of(w.people[i].player.id, d), Some(went), "{d:?}");
                }
            }
            // What the other team's men have waiting lands too.
            let grown = |i: usize| {
                let mut p = w.people[i].player.clone();
                crate::training::settle(&mut p, None, 1);
                lifts(&p)
            };
            teams.map(|t| t.iter().map(|&i| (out[i], grown(i))).collect::<Vec<_>>())
        };
        let (well, ill) = (play(false), play(true));
        let costs = [0, 1].map(|t| {
            let (mut missed, mut lost, mut men) = (0.0, 0.0, 0);
            for (a, b) in well[t].iter().zip(&ill[t]) {
                if a.0 == b.0 {
                    assert_eq!(a.1, b.1, "he missed nothing more");
                } else {
                    assert!(b.0 > a.0);
                    (missed, lost, men) = (missed + b.0 - a.0, lost + a.1 - b.1, men + 1);
                }
            }
            assert!(men > 20, "{men}");
            lost / missed
        });
        println!("open {open}: a week's lifting missed costs {costs:.3?} points of strength and legs together");
        assert!(costs.iter().all(|c| *c > 0.0), "{costs:?}");
        assert!((0.4..2.5).contains(&(costs[0] / costs[1])), "{costs:?}");
    }
}

#[test]
fn you_only_see_a_lift_he_really_skipped() {
    let mut w = seat("college");
    let me = mine(&w);
    let team = men(&mut w, me, 90, false);
    let from = w.dates.fall_camp.add(12).on_or_after(Weekday::Mon);
    // Some have something going on at home.
    for &i in team.iter().take(30) {
        let id = w.people[i].player.id;
        w.folk.life.events.push(Happening { id, event: Event::Homesick, date: from.add(-3), told: false });
    }
    let about = |sign: &str| {
        ["the 6 AM lift", "at the lift", "to the lift", "the motions", "position meeting"]
            .iter()
            .any(|x| sign.contains(x))
    };
    let look = |w: &mut World, d: Date| {
        w.today = d;
        w.played = 0;
        let mut v = Vec::new();
        for s in 0..6 {
            v.extend(building::at(w, s).into_iter().flat_map(|h| h.moments).filter(|m| about(&m.sign)));
        }
        v
    };
    // No week on the record, no such sign.
    assert!((0..7).all(|k| look(&mut w, from.add(k)).is_empty()));
    let (mut seen, mut skipped, mut home) = (0, 0, 0);
    for week in 0..12 {
        let d = from.add(7 * week);
        w.today = d;
        monday(&mut w, d);
        for k in 0..7 {
            let day = d.add(k);
            skipped += team.iter().filter(|&&i| w.training.missed_on(w.people[i].player.id, day).is_some()).count();
            for m in look(&mut w, day) {
                let miss = w.training.missed_on(m.id, day).expect("he was there");
                match miss {
                    Miss::Late => assert!(m.sign.contains("late to the lift"), "{}", m.sign),
                    Miss::Loose => assert!(m.sign.contains("the motions"), "{}", m.sign),
                    Miss::School(_) => panic!("class isn't training's: {}", m.sign),
                    Miss::Away { lift, room, excused } => {
                        assert_eq!(m.skipped, lift && !excused, "{miss:?}: {}", m.sign);
                        if m.sign.contains("no excuse") || m.sign.contains("nobody heard") {
                            assert!(m.skipped, "{miss:?}: {}", m.sign);
                        }
                        if m.sign.contains("the staff") {
                            assert!(excused, "{miss:?}: {}", m.sign);
                        }
                        assert!(if m.sign.contains("meeting") { room } else { lift }, "{miss:?}: {}", m.sign)
                    }
                }
                assert!(matches!(m.eye, Eye::You | Eye::Strength | Eye::Coach));
                seen += 1;
                home += usize::from(m.cause == Cause::Life(Event::Homesick));
                assert!(m.cause == Cause::Life(Event::Homesick) || matches!(m.cause, Cause::Skipped(_)));
            }
        }
    }
    println!("{skipped} sessions cut short in 12 weeks by 90 men, {seen} came to you, {home} from the homesick");
    assert!(seen > 5 && home > 0 && seen < skipped, "{seen} of {skipped}");
    // His talk with you there is about the skipping, and he knows it.
    let _ = check_in::topic_of(Cause::Skipped(Miss::Late));
}

#[test]
fn the_record_saves_and_keeps_four_weeks() {
    let mut t = SeatTraining::default();
    let d = Date::ymd(2026, 9, 7);
    for k in 0..9 {
        let went = Went { missed: 1 << (k % 7), skipped: 1 << (k % 7) & 0b10, late: 0, loose: 2 };
        let short = vec![Short { id: 7, went }];
        keep(&mut t.went, TeamWent { monday: d.add(7 * k), lifts: 0b11, room: 0b100, short });
    }
    assert_eq!(t.went.len(), 5);
    let last = d.add(56);
    assert_eq!(t.week_of(7, last).unwrap().missed, 1 << 1);
    assert_eq!(t.week_of(8, last), Some(Went::default()), "he was there");
    assert_eq!(t.week_of(7, d), None, "long gone");
    assert_eq!(t.missed_on(7, last.add(1)), Some(Miss::Away { lift: true, room: false, excused: false }));
    assert_eq!(
        t.lifts_skipped(7, last.add(6)),
        [last.add(1)],
        "the Tuesday lift; the one five weeks ago is off the list"
    );
    assert_eq!(t.missed_on(7, last), None);
    let back: SeatTraining = crate::save::from_bytes(&rmp_serde::to_vec_named(&t).unwrap()).unwrap();
    assert_eq!(back.went, t.went);
    // A save from before the record, and a store with nothing on it.
    t.went.clear();
    let v = serde_json::to_value(&t).unwrap();
    assert!(v.get("went").is_none());
    assert!(serde_json::from_value::<SeatTraining>(v).unwrap().went.is_empty());
}

/// A year with one lift in ten missed for trouble at home against none.
#[test]
fn trouble_at_home_costs_real_strength() {
    let mut w = seat("college");
    let j = mine(&w);
    let i = men(&mut w, j, 1, false)[0];
    let p = &w.people[i];
    let d = Date::ymd(2026, 2, 2);
    let c = chance(p, Tier::College, Block::Winter, -0.3, 2026, d);
    assert!((c.now - c.usual - 0.06).abs() < 1e-9);
    let gain = |miss: bool| {
        let mut q = p.player.clone();
        for (k, (_, _, s)) in year(Tier::College).into_iter().enumerate() {
            let went = if miss && s.lifts != 0 {
                Went { missed: 1 << s.lifts.trailing_zeros(), ..Default::default() }
            } else {
                Went::default()
            };
            let mut b = [0.0; FAMILIES];
            b[STRENGTH] = 0.02;
            s.charge(&mut b, went, 0.0);
            crate::training::land(&mut q, &b, None, k as u64);
        }
        close_year(&mut q, None);
        lifts(&q) - lifts(&p.player)
    };
    let (all, less) = (gain(false), gain(true));
    println!("a lift a week missed all year: {all:.2} to {less:.2}");
    assert!(less < all);
}
