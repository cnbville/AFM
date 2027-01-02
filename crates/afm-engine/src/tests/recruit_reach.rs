//! The recruit's other talks (talk facts lane L6; `world::folk::{reach,
//! pledge}`, `calendar::contact`): a call is three exchanges at half a
//! sit-down and a message one at a quarter, on the era's rules; his
//! family calls when something they weigh changes, and opens on it, once
//! his recruiting is open and only about what happened since you took the
//! job; an urgent call (his decision near, the race close) stops Continue
//! and any other waits a week as a memo; the official visit ends in your
//! office; a promise to a recruit pulls by how far they believe it and is
//! judged on what he sees once he's yours; and AI staffs' calls and
//! official-visit sit-downs fill their cases in one step under the one
//! cap.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::data::Division;
use crate::world::folk::case::{self, CASE_TOP, MESSAGE, PHONE};
use crate::world::folk::claims::{self, Ear, Group, Kind, Tier};
use crate::world::folk::persona::coming::{self, Come};
use crate::world::folk::scene::{self, Kind as Scenes, Scene};
use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
use crate::world::folk::{pledge, reach};
use crate::world::front_office::college as fc;
use crate::world::{CommitTiming, Signed, Stage, World, recruiting};

const POINT: std::ops::Range<u32> = 7100..7300;
const GROUP: std::ops::Range<u32> = 7500..7507;
const LEAVE: u32 = 719;
const PROMISE_MENU: u32 = 7520;

/// Your FBS program (one that gives scholarships: an academy offers only
/// to boys who apply) and `n` high school seniors of the class signing next.
fn class(n: usize) -> (World, usize, Vec<usize>) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    let next = recruiting::next_class(&w);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    for &i in &kids {
        w.people[i].class_of = next;
    }
    (w, mine, kids)
}

/// A recruit holding your offer whose family weighs playing time, and
/// another recruit at his spot (a commitment of his to you is what the
/// family calls about). His decision is the fall's last wave, far off, so
/// a call about him can wait (`reach::urgent`). Were he still looking after
/// February's signing day, his own Wednesday of the spring would be near
/// (`pressing`).
fn weighs_time(w: &mut World, kids: &[usize]) -> (usize, usize) {
    let signed = recruiting::next_class(w) - 1;
    let near = |w: &World, i: usize| {
        let mut p = w.people[i].clone();
        p.class_of = signed;
        w.today.days_to(recruiting::late_day(w.options.seed, &p, p.class_of)) <= reach::URGENT_DAYS
    };
    let i = *kids
        .iter()
        .find(|&&i| {
            let id = w.people[i].player.id;
            !w.front_office.college.board.iter().any(|t| t.id == id)
                && claims::group_cares(&w.people[i], Ear::Decider)[Group::PlayingTime as usize]
                    >= reach::FAMILY_CARE + 0.1
                && near(w, i)
        })
        .expect("a family that weighs playing time");
    let id = w.people[i].player.id;
    fc::add(w, id).unwrap();
    fc::offer(w, id).unwrap();
    w.people[i].cal.commit_timing = Some(CommitTiming::Summer(4));
    // A blue chip: his family calls the head coach himself, whoever
    // recruits him (`reach::recruiter_takes`).
    w.people[i].stars = reach::CALLS_HEAD_STARS;
    let pos = w.people[i].player.position;
    let other = *kids.iter().find(|&&k| k != i && w.people[k].player.position == pos).expect("another at his spot");
    (i, other)
}

/// Makes a call about him urgent: he is still looking after his class's
/// February signing day with his own Wednesday of the spring near, and the
/// one other school after him is the one nearest yours in his race, inside
/// his bar.
/// `with` sets each school's part before the race is read.
fn pressing(w: &mut World, i: usize, mine: usize, with: impl Fn(&mut World, usize)) {
    let next = recruiting::next_class(w);
    let p = &mut w.people[i];
    p.class_of = next - 1;
    p.cal.late = true;
    p.cal.commit_timing = Some(CommitTiming::Late);
    let others: Vec<usize> = (0..w.programs.len())
        .filter(|&k| k != mine && matches!(w.programs[k].division, Division::FBS | Division::FCS))
        .collect();
    let only = |w: &mut World, k: usize| {
        let offers = &mut w.people[i].cal.offers;
        offers.retain(|&x| x == mine);
        offers.push(k);
        w.people[i].cal.cases.retain(|c| c.prog as usize == mine);
        with(w, k);
    };
    let mut nearest: Option<(f64, usize)> = None;
    for k in others {
        only(w, k);
        let race = fc::race_at(w, i);
        let at = |j: usize| race.iter().find(|r| r.0 == j).map(|r| r.1);
        if let (Some(a), Some(b)) = (at(mine), at(k))
            && nearest.is_none_or(|n| (a - b).abs() < n.0)
        {
            nearest = Some(((a - b).abs(), k));
        }
    }
    let (_, k) = nearest.expect("another school after him");
    only(w, k);
    assert!(reach::urgent(w, i, mine), "his decision is near and the race is inside his bar");
}

/// Plays a talk to its end: the first point on the table each exchange,
/// counting the points made.
fn play(w: &mut World, mut s: Scene) -> (Scene, usize) {
    let mut made = 0;
    for _ in 0..30 {
        if s.done {
            break;
        }
        let code = s
            .picks
            .iter()
            .chain(&s.reach)
            .find(|p| POINT.contains(&p.code))
            .map(|p| p.code)
            .or_else(|| s.picks.iter().find(|p| GROUP.contains(&p.code)).map(|p| p.code))
            .unwrap_or(LEAVE);
        made += usize::from(POINT.contains(&code));
        s = scene::answer(w, s.id, code).expect("an answer on the table");
    }
    assert!(s.done, "the talk ends");
    (s, made)
}

#[test]
fn a_call_is_three_exchanges_at_half_and_the_rules_hold_you_to_a_day() {
    let (mut w, mine, kids) = class(10);
    let mut full = 0;
    for &i in &kids {
        let id = w.people[i].player.id;
        // From 2023 a school may call him as often as it likes; the game's
        // own pace is a call a day.
        assert!(reach::call_rule(&w, id).is_ok(), "{:?}", reach::call_rule(&w, id));
        let sid = reach::call(&mut w, id).expect("you may call him");
        assert!(reach::call(&mut w, id).is_err(), "one call a day");
        let s = scene::open(&mut w, sid).unwrap();
        assert!(s.lines.iter().any(|l| l.by == 2), "he speaks on the phone");
        let (s, made) = play(&mut w, s);
        assert!(made <= 3, "a call is 3 exchanges, not {made}");
        full += usize::from(made == 3);
        // Each point lands at half a sit-down's size at most.
        let c = case::of(&w.people[i], mine).copied().unwrap_or_default();
        for g in Group::ALL {
            assert!(c.groups[g as usize] <= 0.03 * PHONE + 1e-6, "{g:?} {}", c.groups[g as usize]);
        }
        assert!(s.f[0] <= 3.0 * 0.03 * PHONE + 1e-6);
        assert_eq!(reach::contacts(&w, id), 1, "the call counts as a contact");
    }
    assert!(full > 0, "some call used all three exchanges");
}

#[test]
fn a_message_is_one_exchange_at_a_quarter() {
    let (mut w, mine, kids) = class(10);
    let mut sent = 0;
    for &i in &kids {
        let id = w.people[i].player.id;
        let sid = reach::message(&mut w, id).expect("you may write to him");
        assert!(reach::message(&mut w, id).is_err(), "one message a day");
        let s = scene::open(&mut w, sid).unwrap();
        // You write first: nothing of his before your words, and no free
        // questions in a message.
        assert!(!s.lines.iter().any(|l| l.by == 2));
        assert!(!s.picks.iter().any(|p| [709, 7601, 7602, 7603].contains(&p.code)));
        let before = case::of(&w.people[i], mine).map_or(0.0, |c| c.total());
        let (s, made) = play(&mut w, s);
        assert!(made <= 1, "a message is one exchange");
        if made == 1 {
            sent += 1;
            let after = case::of(&w.people[i], mine).map_or(0.0, |c| c.total());
            assert!(after - before <= 0.03 * MESSAGE + 1e-6, "a message lands at a quarter: {}", after - before);
            assert!(s.lines.iter().any(|l| l.by == 2), "he answers");
        }
    }
    assert!(sent > 0, "some message made a point");
}

#[test]
fn his_family_calls_about_a_commitment_at_his_spot_and_opens_on_it() {
    let (mut w, mine, kids) = class(400);
    // A recruit holding your offer whose family weighs playing time, and
    // another at his spot who commits to you today.
    let (i, other) = weighs_time(&mut w, &kids);
    let id = w.people[i].player.id;
    let today = w.today;
    w.people[other].cal.commit = Some((mine, today, false));
    let (ev, g) = reach::family_reason(&w, i, mine).expect("the family has something to call about");
    assert_eq!((ev, g), (Kind::CommitAtSpot, Group::PlayingTime));
    // Within the week his day comes up, and they call.
    for _ in 0..7 {
        let d = w.today;
        reach::day(&mut w, mine, d);
        if w.folk.scenes.iter().any(|s| s.kind == Scenes::FamilyCall && s.a == id as u64) {
            break;
        }
        w.today = w.today.add(1);
    }
    let sid = w.folk.scenes.iter().find(|s| s.kind == Scenes::FamilyCall && s.a == id as u64).expect("they call").id;
    // A call about a commitment at his spot is not about money, and you've
    // named none to him: money stays off the card.
    let call = w.folk.scenes.iter().find(|x| x.id == sid).unwrap();
    assert!(reach::money_off_the_call(&w, call), "money stays off a call about a commitment");
    let s = scene::open(&mut w, sid).unwrap();
    let name = w.people[other].name.clone();
    assert!(s.lines.iter().any(|l| l.by == 2 && l.text.contains(&name)), "they open on what changed: {:?}", s.lines);
    let (_, made) = play(&mut w, s);
    assert!(made <= 2, "a family's call is one or two exchanges");
    // What they called about is talked through: no second call about it.
    assert!(reach::family_reason(&w, i, mine).is_none_or(|x| x.0 != Kind::CommitAtSpot));
}

/// The desk makes the family's call at the office hour, and the people's
/// end-of-day sweep runs in that same step: it must not hand a call you
/// never saw to your staff (an empty "Handed to ..." room).
#[test]
fn a_family_call_made_at_the_office_hour_waits_for_you() {
    let (mut w, mine, kids) = class(400);
    let (i, other) = weighs_time(&mut w, &kids);
    let id = w.people[i].player.id;
    pressing(&mut w, i, mine, |_, _| ());
    let today = w.today;
    w.people[other].cal.commit = Some((mine, today, false));
    let mut sid = None;
    for _ in 0..7 {
        let d = w.today;
        // The office step: the desk's day, then the people's sweep.
        w.calendar.now = Some((d, crate::calendar::zone::moment(d, crate::world::clock::hour::OFFICE)));
        reach::day(&mut w, mine, d);
        sid = w.folk.scenes.iter().find(|s| s.kind == Scenes::FamilyCall && s.a == id as u64).map(|s| s.id);
        if sid.is_some() {
            scene::day(&mut w, d);
            break;
        }
        w.today = w.today.add(1);
    }
    let sid = sid.expect("they call");
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    assert!(!s.done && s.handed.is_none(), "the call waits for you the day it comes");
    assert!(s.stops, "his decision is near and the race close: it is urgent");
    assert!(scene::waiting(&w).iter().any(|s| s.id == sid), "Continue stops for it");
    // Left alone through the next morning's office hour, your staff takes it.
    let next = w.today.add(1);
    w.calendar.now = Some((next, crate::calendar::zone::moment(next, crate::world::clock::hour::OFFICE)));
    scene::day(&mut w, next);
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    assert!(s.done && s.handed.is_some(), "a call that waited a day is handed on");
}

/// Continue plays on hour by hour: the family's call, made at the office
/// hour on the way to the next stop, stops the clock as it rings, so you
/// answer it or hand it on yourself. It used to play past it to the next
/// stop or the night's sweep, which handed it to your staff unseen.
#[test]
fn continue_stops_when_his_family_calls() {
    let (mut w, mine, kids) = class(400);
    // Your desk is set up the day you take the job, as the game does
    // before any action: set up later, it would start over without a
    // recruit from a class that has signed.
    fc::ready(&mut w);
    let (i, other) = weighs_time(&mut w, &kids);
    let id = w.people[i].player.id;
    pressing(&mut w, i, mine, |_, _| ());
    let call =
        |w: &World| w.folk.scenes.iter().find(|s| s.kind == Scenes::FamilyCall && s.a == id as u64).map(|s| s.id);
    let mut sid = None;
    for _ in 0..60 {
        // What the family weighs: another at his spot commits to you.
        let today = w.today;
        w.people[other].cal.commit = Some((mine, today, false));
        // Hand on whatever else waits, as the game's staff button does.
        for s in scene::waiting(&w).iter().map(|s| s.id).collect::<Vec<_>>() {
            let _ = scene::hand(&mut w, s);
        }
        w.continue_until_needed();
        sid = call(&w);
        if sid.is_some() {
            break;
        }
    }
    let sid = sid.expect("they call");
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    assert!(!s.done && s.handed.is_none(), "the call waits for you");
    assert!(scene::waiting(&w).iter().any(|s| s.id == sid), "it rings now: Continue stops for it");
    assert_eq!(Some(w.now()), s.born, "the clock stands where it rang");
    assert_eq!(scene::rings(&w, s), w.now());
}

/// A call that isn't urgent is a memo (Cain, 2026-12-05): it doesn't stop
/// Continue, the memo asks for a call back this week, and a week on your
/// staff calls them back, after which they don't call about it again. The
/// same family with his decision near and the race close: the call stops
/// Continue, and the memo says why.
#[test]
fn a_family_call_waits_as_a_memo_unless_his_decision_is_near_and_close() {
    for urgent in [false, true] {
        let (mut w, mine, kids) = class(400);
        let (i, other) = weighs_time(&mut w, &kids);
        let id = w.people[i].player.id;
        if urgent {
            pressing(&mut w, i, mine, |_, _| ());
        } else {
            assert!(!reach::urgent(&w, i, mine), "his decision is months off");
        }
        let today = w.today;
        w.people[other].cal.commit = Some((mine, today, false));
        let mut sid = None;
        for _ in 0..7 {
            let d = w.today;
            reach::day(&mut w, mine, d);
            sid = w.folk.scenes.iter().find(|s| s.kind == Scenes::FamilyCall && s.a == id as u64).map(|s| s.id);
            if sid.is_some() {
                break;
            }
            w.today = w.today.add(1);
        }
        let sid = sid.expect("they call");
        let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone();
        let letter = crate::world::folk::letters::SCENE_LETTER ^ sid as u64;
        let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.id == letter).expect("a memo");
        let body = mail.body.join(" ");
        if urgent {
            assert!(s.stops && s.title.ends_with("calls"), "urgent: {}", s.title);
            assert!(scene::waiting(&w).iter().any(|x| x.id == sid), "Continue stops for it");
            assert!(body.contains("hear from you today"), "{body}");
            continue;
        }
        assert!(!s.stops && !s.done, "a memo: it waits without stopping");
        assert!(!scene::waiting(&w).iter().any(|x| x.id == sid), "Continue plays on");
        assert!(s.title.ends_with("called"), "{}", s.title);
        assert!(body.contains("call back this week"), "{body}");
        // Six days on it still waits; on the seventh your staff calls back.
        w.today = s.date.add(6);
        scene::day(&mut w, s.date.add(6));
        assert!(!w.folk.scenes.iter().find(|x| x.id == sid).unwrap().done, "it waits the week");
        w.today = s.date.add(7);
        scene::day(&mut w, s.date.add(7));
        let x = w.folk.scenes.iter().find(|x| x.id == sid).unwrap();
        assert!(x.done && x.handed.is_some(), "a week on, your staff calls them back");
        // What they called about is talked through: no second call about it.
        assert!(reach::family_reason(&w, i, mine).is_none_or(|x| x.0 != Kind::CommitAtSpot));
    }
}

/// Only juniors' and seniors' families call until June 15 after his
/// sophomore year (Cain, 2026-12-05), the day the 2023 model opens calls.
#[test]
fn a_sophomores_family_waits_for_june_15_after_his_sophomore_year() {
    let (mut w, mine, kids) = class(400);
    let (i, other) = weighs_time(&mut w, &kids);
    let id = w.people[i].player.id;
    // A sophomore: his class finishes high school two years after the
    // class signing next.
    let sophomores = recruiting::next_class(&w) + 1;
    w.people[i].class_of = sophomores;
    let opens = crate::calendar::contact::after_sophomore_year(sophomores);
    assert!(w.today < opens);
    assert!(!reach::calls_open(sophomores, opens.add(-1)) && reach::calls_open(sophomores, opens));
    assert!(reach::calls_open(sophomores - 1, w.today), "a junior's family calls now");
    let today = w.today;
    w.people[other].cal.commit = Some((mine, today, false));
    assert!(reach::family_reason(&w, i, mine).is_some(), "they have something to call about");
    for _ in 0..7 {
        let d = w.today;
        reach::day(&mut w, mine, d);
        w.today = w.today.add(1);
    }
    assert!(
        !w.folk.scenes.iter().any(|s| s.kind == Scenes::FamilyCall && s.a == id as u64),
        "a sophomore's family doesn't call yet"
    );
}

/// On a new save (or a new job) what happened before you took the job is
/// what you were briefed on: no family calls about it (Cain, 2026-12-05).
#[test]
fn news_from_before_you_took_the_job_is_talked_through() {
    let (mut w, mine, kids) = class(400);
    let (i, other) = weighs_time(&mut w, &kids);
    let since = w.folk.mine.since.expect("the job's first day");
    assert_eq!(since, w.career.as_ref().unwrap().started);
    // The commitment at his spot came the day before you arrived.
    w.people[other].cal.commit = Some((mine, since.add(-1), false));
    let sheet = claims::recruit(&w, i, mine, Ear::Decider);
    let pt = sheet.get(Kind::CommitAtSpot).expect("it is on his sheet");
    assert!(reach::talked_through(&w, w.people[i].player.id, pt));
    assert!(reach::family_reason(&w, i, mine).is_none_or(|x| x.0 != Kind::CommitAtSpot));
    // The same commitment on your first day is news.
    w.people[other].cal.commit = Some((mine, since, false));
    assert_eq!(reach::family_reason(&w, i, mine).map(|x| x.0), Some(Kind::CommitAtSpot));
}

/// The Inbox's list of recruits with a rival's offer (`coming::comes`)
/// reads the same class limit and urgency as his family's calls.
#[test]
fn a_rival_offer_in_your_inbox_follows_the_class_limit_and_the_urgency() {
    let rival_offer = |w: &World, id: u32| {
        coming::comes(w)
            .into_iter()
            .find(|a| a.why == Come::RivalOffer && a.who == crate::world::folk::persona::Them::Player(id))
    };
    let (mut w, mine, kids) = class(400);
    let (i, _) = weighs_time(&mut w, &kids);
    let id = w.people[i].player.id;
    // A rival's case clearly ahead of yours (0.035 to 0.002): he asks if
    // you can match it.
    pressing(&mut w, i, mine, |w, k| {
        let c = case::case_mut(w, i, mine);
        (c.groups[0], c.made) = (0.002, 1);
        let c = case::case_mut(w, i, k);
        (c.groups[0], c.groups[1], c.made) = (0.02, 0.015, 3);
    });
    let a = rival_offer(&w, id).expect("he comes to you about the rival");
    assert!(a.urgent, "his decision is near and the race is close: {}", a.words);
    // Months from his decision it waits in the list.
    w.people[i].class_of += 1;
    w.people[i].cal.late = false;
    w.people[i].cal.commit_timing = Some(CommitTiming::Summer(4));
    let a = rival_offer(&w, id).expect("he still asks");
    assert!(!a.urgent, "{}", a.words);
    // A sophomore before June 15 after his sophomore year isn't on it.
    w.people[i].class_of = recruiting::next_class(&w) + 1;
    assert!(rival_offer(&w, id).is_none());
}

#[test]
fn the_official_visit_ends_with_your_case_and_a_promise() {
    let (mut w, mine, kids) = class(30);
    let mut promised = 0;
    for &i in &kids {
        let id = w.people[i].player.id;
        fc::add(&mut w, id).unwrap();
        fc::offer(&mut w, id).unwrap();
        let today = w.today;
        reach::official_talk(&mut w, id, mine, today);
        let sid = w.folk.scenes.iter().rev().find(|s| s.kind == Scenes::OfficialTalk && s.a == id as u64).unwrap().id;
        let mut s = scene::open(&mut w, sid).unwrap();
        assert!(s.stops, "it waits for you");
        // You can promise him something any time while your offer is out.
        assert!(s.done || s.picks.iter().any(|p| p.code == PROMISE_MENU));
        let mut made = 0;
        for _ in 0..30 {
            if s.done {
                break;
            }
            let point = s.picks.iter().chain(&s.reach).find(|p| POINT.contains(&p.code)).map(|p| p.code);
            // At the end: the promise of his position (731 + 2).
            let code = point.or_else(|| s.picks.iter().find(|p| p.code == 733).map(|p| p.code)).unwrap_or(LEAVE);
            made += usize::from(point.is_some());
            s = scene::answer(&mut w, s.id, code).unwrap();
        }
        assert!(s.done && made <= 6);
        if pledge::on_case(&w, i, mine) == Some(pledge::Kind::Position) {
            promised += 1;
            let c = *case::of(&w.people[i], mine).unwrap();
            assert!(c.pledge > 0.0 && c.pledge <= pledge::PULL[2] as f32 * 2.5, "{}", c.pledge);
            assert!(case::pull(&w.people[i], mine) >= (c.total() + c.pledge) as f64 - 1e-9);
        }
    }
    assert!(promised > 0, "the talk ends on the promise");
}

#[test]
fn a_recruits_promise_is_his_once_he_signs_and_judged_on_what_he_sees() {
    let (mut w, mine, kids) = class(4);
    let i = kids[0];
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    fc::offer(&mut w, id).unwrap();
    let (pull, belief) = pledge::make(&mut w, i, mine, pledge::Kind::Position, Ear::Decider).unwrap();
    assert!(pull > 0.0 && (0.0..=1.0).contains(&belief));
    assert!(pledge::make(&mut w, i, mine, pledge::Kind::Start, Ear::Decider).is_none(), "one promise a school");
    // He signs with you: the promise is yours, due at the season's end.
    let today = w.today;
    w.people[i].cal.signed = Some(Signed {
        program: mine,
        walk_on: false,
        date: today,
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    pledge::log_signed(&mut w, mine);
    pledge::log_signed(&mut w, mine);
    let mine_ps: Vec<_> = w.folk.promises.iter().filter(|p| p.to == PromiseTo::Player(id)).cloned().collect();
    assert_eq!(mine_ps.len(), 1, "logged once");
    let p = &mine_ps[0];
    assert!(matches!(p.kind, PromiseKind::Recruit(2, _)));
    assert!(p.due > today);
    // On your roster at his position: kept. Moved: broken. Never came: it
    // lapses.
    w.people[i].stage = Stage::College;
    w.people[i].college = Some(mine);
    w.people[i].cal.signed = None;
    w.programs[mine].roster.push(i);
    assert!(talks::kept(&w, p));
    let was = w.people[i].player.position;
    w.people[i].player.position =
        crate::positions::Position::ALL.into_iter().find(|&x| x != was && !x.is_specialist()).unwrap();
    assert!(!talks::kept(&w, p), "you moved him");
    w.people[i].player.position = was;
    w.people[i].college = None;
    w.programs[mine].roster.retain(|&k| k != i);
    w.people[i].stage = Stage::HighSchool;
    assert!(talks::lapsed(&w, p), "he never came");
}

#[test]
fn ai_staffs_call_and_sit_down_in_one_step_under_the_cap() {
    let (mut w, mine, kids) = class(200);
    let others: Vec<usize> = (0..w.programs.len())
        .filter(|&j| j != mine && matches!(w.programs[j].division, Division::FBS | Division::FCS))
        .collect();
    for (k, &i) in kids.iter().enumerate() {
        w.people[i].cal.offers = (1..=3).map(|x| others[(k * 7 + x * 41) % others.len()]).collect();
    }
    // A Wednesday: the staffs' calls.
    let mut d = w.today;
    while d.weekday() != Weekday::Wed {
        d = d.add(1);
    }
    w.today = d;
    reach::ai_calls(&mut w, d);
    let mut cases = 0;
    for &i in &kids {
        for c in &w.people[i].cal.cases {
            cases += 1;
            assert!(c.prog as usize != mine, "your calls are yours to make");
            for g in Group::ALL {
                assert!(c.groups[g as usize] <= 0.03 * PHONE + 1e-6, "a call lands at half");
            }
        }
    }
    let offers = kids.len() * 3;
    assert!(
        cases > offers / 4 && cases < offers,
        "about half the offering staffs called this week: {cases} of {offers}"
    );
    // An official visit's sit-down lands at full size, and many talks stay
    // under the one cap.
    for &i in &kids {
        let j = w.people[i].cal.offers[0];
        for k in 0..5 {
            reach::sit_downs(&mut w, &[(i, j, reach::SitDown::Official)], d.add(k));
        }
        let c = case::of(&w.people[i], j).unwrap();
        assert!(c.total() <= CASE_TOP + 1e-6);
    }
    // Before 2023 a junior can't be called in the fall.
    assert!(
        crate::calendar::contact::call_rule(Division::FBS, &w.dates, Date::ymd(2019, 10, 2), 2021, true, &[]).is_err()
    );
    let _ = Tier::Fair;
}

/// A Friday's official visits end in a sit-down each, and what a school can
/// back up reads its money against every rival's: read one visit at a time,
/// each read the schools' rosters again, and a fall Friday crawled (thread
/// "Speed up fall days with visits", 2026-12-24). The day's sit-downs share
/// one read, and leave the cases and promises they'd leave one by one.
#[test]
fn a_days_sit_downs_read_the_schools_once_and_change_nothing() {
    let day = || {
        let (mut w, mine, kids) = class(120);
        let paid: Vec<usize> = (0..w.programs.len())
            .filter(|&j| j != mine && w.programs[j].division == Division::FBS && w.programs[j].plays(w.year + 1))
            .take(6)
            .collect();
        for &j in &paid {
            w.programs[j].collective.budget = 2e6;
        }
        let mut talks = Vec::new();
        for (n, &i) in kids.iter().enumerate() {
            w.people[i].cal.offers = paid.clone();
            // A living room and an office on one day, a few at one school.
            talks.push((i, paid[n % 6], reach::SitDown::Home));
            talks.push((i, paid[n / 6 % 6], reach::SitDown::Official));
        }
        (w, talks)
    };
    let opened = |w: &World| w.paid_memo.opened.load(std::sync::atomic::Ordering::Relaxed);
    let (mut alone, talks) = day();
    let (mut both, _) = day();
    let today = both.today;
    for t in &talks {
        reach::sit_downs(&mut alone, &[*t], today);
    }
    both.paid_memo.check = true;
    let before = opened(&both);
    reach::sit_downs(&mut both, &talks, today);
    assert_eq!(opened(&both), before + 1, "one read of the schools for the whole day");
    let left = |w: &World| {
        let cases: Vec<String> = talks.iter().map(|t| format!("{:?}", w.people[t.0].cal.cases)).collect();
        let b = &w.folk.ai_promises;
        (cases, format!("{:?} {:?}", b.promises, b.pending))
    };
    assert_eq!(left(&alone), left(&both));
    assert!(!both.folk.ai_promises.pending.is_empty(), "some of them gave their word");
}

/// A recruit's call about a rival's offer that isn't urgent waits in the
/// list: your call back answers it, and a week with no call or message
/// costs his trust, as your own man's ask does.
#[test]
fn a_rival_offer_that_can_wait_costs_when_left_and_a_call_back_answers_it() {
    use crate::world::folk::persona::{Them, makeup};
    let setup = || {
        let (mut w, mine, kids) = class(400);
        let (i, _) = weighs_time(&mut w, &kids);
        pressing(&mut w, i, mine, |w, k| {
            let c = case::case_mut(w, i, mine);
            (c.groups[0], c.made) = (0.002, 1);
            let c = case::case_mut(w, i, k);
            (c.groups[0], c.groups[1], c.made) = (0.02, 0.015, 3);
        });
        w.people[i].class_of += 1;
        w.people[i].cal.late = false;
        w.people[i].cal.commit_timing = Some(CommitTiming::Summer(4));
        let id = w.people[i].player.id;
        assert!(coming::comes(&w).iter().any(|a| a.why == Come::RivalOffer && a.about == id && !a.urgent));
        coming::day(&mut w);
        let b = w.folk.live.persona.asked.iter().find(|b| b.about == id).expect("his ask is in the book");
        assert!(!b.urgent && b.scene == 0, "it waits in the list: {b:?}");
        (w, id)
    };
    let back = |w: &mut World, id: u32| {
        w.folk.live.persona.asked.iter_mut().find(|b| b.about == id).unwrap().since = w.today.add(-coming::WAIT_DAYS);
    };
    // Left a week with no call: it costs once.
    let (mut w, id) = setup();
    let him = Them::Player(id);
    assert!(reach::call_rule(&w, id).is_ok(), "you may call him back");
    let trust = makeup::trust(&w, him);
    back(&mut w, id);
    coming::day(&mut w);
    assert!(makeup::trust(&w, him) < trust - 0.015, "{trust} -> {}", makeup::trust(&w, him));
    let left = makeup::trust(&w, him);
    coming::day(&mut w);
    assert_eq!(makeup::trust(&w, him), left, "the cost is paid once");
    // Called back: heard, no cost.
    let (mut w, id) = setup();
    let him = Them::Player(id);
    let sid = reach::call(&mut w, id).expect("you may call him back");
    w.folk.scenes.iter_mut().find(|s| s.id == sid).unwrap().done = true;
    let trust = makeup::trust(&w, him);
    back(&mut w, id);
    coming::day(&mut w);
    assert_eq!(makeup::trust(&w, him), trust, "your call answered him");
}

/// A coach who left your program is news to a family only when their boy
/// is tied to him (Cain's gap, 2026-12-20): a kid the new staff offered
/// has nothing to call about; one who gave the old staff his word, took
/// the old head coach's official visit, or would play in the man's room
/// does.
#[test]
fn only_a_family_tied_to_the_coach_who_left_calls_about_it() {
    use crate::world::coach::{Employer, Group as Room, Role, Stint};
    use crate::world::news::{Channel, NewsItem, NewsKind};
    let (mut w, mine, kids) = class(400);
    let i = *kids
        .iter()
        .find(|&&i| claims::group_cares(&w.people[i], Ear::Decider)[Group::People as usize] >= reach::FAMILY_CARE + 0.1)
        .expect("a family that weighs the people");
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    fc::offer(&mut w, id).unwrap();
    let today = w.today;
    // The old head coach: a man of another program, his last stint the
    // head job here, gone today.
    let k = (0..w.coaches.len())
        .find(|&k| w.coaches[k].job.is_some_and(|j| j.employer != Employer::College(mine)) && !w.coaches[k].retired)
        .expect("a coach elsewhere");
    let stint = |role| Stint {
        employer: Employer::College(mine),
        role,
        from: today.year() - 4,
        to: today.year(),
        wins: 0,
        losses: 0,
        titles: 0,
        ended: Default::default(),
    };
    w.coaches[k].history.push(stint(Role::HeadCoach));
    let name = w.coaches[k].name.clone();
    let item = NewsItem {
        date: Some(today),
        at: None,
        year: w.year,
        kind: NewsKind::CoachLeft,
        channel: Channel::News,
        program: Some(mine),
        text: format!("Head coach {name} leaves."),
        refs: Vec::new(),
    }
    .link(crate::calendar::Link::Coach(k as u32), &name);
    w.news.push(item);
    let calls = |w: &World| reach::family_reason(w, i, mine).is_some_and(|x| x.0 == Kind::CoachLeft);
    let sheet = claims::recruit(&w, i, mine, Ear::Decider);
    assert!(sheet.get(Kind::CoachLeft).is_some(), "the news is on his sheet");
    assert!(!calls(&w), "a kid the old head coach never recruited has nothing to call about");
    // He gave the old staff his word before the man left: they call.
    w.people[i].cal.commit = Some((mine, today.add(-30), false));
    assert!(calls(&w), "a commit to the old staff calls");
    // A word given after he left is to the new staff.
    w.people[i].cal.commit = Some((mine, today.add(1), false));
    assert!(!reach::tied_to_left(&w, i, mine, k, today));
    w.people[i].cal.commit = None;
    // The old head coach hosted his official visit.
    w.people[i].cal.visits.push((mine, today.add(-60), crate::world::Visit::Official));
    assert!(reach::tied_to_left(&w, i, mine, k, today), "the head coach who hosted his visit");
    w.people[i].cal.visits.clear();
    assert!(!reach::tied_to_left(&w, i, mine, k, today));
    // The man coached the room he'd join.
    let room = Room::of(w.people[i].player.position);
    w.coaches[k].history.last_mut().unwrap().role = Role::PositionCoach(room);
    assert!(reach::tied_to_left(&w, i, mine, k, today), "his position coach");
    let other = Room::ALL.into_iter().find(|&g| g != room && g != Room::Specialists && g.offense() != room.offense());
    w.coaches[k].history.last_mut().unwrap().role = Role::PositionCoach(other.unwrap());
    assert!(!reach::tied_to_left(&w, i, mine, k, today), "another room's coach");
}

/// A family that doesn't know you, about a three-star whose call can wait,
/// calls the coach who recruits him (screen gaps 12-22, gap 8): he takes
/// the call as your staff would, what they called about is talked through,
/// and it is a line of his Monday memo, not a letter that waits on you.
#[test]
fn a_three_stars_family_calls_his_recruiter() {
    let (mut w, mine, kids) = class(400);
    let (i, other) = weighs_time(&mut w, &kids);
    w.people[i].stars = 3;
    let id = w.people[i].player.id;
    assert!(!reach::urgent(&w, i, mine), "his decision is months off");
    let coach = crate::world::folk::dialogue::caller(&w, i, mine);
    let you = w.career.as_ref().map(|c| c.coach);
    assert!(coach.is_some() && coach != you, "a position coach recruits him");
    assert_eq!(reach::recruiter_takes(&w, i, mine), coach);
    let today = w.today;
    w.people[other].cal.commit = Some((mine, today, false));
    let mut sid = None;
    for _ in 0..7 {
        let d = w.today;
        reach::day(&mut w, mine, d);
        sid = w.folk.scenes.iter().find(|s| s.kind == Scenes::FamilyCall && s.a == id as u64).map(|s| s.id);
        if sid.is_some() {
            break;
        }
        w.today = w.today.add(1);
    }
    let sid = sid.expect("they call");
    let s = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
    assert!(s.done && s.handed.is_some(), "his recruiter took it");
    let desk = &w.career.as_ref().unwrap().desk;
    let letter = crate::world::folk::letters::SCENE_LETTER ^ sid as u64;
    assert!(!desk.mails.iter().any(|m| m.id == letter), "no letter waits on you");
    let memo = desk.mails.iter().find(|m| m.ids.contains(&id) && m.subject.contains("called your staff"));
    let memo = memo.expect("a line of the memo");
    assert!(memo.body.iter().any(|l| l.contains("He took the call")), "{:?}", memo.body);
    assert!(reach::family_reason(&w, i, mine).is_none_or(|x| x.0 != Kind::CommitAtSpot), "talked through");
}

/// On Calm his stars, his word and how well they know you are no reason to
/// call the head coach (delegation step 3; at Arkansas 43 families rang him
/// in two July weeks over those). A decision about three weeks away is, and
/// so is a commit who wavers.
#[test]
fn on_calm_a_family_calls_you_when_he_is_about_to_decide_or_wavers() {
    use crate::world::folk::calm::{self, Pace};
    let (mut w, mine, kids) = class(400);
    let (i, _) = weighs_time(&mut w, &kids);
    w.people[i].stars = 5;
    let coach = crate::world::folk::dialogue::caller(&w, i, mine);
    assert!(coach.is_some());
    assert_eq!(reach::recruiter_takes(&w, i, mine), None, "Full: a five-star's family calls you");
    w.folk.mine.since = Some(w.today.add(-200));
    calm::set(&mut w, Pace::Calm);
    assert_eq!(reach::recruiter_takes(&w, i, mine), coach, "his recruiter's, whatever his stars");
    let today = w.today;
    w.people[i].cal.commit = Some((mine, today, false));
    // Nobody else is after him: his word is firm.
    w.people[i].cal.offers.retain(|&j| j == mine);
    assert!(!reach::wavers(&w, i, mine));
    assert_eq!(reach::recruiter_takes(&w, i, mine), coach, "and a firm commit's");
    w.ground.race.wavers.push(crate::world::ground::race::Waver {
        id: w.people[i].player.id,
        rival: 0,
        date: today,
        signs: vec!["an offer".into()],
        when: Vec::new(),
        fought: None,
        line: None,
    });
    assert_eq!(reach::recruiter_takes(&w, i, mine), None, "one somebody is working calls you");
    w.ground.race.wavers.clear();
    w.people[i].cal.commit = None;
    let next = recruiting::next_class(&w);
    w.people[i].class_of = next - 1;
    w.people[i].cal.late = true;
    w.people[i].cal.commit_timing = Some(CommitTiming::Late);
    assert!(reach::near(&w, i));
    assert_eq!(reach::recruiter_takes(&w, i, mine), None, "and so does one about to decide");
}
