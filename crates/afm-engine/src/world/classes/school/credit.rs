//! Credit for a class a high schooler wasn't at. Before, nobody lost any: a
//! boy who skipped a third of his senior year still graduated on time and
//! qualified on 16 core courses.
//!
//! - **Whose rule** (`Law`, `rule`). Three states set one for every school:
//!   Texas (Education Code 25.092: no credit under 90% of the days a class
//!   meets, whatever the reason; from 75% he can win it back on a plan the
//!   principal approves), Louisiana (Bulletin 741: 7,515 of a course's 7,965
//!   minutes, with absences for extenuating circumstances left out) and South
//!   Carolina (Regulation 43-274: over ten days a year only the absences the
//!   district approves). Nevada (NRS 392.122) and Tennessee (State Board
//!   policy 6.200) have every board set its own, Washington calls it
//!   discipline and has none, and everywhere else the school board decides.
//! - **What boards set** (`BOARDS`). Of 65,651 Arkansas freshmen's districts
//!   most allow ten unexcused absences a semester, some as few as two and as
//!   many as fifteen, and many say nothing about credit at all (Morris,
//!   McKenzie and Vernon 2023). Ten is Alabama's and Oklahoma City's usual
//!   number too, eight North Carolina's and New Jersey's, five Montgomery
//!   County's in Maryland, where 4% to 19% of students lost credit in the
//!   spring of 2008 before the board gave the rule up.
//! - **It is counted class by class**: a day on his record is a whole day
//!   half the time and else a class or two, mostly the same one (`WORST`,
//!   `REST`), so he loses one class long before he loses them all.
//! - **He is told first** (`Look::letter`): a letter home at two
//!   thirds of what he may miss and another once he is past it, which get him
//!   back to class some (`nudge`), with his head coach told beside his family. After that
//!   he can make the hours up on Saturdays and after school (`sits_down`),
//!   and when the semester ends the attendance committee hears him (`close`).
//!   Few come out of it without credit: a federal review of one district
//!   found two students in a year and none the next, and in Washington, DC,
//!   937 of 2,758 graduates of 2017 had their diplomas against its
//!   attendance or recovery rules.
//! - **Winning it back** (`win_back`): the class again at night, online or in
//!   the summer. 76% passed in a classroom and 66% online (Chicago's
//!   algebra trial, 1,224 freshmen). A senior's counselor signs him up for
//!   all of it, on his own pace online, before the caps are handed out.
//! - **What it costs him** until he has: his state association asks for five
//!   classes passed the semester before, Texas for five credits a year, and
//!   North Carolina that he was there for 85% of it (`opening`); he can't
//!   graduate with his class (`graduation`), so a senior who enrolled early
//!   stays home (`stays`), and a signee is short of the NCAA's 16 core
//!   courses (`qualify::certify`).
//!
//! Every team's boys follow the same rule. What a boy owes is kept with the
//! world's people (`Folk::school_credit`), not on a million boys. North
//! Carolina's athletes graduated at 99.6% (1994-97), so few ever fail to.
//! The sizes are Claude's, proposed, not confirmed.

use std::collections::{BTreeMap, HashMap};

use rayon::prelude::*;

use super::{School, term, year};
use crate::calendar::Date;
use crate::player::Trait;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::folk::Team;
use crate::world::folk::cast::{self, CastRef, Role};
use crate::world::grades::TermKind;
use crate::world::season::{key_normal, key_uniform};
use crate::world::{Person, Stage, World, recruiting};

/// The days a class meets in a semester.
const MEETS: f64 = 88.0;
/// Classes in a high schooler's day, and how many of them are core courses.
pub const CLASSES: u8 = 7;
const CORE: u8 = 4;
/// How often a day on his record took him out of the class he skips most,
/// and out of each of the others.
const WORST: f64 = 0.8;
const REST: f64 = 0.575;
/// The share of days an athlete is absent for any other reason: 5% to 6% in
/// all (Malkus and Hollon 2026) less what he skips; and how far boys differ,
/// on a log scale.
const OTHER: f64 = 0.026;
const OTHER_SPREAD: f64 = 0.9;

/// Who decides whether a class he missed too often still counts.
enum Law {
    /// The state, for every school.
    State(Rule),
    /// Each school board, at this share of the schools.
    Board(f64),
}

/// How much of a class he may miss and still get credit for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    /// The meetings of a class he may miss in a semester.
    pub may: f64,
    /// How much an absence for any other reason counts beside a skipped one.
    pub other: f64,
    /// Set by the state.
    pub state: bool,
}

/// The share of the other states' boards that tie credit to attendance.
const SOME: f64 = 0.6;

fn law(code: &str) -> Law {
    let state = |share: f64, other: f64| Law::State(Rule { may: share * MEETS, other, state: true });
    match code {
        "TX" => state(0.10, 1.0),
        "LA" => state(1.0 - 7515.0 / 7965.0, 0.5),
        "SC" => state(10.0 / 180.0, 0.0),
        "NV" | "TN" => Law::Board(1.0),
        "WA" => Law::Board(0.0),
        _ => Law::Board(SOME),
    }
}

/// The unexcused absences in a semester boards draw the line at, and how
/// many of them (of 1) draw it there or lower.
const BOARDS: [(f64, f64); 4] = [(5.0, 0.15), (8.0, 0.30), (10.0, 0.90), (15.0, 1.0)];

/// The rule at a high school: its state's, or its own board's.
pub fn rule(w: &World, h: usize) -> Option<Rule> {
    match law(super::code(w, h)?) {
        Law::State(r) => Some(r),
        Law::Board(share) => {
            let seed = w.options.seed as u64 ^ 0xB0A2_D000;
            if key_uniform(seed, h as u64) >= share {
                return None;
            }
            let u = key_uniform(seed ^ 0x11, h as u64);
            let may = BOARDS.iter().find(|x| u < x.1).map_or(10.0, |x| x.0);
            Some(Rule { may, other: 0.0, state: false })
        }
    }
}

/// What a boy owes, and what he did about it this semester.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(from = "Row", into = "Row")]
pub struct Credit {
    /// The semester `made` is for.
    term: i16,
    /// Hours of class he has made up in it.
    made: u8,
    /// Semesters of a core course, and of any other, he has no credit for.
    pub core: u8,
    pub other: u8,
    /// The semester that ended last, and how many of its classes he still
    /// has no credit for.
    lost_in: i16,
    lost: u8,
    /// The last semester he was there for under 85% of.
    away_in: i16,
}

/// How a file holds it.
type Row = (i16, u8, u8, u8, i16, u8, i16);

impl From<Row> for Credit {
    fn from((term, made, core, other, lost_in, lost, away_in): Row) -> Credit {
        Credit { term, made, core, other, lost_in, lost, away_in }
    }
}

impl From<Credit> for Row {
    fn from(c: Credit) -> Row {
        (c.term, c.made, c.core, c.other, c.lost_in, c.lost, c.away_in)
    }
}

impl Credit {
    /// Classes he has no credit for.
    pub fn owes(&self) -> u8 {
        self.core + self.other
    }

    /// Classes that keep him from his diploma: every core course, and the
    /// electives past what a full load leaves to spare (28 credits taken,
    /// 24 asked for by most states).
    fn short(&self) -> u8 {
        self.core + self.other.saturating_sub(SPARE)
    }

    #[cfg(test)]
    pub(crate) fn owing(core: u8, other: u8) -> Credit {
        Credit { core, other, ..Credit::default() }
    }
}
const SPARE: u8 = 4;

/// Where a boy stands this semester.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// The meetings of the class he misses most he has missed, of those he
    /// may.
    pub gone: f64,
    pub may: f64,
    /// Hours past it, over his classes, and the hours of them made up.
    pub hours: f64,
    pub made: f64,
    /// Hours past it in the class he misses most, and in each other one.
    over: [f64; 2],
}

/// The share of what he may miss that brings the first letter.
const CLOSE: f64 = 2.0 / 3.0;

impl Look {
    /// The letters home so far: one with two thirds of what he may miss gone,
    /// one past it.
    pub fn letter(&self) -> u8 {
        u8::from(self.gone >= CLOSE * self.may) + u8::from(self.over[0] > 0.0)
    }

    /// Hours he still has to make up.
    pub fn left(&self) -> f64 {
        (self.hours - self.made).max(0.0)
    }

    /// The classes he gets no credit for as it stands, core and other. His
    /// hours go to the classes he needs the fewest in first, core courses
    /// before the rest; `core` is whether the one he skips most is one.
    fn lost(&self, core: bool) -> (u8, u8) {
        let [worst, each] = self.over;
        let (mut made, mut kept) = (self.made, 0u8);
        let rest = CLASSES - 1;
        if each > 0.0 {
            kept = ((made / each) as u8).min(rest);
            made -= f64::from(kept) * each;
        }
        let first = worst > 0.0 && made < worst;
        let of_core = CORE - u8::from(core);
        let (mut a, mut b) = (0, 0);
        if each > 0.0 {
            a = of_core.saturating_sub(kept);
            b = rest - of_core - kept.saturating_sub(of_core);
        }
        if first {
            if core { a += 1 } else { b += 1 }
        }
        (a, b)
    }
}

fn key(w_seed: u32, t: i16) -> u64 {
    w_seed as u64 ^ (t as u64 & 0xFFFF) << 40 ^ 0xC2ED_1700
}

/// What a record comes to under a rule, `made` hours made up.
fn read(r: &School, id: u32, rule: Rule, made: u8, seed: u32) -> Look {
    let missed = f64::from(r.missed);
    let other = rule.other * f64::from(r.days) * away(id, r.term, seed);
    let gone = |x: f64| x * missed + other;
    let over = |x: f64| (gone(x) - rule.may).max(0.0).ceil();
    let over = [over(WORST), over(REST)];
    Look {
        gone: gone(WORST),
        may: rule.may,
        hours: over[0] + f64::from(CLASSES - 1) * over[1],
        made: made.into(),
        over,
    }
}

/// The share of his days he is absent for any other reason that semester.
fn away(id: u32, t: i16, seed: u32) -> f64 {
    let z = key_normal(key(seed, t), u64::from(id));
    OTHER * (OTHER_SPREAD * z - OTHER_SPREAD * OTHER_SPREAD / 2.0).same_exp()
}

/// Whether the class he skips most is a core course.
fn worst_is_core(id: u32, t: i16, seed: u32) -> bool {
    key_uniform(key(seed, t) ^ 0x5C, u64::from(id)) < f64::from(CORE) / f64::from(CLASSES)
}

/// Where a boy stands this semester, for his page and his coach. None at a
/// school with no rule, and out of a semester.
pub fn look(w: &World, p: &Person) -> Option<Look> {
    let r = &p.cal.hs_going;
    super::super::now(w, p)?;
    let rule = rule(w, p.hs)?;
    let made = w.folk.school_credit.get(&p.player.id).filter(|c| c.term == r.term).map_or(0, |c| c.made);
    Some(read(r, p.player.id, rule, made, w.options.seed))
}

/// What he owes from semesters behind him.
pub fn owed(w: &World, id: u32) -> Option<Credit> {
    w.folk.school_credit.get(&id).filter(|c| c.owes() > 0).copied()
}

/// What a letter home does to how often he skips, on a log scale: updates on
/// the days missed cut the absences of 28,080 Philadelphia students (Rogers
/// and Feller 2018), and past the line it is his credit, his season and his
/// diploma, more to a boy who cares about them.
const LETTER: f64 = 0.1;
const PAST: f64 = 0.35;

pub(super) fn nudge(p: &Person, r: &School, rule: Option<Rule>, seed: u32) -> f64 {
    let Some(rule) = rule.filter(|_| r.days > 0) else { return 0.0 };
    match read(r, p.player.id, rule, 0, seed).letter() {
        0 => 0.0,
        1 => -LETTER,
        _ => -LETTER - PAST * cares(p),
    }
}

/// How much school, his season and his diploma are to him, 1 for a usual boy.
fn cares(p: &Person) -> f64 {
    let t = &p.player.personality;
    let x = 0.06 * (t.work_ethic - 10.0)
        + 0.04 * (t.traits.get(Trait::Professionalism) - 10.0)
        + 0.04 * (t.love_of_game - 10.0);
    clamp(1.0 + x, 0.3, 1.8)
}

/// An afternoon of tutoring and a Saturday morning: hours made up in a week.
const SITTING: u8 = 5;
/// How often a usual boy goes, and what moves it: how much he cares, what
/// his head coach does about class (`heed`), and the college staffs after
/// him.
const SITS_DOWN: f64 = 0.45;

fn sits_down(p: &Person, pull: f64, wanted: f64) -> f64 {
    clamp(SITS_DOWN * cares(p) - 0.3 * pull + 0.3 * wanted, 0.05, 0.95)
}

/// How often a usual committee lets a boy off who made up nothing.
const LET_OFF: f64 = 0.75;

/// How often the committee gives him credit all the same: more for the hours
/// he did make up and for trouble at home, less for a boy who missed a
/// quarter of his days (Texas lets no plan reach him), a little more for a
/// senior with his diploma on it, and `strict`, 0 to 1, is the committee.
fn let_off(look: &Look, trouble: f64, missed: f64, strict: f64, senior: bool) -> f64 {
    let made = look.made / look.hours.max(1.0);
    let far = if missed > 0.25 { 0.35 } else { 0.0 };
    let cap = if senior { 0.1 } else { 0.0 };
    clamp(LET_OFF + 0.3 * made + trouble + cap - far - 0.4 * (strict - 0.5), 0.02, 0.97)
}

/// He takes a class again, a senior nearly always, and passes it.
const AGAIN: f64 = 0.6;
const SENIOR_AGAIN: f64 = 0.95;
const PASSES: f64 = 0.71;
/// Classes he can take again beside a semester's own, a senior online at
/// his own pace, and in a summer.
const AT_NIGHT: u8 = 2;
const SENIOR_NIGHTS: u8 = 6;
const IN_SUMMER: u8 = 3;

/// Tries at the classes he owes, core courses first. Returns how many he won
/// back.
fn win_back(c: &mut Credit, tries: u8, chance: f64, seed: u64, id: u32) -> u8 {
    let mut won = 0;
    for k in 0..tries.min(c.owes()) {
        if key_uniform(seed ^ u64::from(k) << 8, u64::from(id)) < chance {
            if c.core > 0 {
                c.core -= 1
            } else {
                c.other -= 1
            }
            won += 1;
        }
    }
    c.lost = c.lost.saturating_sub(won);
    won
}

/// He passed one he owed in summer school (`classes::summers`).
pub(in crate::world::classes) fn regain(w: &mut World, id: u32) {
    let Some(c) = w.folk.school_credit.get_mut(&id).filter(|c| c.owes() > 0) else { return };
    win_back(c, 1, 1.0, 0, id);
    w.log.hs_credit_back += 1;
}

/// What happened to a boy on a Monday.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct News {
    i: usize,
    c: Credit,
    /// The letter that went home today.
    letter: u8,
    look: Look,
    /// A semester closed: classes he lost credit for, and whether the
    /// committee let him off.
    lost: u8,
    pardoned: bool,
    /// Classes won back.
    won: u8,
    /// A senior's last semester closed.
    done: bool,
}

/// Monday: the hours made up last week, the letters home, and the semesters
/// that closed, before the week ahead is rolled (`school::week`).
/// `now` is the semester in session by state, `pulls` what each boy's
/// coaches do about class.
pub(super) fn week(
    w: &mut World,
    monday: Date,
    rules: &[Option<Rule>],
    now: &[Option<i16>],
    pulls: &[(f64, f64)],
    homes: &HashMap<u32, f64>,
) {
    let world: &World = w;
    let state: Vec<usize> = world.high_schools.iter().map(|h| h.state).collect();
    let news: Vec<News> = world
        .people
        .par_iter()
        .enumerate()
        .filter(|(_, p)| p.stage == Stage::HighSchool && p.cal.hs_going.days > 0)
        .filter_map(|(i, p)| {
            let r = &p.cal.hs_going;
            let on = now[*state.get(p.hs)?];
            let pull = pulls.get(i).map_or(0.0, |x| x.0);
            let home = homes.get(&p.player.id).copied().unwrap_or(0.0);
            if on == Some(r.term) {
                sitting(world, i, rules[p.hs]?, pull, monday)
            } else if !last(p) || on.is_some() || r.monday.days_to(monday) <= 7 {
                close(world, i, rules[p.hs], pull, home)
            } else {
                None
            }
        })
        .collect();
    land(w, news, monday);
    // The summer's classes, before any state's season starts.
    let day = monday.parts().2;
    if monday.month() == 7 && (18..25).contains(&day) {
        summer(w, monday);
    }
}

/// His record is of the last semester of high school.
fn last(p: &Person) -> bool {
    let (season, kind) = p.cal.hs_going.semester();
    kind != TermKind::Fall && year(p, season) == 3
}

/// A boy's week behind him: the letter it brought, and the hours he made up.
fn sitting(w: &World, i: usize, rule: Rule, pull: f64, monday: Date) -> Option<News> {
    let p = &w.people[i];
    let (r, id, seed) = (&p.cal.hs_going, p.player.id, w.options.seed);
    if r.monday.days_to(monday) != 7 {
        return None;
    }
    let old = w.folk.school_credit.get(&id).copied().unwrap_or_default();
    let mut c = if old.term == r.term { old } else { Credit { term: r.term, made: 0, ..old } };
    let look = read(r, id, rule, c.made, seed);
    let new = look.letter();
    if new == 0 {
        return None;
    }
    let week = super::super::WEEK;
    let before = School { missed: r.missed - r.class[0].count_ones() as u8, days: r.days.saturating_sub(week), ..*r };
    let letter = if new > read(&before, id, rule, 0, seed).letter() { new } else { 0 };
    let mut news = News { i, letter, look, ..News::default() };
    // The letter goes home first; the hours start the week after.
    if look.left() > 0.0 && letter == 0 {
        let wanted = recruiting::pursued(&w.programs, p);
        let u = key_uniform(key(seed, r.term) ^ (monday.0 as u64 & 0xFFFF) << 8 ^ 0x5A, u64::from(id));
        if u < sits_down(p, pull, wanted) {
            c.made = c.made.saturating_add(SITTING);
        }
    }
    if c == old && letter == 0 {
        return None;
    }
    news.c = c;
    Some(news)
}

/// His semester is over: the attendance committee hears a boy still short,
/// and one who owes classes from before took some again at night.
fn close(w: &World, i: usize, rule: Option<Rule>, pull: f64, home: f64) -> Option<News> {
    let p = &w.people[i];
    let (r, id, seed) = (&p.cal.hs_going, p.player.id, w.options.seed);
    let old = w.folk.school_credit.get(&id).copied();
    // Heard already, before his state's last week was behind it.
    if old.is_some_and(|c| c.lost_in == r.term) {
        return None;
    }
    let gone = f64::from(r.missed) / f64::from(r.days.max(1));
    let made = old.filter(|c| c.term == r.term).map_or(0, |c| c.made);
    let look = rule.map(|x| read(r, id, x, made, seed)).unwrap_or_default();
    // North Carolina counts the days, credit or not.
    let few = super::code(w, p.hs) == Some("NC") && gone * WHOLE + away(id, r.term, seed) > THERE;
    if old.is_none() && look.left() == 0.0 && !few {
        return None;
    }
    let mut c = old.unwrap_or_default();
    let mut news = News { i, look, done: last(p), ..News::default() };
    let k = key(seed, r.term);
    // At night, beside the semester that just ended.
    let senior = year(p, r.semester().0) == 3;
    let (again, nights) = if senior { (SENIOR_AGAIN, SENIOR_NIGHTS) } else { (AGAIN, AT_NIGHT) };
    let wanted = recruiting::pursued(&w.programs, p);
    let chance = clamp(again * cares(p) + 0.3 * wanted - 0.2 * pull, 0.1, 0.95) * PASSES;
    news.won = win_back(&mut c, nights, chance, k ^ 0x91, id);
    if look.left() > 0.0 {
        let strict = key_uniform(seed as u64 ^ 0x57_21C7, p.hs as u64);
        if key_uniform(k ^ 0xC0, u64::from(id)) < let_off(&look, -home, gone, strict, senior) {
            news.pardoned = true;
        } else {
            let (core, other) = look.lost(worst_is_core(id, r.term, seed));
            news.lost = core + other;
            (c.core, c.other) = (c.core.saturating_add(core), c.other.saturating_add(other));
        }
    }
    (c.lost_in, c.lost) = (r.term, news.lost);
    if news.done {
        // What he has just lost, before the caps are handed out.
        news.won += win_back(&mut c, nights, chance, k ^ 0x92, id);
    }
    if few {
        c.away_in = r.term;
    }
    (c.term, c.made) = (r.term, 0);
    news.c = c;
    Some(news)
}

/// A day on his record he wasn't at school for at all, and the most North
/// Carolina's athletes may be absent for the semester before.
const WHOLE: f64 = 0.5;
const THERE: f64 = 0.15;

/// Writes a Monday's news: what each boy owes, the year's counts, his notes
/// and the memo to your desk.
fn land(w: &mut World, news: Vec<News>, d: Date) {
    let mine = Team::run(w);
    let mut memo: BTreeMap<u8, Vec<String>> = BTreeMap::new();
    for n in news {
        let (id, hs) = (w.people[n.i].player.id, w.people[n.i].hs);
        if n.c.owes() == 0 && n.c.made == 0 && n.c.away_in == 0 {
            w.folk.school_credit.remove(&id);
        } else {
            w.folk.school_credit.insert(id, n.c);
        }
        w.log.hs_credit_over += u32::from(n.letter == 2);
        w.log.hs_credit_let += u32::from(n.pardoned);
        w.log.hs_credit_lost += u32::from(n.lost > 0);
        w.log.hs_credit_back += u32::from(n.won > 0);
        let name = w.people[n.i].name.clone();
        if n.lost > 0 {
            let p = &mut w.people[n.i];
            let age = p.row_age();
            p.note(format!("Lost credit for {} at {age}: he had missed too much class.", classes(n.lost)));
        }
        if n.done && n.c.short() > 0 {
            w.log.hs_not_graduated += 1;
            let p = &mut w.people[n.i];
            let age = p.row_age();
            p.note(format!(
                "Didn't graduate with his class at {age}: {} short of credit for class he missed.",
                classes(n.c.short())
            ));
        }
        // Your own boys, and the ones coming to your college.
        let yours = mine == Some(Team::High(hs));
        let coming = !yours
            && w.people[n.i]
                .cal
                .signed
                .map(|s| s.program)
                .or(w.people[n.i].cal.commit.map(|x| x.0))
                .is_some_and(|c| mine == Some(Team::College(c)));
        if !yours && !coming {
            continue;
        }
        let look = &n.look;
        let mut say = |k: u8, s: String| memo.entry(k).or_default().push(s);
        match n.letter {
            1 if yours => say(1, format!("{name} ({} of {})", look.gone.floor(), look.may.floor())),
            2 if yours => say(0, format!("{name} ({} to make up)", hours(look.left()))),
            2 => say(5, name.clone()),
            _ => {}
        }
        if n.lost > 0 {
            let end = if n.done && n.c.short() > 0 { ", so he doesn't graduate with his class" } else { "" };
            say(2, format!("{name} ({}{end})", classes(n.lost)));
        } else if n.pardoned && yours {
            say(3, name.clone());
        }
        if n.won > 0 {
            say(4, format!("{name} ({})", classes(n.won)));
        }
    }
    post(w, mine, memo, d);
}

/// Your January enrollees who stay at their high schools until June, the
/// credits they need first (`stays`).
pub(crate) fn stayed(w: &mut World, names: Vec<String>) {
    let (mine, d) = (Team::run(w), w.today);
    if !names.is_empty() {
        post(w, mine, BTreeMap::from([(6, names)]), d);
    }
}

fn classes(n: u8) -> String {
    if n == 1 { "1 class".into() } else { format!("{n} classes") }
}

fn hours(x: f64) -> String {
    let n = x.ceil() as u32;
    if n == 1 { "1 hour".into() } else { format!("{n} hours") }
}

/// The memo: who is close to the line, past it, and what the semester's end
/// or the summer brought.
fn post(w: &mut World, mine: Option<Team>, memo: BTreeMap<u8, Vec<String>>, d: Date) {
    let Some(team) = mine.filter(|_| !memo.is_empty()) else { return };
    let says = |k: u8| memo.get(&k).map(|v| crate::world::legacy::and_list(v));
    let mut body = Vec::new();
    if let Some(v) = says(0) {
        body.push(format!(
            "Past what they may miss, so they get no credit for a class until they make the hours up on Saturdays and after school: {v}. The attendance committee hears whoever is still short when the semester ends."
        ));
    }
    if let Some(v) = says(5) {
        body.push(format!(
            "Coming to you, and past what his high school lets him miss: {v}. He loses credit unless he makes the hours up, and he needs it to graduate and qualify."
        ));
    }
    if let Some(v) = says(1) {
        body.push(format!(
            "Close to losing credit, by the days missed in the class each one misses most: {v}. A word from you now is worth more than one in the last week."
        ));
    }
    if let Some(v) = says(2) {
        body.push(format!(
            "Lost credit for class they missed: {v}. They can take it again at night, online or in the summer."
        ));
    }
    if let Some(v) = says(3) {
        body.push(format!("Short on days, but the attendance committee gave them credit: {v}."));
    }
    if let Some(v) = says(6) {
        body.push(format!(
            "Not enrolling in January: {v}. He is short of credit for class he missed, so he can't graduate early. He finishes the year at his high school and comes in June."
        ));
    }
    if let Some(v) = says(4) {
        body.push(format!("Won back credit they had lost: {v}."));
    }
    use crate::world::desk::Head;
    use crate::world::storylines::credit;
    let tag = format!("class-credit-{}", d.0);
    let subject = "Class credit and attendance".to_string();
    if !cast::has(w, team, Role::Academic) {
        crate::world::legacy::memo(w, &tag, subject, body);
        return;
    }
    let c = cast::get(w, CastRef::new(team, Role::Academic, 0));
    let mut m = credit::mail(w, &tag, Head::Memo, c.name.clone(), c.title.clone(), subject);
    m.body = body;
    m.sign = c.name.clone();
    credit::send(w, m);
}

/// The summer: classes taken again, before his state's season starts. The
/// boys who left high school take what they owed with them.
fn summer(w: &mut World, monday: Date) {
    let seed = key(w.options.seed, term(monday.year() - 1, TermKind::Summer)) ^ 0x50;
    let all: Vec<(u32, Credit)> = w.folk.school_credit.iter().map(|(k, c)| (*k, *c)).collect();
    let mut news = Vec::new();
    for (id, mut c) in all {
        let Some(i) = w.person_at(id).filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool && p.class_of > monday.year()
        }) else {
            w.folk.school_credit.remove(&id);
            continue;
        };
        if c.owes() == 0 {
            continue;
        }
        let p = &w.people[i];
        let chance = clamp(AGAIN * cares(p) + 0.3 * recruiting::pursued(&w.programs, p), 0.1, 0.95) * PASSES;
        let won = win_back(&mut c, IN_SUMMER, chance, seed, id);
        if won > 0 {
            news.push(News { i, c, won, ..News::default() });
        }
    }
    land(w, news, monday);
}

/// Classes of seven he may have failed the semester before and still play:
/// state associations ask for five passed. Texas asks for five credits a
/// year of the seven he takes.
const MAY_FAIL: u8 = 2;
const MAY_FAIL_TX: u8 = 4;

/// The day a state's season starts: a boy who lost too much credit in the
/// spring and hasn't won it back sits it out, and in North Carolina one who
/// was there for under 85% of it. The boys, by school, and why.
pub(crate) fn opening(w: &World, s: usize) -> Vec<(usize, usize, &'static str)> {
    if w.folk.school_credit.is_empty() {
        return Vec::new();
    }
    let texas = w.states[s].code == "TX";
    let spring = term(w.year - 1, TermKind::Spring);
    let mut out = Vec::new();
    for &h in &w.states[s].schools {
        for &i in &w.high_schools[h].roster {
            let Some(c) = w.folk.school_credit.get(&w.people[i].player.id) else { continue };
            let short = if texas { c.owes() > MAY_FAIL_TX } else { c.lost_in == spring && c.lost > MAY_FAIL };
            if short {
                out.push((h, i, "the credits he lost for missing class"));
            } else if c.away_in == spring && w.states[s].code == "NC" {
                out.push((h, i, "the state's 85% attendance rule"));
            }
        }
    }
    out
}

/// A senior who signed to enroll in January owes classes: he can't graduate
/// early, so he finishes the year at home.
pub(crate) fn stays(w: &World, i: usize) -> bool {
    owed(w, w.people[i].player.id).is_some_and(|c| c.short() > 0)
}

/// Core courses short, for the college staffs with his transcript.
pub fn courses_owed(w: &World, id: u32) -> u32 {
    owed(w, id).map_or(0, |c| u32::from(c.short().div_ceil(2)))
}

/// Core courses a senior who signed is still short of on the day his final
/// transcript is read: two semesters are a course.
pub(crate) fn graduation(w: &mut World, i: usize) -> u8 {
    let p = &w.people[i];
    // His state's last day was this week: it hasn't closed on a Monday yet.
    if p.cal.hs_going.days > 0 && last(p) && p.cal.hs_going.monday.days_to(w.today) < 7 {
        let home = crate::training::hours::home_of(w, p.player.id, w.today);
        let news = close(w, i, rule(w, p.hs), 0.0, home);
        let d = w.today;
        land(w, news.into_iter().collect(), d);
    }
    owed(w, w.people[i].player.id).map_or(0, |c| c.short().div_ceil(2))
}

/// His class credit in words, for his page: this semester against the rule,
/// and what he owes. Each with whether it is a worry.
pub fn words(w: &World, p: &Person) -> Vec<(String, Option<bool>)> {
    let mut v = Vec::new();
    if let Some(l) = look(w, p) {
        let r = rule(w, p.hs).unwrap_or(Rule { may: l.may, other: 0.0, state: false });
        let who = if r.state { "his state" } else { "his school board" };
        let every = if r.other > 0.0 { ", whatever the reason" } else { "" };
        let line = format!(
            "He has missed {} of the {} days {who} lets him miss a class in a semester{every}",
            l.gone.floor(),
            l.may.floor()
        );
        v.push(match (l.letter(), l.left()) {
            (0, _) => (line, Some(true)),
            (1, _) => (format!("{line}: close to losing credit for it"), Some(false)),
            (_, x) if x > 0.0 => (
                format!(
                    "{line}: no credit unless he makes up {} on Saturdays and after school before the semester ends",
                    hours(x)
                ),
                Some(false),
            ),
            _ => (format!("{line}, and has made up the hours past it"), Some(true)),
        });
    }
    if let Some(c) = owed(w, p.player.id) {
        let end =
            if c.short() > 0 { "he needs it to graduate and to qualify for college" } else { "he can still graduate" };
        v.push((format!("No credit for {} he missed too much of: {end}", classes(c.owes())), Some(false)));
    }
    v
}
