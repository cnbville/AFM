//! A case that is open when you take the job (screen gap 4 of 22 December
//! 2026, `infractions::arrive`, `infractions::heard`): it becomes yours with
//! the meetings a case opened under you has, at a college, a high school and
//! an NFL club; the job says so before you sign; your boss raises it first;
//! what he asks leaves out what a ruling closed; each step reaches you with
//! its numbers; nothing before your time is held against you.

use crate::calendar::Date;
use crate::calendar::infractions::{Body, Grade, RuleId};
use crate::world::World;
use crate::world::bar::Rung;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::bar_goals;
use crate::world::folk::boss::{self, Goal, GoalKind};
use crate::world::folk::scene::{self, Kind};
use crate::world::infractions::case::{self, Class, Stage, Steps};
use crate::world::infractions::{self as inf, Case, Channel, Forum, Gain, Org, Party, Penalty, arrive, heard, yours};
use crate::world::staff;
use crate::world::yours::Weight;

fn world(level: &str) -> World {
    let mut w = super::legacy::seat(level);
    w.recording = true;
    crate::world::finance::ensure(&mut w);
    if level == "hs" {
        w.hs_season = Some(crate::world::hs_year::new_season(&w));
    }
    case::day(&mut w);
    w
}

/// An FBS program that isn't yours, with a head coach and a coordinator.
fn other(w: &World) -> usize {
    let mine = Team::seat(w);
    (0..w.programs.len())
        .find(|&j| {
            let p = &w.programs[j];
            mine != Some(Team::College(j)) && p.division == Division::FBS && p.head_coach.is_some() && p.oc.is_some()
        })
        .expect("another FBS program")
}

fn run(w: &mut World, days: i32) {
    for _ in 0..days {
        w.today = w.today.add(1);
        case::day(w);
    }
}

/// An open case at a place over its coordinator's (or booster's) act under
/// the head coach of the day, at a step due in `left` days.
fn open(w: &mut World, at: Org, forum: Body, rule: RuleId, by: Party, stage: Stage, left: i32) -> u32 {
    let head = arrive_head(w, at);
    let mut a = inf::Act::new(w, rule, at, by);
    a.willful = true;
    a.head = head;
    a.dollars = 60_000.0;
    a.gained = Gain::Signed;
    a.other = Some(Party::Player(4_000_001));
    a.date = Some(w.today.add(-200));
    let k = inf::act(w, a);
    let mut c = Case::new(w, Forum::Rules(forum), at, Channel::Knower);
    c.opened = Some(w.today.add(-60));
    c.year = w.today.year();
    let mut s = Steps::at(stage, w.today.add(left));
    if stage != Stage::Investigation {
        s.notice = Some(w.today.add(-10));
    }
    c.steps = Some(Box::new(s));
    let id = inf::open(w, c, &[k]);
    w.infractions.open.push(id);
    id
}

fn arrive_head(w: &World, at: Org) -> Option<usize> {
    match at {
        Org::Program(j) => w.programs[j].head_coach,
        Org::School(h) => w.high_schools[h].coach,
        Org::Club(t) => w.nfl[t].head_coach,
    }
}

fn college_case(w: &mut World, j: usize, stage: Stage, left: i32) -> u32 {
    let oc = w.programs[j].oc.expect("a coordinator");
    open(w, Org::Program(j), Body::Ncaa, RuleId::RecruitInducement, Party::Coach(oc), stage, left)
}

/// The open compliance meetings about a case, by moment.
fn meetings(w: &World, c: u32) -> Vec<u64> {
    w.folk.scenes.iter().filter(|s| s.kind == Kind::Compliance && s.a == c as u64 && !s.done).map(|s| s.b).collect()
}

fn news<'a>(w: &'a World, key: &str) -> Option<&'a crate::world::yours::News> {
    w.career.as_ref()?.yours.news.iter().rev().find(|n| n.key.starts_with(key))
}

fn body(n: &crate::world::yours::News) -> String {
    n.letter.as_ref().map_or(String::new(), |l| l.body.join(" "))
}

#[test]
fn a_college_job_brings_its_open_case_with_it() {
    let mut w = world("college");
    w.today = Date::ymd(2037, 2, 1);
    let j = other(&w);
    let c = college_case(&mut w, j, Stage::Investigation, 120);
    assert!(!w.infractions.cases[c as usize].yours && meetings(&w, c).is_empty());

    // Before you sign: the school tells the man it wants (its athletic
    // director may call it routine); the open list of jobs shows only what
    // is public.
    let told = arrive::disclose(&w, Org::Program(j), true);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("investigating the program") || told[0].contains("calls it routine"), "{told:?}");
    assert!(arrive::disclose(&w, Org::Program(j), false).is_empty(), "nobody has written about it");
    assert!(arrive::places(&w).contains(&Org::Program(j)));

    let trust = w.folk.mine.trust.clone();
    staff::take_job(&mut w, Employer::College(j), Role::HeadCoach);
    assert!(w.infractions.cases[c as usize].yours && yours::plays(&w, c));
    let y = yours::yours(&w, c).unwrap().clone();
    assert_eq!((y.inherited, y.raised), (Some(w.today), false));
    // The same two meetings as a case opened under you.
    assert_eq!(meetings(&w, c), vec![yours::INQUIRY, yours::INTERVIEW]);
    let at = w.folk.scenes.iter().find(|s| s.kind == Kind::Compliance && s.b == yours::INQUIRY && !s.done).unwrap();
    assert_eq!(at.date, w.today.add(2), "your boss has the first word");
    let letter = body(news(&w, &format!("case:{c}:walked")).expect("what you walked into"));
    assert!(letter.contains("The NCAA has been investigating") && letter.contains("before your time"), "{letter}");

    // Your boss raises it at the first meeting, before the goals, once.
    let firsts: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| s.kind == Kind::BossFirst && s.team == Some(Team::College(j)) && !s.done && s.c == 0)
        .map(|s| s.id)
        .collect();
    assert_eq!(firsts.len(), 1, "one first meeting");
    w.today = w.today.add(1);
    let s = scene::open(&mut w, firsts[0]).expect("the meeting");
    let said: String = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
    assert!(said.contains("something you walked into") && said.contains("The NCAA has been investigating"), "{said}");
    assert!(yours::yours(&w, c).unwrap().raised);
    assert!(arrive::raise(&mut w).iter().all(|l| !l.contains("walked into")), "raised once");
    assert!(w.folk.mine.trust.len() >= trust.len(), "nobody's trust goes over it");
}

#[test]
fn each_step_of_a_case_you_walked_into_has_its_meeting() {
    // The notice is in: the path is yours to pick.
    let mut w = world("college");
    w.today = Date::ymd(2037, 2, 1);
    let j = other(&w);
    let c = college_case(&mut w, j, Stage::Allegations, 40);
    assert_eq!(arrive::disclose(&w, Org::Program(j), false).len(), 1, "a notice is public");
    staff::take_job(&mut w, Employer::College(j), Role::HeadCoach);
    let m = meetings(&w, c);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0] != yours::INQUIRY && m[0] != yours::INTERVIEW, "the notice, not the inquiry");

    // As an assistant it is the head coach's to answer; promoted, yours.
    let mut w = world("college");
    w.today = Date::ymd(2037, 2, 1);
    let j = other(&w);
    let c = college_case(&mut w, j, Stage::Investigation, 200);
    staff::take_job(&mut w, Employer::College(j), Role::OffensiveCoordinator);
    assert!(w.infractions.cases[c as usize].yours && !yours::plays(&w, c));
    assert!(meetings(&w, c).is_empty());
    let n = news(&w, &format!("case:{c}:walked")).expect("you hear of it all the same");
    assert_eq!(n.weight, Weight::Letter);
    w.today = w.today.add(30);
    staff::take_job(&mut w, Employer::College(j), Role::HeadCoach);
    assert!(yours::plays(&w, c));
    assert_eq!(meetings(&w, c), vec![yours::INQUIRY, yours::INTERVIEW]);
}

#[test]
fn a_ruling_on_the_old_staff_stops_you_with_its_numbers_and_leaves_you_out() {
    let mut ruled = false;
    for n in 0..8 {
        let mut w = world("college");
        w.today = Date::ymd(2037, 2, 1 + n);
        let j = other(&w);
        let c = college_case(&mut w, j, Stage::Investigation, 90);
        staff::take_job(&mut w, Employer::College(j), Role::HeadCoach);
        let me = w.career.as_ref().unwrap().coach;
        // The one step of his to judge: whether the proof stands.
        w.infractions.cases[c as usize].steps.as_mut().unwrap().stage = Stage::Allegations;
        w.infractions.cases[c as usize].steps.as_mut().unwrap().notice = Some(w.today);
        for _ in 0..900 {
            run(&mut w, 1);
            if matches!(w.infractions.cases[c as usize].steps.as_ref().unwrap().stage, Stage::Decided | Stage::Closed) {
                break;
            }
        }
        let x = &w.infractions.cases[c as usize];
        if !x.ruled {
            assert!(news(&w, &format!("case:{c}:closed")).is_some(), "a case that closes says so");
            continue;
        }
        ruled = true;
        let r = news(&w, &format!("case:{c}:ruling")).expect("the ruling reaches you");
        assert_eq!(r.weight, Weight::Stop);
        let text = body(r);
        assert!(text.contains("before you took over"), "{text}");
        for l in heard::penalty_lines(&w, c) {
            assert!(text.contains(&l) && !l.contains(": year"), "{l} in {text}");
        }
        assert!(
            x.penalties.iter().all(|p| !matches!(p, Penalty::Suspension { coach, .. } if *coach == Some(me))
                && !matches!(p, Penalty::ShowCause { coach, .. } if *coach == me)),
            "you don't sit for the staff before you: {:?}",
            x.penalties
        );
        break;
    }
    assert!(ruled, "one of eight is proven");
}

/// The old staff's lies to the investigators about their own time are no
/// break under you. They were booked under whoever was head coach when the
/// investigation ended, so a new coach was charged for his predecessor's
/// cover-up, sat eight games and was fired for cause in his first July.
#[test]
fn the_old_staff_s_lies_about_their_own_time_are_not_yours() {
    let mut w = world("college");
    let j = other(&w);
    let old = w.programs[j].head_coach.unwrap();
    let oc = w.programs[j].oc.unwrap();
    let c = college_case(&mut w, j, Stage::Investigation, 30);
    let k = w.infractions.cases[c as usize].acts[0];
    staff::take_job(&mut w, Employer::College(j), Role::HeadCoach);
    let me = w.career.as_ref().unwrap().coach;
    let man = |who, said| yours::Answer { who, act: k, part: inf::Part::Did, said, inside: false };
    let y = w.infractions.cases[c as usize].steps.as_mut().unwrap().yours.get_or_insert_default();
    y.said = Some(yours::Said::Truth);
    y.men = vec![
        man(Party::Coach(oc), yours::Said::Denied),
        man(Party::Coach(old), yours::Said::Denied),
        man(Party::Aide(Org::Program(j), inf::Aide::Recruiting), yours::Said::Refused),
    ];
    let acts = yours::after_proof(&mut w, c, vec![k]);
    assert_eq!(acts.len(), 4, "two lies and a refusal");
    for &a in &acts {
        assert_eq!(w.infractions.acts[a as usize].head, Some(old), "{:?}", w.infractions.acts[a as usize]);
    }
    assert!(!yours::any_on_your_watch(&w, c), "nothing in it happened under you");
    let x = &mut w.infractions.cases[c as usize];
    let s = x.steps.as_mut().unwrap();
    s.stage = Stage::Decided;
    s.grade = Some(Grade::LevelI);
    s.charges = vec![RuleId::HeadCoachResponsibility];
    assert_eq!(case::charged_head(&w, c), Some(old));
    let before = boss::trust(&w, Team::College(j));
    yours::decided(&mut w, c);
    assert_eq!(boss::trust(&w, Team::College(j)), before, "and it costs you nothing with your boss");
    assert!(!meetings(&w, c).contains(&yours::DECISION));
    // Your own lie about it is yours.
    w.infractions.acts[k as usize].knew.push(inf::Knower { who: Party::You, part: inf::Part::Knew });
    let y = w.infractions.cases[c as usize].steps.as_mut().unwrap().yours.as_mut().unwrap();
    y.said = Some(yours::Said::Denied);
    y.men.clear();
    let acts = yours::after_proof(&mut w, c, vec![k]);
    assert_eq!(w.infractions.acts[*acts.last().unwrap() as usize].head, Some(me));
}

/// A case that names one man over the breaks charges him alone. One on
/// the man before you isn't yours because a slip under you is in it too.
#[test]
fn a_charge_on_the_coach_before_you_is_none_of_yours() {
    // The later break under you: a slip, then a willful one of your staff's
    // that the old coach has no part in, then the same with the old coach
    // having known of his own staff's.
    for (willful, knew, on_you) in [(false, false, false), (true, false, true), (true, true, false)] {
        let mut w = world("college");
        let j = other(&w);
        let old = w.programs[j].head_coach.unwrap();
        let c = college_case(&mut w, j, Stage::Resolution, 30);
        let first = w.infractions.cases[c as usize].acts[0];
        if knew {
            w.infractions.acts[first as usize].knew =
                vec![inf::Knower { who: Party::Coach(old), part: inf::Part::Knew }];
        }
        staff::take_job(&mut w, Employer::College(j), Role::HeadCoach);
        let me = w.career.as_ref().unwrap().coach;
        let mut a = w.infractions.acts[first as usize].clone();
        a.by = Party::Aide(Org::Program(j), inf::Aide::Recruiting);
        a.willful = willful;
        a.head = Some(me);
        a.date = Some(w.today);
        a.knew.clear();
        let k = inf::act(&mut w, a);
        let x = &mut w.infractions.cases[c as usize];
        x.acts.push(k);
        x.ruled = true;
        x.decided = Some(w.today);
        let s = x.steps.as_mut().unwrap();
        s.stage = Stage::Decided;
        s.grade = Some(Grade::LevelI);
        s.charges = vec![RuleId::HeadCoachResponsibility];
        assert_eq!(case::charged_head(&w, c), Some(if on_you { me } else { old }), "willful {willful}, knew {knew}");
        yours::decided(&mut w, c);
        assert_eq!(meetings(&w, c).contains(&yours::DECISION), on_you, "willful {willful}, knew {knew}");
    }
}

#[test]
fn a_closed_postseason_comes_off_what_your_boss_asks() {
    let mut w = world("college");
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    let season = w.dates.season;
    assert!(w.today < w.dates.fall_camp && w.today.year() == season, "before its season");
    w.folk.goals.clear();
    for kind in [GoalKind::Postseason, GoalKind::Title, GoalKind::Reach(Rung::Playoffs), GoalKind::Crowds] {
        w.folk.goals.push(Goal { kind, season, deal: 0, met: None, set_on: w.today, talk: false, tier: 0 });
    }
    assert!(boss::hold_to_ban(&mut w).is_empty() && w.folk.goals.len() == 4, "no ban, nothing changes");
    assert_eq!(arrive::asked_instead(&w, Team::College(j)), None);
    w.programs[j].era.ban_until = season;
    let off = boss::hold_to_ban(&mut w);
    assert_eq!(off.len(), 3, "{off:?}");
    let kinds: Vec<GoalKind> = w.folk.goals.iter().map(|g| g.kind).collect();
    assert_eq!(kinds, vec![GoalKind::Crowds, GoalKind::Clean]);
    assert!(boss::hold_to_ban(&mut w).is_empty(), "once");
    let asks = arrive::asked_instead(&w, Team::College(j)).expect("no playoff to ask for");
    assert!(asks.contains(&format!("through the {season} season")), "{asks}");
    let drawn = boss::draft_goals(&w, Team::College(j));
    assert!(drawn.contains(&GoalKind::Clean) && !drawn.contains(&GoalKind::Postseason), "{drawn:?}");
    assert!(!drawn.contains(&GoalKind::Title));
    // Nor is a good or a special year one he can't have.
    let above = boss::draft_all(&w, Team::College(j));
    assert!(
        above.iter().all(|(g, _)| bar_goals::rung(Team::College(j), *g)
            .is_none_or(|r| !bar_goals::played_after(Team::College(j), r))),
        "{above:?}"
    );
    // The job's file says what still runs.
    let runs = arrive::disclose(&w, Org::Program(j), false);
    assert!(runs.iter().any(|l| l == &format!("No postseason through the {season} season.")), "{runs:?}");
}

#[test]
fn a_club_s_and_a_school_s_open_case_come_with_the_job_too() {
    // The league office.
    let mut w = world("nfl");
    let Some(Team::Nfl(t0)) = Team::seat(&w) else { panic!("an NFL seat") };
    let t = crate::world::franchise::active_teams_in(&w, w.year)
        .into_iter()
        .find(|&t| t != t0 && w.nfl[t].head_coach.is_some())
        .unwrap();
    let gm = Party::Coach(w.nfl[t].head_coach.unwrap());
    let c = open(&mut w, Org::Club(t), Body::League, RuleId::NflTampering, gm, Stage::Investigation, 60);
    assert_eq!(arrive::disclose(&w, Org::Club(t), true).len(), 1);
    staff::take_job(&mut w, Employer::Nfl(t), Role::HeadCoach);
    assert!(yours::plays(&w, c));
    assert_eq!(meetings(&w, c).len(), 1, "your owner on the league's questions");
    assert!(body(news(&w, &format!("case:{c}:walked")).unwrap()).contains("The league office"));

    // A state association.
    let mut w = world("hs");
    let Some(Team::High(h0)) = Team::seat(&w) else { panic!("a high school seat") };
    let h = (0..w.high_schools.len()).find(|&h| h != h0 && w.high_schools[h].coach.is_some()).unwrap();
    let by = Party::Coach(w.high_schools[h].coach.unwrap());
    let c = open(&mut w, Org::School(h), Body::Association, RuleId::UndueInfluence, by, Stage::Investigation, 40);
    assert_eq!(arrive::disclose(&w, Org::School(h), true).len(), 1);
    staff::take_job(&mut w, Employer::HighSchool(h), Role::HeadCoach);
    assert!(yours::plays(&w, c));
    assert_eq!(meetings(&w, c).len(), 1, "your principal on the association's questions");
    assert!(body(news(&w, &format!("case:{c}:walked")).unwrap()).contains("The state association"));
}

#[test]
fn an_old_job_s_case_goes_quiet_once_you_leave() {
    let mut w = world("college");
    w.today = Date::ymd(2037, 2, 1);
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    let oc = w.programs[j].oc.or(w.programs[j].dc).unwrap();
    let c = open(
        &mut w,
        Org::Program(j),
        Body::Ncaa,
        RuleId::RecruitInducement,
        Party::Coach(oc),
        Stage::Investigation,
        30,
    );
    let next = other(&w);
    staff::take_job(&mut w, Employer::College(next), Role::HeadCoach);
    for _ in 0..900 {
        run(&mut w, 1);
        let keys: Vec<&String> = w.career.as_ref().unwrap().yours.news.iter().map(|n| &n.key).collect();
        assert!(!keys.iter().any(|k| k.starts_with(&format!("case:{c}:"))), "{keys:?}");
    }
    assert!(matches!(w.infractions.cases[c as usize].steps.as_ref().unwrap().stage, Stage::Decided | Stage::Closed));
}

/// The save and the load, and a file from before this lane: its open case
/// becomes yours, and its ruling gets its numbers back.
#[test]
fn a_file_keeps_the_case_yours_and_an_old_one_is_put_right() {
    let mut w = world("college");
    w.today = Date::ymd(2037, 2, 1);
    let j = other(&w);
    let c = college_case(&mut w, j, Stage::Investigation, 120);
    staff::take_job(&mut w, Employer::College(j), Role::HeadCoach);
    let f = std::env::temp_dir().join(format!("afm-arrive-{}.afmworld", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f).unwrap();
    let y = yours::yours(&r, c).unwrap();
    assert!(r.infractions.cases[c as usize].yours && y.inherited == Some(w.today) && !y.raised);
    assert_eq!(meetings(&r, c), meetings(&w, c), "no second round of meetings");
    let told = |w: &World| w.career.as_ref().unwrap().yours.news.len();
    assert_eq!(told(&r), told(&w));

    // As main kept it: the case never became yours, and a decided one lost
    // its numbers.
    let ids: Vec<u32> = w.folk.scenes.iter().filter(|s| s.kind == Kind::Compliance).map(|s| s.id).collect();
    w.folk.scenes.retain(|s| !ids.contains(&s.id));
    w.infractions.cases[c as usize].yours = false;
    w.infractions.cases[c as usize].steps.as_mut().unwrap().yours = None;
    let mut o = Case::new(&w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Paper);
    let decided = w.today.add(-100);
    (o.opened, o.decided, o.ruled, o.year) = (Some(decided.add(-300)), Some(decided), true, 2036);
    o.penalties = vec![
        Penalty::Probation { until: Date::ymd(decided.year() + 4, decided.month(), decided.day()) },
        Penalty::Fine { dollars: 13_500_000.0, who: None },
        Penalty::Postseason { years: 1, until: 2037 },
        Penalty::Vacated { season: 2035, wins: 1 },
    ];
    let mut s = Steps::at(Stage::Decided, decided);
    (s.grade, s.class) = (Some(Grade::LevelI), Some(Class::Aggravated));
    o.steps = Some(Box::new(s));
    let words = case::penalty_words(&w, &o);
    let fine = &words[1];
    let lost =
        format!("Level I, aggravated: years of probation, {fine}, year without a postseason, win vacated from 2035.");
    o.ruling = lost.clone();
    let o = inf::open(&mut w, o, &[]);
    w.programs[j].story.push((2036, format!("The NCAA ruled. {lost}")));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f).unwrap();
    let _ = std::fs::remove_file(&f);
    let want = format!("Level I, aggravated: {}.", words.join(", "));
    assert!(want.contains("four years of probation") || want.contains("4 years of probation"), "{want}");
    assert_eq!(r.infractions.cases[o as usize].ruling, want);
    assert!(r.programs[j].story.iter().any(|s| s.1 == format!("The NCAA ruled. {want}")));
    assert!(r.infractions.cases[c as usize].yours && yours::plays(&r, c));
    assert_eq!(meetings(&r, c), vec![yours::INQUIRY, yours::INTERVIEW], "it is yours from the load on");
}
