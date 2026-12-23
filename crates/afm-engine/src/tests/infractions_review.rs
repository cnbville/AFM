//! Old rulings heard again (`infractions::case::review`): a world from
//! before the fixes of 22 December 2026 loses what today's rules would
//! never have given it, keeps what stands, what is over and what is yours,
//! and a world under today's rules is left alone.

use crate::calendar::Date;
use crate::calendar::infractions::{Body, Grade, RuleId};
use crate::world::World;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::infractions::case::{self, Class, Factor, Stage, Steps, review};
use crate::world::infractions::{self as inf, Case, Channel, Forum, Gain, Lead, Org, Party, Penalty, knowers};

/// The tiny world at a college seat in the summer of 2025, before its
/// season, its store as an old file had it.
fn world() -> World {
    let mut w = super::legacy::seat("college");
    w.today = Date::ymd(2025, 7, 8);
    w.year = 2025;
    w.dates.season = 2025;
    w.infractions.rules = 0;
    w
}

fn other(w: &World) -> usize {
    let mine = match Team::seat(w) {
        Some(Team::College(j)) => Some(j),
        _ => None,
    };
    (0..w.programs.len())
        .find(|&j| Some(j) != mine && w.programs[j].division == Division::FBS && w.programs[j].head_coach.is_some())
        .expect("an FBS program")
}

/// A lead on act `k` on a day, by the channel; whether today's desk takes
/// it up.
fn lead(w: &mut World, k: u32, day: Date, channel: Channel) -> bool {
    let l = Lead { act: k, day, channel, teller: None, part: None, office: None };
    w.infractions.leads.push(l);
    w.infractions.acts[k as usize].out = Some(channel);
    knowers::taken_up(w, w.infractions.leads.len() - 1, &l)
}

/// A case as the first desks ruled it: opened in March 2023, decided in
/// May 2024, three years without a postseason and scholarships gone through
/// 2027, its penalties landed.
fn old_case(w: &mut World, j: usize, acts: &[u32], show: Option<usize>) -> u32 {
    let (opened, decided) = (Date::ymd(2023, 3, 1), Date::ymd(2024, 5, 1));
    let mut c = Case::new(w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Paper);
    c.opened = Some(opened);
    c.decided = Some(decided);
    c.year = 2023;
    c.ruled = true;
    c.ruling = "Level I-Aggravated.".into();
    let probation = Date::ymd(2028, 5, 1);
    c.penalties = vec![
        Penalty::Probation { until: probation },
        Penalty::Fine { dollars: 900_000.0, who: None },
        Penalty::Scholarships { total: 36, a_season: 9, until: 2027 },
        Penalty::Postseason { years: 3, until: 2026 },
        Penalty::Vacated { season: 2022, wins: 4 },
    ];
    let mut s = Steps::at(Stage::Decided, decided);
    s.notice = Some(Date::ymd(2023, 12, 1));
    s.grade = Some(Grade::LevelI);
    s.class = Some(Class::Aggravated);
    s.factors = vec![Factor::MultipleLevelI, Factor::Deliberate, Factor::HeadCoach];
    s.probation = Some(probation);
    if let Some(x) = show {
        c.penalties.push(Penalty::ShowCause { coach: x, years: 6, until: 2030, head: false });
        w.coaches[x].show_cause = Some(2030);
    }
    c.steps = Some(Box::new(s));
    let e = &mut w.programs[j].era;
    (e.ban_until, e.cut, e.cut_until) = (2026, 9, 2027);
    inf::open(w, c, acts)
}

/// A collective's NIL deal of 2022 with nobody on the staff in it.
fn deal(w: &mut World, j: usize) -> u32 {
    let mut a = inf::Act::new(w, RuleId::NilInducement, Org::Program(j), Party::Collective(j));
    (a.year, a.date) = (2022, Some(Date::ymd(2022, 12, 20)));
    a.other = Some(Party::Player(1));
    a.dollars = 300_000.0;
    a.gained = Gain::Signed;
    inf::act(w, a)
}

#[test]
fn a_collective_s_deals_alone_are_set_aside_and_what_is_over_stays() {
    let mut w = world();
    let j = other(&w);
    let acts: Vec<u32> = (0..4).map(|_| deal(&mut w, j)).collect();
    lead(&mut w, acts[0], Date::ymd(2023, 3, 1), Channel::Paper);
    let coach = w.programs[j].head_coach.unwrap();
    let c = old_case(&mut w, j, &acts, Some(coach)) as usize;
    review::after_load(&mut w);
    let x = &w.infractions.cases[c];
    assert!(x.set_aside());
    // The 2024 season was played without a postseason and nine scholarships
    // short: that stands. The rest is lifted.
    assert!(x.penalties.contains(&Penalty::Postseason { years: 1, until: 2024 }), "{:?}", x.penalties);
    let served = |p: &Penalty| matches!(p, Penalty::Scholarships { a_season: 9, until: 2024, .. });
    assert!(x.penalties.iter().any(served), "{:?}", x.penalties);
    assert!(x.penalties.contains(&Penalty::Vacated { season: 2022, wins: 4 }));
    assert!(x.penalties.contains(&Penalty::Fine { dollars: 900_000.0, who: None }));
    assert_eq!(x.review.as_ref().unwrap().given.len(), 6);
    let e = &w.programs[j].era;
    assert!(e.banned(2024) && !e.banned(2025) && e.cut_in(2025) == 0);
    assert!(w.coaches[coach].show_cause.is_none_or(|y| y < 2025));
    assert_eq!(case::on_probation(&w, j), None);
    let r = w.infractions.reviewed.clone().expect("a review");
    assert_eq!((r.heard, r.set_aside, r.postseason.len(), r.show_causes), (1, 1, 1, 1));
    // Once only.
    let once = w.infractions.clone();
    review::after_load(&mut w);
    assert!(w.infractions == once);
}

#[test]
fn a_case_with_your_part_in_it_is_never_touched() {
    for yours in [true, false] {
        let mut w = world();
        let j = other(&w);
        let acts: Vec<u32> = (0..3).map(|_| deal(&mut w, j)).collect();
        lead(&mut w, acts[0], Date::ymd(2023, 3, 1), Channel::Paper);
        let c = old_case(&mut w, j, &acts, None) as usize;
        // At your program while you were there, or over an act of yours.
        if yours {
            w.infractions.cases[c].yours = true;
        } else {
            w.infractions.acts[acts[1] as usize].by = Party::You;
        }
        // Another old case makes the world an old one.
        let j2 = (0..w.programs.len()).find(|&x| x != j && w.programs[x].division == Division::FBS).unwrap();
        let more = deal(&mut w, j2);
        lead(&mut w, more, Date::ymd(2023, 3, 1), Channel::Paper);
        old_case(&mut w, j2, &[more], None);
        let was = w.infractions.cases[c].clone();
        review::after_load(&mut w);
        assert_eq!(w.infractions.reviewed.as_ref().unwrap().heard, 1);
        assert!(w.infractions.cases[c] == was);
        assert!(w.programs[j].era.banned(2025) && !w.programs[j2].era.banned(2025));
    }
}

#[test]
fn a_real_break_stands_without_the_ban_and_what_was_only_pulled_in() {
    let mut w = world();
    let j = other(&w);
    let coach = w.programs[j].head_coach.unwrap();
    // The coach paid eight recruits' families, on the school's records and
    // the law's: the desk takes some of it up today too, and proves it.
    let acts: Vec<u32> = (0..8)
        .map(|_| {
            let mut a = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), Party::Coach(coach));
            (a.year, a.date) = (2022, Some(Date::ymd(2022, 12, 20)));
            a.head = Some(coach);
            a.dollars = 40_000.0;
            a.gained = Gain::Signed;
            let k = inf::act(&mut w, a);
            lead(&mut w, k, Date::ymd(2023, 3, 1), Channel::Paper);
            lead(&mut w, k, Date::ymd(2023, 3, 1), Channel::Law);
            k
        })
        .collect();
    let c = old_case(&mut w, j, &acts, Some(coach)) as usize;
    // Another old case makes the world an old one.
    let j2 = (0..w.programs.len()).find(|&x| x != j && w.programs[x].division == Division::FBS).unwrap();
    let more = deal(&mut w, j2);
    lead(&mut w, more, Date::ymd(2023, 3, 1), Channel::Paper);
    old_case(&mut w, j2, &[more], None);
    review::after_load(&mut w);
    let x = &w.infractions.cases[c];
    assert!(!x.set_aside(), "{}", x.ruling);
    let s = x.steps.as_ref().unwrap();
    assert_eq!(s.grade, Some(Grade::LevelI));
    // No lost control and no cover-up: no ban past the season played.
    assert!(!w.programs[j].era.banned(2025));
    // The order on him and the probation stand, never past what they were.
    assert!(w.coaches[coach].show_cause.is_some_and(|y| (2025..=2030).contains(&y)));
    assert!(case::on_probation(&w, j).is_some_and(|d| d <= Date::ymd(2028, 5, 1)));
}

#[test]
fn a_world_under_today_s_rules_is_left_alone() {
    let mut w = world();
    let j = other(&w);
    let k = loop {
        let mut a = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), Party::Donor(1));
        (a.dollars, a.gained) = (40_000.0, Gain::Signed);
        let k = inf::act(&mut w, a);
        let day = w.today;
        if lead(&mut w, k, day, Channel::Law) {
            break k;
        }
    };
    w.infractions.read = Some(w.infractions.leads.len() as u32 - 1);
    case::day(&mut w);
    assert!(w.infractions.acts[k as usize].case.is_some());
    // Its file is from before the number was kept: nothing to review.
    let was = w.infractions.clone();
    review::after_load(&mut w);
    assert!(w.infractions.reviewed.is_none());
    assert_eq!(w.infractions.rules, review::RULES);
    assert!(w.infractions.cases == was.cases && w.infractions.acts == was.acts);
    // A new world is under them from its first day.
    assert_eq!(inf::Infractions::new().rules, review::RULES);
}
