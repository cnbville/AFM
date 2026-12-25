//! "He's suspended", said to the press about a player's conduct, is your
//! ruling (`world/folk/podium.rs`): in the press room, in a news story and
//! in a story's own meeting alike; and a man you suspended is back when you
//! say so, whether or not a police case is behind it.

use super::legacy::seat;
use crate::calendar::{Date, Level};
use crate::player::PlayingTime;
use crate::world::availability::{self, Bar};
use crate::world::folk::podium::{self, About};
use crate::world::folk::rules::{self, Broke, Response, RuleKind};
use crate::world::folk::scene::{Kind, Scene};
use crate::world::folk::{Team, arrests, courts, facts, offfield};
use crate::world::storylines::moves::{self, Move};
use crate::world::storylines::{self as sl, K, Phase, Spot, Who, view};
use crate::world::{Stage, World};

/// Your college program with `n` sophomore backups on it.
fn room(n: usize) -> (World, usize, Vec<usize>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.trust = 0.5;
        q.mood = 0.0;
        w.programs[p].roster.push(i);
    }
    (w, p, v)
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// A public story of his at your team.
fn story(w: &mut World, kind: K, who: u32, n: u64) -> u32 {
    let t = sl::team_key(Team::seat(w).unwrap());
    let spot = Spot::new(kind, sl::subj(sl::tcode(t), n)).team(t).lead(Who::Player(who)).public();
    sl::notice(w, spot).expect("the story opens")
}

/// The firm answer in the press room to a question about his story, and
/// what came of it.
fn say_firm(w: &mut World, sid: u32) -> (String, Vec<String>) {
    let menu = moves::press_menu(w, sid);
    let k = menu.iter().position(|o| o.mv == Move::Warn).expect("a firm answer");
    let said = menu[k].label.clone();
    let out = moves::press_answer(w, sid, k as u32, false);
    (said, out)
}

/// The day after your team's `n`th game from today.
fn past_games(w: &mut World, n: usize) {
    if w.college.is_none() {
        w.college = Some(crate::world::college::new_season(w));
    }
    let (today, team) = (w.today, Team::seat(w).unwrap());
    let next: Vec<Date> = facts::team_games(w, team).iter().map(|g| g.0).filter(|&d| d >= today).take(n).collect();
    assert_eq!(next.len(), n, "the season has games ahead");
    w.today = next[n - 1].add(1);
}

#[test]
fn suspending_him_over_a_post_is_your_ruling() {
    let (mut w, _, v) = room(3);
    let who = id(&w, v[0]);
    let sid = story(&mut w, K::SocialStorm, who, 1);
    let (trust, hard) = (w.people[v[0]].trust, w.folk.mine.hard);
    let (said, out) = say_firm(&mut w, sid);
    assert!(said.contains("is suspended indefinitely"), "{said}");
    assert!(out.iter().any(|l| l.contains("suspended indefinitely")), "{out:?}");
    assert!(rules::sitting(&w, who, w.today.add(60)), "he sits, with no date that ends it");
    let a = w.folk.rules.answers_on(who);
    assert_eq!(a.len(), 1);
    assert_eq!((a[0].response, a[0].over), (Response::Indefinite, Broke::Rule { kind: RuleKind::Conduct, held: 0 }));
    assert_eq!(w.storylines.get(sid).unwrap().phase, Phase::Resolved, "the suspension answers the storm");
    assert!(w.people[v[0]].trust < trust && w.folk.mine.hard > hard);
    // His status says it, with what ends it, and no court day is promised.
    assert_eq!(offfield::status(&w, who).as_deref(), Some("Suspended indefinitely"));
    let bar = availability::out(&w, v[0]).unwrap();
    assert_eq!(bar.bar, Bar::TeamRule);
    assert!(bar.why.ends_with("until you reinstate him"), "{}", bar.why);
    // Back on your word, weighed against what he did.
    past_games(&mut w, 2);
    let back = arrests::can_return(&w, who).unwrap();
    assert_eq!((back.sat, back.case), (Some(2), false));
    assert!(back.weighed.is_some());
    let said = arrests::reinstate(&mut w, who).unwrap();
    assert!(said.contains("after 2 games") && !said.contains("case"), "{said}");
    assert!(!rules::sitting(&w, who, w.today) && offfield::status(&w, who).is_none());
    let last = *w.folk.rules.answers_on(who).last().unwrap();
    assert_eq!((last.response, last.over), (Response::Reinstate, Broke::Rule { kind: RuleKind::Conduct, held: 2 }));
    assert_eq!(rules::breaks(&w, who), 1, "coming back is no second break");
}

#[test]
fn an_arrest_in_the_news_is_ruled_on_where_the_press_asks() {
    let (mut w, _, v) = room(2);
    let who = id(&w, v[0]);
    courts::amateur(&mut w, v[0], "a DUI", 1);
    let s = w.folk.scenes.iter().find(|s| s.b == arrests::ARREST).cloned().unwrap();
    w.today = s.date;
    let sid = story(&mut w, K::Arrest, who, 2);
    let (said, _) = say_firm(&mut w, sid);
    assert!(said.contains("while a DUI plays out"), "{said}");
    assert!(w.folk.scenes.iter().find(|x| x.id == s.id).unwrap().done, "the meeting about it closes");
    let r = w.folk.rules.arrests.last().unwrap();
    assert_eq!((r.id, r.response, r.court), (who, Response::Indefinite, false));
    past_games(&mut w, 3);
    assert!(availability::out(&w, v[0]).unwrap().why.contains("or his case is settled"));
    assert!(arrests::reinstate(&mut w, who).unwrap().contains("after 3 games"));
}

/// The same words where they would not hold: he is already out, or it isn't
/// your call. Then the firm answer promises no suspension and gives none.
#[test]
fn no_suspension_is_announced_that_isnt_one() {
    let (mut w, p, v) = room(2);
    let who = id(&w, v[0]);
    let sid = story(&mut w, K::SocialStorm, who, 3);
    offfield::sit(&mut w, who, Team::College(p), 2, "suspended 2 games for curfew".into());
    let (said, out) = say_firm(&mut w, sid);
    assert!(!said.contains("suspended"), "{said}");
    assert!(!out.iter().any(|l| l.contains("suspended")), "{out:?}");
    assert!(w.folk.rules.rulings.is_empty() && !arrests::indefinite(&w, who));
    // A rule you already ruled on isn't punished again at the podium.
    let other = id(&w, v[1]);
    let sid = story(&mut w, K::TeamRules, other, 4);
    let mut s = Scene::new(Kind::Discipline, w.today, "A ruling");
    s.team = Team::seat(&w);
    let over = rules::Over::Rule(RuleKind::Conduct, 0);
    rules::carry_out(&mut w, &mut s, other, &over, Response::Running, false, 2, 2);
    assert!(!say_firm(&mut w, sid).0.contains("suspended"));
    // Nor is another school's man.
    let q = (0..w.programs.len()).find(|&j| j != p).unwrap();
    w.people[v[1]].college = Some(q);
    w.programs[p].roster.retain(|&i| i != v[1]);
    assert!(podium::word(&w, other, About::Post).is_none());
}

/// A team rule he broke: the meeting your staff filed closes, the story
/// waits on your word, and ends when he is back.
#[test]
fn a_broken_rule_in_the_news_waits_on_your_word() {
    let (mut w, p, v) = room(2);
    let who = id(&w, v[0]);
    let today = w.today;
    rules::file_case(&mut w, Team::College(p), v[0], RuleKind::Conduct, today);
    let meeting = w.folk.cases[0].scene;
    let sid = story(&mut w, K::TeamRules, who, 5);
    assert!(say_firm(&mut w, sid).0.contains("suspended indefinitely"));
    assert!(w.folk.cases.is_empty() && w.folk.scenes.iter().find(|s| s.id == meeting).unwrap().done);
    assert_eq!(view::next(&w, w.storylines.get(sid).unwrap()).0, "his coach's word on his return");
    arrests::reinstate(&mut w, who).unwrap();
    let s = w.storylines.get(sid).unwrap();
    assert_eq!((s.phase, s.def().ending_key(s.ending)), (Phase::Resolved, "reinstated"));
}

/// A club has no indefinite suspension: a game, and once for one act.
#[test]
fn a_club_sits_him_a_game() {
    let mut w = seat("nfl");
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let v: Vec<usize> = w.clubs[t].roster.iter().copied().take(2).collect();
    let (a, b) = (id(&w, v[0]), id(&w, v[1]));
    let sid = story(&mut w, K::SocialStorm, a, 6);
    let (said, _) = say_firm(&mut w, sid);
    assert!(said.contains("suspended for our next game"), "{said}");
    assert_eq!(w.people[v[0]].pro.as_ref().unwrap().suspended, 1);
    assert!(availability::out(&w, v[0]).unwrap().why.contains("suspended by you, 1 game"));
    let d = w.today;
    w.folk.courts.open.push(courts::Case {
        id: b,
        level: Level::Nfl,
        what: "a DUI".into(),
        opened: d,
        next: d.add(20),
        step: courts::Step::Arrest,
        guilty: true,
        outcome: None,
    });
    let word = podium::word(&w, b, About::Case).unwrap();
    assert!(word.line("He").contains("won't play in our next game"));
    podium::carry(&mut w, b, word);
    assert_eq!(w.folk.rules.arrests.last().unwrap().response, Response::BenchGame);
    w.people[v[1]].pro.as_mut().unwrap().suspended = 0;
    assert!(podium::word(&w, b, About::Case).is_none(), "one act, one punishment");
}

/// A man your staff holds for your ruling: the podium can be that ruling, and
/// until then his status says what he waits for.
#[test]
fn a_man_held_for_your_ruling_shows_it() {
    let (mut w, _, v) = room(1);
    let who = id(&w, v[0]);
    courts::amateur(&mut w, v[0], "a DUI", 1);
    let s = w.folk.scenes.iter().find(|s| s.b == arrests::ARREST).cloned().unwrap();
    w.today = s.date;
    arrests::hold(&mut w, s.id);
    assert_eq!(offfield::status(&w, who).as_deref(), Some("Held out until you rule"));
    assert!(arrests::can_return(&w, who).unwrap_err().contains("rule on it first"));
    let word = podium::word(&w, who, About::Case).expect("your ruling to give");
    podium::carry(&mut w, who, word);
    assert_eq!(offfield::status(&w, who).as_deref(), Some("Suspended indefinitely"));
}
