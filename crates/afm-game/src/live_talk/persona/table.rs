//! The talk page's deal table and promise list (lane N6's boards 3 and 5,
//! agreed 2026-11-15): two sections of `talk.right`.
//!
//! The table draws only what has been said across it: your offer as the
//! game heard it (waiting on your confirm, countered, or out with his agent
//! or his family) beside what the other side asked for. It is there only
//! while a counter or a deal with terms is on the table, so a talk about
//! his role shows no money. The list is what you can promise a man at his
//! position, from the promises lane's own measures (`usage::MEASURES`): how
//! each is judged, what keeps it, and which ones he already has.

use afm_engine::calendar::{Level, date_words};
use afm_engine::positions::Position;
use afm_engine::text::{self, upper_first};
use afm_engine::world::World;
use afm_engine::world::folk::parts::{Ctx, catalogue};
use afm_engine::world::folk::persona::negotiate::pay_cut::{self, Whose};
use afm_engine::world::folk::persona::negotiate::{self, Facet, contract, trade};
use afm_engine::world::folk::persona::talk::{across, recruit, store};
use afm_engine::world::folk::persona::terms::{DealKind, Give, Offer, Request, money_words};
use afm_engine::world::folk::persona::{Them, asks};
use afm_engine::world::folk::scene::{Kind, Scene};
use afm_engine::world::folk::talks::Subject;
use afm_engine::world::folk::usage::{self, MEASURES, Usage};
use afm_engine::world::folk::{self as folk, Team, terms as season};
use afm_engine::world::front_office::{deals, dollars, nfl};
use serde_json::{Value, json};

use super::talk::room_of;
use crate::Game;

/// A line of the table: what it is, your side, his side, and whether it is
/// one of the things still between you.
struct Row {
    l: String,
    a: String,
    b: String,
    hot: bool,
}

fn row(l: &str, a: Option<String>, b: Option<String>) -> Row {
    let hot = matches!((&a, &b), (Some(a), Some(b)) if a != b);
    Row { l: l.into(), a: a.unwrap_or_default(), b: b.unwrap_or_default(), hot }
}

/// What is on the table: your offer, his answer to it, and what happens
/// next in words.
struct Table {
    mine: Option<Offer>,
    his: Option<Offer>,
    /// The ask of yours he countered, when it was one.
    asked: Option<Request>,
    /// What he said he wants, when it is nothing the game can lay out.
    says: String,
    next: String,
}

/// The deal on the table in a talk, None while there is none.
pub fn deal(g: &Game, w: &World, s: &Scene) -> Option<Value> {
    let him = across(&room_of(w, s))?;
    let facet = negotiate::facet(w, s);
    let mut t = on_table(g, w, s, him);
    match t.as_ref().and_then(|t| t.mine.as_ref()).map(|o| o.kind) {
        Some(DealKind::PayCut) => return cut_table(w, s, him, t.take()?),
        // The deal he has, moved around: no new contract to lay out.
        Some(DealKind::Restructure) => return words_table(w, &t?),
        _ => {}
    }
    match facet {
        Facet::Agent { client, .. } => contract_table(w, client, t),
        Facet::Pro { i } if t.as_ref().is_some_and(is_contract) => contract_table(w, i, t),
        Facet::Gm { club, .. } => trade_table(w, club, &t?),
        _ => words_table(w, &t?),
    }
}

fn is_contract(t: &Table) -> bool {
    t.mine.iter().chain(t.his.iter()).any(negotiate::is_contract)
}

/// What was last said about a deal in this talk: an offer that waits on
/// your confirm, else his counter, else an offer of today he took away to
/// think about.
fn on_table(g: &Game, w: &World, s: &Scene, him: Them) -> Option<Table> {
    let counter = store::open(w, s.id).and_then(|o| o.counter.as_ref());
    if let Some(o) = g.ai.persona.offer_waiting(s.id) {
        let next = "Nothing goes out until you press Do it.".into();
        return Some(Table { mine: Some(o.clone()), his: None, asked: None, says: String::new(), next });
    }
    if let Some(c) = counter {
        let his = Offer { gives: c.gives.clone(), terms: c.terms.clone(), ..Default::default() };
        let laid = !his.gives.is_empty() || !his.terms.is_empty();
        return Some(Table {
            mine: c.offer.clone(),
            his: laid.then_some(his),
            asked: c.request.clone(),
            says: if laid { String::new() } else { c.asks.join(" ") },
            next: String::new(),
        });
    }
    let owed =
        w.folk.live.persona.owed.iter().rev().find(|o| o.with == him && o.made == w.today && o.made >= s.date)?;
    let next = format!("The answer comes by {}.", date_words(owed.by));
    Some(Table { mine: Some(owed.offer.clone()), his: None, asked: None, says: String::new(), next })
}

// ---------- a pro's contract ----------

fn contract_table(w: &World, i: usize, t: Option<Table>) -> Option<Value> {
    // What stands on the desk between you and his agent, from the boxes or
    // an earlier call: you know both sides of it.
    let desk = w.front_office.nfl.talk(w.people[i].player.id);
    let said = t.as_ref().and_then(|t| t.mine.as_ref()).filter(|o| negotiate::is_contract(o));
    let mine = said.and_then(|o| contract::proposal(w, i, o)).or_else(|| desk.and_then(|d| d.offer));
    let his = t
        .as_ref()
        .and_then(|t| t.his.as_ref())
        .and_then(|o| contract::proposal(w, i, o))
        .or_else(|| desk.and_then(|d| d.ask));
    if mine.is_none() && his.is_none() {
        return None;
    }
    let both = |f: &dyn Fn(&nfl::Proposal) -> String| (mine.as_ref().map(f), his.as_ref().map(f));
    let any = |f: &dyn Fn(&nfl::Proposal) -> bool| mine.iter().chain(his.iter()).any(f);
    let sum = |x: f64| if x > 0.0 { dollars(x) } else { "None".into() };
    let yes = |b: bool| String::from(if b { "Yes" } else { "No" });
    let mut rows = Vec::new();
    let mut put = |l: &str, (a, b): (Option<String>, Option<String>)| rows.push(row(l, a, b));
    put("Years", both(&|p| p.years.to_string()));
    put("In all", both(&|p| dollars(p.total())));
    put("A year", both(&|p| dollars(p.apy)));
    put("Guaranteed", both(&|p| sum(p.total() * p.gtd)));
    put("Signing bonus", both(&|p| sum(p.total() * p.bonus)));
    if any(&|p| p.void_years > 0) {
        put("Void years", both(&|p| p.void_years.to_string()));
    }
    if any(&|p| p.incentives > 0.0) {
        put("Incentives a year", both(&|p| sum(p.incentives)));
    }
    if any(&|p| p.no_trade) {
        put("No-trade clause", both(&|p| yes(p.no_trade)));
    }
    if any(&|p| p.start) {
        put("A starting job", both(&|p| yes(p.start)));
    }
    if let Some(o) = said.filter(|o| !o.terms.is_empty()) {
        put("Judged on", (Some(terms_words(&o.terms)), None));
    }
    let mut v = drawn(&rows, mine.is_some(), his.is_some(), t.as_ref().map_or("", |t| t.next.as_str()));
    if let Some(c) = mine.as_ref().and_then(|p| cap_chart(w, i, p)) {
        v["chart"] = c;
    }
    Some(v)
}

/// Your offer's cap number by year with the room it leaves, exactly as the
/// desk's preview lays the same deal out.
fn cap_chart(w: &World, i: usize, p: &nfl::Proposal) -> Option<Value> {
    let v = crate::lane_frontoffice::nfl::laid_out(w, i, p).ok()?;
    let years = v["years"].as_array()?;
    let num = |y: &Value, k: &str| y[k].as_f64().unwrap_or(0.0);
    let bars: Vec<Value> = years
        .iter()
        .filter(|y| num(y, "hit") > 0.0)
        .map(|y| {
            let (hit, bonus) = (num(y, "hit"), num(y, "bonus"));
            json!({ "l": y["year"].to_string(), "a": hit - bonus, "b": bonus, "top": dollars(hit) })
        })
        .collect();
    let room: Vec<String> = years
        .iter()
        .filter_map(|y| y["room"].as_f64().map(|r| format!("{} in {}", dollars(r), y["year"])))
        .take(2)
        .collect();
    (!bars.is_empty()).then(|| {
        json!({
            "type": "stack", "label": "Your offer against the cap", "legend": ["Salary", "Signing bonus"],
            "bars": bars,
            "note": if room.is_empty() { String::new() } else { format!("Cap room after it: {}.", text::list(&room)) },
        })
    })
}

// ---------- less pay on the deal he has ----------

/// A pay cut (`negotiate::pay_cut`): your number beside his, under what he
/// makes from you today.
fn cut_table(w: &World, s: &Scene, him: Them, mut t: Table) -> Option<Value> {
    let who = pay_cut::whose(w, s, him)?;
    if t.mine.as_ref().is_some_and(|o| o.gives.is_empty()) {
        t.asked = Some(Request::PayCut);
    }
    if let Some(now) = pay_cut::pay_now(w, who) {
        let year = if matches!(who, Whose::Pro(_)) { "this league year" } else { "a year" };
        t.next = format!("He makes {} {year} today. {}", money_words(now), t.next).trim_end().into();
    }
    let mut v = words_table(w, &t)?;
    let pay = if matches!(who, Whose::Pro(_)) { "Pay this league year" } else { "Pay a year" };
    for r in v["rows"].as_array_mut()? {
        if r["l"] == label(&Give::Money(0.0)) {
            r["l"] = json!(pay);
        }
    }
    v["title"] = json!("The pay cut on the table");
    Some(v)
}

// ---------- a trade ----------

fn trade_table(w: &World, club: usize, t: &Table) -> Option<Value> {
    let p = trade::proposal(w, club, t.mine.as_ref()?)?;
    let man = |id: &u32| {
        folk::person(w, *id)
            .map(|i| format!("[[p:{id}|{}]] ({})", w.people[i].name, w.people[i].player.position.name()))
    };
    let men = |s: &deals::Side| s.players.iter().filter_map(man).collect::<Vec<_>>().join(", ");
    let picks =
        |x: &[deals::Pick]| x.iter().map(|p| upper_first(&deals::pick_words(w, p))).collect::<Vec<_>>().join(", ");
    let mut rows = Vec::new();
    let mut put = |l: &str, a: String, b: String, hot: bool| {
        if !a.is_empty() || !b.is_empty() {
            rows.push(Row { l: l.into(), a, b, hot });
        }
    };
    put("Players", men(&p.give), men(&p.get), false);
    put("Picks", picks(&p.give.picks), picks(&p.get.picks), false);
    if let Some((_, c, _)) = p.conditional {
        put("Condition", format!("Your pick moves up a round {}", c.words()), String::new(), false);
    }
    // What he wants on top of it: the picks his counter names, on the
    // offer it answers.
    if let Some(his) = &t.his {
        let mut full = t.mine.clone()?;
        full.gives.extend(his.gives.iter().cloned());
        if let Some(q) = trade::proposal(w, club, &full) {
            let more = |a: &[deals::Pick], b: &[deals::Pick]| -> Vec<deals::Pick> {
                b.iter().filter(|x| !a.contains(x)).copied().collect()
            };
            let add = picks(&more(&p.give.picks, &q.give.picks));
            let cut = picks(&more(&p.get.picks, &q.get.picks));
            put("Also wants", add, cut, true);
        }
    } else if !t.says.is_empty() {
        put("Also wants", t.says.clone(), String::new(), true);
    }
    let mut v = drawn(&rows, true, true, &t.next);
    v["cols"] = json!(["You send", "You get"]);
    v["title"] = json!("The trade on the table");
    Some(v)
}

// ---------- everything else ----------

/// A deal in words: a scholarship, NIL money, a staff contract, how you'll
/// use him. Nothing to lay out without terms, or an answer to them.
fn words_table(w: &World, t: &Table) -> Option<Value> {
    let mine = t.mine.as_ref();
    let his = t.his.as_ref();
    let worth = |o: &Offer| !o.gives.is_empty() && (o.gives.len() + o.terms.len() > 1 || o.gives.iter().any(money));
    if his.is_none() && t.says.is_empty() && !mine.is_some_and(worth) {
        return None;
    }
    // Each thing once, yours first, then what he added.
    let mut labels: Vec<&'static str> = Vec::new();
    for g in mine.iter().chain(his.iter()).flat_map(|o| &o.gives) {
        let l = label(g);
        if !labels.contains(&l) {
            labels.push(l);
        }
    }
    let side = |o: Option<&Offer>, l: &str| {
        let v: Vec<String> = o?.gives.iter().filter(|g| label(g) == l).map(value).collect();
        (!v.is_empty()).then(|| v.join(", "))
    };
    let mut rows: Vec<Row> = Vec::new();
    if let Some(r) = &t.asked {
        rows.push(row("Your ask", Some(upper_first(&asks::request_words_in(w, r))), None));
    }
    for l in labels {
        let (a, b) = (side(mine, l), side(his, l));
        // What he wants and you haven't put up stands between you too.
        let hot = b.is_some() && a != b;
        rows.push(Row { hot, ..row(l, a, b) });
    }
    let used = |o: Option<&Offer>| o.filter(|o| !o.terms.is_empty()).map(|o| terms_words(&o.terms));
    let (a, b) = (used(mine), used(his));
    if a.is_some() || b.is_some() {
        let hot = b.is_some() && a != b;
        rows.push(Row { hot, ..row("How you'll use him", a, b) });
    }
    if let Some(o) = mine {
        if !o.back.is_empty() {
            let v: Vec<String> = o.back.iter().map(|r| upper_first(&asks::request_words_in(w, r))).collect();
            rows.push(row("In return", Some(v.join(", ")), None));
        }
        if let Some(d) = o.until {
            rows.push(row("Good until", Some(date_words(d)), None));
        }
    }
    if !t.says.is_empty() {
        rows.push(Row { hot: true, ..row("Wants", None, Some(upper_first(&t.says))) });
    }
    if rows.is_empty() {
        return None;
    }
    Some(drawn(&rows, mine.is_some() || t.asked.is_some(), his.is_some() || !t.says.is_empty(), &t.next))
}

fn money(g: &Give) -> bool {
    matches!(
        g,
        Give::Money(_)
            | Give::RevenueShare(_)
            | Give::Guaranteed(_)
            | Give::Bonus(_)
            | Give::Incentives(_)
            | Give::Years(_)
    )
}

fn label(g: &Give) -> &'static str {
    match g {
        Give::Money(_) => "Money a year",
        Give::RevenueShare(_) => "Revenue share a year",
        Give::Years(_) => "Years",
        Give::Guaranteed(_) => "Guaranteed",
        Give::Bonus(_) => "Signing bonus",
        Give::Incentives(_) => "Incentives a year",
        Give::Scholarship(_) => "Scholarship",
        Give::Role(_) => "Role",
        Give::Position(_) => "Position",
        Give::Jersey(_) => "Jersey",
        Give::StaffJob(_) | Give::Title | Give::Calling => "The job",
        _ => "Also",
    }
}

fn value(g: &Give) -> String {
    match g {
        Give::Money(x) | Give::RevenueShare(x) | Give::Guaranteed(x) | Give::Bonus(x) | Give::Incentives(x) => {
            if *x > 0.0 { money_words(*x) } else { "More".into() }
        }
        Give::Years(y) => y.to_string(),
        Give::Scholarship(None) => "Yes".into(),
        Give::Jersey(n) => format!("Number {n}"),
        _ => upper_first(&g.words()),
    }
}

fn terms_words(t: &[Usage]) -> String {
    let v: Vec<String> = t.iter().map(|u| if u.season { season::words(u) } else { u.words() }).collect();
    upper_first(&v.join(", "))
}

/// The section as the page draws it. One side said nothing yet: its column
/// is left out.
fn drawn(rows: &[Row], mine: bool, his: bool, next: &str) -> Value {
    let cols: Vec<&str> =
        [(mine, "Your offer"), (his, "Their counter")].into_iter().filter(|x| x.0).map(|x| x.1).collect();
    let cells: Vec<Value> = rows
        .iter()
        .map(|r| {
            let c: Vec<&str> = [(mine, &r.a), (his, &r.b)].into_iter().filter(|x| x.0).map(|x| x.1.as_str()).collect();
            json!({ "l": r.l, "c": c, "hot": r.hot })
        })
        .collect();
    let mut foot: Vec<&str> = Vec::new();
    if rows.iter().any(|r| r.hot) {
        foot.push("The gold rows are what's still between you.");
    }
    if !next.is_empty() {
        foot.push(next);
    }
    json!({ "k": "deal", "title": "The deal on the table", "cols": cols, "rows": cells, "text": foot.join(" ") })
}

// ---------- what you can promise ----------

/// What each measure is called on the list, and how you'd say it at its
/// usual number.
const SAID: &[(&str, &str, &str)] = &[
    ("snaps", "His snaps", "You'll play at least half the snaps."),
    ("carries", "Carries", "You'll get at least 12 carries a game."),
    ("targets", "Targets", "We'll throw you the ball at least 5 times a game."),
    ("touches", "Touches", "You'll touch the ball at least 15 times a game."),
    ("routes", "Out on routes", "I won't keep you in to block: at least 80% of your pass snaps you're out on a route."),
    ("throws", "Throws", "You'll throw it at least 30 times a game."),
    ("designed_runs", "Runs called for him", "I'll call at least 5 runs a game for you."),
    ("screens", "Screens", "We'll throw you at least 2 screens a game."),
    ("protection", "Seven to protect him", "I'll keep seven in to protect you on at least 30% of your dropbacks."),
    ("help", "Help on his man", "You'll get help on your man on at least 40% of your pass snaps."),
    ("rushes", "He rushes, never drops", "You'll rush the passer on at least 90% of dropbacks. No dropping."),
    ("stunts", "Stunts to free him", "We'll free you up with stunts on at least 1 in 4 of your rushes."),
    ("blitzes", "Blitzes", "I'll send you on at least 1 in 4 dropbacks."),
    ("man", "Man coverage", "You'll play man on at least half your pass snaps."),
    ("field_goals", "Field goal tries", "You'll get at least 2 field goal tries a game."),
    ("fg_line", "His field goal line", "From 50 yards and in, you kick it. No punts from there."),
    ("punts", "The punts", "You'll take at least 90% of our punts."),
    ("kickoffs", "The kickoffs", "You'll take at least 90% of our kickoffs."),
    ("returns", "Returns", "You'll take at least 60% of our returns."),
    ("special_teams", "Special teams", "You'll be out there for at least half our special teams snaps."),
    ("not_pulled", "Not pulled after a mistake", "One mistake won't get you pulled."),
    ("kill_call", "Two plays in the huddle", "You'll have a kill call at the line on at least 90% of your snaps."),
    ("audibles", "Full freedom at the line", "You can change any play at the line, at least 90% of your snaps."),
    ("inside_zone", "Inside zone", "At least 40% of the runs with you in will be inside zone."),
    ("outside_zone", "Outside zone", "At least 40% of the runs with you in will be outside zone."),
    (
        "gap_scheme",
        "Power and counter",
        "At least 40% of the runs with you in will be power, counter and the gap scheme.",
    ),
    ("option", "The option", "At least 20% of the runs with you in will be the option."),
    ("quick_targets", "Quick throws to him", "You'll get at least 3 quick throws a game."),
    ("boundary", "The short side", "You're my boundary corner, at least 80% of your outside snaps."),
    ("field_side", "The wide side", "You're my field corner, at least 80% of your outside snaps."),
    ("help_over_top", "Help over the top", "You'll have help over the top on at least half your pass snaps."),
    ("post_safety", "Deep middle", "You'll be my post safety on at least 40% of your pass snaps."),
    ("robber", "The robber", "You'll play the robber on at least 15% of your pass snaps."),
    ("only_kicker", "Every kick is his", "You kick all of our field goals and extra points."),
    ("spy", "The spy", "You'll spy the quarterback on at least 10% of your pass snaps."),
];

/// Measures that say nothing about a man at this spot, though a typed
/// promise may still name them.
pub(crate) fn idle(pos: Position, key: &str) -> bool {
    match key {
        "snaps" | "not_pulled" => matches!(pos, Position::K | Position::P | Position::LS),
        "special_teams" => matches!(pos, Position::QB | Position::K | Position::P),
        "carries" => pos == Position::QB,
        _ => false,
    }
}

/// The measure at the number a man at this spot is promised, with the
/// words. Backs, receivers and tight ends share measures and not numbers.
/// Proposed, not confirmed.
pub(crate) fn offered(pos: Position, level: Level, key: &str) -> Option<(Usage, &'static str, String)> {
    let (_, title, line) = SAID.iter().find(|x| x.0 == key)?;
    let (number, line): (Option<f32>, String) = match (pos, key) {
        (Position::WR, "carries") => (Some(2.0), "You'll get at least 2 carries a game, on jet sweeps.".into()),
        (Position::WR, "touches") => (Some(8.0), "You'll touch the ball at least 8 times a game.".into()),
        (Position::TE, "touches") => (Some(6.0), "You'll touch the ball at least 6 times a game.".into()),
        (Position::RB, "targets") => (Some(3.0), "We'll throw you the ball at least 3 times a game.".into()),
        (_, "fg_line") if level == Level::HighSchool => {
            (Some(40.0), "From 40 yards and in, you kick it. No punts from there.".into())
        }
        (_, "fg_line") => (Some(50.0), line.to_string()),
        _ => (None, line.to_string()),
    };
    let u = usage::read(pos, key, number, None, false, "any", 0, 0, 0, 0, 0)?;
    Some((u, title, line))
}

/// The term as it's judged ("At least 50% of the snaps").
fn judged(u: &Usage) -> String {
    let words = u.words();
    upper_first(words.strip_prefix("snaps on ").unwrap_or(&words))
}

/// The last ones on every list: they fit any man.
fn general(key: &str) -> bool {
    matches!(key, "snaps" | "special_teams" | "not_pulled")
}

/// What you can promise the player across from you about how you'll use
/// him: his position's own measures, none for a man you can't promise a
/// place, and none in a talk about his life or his trouble.
pub fn promises(w: &World, s: &Scene) -> Option<Value> {
    let Some(Them::Player(id)) = across(&room_of(w, s)) else { return None };
    let on_use = matches!(Subject::from_u64(s.b), Subject::Role | Subject::Usage | Subject::Future);
    if !(s.kind == Kind::OneOnOne && on_use || recruit::is_recruit(s.kind)) {
        return None;
    }
    let team = Team::seat(w)?;
    if !catalogue::fits(w, &Ctx::of_scene(w, s.id)?, team, catalogue::Fact::Snaps) {
        return None;
    }
    let pos = w.people[folk::person(w, id)?].player.position;
    let to = Them::Player(id).promise_to()?;
    let has = |u: &Usage| {
        let mut open = w.folk.promises.iter().filter(|p| p.to == to && p.kept.is_none());
        open.any(|p| p.terms.usage.is_some_and(|x| x.what == u.what && x.kind == u.kind))
    };
    let mut keys: Vec<&str> =
        MEASURES.iter().filter(|m| m.spots.contains(&pos) && !idle(pos, m.key)).map(|m| m.key).collect();
    keys.sort_by_key(|k| general(k));
    let mut cards: Vec<Value> = keys
        .into_iter()
        .filter_map(|k| offered(pos, team.level(), k))
        .map(|(u, title, line)| {
            json!({ "title": title, "say": line, "judged": judged(&u), "kept": usage::kept_by(&u),
                "has": has(&u) })
        })
        .collect();
    // The ones he already has your word on come first.
    cards.sort_by_key(|c| c["has"] != true);
    let mut v = json!({ "k": "promises", "label": "What you can promise", "cards": cards,
        "sub": "How you'll use him, judged game by game. A click puts the words in your box: change the number to yours." });
    // Agreed item 4 (`usage::SHOWN`): the other team decides these.
    if matches!(pos, Position::EDGE | Position::DT) {
        v["talkonly"] = json!("Double teams and chips are the other team's call, so nobody can hold you to those.");
    }
    Some(v)
}
