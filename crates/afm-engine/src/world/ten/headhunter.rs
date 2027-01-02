//! The Headhunter (modelled on Shane Beamer): he wins players from bigger
//! names. Two abilities, both his from the first day, each better twice.
//!
//! **First Call.** Good players want to play for him before he has called.
//! College: 3- and 4-stars from his school's state and the states around it
//! (then the whole country) weigh his program by `sizes::FIRST_CALL` more,
//! recruits (`lean`) and transfers (`transfer_lean`), and a few call him
//! every Monday (`callers`). NFL: good starters other clubs let go (then the
//! ones whose deals run out) weigh his offer more (`offer_lean`). It only
//! ever adds: a man who wants him anyway loses nothing. With the second
//! upgrade each one who comes brings a teammate (`brings`), and once a year
//! a star on another club asks to be traded to him (`star_asks`).
//!
//! **Not Signed Yet.** A yes to somebody else doesn't stop him until the man
//! has signed. When something goes wrong there (`Shake`: a coach leaves, or
//! another man comes in at his position) he listens: most of his word to
//! that school no longer counts against you (`lean`), and in the NFL your
//! offer may trail the one he said yes to (`sways`). The first upgrade makes
//! every one of them listen, the second gives you one yes on the spot a year
//! (`on_the_spot`).
//!
//! `Hunter` keeps what the two have won you; the upgrades are read from it
//! (`Hunter::first`, `Hunter::second`), never stored. Every size is in
//! `sizes.rs`.

use super::archetype::{Archetype, Gift, Kind, Step};
use super::sizes;
use crate::calendar::{Date, Weekday};
use crate::positions::Position;
use crate::same::Same;
use crate::text::lower_first;
use crate::world::coach::{Employer, Group, Role};
use crate::world::desk::Head;
use crate::world::ground::leads;
use crate::world::season::key_uniform;
use crate::world::{Person, Stage, World, geo, recruiting};

/// A man First Call brought you.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Came {
    pub id: u32,
    pub year: i32,
    /// The all-conference seasons he had already.
    pub had: u32,
    /// He became an all-conference player or a Pro Bowler since.
    pub made: bool,
}

/// Something that went wrong at another team, for the men who said yes to
/// it: a coach left, or a man came in at a position.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Shake {
    pub college: bool,
    pub team: u16,
    /// The position group a new man came in at, or whose coach left; none
    /// when the head coach did.
    pub at: Option<At>,
    pub day: Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum At {
    /// Another man came in at this position.
    Spot(Position),
    /// The coach of this group left.
    Room(Group),
    /// The coordinator of the offense (or the defense) left.
    Side(bool),
}

/// One thing the abilities did, for your page's log.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    pub day: Date,
    pub did: Did,
    /// The man it is about; 0 for an upgrade.
    pub id: u32,
    /// The school (or club) he had said yes to, when he turned from one.
    #[serde(default)]
    pub from: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Did {
    /// He called you himself.
    Called,
    /// A man you won is bringing him.
    Mate,
    /// He gave you his word (or agreed with you) after a yes elsewhere.
    Turned,
    /// First Call's man signed with you.
    Came,
    /// You won him from another yes and he signed.
    Won,
    /// He became an all-conference player or a Pro Bowler.
    Star,
    /// A star asked to be traded to you.
    Asked,
    /// He said yes on the spot.
    Spot,
    /// An ability got better: which one (0 First Call, 1 Not Signed Yet) and
    /// to which step.
    Better(u8, u8),
}

/// What the two abilities have won you.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Hunter {
    /// First Call's men.
    pub came: Vec<Came>,
    /// The men you won after a yes to somebody else, and whether he was a
    /// five-star or a Pro Bowler.
    pub won: Vec<(u32, bool)>,
    /// Turned to you and not signed yet.
    pub turned: Vec<u32>,
    /// What went wrong elsewhere, a year back.
    pub shakes: Vec<Shake>,
    /// The men who called you already.
    pub called: Vec<u32>,
    /// The teammates your men bring: (the teammate, who brings him).
    pub mates: Vec<(u32, u32)>,
    /// The man who said yes on the spot, and the season.
    pub spot: Option<(i32, u32)>,
    /// The star who asked to come to you, and the season.
    pub star: Option<(i32, u32)>,
    /// The upgrades you have been told about.
    pub told: [u8; 2],
    /// What happened, oldest first. A career from before the log starts it
    /// empty.
    pub log: Vec<Entry>,
}

impl Hunter {
    pub fn made(&self) -> usize {
        self.came.iter().filter(|c| c.made).count()
    }

    /// First Call's upgrades: 0, 1 or 2.
    pub fn first(&self) -> u8 {
        match () {
            _ if self.came.len() < sizes::CAME => 0,
            _ if self.made() < sizes::MADE => 1,
            _ => 2,
        }
    }

    /// Not Signed Yet's upgrades: 0, 1 or 2.
    pub fn second(&self) -> u8 {
        match () {
            _ if self.won.len() < sizes::WON => 0,
            _ if !self.won.iter().any(|x| x.1) => 1,
            _ => 2,
        }
    }

    /// How far each ability's next upgrade is, for the screens: what counts,
    /// how many you have and how many it takes. None once you have both.
    pub fn next(&self) -> [Option<(usize, usize)>; 2] {
        let first = match self.first() {
            0 => Some((self.came.len(), sizes::CAME)),
            1 => Some((self.made(), sizes::MADE)),
            _ => None,
        };
        let second = match self.second() {
            0 => Some((self.won.len(), sizes::WON)),
            1 => Some((0, 1)),
            _ => None,
        };
        [first, second]
    }
}

/// Where a Headhunter works today.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seat {
    College(usize),
    Nfl(usize),
}

/// Your two abilities where you hold a job in college or the NFL (a high
/// school has nobody to recruit: they wait), and your job's role.
fn seat(w: &World) -> Option<(Seat, Role, &Hunter)> {
    let c = w.career.as_ref()?;
    if c.you.path.archetype != Some(Archetype::Headhunter) {
        return None;
    }
    let job = w.coaches.get(c.coach)?.job?;
    let at = match job.employer {
        Employer::College(j) => Seat::College(j),
        Employer::Nfl(t) => Seat::Nfl(t),
        _ => return None,
    };
    Some((at, job.role, &c.you.path.hunter))
}

fn hunter(w: &mut World) -> Option<&mut Hunter> {
    w.career.as_mut().map(|c| &mut c.you.path.hunter)
}

/// Writes a line in the log.
fn note(w: &mut World, did: Did, id: u32, from: Option<u16>) {
    let day = w.today;
    if let Some(h) = hunter(w) {
        h.log.push(Entry { day, did, id, from });
    }
}

/// The men your job is about: everybody for a head coach, your own side or
/// room for an assistant.
fn mine(role: Role, pos: Position) -> bool {
    let g = Group::of(pos);
    match role {
        Role::HeadCoach => true,
        Role::PositionCoach(x) => x == g,
        _ => g != Group::Specialists && role.offense() == Some(g.offense()),
    }
}

/// The program your abilities work for.
pub(crate) fn program(w: &World) -> Option<usize> {
    seat(w).and_then(|s| match s.0 {
        Seat::College(j) => Some(j),
        Seat::Nfl(_) => None,
    })
}

/// The club your abilities work for.
pub(crate) fn club(w: &World) -> Option<usize> {
    seat(w).and_then(|s| match s.0 {
        Seat::Nfl(t) => Some(t),
        Seat::College(_) => None,
    })
}

// ---- First Call --------------------------------------------------------------------------------

/// The states around each state.
const AROUND: [(&str, &str); 51] = [
    ("AL", "FL GA MS TN"),
    ("AK", "WA"),
    ("AZ", "CA CO NM NV UT"),
    ("AR", "LA MO MS OK TN TX"),
    ("CA", "AZ NV OR"),
    ("CO", "AZ KS NE NM OK UT WY"),
    ("CT", "MA NY RI"),
    ("DE", "MD NJ PA"),
    ("DC", "MD VA"),
    ("FL", "AL GA"),
    ("GA", "AL FL NC SC TN"),
    ("HI", "CA"),
    ("ID", "MT NV OR UT WA WY"),
    ("IL", "IA IN KY MO WI"),
    ("IN", "IL KY MI OH"),
    ("IA", "IL MN MO NE SD WI"),
    ("KS", "CO MO NE OK"),
    ("KY", "IL IN MO OH TN VA WV"),
    ("LA", "AR MS TX"),
    ("ME", "NH"),
    ("MD", "DC DE PA VA WV"),
    ("MA", "CT NH NY RI VT"),
    ("MI", "IN OH WI"),
    ("MN", "IA ND SD WI"),
    ("MS", "AL AR LA TN"),
    ("MO", "AR IA IL KS KY NE OK TN"),
    ("MT", "ID ND SD WY"),
    ("NE", "CO IA KS MO SD WY"),
    ("NV", "AZ CA ID OR UT"),
    ("NH", "MA ME VT"),
    ("NJ", "DE NY PA"),
    ("NM", "AZ CO OK TX UT"),
    ("NY", "CT MA NJ PA VT"),
    ("NC", "GA SC TN VA"),
    ("ND", "MN MT SD"),
    ("OH", "IN KY MI PA WV"),
    ("OK", "AR CO KS MO NM TX"),
    ("OR", "CA ID NV WA"),
    ("PA", "DE MD NJ NY OH WV"),
    ("RI", "CT MA"),
    ("SC", "GA NC"),
    ("SD", "IA MN MT ND NE WY"),
    ("TN", "AL AR GA KY MO MS NC VA"),
    ("TX", "AR LA NM OK"),
    ("UT", "AZ CO ID NM NV WY"),
    ("VT", "MA NH NY"),
    ("VA", "DC KY MD NC TN WV"),
    ("WA", "ID OR"),
    ("WV", "KY MD OH PA VA"),
    ("WI", "IA IL MI MN"),
    ("WY", "CO ID MT NE SD UT"),
];

/// Whether `state` is `home` or one of the states around it.
pub fn near(home: &str, state: &str) -> bool {
    home == state || AROUND.iter().find(|x| x.0 == home).is_some_and(|x| x.1.split(' ').any(|s| s == state))
}

/// Whether First Call reaches a recruit or a transfer for your program `j`:
/// a 3- or 4-star, from your school's state and the states around it, or
/// from anywhere after the first upgrade.
fn reaches(w: &World, h: &Hunter, role: Role, j: usize, p: &Person) -> bool {
    let code = |s: usize| w.states.get(s).map_or("", |x| x.code.as_str());
    matches!(recruiting::recruiting_stars(p), 3 | 4)
        && mine(role, p.player.position)
        && (h.first() >= 1 || near(code(w.programs[j].state), code(p.home_state)))
}

/// What the two abilities add to your program `j` for a recruit, in appeal
/// points; 0 for every other school. `word` is what his word to the school
/// he committed to weighs with him (0 when he has given none).
pub(crate) fn lean(w: &World, p: &Person, j: usize, word: f64) -> f64 {
    let Some((Seat::College(q), role, h)) = seat(w) else { return 0.0 };
    if q != j {
        return 0.0;
    }
    let mut u = brought(h, p.player.id);
    if reaches(w, h, role, j, p) {
        u += sizes::tried("FIRST_CALL", sizes::FIRST_CALL);
    }
    if h.spot.is_some_and(|s| s.1 == p.player.id) {
        u += sizes::ON_THE_SPOT;
    }
    if word > 0.0 && listens_there(h, role, p, j) {
        u += sizes::tried("LISTENS", sizes::LISTENS) * word;
    }
    u
}

/// What First Call and a teammate add for a man in the portal.
pub(crate) fn transfer_lean(w: &World, p: &Person, j: usize) -> f64 {
    let Some((Seat::College(q), role, h)) = seat(w) else { return 0.0 };
    if q != j {
        return 0.0;
    }
    brought(h, p.player.id)
        + if reaches(w, h, role, j, p) { sizes::tried("FIRST_CALL", sizes::FIRST_CALL) } else { 0.0 }
}

fn brought(h: &Hunter, id: u32) -> f64 {
    if h.mates.iter().any(|m| m.0 == id) { sizes::tried("BRINGS", sizes::BRINGS) } else { 0.0 }
}

/// Whether First Call reaches this pro: a man who started last season and
/// is free, let go by his club; after the first upgrade one whose deal ran
/// out too.
fn reaches_pro(w: &World, h: &Hunter, role: Role, p: &Person) -> bool {
    let Some(c) = p.pro.as_ref() else { return false };
    let started = c
        .seasons
        .iter()
        .rev()
        .find(|s| s.games > 0)
        .is_some_and(|s| s.starts >= sizes::GOOD_STARTS && s.year >= w.year - 1);
    started && mine(role, p.player.position) && (h.first() >= 1 || c.team.is_none() && !c.expired)
}

/// What First Call adds to your club `t`'s offer in his eyes, as a share.
pub(crate) fn offer_lean(w: &World, i: usize, t: usize) -> f64 {
    match seat(w) {
        Some((Seat::Nfl(u), role, h)) if u == t && reaches_pro(w, h, role, &w.people[i]) => {
            sizes::tried("FIRST_CALL_NFL", sizes::FIRST_CALL_NFL)
        }
        _ => 0.0,
    }
}

// ---- Not Signed Yet ----------------------------------------------------------------------------

/// What went wrong at a team after the day a man said yes to it. The day
/// itself doesn't count: his own yes is a new man at his position.
pub(crate) fn shaken(h: &Hunter, college: bool, team: usize, pos: Position, since: Date) -> Option<&Shake> {
    let g = Group::of(pos);
    h.shakes.iter().rev().find(|s| {
        s.college == college
            && s.team as usize == team
            && s.day > since
            && match s.at {
                None => true,
                Some(At::Spot(x)) => x == pos,
                Some(At::Room(x)) => x == g,
                Some(At::Side(off)) => g != Group::Specialists && g.offense() == off,
            }
    })
}

fn listens_there(h: &Hunter, role: Role, p: &Person, j: usize) -> bool {
    let Some((q, since, _)) = p.cal.commit.filter(|c| c.0 != j) else { return false };
    p.cal.signed.is_none()
        && mine(role, p.player.position)
        && (h.second() >= 1 || shaken(h, true, q, p.player.position, since).is_some())
}

/// What the market adds to your offer (`score`) to a pro who has agreed with
/// another club and not signed: he takes yours when it trails by less than
/// this. Only a real offer counts, one he would sign on its own.
pub(crate) fn sways(w: &World, i: usize, t: usize, score: f64) -> f64 {
    let Some((Seat::Nfl(u), role, h)) = seat(w) else { return 0.0 };
    let Some(held) = w.market.pending.iter().find(|x| x.person == i && x.offer.team != t) else { return 0.0 };
    let pos = w.people[i].player.position;
    let day = w.today.add(-14);
    let listens = h.second() >= 1 || shaken(h, false, held.offer.team, pos, day).is_some();
    if u == t && score >= 0.85 && mine(role, pos) && listens {
        sizes::tried("LISTENS_NFL", sizes::LISTENS_NFL)
    } else {
        0.0
    }
}

/// Notes what went wrong at a team, while you are one who hears of it.
fn shake(w: &mut World, college: bool, team: usize, at: Option<At>) {
    let Some((seat, ..)) = seat(w) else { return };
    if seat == (if college { Seat::College(team) } else { Seat::Nfl(team) }) {
        return;
    }
    let day = w.today;
    let Some(h) = hunter(w) else { return };
    let team = team as u16;
    if let Some(s) = h.shakes.iter_mut().find(|s| s.college == college && s.team == team && s.at == at) {
        s.day = day;
    } else {
        h.shakes.push(Shake { college, team, at, day });
    }
}

/// A coach leaves his job (`staff::leave`), whatever the reason.
pub(crate) fn coach_left(w: &mut World, employer: Employer, role: Role) {
    let at = match role {
        Role::HeadCoach => None,
        Role::PositionCoach(g) => Some(At::Room(g)),
        r => Some(At::Side(r.offense() == Some(true))),
    };
    match employer {
        Employer::College(j) => shake(w, true, j, at),
        Employer::Nfl(t) => shake(w, false, t, at),
        _ => {}
    }
}

/// A recruit gives his word to program `j` (`recruiting::commit_now`, once
/// it stands); `was` the school he had given it to before.
pub(crate) fn committed(w: &mut World, i: usize, j: usize, was: Option<usize>) {
    if seat(w).is_none() {
        return;
    }
    let id = w.people[i].player.id;
    let pos = w.people[i].player.position;
    shake(w, true, j, Some(At::Spot(pos)));
    let yours = program(w) == Some(j);
    if yours && let Some(q) = was.filter(|&q| q != j) {
        note(w, Did::Turned, id, Some(q as u16));
    }
    if let Some(h) = hunter(w) {
        if yours && was.is_some_and(|q| q != j) {
            h.turned.push(id);
        }
        if !yours {
            h.turned.retain(|&x| x != id);
        }
    }
    if yours {
        brings(w, i, j);
    }
}

/// A man in the portal joins program `j`.
pub(crate) fn landed(w: &mut World, i: usize, j: usize) {
    let pos = w.people[i].player.position;
    shake(w, true, j, Some(At::Spot(pos)));
    if program(w) == Some(j) {
        joined(w, i);
        brings(w, i, j);
    }
}

/// A pro signs with club `t` (`market::sign_offer`, before his free agency
/// is off his record); `was` the club he had agreed with.
pub(crate) fn signed(w: &mut World, i: usize, t: usize) {
    let pos = w.people[i].player.position;
    shake(w, false, t, Some(At::Spot(pos)));
    if club(w) == Some(t) && w.people[i].pro.as_ref().is_some_and(|c| c.team != Some(t)) {
        joined(w, i);
    }
}

/// A pro who had agreed with another club takes yours instead.
pub(crate) fn turned(w: &mut World, i: usize, t: usize) {
    let id = w.people[i].player.id;
    let yours = club(w) == Some(t);
    if yours {
        let from = w.market.pending.iter().find(|x| x.person == i && x.offer.team != t).map(|x| x.offer.team as u16);
        note(w, Did::Turned, id, from);
    }
    let Some(h) = hunter(w) else { return };
    h.turned.retain(|&x| x != id);
    if yours {
        h.turned.push(id);
    }
}

fn pro_bowler(p: &Person) -> bool {
    p.pro.as_ref().is_some_and(|c| c.seasons.iter().any(|s| s.pro_bowl || s.all_pro > 0))
}

fn conference_honors(w: &World, id: u32) -> u32 {
    w.stats.honors.get(&id).map_or(0, |h| h.all_conference)
}

/// A man signs with you: he counts for the ability that brought him.
fn joined(w: &mut World, i: usize) {
    let Some((at, role, h)) = seat(w) else { return };
    let p = &w.people[i];
    let id = p.player.id;
    let first = match at {
        Seat::College(j) => reaches(w, h, role, j, p),
        Seat::Nfl(_) => reaches_pro(w, h, role, p),
    } && !h.came.iter().any(|c| c.id == id);
    let turned = h.turned.contains(&id) && !h.won.iter().any(|x| x.0 == id);
    let big = match at {
        Seat::College(_) => recruiting::recruiting_stars(p) >= 5,
        Seat::Nfl(_) => pro_bowler(p),
    };
    let (year, had) = (w.year, conference_honors(w, id));
    let Some(h) = hunter(w) else { return };
    if first {
        h.came.push(Came { id, year, had, made: false });
    }
    if turned {
        h.won.push((id, big));
    }
    h.turned.retain(|&x| x != id);
    if first {
        note(w, Did::Came, id, None);
    }
    if turned {
        note(w, Did::Won, id, None);
    }
}

// ---- Every Monday ------------------------------------------------------------------------------

/// The week behind you: who signed, who became a star, who calls, and the
/// upgrades you have earned.
pub(crate) fn day(w: &mut World, d: Date) {
    if d.weekday() != Weekday::Mon || seat(w).is_none() {
        return;
    }
    if let Some(j) = program(w) {
        let ids: Vec<usize> = w
            .people
            .iter()
            .enumerate()
            .filter(|(_, p)| p.cal.signed.is_some_and(|s| s.program == j && !s.walk_on && s.date.days_to(d) <= 8))
            .map(|(i, _)| i)
            .collect();
        for i in ids {
            joined(w, i);
        }
    }
    stars(w);
    upgrades(w, d);
    match seat(w).map(|s| s.0) {
        Some(Seat::College(j)) => callers(w, j, d),
        Some(Seat::Nfl(t)) => {
            callers_pro(w, d);
            star_asks(w, t, d);
        }
        None => {}
    }
    if let Some(h) = hunter(w) {
        h.shakes.retain(|s| s.day.days_to(d) <= 400);
    }
}

/// Which of the men First Call brought you became all-conference players or
/// Pro Bowlers since.
fn stars(w: &mut World) {
    let Some((.., h)) = seat(w) else { return };
    let made: Vec<usize> = h
        .came
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            !c.made
                && (conference_honors(w, c.id) > c.had
                    || crate::world::scouting::place(w, c.id).is_some_and(|i| {
                        w.people[i].pro.as_ref().is_some_and(|x| {
                            x.seasons.iter().any(|s| s.year >= c.year && (s.pro_bowl || s.all_pro > 0))
                        })
                    }))
        })
        .map(|(k, _)| k)
        .collect();
    let day = w.today;
    if let Some(h) = hunter(w) {
        for k in made {
            h.came[k].made = true;
            h.log.push(Entry { day, did: Did::Star, id: h.came[k].id, from: None });
        }
    }
}

/// Tells you the week an ability gets better.
fn upgrades(w: &mut World, d: Date) {
    let Some((at, _, h)) = seat(w) else { return };
    let now = [h.first(), h.second()];
    let told = h.told;
    if now == told {
        return;
    }
    for (k, gift) in KIND.gifts.iter().enumerate() {
        if now[k] <= told[k] {
            continue;
        }
        let step = &gift.steps[now[k] as usize];
        let (what, earned) = match at {
            Seat::College(_) => (step.college, step.earn_college),
            Seat::Nfl(_) => (step.nfl, step.earn_nfl),
        };
        let mut m = crate::world::storylines::credit::mail(
            w,
            &format!("ten{}{}", gift.key, now[k]),
            Head::Email,
            "Your career".into(),
            "Coach development".into(),
            format!("{} just got better", gift.name),
        );
        m.body = vec![format!("You earned it: {}", lower_first(earned)), format!("From today: {}", lower_first(what))];
        m.date = d;
        crate::world::storylines::credit::send(w, m);
        note(w, Did::Better(k as u8, now[k]), 0, None);
    }
    if let Some(h) = hunter(w) {
        h.told = now;
    }
}

const SALT: u64 = 0x7E4_CA11_0000_0000;

/// The recruits who call you this week: 3- and 4-stars First Call reaches,
/// of the next two classes, who are free and whom you haven't heard from.
/// Each is a lead of yours, and he is yours to work from his first word.
fn callers(w: &mut World, j: usize, d: Date) {
    let Some((_, role, h)) = seat(w) else { return };
    let next = recruiting::next_class(w);
    let key = w.options.seed as u64 ^ SALT ^ d.0 as u64;
    let mut men: Vec<(f64, usize)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            p.stage == Stage::HighSchool
                && (next..next + 2).contains(&p.class_of)
                && p.cal.signed.is_none()
                && p.cal.commit.is_none()
                && !p.cal.offers.contains(&j)
                && reaches(w, h, role, j, p)
                && recruiting::can_admit(&w.programs[j], p)
                && h.called.binary_search(&p.player.id).is_err()
        })
        // The class that signs next calls first.
        .map(|(i, p)| (key_uniform(key, p.player.id as u64) + if p.class_of == next { 0.0 } else { 0.5 }, i))
        .collect();
    men.sort_by(|a, b| a.0.same_cmp(&b.0).then(a.1.cmp(&b.1)));
    men.truncate(sizes::CALLS_A_WEEK);
    if men.is_empty() {
        return;
    }
    let mut lines = Vec::new();
    let mut ids = Vec::new();
    for &(_, i) in &men {
        let p = &w.people[i];
        let id = p.player.id;
        let state = w.states.get(p.home_state).map_or("", |s| s.code.as_str());
        let school = w.school_name(p.hs).to_string();
        let stars = recruiting::recruiting_stars(p);
        let link = crate::world::folk::player_link(w, i);
        let class = leads::class_name(w, p.class_of);
        lines.push(format!("{link} ({}, {stars} stars, {school}, {state}, {class})", p.player.position));
        ids.push(id);
        if leads::seat(w) == Some(j) {
            let (tall, _) = crate::world::scouting::file::listed(&w.people[i].player);
            let lead = leads::Lead {
                kid: id,
                since: d,
                how: leads::How::Rang,
                from: None,
                tipper: None,
                man: leads::man_for(w, j, i),
                level: 0,
                said: "He called you himself. He wants to play for you.".into(),
                height: Some(tall as f32),
                forty: None,
                clock: None,
                claim: None,
                projected: false,
                news: Vec::new(),
                word: None,
                dropped: false,
                closed: None,
                again: None,
            };
            leads::add(w, lead);
        }
    }
    let n = lines.len();
    let subject = match n {
        1 => "A player called you himself".to_string(),
        _ => format!("{n} players called you themselves"),
    };
    let open = if n == 1 {
        "He didn't wait for us to call. He wants to play for you:"
    } else {
        "They didn't wait for us to call. They want to play for you:"
    };
    for &id in &ids {
        note(w, Did::Called, id, None);
    }
    send(w, d, "calls", subject, open, lines, ids);
}

fn send(w: &mut World, d: Date, tag: &str, subject: String, open: &str, lines: Vec<String>, ids: Vec<u32>) {
    if let Some(h) = hunter(w) {
        for &id in &ids {
            if let Err(k) = h.called.binary_search(&id) {
                h.called.insert(k, id);
            }
        }
    }
    let mut m = crate::world::storylines::credit::mail(
        w,
        &format!("ten{tag}{}", d.0),
        Head::Email,
        "First Call".into(),
        "Players who called you".into(),
        subject,
    );
    m.body = std::iter::once(open.to_string()).chain(lines).collect();
    m.about = ids.first().map(|&id| (0, id));
    m.count = ids.len() as u32;
    m.ids = ids;
    crate::world::storylines::credit::send(w, m);
}

/// The good starters on the market who want to play for you, the week they
/// come free.
fn callers_pro(w: &mut World, d: Date) {
    let Some((Seat::Nfl(t), role, h)) = seat(w) else { return };
    let mut men: Vec<(f64, usize)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            p.stage == Stage::Pro
                && h.called.binary_search(&p.player.id).is_err()
                && p.pro.as_ref().is_some_and(|c| c.teams.last() != Some(&t))
                && reaches_pro(w, h, role, p)
                && crate::world::front_office::nfl::negotiable(w, *i)
                    == Some(crate::world::front_office::nfl::TalkKind::FreeAgent)
        })
        .map(|(i, _)| (crate::world::pro::market::consensus(w, i), i))
        .collect();
    men.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    men.truncate(2 * sizes::CALLS_A_WEEK);
    if men.is_empty() {
        return;
    }
    let mut lines = Vec::new();
    let mut ids = Vec::new();
    for &(_, i) in &men {
        let p = &w.people[i];
        let c = p.pro.as_ref().expect("a pro");
        let from = c.teams.last().map_or(String::new(), |&x| format!(", from the {}", w.nfl[x].name));
        lines.push(format!("{} ({}{from})", crate::world::folk::player_link(w, i), p.player.position));
        ids.push(p.player.id);
    }
    let n = lines.len();
    let subject = match n {
        1 => "A starter wants to play for you".to_string(),
        _ => format!("{n} starters want to play for you"),
    };
    for &id in &ids {
        note(w, Did::Called, id, None);
    }
    send(w, d, "calls", subject, "Their agents called you first. They want to play for you:", lines, ids);
}

/// First Call's second upgrade, college: the man who comes to you brings a
/// teammate, the best one at his high school who is still free, else the
/// best who lives near him (they play 7-on-7 together), a five-star too.
fn brings(w: &mut World, i: usize, j: usize) {
    let Some((_, role, h)) = seat(w) else { return };
    let p = &w.people[i];
    let id = p.player.id;
    if h.first() < 2 || !reaches(w, h, role, j, p) || h.mates.iter().any(|m| m.1 == id) {
        return;
    }
    let next = recruiting::next_class(w);
    let home = |q: &Person| recruiting::home_place(&w.high_schools, q.hs, q.home_state);
    let here = home(p);
    let best = w
        .people
        .iter()
        .enumerate()
        .filter(|(k, q)| {
            *k != i
                && q.stage == Stage::HighSchool
                && (next..next + 2).contains(&q.class_of)
                && q.cal.signed.is_none()
                && q.cal.commit.is_none_or(|c| c.0 != j)
                && recruiting::recruiting_stars(q) >= 3
                && recruiting::can_admit(&w.programs[j], q)
                && !h.mates.iter().any(|m| m.0 == q.player.id)
                && (q.hs == p.hs || geo::miles_between(here, home(q)) <= sizes::TEAMMATE_MILES)
        })
        .max_by_key(|(k, q)| (q.hs == p.hs, recruiting::recruiting_stars(q), std::cmp::Reverse(*k)))
        .map(|(k, q)| (k, q.player.id, q.hs == p.hs));
    let Some((k, mate, school)) = best else { return };
    let (a, b) = (crate::world::folk::player_link(w, i), crate::world::folk::player_link(w, k));
    let stars = recruiting::recruiting_stars(&w.people[k]);
    let pos = w.people[k].player.position;
    let how = if school { "his teammate" } else { "his 7-on-7 teammate" };
    let line = format!("{a} is bringing {how} {b} ({pos}, {stars} stars). He is telling him to come play for you.");
    if let Some(h) = hunter(w) {
        h.mates.push((mate, id));
    }
    note(w, Did::Mate, mate, None);
    let d = w.today;
    send(w, d, &format!("mate{mate}"), "He's bringing a teammate".into(), &line, Vec::new(), vec![mate]);
}

/// First Call's second upgrade, NFL: once a season, while trades can be
/// made, a star asks his club to trade him to you: a Pro Bowler of the last
/// two seasons, the one with the most reasons to go. His club listens to
/// you, and he goes nowhere else.
fn star_asks(w: &mut World, t: usize, d: Date) {
    let Some((_, role, h)) = seat(w) else { return };
    if h.first() < 2 || h.star.is_some_and(|s| s.0 == w.year) || !crate::world::front_office::deals::window_open(w) {
        return;
    }
    let year = w.year;
    let best = crate::world::pro::asks::cases(w)
        .into_iter()
        .filter(|&(club, i, _, _)| {
            let p = &w.people[i];
            club != t
                && mine(role, p.player.position)
                && p.pro
                    .as_ref()
                    .is_some_and(|c| c.seasons.iter().any(|s| s.year >= year - 2 && (s.pro_bowl || s.all_pro > 0)))
                && crate::world::pro::asks::plays_there(w, t, i)
        })
        .max_by(|a, b| a.2.push.same_cmp(&b.2.push).then(b.1.cmp(&a.1)));
    let Some((club, i, case, _)) = best else { return };
    let id = w.people[i].player.id;
    crate::world::pro::asks::for_you(w, i, d, case.why);
    if let Some(h) = hunter(w) {
        h.star = Some((year, id));
    }
    note(w, Did::Asked, id, None);
    let line = format!(
        "{} ({}) asked the {} to trade him to you. They will listen to your offer, and he goes nowhere else.",
        crate::world::folk::player_link(w, i),
        w.people[i].player.position,
        w.nfl[club].name
    );
    send(w, d, "star", "A star wants to be traded to you".into(), &line, Vec::new(), vec![id]);
}

/// The club a star asked to be traded to, while his request is open.
pub(crate) fn asked_for(w: &World, i: usize) -> Option<usize> {
    let (Seat::Nfl(t), _, h) = seat(w)? else { return None };
    let open = w.people[i].pro.as_ref().and_then(|c| c.open_ask()).is_some();
    h.star.filter(|s| open && s.0 == w.year && s.1 == w.people[i].player.id).map(|_| t)
}

// ---- One yes on the spot a year ----------------------------------------------------------------

/// Why this man can't say yes on the spot today, or Ok.
pub fn spot_open(w: &World, id: u32) -> Result<(), String> {
    let (at, role, h) = seat(w).ok_or("Only a Headhunter with a college or NFL job can ask for that.")?;
    if h.second() < 2 {
        return Err("Not Signed Yet has to get better twice first.".into());
    }
    if let Some((year, _)) = h.spot
        && year == w.year
    {
        return Err("You had your yes on the spot this season.".into());
    }
    let i = crate::world::front_office::index_of(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if !mine(role, p.player.position) {
        return Err("He isn't one of the players your job is about.".into());
    }
    match at {
        Seat::College(j) => crate::world::front_office::college::spot_open(w, j, i),
        Seat::Nfl(_) => crate::world::front_office::nfl::spot_open(w, i),
    }
}

/// He says yes on the spot.
pub fn on_the_spot(w: &mut World, id: u32) -> Result<String, String> {
    spot_open(w, id)?;
    let year = w.year;
    let college = program(w);
    let before = hunter(w).and_then(|h| h.spot.replace((year, id)));
    let said = match college {
        Some(j) => crate::world::front_office::college::spot_yes(w, j, id),
        None => crate::world::front_office::nfl::spot_yes(w, id),
    };
    if said.is_err()
        && let Some(h) = hunter(w)
    {
        h.spot = before;
    }
    if said.is_ok() {
        note(w, Did::Spot, id, None);
    }
    said
}

/// What the two abilities do with this man today, in plain words, for his
/// file; empty when neither touches him.
pub fn words(w: &World, i: usize) -> Vec<String> {
    let Some((at, role, h)) = seat(w) else { return Vec::new() };
    let p = &w.people[i];
    let mut out = Vec::new();
    match at {
        Seat::College(j) if p.cal.signed.is_none() && p.college != Some(j) => {
            if p.stage != Stage::HighSchool && p.cal.portal.is_none() {
                return out;
            }
            if reaches(w, h, role, j, p) {
                out.push("First Call: he wants to play for you before anybody has called him.".into());
            }
            if let Some(m) = h.mates.iter().find(|m| m.0 == p.player.id) {
                let who =
                    crate::world::scouting::place(w, m.1).map_or("A teammate".into(), |k| w.people[k].name.clone());
                out.push(format!("First Call: {who} is bringing him to you."));
            }
            if let Some(c) = p.cal.commit.filter(|c| c.0 != j) {
                let there = w.program_name(c.0);
                if listens_there(h, role, p, j) {
                    let why = match shaken(h, true, c.0, p.player.position, c.1).map(|s| s.at) {
                        Some(None) => "the head coach left",
                        Some(Some(At::Spot(_))) => "another man at his position said yes there too",
                        Some(Some(At::Room(_))) => "his position coach left",
                        Some(Some(At::Side(_))) => "his coordinator left",
                        None => "he hasn't signed",
                    };
                    out.push(format!("Not Signed Yet: he said yes to {there}, but he listens to you: {why}."));
                } else if mine(role, p.player.position) {
                    out.push(format!(
                        "Not Signed Yet: he said yes to {there}. He listens once something goes wrong there."
                    ));
                }
            }
        }
        Seat::Nfl(t) if p.stage == Stage::Pro => {
            let team = p.pro.as_ref().and_then(|c| c.team);
            let free = crate::world::front_office::nfl::negotiable(w, i)
                == Some(crate::world::front_office::nfl::TalkKind::FreeAgent);
            if team != Some(t) && free && reaches_pro(w, h, role, p) {
                out.push("First Call: he wants to play for you.".into());
            }
            if asked_for(w, i) == Some(t) && team != Some(t) {
                out.push("First Call: he asked his club to trade him to you.".into());
            }
            if let Some(x) = w.market.pending.iter().find(|x| x.person == i && x.offer.team != t) {
                let club = w.nfl[x.offer.team].name;
                out.push(if sways(w, i, t, 1.0) > 0.0 {
                    format!("Not Signed Yet: he said yes to the {club}, but he listens to you until he signs.")
                } else {
                    format!("Not Signed Yet: he said yes to the {club}. He listens once something goes wrong there.")
                });
            }
        }
        _ => {}
    }
    out
}

// ---- At work now -------------------------------------------------------------------------------

/// A man the abilities have a hand in today, for your page.
#[derive(Clone, Debug)]
pub struct Live {
    pub i: usize,
    /// 0 for a pro.
    pub stars: u8,
    /// He is on your file: you offered him, or he called, or a man of yours
    /// is bringing him.
    pub yours: bool,
    /// Why he listens (Not Signed Yet only).
    pub why: Option<&'static str>,
}

/// What the abilities are doing today.
#[derive(Clone, Debug, Default)]
pub struct Working {
    /// First Call's players you have a hand on: offered, committed to you,
    /// called you or brought by a teammate.
    pub first: Vec<Live>,
    /// How many free players First Call reaches today.
    pub reach: usize,
    /// Of `first`, those who have given you their word and not signed: each
    /// counts toward the first upgrade when he signs.
    pub to_count: usize,
    /// Said yes elsewhere and listen to you.
    pub listen: Vec<Live>,
    /// Said yes elsewhere and don't listen yet (First Call reaches them).
    pub waiting: usize,
    /// You turned them and they haven't signed.
    pub turned: Vec<Live>,
}

/// Why a man who said yes to `q` listens to you.
fn why_listens(h: &Hunter, college: bool, q: usize, pos: Position, since: Date) -> &'static str {
    match shaken(h, college, q, pos, since).map(|s| s.at) {
        Some(None) => "The head coach left",
        Some(Some(At::Spot(_))) => "Another man at his position since",
        Some(Some(At::Room(_))) => "His position coach left",
        Some(Some(At::Side(_))) => "His coordinator left",
        None => "He hasn't signed",
    }
}

/// What the two abilities are doing today; empty without a Headhunter's job
/// in college or the NFL.
pub fn working(w: &World) -> Working {
    let mut out = Working::default();
    let Some((at, role, h)) = seat(w) else { return out };
    let called = |id: u32| h.called.binary_search(&id).is_ok() || h.mates.iter().any(|m| m.0 == id);
    match at {
        Seat::College(j) => {
            let next = recruiting::next_class(w);
            for (i, p) in w.people.iter().enumerate() {
                let hs = p.stage == Stage::HighSchool && (next..next + 2).contains(&p.class_of);
                let portal = p.stage != Stage::HighSchool && p.cal.portal.is_some();
                if !(hs || portal) || p.cal.signed.is_some() || p.college == Some(j) {
                    continue;
                }
                let id = p.player.id;
                let reached = reaches(w, h, role, j, p);
                let yours = called(id) || p.cal.offers.contains(&j) || p.cal.commit.is_some_and(|c| c.0 == j);
                let there = p.cal.commit.filter(|c| c.0 != j);
                let row = |why| Live { i, stars: recruiting::recruiting_stars(p), yours, why };
                if reached && p.cal.commit.is_none() {
                    out.reach += 1;
                }
                if reached && yours && there.is_none() {
                    out.first.push(row(None));
                    if p.cal.commit.is_some() {
                        out.to_count += 1;
                    }
                }
                if h.turned.contains(&id) && p.cal.commit.is_some_and(|c| c.0 == j) {
                    out.turned.push(row(None));
                }
                if let Some(c) = there {
                    if listens_there(h, role, p, j) && (reached || yours) {
                        out.listen.push(row(Some(why_listens(h, true, c.0, p.player.position, c.1))));
                    } else if reached || (yours && mine(role, p.player.position)) {
                        out.waiting += 1;
                    }
                }
            }
        }
        Seat::Nfl(t) => {
            for (i, p) in w.people.iter().enumerate() {
                if p.stage != Stage::Pro {
                    continue;
                }
                let id = p.player.id;
                let row = |why| Live { i, stars: 0, yours: called(id), why };
                let team = p.pro.as_ref().and_then(|c| c.team);
                if team != Some(t)
                    && p.pro.as_ref().is_some_and(|c| c.teams.last() != Some(&t))
                    && reaches_pro(w, h, role, p)
                    && crate::world::front_office::nfl::negotiable(w, i)
                        == Some(crate::world::front_office::nfl::TalkKind::FreeAgent)
                {
                    out.reach += 1;
                    out.first.push(row(None));
                }
                if h.turned.contains(&id) && team != Some(t) {
                    out.turned.push(row(None));
                }
            }
            for x in w.market.pending.iter().filter(|x| x.offer.team != t) {
                let p = &w.people[x.person];
                if !mine(role, p.player.position) {
                    continue;
                }
                if sways(w, x.person, t, 1.0) > 0.0 {
                    let why = why_listens(h, false, x.offer.team, p.player.position, w.today.add(-14));
                    out.listen.push(Live { i: x.person, stars: 0, yours: called(p.player.id), why: Some(why) });
                } else {
                    out.waiting += 1;
                }
            }
        }
    }
    let key = |a: &Live| (!a.yours, std::cmp::Reverse(a.stars), a.i);
    out.first.sort_by_key(key);
    out.listen.sort_by_key(key);
    out.turned.sort_by_key(key);
    out
}

// ---- In words ----------------------------------------------------------------------------------

pub static KIND: Kind = Kind {
    key: "headhunter",
    name: "Headhunter",
    line: "You win players away from bigger names. The good ones call you before you call them, and a yes to somebody \
           else doesn't stop you.",
    strong: "Evaluation, Relationships and Negotiation start high.",
    price: "Scheme and Game Management start low. You win the players first and learn to close games later.",
    like: "Modelled on Shane Beamer at South Carolina.",
    start: sizes::HEADHUNTER_START,
    gifts: [&FIRST_CALL, &NOT_SIGNED_YET],
};

pub static FIRST_CALL: Gift = Gift {
    key: "first_call",
    name: "First Call",
    line: "Good players want to play for you before you have called them, and every week some of them call you.",
    steps: [
        Step {
            college: "Players with 3 and 4 stars from your state and the states around it.",
            nfl: "Good starters other clubs let go.",
            earn_college: "Yours from the day you take the job.",
            earn_nfl: "Yours from the day you take the job.",
        },
        Step {
            college: "Players with 3 and 4 stars from the whole country.",
            nfl: "Good starters whose deals run out, too.",
            earn_college: "Ten of them signed with you.",
            earn_nfl: "Ten of them signed with you.",
        },
        Step {
            college: "Each one who comes brings a teammate, even a five-star.",
            nfl: "Once a year a star asks his club to trade him to you.",
            earn_college: "Five of them became all-conference or Pro Bowl players.",
            earn_nfl: "Five of them became all-conference or Pro Bowl players.",
        },
    ],
};

pub static NOT_SIGNED_YET: Gift = Gift {
    key: "not_signed_yet",
    name: "Not Signed Yet",
    line: "A yes to somebody else doesn't stop you. He listens to you until he has signed.",
    steps: [
        Step {
            college: "He listens when something goes wrong there: a coach leaves, or another man comes in at his position.",
            nfl: "The same, in the days between his yes and his signature.",
            earn_college: "Yours from the day you take the job.",
            earn_nfl: "Yours from the day you take the job.",
        },
        Step {
            college: "He listens even when nothing went wrong.",
            nfl: "He listens even when nothing went wrong.",
            earn_college: "You won five players this way.",
            earn_nfl: "You won five players this way.",
        },
        Step {
            college: "Once a year a man says yes on the spot.",
            nfl: "Once a year a man says yes on the spot.",
            earn_college: "One of them was a five-star or a Pro Bowler.",
            earn_nfl: "One of them was a five-star or a Pro Bowler.",
        },
    ],
};
