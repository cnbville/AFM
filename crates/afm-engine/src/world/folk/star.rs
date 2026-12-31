//! What your star asks for, and what your yes holds you to
//! (`Kind::StarPower`; `life::star_open`, `star_answer`).
//!
//! A yes used to be worth its mood and trust and nothing after: no promise
//! was made, so nothing ever checked it. Now what he asks for is one thing
//! the world can check, fit to the spot he plays, and a yes puts it on the
//! ledger of your promises, judged on what really happened and as dear to
//! break as any other:
//!
//! - he lost his job: he wants it back (`PromiseKind::Start`);
//! - a back, a receiver, a tight end: more of the ball
//!   (`PromiseKind::Touches`);
//! - a quarterback: the freedom to change the play at the line, or with it
//!   already his, the offense on his arm;
//! - a man on the line of the defense: stunts to free him up; a
//!   linebacker: to be sent; a corner: man coverage;
//! - anyone else, or a man who gets that already: your word that the job is
//!   his (`PromiseKind::Start`);
//! - the coordinator of his side gone (`Fact::CoachJob`, `Mark::Isnt`), or
//!   with none to blame, his side out of the system it runs
//!   (`Fact::System`).
//!
//! Your yes doesn't touch the game plan: a promise on usage starts with its
//! plan setting off (`Terms::off`), so your staff warns you before each
//! game until you turn it on or do it yourself. "A voice, not a veto"
//! promises nothing the world can check, and says so.
//!
//! Which ask fits which spot, the numbers and the days are Claude's picks
//! (proposed, not confirmed).

use super::parts::{self, About, Ctx, Fact, Mark, Part, Shape, When, catalogue, warn};
use super::promise::{self, Terms};
use super::talks::{self, PromiseKind, PromiseTo};
use super::usage::{self, Usage};
use super::{Team, coach_link, person};
use crate::calendar::{Date, date_text};
use crate::positions::Position;
use crate::world::World;
use crate::world::coach::Role;

/// A coordinator is given at least this many days to be gone by.
const NOTICE: i32 = 21;
/// Let go after the season, he is gone within this many days of its end.
const AFTER_SEASON: i32 = 30;
/// A new system is on the field this many days after its install.
const INSTALLED: i32 = 7;
/// Throws a game for a quarterback with no game to read.
const THROWS: f32 = 30.0;

/// What he asks of you.
#[derive(Clone, Debug)]
pub(crate) struct Ask {
    /// What he wants, for the scene.
    pub wants: String,
    /// His own line.
    pub line: &'static str,
    /// What your yes holds you to, in words.
    pub terms: String,
    /// Open promises of yours a yes goes against, in words.
    pub against: Vec<String>,
    what: Holds,
}

#[derive(Clone, Debug)]
enum Holds {
    Kind(PromiseKind),
    Usage(Usage),
    Part(Box<Part>),
}

/// Whether he is on the offense's side of a quarrel with a coordinator.
fn on_offense(pos: Position) -> bool {
    super::seen::offense(pos) || pos.is_specialist()
}

/// The coordinator of his side of the ball, unless you hold the job.
fn coordinator(w: &World, team: Team, offense: bool) -> Option<(usize, Role)> {
    let role = if offense { Role::OffensiveCoordinator } else { Role::DefensiveCoordinator };
    let me = w.career.as_ref().map(|c| c.coach);
    catalogue::staff(w, team).into_iter().find(|x| x.1 == role && Some(x.0) != me)
}

/// The day a coordinator is gone by: before the next season's opener out of
/// season, else once this one is over.
fn gone_by(w: &World) -> Date {
    let end = promise::season_ahead_end(w, w.today);
    let opener = promise::opener_ahead(w, w.today);
    if opener < end && w.today.days_to(opener) >= NOTICE { opener } else { end.add(AFTER_SEASON) }
}

fn part(w: &World, fact: Fact, about: About, arg: u16, day: Date) -> Part {
    Part {
        fact,
        about,
        arg,
        mark: Mark::Isnt,
        n: 0.0,
        when: When::By,
        from: w.today,
        day,
        year: 0,
        base: 0.0,
        usage: None,
        weight: 1.0,
        done: None,
        on: None,
    }
}

/// What player `i`, a star of your `team`, asks for: `coach` when it is his
/// coordinator he has had enough of, else how he is used.
pub(crate) fn ask(w: &World, team: Team, i: usize, coach: bool) -> Ask {
    let his = if coach { coordinator_gone(w, team, i) } else { None };
    his.unwrap_or_else(|| more(w, team, i))
}

fn coordinator_gone(w: &World, team: Team, i: usize) -> Option<Ask> {
    let pos = w.people[i].player.position;
    let offense = on_offense(pos);
    let to = PromiseTo::Player(w.people[i].player.id);
    let line = "With respect, Coach, this scheme isn't working and everybody in that room knows it.";
    let (wants, against, p) = match coordinator(w, team, offense) {
        Some((c, role)) => (
            format!("He wants {} gone, and he says the room agrees.", coach_link(w, c)),
            warn::breaks(w, warn::Act::Fire(c)),
            part(w, Fact::CoachJob, About::Coach(c as u32), catalogue::role_code(role), gone_by(w)),
        ),
        // Nobody to blame but the system: his side out of what it runs,
        // which changes on the next install.
        None => {
            let inst = catalogue::installed(w, team)?;
            let arg = match pos {
                _ if offense => catalogue::system_code(0, inst.off),
                Position::EDGE | Position::DT => catalogue::system_code(1, inst.front),
                _ => catalogue::system_code(2, inst.shell),
            };
            let day = super::install_meet::next_install(w)?.add(INSTALLED);
            let p = part(w, Fact::System, About::Team, arg, day);
            (
                format!("He wants you out of {}, and he says the room agrees.", catalogue::system_words(arg)?),
                Vec::new(),
                p,
            )
        }
    };
    let terms = catalogue::part_words(w, to, &p);
    Some(Ask { wants, line, terms, against, what: Holds::Part(Box::new(p)) })
}

/// How he wants to be used, by his spot and by what he gets now.
fn more(w: &World, team: Team, i: usize) -> Ask {
    use Position as P;
    let pos = w.people[i].player.position;
    let games = "in 3 of every 4 games he's healthy for";
    let kind = |k: PromiseKind, wants: &str, line, terms: String| Ask {
        wants: wants.into(),
        line,
        terms,
        against: Vec::new(),
        what: Holds::Kind(k),
    };
    // On the bench he wants the job, whatever his spot.
    if promise::place_rank(w, i) > 0 {
        return kind(
            PromiseKind::Start,
            "He wants his starting job back.",
            "I'm better than what's out there, Coach, and I'm watching it. I want my job back.",
            format!("he starts {games}"),
        );
    }
    if matches!(pos, P::RB | P::WR | P::TE) {
        return kind(
            PromiseKind::Touches,
            "He wants the ball more.",
            "I'm the best player on this team. I need the ball in my hands when it matters.",
            format!(
                "at least {} touches a game, {games}",
                promise::touches_bar(promise::base_now(w, i, PromiseKind::Touches))
            ),
        );
    }
    // Your games keep every play above high school; a high school's keep the
    // box score, which can't say how a man was used.
    let plays = !matches!(team, Team::High(_));
    let term = |key: &str, n: Option<f32>| usage::read(pos, key, n, None, false, "", 0, 0, 0, 0, 0);
    // What he'd ask for, unless he gets it already.
    let short = |key: &str| {
        let u = term(key, None).filter(|_| plays)?;
        (usage::lately(w, i, &u).unwrap_or(0.0) < f64::from(u.n)).then_some(u)
    };
    let asked = match pos {
        P::QB => short("audibles")
            .map(|u| {
                (
                    u,
                    "He wants a say in the offense: the freedom to change the play at the line.",
                    "I see it before the snap, Coach. Let me get us out of a bad play.",
                )
            })
            .or_else(|| {
                let now = term("throws", None).and_then(|u| usage::lately(w, i, &u));
                let n = now.map_or(THROWS, |x| (x.round() as f32).max(1.0));
                term("throws", Some(n)).map(|u| {
                    (u, "He wants the offense on his arm.", "Put it on my arm, Coach. I'll win you football games.")
                })
            }),
        P::EDGE | P::DT => short("stunts").map(|u| {
            (
                u,
                "He wants the front to work for him: more stunts to free him up.",
                "I'm running into bodies all day. Move me around and let me hunt.",
            )
        }),
        P::LB => short("blitzes").map(|u| (u, "He wants to be sent more.", "Send me, Coach. I can get home.")),
        P::CB => short("man").map(|u| {
            (u, "He wants to play more man coverage.", "Put me on their best man and leave me there. That's my game.")
        }),
        _ => None,
    };
    match asked {
        Some((u, wants, line)) => Ask {
            wants: wants.into(),
            line,
            terms: format!("{}, {games}", u.words()),
            against: Vec::new(),
            what: Holds::Usage(u),
        },
        None => kind(
            PromiseKind::Start,
            "He wants your word that the job is his.",
            "I'm the best you've got at my spot. I want to hear from you that it's mine.",
            format!("he starts {games}"),
        ),
    }
}

/// Your yes: what he asked for goes on the ledger, unless he holds your
/// open word on it already. Returns the promise's index.
pub(crate) fn promised(w: &mut World, id: u32, a: &Ask) -> Option<usize> {
    let i = person(w, id)?;
    let to = PromiseTo::Player(id);
    let held = |w: &World, f: &dyn Fn(&talks::Promise) -> bool| {
        w.folk.promises.iter().position(|p| p.to == to && p.kept.is_none() && f(p))
    };
    match &a.what {
        Holds::Kind(k) => {
            if let Some(x) = held(w, &|p| p.kind == *k) {
                return Some(x);
            }
            talks::promise(w, to, *k, 0);
            Some(w.folk.promises.len() - 1)
        }
        Holds::Usage(u) => {
            if let Some(x) =
                held(w, &|p| p.kind == PromiseKind::Usage && p.terms.usage.is_some_and(|v| v.same_thing(u)))
            {
                return Some(x);
            }
            Some(talks::promise_usage(w, id, Terms { usage: Some(*u), off: true, ..Terms::default() }))
        }
        Holds::Part(p) => {
            let mut shape = Shape {
                parts: vec![(**p).clone()],
                pay: w.people[i].nil_paid() as f32,
                walk_on: w.people[i].walk_on,
                ..Shape::default()
            };
            shape.plain = catalogue::plain(w, to, &shape);
            let c = Ctx { to, family: false };
            parts::repeat(w, &c, &shape).or_else(|| parts::log(w, &c, shape, false, false).ok())
        }
    }
}

/// What your yes holds you to, for the answer's hint.
pub(crate) fn hint(a: &Ask) -> String {
    let mut s = format!("He'll hold you to it: {}.", a.terms);
    for x in &a.against {
        s.push(' ');
        s.push_str(x);
    }
    s
}

/// What your yes came to, for the meeting's outcome.
pub(crate) fn outcome(w: &World, k: usize, a: &Ask) -> String {
    let p = &w.folk.promises[k];
    let plan =
        if p.terms.off { " Your game plan is as it was: the setting for it is off until you turn it on." } else { "" };
    format!("You gave him your word: {}. It's on your promises, judged {}.{plan}", a.terms, date_text(p.due))
}
