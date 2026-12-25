//! The high school associations (infractions lane IF7,
//! `docs/design/infractions.md`, IN10): a complaint ruled in weeks with the
//! state's own penalties, a slip's letter, the games taken back, the
//! playoffs closed, the boy who goes home, the appeal to the board, and
//! your own part as a high school head coach.

use crate::calendar::Date;
use crate::calendar::infractions::{Body, RuleId};
use crate::player::PlayingTime;
use crate::world::data::{HsOut, hs_penalties};
use crate::world::folk::scene::{self, Kind, PickKind, Scene};
use crate::world::folk::{Team, rules};
use crate::world::infractions::case::{self, Stage};
use crate::world::infractions::school_seat as seat_;
use crate::world::infractions::{
    self as inf, Aide, Channel, Forum, Gain, Org, Part, Party, Penalty, Verdict, association, knowers, sitting, yours,
};
use crate::world::{Stage as Life, World, hs_year, staff};

/// The tiny world at a high school seat, its books drawn, the season's
/// schedule made and the desks started.
fn world() -> World {
    let mut w = super::legacy::seat("hs");
    w.recording = true;
    crate::world::finance::ensure(&mut w);
    w.hs_season = Some(hs_year::new_season(&w));
    case::day(&mut w);
    w
}

fn mine(w: &World) -> usize {
    match Team::seat(w) {
        Some(Team::High(h)) => h,
        _ => panic!("a high school seat"),
    }
}

/// Another school with a head coach, in a state whose rule sits a coach and
/// a boy.
fn other(w: &World) -> usize {
    let h0 = mine(w);
    (0..w.high_schools.len())
        .find(|&h| {
            let code = &w.states[w.high_schools[h].state].code;
            let p = hs_penalties(code);
            h != h0 && w.high_schools[h].coach.is_some() && p.coach.1 >= 1.0 && p.boy != HsOut::Days(0)
        })
        .expect("a school whose association suspends coaches")
}

/// A starter at school `h` with two seasons left, made from the world's
/// pros (the empty world has no boys).
fn boy(w: &mut World, h: usize) -> u32 {
    let i = (0..w.people.len()).rev().find(|&i| w.people[i].stage == Life::Pro).expect("a man to be young again");
    let year = w.today.year();
    let state = w.high_schools[h].state;
    let p = &mut w.people[i];
    p.stage = Life::HighSchool;
    p.hs = h;
    p.home_state = state;
    p.player.age = 16;
    p.class_of = year + 2;
    p.last_role = Some(PlayingTime::Starter);
    let id = p.player.id;
    w.high_schools[h].roster.push(i);
    id
}

/// A coach's undue influence over a boy he landed from school `from`.
fn landed(w: &mut World, h: usize, from: usize, by: Party) -> (u32, u32) {
    let id = boy(w, h);
    let mut a = inf::Act::new(w, RuleId::UndueInfluence, Org::School(h), by);
    a.willful = true;
    a.other = Some(Party::Player(id));
    a.against = Some(Org::School(from));
    a.head = w.high_schools[h].coach;
    a.gained = Gain::Moved;
    (inf::act(w, a), id)
}

/// A lead on the act that its association takes up, told by who did it.
fn held(w: &mut World, act: u32, channel: Channel) {
    let by = w.infractions.acts[act as usize].by;
    loop {
        knowers::lead(w, act, channel, Some((by, Part::Did)));
        let n = w.infractions.leads.len() - 1;
        if knowers::taken_up(w, n, &w.infractions.leads[n]) {
            return;
        }
    }
}

fn run(w: &mut World, days: i32) {
    for _ in 0..days {
        w.today = w.today.add(1);
        case::day(w);
    }
}

/// Runs until the case is decided or closed; how many days it took.
fn ruled(w: &mut World, c: u32) -> i32 {
    let d = w.today;
    while !matches!(steps(w, c).stage, Stage::Decided | Stage::Closed) {
        run(w, 1);
        assert!(d.days_to(w.today) < 120, "an association rules in weeks");
    }
    d.days_to(w.today)
}

fn steps(w: &World, c: u32) -> &case::Steps {
    w.infractions.cases[c as usize].steps.as_deref().expect("a desk's case")
}

fn scenes(w: &World, b: u64) -> Vec<u32> {
    w.folk.scenes.iter().filter(|s| s.kind == Kind::Compliance && s.b == b && !s.done).map(|s| s.id).collect()
}

fn codes(s: &Scene) -> Vec<u32> {
    s.picks.iter().map(|p| p.code).collect()
}

#[test]
fn every_state_has_its_penalties() {
    let w = world();
    for s in &w.states {
        let p = hs_penalties(&s.code);
        assert!(p.coach.0 <= p.coach.1 && p.fine.0 <= p.fine.1, "{}: {p:?}", s.code);
        assert!(p.false_info >= 0, "{}", s.code);
        // A state whose law keeps a boy eligible whatever his school did
        // (Florida) sits no one; the others at least a month.
        let sits = !matches!(p.boy, HsOut::Days(n) if n < 30);
        assert!(sits || s.code == "FL", "{}: {:?}", s.code, p.boy);
    }
    // Texas: a season's coaches out, the fine by its contest rules.
    assert!(hs_penalties("TX").coach.1 >= 10.0);
}

#[test]
fn a_rival_s_complaint_is_ruled_in_weeks_by_the_state_s_own_penalties() {
    let mut w = world();
    let (h, from) = (other(&w), mine(&w));
    let c0 = w.high_schools[h].coach.unwrap();
    let code = w.states[w.high_schools[h].state].code.clone();
    let pen = hs_penalties(&code);
    let mut coach_out = false;
    let mut appealed = 0;
    for _ in 0..12 {
        let before = staff::hs_standing(&w, c0);
        let (k, id) = landed(&mut w, h, from, Party::Coach(c0));
        held(&mut w, k, Channel::Rival);
        run(&mut w, 1);
        let Some(c) = w.infractions.acts[k as usize].case else { panic!("taken up") };
        let x = &w.infractions.cases[c as usize];
        assert_eq!((x.forum, x.at, x.ruled), (Forum::Rules(Body::Association), Org::School(h), false));
        assert_eq!(steps(&w, c).stage, Stage::Investigation);
        let days = ruled(&mut w, c);
        assert!((13..=71).contains(&days), "{days} days");
        if steps(&w, c).stage == Stage::Closed {
            continue;
        }
        let x = w.infractions.cases[c as usize].clone();
        assert!(x.ruled && !x.ruling.is_empty() && x.decided == Some(w.today), "{x:?}");
        // The boy is out there, and it is known where he can go back to.
        let b = *w.infractions.held.boy(id, h, w.today).expect("he sits");
        assert_eq!((b.from, b.case), (Some(from), c));
        assert!(rules::sitting(&w, id, w.today), "off the field");
        // The coach inside the state's range, off its sideline today.
        if let Some(&Penalty::CoachOut { games, until, .. }) =
            x.penalties.iter().find(|p| matches!(p, Penalty::CoachOut { .. }))
        {
            assert!(games as f64 <= pen.coach.1 && games >= 1, "{games} games in {code}");
            assert!(until > w.today && association::head_out(&w, h));
            assert!(association::cause(&w, c0) > 0.0, "his principal answers for it too");
            coach_out = true;
        }
        assert!(staff::hs_standing(&w, c0) < before, "his name falls");
        assert!(!x.ruling.contains("  ") && x.ruling.ends_with('.'), "{}", x.ruling);
        appealed += steps(&w, c).appeal.is_some() as usize;
        run(&mut w, 40);
        assert!(!w.infractions.open.contains(&c), "over once the board has sat");
        // The next one is a repeat only while the school is on probation.
        w.today = w.today.add(400);
    }
    assert!(coach_out, "a coach who recruits sits");
    let _ = appealed;
}

#[test]
fn a_paperwork_slip_is_a_letter_and_the_games_he_played_are_lost() {
    let mut w = world();
    let h = other(&w);
    let st = w.high_schools[h].state;
    // Four weeks against the same school (the tiny world's states are
    // small), all won.
    let hs = w.hs_season.as_mut().unwrap();
    let weeks = hs.states[st].weeks.clone();
    let g = hs
        .groups
        .iter_mut()
        .find(|g| g.schedule.iter().flatten().any(|x| x.0 == h || x.1 == h))
        .expect("a group with games");
    let o =
        g.schedule.iter().flatten().find_map(|&(a, b)| if a == h { Some(b) } else { (b == h).then_some(a) }).unwrap();
    for wk in g.schedule.iter_mut() {
        wk.clear();
    }
    for wk in g.schedule.iter_mut().take(4) {
        wk.push((h, o));
    }
    let foes = [(0, o), (1, o), (2, o), (3, o)];
    let hs = w.hs_season.as_mut().unwrap();
    for &(_, o) in &foes {
        hs.played.push((h as u32, o as u32));
        hs.results[h].wins += 1;
        hs.results[o].losses += 1;
    }
    w.today = weeks[foes[3].0].add(1);
    w.year = weeks[0].year();
    let id = boy(&mut w, h);
    let mut a =
        inf::Act::new(&w, RuleId::HsIneligiblePlayer, Org::School(h), Party::Aide(Org::School(h), Aide::Compliance));
    a.other = Some(Party::Player(id));
    a.willful = false;
    a.date = Some(weeks[foes[1].0].add(-1));
    let k = inf::act(&mut w, a);
    knowers::lead(&mut w, k, Channel::Office, None);
    assert_eq!(w.infractions.leads.last().unwrap().office, Some(Verdict::Reported), "a slip is reported");
    run(&mut w, 1);
    let c = w.infractions.acts[k as usize].case.expect("its own report");
    assert_eq!(steps(&w, c).stage, Stage::Letter);
    let before = w.hs_season.as_ref().unwrap().results[h].wins;
    let days = ruled(&mut w, c);
    assert!(days <= 19, "{days} days to a letter");
    let x = &w.infractions.cases[c as usize];
    let waived = hs_penalties(&w.states[st].code).forfeits == crate::world::data::HsForfeits::Waived;
    let took = x.penalties.iter().find_map(|p| match p {
        Penalty::Forfeits { wins, .. } => Some(*wins),
        _ => None,
    });
    let r = &w.hs_season.as_ref().unwrap().results[h];
    assert_eq!(r.wins, before - took.unwrap_or(0));
    if waived {
        assert_eq!(took, None);
    } else {
        // The opener came before his papers ran out.
        assert!(took.is_some_and(|n| n == 1 || n == 3), "{took:?} of {}", foes.len());
        assert_eq!(r.losses, took.unwrap());
    }
    assert!(!x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { .. } | Penalty::Fine { .. })));
    // Another week in, nothing is taken back twice.
    assert!(!w.infractions.open.contains(&c));
}

#[test]
fn a_ban_holds_for_its_season_and_a_boy_ruled_out_can_go_home() {
    let mut w = world();
    let (h, from) = (other(&w), mine(&w));
    let id = boy(&mut w, h);
    let year = w.year;
    w.infractions.held.banned.push(association::Banned { school: h, season: year, case: 0 });
    assert!(w.infractions.held.banned(h, year) && !w.infractions.held.banned(h, year + 1));
    let until = w.today.add(300);
    w.infractions.held.boys.push(association::BoyOut {
        player: id,
        at: h,
        until,
        from: Some(from),
        good: false,
        case: 0,
    });
    assert!(w.infractions.held.boy(id, h, w.today).is_some());
    assert!(w.infractions.held.boy(id, from, w.today).is_none(), "he can play at home");
    assert!(w.infractions.held.boy(id, h, until).is_none(), "and here once it is served");
    // The file keeps it, and one from before the lane has none.
    let kept: association::Held = serde_json::from_value(serde_json::to_value(&w.infractions.held).unwrap()).unwrap();
    assert_eq!(kept, w.infractions.held);
    let old: inf::Infractions = serde_json::from_str("{}").unwrap();
    assert!(old.heard.is_none() && old.held == association::Held::default());
}

#[test]
fn a_file_from_before_the_desk_leaves_its_old_leads_alone() {
    let mut w = world();
    let (h, from) = (other(&w), mine(&w));
    let c0 = w.high_schools[h].coach.unwrap();
    let (k, _) = landed(&mut w, h, from, Party::Coach(c0));
    held(&mut w, k, Channel::Rival);
    w.infractions.heard = None;
    inf::ensure(&mut w);
    run(&mut w, 1);
    assert!(w.infractions.acts[k as usize].case.is_none());
    held(&mut w, k, Channel::Rival);
    run(&mut w, 1);
    assert!(w.infractions.acts[k as usize].case.is_some(), "a new one is read");
}

/// Your staff hired, its offensive coordinator the best man on it, and his
/// key.
fn assistants(w: &mut World) -> u64 {
    let h = mine(w);
    let mut staff = w.hire_hs_staff(h);
    // The school's own offensive coordinator first, held over (a school
    // whose seat is empty has its first man run the offense here), a
    // quarterbacks man.
    staff.sort_by_key(|a| a.coordinator != Some(true));
    staff[0].coordinator = Some(true);
    staff[0].group = 0;
    for (k, a) in staff.iter_mut().enumerate() {
        a.teaching = if k == 0 { 16.0 } else { 9.0 };
    }
    let who = staff[0].key();
    w.career.as_mut().unwrap().hs_staff = staff;
    who
}

/// An assistant's undue influence at your school that your athletic
/// director found: the act, the boy and your principal's meeting.
fn brought(w: &mut World) -> (u32, u32, u32) {
    let h = mine(w);
    let from = other(w);
    let who = assistants(w);
    let (k, id) = landed(w, h, from, Party::Assistant(who));
    knowers::lead(w, k, Channel::Office, None);
    assert_eq!(w.infractions.leads.last().unwrap().office, Some(Verdict::Yours));
    (k, id, *scenes(w, seat_::BRING).last().expect("your principal brings it to you"))
}

#[test]
fn your_principal_brings_you_a_break_and_the_association_asks_for_your_answer() {
    let mut w = world();
    let (k, id, sid) = brought(&mut w);
    let s = scene::open(&mut w, sid).expect("the meeting");
    assert!(scene::takes_typed(&s), "a live talk with your principal");
    assert_eq!(codes(&s), vec![701, 702, 703, 704]);
    assert!(s.picks.iter().all(|p| p.kind == PickKind::Final), "a report can't be taken back");
    let said = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
    assert!(said.contains("state association") && !said.contains("NCAA"), "{said}");
    let who = yours::across(&w, &s).expect("your principal across");
    let known = yours::knows(&w, who, crate::world::folk::persona::knows::Topic::Case);
    assert!(known.iter().any(|k| k.words.contains("the office found this")), "{known:?}");
    // Report it and sit him: a self-report is always taken up.
    scene::answer(&mut w, sid, 702).expect("an answer");
    let c = w.infractions.acts[k as usize].case.expect("your own report opens a case");
    assert!(w.infractions.cases[c as usize].yours && yours::plays(&w, c));
    assert!(rules::sitting(&w, id, w.today), "he sits from today");
    assert_eq!(seat_::sat_since(&w, c), Some(w.today));
    // It wants the school's answer, which is yours. You didn't know: no
    // denial to make.
    let ask = scenes(&w, seat_::ANSWER);
    assert_eq!(ask.len(), 1);
    let s = scene::open(&mut w, ask[0]).unwrap();
    assert_eq!(codes(&s), vec![711, 712]);
    scene::answer(&mut w, ask[0], 711).unwrap();
    assert_eq!(yours::yours(&w, c).and_then(|y| y.said), Some(yours::Said::Truth));
    ruled(&mut w, c);
    if steps(&w, c).stage == Stage::Decided {
        assert_eq!(scenes(&w, seat_::RULING).len(), 1, "the ruling is yours to accept or appeal");
    }
}

#[test]
fn hidden_it_is_a_false_report_and_a_proven_denial_its_own_violation() {
    // Sit on it: its own act at the association, not the NCAA's.
    let mut w = world();
    let (k, _, sid) = brought(&mut w);
    scene::open(&mut w, sid);
    scene::answer(&mut w, sid, 704).unwrap();
    let a = w.infractions.acts.iter().find(|a| a.covers == Some(k)).expect("your cover-up");
    assert_eq!((a.rule, a.by), (RuleId::HsFalseReport, Party::You));
    assert!(w.infractions.acts[k as usize].out.is_none(), "hidden again");
    // Your own recruiting, denied: when it is proven anyway, the lie is a
    // charge too and you sit at the top of the range.
    let mut w = world();
    let (h, from) = (mine(&w), other(&w));
    let mut proven = 0;
    for _ in 0..8 {
        let (k, _) = landed(&mut w, h, from, Party::You);
        held(&mut w, k, Channel::Rival);
        run(&mut w, 1);
        let c = w.infractions.acts[k as usize].case.expect("taken up");
        let ask = *scenes(&w, seat_::ANSWER).last().expect("it asks you");
        let s = scene::open(&mut w, ask).unwrap();
        assert_eq!(codes(&s), vec![711, 712, 713]);
        scene::answer(&mut w, ask, 713).unwrap();
        ruled(&mut w, c);
        if steps(&w, c).stage == Stage::Closed {
            continue;
        }
        proven += 1;
        let x = &w.infractions.cases[c as usize];
        assert!(x.acts.iter().any(|&a| w.infractions.acts[a as usize].rule == RuleId::HsFalseReport), "the lie");
        let out = x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { coach: Party::You, .. }));
        assert!(out && association::head_out(&w, h), "you are off the sideline: {x:?}");
        let sits = sitting::yours(&w);
        assert!(sits.len() == 1 && sits[0].case == Some(c) && sits[0].stands == sitting::Stands::Now, "{sits:?}");
        assert!(sits[0].back.is_some_and(|d| d > w.today) && sitting::leads(&w).is_some(), "{sits:?}");
        assert!(sitting::off_the_sideline(&w) && w.seat_setup_today().is_none(), "your staff has the games");
        // Appeal: the board hears it, and either way it is over.
        let r = *scenes(&w, seat_::RULING).last().expect("the ruling");
        let s = scene::open(&mut w, r).unwrap();
        assert_eq!(codes(&s), vec![721, 722]);
        scene::answer(&mut w, r, 722).unwrap();
        assert!(steps(&w, c).appeal.is_some_and(|a| a.cut.is_none() && a.hearing > w.today));
        run(&mut w, 25);
        assert!(steps(&w, c).appeal.is_some_and(|a| a.cut.is_some()), "heard within three weeks");
        assert!(!w.infractions.open.contains(&c));
        break;
    }
    assert!(proven > 0, "a denial isn't always enough");
}

#[test]
fn a_meeting_you_leave_is_handled_for_you() {
    let mut w = world();
    let (k, _, sid) = brought(&mut w);
    let mut s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
    yours::hand(&mut w, &mut s);
    assert!(w.infractions.acts[k as usize].case.is_some(), "your athletic director reports it");
    let mut s = w.folk.scenes.iter().find(|s| s.kind == Kind::Compliance && s.b == seat_::ANSWER).unwrap().clone();
    yours::hand(&mut w, &mut s);
    let c = w.infractions.acts[k as usize].case.unwrap();
    assert_eq!(yours::yours(&w, c).and_then(|y| y.said), Some(yours::Said::Truth));
}

#[test]
fn a_pitch_is_an_act_from_the_day_you_make_it() {
    let mut w = world();
    let h = mine(&w);
    let st = w.high_schools[h].state;
    let from = (0..w.high_schools.len()).find(|&x| x != h && w.high_schools[x].state == st).expect("a school near");
    let id = boy(&mut w, from);
    w.today = Date::ymd(w.dates.season, 2, 10);
    let said = crate::world::scouting::pitch::pitch(&mut w, id).expect("you can talk to his family");
    assert!(said.contains("association"));
    let p = w.scouting.pitches.list.last().unwrap().clone();
    let a = &w.infractions.acts[p.act.expect("an act") as usize];
    assert_eq!((a.rule, a.by, a.against), (RuleId::UndueInfluence, Party::You, Some(Org::School(from))));
    assert!(knowers::live(a, w.today) && a.out.is_none());
}

#[test]
fn practice_past_the_state_s_rules_is_known_to_the_boys_who_were_there() {
    let mut w = world();
    let h = mine(&w);
    let boys: Vec<u32> = (0..4).map(|_| boy(&mut w, h)).collect();
    let d = w.today;
    crate::training::seat::hs_practice(&mut w, d, vec!["Four hours on a school night".into()], false);
    let (k, a) = inf::hidden(&w, Org::School(h), RuleId::HsPracticeDates).next().expect("kept, nobody has said a word");
    assert!(a.knew.iter().any(|x| matches!(x.who, Party::Player(id) if boys.contains(&id)) && x.part == Part::There));
    held(&mut w, k, Channel::Knower);
    run(&mut w, 1);
    let c = w.infractions.acts[k as usize].case.expect("taken up");
    ruled(&mut w, c);
    if steps(&w, c).stage == Stage::Decided {
        let x = &w.infractions.cases[c as usize];
        assert!(!x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { .. })), "practices, not games: {x:?}");
        assert_eq!(inf::your_practice_cases(&w).filter(|c| c.ruled).count(), 1);
    }
}

/// The high school rules and acts read as words a player sees: no real
/// school, file or label in them, and who did what to whom in a sentence.
#[test]
fn school_rules_and_acts_read_as_plain_words() {
    use RuleId::{HsFalseReport, HsIneligiblePlayer, HsPracticeDates, ResidencyFraud, UndueInfluence};
    let w = world();
    let h = w.seat_school().expect("your school");
    let (boy, name) = (w.people[0].player.id, w.people[0].name.clone());
    for rule in [UndueInfluence, ResidencyFraud, HsIneligiblePlayer, HsPracticeDates, HsFalseReport] {
        let r = crate::calendar::infractions::rule(rule);
        for t in [r.what, r.cite, r.costs] {
            assert!(!t.contains("2025") && !t.contains(".csv") && !t.contains("built"), "{t}");
        }
        let mut a = inf::Act::new(&w, rule, Org::School(h), Party::You);
        a.other = Some(Party::Player(boy));
        let t = seat_::act_words(&w, &a).expect("a school's rule");
        assert!(!t.contains(": a ") && !t.ends_with('.'), "{t}");
        assert_eq!(t.contains(&name), !matches!(rule, HsPracticeDates | HsFalseReport), "{t}");
        assert!(!t.starts_with(char::is_lowercase), "{t}");
    }
}

/// Your assistant is ruled on by name: he sits, never you, and your side of
/// the ball misses him by how good he is.
#[test]
fn your_assistant_sits_for_what_he_did() {
    let mut w = world();
    let (h, from) = (mine(&w), other(&w));
    let who = assistants(&mut w);
    let me = w.high_schools[h].coach.unwrap();
    let mut sat = false;
    for _ in 0..8 {
        let (k, _) = landed(&mut w, h, from, Party::Assistant(who));
        let name = w.hs_assistant(who).unwrap().name.clone();
        let t = seat_::act_words(&w, &w.infractions.acts[k as usize]).unwrap();
        assert!(t.starts_with(&name), "{t}");
        held(&mut w, k, Channel::Rival);
        run(&mut w, 1);
        let c = w.infractions.acts[k as usize].case.expect("taken up");
        ruled(&mut w, c);
        if steps(&w, c).stage == Stage::Closed {
            continue;
        }
        sat = true;
        let x = &w.infractions.cases[c as usize];
        assert!(
            x.penalties.iter().any(|p| matches!(p, Penalty::CoachOut { coach: Party::Assistant(z), .. } if *z == who))
        );
        assert!(x.ruling.contains(&format!("{name} suspended for")), "{}", x.ruling);
        assert!(!association::head_out(&w, h) && !w.infractions.held.coach_out(me, w.today), "you didn't know");
        assert!(association::out_words(&w, Party::Assistant(who)).is_some());
        assert!(w.hs_staff_missed(h, true) > 0.0 && w.hs_staff_missed(h, false) == 0.0);
        let r = *scenes(&w, seat_::RULING).last().expect("the ruling");
        let s = scene::open(&mut w, r).unwrap();
        let said = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
        assert!(said.matches(name.as_str()).count() >= 2, "{said}");
        break;
    }
    assert!(sat, "some ruling holds");
}

/// A few games keep him off the sideline and leave him the week; a year
/// takes his room too, and nobody covers it better than he taught it. Once
/// he is back everything is as it was.
#[test]
fn a_year_out_takes_his_room_and_a_few_games_only_the_games() {
    use crate::world::coach::Group;
    let mut w = world();
    let h = mine(&w);
    let who = assistants(&mut w);
    let whole = Group::ALL.map(|g| w.hs_staff_teaching(h, g));
    let today = w.today;
    let out = |games| association::StaffOut { who, from: today, until: today.add(30), games, case: 0 };
    w.infractions.held.staff = vec![out(2)];
    assert_eq!(Group::ALL.map(|g| w.hs_staff_teaching(h, g)), whole, "the week is still his");
    let missed = w.hs_staff_missed(h, true);
    assert!(missed > 0.0);
    w.infractions.held.staff = vec![out(10)];
    assert!(w.hs_staff_teaching(h, Group::QB).unwrap() < whole[0].unwrap());
    for (g, was) in Group::ALL.iter().zip(whole) {
        assert!(w.hs_staff_teaching(h, *g) <= was, "{g:?}");
    }
    // The side feels it in the game, and a poor coach is hardly missed.
    assert_eq!(w.hs_staff_missed(h, true), missed);
    for a in &mut w.career.as_mut().unwrap().hs_staff {
        a.teaching = if a.key() == who { 5.0 } else { 9.0 };
    }
    assert_eq!(w.hs_staff_missed(h, true), 0.0);
    w.today = today.add(30);
    assert!(w.infractions.held.assistant(who, w.today).is_none(), "back");
    // A staff of one side short of anyone else still has a room to read.
    w.today = today;
    let c = w.career.as_mut().unwrap();
    c.hs_staff.truncate(1);
    assert_eq!(w.hs_staff_teaching(h, Group::QB), Some(4.0));
}

/// An assistant who takes a head job elsewhere takes what he did with him,
/// and nobody hires one whose ruling is fresh.
#[test]
fn what_he_did_follows_him_to_his_own_school() {
    let mut w = world();
    let (h, from) = (mine(&w), other(&w));
    let who = assistants(&mut w);
    let (k, _) = landed(&mut w, h, from, Party::Assistant(who));
    let c = crate::world::legacy::tree::promote_assistant(&mut w, 0).expect("a head coach now");
    assert_eq!(w.infractions.acts[k as usize].by, Party::Coach(c));
    assert!(w.hs_assistant(who).is_none());
}
