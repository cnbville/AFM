//! The compliance office (infractions lane IF4, `docs/design/infractions.md`,
//! IN4): every college and NFL club keeps a director and staff by level and
//! money; the office teaches (fewer mistakes), watches (finds acts at its
//! own place) and reports (a Level III slip right away, anything bigger
//! after asking the head coach, yours waiting for you). A head coach who
//! sits on it lies on his certification, its own act.

use crate::calendar::Date;
use crate::calendar::infractions::RuleId;
use crate::world::World;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::infractions::knowers;
use crate::world::infractions::office::{self, Backing};
use crate::world::infractions::{self as inf, Aide, Channel, Org, Part, Party, Verdict};
use crate::world::people::{self, Who};

/// The tiny world at a seat, with its offices staffed.
fn world(level: &str) -> World {
    let mut w = super::legacy::seat(level);
    w.recording = true;
    w.options.start_year = w.options.start_year.min(w.year);
    crate::world::finance::ensure(&mut w);
    office::ensure(&mut w);
    w
}

/// Programs other than yours with a head coach, in a division.
fn others(w: &World, div: Division, n: usize) -> Vec<usize> {
    let mine = match Team::seat(w) {
        Some(Team::College(j)) => Some(j),
        _ => None,
    };
    (0..w.programs.len())
        .filter(|&j| Some(j) != mine && w.programs[j].division == div && w.programs[j].head_coach.is_some())
        .filter(|&j| w.programs[j].plays(w.year))
        .take(n)
        .collect()
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

#[test]
fn every_college_and_club_keeps_an_office_by_level_and_money() {
    let mut w = world("college");
    let mut by: [Vec<f64>; 6] = Default::default();
    let mut teach: [Vec<f64>; 6] = Default::default();
    for who in people::teams(&w) {
        let o = office::of(&w, who);
        assert!(o.director.rating > 0 && !o.director.name.is_empty(), "{who:?} staffed");
        let lvl = crate::world::departments::level(&w, who);
        by[lvl].push(o.people());
        teach[lvl].push(office::teach(&w, who));
        assert_eq!(o.record.last().map(|r| r.year), Some(w.year));
    }
    let m: Vec<f64> = by.iter().map(|v| mean(v)).collect();
    let t: Vec<f64> = teach.iter().map(|v| mean(v)).collect();
    println!("people by level {m:.2?}; teach {t:.2?}");
    // Power 4 the biggest, then the Group of 5, the FCS and below; a
    // Division III director at half time; a club's office three to six.
    assert!(m[0] > m[1] && m[1] > m[2] && m[2] >= m[3] && m[3] > m[4], "{m:.2?}");
    assert!(by[4].iter().all(|&p| p == 0.5), "Division III at half time");
    assert!(by[5].iter().all(|&p| (2.0..=7.0).contains(&p)), "{:?}", by[5]);
    // A bigger office teaches its staff more: fewer mistakes up the levels.
    assert!(t[0] < t[1] && t[1] < t[2] && t[2] < t[4], "{t:.2?}");
    // The year's turnover keeps each office staffed and its record.
    let ys = people::yardstick(&w);
    let before: Vec<String> = people::teams(&w).iter().map(|&x| office::of(&w, x).director.name.clone()).collect();
    for _ in 0..3 {
        w.year += 1;
        crate::world::infractions::office::yearly(&mut w, &ys);
    }
    let after: Vec<String> = people::teams(&w).iter().map(|&x| office::of(&w, x).director.name.clone()).collect();
    let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count() as f64 / before.len() as f64;
    assert!((0.1..0.6).contains(&changed), "directors changed in three years {changed:.2}");
    assert!(people::teams(&w).iter().all(|&x| office::of(&w, x).record.len() == 4));
    // Your backing moves your own office's size now.
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let size = |w: &World| office::of(w, Who::Prog(mine)).people();
    let standard = size(&w);
    office::back(&mut w, Backing::Full);
    let full = size(&w);
    office::back(&mut w, Backing::Lean);
    assert!(full >= standard && size(&w) <= standard && full > size(&w), "{full} {standard} {}", size(&w));
    // It round-trips, and an older file's program without one reads.
    let bytes = rmp_serde::to_vec_named(&w.programs[mine].support).unwrap();
    let back: people::Support = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.compliance.director.name, w.programs[mine].support.compliance.director.name);
    let mut old = serde_json::to_value(&w.programs[mine].support).unwrap();
    old.as_object_mut().unwrap().remove("compliance");
    let back: people::Support = serde_json::from_value(old).expect("an older file reads");
    assert_eq!(back.compliance.director.rating, 0);
}

#[test]
fn a_stronger_office_teaches_more_and_watches_more() {
    let mut w = world("college");
    let j = others(&w, Division::FBS, 1)[0];
    let who = Who::Prog(j);
    let mut slip = inf::Act::new(&w, RuleId::ImpermissibleContact, Org::Program(j), Party::Coach(0));
    slip.willful = false;
    let cash = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), Party::Booster(j));
    let read = |w: &World| (office::teach(w, who), office::sees(w, &slip), office::sees(w, &cash));
    let o = &mut w.programs[j].support.compliance;
    o.director.rating = 18;
    o.staff.resize(11, o.director.clone());
    let strong = read(&w);
    let o = &mut w.programs[j].support.compliance;
    o.director.rating = 4;
    o.staff.clear();
    let weak = read(&w);
    assert!(strong.0 < weak.0, "teach {strong:?} {weak:?}");
    assert!(strong.1 > weak.1 && strong.2 > weak.2, "watch {strong:?} {weak:?}");
    // An office finds most mistakes and little cash; a high school keeps no
    // office of its own.
    assert!(strong.1 > 0.5 && strong.2 < 0.1);
    let hs = inf::Act::new(&w, RuleId::HsPracticeDates, Org::School(0), Party::Coach(0));
    assert_eq!(office::sees(&w, &hs), 0.0);
}

/// What the Compliance screen shows and sets (lane IS1): each backing's
/// people and strength are what the office comes to, its cost is on the
/// books, and a team that isn't yours any more goes back to a standard one.
#[test]
fn your_backing_costs_what_its_plan_says_and_ends_with_your_seat() {
    use crate::world::finance::college::{self as fin, ADMIN};
    let mut w = world("college");
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let who = Who::Prog(mine);
    let plans = office::plans(&w).expect("a college seat's plans");
    assert_eq!(plans[1].extra, 0.0, "a standard office is in the budget: {plans:?}");
    assert!(plans[0].extra <= 0.0 && plans[2].extra > 0.0, "{plans:?}");
    assert!(plans[0].score < plans[2].score, "{plans:?}");
    if w.finance.college[mine].now.year == 0 {
        fin::open_year(&mut w, mine, 2036);
    }
    let month = |w: &mut World| {
        let before = w.finance.college[mine].now.l[ADMIN];
        fin::month(w, 9);
        (w.finance.college[mine].now.l[ADMIN] - before) as f64
    };
    let plain = month(&mut w);
    for p in plans {
        office::back(&mut w, p.backing);
        assert_eq!(1 + office::of(&w, who).staff.len(), p.people, "{p:?}");
        assert!((office::score(&w, who) - p.score).abs() < 1e-9, "{p:?}");
        let paid = month(&mut w) - plain;
        let want = p.extra / 12.0;
        assert!((paid - want).abs() < want.abs() * 0.05 + 5.0, "{p:?}: {paid} against {want}");
    }
    // You leave: at the office's next year it is a standard one again.
    assert_eq!(office::backing(&w, who), Backing::Full);
    w.seat = None;
    assert_eq!(office::backing(&w, who), Backing::Standard);
    let ys = people::yardstick(&w);
    office::yearly(&mut w, &ys);
    assert_eq!(office::of(&w, who).backing, Backing::Standard);
    assert_eq!(office::of(&w, who).staff.len() + 1, plans[1].people);
}

/// The record the screen shows is the one a decision reads: a clean school
/// has no case in ten years, two of its own small reports make a history,
/// and a strong office adds its marks and keeps the head coach from
/// answering for his staff.
#[test]
fn a_program_s_record_reads_its_office_and_its_reports() {
    use crate::world::infractions::case::{self, Factor};
    let mut w = world("college");
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    w.programs[mine].support.compliance.director.rating = 3;
    w.programs[mine].support.compliance.staff.clear();
    let weak = case::record(&w, mine);
    assert_eq!(weak.factors, vec![Factor::NoPrior], "{weak:?}");
    let o = &mut w.programs[mine].support.compliance;
    o.director.rating = 18;
    o.staff.resize(11, o.director.clone());
    let man = w.programs[mine].position_coaches.iter().flatten().next().copied().unwrap_or(0);
    for _ in 0..2 {
        hear(&mut w, RuleId::ImpermissibleContact, Org::Program(mine), Party::Coach(man), false);
    }
    let strong = case::record(&w, mine);
    for f in [Factor::Cooperation, Factor::LevelThreeHistory, Factor::Monitoring, Factor::NoPrior] {
        assert!(strong.factors.contains(&f), "{strong:?}");
    }
    assert_eq!(strong.reports, 2);
    assert!(strong.answers < weak.answers, "{strong:?} {weak:?}");
}

/// An act at a place with the office hearing it, from a man inside.
fn hear(w: &mut World, rule: RuleId, at: Org, by: Party, willful: bool) -> (u32, inf::Lead) {
    let mut a = inf::Act::new(w, rule, at, by);
    a.willful = willful;
    let k = inf::act(w, a);
    knowers::lead(w, k, Channel::Office, Some((by, Part::Did)));
    (k, *w.infractions.leads.last().unwrap())
}

#[test]
fn the_office_reports_slips_and_asks_the_head_coach_about_the_rest() {
    let mut w = world("college");
    let progs = others(&w, Division::FBS, 200);
    // A Level III slip goes to the NCAA right away.
    let (_, l) = hear(
        &mut w,
        RuleId::ImpermissibleContact,
        Org::Program(progs[0]),
        Party::Aide(Org::Program(progs[0]), Aide::Recruiting),
        false,
    );
    assert_eq!(l.office, Some(Verdict::Reported));
    assert!(l.to_body());
    // A booster's payment: an ordinary head coach with no part reports most;
    // one who paid himself sits on most.
    let (mut clean, mut his) = ((0, 0), (0, 0));
    for &j in &progs {
        let h = w.programs[j].head_coach.unwrap();
        let (_, l) = hear(&mut w, RuleId::RecruitInducement, Org::Program(j), Party::Booster(j), true);
        clean.0 += (l.office == Some(Verdict::Reported)) as usize;
        clean.1 += 1;
        let (_, l) = hear(&mut w, RuleId::RecruitInducement, Org::Program(j), Party::Coach(h), true);
        his.0 += (l.office == Some(Verdict::Reported)) as usize;
        his.1 += 1;
    }
    let (c, h) = (clean.0 as f64 / clean.1 as f64, his.0 as f64 / his.1 as f64);
    println!("reported: no part {c:.2}, his own {h:.2}");
    assert!((0.7..0.98).contains(&c) && h < 0.35 && c > h + 0.4, "no part {c:.2}, his own {h:.2}");
    // Sat on: the act is hidden from the bodies again, the head coach and
    // the director know of it, and his certification is its own act, once.
    let kept = w
        .infractions
        .leads
        .iter()
        .find(|l| l.office == Some(Verdict::Kept))
        .copied()
        .expect("a head coach who sat on one");
    assert!(!kept.to_body());
    let k = kept.act;
    let a = &w.infractions.acts[k as usize];
    let Org::Program(j) = a.at else { panic!() };
    let h = w.programs[j].head_coach.unwrap();
    assert!(a.out.is_none());
    let all = knowers::knowers(a);
    assert!(all.iter().any(|x| x.0 == Party::Coach(h)));
    assert!(all.iter().any(|x| x.0 == Party::Aide(Org::Program(j), Aide::Compliance)));
    let covers = |w: &World| w.infractions.acts.iter().filter(|x| x.covers == Some(k)).count();
    assert_eq!(covers(&w), 1);
    let c = w.infractions.acts.iter().find(|x| x.covers == Some(k)).unwrap();
    assert_eq!((c.rule, c.by, c.willful), (RuleId::UnethicalConduct, Party::Coach(h), true));
    assert!(c.there.contains(&Party::Aide(Org::Program(j), Aide::Compliance)));
    // It comes back to him through another man: the same answer, no second
    // cover-up.
    knowers::lead(&mut w, k, Channel::Office, Some((Party::Player(7), Part::Knew)));
    assert_eq!(w.infractions.leads.last().unwrap().office, Some(Verdict::Kept));
    assert_eq!(covers(&w), 1);
    // Yours waits for you, and a scheme the school reports stops.
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let (k, l) = hear(&mut w, RuleId::RecruitInducement, Org::Program(mine), Party::Booster(mine), true);
    assert_eq!(l.office, Some(Verdict::Yours));
    assert_eq!(w.infractions.acts[k as usize].out, Some(Channel::Office));
    let (_, l) = hear(&mut w, RuleId::ExtraBenefit, Org::Program(mine), Party::Player(3), false);
    assert_eq!(l.office, Some(Verdict::Reported), "a slip at yours goes right away");
    let mut stopped = false;
    for &j in &progs {
        let mut a =
            inf::Act::new(&w, RuleId::OffCampusScouting, Org::Program(j), Party::Aide(Org::Program(j), Aide::Analyst));
        a.goes_on = true;
        let k = inf::act(&mut w, a);
        knowers::lead(&mut w, k, Channel::Office, None);
        let a = &w.infractions.acts[k as usize];
        match w.infractions.leads.last().unwrap().office {
            Some(Verdict::Reported) => {
                assert!(!a.goes_on && a.through == Some(w.today));
                stopped = true;
                break;
            }
            _ => assert!(a.goes_on),
        }
    }
    assert!(stopped);
}

#[test]
fn the_month_s_office_finds_slips_and_a_reported_lead_reaches_the_ncaa() {
    let mut w = world("college");
    w.infractions = inf::Infractions::default();
    w.today = Date::ymd(2024, 1, 15);
    let progs = others(&w, Division::FBS, 300);
    let mut slips = Vec::new();
    for &j in &progs {
        let mut a =
            inf::Act::new(&w, RuleId::StaffLimits, Org::Program(j), Party::Aide(Org::Program(j), Aide::Analyst));
        a.willful = false;
        slips.push(inf::act(&mut w, a));
    }
    for m in 2..=13u32 {
        w.today = if m <= 12 { Date::ymd(2024, m, 1) } else { Date::ymd(2025, 1, 1) };
        knowers::month(&mut w);
    }
    let out =
        slips.iter().filter(|&&k| w.infractions.acts[k as usize].out.is_some()).count() as f64 / slips.len() as f64;
    let office = w.infractions.leads.iter().filter(|l| l.channel == Channel::Office && l.teller.is_none()).count()
        as f64
        / slips.len() as f64;
    println!("slips out within a year {out:.2}, found by the office itself {office:.2}");
    assert!((0.55..0.95).contains(&out) && office > 0.25, "out {out:.2}, office {office:.2}");
    assert!(w.infractions.leads.iter().all(|l| l.channel != Channel::Office || l.office == Some(Verdict::Reported)));
    // The NCAA's booster case takes up a lead the school reported (lane IF3's
    // test holds one sat on and yours back).
    assert!(w.infractions.leads.iter().filter(|l| l.channel == Channel::Office).all(|l| l.to_body()));
}

#[test]
fn your_director_of_compliance_is_the_office_s_own() {
    let w = world("college");
    let Some(team @ Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let who = crate::world::folk::persona::office::rules::director(&w, team).expect("a director");
    let name = crate::world::folk::persona::office::rules::name(&w, who).unwrap();
    assert_eq!(name, office::of(&w, Who::Prog(mine)).director.name);
}
