//! Plans you told a player (Cain agreed 2026-12-22: "breaking a plan you
//! agreed with a player costs you his trust").
//!
//! A plan is not a promise (talk direction, item 15): said as what you
//! mean to do ("I see you starting next year"), it never goes on the
//! promise ledger. Before this it was words on the talk's settled list and
//! ended with the talk, so he forgot it and nothing could tell whether you
//! did it. Here it is kept with what it is about, held exactly as a promise
//! on the same thing is held (`Plan::what`), and read by the promises' own
//! judges (`parts::built::verdict`, `parts::judge::verdict`): one reader
//! for what you said he'd get, whichever way you said it.
//!
//! It breaks only when you break it. A plan on a fact you don't decide (a
//! season line, a captains' vote, a building) is kept as told and never
//! judged; hurt all the way through, or short of what it hung on, it closes
//! quietly, as does one he left before or a job you lost. Cutting, trading
//! or dismissing him, letting go the coach you said would stay, or leaving
//! for another job when you said you'd be here breaks it that day.
//!
//! Broken, it costs his own trust and a dated reason in his mood, about a
//! third of a broken promise (`PLAN_SHARE`), by what he counted on, the
//! share missed, who decides the fact, what he did himself since
//! (`reasons::weigh`) and how close you are. You never gave your word, so
//! his friends, his family, your name with the room and a club's grudge
//! stay out of it. Told to his face that the plan has changed, half. A plan
//! that happens is what he expected: it pays nothing of its own. Sizes
//! proposed, not confirmed.
//!
//! The same for everyone you tell a plan (2026-12-25):
//!
//! - **A room** (`tell_room`): each man it is about has it as his own. Said
//!   to all of them, it costs less with each (`ROOM_SHARE`), and one note
//!   tells you how many had counted on it.
//! - **A recruit or a transfer** (`tell_ahead`): kept as he heard it until
//!   he is on your roster, then held from that day, so his first season
//!   with you judges it. Signed elsewhere, it closes.
//! - **A coach on your staff** (`tell_coach`): that you'll be here, a raise
//!   or a title, or a fact of the catalogue. Broken, it costs his standing
//!   with you, the same share of a broken promise's.

use super::parts::catalogue::{Control, Fact, control, entry};
use super::parts::{About, Ctx, Done, Part, built, heard, judge, reasons};
use super::promise::{self, State, Verdict};
use super::scene::PromiseRead;
use super::talks::{self, Promise, PromiseKind, PromiseTo, Reason};
use super::{Team, leaving, person, player_link};
use crate::calendar::{Date, Loudness, date_text};
use crate::positions::{POSITION_COUNT, Position};
use crate::world::{Stage, World};

/// A broken plan's cost next to a broken promise's. Proposed, not
/// confirmed.
pub const PLAN_SHARE: f32 = 0.35;
/// Told to his face that the plan has changed, before it broke: the share
/// of the cost that is left (a promise you told him straight about halves
/// the same way, `judge::blame`). Proposed, not confirmed.
pub const CHANGED_SHARE: f32 = 0.5;
/// How long he keeps an ended plan, or one nothing can judge, in mind.
pub const REMEMBER_DAYS: i32 = 365;
/// The plans he brings to a talk, newest first.
const ON_HIS_MIND: usize = 4;
/// What a plan told to a whole room costs with each man in it, next to one
/// you told him alone. Proposed, not confirmed.
pub const ROOM_SHARE: f32 = 0.6;
/// How long a recruit keeps what you told him before he is on your team
/// (a sophomore's plan waits two and a half years).
const AHEAD_DAYS: i32 = 1100;
/// How long a recruiting or portal cycle can keep him undecided after you
/// told him.
const CYCLE_DAYS: i32 = 240;
/// `Plan::to` for a plan you told a coach.
const NO_PLAYER: u32 = u32::MAX;

/// How a plan ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    /// It happened.
    Done,
    /// You didn't do it: it cost you.
    Broken,
    /// You told him to his face it had changed: it cost you half.
    Changed,
    /// Nothing of yours stopped it, or something newer took its place.
    Closed,
}

/// One plan you told one of your players, a recruit or a coach.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    /// The player's id (`NO_PLAYER` when you told a coach).
    pub to: u32,
    /// The coach on your staff you told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coach: Option<usize>,
    /// Told to a room he sat in, not to him alone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub room: bool,
    /// What a man not on your team yet heard, held from the day he is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard: Option<Box<PlanRead>>,
    /// The team you told him at.
    pub team: Team,
    pub day: Date,
    /// Your own words.
    pub words: String,
    /// What it is about, held as a promise on the same thing is, so the
    /// promises' judges read it. None for a plan nothing here can judge
    /// ("we'll blitz a lot more"): he only remembers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub what: Option<Box<Promise>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<(End, Date)>,
}

impl Plan {
    /// Who you told.
    pub fn him(&self) -> PromiseTo {
        self.coach.map_or(PromiseTo::Player(self.to), PromiseTo::Coach)
    }
}

/// A plan as the ear heard it: what it is about in a promise's own terms,
/// and your words.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PlanRead {
    pub read: PromiseRead,
    pub words: String,
}

/// What a plan is about, in plain words. A position is where he'd play (new
/// or old, in a plan from before a move had its own kind).
pub fn about(p: &Promise) -> String {
    match p.kind {
        PromiseKind::Position(pos) => {
            let spot = Position::ALL[pos as usize % POSITION_COUNT];
            format!("that he'd play {}{}", super::claims::words::spot(spot), p.terms.words(p.due))
        }
        _ => p.words(),
    }
}

/// The part a plan is judged on.
fn part_of(w: &World, p: &Promise) -> Option<Part> {
    match p.kind {
        PromiseKind::Parts => p.shape.as_deref().and_then(|s| s.parts.first().cloned()),
        _ => built::part(w, p),
    }
}

/// Whether a plan on this fact is yours to do or not do. A season line is
/// the games', a degree his, a captaincy the room's vote and a building the
/// donors': nothing there can say you broke it.
fn yours(f: Fact) -> bool {
    match f {
        Fact::Season | Fact::Graduates | Fact::Captain | Fact::Room => false,
        f => entry(f).control != Control::Outside,
    }
}

/// A plan you told your player, kept: what it is about when the game can
/// judge it, else only your words. Said again it stays the plan he has, on
/// the same thing a newer one takes the older one's place, and one on
/// something you have already promised him is the promise's. Returns it when
/// it is one he will hold you to.
pub fn tell(w: &mut World, id: u32, plan: Option<&PlanRead>, words: &str) -> Option<usize> {
    let team = Team::seat(w)?;
    let i = person(w, id).filter(|&i| team.roster(w).contains(&i))?;
    let words = super::parts::trim_words(words);
    let what = plan.and_then(|p| read(w, i, p, &words));
    keep(w, PromiseTo::Player(id), what, words)
}

/// The same told to a coach on your staff.
pub fn tell_coach(w: &mut World, c: usize, plan: Option<&PlanRead>, words: &str) -> Option<usize> {
    let to = PromiseTo::Coach(c);
    talks::on_your_staff(w, c).then_some(())?;
    let words = super::parts::trim_words(words);
    let what = plan.and_then(|p| read_coach(w, c, p, &words));
    keep(w, to, what, words)
}

/// A plan said to a room, for the men it is about (`persona::floor::covers`):
/// each holds it as his own. One for a single man is his alone, whoever
/// else heard it. What nobody could hold you to stays what the meeting was
/// about. Returns how many count on it.
pub fn tell_room(w: &mut World, men: &[super::persona::Them], plan: &PlanRead) -> usize {
    use super::persona::Them;
    let room = men.len() > 1;
    // Nobody's in particular: "somebody starts Saturday".
    if room && matches!(plan.read.kind.as_str(), "start" | "ahead_of" | "position") {
        return 0;
    }
    let mut n = 0;
    for x in men {
        let held = match *x {
            Them::Player(id) => {
                let i = person(w, id).filter(|&i| Team::seat(w).is_some_and(|t| t.roster(w).contains(&i)));
                let words = super::parts::trim_words(&plan.words);
                let what = i.and_then(|i| read(w, i, plan, &words));
                what.and_then(|p| keep(w, PromiseTo::Player(id), Some(p), words))
            }
            Them::Coach(c) if talks::on_your_staff(w, c) => {
                let words = super::parts::trim_words(&plan.words);
                read_coach(w, c, plan, &words).and_then(|p| keep(w, PromiseTo::Coach(c), Some(p), words))
            }
            _ => None,
        };
        if let Some(k) = held {
            n += 1;
            let today = w.today;
            let x = &mut w.folk.plans[k];
            // One he already had from you alone stays that.
            x.room |= room && x.day == today;
        }
    }
    n
}

/// A plan you told a recruit or a transfer who isn't on your team yet: kept
/// as he heard it, and held from the day he is (`arrivals`). One on the
/// same thing takes the older one's place.
pub fn tell_ahead(w: &mut World, id: u32, plan: &PlanRead) -> Option<usize> {
    let team = Team::seat(w)?;
    let i = person(w, id)?;
    if team.roster(w).contains(&i) {
        return tell(w, id, Some(plan), &plan.words);
    }
    let words = super::parts::trim_words(&plan.words);
    let now = read(w, i, &first_season(plan)?, &words)?;
    let old: Vec<usize> = (0..w.folk.plans.len())
        .filter(|&k| {
            let x = &w.folk.plans[k];
            let was = x.heard.as_deref().filter(|_| x.to == id && x.team == team && x.end.is_none());
            was.and_then(first_season).and_then(|h| read(w, i, &h, &x.words)).is_some_and(|q| same(w, &q, &now))
        })
        .collect();
    for k in old {
        end(w, k, End::Closed);
    }
    let day = w.today;
    let heard = Some(Box::new(plan.clone()));
    w.folk.plans.push(Plan { to: id, coach: None, room: false, heard, team, day, words, what: None, end: None });
    Some(w.folk.plans.len() - 1)
}

/// A plan told to a man who isn't here yet, as his first season with you:
/// "next year" is the one he comes for, his second or sophomore year the
/// one after it. A year further off can't be held from the day he comes.
fn first_season(plan: &PlanRead) -> Option<PlanRead> {
    // Lowered only to match words.
    let low = plan.words.to_lowercase().replace(|c: char| !c.is_alphanumeric(), " ");
    let said = format!(" {low} ");
    let has = |v: &[&str]| v.iter().any(|x| said.contains(&format!(" {x} ")));
    if has(&["junior year", "senior year", "third year", "year three", "year 3", "fourth year", "year four", "year 4"])
    {
        return None;
    }
    let second = has(&["sophomore", "second year", "second season", "year two", "year 2"]);
    let mut p = plan.clone();
    p.read.by = match p.read.by.as_str() {
        _ if second => "next_season",
        "midseason" => "midseason",
        _ => "",
    }
    .into();
    Some(p)
}

/// The recruits and transfers who joined your team since you told them a
/// plan: held from today. One who went elsewhere, or never came, is past
/// it.
fn arrivals(w: &mut World, d: Date) {
    let Some(seat) = Team::seat(w) else { return };
    let ahead = |x: &Plan| x.heard.is_some() && x.end.is_none() && x.team == seat;
    if !w.folk.plans.iter().any(ahead) {
        return;
    }
    let ids = talks::on_your_roster(w);
    for k in 0..w.folk.plans.len() {
        if !ahead(&w.folk.plans[k]) {
            continue;
        }
        let (id, told) = (w.folk.plans[k].to, w.folk.plans[k].day);
        let Some(i) = person(w, id) else {
            end(w, k, End::Closed);
            continue;
        };
        if ids.contains(&id) {
            let words = w.folk.plans[k].words.clone();
            let heard = w.folk.plans[k].heard.take();
            let what = heard.and_then(|h| first_season(&h)).and_then(|h| read(w, i, &h, &words));
            // Your word on it since, or a newer plan, is what counts.
            let newer = what.as_ref().is_some_and(|p| {
                w.folk.promises.iter().any(|x| x.kept.is_none() && x.to == p.to && same(w, x, p))
                    || open(w, p.to).into_iter().any(|j| w.folk.plans[j].what.as_deref().is_some_and(|q| same(w, q, p)))
            });
            if newer {
                end(w, k, End::Closed);
            } else {
                w.folk.plans[k].what = what.map(Box::new);
            }
            continue;
        }
        let q = &w.people[i];
        let elsewhere = match seat {
            // At another college once the cycle you told him in is over.
            Team::College(c) => {
                matches!(q.stage, Stage::Pro | Stage::Declared | Stage::Done | Stage::Away)
                    || q.college.is_some_and(|x| x != c) && told.days_to(d) > CYCLE_DAYS
            }
            _ => q.stage == Stage::Done,
        };
        if elsewhere || told.days_to(d) > AHEAD_DAYS {
            end(w, k, End::Closed);
        }
    }
}

/// Keep what you told him: an older one on the same thing makes way, one
/// already on your word is the promise's.
fn keep(w: &mut World, to: PromiseTo, what: Option<Promise>, words: String) -> Option<usize> {
    let team = Team::seat(w)?;
    if words.is_empty() && what.is_none() {
        return None;
    }
    if let Some(p) = &what {
        // Your newest word on where he plays asks for his yes again.
        if let (Some(spot), PromiseTo::Player(id)) = (p.kind.spot(), to) {
            talks::newest_yes(w, id, spot);
        }
        if w.folk.promises.iter().any(|x| x.kept.is_none() && x.to == p.to && same(w, x, p)) {
            return None;
        }
        for k in open(w, to) {
            let Some(old) = w.folk.plans[k].what.as_deref() else { continue };
            if !same(w, old, p) {
                continue;
            }
            if about(old) == about(p) {
                return Some(k);
            }
            end(w, k, End::Closed);
        }
    } else if w.folk.plans.iter().any(|x| x.him() == to && x.team == team && x.end.is_none() && x.words == words) {
        return None;
    }
    let judged = what.is_some();
    let day = w.today;
    let (id, coach) = match to {
        PromiseTo::Player(id) => (id, None),
        PromiseTo::Coach(c) => (NO_PLAYER, Some(c)),
        PromiseTo::Cast(..) => return None,
    };
    let what = what.map(Box::new);
    w.folk.plans.push(Plan { to: id, coach, room: false, heard: None, team, day, words, what, end: None });
    judged.then(|| w.folk.plans.len() - 1)
}

/// Whether he will hold you to this plan, short of a promise ("Heard as"),
/// now or from the day he is on your team.
pub fn counts(w: &World, id: u32, p: &PlanRead) -> bool {
    let Some(i) = person(w, id) else { return false };
    if Team::seat(w).is_some_and(|t| t.roster(w).contains(&i)) {
        return read(w, i, p, &p.words).is_some();
    }
    first_season(p).is_some_and(|p| read(w, i, &p, &p.words).is_some())
}

/// The same for a coach on your staff.
pub fn coach_counts(w: &World, c: usize, p: &PlanRead) -> bool {
    talks::on_your_staff(w, c) && read_coach(w, c, p, &p.words).is_some()
}

/// A plan on one fact of the catalogue, held as his promise on it would be.
fn read_fact(w: &World, to: PromiseTo, r: &PromiseRead, words: &str) -> Option<Promise> {
    let c = Ctx { to, family: false };
    let d = heard::draft(w, &c, r.fact.as_ref()?, words, false).ok()?;
    let shape = super::parts::build(w, &c, &d).ok()?;
    if shape.care {
        return None;
    }
    let belief = super::parts::belief(w, to, Team::seat(w), &shape, false);
    let due = shape.parts.iter().map(|x| x.day).max()?;
    Some(Promise { due, belief: belief as f32, shape: Some(Box::new(shape)), ..Promise::blank(to, PromiseKind::Parts) })
}

/// What a plan you told a coach on your staff is about: the kinds a promise
/// to him has (`talks::coach_kind`), or a fact.
fn read_coach(w: &World, c: usize, plan: &PlanRead, words: &str) -> Option<Promise> {
    let to = PromiseTo::Coach(c);
    let r = &plan.read;
    if !r.condition_words.trim().is_empty() && r.condition.is_empty() {
        return None;
    }
    let mut p = if r.kind == "fact" {
        read_fact(w, to, r, words)?
    } else {
        let kind = talks::coach_kind(&r.kind)?;
        Promise { due: talks::promise_due(w, kind, 0), ..Promise::blank(to, kind) }
    };
    p.made = w.today;
    p.said = p.belief;
    p.team = Team::seat(w);
    p.who = super::coach_link(w, c);
    part_of(w, &p).filter(|x| yours(x.fact)).map(|_| p)
}

/// What a plan is about, held as a promise on the same thing: its kind and
/// terms through the promises' own readers, his belief in it as he heard
/// it. None when the game can't judge it, or it isn't yours to break.
fn read(w: &World, i: usize, plan: &PlanRead, words: &str) -> Option<Promise> {
    let id = w.people[i].player.id;
    let to = PromiseTo::Player(id);
    let team = Team::seat(w);
    // The ear can tag him as the man he'd pass: that names nobody.
    let own = plan.read.against == Some(id);
    let r = &PromiseRead { against: plan.read.against.filter(|_| !own), ..plan.read.clone() };
    // It hangs on something the game can't read ("if it feels right"): he
    // can't tell whether it was met either.
    if !r.condition_words.trim().is_empty() && r.condition.is_empty() && r.kind != "position" {
        return None;
    }
    let mut p = if r.kind == "fact" {
        read_fact(w, to, r, words)?
    } else {
        // A role in words is what a plan asks of him; a role, touches or
        // snaps with a number is that usage (as his word is read,
        // `mind_player::word_promise`).
        let as_usage;
        let r = match (r.kind.as_str(), r.usage.is_some()) {
            ("role", false) => return None,
            ("role" | "touches" | "snaps", true) => {
                as_usage = PromiseRead { kind: "usage".into(), ..r.clone() };
                &as_usage
            }
            _ => r,
        };
        // A plan on where he plays has to name the spot: with none, there is
        // nothing to hold you to.
        if r.kind == "position" && r.position.is_none() {
            return None;
        }
        let kind = talks::read_kind(w, i, r)?;
        let mut t = talks::read_terms(w, i, kind, r);
        t.base = promise::base_now(w, i, kind);
        if t.cond != promise::Cond::None {
            t.fair = 1;
        }
        let mut p = Promise { terms: t, ..Promise::blank(to, kind) };
        if kind == PromiseKind::Contract {
            p.shape = built::money_shape(w, to).map(Box::new);
        }
        p.due = talks::due_for(w, kind, t.by);
        p.belief = promise::belief_own(w, i, kind, &t, 0) as f32;
        p
    };
    p.made = w.today;
    p.said = p.belief;
    p.team = team;
    p.who = player_link(w, i);
    part_of(w, &p).filter(|x| yours(x.fact)).map(|_| p)
}

/// Whether two of your words to him are on the same thing: the same fact
/// for the same season (and the same man or spot, where the fact takes
/// one).
fn same(w: &World, a: &Promise, b: &Promise) -> bool {
    let (Some(x), Some(y)) = (part_of(w, a), part_of(w, b)) else { return false };
    let named = matches!(x.fact, Fact::Signings | Fact::CoachJob);
    // How he's used and how the team plays are many things: his snaps, his
    // targets on third down, the blitz.
    let on = |p: &Part| p.usage.map(|u| (u.what, u.kind, u.spot, u.down, u.pkg, u.look));
    x.fact == y.fact
        && a.terms.by == b.terms.by
        && (!named || x.arg == y.arg && x.about == y.about)
        && (x.fact != Fact::Usage || on(&x) == on(&y))
}

/// His open plans that can be judged.
fn open(w: &World, to: PromiseTo) -> Vec<usize> {
    let mine = |x: &Plan| x.him() == to && x.end.is_none() && x.what.is_some();
    w.folk.plans.iter().enumerate().filter(|(_, x)| mine(x)).map(|(k, _)| k).collect()
}

fn end(w: &mut World, k: usize, how: End) {
    let today = w.today;
    w.folk.plans[k].end = Some((how, today));
}

/// Each morning: every open plan told at your seat is read as a promise on
/// the same thing would be, and plans long over are forgotten.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.folk.plans.is_empty() {
        return;
    }
    back_with_you(w);
    arrivals(w, d);
    let Some(seat) = Team::seat(w) else { return };
    let mut rooms: Vec<Missed> = Vec::new();
    for k in 0..w.folk.plans.len() {
        let x = &w.folk.plans[k];
        if x.end.is_some() || x.team != seat {
            continue;
        }
        let Some(p) = x.what.as_deref().cloned() else { continue };
        // A coach who has left your staff has nothing to hold you to (one
        // you let go: `coach_let_go`).
        if x.coach.is_some_and(|c| !talks::on_your_staff(w, c)) {
            end(w, k, End::Closed);
            continue;
        }
        // Your word on the same thing since: the promise is what counts.
        if w.folk.promises.iter().any(|q| q.to == p.to && q.made >= p.made && same(w, q, &p)) {
            end(w, k, End::Closed);
            continue;
        }
        match verdict(w, &p, d) {
            None => {}
            Some(Verdict::Kept) => end(w, k, End::Done),
            Some(Verdict::Broken(share)) if x.room => match rooms.iter_mut().find(|m| m.of(w, k)) {
                Some(m) => {
                    m.men += 1;
                    cost(w, k, share, d, End::Broken);
                }
                None => {
                    rooms.push(Missed { plan: k, share, men: 1 });
                    cost(w, k, share, d, End::Broken);
                }
            },
            Some(Verdict::Broken(share)) => broken(w, k, share, d, End::Broken),
            // Short on what it hung on, he takes it, unless he thinks you
            // judged him wrong (a practice call).
            Some(Verdict::Released(holds)) if holds > 0.0 => broken(w, k, holds, d, End::Broken),
            Some(Verdict::Released(_) | Verdict::Lapsed) => end(w, k, End::Closed),
        }
    }
    for m in rooms {
        m.tell(w, d);
    }
    w.folk.plans.retain(|x| match x.end {
        Some((_, on)) => on.days_to(d) <= REMEMBER_DAYS,
        None => x.what.is_some() || x.heard.is_some() || x.day.days_to(d) <= REMEMBER_DAYS,
    });
}

/// What an open plan comes to today, or None while it can't be told.
fn verdict(w: &World, p: &Promise, d: Date) -> Option<Verdict> {
    if p.kind != PromiseKind::Parts {
        if p.due > d && !talks::moved_there(w, p) {
            return None;
        }
        let v = built::verdict(w, p, d)?;
        // An offer he turned down was you doing what you planned.
        return Some(if matches!(v, Verdict::Broken(_)) && offered(w, p) { Verdict::Lapsed } else { v });
    }
    let s = p.shape.as_deref()?;
    let short = s.side.iter().any(|x| matches!(judge::verdict(w, p, x, d), Some(Done::Broken(_))));
    let part = s.parts.first()?;
    match judge::verdict(w, p, part, d)? {
        _ if short => Some(Verdict::Lapsed),
        // A coach who left on his own, or a job taken from you, was never
        // yours to keep (`coach_let_go` and `job_taken` are).
        Done::Broken(_) if matches!(part.fact, Fact::CoachJob | Fact::YouStay) => Some(Verdict::Lapsed),
        Done::Broken(x) => Some(Verdict::Broken(x as f64)),
        Done::Kept => Some(Verdict::Kept),
        Done::Released | Done::Lapsed => Some(Verdict::Lapsed),
    }
}

/// Whether your club put an offer in front of him since you told him you'd
/// get a new deal done.
fn offered(w: &World, p: &Promise) -> bool {
    let (PromiseTo::Player(id), PromiseKind::Contract) = (p.to, p.kind) else { return false };
    let since = |d: Date| d >= p.made;
    w.front_office
        .nfl
        .talks
        .iter()
        .filter(|t| t.player == id)
        .any(|t| t.offer.is_some() && since(t.opened) || t.lines.iter().any(|l| l.ours && since(l.date)))
}

/// A plan you told a room that didn't happen: one note for all the men who
/// had it.
struct Missed {
    /// The first of them.
    plan: usize,
    share: f64,
    men: usize,
}

impl Missed {
    /// Whether plan `k` is the same one, told in the same room.
    fn of(&self, w: &World, k: usize) -> bool {
        let (a, b) = (&w.folk.plans[self.plan], &w.folk.plans[k]);
        a.day == b.day && a.words == b.words
    }

    fn tell(&self, w: &mut World, d: Date) {
        let x = &w.folk.plans[self.plan];
        let Some(p) = x.what.as_deref() else { return };
        let who = if self.men == 1 { "1 man".to_string() } else { format!("{} of your men", self.men) };
        let text = format!(
            "The plan you told the room on {} {}: {}. It was no promise, but {who} counted on it and trust you less.",
            date_text(x.day),
            if self.share >= 0.99 { "didn't happen" } else { "only partly happened" },
            about(p)
        );
        super::note(w, "talk", "Your plans".into(), text.clone(), None);
        super::post_mine(w, d, Loudness::Small, false, "people: promise", &text);
    }
}

/// What a plan you didn't do costs you with the man who counted on it (the
/// module's note). Returns what it was about and how much of it was yours.
fn cost(w: &mut World, k: usize, share: f64, d: Date, how: End) -> Option<(Promise, f32)> {
    let p = w.folk.plans[k].what.as_deref().cloned()?;
    end(w, k, how);
    let part = part_of(w, &p)?;
    // Told straight counts once, however he heard it.
    let blame = match how {
        End::Changed => judge::blame(w, &p, control(&part), d).min(CHANGED_SHARE * control(&part).blame()),
        _ => judge::blame(w, &p, control(&part), d),
    };
    if let Some(c) = w.folk.plans[k].coach {
        let cost = PLAN_SHARE * promise::broken_scale(p.belief, share) * blame;
        w.folk.mine.nudge(super::coach_key(c), -talks::COACH_BROKEN * cost);
        return Some((p, 1.0));
    }
    let id = w.folk.plans[k].to;
    let i = person(w, id)?;
    let him = reasons::weigh(w, &p, i, d).him;
    let me = w.career.as_ref().map(|c| c.coach);
    let room = if w.folk.plans[k].room { ROOM_SHARE } else { 1.0 };
    let cost = PLAN_SHARE * promise::broken_scale(p.belief, share) * blame * him * room;
    let dt = -talks::BROKEN_TRUST * cost * super::bonds::betrayal(w, id, me);
    let q = &mut w.people[i];
    q.trust = (q.trust + dt).clamp(0.0, 1.0);
    talks::mood_event(w, id, Reason::PlanBroken, dt * talks::MOOD_PER_TRUST);
    Some((p, him))
}

/// You broke it: it costs you (`cost`), and you hear of it.
fn broken(w: &mut World, k: usize, share: f64, d: Date, how: End) {
    let Some((p, him)) = cost(w, k, share, d, how) else { return };
    let (who, made) = (p.who.clone(), date_text(p.made));
    let mut text = match how {
        End::Changed => format!(
            "You told {who} the plan you gave him on {made} has changed ({}). He trusts you a little less, but he heard it from you.",
            about(&p)
        ),
        _ if share >= 0.99 => format!(
            "The plan you told {who} on {made} didn't happen: {}. It was no promise, but he counted on it and trusts you less.",
            about(&p)
        ),
        _ => format!(
            "The plan you told {who} on {made} only partly happened: {}. It was no promise, but he counted on it and trusts you less.",
            about(&p)
        ),
    };
    if him < 0.6 {
        text.push_str(" He knows part of it is on him.");
    }
    super::note(w, "talk", "Your plans".into(), text.clone(), None);
    super::post_mine(w, d, Loudness::Small, false, "people: promise", &text);
}

/// You told him to his face that the plan has changed (a line that goes
/// back on it, `persona::talk`). Returns the line for the scene.
pub fn changed(w: &mut World, k: usize) -> Option<String> {
    let x = w.folk.plans.get(k).filter(|x| x.end.is_none())?;
    let what = x.what.as_deref().map(about)?;
    let today = w.today;
    broken(w, k, 1.0, today, End::Changed);
    Some(format!("You changed the plan you told him: {what}."))
}

/// The same in a talk his own mind plays: he heard it and what it does to
/// his trust is his to say (his standing after the talk), so it only ends.
pub fn withdrawn(w: &mut World, k: usize) -> Option<String> {
    let what = w.folk.plans.get(k).filter(|x| x.end.is_none())?.what.as_deref().map(about)?;
    end(w, k, End::Changed);
    Some(format!("You changed the plan you told him: {what}."))
}

/// He left your team (`talks::he_left`'s rule): cut, traded or dismissed
/// while he plays on, a plan for his place there is broken; anything else
/// closes with him gone.
pub(crate) fn he_left(w: &mut World, id: u32, team: Team, exit: leaving::Exit) {
    let today = w.today;
    let playing = person(w, id).is_some_and(|i| w.people[i].stage != Stage::Done);
    for k in open(w, PromiseTo::Player(id)) {
        if w.folk.plans[k].team != team {
            continue;
        }
        let Some(p) = w.folk.plans[k].what.as_deref() else { continue };
        let sent = match team {
            Team::Nfl(_) | Team::Other(_) => p.sent,
            Team::College(_) | Team::High(_) => exit.sent() || p.sent,
        };
        let conduct = exit == leaving::Exit::Dismissed && p.terms.cond == promise::Cond::Conduct;
        if sent && playing && !conduct && talks::of_his_place(p).is_some() {
            broken(w, k, 1.0, today, End::Broken);
        } else {
            end(w, k, End::Closed);
        }
    }
}

/// Your club lets a man go by its own call (`talks::let_go`).
pub(crate) fn let_go(w: &mut World, id: u32, team: Team) {
    for x in w.folk.plans.iter_mut().filter(|x| x.to == id && x.team == team && x.end.is_none()) {
        if let Some(p) = x.what.as_deref_mut().filter(|p| talks::of_his_place(p).is_some()) {
            p.sent = true;
        }
    }
}

/// Back on your roster, the cut is behind you both (`talks::back_with_you`).
fn back_with_you(w: &mut World) {
    let sent = |x: &Plan| x.end.is_none() && x.what.as_deref().is_some_and(|p| p.sent);
    if !w.folk.plans.iter().any(sent) {
        return;
    }
    let ids = talks::on_your_roster(w);
    for x in w.folk.plans.iter_mut().filter(|x| ids.contains(&x.to)) {
        if let Some(p) = x.what.as_deref_mut() {
            p.sent = false;
        }
    }
}

/// You let a coach go (`staffing::fire`): a plan that he'd stay is broken.
pub(crate) fn coach_let_go(w: &mut World, c: usize) {
    let today = w.today;
    let about = About::Coach(c as u32);
    for k in 0..w.folk.plans.len() {
        let x = &w.folk.plans[k];
        let his = |p: &Promise| {
            p.shape.as_deref().is_some_and(|s| s.parts.iter().any(|q| q.fact == Fact::CoachJob && q.about == about))
        };
        if x.end.is_none() && x.what.as_deref().is_some_and(his) {
            broken(w, k, 1.0, today, End::Broken);
        }
    }
}

/// Your job is gone (`talks::job_left`: fired, or the school dropped the
/// sport): nothing you planned there is yours to do any more.
pub(crate) fn job_lost(w: &mut World) {
    let Some(old) = Team::seat(w) else { return };
    for k in 0..w.folk.plans.len() {
        if w.folk.plans[k].team == old && w.folk.plans[k].end.is_none() {
            end(w, k, End::Closed);
        }
    }
}

/// You start another job (`talks::job_taken`): a plan to be here is broken
/// with a man still at the old team; the rest close.
pub(crate) fn job_taken(w: &mut World) {
    let now = Team::seat(w);
    let today = w.today;
    for k in 0..w.folk.plans.len() {
        let x = &w.folk.plans[k];
        if x.end.is_some() || Some(x.team) == now {
            continue;
        }
        let old = x.team;
        let stay = x.what.as_deref().is_some_and(|p| part_of(w, p).is_some_and(|q| q.fact == Fact::YouStay));
        let there = match x.coach {
            Some(c) => talks::on_staff_of(w, c, old),
            None => person(w, x.to).is_some_and(|i| old.roster(w).contains(&i)),
        };
        if stay && there {
            broken(w, k, 1.0, today, End::Broken);
        } else {
            end(w, k, End::Closed);
        }
    }
}

/// Where an open plan stands today, as he sees it.
pub fn state(w: &World, x: &Plan) -> Option<State> {
    let p = x.what.as_deref().filter(|_| x.end.is_none())?;
    Some(if p.kind == PromiseKind::Parts { judge::state(w, p) } else { promise::state(w, p) })
}

/// The plans you told him that he brings to a talk, newest first, each with
/// where it stands. What you told him today is on the talk's own list.
pub fn on_his_mind(w: &World, him: PromiseTo) -> Vec<&Plan> {
    let seat = Team::seat(w);
    let mut v: Vec<&Plan> = w
        .folk
        .plans
        .iter()
        .filter(|x| x.him() == him && Some(x.team) == seat && x.day < w.today)
        .filter(|x| !matches!(x.end, Some((End::Closed, _))))
        .collect();
    v.reverse();
    v.truncate(ON_HIS_MIND);
    v
}
