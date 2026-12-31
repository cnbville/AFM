//! Early entry (the early entrants lane, Cain 2026-11-14): whether an
//! underclassman leaves for the draft. He weighs where he hears he will go
//! against what keeps him in school, the way real draft advice frames it:
//! the slot's money and the clock to a second contract, his age and his
//! degree, his family's need, the NIL pay he would give up, how long his
//! position lasts in the league, a new head coach, and his own make-up.
//!
//! Each part is a term on the log-odds of going, so no single one decides
//! him: a projected first-rounder with big NIL pay still mostly goes, and
//! a fringe prospect goes only when several parts pull together. Real
//! targets: underclassmen entering (special eligibility plus degree
//! finishers) 128 in 2021, 100 in 2022, 82 in 2023, 70 in 2025 and 63 in
//! 2026; undrafted underclassmen fell from 28 in the 2021 draft to 5 in
//! 2024 (NFL announcements; CBS Sports, April 2025). Every size here is
//! proposed, not confirmed.

pub(crate) mod open;

use super::background::hardship;
use super::{Person, World};
use crate::player::Trait;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;

/// Log-odds of going by the round he hears, at the top of each round
/// (round 8: just past the last pick), for a third-year junior from an
/// average family with no NIL pay and no degree, before the rookie scale.
/// Past the draft the odds fall 1.5 a round more. Fitted with the other
/// parts to the real counts (see the module note; proposed, not confirmed).
const BY_ROUND: [f64; 8] = [3.0, 0.05, -0.85, -1.45, -2.05, -2.45, -2.85, -3.45];
const PAST_DRAFT: f64 = 1.5;

/// The share of a slot's rookie money a pick sees on average, by round
/// (undrafted last): first-rounders play out their deals, while about half
/// of day-three picks are gone by their third year (proposed, not
/// confirmed).
const KEEPS: [f64; 8] = [0.95, 0.85, 0.75, 0.65, 0.55, 0.5, 0.45, 0.3];

/// What NIL pay takes off the log-odds of going: the most it can, and the pay
/// against his slot ([`Facts::nil`]) that takes half of that.
///
/// Real draftable men hardly stayed for it: third-year men were 26 in 100
/// picks in the drafts of 2017 to 2020 and still 20 in those of 2023 to 2026,
/// about half a point of log-odds for a man paid three quarters of his slot.
/// Who stopped coming out were the men past the last pick, whose slot is
/// worth little beside what a school pays: 28 underclassmen went undrafted in
/// 2021 and 5 in 2024. The half stood at 0.3 until 2026-12-27, sized on the
/// NFL's lists, which leave out the fourth-year men with the COVID year in
/// hand while the world's count held them, so third-year men fell to 6 to 9
/// in 100 picks (`data/real-world/draft_years_out.json`). Proposed, not
/// confirmed.
const NIL_MOST: f64 = 4.5;
const NIL_HALF: f64 = 6.0;

/// Why he went, or why a good prospect stayed: the biggest part of his
/// choice, for his note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    Slot,
    Age,
    Degree,
    Family,
    Coach,
    Position,
    Drive,
    Nil,
    Young,
    Loyal,
    /// A cadet or midshipman: leaving after his second year he owes his
    /// service or his schooling's cost, and only a graduate is
    /// commissioned and can play on the reserve route.
    Service,
    // From here on only in Open development careers (`open`), but for his
    // coach's word.
    /// Sure he will go higher than they tell him.
    Sure,
    /// Wanting the league's money now.
    Money,
    /// A degree he cares for and hasn't finished.
    School,
    /// The season his team just had.
    Season,
    /// A season lost to an injury: it can end any day.
    Hurt,
    /// What his head coach told him (`scouting::own::stay_or_go`).
    Word,
}

impl Why {
    pub(crate) fn code(self) -> u8 {
        self as u8 + 1
    }
    pub(crate) fn from_code(c: u8) -> Option<Why> {
        use Why::*;
        [
            Slot, Age, Degree, Family, Coach, Position, Drive, Nil, Young, Loyal, Service, Sure, Money, School, Season,
            Hurt, Word,
        ]
        .get(c.checked_sub(1)? as usize)
        .copied()
    }
}

/// His lean: the chance he goes, and what weighs most on each side.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lean {
    pub chance: f64,
    pub go: Why,
    pub stay: Why,
}

impl Lean {
    /// From the log-odds of going and the parts that are his own.
    fn of(odds: f64, parts: &[(f64, Why)]) -> Lean {
        let top = |sign: f64| {
            parts.iter().filter(|x| x.0 * sign > 0.0).max_by(|a, b| (a.0 * sign).same_cmp(&(b.0 * sign))).map(|x| x.1)
        };
        Lean {
            chance: clamp(1.0 / (1.0 + (-odds).same_exp()), 0.0, 0.97),
            go: top(1.0).unwrap_or(Why::Slot),
            stay: top(-1.0).unwrap_or(Why::Slot),
        }
    }
    /// What weighed most in the choice he made, whichever way he leaned: a
    /// man who goes against his odds has a reason for that too.
    pub(crate) fn why_he(&self, goes: bool) -> Why {
        if goes { self.go } else { self.stay }
    }
}

/// What weighed most in the choice he made, in words, for the man himself
/// (`you`) or about him; none before he has weighed it.
pub(crate) fn reason(w: &World, i: usize, you: bool) -> Option<String> {
    let cal = &w.people[i].cal;
    Some(open::words(Why::from_code(cal.declare_why?)?, cal.declare_plan?, you))
}

/// Whether he chose to go, and the key of what weighed most, for the lines
/// that say so.
pub(crate) fn key(w: &World, i: usize) -> Option<(bool, String)> {
    let cal = &w.people[i].cal;
    Some((cal.declare_plan?, format!("{:?}", Why::from_code(cal.declare_why?)?).to_lowercase()))
}

/// What going is worth to him, the way an agent puts it: the era's rookie
/// deal in the middle of the round he hears, its guaranteed money (bonus
/// and guaranteed base) over the whole deal plus a year of the rest at the
/// share such picks see ([`KEEPS`]). A first-rounder's four guaranteed
/// years dwarf a year of NIL pay; a day-three pick's small bonus doesn't.
/// Past the draft, a year of an undrafted deal at the same odds.
fn slot_value(draft_year: i32, round: f64) -> f64 {
    use super::pro::money;
    if round >= 7.5 {
        return money::undrafted_terms(draft_year, 0.5).apy * KEEPS[7];
    }
    let r = round.round().clamp(1.0, 7.0) as u32;
    let pick = ((r as f64 - 0.5) * 32.0).round() as u32;
    let t = money::rookie_terms(draft_year, pick, r);
    let sure = clamp(t.bonus_share + t.base_guarantee, 0.0, 1.0);
    t.apy * (t.years as f64 * sure + (1.0 - sure) * KEEPS[r as usize - 1])
}

/// The log-odds of going from the round he hears (1.0 = the top of round
/// one, 8.0 = just past the last pick; continuous).
fn by_round(round: f64) -> f64 {
    along(&BY_ROUND, round)
}

/// The odds of `table` (one a round) at a round between two of its rows.
fn along(table: &[f64; 8], round: f64) -> f64 {
    if round >= 8.0 {
        return table[7] - PAST_DRAFT * (round - 8.0);
    }
    let r = round.max(1.0);
    let k = (r.floor() as usize).clamp(1, 7);
    let f = r - k as f64;
    table[k - 1] + (table[k] - table[k - 1]) * f
}

/// What he weighs, before the weights: kept apart so a trial can dump
/// them and the weights can be checked against real counts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facts {
    /// Where he hears he will go (1.0 the top pick, 8.0 just past the last).
    pub round: f64,
    /// Years since high school.
    pub years: f64,
    /// How sure he is of his degree: 1 done, a fourth-year man's chance to
    /// walk in May (`college::may_chance`), nothing for a third-year man.
    pub degree: f64,
    /// His family's need, 0-1.
    pub need: f64,
    /// NIL pay he would give up against what going is worth to him
    /// ([`slot_value`]; 0 before the NIL era).
    pub nil: f64,
    /// How far the rookie scale (2011 CBA) has set in: none before the 2012
    /// draft, a third in 2012, two thirds in 2013, all from 2014.
    pub scale: f64,
    pub pos: Position,
    pub new_coach: bool,
    pub ambition: f64,
    pub ego: f64,
    pub greed: f64,
    pub loyalty: f64,
}

/// What he weighs (see the module note).
pub(crate) fn facts(w: &World, p: &Person, round: f64, draft_year: i32) -> Facts {
    let t = &p.player.personality.traits;
    let nil = if super::ncaa::nil_era(draft_year - 1) && p.nil_income > 0.0 {
        super::sports_act::kept_income(w, p) / slot_value(draft_year, round).max(1.0)
    } else {
        0.0
    };
    Facts {
        round,
        years: (draft_year - p.class_of) as f64,
        degree: degree(w, p),
        need: 0.6 * hardship(&p.bg) + 0.4 * clamp(p.family.decider_wants.money * 3.0, 0.0, 1.0),
        nil,
        scale: clamp((draft_year - 2011) as f64 / 3.0, 0.0, 1.0),
        pos: p.cal.pro_position.unwrap_or(p.player.position),
        new_coach: p.college.is_some_and(|c| w.programs[c].hc_changed == w.year),
        ambition: t.z(Trait::Ambition),
        ego: t.z(Trait::Ego),
        greed: t.z(Trait::Greed),
        loyalty: t.z(Trait::Loyalty),
    }
}

/// How sure he is of his degree when he weighs it. A December graduate knows
/// it is coming, and a man in his fourth year is a spring from it: he trains
/// for the draft and finishes his last classes, or walks in May.
fn degree(w: &World, p: &Person) -> f64 {
    if p.cal.graduated || super::college::graduates_in_december(p, w.year, w.options.seed) {
        return 1.0;
    }
    super::college::may_chance(super::eligibility::school_year(p, w.year), p.bg.gpa)
}

/// The parts of his choice, each a term on the log-odds of going.
fn parts(f: &Facts) -> Vec<(f64, Why)> {
    let mut parts: Vec<(f64, Why)> = Vec::with_capacity(10);
    // The slot: first-rounders' money is life-changing; a fringe read
    // promises little.
    parts.push((by_round(f.round) - by_round(3.5), Why::Slot));
    // His age: a fourth-year player has less to gain from a year more and
    // more to lose on the clock to a second contract; a true junior can
    // still climb.
    parts.push((0.55 * clamp(f.years - 3.0, 0.0, 1.0) + 0.35 * clamp(f.years - 4.0, 0.0, 1.0), Why::Age));
    if f.years <= 3.0 && f.round > 2.5 {
        parts.push((-0.25, Why::Young));
    }
    // His degree: the promise to his family kept, nothing left to stay for
    // in school (a third of 2026's list were degree finishers).
    if f.degree > 0.0 {
        parts.push((0.6 * f.degree, Why::Degree));
    }
    // His family's need: a hard-up home, a decider who wants the money.
    parts.push((1.6 * (f.need - 0.35), Why::Family));
    // The NIL pay he would give up (from 2021; part B 11), against what
    // going is worth to him, more of it counting for less.
    if f.nil > 0.0 {
        parts.push((-NIL_MOST * f.nil / (f.nil + NIL_HALF), Why::Nil));
    }
    // His position: backs wear out young; a quarterback needs reps;
    // specialists are rarely drafted.
    let pos = match f.pos {
        Position::RB => 0.45,
        Position::QB => -0.3,
        Position::K | Position::P | Position::LS => -0.9,
        _ => 0.0,
    };
    parts.push((pos, Why::Position));
    // A new head coach: the staff that recruited him is gone.
    if f.new_coach {
        parts.push((0.4, Why::Coach));
    }
    // His make-up (section 6 topic 1): ambition and ego push him to go,
    // greed wants the money now, loyalty keeps him.
    parts.push((0.7 * f.ambition + 0.3 * f.ego + 0.25 * f.greed, Why::Drive));
    parts.push((-0.4 * f.loyalty, Why::Loyal));
    parts
}

/// An underclassman's chance to declare (T3.1): see the module note.
/// `round` is where he hears he will go: the December read, then the
/// advisory committee's grade or his agent's word.
pub(crate) fn lean(w: &World, p: &Person, round: f64, draft_year: i32) -> Lean {
    #[cfg(feature = "debug")]
    dump(p, &facts(w, p, round, draft_year), draft_year);
    choice(w, p, round, draft_year)
}

fn choice(w: &World, p: &Person, round: f64, draft_year: i32) -> Lean {
    // No academy underclassman leaves early: past his second year a cadet
    // who leaves owes enlisted service or his schooling's cost, and only a
    // graduate is commissioned and may take the reserve route.
    if p.college.is_some_and(|c| super::ncaa::service_academy(&w.programs[c])) {
        return Lean { chance: 0.0, go: Why::Service, stay: Why::Service };
    }
    let f = facts(w, p, round, draft_year);
    if w.open_development() { open::weigh(&f, &open::man(w, p)) } else { weigh(&f) }
}

/// The rookie scale (2011 CBA): a slotted four-year deal makes the second
/// contract the prize, and its clock starts on draft day. Real underclass
/// entrants went from about 40-55 a year before it to about 95-115 in
/// 2016-2021. A first-rounder went anyway. It pulls everybody alike, so it
/// is nobody's own reason.
fn clock(f: &Facts) -> f64 {
    if f.round >= 1.5 { 1.5 * f.scale } else { 0.0 }
}

/// His lean from what he weighs.
fn weigh(f: &Facts) -> Lean {
    let parts = parts(f);
    Lean::of(by_round(3.5) + clock(f) + parts.iter().map(|x| x.0).sum::<f64>(), &parts)
}

/// Where the men of a list, best first, would go in the draft: each one's
/// place on the draft's scale (1.0 the top pick, 8.0 just past the last)
/// among the men who will be in it, and the chance he is. Most good juniors
/// ahead of him go back to school, so a man's place in the draft is far
/// better than his place on the list of everyone who could come out; told
/// the second, too many good juniors stayed (2026-12-30, Open development
/// careers first, then every career).
pub(crate) fn places(w: &World, list: impl Iterator<Item = usize>, draft_year: i32, slots: f64) -> Vec<(f64, f64)> {
    let mut ahead = 0.0;
    list.map(|i| {
        let p = &w.people[i];
        let place = 1.0 + 7.0 * ahead / slots;
        let sure = p.stage == super::Stage::Declared || super::recruiting::exhausted(p, &w.programs, draft_year);
        let chance = if sure { 1.0 } else { choice(w, p, place, draft_year).chance };
        ahead += chance;
        (place, chance)
    })
    .collect()
}

/// The round a place on the draft's scale ([`places`]) stands for, among
/// `slots` picks; 8 past the last.
pub(crate) fn round_of(place: f64, slots: usize) -> u32 {
    let ahead = ((place - 1.0) / 7.0 * slots as f64).round() as usize;
    if ahead < slots { crate::career::draft_round(ahead as u32 + 1, slots as u32) } else { 8 }
}

/// Trial tooling: `AFM_ENTRY_DUMP=file` appends every lean's facts, one
/// line each, so the weights can be fitted against real counts offline.
#[cfg(feature = "debug")]
fn dump(p: &Person, f: &Facts, draft_year: i32) {
    use std::io::Write;
    let Ok(path) = std::env::var("AFM_ENTRY_DUMP") else { return };
    let Ok(mut out) = std::fs::OpenOptions::new().create(true).append(true).open(path) else { return };
    let _ = writeln!(
        out,
        "{draft_year},{},{:.3},{},{:.2},{:.3},{:.3},{},{:?},{},{:.2},{:.2},{:.2},{:.2},{}",
        p.player.id,
        f.round,
        f.years,
        f.degree,
        f.need,
        f.nil,
        (f.scale >= 1.0) as u8,
        f.pos,
        f.new_coach as u8,
        f.ambition,
        f.ego,
        f.greed,
        f.loyalty,
        p.cal.draft_read.map_or(0, |r| r.round),
    );
}

/// Everyone on December's board with a draftable read or near one, a row
/// each: what he is told, what he weighs and what he leans to
/// (`open_check`, trial tooling only).
pub fn rows(w: &World) -> Vec<String> {
    use super::{background, folk, recruiting};
    let draft_year = w.dates.declare_deadline.year();
    let slots = recruiting::read_slots(w) as f64;
    let mut men: Vec<(usize, super::DraftRead)> = (0..w.people.len())
        .filter(|&i| {
            matches!(w.people[i].stage, super::Stage::College | super::Stage::Declared)
                && draft_year - w.people[i].class_of >= 3
        })
        .filter_map(|i| w.people[i].cal.draft_read.map(|r| (i, r)))
        .collect();
    men.sort_by(|a, b| b.1.score.same_cmp(&a.1.score).then(a.0.cmp(&b.0)));
    let places = places(w, men.iter().map(|m| m.0), draft_year, slots);
    men.into_iter()
        .zip(places)
        .enumerate()
        .take(700)
        .map(|(k, ((i, r), (place, _)))| {
            let p = &w.people[i];
            let q = &p.player;
            let (t, m) = (&q.personality.traits, &q.personality);
            let f = facts(w, p, place, draft_year);
            let c = p.college.map(|c| &w.programs[c]);
            let last = c.and_then(|c| c.seasons.last());
            let close = p
                .college
                .and_then(|c| w.programs[c].head_coach)
                .and_then(|h| folk::bonds::bond(w, q.id, h))
                .map_or(0.0, |b| b.close);
            let wants = &p.family.own_wants;
            let numbers = [
                r.grade,
                q.overall(),
                f.degree,
                f.need,
                f.nil,
                background::hardship(&p.bg),
                p.bg.gpa,
                p.bg.stability,
                p.mood as f64,
                p.trust as f64,
                close as f64,
                wants.money,
                wants.academics,
                wants.development,
                wants.prestige,
                m.work_ethic,
                m.coachability,
                m.competitiveness,
                m.love_of_game,
            ];
            let numbers: Vec<String> = numbers.iter().map(|v| format!("{v:.2}")).collect();
            format!(
                "{draft_year},{},{},{},{},{},{},{place:.2},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                q.id,
                q.position,
                draft_year - p.class_of,
                c.map_or("none", |c| c.division.name()),
                u8::from(!recruiting::exhausted(p, &w.programs, draft_year)),
                k + 1,
                p.cal.advisory.unwrap_or(0),
                p.cal.declare_plan.map_or(-1, i32::from),
                p.cal.declare_why.unwrap_or(0),
                last.map_or(0, |s| s.wins),
                last.map_or(0, |s| s.losses),
                p.roads.injury_seasons,
                p.college_snaps,
                u8::from(f.new_coach),
                t.ambition,
                t.loyalty,
                t.greed,
                t.temper,
                t.ego,
                t.professionalism,
                t.adaptability,
                numbers.join(",")
            )
        })
        .collect()
}

/// The columns of [`rows`].
pub const COLUMNS: &str = "year,id,pos,out,division,left,rank,place,advisory,plan,why,wins,losses,hurt,snaps,new_coach,\
    ambition,loyalty,greed,temper,ego,professionalism,adaptability,grade,overall,degree,need,nil,hardship,gpa,\
    stability,mood,trust,close,w_money,w_academics,w_development,w_prestige,work_ethic,coachability,\
    competitiveness,love";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slot_falls_smoothly() {
        let mut last = f64::INFINITY;
        for k in 0..=40 {
            let r = 1.0 + k as f64 * 0.25;
            let v = by_round(r);
            assert!(v < last, "{r}: {v}");
            last = v;
        }
        assert!((by_round(1.0) - BY_ROUND[0]).abs() < 1e-9);
        assert!((by_round(8.0) - BY_ROUND[7]).abs() < 1e-9);
    }

    fn junior(round: f64) -> Facts {
        Facts {
            round,
            years: 3.0,
            degree: 0.0,
            need: 0.35,
            nil: 0.0,
            scale: 1.0,
            pos: Position::WR,
            new_coach: false,
            ambition: 0.0,
            ego: 0.0,
            greed: 0.0,
            loyalty: 0.0,
        }
    }

    #[test]
    fn the_parts_pull_the_right_way() {
        // A fourth-year projected first-rounder goes even with $2M of NIL
        // pay against his slot's guaranteed $20M; a fringe true junior paid
        // to stay stays.
        let star = Facts { years: 4.0, nil: 0.1, ..junior(1.3) };
        assert!(weigh(&star).chance > 0.75, "{:?}", weigh(&star));
        let fringe = Facts { nil: 3.0, ..junior(8.0) };
        assert!(weigh(&fringe).chance < 0.05, "{:?}", weigh(&fringe));
        // The pay a third-round junior usually turns down costs his going
        // about a tenth; the pay an undrafted one does, most of it.
        let share = |f: Facts| weigh(&f).chance / weigh(&Facts { nil: 0.0, ..f }).chance;
        assert!((0.8..0.97).contains(&share(Facts { nil: 0.45, ..junior(3.0) })));
        assert!(share(fringe) < 0.35, "{}", share(fringe));
        // Each pull raises his chance on its own.
        let mid = junior(4.5);
        let base = weigh(&mid).chance;
        for more in [
            Facts { years: 4.0, ..mid },
            Facts { degree: 0.6, ..mid },
            Facts { need: 0.8, ..mid },
            Facts { pos: Position::RB, ..mid },
            Facts { new_coach: true, ..mid },
            Facts { ambition: 0.6, ..mid },
        ] {
            assert!(weigh(&more).chance > base, "{more:?}");
        }
        for less in [Facts { nil: 0.3, ..mid }, Facts { loyalty: 0.6, ..mid }, Facts { scale: 0.0, ..mid }] {
            assert!(weigh(&less).chance < base, "{less:?}");
        }
    }

    #[test]
    fn his_reason_is_for_the_choice_he_made() {
        // Paid three times his slot, he most likely stays; the one in twenty
        // like him who goes doesn't go for the pay he gives up.
        let f = Facts { nil: 3.0, ambition: 0.4, ..junior(8.0) };
        let x = weigh(&f);
        assert!(x.chance < 0.1, "{x:?}");
        assert_eq!((x.why_he(true), x.why_he(false)), (Why::Drive, Why::Slot));
        let paid = weigh(&Facts { nil: 3.0, ambition: 0.4, ..junior(4.0) });
        assert_eq!((paid.why_he(true), paid.why_he(false)), (Why::Drive, Why::Nil));
        // A likely first-rounder who stays all the same: his ties, not the
        // slot he turns down.
        let star = weigh(&Facts { loyalty: 0.6, ..junior(1.2) });
        assert!(star.chance > 0.8, "{star:?}");
        assert_eq!((star.why_he(true), star.why_he(false)), (Why::Slot, Why::Loyal));
        // The second contract's clock pulls everybody alike: it moves his
        // odds and is never what he names.
        let before = weigh(&Facts { scale: 0.0, ..f });
        assert!(x.chance > before.chance);
        assert_eq!(x.go, before.go);
    }

    #[test]
    fn the_round_he_hears_counts_the_men_who_will_be_there() {
        use crate::world::{Stage, recruiting};
        for open in [false, true] {
            let mut w = crate::tests::legacy::seat("college");
            if open {
                w.start_open_development();
            }
            recruiting::draft_reads(&mut w);
            let draft_year = w.year + 1;
            let slots = recruiting::read_slots(&w);
            let mut men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].cal.draft_read.is_some()).collect();
            let score = |i: usize| w.people[i].cal.draft_read.unwrap().score;
            men.sort_by(|&a, &b| score(b).same_cmp(&score(a)).then(a.cmp(&b)));
            let left = |i: usize| !recruiting::exhausted(&w.people[i], &w.programs, draft_year);
            assert!(men.iter().any(|&i| left(i)) && men.iter().any(|&i| !left(i)), "{}", men.len());
            let places = places(&w, men.iter().copied(), draft_year, slots as f64);
            let mut ahead = 0.0;
            for (&i, &(place, there)) in men.iter().zip(&places) {
                assert!((place - (1.0 + 7.0 * ahead / slots as f64)).abs() < 1e-9);
                assert!(left(i) || there == 1.0);
                ahead += there;
                // He is told that round, and his reason is his own side's.
                let p = &w.people[i];
                assert_eq!(p.cal.draft_read.unwrap().round, round_of(place, slots));
                if left(i) {
                    let x = choice(&w, p, place, draft_year);
                    let goes = p.cal.declare_plan.unwrap();
                    assert_eq!(p.cal.declare_why, Some(x.why_he(goes).code()));
                }
            }
            assert!(ahead < men.len() as f64, "nobody is expected back");
            // Once everybody left on the list is in, each counts whole.
            for &i in &men {
                w.people[i].stage = Stage::Declared;
            }
            let set = super::places(&w, men.iter().copied(), draft_year, slots as f64);
            for (k, x) in set.iter().enumerate() {
                assert!((x.0 - (1.0 + 7.0 * k as f64 / slots as f64)).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn reasons_round_trip() {
        for c in 1..=17u8 {
            assert_eq!(Why::from_code(c).unwrap().code(), c);
        }
        assert!(Why::from_code(0).is_none());
    }
}
