//! National recruiting lane NR5: your players from away name the kids back
//! home (`world/ground/from_away.rs`).

use super::ground_leads::world;
use crate::calendar::Date;
use crate::positions::Position;
use crate::world::World;
use crate::world::background::Bloodline;
use crate::world::folk::bonds::{Bond, Met};
use crate::world::former::{Former, Life, Played};
use crate::world::ground::from_away;
use crate::world::ground::leads::{self, How};
use crate::world::ground::standing::{self, Level};
use crate::world::ground::{Who, people};
use crate::world::{Stage, folk};

fn idx(w: &World, id: u32) -> usize {
    crate::world::scouting::place(w, id).unwrap()
}

/// A school with a head coach in another state than your campus, and
/// another one in that state.
pub(super) fn away_schools(w: &World, prog: usize) -> (usize, usize) {
    let home = w.programs[prog].state;
    let ha = (0..w.high_schools.len())
        .find(|&h| w.high_schools[h].coach.is_some() && w.high_schools[h].state != home)
        .expect("a school away");
    let st = w.high_schools[ha].state;
    let hb = (0..w.high_schools.len()).find(|&h| h != ha && w.high_schools[h].state == st).expect("a second school");
    (ha, hb)
}

/// A man on your staff who isn't you: the one your players tell.
pub(super) fn staff_man(w: &World, prog: usize) -> usize {
    let you = w.career.as_ref().unwrap().coach;
    let p = &w.programs[prog];
    [p.oc, p.dc].into_iter().chain(p.position_coaches.iter().copied()).flatten().find(|&c| c != you).unwrap()
}

fn bond(w: &mut World, id: u32, coach: usize, close: f32, trust: f32, hard: bool) {
    w.folk.bonds.by.entry(id).or_default().retain(|b| b.coach != coach as u32);
    let b = Bond {
        coach: coach as u32,
        close,
        best: close,
        trust,
        fit: 1.0,
        met: Met::Recruited,
        flags: hard as u8,
        weeks: 60,
    };
    w.folk.bonds.by.entry(id).or_default().push(b);
}

/// `n` men put on your roster (the tiny world's program has few or none).
fn roster(w: &mut World, prog: usize, n: usize) -> Vec<usize> {
    let picks: Vec<usize> = (0..w.people.len())
        .rev()
        .filter(|&i| w.people[i].college != Some(prog) && w.people[i].stage != Stage::HighSchool)
        .take(n)
        .collect();
    assert_eq!(picks.len(), n, "men to put on your roster");
    for &i in &picks {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(prog);
        w.programs[prog].roster.push(i);
    }
    picks
}

/// `n` of your players from `hs`, a freshman class, each close to the man
/// (the top of the bond: he'd go through a wall for you), happy.
pub(super) fn players_from(w: &mut World, prog: usize, hs: usize, n: usize, man: usize) -> Vec<u32> {
    let season = w.dates.season;
    let mut ids = Vec::new();
    for i in roster(w, prog, n) {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(prog);
        p.cal.portal = None;
        p.hs = hs;
        p.class_of = season;
        p.mood = 0.0;
        p.stars = 1;
        let id = p.player.id;
        ids.push(id);
        w.folk.bonds.by.entry(id).or_default().clear();
        bond(w, id, man, 0.8, 0.8, true);
    }
    ids
}

/// The kids raw today with the best ceilings in their class, each with a
/// true reason (his father played in the league), at the schools given.
pub(super) fn raw_kids(w: &mut World, kids: &[(u32, usize)]) {
    let season = w.dates.season;
    let by: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![1.0e9; 1000])).collect();
    let ceil: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![-1.0e9; 1000])).collect();
    let mut map: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    for &(id, hs) in kids {
        let i = idx(w, id);
        let p = &mut w.people[i];
        p.hs = hs;
        p.family.bloodline = Bloodline::NflPlayer;
        p.family.older_brother_at = None;
        if p.player.position.kicks() {
            p.player.position = Position::WR;
        }
        map.entry(hs).or_default().push(i);
    }
    w.ground.classes = leads::Classes { day: Some(w.today), by, ceil, kids: map };
    w.folk.ties = Default::default();
}

pub(super) fn back(w: &World) -> Date {
    w.dates.spring_semester
}

#[test]
fn a_player_from_away_names_a_raw_kid_from_his_old_school_and_says_why() {
    let (mut w, prog, _, kids) = world();
    let (ha, _) = away_schools(&w, prog);
    let man = staff_man(&w, prog);
    let ids = players_from(&mut w, prog, ha, 4, man);
    raw_kids(&mut w, &kids.iter().map(|&k| (k, ha)).collect::<Vec<_>>());
    // Only on the days they're back from home.
    let before = back(&w).add(-1);
    from_away::day(&mut w, prog, before);
    assert!(kids.iter().all(|&k| leads::lead(&w, k).is_none()));
    let d = back(&w);
    from_away::day(&mut w, prog, d);
    let named: Vec<_> = kids.iter().filter_map(|&k| leads::lead(&w, k)).collect();
    assert!(!named.is_empty(), "a raw kid with the best ceiling in his class is worth a name");
    for l in &named {
        println!("{}", l.said);
        assert_eq!(l.how, How::Player);
        let Some(Who::Player(by)) = l.from else { panic!("from one of your players: {:?}", l.from) };
        assert!(ids.contains(&by));
        assert!(l.projected, "his film alone wouldn't: it's a projection");
        assert_eq!(l.claim, Some(2), "the top of the class's ceilings");
        assert_eq!(l.level, Level::Home as u8, "his bond is the top: Home");
        assert_eq!(l.man, Some(man as u32), "the man he told is the one he's closest to");
        let kid = &w.people[idx(&w, l.kid)];
        assert!(l.said.contains(&kid.name), "{}", l.said);
        assert!(l.said.ends_with(".\""), "{}", l.said);
    }
    // One name a player.
    let mut by: Vec<Option<Who>> = named.iter().map(|l| l.from).collect();
    by.sort();
    by.dedup();
    assert_eq!(by.len(), named.len());
    // Your staff's memo lists them.
    let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.subject.contains("from home"));
    let mail = mail.expect("the recruiting office's memo");
    println!("{}: {:?}", mail.subject, mail.body);
    assert!(named.iter().all(|l| mail.ids.contains(&l.kid)));
    // His standing reads his bond, and the why says so.
    let Some(Who::Player(by)) = named[0].from else { unreachable!() };
    let why = standing::why(&w, prog, Who::Player(by));
    println!("{why}");
    assert!(why.starts_with("Home"), "{why}");
}

#[test]
fn his_standing_is_his_bond() {
    let (mut w, prog, _, _) = world();
    let man = staff_man(&w, prog);
    let i = roster(&mut w, prog, 1)[0];
    let id = w.people[i].player.id;
    let who = Who::Player(id);
    w.folk.bonds.by.entry(id).or_default().clear();
    assert_eq!(standing::level(&w, prog, who), Level::Stranger, "no bond: a stranger");
    for (close, trust, level) in [
        (0.10, 0.3, Level::Stranger),
        (0.25, 0.3, Level::Known),
        (0.6, 0.4, Level::Known),
        (0.45, 0.6, Level::Trusted),
        (0.6, 0.7, Level::Home),
    ] {
        bond(&mut w, id, man, close, trust, false);
        assert_eq!(standing::level(&w, prog, who), level, "close {close}, trust {trust}");
        assert_eq!(standing::staff(&w, prog, who).1, crate::world::ground::Holder::Coach(man as u32));
    }
    assert!(!people::on_ground(&w, who), "your player is never on Ground's ladder");
    assert_eq!(people::kind(&w, who), people::Kind::Player);
    // A bloom from his word leaves Ground's memory alone.
    let d = w.today;
    standing::bloom(&mut w, prog, who, 10.0, "Told you.".into(), false, d);
    assert!(w.ground.with(who).is_empty());
    println!("{} | {}", people::role(&w, who), standing::why(&w, prog, who));
}

#[test]
fn an_unhappy_player_or_one_from_home_brings_nobody() {
    let (mut w, prog, _, kids) = world();
    let (ha, _) = away_schools(&w, prog);
    let man = staff_man(&w, prog);
    let ids = players_from(&mut w, prog, ha, 4, man);
    raw_kids(&mut w, &kids.iter().map(|&k| (k, ha)).collect::<Vec<_>>());
    for &id in &ids {
        let i = idx(&w, id);
        w.people[i].mood = -1.0;
    }
    let d = back(&w);
    from_away::day(&mut w, prog, d);
    assert!(kids.iter().all(|&k| leads::lead(&w, k).is_none()), "an unhappy man brings nobody");
    // Happy, but from your own state: his school is your ground already.
    let home = w.programs[prog].state;
    let hh = (0..w.high_schools.len()).find(|&h| w.high_schools[h].state == home).expect("a school at home");
    for &id in &ids {
        let i = idx(&w, id);
        w.people[i].mood = 0.0;
        w.people[i].hs = hh;
    }
    raw_kids(&mut w, &kids.iter().map(|&k| (k, hh)).collect::<Vec<_>>());
    from_away::day(&mut w, prog, d);
    assert!(kids.iter().all(|&k| leads::lead(&w, k).is_none()), "lane NR5 is your players from away");
}

#[test]
fn his_brother_comes_first() {
    let (mut w, prog, _, kids) = world();
    let (ha, _) = away_schools(&w, prog);
    let man = staff_man(&w, prog);
    let ids = players_from(&mut w, prog, ha, 1, man);
    raw_kids(&mut w, &kids.iter().map(|&k| (k, ha)).collect::<Vec<_>>());
    // Kid 2's older brother plays for you: your player from his school.
    let b = idx(&w, kids[2]);
    w.people[b].family.older_brother_at = Some(prog);
    let id = ids[0];
    let d = back(&w);
    from_away::day(&mut w, prog, d);
    if leads::lead(&w, kids[2]).is_none() {
        // He didn't speak up after the holidays (one time in ten at the top
        // of the bond): summer workouts.
        let s = w.dates.summer_workouts.0;
        from_away::day(&mut w, prog, s);
    }
    let l = leads::lead(&w, kids[2]).expect("he names his brother first");
    println!("{}", l.said);
    assert_eq!(l.from, Some(Who::Player(id)));
    assert!(l.said.to_lowercase().contains("brother"), "{}", l.said);
    assert!(kids[..2].iter().all(|&k| leads::lead(&w, k).is_none()), "one name a time");
}

#[test]
fn a_7v7_teammate_from_another_school() {
    let (mut w, prog, _, kids) = world();
    let (ha, hb) = away_schools(&w, prog);
    let st = w.high_schools[ha].state;
    // One 7v7 man in his state: everyone there ran with him.
    w.formers.list.retain(|f| !(f.life == Life::Camp && f.area as usize == st));
    let f = Former {
        id: 4_000_000_000,
        name: "Dre Moss".into(),
        ethnicity: crate::world::ethnicity::Ethnicity::Black,
        born: Date::ymd(1990, 3, 1),
        home_state: st as u8,
        hs: ha as u32,
        played: Played { pos: Position::WR, grade: 0, div: 0, college: None, last: 2012, former: None },
        colleges: Vec::new(),
        clubs: Vec::new(),
        coached_by: Vec::new(),
        life: Life::Camp,
        since: 2020,
        coach: None,
        area: st as u8,
        eye: 12,
        straight: 12,
        iq: 10,
        lead: 10,
        agent: None,
    };
    let k = w.formers.list.binary_search_by_key(&f.id, |x| x.id).unwrap_err();
    w.formers.list.insert(k, f);
    let man = staff_man(&w, prog);
    let ids = players_from(&mut w, prog, ha, 4, man);
    for &id in &ids {
        let i = idx(&w, id);
        w.people[i].stars = 2;
        w.people[i].player.position = Position::WR;
        assert_eq!(from_away::seven_man(&w, i), Some(4_000_000_000));
    }
    // A corner a class behind them at another school; his old school has
    // nobody.
    raw_kids(&mut w, &[(kids[0], hb)]);
    let i = idx(&w, kids[0]);
    w.people[i].stars = 2;
    w.people[i].player.position = Position::CB;
    w.people[i].class_of = w.dates.season + 1;
    assert_eq!(people::seven_of(&w, i), Some(Who::SevenOnSeven(4_000_000_000)));
    let d = back(&w);
    from_away::day(&mut w, prog, d);
    let l = leads::lead(&w, kids[0]).expect("his 7v7 teammate");
    println!("{}", l.said);
    assert!(l.said.contains("7v7"), "{}", l.said);
    // His word settles like any teller's: his record with you.
    let Some(who) = l.from else { unreachable!() };
    leads::settle(&mut w, kids[0], true);
    assert_eq!(leads::record(&w, who), (1, 1));
    assert!(folk::person(&w, kids[0]).is_some());
}
