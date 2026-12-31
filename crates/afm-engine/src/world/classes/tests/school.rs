//! High schoolers keep the same record: they skip as real ones do, it costs
//! a semester's grades once, a report card, a grade check and a final
//! transcript read it, and the same coach's word moves it.

use super::super::school;
use super::*;
use crate::calendar::anchors;
use crate::world::data::Division;
use crate::world::folk::rules;
use crate::world::hs_year;
use crate::world::recruiting::Eligibility;

/// Your high school, in Texas, on the first Monday of a school year.
pub(super) fn fall() -> (World, usize, Date) {
    let mut w = seat("hs");
    let Some(Team::High(h)) = Team::seat(&w) else { panic!("a high school seat") };
    let first = anchors::hs_year_start(school::code(&w, h), w.year);
    w.today = first;
    (w, h, first.on_or_before(Weekday::Mon))
}

/// `n` new boys at high school `h` who graduate `years` years from now, at a 2.9.
pub(super) fn boys(w: &mut World, h: usize, n: usize, years: i32) -> Vec<usize> {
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
        (q.hs, q.class_of) = (h, year);
        (q.bg.gpa, q.mood) = (2.9, 0.0);
        q.last_role = Some(PlayingTime::Backup);
        w.high_schools[h].roster.push(i);
    }
    new
}

/// Every Monday from `from` until `until`.
pub(super) fn weeks(w: &mut World, from: Date, until: Date) {
    let mut d = from;
    while d < until {
        week(w, d);
        d = d.add(7);
    }
}

/// 16% of tenth graders and 35% of twelfth graders skipped a whole day in
/// 30, and half the days on the record are part ones; the year's grades are
/// where they were for the boys as a whole, and lower for those who skip.
/// (Your own rule here is a little firmer than most high schools'.)
#[test]
fn boys_skip_as_real_ones_do_and_pay_once() {
    let (mut w, h, monday) = fall();
    let (last, spring) = (Date::ymd(w.year, 12, 19), Date::ymd(w.year + 1, 1, 8).on_or_after(Weekday::Mon));
    let mut rates = Vec::new();
    for grade in 0..4 {
        let team = boys(&mut w, h, 1500, 4 - grade);
        let was: Vec<f64> = team.iter().map(|&i| w.people[i].bg.gpa).collect();
        weeks(&mut w, monday, last);
        let rec: Vec<Going> = team.iter().map(|&i| of(&w.people[i]).expect("a record")).collect();
        let days = f64::from(rec[0].days);
        assert!((80.0..95.0).contains(&days), "{days} days of class in the fall");
        let share: Vec<f64> = rec.iter().map(Going::share).collect();
        let month = mean(&share.iter().map(|x| 1.0 - (1.0 - 0.5 * x).same_powf(21.0)).collect::<Vec<_>>());
        // The semester goes on his transcript when the next begins.
        week(&mut w, spring);
        let off: Vec<f64> = team.iter().zip(&was).map(|(&i, a)| w.people[i].bg.gpa - a).collect();
        let (mx, my) = (mean(&share), mean(&off));
        let cov = share.iter().zip(&off).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / off.len() as f64;
        println!(
            "grade {}: {:.1}% of days skipped, {:.0}% a whole day in 30; the semester moves a GPA {my:+.3}, spread {:.3}",
            9 + grade,
            100.0 * mx,
            100.0 * month,
            spread(&off)
        );
        assert!(my.abs() < 0.01, "no charge for what is usual: {my}");
        assert!(spread(&off) < 0.05, "inside a year's drift");
        assert!(cov / spread(&share) / spread(&off) < -0.7);
        rates.push((mx, month));
        team.iter().for_each(|&i| w.people[i].stage = Stage::PrepSchool);
        w.high_schools[h].roster.retain(|x| !team.contains(x));
    }
    assert!(rates.windows(2).all(|x| x[0].0 < x[1].0), "{rates:?}");
    assert!((0.12..0.25).contains(&rates[1].1) && (0.25..0.45).contains(&rates[3].1), "{rates:?}");
}

/// Ten days skipped take about 0.14 of a grade point off the semester, one
/// semester among those he has done; the report card says it at once.
#[test]
fn a_skipped_class_costs_a_semester() {
    let (mut w, h, monday) = fall();
    let (last, spring) = (Date::ymd(w.year, 12, 19), Date::ymd(w.year + 1, 1, 8).on_or_after(Weekday::Mon));
    for (grade, done) in [(0, 1.0), (3, 7.0)] {
        let i = boys(&mut w, h, 1, 4 - grade)[0];
        weeks(&mut w, monday, last);
        w.people[i].cal.hs_going.set_over(10.0);
        let was = w.people[i].bg.gpa;
        let card = was - school::report_card(&w.people[i], false);
        week(&mut w, spring);
        let p = &w.people[i];
        let took = was - p.bg.gpa;
        assert!((0.11..0.17).contains(&card), "{card}");
        assert!((took - card / done).abs() < 1e-9, "{took} of {card} after {done}");
        assert!((p.bg.gpa - school::report_card(p, true) - card).abs() < 0.006, "last semester's card");
        // The new semester starts clean.
        assert!(of(p).is_some_and(|g| g.kind == TermKind::Spring && g.days <= 5));
    }
}

/// A senior's last semester stays open through the summer, and the class he
/// skipped is on his final transcript.
#[test]
fn a_seniors_last_spring_counts() {
    let (mut w, h, _) = fall();
    let year = w.year + 1;
    let team = boys(&mut w, h, 600, 1);
    weeks(&mut w, Date::ymd(year, 1, 8).on_or_after(Weekday::Mon), Date::ymd(year, 7, 20));
    let mut short = |over: f32| {
        for &i in &team {
            w.people[i].bg.gpa = 2.36;
            w.people[i].cal.hs_going.set_over(over);
        }
        let tier = |i: usize| crate::world::qualify::certify(&w.people[i], Division::FBS, 0.5, 0, year, 9).tier;
        team.iter().filter(|&&i| tier(i) != Eligibility::Qualifier).count() as f64 / team.len() as f64
    };
    let (there, cut) = (short(0.0), short(25.0));
    println!(
        "2.36 seniors who fall short of qualifying: {:.1}% there, {:.1}% after 25 days cut",
        100.0 * there,
        100.0 * cut
    );
    assert!(cut > there + 0.03, "{there} {cut}");
}

/// The state's check reads the class he skipped, on the day it comes: the
/// same boys on the same luck, with and without.
#[test]
fn a_grade_check_reads_the_class_he_skipped() {
    let (mut w, h, monday) = fall();
    let s = w.high_schools[h].state;
    w.high_schools[h].roster.clear();
    let team = boys(&mut w, h, 1000, 2);
    team.iter().for_each(|&i| w.people[i].bg.gpa = 2.5);
    weeks(&mut w, monday, monday.add(42));
    let mut out = |over: f32| {
        w.hs_season = Some(hs_year::new_season(&w));
        for &i in &team {
            w.people[i].cal.hs_going.set_over(over);
            w.people[i].cal.hs_grade_out = 0;
        }
        for k in 0..12 {
            hs_year::grade_check(&mut w, s, k);
        }
        let n: u32 = team.iter().map(|&i| w.people[i].cal.hs_grade_out).sum();
        let who = team.iter().filter(|&&i| w.people[i].cal.hs_grade_out > 0).count();
        // Failing a check sits him its three weeks, nothing before it.
        let masks = &w.hs_season.as_ref().unwrap().grade_weeks;
        assert!(masks.values().all(|m| m & 0b1111 == 0 && m.count_ones() >= 2), "{masks:?}");
        (who, n)
    };
    let (there, cut) = (out(0.0), out(8.0));
    println!("1000 boys at a 2.5: {there:?} out and games missed, {cut:?} after 8 days cut");
    assert!(there.0 > 20 && cut.0 > there.0 * 2, "{there:?} {cut:?}");
}

/// Your class rule and a talk get a boy back to class as they do a college
/// man, and a boy who listens more.
#[test]
fn a_high_school_coachs_word_counts() {
    let (mut w, h, monday) = fall();
    let team = boys(&mut w, h, 1500, 1);
    let me = heed::ruler(&w).expect("you");
    let end = Date::ymd(w.year, 12, 19);
    let skips = |w: &mut World, strict: u8, talk: bool| {
        w.folk.rules.set_rule(RuleKind::Class, strict);
        for &i in &team {
            w.people[i].cal.hs_going = school::School::default();
        }
        w.folk.school_told.clear();
        for k in 0..team.len() * usize::from(talk) {
            w.today = monday;
            heed::told(w, w.people[team[k]].player.id, 0, me);
        }
        weeks(w, monday, end);
        mean(&team.iter().map(|&i| of(&w.people[i]).unwrap().share()).collect::<Vec<_>>())
    };
    let by: Vec<f64> = (0..4).map(|s| skips(&mut w, s, false)).collect();
    let talked = skips(&mut w, 2, true);
    println!("seniors skip, rule off to strict: {by:.4?}; under a firm rule after a talk {talked:.4}");
    assert!(by.windows(2).all(|x| x[1] < x[0]) && by[3] < 0.75 * by[0], "{by:?}");
    assert!(talked < 0.93 * by[2], "{talked} {by:?}");
    // He changes schools: that coach's word stays behind.
    let i = team[0];
    let t = w.folk.school_told[&w.people[i].player.id];
    assert!(heed::stands(&w, &w.people[i], &t));
    w.people[i].hs = (h + 1) % w.high_schools.len();
    assert!(!heed::stands(&w, &w.people[i], &t));
}

/// A teacher or your team rules name a boy only for a class he skipped, and
/// his page and the coach's report say how he goes.
#[test]
fn a_boy_is_only_named_for_a_class_he_skipped() {
    let (mut w, h, monday) = fall();
    let team = boys(&mut w, h, 60, 1);
    for &i in team.iter().take(30) {
        let id = w.people[i].player.id;
        w.folk.life.events.push(Happening { id, event: Event::Homesick, date: monday, told: false });
    }
    let (mut seen, mut skipped) = (0, 0);
    for k in 0..14 {
        let d = monday.add(7 * k);
        week(&mut w, d);
        for day in (0..7).map(|x| d.add(x)) {
            w.today = day;
            w.played = 0;
            skipped += team.iter().filter(|&&i| cut_on(&w.people[i], day).is_some()).count();
            let moments = (0..6).filter_map(|s| building::at(&w, s)).flat_map(|h| h.moments);
            for m in moments.filter(|m| m.sign.contains("skipped class") || m.sign.contains("to class all week")) {
                assert!(cut_on(&w.people[m.who], day).is_some(), "he was there: {}", m.sign);
                assert_eq!(m.eye, Eye::Teacher);
                seen += 1;
            }
        }
    }
    println!("{skipped} days cut by 60 boys in 14 weeks, {seen} came to you");
    assert!(skipped > 0 && seen < skipped);
    let i = team[0];
    let (own, state) = super::super::skipped(&w, Team::High(h)).expect("your boys' share");
    assert!((0.01..0.12).contains(&own) && (0.0..0.12).contains(&state), "{own} {state}");
    let going =
        |w: &World| grades::sheet(w, &w.people[i]).into_iter().find(|l| l.what == "Going to class").map(|l| l.words);
    assert!(going(&w).is_some_and(|x| x.contains("days of class this semester")), "{:?}", going(&w));
    // A ruling on a class he skipped is on the record that moves him.
    let id = w.people[i].player.id;
    let today = w.today;
    rules::file_case(&mut w, Team::High(h), i, RuleKind::Class, today);
    let sid = w.folk.cases.last().unwrap().scene;
    crate::world::folk::scene::open(&mut w, sid).unwrap();
    crate::world::folk::scene::answer(&mut w, sid, 502).unwrap();
    assert!(w.folk.school_told.contains_key(&id));
}

/// It saves with him, an older save opens with none, and nobody but a high
/// schooler keeps one.
#[test]
fn a_boys_record_saves_with_him() {
    let (mut w, h, monday) = fall();
    let i = boys(&mut w, h, 1, 2)[0];
    let empty = rmp_serde::to_vec_named(&w.people[i]).unwrap().len();
    weeks(&mut w, monday, monday.add(35));
    let p = &w.people[i];
    let bytes = rmp_serde::to_vec_named(p).unwrap();
    println!("the record is {} bytes in a file, {} in memory", bytes.len() - empty, size_of::<school::School>());
    assert!(bytes.len() - empty < 50);
    let back: Person = crate::save::from_bytes(&bytes).unwrap();
    assert!(!p.cal.hs_going.is_none());
    assert_eq!(back.cal.hs_going, p.cal.hs_going);
    let mut v = serde_json::to_value(p).unwrap();
    fn cut(v: &mut serde_json::Value) -> usize {
        let Some(o) = v.as_object_mut() else { return 0 };
        usize::from(o.remove("hs_going").is_some()) + o.values_mut().map(cut).sum::<usize>()
    }
    assert_eq!(cut(&mut v), 1);
    let old: Person = serde_json::from_value(v).unwrap();
    assert!(old.cal.hs_going.is_none() && of(&old).is_none());
    assert_eq!(school::report_card(&old, false), old.bg.gpa);
    w.people[i].stage = Stage::College;
    week(&mut w, monday.add(35));
    assert!(w.people[i].cal.hs_going.is_none());
}

/// Every state's own school year: Georgia in class in early August, New
/// York after Labor Day, and about 85 to 92 days a semester.
#[test]
fn every_state_keeps_its_own_school_year() {
    let start = |code: &str| anchors::hs_year_start(Some(code), 2027);
    let labor = Date::nth_weekday(2027, 9, Weekday::Mon, 1);
    assert!(start("GA") <= Date::ymd(2027, 8, 10), "{:?}", start("GA"));
    assert!(start("NY") > labor.add(-1), "{:?}", start("NY"));
    for code in ["GA", "TX", "FL", "CA", "OH", "NY", "MA"] {
        let on = |spring: bool| {
            let first = Date::ymd(2027, 7, 1);
            let class = |d: &Date| {
                anchors::hs_class_on(Some(code), *d) && anchors::hs_semester(Some(code), *d) == Some((2027, spring))
            };
            (0..365).map(|k| first.add(k)).filter(class).count()
        };
        let (fall, spring) = (on(false), on(true));
        println!("{code}: starts {:?}, {fall} and {spring} days of class", start(code));
        assert!((60..=100).contains(&fall) && (80..=125).contains(&spring), "{code}: {fall} {spring}");
    }
}

/// His word that he'll go is judged on the days he went, on a boy's own bar.
#[test]
fn a_boys_word_on_class_is_judged_on_his_record() {
    let (mut w, h, monday) = fall();
    let team = boys(&mut w, h, 400, 1);
    makeup_of(&mut w, &team, 10.0);
    let days = |w: &World| mean(&team.iter().map(|&i| of(&w.people[i]).unwrap().share()).collect::<Vec<_>>());
    weeks(&mut w, monday, monday.add(105));
    let plain = days(&w);
    for &i in &team {
        w.people[i].cal.hs_going = school::School::default();
    }
    week(&mut w, monday);
    w.today = monday.add(4);
    for &i in &team {
        let id = w.people[i].player.id;
        word::give(&mut w, id, word::On::Class, Effort::Does).expect("your boy");
    }
    for k in 1..15 {
        w.today = monday.add(7 * k);
        word::monday(&mut w, monday.add(7 * k));
        week(&mut w, monday.add(7 * k));
    }
    let gave = days(&w);
    let ended = |e: word::End| w.training.words.iter().filter(|x| x.end.is_some_and(|y| y.0 == e)).count();
    let (kept, broken) = (ended(word::End::Kept), ended(word::End::Broken));
    println!(
        "seniors skip {:.1}%, {:.1}% on their word; {kept} kept it, {broken} broke it",
        100.0 * plain,
        100.0 * gave
    );
    assert!(gave < 0.85 * plain, "{plain} {gave}");
    // About as usual college men do on their own bar (`his_word_gets_him_to_class`).
    assert!((240..370).contains(&kept) && broken > 15, "{kept} {broken}");
}
