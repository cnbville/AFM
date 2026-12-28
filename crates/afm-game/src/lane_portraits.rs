//! Lane commands: portraits of your own team (`docs/design/portraits.md`,
//! step 3). `call` answers the commands this lane owns and returns None for
//! any other.
//!
//! The game knows who is on your team and what he looks like; the pictures,
//! the money and the worker are `afm_ai::portraits`, and the app's side of
//! the worker (its process and the key) is `studio.rs`. Nothing here reaches
//! the network, and the key never comes into the game's process.
//!
//! - `portraits_status`: on or off, the month's money, what the worker does,
//!   and your team: how many men, how many portraits, how many are still to
//!   be made and at what price;
//! - `portraits_on {on, men}`: the switch. Turning it on says yes to the
//!   price you were shown for `men` portraits, for this team; another team
//!   asks again. Off empties the waiting list;
//! - `portraits_limit {usd}`: the monthly limit;
//! - `portraits_due {most}`: the next men whose drawn heads the page should
//!   draw and send, the best players first; `{id}` the one man whose request
//!   may have been paid for, to repeat it;
//! - `portraits_ask {id, for, data, again}`: his drawn head, put on the
//!   waiting list. `for` is the picture `portraits_due` named, so a head
//!   drawn before another save was opened is not taken for somebody else's.
//!   `again` repeats one that may have been paid for;
//! - `portraits_go_on`: go on after a stop;
//! - `portrait {id}`: his portrait for the player page; `portraits {ids}`:
//!   the small ones for a list.
//!
//! A portrait belongs to one team headshot (`World::photos`: one when he
//! joins, then one every 4 years), so a new headshot is what makes a new
//! portrait due, and going back to an older save finds the older one. One
//! portrait stands for his headshots with that team for 4 years (`stand_in`).
//! It shows only while he is on your team.
//!
//! An NFL club holds 90 men until the final cuts, so before them only the
//! men it would keep are due (`Safe`), and a practice squad, which changes
//! every week, waits until a man makes the 53.

use afm_engine::same::Same;
use std::collections::HashSet;

use afm_ai::portraits::{Book, DOLLAR, End, Folder, Job, LIMIT_MOST, PRICE, PicId, RESERVE, SIZE, State, faking, now};
use afm_ai::{month_now, spend::usd};
use afm_engine::numbers::{money_full, num};
use afm_engine::world::front_office::roster::{self, Cut};
use afm_engine::world::looks::{Looks, Photo, PhotoTeam};
use afm_engine::world::pro::Status;
use afm_engine::world::{Person, World, counts};
use serde_json::{Value, json};

use crate::lane_faces::{b64_decode, b64_encode, current_team, portrait_prompt, spec};
use crate::views::{self, TeamRef, team_colors, team_name};
use crate::{Game, Reply};

pub fn call(g: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    Some(match cmd {
        "portraits_status" => status(g),
        "portraits_on" => switch(g, args),
        "portraits_limit" => limit(g, args),
        "portraits_due" => due(g, args),
        "portraits_ask" => ask(g, args),
        "portraits_go_on" => go_on(g),
        "portrait" => portrait(g, args),
        "portraits" => small(g, args),
        // The app answers these before they reach the game (`studio.rs`).
        "portraits_key_set" | "portraits_key_clear" => Err("The portraits' key is kept by the app.".into()),
        _ => return None,
    })
}

// --- Who gets one ------------------------------------------------------------------------------

/// Your team, when its men can have portraits.
fn team(w: &World) -> Result<(TeamRef, PhotoTeam), &'static str> {
    match views::mine(w) {
        Some(t @ TeamRef::College(i)) => Ok((t, PhotoTeam::College(i))),
        Some(t @ TeamRef::Nfl(i)) => Ok((t, PhotoTeam::Nfl(i))),
        // Cain, 2026-12-24: high school careers keep the drawn heads only.
        Some(TeamRef::HighSchool(_)) => Err("High school careers keep the drawn heads."),
        Some(TeamRef::Other(_)) => Err("This league keeps the drawn heads."),
        None => Err("You have no team yet."),
    }
}

/// The world's folder: its seed. The ids and looks its people go by are
/// that seed's, in every career and save made from it.
fn world_name(w: &World) -> String {
    w.options.seed.to_string()
}

/// "world/team", what your yes to the price is for.
fn team_key(w: &World, t: PhotoTeam) -> String {
    let at = match t {
        PhotoTeam::College(i) => format!("c{i}"),
        PhotoTeam::Nfl(i) => format!("n{i}"),
        PhotoTeam::HighSchool(i) => format!("h{i}"),
        PhotoTeam::None => "x".into(),
    };
    format!("{}/{at}", world_name(w))
}

/// One man in this world, in every career played from it. His id and looks
/// number are not enough: the number is worked out from the id, so a boy
/// born after your career began has the same two as another boy in another
/// career on the same world. His name, birthday and heritage tell them apart
/// (the day without its year, which the editor's age moves).
fn man_name(w: &World, p: &Person) -> String {
    let looks = if p.looks.is_set() { p.looks } else { Looks::new(w.options.seed, p.player.id) };
    let (_, month, day) = p.born.parts();
    let who = format!("{}|{month}-{day}|{}", p.name, p.ethnicity.key());
    // FNV-1a: the same on every machine and in every version.
    let mark = who.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    format!("{}-{:08x}-{:08x}", p.player.id, looks.0, (mark ^ (mark >> 32)) as u32)
}

fn pic(w: &World, p: &Person, shot: &Photo) -> PicId {
    PicId { world: world_name(w), man: man_name(w, p), shot: shot.key.clone() }
}

/// How long a portrait stands: a team headshot is every 4 years.
const YEARS: i32 = 4;

/// The pictures that do for this headshot, his own first, then those of the
/// three years before with the same team. A man who joins in January has his
/// first headshot filed under the season that is ending until the new one
/// starts after the Super Bowl, and under the new one from then on: one
/// headshot, one portrait.
fn stand_in(w: &World, p: &Person, shot: &Photo) -> impl Iterator<Item = PicId> + use<> {
    let own = pic(w, p, shot);
    let (team, year) = (shot.key.rsplit_once('-').map_or("", |k| k.0).to_string(), shot.year);
    (0..YEARS).map(move |k| PicId { shot: format!("{team}-{}", year - k), ..own.clone() })
}

/// The headshot that makes his picture due: only one with your team, and not
/// for a man on his way out.
fn wanted(w: &World, i: usize, at: PhotoTeam) -> Option<Photo> {
    let p = &w.people[i];
    if p.cal.portal.is_some() || counts::done(w, i) {
        return None;
    }
    w.photos(p).pop().filter(|ph| ph.team == at)
}

/// Which of your men are sure enough of their place to pay for.
enum Safe {
    /// A college roster: every man on it.
    All,
    /// An NFL club before the final cuts: the 53 your staff would keep
    /// today, with your own cut plan over it. It moves as camp goes, so a
    /// man on the edge can still be paid for and cut.
    Projected(HashSet<usize>),
    /// An NFL club from the final cuts on: the 53 and the reserve list, and
    /// once the regular season is over no man whose deal ends with it.
    Cuts { over: bool },
}

impl Safe {
    fn of(w: &World, at: PhotoTeam) -> Safe {
        let PhotoTeam::Nfl(t) = at else { return Safe::All };
        if roster::cuts_made(w) {
            return Safe::Cuts { over: w.today >= w.dates.black_monday };
        }
        let plan = &w.front_office.roster.plan;
        let of = |i: usize| plan.iter().find(|x| x.0 == w.people[i].player.id).map(|x| x.1);
        let (rank, staff, _) = roster::staff_cut(w, t);
        Safe::Projected(
            rank.into_iter()
                .map(|x| x.0)
                .filter(|&i| match of(i) {
                    Some(c) => c == Cut::Keep,
                    None => staff.contains(&i),
                })
                // A deal that ends before camp is not a place on the 53.
                .filter(|&i| signed_for(w, i, w.year))
                .collect(),
        )
    }

    fn has(&self, w: &World, i: usize) -> bool {
        match self {
            Safe::All => true,
            Safe::Projected(v) => v.contains(&i),
            Safe::Cuts { over } => {
                w.people[i].pro.as_ref().is_some_and(|c| matches!(c.status, Status::Roster | Status::Reserve))
                    && (!over || signed_for(w, i, w.dates.season + 1))
            }
        }
    }

    /// What the `n` others wait for, for the screen.
    fn why(&self, n: usize) -> String {
        if n == 0 {
            return String::new();
        }
        let (one, others) = (n == 1, num(n as i64));
        let wait = if one { "waits" } else { "wait" };
        match self {
            Safe::All => String::new(),
            Safe::Projected(_) => format!("{others} more {wait} for a new deal or the final cuts."),
            Safe::Cuts { over: false } => format!("{others} on the practice squad {wait} for a place on the 53."),
            Safe::Cuts { over: true } => format!("{others} more {wait} for a new deal or a place on the 53."),
        }
    }
}

/// Whether an NFL man's deal runs through this league year.
fn signed_for(w: &World, i: usize, year: i32) -> bool {
    let c = w.people[i].pro.as_ref();
    c.and_then(|c| c.contract.as_ref()).is_some_and(|k| k.last_year() >= year)
}

/// Your men and the headshot each needs a picture for, the best players
/// first by your staff's read, so a limit that runs out leaves out the ones
/// you see least.
fn men(w: &World, t: TeamRef, at: PhotoTeam) -> Vec<(usize, Photo)> {
    let mut v: Vec<(f64, usize, Photo)> = views::roster_people(w, t)
        .into_iter()
        .filter_map(|i| {
            let read = crate::lane_squadboards::mid(crate::reads::overall(w, i)).unwrap_or(0.0);
            wanted(w, i, at).map(|shot| (read, i, shot))
        })
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().map(|(_, i, shot)| (i, shot)).collect()
}

/// The portrait he shows: his newest one with your team, while he is on it.
/// An older one stays until the new one is made.
fn shown(w: &World, p: &Person, f: &Folder) -> Option<PicId> {
    let (t, at) = team(w).ok()?;
    if current_team(w, p) != Some(t) {
        return None;
    }
    w.photos(p).into_iter().rev().take_while(|ph| ph.team == at).flat_map(|ph| stand_in(w, p, &ph)).find(|id| f.has(id))
}

/// Takes everyone this career doesn't want off the waiting list: a man who
/// was cut, traded or left before his turn is not paid for, and another
/// career's men wait until it is opened again (they are due there still).
fn tidy(w: &World, f: &Folder) {
    if f.waiting().is_empty() {
        return;
    }
    let wanted: HashSet<PicId> = match team(w) {
        Ok((t, at)) => {
            let safe = Safe::of(w, at);
            views::roster_people(w, t)
                .into_iter()
                .filter(|&i| safe.has(w, i))
                .filter_map(|i| Some(stand_in(w, &w.people[i], &self::wanted(w, i, at)?)))
                .flatten()
                .collect()
        }
        Err(_) => HashSet::new(),
    };
    f.keep_waiting(|id| wanted.contains(id));
}

/// Your men sorted by where their portraits stand.
#[derive(Default)]
struct Standing {
    /// The men who have a portrait or are to get one now.
    men: usize,
    /// The men who wait for a surer place (`Safe`), and what for.
    later: usize,
    why: String,
    have: usize,
    waiting: usize,
    /// Asked for once and maybe paid, with no picture (person indexes).
    maybe: Vec<usize>,
    due: Vec<usize>,
}

/// Where one man's portrait stands.
enum At {
    Have,
    Waiting,
    /// The last request for it, which may be paid.
    Maybe(Option<End>),
    Due,
}

fn stands(w: &World, p: &Person, shot: &Photo, f: &Folder, waiting: &HashSet<PicId>, book: &Book) -> At {
    if stand_in(w, p, shot).any(|id| f.has(&id)) {
        return At::Have;
    }
    if stand_in(w, p, shot).any(|id| waiting.contains(&id)) {
        return At::Waiting;
    }
    match stand_in(w, p, shot).find_map(|id| book.last_paid(&id.path())) {
        // On its way.
        Some(it) if it.end.is_none() => At::Waiting,
        Some(it) => At::Maybe(it.end),
        None => At::Due,
    }
}

fn waiting(f: &Folder) -> HashSet<PicId> {
    f.waiting().into_iter().map(|(_, j)| j.pic).collect()
}

fn standing(w: &World, t: TeamRef, at: PhotoTeam, f: &Folder, book: &Book) -> Standing {
    let waiting = waiting(f);
    let safe = Safe::of(w, at);
    let mut s = Standing::default();
    for (i, shot) in men(w, t, at) {
        let stands = stands(w, &w.people[i], &shot, f, &waiting, book);
        // One he has already stays his.
        if !matches!(stands, At::Have) && !safe.has(w, i) {
            s.later += 1;
            continue;
        }
        s.men += 1;
        match stands {
            At::Have => s.have += 1,
            At::Waiting => s.waiting += 1,
            At::Maybe(_) => s.maybe.push(i),
            At::Due => s.due.push(i),
        }
    }
    s.why = safe.why(s.later);
    s
}

// --- Commands ------------------------------------------------------------------------------------

fn status(g: &Game) -> Reply {
    let f = Folder::of(&g.home);
    if let Some(w) = g.world.as_ref() {
        tidy(w, &f);
    }
    let set = f.settings();
    // Off, there may be no worker to say so.
    let state = if set.on { State::read(&f) } else { State { doing: "off".into(), ..State::default() } };
    let book = Book::read(&f.book());
    let month = book.as_ref().map(|b| b.month(&month_now())).unwrap_or_default();
    let left = set.limit.saturating_sub(month.nano);
    let waiting = f.waiting().len();
    // How many more this month's money makes, as the worker counts it: each
    // one starts only with room for its reserve.
    let free = left.saturating_sub(waiting as u64 * PRICE);
    let more = free.checked_sub(RESERVE.max(month.dearest)).map_or(0, |v| v / PRICE + 1) as usize;
    let mut v = json!({
        "on": set.on,
        "limit": usd(set.limit),
        "limit_most": usd(LIMIT_MOST),
        "month": month_now(),
        "spent": usd(month.nano),
        "left": usd(left),
        "made": month.made,
        "maybe_paid": month.maybe,
        "price": usd(PRICE),
        "waiting": waiting,
        "worker": state,
        "note": book.as_ref().err(),
        // The pretend service: nothing is paid (the browser build).
        "pretend": faking(),
    });
    let Some(w) = g.world.as_ref() else { return Ok(v) };
    v["team"] = match team(w) {
        Err(why) => json!({ "can": false, "why": why }),
        Ok((t, at)) => {
            // Without the book nobody knows who was paid for.
            let s = book.as_ref().map(|b| standing(w, t, at, &f, b)).unwrap_or_default();
            json!({
                "can": true,
                "name": team_name(w, t),
                "agreed": set.agreed.contains(&team_key(w, at)),
                "key": team_key(w, at),
                "men": s.men,
                "later": s.later,
                "later_why": s.why,
                "have": s.have,
                "waiting": s.waiting,
                "due": s.due.len(),
                "cost": usd(s.due.len() as u64 * PRICE),
                // How many of them this month's money makes.
                "fits": s.due.len().min(more),
                "maybe": s.maybe.iter().map(|&i| {
                    let p = &w.people[i];
                    json!({ "id": p.player.id, "name": p.name })
                }).collect::<Vec<_>>(),
            })
        }
    };
    Ok(v)
}

fn switch(g: &Game, args: &Value) -> Reply {
    let f = Folder::of(&g.home);
    let mut set = f.settings();
    set.on = args["on"].as_bool().ok_or("Missing on.")?;
    if set.on {
        let w = g.w()?;
        let (t, at) = team(w)?;
        let book = Book::read(&f.book())?;
        let n = standing(w, t, at, &f, &book).due.len();
        let key = team_key(w, at);
        // The yes is for the number you saw. A roster that changed since
        // shows its new price first.
        if !set.agreed.contains(&key) {
            if args["men"].as_u64() != Some(n as u64) {
                return Err(format!(
                    "That is {n} portraits for {}, about {}. Say yes to that number first.",
                    team_name(w, t),
                    money_full(usd(n as u64 * PRICE), 2)
                ));
            }
            set.agreed.push(key);
        }
        f.set(&set)?;
    } else {
        // Off first, so nothing more is sent, then the list.
        f.set(&set)?;
        f.clear_waiting();
    }
    status(g)
}

fn limit(g: &Game, args: &Value) -> Reply {
    let asked = args["usd"].as_f64().filter(|v| v.is_finite() && *v >= 0.0).ok_or("Give the limit in dollars.")?;
    let nano = (asked * 100.0).round() as u64 * (DOLLAR / 100);
    if nano > LIMIT_MOST {
        return Err(format!("The limit can be at most {} a month.", money_full(usd(LIMIT_MOST), 0)));
    }
    let f = Folder::of(&g.home);
    f.set(&afm_ai::portraits::Settings { limit: nano, ..f.settings() })?;
    status(g)
}

fn go_on(g: &Game) -> Reply {
    let f = Folder::of(&g.home);
    let set = f.settings();
    // Always later than the last one, so two in a second both count.
    f.set(&afm_ai::portraits::Settings { go_on: now().max(set.go_on + 1), ..set })?;
    status(g)
}

/// Whether portraits are on for your team here, with your yes to its price.
fn open(w: &World, f: &Folder) -> Result<(TeamRef, PhotoTeam), String> {
    let (t, at) = team(w)?;
    let set = f.settings();
    if !set.on || !set.agreed.contains(&team_key(w, at)) {
        return Err(format!("Portraits are not on for {}.", team_name(w, t)));
    }
    Ok((t, at))
}

fn due(g: &Game, args: &Value) -> Reply {
    let f = Folder::of(&g.home);
    let w = g.w()?;
    let (t, at) = open(w, &f)?;
    tidy(w, &f);
    let s = standing(w, t, at, &f, &Book::read(&f.book())?);
    let most = args["most"].as_u64().unwrap_or(6).min(24) as usize;
    let men: Vec<usize> = match args["id"].as_u64() {
        Some(id) => s.maybe.iter().copied().filter(|&i| w.people[i].player.id as u64 == id).collect(),
        None => s.due.iter().copied().take(most).collect(),
    };
    let colors = team_colors(w, t);
    let next: Vec<Value> = men
        .into_iter()
        .filter_map(|i| Some((i, wanted(w, i, at)?)))
        .map(|(i, shot)| {
            let p = &w.people[i];
            // No logo on the jersey, whatever pack is installed: real logos
            // are never sent.
            json!({ "id": p.player.id, "name": p.name, "for": pic(w, p, &shot).path(), "spec": spec(w, &w.face_of(p, None), &colors) })
        })
        .collect();
    Ok(json!({
        "next": next,
        "due": s.due.len(),
        // How the trial framed the drawn head before it was sent: the head's
        // 480 x 576 picture 24 down on a 480 x 600 grey ground, then scaled.
        "frame": { "size": [SIZE.0, SIZE.1], "of": [480, 600], "head": [0, 24, 480, 576], "ground": "#3a3c40" },
    }))
}

fn person(w: &World, args: &Value) -> Result<usize, String> {
    let id = args["id"].as_u64().ok_or("Missing id.")? as u32;
    w.people.iter().position(|p| p.player.id == id).ok_or_else(|| format!("No player {id}."))
}

fn ask(g: &Game, args: &Value) -> Reply {
    let f = Folder::of(&g.home);
    let w = g.w()?;
    let (t, at) = open(w, &f)?;
    let i = person(w, args)?;
    let p = &w.people[i];
    let shot = wanted(w, i, at)
        .filter(|_| views::roster_people(w, t).contains(&i))
        .ok_or_else(|| format!("{} is not on your team.", p.name))?;
    let id = pic(w, p, &shot);
    if args["for"].as_str().is_some_and(|named| named != id.path()) {
        return Err(format!("That head was not drawn for {} as he is now.", p.name));
    }
    let book = Book::read(&f.book())?;
    match stands(w, p, &shot, &f, &waiting(&f), &book) {
        At::Have => return Ok(json!({ "state": "have" })),
        At::Waiting => return Ok(json!({ "state": "waiting" })),
        At::Maybe(end) if args["again"] != true => {
            let why = if end == Some(End::Refused) { "OpenAI would not draw him" } else { "no portrait came" };
            return Ok(json!({ "state": "maybe_paid", "why": why }));
        }
        _ => {}
    }
    if !Safe::of(w, at).has(w, i) {
        return Err(format!("{} waits until his place is surer.", p.name));
    }
    // The worker sends a second request for a picture only with this.
    let after = book.last_paid(&id.path()).map(|it| it.ask.clone());
    let data = args["data"].as_str().ok_or("Missing his drawn head.")?;
    let head = data.split_once(";base64,").and_then(|(_, b)| b64_decode(b)).ok_or("That isn't a picture.")?;
    let words = portrait_prompt(w, p, &w.face_of(p, None));
    f.wait_for(&Job { pic: id, name: p.name.clone(), words, after }, &head)?;
    Ok(json!({ "state": "waiting" }))
}

fn data_url(p: &std::path::Path) -> Option<String> {
    Some(format!("data:image/jpeg;base64,{}", b64_encode(&std::fs::read(p).ok()?)))
}

fn portrait(g: &Game, args: &Value) -> Reply {
    let f = Folder::of(&g.home);
    let w = g.w()?;
    let p = &w.people[person(w, args)?];
    Ok(shown(w, p, &f).map_or(Value::Null, |id| json!({ "data": data_url(&f.picture(&id)), "shot": id.shot })))
}

/// His portrait for the player page's face (`lane_faces::face`): the picture
/// with its headshot's year, and, while portraits are on for your team, where
/// the next one stands: "waiting", "maybe" (asked for, and none came), "due",
/// "later" (he waits for a surer place) or "have".
pub(crate) fn on_page(g: &Game, w: &World, p: &Person) -> Value {
    let f = Folder::of(&g.home);
    let pic = shown(w, p, &f).and_then(|id| {
        let shot = w.photos(p).into_iter().rev().find(|ph| stand_in(w, p, ph).any(|x| x == id))?;
        Some(json!({ "data": data_url(&f.picture(&id))?, "year": shot.year, "joined": shot.joined }))
    });
    let next = || {
        let (t, at) = open(w, &f).ok()?;
        let i = views::roster_people(w, t).into_iter().find(|&i| w.people[i].player.id == p.player.id)?;
        let shot = wanted(w, i, at)?;
        let book = Book::read(&f.book()).ok()?;
        Some(match stands(w, p, &shot, &f, &waiting(&f), &book) {
            At::Have => json!({ "state": "have" }),
            _ if !Safe::of(w, at).has(w, i) => json!({ "state": "later" }),
            At::Waiting => json!({ "state": "waiting" }),
            At::Maybe(end) => json!({ "state": "maybe", "refused": end == Some(End::Refused) }),
            At::Due => json!({ "state": "due" }),
        })
    };
    json!({ "pic": pic, "next": next() })
}

/// A man's list picture, when he shows a portrait (`lane_faces::faces`).
pub(crate) fn list_picture(g: &Game, w: &World, p: &Person) -> Option<String> {
    let f = Folder::of(&g.home);
    shown(w, p, &f).and_then(|id| data_url(&f.small(&id)))
}

/// The small ones that exist, by id. Only small files are read here.
fn small(g: &Game, args: &Value) -> Reply {
    let f = Folder::of(&g.home);
    let w = g.w()?;
    let ids: HashSet<u64> =
        args["ids"].as_array().map(|v| v.iter().filter_map(Value::as_u64).take(400).collect()).unwrap_or_default();
    let mut out = serde_json::Map::new();
    if let Ok((t, _)) = team(w) {
        // Only your own men can have one, so nobody else is looked up.
        for i in views::roster_people(w, t) {
            let p = &w.people[i];
            if ids.contains(&(p.player.id as u64))
                && let Some(d) = shown(w, p, &f).and_then(|id| data_url(&f.small(&id)))
            {
                out.insert(p.player.id.to_string(), json!(d));
            }
        }
    }
    Ok(json!({ "small": out }))
}

#[cfg(test)]
#[path = "lane_portraits/tests.rs"]
mod tests;
