//! Your June camp by your name (national recruiting NR9,
//! `docs/design/national-recruiting.md`, "NR9: your camp by your name"):
//! any high school kid may sign up for your one-day camp, not only your
//! board, so its crowd is your name, his family's money and his distance.
//! A big name draws kids from most of the country; a small one draws its
//! own corner of the state. Every camper is measured and timed that day,
//! your position coaches watch the walk-ups in their groups, and the ones
//! they stop for come to you in one letter as leads.
//!
//! Who comes (`odds`): a kid has the June camps his family and his standing
//! give him (`times::camps_wanted`), and he spreads them over the schools
//! that hold camps (FBS and FCS, and yours): each school's name (`draw`),
//! how near it is, a big name's pull reaching further (`near`), and what
//! the trip costs his family (`trip`). A school that wants him weighs
//! `WANTED` times as much, yours when he is on your board, theirs when they
//! offered him; a kid committed elsewhere mostly stays away. Your share of
//! his camps is your weight over the sum. He comes to one of your two
//! Saturdays. A kid you invited comes to the next one whatever the draw.
//!
//! Your seat only: the other schools' camps are `times::camps`, and AI
//! staffs get this channel with lane NR15. Every size here is the build's
//! pick, proposed, not confirmed.

use rayon::prelude::*;

use super::dept::{self, Look};
use super::readers::{self, COACH, PERSONNEL, Staff};
use super::{Kind, reach};
use crate::calendar::Date;
use crate::world::coach::Group;
use crate::world::desk::Head;
use crate::world::folk::voice::Speaker;
use crate::world::folk::{facts, tips};
use crate::world::ground::standing::{self, Contact};
use crate::world::ground::{leads, people, projection};
use crate::world::program::Program;
use crate::world::season::key_uniform;
use crate::world::{Person, Stage, World, geo, recruiting, times};

/// The head coach's own name in a camp's draw; the rest is the program's
/// prestige (as your clinic's, lane NR8).
pub const COACH_NAME: f64 = 0.4;
/// How steeply kids choose the bigger name.
pub const STEEP: f64 = 1.5;
/// Miles at which a school's pull has halved, from a nameless school's to
/// the biggest name's; it falls with the cube of the miles past that, so
/// most of a crowd is local and the rest comes a few from each state.
pub const HALF: (f64, f64) = (50.0, 150.0);
/// A trip up to this many miles is a day's drive any family can make; past
/// the second it is a flight, which only money pays for.
pub const TRIP: (f64, f64) = (250.0, 600.0);
/// A school that wants him (your board, their offer) weighs this many
/// times as much in his choice.
pub const WANTED: f64 = 6.0;
/// How much a kid committed to another school still weighs your camp.
pub const COMMITTED: f64 = 0.15;
/// The most likely any kid is to come in a June.
pub const MOST: f64 = 0.9;
/// Kids one position coach flags off a camp day, and the most the letter
/// names.
pub const FLAGS_EACH: usize = 2;
pub const FLAGS: usize = 8;
/// Walk-ups from one school that bring their coach along (the kids on your
/// board always count as a contact with theirs).
pub const BROUGHT: usize = 3;
/// How many campers you can take in yourself in an hour at the stations, a
/// period at the one-on-one pit, and in a group you coach.
pub const STATIONS_SEEN: usize = 150;
pub const PIT_SEEN: usize = 60;
pub const GROUP_SEEN: usize = 24;

/// Keeps the camp's draws apart from every other keyed draw.
const SALT: u64 = 0xCA4B_0009;

/// Your one-day camps: the second and third Saturdays of June.
pub fn days(season: i32) -> [Date; 2] {
    crate::world::ground::week::beat::camp_days(season)
}

/// How big a name a camp has (0-1): the program's prestige and its head
/// coach's own name.
pub fn draw(w: &World, p: &Program) -> f64 {
    let coach = p.head_coach.and_then(|c| w.coaches.get(c)).map_or(0.0, |c| c.name_value() / 20.0);
    (1.0 - COACH_NAME) * p.prestige.clamp(0.0, 1.0) + COACH_NAME * coach.clamp(0.0, 1.0)
}

/// A school's pull over the miles: half as much at `HALF`, further out the
/// bigger the name.
fn near(draw: f64, miles: f64) -> f64 {
    let half = HALF.0 + (HALF.1 - HALF.0) * draw;
    1.0 / (1.0 + (miles / half).powi(3))
}

/// The part of a trip money has to pay for: none of a day's drive, all of
/// a flight.
fn far(miles: f64) -> f64 {
    ((miles - TRIP.0) / (TRIP.1 - TRIP.0)).clamp(0.0, 1.0)
}

/// A camp's weight in a kid's choice, without his money: what any family
/// can reach, and what only money reaches.
fn weigh(draw: f64, miles: f64) -> (f64, f64) {
    let v = draw.max(0.02).powf(STEEP) * near(draw, miles);
    (v * (1.0 - far(miles)), v * far(miles))
}

/// Every other school that holds camps, as each state's kids see it (from
/// the state's center).
struct Hosts {
    /// Program index to its place in a state's row.
    at: Vec<Option<usize>>,
    /// Each state's row: every host's weight.
    by: Vec<Vec<(f64, f64)>>,
    /// Each state's sum over the hosts.
    sum: Vec<(f64, f64)>,
}

fn hosts(w: &World, prog: usize) -> Hosts {
    let year = w.year;
    let list: Vec<usize> = (0..w.programs.len())
        .filter(|&j| j != prog && times::camp_host_ok(&w.programs[j]) && w.programs[j].plays(year))
        .collect();
    let mut at = vec![None; w.programs.len()];
    let mut places = Vec::with_capacity(list.len());
    for (k, &j) in list.iter().enumerate() {
        at[j] = Some(k);
        let p = &w.programs[j];
        places.push((draw(w, p), geo::campus(p.state, &p.city)));
    }
    let by: Vec<Vec<(f64, f64)>> = geo::STATE_CENTERS
        .iter()
        .map(|&(_, lat, lon)| places.iter().map(|&(dr, c)| weigh(dr, geo::miles_between((lat, lon), c))).collect())
        .collect();
    let sum = by.iter().map(|v| v.iter().fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1))).collect();
    Hosts { at, by, sum }
}

/// Everyone who may come to your camps this June, with his chance of
/// coming at all (people index, chance; in person order). The sum is the
/// two days' expected crowd, short of the kids you invited.
pub fn odds(w: &World, prog: usize, season: i32) -> Vec<(usize, f64)> {
    let mut board = dept::watch(w, prog);
    board.sort_unstable();
    odds_with(w, prog, season, &board)
}

fn odds_with(w: &World, prog: usize, season: i32, board: &[usize]) -> Vec<(usize, f64)> {
    let p = &w.programs[prog];
    let mine = draw(w, p);
    let hosts = hosts(w, prog);
    let campus = geo::campus(p.state, &p.city);
    // Your campus from each high school's town.
    let miles: Vec<f64> = (0..w.high_schools.len())
        .map(|h| geo::miles_between(recruiting::home_place(&w.high_schools, h, w.high_schools[h].state), campus))
        .collect();
    w.people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter_map(|(i, q)| {
            let on_board = board.binary_search(&i).is_ok();
            let camps = times::june_camps(q, season).or_else(|| {
                // A kicker or a snapper on your board comes with the rest
                // of it; the others have their own camps.
                (on_board && q.stage == Stage::HighSchool).then(|| times::camps_wanted(q, 1.0))
            })?;
            let money = q.bg.money.clamp(0.0, 1.0);
            let pay = |x: (f64, f64)| x.0 + x.1 * money;
            let miles = miles.get(q.hs).copied().unwrap_or_else(|| geo::miles(p.state, q.home_state));
            let yours = q.cal.offers.contains(&prog) || q.cal.early_offers.iter().any(|o| o.0 == prog);
            let mut us = pay(weigh(mine, miles));
            match q.cal.commit {
                Some((j, _, _)) if j != prog => us *= COMMITTED,
                _ if on_board || yours => us *= WANTED,
                _ => {}
            }
            let st = q.home_state.min(hosts.by.len() - 1);
            let mut them = pay(hosts.sum[st]);
            let mut asked: Vec<usize> = q.cal.offers.clone();
            asked.extend(q.cal.early_offers.iter().map(|o| o.0));
            asked.sort_unstable();
            asked.dedup();
            for k in asked.into_iter().filter_map(|j| hosts.at.get(j).copied().flatten()) {
                them += (WANTED - 1.0) * pay(hosts.by[st][k]);
            }
            let share = us / (us + them).max(1e-12);
            let chance = (1.0 - (-camps * share).exp()).min(MOST);
            (chance > 1e-6).then_some((i, chance))
        })
        .collect()
}

/// Who comes to your one-day camp on a camp day (people indexes): your
/// board first, then the kids you invited to fill their blanks (Ground lane
/// G4), then the ones who signed up on their own. Keyed, so the camp's
/// scene in the morning (lane G5) sees the same campers the day's looks get
/// that night.
pub(crate) fn campers(w: &World, prog: usize, d: Date) -> Vec<usize> {
    let season = d.year();
    let board = dept::watch(w, prog);
    let mut sorted = board.clone();
    sorted.sort_unstable();
    let key = readers::staff_key(Staff::Program(prog)) ^ SALT ^ (season as u64) << 40;
    let second = days(season)[1] == d;
    // A kid at another school's camp today can't be at yours too.
    let mut in_state: Vec<Vec<usize>> = vec![Vec::new(); w.states.len()];
    for (j, g) in w.programs.iter().enumerate() {
        if times::camp_host_ok(g) && j != prog {
            in_state[g.state].push(j);
        }
    }
    let came: Vec<usize> = odds_with(w, prog, season, &sorted)
        .into_iter()
        .filter(|&(i, chance)| {
            let q = &w.people[i];
            let id = q.player.id as u64;
            key_uniform(key, id) < chance
                && (key_uniform(key ^ 0x5A7, id) < 0.5) == second
                && !at_yours(w, q.player.id, season)
                && times::camp_host(w, q, d, Some(prog), &in_state[q.home_state]).is_none()
        })
        .map(|x| x.0)
        .collect();
    let invited: Vec<usize> = w
        .scouting
        .dept
        .asks
        .iter()
        .filter(|a| a.1 == Kind::Camp)
        .filter_map(|a| super::place(w, a.0))
        .filter(|&i| w.people[i].stage == Stage::HighSchool)
        .collect();
    let mut out: Vec<usize> =
        board.into_iter().filter(|i| came.binary_search(i).is_ok() || invited.contains(i)).collect();
    for i in invited {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    let known: std::collections::HashSet<usize> = out.iter().copied().collect();
    out.extend(came.into_iter().filter(|i| !known.contains(i)));
    out
}

/// Whether he has been to your camp this June already.
fn at_yours(w: &World, id: u32, season: i32) -> bool {
    w.scouting.dept.looks.get(&id).is_some_and(|v| v.iter().any(|l| l.kind == Kind::Camp && l.date.year() == season))
}

/// A kid your position coach stopped for.
struct Flag {
    i: usize,
    who: u32,
    read: reach::Read,
}

/// Your camp day: every camper measured, timed and looked at by his
/// position coach; your coaches' eyes on the walk-ups; one letter.
pub(crate) fn day(w: &mut World, prog: usize, d: Date) {
    // The crowd you stood in this morning, when you ran the camp yourself:
    // an offer you made on the spot changes nobody's day.
    let there = &w.scouting.film.there;
    let morning = there.camps.iter().chain(there.camp.iter()).find(|c| c.date == d);
    let kids: Vec<usize> = match morning {
        Some(c) => c.campers.iter().filter_map(|&id| super::place(w, id)).collect(),
        None => campers(w, prog, d),
    };
    if kids.is_empty() {
        return;
    }
    let board: std::collections::HashSet<usize> = dept::watch(w, prog).into_iter().collect();
    let asked: Vec<u32> = w.scouting.dept.asks.iter().filter(|a| a.1 == Kind::Camp).map(|a| a.0).collect();
    let hc = w.programs[prog].head_coach;
    let you = readers::you(w);
    let mut walk_ups: Vec<(usize, u32)> = Vec::new();
    let mut ours = 0;
    for &i in &kids {
        let q = &w.people[i];
        let (id, kicker) = (q.player.id, q.player.position.is_specialist());
        let man = dept::evaluator_for(w, prog, i).or(hc);
        if !kicker {
            times::your_camp(w, i, prog, d);
        }
        if board.contains(&i) || asked.contains(&id) || leads::lead(w, id).is_some_and(|l| l.live()) {
            ours += 1;
            dept::add(w, id, man.map_or(PERSONNEL, |c| COACH + c as u32), Kind::Camp, d);
            w.scouting.dept.asks.retain(|a| a.0 != id || a.1 != Kind::Camp);
        } else {
            // A walk-up in a group with no coach of its own: your personnel
            // staff watch him, since you can't be at every station.
            let who = man.filter(|&c| you != Some(c)).map_or(PERSONNEL, |c| COACH + c as u32);
            dept::file(w, id, who, Kind::Camp, d);
            walk_ups.push((i, who));
        }
    }
    coaches(w, prog, &walk_ups, d);
    let flags = watch_walk_ups(w, prog, &walk_ups, d);
    letter(w, prog, d, &kids, ours, walk_ups.len(), &flags);
}

/// The high school coaches who came along with their walk-ups: an event
/// with each.
fn coaches(w: &mut World, prog: usize, walk_ups: &[(usize, u32)], d: Date) {
    if standing::seat_program(w) != Some(prog) {
        return;
    }
    let mut by: std::collections::BTreeMap<usize, (usize, u32)> = std::collections::BTreeMap::new();
    for &(i, who) in walk_ups {
        by.entry(w.people[i].hs).or_insert((0, who)).0 += 1;
    }
    for (h, (n, who)) in by {
        if n >= BROUGHT
            && let Some(c) = people::head_coach_of(w, h)
        {
            let man = (who >= COACH).then(|| (who - COACH) as usize);
            standing::contact(w, prog, man, c, Contact::Event(1.0), 1.0, d);
        }
    }
}

/// Your position coaches watch the walk-ups in their groups, each by his
/// own eye against your level's floor and by your department's instruction
/// (the best now, or projection), and stop for their best `FLAGS_EACH`. A
/// day in shorts shows less than a season's film (`reach::REEL`).
fn watch_walk_ups(w: &mut World, prog: usize, walk_ups: &[(usize, u32)], d: Date) -> Vec<Flag> {
    leads::classes(w);
    let look = w.scouting.dept.reach_look;
    let level = tips::rank(w.programs[prog].division);
    let played = recruiting::hs_played(w);
    let mut out: Vec<Flag> = Vec::new();
    for g in 0..Group::ALL.len() {
        let mine: Vec<(usize, u32)> = walk_ups
            .iter()
            .copied()
            .filter(|x| Group::of(w.people[x.0].player.position) as usize == g)
            .filter(|x| {
                let p = &w.people[x.0];
                !p.player.position.is_specialist() && leads::end_of(w, prog, p, d).is_none()
            })
            .collect();
        let Some(&(_, who)) = mine.first() else { continue };
        let Some(r) = readers::reader(w, Staff::Program(prog), who, g) else { continue };
        let eye = reach::Eye { key: r.key, judge: r.judge, potential: r.potential };
        let ww = &*w;
        let mut v: Vec<Flag> = mine
            .par_iter()
            .filter_map(|&(i, who)| reach::read_one(ww, eye, i, look, level, &played).map(|read| Flag { i, who, read }))
            .collect();
        v.sort_by(|a, b| order(look, a, b));
        v.truncate(FLAGS_EACH);
        out.extend(v);
    }
    out.sort_by(|a, b| order(look, a, b));
    out.truncate(FLAGS);
    out
}

/// The best first: on projection the projections, then by claim and read.
fn order(look: Look, a: &Flag, b: &Flag) -> std::cmp::Ordering {
    let first = |r: &reach::Read| (look == Look::Projection && r.projected) as u8;
    first(&b.read)
        .cmp(&first(&a.read))
        .then(b.read.claim.cmp(&a.read.claim))
        .then(b.read.at.total_cmp(&a.read.at))
        .then(a.i.cmp(&b.i))
}

/// The state he plays high school football in, or lives in.
fn state_of(w: &World, p: &Person) -> usize {
    w.high_schools.get(p.hs).map_or(p.home_state, |h| h.state)
}

/// How many states a camp's campers came from, and the furthest.
pub fn from_states(w: &World, prog: usize, ids: impl Iterator<Item = u32>) -> (usize, Option<usize>) {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if let Some(i) = super::place(w, id) {
            seen.insert(state_of(w, &w.people[i]));
        }
    }
    let home = w.programs[prog].state;
    let furthest = seen
        .iter()
        .copied()
        .filter(|&s| s != home)
        .max_by(|&a, &b| geo::miles(home, a).total_cmp(&geo::miles(home, b)).then(b.cmp(&a)));
    (seen.len(), furthest)
}

/// "from 23 states", "from Ohio" when they are all from one.
pub fn from_words(w: &World, prog: usize, ids: &[u32]) -> String {
    let (n, _) = from_states(w, prog, ids.iter().copied());
    if n == 1 {
        let home = ids.first().and_then(|&id| super::place(w, id)).map(|i| state_of(w, &w.people[i]));
        return home.map_or(String::new(), |s| format!("from {}", facts::state_name(&w.states[s].code)));
    }
    format!("from {n} states")
}

/// A count as print writes it ("1,140").
pub fn count(n: usize) -> String {
    if n >= 1000 { format!("{},{:03}", n / 1000, n % 1000) } else { n.to_string() }
}

/// The kids at your camp you can take in yourself in the time you have:
/// every one when the crowd is small enough; else a keyed part of it,
/// the kids you already work first when you stand where your staff puts
/// them (`known`).
pub(crate) fn in_sight(w: &World, ids: &[u32], most: usize, salt: u64, known: bool) -> Vec<u32> {
    if ids.len() <= most {
        return ids.to_vec();
    }
    let key = w.options.seed as u64 ^ SALT ^ salt ^ (w.today.0 as u64) << 24;
    let mut v: Vec<(bool, f64, u32)> =
        ids.iter().map(|&id| (known && !matters(w, id), key_uniform(key, id as u64), id)).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    v.truncate(most);
    v.into_iter().map(|x| x.2).collect()
}

/// The campers in the group you coach yourself: the kids you work first,
/// then as many of the rest as one group holds.
pub(crate) fn your_group(w: &World, campers: &[u32], g: Group) -> Vec<u32> {
    let all: Vec<u32> = campers
        .iter()
        .copied()
        .filter(|&id| super::place(w, id).is_some_and(|i| Group::of(w.people[i].player.position) == g))
        .collect();
    let mut v = in_sight(w, &all, GROUP_SEEN, 0x6C0A, true);
    v.sort_unstable();
    v
}

/// A kid you already work: a live lead, your offer, or three stars.
pub fn matters(w: &World, id: u32) -> bool {
    leads::lead(w, id).is_some_and(|l| l.live())
        || super::place(w, id).is_some_and(|i| {
            let p = &w.people[i];
            p.stars >= 3 || matches!(readers::seat_staff(w), Some(Staff::Program(c)) if p.cal.offers.contains(&c))
        })
}

/// The night's letter from the man who runs your camp: how many came and
/// from where, and the walk-ups your coaches stopped for, each a lead with
/// his measured size and his laser forty.
fn letter(w: &mut World, prog: usize, d: Date, kids: &[usize], ours: usize, walked: usize, flags: &[Flag]) {
    if w.career.is_none() {
        return;
    }
    let staff = readers::personnel(w, prog);
    let Some(s) = staff.first() else { return };
    let (name, job, key) = (s.name.clone(), s.job, s.key ^ SALT);
    let ids: Vec<u32> = kids.iter().map(|&i| w.people[i].player.id).collect();
    let (states, furthest) = from_states(w, prog, ids.iter().copied());
    let n = kids.len();
    let mut open = format!(
        "{} {} came to camp today {}",
        count(n),
        if n == 1 { "kid" } else { "kids" },
        from_words(w, prog, &ids)
    );
    if states > 2
        && let Some(f) = furthest
    {
        open.push_str(&format!(", as far as {}", facts::state_name(&w.states[f].code)));
    }
    open.push('.');
    if ours > 0 && walked > 0 {
        open.push_str(&format!(
            " {} {} on our board or our leads; {} signed up on {} own.",
            count(ours),
            if ours == 1 { "was" } else { "were" },
            count(walked),
            if walked == 1 { "his" } else { "their" }
        ));
    } else if walked == 0 {
        open.push_str(" All of them were on our board or our leads.");
    } else {
        open.push_str(" All of them signed up on their own.");
    }
    open.push_str(" Every one is measured and timed.");
    let mut body = vec![open];
    let on_leads = leads::seat(w) == Some(prog);
    let mut found: Vec<u32> = Vec::new();
    for (k, f) in flags.iter().enumerate() {
        let i = f.i;
        let r = readers::reader(w, Staff::Program(prog), f.who, Group::of(w.people[i].player.position) as usize);
        let man = r.as_ref().map_or_else(|| name.clone(), |r| r.name.clone());
        let voice = Speaker { key: key ^ f.who as u64, tags: vec!["coach", "college"] };
        let note = f.read.projected.then(|| {
            projection::words(w, i, &f.read.why, f.read.raw, &voice, false, key ^ ((d.0 as u64) << 20) ^ k as u64)
        });
        let p = &w.people[i];
        let id = p.player.id;
        let b = crate::body::body_now(&p.player);
        let (h, lb) = (crate::body::height_text(b.height.round()), b.weight.round());
        let t = reach::forty(w, id).filter(|x| x.1).map(|x| x.0);
        let mut said = match t {
            Some(t) => format!("Measured {h}, {lb} lb, and ran a {t:.2} on the laser."),
            None => format!("Measured {h}, {lb} lb."),
        };
        said.push(' ');
        said.push_str(&offers_words(p));
        if let Some(t) = note {
            said.push(' ');
            said.push_str(&t);
        }
        said.push_str(&format!(" {}.", tips::CLAIMS[f.read.claim.min(2) as usize]));
        body.push(format!(
            "{link} ({pos}, {school}, {state}, {class}), {man}'s group: {said}",
            link = crate::world::folk::player_link(w, i),
            pos = p.player.position,
            school = w.school_name(p.hs),
            state = w.states[state_of(w, p)].code,
            class = leads::class_name(w, p.class_of),
        ));
        found.push(id);
        if on_leads {
            let lead = leads::Lead {
                kid: id,
                since: d,
                how: leads::How::Camp,
                from: None,
                tipper: Some(man),
                man: leads::man_for(w, prog, i),
                level: 0,
                said,
                height: Some(b.height as f32),
                forty: t,
                claim: Some(f.read.claim),
                projected: f.read.projected,
                news: Vec::new(),
                word: None,
                dropped: false,
                closed: None,
                again: None,
            };
            leads::add(w, lead);
        }
    }
    let subject = match found.len() {
        0 => {
            if walked > 0 {
                body.push("Our coaches worked every group. Nobody who walked up stood out at our level.".into());
            }
            format!("Camp: {} kids {}", count(n), from_words(w, prog, &ids))
        }
        1 => {
            if on_leads {
                body.push("He's on your leads.".into());
            }
            format!("Camp: {} kids, and one to look at", count(n))
        }
        k => {
            if on_leads {
                body.push("They're on your leads.".into());
            }
            format!("Camp: {} kids, and {k} to look at", count(n))
        }
    };
    let mut m = crate::world::storylines::credit::mail(
        w,
        &format!("nr9camp{}", d.0),
        Head::Email,
        name.clone(),
        crate::text::upper_first(job),
        subject,
    );
    m.body = body;
    m.sign = name;
    m.keys = 1 << 2;
    m.about = found.first().map(|&id| (0, id));
    m.count = n as u32;
    m.ids = found;
    m.minute = 18 * 60 + 30;
    crate::world::storylines::credit::send(w, m);
}

/// Who has offered him, in a few words.
fn offers_words(p: &Person) -> String {
    let n = p.cal.offers.len() + p.cal.early_offers.iter().filter(|o| !p.cal.offers.contains(&o.0)).count();
    match n {
        0 => "No offers.".into(),
        1 => "One offer.".into(),
        n => format!("{n} offers."),
    }
}
