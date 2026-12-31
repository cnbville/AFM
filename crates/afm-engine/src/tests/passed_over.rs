//! Why a man goes undrafted: what the clubs' doctors read off his record
//! (each injury once, a healed one lighter), only doctors who examined
//! him failing him, the reason in his story and the letter to his college
//! coach; and what of it gets out to the public before the draft.

use super::legacy::seat;
use super::nil::season_row;
use crate::attributes::Attr;
use crate::level_rating::PositionAligner;
use crate::player::{DevelopmentEvent as Ev, Level, PlayingTime, SeasonRecord};
use crate::positions::Position;
use crate::world::folk::Team;
use crate::world::pro::scouts;
use crate::world::recruiting::{self, DraftRun};
use crate::world::scouting::file::medical_truth;
use crate::world::scouting::{med_news, public, workouts};
use crate::world::yours::Weight;
use crate::world::{DraftRead, Stage, World};

/// A clean, average body with `rows` seasons played.
fn clean(w: &mut World, i: usize, rows: usize) {
    let p = &mut w.people[i].player;
    // A tiny world's pros carry no seasons of their own.
    let row = season_row(Level::FBS, PlayingTime::Starter, 60.0);
    p.history = (0..rows).map(|k| SeasonRecord { age: 15 + k as u32, ..row.clone() }).collect();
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
    w.people.iter().position(|p| p.stage == Stage::Pro).expect("a pro to borrow")
}

#[test]
fn an_injury_counts_once_and_heals() {
    let mut w = seat("nfl");
    let i = man(&w);
    // As heavy as the usual man, so his build is no worry of its own.
    let p = &mut w.people[i].player;
    p.body.weight = crate::body::combine_size(p.position).2;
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

/// Clubs' doctors' worries get out between the combine and the draft, and
/// only the public's read moves with them.
#[test]
fn the_public_hears_the_clubs_doctors() {
    let mut w = seat("nfl");
    let year = w.year;
    scouts::staff(&mut w, false, year);
    let mine = w.seat.and_then(|s| s.nfl_team).expect("a club");
    // Failed by every club over three injuries on his record; failed as
    // widely with nothing on it (only his frail body, which no paper can
    // know); and clean.
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).take(3).collect();
    for (k, &i) in men.iter().enumerate() {
        clean(&mut w, i, 8);
        let p = &mut w.people[i];
        p.stage = Stage::Declared;
        p.pro = None;
        p.cal.combine_invite = true;
        p.cal.draft_read = Some(DraftRead { grade: 90.0 - k as f64, score: 90.0 - k as f64, round: 1 });
        let look = scouts::Look { who: 0, kind: scouts::LookKind::School, date: w.today.add(-60) };
        let id = w.people[i].player.id;
        for c in &mut w.clubs {
            c.roster.retain(|&k| k != i);
            c.files.entry(id).or_default().push(look);
        }
    }
    let (hurt_man, frail, sound) = (men[0], men[1], men[2]);
    for ago in [0, 1, 2] {
        hurt(&mut w, hurt_man, ago, true);
    }
    w.people[frail].player.injury_proneness = 20.0;
    w.people[frail].player.wear = 12.0;
    assert!(medical_truth(&w.people[frail]) > 3.0, "a doctor would fail him");
    let id = |w: &World, i: usize| w.people[i].player.id;
    let (from, draft) = (w.dates.combine_end, w.dates.draft[0].date);

    w.today = from;
    med_news::day(&mut w, from);
    assert_eq!(med_news::heard(&w, id(&w, hurt_man)), (0, 0), "nothing before the combine is over");
    let (mut d, mut last) = (from, 0.0);
    while d < draft {
        d = d.add(1);
        w.today = d;
        med_news::day(&mut w, d);
        let now = med_news::price(&w, id(&w, hurt_man));
        assert!(now >= last, "each failed physical that comes out weighs more: {last} to {now}");
        last = now;
    }
    let (all, failed) = med_news::heard(&w, id(&w, hurt_man));
    assert!(all > 3 && failed == all, "most of the league failed him: {all} {failed}");
    assert!(w.scouting.predraft.medicals.iter().all(|m| m.team != mine), "your own doctors keep quiet");
    assert!(med_news::words(&w, id(&w, hurt_man)).unwrap().contains("failed him on his physical"));
    for i in [frail, sound] {
        assert_eq!(med_news::heard(&w, id(&w, i)), (0, 0));
        assert_eq!(public::spring_news(&w, id(&w, i)), 0.0);
    }
    // The public's read falls; the one the clubs start from stands.
    w.today = draft;
    let reading = public::Reading::of(&w, &men);
    assert!(reading.score(&w, hurt_man).unwrap() < reading.score(&w, sound).unwrap());
    assert_eq!(w.people[hurt_man].cal.draft_read.unwrap().grade, 90.0);
    let ranks = crate::world::scouting::board::public_ranks(&w);
    assert!(ranks[&id(&w, hurt_man)] > ranks[&id(&w, sound)], "behind the sound man on the public's list");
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
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).take(2).collect();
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

/// The public's boards move on published workouts, on what men ranked there
/// usually run: a great day lifts a man, a poor one drops him, a usual one
/// hardly shows, and a man who skips the combine waits for his pro day. The
/// clubs' starting read stands.
#[test]
fn the_public_moves_on_workouts() {
    let mut w = seat("nfl");
    let year = w.year;
    scouts::staff(&mut w, false, year);
    let men: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Pro && p.player.position == Position::WR
        })
        .take(4)
        .collect();
    assert_eq!(men.len(), 4, "four receivers to borrow");
    let (program, w_id) = (0, w.programs[0].id);
    // The same body, on four testing days: the ratings behind the drills.
    for (k, &i) in men.iter().enumerate() {
        clean(&mut w, i, 8);
        let p = &mut w.people[i];
        p.stage = Stage::Declared;
        p.pro = None;
        p.college = Some(program);
        p.cal.pro_position = None;
        p.cal.combine_invite = true;
        p.cal.draft_read = Some(DraftRead { grade: 80.0, score: 80.0 - 0.01 * k as f64, round: 2 });
        let level = [99.0, 60.0, 99.0, 82.0][k];
        for a in [Attr::Speed, Attr::Acceleration, Attr::Agility, Attr::Jumping, Attr::Flexibility, Attr::LowerBody] {
            p.player.attributes.set(a, level);
        }
        for c in &mut w.clubs {
            c.roster.retain(|&x| x != i);
        }
    }
    let [fast, slow, skipped, usual] = men[..] else { unreachable!() };
    let id = |w: &World, i: usize| w.people[i].player.id;
    w.scouting.predraft.choices.insert(id(&w, skipped), crate::world::scouting::predraft::SKIP_COMBINE);
    let score = |w: &World, i: usize| public::spring_news(w, id(w, i));

    w.today = w.dates.combine_end;
    recruiting::combine(&mut w);
    let (up, down, still) = (score(&w, fast), score(&w, slow), score(&w, usual));
    assert!(up > 0.5 && down < -0.5, "{up} {down}");
    assert!(still.abs() < up.min(-down), "a usual day moves a man less: {still}");
    assert_eq!(score(&w, skipped), 0.0, "nothing to read yet");
    let said = workouts::words(&w, id(&w, fast)).unwrap();
    assert!(said.0 && said.1.contains("the combine"), "{}", said.1);
    assert!(!workouts::words(&w, id(&w, slow)).unwrap().0);
    let ranks = crate::world::scouting::board::public_ranks(&w);
    assert!(ranks[&id(&w, fast)] < ranks[&id(&w, slow)]);
    assert!(men.iter().all(|&i| w.people[i].cal.draft_read.unwrap().grade == 80.0), "December's read stands");

    // His pro day comes out for him alone, and the talk cools by the draft.
    let day = w.today.add(20);
    w.today = day;
    let first = *workouts::of(&w, id(&w, fast)).unwrap();
    workouts::pro_day(&mut w, w_id, day);
    assert_eq!(*workouts::of(&w, id(&w, fast)).unwrap(), first, "tested once");
    assert!(workouts::of(&w, id(&w, skipped)).unwrap().pro_day && score(&w, skipped) > 0.5);
    w.today = w.dates.draft[0].date;
    let last = score(&w, fast);
    assert!(last > 0.4 * up && last < up, "{up} settles to {last}");
}
