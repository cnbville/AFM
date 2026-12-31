//! What your people noticed, kept on the man (`world/folk/noticed.rs`; Cain
//! 2026-12-25: a player skipped a lift, and asked about it he said he was
//! at the lift): every sign has his own side of it, a stop's signs are kept
//! as you leave it and as a talk opens there, his card carries them at every
//! level with what was behind them, a rule break you haven't ruled on is on
//! it too, and he never flatly denies what your staff has on record. On the
//! tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::player::Trait;
use crate::training::attend::Miss;
use crate::training::rules::Tier;
use crate::world::classes::Cut;
use crate::world::folk::building::{self, Cause, Eye};
use crate::world::folk::life::{Event, Happening};
use crate::world::folk::noticed::{self, Noticed};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::knows::{Answer, Topic};
use crate::world::folk::persona::talk::{between, standing};
use crate::world::folk::persona::{knowing, stores, telling};
use crate::world::folk::rules::{RuleKind, Violation};
use crate::world::folk::talks::Reason;
use crate::world::folk::{Team, check_in};
use crate::world::pro::{ProCareer, Status};
use crate::world::{Stage, World};

/// A boy of a new class on your team, whatever its level.
fn mine(level: &str) -> (World, usize) {
    let mut w = seat(level);
    let before = w.people.len();
    w.add_class_aged(if level == "hs" { 16 } else { 19 });
    let i = before;
    let year = w.year;
    let team = Team::seat(&w).unwrap();
    let q = &mut w.people[i];
    q.bg.gpa = 3.0;
    match team {
        Team::College(j) => {
            q.stage = Stage::College;
            q.college = Some(j);
            q.college_seasons = 1;
            w.programs[j].roster.push(i);
        }
        Team::Nfl(t) => {
            q.stage = Stage::Pro;
            q.pro = Some(Box::new(ProCareer::new(Some(t), Status::Roster, year)));
            w.clubs[t].roster.push(i);
        }
        Team::High(h) => q.hs = h,
        Team::Other(_) => unreachable!(),
    }
    w.rebuild_rosters();
    assert_eq!(crate::world::folk::claims::team_of(&w, i), Some(team));
    (w, i)
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// The clock at your stop `s` of day `d`.
fn at_stop(w: &mut World, d: Date, s: usize) {
    w.today = d;
    w.played = w.seat_zone().stops(d)[s] + 1;
}

/// What skipping the lift leaves on him.
fn lift(w: &World, i: usize, date: Date) -> Noticed {
    Noticed {
        id: id(w, i),
        date,
        section: 0,
        did: "you missed the 6 AM lift".into(),
        said: "missed the 6 AM lift".into(),
        from: "the strength coach".into(),
        why: "you're homesick".into(),
    }
}

#[test]
fn every_sign_has_his_own_side_of_it() {
    let events = [
        Event::Birth,
        Event::Wedding,
        Event::ParentIll,
        Event::Death,
        Event::Divorce,
        Event::MoneyTrouble,
        Event::Community,
        Event::Homesick,
        Event::Graduation,
    ];
    let moods = [
        Reason::Benched,
        Reason::Discipline,
        Reason::ArrestShame,
        Reason::ArrestAnger,
        Reason::PromiseBroken,
        Reason::CoachLeft,
        Reason::LieSeen,
        Reason::RecruitLie,
        Reason::Praise,
        Reason::PromiseKept,
        Reason::JobWon,
    ];
    let mut causes = vec![
        Cause::Grades,
        Cause::DeansList,
        Cause::Hurt,
        Cause::Back,
        Cause::FirstStart,
        Cause::Scholarship,
        Cause::FriendGone,
    ];
    causes.extend(events.map(Cause::Life));
    causes.extend(moods.map(Cause::Mood));
    let away = [(true, true, false), (true, false, true), (true, false, false), (false, true, true)]
        .map(|(lift, room, excused)| Miss::Away { lift, room, excused });
    causes.extend(away.into_iter().chain([Miss::Late, Miss::Loose]).map(Cause::Skipped));
    let cuts = [Cut::Week, Cut::Both, Cut::Class, Cut::Hall];
    causes.extend(cuts.map(|c| Cause::Skipped(Miss::School(c))));
    let eyes = [
        Eye::You,
        Eye::Strength,
        Eye::Adviser,
        Eye::Trainer,
        Eye::Coach,
        Eye::Captain,
        Eye::Friend,
        Eye::Teacher,
        Eye::Family,
        Eye::Himself,
    ];
    for c in causes {
        for e in eyes {
            let all = building::sayings(c, e);
            assert!(!all.is_empty(), "{c:?} {e:?}");
            for (his, yours) in all {
                assert!(yours.starts_with("you ") || yours.starts_with("your "), "{c:?} {e:?}: {yours}");
                // He is never "he" on his own side, nor you "you" on yours.
                let said: Vec<&str> = yours.split(|c: char| !c.is_alphanumeric()).collect();
                assert!(!said.iter().any(|x| ["him", "himself"].contains(x)), "{yours}");
                assert!(!his.is_empty() && !his.ends_with('.') && !yours.ends_with('.'), "{his} / {yours}");
            }
        }
    }
}

#[test]
fn a_skipped_lift_is_kept_on_him_from_the_stop() {
    let (mut w, i) = mine("college");
    let him = id(&w, i);
    let from = w.dates.fall_camp.add(14).on_or_after(Weekday::Tue);
    w.folk.life.events.push(Happening { id: him, event: Event::Homesick, date: from, told: false });
    let mut kept = 0;
    let mut opened = false;
    for k in 0..60 {
        for s in 0..6 {
            at_stop(&mut w, from.add(k), s);
            let Some(m) = building::now(&w).and_then(|h| h.moments.into_iter().find(|m| m.id == him)) else { continue };
            // Stopped for him there: the talk opens knowing it. Any other
            // time it is kept as you leave the stop.
            if m.cause != Cause::DropBy && !opened {
                check_in::check_in(&mut w, him).unwrap();
                opened = true;
            } else {
                check_in::leave(&mut w);
            }
            let n = w.folk.checks.noticed.iter().rev().find(|n| n.id == him).unwrap().clone();
            assert_eq!((n.date, n.section, &n.did), (w.local_now().date, s as u8, &m.did));
            assert!(m.sign.contains(&n.said) && !n.said.contains("[["), "{} / {}", m.sign, n.said);
            assert_eq!(n.why == "you're homesick", m.cause == Cause::Life(Event::Homesick), "{n:?}");
            let card = standing::words(&w, Them::Player(him)).join(". ");
            assert!(card.contains(&m.did), "{}: {card}", m.did);
            assert!(card.contains("you never deny it"), "{card}");
            // Once a stop, however often you leave it.
            let len = w.folk.checks.noticed.len();
            check_in::leave(&mut w);
            assert_eq!(w.folk.checks.noticed.len(), len);
            kept += 1;
        }
    }
    assert!(opened && kept > 3, "{kept} signs in 60 days");
    let last = w.folk.checks.noticed.iter().map(|n| n.date).max().unwrap();
    assert!(w.folk.checks.noticed.iter().all(|n| n.date.days_to(last) <= noticed::KEEP_DAYS), "older ones go");
    // It saves and loads, and a file from before it loads empty.
    let c = w.folk.checks.clone();
    let back: check_in::Checks = crate::save::from_bytes(&rmp_serde::to_vec_named(&c).unwrap()).unwrap();
    assert_eq!(back, c);
    let before: check_in::Checks = serde_json::from_str("{}").unwrap();
    assert!(before.noticed.is_empty());
}

#[test]
fn he_knows_it_at_every_level_in_any_later_talk() {
    for level in ["college", "hs", "nfl"] {
        let (mut w, i) = mine(level);
        let him = Them::Player(id(&w, i));
        let card = |w: &World| standing::words(w, him).join(". ");
        assert!(!card(&w).contains("6 AM lift"), "{level}: nothing noticed, nothing said");
        let day = w.local_now().date;
        let n = lift(&w, i, day.add(-1));
        w.folk.checks.noticed.push(n);
        let c = card(&w);
        assert!(c.contains("Yesterday you missed the 6 AM lift (the strength coach saw it)"), "{level}: {c}");
        assert!(c.contains("What has been behind it: you're homesick (private: yours to tell or not)"), "{c}");
        assert!(c.contains("you never deny it or say you were there"), "{c}");
        // His family hears what the staff saw, never what's behind it.
        let kin = standing::words(&w, Them::Kin(id(&w, i), 0)).join(". ");
        assert!(kin.contains("yesterday: he missed the 6 AM lift"), "{level}: {kin}");
        assert!(kin.contains("you don't say it didn't happen") && !kin.contains("homesick"), "{kin}");
        // Weeks on it is behind him.
        w.folk.checks.noticed[0].date = day.add(-noticed::KEEP_DAYS - 1);
        assert!(!card(&w).contains("6 AM lift"), "{level}");
    }
}

#[test]
fn a_break_waiting_on_your_ruling_is_on_his_card() {
    for level in ["college", "hs", "nfl"] {
        let (mut w, i) = mine(level);
        let him = id(&w, i);
        let v = Violation { id: him, kind: RuleKind::Curfew, date: w.today.add(-1), scene: 0, prior: 0 };
        w.folk.cases.push(v);
        let words = between::words(&w, Them::Player(him)).join(". ");
        assert!(words.contains("you missed curfew the night before the game"), "{level}: {words}");
        assert!(words.contains("hasn't ruled on it yet") && words.contains("you never deny it"), "{words}");
    }
}

#[test]
fn he_never_flatly_denies_what_your_staff_has() {
    let (mut w, i) = mine("college");
    let him = Them::Player(id(&w, i));
    // A man with every reason to lie.
    let t = &mut w.people[i].player.personality;
    t.traits.set(Trait::Professionalism, 1.0);
    t.traits.set(Trait::Loyalty, 1.0);
    w.people[i].trust = 0.1;
    let start = w.today;
    // The weeks a case waits on your desk at most.
    let lies = |w: &mut World| {
        let mut n = 0;
        for k in 0..28 {
            w.today = start.add(k);
            let known = knowing::knows(w, him, Topic::RuleBreak, None);
            assert!(!known.is_empty());
            let parts = telling::parts(w, him, Topic::RuleBreak, None, None, 0);
            let told = telling::tell(w, him, &known, &parts);
            n += (told.answer == Answer::Lies) as u32;
        }
        w.today = start;
        n
    };
    // A break your staff never saw he can still lie about.
    stores::record_unseen(&mut w, i, RuleKind::Curfew, start);
    assert!(lies(&mut w) > 5, "he lies about what nobody saw");
    // One your staff has waiting on your desk he can't.
    let v = Violation { id: id(&w, i), kind: RuleKind::OnTime, date: start, scene: 0, prior: 0 };
    w.folk.cases.push(v);
    assert_eq!(lies(&mut w), 0);
}

/// The staff's own notes on what he skipped read as his own too: every
/// word `offseason::sign` can write about a man who isn't there.
#[test]
fn a_staff_note_on_skipped_sessions_is_his_to_know() {
    use crate::training::offseason::{sign, skipped};
    let (mut w, i) = mine("college");
    let p = w.people[i].player.clone();
    for (tier, want) in [(Tier::College, 1), (Tier::High, 2), (Tier::Pro, 2)] {
        // The staff's own record in a summer they run, none on his own time.
        let own = tier == Tier::Pro;
        let record = |k: usize| (!own).then_some(([4, 9][k % 2], 16));
        let there = (!own).then_some((0, 16));
        let mut seen = std::collections::BTreeSet::new();
        for k in 0..100usize {
            let s = sign(tier, &p, "Lee Hall", 0.5, 0.0, k as f64 / 100.0, record(k)).unwrap();
            if matches!(s.dept, "strength" | "facility")
                && let Some(x) = skipped(&s.text)
            {
                seen.insert(x);
            }
            let good = sign(tier, &p, "Lee Hall", 1.3, 0.0, k as f64 / 100.0, there).unwrap();
            assert_eq!(skipped(&good.text), None, "{}", good.text);
        }
        assert_eq!(seen.len(), want, "{tier:?}: {seen:?}");
    }
    let s = sign(Tier::College, &p, "Lee Hall", 0.5, 0.0, 0.5, Some((2, 16))).unwrap();
    let note = crate::training::seat::Note { date: w.today, id: p.id, dept: s.dept.into(), text: s.text };
    w.training.notes.push(note);
    let card = standing::words(&w, Them::Player(p.id)).join(". ");
    assert!(card.contains("Today you had missed summer sessions, and your numbers were down"), "{card}");
}
