//! Who knows, and who tells (infractions lane IF3, `docs/design/infractions.md`,
//! IN3): every act has its knowers, each keeps it or tells by his reasons
//! against his ties, the paper trail, the press, the law and a rival find
//! some on their own, what comes out is a lead with its day, channel and
//! teller, and the NCAA's booster case opens on a lead that holds up. A
//! ghost transfer from February 2026 is on the portal's record. Your coach
//! is never a knower, and your own acts keep the built pieces' discovery
//! until lane IF6.

use std::collections::HashSet;

use crate::calendar::Date;
use crate::calendar::infractions::RuleId;
use crate::world::coach::{Employer, Role, Stint};
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::infractions::knowers::{self, Tie};
use crate::world::infractions::{self as inf, Channel, Knower, Org, Part, Party};
use crate::world::ncaa;
use crate::world::{Stage, World};

/// The tiny world at a seat, with its programs' donors drawn.
fn world(level: &str) -> World {
    let mut w = super::legacy::seat(level);
    w.recording = true;
    w.options.start_year = w.options.start_year.min(w.year);
    crate::world::finance::ensure(&mut w);
    let d = w.today;
    crate::world::capital::day(&mut w, d);
    w
}

/// Turns the world's last pros into first-year players at college `j`.
fn college_kids(w: &mut World, j: usize, n: usize) -> Vec<usize> {
    let pool: Vec<usize> = (0..w.people.len()).rev().filter(|&i| w.people[i].stage == Stage::Pro).take(n).collect();
    for &i in &pool {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(j);
        p.path = vec![j];
        w.programs[j].roster.push(i);
    }
    pool
}

/// FBS programs other than yours with a head coach.
fn others(w: &World, n: usize) -> Vec<usize> {
    let mine = match Team::seat(w) {
        Some(Team::College(j)) => Some(j),
        _ => None,
    };
    (0..w.programs.len())
        .filter(|&j| Some(j) != mine && w.programs[j].division == Division::FBS && w.programs[j].head_coach.is_some())
        .take(n)
        .collect()
}

/// The first of each month from `from`, `n` times: the knowers' pass.
fn months(w: &mut World, from: Date, n: u32) {
    let (y0, m0, _) = from.parts();
    for k in 0..n {
        let m = (m0 - 1 + k) % 12 + 1;
        let y = y0 + ((m0 - 1 + k) / 12) as i32;
        w.today = Date::ymd(y, m, 1);
        knowers::month(w);
    }
}

#[test]
fn every_act_has_its_knowers_and_never_your_coach() {
    let mut w = world("college");
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let you = makeup::your_coach(&w).expect("your coach");
    let (year, today) = (w.year, w.today);
    let (mut heads, mut staffs, mut n) = (0, 0, 0);
    for j in others(&w, 40) {
        let head = w.programs[j].head_coach;
        let staff = (0..w.coaches.len()).find(|&c| {
            w.coaches[c].job.is_some_and(|x| x.employer == Employer::College(j) && x.role != Role::HeadCoach)
        });
        for kid in college_kids(&mut w, j, 2) {
            let id = w.people[kid].player.id;
            let a = ncaa::keep_payment(&mut w, j, Party::Booster(j), year, Some(today), id, 90_000.0, head, staff);
            let act = &w.infractions.acts[a as usize];
            let all = knowers::knowers(act);
            // The booster who paid, the kid and his family who took it.
            assert_eq!(all[0], (Party::Booster(j), Part::Did));
            assert!(
                all.contains(&(Party::Player(id), Part::Gained)) && all.contains(&(Party::Family(id), Part::Gained))
            );
            let mut seen = HashSet::new();
            assert!(all.iter().all(|x| seen.insert(format!("{:?}", x.0))), "each knower once");
            heads += act.knew.iter().any(|k| head.is_some_and(|h| k.who == Party::Coach(h))) as usize;
            staffs += act.knew.iter().any(|k| staff.is_some_and(|s| k.who == Party::Coach(s))) as usize;
            n += 1;
        }
    }
    // The head coach knew of about a quarter of a booster's payments, the
    // recruit's position coach of about half (proposed, not confirmed).
    let (h, s) = (heads as f64 / n as f64, staffs as f64 / n as f64);
    assert!(n >= 40 && (0.08..0.45).contains(&h) && (0.25..0.75).contains(&s), "head {h:.2}, staff {s:.2} of {n}");
    // Your coach is never drawn, even as the head coach who'd know.
    for kid in college_kids(&mut w, mine, 30) {
        let id = w.people[kid].player.id;
        let a = ncaa::keep_payment(
            &mut w,
            mine,
            Party::Booster(mine),
            year,
            Some(today),
            id,
            90_000.0,
            Some(you),
            Some(you),
        );
        let all = knowers::knowers(&w.infractions.acts[a as usize]);
        assert!(all.iter().all(|x| x.0 != Party::Coach(you) && x.0 != Party::You));
    }
    // Practice past the rules: men in the room know of it.
    let j = others(&w, 1)[0];
    college_kids(&mut w, j, 8);
    let a = inf::Act::new(&w, RuleId::CountableHours, Org::Program(j), Party::Coach(0));
    let a = inf::act(&mut w, a);
    let room = w.infractions.acts[a as usize].knew.iter().filter(|k| k.part == Part::There).count();
    assert_eq!(room, 3, "three men in the room");
}

#[test]
fn a_knower_tells_by_his_reasons_against_his_ties() {
    let m = Makeup::default();
    let o = |part: Part, tie: Tie, m: &Makeup| knowers::odds(part, true, m, tie, false, 0.0, 0.0, false);
    // Time and distance free him, a grudge most; death ends it.
    assert!(o(Part::Knew, Tie::Sour, &m) > o(Part::Knew, Tie::Gone, &m));
    assert!(o(Part::Knew, Tie::Gone, &m) > o(Part::Knew, Tie::Inside, &m));
    assert_eq!(o(Part::Knew, Tie::Inside, &m), o(Part::Knew, Tie::Outside, &m));
    assert_eq!(o(Part::Knew, Tie::Dead, &m), 0.0);
    // His own part holds him: a man who only knew tells sooner than one
    // who took the money, and he sooner than the man who paid it.
    assert!(o(Part::Knew, Tie::Inside, &m) > o(Part::Gained, Tie::Inside, &m));
    assert!(o(Part::Gained, Tie::Inside, &m) > o(Part::Did, Tie::Inside, &m));
    // Honesty pushes, a temper blurts, loyalty holds.
    let honest = Makeup { honesty: 18.0, ..m };
    let hot = Makeup { temper: 18.0, ..m };
    let loyal = Makeup { loyalty: 18.0, ..m };
    assert!(o(Part::Knew, Tie::Inside, &honest) > 2.0 * o(Part::Knew, Tie::Inside, &m));
    assert!(o(Part::Knew, Tie::Inside, &hot) > o(Part::Knew, Tie::Inside, &m));
    assert!(o(Part::Knew, Tie::Inside, &loyal) < 0.6 * o(Part::Knew, Tie::Inside, &m));
    // Under an investigation everyone talks more, the men in it most.
    let up = |part: Part| {
        knowers::odds(part, true, &m, Tie::Inside, true, 0.0, 0.0, false)
            / knowers::odds(part, true, &m, Tie::Inside, false, 0.0, 0.0, false)
    };
    assert!(up(Part::Did) > up(Part::Knew) && up(Part::Knew) > 1.0);
    // A longer run comes out more, and so does a big story a man outside
    // can sell.
    assert!(knowers::odds(Part::Knew, true, &m, Tie::Inside, false, 0.0, 2.0, false) > o(Part::Knew, Tie::Inside, &m));
    assert!(
        knowers::odds(Part::Knew, true, &m, Tie::Gone, false, 250_000.0, 0.0, false) > o(Part::Knew, Tie::Gone, &m)
    );
    // A mistake: the man who made it owns up, a careful one more.
    let careful = Makeup { professionalism: 18.0, ..m };
    let slip = |m: &Makeup| knowers::odds(Part::Did, false, m, Tie::Inside, false, 0.0, 0.0, false);
    assert!(slip(&m) > 10.0 * o(Part::Did, Tie::Inside, &m) && slip(&careful) > slip(&m));
    // A rival who tampers itself rarely reports another.
    let rival = |glass: bool| knowers::odds(Part::Rival, true, &m, Tie::Outside, false, 0.0, 0.0, glass);
    assert!(rival(true) < 0.5 * rival(false));
    // Never more than half in a month.
    assert!(knowers::odds(Part::Knew, true, &honest, Tie::Sour, true, 1e6, 10.0, false) <= 0.5);
}

#[test]
fn where_a_knower_goes() {
    let w = world("college");
    let act = |at: Org| inf::Act::new(&w, RuleId::ExtraBenefit, at, Party::Player(1));
    let (college, school, club) = (act(Org::Program(0)), act(Org::School(0)), act(Org::Club(0)));
    let c = knowers::channel;
    // A man inside tells his own compliance office (at a high school the
    // athletic director); at an NFL club the league, a player through the
    // union.
    assert_eq!(c(&college, Part::Knew, Tie::Inside, false, 0.0), Channel::Office);
    assert_eq!(c(&school, Part::Knew, Tie::Inside, false, 0.0), Channel::Office);
    assert_eq!(c(&club, Part::Knew, Tie::Inside, false, 0.0), Channel::Knower);
    // A rival reports it; once an investigation is on, people talk to the
    // investigators.
    assert_eq!(c(&college, Part::Rival, Tie::Outside, false, 0.0), Channel::Rival);
    assert_eq!(c(&college, Part::Knew, Tie::Inside, true, 0.0), Channel::Knower);
    // A man outside goes to the body or the press, the press more often
    // with a grudge.
    assert_eq!(c(&college, Part::Knew, Tie::Outside, false, 0.1), Channel::Press);
    assert_eq!(c(&college, Part::Knew, Tie::Outside, false, 0.3), Channel::Knower);
    assert_eq!(c(&college, Part::Knew, Tie::Sour, false, 0.3), Channel::Press);
    assert_eq!(c(&college, Part::Knew, Tie::Sour, false, 0.5), Channel::Knower);
}

#[test]
fn where_a_knower_stands_today() {
    let mut w = world("college");
    let j = others(&w, 1)[0];
    let today = w.today;
    let a = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), Party::Booster(j));
    let none = HashSet::new();
    let tie = |w: &World, p: Party, cut: &HashSet<u32>| knowers::tie(w, p, &a, today, cut);
    // The head coach is inside; a coach who was fired from it holds a
    // grudge, one who moved on is gone, one who never worked there outside.
    let h = w.programs[j].head_coach.unwrap();
    assert_eq!(tie(&w, Party::Coach(h), &none), Tie::Inside);
    let c = (0..w.coaches.len())
        .find(|&c| w.coaches[c].job.is_some_and(|x| x.employer != Employer::College(j)))
        .expect("a coach elsewhere");
    w.coaches[c].history.retain(|s| s.employer != Employer::College(j));
    assert_eq!(tie(&w, Party::Coach(c), &none), Tie::Outside);
    let stint = |ended| Stint {
        employer: Employer::College(j),
        role: Role::OffensiveCoordinator,
        from: 2010,
        to: 2012,
        wins: 0,
        losses: 0,
        titles: 0,
        ended,
    };
    w.coaches[c].history.push(stint("left for a head coaching job"));
    assert_eq!(tie(&w, Party::Coach(c), &none), Tie::Gone);
    w.coaches[c].history.push(stint("fired"));
    assert_eq!(tie(&w, Party::Coach(c), &none), Tie::Sour);
    // A player on the roster is inside and his family outside; transferred
    // out, he owes it nothing; a man the world no longer keeps is gone.
    let kid = college_kids(&mut w, j, 1)[0];
    let id = w.people[kid].player.id;
    assert_eq!(tie(&w, Party::Player(id), &none), Tie::Inside);
    assert_eq!(tie(&w, Party::Family(id), &none), Tie::Outside);
    let other = others(&w, 2)[1];
    w.people[kid].college = Some(other);
    w.people[kid].path = vec![j, other];
    assert_eq!(tie(&w, Party::Player(id), &none), Tie::Sour);
    assert_eq!(tie(&w, Party::Player(u32::MAX - 7), &none), Tie::Gone);
    // A donor is outside, cut off after a case he holds a grudge; you never
    // tell through this.
    let d = w.capital.donors.iter().find(|d| d.alive()).map(|d| d.id).expect("a donor");
    assert_eq!(tie(&w, Party::Donor(d), &none), Tie::Outside);
    assert_eq!(tie(&w, Party::Donor(d), &HashSet::from([d])), Tie::Sour);
    assert_eq!(tie(&w, Party::You, &none), Tie::Dead);
}

/// Two hundred small payments in each of four groups, each at a place of
/// its own (so no investigation at one spills onto the others): alone, with
/// six men who knew, run for five years, and yours with six who knew. Then
/// four years of the knowers' pass.
fn four_years() -> (World, [Vec<u32>; 4]) {
    let mut w = world("college");
    let j = (0..w.programs.len()).find(|&j| w.programs[j].division == Division::FCS).expect("an FCS program");
    w.infractions = inf::Infractions::default();
    w.today = Date::ymd(2012, 3, 1);
    let mut groups: [Vec<u32>; 4] = Default::default();
    for (g, list) in groups.iter_mut().enumerate() {
        for k in 0..200 {
            let by = if g == 3 { Party::You } else { Party::Booster(j) };
            let at = Org::Program(100_000 + g * 1_000 + k);
            let mut a = inf::Act::new(&w, RuleId::RecruitInducement, at, by);
            a.dollars = 10_000.0;
            if g == 2 {
                a.through = Some(Date::ymd(2017, 3, 1));
            }
            let id = inf::act(&mut w, a);
            if g == 1 || g == 3 {
                w.infractions.acts[id as usize].knew = (0..6)
                    .map(|x| Knower {
                        who: Party::Player(4_000_000_000 + (g * 2_000 + k * 6 + x) as u32),
                        part: Part::Knew,
                    })
                    .collect();
            }
            list.push(id);
        }
    }
    months(&mut w, Date::ymd(2012, 4, 1), 48);
    (w, groups)
}

#[test]
fn the_month_brings_acts_out_more_knowers_and_a_longer_run_more_often() {
    let (mut w, groups) = four_years();
    let out = |w: &World, g: &[u32]| {
        g.iter().filter(|&&k| w.infractions.acts[k as usize].out.is_some()).count() as f64 / g.len() as f64
    };
    let (alone, many, long, yours) =
        (out(&w, &groups[0]), out(&w, &groups[1]), out(&w, &groups[2]), out(&w, &groups[3]));
    assert!(alone > 0.0 && alone < 0.25, "alone {alone:.2}");
    assert!(
        many > alone + 0.3 && long > alone + 0.06,
        "alone {alone:.2}, six who knew {many:.2}, five years {long:.2}"
    );
    // Your own acts at a college are read like anyone's (lane IF6): with
    // six who knew, they come out as often as the booster's.
    assert!(yours > alone + 0.3, "alone {alone:.2}, yours with six who knew {yours:.2}");
    // Each act comes out once: its lead with the day, how and who told,
    // one of its own knowers when a man told it.
    let mut acts_seen = HashSet::new();
    for l in &w.infractions.leads {
        assert!(acts_seen.insert(l.act), "one lead an act");
        let a = &w.infractions.acts[l.act as usize];
        assert_eq!(a.out, Some(l.channel));
        assert!(l.day > Date::ymd(2012, 3, 1) && l.day <= w.today && l.day.parts().2 == 1);
        match l.teller {
            Some(p) => assert!(knowers::knowers(a).iter().any(|x| x.0 == p && Some(x.1) == l.part)),
            None => assert!(matches!(l.channel, Channel::Press | Channel::Paper | Channel::Law | Channel::Rival)),
        }
    }
    // Keyed draws: the same world and months tell the same.
    assert_eq!(four_years().0.infractions, w.infractions);
    // A rule no longer enforced isn't taken up: NIL in recruiting after the
    // February 2024 injunction.
    w.today = Date::ymd(2022, 8, 1);
    let nil: Vec<u32> = (0..100u32)
        .map(|k| {
            let at = Org::Program(200_000 + k as usize);
            let mut a = inf::Act::new(&w, RuleId::NilInducement, at, Party::Collective(0));
            a.knew =
                (0..6u32).map(|x| Knower { who: Party::Player(4_100_000_000 + k * 6 + x), part: Part::Knew }).collect();
            inf::act(&mut w, a)
        })
        .collect();
    months(&mut w, Date::ymd(2024, 3, 1), 24);
    assert!(nil.iter().all(|&k| w.infractions.acts[k as usize].out.is_none()));
}

#[test]
fn a_ghost_transfer_on_the_portal_s_record_always_comes_out() {
    let mut w = world("college");
    let j = others(&w, 1)[0];
    let h = w.programs[j].head_coach.unwrap();
    w.today = Date::ymd(2026, 6, 1);
    let a = inf::Act::new(&w, RuleId::GhostTransfer, Org::Program(j), Party::Coach(h));
    let a = inf::act(&mut w, a);
    months(&mut w, Date::ymd(2026, 7, 1), 1);
    let l = w.infractions.leads.iter().find(|l| l.act == a).expect("found on the first of the month");
    assert_eq!((l.channel, l.teller), (Channel::Paper, None));
    assert_eq!(knowers::told(&w, l), "the portal's record showed it");
}

/// A lead on the act whose look the NCAA's step holds up (each look is
/// keyed to its lead), told by the man who did it.
fn held(w: &mut World, act: u32, channel: Channel) -> inf::Lead {
    let by = w.infractions.acts[act as usize].by;
    loop {
        knowers::lead(w, act, channel, Some((by, Part::Did)));
        let n = w.infractions.leads.len() - 1;
        let l = w.infractions.leads[n];
        if knowers::taken_up(w, n, &l) {
            return l;
        }
    }
}

#[test]
fn the_ncaa_s_booster_case_opens_on_a_lead_that_holds_up() {
    let mut w = world("college");
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let (year, today) = (w.year, w.today);
    let pay = |w: &mut World, j: usize| -> Vec<u32> {
        college_kids(w, j, 2)
            .into_iter()
            .map(|i| {
                let id = w.people[i].player.id;
                ncaa::keep_payment(w, j, Party::Booster(j), year, Some(today), id, 120_000.0, None, None)
            })
            .collect()
    };
    let progs = others(&w, 10);
    let (a, b) = (progs[0], progs[1]);
    let (pa, pb, pm) = (pay(&mut w, a), pay(&mut w, b), pay(&mut w, mine));
    // Schools whose office hears of it: the head coach reports it or sits
    // on it (lane IF4).
    let pcs: Vec<(usize, Vec<u32>)> = progs[2..].iter().map(|&c| (c, pay(&mut w, c))).collect();
    // No lead, no case: nothing is found by a roll any more.
    ncaa::enforcement(&mut w);
    assert!(progs.iter().chain([&mine]).all(|&j| inf::booster_cases(&w, j).count() == 0));
    // A lead that dies opens nothing; one that holds opens the program's
    // case with its channel, every payment inside the limit in it.
    let elsewhere = inf::Act::new(&w, RuleId::ExtraBenefit, Org::Program(999_999), Party::Player(1));
    let elsewhere = inf::act(&mut w, elsewhere);
    loop {
        knowers::lead(&mut w, pb[0], Channel::Rival, Some((Party::Booster(b), Part::Rival)));
        let n = w.infractions.leads.len() - 1;
        if !knowers::taken_up(&w, n, &w.infractions.leads[n]) {
            break;
        }
        // Taken up: make it a lead on something else, and try again on the
        // next lead's own key.
        w.infractions.leads[n].act = elsewhere;
    }
    held(&mut w, pa[0], Channel::Knower);
    let c = pcs
        .iter()
        .find(|(_, pc)| held(&mut w, pc[1], Channel::Office).office == Some(inf::Verdict::Reported))
        .map(|x| x.0)
        .expect("a head coach who reports it");
    // Your own office's lead waits for you (lanes IF4 and IF6).
    assert_eq!(held(&mut w, pm[0], Channel::Office).office, Some(inf::Verdict::Yours));
    // The college desk takes them up the day they reach it (lane IF5).
    crate::world::infractions::case::day(&mut w);
    assert_eq!(inf::booster_cases(&w, b).count(), 0, "a rival's complaint that didn't hold");
    assert_eq!(inf::booster_cases(&w, mine).count(), 0, "your office waits for you");
    let case = inf::booster_cases(&w, a).next().expect("the booster told the NCAA");
    assert_eq!((case.channel, case.how.as_str()), (Channel::Knower, "the booster who paid told the NCAA"));
    let mut acts = case.acts.clone();
    acts.sort();
    assert_eq!(acts, pa);
    assert!(pa.iter().all(|&k| w.infractions.acts[k as usize].out.is_some()));
    let case = inf::booster_cases(&w, c).next().expect("the school reported it");
    assert_eq!(case.channel, Channel::Office);
    assert!(case.how.ends_with("told the compliance office and the school reported it"), "{}", case.how);
}

#[test]
fn a_press_report_of_a_serious_break_is_news() {
    let mut w = world("college");
    let j = others(&w, 1)[0];
    let kid = college_kids(&mut w, j, 1)[0];
    let (id, name) = (w.people[kid].player.id, w.people[kid].name.clone());
    let d = w.capital.donors.iter().find(|d| d.home as usize == j).map_or(Party::Booster(j), |d| Party::Donor(d.id));
    let mut a = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), d);
    a.other = Some(Party::Player(id));
    let a = inf::act(&mut w, a);
    knowers::lead(&mut w, a, Channel::Press, None);
    let today = w.today;
    let text = |w: &World| -> Vec<String> {
        w.calendar
            .events
            .get(&today)
            .into_iter()
            .flatten()
            .filter(|e| e.text.starts_with("Reports:"))
            .map(|e| e.text.clone())
            .collect()
    };
    let reports = text(&w);
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].contains(&name) && reports[0].contains(w.program_name(j)), "{}", reports[0]);
    // A slip nobody meant is no story.
    let mut slip = inf::Act::new(&w, RuleId::ImpermissibleContact, Org::Program(j), Party::Coach(0));
    slip.willful = false;
    let slip = inf::act(&mut w, slip);
    knowers::lead(&mut w, slip, Channel::Press, None);
    assert_eq!(text(&w).len(), 1);
}

#[test]
fn knowers_and_leads_round_trip_and_an_older_file_reads() {
    let mut w = world("college");
    let j = others(&w, 1)[0];
    let mut a = inf::Act::new(&w, RuleId::Tampering, Org::Program(j), Party::Coach(0));
    a.knew = vec![Knower { who: Party::Player(9), part: Part::Knew }];
    let k = inf::act(&mut w, a);
    knowers::lead(&mut w, k, Channel::Knower, Some((Party::Player(9), Part::Knew)));
    let bytes = rmp_serde::to_vec_named(&w.infractions).unwrap();
    assert_eq!(crate::save::from_bytes::<inf::Infractions>(&bytes).unwrap(), w.infractions);
    // A store and an act from before the lane read with no knowers or leads.
    let mut old = serde_json::to_value(&w.infractions).unwrap();
    old.as_object_mut().unwrap().remove("leads");
    for a in old["acts"].as_array_mut().unwrap() {
        a.as_object_mut().unwrap().remove("knew");
    }
    let back: inf::Infractions = serde_json::from_value(old).expect("an older store reads");
    assert!(back.leads.is_empty() && back.acts.iter().all(|a| a.knew.is_empty()));
    // An older file's undated payment can still come out.
    let undated = inf::Act {
        date: None,
        year: 2012,
        ..inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), Party::Booster(j))
    };
    assert_eq!(knowers::when(&undated), Date::ymd(2013, 2, 1));
}

/// The sizes on a tiny world's own acts: its FBS programs stocked with
/// first-year players, four Decembers of acts, then eight years of the
/// knowers' pass. Nobody moves on here (no transfer, no staff change, no
/// grudge), and an act has one to three knowers, so it reads well under the
/// design's aim of about half of willful Level I and II acts out within four
/// years (2026-12-10: 15%; a slip about four times in ten within a year;
/// with lane IF4's offices watching and hearing, 25% and 55%). IF9's world
/// measure sets the sizes (proposed, not confirmed).
#[test]
fn a_tiny_world_s_serious_acts_come_out_by_their_knowers() {
    let mut w = world("college");
    w.infractions = inf::Infractions::default();
    for j in others(&w, 400) {
        for i in college_kids(&mut w, j, 10) {
            w.people[i].college_seasons = 0;
        }
    }
    for y in 2008..2012 {
        w.year = y;
        w.today = Date::ymd(y, 12, 6);
        crate::world::infractions::acts::year(&mut w);
    }
    months(&mut w, Date::ymd(2009, 1, 1), 96);
    let first = |k: u32| w.infractions.leads.iter().find(|l| l.act == k).map(|l| l.day);
    let serious = |a: &inf::Act| {
        a.willful && crate::calendar::infractions::rule(a.rule).weight != crate::calendar::infractions::Weight::Minor
    };
    let (mut n, mut out, mut slips, mut owned) = (0, 0, 0, 0);
    let mut rows: std::collections::BTreeMap<String, (usize, usize, usize)> = Default::default();
    for (k, a) in w.infractions.acts.numbered() {
        let d = a.date.unwrap();
        let within = |years: i32| first(k).is_some_and(|l| d.days_to(l) <= 365 * years);
        if serious(a) {
            n += 1;
            out += within(4) as usize;
            let by = format!("{:?}", a.by);
            let r = rows.entry(format!("{:?} by {}", a.rule, &by[..by.find('(').unwrap_or(by.len())])).or_default();
            r.0 += 1;
            r.1 += within(4) as usize;
            r.2 += knowers::knowers(a).len();
        } else if !a.willful {
            slips += 1;
            owned += within(1) as usize;
        }
    }
    for (k, r) in &rows {
        println!("{k}: {} acts, {} out within four years, {:.1} knowers", r.0, r.1, r.2 as f64 / r.0 as f64);
    }
    let mut by: std::collections::BTreeMap<String, usize> = Default::default();
    for l in &w.infractions.leads {
        *by.entry(format!("{:?}", l.channel)).or_default() += 1;
    }
    let share = out as f64 / n.max(1) as f64;
    println!(
        "willful serious {n}, out within four years {share:.2}; mistakes {slips}, out within a year {:.2}; leads {} by channel {by:?}",
        owned as f64 / slips.max(1) as f64,
        w.infractions.leads.len()
    );
    let owned = owned as f64 / slips.max(1) as f64;
    assert!(n >= 20 && (0.08..0.6).contains(&share), "{share:.2} of {n}");
    assert!(slips >= 100 && (0.2..0.8).contains(&owned), "{owned:.2} of {slips}");
}

/// What goes through a go-between stays off the school's books: no paper
/// trail or compliance office of the school's finds tampering through an
/// agent, a trainer or the collective, or a staff member's NIL arrangement;
/// and before the reasonable-person standard the player's word that an
/// agent or a trainer called proves nothing of the staff's part, since
/// nobody the NCAA can ask links them (through the collective it counts
/// half; the man who did it proves it).
#[test]
fn a_go_between_leaves_no_record_and_his_call_proves_nothing_of_the_staff() {
    use crate::world::infractions::{case, office};
    let mut w = world("college");
    let j = others(&w, 1)[0];
    let h = w.programs[j].head_coach.unwrap();
    w.today = Date::ymd(2024, 1, 10);
    let player = Party::Player(4_000_000_001);
    let mut direct = inf::Act::new(&w, RuleId::Tampering, Org::Program(j), Party::Coach(h));
    direct.other = Some(player);
    let mut through = direct.clone();
    through.go_between = true;
    assert!(knowers::eyes(&w, &direct, w.today)[0] > 0.0, "a coach's own call is on the logs");
    assert_eq!(knowers::eyes(&w, &through, w.today)[0], 0.0);
    assert_eq!(office::sees(&w, &through), 0.0);
    let mut nil = inf::Act::new(&w, RuleId::NilInducement, Org::Program(j), Party::Collective(j));
    nil.staff = Some(h);
    assert_eq!(knowers::eyes(&w, &nil, w.today), [0.0; 4]);
    assert_eq!(office::sees(&w, &nil), 0.0);
    // His word on a go-between the NCAA can't reach.
    let k = inf::act(&mut w, through.clone());
    knowers::lead(&mut w, k, Channel::Knower, Some((player, Part::Gained)));
    assert_eq!(case::sure(&w, k), 0.0);
    // Through the collective, a booster the school answers for: half.
    let mut c = through.clone();
    c.there = vec![Party::Collective(j)];
    let k = inf::act(&mut w, c);
    knowers::lead(&mut w, k, Channel::Knower, Some((player, Part::Gained)));
    let half = case::sure(&w, k);
    assert!(half > 0.3 && half < 0.6, "through the collective: {half}");
    // The man who did it.
    let k = inf::act(&mut w, through.clone());
    knowers::lead(&mut w, k, Channel::Knower, Some((Party::Coach(h), Part::Did)));
    assert!(case::sure(&w, k) >= 0.75);
    // The college sports law binds agents: his word counts as a booster's.
    w.act_signed = Some(w.today);
    let k = inf::act(&mut w, through);
    knowers::lead(&mut w, k, Channel::Knower, Some((player, Part::Gained)));
    assert_eq!(case::sure(&w, k), half);
}
