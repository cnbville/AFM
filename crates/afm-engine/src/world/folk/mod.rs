//! Section 6, the people side built in the final build (lane 6): the people
//! around a team as persons (bosses, boosters, reporters, the support
//! staff), your first two weeks in a new job (taking over, T1-T23), talks,
//! press conferences, team rules and discipline, meetings with your boss,
//! your network (N1-N7), and the world's people leftovers from build 9
//! (friends, mentors and family ties, full morale, pros' and coaches' lives,
//! courts and appeals, AI team rules, every assistant as a person, staff
//! contracts, agents and permission rules, league discipline, medical
//! disputes, star power and rookie rituals).
//!
//! Memory: the people around a team are drawn from a stable key when a
//! screen or a review needs them (name, age, traits, term), never stored.
//! What is stored is small: your own relations (trust per person you know),
//! the scenes waiting for you, the takeover file, sparse ties between
//! players (a few per player, pairs of ids) and compact high school staffs.
//! Every size no real source publishes is Claude's pick (proposed, not
//! confirmed), listed in `docs/world-model.md`.

pub mod ai_promise;
pub mod aim;
pub mod arrests;
pub mod asked;
pub mod backchannel;
pub mod backers;
pub mod bar_goals;
pub mod bonds;
pub mod boss;
pub mod boss_moments;
pub mod building;
pub mod calm;
pub mod captain;
pub mod case;
pub mod cast;
pub mod check_in;
pub mod claims;
pub mod coach_life;
pub mod coach_look;
pub mod commit;
pub mod courts;
pub mod dating;
pub mod develop;
pub mod dialogue;
pub mod doubt;
pub mod drift;
pub mod facts;
pub mod fans;
pub mod farewell;
pub mod finals;
pub mod future;
pub mod gametalk;
pub mod grades_rule;
pub mod handoff;
pub mod hiring;
pub mod holds;
pub mod install_meet;
pub mod job;
pub mod juniors;
pub mod leave_it;
pub mod leaving;
pub mod letters;
pub mod life;
pub mod life_events;
pub mod lists;
pub mod mate_pay;
pub mod network;
pub mod noticed;
pub mod offfield;
pub mod owner_press;
pub mod parts;
pub mod persona;
pub mod pitch;
pub mod plans;
pub mod pledge;
pub(crate) mod podium;
pub mod press;
pub mod program_family;
pub mod promise;
pub mod proposals;
pub(crate) mod pulled;
pub mod pulls;
pub mod reach;
pub mod roster_call;
pub mod rules;
pub mod scene;
pub mod season_mood;
pub mod seen;
pub mod staffing;
pub mod standing;
mod star;
pub mod takeover;
pub mod talk_points;
pub mod talk_worth;
pub mod talks;
pub mod terms;
pub mod ties;
pub mod tips;
pub mod usage;
pub mod voice;
pub mod you;
pub mod your_people;

use super::World;
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::same::Same;

/// An assistant's head coach by name.
pub fn head_coach(w: &World) -> String {
    w.your_boss().map_or_else(|| "the head coach".into(), |h| w.coaches[h].name.clone())
}

/// What an assistant can do about a call that isn't his: say what he thinks.
fn tell_him(w: &World) -> &'static str {
    if w.your_boss().is_some() {
        "Tell him what you think: ask for a word with him on the Staff screen."
    } else {
        "The job is open right now."
    }
}

/// A team any person can belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Team {
    College(usize),
    Nfl(usize),
    High(usize),
    /// A team in another pro league (by franchise, `pro::other`).
    Other(usize),
}

impl Team {
    /// Your team, when you have a seat.
    pub fn seat(w: &World) -> Option<Team> {
        let s = w.seat?;
        Some(match s.level {
            Level::Nfl => Team::Nfl(s.nfl_team?),
            Level::HighSchool => Team::High(s.program?),
            Level::Other => Team::Other(s.other?),
            _ => Team::College(s.program?),
        })
    }

    /// Whether the team plays for bowls: only an FBS school does. Every other
    /// level's postseason is its own playoffs.
    pub fn plays_bowls(self, w: &World) -> bool {
        matches!(self, Team::College(p) if w.programs[p].division == super::data::Division::FBS)
    }

    /// The team you run: yours when you hold its head job. An assistant has
    /// a team (`seat`) but doesn't run it: its staff, its goals, its rules
    /// and its rulings are his head coach's, by the same rules as every
    /// other team's. Anything the head coach decides, or that is brought to
    /// him to decide, reads this and never `seat`.
    pub fn run(w: &World) -> Option<Team> {
        Team::seat(w).filter(|_| w.your_role().is_none())
    }

    /// The team you run, or whose call `what` is when you're an assistant
    /// ("Letting a coach go"), for the actions only a head coach takes.
    pub fn to_run(w: &World, what: &str) -> Result<Team, String> {
        let team = Team::seat(w).ok_or("You have no team.")?;
        if w.your_role().is_none() {
            return Ok(team);
        }
        Err(format!("{what} is {}'s call. {}", head_coach(w), tell_him(w)))
    }

    pub fn name(self, w: &World) -> String {
        match self {
            Team::College(p) => w.program_name(p).to_string(),
            Team::Nfl(t) => w.nfl_team_name(t),
            Team::High(h) => w.school_name(h).to_string(),
            Team::Other(f) => super::pro::other::name(f, w.year).to_string(),
        }
    }

    /// The team's name as a link (screens topic 17).
    pub fn link(self, w: &World) -> String {
        let (k, i) = self.parts();
        format!("[[t:{k}:{i}|{}]]", self.name(w))
    }

    /// The screens' kind and index: college, nfl or hs.
    pub fn parts(self) -> (&'static str, usize) {
        match self {
            Team::College(p) => ("college", p),
            Team::Nfl(t) => ("nfl", t),
            Team::High(h) => ("hs", h),
            Team::Other(f) => ("other", f),
        }
    }

    /// What its people call it: a pro team is a club, a school's a program.
    pub fn house(self) -> &'static str {
        match self {
            Team::Nfl(_) | Team::Other(_) => "club",
            Team::College(_) | Team::High(_) => "program",
        }
    }

    pub fn key(self) -> u64 {
        match self {
            Team::College(p) => 0x1_0000_0000 | p as u64,
            Team::Nfl(t) => 0x2_0000_0000 | t as u64,
            Team::High(h) => 0x3_0000_0000 | h as u64,
            Team::Other(f) => 0x4_0000_0000 | f as u64,
        }
    }

    pub fn level(self) -> Level {
        match self {
            Team::College(_) => Level::College,
            Team::Nfl(_) | Team::Other(_) => Level::Nfl,
            Team::High(_) => Level::HighSchool,
        }
    }

    /// The level its games are kept at (`SeatGame::level`): another
    /// league's games are their own, though its men are pros (`level`).
    pub fn games_level(self) -> Level {
        match self {
            Team::Other(_) => Level::Other,
            t => t.level(),
        }
    }

    /// The coach employer this team is.
    pub fn employer(self) -> super::coach::Employer {
        match self {
            Team::College(p) => super::coach::Employer::College(p),
            Team::Nfl(t) => super::coach::Employer::Nfl(t),
            Team::High(h) => super::coach::Employer::HighSchool(h),
            Team::Other(f) => super::coach::Employer::Other(f),
        }
    }

    pub fn from_employer(e: super::coach::Employer) -> Team {
        match e {
            super::coach::Employer::College(p) => Team::College(p),
            super::coach::Employer::Nfl(t) => Team::Nfl(t),
            super::coach::Employer::HighSchool(h) => Team::High(h),
            super::coach::Employer::Other(f) => Team::Other(f),
        }
    }

    /// Its head coach now.
    pub fn head_coach(self, w: &World) -> Option<usize> {
        match self {
            Team::College(p) => w.programs.get(p)?.head_coach,
            Team::Nfl(t) => w.nfl.get(t)?.head_coach,
            Team::High(h) => w.high_schools.get(h)?.coach,
            Team::Other(f) => super::pro::other::head_coach(w, f),
        }
    }

    /// Everyone on its roster (person indices), leaving out players who
    /// walked away.
    pub fn roster(self, w: &World) -> Vec<usize> {
        super::counts::roster(w, self)
    }

    /// The state it is in (an NFL club: its market's state when known).
    pub fn state(self, w: &World) -> Option<usize> {
        match self {
            Team::College(p) => Some(w.programs[p].state),
            Team::High(h) => Some(w.high_schools[h].state),
            Team::Nfl(t) => super::franchise::era_in(w, t, w.year).and_then(|e| super::geo::state_index(e.state)),
            Team::Other(_) => None,
        }
    }

    /// The town or city it plays in.
    pub fn town(self, w: &World) -> String {
        match self {
            Team::College(p) => w.programs[p].city.clone(),
            Team::High(h) => w.high_schools[h].town.clone(),
            Team::Nfl(t) => super::franchise::era_in(w, t, w.year).map_or_else(String::new, |e| e.city.to_string()),
            Team::Other(f) => super::pro::other::city(f, w.year).to_string(),
        }
    }
}

/// A player's name as a link to his page.
pub fn player_link(w: &World, i: usize) -> String {
    let p = &w.people[i];
    format!("[[p:{}|{}]]", p.player.id, p.name)
}

/// A coach's name as a link to his page.
pub fn coach_link(w: &World, c: usize) -> String {
    format!("[[c:{c}|{}]]", w.coaches[c].name)
}

/// Strips the link marks for text that leaves the people screens (the
/// calendar and the inbox print plain words).
pub fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(a) = rest.find("[[") {
        out.push_str(&rest[..a]);
        let after = &rest[a + 2..];
        match after.find("]]") {
            Some(b) => {
                let inner = &after[..b];
                out.push_str(inner.rsplit_once('|').map_or(inner, |x| x.1));
                rest = &after[b + 2..];
            }
            None => {
                out.push_str(&rest[a..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// A dated line in your people log: who told you what, and later how it
/// held up (T2, T3). Text keeps its link marks.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Entry {
    pub date: Option<Date>,
    /// What it is about: "roster", "staff", "boss", "boosters", "media",
    /// "place", "plan", "academics", "medical", "recruiting", "room",
    /// "flight", "you", "network", "rules", "press", "talk".
    pub topic: String,
    /// Who said it, with his role ("[[c:12|Ron Hale]], defensive coordinator").
    pub source: String,
    pub text: String,
    /// The source's interest, in words, when he has one (T3).
    pub angle: Option<String>,
    /// How it held up, once your own staff has seen enough (T3).
    pub check: Option<String>,
}

/// Your relations at your current job and in the game: trust per person
/// you know (cast people by their key, coaches by id), what you have said
/// in public, and how the room reads your discipline.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Mine {
    pub team: Option<Team>,
    pub since: Option<Date>,
    /// (person key, trust 0-1). Keys: `cast::CastRef::key` or `coach_key`.
    pub trust: Vec<(u64, f32)>,
    /// The most each of them has trusted you, by the same key: low trust
    /// that has fallen under you and low trust you walked in with read
    /// differently (`fell`). None for one from before it was kept.
    pub best: Vec<(u64, f32)>,
    /// What you raised (or lowered) the public bar to at your introduction
    /// and since: -1 to 1 (T17).
    pub expectation: f32,
    /// How the world reads you: disciplinarian (+) or players' coach (-),
    /// and honest (+) or a salesman (-), each -1 to 1, built from what you do.
    pub hard: f32,
    /// Your name for keeping your word as the world reads it in public:
    /// the average of your three names (`names`), which stories and the
    /// press read (the promises design, section 4).
    pub straight: f32,
    /// Your name for keeping your word by who hears it (the promises
    /// design, section 4, lane P1), each -1 to 1: your room (`Name::Room`),
    /// the recruiting trail (`Name::Trail`), agents and clubs
    /// (`Name::Agents`). Each moves only by what reaches that audience.
    pub names: [f32; 3],
    /// The three names have been split from `straight` (a save from
    /// before lane P1 starts all three at its value).
    pub named: bool,
    /// The season your boss last put something behind you for, and how many
    /// things he has for it (`boss::earned`, lane PB3).
    pub rewards: (i32, u8),
    /// The coordinator your owner pressed you to change, and what you said
    /// (`owner_press`).
    pub press: Option<owner_press::Press>,
    /// Players you told straight what you could and couldn't promise, and
    /// when: he believes your next promise more (the promises design,
    /// section 5).
    pub told_straight: Vec<(u32, Date)>,
    /// Chart changes he hasn't seen yet (the promises design, section 2):
    /// the player, the mood it brings and its reason's code, and the day
    /// you made it. It lands at his next practice week if his group there
    /// changed, and never if you undid it first.
    pub unseen: Vec<(u32, f32, u8, Date)>,
    /// Players who asked for your word on a fact (custom promises lane
    /// PW4, `parts::asks`): the player, the ask's code and the day. Kept a
    /// year: he asks once.
    pub asked_word: Vec<(u32, u8, Date)>,
    /// Hours used from this week's time budget (talks, calls, trips).
    pub week: Option<Date>,
    pub hours: f32,
}

pub fn coach_key(c: usize) -> u64 {
    0xC0AC_0000_0000_0000 | c as u64
}

/// Who hears what you did with your word (the promises design, section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    /// Your room: every promise to a player on your roster.
    Room = 0,
    /// The recruiting trail: promises to recruits, a transfer out who
    /// blames a broken promise, your word as a high school coach to
    /// college staffs.
    Trail = 1,
    /// Agents and clubs: every promise to an agent's client.
    Agents = 2,
}

/// Each name fades this share of the way back to neutral a year
/// (proposed, not confirmed).
pub const NAME_FADE: f32 = 0.25;

/// The trust of someone who has no opinion of you yet.
const MIDDLE: f32 = 0.5;
/// How far trust drops from its best before it reads as lost (proposed,
/// not confirmed): one bad month, not one bad day.
const FELL: f32 = 0.05;

impl Mine {
    /// Your name with one audience, -1 to 1.
    pub fn name(&self, n: Name) -> f32 {
        if self.named { self.names[n as usize] } else { self.straight }
    }
    fn split(&mut self) {
        if !self.named {
            self.names = [self.straight; 3];
            self.named = true;
        }
    }
    fn settle_straight(&mut self) {
        self.straight = (self.names.iter().sum::<f32>() / 3.0).clamp(-1.0, 1.0);
    }
    /// Moves your name with one audience.
    pub fn word(&mut self, n: Name, by: f32) {
        self.split();
        let v = &mut self.names[n as usize];
        *v = (*v + by).clamp(-1.0, 1.0);
        self.settle_straight();
    }
    /// Moves all three names: the press and stories reach everyone.
    pub fn word_all(&mut self, by: f32) {
        self.split();
        for v in self.names.iter_mut() {
            *v = (*v + by).clamp(-1.0, 1.0);
        }
        self.settle_straight();
    }
    /// A week's fade back toward neutral: a quarter of the way a year.
    pub fn fade_week(&mut self) {
        if !self.named {
            return;
        }
        let k = (1.0 - NAME_FADE).same_powf(1.0 / 52.0);
        for v in self.names.iter_mut() {
            *v *= k;
        }
        self.settle_straight();
    }
    /// The names a new job starts from (section 4): a college or high
    /// school room has heard of you along the trail, an NFL room through
    /// the agents.
    pub fn carried(&self, nfl: bool) -> [f32; 3] {
        let (t, a) = (self.name(Name::Trail), self.name(Name::Agents));
        [if nfl { a } else { t }, t, a]
    }

    pub fn trust_of(&self, key: u64) -> Option<f32> {
        self.trust.iter().find(|x| x.0 == key).map(|x| x.1)
    }
    pub fn set_trust(&mut self, key: u64, v: f32) {
        let v = v.clamp(0.0, 1.0);
        // One you have met before keeps the most he trusted you; one from
        // before it was kept starts from the middle.
        let best = match (self.best.iter().find(|x| x.0 == key), self.trust_of(key)) {
            (Some(b), _) => b.1.max(v),
            (None, Some(_)) => MIDDLE.max(v),
            (None, None) => v,
        };
        match self.best.iter_mut().find(|x| x.0 == key) {
            Some(x) => x.1 = best,
            None => self.best.push((key, best)),
        }
        match self.trust.iter_mut().find(|x| x.0 == key) {
            Some(x) => x.1 = v,
            None => self.trust.push((key, v)),
        }
    }
    pub fn nudge(&mut self, key: u64, by: f32) {
        if self.trust_of(key).is_none() {
            self.set_trust(key, MIDDLE);
        }
        let v = self.trust_of(key).unwrap_or(MIDDLE) + by;
        self.set_trust(key, v);
    }
    /// Whether his trust in you has fallen since you met: low trust that
    /// was never higher is a doubt he started with, not patience you lost.
    pub fn fell(&self, key: u64) -> bool {
        let best = self.best.iter().find(|x| x.0 == key).map_or(MIDDLE, |x| x.1);
        self.trust_of(key).is_some_and(|t| t <= best - FELL)
    }
}

/// One dated mood reason: the day, the reason's code and its size in
/// hundredths.
pub type MoodNote = (Date, u8, i8);

/// The people store (one per world).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Folk {
    /// A stable seed for the people drawn from keys, set once.
    pub base: u32,
    pub mine: Mine,
    pub takeover: Option<takeover::Takeover>,
    /// Scenes waiting for you or held recently (the newest 60 kept).
    pub scenes: Vec<scene::Scene>,
    pub next_scene: u32,
    /// Your people log: everything the meetings, talks and reports told you.
    pub log: Vec<Entry>,
    pub promises: Vec<talks::Promise>,
    /// What your staff took off your desk in your first month (`calm`).
    #[serde(default)]
    pub calm: calm::Calm,
    /// The plans you told your players (`plans`): no promise, but one you
    /// don't do costs you his trust.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plans: Vec<plans::Plan>,
    /// The moves to a new position your players said yes to in a talk, until
    /// they're made (`talks::agreed_to_move`): his id and the position.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moves_agreed: Vec<(u32, u8)>,
    /// Promises the world couldn't hold you to, by what was promised
    /// (custom promises lane PW2, `parts::heard`): kept with your save so
    /// the facts people promise most can be added later.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_facts: Vec<parts::heard::Missing>,
    /// Clauses on a season term (lane N2): NIL clauses and staff goals,
    /// settled after the season (`terms::day`).
    pub clauses: Vec<terms::Clause>,
    /// The AI staffs' promises and each AI head coach's name for keeping
    /// his word (promises lane P2).
    pub ai_promises: ai_promise::Book,
    /// The line versions each speaker has said to you and the day he said
    /// each one; a version rests a full season (topic 5, part 5; D3). Saves
    /// from before D3 kept `said` without days: it is dropped on load.
    pub said_on: Vec<(u64, Vec<(u32, crate::calendar::Date)>)>,
    /// How many times you've heard each line version, from anyone: a
    /// wording waits until every other wording of its part has been heard
    /// as often (line bank run question 4). Saves from before it start
    /// empty.
    pub heard: voice::Heard,
    /// The lines screens showed you today (minor bug 314).
    pub shown: voice::Shown,
    pub rules: rules::Rulebook,
    pub cases: Vec<rules::Violation>,
    pub goals: Vec<boss::Goal>,
    /// The goals you moved: what he set and what stands now. Empty in a file
    /// from before it was kept.
    #[serde(default)]
    pub goal_moves: Vec<boss::GoalMove>,
    pub asks: Vec<boss::Ask>,
    pub network: network::Network,
    /// Tips from people you know (SK35, C14).
    pub tips: tips::Tips,
    /// What people you know do for you besides tips (C15-C19).
    pub backchannel: backchannel::Backchannel,
    pub ties: ties::Ties,
    pub hs_staffs: staffing::HsStaffs,
    pub staff: staffing::Staffs,
    /// Your reads of coaches who aren't on your staff (C24, C41, C43).
    pub looks: coach_look::Looks,
    /// Hiring talks: offers, counters, warnings, promises (C31-C34, C45-C56).
    pub hiring: hiring::Hiring,
    pub life: life::Lives,
    pub courts: courts::Courts,
    pub discipline: rules::LeagueBook,
    /// Your players' dated mood reasons this season (topic 3), by player id.
    pub moods: Vec<(u32, Vec<MoodNote>)>,
    /// How each team's season feels to its players, and each man's place in
    /// it (`season_mood`).
    #[serde(skip_serializing_if = "season_mood::Seasons::is_empty")]
    pub season: season_mood::Seasons,
    /// Your hire's coaching-change window (T-B): program, opens, closes.
    pub window: Option<(usize, Date, Date)>,
    /// While the window opens: the portal runs for this program alone.
    pub window_only: Option<usize>,
    /// The trainer's report: you pushed rehab to be ready for spring.
    pub pushed_rehab: bool,
    /// The recruiting coordinator's calls to wobbling commits: program, day,
    /// and whether you made them all yourself.
    pub commit_calls: Option<(usize, Date, bool)>,
    /// Who those calls reached: player id, and whether you called him
    /// yourself (read by the commitment's hold, `recruiting::heard`).
    pub commits_heard: Vec<(u32, bool)>,
    /// You chose a stance with the press (`media_policy` is read only then).
    pub media_chosen: bool,
    /// Your stance with the press: 0 open door, 1 closed, 2 fair to all.
    pub media_policy: u8,
    /// The tones of your last team talks (a tone used too often wears out).
    pub mine_tones: Vec<u8>,
    /// How you talk, as people have seen and heard it (coach voice,
    /// `persona::manner::Book`): chips count too, so it lives beside the
    /// talks' stores rather than in them.
    #[serde(skip_serializing_if = "persona::manner::Book::is_empty")]
    pub manner: persona::manner::Book,
    /// While a takeover files its meetings: they go out as one schedule on
    /// the welcome letter, not as a letter each.
    #[serde(skip)]
    pub(crate) hush: bool,
    /// Your lines to the position coaches, by player id.
    pub lines: Vec<(u32, talks::Line)>,
    /// Lane 14's talks: high school calls, interviews, staff meetings,
    /// players-only meetings.
    pub dialogue: dialogue::State,
    /// Players out by your discipline, a family leave or a rest: (id,
    /// through, why).
    pub out: Vec<(u32, Date, String)>,
    /// Benched for the start of the next game.
    pub benched: Vec<(u32, Date)>,
    /// Other teams' players sitting out by their own coach's rules (update
    /// 3, F18): id, through.
    pub ai_out: std::collections::BTreeMap<u32, Date>,
    /// Other teams' rule breaks their staffs saw: id, (count, last season).
    pub ai_priors: std::collections::BTreeMap<u32, (u8, i32)>,
    /// What high schoolers were last told for skipping class, by id
    /// (`classes::heed`): a college man's is on his own record.
    pub school_told: std::collections::BTreeMap<u32, crate::world::classes::heed::Told>,
    /// High schoolers' summer school, by id (`classes::summers`): only the
    /// boys who went, and the signees who have to.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub school_summers: crate::world::classes::summers::Summers,
    /// High schoolers who owe class credit, by id (`classes::school::credit`).
    pub school_credit: std::collections::BTreeMap<u32, crate::world::classes::school::credit::Credit>,
    /// Players you brought back early from an injury (P3), and when.
    pub rushed: Vec<(u32, Date)>,
    /// Bulletin-board material you handed a rival: who and when.
    pub bulletin: Option<(Team, Date)>,
    /// "A fence around the state": the state and when you said it.
    pub fence: Option<(usize, Date)>,
    /// What your promises to boosters hang on (talk facts lane L8).
    pub backers: backers::Book,
    /// What you have talked through with each person, kept for a season
    /// (talk facts design, rule 6): a point counts once, and less each
    /// time you come back to it. Nothing is written until a talk notes
    /// one.
    #[serde(skip_serializing_if = "claims::Talked::is_empty")]
    pub talked: claims::Talked,
    /// What your talks have shown you of what pulls each recruit and
    /// transfer (talk facts design, section 7): his file's evidence.
    #[serde(skip_serializing_if = "pulls::Pulls::is_empty")]
    pub pulls: pulls::Pulls,
    /// NFL alumni by program and position (`claims::Alumni`): built when a
    /// fact sheet first asks, never saved.
    #[serde(skip)]
    pub alumni: claims::Alumni,
    /// Live talks' one saved store (the core): the lies said in typed
    /// lines that he can only check on a later day, and each agent's and
    /// GM's trust in your word. Empty until a live lane writes it.
    #[serde(skip_serializing_if = "claims::Live::is_empty")]
    pub live: claims::Live,
    /// Your promises on how you'd use a recruit (`pledge::make_usage`): his
    /// id, the school and the term, until he signs or goes elsewhere.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub usage_pledges: Vec<(u32, usize, usage::Usage)>,
    /// Coach and player bonds (`bonds`): every player's closeness and trust
    /// with each coach who works with him, and the moments that built it.
    #[serde(skip_serializing_if = "bonds::Bonds::is_empty")]
    pub bonds: bonds::Bonds,
    /// The portal's market over the last windows (staff urgency,
    /// `roster_call::Market`): what the staffs' calls read of it.
    #[serde(default, skip_serializing_if = "roster_call::Market::is_empty")]
    pub market: roster_call::Market,
    /// The men you told in the roster meeting they aren't in the plans,
    /// with the day (staff urgency): their word for the coming window.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub told: roster_call::Told,
    /// The spots the AI's staffs want a man over the one they have, by
    /// program and spot, for the cycle's portal market.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub over: roster_call::Over,
    /// A leaver's file closes (sanity check J4, `leaving`): your team's
    /// books last night, the sits teams' own staffs gave and the men
    /// dismissed today.
    #[serde(default, skip_serializing_if = "leaving::Book::is_empty")]
    pub leaving: leaving::Book,
    /// College and high school trouble of the past year and the games men
    /// still owe over it or your rulings (`offfield`).
    #[serde(default, skip_serializing_if = "offfield::Book::is_empty")]
    pub offfield: offfield::Book,
    /// Your team's captain places that opened this season (`captain::day`).
    #[serde(default, skip_serializing_if = "captain::Book::is_empty")]
    pub captains: captain::Book,
    /// Captaincies taken away for misconduct and not back yet
    /// (`captain::taken`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub taken: Vec<captain::taken::Taken>,
    /// Your standing order for a stay-or-go talk handed on without the
    /// sheet (sanity check J12, `aim`): keep him unless you set another.
    #[serde(default, skip_serializing_if = "aim::Aim::is_keep")]
    pub hand_aim: aim::Aim,
    /// Your check-ins (mentoring day lane CD2, `check_in`): the last one
    /// with each man, the week's contact, the term's class word, walked
    /// past and the ones still open.
    #[serde(default, skip_serializing_if = "check_in::Checks::is_empty")]
    pub checks: check_in::Checks,
    /// The young men a season's develop goal judges, taken the eve of its
    /// first game, with the count his review judged (logic lane L3,
    /// `develop`). Empty in a career with no develop goal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub young: Vec<develop::Given>,
}

/// Fills what a world built before this build lacks (an old world or save
/// opens with an empty store), then the yearly pieces.
/// The stable seed the people are drawn from, set once (anyone who reads a
/// cast person before the first day's people step sets it the same way).
pub fn ensure_base(w: &mut World) {
    if w.folk.base == 0 {
        w.folk.base = w.options.seed.rotate_left(7) ^ 0xF01C_5EED;
    }
}

pub fn after_load(w: &mut World) {
    ensure_base(w);
    offfield::after_load(w);
    rules::after_load(w);
    captain::after_load(w);
    staffing::ensure(w);
    // A save from before minor bug 326 may owe past the limit.
    for x in &mut w.folk.network.contacts {
        x.shift(0);
    }
    if Team::seat(w).is_some() && w.folk.mine.team.is_none() {
        // A save from before this build: you're at your job already, so
        // the people start from where you are without the first weeks.
        // (Out of work there is no team to start from: `Mine.team` is None
        // then, and your names and the rest stay as they are.)
        w.folk.mine = Mine { team: Team::seat(w), since: Some(w.today.add(-60)), ..Default::default() };
        network::build(w);
    }
    // An assistant's save from before the head coach's work was his alone:
    // the athletic director's goals and the head coach's meetings filed for
    // you are dropped (a held one stays in your log).
    if Team::seat(w).is_some() && Team::run(w).is_none() {
        use scene::Kind as K;
        w.folk.goals.retain(|g| matches!(g.kind, boss::GoalKind::Campaign(_)));
        w.folk.scenes.retain(|s| {
            s.done
                || !matches!(
                    s.kind,
                    K::BossFirst
                        | K::BossMeeting
                        | K::TeamMeeting
                        | K::PressIntro
                        | K::Press
                        | K::StaffReport
                        | K::StaffMeeting
                        | K::Discipline
                        | K::Council
                        | K::Firing
                        | K::Interview
                        | K::Proposal
                        | K::Captains
                )
        });
    }
    // A career that took an NFL club with games left and an interim for
    // them, saved before your first season was counted as the next one.
    if let Some(you) = w.career.as_ref().map(|c| c.coach)
        && let Some(tk) = w.folk.takeover.as_ref()
        && tk.interim.is_some()
        && tk.nfl_at.is_some()
        && let Some(Team::Nfl(t)) = tk.team
        && let Some(j) = w.coaches[you].job.as_mut()
        && j.employer == super::coach::Employer::Nfl(t)
        && j.role == super::coach::Role::HeadCoach
        && j.first == j.since
    {
        j.first = j.since + 1;
    }
}

/// One day on the clock: the world's people (weekly and yearly steps) and
/// your own agenda.
/// The people's steps of day `d` at day minute `t` (the six-part day):
/// staffs, hiring, the boss, team rules and court rulings in office hours;
/// talks and players-only meetings after practice; ties, lives, the
/// network and recruiting calls in the evening; new court cases overnight;
/// staff meetings early; your meetings at their own hours. Proposed, not
/// confirmed where real life sets no hour (topic 4 item 3: the sender's
/// own day).
pub(crate) fn step(w: &mut World, d: Date, t: u16) {
    use super::clock::hour;
    match t {
        // Before any kickoff: the game day's podium (`press::podium`).
        hour::DAWN => {
            ensure_base(w);
            press::podium(w, d);
            // Your own life (coach life CL1): back from a leave, tonight planned.
            you::dawn(w, d);
        }
        hour::PLAN => {
            ensure_base(w);
            if w.seat.is_some() {
                dialogue::staff_meeting_day(w, d);
                install_meet::day(w, d);
                // Your head coach on your side's plan (coordinator's desk).
                super::side_plan::morning(w, d);
            }
        }
        hour::OFFICE => {
            ensure_base(w);
            staffing::day(w, d);
            hiring::day(w, d);
            courts::day(w, d);
            rules::day(w, d);
            boss::day(w, d);
            persona::manner::day(w, d);
            captain::day(w, d);
            if w.seat.is_some() {
                backers::day(w, d);
                takeover::day(w, d);
                roster_call::day(w, d);
                // Who plays hurt this week by his word to you.
                crate::training::word::field::day(w, d);
                scene::day(w, d);
                // After the sweep: who asked to see you, an urgent ask a
                // meeting that waits for you (`coming::day`).
                persona::coming::day(w);
            }
        }
        hour::AFTERNOON => {
            ensure_base(w);
            press::day(w, d);
        }
        hour::PRACTICE => {
            ensure_base(w);
            talks::day(w, d);
            ai_promise::day(w, d);
            // His word to you, judged on its kids (talk direction TD8).
            persona::his_word::day(w);
            dialogue::players_only_day(w, d);
        }
        hour::EVENING => {
            ensure_base(w);
            season_mood::over_it(w, d);
            season_mood::month(w, d);
            ties::day(w, d);
            life::day(w, d);
            bonds::day(w, d);
            network::day(w, d);
            backchannel::day(w, d);
            if w.seat.is_some() {
                dialogue::college_calls(w, d);
                dialogue::settle_calls(w, d);
                persona::talk::recruit::day(w, d);
                // A question a room asked you and you left open weighs on
                // its men each week (group meetings GM2, item 3).
                persona::floor::day(w, d);
            }
            // Your weekly health roll on Fridays (coach life CL1).
            you::evening(w, d);
        }
        // After the portal's landings: what is keyed to a man who left a
        // team closes (sanity check J4).
        hour::NIGHT => {
            leaving::night(w);
            // Your night kept, and on Sundays your week (coach life CL1).
            you::night(w, d);
        }
        hour::OVERNIGHT => {
            ensure_base(w);
            // Before the courts: tonight's arrests on your team open there.
            offfield::night(w, d);
            courts::opens(w);
            if w.seat.is_some() {
                scene::overnight(w, d);
            }
        }
        _ => {}
    }
}

/// A line for your inbox and calendar, about your team, in plain words.
pub(crate) fn post_mine(w: &mut World, d: Date, loud: Loudness, decision: bool, rule: &'static str, text: &str) {
    post_mine_about(w, d, loud, decision, rule, text, None, None);
}

/// The rule of the line a talk leaves when you end it without settling a
/// decision (`persona::talk::wrap`).
pub(crate) const CALL_RULE: &str = "people: decision";

/// `post_mine`, with the coach or the player the line is about linked in
/// its text (the name must appear in `text`), so the line can be found
/// again and closed when that decision is settled (`settle_calls`,
/// `settle_player_calls`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn post_mine_about(
    w: &mut World,
    d: Date,
    loud: Loudness,
    decision: bool,
    rule: &'static str,
    text: &str,
    about: Option<usize>,
    player: Option<u32>,
) {
    let Some(t) = Team::seat(w) else { return };
    let mut e = Event::new(d, t.level(), Kind::Slot, loud, plain(text)).rule(rule);
    match t {
        Team::College(p) => e = e.program(p),
        Team::Nfl(n) => e = e.team(n),
        Team::High(_) | Team::Other(_) => {}
    }
    if decision {
        e = e.decision();
    }
    if let Some(c) = about.filter(|&c| c < w.coaches.len()) {
        let name = plain(&w.coaches[c].name);
        e = e.coach_link(c, &name);
    }
    if let Some(i) = player.and_then(|id| person(w, id)) {
        let name = plain(&w.people[i].name);
        e = e.person(w.people[i].player.id, &name);
    }
    w.calendar.post(e);
}

/// The player a talk's "still your call" line is about left your team
/// (sanity check J4): the line stops waiting on you. A line from before it
/// linked him is found by his name after "your talk with".
pub(crate) fn settle_player_calls(w: &mut World, id: u32, name: &str) {
    if w.seat.is_none() {
        return;
    }
    let (from, to) = (w.today.add(-60), w.today.add(1));
    let who = crate::calendar::Link::Person(id);
    let said = format!("your talk with {name}:");
    for (_, list) in w.calendar.events.range_mut(from..=to) {
        for e in list.iter_mut().filter(|e| e.needs_decision && e.rule == CALL_RULE) {
            if e.refs.iter().any(|r| r.to == who) || !name.is_empty() && e.text.contains(&said) {
                e.needs_decision = false;
            }
        }
    }
}

/// A decision about this coach is settled (he left his job, was hired, or
/// you decided him on his own screen): the red "still your call" lines
/// about him stop waiting on you. The lines stay on the calendar as what
/// happened.
pub(crate) fn settle_calls(w: &mut World, coach: usize) {
    if w.seat.is_none() {
        return;
    }
    let (from, to) = (w.today.add(-60), w.today.add(1));
    let who = crate::calendar::Link::Coach(coach as u32);
    for (_, list) in w.calendar.events.range_mut(from..=to) {
        for e in list.iter_mut().filter(|e| e.needs_decision && e.rule == CALL_RULE) {
            if e.refs.iter().any(|r| r.to == who) {
                e.needs_decision = false;
            }
        }
    }
}

/// Adds a line to your people log (kept to the newest 600).
pub(crate) fn note(w: &mut World, topic: &str, source: String, text: String, angle: Option<String>) {
    let date = Some(w.today);
    w.folk.log.push(Entry { date, topic: topic.to_string(), source, text, angle, check: None });
    if w.folk.log.len() > 600 {
        let cut = w.folk.log.len() - 600;
        if w.logging() {
            w.log_dropped("people log", w.folk.log[..cut].iter());
        }
        w.folk.log.drain(..cut);
    }
}

/// A keyed draw from the people's own stream (never the world's).
pub(crate) fn roll(w: &World, a: u64, b: u64) -> f64 {
    super::season::key_uniform(w.folk.base as u64 ^ 0xF01C_0000_0000 ^ a, b)
}

pub(crate) fn roll_n(w: &World, a: u64, b: u64) -> f64 {
    super::season::key_normal(w.folk.base as u64 ^ 0xF01C_0000_0000 ^ a, b)
}

/// Person index by player id (scenes hold ids, which outlive the list's
/// yearly compaction). None: he has left the world (`World::person_at`,
/// a few reads either way).
pub fn person(w: &World, id: u32) -> Option<usize> {
    w.person_at(id)
}

/// "a" or "an" before a word.
pub fn a_an(word: &str) -> &'static str {
    match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

/// Words for a count ("three", "a dozen").
pub fn count_words(n: usize) -> String {
    const W: [&str; 13] =
        ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    if n < W.len() { W[n].to_string() } else { n.to_string() }
}

/// A noun for a count: `noun(1, "game")` is "game", `noun(3, "game")`
/// "games", `noun(2, "catch")` "catches", `noun(4, "story")` "stories".
pub fn noun(n: impl TryInto<i64>, one: &str) -> String {
    if n.try_into().is_ok_and(|n: i64| n == 1) {
        return one.to_string();
    }
    let b = one.as_bytes();
    let vowel = |c: u8| b"aeiou".contains(&c);
    if one.ends_with('y') && b.len() > 1 && !vowel(b[b.len() - 2]) {
        format!("{}ies", &one[..one.len() - 1])
    } else if ["s", "x", "z", "ch", "sh"].iter().any(|e| one.ends_with(e)) {
        format!("{one}es")
    } else {
        format!("{one}s")
    }
}

/// A record in words: "9-4".
pub fn record(w: u32, l: u32) -> String {
    format!("{w}-{l}")
}
