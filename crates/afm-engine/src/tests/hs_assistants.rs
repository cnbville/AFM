//! Your high school staff (coaching careers gap 4, `world/hs_assistants.rs`):
//! the coordinators are the school's own coaches of the world, you
//! recommend and the principal hires, letting a man go opens his job, and
//! men retire, step away or are hired away.

use crate::calendar::Date;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::Team;
use crate::world::folk::persona::crowd::{self, Backing};
use crate::world::folk::persona::ear::{Act, Reading};
use crate::world::folk::persona::gameday::group;
use crate::world::folk::persona::knows::Topic;
use crate::world::folk::persona::talk::{channels, stakes};
use crate::world::folk::persona::wants::Kind as WantKind;
use crate::world::folk::persona::{assistant, coaching, makeup};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::hs_assistants::{self as hsa, Who};
use crate::world::{Stage, World};

fn seat() -> (World, usize) {
    let w = super::legacy::seat("hs");
    let h = match Team::seat(&w) {
        Some(Team::High(h)) => h,
        _ => panic!("a high school seat"),
    };
    (w, h)
}

fn staff(w: &World) -> &Vec<crate::world::seat::HsAssistant> {
    &w.career.as_ref().unwrap().hs_staff
}

#[test]
fn your_coordinators_are_the_schools_own_coaches() {
    let (w, h) = seat();
    let s = &w.high_schools[h];
    for a in staff(&w).iter().filter(|a| a.coordinator.is_some()) {
        let c = a.coach.expect("a coordinator is a coach of the world");
        let seat = if a.coordinator == Some(true) { s.oc } else { s.dc };
        assert_eq!(seat, Some(c), "{} holds the school's seat", a.name);
        assert_eq!(w.coaches[c].job.map(|j| j.employer), Some(Employer::HighSchool(h)));
    }
    // Every seat the school has filled is on your list, once.
    for c in [s.oc, s.dc].into_iter().flatten() {
        assert_eq!(staff(&w).iter().filter(|a| a.coach == Some(c)).count(), 1);
    }
    // Slots are kept apart.
    let mut slots: Vec<u32> = staff(&w).iter().map(|a| a.slot).collect();
    slots.sort();
    slots.dedup();
    assert_eq!(slots.len(), staff(&w).len());
    assert!(staff(&w).len() <= hsa::stipends(&w, h));
}

#[test]
fn letting_a_teacher_go_opens_his_room_and_you_can_fill_it() {
    let (mut w, h) = seat();
    let a = staff(&w).iter().find(|a| a.coach.is_none()).cloned().expect("a position coach");
    let room = Role::PositionCoach(Group::ALL[a.group as usize]);
    let text = hsa::let_go(&mut w, a.slot).unwrap();
    assert!(text.contains(&a.name), "{text}");
    assert!(staff(&w).iter().all(|x| x.slot != a.slot));
    assert!(hsa::openings(&w, h).contains(&room), "his room is open");
    // Who applied: a man the principal can take is hired, a man with no
    // opening in his subject isn't.
    let list = hsa::applicants(&w, room);
    assert!(list.len() >= 4, "teachers and walk-ons apply");
    if let Some(no) = list.iter().find(|x| x.blocked.is_some()) {
        assert!(hsa::hire(&mut w, room, no.who.clone()).is_err(), "no opening, no hire");
    }
    let ok = list.iter().find(|x| x.blocked.is_none()).expect("someone the principal can hire").clone();
    let before = staff(&w).len();
    hsa::hire(&mut w, room, ok.who).unwrap();
    assert_eq!(staff(&w).len(), before + 1);
    let new = staff(&w).last().unwrap();
    assert_eq!(new.name, ok.name);
    assert!(new.coach.is_none(), "a position coach stays a teacher on your list");
    assert!(staff(&w).iter().filter(|x| x.slot == new.slot).count() == 1);
}

#[test]
fn letting_your_coordinator_go_puts_him_on_the_market() {
    let (mut w, h) = seat();
    let Some(a) = staff(&w).iter().find(|a| a.coordinator == Some(true)).cloned() else { return };
    let c = a.coach.unwrap();
    hsa::let_go(&mut w, a.slot).unwrap();
    assert!(w.coaches[c].job.is_none(), "out of work");
    assert_eq!(w.high_schools[h].oc, None);
    assert!(staff(&w).iter().all(|x| x.coach != Some(c)));
    assert!(hsa::openings(&w, h).contains(&Role::OffensiveCoordinator));
}

#[test]
fn a_position_coach_moves_up_to_coordinator() {
    let (mut w, h) = seat();
    if let Some(a) = staff(&w).iter().find(|a| a.coordinator == Some(true)).cloned() {
        hsa::let_go(&mut w, a.slot).unwrap();
    }
    let me = w.career.as_ref().unwrap().coach;
    let own = hsa::applicants(&w, Role::OffensiveCoordinator)
        .into_iter()
        .find(|x| matches!(x.who, Who::Own(_)))
        .expect("an offensive position coach of yours");
    let Who::Own(slot) = own.who else { unreachable!() };
    let key = staff(&w).iter().find(|a| a.slot == slot).unwrap().key();
    hsa::hire(&mut w, Role::OffensiveCoordinator, own.who.clone()).unwrap();
    let c = w.high_schools[h].oc.expect("the seat is filled");
    assert_eq!(w.coaches[c].name, own.name);
    assert_eq!(w.coaches[c].mentor, Some(me), "he joins your tree");
    let a = staff(&w).iter().find(|a| a.coach == Some(c)).expect("on your list as your coordinator");
    assert_eq!(a.coordinator, Some(true));
    assert_eq!((a.slot, a.key()), (slot, key), "the same man to the screens and the rulings");
}

#[test]
fn the_world_takes_your_coordinator_and_your_list_follows() {
    let (mut w, h) = seat();
    let Some(c) = w.high_schools[h].dc else { return };
    crate::world::staff::leave(&mut w, c, "retired");
    assert!(staff(&w).iter().all(|a| a.coach != Some(c)));
    assert!(hsa::openings(&w, h).contains(&Role::DefensiveCoordinator));
}

#[test]
fn an_old_teacher_retires_in_the_spring() {
    let (mut w, _) = seat();
    let a = staff(&w).iter().find(|a| a.coach.is_none()).cloned().expect("a position coach");
    let year = w.year;
    if let Some(x) = w.career.as_mut().unwrap().hs_staff.iter_mut().find(|x| x.slot == a.slot) {
        x.born = Date::ymd(year - 95, 1, 1);
        x.age = 95;
    }
    hsa::year(&mut w);
    assert!(staff(&w).iter().all(|x| x.slot != a.slot), "a man of 95 retires");
}

#[test]
fn a_school_in_your_state_hires_your_best_man_away() {
    let (mut w, h) = seat();
    let state = w.high_schools[h].state;
    let Some(s) = (0..w.high_schools.len()).find(|&s| s != h && w.high_schools[s].state == state) else { return };
    let a = staff(&w)
        .iter()
        .find(|a| a.coach.is_none() && Group::ALL[a.group as usize].offense() && a.group != Group::Specialists as u8)
        .cloned();
    let Some(a) = a else { return };
    let year = w.year;
    if let Some(x) = w.career.as_mut().unwrap().hs_staff.iter_mut().find(|x| x.slot == a.slot) {
        x.teaching = 20.0;
        x.since = year - 5;
        x.born = Date::ymd(year - 40, 1, 1);
    }
    w.high_schools[s].resources = 0.2;
    // A school across the state doesn't move a teacher's house; one a drive
    // away calls him.
    w.high_schools[h].town = "Houston".into();
    w.high_schools[s].town = "El Paso".into();
    for y in 0..60 {
        w.year = year + y;
        assert_eq!(hsa::wanted(&w, s, true), None, "nobody moves across Texas for a stipend");
    }
    w.year = year;
    w.high_schools[s].town = "Katy".into();
    let mut hit = None;
    for _ in 0..60 {
        if let Some(i) = hsa::wanted(&w, s, true) {
            hit = Some(i);
            break;
        }
        w.year += 1;
    }
    let i = hit.expect("a good man is called within a few springs");
    if let Some(old) = w.high_schools[s].oc {
        crate::world::staff::leave(&mut w, old, "stepped away");
    }
    hsa::hired_away(&mut w, i, s, true);
    let c = w.high_schools[s].oc.expect("he takes the job");
    assert_eq!(w.coaches[c].name, a.name);
    assert!(staff(&w).iter().all(|x| x.slot != a.slot));
}

// Your assistants in the rooms you talk to (`world/folk/persona/assistant.rs`).

/// The meeting with the staff you inherited seats every man who came with
/// the job, by his own name; a man you hired since isn't one of them.
#[test]
fn the_staff_you_inherit_sit_in_their_meeting() {
    let (mut w, h) = seat();
    let coaches = w.coaches.len();
    let mut s = Scene::new(Kind::Holdover, w.today, "The holdover staff");
    s.a = u64::MAX;
    s.team = Some(Team::High(h));
    scene::add(&mut w, s.clone());
    let held: Vec<_> = staff(&w).iter().filter(|a| a.coach.is_none()).cloned().collect();
    assert!(!held.is_empty(), "the school has position coaches");
    let room = group::room(&w, &s).expect("the staff meet");
    for a in staff(&w) {
        assert_eq!(room.present.iter().filter(|p| p.who == assistant::them(a)).count(), 1, "{} once", a.name);
        assert_eq!(channels::name(&w, assistant::them(a)), a.name);
    }
    assert_eq!(room.present.len(), staff(&w).len(), "nobody else");
    // Each is a man of your staff, on what he sees of his own players.
    let a = &held[0];
    let him = assistant::them(a);
    assert_eq!(makeup::kind(&w, him), WantKind::Staff);
    assert_eq!(assistant::role_words(&w, him).as_deref(), Some(assistant::group(a).coach_title()));
    let words = stakes::stakes(&w, &s, him, &[]).join(" ");
    assert!(words.contains("a coach on his staff"), "{words}");
    // Asked by name, he answers himself.
    let ask = Reading {
        acts: vec![Act::Question { topic: Topic::Football, about: Some(him), words: "And your guys?".into() }],
        ..Reading::default()
    };
    assert_eq!(coaching::answerer(&w, &room, &ask), Some(him));
    // A man you brought in is no holdover, and the world holds no new man.
    w.career.as_mut().unwrap().hs_staff.iter_mut().find(|x| x.slot == a.slot).unwrap().hired = true;
    let room = group::room(&w, &s).expect("the rest still meet");
    assert!(room.present.iter().all(|p| p.who != him));
    assert_eq!(w.coaches.len(), coaches, "the world stores no assistant");
}

/// A position room has its own coach at the board, he backs your line as a
/// college coach does, and the coordinator covers a room with no coach.
#[test]
fn your_position_coach_is_at_the_board_in_his_room() {
    let (mut w, h) = seat();
    let team = Team::High(h);
    let special = Group::Specialists as u8;
    let a = staff(&w).iter().find(|a| a.coach.is_none() && a.group != special).cloned().expect("a position coach");
    let him = assistant::them(&a);
    let g = assistant::group(&a);
    // A second man in the room teaches less, so the first runs it.
    for x in w.career.as_mut().unwrap().hs_staff.iter_mut().filter(|x| x.group == a.group) {
        x.teaching = if x.slot == a.slot { 15.0 } else { 5.0 };
    }
    // The test's school may have no boys on its roster: three play there.
    let at = crate::positions::Position::ALL.into_iter().find(|&p| Group::of(p) == g).unwrap();
    let mut boys: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage != Stage::Done).collect();
    boys.sort_by_key(|&i| w.people[i].stage != Stage::HighSchool);
    boys.truncate(3);
    for &i in &boys {
        let p = &mut w.people[i];
        (p.stage, p.hs, p.player.position) = (Stage::HighSchool, h, at);
    }
    w.high_schools[h].roster = boys;
    let sid = crowd::start_position_room(&mut w, g).unwrap();
    let s = scene::open(&mut w, sid).expect("it opens");
    let room = group::room(&w, &s).expect("a room");
    assert_eq!(crowd::staff(&room).collect::<Vec<_>>(), vec![him], "{} at the board", a.name);
    assert!(crowd::narration(&s).iter().any(|l| l.contains(&format!("{} is at the board", a.name))));
    // He backs you, stays the same man to the ear's keys, and turns cold
    // when it has gone nasty between you.
    assert_eq!(crowd::backing(&w, him), Backing::Backs);
    w.folk.mine.set_trust(makeup::key(him), 0.1);
    assert_eq!(crowd::backing(&w, him), Backing::Against);
    // Your whole staff stand along the wall at a team meeting.
    let wall = crowd::your_staff(&w, team);
    for a in staff(&w) {
        assert_eq!(wall.iter().filter(|&&x| x == assistant::them(a)).count(), 1, "{}", a.name);
    }
    // His room without him: the coordinator on that side covers it.
    w.career.as_mut().unwrap().hs_staff.retain(|x| x.group != g as u8 || x.coordinator.is_some());
    let covers = staff(&w).iter().find(|x| x.coordinator == Some(g.offense())).map(assistant::them);
    assert_eq!(crowd::position_coach(&w, team, g), covers);
}

/// Your position coach's trust in you goes with him when he moves up to
/// coordinator and becomes a coach of the world.
#[test]
fn his_trust_goes_with_him_when_he_moves_up() {
    let (mut w, h) = seat();
    if let Some(a) = staff(&w).iter().find(|a| a.coordinator == Some(true)).cloned() {
        hsa::let_go(&mut w, a.slot).unwrap();
    }
    let own = hsa::applicants(&w, Role::OffensiveCoordinator)
        .into_iter()
        .find(|x| matches!(x.who, Who::Own(_)))
        .expect("an offensive position coach of yours");
    let Who::Own(slot) = own.who else { unreachable!() };
    let him = assistant::them(staff(&w).iter().find(|a| a.slot == slot).unwrap());
    w.folk.mine.set_trust(makeup::key(him), 0.77);
    hsa::hire(&mut w, Role::OffensiveCoordinator, own.who.clone()).unwrap();
    let c = w.high_schools[h].oc.expect("the seat is filled");
    let t = w.folk.mine.trust_of(crate::world::folk::coach_key(c)).expect("his trust in you");
    assert!((t - 0.77).abs() < 0.01, "{t}");
    assert_eq!(w.folk.mine.trust_of(makeup::key(him)), None, "one man, one trust");
    assert!(assistant::of(&w, him).is_none());
}

/// Opens a coordinator's seat of yours, if it isn't open.
fn open_seat(w: &mut World, off: bool) -> Role {
    if let Some(a) = staff(w).iter().find(|a| a.coordinator == Some(off)).cloned() {
        hsa::let_go(w, a.slot).unwrap();
    }
    if off { Role::OffensiveCoordinator } else { Role::DefensiveCoordinator }
}

/// The spring, when no team plays and the school's openings stand.
fn spring(w: &mut World) {
    w.today = Date::ymd(w.year, 3, 2);
}

fn offer(w: &mut World, c: usize, r: Role) -> Result<String, String> {
    crate::world::folk::hiring::offer(w, c, r, Default::default())
}

/// A coordinator let go at another high school who takes the room: for a
/// man in a job it is a step down, out of work it is a job.
fn takes_room(w: &mut World, room: Role) -> usize {
    let ocs: Vec<usize> = w.high_schools.iter().filter_map(|s| s.oc).collect();
    for c in ocs {
        assert!(hsa::judge(w, c, room).is_err(), "no coordinator leaves his seat for a room");
        crate::world::staff::leave(w, c, "fired");
        if hsa::judge(w, c, room).is_ok() {
            return c;
        }
    }
    panic!("nobody out of work takes the room");
}

#[test]
fn a_coach_you_call_needs_no_application() {
    let (mut w, h) = seat();
    spring(&mut w);
    let r = open_seat(&mut w, true);
    let applied: Vec<Who> = hsa::applicants(&w, r).into_iter().map(|a| a.who).collect();
    // Coaches in a job who never applied, and would come.
    let free: Vec<usize> = (0..w.coaches.len())
        .filter(|&c| w.coaches[c].job.is_some() && !applied.contains(&Who::Coach(c)))
        .filter(|&c| hsa::judge(&w, c, r).is_ok())
        .collect();
    let c = *free.first().expect("some coach in a job takes a call");
    let from = w.coaches[c].job.unwrap().employer;
    let text = offer(&mut w, c, r).unwrap();
    assert!(text.contains(&w.coaches[c].name), "{text}");
    assert_eq!(w.high_schools[h].oc, Some(c));
    assert_eq!(w.coaches[c].job.unwrap().employer, Employer::HighSchool(h));
    assert_eq!(w.coaches[c].history.last().unwrap().employer, from, "he left his old job for yours");
    assert_eq!(staff(&w).iter().filter(|a| a.coach == Some(c)).count(), 1);
    assert!(!crate::world::folk::hiring::talking(&w, c));
    // The seat is his now: the next call is refused for that.
    let no = offer(&mut w, free[1], r).unwrap_err();
    assert!(no.contains("isn't open"), "{no}");
}

#[test]
fn every_refusal_gives_its_reason() {
    let (mut w, h) = seat();
    spring(&mut w);
    let r = open_seat(&mut w, false);
    let open = hsa::subject_openings(&w, h);
    let mut said = std::collections::BTreeMap::<String, usize>::new();
    for c in 0..w.coaches.len() {
        let name = w.coaches[c].name.clone();
        let subject = hsa::up_for(&w, r, &Who::Coach(c)).unwrap().subject;
        match hsa::judge(&w, c, r) {
            Ok(()) => {
                assert!(subject.is_none_or(|s| open.contains(&s)), "{name} has a classroom");
                *said.entry("yes".into()).or_default() += 1;
            }
            Err(no) => {
                assert!(!no.contains("up for this job"), "{no}");
                *said.entry(no.replace(&name, "He")).or_default() += 1;
            }
        }
    }
    // An NFL coordinator doesn't come down to a high school's.
    let nfl = w.nfl.iter().find_map(|t| t.oc).expect("an NFL coordinator");
    assert!(hsa::judge(&w, nfl, r).is_err());
    let no = offer(&mut w, nfl, r).unwrap_err();
    assert!(no.contains(&w.coaches[nfl].name), "{no}");
    assert!(w.coaches[nfl].job.is_some(), "a no changes nothing");
    let old = (0..w.coaches.len()).find(|&c| w.coaches[c].retired);
    if let Some(c) = old {
        assert!(offer(&mut w, c, r).unwrap_err().contains("retired"));
    }
    assert!(said.len() > 5, "different men, different reasons: {said:?}");
}

#[test]
fn nobody_who_applied_turns_you_down() {
    let (mut w, _) = seat();
    spring(&mut w);
    for off in [true, false] {
        let r = open_seat(&mut w, off);
        for a in hsa::applicants(&w, r) {
            if let Who::Coach(c) = a.who {
                assert_eq!(hsa::judge(&w, c, r).err(), a.blocked, "{}", a.name);
            }
        }
    }
}

#[test]
fn a_coach_you_call_can_take_a_room_and_move_up() {
    let (mut w, h) = seat();
    spring(&mut w);
    let a = staff(&w).iter().find(|a| a.coach.is_none()).cloned().expect("a position coach");
    hsa::let_go(&mut w, a.slot).unwrap();
    let g = Group::ALL[a.group as usize];
    let room = Role::PositionCoach(g);
    let c = takes_room(&mut w, room);
    offer(&mut w, c, room).unwrap();
    assert!(!hsa::openings(&w, h).contains(&room));
    let mine = crate::world::folk::facts::assistants(&w, Team::High(h));
    assert!(mine.contains(&(c, room)), "he is on your staff to every reader");
    let t = crate::world::legacy::tree::tree(&w).unwrap();
    assert_eq!(t.gen1.iter().filter(|n| n.name == w.coaches[c].name).count(), 1, "on your tree once");
    // He moves up to the open coordinator's seat, once on your list.
    let r = open_seat(&mut w, g.offense());
    let slot = staff(&w).iter().find(|a| a.coach == Some(c)).unwrap().slot;
    hsa::hire(&mut w, r, Who::Own(slot)).unwrap();
    assert_eq!(w.coaches[c].job.map(|j| j.role), Some(r));
    assert_eq!(staff(&w).iter().filter(|a| a.coach == Some(c)).count(), 1);
}

#[test]
fn a_room_coach_is_on_the_market_when_you_leave() {
    let (mut w, _) = seat();
    spring(&mut w);
    let a = staff(&w).iter().find(|a| a.coach.is_none()).cloned().expect("a position coach");
    hsa::let_go(&mut w, a.slot).unwrap();
    let room = Role::PositionCoach(Group::ALL[a.group as usize]);
    let c = takes_room(&mut w, room);
    offer(&mut w, c, room).unwrap();
    let me = w.career.as_ref().unwrap().coach;
    crate::world::staff::leave(&mut w, me, "resigned");
    assert!(w.coaches[c].job.is_none(), "no job is left at a school that keeps no such seat");
    assert!(staff(&w).is_empty());
}

/// Another school with a head coach and an offensive coordinator.
fn other_school(w: &World, h: usize) -> usize {
    (0..w.high_schools.len())
        .find(|&s| s != h && w.high_schools[s].coach.is_some() && w.high_schools[s].oc.is_some())
        .expect("a school the game runs")
}

#[test]
fn a_game_run_schools_coordinators_join_their_head_coachs_tree() {
    let (mut w, h) = seat();
    let s = other_school(&w, h);
    // Every coordinator in the world is on somebody's tree.
    for x in w.high_schools.iter().filter(|x| x.id != h) {
        for c in [x.oc, x.dc].into_iter().flatten() {
            assert!(w.coaches[c].mentor.is_some_and(|m| m != c), "{} is on a tree", w.coaches[c].name);
        }
    }
    // A new hire joins the man who hired him, and the world grows by him alone.
    let (head, old) = (w.high_schools[s].coach.unwrap(), w.high_schools[s].oc.unwrap());
    crate::world::staff::leave(&mut w, old, "stepped away");
    let n = w.coaches.len();
    let state = w.high_schools[s].state;
    let c = crate::world::staff::new_hs_coach(&mut w, state, 30);
    crate::world::staff::hire(&mut w, c, Employer::HighSchool(s), Role::OffensiveCoordinator);
    assert_eq!(w.coaches[c].mentor, Some(head));
    assert_eq!(w.coaches.len(), n + 1);
    // A second high school job leaves him on it.
    crate::world::staff::leave(&mut w, c, "left for another job");
    let t = (0..w.high_schools.len()).find(|&t| t != s && t != h && w.high_schools[t].coach.is_some()).unwrap();
    if let Some(o) = w.high_schools[t].oc {
        crate::world::staff::leave(&mut w, o, "stepped away");
    }
    crate::world::staff::hire(&mut w, c, Employer::HighSchool(t), Role::OffensiveCoordinator);
    assert_eq!(w.coaches[c].mentor, Some(head), "the first head coach he learned under");
    // The first college head coach he works for takes him onto his tree.
    let p = (0..w.programs.len()).find(|&p| w.programs[p].head_coach.is_some()).unwrap();
    let boss = w.programs[p].head_coach;
    crate::world::staff::leave(&mut w, c, "left for another job");
    crate::world::staff::hire(&mut w, c, Employer::College(p), Role::PositionCoach(Group::QB));
    assert_eq!(w.coaches[c].mentor, boss);
}

#[test]
fn your_man_stays_on_your_tree_when_he_climbs() {
    let (mut w, h) = seat();
    let me = w.career.as_ref().unwrap().coach;
    let state = w.high_schools[h].state;
    let c = crate::world::staff::new_hs_coach(&mut w, state, 30);
    if let Some(o) = w.high_schools[h].oc {
        crate::world::staff::leave(&mut w, o, "stepped away");
    }
    crate::world::staff::hire(&mut w, c, Employer::HighSchool(h), Role::OffensiveCoordinator);
    assert_eq!(w.coaches[c].mentor, Some(me));
    // On your tree once, not once as a coach and once as a name.
    let t = crate::world::legacy::tree::tree(&w).unwrap();
    assert_eq!(t.gen1.iter().filter(|n| n.name == w.coaches[c].name).count(), 1);
    crate::world::staff::leave(&mut w, c, "left for another job");
    let p = (0..w.programs.len()).find(|&p| w.programs[p].head_coach.is_some()).unwrap();
    crate::world::staff::hire(&mut w, c, Employer::College(p), Role::PositionCoach(Group::QB));
    assert_eq!(w.coaches[c].mentor, Some(me));
}

#[test]
fn an_older_files_assistants_join_the_tree_on_load() {
    let (mut w, h) = seat();
    let s = other_school(&w, h);
    let (head, oc) = (w.high_schools[s].coach.unwrap(), w.high_schools[s].oc.unwrap());
    // His head coach in his first season there, from the school's rows.
    w.coaches[oc].mentor = None;
    w.coaches[oc].history.clear();
    let first = w.high_schools[s].seasons.iter().find(|r| r.year >= w.coaches[oc].job.unwrap().since);
    let want = first.map_or(Some(head), |r| r.coach);
    let n = w.coaches.len();
    w.after_load();
    assert_eq!(w.coaches[oc].mentor, want);
    assert_eq!(w.coaches.len(), n, "nobody new is stored");
    // A man with no assistant's job behind him joins nobody's.
    assert!(w.coaches[head].mentor != Some(head));
}
