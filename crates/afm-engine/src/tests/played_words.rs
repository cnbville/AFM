//! Words and reasons on screen, from the played college year (24 December
//! 2026): a line says what it is about, a story has its reason, nobody
//! talks to himself and a holiday names what it costs.

use super::legacy::seat;
use crate::calendar::Date;
use crate::game::stats::GameStats;
use crate::player::PlayingTime;
use crate::world::coach::Role;
use crate::world::folk::scene::{self, Kind, Scene, Who as InRoom};
use crate::world::folk::talks::{self, Reason};
use crate::world::folk::{Team, boss, dialogue, facts};
use crate::world::names::surname_of;
use crate::world::seat::SeatGame;
use crate::world::storylines::detect::weekly;
use crate::world::storylines::{self as sl, BeatKind, K, Spot, Who, tell, view};
use crate::world::{Stage, World, big_days};

/// `n` college sophomores put on your program.
fn men(w: &mut World, n: usize) -> Vec<usize> {
    let p = w.seat.and_then(|s| s.program).unwrap();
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

fn you(w: &World) -> usize {
    crate::world::stories::seat_coach(w).unwrap()
}

/// A story of `kind` led by `lead` at your team.
fn story(w: &mut World, kind: K, man: usize) -> sl::Story {
    let lead = Who::Player(w.people[man].player.id);
    let t = sl::team_key(Team::seat(w).unwrap());
    let spot = Spot::new(kind, sl::subj(sl::tcode(t), kind.id() as u64)).team(t).lead(lead).public();
    let id = sl::notice(w, spot).expect("the story opens");
    w.storylines.get(id).unwrap().clone()
}

#[test]
fn a_surname_is_never_a_suffix() {
    for (full, last) in [
        ("Troy McLeod Jr.", "McLeod"),
        ("Marcus Davis III", "Davis"),
        ("Stanley II", "Stanley"),
        ("Tom Hadley", "Hadley"),
        ("Cher", "Cher"),
    ] {
        assert_eq!(surname_of(full), last, "{full}");
    }
}

/// M8: a coordinator brings a change when his unit fell short, never after
/// a 45-6 win, and gives one that went in three games.
#[test]
fn a_coordinator_needs_a_reason_for_a_change() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let c = facts::assistants(&w, team)
        .into_iter()
        .find(|x| x.1 == Role::DefensiveCoordinator)
        .expect("a defensive coordinator")
        .0;
    let (_, me) = w.seat_team().unwrap();
    let game = |w: &World, score: [i32; 2]| {
        let mut stats = GameStats { score, ..Default::default() };
        stats.team[0].plays = 60;
        stats.team[0].dropbacks = 30;
        stats.team[0].rush_yards = 120.0;
        stats.team[1].dropbacks = 40;
        stats.team[1].pressures = 4;
        SeatGame {
            date: w.today.add(-1),
            level: crate::calendar::Level::College,
            teams: [me, me + 1],
            names: ["Us".into(), "Them".into()],
            stats,
            replay: Vec::new(),
            marks: Vec::new(),
            gone: Vec::new(),
            spread: None,
            neutral: false,
            talks: Default::default(),
            whistle: None,
            mine: None,
            hurt: Vec::new(),
            rested: Vec::new(),
        }
    };
    let beaten = game(&w, [24, 34]);
    let case = dialogue::case_from(&w, &beaten, me).expect("34 allowed with no pressure is a case");
    assert_eq!((case.0, case.1, case.2), (c, 0, 34));
    assert!(dialogue::case_from(&w, &game(&w, [45, 6]), me).is_none(), "nobody changes a 45-6 win");
    assert!(dialogue::case_from(&w, &game(&w, [52, 31]), me).is_none(), "nor one won by three scores");
    w.folk.dialogue.changed = Some((0, w.today.add(-7)));
    assert!(dialogue::case_from(&w, &beaten, me).is_none(), "last week's change gets its games");
    w.folk.dialogue.changed = Some((0, w.today.add(-21)));
    assert!(dialogue::case_from(&w, &beaten, me).is_some(), "after three games he may ask again");
}

/// M27: a death in a player's family never borrows the lines of a man in
/// trouble, and out of season nobody talks about his game.
#[test]
fn a_family_loss_is_told_in_its_own_words() {
    let mut w = seat("college");
    let i = men(&mut w, 1)[0];
    w.today = Date::ymd(w.year, 4, 20);
    let s = story(&mut w, K::FamilyLoss, i);
    let f = tell::fill(&w, &s);
    assert!(f.get("off_season").is_some() && f.get("in_season").is_none());
    for what in [BeatKind::Radio, BeatKind::Leak, BeatKind::Column, BeatKind::Jab] {
        assert_eq!(tell::line(&mut w, &s, what, None, &f), None, "{what:?}");
    }
    for (what, extra) in [
        (BeatKind::Report, None),
        (BeatKind::Post, None),
        (BeatKind::Peak, None),
        (BeatKind::Fizzle, None),
        (BeatKind::Memo, Some("even")),
        (BeatKind::Fans, Some("for")),
        (BeatKind::Quote, Some("ask")),
    ] {
        let line = tell::line(&mut w, &s, what, extra, &f).unwrap_or_else(|| panic!("{what:?} has no line"));
        for bad in ["gone", "consequence", "sorry", "apolog", "discipline", "incident", "wrist tape", "practice"] {
            assert!(!line.to_lowercase().contains(bad), "{what:?}: {line}");
        }
    }
    let mut over = s.clone();
    over.ending = K::FamilyLoss.def().ending("played");
    let end = tell::line(&mut w, &over, BeatKind::Resolve, None, &f).unwrap();
    assert!(!end.contains("midfield") && end.contains("back with the team"), "{end}");
    let (a, b) = {
        let x = view::split(&w, &s);
        (x.a, x.b)
    };
    assert!(!a.contains("Stand by") && !b.contains("Act now"), "{a} / {b}");
    assert_eq!(view::next(&w, &s).0, "his return");
}

/// A line tagged for a level or a time of year is said there, and only
/// there. (Until 24 December 2026 no tagged line was ever said: a tag fills
/// empty, and an empty value counted as missing.)
#[test]
fn a_tagged_line_is_said_where_it_fits() {
    use crate::world::stories::lines::{Fill, fill_for_test};
    let here = Fill::new().set("last", "Hadley").tag("at_college").tag("off_season");
    let said = |t: &str| fill_for_test(t, &here);
    assert_eq!(said("{last} is back.{at_college}{off_season}").as_deref(), Some("Hadley is back."));
    assert_eq!(said("{last} is back.{at_pro}"), None);
    assert_eq!(said("{last} is back.{in_season}"), None);
    assert_eq!(fill_for_test("{last} is back.", &Fill::new().set("last", "")), None, "a missing value is no tag");
}

/// M27: a feud or a grades story is off the field too, and nobody is in
/// trouble in it: its calls come from any story's lines.
#[test]
fn only_a_man_in_trouble_gets_the_trouble_lines() {
    let mut w = seat("college");
    let v = men(&mut w, 2);
    let s = story(&mut w, K::Academics, v[0]);
    let f = tell::fill(&w, &s);
    let line = tell::line(&mut w, &s, BeatKind::Radio, None, &f).expect("any story has a radio line");
    assert!(!line.contains("consequences") && !line.contains("gone"), "{line}");
    let s = story(&mut w, K::Arrest, v[1]);
    let f = tell::fill(&w, &s);
    let line = tell::line(&mut w, &s, BeatKind::Radio, None, &f).unwrap();
    assert!(line.contains("consequences") || line.contains("gone"), "an arrest keeps them: {line}");
}

/// M33: a line on the news feed names whom it is about.
#[test]
fn a_news_line_carries_a_name() {
    let mut w = seat("college");
    let i = men(&mut w, 1)[0];
    let s = story(&mut w, K::Academics, i);
    let last = surname_of(&w.people[i].name).to_string();
    let bare = tell::on_feed(&w, &s, "Nothing is settled.");
    assert!(bare.contains(&last) && bare.ends_with("Nothing is settled."), "{bare}");
    let named = format!("{last} has a tutor four nights a week.");
    assert_eq!(tell::on_feed(&w, &s, &named), named, "a line with a name stands as it is");
}

/// M28: a sour room is a story once something happened in it under him, and
/// the story says what.
#[test]
fn a_lost_room_has_its_reason() {
    let mut w = seat("college");
    let v = men(&mut w, 40);
    let t = sl::team_key(Team::seat(&w).unwrap());
    let me = you(&w);
    w.coaches[me].job.as_mut().unwrap().since = w.year;
    w.folk.mine.since = Some(w.today.add(-42));
    assert_eq!(weekly::room_cause(&w, t, me), None, "no game, nothing done: no story");
    let ids: Vec<u32> = v.iter().map(|&i| w.people[i].player.id).collect();
    for &id in &ids {
        talks::mood_event(&mut w, id, Reason::LifeEvent, -0.3);
    }
    assert_eq!(weekly::room_cause(&w, t, me), None, "their own lives are not his doing");
    for &id in &ids {
        talks::mood_event(&mut w, id, Reason::Discipline, -0.2);
    }
    let why = weekly::room_cause(&w, t, me).expect("forty men hold the same thing against him");
    assert!(why.contains("discipline") && why.contains(surname_of(&w.coaches[me].name)), "{why}");
}

/// M39: you are nobody you talk to, and your own road day rings no phone.
#[test]
fn nobody_calls_himself() {
    use crate::world::ground::week::phone;
    let mut w = seat("college");
    let me = you(&w);
    let other = (0..w.coaches.len()).find(|&c| c != me).unwrap();
    let mut s = Scene::new(Kind::Story, w.today, "A story");
    s.who = vec![InRoom::Coach(me), InRoom::Coach(other)];
    let id = scene::add(&mut w, s);
    assert_eq!(w.folk.scenes.iter().find(|s| s.id == id).unwrap().who, vec![InRoom::Coach(other)]);
    let (prog, d) = (w.seat.and_then(|s| s.program).unwrap(), w.today);
    let before = w.ground.week.log.len();
    phone::night_call(&mut w, prog, me, 0, &[], 0, d);
    assert_eq!(w.ground.week.log.len(), before);
    phone::night_call(&mut w, prog, other, 0, &[], 0, d);
    assert_eq!(w.ground.week.log.len(), before + 1);
}

/// M40: a man names three kids of a school on the phone, not twelve, and
/// no suffix as if it were a boy.
#[test]
fn a_night_call_names_a_few_kids() {
    use crate::world::ground::week::phone;
    let mut w = seat("college");
    let v = men(&mut w, 9);
    for (k, &i) in v.iter().enumerate() {
        w.people[i].name = format!("Kid Name{} Jr.", ["A", "B", "C", "D", "E", "F", "G", "H", "I"][k]);
        w.people[i].stars = if k >= 6 { 4 } else { 2 };
    }
    let ids: Vec<u32> = v.iter().map(|&i| w.people[i].player.id).collect();
    assert_eq!(phone::told(&w, &ids), "NameG, NameH and NameI, and six more");
    assert_eq!(phone::told(&w, &ids[..2]), "NameA and NameB");
}

/// M42: a holiday names the meeting with your boss it would miss, though it
/// is filed only the day before.
#[test]
fn a_holiday_names_your_boss() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let (pre, _, _) = boss::meeting_days(&w, team, w.year).unwrap();
    w.today = pre.add(-5);
    w.folk.mine.since = Some(pre.add(-200));
    let ahead = big_days::ahead(&w, pre.add(1));
    let row = ahead.iter().find(|b| b.date == pre && b.text.starts_with("The season's goals"));
    assert!(row.is_some_and(|b| b.mine && b.text.contains("athletic director")), "{ahead:?}");
    // Filed, the dialog has it as a meeting of its own.
    w.today = pre.add(-1);
    let d = w.today;
    boss::day(&mut w, d);
    assert!(!big_days::ahead(&w, pre.add(1)).iter().any(|b| b.text.starts_with("The season's goals")));
}
