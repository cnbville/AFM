//! A leaver's file closes (sanity check J4, `world/folk/leaving.rs`): his
//! time at a team ending closes what is keyed to him there, at your team
//! and at an AI team; a man in the portal is still his team's until he
//! lands; a dismissal closes his file the night it happens and holds him
//! out until he lands; a save from before it cleans up on load; a released
//! pro owes his old club none of its own games.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::world::data::Division;
use crate::world::decisions::{self, Source};
use crate::world::folk::ai_promise::{AiPromise, From};
use crate::world::folk::leaving::{self, Exit, STORIES};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
use crate::world::folk::{self as folk, Team, rules};
use crate::world::storylines::catalogue::{CATALOGUE, by_key};
use crate::world::storylines::{self as sl, K, Phase, Spot, Who};
use crate::world::{PortalEntry, Stage, World};

/// `n` college sophomores put on program `p`.
fn men(w: &mut World, p: usize, n: usize) -> Vec<usize> {
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    assert_eq!(v.len(), n);
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        w.programs[p].roster.push(i);
    }
    v
}

/// Your FBS program with one sophomore on it, its books read once.
fn yours() -> (World, usize, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let i = men(&mut w, p, 1)[0];
    leaving::night(&mut w);
    (w, p, i)
}

/// Another FBS program than the ones given.
fn other(w: &World, not: &[usize]) -> usize {
    (0..w.programs.len()).find(|&j| w.programs[j].division == Division::FBS && !not.contains(&j)).unwrap()
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// He enters the portal: still on his team's books.
fn to_portal(w: &mut World, i: usize) {
    let d = w.today;
    w.people[i].cal.portal =
        Some(PortalEntry { entered: d, decide_by: d.add(14), why: "playing time", held: false, looking: false });
}

/// His transfer lands at program `to`.
fn land(w: &mut World, i: usize, to: usize) {
    for p in w.programs.iter_mut() {
        p.roster.retain(|&x| x != i);
    }
    w.programs[to].roster.push(i);
    w.people[i].college = Some(to);
    w.people[i].cal.portal = None;
}

/// A story he leads at `team`.
fn story(w: &mut World, team: Team, i: usize, kind: K) -> u32 {
    let t = sl::team_key(team);
    let spot = Spot::new(kind, sl::subj(sl::tcode(t), id(w, i) as u64)).team(t).lead(Who::Player(id(w, i))).public();
    sl::notice(w, spot).expect("the story opens")
}

/// A one-on-one with him today that waits on you.
fn meeting(w: &mut World, i: usize) -> u32 {
    let mut s = Scene::new(Kind::OneOnOne, w.today, format!("A talk with {}", w.people[i].name));
    s.a = id(w, i) as u64;
    s.stops = true;
    s.team = Team::seat(w);
    scene::add(w, s)
}

/// Your open promises to him.
fn open_promises(w: &World, i: usize) -> usize {
    let who = id(w, i);
    w.folk.promises.iter().filter(|p| p.kept.is_none() && p.to == PromiseTo::Player(who)).count()
}

/// The needs list's entries about him (his name, his meeting, his story).
fn needs(w: &World, i: usize, meet: u32, sid: u32) -> Vec<String> {
    let name = folk::plain(&w.people[i].name);
    decisions::open(w)
        .into_iter()
        .filter(|d| d.what.contains(&name) || d.source == Source::Meeting(meet) || d.source == Source::Story(sid))
        .map(|d| d.what)
        .collect()
}

/// A closed story: resolved, on `ending`, its last beat saying how he left.
fn closed(w: &World, sid: u32, ending: &str) -> String {
    let s = w.storylines.get(sid).expect("the story is kept");
    assert_eq!(s.phase, Phase::Resolved, "the story closes");
    assert_eq!(s.def().ending_key(s.ending), ending);
    let beat = s.beats.last().expect("a closing beat").text.clone();
    assert!(beat.contains("That ends it at"), "{beat}");
    beat
}

#[test]
fn a_suspended_man_who_lands_elsewhere_leaves_nothing_open_at_your_program() {
    let (mut w, p, i) = yours();
    let who = id(&w, i);
    let team = Team::College(p);
    let to = other(&w, &[p]);
    talks::promise(&mut w, PromiseTo::Player(who), PromiseKind::Start, 0);
    let until = rules::after_games(&w, team, 2);
    rules::sit(&mut w, who, until, "suspended 2 games for missed classes".into(), Some(team));
    let sid = story(&mut w, team, i, K::TeamRules);
    let meet = meeting(&mut w, i);
    assert_eq!(open_promises(&w, i), 1);
    assert!(rules::sitting(&w, who, w.today));
    assert!(!needs(&w, i, meet, sid).is_empty(), "before: he is on the needs list");

    // A night with nothing changed closes nothing.
    leaving::night(&mut w);
    assert_eq!(open_promises(&w, i), 1);
    assert!(rules::sitting(&w, who, w.today));

    land(&mut w, i, to);
    leaving::night(&mut w);
    assert_eq!(open_promises(&w, i), 0, "no open promise");
    let p0 = w.folk.promises.iter().find(|x| x.to == PromiseTo::Player(who)).unwrap();
    assert!(p0.quiet(), "he left on his own: it closes quietly");
    assert!(!rules::sitting(&w, who, w.today), "no suspension row");
    assert!(!w.folk.out.iter().any(|x| x.0 == who));
    assert!(!w.folk.leaving.sat.iter().any(|s| s.id == who));
    let beat = closed(&w, sid, "left");
    assert!(beat.contains("transferred to"), "{beat}");
    assert!(w.folk.scenes.iter().any(|s| s.id == meet && s.done), "the meeting is off");
    assert!(needs(&w, i, meet, sid).is_empty(), "nothing about him on the needs list: {:?}", needs(&w, i, meet, sid));
}

#[test]
fn an_ai_programs_promise_sit_and_story_close_when_he_lands_elsewhere() {
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let j = other(&w, &[mine]);
    let to = other(&w, &[mine, j]);
    let i = men(&mut w, j, 1)[0];
    let who = id(&w, i);
    let team = Team::College(j);
    let year = w.year;
    w.folk.ai_promises.promises.push(AiPromise {
        to: who,
        prog: j as u16,
        from: From::Transfer,
        made: w.today,
        season: year,
        belief: 0.6,
        ..Default::default()
    });
    let until = w.today.add(20);
    rules::ai_sit(&mut w, who, until, team);
    let sid = story(&mut w, team, i, K::TeamRules);
    leaving::night(&mut w);
    assert!(rules::sitting(&w, who, w.today), "on its books, the sit holds");
    assert!(w.folk.ai_promises.promises.iter().any(|x| x.to == who && x.kept.is_none() && !x.lapsed));

    land(&mut w, i, to);
    leaving::night(&mut w);
    let x = w.folk.ai_promises.promises.iter().find(|x| x.to == who).unwrap();
    assert!(x.lapsed && x.kept.is_none(), "he left on his own: it lapses");
    assert!(!rules::sitting(&w, who, w.today), "no suspension row");
    assert!(!w.folk.leaving.sat.iter().any(|s| s.id == who));
    closed(&w, sid, "left");
}

#[test]
fn a_man_in_the_portal_is_still_yours_until_he_lands() {
    let (mut w, p, i) = yours();
    let who = id(&w, i);
    let team = Team::College(p);
    talks::promise(&mut w, PromiseTo::Player(who), PromiseKind::Snaps, 0);
    let until = w.today.add(20);
    rules::sit(&mut w, who, until, "suspended for curfew".into(), Some(team));
    let sid = story(&mut w, team, i, K::TeamRules);
    to_portal(&mut w, i);
    leaving::night(&mut w);
    assert!(leaving::in_portal(&w, who) && leaving::on_books(&w, i, team));
    assert_eq!(open_promises(&w, i), 1, "his promise stays open");
    assert!(rules::sitting(&w, who, w.today), "his sit stays");
    assert!(w.storylines.get(sid).unwrap().phase.open(), "his story stays open");

    let to = other(&w, &[p]);
    land(&mut w, i, to);
    leaving::night(&mut w);
    assert_eq!(open_promises(&w, i), 0);
    assert!(!rules::sitting(&w, who, w.today));
    closed(&w, sid, "left");
}

#[test]
fn a_dismissal_closes_his_file_and_holds_him_out_until_he_lands() {
    let (mut w, p, i) = yours();
    let who = id(&w, i);
    let team = Team::College(p);
    talks::promise(&mut w, PromiseTo::Player(who), PromiseKind::Start, 0);
    let sid = story(&mut w, team, i, K::TeamRules);
    rules::dismiss(&mut w, i, team, "a DUI");
    leaving::night(&mut w);
    let p0 = w.folk.promises.iter().find(|x| x.to == PromiseTo::Player(who)).unwrap();
    assert_eq!(p0.kept, Some(false), "you dismissed him: broken");
    let beat = closed(&w, sid, "dismissed");
    assert!(beat.contains("dismissed"), "{beat}");
    assert!(leaving::on_books(&w, i, team), "on the books until his next school takes him");
    assert!(rules::sitting(&w, who, w.today), "and out of the games");

    let to = other(&w, &[p]);
    land(&mut w, i, to);
    leaving::night(&mut w);
    assert!(!rules::sitting(&w, who, w.today), "his new school's games are his to play");
    assert!(!w.folk.leaving.sat.iter().any(|s| s.id == who));
}

#[test]
fn a_save_from_before_cleans_up_on_load() {
    let (mut w, p, i) = yours();
    let who = id(&w, i);
    let team = Team::College(p);
    talks::promise(&mut w, PromiseTo::Player(who), PromiseKind::Start, 0);
    // What an old save kept: a promise with no team, a sit with no team.
    w.folk.promises.last_mut().unwrap().team = None;
    let until = w.today.add(20);
    w.folk.out.push((who, until, "suspended 2 games for missed classes".into()));
    w.folk.out.push((who, until, "away with his family".into()));
    let sid = story(&mut w, team, i, K::TeamRules);
    let meet = meeting(&mut w, i);
    let to = other(&w, &[p]);
    land(&mut w, i, to);
    w.folk.leaving = Default::default();

    leaving::after_load(&mut w);
    assert_eq!(open_promises(&w, i), 0);
    assert_eq!(
        w.folk.out.iter().filter(|x| x.0 == who).map(|x| x.2.as_str()).collect::<Vec<_>>(),
        vec!["away with his family"],
        "your sit goes, his family's goes with him"
    );
    closed(&w, sid, "left");
    assert!(w.folk.scenes.iter().any(|s| s.id == meet && s.done));
    assert_eq!(w.folk.leaving.team, Some(team), "your books start from today's");
    assert!(needs(&w, i, meet, sid).is_empty());
}

#[test]
fn a_released_pro_owes_his_old_club_none_of_its_games() {
    let mut w = seat("nfl");
    let Some(team @ Team::Nfl(t)) = Team::seat(&w) else { panic!("an NFL seat") };
    let i = w.clubs[t].roster[0];
    w.people[i].pro.as_mut().unwrap().suspended = 4;
    rules::club_sit(&mut w, i, team, 2);
    assert_eq!(w.people[i].pro.as_ref().unwrap().suspended, 6);
    leaving::night(&mut w);
    // A week served: the club's games go first.
    let week = w.dates.nfl_kickoff.add(5);
    crate::world::people::pro_trouble_week(&mut w, week);
    assert_eq!(w.people[i].pro.as_ref().unwrap().suspended, 5);
    assert_eq!(w.folk.leaving.sat.iter().find(|s| s.id == id(&w, i)).map(|s| s.games), Some(1));

    let today = w.today;
    crate::world::pro::release(&mut w, i, today, "released");
    leaving::night(&mut w);
    assert_eq!(w.people[i].pro.as_ref().unwrap().suspended, 4, "the league's four go with him");
    assert!(!w.folk.leaving.sat.iter().any(|s| s.id == id(&w, i)));
}

#[test]
fn every_closing_ending_is_one_of_its_kinds() {
    let exits = [
        Exit::Dismissed,
        Exit::Released,
        Exit::Traded,
        Exit::Transferred,
        Exit::Declared,
        Exit::Graduated,
        Exit::Walked,
        Exit::Away,
        Exit::Retired,
        Exit::Gone,
    ];
    for kind in STORIES {
        let d = &CATALOGUE[by_key(kind).unwrap_or_else(|| panic!("{kind} is a kind")) as usize];
        for e in exits {
            let end = leaving::ending(kind, e);
            assert!(d.endings.iter().any(|x| x.0 == end), "{kind} has no ending {end}");
        }
    }
}
