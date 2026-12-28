//! Your players from away (national recruiting lane NR5,
//! `docs/design/national-recruiting.md`): an out-of-state player tells your
//! staff about the kids back home, his old school's, his old 7v7 team's and
//! his little brother, the way real staffs hear about a kid nobody has seen.
//!
//! - **When:** the days your players are back on campus from home, the
//!   spring semester's first day (back from the holiday break) and summer
//!   workouts' first day (back from the May break).
//! - **Who:** each player on your roster whose high school is in another
//!   state, not in the portal. He speaks up by his best bond with your staff
//!   (coach-bonds.md, section 7: at "Trusts you" he tells you things) and
//!   how he's doing with you: an unhappy man brings nobody.
//! - **Whom:** one kid a time, the one he believes in most: his brother or
//!   cousin first (a family tie, or a recruit at his old school whose older
//!   brother plays for you), then a kid at his old school, then a kid from
//!   the 7v7 team he ran with (one or two classes behind him). Only a kid a
//!   lead on would stay open (no commitment, no fourth star, no offer from
//!   you) and not on your leads already.
//! - **His word:** his eye and how straight he talks are the ones he keeps
//!   as a former player (`former::eye_straight`); he reads each kid's film
//!   and his ceiling as every teller does (lane DL1, `leads::claim`), names
//!   the projection in his own voice, leans toward his people by his agenda
//!   and less the closer he is to your staff. His standing with you is his
//!   bond (`standing::derived`), so the lead says how far to trust him, and
//!   his record settles like any teller's.
//!
//! The sizes are the build's picks (proposed, not confirmed).

use crate::same::Same;
use std::collections::HashMap;

use super::leads::{self, How, Lead, Said};
use super::people::{self, Holder, Who};
use super::standing;
use crate::body::{body_now, height_text};
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::folk::bonds::{self, Step};
use crate::world::folk::voice::{Facts, Pen, Speaker};
use crate::world::former::Life;
use crate::world::{Stage, World};

/// The line bank's parts (`data/lines/ground.txt`): how he opens on a kid,
/// by where the kid comes from.
pub const PARTS: &[&str] =
    &["ground.player.school", "ground.player.seven", "ground.player.brother", "ground.player.cousin"];

/// The chance he brings a name when he's back, by his best bond's step with
/// your staff (Just met, Knows you, Trusts you, In his corner, the top),
/// before his mood (build's picks, proposed, not confirmed).
pub const SPEAKS: [f64; 5] = [0.10, 0.30, 0.60, 0.80, 0.90];

/// A 7v7 teammate ran with him one or two classes behind (teams run 16U to
/// 18U).
pub const SEVEN_CLASSES: i32 = 2;

/// His claim in his own words: "for us", never "for you".
const CLAIMS: [&str; 3] = ["He's worth a look", "He can play here", "He's a sure thing"];

/// Where a kid comes from in his word, in the order he names them: his
/// family first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// His brother, at his old school.
    Brother,
    /// His cousin, at another school.
    Cousin,
    /// A kid at his old school.
    School,
    /// A kid from the 7v7 team he ran with.
    Seven,
}

impl Source {
    fn part(self) -> &'static str {
        match self {
            Source::Brother => "ground.player.brother",
            Source::Cousin => "ground.player.cousin",
            Source::School => "ground.player.school",
            Source::Seven => "ground.player.seven",
        }
    }

    fn fallback(self) -> &'static str {
        match self {
            Source::Brother => "You need to see my little brother.",
            Source::Cousin => "You need to see my cousin.",
            Source::School => "There's a kid at my old school you need to see.",
            Source::Seven => "A kid I ran 7v7 with back home, Coach.",
        }
    }

    fn family(self) -> bool {
        matches!(self, Source::Brother | Source::Cousin)
    }
}

/// His standing with one of your men, 0-100: his bond, in Ground's levels
/// by its step (Just met a Stranger, Knows you Known, Trusts you Trusted,
/// In his corner and the top Home) and, inside the level, by how close he
/// is.
pub fn points(w: &World, id: u32, coach: u32) -> f32 {
    let Some(b) = bonds::bond(w, id, coach as usize) else { return 0.0 };
    let c = b.close.clamp(0.0, 1.0);
    match Step::of(b) {
        Step::JustMet => (100.0 * c).min(24.9),
        Step::KnowsYou => (25.0 + 125.0 * (c - 0.15)).clamp(25.0, 49.9),
        Step::TrustsYou => (50.0 + 125.0 * (c - 0.35)).clamp(50.0, 74.9),
        Step::InHisCorner => (75.0 + 50.0 * (c - 0.55)).clamp(75.0, 95.0),
        Step::Family => 100.0,
    }
}

/// His best bond with your staff's men: its step and the man.
pub fn best_bond(w: &World, prog: usize, id: u32) -> Option<(Step, u32)> {
    standing::holders(w, prog)
        .into_iter()
        .filter_map(|h| match h {
            Holder::Coach(c) => bonds::bond(w, id, c as usize).map(|b| (Step::of(b), b.close, c)),
            Holder::Program(_) => None,
        })
        .max_by(|a, b| a.0.cmp(&b.0).then(a.1.same_cmp(&b.1)).then(b.2.cmp(&a.2)))
        .map(|x| (x.0, x.2))
}

/// How he's doing with you, in words: his mood first, then his role.
pub fn doing_words(w: &World, i: usize) -> &'static str {
    let p = &w.people[i];
    if p.mood <= -0.4 {
        return "unhappy with how it's going";
    }
    if p.mood <= -0.15 {
        return "frustrated lately";
    }
    match p.last_role {
        Some(PlayingTime::Starter) => "starting for you",
        Some(PlayingTime::Rotation) => "in the rotation",
        Some(PlayingTime::Backup) => "a backup",
        Some(PlayingTime::Redshirt) => "redshirting",
        _ => "new on campus",
    }
}

/// The why on his lead (`standing::why`): his bond with the man he's
/// closest to and how he's doing with you.
pub fn why_words(w: &World, id: u32, c: u32) -> String {
    let Some(i) = crate::world::folk::person(w, id) else { return String::new() };
    let you = w.career.as_ref().map(|x| x.coach as u32) == Some(c);
    let name =
        if you { "you".to_string() } else { w.coaches.get(c as usize).map_or("a coach".into(), |x| x.name.clone()) };
    let is = if you { "you're" } else { "" };
    let bond = match bonds::bond(w, id, c as usize).map_or(Step::JustMet, Step::of) {
        Step::JustMet => format!("he barely knows {name}"),
        Step::KnowsYou => format!("he knows {name}"),
        Step::TrustsYou => format!("he trusts {name}"),
        Step::InHisCorner if you => format!("{is} in his corner"),
        Step::InHisCorner => format!("{name} is in his corner"),
        Step::Family => {
            let top = bonds::kind(w, i, c as usize).top().to_lowercase();
            if you { format!("{is} {top} to him") } else { format!("{name} is {top} to him") }
        }
    };
    format!("{bond}, {}", doing_words(w, i))
}

/// The 7v7 team a skill player ran with in high school: its director, the
/// same man `people::seven_of` gives a kid in his state today.
pub fn seven_man(w: &World, i: usize) -> Option<u32> {
    let p = w.people.get(i)?;
    if p.stars < 2 || !skill(p.player.position) {
        return None;
    }
    let st = w.high_schools.get(p.hs)?.state;
    people::pick_in(w, &people::former_pool(w, st, Life::Camp), Life::Camp, p.player.id)
}

fn skill(pos: Position) -> bool {
    use Position as P;
    matches!(pos, P::QB | P::RB | P::WR | P::TE | P::LB | P::CB | P::S)
}

/// Whether your player is from away: his high school is in another state
/// than your campus.
pub fn from_away(w: &World, prog: usize, i: usize) -> bool {
    let p = &w.people[i];
    w.high_schools.get(p.hs).is_some_and(|s| s.state != w.programs[prog].state)
}

/// The kid's older brother on your roster: a recruit whose older brother
/// plays for you (`Family::older_brother_at`) has him among your players
/// from his high school, the one with his surname first, else the nearest
/// class ahead of him.
fn brother_of(w: &World, prog: usize, kid: usize, roster: &[usize]) -> Option<usize> {
    let k = &w.people[kid];
    if k.family.older_brother_at != Some(prog) {
        return None;
    }
    let last = crate::world::names::surname_of(&k.name);
    roster.iter().copied().filter(|&j| w.people[j].hs == k.hs && w.people[j].class_of < k.class_of).max_by_key(|&j| {
        let q = &w.people[j];
        (crate::world::names::surname_of(&q.name) == last, q.class_of, std::cmp::Reverse(q.player.id))
    })
}

/// The kids he could name, each with where he comes from.
fn kids_of(
    w: &World,
    prog: usize,
    i: usize,
    roster: &[usize],
    by_state: &mut HashMap<usize, Vec<usize>>,
) -> Vec<(usize, Source)> {
    let season = w.dates.season;
    let p = &w.people[i];
    let id = p.player.id;
    let mut v: Vec<(usize, Source)> = Vec::new();
    // His family: a tie the world keeps, and a recruit whose older brother
    // is him.
    for t in w.folk.ties.of_id(id) {
        if t.kind != crate::world::folk::ties::Kind::Family {
            continue;
        }
        let other = if t.a == id { t.b } else { t.a };
        if let Some(j) = crate::world::folk::person(w, other)
            && super::news::recruit(&w.people[j], season)
        {
            v.push((j, if w.people[j].hs == p.hs { Source::Brother } else { Source::Cousin }));
        }
    }
    let school = w.ground.classes.kids.get(&p.hs).cloned().unwrap_or_default();
    for &j in &school {
        if brother_of(w, prog, j, roster) == Some(i) {
            v.push((j, Source::Brother));
        } else {
            v.push((j, Source::School));
        }
    }
    // His old 7v7 team's kids still in high school.
    if let Some(man) = seven_man(w, i)
        && let Some(st) = w.high_schools.get(p.hs).map(|s| s.state)
    {
        let kids = by_state.entry(st).or_insert_with(|| {
            let mut k: Vec<usize> = w
                .ground
                .classes
                .kids
                .iter()
                .filter(|(h, _)| w.high_schools.get(**h).is_some_and(|s| s.state == st))
                .flat_map(|(_, v)| v.iter().copied())
                .collect();
            k.sort_unstable();
            k
        });
        let pool = people::former_pool(w, st, Life::Camp);
        for &j in kids.iter() {
            let q = &w.people[j];
            if q.hs != p.hs
                && q.stars >= 2
                && skill(q.player.position)
                && q.class_of > p.class_of
                && q.class_of <= p.class_of + SEVEN_CLASSES
                && people::pick_in(w, &pool, Life::Camp, q.player.id) == Some(man)
            {
                v.push((j, Source::Seven));
            }
        }
    }
    v.sort_by_key(|x| (x.0, x.1));
    v.dedup_by_key(|x| x.0);
    v
}

/// The day your players are back from home (`leads::day`): each player from
/// away who speaks up names one kid, a lead from him, and your staff's memo
/// lists them.
pub(crate) fn day(w: &mut World, prog: usize, d: Date) {
    let back = if d == w.dates.spring_semester {
        "back from break"
    } else if d == w.dates.summer_workouts.0 {
        "back for summer workouts"
    } else {
        return;
    };
    // The day's class tables a claim is placed in, and each school's kids.
    leads::classes(w);
    let roster: Vec<usize> = w.programs[prog]
        .roster
        .iter()
        .copied()
        .filter(|&i| {
            w.people
                .get(i)
                .is_some_and(|p| p.stage == Stage::College && p.college == Some(prog) && p.cal.portal.is_none())
        })
        .collect();
    let mut by_state: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut named: Vec<(usize, usize, String)> = Vec::new();
    for &i in &roster {
        if !from_away(w, prog, i) {
            continue;
        }
        let id = w.people[i].player.id;
        let Some((step, _)) = best_bond(w, prog, id) else { continue };
        let mood = (1.0 + w.people[i].mood as f64).clamp(0.0, 1.0);
        let chance = SPEAKS[step as usize] * mood;
        if super::unit(w.options.seed, &[0x9A5F, id as u64, d.0 as u64]) >= chance {
            continue;
        }
        let who = Who::Player(id);
        let salt = super::key(&[0x9A5E, id as u64, d.0 as u64]);
        let mut best: Option<(usize, Source, Said)> = None;
        for (j, from) in kids_of(w, prog, i, &roster, &mut by_state) {
            let kid = w.people[j].player.id;
            if leads::lead(w, kid).is_some_and(|l| l.live()) || leads::end_of(w, prog, &w.people[j], d).is_some() {
                continue;
            }
            if named.iter().any(|x| x.1 == j) {
                continue;
            }
            let Some(s) = leads::claim(w, prog, who, j, salt) else { continue };
            let better = best.as_ref().is_none_or(|b| {
                let key =
                    |f: Source, s: &Said, k: usize| (f.family(), s.claim, std::cmp::Reverse(f), std::cmp::Reverse(k));
                key(from, &s, kid as usize) > key(b.1, &b.2, w.people[b.0].player.id as usize)
            });
            if better {
                best = Some((j, from, s));
            }
        }
        let Some((j, from, s)) = best else { continue };
        let said = tell(w, prog, i, j, from, &s, d);
        named.push((i, j, said));
    }
    if named.is_empty() {
        return;
    }
    // While Ground is locked they tell your staff (lane SS3).
    if super::staff_only(w, d) {
        for (i, j, _) in &named {
            let (p, kid) = (&w.people[*i], w.people[*j].player.id);
            let spot = crate::world::folk::claims::words::spot(p.player.position);
            let what = format!("{}, our {spot}, is {back} with a name from home:", p.name);
            standing::took(w, prog, d, what, None, &[kid], "");
        }
        return;
    }
    let mut body = vec![if named.len() == 1 {
        format!("Coach, {} is {back} with a name from home.", w.people[named[0].0].name)
    } else {
        format!("Coach, the guys are {back}, and {} of them brought names from home.", named.len())
    }];
    for (i, _, said) in &named {
        let p = &w.people[*i];
        let home = w.high_schools.get(p.hs).map_or_else(String::new, |s| {
            let st = crate::world::folk::facts::state_name(w.states.get(s.state).map_or("", |x| x.code.as_str()));
            format!(", from {} in {st}", w.school_name(p.hs))
        });
        body.push(format!("{} ({}{home}): {said}", p.name, crate::world::folk::claims::words::spot(p.player.position)));
    }
    body.push("They're on your leads, with who told us and how much he's put on them.".into());
    let subject = if named.len() == 1 {
        format!("{} has a name from home", w.people[named[0].0].name)
    } else {
        format!("Names from home: {} of your players", named.len())
    };
    let first = Who::Player(w.people[named[0].0].player.id);
    let ids: Vec<u32> = named.iter().map(|x| w.people[x.1].player.id).collect();
    standing::post_memo_about(w, first, d, subject, body, ids);
}

/// His word on the kid, a lead from him: the opener in his voice, the
/// kid's size and speed as he gives them, why he'll be more (a
/// projection), and his claim. The words, for the memo.
fn tell(w: &mut World, prog: usize, i: usize, j: usize, from: Source, s: &Said, d: Date) -> String {
    let id = w.people[i].player.id;
    let salt = super::key(&[0x9A5E, id as u64, d.0 as u64]);
    let who = Who::Player(id);
    let kid = w.people[j].player.id;
    let (h, f, clock) = leads::numbers(w, prog, who, j, salt);
    let speaker = Speaker::player(w, i);
    let facts = Facts::new()
        .with("old_school", w.school_name(w.people[i].hs).to_string())
        .with("school", w.school_name(w.people[j].hs).to_string());
    let mut pen = Pen::take(w, salt ^ 0x0BE1);
    let open = pen.part(from.part(), &speaker, &facts).unwrap_or_else(|| from.fallback().to_string());
    pen.put(w);
    let why = if s.projected {
        let seed = salt ^ ((kid as u64) << 24);
        format!("{} ", super::projection::words(w, j, &s.why, s.raw, &speaker, false, seed))
    } else {
        String::new()
    };
    let p = &w.people[j];
    let spot = crate::world::folk::claims::words::spot(p.player.position);
    let weight = body_now(&p.player).weight.round();
    let fast = if p.player.position.is_specialist() { String::new() } else { format!(", {}", leads::runs(f, clock)) };
    let said = format!(
        "\"{open} {}, a {} {spot}: {}, {weight}{fast}. {why}{}.\"",
        p.name,
        leads::class_word(w, p.class_of),
        height_text((h as f64 * 2.0).round() / 2.0),
        CLAIMS[s.claim as usize]
    );
    // The man he told: the coach he's closest to, else (you heard it
    // yourself) the area man who works the kid's state.
    let you = w.career.as_ref().map(|x| x.coach as u32);
    let man = match standing::staff(w, prog, who).1 {
        Holder::Coach(c) if Some(c) != you => Some(c),
        _ => None,
    }
    .or_else(|| leads::man_for(w, prog, j));
    let level = standing::level(w, prog, who) as u8;
    leads::add(
        w,
        Lead {
            kid,
            since: d,
            how: How::Player,
            from: Some(who),
            tipper: None,
            man,
            level,
            said: said.clone(),
            height: Some(h),
            forty: Some(f),
            clock: Some(clock),
            claim: Some(s.claim),
            projected: s.projected,
            news: Vec::new(),
            word: None,
            dropped: false,
            closed: None,
            again: None,
        },
    );
    said
}
