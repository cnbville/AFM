//! A strict rule on lifts gets men to the weight room and makes them
//! stronger, an answer works on the man who gets it, and only a lift he
//! skipped with no excuse ever comes to his head coach. On the tiny seat
//! worlds, so the quick check runs it.

use super::*;
use crate::attributes::Attr;
use crate::calendar::Weekday;
use crate::player::PlayingTime;
use crate::same::Same;
use crate::tests::legacy::seat;
use crate::training::attend::tests::{men, mine};
use crate::training::seat::SeatTraining;
use crate::training::week::monday;
use crate::world::folk::captain::taken as captain;
use crate::world::folk::rules::{Response, Rulebook, Violation};
use crate::world::folk::scene::{self, Kind};
use crate::world::folk::{building, check_in, talks};

/// The first Monday of winter lifting, and another program of your level.
fn winter() -> (World, usize, usize, Date) {
    let w = seat("college");
    let me = mine(&w);
    let other = (0..w.programs.len())
        .find(|&x| x != me && w.programs[x].division == w.programs[me].division && w.programs[x].head_coach.is_some())
        .expect("another college with a head coach");
    let d = Date::ymd(w.year, 1, 14).on_or_after(Weekday::Mon);
    (w, me, other, d)
}

fn play(w: &mut World, from: Date, weeks: i32) {
    for k in 0..weeks {
        let d = from.add(7 * k);
        w.today = d;
        monday(w, d);
    }
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// Lifts skipped a man in the last weeks on the books, and his strength
/// once what waits for him has landed.
fn read(w: &World, who: &[usize]) -> (f64, f64) {
    let n: u32 = who
        .iter()
        .filter_map(|&i| w.training.skips.men.get(&id(w, i)))
        .map(|x| x.weeks.iter().map(|&n| u32::from(n)).sum::<u32>())
        .sum();
    let strong = |i: usize| {
        let mut p = w.people[i].player.clone();
        crate::training::settle(&mut p, None, 1);
        p.attributes.get(Attr::Strength) + p.attributes.get(Attr::LowerBody)
    };
    let men = who.len() as f64;
    (f64::from(n) / men, who.iter().map(|&i| strong(i)).sum::<f64>() / men)
}

/// A head coach whose discipline the rules read as `x`.
fn strict_as(w: &mut World, c: usize, x: f64) {
    use crate::world::ten::{Attr, sizes::from_measured};
    w.coaches[c].ability.discipline = from_measured(Attr::Discipline, x);
}

/// The same men on the same luck under four rules on your team, and under
/// a loose and a strict head coach on another.
#[test]
fn a_strict_rule_gets_them_to_the_weight_room() {
    let run = |strict: Option<u8>, coach: Option<f64>| {
        let (mut w, me, other, d) = winter();
        let team = men(&mut w, if strict.is_some() { me } else { other }, 500, false);
        for &i in &team {
            w.people[i].player.personality.work_ethic = 6.0;
        }
        if let Some(s) = strict {
            w.folk.rules.set_rule(RuleKind::Lifts, s);
        }
        if let Some(x) = coach {
            let c = w.programs[other].head_coach.unwrap();
            strict_as(&mut w, c, x);
        }
        play(&mut w, d, 5);
        read(&w, &team)
    };
    let own = [0, 1, 2, 3].map(|s| run(Some(s), None));
    let ai = [3.0, 17.0].map(|x| run(None, Some(x)));
    println!(
        "lifts skipped a man in five weeks and strength: rule off to strict {own:.3?}, loose and strict coach {ai:.3?}"
    );
    assert!(own.windows(2).all(|x| x[1].0 < x[0].0 && x[1].1 > x[0].1), "{own:?}");
    assert!((0.35..0.7).contains(&(own[3].0 / own[0].0)), "{own:?}");
    assert!(ai[1].0 < 0.7 * ai[0].0 && ai[1].1 > ai[0].1, "{ai:?}");
}

/// The rule takes nothing from a man who was sick, and moves only what is
/// his own doing.
#[test]
fn no_rule_cures_a_fever() {
    use super::super::{Chance, roll};
    let c = Chance { usual: 0.08, now: 0.12, own: 0.068 };
    let (mut sick, mut skipped) = ([0, 0], [0, 0]);
    for k in 0..4000 {
        let weeks = [c, c.led(-0.7)].map(|c| roll(7, c, 0b1_1111, 0b1_0101, k));
        for (n, x) in weeks.iter().enumerate() {
            sick[n] += (x.missed & !x.skipped).count_ones();
            skipped[n] += x.skipped.count_ones();
        }
        assert_eq!(weeks[1].missed & !weeks[0].missed, 0, "a day he was there stays one");
    }
    println!("excused days {sick:?}, skipped days {skipped:?}");
    assert_eq!(sick[0], sick[1]);
    assert!((0.45..0.55).contains(&(f64::from(skipped[1]) / f64::from(skipped[0]))));
    assert!((0..4000).all(|k| roll(7, c.voluntary(), 0b1_1111, 0b1_0101, k).skipped == 0));
}

/// A talk or a punishment brings the man who listens to more of his lifts,
/// wears off, and stays with the team that gave it.
#[test]
fn an_answer_works_on_the_man_who_listens() {
    let (mut w, me, other, d) = winter();
    let you = heed::ruler(&w).expect("your coach");
    let i = men(&mut w, me, 1, false)[0];
    let who = id(&w, i);
    let mut left = |coachable: f64, trust: f32, hard: Option<u8>, day: i32| {
        w.today = d;
        w.training.skips = Default::default();
        let p = &mut w.people[i];
        p.player.personality.coachability = coachable;
        (p.trust, p.trust_in, p.last_role) = (trust, you as u32, Some(PlayingTime::Backup));
        let before = pull_one(&w, &w.people[i], d.add(day));
        if let Some(hard) = hard {
            told(&mut w, who, hard, you);
        }
        (pull_one(&w, &w.people[i], d.add(day)) - before).same_exp()
    };
    let talk = left(10.0, 0.55, Some(0), 0);
    let (hears, deaf) = (left(16.0, 0.85, Some(0), 0), left(4.0, 0.2, Some(0), 0));
    let (ran, later) = (left(10.0, 0.55, Some(1), 0), left(10.0, 0.55, Some(0), 61));
    println!(
        "lifts skipped after a talk: usual {talk:.2}, listens {hears:.2}, stopped listening {deaf:.2}; run {ran:.2}"
    );
    assert!(hears < talk && talk < deaf && deaf < 1.0 && ran < talk && (later - 1.0).abs() < 1e-9);
    // Every team's men read one rule, one man at a time or all in a pass.
    let firm = Firm::all(&w);
    assert_eq!(pull(&w, &firm, &w.people[i], d), pull_one(&w, &w.people[i], d));
    told(&mut w, who, 3, you);
    let sat = pull_one(&w, &w.people[i], d);
    w.people[i].college = Some(other);
    let gone = pull_one(&w, &w.people[i], d);
    w.training.skips = Default::default();
    assert_eq!(gone, pull_one(&w, &w.people[i], d), "another school's punishment is nothing to him");
    assert!(sat < gone);
}

/// When his head coach hears of him, by how strict the rule is.
#[test]
fn the_rule_says_when_the_coach_hears() {
    let d = Date::ymd(2026, 2, 2);
    let x = |open: [u8; WEEKS]| Skips { weeks: open, open, ..Default::default() };
    // Off, lenient, firm, strict.
    let hears = |x: &Skips| [0, 1, 2, 3].map(|s| due(x, s, d));
    assert_eq!(hears(&x([0, 1, 0, 0, 0])), [false; 4], "the odd one is the strength staff's");
    assert_eq!(hears(&x([0, 1, 0, 1, 0])), [false, false, false, true]);
    assert_eq!(hears(&x([0, 2, 0, 1, 0])), [false, false, true, true]);
    assert_eq!(hears(&x([0, 1, 1, 1, 1])), [false, true, true, true]);
    // This week's are still to come, and a man who was there last week is
    // left alone.
    assert_eq!(hears(&x([3, 0, 3, 0, 0])), [false; 4]);
    // Answered three weeks ago: one sooner, and the old ones are settled.
    let t = Told { on: d.add(-21), ..Default::default() };
    let y = Skips { weeks: [0, 2, 0, 1, 2], open: [0, 2, 0, 0, 0], told: Some(t), ..Default::default() };
    assert_eq!(hears(&y), [false, false, true, true]);
    assert_eq!(hears(&Skips { told: Some(Told { on: d.add(-61), ..t }), ..y }), [false, false, false, true]);
    let one = Skips { weeks: [0, 1, 0, 0, 0], open: [0, 1, 0, 0, 0], ..y };
    assert_eq!(hears(&one), [false; 4], "never the odd one");
    // A month later nothing is left of a man with no answer.
    let mut roll = Roll { monday: d, men: [(7, x([2, 0, 0, 0, 0])), (8, y)].into() };
    roll.turn(d);
    assert_eq!(roll.men[&7].weeks[0], 2, "the same Monday twice");
    roll.turn(d.add(7));
    assert_eq!(roll.men[&7].open, [0, 2, 0, 0, 0]);
    roll.turn(d.add(70));
    assert!(!roll.men.contains_key(&7) && roll.men[&8].weeks == [0; WEEKS]);
}

/// A man with `n` skipped lifts last week on your staff's roll, and one
/// today.
fn skipper(w: &mut World, i: usize, d: Date, n: u8, today: bool) {
    use crate::training::attend::{Short, TeamWent, Went};
    let who = id(w, i);
    let days = |bits: u8| Went { missed: bits, skipped: bits, ..Default::default() };
    let week =
        |monday, bits| TeamWent { monday, lifts: 0b1_0111, room: 0, short: vec![Short { id: who, went: days(bits) }] };
    let last = [0, 0b1, 0b11, 0b111][usize::from(n)];
    w.training.went = vec![week(d.add(-7), last), week(d, u8::from(today))];
    let now = u8::from(today);
    let was = w.training.skips.men.get(&who).copied().unwrap_or_default();
    let x = Skips { weeks: [now, n, 0, 0, 0], open: [now, n, 0, 0, 0], ..was };
    w.training.skips = Roll { monday: d, men: [(who, x)].into() };
}

/// Your staff brings it to you on Monday with what he did, your ruling
/// settles it and works on him, and the same lifts never come up twice.
#[test]
fn a_skipped_lift_comes_to_your_office() {
    let (mut w, me, _, d) = winter();
    let i = men(&mut w, me, 1, false)[0];
    let who = id(&w, i);
    w.today = d;
    w.folk.rules = Rulebook { set: true, ..rules::standard(crate::calendar::Level::College) };
    let lifts = |w: &World| w.folk.cases.iter().filter(|v| v.kind == RuleKind::Lifts).count();
    // Two are the strength staff's under a firm rule, three are yours.
    skipper(&mut w, i, d, 2, false);
    rules::day(&mut w, d);
    assert_eq!(lifts(&w), 0);
    skipper(&mut w, i, d, 3, false);
    w.folk.rules.set_rule(RuleKind::Lifts, 0);
    rules::day(&mut w, d);
    assert_eq!(lifts(&w), 0, "no rule, no case");
    w.folk.rules.set_rule(RuleKind::Lifts, 2);
    rules::day(&mut w, d);
    rules::day(&mut w, d);
    assert_eq!(lifts(&w), 1, "one case, not two");
    let v: Violation = w.folk.cases.iter().find(|v| v.id == who).cloned().unwrap();
    let s = scene::open(&mut w, v.scene).unwrap();
    let text = s.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("\n");
    println!("{text}");
    assert!(text.contains("skipped Wednesday's lift with no excuse, his third in four weeks"), "{text}");
    assert!(!text.contains("a few minutes") && !text.contains("morning meeting"), "{text}");
    let before = pull_one(&w, &w.people[i], d);
    let run = s.picks.iter().find(|p| p.label.contains("running")).expect("running").code;
    scene::answer(&mut w, v.scene, run).unwrap();
    assert!(pull_one(&w, &w.people[i], d) < before - 0.2);
    let r = w.folk.rules.rulings.last().unwrap();
    assert_eq!((r.kind, r.response), (RuleKind::Lifts, Response::Running));
    let x = w.training.skips.men[&who];
    assert_eq!((x.open, x.weeks[1]), ([0; WEEKS], 3), "answered, still on the record");
    rules::day(&mut w, d);
    assert_eq!(lifts(&w), 0, "he has answered for those");
    assert!(rules::can_take_up(&w, who).is_err());
}

/// Every other team's head coach answers it too, from the same record.
#[test]
fn other_teams_answer_it_as_well() {
    let (mut w, _, other, d) = winter();
    let i = men(&mut w, other, 1, false)[0];
    let who = id(&w, i);
    let c = w.programs[other].head_coach.unwrap();
    strict_as(&mut w, c, 11.0);
    w.today = d;
    skipper(&mut w, i, d, 2, false);
    rules::day(&mut w, d);
    assert!(w.training.skips.men[&who].told.is_none(), "a firm coach waits for the third");
    skipper(&mut w, i, d, 3, false);
    rules::day(&mut w, d);
    let t = w.training.skips.men[&who].told.expect("an answer");
    assert_eq!((t.by as usize, t.hard, t.on), (c, 0, d), "a talk first");
    assert!(!w.folk.ai_priors.contains_key(&who), "no other rule reads it");
    // He keeps at it: winter running, then a suspension.
    let mut hard = Vec::new();
    for k in 1..4 {
        let d = d.add(7 * k);
        w.today = d;
        skipper(&mut w, i, d, 3, false);
        rules::day(&mut w, d);
        let x = w.training.skips.men[&who];
        assert_eq!((x.answered, i32::from(x.answers)), (Some(d), k + 1));
        hard.push(x.told.unwrap().hard);
    }
    assert_eq!(hard, [1, 1, 1]);
    strict_as(&mut w, c, 15.0);
    let d = d.add(28);
    w.today = d;
    skipper(&mut w, i, d, 3, false);
    rules::day(&mut w, d);
    assert_eq!(w.training.skips.men[&who].told.unwrap().hard, 4, "a strict coach suspends him");
}

/// You don't have to wait for your staff: a lift he skipped today is yours
/// to take up or to talk to him about, and an excused one isn't.
#[test]
fn you_can_take_it_up_yourself() {
    let skipped = || {
        let (mut w, me, _, d) = winter();
        let i = men(&mut w, me, 1, false)[0];
        w.today = d;
        w.folk.rules = Rulebook { set: true, ..rules::standard(crate::calendar::Level::College) };
        skipper(&mut w, i, d, 0, true);
        let who = id(&w, i);
        (w, i, who, d)
    };
    let (mut taken, _, who, _) = skipped();
    assert!(rules::can_take_up(&taken, who).is_ok());
    // Excused: nothing to answer for.
    let was = std::mem::take(&mut taken.training.went[1].short[0].went.skipped);
    assert!(rules::can_take_up(&taken, who).is_err());
    taken.training.went[1].short[0].went.skipped = was;
    taken.folk.rules.set_rule(RuleKind::Lifts, 0);
    assert!(rules::take_up(&mut taken, who).unwrap_err().contains("no rule on lifts"));
    taken.folk.rules.set_rule(RuleKind::Lifts, 1);
    let sid = rules::take_up(&mut taken, who).unwrap();
    let s = scene::open(&mut taken, sid).unwrap();
    assert!(s.kind == Kind::Discipline && !s.picks.is_empty());
    assert!(rules::take_up(&mut taken, who).is_err(), "one case at a time");
    // A captain can lose his captaincy over it, and that is more than a talk.
    let (mut w, i, who, _) = skipped();
    let Some(Team::College(t)) = claims::team_of(&w, i) else { panic!("a college man") };
    w.programs[t].captains = vec![i];
    let sid = rules::take_up(&mut w, who).unwrap();
    scene::open(&mut w, sid).unwrap();
    scene::answer(&mut w, sid, captain::SEASON).unwrap();
    scene::answer(&mut w, sid, captain::ALONE).unwrap();
    assert!(w.programs[t].captains.is_empty());
    assert_eq!(w.training.skips.men[&who].told.unwrap().hard, 3);
    // A check-in about it is a warning, and settles it.
    let (mut w, i, who, d) = skipped();
    let sid = (0..200)
        .find_map(|k| {
            w.folk.base = 1000 + k;
            (0..6).find_map(|s| {
                (w.today, w.played) = (d, w.seat_zone().stops(d)[s] + 1);
                let here = building::now(&w)?.moments.iter().any(|m| m.id == who && m.skipped);
                here.then(|| check_in::check_in(&mut w, who).unwrap())
            })
        })
        .expect("a stop where you hear of it");
    let before = pull_one(&w, &w.people[i], d);
    let mut s = w.folk.scenes.iter().find(|s| s.id == sid).cloned().unwrap();
    talks::finish_talk(&mut w, &mut s, who);
    assert!(s.outcome.iter().any(|x| x.contains("who is at the lifts")), "{:?}", s.outcome);
    assert!(pull_one(&w, &w.people[i], d) < before - 0.2);
    assert!(rules::can_take_up(&w, who).is_err());
}

/// The record saves, and a rulebook from before lifts had their own line is
/// as strict on them as it was on being on time.
#[test]
fn an_older_book_gets_the_rule() {
    let (mut w, me, _, d) = winter();
    let i = men(&mut w, me, 1, false)[0];
    skipper(&mut w, i, d, 3, true);
    let t = Told { on: d, by: 3, hard: 1, ..Default::default() };
    w.training.skips.men.get_mut(&id(&w, i)).unwrap().told = Some(t);
    let back: SeatTraining = crate::save::from_bytes(&rmp_serde::to_vec_named(&w.training).unwrap()).unwrap();
    assert_eq!(back.skips, w.training.skips);
    w.training.skips = Roll::default();
    assert!(serde_json::to_value(&w.training).unwrap().get("skips").is_none());
    // An older book, with and without a rule on being on time.
    for late in [0, 1, 3] {
        let mut b = Rulebook { set: true, ..Default::default() };
        b.add(RuleKind::Curfew, 2);
        if late > 0 {
            b.add(RuleKind::OnTime, late);
        }
        let load = b.load();
        w.folk.rules = b;
        rules::after_load(&mut w);
        assert_eq!(w.folk.rules.strict(RuleKind::Lifts), late);
        assert_eq!(w.folk.rules.load(), load, "nothing else reads it as a longer book");
        // Taken off by you, it stays off.
        w.folk.rules.set_rule(RuleKind::Lifts, 0);
        rules::after_load(&mut w);
        assert_eq!(w.folk.rules.strict(RuleKind::Lifts), 0);
    }
}
