//! Your network (final build N1-N7): the coaches you know and how warm each
//! tie is (the Contacts screen); reaching out by call, text or lunch, which
//! costs time, and neediness that people notice; a ledger of favours asked
//! and done; the networking trips of the real calendar (the AFCA convention
//! in January, the Senior Bowl, the combine, the spring clinics); warm ties
//! that open doors (names for your staff, the grapevine on jobs, a word for
//! a player, interest from a school); the coaching all-star games; speaking
//! at clinics.
//!
//! Stored: your contacts (a few dozen to a couple of hundred), the ledger
//! and the trips you took. Everything else is read from the world. Sizes
//! are Claude's picks (proposed, not confirmed).

use super::scene::{self, Kind, Pick, Scene, Who};
use super::talks;
use super::{Team, coach_link, player_link};
use crate::calendar::{Date, Level, Loudness, Weekday};
use crate::same::Same;
use crate::world::coach::{Employer, Role};
use crate::world::{Stage, World};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Contact {
    /// The coach, or `NOBODY` when the contact is someone else (`other`).
    pub coach: usize,
    /// 0 (a name) to 1 (a friend who picks up at midnight).
    pub warmth: f32,
    pub met: Date,
    /// How you know him ("worked for you at Toledo", "met at the AFCA
    /// convention 2027").
    pub how: String,
    pub last: Option<Date>,
    /// Times you reached out in the last thirty days (neediness).
    pub recent: Vec<Date>,
    /// Favours: + he owes you, - you owe him.
    pub balance: i8,
    /// Someone besides a coach (C13, C15, C19): a former player in his life
    /// after football, an agent, an athletic director.
    #[serde(default)]
    pub other: Option<Other>,
    /// Players you placed with him (C16): the friend you send players to
    /// calls you first with his own star (C15).
    #[serde(default)]
    pub sent: u8,
    /// His word's track record (SK35): tips settled, and how many held up.
    #[serde(default)]
    pub record: (u8, u8),
}

/// The coach field of a contact who isn't a coach.
pub const NOBODY: usize = usize::MAX;

/// A contact who isn't a coach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Other {
    /// A former player (his player id, `World::formers`).
    Former(u32),
    /// An agent (`market.agents`).
    Agent(usize),
    /// A program's athletic director, by the year he took the job.
    Ad(usize, i32),
}

impl Contact {
    /// The coach, when the contact is one.
    pub fn coach_id(&self) -> Option<usize> {
        (self.other.is_none() && self.coach != NOBODY).then_some(self.coach)
    }

    /// Moves the favour balance (+ he owes you one more, - you owe him),
    /// held to five either way on every path.
    pub fn shift(&mut self, by: i8) {
        self.balance = self.balance.saturating_add(by).clamp(-MAX_BALANCE, MAX_BALANCE);
    }
}

/// The most favours a contact's balance holds either way.
pub const MAX_BALANCE: i8 = 5;

/// Who a contact is: the coach a former player became counts as the coach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whom {
    Coach(usize),
    Other(Other),
}

impl Whom {
    pub(crate) fn of(x: &Contact) -> Whom {
        match x.other {
            Some(o) => Whom::Other(o),
            None => Whom::Coach(x.coach),
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Favour {
    pub date: Date,
    pub coach: usize,
    pub words: String,
    /// You asked it of him (true), or he of you.
    pub asked: bool,
    /// Someone besides a coach (an athletic director, C43).
    #[serde(default)]
    pub other: Option<Other>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Network {
    pub contacts: Vec<Contact>,
    pub ledger: Vec<Favour>,
    /// Trips taken: (year, trip code).
    pub trips: Vec<(i32, u8)>,
    /// Clinic talks you gave.
    pub clinics: u32,
    /// All-star games you coached in: (year, game).
    pub allstar: Vec<(i32, String)>,
    /// Jobs where people asked about you: (year, team, words).
    pub interest: Vec<(i32, Team, String)>,
    pub built: bool,
}

/// How warm your tie to a coach is (0 when you don't know him).
pub fn warmth(w: &World, c: usize) -> f32 {
    w.folk.network.contacts.iter().find(|x| x.coach_id() == Some(c)).map_or(0.0, |x| x.warmth)
}

/// How warm your tie to someone besides a coach is.
pub fn warmth_other(w: &World, o: Other) -> f32 {
    w.folk.network.contacts.iter().find(|x| x.other == Some(o)).map_or(0.0, |x| x.warmth)
}

fn add_contact(w: &mut World, c: usize, warmth: f32, how: String) {
    add(w, Whom::Coach(c), warmth, how, false);
}

/// Adds someone, or warms him: `start` sets a starting warmth (the higher
/// one stands, C12), else half the new warmth is added.
fn add(w: &mut World, who: Whom, warmth: f32, how: String, start: bool) {
    if let Whom::Coach(c) = who
        && w.career.as_ref().is_some_and(|x| x.coach == c)
    {
        return;
    }
    let today = w.today;
    match w.folk.network.contacts.iter_mut().find(|x| Whom::of(x) == who) {
        Some(x) if start => {
            if warmth > x.warmth {
                x.warmth = warmth.min(1.0);
                x.how = how;
            }
        }
        Some(x) => x.warmth = (x.warmth + 0.5 * warmth).min(1.0),
        None => {
            let (coach, other) = match who {
                Whom::Coach(c) => (c, None),
                Whom::Other(o) => (NOBODY, Some(o)),
            };
            w.folk.network.contacts.push(Contact {
                coach,
                warmth: warmth.clamp(0.05, 1.0),
                met: today,
                how,
                last: None,
                recent: Vec::new(),
                balance: 0,
                other,
                sent: 0,
                record: (0, 0),
            });
            if w.folk.network.contacts.len() > 220 {
                // The coldest name drops off.
                if let Some(k) = w
                    .folk
                    .network
                    .contacts
                    .iter()
                    .enumerate()
                    .min_by(|a, b| a.1.warmth.same_cmp(&b.1.warmth))
                    .map(|x| x.0)
                {
                    w.folk.network.contacts.remove(k);
                }
            }
        }
    }
}

/// You owe someone a favour (C43): on the ledger, and he can call it in.
pub fn owe(w: &mut World, who: Whom, words: String) {
    let today = w.today;
    if !w.folk.network.contacts.iter().any(|x| Whom::of(x) == who) {
        add(w, who, 0.05, "a call about a coach".into(), false);
    }
    if let Some(x) = w.folk.network.contacts.iter_mut().find(|x| Whom::of(x) == who) {
        x.shift(-1);
    }
    let (coach, other) = match who {
        Whom::Coach(c) => (c, None),
        Whom::Other(o) => (NOBODY, Some(o)),
    };
    w.folk.network.ledger.push(Favour { date: today, coach, words, asked: true, other });
    trim_ledger(w);
}

/// Moves a tie (a hire, a firing, a favour).
pub fn touch(w: &mut World, c: usize, d: f32) {
    match w.folk.network.contacts.iter_mut().find(|x| x.coach_id() == Some(c)) {
        Some(x) => x.warmth = (x.warmth + d).clamp(0.0, 1.0),
        None if d > 0.0 => add_contact(w, c, d, "through work".into()),
        None => {}
    }
}

/// Moves a tie to someone besides a coach.
pub fn touch_other(w: &mut World, o: Other, d: f32, how: &str) {
    match w.folk.network.contacts.iter_mut().find(|x| x.other == Some(o)) {
        Some(x) => x.warmth = (x.warmth + d).clamp(0.0, 1.0),
        None if d > 0.0 => add(w, Whom::Other(o), d, how.into(), false),
        None => {}
    }
}

/// Your starting network (N1): your staff, the men you replaced and who hired
/// you, everyone from your past who knows you (C12), your old teammates
/// and players (C13), your agent and athletic directors, the coaches you
/// came up with (your road and your home state).
pub fn build(w: &mut World) {
    let Some(team) = Team::seat(w) else { return };
    let Some(you) = w.career.as_ref().map(|c| c.coach) else { return };
    let home = w.career.as_ref().map(|c| c.you.home_state);
    let name = team.name(w);
    for (c, role) in super::facts::assistants(w, team) {
        add(w, Whom::Coach(c), 0.35, format!("on your staff at {name} ({})", role.name()), true);
    }
    if let Some((o, ..)) = super::facts::predecessor(w, team, you) {
        add(w, Whom::Coach(o), 0.15, format!("the coach you replaced at {name}"), true);
    }
    if w.folk.network.built {
        return;
    }
    // Everyone who knows you (C12), at how well he knows you; the higher
    // warmth stands where he's on your staff too.
    let n = w.coaches.len();
    let known = w.career.as_ref().map(|c| c.known.clone()).unwrap_or_default();
    for k in known.into_iter().filter(|k| k.coach < n) {
        add(w, Whom::Coach(k.coach), k.strength, k.how, true);
    }
    old_mates(w);
    agents_and_ads(w, team);
    alumni(w, team);
    // Coaches you came up with: near your age, from your home state.
    let my_age = w.coaches[you].age as i64;
    let mut pool: Vec<usize> = w
        .coaches
        .iter()
        .enumerate()
        .filter(|(c, co)| {
            *c != you
                && !co.retired
                && co.job.is_some()
                && (co.age as i64 - my_age).abs() <= 8
                && co.home_state.is_some()
                && co.home_state == home
        })
        .map(|(c, _)| c)
        .collect();
    pool.sort_by(|&a, &b| super::roll(w, 0x0F1E, a as u64).same_cmp(&super::roll(w, 0x0F1E, b as u64)));
    for c in pool.into_iter().take(6) {
        let warm = 0.3 + 0.4 * super::roll(w, 0x0F1F, c as u64) as f32;
        add_contact(w, c, warm, "came up in coaching with you".into());
    }
    // A high school coach knows his area's coaches.
    if let Team::High(h) = team {
        let st = w.high_schools[h].state;
        let near: Vec<usize> = w
            .high_schools
            .iter()
            .enumerate()
            .filter(|(k, s)| *k != h && s.state == st)
            .filter_map(|(_, s)| s.coach)
            .take(12)
            .collect();
        for c in near {
            add_contact(w, c, 0.2, "coaches in your area".into());
        }
    }
    w.folk.network.built = true;
}

/// Your old teammates and the players you coached (C13), with the lives
/// they lead now, as warm as you were close (proposed, not confirmed: a
/// college teammate from your position room 0.5, your side of the ball
/// 0.35, the other side 0.25; an NFL teammate 0.45 or 0.25; a player you
/// coached in your group 0.45, as head coach or his side's coordinator
/// 0.3, else 0.15; half for one shared season). Sixty at most.
fn old_mates(w: &mut World) {
    use crate::world::coach::Group;
    let Some(c) = w.career.as_ref() else { return };
    let you = c.coach;
    let Some(past) = c.past.clone() else { return };
    let mine = w.coaches[you].played.map(|p| p.group()).or(c.you.came_up);
    let stints = w.coaches[you].history.clone();
    let near = |g: Group, close: f32, side: f32, far: f32| -> f32 {
        if Some(g) == mine {
            close
        } else if mine.is_some_and(|h| h.offense() == g.offense()) {
            side
        } else {
            far
        }
    };
    let span = |a: i32, b: i32, x: i16, y: i16| (b.min(y as i32) - a.max(x as i32) + 1).max(0);
    let mut found: Vec<(f32, Whom, String)> = Vec::new();
    for f in &w.formers.list {
        let g = f.played.group();
        let mut best: Option<(f32, String)> = None;
        let mut take = |k: f32, how: String| {
            if best.as_ref().is_none_or(|b| k > b.0) {
                best = Some((k, how));
            }
        };
        if past.played
            && let Some((col, a, b)) = past.college
            && let Some(&(_, x, y)) = f.colleges.iter().find(|c| c.0 as usize == col)
        {
            let n = span(a, b, x, y);
            if n > 0 {
                let half = if n == 1 { 0.5 } else { 1.0 };
                take(near(g, 0.5, 0.35, 0.25) * half, format!("your teammate at {}", w.program_name(col)));
            }
        }
        for &(e, a, b, playing) in &past.stops {
            if let (true, Employer::Nfl(t)) = (playing, e)
                && f.at_club(t, a, b)
            {
                take(near(g, 0.45, 0.25, 0.25), format!("your teammate on the {}", w.nfl[t].name));
            }
        }
        for s in &stints {
            let k = match s.role {
                Role::HeadCoach => 0.3,
                Role::PositionCoach(h) if h == g => 0.45,
                r if r.offense() == Some(g.offense()) => 0.3,
                _ => 0.15,
            };
            match s.employer {
                Employer::College(p) => {
                    if let Some(&(_, x, y)) = f.colleges.iter().find(|c| c.0 as usize == p)
                        && span(s.from, s.to, x, y) > 0
                    {
                        take(k, format!("played for you at {}", w.program_name(p)));
                    }
                }
                Employer::Nfl(t) if f.at_club(t, s.from, s.to) => {
                    take(k * 0.9, format!("played for you on the {}", w.nfl[t].name));
                }
                Employer::HighSchool(h) if f.hs as usize == h && f.born != crate::calendar::born::UNKNOWN => {
                    let y = f.born.year();
                    if span(s.from, s.to, (y + 14) as i16, (y + 17) as i16) > 0 {
                        take(
                            if s.role == Role::HeadCoach { 0.4 } else { 0.2 },
                            format!("played for you at {}", w.school_name(h)),
                        );
                    }
                }
                _ => {}
            }
        }
        if let Some((k, how)) = best.filter(|b| b.0 >= 0.15) {
            let who = f.coach.map_or(Whom::Other(Other::Former(f.id)), |c| Whom::Coach(c as usize));
            found.push((k, who, how));
        }
    }
    found.sort_by(|a, b| b.0.same_cmp(&a.0));
    found.truncate(60);
    for (k, who, how) in found {
        add(w, who, k, how, true);
    }
}

/// How you know the agent of your playing days.
const OLD_AGENT: &str = "your agent when you played";

/// The agent who looked after you as a pro, if he is still in your phone.
pub(crate) fn your_old_agent(w: &World) -> Option<usize> {
    w.folk.network.contacts.iter().find_map(|x| match x.other {
        Some(Other::Agent(a)) if x.how == OLD_AGENT => Some(a),
        _ => None,
    })
}

/// Your agent from your playing days (C13, C19; proposed, not confirmed:
/// warmth 0.6, the agent most of your NFL teammates had, else one by your
/// name), the agents your NFL club trusts (0.15 + 0.4 × its trust, from a
/// trust of 0.25), and the athletic directors you worked for who still
/// hold their jobs (0.4).
fn agents_and_ads(w: &mut World, team: Team) {
    let Some(c) = w.career.as_ref() else { return };
    let you = c.coach;
    let stops = c.past.as_ref().map(|p| p.stops.clone()).unwrap_or_default();
    let n = w.market.agents.len();
    if n > 0 && w.coaches[you].played.is_some_and(|p| p.nfl()) {
        let mut counts: Vec<u32> = vec![0; n];
        for f in &w.formers.list {
            let mate =
                stops.iter().any(|&(e, a, b, playing)| playing && matches!(e, Employer::Nfl(t) if f.at_club(t, a, b)));
            if let (true, Some(a)) = (mate, f.agent)
                && (a as usize) < n
            {
                counts[a as usize] += 1;
            }
        }
        let a = match (0..n).max_by_key(|&k| counts[k]) {
            Some(k) if counts[k] > 0 => k,
            _ => (super::roll(w, 0xA6E7, you as u64) * n as f64) as usize % n,
        };
        add(w, Whom::Other(Other::Agent(a)), 0.6, OLD_AGENT.into(), true);
    }
    if let Team::Nfl(t) = team {
        let trusted: Vec<(usize, f64)> = w
            .market
            .agents
            .iter()
            .enumerate()
            .filter_map(|(k, a)| a.rel.get(t).copied().filter(|&r| r >= 0.25).map(|r| (k, r)))
            .collect();
        let club = w.nfl[t].name;
        for (k, r) in trusted {
            add(
                w,
                Whom::Other(Other::Agent(k)),
                0.15 + 0.4 * r as f32,
                format!("has done deals with the {club}"),
                true,
            );
        }
    }
    let stints = w.coaches[you].history.clone();
    for s in stints {
        if let Employer::College(p) = s.employer
            && Team::College(p) != team
            && let Some(ad) = w.programs[p].ad.as_ref().filter(|ad| ad.since <= s.to)
        {
            let since = ad.since;
            add(
                w,
                Whom::Other(Other::Ad(p, since)),
                0.4,
                format!("your athletic director at {}", w.program_name(p)),
                true,
            );
        }
    }
}

/// The program's own former players call to welcome a new coach (SK35's
/// alumni; proposed, not confirmed: up to ten, the best-known first, at
/// 0.15).
fn alumni(w: &mut World, team: Team) {
    let Team::College(p) = team else { return };
    let mut v: Vec<(u8, i16, Whom)> = w
        .formers
        .list
        .iter()
        .filter(|f| f.colleges.iter().any(|c| c.0 as usize == p))
        .map(|f| {
            (f.played.grade, f.since, f.coach.map_or(Whom::Other(Other::Former(f.id)), |c| Whom::Coach(c as usize)))
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let name = w.program_name(p).to_string();
    for (_, _, who) in v.into_iter().take(10) {
        add(w, who, 0.15, format!("played at {name}; called to welcome you"), true);
    }
}

/// How you reach out (N2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Text,
    Call,
    Lunch,
}

impl How {
    pub fn from(s: &str) -> How {
        match s {
            "text" => How::Text,
            "lunch" => How::Lunch,
            _ => How::Call,
        }
    }
    fn hours(self) -> f32 {
        match self {
            How::Text => 0.1,
            How::Call => 0.5,
            How::Lunch => 2.5,
        }
    }
    fn warmth(self) -> f32 {
        match self {
            How::Text => 0.02,
            How::Call => 0.05,
            How::Lunch => 0.1,
        }
    }
}

/// What you reach out for (N2, N3, N5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    CatchUp,
    /// A name for your staff.
    Name,
    /// The grapevine: who's on the hot seat, which jobs may open.
    Grapevine,
    /// A word for one of your players (a look from the next level).
    Word,
}

impl Why {
    pub fn from(s: &str) -> Why {
        match s {
            "name" => Why::Name,
            "grapevine" => Why::Grapevine,
            "word" => Why::Word,
            _ => Why::CatchUp,
        }
    }
}

/// Reaching out (N2): costs time; asking costs a favour; asking too often
/// is noticed. Returns what happened, in words.
pub fn reach_out(w: &mut World, c: usize, how: How, why: Why, player: Option<u32>) -> Result<String, String> {
    if w.coaches.get(c).is_none() {
        return Err("No such coach.".into());
    }
    if how == How::Lunch {
        let near = super::facts::team_of_coach(w, c).and_then(|t| t.state(w)) == Team::seat(w).and_then(|t| t.state(w));
        if !near {
            return Err("He's too far away for lunch. Call him, or see him at a convention.".into());
        }
    }
    if !talks::spend(w, how.hours()) {
        return Err("Your week is full.".into());
    }
    let today = w.today;
    if !w.folk.network.contacts.iter().any(|x| x.coach_id() == Some(c)) {
        add_contact(w, c, 0.05, "you reached out cold".into());
    }
    let k = w.folk.network.contacts.iter().position(|x| x.coach_id() == Some(c)).unwrap_or(0);
    let (warm, recent, balance) = {
        let x = &mut w.folk.network.contacts[k];
        x.recent.retain(|d| d.days_to(today) < 30);
        let r = x.recent.len();
        x.recent.push(today);
        x.last = Some(today);
        (x.warmth, r, x.balance)
    };
    let co = &w.coaches[c];
    let rel = co.measured().relationships as f32;
    let name = co.name.clone();
    let asking = why != Why::CatchUp;
    // Neediness (N2): a third ask in a month, or asking a cold contact.
    let needy = asking && (recent >= 2 || warm < 0.15);
    let mut dw = how.warmth() * (0.7 + 0.04 * rel);
    if needy {
        dw = -0.06;
    }
    if asking {
        dw -= 0.02;
    }
    let yes_p = (0.2 + 0.7 * warm + 0.08 * balance as f32 + 0.02 * (rel - 10.0) - if needy { 0.25 } else { 0.0 })
        .clamp(0.02, 0.95);
    let yes = super::roll(w, 0x4E7 ^ today.0 as u64, c as u64) < yes_p as f64;
    let mut text = match how {
        How::Text => format!("You texted {name}."),
        How::Call => format!("You called {name}."),
        How::Lunch => format!("You took {name} to lunch."),
    };
    if needy {
        text.push_str(" He picked up, but you could hear him wondering what you wanted this time.");
    }
    // Whether he did what you asked: a favour is owed only then (minor bug
    // 331: a yes with no name to give, or from a coach with no next-level
    // staff, still cost you one).
    let mut done = yes;
    match why {
        Why::CatchUp => text.push_str(" You talked about everything but football for a while."),
        Why::Name => {
            if yes {
                let pick = name_from(w, c);
                done = pick.is_some();
                match pick {
                    Some(n) => {
                        add_contact(w, n, 0.3, format!("recommended by {name}"));
                        text.push_str(&format!(
                            " He gave you a name for your staff: {}. He'll take your call.",
                            coach_link(w, n)
                        ));
                    }
                    None => text.push_str(" He couldn't think of anyone right now."),
                }
            } else {
                text.push_str(" He said he'd think about it. He won't.");
            }
        }
        Why::Grapevine => {
            if yes {
                let hot = grapevine(w);
                if hot.is_empty() {
                    text.push_str(" He hasn't heard much: a quiet year.");
                } else {
                    text.push_str(&format!(" What he's hearing: {}.", hot.join("; ")));
                }
            } else {
                text.push_str(" He kept his cards close.");
            }
        }
        Why::Word => {
            let Some(pid) = player else { return Err("Which player?".into()) };
            let Some(i) = super::person(w, pid) else { return Err("No such player.".into()) };
            let his = super::facts::team_of_coach(w, c);
            let at_next = his.is_some_and(|t| matches!(t, Team::College(_) | Team::Nfl(_)));
            done = yes && at_next;
            if yes && at_next {
                let name = w.people[i].name.clone();
                match his {
                    // Minor bug 21: a high school coach's word is a call
                    // to that staff, which every signing stage reads. A
                    // college or NFL coach's word to a college staff is the
                    // same call (minor bug 324: it added 0.12 to his
                    // visibility, which the next signing stage rebuilt from
                    // scratch, so it never reached an offer).
                    Some(Team::College(prog)) => {
                        w.scouting.hs.promoted.push(crate::world::scouting::hs::Promo {
                            id: pid,
                            program: Some(prog),
                            date: today,
                            strength: 1,
                            settled: None,
                            warmth: warm,
                        });
                    }
                    // A word to an NFL staff is a film look in its file.
                    Some(Team::Nfl(t)) => {
                        crate::world::scouting::dept::club_look(
                            w,
                            t,
                            pid,
                            crate::world::pro::scouts::HC,
                            crate::world::pro::scouts::LookKind::Film,
                            today,
                        );
                    }
                    _ => {}
                }
                text.push_str(&format!(" He'll have his staff look at {name}'s film."));
            } else if !at_next {
                text.push_str(" He's not in a position to help with that.");
            } else {
                text.push_str(" He said they're full at that spot.");
            }
        }
    }
    if asking && done {
        let words = match why {
            Why::Name => "a name for your staff",
            Why::Grapevine => "what he was hearing",
            _ => "a look at your player",
        };
        w.folk.network.ledger.push(Favour { date: today, coach: c, words: words.into(), asked: true, other: None });
        w.folk.network.contacts[k].shift(-1);
    }
    let x = &mut w.folk.network.contacts[k];
    x.warmth = (x.warmth + dw).clamp(0.0, 1.0);
    trim_ledger(w);
    super::note(w, "network", coach_link(w, c), text.clone(), None);
    Ok(text)
}

fn trim_ledger(w: &mut World) {
    let n = w.folk.network.ledger.len();
    if n > 150 {
        w.folk.network.ledger.drain(..n - 150);
    }
}

/// A name from his tree: an assistant who worked under him, or one he knows.
fn name_from(w: &World, c: usize) -> Option<usize> {
    let mut v: Vec<(usize, f64)> = w
        .coaches
        .iter()
        .enumerate()
        .filter(|(k, co)| {
            *k != c && !co.retired && co.mentor == Some(c) && co.job.is_none_or(|j| j.role != Role::HeadCoach)
        })
        .map(|(k, co)| (k, co.reputation))
        .collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1));
    v.first().map(|x| x.0)
}

/// The grapevine (N5): FBS head coaches whose seats are hot
/// (`staff::hot_seat`), the longest-running first, as coaches talk about
/// them.
fn grapevine(w: &World) -> Vec<String> {
    let mut v: Vec<(crate::calendar::Date, String)> = Vec::new();
    for (p, prog) in w.programs.iter().enumerate() {
        if prog.division != crate::world::data::Division::FBS {
            continue;
        }
        let Some(c) = prog.head_coach else { continue };
        let Some(seat) = crate::world::staff::hot_seat::seat(w, c) else { continue };
        if Some(c) != w.career.as_ref().map(|x| x.coach) {
            v.push((seat.since, format!("{} is on the hot seat at {}", w.coaches[c].name, Team::College(p).name(w))));
        }
    }
    v.sort_by_key(|a| a.0);
    v.into_iter().take(3).map(|x| x.1).collect()
}

// ---------------------------------------------------------------------------
// N4, N6, N7: trips, all-star games and clinics.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Trip {
    Afca = 1,
    SeniorBowl,
    Combine,
    Clinic,
}

impl Trip {
    fn from(v: u64) -> Trip {
        match v {
            2 => Trip::SeniorBowl,
            3 => Trip::Combine,
            4 => Trip::Clinic,
            _ => Trip::Afca,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Trip::Afca => "The AFCA convention",
            Trip::SeniorBowl => "Senior Bowl week in Mobile",
            Trip::Combine => "The combine in Indianapolis",
            Trip::Clinic => "A coaching clinic",
        }
    }
    fn hours(self) -> f32 {
        match self {
            Trip::Afca | Trip::Combine => 12.0,
            Trip::SeniorBowl => 8.0,
            Trip::Clinic => 6.0,
        }
    }
}

/// The trips on the real calendar, offered a week ahead.
fn trips_day(w: &mut World, d: Date) {
    let Some(team) = Team::seat(w) else { return };
    let level = team.level();
    // The AFCA convention: January through 2026, mid-February from 2027
    // (NR8, `ground::scenes::afca_day`).
    let afca = crate::world::ground::scenes::afca_day(d.add(7).year());
    let mut offer: Vec<(Trip, Date)> = Vec::new();
    if level != Level::Nfl {
        offer.push((Trip::Afca, afca));
    }
    if level != Level::HighSchool {
        offer.push((Trip::SeniorBowl, w.dates.senior_bowl.add(-4)));
        offer.push((Trip::Combine, w.dates.combine_start.add(2)));
    }
    if level != Level::Nfl {
        offer.push((Trip::Clinic, Date::nth_weekday(w.dates.spring_practice.0.year(), 3, Weekday::Sat, 3)));
    }
    for (t, when) in offer {
        if d == when.add(-7) && !w.folk.network.trips.iter().any(|x| x.0 == w.year && x.1 == t as u8) {
            let mut s = Scene::new(Kind::Trip, when, t.name());
            s.a = t as u64;
            s.stops = false;
            s.team = Some(team);
            s.place = match t {
                Trip::Afca => {
                    format!("The convention hotel lobby in {}", crate::world::ground::scenes::afca_host(when.year()).0)
                }
                Trip::SeniorBowl => "Ladd-Peebles Stadium and the Senior Bowl hotel".into(),
                Trip::Combine => "Lucas Oil Stadium and the downtown hotels".into(),
                Trip::Clinic => "A high school auditorium, a projector and three hundred coaches".into(),
            };
            // NR8: at a college seat, the spring clinics in the states your
            // coordinator's map reads best, kept as state + 1 in `f`.
            if t == Trip::Clinic
                && let Some(prog) = crate::world::ground::standing::seat_program(w)
            {
                let states = crate::world::ground::scenes::away_states(w, prog);
                for (k, st) in states.iter().take(4).enumerate() {
                    s.f[k] = (*st + 1) as f32;
                }
                if let Some(&st) = states.first() {
                    s.title = format!("A coaching clinic in {}", crate::world::ground::scenes::state_words(st));
                    s.place = "A hotel ballroom: the clinic's sessions, a projector and the state's coaches".into();
                }
            }
            scene::add(w, s);
        }
    }
}

/// The talk picks at the spring clinic: the first state, the second, the
/// third (NR8).
const CLINIC_TALKS: [u32; 3] = [91, 93, 94];

/// The states a clinic trip offers (NR8), best first; none at a seat
/// without Ground.
fn clinic_states(s: &Scene) -> Vec<usize> {
    s.f.iter().take(CLINIC_TALKS.len()).take_while(|&&x| x >= 1.0).map(|&x| x as usize - 1).collect()
}

fn trip_open(_w: &mut World, s: &mut Scene) {
    let t = Trip::from(s.a);
    s.narrate(match t {
        Trip::Afca => "Every coach in the country is in one hotel for three days: the job fair, the lobby, the hospitality suites. Half the hiring of the year happens here, at the bar.".to_string(),
        Trip::SeniorBowl => "The practices are the show for the scouts; the hotel lobby at night is the show for coaches looking for staff or for jobs.".to_string(),
        Trip::Combine => "Agents, general managers, college coaches who came to watch their players: Indianapolis for a week.".to_string(),
        Trip::Clinic => "The clinic wants a speaker: an hour on your offense, then questions, then every high school coach in the room has your number.".to_string(),
    });
    s.pick(
        90,
        format!("Go ({} hours of your week)", t.hours() as u32),
        "Go",
        "warm",
        "New contacts and old ones warmed; the week's people time goes with it.",
    );
    if t == Trip::Clinic {
        let states = clinic_states(s);
        if states.is_empty() {
            s.pick(91, "Go, and give the talk", "Go", "fiery", "More hours; every coach in the room learns your name.");
        }
        // NR8: speak in the state you pick and meet its coaches.
        for (k, st) in states.into_iter().enumerate() {
            s.pick(
                CLINIC_TALKS[k],
                format!("Speak at the clinic in {}", crate::world::ground::scenes::state_words(st)),
                "Go",
                "fiery",
                "More hours; that state's coaches in your session learn your name, and the ones who know you give you their lists.",
            );
        }
    }
    s.pick(92, "Skip it this year", "Skip", "calm", "Your week stays yours.");
}

fn trip_answer(w: &mut World, s: &mut Scene, code: u32) {
    let t = Trip::from(s.a);
    if code == 92 {
        s.outcome.push("You stayed home.".into());
        s.end();
        return;
    }
    let talk = CLINIC_TALKS.contains(&code);
    // NR8: which clinic (the first state when you only go).
    let states = clinic_states(s);
    let state = match CLINIC_TALKS.iter().position(|&c| c == code) {
        Some(k) => states.get(k).copied(),
        None => states.first().copied(),
    };
    talks::charge(w, t.hours() + if talk { 3.0 } else { 0.0 });
    w.folk.network.trips.push((w.year, t as u8));
    // Who you meet: coaches at the event's levels, more for a bigger name.
    // A bigger name meets more people (C10).
    let rep = super::facts::your_name(w);
    let n = (3.0 + rep / 4.0 + if talk { 4.0 } else { 0.0 }) as usize;
    let you = w.career.as_ref().map(|c| c.coach);
    let mut pool: Vec<usize> = w
        .coaches
        .iter()
        .enumerate()
        .filter(|(c, co)| {
            Some(*c) != you
                && !co.retired
                && co.job.is_some_and(|j| match t {
                    Trip::Afca => !matches!(j.employer, Employer::Nfl(_)),
                    Trip::SeniorBowl | Trip::Combine => !matches!(j.employer, Employer::HighSchool(_)),
                    // A clinic in another state: that state's coaches.
                    Trip::Clinic => match j.employer {
                        Employer::HighSchool(h) => {
                            state.is_none_or(|st| w.high_schools.get(h).is_some_and(|x| x.state == st))
                        }
                        _ => false,
                    },
                })
                && warmth(w, *c) < 0.3
        })
        .map(|(c, _)| c)
        .collect();
    pool.sort_by(|&a, &b| {
        super::roll(w, 0x791 ^ w.year as u64, a as u64).same_cmp(&super::roll(w, 0x791 ^ w.year as u64, b as u64))
    });
    let met: Vec<usize> = pool.into_iter().take(n).collect();
    let year = w.year;
    for &c in &met {
        add_contact(w, c, 0.18, format!("met at {} {year}", crate::text::lower(t.name()).trim_start_matches("the ")));
    }
    // Old contacts there warm up.
    for x in w.folk.network.contacts.iter_mut().filter(|x| x.warmth >= 0.3).take(6) {
        x.warmth = (x.warmth + 0.03).min(1.0);
    }
    if talk {
        w.folk.network.clinics += 1;
        if let Some(c) = you {
            crate::world::staff::nudge_standing(w, c, 0.08);
            w.coaches[c].renown = (w.coaches[c].name_value() + 0.08).min(20.0);
        }
    }
    let names: Vec<String> = met.iter().take(4).map(|&c| coach_link(w, c)).collect();
    s.outcome.push(format!(
        "You met {} {}{}{}.",
        met.len(),
        super::noun(met.len(), "coach"),
        if names.is_empty() { String::new() } else { format!(", among them {}", names.join(", ")) },
        if talk { ", and gave a talk the room is still talking about" } else { "" }
    ));
    // NR8: the high school coaches there, on your program's ground (a
    // college seat): the convention's hallway, or the clinic's session and
    // hallway in the state you picked.
    if let Some(prog) = crate::world::ground::standing::seat_program(w) {
        let at = match (t, state) {
            (Trip::Afca, _) => Some(crate::world::ground::scenes::Away::National),
            (Trip::Clinic, Some(st)) => Some(crate::world::ground::scenes::Away::Clinic(st)),
            _ => None,
        };
        if let Some(at) = at {
            let lines = crate::world::ground::scenes::away(w, prog, s, at, talk);
            s.outcome.extend(lines);
        }
    }
    s.end();
}

/// The coaching all-star games (N6): a head coach whose team won big is
/// asked to coach in one (the Senior Bowl's staffs come from the NFL; the
/// East-West Shrine, the NFLPA bowl and state high school all-star games
/// take college and high school coaches).
fn allstar_day(w: &mut World, d: Date) {
    let Some(team) = Team::run(w) else { return };
    let (when, game) = match team.level() {
        Level::Nfl => (w.dates.senior_bowl.add(-30), "the Senior Bowl"),
        Level::College => (w.dates.shrine_bowl.add(-30), "the East-West Shrine Bowl"),
        _ => (w.dates.all_american_bowl.add(-30), "the state all-star game"),
    };
    if d != when || w.folk.network.allstar.iter().any(|x| x.0 == w.year) {
        return;
    }
    let last = super::facts::seasons(w, team, 1);
    let good = last.last().is_some_and(|s| s.wins as f64 >= 0.7 * (s.wins + s.losses).max(1) as f64);
    if !good || super::roll(w, 0xA11, w.year as u64) > 0.5 {
        return;
    }
    let mut s = Scene::new(Kind::JobCall, d, format!("An invitation to coach in {game}"));
    s.a = 1;
    s.stops = false;
    s.team = Some(team);
    s.place = "On the phone".into();
    s.narrate(format!("The game's director calls: after your season, they want you to coach a team in {game}."));
    s.pick(95, "Accept", "Go", "warm", "A week with other staffs and a hundred prospects; your name grows.");
    s.pick(96, "Decline", "Skip", "calm", "Your January stays yours.");
    scene::add(w, s);
}

/// Interest in you from another school or club (N5): when a job opens where
/// someone who knows you works, or where your name fits, a call comes. It
/// costs you with your boss if it gets out.
fn interest_week(w: &mut World, d: Date) {
    let Some(team) = Team::seat(w) else { return };
    // Under an NCAA show-cause order no college calls (infractions lane IF6).
    if team.level() != Level::Nfl && crate::world::infractions::yours::barred(w) {
        return;
    }
    let carousel = match team.level() {
        Level::Nfl => d >= w.dates.black_monday && d <= w.dates.black_monday.add(28),
        _ => d >= w.dates.fbs_regular_end.add(-21) && d <= w.dates.fbs_regular_end.add(21),
    };
    if !carousel || w.folk.scenes.iter().any(|s| s.kind == Kind::JobCall && s.a == 0 && s.date.days_to(d) < 14) {
        return;
    }
    // Open head jobs this cycle: programs whose head coach left this year.
    let open: Vec<Team> = match team.level() {
        Level::Nfl => {
            (0..w.nfl.len()).filter(|&t| w.nfl[t].head_coach.is_none() && Team::Nfl(t) != team).map(Team::Nfl).collect()
        }
        _ => (0..w.programs.len())
            .filter(|&p| {
                w.programs[p].head_coach.is_none()
                    && Team::College(p) != team
                    && w.programs[p].division == crate::world::data::Division::FBS
            })
            .map(Team::College)
            .collect(),
    };
    let Some(&target) =
        open.iter().find(|t| {
            let size = super::facts::job_size(w, **t);
            // Each job reads your name and standing its own way (C10).
            let fits = super::facts::read_by(w, **t) / 20.0 >= 0.15 + 0.6 * size;
            let warm =
                w.folk.network.contacts.iter().any(|x| {
                    x.warmth >= 0.45 && x.coach_id().and_then(|c| super::facts::team_of_coach(w, c)) == Some(**t)
                });
            fits || warm
        })
    else {
        return;
    };
    if super::roll(w, 0x1E7E ^ d.0 as u64, 2) > 0.5 {
        return;
    }
    let mut s = Scene::new(Kind::JobCall, d, format!("{} calls about their opening", target.name(w)));
    s.a = 0;
    s.b = target.key();
    s.stops = false;
    s.team = Some(team);
    s.place = "Your cell phone, a number you don't know".into();
    s.narrate(format!(
        "A search firm working for {} asks if you'd take a call about their head coaching job.",
        target.link(w)
    ));
    s.pick(
        97,
        "\"I'm listening.\"",
        "Listen",
        "calm",
        "Your name goes on their list. If it gets out, your boss and your players hear it.",
    );
    s.pick(
        98,
        "\"I'm happy where I am.\"",
        "Tell it straight",
        "firm",
        "They cross you off. Your boss would like to hear you said it.",
    );
    scene::add(w, s);
    w.folk.network.interest.push((w.year, target, "asked about you".into()));
    if w.folk.network.interest.len() > 30 {
        w.folk.network.interest.remove(0);
    }
}

fn call_answer(w: &mut World, s: &mut Scene, code: u32) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    match code {
        95 => {
            w.folk.network.allstar.push((w.year, s.title.trim_start_matches("An invitation to coach in ").to_string()));
            talks::charge(w, 6.0);
            if let Some(c) = w.career.as_ref().map(|x| x.coach) {
                crate::world::staff::nudge_standing(w, c, 0.15);
                w.coaches[c].renown = (w.coaches[c].name_value() + 0.2).min(20.0);
            }
            // A week with other staffs: new contacts.
            let you = w.career.as_ref().map(|c| c.coach);
            let met: Vec<usize> = w
                .coaches
                .iter()
                .enumerate()
                .filter(|(c, co)| Some(*c) != you && !co.retired && co.job.is_some_and(|j| j.role == Role::HeadCoach))
                .map(|x| x.0)
                .filter(|c| super::roll(w, 0xA12, *c as u64) < 0.01)
                .take(5)
                .collect();
            for c in met {
                add_contact(w, c, 0.2, "coached with you at an all-star game".into());
            }
            s.outcome.push(
                "You'll coach in the game. A week of practice, scouts everywhere, and your name in the program.".into(),
            );
        }
        96 => s.outcome.push("You declined.".into()),
        97 => {
            let leak = super::roll(w, 0x1EA5, w.today.0 as u64) < 0.35;
            s.outcome.push("They have your name.".into());
            if leak {
                let target = s.b;
                let what = w
                    .folk
                    .network
                    .interest
                    .iter()
                    .rev()
                    .find(|x| x.1.key() == target)
                    .map(|x| x.1.name(w))
                    .unwrap_or_default();
                let text = format!("Reports: your name is on {what}'s list.");
                super::post_mine(w, w.today.add(2), Loudness::Medium, false, "media: coaching search", &text);
                super::boss::nudge(w, team, -0.08);
                for i in team.roster(w) {
                    w.people[i].trust = (w.people[i].trust - 0.015).max(0.0);
                }
                s.outcome.push("It got out. Your boss read it in the paper; so did your players.".into());
            }
        }
        _ => {
            super::boss::nudge(w, team, 0.03);
            s.outcome.push("You told them no.".into());
        }
    }
    s.end();
}

// ---------------------------------------------------------------------------
// Favours asked of you (N3).

fn asks_week(w: &mut World, d: Date) {
    if w.folk.scenes.iter().any(|s| s.kind == Kind::ReachOut && s.date.days_to(d) < 21) {
        return;
    }
    // Ground's favors (lane G11b, when switched on): a man you owe calls it
    // in within about a year, ahead of anyone else's ask.
    let debt = crate::world::ground::favors::creditors(w)
        .into_iter()
        .find(|&c| crate::world::ground::favors::calls_in(w, c, d));
    let pick = debt.or_else(|| {
        w.folk
            .network
            .contacts
            .iter()
            .filter(|x| x.warmth >= 0.25)
            .filter_map(|x| x.coach_id())
            .find(|&c| super::roll(w, 0xA5E ^ d.0 as u64, c as u64) < 0.04)
    });
    let Some(c) = pick else { return };
    let what = (super::roll(w, 0xA5F ^ d.0 as u64, c as u64) * 3.0) as u64;
    let seat = Team::seat(w);
    // SK73: your own staff don't call with a kid or a clinic (a kid your
    // assistant likes is his recruit and reaches you on the board; the
    // clinic is your own). The job for a relative stays.
    if what != 0 && super::facts::team_of_coach(w, c).is_some_and(|t| Some(t) == seat) {
        return;
    }
    let mut kid = None;
    if what == 2 {
        // SK74: no kid call at a high school; SK69: only a kid worth it.
        if matches!(seat, Some(Team::High(_))) {
            return;
        }
        let Some(k) = super::tips::ask_kid(w, c) else { return };
        kid = Some(k);
    }
    let mut s = Scene::new(Kind::ReachOut, d, format!("{} calls with a favour", w.coaches[c].name));
    s.a = c as u64;
    s.b = what;
    if let Some((id, cl, how, why)) = kid {
        s.c = id as i64;
        s.f[0] = cl as f32;
        // On what he'll be (lane DL1): 1, and raw today, 2.
        s.f[2] = how as f32;
        s.place = why.unwrap_or_default();
    }
    s.stops = false;
    s.team = seat;
    if debt == Some(c) {
        s.f[3] = 1.0;
    }
    scene::add(w, s);
}

fn ask_open(w: &mut World, s: &mut Scene) {
    if s.b == 3 {
        return super::backchannel::c20_open(w, s);
    }
    let c = s.a as usize;
    s.who.push(Who::Coach(c));
    let name = w.coaches[c].name.clone();
    let line = match s.b {
        0 => {
            "My nephew wants to get into coaching. Any chance you have a graduate assistant spot, or even a volunteer job?"
                .to_string()
        }
        1 => "I'm running our clinic in the spring. Would you come talk for an hour? It'd mean a lot to my guys.".to_string(),
        _ => match crate::world::scouting::place(w, s.c as u32) {
            Some(i) => {
                let p = &w.people[i];
                let at = match p.stage {
                    Stage::College | Stage::Declared => p.college.map_or(String::new(), |c| format!(" at {}", w.program_name(c))),
                    _ => format!(" at {}", w.school_name(p.hs)),
                };
                let claim = super::tips::CLAIMS[(s.f[0] as usize).min(2)];
                let (link, pos) = (player_link(w, i), p.player.position.name());
                if s.f[2] > 0.0 && !s.place.is_empty() {
                    // A projection says why before the claim (lane DL1).
                    format!("I've got a kid, {link}, a {pos}{at}. {} {claim}. Would you look at his film?", s.place)
                } else {
                    let why = if s.place.is_empty() { String::new() } else { format!(" {}", s.place) };
                    format!("I've got a kid, {link}, a {pos}{at}. {claim}.{why} Would you look at his film?")
                }
            }
            None => "I've got a kid I think can play for you. Would you look at his film?".to_string(),
        },
    };
    s.place = "On the phone".into();
    s.narrate(format!("{} calls.", coach_link(w, c)));
    // Calling in what you owe him (Ground's favors).
    let line = if s.f[3] > 0.0 { format!("You owe me one, Coach. {line}") } else { line };
    s.them(&name, line, None);
    let yes = match s.b {
        0 => "\"Of course. Have him call me.\"",
        1 => "\"Of course. I'll be there.\"",
        _ => "\"Of course. Send it over.\"",
    };
    s.pick(85, yes, "Promise", "warm", "Costs some of your week; he owes you one.");
    s.pick(86, "\"I can't right now. I'm sorry.\"", "Tell it straight", "calm", "He understands, mostly.");
}

fn ask_answer(w: &mut World, s: &mut Scene, code: u32) {
    if s.b == 3 {
        return super::backchannel::c20_answer(w, s, code);
    }
    let c = s.a as usize;
    let k = w.folk.network.contacts.iter().position(|x| x.coach_id() == Some(c));
    if code == 85 {
        talks::charge(w, if s.b == 1 { 5.0 } else { 1.0 });
        if let Some(k) = k {
            w.folk.network.contacts[k].shift(1);
            w.folk.network.contacts[k].warmth = (w.folk.network.contacts[k].warmth + 0.08).min(1.0);
        }
        let kid = (s.b == 2).then(|| crate::world::scouting::place(w, s.c as u32)).flatten();
        let words = match s.b {
            0 => "a spot for his nephew".to_string(),
            1 => "a clinic talk".to_string(),
            _ => kid.map_or("a look at his player".to_string(), |i| format!("a look at {}", player_link(w, i))),
        };
        w.folk.network.ledger.push(Favour { date: w.today, coach: c, words, asked: false, other: None });
        if s.b == 1 {
            w.folk.network.clinics += 1;
        }
        trim_ledger(w);
        if s.f[3] > 0.0 {
            s.outcome.push(format!("You said yes to {}. You've paid back what you owed him.", w.coaches[c].name));
        } else {
            s.outcome.push(format!("You said yes to {}. He owes you one.", w.coaches[c].name));
        }
        // C14: the kid is a real kid, and his tape comes to your staff
        // (SK72); he goes on My players on the caller's word (SK71).
        if let Some(i) = kid {
            let id = w.people[i].player.id;
            if let Some(t) = super::tips::from_ask(w, c, id, s.f[0] as u8, s.f[2] as u8) {
                s.outcome.push(t);
            }
            follow_on_word(w, i, c);
        }
    } else {
        if let Some(k) = k {
            w.folk.network.contacts[k].warmth = (w.folk.network.contacts[k].warmth - 0.04).max(0.0);
        }
        s.outcome.push("You said no.".into());
        // A no to a man calling in what you owe him is a broken promise.
        if s.f[3] > 0.0 {
            crate::world::ground::favors::refused(w, c);
            s.outcome.push("He called in what you owed him. He won't forget it.".into());
        }
    }
    s.end();
}

/// SK71: he goes on My players with the caller's word as the reason.
fn follow_on_word(w: &mut World, i: usize, c: usize) {
    let p = &w.people[i];
    let (id, stars) = (p.player.id, p.stars);
    let public = if stars > 0 { format!("{stars}-star") } else { "Unranked".to_string() };
    let why = format!("{}'s word", w.coaches[c].name);
    let d = w.today;
    w.scouting.dept.my_players.retain(|f| f.id != id);
    w.scouting.dept.my_players.push(crate::world::scouting::dept::Followed {
        id,
        since: d,
        why,
        first_read: "Not seen".into(),
        public_then: public,
    });
    if let Some(car) = w.career.as_mut() {
        car.desk.unlisted.retain(|&u| u != id);
        if !car.desk.is_listed(id) {
            car.desk.listed.push(crate::world::desk::Listed { id, since: d, read: (0, 0), stars, how: 3 });
        }
    }
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::Trip => trip_open(w, s),
        Kind::ReachOut => ask_open(w, s),
        _ => {}
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, _picked: &Pick) {
    match s.kind {
        Kind::Trip => trip_answer(w, s, code),
        Kind::ReachOut => ask_answer(w, s, code),
        _ => call_answer(w, s, code),
    }
}

pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    s.handed = Some("nobody".into());
    match s.kind {
        Kind::Trip => s.outcome.push("You didn't go.".into()),
        Kind::ReachOut => {
            let c = s.a as usize;
            // He knows what a first month is.
            if super::calm::waits(w) {
                s.outcome.push("You didn't get to him in your first month. He'll try you again.".into());
                return;
            }
            touch(w, c, -0.05);
            s.outcome.push("You never called him back.".into());
            if s.b != 3 && s.f[3] > 0.0 {
                crate::world::ground::favors::refused(w, c);
            }
        }
        _ => s.outcome.push("You let the call go.".into()),
    }
}

/// Ties cool a little each month without contact (N1).
pub(crate) fn day(w: &mut World, d: Date) {
    if w.seat.is_none() {
        return;
    }
    if !w.folk.network.built {
        build(w);
    }
    if d.day() == 1 {
        let today = w.today;
        // A person on your ground fades in his memory instead (Ground,
        // GR24: `ground::stores`).
        let skip: Vec<bool> =
            w.folk.network.contacts.iter().map(|x| crate::world::ground::stores::fades_in_memory(w, x)).collect();
        for (x, skip) in w.folk.network.contacts.iter_mut().zip(skip) {
            let quiet = x.last.is_none_or(|l| l.days_to(today) > 60);
            if quiet && x.warmth > 0.12 && !skip {
                x.warmth -= 0.01;
            }
        }
    }
    trips_day(w, d);
    allstar_day(w, d);
    if d.weekday() == Weekday::Tue {
        interest_week(w, d);
        asks_week(w, d);
    }
    if d.weekday() == Weekday::Wed {
        super::tips::week(w, d);
    }
    super::tips::settle(w, d);
}
