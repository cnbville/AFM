//! One season at every level: depth charts, development, team strength and
//! what the match engine needs. The games themselves run on the calendar
//! (`college.rs`, `hs_year.rs`). High school games are a stand-in: a game is
//! won by comparing the two teams' starters as they played that year (form,
//! slumps and breakouts included), plus home field and luck.

use crate::same::Same;
use std::collections::HashMap;

use rayon::prelude::*;

use super::background;
use super::coach::{Group, TitleKind};
use super::data::Division;
use super::{Stage, World, division_level};
use crate::athlete::Eye;
use crate::attributes::Attr;
use crate::development::{SeasonContext, develop_season};
use crate::game::playbook::{FAMILY_COUNT, Family};
use crate::game::{Caller, GamePlayer, GameTeam, Staff as GameStaff};
use crate::league::{DepthSlots, depth_slots};
use crate::player::{Level, PlayingTime};
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::clamp;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct TeamResult {
    pub wins: u32,
    pub losses: u32,
    pub conf_wins: u32,
    pub conf_losses: u32,
    /// Wins the roster should have won, from preseason strength.
    pub expected: f64,
    pub strength: f64,
    pub preseason: f64,
    /// The conference title, shared by co-champions in a league without a
    /// title game (the Big Ten's three in 2010, every Power 4 league's ties
    /// from 2027).
    pub conference_title: bool,
    /// The league's one champion for the postseason: the title game's
    /// winner, else the winner of the league's tiebreaks among the
    /// co-champions (it takes the automatic bid).
    #[serde(default)]
    pub auto_bid: bool,
    pub national_title: bool,
    pub state_title: bool,
    /// Off-field incidents on the roster this season.
    pub incidents: u32,
    pub roster: u32,
    pub totals: super::program::SeasonTotals,
    /// Points scored and allowed in every game, the stand-in's too (the
    /// team page's seasons; `totals` counts engine games only).
    #[serde(default)]
    pub points: [u32; 2],
    /// What its postseason reached so far (the program's bar, lane PB1).
    #[serde(default)]
    pub post: super::program::Post,
}

impl TeamResult {
    pub fn games(&self) -> u32 {
        self.wins + self.losses
    }
    pub fn win_pct(&self) -> f64 {
        if self.games() == 0 { 0.5 } else { self.wins as f64 / self.games() as f64 }
    }
    /// Wins above expectation as a share of the season.
    pub fn vs_expectation(&self) -> f64 {
        if self.games() == 0 { 0.0 } else { (self.wins as f64 - self.expected) / self.games() as f64 }
    }
    pub fn best_title(&self) -> TitleKind {
        if self.national_title {
            TitleKind::National
        } else if self.state_title {
            TitleKind::State
        } else if self.conference_title {
            TitleKind::Conference
        } else {
            TitleKind::None
        }
    }
}

/// A cheap, order-independent uniform draw in [0, 1) from a key.
#[inline]
pub fn key_uniform(a: u64, b: u64) -> f64 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xD1B5_4A32_D192_ED03);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Artificial turf's share of home fields by season, 1996, 2006, 2016 and
/// 2026 (update 3, F24; proposed, not confirmed: Claude's reading of the
/// FieldTurf era, about 60% of FBS fields, three in four smaller college
/// fields and close to half of high school stadiums by 2026).
pub const TURF_FBS: [f64; 4] = [0.30, 0.45, 0.55, 0.60];
pub const TURF_SMALL_COLLEGE: [f64; 4] = [0.12, 0.40, 0.65, 0.75];
pub const TURF_HS: [f64; 4] = [0.02, 0.12, 0.30, 0.45];

/// Whether a college or high school home field is artificial turf this
/// season (update 3, F24): the level's share for the year, more often where
/// there is money for it (`means`, 0-1: facilities or school resources).
/// Each field keeps its own draw, so the share's rise turns fields over
/// one by one and a field that goes turf stays turf unless the money goes.
pub fn field_turf(seed: u64, key: u64, shares: &[f64; 4], year: i32, means: f64) -> bool {
    let t = (year - 1996).max(0) as f64 / 10.0;
    let k = (t as usize).min(2);
    let share = if t >= 3.0 {
        (shares[3] + 0.005 * (t - 3.0) * 10.0).min(0.85)
    } else {
        shares[k] + (shares[k + 1] - shares[k]) * (t - k as f64)
    };
    key_uniform(seed ^ 0x7E2F, key) < clamp(share * (0.6 + 0.8 * clamp(means, 0.0, 1.0)), 0.0, 0.97)
}

/// A cheap, order-independent normal draw from a key, so parallel work stays reproducible.
pub fn key_normal(a: u64, b: u64) -> f64 {
    let mut z = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_add(0x632B_E59B_D9B4_E019);
    let mut next = || {
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = z;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let u1 = next().max(1e-12);
    let u2 = next();
    (-2.0 * u1.same_ln()).sqrt() * (std::f64::consts::TAU * u2).same_cos()
}

/// A college travel squad at each position (F14): the two-deep, a third
/// quarterback, and the extra backs, receivers, linemen, linebackers and
/// defensive backs who cover kicks and step in when a starter is hurt; one
/// kicker, punter and long snapper. 76 players, scaled to the program's own
/// road limit (`travel_limit`); at home the whole roster dresses. Proposed,
/// not confirmed: the counts, set so about
/// 40-50% of first-year FBS players redshirt and 600-850 true freshmen a
/// year play five games or more (trial 6 measured about 870 before 2018,
/// when nobody was held out).
pub(crate) fn travel_slots(pos: Position, limit: usize) -> usize {
    if pos.is_specialist() {
        return 1;
    }
    let base = travel_base(pos) as f64;
    // Scaled to the program's own limit; never fewer than three quarterbacks.
    let n = (base * limit as f64 / TRAVEL_BASE_TOTAL).round() as usize;
    if pos == Position::QB { n.max(3) } else { n.max(1) }
}

/// The counts above add up to this many players.
const TRAVEL_BASE_TOTAL: f64 = 76.0;

/// A program's road travel squad by conference and era (part C 8): the
/// Power conferences 70, the Big Ten 74 from 2018 (NBC Sports, 2018), the
/// rest of FBS 70, FCS 64, Division II 55, Division III and the NAIA 55,
/// junior colleges 50. Only the Big Ten change is checked; the rest from
/// memory, to verify (proposed, not confirmed).
pub(crate) fn travel_limit(prog: &super::program::Program, season: i32) -> usize {
    match prog.division {
        Division::FBS if prog.conference == "Big Ten" && season >= 2018 => 74,
        Division::FBS => 70,
        Division::FCS => 64,
        Division::D2 | Division::D3 | Division::NAIA => 55,
        Division::JUCO => 50,
    }
}

fn travel_base(pos: Position) -> usize {
    match pos {
        Position::QB => 3,
        Position::RB => 5,
        Position::WR => 10,
        Position::TE => 4,
        Position::OT => 6,
        Position::IOL => 9,
        Position::EDGE => 7,
        Position::DT => 6,
        Position::LB => 8,
        Position::CB => 8,
        Position::S => 7,
        Position::K | Position::P | Position::LS => 1,
    }
}

/// The two-deep at a position with these places: a starter and his backup
/// at each spot, and one kicker, punter and long snapper.
pub(crate) fn two_deep(pos: Position, places: DepthSlots) -> usize {
    if pos.is_specialist() { 1 } else { 2 * places.starters }
}

/// Roles on one team's depth chart, from how the staff sees each player.
/// In college the redshirt role goes only to a player with his redshirt
/// year left who falls below the travel squad (F14): a freshman in it plays
/// his season in every era. A player sitting the season out (`sits`: an
/// academic or transfer sit) takes no travel place. `places` is what its
/// offense and defense play at each spot (`Installed::places`).
pub(crate) fn depth_chart(
    entries: &mut [(usize, Position, f64)],
    travel: Option<usize>,
    redshirt_free: &dyn Fn(usize) -> bool,
    sits: &dyn Fn(usize) -> bool,
    places: &dyn Fn(Position) -> DepthSlots,
) -> Vec<(usize, PlayingTime)> {
    let mut out = Vec::with_capacity(entries.len());
    let mut by_pos: [Vec<(usize, f64)>; POSITION_COUNT] = Default::default();
    for &(i, pos, seen) in entries.iter() {
        by_pos[pos.index()].push((i, seen));
    }
    for pos in Position::ALL {
        let list = &mut by_pos[pos.index()];
        list.sort_by(|a, b| b.1.same_cmp(&a.1));
        let slots = places(pos);
        // Travel places taken by the players ranked above him.
        let mut travelling = 0;
        for (k, &(i, _)) in list.iter().enumerate() {
            let role = if k < slots.starters {
                PlayingTime::Starter
            } else if k < slots.starters + slots.rotation.max(1) {
                PlayingTime::Rotation
            } else if travel.is_some_and(|t| travelling >= travel_slots(pos, t)) && redshirt_free(i) {
                PlayingTime::Redshirt
            } else {
                PlayingTime::Backup
            };
            if !sits(i) {
                travelling += 1;
            }
            out.push((i, role));
        }
    }
    out
}

/// How much better another spot must look, as a share of a man's fit where he
/// is, for a college staff to move him.
const MOVE_MARGIN: f64 = 0.015;
/// The same in an open career: at `MOVE_MARGIN` four worlds settled at 2.7 of
/// 100 returning men moved a year against real football's 4.4 to 6.3 (Cain,
/// 2026-12-30; `docs/trials/gen2-fine-tuning.md`). A move back to a spot he
/// came from still takes what it does in every career (`athlete::BACK` times
/// `MOVE_MARGIN`): at three times this one, 8 of 100 moves were undone the
/// next fall.
const OPEN_MOVE_MARGIN: f64 = 0.003;

/// Staffs take a fresh look before each season (topic 5.2): a boy who grew,
/// a new college staff, an athlete signed without a set position.
pub(crate) fn reconsider_positions(w: &mut World, who: &[bool]) {
    // Each team's rooms, high schools after the colleges: a staff weighs
    // his spot against its room's places, as the head coach placed his class
    // (`athlete::better_position_in`).
    let schools_from = w.programs.len();
    let team = |p: &super::Person| match p.stage {
        Stage::College => p.college,
        Stage::HighSchool => Some(schools_from + p.hs),
        _ => None,
    };
    let mut counted = vec![false; schools_from + w.high_schools.len()];
    for (i, p) in w.people.iter().enumerate() {
        if who[i]
            && let Some(t) = team(p)
        {
            counted[t] = true;
        }
    }
    // Everyone on a counted team found on all cores, then put in his room in
    // the people's own order (world speed lane).
    let hits: Vec<(usize, usize)> = w
        .people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter_map(|(i, p)| team(p).filter(|&t| counted[t]).map(|t| (t, i)))
        .collect();
    let mut rosters: Vec<Vec<usize>> = vec![Vec::new(); counted.len()];
    for (t, i) in hits {
        rosters[t].push(i);
    }
    // A man you gave your word on his spot plays where you said: his move is
    // yours to make, not your staff's.
    let word = super::folk::talks::spots_promised(w);
    let r: &World = w;
    // A staff settles its own room, one move at a time (`settle_room`),
    // keeping each spot's two-deep: it never empties a room to fill another
    // (trial 7 finding 12: a team whose quarterbacks were all moved to
    // defense played one of them at quarterback anyway, listed at
    // linebacker).
    let mut made: Vec<(usize, Position)> = rosters
        .par_iter()
        .enumerate()
        .filter(|(_, roster)| !roster.is_empty())
        .flat_map_iter(|(t, roster)| {
            let mut counts = [0u32; POSITION_COUNT];
            for &i in roster {
                counts[r.people[i].player.position.index()] += 1;
            }
            let college = t < schools_from;
            let may_move = |i: usize| {
                let p = &r.people[i];
                who[i]
                    && !r.training.position_set(p.player.id)
                    && !word.contains(&p.player.id)
                    && (college || p.school_age() > 14)
            };
            let men: Vec<usize> = roster.iter().copied().filter(|&i| may_move(i)).collect();
            let players: Vec<&crate::player::Player> = men.iter().map(|&i| &r.people[i].player).collect();
            let (eye, margin) = if college {
                let skill = r.programs[t].head_coach.map_or(10.0, |h| r.coaches[h].ability().head_coach_value());
                let margin = if r.open_development() { OPEN_MOVE_MARGIN } else { MOVE_MARGIN };
                (Eye::coach(skill).staff(0x434F_0000 ^ t as u32), margin)
            } else {
                (r.hs_eye(t - schools_from), 0.03)
            };
            // The roster read as one class: the places a college carries
            // are not a high school's.
            let squad = college.then(|| Position::ALL.map(|q| super::option_staff::squad(&r.programs[t], q)));
            let open = move |filled: &[f64; POSITION_COUNT]| {
                let class = filled.iter().sum::<f64>() / ROOM_CLASSES;
                if let Some(squad) = &squad {
                    crate::athlete::college_open(filled, class, ROOM_CLASSES, squad)
                } else {
                    crate::athlete::open_places(filled, class, ROOM_CLASSES)
                }
            };
            let keeps = |pos: Position| {
                two_deep(pos, if college { r.programs[t].installed.places(pos) } else { depth_slots(pos) })
            };
            let back = crate::athlete::BACK * if college { MOVE_MARGIN } else { margin };
            // In an open career a college staff also weighs who is ahead of
            // a man, over the seasons he still has here.
            let left: Vec<f64> = if college && r.open_development() {
                let left =
                    |i: usize| super::eligibility::seasons_here(&r.people[i], r.programs[t].division, r.year).max(1);
                men.iter().map(|&i| f64::from(left(i))).collect()
            } else {
                Vec::new()
            };
            let line = (!left.is_empty()).then(|| crate::athlete::Line {
                starters: Position::ALL.map(|q| r.programs[t].installed.places(q).starters as f64),
                left: &left,
            });
            crate::athlete::settle_room(&players, &counts, eye, (margin, back), open, keeps, line.as_ref())
                .into_iter()
                .map(move |(k, to)| (men[k], to))
        })
        .collect();
    if made.is_empty() {
        return;
    }
    // In the people's order, whatever order each staff moved its men in.
    made.sort_unstable_by_key(|m| m.0);
    if w.logging() {
        for &(i, to) in &made {
            let p = &w.people[i];
            let from = p.player.position;
            let by = if p.stage == Stage::College { "his college staff" } else { "his high school coach" };
            w.log_why(super::wlog::Why::PositionMove {
                id: p.player.id,
                from,
                to,
                from_fit: crate::positions::overall_for(from, &p.player.attributes),
                to_fit: crate::positions::overall_for(to, &p.player.attributes),
                by,
            });
        }
    }
    tell_your_moves(w, &made);
    let persons = super::pick_mut(&mut w.people, made.iter().map(|m| m.0));
    persons.into_par_iter().zip(made.par_iter()).for_each(|(p, &(_, to))| {
        let from = p.player.position;
        crate::athlete::set_position(&mut p.player, to);
        let age = p.player.age;
        let by = if p.stage == Stage::College { "his college staff" } else { "his high school coach" };
        p.note(format!("Moved from {from} to {to} by {by} at {age}."));
    });
}

/// The men your college staff is about to move, in your inbox: an open career
/// moves enough of them that a note on each man's page isn't enough.
fn tell_your_moves(w: &mut World, made: &[(usize, Position)]) {
    let Some(yours) = w.seat_college().filter(|_| w.open_development()) else { return };
    let yours: Vec<(usize, Position)> = made
        .iter()
        .copied()
        .filter(|&(i, _)| w.people[i].stage == Stage::College && w.people[i].college == Some(yours))
        .collect();
    if yours.is_empty() {
        return;
    }
    let moves: Vec<String> = yours
        .iter()
        .map(|&(i, to)| format!("{} ({} to {to})", w.people[i].name, w.people[i].player.position))
        .collect();
    let text = format!("Your staff moved players to new positions: {}.", moves.join(", "));
    let who: Vec<usize> = yours.iter().map(|m| m.0).collect();
    let today = w.today;
    super::front_office::tell_about(w, today, text, false, &who);
}

/// Classes on a high school or college roster, for the room a fresh look
/// weighs: its places in boys of one class (proposed, not confirmed).
const ROOM_CLASSES: f64 = 4.0;

/// Depth charts at a set of high schools. A transfer sitting a whole year
/// under his state's rule plays no varsity games; one whose state sits
/// part of a season misses its first games instead (`hs_year`, minor bug
/// B21). The draw lets some through (waivers and hardship).
pub(crate) fn transfer_sits(seed: u64, year: u64, p: &super::Person) -> bool {
    p.sit_out > 0.0 && key_normal(seed ^ year ^ 7, p.player.id as u64).abs() < 1.6
}

pub(crate) fn hs_roles(w: &World, schools: &[usize]) -> Vec<(usize, PlayingTime)> {
    let year = w.year as u64;
    let seed = w.options.seed as u64;
    let people = &w.people;
    let seat = w.seat_school();
    let order = if seat.is_some() { w.seat_order() } else { Vec::new() };
    // Your order is your varsity chart: a player you moved to JV or the
    // freshman team isn't on it and keeps the staff's place, which
    // `squad_roles` reads as his squad's (lane 10).
    let off: std::collections::HashSet<usize> = if order.is_empty() {
        Default::default()
    } else {
        use super::front_office::school::{Squad, squads};
        squads(w).into_iter().filter(|x| x.1 != Squad::Varsity).map(|x| x.0).collect()
    };
    schools
        .par_iter()
        .map(|&h| {
            let s = &w.high_schools[h];
            let mut entries: Vec<(usize, Position, f64)> = s
                .roster
                .iter()
                .map(|&i| {
                    let p = &people[i];
                    let seen = p.player.overall() + 1.5 * key_normal(seed ^ year, p.player.id as u64);
                    (i, p.player.position, seen)
                })
                .collect();
            let mut chart = depth_chart(&mut entries, None, &|_| false, &|_| false, &depth_slots);
            if seat == Some(h) {
                let varsity: Vec<(usize, Position, f64)> =
                    entries.iter().copied().filter(|e| !off.contains(&e.0)).collect();
                your_order(&mut chart, &varsity, &order, &|i| people[i].player.id, &depth_slots);
            }
            for (i, role) in chart.iter_mut() {
                let p = &people[*i];
                if p.sit_out >= 1.0 && transfer_sits(seed, year, p) {
                    *role = PlayingTime::Redshirt;
                }
            }
            chart
        })
        .flatten()
        .collect()
}

/// How far a staff sets a young man back on its chart (points of his
/// overall), by his class as his roster lists it (`eligibility::college_class`):
/// a freshman, true or redshirt, most, a sophomore half as much, more at a
/// bigger program. His class reads his year in school, one back with a
/// redshirt, so a man who sat years (a redshirt, a transfer's sit, a year
/// out for grades, the 2020 season that counted for nobody) is an
/// upperclassman here as on the roster. Before, it read his seasons played,
/// so each year sat held him back like a true freshman.
pub(crate) fn young_block(class: u32, prestige: f64) -> f64 {
    match class {
        0 => 4.0 + 6.0 * prestige,
        1 => 2.0 + 3.0 * prestige,
        _ => 0.0,
    }
}

/// Depth charts at every college program. Young players must beat the
/// upperclassmen ahead of them.
pub(crate) fn college_roles(w: &World) -> Vec<(usize, PlayingTime)> {
    let order = w.seat_order();
    w.programs.par_iter().map(|prog| program_chart(w, prog, &order)).flatten().collect()
}

/// One college program's depth chart as its staff would set it today
/// (`college_roles` for one program; `order` is `World::seat_order`). Fall
/// camp sets the season's roles from it; July 1's payday reads it ahead,
/// so a school pays the lineup it expects to play
/// (`recruiting::market_read`).
pub(crate) fn program_chart(
    w: &World,
    prog: &super::program::Program,
    order: &[(Position, Vec<u32>)],
) -> Vec<(usize, PlayingTime)> {
    camp_chart(w, prog, &[], order)
}

/// `program_chart` with the men who arrive before fall camp in it
/// (`coming`: signees and transfers not yet on the roster), so a chart read
/// in spring has the roster the camp will have (the class plan's read of
/// who leaves in the winter, `recruiting::roles_ahead`).
pub(crate) fn camp_chart(
    w: &World,
    prog: &super::program::Program,
    coming: &[usize],
    order: &[(Position, Vec<u32>)],
) -> Vec<(usize, PlayingTime)> {
    let year = w.year as u64;
    let seed = w.options.seed as u64;
    let people = &w.people;
    let next = super::eligibility::next_season(w);
    let mut entries: Vec<(usize, Position, f64)> = prog
        .roster
        .iter()
        .chain(coming)
        .map(|&i| {
            let p = &people[i];
            let (class, _) = super::eligibility::college_class(p, next, next, prog.division);
            let blocked = young_block(class, prog.prestige);
            // An AI head coach rates a man he's close to a little
            // higher, inside his read's noise (coach and player
            // bonds, section 8: the coach's guy).
            let seen = p.player.overall() - 12.0 * p.pending_dip.unwrap_or(0.0) - blocked
                + 1.5 * key_normal(seed ^ year, p.player.id as u64)
                + super::folk::bonds::guy_bias(w, i);
            (i, p.player.position, seen)
        })
        .collect();
    let mut chart = depth_chart(
        &mut entries,
        Some(travel_limit(prog, year as i32)),
        &|i| {
            let p = &people[i];
            !p.redshirt_used && p.college_seasons <= 1
        },
        &|i| {
            let p = &people[i];
            sits_fall(p)
        },
        &|pos| prog.installed.places(pos),
    );
    if w.seat_program(prog.id) {
        your_order(&mut chart, &entries, order, &|i| people[i].player.id, &|pos| prog.installed.places(pos));
    }
    chart
}

/// Whether he sits this fall, as camp already knows: an academic redshirt,
/// short at the spring term's check, or a transfer sitting out his year.
/// The chart and the captains' vote read it before `develop` writes it on
/// him.
pub(crate) fn sits_fall(p: &super::Person) -> bool {
    p.academic_redshirt || p.cal.spring_ineligible || p.cal.transfer_sit
}

/// Your depth chart on your own team (minor bug 247): the roles the
/// year's development step reads come from the chart your games are
/// played with, not the staff's camp ranking. At each position where you
/// set an order, the players you listed come first, in your order, and
/// the staff's ranking fills the rest, as the game-day chart takes it
/// (`game::roster::depth_chart`); positions you left alone keep the
/// staff's. A player listed at another position takes that spot's role
/// when it is better than his own. A player you list in the two-deep
/// (`two_deep`) plays, so the staff doesn't make him a camp redshirt
/// (proposed, not confirmed); one you list deeper keeps the staff's call,
/// which you can change on the redshirt screen.
pub(crate) fn your_order(
    chart: &mut [(usize, PlayingTime)],
    entries: &[(usize, Position, f64)],
    order: &[(Position, Vec<u32>)],
    id_of: &dyn Fn(usize) -> u32,
    places: &dyn Fn(Position) -> DepthSlots,
) {
    if order.is_empty() {
        return;
    }
    // The staff's ranking at each position, as `depth_chart` sorts it.
    let mut staff: [Vec<(usize, f64)>; POSITION_COUNT] = Default::default();
    for &(i, pos, seen) in entries {
        staff[pos.index()].push((i, seen));
    }
    for list in staff.iter_mut() {
        list.sort_by(|a, b| b.1.same_cmp(&a.1));
    }
    let on_team: std::collections::HashMap<u32, usize> = entries.iter().map(|&(i, _, _)| (id_of(i), i)).collect();
    let own: std::collections::HashMap<usize, Position> = entries.iter().map(|&(i, pos, _)| (i, pos)).collect();
    let rank = |r: PlayingTime| match r {
        PlayingTime::Starter => 0,
        PlayingTime::Rotation => 1,
        _ => 2,
    };
    // Each player's best place on the positions you ordered: (rank, listed
    // by you in the two-deep).
    let mut best: std::collections::HashMap<usize, (u8, bool)> = std::collections::HashMap::new();
    let mut ordered = [false; POSITION_COUNT];
    for (pos, ids) in order {
        let pos = *pos;
        ordered[pos.index()] = true;
        let mut list: Vec<usize> = Vec::new();
        for id in ids {
            if let Some(&i) = on_team.get(id)
                && !list.contains(&i)
            {
                list.push(i);
            }
        }
        let yours = list.len();
        for &(i, _) in &staff[pos.index()] {
            if !list.contains(&i) {
                list.push(i);
            }
        }
        let slots = places(pos);
        for (k, &i) in list.iter().enumerate() {
            let r = if k < slots.starters {
                0
            } else if k < slots.starters + slots.rotation.max(1) {
                1
            } else {
                2
            };
            // A player's place counts at his own position, and elsewhere
            // only where you listed him yourself.
            if k >= yours && own.get(&i) != Some(&pos) {
                continue;
            }
            let e = best.entry(i).or_insert((2, false));
            e.0 = e.0.min(r);
            e.1 |= k < yours && k < two_deep(pos, slots);
        }
    }
    for (i, role) in chart.iter_mut() {
        let Some(&(r, two_deep)) = best.get(i) else { continue };
        let own_ordered = own.get(i).is_some_and(|p| ordered[p.index()]);
        let staff_rank = rank(*role);
        // At his own position your order replaces the staff's place; a spot
        // you gave him elsewhere only lifts it.
        let r = if own_ordered || *role == PlayingTime::Redshirt { r } else { r.min(staff_rank) };
        if *role == PlayingTime::Redshirt && !two_deep {
            continue;
        }
        *role = match r {
            0 => PlayingTime::Starter,
            1 => PlayingTime::Rotation,
            _ => PlayingTime::Backup,
        };
    }
}

/// A full varsity starter's season of snaps on one side of the ball, the
/// share a high school step's reps are read against (minor bug 247; college
/// reads `SEASON_SNAPS`, the NFL `NFL_SEASON_SNAPS`): about 52 plays a game
/// over 10 regular-season games and a playoff game (proposed, not
/// confirmed). An every-down starter on the engine plays about this many.
pub(crate) const HS_STARTER_SNAPS: u32 = 550;

/// The camp step's injury on a season the engine plays (minor bug 315).
/// The yearly step rolls an injury at fall camp with the games it costs
/// (`develop_season`: minor 0-2, moderate 2-6, major half the season or
/// more) and wrote them on the row, but nothing kept him out of a game for
/// it, so a row could say "an injury, missed 4 games" for a man who played
/// all twelve, while what really kept men out (game and practice injuries)
/// never reached the row. Now the row counts every game his team plays
/// while he is out hurt, game by game, as an NFL row does (minor bug 96,
/// where the engine's and practice's injuries alone give the real 1.2 games
/// a season), so the roll's games start again at none. A minor or moderate
/// roll keeps its cost to the year's growth and leaves the row's label to
/// the real injuries (`mark_real_injury`). A major one is a real one: it
/// costs half his growth and a year's rehab, so he sits its games, out from
/// camp until the day after `last`, the last of his team's games he misses,
/// with a torn ACL or a broken bone on a keyed draw (proposed, not
/// confirmed).
///
/// A step that read his real injuries (realism audit item 1, `real_hurts`)
/// rolled nothing, so there is nothing here to make real.
pub(crate) fn camp_injury(w: &mut World, i: usize, last: Option<crate::calendar::Date>, yours: bool) {
    use crate::game::sim::InjuryKind as K;
    use crate::player::DevelopmentEvent as Ev;
    if real_hurts(w, w.people[i].stage) {
        return;
    }
    let today = w.today;
    let seed = w.options.seed as u64 ^ 0xCA3F ^ (w.year as u64) << 20;
    let p = &mut w.people[i];
    let id = p.player.id;
    let Some(h) = p.player.history.last_mut() else { return };
    let games = std::mem::take(&mut h.games_missed);
    if !h.events.has(Ev::MajorInjury) {
        h.events.remove(Ev::MinorInjury);
        h.events.remove(Ev::ModerateInjury);
        return;
    }
    let (Some(last), true) = (last, games > 0) else { return };
    let kind = if key_uniform(seed, id as u64) < 0.7 { K::Acl } else { K::Fracture };
    let back = last.add(1);
    let t = &mut w.training;
    if yours {
        t.hurt.retain(|x| x.id != id || x.until <= today);
        t.hurt.push(crate::training::seat::Hurt {
            id,
            kind: Some(kind),
            from: today,
            until: back,
            how: "fall camp".into(),
        });
    } else {
        t.note_other_hurt(id, back, kind);
    }
}

/// The season row's injury from what really kept him out (minor bug 315):
/// a man who missed games to a game or practice injury gets it on his row,
/// a minor one for one or two games, otherwise an injury. A major injury is
/// the yearly step's alone (it takes growth and burst and is rehabbed next
/// year), so a game's torn ACL reads as an injury with its games missed.
///
/// With his real injuries logged (realism audit item 1) the row names the
/// worst of the season by what it was and how long it kept him out (a
/// torn ACL or eight weeks out a major injury, even one in the last game),
/// and the log remembers the row has it, so his next step doesn't name it
/// again.
pub(crate) fn mark_real_injury(h: &mut crate::player::SeasonRecord, hurt: Option<&mut crate::development::YearHurt>) {
    use crate::player::DevelopmentEvent as Ev;
    if let Some(y) = hurt
        && let Some(e) = y.event()
    {
        const KINDS: [Ev; 3] = [Ev::MinorInjury, Ev::ModerateInjury, Ev::MajorInjury];
        let rank = |x: Ev| KINDS.iter().position(|&k| k == x).unwrap_or(0);
        // The games he missed can say more than his worst injury (two
        // sprains back to back), and so can a label already there: the
        // highest stands.
        let mut best = e;
        if h.games_missed > 0 {
            let g = if h.games_missed <= 2 { Ev::MinorInjury } else { Ev::ModerateInjury };
            if rank(g) > rank(best) {
                best = g;
            }
        }
        for k in KINDS {
            if h.events.has(k) && rank(k) > rank(best) {
                best = k;
            }
            h.events.remove(k);
        }
        h.events.add(best);
        y.named = true;
        return;
    }
    if h.games_missed == 0
        || h.events.has(Ev::MinorInjury)
        || h.events.has(Ev::ModerateInjury)
        || h.events.has(Ev::MajorInjury)
    {
        return;
    }
    h.events.add(if h.games_missed <= 2 { Ev::MinorInjury } else { Ev::ModerateInjury });
}

/// Whether a season leaves his next step to his depth chart role (minor
/// bug 247): a redshirt or sit-out year with `redshirt_games` games or
/// fewer (college four, the redshirt rule; high school none, a transfer's
/// sit), or trouble that kept him out of every game. A season-long
/// suspension isn't a bench player's year (proposed, not confirmed).
pub(crate) fn sat_season(last_role: Option<PlayingTime>, games: u32, trouble: bool, redshirt_games: u32) -> bool {
    (last_role == Some(PlayingTime::Redshirt) && games <= redshirt_games) || (trouble && games == 0)
}

/// What a step reads of his last season's reps (minor bug 247): the share,
/// when they were taken last season at the level he plays now, he plays
/// this season (no redshirt, sit or suspension) and he isn't a kicker,
/// punter or snapper. None: his depth chart role decides.
pub(crate) fn reps_read(
    reps: Option<super::Reps>,
    year: i32,
    stage: Stage,
    role: PlayingTime,
    trouble: bool,
    pos: Position,
) -> Option<f64> {
    let level_ok = match stage {
        Stage::College => true,
        Stage::HighSchool => false,
        _ => return None,
    };
    reps.filter(|r| {
        r.year + 1 == year && r.college == level_ok && !trouble && role != PlayingTime::Redshirt && !pos.is_specialist()
    })
    .map(|r| r.share as f64)
}

/// Whether a step at this stage reads his real injuries (realism audit
/// item 1): his last season played on the engine, so its game injuries
/// are logged beside its practice ones. A season on the stand-in, and a
/// year away, a prep school or U Sports, keep the yearly roll.
pub(crate) fn real_hurts(w: &World, stage: Stage) -> bool {
    let last = w.year - 1;
    match stage {
        Stage::HighSchool => super::hs_year::hs_on_engine(w, last),
        Stage::College => w.options.engine_from.is_none_or(|from| last >= from),
        Stage::Pro => w.options.nfl_on_engine(last),
        _ => false,
    }
}

/// A real injury since his last season ended is named on the row the step
/// opens; one before it, not named yet, on his last row (realism audit
/// item 1). Spring ball and the summer are this many days before a step at
/// camp at most; the last season's games are further back.
pub(crate) const HURT_OFFSEASON_DAYS: i32 = 160;

/// His real injuries for a step today: the worst one not on a row yet and
/// from before his last season ended goes on his last row now, so the step
/// leaves it there.
pub(crate) fn hurt_for_step(
    p: &mut crate::player::Player,
    mut h: crate::development::YearHurt,
    today: crate::calendar::Date,
) -> crate::development::YearHurt {
    if !h.named
        && h.kind.is_some()
        && h.on.days_to(today) > HURT_OFFSEASON_DAYS
        && let Some(row) = p.history.last_mut()
    {
        mark_real_injury(row, Some(&mut h));
    }
    h
}

/// The season's development step (one checkpoint a year, `development.rs`)
/// for the people given, with their roles. High school players develop when
/// their state's season starts, college and prep players at fall camp.
/// A college player's coaching parts for his group, as the yearly step
/// reads them: the head coach's teaching, the unit's coordinator (how he
/// runs the side, C60: his side's teaching and his scheme, the same for
/// every group; with none, the head coach runs it) and his room's teaching
/// (`room_teaching`).
fn college_parts(prog: &super::program::Program, coaches: &[super::coach::Coach], group: Group) -> (f64, f64, f64) {
    let hc = prog.head_coach.map_or(9.0, |c| coaches[c].teaching(group));
    let coord = if group.offense() { prog.oc } else { prog.dc };
    let off = group.offense();
    let unit = coord.or(prog.head_coach).map_or(9.0, |c| super::staff::side_quality(&coaches[c], off));
    (hc, unit, room_teaching(prog, coaches, group))
}

/// A college player's coaching for his group (C57): position coach 0.4,
/// coordinator 0.25, head coach 0.2, facilities 0.15 (the film rooms, the
/// indoor field and recovery: Capital lane C2, CP19). The yearly step and
/// the forecast (`forecast`) read it.
pub(crate) fn college_coaching(prog: &super::program::Program, coaches: &[super::coach::Coach], group: Group) -> f64 {
    let (hc, unit, pc) = college_parts(prog, coaches, group);
    0.2 * hc + 0.25 * unit + 0.4 * pc + 0.15 * (6.0 + 12.0 * super::capital::rooms::teaching(prog))
}

/// A college room's teaching for one group as growth reads it: his position
/// coach teaches him most days (note 5); the coordinator coaches the group
/// he came up in himself and shares that room's part, half each (C60).
fn room_teaching(prog: &super::program::Program, coaches: &[super::coach::Coach], group: Group) -> f64 {
    let coord = if group.offense() { prog.oc } else { prog.dc };
    let own = coord.filter(|&c| coaches[c].came_up == group && group != Group::Specialists);
    let pc_t = prog.position_coaches[group as usize].map(|c| coaches[c].teaching(group));
    match (pc_t, own) {
        (Some(t), Some(c)) => 0.5 * t + 0.5 * coaches[c].teaching(group),
        (Some(t), None) => t,
        (None, Some(c)) => coaches[c].teaching(group),
        (None, None) => coord
            .map(|c| coaches[c].teaching(group))
            .unwrap_or_else(|| prog.head_coach.map_or(9.0, |c| coaches[c].teaching(group))),
    }
}

/// A student under this GPA gets the academic staff's time first (support
/// departments; proposed, not confirmed).
pub(crate) const AT_RISK_GPA: f64 = 2.5;

/// A program's support departments as the season step reads them
/// (support departments): each read by priority tier.
pub(crate) struct DeptReads {
    pub strength: [f64; 3],
    pub strength_typ: f64,
    pub medical: [f64; 3],
    pub diet: [f64; 3],
    /// The students at risk, then the rest.
    pub academic: [f64; 2],
}

/// Each program's departments for the season step: its players counted by
/// tier from their roles this year.
fn college_depts(w: &World, role_of: &[Option<PlayingTime>]) -> Vec<DeptReads> {
    use super::departments::{self as dp, Area};
    use super::people::Who;
    let mut counts = vec![([0usize; 3], [0usize; 2]); w.programs.len()];
    for (i, p) in w.people.iter().enumerate() {
        let (Some(role), Stage::College, Some(c)) = (role_of[i], p.stage, p.college) else { continue };
        if let Some(e) = counts.get_mut(c) {
            e.0[dp::tier_of(role)] += 1;
            e.1[usize::from(p.bg.gpa >= AT_RISK_GPA)] += 1;
        }
    }
    (0..w.programs.len())
        .map(|k| {
            let who = Who::Prog(k);
            let (c, a) = counts[k];
            let ac = dp::tiers(w, who, Area::Academic, [a[0], a[1], 0]);
            DeptReads {
                strength: dp::tiers(w, who, Area::Strength, c),
                strength_typ: dp::typical_head(w, who, Area::Strength)
                    .unwrap_or_else(|| typical_strength(w, w.programs[k].division)),
                medical: dp::tiers(w, who, Area::Medical, c),
                diet: dp::tiers(w, who, Area::Diet, c),
                academic: [ac[0], ac[1]],
            }
        })
        .collect()
}

/// A program's strength head, 1-20 (an empty post reads as average).
pub(crate) fn strength_head(prog: &super::program::Program) -> f64 {
    10.0 + 10.0 * super::people::Support::z(prog.support.strength.rating)
}

/// The division's typical strength head (minor bugs 302 and 303), over the
/// programs with players.
pub(crate) fn typical_strength(w: &World, d: Division) -> f64 {
    let (sum, n) = w
        .programs
        .iter()
        .filter(|g| g.division == d && !g.roster.is_empty())
        .fold((0.0, 0.0), |(s, n), g| (s + strength_head(g), n + 1.0));
    if n > 0.0 { sum / n } else { 10.0 }
}

/// The AI staffs' project changes this checkpoint, by person (the
/// progression update): each college program's and high school's rooms
/// (`progression::Room`), by the head coach's lean and the position
/// coach's eye. The rooms your job covers are left to you.
fn ai_projects(w: &World, role_of: &[Option<PlayingTime>]) -> HashMap<usize, Vec<crate::progression::Change>> {
    use crate::progression::{Lean, Room, StaffAt, ai_room, moved, staff_code};
    let mut rooms: HashMap<(bool, usize, Room), Vec<usize>> = HashMap::new();
    let mut by: HashMap<usize, Vec<crate::progression::Change>> = HashMap::new();
    for (i, p) in w.people.iter().enumerate() {
        if role_of[i].is_none() {
            continue;
        }
        let Some(room) = Room::of(p.player.position) else { continue };
        let key = match p.stage {
            Stage::College => match p.college {
                Some(c) => (true, c),
                _ => continue,
            },
            Stage::HighSchool => (false, p.hs),
            _ => continue,
        };
        let yours = if key.0 { w.seat_program(key.1) } else { w.seat_school() == Some(key.1) };
        if yours && w.controls(p.player.position) {
            // Your rooms are yours to fill, but a project he brought from
            // his last staff ends here as on any staff.
            let staff = staff_code(if key.0 { StaffAt::College } else { StaffAt::HighSchool }, key.1);
            let m = moved(&p.player, staff);
            if !m.is_empty() {
                by.insert(i, m);
            }
            continue;
        }
        rooms.entry((key.0, key.1, room)).or_default().push(i);
    }
    let mut keys: Vec<(bool, usize, Room)> = rooms.keys().copied().collect();
    keys.sort_by_key(|k| (k.0, k.1, k.2 as u8));
    let out: Vec<Vec<(usize, crate::progression::Change)>> = keys
        .par_iter()
        .map(|k| {
            let ids = &rooms[k];
            let members: Vec<&crate::player::Player> = ids.iter().map(|&i| &w.people[i].player).collect();
            let group = Group::of(members[0].position);
            let (head, eye, scale) = if k.0 {
                let prog = &w.programs[k.1];
                (prog.head_coach, room_teaching(prog, &w.coaches, group), 1.0)
            } else {
                let s = &w.high_schools[k.1];
                // A high school's smaller staff has less one-on-one time
                // (design item 14: its coaching and staff size set what it
                // gets out of it; proposed, not confirmed: 0.3 to 0.8).
                (s.coach, s.coach.map_or(7.0, |c| w.coaches[c].teaching(group)), 0.3 + 0.5 * s.resources)
            };
            let lean = head.map_or(Lean::BALANCED, |c| {
                let left = w.coaches[c].contract.as_ref().map_or(2.5, |ct| (ct.through - w.year) as f64);
                Lean::of_coach(c, clamp((left - 2.5) / 2.5, -1.0, 1.0))
            });
            let seed = (w.year as u32).wrapping_mul(0x9E37) ^ (k.1 as u32).wrapping_mul(0x85EB) ^ (k.2 as u32) << 24;
            let staff = staff_code(if k.0 { StaffAt::College } else { StaffAt::HighSchool }, k.1);
            ai_room(&members, k.2, lean, eye, scale, staff, seed).into_iter().map(|(m, c)| (ids[m], c)).collect()
        })
        .collect();
    for (i, c) in out.into_iter().flatten() {
        by.entry(i).or_default().push(c);
    }
    by
}

/// The share of his position coach's one-on-one time each man keeps once
/// this checkpoint's project changes land (design item 8,
/// `progression::room_time`): every college program's and high school's
/// rooms, yours too. By person; 1 for a man on a project or in no room.
fn room_times(
    w: &World,
    role_of: &[Option<PlayingTime>],
    changes: &HashMap<usize, Vec<crate::progression::Change>>,
) -> Vec<f64> {
    use crate::progression::{Room, room_time, runs_after};
    let mut rooms: HashMap<(bool, usize, Room), (usize, usize)> = HashMap::new();
    type Key = (bool, usize, Room);
    let mut key_of: Vec<Option<(Key, bool)>> = vec![None; w.people.len()];
    for (i, p) in w.people.iter().enumerate() {
        if role_of[i].is_none() {
            continue;
        }
        let Some(room) = Room::of(p.player.position) else { continue };
        let key = match p.stage {
            Stage::College => match p.college {
                Some(c) => (true, c, room),
                _ => continue,
            },
            Stage::HighSchool => (false, p.hs, room),
            _ => continue,
        };
        let on = runs_after(&p.player, changes.get(&i).map_or(&[][..], |v| &v[..]));
        let e = rooms.entry(key).or_default();
        e.0 += 1;
        e.1 += usize::from(on);
        key_of[i] = Some((key, on));
    }
    key_of
        .iter()
        .map(|k| match k {
            Some((key, false)) => {
                let (n, on) = rooms[key];
                room_time(n, on)
            }
            _ => 1.0,
        })
        .collect()
}

/// Your staff's notes on your men's projects after their checkpoint (a
/// click, a dead end, one dropped, a body project done).
pub(crate) fn project_notes(w: &mut World, news: Vec<(u32, crate::progression::News)>) {
    let d = w.today;
    for (id, n) in news {
        let (dept, text) = n.words();
        let name = w.people.iter().find(|p| p.player.id == id).map_or(String::new(), |p| p.name.clone());
        w.training.note(d, id, dept, format!("[[p:{id}|{name}]] {text}."));
    }
}

/// The chance a cadet leaves a service academy at this fall camp, before
/// his obligation starts with his third year (`ncaa::SERVICE_YEARS`): after
/// plebe year and after his second, the two years a cadet may resign and
/// owe nothing. Plebe summer, the plebe year's regimen and the academic
/// load send home most of those not drawn to the life, so the chance is
/// bigger the weaker his call to serve (`recruiting::service_call`).
/// Real (ESPN's 2026 rosters, Army and Navy together): 67 freshmen a
/// team, 48.5 sophomores, 39 juniors and 37.5 seniors, so about 28% of a
/// class gone after its first year, 20% after its second and few later,
/// every reason in. Sizes proposed, not confirmed.
///
/// That total is one decision with two roads. The portal is the road for a
/// cadet who wants to play on elsewhere, and its windows drew him this
/// cycle at `lean x era` (`recruiting::portal_open`, the lean as it stood
/// when the cycle closed, `cycle_lean`, at the cycle's `era`); a cadet
/// still here at fall camp is one those draws passed over. So the chance
/// here is what is left of his total once the portal had its share,
/// `(total - portal) / (1 - portal)`, and his leaving counts once
/// (before 2026-12-21 the portal drew on top of a total that already held
/// every reason to go). A coaching change or a buried backup's lean moves
/// how he goes more than whether; only a portal draw past his whole total
/// leaves nothing here.
pub(crate) fn academy_leave(p: &super::Person, season: i32, cycle_lean: f64, era: f64) -> f64 {
    let total = academy_total(p, season);
    if total == 0.0 {
        return 0.0;
    }
    let portal = (cycle_lean.max(0.0) * era).min(1.0);
    if portal >= total { 0.0 } else { (total - portal) / (1.0 - portal) }
}

/// A cadet's whole chance of leaving his academy over the year that ends
/// at the fall camp of `season`, every road in (the portal's and the
/// resignation's, [`academy_leave`]): his class's total by his call to
/// serve. At that camp he starts his year `season - class_of + 1`; the
/// camp before his third year's classes is the last day he may go owing
/// nothing (`ncaa::service_owed`), so after it the total is 0. The class
/// plan reads the same total for the places a class will open
/// (`recruiting::gone`).
pub(crate) fn academy_total(p: &super::Person, season: i32) -> f64 {
    let base = match season - p.class_of {
        1 => ACADEMY_LEAVE[0],
        y if y == super::ncaa::FREE_YEARS => ACADEMY_LEAVE[1],
        _ => return 0.0,
    };
    base * super::ncaa::leave_weight(p)
}

/// [`academy_leave`]'s total for the typical cadet (`ncaa::leave_weight`
/// 1), after the first year and after the second: the real rosters' 28%
/// and 20%. Until 2026-12-21 they were 0.3 and 0.18 at a call to serve of
/// 0.3, but only boys who apply become cadets and the typical cadet's call
/// is about 0.54, so a class lost about a quarter less than real once the
/// portal no longer made up the rest.
const ACADEMY_LEAVE: [f64; 2] = [0.28, 0.20];

pub(crate) fn develop(w: &mut World, roles: &[(usize, PlayingTime)]) {
    // Each college player gets this season's row in `college_staff` below:
    // the kept lists of rows start again (`kept`).
    w.kept_rows_stale();
    super::coach::set_freedom_norms(w);
    let year = w.year as u64;
    let n = w.people.len();
    let mut role_of: Vec<Option<PlayingTime>> = vec![None; n];
    for &(i, r) in roles {
        role_of[i] = Some(r);
    }
    // A transfer's first depth chart at his new school (trial records, 11.16).
    for (i, p) in w.people.iter_mut().enumerate() {
        if let Some(role) = role_of[i]
            && p.stage == Stage::College
            && let Some(from) = p.transfer_from.take()
            && let Some(c) = p.college
        {
            w.recruiting_log.transfer_seasons.push((w.year, from, role, w.programs[c].division));
            if let Some(log) = w.wlog.as_deref().filter(|_| w.recording) {
                let why = super::wlog::Why::TransferSeason {
                    id: p.player.id,
                    program: c,
                    division: w.programs[c].division,
                    before: from,
                    now: role,
                };
                super::wlog::why::put(log, (w.year, w.today), why);
            }
        }
    }
    // What the players' tools support on average at each level and
    // position (trial 8 finding 3): habits are read against it.
    let mut centres = crate::tendencies::Centres::new();
    for (i, p) in w.people.iter().enumerate() {
        if role_of[i].is_none() {
            continue;
        }
        let level = match p.stage {
            Stage::HighSchool | Stage::PrepSchool => Level::HS,
            Stage::College => division_level(w.programs[p.college.unwrap_or(0)].division),
            _ => continue,
        };
        centres.add(level, p.player.position, &p.player.attributes);
    }
    let seat_staff: Option<(usize, [Option<f64>; super::coach::GROUP_COUNT])> =
        w.seat_school().map(|h| (h, super::coach::Group::ALL.map(|g| w.hs_staff_teaching(h, g))));
    let focus = w.focus_by_person();
    let seat_mine: std::collections::HashSet<usize> = w.seat_roster().iter().copied().collect();
    let defer = !w.options.yearly_growth;
    let open_development = w.open_development();
    let staff_of = |h: usize, g: Group| seat_staff.and_then(|(s, t)| if s == h { t[g as usize] } else { None });
    // Each division's typical room teaching by group and strength head
    // (minor bug 302), over the programs with players.
    let typical = {
        let mut sum = [([0.0; super::coach::GROUP_COUNT], 0.0, 0.0); super::data::DIVISION_COUNT];
        for prog in w.programs.iter().filter(|g| !g.roster.is_empty()) {
            let d = &mut sum[prog.division as usize];
            for g in Group::ALL {
                d.0[g as usize] += room_teaching(prog, &w.coaches, g);
            }
            d.1 += strength_head(prog);
            d.2 += 1.0;
        }
        sum.map(|(t, s, n)| if n > 0.0 { (t.map(|x| x / n), s / n) } else { ([10.0; super::coach::GROUP_COUNT], 10.0) })
    };
    // The world log (R2): each step's why, written as it runs.
    let log = w.wlog.as_deref().filter(|_| w.recording);
    let when = (w.year, w.today);
    // Growth from results: the season ahead plays on the engine (results
    // on) or not, and each player's last season of results closes here.
    let mode = w.options.results;
    // Whose games run on the engine this season: college's, high schools'.
    let plays_on = (w.options.engine_from.is_none_or(|from| w.year >= from), super::hs_year::hs_on_engine(w, w.year));
    let (college_engine, hs_engine) = (mode.on && plays_on.0, mode.on && plays_on.1);
    let closing: super::idmap::IdMap<crate::results::Ledger> = {
        let ids: std::collections::HashSet<u32> =
            role_of.iter().enumerate().filter(|(_, r)| r.is_some()).map(|(i, _)| w.people[i].player.id).collect();
        let all = std::mem::take(&mut w.results.ledgers);
        let mut mine = super::idmap::IdMap::new();
        for (id, l) in all {
            if ids.contains(&id) {
                mine.insert(id, l);
            } else {
                w.results.ledgers.insert(id, l);
            }
        }
        mine
    };
    // Who camp opens without: dismissed, or most of a season still to sit.
    let sits = super::folk::offfield::long_sits(w);
    // The AI staffs' skill projects (the progression update, design items
    // 8 and 13-15), room by room; your own staff's are yours to set.
    let projects = ai_projects(w, &role_of);
    // A project takes the position coach's one-on-one minutes, so the rest
    // of the room gets a little less (design item 8).
    let room_time = room_times(w, &role_of, &projects);
    let news: std::sync::Mutex<Vec<(u32, crate::progression::News)>> = std::sync::Mutex::new(Vec::new());
    // Each player's real injuries since his last step (audit item 1), for
    // a stage whose last season played on the engine.
    let real = [Stage::HighSchool, Stage::College].map(|s| real_hurts(w, s));
    let today = w.today;
    let mut book = std::mem::take(&mut w.training.year_hurt);
    let hurts: Vec<Option<crate::development::YearHurt>> = w
        .people
        .iter()
        .zip(&role_of)
        .map(|(p, r)| {
            let on = match p.stage {
                Stage::HighSchool => real[0],
                Stage::College => real[1],
                _ => false,
            };
            (r.is_some() && on).then(|| book.remove(&p.player.id).unwrap_or_default())
        })
        .collect();
    let rehab_due: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
    // Your men's contexts, kept for their forecasts (`forecast::keep`).
    let kept_ctx: std::sync::Mutex<Vec<(u32, SeasonContext)>> = std::sync::Mutex::new(Vec::new());
    // The support departments' reads (support departments): each program's
    // by priority tier (starters, the rotation, everyone else; academics:
    // the students at risk first), and each high school's trainer.
    let depts = college_depts(w, &role_of);
    let hs_med: Vec<f64> = (0..w.high_schools.len()).map(|h| super::departments::hs_medical(w, h)).collect();
    // Each high school's staff by group and its strength program, read
    // around the typical school's (high school differences lane HS4).
    let hs_reads = {
        let developing: Vec<bool> = role_of.iter().map(|r| r.is_some()).collect();
        super::hs_staff::reads(w, &developing)
    };
    // Each player's bond with the coach who teaches him (coach and player
    // bonds, question 4), read before the step.
    let bond_lift: Vec<f64> = {
        let world: &World = w;
        (0..world.people.len())
            .into_par_iter()
            .map(|i| if role_of[i].is_some() { super::folk::bonds::coachability_lift(world, i) } else { 0.0 })
            .collect()
    };
    // The era of the portal cycle that closes at this fall camp, the one a
    // cadet's portal draws ran at (`academy_leave`).
    let academy_era = {
        let label = year as i32 - 1;
        super::recruiting::era_factor(label, w.changes.rules(label).transfer)
    };
    let (people, schools, programs, coaches) = (&mut w.people, &w.high_schools, &w.programs, &w.coaches);
    let capital = &w.capital;
    people.par_iter_mut().zip(role_of.par_iter()).enumerate().for_each(|(i, (p, role))| {
        let Some(role) = *role else { return };
        // The cycle's lean, kept for a cadet's decision below (`academy_leave`)
        // before the new season clears it.
        let cycle_lean = p.cal.lean;
        p.cal.season_reset();
        // A college part left blank by a write of nothing goes (memory diet).
        p.later.tidy();
        let group = Group::of(p.player.position);
        // His place in his departments' time (support departments).
        let tier = super::departments::tier_of(role);
        let at_risk = usize::from(p.bg.gpa >= AT_RISK_GPA);
        // The unit's style pulls his habits (tendencies topic 3.5): the
        // head coach's, two-thirds of the way against his coordinator's.
        let mut style = None;
        let mut scheme = None;
        let mut physical_coaching = None;
        let mut strength_dev = 0.0;
        let (level, coaching, team_situation) = match p.stage {
            Stage::HighSchool => {
                let s = &schools[p.hs];
                let teach = s.coach.map_or(7.0, |c| coaches[c].teaching(group));
                style = s.coach.map(|c| coaches[c].style());
                // Bigger, richer staffs add position coaches beside the head
                // coach; your own school's are people you can see. An AI
                // school's coordinator on the group's side is a real coach
                // (C37): half the staff's part, or all of it in a room with
                // no coach of its own (lane HS4, `hs_staff::reads`).
                let staff = staff_of(p.hs, group).unwrap_or(hs_reads.staff[p.hs][group as usize]);
                let coaching = 0.6 * teach + 0.4 * staff;
                // The strength program takes the staff's share of the
                // body's coaching, around the typical school's (lane HS4),
                // and the weight room adds its own around the typical one
                // (Capital lane C6, CP33).
                let strength = hs_reads.strength[p.hs];
                let lift = super::capital::hs::physical_lift(capital, p.hs);
                if lift != 0.0 || strength != 0.0 {
                    physical_coaching = Some(coaching + super::hs_staff::STRENGTH_SHARE * strength + lift);
                }
                strength_dev = strength;
                (Level::HS, coaching, (s.resources - 0.5) * 0.1)
            }
            Stage::College => {
                let prog = &programs[p.college.unwrap_or(0)];
                p.college_staff.reserve_exact(1);
                p.college_staff.push((year as i32, prog.id, prog.head_coach, prog.position_coaches[group as usize]));
                let (hc, unit, _) = college_parts(prog, coaches, group);
                let coord = if group.offense() { prog.oc } else { prog.dc };
                let hs = prog.head_coach.map(|c| coaches[c].style());
                let cs = coord.map(|c| coaches[c].style());
                style = match (hs, cs) {
                    (Some(h), Some(c)) => Some(crate::tendencies::Style::blend(&h, &c)),
                    (h, c) => h.or(c),
                };
                scheme = Some((prog.installed.offense(), prog.installed.front()));
                // Strength, speed and conditioning (minor bug 302): the
                // strength staff takes the position coach's share, read
                // around the level's typical room and strength head so the
                // level's average growth stays where it was.
                let (t_pc, _) = typical[prog.division as usize];
                // The strength department's read for him, around the
                // division's typical department (support departments).
                let dep = &depts[p.college.unwrap_or(0)];
                let (s, t_s) = (dep.strength[tier], dep.strength_typ);
                physical_coaching = Some(
                    0.2 * hc
                        + 0.25 * unit
                        + 0.4 * (t_pc[group as usize] + s - t_s)
                        // The weight room, nutrition, sports science and
                        // recovery share out the facilities' part (Capital
                        // lane C2, CP19).
                        + 0.15 * (6.0 + 12.0 * super::capital::rooms::physical(prog)),
                );
                strength_dev = s - t_s;
                (division_level(prog.division), college_coaching(prog, coaches, group), (prog.facilities - 0.5) * 0.15)
            }
            Stage::PrepSchool => (Level::HS, 12.0, 0.05),
            // A mission or a military term (A3): no coaching and no games, a
            // year older; he keeps himself in what shape he can.
            Stage::Away => (Level::SmallCollege, 2.0, 0.0),
            // A U Sports player (SK77): a season at his school, coached
            // about like a small college; a global prospect in his own
            // country's league (proposed, not confirmed).
            Stage::CflPool => (Level::SmallCollege, 10.0, 0.0),
            _ => return,
        };
        let role = if p.stage == Stage::PrepSchool { PlayingTime::Rotation } else { role };
        // Trouble comes on its own night (`folk::offfield`). A season he
        // mostly sits is known here only for a man off the team, or one who
        // still owes half of it or more.
        let trouble = sits.get(&p.player.id).copied();
        let role = if trouble.is_some() { PlayingTime::Backup } else { role };
        // Academics (note 6): an academic redshirt sits his first year; a
        // student short at the spring term's progress check sits the fall
        // (A23, `grades`; summer school has had its chance). Neither uses
        // a season of eligibility.
        let mut academic_sit = false;
        if p.stage == Stage::College && trouble.is_none() {
            let prog = &programs[p.college.unwrap_or(0)];
            // Academic support (section 6 topic 10): the academic center
            // (Capital lane C2, CP19) and the academic staff, the students
            // at risk first (support departments), read as the term grades
            // read it (`grades::support_read`).
            let room = super::capital::rooms::academic(prog);
            let support = super::grades::support_read(room, depts[p.college.unwrap_or(0)].academic[at_risk]);
            if p.academic_redshirt {
                academic_sit = true;
                p.academic_redshirt = false;
            } else if p.cal.spring_ineligible {
                academic_sit = true;
                p.cal.spring_ineligible = false;
            }
            // A transfer sitting out his year under the rules of the day: a
            // year on the clock, practice only, no season of competition.
            if p.cal.transfer_sit {
                academic_sit = true;
                p.cal.transfer_sit = false;
                p.cal.sitting_transfer = true;
            }
            let effort = 0.012 * (p.player.personality.work_ethic - 10.0) + 0.06 * (support - 0.5);
            p.bg.gpa = clamp(p.bg.gpa + effort + p.rng.normal(0.0, 0.1), 0.0, 4.0);
        }
        let role = if academic_sit { PlayingTime::Redshirt } else { role };
        // Last season's real snaps at this level (minor bug 247), as the
        // NFL reads them at camp (`pro::camp`): they decide growth,
        // potential's lean and veteran learning; his depth chart role the
        // rest. A first season at the level, a season after a stand-in
        // year, a planned redshirt or sit-out year, or a kicking spot reads
        // the role alone, and so does a year he sits or is suspended.
        let snaps = reps_read(p.reps.take(), year as i32, p.stage, role, trouble.is_some(), p.player.position);
        // Section 6: his mood and his room's, his strength and medical staff.
        let prog = (p.stage == Stage::College).then(|| &programs[p.college.unwrap_or(0)]);
        let room = match prog {
            Some(g) => g.team_mood,
            // A high school's locker room (Capital lane C6).
            None if p.stage == Stage::HighSchool => super::capital::hs::mood_lift(capital, p.hs) as f32,
            None => 0.0,
        };
        let morale = super::people::morale(p, room);
        let dep = prog.map(|_| &depts[p.college.unwrap_or(0)]);
        let (mut physical, medical) = super::people::support_ctx(
            dep.map(|d| (d.strength[tier], d.medical[tier])),
            if p.stage == Stage::HighSchool { hs_med.get(p.hs).copied().unwrap_or(-0.3) } else { -0.3 },
            &p.player.personality,
        );
        // A high school's strength program reads as a college strength
        // department's does (lane HS4).
        if p.stage == Stage::HighSchool {
            physical += super::hs_staff::STRENGTH_PHYSICAL * strength_dev;
        }
        let ctx = SeasonContext {
            trouble,
            // Taken only where his college part is kept: a high schooler's
            // never is, and taking would make it (memory diet, `stored`).
            adjustment: p.later.stored_mut().and_then(|l| l.pending_dip.take()).unwrap_or(0.0),
            situation: clamp(team_situation + background::situation_push(&p.player, &p.bg), -1.0, 1.0),
            payday: std::mem::take(&mut p.cal.payday),
            style,
            scheme,
            tend_centre: centres.get(level, p.player.position),
            morale,
            physical,
            medical,
            diet: dep.map_or(0.0, |d| d.diet[tier]),
            physical_coaching,
            strength_dev,
            focus: focus.get(&i).map(|x| x.0),
            focus2: focus.get(&i).and_then(|x| x.1),
            seat_plan: seat_mine.contains(&i),
            focus_minutes: p.player.train.focus_minutes(),
            defer,
            snaps,
            results: match p.stage {
                Stage::College if college_engine => Some(mode),
                Stage::HighSchool if hs_engine => Some(mode),
                _ => None,
            },
            hurt: hurts[i].map(|h| hurt_for_step(&mut p.player, h, today)),
            bond: bond_lift[i],
            room_time: room_time[i],
            ..SeasonContext::new(level, clamp(coaching, 1.0, 20.0), role)
        };
        // New cohorts can reach this checkpoint before their first Monday.
        if open_development {
            p.player.learning.get_or_insert_default();
        }
        // Last season's results name its row (growth from results).
        if let Some(l) = closing.get(&p.player.id) {
            crate::results::close(&mut p.player, l);
        }
        let id = p.player.id;
        crate::results::settle_reps(&mut p.player, closing.get(&id));
        // Last year's growth that the calendar never reached lands first
        // (section 6b topic 12), so this row starts where he really is.
        let year_focus = ctx.focus.map(|a| crate::development::Focus::two(a, ctx.focus2, ctx.focus_minutes));
        crate::training::close_year(&mut p.player, year_focus);
        for &c in projects.get(&i).into_iter().flatten() {
            crate::progression::apply(&mut p.player, c);
        }
        let before = (p.player.prog.project(), p.player.prog.body_project());
        if ctx.seat_plan {
            kept_ctx.lock().unwrap().push((p.player.id, ctx));
        }
        let report = develop_season(&mut p.player, &ctx, &mut p.rng);
        if ctx.seat_plan {
            let n = crate::progression::news(before.0, before.1, &p.player, report.project_click);
            if !n.is_empty() {
                let id = p.player.id;
                news.lock().unwrap().extend(n.into_iter().map(|x| (id, x)));
            }
        }
        if ctx.hurt.is_some() && report.rehab_due {
            rehab_due.lock().unwrap().push(p.player.id);
        }
        if let Some(log) = log {
            let staff = match p.stage {
                Stage::College => {
                    let g = &programs[p.college.unwrap_or(0)];
                    let coord = if group.offense() { g.oc } else { g.dc };
                    [g.head_coach, coord, g.position_coaches[group as usize]]
                }
                Stage::HighSchool => [schools[p.hs].coach, None, None],
                _ => [None; 3],
            };
            super::wlog::why::growth(log, when, p.player.id, &ctx, staff, &report);
        }
        // Read and cleared only where his calendar's rest is kept: a
        // high schooler's never is (memory diet, `stored`).
        if let Some(gain) = p.cal.more.stored_mut().and_then(|m| m.spring_gain_ahead.take()) {
            crate::development::open_row_with_spring_step(&mut p.player, gain);
        }
        p.last_role = Some(role);
        if let Some(m) = p.cal.more.stored_mut() {
            m.nil_role = None;
        }
        // The step drew how he would play this season, which is what games on
        // the stand-in are decided by. Games on the engine are really played,
        // so nothing is known yet: his rating over the year stands until they
        // show it (`production::settle`).
        let real = match p.stage {
            Stage::College => plays_on.0,
            Stage::HighSchool => plays_on.1,
            _ => false,
        };
        if let Some(h) = p.player.history.last_mut()
            && real
            && h.performance.is_some()
        {
            h.performance = Some((h.opened() + h.overall) / 2.0).into();
        }
        p.last_performance = p.player.history.last().and_then(|h| h.performance.get()).into();
        p.sit_out = 0.0;
        // JUCO classes: transferable credits and grades build back, or don't.
        if p.stage == Stage::College
            && p.juco
            && programs[p.college.unwrap_or(0)].division == super::data::Division::JUCO
        {
            let effort = (p.player.personality.work_ethic - 10.0) * 0.03 + (p.bg.stability - 10.0) * 0.02;
            p.bg.gpa = clamp(p.bg.gpa + p.rng.range(-0.1, 0.45) + effort, 0.0, 4.0);
        }
        // An academic sit is a year on the clock without a season of
        // competition. A redshirt is decided now; whether the season counts
        // is settled when it ends, by the games he played (the 2018 rule).
        p.cal.academic_sit = academic_sit;
        // Under the five-year model (S11) there are no redshirts: every year
        // on the roster counts, settled January 2. Division III has none
        // either, but a year sat for grades or a transfer stays uncounted.
        let college = (p.stage == Stage::College).then(|| programs[p.college.unwrap_or(0)].division);
        let every = college.is_some_and(|d| super::eligibility::every_year_counts(year as i32, d));
        let five = college.is_some_and(|d| super::eligibility::five_in_five(year as i32, d));
        if five {
            // The season counts for him from today, as every reader of
            // `count_pending` takes it (the class plan, the portal's
            // seasons left, the staff's urgency calls). Left unset, every
            // Division I player's season read as not played from fall camp
            // to January 2 (minor bug 424), so in December the seniors
            // read as having a year left.
            p.cal.count_pending = true;
        } else if p.stage == Stage::College && !academic_sit {
            if role == PlayingTime::Redshirt && !every {
                p.redshirt_used = true;
            } else {
                p.cal.count_pending = true;
            }
        }
        if p.rng.chance(background::quit_chance(&p.player, &p.bg)) {
            let age = p.player.age - 1;
            p.note(format!("Walked away from football at {age}."));
            p.stage = Stage::Done;
        }
        // A cadet on his academy's clock (`eligibility::cadet`) from his
        // first camp there, whatever road brought him onto the roster.
        super::eligibility::mark_cadet(p, programs);
        // A cadet who finds the academy isn't for him goes before his
        // service obligation starts with his third year (`academy_leave`).
        if p.stage == Stage::College
            && let Some(j) = p.college
            && super::ncaa::service_academy(&programs[j])
        {
            let chance = academy_leave(p, year as i32, cycle_lean, academy_era);
            if chance > 0.0 && p.rng.chance(chance) {
                let age = p.player.age - 1;
                p.note(format!("Left {} at {age}, before his service obligation.", programs[j].real_name));
                p.stage = Stage::Done;
            }
        }
    });
    // A healing major injury's rehab loss comes back at his next step.
    for id in rehab_due.into_inner().unwrap() {
        book.insert(id, crate::development::YearHurt { rehab: true, on: today, ..Default::default() });
    }
    w.training.year_hurt = book;
    super::forecast::keep(w, kept_ctx.into_inner().unwrap());
    // Your staff's word on your men's projects (a click, a dead end, one
    // dropped, a body project done), by id so any core count writes the
    // same order.
    let mut news = news.into_inner().unwrap();
    news.sort_by_key(|x| x.0);
    project_notes(w, news);
    // Each closed ledger starts the new season, its reads kept as his past.
    for (id, mut l) in closing {
        l.roll(w.year);
        w.results.ledgers.insert(id, l);
    }
    // Practice counts only in a season his checkpoint has opened (item 16).
    // A college player with no ledger yet (no engine snap before, as a
    // walk-on who never played in high school) opens one here, so his
    // practice counts from his first season.
    if mode.on && mode.practice {
        let year = w.year;
        let ledgers = &mut w.results.ledgers;
        for (p, r) in w.people.iter().zip(&role_of) {
            if r.is_some() && p.stage == Stage::College {
                ledgers.entry(p.player.id).or_insert_with(|| crate::results::Ledger { year, ..Default::default() });
            }
        }
    }
    // The year's college players, for the trouble rate (each case counts on
    // its night, `folk::offfield`).
    for (i, p) in w.people.iter().enumerate() {
        if role_of[i].is_some() && p.player.history.last().is_some_and(|h| h.level.is_college()) {
            w.log.college_rolled += 1;
        }
    }
}

/// A team's strength from its starters as they play this season (over the
/// year, with their form where games run on the stand-in), its preseason
/// strength, and its off-field incidents.
pub(crate) fn team_strength(roster: &[usize], people: &[super::Person]) -> (f64, f64, u32) {
    let (sum, pre, n, incidents) = starters(roster, people);
    if n == 0.0 { (30.0, 30.0, incidents) } else { (sum / n, pre / n, incidents) }
}

/// A roster's starters as they play this season and as they started it,
/// summed, with their count and the roster's off-field incidents.
fn starters(roster: &[usize], people: &[super::Person]) -> (f64, f64, f64, u32) {
    let mut sum = 0.0;
    let mut pre = 0.0;
    let mut n = 0.0;
    let mut incidents = 0;
    for &i in roster {
        let p = &people[i];
        if p.incident {
            incidents += 1;
        }
        if p.last_role != Some(PlayingTime::Starter) || p.player.position.is_specialist() {
            continue;
        }
        let camp = p.player.history.last().map_or(p.player.overall(), |h| h.opened());
        pre += camp;
        sum += p.last_performance.get().unwrap_or(camp);
        n += 1.0;
    }
    (sum, pre, n, incidents)
}

/// Every program's season record so far, with its strength (game
/// management turns talent into wins).
pub(crate) fn college_results(w: &World) -> Vec<TeamResult> {
    let people = &w.people;
    let lineups: Vec<(f64, f64, f64, u32)> = w.programs.par_iter().map(|p| starters(&p.roster, people)).collect();
    // Each division's typical starter, as it plays and as it started, and
    // how many starters its teams field, over the programs that dress a team.
    let mut typical = [(0.0, 0.0, 0.0, 0.0); super::data::DIVISION_COUNT];
    for (p, &(sum, pre, n, _)) in w.programs.iter().zip(&lineups) {
        if n > 0.0 && p.roster.len() >= DRESS {
            let t = &mut typical[p.division as usize];
            *t = (t.0 + sum, t.1 + pre, t.2 + n, t.3 + 1.0);
        }
    }
    w.programs
        .iter()
        .zip(&lineups)
        .map(|(p, &(sum, pre, n, incidents))| {
            let (strength, preseason) = match typical[p.division as usize] {
                // A program short of a team once history is recorded still
                // plays its games (`college::sits_out`): the starters it
                // hasn't got stand in at its division's typical starter, as
                // in a small world, whose sample leaves the lower levels'
                // rosters thin (their other men aren't drawn), or a team
                // short of men. Before recorded history such a program sits.
                (all, all_pre, count, teams)
                    if w.recording && p.roster.len() < DRESS && teams > 0.0 && n < count / teams =>
                {
                    let lineup = count / teams;
                    let fill = lineup - n;
                    ((sum + fill * all / count) / lineup, (pre + fill * all_pre / count) / lineup)
                }
                _ if n == 0.0 => (30.0, 30.0),
                _ => (sum / n, pre / n),
            };
            let gm = p.head_coach.map_or(0.0, |c| (w.coaches[c].ability().game_management - 10.0) * 0.12);
            TeamResult {
                strength: strength + gm,
                preseason: preseason + gm,
                incidents,
                roster: p.roster.len() as u32,
                ..Default::default()
            }
        })
        .collect()
}

/// The men a college team needs to dress (22: one side of the ball each).
pub(crate) const DRESS: usize = 22;

/// Trial tooling: each FBS starting lineup by position, rated as `strength`
/// rates it, with depth, experience, kicker and the coordinators' calling.
pub(crate) fn record_lineups(w: &mut World) {
    if !(w.options.keep_game_log && w.recording) {
        return;
    }
    for p in w.programs.iter().filter(|p| p.division == Division::FBS) {
        let mut sum = [0.0; POSITION_COUNT];
        let mut n = [0u32; POSITION_COUNT];
        for &i in &p.roster {
            let q = &w.people[i];
            if q.last_role != Some(PlayingTime::Starter) {
                continue;
            }
            let h = q.player.history.last();
            let v = q.last_performance.get().unwrap_or_else(|| h.map_or(q.player.overall(), |h| h.overall_start));
            sum[q.player.position.index()] += v;
            n[q.player.position.index()] += 1;
        }
        w.game_log.lineups.insert((w.year, p.id), (sum, n));
        let mut rot = (0.0_f64, 0.0_f64);
        let mut exp = (0.0_f64, 0.0_f64);
        let mut kick = 0.0_f64;
        for &i in &p.roster {
            let q = &w.people[i];
            let h = q.player.history.last();
            let v = q.last_performance.get().unwrap_or_else(|| h.map_or(q.player.overall(), |h| h.overall_start));
            match q.last_role {
                Some(PlayingTime::Rotation) => rot = (rot.0 + v, rot.1 + 1.0),
                Some(PlayingTime::Starter) => {
                    exp = (exp.0 + q.college_seasons as f64 + q.cal.count_pending as u32 as f64, exp.1 + 1.0);
                    if q.player.position == Position::K {
                        kick = v;
                    }
                }
                _ => {}
            }
        }
        let call = |c: Option<usize>, off: bool| {
            play_caller(w, c, p.head_coach, off).map_or(0.0, |c| {
                let a = w.coaches[c].ability();
                0.6 * a.scheme + 0.4 * a.game_management
            })
        };
        w.game_log.extras.insert(
            (w.year, p.id),
            [rot.0 / rot.1.max(1.0), rot.1, exp.0 / exp.1.max(1.0), kick, call(p.oc, true), call(p.dc, false)],
        );
    }
}

/// How much a gap in starters' average rating decides a college game, on
/// the stand-in (a world played without the match engine) and in the reads
/// that weigh a game before it is played. At 2.5 a team 5 points better wins
/// about 7 in 8. Sized on real FBS records (CFBD 2014-2023: teams' win shares
/// spread 0.214 apart, 20.3% of seasons with 10 wins or more): at the old 3.5
/// the seed 677 stand-in world's spread 0.196 with 13.4% at 10 wins, at 2.5
/// 0.214 with 16.7%. The engine's own worlds sit at real (seeds 421, 431 and
/// 451: 0.215-0.219, 18.6-19.4%). Proposed, not confirmed.
pub(crate) const COLLEGE_SPREAD: f64 = 2.5;

pub(crate) fn win_chance(a: f64, b: f64, spread: f64, home: f64) -> f64 {
    1.0 / (1.0 + (-(a - b + home) / spread).same_exp())
}

/// Level ratings for the season just played (note 8): "89 among seniors".
/// High schoolers are ranked against their class (`season_group`), college
/// players on the FBS scale (FCS and small-college tape discounted), as in
/// `level_rating`.
pub(crate) fn attach_level_ratings(w: &mut World) {
    use crate::level_rating::{
        LevelGroup, LevelScale, Pool, PositionAligner, ScaleHistory, SeasonAnchors, level_group, level_rating,
        pooled_level_scale, season_anchors, sets_level_scale,
    };
    use std::collections::HashMap;
    type Scales = HashMap<LevelGroup, (LevelScale, PositionAligner)>;
    // This season's anchors per group, then each group's scale pooled with
    // its last four seasons (`SCALE_SEASONS`): a loaded year shows more 90s.
    let build = |at_end: bool| -> HashMap<LevelGroup, (SeasonAnchors, PositionAligner)> {
        let mut groups: HashMap<LevelGroup, Vec<(Position, f64)>> = HashMap::new();
        for p in w.people.iter() {
            let Some(s) = p.player.history.last() else { continue };
            if s.age + 1 != p.player.age || !sets_level_scale(s.level) {
                continue;
            }
            if let Some(key) = season_group(p, s) {
                groups
                    .entry(key)
                    .or_default()
                    .push((p.player.position, if at_end { s.overall } else { s.overall_start }));
            }
        }
        groups
            .into_par_iter()
            .map(|(key, samples)| {
                let align = PositionAligner::new(&samples);
                let aligned: Vec<f64> = samples.iter().map(|&(pos, x)| align.align(pos, x)).collect();
                let pool = if key == LevelGroup::College { Pool::College } else { Pool::HS };
                (key, (season_anchors(&aligned, pool, w.options.scale), align))
            })
            .collect()
    };
    let mut start_now = build(false);
    let mut end_now = build(true);
    let mut keys: Vec<LevelGroup> = start_now.keys().chain(end_now.keys()).copied().collect();
    // High school by age, then college.
    keys.sort_unstable();
    keys.dedup();
    let (mut start, mut end): (Scales, Scales) = (HashMap::new(), HashMap::new());
    for key in keys {
        let (a_start, align_start) = start_now.remove(&key).unwrap_or_else(|| (Vec::new(), PositionAligner::new(&[])));
        let (a_end, align_end) = end_now.remove(&key).unwrap_or_else(|| (Vec::new(), PositionAligner::new(&[])));
        let i = match w.level_scales.iter().position(|h| h.group == key) {
            Some(i) => i,
            None => {
                w.level_scales.push(ScaleHistory { group: key, start: Vec::new(), end: Vec::new(), align: None });
                w.level_scales.len() - 1
            }
        };
        let h = &mut w.level_scales[i];
        h.push(a_start, a_end);
        h.align = Some(align_end.clone());
        start.insert(key, (pooled_level_scale(&h.start), align_start));
        end.insert(key, (pooled_level_scale(&h.end), align_end));
    }
    w.people.par_iter_mut().for_each(|p| {
        let pos = p.player.position;
        let age_now = p.player.age;
        let off = p.years_off_class();
        let Some(s) = p.player.history.last_mut() else { return };
        if s.age + 1 != age_now {
            return;
        }
        let discount = match s.level {
            Level::FCS => 1.0,
            Level::SmallCollege => 5.0,
            _ => 0.0,
        };
        // A high schooler is rated against his class, not his age (minor
        // bug 52: a held-back senior is 18 like no on-time senior).
        let key = level_group(s.level, if s.level == Level::HS { (s.age as i32 - off).max(0) as u32 } else { s.age });
        let level = s.level;
        let rate = |scales: &Scales, ovr: f64| {
            let g = key.and_then(|k| scales.get(&k));
            let x = g.map_or(ovr, |(_, a)| a.align(pos, ovr - discount));
            level_rating(x, level, g.map(|g| &g.0))
        };
        s.level_rating = Some(rate(&start, s.overall_start));
        s.level_rating_end = Some(rate(&end, s.overall));
    });
}

/// A season's age as his class counts it: a high schooler held back a year
/// is rated with his class (minor bug 52).
fn class_age(p: &super::Person, s: &crate::player::SeasonRecord) -> u32 {
    if s.level == Level::HS { (s.age as i32 - p.years_off_class()).max(0) as u32 } else { s.age }
}

/// The group a season is rated in: a high schooler with his class, not his
/// age (minor bug 52), every college player together, a pro in none. The
/// world's ratings, the badge and its hover all group by this.
pub fn season_group(p: &super::Person, s: &crate::player::SeasonRecord) -> Option<crate::level_rating::LevelGroup> {
    crate::level_rating::level_group(s.level, class_age(p, s))
}

/// The level badge from a read of his overall (minor bugs 49-52): the read
/// placed on the scale of the group his season `k` rated him in, the way
/// the true ratings are placed (his position aligned, a small school's
/// discount), with where it stands ("89 among seniors", "73 among FBS
/// players"; sanity check O3). None for a pro or a group with no scale yet.
pub fn level_from_read(w: &World, i: usize, k: usize, centre: f64) -> Option<crate::level_rating::Standing> {
    use crate::level_rating::{Standing, level_rating, pooled_level_scale};
    let p = w.people.get(i)?;
    let s = p.player.history.get(k)?;
    if s.level == Level::NFL {
        return None;
    }
    let key = season_group(p, s)?;
    let h = w.level_scales.iter().find(|h| h.group == key)?;
    let scale = pooled_level_scale(&h.end);
    if scale.points.is_empty() {
        return None;
    }
    let discount = match s.level {
        Level::FCS => 1.0,
        Level::SmallCollege => 5.0,
        _ => 0.0,
    };
    let x = h.align.as_ref().map_or(centre - discount, |a| a.align(p.player.position, centre - discount));
    Some(Standing { rating: level_rating(x, s.level, Some(&scale)), group: key })
}

/// The pool a season's badge is read against, for its marks.
pub fn level_pool(level: Level) -> Option<crate::level_rating::Pool> {
    match level {
        Level::NFL => None,
        Level::HS => Some(crate::level_rating::Pool::HS),
        _ => Some(crate::level_rating::Pool::College),
    }
}

/// About the snaps of a full college season as a starter on one side of the
/// ball: experience counts in these, so a backup's garbage-time snaps add up
/// slowly (proposed, not confirmed).
pub(crate) const SEASON_SNAPS: u32 = 750;

/// A play caller from the coach who calls (S4: he runs a system he knows
/// less well worse; plays and tactics topic 6.2: his four calling skills).
/// None calls at a middling 9.
pub(crate) fn coach_caller(w: &World, who: Option<usize>, slot: usize) -> Caller {
    let a = who.map(|c| *w.coaches[c].ability());
    let temper = who.map_or(10.0, |c| w.coaches[c].personality.ambition);
    let know = who.map_or(0.8, |c| w.coaches[c].systems.know[slot]);
    // His four calling skills (plays and tactics topic 6.2): reading
    // leans on scheme, situational on game management, creativity is
    // scheme with more of his own spread; nerve from ambition (proposed,
    // not confirmed).
    let id = who.unwrap_or(usize::MAX) as u64;
    let spread = |k: u64, sd: f64| if who.is_some() { sd * key_normal(k, id) } else { 0.0 };
    let fit = 0.7 + 0.3 * know;
    let base = a.map_or(9.0, |a| 0.6 * a.scheme + 0.4 * a.game_management);
    let (shift, adaptation) = your_calls(w, who, base, a.map_or(9.0, |a| a.game_management));
    let reading =
        a.map_or(9.0, |a| clamp(0.7 * a.scheme + 0.3 * a.game_management + spread(0x5EAD, 2.0) + shift, 1.0, 20.0));
    let situational =
        a.map_or(9.0, |a| clamp(0.7 * a.game_management + 0.3 * a.scheme + spread(0x517A, 2.0) + shift, 1.0, 20.0));
    let creativity = a.map_or(9.0, |a| clamp(a.scheme + spread(0xC4EA, 3.0) + shift, 1.0, 20.0));
    let nerve = clamp(0.04 * (temper - 10.0) + spread(0x4E4E, 0.4), -1.0, 1.0);
    Caller {
        skill: (base + shift) * fit,
        adaptation,
        aggressiveness: temper,
        reading: reading * fit,
        situational,
        creativity: creativity * fit,
        nerve,
    }
}

/// A head coach's boldness on his own decisions (`Staff::bold`), as his
/// play caller's is read: his ambition, and his nerve under pressure.
pub(crate) fn coach_bold(w: &World, c: usize) -> crate::game::roster::Bold {
    let ambition = w.coaches[c].personality.ambition;
    let nerve = clamp(0.04 * (ambition - 10.0) + 0.4 * key_normal(0x4E4E, c as u64), -1.0, 1.0);
    crate::game::roster::Bold { aggressiveness: ambition, nerve }
}

/// Who calls a side's plays (plays and tactics topic 6.1): its coordinator,
/// or the head coach without one; the head coach when he calls that side
/// himself: you as you chose, an AI one as he settled it (`staff::calls`).
/// As a coordinator you call your own side.
pub(crate) fn play_caller(w: &World, coordinator: Option<usize>, head: Option<usize>, offense: bool) -> Option<usize> {
    // You out on your doctor's orders call nothing (coach life CL1).
    let here = |c: &usize| !super::folk::you::away(w, *c);
    let (coordinator, head) = (coordinator.filter(here), head.filter(here));
    let yours = head.and_then(|h| w.coaches[h].yours);
    match yours {
        Some(y) if (if offense { y.calls_offense } else { y.calls_defense }) => head,
        None if !coordinator.is_some_and(|c| super::front_office::market::is_you(w, c))
            && head.is_some_and(|h| super::staff::calls::side(w, h) == Some(offense)) =>
        {
            head
        }
        _ => coordinator.or(head),
    }
}

/// Your own play calling and in-game adaptation (people topic 15) when you
/// call the plays: they take the place of what an AI coach's scheme and
/// game management give, and his four calling skills move with your
/// rating, each by the same amount. Returns the shift and the adaptation.
pub(crate) fn your_calls(w: &World, who: Option<usize>, base: f64, adaptation: f64) -> (f64, f64) {
    match who.and_then(|c| w.coaches[c].yours) {
        Some(y) => (y.play_calling - base, y.adaptation),
        None => (0.0, adaptation),
    }
}

/// A college team for the match engine: its players and its staff's calling.
/// The systems are the ones the staff installed this spring (S3); each man
/// knows the playbook by his years in it (`playbook::years`, S5).
/// How a player comes into a game (dialogue D4): his mood, and how much
/// he believes the head coach on his sideline: his own trust in him at
/// every team, yours and the AI's alike (people gap 6), as the camp read
/// and the season keep it (`people::read`, `folk::season_mood`). A coach
/// his trust isn't about (an interim, a new man since camp, a transfer's
/// old coach) gets the fresh trust of a man he has just met. Your own
/// players' trust is in you, whoever stands in on the sideline.
pub(crate) fn game_mind(p: &super::Person, seat: bool, head: Option<usize>) -> (f32, f32) {
    let belief =
        if seat || head.is_some_and(|c| p.trust_in == c as u32) { p.trust } else { super::people::fresh_trust(p) };
    (p.mood, belief)
}

/// His bond with the head coach on the sideline in a game (coach and
/// player bonds, section 7): instructions followed more often
/// (`GamePlayer::bond`) and a talk landing harder, the ear's 0.3 x
/// closeness through his belief (the talk reads 0.75 x belief).
pub(crate) fn bond_mind(w: &World, id: u32, head: Option<usize>, g: &mut GamePlayer) {
    let close = super::folk::bonds::close(w, id, head);
    if close > 0.0 {
        g.bond = close;
        g.belief = (g.belief + 0.4 * close).min(1.0);
    }
}

pub(crate) fn game_team(w: &World, prog: &super::program::Program) -> Option<GameTeam> {
    let inst = prog.installed;
    // The coach on the sideline: an interim after his head coach left in
    // season (the Jan 1 start; part B 45), else the head coach, unless he is
    // you out on your doctor's orders (coach life CL1).
    let head =
        super::folk::you::head_for(w, super::coach::Employer::College(prog.id), prog.sideline.or(prog.head_coach));
    let seat = w.seat_program(prog.id);
    // What the playbook leans on (plays and tactics topic 4): families the
    // team runs a lot get the reps, the rest are known less well. Its own
    // tape says which; with none yet every family counts the same.
    let fam = prog.film.families();
    let fam_top = |off: bool| {
        let r = if off { 0..Family::Front as usize } else { Family::Front as usize..FAMILY_COUNT };
        fam[r].iter().copied().fold(0.0, f64::max)
    };
    let (top_off, top_def) = (fam_top(true), fam_top(false));
    let has_film = prog.film.off_snaps >= 40.0;
    let players: Vec<GamePlayer> = prog
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| p.stage == Stage::College && !super::folk::rules::sitting(w, p.player.id, w.today))
        .map(|p| {
            // His years in this playbook (`playbook::years`: his years on
            // the roster, the years before a new staff's playbook or a new
            // system at what carried over), this season counting as one.
            let experience = p.college_snaps as f64 / SEASON_SNAPS as f64;
            let know = super::playbook::known(super::playbook::years(w, p, w.year), 1.0, 0.78, 0.05, 0.95);
            let mut g = GamePlayer::from_player(&p.player, know, experience);
            (g.mood, g.belief) = game_mind(p, seat, head);
            bond_mind(w, p.player.id, head, &mut g);
            // Per family: reps by how much the playbook uses it, and the
            // understanding a sharp player builds faster (topic 4.2, 4.4;
            // proposed, not confirmed).
            let iq = 0.5 * (p.player.attributes.get(Attr::FootballIq) + p.player.attributes.get(Attr::PlayRecognition));
            let mind = clamp(0.92 + 0.08 * (iq - 60.0) / 25.0, 0.82, 1.04);
            for f in Family::ALL {
                let (use_, top) = if f.offense() { (fam[f as usize], top_off) } else { (fam[f as usize], top_def) };
                let reps = if has_film && top > 0.0 { 0.78 + 0.22 * clamp(use_ / top, 0.0, 1.0).sqrt() } else { 0.92 };
                g.know[f as usize] = clamp(know * reps * mind, 0.0, 1.0) as f32;
            }
            g
        })
        .collect();
    if players.len() < 30 {
        return None;
    }
    // Line chemistry (topic 4.9): the share of the five most experienced
    // linemen who started up front here last season (proposed, not
    // confirmed).
    let mut line: Vec<&super::Person> = prog
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| p.stage == Stage::College && matches!(p.player.position, Position::OT | Position::IOL))
        .collect();
    line.sort_by_key(|p| std::cmp::Reverse(p.college_snaps));
    let back = line
        .iter()
        .take(5)
        .filter(|p| p.last_snaps >= 350 && p.college_staff.last().is_some_and(|s| s.1 == prog.id && s.0 == w.year - 1))
        .count();
    let line_chem = 0.25 + 0.15 * back as f64;
    let ab = |c: Option<usize>| c.map(|c| *w.coaches[c].ability());
    let hc = ab(head);
    // A caller runs a system he knows less well worse (S4): his calling
    // skill scales with what he knows of the installed system.
    let caller = |c: Option<usize>, slot: usize| coach_caller(w, c.or(head), slot);
    let (oc_call, dc_call) = (play_caller(w, prog.oc, head, true), play_caller(w, prog.dc, head, false));
    // Film study (topic 5.1): the coordinators' eye and the quality-control
    // staff a budget buys (proposed, not confirmed).
    let eye = |c: Option<usize>| ab(c.or(head)).map_or(9.0, |a| a.scheme);
    // The film rooms stand where the facilities did (Capital lane C2); the
    // analysts and quality control do the budget's part around the
    // division's typical staff (support departments).
    let film_study = clamp(
        0.35 * (eye(prog.oc) + eye(prog.dc))
            + 7.0 * super::capital::rooms::film(prog) * super::departments::film_budget(w, prog.id),
        1.0,
        20.0,
    );
    let dc = dc_call;
    // The install (T6.2): the staff sizes the weekly plan to what its
    // players can absorb; a poor staff misjudges it, an aggressive one puts
    // in more (proposed, not confirmed).
    let aware = players.iter().map(|p| p.a(Attr::FootballIq)).sum::<f64>() / players.len().max(1) as f64;
    let install = {
        let oc = caller(oc_call, inst.slot(super::systems::Kind::Offense));
        let who = oc_call.unwrap_or(usize::MAX) as u64;
        let miss = 0.15 * (1.0 - oc.skill / 20.0).max(0.0) * key_normal(0x1257 ^ w.year as u64, who);
        // The film rooms put a little more of the plan in (Capital lane C2).
        clamp(
            crate::game::roster::absorb(aware)
                + miss
                + 0.01 * (oc.aggressiveness - 10.0)
                + super::capital::rooms::install_lift(prog),
            0.35,
            1.0,
        )
    };
    let mut team = GameTeam::new(
        prog.real_name.clone(),
        players,
        GameStaff {
            offense: caller(oc_call, inst.slot(super::systems::Kind::Offense)),
            defense: caller(dc_call, inst.slot(super::systems::Kind::Shell)),
            game_management: hc.map_or(9.0, |a| a.game_management),
            strictness: hc.map_or(10.0, |a| a.discipline),
            off_scheme: inst.offense(),
            front: inst.front(),
            shell: inst.shell(),
            playbook: 1.0,
            sportsmanship: head.map_or(10.0, |c| w.coaches[c].sportsmanship),
            // His own habits, kept for his career (S8; the nickel habit's
            // spread and the dime's are sized on how far real NFL defenses
            // differ, `calling::PACKAGE_HABIT`).
            nickel: dc.map_or(crate::game::roster::NICKEL_TYPICAL, |c| {
                crate::game::roster::nickel_habit(key_normal(0x41C8, c as u64))
            }),
            dime: dc.map_or(0.0, |c| key_normal(0x41C9, c as u64)),
            // The play caller's habit with tight ends.
            tight: oc_call.map_or(0.0, |c| key_normal(0x41CB, c as u64)),
            // And his tempo.
            tempo: oc_call.map_or(0.0, super::guide::tempo),
            // The head coach's kickoff habit, kept for his career.
            kick_lean: head.map_or(0.0, |c| key_normal(0x41CA, c as u64)),
            // How his staff plays the option, when it runs it.
            option: super::option_staff::mix(w, prog),
            year: w.year,
            film_study,
            install,
            style: head.map_or_else(Default::default, |c| w.coaches[c].style()),
            guide: Default::default(),
            motivation: hc.map_or(10.0, |a| a.motivation),
            temper: head.map_or(10.0, |c| w.coaches[c].personality.temper),
            head: head.map(|c| coach_bold(w, c)),
        },
    );
    // The head coach's guidelines (update 2, G2).
    let g = super::guide::program_guidelines(w, prog);
    super::guide::apply(w, &mut team, g, oc_call.or(head), dc_call.or(head));
    team.give_orders(division_level(prog.division));
    // Your chart and your week's plan; the interim's games are his staff's.
    if w.seat_program(prog.id) && w.seat_interim().is_none() {
        team.order = w.seat_order();
        crate::training::seat::prepare(w, &mut team);
    }
    team.film = prog.film.clone();
    team.line_chem = line_chem;
    // His strength staff's guard on muscle strains and backs (minor bug 303)
    // with the sports scientists' (support departments, question 5). The
    // sports science lab's guard on top (Capital lane C2, CP17).
    let lab = prog.campus.level(super::capital::rooms::Room::SportsScience);
    let guard = (super::departments::game_guard(w, super::people::Who::Prog(prog.id), lab)
        * super::capital::rooms::soft_tissue_guard(prog)) as f32;
    team.players.iter_mut().for_each(|g| g.soft = guard);
    // The sideline's trainers and team doctors (the sideline's call).
    team.medical = super::departments::sideline(w, super::people::Who::Prog(prog.id)) as f32;
    super::chemistry::apply(w, &mut team, super::chemistry::Unit::College);
    team.novelty = super::trends::team_novelty(w, prog.division, &prog.film);
    // His division's own typical men this season (realism audit, the run
    // lean), once the season has worked them out.
    team.league = w.college.as_ref().and_then(|c| super::college::league_of(w, c, prog.id));
    // The man who took the quarterback's job after a benching.
    super::qb_job::apply(w, super::stories::TeamKey::College(prog.id as u32), &mut team);
    Some(team)
}

/// What a head coach brings into a game besides his team (dynasty item 3):
/// the programs that fired him. Whether his job is on the line is his seat
/// on the day (`staff::hot_seat`), read in `game_context`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct CoachContext {
    pub fired_by: Vec<usize>,
}

pub(crate) fn coach_context(w: &World, prog: &super::program::Program) -> CoachContext {
    use super::coach::Employer;
    let Some(c) = prog.head_coach.map(|c| &w.coaches[c]) else { return CoachContext::default() };
    let fired_by = c
        .history
        .iter()
        .filter(|s| s.ended.starts_with("fired"))
        .filter_map(|s| if let Employer::College(p) = s.employer { Some(p) } else { None })
        .collect();
    CoachContext { fired_by }
}

/// The situation pushes for one side of one game (proposed, not confirmed):
/// a contender in the playoff race, a grudge against the program that fired
/// him, a job on the line, a winning season in reach.
pub(crate) fn game_context(
    w: &World,
    coaches: &[CoachContext],
    division: Division,
    results: &[TeamResult],
    me: usize,
    opp: usize,
) -> crate::game::garbage::Context {
    let r = &results[me];
    let c = coaches.get(me).cloned().unwrap_or_default();
    crate::game::garbage::Context {
        race: division == Division::FBS && r.games() >= 4 && r.losses <= 1,
        grudge: c.fired_by.contains(&opp),
        hot_seat: super::staff::hot_seat::program_on(w, me),
        bowl_push: r.games() >= 7 && (4..=5).contains(&r.wins),
    }
}
