//! Your own contract on the screens (coaching careers gap 3;
//! `afm_engine::world::front_office::your_deal`,
//! `docs/design/your-contract.md`): the table a deal lies on, term by term
//! beside what the job usually pays and what you have today; the rounds you
//! two have been through; the agents; and the deal you work under, with its
//! bonuses.
//!
//! The page shows what he offers, what he says, what you see and your read
//! of him, in words. How far he would go never leaves the engine.

use afm_engine::calendar::Date;
use afm_engine::numbers::money_full;
use afm_engine::world::World;
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::folk::boss::GoalKind;
use afm_engine::world::folk::{Team, standing};
use afm_engine::world::front_office::market;
use afm_engine::world::front_office::your_deal::kept::{self, Live, Project};
use afm_engine::world::front_office::your_deal::{
    self as deal, Answer, Bonus, Package, STAFF_MOST, STAFF_STEP, Table, Term, Which, Why, agent, home, price, talk,
    words,
};
use afm_engine::world::staff::deals;
use serde_json::{Value, json};

use crate::views::{self, date_text};
use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    Some(match cmd {
        "your_deal" => game.w().map(|w| page(w, args)),
        "your_deal_ask" => game.wm().and_then(|w| ask(w, args)),
        // What an ask comes to before you make it.
        "your_deal_weigh" => game.w().and_then(|w| {
            let t = deal::table(w, which(w, args)?).ok_or("There is nothing on the table.")?;
            Ok(draft_json(w, &t, &asked(&t.now, args.get("terms").unwrap_or(&Value::Null))))
        }),
        // Your agent does the talking; you still sign.
        "your_deal_finish" => game.wm().and_then(|w| {
            let at = which(w, args)?;
            let text = agent::finish(w, at)?;
            Ok(after(w, text))
        }),
        // A job offered to you is taken or turned down on the job market's
        // own commands (`setup`); these two are for your own job's table.
        "your_deal_sign" => game.wm().and_then(|w| {
            let text = deal::sign(w, Which::Home)?;
            Ok(after(w, text))
        }),
        "your_deal_leave" => game.wm().and_then(|w| {
            let text = deal::leave(w, Which::Home)?;
            Ok(after(w, text))
        }),
        "your_deal_open" => game.wm().and_then(|w| {
            let text = home::ask(w)?;
            Ok(after(w, text))
        }),
        "your_deal_shop" => game.wm().and_then(|w| {
            let k = args.get("k").and_then(Value::as_u64).ok_or("Missing k.")? as usize;
            let text = home::shop(w, k)?;
            Ok(after(w, text))
        }),
        "your_agents" => game.w().map(agents_json),
        "your_agent_hire" => game.wm().and_then(|w| {
            let a = args.get("agent").and_then(Value::as_u64).ok_or("Missing the agent.")? as usize;
            let text = agent::hire(w, a)?;
            Ok(json!({ "text": text }))
        }),
        "your_agent_drop" => game.wm().and_then(|w| {
            let text = agent::drop(w)?;
            Ok(json!({ "text": text }))
        }),
        _ => return None,
    })
}

/// A command's answer: his words, whether a table lies at home now, and the
/// frame's facts, since a deal can start or end a job.
fn after(w: &World, text: String) -> Value {
    let open = deal::table(w, Which::Home).is_some();
    json!({ "text": text, "open": open, "status": views::status(w) })
}

/// The table a page means: a team's offer, or the one at your own job when
/// it names no team. An offer is found by its team, since its place in your
/// market moves when another goes.
pub(crate) fn which(w: &World, args: &Value) -> Result<Which, String> {
    let Some(team) = args.get("team").filter(|t| !t.is_null()) else { return Ok(Which::Home) };
    let e = super::setup::employer(w, team)?;
    let offers = w.career.as_ref().map_or(&[][..], |c| &c.market.offers[..]);
    offers.iter().position(|o| o.employer == e).map(Which::Offer).ok_or_else(|| "That offer is gone.".into())
}

// ---------------------------------------------------------------------------
// What you ask for
// ---------------------------------------------------------------------------

/// One round: the terms you changed on what lies there, the one that
/// matters most to you first.
fn ask(w: &mut World, args: &Value) -> Result<Value, String> {
    let at = which(w, args)?;
    let t = deal::table(w, at).ok_or("There is nothing on the table.")?;
    let want = asked(&t.now, args.get("terms").unwrap_or(&Value::Null));
    let lead = args.get("lead").and_then(Value::as_str).and_then(Term::from_key);
    let r = talk::step(w, at, &want, lead, false)?;
    Ok(json!({
        "said": r.said,
        "tell": r.tell,
        "answer": answer_key(r.answer),
        "gone": r.answer == Answer::Walked,
    }))
}

/// The deal the page's terms add up to: what it doesn't name stays as it
/// lies.
fn asked(now: &Package, v: &Value) -> Package {
    let mut p = now.clone();
    let num = |k: &str| v.get(k).and_then(Value::as_f64).filter(|x| x.is_finite());
    let flag = |k: &str| v.get(k).and_then(Value::as_bool);
    if let Some(x) = num("salary") {
        p.salary = x;
    }
    if let Some(x) = num("years") {
        p.years = x.clamp(1.0, 20.0) as u8;
    }
    if let Some(x) = num("buyout") {
        p.buyout = x;
    }
    if let Some(x) = num("exit") {
        p.exit = x;
    }
    if let Some(x) = flag("offset") {
        p.offset = x;
    }
    if let Some(x) = num("roll") {
        p.roll = (x > 0.0).then_some(x.clamp(0.0, 17.0) as u8);
    }
    if let Some(x) = num("staff") {
        p.staff = x;
    }
    if let Some(x) = flag("facility") {
        p.facility = x;
    }
    if let Some(x) = flag("say") {
        p.say = x;
    }
    // The bonuses in the table's own order.
    if let Some(list) = v.get("bonuses").and_then(Value::as_array) {
        for (b, x) in p.bonuses.iter_mut().zip(list) {
            if let Some(x) = x.as_f64().filter(|x| x.is_finite()) {
                b.pays = x;
            }
        }
    }
    p
}

fn answer_key(a: Answer) -> &'static str {
    match a {
        Answer::Yes => "yes",
        Answer::Moved => "moved",
        Answer::Held => "held",
        Answer::Wild => "wild",
        Answer::Walked => "walked",
    }
}

fn why_key(why: &Why) -> &'static str {
    match why {
        Why::Job => "job",
        Why::Season => "season",
        Why::Expired => "expired",
        Why::Asked => "asked",
        Why::Tag => "tag",
        Why::Offer(_) => "offer",
    }
}

// ---------------------------------------------------------------------------
// The table
// ---------------------------------------------------------------------------

/// The contract talk's page: the table, or what there is when none is open.
fn page(w: &World, args: &Value) -> Value {
    let at = which(w, args);
    if let Ok(at) = at
        && let Some(t) = deal::table(w, at)
    {
        return table_json(w, at, &t);
    }
    let cant = home::cant_ask(w);
    json!({
        "open": false,
        "gone": args.get("team").is_some_and(|t| !t.is_null()),
        "job": market::your_job(w).map(|j| json!({ "team": views::employer_brief(w, j.employer), "role": market::your_title(w) })),
        "can_open": cant.is_none(),
        "why_not": cant,
        "agent": yours_json(w),
    })
}

fn table_json(w: &World, at: Which, t: &Table) -> Value {
    let (e, role) = (t.employer, t.role);
    let man = deal::across(w, e, role);
    let usual = price::usual(w, e, role);
    let old = matches!(at, Which::Home).then(|| kept::current(w, home::base(w, e))).flatten();
    let offer = match at {
        Which::Offer(k) => w.career.as_ref().and_then(|c| c.market.offers.get(k)),
        Which::Home => None,
    };
    let me = market::me(w);
    json!({
        "open": true,
        "home": at == Which::Home,
        "k": if let Which::Offer(k) = at { Some(k) } else { None },
        "team": views::employer_brief(w, e),
        "line": views::employer_line(w, e),
        "role": market::role_title(role),
        "why": why_key(&t.why),
        "man": { "name": man.name, "link": man.link, "title": man.title, "she": man.she },
        "opening": words::opening(w, t, &man),
        "until": date_text(t.until),
        "if_nothing": home::if_nothing(t),
        "read": talk::read(w, t).map(|r| json!({ "text": r.text, "sure": r.sure, "agent": r.agent })),
        "can_ask": talk::can_ask(w, t),
        "talks": !deal::open_terms(w, e, role).is_empty(),
        "agreed": t.agreed,
        "last": t.last,
        "risky": talk::risky(t),
        "leaves": !matches!(t.why, Why::Expired),
        "rounds": rounds_json(t),
        "lead": t.rounds.last().and_then(|r| r.lead).map(Term::key),
        "terms": terms_json(w, t, &usual, old.as_ref()),
        "bonuses": bonuses_json(w, t, &usual),
        "worth": worth_json(w, t, &t.now),
        "draft": draft_json(w, t, t.asked.as_ref().unwrap_or(&t.now)),
        "agent": yours_json(w),
        "negotiating": afm_engine::world::front_office::nfl::negotiating(w).round(),
        // What goes with the job, as its card on the job market says it.
        "offer": offer.map(|o| json!({
            "why": o.why,
            "family": o.family,
            "cases": super::setup::cases(w, e, true),
            "starts": market::start_words(w, e, role),
            "leaving": me.and_then(|me| deals::taking_words(w, me, e, role)),
            "owed": me.map(|me| {
                deals::still_owed(w, me).map(|s| deals::beside_words(w, s, t.now.salary)).collect::<Vec<_>>()
            }),
        })),
    })
}

/// What a deal comes to (`home::worth`).
fn worth_json(w: &World, t: &Table, p: &Package) -> Value {
    let x = home::worth(w, t, p);
    json!({ "all": x.all, "sure": x.sure, "fired": x.fired, "leave": x.leave, "bonuses": x.bonuses })
}

/// An ask as he would hear it: every term in the steps people talk in, the
/// ones it changes and what it comes to.
fn draft_json(w: &World, t: &Table, p: &Package) -> Value {
    let p = talk::clean(w, t, p);
    let changed: Vec<Value> = Term::ALL
        .into_iter()
        // The same bonus money spread over other marks is an ask too.
        .filter(|&x| p.better(x, &t.now).abs() > 1e-6 || (x == Term::Bonuses && p.bonuses != t.now.bonuses))
        .map(|x| json!([x.key(), label_at(x, t.employer)]))
        .collect();
    json!({
        "terms": Term::ALL.into_iter().map(|x| (x.key().to_string(), value(x, &p))).collect::<serde_json::Map<_, _>>(),
        "changed": changed,
        "worth": worth_json(w, t, &p),
    })
}

/// Every round so far: who did the talking, what you asked for and what he
/// came to, in words.
fn rounds_json(t: &Table) -> Vec<Value> {
    let mut was = &t.first;
    let mut out = Vec::new();
    for r in &t.rounds {
        out.push(json!({
            "agent": r.agent,
            "asked": words::changes(was, &r.asked, t.employer),
            "lead": r.lead.map(label),
            "answer": answer_key(r.answer),
            "said": r.said,
            "tell": r.tell,
            "last": r.last,
            "came": words::changes(was, &r.now, t.employer),
        }));
        was = &r.now;
    }
    out
}

/// A term's name on the page.
fn label(t: Term) -> &'static str {
    match t {
        Term::Salary => "Pay",
        Term::Years => "Length",
        Term::Buyout => "If they let you go",
        Term::Exit => "If you leave",
        Term::Offset => "Offset",
        Term::Bonuses => "Bonuses",
        Term::Roll => "Extra year",
        Term::Staff => "Staff money",
        Term::Facility => "Building project",
        Term::Say => "Last word on the roster",
    }
}

/// The same at a high school, where two terms are other things.
fn label_at(t: Term, e: Employer) -> &'static str {
    match (t, e) {
        (Term::Staff, Employer::HighSchool(_)) => "Paid assistant",
        (Term::Facility, Employer::HighSchool(_)) => "Bond push",
        _ => label(t),
    }
}

/// What a term is, in a line, for a man who signs his first one.
fn help(w: &World, t: Term, e: Employer) -> String {
    let school = matches!(e, Employer::HighSchool(_));
    match t {
        Term::Salary if school => "The district's scale sets it, a year at a time.".into(),
        Term::Salary => match deals::yearly_step(w, e) {
            Some(x) => format!("It goes up {:.1}% each 1 July after your first season.", x * 100.0),
            None => "The same each year of the deal.".into(),
        },
        Term::Years => "The seasons it covers.".into(),
        Term::Buyout => format!("The share of the rest they owe you.{}", by_law(w, e)),
        Term::Exit => {
            format!("The share of the rest they are owed. Your next college or NFL team pays it.{}", by_law(w, e))
        }
        Term::Offset => "What a new job pays you comes off what they owe you.".into(),
        Term::Bonuses => "Paid the day the season gets there.".into(),
        Term::Roll => "A season with this many wins adds a year.".into(),
        Term::Staff if school => "One more man on your staff, on the district's stipend.".into(),
        Term::Staff => "More money for the people who work for you, from the first day.".into(),
        Term::Facility if school => "The board asks the town for the money within a year.".into(),
        Term::Facility => "Started within a year. If it isn't, you owe nothing for leaving.".into(),
        Term::Say => "You decide who makes the team, not the general manager.".into(),
    }
}

/// The college sports law's cap on a new deal's buyouts, where it reaches.
fn by_law(w: &World, e: Employer) -> &'static str {
    if afm_engine::world::sports_act::cap_years(w, e).is_some() { " By law never more than a year's pay." } else { "" }
}

/// A term in a cell of the table.
fn cell(t: Term, p: &Package, e: Employer, through: i32) -> String {
    let school = matches!(e, Employer::HighSchool(_));
    let none = || "None".to_string();
    match t {
        Term::Salary => format!("{} a year", money_full(p.salary, 0)),
        Term::Years if school => "A year at a time".into(),
        Term::Years if p.years == 0 => format!("Ends with the {through} season"),
        Term::Years => format!("{} year{}, through {through}", p.years, if p.years == 1 { "" } else { "s" }),
        Term::Buyout | Term::Exit => {
            let x = if t == Term::Buyout { p.buyout } else { p.exit };
            if x > 0.0 { format!("{} of the rest", words::percent(x)) } else { "Nothing".into() }
        }
        Term::Offset => if p.offset { "Yes" } else { "No" }.into(),
        Term::Bonuses => {
            let most = price::most(Team::from_employer(e), &p.bonuses);
            if most > 0.0 { format!("Up to {} a season", money_full(most, 0)) } else { none() }
        }
        Term::Roll => p.roll.map_or_else(none, |n| format!("For {n} wins")),
        Term::Staff if school => {
            if p.staff > 0.0 {
                "One more".into()
            } else {
                none()
            }
        }
        Term::Staff if p.staff > 0.0 => format!("{} more", words::percent(p.staff)),
        Term::Staff => "As it is".into(),
        Term::Facility => {
            if p.facility {
                "Promised".into()
            } else {
                none()
            }
        }
        Term::Say => if p.say { "Yours" } else { "The general manager's" }.into(),
    }
}

/// A term as the page's fields hold it.
fn value(t: Term, p: &Package) -> Value {
    match t {
        Term::Salary => json!(p.salary),
        Term::Years => json!(p.years),
        Term::Buyout => json!(p.buyout),
        Term::Exit => json!(p.exit),
        Term::Offset => json!(p.offset),
        Term::Bonuses => json!(p.bonuses.iter().map(|b| b.pays).collect::<Vec<_>>()),
        Term::Roll => json!(p.roll.unwrap_or(0)),
        Term::Staff => json!(p.staff),
        Term::Facility => json!(p.facility),
        Term::Say => json!(p.say),
    }
}

/// The shares a menu offers: every step up to the most, and the ones that
/// are in play already.
fn shares(most: f64, step: f64, more: &[f64]) -> Vec<f64> {
    let n = (most / step).round() as i32;
    let mut v: Vec<i32> = (0..=n).map(|k| (f64::from(k) * step * 100.0).round() as i32).collect();
    v.extend(more.iter().map(|x| (x * 100.0).round() as i32));
    v.sort_unstable();
    v.dedup();
    v.into_iter().map(|x| f64::from(x) / 100.0).collect()
}

/// What you can pick for a term: each choice with its words. None for the
/// pay and the bonuses, which are sums you type.
fn choices(w: &World, t: &Table, x: Term) -> Option<Vec<Value>> {
    let e = t.employer;
    let last = t.asked.as_ref().unwrap_or(&t.now);
    let row = |v: Value, p: &Package| json!([v, cell(x, p, e, deal::through(w, t, p.years))]);
    let with = |f: &dyn Fn(&mut Package)| {
        let mut p = t.now.clone();
        f(&mut p);
        p
    };
    Some(match x {
        Term::Years => {
            (1..=deal::longest(w, e, t.role).max(t.now.years)).map(|y| row(json!(y), &with(&|p| p.years = y))).collect()
        }
        Term::Buyout => shares(1.0, 0.05, &[t.now.buyout, last.buyout])
            .into_iter()
            .map(|s| row(json!(s), &with(&|p| p.buyout = s)))
            .collect(),
        Term::Exit => shares(price::EXIT_MOST, 0.05, &[t.now.exit, last.exit])
            .into_iter()
            .map(|s| row(json!(s), &with(&|p| p.exit = s)))
            .collect(),
        Term::Roll => {
            let games = deal::games(w, e);
            let from = 5.min(games);
            std::iter::once(None)
                .chain((from..=games).map(Some))
                .map(|n| row(json!(n.unwrap_or(0)), &with(&|p| p.roll = n)))
                .collect()
        }
        Term::Staff if matches!(e, Employer::HighSchool(_)) => {
            [0.0, deal::SCHOOL_STAFF].into_iter().map(|s| row(json!(s), &with(&|p| p.staff = s))).collect()
        }
        Term::Staff => shares(STAFF_MOST, STAFF_STEP, &[t.now.staff, last.staff])
            .into_iter()
            .map(|s| row(json!(s), &with(&|p| p.staff = s)))
            .collect(),
        Term::Offset => [true, false].into_iter().map(|b| row(json!(b), &with(&|p| p.offset = b))).collect(),
        Term::Facility => [false, true].into_iter().map(|b| row(json!(b), &with(&|p| p.facility = b))).collect(),
        Term::Say => [false, true].into_iter().map(|b| row(json!(b), &with(&|p| p.say = b))).collect(),
        Term::Salary | Term::Bonuses => return None,
    })
}

/// Every term of the deal: what lies there, what the job usually pays, what
/// you have today (at home) and what you asked for last. The terms a league
/// or a district sets are there too, with why they aren't up for talk.
fn terms_json(w: &World, t: &Table, usual: &Package, old: Option<&Package>) -> Vec<Value> {
    let e = t.employer;
    let open = deal::open_terms(w, e, t.role);
    let ask = t.asked.as_ref().unwrap_or(&t.now);
    Term::ALL
        .into_iter()
        .filter_map(|x| {
            let up = open.contains(&x);
            let fixed = (!up).then(|| fixed(w, x, t)).flatten();
            if !up && fixed.is_none() {
                return None;
            }
            let through = |p: &Package| deal::through(w, t, p.years);
            Some(json!({
                "key": x.key(),
                "label": label_at(x, e),
                "help": help(w, x, e),
                "open": up,
                "fixed": fixed,
                "now": value(x, &t.now),
                "now_text": cell(x, &t.now, e, through(&t.now)),
                "usual": value(x, usual),
                "usual_text": cell(x, usual, e, through(usual)),
                "old_text": old.map(|p| cell(x, p, e, through(p))),
                "ask": value(x, ask),
                "choices": if up { choices(w, t, x) } else { None },
                "low": words::low(x, &t.now, usual),
                "better": t.now.better(x, usual) > if x == Term::Salary { usual.salary * 0.03 } else { 1e-6 },
            }))
        })
        .collect()
}

/// Why a term isn't up for talk, for the ones worth showing.
fn fixed(w: &World, x: Term, t: &Table) -> Option<String> {
    use afm_engine::world::pro::office::Power;
    let head = t.role == Role::HeadCoach;
    let text = match (t.employer, x) {
        (Employer::HighSchool(_), Term::Salary) => "The district's scale",
        (Employer::HighSchool(_), Term::Years) => "Every coach's here",
        (Employer::Nfl(_), Term::Buyout) => "Every deal in the league is owed in full",
        (Employer::Nfl(_), Term::Offset) => "Every deal in the league has one",
        (Employer::Nfl(c), Term::Say) if head => match w.clubs.get(c)?.office.power {
            Power::Coach => "The coach has it here already",
            Power::Owner => "The owner keeps it himself",
            Power::Gm => return None,
        },
        (Employer::Other(_), Term::Buyout) if t.now.buyout > 0.0 => "The league's standard",
        _ => return None,
    };
    Some(text.to_string())
}

/// Each mark that pays, with what the job usually pays for it and how often
/// the program got there lately.
fn bonuses_json(w: &World, t: &Table, usual: &Package) -> Vec<Value> {
    let team = Team::from_employer(t.employer);
    let ask = t.asked.as_ref().unwrap_or(&t.now);
    let of = |p: &Package, b: &Bonus| p.bonuses.iter().find(|x| x.mark == b.mark).map_or(0.0, |x| x.pays);
    t.now
        .bonuses
        .iter()
        .map(|b| {
            json!({
                "label": words::mark_name(team, b.mark),
                "rule": rule(w, team, b.mark),
                "now": b.pays,
                "usual": of(usual, b),
                "ask": of(ask, b),
                // One step of a ladder pays a season, the best one.
                "ladder": price::ladder(team, b.mark).map(|x| x.0),
                "lately": lately(w, team, b),
            })
        })
        .collect()
}

/// What a mark asks for, where its name doesn't say it.
fn rule(w: &World, team: Team, mark: GoalKind) -> Option<String> {
    (mark == GoalKind::Grades).then(|| format!("{} at most ruled out for them", standing::grades_most(w, team)))
}

/// How often the program has got to a mark: "4 of the last 10 seasons".
fn lately(w: &World, team: Team, b: &Bonus) -> Option<String> {
    price::paid_lately(w, team, b.mark).map(|(hit, n)| match (hit, n) {
        (0, 1) => "Not last season".into(),
        (_, 1) => "Last season".into(),
        (0, n) => format!("Not in the last {n} seasons"),
        (hit, n) => format!("{hit} of the last {n} seasons"),
    })
}

/// A deal on a card in your job market: the facts that matter, and what
/// lies badly for you.
pub(crate) fn brief_json(w: &World, k: usize) -> Value {
    let Some(t) = deal::table(w, Which::Offer(k)) else { return Value::Null };
    let usual = price::usual(w, t.employer, t.role);
    let team = Team::from_employer(t.employer);
    let p = &t.now;
    let through = deal::through(w, &t, p.years);
    let low: Vec<String> = Term::ALL.into_iter().filter_map(|x| words::low(x, p, &usual)).collect();
    let facts: Vec<Value> = Term::ALL
        .into_iter()
        // What no deal of this kind carries isn't a fact about this one.
        .filter(|&x| match x {
            Term::Salary => true,
            Term::Years => !matches!(t.employer, Employer::HighSchool(_)),
            Term::Buyout => p.buyout > 0.0 || usual.buyout > 0.0,
            Term::Exit => p.exit > 0.0 || usual.exit > 0.0,
            Term::Offset => p.buyout > 0.0,
            Term::Bonuses => price::most(team, &p.bonuses) > 0.0,
            Term::Roll => p.roll.is_some(),
            Term::Staff => p.staff > 0.0,
            Term::Facility => p.facility,
            Term::Say => p.say,
        })
        .map(|x| json!({ "label": label_at(x, t.employer), "text": cell(x, p, t.employer, through) }))
        .collect();
    json!({
        "facts": facts,
        "low": low,
        "talks": !deal::open_terms(w, t.employer, t.role).is_empty(),
        "rounds": t.rounds.len(),
        "agreed": t.agreed,
        "last": t.last,
        "shop": home::cant_shop(w, k),
    })
}

/// The way to a new deal from your boss's page: whether one lies on your
/// table, and whether you could ask for one today.
pub(crate) fn door_json(w: &World) -> Value {
    json!({ "open": deal::table(w, Which::Home).is_some(), "can_ask": home::cant_ask(w).is_none() })
}

/// An offer's terms beside the job's usual ones, each in a cell's words:
/// what the page that weighs jobs shows (`lane_storylines`).
pub(crate) fn beside_usual(w: &World, k: usize) -> Vec<(&'static str, String, String)> {
    let Some(t) = deal::table(w, Which::Offer(k)) else { return Vec::new() };
    let usual = price::usual(w, t.employer, t.role);
    let e = t.employer;
    [Term::Salary, Term::Years, Term::Buyout, Term::Exit]
        .into_iter()
        .filter(|&x| x != Term::Exit || t.now.exit > 0.0 || usual.exit > 0.0)
        .map(|x| {
            let of = |p: &Package| cell(x, p, e, deal::through(w, &t, p.years));
            (label(x), of(&t.now), of(&usual))
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The deal you work under
// ---------------------------------------------------------------------------

/// Your contract for Your career's Contract tab: each term with what it
/// means today, this season's bonuses, a new deal on the table or how you
/// stand with asking for one, your agent and the deals behind you.
pub(crate) fn mine_json(w: &World) -> Value {
    let Some(c) = &w.career else { return Value::Null };
    let live = kept::of(w);
    let live = live.as_ref();
    let cant = home::cant_ask(w);
    let table = deal::table(w, Which::Home).map(|t| {
        json!({
            "line": words::line(&t.now, t.employer),
            "if_nothing": home::if_nothing(&t),
            "agreed": t.agreed,
        })
    });
    json!({
        "facts": facts_json(w, c.coach, live),
        "bonuses": live.map(|l| season_json(w, l)),
        "table": table,
        "can_ask": cant.is_none(),
        "why_not": cant,
        "agent": yours_json(w),
        "agents": agent::works_for_you(w),
        "past": c.deal.past.iter().rev().map(|p| json!({
            "team": p.team,
            "title": p.title,
            "signed": date_text(p.signed),
            "ended": date_text(p.ended),
            "line": afm_engine::text::upper_first(&p.line),
            "paid": p.paid,
        })).collect::<Vec<_>>(),
    })
}

/// Your deal's terms, each with what it comes to today.
fn facts_json(w: &World, me: usize, live: Option<&Live>) -> Vec<Value> {
    let Some(j) = market::your_job(w) else { return Vec::new() };
    let e = j.employer;
    let school = matches!(e, Employer::HighSchool(_));
    let fact = |label: &str, value: String, note: String| json!({ "label": label, "value": value, "note": note });
    let mut out = Vec::new();
    if let Some(k) = w.coaches[me].contract.filter(|_| !school) {
        // The next raise comes on a 1 July: a deal that ends before it has none.
        let raise = w.today < Date::ymd(k.through, 7, 1);
        let note = if raise { format!("A year. {}", help(w, Term::Salary, e)) } else { "A year.".into() };
        out.push(fact(label(Term::Salary), money_full(k.salary, 0), note));
        let left = k.through - w.year;
        out.push(fact(
            "Runs through",
            k.through.to_string(),
            match left {
                x if x < 0 => "It has run out.".into(),
                0 => "This is its last season.".into(),
                1 => "One more season after this one.".into(),
                n => format!("{n} more seasons after this one."),
            },
        ));
        out.push(fact(
            label(Term::Buyout),
            if k.buyout_share > 0.0 {
                format!("{} of the rest", words::percent(k.buyout_share))
            } else {
                "Nothing".into()
            },
            if k.buyout_share > 0.0 {
                format!("They'd owe you {} today.", money_full(deals::owed(w, me).round(), 0))
            } else {
                "They can let you go any day at no cost.".into()
            },
        ));
        if k.buyout_share > 0.0 {
            out.push(fact(
                label(Term::Offset),
                if k.offset { "Yes" } else { "No" }.into(),
                if k.offset {
                    help(w, Term::Offset, e)
                } else {
                    "They owe you all of it, whatever you earn next.".into()
                },
            ));
        }
        if let Some(x) = deals::leaving(w, me) {
            out.push(fact(
                label(Term::Exit),
                format!("{} of the rest", words::percent(k.exit_share)),
                deals::leaving_words(w, &x),
            ));
        } else if matches!(e, Employer::College(_)) {
            out.push(fact(label(Term::Exit), "Nothing".into(), "You can take another job at no cost to it.".into()));
        }
    }
    let Some(l) = live else { return out };
    if school {
        out.push(fact(label(Term::Salary), money_full(l.package.salary, 0), "A year, on the district's scale.".into()));
        out.push(fact(
            label(Term::Years),
            "A year at a time".into(),
            "Every coach here works that way, so nobody owes anybody when you part.".into(),
        ));
    }
    if let Some(n) = l.package.roll {
        let years: Vec<String> = l.rolled.iter().map(i32::to_string).collect();
        out.push(fact(
            label(Term::Roll),
            format!("For {n} wins"),
            if years.is_empty() {
                help(w, Term::Roll, e)
            } else {
                format!(
                    "Your {} season{}.",
                    afm_engine::text::list(&years),
                    if years.len() == 1 { " added one" } else { "s added one each" }
                )
            },
        ));
    }
    if l.package.staff > 0.0 {
        out.push(fact(
            label_at(Term::Staff, e),
            cell(Term::Staff, &l.package, e, 0),
            "Since the day you signed.".into(),
        ));
    }
    let project = match l.project {
        Project::None => None,
        Project::Promised(d) => Some(("Promised", format!("It has to be started by {}.", date_text(d)))),
        Project::Started(d) => Some(("Started", format!("On {}.", date_text(d)))),
        Project::Fell(d) => {
            Some(("Never came", format!("His year was up on {}. You owe nothing if you leave.", date_text(d))))
        }
    };
    if let Some((value, note)) = project {
        out.push(fact(label_at(Term::Facility, e), value.into(), note));
    }
    if l.package.say {
        out.push(fact(label(Term::Say), "Yours".into(), "It's in your deal.".into()));
    }
    out
}

/// This season's bonuses: each mark, what it pays and how it stands.
fn season_json(w: &World, l: &Live) -> Value {
    let team = Team::from_employer(l.employer);
    let season = kept::bonus_season(w, l);
    // What the season can still come to: the steps out of reach don't count.
    let mut within = Vec::new();
    let rows: Vec<Value> = kept::status(w, l, season)
        .into_iter()
        .map(|s| {
            let b = Bonus { mark: s.mark, pays: s.pays };
            if s.state != "gone" {
                within.push(b);
            }
            json!({
                "label": s.name,
                "rule": rule(w, team, s.mark),
                "pays": s.pays,
                "state": s.state,
                "paid": s.paid.map(|x| x.0),
                "on": s.paid.map(|x| date_text(x.1)),
                "lately": lately(w, team, &b),
            })
        })
        .collect();
    json!({
        "season": season,
        "rows": rows,
        "paid": l.paid_in(season),
        "most": price::most(team, &within),
        "usual": l.usual,
    })
}

// ---------------------------------------------------------------------------
// Agents
// ---------------------------------------------------------------------------

fn agent_json(x: &agent::Candidate) -> Value {
    json!({
        "id": x.agent,
        "name": x.name,
        "agency": x.agency,
        "size": match x.size {
            3 => "One of the biggest",
            2 => "A mid-size agency",
            _ => "A small shop",
        },
        "clients": x.clients,
        "known": x.known,
        "old": x.old,
        "no": x.no,
    })
}

/// The agent who works for you, or null.
fn yours_json(w: &World) -> Value {
    agent::yours(w).map_or(Value::Null, |(x, since)| {
        let mut v = agent_json(&x);
        v["since"] = json!(date_text(since));
        v
    })
}

/// The agents page: yours, and who you could hire this year.
fn agents_json(w: &World) -> Value {
    json!({
        "mine": yours_json(w),
        "fee": words::percent(agent::FEE),
        "works": agent::works_for_you(w),
        "list": agent::candidates(w).iter().map(agent_json).collect::<Vec<_>>(),
    })
}
