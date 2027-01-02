//! A coach's own coaching, in words for the voice (talk direction lane
//! TD6, item 14, agreed by Cain 2026-12-10). Asked his weakest point in
//! Cain's offensive coordinator interview, Kentucky's receivers coach
//! answered "Truthfully, I don't know yet": a player's card carries his own
//! game in words (`own_game`), a coach's carried nothing of his coaching,
//! and the game's own answer to the question was "He doesn't know", so
//! the voice made a weak spot up or had none.
//!
//! Now a coach knows his own coaching. Each rating his job uses is read
//! against the typical man who holds that job at that level in the world
//! today (his room's teaching against that room's coaches there), and he
//! knows his two best and his two worst. What he says of them comes from
//! his honesty and his pride: asked his weak spot, an honest man names the
//! real one, and a man whose pride runs past his honesty names the smaller
//! and keeps the other to himself, though he knows it. In an interview the
//! job is the one he's up for, read at your level, and what it asks that
//! he has never done (a coordinator's chair, calling plays, college, the
//! NFL) is his to own up to. With a coach of yours or one you're
//! interviewing, your staff's read of what he named goes under his answer
//! (`coaching::read_note`), for you, never in his mouth.
//!
//! Words only, never a number. Every size and word here is Claude's,
//! proposed, not confirmed.

use super::super::Them;
use super::super::knows::{Known, Source, Topic};
use super::super::makeup;
use super::job;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, GROUP_COUNT, Group, Role};
use crate::world::data::Division;
use crate::world::folk::{Team, coach_look};

/// A rating this far over the typical man at his job (points on the 1-20
/// scale) is better than most, this far under behind most. Proposed, not
/// confirmed.
pub const NOTICE: f64 = 1.5;
/// And a real strength, or a real weak spot. Proposed, not confirmed.
pub const BIG: f64 = 3.5;
/// How many of each he knows: his two best and his two worst (the spec's
/// sizes, section 11). Proposed, not confirmed.
pub const EACH: usize = 2;
/// His pride (ego) this far past his honesty, on the 1-20 makeup scale, and
/// he names the smaller of his two weak spots. Proposed, not confirmed.
pub const PRIDE_OVER: f64 = 2.0;
/// The fewest men at a job and level the typical man is read from; fewer
/// reads the job at every level. Proposed, not confirmed.
pub const MIN_MEN: usize = 5;

/// The facets of his page (`coach_look::FACETS`) a job can use.
const SCHEME: usize = 8;
const GAME_MANAGEMENT: usize = 9;
const CALLING: usize = 10;
const MOTIVATION: usize = 11;
const DISCIPLINE: usize = 12;
const RELATIONSHIPS: usize = 13;
const RECRUITING: usize = 14;
const NETWORK: usize = 15;
const ADAPT: usize = 16;
const NEGOTIATION: usize = coach_look::NEGOTIATION;

/// The level a job is at, for whom a coach measures himself against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Nfl,
    College(Division),
    /// Another pro league (the CFL, the spring leagues).
    League,
    High,
}

impl Level {
    pub fn of(w: &World, e: Employer) -> Level {
        match e {
            Employer::Nfl(_) => Level::Nfl,
            Employer::College(p) => Level::College(w.programs[p].division),
            Employer::Other(_) => Level::League,
            Employer::HighSchool(_) => Level::High,
        }
    }

    pub fn of_team(w: &World, t: Team) -> Level {
        match t {
            Team::Nfl(_) => Level::Nfl,
            Team::College(p) => Level::College(w.programs[p].division),
            Team::Other(_) => Level::League,
            Team::High(_) => Level::High,
        }
    }

    /// Where the men he measures himself against work.
    pub fn words(self) -> &'static str {
        match self {
            Level::Nfl => "in the NFL",
            Level::College(Division::FBS) => "at FBS programs",
            Level::College(Division::FCS) => "at FCS programs",
            Level::College(Division::D2) => "in Division II",
            Level::College(Division::NAIA) => "in the NAIA",
            Level::College(Division::D3) => "in Division III",
            Level::College(Division::JUCO) => "at junior colleges",
            Level::League => "in the pro leagues outside the NFL",
            Level::High => "in high school football",
        }
    }
}

/// What a job he's up for asks that he has never done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// A coordinator's chair: he has never run a side of the ball.
    Coordinator,
    /// And he'd call the plays: he never has in a game.
    Calling,
    /// A college job, and he has never coached in college or recruited.
    College,
    /// An NFL job, and he has never coached in the NFL.
    Nfl,
}

impl First {
    fn words(self, you: bool) -> &'static str {
        match (self, you) {
            (First::Coordinator, true) => "you've never been a coordinator",
            (First::Coordinator, false) => "he has never been a coordinator",
            (First::Calling, true) => "you've never called plays in a game",
            (First::Calling, false) => "he has never called plays in a game",
            (First::College, true) => "you've never coached in college or recruited a player",
            (First::College, false) => "he has never coached in college or recruited a player",
            (First::Nfl, true) => "you've never coached in the NFL",
            (First::Nfl, false) => "he has never coached in the NFL",
        }
    }
}

/// His own read of his coaching.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    /// The job he measures himself in, and its level.
    pub role: Role,
    pub level: Level,
    /// Each facet his job uses and its gap to the typical man there, in
    /// rating points, the best first.
    pub gaps: Vec<(usize, f64)>,
    /// Asked his weak spot, he names the real one (his honesty holds his
    /// pride), else the smaller one.
    pub straight: bool,
    /// What the job he's up for asks that he has never done.
    pub firsts: Vec<First>,
}

impl Read {
    /// How many of each he knows: two, or fewer when his job uses fewer than
    /// four facets, so his best and his worst never overlap.
    fn each(&self) -> usize {
        EACH.min(self.gaps.len() / 2)
    }

    /// His two best, the best first.
    pub fn best(&self) -> &[(usize, f64)] {
        &self.gaps[..self.each()]
    }

    /// His two worst, the worst first.
    pub fn worst(&self) -> Vec<(usize, f64)> {
        self.gaps.iter().rev().take(self.each()).copied().collect()
    }

    /// The weak spot he names when asked: the real one, or the smaller.
    pub fn named(&self) -> Option<(usize, f64)> {
        let worst = self.worst();
        if self.straight { worst.first().copied() } else { worst.last().copied() }
    }

    /// The weak spot he keeps to himself: the real one, when he names the
    /// smaller.
    pub fn kept(&self) -> Option<(usize, f64)> {
        let worst = self.worst();
        (!self.straight && worst.len() >= 2).then(|| worst[0])
    }

    /// The facets he speaks to when asked about his coaching: his best and
    /// the weak spot he names.
    pub fn said(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.best().iter().map(|x| x.0).collect();
        if let Some((f, _)) = self.named() {
            v.push(f);
        }
        v
    }
}

/// A job's men, many of them: "offensive coordinators", "wide receivers
/// coaches".
fn plural(role: Role) -> String {
    let n = role.name();
    if n.ends_with("coach") { format!("{n}es") } else { format!("{n}s") }
}

/// The room a teaching facet is, in a coach's words.
fn room(g: Group) -> &'static str {
    [
        "quarterbacks",
        "running backs",
        "receivers",
        "the offensive line",
        "the defensive line",
        "linebackers",
        "defensive backs",
        "the kicking game",
    ][g as usize]
}

/// A facet of his coaching, in a coach's words.
pub fn facet_words(f: usize) -> String {
    match f {
        x if x < GROUP_COUNT => format!("coaching {}", room(Group::ALL[x])),
        SCHEME => "scheme and game-planning".into(),
        GAME_MANAGEMENT => "game management: the clock, timeouts and fourth downs".into(),
        CALLING => "calling plays during a game".into(),
        MOTIVATION => "getting players to play hard".into(),
        DISCIPLINE => "discipline: holding players to a standard".into(),
        RELATIONSHIPS => "connecting with players and their families".into(),
        RECRUITING => "recruiting".into(),
        NETWORK => "knowing people around the game".into(),
        NEGOTIATION => "bargaining over a player's money".into(),
        _ => "picking up something new".into(),
    }
}

/// How a part of his coaching reads beside the men at his job. The list it
/// sits in says whether it's among his best or his least, so the words say
/// only how far from the typical man it is (the voice read "about as good
/// as most, but the least of the work" as "the smallest part of the job").
fn band(gap: f64) -> &'static str {
    if gap >= BIG {
        "a real strength"
    } else if gap >= NOTICE {
        "better than most at the job"
    } else if gap > -NOTICE {
        "about as good as most at the job"
    } else if gap > -BIG {
        "behind most at the job"
    } else {
        "a real weak spot"
    }
}

fn and_list(v: &[String]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        2 => format!("{} and {}", v[0], v[1]),
        n => format!("{}, and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

/// The job he measures himself in, and its level: the job he's up for in
/// an interview, at your level; else the job he holds, his post's room, or
/// his last job.
pub fn basis(w: &World, c: usize) -> Option<(Role, Level)> {
    let co = w.coaches.get(c)?;
    if let Some(role) = job::role_of(w, c)
        && let Some(team) = Team::seat(w)
    {
        return Some((role, Level::of_team(w, team)));
    }
    if let Some(j) = co.job {
        return Some((j.role, Level::of(w, j.employer)));
    }
    if let Some(j) = co.junior_now() {
        return Some((Role::PositionCoach(j.group), Level::of(w, j.employer)));
    }
    if let Some(s) = co.history.last() {
        return Some((s.role, Level::of(w, s.employer)));
    }
    Some((Role::PositionCoach(co.came_up), Level::High))
}

/// The facets a job uses: a position coach's room; a coordinator's side
/// (his scheme, his calls and the room he'd coach on it); a head coach's
/// scheme and game management (a high school head coach coaches a room
/// too); every coach's work with players; recruiting, his network and how
/// he bargains over money at a college, his network at a high school (it's his players' exposure); and
/// picking up something new.
pub fn facets(w: &World, c: usize, role: Role, level: Level) -> Vec<usize> {
    let co = &w.coaches[c];
    let mut v = Vec::new();
    match role {
        Role::PositionCoach(g) => v.push(g as usize),
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => {
            let off = role == Role::OffensiveCoordinator;
            // The room he'd coach beside the side: the one he coaches now,
            // else the one he came up in, when it's on that side.
            let now = co.job.and_then(|j| match j.role {
                Role::PositionCoach(g) => Some(g),
                _ => None,
            });
            if let Some(g) =
                now.into_iter().chain([co.came_up]).find(|g| g.offense() == off && *g != Group::Specialists)
            {
                v.push(g as usize);
            }
            v.extend([SCHEME, CALLING]);
        }
        Role::HeadCoach => {
            if level == Level::High {
                v.push(co.came_up as usize);
            }
            v.extend([SCHEME, GAME_MANAGEMENT]);
        }
    }
    v.extend([MOTIVATION, DISCIPLINE, RELATIONSHIPS]);
    match level {
        Level::College(_) => v.extend([RECRUITING, NETWORK, NEGOTIATION]),
        Level::High => v.push(NETWORK),
        Level::Nfl | Level::League => {}
    }
    v.push(ADAPT);
    v
}

/// The typical man's rating of each facet: the mean of the men who hold
/// the job at the level today (a room's teaching reads that room's
/// coaches), or at every level when too few hold it there. Your own coach
/// is left out.
pub fn typical(w: &World, role: Role, level: Level, fs: &[usize]) -> Vec<f64> {
    // (sum at the level, men there, sum anywhere, men anywhere)
    let mut acc = vec![(0.0, 0usize, 0.0, 0usize); fs.len()];
    for (c, co) in w.coaches.iter().enumerate() {
        let Some(j) = co.job else { continue };
        if co.is_yours() {
            continue;
        }
        let mut at_level: Option<bool> = None;
        for (k, &f) in fs.iter().enumerate() {
            let at = if f < GROUP_COUNT { Role::PositionCoach(Group::ALL[f]) } else { role };
            if j.role != at {
                continue;
            }
            let x = coach_look::truth(w, c, f);
            let here = *at_level.get_or_insert_with(|| Level::of(w, j.employer) == level);
            let a = &mut acc[k];
            a.2 += x;
            a.3 += 1;
            if here {
                a.0 += x;
                a.1 += 1;
            }
        }
    }
    acc.into_iter()
        .map(|(s, n, sa, na)| {
            if n >= MIN_MEN {
                s / n as f64
            } else if na > 0 {
                sa / na as f64
            } else {
                10.0
            }
        })
        .collect()
}

/// Whether he has ever coached at a level like this one: a job, a post or
/// a stint there.
fn coached_at(w: &World, c: usize, like: fn(Level) -> bool) -> bool {
    let co = &w.coaches[c];
    co.job
        .map(|j| j.employer)
        .into_iter()
        .chain(co.junior.map(|j| j.employer))
        .chain(co.history.iter().map(|s| s.employer))
        .any(|e| like(Level::of(w, e)))
}

/// What the job he's up for asks that he has never done.
fn firsts(w: &World, c: usize) -> Vec<First> {
    let Some(j) = job::of(w, c) else { return Vec::new() };
    let mut v = Vec::new();
    if j.first_coordinator {
        v.push(First::Coordinator);
        if j.calls == Some(true) {
            v.push(First::Calling);
        }
    }
    match Level::of_team(w, j.team) {
        Level::College(_) if !coached_at(w, c, |l| matches!(l, Level::College(_))) => v.push(First::College),
        Level::Nfl if !coached_at(w, c, |l| l == Level::Nfl) => v.push(First::Nfl),
        _ => {}
    }
    v
}

/// His own read of his coaching, for a coach in the world.
pub fn read(w: &World, c: usize) -> Option<Read> {
    let (role, level) = basis(w, c)?;
    let fs = facets(w, c, role, level);
    let typical = typical(w, role, level, &fs);
    let mut gaps: Vec<(usize, f64)> =
        fs.iter().zip(&typical).map(|(&f, &t)| (f, coach_look::truth(w, c, f) - t)).collect();
    // The best first; ties keep the page's order.
    gaps.sort_by(|a, b| b.1.same_cmp(&a.1));
    let m = makeup::makeup(w, Them::Coach(c));
    Some(Read { role, level, gaps, straight: m.ego - m.honesty < PRIDE_OVER, firsts: firsts(w, c) })
}

fn listed(v: &[(usize, f64)]) -> String {
    and_list(&v.iter().map(|&(f, g)| format!("{} ({})", facet_words(f), band(g))).collect::<Vec<_>>())
}

/// His own read of his coaching for the voice's card, second person: his
/// two best, his two worst, the weak spot he names when asked, what the
/// job he's up for asks that he has never done, and whom he measures
/// himself against. Empty for anyone who isn't a coach.
pub fn words(w: &World, him: Them) -> Vec<String> {
    let Them::Coach(c) = him else { return Vec::new() };
    let Some(r) = read(w, c) else { return Vec::new() };
    let mut out = Vec::new();
    if !r.best().is_empty() {
        out.push(format!("the best of your coaching: {}", listed(r.best())));
        out.push(format!("the least of your coaching: {}", listed(&r.worst())));
    }
    // What he owns up to asked his weak spot: the one he names, and what the
    // job would be his first at (the spec's "I've never called a game"). In
    // the replays the voice gave the one he keeps whenever the card called it
    // "the bigger one" ("Recruiting is a bigger concern"), and asked a second
    // time ("Recruiting is the big one, and I know it"), so the card says he
    // stands on his answer and his pride keeps the other out of it.
    let firsts: Vec<String> = r.firsts.iter().map(|x| x.words(true).to_string()).collect();
    let owns = |f: usize| {
        if firsts.is_empty() { facet_words(f) } else { format!("{}, and that {}", facet_words(f), and_list(&firsts)) }
    };
    match (r.named(), r.kept()) {
        (Some((f, _)), Some((k, _))) => out.push(format!(
            "asked about a weakness, you own up to {}, and asked again you stand on that; your pride keeps {} out of it unless he names it himself",
            owns(f),
            facet_words(k)
        )),
        (Some((f, _)), None) => out.push(format!("asked about a weakness, you name {}", owns(f))),
        _ => {}
    }
    if !firsts.is_empty() {
        out.push(format!("this job would be new to you: {}", and_list(&firsts)));
    }
    out.push(format!(
        "you measure yourself against the {} {}, and you don't claim a strength or a weak spot that isn't here",
        plural(r.role),
        r.level.words()
    ));
    out
}

fn known(topic: Topic, words: String) -> Known {
    Known {
        topic,
        about: None,
        from: Source::Himself,
        eye: 20.0,
        point: None,
        says: Vec::new(),
        words,
        sure: 1.0,
        day: None,
    }
}

/// What he says asked about himself as a coach (the ear reads "what's your
/// weakest point?" as a question on his character): his strengths first,
/// so a man holding back gives the safe half; then the weak spot he names;
/// then what the job he's up for asks that he has never done. Never the
/// weak spot he keeps. Empty for anyone who isn't a coach.
pub fn known_of(w: &World, him: Them) -> Vec<Known> {
    said_of(w, him, Topic::Character)
}

/// The same, for a man you're interviewing asked about his football with no
/// one named: in an interview his football is his coaching. The real ear
/// read Cain's "I watched your film, and i'm curious. What do you feel like
/// your weakest point is ?" as football in two of seven replays and as his
/// character in the rest, and football had no answer for a coach who isn't
/// yours ("He doesn't know").
pub fn football_of(w: &World, him: Them) -> Vec<Known> {
    said_of(w, him, Topic::Football)
}

fn said_of(w: &World, him: Them, topic: Topic) -> Vec<Known> {
    let Them::Coach(c) = him else { return Vec::new() };
    let Some(r) = read(w, c) else { return Vec::new() };
    let mut v = Vec::new();
    if !r.best().is_empty() {
        v.push(known(topic, format!("His strengths as a coach: {}", listed(r.best()))));
    }
    if let Some((f, g)) = r.named() {
        v.push(known(topic, format!("His weak spot as a coach: {} ({})", facet_words(f), band(g))));
    }
    if !r.firsts.is_empty() {
        let f: Vec<String> = r.firsts.iter().map(|x| x.words(false).to_string()).collect();
        let mut s = and_list(&f);
        if let Some(x) = s.get_mut(..1) {
            x.make_ascii_uppercase();
        }
        v.push(known(topic, s));
    }
    v
}

/// The scene's note under his answer about his own coaching: your staff's
/// read of each thing he named (`coaching::read_words`), so you can set
/// what he says against what you see. Only what he said: the facets he
/// didn't name stay unread here.
pub fn note(w: &World, c: usize) -> Option<String> {
    let r = read(w, c)?;
    let name = &w.coaches.get(c)?.name;
    let parts: Vec<String> = r
        .said()
        .into_iter()
        .map(|f| format!("{}: {}", facet_words(f), super::super::coaching::read_words(w, c, f)))
        .collect();
    (!parts.is_empty()).then(|| format!("Your staff's read of what {name} told you: {}.", parts.join("; ")))
}
