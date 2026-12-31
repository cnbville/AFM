//! High school summer school: each state's own three weeks, the class he
//! failed first, a credit for the boys who go, eligibility where the state
//! counts it, a recruit's word, and a signee who needs one more course.

use super::super::{school, summers};
use super::*;
use crate::calendar::{YearDates, anchors, data};
use crate::world::data::Division;
use crate::world::{Signed, hs_year, recruiting};
use summers::What;

/// Your high school moved to a state, in the spring before a summer.
fn spring(code: &str) -> (World, usize) {
    let mut w = seat("hs");
    let Some(Team::High(h)) = Team::seat(&w) else { panic!("a high school seat") };
    w.high_schools[h].state = w.states.iter().position(|s| s.code == code).expect(code);
    w.today = Date::ymd(w.year, 5, 11);
    (w, h)
}

/// `n` boys at high school `h` who graduate `years` springs after this one,
/// at a GPA.
fn boys(w: &mut World, h: usize, n: usize, years: i32, gpa: f64) -> Vec<usize> {
    let (before, year) = (w.people.len(), w.year + years);
    while w.people.len() < before + n {
        w.add_class_aged(15);
    }
    let new: Vec<usize> = (before..before + n).collect();
    for &i in &new {
        let old = w.people[i].hs;
        w.high_schools[old].roster.retain(|&x| x != i);
        let q = &mut w.people[i];
        q.stage = Stage::HighSchool;
        (q.hs, q.class_of, q.bg.gpa, q.mood) = (h, year, gpa, 0.0);
        (q.cal.hs_going, q.cal.going) = (school::School::default(), None);
        q.last_role = Some(PlayingTime::Backup);
        w.high_schools[h].roster.push(i);
    }
    new
}

fn sworn(w: &mut World, who: &[usize], how: Effort) {
    for &i in who {
        let id = w.people[i].player.id;
        word::give(w, id, word::On::Summer, how).expect("his word");
    }
}

/// Every Monday of June and July (Georgia's and Texas's schools are out),
/// the sheet first as the game does it.
fn summer(w: &mut World, until: Date) {
    let mut d = Date::ymd(w.year, 6, 1).on_or_after(Weekday::Mon);
    while d <= until {
        w.today = d;
        word::monday(w, d);
        week(w, d);
        d = d.add(7);
    }
}

fn his(w: &World, i: usize) -> &[summers::Course] {
    summers::courses(w, w.people[i].player.id, w.year)
}

/// Both sessions fit between the last day of school and the first, in every
/// state, and the first ends before a college's fall camp.
#[test]
fn every_state_has_its_summer_school() {
    let (mut w, h) = spring("TX");
    let i = boys(&mut w, h, 1, 2, 2.9)[0];
    for y in 2024..2034 {
        for (code, _) in data::HS_YEAR_END {
            w.high_schools[h].state = w.states.iter().position(|s| s.code == code).unwrap();
            let p = &w.people[i];
            let (one, two) = (summers::session(&w, p, y, 0), summers::session(&w, p, y, 1));
            let (end, start) = (anchors::hs_year_end(Some(code), y), anchors::hs_year_start(Some(code), y));
            assert!(end.days_to(one.0) >= 5 && one.1 < two.0 && two.1 < start, "{code} {y}");
            assert!(one.1 < Date::ymd(y, 7, 31), "{code} {y}: {:?}", one.1);
            assert_eq!((one.0.weekday(), one.1.weekday()), (Weekday::Mon, Weekday::Fri));
        }
    }
}

/// The gap of 2026-12-31: a high schooler's yes ran nothing. He takes the
/// class he failed, goes or skips by who he is, and a credit moves his GPA by
/// one class among all he has done.
#[test]
fn a_boy_makes_up_the_class_he_failed() {
    let (mut w, h) = spring("GA");
    let team = boys(&mut w, h, 600, 1, 1.9);
    let mut passed = Vec::new();
    for (x, how) in [(15.0, Effort::Owns), (10.0, Effort::Does), (5.0, Effort::Motions)] {
        makeup_of(&mut w, &team, x);
        w.training.words.clear();
        w.folk.school_summers.clear();
        for &i in &team {
            (w.people[i].bg.gpa, w.people[i].cal.going) = (1.9, None);
        }
        w.today = Date::ymd(w.year, 5, 11);
        sworn(&mut w, &team, how);
        let until = Date::ymd(w.year, 7, 27);
        summer(&mut w, until);
        let all: Vec<summers::Course> = team.iter().flat_map(|&i| his(&w, i).to_vec()).collect();
        let failed: Vec<_> = all.iter().filter(|c| matches!(c.what, What::Failed(_))).collect();
        let sat: Vec<_> = failed.iter().filter(|c| c.missed <= summers::MAY_MISS).collect();
        let got = |v: usize, of: usize| v as f64 / of.max(1) as f64;
        let of_all = got(failed.iter().filter(|c| c.passed()).count(), failed.len());
        let of_sat = got(sat.iter().filter(|c| c.passed()).count(), sat.len());
        let lift = mean(&team.iter().map(|&i| w.people[i].bg.gpa - 1.9).collect::<Vec<_>>());
        let ended = |e: word::End| w.training.words.iter().filter(|x| x.end.is_some_and(|y| y.0 == e)).count();
        println!(
            "work ethic {x}: {} classes of 1200, {} he had failed, {:.0}% passed ({:.0}% of those there), GPA {lift:+.3}, words {} {} {}",
            all.len(),
            failed.len(),
            100.0 * of_all,
            100.0 * of_sat,
            ended(word::End::Kept),
            ended(word::End::Partly),
            ended(word::End::Broken),
        );
        assert!(w.training.words.iter().all(|x| x.end.is_some()), "over with the marks in");
        assert!((0.0..0.12).contains(&lift), "{lift}");
        assert!((0.65..0.95).contains(&of_sat), "{of_sat}");
        for &i in &team {
            assert!(w.people[i].bg.gpa >= 1.9 - 1e-9 || his(&w, i).iter().any(|c| c.what == What::New));
            assert!(his(&w, i).iter().all(|c| c.mark.is_some()));
        }
        passed.push(all.iter().filter(|c| c.passed()).count());
    }
    assert!(passed[0] > passed[1] && passed[1] > passed[2] && passed[2] > 50, "{passed:?}");
}

/// A good student has nothing to make up: a low mark to raise or a class
/// early. Nobody goes without his word, and every mark is told.
#[test]
fn what_he_takes_is_what_he_needs() {
    let (mut w, h) = spring("GA");
    let good = boys(&mut w, h, 200, 2, 3.7);
    let none = boys(&mut w, h, 50, 2, 1.9);
    let y = w.year;
    let new = good.iter().filter(|&&i| summers::pick(&w, i, y).0 == What::New).count();
    assert!(new > 100, "{new} of 200 A students have no low mark");
    sworn(&mut w, &good[..40], Effort::Owns);
    let id = w.people[good[0]].player.id;
    let said = word::to_you(&w, id);
    assert!(said[0].1.contains("his first day is"), "{said:?}");
    summer(&mut w, Date::ymd(y, 7, 27));
    assert!(none.iter().chain(&good[40..]).all(|&i| his(&w, i).is_empty() && w.people[i].cal.going.is_none()));
    let i = *good[..40].iter().find(|&&i| his(&w, i).iter().any(|c| c.passed())).unwrap();
    let sheet = grades::sheet(&w, &w.people[i]);
    let line = sheet.iter().find(|l| l.what == "Summer school").expect("on his School tab");
    println!("{}", line.words);
    assert!(line.words.contains("passed"), "{}", line.words);
    let id = w.people[i].player.id;
    let told = w.training.words.iter().find(|x| x.id == id).unwrap();
    assert!(told.end.is_some());
    // The spring behind him still reads as his last semester, and in the
    // fall his record is the fall's.
    week(&mut w, Date::ymd(y, 9, 13).on_or_before(Weekday::Mon));
    assert_eq!(of(&w.people[i]).unwrap().kind, TermKind::Fall);
}

/// His state's August check: the boys it would sit take the class they
/// failed, and a pass clears them where the state counts summer school.
#[test]
fn a_credit_clears_him_for_the_fall_where_the_state_counts_it() {
    let (mut w, h) = spring("GA");
    let team = boys(&mut w, h, 400, 2, 1.9);
    let y = w.year;
    let out: Vec<usize> = team.iter().copied().filter(|&i| hs_year::failed_spring(&w, i, y) > 0).collect();
    assert!((20..120).contains(&out.len()), "{} of 400 at a 1.9 fail the check", out.len());
    assert!(out.iter().all(|&i| matches!(summers::pick(&w, i, y).0, What::Failed(k) if k >= 4)), "last spring's");
    makeup_of(&mut w, &out, 14.0);
    sworn(&mut w, &out, Effort::Owns);
    summer(&mut w, Date::ymd(y, 7, 27));
    let clear = |w: &World| {
        let left = |i: usize| hs_year::failed_spring(w, i, y) > 0;
        (out.iter().filter(|&&i| !left(i) || summers::cleared(w, i)).count(), out.iter().filter(|&&i| !left(i)).count())
    };
    let (n, _) = clear(&w);
    println!("{n} of {} boys who failed the spring are clear after summer school", out.len());
    assert!(n * 2 > out.len() && n < out.len());
    w.high_schools[h].state = w.states.iter().position(|s| s.code == "IA").unwrap();
    let (n, better) = clear(&w);
    println!("{n} in Iowa, {better} on their better average alone");
    assert!(n == better && n * 2 < out.len(), "Iowa doesn't count summer school");
}

/// Your college's recruit gives his word too: his counselor keeps the sheet,
/// and it is gone when he signs elsewhere.
#[test]
fn a_recruits_word_on_summer_school_is_kept() {
    let mut w = seat("college");
    let j = mine(&w);
    let h = w.high_schools.iter().position(|s| w.states[s.state].code == "TX").unwrap();
    let y = w.year;
    w.today = Date::ymd(y, 5, 11);
    let team = boys(&mut w, h, 40, 1, 2.1);
    let (kid, other) = (w.people[team[0]].player.id, w.people[team[1]].player.id);
    let said = word::give(&mut w, kid, word::On::Summer, Effort::Owns).expect("a recruit's word");
    println!("{said}");
    assert!(said.contains("His counselor tells your staff") && said.contains("2 classes"), "{said}");
    assert!(word::give(&mut w, kid, word::On::Class, Effort::Owns).is_none(), "class is his school's business");
    sworn(&mut w, &team[1..], Effort::Owns);
    let signed = |program: usize, w: &World| Signed {
        program,
        walk_on: false,
        date: w.today,
        early_enrollee: false,
        flipped: false,
        committed: None,
    };
    let rival = (0..w.programs.len()).find(|&k| k != j).unwrap();
    w.people[team[1]].cal.signed = Some(signed(rival, &w));
    summer(&mut w, Date::ymd(y, 7, 27));
    assert!(!w.training.words.iter().any(|x| x.id == other), "he is another school's now");
    let went = team.iter().filter(|&&i| his(&w, i).iter().any(|c| c.passed())).count();
    assert!(went > 20, "{went}");
    assert!(w.training.words.iter().all(|x| x.end.is_some()));
}

/// A signee a core course short stays home for his state's summer school and
/// comes when it is over, if he passed it; one with nothing missing comes on
/// the usual day. The same for every school's.
#[test]
fn a_signee_takes_his_last_core_course_before_he_enrolls() {
    let mut w = seat("college");
    let j = mine(&w);
    let h = w.high_schools.iter().position(|s| w.states[s.state].code == "TX").unwrap();
    let y = w.year;
    let monday = YearDates::new(y).summer_enrollment;
    let team = boys(&mut w, h, 400, 0, 2.45);
    let rival = (0..w.programs.len()).find(|&k| k != j && w.programs[k].division == Division::FBS).unwrap();
    w.programs[j].division = Division::FBS;
    for (n, &i) in team.iter().enumerate() {
        w.people[i].cal.test_score = None;
        w.people[i].cal.signed = Some(Signed {
            program: if n % 2 == 0 { j } else { rival },
            walk_on: false,
            date: monday,
            early_enrollee: false,
            flipped: false,
            committed: None,
        });
    }
    w.today = Date::ymd(y, 5, 11);
    let word_id = w.people[team[0]].player.id;
    let said = word::give(&mut w, word_id, word::On::Summer, Effort::Owns).unwrap();
    assert!(said.contains("1 class") && said.contains("one core course"), "{said}");
    let mut d = w.today;
    let (mut first, mut later) = (0, 0);
    let mut took: Vec<usize> = Vec::new();
    while d <= Date::ymd(y, 7, 31) {
        w.today = d;
        if d.weekday() == Weekday::Mon {
            word::monday(&mut w, d);
            week(&mut w, d);
            took.extend(team.iter().filter(|&&i| !his(&w, i).is_empty() && !took.contains(&i)).collect::<Vec<_>>());
        }
        if d == monday {
            first = recruiting::enroll(&mut w, false);
            let held: Vec<usize> = team.iter().copied().filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
            println!("{first} enroll on {d:?}, {} go to summer school first", held.len());
            assert!((10..200).contains(&held.len()));
            for &i in &held {
                let p = &w.people[i];
                assert!(summers::waiting(&w, p) && !w.high_schools[h].roster.contains(&i));
                let day = hs_year::arrival_day(&w, p, monday);
                assert!(day > monday && day < Date::ymd(y, 7, 15), "{day:?}");
            }
        } else if summers::back_on(&w, d) && d > monday {
            later += recruiting::enroll(&mut w, false);
        }
        d = d.add(1);
    }
    let there = took.iter().filter(|&&i| w.people[i].stage == Stage::College).count();
    println!("{later} came after it; {} took a course, {there} of them in college now", took.len());
    assert!(later > 5 && first > later && took.len() as u32 > later / 2);
    assert!(team.iter().all(|&i| w.people[i].stage != Stage::HighSchool), "everyone is somewhere");
    assert!(w.people.iter().all(|p| p.cal.signed.is_none() || p.stage != Stage::HighSchool));
    assert!(took.iter().all(|&i| w.people[i].cal.going.is_none()), "no college hours from it");
    assert!(w.training.words.iter().all(|x| x.end.is_some()));
}

/// It saves with the world, an older save opens with none, and a boy who
/// left high school is dropped.
#[test]
fn it_saves_and_goes_with_him() {
    let (mut w, h) = spring("GA");
    let i = boys(&mut w, h, 1, 2, 1.9)[0];
    let id = w.people[i].player.id;
    makeup_of(&mut w, &[i], 20.0);
    sworn(&mut w, &[i], Effort::Owns);
    let y = w.year;
    summer(&mut w, Date::ymd(y, 7, 27));
    assert!(!his(&w, i).is_empty());
    let bytes = rmp_serde::to_vec_named(&w.folk).unwrap();
    let back: crate::world::folk::Folk = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.school_summers, w.folk.school_summers);
    let mut v = serde_json::to_value(&w.training.words[0]).unwrap();
    assert!(v.as_object_mut().unwrap().remove("from").is_some());
    let _: word::Word = serde_json::from_value(v).unwrap();
    w.people[i].stage = Stage::PrepSchool;
    week(&mut w, Date::ymd(y, 8, 3).on_or_after(Weekday::Mon));
    assert!(!w.folk.school_summers.contains_key(&id));
}

/// Whether a recruit says yes when you ask him: the lower his grades, the
/// more it's for himself; a good student mostly keeps his summer.
#[test]
fn a_recruit_who_needs_it_says_yes() {
    use crate::world::folk::persona::Them;
    use crate::world::folk::persona::asks::Asks;
    use crate::world::folk::persona::terms::Request;
    use crate::world::folk::persona::wants::{Acting, Willing};
    let mut w = seat("college");
    let h = w.high_schools.iter().position(|s| w.states[s.state].code == "TX").unwrap();
    let team = boys(&mut w, h, 400, 1, 2.0);
    let ask = Request::OwnWork("go to summer school".into());
    let mut yes = Vec::new();
    for gpa in [2.0, 2.5, 3.6] {
        for &i in &team {
            w.people[i].bg.gpa = gpa;
        }
        let says = |&&i: &&usize| Asks.willing(&w, Them::Player(w.people[i].player.id), &ask) == Willing::Yes;
        yes.push(team.iter().filter(says).count() as f64 / team.len() as f64);
    }
    println!("yes to summer school at a 2.0, 2.5 and 3.6: {yes:.2?}");
    assert!(yes[0] > yes[1] && yes[1] > yes[2] && yes[0] > 0.8 && yes[2] < 0.6, "{yes:?}");
}

/// A boy who lost credit for missing class takes that class in the summer
/// and has the credit back when he passes it.
#[test]
fn he_wins_back_the_credit_he_lost() {
    use school::credit::{self, Credit};
    let (mut w, h) = spring("GA");
    let y = w.year;
    let team = boys(&mut w, h, 100, 2, 2.9);
    for &i in &team {
        w.folk.school_credit.insert(w.people[i].player.id, Credit::owing(1, 0));
    }
    let clear: Vec<usize> = team.iter().copied().filter(|&i| hs_year::failed_spring(&w, i, y) == 0).collect();
    assert!(clear.iter().all(|&i| summers::pick(&w, i, y).0 == What::Lost));
    sworn(&mut w, &clear, Effort::Owns);
    // The first session's marks are in, and July's classes not yet.
    summer(&mut w, Date::ymd(y, 7, 10));
    let owes = |i: usize| credit::owed(&w, w.people[i].player.id).is_some();
    let took = |i: usize| his(&w, i).iter().find(|c| c.what == What::Lost && c.mark.is_some());
    let (won, not): (Vec<usize>, Vec<usize>) = clear.iter().partition(|&&i| took(i).is_some_and(|c| c.passed()));
    println!("{} of {} won it back in summer school", won.len(), clear.len());
    assert!(won.len() > 50 && won.iter().all(|&i| !owes(i)) && not.iter().all(|&i| owes(i)));
    assert!(won.iter().all(|&i| w.people[i].bg.gpa == 2.9 || his(&w, i).len() > 1), "no second grade for it");
}
