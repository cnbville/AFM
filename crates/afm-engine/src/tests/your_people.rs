//! Coach life lane CL2 (`world/folk/your_people.rs`, `docs/design/coach-life.md`):
//! your people, stored on your seat and drawn once from your profile: your
//! partner, a partner from before, your children, your parents and your
//! partner's, an old teammate and a friend from home. The one store every
//! reader goes through. On the tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::folk::scene::{self, Kind};
use crate::world::folk::you;
use crate::world::folk::your_people::{self as yp, Ended, Kin, Lives, Other, People, Saw, Tie, Work};
use crate::world::front_office::market;

/// Your profile's family, then your people drawn again from it.
fn profile(w: &mut World, status: &str, spouse: &str, kids: &[(&str, i32)]) {
    let p = &mut w.career.as_mut().unwrap().you.profile;
    p.status = status.into();
    p.spouse = spouse.into();
    p.children = kids.iter().map(|(n, y)| (n.to_string(), *y)).collect();
    p.children_she.clear();
    yp::redraw(w);
}

fn people(w: &World) -> &People {
    yp::people(w).expect("your people are drawn")
}

/// The same profile on another career seed.
fn reseed(w: &mut World, seed: u32) {
    w.career.as_mut().unwrap().seed = seed;
    yp::redraw(w);
}

/// Your birthday as the draws read it: the one a load gives a career
/// without one (`old_careers_draw_their_people_when_they_load` holds them
/// together).
fn born(w: &World) -> Date {
    use crate::calendar::born::{UNKNOWN, birth_date};
    let c = w.career.as_ref().unwrap();
    let x = &w.coaches[c.coach];
    match () {
        _ if c.you.born != UNKNOWN => c.you.born,
        _ if x.born != UNKNOWN => x.born,
        _ => birth_date(crate::world::staff::coach_born_key(w.options.seed, x.id), x.age, w.year),
    }
}

/// Your people are drawn on your first day, once, from your profile, the
/// profile stays as you wrote it, the draw takes nothing from the world's
/// randomness and the same career draws the same people.
#[test]
fn your_people_are_drawn_once_from_your_profile() {
    let mut w = seat("college");
    assert!(yp::people(&w).is_some(), "drawn on your first day");
    let y = w.year;
    let today = w.today;
    let before = w.rng.clone().next();
    profile(&mut w, "Married", "Megan", &[("Jake", y - 12), ("Ashley", y - 9), ("Jordan", y - 4)]);
    assert_eq!(w.rng.clone().next(), before, "the world's own stream is untouched");
    assert_ne!(born(&w), crate::calendar::born::UNKNOWN);
    let p = people(&w).clone();
    let s = p.partner.as_ref().expect("your wife");
    assert_eq!((s.first.as_str(), s.she), ("Megan", true));
    let wed = s.married.expect("married");
    let engaged = s.engaged.expect("engaged first");
    assert!(s.met < engaged && engaged < wed && wed < today, "met, engaged, married, in that order");
    assert_eq!(wed.weekday(), Weekday::Sat, "a Saturday wedding");
    let gap = born(&w).year() - s.born.year();
    assert!((-16..=17).contains(&gap), "a real age gap: {gap}");
    assert!(s.makeup.temper >= 1.0 && s.makeup.temper <= 20.0);
    assert!([s.wants.time, s.wants.stay, s.wants.career].iter().all(|v| (0.0..=1.0).contains(v)));
    assert_eq!(s.friends.len(), 1, "her best friend from home");
    let kids: Vec<(&str, bool, Lives, Other, i32)> =
        p.children.iter().map(|k| (k.first.as_str(), k.she, k.lives, k.other, k.born.year())).collect();
    assert_eq!(
        kids,
        vec![
            ("Jake", false, Lives::Home, Other::Partner, y - 12),
            ("Ashley", true, Lives::Home, Other::Partner, y - 9),
            ("Jordan", false, Lives::Home, Other::Partner, y - 4),
        ]
    );
    assert!(p.children.iter().all(|k| k.born < today && k.last == "Coach"), "your surname, born before today");
    // Your two parents (unsaid reads as both) and hers.
    let kin: Vec<(Kin, bool)> = p.elders.iter().map(|e| (e.kin, e.yours)).collect();
    assert_eq!(kin, vec![(Kin::Mother, true), (Kin::Father, true), (Kin::Mother, false), (Kin::Father, false)]);
    assert!(p.elders.iter().filter(|e| e.yours).all(|e| e.born < born(&w)), "your parents are older than you");
    // An old teammate and a friend from home.
    assert_eq!(p.friends.iter().map(|f| f.tie).collect::<Vec<_>>(), vec![Tie::Teammate, Tie::Home]);
    assert!(p.friends.iter().all(|f| !f.first.is_empty() && !f.last.is_empty() && (0.2..=1.0).contains(&f.close)));
    // The one store answers; the profile is the setup page's record.
    assert_eq!(yp::status(&w), "Married");
    assert!(you::lives_with(&w));
    assert_eq!(w.career.as_ref().unwrap().you.profile.spouse, "Megan");
    // Drawn once: a changed profile doesn't draw again.
    w.career.as_mut().unwrap().you.profile.spouse = "Kate".into();
    yp::draw(&mut w);
    assert_eq!(people(&w), &p);
    // The same career draws the same people.
    w.career.as_mut().unwrap().you.profile.spouse = "Megan".into();
    yp::redraw(&mut w);
    assert_eq!(people(&w), &p);
}

/// A spouse you name or don't, he or she, and children read by their names
/// when the setup page didn't say son or daughter.
#[test]
fn a_spouse_you_name_or_dont_and_children_by_their_names() {
    let mut w = seat("college");
    let y = w.year;
    profile(&mut w, "Married", "", &[("madison", y - 6), ("Emma", y - 3), ("Taylor", y - 1)]);
    let s = yp::spouse(&w).expect("a married coach has a spouse");
    assert!(!s.first.is_empty(), "a name drawn for her");
    let she: Vec<bool> = yp::children(&w).iter().map(|k| k.she).collect();
    assert_eq!(she, vec![true, true, true], "girls' names");
    profile(&mut w, "Married", "Sam Rivera", &[("Jordan", y - 15), ("Jordan", y - 15)]);
    let s = yp::spouse(&w).unwrap();
    assert_eq!((s.first.as_str(), s.last.as_str()), ("Sam", "Rivera"), "the name you gave, kept whole");
    // Said on the setup page: a daughter named Jordan, and a husband.
    {
        let p = &mut w.career.as_mut().unwrap().you.profile;
        p.children_she = vec![Some(true)];
        p.spouse_she = Some(false);
    }
    yp::redraw(&mut w);
    let she: Vec<bool> = yp::children(&w).iter().map(|k| k.she).collect();
    assert_eq!(she, vec![true, false], "said first, read from the name after");
    assert!(!yp::spouse(&w).unwrap().she, "a husband");
    // A woman coach's spouse is a husband unless she says otherwise.
    w.career.as_mut().unwrap().you.she = true;
    w.career.as_mut().unwrap().you.profile.spouse_she = None;
    yp::redraw(&mut w);
    assert!(!yp::spouse(&w).unwrap().she);
}

/// Without a partner: a divorced father has his children home about one
/// time in seven, half the time three in ten, and on visits the rest
/// (Census 2017; Meyer, Cancian and Cook 2017), a mother the other way
/// round, a widower all the time; a single coach lives alone.
#[test]
fn custody_and_partners_before_follow_the_real_shares() {
    let mut w = seat("college");
    let y = w.year;
    let today = w.today;
    let n = 400u32;
    let mut father = [0u32; 3];
    let mut mother = [0u32; 3];
    for she in [false, true] {
        w.career.as_mut().unwrap().you.she = she;
        profile(&mut w, "Divorced", "", &[("Jake", y - 10)]);
        for seed in 0..n {
            reseed(&mut w, seed);
            assert_eq!(yp::status(&w), "Divorced");
            let p = people(&w);
            assert!(p.partner.is_none());
            let f = &p.formers[0];
            assert_eq!((f.how, f.she), (Ended::Divorced, !she));
            assert!(f.married.unwrap() < f.ended && f.ended < today, "married, then divorced, before today");
            assert!(f.ended.year() > y - 10, "after the child was born");
            let k = &p.children[0];
            assert_eq!(k.other, Other::Former(0));
            let i = match k.lives {
                Lives::Home => 0,
                Lives::Shared => 1,
                Lives::Away => 2,
            };
            if she {
                mother[i] += 1
            } else {
                father[i] += 1
            }
            assert_eq!(you::lives_with(&w), k.lives != Lives::Away);
        }
    }
    let share = |c: u32| c as f64 / n as f64;
    assert!((0.08..=0.21).contains(&share(father[0])), "a father's at home {:?}", father);
    assert!((0.23..=0.37).contains(&share(father[1])), "shared {:?}", father);
    assert!((0.48..=0.64).contains(&share(father[2])), "with their mother {:?}", father);
    assert!((0.48..=0.64).contains(&share(mother[0])), "a mother's at home {:?}", mother);
    // A widower: his children are home.
    w.career.as_mut().unwrap().you.she = false;
    profile(&mut w, "Widowed", "", &[("Jake", y - 10), ("Emma", y - 7)]);
    assert_eq!(yp::status(&w), "Widowed");
    assert_eq!(people(&w).formers[0].how, Ended::Died);
    assert!(yp::children(&w).iter().all(|k| k.lives == Lives::Home));
    // Single with a child: the child's mother, never married.
    profile(&mut w, "Single", "", &[("Jake", y - 4)]);
    let f = &people(&w).formers[0];
    assert_eq!((f.how, f.married), (Ended::Parted, None));
    assert_eq!(yp::status(&w), "Single");
    // Single: nobody at home.
    profile(&mut w, "Single", "", &[]);
    assert!(people(&w).partner.is_none() && people(&w).formers.is_empty());
    assert!(!you::lives_with(&w));
    // A child past 18 has left home.
    profile(&mut w, "Widowed", "", &[("Jake", y - 20)]);
    assert!(!you::lives_with(&w));
}

/// Spouses' ages and parents alive at the real rates: a husband two years
/// older on average, half the couples two years apart or less, four in ten
/// with the husband three or more years older and one in ten the wife (Pew
/// 2024); a 45-year-old's mother alive about four times in five and his
/// father about two times in three (SSA's period life table).
#[test]
fn ages_and_parents_follow_the_real_curves() {
    let mut w = seat("college");
    profile(&mut w, "Married", "Megan", &[]);
    let me = born(&w);
    let n = 400u32;
    let (mut sum, mut near, mut older, mut younger, mut mom, mut dad) = (0.0, 0, 0, 0, 0, 0);
    for seed in 0..n {
        reseed(&mut w, seed);
        let p = people(&w);
        let s = p.partner.as_ref().unwrap();
        let g = ((s.born.0 - me.0) as f64 / 365.25).round();
        sum += g;
        match g {
            g if g.abs() <= 2.0 => near += 1,
            g if g >= 3.0 => older += 1,
            _ => younger += 1,
        }
        for e in p.elders.iter().filter(|e| e.yours && e.died.is_none()) {
            match e.kin {
                Kin::Mother => mom += 1,
                Kin::Father => dad += 1,
                _ => {}
            }
        }
        assert!(p.elders.iter().all(|e| e.died.is_none_or(|d| d < w.today)), "nobody dies in the future");
    }
    let share = |c: u32| c as f64 / n as f64;
    let mean = sum / n as f64;
    assert!((1.6..=2.8).contains(&mean), "husband older by {mean:.2} on average (real 2.2)");
    assert!((0.44..=0.58).contains(&share(near)), "two years apart or less {near}");
    assert!((0.33..=0.47).contains(&share(older)), "husband 3+ older {older}");
    assert!((0.06..=0.15).contains(&share(younger)), "wife 3+ older {younger}");
    assert!((0.70..=0.92).contains(&share(mom)), "mother alive {mom}");
    assert!((0.52..=0.80).contains(&share(dad)), "father alive {dad}");
}

/// Your partner remembers what you do: the hospital, your answer to your
/// doctor, a move for a job, a family night; the newest forty, one of a
/// kind a day.
#[test]
fn your_partner_remembers_what_you_do() {
    let mut w = seat("college");
    profile(&mut w, "Married", "Megan", &[]);
    let d = Date::ymd(w.year, 3, 10).on_or_after(Weekday::Mon);
    w.today = d;
    you::night(&mut w, d.add(-1));
    w.today = d;
    you::episode(&mut w, d, 2);
    let sid = w.folk.scenes.iter().find(|s| s.kind == Kind::Family && s.a == you::PUSH).expect("the warning").id;
    scene::open(&mut w, sid).unwrap();
    scene::answer(&mut w, sid, 853).unwrap();
    let saw = |w: &World| yp::partner(w).unwrap().memory.iter().map(|m| m.saw).collect::<Vec<_>>();
    assert_eq!(saw(&w), vec![Saw::Hospital, Saw::PushedOn]);
    // A job in another state moves the family, and she remembers it.
    let here = w.career.as_ref().unwrap().family.state;
    let q = (0..w.programs.len()).find(|&q| Some(w.programs[q].state) != here).expect("a program elsewhere");
    market::hired(&mut w, Employer::College(q), Role::HeadCoach);
    assert_eq!(saw(&w).last(), Some(&Saw::Moved(w.programs[q].state)));
    // One of a kind a day; the newest forty.
    let day = w.today;
    yp::remember(&mut w, day, Saw::CameHome);
    yp::remember(&mut w, day, Saw::CameHome);
    assert_eq!(saw(&w).iter().filter(|s| **s == Saw::CameHome).count(), 1);
    for k in 1..=60 {
        yp::remember(&mut w, day.add(k), Saw::StayedLate);
    }
    let m = &yp::partner(&w).unwrap().memory;
    assert_eq!(m.len(), yp::MEMORY_KEEP);
    assert_eq!(m.last().map(|x| x.date), Some(day.add(60)), "the newest kept");
    // A single coach has nobody to remember it.
    profile(&mut w, "Single", "", &[]);
    yp::remember(&mut w, day, Saw::Away);
    assert!(yp::partner(&w).is_none());
}

/// An offer's family words read your people: a child who lives with his
/// mother stays there, farther from you; a spouse whose work doesn't move
/// would start over.
#[test]
fn an_offer_reads_your_people() {
    let mut w = seat("college");
    let y = w.year;
    let here = w.career.as_ref().unwrap().family.state;
    let q = (0..w.programs.len()).find(|&q| Some(w.programs[q].state) != here).unwrap();
    profile(&mut w, "Married", "Megan", &[("Jake", y - 16)]);
    w.career.as_mut().unwrap().people.partner.as_mut().unwrap().work = Some(Work::Lawyer);
    let words = market::family_words(&w, Employer::College(q));
    assert!(words.contains("Jake is a junior in high school"), "{words}");
    assert!(words.contains("Megan would be starting over: she is a lawyer here"), "{words}");
    w.career.as_mut().unwrap().people.partner.as_mut().unwrap().work = Some(Work::Nurse);
    assert!(!market::family_words(&w, Employer::College(q)).contains("starting over"), "nursing moves");
    profile(&mut w, "Divorced", "", &[("Jake", y - 16)]);
    {
        let p = &mut w.career.as_mut().unwrap().people;
        p.children[0].lives = Lives::Away;
        p.formers[0].she = true;
    }
    let words = market::family_words(&w, Employer::College(q));
    assert!(words.contains("Jake lives with his mother: a move puts you farther from him"), "{words}");
    assert!(!words.contains("junior"), "{words}");
}

/// A career saved before this lane draws its people when it loads, as they
/// were on the career's first day, and the store round trips.
#[test]
fn old_careers_draw_their_people_when_they_load() {
    let mut w = seat("college");
    let y = w.year;
    profile(&mut w, "Married", "Megan", &[("Jake", y - 12)]);
    let fresh = people(&w).clone();
    w.career.as_mut().unwrap().people = People::default();
    assert!(yp::people(&w).is_none() && !you::lives_with(&w));
    let before = born(&w);
    w.after_load();
    assert_eq!(w.career.as_ref().unwrap().you.born, before, "the birthday the draw read is the one the load gives");
    assert_eq!(people(&w), &fresh);
    let empty: People = serde_json::from_str("{}").unwrap();
    assert!(!empty.drawn);
    // The save's own format (MessagePack with names) keeps every number.
    let back: People = crate::save::from_bytes(&rmp_serde::to_vec_named(&fresh).unwrap()).unwrap();
    assert_eq!(back, fresh);
}
