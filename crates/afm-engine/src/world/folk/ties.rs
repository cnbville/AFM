//! Ties between people (people topic 2, the build 9 leftover): close
//! friends, mentors and family. Teammates and coaches come from history at
//! no cost; only close ties are stored, a few per player, as pairs of ids.
//!
//! Friends grow with time together, more in the same position room, the
//! same recruiting class or the same high school; leaders and loyal players
//! make more and deeper ties, a big ego or temper fewer. They fade by a
//! third a year apart. Mentors: a veteran at the same position with high
//! leadership and professionalism takes a young player under his wing, and
//! a bad veteran teaches bad habits the same way. Family: brothers in the
//! world, and coaches' sons on rosters.
//!
//! What ties do, on every roster they are drawn on (`week`): friends on the
//! roster lift a mood and losing one dips it;
//! a friend leaving through the portal pushes the lean; in free agency a
//! friend on a team pulls (`people::ties_q`). Sizes are Claude's picks
//! (proposed, not confirmed): up to 6 close friends, formed each fall camp.

use crate::same::Same;
use rayon::prelude::*;
use std::collections::HashMap;

use super::Team;
use super::talks::{self, Reason};
use crate::calendar::{Date, Weekday};
use crate::player::Trait;
use crate::world::{Stage, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    Friend,
    /// `a` mentors `b`.
    Mentor,
    /// Brothers or cousins.
    Family,
}

/// One close tie: two player ids, its kind, strength (0-100) and the year it
/// began.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tie {
    pub a: u32,
    pub b: u32,
    pub kind: Kind,
    pub strength: u8,
    pub since: i16,
    /// Both on the same roster at the last look.
    pub together: bool,
    /// The roster that was (`spot`; `NOWHERE` until the next look): who
    /// stayed on it and who left.
    #[serde(default = "nowhere", skip_serializing_if = "is_nowhere")]
    pub at: u16,
}

/// A roster in two bytes: a college, an NFL club or your high school.
fn spot(t: Team) -> u16 {
    match t {
        Team::College(k) => k as u16,
        Team::Nfl(k) => 0x4000 | k as u16,
        Team::High(k) => 0x8000 | k as u16,
        Team::Other(_) => NOWHERE,
    }
}

/// No roster yet: the next look places it.
pub const NOWHERE: u16 = u16::MAX;

fn nowhere() -> u16 {
    NOWHERE
}

fn is_nowhere(x: &u16) -> bool {
    *x == NOWHERE
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Ties {
    pub list: Vec<Tie>,
    /// The year the last fall's ties were drawn.
    pub drawn: i32,
    /// Close friends who left a roster lately: (who stayed, who left, the
    /// tie's strength, the day), kept four weeks (a talk's friend subject,
    /// `talks::friend_gone`), in order of who stayed.
    pub gone: Vec<(u32, u32, u8, Date)>,
    /// The last Monday every roster was looked at (`week`).
    pub looked: Option<Date>,
    /// (player id, tie) sorted, built on first use after a change (never
    /// saved): free agency asks about friends for every offer.
    #[serde(skip)]
    index: std::sync::OnceLock<Vec<(u32, u32)>>,
}

impl Ties {
    /// Every tie a player is part of.
    pub fn of_id(&self, id: u32) -> impl Iterator<Item = &Tie> {
        let ix = self.index.get_or_init(|| {
            let mut v = Vec::with_capacity(self.list.len() * 2);
            for (k, t) in self.list.iter().enumerate() {
                v.push((t.a, k as u32));
                v.push((t.b, k as u32));
            }
            v.sort_unstable();
            v
        });
        let lo = ix.partition_point(|x| x.0 < id);
        ix[lo..].iter().take_while(move |x| x.0 == id).map(move |x| &self.list[x.1 as usize])
    }

    /// The friends he lost lately (`gone`).
    pub fn lost(&self, id: u32) -> &[(u32, u32, u8, Date)] {
        let lo = self.gone.partition_point(|g| g.0 < id);
        &self.gone[lo..lo + self.gone[lo..].partition_point(|g| g.0 == id)]
    }

    fn changed(&mut self) {
        self.index = std::sync::OnceLock::new();
    }
}

/// Close friends of a player (ids), strongest first.
pub fn friends(w: &World, id: u32) -> Vec<u32> {
    let mut v: Vec<(u32, u8)> = w
        .folk
        .ties
        .of_id(id)
        .filter(|t| t.kind == Kind::Friend && t.strength >= 35)
        .map(|t| (if t.a == id { t.b } else { t.a }, t.strength))
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v.into_iter().map(|x| x.0).collect()
}

/// You ask one player to look out for another (a talk's Hand): their
/// friendship grows, or a new one starts.
pub(crate) fn bond(w: &mut World, a: u32, b: u32, by: u8) {
    let year = w.year as i16;
    let ties = &mut w.folk.ties;
    let same = |t: &Tie| t.kind == Kind::Friend && (t.a == a && t.b == b || t.a == b && t.b == a);
    if let Some(t) = ties.list.iter_mut().find(|t| same(t)) {
        t.strength = t.strength.saturating_add(by).min(100);
        t.together = true;
    } else {
        ties.list.push(Tie { a, b, kind: Kind::Friend, strength: 25 + by, since: year, together: true, at: NOWHERE });
        ties.changed();
    }
}

/// You asked `a` to mentor `b` and he agreed (live talks v3, lane N3):
/// `b`'s mentor from today, replacing any other on the roster. The yearly
/// mentor step (`mentor_year`) then moves `b` as any mentor's would.
pub(crate) fn mentor(w: &mut World, a: u32, b: u32, strength: u8) {
    let year = w.year as i16;
    let ties = &mut w.folk.ties;
    ties.list.retain(|t| !(t.kind == Kind::Mentor && t.b == b));
    ties.list.push(Tie {
        a,
        b,
        kind: Kind::Mentor,
        strength: strength.min(100),
        since: year,
        together: true,
        at: NOWHERE,
    });
    ties.changed();
}

/// A talk between two players went wrong (lane N3): their friendship
/// loses `by`, and goes under 15 it's dropped.
pub(crate) fn strain(w: &mut World, a: u32, b: u32, by: u8) {
    let ties = &mut w.folk.ties;
    let same = |t: &Tie| t.kind == Kind::Friend && (t.a == a && t.b == b || t.a == b && t.b == a);
    if let Some(t) = ties.list.iter_mut().find(|t| same(t)) {
        t.strength = t.strength.saturating_sub(by);
    }
    let before = ties.list.len();
    ties.list.retain(|t| !(same(t) && t.strength < 15));
    if ties.list.len() != before {
        ties.changed();
    }
}

/// The strength of the friendship or family tie between two players (0
/// none).
pub fn between(w: &World, a: u32, b: u32) -> u8 {
    w.folk
        .ties
        .of_id(a)
        .filter(|t| t.kind != Kind::Mentor && (t.a == b || t.b == b))
        .map(|t| t.strength)
        .max()
        .unwrap_or(0)
}

/// Every tie of a player, in words for his page: (other id, words).
pub fn of(w: &World, id: u32) -> Vec<(u32, String)> {
    w.folk
        .ties
        .of_id(id)
        .map(|t| {
            let other = if t.a == id { t.b } else { t.a };
            let close = if t.strength >= 70 {
                "very close"
            } else if t.strength >= 45 {
                "close"
            } else {
                "friendly"
            };
            let words = match t.kind {
                Kind::Friend => format!("{close} since {}", t.since),
                Kind::Mentor if t.a == id => format!("he mentors him (since {})", t.since),
                Kind::Mentor => format!("his mentor (since {})", t.since),
                Kind::Family => "family".to_string(),
            };
            (other, words)
        })
        .collect()
}

/// A player's mentor, when he has one on the roster.
pub fn mentor_of(w: &World, id: u32) -> Option<u32> {
    w.folk.ties.of_id(id).find(|t| t.kind == Kind::Mentor && t.b == id && t.together).map(|t| t.a)
}

/// The rosters ties are drawn on: every college program and NFL club, and
/// your high school.
fn rosters(w: &World) -> Vec<(Team, &[usize])> {
    let mut v: Vec<(Team, &[usize])> =
        w.programs.iter().enumerate().map(|(k, p)| (Team::College(k), p.roster.as_slice())).collect();
    v.extend(w.clubs.iter().enumerate().map(|(k, c)| (Team::Nfl(k), c.roster.as_slice())));
    if let Some(t @ Team::High(h)) = Team::seat(w) {
        v.push((t, w.high_schools[h].roster.as_slice()));
    }
    v
}

/// Each fall camp: friendships form and deepen inside each roster, mentors
/// pair up, family ties are found; ties apart fade.
fn draw(w: &mut World) {
    let year = w.year;
    let seed = w.folk.base as u64 ^ 0x7E5 ^ (year as u64) << 32;
    let mut idx: HashMap<(u32, u32), usize> = HashMap::new();
    for (k, t) in w.folk.ties.list.iter().enumerate() {
        idx.insert((t.a.min(t.b), t.a.max(t.b)), k);
    }
    let mut count: HashMap<u32, u8> = HashMap::new();
    for t in &w.folk.ties.list {
        if t.kind == Kind::Friend {
            *count.entry(t.a).or_default() += 1;
            *count.entry(t.b).or_default() += 1;
        }
    }
    let mut on_team: HashMap<u32, usize> = HashMap::new();
    let mut new: Vec<Tie> = Vec::new();
    let mut deepen: Vec<usize> = Vec::new();
    let all = rosters(w);
    // Your outings and leadership council since last camp (TR32, TR33):
    // friendships on your roster form a little more often (proposed, not
    // confirmed: up to a quarter more, or a sixth fewer when you cut them).
    let mine = Team::seat(w);
    let lift = (1.0 + w.training.bonds as f64).clamp(0.85, 1.25);
    for (r, &(team, roster)) in all.iter().enumerate() {
        let live: Vec<usize> =
            roster.iter().copied().filter(|&i| w.people.get(i).is_some_and(|p| p.stage != Stage::Done)).collect();
        for &i in &live {
            on_team.insert(w.people[i].player.id, r);
        }
        // Friendship: each player looks at a handful of teammates near him
        // (same room, same class, same high school).
        for &i in &live {
            let p = &w.people[i];
            let id = p.player.id;
            let t = &p.player.personality.traits;
            let social = (1.0 + 0.35 * t.z(Trait::Leadership) + 0.25 * t.z(Trait::Loyalty)
                - 0.25 * t.z(Trait::Ego)
                - 0.2 * t.z(Trait::Temper))
            .clamp(0.3, 1.8);
            let cap = (2.0 + 4.0 * (social - 0.3) / 1.5).round() as u8;
            if count.get(&id).copied().unwrap_or(0) >= cap.min(6) {
                continue;
            }
            for (k, &j) in live.iter().enumerate() {
                if j == i {
                    continue;
                }
                let q = &w.people[j];
                let jd = q.player.id;
                if jd < id {
                    continue;
                }
                let same_room = crate::world::coach::Group::of(p.player.position)
                    == crate::world::coach::Group::of(q.player.position);
                let same_class = p.class_of == q.class_of;
                let same_hs = p.hs == q.hs;
                let near =
                    same_room as u8 as f64 * 0.04 + same_class as u8 as f64 * 0.025 + same_hs as u8 as f64 * 0.35;
                if near == 0.0 {
                    continue;
                }
                let tq = &q.player.personality.traits;
                let social_q = (1.0 + 0.35 * tq.z(Trait::Leadership) + 0.25 * tq.z(Trait::Loyalty)
                    - 0.25 * tq.z(Trait::Ego))
                .clamp(0.3, 1.8);
                let chance = near * social * social_q * if Some(team) == mine { lift } else { 1.0 };
                let u = crate::world::season::key_uniform(seed ^ id as u64, k as u64 ^ (jd as u64) << 20);
                if u >= chance {
                    continue;
                }
                match idx.get(&(id.min(jd), id.max(jd))) {
                    Some(&e) => deepen.push(e),
                    None => {
                        // His own cap holds while he makes friends too (at a
                        // high school, where everyone shares the school, a
                        // sociable boy drew 25 or more in one camp).
                        if count.get(&jd).copied().unwrap_or(0) >= 6
                            || count.get(&id).copied().unwrap_or(0) >= cap.min(6)
                        {
                            continue;
                        }
                        new.push(Tie {
                            a: id,
                            b: jd,
                            kind: Kind::Friend,
                            strength: if same_hs { 55 } else { 38 },
                            since: year as i16,
                            together: true,
                            at: NOWHERE,
                        });
                        *count.entry(id).or_default() += 1;
                        *count.entry(jd).or_default() += 1;
                        idx.insert((id.min(jd), id.max(jd)), usize::MAX);
                    }
                }
            }
        }
        // Mentors: the best veteran mind at a position takes the youngest.
        // By position in a fixed order, so a world and its save draw alike.
        let mut by_pos: std::collections::BTreeMap<crate::positions::Position, Vec<usize>> = Default::default();
        for &i in &live {
            by_pos.entry(w.people[i].player.position).or_default().push(i);
        }
        for (_, group) in by_pos {
            let vet = group
                .iter()
                .copied()
                .filter(|&i| w.people[i].player.age >= if w.people[i].stage == Stage::Pro { 26 } else { 21 })
                .max_by(|&a, &b| {
                    let s = |i: usize| {
                        let t = &w.people[i].player.personality.traits;
                        t.get(Trait::Leadership) + 0.6 * t.get(Trait::Professionalism)
                    };
                    s(a).same_cmp(&s(b))
                });
            let young =
                group.iter().copied().filter(|&i| w.people[i].player.age <= 21).min_by_key(|&i| w.people[i].player.age);
            // A 21-year-old can be both the veteran and the youngest: no
            // man mentors himself.
            if let (Some(v), Some(y)) = (vet, young)
                && v != y
            {
                let lead = w.people[v].player.personality.traits.get(Trait::Leadership);
                let (a, b) = (w.people[v].player.id, w.people[y].player.id);
                let taught = |t: &Tie| t.kind == Kind::Mentor && t.b == b;
                if lead >= 13.0 && !w.folk.ties.of_id(b).any(taught) && !new.iter().any(taught) {
                    new.push(Tie {
                        a,
                        b,
                        kind: Kind::Mentor,
                        strength: 50,
                        since: year as i16,
                        together: true,
                        at: NOWHERE,
                    });
                }
            }
        }
        // Family: an older brother on the same roster.
        for &i in &live {
            let p = &w.people[i];
            if p.family.older_brother_at.is_none() || p.class_of < year {
                continue;
            }
            let last = crate::world::names::surname_of(&p.name);
            if let Some(&j) = live.iter().find(|&&j| {
                j != i
                    && w.people[j].hs == p.hs
                    && crate::world::names::surname_of(&w.people[j].name) == last
                    && w.people[j].class_of < p.class_of
            }) {
                let (a, b) = (w.people[j].player.id, p.player.id);
                if !w.folk.ties.of_id(b).any(|t| t.kind == Kind::Family && t.b == b) {
                    new.push(Tie {
                        a,
                        b,
                        kind: Kind::Family,
                        strength: 90,
                        since: year as i16,
                        together: true,
                        at: NOWHERE,
                    });
                }
            }
        }
    }
    for e in deepen {
        if let Some(t) = w.folk.ties.list.get_mut(e) {
            t.strength = (t.strength as u16 + 12).min(100) as u8;
        }
    }
    // Ties apart fade by a third a year; the gone are dropped.
    for t in w.folk.ties.list.iter_mut() {
        let a = on_team.get(&t.a);
        let together = a.is_some() && a == on_team.get(&t.b);
        t.together = together;
        // Next Monday's look (`week`) says which roster.
        t.at = NOWHERE;
        if !together && t.kind != Kind::Family {
            t.strength = (t.strength as f32 * 0.67) as u8;
        }
    }
    w.folk.ties.list.retain(|t| {
        t.strength >= 15 && (on_team.contains_key(&t.a) || on_team.contains_key(&t.b) || t.kind == Kind::Family)
    });
    w.folk.ties.list.extend(new);
    w.folk.ties.changed();
    w.folk.ties.drawn = year;
}

/// A mentor's year (topic 2): a good one raises his young player's
/// professionalism; a bad one teaches bad habits.
fn mentor_year(w: &mut World) {
    let pairs: Vec<(u32, u32)> =
        w.folk.ties.list.iter().filter(|t| t.kind == Kind::Mentor && t.together).map(|t| (t.a, t.b)).collect();
    if pairs.is_empty() {
        return;
    }
    let index: HashMap<u32, usize> = w.people.iter().enumerate().map(|(k, p)| (p.player.id, k)).collect();
    for (a, b) in pairs {
        let (Some(&i), Some(&j)) = (index.get(&a), index.get(&b)) else { continue };
        let pro = w.people[i].player.personality.traits.get(Trait::Professionalism);
        let d = if pro >= 14.0 {
            1.0
        } else if pro <= 7.0 {
            -1.0
        } else {
            0.0
        };
        if d != 0.0 {
            w.people[j].player.personality.traits.shift(Trait::Professionalism, d);
        }
    }
}

/// Monday's look at every roster ties are drawn on: a close friend gone
/// (cut, traded, transferred, graduated) dips the mood of the man who
/// stayed; close friends still there lift it once a month. Before people gap
/// 14 only your roster was looked at, so everywhere else a man lost his best
/// friend to a trade and never felt it.
fn week(w: &mut World, d: Date) {
    let mut on: HashMap<u32, u16> = HashMap::with_capacity(w.folk.ties.list.len());
    for (team, roster) in rosters(w) {
        let k = spot(team);
        let here = roster.iter().filter_map(|&i| w.people.get(i)).filter(|p| p.stage != Stage::Done);
        on.extend(here.map(|p| (p.player.id, k)));
    }
    let ties = &mut w.folk.ties;
    let mut gone: Vec<(u32, u32, u8, Date)> = Vec::new();
    let lift = d.weekday() == Weekday::Mon && d.day() <= 7;
    let mut near: HashMap<u32, u8> = HashMap::new();
    for t in ties.list.iter_mut() {
        if t.kind == Kind::Mentor {
            continue;
        }
        let (a, b) = (on.get(&t.a).copied(), on.get(&t.b).copied());
        if a.is_some() && a == b {
            t.together = true;
            t.at = a.unwrap_or(NOWHERE);
            if lift && t.kind == Kind::Friend && t.strength >= 45 {
                *near.entry(t.a).or_default() += 1;
                *near.entry(t.b).or_default() += 1;
            }
        } else if t.together {
            t.together = false;
            // The one still where they both were stayed. A tie no look has
            // placed yet: the one still on a roster.
            let stayed = |x: Option<u16>| if t.at == NOWHERE { x.is_some() } else { x == Some(t.at) };
            match (stayed(a), stayed(b)) {
                (true, false) => gone.push((t.a, t.b, t.strength, d)),
                (false, true) => gone.push((t.b, t.a, t.strength, d)),
                _ => {}
            }
        }
    }
    // The first look at a world nobody has watched (a file from before every
    // roster was) only brings the ties up to date: who left since last camp
    // is old news.
    if ties.looked.is_none_or(|x| x.days_to(d) > 14) {
        gone.clear();
    }
    ties.looked = Some(d);
    // Who left whom, for the talk about it: four weeks.
    ties.gone.retain(|g| g.3.days_to(d) <= 28);
    ties.gone.extend(&gone);
    ties.gone.sort_unstable();
    let yours = Team::seat(w).map(spot);
    let mut feel = |id: u32, why: Reason, by: f32| {
        // Your men keep it as a reason you can see.
        if yours.is_some() && on.get(&id).copied() == yours {
            talks::mood_event(w, id, why, by);
        } else if let Some(i) = super::person(w, id) {
            let p = &mut w.people[i];
            p.mood = (p.mood + by).clamp(-1.0, 1.0);
        }
    };
    gone.sort_unstable();
    for &(id, _, s, _) in &gone {
        feel(id, Reason::FriendLeft, -0.12 * s as f32 / 70.0);
    }
    let mut near: Vec<(u32, u8)> = near.into_iter().filter(|x| x.1 >= 2).collect();
    near.sort_unstable();
    for (id, n) in near {
        feel(id, Reason::FriendsHere, 0.015 * n.min(4) as f32);
    }
}

/// A friend's portal entry pushes the lean of his close friends still on
/// the roster (topic 2), by the tie and his loyalty.
fn portal_pull(w: &mut World, d: Date) {
    let entered: Vec<u32> = w
        .people
        .par_iter()
        .filter(|p| p.cal.portal.as_ref().is_some_and(|e| e.entered == d.add(-1)))
        .map(|p| p.player.id)
        .collect();
    if entered.is_empty() {
        return;
    }
    let pushes: Vec<(u32, f64)> = w
        .folk
        .ties
        .list
        .iter()
        .filter(|t| t.kind == Kind::Friend && t.together && t.strength >= 45)
        .filter_map(|t| {
            if entered.contains(&t.a) {
                Some((t.b, t.strength as f64))
            } else if entered.contains(&t.b) {
                Some((t.a, t.strength as f64))
            } else {
                None
            }
        })
        .collect();
    for (id, s) in pushes {
        let Some(i) = super::person(w, id) else { continue };
        let p = &mut w.people[i];
        if p.stage != Stage::College || p.cal.lean <= 0.0 {
            continue;
        }
        // A starter weighs what he has here against following a friend
        // (Cain 2026-11-03: a WR1 at a D1 school doesn't throw that away);
        // a backup has less to lose.
        let role = match p.last_role {
            Some(crate::player::PlayingTime::Starter) => 0.4,
            Some(crate::player::PlayingTime::Rotation) => 0.7,
            _ => 1.0,
        };
        let f = 1.0 + 0.25 * role * s / 100.0 * (1.0 + 0.04 * (p.player.personality.traits.get(Trait::Loyalty) - 10.0));
        p.cal.lean *= f;
        p.cal.lean_events.push((d, "a close friend entered the portal", f));
    }
}

/// How many close friends a player has on an NFL club's roster (free
/// agency's pull, `people::ties_q`).
pub fn friends_on(w: &World, id: u32, t: usize) -> usize {
    let fr = friends(w, id);
    if fr.is_empty() {
        return 0;
    }
    let Some(club) = w.clubs.get(t) else { return 0 };
    fr.iter().filter(|&&f| super::person(w, f).is_some_and(|j| club.roster.contains(&j))).count()
}

pub(crate) fn day(w: &mut World, d: Date) {
    // Yesterday's portal entries pull on their friends before the look
    // below counts them gone.
    if d >= w.dates.portal_open.add(-40) && d <= w.dates.portal_close.add(130) {
        portal_pull(w, d);
    }
    let camp = d == w.dates.fall_camp && w.folk.ties.drawn < w.year;
    // Camp draws the ties again: who left since Monday counts first.
    if d.weekday() == Weekday::Mon || camp {
        crate::world::clock::timed("ties week", || week(w, d));
    }
    if camp {
        draw(w);
        w.training.bonds = 0.0;
        mentor_year(w);
    }
}
