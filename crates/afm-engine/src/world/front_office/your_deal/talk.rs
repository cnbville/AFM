//! One round at a table: you put up a whole deal, he answers.
//!
//! He gives a part of the way from where he stands to the lower of your ask
//! and his own limit, less each round, by how he is with money, how much he
//! wants you, his patience and how well you bargain (the pace every hidden
//! number in the game climbs or falls at, `folk::persona::haggle`). What
//! you gave up he keeps, what matters most to you comes first, then your
//! other asks from the cheapest up, and the pay last. A thing that can't be
//! split (a project, the last word on the roster, the offset) he gives
//! whole or not at all.
//!
//! Past his limit he says so: "that's my last number". Some say it early.
//! Push on after a true one and a man who has other names on his list calls
//! the next one.

use super::price::{EXIT_MOST, Price, said, said_bonus};
use super::{
    Answer, Package, Round, SCHOOL_STAFF, STAFF_MOST, STAFF_STEP, Table, Term, Which, Why, across, agent, draw,
    longest, open_terms, put, table, words,
};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::folk::Team;
use crate::world::folk::persona::haggle;
use crate::world::front_office::{key_n, market};

/// The most rounds that move him.
pub const ROUNDS: usize = haggle::ROUNDS as usize;
/// Rounds past his last number he still sits through.
const PATIENCE: usize = 2;
/// How far into what he has left he goes for something he can't split, by
/// round.
const WHOLE: [f64; 4] = [0.6, 0.75, 0.9, 1.0];
/// An ask this far past his limit isn't a number he answers.
const WILD: f64 = 1.25;
/// This close to his limit he says it's his last number.
const NEAR: f64 = 0.985;
/// A bluff you call costs him: the round brings this much of what it would
/// have.
const CALLED: f64 = 1.5;
/// How often a man with no honesty at all calls a number his last that
/// isn't, a round.
const BLUFF: f64 = 0.6;
/// How often he ends it when you push past his true last number, at the
/// least he can want you.
const WALK: f64 = 0.6;
/// What your boss's trust loses to an ask out of this world, and to one
/// more push after his last word.
const WILD_COST: f32 = -0.02;
const PUSH_COST: f32 = -0.03;
/// What a point of bargaining over the middle is worth to his pace.
const SKILL: f64 = 0.012;

const EPS: f64 = 1e-6;

/// Names a table for its draws.
pub(super) fn id(t: &Table) -> u64 {
    Team::from_employer(t.employer).key() << 20 ^ t.opened.0 as u64
}

/// His limit, all of it counted, a year.
fn limit(p: &Price, t: &Table) -> f64 {
    p.cost(&t.first) + t.room
}

/// Your ask inside what the job can sign: closed terms stay as they lie,
/// the rest within its bounds and in the steps people talk in.
pub fn clean(w: &World, t: &Table, ask: &Package) -> Package {
    let open = open_terms(w, t.employer, t.role);
    let mut p = t.now.clone();
    for x in Term::ALL {
        if open.contains(&x) {
            p.take(x, ask);
        }
    }
    let school = matches!(t.employer, Employer::HighSchool(_));
    if open.contains(&Term::Salary) {
        p.salary = if (p.salary - t.now.salary).abs() < 1.0 { t.now.salary } else { said(p.salary.max(1_000.0)) };
    }
    p.years = p.years.clamp(1, longest(w, t.employer, t.role).max(t.now.years));
    p.buyout = (p.buyout.clamp(0.0, 1.0) * 100.0).round() / 100.0;
    p.exit = (p.exit.clamp(0.0, EXIT_MOST.max(t.now.exit)) * 100.0).round() / 100.0;
    p.roll = p.roll.map(|n| n.clamp(4, 17));
    p.staff = if school {
        if p.staff > 0.0 { SCHOOL_STAFF } else { 0.0 }
    } else {
        ((p.staff.clamp(0.0, STAFF_MOST) / STAFF_STEP).round() * STAFF_STEP * 100.0).round() / 100.0
    };
    // The same marks in the same order, each at a sum of its own.
    p.bonuses = t
        .now
        .bonuses
        .iter()
        .map(|b| {
            let asked = p.bonuses.iter().find(|x| x.mark == b.mark).map_or(b.pays, |x| x.pays);
            let pays = if (asked - b.pays).abs() < 1.0 {
                b.pays
            } else {
                said_bonus(asked.clamp(0.0, t.now.salary.max(p.salary)))
            };
            super::Bonus { mark: b.mark, pays }
        })
        .collect();
    p
}

/// Whether a term can be given in part. At a high school the staff's money
/// is one stipend: a man or none.
fn splits(t: Term, school: bool) -> bool {
    !matches!(t, Term::Offset | Term::Facility | Term::Say) && !(school && t == Term::Staff)
}

/// As much of one term as fits under `target`, in the steps people talk in.
fn part(p: &Price, out: &Package, ask: &Package, t: Term, target: f64) -> Option<Package> {
    let fits = |q: &Package| p.cost(q) <= target && q.better(t, out) > EPS;
    let mut q = out.clone();
    match t {
        Term::Salary => {
            let each = p.adds(t, out, ask) / (ask.salary - out.salary);
            let mut x = out.salary + (target - p.cost(out)).max(0.0) / each.max(0.1);
            // Down to a round sum that fits.
            for _ in 0..3 {
                q.salary = said(x).min(ask.salary);
                if fits(&q) {
                    return Some(q);
                }
                x *= 0.99;
            }
            None
        }
        Term::Years => (out.years + 1..ask.years).rev().find_map(|y| {
            q.years = y;
            fits(&q).then(|| q.clone())
        }),
        Term::Buyout | Term::Exit | Term::Staff => {
            let (from, to) = match t {
                Term::Buyout => (out.buyout, ask.buyout),
                Term::Exit => (out.exit, ask.exit),
                _ => (out.staff, ask.staff),
            };
            let step = if t == Term::Exit { 0.02 } else { 0.05 };
            let n = ((to - from).abs() / step).ceil() as i32 - 1;
            (1..=n).rev().find_map(|k| {
                let x = ((from + (to - from).same_signum() * step * f64::from(k)) * 100.0).round() / 100.0;
                match t {
                    Term::Buyout => q.buyout = x,
                    Term::Exit => q.exit = x,
                    _ => q.staff = x,
                }
                fits(&q).then(|| q.clone())
            })
        }
        // A year at more wins than you asked.
        Term::Roll => {
            let (low, high) = (ask.roll? + 1, out.roll.unwrap_or(12));
            (low..high).find_map(|n| {
                q.roll = Some(n);
                fits(&q).then(|| q.clone())
            })
        }
        Term::Bonuses => (1..10).rev().find_map(|k| {
            let f = f64::from(k) / 10.0;
            for (b, (a, o)) in q.bonuses.iter_mut().zip(ask.bonuses.iter().zip(&out.bonuses)) {
                b.pays = if a.pays > o.pays { said_bonus(o.pays + f * (a.pays - o.pays)).max(o.pays) } else { a.pays };
            }
            fits(&q).then(|| q.clone())
        }),
        Term::Offset | Term::Facility | Term::Say => None,
    }
}

/// His counter: from what lies on the table, less what you gave up, as far
/// towards your ask as `target` goes. One thing he can't split may take him
/// as far as `whole`. At a high school (`school`) the pay isn't his to give.
fn counter(
    p: &Price,
    now: &Package,
    ask: &Package,
    lead: Option<Term>,
    (target, whole): (f64, f64),
    school: bool,
) -> Package {
    let mut out = now.clone();
    for t in Term::ALL {
        if ask.better(t, now) < -EPS {
            out.take(t, ask);
        }
    }
    let wanted = |t: Term| ask.better(t, now) > EPS;
    let mut order: Vec<Term> =
        Term::ALL.into_iter().filter(|&t| wanted(t) && t != Term::Salary && Some(t) != lead).collect();
    order.sort_by(|&a, &b| p.adds(a, now, ask).same_cmp(&p.adds(b, now, ask)));
    if let Some(t) = lead.filter(|&t| wanted(t)) {
        order.insert(0, t);
    }
    if wanted(Term::Salary) && lead != Some(Term::Salary) {
        order.push(Term::Salary);
    }
    let mut stretched = false;
    let mut gave = false;
    for t in order {
        let mut q = out.clone();
        q.take(t, ask);
        let c = p.cost(&q);
        let stretch = !splits(t, school) && !stretched && c <= whole;
        if c <= target || stretch {
            stretched |= c > target;
            out = q;
            gave = true;
        } else if splits(t, school)
            && let Some(q) = part(p, &out, ask, t, target)
        {
            out = q;
            gave = true;
        }
    }
    // What he can't do he makes up for on the pay, where there is a pay to
    // talk about.
    if !gave && !school && !wanted(Term::Salary) {
        let mut more = out.clone();
        more.salary = out.salary * 1.05;
        if let Some(q) = part(p, &out, &more, Term::Salary, target) {
            out = q;
        }
    }
    out
}

/// One round. You (or your agent) put up `ask`, with the term that matters
/// most to you first in `lead`.
pub fn step(w: &mut World, which: Which, ask: &Package, lead: Option<Term>, by_agent: bool) -> Result<Round, String> {
    let mut t = table(w, which).ok_or("That offer is gone.")?;
    if t.until < w.today {
        return Err("That offer has run out.".into());
    }
    if t.agreed {
        return Err("You two have shaken on it. Sign it, or leave it.".into());
    }
    if t.rounds.len() >= ROUNDS + PATIENCE {
        return Err("There is nothing more to say across this table. Sign it, or leave it.".into());
    }
    if open_terms(w, t.employer, t.role).is_empty() {
        return Err("There is nothing to talk about in this one: the district's pay scale sets it.".into());
    }
    let ask = clean(w, &t, ask);
    if ask == t.now {
        return Err("That is what lies on the table already. Change a term first.".into());
    }
    let man = across(w, t.employer, t.role);
    let price = Price::of(w, t.employer, t.role);
    let top = limit(&price, &t);
    let (now, want) = (price.cost(&t.now), price.cost(&ask));
    let n = t.rounds.len();
    let was = t.now.clone();
    let mut next = was.clone();
    let mut pushed = false;
    let answer = if want <= now + 1.0 {
        // A trade that costs him nothing more, or less than he has offered.
        next = ask.clone();
        Answer::Yes
    } else if t.last && !t.bluff {
        pushed = true;
        let walks = (1.0 - t.want) * WALK;
        if t.why == Why::Job && draw(w, 0x21 + n as u64, id(&t)) < walks { Answer::Walked } else { Answer::Held }
    } else if want > top * WILD {
        t.want = (t.want - 0.08).max(0.1);
        Answer::Wild
    } else {
        let greed = (man.tight - 10.0) / 10.0;
        let pace = (haggle::pace(greed, t.want, man.patience / 20.0) + SKILL * (agent::skill(w, by_agent) - 10.0))
            .clamp(0.12, 0.75);
        let give = pace * haggle::DECAY.same_powi(n as i32) * if t.last { CALLED } else { 1.0 };
        let target = now + give * (want.min(top) - now).max(0.0);
        let whole = now + WHOLE[n.min(WHOLE.len() - 1)] * (top - now).max(0.0);
        if want <= target * (1.0 + haggle::CLOSE) && want <= top {
            next = ask.clone();
        } else {
            let school = matches!(t.employer, Employer::HighSchool(_));
            next = counter(&price, &was, &ask, lead, (target, whole), school);
        }
        if next == ask {
            Answer::Yes
        } else if Term::ALL.iter().any(|&x| next.better(x, &was) > EPS) {
            Answer::Moved
        } else {
            // He takes nothing for nothing.
            next = was.clone();
            Answer::Held
        }
    };
    let done = n + 1;
    let (mut last, mut bluff) = (false, false);
    if !matches!(answer, Answer::Yes | Answer::Walked) {
        let real = pushed || price.cost(&next) >= price.cost(&t.first) + NEAR * t.room || done >= ROUNDS;
        let before = t.rounds.iter().any(|r| r.last);
        bluff = !real
            && !before
            && done >= 2
            && draw(w, 0x31 + n as u64, id(&t)) < (1.0 - man.honesty / 20.0).max(0.0) * BLUFF;
        last = real || bluff;
    }
    if t.why != Why::Job && (pushed || answer == Answer::Wild) {
        w.folk.mine.nudge(man.key, if pushed { PUSH_COST } else { WILD_COST });
    }
    let salt = id(&t) ^ (n as u64) << 56;
    let mut round = Round {
        said: String::new(),
        tell: words::tell(w, &t, &man, price_left(&price, &t, &next), answer, (last, bluff), salt),
        asked: ask.clone(),
        now: next.clone(),
        lead,
        answer,
        last,
        agent: by_agent,
    };
    round.said = words::reply(w, &t, &man, &was, &round, salt);
    t.now = next;
    t.asked = Some(ask);
    t.last = last;
    t.bluff = bluff;
    t.agreed = answer == Answer::Yes;
    t.rounds.push(round.clone());
    if answer == Answer::Walked {
        if let Which::Offer(k) = which {
            market::withdrawn(w, k);
        }
        return Ok(round);
    }
    put(w, which, t);
    Ok(round)
}

/// The share of what he had to give that is still in his pocket.
fn price_left(p: &Price, t: &Table, next: &Package) -> f64 {
    if t.room <= 0.0 { 0.0 } else { ((limit(p, t) - p.cost(next)) / t.room).clamp(0.0, 1.0) }
}

/// What you make of him, in words, with how sure you are of it. Your
/// agent's read takes over where he bargains better than you.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub text: String,
    pub sure: &'static str,
    /// Your agent's, by name; none for your own.
    pub agent: Option<String>,
    /// Whether it says there is nothing more in it.
    pub done: bool,
}

/// Your read of the man across the table as it stands.
pub fn read(w: &World, t: &Table) -> Option<Read> {
    if t.agreed || open_terms(w, t.employer, t.role).is_empty() {
        return None;
    }
    let man = across(w, t.employer, t.role);
    let him = man.pro().he();
    let r = agent::reader(w);
    let n = t.rounds.len() as u64;
    let at = id(t) ^ n << 56 ^ u64::from(r.name.is_some()) << 55;
    if t.last {
        // Right more often the better the reader: the read a general manager
        // gets of a player's agent (`nfl::claim_parts`).
        let p = (0.55 + 0.03 * (r.skill - 10.0)).clamp(0.3, 0.95);
        let right = draw(w, 0x41, at) < p;
        // An agent who wants the deal done says the man means it.
        let real = (if right { !t.bluff } else { t.bluff }) || draw(w, 0x42, at) < r.lean;
        let sure = sureness(p > 0.75, p > 0.6);
        let text = if real {
            format!("{him} means it: that's all there is")
        } else {
            format!("{him} has more, whatever {him} says")
        };
        return Some(Read { text: crate::text::upper_first(&text) + ".", sure, agent: r.name, done: real });
    }
    let p = Price::of(w, t.employer, t.role);
    let left = (limit(&p, t) - p.cost(&t.now)) / t.now.salary.max(1.0);
    let width = (0.22 - 0.01 * (r.skill - 10.0)).clamp(0.08, 0.35);
    // His read of the size of it, a wrong one by a share of the size.
    let seen = left * (1.0 + 2.0 * width * key_n(w, 0xDEA1_0043, at)) * (1.0 - 0.5 * r.lean);
    let text = match seen {
        x if x > 0.15 => format!("{him} would go a good deal further"),
        x if x > 0.08 => format!("{him} has a fair bit left"),
        x if x > 0.03 => format!("{him} has a little left"),
        _ => format!("{him} is about at the end of it"),
    };
    Some(Read {
        text: crate::text::upper_first(&text) + ".",
        sure: sureness(width < 0.14, width < 0.2),
        agent: r.name,
        done: false,
    })
}

fn sureness(fairly: bool, some: bool) -> &'static str {
    if fairly {
        "fairly sure"
    } else if some {
        "not certain"
    } else {
        "a guess"
    }
}

/// Whether one more push may end it: a job's last number, whatever he has
/// behind it.
pub fn risky(t: &Table) -> bool {
    t.last && t.why == Why::Job
}

/// Whether there is another round in it.
pub fn can_ask(w: &World, t: &Table) -> bool {
    !t.agreed
        && t.until >= w.today
        && t.rounds.len() < ROUNDS + PATIENCE
        && !open_terms(w, t.employer, t.role).is_empty()
}
