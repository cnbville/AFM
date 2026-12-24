//! The open floor (group meetings GM2, `docs/design/group-meetings.md`,
//! items 1 to 3, and the night proxy's pick "a line to one man is his"):
//! a room of your players asks you what the moment means for its men, and a
//! question carries for every man who shares it.
//!
//! - Item 1, questions from what's at stake: given the floor ("Any
//!   questions?") a man asks about a point several of the room share
//!   (`shared`): the stakes on their fact sheets (`claims::player`) and the
//!   room's own (you, a holdover coach you haven't decided on, the money at
//!   your program). Three men must share it in a full room, two in a
//!   position room or the council; what's a man's own business (his pay,
//!   his job, the portal, his family, his grades) waits for your office.
//!   Who asks is the man it weighs on most by his nerve (`crowd::bold`), his
//!   standing in the room and his trust in you (`pick`). The floor stays
//!   open while the next question clears the bar, at most `MAX_FULL` in a
//!   full room and `MAX_SMALL` in a small one; with nothing shared the room
//!   is quiet.
//! - Item 2, an answer counts for everyone who shares the question: the men
//!   who share it are one group for your answer (`answer`), as a position
//!   room is; a dodge costs a little with each of them (`dodged`), and a
//!   promise in the answer is to each of them (`covers`).
//! - Item 3, a question you leave open stays open: at the meeting's end it
//!   stays with the men who share it (`leave`) and weighs a little on each
//!   man's mood every week for up to `WAIT_WEEKS` (`day`), until you answer
//!   it in another meeting (`settle`), in a one-on-one where the ear hears
//!   your answer (`heard`), or the fact itself changes (`holds`).
//! - The proxy pick, a line to one man is his (`to_one`): a line that calls
//!   one man in the room by name at its head lands on him; the others hear
//!   it said to him, not as said to each man of his group.
//!
//! Every size here is proposed, not confirmed.

use super::Them;
use super::crowd::{self, Bloc, Raised, Voices};
use super::ear::{Act, Hit, How, Item, Reading, Sized};
use super::room::Room;
use super::talk::stakes::Holdover;
use super::talk::store::Open;
use super::talk::{self, hits};
use super::wants::{Boil, WantKind};
use crate::calendar::Date;
use crate::player::Trait;
use crate::world::World;
use crate::world::coach::{Group as Pos, Role};
use crate::world::folk::claims::{self, Kind, Ref, Whose};
use crate::world::folk::scene::Scene;
use crate::world::folk::talks::{self, PromiseTo, Reason};
use crate::world::folk::{self as folk, Team, seen};

/// Men who must share a point for it to be the room's question: in a full
/// team meeting.
pub const SHARE_FULL: usize = 3;
/// In a position room or the council.
pub const SHARE_SMALL: usize = 2;
/// A point that weighs less than this on a man is not his to share.
pub const SHARE_MIN: f32 = 0.05;
/// The most questions one opening of the floor takes in a full room.
pub const MAX_FULL: usize = 3;
/// In a small room.
pub const MAX_SMALL: usize = 5;
/// The bar a man's ask has to clear in a full room (today's, GM1).
pub const BAR_FULL: f32 = 0.2;
/// In a small room (today's, GM1).
pub const BAR_SMALL: f32 = 0.08;
/// His standing in a full room: a captain.
pub const CAPTAIN: f32 = 1.0;
/// A senior (at the NFL a veteran).
pub const SENIOR: f32 = 0.8;
/// A starter.
pub const STARTER: f32 = 0.6;
/// Anyone else.
pub const OTHER: f32 = 0.3;
/// A man who already asked in this meeting asks again at this share, once
/// for each question he asked.
pub const ASKED_AGAIN: f32 = 0.5;
/// A coach the last staff left you, while you haven't said whether he
/// stays: what it weighs on the men he coaches (a man close to him more).
pub const HOLDOVER_SIZE: f32 = 0.8;
/// A coordinator on the line weighs on his side at this share of what a
/// position coach weighs on his room.
pub const COORDINATOR_SHARE: f32 = 0.75;
/// You, the new head coach: how you'll run things, on every man.
pub const YOU_SIZE: f32 = 0.5;
/// For this many days after you take over (fresh at the start, half at the
/// end).
pub const YOU_DAYS: i32 = 45;
/// The NIL and revenue share money at your program under a new staff.
pub const MONEY_SIZE: f32 = 0.45;
/// A teammate out for a suspension or a rule he broke weighs on his
/// position room at this share of what it weighs on him.
pub const TEAMMATE_SHARE: f32 = 0.5;
/// A game lost weighs on a man who didn't play in it at this share.
pub const BENCH_SHARE: f32 = 0.6;
/// A question you left open weighs this on each man's mood a week (item 3).
pub const WAIT_MOOD: f32 = 0.01;
/// For at most this many weeks.
pub const WAIT_WEEKS: u8 = 8;
/// What a question his room left open weighs when the ear hears it on his
/// own card in a one-on-one.
pub const LEFT_WEIGHT: f32 = 0.9;
/// The key such a question carries on his card (`Item::Point`).
pub const KEY: &str = "room_question:";

/// What a question from the floor is about: one of the room's own stakes,
/// the same for every man who shares it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum On {
    /// You, the new head coach: how you'll run things.
    You,
    /// A coach the last staff left you, while you haven't said whether he
    /// stays (`talk::stakes::Holdover::OnTheLine`).
    Holdover(usize),
    /// The staff you took over as a whole, while you haven't said who
    /// stays: what a full room asks with your staff along the wall, so no
    /// man asks about his own coach in front of him (GM5's staff in the
    /// room).
    WholeStaff,
    /// A new position coach (`Kind::NewCoach`).
    NewCoach(usize),
    /// The room at one spot changed (`Kind::RoomChanged`), by the position
    /// group's place.
    Room(u8),
    /// The new system on one side (`Kind::NewSystem`); true for the offense.
    System(bool),
    /// Where the jobs stand after spring or camp (`Kind::ChartMove`).
    Chart,
    /// The season that just ended (`Kind::SeasonEnded`).
    Season,
    /// What's next, and when work starts (`Kind::Ahead`).
    Ahead,
    /// A promise you made the room: its words and the day you made it
    /// (`Kind::PromiseOpen`, `Kind::PromiseBroken`).
    Promise(String, Date),
    /// A teammate out by a suspension or a rule he broke (his id).
    Teammate(u32),
    /// Last week's game, lost.
    Game,
    /// NIL and the revenue share at your program, under a new staff.
    Money,
}

impl On {
    /// Its key on a man's own card (item 3).
    pub fn key(&self) -> String {
        let rest = match self {
            On::You => "you".to_string(),
            On::Holdover(c) => format!("holdover:{c}"),
            On::WholeStaff => "staff".into(),
            On::NewCoach(c) => format!("coach:{c}"),
            On::Room(g) => format!("room:{g}"),
            On::System(off) => format!("system:{}", if *off { "offense" } else { "defense" }),
            On::Chart => "chart".into(),
            On::Season => "season".into(),
            On::Ahead => "ahead".into(),
            On::Promise(words, made) => format!("promise:{made:?}:{words}"),
            On::Teammate(id) => format!("teammate:{id}"),
            On::Game => "game".into(),
            On::Money => "money".into(),
        };
        format!("{KEY}{rest}")
    }

    /// The want it speaks to, for the ask the man raises.
    pub fn want(&self) -> WantKind {
        match self {
            On::You | On::Season | On::Game => WantKind::Winning,
            On::Holdover(_) | On::WholeStaff | On::NewCoach(_) | On::System(_) | On::Ahead => WantKind::Development,
            On::Room(_) | On::Chart => WantKind::Role,
            On::Promise(..) => WantKind::Loyalty,
            On::Teammate(_) => WantKind::Friends,
            On::Money => WantKind::Money,
        }
    }

    /// About the staff you took over: one coach of it, or all of it.
    pub fn staff(&self) -> bool {
        matches!(self, On::Holdover(_) | On::WholeStaff)
    }

    /// The group the answer goes to, as one of the room's groups: a
    /// position room, a side; none for the whole room.
    pub fn bloc(&self, w: &World) -> Option<Bloc> {
        match self {
            On::Holdover(c) | On::NewCoach(c) => match w.coaches.get(*c).and_then(|x| x.job).map(|j| j.role) {
                Some(Role::PositionCoach(g)) => Some(Bloc::Room(g)),
                Some(Role::OffensiveCoordinator) => Some(Bloc::Offense),
                Some(Role::DefensiveCoordinator) => Some(Bloc::Defense),
                _ => None,
            },
            On::Room(g) => Pos::ALL.get(usize::from(*g)).map(|g| Bloc::Room(*g)),
            On::System(true) => Some(Bloc::Offense),
            On::System(false) => Some(Bloc::Defense),
            On::Teammate(id) => folk::person(w, *id).map(|i| Bloc::Room(Pos::of(w.people[i].player.position))),
            _ => None,
        }
    }
}

/// A question the room shares (item 1): what it's about, each man who
/// shares it with how much it weighs on him (0-1), the group the answer
/// goes to, and the question in the game's words ("whether Coach Hill is
/// staying on as the defensive line coach").
#[derive(Clone, Debug, PartialEq)]
pub struct Shared {
    pub on: On,
    pub men: Vec<(Them, f32)>,
    pub bloc: Option<Bloc>,
    pub words: String,
}

/// The question a man stands up to ask on this line, for the men who share
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub who: Them,
    pub on: On,
    pub men: Vec<Them>,
    /// The question as he asks it ("he asks whether ...; the defensive line
    /// wants to know").
    pub words: String,
    /// Who he asks it for, in words ("the defensive line").
    pub for_whom: String,
    /// How he asks it, by his trust in you and his mood (for his voice).
    pub tone: &'static str,
    /// What it weighs on him.
    pub stake: f32,
}

/// The floor on one line: open when you ask the room, and while your
/// answers keep it open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Floor {
    /// The question asked on this line, when one clears the bar.
    pub ask: Option<Asked>,
    /// The room's question this line answers (the one on the table).
    pub answers: Option<Raised>,
    /// The men the answer reaches, each on the group of his own question:
    /// the men who share the one on the table, and when the answer speaks
    /// of the whole staff, every man waiting on a coach you took over.
    pub reach: Vec<(Them, Item)>,
    /// The answer speaks of the whole staff ("I'm meeting with every coach
    /// on this staff, and I'll tell you who's staying by Friday"): it
    /// answers every question about a coach you took over.
    pub whole: bool,
    /// The men with a question who kept it to themselves.
    pub held: Vec<Them>,
}

/// The room's question a line answered (item 2): what it was about, the
/// men it reached, and whether it spoke of the whole staff.
#[derive(Clone, Debug, PartialEq)]
pub struct Answered {
    pub on: On,
    pub men: Vec<Them>,
    pub whole: bool,
}

/// Words that speak of the whole staff, not one coach.
const STAFF: &[&str] = &[
    "staff",
    "every coach",
    "each coach",
    "all the coaches",
    "all of the coaches",
    "all my coaches",
    "all of my coaches",
    "every one of the coaches",
    "each of the coaches",
];

/// The line speaks of the whole staff: an answer to one coach's future is
/// an answer to every coach's (the real-model replay: "I'm meeting with
/// every coach on this staff this week, and I'll tell you who's staying by
/// Friday", then the quarterbacks asked whether their coach was staying).
pub fn whole_staff(words: &str) -> bool {
    let l = words.to_lowercase();
    STAFF.iter().any(|x| l.contains(x))
}

/// The floor on this line, when it is open: you asked a room of your
/// players ("Any questions?", "Anybody?"), or your line answered the room's
/// question on the table and moved on to nothing new. None for any other
/// line, and for a room that isn't your players' (the older meetings keep
/// their own read).
pub fn open(w: &World, s: Option<&Scene>, room: &Room, reading: &Reading, words: &str, o: &Open) -> Option<Floor> {
    let sc = s?;
    if !crowd::plays(room) || !claims::check::roster::room_of_yours(sc) {
        return None;
    }
    let opened = crowd::asks_room(reading);
    let answers = on_table(o).filter(|_| answers_it(reading)).cloned();
    if !opened && answers.is_none() {
        return None;
    }
    let whole = answers.as_ref().is_some_and(|q| match q.on {
        Some(On::WholeStaff) => true,
        Some(On::Holdover(_)) => whole_staff(words),
        _ => false,
    });
    let most = if crowd::big(room) { MAX_FULL } else { MAX_SMALL };
    let more = run(o) < most && (opened || !moves_on(reading));
    let mut questions = if more || opened || whole { shared(w, room) } else { Vec::new() };
    let reach = answers.as_ref().map(|q| reach(w, room, q, whole, &questions)).unwrap_or_default();
    // Once the staff is answered as a whole, no man asks about his own
    // coach or the staff again this meeting.
    if whole || o.room_asks.iter().any(|a| a.whole) {
        questions.retain(|q| !q.on.staff());
    }
    let ask = if more { pick(w, s, room, o, &questions) } else { None };
    let held = if opened { held(w, room, reading, o, ask.as_ref()) } else { Vec::new() };
    Some(Floor { ask, answers, reach, whole, held })
}

/// The men an answer reaches (item 2), each on the group of his own
/// question: the men who share the question on the table, and with an
/// answer about the whole staff every man waiting on a coach you took over.
fn reach(w: &World, room: &Room, q: &Raised, whole: bool, questions: &[Shared]) -> Vec<(Them, Item)> {
    let item_of = |on: &On| on.bloc(w).map_or(Item::Room, |b| b.item());
    let present: Vec<Them> = crowd::listeners(room).collect();
    let mut out: Vec<(Them, Item)> = Vec::new();
    if let Some(on) = &q.on {
        let item = item_of(on);
        out.extend(q.men.iter().filter(|m| present.contains(m)).map(|m| (*m, item.clone())));
    }
    if whole {
        for x in questions.iter().filter(|x| x.on.staff()) {
            let item = item_of(&x.on);
            for (m, _) in &x.men {
                if present.contains(m) && !out.iter().any(|y| y.0 == *m) {
                    out.push((*m, item.clone()));
                }
            }
        }
    }
    out
}

impl Floor {
    /// Who answers this line on the floor: the man who stands up to ask;
    /// else a man your line named; else the man who asked the question you
    /// just answered, for the men who share it; else a full room is quiet
    /// and a small one has its leader say so.
    pub fn voices(&self, w: &World, s: Option<&Scene>, room: &Room, reading: &Reading) -> Voices {
        let held = self.held.clone();
        if let Some(a) = &self.ask {
            return Voices { first: Some(a.who), own: false, held };
        }
        let present: Vec<Them> = crowd::listeners(room).collect();
        let asker = self.answers.as_ref().map(|q| q.who).filter(|x| present.contains(x));
        let by_name = reading
            .acts
            .iter()
            .find_map(|a| match a {
                Act::Question { about: Some(x), .. } if present.contains(x) => Some(*x),
                _ => None,
            })
            .or_else(|| {
                reading
                    .hits
                    .iter()
                    .find(|h| !matches!(h.item, Item::Room | Item::Group(_)) && present.contains(&h.on))
                    .map(|h| h.on)
            });
        if let Some(x) = by_name {
            return Voices { first: Some(x), own: Some(x) != asker, held };
        }
        if let Some(x) = asker {
            return Voices { first: Some(x), own: false, held };
        }
        if crowd::big(room) {
            return Voices { first: None, own: false, held };
        }
        let lead = crowd::leaders(w, s, room).first().copied().or_else(|| present.first().copied());
        Voices { first: lead, own: false, held }
    }

    /// The room's question this line answered, with the men it reached.
    pub fn answered(&self) -> Option<Answered> {
        let on = self.answers.as_ref()?.on.clone()?;
        Some(Answered { on, men: self.reach.iter().map(|x| x.0).collect(), whole: self.whole })
    }
}

/// The room's question on the table: one a man asked on the line before
/// this one, not yet answered.
pub fn on_table(o: &Open) -> Option<&Raised> {
    o.room_asks.iter().rev().find(|a| a.on.is_some() && a.line == o.lines && !a.answered)
}

/// The line takes up the question on the table: no dodge, and it does
/// something beyond a question, a hello or a goodbye, or it lands on
/// something narrower than the room as a whole (the men who asked, their
/// group, a man's pride). A line that only lands on the whole room is no
/// answer: "Anything else?" heard as a sting on the team isn't an answer to
/// the man who asked (the real-model replay), where "He's staying" heard on
/// the receivers is.
fn answers_it(r: &Reading) -> bool {
    !r.dodged
        && (r.acts.iter().any(|a| !matches!(a, Act::Question { .. } | Act::Greet | Act::End))
            || r.hits.iter().any(|h| h.item != Item::Room))
}

/// The line moves the meeting on: something new put to the room (a
/// request, a decision, an offer, a commitment, an invite, a threat) or a
/// goodbye. No hand goes up after it.
fn moves_on(r: &Reading) -> bool {
    r.acts.iter().any(|a| {
        matches!(
            a,
            Act::Request(_) | Act::Decision(_) | Act::Offer(_) | Act::Commit(_) | Act::Invite(_) | Act::Threat { .. }
        ) || matches!(a, Act::End)
    })
}

/// The questions asked in a row up to the last line: how far into one
/// opening of the floor the meeting is.
fn run(o: &Open) -> usize {
    let mut n = 0;
    let mut line = o.lines;
    for a in o.room_asks.iter().rev().filter(|a| a.on.is_some()) {
        if a.line != line {
            break;
        }
        n += 1;
        line = line.saturating_sub(1);
    }
    n
}

/// The points the room shares (item 1): each with the men it weighs on,
/// the one most at stake first. Only the room's own stakes: never a man's
/// own pay, job, portal, family, grades or health.
pub fn shared(w: &World, room: &Room) -> Vec<Shared> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    let men = crowd::players(w, room);
    if men.is_empty() {
        return Vec::new();
    }
    let sheets = claims::players(w, &men);
    let mut out: Vec<Shared> = Vec::new();
    let id_of = |i: usize| w.people[i].player.id;
    for (k, &i) in men.iter().enumerate() {
        let Some(sh) = sheets.get(k) else { continue };
        let who = Them::Player(id_of(i));
        let pos = Pos::of(w.people[i].player.position);
        let side = if pos.offense() { Bloc::Offense } else { Bloc::Defense };
        for p in sh.points.iter().filter(|p| p.whose != Whose::Yours) {
            match p.kind {
                Kind::NewCoach => {
                    let Some(c) = p.refs.iter().find_map(|r| match r {
                        Ref::Coach(c) => Some(*c),
                        _ => None,
                    }) else {
                        continue;
                    };
                    let name = coach_name(w, c);
                    let words = format!("what {name}, the new {}, is going to want from them", pos.coach_title());
                    push(&mut out, On::NewCoach(c), who, p.mind, Some(Bloc::Room(pos)), words);
                }
                Kind::RoomChanged => {
                    let names = p.get("names").unwrap_or("the new men").to_string();
                    let words = if p.is("change", "open") {
                        format!("who steps up at {} now that {names} is in the portal", pos.name())
                    } else {
                        format!("what {names} coming in means for the jobs at {}", pos.name())
                    };
                    push(&mut out, On::Room(pos as u8), who, p.mind, Some(Bloc::Room(pos)), words);
                }
                Kind::NewSystem => {
                    let system = p.get("system").unwrap_or("new system").to_string();
                    let words = format!("how fast they need to have the {system} down, and how it'll use them");
                    push(&mut out, On::System(pos.offense()), who, p.mind, Some(side), words);
                }
                Kind::ChartMove => {
                    let words = "how the depth chart gets set from here, and whether every job is open".to_string();
                    push(&mut out, On::Chart, who, p.mind, None, words);
                }
                Kind::SeasonEnded => {
                    let words = "what has to change after the season they just had".to_string();
                    push(&mut out, On::Season, who, p.mind, None, words);
                }
                Kind::Ahead => {
                    let what = p.get("what").unwrap_or("the next phase").to_string();
                    let when = p.get("when").map(|x| format!(" ({x})")).unwrap_or_default();
                    let words = format!("what you want from them before {what}{when}");
                    push(&mut out, On::Ahead, who, p.mind, None, words);
                }
                Kind::Suspended | Kind::RuleBreak => {
                    // His teammates at his spot carry it, not him: his own
                    // discipline is for your office.
                    let name = w.people[i].name.clone();
                    let words = if p.kind == Kind::Suspended {
                        format!("whether {name} will be back with them, and when")
                    } else {
                        format!("where things stand with {name} after the team rule he broke")
                    };
                    for &j in men.iter().filter(|&&j| j != i && Pos::of(w.people[j].player.position) == pos) {
                        push(
                            &mut out,
                            On::Teammate(id_of(i)),
                            Them::Player(id_of(j)),
                            TEAMMATE_SHARE * p.mind,
                            Some(Bloc::Room(pos)),
                            words.clone(),
                        );
                    }
                }
                _ => {}
            }
        }
        // A promise you made the room: the same words on the same day to
        // each man in it, while it is on his mind (`Kind::PromiseOpen`,
        // `Kind::PromiseBroken`).
        let to = PromiseTo::Player(id_of(i));
        for pr in w.folk.promises.iter().filter(|pr| pr.to == to && pr.kept != Some(true)) {
            let words = pr.kind.words();
            let Some(pt) = sh.points.iter().find(|x| {
                matches!(x.kind, Kind::PromiseOpen | Kind::PromiseBroken) && x.get("promise") == Some(words.as_str())
            }) else {
                continue;
            };
            let q = if pr.kept == Some(false) {
                format!("why your promise to them wasn't kept: {words}")
            } else {
                format!("where your promise to them stands: {words}")
            };
            push(&mut out, On::Promise(words.clone(), pr.made), who, pt.mind, None, q);
        }
    }
    // The coaches the last staff left you, while you haven't said whether
    // they stay: on the men each one coaches, a man close to him most. No
    // man asks it with that coach in the room (GM5): at the board of a
    // small room it waits for your office; along the wall of a full one it
    // is the room's question about the staff as a whole.
    let here: Vec<Them> = crowd::staff(room).collect();
    let big = crowd::big(room);
    for (c, role) in folk::facts::assistants(w, team) {
        if talk::stakes::holdover(w, c) != Some(Holdover::OnTheLine) {
            continue;
        }
        let in_room = here.contains(&Them::Coach(c));
        if in_room && !big {
            continue;
        }
        let name = coach_name(w, c);
        let (title, share) = match role {
            Role::PositionCoach(g) => (format!("the {}", g.coach_title()), 1.0),
            Role::OffensiveCoordinator => ("the offensive coordinator".to_string(), COORDINATOR_SHARE),
            Role::DefensiveCoordinator => ("the defensive coordinator".to_string(), COORDINATOR_SHARE),
            _ => continue,
        };
        let words = format!("whether {name} is staying on as {title}");
        for &i in &men {
            let pos = Pos::of(w.people[i].player.position);
            let his = match role {
                Role::PositionCoach(g) => g == pos,
                Role::OffensiveCoordinator => pos.offense(),
                Role::DefensiveCoordinator => !pos.offense() && pos != Pos::Specialists,
                _ => false,
            };
            if !his {
                continue;
            }
            let close = folk::bonds::close(w, id_of(i), Some(c));
            let stake = (HOLDOVER_SIZE * share * (0.75 + 0.5 * close)).min(1.0);
            let who = Them::Player(id_of(i));
            if in_room {
                push(&mut out, On::WholeStaff, who, stake, None, STAFF_WORDS.to_string());
            } else {
                push(&mut out, On::Holdover(c), who, stake, On::Holdover(c).bloc(w), words.clone());
            }
        }
    }
    // You, new: how you'll run things, and the money under a new staff.
    if let Some(fresh) = takeover_fresh(w, team) {
        let money = matches!(team, Team::College(p) if w.programs.get(p).is_some_and(|pr| crate::world::ncaa::nil_open(pr, w.year)));
        let share = match team {
            Team::College(p) => w.programs.get(p).is_some_and(|pr| crate::world::ncaa::shares_revenue(pr, w.year)),
            _ => false,
        };
        for &i in &men {
            let who = Them::Player(id_of(i));
            let care = |t: Trait| 1.0 + claims::CARE_SWING * talk::z(w, who, t);
            let words = "how you're going to run things, and whether every man gets a fair shot".to_string();
            push(&mut out, On::You, who, YOU_SIZE * fresh * care(Trait::Ambition), None, words);
            if money {
                let words = if share {
                    "whether the NIL and revenue share money stays the same under the new staff".to_string()
                } else {
                    "whether the NIL money stays the same under the new staff".to_string()
                };
                push(&mut out, On::Money, who, MONEY_SIZE * fresh * care(Trait::Greed), None, words);
            }
        }
    }
    // Last week's game, lost: on the men who played in it, and less on the
    // rest.
    let ts = claims::team(w, team);
    if let Some(g) = ts.get(Kind::LastGame).filter(|g| g.is("result", "loss")) {
        let opp = g.get("opp").unwrap_or("them").to_string();
        let words = format!("what went wrong against {opp}, and what has to change");
        for (k, &i) in men.iter().enumerate() {
            let played = sheets.get(k).is_some_and(|sh| sh.has(Kind::BigGame) || sh.has(Kind::BadGame));
            let stake = g.mind * if played { 1.0 } else { BENCH_SHARE };
            push(&mut out, On::Game, Them::Player(id_of(i)), stake, None, words.clone());
        }
    }
    let need = if crowd::big(room) { SHARE_FULL } else { SHARE_SMALL };
    out.retain(|q| q.men.len() >= need);
    for q in out.iter_mut() {
        q.men.sort_by(|a, b| b.1.total_cmp(&a.1));
    }
    out
}

/// The room's question about the staff you took over, asked with it in the
/// room.
const STAFF_WORDS: &str = "what happens with the staff, and whether their coaches are staying on";

/// One man on a shared point: the most it weighs on him, kept once.
fn push(out: &mut Vec<Shared>, on: On, who: Them, stake: f32, bloc: Option<Bloc>, words: String) {
    if stake < SHARE_MIN {
        return;
    }
    let stake = stake.min(1.0);
    match out.iter_mut().find(|q| q.on == on) {
        Some(q) => match q.men.iter_mut().find(|m| m.0 == who) {
            Some(m) => m.1 = m.1.max(stake),
            None => q.men.push((who, stake)),
        },
        None => out.push(Shared { on, men: vec![(who, stake)], bloc, words }),
    }
}

/// "Coach Hill".
fn coach_name(w: &World, c: usize) -> String {
    w.coaches.get(c).map_or("his coach".to_string(), |x| format!("Coach {}", crate::world::names::surname_of(&x.name)))
}

/// How fresh your takeover of this team is, 1 on the first day to 0.5 on
/// day `YOU_DAYS`; none after it, or with no takeover of this team.
fn takeover_fresh(w: &World, team: Team) -> Option<f32> {
    let t = w.folk.takeover.as_ref()?;
    if t.team != Some(team) {
        return None;
    }
    let days = t.started?.days_to(w.today);
    (0..=YOU_DAYS).contains(&days).then_some(1.0 - 0.5 * days as f32 / YOU_DAYS as f32)
}

/// Who stands up to ask, and what (item 1): the man and question with the
/// most stake times nerve times standing times trust, when it clears the
/// room's bar. A question asked already in this meeting isn't asked again;
/// a man who asked already asks again at `ASKED_AGAIN`; a man past his
/// walk-out point doesn't ask.
pub fn pick(w: &World, s: Option<&Scene>, room: &Room, o: &Open, questions: &[Shared]) -> Option<Asked> {
    let big = crowd::big(room);
    let leads: Vec<Them> = s.map(|s| super::gameday::group::leads(w, s)).unwrap_or_default();
    let room_k = if big { crowd::BIG_ROOM } else { 1.0 };
    let bar = if big { BAR_FULL } else { BAR_SMALL };
    let present: Vec<Them> = crowd::listeners(room).collect();
    let mut best: Option<(f32, usize, Them, f32)> = None;
    for (k, q) in questions.iter().enumerate() {
        if o.room_asks.iter().any(|a| a.on.as_ref() == Some(&q.on)) {
            continue;
        }
        for &(x, stake) in &q.men {
            if !present.contains(&x) || walks(w, x, o) {
                continue;
            }
            let again = o.room_asks.iter().filter(|a| a.who == x).count() as i32;
            let v = stake
                * crowd::bold(w, x)
                * standing(w, x, &leads, big)
                * (0.4 + talk::trust_of(w, x))
                * room_k
                * ASKED_AGAIN.powi(again);
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, k, x, stake));
            }
        }
    }
    let (v, k, who, stake) = best?;
    if v < bar {
        return None;
    }
    let q = &questions[k];
    let men: Vec<Them> = q.men.iter().map(|m| m.0).collect();
    let for_whom = for_whom(w, room, q);
    let verb = if q.bloc.is_some_and(|b| b.one()) || for_whom == "the whole room" { "wants" } else { "want" };
    Some(Asked {
        who,
        on: q.on.clone(),
        men,
        words: format!("he asks {}; {for_whom} {verb} to know", q.words),
        for_whom,
        tone: tone(w, who),
        stake,
    })
}

/// The question alone, without who asks it or who wants to know
/// ("whether Coach Hill is staying on as the defensive line coach").
pub fn question(words: &str) -> &str {
    let q = words.strip_prefix("he asks ").unwrap_or(words);
    q.split("; ").next().unwrap_or(q)
}

/// Who a question is asked for, in words: its group, the whole room, or
/// "a lot of the guys".
fn for_whom(w: &World, room: &Room, q: &Shared) -> String {
    if let Some(b) = q.bloc {
        return b.words(crowd::level(w));
    }
    let n = crowd::listeners(room).filter(|x| matches!(x, Them::Player(_))).count();
    if q.men.len() * 10 >= n * 9 { "the whole room".into() } else { "a lot of the guys".into() }
}

/// His standing in the room: in a full room a captain stands up first,
/// then a senior, a starter, anyone else; in a small room every man can.
fn standing(w: &World, x: Them, leads: &[Them], big: bool) -> f32 {
    if !big {
        return 1.0;
    }
    if leads.contains(&x) {
        return CAPTAIN;
    }
    let Them::Player(id) = x else { return OTHER };
    let Some(i) = folk::person(w, id) else { return OTHER };
    if Bloc::Seniors.has(w, i) {
        SENIOR
    } else if seen::starter(w, i) {
        STARTER
    } else {
        OTHER
    }
}

/// A man past his walk-out point at the room's heat doesn't stand up to
/// ask.
fn walks(w: &World, x: Them, o: &Open) -> bool {
    super::feel::boil(&super::makeup::makeup(w, x), o.heat) == Some(Boil::WalksOut)
}

/// How he asks it, by his trust in you and his mood, inside the respect a
/// player gives his head coach (the talks rule, Cain 2026-12-10).
pub fn tone(w: &World, x: Them) -> &'static str {
    let trust = talk::trust_of(w, x);
    let mood = match x {
        Them::Player(id) => folk::person(w, id).map_or(0.0, |i| w.people[i].mood),
        _ => 0.0,
    };
    if trust < 0.35 || mood <= -0.35 {
        "with an edge the men behind you share, wanting a straight answer, still with the respect a player gives his head coach"
    } else if trust >= 0.6 && mood >= -0.1 {
        "plainly and at ease, a fair question asked straight"
    } else {
        "respectfully and directly, the way a man asks for his teammates"
    }
}

/// The men with something on their mind who kept it to themselves when you
/// gave the room the floor: GM1's read (how low his mood is and how the
/// line took him, `crowd::WORRY`), the most worried first, at most three,
/// never the man who stands up to ask. A question the room shares is
/// asked for the room, so it doesn't send a man to your office.
fn held(w: &World, room: &Room, reading: &Reading, o: &Open, ask: Option<&Asked>) -> Vec<Them> {
    let takes = crowd::takes(w, room, reading, o);
    let at = |x: Them| takes.iter().find(|t| t.0 == x).map_or(0.0, |t| t.1);
    let mut v: Vec<(Them, f32)> = crowd::listeners(room)
        .filter(|x| ask.is_none_or(|a| a.who != *x))
        .filter_map(|x| {
            let mood = match x {
                Them::Player(id) => folk::person(w, id).map_or(0.0, |i| w.people[i].mood),
                _ => 0.0,
            };
            let worry = (-mood).max(0.0) + 5.0 * (-at(x)).max(0.0);
            (worry >= crowd::WORRY).then_some((x, worry))
        })
        .collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(3).map(|x| x.0).collect()
}

// ---------- item 2: the answer, for everyone who shares the question ----------

/// Your answer to the room's question on the table (item 2): every man it
/// reaches (`Floor::reach`) takes it as one of a group, the way a line to
/// his position room reaches him (sized as a room line on his own makeup,
/// inside his chips), each the way the line reached him, else the way it
/// reached the man who asked, else as a straight answer. The man who asked
/// keeps what your line said to him by name in its place.
pub fn answer(q: &Raised, reach: &[(Them, Item)], hits: Vec<Hit>) -> Vec<Hit> {
    let men: Vec<Them> = reach.iter().map(|x| x.0).collect();
    let general = |h: &Hit| matches!(h.item, Item::Room | Item::Group(_));
    let asker = hits.iter().find(|h| h.on == q.who && !general(h)).map(|h| h.how);
    let room_how = hits.iter().find(|h| general(h) && men.contains(&h.on)).map(|h| h.how);
    let fallback = room_how.or(asker).unwrap_or(How::Respected);
    let own: Vec<(Them, How)> =
        hits.iter().filter(|h| general(h) && men.contains(&h.on)).map(|h| (h.on, h.how)).collect();
    let mut out: Vec<Hit> = hits.into_iter().filter(|h| !(general(h) && men.contains(&h.on))).collect();
    for (m, item) in reach {
        if *m == q.who && asker.is_some() {
            continue;
        }
        let how = own.iter().find(|x| x.0 == *m).map_or(fallback, |x| x.1);
        out.push(Hit { on: *m, item: item.clone(), how });
    }
    out
}

/// A dodge of the room's question (item 2): a little with each man who
/// shares it, a room line's share of a dodge to his face.
pub fn dodged(w: &World, room: &Room, q: &Raised) -> Vec<Sized> {
    let k = super::gameday::group::ROOM_WEIGHT;
    crowd::listeners(room)
        .filter(|x| q.men.contains(x))
        .map(|x| {
            let mut s = hits::dodged(w, x);
            s.trust *= k;
            s.mood *= k;
            s
        })
        .collect()
}

/// The men a promise in this line is to (item 2): one made in your answer
/// to the room's question, to the room or to no one by name, is to every
/// man who shares the question; any other as `crowd::covers` reads it.
pub fn covers(
    w: &World,
    room: &Room,
    answered: Option<&Answered>,
    to: Option<Them>,
    kind: &str,
    answering: Them,
) -> Vec<Them> {
    if let Some(a) = answered
        && kind != "ahead_of"
        && to.is_none_or(|x| x == super::gameday::group::ROOM)
    {
        let v: Vec<Them> = crowd::listeners(room).filter(|x| a.men.contains(x)).collect();
        if !v.is_empty() {
            return v;
        }
    }
    crowd::covers(w, room, to, kind, answering)
}

// ---------- item 3: a question you leave open stays open ----------

/// A question the room asked and you left open (item 3).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Left {
    pub on: On,
    /// The man who asked it.
    pub who: Them,
    /// The question in the game's words ("he asks whether ...").
    pub words: String,
    /// The men still waiting on your answer.
    pub men: Vec<Them>,
    /// The day it was asked.
    pub day: Date,
    /// The weeks it has weighed so far.
    #[serde(default)]
    pub weeks: u8,
}

/// The meeting's questions you left open stay with the men who share them
/// (item 3), when the meeting ends; asked again in a later meeting, the men
/// join the same wait.
pub fn leave(w: &mut World, o: &Open) {
    let today = w.today;
    let left: Vec<Left> = o
        .room_asks
        .iter()
        .filter(|a| !a.answered)
        .filter_map(|a| {
            Some(Left {
                on: a.on.clone()?,
                who: a.who,
                words: a.words.clone(),
                men: a.men.clone(),
                day: today,
                weeks: 0,
            })
        })
        .collect();
    let m = &mut w.folk.live.persona.left;
    for l in left {
        match m.iter_mut().find(|x| x.on == l.on) {
            Some(x) => {
                for y in l.men {
                    if !x.men.contains(&y) {
                        x.men.push(y);
                    }
                }
            }
            None => m.push(l),
        }
    }
}

/// Your answer reached these men (item 3): the question is no longer open
/// for them, nor, with an answer about the whole staff, any question about
/// a coach you took over.
pub fn settle(w: &mut World, a: &Answered) {
    let m = &mut w.folk.live.persona.left;
    for l in m.iter_mut().filter(|l| l.on == a.on || (a.whole && l.on.staff())) {
        l.men.retain(|x| !a.men.contains(x));
    }
    m.retain(|l| !l.men.is_empty());
}

/// Whether the fact a question is about still stands: a holdover you
/// haven't decided on, a new coach still on your staff, a teammate still
/// around, a promise still open or broken. The rest stand until their weeks
/// run out.
pub fn holds(w: &World, on: &On) -> bool {
    match on {
        On::Holdover(c) => talk::stakes::holdover(w, *c) == Some(Holdover::OnTheLine),
        On::WholeStaff => Team::seat(w).is_some_and(|t| {
            folk::facts::assistants(w, t)
                .into_iter()
                .any(|(c, _)| talk::stakes::holdover(w, c) == Some(Holdover::OnTheLine))
        }),
        On::NewCoach(c) => Team::seat(w).is_some_and(|t| super::makeup::coach_team(w, *c) == Some(t)),
        On::Teammate(id) => folk::person(w, *id).is_some(),
        On::Promise(words, made) => {
            w.folk.promises.iter().any(|p| p.made == *made && p.kind.words() == *words && p.kept != Some(true))
        }
        _ => true,
    }
}

/// Each day: a question left open weighs `WAIT_MOOD` on each man still
/// waiting, once a week for `WAIT_WEEKS` weeks, and goes once its fact
/// changes or its weeks run out. His mood feeds the portal's day read.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.folk.live.persona.left.is_empty() {
        return;
    }
    let all = std::mem::take(&mut w.folk.live.persona.left);
    let roster: Vec<usize> = Team::seat(w).map(|t| t.roster(w)).unwrap_or_default();
    let mut keep: Vec<Left> = Vec::new();
    for mut l in all {
        if !holds(w, &l.on) {
            continue;
        }
        let due = (l.day.days_to(d) / 7).clamp(0, i32::from(WAIT_WEEKS));
        while i32::from(l.weeks) < due {
            for x in &l.men {
                if let Them::Player(id) = *x
                    && folk::person(w, id).is_some_and(|i| roster.contains(&i))
                {
                    wait(w, id);
                }
            }
            l.weeks += 1;
        }
        if l.weeks < WAIT_WEEKS {
            keep.push(l);
        }
    }
    w.folk.live.persona.left = keep;
}

/// One more week of waiting on your answer: one dated reason on his mood,
/// added to the week before's.
fn wait(w: &mut World, id: u32) {
    let today = w.today;
    let step = (WAIT_MOOD * 100.0).round() as i8;
    let mut found = false;
    if let Some(n) = w
        .folk
        .moods
        .iter_mut()
        .find(|x| x.0 == id)
        .and_then(|x| x.1.iter_mut().rev().find(|e| e.1 == Reason::OpenQuestion as u8))
    {
        n.0 = today;
        n.2 = n.2.saturating_sub(step);
        found = true;
    }
    if !found {
        talks::mood_event(w, id, Reason::OpenQuestion, -WAIT_MOOD);
        return;
    }
    if let Some(i) = folk::person(w, id) {
        let p = &mut w.people[i];
        p.mood = (p.mood - WAIT_MOOD).clamp(-1.0, 1.0);
    }
}

/// Whether an item's key is a question his room left open.
pub fn is_key(key: &str) -> bool {
    key.starts_with(KEY)
}

/// The questions his room left open, on his own card in a one-on-one: each
/// key and its words.
pub fn left_items(w: &World, id: u32) -> Vec<(String, String)> {
    let me = Them::Player(id);
    w.folk
        .live
        .persona
        .left
        .iter()
        .filter(|l| l.men.contains(&me))
        .map(|l| {
            (
                l.on.key(),
                format!("a question his room asked you and you left open: {}", folk::plain(question(&l.words))),
            )
        })
        .collect()
}

/// What such a question weighs when your line takes it up (`hits::weight`).
pub fn weight(w: &World, id: u32, key: &str) -> Option<f32> {
    let me = Them::Player(id);
    w.folk.live.persona.left.iter().any(|l| l.on.key() == key && l.men.contains(&me)).then_some(LEFT_WEIGHT)
}

/// A one-on-one where the ear heard your line take up a question his room
/// left open: it is no longer open for him (item 3).
pub fn heard(w: &mut World, hits: &[Sized]) {
    let done: Vec<(String, Them)> = hits
        .iter()
        .filter_map(|h| match &h.hit.item {
            Item::Point(k) if is_key(k) => Some((k.clone(), h.hit.on)),
            _ => None,
        })
        .collect();
    if done.is_empty() {
        return;
    }
    let m = &mut w.folk.live.persona.left;
    for (k, x) in done {
        for l in m.iter_mut().filter(|l| l.on.key() == k) {
            l.men.retain(|y| *y != x);
        }
    }
    m.retain(|l| !l.men.is_empty());
}

// ---------- the proxy pick: a line to one man is his ----------

/// Words that send a line to more than the man it names.
const MANY: &[&str] = &[
    "everyone",
    "everybody",
    "all of you",
    "all you",
    "you all",
    "y'all",
    "you guys",
    "this team",
    "the team",
    "whole team",
    "the room",
    "every one of you",
];

/// The man a line calls by name at its head ("Justice, ...", "Greene: ...",
/// "Alright, Justice Greene, ..."): one listener in the room whose first,
/// last or full name it is. None when two men share it, or for any other
/// line.
pub fn called(w: &World, room: &Room, words: &str) -> Option<Them> {
    let lower = words.to_lowercase().replace('\u{2019}', "'");
    let mut rest = lower.trim_start();
    for lead in ["alright,", "all right,", "okay,", "ok,", "hey,", "hey", "listen,", "look,", "now,", "so,"] {
        if let Some(r) = rest.strip_prefix(lead) {
            rest = r.trim_start();
        }
    }
    let cut = rest.find([',', ':', ';', '!', '?', '\u{2014}'])?;
    let head = rest[..cut].trim();
    if head.is_empty() || head.split_whitespace().count() > 3 {
        return None;
    }
    let mut found: Option<Them> = None;
    for x in crowd::listeners(room) {
        let Them::Player(id) = x else { continue };
        let Some(i) = folk::person(w, id) else { continue };
        let full = w.people[i].name.to_lowercase();
        let first = full.split_whitespace().next().unwrap_or("");
        let last = crate::world::names::surname_of(&full);
        if head == full || head == first || head == last {
            if found.is_some() {
                return None;
            }
            found = Some(x);
        }
    }
    found
}

/// A line to one man is his (the night proxy's pick, Cain to confirm): a
/// line that calls one man in the room by name at its head lands on him,
/// and the others hear it said to him, not as said to each man of his
/// group or of the room. The ear's hits on the whole room or a group move
/// to him (a want of the room's on his own want, anything else on his
/// pride), unless the line has hits on him already or speaks to more than
/// him ("all of you", "the team").
pub fn to_one(w: &World, room: &Room, words: &str, mut r: Reading) -> Reading {
    let Some(him) = called(w, room, words) else { return r };
    let lower = words.to_lowercase();
    if MANY.iter().any(|m| lower.contains(m)) || crowd::addressed(words).is_some() {
        return r;
    }
    let all = super::gameday::group::ROOM;
    let general = |h: &Hit| h.on == all || Bloc::of(h.on).is_some();
    let own = r.hits.iter().any(|h| h.on == him);
    let mut out: Vec<Hit> = Vec::new();
    for h in r.hits.drain(..) {
        if !general(&h) {
            out.push(h);
            continue;
        }
        if own {
            continue;
        }
        let item = match h.item {
            Item::Want(k) => Item::Want(k),
            _ => Item::Pride,
        };
        let moved = Hit { on: him, item, how: h.how };
        if !out.contains(&moved) {
            out.push(moved);
        }
    }
    r.hits = out;
    r
}
