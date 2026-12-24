//! Why a man goes undrafted: what the clubs' doctors read off his record
//! (each injury once, a healed one lighter), only doctors who examined
//! him failing him, the reason in his story and the letter to his college
//! coach.

use super::legacy::seat;
use crate::level_rating::PositionAligner;
use crate::player::{DevelopmentEvent as Ev, SeasonRecord};
use crate::world::folk::Team;
use crate::world::pro::scouts;
use crate::world::recruiting::{self, DraftRun};
use crate::world::scouting::file::medical_truth;
use crate::world::yours::Weight;
use crate::world::{Stage, World};

/// A clean, average body with `rows` seasons played.
fn clean(w: &mut World, i: usize, rows: usize) {
    let p = &mut w.people[i].player;
    let row: SeasonRecord = p.history.first().cloned().expect("a season on record");
    p.history = (0..rows)
        .map(|k| {
            let mut r = row.clone();
            r.age = 15 + k as u32;
            r.events = Default::default();
            r
        })
        .collect();
    p.injury_proneness = 10.0;
    p.longevity = 0.0;
    p.wear = 0.0;
}

/// A major injury `ago` seasons back, with the wear it leaves.
fn hurt(w: &mut World, i: usize, ago: usize, lasting: bool) {
    let p = &mut w.people[i].player;
    let k = p.history.len() - 1 - ago;
    p.history[k].events.add(Ev::MajorInjury);
    if lasting {
        p.history[k].events.add(Ev::LostBurst);
    }
    p.wear += crate::development::MAJOR_WEAR;
}

fn man(w: &World) -> usize {
    w.people.iter().position(|p| p.stage == Stage::Pro && !p.player.history.is_empty()).expect("a pro with a record")
}

#[test]
fn an_injury_counts_once_and_heals() {
    let mut w = seat("nfl");
    let i = man(&w);
    let truth = |w: &mut World, hurts: &[(usize, bool)]| {
        clean(w, i, 8);
        for &(ago, lasting) in hurts {
            hurt(w, i, ago, lasting);
        }
        medical_truth(&w.people[i])
    };
    assert!(truth(&mut w, &[]).abs() < 1e-9, "a clean record is no concern");
    let (fresh, healed, lasting) =
        (truth(&mut w, &[(0, false)]), truth(&mut w, &[(4, false)]), truth(&mut w, &[(4, true)]));
    assert!(healed < fresh && fresh < lasting, "{healed} {fresh} {lasting}");
    // The wear it left is the injury itself, not a second one.
    assert!((fresh - 1.0).abs() < 1e-9 && (healed - 0.5).abs() < 1e-9, "{fresh} {healed}");
    // The Nebraska guard of the played year: as fragile as they come and a
    // healed major two seasons back. A real worry, short of the fail line,
    // so clubs' doctors disagree on him.
    clean(&mut w, i, 9);
    hurt(&mut w, i, 2, false);
    let p = &mut w.people[i].player;
    for k in [0, 1, 7, 8] {
        p.history[k].events.add(Ev::ModerateInjury);
    }
    p.injury_proneness = 20.0;
    p.longevity = -1.1;
    p.wear += 0.37;
    let t = medical_truth(&w.people[i]);
    assert!((1.8..2.4).contains(&t), "{t}");
}

#[test]
fn only_doctors_who_examined_him_fail_him() {
    let mut w = seat("nfl");
    let year = w.year;
    scouts::staff(&mut w, false, year);
    let i = man(&w);
    clean(&mut w, i, 8);
    for ago in [0, 1, 2] {
        hurt(&mut w, i, ago, true);
    }
    let p = &mut w.people[i];
    p.stage = Stage::Declared;
    p.pro = None;
    let (id, d) = (p.player.id, w.today);
    let t = (0..w.clubs.len()).find(|&t| !w.clubs[t].scouts.is_empty()).unwrap();
    w.clubs[t].files.entry(id).or_default().push(scouts::Look {
        who: 0,
        kind: scouts::LookKind::School,
        date: d.add(-60),
    });
    let pos = w.people[i].player.position;
    let align = PositionAligner::for_draft(&[(pos, 60.0)], 1, &crate::league::demand(&w.nfl), 1);
    let board = |w: &World| scouts::board_for(w, t, &[(i, 60.0)], &align);
    w.people[i].cal.combine_invite = false;
    let read = board(&w);
    assert!(!read.failed.contains(&i) && !read.dnd.contains(&i), "read from the records only");
    w.people[i].cal.combine_invite = true;
    let seen = board(&w);
    assert!(read.worried.contains(&i) && seen.worried.contains(&i));
    assert!(seen.failed.contains(&i) && seen.dnd.contains(&i), "failed at the combine");
}

#[test]
fn an_undrafted_man_has_a_reason_and_his_coach_a_letter() {
    let mut w = seat("college");
    let Some(Team::College(c)) = Team::seat(&w) else { panic!("a college seat") };
    // Two of your seniors in a draft nobody has a pick left in: one failed
    // by every club's doctors, one the clubs like. Not an academy: its men
    // owe their service first.
    let c = if crate::world::ncaa::service_academy(&w.programs[c]) {
        let c = w
            .programs
            .iter()
            .position(|p| !crate::world::ncaa::service_academy(p) && p.division == w.programs[c].division)
            .unwrap();
        w.seat.as_mut().unwrap().program = Some(c);
        c
    } else {
        c
    };
    let men: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::Pro && !w.people[i].player.history.is_empty())
        .take(2)
        .collect();
    let (hurt_man, liked) = (men[0], men[1]);
    for &i in &men {
        clean(&mut w, i, 8);
        for club in &mut w.clubs {
            club.roster.retain(|&k| k != i);
        }
        let p = &mut w.people[i];
        p.stage = Stage::Declared;
        p.pro = None;
        p.college = Some(c);
    }
    hurt(&mut w, hurt_man, 0, false);
    let mut boards = vec![scouts::Board::default(); w.clubs.len()];
    for b in &mut boards {
        b.grade.extend([(hurt_man, 72.0), (liked, 70.0)]);
        b.failed.insert(hurt_man);
        b.dnd.insert(hurt_man);
    }
    let run = DraftRun {
        year: w.year,
        pool: vec![(hurt_man, 72.0), (liked, 70.0)],
        boards,
        public_rank: [(hurt_man, 104), (liked, 140)].into_iter().collect(),
        ..Default::default()
    };
    recruiting::draft_end(&mut w, run, None);

    assert_eq!(w.people[hurt_man].stage, Stage::Done);
    let story = &w.people[hurt_man].notes;
    assert!(
        story.iter().any(|n| n.contains("Doctors at every club failed him") && n.contains("major injury he had at 22")),
        "{story:?}"
    );
    assert!(story.last().unwrap().contains("Went undrafted and unsigned"), "{story:?}");

    let news = &w.career.as_ref().unwrap().yours.news;
    let n = news.iter().find(|n| n.key.starts_with("undrafted:")).expect("a letter");
    assert_eq!(n.weight, Weight::Letter);
    let body = n.letter.as_ref().unwrap().body.join("\n");
    let line = |i: usize| {
        let name = w.people[i].name.clone();
        body.lines().find(|l| l.contains(&name)).unwrap_or_else(|| panic!("{name} in {body}")).to_string()
    };
    assert!(line(hurt_man).contains("Doctors at every club failed him"), "{body}");
    if w.people[liked].stage == Stage::Pro {
        assert!(line(liked).contains("signed with the"), "{body}");
    }
}
