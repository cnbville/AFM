//! Bosses as people, their goals and your meetings with them (people topic
//! 12; final build lane 6). Every boss is a person drawn from the team's
//! cast (the athletic director and the president at a college, the owner
//! and his president at an NFL club, the principal, the athletic director
//! and the superintendent at a high school) with trust in you that moves
//! with results against his goals, how you handle trouble, money and the
//! media, and how you treat him.
//!
//! Goals are set in meetings on each level's real calendar: your first
//! meeting, then before each season (the college AD in summer, the owner
//! after the draft, the principal before school starts), a check-in at
//! midseason and a review after the last game. You negotiate them: argue
//! for a lower bar, take a higher one for more time and money. He tells you
//! in words, never as a score. What you can ask for: staff money, a
//! facility project, recruiting money, NIL money, roster spots, an extension.
//!
//! His trust feeds your own reviews (`review_push`) and a big booster's
//! patience (`booster_push`). Sizes are Claude's picks (proposed, not
//! confirmed).

use super::bar_goals;
use super::cast::{self, Cast, CastRef, Role, Want};
use super::claims;
use super::scene::{self, Doc, DocRow, Kind, Pick, Scene, Who};
use super::voice::{Facts, Speaker};
use super::{Team, facts};
use crate::calendar::{Date, Level, Loudness, Weekday};
use crate::same::Same;
use crate::world::World;
use crate::world::bar::{self, Rung};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GoalKind {
    /// Win at least this many games.
    Wins(u8),
    /// A bowl (college), the playoffs (NFL and high school).
    Postseason,
    /// A conference or division title.
    Title,
    BeatRival,
    /// A recruiting class in the top this many of the conference.
    Recruiting(u8),
    /// No arrests, no NCAA cases, no suspensions that reach the news.
    Clean,
    /// Grades: no player academically ineligible (APR at a college).
    Grades,
    /// Develop the young players: a patient owner's rebuild, judged on the
    /// young men you start the season with against men their age at the
    /// level (`develop`).
    Develop,
    /// Fill the stadium.
    Crowds,
    /// A season term you bargained (lane N2; `terms.rs`): a rank, wins, a
    /// postseason, a title, a player's season.
    Measure(super::usage::Usage),
    /// A recruiting goal from the list of 63 (Ground lane G6,
    /// `ground::campaign::goals`): the one or two he holds you to in his
    /// talk after signing day.
    Campaign(crate::world::ground::campaign::goals::Aim),
    /// A milestone of the level's ladder past the ones above (lane PB3): the
    /// conference title game, the playoff, a round of it, the title.
    Reach(Rung),
    /// Win every game: the next step where the bar sits at the top.
    Unbeaten,
}

/// "Reach the playoff quarterfinals", as each level says its milestones.
fn reach_words(r: Rung, level: Level) -> String {
    match (r, level) {
        (Rung::Playoffs, Level::College) => "make the playoff".into(),
        (Rung::Playoffs, _) => "make the playoffs".into(),
        (Rung::TitleGame, _) => "play in the conference title game".into(),
        (Rung::Round(0), Level::Nfl) => "play in the Super Bowl".into(),
        (Rung::Round(1), Level::Nfl) => "play in the conference title game".into(),
        (Rung::Round(2), Level::Nfl) => "reach the divisional round".into(),
        (Rung::Title, Level::Nfl) => "win the Super Bowl".into(),
        (Rung::Round(0), Level::HighSchool) => "play for a state title".into(),
        (Rung::Round(1), Level::HighSchool) => "reach the state semifinals".into(),
        (Rung::Round(2), Level::HighSchool) => "reach the state quarterfinals".into(),
        (Rung::Title, Level::HighSchool) => "win a state title".into(),
        (Rung::Round(0), _) => "play for the national title".into(),
        (Rung::Round(1), _) => "reach the national semifinals".into(),
        (Rung::Round(2), _) => "reach the national quarterfinals".into(),
        (Rung::Title, _) => "win the national title".into(),
        (Rung::Round(_), _) => format!("reach {} in the playoffs", r.words()),
        _ => format!("reach {}", r.words()),
    }
}

impl GoalKind {
    pub fn words(self, level: Level) -> String {
        match self {
            GoalKind::Wins(n) => format!("win at least {n} {}", super::noun(n, "game")),
            GoalKind::Postseason => match level {
                Level::College => "go to a bowl".into(),
                _ => "make the playoffs".into(),
            },
            GoalKind::Title => match level {
                Level::Nfl => "win the division".into(),
                Level::HighSchool => "win the district".into(),
                _ => "win the conference".into(),
            },
            GoalKind::BeatRival => "beat the rival".into(),
            GoalKind::Recruiting(n) => format!("sign a top-{n} class in the conference"),
            GoalKind::Clean => match level {
                Level::Nfl => "keep the club out of trouble".into(),
                _ => "keep the program out of trouble".into(),
            },
            GoalKind::Grades => match level {
                Level::College => "keep the academic progress rate up".into(),
                _ => "keep the players eligible for grades".into(),
            },
            GoalKind::Develop => "develop the young players".into(),
            GoalKind::Crowds => "fill the stadium".into(),
            // A season term as a goal, said like the others ("reach at
            // least 9 wins this season").
            GoalKind::Measure(u) => {
                let s = super::terms::words(&u);
                match u.what {
                    super::usage::What::Honor => s.replacen("makes ", "make ", 1),
                    super::usage::What::Title => format!("win {s}"),
                    super::usage::What::Rank => format!("finish {s}"),
                    _ => format!("reach {s}"),
                }
            }
            GoalKind::Campaign(a) => {
                let d = a.def();
                let name = d.name.replace("{n}", &a.n.to_string());
                let name = crate::text::lower_first(&name);
                format!("meet the class goal you agreed: {name}")
            }
            GoalKind::Reach(r) => reach_words(r, level),
            GoalKind::Unbeaten => "go unbeaten".into(),
        }
    }
}

/// A goal your boss set, and how it ended.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Goal {
    pub kind: GoalKind,
    pub season: i32,
    /// You argued it down (-1), took it as set (0) or raised it (+1).
    pub deal: i8,
    pub met: Option<bool>,
    pub set_on: Date,
    /// A bar you put up yourself in a talk (live talks v3, `folk::asked`):
    /// the goals meeting keeps it in place of its own goal of that kind.
    /// False in a file from before it.
    #[serde(default)]
    pub talk: bool,
    /// What it is to him (lane PB3): 0 expected, 1 a good year, 2 a special
    /// one (`bar_goals`). Only an expected goal can count against you.
    #[serde(default)]
    pub tier: u8,
}

/// One goal you moved in a talk with him: what he set and what stands now,
/// none when he took it off.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct GoalMove {
    pub season: i32,
    pub was: GoalKind,
    pub now: Option<GoalKind>,
    pub on: Date,
}

/// What he expects of a season, as it stands.
pub(crate) fn expected(w: &World, season: i32) -> Vec<GoalKind> {
    w.folk.goals.iter().filter(|g| g.season == season && g.tier == 0).map(|g| g.kind).collect()
}

/// Keeps what moved since `was` was read (`expected`): the first bar he
/// set stays the old one however often it moves, and a goal moved back to
/// it is no move at all.
pub(crate) fn goals_moved(w: &mut World, season: i32, was: &[GoalKind]) {
    let now = expected(w, season);
    for &k in was.iter().filter(|k| !now.contains(k)) {
        let to = now.iter().copied().find(|n| super::asked::same(n, &k) && !was.contains(n));
        match w.folk.goal_moves.iter_mut().find(|m| m.season == season && m.now == Some(k)) {
            Some(m) => m.now = to,
            None => w.folk.goal_moves.push(GoalMove { season, was: k, now: to, on: w.today }),
        }
    }
    w.folk.goal_moves.retain(|m| m.season != season || m.now != Some(m.was));
}

/// How a goal came to be what it is: a word for the list, and the bar he
/// had set first when you moved it.
pub fn deal_words(w: &World, g: &Goal, level: Level) -> (&'static str, String) {
    let was = w.folk.goal_moves.iter().find(|m| m.season == g.season && g.tier == 0 && m.now == Some(g.kind));
    let set = was.map_or(String::new(), |m| format!("It was: {}", m.was.words(level)));
    match g.deal {
        d if d < 0 && was.is_some() => ("Lowered", set),
        d if d < 0 => ("Kept", "You asked for time; this one stayed".into()),
        0 => ("As set", String::new()),
        _ if was.is_none() && g.talk => ("Yours", "You put it up yourself".into()),
        _ if was.is_none() => ("As set", String::new()),
        _ => ("Raised", set),
    }
}

/// The season's goals he took off when you asked for time.
pub fn dropped_goals(w: &World, season: i32) -> impl Iterator<Item = GoalKind> + '_ {
    w.folk.goal_moves.iter().filter(move |m| m.season == season && m.now.is_none()).map(|m| m.was)
}

/// The season's moved goals said old and new: "win at least 8 games is now
/// win at least 6 games". Empty when nothing moved.
pub(crate) fn moves_said(w: &World, season: i32, level: Level) -> String {
    let v: Vec<String> = w
        .folk
        .goal_moves
        .iter()
        .filter(|m| m.season == season)
        .map(|m| match m.now {
            Some(n) => format!("\"{}\" is now \"{}\"", m.was.words(level), n.words(level)),
            None => format!("\"{}\" is off the list", m.was.words(level)),
        })
        .collect();
    crate::text::list(&v)
}

/// The meeting's page of what moved, old beside new.
fn moves_doc(w: &World, s: &mut Scene, season: i32, level: Level) {
    let rows: Vec<DocRow> = w
        .folk
        .goal_moves
        .iter()
        .filter(|m| m.season == season)
        .map(|m| DocRow {
            pid: None,
            cells: vec![
                crate::text::upper_first(&m.was.words(level)),
                m.now.map_or("Off the list".into(), |n| crate::text::upper_first(&n.words(level))),
            ],
        })
        .collect();
    if !rows.is_empty() {
        s.docs.push(Doc {
            title: format!("What changed for {season}"),
            note: "What he asked first, and what stands now.".into(),
            cols: vec!["It was".into(), "It is now".into()],
            rows,
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AskKind {
    StaffMoney,
    Facility,
    RecruitingMoney,
    NilMoney,
    RosterSpots,
    Extension,
}

impl AskKind {
    pub fn words(self) -> &'static str {
        match self {
            AskKind::StaffMoney => "more money for your staff",
            AskKind::Facility => "a facility project",
            AskKind::RecruitingMoney => "a bigger recruiting budget",
            AskKind::NilMoney => "more NIL and revenue-sharing money",
            AskKind::RosterSpots => "practice-squad money",
            AskKind::Extension => "an extension",
        }
    }
    pub(crate) fn code(self) -> u32 {
        match self {
            AskKind::StaffMoney => 0,
            AskKind::Facility => 1,
            AskKind::RecruitingMoney => 2,
            AskKind::NilMoney => 3,
            AskKind::RosterSpots => 4,
            AskKind::Extension => 5,
        }
    }
    fn from_code(c: u32) -> AskKind {
        match c {
            1 => AskKind::Facility,
            2 => AskKind::RecruitingMoney,
            3 => AskKind::NilMoney,
            4 => AskKind::RosterSpots,
            5 => AskKind::Extension,
            _ => AskKind::StaffMoney,
        }
    }
    pub fn at(self, level: Level) -> bool {
        match self {
            AskKind::NilMoney | AskKind::RecruitingMoney => level == Level::College,
            AskKind::RosterSpots => level == Level::Nfl,
            // A high school coach works a year at a time on the district's
            // scale: there is no deal to extend.
            AskKind::Extension => level != Level::HighSchool,
            _ => true,
        }
    }
}

/// Something you asked for, and his answer.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ask {
    pub kind: AskKind,
    pub date: Date,
    pub granted: bool,
    pub words: String,
}

/// Your boss at this team.
pub fn boss(w: &World, team: Team) -> Cast {
    cast::get(w, CastRef::new(team, cast::boss_role(team), 0))
}

/// Whose trust in you your job at this team rests on: your boss's, or your
/// head coach's when you are his assistant.
fn answer_to(w: &World, team: Team) -> u64 {
    match w.your_boss() {
        Some(hc) if Team::seat(w) == Some(team) => super::coach_key(hc),
        _ => boss(w, team).key(),
    }
}

/// The man you answer to at a team, for the screens: your boss, or your head
/// coach when you're his assistant.
pub struct Over {
    pub name: String,
    pub link: String,
    pub title: String,
    pub she: bool,
    /// The year he took his job.
    pub since: i32,
    /// The world's coach he is, when he is your head coach.
    pub coach: Option<usize>,
    /// Your boss as the cast keeps him, when he isn't.
    pub cast: Option<Cast>,
    /// His trust in you (0-1) and what it means in words.
    pub trust: f32,
    pub words: String,
}

pub fn over_you(w: &World, team: Team) -> Over {
    let trust = trust(w, team);
    if let Some(hc) = w.your_boss().filter(|_| Team::seat(w) == Some(team)) {
        let c = &w.coaches[hc];
        return Over {
            name: c.name.clone(),
            link: super::coach_link(w, hc),
            title: "Head coach".into(),
            she: false,
            since: c.job.map_or(w.year, |j| j.first_season()),
            coach: Some(hc),
            cast: None,
            trust,
            words: head_words(trust, fell(w, team)).into(),
        };
    }
    let b = boss(w, team);
    Over {
        name: b.name.clone(),
        link: b.link(),
        title: b.title.clone(),
        she: b.she,
        since: b.since,
        coach: None,
        trust,
        words: trust_words(trust, fell(w, team), b.she),
        cast: Some(b),
    }
}

/// Where you stand with your head coach, as his assistant, in one sentence.
fn head_words(t: f32, fell: bool) -> &'static str {
    match t {
        t if t >= 0.75 => "He leans on you and says so to the staff.",
        t if t >= 0.6 => "He is pleased with your work.",
        t if t >= LOW => "He is watching how you do.",
        t if t >= 0.3 && fell => "He is losing patience with you.",
        _ if fell => "He is thinking about a change at your job.",
        t if t >= 0.3 => "He isn't sold on you yet.",
        _ => "He has real doubts about you. You haven't had time to change his mind.",
    }
}

/// The trust in you of the man you answer to, 0-1.
pub fn trust(w: &World, team: Team) -> f32 {
    w.folk.mine.trust_of(answer_to(w, team)).unwrap_or(0.5)
}

/// Whether the man you answer to trusts you less than he did.
pub fn fell(w: &World, team: Team) -> bool {
    w.folk.mine.fell(answer_to(w, team))
}

/// Moves the trust in you of the man you answer to.
pub(crate) fn nudge(w: &mut World, team: Team, by: f32) {
    let key = answer_to(w, team);
    w.folk.mine.nudge(key, by);
}

/// Under this, a boss is unhappy or not convinced.
pub const LOW: f32 = 0.45;

/// How the people you answer to feel about you, in a few words: one scale
/// for the boss page, the Home card and the school desk (bug 32). `fell`:
/// his trust has dropped under you (`Mine::fell`). A man who only just met
/// you can doubt you, but he has no patience to lose yet.
pub fn trust_short(t: f32, fell: bool) -> &'static str {
    match t {
        t if t >= 0.75 => "Firmly behind you",
        t if t >= 0.6 => "Pleased with you",
        t if t >= LOW => "Watching how it goes",
        t if t >= 0.3 && fell => "Losing patience",
        _ if fell => "Wants a change",
        t if t >= 0.3 => "Not sold on you yet",
        _ => "Has real doubts about you",
    }
}

/// The same said of anyone who feels it, as a clause: "he is losing
/// patience".
pub fn trust_clause(t: f32, fell: bool, she: bool) -> String {
    let short = crate::text::lower_first(trust_short(t, fell));
    let he = if she { "she" } else { "he" };
    if t < 0.3 { format!("{he} {short}") } else { format!("{he} is {short}") }
}

/// How your boss feels about you, as a sentence on the same scale, with
/// the boss's own pronoun.
pub fn trust_words(t: f32, fell: bool, she: bool) -> String {
    let (he, him) = if she { ("She", "her") } else { ("He", "him") };
    match t {
        t if t >= 0.75 => format!("{he} is firmly behind you and says so in public."),
        t if t >= 0.6 => format!("{he} is pleased with you."),
        t if t >= LOW => format!("{he} is watching how it goes."),
        t if t >= 0.3 && fell => format!("{he} is losing patience, and the people around {him} know it."),
        _ if fell => format!("{he} wants a change. The people above {him} are asking questions."),
        t if t >= 0.3 => format!("{he} isn't sold on you yet. Show {him} something."),
        _ => format!(
            "{he} has real doubts about you, and you haven't had time to change {}.",
            if she { "her mind" } else { "his mind" }
        ),
    }
}

/// Where the season stands against the bar he set (talk facts item 15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// On course for a win or more over his bar.
    Ahead,
    /// Within a win of it either way.
    On,
    /// On course to miss it by a win or more.
    Behind,
}

impl Pace {
    /// The word the bank part is named by (`boss.mid.reply.ahead`).
    pub fn key(self) -> &'static str {
        match self {
            Pace::Ahead => "ahead",
            Pace::On => "on",
            Pace::Behind => "behind",
        }
    }
}

/// The record is ahead or behind his bar when the wins it is on course
/// for are this many over or under it. Claude's size, proposed, not
/// confirmed.
pub const PACE_BAND: f64 = 1.0;

/// How far an answer to a season review with a miss moves his trust: owning
/// the miss or asking what he needs to see, and pointing to a goal that was
/// met. The midseason check-in's own two sizes. Cain's yes, 2026-11-13.
pub const REVIEW_OWN_TRUST: f32 = 0.02;
pub const REVIEW_POINT_TRUST: f32 = 0.04;

/// How the season is going against his win goal: the wins the record is on
/// course for over the whole schedule, against the bar he set (half the
/// games when he set none). None before a game has been played.
pub fn pace(w: &World, team: Team) -> Option<Pace> {
    let bar = w.folk.goals.iter().filter(|g| g.season == w.year && g.tier == 0).find_map(|g| match g.kind {
        GoalKind::Wins(n) => Some(n as f64),
        _ => None,
    });
    pace_to(w, team, bar)
}

/// How the record is heading against a bar of wins (half the games when
/// None): the wins it is on course for over the whole schedule. The
/// scoreboard reads every wins goal with it (`standing`), so its light and
/// his check-in read the season the same way. None before a game.
pub fn pace_to(w: &World, team: Team, bar: Option<f64>) -> Option<Pace> {
    let (wn, l) = facts::record_now(w, team);
    let played = (wn + l) as f64;
    if played == 0.0 {
        return None;
    }
    let total = (facts::team_games(w, team).len() as f64).max(played);
    let bar = bar.unwrap_or(total / 2.0);
    let on_course = wn as f64 / played * total;
    Some(if on_course >= bar + PACE_BAND {
        Pace::Ahead
    } else if on_course <= bar - PACE_BAND {
        Pace::Behind
    } else {
        Pace::On
    })
}

/// His reply from the bank, or today's fixed line while the part has no
/// version he can say (talk facts item 15). `k` keeps each step's pen apart.
fn reply(w: &mut World, s: &Scene, b: &Cast, key: &str, f: &Facts, k: u64, fallback: &str) -> String {
    let spk = Speaker::cast(w, b);
    scene::bank_line(w, s, k, key, &spk, f, fallback)
}

/// What your boss expects of a season: the wins and the milestone your
/// program's bar asks for (`bar_goals`), and his own wants (topic 12).
pub(crate) fn draft_goals(w: &World, team: Team) -> Vec<GoalKind> {
    let level = team.level();
    let season = goal_season(w, team);
    let games = goal_games(w, team);
    let b = boss(w, team);
    let asks = bar_goals::asks(w, team, season);
    // Wins: what a season at the bar takes at this level, a patient boss a
    // little under it and an impatient one a little over; in your first
    // three seasons no more than a team like the one you took over wins by
    // then (`build_years`).
    let share = match &asks {
        Some(a) => a.share,
        // Another league keeps no bar, and a world with no season yet has
        // none: a little above the last three years' average.
        None => {
            let own = own_share(w, team) + 0.08;
            build_years(w, team).map_or(own, |g| own.min(g.share))
        }
    };
    let share = (share - 0.01 * (b.patience - 10.0)).clamp(0.1, 0.95);
    let need = (share * games).round().max(1.0) as u8;
    // The milestone he expects, or on a team without a bar the postseason a
    // record like its own reaches.
    let expected = match &asks {
        Some(a) => a.reach[0].zip(bar::at(w, team)).map(|(r, (at, _))| bar_goals::goal(at, r, games)),
        None => (own_share(w, team) > 0.5).then(|| bar_goals::at_level(w, team, GoalKind::Postseason)),
    };
    let rebuild = matches!(team, Team::Nfl(t) if w.clubs.get(t).is_some_and(|c| c.office.mode == crate::world::pro::office::Mode::Rebuild));
    let mut v = Vec::new();
    if rebuild {
        // An owner who chose the rebuild judges the young men first.
        v.push(GoalKind::Develop);
        v.push(GoalKind::Wins(need.min(9)));
    } else {
        v.push(GoalKind::Wins(need));
        v.extend(expected);
    }
    // At the top of the league the rival's game is always asked for.
    let on_top = !rebuild && matches!(expected, Some(GoalKind::Title | GoalKind::Reach(_)));
    let rival = facts::rival(w, team).is_some();
    if on_top && rival {
        v.push(GoalKind::BeatRival);
    }
    // His class goal came in his talk after signing day when he held you to
    // one there (Ground lane G6).
    if let Team::College(p) = team
        && !crate::world::ground::campaign::ad_set(w, season)
    {
        v.push(GoalKind::Recruiting(class_goal(w, p)));
    }
    if level != Level::Nfl {
        v.push(GoalKind::Grades);
    }
    if b.honesty >= 12.0 || level == Level::HighSchool {
        v.push(GoalKind::Clean);
    }
    if rival
        && !on_top
        && (b.ego >= 12.0
            || cast::all(w, team, Role::Booster)
                .iter()
                .any(|c| c.booster.as_ref().is_some_and(|x| x.wants.contains(&Want::BeatRival))))
    {
        v.push(GoalKind::BeatRival);
    }
    // Fill the stadium where the gates are kept (a college's and an NFL
    // club's books; another league keeps none, so nothing could judge it).
    if matches!(team, Team::College(_) | Team::Nfl(_)) && b.tight >= 13.0 {
        v.push(GoalKind::Crowds);
    }
    // What a ruling closed isn't his to ask for; a clean program is.
    if crate::world::infractions::arrive::closed_in(w, team, goal_season(w, team)) {
        v.retain(|&g| !needs_postseason(team, g));
        if !v.contains(&GoalKind::Clean) {
            v.insert(v.len().min(2), GoalKind::Clean);
        }
    }
    v.truncate(5);
    v
}

/// Every goal of the season with its tier: what he expects, then a good
/// year and a special one (lane PB3).
pub(crate) fn draft_all(w: &World, team: Team) -> Vec<(GoalKind, u8)> {
    let expected = draft_goals(w, team);
    let above = bar_goals::stretch(w, team, goal_season(w, team), &expected, goal_games(w, team));
    expected.into_iter().map(|g| (g, bar_goals::EXPECTED)).chain(above).collect()
}

/// The games a season runs, from the team's last one.
pub(crate) fn goal_games(w: &World, team: Team) -> f64 {
    facts::seasons(w, team, 1).last().map_or(12, |s| s.wins + s.losses).max(10) as f64
}

/// The team's own win share over its last three seasons.
fn own_share(w: &World, team: Team) -> f64 {
    let last = facts::seasons(w, team, 3);
    if last.is_empty() {
        return 0.5;
    }
    last.iter().map(|s| s.wins as f64 / (s.wins + s.losses).max(1) as f64).sum::<f64>() / last.len() as f64
}

/// The class he asks for in the conference: the program's own place there
/// by its bar, never the last quarter of the league (a boss doesn't ask for
/// a bottom class); without a bar, the top six.
fn class_goal(w: &World, p: usize) -> u8 {
    bar_goals::conference_rank(w, p).map_or(6, |(rank, of)| rank.clamp(2, (of * 3 / 4).max(3)) as u8)
}

/// Whether a goal can only be met in a postseason a ruling can close: a
/// bowl or the playoffs, and at a college the conference title, whose game
/// a banned team is left out of. A high school's district title is won in
/// its regular season.
fn needs_postseason(team: Team, g: GoalKind) -> bool {
    use super::usage::What;
    let college = matches!(team, Team::College(_));
    match g {
        GoalKind::Postseason => true,
        GoalKind::Title => college,
        GoalKind::Reach(r) => bar_goals::played_after(team, r),
        GoalKind::Measure(u) => u.what == What::Postseason || (college && u.what == What::Title),
        _ => false,
    }
}

/// A ruling closed your team's postseason: what your boss had asked for
/// there comes off his list, and a clean program goes on it. The goals he
/// took off, in words. Nothing changes with no ban running.
pub(crate) fn hold_to_ban(w: &mut World) -> Vec<String> {
    let Some(team) = Team::run(w) else { return Vec::new() };
    let level = team.level();
    let closed = |w: &World, y: i32| crate::world::infractions::arrive::closed_in(w, team, y);
    let off: Vec<(GoalKind, i32)> = w
        .folk
        .goals
        .iter()
        .filter(|g| g.met.is_none() && needs_postseason(team, g.kind) && closed(w, g.season))
        .map(|g| (g.kind, g.season))
        .collect();
    w.folk.goals.retain(|g| g.met.is_some() || !off.contains(&(g.kind, g.season)));
    let today = w.today;
    for &(_, season) in &off {
        if !w.folk.goals.iter().any(|g| g.season == season && g.kind == GoalKind::Clean) {
            w.folk.goals.push(Goal {
                kind: GoalKind::Clean,
                season,
                deal: 0,
                met: None,
                set_on: today,
                talk: false,
                tier: bar_goals::EXPECTED,
            });
        }
    }
    let mut words: Vec<String> = Vec::new();
    for (k, _) in off {
        let t = format!("\"{}\"", k.words(level));
        if !words.contains(&t) {
            words.push(t);
        }
    }
    if let Team::High(h) = team
        && closed(w, w.front_office.school.goals_year)
    {
        crate::world::front_office::school::no_playoff_goal(w, h);
    }
    words
}

/// What a team wins `k` seasons after one it finished at a win share of
/// `last`, with `prior` its average over the (up to four) seasons before
/// that: `[constant, last, prior]` for one, two and three seasons on. Fitted
/// on every FBS season 2005-2025 with 6+ games (CFBD's schedules,
/// sportsdataverse `cfb_schedules`; 2,211, 2,078 and 1,947 seasons, 0.18 to
/// 0.20 of a season's share off either way). Teams after a coach was forced
/// out win the same (185 changes in `coach_firings.json`: a team at 0.25 or
/// under won 0.34, 0.40 and 0.46 in the new coach's first three seasons,
/// every team at 0.25 or under 0.35 the next season).
const BUILD_AHEAD: [[f64; 3]; 3] = [[0.177, 0.421, 0.242], [0.241, 0.192, 0.347], [0.264, 0.146, 0.347]];

/// The seasons a boss gives a new head coach to build (`BUILD_AHEAD`'s
/// three; after them his own record is the read).
pub(crate) const BUILD_SEASONS: u32 = 3;

/// Your build years at a team: which of your first seasons as its head
/// coach the goals are for, the team you took over and what a team like
/// it wins by then.
#[derive(Clone, Debug)]
pub(crate) struct Build {
    /// Your season as head coach here: 1, 2 or 3.
    pub season: u32,
    /// The team's last season before yours.
    pub took: facts::Season,
    /// The win share a team like that reaches by this season: the real
    /// path from the record you took over (`BUILD_AHEAD`), or one season on
    /// from your own last record when that asks more.
    pub share: f64,
}

/// Your first three seasons as head coach of `team` when the team you took
/// over had fallen below its program's bar (none after, none for a team
/// with no season before yours or one you took over at its level): a boss judges a new coach on how
/// far he has brought the team he took over, the way real teams climb back,
/// not on the program's last three years (proposed, not confirmed).
pub(crate) fn build_years(w: &World, team: Team) -> Option<Build> {
    let you = w.career.as_ref().map(|c| c.coach)?;
    // Another league's seasons keep no head coach, so none reads as yours.
    if matches!(team, Team::Other(_)) {
        return None;
    }
    let season = goal_season(w, team);
    let all: Vec<facts::Season> =
        facts::seasons(w, team, usize::MAX).into_iter().filter(|s| s.year < season && s.wins + s.losses > 0).collect();
    let mine = all.iter().rev().take_while(|s| s.coach == Some(you)).count();
    let k = mine as u32 + 1;
    if k > BUILD_SEASONS {
        return None;
    }
    let before = &all[..all.len() - mine];
    let took = before.last()?.clone();
    let share = |s: &facts::Season| s.wins as f64 / (s.wins + s.losses).max(1) as f64;
    // The program's own level is the bar it had lived up to when you came
    // (lane PB3), in the win share a season at that bar takes; the four
    // seasons before where the team keeps no bar.
    let prior: Vec<f64> = before.iter().rev().skip(1).take(4).map(share).collect();
    let four = if prior.is_empty() { share(&took) } else { prior.iter().sum::<f64>() / prior.len() as f64 };
    let lived = bar::at(w, team).zip(bar::book(w, team)).and_then(|((at, _), b)| {
        let came = took.year;
        let then = b.seasons.iter().find(|m| m.year == came).map_or(b.bar, |m| m.bar);
        bar::share_at(w, at, f64::from(then?))
    });
    let prior = lived.unwrap_or(four);
    // A team you took over at its own level or above is no build: his
    // usual read stands.
    if share(&took) >= prior {
        return None;
    }
    let ahead = |k: usize, last: f64| {
        let c = BUILD_AHEAD[k];
        c[0] + c[1] * last + c[2] * prior
    };
    let mut path = ahead(k as usize - 1, share(&took));
    // You've already brought it further than the path: one season on from
    // your own last record.
    if let Some(last) = all.last().filter(|_| mine > 0) {
        path = path.max(ahead(0, share(last)));
    }
    Some(Build { season: k, took, share: path })
}

/// The season the goals are for: the next one before kickoff.
pub fn goal_season(w: &World, team: Team) -> i32 {
    let kickoff = match team {
        // Another league's opener (the CFL's June, a spring league's
        // March; minor bug B40).
        Team::Other(f) => crate::world::pro::other::season_span(crate::world::pro::other::league_of(f), w.year)
            .map_or(w.dates.nfl_kickoff, |x| x.0),
        _ if team.level() == Level::Nfl => w.dates.nfl_kickoff,
        _ => w.dates.fall_camp,
    };
    if w.today <= kickoff.add(30) { w.year } else { w.year + 1 }
}

fn meeting_open(w: &mut World, s: &mut Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    let level = team.level();
    let b = boss(w, team);
    if super::farewell::ours(s) {
        super::farewell::open(w, s, &b);
        return;
    }
    s.who.push(Who::Cast(b.r.token()));
    if super::boss_moments::ours(s) {
        super::boss_moments::open(w, s, team, &b);
        return;
    }
    if super::owner_press::ours(s) {
        super::owner_press::open(w, s, &b);
        return;
    }
    let spk = Speaker::cast(w, &b);
    let mut f = super::takeover::base_facts(w, team);
    f.set("boss", b.first().to_string());
    let mut pen = scene::pen(w, s, 1);
    // s.c: 0 the first meeting or a preseason one, 1 midseason, 2 the review.
    match s.c {
        1 => {
            let (wn, l) = facts::record_now(w, team);
            f.set("record", format!("{wn}-{l}"));
            s.narrate(format!("{} wants a word at the midpoint. The team is {wn}-{l}.", b.link()));
            // His opener asks what your answers answer, and one that
            // assumes a bad stretch (or a good one) waits for one.
            let pace = pace(w, team);
            if let Some(p) = pace {
                f.set("pace", p.key());
            }
            // Each question your words answer (`boss.a.mid`, `data/lines/asked.txt`),
            // said after the sentence the season backs.
            let asked = pen.ask("boss.mid.open", "boss.a.mid", &spk, &f);
            let you = Speaker::you(w);
            let angle = asked.as_ref().and_then(|x| x.1.clone());
            let mut tail = |p: &str| pen.answer("boss.a.mid", angle.as_deref(), p, &you, &f);
            let tails = [tail("30"), tail("31"), tail("32")];
            s.them(
                &b.name,
                asked.map_or_else(|| format!("{wn} and {l}. Talk to me. What do you see?"), |x| x.0),
                Some(boss_tell(&b, trust(w, team))),
            );
            // What you can say rests on where the season stands and who is
            // hurt (talk facts item 15): an option is on the table because
            // its fact is true.
            let rec = format!("{wn}-{l}");
            let said = |k: usize, lead: String, plain: &str| {
                format!("\"{}\"", format!("{lead} {}", tails[k].as_deref().unwrap_or(plain)).trim_end())
            };
            let (label, hint) = match pace {
                Some(Pace::Ahead) => (
                    said(0, format!("We're {rec}, ahead of where you thought."), "Here's why."),
                    "Honest about the good; he likes being told.",
                ),
                Some(Pace::Behind) => (
                    said(0, format!("We're {rec}, and it isn't good enough."), "Here's what I see."),
                    "Straight talk about a bad stretch; he likes being told early.",
                ),
                _ => (
                    said(0, format!("We're {rec}, about where we should be."), "Here's what I see."),
                    "Straight talk; he likes being told.",
                ),
            };
            s.pick(30, label, "Tell it straight", "calm", hint);
            if pace == Some(Pace::Behind) || l > wn {
                s.pick(
                    31,
                    said(1, "I'm not happy either.".into(), "Here's what changes."),
                    "Take the blame",
                    "firm",
                    "Owning it builds trust when it's true.",
                );
            }
            if let Some(p) = claims::team(w, team).get(claims::Kind::StartersOut) {
                let names = p.get("names").unwrap_or("our starters");
                let starters = p.get("starters").unwrap_or("starters");
                // Past three the sheet names the first three: "A, B and C"
                // reads "A, B, C and others".
                let names = if p.get("out").and_then(|x| x.parse::<u32>().ok()).is_some_and(|n| n > 3) {
                    format!("{} and others", names.replacen(" and ", ", ", 1))
                } else {
                    names.to_string()
                };
                s.pick(
                    32,
                    said(2, format!("We've been without {names}. That's {starters} out."), ""),
                    "Deflect",
                    "calm",
                    "He hears an excuse unless it's plainly true.",
                );
            }
        }
        2 => review_open(w, s, team, &b, &mut pen, &mut f),
        crate::world::ground::campaign::talk::CODE => {
            pen.put(w);
            crate::world::ground::campaign::talk::open(w, s, team);
            return;
        }
        REWARD => reward_open(w, s, team, &b),
        3 => {
            // You asked for the meeting: he gives you the time and waits.
            s.narrate(format!(
                "{} {}",
                b.link(),
                if b.patience <= 7.0 {
                    format!("checks {} watch as you sit down. You asked for this one.", b.his())
                } else {
                    format!("closes the door behind you. You asked for the time; {} gave it.", b.he())
                }
            ));
            s.them(
                &b.name,
                if b.warmth >= 13.0 { "Come on in. What's on your mind?" } else { "You wanted to see me." },
                Some(boss_tell(&b, trust(w, team))),
            );
            add_ask_picks(w, s, team);
        }
        _ => {
            let season = goal_season(w, team);
            // His lines name the season he sets the goals for, not the
            // calendar year the meeting falls in (a December takeover sets
            // next season's goals).
            f.set("year", season.to_string());
            // A bar you put up in a talk stays, in place of his own of that
            // kind (`asked::hold`).
            // A good or a special year goes once you hold yourself to as much.
            let kept: Vec<GoalKind> =
                w.folk.goals.iter().filter(|g| g.season == season && g.talk).map(|g| g.kind).collect();
            let goals: Vec<(GoalKind, u8)> = draft_all(w, team)
                .into_iter()
                .filter(|(g, tier)| {
                    !kept
                        .iter()
                        .any(|k| super::asked::same(k, g) && (*tier == 0 || super::commit::above(*g, *k) != Some(true)))
                })
                .collect();
            s.narrate(format!(
                "{} {}",
                b.link(),
                match level {
                    Level::Nfl => "has his notes for the season ahead.",
                    Level::College => "goes through what he expects this season.",
                    _ => "goes through what the school expects of the program.",
                }
            ));
            // A rules case you walked into and what the last one still
            // costs, before anything he asks of you (screen gap 4).
            for line in crate::world::infractions::arrive::raise(w) {
                s.them(&b.name, line, None);
            }
            // His opener and, about half the time, his point; your words
            // answer the last one he says (`boss.a.goals`).
            let open = pen.ask("boss.goals.open", "boss.a.goals", &spk, &f);
            let point = if pen.rng.chance(0.55) { pen.ask("boss.goals.point", "boss.a.goals", &spk, &f) } else { None };
            let angle = point.as_ref().or(open.as_ref()).and_then(|x| x.1.clone());
            let you = Speaker::you(w);
            let mut own = |p: &str| pen.answer("boss.a.goals", angle.as_deref(), p, &you, &f);
            let mine = [own("20"), own("21"), own("22")];
            let line = [open, point].into_iter().flatten().map(|x| x.0).collect::<Vec<_>>().join(" ");
            s.them(
                &b.name,
                if line.is_empty() { "Here's what I need from you this year.".into() } else { line },
                Some(boss_tell(&b, trust(w, team))),
            );
            let mut doc = Doc {
                title: format!("{}'s goals for {season}", b.first()),
                note: "Set in this meeting. You can argue them down or take on more. Only the expected ones can count against you; a good or a special year is rewarded.".into(),
                cols: vec!["Goal".into(), "It would be".into(), "Why he wants it".into()],
                rows: Vec::new(),
            };
            for g in &kept {
                doc.rows.push(DocRow {
                    pid: None,
                    cells: vec![
                        crate::text::upper_first(&g.words(level)),
                        bar_goals::tier_words(0).into(),
                        "The bar you put up yourself.".into(),
                    ],
                });
            }
            for (g, tier) in &goals {
                doc.rows.push(DocRow {
                    pid: None,
                    cells: vec![
                        crate::text::upper_first(&g.words(level)),
                        bar_goals::tier_words(*tier).into(),
                        why_goal(w, team, *g, *tier),
                    ],
                });
            }
            s.docs.push(doc);
            w.folk.goals.retain(|g| g.season != season || g.talk);
            let stands = expected(w, season);
            w.folk.goal_moves.retain(|m| m.season != season || m.now.is_some_and(|k| stands.contains(&k)));
            for (g, tier) in goals {
                w.folk.goals.push(Goal { kind: g, season, deal: 0, met: None, set_on: w.today, talk: false, tier });
            }
            let said =
                |k: usize, plain: &str| mine[k].as_ref().map_or_else(|| plain.to_string(), |x| format!("\"{x}\""));
            s.pick(
                20,
                said(0, "\"Done. I'd set them higher myself.\""),
                "Promise",
                "fiery",
                "He likes the ambition; the bar goes up and you'll be judged by it.",
            );
            s.pick(21, said(1, "\"Those are fair. We'll get there.\""), "Praise", "calm", "Goals as set.");
            // Asking for time rests on a reason you can name: a losing year.
            // Without one it is only an ask (talk facts item 15).
            let ask_time = match facts::seasons(w, team, 1).last() {
                Some(l) if l.losses > l.wins => {
                    format!("We were {}-{} last year. Give me a year to build it.", l.wins, l.losses)
                }
                _ => "Give me a year to build this the right way.".to_string(),
            };
            // Your answer to his question comes first, then the ask.
            let ask_time = match &mine[2] {
                Some(x) => format!("\"{x} {ask_time}\""),
                None => format!("\"{ask_time}\""),
            };
            s.pick(
                22,
                ask_time,
                "Tell it straight",
                "calm",
                "A lower bar now; a patient boss agrees, an impatient one remembers you asked.",
            );
        }
    }
    pen.put(w);
}

fn boss_tell(b: &Cast, t: f32) -> String {
    if t > 0.65 {
        format!("{} leans back. {} is comfortable with you.", b.first(), crate::text::upper_first(b.he()))
    } else if t < 0.35 {
        format!("{} doesn't sit down.", b.first())
    } else if b.temper >= 14.0 {
        format!("{} taps the table while you talk.", b.first())
    } else {
        format!("{} takes notes.", b.first())
    }
}

pub(crate) fn why_goal(w: &World, team: Team, g: GoalKind, tier: u8) -> String {
    // In your boss's own words: "she counts it".
    crate::world::pronoun::cast(w, boss(w, team).r).say(&why_goal_words(w, team, g, tier))
}

fn why_goal_words(w: &World, team: Team, g: GoalKind, tier: u8) -> String {
    let last = facts::seasons(w, team, 1);
    // A milestone's reason, and a stretch of any kind, is what the program
    // has done lately (lane PB3).
    if (tier > 0 || bar_goals::rung(team, g).is_some())
        && let Some(x) = bar_goals::why(w, team, g, tier)
    {
        return x;
    }
    match g {
        GoalKind::Wins(_) => match build_years(w, team) {
            // A build year: the reason is the team you took over.
            Some(g) if g.took.losses > g.took.wins => {
                let took = facts::season_words(&g.took);
                match g.season {
                    1 => format!("You took over a team that went {took}. This year I want it competitive."),
                    2 => format!("Year two of the build, from {took}. I want to see it climbing."),
                    _ => format!("Year three, from {took}. By now it should look like your team."),
                }
            }
            _ => last
                .last()
                .map_or("The fans expect it.".into(), |s| format!("Last year was {}.", facts::season_words(s))),
        },
        GoalKind::Postseason => "The money and the fans follow the postseason.".into(),
        GoalKind::Title => format!("This {} measures itself in titles.", team.house()),
        GoalKind::BeatRival => {
            facts::rival(w, team).map_or("It's the game people remember.".into(), |(r, game, a, b)| {
                if a + b > 0 {
                    format!("{} ({game}): the series is {a}-{b}.", r.name(w))
                } else {
                    format!("{} ({game}).", r.name(w))
                }
            })
        }
        GoalKind::Recruiting(_) => "The rankings are how the boosters judge a staff in February.".into(),
        GoalKind::Clean => "One arrest in the paper is a week of phone calls for him.".into(),
        GoalKind::Grades => format!(
            "The academic people report to the board: {} at most ruled out.",
            super::standing::grades_most(w, team)
        ),
        GoalKind::Develop => {
            "A rebuild: he wants the young players he gave you to grow faster than young players do elsewhere.".into()
        }
        GoalKind::Crowds => "Empty seats are lost money, and he counts it.".into(),
        GoalKind::Measure(_) => "It's the bar you agreed with him.".into(),
        GoalKind::Campaign(_) => "He set it the day after signing day.".into(),
        GoalKind::Reach(_) | GoalKind::Unbeaten => format!("This {} measures itself in titles.", team.house()),
    }
}

fn review_open(w: &mut World, s: &mut Scene, team: Team, b: &Cast, pen: &mut super::voice::Pen, f: &mut Facts) {
    let level = team.level();
    let season = s.b as i32;
    let ended = judge(w, team, season);
    // Only what he expected counts for or against you.
    let expected: Vec<(GoalKind, bool)> =
        ended.iter().filter(|v| v.tier == 0).filter_map(|v| v.met.map(|m| (v.kind, m))).collect();
    let met = expected.iter().filter(|x| x.1).count() as u32;
    let total = expected.len() as u32;
    s.docs.push(Doc {
        title: format!("The {season} review"),
        note: "What he set, and how it ended.".into(),
        cols: vec!["Goal".into(), "It would be".into(), "How it ended".into()],
        rows: ended
            .iter()
            .map(|v| DocRow {
                pid: None,
                cells: vec![
                    crate::text::upper_first(&v.kind.words(level)),
                    bar_goals::tier_words(v.tier).into(),
                    match (v.met, v.tier) {
                        (Some(true), _) => "Met".into(),
                        (Some(false), 0) => "Missed".into(),
                        (Some(false), _) => "Not this year".into(),
                        (None, _) => "Still being played".into(),
                    },
                ],
            })
            .collect(),
    });
    let share = if total == 0 { 0.5 } else { met as f32 / total as f32 };
    s.narrate(format!(
        "{} has the season in front of {}: {met} of the {total} things {} expected.",
        b.link(),
        b.him(),
        b.he()
    ));
    if crate::world::infractions::arrive::closed_in(w, team, season) {
        s.narrate(format!(
            "The postseason was closed to you, so {} judges the season on the games you played.",
            b.he()
        ));
    }
    f.set("met", met.to_string());
    let key = if share >= 0.67 {
        "boss.review.good"
    } else if share >= 0.34 {
        "boss.review.mixed"
    } else {
        "boss.review.bad"
    };
    let spk = Speaker::cast(w, b);
    // Your words answer the question he asks (`boss.a.review`).
    let asked = pen.ask(key, "boss.a.review", &spk, f);
    let angle = asked.as_ref().and_then(|x| x.1.clone());
    let you = Speaker::you(w);
    let mine: Vec<Option<String>> =
        ["50", "51", "52"].iter().map(|p| pen.answer("boss.a.review", angle.as_deref(), p, &you, f)).collect();
    let line = asked.map(|x| x.0).unwrap_or_default();
    s.them(
        &b.name,
        if line.is_empty() {
            (if share >= 0.67 {
                "That's the year we talked about. Let's keep it going."
            } else if share >= 0.34 {
                "Some of it was what I wanted. Some of it wasn't."
            } else {
                "I'm going to be honest with you: this isn't what we talked about."
            })
            .to_string()
        } else {
            line
        },
        Some(trust_words(trust(w, team), fell(w, team), b.she)),
    );
    // A review that missed something can be answered (talk facts item 15).
    // How the season ended moved his trust above; the answer adds a little
    // (`REVIEW_OWN_TRUST`, `REVIEW_POINT_TRUST`).
    if met < total {
        let missed = expected.iter().find(|x| !x.1).map(|x| x.0.words(level));
        let hit = expected.iter().find(|x| x.1).map(|x| x.0.words(level));
        if let Some(m) = missed {
            s.pick(
                50,
                match &mine[0] {
                    Some(x) => format!("\"We fell short of the goal to {m}. That's on me. {x}\""),
                    None => format!("\"We fell short of the goal to {m}. That's on me, and here is what changes.\""),
                },
                "Take the blame",
                "firm",
                "He hears you own it.",
            );
        }
        if let Some(h) = hit {
            s.pick(
                51,
                format!(
                    "\"We hit the goal to {h}. {}\"",
                    mine[1].as_deref().unwrap_or("That part of the plan worked.")
                ),
                "Tell it straight",
                "calm",
                "Fair, if the rest isn't dressed up behind it.",
            );
        }
        s.pick(
            52,
            format!("\"{}\"", mine[2].as_deref().unwrap_or("What do you need to see from us next year?")),
            "Ask",
            "calm",
            "He tells you what he'll judge.",
        );
    }
    add_ask_picks(w, s, team);
}

/// One goal of a season as he judges it: what it was to him, and whether
/// it was met (none while the playoffs it asks for are still being played).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub kind: GoalKind,
    pub tier: u8,
    pub met: Option<bool>,
}

/// His trust for a good year and a special one that came true (lane PB3;
/// proposed, not confirmed). Missing one costs nothing.
pub const GOOD_TRUST: f32 = 0.04;
pub const SPECIAL_TRUST: f32 = 0.08;
/// How far the share of his expected goals met moves his trust: half a
/// quarter either way from none met to all met.
const SHARE_TRUST: f32 = 0.25;

fn tier_trust(tier: u8) -> f32 {
    if tier >= bar_goals::SPECIAL { SPECIAL_TRUST } else { GOOD_TRUST }
}

/// The share of the goals he expected that were met, of those his season
/// has settled; half when nothing is.
fn expected_share(v: &[Verdict]) -> f32 {
    let done: Vec<bool> = v.iter().filter(|x| x.tier == 0).filter_map(|x| x.met).collect();
    if done.is_empty() { 0.5 } else { done.iter().filter(|&&m| m).count() as f32 / done.len() as f32 }
}

/// His verdict on a season: every goal he set read on the day
/// (`standing::of`, the scoreboard's own reading), kept on the goal, and
/// his trust moved by the share of the expected ones met and by a good or a
/// special year that came true. The review meeting runs it, and so does a
/// review you skipped (`hand`): he judges the season whether or not you
/// come. A season already judged keeps its verdicts; a playoff goal still
/// being played for waits for the last game (`settle`).
pub fn judge(w: &mut World, team: Team, season: i32) -> Vec<Verdict> {
    let goals: Vec<Goal> = w.folk.goals.iter().filter(|g| g.season == season).cloned().collect();
    // The first verdict on a season, or a later one on what was still open.
    let first = goals.iter().all(|g| g.met.is_none());
    let before: Vec<Verdict> = goals.iter().map(|g| Verdict { kind: g.kind, tier: g.tier, met: g.met }).collect();
    let after: Vec<Verdict> = before
        .iter()
        .map(|v| {
            let met = v.met.or_else(|| {
                let r = super::standing::of(w, team, v.kind, season);
                // The review is his verdict on everything but a playoff
                // goal still being played for.
                (r.decided || !super::standing::outlives_review(v.kind)).then_some(r.pass)
            });
            Verdict { met, ..*v }
        })
        .collect();
    for (g, v) in w.folk.goals.iter_mut().filter(|g| g.season == season).zip(&after) {
        g.met = v.met;
    }
    let fresh = before.iter().zip(&after).any(|(a, b)| a.met.is_none() && b.met.is_some());
    // The young men's count he judged stays on the board after the review.
    if before.iter().any(|v| v.met.is_none() && v.kind == GoalKind::Develop) {
        super::develop::freeze(w, team, season);
    }
    if fresh {
        let was = if first { 0.5 } else { expected_share(&before) };
        let won: f32 = before
            .iter()
            .zip(&after)
            .filter(|(a, b)| a.tier > 0 && a.met.is_none() && b.met == Some(true))
            .map(|(a, _)| tier_trust(a.tier))
            .sum();
        let b = boss(w, team);
        w.folk.mine.nudge(b.key(), SHARE_TRUST * (expected_share(&after) - was) + won);
    }
    after
}

/// The scene code of the talk he asks for after a good or a special year.
pub const REWARD: i64 = 5;
/// The reward picks' codes: 80 and up by `AskKind::code`, and the final say
/// on the roster, which only an NFL owner can hand over.
const REWARD_PICK: u32 = 80;
const SAY_PICK: u32 = 90;

/// What a season earned from him, in things he'll put behind you (lane
/// PB3): one for a good year, two for a special one. A good year is one of
/// his stretch goals met or a mark a rung step over the bar you were judged
/// by; the title, or his special goal, is a special one.
pub fn earned(w: &World, team: Team, season: i32) -> u8 {
    let met = w.folk.goals.iter().filter(|g| g.season == season && g.met == Some(true)).map(|g| g.tier).max();
    let over = season_over(w, team, season).unwrap_or(0.0);
    let title = super::standing::reached(w, team, season).0.contains(&Rung::Title);
    let by_mark = if title && over > 0.0 { 2 } else { u8::from(over >= bar_goals::GOOD_OVER) };
    met.unwrap_or(0).max(by_mark)
}

/// How many things he has put behind you for a season already.
fn given(w: &World, season: i32) -> u8 {
    if w.folk.mine.rewards.0 == season { w.folk.mine.rewards.1 } else { 0 }
}

/// How far a season stands over the bar you were judged by, on what it has
/// reached so far; none without a bar.
pub fn season_over(w: &World, team: Team, season: i32) -> Option<f64> {
    let (level, _) = bar::at(w, team)?;
    let you = w.career.as_ref()?.coach;
    let bar = bar::standing(w, team, you, season).bar?;
    let worths = match bar::book(w, team)?.seasons.last() {
        Some(m) if m.year == season => w.bars.worths(level, season),
        _ => bar::ahead(w, level, season),
    };
    let reached = super::standing::reached(w, team, season).0;
    let mark = if crate::world::infractions::arrive::closed_in(w, team, season) {
        bar::closed_mark(w, level, season, &reached, &worths, super::standing::record(w, team, season))
    } else {
        bar::mark(&reached, &worths)
    };
    Some(mark - bar)
}

/// Each morning after his review: the playoff goals the last game has
/// settled, and the talk a good or a special year earned you, once for
/// each thing he owes you.
fn settle(w: &mut World, team: Team, d: Date) {
    let Some(season) = w.folk.goals.iter().filter(|g| g.met.is_some()).map(|g| g.season).max() else { return };
    if super::standing::review_day(w, team, season).is_none_or(|r| !(1..=45).contains(&r.days_to(d))) {
        return;
    }
    if w.folk.goals.iter().any(|g| g.season == season && g.met.is_none()) {
        judge(w, team, season);
    }
    let asked = w.folk.scenes.iter().any(|s| s.kind == Kind::BossMeeting && s.c == REWARD && !s.done);
    if asked || earned(w, team, season) <= given(w, season) {
        return;
    }
    let mut s = Scene::new(Kind::BossMeeting, d.add(1), "After the season you gave them");
    s.c = REWARD;
    s.b = season as u64;
    s.team = Some(team);
    s.place = match team.level() {
        Level::Nfl => "The owner's suite".into(),
        Level::College => "The athletic director's office".into(),
        _ => "The principal's office".into(),
    };
    scene::add(w, s);
}

/// A talk he plays by his own choices, not a typed one: what he puts behind
/// you after a good year is a yes already.
pub fn by_picks(s: &Scene) -> bool {
    (s.kind == Kind::BossMeeting && s.c == REWARD) || super::boss_moments::ours(s) || super::farewell::ours(s)
}

fn reward_open(w: &World, s: &mut Scene, team: Team, b: &Cast) {
    let season = s.b as i32;
    let level = team.level();
    let owed = earned(w, team, season).max(1);
    let best = w
        .folk
        .goals
        .iter()
        .filter(|g| g.season == season && g.met == Some(true) && g.tier > 0)
        .max_by_key(|g| g.tier)
        .map(|g| g.kind.words(level));
    let did = match best {
        Some(x) => format!("You were asked for less, and you went out and did it: {x}."),
        None => "The season went past what anyone here asked of you.".into(),
    };
    s.narrate(format!("{} stands up when you walk in. {did}", b.link()));
    s.them(
        &b.name,
        if owed >= 2 {
            "Nobody here is going to forget this year. I want to put something behind it. What do you need?"
        } else {
            "That was more than I asked for. I'd like to put something behind it. What helps you most?"
        },
        Some(trust_words(trust(w, team), fell(w, team), b.she)),
    );
    reward_picks(w, s, team);
}

fn reward_picks(w: &World, s: &mut Scene, team: Team) {
    let level = team.level();
    let you = w.career.as_ref().map(|c| c.coach);
    let deal = you.is_some_and(|c| w.coaches[c].contract.is_some() && !crate::world::staff::interim::is_interim(w, c));
    for (k, label, hint) in [
        (
            AskKind::Extension,
            "A new deal for me",
            "He puts two more years and a raise on the table, and you talk out the rest.",
        ),
        (AskKind::StaffMoney, "More money for my staff", "Ten percent more for the staff pool, for good."),
        (AskKind::Facility, "Build something", "A yes to a project, where nothing is under way."),
        (AskKind::RecruitingMoney, "Put my staff on the road", "Ten percent more for travel and visits."),
        (AskKind::NilMoney, "Help me with the collective", "Eight percent more for your players' money."),
    ] {
        if !k.at(level) || (k == AskKind::Extension && !deal) || s.a & (1 << k.code()) != 0 {
            continue;
        }
        s.pick(REWARD_PICK + k.code(), format!("\"{label}.\""), "Ask", "warm", hint);
    }
    // After a special year an owner may hand his coach the final say.
    use crate::world::pro::office::Power;
    if let Team::Nfl(t) = team
        && earned(w, team, s.b as i32) >= 2
        && s.a & (1 << (SAY_PICK - REWARD_PICK)) == 0
        && w.clubs.get(t).is_some_and(|c| c.office.power == Power::Gm)
    {
        s.pick(
            SAY_PICK,
            "\"Give me the final say on the roster.\"",
            "Ask",
            "firm",
            "Your word settles it when you and the GM disagree on a player.",
        );
    }
}

/// One thing he puts behind you. Returns his words, and whether it was
/// given (a project can't start while another is under way).
fn reward_give(w: &mut World, team: Team, season: i32, code: u32) -> (bool, String) {
    let (gave, words) = if code == SAY_PICK {
        if let Team::Nfl(t) = team {
            w.clubs[t].office.power = crate::world::pro::office::Power::Coach;
        }
        (true, "It's your roster. When you two don't agree, I'll go with you.")
    } else {
        match try_grant(w, team, AskKind::from_code(code - REWARD_PICK)) {
            Ok(x) => (true, x),
            Err(x) => (false, x),
        }
    };
    if gave {
        let r = &mut w.folk.mine.rewards;
        *r = if r.0 == season { (season, r.1 + 1) } else { (season, 1) };
    }
    (gave, words.to_string())
}

fn reward_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let b = boss(w, team);
    let season = s.b as i32;
    let (gave, words) = reward_give(w, team, season, code);
    s.them(&b.name, words, None);
    // What he can't do now leaves the table and the rest stays on it; what
    // he gave isn't offered twice (`s.a` keeps the codes answered).
    s.a |= 1 << (code - REWARD_PICK);
    if gave {
        s.outcome.push(match code {
            SAY_PICK => "You have the final say on the roster.".into(),
            _ => format!("He put {} behind your season.", AskKind::from_code(code - REWARD_PICK).words()),
        });
    }
    if given(w, season) < earned(w, team, season) {
        reward_picks(w, s, team);
        if !s.picks.is_empty() {
            return;
        }
    }
    s.end();
}

/// A program's recruiting class's place in its conference in a season
/// (1 the best), as the services left it on its signing day; None when it
/// signed none.
pub fn class_rank(w: &World, p: usize, season: i32) -> Option<u32> {
    use crate::world::class_rank;
    class_rank::place(w, &class_rank::kept(w, season), p).conf_rank
}

/// Whether a goal is met in a season: its reading on the day it is asked
/// (`standing::of`). His review asks on its day, so the verdict is the
/// scoreboard's light on that day (sanity check J14).
pub fn goal_met(w: &World, team: Team, k: GoalKind, season: i32) -> bool {
    super::standing::of(w, team, k, season).pass
}

/// Whether a booster's want is met now (promises, takeover item 14).
pub fn want_met(w: &World, want: Want) -> bool {
    let Some(team) = Team::seat(w) else { return true };
    match want {
        Want::BeatRival => {
            let Some((r, ..)) = facts::rival(w, team) else { return true };
            let (_, ri) = r.parts();
            let (_, me) = team.parts();
            w.seat_games.iter().rev().find(|g| g.teams.contains(&ri) && g.teams.contains(&me)).is_some_and(|g| {
                let side = if g.teams[0] == me { 0 } else { 1 };
                g.stats.score[side] > g.stats.score[1 - side]
            })
        }
        Want::Clean => {
            w.folk.courts.open.iter().all(|c| !team.roster(w).iter().any(|&i| w.people[i].player.id == c.id))
        }
        Want::WinNow => facts::seasons(w, team, 1).last().is_some_and(|s| s.wins > s.losses),
        Want::Access | Want::SayInHires | Want::SayOnPlayer | Want::OldSchool | Want::Building => true,
        Want::NilDeals => match team {
            Team::College(p) => w.programs[p].collective.boosters() > 0.0,
            _ => true,
        },
    }
}

fn add_ask_picks(w: &World, s: &mut Scene, team: Team) {
    let level = team.level();
    for k in [
        AskKind::StaffMoney,
        AskKind::Facility,
        AskKind::RecruitingMoney,
        AskKind::NilMoney,
        AskKind::RosterSpots,
        AskKind::Extension,
    ] {
        if !k.at(level) || w.folk.asks.iter().any(|a| a.kind == k && a.date.days_to(w.today) < 300) {
            continue;
        }
        if k == AskKind::Extension && crate::world::front_office::your_deal::home::cant_ask(w).is_some() {
            continue;
        }
        // An NFL owner hears a room by name once the rooms live (Capital
        // lane C6, CP35): the three furthest behind where he keeps them.
        if k == AskKind::Facility
            && let Team::Nfl(t) = team
            && let Some(rooms) = crate::world::capital::nfl::rooms_to_ask(w, t)
        {
            let (_, lev) = crate::world::capital::nfl::leverage(w, t);
            for r in rooms {
                s.pick(
                    ROOM_PICK + r as u32,
                    format!("Ask for a new {}", crate::world::capital::nfl::words(r)),
                    "Ask",
                    "calm",
                    &format!("{}. Your leverage: {}.", crate::world::capital::nfl::unlocks(r), crate::text::lower(lev)),
                );
            }
            continue;
        }
        s.pick(
            40 + k.code(),
            format!("Ask for {}", k.words()),
            "Ask",
            "calm",
            "His answer reads his money, his trust in you and his nature.",
        );
    }
    s.pick(49, "Nothing today. Thank him for his time.", "Praise", "warm", "Ends the meeting well.");
}

fn meeting_answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    if s.c == crate::world::ground::campaign::talk::CODE {
        crate::world::ground::campaign::talk::answer(w, s, code, picked);
        return;
    }
    let b = boss(w, team);
    s.you(&scene::your_name(w), picked.label.clone());
    if super::farewell::ours(s) {
        super::farewell::answer(w, s, &b, code);
        return;
    }
    if super::boss_moments::ours(s) {
        super::boss_moments::answer(w, s, team, &b, code);
        return;
    }
    if super::owner_press::ours(s) {
        super::owner_press::answer(w, s, &b, code);
        return;
    }
    let season = goal_season(w, team);
    // The facts his reply may name (talk facts item 15).
    let mut f = super::takeover::base_facts(w, team);
    f.set("boss", b.first().to_string());
    match code {
        c if s.c == REWARD && c >= REWARD_PICK => {
            reward_answer(w, s, team, c);
            return;
        }
        20 => {
            let was = expected(w, season);
            for g in w.folk.goals.iter_mut().filter(|g| g.season == season && g.tier == 0) {
                g.deal = 1;
                if g.tier == 0
                    && let GoalKind::Wins(n) = g.kind
                {
                    g.kind = GoalKind::Wins(n + 1);
                }
            }
            // A good year in wins that is now no more than expected goes.
            let needs = w.folk.goals.iter().find_map(|g| match g.kind {
                GoalKind::Wins(n) if g.season == season && g.tier == 0 => Some(n),
                _ => None,
            });
            w.folk.goals.retain(|g| {
                g.season != season
                    || g.tier == 0
                    || !matches!(g.kind, GoalKind::Wins(n) if needs.is_some_and(|x| n <= x))
            });
            goals_moved(w, season, &was);
            moves_doc(w, s, season, team.level());
            w.folk.mine.nudge(b.key(), 0.06);
            w.folk.mine.expectation = (w.folk.mine.expectation + 0.15).min(1.0);
            let line = reply(w, s, &b, "boss.goals.reply.higher", &f, 3, "Good. That's the coach I hired.");
            s.them(&b.name, line, None);
            let now = moves_said(w, season, team.level());
            s.outcome.push(match now.is_empty() {
                true => "You took on a higher bar.".into(),
                false => format!("You took on a higher bar: {now}."),
            });
            add_ask_picks(w, s, team);
            return;
        }
        21 => {
            w.folk.mine.nudge(b.key(), 0.02);
            let line = reply(w, s, &b, "boss.goals.reply.fair", &f, 3, "Good. Then we understand each other.");
            s.them(&b.name, line, None);
            s.outcome.push("You agreed to his goals as set.".into());
            add_ask_picks(w, s, team);
            return;
        }
        22 => {
            let patient = ask_time(w, team);
            let (key, line) = if patient {
                ("boss.goals.reply.lowered", "All right. A year to build. But I want to see it moving.")
            } else {
                ("boss.goals.reply.kept", "I didn't hire you to ask for time.")
            };
            let line = reply(w, s, &b, key, &f, 3, line);
            s.them(&b.name, line, None);
            let now = moves_said(w, season, team.level());
            if patient {
                moves_doc(w, s, season, team.level());
            }
            s.outcome.push(if patient && now.is_empty() {
                "He gave you time, but nothing on his list could come down.".to_string()
            } else if patient {
                format!("He lowered the bar for this year: {now}.")
            } else {
                "He kept the bar where it was, and noted that you asked.".to_string()
            });
            add_ask_picks(w, s, team);
            return;
        }
        super::backers::NAMING | 151 => {
            super::backers::naming_answer(w, s, team, code);
            add_ask_picks(w, s, team);
            if s.picks.len() <= 1 {
                s.end();
            }
            return;
        }
        50..=52 => {
            // Answering the review (talk facts item 15). How the season ended
            // is already in his trust (`review_open`); the answer adds a
            // little on top: owning the miss or asking, and more for
            // pointing to a goal that was met.
            w.folk.mine.nudge(b.key(), if code == 51 { REVIEW_POINT_TRUST } else { REVIEW_OWN_TRUST });
            let level = team.level();
            let goals: Vec<Goal> =
                w.folk.goals.iter().filter(|g| g.season == s.b as i32 && g.tier == 0).cloned().collect();
            let met = goals.iter().filter(|g| g.met == Some(true)).count();
            let share = if goals.is_empty() { 0.5 } else { met as f32 / goals.len() as f32 };
            f.set(
                "review",
                if share >= 0.67 {
                    "good"
                } else if share >= 0.34 {
                    "mixed"
                } else {
                    "bad"
                },
            );
            f.set("met", met.to_string());
            let pick_of = |ok: bool| goals.iter().find(|g| g.met == Some(ok)).map(|g| g.kind.words(level));
            let (key, line, said) = match code {
                50 => (
                    "boss.review.reply.own",
                    "I appreciate you saying it. I'll hold you to it.",
                    "You took the review on yourself.",
                ),
                51 => (
                    "boss.review.reply.point",
                    "That's fair. It's the rest I'm worried about.",
                    "You pointed to what worked.",
                ),
                _ => (
                    "boss.review.reply.ask",
                    "Wins, no trouble, and fewer surprises. In that order.",
                    "You asked what he needs to see.",
                ),
            };
            if let Some(g) = pick_of(code == 51) {
                // A goal's words may carry a colon ("...eligible: two at
                // most ruled out"); a line takes the part before it.
                f.set("goal", g.split(':').next().unwrap_or(&g).to_string());
            }
            let line = reply(w, s, &b, key, &f, 4, line);
            s.them(&b.name, line, None);
            s.outcome.push(said.into());
            // An answer to the review is not an ask: the review keeps its four
            // ask rounds (`s.a` counts the answers given).
            s.a += 1;
            add_ask_picks(w, s, team);
            return;
        }
        30 | 31 => {
            w.folk.mine.nudge(b.key(), if code == 31 { 0.04 } else { 0.02 });
            let (wn, l) = facts::record_now(w, team);
            f.set("record", format!("{wn}-{l}"));
            // "I'm not happy either" is answered as a year that isn't going
            // well, unless the pace says it is: a losing record ahead of
            // a low bar is a year on course.
            let at = pace(w, team);
            let at = if code == 31 && at != Some(Pace::Behind) { Some(Pace::On) } else { at };
            let key = format!("boss.mid.reply.{}", at.map_or("on", Pace::key));
            let line =
                reply(w, s, &b, &key, &f, 2, "Okay. Keep me posted. I don't want to read it in the paper first.");
            s.them(&b.name, line, None);
        }
        32 => {
            let hurt = team
                .roster(w)
                .iter()
                .filter(|&&i| {
                    w.people[i].pro.as_ref().is_some_and(|c| c.out_weeks > 0)
                        || super::rules::sitting(w, w.people[i].player.id, w.today)
                })
                .count();
            let true_excuse = hurt >= 5;
            w.folk.mine.nudge(b.key(), if true_excuse { 0.01 } else { -0.04 });
            // His words follow the list the option stood on (the trainers'
            // count of last season's starters out) as well as his own count,
            // so he never calls a long list light. The nudge above is the
            // old one.
            let listed = claims::team(w, team)
                .get(claims::Kind::StartersOut)
                .and_then(|p| p.get("out"))
                .and_then(|x| x.parse::<u32>().ok())
                .unwrap_or(0);
            let (key, line) = if true_excuse || listed >= 5 {
                ("boss.mid.reply.injury_true", "I know. I've seen the injury list.")
            } else {
                ("boss.mid.reply.injury_thin", "Everybody has injuries.")
            };
            let line = reply(w, s, &b, key, &f, 2, line);
            s.them(&b.name, line, None);
        }
        c if (ROOM_PICK..ROOM_PICK + crate::world::capital::rooms::ROOMS as u32).contains(&c) => {
            let r = crate::world::capital::rooms::Room::from_index((c - ROOM_PICK) as u8);
            let said = match r.map(|r| crate::world::capital::nfl::ask_room(w, r)) {
                Some(Ok((_, words))) => words,
                Some(Err(e)) => e,
                None => "We've been over that one already.".into(),
            };
            s.them(&b.name, said.clone(), None);
            s.outcome.push(format!("You asked for a room: {said}"));
            add_ask_picks(w, s, team);
            if s.picks.len() <= 1 || u64::from(s.step) >= 3 + s.a.min(2) {
                s.end();
            }
            return;
        }
        40..=45 => {
            let k = AskKind::from_code(code - 40);
            // A pick still on the table after you asked it in words (or on
            // another pick) gets no second answer.
            if asked_lately(w, k) {
                s.them(&b.name, "We've been over that one already.", None);
                s.outcome.push(format!("You asked for {} again: {} had already answered.", k.words(), b.he()));
                add_ask_picks(w, s, team);
                return;
            }
            ask(w, s, team, k);
            // A granted facility while you owe a booster your vote on its
            // name: he asks where you stand (talk facts lane L8).
            if k == AskKind::Facility
                && w.folk.asks.last().is_some_and(|a| a.kind == k && a.granted && a.date == w.today)
                && matches!(team, Team::College(_))
                && super::backers::naming_picks(w, s)
            {
                return;
            }
            add_ask_picks(w, s, team);
            if s.picks.len() <= 1 || u64::from(s.step) >= 3 + s.a.min(2) {
                s.end();
            }
            return;
        }
        _ => {}
    }
    s.end();
}

/// You ask your boss for a meeting (topic 12): once a month at most; the
/// ask itself costs nothing but an hour. An assistant's word is with his
/// head coach, a sit-down in his office (`persona::office::sit`).
pub fn request_meeting(w: &mut World) -> Result<u32, String> {
    if let Some(hc) = w.your_boss() {
        return super::persona::office::sit::start(w, super::persona::Them::Coach(hc), None);
    }
    let team = Team::to_run(w, "Taking something to the people above him")?;
    let today = w.today;
    if w.folk.scenes.iter().any(|s| s.kind == Kind::BossMeeting && s.c == 3 && s.date.days_to(today) < 30) {
        let pro =
            Team::seat(w).map_or(crate::world::pronoun::Pro::HE, |t| crate::world::pronoun::cast(w, boss(w, t).r));
        return Err(pro.say("You saw him less than a month ago. Asking again this soon reads as needy."));
    }
    if !super::talks::spend(w, 1.0) {
        return Err("No hours left this week.".into());
    }
    let mut s = Scene::new(Kind::BossMeeting, today, "You asked for a meeting");
    s.c = 3;
    s.team = Some(team);
    s.stops = false;
    s.place = match team.level() {
        Level::Nfl => "The owner's suite".into(),
        Level::College => "The athletic director's office".into(),
        _ => "The principal's office".into(),
    };
    Ok(scene::add(w, s))
}

/// The meeting's codes for asking an NFL owner for one room (60 plus the
/// room's index; Capital lane C6).
pub(crate) const ROOM_PICK: u32 = 60;

/// One yes to a bigger recruiting budget: a tenth more for travel and
/// visits, from today (proposed, not confirmed).
const RECRUIT_RAISE: f32 = 0.1;

/// One yes to more money for the staff pool: a tenth more.
const STAFF_RAISE: f32 = 0.1;

/// What each raise he has already given you of the same kind leaves of his
/// yes chance: half. A budget he has already stretched for you once is
/// harder to stretch again, so the raises can't stack without end (a third
/// yes comes at a quarter of the first's chance; proposed, not confirmed).
pub(crate) const GIVEN_CUT: f64 = 0.5;

/// His yes chance's share left after the raises of this kind he has
/// already granted you in this job (the staff pool's and the recruiting
/// budget's; a new job starts at none).
pub(crate) fn given_cut(w: &World, k: AskKind) -> f64 {
    let given = match k {
        AskKind::StaffMoney => w.folk.staff.pool_bonus / STAFF_RAISE,
        AskKind::RecruitingMoney => w.folk.staff.recruit_bonus / RECRUIT_RAISE,
        AskKind::RosterSpots => w.folk.staff.squad_bonus / super::staffing::SQUAD_RAISE,
        _ => 0.0,
    };
    GIVEN_CUT.same_powf(given.max(0.0).round() as f64)
}

/// His money as the asks read it: a college's budget against a big
/// program's, the NFL's full, another league's thin, a high school's
/// resources.
pub(crate) fn rich(w: &World, team: Team) -> f64 {
    match team {
        Team::College(p) => (crate::world::staff::budget_today(w, p) / 80.0e6).min(1.5),
        Team::Nfl(_) => 1.0,
        Team::Other(_) => 0.4,
        Team::High(h) => w.high_schools[h].resources,
    }
}

/// His yes chance for an ask today (topic 12): his money, his trust in you,
/// the goals you've met and his personality.
pub(crate) fn chance(w: &World, team: Team, k: AskKind) -> f64 {
    let b = boss(w, team);
    let t = trust(w, team) as f64;
    let rich = rich(w, team);
    let goals_met = w.folk.goals.iter().filter(|g| g.met == Some(true)).count() as f64;
    (0.15 + 0.6 * (t - 0.4) + 0.2 * rich + 0.06 * goals_met - 0.03 * (b.tight - 10.0) + 0.02 * (b.warmth - 10.0)
        - if k == AskKind::Extension && w.folk.mine.since.is_some_and(|d| d.days_to(w.today) < 500) {
            0.3
        } else {
            0.0
        })
    .clamp(0.03, 0.92)
        * given_cut(w, k)
}

/// His yes chance with your hand in it (leverage lane LV5,
/// `persona::talk::leverage::boss`): more when you hold the better hand,
/// less when he holds the cards, and no extension while your job is on the
/// line unless you hold the better hand. The meeting's picks and a typed
/// ask read it; the NFL's room asks keep `chance` with their own leverage
/// (`capital::nfl::leverage`).
pub(crate) fn chance_with(
    w: &World,
    team: Team,
    k: AskKind,
    lev: Option<&super::persona::talk::leverage::Leverage>,
) -> f64 {
    use super::persona::talk::leverage::boss as lev_boss;
    let p = chance(w, team, k);
    match lev {
        Some(l) if lev_boss::no_extension(l, k) => p.min(lev_boss::ASK_SEAT),
        Some(l) => (p * lev_boss::ask_share(l)).min(0.92),
        None => p,
    }
}

/// Whether he says yes to an ask from the meeting's picks today (topic 12):
/// his chance with your hand through the day's keyed roll. A typed ask is
/// weighed as said instead (`asked::money`).
pub fn ask_yes(w: &World, team: Team, k: AskKind) -> bool {
    let lev = super::persona::talk::leverage::boss::yours(w, team);
    super::roll(w, 0xA5C0 ^ w.today.0 as u64, k.code() as u64) < chance_with(w, team, k, lev.as_ref())
}

/// Whether you asked for this lately (the meeting offers it once in 300
/// days).
pub fn asked_lately(w: &World, k: AskKind) -> bool {
    w.folk.asks.iter().any(|a| a.kind == k && a.date.days_to(w.today) < 300)
}

/// You ask for something (topic 12) and he answers: what a yes does, his
/// trust, and the ask kept. Returns his yes and his words (the meeting's
/// pick and a typed ask both come here).
pub fn ask_now(w: &mut World, team: Team, k: AskKind) -> (bool, &'static str) {
    let b = boss(w, team);
    let yes = ask_yes(w, team, k);
    let words = if yes {
        grant(w, team, k)
    } else {
        match k {
            AskKind::Extension => "Not yet. Win and we'll talk.",
            AskKind::Facility => "Not this year. The money's committed.",
            _ => "I can't do it right now.",
        }
    };
    w.folk.mine.nudge(b.key(), if yes { -0.01 } else { -0.005 });
    w.folk.asks.push(Ask { kind: k, date: w.today, granted: yes, words: words.into() });
    if w.folk.asks.len() > 40 {
        w.folk.asks.remove(0);
    }
    (yes, words)
}

/// What a yes does, and the meeting's words for it.
pub(crate) fn grant(w: &mut World, team: Team, k: AskKind) -> &'static str {
    match try_grant(w, team, k) {
        Ok(x) | Err(x) => x,
    }
}

/// `grant`, telling a yes that did something from a project that can't
/// start today.
pub(crate) fn try_grant(w: &mut World, team: Team, k: AskKind) -> Result<&'static str, &'static str> {
    Ok(match k {
        AskKind::StaffMoney => {
            more_staff_money(w, team, STAFF_RAISE);
            match team {
                Team::High(_) => "Yes. One more stipend. Go find your man.",
                _ => "Yes. Ten percent more for the staff pool, starting now.",
            }
        }
        AskKind::Facility => {
            if let Team::College(pg) = team {
                // Once the rooms live a yes opens a drive's study (Capital
                // lane C3); before that the old lift.
                if crate::world::capital::live(w) {
                    if crate::world::capital::drive::ask_drive(w, pg).is_ok_and(|d| d.is_some()) {
                        return Ok(
                            "Yes. The development office opens a study this fall, and we set the drive's goal together.",
                        );
                    }
                    return Err("Not while a drive or a building is under way.");
                }
                w.programs[pg].facilities = (w.programs[pg].facilities + 0.03).min(1.0);
            }
            // Capital lane C6: a high school's yes puts a stadium bond on
            // the ballot (CP32); an owner's redoes the room furthest behind
            // (CP35).
            if crate::world::capital::live(w) {
                match team {
                    Team::High(h) => {
                        return match crate::world::capital::hs::call_for(w, h) {
                            Ok(_) => Ok(
                                "Yes. The board will put a stadium bond on the next ballot. Now the town has to vote.",
                            ),
                            Err(_) => Err("Not now. Raise it with the booster club."),
                        };
                    }
                    Team::Nfl(t) => {
                        if crate::world::capital::nfl::grant_room(w, t) {
                            return Ok("Yes. We'll redo the room that needs it most this offseason.");
                        }
                        return Err("Not while a renovation is under way.");
                    }
                    _ => {}
                }
            }
            "Yes. We'll break ground after the season."
        }
        AskKind::RecruitingMoney => {
            w.folk.staff.recruit_bonus += RECRUIT_RAISE;
            if let Team::College(pg) = team {
                crate::world::finance::college::raise_recruiting(w, pg, RECRUIT_RAISE as f64);
            }
            "Yes. More travel money for the staff."
        }
        AskKind::NilMoney => {
            if let Team::College(pg) = team {
                w.programs[pg].collective.base *= 1.08;
            }
            "I'll get the collective in a room. You'll see it."
        }
        AskKind::RosterSpots => {
            w.folk.staff.squad_bonus = super::staffing::SQUAD_RAISE;
            "Yes. Pay the squad guys you want to keep. I don't want to read that we lost one for a few thousand dollars."
        }
        // He puts a deal in front of you, and you two talk it out
        // (`front_office::your_deal`).
        AskKind::Extension => {
            if !crate::world::front_office::your_deal::home::granted(w) {
                return Err("There is no deal here for me to redo.");
            }
            "All right. Let's sit down and do it. I'll have something on paper for you today."
        }
    })
}

/// More money for your staff, as a share of what it gets, from today: a
/// college's support staff line, an NFL club's assistants' pool, and at a
/// high school one more paid assistant (`hs_assistants::stipends`).
pub(crate) fn more_staff_money(w: &mut World, team: Team, share: f32) {
    w.folk.staff.pool_bonus += share;
    match team {
        Team::College(pg) => crate::world::finance::college::raise_staff(w, pg, f64::from(share)),
        Team::Nfl(t) => crate::world::finance::nfl::raise_staff(w, t, f64::from(share)),
        _ => {}
    }
}

/// You ask him for time (the goals meeting's "it's a rebuild"; live talks
/// lane N5c's ask for time): a patient boss (11+) lowers this season's
/// wins bar by two and drops a title or postseason goal; an impatient one
/// keeps it and holds the asking against you. Returns whether he gave it.
pub fn ask_time(w: &mut World, team: Team) -> bool {
    let b = boss(w, team);
    let patient = b.patience >= 11.0;
    settle_time(w, goal_season(w, team), patient);
    w.folk.mine.nudge(b.key(), if patient { 0.0 } else { -0.05 });
    patient
}

/// A season's goals after you asked for time: marked as asked, and when he
/// gave it, the wins bar two lower and a title or postseason goal dropped.
pub(crate) fn settle_time(w: &mut World, season: i32, gave: bool) {
    let was = expected(w, season);
    for g in w.folk.goals.iter_mut().filter(|g| g.season == season && g.tier == 0) {
        g.deal = -1;
        if gave
            && g.tier == 0
            && let GoalKind::Wins(n) = g.kind
        {
            g.kind = GoalKind::Wins(n.saturating_sub(2).max(2));
        }
    }
    // The milestone he expected goes; a good or a special year stays there
    // for you, since missing one costs nothing.
    let milestone = |k: GoalKind| matches!(k, GoalKind::Title | GoalKind::Postseason | GoalKind::Reach(_));
    w.folk.goals.retain(|g| !(g.season == season && gave && g.tier == 0 && milestone(g.kind)));
    goals_moved(w, season, &was);
}

/// You ask for something in the meeting (topic 12).
fn ask(w: &mut World, s: &mut Scene, team: Team, k: AskKind) {
    let b = boss(w, team);
    let (yes, words) = ask_now(w, team, k);
    s.them(&b.name, words, None);
    s.outcome.push(format!("You asked for {}: {}.", k.words(), if yes { "granted" } else { "no" }));
}

/// Your boss's own words (`pronoun`): every "he" a boss meeting says of
/// someone is the boss (you are "you").
fn boss_words(w: &World, s: &mut Scene, from: usize) {
    if let Some(team) = s.team.or(Team::seat(w)) {
        let pro = match super::farewell::coach(w, s) {
            Some(c) => crate::world::pronoun::coach(w, c),
            None => crate::world::pronoun::cast(w, boss(w, team).r),
        };
        s.in_words_of(pro, from);
    }
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let from = s.lines.len();
    meeting_open(w, s);
    boss_words(w, s, from);
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let from = s.lines.len();
    meeting_answer(w, s, code, picked);
    boss_words(w, s, from);
}

pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    if s.c == crate::world::ground::campaign::talk::CODE {
        crate::world::ground::campaign::talk::hand(w, s);
        return;
    }
    let Some(team) = s.team.or(Team::seat(w)) else { return };
    // He judges the season whether or not you come to hear it.
    if s.c == 2 {
        judge(w, team, s.b as i32);
    }
    if super::farewell::ours(s) {
        super::farewell::hand(s);
        return;
    }
    let b = boss(w, team);
    if super::boss_moments::ours(s) {
        super::boss_moments::hand(w, s, &b);
        return;
    }
    if super::owner_press::ours(s) {
        super::owner_press::hand(w, s, &b);
        return;
    }
    // What he owes you for a good year he puts where he thinks it helps:
    // your staff's money.
    if s.c == REWARD {
        let season = s.b as i32;
        while given(w, season) < earned(w, team, season) {
            let (gave, words) = reward_give(w, team, season, REWARD_PICK + AskKind::StaffMoney.code());
            if !gave {
                break;
            }
            s.outcome.push(format!("{}: \"{words}\"", b.name));
        }
        s.handed = Some("nobody: you sent word you couldn't make it".into());
        return;
    }
    w.folk.mine.nudge(b.key(), -0.06);
    s.handed = Some("nobody: you sent word you couldn't make it".into());
    s.outcome.push(format!(
        "You skipped the meeting with {}. {} didn't forget it.",
        b.name,
        crate::text::upper_first(b.he())
    ));
}

/// Your review read by the coaching carousel (`staff::college_review`): his
/// trust moves the read a little, up to about a tenth of a bad season
/// either way (proposed, not confirmed).
pub fn review_push(w: &World, c: usize) -> f64 {
    if w.career.as_ref().map(|x| x.coach) != Some(c) {
        return 0.0;
    }
    let Some(team) = Team::run(w) else { return 0.0 };
    let t = trust(w, team) as f64;
    let missed =
        w.folk.goals.iter().filter(|g| g.season == w.year - 1 && g.tier == 0 && g.met == Some(false)).count() as f64;
    let met = w.folk.goals.iter().filter(|g| g.season == w.year - 1 && g.met == Some(true)).count() as f64;
    (0.1 * (0.5 - t) + 0.015 * (missed - met)).clamp(-0.1, 0.1)
}

/// A big booster's patience with you (read by the collective's yearly
/// update for your program): low trust and broken promises raise the
/// chance he walks away (up to +6 points).
pub fn booster_push(w: &World, p: usize) -> f64 {
    if Team::run(w) != Some(Team::College(p)) {
        return 0.0;
    }
    let team = Team::College(p);
    let Some(big) = cast::all(w, team, Role::Booster).into_iter().find(|c| c.booster.as_ref().is_some_and(|b| b.big))
    else {
        return 0.0;
    };
    let t = w.folk.mine.trust_of(big.key()).unwrap_or(0.5) as f64;
    let broken = w
        .folk
        .promises
        .iter()
        .filter(|x| matches!(x.to, super::talks::PromiseTo::Cast(r, _) if r == big.r) && x.kept == Some(false))
        .count() as f64;
    (0.08 * (0.5 - t) + 0.03 * broken).clamp(-0.02, 0.06)
}

/// A season's three meetings with your boss: his goals before it, the
/// midseason check-in and the review after the last game (a college team's
/// after its playoff run). Another league
/// meets on its own season (minor bug B40): goals three weeks before the
/// opener, the midpoint, and the review after the title game.
pub fn meeting_days(w: &World, team: Team, season: i32) -> Option<(Date, Date, Date)> {
    if let Team::Other(f) = team {
        let k = crate::world::pro::other::league_of(f);
        let (start, half, end) = crate::world::pro::other::season_span(k, season)?;
        return Some((start.add(-21), half.add(2), end.add(4)));
    }
    // A college season's review waits for the team's last game: a playoff
    // run ends weeks after the bowls.
    let last = match team {
        Team::College(p) => crate::world::postseason::last_day(w, p, season),
        _ => None,
    };
    Some(super::standing::on_dates(w, season, |y| match team.level() {
        Level::Nfl => {
            (y.minicamp.1.add(2), y.nfl_weeks.get(8).copied().unwrap_or(y.nfl_kickoff.add(60)), y.black_monday.add(2))
        }
        Level::College => (
            y.fall_camp.add(-10),
            y.cfb_weeks.get(6).copied().unwrap_or(y.fall_camp.add(70)).add(2),
            last.map_or(y.bowl_season.1, |d| d.max(y.bowl_season.1)).add(4),
        ),
        _ => (y.hs_school_start.add(-12), y.hs_school_start.add(45), y.december_graduation.add(-5)),
    }))
}

/// Your boss's meetings after today, up to and including `until`, before
/// they are filed (`day` files each the day before): its day, its title and
/// whether it stops your day. A holiday reads them, so it can say which
/// ones you'd miss.
pub fn ahead(w: &World, until: Date) -> Vec<(Date, &'static str, bool)> {
    let (Some(team), Some(since)) = (Team::run(w), w.folk.mine.since) else { return Vec::new() };
    let mut v: Vec<(Date, &'static str, bool)> = Vec::new();
    for season in [w.year, w.year + 1] {
        let Some((pre, mid, post)) = meeting_days(w, team, season) else { continue };
        v.push((pre, "The season's goals", true));
        v.push((mid, "The midseason check-in", false));
        v.push((post, "The season review", true));
    }
    // The filing day counts, as `day` does.
    v.retain(|x| since.days_to(x.0) > 20);
    v.extend(crate::world::ground::campaign::talk_ahead(w).map(|d| (d, crate::world::ground::campaign::TALK, true)));
    v.retain(|x| {
        x.0 > w.today
            && x.0 <= until
            && !w.folk.scenes.iter().any(|s| s.kind == Kind::BossMeeting && s.date == x.0 && s.title == x.1)
    });
    v.sort_by_key(|x| x.0);
    v.dedup();
    v
}

/// The meetings on the calendar: before the season, at midseason and after
/// the last game.
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(team) = Team::run(w) else { return };
    // A develop goal takes the young men you start the season with.
    super::develop::day(w, team, d);
    settle(w, team, d);
    // Your owner on a coordinator of yours, once your season is over.
    super::owner_press::day(w);
    let Some(since) = w.folk.mine.since else { return };
    if since.days_to(d) < 20 {
        return;
    }
    let Some((pre, mid, post)) = meeting_days(w, team, w.year) else { return };
    // Each meeting goes on the calendar the day before, so its morning
    // stops for you; set on the day itself, the end of that day would hand
    // it to your staff before you saw it.
    let when = d.add(1);
    let which = if when == pre {
        Some((0, "The season's goals"))
    } else if when == mid {
        Some((1, "The midseason check-in"))
    } else if when == post {
        Some((2, "The season review"))
    } else {
        None
    };
    if let Some((c, title)) = which {
        let mut s = Scene::new(Kind::BossMeeting, when, title);
        s.c = c;
        // The review judges the season just played: this football year's
        // (the NFL's Black Monday is in its January, before the year turns).
        s.b = if c == 2 { w.year as u64 } else { 0 };
        s.team = Some(team);
        s.stops = c != 1;
        s.place = match team.level() {
            Level::Nfl => "The owner's suite".into(),
            Level::College => "The athletic director's office".into(),
            _ => "The principal's office".into(),
        };
        scene::add(w, s);
    }
    // A boss hears about trouble in the papers (topic 12): trust slips when
    // your players' cases open.
    if d.weekday() == Weekday::Thu {
        let ids: Vec<u32> = team.roster(w).iter().map(|&i| w.people[i].player.id).collect();
        let fresh = w.folk.courts.open.iter().filter(|c| c.opened.days_to(d) < 7 && ids.contains(&c.id)).count();
        if fresh > 0 {
            let b = boss(w, team);
            w.folk.mine.nudge(b.key(), -0.03 * fresh as f32);
            let _ = Loudness::Small;
        }
    }
}
