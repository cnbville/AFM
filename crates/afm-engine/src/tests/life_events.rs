//! Coach life lane CL4 (`world/folk/life_events.rs`,
//! `docs/design/coach-life.md`): life events. Classes of marriages, families
//! and parents on the lane's own steps against the real rates, then each
//! event on the tiny seat worlds (the quick check runs them): engagement,
//! the wedding, a birth and its name, an anniversary, a hard stretch, a
//! parent's last illness, and a move while engaged.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::rng::Rng;
use crate::world::World;
use crate::world::folk::dating::{self, Stage};
use crate::world::folk::life_events::{self as le, Elder, Expecting, Rough};
use crate::world::folk::scene::{self, Kind};
use crate::world::folk::you::{self, Night};
use crate::world::folk::your_people::{self as yp, Ended, Lives, Met, Other, Saw};

fn spring(w: &World) -> Date {
    Date::ymd(w.year, 3, 10).on_or_after(Weekday::Mon)
}

fn married(w: &mut World) {
    let p = &mut w.career.as_mut().unwrap().you.profile;
    p.status = "Married".into();
    p.spouse = "Megan Hart".into();
    p.spouse_she = Some(true);
    p.children = vec![("Ava".into(), w.year - 6)];
    p.children_she = vec![Some(true)];
    yp::redraw(w);
}

fn events(w: &mut World) -> &mut le::Events {
    &mut w.career.as_mut().unwrap().people.events
}

fn scene_of(w: &World, b: u64) -> Option<u32> {
    w.folk.scenes.iter().rev().find(|s| s.kind == Kind::Family && s.a == le::EVENT && s.b == b && !s.done).map(|s| s.id)
}

/// Someone you've been together with for a while.
fn together(w: &mut World, d: Date, weeks: i32) {
    dating::meet_by(w, d.add(-7 * weeks - 120), Met::Friends).expect("met");
    let s = w.career.as_mut().unwrap().people.seeing.as_mut().unwrap();
    s.stage = Stage::Together;
    s.together = Some(d.add(-7 * weeks));
    s.dates = 40;
    s.feel = 0.85;
    s.fit = 0.8;
    s.her.wants.stay = 0.2;
}

/// A class of marriages on the lane's weekly step, with each hard stretch
/// answered one of three ways: divorce by year 20 near the real share for
/// college-educated first marriages (about 30%), more at a strained home.
#[test]
fn marriages_end_like_real_ones() {
    let run = |home_mean: f64, n: usize| {
        let mut r = Rng::new(41);
        let mut ended = 0;
        for _ in 0..n {
            let home = (home_mean + 0.08 * r.normal(0.0, 1.0)).clamp(0.05, 0.95);
            let fit = (0.62 + 0.1 * r.normal(0.0, 1.0)).clamp(0.2, 0.95);
            let mut calm = 0;
            for week in 0..20 * 52 {
                if week < calm {
                    continue;
                }
                if r.next() < le::rough_week(week / 52, 2005 + week / 52, home, fit, 0.0, false) {
                    let answer = r.int(1, 3) as u8;
                    if r.next() < le::end_chance(answer, r.chance(0.5), home) {
                        ended += 1;
                        break;
                    }
                    calm = week + le::ROUGH_WEEKS + le::CALM_WEEKS;
                }
            }
        }
        ended as f64 / n as f64
    };
    let typical = run(0.6, 6000);
    let strained = run(0.35, 3000);
    let happy = run(0.85, 3000);
    eprintln!("divorced by year 20: typical {typical:.3}, strained {strained:.3}, happy {happy:.3}");
    assert!((0.24..=0.37).contains(&typical), "{typical}");
    assert!(strained > 1.4 * typical && happy < 0.75 * typical, "{strained} {typical} {happy}");
}

/// A class of married couples (the wife's age at the wedding near the
/// era's median) on the lane's draws: completed families near the Census's
/// ever-married women (mean a little over 2, about one in ten with none),
/// the first child about two years after the wedding.
#[test]
fn families_grow_like_real_ones() {
    let mut r = Rng::new(43);
    let n = 8000;
    let (mut total, mut none, mut firsts) = (0u32, 0u32, Vec::new());
    for _ in 0..n {
        let age0 = (28.0 + 3.5 * r.normal(0.0, 1.0)).clamp(19.0, 42.0);
        let wanted = le::wanted(&mut r);
        let mut have = 0u8;
        let mut trying = r.int(0, 30) as f64 / 12.0;
        let mut t = 0.0;
        while have < wanted && age0 + t < 46.0 {
            t += 7.0 / 365.25;
            if t < trying {
                continue;
            }
            if r.next() < le::weekly(le::fecund(age0 + t)) {
                t += 266.0 / 365.25;
                if have == 0 {
                    firsts.push(t);
                }
                have += 1;
                trying = t + r.int(6, 24) as f64 / 12.0;
            }
        }
        total += have as u32;
        none += (have == 0) as u32;
    }
    firsts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = total as f64 / n as f64;
    let childless = none as f64 / n as f64;
    let first = firsts[firsts.len() / 2];
    eprintln!("children {mean:.2}, none {childless:.3}, first child {first:.2} years after the wedding");
    assert!((1.85..=2.4).contains(&mean), "{mean}");
    assert!((0.07..=0.16).contains(&childless), "{childless}");
    assert!((1.3..=3.0).contains(&first), "{first}");
}

/// Parents from 55 on the lane's daily step: they die at the life table's
/// rate (survival to 85 within a few points of the table's), most of them
/// after their health failed first.
#[test]
fn parents_die_at_the_life_tables_rate() {
    let mut r = Rng::new(47);
    let n = 3000;
    let (mut alive85, mut after_failing, mut deaths) = (0, 0, 0);
    let mut table = 1.0;
    for age in 55..85 {
        table *= 1.0 - yp::death_chance(age as f64, false);
    }
    for _ in 0..n {
        let mut failing = false;
        let mut dead = false;
        'life: for age in 55..85 {
            let q = yp::death_chance(age as f64, false);
            for _ in 0..365 {
                match le::elder_day(q, failing, age as f64, r.next()) {
                    Elder::Dies => {
                        deaths += 1;
                        after_failing += failing as i32;
                        dead = true;
                        break 'life;
                    }
                    Elder::Fails => failing = true,
                    Elder::Same => {}
                }
            }
        }
        alive85 += (!dead) as i32;
    }
    let alive = alive85 as f64 / n as f64;
    let failed = after_failing as f64 / deaths as f64;
    eprintln!("alive at 85: {alive:.3} (table {table:.3}); died after failing: {failed:.2}");
    assert!((alive - table).abs() < 0.03, "{alive} {table}");
    assert!(failed > 0.6, "{failed}");
}

/// Together half a year: a moment to propose; she says yes, her parents
/// come into your life, the wedding is set for an offseason Saturday, and
/// on the day you marry and the week's nights are the honeymoon's.
#[test]
fn engaged_then_married() {
    let mut w = seat("college");
    let d = spring(&w).on_or_after(Weekday::Sun);
    w.today = d;
    together(&mut w, d, 30);
    le::week(&mut w, d);
    let id = scene_of(&w, le::RING).expect("a moment to propose");
    let open = scene::open(&mut w, id).expect("opens");
    assert!(scene::options(&open).iter().any(|p| p.code == 880));
    scene::answer(&mut w, id, 880).unwrap();
    assert!(dating::seeing(&w).is_none(), "she's your partner now");
    assert_eq!(yp::status(&w), "Engaged");
    let p = yp::partner(&w).expect("engaged");
    assert!(p.engaged == Some(d) && p.married.is_none() && p.fit == Some(0.8));
    assert!(p.memory.iter().any(|m| m.saw == Saw::Proposed));
    assert_eq!(yp::people(&w).unwrap().elders.iter().filter(|e| !e.yours).count(), 2, "her parents");
    let wed = le::wedding(&w).expect("a wedding day");
    assert_eq!(wed.weekday(), Weekday::Sat);
    assert!((2..=7).contains(&wed.month()) || wed.month() == 1, "{wed:?}");
    assert!((240..=640).contains(&d.days_to(wed)), "{}", d.days_to(wed));
    // The day.
    w.today = wed;
    le::dawn(&mut w, wed);
    assert_eq!(yp::status(&w), "Married");
    let p = yp::spouse(&w).unwrap();
    assert!(p.married == Some(wed) && p.lives_in.is_some());
    assert!(you::lives_with(&w));
    assert_eq!(le::fixed_night(&w, wed.add(3)), Some(Night::Off), "the honeymoon");
    assert!(le::wedding(&w).is_none());
    assert!(yp::people(&w).unwrap().events.wanted.is_some(), "the children you two want");
}

/// A man you're with proposes; "not yet" twice when she raises it ends it.
#[test]
fn he_proposes_and_she_wont_wait_forever() {
    // A coach who is a woman, with a man.
    let mut w = seat("college");
    w.career.as_mut().unwrap().you.she = true;
    w.career.as_mut().unwrap().you.profile.spouse_she = Some(false);
    let d = spring(&w).on_or_after(Weekday::Sun);
    together(&mut w, d, 40);
    assert!(!dating::seeing(&w).unwrap().her.she, "a man");
    {
        let mut id = None;
        for k in 0..400 {
            let sun = d.add(7 * k);
            w.today = sun;
            le::week(&mut w, sun);
            if let Some(x) = scene_of(&w, le::PROPOSES) {
                id = Some(x);
                break;
            }
        }
        let id = id.expect("he proposes");
        scene::open(&mut w, id).unwrap();
        scene::answer(&mut w, id, 882).unwrap();
        assert_eq!(yp::status(&w), "Engaged");
    }
    // She raises it: not yet, twice.
    let mut w = seat("college");
    let d = spring(&w).on_or_after(Weekday::Sun);
    together(&mut w, d, 110);
    let mut asked = 0;
    for k in 0..600 {
        let sun = d.add(7 * k);
        w.today = sun;
        if let Some(s) = w.career.as_mut().unwrap().people.seeing.as_mut() {
            s.feel = 0.85;
        }
        le::week(&mut w, sun);
        if let Some(id) = scene_of(&w, le::RAISES) {
            scene::open(&mut w, id).unwrap();
            scene::answer(&mut w, id, 886).unwrap();
            asked += 1;
        } else if let Some(id) = scene_of(&w, le::RING) {
            scene::open(&mut w, id).unwrap();
            scene::answer(&mut w, id, 881).unwrap();
        }
        if dating::seeing(&w).is_none() {
            break;
        }
    }
    if dating::seeing(&w).is_some() {
        // Not every partner wants to marry (`WANTS_TO_MARRY`).
        assert_eq!(asked, 0);
        return;
    }
    assert_eq!(asked, 2);
    let last = dating::dated(&w).last().unwrap();
    assert!(last.why.contains("wasn't going to wait"), "{}", last.why);
}

/// A baby: known at six weeks, born near the due date, named by you; the
/// night at the hospital and two more at home.
#[test]
fn a_baby_comes_and_you_name_it() {
    let mut w = seat("college");
    married(&mut w);
    let d = spring(&w);
    // Trying: a pregnancy comes within a few years at her age.
    {
        let p = w.career.as_mut().unwrap().people.partner.as_mut().unwrap();
        p.born = Date::ymd(d.year() - 29, 5, 1);
    }
    events(&mut w).wanted = Some(3);
    events(&mut w).trying = Some(d.add(-1));
    let mut found = None;
    for k in 0..300 {
        let sun = d.add(7 * k).on_or_after(Weekday::Sun);
        w.today = sun;
        le::week(&mut w, sun);
        if let Some(x) = yp::people(&w).unwrap().events.expecting {
            found = Some(x);
            break;
        }
    }
    let x = found.expect("a baby on the way");
    assert!(le::expecting(&w).is_none(), "nobody knows yet");
    assert_eq!(x.conceived.days_to(x.due), le::GESTATION);
    let t = x.conceived.add(42);
    w.today = t;
    le::dawn(&mut w, t);
    assert!(le::expecting(&w).is_some(), "you know at six weeks");
    // Born today.
    let b = w.today.add(200);
    events(&mut w).expecting = Some(Expecting { birth: b, twins: false, ..x });
    let kids = yp::children(&w).len();
    w.today = b;
    le::dawn(&mut w, b);
    assert_eq!(yp::children(&w).len(), kids + 1);
    let baby = yp::children(&w).last().unwrap().clone();
    assert!(baby.born == b && baby.other == Other::Partner && baby.lives == Lives::Home);
    assert_eq!(le::fixed_night(&w, b.add(2)), Some(Night::Off));
    let id = scene_of(&w, le::NAME).expect("name the baby");
    let open = scene::open(&mut w, id).unwrap();
    let names: Vec<String> =
        scene::options(&open).iter().filter(|p| (887..=889).contains(&p.code)).map(|p| p.label.clone()).collect();
    assert!(names.len() >= 2 && names[0] == baby.first, "{names:?}");
    scene::answer(&mut w, id, 888).unwrap();
    assert_eq!(yp::children(&w).last().unwrap().first, names[1]);
    assert!(yp::spouse(&w).unwrap().memory.iter().any(|m| m.saw == Saw::Born));
    assert!(events(&mut w).trying.is_some(), "a third is wanted");
}

/// Your anniversary on a free night is a night out together; the job
/// taking it is one she remembers.
#[test]
fn an_anniversary_is_a_night_out() {
    let mut w = seat("college");
    married(&mut w);
    // A spring anniversary, away from games.
    let a = (0..30).map(|k| spring(&w).add(k)).find(|&x| you::free_night(&w, x)).expect("a free spring night");
    w.career.as_mut().unwrap().people.partner.as_mut().unwrap().married =
        Some(Date::ymd(a.year() - 7, a.month(), a.day()));
    assert_eq!(le::anniversary_on(&w, a), Some(7));
    assert!(le::anniversary_night(&w, a));
    w.today = a;
    w.played = 0;
    you::dawn(&mut w, a);
    you::night(&mut w, a);
    let n = w.career.as_ref().unwrap().life.nights.iter().find(|x| x.0 == a).map(|x| x.1);
    assert_eq!(n, Some(Night::Date));
    assert!(yp::spouse(&w).unwrap().memory.iter().any(|m| m.saw == Saw::Anniversary));
    // The job takes the next one: she remembers that too.
    let b = Date::ymd(a.year() + 1, a.month(), a.day());
    events(&mut w).nights.push((b, Night::Road));
    w.today = b;
    w.played = 0;
    you::dawn(&mut w, b);
    you::night(&mut w, b);
    assert!(yp::spouse(&w).unwrap().memory.iter().any(|m| m.saw == Saw::MissedAnniversary));
}

/// A hard stretch: ending it is a divorce (custody by the real shares, her
/// parents out of your life); counseling takes Tuesday evenings and ten
/// weeks on it mends or ends.
#[test]
fn a_hard_stretch_mends_or_ends() {
    // A strained home with a poor fit: a hard stretch comes.
    let strained = || {
        let mut w = seat("college");
        married(&mut w);
        let d = spring(&w).on_or_after(Weekday::Sun);
        {
            let c = w.career.as_mut().unwrap();
            c.life.set = true;
            c.life.home = 0.05;
            c.life.stress = 0.4;
            c.people.partner.as_mut().unwrap().fit = Some(0.1);
        }
        for k in 0..400 {
            let sun = d.add(7 * k);
            w.today = sun;
            le::week(&mut w, sun);
            if let Some(x) = scene_of(&w, le::ROUGH) {
                return (w, x);
            }
        }
        panic!("no hard stretch at a strained home");
    };
    // Counseling: Tuesday evenings, judged ten weeks on.
    let (mut v, id) = strained();
    scene::open(&mut v, id).unwrap();
    scene::answer(&mut v, id, 893).unwrap();
    let r: Rough = yp::people(&v).unwrap().events.rough.expect("the stretch runs");
    assert_eq!(r.answer, 1);
    let tue = v.today.add(1).on_or_after(Weekday::Tue);
    assert_eq!(le::fixed_night(&v, tue), Some(Night::Off), "counseling night");
    v.today = r.judge;
    le::week(&mut v, r.judge);
    assert!(yp::people(&v).unwrap().events.rough.is_none(), "judged");
    let st = yp::status(&v);
    assert!(st == "Married" || st == "Divorced", "{st}");
    // Ending it.
    let (mut w, id) = strained();
    let open = scene::open(&mut w, id).unwrap();
    assert!(scene::options(&open).iter().any(|p| p.code == 896));
    scene::answer(&mut w, id, 896).unwrap();
    assert_eq!(yp::status(&w), "Divorced");
    let p = yp::people(&w).unwrap();
    let f = p.formers.last().unwrap();
    assert!(f.how == Ended::Divorced && f.married.is_some());
    assert!(p.elders.iter().all(|e| e.yours), "her parents are out of your life");
    let k = &p.children[0];
    assert!(matches!(k.other, Other::Former(_)));
    assert!(!dating::looking(&w, w.today.add(30)), "nobody new for a while");
}

/// A parent's health fails: you can fly home (two nights on the road); the
/// funeral takes its nights and the loss weighs.
#[test]
fn a_parent_fails_and_dies() {
    let mut w = seat("college");
    let d = spring(&w);
    w.today = d;
    let k = yp::people(&w).unwrap().elders.iter().position(|e| e.yours && e.died.is_none()).expect("a parent alive");
    le::fails(&mut w, d, k);
    assert!(yp::people(&w).unwrap().elders[k].failing == Some(d));
    let id = scene_of(&w, le::SICK).expect("the call");
    scene::open(&mut w, id).unwrap();
    scene::answer(&mut w, id, 891).unwrap();
    let road = yp::people(&w).unwrap().events.nights.iter().filter(|x| x.1 == Night::Road).count();
    assert_eq!(road, 2, "two nights home");
    assert!(yp::people(&w).unwrap().elders[k].seen == Some(d));
    let stress = w.career.as_ref().unwrap().life.stress;
    let x = d.add(30);
    w.today = x;
    le::dies(&mut w, x, k);
    assert_eq!(yp::people(&w).unwrap().elders[k].died, Some(x));
    assert!(yp::people(&w).unwrap().events.nights.iter().any(|n| n.0 > x), "the funeral's nights");
    assert!(w.career.as_ref().unwrap().life.stress > stress, "the loss weighs");
}

/// Engaged, a move: she comes when she's free to, or it's off.
#[test]
fn engaged_on_a_move() {
    let mut came = 0;
    for t in 0..20 {
        let mut w = seat("college");
        let d = spring(&w).on_or_after(Weekday::Sun).add(7 * t);
        w.today = d;
        together(&mut w, d, 30);
        le::week(&mut w, d);
        let id = scene_of(&w, le::RING).unwrap();
        scene::open(&mut w, id).unwrap();
        scene::answer(&mut w, id, 880).unwrap();
        w.career.as_mut().unwrap().people.partner.as_mut().unwrap().work = None;
        le::moved(&mut w, d.add(20), Some(3));
        if yp::partner(&w).is_some() {
            came += 1;
            assert!(yp::partner(&w).unwrap().lives_in.is_some());
        } else {
            assert!(dating::dated(&w).last().unwrap().engaged);
        }
    }
    assert!(came >= 12, "{came}");
}
