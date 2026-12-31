//! The film session (update 3, lane 9; SK43-SK53, SK57, SK58): one cut-up
//! watched snap by snap. It starts from one open question (SK47) and ends
//! with your verdict on it; the tape stops before the moment on about one
//! snap in three and asks you to call it (SK48); a half-seen moment asks
//! whether to run it back (SK49); your position coach sits in and talks
//! (SK50), and your analyst if you have one (SK57). What your own eye
//! catches moves your own read (SK43), and the session becomes your report
//! in his file (SK58). "Watch it quick" gives the first look only (SK53).
//!
//! Every roll is keyed (the world's seed, the day, the player, the snap),
//! so a session plays the same way on any machine. Sizes are Claude's,
//! proposed, not confirmed.

use super::tape::{self, Cut, Game, Role, Snap, Still};
use super::{Catch, Tag, Target, words};
use crate::attributes::Attr;
use crate::calendar::Date;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::text::upper_first;
use crate::world::World;
use crate::world::grade::skills::yours;
use crate::world::scouting::file;
use crate::world::scouting::readers::{self, COACH, Staff};
use crate::world::scouting::usual::{self, Yard};
use crate::world::season::{key_normal, key_uniform};
use std::collections::HashSet;

/// Why a second cut-up can't open: the one on the screen comes first.
pub const OPEN: &str = "Finish the cut-up you have open in the film room first.";

/// A team cut-up's hints: the key, the words and the snaps that show it.
pub type Hints = Vec<(String, String, Vec<u8>)>;

/// How you watch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    /// Every snap: calls, run-backs, your coach and analyst in the room.
    Full,
    /// The cut-up for the same time, first look only (SK53).
    Quick,
    /// His game from the stands (SK32): the same stills, no replays.
    Live,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::Full => "full",
            Mode::Quick => "quick",
            Mode::Live => "live",
        }
    }
}

/// What your eye did with one thing on a snap.
pub const NOT_YET: u8 = 0;
pub const CLEAR: u8 = 1;
pub const HALF: u8 = 2;
pub const REPLAYED: u8 = 3;
pub const REPLAY_MISSED: u8 = 4;
pub const MOVED_ON: u8 = 5;
pub const SLIPPED: u8 = 6;

/// Minutes a studied snap takes, and its run-back (minor bug 318): a
/// scout studies a whole game of one player in about an hour (SK46), a
/// starter's 60-odd snaps, so a snap at speed and again slowed is 36
/// seconds and running back its half-seen moment 24 more. They were 4 and
/// 2 minutes, an hour for 12 snaps.
pub const SNAP_MIN: f32 = 0.6;
pub const RUNBACK_MIN: f32 = 0.4;
/// The quick watch (SK53): his snaps once at game speed, 20 seconds each
/// (one side's snaps of a condensed game run about 20 minutes), at most 20
/// minutes.
pub const QUICK_MIN: f32 = 20.0;
pub const QUICK_SNAP_MIN: f32 = 1.0 / 3.0;
/// His game from the stands is the night's game, about three hours
/// whatever his snaps in it (it was 4 minutes a snap of his, then 36
/// seconds once a studied snap was; proposed, not confirmed).
pub const LIVE_MIN: f32 = 180.0;

/// Your eye moving on (Cain 2026-11-04): a settled trait's chance is
/// halved, one not caught yet this cut-up gains 5 points (confirmed
/// 2026-11-05).
pub const EYE_SETTLED: f64 = 0.5;
pub const EYE_FRESH: f64 = 0.05;
/// A snap studied on the full tape (Cain 2026-11-06: "it should obviously
/// reward more than 20 minutes since it uses more hours"): 36 seconds on
/// it and a run-back against a quick skim's 20 at game speed, so each
/// trait's clear chance gains 10 points. The quick watch and the stands
/// stay as they were.
pub const EYE_STUDIED: f64 = 0.10;
/// A cut-up's snaps, the full tape and the quick watch alike (Cain
/// 2026-11-06): the full tape studies the snaps the quick watch skims, so
/// it costs more and catches more. A cut-up is every snap of his in its
/// situation, up to a game's worth (minor bug 318: it was 12 snaps, and
/// the full tape had 6 before).
pub const CUT_SNAPS: usize = 60;
/// His season's film in sets of three games (minor bug 319): once you
/// have watched most of a cut-up in one set, the next watch plays his
/// next three games, up to twelve (nine at a high school).
pub const TAPE_SETS: u8 = 4;
/// The snaps of his a look-back keeps with a verdict, the ones that bear
/// on the question first.
pub const KEPT_SNAPS: usize = 12;

/// Your eye on the men around him (Cain 2026-12-13, "yes to both"): when
/// you watch a man's tape your eye is on him, but the men around him are
/// on the screen too, his teammates and the men across from him. Coaches
/// say you watch a play eleven times, once for each man, so one viewing
/// catches each other man about a tenth as often as the man you watch
/// (`tape::NEAR_FIELD`); the man he faced shares the battle you are
/// watching and is caught half as often (`NEAR_FACED`); the men at the
/// ball, the passer, the carrier, the target, the returner and the
/// tacklers, a quarter (`NEAR_BALL`). Each times your chance to catch the
/// same rating on him (`resolve`). Claude's sizes, proposed, not
/// confirmed.
pub const AROUND_SHARE: [f64; 3] = [0.5, 0.25, 0.1];

/// Your tags (SK44).
pub const TAGS: [&str; 4] = ["Plus", "Minus", "Ask him about this", "Show the staff"];

/// Who sits in with you.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Room {
    /// The coach's index (a college or high school coach), or None for a
    /// drawn NFL position coach (the world keeps none; the coordinator of
    /// his side sits in).
    pub coach: Option<usize>,
    pub name: String,
    pub job: String,
    /// His eye, 1-20.
    pub eye: f64,
}

/// The session in progress.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Session {
    pub target: Target,
    pub cut: Cut,
    pub mode: Mode,
    pub date: Date,
    pub name: String,
    pub pos: Position,
    /// The question to settle (SK47): key, words, why it was picked, its
    /// attributes and the bar at your level.
    pub ask: Option<Question>,
    pub games: Vec<Game>,
    pub snaps: Vec<Snap>,
    /// How many snaps the whole cut-up holds.
    pub cut_n: usize,
    pub at: usize,
    /// 0 ready to play, 1 the tape stopped for a call, 2 watched, 3 your
    /// verdict.
    pub step: u8,
    pub picks: Vec<Option<u8>>,
    pub seen: Vec<Vec<u8>>,
    /// Whether the coach caught each thing (his notes, SK50).
    pub his: Vec<Vec<bool>>,
    pub marks: Vec<Option<u8>>,
    pub tired: Vec<bool>,
    pub minutes: f32,
    pub coach: Option<Room>,
    pub analyst: Option<(String, u8)>,
    /// What was said in the room: (snap, who, words).
    pub talk: Vec<(u8, String, String)>,
    /// The analyst's numbers for the cut-up.
    pub numbers: String,
    /// The game-plan hints a team's tape holds (key, words, snaps).
    #[serde(default)]
    pub hints: Hints,
    /// A team's tape: the kept tape it came from (date, home, away).
    #[serde(default)]
    pub tape_key: Option<(Date, usize, usize)>,
    /// Seconds of your day already watched when the session opened.
    pub salt: u64,
    /// Your own read of each attribute when the session opened, for what
    /// the tape gave you (`Report::moved`).
    #[serde(default)]
    pub before: Vec<Option<(f64, f64)>>,
}

impl Session {
    /// The position the hours count toward (SK63): a player's, none for a
    /// team's tape, as section 9's study.
    pub fn charge(&self) -> Option<Position> {
        matches!(self.target, Target::Player(_)).then_some(self.pos)
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Question {
    pub key: String,
    pub text: String,
    pub why: String,
    pub attrs: Vec<u8>,
    /// Whose starters set the bar for the skills in it (`usual::Yard`): our
    /// level's. What a man is like has no bar (`over_bar`).
    #[serde(default)]
    pub yard: Option<Yard>,
    /// What reports from before 31 December 2026 kept in its place: one
    /// number for every position, which says the level (`Question::yard`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bar: Option<f32>,
}

impl Question {
    /// Whose starters set the bar for the skills in it.
    pub(crate) fn yard(&self) -> Yard {
        self.yard.unwrap_or(match self.bar.unwrap_or(0.0) as i32 {
            70.. => Yard::Nfl,
            62.. => Yard::Fbs,
            60.. => Yard::League(crate::world::pro::other::CFL),
            57.. => Yard::Fcs,
            50.. => Yard::Small,
            _ => Yard::School,
        })
    }
}

/// One snap kept with a report, for the look-back (SK58).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Kept {
    pub sit: String,
    pub job: String,
    pub result: String,
    pub stills: Vec<Still>,
}

/// A finished session: your report in his file (SK58).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub target: Target,
    pub name: String,
    pub date: Date,
    pub cut: Cut,
    pub mode: Mode,
    pub ask: Option<Question>,
    /// 0 yes, 1 no, 2 not sure.
    pub verdict: Option<u8>,
    /// The look-back three years on: whether you were right.
    #[serde(default)]
    pub settled: Option<bool>,
    /// Calls right and made.
    pub calls: (u8, u8),
    /// Things your eye caught, and the lines.
    pub caught: Vec<String>,
    /// (snap, tag) and the snap's line.
    pub marks: Vec<(u8, u8, String)>,
    pub minutes: u16,
    pub coach: Option<String>,
    pub analyst: Option<String>,
    /// The game-plan hints you found (a team's tape).
    #[serde(default)]
    pub hints: Vec<String>,
    /// The snaps it rests on (kept with a verdict only).
    #[serde(default)]
    pub snaps: Vec<Kept>,
    /// Snaps watched.
    #[serde(default)]
    pub watched: u8,
    /// The analyst's view at the end.
    #[serde(default)]
    pub numbers: String,
    /// The coach's answer to the question.
    #[serde(default)]
    pub coach_answer: Option<u8>,
    /// A team's tape: the kept tape it came from (date, home, away).
    #[serde(default)]
    pub tape_key: Option<(Date, usize, usize)>,
    /// What your eye caught, one note a trait (Cain 2026-11-04).
    #[serde(default)]
    pub notes: Vec<Note>,
    /// What the tape gave you (minor bug 322): each attribute your own read
    /// narrowed, its range before and after (none before: read for the
    /// first time).
    #[serde(default)]
    pub moved: Vec<(u8, Option<[u8; 2]>, [u8; 2])>,
    /// How many of the snaps watched were new to you (none on reports
    /// saved before minor bug 322).
    #[serde(default)]
    pub fresh: Option<u8>,
    /// The games of his the snaps watched came from (`game_key`): each is
    /// one film look in your read, however often you watch it (minor bug
    /// 338; none on reports saved before, which count a look a six snaps).
    #[serde(default)]
    pub games: Vec<u64>,
    /// How many of those games no earlier watch of him had played (none on
    /// reports saved before): the report says so when nothing narrowed.
    #[serde(default)]
    pub new_games: Option<u8>,
}

/// The games of his a session's watched snaps came from (`game_key`).
pub(crate) fn seen_games(w: &World, s: &Session) -> Vec<u64> {
    let mut g: Vec<u64> =
        (0..s.snaps.len()).filter(|&k| !s.seen[k].is_empty()).map(|k| game_of(w, &s.games, &s.snaps[k])).collect();
    g.sort_unstable();
    g.dedup();
    g
}

/// What your eye caught of one trait across a cut-up (Cain 2026-11-04:
/// "I'm fine with repetition but make it at least build up to
/// something"): each snap you caught it on with his band there, the
/// down, and how many snaps watched had it on the tape.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Note {
    pub attr: u8,
    /// (snap, band) each time your eye caught it.
    pub seen: Vec<(u8, u8)>,
    /// The down and distance of each ("3rd & 7").
    pub downs: Vec<String>,
    /// Snaps watched that had it on the tape.
    pub of: u8,
}

impl Note {
    pub fn attr(&self) -> Attr {
        Attr::ALL[(self.attr as usize).min(Attr::ALL.len() - 1)]
    }
    pub fn bands(&self) -> Vec<u8> {
        self.seen.iter().map(|x| x.1).collect()
    }
    /// Three or more of a piece: settled, and your eye moves on (confirmed
    /// 2026-11-05).
    pub fn settled(&self) -> bool {
        let b = self.bands();
        b.len() >= 3 && b.iter().max().unwrap_or(&0) - b.iter().min().unwrap_or(&0) <= 1
    }
    /// The note in one line, for the report's list.
    pub fn line(&self) -> String {
        format!("{}: {}", self.attr().label(), words::note_head(&self.bands(), self.of as usize))
    }
}

/// Your notes on a player's cut-up through snap `upto` (not included):
/// one a trait you caught, the most seen first.
pub fn notes(s: &Session, upto: usize) -> Vec<Note> {
    let mut out: Vec<Note> = Vec::new();
    if !matches!(s.target, Target::Player(_)) {
        return out;
    }
    let mut of = [0u8; crate::attributes::ATTRIBUTE_COUNT];
    for k in 0..upto.min(s.snaps.len()) {
        let (sn, seen) = (&s.snaps[k], &s.seen[k]);
        if seen.is_empty() {
            continue;
        }
        for (j, &(a, b)) in sn.cues.iter().enumerate() {
            of[a.index()] = of[a.index()].saturating_add(1);
            if !matches!(seen.get(j), Some(&CLEAR) | Some(&REPLAYED)) {
                continue;
            }
            let down = sn.sit.split(" · ").nth(1).and_then(|x| x.split(',').next()).unwrap_or("").to_string();
            let ai = a.index() as u8;
            let n = match out.iter().position(|n| n.attr == ai) {
                Some(n) => n,
                None => {
                    out.push(Note { attr: ai, ..Default::default() });
                    out.len() - 1
                }
            };
            out[n].seen.push((k as u8, b));
            out[n].downs.push(down);
        }
    }
    for n in &mut out {
        n.of = of[n.attr as usize].max(n.seen.len() as u8);
    }
    out.sort_by_key(|n| std::cmp::Reverse(n.seen.len()));
    out
}

// --- Opening ----------------------------------------------------------------------------------

/// How far a man clears a question's bar, in rating points, the mean over
/// its ratings: a skill over the usual starter at his position at our level,
/// what a man is like (effort, nerve, discipline) over the usual man as good
/// as he is (`usual::clears`), as the tape's lines read them.
pub(crate) fn over_bar(w: &World, i: usize, q: &Question, rating: impl Fn(Attr) -> f64) -> f64 {
    let p = &w.people[i];
    let (now, yard) = (p.player.overall(), q.yard());
    let over = |a: Attr| usual::clears(w, yard, p, now, a, rating(a));
    q.attrs.iter().map(|&a| over(Attr::ALL[a as usize])).sum::<f64>() / q.attrs.len().max(1) as f64
}

/// The questions on offer for a player (SK47), the default first: where
/// your own read has the most left to learn (widest above your eye's
/// floor), where your staff disagree most, and the rest.
pub fn questions(w: &World, id: u32) -> Vec<Question> {
    let Some(i) = super::super::place(w, id) else { return Vec::new() };
    let pos = w.people[i].player.position;
    let Some(staff) = readers::seat_staff(w) else { return Vec::new() };
    let staff_read = readers::read(w, staff, id);
    let own = super::super::yours::own_read(w, staff, id, staff_read.as_ref().map(|x| &x.2));
    let asks = words::asks(pos);
    let wide = |a: &words::Ask| -> f64 {
        let o = own.as_ref();
        a.attrs
            .iter()
            .map(|x| o.and_then(|r| r.attrs.get(x.index()).copied().flatten()).map_or(9.0, |v| v.1))
            .sum::<f64>()
            / a.attrs.len().max(1) as f64
    };
    let split = |a: &words::Ask| -> f64 {
        let Some((_, _, f)) = &staff_read else { return 0.0 };
        let mut s = 0.0;
        for x in a.attrs {
            let cs: Vec<f64> =
                f.per_reader.iter().filter_map(|r| r.get(x.index()).copied().flatten()).map(|v| v.0).collect();
            if cs.len() >= 2 {
                let lo = cs.iter().cloned().fold(f64::MAX, f64::min);
                let hi = cs.iter().cloned().fold(f64::MIN, f64::max);
                s += hi - lo;
            }
        }
        s
    };
    let yard = usual::ours(w);
    let make = |a: &words::Ask, why: String| Question {
        key: a.key.into(),
        text: a.text.into(),
        why,
        attrs: a.attrs.iter().map(|x| x.index() as u8).collect(),
        yard,
        bar: None,
    };
    // How far your read sits above your eye's floor there: what more of
    // his tape can still teach you (minor bug 352: each trait has its own
    // floor, so the subtlest question isn't always the widest).
    let steady = lasting_eye(w, pos);
    let room = |a: &words::Ask| -> f64 {
        wide(a) - a.attrs.iter().map(|&x| super::lean_sd(steady, x)).sum::<f64>() / a.attrs.len().max(1) as f64
    };
    let mut out = Vec::new();
    if let Some(a) = asks.iter().max_by(|x, y| room(x).same_cmp(&room(y))) {
        let seen =
            own.as_ref().is_some_and(|r| a.attrs.iter().any(|x| r.attrs.get(x.index()).copied().flatten().is_some()));
        let why = if seen {
            "Your own read has the most left to learn here."
        } else {
            "Your own read is widest here: you haven't seen it yourself."
        };
        out.push(make(a, why.into()));
    }
    if let Some(a) = asks.iter().filter(|a| split(a) >= 3.0).max_by(|x, y| split(x).same_cmp(&split(y)))
        && !out.iter().any(|q| q.key == a.key)
    {
        out.push(make(a, "Your staff disagree on this one.".into()));
    }
    for a in asks {
        if !out.iter().any(|q| q.key == a.key) {
            out.push(make(a, "Your own pick.".into()));
        }
    }
    out
}

/// Who sits in (SK50): his position coach at a college or high school; at
/// an NFL club the coordinator of his side (the world keeps no NFL
/// position coaches).
fn room_coach(w: &World, pos: Position) -> Option<Room> {
    use crate::world::coach::Group;
    let g = Group::of(pos);
    let you = readers::you(w);
    let mk = |c: usize, job: &str| Room {
        coach: Some(c),
        name: w.coaches[c].name.clone(),
        job: job.to_string(),
        eye: w.coaches[c].evaluation(),
    };
    match readers::seat_staff(w)? {
        Staff::Program(p) => {
            let pr = &w.programs[p];
            let c = pr.position_coaches[g as usize].filter(|&c| Some(c) != you).or_else(|| {
                let side = if g.offense() { pr.oc } else { pr.dc };
                side.filter(|&c| Some(c) != you)
            })?;
            let job = if pr.position_coaches[g as usize] == Some(c) {
                upper_first(g.coach_title())
            } else if g.offense() {
                "Offensive coordinator".to_string()
            } else {
                "Defensive coordinator".to_string()
            };
            Some(mk(c, &job))
        }
        Staff::Club(t) => {
            let tm = &w.nfl[t];
            let c = if g.offense() { tm.oc } else { tm.dc }.filter(|&c| Some(c) != you)?;
            Some(mk(c, if g.offense() { "Offensive coordinator" } else { "Defensive coordinator" }))
        }
        Staff::League(fr) => {
            let tm = w.others.teams.get(fr)?;
            let c = if g.offense() { tm.oc } else { tm.dc }.filter(|&c| Some(c) != you)?;
            Some(mk(c, if g.offense() { "Offensive coordinator" } else { "Defensive coordinator" }))
        }
        // A high school head coach's assistants are teachers the world
        // keeps no record of: you watch alone.
        Staff::School(_) => None,
    }
}

/// Your analyst, if you have one (SK57): an NFL club's analytics director
/// (from 2003), an FBS program's (from 2016); high schools have none.
fn room_analyst(w: &World) -> Option<(String, u8)> {
    let staff = readers::seat_staff(w)?;
    if !readers::has_analytics(w, staff) {
        return None;
    }
    let s = match staff {
        Staff::Club(t) => &w.clubs.get(t)?.support.analytics,
        Staff::Program(p) => &w.programs[p].support.analytics,
        Staff::School(_) | Staff::League(_) => return None,
    };
    let r = if s.rating == 0 { 10 } else { s.rating };
    Some((s.name.clone(), r))
}

/// One of your own players (his practices and games are your tape).
pub fn is_ours(w: &World, id: u32) -> bool {
    use crate::world::Stage;
    let Some(i) = super::super::place(w, id) else { return false };
    let p = &w.people[i];
    match readers::seat_staff(w) {
        Some(Staff::Club(t)) => p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.team == Some(t)),
        Some(Staff::Program(c)) => p.stage == Stage::College && p.college == Some(c),
        Some(Staff::School(h)) => matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) && p.hs == h,
        Some(Staff::League(fr)) => {
            p.stage == Stage::Pro && w.others.teams.get(fr).is_some_and(|t| t.roster.contains(&(i as u32)))
        }
        None => false,
    }
}

/// Opens a player's cut-up (SK45): his tape on the engine, the snaps of
/// the cut, the question, who sits in. Time is spent as you watch.
pub fn open_player(w: &mut World, id: u32, cut: Cut, mode: Mode, ask: Option<&str>) -> Result<String, String> {
    let staff = readers::seat_staff(w).ok_or("Start a career first.")?;
    readers::you(w).ok_or("Start a career first.")?;
    let i = super::super::place(w, id).ok_or("No such player.")?;
    if w.scouting.film.open.is_some() {
        return Err(OPEN.into());
    }
    super::time::can_watch(w, mode)?;
    let ours = is_ours(w, id);
    let cut0 = if ours && cut == Cut::Ours { Cut::Ours } else { cut };
    let qs = questions(w, id);
    // No question picked: the one the cut-up is made for, else the default.
    let fits = words::cut_ask(w.people[i].player.position, cut0);
    let ask = match ask.or(fits) {
        Some(k) => qs.iter().find(|q| q.key == k).cloned().or_else(|| qs.first().cloned()),
        None => qs.first().cloned(),
    };
    let qa: Vec<u8> = ask.as_ref().map(|q| q.attrs.clone()).unwrap_or_default();
    // The snaps of his you have watched before (minor bug 319): a watch
    // again pulls the ones you haven't seen first, then his next games.
    let old = watched_keys(w, id);
    let (tape, cut, picks) = pull(w, id, cut0, mode, ours, &qa, &old)?;
    if picks.is_empty() {
        return Err("He has no snaps of that kind on his tape: try another cut-up.".into());
    }
    let all = tape::cut(&tape, cut, 99).len();
    let p = &w.people[i];
    let (name, pos) = (p.name.clone(), p.player.position);
    let mut snaps: Vec<Snap> = picks.iter().map(|&k| tape.snaps[k].clone()).collect();
    // The tape stops on about one snap in three, the ones that bear on the
    // question (SK48).
    if mode == Mode::Quick {
        for s in &mut snaps {
            s.call = None;
        }
    } else {
        let bears = |s: &Snap| s.cues.iter().any(|c| qa.contains(&(c.0.index() as u8)));
        let want = snaps.len().div_ceil(3).max(1);
        let mut order: Vec<usize> = (0..snaps.len()).filter(|&k| snaps[k].call.is_some()).collect();
        order.sort_by_key(|&k| if bears(&snaps[k]) { 0 } else { 1 });
        let keep: Vec<usize> = order.into_iter().take(want).collect();
        for (k, s) in snaps.iter_mut().enumerate() {
            if !keep.contains(&k) {
                s.call = None;
            }
        }
    }
    let (coach, analyst) = if mode == Mode::Full { (room_coach(w, pos), room_analyst(w)) } else { (None, None) };
    let numbers = analyst.as_ref().map_or(String::new(), |(nm, _)| numbers_line(&tape, cut, &picks, pos, nm));
    let len = snaps.len();
    let s = Session {
        target: Target::Player(id),
        cut,
        mode,
        date: w.today,
        name: name.clone(),
        pos,
        ask,
        games: tape.games.clone(),
        snaps,
        cut_n: all,
        at: 0,
        step: 0,
        picks: vec![None; len],
        seen: vec![Vec::new(); len],
        his: vec![Vec::new(); len],
        marks: vec![None; len],
        tired: vec![false; len],
        minutes: 0.0,
        coach,
        analyst,
        talk: Vec::new(),
        numbers,
        hints: Vec::new(),
        tape_key: None,
        salt: w.scouting.film.version as u64 ^ (w.scouting.film.reports.len() as u64) << 20,
        before: own_now(w, id),
    };
    let _ = staff;
    w.scouting.film.open = Some(s);
    if mode == Mode::Quick {
        return quick(w);
    }
    Ok(format!("{}: {} snaps of {name}.", cut.words(pos), len))
}

/// The set a watch plays, its cut-up, the snaps it plays and which of the
/// set's snaps you have seen (`Film::choose`).
type Chosen = (usize, Cut, Vec<usize>, Vec<bool>);

/// His film for a watch, each set of games built once (minor bug 319):
/// from the stands tonight's game, your own player his snaps for you,
/// else his season in sets of three games.
struct Film<'a> {
    w: &'a World,
    id: u32,
    mode: Mode,
    ours: bool,
    sets: Vec<Option<Result<tape::Tape, String>>>,
}

impl<'a> Film<'a> {
    fn new(w: &'a World, id: u32, mode: Mode, ours: bool) -> Self {
        let n = match super::super::place(w, id) {
            Some(i) if mode != Mode::Live && !ours => tape::sets(w, i).max(1) as usize,
            _ => 1,
        };
        Film { w, id, mode, ours, sets: (0..n).map(|_| None).collect() }
    }

    fn set(&mut self, k: usize) -> &Result<tape::Tape, String> {
        let (w, id, mode, ours) = (self.w, self.id, self.mode, self.ours);
        self.sets[k].get_or_insert_with(|| {
            if mode == Mode::Live {
                tape::live_tape(w, id)
            } else if ours {
                tape::our_tape(w, id)
            } else {
                tape::player_tape_set(w, id, k as u8)
            }
        })
    }

    /// The set of his games a watch of the cut-up plays and the snaps it
    /// plays, with which of the set's snaps you have seen: the first set
    /// whose cut-up is mostly new to you (its snaps and its games), else
    /// the one with the most games you haven't watched for the question,
    /// then the most snaps new to you. The cut-up asked for is looked for
    /// in every set first; watched quick, another cut-up only when no set
    /// has it (the brief shows the cut-up the watch plays).
    fn choose(&mut self, cut0: Cut, qa: &[u8], old: &HashSet<u64>) -> Result<Chosen, String> {
        let (w, mode) = (self.w, self.mode);
        let mut best: Option<((usize, usize), Chosen)> = None;
        for other in [false, true] {
            if other && (mode != Mode::Quick || best.as_ref().is_some_and(|b| !b.1.2.is_empty())) {
                break;
            }
            for k in 0..self.sets.len() {
                let t = match self.set(k) {
                    Ok(t) => t,
                    Err(e) if k == 0 => return Err(e.clone()),
                    Err(_) => break,
                };
                let (cut, picks, seen) = pick(w, t, cut0, mode, qa, old, other);
                if mode == Mode::Live || tape::mostly_new(t, cut, CUT_SNAPS, qa, &picks, &seen) {
                    return Ok((k, cut, picks, seen));
                }
                let fresh = picks.iter().filter(|&&j| !seen[j]).count();
                let value = (tape::new_games(t, &picks, qa, &seen).1, fresh);
                if best.as_ref().is_none_or(|b| value > b.0 || (b.1.2.is_empty() && !picks.is_empty())) {
                    best = Some((value, (k, cut, picks, seen)));
                }
            }
        }
        best.map(|b| b.1).ok_or_else(|| "There is no film of him.".into())
    }

    /// The tape of a set, taken out of the film.
    fn take(mut self, k: usize) -> Result<tape::Tape, String> {
        self.sets.get_mut(k).and_then(Option::take).unwrap_or_else(|| Err("There is no film of him.".into()))
    }
}

/// The snaps of one tape a watch of the cut-up plays, and which of the
/// tape's snaps you have seen: from the stands his snaps of tonight's
/// game; watched quick with `other`, any cut-up his tape has when this
/// one is empty.
fn pick(
    w: &World,
    tape: &tape::Tape,
    cut0: Cut,
    mode: Mode,
    qa: &[u8],
    old: &HashSet<u64>,
    other: bool,
) -> (Cut, Vec<usize>, Vec<bool>) {
    let seen: Vec<bool> = tape.snaps.iter().map(|sn| old.contains(&key_of(w, &tape.games, sn))).collect();
    if mode == Mode::Live {
        let picks = (0..tape.snaps.len())
            .filter(|&k| tape.snaps[k].game == 0 && tape.snaps[k].role != Role::Away)
            .take(10)
            .collect();
        return (cut0, picks, seen);
    }
    let picks = tape::cut_for(tape, cut0, CUT_SNAPS, qa, &seen);
    if picks.is_empty()
        && mode == Mode::Quick
        && other
        && let Some((c, p)) =
            Cut::ALL.iter().map(|&c| (c, tape::cut_for(tape, c, CUT_SNAPS, qa, &seen))).find(|x| !x.1.is_empty())
    {
        return (c, p, seen);
    }
    (cut0, picks, seen)
}

/// Why his tape can't be had now, if it can't (the brief says so in
/// place of empty cut-ups).
pub fn tape_error(w: &World, id: u32) -> Option<String> {
    let mut f = Film::new(w, id, Mode::Full, is_ours(w, id));
    f.set(0).as_ref().err().cloned()
}

/// The tape a watch plays from, its cut-up and the snaps it plays (minor
/// bug 319): a watch again moves on to his next games once you have seen
/// most of a cut-up.
fn pull(
    w: &World,
    id: u32,
    cut0: Cut,
    mode: Mode,
    ours: bool,
    qa: &[u8],
    old: &HashSet<u64>,
) -> Result<(tape::Tape, Cut, Vec<usize>), String> {
    let mut f = Film::new(w, id, mode, ours);
    let (k, cut, picks, _) = f.choose(cut0, qa, old)?;
    Ok((f.take(k)?, cut, picks))
}

/// What a cut-up holds before you watch it (minor bug 322): the snaps a
/// watch plays, how many are new to you, the games they come from, and
/// how many show each of the question's ratings.
#[derive(Clone, Debug)]
pub struct Preview {
    pub cut: Cut,
    pub snaps: usize,
    pub fresh: usize,
    pub games: Vec<String>,
    /// How many of those games you haven't watched for the question
    /// (minor bug 338: a game is one look of him).
    pub new_games: usize,
    /// Each of the question's ratings (`Attr::index`) and the snaps that
    /// show it.
    pub shows: Vec<(u8, usize)>,
}

/// Every cut-up's preview for a player and a question (minor bug 322):
/// each set of his games is built once.
pub fn preview(w: &World, id: u32, ask: Option<&str>) -> Vec<Preview> {
    let Some(i) = super::super::place(w, id) else { return Vec::new() };
    let pos = w.people[i].player.position;
    let ours = is_ours(w, id);
    let qs = questions(w, id);
    let old = watched_keys(w, id);
    let mut f = Film::new(w, id, Mode::Full, ours);
    let mut cuts: Vec<Cut> = Cut::ALL.to_vec();
    if ours {
        cuts.insert(0, Cut::Ours);
    }
    let mut out = Vec::new();
    for c in cuts {
        let key = ask.or(words::cut_ask(pos, c));
        let qa: Vec<u8> =
            qs.iter().find(|q| Some(q.key.as_str()) == key).or(qs.first()).map(|q| q.attrs.clone()).unwrap_or_default();
        let Ok((k, cut, picks, seen)) = f.choose(c, &qa, &old) else { continue };
        let Some(Some(Ok(t))) = f.sets.get(k) else { continue };
        let shows = qa
            .iter()
            .map(|&a| (a, picks.iter().filter(|&&j| t.snaps[j].cues.iter().any(|x| x.0.index() as u8 == a)).count()))
            .collect();
        let mut games: Vec<u8> = picks.iter().map(|&j| t.snaps[j].game).collect();
        games.sort_unstable();
        games.dedup();
        out.push(Preview {
            cut,
            snaps: picks.len(),
            fresh: picks.iter().filter(|&&j| !seen[j]).count(),
            games: games.iter().filter_map(|&g| t.games.get(g as usize).map(|x| x.label.clone())).collect(),
            new_games: tape::new_games(t, &picks, &qa, &seen).1,
            shows,
        });
    }
    out
}

/// Opens a team's tape (SK54): snaps built by the game's film room from a
/// kept tape of your next opponent, with the hints it holds.
#[allow(clippy::too_many_arguments)]
pub fn open_team(
    w: &mut World,
    team: u16,
    name: String,
    games: Vec<Game>,
    snaps: Vec<Snap>,
    hints: Hints,
    tape_key: (Date, usize, usize),
    mode: Mode,
) -> Result<String, String> {
    readers::you(w).ok_or("Start a career first.")?;
    if w.scouting.film.open.is_some() {
        return Err(OPEN.into());
    }
    super::time::can_watch(w, mode)?;
    if snaps.is_empty() {
        return Err("That tape has no snaps worth a cut-up.".into());
    }
    let len = snaps.len();
    let coach = if mode == Mode::Full { room_coordinator(w) } else { None };
    let analyst = if mode == Mode::Full { room_analyst(w) } else { None };
    let s = Session {
        target: Target::Team(team),
        cut: Cut::ThirdDowns,
        mode,
        date: w.today,
        name: name.clone(),
        pos: Position::QB,
        ask: Some(Question {
            key: "opp".into(),
            text: format!("What are {name} running when it matters?"),
            why: "Their habits on the downs that decide games.".into(),
            attrs: Vec::new(),
            yard: None,
            bar: None,
        }),
        games,
        snaps,
        cut_n: len,
        at: 0,
        step: 0,
        picks: vec![None; len],
        seen: vec![Vec::new(); len],
        his: vec![Vec::new(); len],
        marks: vec![None; len],
        tired: vec![false; len],
        minutes: 0.0,
        coach,
        analyst,
        talk: Vec::new(),
        numbers: String::new(),
        hints,
        tape_key: Some(tape_key),
        salt: w.scouting.film.version as u64 ^ 0x7EA4,
        before: Vec::new(),
    };
    w.scouting.film.open = Some(s);
    if mode == Mode::Quick {
        return quick(w);
    }
    Ok(format!("{name}'s tape: {len} snaps."))
}

/// For a team's tape the coordinator of the side that faces it sits in.
fn room_coordinator(w: &World) -> Option<Room> {
    let you = readers::you(w);
    let c = match readers::seat_staff(w)? {
        Staff::Program(p) => w.programs[p].dc.or(w.programs[p].oc),
        Staff::Club(t) => w.nfl[t].dc.or(w.nfl[t].oc),
        Staff::League(fr) => w.others.teams.get(fr).and_then(|t| t.dc.or(t.oc)),
        Staff::School(_) => None,
    }
    .filter(|&c| Some(c) != you)?;
    Some(Room {
        coach: Some(c),
        name: w.coaches[c].name.clone(),
        job: "Coordinator".into(),
        eye: w.coaches[c].evaluation(),
    })
}

/// The analyst's numbers for the cut-up (SK57).
/// The analyst's numbers on the snaps the watch plays (a watch again
/// plays his next games, and his numbers are theirs).
fn numbers_line(t: &tape::Tape, cut: Cut, ks: &[usize], pos: Position, who: &str) -> String {
    let mut s = tape::Stat::default();
    for &k in ks {
        let x = t.snaps[k].stat;
        s.targets += x.targets;
        s.catches += x.catches;
        s.yards += x.yards;
        s.carries += x.carries;
        s.att += x.att;
        s.comp += x.comp;
        s.sacks += x.sacks;
        s.pressures += x.pressures;
        s.reps += x.reps;
        s.wins += x.wins;
        s.tackles += x.tackles;
        s.missed += x.missed;
        s.pbu += x.pbu;
        s.ints += x.ints;
        s.td += x.td;
    }
    let first = crate::world::names::surname_of(who);
    let what = crate::text::lower(cut.words(pos));
    let body = match pos {
        Position::QB => {
            format!("{} of {} for {} yards, {} sacks, {} interceptions", s.comp, s.att, s.yards, s.sacks, s.ints)
        }
        Position::RB => {
            format!("{} carries, {} yards, {} targets, {} caught", s.carries, s.yards, s.targets, s.catches)
        }
        Position::WR | Position::TE => format!("{} targets, {} caught, {} yards", s.targets, s.catches, s.yards),
        Position::OT | Position::IOL => format!("{} reps, {} lost or pressures allowed", s.reps, s.pressures),
        Position::EDGE | Position::DT => {
            format!("{} rush reps, {} pressures, {} sacks, {} tackles", s.reps, s.pressures, s.sacks, s.tackles)
        }
        Position::CB | Position::S | Position::LB => format!(
            "{} targets, {} caught for {} yards, {} broken up, {} tackles, {} missed",
            s.targets, s.catches, s.yards, s.pbu, s.tackles, s.missed
        ),
        _ => format!("{} snaps", ks.len()),
    };
    format!("{first}: “{} on {what}: {body}.”", ks.len().to_string() + " snaps")
}

// --- Watching -----------------------------------------------------------------------------------

fn take(w: &mut World) -> Result<Session, String> {
    w.scouting.film.open.take().ok_or_else(|| "No film is open.".to_string())
}

fn put(w: &mut World, s: Session) {
    w.scouting.film.open = Some(s);
}

/// Your eye on this session's player (SK43, SK63): your evaluation, what
/// your hours at his position taught you, less a long day's tiredness.
fn eye(w: &World, pos: Position) -> f64 {
    let base = super::super::yours::your_eye(w).unwrap_or(10.0);
    base + super::time::position_edge(w, pos)
}

/// Your eye at rest on his position (minor bug 352): your evaluation and
/// what your hours there taught it, without the weeks' wear. It sizes your
/// lasting misjudgment of him (`lean_sd`), which a tired week doesn't move.
pub(crate) fn lasting_eye(w: &World, pos: Position) -> f64 {
    let base = super::super::yours::your_eye(w).unwrap_or(10.0);
    base + super::time::hours_edge(w, pos)
}

fn roll(s: &Session, w: &World, snap: usize, k: usize, salt: u64) -> f64 {
    let id = match s.target {
        Target::Player(id) => id as u64,
        Target::Team(t) => 0x7EA0_0000 | t as u64,
    };
    key_uniform(
        w.options.seed as u64 ^ (s.date.0 as u64) << 32 ^ s.salt << 8 ^ salt,
        id ^ (snap as u64) << 40 ^ (k as u64) << 52,
    )
}

/// Plays the snap (the first two stills, or to the stop for a call).
pub fn play(w: &mut World) -> Result<(), String> {
    let mut s = take(w)?;
    if s.step != 0 {
        put(w, s);
        return Err("Play the next snap first.".into());
    }
    if s.mode == Mode::Full {
        if let Err(e) = super::time::spend(w, SNAP_MIN / 60.0, s.charge()) {
            put(w, s);
            return Err(e);
        }
        s.minutes += SNAP_MIN;
    } else if s.mode == Mode::Live {
        s.minutes = LIVE_MIN;
    }
    if s.snaps[s.at].call.is_some() {
        s.step = 1;
        put(w, s);
        return Ok(());
    }
    resolve(w, &mut s);
    put(w, s);
    Ok(())
}

/// Your call on the stopped snap (SK48).
pub fn call(w: &mut World, pick: u8) -> Result<(), String> {
    let mut s = take(w)?;
    if s.step != 1 {
        put(w, s);
        return Err("The tape isn't stopped for a call.".into());
    }
    let at = s.at;
    s.picks[at] = Some(pick);
    if let (Some(c), Some(r)) = (s.snaps[at].call.clone(), s.coach.clone()) {
        let right = pick == c.right;
        let first = first_name(&r.name);
        let line = if right {
            match roll(&s, w, at, 9, 0xCA11) {
                x if x < 0.5 => format!("{first} nods: “You're seeing him.”"),
                _ => format!("{first}: “Yep. {}”", upper_first(&c.truth)),
            }
        } else {
            format!("{first}: “Not this time, Coach: {}”", c.truth)
        };
        s.talk.push((at as u8, r.name.clone(), line));
    }
    resolve(w, &mut s);
    put(w, s);
    Ok(())
}

fn first_name(n: &str) -> String {
    crate::world::names::surname_of(n).to_string()
}

/// What your eye catches on the snap as it plays out (SK43), what the
/// coach and the analyst say (SK50, SK57), how tired you are (SK59).
fn resolve(w: &mut World, s: &mut Session) {
    let at = s.at;
    let snap = s.snaps[at].clone();
    let e = eye(w, s.pos);
    let t = super::time::tiredness(w);
    s.tired[at] = t > 0.25;
    let qa: Vec<u8> = s.ask.as_ref().map(|q| q.attrs.clone()).unwrap_or_default();
    // Your eye moves on (Cain 2026-11-04): a trait you have settled draws
    // it half as often, one you haven't caught yet a little more.
    let so_far = notes(s, at);
    let mut seen = Vec::with_capacity(snap.cues.len().max(1));
    let mut his = Vec::with_capacity(snap.cues.len().max(1));
    let n_cues = if matches!(s.target, Target::Team(_)) { 1 } else { snap.cues.len() };
    for k in 0..n_cues {
        let (subtle, on_q) = match s.target {
            Target::Player(_) => {
                let a = snap.cues[k].0;
                (words::subtle(a), qa.contains(&(a.index() as u8)))
            }
            // A team's habit: your call shows it, else your eye.
            Target::Team(_) => (0.55, true),
        };
        let called_right =
            matches!(s.target, Target::Team(_)) && snap.call.as_ref().is_some_and(|c| s.picks[at] == Some(c.right));
        let (fresh, settled) = match s.target {
            Target::Player(_) => {
                let n = so_far.iter().find(|n| n.attr == snap.cues[k].0.index() as u8);
                (n.is_none() && at > 0, n.is_some_and(Note::settled))
            }
            Target::Team(_) => (false, false),
        };
        let p_clear = clamp(
            0.30 + 0.035 * (e - 10.0) - 0.40 * subtle
                + if on_q { 0.12 } else { 0.0 }
                + if fresh { EYE_FRESH } else { 0.0 }
                + if s.mode == Mode::Full { EYE_STUDIED } else { 0.0 },
            0.04,
            0.95,
        ) * (1.0 - 0.5 * t)
            * if settled { EYE_SETTLED } else { 1.0 };
        let p_half = if s.mode == Mode::Quick { 0.0 } else { 0.35 * (1.0 - 0.6 * t) };
        let u = roll(s, w, at, k, 0x5EE0);
        let v = if called_right || u < p_clear {
            CLEAR
        } else if u < p_clear + p_half {
            if s.mode == Mode::Live { MOVED_ON } else { HALF }
        } else {
            SLIPPED
        };
        seen.push(v);
        // The coach in the room saw it with his own eye.
        let ce = s.coach.as_ref().map_or(0.0, |c| c.eye);
        let pc = clamp(0.40 + 0.035 * (ce - 10.0) - 0.30 * subtle, 0.05, 0.95);
        his.push(s.coach.is_some() && roll(s, w, at, k, 0xC0AC) < pc);
    }
    s.seen[at] = seen;
    s.his[at] = his;
    // The room talks.
    if let Some(r) = s.coach.clone() {
        let first = first_name(&r.name);
        let line = match s.target {
            Target::Player(_) => coach_line(s, at, &first),
            Target::Team(_) => {
                let c = snap.call.as_ref();
                let truth = c.map(|c| c.opts[c.right as usize].clone()).unwrap_or_default();
                if s.his[at].first() == Some(&true) {
                    format!("{first}: “{truth}. Quality control had it too.”")
                } else {
                    format!("{first}: “{truth}, I think. Let's see it again on another tape.”")
                }
            }
        };
        if !line.is_empty() {
            s.talk.push((at as u8, r.name.clone(), line));
        }
    }
    if let Some((nm, rating)) = s.analyst.clone()
        && matches!(s.target, Target::Player(_))
        && snap.role != Role::Away
    {
        let first = first_name(&nm);
        let st = snap.stat;
        let line = if st.targets > 0 {
            format!(
                "{first}: “{} on this one. {}”",
                if st.catches > 0 { "Caught" } else { "Not caught" },
                s.numbers_tail(rating)
            )
        } else if st.reps > 0 {
            format!(
                "{first}: “{} on this rep. {}”",
                if st.pressures > 0 { "A loss" } else { "A win" },
                s.numbers_tail(rating)
            )
        } else if st.carries > 0 {
            format!("{first}: “{} yards on the carry. {}”", st.yards, s.numbers_tail(rating))
        } else {
            String::new()
        };
        if !line.is_empty() {
            s.talk.push((at as u8, nm.clone(), line));
        }
    }
    s.step = 2;
}

impl Session {
    /// The analyst's tail: where the numbers and the tape disagree (SK6,
    /// SK57); a sharper analyst says more.
    fn numbers_tail(&self, rating: u8) -> String {
        let watched: Vec<&Snap> = self.snaps.iter().take(self.at + 1).collect();
        let g: i32 = watched.iter().map(|s| s.grade as i32).sum();
        let st: i32 = watched
            .iter()
            .map(|s| {
                let x = s.stat;
                -((x.catches as i32 > 0 && matches!(s.role, Role::Cover)) as i32)
                    + (x.pbu + x.ints) as i32
                    + x.wins as i32
                    - x.pressures as i32 * (matches!(s.role, Role::PassPro | Role::RunBlock) as i32)
            })
            .sum();
        if rating >= 13 && g.signum() != st.signum() && st != 0 {
            if st < g {
                "The numbers like him less than the tape does.".into()
            } else {
                "The numbers like him more than the tape does.".into()
            }
        } else if rating >= 9 {
            "The numbers agree with the tape so far.".into()
        } else {
            String::new()
        }
    }
}

/// The coach's word on a snap (SK50): what he saw, and when you caught
/// something he missed.
fn coach_line(s: &Session, at: usize, first: &str) -> String {
    let snap = &s.snaps[at];
    let seen = &s.seen[at];
    let his = &s.his[at];
    // You caught it, he didn't.
    if let Some(k) = (0..seen.len()).find(|&k| seen[k] == CLEAR && !his[k]) {
        let a = snap.cues[k].0;
        return format!("{first}: “I didn't have that one. Good eye on his {}.”", words::short(a));
    }
    // He points out what he saw.
    if let Some(k) = (0..his.len()).find(|&k| his[k]) {
        let (a, b) = snap.cues[k];
        let line = words::cue(s.pos, a, b as usize);
        return match b {
            3 | 4 => format!("{first}: “{line} That's what I like.”"),
            0 | 1 => format!("{first}: “{line} We can coach that, but it's there.”"),
            _ => format!("{first}: “{line}”"),
        };
    }
    String::new()
}

/// A half-seen moment: run it back (SK49). Running the snap back shows
/// everything half-seen on it again, each by your eye (minor bug 318: one
/// thing a run-back).
pub fn runback(w: &mut World) -> Result<(), String> {
    let mut s = take(w)?;
    let at = s.at;
    let halves: Vec<usize> = s.seen.get(at).map_or(Vec::new(), |v| (0..v.len()).filter(|&k| v[k] == HALF).collect());
    if halves.is_empty() {
        put(w, s);
        return Err("Nothing to run back on this snap.".into());
    }
    if let Err(e) = super::time::spend(w, RUNBACK_MIN / 60.0, s.charge()) {
        put(w, s);
        return Err(e);
    }
    s.minutes += RUNBACK_MIN;
    let e = eye(w, s.pos);
    let t = super::time::tiredness(w);
    let p = clamp(0.60 + 0.03 * (e - 10.0), 0.30, 0.97) * (1.0 - 0.3 * t);
    let mut first_got = None;
    for &k in &halves {
        let got = roll(&s, w, at, k, 0x2BAC) < p;
        s.seen[at][k] = if got { REPLAYED } else { REPLAY_MISSED };
        if got && first_got.is_none() {
            first_got = Some(k);
        }
    }
    if let Some(k) = first_got
        && let (Some(r), Target::Player(_)) = (s.coach.clone(), s.target)
    {
        let first = first_name(&r.name);
        let line = if s.his[at].get(k) == Some(&true) {
            format!("{first}: “You saw it too. Good.”")
        } else {
            format!("{first}: “Huh. I missed that the first time.”")
        };
        s.talk.push((at as u8, r.name.clone(), line));
    }
    put(w, s);
    Ok(())
}

/// Move on and keep the time (SK49).
pub fn move_on(w: &mut World) -> Result<(), String> {
    let mut s = take(w)?;
    let at = s.at;
    for x in s.seen[at].iter_mut() {
        if *x == HALF {
            *x = MOVED_ON;
        }
    }
    put(w, s);
    Ok(())
}

/// Your mark on the snap (SK44); your coach pushes back when it goes
/// against his grade (SK50).
pub fn mark(w: &mut World, tag: u8) -> Result<(), String> {
    let mut s = take(w)?;
    let at = s.at;
    if tag as usize >= TAGS.len() || s.step != 2 {
        put(w, s);
        return Err("Mark a snap once it has played.".into());
    }
    s.marks[at] = if s.marks[at] == Some(tag) { None } else { Some(tag) };
    if let (Some(r), Target::Player(_)) = (s.coach.clone(), s.target)
        && tag <= 1
        && s.marks[at] == Some(tag)
    {
        let g = coach_grade(&s, w, at);
        let first = first_name(&r.name);
        if tag == 0 && g < 0 {
            s.talk.push((at as u8, r.name.clone(), format!("{first}: “I had that one as a minus, Coach.”")));
        } else if tag == 1 && g > 0 {
            s.talk.push((at as u8, r.name.clone(), format!("{first}: “I'd give him that one. He did his job.”")));
        }
    }
    put(w, s);
    Ok(())
}

/// The coach's grade of a snap: the engine's, read through his eye.
fn coach_grade(s: &Session, w: &World, at: usize) -> i8 {
    let g = s.snaps[at].grade;
    let ce = s.coach.as_ref().map_or(10.0, |c| c.eye);
    let miss = clamp(0.25 - 0.012 * (ce - 10.0), 0.03, 0.4);
    if roll(s, w, at, 7, 0x96AD) < miss { if g == 0 { 1 } else { 0 } } else { g }
}

/// On to the next snap, or your verdict.
pub fn next(w: &mut World) -> Result<(), String> {
    let mut s = take(w)?;
    if s.step != 2 {
        put(w, s);
        return Err("Play this snap first.".into());
    }
    for x in s.seen[s.at].iter_mut() {
        if *x == HALF {
            *x = MOVED_ON;
        }
    }
    if s.at + 1 < s.snaps.len() {
        s.at += 1;
        s.step = 0;
    } else {
        s.step = 3;
    }
    put(w, s);
    Ok(())
}

/// Your verdict (SK47): 0 yes, 1 no, 2 not sure; the session ends and
/// becomes your report.
pub fn verdict(w: &mut World, answer: u8) -> Result<String, String> {
    let s = take(w)?;
    if s.step != 3 {
        put(w, s);
        return Err("Watch the cut-up first.".into());
    }
    Ok(finish(w, s, Some(answer.min(2)), false))
}

/// Leave the film room: what you watched still counts.
pub fn close(w: &mut World) -> Result<String, String> {
    let s = take(w)?;
    let watched = s.seen.iter().filter(|v| !v.is_empty()).count();
    if watched == 0 {
        return Ok("Closed before a snap was played.".into());
    }
    Ok(finish(w, s, None, false))
}

/// The full tape played straight through on one press (Cain 2026-11-06,
/// a temporary override the game turns on until the film revamp): the
/// tape never stops for a call, every snap is played and charged as in a
/// full session with the room in it, and a half-seen moment is run back
/// while your hours last. The tape is saved at once with no verdict asked
/// (Cain 2026-11-07, minor bug 312: one click and the result lands), a
/// player's or a team's, or what was watched when your hours ran out.
/// It also finishes a full tape an older build left open: stopped for a
/// call (the snap plays on without one; calls already made keep theirs)
/// or waiting for the verdict.
pub fn run_through(w: &mut World) -> Result<String, String> {
    let s = w.scouting.film.open.as_mut().ok_or("No film open.")?;
    for (sn, pick) in s.snaps.iter_mut().zip(&s.picks) {
        if pick.is_none() {
            sn.call = None;
        }
    }
    loop {
        let (step, half) = {
            let s = w.scouting.film.open.as_ref().ok_or("No film open.")?;
            (s.step, s.seen.get(s.at).is_some_and(|v| v.contains(&HALF)))
        };
        match step {
            0 => {
                if let Err(e) = play(w) {
                    return close(w).map(|said| format!("{e} {said}"));
                }
            }
            1 => {
                let mut s = take(w)?;
                resolve(w, &mut s);
                put(w, s);
            }
            2 if half && runback(w).is_ok() => {}
            2 => next(w)?,
            _ => break,
        }
    }
    let s = take(w)?;
    Ok(finish(w, s, None, true))
}

/// "Watch it quick" (SK53): the cut-up for twenty minutes, what your eye
/// catches the first time through, no calls, replays or coach talk.
fn quick(w: &mut World) -> Result<String, String> {
    let mut s = take(w)?;
    // His snaps once at game speed, as many as your hours left allow.
    // A quick watch opens and plays at once: one that can't play leaves
    // nothing open in the film room.
    let afford = ((super::time::left(w) * 60.0 + 0.01) / QUICK_SNAP_MIN).floor() as usize;
    let n = s.snaps.len().min(afford).min((QUICK_MIN / QUICK_SNAP_MIN).round() as usize);
    if n == 0 {
        return Err(super::time::can_watch(w, Mode::Quick).err().unwrap_or_else(|| "No film hours left.".into()));
    }
    if n < s.snaps.len() {
        // Cut short by your hours: the snaps that show the question's
        // rarest ratings first, as the cut-up was picked, in tape order.
        let qa: Vec<u8> = s.ask.as_ref().map(|q| q.attrs.clone()).unwrap_or_default();
        let shows = |x: &Snap, a: u8| x.cues.iter().any(|c| c.0.index() as u8 == a);
        let rare: Vec<(u8, f64)> =
            qa.iter().map(|&a| (a, 1.0 / s.snaps.iter().filter(|x| shows(x, a)).count().max(1) as f64)).collect();
        let score = |x: &Snap| rare.iter().filter(|r| shows(x, r.0)).map(|r| r.1).sum::<f64>();
        let mut keep: Vec<usize> = (0..s.snaps.len()).collect();
        keep.sort_by(|&a, &b| score(&s.snaps[b]).same_cmp(&score(&s.snaps[a])).then(a.cmp(&b)));
        keep.truncate(n);
        keep.sort_unstable();
        let kept: Vec<Snap> = keep.iter().map(|&k| s.snaps[k].clone()).collect();
        s.snaps = kept;
    }
    s.snaps.truncate(n);
    s.picks.truncate(n);
    s.seen.truncate(n);
    s.his.truncate(n);
    s.marks.truncate(n);
    s.tired.truncate(n);
    let mins = n as f32 * QUICK_SNAP_MIN;
    super::time::spend(w, mins / 60.0, s.charge())?;
    s.minutes = mins;
    for k in 0..s.snaps.len() {
        s.at = k;
        resolve(w, &mut s);
    }
    s.step = 3;
    Ok(finish(w, s, None, false))
}

/// The session ends (SK58): catches into your own read, the looks into
/// his file (yours, and your coach's notes into your staff's), the calls
/// into your coach's respect for your eye, the tags carried forward, the
/// report kept, the hours counted (SK63), and maybe a kid off the tape
/// (SK34).
fn finish(w: &mut World, s: Session, verdict: Option<u8>, read_says: bool) -> String {
    let d = w.today;
    let you = readers::you(w).map(|c| COACH + c as u32);
    let e = eye(w, s.pos);
    let mut caught_lines = Vec::new();
    let mut found_hints: Vec<String> = Vec::new();
    let mut catches: Vec<Catch> = Vec::new();
    let watched = s.seen.iter().filter(|v| !v.is_empty()).count();
    let notes_now = notes(&s, s.snaps.len());
    let mut around_catches: Vec<Catch> = Vec::new();
    let mut around_line: Option<String> = None;
    match s.target {
        Target::Player(id) => {
            if let Some(i) = super::super::place(w, id) {
                catches.extend(caught(w, &s));
                caught_lines.extend(notes_now.iter().map(Note::line));
                // The look in his file under your name; your coach's notes
                // in your staff's file (his read, not yours).
                let kind = film_kind(w, i);
                // From the stands the trip already put the game in his
                // file; tape is a film look under your name.
                let new = match you {
                    Some(you) if s.mode != Mode::Live => super::super::dept::add(w, id, you, kind, d),
                    _ => false,
                };
                super::queue::watched(w, id);
                // The club's file keeps a copy of a new look for the board
                // (from the stands, the trip's copy is already there).
                if new
                    && let Some(Staff::Club(c)) = readers::seat_staff(w)
                    && w.nfl.get(c).and_then(|x| x.head_coach) == readers::you(w)
                {
                    super::super::dept::club_copy(w, c, id, crate::world::pro::scouts::LookKind::Film, d);
                }
                if new && let Some(Staff::League(fr)) = readers::seat_staff(w) {
                    super::super::dept::league_copy(w, fr, id, crate::world::pro::scouts::LookKind::Film, d);
                }
                if let Some(r) = &s.coach
                    && let Some(c) = r.coach
                {
                    match readers::seat_staff(w) {
                        Some(Staff::Club(t)) => {
                            let role = if w.nfl[t].oc == Some(c) {
                                crate::world::pro::scouts::OC
                            } else {
                                crate::world::pro::scouts::DC
                            };
                            super::super::dept::club_look(w, t, id, role, crate::world::pro::scouts::LookKind::Film, d);
                        }
                        _ => {
                            super::super::dept::add(w, id, COACH + c as u32, kind, d);
                        }
                    }
                }
                w.scouting.dept.asks.retain(|a| a.0 != id || a.1 != super::super::Kind::Film);
                // Found on another kid's tape (SK34).
                let others: Vec<u32> = s
                    .snaps
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| !s.seen[*k].is_empty())
                    .flat_map(|(_, sn)| sn.others.iter().copied())
                    .collect();
                let gave = super::finds::Watch {
                    caught: &catches,
                    games: seen_games(w, &s).len(),
                    live: s.mode == Mode::Live,
                };
                if let Some(f) = super::finds::pop(w, id, &others, watched, e, &gave) {
                    caught_lines.push(f);
                }
                // The men around him (Cain 2026-12-13): what your eye caught
                // of each, and a look in his file under your name, of
                // another man's tape. A kid who just popped off it has his
                // read from the find.
                let found: Vec<u32> =
                    w.scouting.film.finds.iter().filter(|f| f.on == id && f.date == d).map(|f| f.id).collect();
                let mut near: Vec<Catch> = around_caught(w, &s);
                near.retain(|c| !found.contains(&c.id));
                let mut men: Vec<(u32, bool)> = Vec::new();
                for c in &near {
                    if !men.iter().any(|m| m.0 == c.id) {
                        let foe = s.snaps.iter().flat_map(|sn| sn.around.iter()).any(|m| m.id == c.id && m.foe);
                        men.push((c.id, foe));
                    }
                }
                if let Some(you) = you {
                    for &(man, _) in &men {
                        super::super::dept::file_side(w, man, you, d);
                    }
                }
                around_catches = near;
                let foes = men.iter().filter(|m| m.1).count();
                around_line = match (men.len() - foes, foes) {
                    (0, 0) => None,
                    (mates, foes) => Some(format!(
                        "Around him your eye also caught {}: {mates} of his teammates and {foes} on the other side. Each has a look from this tape in his file.",
                        if men.len() == 1 { "one man".to_string() } else { format!("{} men", men.len()) }
                    )),
                };
            }
        }
        Target::Team(_) => {
            // A hint is yours once you caught the habit on one of its snaps.
            for (key, text, ks) in &s.hints {
                if ks
                    .iter()
                    .any(|&k| s.seen.get(k as usize).is_some_and(|v| v.contains(&CLEAR) || v.contains(&REPLAYED)))
                {
                    found_hints.push(key.clone());
                    caught_lines.push(text.clone());
                }
            }
        }
    }
    // Your calls with your coach in the room earn his respect for your
    // eye (SK48).
    let made = s.picks.iter().filter(|x| x.is_some()).count() as u8;
    let right = s
        .picks
        .iter()
        .zip(&s.snaps)
        .filter(|(p, sn)| p.is_some() && sn.call.as_ref().is_some_and(|c| Some(c.right) == **p))
        .count() as u8;
    if let Some(r) = &s.coach
        && let Some(c) = r.coach
        && made > 0
    {
        let by = (right as f32 - (made - right) as f32 * 0.6) * 0.006;
        w.folk.mine.nudge(crate::world::folk::coach_key(c), by.clamp(-0.03, 0.03));
    }
    // Tags carried forward (SK44): "ask him" to the interview room, "show
    // the staff" to the board meetings.
    if let Target::Player(id) = s.target {
        for (k, m) in s.marks.iter().enumerate() {
            if let Some(m) = *m
                && m >= 2
            {
                w.scouting.film.tags.push(Tag { id, date: d, kind: m, text: s.snaps[k].chart.clone(), used: false });
            }
        }
        let n = w.scouting.film.tags.len();
        if n > 400 {
            w.scouting.film.tags.drain(..n - 400);
        }
    }
    // The coach's answer to the question, from his read.
    let coach_answer = match (&s.target, &s.ask, &s.coach) {
        (Target::Player(id), Some(q), Some(_)) => super::super::place(w, *id).map(|i| {
            let lean = key_normal(0xC0A5 ^ (d.0 as u64), *id as u64) * 4.0;
            let v = over_bar(w, i, q, |a| yours(w, i, a)) + lean;
            if v >= 2.0 {
                0
            } else if v <= -2.0 {
                1
            } else {
                2
            }
        }),
        _ => None,
    };
    let keep_stills = verdict.is_some();
    let mut report = Report {
        target: s.target,
        name: s.name.clone(),
        date: d,
        cut: s.cut,
        mode: s.mode,
        ask: s.ask.clone(),
        verdict,
        settled: None,
        calls: (right, made),
        caught: caught_lines.iter().chain(&around_line).cloned().collect(),
        marks: s
            .marks
            .iter()
            .enumerate()
            .filter_map(|(k, m)| m.map(|m| (k as u8, m, s.snaps[k].chart.clone())))
            .collect(),
        minutes: s.minutes.round() as u16,
        coach: s.coach.as_ref().map(|r| r.name.clone()),
        analyst: s.analyst.as_ref().map(|a| a.0.clone()),
        hints: found_hints,
        snaps: if keep_stills {
            // The snaps that bear on the question first, at most a dozen.
            let qa: Vec<u8> = s.ask.as_ref().map(|q| q.attrs.clone()).unwrap_or_default();
            let mut ks: Vec<usize> = (0..s.snaps.len()).filter(|&k| !s.seen[k].is_empty()).collect();
            ks.sort_by_key(|&k| !s.snaps[k].cues.iter().any(|c| qa.contains(&(c.0.index() as u8))));
            ks.truncate(KEPT_SNAPS);
            ks.sort_unstable();
            ks.iter()
                .map(|&k| {
                    let sn = &s.snaps[k];
                    Kept {
                        sit: sn.sit.clone(),
                        job: sn.job.clone(),
                        result: sn.result.clone(),
                        stills: sn.stills.clone(),
                    }
                })
                .collect()
        } else {
            Vec::new()
        },
        watched: watched as u8,
        numbers: s.numbers.clone(),
        coach_answer,
        tape_key: s.tape_key,
        notes: notes_now,
        moved: Vec::new(),
        fresh: None,
        games: seen_games(w, &s),
        new_games: None,
    };
    // The snaps watched, so the next watch pulls new ones (minor bug 319).
    let keys: Vec<u64> = match s.target {
        Target::Player(_) => {
            (0..s.snaps.len()).filter(|&k| !s.seen[k].is_empty()).map(|k| snap_key(w, &s, &s.snaps[k])).collect()
        }
        Target::Team(_) => Vec::new(),
    };
    // A session an older build left open never measured your read before
    // it: its report says nothing of what narrowed.
    let measured = !s.before.is_empty();
    if let Target::Player(id) = s.target
        && measured
    {
        let old = watched_keys(w, id);
        report.fresh = Some(keys.iter().filter(|k| !old.contains(k)).count().min(255) as u8);
        let before: HashSet<u64> = w
            .scouting
            .film
            .reports
            .iter()
            .filter(|r| r.target == s.target)
            .flat_map(|r| r.games.iter().copied())
            .collect();
        report.new_games = Some(report.games.iter().filter(|g| !before.contains(g)).count().min(255) as u8);
    }
    // The snaps new to you, counted by the role each tested.
    if let Target::Player(id) = s.target
        && let Some(i) = super::super::place(w, id)
    {
        let pos = w.people[i].player.position;
        let old = watched_keys(w, id);
        let mut add = [0u16; super::super::footage::ROLES];
        let mut done: HashSet<u64> = HashSet::new();
        for (k, key) in (0..s.snaps.len()).filter(|&k| !s.seen[k].is_empty()).zip(keys.iter()) {
            if old.contains(key) || !done.insert(*key) {
                continue;
            }
            let m = super::snap_roles(&s.snaps[k].cues, pos);
            for (r, a) in add.iter_mut().enumerate() {
                if m & 1 << r != 0 {
                    *a += 1;
                }
            }
        }
        if add.iter().any(|&a| a > 0) {
            let fr = &mut w.scouting.film;
            let k = match fr.roles.iter().position(|r| r.id == id) {
                Some(k) => k,
                None => {
                    fr.roles.push(super::RoleSnaps { id, ..Default::default() });
                    fr.roles.len() - 1
                }
            };
            for (n, a) in fr.roles[k].n.iter_mut().zip(add) {
                *n = n.saturating_add(a);
            }
        }
    }
    let fr = &mut w.scouting.film;
    if let Target::Player(id) = s.target {
        for k in keys {
            if !fr.watched.iter().rev().take(400).any(|x| x.0 == id && x.1 == k) {
                fr.watched.push((id, k));
            }
        }
        let n = fr.watched.len();
        if n > super::WATCHED_KEPT {
            fr.watched.drain(..n - super::WATCHED_KEPT);
        }
    }
    // The ratings this watch's tape showed your eye.
    let shown: u128 = catches.iter().fold(0, |m, c| m | 1u128 << c.attr);
    super::add_catches(&mut fr.catches, catches);
    super::add_catches(&mut fr.catches, around_catches);
    super::compact(&mut fr.catches, d);
    fr.reports.push(report);
    // Stills only for the newest 60 reports with a verdict.
    let with: Vec<usize> = (0..fr.reports.len()).filter(|&k| !fr.reports[k].snaps.is_empty()).collect();
    if with.len() > 60 {
        for &k in &with[..with.len() - 60] {
            fr.reports[k].snaps.clear();
        }
    }
    // What the tape gave you: each of your own ranges it narrowed, and a
    // first read of each rating it showed you that you had none of, the
    // question's ratings first (with this watch in his file).
    let after = match s.target {
        Target::Player(id) => own_now(w, id),
        Target::Team(_) => Vec::new(),
    };
    let mut moved: Vec<(u8, Option<[u8; 2]>, [u8; 2])> = match s.target {
        Target::Player(_) if !s.before.is_empty() => {
            let rg = |x: Option<(f64, f64)>| x.map(super::super::yours::range).map(|r| [r.0, r.1]);
            (0..crate::attributes::ATTRIBUTE_COUNT)
                .filter_map(|k| {
                    let (b, a) = (rg(s.before.get(k).copied().flatten()), rg(after.get(k).copied().flatten())?);
                    let gave = match b {
                        Some(b) => a[1] - a[0] < b[1] - b[0],
                        None => (shown >> k) & 1 == 1,
                    };
                    gave.then_some((k as u8, b, a))
                })
                .collect()
        }
        _ => Vec::new(),
    };
    let qa: Vec<u8> = s.ask.as_ref().map(|q| q.attrs.clone()).unwrap_or_default();
    moved.sort_by_key(|x| (qa.iter().position(|&a| a == x.0).unwrap_or(usize::MAX), x.1.is_none(), x.0));
    let first = moved.iter().filter(|x| x.1.is_none()).count();
    let m = moved.len() - first;
    // A tape played straight through asks no verdict (minor bug 312): your
    // read's answer to the question goes on the record, so the look-back
    // checks it three years on (proposed, not confirmed). No stills.
    let says = match (&s.ask, s.target) {
        (Some(q), Target::Player(id)) if read_says && verdict.is_none() && !q.attrs.is_empty() => {
            super::super::place(w, id).map(|i| read_answer(w, i, &after, q))
        }
        _ => None,
    };
    let fr = &mut w.scouting.film;
    if let Some(r) = fr.reports.last_mut() {
        r.moved = moved;
        if says.is_some() {
            r.verdict = says;
        }
    }
    // The oldest go past 400, but a verdict waits for its look-back,
    // keeping only what the look-back reads, and doesn't count against
    // the 400 (so the others aren't dropped watch by watch once 400 wait);
    // this watch's report stays.
    let waits = |r: &Report| r.settled.is_none() && matches!(r.verdict, Some(0 | 1)) && r.date.days_to(d) < 1200;
    let newest = fr.reports.len().saturating_sub(1);
    let mut over = fr.reports.iter().filter(|r| !waits(r)).count().saturating_sub(400);
    let mut k = 0;
    fr.reports.retain(|r| {
        let waits = waits(r);
        k += 1;
        if over > 0 && !waits && k - 1 != newest {
            over -= 1;
            return false;
        }
        true
    });
    let old = fr.reports.len().saturating_sub(400);
    for r in &mut fr.reports[..old] {
        r.notes.clear();
        r.caught.clear();
        r.moved.clear();
        r.fresh = None;
        r.marks.clear();
        r.numbers.clear();
    }
    fr.version = fr.version.wrapping_add(1);
    let rec = match says {
        Some(0) => " On the record from your read: yes.",
        Some(1) => " On the record from your read: no.",
        Some(_) => " On the record from your read: not sure.",
        None => "",
    };
    let n = caught_lines.len();
    let narrowed = match (s.target, m, first) {
        (Target::Team(_), ..) => String::new(),
        _ if !measured => String::new(),
        (_, m, 0) => format!(", {m} of your ratings of him narrowed"),
        (_, 0, f) => format!(", {f} of his ratings read for the first time"),
        (_, m, f) => format!(", {m} of your ratings of him narrowed and {f} read for the first time"),
    };
    match s.mode {
        Mode::Quick => format!(
            "Watched quick: {watched} snaps at game speed, your eye caught {n} thing{} the first time through{narrowed}.",
            if n == 1 { "" } else { "s" }
        ),
        // Played straight through: no calls were asked.
        _ if made == 0 => {
            format!(
                "Saved to his file: {watched} snaps, {n} thing{} caught{narrowed}.{rec}",
                if n == 1 { "" } else { "s" }
            )
        }
        _ => format!(
            "Saved to his file: {watched} snaps, {right} of {made} calls right, {n} thing{} caught{narrowed}.{rec}",
            if n == 1 { "" } else { "s" }
        ),
    }
}

/// Your read's answer to a question (minor bug 312, proposed, not
/// confirmed): the mean of your read's centres on its ratings against its
/// bar, yes or no only when it clears the bar by two points and by your
/// read's own spread there; not sure without a read of each.
fn read_answer(w: &World, i: usize, after: &[Option<(f64, f64)>], q: &Question) -> u8 {
    let has = |a: usize| after.get(a).copied().flatten();
    let got: Vec<(f64, f64)> = q.attrs.iter().filter_map(|&a| has(a as usize)).collect();
    if got.is_empty() || got.len() < q.attrs.len() {
        return 2;
    }
    let sd = got.iter().map(|x| x.1).sum::<f64>() / got.len() as f64;
    let (v, edge) = (over_bar(w, i, q, |a| has(a.index()).map_or(0.0, |x| x.0)), sd.max(2.0));
    if v >= edge {
        0
    } else if v <= -edge {
        1
    } else {
        2
    }
}

/// Your own read of each of his attributes now: None for one you have no
/// read of yet, and empty without a seat.
fn own_now(w: &World, id: u32) -> Vec<Option<(f64, f64)>> {
    let Some(staff) = readers::seat_staff(w) else { return Vec::new() };
    let sr = readers::read(w, staff, id);
    let mut v =
        super::super::yours::own_read(w, staff, id, sr.as_ref().map(|x| &x.2)).map(|o| o.attrs).unwrap_or_default();
    v.resize(crate::attributes::ATTRIBUTE_COUNT, None);
    v
}

/// The look kind a player's film goes in his file as: the level of the
/// tape (a college player's high school tape is high school film, minor
/// bug 353).
pub fn film_kind(w: &World, i: usize) -> super::super::Kind {
    use super::super::Kind;
    use crate::world::Stage;
    match tape::source(w, i) {
        Ok(tape::Source::School(_) | tape::Source::OldSchool(..)) => Kind::HsFilm,
        Ok(tape::Source::Program(_)) => Kind::CollegeFilm,
        Ok(tape::Source::Club(_)) => Kind::ProFilm,
        Err(_) => match w.people[i].stage {
            Stage::HighSchool | Stage::PrepSchool => Kind::HsFilm,
            Stage::College | Stage::Declared => Kind::CollegeFilm,
            _ => Kind::ProFilm,
        },
    }
}

/// Which snap this is, the same whenever it is watched: its game's label,
/// the season and the play's number. Never 0 (0 is a look in person).
pub(crate) fn snap_key(w: &World, s: &Session, snap: &Snap) -> u64 {
    key_of(w, &s.games, snap)
}

/// The game a snap is from, for its catches (`Catch::game`, minor bug 338).
fn game_of(w: &World, games: &[Game], snap: &Snap) -> u64 {
    super::game_key(games.get(snap.game as usize).map_or("", |g| g.label.as_str()), w.dates.season)
}

/// The same from a tape's games.
fn key_of(w: &World, games: &[Game], snap: &Snap) -> u64 {
    let label = games.get(snap.game as usize).map_or("", |g| g.label.as_str());
    let h = label.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    (h ^ (w.dates.season as u64) << 48 ^ (snap.n as u64) << 20) | 1
}

/// The snaps of his you have watched before: those kept on the film room's
/// list, and (for watches before the list) the snaps your catches of him
/// were read on.
fn watched_keys(w: &World, id: u32) -> HashSet<u64> {
    let fr = &w.scouting.film;
    let mut out: HashSet<u64> = fr.watched.iter().filter(|x| x.0 == id).map(|x| x.1).collect();
    for c in fr.catches.iter().filter(|c| c.id == id && c.key != 0) {
        out.insert(c.key);
        out.insert(c.key ^ 0x2E5);
    }
    out
}

/// What your eye caught of the men around him on the snaps watched (Cain
/// 2026-12-13): each of his teammates and of the men across from him, on
/// the main ratings his own job on the snap tests (`tape::Around`), with
/// the chance your eye catches the same thing on the man you watch
/// (`resolve`: your eye at the man's own position, how subtle the trait
/// is, a studied snap, how tired you are) times how near your eye he was
/// (`AROUND_SHARE`). A catch reads as one of the man you watch does: the
/// same snap's misread for that man, your eye's lasting misjudgment of
/// him and the game's own look of him, so the same snap on his own tape
/// adds nothing new, and a game's catches are one look of him. No
/// impressions of the result and no analyst's points: those are the man
/// you watch.
pub fn around_caught(w: &World, s: &Session) -> Vec<Catch> {
    let mut catches = Vec::new();
    let Target::Player(on) = s.target else { return catches };
    let d = w.today;
    let t = super::time::tiredness(w);
    let seed = w.options.seed as u64;
    for (k, snap) in s.snaps.iter().enumerate() {
        if s.seen[k].is_empty() {
            continue;
        }
        let sk = snap_key(w, s, snap);
        let gk = game_of(w, &s.games, snap);
        for man in &snap.around {
            if man.id == on {
                continue;
            }
            let Some(j) = super::super::place(w, man.id) else { continue };
            let p = &w.people[j];
            let pos = p.player.position;
            let e = eye(w, pos);
            let share = AROUND_SHARE.get(man.near as usize).copied().unwrap_or(AROUND_SHARE[2]);
            let sd = 3.5 * file::sharp(e) * (1.0 + 0.3 * t);
            let steady = lasting_eye(w, pos);
            let form = super::GAME_SD * file::sharp(e);
            for &a in &man.cues {
                let p_clear = clamp(
                    0.30 + 0.035 * (e - 10.0) - 0.40 * words::subtle(a)
                        + if s.mode == Mode::Full { EYE_STUDIED } else { 0.0 },
                    0.04,
                    0.95,
                ) * (1.0 - 0.5 * t)
                    * share;
                let at = (man.id as u64) ^ (k as u64) << 40 ^ (a.index() as u64) << 52;
                if key_uniform(seed ^ (s.date.0 as u64) << 32 ^ s.salt << 8 ^ 0xA20D, at) >= p_clear {
                    continue;
                }
                let his = man.id as u64 ^ (a.index() as u64) << 50;
                let noise = key_normal(seed ^ 0xCA7C ^ sk, his);
                let lean = super::lean_sd(steady, a);
                let game_look = form * key_normal(seed ^ 0x6A3E ^ gk, his);
                catches.push(Catch {
                    id: man.id,
                    attr: a.index() as u8,
                    v: (yours(w, j, a) + noise * sd + lean * super::eye_lean(w, man.id, a) + game_look) as f32,
                    sd: sd as f32,
                    date: d,
                    by: 0,
                    key: sk,
                    lean: lean as f32,
                    game: gk,
                    form: form as f32,
                });
            }
        }
    }
    catches
}

/// What your eye (and your analyst beside you) caught on the snaps
/// watched: the catches (the lines are the notes, `notes`). Pure, so the film room can
/// show your read narrowing as you watch (SK52).
pub fn caught(w: &World, s: &Session) -> Vec<Catch> {
    let mut catches: Vec<Catch> = Vec::new();
    let Target::Player(id) = s.target else { return catches };
    let Some(i) = super::super::place(w, id) else { return catches };
    let d = w.today;
    let e = eye(w, s.pos);
    let t = super::time::tiredness(w);
    let p = &w.people[i];
    let sd_c = (3.5 * file::sharp(e) * (1.0 + 0.3 * t)) as f32;
    // Your eye's lasting misjudgment (minor bugs 320 and 352): the same in
    // every catch of a trait, so tape narrows toward it, not to the truth.
    let steady = lasting_eye(w, s.pos);
    let floor = |a: Attr| super::lean_sd(steady, a);
    // What one game shows of him is that game (minor bug 338): the same
    // in every catch of it, so a read firms up over games, not snaps.
    let form = super::GAME_SD * file::sharp(e);
    for (k, snap) in s.snaps.iter().enumerate() {
        if s.seen[k].is_empty() {
            continue;
        }
        // The same snap watched again shows the same thing: what your eye
        // read on it is keyed on the snap, not the day.
        let sk = snap_key(w, s, snap);
        let gk = game_of(w, &s.games, snap);
        let game_look =
            |a: Attr| form * key_normal(w.options.seed as u64 ^ 0x6A3E ^ gk, id as u64 ^ (a.index() as u64) << 50);
        for (j, &(a, _)) in snap.cues.iter().enumerate() {
            let v = s.seen[k].get(j).copied().unwrap_or(0);
            if v == CLEAR || v == REPLAYED {
                let noise = key_normal(w.options.seed as u64 ^ 0xCA7C ^ sk, id as u64 ^ (a.index() as u64) << 50);
                let truth = yours(w, i, a);
                catches.push(Catch {
                    id,
                    attr: a.index() as u8,
                    v: (truth + noise * sd_c as f64 + floor(a) * super::eye_lean(w, id, a) + game_look(a)) as f32,
                    sd: sd_c,
                    date: d,
                    by: 0,
                    key: sk,
                    lean: floor(a) as f32,
                    game: gk,
                    form: form as f32,
                });
            }
        }
        // A weak eye mostly sees the result (SK43): one wide,
        // result-leaning impression of his main skill a snap.
        if snap.role != Role::Away
            && let Some(&(a, _)) = snap.cues.first()
        {
            let noise = key_normal(w.options.seed as u64 ^ 0x2E5u64 ^ sk, id as u64);
            let truth = yours(w, i, a);
            catches.push(Catch {
                id,
                attr: a.index() as u8,
                v: (truth + 4.0 * snap.grade as f64 + 6.0 * noise + floor(a) * super::eye_lean(w, id, a) + game_look(a))
                    as f32,
                sd: 8.0,
                date: d,
                by: 0,
                key: sk ^ 0x2E5,
                lean: floor(a) as f32,
                game: gk,
                form: form as f32,
            });
        }
        // The analyst's points count toward your own read too
        // (SK57): a top analyst beside you can take it all the
        // way, for what the tape shows. His numbers on one game are
        // that game too (minor bug 338), his own look at it, so even
        // a top analyst gets there over games, not snaps.
        if let Some((_, r)) = &s.analyst {
            let r = *r as f64;
            let f = super::super::footage::footage(w, i);
            let sd_a = (6.0 * (1.5 - 0.065 * r).max(0.15)) as f32;
            let pa = clamp(0.35 + 0.04 * (r - 10.0), 0.1, 0.95);
            let form_a = super::GAME_SD * file::sharp(r);
            for &(a, _) in snap.cues.iter() {
                if !super::super::footage::numbers_see(&f, a, p.player.position)
                    && !matches!(snap.role, Role::Cover | Role::Target | Role::PassPro | Role::Rusher)
                {
                    continue;
                }
                let u = key_uniform(w.options.seed as u64 ^ 0xA7A1 ^ sk, id as u64 ^ (a.index() as u64) << 50);
                if u < pa {
                    let noise = key_normal(w.options.seed as u64 ^ 0xA7A2 ^ sk, id as u64 ^ (a.index() as u64) << 50);
                    catches.push(Catch {
                        id,
                        attr: a.index() as u8,
                        v: (yours(w, i, a)
                            + noise * sd_a as f64
                            + form_a
                                * key_normal(w.options.seed as u64 ^ 0x6A3F ^ gk, id as u64 ^ (a.index() as u64) << 50))
                            as f32,
                        sd: sd_a,
                        date: d,
                        by: 1,
                        key: sk,
                        lean: 0.0,
                        game: gk,
                        form: form_a as f32,
                    });
                }
            }
        }
    }
    catches
}
