//! One scoreboard for the job (sanity check J14; the hands-on plan's J14,
//! mock-up picks agreed under proxy in PR 736): every goal you are judged
//! by in one place. Your boss's goals, your class goals, your ambitions,
//! your level's five chases, and your family's and the fans', each with a
//! light, its number against its mark, the day it is judged and the screen
//! where you act on it.
//!
//! Each light runs the goal's own verdict on today's world: a boss's goal
//! through `folk::standing` (which his review runs on its day), a class
//! goal through the campaign's Monday reading in its own words, a chase
//! through its own word, an ambition's next step through the season goal
//! it reads like. On the day a goal is judged its light is the verdict, so
//! the two never disagree. A boss's patience shows only as his last word
//! to you, with its day, never as a meter.
//!
//! The lights: On course (meets its mark today with more than one result to
//! spare), At risk (one result from flipping, either way), Off course
//! (short by more than one result), Met and Missed (decided), Not started
//! (nothing to read yet) and Coming (not set yet; the row gives the day).

use crate::calendar::{Date, Level, YearDates, day_text, month_name, month_words};
use crate::world::World;
use crate::world::bar::Rung;
use crate::world::data::Division;
use crate::world::folk::boss::{self, Goal, GoalKind};
use crate::world::folk::cast::{self, CastRef, Role};
use crate::world::folk::{self, Team, facts, standing};
use crate::world::ground::campaign::{self, Slot, Stage, goals::Verdict};
use crate::world::legacy::{ambitions, view};

/// A goal's light.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub enum Light {
    Off,
    Risk,
    On,
    Met,
    Missed,
    NotStarted,
    Coming,
}

impl Light {
    /// In the board's own order.
    pub const ALL: [Light; 7] =
        [Light::Off, Light::Risk, Light::On, Light::Met, Light::Missed, Light::NotStarted, Light::Coming];

    pub fn key(self) -> &'static str {
        match self {
            Light::Off => "off",
            Light::Risk => "risk",
            Light::On => "on",
            Light::Met => "met",
            Light::Missed => "missed",
            Light::NotStarted => "not",
            Light::Coming => "coming",
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Light::Off => "Off course",
            Light::Risk => "At risk",
            Light::On => "On course",
            Light::Met => "Met",
            Light::Missed => "Missed",
            Light::NotStarted => "Not started",
            Light::Coming => "Coming",
        }
    }

    /// Home shows only these: off course, at risk, and goals still to be set.
    pub fn needs_you(self) -> bool {
        matches!(self, Light::Off | Light::Risk | Light::Coming)
    }

    pub fn decided(self) -> bool {
        matches!(self, Light::Met | Light::Missed)
    }
}

/// A goal's reading on a day: what its verdict would say if it ran today.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// The verdict if it ran today.
    pub pass: bool,
    /// Nothing left can change it: its day came, or the count can't go back.
    pub decided: bool,
    /// While open, where it is heading: true on course.
    pub heading: bool,
    /// One result from flipping, either way.
    pub close: bool,
    /// There is something to read (the season or the race has begun).
    pub started: bool,
    /// Where it stands, in words: "5-3", "12th of 17 in the ACC".
    pub now: String,
    /// The day it was decided, when it was decided early.
    pub on: Option<Date>,
    /// Its number against its mark, for the board's small scale.
    pub scale: Option<Scale>,
}

/// A goal's number against its mark on a scale from nothing to `top`:
/// wins of the games, a class's place of the conference's, men ruled out,
/// the share of the seats filled. `low` when fewer is better (a place, men
/// ruled out).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scale {
    pub have: f64,
    pub mark: f64,
    pub top: f64,
    pub low: bool,
}

impl Reading {
    /// On course with nothing to count against it.
    pub fn on(now: impl Into<String>) -> Reading {
        Reading { pass: true, heading: true, started: true, now: now.into(), ..Reading::default() }
    }

    pub fn light(&self) -> Light {
        if self.decided {
            if self.pass { Light::Met } else { Light::Missed }
        } else if !self.started {
            Light::NotStarted
        } else if self.close {
            Light::Risk
        } else if self.heading {
            Light::On
        } else {
            Light::Off
        }
    }
}

/// Where you act on a goal (the game names the screen).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    Schedule,
    Standings,
    RecruitBoard,
    StudyHall,
    Rules,
    Squad,
    Tickets,
    Ground,
    Boss,
    School,
    /// The ambitions on the Legacy screen.
    Ambitions,
    /// A chase's own screen, by its code.
    Chase(&'static str),
    /// Nowhere: a family's goal.
    Nowhere,
}

/// The board's groups, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Boss,
    Class,
    Ambitions,
    Chases,
    Others,
}

impl Group {
    pub fn key(self) -> &'static str {
        match self {
            Group::Boss => "boss",
            Group::Class => "class",
            Group::Ambitions => "ambitions",
            Group::Chases => "chases",
            Group::Others => "others",
        }
    }
}

/// One goal on the board.
#[derive(Clone, Debug)]
pub struct Row {
    pub group: Group,
    pub light: Light,
    pub goal: String,
    /// Under the goal: who set it and how ("Asked down at the meeting").
    pub sub: String,
    /// A chase's code ("L6").
    pub code: Option<&'static str>,
    /// Its number against its mark.
    pub now: String,
    /// What judges it ("Season review", "Signing day").
    pub judged: String,
    /// When, in words: "in 8 days", "January 2028", "on his review in January".
    pub when: String,
    /// The day it is judged, where the calendar knows it.
    pub day: Option<Date>,
    /// The verdict's name on the next-verdict line ("Signing day", "Kentucky").
    pub event: String,
    pub door: Door,
    pub scale: Option<Scale>,
}

/// A group's heading: a boss's name, his goals' season and his last word.
#[derive(Clone, Debug)]
pub struct Head {
    pub group: Group,
    pub title: String,
    pub sub: String,
    /// His last word to you, and where and when he said it.
    pub word: Option<(String, String)>,
    /// The one above him, and his last word or none.
    pub above: Option<String>,
}

/// The next day a goal is judged: the day, its name and the goals it reads.
#[derive(Clone, Debug)]
pub struct Next {
    pub day: Date,
    pub event: String,
    pub goals: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Board {
    pub heads: Vec<Head>,
    pub rows: Vec<Row>,
    pub next: Option<Next>,
}

impl Board {
    pub fn count(&self, l: Light) -> usize {
        self.rows.iter().filter(|r| r.light == l).count()
    }

    /// The rows a screen carries on its strip.
    pub fn at(&self, door: Door) -> Vec<&Row> {
        self.rows.iter().filter(|r| r.door == door).collect()
    }
}

/// Which goals a week of Ground serves (sanity check J14's follow-up, report
/// 7.2: each weekly plan says which goal it serves). Each week's beat names
/// one (`ground::week::beat`); the letter reads them off the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Serves {
    /// The class: the class goals of the campaign and the boss's class goal.
    Class,
    /// The season's goals your boss set (his class goal is the class's).
    Season,
    /// Your family and the fans.
    Family,
    /// No goal on the board rides on this week.
    Nothing,
}

impl Board {
    /// The rows a week serves, the worst light first.
    pub fn serving(&self, s: Serves) -> Vec<&Row> {
        let mut v: Vec<&Row> = self
            .rows
            .iter()
            .filter(|r| match s {
                Serves::Class => r.group == Group::Class || (r.group == Group::Boss && r.door == Door::RecruitBoard),
                Serves::Season => r.group == Group::Boss && r.door != Door::RecruitBoard,
                Serves::Family => r.group == Group::Others,
                Serves::Nothing => false,
            })
            .collect();
        let rank = |l: Light| Light::ALL.iter().position(|&x| x == l).unwrap_or(0);
        v.sort_by_key(|r| rank(r.light));
        v
    }
}

/// The letter's lines for a week: each open goal it serves with its light
/// and number ("Serves: Sign a top-6 class in the conference: At risk, 4th
/// of 17."), at most three. When nothing it serves is open, it says what is
/// decided, or that no goal on your board rides on the week.
pub fn serves_lines(w: &World, s: Serves) -> Vec<String> {
    const NONE: &str = "Serves: no goal on your board rides on this week.";
    let Some(b) = board(w) else {
        return vec![NONE.into()];
    };
    let rows = b.serving(s);
    let shown = |r: &Row| {
        let tail = match (r.light, r.now.is_empty()) {
            (Light::Coming, _) => format!("{}, {}", r.light.words(), r.when),
            (_, true) => r.light.words().to_string(),
            (_, false) => format!("{}, {}", r.light.words(), r.now),
        };
        format!("{}: {}", r.goal, tail)
    };
    let open: Vec<&&Row> = rows.iter().filter(|r| !r.light.decided()).collect();
    if open.is_empty() {
        return match rows.first() {
            Some(r) => vec![format!("Serves: nothing open. {} is already decided.", shown(r))],
            None => vec![NONE.into()],
        };
    }
    let mut v: Vec<String> = open.iter().take(3).map(|r| format!("Serves: {}.", shown(r))).collect();
    if open.len() > 3 {
        v.push(format!("{} more goals ride on it on your scoreboard.", open.len() - 3));
    }
    v
}

/// Days a judged season's goals stay on the board after the review, so the
/// verdict can be seen there (proposed, not confirmed).
pub const KEEP_DAYS: i32 = 7;

/// The whole board for your seat. None out of work.
pub fn board(w: &World) -> Option<Board> {
    let team = Team::seat(w)?;
    let mut b = Board { heads: Vec::new(), rows: Vec::new(), next: None };
    boss_group(w, team, &mut b);
    class_group(w, team, &mut b);
    ambition_group(w, &mut b);
    chase_group(w, &mut b);
    others_group(w, team, &mut b);
    b.next = next_verdict(w, &b.rows);
    Some(b)
}

/// A day as the board says it: "today", "tomorrow", "in 8 days" inside
/// three weeks, its month after ("January 2028"), the day itself once past.
fn when(w: &World, d: Date) -> String {
    match w.today.days_to(d) {
        i32::MIN..=-1 => day_text(d),
        0 => "today".into(),
        1 => "tomorrow".into(),
        n @ 2..=21 => format!("in {n} days"),
        _ => month_words(d),
    }
}

/// The next time a day of the football year comes round.
fn upcoming(w: &World, f: impl Fn(&YearDates) -> Date) -> Date {
    let d = f(&w.dates);
    if d >= w.today { d } else { f(&YearDates::new(w.year + 1)) }
}

fn cap(s: &str) -> String {
    crate::text::upper_first(s)
}

// --- Your boss ---------------------------------------------------------------------------------

fn boss_word(level: Level) -> &'static str {
    match level {
        Level::Nfl => "owner",
        Level::College => "AD",
        _ => "principal",
    }
}

/// His last word to you: the last thing he said in a meeting with you, or
/// in his last letter, whichever is newer, with where and when.
fn last_word(w: &World, name: &str, his: &str) -> Option<(String, String)> {
    let met = w.folk.scenes.iter().rev().filter(|s| s.opened && s.date <= w.today).find_map(|s| {
        s.lines
            .iter()
            .rev()
            .find(|l| l.by == 2 && l.name == name)
            .map(|l| (crate::world::folk::plain(&l.text), s.date, crate::text::lower_first(&s.title)))
    });
    let wrote = w.career.as_ref().and_then(|c| {
        c.desk.mails.iter().rev().filter(|m| m.from == name).find_map(|m| {
            m.body
                .iter()
                .find(|l| l.len() > 40)
                .map(|l| (crate::world::folk::plain(l), m.date, format!("{his} letter")))
        })
    });
    let (text, date, at) = match (met, wrote) {
        (Some(a), Some(b)) => {
            if b.1 > a.1 {
                b
            } else {
                a
            }
        }
        (a, b) => a.or(b)?,
    };
    Some((text, format!("{} last word to you · {at}, {}", cap(his), day_text(date))))
}

/// The one above your boss: the president over a college AD, the
/// superintendent over a principal. An owner answers to nobody.
fn above(w: &World, team: Team, him: &str) -> Option<String> {
    let role = match team {
        Team::College(_) => Role::President,
        Team::High(_) => Role::Superintendent,
        _ => return None,
    };
    if !cast::has(w, team, role) {
        return None;
    }
    let c = cast::get(w, CastRef::new(team, role, 0));
    let word = last_word(w, &c.name, c.his()).map_or_else(|| "no word to you yet".to_string(), |(_, at)| at);
    Some(format!("Above {him}: {}, the {} · {}", c.name, role.name(), crate::text::lower(&word)))
}

fn goal_sub(w: &World, team: Team, g: &Goal) -> String {
    // A good or a special year says so: missing it costs nothing.
    if g.tier > 0 {
        return format!("{} for him, not one he expects", crate::world::folk::bar_goals::tier_words(g.tier));
    }
    let how = if g.talk {
        "A bar you put up yourself"
    } else {
        match g.deal {
            d if d < 0 => "Asked down at the meeting",
            d if d > 0 => "Raised at the meeting",
            _ => "As set at the meeting",
        }
    };
    match g.kind {
        GoalKind::Recruiting(_) => format!("The class of {} · {}", g.season, crate::text::lower(how)),
        GoalKind::BeatRival => {
            facts::rival(w, team).map_or_else(|| how.to_string(), |(r, game, ..)| format!("{}, {game}", r.name(w)))
        }
        GoalKind::Grades => format!("No more than {} men ruled out for grades", standing::grades_most(w, team)),
        GoalKind::Crowds => format!("{:.0}% of the seats over the home games", 100.0 * standing::FULL_SHARE),
        GoalKind::Develop => {
            "Half the young men you start the season with or more, each against men his age who started where he did"
                .into()
        }
        _ => how.to_string(),
    }
}

fn goal_door(k: GoalKind) -> Door {
    use crate::world::folk::usage::What;
    match k {
        GoalKind::Wins(_) | GoalKind::BeatRival => Door::Schedule,
        GoalKind::Postseason | GoalKind::Title | GoalKind::Reach(_) | GoalKind::Unbeaten => Door::Standings,
        GoalKind::Recruiting(_) => Door::RecruitBoard,
        GoalKind::Clean => Door::Rules,
        GoalKind::Grades => Door::StudyHall,
        GoalKind::Develop => Door::Squad,
        GoalKind::Crowds => Door::Tickets,
        GoalKind::Measure(u) => match u.what {
            What::Wins | What::Postseason | What::Title | What::Rank => Door::Standings,
            _ => Door::Squad,
        },
        GoalKind::Campaign(_) => Door::Ground,
    }
}

/// What judges a goal and its day: the review, unless the goal's own event
/// settles it first (the game, the field, signing day).
fn judged_by(w: &World, team: Team, k: GoalKind, season: i32) -> (String, Option<Date>, String) {
    let review = standing::review_day(w, team, season);
    let at = |f: &dyn Fn(&YearDates) -> Date| Some(standing::on_dates(w, season, f));
    // The day the team's own division picks its field, and what it's called.
    let field = |p: usize| {
        let d = w.programs[p].division;
        let name = if d == Division::FBS { "Selection day" } else { "The playoff field" };
        (name, at(&|y| crate::world::schedule::field_day(d, y)))
    };
    let (words, day): (&str, Option<Date>) = match (folk::bar_goals::at_level(w, team, k), team.level()) {
        (GoalKind::Recruiting(_), _) => ("Signing day", Some(campaign::signing_of(season))),
        (GoalKind::BeatRival, _) => {
            let game = facts::rival(w, team).and_then(|(r, ..)| {
                (season == w.year)
                    .then(|| facts::team_games(w, team).into_iter().find(|x| x.1 == r && x.0 >= w.today).map(|x| x.0))
                    .flatten()
            });
            let name = facts::rival(w, team).map_or_else(|| "The game".to_string(), |(r, ..)| r.name(w));
            return ("The game".into(), game, name);
        }
        (GoalKind::Postseason, Level::College) => ("Selection day", at(&|y| y.selection_day)),
        (GoalKind::Postseason | GoalKind::Title, Level::Nfl) if !matches!(team, Team::Other(_)) => {
            ("Black Monday", at(&|y| y.black_monday))
        }
        (GoalKind::Title | GoalKind::Reach(Rung::TitleGame), Level::College) => {
            ("The title games", at(&|y| y.conference_championships))
        }
        (GoalKind::Reach(Rung::Playoffs), Level::College) => match team {
            Team::College(p) => field(p),
            _ => ("The playoff field", None),
        },
        (GoalKind::Reach(_) | GoalKind::Unbeaten, _) => ("The season's last game", None),
        _ => ("Season review", review),
    };
    (words.into(), day, words.into())
}

fn boss_group(w: &World, team: Team, b: &mut Board) {
    let level = team.level();
    let boss_c = boss::boss(w, team);
    let goals: Vec<&Goal> = w
        .folk
        .goals
        .iter()
        // The AD's class goal is on the board once, with the class goals.
        .filter(|g| !matches!(g.kind, GoalKind::Campaign(_)))
        .filter(|g| standing::review_day(w, team, g.season).is_none_or(|d| w.today <= d.add(KEEP_DAYS)))
        .collect();
    let season = goals.iter().map(|g| g.season).min();
    let sub = match season {
        Some(s) => {
            let set = goals.iter().filter(|g| g.season == s).map(|g| g.set_on).min().unwrap_or(w.today);
            format!("{} goals for {s}, set {}", cap(boss_c.his()), day_text(set))
        }
        None => format!("{} sets the next season's goals at the goals meeting", cap(boss_c.he())),
    };
    b.heads.push(Head {
        group: Group::Boss,
        title: format!("Your {} · {}", boss_word(level), boss_c.name),
        sub,
        word: last_word(w, &boss_c.name, boss_c.his()),
        above: above(w, team, boss_c.him()),
    });
    for g in &goals {
        let read = standing::of(w, team, g.kind, g.season);
        let r = match g.met {
            Some(m) => Reading { pass: m, decided: true, started: true, ..read },
            None => read,
        };
        let review = standing::review_day(w, team, g.season);
        let (mut judged, mut day, event) = judged_by(w, team, g.kind, g.season);
        let mut when_words = day.map_or_else(String::new, |d| when(w, d));
        // Decided before his review: the day it was, and the review to come.
        if r.decided && review.is_some_and(|d| w.today < d) {
            judged = format!(
                "{}{}",
                if r.pass { "Met" } else { "Missed" },
                r.on.map_or(String::new(), |d| format!(" {}", day_text(d)))
            );
            when_words =
                review.map_or(String::new(), |d| format!("on {} review in {}", boss_c.his(), month_name(d.month())));
            day = None;
        }
        b.rows.push(Row {
            group: Group::Boss,
            light: r.light(),
            goal: cap(&g.kind.words(level)),
            sub: goal_sub(w, team, g),
            code: None,
            now: r.now.clone(),
            judged,
            when: when_words,
            day,
            event,
            door: goal_door(g.kind),
            scale: r.scale,
        });
    }
    if let Team::High(h) = team {
        school_rows(w, h, b);
    }
    if goals.is_empty() {
        let next = boss::meeting_days(w, team, w.year)
            .map(|m| m.0)
            .filter(|&d| d >= w.today)
            .or_else(|| boss::meeting_days(w, team, w.year + 1).map(|m| m.0));
        b.rows.push(Row {
            group: Group::Boss,
            light: Light::Coming,
            goal: format!("{} goals for the season", cap(boss_c.his())),
            sub: "Set at the goals meeting".into(),
            code: None,
            now: format!("{} names them before the season", cap(boss_c.he())),
            judged: "The goals meeting".into(),
            when: next.map_or_else(String::new, |d| when(w, d)),
            day: next,
            event: "The goals meeting".into(),
            door: Door::Boss,
            scale: None,
        });
    }
}

/// A high school's other bosses: the athletic director's and the booster
/// club's goals for the season, read by the season review's own count
/// (`school::goal_now`).
fn school_rows(w: &World, h: usize, b: &mut Board) {
    use crate::world::front_office::school::{self, GoalKind as K};
    let desk = &w.front_office.school;
    if desk.school != Some(h) || desk.year != w.year {
        return;
    }
    for g in &desk.goals {
        let (n, ok) = school::goal_now(w, h, g);
        let r = match g.met {
            Some(m) => Reading {
                pass: m,
                decided: true,
                started: true,
                now: school::goal_progress(g, n),
                ..Reading::default()
            },
            None => {
                let mut r = Reading {
                    pass: ok,
                    heading: ok,
                    started: true,
                    now: school::goal_progress(g, n),
                    ..Reading::default()
                };
                match g.kind {
                    K::Wins if ok => r.decided = true,
                    K::Wins => {
                        r.started = w.hs_record(h).is_some_and(|x| x.0 + x.1 > 0);
                        if let Some(p) = boss::pace_to(w, Team::High(h), Some(g.target as f64)) {
                            r.heading = p != boss::Pace::Behind;
                            r.close = p == boss::Pace::On;
                        }
                    }
                    K::Grades | K::Behavior => r.close = n == g.target || n == g.target + 1,
                    K::Numbers => r.close = n == g.target || n + 1 == g.target,
                    // Playoff wins don't come off either.
                    K::Playoffs if ok => r.decided = true,
                    K::Playoffs => r.started = w.hs_record(h).is_some_and(|x| x.0 + x.1 > 0),
                }
                r
            }
        };
        b.rows.push(Row {
            group: Group::Boss,
            light: r.light(),
            goal: school::goal_text(g),
            sub: match g.by {
                1 => "The athletic director's".into(),
                2 => "The booster club's".into(),
                _ => "The principal's".into(),
            },
            code: None,
            now: r.now,
            judged: "The season review".into(),
            when: "after your last game".into(),
            day: None,
            event: "The season review".into(),
            door: Door::School,
            scale: None,
        });
    }
}

// --- Your class goals --------------------------------------------------------------------------

fn class_group(w: &World, team: Team, b: &mut Board) {
    let Team::College(p) = team else { return };
    if campaign::seat(w) != Some(p) {
        return;
    }
    let c = &w.ground.campaign;
    let stage = campaign::stage(w);
    let held: Vec<&campaign::Held> = c
        .goals
        .iter()
        .filter(|h| h.dropped.is_none())
        .filter(|h| h.open() || (stage == Stage::Going && h.year == c.year))
        .collect();
    if held.is_empty() && stage != Stage::Ahead {
        return;
    }
    b.heads.push(Head {
        group: Group::Class,
        title: "The class goals".into(),
        sub: if c.year > 0 {
            format!("Your {} campaign · read each Monday, each settles when its class signs", c.year)
        } else {
            "Your campaign · set in February, each settles when its class signs".into()
        },
        word: None,
        above: None,
    });
    for h in held {
        // The first class still to sign, and its days.
        let class = h.aim.classes().find(|&k| !h.parts.iter().any(|x| x.class == k && x.result.is_some()));
        let (light, mut now) = if h.settled {
            let shares: Vec<f32> = h.parts.iter().filter_map(|x| x.result).collect();
            let v = Verdict::of(campaign::goals::share_over(&shares, h.aim.def().classes));
            (if v >= Verdict::Mostly { Light::Met } else { Light::Missed }, format!("{} · {}", v.words(), h.last_words))
        } else {
            match h.last {
                None => (Light::NotStarted, "Its first reading comes on Monday".to_string()),
                Some(x) => (
                    match Verdict::of(x) {
                        Verdict::Done | Verdict::Mostly => Light::On,
                        Verdict::Partly => Light::Risk,
                        Verdict::Missed => Light::Off,
                    },
                    h.last_words.clone(),
                ),
            }
        };
        if let Some(pace) = h.parts.iter().rev().find_map(|x| x.pace) {
            now = format!("{now} · August read: {}", Verdict::of(pace).words());
        }
        let (judged, day) = match class {
            Some(k) if !h.settled => {
                let signing = campaign::signing_of(k);
                let early = YearDates::new(k - 1).early_signing.filter(|&d| w.today <= d);
                match early {
                    Some(d) => ("When they sign · early signing".to_string(), Some(d)),
                    None => ("Signing day".to_string(), Some(signing)),
                }
            }
            _ => ("Settled when the class signed".to_string(), None),
        };
        b.rows.push(Row {
            group: Group::Class,
            light,
            goal: cap(&campaign::goals::words(w, &h.aim)),
            sub: match h.slot {
                Slot::Ad => "Your AD's · on his review as well".into(),
                Slot::Needs => "Your needs, from your coordinator".into(),
                Slot::Yours => "Your own".into(),
                Slot::Hunt => "The hunt".into(),
            },
            code: None,
            now,
            when: day.map_or_else(String::new, |d| when(w, d)),
            event: if judged.starts_with("When") { "Early signing".into() } else { "Signing day".into() },
            judged,
            day,
            door: Door::RecruitBoard,
            scale: None,
        });
    }
    if stage == Stage::Ahead {
        let s = campaign::Spring::of(w.today.year());
        b.rows.push(Row {
            group: Group::Class,
            light: Light::Coming,
            goal: "Your AD's class goals".into(),
            sub: "Then your needs and your own goals".into(),
            code: None,
            now: format!(
                "He names his on {}, the day after signing day. The February meeting, {}, adds yours.",
                day_text(s.talk),
                day_text(s.meeting)
            ),
            judged: "The verdict".into(),
            when: "late August".into(),
            day: Some(s.talk),
            event: "Your AD's class goals".into(),
            door: Door::Ground,
            scale: None,
        });
    }
}

// --- Your ambitions ----------------------------------------------------------------------------

fn ambition_group(w: &World, b: &mut Board) {
    let mine = ambitions::mine(w);
    if mine.is_empty() && w.legacy.picker.is_none() {
        return;
    }
    b.heads.push(Head {
        group: Group::Ambitions,
        title: "Your ambitions".into(),
        sub: format!("{} of your own · each step pays when you reach it", mine.len()),
        word: None,
        above: None,
    });
    for a in &mine {
        let r = ambitions::standing(w, a);
        let step = a.next().map_or_else(|| "every step reached".to_string(), |k| ambitions::step_words(a, k));
        let team = crate::world::storylines::folk_team(a.team);
        let (judged, day, event) = match ambitions::step_goal(w, a) {
            Some(GoalKind::Wins(_)) => {
                let d = standing::review_day(w, team, w.year);
                ("The season's end".to_string(), d, "The season's end".to_string())
            }
            Some(k) => judged_by(w, team, k, w.year),
            None => ("When you reach it".to_string(), None, String::new()),
        };
        b.rows.push(Row {
            group: Group::Ambitions,
            light: r.light(),
            goal: a.title.clone(),
            sub: if a.loud { "Said out loud".into() } else { "Kept private".into() },
            code: None,
            now: format!("Next step: {step} · {}", r.now),
            when: day.map_or_else(String::new, |d| when(w, d)),
            judged,
            day,
            event,
            door: Door::Ambitions,
            scale: r.scale,
        });
    }
    if mine.is_empty() {
        b.rows.push(Row {
            group: Group::Ambitions,
            light: Light::Coming,
            goal: "Your ambitions for this job".into(),
            sub: "Up to three, private or out loud".into(),
            code: None,
            now: "They wait for you to pick them".into(),
            judged: "When you pick them".into(),
            when: String::new(),
            day: None,
            event: String::new(),
            door: Door::Ambitions,
            scale: None,
        });
    }
}

// --- Your level's five chases ------------------------------------------------------------------

/// What each chase asks of you, in a line.
fn chase_sub(code: &str) -> &'static str {
    match code {
        "L1" => "Win while the cap and the quarterback allow it",
        "L2" => "A top-12 starter at quarterback",
        "L3" => "Draft classes that hold up three years on",
        "L4" => "The owner's trust to run the football",
        "L5" => "Division titles in a row",
        "L6" => "Keep the state's best at home",
        "L7" => "Your brand against the conference",
        "L8" => "A school the draft knows for one position",
        "L9" => "Money without a say in your program",
        "L10" => "Inside the committee's 12",
        "L11" => "The town behind the program",
        "L12" => "Deep runs in the state playoffs",
        "L13" => "College coaches who trust your word",
        "L14" => "Your system in the feeder schools",
        _ => "A door to the next job",
    }
}

/// When each chase is judged, and the day where the calendar has one.
fn chase_when(w: &World, code: &str) -> (&'static str, Option<Date>, &'static str) {
    match code {
        "L1" => ("Each league year", None, "March"),
        "L3" | "L8" => ("The draft", None, "late April"),
        "L5" => ("Black Monday", Some(upcoming(w, |y| y.black_monday)), ""),
        "L6" | "L13" => {
            let early = w.dates.early_signing.filter(|&d| d >= w.today);
            match early {
                Some(d) => ("When they sign · early signing", Some(d), ""),
                None => ("Signing day", Some(upcoming(w, |y| y.signing_day)), ""),
            }
        }
        "L7" => ("Each year", None, "after the season"),
        "L9" => ("Each year", None, "with the donors"),
        // The day of the season the card reads, past or to come.
        "L10" => {
            let season = match w.seat_team() {
                Some((Level::College, p)) => crate::world::legacy::college::resume_season(w, p),
                _ => w.year,
            };
            ("Selection day", Some(w.season_dates(season).selection_day), "")
        }
        "L12" => ("The state playoffs", None, "November"),
        "L14" => ("Each year", None, "the feeders' seasons"),
        "L15" => ("When a job opens", None, ""),
        _ => ("Each season", None, "after the season"),
    }
}

fn chase_group(w: &World, b: &mut Board) {
    let Some((level, five)) = view::five(w) else { return };
    b.heads.push(Head {
        group: Group::Chases,
        title: "Your five chases".into(),
        sub: format!("{} · each light from its own words", view::five_title(level)),
        word: None,
        above: None,
    });
    for c in &five {
        let (judged, day, words) = chase_when(w, c.code);
        let event = match (c.code, judged) {
            (_, j) if j.starts_with("When they") => "Early signing".to_string(),
            (_, j) => j.to_string(),
        };
        b.rows.push(Row {
            group: Group::Chases,
            light: c.light,
            goal: c.name.clone(),
            sub: chase_sub(c.code).into(),
            code: Some(c.code),
            now: format!("{} · {}", c.word, c.line),
            judged: judged.into(),
            when: day.map_or_else(|| words.to_string(), |d| when(w, d)),
            day,
            event,
            door: Door::Chase(c.code),
            scale: None,
        });
    }
}

// --- Your family and the fans ------------------------------------------------------------------

fn others_group(w: &World, team: Team, b: &mut Board) {
    let others: Vec<ambitions::Other> =
        ambitions::others(w).into_iter().filter(|o| o.who == "Family" || o.who == "Fans").collect();
    if others.is_empty() {
        return;
    }
    b.heads.push(Head {
        group: Group::Others,
        title: "Also holding you to it".into(),
        sub: "Your family and the fans".into(),
        word: None,
        above: None,
    });
    for o in others {
        if o.who == "Family" {
            b.rows.push(Row {
                group: Group::Others,
                light: if o.warn { Light::Off } else { Light::On },
                goal: o.text,
                sub: "Your family".into(),
                code: None,
                now: cap(&o.status),
                judged: if o.until.is_some() { "The graduation".into() } else { "Each year".into() },
                when: o.until.map_or_else(String::new, |y| y.to_string()),
                day: None,
                event: String::new(),
                door: Door::Nowhere,
                scale: None,
            });
        } else {
            // This year's game: the fans read it as the boss's rival goal is read.
            let r = standing::of(w, team, GoalKind::BeatRival, w.year);
            let (_, day, event) = judged_by(w, team, GoalKind::BeatRival, w.year);
            b.rows.push(Row {
                group: Group::Others,
                light: r.light(),
                goal: o.text,
                sub: "The fans".into(),
                code: None,
                now: format!("{} · {}", cap(&o.status), r.now),
                judged: "Each year's game".into(),
                when: day.map_or_else(String::new, |d| when(w, d)),
                day,
                event,
                door: Door::Schedule,
                scale: None,
            });
        }
    }
}

// --- The next verdict --------------------------------------------------------------------------

fn next_verdict(w: &World, rows: &[Row]) -> Option<Next> {
    let open = |r: &&Row| r.light != Light::Coming && !r.light.decided();
    let day = rows.iter().filter(open).filter_map(|r| r.day).filter(|&d| d >= w.today).min()?;
    let on: Vec<&Row> = rows.iter().filter(open).filter(|r| r.day == Some(day)).collect();
    Some(Next {
        day,
        event: on.first().map_or_else(String::new, |r| r.event.clone()),
        goals: on.iter().map(|r| r.goal.clone()).collect(),
    })
}
