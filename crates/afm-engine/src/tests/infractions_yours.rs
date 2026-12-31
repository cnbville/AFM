//! Your part (infractions lane IF6, `docs/design/infractions.md`, IN6): the
//! break your office brings you and what you do with it, the case at your
//! program with your word, your answers and your men's, the path, your
//! athletic director after a finding, a show-cause that shuts college jobs,
//! the case's limits on your own recruiting, and the warning on a pick that
//! breaks a rule.

use std::collections::HashSet;

use crate::calendar::Date;
use crate::calendar::infractions::{Body, Grade, RuleId};
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::persona::makeup;
use crate::world::folk::scene::{self, Kind, PickKind, Scene};
use crate::world::folk::{Team, backchannel, reach};
use crate::world::front_office::college::{self as fc, VisitKind};
use crate::world::front_office::market;
use crate::world::infractions::case::{self, Path, Stage};
use crate::world::infractions::knowers::{self, Tie};
use crate::world::infractions::yours::{self, Said, Word};
use crate::world::infractions::{self as inf, Channel, Forum, Gain, Org, Party, Penalty, Verdict};
use crate::world::{Stage as Life, recruiting};

/// The tiny world at a college seat, its books and donors drawn and the
/// desks started (as lane IF5's tests).
fn world() -> World {
    let mut w = super::legacy::seat("college");
    w.recording = true;
    crate::world::finance::ensure(&mut w);
    let d = w.today;
    crate::world::capital::day(&mut w, d);
    case::day(&mut w);
    w
}

fn mine(w: &World) -> usize {
    match Team::seat(w) {
        Some(Team::College(j)) => j,
        _ => panic!("a college seat"),
    }
}

/// The desks run day by day until `until`.
fn run(w: &mut World, until: Date) {
    while w.today < until {
        w.today = w.today.add(1);
        case::day(w);
    }
}

/// The open compliance meetings of one moment, oldest first.
fn scenes(w: &World, b: u64) -> Vec<u32> {
    w.folk.scenes.iter().filter(|s| s.kind == Kind::Compliance && s.b == b && !s.done).map(|s| s.id).collect()
}

fn codes(s: &Scene) -> Vec<u32> {
    s.picks.iter().map(|p| p.code).collect()
}

fn steps(w: &World, c: u32) -> &case::Steps {
    w.infractions.cases[c as usize].steps.as_deref().expect("a desk's case")
}

/// A willful payment by your coordinator that your office found: the act,
/// its lead and the meeting your director brings it to you in.
fn brought(w: &mut World, n: u32) -> (usize, u32, usize, u32) {
    let j = mine(w);
    let oc = w.programs[j].oc.or(w.programs[j].dc).expect("a coordinator");
    let mut a = inf::Act::new(w, RuleId::RecruitInducement, Org::Program(j), Party::Coach(oc));
    a.willful = true;
    a.dollars = 40_000.0;
    a.gained = Gain::Signed;
    a.head = w.programs[j].head_coach;
    a.other = Some(Party::Player(4_200_000 + n));
    let k = inf::act(w, a);
    let lead = w.infractions.leads.len();
    knowers::lead(w, k, Channel::Office, None);
    assert_eq!(w.infractions.leads[lead].office, Some(Verdict::Yours), "yours to answer as head coach");
    let sid = *scenes(w, yours::BRING).last().expect("your director brings it to you");
    (oc, k, lead, sid)
}

#[test]
fn your_office_brings_you_a_break_to_report_handle_inside_or_sit_on() {
    // Report it: the NCAA takes up your own report and opens an
    // investigation, the inquiry today and your interview inside it.
    let mut w = world();
    w.today = Date::ymd(2026, 3, 2);
    let mut opened = None;
    for n in 0..10 {
        let (_, k, lead, sid) = brought(&mut w, n);
        let s = scene::open(&mut w, sid).expect("the meeting");
        assert!(scene::takes_typed(&s), "a live talk with your director");
        assert_eq!(codes(&s), vec![601, 602, 603, 604]);
        assert!(s.picks.iter().all(|p| p.kind == PickKind::Final), "a report can't be taken back");
        let said: String = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
        assert!(said.contains("violation at the NCAA") && said.contains("your call"), "{said}");
        let s = scene::answer(&mut w, sid, 601).expect("an answer on the table");
        assert!(s.done);
        assert_eq!(w.infractions.leads[lead].office, Some(Verdict::Reported));
        if let Some(c) = w.infractions.acts[k as usize].case {
            opened = Some(c);
            break;
        }
    }
    let c = opened.expect("a self-report is nearly always taken up");
    let case = &w.infractions.cases[c as usize];
    assert!(case.yours && case.channel == Channel::Office && case.forum == Forum::Rules(Body::Ncaa));
    assert!(yours::plays(&w, c) && steps(&w, c).stage == Stage::Investigation);
    assert_eq!(scenes(&w, yours::INQUIRY).len(), 1);
    let iv = scenes(&w, yours::INTERVIEW);
    assert_eq!(iv.len(), 1);
    let day = w.folk.scenes.iter().find(|s| s.id == iv[0]).unwrap().date;
    assert!(day > w.today && yours::yours(&w, c).and_then(|y| y.interview) == Some(day));

    // Handle it inside: he is let go, nothing goes to the NCAA, and your
    // certification is its own act; a man let go has a reason to talk.
    let mut w = world();
    w.today = Date::ymd(2026, 3, 2);
    let j = mine(&w);
    let (oc, k, lead, sid) = brought(&mut w, 0);
    scene::open(&mut w, sid);
    scene::answer(&mut w, sid, 603).unwrap();
    assert_eq!(w.infractions.leads[lead].office, Some(Verdict::Kept));
    assert!(w.coaches[oc].job.is_none_or(|x| x.employer != Employer::College(j)), "you let him go");
    let a = &w.infractions.acts[k as usize];
    assert!(a.case.is_none() && a.out.is_none(), "hidden from the bodies again");
    assert!(a.knew.iter().any(|x| x.who == Party::You), "and you know of it");
    let covers = |w: &World| w.infractions.acts.iter().filter(|x| x.covers == Some(k) && x.by == Party::You).count();
    assert_eq!(covers(&w), 1, "your certification is its own act");
    assert_eq!(knowers::tie(&w, Party::Coach(oc), a, w.today, &HashSet::new()), Tie::Sour);

    // Sit on it: hidden again, he stays, your certification is the act.
    let mut w = world();
    w.today = Date::ymd(2026, 3, 2);
    let (oc, k, lead, sid) = brought(&mut w, 0);
    scene::open(&mut w, sid);
    scene::answer(&mut w, sid, 604).unwrap();
    assert_eq!(w.infractions.leads[lead].office, Some(Verdict::Kept));
    assert!(w.coaches[oc].job.is_some_and(|x| x.employer == Employer::College(j)));
    assert_eq!(covers(&w), 1);
    assert_eq!(w.infractions.acts[k as usize].case, None);

    // Not yours to answer in time: your director takes it to the athletic
    // director, who reports it.
    let mut w = world();
    w.today = Date::ymd(2026, 3, 2);
    let (_, _, lead, sid) = brought(&mut w, 0);
    scene::hand(&mut w, sid).expect("handed on");
    assert_eq!(w.infractions.leads[lead].office, Some(Verdict::Reported));
}

/// Your own payment to a recruit's family, turned up in a record and taken
/// up: the case at your program, its inquiry and your interview set.
fn your_case(w: &mut World, from: Date) -> (u32, u32) {
    w.today = from;
    let j = mine(w);
    for n in 0..60u32 {
        let mut a = inf::Act::new(w, RuleId::RecruitInducement, Org::Program(j), Party::You);
        a.willful = true;
        a.dollars = 150_000.0;
        a.gained = Gain::Signed;
        a.head = w.programs[j].head_coach;
        a.other = Some(Party::Player(4_300_000 + n));
        let k = inf::act(w, a);
        knowers::lead(w, k, Channel::Paper, None);
        case::day(w);
        if let Some(c) = w.infractions.acts[k as usize].case {
            assert!(yours::plays(w, c), "your program's case runs with your part");
            assert_eq!(steps(w, c).stage, Stage::Investigation);
            return (k, c);
        }
    }
    panic!("no lead was taken up");
}

#[test]
fn your_word_and_your_answers_shape_what_your_case_proves() {
    let mut w = world();
    let j = mine(&w);
    let (k, c) = your_case(&mut w, Date::ymd(2026, 1, 20));
    // The inquiry: you ask the staff to get their story straight, its own
    // act, which joins the case if a man still with you tells.
    let inq = scenes(&w, yours::INQUIRY)[0];
    let s = scene::open(&mut w, inq).unwrap();
    assert_eq!(codes(&s), vec![611, 612, 613]);
    assert!(scene::takes_typed(&s), "a live talk with your director");
    scene::answer(&mut w, inq, 612).unwrap();
    let y = yours::yours(&w, c).unwrap();
    assert_eq!(y.word, Some(Word::Straight));
    let straight = y.straight.expect("your word is an act");
    assert_eq!(w.infractions.acts[straight as usize].rule, RuleId::UnethicalConduct);
    // The interview, a talk with the investigator: you deny it.
    let iv = scenes(&w, yours::INTERVIEW)[0];
    let s = scene::open(&mut w, iv).unwrap();
    assert_eq!(codes(&s), vec![621, 622, 623]);
    assert!(scene::takes_typed(&s), "a live talk with the investigator");
    let across = scene::Scene { ..s.clone() };
    assert!(yours::across(&w, &across).is_some_and(yours::is_investigator), "the investigator sits across the table");
    scene::answer(&mut w, iv, 622).unwrap();
    assert_eq!(yours::yours(&w, c).and_then(|y| y.said), Some(Said::Denied));
    let t = w.today;
    run(&mut w, t.add(1_300));
    let y = yours::yours(&w, c).unwrap().clone();
    assert!(y.drawn, "your men were interviewed when the investigation ended");
    let case = &w.infractions.cases[c as usize];
    if !case.acts.contains(&k) {
        // Not proven: nothing you said can be a lie about it.
        assert!(case.acts.iter().all(|&x| w.infractions.acts[x as usize].covers != Some(k)));
        return;
    }
    // A lie about what was proven is its own act in the case, a Level I.
    let lies = case
        .acts
        .iter()
        .filter(|&&x| {
            let a = &w.infractions.acts[x as usize];
            a.by == Party::You && a.rule == RuleId::UnethicalConduct && a.covers == Some(k)
        })
        .count();
    assert_eq!(lies, 1);
    assert_eq!(steps(&w, c).stage, Stage::Decided);
    assert_eq!(steps(&w, c).grade, Some(Grade::LevelI));
    // Your word to the staff joined the case only if one of them told.
    let told = y.men.iter().any(|m| m.inside && m.said == Said::Truth);
    assert_eq!(case.acts.contains(&straight), told);
    // A lie is a Level I of your own: the committee names you in a
    // show-cause order, which decides your job, not your athletic director.
    let me = makeup::your_coach(&w).unwrap();
    let until = case.penalties.iter().find_map(|p| match *p {
        Penalty::ShowCause { coach, until, .. } if coach == me => Some(until),
        _ => None,
    });
    assert!(until.is_some_and(|u| u >= w.year), "a show-cause for your lie");
    assert!(yours::barred(&w), "no college hires you while it runs");
    assert!(scenes(&w, yours::DECISION).is_empty(), "the order decides your job");
    if w.programs[j].head_coach == Some(me) {
        // In season you coach it out and leave at the NCAA's December step.
        case::sweep(&mut w);
    }
    assert_ne!(w.programs[j].head_coach, Some(me), "the order ends your time there");
}

/// Your coordinator's payment to a recruit's family that you knew of,
/// turned up in a record and taken up: the case at your program.
fn knew_case(w: &mut World, from: Date) -> (usize, u32, u32) {
    w.today = from;
    let j = mine(w);
    let oc = w.programs[j].oc.or(w.programs[j].dc).expect("a coordinator");
    for n in 0..60u32 {
        let mut a = inf::Act::new(w, RuleId::RecruitInducement, Org::Program(j), Party::Coach(oc));
        a.willful = true;
        a.dollars = 60_000.0;
        a.gained = Gain::Signed;
        a.head = w.programs[j].head_coach;
        a.other = Some(Party::Player(4_400_000 + n));
        let k = inf::act(w, a);
        // He told you (the knowers drawn with the act never name you).
        w.infractions.acts[k as usize].knew.push(inf::Knower { who: Party::You, part: inf::Part::Knew });
        knowers::lead(w, k, Channel::Paper, None);
        case::day(w);
        if let Some(c) = w.infractions.acts[k as usize].case {
            assert!(yours::plays(w, c), "your program's case runs with your part");
            return (oc, k, c);
        }
    }
    panic!("no lead was taken up");
}

#[test]
fn your_athletic_director_reads_a_finding_you_knew_of() {
    let mut w = world();
    let j = mine(&w);
    let me = makeup::your_coach(&w).unwrap();
    let (oc, k, c) = knew_case(&mut w, Date::ymd(2026, 1, 20));
    // You tell the truth: you knew, so your word proves it.
    let iv = scenes(&w, yours::INTERVIEW)[0];
    scene::open(&mut w, iv);
    scene::answer(&mut w, iv, 621).unwrap();
    let t = w.today;
    run(&mut w, t.add(1_300));
    assert_eq!(steps(&w, c).stage, Stage::Decided);
    assert!(w.infractions.cases[c as usize].acts.contains(&k), "your own word proved what you knew");
    assert!(steps(&w, c).charges.contains(&RuleId::HeadCoachResponsibility), "a head coach who knew is charged");
    let pens = w.infractions.cases[c as usize].penalties.clone();
    assert!(pens.iter().any(|p| matches!(*p, Penalty::ShowCause { coach, .. } if coach == oc)), "the man who paid");
    assert!(!pens.iter().any(|p| matches!(*p, Penalty::ShowCause { coach, .. } if coach == me)));
    // Your athletic director calls you in.
    let ad = scenes(&w, yours::DECISION);
    assert_eq!(ad.len(), 1, "a finding with your part reaches your boss");
    let s = scene::open(&mut w, ad[0]).unwrap();
    assert_eq!(codes(&s), vec![641, 642]);
    assert!(scene::takes_typed(&s), "a live talk with your athletic director");
    let said: String = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
    assert!(said.contains("It says you knew"), "{said}");
    let pay = w.coaches[me].contract.map(|x| x.salary);
    let s = scene::answer(&mut w, ad[0], 641).unwrap();
    let y = yours::yours(&w, c).unwrap().clone();
    assert!(y.gave_back);
    match (y.fired, y.out) {
        (Some(_), true) => {
            assert_ne!(w.programs[j].head_coach, Some(me), "fired for cause: the job opens");
            assert!(w.coaches[me].contract.is_none(), "and the school owes you nothing");
        }
        (Some(_), false) => assert!(s.outcome.iter().any(|o| o.contains("coach out the season"))),
        _ => {
            assert_eq!(w.programs[j].head_coach, Some(me), "kept");
            let now = w.coaches[me].contract.map(|x| x.salary);
            assert!(pay.zip(now).is_some_and(|(a, b)| (b - a * 0.9).abs() < 1.0), "a tenth of your pay given back");
            // Suspended: you name who coaches your games while you sit.
            let sus = pens.iter().any(|p| matches!(p, Penalty::Suspension { .. }));
            assert_eq!(sus, !s.done, "the interim is yours to name while you sit");
            if sus {
                let first = s.picks.iter().find(|p| p.code == 651).expect("your coordinators first");
                assert!(first.label.contains("our "), "{}", first.label);
                scene::answer(&mut w, ad[0], 651).unwrap();
                let named = w.infractions.cases[c as usize].penalties.iter().find_map(|p| match p {
                    Penalty::Suspension { interim, .. } => Some(*interim),
                    _ => None,
                });
                assert!(named.flatten().is_some(), "the man you named takes your games");
            }
        }
    }
}

#[test]
fn your_own_word_proves_what_you_did_and_a_contest_goes_to_a_hearing() {
    let mut w = world();
    let (k, c) = your_case(&mut w, Date::ymd(2026, 1, 20));
    let inq = scenes(&w, yours::INQUIRY)[0];
    scene::open(&mut w, inq);
    scene::answer(&mut w, inq, 611).unwrap();
    assert_eq!(yours::yours(&w, c).and_then(|y| y.word), Some(Word::Cooperate));
    let iv = scenes(&w, yours::INTERVIEW)[0];
    scene::open(&mut w, iv);
    scene::answer(&mut w, iv, 621).unwrap();
    // Your own word proves it: the notice comes, and you contest it.
    let mut guard = 0;
    while steps(&w, c).stage == Stage::Investigation {
        w.today = w.today.add(1);
        case::day(&mut w);
        guard += 1;
        assert!(guard < 800, "the investigation ends");
    }
    assert_eq!(steps(&w, c).stage, Stage::Allegations);
    assert!(w.infractions.cases[c as usize].acts.contains(&k), "what you told them yourself stands");
    let al = scenes(&w, yours::ALLEGATIONS)[0];
    let s = scene::open(&mut w, al).unwrap();
    assert_eq!(codes(&s), vec![631, 632]);
    scene::answer(&mut w, al, 632).unwrap();
    let t = w.today;
    run(&mut w, t.add(1_000));
    assert_eq!(steps(&w, c).path, Some(Path::Hearing));
    assert_eq!(steps(&w, c).stage, Stage::Decided);
    let case = &w.infractions.cases[c as usize];
    assert!(case.acts.contains(&k), "a hearing can't undo your own word");
    assert!(
        !case.acts.iter().any(|&x| {
            let a = &w.infractions.acts[x as usize];
            a.by == Party::You && matches!(a.rule, RuleId::UnethicalConduct | RuleId::FailureToCooperate)
        }),
        "the truth is no lie"
    );
    // Saved and loaded, your part reads the same.
    let bytes = rmp_serde::to_vec_named(&w.infractions).unwrap();
    assert_eq!(crate::save::from_bytes::<inf::Infractions>(&bytes).unwrap(), w.infractions);
}

#[test]
fn your_case_limits_your_own_recruiting_and_a_show_cause_shuts_college_jobs() {
    let mut w = super::legacy::seat("college");
    let j = mine(&w);
    w.add_class_aged(17);
    let next = recruiting::next_class(&w);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Life::HighSchool).take(40).collect();
    for &i in &kids {
        w.people[i].class_of = next;
    }
    let id = w.people[kids[0]].player.id;
    assert!(reach::call_rule(&w, id).is_ok(), "{:?}", reach::call_rule(&w, id));
    let visit = kids.iter().find_map(|&i| {
        let id = w.people[i].player.id;
        fc::visit_dates(&w, id, VisitKind::Official).first().map(|d| (i, d.0))
    });
    // A decided case at your program: two weeks without calls, and no
    // official visitors for a year.
    let today = w.today;
    let mut c = inf::Case::new(&w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Office);
    c.yours = true;
    c.penalties = vec![
        Penalty::Calls { from: today, until: today.add(14) },
        Penalty::Visits { cut: 1.0, cap: 0, from: today, until: today.add(365) },
    ];
    w.infractions.cases.push(c);
    let no = reach::call_rule(&w, id).unwrap_err();
    assert!(no.contains("bans recruiting calls"), "{no}");
    if let Some((i, d)) = visit {
        let no = fc::visit_rule(&w, i, VisitKind::Official, d).expect("no official visit left to give");
        assert!(no.contains("NCAA case"), "{no}");
    }
    // A show-cause order shuts college jobs for its years, not high
    // school or NFL ones.
    let me = makeup::your_coach(&w).unwrap();
    w.coaches[me].show_cause = Some(w.year + 2);
    assert!(yours::barred(&w));
    let other = (0..w.programs.len()).find(|&p| p != j && w.programs[p].division == Division::FBS).unwrap();
    let no = market::apply(&mut w, Employer::College(other), Role::HeadCoach).unwrap_err();
    assert!(no.contains("show-cause"), "{no}");
    if let Err(no) = market::apply(&mut w, Employer::HighSchool(0), Role::HeadCoach) {
        assert!(!no.contains("show-cause"), "{no}");
    }
    w.coaches[me].show_cause = Some(w.year - 1);
    assert!(!yours::barred(&w), "it runs out");
}

#[test]
fn a_pick_that_breaks_a_rule_says_which_and_who_would_know() {
    let mut w = world();
    let j = mine(&w);
    let p = (0..w.programs.len()).find(|&p| p != j && w.programs[p].division == Division::FBS).unwrap();
    let i = (0..w.people.len()).rev().find(|&i| w.people[i].stage == Life::Pro).unwrap();
    {
        let x = &mut w.people[i];
        x.stage = Life::College;
        x.college = Some(p);
        x.path = vec![p];
    }
    w.programs[p].roster.push(i);
    // A friend's school calls about a star who wants out: going around his
    // coach is tampering, a ghost transfer before the portal's record a
    // case if it comes out.
    let mut s = Scene::new(Kind::Backchannel, Date::ymd(2026, 1, 10), "test");
    s.a = w.people[i].player.id as u64;
    s.b = 15;
    s.c = p as i64;
    s.f = [0.0, 3.0, 0.0, 0.0];
    s.team = Team::seat(&w);
    backchannel::open(&mut w, &mut s);
    let hint = |code: u32| s.picks.iter().find(|x| x.code == code).map(|x| x.hint.clone()).unwrap_or_default();
    let tamper = hint(152);
    assert!(tamper.contains("It breaks a rule: tampering (a Level"), "{tamper}");
    assert!(tamper.contains("Who would know: the kid"), "{tamper}");
    assert!(hint(154).is_empty() || !hint(154).contains("breaks a rule"), "passing breaks nothing");
}

#[test]
fn a_suspension_is_the_mans_and_leaves_with_him() {
    let mut w = super::legacy::seat("college");
    let j = mine(&w);
    let me = makeup::your_coach(&w).unwrap();
    let other = (0..w.programs.len()).find(|&p| p != j && w.programs[p].head_coach.is_some()).unwrap();
    let him = w.programs[other].head_coach.unwrap();
    let season = w.year;
    let at = |w: &World| inf::suspension::of_season(w, season).iter().map(|x| x.at).collect::<Vec<_>>();
    let ruled = |w: &mut World, coach: Option<usize>| {
        let mut c = inf::Case::new(w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Office);
        c.penalties = vec![Penalty::Suspension {
            program: j,
            season,
            interim: None,
            games: 2,
            coach,
            from: None,
            served: 0,
            by: inf::suspension::By::Ruling,
        }];
        w.infractions.cases.push(c);
    };
    // Ruled at your program on the man who coached it before you: he is a
    // head coach elsewhere now and sits there; you never sit for it.
    ruled(&mut w, Some(him));
    assert_eq!(at(&w), vec![other]);
    // One no college head coach any more sits nowhere.
    w.programs[other].head_coach = None;
    assert!(at(&w).is_empty());
    // Your own sits you, and an older file's sits the program's head coach.
    ruled(&mut w, Some(me));
    ruled(&mut w, None);
    assert_eq!(at(&w), vec![j, j]);
}
