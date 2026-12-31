//! His tape (update 3, lane 9; SK45, SK51, SK52): cut-ups of his own snaps,
//! each drawn as three stills from the match engine's tracking of the snap
//! (the snap, the moment that decides it, the end), like a TV breakdown.
//!
//! The world keeps no tracking of other teams' games, so a player's tape is
//! played on the match engine when you open it: his team as it dresses
//! today against real opponents of his level (his state's schools of his
//! size, his conference, the league), with him in his spot. The seed is his
//! id and the season, so the same tape comes back all week. Your own
//! players' tape is your kept games, played again from their seeds.
//! Nothing here changes the world: it only reads it.

use crate::attributes::Attr;
use crate::calendar::date_text;
use crate::game::pose::{Act, BallMode};
use crate::game::sim::Frame;
use crate::game::stats::{BlockRep, PlayType};
use crate::game::{GamePlayer, GameSetup, GameTeam, PlayRecord, play_game};
use crate::positions::Position;
use crate::same::Same;
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

use super::words;

/// A man on a still: where (0-100 across, 0-100 down the frame), who (0 the
/// other side, 1 his side, 2 him) and a label.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Dot {
    pub x: u8,
    pub y: u8,
    pub k: u8,
    #[serde(default)]
    pub l: String,
}

/// A path on a still (0 his, 1 the man he faced, 2 the ball, 3 a
/// teammate's).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub k: u8,
    pub pts: Vec<(u8, u8)>,
}

/// One still of a snap.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Still {
    pub caption: String,
    pub dots: Vec<Dot>,
    pub lines: Vec<Line>,
    /// A circle on him (the moment).
    pub ring: Option<(u8, u8)>,
    /// The line of scrimmage, down the frame.
    pub los: u8,
    /// The still on a true-scale field (new bugs, Cain 2026-11-04: the old
    /// stills were too rough to read). Stills from before it have only the
    /// dots above.
    #[serde(default)]
    pub board: Option<Board>,
}

/// A path on a true-scale still: what (see `Board::paths`) and its
/// points.
pub type Path = (u8, Vec<(i16, i16)>);

/// A still at true scale. Every spot is in tenths of a yard: `d` down the
/// field from the line of scrimmage (the offense's way), `a` across from the
/// offense's left sideline.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Board {
    /// Everyone on the field: (d, a, side, position); side 0 the other
    /// team, 1 his, 2 him.
    pub men: Vec<(i16, i16, u8, Position)>,
    /// The men the still names: (index into `men`, who, name); who is 1
    /// him, 2 the man he faced, 3 the man with the ball (the carrier, the
    /// target, the man who picked it off), 4 the quarterback.
    pub keys: Vec<(u8, u8, String)>,
    /// Paths: (what, points); what is 0 his, 1 the man he faced, 2 the ball
    /// in the air, 3 the man with the ball, 4 him to the man he faced at
    /// the snap.
    pub paths: Vec<Path>,
    /// The ball.
    pub ball: (i16, i16),
    /// A ring on him (the moment).
    pub ring: Option<(i16, i16)>,
    /// Yards from the line of scrimmage to the first-down line and to the
    /// goal line.
    pub togo: f32,
    pub goal: f32,
    /// Each hash's distance from the middle of the field (the level's).
    pub hash: f32,
    /// The stretch of field the still shows, `d` from and to: the same on a
    /// snap's three stills, so the men move and the field stays put.
    pub win: (i16, i16),
}

/// What his job was on a snap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Role {
    Passer,
    Target,
    Route,
    Carrier,
    PassPro,
    RunBlock,
    Rusher,
    RunStop,
    Cover,
    Zone,
    Kick,
    Coverage,
    Away,
}

/// The tape stops before the moment and asks you to call it (SK48).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub q: String,
    pub opts: Vec<String>,
    pub right: u8,
    /// What happened, for the line after the call.
    pub truth: String,
}

/// The numbers of one snap, for the analyst (SK57).
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Stat {
    pub targets: u8,
    pub catches: u8,
    pub yards: i16,
    pub carries: u8,
    pub att: u8,
    pub comp: u8,
    pub sacks: u8,
    pub pressures: u8,
    pub reps: u8,
    pub wins: u8,
    pub tackles: u8,
    pub missed: u8,
    pub pbu: u8,
    pub ints: u8,
    pub td: u8,
}

/// One of his snaps.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Snap {
    /// Which game of the tape.
    pub game: u8,
    /// The play's number in its game: with the game, which snap this is.
    #[serde(default)]
    pub n: u32,
    /// "Q1 · 3rd & 6".
    pub sit: String,
    pub job: String,
    pub result: String,
    /// The charted line (down, distance, his job, what happened).
    pub chart: String,
    pub stills: Vec<Still>,
    pub role: Role,
    /// How the snap went for him: -1, 0, +1 (the engine's battles).
    pub grade: i8,
    /// What the tape shows of him on it: each attribute the play tests and
    /// his band (0-4) against the level, the main one first.
    pub cues: Vec<(Attr, u8)>,
    pub call: Option<Call>,
    pub after: Option<String>,
    /// A snap that jumps out (SK51): a cheap shot, a limp, a big hit on
    /// coverage.
    pub surprise: Option<String>,
    /// His top speed on the snap, yards a second (SK56).
    pub speed: f32,
    pub third: bool,
    pub red: bool,
    pub pressure: bool,
    pub special: bool,
    pub stat: Stat,
    /// Everyone else on the field (SK34: found on another kid's tape).
    pub others: Vec<u32>,
    /// The men around him on the snap and what the snap shows of each, so
    /// your eye can catch them too, less often than him (`Around`).
    #[serde(default)]
    pub around: Vec<Around>,
}

/// The man he faced on the snap (`Around::near`).
pub const NEAR_FACED: u8 = 0;
/// A man at the ball: the passer, the carrier, the target, the returner
/// or a tackler.
pub const NEAR_BALL: u8 = 1;
/// Anyone else on the field.
pub const NEAR_FIELD: u8 = 2;
/// The ratings of his job a glance can take in: the main ones, the first
/// three of what the snap tests of him (`cues_of`, main first; Claude's,
/// proposed, not confirmed).
pub const AROUND_CUES: usize = 3;

/// One of the men around him on a snap, a teammate or an opponent: who he
/// is, how near your eye he was (`NEAR_*`) and what the snap tests of his
/// own job, the main ones first (`job_on`, at most `AROUND_CUES`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Around {
    pub id: u32,
    pub near: u8,
    /// On the other side of the ball from him.
    pub foe: bool,
    pub cues: Vec<Attr>,
}

/// One game on the tape.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub label: String,
    /// The opponent's strength (its 22 best, rating points).
    pub strength: f32,
}

/// A player's whole tape: his games and his snaps in them.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Tape {
    pub games: Vec<Game>,
    pub snaps: Vec<Snap>,
}

/// The cut-ups (SK45): his snaps only, by situation. No whole-game tape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cut {
    ThirdDowns,
    RedZone,
    Pressure,
    BestOpponent,
    WorstGame,
    /// Your own practice and games (SK27): his last snaps for you.
    Ours,
}

impl Cut {
    pub const ALL: [Cut; 5] = [Cut::ThirdDowns, Cut::RedZone, Cut::Pressure, Cut::BestOpponent, Cut::WorstGame];
    pub fn key(self) -> &'static str {
        match self {
            Cut::ThirdDowns => "third",
            Cut::RedZone => "red",
            Cut::Pressure => "pressure",
            Cut::BestOpponent => "best",
            Cut::WorstGame => "worst",
            Cut::Ours => "ours",
        }
    }
    pub fn from_key(k: &str) -> Option<Cut> {
        Cut::ALL.into_iter().chain([Cut::Ours]).find(|c| c.key() == k)
    }
    /// The cut-up's name for a position ("against press" for a corner).
    pub fn words(self, pos: Position) -> &'static str {
        match self {
            Cut::ThirdDowns => "Third downs",
            Cut::RedZone => "Red zone",
            Cut::Pressure => match pos {
                Position::CB | Position::WR => "Against press and man",
                Position::QB | Position::OT | Position::IOL | Position::RB | Position::TE => "Against the blitz",
                Position::S | Position::LB => "In man coverage",
                Position::EDGE | Position::DT => "Against the pass",
                _ => "Under pressure",
            },
            Cut::BestOpponent => "Against his best opponent",
            Cut::WorstGame => "His worst game",
            Cut::Ours => "With us",
        }
    }
}

// --- Building the games ------------------------------------------------------------------------

fn college_level(w: &World, c: usize) -> crate::player::Level {
    use crate::world::data::Division;
    match w.programs[c].division {
        Division::FBS => crate::player::Level::FBS,
        Division::FCS => crate::player::Level::FCS,
        _ => crate::player::Level::SmallCollege,
    }
}

/// Where a player's film comes from: the team whose games hold his last
/// snaps (minor bug 353). Every college team films its games and staffs
/// trade the film, so a transfer's tape is his last college team's games
/// until he plays for his new one, as a free agent's is his last club's;
/// a college player who hasn't played a college snap (a redshirt, a
/// transfer who sat) is read off the high school tape he was recruited on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// His high school's games (a recruit's games, or his reel).
    School(usize),
    /// A college team's games: this season's once he has played in one,
    /// else those of his last season with snaps.
    Program(usize),
    /// A college player with no college snap: his last high school
    /// season (the school and the year).
    OldSchool(usize, i16),
    /// An NFL club's games: a free agent's last club's.
    Club(usize),
}

/// His team today: his high school, his college team, his NFL club.
fn current(w: &World, i: usize) -> Option<Source> {
    let p = &w.people[i];
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Some(Source::School(p.hs)),
        Stage::College | Stage::Declared => p.college.filter(|&c| c < w.programs.len()).map(Source::Program),
        Stage::Pro => p.pro.as_ref().and_then(|c| c.team).filter(|&t| t < w.nfl.len()).map(Source::Club),
        _ => None,
    }
}

/// His film's source, or why there is no film of him.
pub fn source(w: &World, i: usize) -> Result<Source, String> {
    use crate::world::records::Stat;
    let p = &w.people[i];
    let id = p.player.id;
    // Your own players: your staff films every practice, so there is
    // always tape of him with you, whatever he has played (Cain
    // 2026-11-08, minor bug 353).
    if super::session::is_ours(w, id)
        && let Some(s) = current(w, i)
    {
        return Ok(s);
    }
    let f = super::super::footage::footage(w, i);
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool if f.snaps <= 0.0 && !f.reels => {
            Err("There's no film of him yet: he hasn't played a high school game.".into())
        }
        Stage::HighSchool | Stage::PrepSchool => Ok(Source::School(p.hs)),
        Stage::College | Stage::Declared => {
            // This season's games, once he has been on the field in one
            // (the book takes a season's snaps only when it is over).
            let now = w.college.as_ref().and_then(|cs| cs.snaps.get(&id)).is_some_and(|s| s.0 > 0);
            if let Some(c) = p.college.filter(|_| now) {
                return Ok(Source::Program(c));
            }
            if f.snaps > 0.0 {
                // The team of his last season with snaps: a transfer's old
                // team until he plays for his new one.
                let last = w
                    .stats
                    .career(id)
                    .into_iter()
                    .rev()
                    .find(|r| r.get(Stat::SnapsOff) + r.get(Stat::SnapsDef) + r.get(Stat::SnapsSt) > 0.0)
                    .map(|r| r.program as usize);
                return last
                    .or(p.college)
                    .filter(|&c| c < w.programs.len())
                    .map(Source::Program)
                    .ok_or_else(|| "His team's film isn't to be had just now.".into());
            }
            match p.hs_lines.iter().rev().find(|l| l.games > 0 && (l.school as usize) < w.high_schools.len()) {
                Some(l) => Ok(Source::OldSchool(l.school as usize, l.year)),
                None => Err("He hasn't played a college snap: there's nothing to watch.".into()),
            }
        }
        Stage::Pro => match p.pro.as_ref().and_then(|c| c.team.or(c.teams.last().copied())) {
            // A free agent's tape is his last club's.
            Some(t) if t < w.nfl.len() => Ok(Source::Club(t)),
            _ => Err("He hasn't been with an NFL club: there's no pro tape of him.".into()),
        },
        _ => Err("There's no film of him.".into()),
    }
}

/// From the stands (SK32) it is tonight's game: his team today, whoever
/// he played for before, once he has played a college snap.
fn live_source(w: &World, i: usize) -> Result<Source, String> {
    let p = &w.people[i];
    match source(w, i)? {
        Source::Program(_) => {
            p.college.map(Source::Program).ok_or_else(|| "His team's film isn't to be had just now.".into())
        }
        Source::OldSchool(..) => Err("He hasn't played a college snap: there's nothing to watch.".into()),
        s => Ok(s),
    }
}

/// What the brief says about where his tape comes from, when it isn't his
/// team today: a transfer's old team, or a college player's high school.
pub fn source_words(w: &World, i: usize) -> Option<String> {
    let p = &w.people[i];
    match source(w, i).ok()? {
        Source::Program(c) if p.college != Some(c) => Some(format!("his tape with {}", w.program_name(c))),
        Source::OldSchool(h, year) => {
            Some(format!("his high school tape ({}, {year}): he hasn't played a college snap", w.school_name(h)))
        }
        _ => None,
    }
}

/// His team in the film's source as it dresses today, with him in it and
/// starting at his spot.
fn his_team(w: &World, i: usize, src: Source) -> Option<(GameTeam, crate::player::Level, Kin)> {
    let p = &w.people[i];
    let id = p.player.id;
    let (mut team, level, kin) = match src {
        Source::School(h) | Source::OldSchool(h, _) => {
            let (t, _) = crate::world::hs_year::film_team(w, h)?;
            (t, crate::player::Level::HS, Kin::School(h))
        }
        Source::Program(c) => {
            (crate::world::season::game_team(w, &w.programs[c])?, college_level(w, c), Kin::Program(c))
        }
        Source::Club(t) => (crate::world::pro::games::game_side(w, t)?.team, crate::player::Level::NFL, Kin::Club(t)),
    };
    // He starts on his own tape: the men listed ahead of him at his spot
    // sit (his tape is his snaps).
    let pos = p.player.position;
    if !team.players.iter().any(|g| g.id == id) {
        let exp = (p.player.age as f64 - 14.0).clamp(0.0, 8.0) * 0.5;
        team.players.push(GamePlayer::from_player(&p.player, 0.8, exp));
    }
    let mine = team.players.iter().find(|g| g.id == id).map(|g| g.overall_at(pos)).unwrap_or(0.0);
    team.players.retain(|g| g.id == id || g.position != pos || g.overall_at(pos) < mine);
    Some((team, level, kin))
}

#[derive(Clone, Copy)]
enum Kin {
    School(usize),
    Program(usize),
    Club(usize),
}

/// Three real opponents of his level, each with its name and team.
fn opponents(w: &World, kin: Kin, salt: u64) -> Vec<(String, GameTeam)> {
    let mut picks: Vec<usize> = match kin {
        Kin::School(h) => {
            let me = &w.high_schools[h];
            let state: Vec<usize> = (0..w.high_schools.len())
                .filter(|&o| o != h && w.high_schools[o].state == me.state && !w.high_schools[o].roster.is_empty())
                .collect();
            // Schools within a class of his; a state too small to have
            // three plays across its classes, as real small states do.
            let near: Vec<usize> = state
                .iter()
                .copied()
                .filter(|&o| (w.high_schools[o].classification as i64 - me.classification as i64).abs() <= 1)
                .collect();
            if near.len() >= 3 { near } else { state }
        }
        Kin::Program(c) => {
            let me = &w.programs[c];
            let conf: Vec<usize> =
                (0..w.programs.len()).filter(|&o| o != c && w.programs[o].conference == me.conference).collect();
            if conf.len() >= 3 {
                conf
            } else {
                (0..w.programs.len()).filter(|&o| o != c && w.programs[o].division == me.division).collect()
            }
        }
        Kin::Club(t) => (0..w.nfl.len()).filter(|&o| o != t).collect(),
    };
    // A fixed draw of three, by the season and him.
    picks.sort_by(|a, b| key_uniform(salt, *a as u64).same_cmp(&key_uniform(salt, *b as u64)));
    let mut out = Vec::new();
    for o in picks {
        if out.len() >= 3 {
            break;
        }
        let got = match kin {
            Kin::School(_) => crate::world::hs_year::film_team(w, o).map(|(t, _)| (w.school_name(o).to_string(), t)),
            Kin::Program(_) => {
                crate::world::season::game_team(w, &w.programs[o]).map(|t| (w.program_name(o).to_string(), t))
            }
            Kin::Club(_) => crate::world::pro::games::game_side(w, o).map(|s| (w.nfl[o].name.to_string(), s.team)),
        };
        if let Some(g) = got {
            out.push(g);
        }
    }
    out
}

/// A team's strength: its 22 best at their own spots.
fn strength(t: &GameTeam) -> f32 {
    let mut v: Vec<f64> = t.players.iter().map(|g| g.overall_at(g.position)).collect();
    v.sort_by(|a, b| b.same_cmp(a));
    let n = v.len().clamp(1, 22);
    (v.iter().take(n).sum::<f64>() / n as f64) as f32
}

/// A player's tape: three games on the engine with frames on, his snaps
/// in them. Err when there is no film of him.
pub fn player_tape(w: &World, id: u32) -> Result<Tape, String> {
    tape_of(w, id, None, 0)
}

/// His season's film in sets of three games (minor bug 319): set 0 is
/// the tape as it always was, each later set his next three games.
pub fn player_tape_set(w: &World, id: u32, set: u8) -> Result<Tape, String> {
    tape_of(w, id, None, set)
}

/// How many sets of three games his season's film holds: a high school
/// season's nine, a college or NFL season's twelve.
pub fn sets(w: &World, i: usize) -> u8 {
    match source(w, i) {
        Ok(Source::School(_) | Source::OldSchool(..)) => 3,
        Err(_) if matches!(w.people[i].stage, Stage::HighSchool | Stage::PrepSchool) => 3,
        _ => super::session::TAPE_SETS,
    }
}

/// The weeks of his season's games, set by set: the first three as the
/// tape always had them, then the weeks between.
const NFL_WEEKS: [u8; 12] = [3, 7, 11, 5, 9, 13, 1, 15, 17, 2, 14, 18];
const WEEKS: [u8; 12] = [2, 5, 8, 3, 6, 9, 1, 4, 10, 7, 11, 12];

/// Tonight's game from the stands (SK32): one game on the engine, played
/// for the day you're there, against an opponent of his level.
pub fn live_tape(w: &World, id: u32) -> Result<Tape, String> {
    tape_of(w, id, Some(w.today), 0)
}

fn tape_of(w: &World, id: u32, live: Option<crate::calendar::Date>, set: u8) -> Result<Tape, String> {
    let i = super::super::place(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let src = if live.is_some() { live_source(w, i)? } else { source(w, i)? };
    // Your own player before your first kept game with him: his practice
    // tape, team periods against the looks of teams of his level.
    let practice = live.is_none() && super::session::is_ours(w, id);
    let (team, level, kin) = his_team(w, i, src).ok_or("His team's film isn't to be had just now.")?;
    let season = w.dates.season;
    let salt = match live {
        Some(d) => 0x11FE_0000 ^ (id as u64) << 20 ^ (d.0 as u64) << 40,
        // The set in low bits: the engine draws each man's form for a
        // game from the seed's low 53 bits, so a set kept in the top bits
        // replayed set 0's form in every set.
        None => 0xF11A_0000 ^ (id as u64) << 20 ^ season as u64 ^ (set as u64) << 12,
    };
    let mut opps = opponents(w, kin, salt);
    if live.is_some() {
        opps.truncate(1);
    }
    if opps.is_empty() {
        return Err("His team's film isn't to be had just now.".into());
    }
    let mut tape = Tape::default();
    let week_word = |k: usize| {
        let g = (3 * set as usize + k).min(11);
        match level {
            crate::player::Level::NFL => format!("Wk {}", NFL_WEEKS[g]),
            _ => format!("Wk {}", WEEKS[g]),
        }
    };
    for (k, (name, opp)) in opps.iter().enumerate() {
        let home = k % 2 == 0;
        let (h, a) = if home { (&team, opp) } else { (opp, &team) };
        let mut s = GameSetup::new(h, a, level, salt.wrapping_mul(31).wrapping_add(k as u64));
        s.record = true;
        s.year = season;
        let res = play_game(&s);
        let side = if home { 0 } else { 1 };
        let skill = |a: Attr| crate::world::grade::skills::yours_of(w, p, a);
        let stands = |a: Attr| crate::world::scouting::usual::stands(w, p, a, skill(a));
        let look = Look { hash: s.rules.hash as f32, name: &|id| name_of(w, id), stands: &stands };
        let label = match (live, src) {
            (Some(d), _) => format!("{} {} {}", date_text(d), if home { "vs" } else { "at" }, name),
            (None, _) if practice => format!("Practice {}, {name}'s looks", 3 * set as usize + k + 1),
            // A college player's high school tape says so.
            (None, Source::OldSchool(_, year)) => {
                format!("High school {year}, {} {} {}", week_word(k), if home { "vs" } else { "at" }, name)
            }
            (None, _) => format!("{} {} {}", week_word(k), if home { "vs" } else { "at" }, name),
        };
        tape.games.push(Game { label, strength: strength(opp) });
        collect(&mut tape, k as u8, p, side, [h, a], &res, &look);
    }
    if tape.snaps.is_empty() {
        return Err("He didn't get on the field in the film there is.".into());
    }
    Ok(tape)
}

/// Your own player's tape (SK27): your kept games, played again from
/// their seeds with frames on.
pub fn our_tape(w: &World, id: u32) -> Result<Tape, String> {
    let i = super::super::place(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let mut tape = Tape::default();
    let games: Vec<&crate::world::seat::SeatGame> =
        w.seat_games().iter().rev().filter(|g| !g.replay.is_empty()).take(3).collect();
    for g in &games {
        let Some(rs) = crate::game::ReplaySetup::unpack(&g.replay) else { continue };
        let side = if rs.home.players.iter().any(|x| x.id == id) {
            0
        } else if rs.away.players.iter().any(|x| x.id == id) {
            1
        } else {
            continue;
        };
        let res = rs.play(true);
        let skill = |a: Attr| crate::world::grade::skills::yours_of(w, p, a);
        let stands = |a: Attr| crate::world::scouting::usual::stands(w, p, a, skill(a));
        let look = Look { hash: rs.rules.hash as f32, name: &|id| name_of(w, id), stands: &stands };
        let opp = 1 - side;
        let vs = if side == 0 || w.game_neutral(g) { "vs" } else { "at" };
        let label = format!("{} {vs} {}", date_text(g.date), g.names[opp]);
        let st = strength(if opp == 0 { &rs.home } else { &rs.away });
        let gi = tape.games.len() as u8;
        tape.games.push(Game { label, strength: st });
        collect(&mut tape, gi, p, side, [&rs.home, &rs.away], &res, &look);
    }
    if tape.snaps.is_empty() {
        // Before your first kept game with him, or when he sat them: his
        // practice tape (`tape_of`, labelled "Practice").
        return player_tape(w, id);
    }
    Ok(tape)
}

// --- Reading the snaps --------------------------------------------------------------------

/// What a still needs beyond the snap: the level's hashes, the men's names
/// and how far over the usual man's a skill of the man on film is
/// (`grade::skills::yours`, `usual::stands`).
struct Look<'a> {
    hash: f32,
    name: &'a dyn Fn(u32) -> Option<String>,
    stands: &'a dyn Fn(Attr) -> f64,
}

/// "X. Virgo": a man's name on a still.
fn name_of(w: &World, id: u32) -> Option<String> {
    let i = super::super::place(w, id)?;
    let n = &w.people[i].name;
    Some(match n.split_once(' ') {
        Some((first, last)) if !first.is_empty() => format!("{}. {last}", first.chars().next().unwrap_or(' ')),
        _ => n.clone(),
    })
}

/// Every snap of his in one game.
#[allow(clippy::too_many_arguments)]
fn collect(
    tape: &mut Tape,
    game: u8,
    p: &crate::world::Person,
    side: usize,
    teams: [&GameTeam; 2],
    res: &crate::game::GameResult,
    look: &Look,
) {
    let me = p.player.id;
    let top = |id: u32| -> f32 {
        teams.iter().flat_map(|t| t.players.iter()).find(|g| g.id == id).map_or(0.0, |g| g.top_speed() as f32)
    };
    let pos_of = |id: u32| -> Option<(usize, Position)> {
        for (s, t) in teams.iter().enumerate() {
            if let Some(g) = t.players.iter().find(|g| g.id == id) {
                return Some((s, g.position));
            }
        }
        None
    };
    // His tape is his side of the ball (new bugs, Cain 2026-11-04): a high
    // school corner his coach also plays at back is a corner on his film;
    // his carries are no answer to how he covers. Kicks stay.
    let pos = p.player.position;
    let offense =
        matches!(pos, Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL);
    // His top speed in the engine, yards a second.
    let vmax = teams[side].players.iter().find(|g| g.id == me).map_or(0.0, |g| g.top_speed() as f32);
    for r in &res.stats.plays {
        if r.nullified || matches!(r.kind, PlayType::Kneel | PlayType::Spike | PlayType::NoPlay) {
            continue;
        }
        let kick = matches!(r.kind, PlayType::Punt | PlayType::Kickoff | PlayType::FieldGoal | PlayType::ExtraPoint);
        if !kick && !pos.is_specialist() && (r.offense == side) != offense {
            continue;
        }
        let Some((_, fr)) = res.frames.iter().find(|x| x.0 == r.n) else { continue };
        if fr.len() < 6 {
            continue;
        }
        let Some(mi) = fr[0].players.iter().position(|x| x.0 == me) else { continue };
        let snap = read_snap(r, fr, mi, me, side, &pos_of, p, game, look, vmax, &top);
        tape.snaps.push(snap);
    }
}

#[allow(clippy::too_many_arguments)]
fn read_snap(
    r: &PlayRecord,
    fr: &[Frame],
    mi: usize,
    me: u32,
    side: usize,
    pos_of: &dyn Fn(u32) -> Option<(usize, Position)>,
    p: &crate::world::Person,
    game: u8,
    look: &Look,
    vmax: f32,
    speed_of: &dyn Fn(u32) -> f32,
) -> Snap {
    let off = r.offense == side;
    let pos = p.player.position;
    let job = job_on(r, fr, mi, me, side, pos_of, pos, vmax);
    let (role, m, key, speed) = (job.role, job.m, job.key, job.speed);
    let grade = grade_of(r, me, role);
    let (los_x, dir, goal) = frame_of(r, fr, pos_of);
    let reach = |k: usize| -> f64 {
        let f = &fr[k.min(fr.len() - 1)];
        let mut d = (f.players[mi].1 as f64 - los_x) * dir;
        if let Some(ki) = key {
            d = d.max((f.players[ki].1 as f64 - los_x) * dir);
        }
        if matches!(role, Role::Passer | Role::Target | Role::Cover) {
            d = d.max((f.ball.x - los_x) * dir);
        }
        d
    };
    let far = reach(m).max(reach(fr.len() - 1)).max(0.0);
    let top = (far + 4.0).clamp(26.0, 38.0);
    let los = (2.0 + top * 2.4).round().clamp(10.0, 96.0) as u8;
    let place = |x: f32, y: f32| -> (u8, u8) {
        let down = (x as f64 - los_x) * dir;
        let vy = (los as f64 - down * 2.4).clamp(1.0, 99.0);
        let across = if dir > 0.0 { 1.0 - y as f64 / 53.33 } else { y as f64 / 53.33 };
        ((across * 100.0).clamp(1.0, 99.0).round() as u8, vy.round() as u8)
    };
    let label = |id: u32, idx: usize| -> String {
        if idx == mi {
            return pos.name().to_string();
        }
        if Some(idx) == key {
            return pos_of(id).map_or("X".into(), |x| x.1.name().to_string());
        }
        match pos_of(id) {
            Some((s, Position::QB)) if s == r.offense => "QB".into(),
            _ => String::new(),
        }
    };
    let dots = |k: usize| -> Vec<Dot> {
        let f = &fr[k];
        f.players
            .iter()
            .enumerate()
            .map(|(idx, &(id, x, y))| {
                let (px, py) = place(x, y);
                let kk = if idx == mi {
                    2
                } else if pos_of(id).is_some_and(|q| q.0 == side) {
                    1
                } else {
                    0
                };
                Dot { x: px, y: py, k: kk, l: label(id, idx) }
            })
            .collect()
    };
    let path = |who: usize, a: usize, b: usize, k: u8| -> Line {
        let mut pts = Vec::new();
        let step = ((b.saturating_sub(a)) / 6).max(1);
        let mut j = a;
        while j < b {
            let (x, y) = (fr[j].players[who].1, fr[j].players[who].2);
            pts.push(place(x, y));
            j += step;
        }
        let (x, y) = (fr[b].players[who].1, fr[b].players[who].2);
        pts.push(place(x, y));
        Line { k, pts }
    };
    let release = fr.iter().position(|f| f.ball_mode == BallMode::Air);
    let arrive = release.and_then(|s| fr[s..].iter().position(|f| f.ball_mode != BallMode::Air).map(|k| s + k));
    let ball_line = |a: usize, b: usize| -> Option<Line> {
        let s = release?;
        let e = arrive.unwrap_or(fr.len() - 1).min(b);
        if e <= s.max(a) {
            return None;
        }
        let from = place(fr[s].ball.x as f32, fr[s].ball.y as f32);
        let to = place(fr[e].ball.x as f32, fr[e].ball.y as f32);
        Some(Line { k: 2, pts: vec![from, to] })
    };
    let end = fr.len() - 1;
    let ring_at = |k: usize| Some(place(fr[k].players[mi].1, fr[k].players[mi].2));
    let mut s0 = Still { caption: caption_snap(r, role, off), dots: dots(0), los, ..Default::default() };
    s0.lines = Vec::new();
    let mut s1 =
        Still { caption: caption_moment(r, role, grade), dots: dots(m), los, ring: ring_at(m), ..Default::default() };
    s1.lines.push(path(mi, 0, m, 0));
    if let Some(ki) = key {
        s1.lines.push(path(ki, 0, m, 1));
    }
    if let Some(l) = ball_line(0, m) {
        s1.lines.push(l);
    }
    let mut s2 = Still { caption: caption_end(r, role, me), dots: dots(end), los, ..Default::default() };
    s2.lines.push(path(mi, m, end, 0));
    if let Some(ki) = key {
        s2.lines.push(path(ki, m, end, 1));
    }
    if let Some(l) = ball_line(m, end).or_else(|| ball_line(0, end)) {
        s2.lines.push(l);
    }
    let boards = boards(r, fr, mi, key, m, side, (los_x, dir, goal), pos_of, look);
    for (st, b) in [&mut s0, &mut s1, &mut s2].into_iter().zip(boards) {
        st.board = Some(b);
    }
    let salt = key_uniform(me as u64 ^ 0xAF7E, r.n as u64 ^ (game as u64) << 16);
    let went_well = grade > 0;
    let after = words::after(&p.player, went_well, salt).map(|s| {
        if went_well && words::helps_up(&p.player) && salt > 0.7 {
            "Helps the man he beat up off the turf.".to_string()
        } else {
            s.to_string()
        }
    });
    let surprise = surprise_of(r, me, role, p, salt);
    let special = matches!(r.kind, PlayType::Punt | PlayType::Kickoff | PlayType::FieldGoal | PlayType::ExtraPoint);
    // Each cut-up pulls what its name says (`Cut::words`; new bugs, Cain
    // 2026-11-04): a corner, a receiver, a safety or a backer against man
    // coverage, the line, the backs and the quarterback against the blitz,
    // the rush on passing plays.
    let pass = matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
    let pressure = match pos {
        Position::CB | Position::WR | Position::S | Position::LB => pass && r.coverage_man,
        Position::EDGE | Position::DT => pass,
        Position::QB | Position::OT | Position::IOL | Position::RB | Position::TE => r.blitz,
        _ => r.blitz || r.pressured,
    };
    let others: Vec<u32> = fr[0].players.iter().map(|x| x.0).filter(|&x| x != me).collect();
    // The men around him, each with what the snap tests of his own job:
    // the man he faced, the men at the ball, the rest of the field.
    let at_ball = |id: u32| [r.passer, r.carrier, r.target, r.returner].contains(&Some(id)) || r.tacklers.contains(&id);
    let around: Vec<Around> = (fr[0].players.iter().enumerate())
        .filter(|&(idx, _)| idx != mi)
        .filter_map(|(idx, &(id, _, _))| {
            let (s, at) = pos_of(id)?;
            let near = if Some(idx) == key {
                NEAR_FACED
            } else if at_ball(id) {
                NEAR_BALL
            } else {
                NEAR_FIELD
            };
            let mut cues = job_on(r, fr, idx, id, s, pos_of, at, speed_of(id)).cues;
            cues.truncate(AROUND_CUES);
            (!cues.is_empty()).then_some(Around { id, near, foe: s != side, cues })
        })
        .collect();
    let cues = job.cues.iter().map(|&a| (a, words::band_at((look.stands)(a)) as u8)).collect();
    Snap {
        game,
        n: r.n,
        sit: situation(r),
        job: job_words(r, role, pos, job.man),
        result: result_words(r, role, me),
        chart: String::new(),
        stills: vec![s0, s1, s2],
        role,
        grade,
        cues,
        call: call_of(r, role, me, fr, side, pos_of, &place),
        after,
        surprise,
        speed,
        third: r.down == 3,
        red: r.yardline_100 <= 20.0,
        pressure,
        special,
        stat: stat_of(r, me, role),
        others,
        around,
    }
    .charted()
}

/// The snap's three stills at true scale (the snap, the moment, the end):
/// everyone where the tracking has him, the key men by name, his path and
/// the man he faced, the ball's flight and the man who ends up with it.
#[allow(clippy::too_many_arguments)]
fn boards(
    r: &PlayRecord,
    fr: &[Frame],
    mi: usize,
    key: Option<usize>,
    m: usize,
    side: usize,
    (los_x, dir, goal): (f64, f64, f64),
    pos_of: &dyn Fn(u32) -> Option<(usize, Position)>,
    look: &Look,
) -> [Board; 3] {
    let end = fr.len() - 1;
    let at = |x: f64, y: f64| -> (i16, i16) {
        let d = (x - los_x) * dir;
        let a = if dir > 0.0 { 53.33 - y } else { y };
        ((d * 10.0).round() as i16, (a * 10.0).round() as i16)
    };
    let man_at = |k: usize, who: usize| at(fr[k].players[who].1 as f64, fr[k].players[who].2 as f64);
    let ball_at = |k: usize| at(fr[k].ball.x, fr[k].ball.y);
    let qb = fr[0].players.iter().position(|&(id, _, _)| pos_of(id) == Some((r.offense, Position::QB)));
    // The man with the ball: whoever picked it off, the target of a pass,
    // the carrier of a run.
    let pass = matches!(r.kind, PlayType::Pass);
    let ball_id = r.interceptor.or(if pass { r.target } else { None }).or(r.carrier);
    let bi = ball_id.and_then(|id| fr[0].players.iter().position(|x| x.0 == id));
    let mut keys: Vec<(u8, u8, String)> = Vec::new();
    for (i, who) in [(Some(mi), 1u8), (key, 2), (bi, 3), (qb, 4)] {
        let Some(i) = i else { continue };
        if keys.iter().any(|x| x.0 as usize == i) {
            continue;
        }
        keys.push((i as u8, who, (look.name)(fr[0].players[i].0).unwrap_or_default()));
    }
    let men = |k: usize| -> Vec<(i16, i16, u8, Position)> {
        fr[k]
            .players
            .iter()
            .enumerate()
            .map(|(i, &(id, _, _))| {
                let (s, p) = pos_of(id).unwrap_or((usize::MAX, Position::LB));
                let (d, a) = man_at(k, i);
                (d, a, if i == mi { 2 } else { u8::from(s == side) }, p)
            })
            .collect()
    };
    let track = |who: usize, a: usize, b: usize| -> Vec<(i16, i16)> {
        let step = (b.saturating_sub(a) / 14).max(1);
        let mut pts: Vec<(i16, i16)> = (a..b).step_by(step).map(|j| man_at(j, who)).collect();
        pts.push(man_at(b, who));
        pts
    };
    let release = fr.iter().position(|f| f.ball_mode == BallMode::Air);
    let arrive = release.and_then(|s| fr[s..].iter().position(|f| f.ball_mode != BallMode::Air).map(|k| s + k));
    let flight = |a: usize, b: usize| -> Option<Vec<(i16, i16)>> {
        let s = release?;
        let e = arrive.unwrap_or(end).min(b);
        (e > s.max(a)).then(|| vec![ball_at(s), ball_at(e)])
    };
    // When the man with the ball got it, for his run after.
    let got = bi.filter(|&b| b != mi && Some(b) != key).and_then(|b| fr.iter().position(|f| f.holder as usize == b));
    let mut paths: [Vec<Path>; 3] = Default::default();
    if let Some(ki) = key {
        paths[0].push((4, vec![man_at(0, mi), man_at(0, ki)]));
    }
    for (n, (a, b)) in [(1usize, (0usize, m)), (2, (m, end))] {
        if b > a {
            paths[n].push((0, track(mi, a, b)));
            if let Some(ki) = key {
                paths[n].push((1, track(ki, a, b)));
            }
        }
        if let (Some(bi), Some(g)) = (bi, got)
            && g.max(a) < b
        {
            paths[n].push((3, track(bi, g.max(a), b)));
        }
    }
    if let Some(f) = flight(0, m) {
        paths[1].push((2, f));
    }
    if let Some(f) = flight(m, end).or_else(|| flight(0, end)) {
        paths[2].push((2, f));
    }
    // The stretch of field: everyone and every path on the still, a few
    // yards round them; one stretch for all three unless the play runs
    // more than 60 yards, then each still its own.
    let frames = [0, m, end];
    let reach: Vec<(i16, i16)> = (0..3)
        .map(|n| {
            let ds = (0..fr[frames[n]].players.len())
                .map(|i| man_at(frames[n], i).0)
                .chain(paths[n].iter().flat_map(|p| p.1.iter().map(|q| q.0)))
                .chain([ball_at(frames[n]).0]);
            ds.fold((i16::MAX, i16::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)))
        })
        .collect();
    let all = reach.iter().fold((i16::MAX, i16::MIN), |(lo, hi), x| (lo.min(x.0), hi.max(x.1)));
    let goal = goal as f32;
    let kick = matches!(r.kind, PlayType::Kickoff | PlayType::Punt);
    let fit = |(lo, hi): (i16, i16)| -> (i16, i16) {
        let back = (-(100.0 - goal) * 10.0 - 100.0) as i16;
        let front = (goal * 10.0 + 100.0) as i16;
        ((lo - 30).max(back), (hi + 40).min(front))
    };
    let shared = all.1 - all.0 <= 600;
    std::array::from_fn(|n| Board {
        men: men(frames[n]),
        keys: keys.clone(),
        paths: std::mem::take(&mut paths[n]),
        ball: ball_at(frames[n]),
        ring: (n == 1).then(|| man_at(m, mi)),
        togo: if kick { 0.0 } else { r.togo as f32 },
        goal,
        hash: look.hash,
        win: fit(if shared { all } else { reach[n] }),
    })
}

impl Snap {
    fn charted(mut self) -> Snap {
        self.chart = format!("{}. {}. {}.", self.sit.replace(" · ", ", "), self.job, self.result);
        self
    }
}

/// What his job was on a snap. Who blocked and who took on a block comes
/// from the play's record and from his frames (developer's loop lane DL11):
/// plays kept before 2026-12-25 have only the blocks a man shed or the
/// whistle ended, so a receiver's stalk block the carrier ran past is on
/// his frames alone.
fn role_of(r: &PlayRecord, me: u32, off: bool, pos: Position, held: Held) -> Role {
    let in_blocks_b = r.blocks.iter().chain(&r.help).any(|b| b.0 == me) || held.blocked;
    let in_blocks_d = r.blocks.iter().any(|b| b.1 == me) || held.took;
    match r.kind {
        PlayType::Pass | PlayType::Sack | PlayType::Scramble | PlayType::TwoPoint if off => {
            if r.passer == Some(me) || (r.kind == PlayType::Sack && pos == Position::QB) {
                Role::Passer
            } else if r.target == Some(me) {
                Role::Target
            } else if r.carrier == Some(me) {
                Role::Carrier
            } else if matches!(pos, Position::OT | Position::IOL) {
                Role::PassPro
            } else if in_blocks_b {
                // A man who took on a rusher was in protection, also when he
                // blocked again after the catch. Without one, a receiver's
                // block on a pass play is a block in space on a screen or
                // after the catch, a run block; a back's or a tight end's is
                // pass protection unless the record says otherwise.
                let pass_block = r.block_rep(me, true).is_some();
                let run_block = r.block_rep(me, false).is_some();
                if !pass_block && (run_block || pos == Position::WR) { Role::RunBlock } else { Role::PassPro }
            } else {
                Role::Route
            }
        }
        PlayType::Pass | PlayType::Sack | PlayType::Scramble | PlayType::TwoPoint => {
            // A rusher the target ran by (a screen, a check-down) is still a
            // rusher: the credit as the nearest man is not his job. Who
            // rushed is on the record (`PlayRecord::rushed`); a man a pass
            // block took joined the rush late. A defensive back a receiver
            // blocked on a screen did not rush: he took on a block in the
            // open field, as against a run.
            let k = r.on_field[1].iter().position(|&x| x == me).filter(|&k| k < 16);
            let rushed = k.is_some_and(|k| (r.rushed >> k) & 1 == 1)
                || r.sackers.contains(&me)
                || r.pressures.contains(&me)
                || r.hits.contains(&me)
                || r.rush_wins.iter().any(|x| x.0 == me)
                || r.rush_moves.iter().any(|x| x.0 == me)
                || r.blocks.iter().any(|b| b.1 == me && b.2)
                // Plays kept before `rushed`: the front rushed.
                || (r.rushed == 0 && matches!(pos, Position::EDGE | Position::DT));
            let made_play = r.pbu == Some(me) || r.interceptor == Some(me);
            // A rusher who bats the ball at the line made his play as a
            // rusher.
            if (made_play || r.defender == Some(me)) && !rushed {
                Role::Cover
            } else if rushed {
                Role::Rusher
            } else if in_blocks_d {
                Role::RunStop
            } else {
                Role::Zone
            }
        }
        PlayType::Run if off => {
            if r.carrier == Some(me) {
                Role::Carrier
            } else if in_blocks_b || matches!(pos, Position::OT | Position::IOL | Position::TE) {
                Role::RunBlock
            } else {
                Role::Away
            }
        }
        PlayType::Run => {
            if r.tackled_by().contains(&me)
                || r.missed_tackles.iter().any(|x| x.0 == me)
                || in_blocks_d
                || matches!(pos, Position::EDGE | Position::DT | Position::LB)
            {
                Role::RunStop
            } else {
                Role::Away
            }
        }
        _ => {
            if r.kicker == Some(me) {
                Role::Kick
            } else if r.returner == Some(me) {
                Role::Carrier
            } else if r.tackled_by().contains(&me) || r.missed_tackles.iter().any(|x| x.0 == me) || held.took {
                Role::Coverage
            } else if held.blocked {
                Role::RunBlock
            } else {
                Role::Away
            }
        }
    }
}

/// Whether his frames show him blocking a man or taking on a block.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    blocked: bool,
    took: bool,
}

/// His snap as a blocker, on the pass or the run as his job was; a screen's
/// man may have blocked on the other only.
fn his_block(r: &PlayRecord, me: u32, role: Role) -> Option<BlockRep> {
    let pass = role == Role::PassPro;
    r.block_rep(me, pass).or_else(|| r.block_rep(me, !pass))
}

fn grade_of(r: &PlayRecord, me: u32, role: Role) -> i8 {
    let missed = r.missed_tackles.iter().any(|x| x.0 == me);
    match role {
        Role::Passer => {
            if r.interception || r.kind == PlayType::Sack {
                -1
            } else if r.complete && (r.first_down || r.touchdown) {
                1
            } else if r.complete {
                0
            } else {
                -1
            }
        }
        Role::Target => {
            if r.drop {
                -1
            } else if r.complete {
                1
            } else {
                0
            }
        }
        // A fair catch is a catch and a call, neither good nor bad.
        Role::Carrier if r.fair_catch => 0,
        Role::Carrier => {
            if r.fumble_lost {
                -1
            } else if r.yards >= 5.0 || r.touchdown || r.missed_tackles.iter().any(|x| x.1 == me) {
                1
            } else if r.yards <= 1.0 {
                -1
            } else {
                0
            }
        }
        Role::PassPro | Role::RunBlock => match his_block(r, me, role) {
            Some(b) if b.held => 1,
            Some(_) => -1,
            None => 0,
        },
        Role::Rusher => {
            if r.sackers.contains(&me) || r.pressures.contains(&me) || r.rush_wins.iter().any(|x| x.0 == me) {
                1
            } else {
                0
            }
        }
        Role::RunStop | Role::Coverage => {
            if missed {
                -1
            } else if r.tackled_by().contains(&me) && r.yards <= 3.0 {
                1
            } else {
                0
            }
        }
        Role::Cover => {
            if r.pbu == Some(me) || r.interceptor == Some(me) {
                1
            } else if r.complete {
                -1
            } else {
                0
            }
        }
        Role::Zone | Role::Route | Role::Away => {
            if missed {
                -1
            } else {
                0
            }
        }
        Role::Kick => {
            if r.kick_good || r.inside20 {
                1
            } else if matches!(r.kind, PlayType::FieldGoal | PlayType::ExtraPoint) {
                -1
            } else {
                0
            }
        }
    }
}

/// The frame that decides the snap.
/// His job on a snap as the tape reads it: the job, the moment that
/// decides it, the man he faced, his top speed and the ratings the snap
/// shows of him (`cues_of`).
pub(crate) struct Job {
    pub role: Role,
    pub m: usize,
    pub key: Option<usize>,
    pub speed: f32,
    pub cues: Vec<Attr>,
    /// He had a man in man coverage at the snap (`man_on`).
    pub man: bool,
}

/// His job on a snap (`Job`), from the play's record and its tracking; `mi`
/// is his place in the frames and `vmax` his top speed in the engine.
#[allow(clippy::too_many_arguments)]
pub(crate) fn job_on(
    r: &PlayRecord,
    fr: &[Frame],
    mi: usize,
    me: u32,
    side: usize,
    pos_of: &dyn Fn(u32) -> Option<(usize, Position)>,
    pos: Position,
    vmax: f32,
) -> Job {
    let held = Held {
        blocked: fr.iter().any(|f| f.poses.get(mi).is_some_and(|p| p.act == Act::Block)),
        took: fr.iter().any(|f| f.poses.get(mi).is_some_and(|p| p.act == Act::Engaged)),
    };
    let role = role_of(r, me, r.offense == side, pos, held);
    let m = moment(fr, role);
    // The man he faced: whom he blocked or was blocked by at the moment,
    // the man he covered or who covered him, else the nearest of theirs.
    let key = facing(r, fr, mi, m, me, role, side, pos_of);
    // His top speed on the snap.
    let mut speed = 0.0f32;
    for w2 in fr.windows(2) {
        let (a, b) = (&w2[0].players[mi], &w2[1].players[mi]);
        let dt = (w2[1].t - w2[0].t).max(0.05) as f32;
        let v = ((b.1 - a.1).same_powi(2) + (b.2 - a.2).same_powi(2)).sqrt() / dt;
        if v < 13.0 {
            speed = speed.max(v);
        }
    }
    // Moving when the ball left his hand: a throw on the run.
    let release = fr.iter().position(|f| f.ball_mode == BallMode::Air);
    let moving = role == Role::Passer
        && release.filter(|&k| k > 0).is_some_and(|k| {
            let (a, b) = (&fr[k - 1].players[mi], &fr[k].players[mi]);
            let dt = (fr[k].t - fr[k - 1].t).max(0.05) as f32;
            ((b.1 - a.1).same_powi(2) + (b.2 - a.2).same_powi(2)).sqrt() / dt > 3.0
        });
    // Flat out: within a tenth of his top speed, where his speed shows.
    let flat_out = vmax > 0.0 && speed >= 0.9 * vmax;
    // His block on a man at the second level (a linebacker or a defensive
    // back), or on any cover man on a return, who comes at him in the open
    // field whatever he plays: getting hands on a man in space, its own
    // skill in the engine (`game::sim`, `lands_block`). A return's blocks
    // used to count only on a linebacker or a back, and since cover men
    // work off blocks in space (the kickoff field position lane) the
    // blocker lands his again and again.
    let in_space = role == Role::RunBlock
        && (matches!(r.kind, PlayType::Kickoff | PlayType::Punt)
            || key
                .and_then(|ki| fr[0].players.get(ki))
                .and_then(|x| pos_of(x.0))
                .is_some_and(|x| matches!(x.1, Position::LB | Position::CB | Position::S)));
    let (los, _, _) = frame_of(r, fr, pos_of);
    let depth = fr[0].players.get(mi).map_or(0.0, |x| (x.1 as f64 - los).abs() as f32);
    let at_line = depth < 2.0;
    // Two of theirs on him at once: the engine's double team, on the play's
    // record (`PlayRecord::doubled`), where it reads his anchor. Two
    // blockers within reach of him in the frames was a guess the engine's
    // blocks don't always make.
    let doubled = r.doubled.contains(&me);
    // The gunners and the jammers on them: the punt team's two split men
    // and the return team's two men on them, whose release and press the
    // engine reads on every punt it doesn't block (`kicking::punt`, the
    // release and the cover gap: `kick_on[1..=2]` and `ret_on[1..=2]`, the
    // record's `on_field` order on a punt). Two of theirs nearest the catch
    // in the frames was a guess that took any man near a gunner for a
    // jammer.
    let paired = r.kind == PlayType::Punt
        && !r.blocked
        && r.returner != Some(me)
        && r.on_field[usize::from(r.offense != side)].iter().skip(1).take(2).any(|&x| x == me);
    let behind = match release {
        Some(k) if role == Role::Passer => fr[k].players.get(mi).map_or(0.0, |x| (x.1 as f64 - los).abs() as f32),
        _ => 0.0,
    };
    // The ball carrier after the snap (a back, a receiver after the catch,
    // a returner, the quarterback on his own run) and his way along the
    // field, from his first and last frames with the ball.
    let runner = |id: u32| r.carrier == Some(id) || r.returner == Some(id) || (r.complete && r.target == Some(id));
    let held_by: Vec<(usize, usize)> = fr
        .iter()
        .enumerate()
        .filter_map(|(k, f)| {
            Some(f.holder as usize)
                // Only the other side's carrier: a man on a return team
                // doesn't chase his own returner.
                .filter(|&h| {
                    h < f.players.len()
                        && h != mi
                        && runner(f.players[h].0)
                        && pos_of(f.players[h].0).is_some_and(|o| o.0 != side)
                })
                .map(|h| (k, h))
        })
        .collect();
    let trailing = match (held_by.first(), held_by.last()) {
        (Some(&(k0, h0)), Some(&(k1, h1))) if k1 > k0 => {
            let way = (fr[k1].players[h1].1 - fr[k0].players[h0].1).same_signum();
            held_by.iter().any(|&(k, h)| {
                let (c, me) = (fr[k].players[h], fr[k].players[mi]);
                let past = (c.1 - me.1) * way;
                let dist = ((c.1 - me.1).same_powi(2) + (c.2 - me.2).same_powi(2)).sqrt();
                let on_block = fr[k].poses.get(mi).is_some_and(|p| p.act == Act::Engaged);
                (past > 4.0 && dist > 8.0) || (on_block && past > 1.5)
            })
        }
        _ => false,
    };
    let ctx = Ctx {
        moving,
        flat_out,
        in_space,
        engaged: held.blocked || held.took,
        at_line,
        trailing,
        depth,
        doubled,
        behind,
        paired,
    };
    let cues = cues_of(me, pos, role, r, ctx);
    Job { role, m, key, speed, cues, man: man_on(me, pos, r, ctx) }
}

fn moment(fr: &[Frame], role: Role) -> usize {
    let n = fr.len();
    let release = fr.iter().position(|f| f.ball_mode == BallMode::Air);
    let arrive = release.and_then(|s| fr[s..].iter().position(|f| f.ball_mode != BallMode::Air).map(|k| s + k));
    let contact = fr.iter().position(|f| f.poses.iter().any(|p| matches!(p.act, Act::Tackle | Act::Wrapped)));
    let at_t = |t: f64| fr.iter().position(|f| f.t >= t).unwrap_or(n / 2);
    let k = match role {
        Role::Passer => release.or(contact).unwrap_or(n / 2),
        Role::Target | Role::Cover | Role::Zone | Role::Route => arrive.or(release).or(contact).unwrap_or(n / 2),
        Role::PassPro | Role::Rusher => release.unwrap_or(n).min(at_t(2.4)).min(contact.unwrap_or(n)),
        Role::Kick => arrive.unwrap_or(n * 2 / 5),
        _ => contact.unwrap_or(n * 11 / 20),
    };
    k.clamp(2.min(n - 1), n.saturating_sub(2).max(1))
}

/// Which way the offense goes (+1 toward x = 100).
/// Where a snap's line of scrimmage is along its frames, which way the
/// offense goes, and how far it is from the line to the goal it attacks.
/// The engine draws a snap from the offense's own goal line, the offense
/// going up the field, and a kick return from the return team's, from the
/// catch. The ball's first spot is no guide: in the shotgun the quarterback
/// already has it five yards back (new bugs, Cain 2026-11-04: half the
/// stills were drawn upside down, the line at the quarterback).
fn frame_of(r: &PlayRecord, fr: &[Frame], pos_of: &dyn Fn(u32) -> Option<(usize, Position)>) -> (f64, f64, f64) {
    // The offense lines up behind the defense, the kicking team behind
    // the return team.
    let f = &fr[0];
    let (mut o, mut no, mut d, mut nd) = (0.0, 0.0, 0.0, 0.0);
    for &(id, x, _) in &f.players {
        match pos_of(id) {
            Some((s, _)) if s == r.offense => (o, no) = (o + x as f64, no + 1.0),
            Some(_) => (d, nd) = (d + x as f64, nd + 1.0),
            None => {}
        }
    }
    let dir = if no == 0.0 || nd == 0.0 || o / no <= d / nd { 1.0 } else { -1.0 };
    if matches!(r.kind, PlayType::Kickoff | PlayType::Punt) {
        // From the catch back to where it was kicked from.
        let los = (f.ball.x - dir * r.kick_distance).clamp(0.0, 100.0);
        return (los, dir, if dir < 0.0 { los } else { 100.0 - los });
    }
    let los = if dir > 0.0 { 100.0 - r.yardline_100 } else { r.yardline_100 };
    (los, dir, r.yardline_100)
}

#[allow(clippy::too_many_arguments)]
fn facing(
    r: &PlayRecord,
    fr: &[Frame],
    mi: usize,
    m: usize,
    me: u32,
    role: Role,
    side: usize,
    pos_of: &dyn Fn(u32) -> Option<(usize, Position)>,
) -> Option<usize> {
    let f = &fr[m];
    let idx = |id: u32| f.players.iter().position(|x| x.0 == id);
    let with = f.poses.get(mi).map(|p| p.with).filter(|&w| (w as usize) < f.players.len());
    let by_role = match role {
        Role::Cover => r.target.and_then(idx),
        Role::Target => r.defender.and_then(idx),
        Role::Carrier => r.tacklers.first().copied().and_then(idx),
        Role::PassPro | Role::RunBlock => r.blocks.iter().chain(&r.help).find(|b| b.0 == me).and_then(|b| idx(b.1)),
        Role::Rusher | Role::RunStop => r.blocks.iter().find(|b| b.1 == me).and_then(|b| idx(b.0)),
        _ => None,
    };
    by_role.or(with.map(|w| w as usize)).or_else(|| {
        let (mx, my) = (f.players[mi].1, f.players[mi].2);
        f.players
            .iter()
            .enumerate()
            .filter(|(_, x)| pos_of(x.0).is_some_and(|q| q.0 != side))
            .min_by(|a, b| {
                let da = (a.1.1 - mx).same_powi(2) + (a.1.2 - my).same_powi(2);
                let db = (b.1.1 - mx).same_powi(2) + (b.1.2 - my).same_powi(2);
                da.same_cmp(&db)
            })
            .map(|x| x.0)
    })
}

fn ordinal(d: u8) -> &'static str {
    match d {
        1 => "1st",
        2 => "2nd",
        3 => "3rd",
        _ => "4th",
    }
}

fn situation(r: &PlayRecord) -> String {
    let q = if r.quarter > 4 { "OT".to_string() } else { format!("Q{}", r.quarter) };
    match r.kind {
        PlayType::Punt => format!("{q} · {} & {:.0}, punt", ordinal(r.down), r.togo.max(1.0)),
        PlayType::Kickoff => format!("{q} · kickoff"),
        PlayType::FieldGoal => format!("{q} · field goal from {:.0}", r.yardline_100 + 17.0),
        PlayType::ExtraPoint | PlayType::TwoPoint => format!("{q} · try"),
        _ => {
            let togo = if r.yardline_100 <= r.togo { "goal".to_string() } else { format!("{:.0}", r.togo.max(1.0)) };
            let clock = if (r.quarter == 2 || r.quarter == 4) && r.clock <= 120.0 {
                format!(", {}:{:02} left", (r.clock as i32) / 60, (r.clock as i32) % 60)
            } else {
                String::new()
            };
            format!("{q} · {} & {togo}{clock}", ordinal(r.down))
        }
    }
}

fn job_words(r: &PlayRecord, role: Role, pos: Position, man: bool) -> String {
    match role {
        Role::Passer => {
            if r.play_action {
                "Play-action, read the coverage".into()
            } else {
                "Drop back, read the coverage".into()
            }
        }
        Role::Target => {
            let route = r.route;
            if route.is_empty() { "Thrown to".into() } else { format!("Route: {route}, thrown to") }
        }
        Role::Route => {
            let route = r.route;
            if route.is_empty() { "Run his route".into() } else { "Run his route, ball elsewhere".into() }
        }
        Role::Carrier => match r.kind {
            PlayType::Punt | PlayType::Kickoff => "Return the kick".into(),
            PlayType::Pass | PlayType::Scramble => "Run after the catch".into(),
            _ => "Carry".into(),
        },
        Role::PassPro => {
            if pos == Position::RB {
                "Stay in and protect".into()
            } else {
                "Pass protection".into()
            }
        }
        Role::RunBlock => "Run block".into(),
        Role::Rusher => {
            if pos == Position::LB || pos == Position::S || pos == Position::CB {
                "Blitz".into()
            } else {
                "Rush the passer".into()
            }
        }
        Role::RunStop => "Play the run".into(),
        Role::Cover => {
            if man {
                if pos == Position::CB { "Press, man on the receiver".into() } else { "Man coverage".into() }
            } else {
                "Zone, the ball comes his way".into()
            }
        }
        Role::Zone => {
            if man {
                "Man coverage, ball elsewhere".into()
            } else {
                "Zone, ball elsewhere".into()
            }
        }
        Role::Kick => match r.kind {
            PlayType::Punt => "Punt".into(),
            PlayType::Kickoff => "Kickoff".into(),
            _ => "The kick".into(),
        },
        Role::Coverage => "Kick coverage".into(),
        Role::Away => {
            if matches!(r.kind, PlayType::Run) {
                "Backside, ball away".into()
            } else {
                "His job, ball elsewhere".into()
            }
        }
    }
}

fn result_words(r: &PlayRecord, role: Role, me: u32) -> String {
    let y = r.yards.round() as i32;
    let yards = |n: i32| if n == 1 { "1 yard".to_string() } else { format!("{n} yards") };
    if r.touchdown && !r.defense_td {
        return match role {
            Role::Cover | Role::Zone | Role::RunStop | Role::Rusher => "Touchdown against".into(),
            _ => format!("Touchdown, {}", yards(y)),
        };
    }
    if r.interception {
        return if r.interceptor == Some(me) { "Intercepted it".into() } else { "Intercepted".into() };
    }
    match r.kind {
        PlayType::Sack => {
            if r.sackers.contains(&me) {
                "His sack".into()
            } else {
                format!("Sack, loss of {}", (-y).max(0))
            }
        }
        PlayType::Pass => {
            if r.complete {
                format!("Caught, {}", yards(y))
            } else if r.pbu == Some(me) {
                "Broken up".into()
            } else if r.drop {
                "Dropped".into()
            } else if r.throw_away {
                "Thrown away".into()
            } else {
                "Incomplete".into()
            }
        }
        PlayType::Run | PlayType::Scramble => {
            if r.fumble_lost {
                "Fumble, lost".into()
            } else if r.tackled_by().contains(&me) {
                format!("His tackle, gain of {y}")
            } else if y < 0 {
                format!("Loss of {}", -y)
            } else {
                format!("Gain of {y}")
            }
        }
        PlayType::Punt => {
            if r.tackled_by().contains(&me) {
                format!("His tackle, {} return", r.return_yards.round() as i32)
            } else if r.fair_catch {
                format!("{:.0}-yard punt, fair catch", r.kick_distance)
            } else {
                format!("{:.0}-yard punt", r.kick_distance)
            }
        }
        PlayType::Kickoff => {
            if r.touchback {
                "Touchback".into()
            } else if r.fair_catch {
                "Fair catch".into()
            } else if r.tackled_by().contains(&me) {
                format!("His tackle at the {}", (100.0 - r.yardline_100).round() as i32)
            } else {
                format!("{}-yard return", r.return_yards.round() as i32)
            }
        }
        PlayType::FieldGoal | PlayType::ExtraPoint => {
            if r.kick_good {
                "Good".into()
            } else if r.blocked {
                "Blocked".into()
            } else {
                "No good".into()
            }
        }
        _ => format!("Gain of {y}"),
    }
}

fn caption_snap(r: &PlayRecord, role: Role, off: bool) -> String {
    let look = if off { r.personnel.clone() } else { format!("{} in the box", r.box_count) };
    match role {
        Role::Cover | Role::Zone => {
            format!("{}{}.", if r.coverage_man { "Man" } else { "Zone" }, if r.blitz { ", a blitz on" } else { "" })
        }
        Role::Rusher | Role::RunStop => format!("{look}{}.", if r.blitz { ", pressure called" } else { "" }),
        Role::Kick | Role::Coverage => "Special teams.".into(),
        _ => format!("{} personnel{}.", look, if r.play_action { ", play-action" } else { "" }),
    }
}

fn caption_moment(r: &PlayRecord, role: Role, grade: i8) -> String {
    let good = grade > 0;
    let bad = grade < 0;
    match role {
        Role::Passer => {
            if r.kind == PlayType::Sack {
                "The pocket closes before he can let it go.".into()
            } else if r.pressured {
                "Pressure in his face as he lets it go.".into()
            } else {
                "The ball comes out.".into()
            }
        }
        Role::Target | Role::Cover => {
            if good {
                "At the catch point, he wins it.".into()
            } else if bad {
                "At the catch point, he loses it.".into()
            } else {
                "The ball arrives.".into()
            }
        }
        Role::PassPro | Role::RunBlock => {
            if bad {
                "His man gets the edge on him.".into()
            } else {
                "Engaged, and holding.".into()
            }
        }
        Role::Rusher => {
            if good {
                "He's through the line.".into()
            } else {
                "Still engaged as the ball comes out.".into()
            }
        }
        Role::Carrier if r.fair_catch => "He waves for the fair catch and takes the ball.".into(),
        Role::Carrier => {
            if good {
                "First contact, and he keeps going.".into()
            } else {
                "First contact.".into()
            }
        }
        Role::RunStop | Role::Coverage => {
            if good {
                "He fits the gap and meets the runner.".into()
            } else if bad {
                "He gets there and misses.".into()
            } else {
                "The ball carrier reaches his area.".into()
            }
        }
        Role::Kick => "The kick is away.".into(),
        _ => "The play goes the other way.".into(),
    }
}

fn caption_end(r: &PlayRecord, role: Role, me: u32) -> String {
    format!("{}.", result_words(r, role, me))
}

/// What the snap's frames say about him beyond his job (`cues_of`).
#[derive(Clone, Copy, Debug, Default)]
struct Ctx {
    /// A passer moving when the ball left his hand.
    moving: bool,
    /// Within a tenth of his top speed at some point.
    flat_out: bool,
    /// His block on a linebacker or a defensive back.
    in_space: bool,
    /// He blocked a man or took on a block.
    engaged: bool,
    /// Lined up within two yards of the line (a corner's press).
    at_line: bool,
    /// The ball carrier got past him: by 4 yards with 8 between them, or
    /// by a yard and a half while he was on a block (`game::sim`, where he
    /// chases him from behind; his effort there is on the record,
    /// `PlayRecord::motor`).
    trailing: bool,
    /// Yards off the line at the snap.
    depth: f32,
    /// Two blockers on him at once (`game::sim`, `anchor`).
    doubled: bool,
    /// How far behind the line the passer let the ball go: the engine
    /// places a throw by its length from him (`scrimmage::throw`).
    behind: f32,
    /// On a punt, a man on one of theirs when the ball comes down: a
    /// gunner and the jammer on him (`kicking::punt`).
    paired: bool,
}

/// What the tape shows of him on a snap, by his job (SK43): every skill the
/// play tests, the main one first (minor bug 317: a snap showed three at
/// most, so 15 of the film questions' own ratings were on no snap at all).
/// Whether your eye catches each is the session's part.
///
/// Each list is the ratings the match engine reads for that job and that
/// change the play when they move (developer's loop lane DL11, measured with
/// `tape_check` and held by `tests::tape_cues`): a block reads his
/// technique, his lower body, hands, balance and strength and his feet; a
/// rush his moves and his get-off and read of the snap; a catch his
/// tracking of the ball. Layers over every man's every snap stay off it,
/// each for its reason (`cue_check::LAYERS`): his speed shows only when he
/// runs flat out, and his nerve under stress, his focus through the noise,
/// whether he follows his coach's word, his fight, his edge on contact and
/// the bodies around him touch every snap without being what it is about.
/// A rating the job doesn't read is not on it: a lineman's effort.
fn cues_of(me: u32, pos: Position, role: Role, r: &PlayRecord, c: Ctx) -> Vec<Attr> {
    use Attr::*;
    let kick_play = matches!(r.kind, PlayType::Punt | PlayType::Kickoff | PlayType::FieldGoal | PlayType::ExtraPoint);
    let offense =
        matches!(pos, Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL);
    // He snapped the kick, whatever he is listed at (`PlayRecord::snapper`):
    // where nobody is listed as a long snapper, as at most high schools, a
    // lineman does it, and his snap decides the kick as much.
    let snapped = r.snapper == Some(me);
    // In on the tackle, a miss, or in the fight on the carrier whoever
    // finished it (`PlayRecord::fought`): the fight reads his Tackling and
    // Lower Body Strength (`game::sim`, `fight_tick`).
    let tackle_try =
        r.tackled_by().contains(&me) || r.missed_tackles.iter().any(|x| x.0 == me) || r.fought.contains(&me);
    // He broke down or squared up in front of the man he took for the ball
    // carrier (`PlayRecord::broke_down`): the engine reads his tackling in
    // his feet there (`game::sim`, `pursue_cap`: half Agility, then Tackling
    // and Pursuit), so it shows whether or not he got a hand on him.
    let broke = r.broke_down.contains(&me);
    // The play read his Motor (`PlayRecord::motor`, `game::sim`'s `motor`):
    // his counter on a stalled rush, getting off his block with the runner
    // past him, keeping after the runner from out of the play, or a
    // receiver's, a tight end's or a back's work when the ball isn't his. Where the
    // carrier got past him the engine reads it only on some of those snaps,
    // so the record, not the frames, says when it shows.
    let motor = r.motor.contains(&me);
    // Beaten on a block (`PlayRecord::beaten`): the engine weighed his
    // Discipline then, whether he grabs or lets the man go (`game::sim`,
    // `update_blocks`). The block's own row can't say it: it reads lost
    // when it ended while he was only losing it, as most do when the ball
    // leaves.
    let beaten = r.beaten.contains(&me);
    // Every block, run or pass, either side of it: the fit and the fight
    // read his lower body, hands, balance and strength (`game::sim`,
    // `block_base`, `shed_power`), and his feet getting there and staying on
    // the man.
    let body = [LowerBody, HandUse, Balance, Strength, Agility, Acceleration];
    let mut list: Vec<Attr> = match role {
        // Down before he could throw: how he felt it, what he tried.
        Role::Passer if r.kind == PlayType::Sack => {
            vec![PocketPresence, Composure, Decisions, Agility, Acceleration, Traffic, EyeManipulation]
        }
        // He took off: when he left, and what his legs did with it.
        Role::Passer if r.kind == PlayType::Scramble => {
            vec![PocketPresence, Decisions, Speed, Elusiveness, Agility, Acceleration, BallSecurity, Traffic, LowerBody]
        }
        Role::Passer if r.throw_away => {
            let mut v = vec![Decisions, PocketPresence, Agility, Acceleration, Traffic];
            if c.moving {
                v.push(ThrowOnMove);
            }
            v
        }
        Role::Passer => {
            let mut v = Vec::new();
            // How soon he feels the rush decides when he moves for it
            // (`scrimmage::pocket_move`), before a man is near enough to
            // count as pressure too.
            if r.pressured || r.felt_rush {
                v.push(PocketPresence);
            }
            if r.pressured {
                v.push(Composure);
            }
            if c.moving {
                v.extend([ThrowOnMove, Agility]);
            }
            v.extend([Decisions]);
            // His placement on the throw he made, blended by its length
            // from where he let it go as the engine blends it
            // (`scrimmage::pass_accuracy`): short to 5 yards, medium from
            // 15, deep from 25.
            let air = r.air_yards + c.behind as f64;
            if air < 15.0 {
                v.push(ShortAccuracy);
            }
            if air > 5.0 && air < 25.0 {
                v.push(MediumAccuracy);
            }
            if air > 15.0 {
                v.push(DeepAccuracy);
            }
            // The ball's speed into the window and its flight on every throw
            // (`window`, `catch_point`), his eyes moving the deep man on every
            // dropback, his drop and his feet in the pocket, the bodies
            // around him.
            v.extend([
                Agility,
                Acceleration,
                Anticipation,
                PlayRecognition,
                Footwork,
                QuickRelease,
                ArmStrength,
                Touch,
                EyeManipulation,
                Traffic,
            ]);
            if r.play_action {
                v.push(BallHandling);
            }
            // He stood in and took the hit.
            if r.pressured && !r.hits.is_empty() {
                v.push(Toughness);
            }
            v
        }
        Role::Target => {
            let mut v = if r.separation < 1.0 {
                vec![Catching, RouteRunning, BodyControl]
            } else if r.air_yards >= 20.0 {
                vec![BallTracking, Speed, RouteRunning, Acceleration, Catching]
            } else {
                vec![RouteRunning, Catching, Agility]
            };
            // The ball he fought a defender for (`scrimmage`, the catch), not
            // every throw at a covered man: one that sailed past him shows
            // no contest.
            if r.contested {
                v.insert(0, ContestedCatch);
            }
            // Finding the ball in the air (`ball_react`) on every throw, his
            // route's cuts and burst, his read of the coverage, the bodies he
            // works through.
            v.extend([BallTracking, Agility, Acceleration, FootballIq, Traffic, Concentration]);
            if pos != Position::RB {
                v.push(Release);
            }
            if motor {
                v.push(Motor);
            }
            if r.complete {
                v.extend([Elusiveness, BallCarrierVision, LowerBody, Balance]);
            }
            // A ball outside his frame: his jump and his body control say how
            // far he had to go for it and whether he kept his feet
            // (`scrimmage::after_reaching`).
            if r.reached {
                v.extend([BodyControl, Jumping]);
            }
            // His fight for the ball he won in a crowd: the engine reads his
            // Competitiveness only once he has it and is in a tackler's
            // arms (`fight_tick`), not at the contest itself, so the tape
            // shows it there. On every contested target it was shown where
            // it was read about half the time (realism audit item 16).
            if r.separation < 1.0 && r.complete && !r.tacklers.is_empty() && !r.out_of_bounds {
                v.push(Competitiveness);
            }
            v
        }
        Role::Route => {
            let mut v = vec![RouteRunning, Agility, Acceleration, FootballIq, Traffic];
            if pos != Position::RB {
                v.insert(1, Release);
            }
            // How hard he runs one that isn't for him, stays with a play
            // that breaks down and blocks after a catch (`game::sim`,
            // `effort`).
            if motor {
                v.push(Motor);
            }
            v
        }
        // A fair catch shows only the catch.
        Role::Carrier if kick_play && r.fair_catch => vec![BallTracking, BallSecurity],
        Role::Carrier if kick_play => {
            let mut v =
                vec![BallCarrierVision, Elusiveness, Speed, BallSecurity, Acceleration, Agility, LowerBody, Balance];
            if r.kind == PlayType::Punt {
                v.push(BallTracking);
            }
            // His legs in a tackler's arms: the tackle fight reads his Leg
            // Drive on a return as on a run (`fight_tick`, three times his
            // gap from the typical man since backs' yards after contact),
            // so the tape shows it where he went down in bounds in one.
            if !r.tacklers.is_empty() && !r.out_of_bounds {
                v.push(LegDrive);
            }
            v
        }
        Role::Carrier => {
            let mut v =
                vec![BallCarrierVision, Elusiveness, LegDrive, BallSecurity, Balance, LowerBody, Agility, Acceleration];
            // A back runs through his own blockers' bodies; a quarterback's
            // run seldom does.
            if pos != Position::QB {
                v.push(Traffic);
            }
            if r.yards >= 10.0 {
                v.push(Speed);
            }
            if motor {
                v.push(Motor);
            }
            v
        }
        // Pass protection: the set and the punch, the anchor, his footwork,
        // feet and bend to mirror the edge, the stunt or blitz he must see
        // (`game::sim`, `block_base`, `FEET_*`; `scrimmage`, `protect_eyes`,
        // `hot_men`, `KNOW_HOT`).
        Role::PassPro => {
            let mut v = vec![PassBlocking, Footwork, HandUse, Agility, Acceleration];
            // His bend against the arc, his anchor and the base under it
            // (his lower body and balance) against the bull rush and his
            // upper body in the hand fight count only where a rusher's
            // move was weighed against his block (`game::sim`,
            // `block_base`): every move when a rusher took him on
            // (`pick_move`), the move in play when he helped
            // (`PlayRecord::weighed`). A tight end, a back or a receiver
            // kept in who chips, helps or has nobody shows only what he met.
            use crate::game::sim::Move;
            let weighed = |m: Move| r.weighed.contains(&(me, m));
            if weighed(Move::Speed) {
                v.push(Flexibility);
            }
            if weighed(Move::Power) {
                v.extend([Anchor, LowerBody, Balance]);
            }
            if weighed(Move::Finesse) {
                v.push(Strength);
            }
            v.extend([FootballIq, Traffic]);
            // A twist asks a lineman's eyes after the snap, a blitzer who
            // comes near a back's (`scrimmage`, `protect_eyes`:
            // `stunt_pickup`, `picks_up`), only where the engine read them
            // (`PlayRecord::eyes_on_blitz`: shown on every blitz, they were
            // read on 49% of those in a high school sample). A tight end
            // kept in reads one on fewer than half his blitzes.
            let line = matches!(pos, Position::OT | Position::IOL);
            let twist = r.defense_call.contains("stunt") || r.defense_call.contains("twist");
            if (line && twist) || (pos == Position::RB && r.eyes_on_blitz.contains(&me)) {
                v.push(PlayRecognition);
            }
            // Beaten, his hands: a grab or a clean loss (`Sim`, the
            // blocker's Discipline when he is first beaten).
            if beaten {
                v.push(Discipline);
            }
            // A back or a tight end a man defender is on: his route running
            // sets how close the man stays (`man_lag`). In a man call the
            // man on a back can blitz or drop to a zone, so it shows where a
            // defender had him (`PlayRecord::manned`; plays kept before it
            // guess from the call).
            let manned = if r.manned.is_empty() { r.coverage_man } else { r.manned.contains(&me) };
            if matches!(pos, Position::RB | Position::TE | Position::WR) && r.coverage_man && manned {
                v.push(RouteRunning);
            }
            if motor {
                v.push(Motor);
            }
            v
        }
        // The run block: his technique, the body and feet, the bodies in
        // the hole; at a man in space, getting hands on him at all
        // (`lands_block`).
        Role::RunBlock => {
            let mut v = vec![RunBlocking];
            if beaten {
                v.push(Discipline);
            }
            if c.in_space {
                v.push(BlockingInSpace);
            }
            // On a designed run his feet (the reach, the down block's angle,
            // the pull) and his leg drive (the drive and the double team)
            // move the block (`game::sim`, `block_base`, `DRIVE_*`).
            if r.kind == PlayType::Run && !kick_play {
                v.extend([LegDrive, Footwork]);
            }
            v.extend(body);
            if !kick_play {
                v.push(Traffic);
            }
            // Against man coverage the defender lined up on a receiver or a
            // tight end trails him by his route running (`man_lag`) until
            // the block; a back's man does the same (`PlayRecord::manned`).
            let followed =
                matches!(pos, Position::WR | Position::TE) || (pos == Position::RB && r.manned.contains(&me));
            // A back who blocks after a catch ran a route first, against any
            // coverage: his route running set where he was (`route_step`)
            // and how late a zone read him (`zone_stem`).
            let ran_route = pos == Position::RB && r.passer.is_some();
            if !kick_play && ((followed && r.coverage_man) || ran_route) {
                v.push(RouteRunning);
            }
            // A jammer on a punt: his press against the gunner
            // (`kicking::punt`).
            if c.paired {
                v.push(Press);
            }
            // A receiver's, a tight end's or a back's effort on his block
            // (`game::sim`, `work_block`).
            if motor {
                v.push(Motor);
            }
            v
        }
        Role::Rusher => {
            // The moves he tried, his counter too, each with what the
            // engine's rush reads for it (`game::sim`, `rush_power`): the
            // speed rush his finesse, speed, burst, bend and hands; the bull
            // rush his power, strength, hands, balance and shed; the spin
            // his finesse, agility, hands and shed. A tape from before the
            // moves were kept shows the move he won with.
            use crate::game::sim::Move;
            let mut moves: Vec<Move> = r.rush_moves.iter().filter(|x| x.0 == me).map(|x| x.1).collect();
            if moves.is_empty() {
                moves.extend(r.rush_wins.iter().find(|x| x.0 == me).map(|x| x.1));
            }
            let db_or_lb = matches!(pos, Position::LB | Position::S | Position::CB);
            // A blitzer's start reads his timing of the snap, his Blitzing
            // (`engage`'s snap read), not his anticipation.
            let mut v = if db_or_lb { vec![Blitzing, Acceleration] } else { Vec::new() };
            for m in moves {
                v.extend(match m {
                    Move::Speed => &[FinesseRush, Speed, Acceleration, Flexibility, HandUse][..],
                    Move::Power => &[PowerRush, Strength, HandUse, Balance, BlockShedding][..],
                    Move::Finesse => &[FinesseRush, Agility, HandUse, BlockShedding][..],
                });
            }
            if v.is_empty() {
                // No move on the record (a stunt, a free run): his get-off.
                v.extend([Acceleration, if pos == Position::DT { PowerRush } else { FinesseRush }]);
            }
            // Every rush: his get-off on the snap and his read of it
            // (`engage`), his feet and base in the fight, the shed, and his
            // reach to finish at the passer (`sack_check`).
            if !db_or_lb {
                v.push(Anticipation);
            }
            // Off his block after a thrown ball, he judges where it comes
            // down like anyone else (`PlayRecord::tracked`).
            if r.tracked.contains(&me) {
                v.push(BallTracking);
            }
            // His plan picks the move by his finesse and his power on every
            // rush (`rush_power`).
            v.extend([PlayRecognition, Agility, Acceleration, LowerBody, Balance, HandUse, BlockShedding]);
            v.extend([FinesseRush, PowerRush, Pursuit]);
            if db_or_lb {
                // A blitzer a back picks up plays off him with his body.
                v.extend([Strength, Traffic, FootballIq]);
            }
            // A throw off a run-pass option: the line blocks him as on the
            // run, and the block reads him as it does there (`game::sim`,
            // `shed_power`), whatever move he meant to make.
            if r.blocks.iter().any(|b| b.1 == me && !b.2) {
                v.extend([Strength, Anchor]);
            }
            // A man doubled holds his ground (`anchor`), a blitzing back or
            // linebacker as much as a lineman.
            if c.doubled {
                v.push(Anchor);
            }
            // A man keeping contain bends off the edge in his get-off and at
            // the passer, whatever his move (`game::sim`, `engage`'s
            // `EDGE_GETOFF_BEND`; `scrimmage`, `sack_check`'s `bend_reach`):
            // who kept it is on the record (`PlayRecord::contain`). A
            // defensive back's bend shows on every rush of his.
            let k = r.on_field[1].iter().position(|&x| x == me).filter(|&k| k < 16);
            let contain = k.is_some_and(|k| (r.contain >> k) & 1 == 1);
            if contain || matches!(pos, Position::S | Position::CB) {
                v.push(Flexibility);
            }
            // A stalled rush: he goes to his counter or gives up on it.
            if motor {
                v.push(Motor);
            }
            v
        }
        Role::RunStop => {
            // Taking on the block: his read of the snap and the play, the
            // shed and its moves, the body and feet (`engage`,
            // `shed_power`); the chase and the tackle when he gets there.
            let db = matches!(pos, Position::CB | Position::S);
            let mut v = match pos {
                // What he knows of the game is part of his read (`game::sim`,
                // `Agent::eye`) and of what he makes of the film
                // (`scrimmage`, `FILM_KNOWS`), the backs' too.
                Position::LB => vec![PlayRecognition, FootballIq, Traffic, Pursuit, BlockShedding],
                Position::CB | Position::S => {
                    vec![Pursuit, PlayRecognition, FootballIq, Acceleration, Agility, Traffic]
                }
                _ => vec![BlockShedding, Strength, HandUse, Anchor],
            };
            // On a block: the stack and shed (`shed_power`) and its moves.
            if !db || c.engaged {
                v.extend([Anticipation, PlayRecognition, BlockShedding, Anchor, FinesseRush, PowerRush]);
                v.extend(body);
            }
            if tackle_try {
                v.extend([Tackling, LowerBody]);
            } else if broke {
                v.push(Tackling);
            }
            // A man in man coverage carries his receiver until he reads run.
            // Not a linebacker: his man is the back or a tight end who
            // blocks on most runs, so his man coverage is read on fewer than
            // half of them and changes 2% (`tape_check`, 2026-12-06).
            if man_on(me, pos, r, c) && pos != Position::LB {
                v.extend([ManCoverage, Flexibility]);
            }
            if motor {
                v.push(Motor);
            }
            // The run got past him, or he ran it down: his chase.
            if r.yards >= 4.0 || c.flat_out {
                v.push(Pursuit);
            }
            // His gap on a run that fakes one way and goes the other
            // (`scrimmage`, the misdirection's bite).
            if misdirection(r) {
                v.push(Discipline);
            }
            v
        }
        Role::Cover => {
            let mut v = if man_on(me, pos, r, c) {
                if pos == Position::CB && c.at_line {
                    // The jam at the line: his Press with his strength and
                    // feet against the receiver's release (`jam_at_line`).
                    vec![Press, Strength, ManCoverage, Speed, Agility, Flexibility]
                } else if pos == Position::CB {
                    vec![ManCoverage, Speed, Agility, Flexibility]
                } else {
                    vec![ManCoverage, Agility, Speed, Flexibility]
                }
            } else if pos == Position::S {
                vec![ZoneCoverage, PlayRecognition, Anticipation, Speed]
            } else {
                // In zone, his legs show carrying a vertical through his
                // area and closing on the ball.
                let mut v = vec![ZoneCoverage, PlayRecognition, Anticipation];
                if r.air_yards >= 15.0 {
                    v.push(Speed);
                }
                if r.pbu == Some(me) || r.interceptor == Some(me) || r.tackled_by().contains(&me) {
                    v.extend([Acceleration, Agility]);
                }
                v
            };
            // His break on the throw and his read of the route (`ball_cover`,
            // `route_ahead`), the bodies between him and the ball.
            v.extend([Acceleration, Agility, FootballIq, Traffic]);
            // On a man of his own he guesses at the break only where he
            // jumps a route (`jump_route`); in zone he always leans to what
            // the passer shows him.
            if !man_on(me, pos, r, c) || r.tend.jump.is_some_and(|j| j.0 == me) {
                v.push(Anticipation);
            }
            // The ball in the air: how soon he reads the throw, in man too
            // (`Agent::ball_react`), how he judges where it comes down and
            // finds it over his shoulder (`PlayRecord::tracked`,
            // `scrimmage::judged`, `find_ball`).
            if r.tracked.contains(&me) {
                v.extend([PlayRecognition, BallTracking]);
            }
            // A hand on it: whether he holds it is his own hands
            // (`scrimmage::holds`).
            let touched = r.pbu == Some(me) || r.interceptor == Some(me);
            if touched {
                v.push(Catching);
            }
            // At the catch point: the ball in the air between two men.
            if touched || r.separation < 0.7 {
                v.push(ContestedCatch);
            }
            // His tackle, made or missed: the tackle fight reads his
            // tackling and his legs either way (`game::sim`, the fight).
            if tackle_try {
                v.extend([Tackling, LowerBody]);
            } else if broke {
                v.push(Tackling);
            }
            // After the catch: his chase.
            if r.complete || r.tackled_by().contains(&me) {
                v.push(Pursuit);
            }
            // A block he took on after the catch: his start, the stack and
            // shed and its moves (`engage`, `shed_power`).
            if c.engaged {
                v.extend([Anticipation, BlockShedding, Anchor, FinesseRush, PowerRush]);
                v.extend(body);
            }
            if motor {
                v.push(Motor);
            }
            v
        }
        Role::Zone => {
            // In man away from the ball he still mirrors his man.
            let mut v = if man_on(me, pos, r, c) {
                let mut v = vec![ManCoverage, Agility, Flexibility];
                if pos == Position::CB && c.at_line {
                    v.extend([Press, Strength]);
                }
                v
            } else {
                vec![ZoneCoverage, PlayRecognition]
            };
            // His feet and his read of the routes and the passer, and the
            // rally to the catch.
            v.extend([Agility, Acceleration, Anticipation, FootballIq, Traffic, Pursuit]);
            // The ball in the air, wherever it goes: his angle to it is his
            // read of where it comes down (`PlayRecord::tracked`).
            if r.tracked.contains(&me) {
                v.push(BallTracking);
            }
            if tackle_try {
                v.extend([Tackling, LowerBody]);
            } else if broke {
                v.push(Tackling);
            }
            if motor {
                v.push(Motor);
            }
            v
        }
        Role::Kick => {
            let mut v = match r.kind {
                // His punt, and on a punt that is returned his chase as the
                // last man: the return starts him 30 to 38 yards down the
                // middle, chasing the returner like any cover man
                // (`kicking::run_return`), so the engine reads his feet, his
                // read of the return and his angle on every return.
                PlayType::Punt => {
                    let mut v = vec![PuntPower, PuntPlacement, GetOff];
                    if r.returner.is_some() && !r.fair_catch && !r.tend.muffed {
                        v.extend([Acceleration, Agility, PlayRecognition, Pursuit]);
                        if tackle_try {
                            v.extend([Tackling, LowerBody]);
                        } else if broke {
                            v.push(Tackling);
                        }
                    }
                    v
                }
                PlayType::FieldGoal if r.yardline_100 + 17.0 >= 45.0 => {
                    vec![KickPower, LongKickAccuracy, Composure, KickTrajectory]
                }
                PlayType::FieldGoal | PlayType::ExtraPoint => vec![ShortKickAccuracy, Composure, KickTrajectory],
                // He covers his own kickoff.
                PlayType::Kickoff => vec![KickPower, KickoffTechnique, Agility, Acceleration],
                _ => vec![KickPower],
            };
            // His chase after his own kick is kick coverage: his motor where
            // the play read it, as any cover man's.
            if motor {
                v.push(Motor);
            }
            v
        }
        // On the kick: the chase, the blocks he takes on, the tackle.
        Role::Coverage => {
            let mut v = vec![Speed, Acceleration, Agility, PlayRecognition];
            // His angle to the returner where the chase read it
            // (`Sim::pursue_cap`, `PlayRecord::chased`), his feet where he
            // broke down on him, and his tackle. The frames' guess (the
            // returner past him) missed the chases that never fell behind.
            if tackle_try || broke || r.chased.contains(&me) {
                v.push(Pursuit);
            }
            // A gunner on a punt: his release from the jammer.
            if c.paired {
                v.extend([Release, Strength]);
            }
            if tackle_try {
                v.extend([Tackling, LowerBody]);
            } else if broke {
                v.push(Tackling);
            }
            // A block he took on: his start, the stack and shed and its moves.
            if c.engaged {
                v.extend([Anticipation, BlockShedding, Anchor, FinesseRush, PowerRush]);
                v.extend(body);
            }
            if motor {
                v.push(Motor);
            }
            v
        }
        // The long snapper's job is the snap, and on a punt his lane after
        // it: he covers down the middle (`Game::punt_units`), so the engine
        // reads his chase on every punt, as any cover man's (`Role::Coverage`)
        // and his angle and read of the return shape it when he doesn't get
        // there himself. On any kick he covers like any man: his feet where
        // he broke down on the returner (half his Agility, `pursue_cap`) and
        // his chase from behind.
        Role::Away if snapped => {
            let mut v = vec![LongSnapping];
            if r.kind == PlayType::Punt {
                v.extend([Speed, Acceleration, Agility, PlayRecognition]);
            }
            if broke {
                v.extend([Agility, Tackling]);
            }
            if c.trailing {
                v.push(Pursuit);
            }
            if motor {
                v.push(Motor);
            }
            v
        }
        // A handoff: the exchange and the fake, his feet at the mesh.
        Role::Away if pos == Position::QB && r.kind == PlayType::Run => vec![BallHandling, Agility, Acceleration],
        // A receiver away from a run takes the man on him with him: his
        // feet, and against man his route running (`man_lag`). On an RPO
        // handed off he ran the throw's route, so his route running moved
        // his path against any coverage (`route_step`; the RPO's call name
        // carries its throw, "inside zone with RPO glance").
        Role::Away if offense && !kick_play && matches!(pos, Position::WR | Position::TE | Position::RB) => {
            let mut v = vec![Acceleration, Agility];
            if r.coverage_man || r.call.contains("RPO") {
                v.push(RouteRunning);
            }
            // How hard he goes to a man to block, or stays with the play
            // (`game::sim`, `effort`).
            if motor {
                v.push(Motor);
            }
            v
        }
        Role::Away if offense => {
            if motor {
                vec![Motor]
            } else {
                vec![]
            }
        }
        // A defender away from the ball: a back's read of the run and his
        // run to it, still on his man in man coverage; anyone's chase from
        // behind.
        Role::Away => {
            let mut v = if matches!(pos, Position::CB | Position::S) && !kick_play {
                let mut v = vec![PlayRecognition, FootballIq, Pursuit, Acceleration, Agility];
                if man_on(me, pos, r, c) {
                    v.extend([ManCoverage, Flexibility]);
                }
                v
            } else {
                Vec::new()
            };
            // Breaking down on the carrier is half his Agility (`pursue_cap`).
            if broke {
                v.extend([Agility, Tackling]);
            }
            if c.trailing {
                v.push(Pursuit);
            }
            if motor {
                v.push(Motor);
            }
            v
        }
    };
    if snapped && role != Role::Away {
        list.insert(0, LongSnapping);
    }
    // Running flat out, his speed shows whatever his job.
    if c.flat_out && role != Role::Kick {
        list.push(Speed);
    }
    // A flag on him shows his discipline.
    if r.penalties.iter().any(|f| f.2 == me) {
        list.push(Discipline);
    }
    // He makes the defense's calls (`PlayRecord::caller`): how well his mates
    // line up and fit shows how he talks.
    if r.caller == me {
        list.push(Communication);
    }
    let mut seen = 0u128;
    list.retain(|a| {
        let bit = 1u128 << a.index();
        let new = seen & bit == 0;
        seen |= bit;
        new
    });
    list
}

/// Whether he had a man in the call's man coverage, from the record
/// (`PlayRecord::in_man`): in a man call the free safety, a robber and a
/// back or linebacker with no man left play a zone
/// (`scrimmage::assign_defense`), and only a man on a receiver reads his
/// man coverage and his hips (`scrimmage::man_job`). Plays kept before it
/// guess: corners and linebackers had a man, a safety unless he lined up
/// deep as the free man.
fn man_on(me: u32, pos: Position, r: &PlayRecord, c: Ctx) -> bool {
    if !r.coverage_man {
        return false;
    }
    if r.in_man != 0 {
        let k = r.on_field[1].iter().position(|&x| x == me);
        return k.is_some_and(|k| k < 16 && (r.in_man >> k) & 1 == 1);
    }
    match pos {
        Position::CB | Position::LB => true,
        Position::S => c.depth < 9.0,
        _ => false,
    }
}

/// A run that shows one way and goes the other (`scrimmage`,
/// `misdirection`): a defender's gap discipline is what it tests.
fn misdirection(r: &PlayRecord) -> bool {
    r.kind == PlayType::Run && ["counter", "trap", "buck sweep", "jet sweep"].iter().any(|k| r.call.contains(k))
}

/// The call before the moment (SK48), with what really happened.
#[allow(clippy::too_many_arguments)]
fn call_of(
    r: &PlayRecord,
    role: Role,
    me: u32,
    fr: &[Frame],
    side: usize,
    pos_of: &dyn Fn(u32) -> Option<(usize, Position)>,
    place: &dyn Fn(f32, f32) -> (u8, u8),
) -> Option<Call> {
    let yn = |q: &str, yes: &str, no: &str, truth: bool, said: &str| Call {
        q: q.into(),
        opts: vec![yes.into(), no.into()],
        right: if truth { 0 } else { 1 },
        truth: said.into(),
    };
    match role {
        Role::Passer if r.kind == PlayType::Pass && !r.throw_away => {
            // Where should the ball go: the open man at the release, from
            // the tracking (the farthest from any defender).
            let s = fr.iter().position(|f| f.ball_mode == BallMode::Air)?;
            let f = &fr[s.saturating_sub(1)];
            let mut best: Option<(f32, u8)> = None;
            for &(id, x, y) in &f.players {
                let Some((sd, ps)) = pos_of(id) else { continue };
                if sd != side || !matches!(ps, Position::WR | Position::TE | Position::RB) {
                    continue;
                }
                let sep = f
                    .players
                    .iter()
                    .filter(|o| pos_of(o.0).is_some_and(|q| q.0 != side))
                    .map(|o| ((o.1 - x).same_powi(2) + (o.2 - y).same_powi(2)).sqrt())
                    .fold(99.0f32, f32::min);
                let third = third_of(place(x, y).0);
                if best.is_none_or(|b| sep > b.0) {
                    best = Some((sep, third));
                }
            }
            let (_, open) = best?;
            let thrown =
                r.target.and_then(|t| f.players.iter().find(|x| x.0 == t).map(|x| third_of(place(x.1, x.2).0)))?;
            let names = ["Left", "Middle", "Right"];
            let said = if thrown == open {
                format!("he went {}, to the open man.", crate::text::lower(names[open as usize]))
            } else {
                format!(
                    "the open man was {}; he went {}.",
                    crate::text::lower(names[open as usize]),
                    crate::text::lower(names[thrown as usize])
                )
            };
            Some(Call {
                q: "Top of his drop. Where should the ball go?".into(),
                opts: names.iter().map(|s| s.to_string()).collect(),
                right: open,
                truth: said,
            })
        }
        Role::Target => Some(yn(
            "The ball's coming to him. Does he win at the catch point?",
            "He wins it",
            "He loses it",
            r.complete,
            if r.complete { "he won it." } else { "he lost it." },
        )),
        Role::Cover => {
            let held = r.pbu == Some(me) || r.interceptor == Some(me) || !r.complete;
            Some(yn(
                "The break is coming. Does he stay with his man?",
                "He stays with him",
                "He gets beat",
                held,
                if held { "he stayed with him." } else { "he got beat." },
            ))
        }
        Role::PassPro | Role::RunBlock => {
            let held = his_block(r, me, role)?.held;
            Some(yn(
                "Contact. Does his block hold?",
                "It holds",
                "He gets beat",
                held,
                if held { "the block held." } else { "his man beat him." },
            ))
        }
        Role::Rusher => {
            let won = r.sackers.contains(&me) || r.pressures.contains(&me) || r.rush_wins.iter().any(|x| x.0 == me);
            Some(yn(
                "He's engaged. Does he win his rush?",
                "He wins",
                "He's stalemated",
                won,
                if won { "he won his rush." } else { "he was stalemated." },
            ))
        }
        Role::Carrier => {
            let broke = r.missed_tackles.iter().any(|x| x.1 == me) || r.yards >= 5.0;
            Some(yn(
                "First man coming. Does he get past him?",
                "He gets past",
                "He goes down",
                broke,
                if broke { "he got past him." } else { "he went down." },
            ))
        }
        Role::RunStop | Role::Coverage => {
            let made = r.tackled_by().contains(&me) && !r.missed_tackles.iter().any(|x| x.0 == me);
            if !(r.tackled_by().contains(&me) || r.missed_tackles.iter().any(|x| x.0 == me)) {
                return None;
            }
            Some(yn(
                "He's there. Does he make the tackle?",
                "He makes it",
                "He misses",
                made,
                if made { "he made it." } else { "he missed." },
            ))
        }
        Role::Kick if matches!(r.kind, PlayType::FieldGoal | PlayType::ExtraPoint) => Some(yn(
            "The kick is up. Is it good?",
            "Good",
            "No good",
            r.kick_good,
            if r.kick_good { "it was good." } else { "it missed." },
        )),
        _ => None,
    }
}

fn third_of(x: u8) -> u8 {
    if x < 38 {
        0
    } else if x > 62 {
        2
    } else {
        1
    }
}

fn surprise_of(r: &PlayRecord, me: u32, role: Role, p: &crate::world::Person, salt: f64) -> Option<String> {
    use crate::game::sim::FoulKind;
    if r.injuries.iter().any(|j| j.id == me) {
        return Some("Limps to the sideline after it.".into());
    }
    if r.penalties.iter().any(|x| {
        x.2 == me && matches!(x.0, FoulKind::UnnecessaryRoughness | FoulKind::FaceMask | FoulKind::RoughingPasser)
    }) {
        return Some("A late shot after the whistle. The flag comes out.".into());
    }
    if role == Role::Coverage && r.tackled_by().contains(&me) {
        return Some("A big hit on kick coverage.".into());
    }
    let temper = p.player.personality.traits.temper;
    if temper >= 17 && salt > 0.985 {
        return Some("A shove after the whistle that the officials miss.".into());
    }
    None
}

fn stat_of(r: &PlayRecord, me: u32, role: Role) -> Stat {
    let mut s = Stat::default();
    let y = r.yards.round().clamp(-99.0, 99.0) as i16;
    match role {
        Role::Passer => {
            if r.kind == PlayType::Sack {
                s.sacks = 1;
            } else if r.kind == PlayType::Pass {
                s.att = 1;
                if r.complete {
                    s.comp = 1;
                    s.yards = y;
                }
                if r.interception {
                    s.ints = 1;
                }
            }
            if r.touchdown {
                s.td = 1;
            }
        }
        Role::Target => {
            s.targets = 1;
            if r.complete {
                s.catches = 1;
                s.yards = y;
            }
            if r.touchdown {
                s.td = 1;
            }
        }
        Role::Cover => {
            s.targets = 1;
            if r.complete {
                s.catches = 1;
                s.yards = y;
            }
            if r.pbu == Some(me) {
                s.pbu = 1;
            }
            if r.interceptor == Some(me) {
                s.ints = 1;
            }
        }
        Role::Carrier => {
            s.carries = 1;
            s.yards = y;
            if r.touchdown {
                s.td = 1;
            }
        }
        Role::PassPro | Role::RunBlock => {
            s.reps = 1;
            if his_block(r, me, role).is_some_and(|b| !b.held) {
                s.pressures = 1;
            } else {
                s.wins = 1;
            }
        }
        Role::Rusher => {
            s.reps = 1;
            if r.sackers.contains(&me) {
                s.sacks = 1;
            }
            if r.pressures.contains(&me) || r.rush_wins.iter().any(|x| x.0 == me) {
                s.pressures = 1;
            }
        }
        _ => {}
    }
    if r.tackled_by().contains(&me) {
        s.tackles = 1;
    }
    if r.missed_tackles.iter().any(|x| x.0 == me) {
        s.missed = 1;
    }
    s
}

/// The snaps of a cut-up (SK45), in game order, at most `n`; the snaps
/// that jump out ride along (SK51).
pub fn cut(tape: &Tape, c: Cut, n: usize) -> Vec<usize> {
    cut_on(tape, c, n, &[])
}

/// A cut-up pulled for a question (SK47): of his busy snaps, the ones that
/// show the question's attributes come first (a zone question pulls his
/// zone snaps), then the rest.
pub fn cut_on(tape: &Tape, c: Cut, n: usize, ask: &[u8]) -> Vec<usize> {
    cut_for(tape, c, n, ask, &[])
}

/// Whether you have watched a game of his for the question (minor bug
/// 338: a game is one look of him, so more of a game you have watched
/// tells you less than his next one): half its snaps that show the
/// question's ratings, or six of them; with none asked, half its snaps.
pub fn game_watched(tape: &Tape, g: u8, ask: &[u8], old: &[bool]) -> bool {
    let seen = |k: usize| old.get(k).copied().unwrap_or(false);
    let shows = |k: usize| ask.is_empty() || tape.snaps[k].cues.iter().any(|x| ask.contains(&(x.0.index() as u8)));
    let (all, done) = (0..tape.snaps.len())
        .filter(|&k| tape.snaps[k].game == g && shows(k))
        .fold((0, 0), |(a, d), k| (a + 1, d + usize::from(seen(k))));
    all > 0 && (done * 2 >= all || (!ask.is_empty() && done >= 6))
}

/// The games a cut-up's snaps come from, and how many of them you haven't
/// watched for the question (`game_watched`).
pub fn new_games(tape: &Tape, picks: &[usize], ask: &[u8], old: &[bool]) -> (usize, usize) {
    let mut gs: Vec<u8> = picks.iter().map(|&k| tape.snaps[k].game).collect();
    gs.sort_unstable();
    gs.dedup();
    let new = gs.iter().filter(|&&g| !game_watched(tape, g, ask, old)).count();
    (gs.len(), new)
}

/// The same, for a watch again (minor bug 319): the snaps you haven't seen
/// first (`old`, by snap), then those that show the question's rarest
/// attributes (a deep throw before the tenth medium one), then the rest.
/// A one-game cut-up takes a game you haven't watched for the question
/// (his next-best opponent), and once a cut-up holds snaps new to you it
/// plays only those: the same snap shows the same thing.
pub fn cut_for(tape: &Tape, c: Cut, n: usize, ask: &[u8], old: &[bool]) -> Vec<usize> {
    let snaps = &tape.snaps;
    let seen = |k: usize| old.get(k).copied().unwrap_or(false);
    let game_score = |g: u8| -> f64 {
        let v: Vec<f64> = snaps.iter().filter(|s| s.game == g && s.grade != 0).map(|s| s.grade as f64).collect();
        if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
    };
    // The games you haven't watched for the question, else every game.
    let new_games: Vec<u8> = (0..tape.games.len() as u8)
        .filter(|&g| snaps.iter().any(|s| s.game == g) && !game_watched(tape, g, ask, old))
        .collect();
    let games: Vec<u8> = if new_games.is_empty() { (0..tape.games.len() as u8).collect() } else { new_games };
    let pick: Vec<usize> = match c {
        Cut::ThirdDowns => (0..snaps.len()).filter(|&k| snaps[k].third && !snaps[k].special).collect(),
        Cut::RedZone => (0..snaps.len()).filter(|&k| snaps[k].red && !snaps[k].special).collect(),
        Cut::Pressure => (0..snaps.len()).filter(|&k| snaps[k].pressure && !snaps[k].special).collect(),
        Cut::BestOpponent => {
            let g = games
                .iter()
                .copied()
                .max_by(|a, b| tape.games[*a as usize].strength.same_cmp(&tape.games[*b as usize].strength))
                .unwrap_or(0);
            (0..snaps.len()).filter(|&k| snaps[k].game == g).collect()
        }
        Cut::WorstGame => {
            let g = games.iter().copied().min_by(|a, b| game_score(*a).same_cmp(&game_score(*b))).unwrap_or(0);
            (0..snaps.len()).filter(|&k| snaps[k].game == g).collect()
        }
        Cut::Ours => (0..snaps.len()).collect(),
    };
    // The snaps where he's in the play first.
    let mut busy: Vec<usize> = pick.iter().copied().filter(|&k| snaps[k].role != Role::Away).collect();
    // Each question attribute counts by how rare it is in the cut-up, so
    // the one snap that shows it isn't lost behind the many that show
    // another.
    let shows = |k: usize, a: u8| snaps[k].cues.iter().any(|x| x.0.index() as u8 == a);
    let rare: Vec<(u8, u64)> = ask
        .iter()
        .map(|&a| {
            let m = pick.iter().filter(|&&k| shows(k, a)).count() as u64;
            (a, 1_000_000u64.checked_div(m).unwrap_or(0))
        })
        .collect();
    let score = |k: usize| -> u64 { rare.iter().filter(|x| shows(k, x.0)).map(|x| x.1).sum() };
    busy.sort_by_key(|&k| (seen(k), std::cmp::Reverse(score(k)), k));
    let mut idle: Vec<usize> = pick.iter().copied().filter(|&k| snaps[k].role == Role::Away).collect();
    idle.sort_by_key(|&k| (seen(k), std::cmp::Reverse(score(k)), k));
    busy.truncate(n.saturating_sub(1).max(1));
    // Away from the ball: what he does when the play goes the other way,
    // about one snap in six of the cut-up.
    idle.truncate(n.saturating_sub(busy.len()).min((n / 6).max(2)));
    let mut out = busy;
    out.extend(idle);
    // A watch again plays the cut-up's snaps you haven't seen (minor bug
    // 319) while it has any; once you have seen them all it plays them
    // again, not just the one that jumps out below.
    let fresh = out.iter().any(|&k| !seen(k));
    // A snap that jumps out, from anywhere on the tape.
    if let Some(k) = (0..snaps.len()).find(|&k| snaps[k].surprise.is_some() && !out.contains(&k) && !seen(k)) {
        if out.len() >= n.max(1) {
            out.pop();
        }
        out.push(k);
    }
    if fresh {
        out.retain(|&k| !seen(k));
    }
    out.sort_unstable();
    out
}

/// Whether a cut-up pulled from this tape is mostly new to you (minor bug
/// 319): at least half the snaps it would play if you had seen none, and
/// at least half its games ones you haven't watched for the question
/// (minor bug 338: new snaps of a game you have watched add little).
pub fn mostly_new(tape: &Tape, c: Cut, n: usize, ask: &[u8], picks: &[usize], old: &[bool]) -> bool {
    let fresh = picks.iter().filter(|&&k| !old.get(k).copied().unwrap_or(false)).count();
    if fresh == 0 {
        return false;
    }
    if !old.iter().any(|&x| x) {
        return true;
    }
    let (games, new) = new_games(tape, picks, ask, old);
    fresh * 2 >= cut_on(tape, c, n, ask).len() && new * 2 >= games
}
