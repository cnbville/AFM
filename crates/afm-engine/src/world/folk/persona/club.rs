//! What the people in your NFL club's building know of the club's own
//! affairs: where it stands this year, its holes, its cap room, and its
//! draft picks (Cain 2027-01-02: his general manager answered "we have 0
//! picks in 2026" with "our picks aren't gone for good" and could name none
//! of them).
//!
//! Before it only another club's GM on a trade call had his club's state
//! (`negotiate::knows`). Your own GM and owner had no row for it, so the
//! game's answer was "He doesn't know" and the voice filled the gap.
//!
//! Everything here is read off the league's own books as they stand today:
//! the pick book (`pro::trades::PickBook`) for what the club holds and who
//! has the rest, its trades for why, and the trade desk's own rules for the
//! ways to get picks back (`ways`), so nothing he names is closed or made
//! up. He sets goals and never approves a trade or a pick: those are yours.

use super::Them;
use super::knows::{Known, Source, Topic};
use super::makeup;
use super::negotiate::{knows as desk, trade};
use super::wants::Kind;
use crate::calendar::text::{date_words_year, month_words};
use crate::same::Same;
use crate::world::World;
use crate::world::folk::cast::Role;
use crate::world::folk::claims::check::recruit;
use crate::world::folk::claims::truth::Truth;
use crate::world::folk::claims::words::spot;
use crate::world::folk::scene::Scene;
use crate::world::folk::{Team, noun, person};
use crate::world::front_office::deals::{self, Pick, round_word};
use crate::world::pro::office::Mode;
use crate::world::pro::{bargain, handshake, possessive, trades};

/// The NFL club of yours he works in, for the people who know its books:
/// your bosses, your front office and your coaches.
pub fn inside(w: &World, him: Them) -> Option<usize> {
    let Some(Team::Nfl(t)) = Team::seat(w) else { return None };
    (t < w.clubs.len() && matches!(makeup::kind(w, him), Kind::Boss | Kind::Staff)).then_some(t)
}

/// Whether the picks are his business in every talk: your bosses, your
/// director of scouting, your cap manager and your chief of staff. A coach
/// of yours knows them when you ask.
pub fn minds_picks(w: &World, him: Them) -> Option<usize> {
    let t = inside(w, him)?;
    let front = match him {
        Them::Cast(r, _) => matches!(r.role, Role::Personnel | Role::CapManager | Role::ChiefOfStaff),
        _ => false,
    };
    (front || makeup::kind(w, him) == Kind::Boss).then_some(t)
}

/// Whether words are on a club's draft picks.
pub fn on_picks(words: &str) -> bool {
    let t = recruit::tokens(&words.to_lowercase());
    t.iter().enumerate().any(|(i, x)| match x.as_str() {
        "picks" | "rounder" | "rounders" => true,
        // A pick by its round alone: "who has our first", "the 2027 second",
        // never "our first game".
        x if round_of(x).is_some() && i > 0 => {
            let (before, next) = (t[i - 1].as_str(), t.get(i + 1).map(String::as_str));
            let owned = matches!(before, "our" | "their" | "own") || before.len() == 4 && before.parse::<u32>().is_ok();
            owned && next.is_none_or(|n| AFTER_ROUND.contains(&n) || round_of(n).is_some() || n.parse::<u32>().is_ok())
        }
        // "pick" the noun: "a first-round pick", "our pick", never "pick it up".
        "pick" => i > 0 && (round_of(&t[i - 1]).is_some() || BEFORE_PICK.contains(&t[i - 1].as_str())),
        "draft" => t.get(i + 1).is_some_and(|n| n == "capital"),
        _ => false,
    })
}

/// Words before "pick" that make it a draft pick.
const BEFORE_PICK: [&str; 12] =
    ["a", "draft", "round", "single", "our", "no", "zero", "one", "another", "any", "high", "the"];

/// Words after a round's number that leave it a pick.
const AFTER_ROUND: [&str; 17] = [
    "and", "or", "pick", "for", "is", "was", "went", "go", "goes", "to", "back", "in", "next", "this", "from", "gone",
    "away",
];

/// Whether your line is on the picks: it says so, or it follows one that
/// did ("no they don't, they come from losing or trading").
pub fn still_on_picks(s: Option<&Scene>, words: &str) -> bool {
    on_picks(words) || s.and_then(|s| s.lines.iter().rev().find(|l| l.by == 1)).is_some_and(|l| on_picks(&l.text))
}

/// A list in words.
fn list(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// "no picks", "1 pick", "4 picks".
fn count_of(n: usize, one: &str) -> String {
    match n {
        0 => format!("no {one}s"),
        n => format!("{n} {}", noun(n as i64, one)),
    }
}

/// Picks of the club's own, a draft at a time: "our own 2026 first and
/// second, and our own 2027 third".
fn own_words(v: &[(i32, u32)]) -> String {
    let mut years: Vec<i32> = v.iter().map(|x| x.0).collect();
    years.dedup();
    let each: Vec<String> = years
        .iter()
        .map(|y| {
            let r: Vec<String> = v.iter().filter(|x| x.0 == *y).map(|x| round_word(x.1).to_string()).collect();
            format!("our own {y} {}", list(&r))
        })
        .collect();
    each.join(", and ")
}

/// The three drafts whose picks can be traded.
fn drafts(w: &World) -> std::ops::Range<i32> {
    let first = deals::first_draft(w);
    first..first + 3
}

/// A pick of a draft already named, as its club says it ("a first", "the
/// Bears' third").
fn one(w: &World, me: usize, p: &Pick) -> String {
    let r = round_word(p.round);
    match (p.comp, p.orig == me) {
        (true, _) => format!("a compensatory {r}"),
        (_, true) => format!("our own {r}"),
        _ => format!("the {} {r}", possessive(w.nfl[p.orig].name)),
    }
}

/// What the club holds, a line a draft.
fn held(w: &World, me: usize) -> Vec<String> {
    let all = deals::picks_of(w, me);
    drafts(w)
        .map(|y| {
            let v: Vec<String> = all.iter().filter(|p| p.year == y).map(|p| one(w, me, p)).collect();
            if v.is_empty() {
                format!("{y}: no picks at all")
            } else {
                format!("{y}: {} ({})", count_of(v.len(), "pick"), list(&v))
            }
        })
        .collect()
}

/// The same in one sentence: "the club has no picks in 2026, 1 in 2027 and
/// 4 in 2028".
pub fn count_words(w: &World, me: usize) -> String {
    let all = deals::picks_of(w, me);
    let v: Vec<String> = drafts(w)
        .enumerate()
        .map(|(k, y)| {
            let n = all.iter().filter(|p| p.year == y).count();
            match (k, n) {
                (0, n) => format!("{} in {y}", count_of(n, "pick")),
                (_, 0) => format!("none in {y}"),
                (_, n) => format!("{n} in {y}"),
            }
        })
        .collect();
    format!("the club has {}", list(&v))
}

/// Whether the club is short of picks in the coming draft: fewer than four
/// of the seven rounds.
pub fn short(w: &World, me: usize) -> bool {
    let first = deals::first_draft(w);
    deals::picks_of(w, me).iter().filter(|p| p.year == first).count() < 4
}

/// The club's own picks it no longer has: each (draft, round).
fn lost(w: &World, me: usize) -> Vec<(i32, u32)> {
    drafts(w)
        .flat_map(|y| (1..=crate::world::franchise::draft_rounds(y)).map(move |r| (y, r)))
        .filter(|&(y, r)| w.market.picks.owner_of(y, r, me) != me)
        .collect()
}

/// A man or a club his card lets him name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Named {
    Club(usize),
    Man(u32),
}

/// The club's picks as its people know them: the lines for the card and
/// everyone they name.
#[derive(Clone, Debug, Default)]
pub struct Books {
    pub lines: Vec<String>,
    pub names: Vec<Named>,
}

/// Where the club's own picks went: a line a trade that took one, newest
/// first, then the rest by who has them.
fn gone(w: &World, me: usize, names: &mut Vec<Named>) -> Vec<String> {
    let mut left = lost(w, me);
    let mut out = Vec::new();
    let taken: Vec<(i32, u32)> =
        left.iter().copied().filter(|&(y, r)| w.market.picks.owner_of(y, r, me) == trades::NOBODY).collect();
    if !taken.is_empty() {
        left.retain(|x| !taken.contains(x));
        out.push(format!("{}: given up to the league, so nobody has it", own_words(&taken)));
    }
    for t in w.market.picks.trades.iter().rev() {
        if left.is_empty() {
            break;
        }
        // What this trade took of ours: the buyer's picks, or the later
        // pick a seller sends with his man.
        let (to, went): (usize, Vec<(i32, u32, usize)>) = if t.buyer == me {
            (t.seller, t.picks.clone())
        } else if t.seller == me {
            (t.buyer, t.change.into_iter().chain(t.got.iter().copied()).collect())
        } else {
            continue;
        };
        let ours: Vec<(i32, u32)> = left.iter().copied().filter(|&(y, r)| went.contains(&(y, r, me))).collect();
        if ours.is_empty() {
            continue;
        }
        left.retain(|x| !ours.contains(x));
        let man = person(w, t.player).map(|i| (t.player, w.people[i].name.clone(), spot(w.people[i].player.position)));
        let why = match (t.player, man) {
            (u32::MAX, _) if t.text.contains("trade up to pick") => " to move up on draft night".to_string(),
            (_, Some((id, name, pos))) if t.buyer == me => {
                names.push(Named::Man(id));
                format!(" in the trade that brought {name} ({pos})")
            }
            (_, Some((id, name, pos))) => {
                names.push(Named::Man(id));
                format!(" along with {name} ({pos})")
            }
            _ => " in a trade".to_string(),
        };
        names.push(Named::Club(to));
        // Traded on since: who has it now.
        let on: Vec<String> = ours
            .iter()
            .filter_map(|&(y, r)| {
                let now = w.market.picks.owner_of(y, r, me);
                (now != to).then(|| {
                    names.push(Named::Club(now));
                    format!("the {} have the {y} {} now", w.nfl[now].name, round_word(r))
                })
            })
            .collect();
        let on = if on.is_empty() { String::new() } else { format!("; {}", list(&on)) };
        out.push(format!("{}: went to the {}{why}, {}{on}", own_words(&ours), w.nfl[to].name, month_words(t.date)));
    }
    // No trade on the books names them: only who has them.
    let mut who: Vec<(usize, Vec<(i32, u32)>)> = Vec::new();
    for (y, r) in left {
        let o = w.market.picks.owner_of(y, r, me);
        match who.iter_mut().find(|x| x.0 == o) {
            Some(x) => x.1.push((y, r)),
            None => who.push((o, vec![(y, r)])),
        }
    }
    for (o, v) in who {
        names.push(Named::Club(o));
        out.push(format!("{}: the {} have {}", own_words(&v), w.nfl[o].name, if v.len() == 1 { "it" } else { "them" }));
    }
    out
}

/// The most men he names as ones other clubs would pay a pick for.
const MAX_MEN: usize = 3;

/// The round of the next draft whose middle pick costs about this much, if
/// it's worth a pick at all.
pub(super) fn worth(w: &World, points: f64) -> Option<u32> {
    let year = deals::first_draft(w);
    (1..=crate::world::franchise::draft_rounds(year)).find(|&r| points >= trades::chart(true, (r as f64 - 0.5) * 32.0))
}

/// The most starters he names as ones who would bring more.
const MAX_STARTERS: usize = 2;

/// The men who would bring a pick today, dearest first: they can be traded
/// and at least two clubs would pay for them (`trades::fetches`), with the
/// round they'd bring. First those a GM has a reason to move
/// (`trade::moves`, the AI clubs' own rule), then the men it would hurt to
/// lose.
fn sellable(w: &World, me: usize) -> [Vec<(usize, u32)>; 2] {
    let mut v: Vec<(usize, f64, u32)> = w.clubs[me]
        .roster
        .iter()
        .copied()
        .filter(|&i| bargain::movable(w, me, i))
        .filter_map(|i| {
            let p = trades::fetches(w, me, me, i)?;
            Some((i, p, worth(w, p)?))
        })
        .collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    let (spare, hurt): (Vec<_>, Vec<_>) = v.into_iter().partition(|x| !trade::moves(w, me, x.0).is_empty());
    [
        spare.iter().take(MAX_MEN).map(|x| (x.0, x.2)).collect(),
        hurt.iter().take(MAX_STARTERS).map(|x| (x.0, x.2)).collect(),
    ]
}

/// The ways to get picks back that are open to the club today.
fn ways(w: &World, me: usize, names: &mut Vec<Named>) -> Vec<String> {
    let mut out = Vec::new();
    let first = deals::first_draft(w);
    let all = deals::picks_of(w, me);
    let in_year = |y: i32| all.iter().filter(|p| p.year == y).count();
    let [spare, hurt] = sellable(w, me);
    let mut priced = |v: &[(usize, u32)]| -> String {
        let v: Vec<String> = v
            .iter()
            .map(|&(i, r)| {
                let p = &w.people[i];
                names.push(Named::Man(p.player.id));
                format!(
                    "{} ({}, {}) about a {}-round pick",
                    p.name,
                    spot(p.player.position),
                    p.player.age,
                    round_word(r)
                )
            })
            .collect();
        list(&v)
    };
    out.push(if spare.is_empty() {
        "Trading a player is the main way to get picks, but nobody the club could easily spare would bring one today"
            .to_string()
    } else {
        format!(
            "Trading a player is the main way to get picks. Of the men the club could spare, this is what other clubs would pay today: {}",
            priced(&spare)
        )
    });
    if !hurt.is_empty() {
        out.push(format!("Men it would hurt to lose would bring: {}", priced(&hurt)));
    }
    if let Some(day) = handshake::official(w) {
        out.push(format!(
            "A trade can be agreed today, but it only becomes official when the new league year opens on {}",
            date_words_year(day)
        ));
    }
    if in_year(first) == 0 && in_year(first + 1) + in_year(first + 2) > 0 {
        out.push(format!(
            "A later pick can be traded for one in {first}, but it costs about a round for each year: it moves the hole, it doesn't fill it"
        ));
    } else if in_year(first) > 0 {
        out.push(format!("Trading down on draft night turns one {first} pick into more, or into a better one later"));
    }
    let own_first = |y: i32| w.market.picks.owner_of(y, 1, me);
    match own_first(first) {
        o if o == me || o == trades::NOBODY => {}
        o => {
            names.push(Named::Club(o));
            out.push(format!(
                "Losing brings nothing back for {first}: the {} own the club's first-rounder, however high it falls",
                w.nfl[o].name
            ));
        }
    }
    if own_first(first + 1) == me {
        out.push(format!(
            "The club's own {} first is still here: how the season before it goes decides how high it is",
            first + 1
        ));
    }
    // Compensatory picks: last spring's free agents for the coming draft,
    // until the league awards them, then the men whose deals are up.
    let awarded = w.market.picks.comp.iter().any(|c| c.year == first);
    if !awarded {
        let n = |f: fn(&(i32, usize, usize, usize, f64)) -> usize| {
            w.market.picks.cfa.iter().filter(|x| x.0 == first - 1 && f(x) == me).count()
        };
        let (left, came) = (n(|x| x.2), n(|x| x.3));
        out.push(if left > came {
            format!(
                "The league hands out {first} compensatory picks in the spring, for free agents lost the spring before: the club lost {left} and signed {came}, so one or more may come"
            )
        } else {
            format!(
                "Don't count on a compensatory pick in {first}: the club lost {} the spring before and signed {came}",
                count_of(left, "free agent")
            )
        });
    }
    let coming = handshake::first_year(w);
    if !deals::window_open(w) {
        let mut up: Vec<(usize, f64)> = w.clubs[me]
            .roster
            .iter()
            .filter_map(|&i| {
                let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
                (k.last_year() < coming).then(|| (i, k.apy()))
            })
            .collect();
        up.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        if !up.is_empty() {
            let v: Vec<String> = up
                .iter()
                .take(2)
                .map(|&(i, _)| {
                    names.push(Named::Man(w.people[i].player.id));
                    w.people[i].name.clone()
                })
                .collect();
            out.push(format!(
                "{} on deals that are up this spring, {} the best paid: each one who signs a real deal elsewhere counts toward a {} compensatory pick, each free agent the club signs counts against it",
                match up.len() {
                    1 => "1 player is".to_string(),
                    n => format!("{n} players are"),
                },
                list(&v),
                coming + 1
            ));
        }
    }
    if in_year(first) == 0 {
        out.push(format!("Undrafted players are free to sign right after the {first} draft: no pick needed"));
    }
    out
}

/// The club's draft picks for the card of a man whose business they are:
/// what it holds, where the rest went, and the ways back open today.
pub fn books(w: &World, me: usize) -> Books {
    let mut b = Books::default();
    b.lines.extend(held(w, me).into_iter().map(|x| format!("Holds in {x}")));
    let gone = gone(w, me, &mut b.names);
    if gone.is_empty() {
        b.lines.push("Every one of the club's own picks is still here".into());
    }
    b.lines.extend(gone.into_iter().map(|x| format!("Gone, {x}")));
    b.lines.extend(ways(w, me, &mut b.names));
    b.lines.push(
        "Every trade and every draft pick is the coach's own call, never yours to approve or refuse: you set the goals for the season, and here you tell him what you know and think"
            .into(),
    );
    let mut seen: Vec<Named> = Vec::new();
    b.names.retain(|n| {
        let new = !seen.contains(n);
        if new {
            seen.push(n.clone());
        }
        new
    });
    b
}

fn known(w: &World, him: Them, words: String) -> Known {
    let eye = makeup::makeup(w, him).judgement;
    Known {
        topic: Topic::Club,
        about: None,
        from: Source::Job,
        eye,
        point: None,
        says: Vec::new(),
        words,
        sure: super::knowing::sure_of(eye),
        day: None,
    }
}

/// Asked about the club itself ("what do we need?", "how's our cap?"):
/// where it stands this year, its holes, its cap room and its picks.
pub fn knows(w: &World, him: Them) -> Vec<Known> {
    let Some(me) = inside(w, him) else { return Vec::new() };
    let mut v = vec![match w.clubs[me].office.mode {
        Mode::Contend => "the club is going for it this year".to_string(),
        Mode::Middle => "the club is somewhere in the middle this year".to_string(),
        Mode::Rebuild => "the club is rebuilding: young players and picks".to_string(),
    }];
    let holes = desk::holes(w, me);
    if !holes.is_empty() {
        v.push(format!("the club needs help at {}", holes.join(" and ")));
    }
    if let Some(room) = desk::room_share(w, me) {
        v.push(
            if room > desk::ROOM_PLENTY {
                "the club has plenty of cap room"
            } else if room > desk::ROOM_SOME {
                "the club has some cap room"
            } else {
                "the club is tight against the cap"
            }
            .to_string(),
        );
    }
    v.push(count_words(w, me));
    v.into_iter().map(|x| known(w, him, x)).collect()
}

/// Asked about the picks: how many the club holds, and for a man without
/// them on his card (a coach of yours) where the rest went.
pub fn knows_picks(w: &World, him: Them) -> Vec<Known> {
    let Some(me) = inside(w, him) else { return Vec::new() };
    let mut v = vec![count_words(w, me)];
    if minds_picks(w, him).is_none() {
        v.extend(gone(w, me, &mut Vec::new()).into_iter().take(2));
    }
    v.into_iter().map(|x| known(w, him, x)).collect()
}

// --- A claim about the picks --------------------------------------------------------------------------------

/// A draft round said ("first", "1st").
fn round_of(x: &str) -> Option<u32> {
    (1..=7).find(|&r| x == round_word(r) || x == ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th"][r as usize - 1])
}

/// What you said about the club's picks, against the league's books: "we
/// have 0 picks in 2026", "we only have one first-rounder in 2027", "our
/// first is gone". None when the words make no claim the books can answer.
pub fn claim(w: &World, me: usize, said: &str) -> Option<Truth> {
    let v = said.to_lowercase();
    if !on_picks(&v) {
        return None;
    }
    // A draft at a time: "no picks in 2026, one in 2027 and 4 in 2028".
    let mut parts = vec![String::new()];
    for x in v.split_inclusive(char::is_whitespace) {
        let last = parts.last_mut().unwrap();
        last.push_str(x);
        let year = x.trim_matches(|c: char| !c.is_ascii_digit());
        if year.len() == 4 {
            parts.push(String::new());
        }
    }
    let read: Vec<Truth> = parts.iter().filter_map(|p| claim_part(w, me, p)).collect();
    [Truth::False, Truth::True].into_iter().find(|t| read.contains(t))
}

fn claim_part(w: &World, me: usize, v: &str) -> Option<Truth> {
    let mut t = recruit::tokens(v);
    // A part that names no pick counts only as the tail of a list ("no
    // picks in 2026, one in 2027").
    if !on_picks(v) && t.len() > 5 {
        return None;
    }
    let any = |t: &[String], words: &[&str]| t.iter().any(|x| words.contains(&x.as_str()));
    // What a pick became, a pick still to be made, or anything else counted:
    // not what the club holds.
    if any(&t, &["drafted", "took", "produced", "became", "will", "going", "until", "till", "before"])
        || any(&t, &["games", "wins", "losses", "players", "guys", "men", "starters", "years", "seasons"])
    {
        return None;
    }
    let first = deals::first_draft(w);
    let years: Vec<i32> = t.iter().filter_map(|x| x.parse::<i32>().ok()).filter(|y| *y > 1900).collect();
    if years.len() > 1 || years.iter().any(|y| !drafts(w).contains(y)) {
        return None;
    }
    let year = years
        .first()
        .copied()
        .or_else(|| ["this year", "this draft", "this spring"].iter().any(|x| v.contains(x)).then_some(first));
    let round = t.iter().enumerate().find_map(|(i, x)| {
        let r = round_of(x)?;
        // "our first pick" is the first one made, not a round.
        (r > 1 || t.get(i + 1).is_none_or(|n| n != "pick")).then_some(r)
    });
    t.retain(|x| x.parse::<i32>().map_or(round_of(x).is_none(), |n| n < 100));
    if any(&t, &["gone", "gave", "traded", "lost", "sold", "away", "shipped", "missing"]) {
        let hit = lost(w, me).iter().any(|&(y, r)| year.is_none_or(|x| x == y) && round.is_none_or(|x| x == r));
        return Some(if hit { Truth::True } else { Truth::False });
    }
    let none = ["no", "0", "zero", "none", "nothing", "without", "don't", "haven't", "aren't"];
    let n = if any(&t, &none) { 0.0 } else { recruit::count_in(&t)? };
    let all = deals::picks_of(w, me);
    let count = |y: Option<i32>| {
        all.iter().filter(|p| y.is_none_or(|y| p.year == y) && round.is_none_or(|r| p.round == r)).count() as f64
    };
    match year {
        Some(y) => Some(if count(Some(y)) == n { Truth::True } else { Truth::False }),
        // No draft named: the next one, or all of them together.
        None => (count(Some(first)) == n || count(None) == n).then_some(Truth::True),
    }
}
