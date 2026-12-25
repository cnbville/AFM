//! The infractions measure (lane IF0, `docs/design/infractions.md`, "The
//! measure"): the rule book by level and era, the real targets in
//! `data/real-world/infractions.json`, and what a world's built pieces have
//! found beside them. Since lane IF1 every act and case is in one store
//! (`world::infractions`): the rogue boosters' NCAA cases, the ghost
//! transfer suspensions, C15's tampering, C18's steered transfers, C19's
//! leaked cases and your practice cases are read from it, show-cause orders
//! from the coaches and C15's sales and C19's first words from the
//! backchannel; each later lane (IF2 to IF9) adds its own rows here. Lane
//! IF2's rows are the acts people choose: by rule and level, by who, by era,
//! the mistakes against the willful, the schemes still going, the donors
//! paying now and the pending changes passed. Lane IF3's rows are who knew
//! and who told: the knowers an act has, the leads by channel and by the
//! teller's part, the months to a lead, the share of willful Level I and
//! II acts out within four years and of mistakes within one, and the
//! office's share beside the real self-reports. Lane IF4's rows are the
//! offices by level and what the schools did with their leads (reported,
//! sat on, waiting for you) and the head coaches' cover-ups. Lane IF5's rows
//! are the college case: cases by stage, path and class, the months to a
//! decision and the days to a Level III letter, probation and show-cause
//! years, suspensions, vacated wins, players held out, visit and call
//! limits, and the Commission's warnings, referrals and rulings. A world
//! from before 22 December 2026 also prints what its review lifted when it
//! was opened (`review_text`). It only reads: no world plays differently for
//! it.

use afm_engine::calendar::Date;
use afm_engine::calendar::infractions::{self as book, Body, Grade};
use afm_engine::world::World;
use afm_engine::world::data::Division;
use afm_engine::world::infractions as inf;
use afm_engine::world::infractions::store::{Gone, Place};
use std::fmt::Write;

/// The real targets, read once.
pub const REAL: &str = include_str!("../../../data/real-world/infractions.json");

pub fn real() -> serde_json::Value {
    serde_json::from_str(REAL).expect("infractions.json parses")
}

/// The NCAA's eras for the counts: before the levels, the levels before
/// NIL, NIL before the House settlement, and the House era.
pub const ERAS: [(&str, i32, i32); 4] = [
    ("major and secondary (to July 2013)", i32::MIN, 2013),
    ("levels, before NIL (2013-2021)", 2013, 2021),
    ("NIL, before House (2021-2025)", 2021, 2025),
    ("the House era (from July 2025)", 2025, i32::MAX),
];

/// A world's found cases and the acts the built pieces keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Measure {
    pub first_year: i32,
    pub last_year: i32,
    /// FBS programs in the world now.
    pub fbs: usize,
    /// NCAA cases by year: (year, program, money, scholarships, postseason
    /// years, show-cause years, head coach named, yours).
    pub cases: Vec<CaseRow>,
    /// Programs with a donor paying its recruits today (hidden; the rogue
    /// booster's place, a donor's own act since lane IF2).
    pub rogue_now: usize,
    /// Coaches ever given a show-cause, and those still under one.
    pub show_cause_ever: usize,
    pub show_cause_running: usize,
    /// C15: stars sold before the window, and those that were ghost transfers.
    pub sold: usize,
    pub ghosts: usize,
    /// Head coaches suspended for a ghost transfer.
    pub ghost_suspensions: usize,
    /// C18: transfers steered to your high school.
    pub steered: usize,
    /// C19: agents' first words, and the ones that leaked to the league.
    pub first_words: usize,
    pub league_cases: usize,
    /// Your practice cases.
    pub practice_cases: usize,
    /// The one store (lane IF1): every act kept, those that came out, and
    /// every case.
    pub acts: usize,
    pub acts_out: usize,
    /// The acts still held one by one; the rest are counted in `gone`.
    pub acts_held: usize,
    pub all_cases: usize,
    /// Lane IF2, the acts people choose: by rule, (rule, college, NFL,
    /// high school), in the book's order.
    pub by_rule: Vec<(&'static str, usize, usize, usize)>,
    /// By who broke the rule, in a fixed order (`WHO`).
    pub by_who: [usize; WHO.len()],
    /// College acts by the NCAA's eras (`ERAS`), and the years each covers.
    pub by_era: [usize; 4],
    /// Mistakes (Level III slips) and willful acts.
    pub mistakes: usize,
    pub willful: usize,
    /// Mistakes at Division I programs (FBS and FCS).
    pub mistakes_d1: usize,
    /// Schemes still going (signals).
    pub going: usize,
    /// The pending changes passed, with their day.
    pub passed: Vec<(&'static str, Date)>,
    /// Lane IF3: the knowers an act has on average (its own people and
    /// those drawn), the leads by channel (`CHANNELS`) and by the teller's
    /// part (`PARTS`, the last none: the paper trail, the press on its own,
    /// the law), and the median months from an act to its lead.
    pub knowers_per_act: f64,
    pub leads: usize,
    pub leads_by_channel: [usize; CHANNELS.len()],
    pub tellers: [usize; PARTS.len()],
    pub months_to_lead: f64,
    /// Willful Level I and II acts four years old or more, and those out
    /// within four years; mistakes a year old or more, and those out within
    /// one.
    pub serious_old: usize,
    pub serious_out: usize,
    pub mistakes_old: usize,
    pub mistakes_out: usize,
    /// Lane IF4, the compliance offices: mean people and director rating
    /// by level (`OFFICE_LEVELS`), and the teams counted.
    pub office_people: [f64; 6],
    pub office_director: [f64; 6],
    pub offices: [usize; 6],
    /// Leads to an office: found by it, told to it; what the school did
    /// (reported, sat on, waiting for you); the head coaches' cover-ups.
    pub office_found: usize,
    pub office_told: usize,
    pub reported: usize,
    pub kept: usize,
    pub waiting: usize,
    pub cover_ups: usize,
    /// Leads that reached a body, and those the school itself reported.
    pub to_body: usize,
    pub self_reported: usize,
    /// Lane IF5, the college desks: the NCAA's cases by where they stand
    /// (`STAGES`), Level I and II decisions by level and class (Level I
    /// aggravated, standard, mitigated, then Level II), by path (`PATHS`),
    /// the mean months from opening to a Level I or II decision and days to
    /// a Level III letter, probation and show-cause years by level, head
    /// coach suspensions, vacated wins, players ruled out, visit cuts and
    /// call bans; the Commission's warnings, referrals and its own rulings.
    pub stages: [usize; STAGES.len()],
    pub classes: [usize; 6],
    pub paths: [usize; PATHS.len()],
    pub months_to_decision: f64,
    pub days_to_letter: f64,
    pub probation_years: [f64; 2],
    pub show_cause_by_level: [f64; 2],
    pub suspensions: usize,
    pub vacated_wins: u32,
    pub ineligible: usize,
    pub visit_cuts: usize,
    pub call_bans: usize,
    pub warnings: usize,
    pub referrals: usize,
    pub commission_rulings: usize,
    /// Lane IF7: the state associations, by calendar year.
    pub schools: Vec<SchoolRow>,
    pub high_schools: usize,
    /// Lane IF8: the league office, by calendar year.
    pub clubs: Vec<ClubRow>,
    /// Lane IF9: Division I football (FBS and FCS) at the NCAA, year by year.
    pub years: Vec<YearRow>,
}

/// One year of Division I football at the NCAA (lane IF9's measure): the
/// leads on a Level I or II break that reached the NCAA, the investigations
/// opened (every case but a Level III letter sent in weeks), those of
/// them closed with nothing proven and those that ended at Level III, the
/// Level III letters and the Level I
/// and II decisions that year (Level I apart), the show-cause orders in
/// them, and the FBS programs out of that season's postseason.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct YearRow {
    pub year: i32,
    pub leads: usize,
    pub opened: usize,
    pub closed: usize,
    /// Investigations that ended in a Level III (or secondary) finding.
    pub third: usize,
    pub letters: usize,
    pub decided: usize,
    pub level_one: usize,
    pub show_causes: usize,
    pub banned: usize,
}

/// Where an NCAA case at the college desks stands.
pub const STAGES: [&str; 6] = [
    "investigating",
    "notice out",
    "on its path",
    "Level III letters",
    "Level I and II decided",
    "closed, nothing proven",
];

/// A case's path.
pub const PATHS: [&str; 4] = ["negotiated", "summary disposition", "written record", "contested hearing"];

/// The office's levels, as the support departments pay them.
pub const OFFICE_LEVELS: [&str; 6] = ["Power 4", "Group of 5", "FCS", "Division II and below", "Division III", "NFL"];

/// How a lead came out, as the measure counts them.
pub const CHANNELS: [&str; 7] = [
    "the body's own investigators",
    "a knower to the body",
    "the compliance office",
    "a rival",
    "the press",
    "a record",
    "the law",
];

/// The teller's part in the act.
pub const PARTS: [&str; 6] = ["did it", "gained by it", "was there", "knew", "a rival who heard", "nobody: found"];

fn channel(c: inf::Channel) -> usize {
    match c {
        inf::Channel::Enforcement => 0,
        inf::Channel::Knower => 1,
        inf::Channel::Office => 2,
        inf::Channel::Rival => 3,
        inf::Channel::Press => 4,
        inf::Channel::Paper => 5,
        inf::Channel::Law => 6,
    }
}

fn part(p: Option<inf::Part>) -> usize {
    match p {
        Some(inf::Part::Did) => 0,
        Some(inf::Part::Gained) => 1,
        Some(inf::Part::There) => 2,
        Some(inf::Part::Knew) => 3,
        Some(inf::Part::Rival) => 4,
        None => 5,
    }
}

/// Who breaks rules, as the measure counts them.
pub const WHO: [&str; 11] = [
    "you",
    "head coaches and assistants",
    "staff aides",
    "players",
    "families",
    "donors who pay",
    "boosters (older files)",
    "agents",
    "collectives",
    "general managers",
    "others",
];

fn who(p: &inf::Party) -> usize {
    inf::store::doer(p) as usize
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaseRow {
    pub year: i32,
    pub program: usize,
    pub money: f64,
    pub scholarships: u32,
    pub postseason_years: u32,
    pub show_cause_years: Option<u32>,
    pub head_coach: bool,
    pub yours: bool,
}

/// Reads a world's built pieces.
pub fn measure(w: &World) -> Measure {
    let yours = w.seat_college();
    let mut cases: Vec<CaseRow> = Vec::new();
    for j in 0..w.programs.len() {
        for c in inf::booster_cases(w, j).filter(|c| c.ruled) {
            cases.push(CaseRow {
                year: c.year,
                program: j,
                money: c.dollars(w),
                scholarships: c.scholarships(),
                postseason_years: c.postseason_years(),
                show_cause_years: c.show_cause().map(|s| s.1),
                head_coach: c.show_cause().is_some_and(|s| s.2),
                yours: yours == Some(j),
            });
        }
    }
    cases.sort_by_key(|c| (c.year, c.program));
    let bc = &w.folk.backchannel;
    Measure {
        first_year: w.options.start_year - w.options.history_years as i32,
        last_year: w.year,
        fbs: w.programs.iter().filter(|p| p.division == Division::FBS).count(),
        cases,
        rogue_now: w.programs.iter().filter(|p| p.era.rogue.is_some()).count(),
        show_cause_ever: w.coaches.iter().filter(|c| c.show_cause.is_some()).count(),
        show_cause_running: w.coaches.iter().filter(|c| c.show_cause.is_some_and(|y| y >= w.year)).count(),
        sold: bc.sold.len(),
        ghosts: bc.sold.iter().filter(|s| s.ghost).count(),
        ghost_suspensions: w
            .infractions
            .cases
            .iter()
            .flat_map(|c| &c.penalties)
            .filter(|p| matches!(p, inf::Penalty::Suspension { .. }))
            .count(),
        steered: bc.steered.len(),
        first_words: bc.first.len(),
        league_cases: w.infractions.cases.iter().filter(|c| c.forum == inf::Forum::Rules(Body::League)).count(),
        practice_cases: inf::your_practice_cases(w).count(),
        acts: w.infractions.acts.len(),
        acts_out: w.infractions.acts.iter().filter(|a| a.out.is_some()).count(),
        acts_held: w.infractions.acts.held(),
        all_cases: w.infractions.cases.len(),
        years: years_of(w),
        schools: schools_of(w),
        clubs: clubs_of(w),
        high_schools: w.high_schools.len(),
        ..desks_of(w)
    }
}

/// A year at the state associations (lane IF7), every state together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SchoolRow {
    pub year: i32,
    pub acts: usize,
    /// Reports to an association, and those it took up.
    pub leads: usize,
    pub taken: usize,
    /// Findings: recruiting and residency, ineligible boys, the rest.
    pub moves: usize,
    pub ineligible: usize,
    pub other: usize,
    /// Inquiries closed with nothing proven.
    pub closed: usize,
    pub coaches_out: usize,
    pub bans: usize,
    pub forfeits: usize,
    pub boys: usize,
    pub fines: f64,
    pub appeals: usize,
    pub cut: usize,
    pub days: usize,
}

/// Lane IF7's rows: the state associations, year by year.
fn schools_of(w: &World) -> Vec<SchoolRow> {
    use afm_engine::calendar::infractions::RuleId as R;
    use afm_engine::world::infractions::case::Stage;
    use afm_engine::world::infractions::knowers;
    let first = w.options.start_year - w.options.history_years as i32;
    let mut rows: Vec<SchoolRow> = (first..=w.year).map(|year| SchoolRow { year, ..Default::default() }).collect();
    let n = rows.len();
    let row = |y: i32| usize::try_from(y - first).ok().filter(|&k| k < n);
    for a in &w.infractions.acts {
        if let inf::Org::School(_) = a.at
            && let Some(k) = row(a.year)
        {
            rows[k].acts += 1;
        }
    }
    for g in w.infractions.gone.iter().filter(|g| g.place == Place::School) {
        if let Some(k) = row(g.year) {
            rows[k].acts += g.n as usize;
        }
    }
    for (m, l) in w.infractions.leads.iter().enumerate() {
        if let inf::Org::School(_) = w.infractions.acts[l.act as usize].at
            && l.to_body()
            && let Some(k) = row(l.day.year())
        {
            rows[k].leads += 1;
            rows[k].taken += knowers::taken_up(w, m, l) as usize;
        }
    }
    for c in &w.infractions.cases {
        if c.forum != inf::Forum::Rules(Body::Association) {
            continue;
        }
        let Some(s) = c.steps.as_ref() else { continue };
        let d = c.decided.unwrap_or(s.next);
        let Some(r) = row(d.year()).map(|k| &mut rows[k]) else { continue };
        if s.stage == Stage::Closed && !c.ruled {
            r.closed += 1;
            continue;
        }
        if !c.ruled {
            continue;
        }
        match c.rule(w) {
            Some(R::UndueInfluence | R::ResidencyFraud) => r.moves += 1,
            Some(R::HsIneligiblePlayer) => r.ineligible += 1,
            _ => r.other += 1,
        }
        r.days += c.opened.map_or(0, |o| o.days_to(d).max(0) as usize);
        for p in &c.penalties {
            match p {
                inf::Penalty::CoachOut { .. } => r.coaches_out += 1,
                inf::Penalty::Postseason { .. } => r.bans += 1,
                inf::Penalty::Forfeits { wins, .. } => r.forfeits += *wins as usize,
                inf::Penalty::Vacated { wins, .. } => r.forfeits += *wins as usize,
                inf::Penalty::SitOut { .. } | inf::Penalty::Ineligible { .. } => r.boys += 1,
                inf::Penalty::Fine { dollars, .. } => r.fines += dollars,
                _ => {}
            }
        }
        if let Some(a) = s.appeal {
            r.appeals += 1;
            r.cut += (a.cut == Some(true)) as usize;
        }
    }
    rows
}

/// The state associations' table (lane IF7).
fn schools_text(m: &Measure) -> String {
    let mut s = String::from("\n## The state associations (lane IF7), every state together\n\n");
    let _ = writeln!(
        s,
        "{} high schools. Real, scaled to them: about {:.1} to {:.1} recruiting and residency findings a year and {:.1} forfeits for an ineligible boy (estimates: news counts of 2023-25 rulings, about 16,000 schools).\n",
        m.high_schools,
        60.0 * m.high_schools as f64 / 16_000.0,
        150.0 * m.high_schools as f64 / 16_000.0,
        200.0 * m.high_schools as f64 / 16_000.0
    );
    s.push_str("| year | acts | reports | taken up | moves | ineligible | other | nothing proven | days | coaches out | playoff bans | games forfeited | boys out | fines | appeals | cut |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in &m.schools {
        let found = r.moves + r.ineligible + r.other;
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {:.0} | {} | {} | {} | {} | ${:.0} | {} | {} |",
            r.year,
            r.acts,
            r.leads,
            r.taken,
            r.moves,
            r.ineligible,
            r.other,
            r.closed,
            r.days as f64 / found.max(1) as f64,
            r.coaches_out,
            r.bans,
            r.forfeits,
            r.boys,
            r.fines,
            r.appeals,
            r.cut
        );
    }
    s
}

/// The league's policies, as the measure's columns read them.
pub const POLICIES: [(&str, afm_engine::calendar::infractions::RuleId); 7] = {
    use afm_engine::calendar::infractions::RuleId as R;
    [
        ("tampering", R::NflTampering),
        ("the cap", R::CapAndContracts),
        ("practice", R::NflPracticeLimits),
        ("the integrity of the game", R::GameIntegrity),
        ("the injury report", R::InjuryReport),
        ("betting", R::NflGambling),
        ("conduct", R::PersonalConduct),
    ]
};

/// A year at the league office (lane IF8).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClubRow {
    pub year: i32,
    pub acts: usize,
    pub leads: usize,
    pub taken: usize,
    /// Rulings by policy (`POLICIES`), and inquiries closed with nothing
    /// proven.
    pub ruled: [usize; POLICIES.len()],
    pub closed: usize,
    /// Picks forfeited in rounds 1 to 3 and later, by a ruling that day.
    pub early: usize,
    pub late: usize,
    pub coaches_out: usize,
    pub fines: f64,
    pub appeals: usize,
    pub cut: usize,
}

/// Lane IF8's rows: the league office, year by year.
fn clubs_of(w: &World) -> Vec<ClubRow> {
    use afm_engine::world::infractions::case::Stage;
    let first = w.options.start_year - w.options.history_years as i32;
    let mut rows: Vec<ClubRow> = (first..=w.year).map(|year| ClubRow { year, ..Default::default() }).collect();
    let n = rows.len();
    let row = |y: i32| usize::try_from(y - first).ok().filter(|&k| k < n);
    let club = |o: inf::Org| matches!(o, inf::Org::Club(_));
    for a in w.infractions.acts.iter().filter(|a| club(a.at)) {
        if let Some(k) = row(a.year) {
            rows[k].acts += 1;
        }
    }
    for g in w.infractions.gone.iter().filter(|g| g.place == Place::Club) {
        if let Some(k) = row(g.year) {
            rows[k].acts += g.n as usize;
        }
    }
    for (m, l) in w.infractions.leads.iter().enumerate() {
        if club(w.infractions.acts[l.act as usize].at)
            && l.to_body()
            && let Some(k) = row(l.day.year())
        {
            rows[k].leads += 1;
            rows[k].taken += inf::knowers::taken_up(w, m, l) as usize;
        }
    }
    for c in w.infractions.cases.iter().filter(|c| c.forum == inf::Forum::Rules(Body::League)) {
        let Some(d) = c.decided.or(c.steps.as_ref().map(|s| s.next)) else { continue };
        let Some(r) = row(d.year()).map(|k| &mut rows[k]) else { continue };
        if !c.ruled {
            r.closed += c.steps.as_ref().is_some_and(|s| s.stage == Stage::Closed) as usize;
            continue;
        }
        if let Some(k) = POLICIES.iter().position(|p| Some(p.1) == c.rule(w)) {
            r.ruled[k] += 1;
        }
        for p in &c.penalties {
            match p {
                inf::Penalty::Pick { round, .. } if *round <= 3 => r.early += 1,
                inf::Penalty::Pick { .. } => r.late += 1,
                inf::Penalty::CoachOut { .. } => r.coaches_out += 1,
                inf::Penalty::Fine { dollars, .. } => r.fines += dollars,
                _ => {}
            }
        }
        if let Some(a) = c.steps.as_ref().and_then(|s| s.appeal) {
            r.appeals += 1;
            r.cut += (a.cut == Some(true)) as usize;
        }
    }
    rows
}

/// The league office's table (lane IF8), beside the real rulings a year.
fn clubs_text(m: &Measure, r: &serde_json::Value) -> String {
    let mut s = String::from(
        "\n## The league office (lane IF8), all clubs\n\n| policy | rulings a year | real |\n|---|---|---|\n",
    );
    // The first year only starts the desks.
    let rows = m.clubs.get(1..).unwrap_or_default();
    for (k, (name, _)) in POLICIES.iter().enumerate() {
        // The real bets are counted from 2018, when the law on them fell.
        let since = if *name == "betting" { 2018 } else { 0 };
        let rows: Vec<&ClubRow> = rows.iter().filter(|x| x.year >= since).collect();
        let years = rows.len().max(1) as f64;
        let real = r["nfl_a_year"][*name].as_f64().map_or("not counted".into(), |x| format!("about {x}"));
        let n: usize = rows.iter().map(|x| x.ruled[k]).sum();
        let _ = writeln!(s, "| {name} | {:.2} | {real} |", n as f64 / years);
    }
    s.push_str("\n| year | acts | leads | taken up | tampering | cap | practice | integrity | injury report | betting | conduct | nothing proven | picks 1-3 | later picks | head coaches out | fines | appeals | cut |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for x in &m.clubs {
        let by: Vec<String> = x.ruled.iter().map(|n| n.to_string()).collect();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | ${:.0} | {} | {} |",
            x.year,
            x.acts,
            x.leads,
            x.taken,
            by.join(" | "),
            x.closed,
            x.early,
            x.late,
            x.coaches_out,
            x.fines,
            x.appeals,
            x.cut
        );
    }
    s
}

/// Lane IF9's rows: Division I football at the NCAA, year by year.
fn years_of(w: &World) -> Vec<YearRow> {
    use afm_engine::calendar::infractions::{Grade, Weight};
    use afm_engine::world::infractions::case::Stage;
    let first = w.options.start_year - w.options.history_years as i32;
    let mut rows: Vec<YearRow> = (first..=w.year).map(|year| YearRow { year, ..Default::default() }).collect();
    let d1 = |o: inf::Org| matches!(o, inf::Org::Program(j) if matches!(w.programs[j].division, Division::FBS | Division::FCS));
    let n = rows.len();
    let row = |y: i32| {
        let k = y - first;
        (k >= 0 && (k as usize) < n).then_some(k as usize)
    };
    for l in &w.infractions.leads {
        let a = &w.infractions.acts[l.act as usize];
        if l.to_body()
            && d1(a.at)
            && book::rule(a.rule).weight != Weight::Minor
            && let Some(k) = row(l.day.year())
        {
            rows[k].leads += 1;
        }
    }
    let mut banned: Vec<(i32, usize)> = Vec::new();
    for c in &w.infractions.cases {
        if c.forum != inf::Forum::Rules(Body::Ncaa) || !d1(c.at) {
            continue;
        }
        let Some(s) = c.steps.as_ref() else { continue };
        let minor = matches!(s.grade, Some(Grade::LevelIII | Grade::Secondary));
        let letter = minor && c.opened.zip(c.decided).is_some_and(|(o, d)| o.days_to(d) <= 40);
        if let Some(o) = c.opened
            && let Some(k) = row(o.year())
        {
            if letter {
                rows[k].letters += 1;
            } else {
                rows[k].opened += 1;
                rows[k].closed += (s.stage == Stage::Closed) as usize;
                rows[k].third += (minor && s.stage == Stage::Decided) as usize;
            }
        }
        if s.stage == Stage::Decided
            && !minor
            && let Some(d) = c.decided
            && let Some(k) = row(d.year())
        {
            rows[k].decided += 1;
            rows[k].level_one += matches!(s.grade, Some(Grade::LevelI | Grade::Major)) as usize;
            rows[k].show_causes += c.penalties.iter().filter(|p| matches!(p, inf::Penalty::ShowCause { .. })).count();
        }
        if let inf::Org::Program(j) = c.at
            && w.programs[j].division == Division::FBS
        {
            for p in &c.penalties {
                if let inf::Penalty::Postseason { years, until } = *p {
                    for y in (until - years as i32 + 1)..=until {
                        banned.push((y, j));
                    }
                }
            }
        }
    }
    banned.sort();
    banned.dedup();
    for (y, _) in banned {
        if let Some(k) = row(y) {
            rows[k].banned += 1;
        }
    }
    rows
}

/// The College Sports Commission's world, by calendar year from 2025: the
/// deals NIL Go refused, what the people around them did, and the cases
/// (`world::infractions::refused`), beside the real numbers.
pub fn commission_text(w: &World, r: &serde_json::Value) -> String {
    use afm_engine::calendar::infractions::RuleId as R;
    use afm_engine::world::infractions::{Penalty as P, case::Path, case::Stage, refused};
    use std::collections::BTreeSet;
    let mut s = String::from(
        "## The College Sports Commission by year\n\n| year | deals refused | schools around the cap (men, $M) | schools with a donor who pays (men, $M) | to the arbiter (won) | cap cases opened | deal cases opened | closed, nothing proven | warned | to the NCAA | fined | at the arbiter |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for year in 2025..=w.today.year() {
        let t = w.infractions.refused.years.iter().find(|t| t.year == year).copied().unwrap_or_default();
        let side = |rule: R| {
            let v: Vec<_> = w
                .infractions
                .acts
                .iter()
                .filter(|a| a.rule == rule && a.date.is_some_and(|d| d.year() == year))
                .filter(|a| rule == R::CapEvasion || matches!(a.by, inf::Party::Donor(_)))
                .collect();
            let at: BTreeSet<usize> =
                v.iter().filter_map(|a| if let inf::Org::Program(j) = a.at { Some(j) } else { None }).collect();
            format!("{} ({}, {:.1})", at.len(), v.len(), v.iter().map(|a| a.dollars).sum::<f64>() / 1e6)
        };
        let mut n = [0usize; 7];
        for c in w.infractions.cases.iter().filter(|c| c.forum == inf::Forum::Rules(Body::Commission)) {
            let Some(st) = c.steps.as_ref() else { continue };
            // A case that proved nothing holds no act any more, so its length
            // says which it was: the cap ones run eight months or more.
            let cap = c.acts.iter().any(|&k| w.infractions.acts[k as usize].rule == R::CapEvasion)
                || c.acts.is_empty() && c.opened.is_some_and(|o| o.days_to(st.next) > 200);
            if c.opened.is_some_and(|d| d.year() == year) {
                n[if cap { 0 } else { 1 }] += 1;
                n[2] += (st.stage == Stage::Closed) as usize;
                n[6] += (st.path == Some(Path::Arbiter)) as usize;
            }
            if c.decided.is_some_and(|d| d.year() == year) {
                n[3] += c.penalties.iter().any(|p| matches!(p, P::Warning)) as usize;
                n[4] += c.penalties.iter().any(|p| matches!(p, P::Referral)) as usize;
                n[5] += c.penalties.iter().any(|p| matches!(p, P::Fine { .. })) as usize;
            }
        }
        let _ = writeln!(
            s,
            "| {year} | {} | {} | {} | {} ({}) | {} | {} | {} | {} | {} | {} | {} |",
            t.refused,
            side(R::CapEvasion),
            side(R::UnclearedDeal),
            t.appeals,
            t.won,
            n[0],
            n[1],
            n[2],
            n[3],
            n[4],
            n[5],
            n[6]
        );
    }
    let who = refused::who_would(w);
    let would: Vec<_> = who.iter().filter(|x| x.share).collect();
    let _ = writeln!(
        s,
        "\nToday, of {} FBS schools at the cap: {} have a head coach who would go around it, {} a donor who would pay a refused deal.",
        would.len(),
        would.iter().filter(|x| x.hides).count(),
        would.iter().filter(|x| x.donor).count()
    );
    let a = &r["commission"];
    let _ = writeln!(
        s,
        "Real, July 2025 to October 2026: {} to {} schools under long looks over the cap, none ruled on; letters to about {} over unreported deals, most with no discipline; {} of {} refused at the arbiter, {} of {} rulings for the athletes.\n",
        f(a, &["cap", "schools_under_long_investigation_low"]),
        f(a, &["cap", "schools_under_long_investigation_high"]),
        f(a, &["unreported_deals", "schools_asked"]),
        f(a, &["arbitration", "asked"]),
        f(a, &["arbitration", "refused_then"]),
        f(a, &["arbitration", "for_the_athletes"]),
        f(a, &["arbitration", "rulings"])
    );
    s
}

/// Lane IF5's rows: the college desks' cases.
fn desks_of(w: &World) -> Measure {
    use afm_engine::calendar::infractions::Grade;
    use afm_engine::world::infractions::case::{Class, Path, Stage};
    let mut m = acts_of(w);
    let (mut months, mut decided, mut days, mut letters) = (0.0, 0usize, 0.0, 0usize);
    let mut prob = [(0.0, 0usize); 2];
    let mut sc = [(0.0, 0usize); 2];
    for c in &w.infractions.cases {
        let Some(s) = c.steps.as_ref() else { continue };
        if c.forum == inf::Forum::Rules(Body::Commission) {
            for p in &c.penalties {
                match p {
                    inf::Penalty::Warning => m.warnings += 1,
                    inf::Penalty::Referral => m.referrals += 1,
                    _ => {}
                }
            }
            if c.ruled && !c.penalties.iter().any(|p| matches!(p, inf::Penalty::Warning | inf::Penalty::Referral)) {
                m.commission_rulings += 1;
            }
            continue;
        }
        // The associations' cases are their own table (lane IF7).
        if matches!(c.forum, inf::Forum::Rules(Body::Association | Body::League)) {
            continue;
        }
        let k = match (s.stage, s.grade) {
            (Stage::Investigation, _) => 0,
            (Stage::Allegations, _) => 1,
            (Stage::Resolution, _) => 2,
            (Stage::Letter, _) | (Stage::Decided, Some(Grade::LevelIII | Grade::Secondary)) => 3,
            (Stage::Decided, _) => 4,
            (Stage::Closed, _) => 5,
        };
        m.stages[k] += 1;
        if k == 3
            && c.ruled
            && let (Some(o), Some(d)) = (c.opened, c.decided)
        {
            days += o.days_to(d) as f64;
            letters += 1;
        }
        if k != 4 {
            continue;
        }
        let one = matches!(s.grade, Some(Grade::LevelI | Grade::Major));
        let l = if one { 0 } else { 1 };
        let class = match s.class {
            Some(Class::Aggravated) => 0,
            Some(Class::Mitigated) => 2,
            _ => 1,
        };
        m.classes[l * 3 + class] += 1;
        let path = s.path.and_then(|p| match p {
            Path::Negotiated => Some(0),
            Path::Summary => Some(1),
            Path::Written => Some(2),
            Path::Hearing => Some(3),
            // The Commission's, not the NCAA's.
            Path::Accepted | Path::Arbiter => None,
        });
        if let Some(p) = path {
            m.paths[p] += 1;
        }
        if let (Some(o), Some(d)) = (c.opened, c.decided) {
            months += o.days_to(d) as f64 / 30.44;
            decided += 1;
            if let Some(p) = s.probation {
                prob[l].0 += d.days_to(p) as f64 / 365.25;
                prob[l].1 += 1;
            }
        }
        for p in &c.penalties {
            match p {
                inf::Penalty::ShowCause { years, .. } => {
                    sc[l].0 += *years as f64;
                    sc[l].1 += 1;
                }
                inf::Penalty::Suspension { .. } => m.suspensions += 1,
                inf::Penalty::Vacated { wins, .. } => m.vacated_wins += wins,
                inf::Penalty::Ineligible { .. } => m.ineligible += 1,
                inf::Penalty::Visits { .. } => m.visit_cuts += 1,
                inf::Penalty::Calls { .. } => m.call_bans += 1,
                _ => {}
            }
        }
    }
    let mean = |x: (f64, usize)| if x.1 > 0 { x.0 / x.1 as f64 } else { 0.0 };
    m.months_to_decision = mean((months, decided));
    m.days_to_letter = mean((days, letters));
    m.probation_years = [mean(prob[0]), mean(prob[1])];
    m.show_cause_by_level = [mean(sc[0]), mean(sc[1])];
    m
}

/// Lane IF2's rows: every act there has been, the ones let go with them
/// (`store::Gone`), by rule, level, who and era.
fn acts_of(w: &World) -> Measure {
    let acts = &w.infractions.acts;
    let gone =
        |f: &dyn Fn(&Gone) -> bool| w.infractions.gone.iter().filter(|g| f(g)).map(|g| g.n as usize).sum::<usize>();
    let mut by_rule: Vec<(&'static str, usize, usize, usize)> = Vec::new();
    for r in book::RULES {
        let mut row = (r.name, 0, 0, 0);
        for a in acts.iter().filter(|a| a.rule == r.id) {
            match a.at {
                inf::Org::Program(_) => row.1 += 1,
                inf::Org::Club(_) => row.2 += 1,
                inf::Org::School(_) => row.3 += 1,
            }
        }
        for g in w.infractions.gone.iter().filter(|g| g.rule == r.id) {
            match g.place {
                Place::DivisionOne | Place::College => row.1 += g.n as usize,
                Place::Club => row.2 += g.n as usize,
                Place::School => row.3 += g.n as usize,
            }
        }
        if row.1 + row.2 + row.3 > 0 {
            by_rule.push(row);
        }
    }
    let mut by_who = [0; WHO.len()];
    let mut by_era = [0; 4];
    for a in acts {
        by_who[who(&a.by)] += 1;
        if let inf::Org::Program(_) = a.at
            && let Some(e) = ERAS.iter().position(|&(_, from, to)| a.year >= from && a.year < to)
        {
            by_era[e] += 1;
        }
    }
    for g in &w.infractions.gone {
        by_who[g.by as usize] += g.n as usize;
        if matches!(g.place, Place::DivisionOne | Place::College)
            && let Some(e) = ERAS.iter().position(|&(_, from, to)| g.year >= from && g.year < to)
        {
            by_era[e] += g.n as usize;
        }
    }
    let d1 = |a: &inf::Act| matches!(a.at, inf::Org::Program(j) if matches!(w.programs.get(j).map(|p| p.division), Some(Division::FBS | Division::FCS)));
    Measure {
        by_rule,
        by_who,
        by_era,
        mistakes: acts.iter().filter(|a| !a.willful).count() + gone(&|g| !g.willful),
        willful: acts.iter().filter(|a| a.willful).count() + gone(&|g| g.willful),
        mistakes_d1: acts.iter().filter(|a| !a.willful && d1(a)).count()
            + gone(&|g| !g.willful && g.place == Place::DivisionOne),
        going: acts.iter().filter(|a| a.goes_on).count(),
        passed: w.infractions.passed.iter().map(|&(p, d)| (p.name(), d)).collect(),
        ..leads_of(w)
    }
}

/// Lane IF3's rows: who knew and who told.
fn leads_of(w: &World) -> Measure {
    use afm_engine::world::infractions::knowers;
    let acts = &w.infractions.acts;
    let leads = &w.infractions.leads;
    let known: Vec<usize> = acts.iter().filter(|a| a.date.is_some()).map(|a| knowers::knowers(a).len()).collect();
    let mut by_channel = [0; CHANNELS.len()];
    let mut tellers = [0; PARTS.len()];
    let mut months: Vec<i32> = Vec::new();
    let mut first: Vec<Option<Date>> = vec![None; acts.len()];
    for l in leads {
        by_channel[channel(l.channel)] += 1;
        tellers[part(l.part)] += 1;
        let k = l.act as usize;
        if k < acts.len() && first[k].is_none() {
            first[k] = Some(l.day);
            months.push(knowers::when(&acts[k]).days_to(l.day) / 30);
        }
    }
    months.sort_unstable();
    let today = w.today;
    let (mut serious_old, mut serious_out, mut mistakes_old, mut mistakes_out) = (0, 0, 0, 0);
    for (k, a) in acts.numbered().map(|(k, a)| (k as usize, a)) {
        if a.by == inf::Party::You || a.date.is_none() {
            continue;
        }
        let d = knowers::when(a);
        let out_in = |years: i32| first[k].is_some_and(|l| d.days_to(l) <= 365 * years);
        if a.willful && book::rule(a.rule).weight != book::Weight::Minor && d.days_to(today) >= 4 * 365 {
            serious_old += 1;
            serious_out += out_in(4) as usize;
        }
        if !a.willful && d.days_to(today) >= 365 {
            mistakes_old += 1;
            mistakes_out += out_in(1) as usize;
        }
    }
    // The ones let go never came out, and are older than either limit.
    for g in &w.infractions.gone {
        if !g.willful {
            mistakes_old += g.n as usize;
        } else if book::rule(g.rule).weight != book::Weight::Minor {
            serious_old += g.n as usize;
        }
    }
    Measure {
        knowers_per_act: if known.is_empty() { 0.0 } else { known.iter().sum::<usize>() as f64 / known.len() as f64 },
        leads: leads.len(),
        leads_by_channel: by_channel,
        tellers,
        months_to_lead: months.get(months.len() / 2).map_or(0.0, |&m| m as f64),
        serious_old,
        serious_out,
        mistakes_old,
        mistakes_out,
        ..offices_of(w)
    }
}

/// Lane IF4's rows: the offices and what the schools did with their leads.
fn offices_of(w: &World) -> Measure {
    use afm_engine::world::departments;
    use afm_engine::world::infractions::office;
    use afm_engine::world::people::Who;
    let mut m = Measure::default();
    let teams = (0..w.programs.len())
        .filter(|&j| w.programs[j].plays(w.year))
        .map(Who::Prog)
        .chain((0..w.clubs.len().min(w.nfl.len())).map(Who::Club));
    for who in teams {
        let o = office::of(w, who);
        if o.director.rating == 0 {
            continue;
        }
        let lvl = departments::level(w, who).min(5);
        m.offices[lvl] += 1;
        m.office_people[lvl] += o.people();
        m.office_director[lvl] += o.director.rating as f64;
    }
    for l in 0..6 {
        if m.offices[l] > 0 {
            m.office_people[l] /= m.offices[l] as f64;
            m.office_director[l] /= m.offices[l] as f64;
        }
    }
    for l in &w.infractions.leads {
        if l.channel == inf::Channel::Office {
            if l.teller.is_none() {
                m.office_found += 1;
            } else {
                m.office_told += 1;
            }
            match l.office {
                Some(inf::Verdict::Reported) => m.reported += 1,
                Some(inf::Verdict::Kept) => m.kept += 1,
                Some(inf::Verdict::Yours) => m.waiting += 1,
                None => {}
            }
        }
        if l.to_body() {
            m.to_body += 1;
            m.self_reported += (l.channel == inf::Channel::Office) as usize;
        }
    }
    m.cover_ups = w.infractions.acts.iter().filter(|a| a.covers.is_some()).count();
    m
}

fn f(v: &serde_json::Value, path: &[&str]) -> f64 {
    let mut x = v;
    for p in path {
        x = &x[*p];
    }
    x.as_f64().unwrap_or(f64::NAN)
}

/// The rule book on a day, body by body, with the NCAA's process.
pub fn book_text(d: Date) -> String {
    let mut s = String::new();
    let (y, m, dd) = d.parts();
    let _ = writeln!(s, "# The infractions rule book on {y}-{m:02}-{dd:02}\n");
    for body in Body::ALL {
        let rules: Vec<_> = book::in_force(body, d).collect();
        let _ = writeln!(s, "## {} ({} rules)", body.name(), rules.len());
        for r in rules {
            let enforced = if r.enforced(d) { "" } else { " [in force, not enforced]" };
            let pending: String = r.pending.iter().map(|p| format!(" [pending change {}]", p.item())).collect();
            let _ = writeln!(
                s,
                "- {} ({}): {}{enforced}{pending}. Binds {}. Moves up with {}.",
                r.name,
                r.grade(d).name(),
                r.cite,
                r.bound().join(", "),
                r.up.iter().map(|f| f.name()).collect::<Vec<_>>().join(", ")
            );
        }
        let _ = writeln!(s);
    }
    let p = book::process(d);
    let _ = writeln!(s, "## The NCAA's process");
    let yes = |b: bool| if b { "yes" } else { "no" };
    let _ = writeln!(s, "- levels I-III: {}; classes by the guidelines: {}", yes(p.levels), yes(p.classes));
    let _ =
        writeln!(s, "- negotiated resolution: {}; the selection step: {}", yes(p.negotiated), yes(p.selection_step));
    let _ = writeln!(
        s,
        "- a show-cause follows him to a new school: {}; suspensions cover the days between games: {}",
        yes(p.show_cause_follows),
        yes(p.suspension_between_games)
    );
    let _ = writeln!(
        s,
        "- exemplary cooperation lifts a postseason ban: {}; scholarships and bans become fines: {}; the Commission's desk: {}",
        yes(p.cooperation_lifts_ban),
        yes(p.house_conversions),
        yes(p.commission)
    );
    let _ = writeln!(
        s,
        "- resolutions guide later ones: {}; a neutral administrator: {}; time limit {} years",
        yes(p.resolutions_guide),
        yes(p.neutral_administrator),
        p.limit_years
    );
    let _ = writeln!(s, "\n## Pending changes (calendar topic 11, items 13-15; chances set in IF2 and IF5)");
    for c in book::Pending::ALL {
        let _ = writeln!(s, "- {}: {}", c.item(), c.name());
    }
    s
}

/// The days the book or the process changes, with what changes on each.
pub fn eras_text() -> String {
    let mut s = String::from("# The eras the hidden history runs through\n\n");
    for x in book::era_days() {
        let d = book::day(x);
        let before = Date(d.0 - 1);
        let mut what: Vec<String> = Vec::new();
        for r in book::RULES {
            if r.in_force(d) && !r.in_force(before) {
                what.push(format!("{} starts ({})", r.name, r.body.name()));
            }
            if !r.in_force(d) && r.in_force(before) {
                what.push(format!("{} ends ({})", r.name, r.body.name()));
            }
            if r.in_force(d) && !r.enforced(d) && r.enforced(before) {
                what.push(format!("{} no longer enforced", r.name));
            }
        }
        let (a, b) = (book::process(before), book::process(d));
        if a != b {
            what.push("the NCAA's process changes".to_string());
        }
        let _ = writeln!(s, "- {}-{:02}-{:02}: {}", x.0, x.1, x.2, what.join("; "));
    }
    s
}

/// The real targets, briefly.
pub fn real_text(r: &serde_json::Value) -> String {
    let mut s = String::from("# Real targets (data/real-world/infractions.json)\n\n");
    let c = &r["ncaa"]["calendar_2025"];
    let _ = writeln!(
        s,
        "- NCAA, calendar 2025: {} leads, {} Division I cases opened ({} closed without allegations), {} Level I and II resolutions, {} Division I Level III cases ({} in all divisions); self-reported {:.0}%.",
        f(c, &["leads"]),
        f(c, &["d1_cases_opened"]),
        f(c, &["d1_cases_closed_without_allegations"]),
        f(c, &["d1_level_i_ii_resolutions"]),
        f(c, &["d1_level_iii"]),
        f(c, &["all_divisions_level_iii"]),
        100.0 * f(c, &["self_reported_share"])
    );
    for (key, label) in [("annual_2023_24", "2023-24"), ("annual_2024_25", "2024-25")] {
        let a = &r["ncaa"][key];
        let l1 = &a["d1_by_level"]["level_i"];
        let l2 = &a["d1_by_level"]["level_ii"];
        let _ = writeln!(
            s,
            "- {label}: {} Division I decisions; Level I {} ({} aggravated, {} standard, {} mitigated), probation {:.1} years, show-cause {:.1}; Level II {} ({}, {}, {}), probation {:.1}, show-cause {:.1}; football {:.0}% of sports involved; Level III {}.",
            f(a, &["decisions", "d1"]),
            f(l1, &["decisions"]),
            f(l1, &["aggravated"]),
            f(l1, &["standard"]),
            f(l1, &["mitigated"]),
            f(l1, &["probation_years_avg"]),
            f(l1, &["show_cause_years_avg"]),
            f(l2, &["decisions"]),
            f(l2, &["aggravated"]),
            f(l2, &["standard"]),
            f(l2, &["mitigated"]),
            f(l2, &["probation_years_avg"]),
            f(l2, &["show_cause_years_avg"]),
            100.0 * f(a, &["sport_share", "football"]),
            f(a, &["level_iii", "processed"])
        );
    }
    let fb = &r["ncaa"]["football_cases_a_year"];
    let _ = writeln!(
        s,
        "- Football Level I, II and major decisions a year in all divisions: {:.1} (2023-24), {:.1} (2024-25).",
        f(fb, &["2023-24"]),
        f(fb, &["2024-25"])
    );
    let fbs = &r["ncaa"]["fbs_major_cases_2001_2010"];
    let _ = writeln!(
        s,
        "- FBS schools with a major case in 2001-2010 (every sport): {} of {}, {} with two.",
        f(fbs, &["with_a_major_case"]),
        f(fbs, &["fbs_schools"]),
        f(fbs, &["with_two"])
    );
    let _ = writeln!(s, "- Not yet pulled: {}", r["holes"].as_str().unwrap_or(""));
    s
}

/// A world's found cases beside the real ones.
pub fn world_text(m: &Measure, r: &serde_json::Value) -> String {
    let mut s = String::new();
    let years = (m.last_year - m.first_year).max(1) as f64;
    let _ = writeln!(s, "# The world's found cases, {}-{} ({} FBS programs now)\n", m.first_year, m.last_year, m.fbs);
    let _ = writeln!(s, "## NCAA cases by era (built: a rogue booster's payments found, FBS only)");
    for (name, from, to) in ERAS {
        let rows: Vec<&CaseRow> = m.cases.iter().filter(|c| c.year >= from && c.year < to).collect();
        let span = (to.min(m.last_year + 1) - from.max(m.first_year)).max(0);
        let per = if span > 0 { rows.len() as f64 / span as f64 } else { 0.0 };
        let _ = writeln!(s, "- {name}: {} cases in {span} years ({per:.2} a year)", rows.len());
    }
    let n = m.cases.len() as f64;
    let mean = |g: &dyn Fn(&CaseRow) -> f64| if n > 0.0 { m.cases.iter().map(g).sum::<f64>() / n } else { 0.0 };
    let sc: Vec<f64> = m.cases.iter().filter_map(|c| c.show_cause_years.map(|y| y as f64)).collect();
    let _ = writeln!(
        s,
        "- per case: ${:.0}K found, {:.1} scholarships, {:.0}% with a postseason ban, {:.0}% with a show-cause ({:.1} years on average, {} naming the head coach); {} yours",
        mean(&|c| c.money) / 1e3,
        mean(&|c| c.scholarships as f64),
        if n > 0.0 { 100.0 * m.cases.iter().filter(|c| c.postseason_years > 0).count() as f64 / n } else { 0.0 },
        if n > 0.0 { 100.0 * sc.len() as f64 / n } else { 0.0 },
        if sc.is_empty() { 0.0 } else { sc.iter().sum::<f64>() / sc.len() as f64 },
        m.cases.iter().filter(|c| c.head_coach).count(),
        m.cases.iter().filter(|c| c.yours).count()
    );
    let mut progs: Vec<usize> = m.cases.iter().map(|c| c.program).collect();
    progs.sort();
    let distinct = {
        let mut p = progs.clone();
        p.dedup();
        p.len()
    };
    let repeat = progs.windows(2).filter(|w| w[0] == w[1]).count();
    let _ = writeln!(s, "- programs with a case: {distinct}; repeat cases: {repeat}");
    let _ = writeln!(
        s,
        "- donors paying recruits now (hidden): {}; coaches ever shown cause: {} ({} still under one)",
        m.rogue_now, m.show_cause_ever, m.show_cause_running
    );
    let _ = writeln!(s, "\n## Acts the built pieces keep (your seat and the AI's C15)");
    let _ = writeln!(
        s,
        "- stars sold before the window: {} ({} ghost transfers), head coaches suspended for one: {}",
        m.sold, m.ghosts, m.ghost_suspensions
    );
    let _ = writeln!(s, "- transfers steered to your high school: {}", m.steered);
    let _ = writeln!(s, "- agents' first words: {} ({} leaked to the league)", m.first_words, m.league_cases);
    let _ = writeln!(s, "- your practice cases: {}", m.practice_cases);
    let _ = writeln!(
        s,
        "- the one store: {} acts ({} came out, {} still held), {} cases",
        m.acts, m.acts_out, m.acts_held, m.all_cases
    );
    let _ = writeln!(s, "\n## Acts people chose (lane IF2; hidden until found)");
    let _ = writeln!(
        s,
        "- {} willful, {} mistakes ({} at Division I programs, {:.1} a year); {} schemes still going",
        m.willful,
        m.mistakes,
        m.mistakes_d1,
        m.mistakes_d1 as f64 / years,
        m.going
    );
    for (name, college, nfl, hs) in &m.by_rule {
        let _ = writeln!(s, "- {name}: college {college}, NFL {nfl}, high school {hs}");
    }
    let who: Vec<String> =
        WHO.iter().zip(m.by_who).filter(|&(_, n)| n > 0).map(|(name, n)| format!("{name} {n}")).collect();
    let _ = writeln!(s, "- by who: {}", if who.is_empty() { "none".into() } else { who.join(", ") });
    for ((name, from, to), n) in ERAS.iter().zip(m.by_era) {
        let span = ((*to).min(m.last_year + 1) - (*from).max(m.first_year)).max(0);
        let per = if span > 0 { n as f64 / span as f64 } else { 0.0 };
        let _ = writeln!(s, "- college acts, {name}: {n} ({per:.1} a year)");
    }
    if m.passed.is_empty() {
        let _ = writeln!(s, "- pending changes passed: none");
    }
    for (name, d) in &m.passed {
        let (y, mo, dd) = d.parts();
        let _ = writeln!(s, "- passed: {name}, {y}-{mo:02}-{dd:02}");
    }
    let _ = writeln!(s, "\n## Who knew and who told (lane IF3)");
    let share = |a: usize, b: usize| if b > 0 { 100.0 * a as f64 / b as f64 } else { 0.0 };
    let _ = writeln!(
        s,
        "- {:.1} knowers an act; {} leads, the median {:.0} months after the act",
        m.knowers_per_act, m.leads, m.months_to_lead
    );
    let by: Vec<String> = CHANNELS
        .iter()
        .zip(m.leads_by_channel)
        .filter(|&(_, n)| n > 0)
        .map(|(name, n)| format!("{name} {n}"))
        .collect();
    let _ = writeln!(s, "- leads by channel: {}", if by.is_empty() { "none".into() } else { by.join(", ") });
    let by: Vec<String> =
        PARTS.iter().zip(m.tellers).filter(|&(_, n)| n > 0).map(|(name, n)| format!("{name} {n}")).collect();
    let _ = writeln!(s, "- who told: {}", if by.is_empty() { "none".into() } else { by.join(", ") });
    let _ = writeln!(
        s,
        "- willful Level I and II acts out within four years: {:.0}% of {}; mistakes out within a year: {:.0}% of {}",
        share(m.serious_out, m.serious_old),
        m.serious_old,
        share(m.mistakes_out, m.mistakes_old),
        m.mistakes_old
    );
    let _ = writeln!(s, "\n## The compliance offices (lane IF4)");
    for (l, name) in OFFICE_LEVELS.iter().enumerate() {
        if m.offices[l] > 0 {
            let _ = writeln!(
                s,
                "- {name}: {} offices, {:.1} people, director {:.1}",
                m.offices[l], m.office_people[l], m.office_director[l]
            );
        }
    }
    let _ = writeln!(
        s,
        "- leads to an office: {} it found itself, {} told to it; reported {}, sat on {}, waiting for you {}; cover-ups {}",
        m.office_found, m.office_told, m.reported, m.kept, m.waiting, m.cover_ups
    );
    let _ = writeln!(s, "\n## The college case (lane IF5)");
    let by: Vec<String> =
        STAGES.iter().zip(m.stages).filter(|&(_, n)| n > 0).map(|(name, n)| format!("{name} {n}")).collect();
    let _ = writeln!(s, "- NCAA cases: {}", if by.is_empty() { "none".into() } else { by.join(", ") });
    let _ = writeln!(
        s,
        "- Level I decided: {} aggravated, {} standard, {} mitigated; Level II: {}, {}, {}",
        m.classes[0], m.classes[1], m.classes[2], m.classes[3], m.classes[4], m.classes[5]
    );
    let by: Vec<String> =
        PATHS.iter().zip(m.paths).filter(|&(_, n)| n > 0).map(|(name, n)| format!("{name} {n}")).collect();
    let _ = writeln!(s, "- paths: {}", if by.is_empty() { "none".into() } else { by.join(", ") });
    let _ = writeln!(
        s,
        "- {:.1} months from opening to a Level I or II decision; {:.0} days to a Level III letter",
        m.months_to_decision, m.days_to_letter
    );
    let _ = writeln!(
        s,
        "- probation {:.1} years at Level I, {:.1} at Level II; show-cause {:.1} and {:.1}",
        m.probation_years[0], m.probation_years[1], m.show_cause_by_level[0], m.show_cause_by_level[1]
    );
    let _ = writeln!(
        s,
        "- head coaches suspended {}, wins vacated {}, players ruled out {}, visit cuts {}, call bans {}",
        m.suspensions, m.vacated_wins, m.ineligible, m.visit_cuts, m.call_bans
    );
    let _ = writeln!(
        s,
        "- the Commission: {} warning letters, {} referred to the NCAA, {} rulings of its own",
        m.warnings, m.referrals, m.commission_rulings
    );
    let _ = writeln!(
        s,
        "\n## Division I football at the NCAA by year (lane IF9)\n\n| year | leads (Level I or II breaks, to the NCAA) | investigations opened | closed, nothing proven | ended at Level III | Level III letters | Level I and II decided | Level I | show-causes | FBS programs banned |\n|---|---|---|---|---|---|---|---|---|---|"
    );
    for r in &m.years {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            r.year, r.leads, r.opened, r.closed, r.third, r.letters, r.decided, r.level_one, r.show_causes, r.banned
        );
    }
    let _ = writeln!(s, "\n## Beside real");
    let fb = &r["ncaa"]["football_cases_a_year"];
    let real_fb = (f(fb, &["2023-24"]) + f(fb, &["2024-25"])) / 2.0;
    let fbs = &r["ncaa"]["fbs_major_cases_2001_2010"];
    let real_share = f(fbs, &["with_a_major_case"]) / f(fbs, &["fbs_schools"]);
    let a = &r["ncaa"]["annual_2024_25"]["d1_by_level"];
    let _ = writeln!(
        s,
        "- football Level I and II decisions a year (all divisions): world {:.2} at FBS alone, real about {real_fb:.1}",
        n / years
    );
    let decade: Vec<usize> = m.cases.iter().filter(|c| (2001..=2010).contains(&c.year)).map(|c| c.program).collect();
    let mut d2 = decade.clone();
    d2.sort();
    d2.dedup();
    if m.first_year <= 2001 && m.last_year >= 2010 && m.fbs > 0 {
        let _ = writeln!(
            s,
            "- FBS programs with a case in 2001-2010: world {:.0}%, real {:.0}% (every sport, so real football is lower)",
            100.0 * d2.len() as f64 / m.fbs as f64,
            100.0 * real_share
        );
    } else {
        let _ = writeln!(s, "- FBS programs with a case in 2001-2010: the world's history doesn't cover it");
    }
    let _ = writeln!(
        s,
        "- show-cause years: world {:.1}, real Level I {:.1} and Level II {:.1} (2024-25)",
        if sc.is_empty() { 0.0 } else { sc.iter().sum::<f64>() / sc.len() as f64 },
        f(a, &["level_i", "show_cause_years_avg"]),
        f(a, &["level_ii", "show_cause_years_avg"])
    );
    let _ = writeln!(
        s,
        "- Level III slips a year: world {:.1} in Division I football (made, found or not), real {} found in Division I, every sport (2025)",
        m.mistakes_d1 as f64 / years,
        f(&r["ncaa"]["calendar_2025"], &["d1_level_iii"])
    );
    let _ = writeln!(
        s,
        "- self-reports: world {:.0}% of the leads that reached a body, real {:.0}% of possible violations self-reported (2025)",
        share(m.self_reported, m.to_body),
        100.0 * f(&r["ncaa"]["calendar_2025"], &["self_reported_share"])
    );
    let _ = writeln!(
        s,
        "- willful Level I and II acts out within four years: world {:.0}%, proposed about half (never countable in real life)",
        share(m.serious_out, m.serious_old)
    );
    let c25 = &r["ncaa"]["calendar_2025"];
    let l1 = (m.classes[0] + m.classes[1] + m.classes[2]) as f64;
    let l2 = (m.classes[3] + m.classes[4] + m.classes[5]) as f64;
    let _ = writeln!(
        s,
        "- Level I and II decisions a year, FBS and FCS with every rule (lane IF5): world {:.2}, real football about {real_fb:.1} in all divisions",
        (l1 + l2) / years
    );
    let negotiated = f(c25, &["d1_paths", "negotiated"]);
    let paths_real = negotiated
        + f(c25, &["d1_paths", "summary_disposition"])
        + f(c25, &["d1_paths", "written_record"])
        + f(c25, &["d1_paths", "contested_hearing"]);
    let _ = writeln!(
        s,
        "- negotiated: world {:.0}% of decisions with a path, real {:.0}% (Division I, 2025)",
        share(m.paths[0], m.paths.iter().sum()),
        100.0 * negotiated / paths_real.max(1.0)
    );
    let _ = writeln!(
        s,
        "- mitigated: world {:.0}% at Level I and {:.0}% at Level II, real {:.0}% and {:.0}% (2024-25)",
        share(m.classes[2], l1 as usize),
        share(m.classes[5], l2 as usize),
        100.0 * f(a, &["level_i", "mitigated"]) / f(a, &["level_i", "decisions"]).max(1.0),
        100.0 * f(a, &["level_ii", "mitigated"]) / f(a, &["level_ii", "decisions"]).max(1.0)
    );
    let _ = writeln!(
        s,
        "- probation: world {:.1} and {:.1} years, real {:.1} and {:.1}; show-cause world {:.1} and {:.1}",
        m.probation_years[0],
        m.probation_years[1],
        f(a, &["level_i", "probation_years_avg"]),
        f(a, &["level_ii", "probation_years_avg"]),
        m.show_cause_by_level[0],
        m.show_cause_by_level[1]
    );
    let sum = |g: &dyn Fn(&YearRow) -> usize| m.years.iter().map(g).sum::<usize>() as f64;
    let (opened, closed, third) = (sum(&|r| r.opened), sum(&|r| r.closed), sum(&|r| r.third));
    let _ = writeln!(
        s,
        "- investigations closed without Level I or II allegations: world {:.0}% in Division I football ({:.0}% nothing proven, {:.0}% sent on as Level III), real {:.0}% of Division I cases (2025, every sport)",
        if opened > 0.0 { 100.0 * (closed + third) / opened } else { 0.0 },
        if opened > 0.0 { 100.0 * closed / opened } else { 0.0 },
        if opened > 0.0 { 100.0 * third / opened } else { 0.0 },
        100.0 * f(c25, &["d1_cases_closed_without_allegations"]) / f(c25, &["d1_cases_opened"]).max(1.0)
    );
    let span = m.years.iter().filter(|r| r.opened + r.letters > 0).count().max(1) as f64;
    let _ = writeln!(
        s,
        "- Division I football a year: world {:.1} investigations opened, {:.1} Level I and II decisions, {:.1} FBS programs banned a season; real about 7 to 13 investigations (football's 9% to 17% of Division I's 75, 2025), 6 to 7 decisions in all divisions (2023-25), about 1 ban",
        opened / span,
        sum(&|r| r.decided) / span,
        sum(&|r| r.banned) / span
    );
    let _ = writeln!(
        s,
        "- days to a Level III letter: world {:.0}, real {:.0} (2024-25)",
        m.days_to_letter,
        f(&r["ncaa"]["annual_2024_25"]["level_iii"], &["days_avg"])
    );
    let _ = writeln!(
        s,
        "\nWhy: every rule broken is an act from the people the world keeps (lane IF2), each comes out through the men who know of it or the paper trail, the press, the law and a rival (IF3) and a school's office (IF4), and the NCAA runs each lead it takes up as a case (IF5). Since IF9 a body takes up about one outside lead in five, as the NCAA does; an investigation asks only about the men in it; an act pulled in on the thread needs proof of its own, and what a cover-up hid comes out with it; a player's own benefit or bet that no staff member knew of goes to reinstatement, not a case; a head coach seldom reports a break that landed him a player; and the NCAA's NIL recruiting cases stop at the February 2024 injunction. What is left over real comes mostly from the NIL and portal years' tampering and NIL deals set up by staff."
    );
    s.push_str(&schools_text(m));
    s.push_str(&clubs_text(m, r));
    s
}

/// What the review of a world's old rulings did (`case::review`): FBS
/// programs out of each postseason as ruled and as it stands, the year's
/// Level I and II decisions, and what still runs. Empty for a world that
/// had nothing to review.
pub fn review_text(w: &World) -> String {
    let mut s = String::new();
    let Some(r) = &w.infractions.reviewed else { return s };
    let on = r.on.map(|d| d.to_string()).unwrap_or_default();
    let _ = writeln!(s, "## Old rulings heard again on {on}");
    let _ = writeln!(
        s,
        "- {} rulings heard: {} set aside, {} cut, {} as they were; {} open cases closed",
        r.heard,
        r.set_aside,
        r.cut,
        r.heard - r.set_aside - r.cut,
        r.closed
    );
    let _ = writeln!(
        s,
        "- lifted: {} programs' postseason, {} programs' scholarships, {} coaches' show-cause orders",
        r.postseason.len(),
        r.scholarships.len(),
        r.show_causes
    );
    let power = |j: usize| w.programs[j].power_conference(w.year);
    let _ = writeln!(
        s,
        "- season: FBS programs out of the postseason as ruled (power), as it stands (power); FBS and FCS Level I and II decisions as ruled, as they stand"
    );
    for y in w.year - 6..=w.year + 3 {
        let mut out: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
        let mut decided = [0; 2];
        for c in &w.infractions.cases {
            let inf::Org::Program(j) = c.at else { continue };
            let div = w.programs[j].division;
            if div == Division::FBS {
                let given = c.review.as_ref().map_or(&c.penalties, |r| &r.given);
                for (k, v) in [given, &c.penalties].into_iter().enumerate() {
                    let hit = v.iter().any(|p| matches!(*p, inf::Penalty::Postseason { years, until } if until - (years as i32) < y && y <= until));
                    if hit && !out[k].contains(&j) {
                        out[k].push(j);
                    }
                }
            }
            if matches!(div, Division::FBS | Division::FCS)
                && c.forum == inf::Forum::Rules(Body::Ncaa)
                && c.ruled
                && c.decided.is_some_and(|d| d.year() == y)
                && c.steps.as_ref().is_some_and(|s| !matches!(s.grade, Some(Grade::LevelIII | Grade::Secondary)))
            {
                decided[0] += 1;
                decided[1] += !c.set_aside() as usize;
            }
        }
        let p = |v: &Vec<usize>| v.iter().filter(|&&j| power(j)).count();
        let _ = writeln!(
            s,
            "  - {y}: {} ({}), {} ({}); {}, {}",
            out[0].len(),
            p(&out[0]),
            out[1].len(),
            p(&out[1]),
            decided[0],
            decided[1]
        );
    }
    s
}

/// Every act, lead and case of a world as CSV rows in `dir` (lane IF9's
/// measure: `acts.csv`, `leads.csv`, `cases.csv`), for reading by year,
/// division and kind outside the tool. Only reads.
pub fn write_rows(w: &World, dir: &std::path::Path) -> std::io::Result<()> {
    use afm_engine::world::infractions::knowers;
    std::fs::create_dir_all(dir)?;
    let div = |o: inf::Org| match o {
        inf::Org::Program(j) => format!("{:?}", w.programs[j].division),
        inf::Org::Club(_) => "NFL".into(),
        inf::Org::School(_) => "HS".into(),
    };
    let place = |o: inf::Org| match o {
        inf::Org::Program(j) | inf::Org::Club(j) => j as i64,
        inf::Org::School(j) => j as i64,
    };
    let date = |d: Option<Date>| d.map(|d| d.to_string()).unwrap_or_default();
    let mut s = String::from(
        "act,rule,weight,year,date,div,place,by,willful,dollars,head,staff,knowers,out,case,goes_on,covers\n",
    );
    for (k, a) in w.infractions.acts.numbered() {
        let by = format!("{:?}", a.by);
        let by = by.split(['(', ' ', '{']).next().unwrap_or("");
        let _ = writeln!(
            s,
            "{k},{:?},{:?},{},{},{},{},{by},{},{:.0},{},{},{},{},{},{},{}",
            a.rule,
            book::rule(a.rule).weight,
            a.year,
            date(a.date),
            div(a.at),
            place(a.at),
            a.willful as u8,
            a.dollars,
            a.head.is_some() as u8,
            a.staff.is_some() as u8,
            knowers::knowers(a).len(),
            a.out.map(|c| format!("{c:?}")).unwrap_or_default(),
            a.case.map(|c| c as i64).unwrap_or(-1),
            a.goes_on as u8,
            a.covers.map(|c| c as i64).unwrap_or(-1),
        );
    }
    std::fs::write(dir.join("acts.csv"), s)?;
    let mut s = String::from("lead,act,day,channel,part,teller,to_body,taken_up,office\n");
    for (n, l) in w.infractions.leads.iter().enumerate() {
        let t = l.teller.map(|p| {
            let p = format!("{p:?}");
            p.split(['(', ' ', '{']).next().unwrap_or("").to_string()
        });
        let _ = writeln!(
            s,
            "{n},{},{},{:?},{},{},{},{},{}",
            l.act,
            l.day,
            l.channel,
            l.part.map(|p| format!("{p:?}")).unwrap_or_default(),
            t.unwrap_or_default(),
            l.to_body() as u8,
            knowers::taken_up(w, n, l) as u8,
            l.office.map(|v| format!("{v:?}")).unwrap_or_default(),
        );
    }
    std::fs::write(dir.join("leads.csv"), s)?;
    let mut s = String::from(
        "case,forum,div,place,year,opened,decided,ruled,channel,acts,stage,grade,class,path,charges,ban_years,ban_until,show_causes,yours\n",
    );
    for (c, x) in w.infractions.cases.iter().enumerate() {
        let st = x.steps.as_ref();
        let ban = x.penalties.iter().find_map(|p| match p {
            inf::Penalty::Postseason { years, until } => Some((*years, *until)),
            _ => None,
        });
        let _ = writeln!(
            s,
            "{c},{:?},{},{},{},{},{},{},{:?},{},{},{},{},{},{},{},{},{},{}",
            x.forum,
            div(x.at),
            place(x.at),
            x.year,
            date(x.opened),
            date(x.decided),
            x.ruled as u8,
            x.channel,
            x.acts.len(),
            st.map(|s| format!("{:?}", s.stage)).unwrap_or_default(),
            st.and_then(|s| s.grade).map(|g| format!("{g:?}")).unwrap_or_default(),
            st.and_then(|s| s.class).map(|g| format!("{g:?}")).unwrap_or_default(),
            st.and_then(|s| s.path).map(|g| format!("{g:?}")).unwrap_or_default(),
            st.map(|s| s.charges.iter().map(|r| format!("{r:?}")).collect::<Vec<_>>().join("+")).unwrap_or_default(),
            ban.map_or(0, |b| b.0),
            ban.map_or(-1, |b| b.1 as i64),
            x.penalties.iter().filter(|p| matches!(p, inf::Penalty::ShowCause { .. })).count(),
            x.yours as u8,
        );
    }
    std::fs::write(dir.join("cases.csv"), s)
}
