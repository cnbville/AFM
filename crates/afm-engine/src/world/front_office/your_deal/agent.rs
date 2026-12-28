//! Your agent (people topic 11): one of the agents who represent the pros
//! (`pro::market::agents`), hired for your own deals. He reads the man
//! across the table for you where he bargains better than you do, and he
//! can do the talking; you still sign. He takes his share of the pay.
//!
//! A good one brings more out of a table. One who isn't straight with you
//! would rather have a deal done today than a better one next week, and you
//! only find that out by working with him.
//!
//! Sizes are proposed, not confirmed.

use super::price::Price;
use super::talk::{self, ROUNDS};
use super::{Package, Term, Which, across, draw, longest, open_terms, table};
use crate::calendar::Date;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::front_office::{market, nfl};
use crate::world::pro::market::clients;

/// What an agent takes of a coach's pay: 4% in The Legacy Agency's 2017
/// suit over Mick Cronin's deal. (The players' union caps its agents at 3%.)
pub const FEE: f64 = 0.04;
/// The name (1-20) the big agencies and the middle ones ask of a client.
const BIG_NAME: [f64; 2] = [12.0, 8.0];
/// How many you hear about at a time.
const LISTED: usize = 6;

/// The agent who works for you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct YourAgent {
    pub agent: usize,
    pub since: Date,
}

/// One you could hire.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub agent: usize,
    pub name: String,
    pub agency: String,
    /// 1 a small shop to 3 one of the biggest.
    pub size: u8,
    pub she: bool,
    /// The men in pro football he works for today.
    pub clients: u32,
    /// What people say he gets for his clients.
    pub known: &'static str,
    /// He looked after you in your playing days.
    pub old: bool,
    /// Why he won't take you, when he won't.
    pub no: Option<String>,
}

/// Who reads the table for you.
pub(super) struct Reader {
    pub skill: f64,
    /// How far he leans to "sign it": an agent's want for the fee.
    pub lean: f64,
    pub name: Option<String>,
}

/// The agent who works for you, if you have one.
pub fn working(w: &World) -> Option<&crate::world::pro::market::Agent> {
    let a = w.career.as_ref()?.deal.agent?;
    w.market.agents.get(a.agent)
}

/// Who puts your name about when you'd rather not do it yourself: your
/// agent, or a friend in the business while you have none.
pub(crate) fn go_between(w: &World) -> &'static str {
    if working(w).is_some() { "your agent" } else { "a friend in the business" }
}

/// The agent who works for you, for the page: what a candidate shows, and
/// since when.
pub fn yours(w: &World) -> Option<(Candidate, Date)> {
    let a = w.career.as_ref()?.deal.agent?;
    let old = crate::world::folk::network::your_old_agent(w) == Some(a.agent);
    w.market.agents.get(a.agent).map(|x| (card(a.agent, x, clients(w)[a.agent], old), a.since))
}

fn card(agent: usize, x: &crate::world::pro::market::Agent, clients: u32, old: bool) -> Candidate {
    Candidate {
        agent,
        name: x.name.clone(),
        agency: x.agency.clone(),
        size: x.size,
        she: x.she,
        clients,
        known: known(x.skill),
        old,
        no: None,
    }
}

/// How well the talking is done for you, 1-20: your own bargaining, or your
/// agent's when he does it.
pub(super) fn skill(w: &World, by_agent: bool) -> f64 {
    let own = nfl::negotiating(w);
    match working(w).filter(|_| by_agent) {
        Some(a) => a.skill,
        // With him beside you, you ask better than alone.
        None => working(w).map_or(own, |a| own.max(0.5 * (own + a.skill))),
    }
}

pub(super) fn reader(w: &World) -> Reader {
    let own = nfl::negotiating(w);
    match working(w).filter(|a| a.skill > own) {
        Some(a) => Reader { skill: a.skill, lean: 0.6 * (1.0 - a.honesty), name: Some(a.name.clone()) },
        None => Reader { skill: own, lean: 0.0, name: None },
    }
}

/// What the business says of him.
fn known(skill: f64) -> &'static str {
    match skill {
        s if s >= 17.0 => "Known for getting his clients the top of the market",
        s if s >= 13.0 => "Gets good deals done",
        s if s >= 9.0 => "Solid, no big names yet",
        _ => "New to coaches' deals",
    }
}

/// Whether your job is one agents work for: a high school coach's pay is
/// the district's scale.
pub fn works_for_you(w: &World) -> bool {
    match super::your_job(w) {
        Some((_, Employer::HighSchool(_), _)) => {
            // One with a college or a club on the phone is worth a call.
            w.career
                .as_ref()
                .is_some_and(|c| c.market.offers.iter().any(|o| !matches!(o.employer, Employer::HighSchool(_))))
        }
        _ => true,
    }
}

/// The agents you could hire this year: the one from your playing days
/// first, then a few of each kind.
pub fn candidates(w: &World) -> Vec<Candidate> {
    let Some(c) = w.career.as_ref() else { return Vec::new() };
    if !works_for_you(w) {
        return Vec::new();
    }
    let old = crate::world::folk::network::your_old_agent(w);
    let year = w.year as u64;
    let mine = c.deal.agent.map(|a| a.agent);
    let mut order: Vec<usize> = (0..w.market.agents.len()).filter(|&a| Some(a) != old && Some(a) != mine).collect();
    order.sort_by(|&a, &b| {
        let k = |x: usize| draw(w, 0x71, year << 32 ^ x as u64);
        k(a).same_cmp(&k(b)).then(a.cmp(&b))
    });
    let mut list: Vec<usize> = old.filter(|a| Some(*a) != mine).into_iter().collect();
    for size in [3u8, 2, 1] {
        let mut left = 2;
        for &a in &order {
            if left == 0 || list.len() > LISTED {
                break;
            }
            if w.market.agents[a].size == size {
                list.push(a);
                left -= 1;
            }
        }
    }
    let name = w.coaches[c.coach].reputation;
    let works_for = clients(w);
    list.into_iter()
        .map(|a| {
            let x = &w.market.agents[a];
            let was = Some(a) == old;
            let asks = match x.size {
                3 => BIG_NAME[0],
                2 => BIG_NAME[1],
                _ => 0.0,
            };
            Candidate {
                no: (!was && name < asks)
                    .then(|| "Takes only coaches with a bigger name than yours for now.".to_string()),
                ..card(a, x, works_for[a], was)
            }
        })
        .collect()
}

pub fn hire(w: &mut World, agent: usize) -> Result<String, String> {
    let who = candidates(w).into_iter().find(|x| x.agent == agent).ok_or("That agent isn't taking you on.")?;
    if let Some(no) = who.no {
        return Err(no);
    }
    let today = w.today;
    let c = w.career.as_mut().ok_or("No career.")?;
    c.deal.agent = Some(YourAgent { agent, since: today });
    market::note(w, format!("{} of {} is your agent now.", who.name, who.agency));
    Ok(format!("{} works for you now, for {} of your pay.", who.name, super::words::percent(FEE)))
}

pub fn drop(w: &mut World) -> Result<String, String> {
    let name = working(w).map(|a| a.name.clone()).ok_or("You have no agent.")?;
    if let Some(c) = w.career.as_mut() {
        c.deal.agent = None;
    }
    market::note(w, format!("{name} doesn't work for you any more."));
    Ok(format!("{name} doesn't work for you any more. You do your own talking now."))
}

/// What he'd put up when you leave it to him: a good deal more pay, a year
/// more, and every other term at least at the job's usual.
fn his_ask(w: &World, t: &super::Table) -> Package {
    let usual = super::price::usual(w, t.employer, t.role);
    let mut p = t.now.clone();
    let open = open_terms(w, t.employer, t.role);
    p.salary = t.now.salary * 1.2;
    p.years = (t.now.years + 1).min(longest(w, t.employer, t.role));
    for x in [Term::Buyout, Term::Exit, Term::Offset, Term::Bonuses] {
        if open.contains(&x) && usual.better(x, &t.now) > 0.0 {
            p.take(x, &usual);
        }
    }
    if p.buyout > 0.0 {
        p.buyout = (p.buyout + 0.1).min(1.0);
    }
    if matches!(t.employer, Employer::HighSchool(_)) {
        p.staff = super::SCHOOL_STAFF;
    }
    p
}

/// He does the talking: he starts from your last ask (or his own), keeps
/// it inside what he thinks the man will hear, and stops when he believes
/// there's nothing left, or when he wants to be done.
pub fn finish(w: &mut World, which: Which) -> Result<String, String> {
    let a = working(w).cloned().ok_or("You have no agent. Hire one, or do the talking yourself.")?;
    let t = table(w, which).ok_or("That offer is gone.")?;
    if !talk::can_ask(w, &t) {
        return Err("There is nothing left to talk about. Sign it, or leave it.".into());
    }
    let start = t.now.clone();
    let n0 = t.rounds.len();
    let price = Price::of(w, t.employer, t.role);
    let mut ask = t.asked.clone().unwrap_or_else(|| his_ask(w, &t));
    // His feel for how far the man goes: close for a good one.
    let wide = (0.5 - 0.022 * a.skill).max(0.05);
    let feel = 1.0 + wide * (2.0 * draw(w, 0x72, talk::id(&t)) - 1.0);
    let sees = price.cost(&t.first) + t.room * feel;
    // An ask past what he'd hear is trimmed on the pay.
    let over = price.cost(&ask) - sees * 1.12;
    if over > 0.0 && ask.salary > t.now.salary {
        ask.salary = (ask.salary - over).max(t.now.salary * 1.02);
    }
    // He stays at it as long as he's good, and as long as he's straight.
    let stays = (2.0 + a.skill / 5.0 - 2.5 * (1.0 - a.honesty)).round().clamp(1.0, ROUNDS as f64) as usize;
    let lead = t.rounds.last().and_then(|r| r.lead);
    for _ in 0..stays {
        let Some(t) = table(w, which) else { break };
        if !talk::can_ask(w, &t) || (t.last && talk::read(w, &t).is_none_or(|r| r.done)) {
            break;
        }
        if talk::step(w, which, &ask, lead, true).is_err() {
            break;
        }
    }
    let Some(t) = table(w, which) else {
        return Ok(format!("{} pushed once too often. They called the next name on their list.", a.name));
    };
    let who = across(w, t.employer, t.role).pro();
    if t.rounds.len() == n0 {
        return Ok(format!("{}: \"I'd leave it there. {} means it, and it's a fair deal.\"", a.name, who.he_cap()));
    }
    let better = price.cost(&t.now) - price.cost(&start);
    Ok(if better <= 0.0 {
        format!("{} got nothing more out of {}. It's yours to sign or to leave.", a.name, who.him())
    } else {
        format!("{} got you to {}. It's yours to sign.", a.name, super::words::line(&t.now, t.employer))
    })
}
