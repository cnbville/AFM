//! The college case (infractions lane IF5, `docs/design/infractions.md`,
//! IN5, IN7 and IN9): a lead the NCAA takes up is a Level III letter in
//! weeks or an investigation, a notice, a path and a decision with its
//! level, class and penalties, each landing in the world's systems; the
//! College Sports Commission warns, refers and, once its agreement binds,
//! rules itself.

use crate::calendar::Date;
use crate::calendar::infractions::{Body, Grade, Pending, RuleId};
use crate::world::World;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::infractions::case::{self, Factor, Stage};
use crate::world::infractions::knowers;
use crate::world::infractions::{self as inf, Aide, Channel, Forum, Gain, Org, Part, Party, Penalty};

/// The tiny world at a college seat, its books and donors drawn.
fn world() -> World {
    let mut w = super::legacy::seat("college");
    w.recording = true;
    crate::world::finance::ensure(&mut w);
    let d = w.today;
    crate::world::capital::day(&mut w, d);
    // The desks start with the leads to come.
    case::day(&mut w);
    w
}

/// FBS programs other than yours with a head coach.
fn others(w: &World) -> Vec<usize> {
    let mine = match Team::seat(w) {
        Some(Team::College(j)) => Some(j),
        _ => None,
    };
    (0..w.programs.len())
        .filter(|&j| Some(j) != mine && w.programs[j].division == Division::FBS && w.programs[j].head_coach.is_some())
        .collect()
}

/// The desks run day by day until `until`.
fn run(w: &mut World, until: Date) {
    while w.today < until {
        w.today = w.today.add(1);
        case::day(w);
    }
}

/// Leads on fresh acts from `make` until the desk takes one up: the case
/// it opened.
fn taken(w: &mut World, mut make: impl FnMut(&mut World) -> u32, channel: Channel, who: Option<(Party, Part)>) -> u32 {
    for _ in 0..200 {
        let k = make(w);
        let cases = w.infractions.cases.len();
        knowers::lead(w, k, channel, who);
        case::day(w);
        if w.infractions.cases.len() > cases {
            return w.infractions.acts[k as usize].case.expect("in the case it opened");
        }
    }
    panic!("no lead was taken up");
}

fn steps(w: &World, c: u32) -> &case::Steps {
    w.infractions.cases[c as usize].steps.as_deref().expect("a desk's case")
}

#[test]
fn a_level_three_slip_gets_a_letter_in_weeks() {
    let mut w = world();
    w.today = Date::ymd(2026, 3, 2);
    let j = others(&w)[0];
    let c = taken(
        &mut w,
        |w| {
            let mut a = inf::Act::new(
                w,
                RuleId::IneligiblePlayer,
                Org::Program(j),
                Party::Aide(Org::Program(j), Aide::Compliance),
            );
            a.willful = false;
            inf::act(w, a)
        },
        Channel::Office,
        None,
    );
    assert_eq!(steps(&w, c).stage, Stage::Letter, "handled on paper, nobody interviewed");
    let opened = w.today;
    run(&mut w, opened.add(40));
    let case = &w.infractions.cases[c as usize];
    let s = steps(&w, c);
    assert_eq!((s.stage, s.grade), (Stage::Decided, Some(Grade::LevelIII)));
    assert!(case.ruled && opened.days_to(case.decided.unwrap()) <= 36);
    assert!(s.probation.is_none() && s.notice.is_none());
    // A man played uncertified: $500 a contest and a man, to $5,000.
    let fine: f64 =
        case.penalties.iter().map(|p| if let Penalty::Fine { dollars, .. } = p { *dollars } else { 0.0 }).sum();
    assert!((1_000.0..=5_000.0).contains(&fine), "{fine}");
    assert!(!w.infractions.open.contains(&c));
}

/// A head coach's payment to a recruit's family, and the certification he
/// signed to hide it, found through a record: a Level I case to its end.
fn head_coach_case(w: &mut World, from: Date) -> (usize, usize, u32) {
    w.today = from;
    let progs = others(w);
    let mut n = 0;
    loop {
        let j = progs[n % progs.len()];
        n += 1;
        let Some(h) = w.programs[j].head_coach else { continue };
        let c = taken(
            w,
            |w| {
                let mut pay = inf::Act::new(w, RuleId::RecruitInducement, Org::Program(j), Party::Coach(h));
                pay.head = Some(h);
                pay.dollars = 400_000.0;
                pay.gained = Gain::Signed;
                pay.other = Some(Party::Player(4_000_000 + n as u32));
                let pay = inf::act(w, pay);
                let mut lie = inf::Act::new(w, RuleId::UnethicalConduct, Org::Program(j), Party::Coach(h));
                lie.head = Some(h);
                lie.covers = Some(pay);
                inf::act(w, lie)
            },
            Channel::Paper,
            None,
        );
        // The lie first, then what it hid (a lead not taken up leaves an
        // earlier try's pair for the thread to bring in too).
        let acts = &w.infractions.cases[c as usize].acts;
        let pay = w.infractions.acts[acts[0] as usize].covers.expect("the lie");
        assert_eq!(acts[1], pay, "the cover-up brings the act it hid");
        assert_eq!(steps(w, c).stage, Stage::Investigation);
        let start = w.today;
        run(w, start.add(1_300));
        if steps(w, c).stage == Stage::Decided && w.infractions.cases[c as usize].acts.contains(&pay) {
            return (j, h, c);
        }
        assert!(n < 40, "a record proves it most times");
    }
}

#[test]
fn a_head_coach_s_hidden_payment_runs_to_a_level_one_aggravated_decision() {
    let mut w = world();
    let (j, h, c) = head_coach_case(&mut w, Date::ymd(2026, 1, 20));
    let case = &w.infractions.cases[c as usize];
    let s = steps(&w, c);
    let notice = s.notice.expect("a notice of allegations");
    let opened = case.opened.unwrap();
    assert!(opened.days_to(notice) >= 4 * 30 && opened.days_to(notice) <= 21 * 31, "four to twenty months");
    assert!(s.path.is_some() && s.grade == Some(Grade::LevelI) && s.class == Some(case::Class::Aggravated));
    for f in [Factor::CoverUp, Factor::HeadCoach, Factor::Authority, Factor::Deliberate, Factor::LackOfControl] {
        assert!(s.factors.contains(&f), "{f:?} in {:?}", s.factors);
    }
    assert!(s.charges.contains(&RuleId::InstitutionalControl) && s.charges.contains(&RuleId::HeadCoachResponsibility));
    // Probation four or five years; a show-cause of six to ten for him.
    let decided = case.decided.unwrap();
    let years = decided.days_to(s.probation.unwrap()) as f64 / 365.25;
    assert!((3.9..=5.1).contains(&years), "{years}");
    let (coach, sc, _) = case.show_cause().expect("a show-cause order");
    assert!(coach == h && (6..=10).contains(&sc));
    // From July 2025 the ban and the scholarships are fines.
    assert!(case.penalties.iter().all(|p| !matches!(p, Penalty::Postseason { .. } | Penalty::Scholarships { .. })));
    let fines = case.penalties.iter().filter(|p| matches!(p, Penalty::Fine { .. })).count();
    assert!(fines >= 2, "the fine and the ban's lost money: {:?}", case.penalties);
    assert!(case.penalties.iter().any(|p| matches!(p, Penalty::Calls { .. })));
    let probation = s.probation;
    let words = case.ruling.clone();
    // He leaves his college job (now, or at the December step in season).
    case::sweep(&mut w);
    assert!(w.coaches[h].job.is_none_or(|x| x.employer != crate::world::coach::Employer::College(j)));
    assert!(w.coaches[h].show_cause.is_some());
    // A later case inside the probation is a repeat case.
    assert_eq!(case::on_probation(&w, j), probation.filter(|&p| p >= w.today));
    assert!(words.starts_with("Level I-Aggravated"), "{words}");
}

#[test]
fn before_house_the_cut_and_the_ban_land_on_the_program() {
    let mut w = world();
    let (j, _, c) = head_coach_case(&mut w, Date::ymd(2021, 1, 20));
    let case = &w.infractions.cases[c as usize];
    assert!(case.decided.unwrap() < Date::ymd(2025, 7, 1), "decided before the House era");
    let era = &w.programs[j].era;
    let (total, until) = case
        .penalties
        .iter()
        .find_map(|p| if let Penalty::Scholarships { total, until, .. } = p { Some((*total, *until)) } else { None })
        .expect("a scholarship cut at Level I-Aggravated");
    assert!(total >= 20 && era.cut > 0 && era.cut_until == until, "a quarter to half the limit: {total}");
    let ban = case.postseason_years();
    assert!((2..=4).contains(&ban) && era.ban_until >= case.year);
}

#[test]
fn visit_cuts_count_each_program_s_own_visitors_since_its_own_day() {
    use crate::world::Visit;
    let mut w = world();
    let d = w.today;
    let at = others(&w);
    let (a, b, free) = (at[0], at[1], at[2]);
    // `a` has two cuts of different days, `b` one, and `b`'s old one ran out.
    for (j, cap, from, until) in [
        (a, 5, d.add(-100), d.add(265)),
        (a, 3, d.add(-20), d.add(345)),
        (b, 4, d.add(-50), d.add(315)),
        (b, 0, d.add(-400), d),
    ] {
        let mut c = inf::Case::new(&w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Press);
        c.penalties.push(Penalty::Visits { cut: 0.2, cap, from, until });
        w.infractions.cases.push(c);
    }
    for p in w.people.iter_mut() {
        p.cal.visits.clear();
    }
    for (i, v) in [
        (a, d.add(-101), Visit::Official),
        (a, d.add(-100), Visit::Official),
        (a, d.add(-10), Visit::Official),
        (a, d.add(-9), Visit::Unofficial),
        (b, d.add(-50), Visit::Official),
        (free, d.add(-5), Visit::Official),
    ]
    .into_iter()
    .enumerate()
    {
        w.people[i].cal.visits.push(v);
    }
    // Two of five since the first cut, one of three since the second.
    let left = case::visits_left(&w, d);
    assert_eq!((left[a], left[b], left[free]), (Some(2), Some(3), None));
    for j in 0..w.programs.len() {
        assert_eq!(case::visits_left_at(&w, j, d), left[j]);
    }
    // A visitor more counts at once.
    w.people[9].cal.visits.push((a, d, Visit::Official));
    assert_eq!(case::visits_left_at(&w, a, d), Some(1));
    // `a`'s first cut ends before its second.
    assert_eq!(case::visits_left_at(&w, a, d.add(300)), Some(1));
    assert_eq!(case::visits_left_at(&w, b, d.add(315)), None);
}

#[test]
fn the_commission_warns_then_refers_then_rules_once_its_agreement_binds() {
    let mut w = world();
    w.today = Date::ymd(2026, 2, 2);
    let progs = others(&w);
    let deal = |j: usize| {
        move |w: &mut World| {
            let mut a = inf::Act::new(w, RuleId::UnclearedDeal, Org::Program(j), Party::Collective(j));
            a.dollars = 150_000.0;
            a.other = Some(Party::Player(5_000_000 + w.infractions.acts.len() as u32));
            inf::act(w, a)
        }
    };
    let j = progs[0];
    let first = taken(&mut w, deal(j), Channel::Paper, None);
    assert_eq!(w.infractions.cases[first as usize].forum, Forum::Rules(Body::Commission));
    let t = w.today;
    run(&mut w, t.add(200));
    let rule = |w: &World, c: u32| (steps(w, c).stage, w.infractions.cases[c as usize].penalties.clone());
    let (stage, pens) = rule(&w, first);
    if stage == Stage::Closed {
        return; // Not proven (one time in about seven): nothing to warn of.
    }
    assert_eq!(pens, vec![Penalty::Warning], "a first finding is a warning letter");
    // A second inside two years goes to the NCAA, its notice out the day.
    let second = taken(&mut w, deal(j), Channel::Paper, None);
    let t = w.today;
    run(&mut w, t.add(200));
    if steps(&w, second).stage == Stage::Decided {
        assert!(w.infractions.cases[second as usize].penalties.contains(&Penalty::Referral));
        let ncaa = w
            .infractions
            .cases
            .iter()
            .rev()
            .find(|c| c.at == Org::Program(j) && c.forum == Forum::Rules(Body::Ncaa))
            .expect("the NCAA's case");
        assert_eq!(ncaa.how, "the College Sports Commission referred it");
        assert!(ncaa.steps.as_ref().is_some_and(|s| s.notice.is_some()));
    }
    // Once all 68 sign, it fines the school itself.
    w.infractions.passed.push((Pending::CommissionAgreement, w.today));
    let k = progs[1];
    let third = taken(&mut w, deal(k), Channel::Paper, None);
    let t = w.today;
    run(&mut w, t.add(200));
    if steps(&w, third).stage == Stage::Decided {
        let pens = &w.infractions.cases[third as usize].penalties;
        assert!(pens.iter().any(|p| matches!(p, Penalty::Fine { dollars, .. } if *dollars >= 200_000.0)), "{pens:?}");
    }
}

#[test]
fn a_suspension_counts_its_games_and_limits_run_their_weeks() {
    assert_eq!(inf::back_on(2026, 6), Date::ymd(2026, 10, 12), "six games: the ghost transfer's half season");
    assert_eq!(inf::back_on(2026, 1), Date::ymd(2026, 9, 7));
    let mut w = world();
    let j = others(&w)[0];
    let today = Date::ymd(2026, 3, 1);
    w.today = today;
    let mut c = inf::Case::new(&w, Forum::Rules(Body::Ncaa), Org::Program(j), Channel::Office);
    c.penalties = vec![
        Penalty::Calls { from: today, until: today.add(14) },
        Penalty::Visits { cut: 0.25, cap: 3, from: today, until: today.add(365) },
    ];
    w.infractions.cases.push(c);
    assert!(case::no_calls(&w, today.add(13))[j] && !case::no_calls(&w, today.add(14))[j]);
    assert_eq!(case::visits_left(&w, today.add(30))[j], Some(3));
    assert_eq!(case::visits_left(&w, today.add(400))[j], None);
}

#[test]
fn an_older_file_s_leads_stay_as_they_were() {
    let mut w = world();
    let a = inf::Act::new(&w, RuleId::Betting, Org::Program(others(&w)[0]), Party::Player(1));
    let k = inf::act(&mut w, a);
    knowers::lead(&mut w, k, Channel::Paper, None);
    w.infractions.read = None;
    inf::ensure(&mut w);
    assert_eq!(w.infractions.read, Some(w.infractions.leads.len() as u32));
    let cases = w.infractions.cases.len();
    case::day(&mut w);
    assert_eq!(w.infractions.cases.len(), cases);
}
