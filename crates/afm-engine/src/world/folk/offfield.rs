//! Off-field trouble below the NFL, night by night (people gaps 3 and 15,
//! 2026-12-22, thread "Spread college trouble over the year").
//!
//! Before, the season's growth step rolled a whole year of college and high
//! school trouble at once, on fall camp's first day (736 of 736 college
//! cases fell on 5 August), and the season's start then listed every man in
//! trouble as out with nothing that ever took him off. So a DUI cost twelve
//! games at every school, whatever you had ruled, and what your team rules
//! do to the chance of it was a number on a screen that no roll read.
//!
//! Now:
//!
//! - **The roll** (`night`) runs each night over every college, high school
//!   and prep player, at the same yearly rates and on the same makeup, home
//!   and school as before, spread over the year by what each kind of
//!   trouble needs (`Kind::shape`): arrests peak in May to July, grades and
//!   fights at school need school, a team rule breaks most in camp and the
//!   season. His head coach's team rules move it (`rules_factor`).
//! - **A matter** (`Matter`) stays on file for a year: `Person::incident`
//!   and `PersonCal::trouble` mean "in trouble in the past year".
//! - **The ruling** reads what he did (`ruling`). A police matter or a team
//!   rule is his head coach's: yours comes to you, another coach answers by
//!   his discipline, the record and who the player is. Academic misconduct,
//!   a failed test, gambling and benefits are ruled on by the NCAA or his
//!   school, for your players too.
//! - **The games owed** (`Owed`) go down only when his team plays, so "sit
//!   him for the next game" costs exactly the next game, in October or in
//!   February. The rows every team's games read (`Folk::out`,
//!   `Folk::ai_out`) follow it.
//!
//! Every size is Claude's, proposed, not confirmed. Sources: SEC arrests
//! over five years, 30.4% in May to July (Saturday Down South, 2016); a
//! failed test that suspends costs 10% to 30% of a season at most big
//! conference schools (AP, 2015); the NCAA's 2023 gambling guideline (30%
//! of a season) and its one-year ban for a failed NCAA test. How it works:
//! `docs/reference/how-it-works/people.md`, "Off-field trouble".

use std::collections::{BTreeMap, HashSet};

use rayon::prelude::*;

use super::Team;
use super::rules::{self, RuleKind};
use crate::calendar::{Date, Level, Loudness};
use crate::player::{DevelopmentEvent, Trait};
use crate::rng::clamp;
use crate::world::people::Who as Dept;
use crate::world::season::key_uniform;
use crate::world::{Stage, World, background};

/// The college roll's base a year before his personality, background and
/// the program. College players are a steadier group than high schoolers
/// (more work ethic and professionalism, less temper), so the class model's
/// 3% base came out at about 2.5% of college players a year (the book read
/// 2.0%: the dismissed leave college); 3.6% gives the design's 3%, measured
/// on a full world (minor bug 112; proposed, not confirmed: no national
/// college rate is on file).
const COLLEGE: f64 = 0.036;
const HIGH_SCHOOL: f64 = 0.012;
const PREP: f64 = 0.01;

/// Days a matter stays on file.
const ON_FILE: i32 = 365;
/// A dismissed high schooler is off his team this long (`rules::dismiss`).
const DISMISSED_DAYS: i32 = 200;
/// Games owed at camp that make a season one he mostly misses.
pub(crate) const LONG: u8 = 6;
/// A rule broken in the spring or the summer costs no game at another
/// team: its next one is further off than this.
const NEAR_DAYS: i32 = 45;

/// What he did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    Fight,
    Drugs,
    Dui,
    Academic,
    Theft,
    FailedTest,
    TeamRules,
    Gambling,
    Benefits,
    SchoolFight,
    Grades,
    Arrest,
}

impl Kind {
    pub const ALL: [Kind; 12] = [
        Kind::Fight,
        Kind::Drugs,
        Kind::Dui,
        Kind::Academic,
        Kind::Theft,
        Kind::FailedTest,
        Kind::TeamRules,
        Kind::Gambling,
        Kind::Benefits,
        Kind::SchoolFight,
        Kind::Grades,
        Kind::Arrest,
    ];

    /// As his story and the courts word it.
    pub fn words(self) -> &'static str {
        match self {
            Kind::Fight => "an arrest after a fight",
            Kind::Drugs => "a marijuana or drug case",
            Kind::Dui => "a DUI",
            Kind::Academic => "academic misconduct",
            Kind::Theft => "a theft case",
            Kind::FailedTest => "a failed drug test",
            Kind::TeamRules => "a team rules violation",
            Kind::Gambling => "a gambling case",
            Kind::Benefits => "an NCAA benefits case",
            Kind::SchoolFight => "a fight at school",
            Kind::Grades => "failing grades",
            Kind::Arrest => "an arrest",
        }
    }

    /// A matter for the police: his coach rules on it.
    pub fn police(self) -> bool {
        matches!(self, Kind::Fight | Kind::Drugs | Kind::Dui | Kind::Theft | Kind::Arrest)
    }

    /// The share of a level's trouble (topic 7's mix; proposed, not
    /// confirmed: no national data).
    fn mix(college: bool, nil: bool) -> &'static [(Kind, f64)] {
        const NIL: [(Kind, f64); 8] = [
            (Kind::Fight, 0.24),
            (Kind::Drugs, 0.2),
            (Kind::Dui, 0.12),
            (Kind::Academic, 0.12),
            (Kind::Theft, 0.08),
            (Kind::FailedTest, 0.08),
            (Kind::TeamRules, 0.1),
            (Kind::Gambling, 0.06),
        ];
        const BEFORE: [(Kind, f64); 8] = [
            (Kind::Fight, 0.24),
            (Kind::Drugs, 0.2),
            (Kind::Dui, 0.12),
            (Kind::Academic, 0.12),
            (Kind::Theft, 0.08),
            (Kind::FailedTest, 0.08),
            (Kind::TeamRules, 0.1),
            (Kind::Benefits, 0.06),
        ];
        const SCHOOL: [(Kind, f64); 4] =
            [(Kind::SchoolFight, 0.35), (Kind::Grades, 0.3), (Kind::TeamRules, 0.2), (Kind::Arrest, 0.15)];
        match (college, nil) {
            (true, true) => &NIL,
            (true, false) => &BEFORE,
            _ => &SCHOOL,
        }
    }

    /// How likely this kind is in each month beside its yearly average
    /// (January first), before `shape` makes the year average 1.
    fn months(self) -> [f64; 12] {
        match self {
            // 30.4% of SEC arrests fall in the 92 days of May to July: 1.21
            // times the year's rate. The season holds men to a schedule
            // (0.8); the rest of the year makes up the difference.
            Kind::Fight | Kind::Drugs | Kind::Dui | Kind::Theft | Kind::Arrest => {
                [1.03, 1.03, 1.03, 1.03, 1.21, 1.21, 1.21, 1.03, 0.8, 0.8, 0.8, 0.8]
            }
            // Papers and exams: in term, most at its end.
            Kind::Academic => [0.7, 1.3, 1.4, 1.7, 0.9, 0.3, 0.3, 0.4, 1.1, 1.3, 1.5, 1.1],
            // Tested all year, most as the team reports and before bowls.
            Kind::FailedTest => [1.0, 1.0, 1.1, 1.1, 0.7, 0.8, 0.8, 1.6, 1.0, 0.9, 0.9, 1.3],
            // The team's rules count most when the team is together.
            Kind::TeamRules => [0.7, 0.8, 1.1, 1.1, 0.5, 0.6, 0.7, 1.9, 1.3, 1.2, 1.2, 0.9],
            Kind::Gambling | Kind::Benefits => [1.0; 12],
            // School is out from June to the middle of August.
            Kind::SchoolFight => [1.2, 1.3, 1.3, 1.3, 1.1, 0.0, 0.0, 0.6, 1.4, 1.4, 1.3, 0.9],
            Kind::Grades => [1.4, 1.0, 1.4, 1.0, 1.0, 0.0, 0.0, 0.0, 1.2, 2.0, 1.4, 1.2],
        }
    }

    /// How likely this kind is on a day beside the year's average day; the
    /// year averages 1.
    pub fn shape(self, d: Date) -> f64 {
        const DAYS: [f64; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
        let m = self.months();
        let mean = m.iter().zip(DAYS).map(|(x, n)| x * n).sum::<f64>() / 365.25;
        m[d.parts().1 as usize - 1] / mean
    }

    /// How often his coach sends him off the team for it, before the
    /// coach's own discipline (the whole mix comes to the 30% the class
    /// model has always used).
    fn dismissed(self) -> f64 {
        match self {
            Kind::Fight | Kind::Theft => 0.5,
            Kind::TeamRules => 0.35,
            Kind::Gambling => 0.3,
            Kind::Drugs => 0.25,
            Kind::Dui | Kind::Academic | Kind::FailedTest => 0.15,
            Kind::Benefits => 0.1,
            Kind::SchoolFight | Kind::Grades | Kind::Arrest => 0.0,
        }
    }

    /// How often a dismissal over it closes most schools' doors to him
    /// (about the 35% the portal drew for every dismissal).
    pub(crate) fn serious(self) -> f64 {
        match self {
            Kind::Fight => 0.7,
            Kind::Theft => 0.6,
            Kind::Gambling => 0.3,
            Kind::Academic => 0.2,
            Kind::Drugs => 0.15,
            Kind::Dui | Kind::FailedTest | Kind::TeamRules | Kind::Benefits => 0.1,
            Kind::SchoolFight | Kind::Grades | Kind::Arrest => 0.0,
        }
    }
}

/// A man's trouble, on file for a year.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Matter {
    pub day: Date,
    /// None: from before the file, its kind only in his story.
    pub kind: Option<Kind>,
    pub team: Option<Team>,
    /// Games ruled the night of it (none while it waits for your ruling).
    pub games: u8,
    /// The day his school sends him off the team: decided, not yet out.
    pub dismiss_on: Option<Date>,
}

/// Games a man still sits, counted down as his team plays them.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Owed {
    pub id: u32,
    pub team: Team,
    /// Games his coach gave him: they end with his time on the team.
    pub games: u8,
    /// Games the NCAA or his school's own policy gave him, served first; in
    /// college they go with him to his next school.
    pub ruled: u8,
    /// Off the team for good: he plays again at his next school.
    pub off: bool,
    /// The first day whose games count.
    pub from: Date,
    /// The last day of his row in `Folk::out` or `Folk::ai_out`: the day of
    /// the last game he owes, or a guess until it is on the schedule.
    pub until: Date,
    /// Your player's row in words (empty at another team).
    pub why: String,
}

impl Owed {
    pub fn left(&self) -> u8 {
        self.games.saturating_add(self.ruled)
    }
}

/// The matters of the past year and the games still owed (one per world).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    /// 1 once the world has run a night on this file; 0 is a save from
    /// before it, cleaned on load (`after_load`).
    pub rev: u8,
    pub matters: BTreeMap<u32, Matter>,
    /// By id, a man at most once.
    pub owed: Vec<Owed>,
}

impl Book {
    pub fn is_empty(&self) -> bool {
        self.rev == 0 && self.matters.is_empty() && self.owed.is_empty()
    }

    /// His place in `owed`, or where it would go.
    fn at(&self, id: u32) -> Result<usize, usize> {
        self.owed.binary_search_by_key(&id, |x| x.id)
    }
}

/// The games a man still owes, if any.
pub fn owed(w: &World, id: u32) -> Option<&Owed> {
    let b = &w.folk.offfield;
    b.at(id).ok().map(|k| &b.owed[k])
}

/// Why a player isn't playing by a ruling, or while he waits on yours, in a
/// few words for his status (none for a family leave, a rest or an injury).
pub fn status(w: &World, id: u32) -> Option<String> {
    let yours = w.folk.out.iter().find(|x| x.0 == id && x.1 >= w.today);
    if yours.is_none() && w.folk.ai_out.get(&id).is_none_or(|&d| d < w.today) {
        return None;
    }
    if let Some(x) = owed(w, id) {
        if x.off {
            return Some("Dismissed from the team".into());
        }
        let games = crate::world::news::count(x.left() as u32, "game");
        return Some(if x.games == 0 { format!("Ineligible, {games}") } else { format!("Suspended, {games}") });
    }
    if let Some(x) = yours {
        return super::podium::short(&x.2).map(Into::into);
    }
    Some(if rules::is_dismissed(w, id, w.today) { "Dismissed from the team" } else { "Suspended" }.into())
}

/// His matter as a staff hands it over: what he did, when, and what was
/// ruled. None once a year has passed.
pub(crate) fn handover(w: &World, id: u32) -> Option<String> {
    let m = w.folk.offfield.matters.get(&id)?;
    let what = m.kind.map_or("trouble off the field", Kind::words);
    let ruled = match (m.dismiss_on, m.games) {
        (Some(_), _) => "sent off the team".to_string(),
        (None, 0) => "no games given".to_string(),
        (None, n) => {
            let left = owed(w, id).map_or(0, Owed::left).min(n);
            let games = crate::world::news::count(n as u32, "game");
            if left > 0 { format!("out {games}, {left} still to sit") } else { format!("sat {games}") }
        }
    };
    Some(format!("{what} on {}: {ruled}", crate::calendar::text::date_words_year(m.day)))
}

/// Whether he is off the team or has half a season or more still to sit
/// (`long_sits`).
pub(crate) fn sits_long(w: &World, id: u32) -> bool {
    w.folk.offfield.owed.iter().any(|x| x.id == id && (x.off || x.left() >= LONG))
}

/// What a season at camp costs him: off the team, or half of it or more
/// still to sit. Anyone else plays and practises his way through it.
pub(crate) fn long_sits(w: &World) -> std::collections::HashMap<u32, crate::development::Trouble> {
    use crate::development::Trouble;
    w.folk
        .offfield
        .owed
        .iter()
        .filter(|x| x.off || x.left() >= LONG)
        .map(|x| (x.id, if x.off { Trouble::Dismissed } else { Trouble::Suspended }))
        .collect()
}

/// Who was still out by a ruling when a season ended: off the team, or with
/// games left to serve.
pub(crate) fn still_out(w: &World) -> HashSet<u32> {
    w.folk.offfield.owed.iter().map(|x| x.id).collect()
}

/// Whether trouble found him on or after a day (within the past year).
pub(crate) fn since(w: &World, id: u32, from: Date) -> bool {
    w.folk.offfield.matters.get(&id).is_some_and(|m| m.day >= from)
}

/// Men on a roster in trouble in the past year (a coach's locker room).
pub(crate) fn incidents(w: &World, roster: &[usize]) -> u32 {
    roster.iter().filter(|&&i| w.people[i].incident).count() as u32
}

// --- The roll ----------------------------------------------------------------------------

/// The typical head coach's `rules::book_factor` at a level, so the rates
/// above stay the level's own: a stricter room than most is under them and a
/// looser one over (the means of a small world, seed 739: `trouble_check`).
const fn typical_rules(level: Level) -> f64 {
    match level {
        Level::HighSchool => 0.98,
        Level::Nfl => 0.79,
        _ => 0.89,
    }
}

/// What a team's rules do to its men's risk: your book and how fairly you
/// have used it (`rules::trouble_factor`), another head coach's book
/// (`rules::ai_book`), against the typical room.
pub fn rules_factor(w: &World, team: Option<Team>) -> f64 {
    let Some(t) = team else { return 1.0 };
    let f = if Team::run(w) == Some(t) {
        rules::trouble_factor(w)
    } else {
        match t.head_coach(w).filter(|&c| c < w.coaches.len()) {
            Some(c) => rules::book_factor(&rules::ai_book(w, c, t.level())),
            None => rules::book_factor(&rules::standard(t.level())),
        }
    };
    f / typical_rules(t.level())
}

/// The team he is on and could be ruled by (none in the portal, cut, at a
/// prep school or in another country).
fn team_of(w: &World, i: usize) -> Option<Team> {
    let p = &w.people[i];
    match p.stage {
        Stage::HighSchool => Some(Team::High(p.hs)),
        Stage::College if p.cal.portal.is_none_or(|e| e.held) && p.cut_here().is_none() => p.college.map(Team::College),
        _ => None,
    }
}

/// His risk a year beside his level's base: his makeup, his home, his
/// program's engagement staff and campus, the help you got him, his
/// team's rules.
fn risk(w: &World, i: usize, helped: &HashSet<u32>) -> f64 {
    let p = &w.people[i];
    let pers = &p.player.personality;
    let own = clamp(
        1.0 + (10.0 - pers.work_ethic) * 0.07 + (10.0 - pers.coachability) * 0.04
            - 0.5 * pers.traits.z(Trait::Professionalism)
            + 0.3 * pers.traits.z(Trait::Temper),
        0.25,
        3.0,
    );
    let mut r = own * background::trouble_multiplier(&p.player, &p.bg);
    if let Some(c) = p.college.filter(|_| p.stage == Stage::College) {
        let prog = &w.programs[c];
        // A good player engagement staff makes trouble a little rarer
        // (update 2, Q4: 12% at either end), and so do campus life and the
        // players' lounge (Capital lane C2).
        let staff = crate::world::departments::team(w, Dept::Prog(c), crate::world::departments::Area::Engagement);
        let life = prog.grades[crate::world::program::GradeCat::CampusLife as usize] / 100.0;
        r *= (1.0 - 0.12 * crate::world::people::Support::zf(staff))
            * crate::world::capital::rooms::trouble_factor(prog, life);
    }
    if helped.contains(&p.player.id) {
        r *= 1.0 - super::talk_points::HELP_CUT;
    }
    r * rules_factor(w, team_of(w, i))
}

/// The most `risk` can come to: the bound every night's draw is read
/// against before the man is.
const MOST: f64 = 3.0 * 2.2 * 1.2 * 1.15 * 1.25 / typical_rules(Level::College);

/// Tonight's trouble among the world's college, high school and prep
/// players, the dismissals due, and the year-old matters off the file.
pub(crate) fn night(w: &mut World, d: Date) {
    w.folk.offfield.rev = 1;
    purge(w, d);
    due(w, d);
    let nil = w.year >= 2021;
    let seed = w.options.seed as u64 ^ 0x0FF1_E1D0 ^ (d.0 as u64) << 24;
    // Each level's kinds as they weigh tonight.
    let tonight = |college: bool| -> Vec<(Kind, f64)> {
        Kind::mix(college, nil).iter().map(|&(k, s)| (k, s * k.shape(d))).collect()
    };
    let (school, college) = (tonight(false), tonight(true));
    let sum = |v: &[(Kind, f64)]| v.iter().map(|x| x.1).sum::<f64>();
    let (school_sum, college_sum) = (sum(&school), sum(&college));
    let helped = super::talk_points::helped_ids(w);
    let world: &World = w;
    // Every roll is keyed by the night and the man, so the walk runs on all
    // cores and keeps person order.
    let new: Vec<(usize, Kind)> = (0..world.people.len())
        .into_par_iter()
        .with_min_len(4096)
        .filter_map(|i| {
            let p = &world.people[i];
            let (base, kinds, all) = match p.stage {
                Stage::HighSchool => (HIGH_SCHOOL, &school, school_sum),
                Stage::PrepSchool => (PREP, &school, school_sum),
                Stage::College => (COLLEGE, &college, college_sum),
                _ => return None,
            };
            let rate = base * all / 365.25;
            let u = key_uniform(seed, p.player.id as u64);
            if u >= rate * MOST || u >= rate * risk(world, i, &helped) || rules::is_dismissed(world, p.player.id, d) {
                return None;
            }
            let mut v = key_uniform(seed ^ 0x51, p.player.id as u64) * all;
            for &(k, s) in kinds {
                if v < s {
                    return Some((i, k));
                }
                v -= s;
            }
            Some((i, kinds[0].0))
        })
        .collect();
    let mut fresh = Vec::new();
    for (i, kind) in new {
        if happens(w, i, kind, d) {
            fresh.push(w.people[i].player.id);
        }
    }
    if !fresh.is_empty() {
        let f = &mut w.folk.courts.fresh;
        f.append(&mut fresh);
        f.sort_unstable();
        f.dedup();
    }
}

/// He is in trouble tonight: his story, his flags, the ruling or the
/// meeting that waits for yours. True when his is a police matter on your
/// team, tonight's case in the courts (`courts::opens`).
pub(crate) fn happens(w: &mut World, i: usize, kind: Kind, d: Date) -> bool {
    let team = team_of(w, i);
    let mine = team.is_some() && team == Team::seat(w);
    // Yours to rule on when you run the team: an assistant's head coach
    // rules by his own standard, and you hear of it.
    let yours = mine && Team::run(w).is_some();
    // Trouble found him before: an older matter on his story.
    let again = w.people[i].notes.iter().any(|n| n.starts_with("Off-field trouble"));
    let college = w.people[i].stage == Stage::College;
    let was_on_notice = w.people[i].on_notice;
    let p = &mut w.people[i];
    let (id, age) = (p.player.id, p.row_age());
    p.incident = true;
    p.cal.trouble = true;
    p.on_notice = true;
    p.note(format!("Off-field trouble at {age}: {}.", kind.words()));
    w.log.college_trouble += u32::from(college);
    let mut m = Matter { day: d, kind: Some(kind), team, games: 0, dismiss_on: None };
    let mut court = false;
    if let Some(t) = team {
        let r = ruling(w, i, t, kind, d, again, was_on_notice);
        if mine && (kind.police() || yours && kind == Kind::TeamRules) {
            // A meeting rules on it: yours, or (a police matter on an
            // assistant's team) his head coach's, `arrests::opened`.
            if kind.police() {
                court = true;
            } else {
                rules::file_case(w, t, i, RuleKind::Conduct, d);
            }
        } else {
            m.games = r.games + r.ruled;
            if !yours {
                m.dismiss_on = r.dismissed.then(|| {
                    // The school decides in the next days; he sits meanwhile.
                    d.add(
                        3 + (key_uniform(w.options.seed as u64 ^ 0xD15, id as u64 ^ (d.0 as u64) << 32) * 12.0) as i32,
                    )
                });
            }
            if m.games > 0 {
                let games = crate::world::news::count(m.games as u32, "game");
                let by = r.by;
                let what = if r.ruled > 0 {
                    format!("ruled ineligible for {games} by {by} over {}", kind.words())
                } else {
                    format!("suspended {games} by {} over {}", super::head_coach(w), kind.words())
                };
                let why = if mine { what.clone() } else { String::new() };
                add(w, id, t, r.games, r.ruled, d.add(1), why);
                let p = &mut w.people[i];
                p.note(if r.ruled > 0 {
                    format!("Ruled ineligible for {games} by {by} at {age} for {}.", kind.words())
                } else {
                    format!("Suspended {games} by his team at {age} for {}.", kind.words())
                });
                mark(w, i, DevelopmentEvent::Suspended);
                if mine {
                    let name = w.people[i].name.clone();
                    let text = format!("{name} is {what}.");
                    let loud = if rules::is_star(w, i) { Loudness::Medium } else { Loudness::Small };
                    super::post_mine_about(w, d.add(1), loud, false, "people: discipline", &text, None, Some(id));
                    let from = if r.ruled > 0 {
                        "The compliance office".into()
                    } else {
                        crate::text::upper_first(&super::head_coach(w))
                    };
                    super::note(w, "rules", from, text, None);
                }
            }
            // A captain at another school may lose that too.
            if kind.police() && !r.dismissed {
                super::captain::taken::ai(w, t, i, i32::from(m.games), true);
            }
        }
    }
    w.folk.offfield.matters.insert(id, m);
    // The news, unless the courts' own story will tell it or the ruling is
    // between the two of you.
    if !(mine && m.games == 0) {
        crate::world::storylines::detect::daily::trouble(w, i, d);
    }
    court
}

/// The season he was in when it happened carries the mark scouts read.
pub(crate) fn mark(w: &mut World, i: usize, e: DevelopmentEvent) {
    if let Some(h) = w.people[i].player.history.last_mut() {
        h.events.add(e);
    }
}

// --- Rulings -----------------------------------------------------------------------------

/// What a matter costs him at his team.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ruling {
    /// By his coach.
    pub games: u8,
    /// By the NCAA or his school's policy, whatever his coach thinks.
    pub ruled: u8,
    pub by: &'static str,
    pub dismissed: bool,
}

/// The ruling for what he did: the usual games for the matter, a game more
/// for a man who has been in trouble before and from a strict coach, a game
/// less from a loose one and, unless the coach is strict about it, for a
/// star. A man already on notice at a college is done there.
fn ruling(w: &World, i: usize, team: Team, kind: Kind, d: Date, again: bool, on_notice: bool) -> Ruling {
    let id = w.people[i].player.id;
    let u = |k: u64| key_uniform(w.options.seed as u64 ^ 0x5E17 ^ k << 40 ^ (d.0 as u64) << 8, id as u64);
    let disc = team.head_coach(w).filter(|&c| c < w.coaches.len()).map_or(10.0, |c| w.coaches[c].measured().discipline);
    let star = disc < 12.0 && rules::is_star(w, i);
    let shift = i32::from(disc >= 14.0) - i32::from(disc <= 6.0) - i32::from(star) + i32::from(again);
    let coach = |n: i32| (n + shift).clamp(0, 6) as u8;
    let near = next_game(w, team, d.add(1)).is_some_and(|g| d.days_to(g) <= NEAR_DAYS);
    let mut r = Ruling { by: "his school", ..Default::default() };
    match (team.level(), kind) {
        // A high school's athletic code holds him out a share of the season
        // for a police matter; the school's own matters cost games only
        // while there are games to miss.
        (Level::HighSchool, Kind::Arrest) => r.games = super::arrests::code_games(w, team) + u8::from(again),
        (Level::HighSchool, Kind::SchoolFight) if near => r.ruled = 1 + u8::from(again || u(1) < 0.4),
        (Level::HighSchool, Kind::Grades) if near => r.ruled = 3,
        (Level::HighSchool, Kind::TeamRules) if near => r.games = coach(1),
        (Level::HighSchool, _) => {}
        (_, Kind::Fight | Kind::Theft) => r.games = coach(2),
        (_, Kind::Drugs | Kind::Dui) => r.games = coach(1),
        (_, Kind::TeamRules) => r.games = if near { coach(1) } else { 0 },
        // An honor court's usual share of a season (Florida State's 2007
        // case: 30%).
        (_, Kind::Academic) => r.ruled = 4,
        // Most tests are the school's own, 10% to 30% of a season; the
        // NCAA's cost a year.
        (_, Kind::FailedTest) => {
            if u(2) < 0.2 {
                (r.ruled, r.by) = (12, "the NCAA");
            } else {
                r.ruled = if again { 4 } else { 2 };
            }
        }
        // The 2023 guideline: 30% of a season, a year for betting on his
        // own team; harder before it.
        (_, Kind::Gambling) => {
            r.by = "the NCAA";
            r.ruled = if u(3) < if w.year >= 2023 { 0.25 } else { 0.5 } { 12 } else { 4 };
        }
        (_, Kind::Benefits) => {
            r.by = "the NCAA";
            r.ruled = if u(3) < 0.2 { 12 } else { 4 };
        }
        _ => {}
    }
    if team.level() == Level::College {
        let hard = if disc >= 14.0 {
            1.3
        } else if disc <= 6.0 {
            0.7
        } else {
            1.0
        } * if star { 0.7 } else { 1.0 };
        r.dismissed = on_notice || u(4) < kind.dismissed() * hard;
        // Out of everything until his school decides.
        if r.dismissed {
            r.games = r.games.max(2);
        }
    }
    r
}

/// The dismissals decided for tonight, for men still on that team.
fn due(w: &mut World, d: Date) {
    let list: Vec<(u32, Matter)> = w
        .folk
        .offfield
        .matters
        .iter()
        .filter(|x| x.1.dismiss_on.is_some_and(|x| x <= d))
        .map(|x| (*x.0, *x.1))
        .collect();
    for (id, m) in list {
        if let Some(x) = w.folk.offfield.matters.get_mut(&id) {
            x.dismiss_on = None;
        }
        let Some(i) = super::person(w, id) else { continue };
        let Some(t) = m.team.filter(|&t| team_of(w, i) == Some(t)) else { continue };
        rules::dismiss(w, i, t, m.kind.map_or("trouble off the field", Kind::words));
    }
}

/// A year on, a matter is off the file: his flags go with it.
fn purge(w: &mut World, d: Date) {
    let old: Vec<u32> =
        w.folk.offfield.matters.iter().filter(|x| x.1.day.days_to(d) >= ON_FILE).map(|x| *x.0).collect();
    for id in old {
        w.folk.offfield.matters.remove(&id);
        if let Some(i) = super::person(w, id) {
            w.people[i].incident = false;
            w.people[i].cal.trouble = false;
        }
    }
}

// --- The games owed ----------------------------------------------------------------------

/// His team's next game on or after a day (its regular season and, in
/// college, its bowls and playoff games as they are set).
fn next_game(w: &World, team: Team, from: Date) -> Option<Date> {
    super::facts::team_games(w, team).into_iter().map(|g| g.0).find(|&g| g >= from)
}

/// Whether a team plays again soon enough for a broken rule to cost a game.
pub(crate) fn near(w: &World, team: Team) -> bool {
    next_game(w, team, w.today).is_some_and(|g| w.today.days_to(g) <= NEAR_DAYS)
}

/// The day of the `n`th game from `from`: on the schedule, or a guess past
/// its end (the next season's opener and a game a week).
pub(crate) fn last_day(w: &World, team: Team, from: Date, n: u8) -> Date {
    let games: Vec<Date> = super::facts::team_games(w, team).into_iter().map(|g| g.0).filter(|&g| g >= from).collect();
    let n = n.max(1) as usize;
    if let Some(&d) = games.get(n - 1) {
        return d;
    }
    let y = &w.dates;
    let mut open = match team {
        Team::High(_) => y.hs_school_start.add(14),
        Team::Nfl(_) => y.labor_day.add(3),
        _ => y.labor_day.add(-2),
    };
    if open <= games.last().copied().unwrap_or(from) || open < from {
        open = open.add(364);
    }
    // Midweek after it, so a guess that is a day or two early still covers
    // that game and never the one after.
    open.add(7 * (n - games.len() - 1) as i32 + 4)
}

/// He sits this many more of his team's games: `games` by his coach,
/// `ruled` by the NCAA or his school, from the first game on `from` or
/// later. `why` words your own player's row. Returns the day of the last
/// game, as far as the schedule says.
pub(crate) fn add(w: &mut World, id: u32, team: Team, games: u8, ruled: u8, from: Date, why: String) -> Date {
    let k = match w.folk.offfield.at(id) {
        Ok(k) if w.folk.offfield.owed[k].team == team => {
            let x = &mut w.folk.offfield.owed[k];
            if x.off {
                return x.until;
            }
            x.games = x.games.saturating_add(games);
            x.ruled = x.ruled.saturating_add(ruled);
            if !why.is_empty() {
                x.why = why;
            }
            k
        }
        // Games owed at a team he has left: tonight's books close them.
        Ok(k) => {
            let new = Owed { id, team, games, ruled, off: false, from, until: from, why };
            let old = std::mem::replace(&mut w.folk.offfield.owed[k], new);
            clear_row(w, id, old.team, old.until);
            k
        }
        Err(k) => {
            w.folk.offfield.owed.insert(k, Owed { id, team, games, ruled, off: false, from, until: from, why });
            k
        }
    };
    refresh(w, k);
    w.folk.offfield.owed[k].until
}

/// Your ruling, or another coach's, on games to sit from now: today's game
/// if it is still to be played, else the next one. Yours takes the place of
/// the games you gave him before.
pub(crate) fn sit(w: &mut World, id: u32, team: Team, games: u8, why: String) -> Date {
    let from = if played_on(w, w.today).contains(&team) { w.today.add(1) } else { w.today };
    if !why.is_empty()
        && let Ok(k) = w.folk.offfield.at(id)
        && w.folk.offfield.owed[k].team == team
    {
        w.folk.offfield.owed[k].games = 0;
    }
    add(w, id, team, games, 0, from, why)
}

/// The games his coach gave him are lifted (reinstated, or ruled on again);
/// the NCAA's and his school's stay.
pub(crate) fn lift(w: &mut World, id: u32) {
    let Some(k) = w.folk.offfield.at(id).ok().filter(|&k| !w.folk.offfield.owed[k].off) else { return };
    w.folk.offfield.owed[k].games = 0;
    if w.folk.offfield.owed[k].ruled == 0 {
        let x = w.folk.offfield.owed.remove(k);
        clear_row(w, id, x.team, x.until);
    } else {
        refresh(w, k);
    }
}

/// His team sent him off (`rules::dismiss`), his row through `until`.
pub(crate) fn dismissed(w: &mut World, id: u32, team: Team, until: Date) {
    let ruled = owed(w, id).filter(|x| x.team == team).map_or(0, |x| x.ruled);
    if let Ok(k) = w.folk.offfield.at(id) {
        let x = w.folk.offfield.owed.remove(k);
        if x.until != until {
            clear_row(w, id, x.team, x.until);
        }
    }
    let from = w.today;
    let Err(k) = w.folk.offfield.at(id) else { return };
    w.folk.offfield.owed.insert(k, Owed { id, team, games: 0, ruled, off: true, from, until, why: String::new() });
}

/// His time at a team ended (`leaving::sits`): the games its coach gave him
/// go. In college the NCAA's and his school's go with him.
pub(crate) fn left(w: &mut World, id: u32, team: Team) {
    let Some(k) = w.folk.offfield.at(id).ok().filter(|&k| w.folk.offfield.owed[k].team == team) else { return };
    let x = w.folk.offfield.owed.remove(k);
    clear_row(w, id, team, x.until);
    let next = super::person(w, id).and_then(|i| team_of(w, i));
    if x.ruled > 0
        && let (Team::College(_), Some(t @ Team::College(_))) = (team, next)
        && t != team
    {
        let why = if Team::seat(w) == Some(t) {
            let games = crate::world::news::count(x.ruled as u32, "game");
            format!("ruled ineligible for {games} at his last school")
        } else {
            String::new()
        };
        add(w, id, t, 0, x.ruled, x.from, why);
    }
}

/// Takes his row out of the stores the games read.
fn clear_row(w: &mut World, id: u32, team: Team, until: Date) {
    w.folk.out.retain(|x| !(x.0 == id && x.1 == until));
    if w.folk.ai_out.get(&id) == Some(&until) {
        w.folk.ai_out.remove(&id);
    }
    w.folk.leaving.sat.retain(|s| !(s.id == id && s.team == team && s.until == Some(until)));
}

/// Puts his row where the games he still owes end.
fn refresh(w: &mut World, k: usize) {
    let x = w.folk.offfield.owed[k].clone();
    let from = x.from.max(w.today);
    let until = last_day(w, x.team, from, x.left());
    let there = if x.why.is_empty() {
        w.folk.ai_out.get(&x.id).is_some_and(|&d| d >= until)
    } else {
        w.folk.out.iter().any(|r| r.0 == x.id && r.1 == until && r.2 == x.why)
    };
    if until == x.until && there {
        return;
    }
    clear_row(w, x.id, x.team, x.until);
    w.folk.offfield.owed[k].until = until;
    if x.why.is_empty() {
        // Another reason may keep him out longer still.
        if w.folk.ai_out.get(&x.id).is_none_or(|&d| d < until) {
            rules::ai_sit(w, x.id, until, x.team);
        }
    } else {
        rules::sit(w, x.id, until, x.why, Some(x.team));
    }
}

/// The college and high school teams that played on a day.
fn played_on(w: &World, d: Date) -> HashSet<Team> {
    let mut v = HashSet::new();
    if let Some(cs) = w.college.as_ref() {
        for g in cs.games.iter().filter(|g| g.date == d && g.played.as_ref().is_some_and(|p| !p.cancelled)) {
            v.insert(Team::College(g.home));
            v.insert(Team::College(g.away));
        }
    }
    v.extend(crate::world::hs_year::played_on(w, d).into_iter().map(Team::High));
    v
}

/// Each morning: the games played yesterday come off what each man owes,
/// and the rows follow the schedule.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.folk.offfield.owed.is_empty() {
        return;
    }
    let played = played_on(w, d.add(-1));
    let monday = d.weekday() == crate::calendar::Weekday::Mon;
    let mut done = Vec::new();
    for k in 0..w.folk.offfield.owed.len() {
        let x = &mut w.folk.offfield.owed[k];
        if x.off {
            // Off the team until he moves; a high schooler until next year.
            if matches!(x.team, Team::High(_)) {
                if x.until < d {
                    done.push(k);
                }
            } else if d.days_to(x.until) < DISMISSED_DAYS - 7 {
                let (id, t, old, until) = (x.id, x.team, x.until, d.add(DISMISSED_DAYS));
                x.until = until;
                clear_row(w, id, t, old);
                rules::ai_sit(w, id, until, t);
            }
            continue;
        }
        let served = d.add(-1) >= x.from && played.contains(&x.team);
        if served {
            if x.ruled > 0 {
                x.ruled -= 1;
            } else {
                x.games = x.games.saturating_sub(1);
            }
        }
        if x.left() == 0 {
            done.push(k);
        } else if served || monday || x.until < d {
            refresh(w, k);
        }
    }
    for k in done.into_iter().rev() {
        let x = w.folk.offfield.owed.remove(k);
        clear_row(w, x.id, x.team, x.until);
    }
}

// --- Saves from before -------------------------------------------------------------------

/// A save from before this file: the men camp listed as out for the whole
/// season play again (your rulings and the ones other coaches gave stand on
/// their own rows), the ones their schools dismissed stay off the team, and
/// this year's matters go on file from camp's first day.
pub(crate) fn after_load(w: &mut World) {
    if w.folk.offfield.rev > 0 {
        return;
    }
    w.folk.offfield.rev = 1;
    let camp = if w.today < w.dates.fall_camp { w.dates.fall_camp.add(-364) } else { w.dates.fall_camp };
    let sat: Vec<u32> = match w.college.as_mut() {
        Some(cs) => {
            let ids = cs.out.iter().filter(|x| *x.1 == "suspended").map(|x| *x.0).collect();
            cs.out.retain(|_, why| *why != "suspended");
            ids
        }
        None => Vec::new(),
    };
    let sat: HashSet<u32> = sat.into_iter().collect();
    let mut gone = Vec::new();
    for i in 0..w.people.len() {
        let p = &w.people[i];
        if !p.incident && !p.cal.trouble {
            continue;
        }
        let id = p.player.id;
        let kind = p.notes.iter().rev().find_map(|n| {
            let what = n.strip_prefix("Off-field trouble at ")?.split(": ").nth(1)?.trim_end_matches('.');
            Kind::ALL.into_iter().find(|k| k.words() == what)
        });
        let team = team_of(w, i);
        if sat.contains(&id)
            && p.player.history.last().is_some_and(|h| h.events.has(DevelopmentEvent::Dismissed))
            && let Some(t @ Team::College(_)) = team
        {
            gone.push((id, t));
        }
        w.folk.offfield.matters.insert(id, Matter { day: camp, kind, team, games: 0, dismiss_on: None });
    }
    let until = w.today.add(DISMISSED_DAYS);
    for (id, t) in gone {
        if !rules::is_dismissed(w, id, w.today) {
            rules::ai_sit(w, id, until, t);
            dismissed(w, id, t, until);
        }
    }
}
