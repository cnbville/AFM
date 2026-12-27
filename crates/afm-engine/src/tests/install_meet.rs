//! The spring install comes to you first (hands-on sanity check, lane J18;
//! `world/folk/install_meet.rs`): a staff meeting a week before each
//! install, at every seat; each answer installs what it says; left to the
//! staff, the install runs as before and the morning report says what went
//! in; AI staffs install exactly as before.

use crate::calendar::Date;
use crate::world::World;
use crate::world::big_days;
use crate::world::decisions::{self, Source};
use crate::world::folk::install_meet::{self, MEET_AHEAD, SET_AHEAD};
use crate::world::folk::scene::{self, Kind};
use crate::world::front_office::Duty;
use crate::world::option_staff;
use crate::world::systems::{self, FRONTS, Kind as SysKind, OFFENSES, OPTION, SHELLS};

use super::legacy;

/// Sets the meeting for the next install from the day it goes on the list;
/// returns its scene id and the install day.
fn set(w: &mut World) -> (u32, Date) {
    let install = install_meet::next_install(w).expect("a next install");
    let meet = install.add(-MEET_AHEAD);
    // The day before it is set, nothing.
    install_meet::day(w, meet.add(-SET_AHEAD - 1));
    assert!(!w.folk.scenes.iter().any(|s| s.kind == Kind::InstallMeeting), "set three weeks ahead, not sooner");
    install_meet::day(w, meet.add(-SET_AHEAD));
    let s = w.folk.scenes.iter().find(|s| s.kind == Kind::InstallMeeting).expect("the meeting is set");
    assert_eq!(s.date, meet, "a week before the install");
    let id = s.id;
    // Set once.
    install_meet::day(w, meet.add(-SET_AHEAD + 1));
    assert_eq!(w.folk.scenes.iter().filter(|s| s.kind == Kind::InstallMeeting).count(), 1);
    (id, install)
}

/// The meeting held: the answer codes of the systems picked (a slot within
/// each kind; None goes with his case).
fn hold(w: &mut World, id: u32, picks: [Option<usize>; 3]) -> scene::Scene {
    let meet = w.folk.scenes.iter().find(|s| s.id == id).unwrap().date;
    w.today = meet;
    let mut s = scene::open(w, id).expect("it opens on its day");
    for (k, pick) in picks.iter().enumerate() {
        assert!(!s.done, "kind {k} is on the table");
        assert!(!s.docs.is_empty(), "the staff's table is there");
        let his = s.picks.iter().find(|p| p.mv == "Agree" || p.mv == "Your call").map(|p| p.code);
        let code = match pick {
            Some(i) => 9600 + 10 * k as u32 + *i as u32,
            None => his.expect("his case is an answer"),
        };
        let p = s.picks.iter().find(|p| p.code == code).unwrap_or_else(|| panic!("{code} on the table: {:?}", s.picks));
        assert!(!p.hint.is_empty() && !p.hint.contains('{'), "{:?}", p.hint);
        s = scene::answer(w, id, code).expect("the answer lands");
    }
    assert!(s.done, "three answers end it: {:?}", s.picks);
    s
}

/// What runs at a college program now, as slots within each kind.
fn slots(w: &World, p: usize) -> (usize, usize, usize) {
    let i = w.programs[p].installed;
    (i.off, i.front, i.shell)
}

/// A system of the kind other than `not`.
fn other(n: usize, not: usize) -> usize {
    (not + 1) % n
}

#[test]
fn the_meeting_is_set_ahead_on_the_list_and_among_the_huge_dates() {
    let mut w = legacy::seat("college");
    let (id, install) = set(&mut w);
    let meet = install.add(-MEET_AHEAD);
    // Before its day it is on the list with its date.
    let open = decisions::open(&w);
    let d = open.iter().find(|d| d.source == Source::Meeting(id)).expect("on the list of what needs you");
    assert_eq!(d.kind, "A meeting set");
    assert!(d.what.contains(&crate::calendar::date_text(meet)), "{}", d.what);
    assert!(!d.holds && d.if_not.contains("coordinators"), "{:?}", d.if_not);
    // A huge date of yours: a holiday comes back for it.
    let ahead = big_days::ahead(&w, install);
    assert!(ahead.iter().any(|b| b.date == meet && b.mine), "{ahead:?}");
}

#[test]
fn each_answer_installs_what_it_says_and_ai_staffs_install_as_before() {
    let mut w = legacy::seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let (id, install) = set(&mut w);
    let (off, front, shell) = slots(&w, p);
    // An offense that is neither what runs now nor the coordinator's case.
    w.today = install.add(-MEET_AHEAD);
    let theirs = install_meet::read(&w, SysKind::Offense).map(|x| x.pick);
    let want_off = (0..OFFENSES.len()).find(|&i| i != off && Some(i) != theirs).unwrap();
    let want_shell = other(SHELLS.len(), shell);
    let s = hold(&mut w, id, [Some(want_off), None, Some(want_shell)]);
    assert!(s.outcome.iter().any(|o| o.contains(&install_meet::name(SysKind::Offense, want_off))), "{:?}", s.outcome);
    // A system picked against his case becomes your firm guideline.
    assert_eq!(w.plans.guide.system.to, Some(OFFENSES[want_off]));
    // The install on its day, against the same world with no answers.
    w.today = install;
    // The same world with no meeting held (a seat's world is the same on
    // every build).
    let mut plain = legacy::seat("college");
    plain.today = install;
    systems::spring_install(&mut w);
    systems::spring_install(&mut plain);
    let (o, f, sh) = slots(&w, p);
    assert_eq!((o, sh), (want_off, want_shell), "your picks went in");
    let staff_front =
        w.folk.scenes.iter().find(|s| s.id == id).unwrap().docs[1].rows.iter().position(|r| r.cells[1] == "His pick");
    if let Some(sf) = staff_front {
        assert_eq!(f, sf, "his front went in, as you agreed");
    }
    assert!(f < FRONTS.len() && front < FRONTS.len());
    assert!(w.plans.install_call.is_none(), "the answers are spent");
    // No act in the morning report: you decided it all.
    assert!(!w.front_office.report.acts.iter().any(|a| a.duty == Duty::Install));
    // Every other program installs exactly as without the meeting.
    for q in (0..w.programs.len()).filter(|&q| q != p) {
        assert_eq!(slots(&w, q), slots(&plain, q), "program {q}");
        let (a, b) = (w.programs[q].installed, plain.programs[q].installed);
        assert_eq!((a.off_known, a.def_known, a.by), (b.off_known, b.def_known, b.by), "program {q}");
    }
}

#[test]
fn left_to_the_staff_the_install_runs_as_before_and_the_report_says_why() {
    let mut w = legacy::seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let (id, install) = set(&mut w);
    w.today = install.add(-MEET_AHEAD);
    let s = scene::hand(&mut w, id).expect("handed");
    assert!(s.done && s.handed.is_some());
    assert!(w.plans.install_call.is_none(), "nothing decided");
    w.today = install;
    systems::spring_install(&mut w);
    let acts: Vec<_> = w.front_office.report.on(install).filter(|a| a.duty == Duty::Install).collect();
    assert_eq!(acts.len(), 1, "one line in the morning report");
    let a = acts[0];
    let (o, _, _) = slots(&w, p);
    assert!(a.what.contains(&install_meet::name(SysKind::Offense, o)), "{}", a.what);
    assert!(a.why.contains("the offense:") && a.why.contains("the coverage:"), "{}", a.why);
    assert_eq!(a.door.screen, "plans");
}

#[test]
fn the_nfl_and_a_high_school_get_the_meeting_before_their_own_install() {
    // The NFL: the new league year.
    let mut w = legacy::seat("nfl");
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let (id, install) = set(&mut w);
    assert_eq!(install, w.season_dates(w.season_of(install)).league_year.date);
    let off = w.clubs[t].installed.off;
    // No option in the pros.
    let want = other(SysKind::Offense.common().len(), off);
    assert_eq!(install_meet::read(&w, SysKind::Offense).unwrap().read.len(), SysKind::Offense.common().len());
    hold(&mut w, id, [Some(want), None, None]);
    w.today = install;
    crate::world::pro::league_year(&mut w, install);
    assert_eq!(w.clubs[t].installed.off, want, "your offense went in at the league year");
    assert!(w.plans.install_call.is_none());

    // A high school: summer camp, August 1.
    let mut w = legacy::seat("hs");
    let (id, install) = set(&mut w);
    assert_eq!((install.month(), install.day()), (8, 1));
    let shell = w.plans.hs_install.map_or(0, |x| x.1.shell);
    let want = other(SHELLS.len(), shell);
    hold(&mut w, id, [None, None, Some(want)]);
    w.today = install;
    crate::world::hs_year::camp_install(&mut w);
    assert_eq!(w.plans.hs_install.map(|x| x.1.shell), Some(want), "your coverage went in at camp");
}

/// Air Force with its coordinator from the option while it runs something
/// else, as a file from before the option loads (`option_staff::after_load`).
fn academy_without_it() -> (World, usize) {
    let mut w = legacy::seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    assert!(crate::world::ncaa::service_academy(&w.programs[p]));
    // Fit is read against the typical college player at each job. A world works
    // him out every spring and on load; this one is filled by hand and had
    // none, so every roster read the option six to eight points too low.
    w.system_norms = systems::system_norms(&w);
    let oc = w.programs[p].oc.expect("a coordinator");
    assert!(option_staff::from_it(&w, oc), "an academy's coordinator comes from it");
    w.programs[p].installed.off = 4;
    (w, p)
}

#[test]
fn at_your_academy_the_option_is_offered_and_goes_in_only_when_you_say_so() {
    // Your coordinator would put it in; you don't answer: your offense stays,
    // and the morning report says so.
    let (mut w, p) = academy_without_it();
    let (id, install) = set(&mut w);
    w.today = install.add(-MEET_AHEAD);
    assert_eq!(install_meet::read(&w, SysKind::Offense).unwrap().pick, OPTION, "his case is the option");
    scene::hand(&mut w, id).expect("handed");
    w.today = install;
    systems::spring_install(&mut w);
    assert_eq!(w.programs[p].installed.off, 4, "never put in for you");
    let act = w.front_office.report.on(install).find(|a| a.duty == Duty::Install).expect("a line in the report");
    assert!(act.why.contains("only when you say so"), "{}", act.why);

    // Said at the meeting, it goes in, at the cost of learning it.
    let (mut w, p) = academy_without_it();
    let (id, install) = set(&mut w);
    let s = hold(&mut w, id, [Some(OPTION), None, None]);
    assert!(s.outcome.iter().any(|o| o.contains(&install_meet::name(SysKind::Offense, OPTION))), "{:?}", s.outcome);
    w.today = install;
    systems::spring_install(&mut w);
    assert_eq!(w.programs[p].installed.off, OPTION, "it went in on your word");
    assert!(w.programs[p].installed.off_known < 1.0, "a new offense to learn");
}
