//! Your family in the program (coach life lane CL6; the design is
//! `docs/design/coach-life.md`, item 6 and answer 4, Cain's "agree on all"
//! of 2026-12-05).
//!
//! - **The official visit's dinner**: a recruit's official visit to the
//!   program you run ends with dinner at your house, and your partner's
//!   evening with his family counts on the visit, by her makeup and how
//!   home is going (`dinners`, `dinner_share`, read by the recruit's appeal).
//! - **Thanksgiving**: the players who can't get home eat at your house, at
//!   your staff's homes or at the facility; your choice on the Monday
//!   (`table_scene`), the dinner on the night (`table_night`).
//! - **The spouses' circle**: your staff's families take your partner in. A
//!   new family settles sooner after a move, she makes a friend there, and
//!   she hears what a player hasn't told you (`week`). At an NFL club it is
//!   the wives' association, with its holiday drive.
//! - **Your son on the roster**: a son who lives with you starts ninth grade
//!   at the high school in your town whatever your seat (`legacy::hs`,
//!   `son_arrives`), moves with you, leans to your program when he is
//!   recruited, and the room and the stands watch whether he earned his
//!   place (`bonds::favoritism`, `son_favored`).
//!
//! Nothing here reads or moves your coach's ratings. AI coaches keep their
//! drawn families and none of this (answer 5). Every size is Claude's,
//! proposed, not confirmed.

use super::bonds::{self, What};
use super::scene::{self, Kind, Scene};
use super::talks::{self, Reason};
use super::your_people::{self as yp, Saw};
use super::{Team, player_link};
use crate::calendar::{Date, Loudness, Weekday};
use crate::world::World;
use crate::world::background::Decider;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::life::Event;

/// The scene family: `Scene.a` of a family scene that is this lane's.
pub const TABLE: u64 = 0x4EA1_7600;

/// The dinner's share of the official weekend at most, either way: half of
/// `recruiting::OFFICIAL_PULL` (Claude's, proposed, not confirmed). The
/// built weekend already holds an ordinary dinner, so an ordinary evening
/// adds nothing.
pub const DINNER_MAX: f32 = 0.5;
/// Her warmth's part of it (makeup 3 to 17 across -1 to 1).
pub const DINNER_WARMTH: f32 = 0.3;
/// How home is going's part (`you::home_pull`).
pub const DINNER_HOME: f32 = 0.2;
/// The dinners kept: a recruiting cycle and a bit.
const DINNER_DAYS: i32 = 450;

/// A player this far from home or more can't get there and back between
/// Wednesday's practice and the rivalry game (about three hours' drive).
pub const GO_HOME_MILES: f64 = 150.0;
/// An NFL player this young or younger is the one with no family in town.
pub const NFL_YOUNG: u32 = 23;
/// A seat at your table: the bond's moment (by her warmth with a partner,
/// 0.8 alone), his mood, and a homesick man's.
pub const TABLE_BOND: f32 = 0.015;
pub const TABLE_MOOD: f32 = 0.03;
pub const TABLE_HOMESICK: f32 = 0.08;
/// A position coach's table: a little less from you, the same from him.
const STAFF_MOOD: f32 = 0.02;
const STAFF_HOMESICK: f32 = 0.05;

/// After a move, the circle's weeks of settling and each one's lift to the
/// household's mood at full welcome (a move costs 0.2; years bring 0.06).
pub const SETTLE_WEEKS: i32 = 26;
pub const SETTLE_WEEK: f32 = 0.003;
/// A friend in the circle: not before six weeks, then this a week at full
/// welcome (three times in the NFL holiday drive's week).
const FRIEND_AFTER: i32 = 42;
pub const FRIEND_WEEK: f64 = 0.12;
/// The circle hears a player's trouble he hasn't told you: this a week at
/// full welcome, for trouble of the last 30 days, two a week at most.
pub const HEAR_WEEK: f64 = 0.35;
const HEAR_DAYS: i32 = 30;
/// The staff families that make a full circle.
const FULL_CIRCLE: usize = 8;

/// The town's support lost for each point your son is rated below the
/// teammate he starts over (from 3 points, at most 6): "daddy ball".
pub const DADDY_BALL: f32 = 2.0;
/// Your son's lean to the program you coach at when he is recruited: two
/// of a school's feel's spreads (`recruiting::FEEL_SD`, 0.07).
pub const SON_LEAN: f64 = 0.15;

// Scene codes.
const HOUSE: u32 = 975;
const STAFF: u32 = 976;
const MEAL: u32 = 977;

/// The official visit's dinner, kept for his decision.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Dinner {
    pub kid: u32,
    pub program: u32,
    pub day: Date,
    /// The dinner's share of the official weekend, -0.5 to 0.5.
    pub share: f32,
}

/// The spouses' circle where you live now.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Circle {
    /// Since the family came (or since this lane, settled already).
    pub since: Date,
    pub state: usize,
    pub town: String,
    /// She has a friend in it.
    pub friend: bool,
}

/// Your family's part in the program (`People::program`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct InProgram {
    /// Official visit dinners at your house, by the recruit's id.
    pub dinners: Vec<Dinner>,
    /// Thanksgiving: the year and where the players eat (0 your house, 1
    /// the staff's homes, 2 the team meal).
    pub table: Option<(i32, u8)>,
    pub circle: Option<Circle>,
}

fn store(w: &World) -> Option<&InProgram> {
    yp::people(w).map(|p| &p.program)
}

fn store_mut(w: &mut World) -> Option<&mut InProgram> {
    w.career.as_mut().filter(|c| c.people.drawn).map(|c| &mut c.people.program)
}

fn roll(w: &World, salt: u64, d: Date, k: u64) -> f64 {
    let seed = w.career.as_ref().map_or(0, |c| c.seed as u64);
    crate::world::season::key_uniform(seed ^ 0xC16F_0000 ^ salt, (d.0 as u64) << 24 ^ k)
}

fn post(w: &mut World, d: Date, loud: Loudness, text: &str) {
    super::post_mine(w, d, loud, false, "life: family", text);
}

fn log(w: &mut World, d: Date, text: String) {
    if let Some(c) = w.career.as_mut() {
        c.family.log.push((d, text));
    }
}

/// Your partner, when she lives with you: your spouse, or a partner you
/// moved in with (lane CL4).
pub fn at_home(w: &World) -> Option<&yp::Partner> {
    yp::partner(w).filter(|p| p.married.is_some() || p.lives_in.is_some())
}

/// Her warmth, -1 to 1 (the people engine's 1-20 around 10).
fn warm(p: &yp::Partner) -> f32 {
    ((p.makeup.warmth as f32 - 10.0) / 7.0).clamp(-1.0, 1.0)
}

/// How home is going as the week began, -1 to 1 (`you::home_pull`).
fn pull(w: &World) -> f32 {
    super::you::readings(w).map_or(0.0, |(_, _, home)| super::you::home_pull(home, false))
}

/// The coach you are.
fn me(w: &World) -> Option<usize> {
    w.career.as_ref().map(|c| c.coach)
}

// ---------------------------------------------------------------------------
// The official visit's dinner (answer 4).

/// How much his family's evening counts on his decision: all of it when a
/// parent or a grandparent decides, half when he decides himself, less
/// when it is his trainer's call.
pub fn family_say(d: Decider) -> f32 {
    match d {
        Decider::Parent | Decider::Grandparent => 1.0,
        Decider::Himself => 0.5,
        Decider::Handler => 0.4,
    }
}

/// The dinner's share for a family: her warmth and home, by how much his
/// family decides. Nobody at home with you: an assistant's wife hosts the
/// ordinary evening the weekend already holds (0).
pub fn share(warmth: f32, home_pull: f32, say: f32) -> f32 {
    (say * (DINNER_WARMTH * warmth + DINNER_HOME * home_pull)).clamp(-DINNER_MAX, DINNER_MAX)
}

/// The official visits to the program you run that came today (`kids`,
/// person indices): dinner at your house the weekend's night, kept for his
/// decision, and one line in your inbox. On your doctor's orders, your
/// staff hosts them.
pub(crate) fn dinners(w: &mut World, d: Date, j: usize, kids: &[usize]) {
    if kids.is_empty() || super::you::out_now(w).is_some() || yp::people(w).is_none() {
        return;
    }
    let Some(her) = at_home(w) else { return };
    let (name, warmth, she) = (her.first.clone(), warm(her), her.she);
    let home = pull(w);
    let mut said = Vec::new();
    let mut kept = Vec::new();
    for &i in kids {
        let p = &w.people[i];
        let s = share(warmth, home, family_say(p.family.decider));
        kept.push(Dinner { kid: p.player.id, program: j as u32, day: d, share: s });
        let fam = p.name.split_whitespace().last().unwrap_or("his").to_string();
        let who = crate::text::lower(super::dialogue::decider_words(w, i));
        let how = if s >= 0.15 {
            format!("{who} stayed late, and they're still talking about it")
        } else if s >= 0.03 {
            "a warm evening".into()
        } else if s > -0.03 {
            "a pleasant evening".into()
        } else if home < 0.0 {
            format!("a stiff evening: things at home are hard, and it showed on {}", yp::her_him(she))
        } else {
            format!("a stiff evening: {name} kept to the kitchen")
        };
        said.push(format!("the {fam} family ({}): {how}", player_link(w, i)));
    }
    if let Some(st) = store_mut(w) {
        for x in kept {
            st.dinners.retain(|y| !(y.kid == x.kid && y.program == x.program));
            let at = st.dinners.partition_point(|y| y.kid < x.kid);
            st.dinners.insert(at, x);
        }
    }
    let text = format!("Official visit dinner at your house. {name} hosted {}.", said.join("; "));
    post(w, d, Loudness::Small, &text);
}

/// The dinner's share of his official weekend at program `j` (0 when there
/// was none at your house). Read by the recruit's appeal.
pub fn dinner_share(w: &World, kid: u32, j: usize) -> f64 {
    let Some(c) = w.career.as_ref() else { return 0.0 };
    let v = &c.people.program.dinners;
    if v.is_empty() {
        return 0.0;
    }
    let lo = v.partition_point(|x| x.kid < kid);
    v[lo..].iter().take_while(|x| x.kid == kid).find(|x| x.program == j as u32).map_or(0.0, |x| x.share as f64)
}

// ---------------------------------------------------------------------------
// Thanksgiving.

/// Whose table it is for you: your seat's team, at a college or an NFL
/// club, unless you play on Thanksgiving (the team eats together after the
/// game).
fn table_team(w: &World, d: Date) -> Option<Team> {
    let t = Team::seat(w)?;
    if !matches!(t, Team::College(_) | Team::Nfl(_)) {
        return None;
    }
    let day = w.dates.thanksgiving;
    if crate::world::plans::upcoming(w).iter().any(|g| g.date == day) && d <= day {
        return None;
    }
    Some(t)
}

/// The players who can't get home for Thanksgiving, for your role: the
/// whole team for a head coach, a coordinator's side, a position coach's
/// room. At a college those more than `GO_HOME_MILES` from home; at an
/// NFL club the young men (`NFL_YOUNG` and under), whose families are
/// somewhere else.
pub fn guests(w: &World, t: Team) -> Vec<usize> {
    let Some(role) = me(w).and_then(|c| w.coaches[c].job).map(|j| j.role) else { return Vec::new() };
    let mine = |g: Group| match role {
        Role::HeadCoach => true,
        Role::OffensiveCoordinator => g.offense(),
        Role::DefensiveCoordinator => !g.offense(),
        Role::PositionCoach(x) => x == g,
    };
    t.roster(w)
        .into_iter()
        .filter(|&i| {
            let p = &w.people[i];
            if !mine(Group::of(p.player.position)) {
                return false;
            }
            match t {
                Team::College(j) => {
                    p.stage == crate::world::Stage::College
                        && crate::world::recruiting::home_miles(&w.high_schools, p, &w.programs[j]) > GO_HOME_MILES
                }
                _ => p.player.age <= NFL_YOUNG,
            }
        })
        .collect()
}

/// Homesick: a homesick spell this year, or far from home with a family
/// that wanted him close.
fn homesick(w: &World, i: usize) -> bool {
    let id = w.people[i].player.id;
    let today = w.today;
    w.folk.life.events.iter().any(|e| e.id == id && e.event == Event::Homesick && e.date.days_to(today) < 150)
}

/// The Monday of Thanksgiving week: where the players who can't get home
/// eat (a scene; left, the staff take them home with them).
fn table_scene(w: &mut World, d: Date) {
    let Some(t) = table_team(w, d) else { return };
    if super::you::out_now(w).is_some() {
        return;
    }
    let n = guests(w, t).len();
    if n == 0 {
        return;
    }
    let mut s = Scene::new(Kind::Family, d, format!("Thanksgiving: {n} players can't get home"));
    s.a = TABLE;
    s.c = w.year as i64;
    s.stops = false;
    s.place = "Your office".into();
    scene::add(w, s);
}

/// Thanksgiving night: the dinner, where you chose (the staff's homes when
/// you didn't).
fn table_night(w: &mut World, d: Date) {
    let Some(t) = table_team(w, d) else { return };
    let year = w.year;
    let mut pick = store(w).and_then(|s| s.table).filter(|x| x.0 == year).map_or(1, |x| x.1);
    // Out on your doctor's orders: your staff have them.
    if pick == 0 && super::you::out_now(w).is_some() {
        pick = 1;
    }
    let list = guests(w, t);
    if list.is_empty() {
        return;
    }
    let her = at_home(w).map(|p| (p.first.clone(), warm(p)));
    let f = her.as_ref().map_or(0.8, |h| 1.0 + 0.25 * h.1);
    let me = me(w);
    for &i in &list {
        let id = w.people[i].player.id;
        let sick = homesick(w, i);
        match pick {
            0 => {
                if let Some(c) = me {
                    bonds::moment(w, id, c, What::Table, TABLE_BOND * f);
                }
                talks::mood_event(w, id, Reason::Table, if sick { TABLE_HOMESICK } else { TABLE_MOOD });
            }
            1 => {
                // His position coach's table.
                if let Some(c) = position_coach(w, t, i) {
                    bonds::moment(w, id, c, What::Table, TABLE_BOND);
                }
                talks::mood_event(w, id, Reason::Table, if sick { STAFF_HOMESICK } else { STAFF_MOOD });
            }
            _ => {}
        }
    }
    let n = list.len();
    let text = match (pick, &her) {
        (0, Some((h, wm))) => {
            let glad = *wm >= -0.2 && pull(w) >= -0.3;
            yp::remember(w, d, if glad { Saw::HostedTeam } else { Saw::HostedTired });
            if glad {
                format!("Thanksgiving at your house: {n} players, and {h} had a plate waiting for every one of them.")
            } else {
                format!("Thanksgiving at your house: {n} players. {h} got through it, but it was a long day.")
            }
        }
        (0, None) => format!("Thanksgiving at your house: {n} players, takeout and the games on TV."),
        (1, _) => format!("Thanksgiving: your staff had the {n} players who couldn't get home at their houses."),
        _ => format!("Thanksgiving: the {n} players who couldn't get home ate at the facility."),
    };
    log(w, d, text.clone());
    post(w, d, Loudness::Small, &text);
}

/// The position coach of man `i` on team `t`.
fn position_coach(w: &World, t: Team, i: usize) -> Option<usize> {
    let g = Group::of(w.people[i].player.position);
    super::facts::assistants(w, t).into_iter().find(|x| x.1 == Role::PositionCoach(g)).map(|x| x.0)
}

// ---------------------------------------------------------------------------
// The spouses' circle.

/// Your staff's families: the assistants who are married (their drawn
/// families, `life::family`).
fn staff_wives(w: &World, t: Team) -> Vec<usize> {
    super::facts::assistants(w, t)
        .into_iter()
        .map(|x| x.0)
        .filter(|&c| Some(c) != me(w) && super::life::family(w, c).0)
        .collect()
}

/// How well the circle takes her in, 0-1: how many staff families there
/// are and her warmth.
pub fn welcome(wives: usize, warmth: f32) -> f32 {
    (wives.min(FULL_CIRCLE) as f32 / FULL_CIRCLE as f32) * (0.75 + 0.25 * warmth)
}

/// "Coach Smith's wife".
fn spouse_words(w: &World, c: usize) -> String {
    let last = w.coaches[c].name.split_whitespace().last().unwrap_or("").to_string();
    format!("Coach {last}'s wife")
}

/// Sunday night: the circle settles a new family, makes her a friend and
/// hears things; the NFL's holiday drive; the stands on your son.
pub(crate) fn week(w: &mut World, d: Date) {
    if yp::people(w).is_none() {
        return;
    }
    if let Some(st) = store_mut(w) {
        st.dinners.retain(|x| x.day.days_to(d) < DINNER_DAYS);
    }
    stands(w, d);
    let Some(t) = Team::seat(w) else { return };
    let Some(her) = at_home(w) else { return };
    let (name, warmth, she) = (her.first.clone(), warm(her), her.she);
    let town = super::dating::your_town(w);
    // The circle where you live now: one you came into before this lane is
    // settled already.
    let fresh = store(w).and_then(|s| s.circle.as_ref()).is_none_or(|c| c.state != town.state || c.town != town.town);
    if fresh && let Some(st) = store_mut(w) {
        st.circle = Some(Circle { since: d.add(-365), state: town.state, town: town.town.clone(), friend: false });
    }
    let Some(circle) = store(w).and_then(|s| s.circle.clone()) else { return };
    let wives = staff_wives(w, t);
    let wel = welcome(wives.len(), warmth);
    let days = circle.since.days_to(d);
    // Settling in: the household's mood back sooner.
    if days < SETTLE_WEEKS * 7
        && let Some(c) = w.career.as_mut()
    {
        c.family.mood = (c.family.mood + SETTLE_WEEK * wel).min(0.95);
    }
    // The NFL's wives' association: its holiday drive, the first Sunday of
    // December.
    let drive = matches!(t, Team::Nfl(_)) && d.month() == 12 && d.day() <= 7;
    if drive && !told(w, 40) {
        let city = t.town(w);
        let text = format!(
            "The club's wives' association held its holiday drive for families in {city}. {name} worked it all weekend."
        );
        log(w, d, text.clone());
        post(w, d, Loudness::Small, &text);
    }
    // A friend in the circle.
    if !circle.friend && days >= FRIEND_AFTER && !wives.is_empty() {
        let chance = FRIEND_WEEK * wel as f64 * if drive { 3.0 } else { 1.0 };
        if roll(w, 1, d, 0) < chance {
            let c = wives[(roll(w, 2, d, 0) * wives.len() as f64) as usize % wives.len()];
            friend(w, d, c, &name, she);
        }
    }
    hears(w, d, t, &wives, wel, &name);
}

/// She and an assistant's spouse become close: a friend where you live.
fn friend(w: &mut World, d: Date, c: usize, name: &str, she: bool) {
    let year = w.year;
    let born = year - w.coaches[c].age as i32;
    let last = w.coaches[c].name.split_whitespace().last().unwrap_or("Smith").to_string();
    let eth = w.coaches[c].ethnicity;
    let mut r = yp::stream(w.career.as_ref().map_or(0, |k| k.seed), 0xC1C1E ^ (c as u64) << 8);
    let (first, _) = yp::name_for(eth, born, true, &mut r);
    let place = super::dating::your_town(w);
    let who = spouse_words(w, c);
    if let Some(cr) = w.career.as_mut() {
        if let Some(p) = cr.people.partner.as_mut() {
            p.friends.push(yp::Pal { first: first.clone(), last, place, since: year });
        }
        if let Some(x) = cr.people.program.circle.as_mut() {
            x.friend = true;
        }
    }
    let text = format!("{name} and {first}, {who}, have become close: {} has a friend here now.", yp::she_he(she));
    log(w, d, text.clone());
    post(w, d, Loudness::Small, &text);
}

/// The circle hears what a player hasn't told you: a hard life event of
/// the last 30 days on your roster, through his position coach's family
/// when there is one. You know it from now on.
fn hears(w: &mut World, d: Date, t: Team, wives: &[usize], wel: f32, name: &str) {
    if wives.is_empty() {
        return;
    }
    let roster: std::collections::HashMap<u32, usize> =
        t.roster(w).into_iter().map(|i| (w.people[i].player.id, i)).collect();
    let open: Vec<(usize, u32, Event)> = w
        .folk
        .life
        .events
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            !e.told
                && e.event != Event::Death
                && hard(e.event)
                && e.date.days_to(d) < HEAR_DAYS
                && roster.contains_key(&e.id)
        })
        .map(|(k, e)| (k, e.id, e.event))
        .collect();
    let mut heard = 0;
    for (k, id, ev) in open {
        if heard >= 2 {
            break;
        }
        if roll(w, 3, d, id as u64) >= HEAR_WEEK * wel as f64 {
            continue;
        }
        heard += 1;
        if let Some(e) = w.folk.life.events.get_mut(k) {
            e.told = true;
        }
        let i = roster[&id];
        let from = position_coach(w, t, i).filter(|c| wives.contains(c)).unwrap_or(wives[0]);
        let who = spouse_words(w, from);
        let text =
            format!("{name} heard it from {who}: {} {}. He hasn't told you himself.", player_link(w, i), ev.words());
        post(w, d, Loudness::Small, &text);
    }
}

/// A life event that weighs on him.
fn hard(e: Event) -> bool {
    matches!(e, Event::ParentIll | Event::Divorce | Event::MoneyTrouble | Event::Homesick)
}

/// A yearly note written once (`FamilyLife.told`).
fn told(w: &mut World, k: u8) -> bool {
    let y = w.year;
    let Some(c) = w.career.as_mut() else { return true };
    if c.family.told.contains(&(y, k)) {
        return true;
    }
    c.family.told.push((y, k));
    false
}

// ---------------------------------------------------------------------------
// Your son on the roster.

/// Your son's player id, once he is a player in the world.
pub fn son(w: &World) -> Option<u32> {
    w.career.as_ref()?;
    w.legacy.hs.son.map(|x| x.1)
}

/// The high school in your town: your own at a high school; else the
/// biggest public school in your town, else in your state (proposed, not
/// confirmed).
pub fn hs_for(w: &World, e: Employer) -> Option<usize> {
    if let Employer::HighSchool(h) = e {
        return Some(h);
    }
    let town = super::dating::your_town(w);
    let st = w.states.get(town.state)?;
    let public = |h: &usize| !w.high_schools[*h].private;
    st.schools
        .iter()
        .copied()
        .filter(|h| public(h) && w.high_schools[*h].town.eq_ignore_ascii_case(&town.town))
        .max_by_key(|&h| (w.high_schools[h].enrollment, std::cmp::Reverse(h)))
        .or_else(|| {
            st.schools
                .iter()
                .copied()
                .filter(public)
                .max_by_key(|&h| (w.high_schools[h].enrollment, std::cmp::Reverse(h)))
        })
}

/// Your son's lean to the program you coach at (any role) when he is
/// recruited. Read by the recruit's appeal.
pub fn son_lean(w: &World, kid: u32, j: usize) -> f64 {
    if son(w) != Some(kid) {
        return 0.0;
    }
    let at = me(w).and_then(|c| w.coaches[c].job).map(|x| x.employer);
    if at == Some(Employer::College(j)) { SON_LEAN } else { 0.0 }
}

/// Your son is the coach's guy on your roster: the room watches his snaps
/// (`bonds::favoritism`).
pub fn your_son_under(w: &World, id: u32, head: usize) -> bool {
    son(w) == Some(id) && me(w) == Some(head)
}

/// At your high school: the points your son is rated below the best
/// teammate at his spot he starts over (3 or more, at most 6), else 0.
pub fn son_favored(w: &World, h: usize) -> f32 {
    use crate::player::PlayingTime;
    let Some(id) = son(w) else { return 0.0 };
    let Some(i) = crate::world::storylines::pi(w, id) else { return 0.0 };
    let p = &w.people[i];
    if p.hs != h || p.stage != crate::world::Stage::HighSchool || p.last_role != Some(PlayingTime::Starter) {
        return 0.0;
    }
    let mine = p.player.overall();
    let best = w.high_schools[h]
        .roster
        .iter()
        .filter(|&&k| k != i)
        .map(|&k| &w.people[k])
        .filter(|q| {
            q.stage == crate::world::Stage::HighSchool
                && q.player.position == p.player.position
                && q.last_role != Some(PlayingTime::Starter)
        })
        .map(|q| q.player.overall())
        .fold(f64::MIN, f64::max);
    let gap = (best - mine) as f32;
    if gap >= 3.0 { gap.min(6.0) } else { 0.0 }
}

/// What the stands say: the town's support lost to your son's place
/// (`legacy::hs`, `support_now`).
pub fn daddy_ball(w: &World, h: usize) -> f32 {
    DADDY_BALL * son_favored(w, h)
}

/// The first Sunday of September at your high school: the parents in the
/// stands talk when your son starts over a better player.
fn stands(w: &mut World, d: Date) {
    let Some(Team::High(h)) = Team::seat(w) else { return };
    if d.month() != 9 || d.day() > 7 || d.weekday() != Weekday::Sun {
        return;
    }
    let gap = son_favored(w, h);
    if gap <= 0.0 || told(w, 41) {
        return;
    }
    let Some(i) = son(w).and_then(|id| crate::world::storylines::pi(w, id)) else { return };
    let pos = w.people[i].player.position;
    let text = format!(
        "The parents in the stands are talking: {} starts at {pos} over a teammate who's the better player. The town's support for you slips while it lasts.",
        player_link(w, i)
    );
    post(w, d, Loudness::Medium, &text);
}

/// August 1: a son of yours who lives with you starts ninth grade at the
/// high school in your town (your own school's day is `legacy::hs`'s); his
/// senior year, a word that he wants to play for you.
fn august(w: &mut World, d: Date) {
    if (d.month(), d.day()) != (8, 1) {
        return;
    }
    let Some(e) = me(w).and_then(|c| w.coaches[c].job).map(|j| j.employer) else { return };
    if !matches!(e, Employer::HighSchool(_))
        && let Some(h) = hs_for(w, e)
    {
        crate::world::legacy::hs::son_arrives(w, h, false);
    }
    if let (Employer::College(j), Some(i)) = (e, son(w).and_then(|id| crate::world::storylines::pi(w, id)))
        && w.people[i].stage == crate::world::Stage::HighSchool
        && w.people[i].class_of == w.year + 1
    {
        let school = w.school_name(w.people[i].hs).to_string();
        let prog = w.program_name(j).to_string();
        let text = format!(
            "{} starts his senior season at {school}. He wants to play for you at {prog}: an offer or a walk-on place is your call.",
            player_link(w, i)
        );
        post(w, d, Loudness::Medium, &text);
    }
}

// ---------------------------------------------------------------------------
// The day's steps.

/// 5 AM: the Thanksgiving question on its Monday; your son's August.
pub(crate) fn dawn(w: &mut World, d: Date) {
    if yp::people(w).is_none() {
        return;
    }
    if d == w.dates.thanksgiving.add(-3) {
        table_scene(w, d);
    }
    august(w, d);
}

/// 10:30 PM: Thanksgiving dinner on its night.
pub(crate) fn night(w: &mut World, d: Date) {
    if yp::people(w).is_some() && d == w.dates.thanksgiving {
        table_night(w, d);
    }
}

/// A move for the job (`market::move_family`): a new circle, and your son
/// changes schools with the family.
pub(crate) fn moved(w: &mut World, d: Date, e: Employer) {
    let town = super::dating::your_town(w);
    if let Some(st) = store_mut(w) {
        st.circle = Some(Circle { since: d, state: town.state, town: town.town, friend: false });
    }
    let Some((k, id)) = w.legacy.hs.son else { return };
    let home = yp::children(w).get(k as usize).is_some_and(|c| c.lives != yp::Lives::Away);
    let Some(i) = crate::world::storylines::pi(w, id) else { return };
    if !home || w.people[i].stage != crate::world::Stage::HighSchool {
        return;
    }
    let Some(to) = hs_for(w, e) else { return };
    let from = w.people[i].hs;
    if to == from {
        return;
    }
    let (from_name, to_name) = (w.school_name(from).to_string(), w.school_name(to).to_string());
    w.high_schools[from].roster.retain(|&x| x != i);
    w.high_schools[to].roster.push(i);
    let state = w.high_schools[to].state;
    let today = w.today;
    let p = &mut w.people[i];
    p.move_school(to, today);
    p.home_state = state;
    p.sit_out = 0.0;
    p.note(format!("His family moved for his father's job: he left {from_name} for {to_name}."));
    w.note_talent(i);
}

// ---------------------------------------------------------------------------
// The scene.

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let d = w.today;
    let Some(t) = table_team(w, d).filter(|_| s.c as i32 == w.year && d <= w.dates.thanksgiving) else {
        s.narrate("Thanksgiving has come and gone.");
        s.end();
        return;
    };
    let n = guests(w, t).len();
    s.narrate(if matches!(t, Team::College(_)) {
        format!(
            "{n} of your players live too far away to get home between Wednesday's practice and Saturday's game. Somebody has to feed them on Thursday."
        )
    } else {
        format!("{n} of your young players have no family in town for Thanksgiving.")
    });
    let hint = match at_home(w) {
        Some(h) => format!("{} starts counting chairs.", h.first),
        None => "You'll need a lot of turkey.".into(),
    };
    s.pick(HOUSE, "Have them all at our house", "Your house", "warm", &hint);
    s.pick(
        STAFF,
        "Split them among the staff's homes",
        "The staff's homes",
        "calm",
        "Each position coach takes his room.",
    );
    s.pick(MEAL, "The team meal at the facility", "The team meal", "calm", "A buffet in the players' lounge.");
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    let year = s.c as i32;
    let pick = match code {
        HOUSE => 0u8,
        STAFF => 1,
        _ => 2,
    };
    if let Some(st) = store_mut(w) {
        st.table = Some((year, pick));
    }
    s.outcome.push(
        match pick {
            0 => "They're coming to your house on Thursday.",
            1 => "Your staff split them up: each position coach has his room over.",
            _ => "The facility's kitchen will put on the meal.",
        }
        .into(),
    );
    s.end();
}

pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    s.handed = Some("your staff".into());
    answer(w, s, STAFF);
}

/// What you'd hand off, in the scene's words (`handoff`).
pub fn hand_words() -> (&'static str, &'static str, &'static str, &'static str) {
    (
        "Let the staff take them",
        "Each position coach has his room over.",
        "Thanksgiving",
        "Your house, theirs, or the facility.",
    )
}
