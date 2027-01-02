//! A teammate's pay (people gap 11, `world/folk/mate_pay.rs`): a college
//! player minds what he heard a man beside him makes, by his own makeup, a
//! pro what the public contracts say; the coach's sheet names the man, and
//! a world read back from its file says the same.

use super::legacy::seat;
use super::persona_negotiate::nfl_world;
use crate::calendar::Date;
use crate::player::{PlayingTime, Trait};
use crate::positions::Position;
use crate::same::Same;
use crate::world::folk::claims::{self, Kind};
use crate::world::folk::mate_pay::{self, Heard};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::talk::standing;
use crate::world::folk::{Team, talk_points};
use crate::world::people::{self, Why};
use crate::world::pro::{Status, money};
use crate::world::{Stage, World};

/// A man who minds money and himself, and one who doesn't.
fn makeup(w: &mut World, i: usize, minds: bool) {
    let t = &mut w.people[i].player.personality.traits;
    let (up, down) = if minds { (18.0, 5.0) } else { (6.0, 16.0) };
    t.set(Trait::Greed, up);
    t.set(Trait::Ego, up);
    t.set(Trait::Loyalty, down);
    t.set(Trait::Leadership, down);
}

/// Your program with twelve linebackers on 1 September: the first six start
/// and make 40K, the other six sit, and one of those (the last) makes 2
/// million. Everyone minds money.
fn room() -> (World, usize, Vec<usize>, Vec<(usize, PlayingTime)>) {
    let mut w = seat("scholarship");
    let k = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(12).collect();
    let mut roles = Vec::new();
    for (x, &i) in men.iter().enumerate() {
        let role = if x < 6 { PlayingTime::Starter } else { PlayingTime::Backup };
        makeup(&mut w, i, true);
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(k);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(role);
        q.player.position = Position::LB;
        q.bg.stability = 10.0;
        q.cal.nil_paid = if x == 11 { 2.0e6 } else { 40_000.0 };
        roles.push((i, role));
    }
    w.programs[k].roster = men.clone();
    w.programs[k].seasons.clear();
    w.today = Date::ymd(year, 9, 1);
    (w, k, men, roles)
}

fn who(w: &World, k: usize) -> Vec<(usize, Heard)> {
    let mut v: Vec<_> = mate_pay::room(w, Team::College(k)).into_iter().collect();
    v.sort_by_key(|x| x.0);
    v
}

#[test]
fn a_starter_minds_what_he_heard_a_backup_makes() {
    let (mut w, k, men, roles) = room();
    let v = who(&w, k);
    assert!(!v.is_empty(), "nobody heard of 2 million a year");
    for (i, h) in &v {
        assert_eq!(h.mate, men[11]);
        assert!((1.5e6..=2.5e6).contains(&h.makes), "near enough, never the books: {}", h.makes);
        assert!(h.makes != 2.0e6 && *i != men[11]);
        assert!((0.0..=1.0).contains(&h.bothers));
    }
    // What a man heard stays what he heard, and a new money year asks again.
    assert_eq!(v.iter().map(|x| x.1.makes).collect::<Vec<_>>(), {
        w.today = w.today.add(100);
        who(&w, k).iter().map(|x| x.1.makes).collect::<Vec<_>>()
    });
    // Loyal men who don't care for money shrug it off.
    for &i in &men {
        makeup(&mut w, i, false);
    }
    assert!(who(&w, k).is_empty());
    for &i in &men {
        makeup(&mut w, i, true);
    }
    // The starting quarterback at his position's price bothers nobody.
    let q = &mut w.people[men[11]];
    q.player.position = Position::QB;
    q.last_role = Some(PlayingTime::Starter);
    assert!(who(&w, k).is_empty(), "a starting quarterback's money is his own");
    // On the bench he does.
    w.people[men[11]].last_role = Some(PlayingTime::Backup);
    assert!(!who(&w, k).is_empty());
    // A raise that brings a man near it ends it for him.
    let i = who(&w, k)[0].0;
    w.people[i].cal.nil_paid = 1.5e6;
    assert!(who(&w, k).iter().all(|x| x.0 != i));
    // Camp's read: without the money a man is happier, and he says why.
    w.people[i].cal.nil_paid = 40_000.0;
    let i = who(&w, k)[0].0;
    let camp = |w: &mut World| {
        for &j in &men {
            w.people[j].mood = 0.0;
            w.people[j].trust = 0.5;
        }
        w.today = w.dates.fall_camp;
        people::college_camp_mood(w, &roles);
        (w.people[i].mood, w.people[i].mood_why)
    };
    let with = camp(&mut w);
    w.people[men[11]].cal.nil_paid = 40_000.0;
    let without = camp(&mut w);
    assert!(with.0 < without.0, "{with:?} {without:?}");
    assert!(without.0 - with.0 < 0.5, "it is one part of his mood: {with:?} {without:?}");
    assert!(without.1 != Why::Money as u8);
}

#[test]
fn a_man_paid_somewhere_else_isnt_measured_here_yet() {
    let (mut w, k, men, _) = room();
    // A January arrival's pay is his old school's until July 1.
    w.today = Date::ymd(w.year, 3, 1);
    assert!(!who(&w, k).is_empty());
    w.people[men[11]].cal.nil_role = Some((PlayingTime::Backup, 40_000.0));
    assert!(who(&w, k).is_empty());
}

#[test]
fn the_coach_sees_whose_pay_it_is_and_a_save_keeps_it() {
    let (w, k, men, _) = room();
    let (i, h) = who(&w, k)[0];
    let (id, mate) = (w.people[i].player.id, w.people[men[11]].name.clone());
    let sheet = claims::player(&w, i);
    let pt = sheet.get(Kind::Pay).expect("his money is on the sheet");
    assert_eq!(pt.get("mate"), Some(mate.as_str()));
    let words = talk_points::worry_words(pt);
    assert!(words.contains(&mate) && !words.contains('$'), "{words}");
    let idea = talk_points::idea(pt).unwrap();
    assert!(idea.contains("money is bothering you"), "{idea}");
    // On his own card: the number as he heard it, and that he only heard it.
    let card = standing::words(&w, Them::Player(id)).join(" | ");
    assert!(card.contains(&mate) && card.contains("not a number you've seen"), "{card}");
    assert!(!card.contains("$2 million a year here"), "the books' number: {card}");
    // The man himself has no such line.
    let his = standing::words(&w, Them::Player(w.people[men[11]].player.id)).join(" | ");
    assert!(!his.contains("It bothers you"), "{his}");
    // A world read back says the same.
    let f = std::env::temp_dir().join(format!("afm-mate-pay-{}.afmworld", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f).unwrap();
    let _ = std::fs::remove_file(&f);
    let again = who(&r, k);
    assert_eq!(again.len(), who(&w, k).len());
    let b = again.iter().find(|x| x.0 == i).unwrap().1;
    assert_eq!(
        (b.mate, b.makes.same_bits(), b.bothers.same_bits()),
        (h.mate, h.makes.same_bits(), h.bothers.same_bits())
    );
}

#[test]
fn a_pro_reads_the_contracts() {
    let (mut w, t) = nfl_world();
    let year = w.year;
    // Two starters at one spot, alike but for their deals.
    let men: Vec<usize> = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster)
        .collect();
    let (i, j) = men
        .iter()
        .flat_map(|&a| men.iter().map(move |&b| (a, b)))
        .find(|&(a, b)| {
            a != b
                && w.people[a].player.position == w.people[b].player.position
                && [a, b].iter().all(|&x| people::club_role(&w, t, x) == PlayingTime::Starter)
        })
        .expect("two starters at a spot");
    // Everyone else at the club is paid alike, long ago.
    for &m in &men {
        makeup(&mut w, m, false);
        let c = w.people[m].pro.as_mut().unwrap();
        c.accrued = 6;
        c.contract = Some(money::build(t, money::Kind::Veteran, year - 2, &money::Terms::flat(4, 3.0e6)));
    }
    makeup(&mut w, i, true);
    assert!(!mate_pay::room(&w, Team::Nfl(t)).contains_key(&i));
    let deal = |w: &mut World, m: usize, kind, apy: f64| {
        w.people[m].pro.as_mut().unwrap().contract = Some(money::build(t, kind, year, &money::Terms::flat(4, apy)));
    };
    deal(&mut w, j, money::Kind::Veteran, 60.0e6);
    // A man who just signed his own deal minds nobody's.
    deal(&mut w, i, money::Kind::Veteran, 3.0e6);
    assert!(!mate_pay::room(&w, Team::Nfl(t)).contains_key(&i));
    w.people[i].pro.as_mut().unwrap().contract =
        Some(money::build(t, money::Kind::Veteran, year - 2, &money::Terms::flat(4, 3.0e6)));
    let h = *mate_pay::room(&w, Team::Nfl(t)).get(&i).expect("he can look it up");
    assert_eq!((h.mate, h.makes), (j, w.people[j].pro.as_ref().unwrap().contract.as_ref().unwrap().apy()));
    let card = standing::words(&w, Them::Player(w.people[i].player.id)).join(" | ");
    assert!(card.contains("everyone can look it up"), "{card}");
    // The rookie scale is nobody's fault, and a man on it waits his turn.
    deal(&mut w, j, money::Kind::Rookie, 60.0e6);
    assert!(!mate_pay::room(&w, Team::Nfl(t)).contains_key(&i));
    deal(&mut w, j, money::Kind::Veteran, 60.0e6);
    deal(&mut w, i, money::Kind::Rookie, 3.0e6);
    w.people[i].pro.as_mut().unwrap().accrued = 1;
    assert!(!mate_pay::room(&w, Team::Nfl(t)).contains_key(&i));
}

#[test]
fn a_teammates_new_deal_weighs_on_a_pros_camp() {
    // The same club twice, but for whose fault the other man's money is: the
    // rookie scale's, or the club's.
    let camp = |kind: money::Kind| {
        let (mut w, t) = nfl_world();
        let year = w.year;
        let men: Vec<usize> = w.clubs[t]
            .roster
            .iter()
            .copied()
            .filter(|&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster)
            .collect();
        let i = men.iter().copied().find(|&a| people::club_role(&w, t, a) == PlayingTime::Starter).unwrap();
        let j = men.iter().copied().find(|&a| a != i).unwrap();
        // He is paid what the market says he's worth, on a deal from last
        // season: one he signed this season would be no one's business to him.
        let c = w.people[i].pro.as_mut().unwrap();
        c.accrued = 6;
        c.contract = Some(money::build(t, money::Kind::Veteran, year - 1, &money::Terms::flat(4, 3.0e6)));
        let worth = people::pay_and_worth(&w, i).unwrap().1;
        for (m, k, apy, signed) in [(i, money::Kind::Veteran, worth, year - 1), (j, kind, 8.0 * worth, year)] {
            let c = w.people[m].pro.as_mut().unwrap();
            c.accrued = 6;
            c.contract = Some(money::build(t, k, signed, &money::Terms::flat(4, apy)));
        }
        makeup(&mut w, i, true);
        people::pro_mood(&mut w);
        w.people[i].mood
    };
    let (with, without) = (camp(money::Kind::Veteran), camp(money::Kind::Rookie));
    assert!(with < without, "{with} {without}");
    assert!(without - with < 0.4, "one part of his mood: {with} {without}");
}
