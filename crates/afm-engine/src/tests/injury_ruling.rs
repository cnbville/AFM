//! An injury ruling names the injury (screen gaps 12-22, gap 14): the
//! second-opinion meeting says what he has, his position, each choice's
//! time out and the risk on his return from the training room's own record,
//! and who starts in his place; its choices are named by what they do; and
//! at a school, rushing him back moves the day he is out of practice and
//! games, as it did only for a pro before. The trainer's report reads the
//! same record, not a fixed sentence by rehab tier.

use super::legacy::seat;
use crate::game::sim::InjuryKind;
use crate::player::PlayingTime;
use crate::training::seat::Hurt;
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, life};
use crate::world::{Stage, World};

/// Your college program with one of your starters fresh off a knee injury
/// that keeps him out 42 days, kept as every game injury is: the training
/// room's list and the part's healing record.
fn hurt(kind: InjuryKind) -> (World, Team, u32) {
    let mut w = seat("college");
    w.add_class_aged(19);
    let team = Team::seat(&w).unwrap();
    let p = w.seat.and_then(|s| s.program).unwrap();
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let year = w.year;
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Starter);
    w.programs[p].roster.push(i);
    let id = w.people[i].player.id;
    let today = w.today;
    w.training.hurt.push(Hurt { id, kind: Some(kind), from: today, until: today.add(42), how: "game".into() });
    w.training.log_hurt(id, kind, 42, today);
    (w, team, id)
}

fn text(s: &Scene) -> String {
    s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_ruling_names_the_injury_each_choices_time_and_risk() {
    let (mut w, team, id) = hurt(InjuryKind::Knee);
    let mut s = Scene::new(Kind::SecondOpinion, w.today, "His injury");
    s.a = id as u64;
    s.team = Some(team);
    let sid = scene::add(&mut w, s);
    let s = scene::open(&mut w, sid).unwrap();
    let said = text(&s);
    assert!(said.contains("knee"), "{said}");
    let i = crate::world::folk::person(&w, id).unwrap();
    assert!(said.contains(w.people[i].player.position.name()), "{said}");
    assert!(said.contains("weeks"), "{said}");
    // The choices by what they do, never a talk's move words.
    let moves: Vec<&str> = s.picks.iter().map(|p| p.mv.as_str()).collect();
    assert_eq!(moves, ["Second opinion", "Our doctors' plan", "Back early"]);
    assert!(s.picks.iter().all(|p| p.hint.contains("weeks") || p.hint.contains("days")), "{:?}", s.picks);
    // One row a choice, each with its time out, its day and the risk.
    let doc = s.docs.iter().find(|d| d.title == "Your call").expect("the choices' table");
    assert_eq!(doc.rows.len(), 3);
    assert!(doc.rows.iter().all(|r| r.cells.len() == doc.cols.len() && r.cells.iter().all(|c| !c.is_empty())));
    // Rushed back, the knee is weaker on his return than on the plan's day.
    assert!(doc.rows[2].cells[3].contains("times as likely"), "{:?}", doc.rows[2].cells);
    assert_ne!(doc.rows[1].cells[1], doc.rows[2].cells[1], "rushed back is less time out");
}

#[test]
fn rushing_a_school_man_back_moves_his_day_out_but_not_his_healing() {
    let (mut w, team, id) = hurt(InjuryKind::Hamstring);
    let until = w.training.hurt_on(id, w.today).unwrap().until;
    let healed = w.training.healing[&id].back;
    let (cleared, _) = life::rush_back(&mut w, team, id);
    let now = w.training.hurt_on(id, w.today).map(|h| h.until);
    if cleared {
        let back = now.unwrap();
        assert!(back < until, "back sooner: {back:?} against {until:?}");
        assert_eq!(w.today.days_to(back), 42 * 3 / 4);
        // The part heals on its own day, so he plays on it weaker.
        assert_eq!(w.training.healing[&id].back, healed);
        assert!(w.training.hurt_out(id, w.today));
    } else {
        assert_eq!(now, Some(until), "a trainer who refuses keeps the day");
    }
}

#[test]
fn the_trainers_report_reads_the_training_room() {
    let (mut w, team, id) = hurt(InjuryKind::Shoulder);
    let mut s = Scene::new(Kind::Trainer, w.today, "The trainer's report");
    s.team = Some(team);
    let sid = scene::add(&mut w, s);
    let s = scene::open(&mut w, sid).unwrap();
    let doc = s.docs.iter().find(|d| d.title == "Who's hurt").unwrap();
    let row = doc.rows.iter().find(|r| r.pid == Some(id)).expect("the hurt man is on the list");
    assert!(row.cells[2].contains("shoulder"), "{:?}", row.cells);
    assert!(row.cells[3].contains("weeks"), "{:?}", row.cells);
}
