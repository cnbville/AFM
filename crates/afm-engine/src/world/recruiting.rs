//! Moving players through the world: high school transfers and powerhouse
//! pulls (topic 2), exposure and recruiting (topics 4 and 5), JUCO and prep
//! school (topic 6, 1.6), the draft, the transfer portal, tampering and NIL
//! (topic 8).

use crate::calendar::date_text;
use crate::same::Same;
use rayon::prelude::*;

use super::background::Decider;
use super::data::{DIVISION_COUNT, Division};
use super::family_say::{Side, View};
use super::folk::persona::mind_player::Call as MindCall;
use super::front_office as fo;
use super::news::count;
use super::program::{Admit, GradeCat, Program, record_impact};
use super::season::{key_normal, key_uniform};
use super::{Alumnus, CommitTiming, Person, Stage, World, division_level, geo};
use crate::calendar::{Date, Event, Kind, Level as CalLevel, Loudness, Moment, Period};
use crate::career::{PIPELINE, Step};
use crate::player::{Level, PlayingTime};
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::{Rng, clamp};
use crate::scouting::{ScoutOptions, scout_player};

pub(crate) mod portal_files;

// --- High school transfers ----------------------------------------------------------

/// The summer's high school transfers: the boarding academies' classes
/// (bug 126), then every boy's own reasons (HS3, `hs_transfer::summer`): a
/// stronger program's pull by his standing (topic 2: exposure, coaching, a
/// better shot at a big offer, an NIL perk; loyalty, family ties, cost, a
/// crowded room and a strong local coach hold him back), a starter ahead of
/// him, his coach's leaving, trouble and a rough home; then homesick
/// boarders and reclassifying. Each state's transfer rule decides whether
/// he sits. Family moves change schools in February (`hs_transfer::family_moves`).
pub(crate) fn high_school_transfers(w: &mut World) {
    let year = w.year;
    w.rebuild_rosters();
    // Standouts by state: rising sophomores to seniors in the top 3% of their age.
    let mut by_state: Vec<Vec<usize>> = vec![Vec::new(); 51];
    // Found on all cores, then listed in person order (world speed lane).
    let found: Vec<(usize, usize)> = w
        .people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter(|(_, p)| p.stage == Stage::HighSchool && (15..=17).contains(&p.school_age()))
        .map(|(i, p)| (p.home_state, i))
        .collect();
    for (s, i) in found {
        by_state[s].push(i);
    }
    let mut moves: Vec<(usize, usize, bool, bool)> = Vec::new();
    // The private powers' hunts this year (SK67): player id to school.
    let hunted: std::collections::HashMap<u32, usize> = w
        .hunt
        .ai
        .iter()
        .filter(|h| h.level == super::hunt::ai::SCHOOL && h.open())
        .map(|h| (h.id, h.team as usize))
        .collect();
    // The boarding academies fill their own classes first (bug 126).
    let mut taken: std::collections::HashSet<usize> = std::collections::HashSet::new();
    boarding_intake(w, &by_state, &hunted, &mut taken, &mut moves, 15..=17);
    // Every other boy's reasons (HS3, `hs_transfer`): a stronger
    // program, a starter ahead of him, his coach, trouble, a rough home.
    let summer = super::hs_transfer::summer(w, &by_state, &hunted, &taken);
    // A kid moved today settles in before anything else moves him.
    let moved: std::collections::HashSet<usize> = moves.iter().map(|m| m.0).chain(summer.iter().map(|m| m.i)).collect();
    // The academies' boarders (the rest move in `hs_transfer::apply`).
    for (i, t, _, national) in moves {
        let from_name = w.school_name(w.people[i].hs).to_string();
        let to_name = w.school_name(t).to_string();
        let st = w.high_schools[t].state;
        let rule = w.states[st].transfer;
        let kind = if w.high_schools[t].is_powerhouse() { "powerhouse " } else { "" };
        let p = &w.people[i];
        // An out-of-state boarder is a new enrollee, not a transfer inside
        // the state; he keeps his home state.
        let sit = if national || (rule.free_once && p.hs_transfers == 0) { 0.0 } else { rule.sit_out };
        let age = p.player.age;
        let sat = if sit > 0.0 {
            format!(" and had to sit out part of the season under {}'s transfer rule", w.states[st].code)
        } else {
            String::new()
        };
        w.people[i].note(format!("At {age} he left home to board at {to_name}."));
        super::hs_transfer::enroll(
            w,
            i,
            t,
            sit,
            format!("At {age} he transferred from {from_name} to {kind}{to_name}{sat}."),
        );
    }
    super::hs_transfer::apply(w, summer);
    // Boarding away from home costs homesick kids (topic 4): one who wants
    // to be near home may go back after a year (proposed, not confirmed: up
    // to 30% a year for the most homesick, and more in a year with bad
    // news from home or a homesick spell).
    // The boarders found on all cores: each one's own move changes no one
    // else's place on the list (world speed lane).
    let boarders: Vec<usize> = (0..w.people.len())
        .into_par_iter()
        .with_min_len(4096)
        .filter(|&i| {
            let p = &w.people[i];
            !(p.stage != Stage::HighSchool
                || p.school_age() > 17
                || !boarding(&w.high_schools[p.hs])
                || moved.contains(&i))
        })
        .collect();
    for i in boarders {
        let p = &w.people[i];
        let homesick = clamp((p.family.own_wants.close_to_home - 0.12) * 2.5, 0.0, 0.3) + p.bg.news.home_pull();
        if p.home_state == w.high_schools[p.hs].state || !w.rng.chance(homesick) {
            continue;
        }
        let home = p.home_state;
        let options: Vec<usize> = w.states[home].schools.clone();
        if options.is_empty() {
            continue;
        }
        let t = options[w.rng.int(0, options.len() as i32 - 1) as usize];
        let from_name = w.school_name(p.hs).to_string();
        let to_name = w.school_name(t).to_string();
        let age = p.player.age;
        let line = format!("Homesick at {age}, he left {from_name} and came home to play for {to_name}.");
        super::hs_transfer::enroll(w, i, t, 0.0, line);
    }
    // Reclassifying: a few repeat a year or finish early to time their
    // college entry. Each on his own stream, so on all cores.
    w.people.par_iter_mut().with_min_len(4096).for_each(|p| {
        if p.stage != Stage::HighSchool || p.school_age() != 16 {
            return;
        }
        let r = p.rng.next();
        if r < 0.004 && p.player.overall() > 52.0 {
            p.class_of -= 1;
            p.note("Reclassified to graduate a year early.");
        } else if r > 0.995 && p.years_off_class() <= 0 {
            // Never twice: a boy already a year old for his class stays put.
            p.class_of += 1;
            p.note("Reclassified to repeat a year of high school.");
        }
    });
    // Schools and classes moved above: the talent rows read them again.
    w.kept_talents_stale();
    let _ = year;
}

/// How much sitting out keeps a standout home (Ground GR21; proposed, not
/// confirmed): a full year's sit-out cuts the pull of a move by 60%, half a
/// season's by 30%.
pub const SIT_WEIGHT: f64 = 0.6;

/// The chance a family moves into the new school's district so their son
/// plays at once, when the state's rule would sit him (Ground GR21; proposed,
/// not confirmed): 10% for a family with nothing to 60% for the richest.
pub fn move_in_chance(money: f64) -> f64 {
    clamp(0.1 + 0.5 * money, 0.0, 0.6)
}

/// Places a boarding academy fills in each class, and the miles at which a
/// parent who wants his son near home counts the distance in full (bug 126;
/// both proposed, not confirmed). IMG's football program holds about 100
/// high schoolers over four grades: freshmen on class day
/// (`boarding_freshmen`), the older grades' open places each June.
const BOARDING_CLASS: usize = 25;
const BOARDING_MILES: f64 = 800.0;

/// A boarding academy's own recruiting (bug 126): it has no neighbourhood,
/// so its staff read the standouts of every state (the top 3% of each age,
/// not already at a powerhouse) and offer their open places best first,
/// each with aid. The family decides on the usual pulls; family money still
/// counts, and so does the distance for a parent sending a 15-year-old away.
/// Keyed draws only, so the world's stream doesn't move.
fn boarding_intake(
    w: &World,
    by_state: &[Vec<usize>],
    hunted: &std::collections::HashMap<u32, usize>,
    taken: &mut std::collections::HashSet<usize>,
    moves: &mut Vec<(usize, usize, bool, bool)>,
    ages: std::ops::RangeInclusive<u32>,
) {
    let academies: Vec<usize> = w.high_schools.iter().filter(|h| boarding(h)).map(|h| h.id).collect();
    if academies.is_empty() {
        return;
    }
    let seed = w.options.seed as u64 ^ 0xB0A2_0000 ^ ((w.year as u64) << 32);
    // The board by school age: every state's standouts of that age.
    // Each state's standouts found on all cores, then boarded in state
    // order (world speed lane).
    let per_state: Vec<Vec<Vec<usize>>> = by_state
        .par_iter()
        .map(|list| {
            ages.clone()
                .map(|age| {
                    let mut ovr: Vec<f64> = list
                        .iter()
                        .filter(|&&i| w.people[i].school_age() == age)
                        .map(|&i| w.people[i].player.overall())
                        .collect();
                    if ovr.is_empty() {
                        return Vec::new();
                    }
                    ovr.sort_by(|a, b| b.same_cmp(a));
                    let bar = ovr[(ovr.len() as f64 * 0.03) as usize];
                    list.iter()
                        .copied()
                        .filter(|&i| {
                            let p = &w.people[i];
                            let cur = &w.high_schools[p.hs];
                            p.school_age() == age && p.player.overall() >= bar && !cur.is_powerhouse() && !boarding(cur)
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    let mut board: Vec<Vec<usize>> = vec![Vec::new(); ages.clone().count()];
    for lists in per_state {
        for (k, v) in lists.into_iter().enumerate() {
            board[k].extend(v);
        }
    }
    for &t in &academies {
        let dest = &w.high_schools[t];
        let staff = seed ^ t as u64;
        for (k, age) in ages.clone().enumerate() {
            let have = dest.roster.iter().filter(|&&j| w.people[j].school_age() == age).count();
            let mut open = BOARDING_CLASS.saturating_sub(have);
            if open == 0 {
                continue;
            }
            // The academy's staff read, with the hunt's noise.
            let mut ranked: Vec<(usize, f64)> = board[k]
                .iter()
                .filter(|i| !taken.contains(i))
                .map(|&i| {
                    let p = &w.people[i];
                    (i, p.player.overall() + 2.0 * key_normal(staff, p.player.id as u64))
                })
                .collect();
            ranked.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
            for (i, _) in ranked {
                if open == 0 {
                    break;
                }
                let p = &w.people[i];
                let cur = &w.high_schools[p.hs];
                let gain = (dest.prestige - cur.prestige).max(0.0);
                let mut pull = 0.3 * gain;
                pull *= 1.0 + dest.coach.map_or(0.0, |c| w.coaches[c].name_pull(w.dates.season) / 6.0);
                if w.states[p.home_state].hs_nil || w.states[dest.state].hs_nil {
                    pull *= 1.4;
                }
                // Every offer carries aid, but boarding still costs a family.
                pull *= 0.5 + 0.5 * p.bg.money;
                let miles = geo::miles(p.home_state, dest.state);
                // Whoever decides for a minor weighs the distance.
                pull *= clamp(1.0 - p.family.decider_wants.close_to_home * miles / BOARDING_MILES, 0.3, 1.0);
                if let Some(c) = cur.coach {
                    let coach = &w.coaches[c];
                    if coach.measured().relationships >= 13.0 && super::staff::hs_standing(w, c) >= 11.0 {
                        pull *= 0.35;
                    }
                }
                pull *= 1.0 - 0.45 * p.bg.home_stability;
                let ahead = dest
                    .roster
                    .iter()
                    .filter(|&&j| {
                        w.people[j].player.position == p.player.position
                            && w.people[j].player.overall() > p.player.overall()
                    })
                    .count();
                if ahead >= crate::league::depth_slots(p.player.position).starters {
                    pull *= 0.5;
                }
                pull *= 1.0 + (p.player.personality.competitiveness - 10.0) * 0.04;
                if hunted.get(&p.player.id) == Some(&t) {
                    pull *= 1.8;
                }
                if key_uniform(staff ^ 1, p.player.id as u64) < clamp(pull, 0.0, 0.4) {
                    moves.push((i, t, false, true));
                    taken.insert(i);
                    open -= 1;
                }
            }
        }
    }
}

/// Class day: the boarding academies take their freshmen from the new
/// class, as they take the older grades in June (bug 126).
pub(crate) fn boarding_freshmen(w: &mut World) {
    let mut by_state: Vec<Vec<usize>> = vec![Vec::new(); 51];
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::HighSchool && p.school_age() == 14 {
            by_state[p.home_state].push(i);
        }
    }
    let mut taken = std::collections::HashSet::new();
    let mut moves = Vec::new();
    boarding_intake(w, &by_state, &std::collections::HashMap::new(), &mut taken, &mut moves, 14..=14);
    for (i, t, _, _) in moves {
        let to_name = w.school_name(t).to_string();
        let resources = w.high_schools[t].resources;
        let today = w.today;
        let p = &mut w.people[i];
        p.move_school(t, today);
        p.bg.school_resources = resources;
        p.sit_out = 0.0;
        let age = p.player.age;
        p.note(format!("At {age} he left home to board at {to_name}."));
        w.note_talent(i);
    }
}

/// A boarding academy (IMG Academy): students come from anywhere and live
/// on campus; tuition is about $90k a year.
pub(crate) fn boarding(h: &super::high_school::HighSchool) -> bool {
    h.national && h.name.starts_with("IMG Academy")
}

// --- College exits: awards, the draft ------------------------------------------------

/// What a veteran at a position costs, as a share of the salary cap: the
/// average of the five best-paid (OverTheCap via nflverse, contracts signed
/// 2022 and later, `engine_targets.json` `contracts_cap_pct`). Tackles are
/// the mean of left and right; the interior line of guards and centers.
fn veteran_top5(pos: Position) -> f64 {
    match pos {
        Position::QB => 0.234,
        Position::EDGE => 0.158,
        Position::WR => 0.136,
        Position::DT => 0.117,
        Position::CB => 0.108,
        Position::OT => 0.0985,
        Position::S => 0.081,
        Position::IOL => 0.077,
        Position::LB => 0.075,
        Position::RB => 0.074,
        Position::TE => 0.063,
        Position::K => 0.023,
        Position::P => 0.015,
        Position::LS => 0.007,
    }
}

/// The average veteran price over the eleven non-specialist positions.
pub(crate) const VETERAN_MEAN: f64 = 0.111;

/// The league minimum, as a share of the cap.
const VETERAN_MIN: f64 = 0.004;

/// What a prospect would cost on the open market once he is what his grade
/// says, as a share of the cap: the minimum for a backup, up to the top-five
/// price for an elite one (proposed, not confirmed: the curve's bend).
pub(crate) fn market_value(top5: f64, grade: f64) -> f64 {
    VETERAN_MIN + (top5 - VETERAN_MIN) * clamp((grade - 66.0) / 24.0, 0.0, 1.0).same_powf(1.6)
}

/// What clubs pay for a position on draft day, on the same scale as
/// [`veteran_top5`]: the veteran price, moved by how real clubs spend first
/// round picks (2000-2025, `draft_positions_2000_2025.csv`). Tackles and
/// corners go in round one well beyond their veteran pay (tackles 12.1% of
/// first-round picks, corners 11.9%), receivers and edge rushers less than
/// theirs (13.4% and 16.8%): a class holds many receivers, and the long,
/// athletic tackles and corners a club can't find later are few. Trial 9
/// finding 8: priced on veteran pay alone, round one took receivers 22.3%,
/// edge rushers 20.5%, tackles 6.1% and corners 7.7% (proposed, not
/// confirmed: each step sized to the gap in grade points).
pub(crate) fn draft_top5(pos: Position) -> f64 {
    match pos {
        Position::QB => 0.234,
        Position::EDGE => 0.148,
        Position::OT => 0.135,
        Position::CB => 0.131,
        Position::DT => 0.112,
        Position::WR => 0.110,
        Position::TE => 0.090,
        Position::RB => 0.088,
        Position::LB => 0.080,
        Position::S => 0.075,
        Position::IOL => 0.075,
        Position::K => 0.023,
        Position::P => 0.015,
        Position::LS => 0.007,
    }
}

/// What a pick costs a year on the 2026 rookie scale, as a share of the
/// cap (nflverse contracts, `rookie_scale_2026.csv`; the 2025 cap of
/// $279.2 million): a straight line through the real slots, about 5.1% for
/// the first pick, 1.5% at the end of round one, 0.4% in round seven.
fn rookie_cap_share(pick: u32) -> f64 {
    let p = pick as f64;
    if p <= 32.0 {
        0.0513 - (0.0513 - 0.0150) * (p - 1.0) / 31.0
    } else if p <= 64.0 {
        0.0120 - (0.0120 - 0.0058) * (p - 33.0) / 31.0
    } else {
        (0.0058 - 0.0018 * (p - 64.0) / 193.0).max(0.004)
    }
}

pub(crate) fn competition_discount(d: Division) -> f64 {
    match d {
        Division::FBS => 0.0,
        Division::FCS => 1.0,
        Division::D2 | Division::JUCO => 5.0,
        Division::NAIA => 6.0,
        Division::D3 => 7.0,
    }
}

/// Credits an impact player to his program's pipelines and to the staff who
/// coached him: their ties to his high school travel with them (note 4).
pub(crate) fn credit_impact(w: &mut World, i: usize, c: usize, weight: f64, year: i32) {
    // Pipelines and staff ties grow in the spin-up too (minor bug 131); only
    // the coaches' visible record waits for recorded history.
    let (state, hs) = (w.people[i].home_state, w.people[i].hs);
    let area = w.high_schools[hs].area;
    record_impact(&mut w.programs[c], state, hs, area, weight, year);
    let group = super::coach::Group::of(w.people[i].player.position);
    let prog = &w.programs[c];
    let coord = if group.offense() { prog.oc } else { prog.dc };
    let staff = [prog.head_coach, coord, prog.position_coaches[group as usize]];
    for coach in staff.into_iter().flatten() {
        let t = w.coaches[coach].ties.entry(hs).or_insert(0.0);
        *t = clamp(*t + 0.2 * weight * (1.0 - *t), 0.0, 1.0);
    }
    // His position coach and coordinator get the visible credit (note 15B).
    if !w.recording {
        return;
    }
    for (coach, share) in [(prog.position_coaches[group as usize], 1.0), (coord, 0.5)] {
        if let Some(coach) = coach {
            w.coaches[coach].units[group as usize].moved_up += share * weight;
        }
    }
}

/// When a player has used up his college football after the season before
/// `draft_year`: his seasons (four, five at Division I from 2026-27) or his
/// five-year clock, with its stops and extensions (`eligibility.rs`).
pub(crate) fn exhausted(p: &Person, programs: &[Program], draft_year: i32) -> bool {
    let d = super::eligibility::division_of(p, programs);
    super::eligibility::exhausted_after(p, d, draft_year - 1)
}

/// How many picks the public's projected rounds are cut from.
pub(crate) fn read_slots(w: &World) -> usize {
    (PIPELINE.draft_picks * w.options.scale).round().max(1.0) as usize
}

/// Each man's read on the draft's scale among `rows` (his place in the
/// people list, his pro position, his raw grade): his score, the round it
/// projects to (8 past the last) and his rank from 1.
fn class_reads(w: &World, rows: &[(usize, Position, f64)], slots: usize) -> Vec<(usize, super::DraftRead, usize)> {
    let samples: Vec<(Position, f64)> = rows.iter().map(|r| (r.1, r.2)).collect();
    let scale = super::draft_scale::DraftScale::of(w, &samples, slots);
    let scores: Vec<f64> = rows.iter().map(|&(_, pos, raw)| scale.score(pos, scale.grade(pos, raw))).collect();
    let mut board = scores.clone();
    board.sort_by(|a, b| b.same_cmp(a));
    rows.iter()
        .zip(scores)
        .map(|(&(i, _, grade), score)| {
            let rank = board.partition_point(|&v| v > score) + 1;
            let round = if rank <= slots { crate::career::draft_round(rank as u32, slots as u32) } else { 8 };
            (i, super::DraftRead { grade, score, round }, rank)
        })
        .collect()
}

/// The class is set: once the last early entrant's days to take it back are
/// over, the public reads the men who are in, not everyone who could have
/// been, and after each all-star game it reads them again.
pub(crate) fn class_is_set(w: &mut World) {
    if super::grade::on(w) {
        super::grade::board::read_class(w);
        return;
    }
    let rows: Vec<(usize, Position, f64)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.stage == Stage::Declared)
        .filter_map(|(i, p)| p.cal.draft_read.map(|r| (i, super::draft_scale::pro_spot(p), r.grade)))
        .collect();
    let slots = read_slots(w);
    for (i, read, _) in class_reads(w, &rows, slots) {
        w.people[i].cal.draft_read = Some(read);
    }
    w.scouting.public.reading = None;
}

/// What the pro scouts together make of a man, `seen` at the position they
/// list him at: his raw grade and what it is made of. Four things make it
/// (Cain, 2026-12-24): his film against the level he played it at, his
/// production (`made`, in grade points), what he can still learn and his
/// body, which the clubs add on their own boards once he tests
/// (`pro::scouts::read_src`). Trouble on his record costs him (`flags`, in
/// points; `red_flags`).
pub(crate) fn public_read(
    flags: f64,
    seen: &crate::player::Player,
    division: Division,
    opts: ScoutOptions,
    tape_lean: f64,
    made: f64,
    rng: &mut Rng,
) -> (f64, super::DraftParts) {
    let rep = scout_player(seen, opts, rng);
    let youth = clamp((23.0 - seen.age as f64) / 3.0, 0.0, 1.0);
    let film = rep.overall + tape_lean - competition_discount(division);
    let room = (0.25 + 0.2 * youth) * (rep.potential - rep.overall);
    let tests = crate::outlook::tests(seen, seen.position, 0.0);
    let parts = super::DraftParts { film: film as f32, made: made as f32, room: room as f32, tests: tests as f32 };
    (film + room + made + tests - flags, parts)
}

/// December draft reads (T3.1, T3.2): NFL staffs and the advisory committee
/// read every draft-eligible player once the regular season ends. The read
/// drives bowl opt-outs and each underclassman's January choice, which he
/// makes now and acts on by the deadlines.
pub(crate) fn draft_reads(w: &mut World) {
    let year = w.year;
    let draft_year = year + 1;
    // The hidden-gem footprint (world item 9): this season's flags, as the
    // scouts' own stat services show them in December.
    let feet = super::records::current_footprints(w);
    let read = |p: &super::Person| {
        p.stage == Stage::College
            && p.college.is_some_and(|c| w.programs[c].division != Division::JUCO)
            && super::scouting::public::old_enough(p, draft_year)
    };
    // The men they read, by position: pro scouts list a man against them,
    // as a staff weighs its room (`athlete::pro_open`).
    let mut listed = [0.0; crate::positions::POSITION_COUNT];
    for p in w.people.iter().filter(|p| read(p)) {
        listed[p.player.position.index()] += 1.0;
    }
    let mut rows: Vec<(usize, Position, f64)> = Vec::new();
    // The combined grade reads their records instead (`grade::board`), each at
    // the position he played. The reads below still draw their numbers, so
    // every man grows the same either way.
    let shown = super::grade::on(w);
    let wr: &World = w;
    // What everybody did on the field, this season most of all.
    let production = super::production::Production::new(wr);
    let eligible: Vec<(usize, usize)> =
        wr.people.iter().enumerate().filter(|(_, p)| read(p)).filter_map(|(i, p)| p.college.map(|c| (i, c))).collect();
    // The league's tape leans the same way for everyone (SK2, SK4): every
    // tape is read before any man is written to.
    let leans: Vec<f64> = eligible
        .par_iter()
        .map(|&(i, _)| {
            let f = super::scouting::footage::footage(wr, i);
            super::scouting::footage::scout_tilt(&f, 12.0, false, false)
        })
        .collect();
    for (&(i, c), &tape_lean) in eligible.iter().zip(&leans) {
        let division = w.programs[c].division;
        let level = division_level(division);
        let p = &mut w.people[i];
        // Pro scouts list him where they see him playing on Sundays and
        // rate him there; he keeps playing his college position until he
        // leaves (trial 7 finding 12: a quarterback projected at end went
        // back to his team listed at end).
        let open = crate::athlete::pro_open(&listed, Some(p.player.position), crate::athlete::COLLEGE_CLASS);
        let to = crate::athlete::better_position_in(&p.player, crate::athlete::Eye::NFL_SCOUTS, 0.005, &open);
        if let Some(pos) = to {
            listed[p.player.position.index()] -= 1.0;
            listed[pos.index()] += 1.0;
        }
        p.cal.pro_position = to.filter(|_| !shown);
        let projected = to.map(|pos| {
            let mut q = p.player.clone();
            crate::athlete::set_position(&mut q, pos);
            q
        });
        // A small-school player whose numbers flag him (this season or
        // last) gets a second look: more scouts on his film, a truer read.
        // The numbers can lie (a weak schedule), so the film decides
        // (F4: the second look reads at accuracy 18 against everyone
        // else's 13; it was 8, a wider error; 18 proposed, not confirmed).
        let id = p.player.id;
        let flagged = division != Division::FBS
            && (feet.get(&id).is_some_and(|&f| f != 0) || !w.stats.footprint_since(id, year - 1).is_empty());
        let why = if flagged {
            let mut why: Vec<String> =
                w.stats.footprint_since(id, year - 1).iter().flat_map(|r| super::records::footprint_text(r)).collect();
            if let Some(&f) = feet.get(&id) {
                let probe = super::records::SeasonRecord {
                    id,
                    year: year as i16,
                    division,
                    pos: w.people[i].player.position,
                    program: c as u16,
                    games: 0,
                    footprint: f,
                    sos: 0.0,
                    s: Default::default(),
                };
                why.extend(super::records::footprint_text(&probe));
            }
            why
        } else {
            Vec::new()
        };
        let p = &mut w.people[i];
        if !why.is_empty() && !shown {
            let age = p.row_age();
            p.note(format!("At {age} pro scouts took a second look at his film: {}.", why.join("; ")));
        }
        let accuracy = if flagged { 18.0 } else { 13.0 };
        let seen = projected.as_ref().unwrap_or(&p.player);
        let opts = ScoutOptions { accuracy, level };
        let made = super::production::DRAFT_POINTS * production.made(id);
        let flags = super::red_flags::points(p);
        let (grade, parts) = public_read(flags, seen, division, opts, tape_lean, made, &mut p.rng);
        rows.push((i, seen.position, grade));
        p.cal.draft_parts = Some(parts);
    }
    let slots = read_slots(w);
    // The clubs' own scale and position values (`draft_scale`), so a long
    // snapper stands far down the board and combine invites go to real
    // prospects.
    let class: Vec<(usize, super::DraftRead, f64)> = if shown {
        let men: Vec<usize> = rows.iter().map(|r| r.0).collect();
        let read = super::grade::board::read(w, &men, draft_year);
        for x in &read {
            w.people[x.i].cal.draft_parts = Some(x.parts);
        }
        read.into_iter().map(|x| (x.i, x.read, x.place)).collect()
    } else {
        // Best first, each man's round counts the men ahead of him who will
        // be there (`early_entry::places`), as his agent and the public do.
        let mut men = class_reads(w, &rows, slots);
        men.sort_by(|a, b| a.2.cmp(&b.2).then(a.0.cmp(&b.0)));
        let places = super::early_entry::places(w, men.iter().map(|m| m.0), draft_year, slots as f64);
        men.into_iter()
            .zip(places)
            .map(|((i, read, _), (place, _))| {
                (i, super::DraftRead { round: super::early_entry::round_of(place, slots), ..read }, place)
            })
            .collect()
    };
    w.scouting.public.reading = None;
    for &(i, read, place) in &class {
        let round = read.round;
        let p = &mut w.people[i];
        p.cal.draft_read = Some(read);
        p.cal.declare_plan = None;
        p.cal.declare_why = None;
        if exhausted(p, &w.programs, draft_year) {
            continue;
        }
        w.log.entry_by_round[round.clamp(1, 8) as usize - 1][0] += 1;
        // His first lean; the advisory grade in mid-December decides it (B
        // 37). Where he reads on the board, as a round on a smooth scale
        // (1 the top pick, 8 just past the last one), so a player far below
        // the draft leans home harder than one at its edge.
        let lean = super::early_entry::lean(w, &w.people[i], place, draft_year);
        let p = &mut w.people[i];
        let goes = p.rng.chance(lean.chance);
        p.cal.declare_plan = Some(goes);
        p.cal.declare_why = Some(lean.why_he(goes).code());
    }
}

/// The December board read again (`debug::december_board`): every man who
/// is three years out of high school, or in the draft already, with what his
/// grade is made of and his place.
#[cfg(feature = "debug")]
pub(crate) fn board_again(w: &World, points: f64, seed: u32) -> Vec<(usize, Position, super::DraftParts, usize)> {
    let production = super::production::Production::new(w);
    let spring = w.today <= w.dates.draft[2].date;
    let draft_year = if spring { w.year } else { w.year + 1 };
    let pool: Vec<(usize, usize)> = (0..w.people.len())
        .filter_map(|i| {
            let p = &w.people[i];
            let c = p.college.filter(|&c| w.programs[c].division != Division::JUCO)?;
            let in_it = matches!(p.stage, Stage::College | Stage::Declared) && draft_year - p.class_of >= 3;
            in_it.then_some((i, c))
        })
        .collect();
    let (rows, parts): (Vec<(usize, Position, f64)>, Vec<super::DraftParts>) = pool
        .par_iter()
        .map(|&(i, c)| {
            let p = &w.people[i];
            let division = w.programs[c].division;
            let tape = super::scouting::footage::footage(w, i);
            let lean = super::scouting::footage::scout_tilt(&tape, 12.0, false, false);
            let opts = ScoutOptions { accuracy: 13.0, level: division_level(division) };
            let mut rng = Rng::new(seed.wrapping_mul(0x9E37_79B1) ^ p.player.id.wrapping_mul(0x85EB_CA77));
            let made = points * production.made(p.player.id);
            let (grade, parts) =
                public_read(super::red_flags::points(p), &p.player, division, opts, lean, made, &mut rng);
            ((i, p.player.position, grade), parts)
        })
        .unzip();
    let class = class_reads(w, &rows, read_slots(w));
    class.into_iter().zip(rows).zip(parts).map(|(((i, _, rank), row), parts)| (i, row.1, parts, rank)).collect()
}

/// The NFL's College Advisory Committee returns its grades in mid-December
/// (part B 37), before the January deadline: first round, second round, or
/// "return to school", read with the committee's own error. The grade
/// decides each underclassman's plan; the read from the staffs was his
/// first lean.
pub(crate) fn advisory_grades(w: &mut World) {
    let draft_year = w.year + 1;
    let seed = w.options.seed as u64 ^ ((w.year as u64) << 16) ^ 0xDEC1;
    use super::scouting::own;
    // The committee began in 1994 (SK21, by era): before that a junior went
    // on his own and his agent's word.
    let committee = w.year >= 1994;
    // Who asks: any underclassman with a draftable read or a plan to go.
    let mut asking: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::College
                && !exhausted(p, &w.programs, draft_year)
                && p.cal.draft_read.is_some_and(|r| r.round <= 7 || p.cal.declare_plan == Some(true))
        })
        .collect();
    // From 2014 five names a school, the coach choosing whom to send (an AI
    // staff sends its five best reads), more only by exception for a likely
    // first-rounder; yours are the names you sent.
    let seat_prog = super::scouting::readers::seat_staff(w)
        .and_then(|s| if let super::scouting::readers::Staff::Program(p) = s { Some(p) } else { None });
    let limit = own::advisory_limit(w.year);
    let mut sent = vec![false; asking.len()];
    if let Some(cap) = limit {
        let mine: std::collections::HashSet<u32> =
            w.scouting.own.advisory.iter().filter(|x| x.1 == w.year).map(|x| x.0).collect();
        let mut by_school: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        for (k, &i) in asking.iter().enumerate() {
            if let Some(c) = w.people[i].college {
                by_school.entry(c).or_default().push(k);
            }
        }
        for (c, mut ks) in by_school {
            // (An assistant's program sends its head coach's names.)
            if Some(c) == seat_prog && w.runs_program(c) {
                for k in ks {
                    sent[k] = mine.contains(&w.people[asking[k]].player.id);
                }
                continue;
            }
            let score = |k: usize| w.people[asking[k]].cal.draft_read.map_or(0.0, |r| r.score);
            ks.sort_by(|&a, &b| score(b).same_cmp(&score(a)).then(a.cmp(&b)));
            for (n, &k) in ks.iter().enumerate() {
                let first = w.people[asking[k]].cal.draft_read.is_some_and(|r| r.round <= 1);
                sent[k] = n < cap || first;
            }
        }
    } else {
        sent.iter_mut().for_each(|x| *x = committee);
    }
    // Your stay-or-go talks, weighed on each plan (SK21).
    let talks: Vec<f64> = asking
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            match own::talk_of(w, p.player.id) {
                Some(say) if p.college == seat_prog && seat_prog.is_some() => own::talk_factor(w, i, say),
                _ => 1.0,
            }
        })
        .collect();
    let three = w.year >= 2014;
    let mut graded = 0u32;
    for (k, i) in asking.drain(..).enumerate() {
        let p = &mut w.people[i];
        let Some(read) = p.cal.draft_read else { continue };
        let guess =
            (read.round as f64 + 1.5 * key_normal(seed ^ 0xAD, p.player.id as u64)).round().clamp(1.0, 8.0) as u32;
        let round = if !sent[k] {
            // No grade: his agent's word and the talk around him, looser.
            p.cal.advisory = None;
            (read.round as f64 + 2.4 * key_normal(seed ^ 0xAE, p.player.id as u64)).round().clamp(1.0, 8.0) as u32
        } else if three {
            // Three answers: first round, second round or return to school.
            p.cal.advisory = Some(guess.min(3) as u8);
            guess
        } else {
            p.cal.advisory = Some(guess as u8);
            guess
        };
        // The middle of the round he is told.
        let lean = super::early_entry::lean(w, &w.people[i], round as f64 + 0.5, draft_year);
        let chance = clamp(lean.chance * talks[k], 0.0, 0.97);
        let p = &mut w.people[i];
        let goes = p.rng.chance(chance);
        p.cal.declare_plan = Some(goes);
        p.cal.declare_why = Some(lean.why_he(goes).code());
        if !sent[k] {
            continue;
        }
        graded += 1;
        let age = p.row_age();
        let grade = match (p.cal.advisory.unwrap_or(8), three) {
            (1, _) => "a first-round grade".to_string(),
            (2, _) => "a second-round grade".to_string(),
            (_, true) => "a \"return to school\" grade".to_string(),
            (r @ 3..=7, false) => format!("a round {r} grade"),
            _ => "a \"not drafted\" grade".to_string(),
        };
        p.note(format!("At {age} the NFL's advisory committee gave him {grade}."));
    }
    if w.recording && graded > 0 {
        let text = format!("The NFL's College Advisory Committee returns its grades to {graded} underclassmen.");
        let d = w.today;
        w.calendar.post(Event::new(d, CalLevel::Nfl, Kind::DraftChoice, Loudness::Small, text));
    }
}

/// The draft decisions (T3.1): early entrants announce on their own days
/// from December (part D 17), the rest by the hard deadline, when seniors'
/// college careers end too; a few withdraw after the advisory read, by the
/// NCAA's date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Declare {
    /// A day before the deadline: those whose own day it is.
    Soft,
    Deadline,
    Withdraw,
}

pub(crate) fn declarations(w: &mut World, phase: Declare) {
    let year = w.year;
    let draft_year = year + 1;
    let date = w.today;
    // Teams still playing: their players declare once their season is over.
    let playing: std::collections::HashSet<usize> = w.college.as_ref().map_or_else(Default::default, |c| {
        c.games.iter().filter(|g| g.played.is_none()).flat_map(|g| [g.home, g.away]).collect()
    });
    // Each team's last game played, for the days players announce after it.
    let mut last_game: std::collections::HashMap<usize, Date> = std::collections::HashMap::new();
    if let Some(c) = w.college.as_ref() {
        for g in c.games.iter().filter(|g| g.played.is_some()) {
            for t in [g.home, g.away] {
                let e = last_game.entry(t).or_insert(g.date);
                *e = (*e).max(g.date);
            }
        }
    }
    let deadline = w.dates.declare_deadline;
    let advisory = Date::ymd(year, 12, 16);
    let seed = w.options.seed as u64 ^ ((year as u64) << 16) ^ 0xDEC1;
    let mut events: Vec<(usize, String, Loudness, u32, String)> = Vec::new();
    // Who the walk can act on, found on all cores: each choice changes only
    // the player himself, so no one else's place on the list (world speed
    // lane).
    let cands: Vec<usize> = (0..w.people.len())
        .into_par_iter()
        .with_min_len(4096)
        .filter(|&i| {
            let p = &w.people[i];
            match phase {
                Declare::Soft | Declare::Deadline => {
                    p.stage == Stage::College && p.cal.portal.is_none() && p.college.is_some()
                }
                Declare::Withdraw => p.stage == Stage::Declared,
            }
        })
        .collect();
    for i in cands {
        let p = &w.people[i];
        match phase {
            Declare::Soft | Declare::Deadline => {
                if p.stage != Stage::College || p.cal.portal.is_some() {
                    continue;
                }
                let Some(c) = p.college else { continue };
                let Some(read) = p.cal.draft_read else {
                    // Junior college careers end by signing with a four-year school, or here.
                    if phase == Declare::Deadline
                        && w.programs[c].division == Division::JUCO
                        && draft_year - p.class_of >= 5
                    {
                        let p = &mut w.people[i];
                        p.stage = Stage::Done;
                        p.note("His junior college years ran out and his playing days ended.");
                    }
                    continue;
                };
                // A team still in the playoff declares after its last game
                // (T3: the title game's players get until about January 24).
                // A player who opted out is done with his season already.
                if phase == Declare::Deadline && playing.contains(&c) && !p.cal.opted_out {
                    continue;
                }
                let senior = exhausted(p, &w.programs, draft_year);
                // The 2020 COVID year (A3): a senior whose extra year is all
                // he has left decides by the deadline whether to use it.
                let division = super::eligibility::division_of(p, &w.programs);
                // Each decides once: on the deadline, or after his team's
                // last game when it played on past it.
                let first_pass = date == deadline || last_game.get(&c).is_some_and(|g| *g > deadline);
                let covid_choice = !senior
                    && phase == Declare::Deadline
                    && first_pass
                    && p.cal.declare_plan != Some(true)
                    && super::eligibility::on_covid_year(p, division, year);
                let declines = covid_choice
                    && key_uniform(seed ^ 0xC0_71D, p.player.id as u64) >= super::eligibility::covid_return_chance(p);
                if covid_choice && !declines {
                    w.log.covid_returns += 1;
                    let p = &mut w.people[i];
                    let age = p.row_age();
                    p.note(format!("At {age} he chose to come back for his extra COVID year."));
                    continue;
                }
                // The fifth season (five-in-five, `extra_year`): he says
                // whether he plays it once his team's season is over, from
                // New Year's Day, before the window opens for him.
                let stops = !senior
                    && p.cal.declare_plan != Some(true)
                    && super::extra_year::has_choice(p, division, year)
                    && (phase == Declare::Deadline || date.year() == draft_year && !playing.contains(&c))
                    && key_uniform(seed ^ 0xF1_F7, p.player.id as u64) >= super::extra_year::chance(p);
                if stops {
                    let id = p.player.id;
                    if p.last_role == Some(PlayingTime::Starter) || fo::program(w) == Some(c) {
                        events.push((
                            c,
                            format!("{} of {} won't play his fifth season.", p.name, w.programs[c].real_name),
                            Loudness::Small,
                            id,
                            p.name.clone(),
                        ));
                    }
                    let p = &mut w.people[i];
                    p.stage = Stage::Declared;
                    let age = p.row_age();
                    p.note(format!("At {age} he passed on his fifth season, and his college career ended."));
                    continue;
                }
                if senior || declines {
                    if phase == Declare::Deadline {
                        let p = &mut w.people[i];
                        p.stage = Stage::Declared;
                        let age = p.row_age();
                        if declines {
                            w.log.covid_declined += 1;
                            p.note(format!(
                                "At {age} he passed on his extra COVID year and entered the draft pool as his college career ended."
                            ));
                        } else {
                            p.note(format!("His college career over at {age}, he entered the draft pool."));
                        }
                    }
                    continue;
                }
                if p.cal.declare_plan != Some(true) {
                    // A good prospect who stays says why (the early
                    // entrants lane).
                    if phase == Declare::Deadline && first_pass && read.round <= 3 {
                        let why = super::early_entry::reason(w, i, false)
                            .map_or(String::new(), |y| format!(", weighing most {y}"));
                        let p = &mut w.people[i];
                        let age = p.row_age();
                        p.note(format!(
                            "At {age} he chose to stay in school another year (projected round {}{why}).",
                            read.round
                        ));
                    }
                    continue;
                }
                // Each announces on his own day (part D 17): one who opted
                // out with his opt-out; the rest after their last game and
                // the advisory grades, the decisive ones sooner, all by the
                // deadline.
                if phase == Declare::Soft {
                    let own = if p.cal.opted_out {
                        p.cal.opt_out_on.unwrap_or(date)
                    } else if playing.contains(&c) {
                        continue;
                    } else {
                        let from = last_game.get(&c).map_or(advisory, |d| d.add(1)).max(advisory);
                        let avail = from.days_to(deadline).max(1) as f64;
                        let comp = p.player.personality.competitiveness;
                        let x = key_uniform(seed, p.player.id as u64).same_powf(clamp(
                            1.5 + 0.05 * (comp - 10.0),
                            1.0,
                            2.0,
                        ));
                        from.add((avail * x).floor() as i32)
                    };
                    if own > date {
                        continue;
                    }
                }
                let slot = p.cal.declare_why == Some(super::early_entry::Why::Slot.code());
                let why = super::early_entry::reason(w, i, false)
                    .filter(|_| !slot)
                    .map_or(String::new(), |y| format!(", weighing most {y}"));
                // The news says why as well where the choice was his own
                // makeup's (Open development, 2026-12-30).
                let said = if w.open_development() { why.clone() } else { String::new() };
                let p = &mut w.people[i];
                p.stage = Stage::Declared;
                let age = p.row_age();
                let round = read.round;
                let proj =
                    if round <= 7 { format!("projected round {round}") } else { "projected to go undrafted".into() };
                p.note(format!("Declared early for the NFL draft at {age} ({proj}{why})."));
                w.log.declared += 1;
                w.log.entry_by_round[round.clamp(1, 8) as usize - 1][1] += 1;
                if p.cal.graduated {
                    w.log.declared_graduates += 1;
                }
                bump_day(&mut w.log.declared_by_day, date);
                let loud = if round == 1 { Loudness::Medium } else { Loudness::Small };
                events.push((
                    c,
                    format!("{} of {} declares for the NFL draft ({proj}{said}).", p.name, w.programs[c].real_name),
                    loud,
                    p.player.id,
                    p.name.clone(),
                ));
            }
            Declare::Withdraw => {
                // A player who opted out of the postseason for the draft has
                // left college football: he stays in.
                // Only an early entrant can withdraw: a senior who passed on
                // his extra COVID year has left college football (before
                // the early entrants lane, thousands of them "withdrew"
                // and went back to school each year from 2021 to 2024).
                if p.stage != Stage::Declared
                    || exhausted(p, &w.programs, draft_year)
                    || p.cal.opted_out
                    || p.cal.declare_plan != Some(true)
                {
                    continue;
                }
                let Some(read) = p.cal.draft_read else { continue };
                // The advisory committee's read comes back: a poor one sends
                // some home. The draws are keyed, so a second withdrawal day
                // (the title game's players) leaves earlier choices as they were.
                // He declared against his advisory grade; some think again.
                let advisory = p.cal.advisory.map_or(read.round as f64, |a| a as f64);
                if advisory >= 5.0 && key_uniform(seed ^ 0xAE, p.player.id as u64) < 0.3 {
                    let p = &mut w.people[i];
                    p.stage = Stage::College;
                    if let Some(c) = p.college {
                        w.kept.note_college(i, c);
                    }
                    // He is back for next season: no second declaration this winter.
                    p.cal.declare_plan = Some(false);
                    p.cal.declare_why = Some(super::early_entry::Why::Slot.code());
                    // He has eligibility left again: no all-star game this winter.
                    p.cal.all_star = None;
                    let age = p.row_age();
                    p.note(format!(
                        "Withdrew from the draft at {age} after a poor advisory grade and returned to school."
                    ));
                    w.log.withdrew += 1;
                    w.log.entry_by_round[read.round.clamp(1, 8) as usize - 1][2] += 1;
                    bump_day(&mut w.log.withdrew_by_day, date);
                    if let Some(c) = p.college {
                        events.push((
                            c,
                            format!("{} withdraws from the draft and returns to {}.", p.name, w.programs[c].real_name),
                            Loudness::Small,
                            p.player.id,
                            p.name.clone(),
                        ));
                    }
                }
            }
        }
    }
    for (c, text, loud, id, name) in events {
        w.calendar.post(
            Event::new(date, CalLevel::College, Kind::DraftChoice, loud, text)
                .program(c)
                .rule("NFL: underclassman deadline")
                .person(id, &name)
                .school_link(c, &w.programs[c].real_name),
        );
    }
    if phase == Declare::Withdraw {
        w.rebuild_rosters();
    }
}

/// The NFL combine invite list (A10): the best of the draft pool, by the
/// staffs' December reads (about 320 a year).
pub(crate) fn combine_invites(w: &mut World) {
    // The declared underclassmen were on nobody's spring list: the clubs
    // write them up from film now (section 7, topic 3).
    super::pro::scout_year::underclassmen(w);
    // Last year's invites are done with: a pro is never invited again (trial
    // 9: the flag stayed on, so veterans "tested among the best" every year).
    // Cleared only where the calendar's rest is kept: clearing never makes
    // it (memory diet, `stored`).
    w.people.par_iter_mut().with_min_len(4096).for_each(|p| {
        if let Some(m) = p.cal.more.stored_mut() {
            m.combine_invite = false;
        }
    });
    let mut pool: Vec<(f64, usize)> = w
        .people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter(|(_, p)| p.stage == Stage::Declared)
        .filter_map(|(i, p)| p.cal.draft_read.map(|r| (r.score, i)))
        .collect();
    pool.sort_by(|a, b| b.0.same_cmp(&a.0));
    // The league invites about 330 a year whatever the class (nflverse
    // 2000-2026: 319-337, 464 in 2021's virtual year; minor bug 97: the
    // draftable reads plus 60 gave 214-217), so the best 330 of the pool by
    // the staffs' reads, and anyone they read as draftable past that.
    let draftable = w
        .people
        .iter()
        .filter(|p| p.stage == Stage::Declared && p.cal.draft_read.is_some_and(|r| r.round <= 7))
        .count();
    let n = ((330.0 * w.options.scale).round() as usize).max(draftable).max(1).min(pool.len());
    for &(_, i) in pool.iter().take(n) {
        w.people[i].cal.combine_invite = true;
    }
    w.log.combine_invites += n as u32;
    // No line while the world spins up and nobody has declared yet.
    if n > 0 {
        let text = format!("The NFL invites {n} prospects to the scouting combine.");
        w.calendar.post(Event::new(w.today, CalLevel::Nfl, Kind::Date, Loudness::Medium, text));
    }
}

/// The combine (A10, A11): the measurements and interviews go into every
/// club's file (section 7, topic 10: the flat grade shift is gone, so a
/// club that knew a player learns little and one that didn't learns a
/// lot), the results come out to the public (`scouting::workouts`), and the
/// best testers at each position make the news.
pub(crate) fn combine(w: &mut World) {
    let invited: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].cal.combine_invite && w.people[i].stage == Stage::Declared)
        .collect();
    if invited.is_empty() {
        return;
    }
    super::pro::scouts::combine(w, &invited);
    if super::grade::on(w) {
        super::grade::board::read_class(w);
    }
    if w.logging() {
        for &i in &invited {
            let p = &w.people[i];
            let skipped = w.scouting.predraft.has(p.player.id, super::scouting::predraft::SKIP_COMBINE);
            let expected = crate::body::Drills::of(&p.player).expected();
            w.log_why(super::wlog::Why::Combine { id: p.player.id, program: p.college, skipped, expected });
        }
    }
    super::scouting::workouts::combine(w, &invited);
    best_testers(w, &invited);
}

/// The combine's best testers by their published results: the note on each
/// man far over his position's others there, and the one whose day moved him
/// most in the news.
fn best_testers(w: &mut World, invited: &[usize]) {
    use super::scouting::workouts;
    let days: Vec<(usize, workouts::Workout)> =
        invited.iter().filter_map(|&i| Some((i, *workouts::of(w, w.people[i].player.id)?))).collect();
    let mut by_pos = [const { Vec::new() }; crate::positions::POSITION_COUNT];
    for (_, x) in &days {
        by_pos[x.pos.index()].push(x.worth());
    }
    let norms = by_pos.map(|v: Vec<f64>| {
        let m = v.iter().sum::<f64>() / v.len().max(1) as f64;
        let var = v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / v.len().max(1) as f64;
        (m, var.sqrt().max(0.1))
    });
    let mut best: Option<(usize, workouts::Workout)> = None;
    for (i, x) in days {
        let (m, sd) = norms[x.pos.index()];
        if (x.worth() - m) / sd < 1.8 {
            continue;
        }
        let p = &mut w.people[i];
        let age = p.row_age();
        p.note(format!("Tested among the best at his position at the combine at {age}."));
        if best.as_ref().is_none_or(|b| x.stock > b.1.stock) {
            best = Some((i, x));
        }
    }
    if let Some((i, x)) = best {
        let p = &w.people[i];
        let text = format!("{} lights up the combine: {}.", p.name, workouts::headline(&x, true));
        let e = Event::new(w.today, CalLevel::Nfl, Kind::News, Loudness::Small, text).person(p.player.id, &p.name);
        w.calendar.post(e);
    }
}

/// The college all-star games in the order they name their rosters: the
/// Senior Bowl picks first every year, whatever the game dates, then the
/// Shrine Bowl, the HBCU Legacy Bowl and the NFLPA Collegiate Bowl.
pub(crate) const ALL_STAR_ORDER: [&str; 4] =
    ["Senior Bowl", "East-West Shrine Bowl", "HBCU Legacy Bowl", "NFLPA Collegiate Bowl"];

/// Whether a college all-star game is played before a draft: the NFLPA
/// Collegiate Bowl from 2012, the HBCU Legacy Bowl from 2022.
/// The mark of a player who turned an all-star invitation down (part C 5).
pub(crate) const DECLINED: &str = "declined";

pub(crate) fn all_star_held(game: &str, draft_year: i32) -> bool {
    match game {
        "HBCU Legacy Bowl" => draft_year >= 2022,
        "NFLPA Collegiate Bowl" => draft_year >= 2012,
        _ => true,
    }
}

/// College all-star games (A9): who is invited, by the staffs' reads.
/// The games name their rosters together, in `ALL_STAR_ORDER`: the Senior
/// Bowl takes the best seniors, the Shrine Bowl the next tier, the HBCU
/// Legacy Bowl (2022 on) players from HBCU programs, the NFLPA Collegiate
/// Bowl the tier after. Real rosters are filled from fall invitations, so a
/// senior whose college season is over is invited on his December draft
/// read, before the January deadline puts him in the draft pool.
pub(crate) fn all_star_invites(w: &mut World, game: &'static str) {
    let year = w.year;
    if !all_star_held(game, year + 1) {
        return;
    }
    let draft_year = year + 1;
    // The HBCU conferences: SWAC and MEAC in FCS, SIAC and CIAA in Division II (part B 42).
    let hbcu = |c: usize| matches!(w.programs[c].conference.as_str(), "SWAC" | "MEAC" | "SIAC" | "CIAA");
    // Teams still playing (bracket rounds not drawn yet included): their
    // seniors are invited once their season is over.
    let playing: Vec<bool> = match w.college.as_ref() {
        Some(cs) => (0..w.programs.len()).map(|t| super::college::still_playing(cs, t)).collect(),
        None => vec![false; w.programs.len()],
    };
    let done_senior = |p: &Person| {
        p.stage == Stage::College
            && p.cal.portal.is_none()
            && p.college.is_some_and(|c| !playing[c])
            && exhausted(p, &w.programs, draft_year)
    };
    let mut pool: Vec<(f64, usize)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| (p.stage == Stage::Declared || done_senior(p)) && p.cal.all_star.is_none())
        // Seniors, and underclassmen who have graduated; any declared
        // underclassman from the 2024 games, when the NFL opened the
        // all-star games to them (part C 4; NFL, November 2023).
        .filter(|(_, p)| exhausted(p, &w.programs, draft_year) || p.cal.graduated || draft_year >= 2024)
        .filter(|(_, p)| game != "HBCU Legacy Bowl" || p.college.is_some_and(hbcu))
        .filter_map(|(i, p)| p.cal.draft_read.map(|r| (r.score, i)))
        .collect();
    pool.sort_by(|a, b| b.0.same_cmp(&a.0));
    // The games before this one in the order have taken their players
    // already, so each takes the best left.
    let size = match game {
        "Senior Bowl" => 110.0,
        "East-West Shrine Bowl" => 110.0,
        "HBCU Legacy Bowl" => 90.0,
        _ => 100.0,
    };
    let n = ((size * w.options.scale).round() as usize).max(1);
    // Each of the two teams carries one kicker, one punter and one long
    // snapper (from memory, to verify): two of each at most, however well
    // the December read rates them.
    let per_specialist = ((2.0 * w.options.scale).round() as usize).max(1);
    let mut specialists: Vec<crate::positions::Position> = Vec::new();
    let mut count = 0;
    let seed = w.options.seed as u64 ^ ((draft_year as u64) << 20) ^ 0xA115;
    for (rank, &(_, i)) in pool.iter().enumerate() {
        if count as usize == n {
            break;
        }
        let pos = w.people[i].player.position;
        if pos.is_specialist() {
            if specialists.iter().filter(|&&q| q == pos).count() >= per_specialist {
                continue;
            }
            specialists.push(pos);
        }
        // A projected first-rounder often skips the week, with nothing to
        // gain and an injury to risk (part C 5; proposed, not confirmed: the
        // best 15 of the pool 60%, the rest of round one 35%, round two 10%,
        // anyone else 2%). He is not asked by the games after it either.
        let round = w.people[i].cal.draft_read.map_or(8, |r| r.round);
        let skip = match round {
            1 if (rank as f64) < 15.0 * w.options.scale => 0.6,
            1 => 0.35,
            2 => 0.1,
            _ => 0.02,
        };
        if key_uniform(seed ^ game.len() as u64, w.people[i].player.id as u64) < skip {
            let p = &mut w.people[i];
            p.cal.all_star = Some(DECLINED);
            let age = p.row_age();
            p.note(format!("Turned down the {game} at {age} to prepare for the draft on his own."));
            w.log.all_star_declined += 1;
            continue;
        }
        w.people[i].cal.all_star = Some(game);
        count += 1;
    }
    w.log.all_star_invites += count;
    if count > 0 {
        let text = format!("The {game} names its rosters ({count} players).");
        w.calendar.post(Event::new(w.today, CalLevel::College, Kind::Date, Loudness::Small, text));
    }
}

/// An all-star game's practice week: scouts get a close look, so a player's
/// grade moves toward what he really is. A senior invited before the
/// January deadline plays as a college player still.
pub(crate) fn all_star_game(w: &mut World, game: &'static str) {
    let mut n = 0;
    let players: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.cal.all_star == Some(game) && matches!(p.stage, Stage::Declared | Stage::College)
        })
        .collect();
    super::pro::scouts::all_star(w, game, &players);
    // The combined grade reads what a man did: until the week is played
    // snap by snap, it is one more look for the clubs who watched.
    let shown = super::grade::on(w);
    for p in w
        .people
        .iter_mut()
        .filter(|p| p.cal.all_star == Some(game) && matches!(p.stage, Stage::Declared | Stage::College))
    {
        let level = p.college.map_or(Level::FBS, |_| Level::FBS);
        let rep = scout_player(&p.player, ScoutOptions { accuracy: 16.0, level }, &mut p.rng);
        // A week of practice says nothing about his numbers.
        let made = p.cal.draft_parts.map_or(0.0, |x| f64::from(x.made));
        if let Some(r) = p.cal.draft_read.as_mut().filter(|_| !shown) {
            let shift = clamp(0.3 * (rep.overall - (r.grade - made)), -2.0, 2.0);
            r.grade += shift;
            r.score += shift;
            if let Some(x) = p.cal.draft_parts.as_mut() {
                x.film += shift as f32;
            }
        }
        let age = p.row_age();
        p.note(format!("Played in the {game} at {age}."));
        n += 1;
    }
    if n > 0 {
        let text = format!("The {game} is played; scouts watched {n} prospects up close all week.");
        w.calendar.post(Event::new(w.today, CalLevel::College, Kind::Game, Loudness::Small, text));
    }
}

/// The NFL draft (T2): three days in April, team by team (note 7), from the
/// pool that declared in January, in the order of last season's standings.
/// Each team picks from its own board: the consensus grade (aligned across
/// positions, since positions mature at different ages), seen through its
/// front office, plus what the position is worth and what the team needs.
///
/// With your seat at an NFL club the draft runs live in your war room
/// (section 7, topic 11): the AI picks run up to your club's turn and the
/// draft waits for you (`world::scouting::live`). Without one it runs whole,
/// pick by pick on the same steps.
/// The night a round is drafted on (T1.5): round 1 on the first, rounds 2
/// and 3 on the second, 4 to 7 on the last day.
pub(crate) fn night_of(round: u32) -> usize {
    match round {
        1 => 0,
        2 | 3 => 1,
        _ => 2,
    }
}

/// The draft's steps on world day `d`: each night's opening minute (the
/// six-part day: the three days run on their own days).
pub(crate) fn draft_steps(w: &World, d: Date) -> Vec<u16> {
    let under_way = draft_under_way(w);
    let mut v: Vec<u16> = w
        .dates
        .draft
        .iter()
        .enumerate()
        .filter(|&(k, _)| k == 0 || under_way)
        .filter_map(|(_, &m)| crate::calendar::zone::day_minute(d, m))
        .collect();
    // Each pick still to come today, at its own minute (the war room makes
    // its own picks while it holds the clock).
    if let Some(run) = w.draft_run.as_ref() {
        let stamps = pick_stamps(run.year, &run.board, w.options.scale, w.dates.draft);
        v.extend(
            stamps
                .iter()
                .skip(run.next.saturating_sub(1) as usize)
                .filter_map(|&m| crate::calendar::zone::day_minute(d, m)),
        );
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// A draft night opens at its minute: the first sets the draft up (or opens
/// your war room), and each makes its own rounds' picks.
pub(crate) fn draft_at(w: &mut World, d: Date, t: u16) {
    for k in 0..3 {
        if crate::calendar::zone::day_minute(d, w.dates.draft[k]) == Some(t) && (k == 0 || draft_under_way(w)) {
            super::clock::timed("draft", || draft_night(w, k));
        }
    }
    if w.draft_run.is_some() {
        super::clock::timed("draft", || draft_due(w, crate::calendar::zone::moment(d, t)));
    }
}

fn draft_under_way(w: &World) -> bool {
    w.draft_run.is_some() || w.scouting.live.as_ref().is_some_and(|l| l.waiting)
}

/// Night `k` of the draft opens: the first sets the draft up (or opens your
/// war room), a later one opens your war room again. The clubs' own picks
/// come at their minutes (`draft_due`).
fn draft_night(w: &mut World, k: usize) {
    if k == 0 && !draft_under_way(w) && w.scouting.live.is_none() {
        let mut run = draft_begin(w);
        if super::scouting::live::start(w, &mut run) {
            return;
        }
        w.draft_run = Some(run);
    }
    // Your war room opens again for its next night.
    if w.scouting.live.as_ref().is_some_and(|l| l.waiting) {
        super::scouting::live::open_night(w, k);
    }
}

/// The picks whose minute has come, each on the books at its minute; the
/// undrafted rush after the last pick.
fn draft_due(w: &mut World, now: Moment) {
    let Some(mut run) = w.draft_run.take() else { return };
    let stamps = pick_stamps(run.year, &run.board, w.options.scale, w.dates.draft);
    while !run.done() && stamps.get(run.next as usize - 1).is_some_and(|&m| m <= now) {
        draft_step(w, &mut run, None, None);
    }
    commit_picks(w, &mut run);
    if run.done() {
        draft_end(w, run, None);
    } else {
        w.draft_run = Some(run);
    }
}

/// The minute each pick on the board is made (T1.5): round 1 on the first
/// night, rounds 2-3 on the second, 4-7 on the last day. A pick takes three
/// fifths of its round's clock on average in rounds 1-3 and half of it on
/// the last day (real recent drafts, from memory: round 1 about 6 minutes a
/// pick and done near 11:20 PM ET, round 2 about 4, round 3 about 3, the
/// last day about 2.5 and done between 6:30 and 7 PM), after the
/// commissioner's ten-minute opening and with five minutes between rounds
/// on the same day. Rounds are counted on the board itself, so the
/// compensatory picks lengthen rounds 3-7 as they do; in a smaller world
/// each pick stands for the real picks it thins out. A day that would run
/// into the next one or past midnight is squeezed to fit (the older drafts).
pub(crate) fn pick_stamps(year: i32, board: &[(usize, u32)], scale: f64, starts: [Moment; 3]) -> Vec<Moment> {
    let stands_for = 1.0 / scale.clamp(0.01, 1.0);
    let day = night_of;
    let mut at = [10.0f64, 0.0, 0.0];
    let mut mins = Vec::with_capacity(board.len());
    let mut last = 0;
    for &(_, r) in board {
        let j = day(r);
        if last != 0 && r != last && day(last) == j {
            at[j] += 5.0;
        }
        mins.push((j, at[j]));
        let share = if r <= 3 { 0.6 } else { 0.5 };
        at[j] += share * super::scouting::live::clock_minutes(year, r) as f64 * stands_for;
        last = r;
    }
    let room = |j: usize| -> f64 {
        let end = if j < 2 && starts[j + 1].date == starts[j].date {
            starts[j + 1]
        } else {
            Moment::at(starts[j].date, 23, 59)
        };
        (starts[j].date.days_to(end.date) * 1440 + end.minute as i32 - starts[j].minute as i32) as f64 - 10.0
    };
    let squeeze: Vec<f64> = (0..3).map(|j| (room(j) / at[j].max(1.0)).min(1.0)).collect();
    mins.into_iter().map(|(j, m)| starts[j].add_minutes((m * squeeze[j]) as i32)).collect()
}

/// A draft under way: the order, who's left, every club's board and what has
/// happened so far. Kept on the world while your war room is open, so a save
/// made mid-draft carries on (people keep their places until the draft ends).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct DraftRun {
    pub year: i32,
    /// Each slot's club and round.
    pub board: Vec<(usize, u32)>,
    /// Who's left, best first by the public grade (aligned).
    pub pool: Vec<(usize, f64)>,
    pub boards: Vec<super::pro::scouts::Board>,
    pub public_rank: std::collections::HashMap<usize, usize>,
    /// Each pick: the player, the pick, the club and why.
    pub picked: Vec<(usize, u32, usize, String)>,
    pub traded_up: std::collections::HashSet<u32>,
    /// Draft-day trades: (buyer, seller, pick, what was given, and in a save
    /// made mid-draft before 2026-12-23 next year's round given with it;
    /// `futures` holds them now).
    pub swaps: Vec<(usize, usize, u32, String, Option<u32>)>,
    /// Later drafts' picks given in those trades: (the trade's place in
    /// `swaps`, draft year, round), each the buyer's own.
    #[serde(default)]
    pub futures: Vec<(usize, i32, u32)>,
    /// This draft's slots the buyer gave in those trades: (the trade's place
    /// in `swaps`, the slot on the board).
    #[serde(default)]
    pub gave: Vec<(usize, usize)>,
    pub slides: Vec<(usize, usize, u32)>,
    /// The next pick, from 1.
    pub next: u32,
    /// The clubs' hunts (SK67): (club, the man's place in the people list).
    #[serde(default)]
    pub hunts: Vec<(usize, usize)>,
    /// The last pick on the books (each night's picks join their clubs
    /// that night).
    #[serde(default)]
    pub committed: u32,
    /// The jobs each club's coaches want filled, as its front office heard
    /// them when the draft opened (logic lane L4, `pro::coaches_needs`): each
    /// club's starters first at each position. A pick at the position
    /// answers one (`called_need`). A save made mid-draft before this
    /// carries on with none.
    #[serde(default)]
    pub called: Vec<super::pro::Called>,
    /// The league's middle weakest starter at each position when the draft
    /// opened (`league::starter_lines`), which each club's need reads its
    /// own against. Empty in a save made mid-draft before this: the one line
    /// for every position.
    #[serde(default)]
    pub lines: Vec<f64>,
    /// Whether each club had a franchise quarterback when the draft
    /// opened (`franchise_qb`). Empty in a save made mid-draft before this:
    /// read on the night.
    #[serde(default)]
    pub franchise: Vec<bool>,
    /// Each club's need at quarterback for the man it had when the draft
    /// opened, read by his play as well as his rating (`pro::passers`).
    /// Empty in a save made mid-draft before this: the depth chart's need.
    #[serde(default)]
    pub passers: Vec<Option<f64>>,
    /// The league's middle man at each backup place at each position when
    /// the draft opened (`league::depth_lines`), which each club's depth is
    /// read against late in the draft. Empty in a save made mid-draft
    /// before this: only its empty places count.
    #[serde(default)]
    pub depth_lines: Vec<Vec<f64>>,
    /// The class's kickers, punters and long snappers (places in the people
    /// list), whom each club reads beside one another
    /// ([`DraftRun::over_free_man`]).
    #[serde(default)]
    pub specialists: Vec<usize>,
    /// The observed draft's spring snapshot (`observed::Opening`): each
    /// club's camp and how well it is set at quarterback when the draft
    /// opened. None with the observed draft off.
    #[serde(default)]
    pub opening: Option<super::observed::Opening>,
}

impl DraftRun {
    /// A club's need at a position from its depth chart alone, against the
    /// league's line there.
    pub fn need(&self, team: &crate::league::Team, pos: Position) -> f64 {
        let line = self.lines.get(pos.index()).copied().unwrap_or(crate::career::STARTER_LINE);
        crate::career::need_planned(team, pos, line, 0)
    }
    /// Club `t`'s need at `pos` once it has drafted `planned` men there
    /// tonight (`career::need_planned`). A club whose quarterback the league
    /// reads as a franchise man on his tape and his numbers needs no
    /// other (`franchise_qb`); any other club reads the passer it has by his
    /// play too, until it has drafted one.
    pub fn need_planned(&self, w: &World, t: usize, pos: Position, planned: usize) -> f64 {
        if pos == Position::QB && self.franchise.get(t).copied().unwrap_or_else(|| franchise_qb(w, t)) {
            return crate::career::FRANCHISE_NEED;
        }
        if pos == Position::QB
            && planned == 0
            && let Some(&Some(need)) = self.passers.get(t)
        {
            return need;
        }
        let line = self.lines.get(pos.index()).copied().unwrap_or(crate::career::STARTER_LINE);
        crate::career::need_planned(&w.nfl[t], pos, line, planned)
    }
    /// Club `t`'s need at `pos` at a pick in `round`, from its depth chart:
    /// its starting job and the places behind it, each as far as a pick of
    /// the round answers it (`career::need_in_round`). A specialist's one
    /// job counts whole.
    pub fn need_at_pick(&self, w: &World, t: usize, pos: Position, round: u32) -> f64 {
        let made = self.made_at(w, t, pos);
        let mut starter = self.need_planned(w, t, pos, made);
        if pos.is_specialist() {
            return starter;
        }
        if pos == Position::QB && starter <= crate::career::FRANCHISE_NEED {
            starter = crate::career::franchise_need_in_round(round, made);
        }
        crate::career::need_in_round(starter, self.depth_need(w, t, pos), round)
    }
    /// Club `t`'s need for men behind its starters at `pos`
    /// (`career::depth_need`).
    pub fn depth_need(&self, w: &World, t: usize, pos: Position) -> f64 {
        let lines = self.depth_lines.get(pos.index()).map_or(&[][..], |l| l);
        crate::career::depth_need(&w.nfl[t], pos, lines)
    }
    /// As much of a `need` at a specialist's spot as a man graded `g` there
    /// answers at `pick`: his lead, on the need's own step, over the best man
    /// the club could still sign once the draft is over. Each man left at
    /// the spot, as the club reads him (`read`), is gone by then or not by
    /// where the public has him against the picks still to come. The whole
    /// need in a save made mid-draft before 2026-12-24.
    pub fn over_free_man(
        &self,
        w: &World,
        pos: Position,
        need: f64,
        g: f64,
        pick: u32,
        read: impl Fn(usize) -> Option<f64>,
    ) -> f64 {
        if need <= 0.0 {
            return need;
        }
        let picks = self.board.len().saturating_sub(pick as usize);
        let mut men: Vec<(f64, f64)> = self
            .specialists
            .iter()
            .filter(|&&i| w.people[i].player.position == pos && !self.picked.iter().any(|x| x.0 == i))
            .filter_map(|&i| {
                let place = self.public_rank.get(&i)?.saturating_sub(self.picked.len());
                Some((read(i)?, super::pro::climb::gone_by(place, picks)))
            })
            .collect();
        men.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.same_cmp(&b.1)));
        let Some(&(last, _)) = men.last() else { return need };
        let (mut none, mut free) = (1.0, 0.0);
        for &(x, gone) in &men {
            free += none * (1.0 - gone) * x;
            none *= gone;
        }
        need.min((g - free - none * last).max(0.0) / crate::career::NEED_STEP)
    }
    /// The men club `t` has drafted at `pos` tonight.
    pub fn made_at(&self, w: &World, t: usize, pos: Position) -> usize {
        self.picked.iter().filter(|x| x.2 == t && w.people[x.0].player.position == pos).count()
    }
    pub fn slots(&self) -> usize {
        self.board.len()
    }
    /// The later picks given in trade `k`: (draft year, round).
    pub fn given(&self, k: usize) -> impl Iterator<Item = (i32, u32)> + '_ {
        let old = self.swaps[k].4.map(|r| (self.year + 1, r));
        old.into_iter().chain(self.futures.iter().filter(move |f| f.0 == k).map(|f| (f.1, f.2)))
    }
    /// Whether a club has given its pick in a later draft away tonight.
    pub fn promised(&self, club: usize, year: i32, round: u32) -> bool {
        (0..self.swaps.len()).any(|k| self.swaps[k].0 == club && self.given(k).any(|g| g == (year, round)))
    }
    pub fn done(&self) -> bool {
        self.next as usize > self.board.len() || self.pool.is_empty()
    }
}

/// Sets the draft up: the class moves to its pro positions, the pool in
/// public order, the slots with their owners, and every club's board.
pub(crate) fn draft_begin(w: &mut World) -> DraftRun {
    let demand = super::pro::demand(w);
    draft_begin_on(w, Some(&demand))
}

/// [`draft_begin`] with the boards' scale on what the league drafts for, or
/// with none on each position's own entrants and the one need line for every
/// position, as boards read before 2026-12-22 (`debug::draft_scales`).
pub(crate) fn draft_begin_on(w: &mut World, demand: Option<&[f64; crate::positions::POSITION_COUNT]>) -> DraftRun {
    let draft_year = w.year;
    let seed = w.options.seed as u64;
    // The combined grade has every test day by now, and it reads each man at
    // the position he played: nobody moves by a read of his ratings.
    let shown = super::grade::on(w);
    if shown {
        super::grade::board::read_class(w);
    }
    // The draft class moves to where the pro scouts project it.
    if w.logging() {
        for p in w.people.iter().filter(|p| p.stage == Stage::Declared) {
            if let Some(to) = p.cal.pro_position {
                let from = p.player.position;
                w.log_why(super::wlog::Why::PositionMove {
                    id: p.player.id,
                    from,
                    to,
                    from_fit: crate::positions::overall_for(from, &p.player.attributes),
                    to_fit: crate::positions::overall_for(to, &p.player.attributes),
                    by: "the pro scouts' projection",
                });
            }
        }
    }
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::Declared) {
        if let Some(to) = p.cal.pro_position.take() {
            let from = p.player.position;
            crate::athlete::set_position(&mut p.player, to);
            p.note(format!("Played {from} in college; pro scouts project him at {to}."));
        }
    }
    let mut declared: Vec<(usize, f64)> = Vec::new();
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::Declared
            && let Some(r) = p.cal.draft_read
        {
            declared.push((i, r.grade));
        }
    }
    let grades: std::collections::HashMap<usize, f64> = declared.iter().copied().collect();
    // This year's teams in last season's order; the draft's rounds and
    // expansion places by era (see `franchise`).
    let base: Vec<usize> = super::nfl_year::draft_order(w)
        .unwrap_or_else(|| crate::career::draft_order(&w.nfl, &mut w.rng))
        .into_iter()
        .filter(|&t| super::franchise::active_in(w, t, draft_year))
        .collect();
    let mut board = super::franchise::draft_board(
        draft_year,
        &base,
        w.options.scale,
        seed,
        &super::franchise::first_draft_in(w, draft_year),
    );
    // Traded picks to their owners and free agency's compensatory picks.
    let origs = super::pro::trades::board_owners(w, draft_year, &mut board, &base);
    let slots = board.iter().zip(&origs).map(|(s, &o)| (s.1 as u8, o as u8)).collect();
    w.market.picks.set_order(draft_year, slots);
    let declared_ids: Vec<usize> = declared.iter().map(|d| d.0).collect();
    let scale = if shown {
        super::draft_scale::DraftScale::priced(w)
    } else {
        super::draft_scale::DraftScale::on(
            &declared_ids.iter().map(|&i| (w.people[i].player.position, grades[&i])).collect::<Vec<_>>(),
            full_draft(w, board.len()),
            board.len(),
            demand.unwrap_or(&[0.0; crate::positions::POSITION_COUNT]),
        )
    };
    let mut pool: Vec<(usize, f64)> = declared_ids
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            let mut g = scale.of_man(p, p.player.position, grades[&i]);
            // (The combined grade's public read has its own miss in it.)
            if !shown {
                g += 1.0 * key_normal(seed ^ draft_year as u64, p.player.id as u64);
            }
            (i, g)
        })
        .collect();
    pool.sort_by(|a, b| b.1.same_cmp(&a.1));
    // Each club picks from its own board, read from its own scouts' files
    // (section 7, topic 9); the public grade only fills in what it barely saw.
    let mut boards = super::pro::scouts::boards(w, &pool, &scale);
    super::scouting::predraft::on_boards(w, &board, &mut boards);
    // The public's order prices each position and the spring's news on him
    // (his workout, his medicals), as its boards did all spring.
    let news = |i: usize| super::scouting::public::spring_news(w, w.people[i].player.id);
    let mut by_score: Vec<(usize, f64)> =
        pool.iter().map(|&(i, g)| (i, scale.score(w.people[i].player.position, g + news(i)))).collect();
    by_score.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    let public_rank = super::pro::scouts::public_ranks(&by_score);
    let places = super::scouting::places(w);
    // The observed draft hunts nobody: a club's hunt reads a man's stars and
    // its scouts' read of him, not his record.
    let observed = super::observed::on(w);
    let hunts = if observed {
        Vec::new()
    } else {
        super::hunt::ai::club_hunts(w, draft_year)
            .into_iter()
            .filter_map(|(t, id)| places.get(&id).map(|&i| (t, i)))
            .collect()
    };
    // The needs meeting before the draft: every club's coaches make their
    // calls against the league's marks as they stand when the draft opens,
    // read once for every club (`LevelMarks::nfl`), as at the cutdown.
    let marks = super::folk::roster_call::LevelMarks::nfl(w);
    let mut clubs: Vec<usize> = board.iter().map(|s| s.0).collect();
    clubs.sort_unstable();
    clubs.dedup();
    let called = clubs.into_iter().flat_map(|t| super::pro::coaches_needs(w, t, Some(&marks))).collect();
    let lines = demand.map_or(Vec::new(), |_| crate::league::starter_lines(&w.nfl).to_vec());
    let franchise = (0..w.nfl.len()).map(|t| franchise_qb(w, t)).collect();
    let depth_lines = crate::league::depth_lines(&w.nfl);
    let specialists = declared_ids.into_iter().filter(|&i| w.people[i].player.position.is_specialist()).collect();
    DraftRun {
        year: draft_year,
        board,
        pool,
        boards,
        public_rank,
        next: 1,
        hunts,
        called,
        lines,
        franchise,
        passers: super::pro::passers::needs(w),
        depth_lines,
        specialists,
        opening: observed.then(|| super::observed::Opening::new(w)),
        ..Default::default()
    }
}

/// The coaches' part of a club's need at a position at its pick: their
/// next open call there (`DraftRun::called`, a starter's job before a
/// place behind him), each man the club has drafted at the position so
/// far answering one, whatever his round: the club has drafted its man
/// over him (logic lane L4; proposed, not confirmed).
pub(crate) fn called_need<'a>(w: &World, run: &'a DraftRun, t: usize, pos: Position) -> Option<&'a super::pro::Called> {
    let mut open = run.called.iter().filter(|c| c.club == t && c.pos == pos).peekable();
    open.peek()?;
    let made = run.picked.iter().filter(|x| x.2 == t && w.people[x.0].player.position == pos).count();
    open.nth(made)
}

/// Whether club `t` has a franchise quarterback as the league reads him,
/// before his years are a need (`career::old_at`): 82 or better on his tape,
/// his numbers and his name (`market::consensus`, the depth chart's mark in `career::need_planned`),
/// or a Pro Bowl in either of his last two seasons. What he has shown counts
/// as the club has seen it, not only his rating: real clubs with a Pro Bowl
/// starter 31 or younger took a quarterback in rounds 1-3 about once in
/// seven drafts (Mills 2021, Hooker 2023, Milroe 2025). So does a man the
/// club itself drafted to be that, until he has had his chance
/// (`pro::plans_on_quarterback`): without it a club forgot its plan
/// overnight and took another the year after.
pub fn franchise_qb(w: &World, t: usize) -> bool {
    if super::pro::plans_on_quarterback(w, t) {
        return true;
    }
    let year = w.year;
    w.clubs.get(t).is_some_and(|c| {
        c.roster.iter().any(|&i| {
            let p = &w.people[i];
            let Some(pro) = p.pro.as_ref() else { return false };
            let honored = pro.seasons.iter().any(|s| s.year >= year - 2 && (s.pro_bowl || s.all_pro > 0));
            p.player.position == Position::QB
                && p.player.age < crate::career::old_at(Position::QB)
                && pro.status == super::pro::Status::Roster
                && (honored || super::pro::market::consensus(w, i) >= crate::career::FRANCHISE_QB)
        })
    })
}

/// The men a club weighs at its pick, by their places in the pool: the
/// best 300 left on the public order, plus the best 60 left on its own
/// board below them (a club can take anyone on its board, so a sleeper
/// its scouts love is in reach; proposed, not confirmed: 60).
pub(crate) fn candidates(run: &DraftRun, t: usize) -> Vec<usize> {
    const PUBLIC: usize = 300;
    const OWN: usize = 60;
    let mut out: Vec<usize> = (0..run.pool.len().min(PUBLIC)).collect();
    if let Some(b) = run.boards.get(t) {
        let mut own: Vec<(f64, usize)> = run
            .pool
            .iter()
            .enumerate()
            .skip(PUBLIC)
            .filter_map(|(idx, x)| b.grade.get(&x.0).map(|&g| (g, idx)))
            .collect();
        let by = |a: &(f64, usize), b: &(f64, usize)| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1));
        if own.len() > OWN {
            own.select_nth_unstable_by(OWN - 1, by);
            own.truncate(OWN);
        }
        own.sort_by_key(|x| x.1);
        out.extend(own.into_iter().map(|x| x.1));
    }
    out
}

/// The draft's picks at full size: a small world's few picks stand for a
/// whole draft, and its class is a bigger share of a full one than its
/// picks are, so specialists are placed against the full draft (a small
/// world's 13 picks once took a kicker 5th).
pub(crate) fn full_draft(w: &World, slots: usize) -> usize {
    (slots as f64 / w.options.scale.max(0.01)).round() as usize
}

/// A club's value of a prospect at a pick (value, position worth, need,
/// board grade), or None if it won't take him.
/// Board points a club takes off an academy graduate for each year he would
/// serve before he plays: a rookie deal runs four years, so two years away
/// cost half of it, his sharpness and the chance he never comes back
/// (Roger Staubach went in the 10th round, Caleb Campbell in the 7th).
/// Proposed, not confirmed.
pub const SERVICE_WAIT_COST: f64 = 4.0;

pub(crate) fn draft_value(w: &World, run: &DraftRun, t: usize, i: usize, pick: u32) -> Option<(f64, f64, f64, f64)> {
    if super::observed::on(w) {
        return observed_value(w, run, t, i, pick);
    }
    let round = run.board.get(pick as usize - 1).map_or(7, |s| s.1);
    let b = run.boards.get(t)?;
    if b.dnd.contains(&i) {
        return None;
    }
    let g = *b.grade.get(&i)?;
    let pos = w.people[i].player.position;
    // The club's need there: its front office's own read of the depth
    // chart and the job its coaches want filled (`called_need`, logic lane
    // L4), as far as this pick answers it.
    let need_here = club_need(w, run, t, pos, g, round, pick);
    // Kickers, punters and long snappers: a team drafts one only when its
    // own is below par or aging, and even then most are found after the
    // draft (fix list 1.11; proposed, not confirmed).
    if pos.is_specialist() && need_here <= 0.0 {
        return None;
    }
    // Nor does a club take two at one specialist position in one draft.
    if pos.is_specialist() && run.made_at(w, t, pos) > 0 {
        return None;
    }
    // The GM's style (trial 4 topic 6.5): some draft for need, some
    // take the best player left (proposed, not confirmed: a need weight
    // from 0.5 to 1.5, his own for his career).
    let style = 0.5 + key_uniform(0xD4A7, w.nfl[t].id as u64);
    let worth = super::draft_scale::worth(pos, g, round, pick, need_here, style);
    // The man a club hunts (SK67): it takes him at its pick, and trades up
    // for him, more readily.
    let hunt = if run.hunts.contains(&(t, i)) { super::hunt::HUNT_EDGE } else { 0.0 };
    let scarce = if pos == Position::QB { qb_scarcity(w, run, b, i, g, round, need_here) } else { 0.0 };
    // An academy graduate who would serve first (`service_years`).
    let wait =
        SERVICE_WAIT_COST * f64::from(super::ncaa::service_years(w, run.picked.iter().map(|x| x.0), i, run.year));
    Some((worth.total + hunt + scarce - wait, worth.position + scarce, worth.need, g))
}

/// Club `t`'s need for a man graded `g` at `pos` at a pick: its depth chart
/// with the men it has drafted there tonight and its coaches' next open call,
/// each as far as the pick answers it over a man signed after the draft
/// (sizes proposed, not confirmed).
///
/// - A starter's job and the places behind it, by what men picked in the
///   round turn into (`career::need_in_round`).
/// - A kicker, punter or long snapper has one job and nobody behind him,
///   and that job is filled whoever the club drafts: of 12 clubs a season
///   with a new kicker in week 1, 8 signed a veteran and as many undrafted
///   rookies as drafted ones won the rest (nflverse, 2014-2025). So a pick
///   answers it only by as much as he is better than the man the club would
///   sign for nothing (`DraftRun::over_free_man`), on the need's own step.
fn club_need(w: &World, run: &DraftRun, t: usize, pos: Position, g: f64, round: u32, pick: u32) -> f64 {
    let mut called = called_need(w, run, t, pos);
    let made = run.made_at(w, t, pos);
    let mut starter = run.need_planned(w, t, pos, made);
    // A club with its franchise quarterback has no job there for its coaches
    // to call: a call added on top read as a club without one.
    if pos == Position::QB && starter <= crate::career::FRANCHISE_NEED {
        starter = crate::career::franchise_need_in_round(round, made);
        if starter <= crate::career::FRANCHISE_NEED {
            return starter;
        }
        called = called.filter(|c| !c.starter);
    }
    if pos.is_specialist() {
        let need = starter + called.map_or(0.0, |c| c.need);
        let Some(b) = run.boards.get(t) else { return need };
        let read = |i: usize| b.grade.get(&i).copied().filter(|_| !b.dnd.contains(&i));
        return run.over_free_man(w, pos, need, g, pick, read);
    }
    // The coaches' call for a man in the two-deep counts whole in the rounds
    // clubs draft starters in, as it did, and as depth after them.
    let (first, behind) = called.map_or((0.0, 0.0), |c| {
        if c.starter || crate::career::drafts_starters(round) { (c.need, 0.0) } else { (0.0, c.need) }
    });
    crate::career::need_in_round(starter + first, run.depth_need(w, t, pos) + behind, round)
}

/// The one franchise chance (`draft_scale::franchise_chance`) on a club's own
/// board: only its best quarterback left, and only until the draft's first
/// quarterback is taken.
fn qb_scarcity(
    w: &World,
    run: &DraftRun,
    b: &super::pro::scouts::Board,
    i: usize,
    g: f64,
    round: u32,
    need: f64,
) -> f64 {
    if round > 2 || run.picked.iter().any(|x| w.people[x.0].player.position == Position::QB) {
        return 0.0;
    }
    let mut next: Option<f64> = None;
    for &(j, _) in &run.pool {
        if j == i || w.people[j].player.position != Position::QB || b.dnd.contains(&j) {
            continue;
        }
        let Some(&h) = b.grade.get(&j) else { continue };
        if h > g {
            return 0.0;
        }
        if next.is_none_or(|n| h > n) {
            next = Some(h);
        }
    }
    next.map_or(0.0, |h| super::draft_scale::franchise_chance(g, h, round, need))
}

/// The observed draft's value of a prospect at a pick: his number on the
/// club's board, which is where men with his grade at his position really go
/// (`grade::prices`), moved by the club's need. The need is Codex's
/// (its NFL draft system, setting d74): from the places in the club's camp
/// when the draft opened and the men it has taken since, never from its
/// men's ratings; its quarterback cover read from what anyone can see of
/// its passers; a third quarterback's cost. Sizes are proposed, not
/// confirmed.
fn observed_value(w: &World, run: &DraftRun, t: usize, i: usize, pick: u32) -> Option<(f64, f64, f64, f64)> {
    use super::pro::camp_jobs::{CampPlan, Jobs};
    let round = run.board.get(pick as usize - 1).map_or(7, |s| s.1);
    let b = run.boards.get(t)?;
    if b.dnd.contains(&i) {
        return None;
    }
    let g = *b.grade.get(&i)?;
    let pos = w.people[i].player.position;
    let slots = crate::league::depth_slots(pos);
    let opening = run.opening.as_ref();
    let jobs = opening
        .and_then(|o| o.plans.get(t))
        .map_or_else(|| CampPlan::new(w, t).jobs[pos.index()], |p| p.jobs[pos.index()]);
    let coverage =
        opening.and_then(|o| o.coverage.get(t).copied()).unwrap_or_else(|| super::pro::camp_jobs::qb_coverage(w, t));
    let made = run.made_at(w, t, pos);
    let filled = jobs.players + made;
    if filled >= Jobs::camp_limit(pos) {
        return None;
    }
    let held =
        w.market.pending.iter().filter(|d| d.offer.team == t && w.people[d.person].player.position == pos).count();
    // A job with nobody in it is the biggest hole; a camp short of bodies a
    // small one; a full room none.
    let open = slots.starters.saturating_sub(filled);
    let base = if open > 0 {
        2.0 + open.min(2) as f64
    } else if filled < slots.roster {
        0.5
    } else {
        -1.0
    };
    let call = called_need(w, run, t, pos);
    let mut need = base + call.map_or(0.0, |c| c.need);
    if pos.is_specialist() {
        // One job and nobody behind him: a man on the books fills it, so only
        // the coaches' call for a man over the starter makes a need (no
        // second camp leg).
        // The call stands where the starter's public numbers don't show him
        // at or above the league's middle man (a man unseen, or a snapper,
        // as the coaches say).
        if open == 0 {
            need = call
                .filter(|c| c.starter)
                .filter(|c| opening.and_then(|o| o.shows_below(w, c.i)) != Some(false))
                .map_or(0.0, |c| c.need);
        }
        if made > 0 || held > 0 || need <= 0.0 {
            return None;
        }
        // One job, filled whoever the club drafts: a pick answers it only by
        // as much as he beats the man it could sign for nothing (PR 1549).
        let read = |k: usize| b.grade.get(&k).copied().filter(|_| !b.dnd.contains(&k));
        need = run.over_free_man(w, pos, need, g, pick, read);
        if need <= 0.0 {
            return None;
        }
    } else {
        if pos == Position::QB {
            // A second quarterback tonight only after the third round, where
            // a club that took one early still adds a late passer to a thin
            // room (real: about one club in two drafts); the made penalties
            // below price him.
            if made > 0 && round <= 3 {
                return None;
            }
            // A proven or established starter tied to the club, or a start
            // promised to a man on its books, keeps quarterbacks out of the
            // first three rounds; a credible starter leaves the need low.
            let protected = coverage == 2;
            if coverage == 1 {
                need = need.min(-1.5);
            }
            if protected || jobs.promised > 0 {
                if round <= 3 || filled >= slots.roster {
                    return None;
                }
                need = need.min(-3.0);
            }
        }
        if filled >= slots.starters {
            // Keep distinct starting jobs valuable: another man at a room
            // the club has drafted into tonight needs a short depth chart.
            if made > 0 {
                if made >= slots.starters.max(2) && filled >= slots.roster {
                    return None;
                }
                let another_starter = made < slots.starters && call.is_some_and(|c| c.starter);
                need -= made as f64 * if another_starter { 1.5 } else { 4.0 };
            }
            if filled < slots.roster {
                need += 0.75 * (slots.roster - filled) as f64;
            } else {
                need -= (filled - slots.roster).min(4) as f64;
            }
            need -= held as f64 + jobs.promised.min(slots.starters) as f64;
        }
    }
    let style = 0.5 + key_uniform(0xD4A7, w.nfl[t].id as u64);
    // A club whose job is filled buys a man to sit: it pays a backup's price,
    // however good he is.
    let later = if pos == Position::QB && coverage >= 1 {
        (super::grade::size("QB_BACKUP", QB_BACKUP).same_ln() - super::grade::board::log_pick(g)).max(0.0)
    } else {
        0.0
    };
    let here = super::grade::board::for_club(g, need * style, later);
    let deep = if pos == Position::QB { super::observed::qb_depth_cost(filled, pick, round) } else { 0.0 };
    let wait =
        SERVICE_WAIT_COST * f64::from(super::ncaa::service_years(w, run.picked.iter().map(|x| x.0), i, run.year));
    // What his position is worth is in his number already; it is worked out
    // here for the pick's reason only.
    let position = super::draft_scale::position_value(pos, g) * crate::career::round_weight(round);
    Some((here - deep - wait, position, here - g, g))
}

/// The pick a club with a set or a credible starter puts on the best
/// quarterback to sit behind him. Set on 20 drafts of each of two mornings,
/// so that a draft takes about as many as real ones (proposed, not
/// confirmed).
const QB_BACKUP: f64 = 64.0;

/// One pick. `choice` is the player your war room took (a place in the
/// people list) when the pick is yours; `seat` is your club, which the AI
/// never trades with on its own (offers to you come through the war room).
/// Returns false once the draft is over.
pub(crate) fn draft_step(w: &mut World, run: &mut DraftRun, seat: Option<usize>, choice: Option<usize>) -> bool {
    if run.done() {
        return false;
    }
    let draft_year = run.year;
    let seed = w.options.seed as u64;
    let pick = run.next;
    let slot = pick as usize - 1;
    let round = run.board[slot].1;
    // A trade on the clock (topic 11): the clubs calling for this pick, each
    // for the man it wants, and what the club holding it takes.
    if choice.is_none()
        && seat != Some(run.board[slot].0)
        && let Some(sw) = super::pro::climb::on_clock(w, run, slot, seat)
        // In the observed draft a trade that hands the seller more of this
        // year's picks needs room in its camp for them.
        && (sw.slots.is_empty() || !super::observed::on(w) || observed_room_for_extra(w, run, sw.seller))
    {
        apply_swap(run, pick, &sw);
    }
    let t = run.board[slot].0;
    let found = match choice {
        Some(i) => run.pool.iter().position(|x| x.0 == i).map(|idx| {
            let (_, pv, need, g) = draft_value(w, run, t, i, pick).unwrap_or((
                0.0,
                0.0,
                0.0,
                run.boards.get(t).and_then(|b| b.grade.get(&i).copied()).unwrap_or(0.0),
            ));
            (idx, 0.0, pv, need, g)
        }),
        None => {
            let mut best: Option<(usize, f64, f64, f64, f64)> = None;
            for idx in candidates(run, t) {
                let i = run.pool[idx].0;
                let Some((v, pv, need, g)) = draft_value(w, run, t, i, pick) else { continue };
                if best.is_none_or(|b| v > b.1) {
                    best = Some((idx, v, pv, need, g));
                }
            }
            // Nobody on its short list it would take (a thin class, its
            // do-not-draft list): the best it would take from the rest.
            best.or_else(|| {
                run.pool.iter().enumerate().find_map(|(idx, &(i, _))| {
                    draft_value(w, run, t, i, pick).map(|(v, pv, need, g)| (idx, v, pv, need, g))
                })
            })
        }
    };
    let Some((idx, _, pv, need, g)) = found else {
        // A club with nobody it would take passes; the draft goes on for
        // the rest (real clubs that let the clock run out lose their turn,
        // never the league its draft).
        if choice.is_some() {
            return false;
        }
        run.next += 1;
        return !run.done();
    };
    // 3.16 an owner who overrules the draft room in round one for a big
    // name or a local hero (proposed, not confirmed: up to 15% of a
    // meddler's first-round picks). Your own picks are yours.
    let mut overruled = false;
    let idx = match w.clubs.get(t).map(|c| &c.office.owner) {
        Some(o)
            if choice.is_none()
                && round == 1
                && !super::observed::on(w)
                && key_uniform(seed ^ 0x0A3E ^ draft_year as u64, pick as u64) < o.draft_override * 0.15 =>
        {
            let state = super::franchise::era_in(w, t, draft_year).and_then(|e| super::geo::state_index(e.state));
            match run.pool.iter().take(40).position(|&(j, _)| {
                let p = &w.people[j];
                p.stars >= 5 || state.is_some_and(|s| p.home_state == s && p.stars >= 4)
            }) {
                Some(k) if k != idx => {
                    overruled = true;
                    k
                }
                _ => idx,
            }
        }
        _ => idx,
    };
    let (i, public) = run.pool.remove(idx);
    let g = if overruled { run.boards[t].grade.get(&i).copied().unwrap_or(public) } else { g };
    let pos = w.people[i].player.position;
    let team = &w.nfl[t];
    let why = if choice.is_some() {
        "your war room's pick".to_string()
    } else if overruled {
        "the owner overruled the draft room for a name he wanted".to_string()
    } else if run.traded_up.contains(&pick) && run.hunts.contains(&(t, i)) {
        format!("they traded up to pick {pick} for the man they had chased all year")
    } else if run.traded_up.contains(&pick) {
        format!("they traded up to pick {pick} to take him")
    } else if need >= 1.0 {
        // The coaches' call, where it carried the need (this pick is not
        // on the list yet, so it is the call he answers).
        match called_need(w, run, t, pos) {
            Some(c) if c.need >= run.need_planned(w, t, pos, run.made_at(w, t, pos)) => {
                let whose = if c.starter { "starter" } else { "backup" };
                format!("their coaches wanted a man over {}, their {whose} at {}", w.people[c.i].name, pos.name())
            }
            _ if super::observed::on(w) => format!("they needed {}", crate::text::with_article(pos.name())),
            _ if !pos.is_specialist() && {
                // The need is for the places behind the starters.
                let starter = run.need_planned(w, t, pos, run.made_at(w, t, pos));
                let depth = crate::career::need_in_round(0.0, run.depth_need(w, t, pos), round);
                depth > crate::career::need_in_round(starter.max(0.0), 0.0, round)
            } =>
            {
                format!("they were thin behind their starters at {}", pos.name())
            }
            _ => match team.weakest_starter(pos) {
                Some((weakest, _)) => format!(
                    "they needed {} (their weakest starter there was rated {weakest:.0})",
                    crate::text::with_article(pos.name())
                ),
                None => format!("they had no {} on the roster", pos.name()),
            },
        }
    } else if pv >= 2.0 {
        let save = (market_value(veteran_top5(pos), g) - rookie_cap_share(pick)) * 279.2;
        format!(
            "{} is a premium position: on his rookie deal he would save about {} a year against a veteran of his grade",
            crate::text::with_article(pos.name()),
            crate::numbers::money_said(save * 1e6)
        )
    } else {
        "he was the best player left on their board".to_string()
    };
    let rank = run.public_rank.get(&i).copied().unwrap_or(usize::MAX);
    let mut why = format!("{why}; their board grade {g:.1}, public {public:.1} ({})", ordinal_rank(rank));
    // An academy graduate who serves first joins nobody's depth chart yet.
    let serve = super::ncaa::service_years(w, run.picked.iter().map(|x| x.0), i, draft_year);
    if serve > 0 {
        why += &format!(", knowing he owes {serve} years of active duty first");
    } else {
        let player = &w.people[i].player;
        // The observed draft knows him by its board, not his rating.
        let known = if super::observed::on(w) { g } else { player.overall() };
        w.nfl[t].depth[pos.index()].push(crate::league::Member::background(known, player.age));
    }
    run.slides.push((i, rank, pick));
    run.picked.push((i, pick, t, why));
    run.next += 1;
    !run.done()
}

/// Whether club `t` has room in its camp for more of this year's picks: its
/// camp when the draft opened and every pick it holds in this draft, under
/// the offseason roster limit (Codex's `space_for_extra`).
fn observed_room_for_extra(w: &World, run: &DraftRun, t: usize) -> bool {
    let held = run.board.iter().filter(|x| x.0 == t).count();
    let camp = run.opening.as_ref().and_then(|o| o.plans.get(t)).map_or(0, |p| p.total);
    camp + held < w.rules.nfl_offseason as usize
}

/// Puts a trade on the board: the buyer takes this pick, the seller the
/// buyer's, plus what was added. Returns what was given, in words.
pub(crate) fn apply_swap(run: &mut DraftRun, pick: u32, sw: &super::pro::climb::Swap) -> String {
    run.board[pick as usize - 1].0 = sw.buyer;
    run.board[sw.their_slot].0 = sw.seller;
    for &q in &sw.slots {
        run.board[q].0 = sw.seller;
    }
    let what = sw.words();
    let k = run.swaps.len();
    run.futures.extend(sw.futures.iter().map(|&(y, r)| (k, y, r)));
    run.gave.push((k, sw.their_slot));
    run.gave.extend(sw.slots.iter().map(|&q| (k, q)));
    run.swaps.push((sw.buyer, sw.seller, pick, what.clone(), None));
    run.traded_up.insert(pick);
    what
}

/// After the last pick: the trades on the books, the undrafted rush (with
/// your war room's offers when you made them), every signing on its hour
/// and in the news, and the departments turning over.
pub(crate) fn draft_end(
    w: &mut World,
    mut run: DraftRun,
    seat_rush: Option<(usize, Vec<(usize, super::pro::scouts::Offer)>)>,
) -> Vec<(usize, super::pro::scouts::Offer)> {
    // The last night's picks go on the books first.
    commit_picks(w, &mut run);
    let draft_year = run.year;
    let y = w.dates.clone();
    let DraftRun { board, pool, boards: club_boards, public_rank, picked, slides, .. } = run;
    let slots = board.len();
    // What it took to go in rounds 1-2 and 3-4 this year, as overall ratings:
    // staffs read their own underclassmen against it (fix list 1.2).
    // Early entrants by where they went (the entry check).
    let early = |p: &Person| p.cal.declare_plan == Some(true) && !exhausted(p, &w.programs, draft_year);
    for &(i, pk, _, _) in &picked {
        if early(&w.people[i]) {
            w.log.early_drafted[board[pk as usize - 1].1.clamp(1, 7) as usize - 1] += 1;
        }
    }
    let early_left = pool.iter().filter(|x| early(&w.people[x.0])).count() as u32;
    w.log.early_drafted[7] += early_left;
    let mut drafted: Vec<f64> = picked.iter().map(|x| w.people[x.0].player.overall()).collect();
    drafted.sort_by(|a, b| b.same_cmp(a));
    if !drafted.is_empty() {
        let end_of = |r: u32| board.iter().rposition(|x| x.1 <= r).map_or(0, |k| k + 1);
        let at = |r: u32| drafted[end_of(r).min(drafted.len() - 1)];
        w.draft_bars = Some((at(2), at(4)));
    }
    for (i, rank, pick) in slides {
        super::pro::scouts::note_slide(w, &club_boards, i, rank, pick);
    }
    // The undrafted rush (topic 12): each club calls the best left on its
    // own board with its bonus pool; each player picks his path.
    // An academy graduate the rule of the year sends to serve first is
    // nobody's call in the rush: no club signs a man for two years from
    // now. While his academy has reserve places left, its best men left
    // may sign (`ncaa::service_wait`), one place each.
    let mut academy_taken: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for x in &picked {
        if let Some(c) = super::ncaa::academy_of(w, x.0) {
            *academy_taken.entry(c).or_default() += 1;
        }
    }
    let mut serving: std::collections::HashMap<usize, u8> = std::collections::HashMap::new();
    for x in &pool {
        let Some(c) = super::ncaa::academy_of(w, x.0) else { continue };
        let taken = academy_taken.entry(c).or_default();
        match super::ncaa::service_wait(draft_year, *taken) {
            0 => *taken += 1,
            n => {
                serving.insert(x.0, n);
            }
        }
    }
    let left: Vec<usize> = pool.iter().map(|x| x.0).filter(|i| !serving.contains_key(i)).collect();
    let offers: Vec<(usize, super::pro::scouts::Offer)> = if w.clubs.is_empty() {
        let n = ((slots as f64 * PIPELINE.udfa_ratio).round() as usize).min(left.len());
        let cap = super::pro::money::price_cap(draft_year);
        (0..n)
            .map(|k| {
                let wanted = 1.0 - k as f64 / n.max(1) as f64;
                let bonus = cap * 0.0009 * wanted * wanted + cap * 0.00002;
                let t = super::pro::undrafted_team(w, left[k]);
                (left[k], super::pro::scouts::Offer { team: t, bonus, guarantee: 0.0 })
            })
            .collect()
    } else {
        let limit = w.rules.nfl_offseason as usize;
        // Sandbox mode's roster limits: every call your war room makes has
        // room on your club (AI clubs keep the 90).
        let seat_calls =
            seat_rush.as_ref().filter(|s| super::front_office::roster_lifted(w, s.0)).map(|s| (s.0, s.1.len()));
        let mut room: Vec<usize> = (0..w.nfl.len())
            .map(|t| {
                if t < w.clubs.len() && super::franchise::active_in(w, t, draft_year) {
                    // The picks are on the roster already. The observed
                    // draft keeps a place or two for minicamp finds and counts
                    // the camp as a club does (`CampPlan::rush_room`).
                    let r = if super::observed::on(w) {
                        super::pro::camp_jobs::CampPlan::new(w, t).rush_room(limit)
                    } else {
                        limit.saturating_sub(w.clubs[t].roster.len())
                    };
                    match seat_calls {
                        Some((st, n)) if st == t => r.max(n),
                        _ => r,
                    }
                } else {
                    0
                }
            })
            .collect();
        super::pro::scouts::rush(w, &club_boards, &left, &mut room, seat_rush.as_ref())
    };
    let udfa = offers.len();
    w.market.year_mut(draft_year).udfa_signed += udfa as u32;
    let by_offer: std::collections::HashMap<usize, super::pro::scouts::Offer> = offers.iter().copied().collect();
    // The draft classes' tally (lane NB1).
    if w.tallying() {
        let rows: Vec<(usize, u32, u32, usize)> =
            picked.iter().map(|(i, pk, t, _)| (*i, *pk, board[*pk as usize - 1].1, *t)).collect();
        w.tally_draft(draft_year, &rows);
    }
    // Those nobody signed: a rookie minicamp tryout or two first (topic 12),
    // then the end of the road for most.
    let unsigned: Vec<usize> = left.iter().copied().filter(|i| !by_offer.contains_key(i)).collect();
    // Why nobody drafted him, where a reason stands out: in his story
    // before what came next, and in his college coach's letter.
    let whys: std::collections::HashMap<usize, String> = pool
        .iter()
        .filter_map(|&(i, _)| {
            let rank = public_rank.get(&i).copied().unwrap_or(usize::MAX);
            super::pro::passed_over::why(w, &club_boards, i, rank).map(|y| (i, y))
        })
        .collect();
    for (i, _) in &pool {
        if let Some(y) = whys.get(i) {
            w.people[*i].note(format!("Nobody drafted him. {y}"));
        }
    }
    let mut events: Vec<Event> = Vec::new();
    for &(i, _) in pool.iter() {
        if let Some(&o) = by_offer.get(&i) {
            book_signing(w, i, None, Some(o), 0, &board, draft_year, y.udfa_rush, &mut events);
        }
    }
    // The tryouts come a week later, for the places the rush left: a club
    // signs a man off them only with room under the offseason limit.
    let tried = super::scouting::pro::minicamp_tryouts(w, &unsigned, &club_boards);
    for &(i, public) in pool.iter() {
        match by_offer.get(&i) {
            Some(_) => {}
            None if tried.contains_key(&i) => {}
            None if serving.contains_key(&i) => serve_undrafted(w, i, serving[&i], public, draft_year),
            None => {
                let p = &mut w.people[i];
                p.stage = Stage::Done;
                p.note("Went undrafted and unsigned, and his football career ended.");
            }
        }
    }
    for e in events {
        w.calendar.post(e);
    }
    let udfa_text = format!("The undrafted free agent rush: {udfa} players sign within hours of the last pick.");
    w.calendar
        .post(Event::new(y.udfa_rush.date, CalLevel::Nfl, Kind::Signing, Loudness::Medium, udfa_text).at(y.udfa_rush));
    super::pro::passed_over::tell(w, &pool, &whys);
    super::scouting::after_draft(w, &board, &tried);
    super::pro::after_draft(w);
    super::pro::scouts::after_rush(w);
    super::franchise::clear_dark(w);
    offers
}

/// A public grade that would have drawn an undrafted call: an academy
/// graduate graded this high who must serve first may come back to the
/// league as a free agent when his active years are done (Brett Toth,
/// Army 2018, signed with the Eagles after his service). Below it, his
/// football ends at graduation. Proposed, not confirmed.
const SERVICE_FA_GRADE: f64 = 50.0;

/// An academy graduate nobody drafted, who serves before he could sign
/// (`ncaa::active_first`).
fn serve_undrafted(w: &mut World, i: usize, years: u8, public: f64, draft_year: i32) {
    let p = &mut w.people[i];
    let age = p.row_age();
    if public >= SERVICE_FA_GRADE {
        p.stage = Stage::Away;
        p.roads.away = Some(super::eligibility::Away {
            kind: super::eligibility::AwayKind::Service,
            until: (draft_year + i32::from(years)) as i16,
            program: None,
            rights: None,
        });
        p.note(format!(
            "Went undrafted at {age} and was commissioned on graduating: he owes {years} years of active duty before a club can sign him."
        ));
    } else {
        p.stage = Stage::Done;
        p.note(format!("Went undrafted at {age} and was commissioned on graduating; his football career ended."));
    }
}

/// Why an academy graduate could play at once in a draft year, for his note.
fn straight_words(draft_year: i32) -> &'static str {
    match draft_year {
        2016 => "the Defense Department's 2016 policy let him",
        2020..=2022 => "the 2019 presidential memorandum let him defer his service",
        _ => "the defense act's reserve route had a place for him",
    }
}

/// One signing on the books: a pick (`how`: pick, club, why) or an
/// undrafted free agent (`offer`), at its minute `when`. A pick out of a
/// service academy who owes `serve` years of active duty first goes to
/// serve, his rights held by the club that took him (`ncaa::active_first`).
#[allow(clippy::too_many_arguments)]
fn book_signing(
    w: &mut World,
    i: usize,
    how: Option<(u32, usize, String)>,
    offer: Option<super::pro::scouts::Offer>,
    serve: u8,
    board: &[(usize, u32)],
    draft_year: i32,
    when: Moment,
    events: &mut Vec<Event>,
) {
    let season = draft_year - 1;
    let c = w.people[i].college.unwrap();
    let school = w.program_name(c).to_string();
    let pick = how.as_ref().map(|h| h.0);
    let round = pick.map(|pk| board[pk as usize - 1].1);
    if let Some(r) = round {
        w.programs[c].draft_picks.push((draft_year, r));
    }
    let weight = match round {
        Some(1) => 1.0,
        Some(2 | 3) => 0.8,
        Some(_) => 0.5,
        None => 0.25,
    };
    credit_impact(w, i, c, weight, season);
    let team_name = how.as_ref().map(|h| w.nfl[h.1].name);
    let team_id = how.as_ref().map(|h| h.1);
    // An undrafted player signs where the rush took him.
    let udfa_team = offer.map(|o| o.team);
    let udfa_name = udfa_team.map_or("", |t| w.nfl[t].name);
    let academy = super::ncaa::service_academy(&w.programs[c]);
    let straight = straight_words(draft_year);
    let p = &mut w.people[i];
    p.stage = Stage::Pro;
    let age = p.row_age();
    match (how, round, team_name) {
        (Some((pk, _, why)), Some(r), Some(team)) => {
            p.note(format!("Drafted by the {team} in round {r} (pick {pk}) out of {school} at {age}: {why}."));
            if serve > 0 {
                p.note(format!(
                    "Commissioned on graduating, he began {serve} years of active duty; the {team} hold his rights on their reserve/military list until he is free to play."
                ));
            } else if academy {
                p.note(format!("Commissioned on graduating, he went straight to the reserve to play: {straight}."));
            }
            let loud = match pk {
                1 => Loudness::Huge,
                2..=10 => Loudness::Big,
                _ if r == 1 => Loudness::Medium,
                _ => Loudness::Small,
            };
            let text = format!("Pick {pk}: the {team} take {} ({}, {school}).", p.name, p.player.position);
            let mut e = Event::new(when.date, CalLevel::Nfl, Kind::DraftPick, loud, text)
                .at(when)
                .program(c)
                .person(p.player.id, &p.name)
                .school_link(c, &school);
            if pk == 1 {
                e = e.memorable();
            }
            if let Some(t) = team_id {
                e = e.team(t).club_link(t, team);
            }
            events.push(e);
        }
        _ => {
            p.note(format!("Signed with the {udfa_name} as an undrafted free agent out of {school} at {age}."));
            if academy {
                p.note(format!("Commissioned on graduating, he went straight to the reserve to play: {straight}."));
            }
        }
    }
    if w.recording {
        let mut a = Alumnus::from_person(p, draft_year, pick, false);
        a.nfl_team = team_name;
        w.alumni.push(a);
    }
    match (team_id, pick, round, udfa_team) {
        (Some(t), Some(pk), Some(r), _) if serve > 0 => {
            let p = &mut w.people[i];
            p.stage = Stage::Away;
            p.roads.away = Some(super::eligibility::Away {
                kind: super::eligibility::AwayKind::Service,
                until: (draft_year + i32::from(serve)) as i16,
                program: None,
                rights: Some(super::eligibility::Rights {
                    club: t as u16,
                    year: draft_year as i16,
                    round: r as u8,
                    pick: pk as u16,
                }),
            });
            w.log.service_picks += 1;
        }
        (Some(t), Some(pk), Some(r), _) => super::pro::join_drafted(w, i, t, draft_year, pk, r),
        (_, _, _, Some(t)) => {
            let o = offer.unwrap();
            let terms = super::pro::money::undrafted_offer(draft_year, o.bonus, o.guarantee);
            super::pro::join_undrafted(w, i, t, draft_year, &terms)
        }
        _ => {}
    }
}

/// The picks made since the last ones on the books (the six-part day: each
/// night's picks join their clubs that night and come out at their own
/// minutes): the trades on the clock, then each pick.
pub(crate) fn commit_picks(w: &mut World, run: &mut DraftRun) {
    let draft_year = run.year;
    let y = w.dates.clone();
    let from = run.committed;
    // Every pick's minute, from the board's own rounds (T1.5).
    let stamps = pick_stamps(draft_year, &run.board, w.options.scale, y.draft);
    // The trades on the clock, on the books and in the news, each at its
    // pick's minute: the deal is announced as the buyer goes on the clock.
    let upto = if run.done() { run.board.len() as u32 } else { run.next.saturating_sub(1) };
    for k in 0..run.swaps.len() {
        let (buyer, seller, pick, what, _) = run.swaps[k].clone();
        if pick <= from || pick > upto {
            continue;
        }
        let given: Vec<(i32, u32)> = run.given(k).collect();
        let night = stamps.get(pick as usize - 1).map_or(y.draft[0], |m| m.add_minutes(-2));
        // This draft's slots the buyer gave, then his later picks.
        let mut picks: Vec<(i32, u32, usize)> = run
            .gave
            .iter()
            .filter(|g| g.0 == k)
            .filter_map(|g| w.market.picks.slot(draft_year, g.1 as u32 + 1))
            .map(|(r, orig)| (draft_year, r, orig))
            .collect();
        for &(year, r) in &given {
            let orig = super::pro::trades::give_pick(w, buyer, seller, year, r).unwrap_or(buyer);
            picks.push((year, r, orig));
        }
        let got = w.market.picks.slot(draft_year, pick).map(|(r, orig)| (draft_year, r, orig)).into_iter().collect();
        let text = format!(
            "The {} trade up to pick {pick} with the {}, giving {what}.",
            w.nfl[buyer].name, w.nfl[seller].name
        );
        w.market.picks.trades.push(super::pro::trades::Trade {
            date: night.date,
            buyer,
            seller,
            player: u32::MAX,
            picks,
            change: None,
            text: text.clone(),
            agreed: None,
            got,
            men: Vec::new(),
        });
        let my = w.market.year_mut(draft_year);
        my.draft_trades += 1;
        let loud = if pick <= 10 { Loudness::Medium } else { Loudness::Small };
        w.calendar.post(
            Event::new(night.date, CalLevel::Nfl, Kind::Transfer, loud, text)
                .at(night)
                .team(buyer)
                .club_link(buyer, w.nfl[buyer].name)
                .club_link(seller, w.nfl[seller].name),
        );
    }
    let mut events: Vec<Event> = Vec::new();
    // Each pick with the years he serves first, read in pick order.
    let picks: Vec<(usize, u32, usize, String, u8)> = run
        .picked
        .iter()
        .enumerate()
        .filter(|(_, x)| x.1 > from)
        .map(|(k, x)| {
            let serve = super::ncaa::service_years(w, run.picked[..k].iter().map(|y| y.0), x.0, draft_year);
            (x.0, x.1, x.2, x.3.clone(), serve)
        })
        .collect();
    for (i, pk, t, why, serve) in picks {
        let when = stamps.get(pk as usize - 1).copied().unwrap_or(y.draft[2]);
        book_signing(w, i, Some((pk, t, why)), None, serve, &run.board, draft_year, when, &mut events);
    }
    for e in events {
        w.calendar.post(e);
    }
    run.committed = run.next.saturating_sub(1).max(from);
}

/// "12th on the public boards", or "unranked" for a player outside them.
fn ordinal_rank(rank: usize) -> String {
    if rank == usize::MAX {
        return "unranked publicly".to_string();
    }
    let n = rank + 1;
    let suffix = match (n % 10, n % 100) {
        (1, 11) | (2, 12) | (3, 13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix} on the public boards")
}

// --- Recruiting ---------------------------------------------------------------------

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Recruit {
    person: usize,
    /// How good his film is, in rating points, aligned by position.
    film: f64,
    /// The services' shared guess at his upside.
    projection: f64,
    visibility: f64,
    gpa: f64,
    juco_mover: bool,
    viral: bool,
    /// His physical gifts as measured (Dynamic Links, D3), in full links.
    #[serde(default)]
    gift: f64,
    /// How far film narrows him (SK1; 0 reads as 1).
    #[serde(default)]
    wide: f64,
    /// The services' shared lean from his tape (SK2, SK5), rating points.
    #[serde(default)]
    svc: f64,
}

/// What a full link is worth to a college staff, in film standard
/// deviations (D3; real staffs offer the freak before the services rank
/// him: about half a standard deviation for one full link, Claude's pick).
const STAFF_GIFT: f64 = 0.5;
/// What the services give the same gift, once they have seen him test.
const SERVICE_GIFT: f64 = 0.15;

/// Out-of-state offers a junior college makes in a year (proposed, not confirmed).
const JUCO_OUT_OF_STATE_OFFERS: usize = 15;

/// NCAA initial eligibility (note 6). Division I: a 2.3 core GPA qualifies;
/// 2.0-2.299 is an academic redshirt (he can sign, get aid and practice, but
/// not play in year one); under 2.0 he can't enroll. Division II: 2.2 and a
/// 2.0 partial qualifier. Junior colleges take anyone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Eligibility {
    Qualifier,
    AcademicRedshirt,
    NonQualifier,
}

/// Whether a recruit's transcript meets his division's academic line.
/// Division I asks 2.3 (2.0 for an academic redshirt) and Division II 2.2.
/// Division III has no initial-eligibility rule: the school's own admission
/// decides (`Program::admits`). The NAIA runs its own eligibility center: a
/// 2.3 high school GPA, or two of a 2.0 GPA, an 18 ACT and the top half of
/// his class (minor bug B8). Here 2.0 qualifies, as most who reach it meet
/// the test or the class rank (proposed, not confirmed); under it the
/// association lets him enroll and sit his first year, but the schools
/// themselves don't admit him. Junior colleges take anyone.
pub(crate) fn ncaa_tier(d: Division, gpa: f64) -> Eligibility {
    let full = match d {
        Division::JUCO | Division::D3 => return Eligibility::Qualifier,
        Division::NAIA => return if gpa >= 2.0 { Eligibility::Qualifier } else { Eligibility::AcademicRedshirt },
        Division::D2 => 2.2,
        _ => 2.3,
    };
    if gpa >= full {
        Eligibility::Qualifier
    } else if gpa >= 2.0 {
        Eligibility::AcademicRedshirt
    } else {
        Eligibility::NonQualifier
    }
}

/// The core GPA the NCAA reads (A30): through the class of 2020 a test score
/// had to match the GPA on the Division I sliding scale (2.3 with a 980 SAT,
/// 3.55 with 400; the 2021 and 2022 classes had tests waived, and they were
/// dropped in 2023). A score short of the scale drops him a tier: a would-be
/// qualifier becomes an academic redshirt (a partial qualifier), and below
/// that he can't enroll.
pub(crate) fn eligibility_gpa(gpa: f64, test: Option<u32>, sign_year: i32) -> f64 {
    let Some(score) = test else { return gpa };
    if sign_year > 2020 {
        return gpa;
    }
    let needed = 2.3 + (980.0 - score as f64) / 464.0;
    if gpa >= needed {
        gpa
    } else if gpa >= 2.3 {
        2.29
    } else {
        gpa.min(1.99)
    }
}

/// The least core GPA that lets him sign in Division I at all with the test
/// he has, as [`eligibility_gpa`] reads it: 2.0, and through the class of
/// 2020 where his score meets the sliding scale, at most the 2.3 from which
/// a short score still leaves him an academic redshirt.
pub(crate) fn line_to_sign(test: Option<u32>, sign_year: i32) -> f64 {
    match test {
        Some(score) if sign_year <= 2020 => clamp(2.3 + (980.0 - score as f64) / 464.0, 2.0, 2.3),
        _ => 2.0,
    }
}

/// How hard Division I pursues a recruit, 0-1, by how many of its schools
/// have offered him or hold his word: each is another academic staff that
/// reads his transcript with his counselor and keeps him on the way to
/// qualifying (retaken courses, summer school, another test), and each
/// works the harder the more he is worth to it, so it grows with the square:
/// 0.03 at one school, 0.22 at three, 0.89 at nine.
pub(crate) fn pursued(programs: &[Program], p: &Person) -> f64 {
    let c = &p.cal;
    let mut v: Vec<usize> =
        c.offers.iter().copied().chain(c.early_offers.iter().map(|o| o.0)).chain(c.commit.map(|x| x.0)).collect();
    v.sort_unstable();
    v.dedup();
    let n = v
        .iter()
        .filter(|&&j| programs.get(j).is_some_and(|g| matches!(g.division, Division::FBS | Division::FCS)))
        .count();
    1.0 - (-(n as f64 / PURSUED_SCHOOLS).same_powi(2)).same_exp()
}
/// The schools behind a recruit at which [`pursued`] reads 0.63.
const PURSUED_SCHOOLS: f64 = 6.0;
/// The chance a term's work lands for a recruit everyone pursues.
pub(crate) const PURSUED_WORK: f64 = 0.8;

/// The most a term of summer school and retaken courses lifts a core GPA.
pub(crate) const TERM_LIFT: f64 = 0.15;

/// A term's work on a senior short of an academic line: his core GPA after
/// it, if it moved. `line` is what he needs to sign at all. Within a term's
/// reach he gets over it, and further off he makes up part of the way; one
/// who can sign but would sit his first year works at the 2.3.
pub(crate) fn term_of_work(gpa: f64, line: f64, chance: f64, rng: &mut Rng) -> Option<f64> {
    let goal = if gpa < line { line } else { 2.3 };
    let short = goal - gpa;
    if short <= 0.0 || (gpa >= line && short > TERM_LIFT) || !rng.chance(chance) {
        return None;
    }
    Some(if short <= TERM_LIFT { goal + rng.range(0.0, 0.05) } else { gpa + TERM_LIFT * rng.range(0.5, 1.0) })
}

/// A term's work on the core courses of the class signing in `class`, with
/// the staffs that have offered already: a rising or a current junior short
/// of the NCAA's line ([`pursued`], [`term_of_work`]). One who hasn't sat the
/// test yet, in the years it counted, works at the 2.3 from which any score
/// lets him sign.
pub(crate) fn work_ahead(w: &mut World, class: i32) {
    // A boy whose summer school you saw has its grades on his record.
    let seen = super::classes::summers::seen(w);
    let programs = &w.programs;
    w.people.par_iter_mut().with_min_len(4096).for_each(|p| {
        let gpa = p.bg.gpa;
        let done = seen.binary_search(&p.player.id).is_ok();
        if done || p.stage != Stage::HighSchool || p.class_of != class || gpa >= 2.3 || p.cal.early_offers.is_empty() {
            return;
        }
        let line =
            if class <= 2020 && p.cal.test_score.is_none() { 2.3 } else { line_to_sign(p.cal.test_score, class) };
        let chance = PURSUED_WORK * pursued(programs, p);
        if let Some(up) = term_of_work(gpa, line, chance, &mut p.rng) {
            p.bg.gpa = up;
            let age = p.row_age();
            p.note(format!(
                "At {age}, summer school and retaken courses lifted his core GPA from {gpa:.2} to {up:.2}."
            ));
        }
    });
}

/// A school's academic support, 0-1: tutors, summer school, learning
/// specialists: the academic center (Capital lane C2, CP19).
fn academic_support(prog: &Program) -> f64 {
    clamp(0.3 + 0.7 * super::capital::rooms::academic(prog), 0.0, 1.0)
}

/// The real FBS roster `athlete::college_roster`'s counts add up to.
const REAL_ROSTER_TOTAL: f64 = 119.7;

/// A full squad at each level, walk-ons included (part C 7): about 120 in
/// FBS before the House limit, 108 in FCS, 115 in Division II, 107 in
/// Division III, 100 in the NAIA and 80 at a junior college (NCAA
/// participation counts over teams, from memory, to verify).
pub(crate) fn level_roster(d: Division) -> f64 {
    match d {
        Division::FBS => REAL_ROSTER_TOTAL,
        Division::FCS => 108.0,
        Division::D2 => 115.0,
        Division::D3 => 107.0,
        Division::NAIA => 100.0,
        Division::JUCO => 80.0,
    }
}

/// Specialists a staff keeps on scholarship (fix list 1.6): about one kicker
/// and one punter. The other kickers, the second punter and the long
/// snappers walk on (real: 65-82% of FBS specialists have no recruiting
/// record). Other levels do the same (proposed, not confirmed).
fn specialist_scholarships(pos: Position) -> f64 {
    match pos {
        Position::K | Position::P => 1.0,
        _ => 0.0,
    }
}

/// How far a staff goes past its plan at a position for a clearly better
/// recruit (fix list 1.3; proposed, not confirmed). Your own staff keeps it
/// too (`front_office::college::class_room`).
pub(crate) const OVER_PLAN: usize = 2;

/// A staff's class plan (fix list 1.1, 1.2, 1.6): how many it signs at each
/// position this year, on scholarship and as walk-ons, and the room it has.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct ClassPlan {
    scholarship: [usize; POSITION_COUNT],
    walk_on: [usize; POSITION_COUNT],
    /// Scholarship signees it can take this year.
    slots: usize,
    /// Roster places it keeps for walk-ons.
    walk_on_room: usize,
    /// Places under the limit open next fall, signees and walk-ons together.
    room: usize,
    /// The limit counts the whole roster (the House era), so a walk-on
    /// needs a place under it too.
    whole_roster: bool,
    /// Places open at each position next fall for a late walk-on: the
    /// depth a staff carries there less the players it expects back. Under
    /// a whole-roster limit that depth is the plan's target; under a
    /// scholarship limit it is a real full squad's, walk-ons included.
    open_at: [usize; POSITION_COUNT],
    /// The parts `room` and `slots` are made of (sanity check J7), so the
    /// ledger of what moved the class's places can name them: the men on
    /// the roster expected back (a sum of chances), the signees and signed
    /// transfers taking a place, the specialists' walk-on places the staff
    /// keeps under the limit, and the yearly signing cap left.
    back: f64,
    signed_places: usize,
    held: usize,
    cap_left: usize,
    /// The places at each position an AI staff keeps for the winter
    /// transfer window while it is still ahead (Cain's "January room",
    /// 2026-12-10): its read of the men there who will enter it
    /// (`transfer_out`), within the position's places in the class. A high
    /// schooler takes one only when the staff reads him at least as good as
    /// `jan_bar` there (`place_open`). Since 2026-12-23 they are `hold`
    /// spread over the positions, not only the men it expects to lose.
    #[serde(default)]
    jan: [usize; POSITION_COUNT],
    /// The places of the whole class the staff holds for the winter window's
    /// transfers: its head coach's habit (`transfer_habit`), less the
    /// transfers it has signed already. A total, since a class fills its
    /// `slots` long before every position's places are gone: kept by position
    /// alone, the other positions' recruits took them all.
    #[serde(default)]
    hold: usize,
    /// What the staff can expect a transfer to be at each position: the
    /// typical man the portal brought its level there last (`Habits::brings`),
    /// and at least the foot of its own two-deep next fall, as it reads who
    /// comes back (`two_deep_bar`).
    #[serde(default)]
    jan_bar: [f64; POSITION_COUNT],
}

impl ClassPlan {
    /// A walk-on place for a recruit whose commitment fell through on
    /// signing day: one the plan keeps at his position, or a place at his
    /// position on the roster as it stands after the matching (`taken`:
    /// scholarships and walk-ons in the class; `at`: the same at his
    /// position).
    fn late_walk_on(&self, i: usize, taken: [usize; 2], at: [usize; 2]) -> bool {
        let planned = self.walk_on_open(i, taken[1], at);
        let under_limit = !self.whole_roster || taken[0] + taken[1] < self.room;
        planned || (under_limit && at[0] + at[1] < self.open_at[i])
    }

    /// A planned walk-on place at a position: under a scholarship limit
    /// the plan counts walk-ons alone; under a whole-roster limit a
    /// position's walk-ons fill what its signees leave of its target.
    fn walk_on_open(&self, i: usize, taken_walk_on: usize, at: [usize; 2]) -> bool {
        let shared = self.whole_roster && !Position::ALL[i].is_specialist();
        let at_pos = if shared { at[0] + at[1] } else { at[1] };
        taken_walk_on < self.walk_on_room && at_pos < self.walk_on[i]
    }

    /// Whether a scholarship place at position `i` is open to a recruit the
    /// staff reads at `worth` next fall (`first_fall`), with `taken` of the
    /// position's places and `class` of the class's already taken: the places
    /// it doesn't hold for the winter window are open to anyone it offers, a
    /// held one only to a recruit who would play there next fall as well as
    /// the transfer it can expect there (Cain 2026-12-10: keeping a place must
    /// never make a staff pass on a recruit good enough and later sign a worse
    /// or equal player). Specialists hold none.
    fn place_open(&self, i: usize, taken: usize, class: usize, worth: f64) -> bool {
        let all = self.scholarship[i];
        let free = Position::ALL[i].is_specialist() || class < self.slots.saturating_sub(self.hold);
        (free && taken < all.saturating_sub(self.jan[i])) || (taken < all && worth >= self.jan_bar[i])
    }
}

/// How much of the way from his film to the ceiling the staff reads in him a
/// recruit is on average over his college seasons, as a staff grades a
/// commitment beside a transfer (`jan_worth`): about 0.3 of what is left
/// closes each year, so his four seasons average 0.56 of the way (proposed,
/// not confirmed).
pub(crate) const JAN_ROAD: f64 = 0.56;

/// What a recruit gives a staff a season, on average, while he is there,
/// from his film to the ceiling it reads in him (`JAN_ROAD`): how it grades
/// a commitment against the rest of its class when a transfer wants his
/// place (`portal_room`).
pub(crate) fn jan_worth(film: f64, ceiling: f64) -> f64 {
    film + JAN_ROAD * (ceiling - film).max(0.0)
}

/// How much of the way from his film to that ceiling a recruit is by his
/// first fall (proposed, not confirmed: the first of the yearly steps of
/// `JAN_ROAD`).
const FIRST_FALL_ROAD: f64 = 0.3;

/// A recruit as a staff weighs him for a place it holds for a transfer: what
/// he would be next fall, the day the transfer would play. Until 2026-12-23
/// he was read at his average over four seasons (`jan_worth`) against a man
/// who helps now, and nearly every recruit of a Power 4 class cleared the
/// foot of its two-deep.
fn first_fall(film: f64, ceiling: f64) -> f64 {
    film + FIRST_FALL_ROAD * (ceiling - film).max(0.0)
}

/// The least a transfer a staff takes at a position would be (the January
/// room): the man at the foot of its two-deep there next fall, from `men`
/// (each man's play and his chance of being back), those likelier back than
/// not; with fewer than a two-deep back, the typical man it has back
/// (`typical`), since a transfer there walks into its two-deep.
fn two_deep_bar(men: &mut [(f64, f64)], slots: usize, typical: f64) -> f64 {
    men.sort_by(|a, b| b.0.same_cmp(&a.0));
    let back: Vec<f64> = men.iter().filter(|m| m.1 >= 0.5).map(|m| m.0).collect();
    back.get(2 * slots.max(1) - 1).copied().unwrap_or(typical)
}

/// The share of programs a year where a student makes the team at an open
/// tryout (topic 5.5; proposed, not confirmed: one in twelve in FBS and FCS,
/// one in six below, where squads are bigger and the bar lower).
fn tryout_sticks(d: Division) -> f64 {
    match d {
        Division::FBS | Division::FCS => 0.08,
        Division::JUCO => 0.0,
        _ => 0.16,
    }
}

/// Fall camp (topic 5): walk-ons who played their way into the two-deep go
/// on scholarship where one is free (5.4), and a few students make a team
/// at an open tryout, the best of the state's new graduates who never
/// signed (5.5). Division III, the service academies and the leagues
/// without athletic aid (the Ivy League, the Pioneer League, the Patriot
/// League before 2013: `ncaa::aid`) give none, so their walk-ons stay as
/// they are.
pub(crate) fn camp_walk_ons(w: &mut World) {
    let season = w.year;
    w.rebuild_rosters();
    // Your program's walk-ons are your call (lane B): your staff names the
    // ones who earned it, and you hold your own tryout.
    let mine = fo::program(w);
    let mut word: Option<(usize, Vec<usize>, usize)> = None;
    let mut awards: Vec<(usize, usize)> = Vec::new();
    for (j, prog) in w.programs.iter().enumerate() {
        let no_aid = prog.division == Division::D3 || super::ncaa::aid(prog, season) != super::ncaa::Aid::Athletic;
        if !prog.plays(season) || no_aid {
            continue;
        }
        let limit = super::ncaa::roster_limits(prog, season).0;
        let college = |i: &usize| w.people[*i].stage == Stage::College;
        let on_aid = prog.roster.iter().filter(|i| college(i) && !w.people[**i].walk_on).count();
        // Under the House limit any man on the roster may be on scholarship,
        // and one of its designated men stays exempt on it
        // (`counts::takes_a_place`), so nothing caps the awards.
        let whole = super::ncaa::whole_roster_limit(prog, season);
        let free = if whole { usize::MAX } else { limit.saturating_sub(on_aid) };
        if free == 0 {
            continue;
        }
        let mut cands: Vec<(f64, usize)> = prog
            .roster
            .iter()
            .copied()
            .filter(|i| college(i))
            // His role from a season here, not his high school's (lane B).
            .filter(|&i| w.people[i].walk_on && fo::walk_ons::in_two_deep(w, i, j))
            .map(|i| (w.people[i].last_performance.get().unwrap_or(w.people[i].player.overall()), i))
            .collect();
        cands.sort_by(|a, b| b.0.same_cmp(&a.0));
        // A team keeps one long snapper on scholarship at most (trial 8
        // finding 9: real teams usually have one): a walk-on snapper earns
        // one only when no snapper on the roster has it.
        let snap = |i: usize| w.people[i].player.position == Position::LS;
        let mut snapper_on_aid = prog.roster.iter().any(|&i| college(&i) && !w.people[i].walk_on && snap(i));
        let mut given = 0;
        let mut earned = Vec::new();
        for &(_, i) in &cands {
            if given == free {
                break;
            }
            if snap(i) {
                if snapper_on_aid {
                    continue;
                }
                snapper_on_aid = true;
            }
            earned.push(i);
            given += 1;
        }
        if Some(j) == mine {
            word = Some((j, earned, free));
        } else {
            awards.extend(earned.into_iter().map(|i| (j, i)));
        }
    }
    if let Some((_, earned, free)) = word {
        fo::walk_ons::camp_word(w, &earned, free);
    }
    for (j, i) in awards {
        let name = w.programs[j].real_name.clone();
        let fbs = w.programs[j].division == Division::FBS;
        let p = &mut w.people[i];
        p.walk_on = false;
        let age = p.row_age();
        p.note(format!(
            "Earned a scholarship at {name} in fall camp at {age}, after playing his way into the two-deep."
        ));
        w.log.walk_on_scholarships += 1;
        if fbs && w.recording && p.last_role == Some(PlayingTime::Starter) {
            let text = format!("{name} puts former walk-on {} ({}) on scholarship.", p.name, p.player.position);
            let e = Event::new(w.today, CalLevel::College, Kind::Signing, Loudness::Small, text)
                .program(j)
                .person(p.player.id, &p.name)
                .school_link(j, &name);
            w.calendar.post(e);
        }
        let id = w.people[i].player.id;
        super::folk::bonds::scholarship(w, id);
    }
    // Open tryouts: the best new graduates in each state who never signed.
    let mut by_state: Vec<Vec<(f64, usize)>> = vec![Vec::new(); w.states.len()];
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::Done && p.class_of == season && p.path.is_empty() && p.college.is_none() {
            let s = w.high_schools[p.hs].state;
            by_state[s].push((p.player.overall(), i));
        }
    }
    for list in by_state.iter_mut() {
        list.sort_by(|a, b| b.0.same_cmp(&a.0));
        list.truncate(20);
    }
    let seed = w.options.seed as u64 ^ (season as u64) << 20 ^ 0x7A1C;
    for j in 0..w.programs.len() {
        let prog = &w.programs[j];
        if !prog.plays(season) || key_uniform(seed, j as u64) >= tryout_sticks(prog.division) || Some(j) == mine {
            continue;
        }
        let Some((_, i)) = by_state[prog.state].first().copied() else { continue };
        by_state[prog.state].remove(0);
        let name = prog.real_name.clone();
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(j);
        p.path.push(j);
        p.walk_on = true;
        let age = p.row_age();
        p.note(format!("Made the team at {name} at an open tryout at {age}, a student nobody had recruited."));
        w.kept.note_college(i, j);
        w.log.tryouts += 1;
    }
    w.rebuild_rosters();
}

pub(crate) use super::counts::takes_a_place;

/// Each program's places taken under its limit in `season`, the season the
/// portal's entrants play next (`takes_a_place`): the players who return,
/// the recruits signed for it and the ones committed and not yet signed
/// (`counts::commit_place`), since a staff holds its commitments' places
/// when it counts its room for transfers. A senior with no season left, a player
/// in the portal himself and a junior college player signed with a
/// four-year school are leaving, so their places are open to transfers, as
/// a staff counts them (minor bug 131: with them counted, a full roster in
/// December had no room until its seniors left in January, and the good
/// transfers it would have taken went to the FCS).
pub(crate) fn counted_rosters(w: &World, season: i32) -> Vec<usize> {
    // Whole counts, worked out on all cores (world speed lane). The rules
    // are the counts module's, so a screen's count of next fall's places
    // (`counts::places_next`, the men back, the signees and the unsigned
    // commitments) is this number.
    let cut = fo::planned::leaving_before(w, season);
    let mut n: Vec<usize> = w
        .programs
        .par_iter()
        .enumerate()
        .map(|(j, prog)| {
            let whole = super::ncaa::whole_roster_limit(prog, season);
            prog.roster
                .iter()
                .filter(|&&i| super::counts::returns_to_a_place(w, &w.people[i], j, whole, season))
                .filter(|&&i| cut.binary_search(&w.people[i].player.id).is_err())
                .count()
        })
        .collect();
    // The signees and the unsigned commitments: before the January window
    // counted only the signees, so the window's transfers took the places
    // the commitments held, and in February about three in four of them
    // found no place and signed elsewhere (seed 401, lane J15).
    let signees: Vec<usize> = w
        .people
        .par_iter()
        .with_min_len(4096)
        .filter_map(|p| super::counts::signee_place(w, p, season).or_else(|| super::counts::commit_place(w, p, season)))
        .collect();
    for j in signees {
        n[j] += 1;
    }
    n
}

/// When the staff reads its roster for a signing stage (T5.2): what this
/// season still adds to everyone's count and whether the winter portal is
/// still ahead. The seasons a player gets come from his division and the
/// season (`eligibility::seasons_allowed`, minor bug B9).
#[derive(Clone, Copy, Debug)]
struct RosterRead {
    /// The era's transfer flow for the winter window after the season just
    /// played (`era_factor`), which the world's own portal draws use.
    portal_era: f64,
    /// Where the season before the class's fall stands for everyone's count.
    played: Played,
    /// Past the early-entry deadline: whoever declared has left the roster
    /// (`Stage::Declared`), so those still on it stay.
    draft_settled: bool,
    /// The winter transfer window is still to come.
    window_ahead: bool,
    /// The men with a fifth season to take or leave have still to choose
    /// (`extra_year`): from New Year's Day on those still here play on.
    choice_ahead: bool,
}

/// The season before a class's fall, as a roster read counts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Played {
    /// Not begun: it adds a season for everyone.
    Ahead,
    /// Begun and not yet settled (January 2): it adds one where it counts
    /// (`count_pending`).
    Pending,
    /// Settled: already in his count.
    Settled,
}

impl RosterRead {
    /// Seasons this season still adds: before it begins one for everyone,
    /// until January 2 settles it one where it counts.
    fn pending(self, p: &Person) -> u32 {
        match self.played {
            Played::Ahead => 1,
            Played::Pending => p.cal.count_pending as u32,
            Played::Settled => 0,
        }
    }

    /// The read with everything settled: the season before the class's
    /// fall in everyone's count, the early-entry deadline passed and the
    /// winter window behind. The era's flow is the winter window's after the
    /// season before the class's fall (`era_factor`).
    fn settled(w: &World, sign_year: i32) -> Self {
        let label = sign_year - 1;
        // December's read expected the yearly base rate, while the world
        // draws it times the era's flow (1.2 in 2023, then 1.45, and 1.9
        // under the single January window): in the test world about 12
        // FBS leavers a roster where 28 entered, so the rest of the class
        // waited for February (minor bug 384's lane).
        let portal_era = era_factor(label, w.changes.rules(label).transfer);
        RosterRead {
            portal_era,
            played: Played::Settled,
            draft_settled: true,
            window_ahead: false,
            choice_ahead: false,
        }
    }

    /// The read on today's date (your desk's class plan, minor bug 424):
    /// the season before the class's fall, the early-entry deadline and the
    /// winter window each as they stand today. The signing stages' reads
    /// named the whole run from December's signing day to February's
    /// "Final", so on a January 1 start the seniors' season just played was
    /// not yet in their count (it is settled January 2), the underclassmen
    /// who mean to declare by the January deadline read as staying and the
    /// January window's transfers were not expected: about 30 places of an
    /// FBS roster read as taken that would be open by spring. A February
    /// read for the class after (the world's year rolls after the Super
    /// Bowl) read the season still to play as played, the same way.
    ///
    /// It is the one read of the roster for a class: the board, your
    /// staff's commitments and every program's signing stage take their
    /// places from it (sanity check J15: the stages had a read of their own,
    /// named by the stage, so a commitment the board had a place for could
    /// fall through on the day).
    fn today(w: &World, sign_year: i32) -> Self {
        // The class signing this calendar year after the world's year has
        // rolled: its signing days are under way, everything settled.
        let mut read = RosterRead::settled(w, sign_year);
        if sign_year == w.year {
            return read;
        }
        let d = &w.dates;
        if w.today <= d.fall_camp {
            read.played = Played::Ahead;
            read.draft_settled = false;
            read.window_ahead = true;
        } else {
            read.played = Played::Pending;
            read.draft_settled = w.today > d.declare_deadline;
            read.window_ahead = w.today < d.portal_open;
        }
        read.choice_ahead = w.today < Date::ymd(sign_year, 1, 1);
        read
    }

    /// The era's winter transfer flow, while that window is still to come.
    fn portal_ahead(self) -> Option<f64> {
        self.window_ahead.then_some(self.portal_era)
    }
}

/// What a staff's roster read knows of a player's draft choice.
#[derive(Clone, Copy, Debug)]
enum DraftRead {
    /// No read yet: the chances of declaring the draft itself uses for a
    /// player at his level, from the overalls of the 64th and 138th best
    /// players taken in the last draft (a round 1-2 or round 3-4 prospect).
    Guess,
    /// His December read: going (0.9) or staying (0.03, a change of mind).
    Plan(bool),
    /// Past the declaration deadline: still here, so he stays.
    Settled,
}

/// The staff's read of how likely a player is to leave before a season:
/// out of eligibility, an early NFL entrant, or a transfer out (fix list
/// 1.2). `seasons` is what he will have used by then, `draft_year` the draft
/// he would enter, `draft` what the staff knows of his choice (`DraftRead`).
#[allow(clippy::too_many_arguments)]
fn leaving(
    p: &Person,
    d: Division,
    seasons: u32,
    draft_year: i32,
    limit: u32,
    bars: Option<(f64, f64)>,
    draft: DraftRead,
    portal: Option<f64>,
    word: Word,
) -> f64 {
    if d == Division::JUCO {
        // Junior college players move up or stop after two seasons.
        return if seasons >= 2 { 1.0 } else { 0.0 };
    }
    if seasons >= limit || draft_year > super::eligibility::clock_last(p) {
        return 1.0;
    }
    let early = if super::scouting::public::old_enough(p, draft_year) {
        match draft {
            DraftRead::Settled => 0.0,
            DraftRead::Plan(true) => 0.9,
            DraftRead::Plan(false) => 0.03,
            DraftRead::Guess => {
                let ovr = p.player.overall();
                match bars {
                    Some((r2, _)) if ovr >= r2 => 0.85,
                    Some((_, r4)) if ovr >= r4 => 0.35,
                    _ => 0.04,
                }
            }
        }
    } else {
        0.0
    };
    1.0 - (1.0 - early) * (1.0 - transfer_out(p, portal, word))
}

/// The staff's read of a man's chance to enter the winter window (`portal`:
/// the era's flow while the window is still ahead), whatever his role
/// (`who_leaves`). A man his staff told he isn't in the plans enters the
/// window as the world draws him (`roster_call::told_goes`). With no read
/// yet, his role's own yearly rate times the era's flow stands in: until
/// 2026-12-22 that was the whole read, too much for a backup and nothing for
/// a starter or a redshirt, so a class was planned around starters who then
/// left.
fn transfer_out(p: &Person, portal: Option<f64>, word: Word) -> f64 {
    if word.told {
        return super::folk::roster_call::TOLD_GO;
    }
    let Some(era) = portal else { return 0.0 };
    let old = super::who_leaves::off();
    if let Some(x) = word.leaves.filter(|_| !old) {
        return x;
    }
    era * match word.role {
        Some(PlayingTime::Backup) => PIPELINE.portal_entry.backup,
        Some(PlayingTime::Rotation) => PIPELINE.portal_entry.rotation,
        Some(PlayingTime::Redshirt) if !p.cal.academic_sit && !old => REDSHIRT_PORTAL * early_weight(p.stars),
        _ => 0.0,
    }
}

/// Each college man's chance to enter the winter window ahead as his staff's
/// class plan counts it today (`debug`): (his index, the chance). Empty once
/// the window has opened.
#[cfg(feature = "debug")]
pub(crate) fn portal_reads(w: &World) -> Vec<(usize, f64)> {
    let sign_year = next_class(w);
    let read = RosterRead::today(w, sign_year);
    let sent = Sent::read(w, sign_year, read, None);
    let Some(era) = read.portal_ahead() else { return Vec::new() };
    let mut out = Vec::new();
    for prog in w.programs.iter().filter(|p| p.division != Division::JUCO && !super::ncaa::service_academy(p)) {
        for &i in &prog.roster {
            let p = &w.people[i];
            if p.stage == Stage::College
                && p.cal.portal.is_none()
                && !super::college::no_season_left(p, prog.division, sign_year - 1)
            {
                out.push((i, transfer_out(p, Some(era), sent.word(p))));
            }
        }
    }
    out
}

/// Each program's plan for the next class, as a signing stage would take it
/// today (`debug`): the places in the class, those it keeps for the winter
/// window's transfers and the mean of what it asks of a recruit there.
#[cfg(feature = "debug")]
pub(crate) fn planned_places(w: &World) -> Vec<(usize, usize, Option<f64>)> {
    let plans = stage_plans(w, next_class(w)).plans;
    let read = |p: &ClassPlan| {
        let kept: usize = p.jan.iter().sum();
        let bar: f64 = p.jan.iter().zip(p.jan_bar).map(|(&n, b)| n as f64 * b).sum();
        (p.slots, kept, (kept > 0).then_some(bar / kept as f64))
    };
    plans.iter().map(read).collect()
}

/// What a man's staff knows of his leaving through the portal.
#[derive(Clone, Copy, Debug, Default)]
struct Word {
    /// His staff told him he isn't in the plans.
    told: bool,
    /// Its read of his chance (`who_leaves`); None before its first.
    leaves: Option<f64>,
    /// His role in the season before the window (`Sent::role`), which
    /// stands in until that read.
    role: Option<PlayingTime>,
}

/// The chances a player is gone before next fall, and before the fall after
/// (fix list 1.2, T5.2). In the summer and December the seniors, early
/// entrants and winter transfers are still on the roster: the staff signs
/// for the roster it will have, not the one it has.
///
/// `sent`: his staff told him he isn't in the plans before the window
/// (your roster meeting, `roster_call::told_ids`), so he is likely gone, and
/// the role his chance of a transfer reads (`Sent::role`).
///
/// A cadet who will owe his service by a window (`ncaa::service_owed`)
/// can't leave through it; the class plan counted academy juniors as
/// transfer risks before 2026-12-21. A cadet in his first two years leaves
/// by his academy's own total, the portal's road and the resignation's
/// together (`season::academy_total`), read at every fall camp before the
/// class's fall (`academy_gone`), not by a scholarship player's portal rate
/// by role. Before 2026-12-22 the plan read him as a backup's 18% portal
/// risk (a starter or redshirt as none), never counted the resignation and
/// guessed at early draft entries no cadet can make, so about a fifth of
/// the plebes and sophomores it read as back left at fall camp after the
/// class was signed.
fn gone(
    p: &Person,
    prog: &Program,
    sign_year: i32,
    bars: Option<(f64, f64)>,
    read: RosterRead,
    sent: &Sent,
) -> (f64, f64) {
    let d = prog.division;
    let academy = super::ncaa::service_academy(prog);
    // The window before the fall of `sign_year` belongs to the season before.
    // A cadet's portal road is inside his academy's total (below).
    let free = |sign: i32| !academy && !super::ncaa::service_owed(prog, p, sign - 1);
    let word = sent.word(p);
    let told = word.told && !super::ncaa::service_owed(prog, p, sign_year - 1);
    let seasons = p.college_seasons + read.pending(p);
    // By February the entrants have left; those still here are staying.
    // (They used to keep a December read's 3% change of mind, about one
    // place a roster that February and the late days signed over the
    // limit.)
    let settled = read.draft_settled;
    let next = leaving(
        p,
        d,
        seasons,
        sign_year,
        super::eligibility::seasons_allowed(sign_year, d),
        bars,
        // No cadet leaves early for the draft: only a graduate is
        // commissioned (`Why::Service`).
        if settled || academy {
            DraftRead::Settled
        } else {
            p.cal.declare_plan.map_or(DraftRead::Guess, DraftRead::Plan)
        },
        read.portal_ahead().filter(|_| free(sign_year)),
        Word { told, ..word },
    );
    let after = leaving(
        p,
        d,
        seasons + 1,
        sign_year + 1,
        super::eligibility::seasons_allowed(sign_year + 1, d),
        bars,
        if academy { DraftRead::Settled } else { DraftRead::Guess },
        free(sign_year + 1).then_some(read.portal_era),
        Word { told: false, ..word },
    );
    // The fifth season he can take or leave (`extra_year`).
    let plays_on = |fall: i32| {
        if super::extra_year::has_choice(p, d, fall - 1) { super::extra_year::expected(word.role) } else { 1.0 }
    };
    let next = if read.choice_ahead { 1.0 - (1.0 - next) * plays_on(sign_year) } else { next };
    let after = 1.0 - (1.0 - after) * plays_on(sign_year + 1);
    let (next, after) = if academy {
        // The fall camps from today's to the class's fall, then the next.
        let first = if read.played == Played::Ahead { sign_year - 1 } else { sign_year };
        let stay = 1.0 - academy_gone(p, first, sign_year);
        let stay_after = 1.0 - academy_gone(p, sign_year + 1, sign_year + 1);
        (1.0 - (1.0 - next) * stay, 1.0 - (1.0 - after) * stay_after)
    } else {
        (next, after)
    };
    (next, 1.0 - (1.0 - next) * (1.0 - after))
}

/// A cadet's chance of leaving his academy at one of the fall camps of
/// seasons `from` to `to` (`season::academy_total`).
fn academy_gone(p: &Person, from: i32, to: i32) -> f64 {
    1.0 - (from..=to).map(|s| 1.0 - super::season::academy_total(p, s)).product::<f64>()
}

/// How many to sign toward a target: this year's hole, or half the hole two
/// years out (the other half is next year's class), whichever is bigger.
/// The two-year half rounds down, so a small room (two snappers) isn't
/// topped up a year early every year (proposed, not confirmed).
fn plan_count(target: f64, now: f64, staying: f64) -> usize {
    let this_year = crate::rng::round_half_up(target - now);
    let ahead = ((target - staying) / 2.0).floor();
    this_year.max(ahead).max(0.0) as usize
}

/// A signing a class plan counts at the new school: signed and not yet
/// enrolled there. A junior college player who signed with a four-year
/// school stays on his old roster until he enrolls; he counts at the
/// school he signed with, not the one he is leaving.
pub(crate) fn signed_ahead(p: &Person) -> Option<super::Signed> {
    p.cal.signed.filter(|s| p.college != Some(s.program))
}

/// The chances a college man is gone before next fall and before the fall
/// after, as the class plan counts him: `None` for a man it leaves out (not
/// a college player, in the portal, or signed at a four-year school and not
/// yet enrolled). A player in the portal is leaving: since entrants keep
/// shopping after signing day (minor bug 337), his place is open to the
/// class. So is a junior college player who signed with a four-year school:
/// he counts at his new school (`signed_ahead`), as the portal's rooms
/// count him (`counted_rosters`). So is a man whose cut you planned.
fn expected(
    p: &Person,
    prog: &Program,
    sign_year: i32,
    bars: Option<(f64, f64)>,
    read: RosterRead,
    sent: &Sent,
) -> Option<(f64, f64)> {
    if p.stage != Stage::College || p.cal.portal.is_some() || signed_ahead(p).is_some() || sent.cut(p) {
        return None;
    }
    Some(gone(p, prog, sign_year, bars, read, sent))
}

/// The men a staff is sending away itself and the ones it expects to lose,
/// as its class plan counts them (sorted ids).
#[derive(Default)]
pub(crate) struct Sent {
    /// Told he isn't in the plans: he likely enters the window
    /// (`roster_call::told_ids`).
    told: Vec<u32>,
    /// Your planned cuts that land before the class's fall: gone, unless
    /// you take the plan off (`front_office::planned::leaving_before`).
    cut: Vec<u32>,
    /// Who it expects to lose to the portal (`who_leaves`).
    leaves: super::who_leaves::Leaves,
    /// Until its first such read, each man's role in the season to come
    /// before fall camp (sorted ids), as his staff's depth chart has him
    /// today (`roles_ahead`): the winter window before the class's fall
    /// follows that season, so it is the role his chance of a transfer
    /// reads. From camp on `last_role` is that season's own.
    ahead: Vec<(u32, PlayingTime)>,
}

impl Sent {
    /// `only`: the one program the read is for, or every program.
    fn read(w: &World, sign_year: i32, read: RosterRead, only: Option<usize>) -> Sent {
        let by_role = w.leaves.unread() || super::who_leaves::off();
        let mut ahead: Vec<(u32, PlayingTime)> = Vec::new();
        if by_role && read.played == Played::Ahead {
            ahead.extend(roles_ahead(w, only).into_iter().map(|(i, _, role)| (w.people[i].player.id, role)));
            ahead.sort_unstable_by_key(|x| x.0);
        }
        Sent {
            told: super::folk::roster_call::told_ids(w),
            cut: fo::planned::leaving_before(w, sign_year),
            leaves: w.leaves.clone(),
            ahead,
        }
    }

    /// His role in the season before the class's fall, as his staff sees it.
    fn role(&self, p: &Person) -> Option<PlayingTime> {
        match self.ahead.binary_search_by_key(&p.player.id, |x| x.0) {
            Ok(k) => Some(self.ahead[k].1),
            Err(_) => p.last_role,
        }
    }

    fn word(&self, p: &Person) -> Word {
        let id = p.player.id;
        Word { told: self.told.binary_search(&id).is_ok(), leaves: self.leaves.read_of(id), role: self.role(p) }
    }

    fn cut(&self, p: &Person) -> bool {
        self.cut.binary_search(&p.player.id).is_ok()
    }
}

/// Each man's role in the season to come on his school's depth chart today
/// (`season::camp_chart`), this summer's arrivals in it: (his index, that
/// school, the role), by index. `only` one program's, or every program's.
///
/// Before 2026-12-23 every spring and summer plan read last season's role: a
/// freshman or a transfer had none and an old redshirt still read as one, so
/// none of them could leave, and on the morning of fall camp the FBS classes
/// grew by a third at once (3,403 places to 4,604 on seed 451), which let
/// 3,700 recruits commit and 670 switch in one week of August.
pub(crate) fn roles_ahead(w: &World, only: Option<usize>) -> Vec<(usize, usize, PlayingTime)> {
    let order = w.seat_order();
    // A junior college man signed at a four-year school is on both rosters:
    // he plays at his new one.
    let chart = |j: usize| {
        let mut coming = w.kept_signees(j);
        coming.retain(|&i| signed_ahead(&w.people[i]).is_some_and(|s| s.program == j));
        super::season::camp_chart(w, &w.programs[j], &coming, &order)
            .into_iter()
            .filter(move |&(i, _)| signed_ahead(&w.people[i]).is_none_or(|s| s.program == j))
            .map(move |(i, role)| (i, j, role))
    };
    let mut roles: Vec<(usize, usize, PlayingTime)> = match only {
        Some(j) => chart(j).collect(),
        None => (0..w.programs.len()).into_par_iter().flat_map_iter(chart).collect(),
    };
    roles.sort_unstable_by_key(|x| (x.0, x.1));
    roles
}

/// Each man on program `j`'s roster the class plan counts as taking a place
/// next fall, with his chance of being back (sanity check J7): the parts of
/// `back` by man, for the ledger of what moved the class's places.
pub(crate) fn class_chances(w: &World, j: usize) -> Vec<(u32, f64)> {
    let sign_year = next_class(w);
    let read = RosterRead::today(w, sign_year);
    let prog = &w.programs[j];
    if !prog.plays(sign_year) {
        return Vec::new();
    }
    let sent = Sent::read(w, sign_year, read, Some(j));
    let whole_roster = super::ncaa::whole_roster_limit(prog, sign_year);
    prog.roster
        .iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            let (next, _) = expected(p, prog, sign_year, w.draft_bars, read, &sent)?;
            takes_a_place(p, whole_roster, sign_year).then_some((p.player.id, 1.0 - next))
        })
        .collect()
}

/// A staff's plan for the class signing in `sign_year`. `january`: every
/// staff's habit (`transfer_habit`), to hold places for the winter window
/// (`hold_places`), read only for a signing stage: it walks every college
/// roster in the country. None leaves `hold`, `jan` and `jan_bar` empty, for
/// the readers that ask only how many places a class has (`class_outlook`,
/// `PaidLine`). Until 2026-12-24 each of those read the habits too, once for
/// each school on a recruit's list, and a career's day in July took minutes
/// on a full world.
#[allow(clippy::too_many_arguments)]
fn class_plan(
    prog: &Program,
    people: &[Person],
    signed: &[usize],
    sign_year: i32,
    seed: u64,
    bars: Option<(f64, f64)>,
    read: RosterRead,
    sent: &Sent,
    january: Option<&super::transfer_habit::Habits>,
) -> ClassPlan {
    // A school without a team that fall signs no one and takes no walk-ons.
    if !prog.plays(sign_year) {
        return ClassPlan::default();
    }
    let (limit, signees) = super::ncaa::roster_limits(prog, sign_year);
    let scale = limit as f64 / REAL_ROSTER_TOTAL;
    let full_squad = level_roster(prog.division) * super::ncaa::opening_share(prog, sign_year);
    // [scholarship, walk-on] players expected next fall, and those the staff
    // expects to stay two years.
    let mut now = [[0.0; 2]; POSITION_COUNT];
    let mut stay = [[0.0; 2]; POSITION_COUNT];
    let mut returning = 0.0;
    let whole_roster = super::ncaa::whole_roster_limit(prog, sign_year);
    let mut back = 0.0;
    // The January room: each man's play and chance of being back, and the
    // staff's read of who will enter the winter window, by position.
    // A service academy takes no transfers (`ncaa::takes_transfers`), so it
    // keeps no places for the window: before 2026-12-22 it kept them for its
    // own cadets' portal risk and passed on recruits it read below them.
    let window = january.filter(|_| {
        read.portal_ahead().is_some() && prog.division != Division::JUCO && super::ncaa::takes_transfers(prog)
    });
    let mut men: Vec<Vec<(f64, f64)>> = vec![Vec::new(); POSITION_COUNT];
    let mut out = [0.0; POSITION_COUNT];
    for &i in &prog.roster {
        let p = &people[i];
        let Some((next, two)) = expected(p, prog, sign_year, bars, read, sent) else { continue };
        let (k, wo) = (p.player.position.index(), p.walk_on as usize);
        now[k][wo] += 1.0 - next;
        stay[k][wo] += 1.0 - two;
        if window.is_some() {
            men[k].push((p.player.overall(), 1.0 - next));
            let t = transfer_out(p, read.portal_ahead(), sent.word(p));
            out[k] += t.min(next);
        }
        if takes_a_place(p, whole_roster, sign_year) {
            returning += 1.0 - next;
            back += 1.0 - next;
        }
    }
    // Recruits who signed in an earlier period and haven't enrolled
    // (`signed_ahead`: junior college movers too) are part of next fall's
    // roster and of this class. Every count in the plan is what is left
    // after them, so the matching counts only its own period's signees.
    let mut signed_class = 0;
    let mut signed_places = 0;
    let mut signed_transfers = 0;
    for &i in signed {
        let p = &people[i];
        let Some(s) = p.cal.signed else { continue };
        let (k, wo) = (p.player.position.index(), s.walk_on as usize);
        // Before fall camp the signees are this summer's arrivals, the class
        // before: they play a season first, may leave through its winter
        // window like any man on the roster, and count against their own
        // class's signing cap, not this one's.
        let arrives = read.played == Played::Ahead;
        let (next, two) = if arrives { gone(p, prog, sign_year, bars, read, sent) } else { (0.0, 0.0) };
        now[k][wo] += 1.0 - next;
        stay[k][wo] += 1.0 - two;
        if arrives && window.is_some() {
            men[k].push((p.player.overall(), 1.0 - next));
            out[k] += transfer_out(p, read.portal_ahead(), sent.word(p)).min(next);
        }
        if super::counts::signee_takes_a_place(p, s.walk_on, whole_roster) {
            returning += 1.0 - next;
            back -= next;
            signed_places += 1;
        }
        if !s.walk_on && !arrives {
            signed_class += 1;
            signed_transfers += (p.stage == Stage::College) as usize;
        }
    }
    let mut plan = ClassPlan { whole_roster, ..Default::default() };
    for pos in Position::ALL {
        let k = pos.index();
        // An option staff wants its own squad (`option_staff::squad`).
        let on_squad = super::option_staff::squad(prog, pos);
        let mut target = on_squad * scale;
        if pos.is_specialist() {
            // Each staff has its own habit: 3.1 kickers a roster means some carry 3, some 4.
            // Under a scholarship limit the walk-ons fill out a real squad's
            // specialists, as at every other position.
            let habit = key_uniform(seed ^ 0x5EC1_A115 ^ k as u64, prog.id as u64);
            let squad = if whole_roster { target } else { on_squad * full_squad / REAL_ROSTER_TOTAL };
            let total = (squad + habit).floor();
            let on_scholarship = specialist_scholarships(pos).min(total);
            plan.scholarship[k] = plan_count(on_scholarship, now[k][0], stay[k][0]);
            // Everyone at the position counts against the total: a walk-on
            // put on scholarship in fall camp still snaps or kicks there
            // (trial 7 finding 14: counting walk-ons alone kept adding
            // snappers, 4.6 a roster against a real 2.5).
            let signed = plan.scholarship[k] as f64;
            plan.walk_on[k] = plan_count(total, now[k][0] + now[k][1] + signed, stay[k][0] + stay[k][1] + signed);
            target = total;
        } else {
            // Under a scholarship limit the target is the position's share
            // of the players on aid, so only they count against it; walk-ons
            // sit outside the limit. Under the House limit every body takes
            // a place (minor bug 105: counting walk-ons here left FBS
            // rosters about 67 on aid and classes near 2,500 a year).
            let (now_k, stay_k) =
                if whole_roster { (now[k][0] + now[k][1], stay[k][0] + stay[k][1]) } else { (now[k][0], stay[k][0]) };
            plan.scholarship[k] = plan_count(target, now_k, stay_k);
            if whole_roster {
                // The places a class leaves open at a position go to
                // walk-ons on partial aid or none (fix below).
                plan.walk_on[k] = plan.scholarship[k];
            } else {
                // Preferred walk-ons fill out a real squad for the level
                // (topic 5.1), on top of the scholarship signees.
                let squad = on_squad * full_squad / REAL_ROSTER_TOTAL;
                let signed = plan.scholarship[k] as f64;
                plan.walk_on[k] = plan_count(squad, now[k][0] + now[k][1] + signed, stay[k][0] + stay[k][1] + signed);
            }
        }
        let depth = if plan.whole_roster { target } else { on_squad * full_squad / REAL_ROSTER_TOTAL };
        plan.open_at[k] = crate::rng::round_half_up(depth - now[k][0] - now[k][1]).max(0.0) as usize;
    }
    let room = limit.saturating_sub(returning.round() as usize);
    plan.room = room;
    // Under a scholarship limit only the specialists' walk-on places sit
    // under it; the other walk-ons are outside it (F17).
    let under: usize = Position::ALL
        .into_iter()
        .filter(|p| p.is_specialist())
        .map(|p| plan.walk_on[p.index()])
        .sum::<usize>()
        .min(room);
    let outside: usize = Position::ALL
        .into_iter()
        .filter(|p| !whole_roster && !p.is_specialist())
        .map(|p| plan.walk_on[p.index()])
        .sum();
    plan.walk_on_room = under + outside;
    // The era's yearly signing cap (11.4) bounds the class. Under the
    // House roster limit there is none (`ncaa::roster_limits`): the 105 is
    // the only bound, so the class is the holes at each position
    // (`plan_count`) within the room, as a real staff's is (realism audit
    // item 13, Cain 2026-11-15). Before, a class stopped at 30 there.
    plan.slots = (room - under).min(signees.saturating_sub(signed_class));
    (plan.back, plan.signed_places, plan.held, plan.cap_left) =
        (back, signed_places, under, signees.saturating_sub(signed_class));
    // Under the House limit the places the class can't fill go to
    // walk-ons on partial aid or none, signed in the final period after
    // the January portal window has had its turn (proposed, not
    // confirmed; real Power 4 rosters reached the 105 limit in 2025).
    if whole_roster {
        plan.walk_on_room = room - plan.slots;
    }
    if let Some(habits) = window {
        hold_places(&mut plan, prog, sign_year, &mut men, &out, [signed_class, signed_transfers], habits);
    }
    plan
}

/// The January room (Cain 2026-12-10, research item 4 of 2026-12-01, and
/// 2026-12-23): before the winter window a staff holds places in its class
/// for the transfers it means to take there, as real staffs plan their class
/// around the portal, and signs high schoolers into the rest. How many is its
/// head coach's habit (`transfer_habit`): the share of the class's new men on
/// scholarship, less the transfers signed already. They go first where it
/// expects to lose men to the window (`out`) and where its two-deep next fall
/// is short of men it can play (`men`: each man's play and chance of being
/// back). A recruit who would play there next fall as well as the transfer it
/// can expect still gets one (`place_open`): the typical man the portal
/// brought its level there last (`Habits::brings`), and never one who would
/// miss its two-deep. Specialists and junior colleges hold none. Your own board is yours (`run_signing_stage`).
fn hold_places(
    plan: &mut ClassPlan,
    prog: &Program,
    sign_year: i32,
    men: &mut [Vec<(f64, f64)>],
    out: &[f64; POSITION_COUNT],
    [signed_class, signed_transfers]: [usize; 2],
    habits: &super::transfer_habit::Habits,
) {
    let mut back: Vec<f64> = men.iter().flatten().filter(|m| m.1 >= 0.5).map(|m| m.0).collect();
    back.sort_by(|a, b| a.same_cmp(b));
    let typical = back.get(back.len() / 2).copied().unwrap_or(0.0);
    let class = (signed_class + plan.slots) as f64;
    let regular = |k: usize| !Position::ALL[k].is_specialist();
    // The men it expects to lose, each at a position with a place for his
    // replacement.
    let lost: f64 = (0..POSITION_COUNT)
        .filter(|&k| regular(k))
        .map(|k| crate::rng::round_half_up(out[k]).clamp(0.0, plan.scholarship[k] as f64))
        .sum();
    let Some(share) = habits.share(prog.id, if class > 0.0 { lost / class } else { 0.0 }) else {
        // As before the habit (trial tooling and hand-built plans): the men
        // it expects to lose, position by position.
        for k in (0..POSITION_COUNT).filter(|&k| regular(k)) {
            plan.jan[k] = (crate::rng::round_half_up(out[k]).max(0.0) as usize).min(plan.scholarship[k]);
            if plan.jan[k] > 0 {
                plan.jan_bar[k] = two_deep_bar(&mut men[k], prog.installed.places(Position::ALL[k]).starters, typical);
            }
        }
        return;
    };
    plan.hold =
        (crate::rng::round_half_up(share * class).max(0.0) as usize).saturating_sub(signed_transfers).min(plan.slots);
    let mut want = [0.0; POSITION_COUNT];
    let mut most = [0; POSITION_COUNT];
    for k in (0..POSITION_COUNT).filter(|&k| regular(k)) {
        let starters = prog.installed.places(Position::ALL[k]).starters;
        let ready: f64 = men[k].iter().filter(|m| m.0 >= typical).map(|m| m.1).sum();
        most[k] = plan.scholarship[k];
        // A place nobody ready is missing from still counts a little, so
        // places past the holes in the two-deep go where the class has the
        // most.
        want[k] = out[k] + (2.0 * starters as f64 - ready).max(0.0) + 0.1 * plan.scholarship[k] as f64;
        let foot = two_deep_bar(&mut men[k], starters, typical);
        plan.jan_bar[k] = habits.brings(prog, sign_year, Position::ALL[k]).map_or(foot, |b| b.max(foot));
    }
    plan.jan = super::transfer_habit::spread(plan.hold, &want, &most);
}

/// What a kicking camp measures (fix list 1.4): leg power, accuracy by
/// distance, get-off and the mental side, weighted as the position rates
/// them. A long snapper is measured on his snap.
fn specialist_grade(p: &crate::player::Player) -> f64 {
    p.overall()
}

/// Camp star tiers for specialists (fix list 1.5), by national rank at each
/// spot in a class: 5 stars for the top 25 (ProKicker's own definition, a
/// top-25 prospect in the country), 4 to 100, 3 to 250, 2 to 500. About
/// 100 kickers a year join FBS rosters, 250 FBS and FCS, 500 any college
/// (proposed, not confirmed).
const CAMP_TIERS: [(u8, f64); 4] = [(5, 25.0), (4, 100.0), (3, 250.0), (2, 500.0)];

/// The snapping camps' tiers (part D 8): a class sends about 30-40 long
/// snappers to FBS rosters and as many to FCS, so their 5 stars go to about
/// the top 12, 4 to 40, 3 to 100 and 2 to 250 (Rubio and Kohl's style
/// rankings; proposed, not confirmed, to verify).
const SNAP_TIERS: [(u8, f64); 4] = [(5, 12.0), (4, 40.0), (3, 100.0), (2, 250.0)];

/// The most stars the recruiting services give a kicker, punter or long
/// snapper (fix list 1.5): the general sites rarely rate one above 3 stars.
pub(crate) const SERVICE_SPECIALIST_MAX: u8 = 3;

/// The services' stars down a class ranked best first (`specialist` marks
/// the kickers, punters and long snappers): each tier of `quotas` (stars,
/// players) goes to that many players at the regular positions, and a
/// specialist ranked among them gets the tier's stars up to
/// `SERVICE_SPECIALIST_MAX` without using a place.
/// The stars with S5's speed floors: a kid the services already rate whose
/// timed speed earns a floor is raised to it ("a 2-star whose timed mix is
/// the fastest 1 in 100 at his position becomes a 3 or 4-star", Cain
/// 2026-10-26; since 2026-12-11 the floor is 3 for the fastest 1 in 1,000
/// too, `times::SPEED_FLOOR`, so a fourth star comes from the score), and
/// each tier's lowest-ranked kids without a floor there step down a tier
/// until it holds its quota again (a tier that is all floors keeps them, a
/// few over). A fast kid they don't rate stays unrated: his speed reaches
/// the services through the offers it brings (S7's burners, the offer
/// sheet), as a real list follows offers. Lifting every timed kid in the
/// fastest 1 in 100 filled most of the 3- and 4-star tiers with fast kids
/// the staffs didn't want and pushed the prospects they did want down to 2
/// stars (trace "FBS classes lean on 2-stars", 2026-12-10).
fn service_stars_floored(specialist: &[bool], floors: &[u8], quotas: &[(u8, usize)]) -> Vec<u8> {
    let mut out = service_stars(specialist, quotas);
    for (k, &f) in floors.iter().enumerate() {
        if f > out[k] && out[k] > 0 && !specialist[k] {
            out[k] = f;
        }
    }
    for (t, &(stars, quota)) in quotas.iter().enumerate() {
        let next = quotas.get(t + 1).map_or(0, |q| q.0);
        let mut count = out.iter().zip(specialist).filter(|(s, sp)| **s == stars && !**sp).count();
        let mut k = out.len();
        while count > quota && k > 0 {
            k -= 1;
            if out[k] == stars && !specialist[k] && floors[k] < stars {
                out[k] = next;
                count -= 1;
            }
        }
    }
    out
}

fn service_stars(specialist: &[bool], quotas: &[(u8, usize)]) -> Vec<u8> {
    let mut out = vec![0u8; specialist.len()];
    let (mut tier, mut used) = (0, 0);
    for (k, &spec) in specialist.iter().enumerate() {
        while tier < quotas.len() && used >= quotas[tier].1 {
            tier += 1;
            used = 0;
        }
        let Some(&(stars, _)) = quotas.get(tier) else { break };
        if spec {
            out[k] = stars.min(SERVICE_SPECIALIST_MAX);
        } else {
            out[k] = stars;
            used += 1;
        }
    }
    out
}

/// How far the recruiting services' read of a kid's upside sits from the
/// truth, the same at every look (A12, final build). Two real causes:
/// physical maturity, since the services rank what a body does at 17 and
/// an older kid in his class (a late-summer birthday held back, or simply
/// born in September) looks a year further along than he will end up
/// (the relative-age effect in recruiting rankings); and the services'
/// own shared misreads of a kid (the camp circuit, one big offer, a level
/// of competition). Claude's pick, proposed in the final build: 1.6
/// points of upside per year older than the middle of his class, and a
/// lasting misread of 9 points (one standard deviation), sized so about
/// 62% of 5-stars are drafted, as in real classes. A first try at 3.4
/// moved the rate only from 87.6% to 84.5%: at the very top of a class of
/// 250,000 the services need a lot of noise before a kid who won't make
/// it ranks among the best 32. Speed update S9: with recorded times and
/// S5 driving stars, the misread is 6 points (proposed, not confirmed; the
/// share of 5-stars drafted is checked on the review list, R2). Minor bug
/// 101 tried sharing it with every staff's film (7 points): five-stars
/// drafted fell to the real 63%, but staffs then placed boys less by what
/// they are, so FBS lost 1.5 points of true talent, four-stars drafted fell
/// to 17% (real 22%), FBS receivers came out 59% Black (real 64%) and more
/// colleges had a pick. The services alone carry it.
fn service_bias(p: &Person, world_seed: u64) -> f64 {
    let older = if p.born == crate::calendar::born::UNKNOWN {
        0.0
    } else {
        let start = crate::calendar::Date::ymd(p.class_of - 19, 9, 1);
        ((start.0 - p.born.0) as f64 / 365.25 + 0.5).clamp(-1.5, 1.5)
    };
    SERVICE_MATURITY * older + SERVICE_MISREAD * key_normal(world_seed ^ 0x5E2_B1A5, p.player.id as u64)
}

const SERVICE_MATURITY: f64 = 1.6;
const SERVICE_MISREAD: f64 = 6.0;

/// How many of a class of 250,000 the services rate at 5, 4, 3 and 2
/// stars (minor bug 17). Five- and four-stars at ESPN's 2013-2026 means,
/// 46.3 and 300.6 a class (`rates.json` recruits_per_star_per_class, the
/// count the world's checks read; minor bug 269: the 247 Composite's 32
/// and 350 put the five-stars far under it), and about 2,600 three-stars
/// signing with FBS, FCS and Division II programs each year (2,200 of them
/// FBS; CFBD's composite ratings of the 2022-2025 signees), with more who
/// sign nowhere rated. The two-stars fill the rated pool to its old size,
/// so who stays in view of the staffs (2+ stars) holds. The old shares
/// (2,000 three-stars and 4,000 two-stars) left SEC squads half 3-stars
/// short and full of 2-stars, which the composite almost never gives an
/// SEC signee. The standalone class sim keeps `PIPELINE.star_shares`.
const SERVICE_TIERS: [(u8, f64); 4] =
    [(5, 46.0 / 250_000.0), (4, 301.0 / 250_000.0), (3, 2_800.0 / 250_000.0), (2, 3_236.0 / 250_000.0)];

/// How the services' standard drifts from class to class (minor bug 102):
/// how many kids a service grades a five- or four-star moves with its
/// evaluators' standard, which wanders and comes back over a few classes
/// (ESPN gave 53-58 five-stars a class in 2013-2015, 27-33 in 2019-2022
/// and 49-68 in 2024-2026; `rates.json` recruits_per_star_per_class). The
/// standard is a slow walk from class to class (this much of last class's
/// lean carries over); each tier's count spreads by its share below, the
/// real spread over the mean (ESPN 2013-2026: five-stars 0.26, four-stars
/// 0.20; three-stars proposed, not confirmed), around the same average
/// counts. The two-stars fill the rated pool to its usual size.
const STANDARD_CARRY: f64 = 0.8;
const STANDARD_SPREAD: [f64; 3] = [0.26, 0.20, 0.10];

/// The class of `class_of`'s star counts at full reach: `SERVICE_TIERS`
/// moved by the services' standard that class (minor bug 102), keyed by the
/// world and the class, so every rating of a class uses the same counts.
fn service_tiers(world_seed: u64, class_of: i32, class: f64) -> [(u8, usize); 4] {
    let mut z = 0.0;
    for k in 0..40 {
        z += STANDARD_CARRY.same_powi(k) * key_normal(world_seed ^ 0x57A2_DA2D, (class_of - k) as u64);
    }
    z *= (1.0 - STANDARD_CARRY * STANDARD_CARRY).sqrt();
    let rated = (SERVICE_TIERS.iter().map(|t| t.1).sum::<f64>() * class).round() as usize;
    let mut out = [(2u8, 0usize); 4];
    let mut used = 0;
    for k in 0..3 {
        let (stars, share) = SERVICE_TIERS[k];
        let sd = STANDARD_SPREAD[k];
        let n = (share * class * (sd * z - sd * sd / 2.0).same_exp()).round() as usize;
        out[k] = (stars, n);
        used += n;
    }
    out[3] = (SERVICE_TIERS[3].0, rated.saturating_sub(used));
    out
}

/// The services' read of a kid's offer list (minor bug 17), 0-1: the
/// school that holds his commitment, or before he commits the best school
/// that has offered him, by the level recruits read in it and how big a
/// name it is at that level. Real rankings lean on it: analysts watch the
/// tape of a kid whom Power programs offer, a list of SEC offers moves a
/// kid up a tier while an FCS-only list keeps him below the FBS signees,
/// and a commitment says who really took him (lane 10 follow-up: read as
/// his best offer, a kid who committed to a Group of 5 school with a
/// Power 4 offer stayed a four-star, and the Group of 5's four-stars were
/// no better than the SEC's three-stars). Proposed, not confirmed.
fn offer_sheet(programs: &[Program], p: &Person, year: i32) -> f64 {
    let weight = |j: usize| {
        let g = &programs[j];
        recruit_level(g, year) * (0.5 + 0.5 * g.prestige_rel.clamp(0.0, 1.0))
    };
    if let Some(c) = p.cal.commit.filter(|c| !c.2) {
        return weight(c.0);
    }
    p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).map(weight).fold(0.0, f64::max)
}

/// What the offer list adds to the services' score, in film standard
/// deviations for a top offer (minor bug 17; proposed, not confirmed).
/// Sized on the 2026 recruiting year of the 30-year world: at 3 the
/// December rating gives the summer's FBS commits 1% five-stars, 10% four,
/// 68% three, 18% two and 2% unrated (the composite's FBS signees of
/// 2022-2025: 1.5%, 10%, 74%, 6% and 8%), and the commits of the biggest
/// names at their level 4%, 27%, 64%, 5% and none (SEC signees: 6%, 32%,
/// 55%, 0.3%). At 1 the big names' commits were 10% two-stars and 5%
/// unrated. Lane 10 follow-up: at 3 the Group of 5 still signed 2.7
/// four-stars a school over four classes (real 0.9) and only 28 three-stars
/// (real 61), while 3-stars went to junior colleges and Division II by the
/// hundreds; the composite follows who offers and who takes a kid more
/// closely than that, so it is 6.
const OFFER_READ: f64 = 6.0;

/// The services' score for a kid (D3, minor bug 17): mostly film and their
/// projection, less for a kid they haven't seen, his tested gifts once he
/// has been to their camps, and his offer list. A kid with real offers gets
/// his tape watched, so the offers lift what the services see of him.
fn star_score(film: f64, projection: f64, visibility: f64, gift: f64, sheet: f64, film_sd: f64) -> f64 {
    let seen = visibility.max(sheet);
    0.25 * film + 0.75 * projection - 12.0 * (1.0 - seen).same_powi(2)
        + SERVICE_GIFT * film_sd * gift * visibility
        + OFFER_READ * film_sd * sheet
}

/// The stars staffs recruit a player on (fix list 1.5): the services' for
/// most, the camps' own for a kicker, punter or long snapper.
pub(crate) fn recruiting_stars(p: &Person) -> u8 {
    if p.player.position.is_specialist() { p.camp_stars } else { p.stars }
}

/// What a walk-on spot costs a recruit: his family's tuition, as at the
/// Pioneer League schools, which give no athletic aid. Schools that give
/// none anyway (`ncaa::aid`, the season he would arrive) cost no tuition
/// extra, and a service academy pays every cadet's way, walk-on or not. Out of state tuition costs about 1.77 times as much (a public
/// four-year school's full cost, $44,090 against $24,920 in state, College
/// Board 2024-25), so walk-ons are mostly local (fix list 5.2; private
/// schools charge everyone the same, not modeled).
fn walk_on_cost(p: &Person, prog: &Program, season: i32) -> f64 {
    let away = if prog.state == p.home_state { 1.0 } else { 1.77 };
    match super::ncaa::aid(prog, season) {
        super::ncaa::Aid::Athletic => 0.8 * (1.0 - 0.6 * p.bg.money) * away,
        _ => 0.0,
    }
}

/// Whether a boy would walk on at a Division I school this many miles from
/// home. No staff sends coaches across the country for a walk-on: he comes
/// from its own state, or he set his heart on the school and his family can
/// pay a stranger's tuition. Anyone walks on in his own state; past the line
/// his chance falls with the miles and with what his family has, drawn once
/// for each school. A school that gives no athletic aid recruits its whole
/// team this way and an academy pays for everyone, so neither asks.
/// A boy the staff has offered before, or who gave it his word, is no
/// stranger: its coaches know him and he meant to go that far, so with its
/// scholarships gone it asks him wherever he lives.
///
/// Until 2026-12-29 staffs offered their walk-on places down the same
/// national boards as their scholarships, and a boy with no offer took any:
/// walk-ons came from as far as scholarship men (41% from the school's own
/// state, 18% from past 1,000 miles; Iowa had more from Georgia than from
/// Illinois). Real rosters, once the signed recruits are taken out, have
/// about 55% to 60% and 9% (2025 rosters beside the signees of 2021-25,
/// `national_reach.json`). Sizes proposed, not confirmed.
fn walks_on_at(p: &Person, prog: &Program, miles: f64, season: i32) -> bool {
    let c = &p.cal;
    let known = c.offers.contains(&prog.id)
        || c.early_offers.iter().any(|o| o.0 == prog.id)
        || c.commit.is_some_and(|x| x.0 == prog.id);
    if known
        || prog.state == p.home_state
        || !matches!(prog.division, Division::FBS | Division::FCS)
        || super::ncaa::aid(prog, season) != super::ncaa::Aid::Athletic
    {
        return true;
    }
    let pays = (0.4 + 1.2 * p.bg.money).min(1.0);
    key_uniform(WALK_AWAY_KEY ^ prog.id as u64, p.player.id as u64) < pays / (1.0 + miles / WALK_AWAY)
}

/// The miles from home at which half the boys who could pay for it would
/// still walk on ([`walks_on_at`]).
const WALK_AWAY: f64 = 500.0;
/// The key of [`walks_on_at`]'s draw.
const WALK_AWAY_KEY: u64 = 0x3A17_0A3A_0000;

/// What a recruit gives up by taking a walk-on place over a scholarship
/// offer he has, besides the money (trial 7 finding 4): a promised place on
/// the team, the last turn at reps, and a staff with nothing invested in
/// him. It weighs by the level of the scholarship he turns down: walking on
/// at a Power Four school over an FCS or Division II scholarship is the
/// common preferred walk-on story, while turning down an FBS scholarship to
/// walk on is rare, so blue-chips with FBS offers sign. Charged only when a
/// walk-on place is weighed against a real scholarship offer; a recruit
/// with none loses nothing. Kickers, punters and snappers often walk on at
/// big programs, so they don't feel it. Proposed, not confirmed.
fn scholarship_given_up(pos: Position, scholarship_at: &Program) -> f64 {
    if pos.is_specialist() { 0.0 } else { WALK_ON_GIVE_UP * level_value(scholarship_at.division) }
}

/// What turning down an FBS scholarship to walk on costs (see above).
const WALK_ON_GIVE_UP: f64 = 1.4;

/// What a recruit gives up by taking one place, (school, as a walk-on),
/// over another he has: a scholarship for a walk-on place
/// ([`scholarship_given_up`]), and a Division I scholarship for a junior
/// college, the same by the level turned down. A junior college is two
/// years spent earning what he already holds, so a man who can sign in
/// Division I goes there when no Division I school has a place for him,
/// not for a big junior college's name or a home nearby (2026-12-22: some
/// 5-stars with the grades and 3 to 5 FBS offers took one). Proposed, not
/// confirmed.
fn place_given_up(pos: Position, takes: (&Program, bool), over: (&Program, bool)) -> f64 {
    if over.1 {
        0.0
    } else if takes.1 {
        scholarship_given_up(pos, over.0)
    } else if takes.0.division == Division::JUCO && matches!(over.0.division, Division::FBS | Division::FCS) {
        WALK_ON_GIVE_UP * level_value(over.0.division)
    } else {
        0.0
    }
}

/// What a starter at his position earns at a major program, middle of the
/// real range (CBS via SI, 2024; `data/real-world/rates.json`). Tight ends
/// and specialists aren't in the data; long snappers take the specialists'
/// rate (proposed, not confirmed).
fn position_nil(pos: Position) -> f64 {
    match pos {
        Position::QB => 650_000.0,
        Position::OT | Position::IOL => 425_000.0,
        Position::EDGE | Position::DT => 425_000.0,
        Position::RB => 250_000.0,
        Position::WR => 187_500.0,
        Position::TE => 150_000.0,
        Position::LB => 200_000.0,
        Position::CB | Position::S => 172_500.0,
        Position::K | Position::P | Position::LS => 25_000.0,
    }
}

/// Buying past the going rate (minor bug 61): a reach program whose money
/// ranks at least this many places above its standing in its division
/// attacks the status quo. Texas Tech, Oregon in its rise and Miami in 2024
/// spent like top-five programs from outside the top 20 (proposed, not
/// confirmed).
const BUY_RANKS: usize = 10;

/// A collective budget that pays major-program market rates.
fn nil_scale(d: Division) -> f64 {
    match d {
        Division::FBS => 10.0e6,
        Division::FCS => 0.4e6,
        _ => 0.1e6,
    }
}

fn level_value(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => 0.55,
        Division::D2 => 0.3,
        Division::NAIA => 0.25,
        Division::D3 => 0.2,
        Division::JUCO => 0.35,
    }
}

/// A recruit's own feel for each school (dynasty item 11.1): the campus, the
/// people he met, a friend there, how a visit went. It differs from kid to
/// kid and school to school, so two 5-stars rank the same schools
/// differently. The spread (sd, in utility points; the old one was 0.04)
/// is sized so the top program signs about 14% of a class's FBS 5-stars,
/// as in 247Sports' 2024 and 2025 classes (Ohio State 5 of 36; Georgia and
/// Texas 4 of 32), not the 30-36% of long worlds before (proposed, not
/// confirmed).
pub(crate) const FEEL_SD: f64 = 0.07;

/// How deep down each position board a staff recruits all year (11.18):
/// three targets per spot in its plan, plus three, the way real staffs
/// offer about three recruits per place in a class (proposed, not confirmed).
const RECRUITED_PER_SPOT: usize = 3;
const RECRUITED_EXTRA: usize = 3;

/// Official visits a recruit takes: the NCAA's limit of five to June 30,
/// 2023; since July 1, 2023 there is no limit, one a school, and the
/// weekends of his June and his fall hold about five (proposed, not
/// confirmed), so a recruit still saves them for the schools he likes best.
pub(crate) const OFFICIAL_VISITS: usize = 5;

/// A committed recruit's chance of an official visit on a weekend open to
/// one: what every recruit's was before his officials were spread over his
/// offers (thread "Get blue chips committing on time").
const OFFICIAL_COMMITTED: f64 = 0.12;

/// The NCAA's cap on a recruit's official visits on a date: five to June
/// 30, 2023, none since (unlimited, one a school, from July 1, 2023).
pub fn official_cap(d: Date) -> Option<usize> {
    (d < Date::ymd(2023, 7, 1)).then_some(OFFICIAL_VISITS)
}

/// Whether any transfer who is academically eligible plays at once: the
/// NCAA's vote of April 17, 2024 freed every transfer for the 2024 season
/// on, those who had already moved included (minor bug B11). A move from
/// September on counts toward the next season.
pub fn multi_transfers_free(day: Date) -> bool {
    let season = if day.month() >= 9 { day.year() + 1 } else { day.year() };
    season >= 2024
}

/// A college player's earlier transfers between four-year schools: the
/// schools on his path before the one he is at now, junior colleges left
/// out (minor bug B11: high school moves don't count).
pub fn four_year_transfers(w: &World, p: &Person) -> u32 {
    let n = p.path.len().saturating_sub(1);
    p.path[..n].iter().filter(|&&c| w.programs.get(c).is_some_and(|x| x.division != Division::JUCO)).count() as u32
}

/// Whether a transfer sits out his first season at his new school. Before
/// the one-time exception (2021) a transfer into FBS sat a year, unless he
/// came from a junior college or, from 2006 (the graduate transfer
/// exception), had graduated. From 2021 a first undergraduate transfer
/// plays at once, but a second one into Division I still sat until April
/// 17, 2024 (minor bug B11).
pub(crate) fn transfer_sits(
    day: Date,
    one_time: bool,
    to: Division,
    from: Division,
    graduated: bool,
    before: u32,
) -> bool {
    let grad_free = graduated && day.year() >= 2006;
    if from == Division::JUCO || grad_free {
        return false;
    }
    if !one_time {
        return to == Division::FBS;
    }
    before >= 1 && matches!(to, Division::FBS | Division::FCS) && !multi_transfers_free(day)
}

/// Whether player `p` would sit out his first season at a school of `to`
/// if he moved today: the rules of the day (`transfer_sits`), and once the
/// college sports law is signed the law's own (`sports_act::sits`), one
/// free move since that day. `one_time` is the next season's rule book's.
pub fn sits_there(w: &World, p: &Person, to: Division, one_time: bool) -> bool {
    if super::sports_act::in_force(w) {
        return super::sports_act::sits(w, p, to);
    }
    let from = p.college.map_or(to, |c| w.programs[c].division);
    transfer_sits(w.today, one_time, to, from, p.cal.graduated, four_year_transfers(w, p))
}

/// [`sits_there`] by the rules of the next fall, as he, his staff and every
/// staff that wants him know them before he moves. It keeps men home
/// (`sports_act::sit_hold`), lowers what a school pays for him
/// (`sports_act::bid_share`), and it is a season he and the staff that takes
/// him give up (`suitors`). Until 2026-12-30 only the college sports law's
/// year was weighed before the move. The NCAA's own, before 2021 and for a
/// second transfer until April 2024, was booked once he had landed, so men
/// moved between FBS schools in the 2010s as if they would play at once. A
/// man whose school drops football never sits.
pub fn would_sit(w: &World, p: &Person, to: Division) -> bool {
    // A move from September on counts toward the next season.
    let fall = if w.today.month() >= 9 { w.today.year() + 1 } else { w.today.year() };
    p.college.is_none_or(|c| w.programs[c].plays(fall)) && sits_there(w, p, to, w.changes.rules(fall).one_time_transfer)
}

/// [`would_sit`] at every division.
fn sits_by_level(w: &World, p: &Person) -> [bool; DIVISION_COUNT] {
    let mut v = [false; DIVISION_COUNT];
    for d in Division::ALL {
        v[d as usize] = would_sit(w, p, d);
    }
    v
}

/// The FBS's limit on official visitors a school hosts in a cycle, and the
/// cycle's first day (minor bug B2): 56 a year from August 1 to July 31,
/// from April 2020 (Proposal 2019-36) April 1 to March 31, 70 from April
/// 2023; waived from April 2024 and dropped for 2026-27 (Proposal 2026-4).
/// FCS schools have no school limit here (proposed, not confirmed).
pub fn school_official_cap(d: Date) -> Option<(usize, Date)> {
    if d >= Date::ymd(2024, 4, 1) {
        return None;
    }
    let y = d.year();
    if d >= Date::ymd(2020, 4, 1) {
        let start = if d.month() >= 4 { Date::ymd(y, 4, 1) } else { Date::ymd(y - 1, 4, 1) };
        return Some((if start >= Date::ymd(2023, 4, 1) { 70 } else { 56 }, start));
    }
    Some((56, if d.month() >= 8 { Date::ymd(y, 8, 1) } else { Date::ymd(y - 1, 8, 1) }))
}

/// Official visitors each program has hosted since `start`.
pub(crate) fn officials_hosted(w: &World, start: Date) -> Vec<usize> {
    let mut n = vec![0usize; w.programs.len()];
    for p in &w.people {
        for v in &p.cal.visits {
            if v.2 == super::Visit::Official && v.1 >= start && v.0 < n.len() {
                n[v.0] += 1;
            }
        }
    }
    n
}

/// A redshirt's portal rate before his stars (11.17), on the same scale as
/// the backup's 0.18 and the rotation player's 0.07 in `PIPELINE`. These
/// rates go through the portal's bell-shaped draw, so the real yearly
/// chance is far smaller: about 1.1% here against 2.7% for a backup. A
/// redshirt freshman usually waits a year, so he leaves less often than an
/// older backup (proposed, not confirmed).
pub(crate) const REDSHIRT_PORTAL: f64 = 0.12;

/// How much more a recruit cares about playing early, by his stars (dynasty
/// item 11.3): a top recruit expects to play by his second year and leave
/// for the NFL after his third. 1.0 up to two stars, then +0.08 a star, so
/// a 5-star weighs his position room 1.24 times as much. At +0.25 a star
/// 5-stars scattered to 22 programs a class, far more than the real 15-17
/// (proposed, not confirmed).
pub(crate) fn early_weight(stars: u8) -> f64 {
    1.0 + 0.08 * (stars as f64 - 2.0).max(0.0)
}

/// How close a school feels (fix list 2.1; recruit weights lane RW4): half
/// of it is the drive his parents make on game day, most of it gone past a
/// few hundred miles, and half is how far away he will be living at all,
/// which every mile takes something from until about a flight across the
/// country ([`ACROSS`]). 1 at home, 0.68 at 300 miles, 0.38 at 800, 0.31 at
/// 1,000, 0.18 at 1,500, 0.01 past 2,200.
///
/// The drive alone was the whole curve until 2026-12-29 (0.12 at 800, 0.08
/// at 1,000, 0.02 at 2,000), so a boy from Florida read Oregon as he read
/// Oklahoma and nothing past 1,000 miles cost a school anything. Real
/// interest keeps falling: against a school 500 to 700 miles off, the odds
/// that a boy signs are 0.53 times as good at 950 to 1,300 miles, 0.33 at
/// 1,300 to 1,800 and 0.29 past that, each school's size taken out (12,210
/// FBS signees 2021-25; 0.66, 0.48 and 0.41 for 8,103 transfers 2022-25,
/// `data/real-world/distance_pull.json`). Proposed, not confirmed.
pub fn closeness(miles: f64) -> f64 {
    0.5 * drive(miles) + 0.5 * (1.0 - miles / ACROSS).max(0.0)
}

/// How near home is by car: 1 at home, 0.5 at 300 miles ([`DRIVE`]), 0.08 at
/// 1,000. The drive's part of [`closeness`], and on its own what a man away
/// from home feels, who misses the weekends he could be back: a homesick
/// spell and news from home (`folk::life`, `stay_read`).
pub(crate) fn drive(miles: f64) -> f64 {
    1.0 / (1.0 + (miles / DRIVE).same_powi(2))
}

/// The miles that halve the drive's part of [`closeness`].
const DRIVE: f64 = 300.0;
/// The miles past which a school is as far away as any ([`closeness`]).
const ACROSS: f64 = 2200.0;

/// How much of its time a staff gives a boy on its board, 1 the typical
/// signee's: more the closer he lives (the coach who can drive to his
/// Friday game sees him ten times for every flight; `close` is
/// [`closeness`]), and a little more in the school's own state, whose high
/// school coaches it can't afford to lose. It sizes the bond its coaches
/// build with him (`fortunes::HC_BOND`), and the coordinator's map reads
/// the same ([`NEAR_BOND`]).
///
/// Until 2026-12-29 (lane RW4) it was 1.4 inside the state line and 0.85
/// outside it, whatever the miles (fix list 2.5). When lane P3 made the
/// bond four times as big, that step at the border grew with it to 0.3
/// appeal points, twice all the miles from home together, and nothing about
/// the boy faded it: five-stars signed in their own state 52% of the time
/// (real 40%). Sized so the typical signee's time is what it was. Proposed,
/// not confirmed.
fn staff_time(close: f64, own_state: bool) -> f64 {
    STAFF_ANYWHERE + STAFF_NEAR * close + if own_state { STAFF_OWN_STATE } else { 0.0 }
}

const STAFF_ANYWHERE: f64 = 0.6;
const STAFF_NEAR: f64 = 0.65;
const STAFF_OWN_STATE: f64 = 0.2;

/// What living next door to a school is worth to it over living across the
/// country, and what its own state adds, in the bond its staff builds
/// ([`staff_time`] at a typical staff's bond, 0.6 appeal points): the
/// coordinator's map (`ground::staff::pull`) weighs it beside the boy's own
/// want to be near home. Proposed, not confirmed.
pub(crate) const NEAR_BOND: (f64, f64) = (0.6 * STAFF_NEAR, 0.6 * STAFF_OWN_STATE);

/// Whether he lives within `miles` of a school, from his own town to its
/// campus. Reading it state center to state center (until 2026-12-29, lane
/// RW4) had a boy in El Paso next door to Houston and one in Jacksonville
/// far from Georgia Southern.
fn lives_near(schools: &[super::high_school::HighSchool], p: &Person, prog: &Program, miles: f64) -> bool {
    home_miles(schools, p, prog) <= miles
}

/// Miles from his home, his high school's town, to a program's campus
/// (minor bug 255). Before, a recruit read every school in his own state as
/// 60 miles off and every other state from its center, so a Jacksonville
/// kid read Miami, about 330 miles away, at 0.96 and Georgia Southern,
/// about 150, at 0.52 (Florida to Georgia's center, 289 miles), and the big
/// states' kids stayed home far more than real (Florida's FBS players in
/// Florida 39-46% against 24, Texas's 60-62% against 47). A town the towns
/// table lacks reads its state's center, as before.
pub(crate) fn home_miles(schools: &[super::high_school::HighSchool], p: &Person, prog: &Program) -> f64 {
    campus_miles(home_place(schools, p.hs, p.home_state), prog)
}

/// [`home_miles`] for the screens: person `i`'s home to program `j`'s
/// campus, the miles his own choice reads.
pub fn miles_to_campus(w: &World, i: usize, j: usize) -> f64 {
    home_miles(&w.high_schools, &w.people[i], &w.programs[j])
}

/// Where a recruit lives: his high school's town, or his state's center
/// when the school or its town is unknown.
pub(crate) fn home_place(schools: &[super::high_school::HighSchool], hs: usize, home_state: usize) -> (f64, f64) {
    match schools.get(hs) {
        Some(h) => geo::place(h.state, &h.town),
        None => {
            let (_, lat, lon) = geo::STATE_CENTERS[home_state.min(50)];
            (lat, lon)
        }
    }
}

/// Miles from a place to a program's campus.
pub(crate) fn campus_miles(place: (f64, f64), prog: &Program) -> f64 {
    geo::miles_between(place, geo::campus(prog.state, &prog.city))
}

/// How much a recruit leans toward the school he grew up cheering for
/// (fix list 2.3), for a kid whose home want is typical ([`home_ties`]).
/// Proposed, not confirmed.
const CHILDHOOD_LEAN: f64 = 0.18;

/// How much of his stay-home lean and his childhood team a recruit carries
/// (recruit weights lane RW3, `docs/design/recruit-weights.md`, item 3):
/// his decider's home want, with the pull of any news from home, against the
/// typical decider's. Both ties are sized for the typical kid, so a kid who
/// puts home last (about 0.05, a third of typical) carries a third of
/// either, the family that wants him close (0.25 and up) nearly twice, and
/// the class as a whole the same as before. Linear, as distance reads the
/// same want. Proposed, not confirmed; lane RW4 refits home's sizes.
pub(crate) fn home_ties(home_want: f64) -> f64 {
    home_want.max(0.0) / TYPICAL_HOME_WANT
}

/// The typical decider's home want (`background::generate_family`: the
/// kid's own share, about 0.127 on average, and a parent, grandparent or
/// handler's agenda on top; 0.152 over 400,000 draws).
const TYPICAL_HOME_WANT: f64 = 0.152;

/// Where a recruit's read of a program's name stops growing (dynasty item
/// 8, Cain 2026-10-29): every program at or above 85% of the old leader's
/// name reads the same, and so does the 5-star pull, its cube. Below that a
/// bigger name still counts for more. In test worlds a bend at 75% left
/// the national names small gaps that kept the same three programs on top;
/// the tie, with home fading (minor bug 89), cut the share of seasons the
/// same three held the most talent from 81% to 61% (real 51%).
const NAME_TIE: f64 = 0.85;

/// A level's typical name (realism audit item 6): about the middle of FBS
/// (its programs' mean `prestige_rel`, 0.70 on the seed 321 world). Only a
/// level's typical name is made smaller by the level ([`name_read`]).
/// Proposed, not confirmed.
const NAME_TYPICAL: f64 = 0.7;

/// The name a recruit reads in a program (realism audit item 6): its level's
/// typical name made smaller the lower the level is, as before (`lv` from
/// [`recruit_level`]), plus how far its own name stands from that typical
/// one, read at full size at every level. A kid choosing among a division's
/// schools reads the gap between its winners and its losers as a kid
/// choosing among FBS schools does. Before, the whole name was scaled by
/// the level, so a lower division's best and worst names stood half to
/// three quarters as far apart as FBS's, below a kid's own feel for a
/// campus and the miles from home, and every lower-division class landed
/// nearly at random: Division III's starters stood 1.3 overall points apart
/// from program to program (a random draw gives 0.9, FBS 3.6) and its teams
/// 7.4 points of margin apart, where real Division III's stand 21.8 apart
/// and keep their place (a team's margin correlates 0.89 with its last
/// season's, FBS 0.74; CFBD, Division III 2022-25, FBS 2014-25). A name
/// stops growing at the top of its division: among FBS's national names at
/// `NAME_TIE` (dynasty item 8, sized on FBS's titles), below FBS at the old
/// leader's own size (`LOWER_NAME_TIE`). Below FBS 85% of the leader of 30 years ago is the
/// middle of the division, not its top, since the parts of a name that
/// barely differ there (fans, boosters, the stage) fill most of it: the tie
/// at 85% held a fifth to nearly half of each lower division at one name.
/// The old leader's size ties a tenth or less, as `NAME_TIE` does about the
/// top tenth of FBS (seed 321 world). On its own it widens a lower division
/// only a little (Division III teams 7.4 to 7.9 points apart a year on),
/// since a lower-division recruit holds about one offer and takes it
/// (`GAPS.md`). Proposed, not confirmed.
fn name_read(prog: &Program, lv: f64) -> f64 {
    NAME_TYPICAL * (0.4 + 0.6 * lv) + (brand_of(prog) - NAME_TYPICAL)
}

/// Where a name stops growing below FBS (realism audit item 6): the size of
/// its division's leader when recorded history began. Proposed, not
/// confirmed.
const LOWER_NAME_TIE: f64 = 1.0;

/// A program's name as every recruit's read takes it: its `prestige_rel`,
/// grown no further than the top of its division (`NAME_TIE` among FBS's
/// national names, `LOWER_NAME_TIE` below FBS; realism audit item 6). The
/// name read, a 5-star's pull, the name a recruit's six parts show and the
/// bond's standing all read it.
fn brand_of(prog: &Program) -> f64 {
    let tie = if prog.division == Division::FBS { NAME_TIE } else { LOWER_NAME_TIE };
    prog.prestige_rel.min(tie)
}

/// How much home still pulls a recruit (minor bug 89): closeness, his
/// stay-home lean and the team he grew up with count less as power programs
/// from outside his state offer him. A kid courted from across the country
/// has seen the national stage and weighs more than home; a kid with one
/// out-of-state power offer barely changes. 1 with none, falling toward
/// the floor: `HOME_FADE_FLOOR + (1 - floor) × e^(-offers / HOME_FADE_OFFERS)`.
/// Sized against the real share of FBS signees who stay in their home
/// state, by stars (classes 2010-2025, sportsdataverse `cfb_recruits` matched
/// to cfbfastR rosters): 2-stars 34%, 3-stars 33%, 4-stars 40%, 5-stars 45%.
/// The world's blue chips signed in-state 55-59% before. Calibrated on seven
/// 30-year worlds, blue chips at their signing school in the last two
/// classes (real 41%, 5-stars 45%): no fade 62% (5-stars 73%), a floor of
/// 0.4 over 5 offers 46-47%, 0.5 over 3 offers 43-49%, 0.3 over 4 offers
/// 40-41% (5-stars 46-56%). Proposed, not confirmed.
const HOME_FADE_FLOOR: f64 = 0.3;
const HOME_FADE_OFFERS: f64 = 4.0;

/// How much home pulls him, from the floor to 1 ([`HOME_FADE_FLOOR`]): his
/// offers (the early ones and the last stage's) from power-conference
/// programs outside his home state.
pub(crate) fn home_weight(programs: &[Program], p: &Person, year: i32) -> Home {
    let mut seen: Vec<usize> = Vec::with_capacity(32);
    for j in p.cal.early_offers.iter().map(|o| o.0).chain(p.cal.offers.iter().copied()) {
        if !seen.contains(&j) {
            seen.push(j);
        }
    }
    let away =
        seen.iter().filter(|&&j| programs[j].state != p.home_state && programs[j].power_conference(year)).count();
    let fade = home_fade(away as f64);
    Home { miles: fade, ties: fade }
}

/// How much home pulls a player choosing a school, against a recruit nobody
/// courts from far away (1): the miles, and his ties there (his pull to
/// stay in his state and the team he grew up with).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Home {
    pub miles: f64,
    pub ties: f64,
}

/// Home for a transfer (recruit weights lane RW4). A staff that lands him
/// in two weeks has no year of short drives to build on, so the miles are
/// his alone to weigh, and he weighs them twice as hard as a recruit does;
/// the ties of the boy he was count for less, since he has lived away from
/// them. Before (1 and 1) he read the state line above all: of two schools
/// as far from home the one in his state was 3.6 times as likely (real
/// 2.3), while one past 1,800 miles lost a fifth against one at 600 (real
/// three fifths). Proposed, not confirmed.
pub(crate) const TRANSFER_HOME: Home = Home { miles: 2.0, ties: 0.6 };

/// How much home pulls a recruit who holds this many offers from power
/// programs outside his home state ([`home_weight`]'s curve; national
/// recruiting NR1 reads a typical kid's by his stars).
pub(crate) fn home_fade(away: f64) -> f64 {
    HOME_FADE_FLOOR + (1.0 - HOME_FADE_FLOOR) * (-away / HOME_FADE_OFFERS).same_exp()
}

/// What a program's level and name are worth to a recruit with these
/// prestige and development wants: the level and name parts of
/// [`utility_fit`], with a 5-star's pull to the very top for a 5-star.
/// National recruiting NR1 reads your pull in an area with it.
pub(crate) fn level_name_pull(prog: &Program, year: i32, prestige: f64, development: f64, five_star: bool) -> f64 {
    let lv = recruit_level(prog, year);
    let mut u = 1.6 * lv * (0.5 + prestige + development) + (0.25 + prestige) * name_read(prog, lv);
    if five_star {
        u += FIVE_STAR_PULL * brand_of(prog).same_powi(3) * lv;
    }
    u
}

/// How much a recruit weighs a program's brand exposure (GR45): once for a
/// boy nobody follows, up to twice for the class's biggest following, by
/// his following's share of it (`following::class_tops`): the stage is part
/// of his business.
fn stage_weight(p: &Person) -> f64 {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => 1.0 + p.spotlight.clamp(0.0, 1.0) as f64,
        _ => 1.0,
    }
}

/// How much a school appeals to a recruit, from the wants of whoever decides (topic 5).
#[allow(clippy::too_many_arguments)]
fn utility(
    norms: &super::systems::SystemNorms,
    schools: &[super::high_school::HighSchool],
    p: &Person,
    wants: &super::background::Wants,
    prog: &Program,
    year: i32,
    nil_offer: f64,
    eval_rank: f64,
    room: f64,
    home: Home,
) -> f64 {
    let fits = super::systems::fits(&p.player, p.player.position, norms);
    utility_fit(&fits, schools, p, wants, prog, year, nil_offer, eval_rank, room, home)
}

/// A school's academics as he can use them: its grade, by how good a
/// student he is.
fn academics(p: &Person, prog: &Program) -> f64 {
    let grade = prog.grades[GradeCat::Academics as usize] / 100.0;
    grade * (0.5 + 0.5 * clamp((p.bg.gpa - 2.5) / 1.5, 0.0, 1.0))
}

/// [`utility`] from his fits to every system, read once (`systems::fits`).
/// `room` is the room at his spot there as he weighs it (`spot_room::open`,
/// room read lane RR2: in place of the school-wide playing-time grade, which
/// stays on the school's grades screen), `eval_rank` how high the staff has
/// him (1 the top of its board). `home` is how much home still pulls him
/// ([`home_weight`]; [`TRANSFER_HOME`] for a transfer).
#[allow(clippy::too_many_arguments)]
fn utility_fit(
    fits: &super::systems::PerSystem,
    schools: &[super::high_school::HighSchool],
    p: &Person,
    wants: &super::background::Wants,
    prog: &Program,
    year: i32,
    nil_offer: f64,
    eval_rank: f64,
    room: f64,
    home: Home,
) -> f64 {
    let close = closeness(home_miles(schools, p, prog));
    utility_near(close, fits, p, wants, prog, year, nil_offer, eval_rank, room, home)
}

/// [`utility_fit`] with how close the school is to him (`closeness`) read
/// already.
#[allow(clippy::too_many_arguments)]
fn utility_near(
    close: f64,
    fits: &super::systems::PerSystem,
    p: &Person,
    wants: &super::background::Wants,
    prog: &Program,
    year: i32,
    nil_offer: f64,
    eval_rank: f64,
    room: f64,
    home: Home,
) -> f64 {
    let g = |c: GradeCat| prog.grades[c as usize] / 100.0;
    let news = p.bg.news;
    let close_w = wants.close_to_home + news.home_pull();
    let prestige = (g(GradeCat::TitleChances)
        + g(GradeCat::StadiumAtmosphere)
        + g(GradeCat::Tradition)
        + stage_weight(p) * g(GradeCat::BrandExposure))
        / 4.0;
    // Money on a real scale (note 13), read against everything he will
    // have ([`money_feel`]). How much it matters is his family's need,
    // which ambition pulls against.
    let money = money_feel(p, year, nil_offer);
    let need = clamp(0.25 + 0.75 * (1.0 - p.bg.money) + news.need(), 0.1, 1.2);
    let drive = clamp((p.family.ambition - 10.0) / 10.0, -1.0, 1.0);
    let money_w = wants.money * need * (1.0 - 0.35 * drive);
    // What the ambitious kid weighs instead: the best path to the pros.
    let path_w = 0.35 * drive.max(0.0) * wants.money;
    let playing = room * (0.6 + 0.4 * eval_rank);
    let academics = academics(p, prog);
    // The pro pipeline and the head coach as gaps against the level's
    // typical program (lane RW2), its record with kids rated like him at
    // his position (developer's loop lane DL9), and the room he joins: his
    // position coach and his side's coordinator (lane RW1).
    let development = super::dev_gap::development(p, prog);
    // Every recruit wants the biggest name he can get at a level; how much
    // more depends on what he (or his decider) wants. A name reads at its
    // level's size, and its standing in its level at full size
    // ([`name_read`]). Among FBS's national names it stops growing
    // (dynasty item 8, `NAME_TIE`): past 85% of the leader of 30 years ago a
    // program is one of the blue bloods, not a bigger one, so a run of
    // titles can't lift it clear of the rest of the elite.
    let brand = brand_of(prog);
    let lv = recruit_level(prog, year);
    let mut u = 1.6 * lv * (0.5 + wants.prestige + wants.development)
        + (0.25 + wants.prestige) * name_read(prog, lv)
        + 0.1 * g(GradeCat::Facilities)
        // Campus life, by how much this kid cares (Capital lane C2), read
        // around a typical campus.
        + super::capital::rooms::campus_life_want(p) * (g(GradeCat::CampusLife) - 0.77)
        + wants.prestige * prestige
        + money_w * money * 1.5
        + home.miles * close_w * close
        + wants.playing_time * playing
        + wants.academics * academics
        + (wants.development + path_w) * development
        + path_w * playing;
    // No athletic scholarships the season he would arrive (`ncaa::aid`): the
    // Pioneer League gives none (the family pays), the Ivy League and the
    // Patriot League before 2013 only need-based aid. A scholarship offer
    // elsewhere usually wins. A service academy pays his whole way, so his
    // family pays nothing there either, but he owes the years of service
    // after ([`service_cost`]).
    match super::ncaa::aid(prog, year + 1) {
        super::ncaa::Aid::None => u -= 0.8 * (1.0 - 0.6 * p.bg.money),
        super::ncaa::Aid::NeedBased => u -= 0.4,
        super::ncaa::Aid::Academy => u -= service_cost(p, wants, path_w, year + 1),
        super::ncaa::Aid::Athletic => {}
    }
    // Teammates and older kids from his school already there: a pipeline school feels familiar.
    if let Some(&(v, _)) = prog.hs_pipeline.get(&p.hs) {
        u += 0.12 * v;
    }
    // The program's stories this week (S4): a scandal or a hot seat is
    // rivals' material in his living room, a rising story a lift.
    u += prog.story_push as f64;
    // SK20: a pro day the league's head men come to sells the path to the
    // pros, more to the kid who wants it.
    u += prog.pro_day as f64 * (0.6 + wants.development + path_w);
    // His own pull to stay in his state, and the team he grew up with
    // (fix list 2.2, 2.3; the lean is proposed, not confirmed), both fading
    // as the country courts him (minor bug 89) and both as big as home is
    // to whoever decides (lane RW3, [`home_ties`]).
    let ties = home.ties * home_ties(close_w);
    if prog.state == p.home_state {
        u += ties * p.stay_home;
    }
    if p.childhood_team.map(usize::from) == Some(prog.id) {
        u += ties * CHILDHOOD_LEAN;
    }
    if p.family.older_brother_at == Some(prog.id) {
        u += brother_pull(&p.family);
    }
    // A system that shows him off (S7): a receiver leans to a passing
    // offense, a back to a running one.
    u += SHOWCASE * super::systems::showcase(fits, p.player.position, &prog.installed);
    // A 5-star is courted by everyone but signs with the few programs that
    // win titles and fill first rounds (about 15-17 sign one a year, real
    // 2024-25, 247Sports; dynasty item 11.1, proposed, not confirmed).
    if p.stars == 5 {
        u += FIVE_STAR_PULL * brand.same_powi(3) * lv;
    }
    u
}

/// What his older brother's program is worth to him: the brother he wants to
/// follow, or a name to get out from under. His family's side of it is
/// `family_say`.
pub(crate) fn brother_pull(f: &super::background::Family) -> f64 {
    if f.follows_brother { 0.15 } else { -0.05 }
}

/// What the years of service after a service academy cost a recruit who
/// would arrive in `season`, in appeal points (`ncaa::SERVICE_YEARS`): the
/// years in uniform themselves, a cost to a boy who doesn't want that life
/// and a pull to one called to it ([`service_call`]), the academy years
/// before them ([`ACADEMY_LIFE`]), and the road to the
/// pros the service closes for a boy with a real chance at it, by his
/// stars ([`PRO_HOPE`]), the rule of the day (`ncaa::pro_door`) and how much
/// whoever decides weighs development and the pro path, as the level's
/// own term in [`utility_fit`] does. The development reason carries it on
/// the screens ([`six_parts`]). Sizes proposed, not confirmed.
pub(crate) fn service_cost(p: &Person, wants: &super::background::Wants, path_w: f64, season: i32) -> f64 {
    let stars = if p.player.position.is_specialist() { p.camp_stars } else { p.stars };
    let hope = PRO_HOPE[(stars as usize).min(5)];
    let pro = SERVICE_PRO * hope * (1.0 - super::ncaa::pro_door(season)) * (0.5 + wants.development + path_w);
    let call = service_call(p);
    SERVICE_LIFE * (1.0 - 2.0 * call) + ACADEMY_LIFE * (1.0 - call) + pro
}

/// [`service_cost`]'s academy years themselves, before any service, at no
/// call to serve: plebe summer and the plebe year's regimen, the
/// military training and the full academic load beside football, a
/// summer of training each year, no ordinary college life, and for many a
/// year at the prep school first. A boy called to serve can serve from any
/// school through ROTC, so the call only shrinks this cost, it never turns
/// it into a pull. Measured on a seed 673 world (2026-12-21, `star_mix
/// build 673 5 0.25`): at 0.5 the academies sign 1.35% of the country's
/// three-stars (real about 1.4%, some 25 of 1,800 a year); at 0 2.9%, at
/// 1.0 0.96% with smaller classes. Size proposed, not confirmed.
const ACADEMY_LIFE: f64 = 0.5;

/// How much a boy is drawn to serve, 0-1: his own (the military life, a
/// parent or grandparent who served, the career an officer's commission
/// starts), drawn once from his id, a little higher with grit and with a
/// family that has little (a paid way and a career after). At 0.5 the
/// service years neither cost nor pull; about one recruit in eight is past
/// it. Sizes proposed, not confirmed.
pub(crate) fn service_call(p: &Person) -> f64 {
    let z = super::key_normal(SERVICE_KEY, p.player.id as u64);
    let grit = (p.bg.grit - 10.0) / 10.0;
    clamp(CALL_MEAN + CALL_SD * z + 0.05 * grit + 0.05 * (0.5 - p.bg.money), 0.0, 1.0)
}

/// Whether a boy has applied to the service academies: a nomination (from
/// his member of Congress, a senator or the vice president), the medical
/// exam and the fitness test, the file every appointee needs by his senior
/// fall. A recruited athlete is pushed to apply, but a boy with no wish to
/// serve doesn't start the file, and the medical exam stops some who do
/// (asthma, eyesight, an old injury; waivers save most). Drawn once from
/// his id by his call to serve ([`service_call`]): none below
/// `APPLY_FROM`, every one past `APPLY_FULL`, `MEDICAL_PASS` of them
/// through the exam. Sizes proposed, not confirmed.
pub(crate) fn academy_applicant(p: &Person) -> bool {
    let apply = clamp((service_call(p) - APPLY_FROM) / (APPLY_FULL - APPLY_FROM), 0.0, 1.0);
    key_uniform(APPLY_KEY, p.player.id as u64) < apply * MEDICAL_PASS
}

/// Whether a program can admit a boy as a recruit: anyone at a school that
/// gives athletic aid or none, and at a service academy only a boy who has
/// applied ([`academy_applicant`]). An academy's coaches recruit him and
/// push the file, but the appointment is the academy's: no file, no
/// letter, whatever his talent (before 2026-12-20 an academy offered every
/// boy it could read, so its national admissions list held every rated kid
/// over its grade bar, and a three-star with no other FBS offer took it).
pub(crate) fn can_admit(prog: &Program, p: &Person) -> bool {
    !super::ncaa::service_academy(prog) || academy_applicant(p)
}

/// [`academy_applicant`]'s sizes: the call to serve where boys start to
/// apply and where all of them do, and the share through the medical exam.
const APPLY_FROM: f64 = 0.1;
const APPLY_FULL: f64 = 0.5;
const MEDICAL_PASS: f64 = 0.85;
/// The key of [`academy_applicant`]'s draw.
const APPLY_KEY: u64 = 0xA9_911C;

/// The years in uniform's cost to a boy with no call at all, and their pull
/// to one fully called ([`service_cost`]).
const SERVICE_LIFE: f64 = 0.4;
/// The road to the pros given up, at a hope of 1 with every door shut.
const SERVICE_PRO: f64 = 2.5;
/// A boy's chance at the pros as his stars tell it (unrated to five stars):
/// about half the five-stars drafted, a fifth of the four-stars, one in 20
/// three-stars, fewer below (247Sports composite against the draft,
/// 2010-2020 classes).
const PRO_HOPE: [f64; 6] = [0.01, 0.01, 0.015, 0.05, 0.2, 0.5];
/// [`service_call`]'s centre and spread.
const CALL_MEAN: f64 = 0.25;
const CALL_SD: f64 = 0.22;
/// The key of [`service_call`]'s draw.
const SERVICE_KEY: u64 = 0x5E2F_1CE5;

/// How much more a 5-star leans to the very top programs (X1).
const FIVE_STAR_PULL: f64 = 0.25;

/// The level a recruit reads in a school (lane 10 follow-up, minor bug
/// 17): an FBS school outside the power conferences that year is a step
/// below the rest of FBS, with less TV, a narrower way into the playoff
/// and fewer draft picks. Without it a four-star weighed a Group of 5
/// offer like a Power 4 one, separated only by the name, and the Group of
/// 5 signed 4.9 four-stars a school over four classes against a real 0.9
/// (247Sports composite, 2022-25; 230 of 272 had a Power 4 offer).
/// Proposed, not confirmed.
fn recruit_level(prog: &Program, year: i32) -> f64 {
    let lv = level_value(prog.division);
    if prog.division == Division::FBS && !prog.power_conference(year) { lv * GROUP_OF_FIVE_LEVEL } else { lv }
}

/// The Group of 5's level against the rest of FBS (1.0) and the FCS (0.55):
/// proposed, not confirmed.
const GROUP_OF_FIVE_LEVEL: f64 = 0.85;

/// Where a school stands against the others a recruit is choosing between,
/// for how much of a coach's bond counts (program fortunes lane P3,
/// question 11, Cain 2026-11-26): its level times its name, 0.9 for the
/// level alone and 0.1 more for a national name (a name stops growing at
/// the top of its division, [`brand_of`], so every blue blood stands the
/// same). A Power 4 school reads 0.92 to 0.98 whatever its name, the best
/// Group of 5 name 0.80, so
/// Power 4 schools fight each other with the whole bond and a Group of 5
/// school has to win its way up through its name before a great
/// recruiter's bond counts against them. Proposed, not confirmed.
pub(crate) fn bond_standing(prog: &Program, year: i32) -> f64 {
    recruit_level(prog, year) * (1.0 - BOND_NAME + BOND_NAME * brand_of(prog))
}

/// How much of a school's standing is its name (lane P3, second arm: the
/// first, 0.4, held a Power 4 riser against the national names in nearly
/// every recruit's field and left strength where the fitted bond had it).
/// Proposed, not confirmed.
const BOND_NAME: f64 = 0.1;

/// How many of a recruit's favourite schools (his official visits) are the
/// field a bond is read against.
const BOND_FIELD: usize = OFFICIAL_VISITS;

/// How much a system that shows a recruit off counts, at full fit (S7;
/// a third of the childhood lean, proposed, not confirmed).
const SHOWCASE: f64 = 0.06;

/// A staff's lean to a recruit who suits its systems, in standard
/// deviations of evaluation per unit of fit (S6).
const FIT_EVAL: f64 = 0.3;

/// What each of the services' stars above two is worth on a staff's board,
/// in film standard deviations (lane 10 follow-up, minor bug 17). Without
/// it staffs read only their own looks and passed on a third of the
/// four-stars, who fell to the Group of 5 and the FCS (4.2 and 0.9 a school
/// over four classes against a real 0.9 and 0.1, 247Sports composite
/// 2022-25), though most had two or more Power 4 offers. Proposed, not
/// confirmed.
const STAR_EVAL: f64 = 0.5;

/// What a desperate school (S7, S7a) adds for a timed burner, in film
/// standard deviations, half again with two or more signs (proposed, not
/// confirmed). A head coach on the hot seat (`staff::hot_seat`) is a sign.
const BURNER_EVAL: f64 = 1.0;

/// What a recruit or transfer sees of a roster beyond the school's grades
/// (trial 3 item 4, Raichel 2026-10-14): the room at his own position, and
/// the units his position leans on. A QB wants receivers and a line, a corner
/// wants a pass rush. Weights are proposed, not confirmed.
///
/// The room is live (dynasty item 11.2): a recruit who commits, or a
/// transfer who lands, joins it at once, so the next recruit at his position
/// sees him. A recruit who flips leaves it again.
///
/// The room he weighs is the public one (room read lane RR2): each man
/// staying by his public read (`spot_room::read`), never his ratings, read
/// once for every program ([`RosterView::read_public`]). The overalls stay
/// for what a staff reads of its own men (the NIL bids' chance he plays)
/// and the units around him.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct RosterView {
    /// Per program and position: (overall, college seasons played, person) of each player.
    players: Vec<Vec<Vec<(f64, u32, usize)>>>,
    /// Per program and position: the men who will still be there when he
    /// arrives, as the public reads them: (read, seasons from his arrival,
    /// person; `spot_room::from_men`). Empty in a view from before lane
    /// RR2 until it is read again.
    #[serde(default)]
    public: Vec<Vec<Vec<(f64, u8, usize)>>>,
    /// Per program and position: the starters' average overall.
    unit: Vec<[f64; POSITION_COUNT]>,
    /// Per division and position: the typical starters' average.
    norm: [[f64; POSITION_COUNT]; DIVISION_COUNT],
    division: Vec<usize>,
    /// The programs that run the option, whose rooms start three backs and
    /// two receivers (`league::option_slots`). None in a view from before
    /// staffs could run it, until it is read again.
    #[serde(default)]
    option: Vec<bool>,
    /// Per program and position: bumped whenever the room changes, so a
    /// fit read once can be kept until it does.
    ver: Vec<[u32; POSITION_COUNT]>,
}

/// The units each position leans on, with weights.
fn linked(pos: Position) -> &'static [(Position, f64)] {
    use Position::*;
    match pos {
        QB => &[(WR, 0.35), (OT, 0.25), (IOL, 0.2), (TE, 0.2)],
        RB => &[(IOL, 0.45), (OT, 0.35), (TE, 0.2)],
        WR => &[(QB, 0.75), (OT, 0.25)],
        TE => &[(QB, 0.7), (OT, 0.3)],
        OT | IOL => &[(QB, 0.4), (RB, 0.3), (IOL, 0.15), (OT, 0.15)],
        EDGE => &[(DT, 0.5), (CB, 0.3), (LB, 0.2)],
        DT => &[(EDGE, 0.5), (LB, 0.5)],
        LB => &[(DT, 0.6), (EDGE, 0.4)],
        CB => &[(EDGE, 0.5), (S, 0.3), (DT, 0.2)],
        S => &[(CB, 0.5), (LB, 0.3), (EDGE, 0.2)],
        K | P | LS => &[],
    }
}

impl RosterView {
    /// The rosters as they stand, without the players in `gone` (portal entrants on their way out).
    fn new(programs: &[Program], people: &[Person], gone: &std::collections::HashSet<usize>) -> Self {
        let mut players = Vec::with_capacity(programs.len());
        let mut unit = Vec::with_capacity(programs.len());
        let mut sums = [[(0.0, 0.0); POSITION_COUNT]; DIVISION_COUNT];
        for prog in programs {
            let mut r: Vec<Vec<(f64, u32, usize)>> = vec![Vec::new(); POSITION_COUNT];
            for &i in prog.roster.iter().filter(|i| !gone.contains(i)) {
                let q = &people[i];
                r[q.player.position.index()].push((q.player.overall(), q.college_seasons, i));
            }
            let mut u = [0.0; POSITION_COUNT];
            for pos in Position::ALL {
                let v = &mut r[pos.index()];
                v.sort_by(|a, b| b.0.same_cmp(&a.0));
                let n = crate::game::roster::starters(pos).min(v.len());
                if n > 0 {
                    u[pos.index()] = v[..n].iter().map(|x| x.0).sum::<f64>() / n as f64;
                    let e = &mut sums[prog.division as usize][pos.index()];
                    e.0 += u[pos.index()];
                    e.1 += 1.0;
                }
            }
            players.push(r);
            unit.push(u);
        }
        let norm = sums.map(|d| d.map(|(t, n)| if n > 0.0 { t / n } else { 0.0 }));
        let division = programs.iter().map(|p| p.division as usize).collect();
        let option = programs.iter().map(super::option_staff::runs_it).collect();
        let ver = vec![[0; POSITION_COUNT]; programs.len()];
        RosterView { players, public: Vec::new(), unit, norm, division, option, ver }
    }

    /// The men who start at a spot in the offense program `j` runs.
    fn starters(&self, j: usize, pos: Position) -> usize {
        let runs_it = self.option.get(j).copied().unwrap_or(false);
        if runs_it { crate::league::option_slots(pos).starters } else { crate::game::roster::starters(pos) }
    }

    /// Every program's public room for men who arrive in season
    /// `arrival` (`spot_room::left_at`), without the men in `gone`.
    fn read_public(&mut self, w: &World, gone: &std::collections::HashSet<usize>, arrival: i32) {
        self.public = w
            .programs
            .par_iter()
            .map(|prog| {
                let mut r: Vec<Vec<(f64, u8, usize)>> = vec![Vec::new(); POSITION_COUNT];
                for &k in prog.roster.iter().filter(|k| !gone.contains(k)) {
                    let q = &w.people[k];
                    let left = super::spot_room::left_at(w, q, arrival);
                    if left > 0 {
                        r[q.player.position.index()].push((super::spot_room::read(w, q), left, k));
                    }
                }
                r
            })
            .collect();
    }

    /// A commitment or a transfer joins program `j`'s room (11.2): `read`
    /// is what the public has of him, there `left` seasons (a recruit his
    /// first three).
    #[allow(clippy::too_many_arguments)]
    fn join(&mut self, j: usize, pos: Position, who: usize, overall: f64, seasons: u32, read: f64, left: u8) {
        self.players[j][pos.index()].push((overall, seasons, who));
        if let Some(room) = self.public.get_mut(j) {
            room[pos.index()].push((read, left, who));
        }
        self.ver[j][pos.index()] += 1;
    }

    /// A recruit who flips leaves his old room (11.2).
    fn leave(&mut self, j: usize, pos: Position, who: usize) {
        self.players[j][pos.index()].retain(|e| e.2 != who);
        if let Some(room) = self.public.get_mut(j) {
            room[pos.index()].retain(|e| e.2 != who);
        }
        self.ver[j][pos.index()] += 1;
    }

    /// The public room at a spot at `j` (`read_public`), with the
    /// commitments since.
    fn men(&self, j: usize, pos: Position) -> &[(f64, u8, usize)] {
        self.public.get(j).map_or(&[][..], |r| &r[pos.index()][..])
    }

    /// The room as his choice weighs it (`spot_room::open`), over `h` seasons.
    fn open(&self, j: usize, who: usize, pos: Position, me: f64, h: u8) -> f64 {
        super::spot_room::grade_over(self.starters(j, pos), self.men(j, pos), who, me, h)
    }

    /// How a program's roster suits him, in utility points: his public room
    /// over the `h` seasons he weighs (`spot_room::Room::worth`), and the
    /// units around him. `me` is where he reads himself (`spot_room::me`).
    /// `early` is how much more than usual he cares about playing early
    /// (11.3). `who` is himself at `pos`, left out of the room.
    #[allow(clippy::too_many_arguments)]
    fn fit(
        &self,
        j: usize,
        who: usize,
        pos: Position,
        wants: &super::background::Wants,
        me: f64,
        h: u8,
        early: f64,
    ) -> f64 {
        let room = super::spot_room::worth_over(pos, self.starters(j, pos), self.men(j, pos), who, me, h);
        room_weight(wants, early) * room + (0.04 + 0.15 * wants.development) * self.cast(j, pos)
    }

    /// [`Self::open`] and [`Self::fit`] for a man who would sit out his first
    /// season at `j` ([`would_sit`]): a year without a snap, then the seasons
    /// he has after it against the men who will still be there. `h` counts
    /// the year he sits.
    #[allow(clippy::too_many_arguments)]
    fn after_a_year(
        &self,
        j: usize,
        who: usize,
        pos: Position,
        wants: &super::background::Wants,
        me: f64,
        h: u8,
        early: f64,
    ) -> (f64, f64) {
        use super::spot_room::{GRADE_LOW, grade_over, worth_over};
        let (starters, later) = (self.starters(j, pos), h.saturating_sub(1));
        let men: Vec<_> = self.men(j, pos).iter().map(|&(x, l, k)| (x, l.saturating_sub(1), k)).collect();
        let share = later as f64 / h.max(1) as f64;
        let open = GRADE_LOW + (grade_over(starters, &men, who, me, later) - GRADE_LOW) * share;
        let worth = worth_over(pos, starters, &men, who, me, later) * share - (1.0 - share);
        (open, room_weight(wants, early) * worth + (0.04 + 0.15 * wants.development) * self.cast(j, pos))
    }

    /// The units around a man at `pos` at `j` against the level's typical
    /// ones, -1 to 1.
    fn cast(&self, j: usize, pos: Position) -> f64 {
        let d = self.division[j];
        linked(pos)
            .iter()
            .map(|&(q, wt)| wt * clamp((self.unit[j][q.index()] - self.norm[d][q.index()]) / 4.0, -1.0, 1.0))
            .sum()
    }

    /// The least and the most `recruit_fit` can come to at `j`, whoever is
    /// in the room: nobody ahead of him, or everybody.
    fn fit_ends(&self, j: usize, pos: Position, wants: &super::background::Wants, early: f64) -> (f64, f64) {
        let around = (0.04 + 0.15 * wants.development) * self.cast(j, pos);
        let room = room_weight(wants, early);
        let rivals = if pos == Position::QB { QB_PATH * room * QB_RIVALS_CAP } else { 0.0 };
        (around - room - rivals, around + room)
    }

    /// The chance a recruit plays in his first two years at `j` (the new NIL
    /// scheme, item 8): the men at his spot who will still be there and be
    /// better than he will be (`me`), against its starting places
    /// (`nil_bid::play_chance`). The school's own read of its men.
    fn play_chance(&self, j: usize, who: usize, pos: Position, me: f64) -> f64 {
        super::nil_bid::play_chance(self.ahead(j, who, pos, me), self.starters(j, pos))
    }

    /// The men at his spot at `j` who will still be there in two years and
    /// be better than he will be (`me`): the depth his chance to play
    /// reads.
    fn ahead(&self, j: usize, who: usize, pos: Position, me: f64) -> usize {
        self.players[j][pos.index()].iter().filter(|&&(o, seasons, i)| i != who && seasons <= 2 && o + 2.0 > me).count()
    }

    /// The quarterbacks between a quarterback recruit and the starting job
    /// at `j` (minor bug 130), in seasons: each man's chance of being ahead
    /// of him on what the public sees (`spot_room::ahead`; room read item 6)
    /// times the share of the recruit's first three seasons he will still
    /// be there (`spot_room::left_at`). One quarterback plays, and a
    /// family reads the depth chart it can see, not true ratings.
    fn qb_rivals(&self, j: usize, who: usize, me: f64) -> f64 {
        let men = self.public.get(j).map_or(&[][..], |r| &r[Position::QB.index()][..]);
        let sum: f64 = men
            .iter()
            .filter(|m| m.2 != who)
            .map(|&(him, left, _)| super::spot_room::ahead(him, me) * left as f64 / 3.0)
            .sum();
        sum.min(QB_RIVALS_CAP)
    }

    /// A recruit's room at `j` (`fit`, over his first three seasons), and
    /// for a quarterback his path to the starting job (minor bug 130).
    fn recruit_fit(
        &self,
        j: usize,
        who: usize,
        pos: Position,
        wants: &super::background::Wants,
        me: f64,
        early: f64,
    ) -> f64 {
        let fit = self.fit(j, who, pos, wants, me, 3, early);
        if pos != Position::QB {
            return fit;
        }
        fit - QB_PATH * room_weight(wants, early) * self.qb_rivals(j, who, me)
    }
}

/// How much a recruit weighs his room at a program: more when he wants to
/// play, and more for a better recruit (11.3).
fn room_weight(wants: &super::background::Wants, early: f64) -> f64 {
    (0.06 + 0.2 * wants.playing_time) * early
}

/// A quarterback recruit's read of the rivals for the job (minor bug 130):
/// blue-chip quarterbacks pile into rooms that already hold young blue-chip
/// quarterbacks without it (a stacking index of 1.24-1.36 at the 10 programs
/// with the most blue chips, real 0.67; the top five took 21-24% of
/// blue-chip quarterbacks, real 14%; sportsdataverse cfb_recruits,
/// 2005-2025). Each man counts by his chance of being ahead of him (room
/// read lane RR1), at most two rivals' worth, and one knob for the whole
/// read against the room weight (proposed, not confirmed).
const QB_RIVALS_CAP: f64 = 2.0;
const QB_PATH: f64 = 1.0;

/// What staffs judge a recruit on before they align it by position: his
/// season's play, or for a kicker or punter what the kicking camps measure
/// (fix list 1.4).
pub(crate) fn film_raw(p: &Person, played: &[f64]) -> f64 {
    if p.player.position.kicks() {
        return specialist_grade(&p.player);
    }
    let now = p.last_performance.get().unwrap_or(p.player.overall());
    let f = if p.stage == Stage::HighSchool { played.get(p.home_state).copied().unwrap_or(1.0) } else { 1.0 };
    if f >= 1.0 {
        return now;
    }
    // Minor bug 20: the season's row is written before its games, so while
    // they are played his film is last season's, giving way week by week to
    // this one's as he plays it (`production::settle_state`).
    let rows = &p.player.history;
    let start = rows.last().map_or(now, |h| h.overall_start);
    let before = rows.len().checked_sub(2).and_then(|k| rows[k].performance.get()).unwrap_or(start);
    let now = p.last_performance.get().unwrap_or(start);
    (1.0 - f) * before + f * now
}

/// How much of each state's high school regular season has been played
/// (minor bug 20), 1 outside the season: film holds only the games played.
pub(crate) fn hs_played(w: &World) -> Vec<f64> {
    let Some(hs) = w.hs_season.as_ref() else { return vec![1.0; w.states.len()] };
    hs.states
        .iter()
        .map(|st| {
            if st.developed && !st.done {
                st.weeks.iter().filter(|&&g| g < w.today).count() as f64 / st.weeks.len().max(1) as f64
            } else {
                1.0
            }
        })
        .collect()
}

/// Kicking and snapping camps (fix list 1.5, 1.7). Kickers and punters, and
/// each high school's snapper who isn't a ranked prospect at his own
/// position, are seen at camps (more often when the family can pay, as in
/// visibility) and ranked against their own spot by what the camp measures.
/// Stars follow the national rank at the spot (`CAMP_TIERS`) and are the
/// camps' own (`camp_stars`), apart from the services'. Kickers and punters
/// are re-ranked at each rating, the latest standing. Snappers are found
/// once a class, at its first rating (`find_snappers`): a ranked snapper is
/// recruited as a long snapper from then on and keeps those stars.
fn camp_rankings(
    w: &mut World,
    pool: &mut [Recruit],
    seniors: &[usize],
    seed: u64,
    film_scale: (f64, f64),
    find_snappers: bool,
) {
    // Each high school's snapper: the best of the boys who work at it, not at QB, K or P.
    // The class that just signed is still on the rosters until June: skip it.
    let class = seniors.iter().map(|&k| w.people[pool[k].person].class_of).max().unwrap_or(i32::MIN);
    let mut snapper: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    let schools = if find_snappers { &w.high_schools[..] } else { &[] };
    for s in schools {
        let best = s
            .roster
            .iter()
            .copied()
            .filter(|&i| w.people[i].class_of >= class)
            .filter(|&i| !w.people[i].never_snaps)
            .filter(|&i| !matches!(w.people[i].player.position, Position::QB | Position::K | Position::P))
            .max_by(|&a, &b| {
                let f = |i: usize| {
                    let p = &w.people[i].player;
                    p.attributes.get(crate::attributes::Attr::LongSnapping)
                        + 0.1 * p.attributes.get(crate::attributes::Attr::FootballIq)
                };
                f(a).same_cmp(&f(b))
            });
        if let Some(i) = best {
            snapper.insert(s.id, i);
        }
    }
    let spots = [Position::K, Position::P, Position::LS];
    let mut lists: [Vec<(f64, usize)>; 3] = Default::default();
    for &k in seniors {
        let i = pool[k].person;
        // A new rating replaces the camps' last one, except a long snapper's.
        if find_snappers || w.people[i].player.position != Position::LS {
            w.people[i].camp_stars = 0;
        }
        let p = &w.people[i];
        let spot = if p.player.position.kicks() {
            p.player.position
        } else if snapper.get(&p.hs) == Some(&i)
            && p.stars == 0
            && p.player.body.weight <= crate::athlete::LS_MAX_WEIGHT
        {
            // A 300-pound center who snaps on Fridays projects as a
            // lineman; the camps rank snappers with a snapper's build.
            Position::LS
        } else {
            continue;
        };
        let id = p.player.id as u64;
        if key_uniform(seed ^ 0xCA4D, id) >= 0.3 + 0.7 * p.bg.money {
            continue;
        }
        let grade = if spot == Position::LS {
            crate::positions::overall_for(Position::LS, &p.player.attributes)
        } else {
            specialist_grade(&p.player)
        };
        let s = spots.iter().position(|&x| x == spot).unwrap_or(0);
        lists[s].push((grade + 1.5 * key_normal(seed ^ 0xCA4E, id), k));
    }
    let scale = w.options.scale;
    let mut snappers: Vec<usize> = Vec::new();
    for (s, list) in lists.iter_mut().enumerate() {
        list.sort_by(|a, b| b.0.same_cmp(&a.0));
        for (rank, &(_, k)) in list.iter().enumerate() {
            let tiers = if spots[s] == Position::LS { &SNAP_TIERS } else { &CAMP_TIERS };
            let Some(&(stars, _)) = tiers.iter().find(|t| (rank as f64) < (t.1 * scale).round().max(1.0)) else {
                break;
            };
            let p = &mut w.people[pool[k].person];
            p.camp_stars = stars;
            if spots[s] == Position::LS {
                let from = p.player.position;
                crate::athlete::set_position(&mut p.player, Position::LS);
                let age = p.player.age;
                p.note(format!(
                    "At {age} the snapping camps ranked him a {stars}-star long snapper; colleges recruited him there, not at {from}."
                ));
                snappers.push(k);
            }
        }
    }
    // A new long snapper's film is his snap, aligned like everyone else's,
    // and the services take a new look at his upside.
    let grades: Vec<f64> = snappers.iter().map(|&k| w.people[pool[k].person].player.overall()).collect();
    if grades.len() >= 2 {
        let m = grades.iter().sum::<f64>() / grades.len() as f64;
        let sd = (grades.iter().map(|g| (g - m).same_powi(2)).sum::<f64>() / grades.len() as f64).sqrt().max(1.0);
        for (&k, &g) in snappers.iter().zip(&grades) {
            pool[k].film = film_scale.0 + film_scale.1 * (g - m) / sd;
        }
    }
    for &k in &snappers {
        let p = &mut w.people[pool[k].person];
        let rep = scout_player(&p.player, ScoutOptions { accuracy: 12.0, level: Level::HS }, &mut p.rng);
        pool[k].projection = rep.potential;
        p.cal.service_read = Some(rep.potential).into();
    }
}

/// The dated offer passes before a class's first commitment wave (part B
/// 34): after the sophomore season (January), at the summer camps, on
/// September 1 of the junior year (written offers), after the junior
/// season (January) and at junior days. Each pass returns how many offers
/// the prospect at national rank r holds by then: (most, rank scale).
/// Proposed, not confirmed, at full class size: by junior days the top
/// prospect holds about 24, the 100th about 21, the 1,000th about 8 and the
/// 3,000th about 1. Offers to sophomores grew in the 2000s; before 2005 the
/// first three passes carry a quarter of their offers, rising to all of
/// them by 2015.
pub(crate) const EARLY_OFFER_PASSES: [(f64, f64); 5] =
    [(6.0, 40.0), (10.0, 120.0), (15.0, 300.0), (20.0, 600.0), (24.0, 900.0)];

/// The offers of the week (thread "Make AI schools offer on real days"):
/// staffs offer a class from its sophomore January to its junior days on
/// any week, not on five days. The passes' counts stay what a prospect at
/// each rank holds by each day (`EARLY_OFFER_PASSES`); between two of them
/// the count climbs a little each week, so an offer lands in the week a
/// staff has seen enough, and the services look again only on the passes'
/// own days. Cain agreed 2026-11-15: each Monday and each pass's day.
pub(crate) fn early_offer_week(w: &mut World, d: Date) {
    let season = w.year;
    let junior_days = w.dates.junior_days.0;
    for class_of in [season + 1, season + 2, season + 3] {
        if let Some((most, scale_r, look)) = early_want(season, junior_days, class_of, d) {
            early_offers(w, d, class_of, most, scale_r, look);
        }
    }
}

/// What the class of `class_of` is offered by day `d` of football year
/// `season` (`early_offer_week`): the pass counts (most, rank scale) by
/// then, and whether it is one of the services' look days. None on a day
/// no offers go out to the class: before its sophomore January, from its
/// first wave on, and between Mondays.
pub(crate) fn early_want(season: i32, junior_days: Date, class_of: i32, d: Date) -> Option<(f64, f64, bool)> {
    if d >= first_wave(class_of) {
        return None;
    }
    let last = if class_of == season + 1 { junior_days.add(14) } else { Date::ymd(class_of - 1, 2, 15) };
    let anchors = [
        Date::ymd(class_of - 2, 1, 15),
        Date::ymd(class_of - 2, 6, 15),
        Date::ymd(class_of - 2, 9, 1),
        Date::ymd(class_of - 1, 1, 15),
        last,
    ];
    let look = anchors.contains(&d);
    if !(look || d.weekday() == crate::calendar::Weekday::Mon) || d < anchors[0] {
        return None;
    }
    // Sophomores were offered less before 2005 (the first three passes).
    let era = clamp((d.year() - 2000) as f64 / 15.0 + 0.25, 0.25, 1.0);
    let at = |k: usize| {
        let (most, scale_r) = EARLY_OFFER_PASSES[k];
        (most * if k <= 2 { era } else { 1.0 }, scale_r)
    };
    let k = anchors.iter().rposition(|&a| a <= d).unwrap_or(0);
    let (most, scale_r) = match anchors.get(k + 1) {
        Some(&next) => {
            let (m0, s0) = at(k);
            let (m1, s1) = at(k + 1);
            let f = anchors[k].days_to(d) as f64 / anchors[k].days_to(next).max(1) as f64;
            (m0 + f * (m1 - m0), s0 + f * (s1 - s0))
        }
        None => at(k),
    };
    Some((most, scale_r, look))
}

/// One week's offers to the class of `class_of` (part B 34): staffs read
/// the class on film and on what the services see in him, rank it, and
/// each prospect picks up offers up to his rank's count (`most`, falling
/// off by `scale_r`), from the programs that fit him: the best programs
/// offer the best prospects anywhere, others the ones within their reach
/// and footprint. The services look again only on `look` days; their read
/// made here is the one their later ratings drift from.
pub(crate) fn early_offers(w: &mut World, d: Date, class_of: i32, most: f64, scale_r: f64, look: bool) {
    let scale = w.options.scale;
    // Film first: only the top of the class gets a look.
    let played = hs_played(w);
    // Read on all cores, in person order (world speed lane).
    let mut class: Vec<(f64, usize)> = w
        .people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter(|(_, p)| p.stage == Stage::HighSchool && p.class_of == class_of && p.cal.signed.is_none())
        .map(|(i, p)| (film_raw(p, &played), i))
        .collect();
    if class.len() < 10 {
        return;
    }
    class.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    class.truncate(((class.len() as f64) * 0.06).ceil() as usize);
    let idx: Vec<usize> = {
        let mut v: Vec<usize> = class.iter().map(|c| c.1).collect();
        v.sort_unstable();
        v
    };
    // The services' look, on each prospect's own stream (all cores).
    let persons = super::pick_mut(&mut w.people, idx.iter().copied());
    let reads: Vec<(usize, f64)> = persons
        .into_par_iter()
        .zip(idx.par_iter())
        .map(|(p, &i)| {
            // Between their looks the services' last read stands.
            let read = match p.cal.service_read.get() {
                Some(prev) if !look => prev,
                prev => {
                    let rep = scout_player(&p.player, ScoutOptions { accuracy: 12.0, level: Level::HS }, &mut p.rng);
                    prev.map_or(rep.potential, |prev| prev + 0.5 * (rep.potential - prev))
                }
            };
            p.cal.service_read = Some(read).into();
            (i, 0.6 * film_raw(p, &played) + 0.4 * read)
        })
        .collect();
    let mut ranked = reads;
    ranked.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    // The four-year programs that offer early, best first.
    let mut progs: Vec<(f64, usize)> = w
        .programs
        .iter()
        .filter(|p| matches!(p.division, Division::FBS | Division::FCS) && p.plays(w.year))
        // Your own program offers only whom you offer (lane 10).
        .filter(|p| !fo::yours_program(w, p.id, fo::Duty::Board))
        .map(|p| (p.prestige + if p.division == Division::FBS { 1.0 } else { 0.0 }, p.id))
        .collect();
    progs.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let np = progs.len().max(1) as f64;
    let pct: Vec<(usize, f64)> = progs.iter().enumerate().map(|(k, &(_, j))| (j, 1.0 - k as f64 / np)).collect();
    let seed = w.options.seed as u64 ^ (d.0 as u64) << 18 ^ 0xE0FF;
    // Lane G9: a staff offers early where its people know the kid's coach.
    let gindex = super::ground::ai::index(w);
    // And stays off a man whose injuries or trouble it won't take on.
    let stances: Vec<super::recruit_risk::Stance> =
        (0..w.programs.len()).into_par_iter().map(|j| super::recruit_risk::stance(w, j)).collect();
    let mut posts: Vec<(usize, String, u32, String)> = Vec::new();
    for (r, &(i, _)) in ranked.iter().enumerate() {
        let want = (most * (-(r as f64) / (scale_r * scale)).same_exp()).floor() as usize;
        let have = w.people[i].cal.early_offers.len();
        if want <= have {
            continue;
        }
        let p = &w.people[i];
        // The level he projects to: the top prospect fits anyone.
        let target = clamp(1.0 - r as f64 / (2500.0 * scale), 0.1, 1.0);
        let id = p.player.id as u64;
        let record = super::recruit_risk::record(w, p);
        let stars = recruiting_stars(p);
        let wary = |j: usize| {
            record.as_ref().is_some_and(|r| {
                let touch = super::ground::ai::knows(w, &gindex, j, p.hs) >= 0.5;
                super::recruit_risk::out(super::recruit_risk::worry(stances[j], p.player.id, r, touch), stars)
            })
        };
        // The staffs that have had him at a camp (NR15).
        let camped = super::ground::channels::camped(w, p, d);
        let mut fits: Vec<(f64, usize)> = pct
            .iter()
            .filter(|(j, _)| {
                !p.cal.early_offers.iter().any(|o| o.0 == *j)
                    && can_admit(&w.programs[*j], p)
                    && !wary(*j)
                    && !super::deadlines::barred(w, p.player.id, *j, d)
            })
            .map(|&(j, pj)| {
                let prog = &w.programs[j];
                let close = closeness(home_miles(&w.high_schools, p, prog));
                let seen = if camped.binary_search(&(j as u16)).is_ok() { super::ground::channels::HEARD } else { 0.0 };
                let score = -6.0 * (pj - target - 0.05).max(0.0)
                    + 1.5 * super::ground::ai::knows(w, &gindex, j, p.hs).max(seen)
                    + 0.5 * close
                    + 0.4 * key_normal(seed ^ j as u64, id);
                (score, j)
            })
            .collect();
        fits.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        let first = have == 0;
        let new: Vec<usize> = fits.iter().take(want - have).map(|f| f.1).collect();
        let Some(&top) = new.first() else { continue };
        let (name, pos, age) = (p.name.clone(), p.player.position, p.row_age());
        // His grade on the day, by his state's school year.
        let state = w.high_schools.get(p.hs).map(|s| w.states[s.state].code.as_str());
        let grade = match class_of - crate::calendar::anchors::hs_seniors(d, state) {
            2.. => "sophomore",
            1 => "junior",
            _ => "senior",
        };
        w.kept.note_day(d, i);
        let p = &mut w.people[i];
        for &j in &new {
            p.cal.early_offers.push((j, d));
        }
        if first {
            let school = w.programs[top].real_name.clone();
            let word = super::ncaa::offer_word(&w.programs[top], w.year + 1);
            let first_offer = super::front_office::college::FIRST_OFFER;
            p.note(format!("At {age} {first_offer}, a {word} from {school}, as a {grade}."));
            if (r as f64) < 100.0 * scale {
                posts.push((
                    top,
                    format!("{school} offers {grade} {pos} {name}, his first college offer."),
                    p.player.id,
                    name.clone(),
                ));
            }
        }
    }
    for (j, text, id, name) in posts {
        let e = Event::new(d, CalLevel::Recruiting, Kind::Offer, Loudness::Small, text)
            .program(j)
            .person(id, &name)
            .school_link(j, &w.programs[j].real_name);
        w.calendar.post(e);
    }
}

/// A fired head coach's verbal commitments reconsider on the day he goes
/// (part B 33): many open their recruitment again before the early period,
/// the most wanted most often; a loyal kid, or one who lives close, holds
/// on more. Proposed, not confirmed: 45% of 5-stars, 35% of 4-stars, 25% of
/// 3-stars and 15% of the rest, eased by loyalty and closeness.
/// It returns the ids of the kids who reopened (talk direction item 19
/// reads them when the head coach left for another job).
pub(crate) fn decommit_after_firing(w: &mut World, prog: usize) -> Vec<u32> {
    let d = w.today;
    let seed = w.options.seed as u64 ^ (d.0 as u64) << 16 ^ 0xDEC0;
    let school = w.programs[prog].real_name.clone();
    // Who reopens, each by his own key, then applied in order.
    let reopens: Vec<(usize, u8)> = w
        .kept_commits(&[prog])
        .into_iter()
        .filter_map(|i| {
            let p = &w.people[i];
            if p.stage != Stage::HighSchool || p.cal.signed.is_some() {
                return None;
            }
            let stars = recruiting_stars(p);
            let base = match stars {
                5 => 0.45,
                4 => 0.35,
                3 => 0.25,
                _ => 0.15,
            };
            let pers = &p.player.personality;
            let loyal = clamp(1.0 - 0.04 * (pers.love_of_game - 10.0) - 0.03 * (pers.coachability - 10.0), 0.5, 1.4);
            let near = if lives_near(&w.high_schools, p, &w.programs[prog], 250.0) { 0.7 } else { 1.0 };
            (key_uniform(seed, p.player.id as u64) < base * loyal * near).then_some((i, stars))
        })
        .collect();
    let mut posts = Vec::new();
    let reopened: Vec<u32> = reopens.iter().map(|&(i, _)| w.people[i].player.id).collect();
    for (i, stars) in reopens {
        let p = &mut w.people[i];
        let (name, pos, age) = (p.name.clone(), p.player.position, p.row_age());
        p.cal.commit = None;
        // He waits to see who is hired and decides at a signing date.
        p.cal.commit_timing = Some(if key_uniform(seed ^ 1, p.player.id as u64) < 0.7 {
            CommitTiming::Early
        } else {
            CommitTiming::Late
        });
        p.note(format!("At {age} he reopened his recruitment when {school} fired its head coach."));
        w.log.decommits += 1;
        w.log.blue_broken += (stars >= 4) as u32;
        if stars >= 4 {
            posts.push((
                format!("{stars}-star {pos} {name} decommits from {school} after the coach's firing."),
                p.player.id,
                name.clone(),
            ));
        }
    }
    // Signees whose head coach is gone (Jan 1 start): from the early
    // signing period to national signing day the ones who ask are mostly
    // let out, as schools do since the NLI ended (proposed, not confirmed).
    if signees_waiting(w, d) {
        let asks: Vec<usize> = w
            .kept_signees(prog)
            .into_iter()
            .filter(|&i| {
                let p = &w.people[i];
                matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
                    && p.cal.signed.is_some_and(|s| s.program == prog && !s.walk_on)
                    && signee_asks(p, prog, d, seed)
            })
            .collect();
        for i in asks {
            if key_uniform(seed ^ 0x4E11, w.people[i].player.id as u64) >= 0.9 {
                continue;
            }
            let p = &w.people[i];
            let (name, pos, stars, id) = (p.name.clone(), p.player.position, recruiting_stars(p), p.player.id);
            release_signee(w, i, &school);
            w.log.signee_releases += 1;
            if stars >= 4 {
                posts.push((format!("{stars}-star {pos} signee {name} is let out of his signing with {school} after the coaching change."), id, name));
            }
        }
    }
    for (text, id, name) in posts {
        let e = Event::new(d, CalLevel::Recruiting, Kind::Commitment, Loudness::Small, text)
            .program(prog)
            .person(id, &name)
            .school_link(prog, &w.programs[prog].real_name);
        w.calendar.post(e);
    }
    reopened
}

/// Whether `d` falls between this cycle's early signing period and its
/// national signing day: December signees are signed and can still be let
/// out to sign elsewhere (none before the early period began in 2017).
pub(crate) fn signees_waiting(w: &World, d: Date) -> bool {
    w.dates.early_signing.is_some_and(|e| d >= e) && d < w.dates.signing_day
}

/// A signee's tie to the staff that signed him, 0-1 (Jan 1 start, proposed,
/// not confirmed): how long he was theirs and how often they had him on
/// campus, by his loyalty.
pub(crate) fn signee_tie(p: &Person, prog: usize, today: Date) -> f64 {
    let since = p
        .cal
        .signed
        .filter(|s| s.program == prog)
        .map(|s| s.committed.unwrap_or(s.date))
        .or(p.cal.commit.filter(|c| c.0 == prog).map(|c| c.1))
        .unwrap_or(today);
    let years = (since.days_to(today).max(0) as f64 / 365.0).min(3.0);
    let visits = p.cal.visits.iter().filter(|v| v.0 == prog).count().min(6) as f64;
    let loyal = p.player.personality.traits.get(crate::player::Trait::Loyalty);
    clamp((0.25 * years + 0.08 * visits) * (0.6 + 0.04 * loyal), 0.0, 1.0)
}

/// Whether a December signee asks out once his head coach is gone: about
/// one in six of a class, the best and the closest to the old staff most
/// (proposed, not confirmed).
pub(crate) fn signee_asks(p: &Person, prog: usize, today: Date, seed: u64) -> bool {
    let base = match recruiting_stars(p) {
        5 => 0.30,
        4 => 0.22,
        3 => 0.14,
        _ => 0.08,
    };
    key_uniform(seed ^ 0x5161, p.player.id as u64) < base * (0.5 + signee_tie(p, prog, today))
}

/// Lets a signee out of his signing: he is a recruit again and signs on
/// national signing day.
pub(crate) fn release_signee(w: &mut World, i: usize, school: &str) {
    let p = &mut w.people[i];
    p.cal.signed = None;
    p.cal.commit = None;
    p.cal.commit_timing = Some(CommitTiming::Late);
    let age = p.row_age();
    p.note(format!("At {age} he was let out of his signing with {school} after its head coach left."));
}

/// A school that drops football lets go of everyone who was only on the
/// way, the day it says so: its commitments open their recruitment again
/// and its signees are out of their signings (a school can't hold a man to
/// a team it won't have). How many were committed and signed.
pub(crate) fn release_class(w: &mut World, prog: usize) -> (u32, u32) {
    let d = w.today;
    let school = w.programs[prog].real_name.clone();
    let early = w.dates.early_signing.is_some_and(|e| d < e);
    // A day it put on an offer ends with it too (exploding offers).
    super::deadlines::school_ends(w, prog, d);
    let going: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.college != Some(prog)
                && (p.cal.signed.is_some_and(|s| s.program == prog) || p.cal.commit.is_some_and(|c| c.0 == prog))
        })
        .collect();
    let (mut committed, mut signed) = (0, 0);
    for i in going {
        let p = &mut w.people[i];
        let had = p.cal.signed.is_some_and(|s| s.program == prog);
        p.cal.signed = p.cal.signed.filter(|s| s.program != prog);
        p.cal.commit = None;
        p.cal.commit_timing = Some(if early { CommitTiming::Early } else { CommitTiming::Late });
        let (id, name, pos, age, stars) =
            (p.player.id, p.name.clone(), p.player.position, p.row_age(), recruiting_stars(p));
        if had {
            signed += 1;
            p.note(format!("At {age} he was let out of his signing with {school}, which drops football."));
        } else {
            committed += 1;
            w.log.decommits += 1;
            w.log.blue_broken += (stars >= 4) as u32;
            w.people[i].note(format!("At {age} he opened his recruitment again: {school} drops football."));
        }
        if stars >= 3 {
            let what = if had { "signee" } else { "commit" };
            let text =
                format!("{stars}-star {pos} {name}, a {school} {what}, is a recruit again: the school drops football.");
            let e = Event::new(d, CalLevel::Recruiting, Kind::Commitment, Loudness::Small, text)
                .program(prog)
                .person(id, &name)
                .school_link(prog, &school);
            w.calendar.post(e);
        }
    }
    (committed, signed)
}

/// The services' class rankings on a signing day (part B 32), scored as
/// every page scores a class (`class_rank`), the top three named.
pub(crate) fn class_rankings_news(w: &mut World, sign_year: i32, label: &str) {
    use super::class_rank;
    let men = class_rank::men(w, sign_year);
    let mut scores = class_rank::scored(&men);
    // Each program keeps its class score: an athletic director reads a
    // coach's direction from it (trial 4 topic 4).
    class_rank::keep(w, sign_year, &scores);
    // The services rank FBS classes; junior colleges and the lower
    // divisions have rankings of their own, which nobody headlines (trial 7
    // finding 13).
    scores.retain(|s| w.programs[s.1].division == Division::FBS);
    // Each class's signees, kept for the services' look back four years on
    // (lane DL10).
    let signees =
        |j: usize| -> Vec<(u32, u8)> { men[&j].iter().filter(|m| m.signed).map(|m| (m.id, m.stars)).collect() };
    let kept: Vec<(usize, Vec<(u32, u8)>)> = scores.iter().map(|s| (s.1, signees(s.1))).collect();
    super::scouting::grades::signing(w, sign_year, &kept);
    if scores.len() < 3 {
        return;
    }
    let names: Vec<String> = kept
        .iter()
        .take(3)
        .map(|(j, c)| {
            let at = |k: u8| c.iter().filter(|m| m.1 == k).count() as u32;
            format!(
                "{} ({}, {}, {})",
                w.programs[*j].real_name,
                count(c.len() as u32, "signee"),
                count(at(5), "five-star"),
                count(at(4), "four-star")
            )
        })
        .collect();
    let text =
        format!("{label}: the services' top recruiting classes are 1. {}, 2. {}, 3. {}.", names[0], names[1], names[2]);
    let d = w.today;
    let mut e = Event::new(d, CalLevel::Recruiting, Kind::Signing, Loudness::Big, text).program(scores[0].1);
    for &(_, j) in scores.iter().take(3) {
        e = e.school_link(j, &w.programs[j].real_name);
    }
    w.calendar.post(e);
}

/// Days a new commitment stands before he weighs another school against it:
/// he chose between them that week, and no staff has worked on him since.
/// Without it 1 in 10 of the kids who backed off had committed within the
/// week. Proposed, not confirmed.
const NEW_WORD: i32 = 7;

/// The day's commitment announcements (T5.2): the verbal commitments
/// decided at the last wave, each on the recruit's own day.
pub(crate) fn announce_commitments(w: &mut World, d: Date) {
    if w.announcements.is_empty() {
        return;
    }
    let (today, later): (Vec<_>, Vec<_>) = w.announcements.iter().copied().partition(|a| a.0 <= d);
    w.announcements = later;
    for (_, i, id, j, walk_on) in today {
        if !still_to_come(w, i, id, j, d) {
            continue;
        }
        commit_now(w, i, j, d, walk_on);
    }
}

/// Whether recruit `i` (his id, since the list outlives the class) still
/// announces for program `j` on day `d`. A commitment given in the last week
/// came after this choice (your offer won him first); an older one is the
/// one he is leaving.
fn still_to_come(w: &World, i: usize, id: u32, j: usize, d: Date) -> bool {
    w.people.get(i).is_some_and(|p| {
        let settled = p.cal.commit.is_some_and(|c| c.0 == j || c.1.days_to(d) < NEW_WORD);
        p.player.id == id && p.stage == Stage::HighSchool && !settled && p.cal.signed.is_none()
    })
}

/// The scholarship commitments that come tonight, as the morning knows them:
/// (his place in `people`, the school). None on a signing day, when letters
/// go in before the evening.
pub(crate) fn tonight(w: &World, d: Date) -> Vec<(usize, usize)> {
    if super::scouting::film::there::signing_today(w) {
        return Vec::new();
    }
    let due = w.announcements.iter().filter(|a| a.0 <= d && !a.4);
    due.filter(|a| still_to_come(w, a.1, a.2, a.3, d)).map(|a| (a.1, a.3)).collect()
}

/// A recruit gives his verbal commitment to program `j` on day `d`: his
/// wave's (T5.2), or the day your offer cleared what he needed (the
/// satisfaction bar), when he may be leaving another commitment.
pub(crate) fn commit_now(w: &mut World, i: usize, j: usize, d: Date, walk_on: bool) {
    let month = d.month() as usize - 1;
    let p = &w.people[i];
    let was = p.cal.commit.map(|c| c.0);
    let prog_name = w.program_name(j).to_string();
    let flipped = p.cal.commit.filter(|c| c.0 != j).map(|c| (w.program_name(c.0).to_string(), drawn_by(w, i, c.0, j)));
    // His senior season: once his state's season has started, the yearly
    // step has aged him, and the note gives that season's age, the age on
    // its row (as the all-state notes do).
    let state = w.hs_season.as_ref().and_then(|h| h.states.get(w.high_schools[p.hs].state));
    let (started, over) = (state.is_some_and(|s| s.developed), state.is_some_and(|s| s.done));
    // Read as he chose, before his commitment's hold is on him (bug 118).
    let why = w.logging().then(|| super::wlog::why::choice(w, i, j, "commit", walk_on));
    // The days on his offers end with his word (exploding offers).
    super::deadlines::committed(w, i, j, d);
    // Why it wasn't you, for your desk, before his word changes.
    fo::signing_day::chose(w, i, j);
    w.kept.note_day(d, i);
    w.kept.note_commit(i, j);
    let p = &mut w.people[i];
    p.cal.commit = Some((j, d, walk_on));
    // A flip is counted as a flip, as signing day counts one, not as a
    // second commitment.
    if flipped.is_some() {
        w.log.flips += 1;
        // A blue chip's flip breaks his verbal (minor bug 270).
        w.log.blue_broken += (recruiting_stars(p) >= 4) as u32;
    } else {
        w.log.commits += 1;
        w.log.commits_by_month[month] += 1;
        w.log.blue_verbal += ((2..=10).contains(&month) && recruiting_stars(p) >= 4) as u32;
    }
    let age = p.player.age - started as u32;
    let stars = p.stars;
    let name = p.name.clone();
    let when = match () {
        _ if over => "after his senior season",
        _ if started || d.month() >= 9 => "during his senior season",
        _ => "before his senior season",
    };
    p.note(match &flipped {
        Some((old, why)) => format!("Flipped his commitment from {old} to {prog_name} at {age}, {when}: {why}."),
        None => format!("Committed to {prog_name} at {age}, {when}."),
    });
    super::ten::headhunter::committed(w, i, j, was);
    // His commitment lifts the program's brand exposure for a year (GR44),
    // and his following makes news as well as his stars (GR43).
    super::following::committed(w, i, j, d);
    let hype = super::following::commit_news(w, i);
    if stars >= 4 || hype.is_some() {
        let pos = w.people[i].player.position;
        let who = super::following::news_name(w, i);
        let mut text = match &flipped {
            Some((old, _)) => format!("{stars}-star {pos} {who} flips from {old} to {prog_name}."),
            None => format!("{stars}-star {pos} {who} commits to {prog_name}."),
        };
        if hype.is_some() {
            text.push_str(&format!(" He has {}.", super::following::followers_words(w.people[i].followers)));
        }
        let loud = if stars == 5 { Loudness::Medium } else { Loudness::Small }.max(hype.unwrap_or(Loudness::Small));
        let id = w.people[i].player.id;
        let e = Event::new(d, CalLevel::Recruiting, Kind::Commitment, loud, text)
            .program(j)
            .person(id, &name)
            .school_link(j, &prog_name);
        w.calendar.post(e);
    }
    if let Some(why) = why {
        w.log_why(why);
    }
}

/// Whether a recruit of class `class_of` may take an official visit on day
/// `d` of football year `season` (T5, NCAA rules): only the class signing
/// next, from the first day of classes of his senior year (September 1
/// here) in every era, and from 2018 (`junior_officials`) also in the
/// junior spring, April 1 to the end of June (the dead period from late
/// June closes it in practice). Nobody else takes one.
pub(crate) fn official_visit_allowed(season: i32, d: Date, class_of: i32, junior_officials: bool) -> bool {
    if class_of != season + 1 {
        return false;
    }
    if d >= Date::ymd(season, 9, 1) {
        return true;
    }
    junior_officials && d >= Date::ymd(season, 4, 1) && d <= Date::ymd(season, 6, 30)
}

/// What a recruiting day is (`recruiting_day`), for each recruit's plan.
struct VisitDay<'a> {
    d: Date,
    season: i32,
    sign_year: i32,
    junior_officials: bool,
    fall: bool,
    official_day: bool,
    /// The official weekends left in the juniors' spring window on each
    /// division's calendar, today's included (0 outside it).
    junior_weekends: [u32; DIVISION_COUNT],
    game_day: bool,
    drop_day: bool,
    /// The class today's junior day is for, and the divisions holding one.
    junior_day: Option<(i32, [bool; DIVISION_COUNT])>,
    home_day: bool,
    fall_officials: bool,
    /// Each program's recruiting period today, by its own calendar.
    periods: &'a [Period],
    seed: u64,
    vj: Option<usize>,
    planned: Option<&'a (usize, std::collections::HashSet<u32>)>,
    home_today: &'a std::collections::HashSet<usize>,
    home_tomorrow: &'a std::collections::HashSet<usize>,
}

/// A recruit's day of visits (`plan_visits`): the offers whose official
/// visit he would take, then his other visits.
type VisitPlan = (Vec<usize>, Vec<(usize, super::Visit)>);

/// One recruit's visits today (`recruiting_day`): the offers whose official
/// visit he would take, in order, before the school cap is counted (none
/// unless his roll and his own cap say he takes one), and his other visits
/// in the order they go in. None when he has no day.
fn plan_visits(w: &World, i: usize, c: &VisitDay) -> Option<VisitPlan> {
    use super::Visit;
    let VisitDay {
        d,
        season,
        sign_year,
        junior_officials,
        fall,
        official_day,
        junior_weekends,
        game_day,
        drop_day,
        junior_day,
        home_day,
        fall_officials,
        periods,
        seed,
        vj,
        planned,
        home_today,
        home_tomorrow,
    } = *c;
    let p = &w.people[i];
    if p.stage != Stage::HighSchool
        || p.cal.signed.is_some()
        || (p.cal.offers.is_empty() && p.cal.early_offers.is_empty())
        || p.class_of > sign_year + 1
    {
        return None;
    }
    if let Some((_, holds)) = junior_day.filter(|x| x.0 == p.class_of) {
        let id = p.player.id as u64;
        let pick = p.cal.early_offers.iter().map(|o| o.0).find(|&j| {
            Some(j) != vj
                && holds[w.programs[j].division as usize]
                && lives_near(&w.high_schools, p, &w.programs[j], 500.0)
                && !p.cal.visits.iter().any(|v| v.0 == j)
                && key_uniform(seed ^ 4 ^ j as u64, id) < 0.3
        });
        return pick.map(|j| (Vec::new(), vec![(j, Visit::Unofficial)]));
    }
    // The class signing next: seniors from September, juniors before.
    let senior = p.class_of == sign_year && fall;
    let id = p.player.id as u64;
    let mut official: Vec<usize> = Vec::new();
    let mut new: Vec<(usize, Visit)> = Vec::new();
    if official_day && official_visit_allowed(season, d, p.class_of, junior_officials) {
        // The official you set and he accepted holds one of his five.
        // Counted by school: sandbox mode's contact rules can give your
        // program more than one, and they hold a single place.
        let vs = &p.cal.visits;
        let taken = (0..vs.len())
            .filter(|&k| {
                vs[k].2 == Visit::Official && !vs[..k].iter().any(|u| u.0 == vs[k].0 && u.2 == Visit::Official)
            })
            .count()
            + usize::from(planned.is_some_and(|(pj, ids)| {
                ids.contains(&p.player.id) && !vs.iter().any(|u| u.0 == *pj && u.2 == Visit::Official)
            }));
        let yours_set = |j: usize| planned.is_some_and(|(pj, ids)| *pj == j && ids.contains(&p.player.id));
        // Every school that offered him, the early offers too: his list
        // keeps eight, and the early offerers past them were the schools
        // most often leading his race (thread "Get blue chips committing on
        // time").
        let mut offered: Vec<usize> =
            p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).collect();
        offered.sort_unstable();
        offered.dedup();
        offered.retain(|&j| Some(j) != vj);
        // How likely he takes one this weekend (thread "Get blue chips
        // committing on time"). Still open, he means to see as many of the
        // schools that offered him as his five allow, and spreads the ones
        // left over the official weekends still to come: the junior window
        // to its end, the fall to his decision day. A committed recruit
        // takes one on 12% of weekends, as every recruit did before.
        let chance = if p.cal.commit.is_some() {
            OFFICIAL_COMMITTED
        } else {
            let left = OFFICIAL_VISITS.min(offered.len()).saturating_sub(taken);
            let weekends = if d < Date::ymd(season, 9, 1) {
                offered.iter().map(|&j| junior_weekends[w.programs[j].division as usize]).max().unwrap_or(0)
            } else {
                // (One who answers in the spring has seen them by signing day.)
                let last = crate::calendar::anchors::signing_day(season);
                super::scouting::services::decision_day(w, i).map_or(1, |e| (d.days_to(e.min(last)) / 7).max(1) as u32)
            };
            // A day on one of his offers leaves him less time, and he gets
            // the others in before it (exploding offers).
            let weekends = super::deadlines::earliest(w, p.player.id)
                .map_or(weekends, |by| weekends.min((d.days_to(by) / 7 + 1).max(1) as u32));
            left as f64 / weekends.max(1) as f64
        };
        if official_cap(d).is_none_or(|cap| taken < cap) && key_uniform(seed ^ 1, id) < chance {
            official = offered
                .iter()
                .copied()
                .filter(|&j| {
                    !yours_set(j)
                        && periods[j].official_visits()
                        && !p.cal.visits.iter().any(|v| v.0 == j && v.2 == Visit::Official)
                        && (!fall_officials || home_tomorrow.contains(&j))
                })
                .collect();
            // He spends an official on the schools he likes best (thread
            // "Get blue chips committing on time": they went to his offers
            // in the order they came, so the top two of his race had almost
            // never hosted him).
            if official.len() > 1 {
                let appeal = appeals(w, i, &official, None);
                let mut by: Vec<(usize, f64)> = official.into_iter().zip(appeal).collect();
                by.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
                official = by.into_iter().map(|x| x.0).collect();
            }
        }
    }
    if game_day {
        for &j in p.cal.offers.iter().filter(|&&j| home_today.contains(&j) && Some(j) != vj) {
            if !periods[j].unofficial_visits() {
                continue;
            }
            if lives_near(&w.high_schools, p, &w.programs[j], 250.0) && key_uniform(seed ^ 2 ^ j as u64, id) < 0.25 {
                new.push((j, Visit::Unofficial));
                break;
            }
        }
    }
    if drop_day && senior {
        for &j in p.cal.offers.iter().filter(|&&j| Some(j) != vj && periods[j].off_campus()) {
            let committed = p.cal.commit.is_some_and(|c| c.0 == j);
            let near = lives_near(&w.high_schools, p, &w.programs[j], 250.0);
            if (near || committed) && key_uniform(seed ^ 3 ^ j as u64, id) < if committed { 0.4 } else { 0.2 } {
                new.push((j, Visit::DropIn));
            }
        }
    }
    if home_day && p.class_of == sign_year {
        for &j in p.cal.offers.iter().filter(|&&j| Some(j) != vj && periods[j] == Period::Contact) {
            if p.cal.visits.iter().any(|v| v.0 == j && v.2 == Visit::Home) {
                continue;
            }
            let committed = p.cal.commit.is_some_and(|c| c.0 == j);
            let near = lives_near(&w.high_schools, p, &w.programs[j], 400.0);
            let chance = if committed {
                0.08
            } else if near && p.stars >= 3 {
                0.015
            } else {
                0.0
            };
            if chance > 0.0 && key_uniform(seed ^ 5 ^ (j as u64) << 8, id) < chance {
                new.push((j, Visit::Home));
            }
        }
    }
    (!official.is_empty() || !new.is_empty()).then_some((official, new))
}

/// The day's recruiting actions (T5.3, T5.4), each only where the school's
/// own recruiting calendar allows it (`World::period`): official visits on Fridays outside dead periods, for the
/// class signing next once it may take them (`official_visit_allowed`); in
/// the fall they go to a program at home that weekend, the way fall
/// officials are built around home games. Game-day unofficial visits to
/// nearby programs that offered, and staff drop-ins at high school games in
/// the fall's evaluation weeks (contact ones too), most of all for their own commitments. Proposed, not
/// confirmed: a weekend official visit chance of 12% for a recruit with
/// offers left to see, 25% for a nearby home game, 20% a week for a drop-in
/// (40% for a commitment). Head coaches' home visits in the winter contact
/// periods (lane 14): 8% a day for a commitment, 1.5% for a near three-star
/// or better holding an offer, also proposed, not confirmed.
pub(crate) fn recruiting_day(w: &mut World, d: Date) {
    use super::Visit;
    use super::folk::reach::SitDown;
    use crate::calendar::Weekday;
    // Every staff's calls to the recruits it offered (talk facts L6).
    super::folk::reach::ai_calls(w, d);
    let wd = d.weekday();
    // Nothing happens on a school day or a Sunday outside the winter's home
    // visits.
    let winter = matches!(d.month(), 11 | 12 | 1) && wd != Weekday::Sun;
    if !winter && !matches!(wd, Weekday::Fri | Weekday::Sat) {
        return;
    }
    let y = &w.dates;
    // Each program's period today (final college pass, piece 3).
    let periods: Vec<Period> = (0..w.programs.len()).map(|j| w.period(j, d)).collect();
    let open = |f: fn(Period) -> bool| periods.iter().any(|&p| f(p));
    let fall = (9..=11).contains(&d.month());
    let official_day = wd == Weekday::Fri && open(Period::official_visits);
    // August's first home games open a campus too.
    let game_day = wd == Weekday::Sat && (fall || d.month() == 8) && open(Period::unofficial_visits);
    let drop_day = wd == Weekday::Fri && fall && open(Period::off_campus);
    // Junior days (part B 34): Saturdays from January to March, juniors
    // visit the schools that offered them early. January's come before the
    // football year turns, so its juniors are the class after the one
    // signing next.
    let holds = Division::ALL.map(|div| crate::calendar::junior_day(div, d));
    let junior_day = holds.contains(&true).then(|| (d.year() + 1, holds));
    // Head coaches sit in seniors' living rooms in the winter contact
    // periods (lane 14, D7): their commits and the near prospects they
    // offered, one visit a school.
    let home_day = winter && periods.contains(&Period::Contact);
    if !(official_day || game_day || drop_day || junior_day.is_some() || home_day) {
        return;
    }
    let season = y.season;
    let sign_year = season + 1;
    let junior_officials = w.changes.rules(season).junior_officials;
    // Programs at home on a day.
    let home_on = |day: Date| -> std::collections::HashSet<usize> {
        w.college
            .as_ref()
            .map_or_else(Default::default, |c| c.games.iter().filter(|g| g.date == day).map(|g| g.home).collect())
    };
    let home_today = if game_day { home_on(d) } else { Default::default() };
    // A fall official visit is the weekend of a home game: Friday night in,
    // Saturday's game, home on Sunday.
    let fall_officials = official_day && fall;
    let home_tomorrow = if fall_officials { home_on(d.add(1)) } else { Default::default() };
    let seed = w.options.seed as u64 ^ (d.0 as u64) << 20 ^ 0x5649;
    // The juniors' spring window's official weekends left, today's included.
    let junior_weekends = if official_day && junior_officials && d < Date::ymd(season, 9, 1) {
        let end = Date::ymd(season, 6, 30);
        let left = |div: Division| {
            (0..)
                .map(|k| d.add(7 * k))
                .take_while(|&f| f <= end)
                .filter(|&f| crate::calendar::recruiting_period(div, f).official_visits())
                .count() as u32
        };
        Division::ALL.map(left)
    } else {
        [0; DIVISION_COUNT]
    };
    // Your program's visits are the ones you set (lane 10): nobody comes on his own.
    let vj = fo::college::visits_program(w);
    let planned = fo::college::planned_officials(w);
    // The FBS school limit on official visitors, where one applied (B2).
    let school_cap = if official_day { school_official_cap(d) } else { None };
    let mut hosted = school_cap.map(|(_, start)| officials_hosted(w, start));
    let capped: Vec<bool> = if school_cap.is_some() {
        w.programs.iter().map(|p| p.division == Division::FBS).collect()
    } else {
        Vec::new()
    };
    let mut posts = Vec::new();
    let mut homes = Vec::new();
    let mut sits = Vec::new();
    let (mut off, mut unoff, mut drops) = (0u32, 0u32, 0u32);
    // Your staff's visits (the morning report): the officials it hosted and
    // the homes it made, as (recruit, visit).
    let mine_prog = fo::program(w);
    // An NCAA case's cut on official visitors (infractions lane IF5): what
    // each program may still host, yours too (lane IF6: the visits you set
    // are refused past it, `college::visit_rule`).
    let mut case_left = if official_day { super::infractions::case::visits_left(w, d) } else { Vec::new() };
    let mut told: Vec<(usize, Visit)> = Vec::new();
    let mut dinners: Vec<usize> = Vec::new();
    // Each recruit's day planned on all cores (world speed lane): his own
    // visits and keyed rolls only. The official visit's school cap counts
    // the visitors taken before him, so his pick among the offers that pass
    // everything else is made here, in person order, as the visits go in.
    let day = VisitDay {
        d,
        season,
        sign_year,
        junior_officials,
        fall,
        official_day,
        junior_weekends,
        game_day,
        drop_day,
        junior_day,
        home_day,
        fall_officials,
        periods: &periods,
        seed,
        vj,
        planned: planned.as_ref(),
        home_today: &home_today,
        home_tomorrow: &home_tomorrow,
    };
    let world: &World = w;
    // Every school's paid line read once for the whole pass (`PaidScope`).
    let paid = PaidScope::open(world);
    let plans: Vec<(usize, VisitPlan)> = (0..w.people.len())
        .into_par_iter()
        .with_min_len(4096)
        .filter_map(|i| plan_visits(world, i, &day).map(|plan| (i, plan)))
        .collect();
    drop(paid);
    for (i, (official, rest)) in plans {
        let mut new: Vec<(usize, Visit)> = Vec::new();
        if let Some(&j) = official.iter().find(|&&j| {
            !school_cap.is_some_and(|(cap, _)| capped[j] && hosted.as_ref().is_some_and(|h| h[j] >= cap))
                && case_left.get(j).copied().flatten().is_none_or(|x| x > 0)
        }) {
            new.push((j, Visit::Official));
        }
        new.extend(rest);
        if new.is_empty() {
            continue;
        }
        let p = &w.people[i];
        let stars = p.stars;
        let name = p.name.clone();
        w.kept.note_day(d, i);
        let p = &mut w.people[i];
        for (j, v) in new {
            p.cal.visits.push((j, d, v));
            match v {
                Visit::Official => {
                    off += 1;
                    sits.push((i, j, SitDown::Official));
                    if Some(j) == mine_prog {
                        dinners.push(i);
                    }
                    // A visit you set yourself is yours, not the staff's.
                    if Some(j) == mine_prog && !planned.as_ref().is_some_and(|x| x.1.contains(&p.player.id)) {
                        told.push((i, v));
                    }
                    if let Some(h) = hosted.as_mut() {
                        h[j] += 1;
                    }
                    if let Some(Some(x)) = case_left.get_mut(j) {
                        *x = x.saturating_sub(1);
                    }
                    if stars >= 4 {
                        posts.push((
                            j,
                            format!("{stars}-star {name} takes an official visit to {}.", w.programs[j].real_name),
                            p.player.id,
                            name.clone(),
                        ));
                    }
                }
                Visit::Home => {
                    homes.push((i, j, SitDown::Home));
                    drops += 1;
                    if Some(j) == mine_prog {
                        told.push((i, v));
                    }
                }
                Visit::Unofficial => unoff += 1,
                Visit::DropIn => drops += 1,
            }
        }
    }
    w.log.official_visits += off;
    w.log.unofficial_visits += unoff;
    // Dinner at your house for the families who came (coach life CL6).
    if let Some(j) = mine_prog {
        super::folk::program_family::dinners(w, d, j, &dinners);
    }
    w.log.drop_ins += drops;
    if let Some(j) = mine_prog {
        for (i, v) in told {
            let name = w.people[i].name.clone();
            let (what, door) = match v {
                Visit::Home => (
                    format!("Sent your staff to {name}'s home"),
                    fo::report::Door::to("visits_desk", "Set the visits yourself, or take them back"),
                ),
                _ => (
                    format!("Brought {name} in for an official visit"),
                    fo::report::Door::to("visits_desk", "Set the visits yourself, or take them back"),
                ),
            };
            let why = fo::report::visit_why(w, i, j);
            fo::report::program(w, j, fo::Duty::Visits, Some(i), what, why, door);
        }
    }
    // The head coach's sit-downs: the living rooms, then the end of each
    // official visit (talk facts L6).
    let mut talks = homes;
    talks.extend(sits);
    super::folk::reach::sit_downs(w, &talks, d);
    for (j, text, id, name) in posts {
        w.calendar.post(
            Event::new(d, CalLevel::Recruiting, Kind::Visit, Loudness::Small, text)
                .program(j)
                .rule("NCAA: official visits")
                .person(id, &name)
                .school_link(j, &w.programs[j].real_name),
        );
    }
}

/// The recruiting stages of a class (T5): summer commitments before senior
/// seasons, the early signing period in December (from the class of 2018)
/// or, before it, January enrollees signing aid agreements, and February
/// signing day. Each stage runs the same matching on the recruits still
/// unsigned; only the recruits whose own timing (T5.2) has come decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum SignStage {
    /// A commitment wave before the senior season ends (T5.2): 0 to 3.
    Summer(u8),
    Early,
    JanuaryEnrollees,
    Final,
    /// A late signing day after February's (lane B): each Wednesday until
    /// summer enrollment, the recruits still looking sign where a place has
    /// opened; `true` on enrollment day itself, the last, when whoever is
    /// still unsigned goes to prep school, a junior college or stops.
    Late(bool),
}

/// The late signing days after February's signing day (lane B, the Jan 1
/// start): the class still signing, its last day (summer enrollment) and
/// the film read signing day made, so a late recruit is read as he was
/// then, against his whole class.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct LateSigning {
    pub(crate) sign_year: i32,
    /// February's signing day, and summer enrollment, the last late day.
    pub(crate) from: Date,
    pub(crate) last: Date,
    pos: Vec<(f64, f64)>,
    all: (f64, f64),
}

/// Whether a recruit nobody signed in February keeps looking for a place
/// until summer enrollment (lane B): a senior, prep school or junior
/// college player some staff had on its board or offered. Everyone else
/// stops at signing day, as before, so the late pool stays the size of the
/// real late market (proposed, not confirmed).
fn keeps_looking(on_board: bool, offered: bool) -> bool {
    on_board || offered
}

/// When a recruit makes up his mind (T5.2), from his personality and family:
/// a kid who decides for himself and loves the game commits early; a family
/// that enjoys the attention, or a handler shopping him, waits; an older
/// brother at a school pulls a commitment early. A 4-star with offers in
/// hand commits sooner than most (part D 11: about 60-70% of a real top 300
/// is committed before the senior season); a 5-star can afford to wait, and
/// a lower recruit's offers come later. Proposed, not confirmed, for a
/// 4-star: 8% commit after junior days, 14% after the spring evaluation
/// period, 30% after June's camps and visits (52% before the senior season,
/// with those waiting on an offer pushed later), 10% at the end of August,
/// 8% in the fall, 12% at the early period, 8% wait for February.
fn commit_timing(p: &Person, seed: u64, juco: bool) -> CommitTiming {
    let id = p.player.id as u64;
    if juco {
        return if key_uniform(seed ^ 0x7132, id) < 0.6 { CommitTiming::Early } else { CommitTiming::Late };
    }
    let f = &p.family;
    let z = 0.8 * key_normal(seed ^ 0x7131, id) + if f.decider == Decider::Himself { 0.25 } else { 0.0 }
        - if f.parent_style == super::background::ParentStyle::SocialMedia { 0.3 } else { 0.0 }
        - if f.decider == Decider::Handler { 0.3 } else { 0.0 }
        + 0.03 * (p.player.personality.love_of_game - 10.0)
        + if f.older_brother_at.is_some() { 0.15 } else { 0.0 }
        + match recruiting_stars(p) {
            4 => 0.15,
            5 | 3 => 0.0,
            _ => -0.2,
        };
    if z > 1.34 {
        CommitTiming::Summer(0)
    } else if z > 0.81 {
        CommitTiming::Summer(1)
    } else if z > -0.11 {
        CommitTiming::Summer(2)
    } else if z > -0.35 {
        CommitTiming::Summer(3)
    } else if z > -0.57 {
        CommitTiming::Summer(4)
    } else if z > -1.1 {
        CommitTiming::Early
    } else {
        CommitTiming::Late
    }
}

/// The day a summer committer means to give his word (T5.2; thread "Make
/// AI schools offer on real days"): a day of his own in his window, from
/// the day after its wave to the next (40 days after junior days, 45 in
/// May, to late August after June, 58 in the fall, 30 in November; July 4
/// a favorite after June's official visits). He commits that day to the
/// school he holds then, or the first week after it that he holds one.
/// Cain agreed 2026-11-15. None for an early or February signer.
pub(crate) fn commit_day(world_seed: u32, p: &Person) -> Option<Date> {
    let Some(CommitTiming::Summer(wave)) = p.cal.commit_timing else { return None };
    let k = wave.min(4) as usize;
    let seed = world_seed as u64 ^ (p.class_of as u64) << 20;
    let id = p.player.id as u64;
    let season = p.class_of - 1;
    let (m, d) = super::clock::COMMIT_WAVES[k];
    if k == 2 && key_uniform(seed ^ 0xA77, id) < 0.08 {
        return Some(Date::ymd(season, 7, 4));
    }
    let span = [40.0, 45.0, 68.0, 58.0, 30.0][k];
    Some(Date::ymd(season, m, d).add(1 + (key_uniform(seed ^ 0xA78, id) * span) as i32))
}

/// The day he means to give a school at `to` his word by himself: his own
/// day ([`commit_day`]), or at a small college his day on its calendar
/// (`small_college::own_day`). None when he waits for a signing day.
fn word_day(world_seed: u32, p: &Person, to: Division) -> Option<Date> {
    if super::small_college::late(to) {
        super::small_college::own_day(world_seed, p, to)
    } else {
        commit_day(world_seed, p)
    }
}

/// A recruit has made up his mind for `to` and means to give it his word:
/// he announces on his own day when that is still to come (`own`; July 4 is
/// a favorite after June's official visits), else within the week: his day
/// has passed, or the offer he wanted came (proposed, not confirmed).
fn means_to_commit(w: &mut World, seed: u64, i: usize, to: usize, walk_on: bool, own: bool) {
    let (p, today) = (&w.people[i], w.today);
    let id = p.player.id;
    let soon = today.add(1 + (key_uniform(seed ^ 0xA79 ^ (today.0 as u64) << 8, id as u64) * 6.0) as i32);
    let day = word_day(w.options.seed, p, w.programs[to].division).filter(|&d| own && d > today).unwrap_or(soon);
    w.announcements.push((day, i, id, to, walk_on));
}

/// With no other offer in hand, how far the one he holds leads his race:
/// the lead your own offer counts with nobody else after him
/// (`front_office::college::HS_ALONE`).
pub(crate) const AI_ALONE: f64 = 0.06;

/// How a recruit's plan to wait raises the bar a school must clear before
/// his own day (thread "Make AI schools offer on real days"): his bar
/// times 1 + the weeks until his decision day / `WAIT_WEEKS`, so four
/// weeks out he needs twice his bar and in his junior March (about 20
/// weeks before a June day) six times it; on his day, his bar alone.
/// Cain agreed 2026-11-15: 4 (on seed 2031 at a quarter of the class, 2
/// gives about a quarter of the summer's verbals before his day, 4 about
/// 40%, 8 about half).
pub(crate) const WAIT_WEEKS: f64 = 4.0;

/// Whether a recruit has taken his official visit to the school leading
/// his race (thread "Get blue chips committing on time"). What he waits
/// for is that visit, not a date: once it is behind him he weighs the race
/// on his bar alone (`WAIT_WEEKS` stops counting), as real recruits so
/// often commit on or just after the official visit to the school they
/// pick. Juniors' spring and June officials (from 2018,
/// `junior_officials`) bring these commitments into the summer before the
/// senior season, as real blue chips' have moved to June and July; before
/// 2018 the officials came in the senior fall, and so did they.
pub(crate) fn visited_leader(p: &Person, race: &[(usize, f64)]) -> bool {
    race.first().is_some_and(|f| p.cal.visits.iter().any(|v| v.0 == f.0 && v.2 == super::Visit::Official))
}

/// Why a recruit ready to sign in December waits for February instead
/// (part D 14; real FBS classes sign about 85-90% in December since 2018):
/// his school changed head coaches this cycle and he wants to meet the new
/// staff, his grades or test score are still short of the line, or a
/// 5-star's family saves the choice for a signing-day show. Proposed, not
/// confirmed: half of those with a new coach, 60% of borderline students,
/// 40% of those 5-stars, and 3% of everyone else.
fn waits_for_february(
    p: &Person,
    prog: Option<&Program>,
    gpa: f64,
    seed: u64,
    year: i32,
) -> Option<fo::signing_day::Wait> {
    use fo::signing_day::Wait;
    let id = p.player.id as u64;
    let u = key_uniform(seed ^ 0xFEB, id);
    let new_coach = prog.is_some_and(|prog| prog.hc_changed == year);
    // Division I's line: 2.3 from the class of 2016, 2.0 before.
    let line = if year + 1 >= 2016 && prog.is_some_and(|prog| matches!(prog.division, Division::FBS | Division::FCS)) {
        2.3
    } else {
        2.0
    };
    let borderline = eligibility_gpa(gpa, p.cal.test_score, year + 1) < line + 0.1;
    let show = recruiting_stars(p) == 5
        && (p.family.parent_style == super::background::ParentStyle::SocialMedia
            || p.family.decider == Decider::Handler);
    let (chance, why) = if new_coach {
        (0.5, Wait::NewCoach)
    } else if borderline {
        (0.6, Wait::Grades)
    } else if show {
        (0.4, Wait::Show)
    } else {
        (0.03, Wait::Time)
    };
    (u < chance).then_some(why)
}

/// The share of signees who enroll in January (proposed, not confirmed):
/// a few in the 1990s, about 15% of FBS signees by 2016, then 30-45% with
/// the early signing period; blue-chips and good students most often.
fn early_enrollee_chance(sign_year: i32, stars: u8, gpa: f64, division: Division) -> f64 {
    let era = match sign_year {
        ..=1999 => 0.03,
        2000..=2017 => 0.03 + 0.12 * (sign_year - 2000) as f64 / 17.0,
        _ => (0.30 + 0.025 * (sign_year - 2018) as f64).min(0.45),
    };
    let level = match division {
        Division::FBS => 1.0,
        Division::FCS => 0.4,
        _ => 0.0,
    };
    let stars = match stars {
        5 => 1.6,
        4 => 1.3,
        3 => 1.0,
        _ => 0.6,
    };
    let grades = if gpa >= 2.6 { 1.0 } else { 0.35 };
    clamp(era * level * stars * grades, 0.0, 0.9)
}

/// An offer as it stood with a recruit when it reached him.
#[derive(Clone, Copy, Debug)]
struct Stood {
    program: usize,
    /// Its money as he weighs it (none on a walk-on place).
    money: f64,
    /// How high he sat on its board, 0-1 (`utility_fit`'s `eval_rank`).
    standing: f64,
    walk_on: bool,
    /// His ties there: the relationship, the feel for the school (his and
    /// his family's, by their word) and his friends, without the hold of a
    /// commitment (his family's word).
    ties: f64,
    /// How much more the school is worth to his family than to him before
    /// anyone's wants ([`Side::more`]), which `ties` carries by their word.
    theirs: f64,
}

/// How far a school must beat the one he signs with, by his own wants, for
/// his signing to be his family's choice, in appeal points.
const STEERED_GAP: f64 = 0.06;

/// Recruit `i`'s offers as they stood when he signed, for whoever reads
/// them: each school's money, room, relationship and standing for him are
/// the same for everyone, and only the wants and the family's own feel and
/// past differ (`family_say`).
struct Offers<'a> {
    w: &'a World,
    view: &'a RosterView,
    i: usize,
    fits: &'a super::systems::PerSystem,
    home: Home,
    field: &'a TopTwo,
    year: i32,
    list: &'a [Stood],
    /// The room at his spot at a school as he weighs it (`spot_room::open`).
    room: &'a (dyn Fn(usize) -> f64 + Sync),
    /// Where he reads himself against the men there (`spot_room::me`).
    me: &'a (dyn Fn(usize) -> f64 + Sync),
}

impl Offers<'_> {
    /// How far `there` beats `here` in these eyes.
    fn edge(&self, there: &Stood, here: &Stood, v: View) -> f64 {
        let (w, year) = (self.w, self.year);
        let p = &w.people[self.i];
        let pos = p.player.position;
        let early = early_weight(recruiting_stars(p));
        let wants = super::family_say::wants(p, v);
        let lead = recruit_top_weight_by(p, &wants, year);
        // The family's part of the ties is in by its word: out of his own
        // read, in full in theirs.
        let by = match v {
            View::Both => 0.0,
            View::His => -(p.family.word as f64),
            View::Theirs => 1.0 - p.family.word as f64,
        };
        let worth = |x: &Stood, other: &Stood| -> f64 {
            let prog = &w.programs[x.program];
            let place = if !x.walk_on {
                0.0
            } else if other.walk_on {
                walk_on_cost(p, prog, year + 1)
            } else {
                walk_on_cost(p, prog, year + 1) + scholarship_given_up(pos, &w.programs[other.program])
            };
            utility_fit(
                self.fits,
                &w.high_schools,
                p,
                &wants,
                prog,
                year,
                x.money,
                x.standing,
                (self.room)(x.program),
                self.home,
            ) + x.ties
                + by * x.theirs
                + self.view.recruit_fit(x.program, self.i, pos, &wants, (self.me)(x.program), early)
                + top_money(lead, x.money, self.field.other(x.program).max(other.money))
                - place
        };
        worth(there, here) - worth(here, there)
    }

    /// The one these eyes put first.
    #[cfg(feature = "debug")]
    fn first(&self, v: View) -> Option<&Stood> {
        let mut best = self.list.first()?;
        for o in &self.list[1..] {
            if o.program != best.program && self.edge(o, best, v) > 0.0 {
                best = o;
            }
        }
        Some(best)
    }

    /// Whether his family signs him with program `signed` past a school he
    /// would have picked himself (room read lane RR3). A family that wants
    /// what he wants never steers him, and a school both would now put first
    /// (a room that moved while offers went out) is nobody's pressure.
    fn chosen_for_him(&self, signed: usize) -> bool {
        let Some(here) = self.list.iter().rev().find(|o| o.program == signed) else { return false };
        self.list
            .iter()
            .filter(|o| o.program != signed)
            .any(|o| self.edge(o, here, View::His) > STEERED_GAP && self.edge(o, here, View::Both) <= 0.0)
    }
}

/// How hard a committed recruit holds to his school (T5.1), in utility
/// points: loyal kids hold on; a head coach leaving since he committed
/// halves it.
fn stickiness(p: &Person, prog: &Program, year: i32, heard: f64) -> f64 {
    let pers = &p.player.personality;
    let loyal = clamp(0.6 + 0.04 * (pers.love_of_game - 10.0) + 0.03 * (pers.coachability - 10.0), 0.3, 1.0);
    let changed = prog.hc_changed == year;
    0.18 * loyal * if changed { 0.5 + HEARD_HOLD * heard } else { 1.0 }
}

/// The lead another school needs over a commitment's hold (`stickiness`)
/// before he breaks his word in the months he can't sign yet, in utility
/// points. Until 2026-12-23 a commitment weighed 10 points here, so nobody
/// ever changed his mind before December, while nearly one Power 4 commitment
/// in five is broken in a real cycle, two thirds of them before the signing
/// weeks (`data/real-world/decommits.json`). At 0.3 a world breaks 21%
/// (`commit_check`, seed 451). Proposed, not confirmed.
const WORD_BAR: f64 = 0.3;

/// What his word weighs with him: the bar (`WORD_BAR`) by who he is. Loyal
/// kids and kids who love the game more than the attention want a clear
/// case; ambition, ego and a handler shopping him ask for less; the rest is
/// his own draw, the same all year.
pub(crate) fn word_bar(world_seed: u32, p: &Person) -> f64 {
    let t = &p.player.personality.traits;
    let f = |x: u8| x as f64 - 10.0;
    let z = 0.06 * f(t.loyalty) + 0.03 * (p.player.personality.love_of_game - 10.0)
        - 0.04 * f(t.ego)
        - 0.04 * f(t.ambition)
        - if p.family.decider == Decider::Handler { 0.4 } else { 0.0 }
        + 0.25 * key_normal(world_seed as u64 ^ 0x30_4D, p.player.id as u64);
    WORD_BAR * z.clamp(-1.2, 1.2).same_exp()
}

/// Whether he has been on this school's campus or lives close enough to
/// know it: a school he flips to on the spot. One he hasn't seen he goes
/// and sees first, a free recruit again.
pub(crate) fn knows_campus(schools: &[super::high_school::HighSchool], p: &Person, prog: &Program) -> bool {
    use super::Visit;
    p.cal.visits.iter().any(|v| v.0 == prog.id && matches!(v.2, Visit::Official | Visit::Unofficial))
        || lives_near(schools, p, prog, 250.0)
}

/// What drew him from one school to the other, in a few words: the reason
/// that speaks loudest for the new one against the old (`reason_parts`).
fn drawn_by(w: &World, i: usize, from: usize, to: usize) -> &'static str {
    // Both schools' offers and reasons on one read (`PaidScope`).
    let _paid = PaidScope::open(w);
    let (a, b) = (reason_parts(w, i, from, None), reason_parts(w, i, to, None));
    let words = [
        "it's closer to home",
        "he sees the field sooner there",
        "the NIL money was better",
        "he trusts its coaches to develop him",
        "it wins more",
        "its academics fit him better",
        "it felt more like his place",
    ];
    let gain = |k: &usize| b[*k].0 - a[*k].0;
    let k = (0..words.len()).max_by(|x, y| gain(x).same_cmp(&gain(y)).then(y.cmp(x))).unwrap_or(6);
    words[k]
}

/// A recruit whose commitment ended in season decides again by the early
/// period.
fn decides_early(p: &mut Person) {
    if p.cal.commit_timing.is_none_or(|t| t > CommitTiming::Early) {
        p.cal.commit_timing = Some(CommitTiming::Early);
    }
}

/// How many recruits down its board a staff looks for one worth a
/// commitment's place at a full spot (`outgrown`; proposed, not confirmed).
const UPGRADE_LOOK: usize = 5;

/// He opens his recruitment again on his own (T5.1): another school has
/// passed the one he promised, and he hasn't seen it yet. The old school's
/// offer stands, and he decides like any open recruit, by the early period.
pub(crate) fn reopen(w: &mut World, i: usize, to: usize) {
    let d = w.today;
    let Some((from, ..)) = w.people[i].cal.commit else { return };
    let why = drawn_by(w, i, from, to);
    let (old, new) = (w.program_name(from).to_string(), w.program_name(to).to_string());
    w.kept.note_day(d, i);
    let p = &mut w.people[i];
    p.cal.commit = None;
    decides_early(p);
    let stars = recruiting_stars(p);
    let (id, name, pos, age) = (p.player.id, p.name.clone(), p.player.position, p.row_age());
    p.note(format!("At {age} he backed off his commitment to {old} to take a look at {new}: {why}."));
    w.log.decommits += 1;
    w.log.blue_broken += (stars >= 4) as u32;
    if stars >= 4 {
        let text = format!("{stars}-star {pos} {name} decommits from {old} and will visit {new}.");
        let e = Event::new(d, CalLevel::Recruiting, Kind::Commitment, Loudness::Small, text)
            .program(from)
            .person(id, &name)
            .school_link(from, &old)
            .school_link(to, &new);
        w.calendar.post(e);
    }
}

/// The chance a staff whose class has no place left for a commitment tells
/// him this week: any week until he could sign is as likely as another, so
/// one in the weeks left, and sooner by a loyal head coach, later by one
/// who isn't (proposed, not confirmed). What nobody told him by then he
/// hears on signing day (`Told::SigningDay`).
fn tells_him(w: &World, j: usize, p: &Person) -> bool {
    let sign = w.dates.early_signing.unwrap_or(w.dates.signing_day);
    let weeks = (w.today.days_to(sign) as f64 / 7.0).max(1.0);
    let loyal = w.programs[j].head_coach.map_or(0.0, |c| (w.coaches[c].personality.loyalty - 10.0) / 10.0);
    let chance = (1.0 + 0.5 * loyal.clamp(-1.0, 1.0)) / weeks;
    let seed = w.options.seed as u64 ^ ((w.today.0 as u64) << 24) ^ 0x7E11;
    key_uniform(seed, p.player.id as u64) < chance
}

/// How much of a commitment's hold a coaching change gives back when the
/// commit heard from the new staff in its first days (the takeover's calls;
/// talk facts lane L8): at 1 (the head coach called him himself) his hold
/// is 0.8 of a normal year's instead of half; at 0.5 (a staff call) 0.65.
/// Claude's sizes (proposed, not confirmed).
pub const HEARD_HOLD: f64 = 0.3;

/// Lane G9: your call to a wavering commit of yours holds him a little
/// longer (`ground::race::fight_hold`); only his commitment to you.
fn fought(w: &World, p: &Person, j: usize) -> f64 {
    if p.cal.commit.is_none_or(|c| c.0 != j) {
        return 0.0;
    }
    super::ground::race::fight_hold(w, p.player.id, j, w.today)
}

/// Whether your new staff called this commit to your program in its first
/// days (`Folk.commit_calls`, `Folk.commits_heard`): 1 you, 0.5 your staff.
fn heard(w: &World, p: &Person, j: usize) -> f64 {
    match w.folk.commit_calls {
        Some((q, ..)) if q == j => {
            w.folk.commits_heard.iter().find(|x| x.0 == p.player.id).map_or(0.0, |x| if x.1 { 1.0 } else { 0.5 })
        }
        _ => 0.0,
    }
}

/// A signing stage for the class that signs after `season` (T5). Its
/// counters (commitments, flips, decommits, signees) go to that season's
/// calendar log even when February signing day falls after the Super Bowl,
/// in the next football year, so each log holds one signing day. Its news
/// (commitments, flips, signings) is filed under that season too, while it
/// still shows on the day it happened.
pub(crate) fn signing_stage(w: &mut World, stage: SignStage, season: i32) {
    let past = if w.log.year == season { None } else { w.log_history.iter().rposition(|l| l.year == season) };
    if let Some(k) = past {
        std::mem::swap(&mut w.log, &mut w.log_history[k]);
        w.calendar.filing = Some(season);
    }
    run_signing_stage(w, stage, season);
    if let Some(k) = past {
        std::mem::swap(&mut w.log, &mut w.log_history[k]);
        w.calendar.filing = None;
    }
}

/// A late signing day (lane B): each Wednesday after February's signing
/// day until summer enrollment, and enrollment day itself, the recruits
/// still looking sign where a place has opened, by February's matching.
/// The counts go in this football year's log.
impl LateSigning {
    /// Whether a late recruit decides from this late day on (lane B): each
    /// takes his own week between signing day and summer enrollment, from
    /// one key, the way real spring decisions come as aid packages land
    /// (the Division III deposit day is May 1, junior college classes
    /// fill in summer). Spread evenly, proposed, not confirmed: on one
    /// day, seed 74's whole late class signed the first Wednesday.
    fn ready(&self, p: &Person, today: Date, seed: u64) -> bool {
        self.from.days_to(today) >= 7 * late_week(seed, p, self.from, self.last) - 6
    }
}

/// The week after February's signing day a recruit still looking decides
/// in: 1 to the last before summer enrollment, from one key.
fn late_week(seed: u64, p: &Person, from: Date, last: Date) -> i32 {
    let weeks = (from.days_to(last) / 7).max(1) as f64;
    1 + (key_uniform(seed ^ 0x1A7E_5EED, p.player.id as u64) * weeks) as i32
}

/// The late signing day a recruit still looking in the spring of
/// `sign_year` decides on: the Wednesday of his own week
/// (`LateSigning::ready`).
pub(crate) fn late_day(world_seed: u32, p: &Person, sign_year: i32) -> Date {
    use crate::calendar::anchors::{signing_day, summer_enrollment};
    let seed = world_seed as u64 ^ (sign_year as u64) << 20;
    let from = signing_day(sign_year - 1);
    from.add(7 * late_week(seed, p, from, summer_enrollment(sign_year)))
}

pub(crate) fn late_signing_day(w: &mut World) {
    let Some(l) = &w.late_signing else { return };
    let d = w.today;
    let (from, last, sign_year) = (l.from, l.last, l.sign_year);
    // Enrollment day closes the search, or the first day after it if a
    // world reaches it some other way.
    let closing = d >= last;
    if d <= from || (!closing && d.weekday() != crate::calendar::Weekday::Wed) {
        return;
    }
    run_signing_stage(w, SignStage::Late(closing), sign_year - 1);
    if closing {
        w.late_signing = None;
    }
}

/// Offers read one by one before the matching reads the rest of every
/// board at once on all cores (trial 8 finding 10): the busy stages make
/// about 2.5 million offers, deep down whole boards, the quiet ones about
/// 40,000, fewer than reading every board would cost.
const READ_ALL_AFTER: usize = 100_000;

/// How visible a recruit is to the services and the staffs (A12, A32): his
/// school's exposure, his coach's network, the camps his family can pay
/// for, his tape, his state's football traffic, a viral clip, a father who
/// played, all-state honors and his high school coach's calls. Returns the
/// visibility and whether a clip of his went viral.
fn recruit_visibility(w: &World, p: &Person, film: f64, all_mean_sd: (f64, f64), seed: u64, promo: f64) -> (f64, bool) {
    let juco_mover = p.stage == Stage::College;
    let hs = &w.high_schools[p.hs];
    let school_exposure = if juco_mover {
        0.7
    } else if p.stage == Stage::PrepSchool {
        0.6
    } else {
        hs.prestige
    };
    let network = if juco_mover {
        p.college.and_then(|c| w.programs[c].head_coach).map_or(0.5, |c| w.coaches[c].contacts / 20.0)
    } else {
        hs.coach.map_or(0.4, |c| w.coaches[c].contacts / 20.0)
    };
    // The camps and showcases he has tested at (S6d): none reads as the
    // old floor, two or more as full.
    let camps = 0.3 + 0.35 * super::times::tested_at(w, p.player.id).min(2) as f64;
    let tape = clamp((film - all_mean_sd.0) / (3.0 * all_mean_sd.1) + 0.3, 0.0, 1.0);
    let traffic = 0.1 * (w.states[p.home_state].culture + 0.6);
    let viral_odds = if p.family.parent_style == super::background::ParentStyle::SocialMedia { 0.06 } else { 0.02 };
    // A viral clip gets him a first look only: staffs still judge his film.
    let went_viral = !juco_mover
        && key_normal(seed ^ 11, p.player.id as u64) > 0.0
        && key_normal(seed ^ 13, p.player.id as u64).abs() < viral_odds * 2.5;
    let viral = if went_viral { 0.25 } else { 0.0 };
    let bloodline = match p.family.bloodline {
        super::background::Bloodline::NflPlayer => 0.15,
        super::background::Bloodline::CollegePlayer => 0.05,
        super::background::Bloodline::None => 0.0,
    };
    // A famous name puts him in front of every staff in the country (GR42):
    // up to 0.15 more for a Hall of Famer's son, half for a nephew
    // (proposed, not confirmed).
    let bloodline = bloodline
        + w.following.name_of(p.player.id).map_or(0.0, |n| 0.15 * n.fame as f64 * if n.nephew { 0.5 } else { 1.0 });
    // All-state honors (A32) put a name in front of every staff in the state.
    let honors = 0.04 * p.cal.all_state.min(2) as f64;
    let visibility = clamp(
        0.05 + 0.3 * school_exposure
            + 0.2 * network
            + 0.15 * camps
            + 0.25 * tape
            + traffic
            + viral
            + bloodline
            + honors
            + promo,
        0.0,
        1.0,
    );
    (visibility, went_viral)
}

/// The services rank an underclass (update 2, minor bug 12): from a kid's
/// sophomore year they put out stars for the classes behind the one
/// signing, at their winter, spring, summer and fall updates. They look
/// at the kids whose film stands out in the class and the ones the
/// colleges have already offered or the state has honored, read each the
/// way they read a senior (film and their projection, drifting halfway
/// toward each new look), and hand out the stars of a senior class scaled
/// by `reach`, the share of each of the 5, 4, 3 and 2 star places a class
/// this young fills. Each read runs on its own keyed stream, so the kids'
/// own streams are not touched.
pub(crate) fn rate_underclass(w: &mut World, class_of: i32, d: Date, reach: [f64; 4]) {
    let world_seed = w.options.seed as u64;
    let seed = world_seed ^ (class_of as u64) << 20;
    let mut pos_stats: [(f64, f64, f64); POSITION_COUNT] = [(0.0, 0.0, 0.0); POSITION_COUNT];
    let mut members: Vec<usize> = Vec::new();
    let played = hs_played(w);
    // The class's film read on all cores, then summed in person order, so
    // the sums are the same as one walk (world speed lane).
    let films: Vec<(usize, usize, f64)> = w
        .people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter(|(_, p)| p.stage == Stage::HighSchool && p.class_of == class_of && p.cal.signed.is_none())
        .map(|(i, p)| (i, p.player.position.index(), film_raw(p, &played)))
        .collect();
    for (i, k, f) in films {
        let s = &mut pos_stats[k];
        s.0 += 1.0;
        s.1 += f;
        s.2 += f * f;
        members.push(i);
    }
    if members.len() < 10 {
        return;
    }
    let pos_mean_sd: Vec<(f64, f64)> = pos_stats
        .iter()
        .map(|&(k, s, s2)| {
            if k < 2.0 {
                (45.0, 6.0)
            } else {
                let m = s / k;
                (m, ((s2 / k - m * m).max(1.0)).sqrt())
            }
        })
        .collect();
    let all_mean_sd = {
        let (k, s, s2) = pos_stats.iter().fold((0.0, 0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let m = s / k.max(1.0);
        (m, ((s2 / k.max(1.0) - m * m).max(1.0)).sqrt())
    };
    let film_of = |p: &Person| {
        let (m, sd) = pos_mean_sd[p.player.position.index()];
        all_mean_sd.0 + all_mean_sd.1 * (film_raw(p, &played) - m) / sd
    };
    // Who they look at: the top of the class on film, and every kid a
    // college offered, the state honored, the camps ranked or they rated
    // before.
    let mut by_film: Vec<(f64, usize)> =
        members.par_iter().with_min_len(256).map(|&i| (film_of(&w.people[i]), i)).collect();
    by_film.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let top = ((by_film.len() as f64) * 0.08).ceil() as usize;
    let mut looked: Vec<usize> = by_film.iter().take(top).map(|x| x.1).collect();
    for &(_, i) in by_film.iter().skip(top) {
        let p = &w.people[i];
        if p.stars > 0
            || p.camp_stars > 0
            || p.cal.all_state > 0
            || !p.cal.offers.is_empty()
            || !p.cal.early_offers.is_empty()
            || p.cal.commit.is_some()
        {
            looked.push(i);
        }
    }
    // S5: the class's fastest timed kids, whatever their film.
    let mut class_n = [0.0; POSITION_COUNT];
    for (n, s) in class_n.iter_mut().zip(&pos_stats) {
        *n = s.0;
    }
    let floors = super::times::speed_floors(w, &members, &class_n);
    looked.extend(floors.keys().copied());
    looked.sort_unstable();
    looked.dedup();
    let promos = super::scouting::hs::promos(w);
    let wr: &World = w;
    let scored: Vec<(usize, f64, f64)> = looked
        .par_iter()
        .map(|&i| {
            let p = &wr.people[i];
            let film = film_of(p);
            let promo = promos.get(&p.player.id).copied().unwrap_or(0.0);
            let (vis, _) = recruit_visibility(wr, p, film, all_mean_sd, seed, promo);
            let mut rng = Rng::new(p.player.id ^ (d.0 as u32).rotate_left(11) ^ 0x51A7_0000);
            let rep = scout_player(&p.player, ScoutOptions { accuracy: 12.0, level: Level::HS }, &mut rng);
            let seen = rep.potential + service_bias(p, world_seed);
            let read = match p.cal.service_read.get() {
                Some(prev) => prev + 0.5 * (seen - prev),
                None => seen,
            };
            let gift = crate::links::gift(&super::times::seen_links(p, &super::times::seen(wr, p)));
            let sheet = offer_sheet(&wr.programs, p, wr.year);
            (i, read, star_score(film, read, vis, gift, sheet, all_mean_sd.1))
        })
        .collect();
    for &i in &members {
        w.people[i].stars = 0;
        w.note_talent(i);
    }
    for &(i, read, _) in &scored {
        w.people[i].cal.service_read = Some(read).into();
    }
    let mut order: Vec<&(usize, f64, f64)> = scored.iter().collect();
    order.sort_by(|a, b| b.2.same_cmp(&a.2).then(a.0.cmp(&b.0)));
    let class = 250_000.0 * w.options.scale;
    let specialist: Vec<bool> = order.iter().map(|x| w.people[x.0].player.position.is_specialist()).collect();
    let quotas: Vec<(u8, usize)> = service_tiers(world_seed, class_of, class)
        .iter()
        .zip(reach)
        .map(|(&(stars, n), r)| (stars, (n as f64 * r).round() as usize))
        .collect();
    let floor: Vec<u8> = order.iter().map(|x| floors.get(&x.0).copied().unwrap_or(0)).collect();
    for (x, stars) in order.iter().zip(service_stars_floored(&specialist, &floor, &quotas)) {
        w.people[x.0].stars = stars;
        w.note_talent(x.0);
    }
    underclass_camps(w, &members, seed, reach[0]);
}

/// An underclass's kickers, punters and snappers (update 2, lane 7): the
/// general services leave them unrated, as in life, and the kicking camps
/// rank the ones they have seen against their own spot, on lists as short
/// as the services' (`short`, the share of a full class's tiers). The
/// signing stages' camps (`camp_rankings`) take over from the junior
/// spring. Claude's pick, proposed: the camps see the same kids the
/// signing stages' camps would (the family's money), on the same tiers.
fn underclass_camps(w: &mut World, members: &[usize], seed: u64, short: f64) {
    let spots = [Position::K, Position::P, Position::LS];
    let mut lists: [Vec<(f64, usize)>; 3] = Default::default();
    for &i in members {
        let p = &w.people[i];
        let Some(s) = spots.iter().position(|&x| x == p.player.position) else { continue };
        let id = p.player.id as u64;
        if key_uniform(seed ^ 0xCA4D, id) >= 0.3 + 0.7 * p.bg.money {
            continue;
        }
        let grade = if spots[s] == Position::LS {
            crate::positions::overall_for(Position::LS, &p.player.attributes)
        } else {
            specialist_grade(&p.player)
        };
        lists[s].push((grade + 1.5 * key_normal(seed ^ 0xCA4E, id), i));
    }
    for &i in members {
        let p = &mut w.people[i];
        if p.player.position.is_specialist() {
            p.stars = 0;
            p.camp_stars = 0;
            w.note_talent(i);
        }
    }
    let scale = w.options.scale * short;
    for (s, list) in lists.iter_mut().enumerate() {
        list.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        let tiers = if spots[s] == Position::LS { &SNAP_TIERS } else { &CAMP_TIERS };
        for (rank, &(_, i)) in list.iter().enumerate() {
            let Some(&(stars, _)) = tiers.iter().find(|t| (rank as f64) < (t.1 * scale).round().max(1.0)) else {
                break;
            };
            w.people[i].camp_stars = stars;
        }
    }
}

/// What a signing stage starts from: the read of the roster, the men your
/// staff told they aren't in the plans, each program's signees from earlier
/// periods (people indices) and its class plan.
struct StagePlans {
    read: RosterRead,
    sent: Sent,
    signed_by: Vec<Vec<usize>>,
    plans: Vec<ClassPlan>,
}

/// Every program's class plan for the class signing in `sign_year`, as a
/// signing stage takes it (sanity check J15): on the same read of the
/// roster as the board and your staff's commitments (`RosterRead::today`,
/// `class_outlook`), for your program and every AI one, so the places the
/// board shows the morning of a signing day are the places the day fills.
fn stage_plans(w: &World, sign_year: i32) -> StagePlans {
    let read = RosterRead::today(w, sign_year);
    let sent = Sent::read(w, sign_year, read, None);
    let mut signed_by: Vec<Vec<usize>> = vec![Vec::new(); w.programs.len()];
    // Found on all cores, then listed in person order (world speed lane).
    let signees: Vec<(usize, usize)> = w
        .people
        .par_iter()
        .enumerate()
        .with_min_len(4096)
        .filter_map(|(i, p)| signed_ahead(p).map(|s| (s.program, i)))
        .collect();
    for (j, i) in signees {
        signed_by[j].push(i);
    }
    let (seed, bars) = (w.options.seed as u64, w.draft_bars);
    let habits = super::transfer_habit::Habits::read(w, sign_year);
    let plans = w
        .programs
        .par_iter()
        .zip(signed_by.par_iter())
        .map(|(prog, signed)| class_plan(prog, &w.people, signed, sign_year, seed, bars, read, &sent, Some(&habits)))
        .collect();
    StagePlans { read, sent, signed_by, plans }
}

/// A stage's places and the board's on its morning, for every FBS program
/// (the J15 test): (day, program, the stage's [places, room, places at each
/// position], the board's). Kept only while a test turns it on.
#[cfg(test)]
type PlacesPair = (Date, usize, (usize, usize, [usize; POSITION_COUNT]), (usize, usize, [usize; POSITION_COUNT]));

#[cfg(test)]
thread_local! {
    static STAGE_PLACES: std::cell::RefCell<Option<Vec<PlacesPair>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn record_stage_places(w: &World, sign_year: i32, plans: &[ClassPlan]) {
    // The board shows the class signing next: a late day's class is past it.
    if !STAGE_PLACES.with(|v| v.borrow().is_some()) || next_class(w) != sign_year {
        return;
    }
    for (j, prog) in w.programs.iter().enumerate() {
        if prog.division != Division::FBS {
            continue;
        }
        let o = class_outlook(w, j);
        let pair = (w.today, j, (plans[j].slots, plans[j].room, plans[j].scholarship), (o.slots, o.room, o.need));
        STAGE_PLACES.with(|v| v.borrow_mut().as_mut().map(|v| v.push(pair)));
    }
}

fn run_signing_stage(w: &mut World, stage: SignStage, season: i32) {
    let norms = w.system_norms;
    let year = season;
    let sign_year = year + 1;
    let today = w.today;
    // The stage that rates the whole class and records its stars.
    let rating = matches!(stage, SignStage::Early | SignStage::JanuaryEnrollees);
    let summer = matches!(stage, SignStage::Summer(_));
    // A summer week on one of the services' own days, when they look at
    // the class again and rate it (the other weeks keep their last read).
    let services_day = summer && super::clock::COMMIT_WAVES.iter().any(|&(m, d)| Date::ymd(year, m, d) == today);
    // A late signing day (lane B) runs February's matching on the recruits
    // still looking; only its last day closes their search.
    let late_day = matches!(stage, SignStage::Late(_));
    let last_day = stage == SignStage::Late(true);
    let final_like = stage == SignStage::Final || late_day;
    let late_norms = if late_day { w.late_signing.clone() } else { None };
    if late_day && late_norms.is_none() {
        return;
    }
    let seed = w.options.seed as u64 ^ (sign_year as u64) << 20;
    // Your desk (lane 10): your board's offers, your visits and your NIL
    // promises. Your recruits decide on them by the same code as on any
    // AI staff's offer.
    // Your class over its places on a signing morning (J16): your
    // recruiting coordinator tells the men the needs list names, the last
    // of your commitments on your board, before the letters land.
    let mut told_here: Vec<u32> = if matches!(stage, SignStage::Early | SignStage::Final) {
        fo::class_places::tell_the_last(w, sign_year)
    } else {
        Vec::new()
    };
    let mine = fo::college::stage_board(w);
    let vj = fo::college::visits_program(w);
    let n = w.people.len();
    let mut pool: Vec<Recruit> = Vec::new();
    // Film aligned by position: each position's top looks the same.
    let mut pos_stats: [(f64, f64, f64); POSITION_COUNT] = [(0.0, 0.0, 0.0); POSITION_COUNT];
    let mut candidates: Vec<usize> = Vec::new();
    let played = hs_played(w);
    // Each person read on all cores (world speed lane), then added up in
    // person order, so the sums are the same as one walk.
    let world: &World = w;
    let looks: Vec<(usize, bool, Option<f64>)> = (0..n)
        .into_par_iter()
        .with_min_len(4096)
        .filter_map(|i| {
            let p = &world.people[i];
            let unsigned = p.cal.signed.is_none();
            // The late pool belongs to its own class's late days, never the
            // next class's waves (lane B); a late day still counts it in its
            // class for the fastest kids' floors.
            let in_class = p.stage == Stage::HighSchool && p.class_of <= sign_year && (late_day || !p.cal.late);
            let senior = in_class && unsigned;
            let prep = p.stage == Stage::PrepSchool && unsigned && stage == SignStage::Final;
            // A junior college player still in the portal decides there
            // (minor bug 337), not as a mover; one who came down from a
            // four-year school plays his fall there first.
            let juco = unsigned
                && p.cal.portal.is_none()
                && !matches!(stage, SignStage::Summer(_))
                && super::eligibility::juco_player(p, &world.programs)
                && p.college_seasons + p.cal.count_pending as u32 >= 1;
            let candidate = if late_day {
                // A late day weighs only the recruits still looking (lane B),
                // each from his own week on, or all spring when a small
                // college keeps a place for him until he answers.
                p.cal.late
                    && unsigned
                    && p.cal.portal.is_none()
                    && matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::College)
                    && (last_day
                        || late_norms.as_ref().is_some_and(|l| l.ready(p, today, seed))
                        || super::small_college::answers_in_spring(world, p))
            } else {
                senior || prep || juco
            };
            // Film is aligned against the whole class, signed or not.
            let film = in_class.then(|| film_raw(p, &played));
            (candidate || film.is_some()).then_some((i, candidate, film))
        })
        .collect();
    for (i, candidate, film) in looks {
        if candidate {
            candidates.push(i);
        }
        if let Some(f) = film {
            let s = &mut pos_stats[w.people[i].player.position.index()];
            s.0 += 1.0;
            s.1 += f;
            s.2 += f * f;
        }
    }
    if candidates.is_empty() {
        if last_day {
            w.late_signing = None;
        }
        return;
    }
    let mut pos_mean_sd: Vec<(f64, f64)> = pos_stats
        .iter()
        .map(|&(k, s, s2)| {
            if k < 2.0 {
                (45.0, 6.0)
            } else {
                let m = s / k;
                (m, ((s2 / k - m * m).max(1.0)).sqrt())
            }
        })
        .collect();
    let mut all_mean_sd = {
        let (k, s, s2) = pos_stats.iter().fold((0.0, 0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let m = s / k.max(1.0);
        (m, ((s2 / k.max(1.0) - m * m).max(1.0)).sqrt())
    };
    // A late day reads film against the whole class, as signing day did.
    if let Some(n) = &late_norms {
        pos_mean_sd = n.pos.clone();
        all_mean_sd = n.all;
    }
    if stage == SignStage::Final {
        w.late_signing = Some(LateSigning {
            sign_year,
            from: today,
            last: crate::calendar::YearDates::new(sign_year).summer_enrollment,
            pos: pos_mean_sd.clone(),
            all: all_mean_sd,
        });
    }
    // Your calls to colleges as a high school coach (section 7, topic 16).
    // SK13: a head coach seen at his games puts a name on the map.
    let seen_trips = super::scouting::own::seen_lift(w);
    let promos = super::scouting::hs::promos(w);
    let wr: &World = w;
    let recruits: Vec<Recruit> = candidates
        .par_iter()
        .map(|&i| {
            // (Visibility and film read only; the person's own stream isn't touched here.)
            let p = &wr.people[i];
            let raw = film_raw(p, &played);
            let (m, sd) = pos_mean_sd[p.player.position.index()];
            let film = all_mean_sd.0 + all_mean_sd.1 * (raw - m) / sd;
            let juco_mover = p.stage == Stage::College;
            let promo =
                promos.get(&p.player.id).copied().unwrap_or(0.0) + seen_trips.get(&p.player.id).copied().unwrap_or(0.0);
            let (visibility, went_viral) = recruit_visibility(wr, p, film, all_mean_sd, seed, promo);
            let gift = crate::links::gift(&super::times::seen_links(p, &super::times::seen(wr, p)));
            // What his tape holds (SK1, SK2, SK5): every staff and service
            // sees the same film, so they lean the same way. A kid seen at
            // the big camps and showcases has been seen against good
            // players; one seen only on his own reels reads high.
            let foot = super::scouting::footage::footage(w, i);
            let vs_good = p.camp_stars > 0 || p.stars >= 4 || juco_mover;
            // (His film is already his season's play, so his form isn't
            // counted twice.)
            let lean = super::scouting::footage::scout_tilt(&foot, 10.0, vs_good, false) - 0.3 * foot.luck;
            let reel = if foot.reels && !juco_mover { 2.5 * (1.0 - p.visibility.clamp(0.0, 1.0)) } else { 0.0 };
            let film = film + lean + reel;
            let wide = super::scouting::footage::film_factor(&foot);
            Recruit {
                person: i,
                film,
                projection: 0.0,
                visibility,
                gpa: p.bg.gpa,
                juco_mover,
                viral: went_viral,
                gift,
                wide,
                svc: lean + reel,
            }
        })
        .collect();
    pool.extend(recruits);
    // Older brothers already playing college football, from the same high school (topic 5).
    let mut alumni_of: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    let in_college: Vec<(usize, usize)> = w
        .people
        .par_iter()
        .with_min_len(4096)
        .filter_map(|p| if p.stage == Stage::College { p.college.map(|c| (p.hs, c)) } else { None })
        .collect();
    for (hs, c) in in_college {
        alumni_of.entry(hs).or_default().push(c);
    }
    for r in pool.iter() {
        if r.juco_mover || !rating {
            continue;
        }
        let p = &mut w.people[r.person];
        if let Some(list) = alumni_of.get(&p.hs)
            && p.family.older_brother_at.is_none()
            && p.rng.chance(0.04)
        {
            let c = list[p.rng.int(0, list.len() as i32 - 1) as usize];
            p.family.older_brother_at = Some(c);
        }
    }
    let dbg_t = std::time::Instant::now();
    // Services' upside guess: one shared projection. Their opinion of a kid
    // drifts: each new look moves it halfway toward what they now see,
    // instead of starting over (part B 6). A junior college mover is a new
    // evaluation. Each read uses the recruit's own random stream, so it runs
    // on all cores.
    let world_seed = w.options.seed as u64;
    let persons = super::pick_mut(&mut w.people, pool.iter().map(|r| r.person));
    persons.into_par_iter().zip(pool.par_iter_mut()).for_each(|(p, r)| {
        // After signing day the services have stopped looking (lane B):
        // a late recruit keeps their last read. Between their summer days
        // they keep it too.
        if (late_day || (summer && !services_day))
            && let Some(prev) = p.cal.service_read.get()
        {
            r.projection = prev;
            if !late_day {
                p.visibility = r.visibility;
                p.bg.exposure_network = r.visibility;
            }
            return;
        }
        let rep = scout_player(&p.player, ScoutOptions { accuracy: 12.0, level: Level::HS }, &mut p.rng);
        // What the services misread about a kid stays misread look after
        // look (A12): their errors are shared and lasting, not fresh noise
        // that averages away.
        let seen = rep.potential + service_bias(p, world_seed) + r.svc;
        r.projection = match p.cal.service_read.get() {
            Some(prev) if !r.juco_mover => prev + 0.5 * (seen - prev),
            _ => seen,
        };
        p.cal.service_read = Some(r.projection).into();
        p.visibility = r.visibility;
        p.bg.exposure_network = r.visibility;
        if r.viral && rating {
            let age = p.row_age();
            p.note(format!("At {age} a highlight clip went viral and got him a first look from recruiters."));
        }
    });

    // --- Star ratings: the services only rank kids they have seen -------------------------
    let seniors: Vec<usize> = (0..pool.len()).filter(|&k| !pool[k].juco_mover).collect();
    // S5: the class's fastest timed kids are owed stars (and S7's desperate
    // schools gamble on them).
    let floors = {
        let mut class_n = [0.0; POSITION_COUNT];
        for (n, s) in class_n.iter_mut().zip(&pos_stats) {
            *n = s.0;
        }
        let kids: Vec<usize> = seniors.iter().map(|&k| pool[k].person).collect();
        super::times::speed_floors(w, &kids, &class_n)
    };
    let class = 250_000.0 * w.options.scale;
    // The services rate the class at each summer wave and again in the
    // senior season. Each rating replaces the last, so a kid holds only the
    // stars of the latest one (February adds no new stars).
    let rate_now = services_day || rating;
    if rate_now {
        let mut by_star: Vec<usize> = seniors.clone();
        // The services rank mostly from film and their projection; they
        // see a kid's measurables only once he has tested at their camps,
        // so they fall behind on a physical freak (D3). They also read his
        // offer list (minor bug 17).
        let sheets: Vec<f64> =
            pool.par_iter().with_min_len(256).map(|r| offer_sheet(&w.programs, &w.people[r.person], year)).collect();
        let score: Vec<f64> = pool
            .iter()
            .zip(&sheets)
            .map(|(r, &sheet)| star_score(r.film, r.projection, r.visibility, r.gift, sheet, all_mean_sd.1))
            .collect();
        by_star.sort_by(|&a, &b| score[b].same_cmp(&score[a]));
        let specialist: Vec<bool> =
            by_star.iter().map(|&k| w.people[pool[k].person].player.position.is_specialist()).collect();
        let quotas: Vec<(u8, usize)> = service_tiers(w.options.seed as u64, sign_year, class).to_vec();
        let floor: Vec<u8> = by_star.iter().map(|&k| floors.get(&pool[k].person).copied().unwrap_or(0)).collect();
        for (&k, stars) in by_star.iter().zip(service_stars_floored(&specialist, &floor, &quotas)) {
            w.people[pool[k].person].stars = stars;
            w.note_talent(pool[k].person);
        }
        #[cfg(feature = "debug")]
        if crate::debug::stars_wanted() {
            let plain = service_stars(&specialist, &quotas);
            let rows = by_star
                .iter()
                .enumerate()
                .filter(|&(r, _)| r < 20_000 || floor[r] > 0)
                .map(|(r, &k)| {
                    let x = &pool[k];
                    crate::debug::StarRow {
                        id: w.people[x.person].player.id,
                        rank: r as u32,
                        score: score[k],
                        sheet: OFFER_READ * all_mean_sd.1 * sheets[k],
                        film: x.film,
                        projection: x.projection,
                        visibility: x.visibility,
                        floor: floor[r],
                        stars: w.people[x.person].stars,
                        plain: plain[r],
                    }
                })
                .collect();
            crate::debug::capture_stars(sign_year, today.0, &quotas, rows);
        }
        // Kickers, punters and long snappers get their own stars from the
        // camps (fix list 1.5); the camps find the snappers once a class,
        // at its first rating.
        camp_rankings(w, &mut pool, &seniors, seed, all_mean_sd, stage == SignStage::Summer(0));
        // The services' rankings as printed (update 2, minor bugs 12-15).
        super::scouting::services::record(w, sign_year, today);
    }
    // When each recruit makes up his mind (T5.2).
    let persons = super::pick_mut(&mut w.people, pool.iter().map(|r| r.person));
    persons.into_par_iter().zip(pool.par_iter()).for_each(|(p, r)| {
        if p.cal.commit_timing.is_none() {
            p.cal.commit_timing = Some(commit_timing(p, seed, r.juco_mover));
        }
    });

    // Senior year: a student short of an NCAA line gets pushed over it by
    // summer school and retaken courses (note 6). His own school does what
    // it can in the fall, once. The staffs that want him work at it every
    // term to signing day, as they did in his junior year ([`work_ahead`]), the
    // harder the more of them there are, so a man half the country has
    // offered rarely misses, as real five-stars rarely do (3 of 740
    // signees, 2009-24), while a boy with two offers often does.
    let summer_term = services_day && matches!(stage, SignStage::Summer(2 | 3));
    if rating || summer_term || stage == SignStage::Final {
        // A boy whose summer school you saw has its grades on his record.
        let seen = if summer_term { super::classes::summers::seen(w) } else { Vec::new() };
        for &k in &seniors {
            let i = pool[k].person;
            let p = &w.people[i];
            let stars = recruiting_stars(p);
            let gpa = p.bg.gpa;
            if stars < 3 || gpa >= 2.3 || seen.binary_search(&p.player.id).is_ok() {
                continue;
            }
            let wanted = PURSUED_WORK * pursued(&w.programs, p);
            let own = if rating {
                clamp(
                    0.3 + 0.03 * (p.player.personality.work_ethic - 10.0)
                        + if stars >= 4 { 0.15 } else { 0.0 }
                        + 0.15 * p.bg.school_resources,
                    0.05,
                    0.85,
                )
            } else {
                0.0
            };
            let line = line_to_sign(p.cal.test_score, sign_year);
            let p = &mut w.people[i];
            let Some(up) = term_of_work(gpa, line, 1.0 - (1.0 - own) * (1.0 - wanted), &mut p.rng) else { continue };
            p.bg.gpa = up;
            pool[k].gpa = up;
            let age = p.row_age();
            let what = if summer_term { "summer school" } else { "retaken courses" };
            p.note(format!("At {age}, {what} lifted his core GPA from {gpa:.2} to {up:.2}."));
        }
    }

    // The staffs that offered the class behind already read its transcripts:
    // from his first offer they work at a boy's core courses with him, in the
    // summer before his junior year and over its first term. Most of his 16
    // courses are done by his senior year, so a sophomore half the country
    // had offered waited too long: he came to his last year two or three
    // terms short of the line.
    if (services_day && stage == SignStage::Summer(3)) || stage == SignStage::Final {
        work_ahead(w, sign_year + 1);
    }

    if w.recording && rating {
        // The general services' ranking; the specialists' camp stars are their own scale.
        let mut counts = [0u32; 6];
        for &k in &seniors {
            let p = &w.people[pool[k].person];
            if !p.player.position.is_specialist() {
                counts[p.stars as usize] += 1;
            }
        }
        w.signing_classes.push((sign_year, counts));
    }
    // Rogue boosters pick the recruits they will pay (11.6).
    if rating {
        super::ncaa::before_matching(w, &seniors.iter().map(|&k| pool[k].person).collect::<Vec<_>>());
        // Lane G9: what the people who trust you say about a rival's money.
        super::ground::race::rumors(w);
    }
    // Committed and signed blue-chips pull their high school teammates (T5.3).
    let mut friends: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    // Found on all cores, then listed in person order (world speed lane).
    let pulls: Vec<(usize, usize)> = w
        .people
        .par_iter()
        .with_min_len(4096)
        .filter_map(|p| {
            if p.stars >= 4 && p.stage == Stage::HighSchool && p.class_of == sign_year {
                p.cal.signed.map(|s| s.program).or(p.cal.commit.map(|c| c.0)).map(|j| (p.hs, j))
            } else {
                None
            }
        })
        .collect();
    for (hs, j) in pulls {
        friends.entry(hs).or_default().push(j);
    }
    let junior_officials = w.changes.rules(year).junior_officials;

    let dbg_lap = |what: &str| {
        if std::env::var("AFM_DEBUG").is_ok() {
            eprintln!("    {what}: {:.2}s", dbg_t.elapsed().as_secs_f64());
        }
    };
    dbg_lap("pool and stars");
    // --- Who each program sees and wants -----------------------------------------------
    // Only kids with real college film or upside get looked at.
    let mut interest: Vec<usize> = (0..pool.len()).collect();
    interest.sort_by(|&a, &b| {
        let ka = pool[a].film.max(pool[a].projection - 6.0);
        let kb = pool[b].film.max(pool[b].projection - 6.0);
        kb.same_cmp(&ka)
    });
    interest.truncate(((class * 0.25) as usize).max(50).min(pool.len()));
    // A recruit with a verbal commitment stays in view of his school.
    let mut looked_at = vec![false; pool.len()];
    for &k in &interest {
        looked_at[k] = true;
    }
    // Every rated recruit stays in view of the staffs in his own state (fix list 2.4).
    interest.extend((0..pool.len()).filter(|&k| {
        let p = &w.people[pool[k].person];
        !looked_at[k] && (p.cal.commit.is_some() || recruiting_stars(p) >= 2)
    }));
    // A compact copy of what staffs look at, so the scan stays in cache.
    struct Cand {
        k: usize,
        state: usize,
        hs: usize,
        stars: u8,
        vis: f64,
        gpa: f64,
        /// The GPA the NCAA reads, with the test score in the test years.
        elig_gpa: f64,
        /// A strict school's special admit: grades trending up, good character
        /// reads, a stable home or a mentor, no off-field trouble (note 6).
        grows_out: bool,
        film: f64,
        proj: f64,
        gift: f64,
        /// How far film narrows him (SK1).
        wide: f64,
        /// His listed height and weight (SK17's minimums read these).
        listed: (f64, f64),
        id: u64,
        pos: Position,
        juco_mover: bool,
        /// The program he holds a verbal commitment to.
        committed: Option<usize>,
        /// Someone has offered him (public news, lane G9).
        offered: bool,
        /// He has applied to the service academies (`academy_applicant`).
        applicant: bool,
        /// His fit to each system (S6).
        fit: super::systems::PerSystem,
        /// His S5 speed floor: 3 for the fastest 1 in 100 timed at his
        /// position (`times::SPEED_FLOOR`), else 0.
        fast: u8,
        /// His injuries and trouble on record (`recruit_risk`).
        record: Option<super::recruit_risk::Record>,
        /// The schools with an offer out to him, in touch with his people.
        offers: Vec<usize>,
        /// The schools whose date he let pass: his place there went to
        /// somebody else (`deadlines::shut`).
        shut: Vec<usize>,
        /// The programs whose people know him (national recruiting NR15,
        /// `ground::channels`), sorted.
        heard: Vec<u16>,
        /// His numbers top a posted combine sheet.
        posted: bool,
        /// The film he has sent, and the Ground area he sends it from.
        written: super::scouting::reach::Written,
        area: usize,
    }
    let word = super::ground::channels::Heard::read(w, today);
    let shares = super::scouting::reach::Shares::read(w);
    // His film's place in his class, from the top.
    let mut place = vec![1.0f64; pool.len()];
    {
        let mut by_film: Vec<usize> = (0..pool.len()).collect();
        by_film.sort_by(|&a, &b| pool[b].film.same_cmp(&pool[a].film).then(a.cmp(&b)));
        for (n, k) in by_film.into_iter().enumerate() {
            place[k] = (n as f64 / class).min(1.0);
        }
    }
    let cands: Vec<Cand> = interest
        .par_iter()
        .map(|&k| {
            let r = &pool[k];
            let p = &w.people[r.person];
            Cand {
                k,
                state: p.home_state,
                hs: p.hs,
                stars: recruiting_stars(p),
                vis: r.visibility,
                gpa: r.gpa,
                elig_gpa: eligibility_gpa(r.gpa, p.cal.test_score, sign_year),
                grows_out: {
                    let pers = &p.player.personality;
                    let read = |k: u64| 1.5 * key_normal(seed ^ k, p.player.id as u64);
                    let trouble = p.player.history.iter().any(|h| {
                        h.events.has(crate::player::DevelopmentEvent::Suspended)
                            || h.events.has(crate::player::DevelopmentEvent::Dismissed)
                    });
                    p.gpa_trend > 0.02
                        && pers.work_ethic + read(31) >= 11.0
                        && pers.coachability + read(37) >= 10.0
                        && (p.bg.home_stability >= 0.5 || p.bg.mentor)
                        && !trouble
                },
                film: r.film,
                proj: r.projection,
                gift: r.gift,
                wide: if r.wide > 0.0 { r.wide } else { 1.0 },
                listed: super::scouting::file::listed(&p.player),
                id: p.player.id as u64,
                pos: p.player.position,
                juco_mover: r.juco_mover,
                committed: p.cal.commit.map(|x| x.0),
                offered: !p.cal.early_offers.is_empty() || !p.cal.offers.is_empty() || p.cal.commit.is_some(),
                applicant: academy_applicant(p),
                fit: super::systems::fits(&p.player, p.player.position, &w.system_norms),
                fast: floors.get(&r.person).copied().unwrap_or(0),
                record: super::recruit_risk::record(w, p),
                offers: p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).collect(),
                shut: super::deadlines::shut(w, p.player.id, today),
                heard: word.of(w, r.person),
                posted: word.posted(r.person),
                written: super::scouting::reach::written(p, place[k], year, today),
                area: w.high_schools.get(p.hs).map_or(0, |h| h.ground_area as usize),
            }
        })
        .collect();
    // What decides whether a staff has heard of him at all, side by side in
    // memory: every staff goes through every recruit, and one in 150 comes
    // onto its board, so reading each of them off his whole card was most of
    // the boards' time.
    struct Glance {
        id: u64,
        gpa: f64,
        vis: f64,
        committed: u32,
        hs: u32,
        dream: f32,
        area: u16,
        state: u8,
        stars: u8,
        juco_mover: bool,
        applicant: bool,
        public: bool,
        posted: bool,
        burns: bool,
        shut: bool,
        /// His part of `heard_by`, all of them side by side too.
        heard: (u32, u32),
    }
    const NO_ONE: u32 = u32::MAX;
    let mut heard_by: Vec<u16> = Vec::new();
    let glances: Vec<Glance> = cands
        .iter()
        .map(|c| Glance {
            id: c.id,
            gpa: c.gpa,
            vis: c.vis,
            committed: c.committed.map_or(NO_ONE, |j| j as u32),
            hs: c.hs.min(NO_ONE as usize) as u32,
            dream: c.written.dream(),
            area: c.area as u16,
            state: c.state as u8,
            stars: c.stars,
            juco_mover: c.juco_mover,
            applicant: c.applicant,
            public: c.stars >= 3 || c.offered,
            posted: c.posted,
            burns: c.fast >= 3,
            shut: !c.shut.is_empty(),
            heard: {
                let from = heard_by.len() as u32;
                heard_by.extend_from_slice(&c.heard);
                (from, heard_by.len() as u32)
            },
        })
        .collect();
    // The film each has sent to a level's schools, by level.
    let film_sent: Vec<Vec<f32>> =
        Division::ALL.iter().map(|&d| cands.par_iter().map(|c| c.written.level(d)).collect()).collect();
    // Whose head coach's job is in doubt, and how each head coach reads his
    // own seat (`staff::hot_seat`, the heat on the program's bar).
    let seats: Vec<f64> = (0..w.programs.len())
        .map(|p| w.programs[p].head_coach.map_or(0.0, |c| super::staff::hot_seat::feel(w, c)))
        .collect();
    let hot: Vec<bool> = (0..w.programs.len()).map(|p| super::staff::hot_seat::program_unsure(w, p)).collect();
    // How each staff takes risk in a recruit (`recruit_risk`).
    let stances: Vec<super::recruit_risk::Stance> =
        (0..w.programs.len()).into_par_iter().map(|j| super::recruit_risk::stance(w, j)).collect();
    let programs = &w.programs;
    // S7a: the schools whose good players keep moving up to bigger
    // programs: the Group of 5 and FCS (proposed, not confirmed: by level,
    // as the portal's real flow runs, not by each school's own losses).
    let poached: Vec<bool> = programs
        .iter()
        .map(|g| matches!(g.division, Division::FBS | Division::FCS) && !g.power_conference(year))
        .collect();
    let late = matches!(stage, SignStage::JanuaryEnrollees | SignStage::Final | SignStage::Late(_));
    let coaches = &w.coaches;
    // Lane G9: what each staff's people know (its worked ground) and the
    // states its men work (the services' lists it reads).
    let gindex = super::ground::ai::index(w);
    let works: Vec<[bool; 51]> = (0..programs.len()).map(|j| super::ground::ai::work_states(w, j)).collect();
    let bars = w.draft_bars;
    let seat_prog = super::scouting::readers::seat_staff(w)
        .and_then(|s| if let super::scouting::readers::Staff::Program(p) = s { Some(p) } else { None });
    let own_mins = w.scouting.own.minimums.clone();
    let runs = seat_prog.is_some_and(|p| w.runs_program(p));
    // Each staff's class plan per position (fix list 1.1, 1.2, 1.6), on
    // the board's read of the roster (J15).
    let StagePlans { read, sent, signed_by, mut plans } = stage_plans(w, sign_year);
    #[cfg(test)]
    record_stage_places(w, sign_year, &plans);
    // A board per position (fix list 1.1): each staff ranks the recruits it
    // sees against the others at the same spot. Kickers, punters and long
    // snappers are ranked on what the camps measure (fix list 1.4).
    #[derive(Clone, Copy)]
    struct Listed {
        eval: f64,
        /// His place in the pool. Three million of these rows are out at
        /// once, so it is kept in four bytes.
        kid: u32,
        special: bool,
    }
    impl Listed {
        fn new(k: usize, eval: f64, special: bool) -> Listed {
            Listed { eval, kid: k as u32, special }
        }
        fn k(&self) -> usize {
            self.kid as usize
        }
    }
    type Board = Vec<Listed>;
    // The recruits a staff hunts (`hunters` below) come onto its board
    // wherever it had them.
    let ai_hunts = super::hunt::ai::college_hunters(w);
    let your_hunt = super::hunt::yours(w).filter(|h| h.seat == super::hunt::Seat::College && h.team < w.programs.len());
    let hunts = |j: usize, id: u32| {
        ai_hunts.get(&id).is_some_and(|v| v.contains(&j)) || your_hunt.is_some_and(|h| h.id == id && h.team == j)
    };
    // Beside each board, the staff's read of what each recruit on it would
    // be next fall, where it holds places for the winter window
    // (`first_fall`), by pool index: a held place is his only if he reads at
    // least as good as the transfer it can expect there
    // (`ClassPlan::place_open`).
    type Worths = Vec<(u32, f64)>;
    dbg_lap("what each staff hears");
    let (mut boards, jan_worths): (Vec<Vec<Board>>, Vec<Worths>) = programs
        .par_iter()
        .zip(plans.par_iter())
        .map(|(prog, plan)| {
            // The staff's evaluators (section 7, topic 14): the position
            // coach of each recruit's group and the head coach, each with
            // his own eye and his own lasting lean on the kid.
            let hc_eye = prog.head_coach.map(|c| (coaches[c].evaluation(), coaches[c].id as u64));
            // SK17: the head coach's own hard lines on a listed height or
            // weight (yours, if this is your program).
            let mins: Vec<super::scouting::own::Minimum> = if seat_prog == Some(prog.id) && runs {
                own_mins.clone()
            } else {
                prog.head_coach
                    .map(|c| super::scouting::own::ai_minimums(coaches[c].id as u64 ^ 0xC011))
                    .unwrap_or_default()
            }
            .into_iter()
            .filter(|m| {
                m.drop
                    && matches!(
                        m.measure,
                        super::scouting::own::Measure::Height | super::scouting::own::Measure::Weight
                    )
            })
            .collect();
            let eyes: Vec<Option<(f64, u64)>> = prog
                .position_coaches
                .iter()
                .map(|pc| pc.map(|c| (coaches[c].evaluation(), coaches[c].id as u64)))
                .collect();
            // A head coach who feels his seat needs help now.
            let pressure = seats[prog.id];
            let pseed = seed ^ (prog.id as u64).wrapping_mul(0x1000_0001);
            // S7a: how desperate the school is, by the signs it shows.
            let signs_at = |pos: Position| {
                u8::from(late && plan.scholarship[pos.index()] > 0)
                    + u8::from(hot[prog.id])
                    + u8::from(poached[prog.id])
            };
            // The staff's own ties to high schools, carried from their old jobs (note 4).
            let mut ties: std::collections::HashMap<usize, f64> = std::collections::HashMap::new();
            for c in [prog.head_coach, prog.oc, prog.dc].into_iter().chain(prog.position_coaches).flatten() {
                for (&h, &t) in &coaches[c].ties {
                    let e = ties.entry(h).or_insert(0.0);
                    *e = e.max(t);
                }
            }
            // Its own region, where it reads every recruit (minor bug 246).
            let region = super::program::region(prog);
            let academic = super::program::academic_reach(prog);
            let academy = super::ncaa::service_academy(prog);
            let mut seen: Vec<(usize, f64, bool, Position, f64)> = Vec::new();
            // What the staff's standing with each school's coach comes to:
            // its points, and whether it hears of his kids, the ones nobody
            // has written about and the ones everyone has.
            let mut standing: Vec<(f32, [bool; 2])> = {
                let hears =
                    |pts: f32, last| [false, true].map(|public| super::ground::ai::told(pts, last, public, today));
                let mut day_one = super::ground::standing::program_parts(w, prog.id);
                for (&h, &t) in &ties {
                    if let Some(x) = day_one.get_mut(h) {
                        *x = x.max(super::ground::standing::TIE_POINTS * t.clamp(0.0, 1.0) as f32);
                    }
                }
                let mut all: Vec<_> = day_one.iter().map(|&x| (x, hears(x, None))).collect();
                for (&h, &(pts, last)) in gindex.by_prog.get(prog.id).into_iter().flatten() {
                    if let Some(x) = all.get_mut(h as usize) {
                        let pts = pts.max(x.0);
                        *x = (pts, hears(pts, Some(last)));
                    }
                }
                all
            };
            // A recruit with no high school in the world (last place).
            let nowhere = standing.len();
            standing.push((0.0, [false; 2]));
            let big = matches!(prog.division, Division::FBS | Division::FCS);
            let small = matches!(prog.division, Division::D2 | Division::NAIA | Division::D3);
            let sent_here = &film_sent[prog.division as usize];
            for (n, g) in glances.iter().enumerate() {
                // A JUCO player moves up to a four-year school or nowhere,
                // and never to a service academy (`ncaa::takes_transfers`).
                if g.juco_mover && (prog.division == Division::JUCO || !super::ncaa::takes_transfers(prog)) {
                    continue;
                }
                // A staff always keeps its own commitments in view.
                let ours = g.committed == prog.id as u32;
                // One that gave his place away on its date leaves him alone
                // a while (exploding offers).
                if !ours && g.shut && cands[n].shut.contains(&prog.id) {
                    continue;
                }
                // A service academy can take only a boy who has applied
                // (`can_admit`).
                if academy && !g.applicant && !ours {
                    continue;
                }
                // Staffs don't waste offers on blue-chips far above their level.
                if !ours && ((small && g.stars >= 4) || (prog.division == Division::FCS && g.stars >= 5)) {
                    continue;
                }
                // Lane G9 (GR65): a staff knows what its people know. Its
                // board comes from his high school coach (a coach who trusts
                // it calls; one who knows it gives his list when it has been
                // in touch this cycle; one it has met gives the names
                // everyone has), from the services' lists (every blue-chip,
                // the rated kids in its own state, the 3-stars in the states
                // its men work), the academies' admissions lists, the track
                // lists, the people who know him off the road and its own
                // camps (NR15, `ground::channels`), and the tape he sends:
                // to the Division I schools he picks, wherever he lives, and
                // below it to the schools near him.
                // It replaces the board from reach, pipelines, footprint and
                // stars (minor bug 246's reach now plans where its men go).
                let (pts, hears) = standing[(g.hs as usize).min(nowhere)];
                let told = hears[usize::from(g.public)];
                let state = g.state as usize;
                let works_here = works[prog.id][state.min(50)];
                // A staff knows every rated recruit in its own state (fix list 2.4).
                let home = state == prog.state && g.stars >= 2;
                let services = g.stars >= 4 || home || (works_here && g.stars >= 3);
                // An academic name or an academy reads the students it can
                // admit wherever they live (minor bug 256). An academy's
                // admissions office sends its coaches every applicant who
                // plays football, rated or not, as the real academies'
                // offices refer each candidate with a file: before
                // 2026-12-22 it read only the rated ones, so on a seed 701
                // world some 3,900 of a class's 4,100 applicants who went to
                // college (most unrated) went elsewhere, while the academies'
                // classes stayed short of their plans.
                let admits = g.gpa >= prog.admissions_bar && academic > 0.0;
                let admitted = admits && (g.stars >= 2 || academy) && key_uniform(pseed ^ 0xAD31, g.id) < academic;
                let knows_him = || {
                    (big && g.posted)
                        || heard_by[g.heard.0 as usize..g.heard.1 as usize].binary_search(&(prog.id as u16)).is_ok()
                };
                let sent = || {
                    let draw = key_uniform(pseed, g.id);
                    if big {
                        shares.sends(prog.id, g.area as usize, sent_here[n], g.dream, draw)
                    } else {
                        let tape = super::ground::ai::SENT_TAPE[super::ground::ai::class_of(prog.division)];
                        draw < tape * g.vis * region[state]
                    }
                };
                // S7: a desperate school reads the track lists where its men
                // work for burners.
                let signs = if g.burns { signs_at(cands[n].pos) } else { 0 };
                let burner = signs > 0 && works_here;
                if !ours && !told && !services && !burner && !admitted && !knows_him() && !sent() {
                    continue;
                }
                let c = &cands[n];
                // The NCAA floor can't be bent; a school's own bar can, a few times a class.
                let tier = ncaa_tier(prog.division, c.elig_gpa);
                if tier == Eligibility::NonQualifier {
                    continue;
                }
                let admit = prog.admits(c.gpa);
                let special = admit == Admit::Special;
                if admit == Admit::No || special && (tier != Eligibility::Qualifier || !c.grows_out) {
                    continue;
                }
                if !ours
                    && mins.iter().any(|m| {
                        m.pos == c.pos
                            && match m.measure {
                                super::scouting::own::Measure::Height => c.listed.0 < m.value,
                                _ => c.listed.1 < m.value,
                            }
                    })
                {
                    continue;
                }
                let group = super::coach::Group::of(c.pos) as usize;
                let (he, _) = hc_eye.unwrap_or((10.0, pseed));
                let (pe, pk) = eyes.get(group).copied().flatten().or(hc_eye).unwrap_or((10.0, pseed));
                let noise_sd = clamp(3.5 - 0.15 * (0.6 * pe + 0.4 * he - 10.0), 1.0, 6.0);
                let read = |k: u64| {
                    noise_sd * (0.6 * key_normal(pk ^ 0xE7E0 ^ k, c.id) + 0.4 * key_normal(pseed.wrapping_add(k), c.id))
                        / 0.7211
                };
                // Staffs offer on film more than on a service's projection,
                // and value a player who suits what they run (S6; worth up
                // to about a third of a standard deviation, proposed, not
                // confirmed).
                let mut eval = 0.6 * (c.film + c.wide * read(1)) + 0.4 * (c.proj + read(2));
                eval += FIT_EVAL * all_mean_sd.1 * super::systems::fit_to(&c.fit, c.pos, &prog.installed);
                // Traits that can't be coached (D3): a staff that has seen
                // him test (its own camp, a visit, his tape's numbers) pays
                // for size, length, speed and burst, as real staffs do
                // first. A staff with a better eye for athletes sees it
                // truer; it is why a 2-star freak draws an SEC offer before
                // his stars catch up.
                let gift_seen = (c.gift + 0.25 * key_normal(pk ^ 0x61F7, c.id)).max(0.0);
                eval += STAFF_GIFT * all_mean_sd.1 * gift_seen * clamp(0.6 + 0.04 * (pe - 10.0), 0.3, 1.0);
                // Staffs read the services too (lane 10 follow-up): a
                // ranking is a second opinion that draws more coaches to his
                // film, and a class's ranking is how a staff and its
                // collective are judged, so a four-star is a take where a
                // three-star of the same read isn't. Specialists are
                // recruited on their camps' stars already.
                if !c.pos.is_specialist() {
                    eval += STAR_EVAL * all_mean_sd.1 * (c.stars as f64 - 2.0).max(0.0);
                }
                // S7: the gamble on recorded speed alone, bigger with two signs.
                if burner {
                    eval += BURNER_EVAL * all_mean_sd.1 * if signs >= 2 { 1.5 } else { 1.0 };
                }
                // A borderline student can lose his eligibility in college. Strong
                // academic support takes that risk more easily, and so does a
                // coach who has to win now.
                let risk = clamp((2.6 - c.gpa) / 0.6, 0.0, 1.0);
                eval -= 4.0 * risk * (1.0 - academic_support(prog)) * (1.0 - 0.6 * pressure);
                // A staff honors its own commitments at every stage. Until
                // the signing days its word keeps one above anyone new, who
                // has given none himself: he goes only when the spots at his
                // position run out, or to a better man who is ready to come
                // (`outgrown`). On the signing days a man far better than
                // he is takes the place, or has it kept for him in December
                // when he decides in February (`portal_room::word_kept`).
                //
                // What it has heard of his injuries and trouble comes off
                // his place on the board (`recruit_risk`), and past a line
                // it offers him no more, or no longer holds the place of
                // its own commitment: he keeps it while the class has room.
                let mut holds = ours;
                let touch = ours || pts >= 25.0 || c.offers.contains(&prog.id);
                // What his coach says of how he works, once it has asked.
                if touch {
                    eval += all_mean_sd.1 * super::character::recruit(&w.people[pool[c.k].person], pe, pk);
                }
                if let Some(r) = &c.record {
                    let worry = super::recruit_risk::worry(stances[prog.id], c.id as u32, r, touch);
                    if super::recruit_risk::out(worry, c.stars) && !ours {
                        continue;
                    }
                    holds = ours && !super::recruit_risk::cools(worry, c.stars);
                    eval -= worry * all_mean_sd.1;
                }
                if holds {
                    let word = if summer {
                        super::portal_room::MOST_WORD
                    } else {
                        super::portal_room::word_kept(w, prog.id, pool[c.k].person)
                    };
                    eval += word * all_mean_sd.1;
                }
                // A kept place for the winter window: his own commitment
                // keeps his, and anyone else is weighed against the
                // transfer (the January room).
                let worth = if holds || plan.hold == 0 && plan.jan[c.pos.index()] == 0 {
                    f64::INFINITY
                } else {
                    let ceiling = c.proj + read(2);
                    if super::transfer_habit::off() { jan_worth(c.film, ceiling) } else { first_fall(c.film, ceiling) }
                };
                seen.push((c.k, eval, special, c.pos, worth));
            }
            seen.sort_by(|a, b| b.1.same_cmp(&a.1));
            // Junior college leagues cap out-of-state players (Mississippi and
            // Kansas both do), so one JUCO can't sign every national blue-chip.
            if prog.division == Division::JUCO {
                let mut out_of_state = 0;
                seen.retain(|&(k, ..)| {
                    let p = &w.people[pool[k].person];
                    if p.home_state == prog.state || p.cal.commit.is_some_and(|x| x.0 == prog.id) {
                        return true;
                    }
                    out_of_state += 1;
                    out_of_state <= JUCO_OUT_OF_STATE_OFFERS
                });
            }
            let mut b: Vec<Board> = vec![Vec::new(); POSITION_COUNT];
            let mut worths = Worths::new();
            for (k, eval, special, pos, worth) in seen {
                let i = pos.index();
                let on = b[i].len() < 40 * (plan.scholarship[i] + plan.walk_on[i] + 1);
                if on {
                    b[i].push(Listed::new(k, eval, special));
                }
                if worth < f64::INFINITY && (on || hunts(prog.id, w.people[pool[k].person].player.id)) {
                    worths.push((k as u32, worth));
                }
            }
            for list in &mut b {
                list.shrink_to_fit();
            }
            worths.sort_unstable_by_key(|x| x.0);
            worths.shrink_to_fit();
            (b, worths)
        })
        .unzip();
    drop(cands);
    drop((glances, film_sent, heard_by));

    dbg_lap("lists");
    // Your board replaces your staff's (lane 10): your offers, commitments
    // first, each in your order. Where you leave the coordinator to fill
    // a position, his board follows yours there. A recruit the NCAA would
    // not qualify can't sign; the school's own bar takes a special admit.
    let mut coordinator: Vec<usize> = Vec::new();
    // His first offers of a signing day: they go out that morning, for you
    // to see, and sign on a later one (`first_offers` below).
    let signing_morning = !summer && !last_day;
    let mut first_offers: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut own_at = [0usize; POSITION_COUNT];
    // The most your staff signs at each position without you: `OVER_PLAN`
    // past its plan, however many commitments you took there yourself.
    let mut own_cap = [0usize; POSITION_COUNT];
    let mut priority: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut promise: std::collections::HashMap<usize, f64> = std::collections::HashMap::new();
    if let Some(m) = &mine {
        let j = m.program;
        // Sandbox mode's roster limits (a test switch): your offers sign
        // past your class plan, the yearly signee cap and the roster limit.
        let lift_roster = w.sandbox(super::sandbox::Switch::RosterLimits);
        let k_of: std::collections::HashMap<usize, usize> =
            pool.iter().enumerate().map(|(k, r)| (r.person, k)).collect();
        let mut mb: Vec<Board> = vec![Vec::new(); POSITION_COUNT];
        // A man whose offer you pulled is not offered again behind you.
        let pulled = fo::college::pulled(w);
        let mut order = m.offers.clone();
        // Commitments first, the men you took past your staff's plan ahead
        // of the others.
        let ours = |o: &fo::college::StageOffer| w.people[o.person].cal.commit.is_some_and(|c| c.0 == j);
        let forced = |o: &fo::college::StageOffer| m.forced.iter().any(|f| f.0 == w.people[o.person].player.id);
        order.sort_by_key(|o| (!ours(o), !forced(o)));
        // A man you took past a full class opened a place of his own: the
        // class signs that many commitments past its places, and no one
        // else.
        let held = order.iter().filter(|o| ours(o)).count();
        let forced_held = order.iter().filter(|o| ours(o) && forced(o)).count();
        let opened = m.forced.iter().filter(|f| f.1).count();
        plans[j].slots = plans[j].slots.max(held.min(plans[j].slots + opened)).max(forced_held);
        for (n, o) in order.iter().enumerate() {
            let Some(&k) = k_of.get(&o.person) else { continue };
            if pool[k].juco_mover
                && (programs[j].division == Division::JUCO || !super::ncaa::takes_transfers(&programs[j]))
            {
                continue;
            }
            let p = &w.people[o.person];
            let elig = eligibility_gpa(pool[k].gpa, p.cal.test_score, sign_year);
            let admit = programs[j].admits(pool[k].gpa);
            if ncaa_tier(programs[j].division, elig) == Eligibility::NonQualifier
                || admit == Admit::No
                || !can_admit(&programs[j], p)
            {
                continue;
            }
            let special = admit == Admit::Special;
            mb[p.player.position.index()].push(Listed::new(k, 1.0e6 - n as f64, special));
            if o.priority {
                priority.insert(k);
            }
            if let Some(x) = o.nil {
                promise.insert(k, x);
            }
        }
        for i in 0..POSITION_COUNT {
            own_at[i] = mb[i].len();
            let need = plans[j].scholarship[i];
            own_cap[i] = need + OVER_PLAN;
            if m.fill && own_at[i] < need {
                // Nobody leaves the school he is committed to for an offer
                // that came on signing morning.
                let theirs: Board = boards[j][i]
                    .iter()
                    .copied()
                    .filter(|e| !mb[i].iter().any(|x| x.kid == e.kid))
                    .filter(|e| {
                        let p = &w.people[pool[e.k()].person];
                        !pulled.contains(&p.player.id) && !(signing_morning && p.cal.commit.is_some_and(|c| c.0 != j))
                    })
                    .collect();
                if signing_morning {
                    let ours = |k: usize| w.people[pool[k].person].cal.commit.is_some_and(|c| c.0 == j);
                    first_offers.extend(theirs.iter().map(Listed::k).filter(|&k| !ours(k)));
                }
                // Your coordinator's offers name no money: only you do (Cain
                // 2026-11-08), so each carries your number where you set one
                // (as he will be paid it) and is the scholarship alone where
                // you didn't.
                for e in &theirs {
                    let x = fo::college::money_from(w, j, pool[e.k()].person).unwrap_or(0.0);
                    promise.entry(e.k()).or_insert(x);
                }
                coordinator.extend(theirs.iter().map(Listed::k));
                mb[i].extend(theirs);
            } else {
                // The class plan stands at each position (your staff's
                // roster math): more offers out than places is how
                // recruiting works, and the first to say yes take them. A
                // commitment you hold is honored past it.
                let held = mb[i]
                    .iter()
                    .filter(|e| w.people[pool[e.k()].person].cal.commit.is_some_and(|c| c.0 == j && !c.2))
                    .count();
                plans[j].scholarship[i] = if lift_roster { own_at[i] } else { own_at[i].min(need.max(held)) };
                if lift_roster {
                    own_cap[i] = own_at[i];
                }
            }
        }
        boards[j] = mb;
        if lift_roster {
            plans[j].slots = plans[j].slots.max(pool.len());
        }
    }
    // Your board is yours: your staff keeps no places for the winter window
    // unless you leave them open (the January room is the AI staffs').
    if let Some(m) = &mine {
        plans[m.program].jan = [0; POSITION_COUNT];
        plans[m.program].hold = 0;
    }
    let mj = mine.as_ref().map(|m| m.program);
    let fill = mine.as_ref().is_some_and(|m| m.fill);

    // --- Deferred acceptance: programs offer down their boards; each recruit holds the best offer.
    // Each staff offers to the best recruit left at a position its plan still
    // has open. A clearly better recruit still gets an offer at a full
    // position (fix list 1.3): one about a quarter of a film standard
    // deviation better than the best left at an open spot at a top program,
    // a full one at the bottom (proposed, not confirmed), and at most two
    // over the plan at a spot. Specialists follow the plan exactly.
    #[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
    struct Held {
        program: usize,
        /// His utility for it without the position room, which can change
        /// as others commit there (11.2).
        base: f64,
        special: bool,
        walk_on: bool,
        pos: usize,
    }
    // A Division I staff always finds a place for a 5-star it wants, over
    // a full class too (proposed, not confirmed: two places). Trial 9: once
    // the classes were full, the 5-stars who waited for February had no
    // Division I offer left, and from 2027 about half of every class (239
    // in all) signed with one junior college.
    // Your own staff never goes past your class's total without you (Cain
    // 2026-12-01): a 5-star with no place left is yours to take (Force
    // Sign), whoever runs the board.
    const OVER_CLASS: usize = 2;
    let seat = fo::program(w);
    let over_class = |j: usize| if Some(j) == seat { 0 } else { OVER_CLASS };
    // Who is a 5-star and who is committed where, by pool place: the offers
    // ask it of every recruit at the top of a board, thousands of times each.
    let five_star: Vec<bool> = pool.par_iter().map(|r| w.people[r.person].stars == 5).collect();
    let word_to: Vec<Option<u32>> =
        pool.par_iter().map(|r| w.people[r.person].cal.commit.map(|c| c.0 as u32)).collect();
    let elite = |j: usize, k: usize| five_star[k] && matches!(programs[j].division, Division::FBS | Division::FCS);
    let pn = programs.len();
    // The hunts (SK67): each recruit's hunters (AI staffs, and your
    // program for your own hunt). A hunter offers him first at his spot
    // and holds him a scholarship there (the others at his spot share one
    // fewer), gives him the head coach's own time and, an AI one, pays him
    // as a buying program would.
    let hunters: Vec<Vec<usize>> = {
        let mut by_k: Vec<Vec<usize>> = vec![Vec::new(); pool.len()];
        if !ai_hunts.is_empty() || your_hunt.is_some() {
            for (k, r) in pool.iter().enumerate() {
                let id = w.people[r.person].player.id;
                if let Some(v) = ai_hunts.get(&id) {
                    // A hunter too stays off a man it won't take on.
                    let p = &w.people[r.person];
                    let record = super::recruit_risk::record(w, p);
                    let wary = |j: usize| {
                        record.as_ref().is_some_and(|x| {
                            let worry = super::recruit_risk::worry(stances[j], id, x, true);
                            super::recruit_risk::out(worry, recruiting_stars(p))
                                && p.cal.commit.is_none_or(|c| c.0 != j)
                        })
                    };
                    by_k[k].extend(v.iter().copied().filter(|&j| j < pn && Some(j) != mj && !wary(j)));
                }
                if let Some(h) = your_hunt
                    && h.id == id
                {
                    by_k[k].push(h.team);
                }
            }
        }
        by_k
    };
    let mut hunting = vec![false; pn];
    for (k, list) in hunters.iter().enumerate() {
        for &j in list {
            hunting[j] = true;
            let p = &w.people[pool[k].person];
            let i = p.player.position.index();
            let b = &mut boards[j][i];
            match b.iter().position(|e| e.k() == k) {
                Some(0) => {}
                Some(r) => {
                    let e = b.remove(r);
                    b.insert(0, e);
                }
                // Your board is your offers: the hunt doesn't offer for you.
                None if Some(j) != mj => {
                    let elig = eligibility_gpa(pool[k].gpa, p.cal.test_score, sign_year);
                    let admit = programs[j].admits(pool[k].gpa);
                    if ncaa_tier(programs[j].division, elig) != Eligibility::NonQualifier && admit != Admit::No {
                        let special = admit == Admit::Special;
                        let top = b.first().map_or(0.0, |e| e.eval) + 1.0;
                        b.insert(0, Listed::new(k, top, special));
                    }
                }
                None => {}
            }
            if Some(j) != mj || your_hunt.is_some_and(|h| h.hold) {
                plans[j].scholarship[i] = plans[j].scholarship[i].saturating_sub(1);
            }
        }
    }
    let hunted = |j: usize, k: usize| hunters[k].contains(&j);
    // The places a staff goes to at a position for talent past its plan.
    let over_cap = |j: usize, i: usize| {
        if Some(j) == mj { own_cap[i] } else { plans[j].scholarship[i] + OVER_PLAN }
    };
    let mut cursor = vec![[0usize; POSITION_COUNT]; pn];
    let mut held: Vec<Option<Held>> = vec![None; pool.len()];
    let mut taken = vec![0usize; pn];
    let mut taken_walk_on = vec![0usize; pn];
    let mut taken_at = vec![[[0usize; 2]; POSITION_COUNT]; pn];
    let mut special_taken = vec![0u32; pn];
    let mut offers: Vec<Vec<usize>> = vec![Vec::new(); pool.len()];
    // The same offers with their terms, for the recruits who sign on someone
    // else's word: whose choice his school was (`chosen_for_him`).
    let mut stood: Vec<Vec<Stood>> = vec![Vec::new(); pool.len()];
    let guided: Vec<bool> =
        pool.iter().map(|r| !summer && w.people[r.person].family.decider != Decider::Himself).collect();
    #[cfg(not(feature = "debug"))]
    let terms = &guided;
    // The measure reads every signing's (`family_split`).
    #[cfg(feature = "debug")]
    let terms = &if !summer && crate::debug::family_wanted() { vec![true; pool.len()] } else { guided.clone() };
    // Whether a committed recruit's own school offered him a scholarship
    // this stage (J16).
    let mut own_offer = vec![false; pool.len()];
    let film_sd = all_mean_sd.1;
    // NIL offers per player (note 13): his position's market value and how
    // good he is, scaled by what the collective can pay. A program on the rise
    // with money to spend reaches this year (the new-era reach).
    let reach: Vec<bool> = programs
        .iter()
        .map(|prog| {
            let rising = prog.head_coach.is_some_and(|c| w.coaches[c].recent.last().is_some_and(|&r| r > 0.25));
            let rich = prog.collective.budget / nil_scale(prog.division) > 1.15 * prog.prestige_rel;
            rising && rich && key_uniform(seed ^ 404, prog.id as u64) < 0.6
        })
        .collect();
    // Who buys blue-chips past the going rate: a reach program whose money
    // ranks well above its standing (minor bug 61). The established powers
    // pay the going rate; nothing caps a recruit's money but a school's own.
    let buying: Vec<bool> = programs
        .iter()
        .enumerate()
        .map(|(j, prog)| {
            let peers = programs.iter().filter(|q| q.division == prog.division);
            let (mut money, mut standing) = (0, 0);
            for q in peers {
                money += (q.collective.budget > prog.collective.budget) as usize;
                standing += (q.prestige > prog.prestige) as usize;
            }
            reach[j] && money + BUY_RANKS <= standing
        })
        .collect();
    let go_free = nil_go_free(w);
    // The next recruit on a staff's board at a spot, as `next_offer` weighs
    // him, kept beside its other spots' until its offers move on to the one
    // behind him.
    #[derive(Clone, Copy)]
    struct Next {
        eval: f64,
        /// As the staff reads him next fall.
        worth: f64,
        /// A 5-star it could go over its class for, or a man it hunts.
        star: bool,
    }
    let next_at = |j: usize, i: usize, at: usize| -> Option<Next> {
        let e = boards[j][i].get(at)?;
        let k = e.k();
        Some(Next {
            eval: e.eval,
            worth: jan_worths[j].binary_search_by_key(&e.kid, |y| y.0).map_or(f64::INFINITY, |at| jan_worths[j][at].1),
            star: elite(j, k) || hunting[j] && hunted(j, k),
        })
    };
    // The next offer a staff makes: (position, walk-on spot).
    let next_offer = |j: usize,
                      next: &[Option<Next>; POSITION_COUNT],
                      taken: &[usize],
                      taken_walk_on: &[usize],
                      taken_at: &[[[usize; 2]; POSITION_COUNT]]|
     -> Option<(usize, bool)> {
        let plan = &plans[j];
        let sch_room = taken[j] < plan.slots;
        let mut best: Option<(usize, f64, bool)> = None;
        // The best recruit left at a regular position still open: the bar a full position must clear.
        let mut open_bar: Option<f64> = None;
        for pos in Position::ALL {
            let i = pos.index();
            let Some(Next { eval: e, worth, star }) = next[i] else { continue };
            // Over what is left of the plan: its slots are net of the
            // earlier periods' signees, and `taken` holds this period's.
            let star =
                star && taken[j] < plan.slots + over_class(j) && taken_at[j][i][0] < plan.scholarship[i] + OVER_PLAN;
            // A place the staff holds for the winter window is open only to
            // a recruit at least as good as the transfer it would take.
            let sch_open = (sch_room && plan.place_open(i, taken_at[j][i][0], taken[j], worth)) || star;
            // Under the House limit, a walk-on place at a regular position
            // opens only in the final period, once the portal has had its turn.
            let late = final_like || !plan.whole_roster || pos.is_specialist();
            let walk_on_open = late && plan.walk_on_open(i, taken_walk_on[j], taken_at[j][i]);
            if !sch_open && !walk_on_open {
                continue;
            }
            if sch_open && !pos.is_specialist() {
                open_bar = Some(open_bar.map_or(e, |b: f64| b.max(e)));
            }
            if best.is_none_or(|b| e > b.1) {
                best = Some((i, e, !sch_open));
            }
        }
        // Talent beats need (fix list 1.3).
        // On your board your order is the read, so a man above the best
        // left at an open spot is the better one, and with nobody left at
        // one a place still open goes to the next man on it, as your staff's
        // daily commitments do (`front_office::college::class_room`; Cain
        // 2026-12-23).
        let bar = match open_bar {
            Some(b) if Some(j) == mj => Some(b),
            Some(b) => Some(b + film_sd * (1.0 - 0.75 * programs[j].prestige_rel)),
            None if Some(j) == mj && sch_room => Some(f64::NEG_INFINITY),
            None => None,
        };
        if let Some(bar) = bar {
            for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
                let i = pos.index();
                let Some(Next { eval: e, worth, .. }) = next[i] else { continue };
                let full = taken_at[j][i][0] >= plan.scholarship[i];
                // He takes one of the class's places, so past the ones it
                // doesn't hold for January he needs what a held one asks.
                let held_back =
                    plan.hold > 0 && taken[j] >= plan.slots.saturating_sub(plan.hold) && worth < plan.jan_bar[i];
                if full && !held_back && taken_at[j][i][0] < over_cap(j, i) && e >= bar && best.is_none_or(|b| e > b.1)
                {
                    best = Some((i, e, false));
                }
            }
        }
        best.map(|b| (b.0, b.2))
    };
    // Each recruit's fit to every system, read once: what a school's systems
    // would show him off in (S7) weighs in every offer.
    let pool_fits: Vec<super::systems::PerSystem> = pool
        .par_iter()
        .map(|r| {
            let p = &w.people[r.person];
            super::systems::fits(&p.player, p.player.position, &norms)
        })
        .collect();
    // How much home still pulls each recruit (minor bug 89).
    let home_w: Vec<Home> = pool.iter().map(|r| home_weight(programs, &w.people[r.person], year)).collect();
    // Where each recruit lives and where each campus is, looked up once:
    // how close the two are is read for every row of every board.
    let homes: Vec<(f64, f64)> = pool
        .par_iter()
        .map(|r| home_place(&w.high_schools, w.people[r.person].hs, w.people[r.person].home_state))
        .collect();
    let campuses: Vec<(f64, f64)> = programs.iter().map(|x| geo::campus(x.state, &x.city)).collect();
    let near = |j: usize, k: usize| closeness(geo::miles_between(homes[k], campuses[j]));
    let walks_on = |j: usize, k: usize| {
        walks_on_at(&w.people[pool[k].person], &programs[j], geo::miles_between(homes[k], campuses[j]), year + 1)
    };
    // --- Relationships built over the year (dynasty item 11.18) -------------------------
    // Staffs recruit the top of each position board all year: the position
    // coach calls and visits every target, the head coach gives his own time
    // to the few at the very top. A recruit takes official visits to the five
    // programs he likes best among those recruiting him (the NCAA's limit),
    // and unofficial ones to any within 250 miles. What a staff builds
    // depends on how long it has known him (better-seen kids are found
    // earlier), how much of the head coach's time he got, whether he saw the
    // campus, and the coaches' recruiting and relationship skills.
    // His feel for each school and his family's, each by how much its word
    // counts, with the family's past there (`family_say`).
    let sides: Vec<Side> = pool.par_iter().map(|r| Side::of(w, &w.people[r.person])).collect();
    let feel = |j: usize, k: usize| sides[k].feel(seed, j, programs[j].head_coach, FEEL_SD, View::Both);
    let theirs = |j: usize, k: usize| sides[k].more(seed, j, programs[j].head_coach, FEEL_SD);
    let chemistry =
        |j: usize, k: usize| 0.03 * key_normal(seed ^ 91 ^ j as u64, w.people[pool[k].person].player.id as u64);
    // His own high school coach on a staff (C17: Gus Malzahn left
    // Springdale for Arkansas and Mitch Mustain followed, 2006; proposed,
    // not confirmed: 0.05 relationship points).
    let hs_coach_at: std::collections::HashMap<usize, Vec<usize>> = {
        let mut m: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
        for c in w.coaches.iter() {
            if let Some(super::coach::Job { employer: super::coach::Employer::College(j), .. }) = c.job
                && let Some(s) = c.history.last()
                && let super::coach::Employer::HighSchool(h) = s.employer
                && s.role == super::coach::Role::HeadCoach
                && s.to >= w.year - 1
            {
                m.entry(h).or_default().push(j);
            }
        }
        m
    };
    // (program, head coach's own target, board rank share) per recruit.
    let targets: Vec<Vec<(usize, bool, f64)>> = {
        let mut targets: Vec<Vec<(usize, bool, f64)>> = vec![Vec::new(); pool.len()];
        for j in 0..pn {
            for i in 0..POSITION_COUNT {
                let plan = plans[j].scholarship[i] + plans[j].walk_on[i];
                let board = &boards[j][i];
                // Your staff recruits everyone you offered; the head coach
                // gives his own time to the targets you named, or to the top
                // of each spot when you named none (lane 10).
                let depth = if Some(j) == mj {
                    own_at[i] + if fill && own_at[i] < plan { RECRUITED_PER_SPOT * plan + RECRUITED_EXTRA } else { 0 }
                } else {
                    RECRUITED_PER_SPOT * plan + RECRUITED_EXTRA
                };
                for (r, k) in board.iter().map(Listed::k).take(depth).enumerate() {
                    let share = r as f64 / board.len().max(1) as f64;
                    let own = if Some(j) == mj && !priority.is_empty() {
                        priority.contains(&k)
                    } else {
                        r <= plans[j].scholarship[i]
                    };
                    targets[k].push((j, own, share));
                }
            }
        }
        // Your hunt is yours to recruit before any offer (SK67).
        if let Some(h) = your_hunt
            && let Some(k) = pool.iter().position(|r| w.people[r.person].player.id == h.id)
            && !targets[k].iter().any(|t| t.0 == h.team)
        {
            targets[k].push((h.team, true, 0.0));
        }
        targets
    };
    // NIL offers per player (the new NIL scheme, items 5-8): each school
    // that wants him has a top bid, its whole NIL budget × his spot's share
    // × his stars × the chance he plays in his first two years there (read
    // from its room today, `RosterView::play_chance`), and he is paid what
    // wins him: the best rival's top bid, never past a school's own. No
    // going-rate top and no share of a budget caps it.
    // The room at every spot as the public sees it, for the men who will
    // still be there when this class arrives (room read lane RR2), the
    // recruits already signed in it. Signed recruits not yet on campus hold
    // their places (an NLI binds): the next recruit at a position sees them
    // in the room. Their places are already out of each plan (`class_plan`:
    // its slots, its places at each position and its walk-on room are what
    // is left after them), so `taken`, `taken_walk_on` and `taken_at` count
    // this period's signees only. They used to count the earlier ones
    // again, and in February a Division I staff that had signed in December
    // sat at 8 to 14 taken against 0 slots (seed 7, the class of 2019). A
    // signee under the school's own admissions bar used one of its
    // exceptions for the class. Each recruit's appeal reads this room as
    // the stage opens (`open_at`); signing day's own room term reads it
    // live (`RosterView::recruit_fit`).
    //
    // Each class's kids by their place are read once for all of them
    // (`PaidScope`, `kept_places`).
    let paid = PaidScope::open(w);
    let mut start = RosterView::new(programs, &w.people, &std::collections::HashSet::new());
    start.read_public(w, &std::collections::HashSet::new(), sign_year);
    for (who, p) in w.people.iter().enumerate() {
        if let Some(sg) = signed_ahead(p) {
            let read = super::spot_room::read(w, p);
            start.join(sg.program, p.player.position, who, p.player.overall() + 4.0, 0, read, 3);
        }
    }
    // Where each recruit reads himself against the men at a school (its
    // level matters only for a junior college mover), and the seasons he
    // weighs its room over.
    let read_of: Vec<f64> = pool.par_iter().map(|r| super::spot_room::read(w, &w.people[r.person])).collect();
    drop(paid);
    let me_hs: Vec<f64> =
        pool.iter().zip(&read_of).map(|(r, x)| x + super::spot_room::sure(&w.people[r.person])).collect();
    let horizon: Vec<u8> = pool.iter().map(|r| super::spot_room::horizon(w, &w.people[r.person])).collect();
    let in_college: Vec<bool> = pool.par_iter().map(|r| w.people[r.person].stage == Stage::College).collect();
    let me_of = |j: usize, k: usize| -> f64 {
        if in_college[k] { super::spot_room::me(w, pool[k].person, j) } else { me_hs[k] }
    };
    let open_at = |j: usize, k: usize| -> f64 {
        let who = pool[k].person;
        start.open(j, who, w.people[who].player.position, me_of(j, k), horizon[k])
    };
    let room0 = RosterView::new(programs, &w.people, &std::collections::HashSet::new());
    // Next July's paid set as each staff reads it (Cain 2026-11-19): a
    // school offers money only to a recruit its July split would pay; the
    // rest sign for the scholarship.
    let share = super::nil_bid::share_bars(w);
    let lines: Vec<PaidLine> = programs
        .par_iter()
        .zip(signed_by.par_iter())
        .zip(plans.par_iter())
        .map(|((prog, signed), plan)| {
            PaidLine::read(prog, &w.people, signed, sign_year, bars, read, plan, 0, &sent, &share)
        })
        .collect();
    // What his place in the set pays: None outside it, else the floor of
    // any offer (`PaidLine::pays`).
    let paid_floor = |j: usize, k: usize| -> Option<f64> {
        let p = &w.people[pool[k].person];
        lines[j].pays(lines[j].standing(p, &share), p.player.overall(), p.player.position)
    };
    let bid_top = |j: usize, k: usize| -> f64 {
        let prog = &programs[j];
        if prog.collective.budget <= 0.0 {
            return 0.0;
        }
        let p = &w.people[pool[k].person];
        let pos = p.player.position;
        let Some(floor) = paid_floor(j, k) else {
            return 0.0;
        };
        let me = p.player.overall() + 6.0;
        let chance = room0.play_chance(j, pool[k].person, pos, me);
        // Your collective's split puts more or less into the class (L9).
        // His stars read at its money level (`nil_bid::star_at`).
        let talent = super::nil_bid::star_at(w, super::nil_bid::level(prog), recruiting_stars(p));
        (super::nil_bid::top_bid(super::sports_act::newcomer_budget(w, j), pos, talent * chance)
            * super::legacy::college::split_q(w, j, 2)
            * rich(j)
            * super::recruit_risk::bid_share(w, j, p))
        .max(floor)
    };
    // The recruits with a day on one of their offers, running or just past.
    let dated: Vec<bool> = pool.iter().map(|r| super::deadlines::touched(w, w.people[r.person].player.id)).collect();
    // The top bids on each recruit, the field each school prices against.
    let bids: Vec<TopTwo> = targets
        .par_iter()
        .enumerate()
        .map(|(k, list)| {
            let mut field = TopTwo::new();
            for &(j, ..) in list {
                // Your program bids only what you promised (lane 10).
                let bid = if Some(j) == mj { promise.get(&k).copied().unwrap_or(0.0) } else { bid_top(j, k) };
                field.add(j, bid);
            }
            field
        })
        .collect();
    // The term an AI school offers him and the one he takes, with what it
    // weighs with him against one year of the same money (the new NIL
    // scheme, item 12): a school offers a blue-chip who will play early a
    // multi-year deal, and he takes it when he values the guarantee. Your
    // own terms are in your promise already (`fo::college::stage_board`).
    let term_of = |j: usize, k: usize, gross: f64| -> (u8, f64) {
        let p = &w.people[pool[k].person];
        let stars = super::nil_bid::star_bid(recruiting_stars(p));
        if Some(j) == mj
            || stars < super::nil_bid::TERM_TALENT
            || gross < super::nil_bid::TERM_FLOOR
            || programs[j].collective.budget <= 0.0
        {
            return (1, 1.0);
        }
        let chance = room0.play_chance(j, pool[k].person, p.player.position, p.player.overall() + 6.0);
        let gv = super::nil_bid::guarantee(p);
        let t = super::nil_bid::term_taken(gv, super::nil_bid::recruit_term(w.today, stars * chance));
        (t, super::nil_bid::term_weight(gv, t))
    };
    // What a school's money is to him: its two pots as NIL Go clears the
    // third party's part, plus a rogue booster's cash before NIL (11.6),
    // weighed with its term.
    // And what it is to him from the men who offer it: your Negotiation at
    // your program (`ten::said`), its head coach's times its assistant's at
    // any other (`dealing`), which also set what he is paid (`factor`).
    let pairs = super::dealing::Pairs::read(w);
    let men: Vec<super::dealing::Man> = pool.par_iter().map(|r| super::dealing::Man::of(&w.people[r.person])).collect();
    let seat = fo::program(w);
    let factor = |j: usize, k: usize| -> f64 { if seat == Some(j) { 1.0 } else { pairs.of(w, j, &men[k]) } };
    let said = |j: usize, k: usize| -> f64 {
        if seat == Some(j) { super::dealing::said(w, j, pool[k].person) } else { 1.0 / pairs.of(w, j, &men[k]) }
    };
    let weigh = |j: usize, k: usize, gross: f64| -> f64 {
        let prog = &programs[j];
        let p = &w.people[pool[k].person];
        cleared(prog, &w.changes, w.today, gross, go_top_recruit(w, j, p), go_free == Some(j))
            * term_of(j, k, gross).1
            * said(j, k)
            + super::ncaa::booster_cash(prog, pool[k].person) * rich(j)
    };
    // A school's offer: (what he weighs, the bid itself). A rising program
    // buying blue-chips (minor bug 61) and a hunter go straight to the top.
    let offer_for = |j: usize, k: usize, rank: f64| -> (f64, f64) {
        let prog = &programs[j];
        // Your promise, where you made one (lane 10).
        if Some(j) == mj
            && let Some(&x) = promise.get(&k)
        {
            return (x * said(j, k) + super::ncaa::booster_cash(prog, pool[k].person), x);
        }
        let p = &w.people[pool[k].person];
        let top = bid_top(j, k);
        // Its best number is out to him until a day (exploding offers).
        let best = dated[k] && super::deadlines::raised(w, p.player.id, j);
        let gross = if (buying[j] && rank < 0.3 && recruiting_stars(p) >= 4) || hunted(j, k) || best {
            top
        } else {
            // Never under what his place in its July paid set pays.
            // A made-up offer its coach believed counts as a real one
            // (`dealing::rival`), and it goes toward its best number once it
            // knows you are after him (`asking`, delegation step 6).
            let heard = if seat == Some(j) { 1.0 } else { pairs.rival(j, &men[k]) };
            let g = super::nil_bid::talked(top, bids[k].other(j) * heard, factor(j, k))
                .max(paid_floor(j, k).unwrap_or(0.0));
            fo::asking::pushed(w, p.player.id, j, g, top)
        };
        (weigh(j, k, gross), gross)
    };
    // Per recruit: (program, relationship), and the money of the schools
    // recruiting him, the field a clear top offer is read against (F3).
    let standing: Vec<f64> = programs.iter().map(|x| bond_standing(x, year)).collect();
    let (relationships, fields): (Vec<Vec<(usize, f64)>>, Vec<TopTwo>) = {
        targets
            .par_iter()
            .enumerate()
            .map(|(k, list)| {
                let mut field = TopTwo::new();
                if list.is_empty() {
                    return (Vec::new(), field);
                }
                let p = &w.people[pool[k].person];
                let wants = p.family.decider_wants;
                let money: Vec<f64> = list.iter().map(|&(j, _, share)| offer_for(j, k, share).0).collect();
                for (&(j, ..), &m) in list.iter().zip(&money) {
                    field.add(j, m);
                }
                let lead = recruit_top_weight(p, year);
                // The five he likes best before signing day get his official visits.
                let mut liked: Vec<(f64, usize)> = list
                    .iter()
                    .zip(&money)
                    .map(|(&(j, _, share), &m)| {
                        let u = utility_near(
                            near(j, k),
                            &pool_fits[k],
                            p,
                            &wants,
                            &programs[j],
                            year,
                            m,
                            1.0 - share,
                            open_at(j, k),
                            home_w[k],
                        );
                        (u + feel(j, k) + top_money(lead, m, field.other(j)), j)
                    })
                    .collect();
                liked.sort_by(|a, b| b.0.same_cmp(&a.0));
                // Official visits before he decides (T5): a summer committer
                // could take none before juniors were allowed them (2018).
                // An April committer has had no time for them; before 2018
                // only a fall committer had.
                let officials = match p.cal.commit_timing {
                    Some(CommitTiming::Summer(0)) => 0,
                    Some(CommitTiming::Summer(1..=3)) if !junior_officials => 0,
                    Some(CommitTiming::Summer(1)) => 2,
                    _ => OFFICIAL_VISITS,
                };
                // Official visits he really took on their dates (T5.4); the
                // rest of his allowance goes to the schools he likes best.
                let mut official: Vec<usize> =
                    p.cal.visits.iter().filter(|v| v.2 == super::Visit::Official).map(|v| v.0).collect();
                // One place a school: sandbox mode's contact rules can give
                // your program more than one official.
                official.sort_unstable();
                official.dedup();
                for x in liked.iter() {
                    if official.len() >= officials {
                        break;
                    }
                    // Your program hosts only the visits you set (lane 10).
                    if Some(x.1) == vj {
                        continue;
                    }
                    if !official.contains(&x.1) {
                        official.push(x.1);
                    }
                }
                let known = clamp(0.35 + 0.65 * pool[k].visibility, 0.35, 1.0);
                // The best school in his field: a coach's bond above the
                // typical one counts in full against schools at his own
                // level and below and less against one above (lane P3,
                // question 11).
                let field_top = liked.iter().take(BOND_FIELD).map(|x| standing[x.1]).fold(0.0, f64::max);
                let built = list
                    .iter()
                    .map(|&(j, own, _)| {
                        let prog = &programs[j];
                        // Dated contact builds the bond: local kids see a staff
                        // more and for less (T5.3).
                        let contact = p.cal.visits.iter().filter(|v| v.0 == j).count().min(5) as f64;
                        let visited =
                            official.contains(&j) || contact > 0.0 || lives_near(&w.high_schools, p, prog, 250.0);
                        let group = super::coach::Group::of(p.player.position);
                        // C8: a famous name pulls recruits too.
                        let hc_skill = prog.head_coach.map_or(9.0, |c| super::fortunes::head_skill(w, c))
                            + prog.head_coach.map_or(0.0, |c| w.coaches[c].name_pull(w.dates.season))
                            // How the head coach talks, as the kid hears it
                            // from his host and the trail (coach voice):
                            // some want a hard coach, most don't want one
                            // who goes at the man.
                            + prog.head_coach.map_or(0.0, |c| super::folk::persona::manner::recruit_fit(w, c, p));
                        let pc_skill = prog.position_coaches[group as usize].map_or(9.0, |c| w.coaches[c].wins_over());
                        // Most of a staff's recruiting time goes to the kids
                        // it can drive to, its own state's first (fix list
                        // 2.5, lane RW4).
                        let effort = staff_time(near(j, k), p.home_state == prog.state);
                        // A hunter's head coach is on him (SK67): calls,
                        // home visits, his games; his other own targets
                        // get a little less of him.
                        let hunt = hunted(j, k);
                        let visited = visited || hunt;
                        let hc_time = if hunt {
                            super::hunt::HUNT_TIME
                        } else if own {
                            1.0 - if hunting[j] { super::hunt::HUNT_COST } else { 0.0 }
                        } else {
                            0.35
                        } * if visited { 1.0 } else { 0.4 }
                            * effort;
                        let pc_time = if visited { 1.0 } else { 0.75 } * effort;
                        // A staff member who knows his high school coach starts with trust.
                        let tie = [prog.head_coach, prog.oc, prog.dc]
                            .into_iter()
                            .chain(prog.position_coaches)
                            .flatten()
                            .filter_map(|c| w.coaches[c].ties.get(&p.hs).copied())
                            .fold(0.0, f64::max);
                        // A staff babysits its commitments: calls, visits, drop-ins (T5.3).
                        let babysat = if p.cal.commit.is_some_and(|c| c.0 == j) { 0.02 } else { 0.0 };
                        // An early offer is a long relationship; the first
                        // school to offer is remembered (part B 34).
                        let early_offer = match p.cal.early_offers.iter().position(|o| o.0 == j) {
                            Some(0) => 0.02,
                            Some(_) => 0.01,
                            None => 0.0,
                        };
                        // Each coach's recruiting sets how fast his bond
                        // grows (program fortunes item 3, Cain 2026-11-24),
                        // and the part above a typical coach's counts in
                        // full only against schools at his own level and
                        // below (lane P3, question 11).
                        let held = super::fortunes::held_bond(field_top - standing[j]);
                        let rel = known
                            * (super::fortunes::HC_BOND * hc_time * super::fortunes::bond_rate_held(hc_skill, held)
                                + super::fortunes::PC_BOND * pc_time * super::fortunes::bond_rate_held(pc_skill, held))
                            + 0.03 * tie
                            + babysat
                            + early_offer
                            + if hs_coach_at.get(&p.hs).is_some_and(|v| v.contains(&j)) { 0.05 } else { 0.0 }
                            + 0.004 * contact
                            + super::folk::dialogue::home_talk(p, j)
                            + chemistry(j, k) * if visited { 1.0 } else { 0.5 };
                        (j, rel)
                    })
                    .collect();
                (built, field)
            })
            .unzip()
    };
    // Each school's own list of them, by recruit: a staff asks for its men
    // one after another, down its boards.
    let relationships: Vec<Vec<(u32, f64)>> = {
        let mut by_school = vec![Vec::new(); pn];
        for (k, built) in relationships.into_iter().enumerate() {
            for (j, rel) in built {
                by_school[j].push((k as u32, rel));
            }
        }
        by_school
    };
    // A late offer from deep on a board comes with no relationship behind it.
    let relationship = |j: usize, k: usize| {
        let men = &relationships[j];
        men.binary_search_by_key(&(k as u32), |e| e.0).map_or_else(|_| 0.5 * chemistry(j, k), |at| men[at].1)
    };
    dbg_lap("relationships");

    // The room he weighs, live from here: commitments join it as they come.
    let mut view = start.clone();
    for p in w.people.iter() {
        if let Some(sg) = signed_ahead(p) {
            let j = sg.program;
            special_taken[j] += u32::from(programs[j].admits(p.bg.gpa) != Admit::Clean);
        }
    }
    // Your former players' pull (update 2, L-guys).
    let leans = super::legacy::guys::leans(w);
    let hunts = super::ten::headhunter::program(w);
    // How hard he holds to the school he committed to. Before he can sign,
    // leaving is breaking his word in public for another promise, so the
    // other school has to beat his hold by a bar of his own (`word_bar`); on
    // a signing day it only has to beat the hold.
    let hold = |j: usize, k: usize| -> f64 {
        if word_to[k] != Some(j as u32) {
            return 0.0;
        }
        let p = &w.people[pool[k].person];
        let word = if summer { word_bar(w.options.seed, p) } else { 0.0 };
        // A word given on a date before he was ready holds him less.
        let given = super::deadlines::held_share(w, p.player.id, j);
        (stickiness(p, &programs[j], year, heard(w, p, j)) + word) * given + fought(w, p, j)
    };
    // What a commitment and friends add to a school for him (T5.1, T5.3).
    let pull = |j: usize, k: usize| -> f64 {
        let p = &w.people[pool[k].person];
        let mut u = hold(j, k);
        if friends.get(&p.hs).is_some_and(|v| v.contains(&j)) {
            u += 0.04;
        }
        if let Some(l) = leans.as_ref().filter(|l| l.prog == j) {
            u += l.of(p.player.id, p.hs);
        }
        // The Headhunter's First Call and Not Signed Yet.
        if hunts == Some(j) {
            u += super::ten::headhunter::lean(w, p, j, word_to[k].map_or(0.0, |q| hold(q as usize, k)));
        }
        // A school that holds his position's name (L8).
        u + super::legacy::college::u_lean(w, j, p.player.position, p.stars)
    };
    let mut held_offer = vec![0.0f64; pool.len()];
    // The term of the offer he holds (item 12): (program, years).
    let mut held_term: Vec<Option<(usize, u8)>> = vec![None; pool.len()];
    // The bid behind it (the new NIL scheme): his deal, as NIL Go reviews it.
    let mut held_gross = vec![0.0f64; pool.len()];
    // His fit at the school he holds, kept until that room changes: (program, room version, fit).
    let mut held_fit: Vec<Option<(usize, u32, f64)>> = vec![None; pool.len()];
    // Each recruit's rating, read once: nobody develops while offers go out.
    let overall_of: Vec<f64> = pool.par_iter().map(|r| w.people[r.person].player.overall()).collect();
    // What the matching reads of each recruit, read once on all cores: his
    // spot, the wants a room is weighed by and how much he cares about
    // playing early (trial 8 finding 10: reading these off each person, and
    // his ties to each school, was most of the matching's time).
    struct Seat {
        pos: Position,
        wants: super::background::Wants,
        early: f64,
        /// What a clear top offer is worth to him (`top_money_weight`).
        lead: f64,
    }
    let seats: Vec<Seat> = pool
        .par_iter()
        .map(|r| {
            let p = &w.people[r.person];
            Seat {
                pos: p.player.position,
                wants: p.family.decider_wants,
                early: early_weight(recruiting_stars(p)),
                lead: recruit_top_weight(p, year),
            }
        })
        .collect();
    // The staffs that have each junior college man within reach of a place
    // today: how sure he is of one next winter too (`juco_road::again`).
    let mut staffs = vec![0u32; pool.len()];
    for (j, by_pos) in boards.iter().enumerate() {
        if matches!(programs[j].division, Division::JUCO | Division::D3) {
            continue;
        }
        for (i, board) in by_pos.iter().enumerate() {
            let reach = super::juco_road::REACH * plans[j].scholarship[i] as f64;
            for x in board.iter().take(reach as usize).filter(|x| pool[x.k()].juco_mover) {
                staffs[x.k()] += 1;
            }
        }
    }
    // What a junior college man weighs an offer against (`juco_road`): his
    // own school for the season he has left, read as any school's offer is,
    // and what a Division III place would cost his family.
    let roads: Vec<Option<super::juco_road::Road>> = pool
        .par_iter()
        .enumerate()
        .map(|(k, r)| {
            if !r.juco_mover {
                return None;
            }
            let (p, seat) = (&w.people[r.person], &seats[k]);
            let back = p.college.filter(|_| !super::juco_road::finished(p)).map(|c| {
                let me = me_of(c, k);
                let room = start.open(c, r.person, seat.pos, me, 1);
                let stand = super::juco_road::STANDING;
                // Two years there and he has its degree: no classes left to
                // go back for.
                let studied =
                    if sign_year - p.class_of >= 2 { seat.wants.academics * academics(p, &programs[c]) } else { 0.0 };
                utility_near(near(c, k), &pool_fits[k], p, &seat.wants, &programs[c], year, 0.0, stand, room, home_w[k])
                    - studied
                    + feel(c, k)
                    + super::juco_road::own_staff(w, p, &programs[c])
                    + start.fit(c, r.person, seat.pos, &seat.wants, me, 1, seat.early)
            });
            let (again, div3) = (super::juco_road::again(staffs[k]), super::juco_road::pays_his_way(w.options.seed, p));
            Some(super::juco_road::Road { back, again, div3 })
        })
        .collect();
    // What doesn't change while offers go out, per board entry: the
    // scholarship offer; the school's appeal with it and his ties (the
    // relationship the staff built over the year, 11.18, his own feel for
    // the school, 11.1, and the pull of a commitment); and the ties alone.
    // Each is
    // read when a staff's offers first get there; once staffs are walking
    // deep down their boards (places nobody takes), the rest of every board
    // is read at once on all cores. The offers themselves go out in order,
    // so the results are the same.
    #[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
    struct Fixed {
        offer: f64,
        /// The bid behind `offer`, before NIL Go.
        gross: f64,
        scholarship: f64,
        ties: f64,
        /// The bid it could go to for him (`bid_top`), where it would raise.
        top: f64,
        /// No offer from here can be worth more to him than this, as a
        /// scholarship or a walk-on place, whatever its room turns into.
        most: f64,
    }
    let fixed_at = |j: usize, i: usize, r: usize| -> Fixed {
        let board = &boards[j][i];
        let k = board[r].k();
        let rank = r as f64 / board.len().max(1) as f64;
        let p = &w.people[pool[k].person];
        let wants = p.family.decider_wants;
        let prog = &programs[j];
        let (offer, gross) = offer_for(j, k, rank);
        let ties = relationship(j, k) + feel(j, k) + pull(j, k);
        let room = open_at(j, k);
        let close = near(j, k);
        let with = |money: f64| -> f64 {
            utility_near(close, &pool_fits[k], p, &wants, prog, year, money, 1.0 - rank, room, home_w[k]) + ties
        };
        let scholarship = with(offer);
        let seat = &seats[k];
        let lead = |money: f64| top_money(seat.lead, money, fields[k].other(j));
        let top = if (rank < 0.3 || hunted(j, k)) && !(Some(j) == mj && promise.contains_key(&k)) {
            bid_top(j, k)
        } else {
            0.0
        };
        let mut most = scholarship + lead(offer);
        if top > gross {
            let raised = weigh(j, k, top);
            most = most.max(with(raised) + lead(raised));
        }
        // The last decimals of a sum in another order.
        most += start.fit_ends(j, seat.pos, &wants, seat.early).1 + 1e-9;
        Fixed { offer, gross, scholarship, ties, top, most }
    };
    // What each recruit's place is worth to him now, in one short row: most
    // offers go to a man who holds a far better one, and this and `most` say
    // so without the sums (world speed lane).
    #[derive(Clone, Copy)]
    struct Kept {
        /// With his room there as it stood at `ver`.
        worth: f64,
        /// Whatever the room has turned into since.
        least: f64,
        program: u32,
        ver: u32,
        pos: u8,
        /// A place he gives up less for: a walk-on's or a junior college's.
        light: bool,
        walk_on: bool,
    }
    const NOBODY: Kept = Kept {
        worth: f64::NEG_INFINITY,
        least: f64::NEG_INFINITY,
        program: 0,
        ver: 0,
        pos: 0,
        light: false,
        walk_on: false,
    };
    let mut kept: Vec<Kept> = vec![NOBODY; pool.len()];
    // The same entry as a walk-on place, read when a staff offers one.
    let walk_on_at = |j: usize, k: usize, ties: f64| -> f64 {
        let (p, prog) = (&w.people[pool[k].person], &programs[j]);
        let wants = p.family.decider_wants;
        utility_near(near(j, k), &pool_fits[k], p, &wants, prog, year, 0.0, 0.0, open_at(j, k), home_w[k])
            + (ties - walk_on_cost(p, prog, year + 1))
    };
    // Reads every board down to `to`, one recruit at a time: his own numbers
    // are most of a row's work, and a million recruits' are far more than
    // the machine keeps near at hand.
    let read_down = |fixed: &mut Vec<Vec<Vec<Fixed>>>, to: &dyn Fn(usize, usize) -> usize| {
        // Each recruit's first place among the rows, then every row in his.
        let mut place = vec![0u32; pool.len() + 1];
        let spots = |j: usize| (0..POSITION_COUNT).map(move |i| (j, i));
        let new = |fixed: &[Vec<Vec<Fixed>>], (j, i): (usize, usize)| {
            let done = fixed[j][i].len();
            done..to(j, i).min(boards[j][i].len()).max(done)
        };
        for (j, i) in (0..pn).flat_map(spots) {
            for x in &boards[j][i][new(fixed, (j, i))] {
                place[x.k() + 1] += 1;
            }
        }
        for k in 0..pool.len() {
            place[k + 1] += place[k];
        }
        let mut rows = vec![(0u32, 0u32, 0u32); place[pool.len()] as usize];
        let mut at: Vec<Vec<Vec<u32>>> = Vec::with_capacity(pn);
        for j in 0..pn {
            at.push(
                spots(j)
                    .map(|(j, i)| {
                        new(fixed, (j, i))
                            .map(|r| {
                                let next = &mut place[boards[j][i][r].k()];
                                let here = *next;
                                rows[here as usize] = (j as u32, i as u32, r as u32);
                                *next += 1;
                                here
                            })
                            .collect()
                    })
                    .collect(),
            );
        }
        let read: Vec<Fixed> =
            rows.par_iter().with_min_len(256).map(|&(j, i, r)| fixed_at(j as usize, i as usize, r as usize)).collect();
        fixed.par_iter_mut().zip(&at).for_each(|(by_pos, at)| {
            for (v, at) in by_pos.iter_mut().zip(at) {
                v.reserve_exact(at.len());
                v.extend(at.iter().map(|&x| read[x as usize]));
            }
        });
    };
    dbg_lap("before the offers");
    let mut fixed: Vec<Vec<Vec<Fixed>>> = vec![vec![Vec::new(); POSITION_COUNT]; pn];
    let mut read_one_by_one = 0;
    // How far down its boards each staff went on this class's last evening
    // like this one: most of the rows below are never offered, so only the
    // boards that go deeper today read them. Speed only: a row reads the
    // same whenever it is read.
    let mut depth = w.kept.offers_reach.clone().filter(|x| (x.0, x.1) == (sign_year, summer)).map(|x| x.2);
    let mut went_before = false;
    // The 5-stars left without a Division I scholarship once every staff is
    // through its board: each staff that has one on it calls him, wherever
    // he stands there, if it would go over its class for him (`OVER_CLASS`).
    // A staff with a full class stops at the first man it has no place for,
    // most often another school's commitment, and never came to the 5-star
    // below him: on a seed 7 world some 5 of a class's qualified 5-stars
    // (2014-15) went to a junior college on over 100 FBS boards. Your own
    // board is yours. Read once a stage, as (staff, (position, rank)).
    let mut calls: Vec<Vec<(usize, usize)>> = vec![Vec::new(); pn];
    let mut called: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    let mut stranded_read = false;
    let mut active = true;
    while active || !stranded_read {
        if !active {
            stranded_read = true;
            for (j, by_pos) in boards.iter().enumerate().filter(|&(j, _)| Some(j) != mj) {
                for (i, board) in by_pos.iter().enumerate() {
                    for (r, k) in board.iter().map(Listed::k).enumerate().skip(cursor[j][i]) {
                        if elite(j, k) && !held[k].is_some_and(|h| !h.walk_on && elite(h.program, k)) {
                            calls[j].push((i, r));
                        }
                    }
                }
                // The best on its boards first (popped from the end).
                calls[j].sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
            }
        }
        active = false;
        for j in 0..pn {
            let mut next: [Option<Next>; POSITION_COUNT] = std::array::from_fn(|i| next_at(j, i, cursor[j][i]));
            loop {
                let (i, r, walk_on) = match next_offer(j, &next, &taken, &taken_walk_on, &taken_at) {
                    Some((i, walk_on)) => {
                        let r = cursor[j][i];
                        cursor[j][i] += 1;
                        next[i] = next_at(j, i, cursor[j][i]);
                        if called.contains(&(j, boards[j][i][r].k())) {
                            continue;
                        }
                        (i, r, walk_on)
                    }
                    None => {
                        let Some((i, r)) = calls[j].pop() else { break };
                        if r < cursor[j][i]
                            || taken[j] >= plans[j].slots + over_class(j)
                            || taken_at[j][i][0] >= plans[j].scholarship[i] + OVER_PLAN
                        {
                            continue;
                        }
                        called.insert((j, boards[j][i][r].k()));
                        (i, r, false)
                    }
                };
                let board = &boards[j][i];
                let (k, special) = (board[r].k(), board[r].special);
                let rank = r as f64 / board.len().max(1) as f64;
                active = true;
                if special && special_taken[j] >= programs[j].special_admits {
                    continue;
                }
                // Nobody asks a boy to walk on who wouldn't come that far.
                if walk_on && !walks_on(j, k) {
                    continue;
                }
                if r >= fixed[j][i].len() {
                    if let Some(depth) = depth.take() {
                        // As far down each board as the last evening's
                        // offers went, and a little more.
                        read_down(&mut fixed, &|j, i| {
                            depth.get(j).map_or(0, |x| x[i] as usize + x[i] as usize / 8 + 8)
                        });
                        went_before = true;
                    }
                    if went_before {
                        // Past it, a stretch of this one board at a time.
                        let (done, len) = (fixed[j][i].len(), board.len());
                        if r >= done {
                            let to = (r + 1).max(done + done / 2 + 32).min(len);
                            let more: Vec<Fixed> = (done..to).into_par_iter().map(|r| fixed_at(j, i, r)).collect();
                            fixed[j][i].extend(more);
                        }
                    } else if read_one_by_one < READ_ALL_AFTER {
                        while fixed[j][i].len() <= r {
                            let e = fixed_at(j, i, fixed[j][i].len());
                            fixed[j][i].push(e);
                            read_one_by_one += 1;
                        }
                    } else {
                        read_down(&mut fixed, &|_, _| usize::MAX);
                    }
                }
                let fx = fixed[j][i][r];
                let prog = &programs[j];
                // Staffs don't waste an offer on a kid already holding a far
                // better one (below, with the full sums). His own school's
                // offer is news to him either way (`own_offer`).
                let at = &kept[k];
                let mut has =
                    if view.ver[at.program as usize][at.pos as usize] == at.ver { at.worth } else { at.least };
                if at.light {
                    let there = (&programs[at.program as usize], at.walk_on);
                    has -= place_given_up(Position::ALL[at.pos as usize], there, (prog, walk_on));
                }
                if has > fx.most + 0.15 && word_to[k] != Some(j as u32) {
                    continue;
                }
                let who = pool[k].person;
                let seat = &seats[k];
                // A walk-on spot carries no money and costs the family tuition (fix list 1.6).
                let mut offer = if walk_on { 0.0 } else { fx.offer };
                let mut gross = if walk_on { 0.0 } else { fx.gross };
                // His room there as it stands today, commitments included (11.2),
                // weighed more by a better recruit (11.3).
                let fit = view.recruit_fit(j, who, seat.pos, &seat.wants, me_of(j, k), seat.early);
                let base_u = if walk_on { walk_on_at(j, k, fx.ties) } else { fx.scholarship };
                let mut u = base_u + fit;
                // What the school he holds is worth to him now: a recruit at his
                // position may have committed there since (11.2).
                let held_u = held[k].map(|h| {
                    let v = view.ver[h.program][seat.pos.index()];
                    let f = match held_fit[k] {
                        Some((j0, v0, f)) if j0 == h.program && v0 == v => f,
                        _ => {
                            let f = view.recruit_fit(
                                h.program,
                                who,
                                seat.pos,
                                &seat.wants,
                                me_of(h.program, k),
                                seat.early,
                            );
                            held_fit[k] = Some((h.program, v, f));
                            (kept[k].worth, kept[k].ver) = (h.base + f, v);
                            f
                        }
                    };
                    // Against a scholarship here, the walk-on place or the
                    // junior college he holds costs him the scholarship he
                    // would turn down.
                    h.base + f - place_given_up(seat.pos, (&programs[h.program], h.walk_on), (prog, walk_on))
                });
                // The money that tops every other offer counts once more (F3):
                // each of the two against the best money of the other schools
                // recruiting him and against each other's, read fresh at every
                // comparison (a raise can take the lead from the one he holds).
                let held_at = held[k].map(|h| (h.program, held_offer[k]));
                let leads = |mine: f64| {
                    let rival = held_at.map_or(0.0, |h| h.1);
                    (
                        top_money(seat.lead, mine, fields[k].other(j).max(rival)),
                        held_at.map_or(0.0, |h| top_money(seat.lead, h.1, fields[k].other(h.0).max(mine))),
                    )
                };
                let (lead, held_lead) = leads(offer);
                u += lead;
                let mut held_u = held_u.map(|hu| hu + held_lead);
                // Bidding (note 13; the new NIL scheme, item 5): a school that
                // wants him near the top of its board raises its offer to beat
                // the one he holds, as far as its own top bid, and pays what
                // wins him: the least that does.
                if let Some(hu) = held_u
                    && hu >= u
                    && !walk_on
                    && fx.top > gross
                {
                    let p = &w.people[who];
                    let wants = p.family.decider_wants;
                    let top = fx.top;
                    let hu0 = hu - held_lead;
                    let room = open_at(j, k);
                    let close = near(j, k);
                    let at = |g: f64| -> (f64, f64, f64) {
                        let raised = weigh(j, k, g);
                        let (raised_lead, held_then) = leads(raised);
                        let ru = utility_near(
                            close,
                            &pool_fits[k],
                            p,
                            &wants,
                            prog,
                            year,
                            raised,
                            1.0 - rank,
                            room,
                            home_w[k],
                        ) + fx.ties
                            + fit
                            + raised_lead;
                        (ru, hu0 + held_then, raised)
                    };
                    let (ru, hu_then, raised) = at(top);
                    if ru > hu_then {
                        let (mut lo, mut hi) = (gross, top);
                        let mut best = (ru, hu_then, raised, top);
                        for _ in 0..8 {
                            let mid = 0.5 * (lo + hi);
                            let (ru, hu_then, raised) = at(mid);
                            if ru > hu_then {
                                best = (ru, hu_then, raised, mid);
                                hi = mid;
                            } else {
                                lo = mid;
                            }
                        }
                        u = best.0;
                        held_u = Some(best.1);
                        offer = best.2;
                        gross = best.3;
                    }
                }
                // A walk-on place or a junior college set against the
                // scholarship he holds costs him that scholarship.
                let given_up = held[k]
                    .map_or(0.0, |h| place_given_up(seat.pos, (prog, walk_on), (&programs[h.program], h.walk_on)));
                // His own school came to him with a scholarship (J16): from
                // here, going elsewhere is his choice, a flip.
                if !walk_on && word_to[k] == Some(j as u32) {
                    own_offer[k] = true;
                }
                // Staffs don't waste an offer on a kid already holding a far better one.
                if held_u.is_some_and(|hu| hu > u - given_up + 0.15) {
                    continue;
                }
                offers[k].push(j);
                if terms[k] {
                    let ties = fx.ties - hold(j, k);
                    let standing = if walk_on { 0.0 } else { 1.0 - rank };
                    stood[k].push(Stood { program: j, money: offer, standing, walk_on, ties, theirs: theirs(j, k) });
                }
                // A junior college man with a season left sets it against going
                // back for it: his scholarship there against a walk-on place,
                // a Division I scholarship against the season.
                if let (Some(road), p) = (&roads[k], &w.people[who])
                    && let Some(c) = p.college
                {
                    let (his, theirs) = ((&programs[c], p.walk_on), (prog, walk_on));
                    let costs = |takes, over| place_given_up(seat.pos, takes, over);
                    let after = super::eligibility::seasons_after(p, prog.division, sign_year - 1).saturating_sub(1);
                    if !road.takes(prog.division, u - costs(theirs, his), costs(his, theirs), after) {
                        continue;
                    }
                }
                if held_u.is_some_and(|hu| hu >= u - given_up) {
                    continue;
                }
                let (pos, overall) = (seat.pos, overall_of[k]);
                if let Some(h) = held[k] {
                    // He trades up: his old program's spot opens again.
                    let c = h.program;
                    view.leave(c, pos, who);
                    if h.walk_on {
                        taken_walk_on[c] -= 1;
                    } else {
                        taken[c] -= 1;
                    }
                    taken_at[c][h.pos][h.walk_on as usize] -= 1;
                    if h.special {
                        special_taken[c] -= 1;
                    }
                }
                // What he holds is kept without the top offer's lift, which
                // is read again against each later offer.
                let lead = leads(offer).0;
                held[k] = Some(Held { program: j, base: u - fit - lead, special, walk_on, pos: i });
                // His commitment is news: the next recruit at his position sees
                // him in this room (11.2). He counts as a recruit two years on,
                // the way each recruit judges himself.
                view.join(j, pos, who, overall + 4.0, 0, read_of[k], 3);
                // He is no rival of his own, so his room there is the one he
                // just read.
                let (ver, base) = (view.ver[j][pos.index()], u - fit - lead);
                held_fit[k] = Some((j, ver, fit));
                kept[k] = Kept {
                    worth: base + fit,
                    least: base + view.fit_ends(j, pos, &seat.wants, seat.early).0 - 1e-9,
                    program: j as u32,
                    ver,
                    pos: pos.index() as u8,
                    light: walk_on || prog.division == Division::JUCO,
                    walk_on,
                };
                held_offer[k] = offer;
                held_gross[k] = gross;
                held_term[k] = Some((j, if walk_on { 1 } else { term_of(j, k, gross).0 }));
                if walk_on {
                    taken_walk_on[j] += 1;
                } else {
                    taken[j] += 1;
                }
                taken_at[j][i][walk_on as usize] += 1;
                special_taken[j] += special as u32;
            }
        }
    }
    dbg_lap("offers");
    // The offers a staff could put a day on this week (exploding offers),
    // read here on its own board: who is behind him, and how many places
    // are left at the spot that no commitment holds.
    let datable: Vec<super::deadlines::staffs::Row> = if summer && super::deadlines::often() > 0.0 {
        let mut held_at = vec![[0usize; POSITION_COUNT]; pn];
        for r in &pool {
            let p = &w.people[r.person];
            if let Some((c, _, false)) = p.cal.commit {
                held_at[c][p.player.position.index()] += 1;
            }
        }
        let yours = fo::program(w);
        (0..pn)
            .into_par_iter()
            .filter(|&j| yours != Some(j) && programs[j].head_coach.is_some())
            .flat_map_iter(|j| {
                let (boards, cursor, held, pool, offers) = (&boards, &cursor, &held, &pool, &offers);
                let (plans, held_at, fixed, bid_top, w) = (&plans, &held_at, &fixed, &bid_top, &*w);
                Position::ALL.into_iter().filter(|x| !x.is_specialist()).flat_map(move |pos| {
                    let i = pos.index();
                    let board = &boards[j][i];
                    let left = plans[j].scholarship[i].saturating_sub(held_at[j][i]);
                    let open = |k: usize| w.people[pool[k].person].cal.commit.is_none();
                    (0..cursor[j][i].min(board.len())).filter_map(move |r| {
                        let (k, eval) = (board[r].k(), board[r].eval);
                        if !open(k) || pool[k].juco_mover || !offers[k].contains(&j) {
                            return None;
                        }
                        let next = board[r + 1..]
                            .iter()
                            .find(|e| open(e.k()))
                            .map(|e| (pool[e.k()].person, (eval - e.eval) / all_mean_sd.1));
                        // Near the top of its board, with clearly more to
                        // give than it is offering.
                        let raise = (r as f64) < 0.3 * board.len() as f64
                            && super::ncaa::nil_era(year)
                            && fixed[j][i].get(r).is_some_and(|f| {
                                let more = bid_top(j, k) - f.gross;
                                more > (0.15 * f.gross).max(super::deadlines::staffs::RAISE_LEAST)
                            });
                        (left > 0 || raise).then_some(super::deadlines::staffs::Row {
                            prog: j,
                            person: pool[k].person,
                            left,
                            next,
                            holds: held[k].is_some_and(|h| h.program == j && !h.walk_on),
                            raise,
                        })
                    })
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    drop(fixed);
    // A committed recruit his own school never offered a scholarship this
    // stage (hands-on J16): its places ran out above him on its board (a
    // walk-on place it offered is not his), so the class has no place for
    // him. Read before the scramble below places him.
    let unreached: Vec<bool> = (0..pool.len())
        .map(|k| {
            let p = &w.people[pool[k].person];
            p.cal.commit.is_some_and(|c| !own_offer[k] && !held[k].is_some_and(|h| h.program == c.0))
        })
        .collect();
    // The commitments whose place an AI staff would sooner give a better
    // recruit at the spot who wants to come (`outgrown`), by person: read
    // here, on the staff's own boards, told below.
    let outgrown: Vec<(usize, usize, usize)> = if summer {
        (0..pn)
            .into_par_iter()
            .filter(|&j| Some(j) != mj && programs[j].head_coach.is_some())
            .flat_map_iter(|j| {
                let (boards, cursor, held, pool, seats) = (&boards, &cursor, &held, &pool, &seats);
                let (taken_at, plans, fields, held_offer) = (&taken_at, &plans, &fields, &held_offer);
                let (view, me_of, fixed_at, w) = (&view, &me_of, &fixed_at, &*w);
                Position::ALL.into_iter().filter(|x| !x.is_specialist()).filter_map(move |pos| {
                    let i = pos.index();
                    let ours = |k: usize| w.people[pool[k].person].cal.commit.is_some_and(|c| c.0 == j && !c.2);
                    // Only a full spot costs somebody his place.
                    if taken_at[j][i][0] < plans[j].scholarship[i] {
                        return None;
                    }
                    let hold = super::portal_room::MOST_WORD * all_mean_sd.1;
                    let last = boards[j][i]
                        .iter()
                        .filter(|e| ours(e.k()) && held[e.k()].is_some_and(|h| h.program == j))
                        .min_by(|a, b| a.eval.same_cmp(&b.eval).then(a.kid.cmp(&b.kid)))?;
                    let grade = last.eval - hold;
                    let kid = pool[last.k()].person;
                    // The next few on the board nobody had a place to offer.
                    let from = cursor[j][i];
                    let better = (from..boards[j][i].len().min(from + UPGRADE_LOOK)).find(|&r| {
                        let (k, eval) = (boards[j][i][r].k(), boards[j][i][r].eval);
                        if ours(k) || !super::portal_room::clear_upgrade(w, j, eval - grade) {
                            return false;
                        }
                        // He would come: what this school offers him beats
                        // what he holds, a commitment's hold included.
                        let (fx, seat) = (fixed_at(j, i, r), &seats[k]);
                        let who = pool[k].person;
                        let room =
                            |at: usize| view.recruit_fit(at, who, seat.pos, &seat.wants, me_of(at, k), seat.early);
                        let here = fx.scholarship
                            + room(j)
                            + top_money(seat.lead, fx.offer, fields[k].other(j).max(held_offer[k]));
                        held[k].is_none_or(|h| {
                            let lead = top_money(seat.lead, held_offer[k], fields[k].other(h.program).max(fx.offer));
                            here > h.base + room(h.program) + lead
                        })
                    })?;
                    let (k, eval) = (boards[j][i][better].k(), boards[j][i][better].eval);
                    let who = pool[k].person;
                    super::portal_room::moves_on(w, j, kid, who, eval - grade).then_some((j, kid, who))
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    // A recruit whose commitment fell through on signing day (his school's
    // spots at his position ran out) still signs where there is room, as
    // real decommitted recruits nearly always do: of the programs that have
    // him on their boards and a place left, the one he likes best, with no
    // NIL money this late. A scholarship needs a slot in the class and his
    // position no more than two over the plan (a specialist follows the
    // plan exactly). Otherwise he walks on, at a walk-on place the plan
    // keeps at his position or at any place his position still has on the
    // roster: a scholarship limit leaves walk-ons outside it, so he needs
    // only room at his position (a real squad's depth there), while the
    // House era's roster limit needs a place under it too. By February the
    // matching has used the slots, and the plan keeps walk-on places for
    // specialists only, so those alone placed almost no one. The best
    // recruits choose first (proposed, not confirmed).
    let mut scrambled = vec![false; pool.len()];
    if stage == SignStage::Final {
        let mut dropped: Vec<usize> =
            (0..pool.len()).filter(|&k| held[k].is_none() && w.people[pool[k].person].cal.commit.is_some()).collect();
        // Per dropped recruit: (program, special admit, share down its board).
        let mut listed: Vec<Vec<(usize, bool, f64)>> = vec![Vec::new(); pool.len()];
        let mut is_dropped = vec![false; pool.len()];
        for &k in &dropped {
            is_dropped[k] = true;
        }
        if !dropped.is_empty() {
            for (j, by_pos) in boards.iter().enumerate() {
                for board in by_pos {
                    for (r, e) in board.iter().enumerate() {
                        if is_dropped[e.k()] {
                            listed[e.k()].push((j, e.special, r as f64 / board.len() as f64));
                        }
                    }
                }
            }
        }
        dropped.sort_by(|&a, &b| pool[b].film.same_cmp(&pool[a].film).then(a.cmp(&b)));
        for k in dropped {
            let who = pool[k].person;
            let p = &w.people[who];
            let wants = p.family.decider_wants;
            let pos = p.player.position;
            let i = pos.index();
            let mut options: Vec<(f64, usize, bool, bool)> = Vec::new();
            for &(j, special, share) in &listed[k] {
                let plan = &plans[j];
                if special && special_taken[j] >= programs[j].special_admits {
                    continue;
                }
                let scholarship = if pos.is_specialist() {
                    taken[j] < plan.slots && taken_at[j][i][0] < plan.scholarship[i]
                } else {
                    // A 5-star's two places over the class, over what is left of the plan.
                    let over = if elite(j, k) { over_class(j) } else { 0 };
                    taken[j] < plan.slots + over && taken_at[j][i][0] < over_cap(j, i)
                };
                let walk_on = !scholarship;
                if walk_on && (!walks_on(j, k) || !plan.late_walk_on(i, [taken[j], taken_walk_on[j]], taken_at[j][i])) {
                    continue;
                }
                let standing = if walk_on { 0.0 } else { 1.0 - share };
                let room = view.open(j, who, pos, me_of(j, k), horizon[k]);
                let u = utility_near(
                    near(j, k),
                    &pool_fits[k],
                    p,
                    &wants,
                    &programs[j],
                    year,
                    0.0,
                    standing,
                    room,
                    home_w[k],
                ) + relationship(j, k)
                    + feel(j, k)
                    - if walk_on { walk_on_cost(p, &programs[j], year + 1) } else { 0.0 };
                options.push((u, j, walk_on, special));
            }
            // A walk-on place costs him the best scholarship he turns down
            // for it, and a junior college the best from Division I.
            let turned_down = |d1: bool| {
                options
                    .iter()
                    .filter(|o| !o.2 && (!d1 || matches!(programs[o.1].division, Division::FBS | Division::FCS)))
                    .max_by(|a, b| a.0.same_cmp(&b.0))
                    .map(|o| o.1)
            };
            let over = [turned_down(false), turned_down(true)];
            let mut best: Option<(f64, f64, usize, bool, bool)> = None;
            for &(u, j, walk_on, special) in &options {
                let given_up = over[!walk_on as usize]
                    .map_or(0.0, |s| place_given_up(pos, (&programs[j], walk_on), (&programs[s], false)));
                if best.is_none_or(|b| u - given_up > b.0) {
                    best = Some((u - given_up, u, j, walk_on, special));
                }
            }
            let Some((_, u, j, walk_on, special)) = best else { continue };
            held[k] = Some(Held { program: j, base: u, special, walk_on, pos: i });
            offers[k].push(j);
            if terms[k] {
                let share = listed[k].iter().find(|x| x.0 == j).map_or(1.0, |x| x.2);
                let standing = if walk_on { 0.0 } else { 1.0 - share };
                let ties = relationship(j, k) + feel(j, k);
                stood[k].push(Stood { program: j, money: 0.0, standing, walk_on, ties, theirs: theirs(j, k) });
            }
            scrambled[k] = true;
            held_term[k] = None;
            view.join(j, pos, who, p.player.overall() + 4.0, 0, read_of[k], 3);
            if walk_on {
                taken_walk_on[j] += 1;
            } else {
                taken[j] += 1;
            }
            taken_at[j][i][walk_on as usize] += 1;
            special_taken[j] += special as u32;
        }
    }
    // Preferred walk-ons from home (trial 8 finding 5). Walk-on offers go
    // down the same boards as scholarships, from the top, and the top of a
    // Division I board holds recruits with scholarships, who since trial 7's
    // fix 4 turn a walk-on place down. The boards hold only the recruits a
    // staff sees (rated ones, the top quarter of the class on film, and
    // its own commitments), so they ran out before reaching the local
    // unrated kids who make up most real walk-ons, and the places stayed
    // empty (FBS rosters at 82 of 105). So in the final period each
    // Division I staff with planned walk-on places still open offers them
    // to the best unsigned unrated and 2-star seniors from its own state,
    // by film, who meet the NCAA floor and its own admissions bar, until
    // its plan is met. A kid with nothing else takes it, as one with no
    // offer takes any; the walk-on cost is unchanged. Programs pick in
    // order of prestige, the order real kids weigh walk-on offers in
    // (proposed, not confirmed: Division I only, home state only).
    // Trial 9 finding 4: only kids holding nothing were asked, and by then
    // most local seniors held a Division II, III, NAIA or junior college
    // offer, so FBS rosters stayed at 80 (real near 105). A kid holding a
    // small-college place now weighs the walk-on place against it, the
    // scholarship he would give up included, as in the main signing, and
    // takes whichever he values more (the common preferred walk-on story).
    // The late signing days do the same for the places that open (lane B).
    if final_like {
        let division_one = |j: usize| matches!(programs[j].division, Division::FBS | Division::FCS);
        let mut by_state: Vec<Vec<usize>> = vec![Vec::new(); w.states.len()];
        for (k, r) in pool.iter().enumerate() {
            let p = &w.people[r.person];
            if held[k].is_none_or(|h| !division_one(h.program)) && !r.juco_mover && recruiting_stars(p) <= 2 {
                by_state[p.home_state].push(k);
            }
        }
        for list in by_state.iter_mut() {
            list.sort_by(|&a, &b| pool[b].film.same_cmp(&pool[a].film).then(a.cmp(&b)));
        }
        let mut order: Vec<usize> =
            (0..pn).filter(|&j| matches!(programs[j].division, Division::FBS | Division::FCS)).collect();
        order.sort_by(|&a, &b| programs[b].prestige.same_cmp(&programs[a].prestige).then(a.cmp(&b)));
        for j in order {
            let (prog, plan) = (&programs[j], &plans[j]);
            for &k in &by_state[prog.state] {
                if taken_walk_on[j] >= plan.walk_on_room {
                    break;
                }
                if held[k].is_some_and(|h| division_one(h.program)) {
                    continue;
                }
                let who = pool[k].person;
                let p = &w.people[who];
                let (pos, i) = (p.player.position, p.player.position.index());
                let elig = eligibility_gpa(pool[k].gpa, p.cal.test_score, sign_year);
                if ncaa_tier(prog.division, elig) == Eligibility::NonQualifier
                    || prog.admits(pool[k].gpa) != Admit::Clean
                    || !plan.walk_on_open(i, taken_walk_on[j], taken_at[j][i])
                {
                    continue;
                }
                let wants = p.family.decider_wants;
                let room = view.open(j, who, pos, me_of(j, k), horizon[k]);
                let u = utility_near(near(j, k), &pool_fits[k], p, &wants, prog, year, 0.0, 0.0, room, home_w[k])
                    + relationship(j, k)
                    + feel(j, k)
                    - walk_on_cost(p, prog, year + 1);
                if let Some(h) = held[k] {
                    let given_up = if h.walk_on { 0.0 } else { scholarship_given_up(pos, &programs[h.program]) };
                    // What he holds, with its money's lead if it tops his list (F3).
                    let lead = top_money(seats[k].lead, held_offer[k], fields[k].other(h.program));
                    if u - given_up <= h.base + lead {
                        continue;
                    }
                    // He takes the walk-on place: his small-college place opens.
                    let c = h.program;
                    view.leave(c, pos, who);
                    if h.walk_on {
                        taken_walk_on[c] -= 1;
                    } else {
                        taken[c] -= 1;
                    }
                    taken_at[c][h.pos][h.walk_on as usize] -= 1;
                    if h.special {
                        special_taken[c] -= 1;
                    }
                }
                held[k] = Some(Held { program: j, base: u, special: false, walk_on: true, pos: i });
                offers[k].push(j);
                if terms[k] {
                    let ties = relationship(j, k) + feel(j, k);
                    stood[k].push(Stood {
                        program: j,
                        money: 0.0,
                        standing: 0.0,
                        walk_on: true,
                        ties,
                        theirs: theirs(j, k),
                    });
                }
                view.join(j, pos, who, p.player.overall() + 4.0, 0, read_of[k], 3);
                taken_walk_on[j] += 1;
                taken_at[j][i][1] += 1;
            }
        }
    }

    dbg_lap("deferred acceptance");
    // Who some staff had on its board on signing day (lane B): the ones
    // nobody signed keep looking.
    let on_board: Vec<bool> = if stage == SignStage::Final {
        let mut v = vec![false; pool.len()];
        for b in boards.iter().flatten().flatten() {
            v[b.k()] = true;
        }
        v
    } else {
        Vec::new()
    };
    let mut late_pool = 0u32;
    // The offers your coordinator made where you left him the spot (lane 10).
    let coordinator_offers: Vec<u32> = match mj {
        Some(j) => coordinator
            .iter()
            .filter(|&&k| offers[k].contains(&j))
            .map(|&k| w.people[pool[k].person].player.id)
            .collect(),
        None => Vec::new(),
    };
    // A scholarship your coordinator first offered this morning is an offer,
    // not a signature: no real staff signs a stranger the day it offers him,
    // and you hadn't seen the name. It is on your board from today, he keeps
    // looking, and he can sign on the next signing day unless you pull it.
    // (Before 2026-12-25 he offered 18 and signed 10 of them that morning.)
    for &k in &first_offers {
        if held[k].is_some_and(|h| Some(h.program) == mj && !h.walk_on) {
            held[k] = None;
        }
    }
    if std::env::var("AFM_DEBUG").is_ok() {
        let mut by_div = [0usize; DIVISION_COUNT];
        for h in held.iter().flatten() {
            by_div[programs[h.program].division as usize] += 1;
        }
        let want: Vec<usize> = (0..4)
            .map(|d| {
                programs.iter().enumerate().filter(|(_, p)| p.division as usize == d).map(|(j, _)| plans[j].slots).sum()
            })
            .collect();
        let listed: usize = boards.iter().flatten().map(|l| l.len()).sum();
        eprintln!(
            "signing {sign_year}: pool {} interest {} listed {listed} offered down to {} signed {:?} slots {:?}",
            pool.len(),
            interest.len(),
            cursor.iter().flatten().sum::<usize>(),
            by_div,
            want
        );
    }
    dbg_lap("who offered whom");
    // --- Outcomes ---------------------------------------------------------------------
    // Only recruits whose time has come decide at this stage (T5.2): summer
    // committers commit; at the early period (or, before it, as January
    // enrollees) those who are ready sign with FBS and FCS programs; in
    // February everyone left decides.
    let esp_era = w.dates.early_signing.is_some() || stage == SignStage::Early;
    let mut decided: Vec<(usize, bool)> = Vec::new();
    // A summer week (thread "Make AI schools offer on real days"): the
    // ones whose own day falls this week, or has passed with nothing in
    // hand until now, commit to what they hold; the others when the school
    // they hold leads their race by their bar (the bar your own offers
    // clear, `front_office::college::hs_bar`) raised by how long they meant
    // to wait (`WAIT_WEEKS`). Those deciding already wait to announce.
    let pending: std::collections::HashSet<u32> =
        if summer || rating { w.announcements.iter().map(|a| a.2).collect() } else { Default::default() };
    let week_end = today.add(7);
    let mut by_bar: std::collections::HashSet<usize> = std::collections::HashSet::new();
    // The open ones whose day hasn't come: their race is read below.
    let mut racing: Vec<usize> = Vec::new();
    // The committed ones another school has won (T5.1): it beat the hold
    // of his commitment and his bar (`word_bar`) in the matching, so it has
    // a place for him.
    let mut switching: Vec<usize> = Vec::new();
    // Small colleges' own calendar (`small_college`): who gives one his word
    // between Division I's signing in December and February's, and who keeps
    // the place it has for him in February open until the spring.
    let (mut words, mut waiting) = (Vec::new(), Vec::new());
    for (k, r) in pool.iter().enumerate() {
        let p = &w.people[r.person];
        let timing = p.cal.commit_timing.unwrap_or(CommitTiming::Late);
        let division = held[k].map(|h| w.programs[h.program].division);
        let four_year = matches!(division, Some(Division::FBS | Division::FCS));
        let small = division.filter(|&d| super::small_college::late(d));
        // A high schooler with no word given and none on its way.
        let free = !r.juco_mover && p.cal.commit.is_none() && !pending.contains(&p.player.id);
        if rating
            && free
            && let Some(to) = small
            && word_day(w.options.seed, p, to).is_some()
        {
            words.push(k);
        }
        // A junior college man has a signing period of his own at midyear,
        // for Division I and II alike, and enrolls in January.
        let midyear = small.is_some() && r.juco_mover;
        let now = match stage {
            SignStage::Summer(_) => {
                // Junior colleges recruit only at the end, from what is
                // left (part D 9): nobody commits to one in summer.
                if let Some((c, since, walk_on)) = p.cal.commit
                    && since.days_to(today) >= NEW_WORD
                    && !pending.contains(&p.player.id)
                    && (own_offer[k] || walk_on)
                    && held[k].is_some_and(|h| {
                        h.program != c && !h.walk_on && w.programs[h.program].division != Division::JUCO
                    })
                {
                    switching.push(k);
                }
                let open = free && division.is_some_and(|d| d != Division::JUCO);
                let due = division.is_some_and(|to| word_day(w.options.seed, p, to).is_some_and(|d| d < week_end));
                if open && !due {
                    racing.push(k);
                }
                open && due
            }
            SignStage::Early => {
                timing <= CommitTiming::Early
                    && (four_year || midyear)
                    && waits_for_february(p, held[k].map(|h| &w.programs[h.program]), r.gpa, seed, year).is_none()
            }
            SignStage::JanuaryEnrollees => {
                timing <= CommitTiming::Early
                    && (midyear
                        || four_year
                            && key_uniform(seed ^ 0xEE, p.player.id as u64)
                                < early_enrollee_chance(
                                    sign_year,
                                    recruiting_stars(p),
                                    r.gpa,
                                    division.unwrap_or(Division::D2),
                                ))
            }
            // Your own offer he answers on signing day.
            SignStage::Final => {
                let waits = free
                    && held[k].is_some_and(|h| Some(h.program) != mj)
                    && small.is_some_and(|to| super::small_college::waits_for_spring(w.options.seed, p, to));
                if waits {
                    waiting.push(k);
                }
                !waits
            }
            // One a school kept a place for all spring answers on his own
            // Wednesday, as the others do.
            SignStage::Late(_) => last_day || late_norms.as_ref().is_some_and(|l| l.ready(p, today, seed)),
        };
        if !now {
            continue;
        }
        let early_enrollee = match stage {
            SignStage::JanuaryEnrollees => true,
            SignStage::Early => {
                r.juco_mover
                    || key_uniform(seed ^ 0xEE, p.player.id as u64)
                        < early_enrollee_chance(sign_year, recruiting_stars(p), r.gpa, division.unwrap_or(Division::D2))
            }
            _ => false,
        };
        decided.push((k, early_enrollee));
    }

    if std::env::var("AFM_DEBUG").is_ok() {
        let mut by_div = [0usize; DIVISION_COUNT];
        let mut held_div = [0usize; DIVISION_COUNT];
        let mut timing = [0usize; 3];
        for (k, _) in &decided {
            if let Some(h) = held[*k] {
                by_div[w.programs[h.program].division as usize] += 1;
            }
        }
        for (k, r) in pool.iter().enumerate() {
            if let Some(h) = held[k] {
                held_div[w.programs[h.program].division as usize] += 1;
            }
            match w.people[r.person].cal.commit_timing {
                Some(CommitTiming::Summer(_)) => timing[0] += 1,
                Some(CommitTiming::Early) => timing[1] += 1,
                _ => timing[2] += 1,
            }
        }
        eprintln!(
            "stage {stage:?} {sign_year}: decided by div {by_div:?}, held by div {held_div:?}, timing {timing:?}"
        );
    }
    // Who offered: the visits of the coming weeks go to these (T5).
    if !final_like {
        for (k, r) in pool.iter().enumerate() {
            // An offer with a day on it stands until that day.
            let mut list: Vec<usize> = Vec::new();
            if dated[k] {
                let of = w.deadlines.of(w.people[r.person].player.id);
                list.extend(of.iter().filter(|x| x.open() && Some(x.prog) != mj).map(|x| x.prog));
            }
            list.extend_from_slice(&offers[k]);
            // The schools that offered him early still have him (part B 34).
            for &(j, _) in &w.people[r.person].cal.early_offers {
                list.push(j);
            }
            let mut seen = std::collections::HashSet::new();
            list.retain(|j| seen.insert(*j));
            list.truncate(8);
            // A boy with no offer and nothing else in his calendar's rest
            // already reads as no offers: writing an empty list would make
            // that part for every rated boy (memory diet, `stored`).
            let p = &mut w.people[r.person];
            if !list.is_empty() || p.cal.more.stored().is_some() {
                p.cal.offers = list;
            }
        }
    }
    dbg_lap("who decides");
    w.kept.offers_reach = Some((sign_year, summer, cursor.iter().map(|x| x.map(|n| n as u32)).collect()));
    // The rest of a summer week's open recruits: one whose race the school
    // he holds leads by his bar, times 1 + the weeks to his decision day /
    // `WAIT_WEEKS`, commits there now: the race and the bar your own offers
    // are read by (`front_office::college::race_at`, `hs_bar`), read on all
    // cores.
    if summer && !racing.is_empty() {
        let wr: &World = w;
        let paid = PaidScope::open(wr);
        // (k, lead over his bar, weeks to his own day)
        let reads: Vec<(usize, f64, f64)> = racing
            .par_iter()
            .filter_map(|&k| {
                let i = pool[k].person;
                let j = held[k]?.program;
                let race = fo::college::race_at(wr, i);
                let lead = fo::portal::lead(&race, j, AI_ALONE)?;
                // Before he gives a small college his word he waits for
                // Division I, not for a visit to it, so his day on its
                // calendar counts in full (`small_college`).
                let to = wr.programs[j].division;
                let day = if super::small_college::late(to) {
                    Some(super::small_college::word(wr.options.seed, &wr.people[i], to).day())
                } else if visited_leader(&wr.people[i], &race) {
                    None
                } else {
                    super::scouting::services::decision_day(wr, i)
                };
                let weeks = day.map_or(0.0, |d| (today.days_to(d) as f64 / 7.0).max(0.0));
                Some((k, lead / fo::college::hs_bar(wr, i).max(1e-6), weeks))
            })
            .collect();
        drop(paid);
        let won: Vec<usize> = reads.iter().filter(|r| r.1 >= 1.0 + r.2 / WAIT_WEEKS).map(|r| r.0).collect();
        if std::env::var("AFM_DEBUG").is_ok() {
            eprintln!(
                "week {} {stage:?}: due {}, racing {}, leading {}, by bar {}",
                date_text(today),
                decided.len(),
                racing.len(),
                reads.len(),
                won.len()
            );
        }
        for k in won {
            by_bar.insert(k);
            decided.push((k, false));
        }
    }
    dbg_lap("races");
    // A recruit who changed his mind (T5.1) flips to a school he knows; one
    // that he has never seen he goes to see first, his recruitment open
    // again. One of yours you hear about before he goes
    // (`ground::race::leaving`): your call is the chance to hold him.
    let mut flips: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for k in switching {
        let (i, Some(h)) = (pool[k].person, held[k]) else { continue };
        let Some((c, ..)) = w.people[i].cal.commit else { continue };
        if Some(c) == mj && !super::ground::race::leaving(w, i, h.program, today) {
            continue;
        }
        if knows_campus(&w.high_schools, &w.people[i], &w.programs[h.program]) {
            flips.insert(k);
            decided.push((k, false));
        } else {
            reopen(w, i, h.program);
        }
    }
    // A school that moves on: before signing day a staff whose class has
    // run out of places for a commitment tells him in time, one week or
    // another (`tells_him`), and now and then one drops its last man at a
    // spot for a clearly better one who wants to come (`outgrown`). Yours
    // are your own to settle.
    if summer {
        for k in 0..pool.len() {
            let i = pool[k].person;
            let Some((c, _, walk_on)) = w.people[i].cal.commit else { continue };
            if !unreached[k] || walk_on || Some(c) == mj || !tells_him(w, c, &w.people[i]) {
                continue;
            }
            fo::class_places::no_place(w, i, c, today, fo::class_places::Told::InTime);
            decides_early(&mut w.people[i]);
        }
        for (j, kid, better) in outgrown {
            if w.people[kid].cal.commit.is_none_or(|c| c.0 != j) {
                continue;
            }
            let stars = recruiting_stars(&w.people[kid]);
            fo::class_places::no_place(w, kid, j, today, fo::class_places::Told::Better);
            decides_early(&mut w.people[kid]);
            let name = w.people[better].name.clone();
            w.people[kid].note(format!("The recruit it wanted in his place was {name}."));
            w.log.commits_outgrown += 1;
            fo::college::pull_story(w, j, stars);
        }
    }
    // A commitment without a place ends the morning he decides (J16): his
    // school's staff tells him its class has no place left, so he signs
    // where he does as a free recruit, never as a flip, and the news says
    // so. At the early period and the January enrollees' day that is a man
    // ready to sign elsewhere; in February everyone left. A walk-on place
    // at his own school (the scramble's) keeps him. Your program's go to
    // your desk: your recruiting coordinator told them (`after_stage`).
    // Yours were told this morning already, the men your board names
    // (`class_places::tell_the_last`); this reaches yours only when the
    // stage's own count differs from the board's.
    if matches!(stage, SignStage::Early | SignStage::JanuaryEnrollees | SignStage::Final) {
        let deciding: std::collections::HashSet<usize> = decided.iter().map(|x| x.0).collect();
        for k in 0..pool.len() {
            let i = pool[k].person;
            let Some((c, ..)) = w.people[i].cal.commit else { continue };
            if !unreached[k]
                || held[k].is_some_and(|h| h.program == c)
                || !(stage == SignStage::Final || deciding.contains(&k))
            {
                continue;
            }
            fo::class_places::no_place(w, i, c, today, fo::class_places::Told::SigningDay);
            if Some(c) == mj {
                told_here.push(w.people[i].player.id);
            }
        }
    }
    // Your commitments who don't sign today, and why: the page and the
    // evening's letter say it (`signing_day`).
    let mut held_off: Vec<(usize, fo::signing_day::Wait, Option<usize>)> = Vec::new();
    if let Some(j) = mj
        && matches!(stage, SignStage::Early | SignStage::Final)
    {
        use fo::signing_day::Wait;
        let deciding: std::collections::HashSet<usize> = decided.iter().map(|x| x.0).collect();
        for (k, r) in pool.iter().enumerate() {
            let p = &w.people[r.person];
            if p.cal.commit.is_none_or(|c| c.0 != j || c.2) {
                continue;
            }
            let signs = held[k].filter(|_| deciding.contains(&k));
            if signs.is_some() {
                continue;
            }
            let prog = Some(&w.programs[held[k].map_or(j, |h| h.program)]);
            let wait = if stage == SignStage::Final {
                Wait::LeftOver
            } else if !r.juco_mover && super::small_college::signs_from_february(w.programs[j].division) {
                Wait::Level
            } else if p.cal.commit_timing.unwrap_or(CommitTiming::Late) > CommitTiming::Early {
                Wait::February
            } else {
                waits_for_february(p, prog, r.gpa, seed, year).unwrap_or(Wait::LeftOver)
            };
            held_off.push((r.person, wait, held[k].map(|h| h.program).filter(|&x| x != j)));
        }
    }
    // Whose choice each signing is, read on the offers and the rooms as they
    // stand before anyone signs.
    let steered_to: std::collections::HashSet<usize> = decided
        .par_iter()
        .filter(|x| guided[x.0])
        .filter_map(|&(k, _)| {
            let j = held[k]?.program;
            let who = pool[k].person;
            // Read again here: the world has moved since `me_of` and `open_at`.
            let me = |j: usize| {
                if w.people[who].stage == Stage::College { super::spot_room::me(w, who, j) } else { me_hs[k] }
            };
            let room = |j: usize| start.open(j, who, w.people[who].player.position, me(j), horizon[k]);
            let offers = Offers {
                w,
                view: &view,
                i: who,
                fits: &pool_fits[k],
                home: home_w[k],
                field: &fields[k],
                year,
                list: &stood[k],
                room: &room,
                me: &me,
            };
            offers.chosen_for_him(j).then_some(k)
        })
        .collect();
    #[cfg(feature = "debug")]
    if !summer && crate::debug::family_wanted() {
        let rows = decided.par_iter().filter_map(|&(k, _)| {
            let j = held[k]?.program;
            let i = pool[k].person;
            let p = &w.people[i];
            let me = |j: usize| if p.stage == Stage::College { super::spot_room::me(w, i, j) } else { me_hs[k] };
            let room = |j: usize| start.open(j, i, w.people[i].player.position, me(j), horizon[k]);
            let offers = Offers {
                w,
                view: &view,
                i,
                fits: &pool_fits[k],
                home: home_w[k],
                field: &fields[k],
                year,
                list: &stood[k],
                room: &room,
                me: &me,
            };
            let (his, theirs) = (offers.first(View::His)?, offers.first(View::Theirs)?);
            let apart = his.program != theirs.program;
            Some(crate::debug::FamilyRead {
                year,
                person: p.player.id,
                decider: p.family.decider,
                word: p.family.word,
                offers: stood[k].len(),
                apart,
                split: apart
                    && offers.edge(his, theirs, View::His) > super::family_say::SPLIT_GAP
                    && offers.edge(theirs, his, View::Theirs) > super::family_say::SPLIT_GAP,
                steered: steered_to.contains(&k),
                in_state: w.programs[j].state == p.home_state,
            })
        });
        crate::debug::capture_family(rows.collect());
    }
    // Between Division I's signing in December and February's the small
    // colleges hear from their recruits, each on a day of his own.
    for k in words {
        let Some(h) = held[k] else { continue };
        means_to_commit(w, seed, pool[k].person, h.program, h.walk_on, true);
    }
    // And in February some keep the place one has for them open until the
    // spring (`small_college::answers_in_spring`): still looking, with the
    // day's offers in hand, the one he likes best first.
    for k in waiting {
        let Some(h) = held[k] else { continue };
        let mut list = vec![h.program];
        for &j in &offers[k] {
            if !list.contains(&j) {
                list.push(j);
            }
        }
        list.truncate(8);
        let p = &mut w.people[pool[k].person];
        p.cal.offers = list;
        p.cal.late = true;
        late_pool += 1;
    }
    let month = today.month() as usize - 1;
    // Each program's multi-year money for the coming money years (item
    // 12), read when the first term is signed.
    let mut multi: Option<Vec<[f64; 4]>> = None;
    // The junior college men who turned your offer down for the season they
    // have left where they are.
    let mut went_back: Vec<usize> = Vec::new();
    for (k, early_enrollee) in decided {
        let r = pool[k];
        let i = r.person;
        if summer {
            // A verbal commitment: news, not a signature (T5.1). The mind is
            // made up this week.
            let Held { program: j, walk_on, .. } = held[k].unwrap();
            means_to_commit(w, seed, i, j, walk_on, !by_bar.contains(&k) && !flips.contains(&k));
            // A commitment he chose before his time signs at the first
            // signing day open to him, as one to your offer does.
            if by_bar.contains(&k) {
                let p = &mut w.people[i];
                if p.cal.commit_timing.is_none_or(|t| t > CommitTiming::Early) {
                    p.cal.commit_timing = Some(CommitTiming::Early);
                }
                w.log.bar_commits += 1;
            }
            continue;
        }
        let from_hs = w.school_name(w.people[i].hs).to_string();
        let committed = w.people[i].cal.commit.map(|c| c.0);
        // A commitment to a walk-on place never held a scholarship.
        let committed_on_scholarship = w.people[i].cal.commit.is_some_and(|c| !c.2);
        match held[k] {
            Some(Held { program: j, special, walk_on, .. }) => {
                let prog_name = w.program_name(j).to_string();
                let division = w.programs[j].division;
                // The offers he had, biggest names first: this stage's, the
                // ones still standing from before and the early ones (trial 7
                // finding 15: a recruit long committed drew no new offers at
                // signing, so his card listed none).
                let earlier = &w.people[i].cal;
                let mut offer_list: Vec<usize> = offers[k]
                    .iter()
                    .copied()
                    .chain(earlier.offers.iter().copied())
                    .chain(earlier.early_offers.iter().map(|o| o.0))
                    .collect();
                offer_list.sort_unstable();
                offer_list.dedup();
                offer_list.sort_by(|&a, &b| {
                    (w.programs[b].prestige + 0.3 * level_value(w.programs[b].division))
                        .same_cmp(&(w.programs[a].prestige + 0.3 * level_value(w.programs[a].division)))
                        .then(a.cmp(&b))
                });
                let offer_names: Vec<String> = offer_list.iter().map(|&o| w.program_name(o).to_string()).collect();
                let steered = steered_to.contains(&k);
                if w.recording && !r.juco_mover && !walk_on && division == Division::FBS {
                    w.fbs_signees_by_state[w.people[i].home_state] += 1;
                    if w.people[i].stars == 5 && !w.people[i].player.position.is_specialist() {
                        w.recruiting_log.five_stars.push((sign_year, j));
                    }
                }
                if late_day {
                    // A late signing (lane B): its own count, walk-ons included.
                    w.log.signed_after[division as usize][r.juco_mover as usize] += 1;
                } else if stage == SignStage::Final {
                    w.log.signed_late += 1;
                } else {
                    w.log.signed_early += 1;
                }
                // Walk-ons sign no letter or scholarship agreement.
                if !walk_on && !late_day {
                    w.log.signed_by_division[division as usize][(stage == SignStage::Final) as usize] += 1;
                }
                if committed.is_none() && !late_day {
                    w.log.commits += 1;
                    w.log.commits_by_month[month] += 1;
                }
                if scrambled[k] && walk_on && committed == Some(j) && committed_on_scholarship {
                    w.people[i].note(format!(
                        "{prog_name} ran out of scholarships for him on signing day; he walked on there instead."
                    ));
                }
                if let Some(c) = committed
                    && c != j
                {
                    w.log.flips += 1;
                    w.log.blue_broken += (recruiting_stars(&w.people[i]) >= 4) as u32;
                    let from = w.program_name(c).to_string();
                    let age = w.people[i].row_age();
                    let text = if scrambled[k] {
                        format!(
                            "His commitment to {from} fell through on signing day at {age}; {prog_name} had room for him."
                        )
                    } else {
                        format!("Flipped his commitment from {from} to {prog_name} at {age}.")
                    };
                    w.people[i].note(text);
                    let hype = super::following::commit_news(w, i);
                    if w.people[i].stars >= 4 || hype.is_some() {
                        let name = super::following::news_name(w, i);
                        let mut text = if scrambled[k] {
                            format!("{name} signs with {prog_name} after his commitment to {from} fell through.")
                        } else {
                            format!("{name} flips from {from} to {prog_name}.")
                        };
                        if hype.is_some() {
                            let n = w.people[i].followers;
                            text.push_str(&format!(" He has {}.", super::following::followers_words(n)));
                        }
                        let loud = Loudness::Medium.max(hype.unwrap_or(Loudness::Medium));
                        let id = w.people[i].player.id;
                        let name = w.people[i].name.clone();
                        w.calendar.post(
                            Event::new(today, CalLevel::Recruiting, Kind::Commitment, loud, text)
                                .program(j)
                                .person(id, &name)
                                .school_link(j, &prog_name),
                        );
                    }
                }
                // A signature where he wasn't committed is his commitment:
                // it lifts the program's brand exposure (GR44).
                if committed != Some(j) {
                    super::following::committed_in(&mut w.following, &w.people[i], j, today);
                }
                // His reasons as he chose: before the signature's own hold
                // is on him (minor bug 118: read after it, the +10 that
                // marks a signed recruit as settled sat in "his ties").
                let why = w.logging().then(|| super::wlog::why::choice(w, i, j, "signed", walk_on));
                // NIL Go reviews the third party's part of his deal (B18;
                // the new NIL scheme, items 10 and 11).
                if Some(j) != mj && super::ncaa::two_pots(today) && held_gross[k] > 0.0 {
                    let prog = &w.programs[j];
                    let b = prog.collective.budget;
                    let s = if b > 0.0 { (super::ncaa::school_pot(prog, today) / b).clamp(0.0, 1.0) } else { 0.0 };
                    let coll = held_gross[k] * (1.0 - s);
                    let top = go_top_recruit(w, j, &w.people[i]);
                    let room = super::ncaa::share_room(prog, super::nil_bid::deal_year(today), &w.changes);
                    let r = super::nil_bid::review(today, coll, top, room, go_free == Some(j));
                    super::nil_bid::count_in(&mut w.log, coll, &r);
                    super::nil_bid::moved_in(w, j, r.moved);
                    // Who still wants the refused part paid (`infractions::refused`).
                    super::infractions::refused::keep(w, i, j, coll, &r, super::infractions::Gain::Signed, false);
                }
                // What his deal and his family did (infractions lane IF2):
                // an NIL inducement in 2021-25, a family's ask for money.
                if Some(j) != mj {
                    super::infractions::acts::signed(w, i, j, held_gross[k]);
                }
                // What he weighed was his money times its term (item 12);
                // what he is paid a year is the money. Later budgets are
                // bound: a term that would carry the school's multi-year
                // money past its bound is cut short.
                let offered = held_term[k].filter(|t| t.0 == j && !walk_on).map_or(1, |t| t.1);
                // Your promise weighed your own term (`fo::college::stage_board`).
                let weighed_term =
                    if Some(j) == mj { fo::college::promise_years(w, w.people[i].player.id) } else { offered };
                let nil =
                    held_offer[k] / super::nil_bid::term_weight(super::nil_bid::guarantee(&w.people[i]), weighed_term);
                let deal_year = super::nil_bid::deal_year(today);
                let term = if offered >= 2 && Some(j) != mj && nil > 0.0 && super::ncaa::nil_era(year) {
                    let m = multi.get_or_insert_with(|| super::nil_bid::committed(w, deal_year));
                    let t = super::nil_bid::bound_term(w.programs[j].collective.budget, &m[j], nil, offered);
                    if t >= 2 {
                        for y in m[j].iter_mut().take(t as usize) {
                            *y += nil;
                        }
                        w.log.nil_multi += 1;
                        w.log.nil_multi_stars[recruiting_stars(&w.people[i]).min(5) as usize] += 1;
                        w.log.nil_multi_money += nil * t as f64;
                    } else {
                        w.log.nil_multi_bound += 1;
                    }
                    t
                } else {
                    1
                };
                // Your term on your numbers (item 12): what he signed for
                // stays on your desk; the term goes on his file.
                let yours = if Some(j) == mj && !walk_on { fo::college::signee_term(w, j, i) } else { None };
                if yours.is_some() {
                    w.log.nil_multi += 1;
                }
                // He signs today (`cal.signed` below): the inbox's list.
                w.kept.note_day(today, i);
                w.kept.note_signed(i, j);
                // Why it wasn't you, before his letter closes his race.
                fo::signing_day::chose(w, i, j);
                let p = &mut w.people[i];
                if let Some((t, amount)) = yours {
                    p.cal.nil_deal = Some(super::nil_bid::NilDeal {
                        year: deal_year,
                        amount,
                        kind: super::nil_bid::DealKind::Signed,
                        through: deal_year + t as i32 - 1,
                    });
                }
                p.walk_on = walk_on;
                let step = match (r.juco_mover, division) {
                    (true, Division::JUCO) => Step::Sideways,
                    (true, _) => Step::Up,
                    (false, Division::FBS) => Step::HsToFbs,
                    (false, Division::FCS) => Step::HsToFcs,
                    (false, _) => Step::HsToSmallCollege,
                };
                p.pending_dip = Some(World::adjustment(p, step));
                let age = p.row_age();
                let pos = p.player.position;
                let services = match (p.stars, pos.is_specialist()) {
                    (0, false) => "an unranked recruit".to_string(),
                    (0, true) => format!("an unranked {}", pos.name()),
                    (s, false) => format!("a {s}-star"),
                    (s, true) => format!("a {s}-star {}", pos.name()),
                };
                // A specialist's camp stars are the kicking and snapping camps'
                // own (fix list 1.5), named only when they differ from the services'.
                let stars = match p.camp_stars {
                    c if c > 0 && c != p.stars && pos.is_specialist() => {
                        format!("{services} (a {c}-star by the specialist camps)")
                    }
                    _ => services,
                };
                let late_when = format!(" in {}, after signing day", crate::calendar::month_name(today.month()));
                let when = match stage {
                    SignStage::Early => " in the early signing period",
                    SignStage::JanuaryEnrollees => " as a January enrollee",
                    SignStage::Late(_) => late_when.as_str(),
                    _ if esp_era => " on February signing day",
                    _ => "",
                };
                if r.juco_mover {
                    p.note(format!(
                        "At {age} his JUCO film earned a move up to {prog_name} ({}){when}.",
                        division.name()
                    ));
                } else {
                    let gpa = p.bg.gpa;
                    p.gpa_at_signing = Some(gpa);
                    if walk_on {
                        p.note(format!(
                            "Walked on at {prog_name} ({}) at {age} as {stars} out of {from_hs}: a roster spot without a scholarship (core GPA {gpa:.2}).",
                            division.name()
                        ));
                    } else {
                        p.note(format!(
                            "Signed with {prog_name} ({}) at {age} as {stars} out of {from_hs}{when} (core GPA {gpa:.2}).",
                            division.name()
                        ));
                    }
                    // What he signed for is his deal for his first money year
                    // (the new NIL scheme, item 5), and with a term the years
                    // after it (item 12). Yours are on your desk.
                    if Some(j) != mj && nil > 0.0 && super::ncaa::nil_era(year) {
                        p.cal.nil_deal = Some(super::nil_bid::NilDeal {
                            year: deal_year,
                            amount: nil,
                            kind: super::nil_bid::DealKind::Signed,
                            through: if term >= 2 { deal_year + term as i32 - 1 } else { 0 },
                        });
                    }
                    if nil >= 10_000.0 && super::ncaa::nil_era(year) {
                        if w.recording {
                            w.programs[j].era.offers.push((year, p.player.position, p.stars, nil));
                        }
                        let amount = crate::numbers::money(nil);
                        let why = if reach[j] { " in a big reach by a rising program" } else { "" };
                        let years = if term >= 2 {
                            format!(", guaranteed for {term} years (half the rest owed if he transfers)")
                        } else {
                            String::new()
                        };
                        p.note(format!("His NIL deal there: about {amount} a year{years}{why}."));
                    }
                    if offer_names.len() > 1 {
                        let n = offer_names.len();
                        let top: Vec<&str> = offer_names.iter().take(4).map(String::as_str).collect();
                        p.note(format!("He had {n} offers, the biggest from {}.", top.join(", ")));
                    }
                    p.college_seasons = 0;
                    p.redshirt_used = false;
                    match ncaa_tier(division, eligibility_gpa(gpa, p.cal.test_score, sign_year)) {
                        Eligibility::AcademicRedshirt if division != Division::JUCO => {
                            p.academic_redshirt = true;
                            p.note("He signed as an academic redshirt: on scholarship and practicing, but he can't play in his first year.");
                        }
                        _ => {}
                    }
                    if division == Division::JUCO && gpa < 2.0 {
                        p.note(format!(
                            "His core GPA ({gpa:.2}) was under the NCAA's 2.0 floor, so Division I and II schools couldn't take him."
                        ));
                    }
                    if special {
                        p.note(format!(
                            "{prog_name} used one of its few special admissions on him: his grades were below the school's bar, but trending up."
                        ));
                    }
                }
                if division == Division::JUCO {
                    p.juco = true;
                }
                if steered {
                    p.steered = true;
                    // Named for the school: a JUCO player who moves up signs
                    // again (minor bug 116: the line repeated word for word).
                    let whose = match p.family.decider {
                        Decider::Parent => "a parent's choice",
                        Decider::Grandparent => "his grandparents' choice",
                        Decider::Handler => "the choice of a handler close to the family",
                        Decider::Himself => "someone else's choice",
                    };
                    p.note_again(format!("{prog_name} was more {whose} than his own."), || {
                        format!("{prog_name} was again more {whose} than his own.")
                    });
                }
                let flipped = p.cal.commit.is_some_and(|c| c.0 != j);
                let committed = p.cal.commit.filter(|c| c.0 == j).map(|c| c.1);
                let blue_summer = (!r.juco_mover && recruiting_stars(p) >= 4 && !p.player.position.is_specialist())
                    .then(|| committed.is_some_and(|d| d < Date::ymd(year, 9, 1)));
                p.cal.signed =
                    Some(super::Signed { program: j, walk_on, date: today, early_enrollee, flipped, committed });
                p.cal.commit = None;
                p.cal.late = false;
                // His high school coach gets the credit for sending him up.
                let (hs, group) = (p.hs, super::coach::Group::of(p.player.position));
                let up = match w.programs[j].division {
                    Division::FBS => 1.0,
                    Division::FCS => 0.5,
                    _ => 0.25,
                };
                if w.recording
                    && !r.juco_mover
                    && let Some(c) = w.high_schools[hs].coach
                {
                    w.coaches[c].units[group as usize].moved_up += up;
                }
                if let Some(why) = why {
                    w.log_why(why);
                }
                if let Some(summer) = blue_summer {
                    w.log.blue_signed += 1;
                    w.log.blue_signed_summer += summer as u32;
                }
                let (stars_n, name) = (w.people[i].stars, w.people[i].name.clone());
                if stars_n >= 4 && !r.juco_mover {
                    let text = format!("{stars_n}-star {} {name} signs with {prog_name}.", w.people[i].player.position);
                    let loud = if stars_n == 5 { Loudness::Medium } else { Loudness::Small };
                    let id = w.people[i].player.id;
                    w.calendar.post(
                        Event::new(today, CalLevel::Recruiting, Kind::Signing, loud, text)
                            .program(j)
                            .person(id, &name)
                            .school_link(j, &prog_name),
                    );
                }
            }
            None => {
                // A late day that isn't the last: he keeps looking (lane B).
                if late_day && !last_day {
                    continue;
                }
                if committed.is_some() {
                    w.log.decommits += 1;
                    w.log.blue_broken += (recruiting_stars(&w.people[i]) >= 4) as u32;
                }
                let fell_through = committed.map(|c| w.program_name(c).to_string());
                // Unsigned on signing day with a staff that had him on its
                // board or offered: he keeps looking until summer
                // enrollment (lane B). A junior college player with a season
                // left there goes back for it.
                let finishing = !r.juco_mover || super::juco_road::finished(&w.people[i]);
                let offered = !offers[k].is_empty()
                    || !w.people[i].cal.offers.is_empty()
                    || !w.people[i].cal.early_offers.is_empty();
                if stage == SignStage::Final && finishing && keeps_looking(on_board[k], offered) {
                    let p = &mut w.people[i];
                    p.cal.commit = None;
                    p.cal.late = true;
                    if let Some(school) = &fell_through {
                        let age = p.row_age();
                        p.note(format!(
                            "His commitment to {school} fell through on signing day at {age}, and he kept looking for a place."
                        ));
                    }
                    late_pool += 1;
                    continue;
                }
                let p = &mut w.people[i];
                p.cal.commit = None;
                p.cal.late = false;
                if let Some(road) = &roads[k] {
                    let level = |&j: &usize| w.programs[j].division;
                    if finishing {
                        // The ones from before signing day too.
                        let had: Vec<Division> = offers[k].iter().chain(&p.cal.offers).map(level).collect();
                        p.stage = Stage::Done;
                        p.note(road.ended(had.into_iter()));
                    } else if let Some(c) = p.college {
                        let school = w.programs[c].name(w.options.names);
                        if let Some(line) = road.went_back(offers[k].iter().map(level), p.row_age(), school) {
                            p.note(line);
                            if mj.is_some_and(|j| offers[k].contains(&j)) {
                                went_back.push(i);
                            }
                        }
                    }
                    continue;
                }
                if p.stage == Stage::PrepSchool {
                    p.stage = Stage::Done;
                    p.note("A prep school year didn't bring an offer; he left football.");
                    continue;
                }
                // A kid with college film but bad grades can spend a year at prep school.
                let good = r.film >= all_mean_sd.0 + 2.2 * all_mean_sd.1;
                if good && p.bg.gpa < 2.3 && p.rng.chance(0.25 + 0.4 * p.bg.money) {
                    p.stage = Stage::PrepSchool;
                    prep_year(p, sign_year);
                    let age = p.row_age();
                    p.note(match &fell_through {
                        Some(school) => format!(
                            "His commitment to {school} fell through; at {age} he went to prep school for a year to fix his grades."
                        ),
                        None => format!("At {age} he went to prep school for a year to fix his grades."),
                    });
                } else {
                    p.stage = Stage::Done;
                    // A ranked recruit who never signs gets a reason (trial 1
                    // flag 5), and so does one whose commitment fell through.
                    if fell_through.is_some() || recruiting_stars(p) >= 3 {
                        let gpa = p.bg.gpa;
                        let why = if gpa < 2.0 {
                            format!(
                                "With a core GPA of {gpa:.2}, under the NCAA's 2.0 floor, no four-year school could take him, and no junior college place came through; he stopped playing."
                            )
                        } else if let Some(school) = &fell_through {
                            format!(
                                "His commitment to {school} fell through, and no other program had room for him; he stopped playing after high school."
                            )
                        } else if offers[k].is_empty() && p.cal.offers.is_empty() {
                            // (`cal.offers` holds the offers of the stage before.)
                            "No program offered him, and he stopped playing after high school.".to_string()
                        } else {
                            "None of his offers worked out, and he stopped playing after high school.".to_string()
                        };
                        p.note(why);
                    }
                }
            }
        }
    }
    if stage == SignStage::Final || last_day {
        // Seniors nobody signed simply finish high school; on signing day
        // the ones still looking keep going until summer enrollment (lane B).
        for p in w.people.iter_mut() {
            if p.stage == Stage::HighSchool
                && p.class_of <= sign_year
                && p.cal.signed.is_none()
                && (last_day || !p.cal.late)
            {
                p.stage = Stage::Done;
            }
            if last_day {
                p.cal.late = false;
            }
        }
    }
    if stage == SignStage::Final {
        w.log.late_pool += late_pool;
    }
    if last_day {
        w.late_signing = None;
    }
    let _ = n;
    w.nil_book.signed_paid = signed_paid(w);
    // The week's new days on offers, once everyone who chose has chosen.
    super::deadlines::staffs::week(w, datable);
    if let Some(j) = mj {
        fo::college::after_stage(w, j, &coordinator_offers, &told_here, final_like, signing_morning);
        fo::college::went_back(w, &went_back);
        if matches!(stage, SignStage::Early | SignStage::Final) {
            fo::signing_day::close(w, sign_year, &held_off, &told_here);
        }
    }
}

/// Each program's signees holding a deal for next July, not yet enrolled
/// (`NilBook::signed_paid`): each was inside its July paid set when he
/// signed, so a staff reading the set ahead counts them in it.
fn signed_paid(w: &World) -> Vec<u16> {
    let year = super::nil_bid::deal_year(w.today);
    let mut v = vec![0u16; w.programs.len()];
    let found: Vec<usize> = w
        .people
        .par_iter()
        .with_min_len(4096)
        .filter_map(|p| {
            let s = signed_ahead(p)?;
            p.cal.nil_deal.filter(|d| d.kind == super::nil_bid::DealKind::Signed && d.pays(year))?;
            Some(s.program)
        })
        .collect();
    for j in found {
        if let Some(x) = v.get_mut(j) {
            *x = x.saturating_add(1);
        }
    }
    v
}

/// A prep school year to fix his grades, from the summer of `year`: his
/// core courses again, and his clock where the rules of the day leave it.
pub(crate) fn prep_year(p: &mut Person, year: i32) {
    // A prep school isn't a college, so his five-year clock waits for his
    // first college fall (Bylaw 12.8.1), as `Roads::away_years` says; from
    // 2026-27 the age-based clock starts in the academic year after his
    // 19th birthday if that comes first.
    let fall = crate::calendar::Date::ymd(year, 8, 31);
    let age_clock = year >= super::eligibility::FIVE_IN_FIVE_FROM && p.age_on(fall) >= 19;
    if !age_clock {
        p.roads.away_years = p.roads.away_years.saturating_add(1);
    }
    p.bg.gpa = clamp(p.bg.gpa + p.rng.range(0.1, 0.6), 0.0, 4.0);
}

/// Signees arrive on campus (T3): January enrollees for the spring semester
/// and spring practice, everyone else for summer school in June. A senior
/// still in school waits for his state's last day (`hs_year::school_out`):
/// he stays on his high school's roster until then, and the day after it
/// (`clock::late_enroll_day`) he comes. In summer his final transcript is
/// read first (`qualify`): one who doesn't qualify never arrives. Returns
/// how many came.
pub(crate) fn enroll(w: &mut World, early: bool) -> u32 {
    let mut n = 0;
    let mut came: Vec<usize> = Vec::new();
    let mut read = false;
    let mut stayed = Vec::new();
    if !early {
        let due: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.cal.signed.is_some() && p.stage == Stage::HighSchool && super::hs_year::school_out(w, p)
            })
            .collect();
        // The ones a core course short go to summer school at home first.
        super::qualify::hold(w, &due);
        let done: Vec<usize> =
            due.into_iter().filter(|&i| !super::classes::summers::waiting(w, &w.people[i])).collect();
        read = !done.is_empty();
        super::qualify::final_transcripts(w, &done);
    }
    for i in 0..w.people.len() {
        let Some(s) = w.people[i].cal.signed else { continue };
        if early && !s.early_enrollee {
            continue;
        }
        // Short of credits for class he missed, he can't graduate early: he
        // finishes the year at home and comes in June.
        if early && w.people[i].stage == Stage::HighSchool && super::classes::school::credit::stays(w, i) {
            let p = &mut w.people[i];
            p.cal.signed = Some(super::Signed { early_enrollee: false, ..s });
            let age = p.row_age();
            p.note(format!(
                "Couldn't enroll early at {age}: short of credit for class he missed, he finishes high school first."
            ));
            if fo::program(w) == Some(s.program) {
                stayed.push(w.people[i].name.clone());
            }
            continue;
        }
        let p = &w.people[i];
        if !early && (!super::hs_year::school_out(w, p) || super::classes::summers::waiting(w, p)) {
            continue;
        }
        let name = w.program_name(s.program).to_string();
        // An AI head coach's word to him goes in the book before the
        // schools' cases are settled (promises lane P2).
        super::folk::ai_promise::log_recruit(w, i, s.program);
        let p = &mut w.people[i];
        if p.stage == Stage::College {
            // A junior college player moving up keeps two seasons at most behind him.
            p.college_seasons = p.college_seasons.min(2);
        }
        p.stage = Stage::College;
        p.college = Some(s.program);
        super::eligibility::mark_cadet(p, &w.programs);
        w.kept.note_college(i, s.program);
        p.path.push(s.program);
        p.on_notice = false;
        p.cal.signed = None;
        // The schools' cases with him are settled (talk facts lane L5).
        p.cal.cases = Vec::new();
        p.cal.home_talks = Vec::new();
        if early {
            let age = p.row_age();
            p.note(format!("Enrolled early at {name} in January at {age}, in time for spring practice."));
        }
        came.push(i);
        n += 1;
    }
    super::classes::school::credit::stayed(w, stayed);
    if early {
        w.log.early_enrollees += n;
    }
    if n == 0 && !early {
        if read {
            w.rebuild_rosters();
        }
        return 0;
    }
    w.rebuild_rosters();
    // Your signees start on what they signed for (every NIL dollar is yours).
    fo::college::fill_deals(w);
    // An early enrollee's collective pays him from January, on the split
    // July 1 will make (minor bug 100: he held nothing until July); yours
    // on the deal he signed. The same for one who comes after July 1, with
    // his summer course behind him.
    let paid = w.today > w.dates.money_year;
    if early || paid {
        let mine = fo::program(w);
        let medians = nil_medians(w);
        let none = std::collections::HashSet::new();
        for j in 0..w.programs.len() {
            let fresh: Vec<usize> = w.programs[j]
                .roster
                .iter()
                .copied()
                .filter(|&i| {
                    w.people[i].nil_income == 0.0
                        && (early || came.contains(&i))
                        && w.people[i].player.history.last().is_none_or(|h| !h.level.is_college())
                })
                .collect();
            if fresh.is_empty() || w.programs[j].collective.budget <= 0.0 {
                continue;
            }
            let pool = nil_pool(w, j, &none, &medians);
            let budget = w.programs[j].collective.budget * 0.6 * super::legacy::college::split_q(w, j, 0);
            let today = w.today;
            for i in fresh {
                let v = nil_value(w, j, &w.people[i], &medians, super::ncaa::two_pots(today));
                // The collective's part through NIL Go (B18).
                // Sandbox mode's NIL Go switch: your collective's deals
                // clear in full.
                let free = nil_go_free(w) == Some(j);
                let money = match fo::college::deal_of(w, w.people[i].player.id).filter(|_| mine == Some(j)) {
                    Some((s, c)) if super::ncaa::two_pots(today) => {
                        s + if free { c } else { nil_go(today, c, go_top_now(w, j, &w.people[i], &medians)) }
                    }
                    Some((s, _)) => s,
                    // Yours with no deal: the game names no money for you
                    // (Cain 2026-11-08), as July 1 pays him nothing.
                    None if mine == Some(j) => 0.0,
                    // What he signed for (the new NIL scheme, item 5).
                    None if w.people[i].cal.nil_deal.is_some_and(|d| d.kind == super::nil_bid::DealKind::Signed) => {
                        w.people[i].cal.nil_deal.map_or(0.0, |d| d.amount)
                    }
                    // In two pots a signee with no deal signed for the
                    // scholarship: no third party pays him (`roster_split`).
                    None if super::ncaa::two_pots(today) => 0.0,
                    None => cleared(
                        &w.programs[j],
                        &w.changes,
                        today,
                        budget * v / pool.max(1e-9),
                        go_top_now(w, j, &w.people[i], &medians),
                        free,
                    ),
                };
                let p = &mut w.people[i];
                if money > 250_000.0 {
                    p.cal.payday = true;
                }
                p.nil_income = money + p.brand as f64;
            }
        }
    }
    n
}

// --- The transfer portal (T3) ---------------------------------------------------------

/// Why a player leaves (T3).
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
enum Why {
    PlayingTime,
    CoachingChange,
    Steered,
    MoveUp,
    Dismissed,
    /// A starter who goes for real money elsewhere (`elsewhere`).
    Money,
    /// A starter who goes for a bigger stage (`elsewhere`).
    Stage,
    SpringDepth,
    Graduate,
    /// His school dropped football: free to play at once anywhere (NCAA waiver).
    ProgramDropped,
    /// His coach cut him (minor bug 60): he moves at the next window.
    Cut,
    /// His coaches told him before the window he isn't in their plans
    /// (staff urgency, `folk::roster_call`).
    Told,
    /// He wants to be nearer his family (`stay_read::home_share`).
    Home,
}

impl Why {
    fn reason(self) -> &'static str {
        match self {
            Why::PlayingTime => "playing time",
            Why::CoachingChange => "coaching change",
            Why::Steered => "steered",
            Why::MoveUp => "move up",
            Why::Dismissed => "dismissed",
            Why::Money => "money",
            Why::Stage => "bigger stage",
            Why::SpringDepth => "spring depth chart",
            Why::Graduate => "graduate transfer",
            Why::ProgramDropped => "program dropped",
            Why::Cut => "cut",
            Why::Told => "not in the plans",
            Why::Home => "closer to home",
        }
    }
    /// How he came to leave, for what might have kept him (J2).
    fn gone(self) -> super::stay_seen::Gone {
        use super::stay_seen::Gone;
        match self {
            Why::Graduate => Gone::LastYear,
            Why::MoveUp => Gone::LevelUp,
            Why::Dismissed | Why::Cut | Why::Told => Gone::Sent,
            Why::ProgramDropped => Gone::Dropped,
            Why::PlayingTime
            | Why::CoachingChange
            | Why::Steered
            | Why::Money
            | Why::Stage
            | Why::SpringDepth
            | Why::Home => Gone::Chose,
        }
    }
    fn phrase(self) -> &'static str {
        match self {
            Why::PlayingTime => "short of snaps",
            Why::CoachingChange => "after a coaching change",
            Why::Steered => "free at last to choose for himself",
            Why::MoveUp => "after standing out a level below",
            Why::Dismissed => "after his dismissal",
            Why::Money => "for a bigger NIL deal",
            Why::Stage => "for a bigger stage",
            Why::SpringDepth => "after losing the spring depth chart battle",
            Why::Graduate => "as a graduate transfer",
            Why::ProgramDropped => "after his school dropped football",
            Why::Cut => "after he was cut",
            Why::Told => "after his coaches told him he isn't in their plans",
            Why::Home => "to be closer to his family",
        }
    }
    /// The reason as he gives it to you in his talk (sanity check J1).
    fn told(self) -> &'static str {
        match self {
            Why::PlayingTime => "He wants more snaps",
            Why::SpringDepth => "He lost the spring depth chart battle",
            Why::CoachingChange => "The coaching change",
            Why::Steered => "He wants to choose for himself",
            Why::MoveUp => "He wants to play a level up",
            Why::Money => "A bigger NIL deal",
            Why::Stage => "He wants a bigger stage",
            Why::Graduate => "He wants his last year somewhere else",
            Why::Home => "He wants to be closer to his family",
            Why::Dismissed | Why::Cut | Why::ProgramDropped | Why::Told => "His own reasons",
        }
    }
    fn from_reason(r: &str) -> Why {
        match r {
            "coaching change" => Why::CoachingChange,
            "steered" => Why::Steered,
            "move up" => Why::MoveUp,
            "dismissed" => Why::Dismissed,
            "money" => Why::Money,
            "bigger stage" => Why::Stage,
            "spring depth chart" => Why::SpringDepth,
            "graduate transfer" => Why::Graduate,
            "program dropped" => Why::ProgramDropped,
            "cut" => Why::Cut,
            "not in the plans" => Why::Told,
            "closer to home" => Why::Home,
            _ => Why::PlayingTime,
        }
    }
}

/// Why a starter goes when what waits elsewhere is most of his lean
/// (`elsewhere::draws`).
fn drawn(p: &Person) -> Option<Why> {
    let draw = super::elsewhere::draws(p)?;
    Some(match draw {
        super::elsewhere::COACHES_GONE => Why::CoachingChange,
        super::elsewhere::MORE_MONEY => Why::Money,
        _ => Why::Stage,
    })
}

/// The market a window opens: every program's room without this window's
/// entrants, updated as each one lands (11.2, 11.16, fix list 1.10).
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct PortalMarket {
    /// The offseason it belongs to (the season just played) and the season the entrants play next.
    label: i32,
    pub(crate) season: i32,
    serious: std::collections::HashSet<usize>,
    medians: [[f64; POSITION_COUNT]; DIVISION_COUNT],
    /// Each money level's lift for its bids (`bid_lifts`); a save from
    /// before it reads none until its window closes.
    #[serde(default)]
    lifts: super::nil_bid::Lifts,
    /// What a staff asks of a transfer at each kind of school and spot
    /// (`DepthBars`); an older save reads none until its rooms are read again.
    #[serde(default)]
    bars: DepthBars,
    /// The least worth the staffs of each Division I level call a man for,
    /// by who is in the portal and the places left (`market_cuts`); an older
    /// save reads none until its next portal day.
    #[serde(default)]
    cuts: [Option<f64>; 3],
    open: Vec<[usize; POSITION_COUNT]>,
    backups_best: Vec<[f64; POSITION_COUNT]>,
    depth: Vec<Vec<Vec<f64>>>,
    adds: Vec<usize>,
    /// Each program's NIL payroll weight without this window's entrants
    /// (`nil_pool`), so an entrant's figure follows his market there.
    #[serde(default)]
    nil_pool: Vec<f64>,
    view: RosterView,
    /// Entrants from teams still alive for the title, on hold until their
    /// season is over (T3).
    held: Vec<Held>,
    /// Open starting spots the cycle's transfers filled who didn't start
    /// where they came from: a fresh read of the rosters doesn't count
    /// them as returning starters, so they stay filled (minor bug 337).
    #[serde(default)]
    filled: Vec<[usize; POSITION_COUNT]>,
    /// What the market expects of a man who hasn't played in college
    /// (`nil_bid::Unproven`); an older save reads none until its rooms are
    /// read again.
    #[serde(default)]
    unproven: super::nil_bid::Unproven,
    /// What each program's staff makes of the men it has watched
    /// (`portal_files`), sorted by id; empty until the first night's tape,
    /// and in an older save until it loads.
    #[serde(default)]
    files: Vec<Vec<portal_files::File>>,
    /// How far a season reads from what a man is, by division and spot
    /// (`portal_files::form`): what puts his tape on the rooms' scale.
    #[serde(default)]
    form: Vec<[f32; POSITION_COUNT]>,
}

impl PortalMarket {
    /// How far his `play` clears the room at program `j` (0 or below: he
    /// doesn't make it): the last man of its `deep` best at spot `k`, or its
    /// best backup where a starting spot is open (`suitors`).
    fn makes(&self, j: usize, k: usize, play: f64, deep: usize) -> f64 {
        let last = self.depth[j][k].get(deep.max(1) - 1).map_or(f64::INFINITY, |&v| play - v);
        let open = if self.open[j][k] > 0 { play - self.backups_best[j][k] } else { f64::NEG_INFINITY };
        last.max(open)
    }

    /// How far his `play` at a school of `level` clears what its staffs hold
    /// out for at spot `k` (below 0: they pass): the depth of schools like
    /// it (`DepthBars`) and, in Division I, the best the portal has for
    /// their places (`market_cuts`).
    fn clears(&self, level: usize, k: usize, play: f64, left: u32) -> f64 {
        let cut = NATIONAL.iter().position(|&x| x == level).and_then(|l| self.cuts[l]);
        let best = cut.map_or(f64::INFINITY, |c| self.bars.worth(level, k, play, left) - c);
        (play - self.bars.at(level, k, left)).min(best)
    }

    /// How far a season reads from what a man is at spot `k` of division `d`.
    fn form(&self, d: Division, k: usize) -> f64 {
        self.form.get(d as usize).map_or(0.0, |x| x[k] as f64)
    }

    /// The open starting spots less those the cycle's transfers filled.
    fn keep_filled(&mut self) {
        for (o, f) in self.open.iter_mut().zip(&self.filled) {
            for k in 0..POSITION_COUNT {
                o[k] = o[k].saturating_sub(f[k]);
            }
        }
    }
}

/// The role a transfer would have with `ahead` players better than him at
/// a position with `slots` starting places.
pub(crate) fn role_at(ahead: usize, slots: usize) -> PlayingTime {
    if ahead < slots {
        PlayingTime::Starter
    } else if ahead < 2 * slots {
        PlayingTime::Rotation
    } else {
        PlayingTime::Backup
    }
}

/// A playoff team's entrant on hold (T3): the day the window would have
/// given him, his extra days after the last game (0-4), and the days he
/// takes to decide once in.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Held {
    person: usize,
    program: usize,
    window_day: Date,
    extra: i32,
    decide_in: i32,
    why: Why,
    /// Your own player's bar (`Intent`): he talks to you once he's out.
    #[serde(default)]
    bar: Option<f64>,
}

/// The entry dates of a held entrant until he is released: no decision is
/// due before then.
pub(crate) const HELD: Date = Date(i32::MAX / 2);

/// One of your players who wants to leave (your program, as head coach):
/// he asks to see you first, and on his day he enters only if his lean is
/// still above the bar his draw set (`bar`), so the talk can change his mind.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Intent {
    id: u32,
    program: usize,
    /// The day of his talk with you, and the day he decides.
    talk: Date,
    enters: Date,
    decide_in: i32,
    why: Why,
    bar: f64,
    /// The day he came out of his window's first day (his entry's own day):
    /// he never enters before it, however early his talk is moved (the
    /// portal's opening day, `portal_day`). Saves from before it read the
    /// day after his talk.
    #[serde(default)]
    entered: Date,
}

impl Intent {
    pub(crate) fn is(&self, id: u32) -> bool {
        self.id == id
    }

    pub(crate) fn id(&self) -> u32 {
        self.id
    }

    /// The man, and the lean he must still be above on his day.
    #[cfg(feature = "debug")]
    pub(crate) fn who_bar(&self) -> (u32, f64) {
        (self.id, self.bar)
    }

    /// The day he enters, or decides.
    #[cfg(test)]
    pub(crate) fn enters(&self) -> Date {
        self.enters
    }
}

/// When his talk with you is and the day he decides (`portal_day`).
pub(crate) fn intent_days(w: &World, id: u32) -> Option<(Date, Date)> {
    w.portal_intents.iter().find(|t| t.is(id)).map(|t| (t.talk, t.enters))
}

/// His talk moves to `talk`: he decides the day after it (never before the
/// day he came out), as `ask_first` set it.
pub(crate) fn intent_retime(w: &mut World, id: u32, talk: Date) -> bool {
    let Some(t) = w.portal_intents.iter_mut().find(|t| t.is(id)) else { return false };
    t.talk = talk;
    t.enters = t.entered.max(talk.add(1));
    true
}

/// You won't hold his talk: he decides the day after today (the office
/// hour's own sweep for today has run), his talk gone.
pub(crate) fn intent_release(w: &mut World, id: u32) -> bool {
    let today = w.today;
    let Some(t) = w.portal_intents.iter_mut().find(|t| t.is(id)) else { return false };
    t.talk = today;
    t.enters = t.entered.max(today.add(1));
    true
}

/// His lean as it stood on `d`: the product of its dated factors (the fall
/// camp base comes first), or none before fall camp.
fn lean_on(p: &Person, d: Date) -> f64 {
    let mut seen = p.cal.lean_events.iter().filter(|e| e.0 <= d).peekable();
    if seen.peek().is_none() {
        return 0.0;
    }
    seen.map(|e| e.2).product()
}

/// Why your player means to enter the portal, as the word his talk's
/// opening checks (`reason=snaps`), while his talk with you is pending.
pub(crate) fn intent_reason(w: &World, id: u32) -> Option<&'static str> {
    w.portal_intents.iter().find(|t| t.is(id)).map(|t| match t.why {
        Why::PlayingTime | Why::SpringDepth => "snaps",
        Why::CoachingChange => "coach",
        Why::Steered => "choice",
        Why::MoveUp => "up",
        Why::Money => "money",
        // Outside the power conferences a bigger stage is a step up.
        Why::Stage if w.programs[t.program].power_conference(w.year) => "stage",
        Why::Stage => "up",
        Why::Graduate => "grad",
        Why::Home => "home",
        Why::Dismissed | Why::Cut | Why::ProgramDropped | Why::Told => "other",
    })
}

/// The reason he gives, once the day of his talk with you has come: until
/// then you know only that he asked to see you.
pub(crate) fn intent_told(w: &World, id: u32, today: Date) -> Option<&'static str> {
    w.portal_intents.iter().find(|t| t.is(id)).filter(|t| t.talk <= today).and_then(|_| intent_reason(w, id))
}

/// The reason he gave you, in words, once the day of his talk with you
/// has come (sanity check J1: your staff's read, `stay_seen`).
pub(crate) fn intent_words(w: &World, id: u32, today: Date) -> Option<&'static str> {
    w.portal_intents.iter().find(|t| t.is(id)).filter(|t| t.talk <= today).map(|t| t.why.told())
}

/// Your player's wish to leave as your staff's read needs it (sanity check
/// J1, read only): the day of his talk with you and the bar his lean must
/// stay above on his day. The bar is his own: only the read's words show
/// it, through your staff's eye.
pub(crate) fn intent_of(w: &World, id: u32) -> Option<(Date, f64)> {
    w.portal_intents.iter().find(|t| t.is(id)).map(|t| (t.talk, t.bar))
}

/// The lean event of a man who asked to leave and stayed after his talk.
pub(crate) const STAYED: &str = "decided to stay after talking it over";

/// Talks a day for the men who ask to see you about the portal beyond a
/// window's opening day, whose own six hours are `portal_day::HOURS` (Cain
/// 2026-12-18, "agreed to all", from a first week of 38 such talks at six a
/// night; proposed, not confirmed).
const ASKS_A_DAY_AFTER: usize = 3;

/// Your program, when you are its head coach.
fn talks_first(w: &World) -> Option<usize> {
    fo::program(w)
}

/// Your players who want to leave ask to see you before they enter (Cain
/// 2026-10-28: "players should contact me"). Up to six talks a day, the
/// best first; one already on your calendar counts. Each decides the day
/// after his talk at the earliest. Proposed, not confirmed: six a day on a
/// window's opening day (its six hours), [`ASKS_A_DAY_AFTER`] a day after.
/// Asked after the day's last hour for talks (the night your playoff run
/// ends), the first talks are the next day's. One letter tells you of all
/// of them (`letters::for_leavers`).
fn ask_first(w: &mut World, mut list: Vec<(usize, Date, i32, Why, f64)>) {
    // On a window's opening day every one of your men asks today, so the six
    // hours go to the men who mean most to the team (a starter before a
    // backup, the better known first), whatever day each means to enter
    // (it only floors his decision). Other days keep the earliest entries
    // first and, within a day, the same order, not whoever sits first on the
    // roster (the portal's opening day, J8).
    let today = w.today;
    let hours = super::portal_day::opening(w, today).is_some();
    if hours {
        list.sort_by_key(|x| (super::portal_day::worth(w, x.0), x.0));
    } else {
        list.sort_by_key(|x| (x.1, super::portal_day::worth(w, x.0), x.0));
    }
    // A man who told you he's staying through this window (lane MT2) has
    // nothing to ask you about; one who decided to go is already on his way.
    list.retain(|x| {
        !matches!(
            super::folk::persona::mind_player::call(w, w.people[x.0].player.id),
            Some(MindCall::Stay | MindCall::Go)
        )
    });
    let asked_at = w.local(super::folk::scene::step_now(w));
    let last_hour = super::portal_day::HOURS[super::portal_day::HOURS.len() - 1];
    let too_late = asked_at.date > today || (asked_at.date == today && asked_at.minute > last_hour);
    let first = today.add((!hours && too_late) as i32);
    let calm = super::folk::calm::on(w);
    let mut booked_now: Vec<(usize, u32, Date)> = Vec::new();
    for (k, (i, entered_on, decide_in, why, bar)) in list.into_iter().enumerate() {
        let id = w.people[i].player.id;
        let Some(program) = w.people[i].college else { continue };
        let booked = w
            .folk
            .scenes
            .iter()
            .filter(|s| !s.done && s.kind == super::folk::scene::Kind::OneOnOne && s.a == id as u64 && s.date >= today)
            .map(|s| s.date)
            .min();
        let talk = match booked {
            Some(d) => d,
            None => {
                // The opening day's six hours first, then a few a day
                // (spread out, Cain 2026-12-18).
                let day = if hours {
                    k.checked_sub(super::portal_day::HOURS.len()).map_or(0, |x| 1 + x / ASKS_A_DAY_AFTER)
                } else {
                    k / ASKS_A_DAY_AFTER
                };
                let d = first.add(day as i32);
                // On Calm nobody has your hours before you
                // have picked him (`folk::calm`): the day is his all the same.
                let hour = (hours && !calm && k < super::portal_day::HOURS.len()).then(|| super::portal_day::HOURS[k]);
                booked_now.push((i, super::folk::talks::portal_ask(w, i, d, hour), d));
                d
            }
        };
        let enters = entered_on.max(talk.add(1));
        w.portal_intents.push(Intent { id, program, talk, enters, decide_in, why, bar, entered: entered_on });
    }
    // On Calm the page of the men who may leave tells you.
    if !calm {
        super::folk::letters::for_leavers(w, &booked_now);
    }
}

/// A man of yours whose own mind decided to go in a talk (lane MT2): he
/// enters on his day by the real process, as a man who asked to see you
/// does (`intents_day`). His reason in the books is playing time, the
/// common one; his own words are on his decision. Proposed, not confirmed.
pub(crate) fn mind_go(w: &mut World, i: usize, enters: Date) {
    let id = w.people[i].player.id;
    if let Some(t) = w.portal_intents.iter_mut().find(|t| t.is(id)) {
        t.enters = t.enters.min(enters).max(w.today.add(1));
        return;
    }
    let Some(program) = w.people[i].college else { return };
    let today = w.today;
    let bar = w.people[i].cal.lean - 0.01;
    w.portal_intents.push(Intent {
        id,
        program,
        talk: today,
        enters,
        decide_in: MIND_DECIDE_IN,
        why: Why::PlayingTime,
        bar,
        entered: enters,
    });
}

/// The days a man who went in on his own decision takes to pick a school:
/// the middle of `portal_open`'s 3 to 25. Proposed, not confirmed.
const MIND_DECIDE_IN: i32 = 14;

/// Your players' decisions on their day (after their talk with you): in,
/// or staying.
pub(crate) fn intents_day(w: &mut World) {
    let today = w.today;
    // He reads his situation again on his day, after his talk with you
    // (playtest bug 15): what you said, trust in you, his mood now.
    let ctx = w
        .portal_intents
        .iter()
        .any(|t| t.enters <= today)
        .then(|| std::sync::Arc::new(super::stay_read::Ctx::new(w, super::staff::cycle_year(w))));
    // Your staff's read of each before he decides (J2), on the same
    // context, while his wish to leave is still on file: what might have
    // kept him if he goes.
    let mut reads: Vec<(u32, super::stay_seen::Stay)> = Vec::new();
    if let Some(ctx) = ctx.as_ref() {
        let seer = super::stay_seen::Seer::leaving(w, Some(ctx.clone()));
        for t in w.portal_intents.iter().filter(|t| t.enters <= today) {
            if let Some(st) = super::folk::person(w, t.id).and_then(|i| seer.read(w, i)) {
                reads.push((t.id, st));
            }
        }
    }
    let (due, rest): (Vec<Intent>, Vec<Intent>) =
        std::mem::take(&mut w.portal_intents).into_iter().partition(|t| t.enters <= today);
    w.portal_intents = rest;
    for t in due {
        let Some(i) = super::folk::person(w, t.id) else { continue };
        let p = &w.people[i];
        if p.stage != Stage::College || p.college != Some(t.program) || p.cal.portal.is_some() {
            continue;
        }
        if let Some(ctx) = ctx.as_ref() {
            super::stay_read::read_one(w, ctx, i);
        }
        let p = &w.people[i];
        let link = super::folk::player_link(w, i);
        // What he decided in a talk his own mind played (lane MT2) stands:
        // his lean answers only when he decided nothing for this window,
        // or what he decided lapsed.
        let go = match super::folk::persona::mind_player::call(w, t.id) {
            Some(MindCall::Stay) => false,
            Some(MindCall::Go) => true,
            Some(MindCall::Hold(until)) => {
                w.portal_intents.push(Intent { enters: until, ..t });
                continue;
            }
            None => p.cal.lean > t.bar,
        };
        if go {
            let read = reads.iter().position(|x| x.0 == t.id).map(|k| reads.swap_remove(k).1);
            if let Some(e) = enter_portal(w, i, t.program, today, today.add(t.decide_in), t.why, read) {
                w.calendar.post(e);
            }
            w.portal_pending.push(i);
            w.log.portal_entries += 1;
            match w.log.portal_by_day.iter_mut().find(|x| x.0 == today) {
                Some(x) => x.1 += 1,
                None => w.log.portal_by_day.push((today, 1)),
            }
            if let Some(cs) = w.college.as_mut() {
                cs.out.insert(t.id, "entered the transfer portal");
            }
            // Linked, so your desk's letters know the man by it.
            super::folk::post_mine_about(
                w,
                today,
                Loudness::Small,
                false,
                "people: portal",
                &format!("{link} entered the transfer portal."),
                None,
                Some(t.id),
            );
        } else {
            w.people[i].cal.lean_events.push((today, STAYED, 1.0));
            super::folk::post_mine(
                w,
                today,
                Loudness::Small,
                false,
                "people: portal",
                &format!("{link} decided to stay."),
            );
        }
    }
}

/// A player's portal entry is set (T3): his NIL deal ends, and a starter's
/// or blue-chip's entry is news on his day. For a man of yours, your
/// staff's read of what might have kept him is kept (J2): `read` when it
/// was taken before his own day's read, else read now.
fn enter_portal(
    w: &mut World,
    i: usize,
    c: usize,
    entered: Date,
    decide_by: Date,
    why: Why,
    read: Option<super::stay_seen::Stay>,
) -> Option<Event> {
    super::stay_seen::note_left(w, i, c, why.gone(), read);
    if w.logging() {
        let p = &w.people[i];
        w.log_why(super::wlog::Why::PortalEntry {
            id: p.player.id,
            program: Some(c),
            why: why.reason(),
            lean: p.cal.lean,
            events: p.cal.lean_events.clone(),
            role: p.last_role,
            held: false,
        });
    }
    // His NIL deals end when he enters (T3): his pay, and the deals your desk
    // counts against your budget while he shops (minor bug 375).
    let id = w.people[i].player.id;
    fo::college::drop_deals(w, id);
    w.kept.note_day(entered, i);
    let p = &mut w.people[i];
    // A multi-year deal ends too, and leaving costs half of what it still
    // owes him (the new NIL scheme, item 12; the Big 12 template): the
    // school that takes him pays it to this one (`land`). A school that
    // sends him away owes him nothing back.
    p.cal.nil_buyout = 0.0;
    if let Some(d) = p.cal.nil_deal.filter(|d| d.contract()) {
        if !matches!(why, Why::Dismissed | Why::Cut | Why::ProgramDropped | Why::Told) {
            p.cal.nil_buyout = d.buyout();
        }
        p.cal.nil_deal = None;
    }
    p.cal.portal = Some(super::PortalEntry { entered, decide_by, why: why.reason(), held: false, looking: false });
    if p.nil_income > 0.0 {
        p.nil_income = 0.0;
        let age = p.row_age();
        p.note_again(format!("Lost his NIL deal when he entered the portal at {age}."), || {
            format!("Lost his new NIL deal when he entered the portal again at {age}.")
        });
    }
    if p.stars < 4 && p.last_role != Some(PlayingTime::Starter) {
        return None;
    }
    let text = format!("{} ({}, {}) enters the transfer portal.", p.name, p.player.position, w.programs[c].real_name);
    let loud =
        if p.stars >= 4 && p.last_role == Some(PlayingTime::Starter) { Loudness::Medium } else { Loudness::Small };
    Some(
        Event::new(entered, CalLevel::College, Kind::Transfer, loud, text)
            .program(c)
            .person(p.player.id, &p.name)
            .school_link(c, &w.programs[c].real_name),
    )
}

/// Whether a man cut from program `j` today can enter the portal today:
/// the season's transfer window is open and its opening day has run, or his
/// team's postseason run ended inside the last five days (the same five
/// days a playoff team's other entrants get, `release_held`).
pub(crate) fn window_open(w: &World, j: usize) -> bool {
    use super::clock::PortalWindow;
    let Some(market) = w.portal_market.as_ref() else { return false };
    let label = market.label;
    let windows = super::clock::portal_windows(label, w.changes.rules(label).transfer);
    if windows.iter().any(|&(open, close, _)| open <= w.today && w.today <= close) {
        return true;
    }
    let Some(open) = windows.iter().find(|x| x.2 == PortalWindow::Winter).map(|x| x.0) else { return false };
    let Some(cs) = w.college.as_ref().filter(|cs| cs.year == label) else { return false };
    cs.games
        .iter()
        .filter(|g| g.involves(j) && g.played.is_some() && g.kind != super::schedule::GameKind::Regular)
        .map(|g| g.date)
        .max()
        .is_some_and(|last| last >= open && w.today <= last.add(5))
}

/// A man you cut while the window is open enters the portal the same day
/// (`window_open`). A window reads its entrants on its first morning, so
/// before this a man cut on its second day waited for the next one: under
/// the single January window, a whole year out of football. True when he
/// entered.
pub(crate) fn cut_enters(w: &mut World, i: usize) -> bool {
    let p = &w.people[i];
    let Some(c) = p.college.filter(|_| p.stage == Stage::College && p.cut_here().is_some()) else { return false };
    if !window_open(w, c) {
        return false;
    }
    sent_enters(w, i, c, Why::Cut)
}

/// A man his school dismissed looks for another the same day, while
/// transfers are still looking for one (from the winter window to fall
/// camp, `portal_camp`): the windows bind a man who chooses to leave, not
/// one with no team. In the season he waits for the winter window, his
/// first chance to play again. True when he entered.
pub(crate) fn dismissed_enters(w: &mut World, i: usize) -> bool {
    let p = &w.people[i];
    let Some(c) = p.college.filter(|_| p.stage == Stage::College && p.cut_here().is_none()) else { return false };
    if p.cal.declare_plan == Some(true)
        || w.portal_market.as_ref().is_none_or(|m| super::ncaa::service_owed(&w.programs[c], p, m.label))
    {
        return false;
    }
    if !sent_enters(w, i, c, Why::Dismissed) {
        return false;
    }
    if serious_matter(w, i)
        && let Some(m) = w.portal_market.as_mut()
    {
        m.serious.insert(i);
    }
    if let Some(cs) = w.college.as_mut() {
        cs.out.insert(w.people[i].player.id, "entered the transfer portal");
    }
    true
}

/// Whether what he was dismissed for closes most schools' doors to him
/// (`offfield::Kind::serious`); a dismissal with no matter on file draws
/// the class model's share.
fn serious_matter(w: &World, i: usize) -> bool {
    let id = w.people[i].player.id;
    let share = w
        .folk
        .offfield
        .matters
        .get(&id)
        .and_then(|m| m.kind)
        .map_or(PIPELINE.college_trouble.serious_share, super::folk::offfield::Kind::serious);
    key_uniform(w.options.seed as u64 ^ 0x5E10_u64 ^ ((w.year as u64) << 24), id as u64) < share
}

/// A man his school sent off enters the open market today (`cut_enters`,
/// `dismissed_enters`): his own days to decide, no season left out.
fn sent_enters(w: &mut World, i: usize, c: usize, why: Why) -> bool {
    let p = &w.people[i];
    if p.cal.portal.is_some() {
        return false;
    }
    let Some(market) = w.portal_market.as_ref() else { return false };
    let div = w.programs[c].division;
    if super::college::no_season_left(p, div, market.label) {
        return false;
    }
    // His days to decide, as the opening day draws them (`portal_open`).
    let perf = p.last_performance.get().unwrap_or(p.player.overall());
    let bar = market.medians[div as usize][p.player.position.index()];
    let q = clamp((perf - bar) / 10.0 + 0.4 + 0.1 * p.stars as f64, 0.0, 1.0);
    let seed = w.options.seed as u64 ^ ((market.label as u64) << 24) ^ 0xA5;
    let decide_in = 3 + (22.0 * (1.0 - q) * key_uniform(seed ^ 0xD7, p.player.id as u64)).round() as i32;
    let today = w.today;
    if let Some(e) = enter_portal(w, i, c, today, today.add(decide_in), why, None) {
        w.calendar.post(e);
    }
    w.log.portal_entries += 1;
    w.log.portal_by_division[div as usize] += 1;
    bump_day(&mut w.log.portal_by_day, today);
    w.portal_pending.push(i);
    true
}

/// Adds one to a day's count (part B 20).
fn bump_day(days: &mut Vec<(Date, u32)>, date: Date) {
    match days.iter_mut().find(|x| x.0 == date) {
        Some(x) => x.1 += 1,
        None => days.push((date, 1)),
    }
}

/// Held playoff entrants whose season is over (a loss or the title) enter
/// within five days of that last game, or on their window day if later (T3,
/// the 2024-25 rule).
fn release_held(w: &mut World, market: &mut PortalMarket) {
    if market.held.is_empty() {
        return;
    }
    let mut out: Vec<(Held, Date)> = Vec::new();
    let mut still = Vec::new();
    let field = w.rules.cfp_teams as usize;
    for h in std::mem::take(&mut market.held) {
        let alive = w.college.as_ref().is_some_and(|cs| super::college::still_contending(cs, h.program, field));
        if alive {
            still.push(h);
            continue;
        }
        let last = w
            .college
            .as_ref()
            .and_then(|cs| {
                cs.games
                    .iter()
                    .filter(|g| {
                        g.involves(h.program) && g.played.is_some() && g.kind != super::schedule::GameKind::Regular
                    })
                    .map(|g| g.date)
                    .max()
            })
            .unwrap_or(w.today);
        out.push((h, last));
    }
    market.held = still;
    let mine = talks_first(w);
    let mut ask = Vec::new();
    for (h, last) in out {
        let entered = h.window_day.max(last.add(1 + h.extra));
        if let Some(bar) = h.bar.filter(|_| mine == Some(h.program)) {
            // The hold is over but he has not entered: like a player on a team
            // outside the playoff he has no entry until his talk with you.
            // His held entry would make `intents_day` skip him, and he would
            // read "In the portal" until fall camp (minor bug 372).
            w.people[h.person].cal.portal = None;
            ask.push((h.person, entered, h.decide_in, h.why, bar));
            continue;
        }
        if let Some(e) = enter_portal(w, h.person, h.program, entered, entered.add(h.decide_in), h.why, None) {
            w.calendar.post(e);
        }
        if let Some(e) = w.people[h.person].cal.portal.as_mut() {
            e.held = true;
        }
        w.log.portal_entries += 1;
        match w.log.portal_by_day.iter_mut().find(|x| x.0 == entered) {
            Some(x) => x.1 += 1,
            None => w.log.portal_by_day.push((entered, 1)),
        }
    }
    ask_first(w, ask);
}

/// How much of the yearly transfer flow an era had (T11 and part B 10;
/// proposed, not confirmed): before the portal a transfer needed his
/// school's release, so about half as many looked round; the first portal
/// years about four in five. The year he would sit is weighed man by man
/// (`would_sit`), and with both FBS rosters hold 5.5% transfers in 2019 and
/// 5.6% in 2020 (real 4.9% and 5.6%, `transfer_stock`). The one-time free transfer and NIL
/// (2021) set the 2022 flow (NCAA: 2,918 FBS entrants). Revenue sharing,
/// NIL and unlimited transfers took it to more than 4,900 FBS players in
/// the 2025 cycle (ESPN, all players), about 1.68 times 2022. The world's
/// count does not follow this factor one for one: cuts and dismissals do
/// not grow with it and the spring window draws from the players the
/// winter window left. So the 2023 and 2024 factors are sized on a world
/// against the counts (audit item 20, seed 433, 2026-12-03: 1.45 gave
/// FBS 3,434, 2.35 gives 5,271); 2023 sits between in the old proportion.
/// From the 2025 season the single January window takes the players who
/// would have waited for spring (× 1.3), under the House limit's flow
/// (1.83: FBS nearly 4,000 in January 2026, On3, reported; the world 4,132).
pub(crate) fn era_factor(label: i32, rule: crate::calendar::rules::TransferRule) -> f64 {
    use crate::calendar::rules::TransferRule;
    match rule {
        TransferRule::Permission => 0.5,
        TransferRule::OpenPortal if label < 2020 => 0.8,
        TransferRule::OpenPortal if label < 2021 => 0.9,
        _ if label <= 2022 => 1.0,
        _ if label == 2023 => 1.6,
        TransferRule::January => 1.83 * 1.3,
        _ => 2.35,
    }
}

/// The highest level a standout below FBS plays well enough to start at,
/// by each level's median starter: an FCS star's is FBS; a Division II
/// star's FBS straight away (Ali Marpet and Shaquille Leonard went to the
/// NFL from D2, Jaxon Smith-Njigba's kind of jump rarer) or FCS; an NAIA or
/// Division III standout's FCS or Division II (Division III to Division I
/// needs no waiver) (A3).
fn moves_up(
    medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT],
    from: Division,
    pos: Position,
    perf: f64,
) -> Option<Division> {
    let ups: &[Division] = match from {
        Division::FCS => &[Division::FBS],
        Division::D2 => &[Division::FBS, Division::FCS],
        Division::NAIA | Division::D3 => &[Division::FCS, Division::D2],
        _ => &[],
    };
    ups.iter().copied().find(|&up| {
        perf - competition_discount(from) + competition_discount(up) >= medians[up as usize][pos.index()] + 1.0
    })
}

/// A standout's yearly chance to move up, before the era's flow: more where
/// his collective has little to hold him with.
fn move_up_chance(w: &World, prog: &Program, p: &Person, up: Division, label: i32) -> f64 {
    let tampered = prog.collective.budget < 2.0e6;
    // A man who'd sit a season up there goes less often
    // (`sports_act::sit_hold`).
    let sit = super::sports_act::sit_hold(w, p, up, label).unwrap_or(1.0);
    PIPELINE.transfer_chance * if tampered { 1.6 } else { 1.0 } * sit
}

/// Every small college man good enough for the level above, with a season
/// left after `label`, and his chance to enter its winter window for it
/// (`portal_open`): his play is there for anyone to see, his staff first.
pub(crate) fn moves_up_all(w: &World, label: i32) -> Vec<(usize, f64)> {
    let medians = nil_medians(w);
    let era = era_factor(label, w.changes.rules(label).transfer);
    (0..w.programs.len())
        .flat_map(|j| w.programs[j].roster.iter().map(move |&i| (j, i)))
        .filter_map(|(j, i)| {
            let (p, div) = (&w.people[i], w.programs[j].division);
            let there = p.stage == Stage::College
                && p.college == Some(j)
                && p.cal.portal.is_none()
                && !super::college::no_season_left(p, div, label);
            let up = moves_up(&medians, div, p.player.position, p.last_performance.get().filter(|_| there)?)?;
            Some((i, move_up_chance(w, &w.programs[j], p, up, label) * era))
        })
        .collect()
}

/// The last portal cycles' landings by the level a man left (audit item
/// 20's FCS lane, agreed by Cain 2026-12-03): for each cycle (its label,
/// the season just played), by origin division, the entrants who decided
/// and those of them who landed at a Division I school. Kept in every
/// year, spin-up included, unlike the trial log (`RecruitingLog::portal`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PortalLandings {
    /// (label, [decided, landed in Division I] by origin division), the
    /// last two cycles.
    pub cycles: Vec<(i32, [[u32; 2]; DIVISION_COUNT])>,
}

fn division_one(d: Division) -> bool {
    matches!(d, Division::FBS | Division::FCS)
}

/// One portal decision into the landings tally.
fn count_landing(w: &mut World, label: i32, from: Division, to: Option<Division>) {
    let cycles = &mut w.portal_landings.cycles;
    let k = match cycles.iter().position(|c| c.0 == label) {
        Some(k) => k,
        None => {
            cycles.push((label, [[0; 2]; DIVISION_COUNT]));
            cycles.sort_by_key(|c| c.0);
            if cycles.len() > 2 {
                cycles.remove(0);
            }
            match cycles.iter().position(|c| c.0 == label) {
                Some(k) => k,
                None => return,
            }
        }
    };
    let row = &mut cycles[k].1[from as usize];
    row[0] += 1;
    row[1] += to.is_some_and(division_one) as u32;
}

#[cfg(test)]
pub(crate) fn count_landing_for_test(w: &mut World, label: i32, from: Division, to: Option<Division>) {
    count_landing(w, label, from, to);
}

/// How much the landing odds weigh in the lean: his lean × (his level's
/// odds over FBS's) to this power. Sized on real counts, not the world:
/// FCS players enter at about 0.8 of FBS's rate per roster place (NCAA
/// 2022: 0.85; ESPN, the 2025 cycle: 0.76) where 0.46 as many of its
/// leavers land on a Division I roster (ESPN's rosters, 2025 to 2026), and
/// ln 0.8 / ln 0.46 = 0.29. The world lands FCS entrants in Division I at
/// 0.36 to 0.45 of FBS's (seed 453 history, 2012-2019), near real's 0.46
/// (proposed, not confirmed).
pub(crate) const LANDING_WEIGHT: f64 = 0.3;

/// The fewest decided entrants at a level for its landing odds to be read.
const LANDING_MIN: u32 = 30;

/// Where a Division I player can go if he leaves (audit item 20's FCS
/// lane, agreed by Cain 2026-12-03): his level's odds of landing at a
/// Division I school in the last cycle, read against FBS's. The entry
/// rates are sized on FBS players, so their landing odds are already in
/// them; an FCS player has only lateral moves and the step up inside
/// Division I, where an FBS backup also has FCS a step down with aid, so
/// fewer FCS players who leave land in Division I (NCAA 2020-21: 36% of
/// FCS entrants enrolled at a new school against 54% of FBS entrants;
/// ESPN's rosters 2025 to 2026: 22% of FCS leavers on another listed
/// roster against 48% of FBS leavers) and fewer leave, though not in the
/// same proportion: a man who enters counts on being one who lands, and a
/// step down still plays. So the odds weigh in at [`LANDING_WEIGHT`].
/// Read from the tally, or from the trial log for a file saved before
/// it. None when a level's cycle is too small to read; FBS reads 1.
pub(crate) fn landing_read(w: &World, label: i32) -> [Option<f64>; DIVISION_COUNT] {
    let mut by = [[0u32; 2]; DIVISION_COUNT];
    if let Some(c) = w.portal_landings.cycles.iter().find(|c| c.0 == label) {
        by = c.1;
    } else {
        for r in w.recruiting_log.portal.iter().filter(|r| r.year == label) {
            let row = &mut by[r.from as usize];
            row[0] += 1;
            row[1] += (!r.returned && r.to.is_some_and(division_one)) as u32;
        }
    }
    let odds = |d: Division| {
        let [n, l] = by[d as usize];
        (n >= LANDING_MIN && l > 0).then_some(l as f64 / n as f64)
    };
    let mut out = [None; DIVISION_COUNT];
    if let Some(top) = odds(Division::FBS) {
        out[Division::FBS as usize] = Some(1.0);
        out[Division::FCS as usize] = odds(Division::FCS).map(|o| (o / top).same_powf(LANDING_WEIGHT));
    }
    out
}

/// A steered kid's lean after his first year (audit item 20's FCS lane,
/// agreed by Cain 2026-12-03): his family's school, not his, pushes his
/// lean this much, so he reads his whole situation and his level's
/// landing odds like anyone else, in place of a flat 45% times the era,
/// which sent every steered kid at the 2024 era. A typical backup's lean
/// (0.18) becomes the old 45% (proposed, not confirmed).
pub(crate) const STEERED_PUSH: f64 = 2.5;
pub(crate) const STEERED_LEAN: &str = "at a school his family chose for him";
pub(crate) const STEERED_STAYS: &str = "decided to stay at the school chosen for him";

/// How close a player must be to a head coach to follow him to his new
/// college head job: about a player he recruited with a season under him,
/// or three seasons under him (`folk::takeover::tie_to_old`; minor bug 86,
/// proposed, not confirmed).
const FOLLOW_TIE: f32 = 0.4;
/// How much his head coach's call to come along moves a tied player's lean:
/// times 1 + this × his tie × his place there (a starter 1, a rotation
/// player 0.5) (minor bug 86, proposed, not confirmed).
const FOLLOW_LEAN: f64 = 3.0;
/// The lean event of a head coach's call to come along.
const FOLLOW: &str = "his old head coach wants him at his new school";
/// The lean event of an assistant's call to come along.
const FOLLOW_ASSISTANT: &str = "his old position coach wants him at his new school";

/// A head coach leaves program `a` for the head job at program `b` (minor
/// bug 86): the players he is close to who would start or rotate at `b`
/// lean toward following him, and `b` wants them whatever its board says
/// (the pull of a placement with a friend, C16, at the head coach's
/// scale). Real: Germie Bernard followed Kalen DeBoer from Washington to
/// Alabama (2024); Princewill Umanmielen and Devin Harper followed Lane
/// Kiffin from Ole Miss to LSU (2026); most moves take a few players.
pub(crate) fn follow_coach(w: &mut World, a: usize, b: usize, coach: usize) {
    follow(w, a, b, coach, false);
}

/// A college position coach or coordinator leaves program `a` for a job
/// at program `b` (coach and player bonds, section 7; people topic 2's
/// "following his recruiter, position coach or head coach"): the players
/// close to him lean toward following, by their bond and loyalty, at 0.6
/// of a head coach's pull (proposed, not confirmed). Real: position
/// coaches bring a player or two with them in the portal era.
pub(crate) fn follow_assistant(w: &mut World, a: usize, b: usize, coach: usize) {
    follow(w, a, b, coach, true);
}

/// How much of a head coach's pull an assistant's call carries.
const ASSISTANT_PULL: f64 = 0.6;

fn follow(w: &mut World, a: usize, b: usize, coach: usize, assistant: bool) {
    let label = if w.today < w.dates.fall_camp { w.year - 1 } else { w.year };
    let (div_a, div_b) = (w.programs[a].division, w.programs[b].division);
    // Players follow a coach up or across, not down a level: a coach who
    // takes an FCS job takes nobody from his FBS roster. A fired coach never
    // gets here (`fill_opening` asks only a coach who still held his job).
    if div_b == Division::JUCO || div_b as usize > div_a as usize {
        return;
    }
    // Nobody follows a coach to a service academy: it takes no transfers
    // (`ncaa::takes_transfers`), so the call to come along never comes.
    if !super::ncaa::takes_transfers(&w.programs[b]) {
        return;
    }
    // The players close to him first, from his old program's own list
    // (`kept_college`): most coaches move with nobody close enough to
    // follow, and nothing below is read for them.
    let mut close: Vec<(usize, f32)> = Vec::new();
    for i in w.kept_college(&[a]) {
        let p = &w.people[i];
        if (p.cal.lean <= 0.0 && p.cal.portal.is_none())
            || p.cal.declare_plan == Some(true)
            || super::college::no_season_left(p, div_a, label)
        {
            continue;
        }
        let tie = if assistant {
            let loyal = p.player.personality.traits.get(crate::player::Trait::Loyalty) as f32;
            super::folk::bonds::close(w, p.player.id, Some(coach)) * (0.6 + 0.04 * loyal)
        } else {
            super::folk::takeover::tie_to_old(w, i, Some(coach))
        };
        if tie >= FOLLOW_TIE {
            close.push((i, tie));
        }
    }
    if close.is_empty() {
        return;
    }
    // Both sides as he can see them: no one's ratings (Cain 2026-12-12).
    let unproven = super::nil_bid::Unproven::read(w);
    let perf_of = |p: &Person| super::nil_bid::market_read(w, p, &unproven);
    // The new school's players who return, best first, by position.
    let mut depth: [Vec<f64>; POSITION_COUNT] = Default::default();
    for i in w.kept_college(&[b]) {
        let p = &w.people[i];
        if p.cal.portal.is_none()
            && p.cal.declare_plan != Some(true)
            && !super::college::no_season_left(p, div_b, label)
        {
            depth[p.player.position.index()].push(perf_of(p));
        }
    }
    let today = w.today;
    let mut follows: Vec<(usize, f32, f64)> = Vec::new();
    for (i, tie) in close {
        let p = &w.people[i];
        let pos = p.player.position;
        let perf = perf_of(p) - competition_discount(div_a) + competition_discount(div_b);
        let ahead = depth[pos.index()].iter().filter(|&&v| v >= perf).count();
        let place = match role_at(ahead, w.programs[b].installed.places(pos).starters) {
            PlayingTime::Starter => 1.0,
            PlayingTime::Rotation => 0.5,
            _ => continue,
        };
        follows.push((i, tie, place));
    }
    for (i, tie, place) in follows {
        let p = &mut w.people[i];
        let pull = if assistant { ASSISTANT_PULL } else { 1.0 };
        if p.cal.portal.is_none() {
            let why = if assistant { FOLLOW_ASSISTANT } else { FOLLOW };
            super::college::lean_push(p, today, why, 1.0 + FOLLOW_LEAN * pull * tie as f64 * place);
        }
        let id = p.player.id;
        // A head coach's call wins over an assistant's.
        if assistant && w.coach_follows.iter().any(|f| f.0 == id) {
            continue;
        }
        w.coach_follows.retain(|f| f.0 != id);
        w.coach_follows.push((id, b, (0.08 + 0.08 * tie) * pull as f32));
    }
}

/// A transfer window opens (T3): who enters, on which day, and when each
/// one decides. Stars and standouts enter on the first days; fringe players
/// trickle in. A head coach talks some of his rotation players into staying
/// first. The spring window takes players who lost the spring depth battle.
pub(crate) fn portal_open(w: &mut World, which: super::clock::PortalWindow, close: Date) {
    use super::clock::PortalWindow;
    let today = w.today;
    // The offseason it belongs to: the winter window follows this season; the
    // spring and graduate windows come in the next football year, and so
    // does a coaching-change window from a hire after the year turned (your
    // February takeover). It belonged to the coming season, so every player
    // drew afresh after the January window and juniors counted as out of
    // eligibility.
    let label = match which {
        PortalWindow::Spring | PortalWindow::Graduate => w.year - 1,
        PortalWindow::CoachChange if today < w.dates.fall_camp => w.year - 1,
        _ => w.year,
    };
    let rule = w.changes.rules(label).transfer;
    let era = era_factor(label, rule);
    let seed = w.options.seed as u64 ^ ((label as u64) << 24) ^ if which == PortalWindow::Spring { 0x5A } else { 0xA5 };
    let n = w.people.len();
    w.rebuild_rosters();
    // Position medians of starters' play by division, the bar to move up.
    let mut starters: [[Vec<f64>; POSITION_COUNT]; DIVISION_COUNT] = Default::default();
    for p in w.people.iter() {
        if p.stage == Stage::College
            && p.last_role == Some(PlayingTime::Starter)
            && let (Some(c), Some(perf)) = (p.college, p.last_performance.get())
        {
            starters[w.programs[c].division as usize][p.player.position.index()].push(perf);
        }
    }
    let mut medians = [[99.0; POSITION_COUNT]; DIVISION_COUNT];
    for (d, list) in starters.iter_mut().enumerate() {
        for (k, v) in list.iter_mut().enumerate() {
            v.sort_by(|a, b| a.same_cmp(b));
            if !v.is_empty() {
                medians[d][k] = v[v.len() / 2];
            }
        }
    }
    // A head coach meets the players he wants to keep before the window (T3).
    if which == PortalWindow::Winter {
        let sway: Vec<f64> = w
            .programs
            .iter()
            .map(|p| {
                p.head_coach
                    .map_or(1.0, |c| clamp(1.0 - 0.03 * (w.coaches[c].measured().relationships - 10.0), 0.75, 1.25))
            })
            .collect();
        // Your own program (lane 10): the players you sat down with get
        // your word, whatever their role; the rotation players you didn't
        // meet get none.
        let talks = fo::college::stay_talks(w);
        for p in w.people.iter_mut() {
            let met = talks.as_ref().and_then(|t| (p.college == Some(t.0)).then(|| t.1.get(&p.player.id).copied()));
            // With your staff on the portal, the players you didn't meet get
            // its word, as at any program (SC6).
            let met = if talks.as_ref().is_some_and(|t| t.2) && met == Some(None) { None } else { met };
            if p.stage == Stage::College
                && p.cal.lean > 0.0
                && (p.last_role == Some(PlayingTime::Rotation) || met.flatten().is_some())
                && let Some(c) = p.college
            {
                let f = match met {
                    Some(Some(f)) => f,
                    Some(None) => 1.0,
                    None => sway[c],
                };
                let why = if f < 1.0 {
                    "his head coach asked him to stay"
                } else {
                    "his head coach didn't fight to keep him"
                };
                p.cal.lean *= f;
                p.cal.lean_events.push((today, why, f));
            }
        }
    }
    // Before the winter window each staff makes its calls on its men (staff
    // urgency), and each school offers the ones it wants back what keeps
    // them, by those calls (the new NIL scheme, item 9).
    let calls =
        if which == PortalWindow::Winter { super::folk::roster_call::window_calls(w) } else { Default::default() };
    if which == PortalWindow::Winter {
        super::nil_bid::keep_offers(w, label, &calls);
    }
    // Each player reads his whole situation on the window's day (playtest
    // bug 15): his place next fall, your word, trust, mood, his money.
    super::stay_read::read_all(w, label);
    // The men each staff is moving on from are told before the winter
    // window (staff urgency): most enter it, in place of the program's
    // lean draws, so its expected entrants stay the same (spec 5).
    let (mut told, cands): (std::collections::HashSet<usize>, Vec<(usize, f64)>) = if which == PortalWindow::Winter {
        super::folk::roster_call::told_for_window(w, calls)
    } else {
        Default::default()
    };
    let (flow, ai_told): (Vec<f64>, Vec<usize>) = if told.is_empty() && cands.is_empty() {
        (vec![1.0; w.programs.len()], Vec::new())
    } else {
        let wr: &World = w;
        let eligible = |i: usize| {
            let p = &wr.people[i];
            let Some(c) = p.college else { return false };
            let div = wr.programs[c].division;
            p.cal.portal.is_none()
                && p.cut_here().is_none()
                && div != Division::JUCO
                && !super::ncaa::service_owed(&wr.programs[c], p, label)
                && p.cal.declare_plan != Some(true)
                && wr.programs[c].plays(label + 1)
                && !super::college::no_season_left(p, div, label)
        };
        let ai_told = super::folk::roster_call::within_flow(wr, &cands, era, &eligible);
        told.extend(ai_told.iter().copied());
        (super::folk::roster_call::flow_factors(wr, &told, era, &eligible), ai_told)
    };
    super::folk::roster_call::mark_told(w, &ai_told);
    let mut entrants: Vec<(usize, Why)> = Vec::new();
    // The lean each lean-driven entrant must still be above on his day
    // (`Intent`): his draw over the window's rate.
    let mut bars: std::collections::HashMap<usize, f64> = std::collections::HashMap::new();
    let mut moved_up_far = 0u32;
    let mut steered_stays: Vec<usize> = Vec::new();
    // A coach-change window is only for the players whose head coach left.
    let new_coach: Vec<bool> = w.programs.iter().map(|p| p.hc_changed == w.year).collect();
    // The winter window this coaching-change window follows, when it came
    // first in the same cycle (your February takeover, or a head coach who
    // left after it: minor bug 88).
    let late = (which == PortalWindow::CoachChange)
        .then(|| super::clock::portal_windows(label, rule).into_iter().find(|x| x.2 == PortalWindow::Winter))
        .flatten()
        .map(|x| x.0)
        .filter(|&open| open < today);
    // Spring (part D 20): who was passed at his spot by a newcomer, a winter
    // transfer or a January enrollee, with the spring depth chart.
    let mut newcomer_best = vec![[f64::NEG_INFINITY; POSITION_COUNT]; w.programs.len()];
    if which == PortalWindow::Spring {
        for p in w.people.iter() {
            if p.stage == Stage::College
                && let Some(c) = p.college
                && ((p.class_of == w.year && p.path.len() == 1) || p.pending_dip.is_some())
            {
                let k = p.player.position.index();
                newcomer_best[c][k] = newcomer_best[c][k].max(p.player.overall());
            }
        }
    }
    for i in 0..n {
        let p = &w.people[i];
        if p.stage != Stage::College || p.cal.portal.is_some() {
            continue;
        }
        let Some(c) = p.college else { continue };
        // A cadet in his third year or later owes his service: leaving now
        // means enlisted service or paying back his schooling, so no window
        // takes him, whatever his lean, his role or a cut from the team
        // (`ncaa::service_owed`). Before 2026-12-21 the portal drew about 19
        // cadets a year from each academy, juniors and seniors among them.
        if super::ncaa::service_owed(&w.programs[c], p, label) {
            continue;
        }
        // Your own hire opens a window for your program alone (takeover
        // T-B): only that program's players, whatever the year's coach list
        // says.
        // A late window (minor bug 88) draws the programs whose head coach
        // left after the cycle's window opened.
        if which == PortalWindow::CoachChange
            && (if w.window_programs.is_empty() {
                w.folk.window_only.is_some_and(|x| x != c) || (!new_coach[c] && w.folk.window_only != Some(c))
            } else {
                !w.window_programs.contains(&c)
            } || !p.cal.lean_events.iter().any(|e| e.1 == super::college::COACH_GONE))
        {
            continue;
        }
        let div = w.programs[c].division;
        // Cut from the team (minor bug 60): he enters the first window
        // after the cut, unless his eligibility is done.
        if p.cut_here().is_some() {
            if !super::college::no_season_left(p, div, label) {
                entrants.push((i, Why::Cut));
            }
            continue;
        }
        // Dismissed while no window was open (`dismissed_enters`): the first
        // one after it, whichever it is.
        if super::folk::rules::is_dismissed(w, p.player.id, today) {
            if !super::college::no_season_left(p, div, label) && p.cal.declare_plan != Some(true) {
                entrants.push((i, Why::Dismissed));
            }
            continue;
        }
        // His draw for this window. It must be uniform: it was a squeezed
        // normal (most draws near 0.5), so an 18% lean came true about 3% of
        // the time and the portal ran at about a tenth of its real size
        // (part B 10).
        let u = key_uniform(seed, p.player.id as u64);
        // A star his school sold a head start on (C15) enters this winter;
        // a player placed with a friend a level down (C16), the next window.
        if matches!(which, PortalWindow::Winter | PortalWindow::Spring) && div != Division::JUCO {
            let id = p.player.id;
            if which == PortalWindow::Winter
                && super::folk::backchannel::sold(w, id, label)
                && !super::college::no_season_left(p, div, label)
            {
                entrants.push((i, Why::MoveUp));
                continue;
            }
            if super::folk::backchannel::placed(w, id) {
                entrants.push((i, Why::PlayingTime));
                continue;
            }
        }
        if which == PortalWindow::Graduate {
            // A graduate with a season left (part B 36): free to play at
            // once from 2006, so many backups and rotation players move for
            // a last year of playing time, and a few standouts move up.
            // Proposed, not confirmed: his lean, plus a small base for a
            // starter below FBS.
            let left = p.college_seasons < super::eligibility::seasons_allowed(label + 1, div)
                && label < super::eligibility::clock_last(p);
            if !p.cal.may_graduate || !left || div == Division::JUCO || p.cal.declare_plan == Some(true) {
                continue;
            }
            let free = if label + 1 >= 2006 { 1.0 } else { 0.3 };
            let starter_up = if p.last_role == Some(PlayingTime::Starter) && div != Division::FBS { 0.08 } else { 0.0 };
            if u < (1.2 * p.cal.lean + starter_up) * free * era {
                entrants.push((i, Why::Graduate));
                bars.insert(i, ((u / (free * era) - starter_up) / 1.2).max(-1.0));
            }
            continue;
        }
        if which == PortalWindow::Spring {
            // After spring ball: a backup who lost the battle, most often to
            // a newcomer who passed him (part D 20: the real spring window
            // draws about a quarter to a third of a cycle's entrants;
            // proposed, not confirmed: the winter rate when passed, half of
            // it otherwise).
            let passed = newcomer_best[c][p.player.position.index()] > p.player.overall();
            let f = if passed { 1.0 } else { 0.5 };
            if div != Division::JUCO
                && p.college_seasons < 4
                && matches!(p.last_role, Some(PlayingTime::Backup | PlayingTime::Rotation))
                && u < f * p.cal.lean * era
            {
                entrants.push((i, Why::SpringDepth));
                bars.insert(i, u / (f * era));
            }
            continue;
        }
        // A player whose eligibility ends with this season has nowhere to
        // play next year: the season in play counts before January 2
        // settles it (lane 10: seniors were entering with no year left).
        let done = super::college::no_season_left(p, w.programs[c].division, label);
        // His school drops football after this season (college history):
        // everyone with a season left is free to move, and nearly all do.
        if which == PortalWindow::Winter && !w.programs[c].plays(label + 1) && !done && p.cal.declare_plan != Some(true)
        {
            entrants.push((i, Why::ProgramDropped));
            continue;
        }
        if done || div == Division::JUCO || p.cal.declare_plan == Some(true) {
            continue;
        }
        let pos = p.player.position;
        let perf = p.last_performance.get().unwrap_or(0.0);
        // Standouts below FBS get noticed; richer programs quietly reach out first (never punished).
        if let Some(up) = moves_up(&medians, div, pos, perf) {
            let chance = move_up_chance(w, &w.programs[c], p, up, label) * era;
            if u < chance {
                entrants.push((i, Why::MoveUp));
                if up as usize + 1 < div as usize || matches!(div, Division::NAIA | Division::D3) {
                    moved_up_far += 1;
                }
                continue;
            }
        }
        // A kid steered to the wrong school decides once, after his first
        // year, whether to leave: on his lean, which his family's choice
        // pushed at fall camp (`STEERED_PUSH`).
        let steered = p.steered && p.player.age >= 18;
        // The lean built over the season (T3).
        // A coaching-change window after this cycle's winter window (your
        // February takeover, a head coach who left after it) draws only from
        // the players who stayed through it: the share the change adds, over
        // those who stayed, on a fresh draw of its own (the winter window's
        // draw already said he stayed; a career's own seed changes it too).
        if told.contains(&i) {
            if super::folk::roster_call::told_goes(seed, p.player.id) {
                entrants.push((i, Why::Told));
            } else if steered {
                steered_stays.push(i);
            }
            continue;
        }
        // The told men's places come out of the lean draws, never out of what
        // waits for a starter elsewhere (`elsewhere`).
        let k =
            if p.cal.lean > 0.0 { 1.0 - (1.0 - flow[c]) * super::elsewhere::without(p) / p.cal.lean } else { flow[c] };
        let (go, bar) = match late {
            Some(open) => {
                let stayed = (lean_on(p, open) * era).min(1.0);
                let now = (p.cal.lean * era).min(1.0);
                let u = key_uniform(seed ^ 0x1A7E, p.player.id as u64);
                if stayed >= 1.0 {
                    (false, 0.0)
                } else {
                    (u < (now - stayed) / (1.0 - stayed), (u * (1.0 - stayed) + stayed) / era)
                }
            }
            None => (u < k * p.cal.lean * era, u / (k.max(1e-6) * era)),
        };
        if go {
            let changed = p.cal.lean_events.iter().any(|e| e.1 == super::college::COACH_GONE);
            entrants.push((
                i,
                if steered {
                    Why::Steered
                } else if let Some(why) = drawn(p) {
                    why
                } else if key_uniform(seed ^ 0x403E, p.player.id as u64) < super::stay_read::home_share(p) {
                    Why::Home
                } else if changed {
                    Why::CoachingChange
                } else {
                    Why::PlayingTime
                },
            ));
            bars.insert(i, bar);
            continue;
        }
        if steered {
            steered_stays.push(i);
        }
    }
    w.log.moved_up_far += moved_up_far;
    // Friends leaving (T3): a teammate from his high school going makes it easier to go.
    let mut gone_from: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    for &(i, _) in &entrants {
        let p = &w.people[i];
        gone_from.insert((p.college.unwrap_or(0), p.hs));
    }
    let entered: std::collections::HashSet<usize> = entrants.iter().map(|e| e.0).collect();
    if which == PortalWindow::Winter {
        for i in 0..n {
            let p = &w.people[i];
            if p.stage != Stage::College
                || entered.contains(&i)
                || p.cal.lean <= 0.0
                || p.cal.declare_plan == Some(true)
                || p.college.is_some_and(|c| super::college::no_season_left(p, w.programs[c].division, label))
                || p.college.is_some_and(|c| super::ncaa::service_owed(&w.programs[c], p, label))
            {
                continue;
            }
            let Some(c) = p.college else { continue };
            if !gone_from.contains(&(c, p.hs)) {
                continue;
            }
            let u = key_uniform(seed ^ 0x7EA, p.player.id as u64);
            if u < p.cal.lean * era * 1.15 {
                entrants.push((i, drawn(p).unwrap_or(Why::PlayingTime)));
                bars.insert(i, u / (era * 1.15));
                w.people[i].cal.lean_events.push((today, "a high school teammate left", 1.15));
            }
        }
    }
    // A steered kid who stayed has decided: his family's push comes out
    // of his lean for the rest of the cycle.
    let entered: std::collections::HashSet<usize> = entrants.iter().map(|e| e.0).collect();
    for i in steered_stays {
        if entered.contains(&i) {
            continue;
        }
        let p = &mut w.people[i];
        p.steered = false;
        if p.cal.lean_events.iter().any(|e| e.1 == STEERED_LEAN) {
            super::college::lean_push(p, today, STEERED_STAYS, 1.0 / STEERED_PUSH);
        }
    }
    // The AI's schools sell head starts on their stars moving up (C15).
    if which == PortalWindow::Winter {
        let movers: Vec<usize> = entrants.iter().filter(|e| e.1 == Why::MoveUp).map(|e| e.0).collect();
        super::folk::backchannel::ai_head_starts(w, &movers, label);
    }
    if which == PortalWindow::Graduate {
        w.log.graduate_transfers += entrants.len() as u32;
    }
    // The market the staffs' calls read (staff urgency): the window's
    // entrants at each level's marks.
    if matches!(which, PortalWindow::Winter | PortalWindow::Spring) {
        let marks = super::folk::roster_call::LevelMarks::of(w);
        let idx: Vec<usize> = entrants.iter().map(|e| e.0).collect();
        super::folk::roster_call::record_supply(w, label, &marks, &idx);
    }
    if entrants.is_empty() {
        return;
    }
    // Dates: stars and standouts enter on the first days and decide fast.
    let len = today.days_to(close).max(0) as f64;
    // This window's entrants, and an earlier window's still looking (minor
    // bug 337): both are leaving their programs.
    let mut leaving: std::collections::HashSet<usize> = entrants.iter().map(|e| e.0).collect();
    leaving.extend(w.people.iter().enumerate().filter(|(_, p)| p.cal.portal.is_some()).map(|(i, _)| i));
    let mut by_day: std::collections::BTreeMap<Date, u32> = std::collections::BTreeMap::new();
    let mut serious = std::collections::HashSet::new();
    let mut events = Vec::new();
    // Teams still alive for the title (T3, the 2024-25 rule): their
    // entrants play the run out and are held until the season is over (a
    // loss or the title), then enter within five days of that last game.
    // Bowl teams' entrants sit the bowl out.
    let field = w.rules.cfp_teams as usize;
    let alive: Vec<bool> = match w.college.as_ref() {
        Some(cs) => (0..w.programs.len()).map(|t| super::college::still_contending(cs, t, field)).collect(),
        None => vec![false; w.programs.len()],
    };
    // Before the windows (part D 21) a player left once his own season was
    // over: each team's entrants follow its last game, bowl included.
    use crate::calendar::rules::TransferRule;
    let no_windows =
        matches!(rule, TransferRule::Permission | TransferRule::OpenPortal) && which == PortalWindow::Winter;
    let last_game: Vec<Date> = match (no_windows, w.college.as_ref()) {
        (true, Some(cs)) => {
            let mut v = vec![today; w.programs.len()];
            for g in &cs.games {
                for t in [g.home, g.away] {
                    v[t] = v[t].max(g.date);
                }
            }
            v
        }
        _ => vec![today; w.programs.len()],
    };
    let mut held: Vec<Held> = Vec::new();
    let mut cs_out: Vec<u32> = Vec::new();
    let mine = talks_first(w);
    let mut ask: Vec<(usize, Date, i32, Why, f64)> = Vec::new();
    for &(i, why) in &entrants {
        let c = w.people[i].college.unwrap();
        let div = w.programs[c].division;
        w.log.portal_by_division[div as usize] += 1;
        let p = &w.people[i];
        let perf = p.last_performance.get().unwrap_or(p.player.overall());
        let q = clamp(
            (perf - medians[div as usize][p.player.position.index()]) / 10.0 + 0.4 + 0.1 * p.stars as f64,
            0.0,
            1.0,
        );
        let id = p.player.id as u64;
        let entered_on = if matches!(why, Why::Dismissed | Why::Cut) {
            today
        } else if no_windows {
            // Within about three weeks of his last game, sooner for the best.
            let after = last_game[c].max(today);
            after.add(1 + (20.0 * (1.0 - q).same_powi(2) * key_uniform(seed ^ 0xE7, id)).floor() as i32)
        } else {
            today.add((len * (1.0 - q).same_powi(2) * key_uniform(seed ^ 0xE7, id)).floor() as i32)
        };
        let decide_in = 3 + (22.0 * (1.0 - q) * key_uniform(seed ^ 0xD7, id)).round() as i32;
        if why == Why::Dismissed && serious_matter(w, i) {
            serious.insert(i);
        }
        // Told he has no future here (or to play elsewhere): no talk to ask
        // for, he enters on the window's day (playtest bug 15, `folk::future`).
        let bar = bars
            .get(&i)
            .copied()
            .filter(|_| mine == Some(c) && super::folk::future::decided(&w.people[i]) != Some(true));
        if alive[c]
            && !matches!(why, Why::Dismissed | Why::Cut)
            && !matches!(which, PortalWindow::Spring | PortalWindow::Graduate)
        {
            let extra = (5.0 * key_uniform(seed ^ 0xE8, id)).floor() as i32;
            held.push(Held { person: i, program: c, window_day: entered_on, extra, decide_in, why, bar });
            // On hold: no day yet, and no decision due until he is released.
            w.people[i].cal.portal = Some(super::PortalEntry {
                entered: HELD,
                decide_by: HELD,
                why: why.reason(),
                held: true,
                looking: false,
            });
            continue;
        }
        // Your own player asks to see you first and decides on his day.
        if let Some(bar) = bar {
            ask.push((i, entered_on, decide_in, why, bar));
            continue;
        }
        cs_out.push(id as u32);
        *by_day.entry(entered_on).or_default() += 1;
        events.extend(enter_portal(w, i, c, entered_on, entered_on.add(decide_in), why, None));
    }
    for e in events {
        w.calendar.post(e);
    }
    w.log.portal_entries += (entrants.len() - held.len() - ask.len()) as u32;
    w.log.portal_by_day.extend(by_day);
    // Players still to play a bowl or playoff game sit it out.
    if let Some(cs) = w.college.as_mut() {
        for id in cs_out {
            cs.out.insert(id, "entered the transfer portal");
        }
    }
    let text = match which {
        PortalWindow::Winter => format!("The transfer window opens until {}.", date_text(close)),
        PortalWindow::Spring => format!("The spring transfer window opens until {}.", date_text(close)),
        PortalWindow::Graduate => format!("{} graduates look for a last season elsewhere.", entrants.len()),
        PortalWindow::CoachChange => {
            format!("Players at programs with a new head coach may enter the portal until {}.", date_text(close))
        }
    };
    let loud = if which == PortalWindow::CoachChange { Loudness::Medium } else { Loudness::Big };
    w.calendar.post(Event::new(today, CalLevel::College, Kind::Window, loud, text).rule("NCAA: transfer window"));
    // The market every entrant shops in.
    let pn = w.programs.len();
    let MarketRooms { open, backups_best, depth, view, nil_pool, unproven, bars, form } = market_rooms(w, &leaving);
    let mut market = PortalMarket {
        label,
        season: label + 1,
        serious,
        medians,
        lifts: bid_lifts(w),
        bars,
        cuts: [None; 3],
        open,
        backups_best,
        depth,
        adds: vec![0; pn],
        nil_pool,
        view,
        held,
        filled: vec![[0; POSITION_COUNT]; pn],
        unproven,
        files: Vec::new(),
        form,
    };
    // Entrants from an earlier window still deciding keep their place in
    // line, and playoff entrants stay on hold.
    if let Some(old) = w.portal_market.take() {
        market.adds = old.adds;
        market.held.extend(old.held);
        // An earlier entrant still shopping keeps his record, and the
        // spots the cycle's transfers filled stay filled (minor bug 337).
        market.serious.extend(old.serious);
        // The staffs keep what they made of the men still shopping.
        market.files = old.files;
        if old.filled.len() == pn {
            market.filled = old.filled;
            market.keep_filled();
        }
    }
    w.portal_market = Some(market);
    let asked: std::collections::HashSet<usize> = ask.iter().map(|x| x.0).collect();
    w.portal_pending.extend(entrants.iter().map(|e| e.0).filter(|i| !asked.contains(i)));
    let counted = counted_rosters(w, label + 1);
    let cuts = w.portal_market.as_ref().map(|m| market_cuts(w, m, &counted));
    if let (Some(m), Some(cuts)) = (w.portal_market.as_mut(), cuts) {
        m.cuts = cuts;
    }
    ask_first(w, ask);
}

/// Every program's room in the portal market, without the players leaving
/// (`leaving`): its open starting spots, its best backups, its depth by
/// play and its roster view and NIL pool.
struct MarketRooms {
    open: Vec<[usize; POSITION_COUNT]>,
    backups_best: Vec<[f64; POSITION_COUNT]>,
    depth: Vec<Vec<Vec<f64>>>,
    view: RosterView,
    nil_pool: Vec<f64>,
    unproven: super::nil_bid::Unproven,
    bars: DepthBars,
    form: Vec<[f32; POSITION_COUNT]>,
}

/// The kinds of school a transfer's play is measured at: the divisions, and
/// FBS's power conferences apart from the rest of it.
const TRANSFER_LEVELS: usize = DIVISION_COUNT + 1;

fn transfer_level(prog: &Program, year: i32) -> usize {
    if prog.division == Division::FBS && prog.power_conference(year) { DIVISION_COUNT } else { prog.division as usize }
}

/// What a staff asks of a transfer: to be as good as the depth schools like
/// it have at his spot, its backups and rotation men. Most transfers come as
/// depth. Until 2026-12-24 the bar was the weakest quarter of a division's
/// starters, one bar for all of FBS, for everyone: a Power 4 school's own
/// backups fell under it, five FCS entrants in six had no staff in
/// Division I after them, and Power 4 schools called next to no young man.
/// A man with one season left has to beat the typical man there today; one
/// with more has time to, so he has to belong with the lower half. Sizes
/// proposed, not confirmed.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct DepthBars {
    /// By level and spot: the lower quarter and the middle of the depth.
    by: Vec<[[f32; 2]; POSITION_COUNT]>,
    /// What a season adds to a Division I man's play, by the last two each
    /// of them showed.
    climb: f64,
}

impl DepthBars {
    /// From each level's depth by play. Where a level has nobody at a spot
    /// there is no depth to compare him with, and no staff calls him on it.
    fn new(mut depth: Vec<[Vec<f64>; POSITION_COUNT]>, climb: f64) -> DepthBars {
        let at = |v: &[f64], q: usize| v.get(v.len() * q / 4).map_or(99.0, |&x| x as f32);
        let by = depth
            .iter_mut()
            .map(|spots| {
                std::array::from_fn(|k| {
                    let v = &mut spots[k];
                    v.sort_by(|a, b| a.same_cmp(b));
                    [at(v, 1), at(v, 2)]
                })
            })
            .collect();
        DepthBars { by, climb }
    }

    /// The least play a school of `level` takes at spot `k` from a man with
    /// `left` seasons to play.
    fn at(&self, level: usize, k: usize, left: u32) -> f64 {
        self.by.get(level).map_or(f64::NEG_INFINITY, |b| b[k][(left < 2) as usize] as f64)
    }

    /// What a man is worth to a school of `level` at spot `k`, over the
    /// typical depth there: his play and what he adds on average over the
    /// `left` seasons he would be there, as a staff grades a recruit
    /// (`jan_worth`).
    fn worth(&self, level: usize, k: usize, play: f64, left: u32) -> f64 {
        let typical = self.by.get(level).map_or(0.0, |b| b[k][1] as f64);
        play + self.climb * 0.5 * left.saturating_sub(1) as f64 - typical
    }
}

/// Division I's levels, the best first: the power conferences, the rest of
/// FBS and FCS, whose staffs work the whole country's portal (`in_reach`).
const NATIONAL: [usize; 3] = [DIVISION_COUNT, Division::FBS as usize, Division::FCS as usize];

/// How many men the staffs of a level call for each place there and above it:
/// some of the men they call go elsewhere. Proposed, not confirmed.
const CALLS_A_PLACE: f64 = 1.3;

/// How good a man the staffs of each Division I level hold out for today: a
/// staff knows who is in the portal and how many places schools like it and
/// better ones have left, and doesn't spend one on a man while better men
/// are there for it. Until 2026-12-24 no staff compared entrants: whoever
/// cleared its bar and decided first took the place, and Division II's
/// standouts, whose raw play put them first in line, took five to six places
/// at every FBS school (real one or two) while Power 4 backups found none.
/// None where the places outnumber the men.
fn market_cuts(w: &World, mk: &PortalMarket, counted: &[usize]) -> [Option<f64>; 3] {
    let mut places = [0usize; 3];
    for (j, prog) in w.programs.iter().enumerate() {
        let level = transfer_level(prog, w.year);
        let Some(l) = NATIONAL.iter().position(|&x| x == level) else { continue };
        if prog.plays(mk.season) && super::ncaa::takes_transfers(prog) {
            places[l] += super::ncaa::roster_limits(prog, mk.season).0.saturating_sub(counted[j]);
        }
    }
    let men: Vec<Called> = w
        .portal_pending
        .par_iter()
        .filter_map(|&i| {
            let p = &w.people[i];
            let from = w.programs[p.college?].division;
            let play = super::nil_bid::market_read(w, p, &mk.unproven) - competition_discount(from);
            // The seasons he would play at each level.
            let left = portal_left(w, mk, i);
            let gets =
                [Division::FBS, Division::FBS, Division::FCS].map(|d| portal_files::gets(left, would_sit(w, p, d)));
            Some((p.player.position.index(), play, gets))
        })
        .collect();
    cut_by_level(&mk.bars, places, &men)
}

/// An entrant as [`cut_by_level`] reads him: his spot, his play less his old
/// level's discount, the seasons he would play at each of [`NATIONAL`].
type Called = (usize, f64, [u32; 3]);

/// The cuts for these `men` and the places each level has left.
fn cut_by_level(bars: &DepthBars, places: [usize; 3], men: &[Called]) -> [Option<f64>; 3] {
    let mut called = 0.0;
    std::array::from_fn(|l| {
        called += places[l] as f64 * CALLS_A_PLACE;
        let level = NATIONAL[l];
        let here = competition_discount(if l == 2 { Division::FCS } else { Division::FBS });
        let mut worth: Vec<f64> =
            men.iter().map(|&(k, play, left)| bars.worth(level, k, play + here, left[l])).collect();
        worth.sort_by(|a, b| b.same_cmp(a));
        worth.get(called as usize).copied()
    })
}

fn market_rooms(w: &World, leaving: &std::collections::HashSet<usize>) -> MarketRooms {
    let pn = w.programs.len();
    // Every man as an entrant can see him (Cain 2026-12-12): one who
    // hasn't played by his stars, never by his ratings.
    let unproven = super::nil_bid::Unproven::read(w);
    let perf_of = |p: &Person| super::nil_bid::market_read(w, p, &unproven);
    let mut open = vec![[0usize; POSITION_COUNT]; pn];
    let mut backups_best = vec![[f64::NEG_INFINITY; POSITION_COUNT]; pn];
    let mut depth: Vec<Vec<Vec<f64>>> = vec![vec![Vec::new(); POSITION_COUNT]; pn];
    let mut level: Vec<[Vec<f64>; POSITION_COUNT]> = vec![Default::default(); TRANSFER_LEVELS];
    // What a season adds, over the Division I men with two to compare.
    let mut climb = (0.0, 0usize);
    for (j, prog) in w.programs.iter().enumerate() {
        let tier = transfer_level(prog, w.year);
        let mut returning = [0usize; POSITION_COUNT];
        for &i in prog.roster.iter().filter(|i| !leaving.contains(i)) {
            let p = &w.people[i];
            let k = p.player.position.index();
            depth[j][k].push(perf_of(p));
            if p.last_role == Some(PlayingTime::Starter) {
                returning[k] += 1;
            } else {
                backups_best[j][k] = backups_best[j][k].max(perf_of(p));
            }
            if matches!(p.last_role, Some(PlayingTime::Backup | PlayingTime::Rotation)) {
                level[tier][k].push(perf_of(p));
            }
            if matches!(prog.division, Division::FBS | Division::FCS) {
                let mut shown =
                    p.player.history.iter().rev().filter(|h| h.level.is_college()).filter_map(|h| h.performance.get());
                if let (Some(now), Some(then)) = (shown.next(), shown.next()) {
                    climb = (climb.0 + now - then, climb.1 + 1);
                }
            }
        }
        for pos in Position::ALL {
            let slots = prog.installed.places(pos).starters;
            // A staff that wants a man over the starter it has (staff
            // urgency) has the spot on its board too.
            let over = super::folk::roster_call::over_at(w, j, pos.index());
            open[j][pos.index()] = (slots.saturating_sub(returning[pos.index()]) + over).min(slots);
            depth[j][pos.index()].sort_by(|a, b| b.same_cmp(a));
        }
    }
    let mut view = RosterView::new(&w.programs, &w.people, leaving);
    view.read_public(w, leaving, super::eligibility::next_season(w));
    let nil_medians = nil_medians(w);
    let nil_pool: Vec<f64> = (0..pn).map(|j| nil_pool(w, j, leaving, &nil_medians)).collect();
    // The starters' seasons against what they are today.
    let starters = w.programs.iter().flat_map(|prog| {
        prog.roster.iter().map(|&i| &w.people[i]).filter(|p| p.last_role == Some(PlayingTime::Starter)).filter_map(
            |p| {
                let play = p.last_performance.get()?;
                Some((prog.division, p.player.position.index(), play - p.player.overall()))
            },
        )
    });
    let form = portal_files::form(starters);
    MarketRooms {
        open,
        backups_best,
        depth,
        view,
        nil_pool,
        unproven,
        bars: DepthBars::new(level, climb.0 / climb.1.max(1) as f64),
        form,
    }
}

/// The portal market read again from today's rosters (minor bug 337):
/// entrants shop until fall camp, and through the spring the rooms change
/// (signing day's book, players who leave, the freshmen who enroll in
/// June). The landings so far are on the rosters; the cycle's count of
/// adds per program stays.
pub(crate) fn refresh_market(w: &mut World) {
    if w.portal_market.is_none() || w.portal_pending.is_empty() {
        return;
    }
    w.rebuild_rosters();
    let leaving: std::collections::HashSet<usize> =
        w.people.iter().enumerate().filter(|(_, p)| p.cal.portal.is_some()).map(|(i, _)| i).collect();
    let rooms = market_rooms(w, &leaving);
    if let Some(m) = w.portal_market.as_mut() {
        m.open = rooms.open;
        m.backups_best = rooms.backups_best;
        m.depth = rooms.depth;
        m.view = rooms.view;
        m.nil_pool = rooms.nil_pool;
        m.unproven = rooms.unproven;
        m.bars = rooms.bars;
        m.form = rooms.form;
        m.keep_filled();
    }
}

/// Tests: the room at `j` as signing day's read of every program weighs it
/// for `i` (`RosterView::open`), to set against `spot_room::open`.
#[cfg(test)]
pub(crate) fn signing_room(w: &World, i: usize, j: usize) -> f64 {
    let none = std::collections::HashSet::new();
    let mut v = RosterView::new(&w.programs, &w.people, &none);
    let p = &w.people[i];
    v.read_public(w, &none, super::spot_room::arrival(w, p));
    v.open(j, i, p.player.position, super::spot_room::me(w, i, j), super::spot_room::horizon(w, p))
}

/// A file from before room read lane RR2 holds a portal market whose rooms
/// have no public read: they are read once as the file loads.
pub(crate) fn market_after_load(w: &mut World) {
    let Some(mk) = w.portal_market.as_ref() else { return };
    let leaving: std::collections::HashSet<usize> =
        w.people.iter().enumerate().filter(|(_, p)| p.cal.portal.is_some()).map(|(i, _)| i).collect();
    // From before 2026-12-24: the bar a transfer has to clear, and how a
    // season reads against what a man is.
    if mk.bars.by.is_empty() || mk.form.is_empty() {
        let rooms = market_rooms(w, &leaving);
        if let Some(m) = w.portal_market.as_mut() {
            m.bars = rooms.bars;
            m.form = rooms.form;
        }
    }
    let Some(mk) = w.portal_market.as_ref() else { return };
    if mk.view.public.len() == w.programs.len() {
        return;
    }
    let mut view = mk.view.clone();
    view.read_public(w, &leaving, super::eligibility::next_season(w));
    if let Some(m) = w.portal_market.as_mut() {
        m.view = view;
    }
}

/// The people list is compacted on signing day (`World::compact`): the
/// entrants still shopping and the market's held players follow their new
/// places; the market's rooms are read again after (`refresh_market`).
pub(crate) fn remap_people(w: &mut World, map: &[Option<usize>]) {
    let at = |i: usize| map.get(i).copied().flatten();
    w.portal_pending = w.portal_pending.iter().filter_map(|&i| at(i)).collect();
    if let Some(m) = w.portal_market.as_mut() {
        m.held.retain_mut(|h| at(h.person).map(|i| h.person = i).is_some());
        m.serious = m.serious.iter().filter_map(|&i| at(i)).collect();
    }
}

/// Fall camp (minor bug 337): an entrant still without a school decides
/// now, as he would have on his own day: his old school may take him back,
/// or he leaves football.
pub(crate) fn portal_camp(w: &mut World) {
    if !w.portal_pending.is_empty() {
        portal_day(w, true);
    }
}

/// How a portal entrant weighs playing on two levels down or more: he goes
/// with chance (love of the game / 20) to this power, about 0.3 on average
/// (minor bug 99, proposed, not confirmed).
const STEP_DOWN_POW: f64 = 2.0;

/// The footprint a Division II, NAIA or Division III staff reads an entrant
/// from in the portal (minor bug 246): his home inside about four fifths of
/// its region. Proposed, not confirmed.
const SMALL_PORTAL_REACH: f64 = 0.2;

/// Whether program `j`'s staff works the portal where entrant `i` (leaving
/// program `c`) is: a Division II, NAIA or Division III staff works its own
/// region (minor bug 246), an entrant from inside its footprint or one
/// playing in its state; everyone above works the whole country. The
/// market's suitors and your staff's portal tape (lane J11) read it.
pub(crate) fn in_reach(w: &World, j: usize, i: usize, c: usize) -> bool {
    let prog = &w.programs[j];
    !matches!(prog.division, Division::D2 | Division::NAIA | Division::D3)
        || prog.footprint[w.people[i].home_state] >= SMALL_PORTAL_REACH
        || prog.state == w.programs[c].state
}

/// Whether an entrant who left a school of `from` for this reason plays on
/// at one of `to`: a dismissed man starts over a level down or at a junior
/// college (at his own level when the matter wasn't serious and he `starts`
/// there), a cut one at his level or below, one whose play outgrew his level
/// above it. Anyone else plays where his play is good enough.
fn goes(why: Why, from: Division, to: Division, serious: bool, starts: bool) -> bool {
    let (from, to) = (from as usize, to as usize);
    match why {
        Why::Dismissed => to > from || (to == from && !serious && starts),
        Why::Cut => to >= from,
        Why::MoveUp => to < from,
        _ => true,
    }
}

/// One program that wants an entrant, as he weighs it: (program, his
/// utility there, the money it would pay him, the role he'd have, his play
/// over the level's starters at his spot, what the room at his spot there
/// adds: [`RosterView::fit`], the job's own term beyond the program's
/// playing time grade), and an AI program's bid behind its money (the new
/// NIL scheme: what it pays to win him, before NIL Go; None for yours).
type Suitor = (usize, f64, f64, PlayingTime, f64, f64, Option<f64>);

/// What a portal decision reads besides the entrant himself: the day's
/// rosters, your offers and the head starts behind him.
struct Shop<'a> {
    norms: &'a super::systems::SystemNorms,
    pwant: Option<&'a fo::college::PortalWants>,
    bonds: &'a std::collections::HashMap<(u32, usize), f64>,
    /// Entrants a placement call made a staff look at (Ground's favors,
    /// lane G11b; empty while they are switched off).
    looked: &'a std::collections::HashSet<(u32, usize)>,
    counted: &'a [usize],
    adds: &'a [usize],
    /// Each program's commitments holding a place next fall: a full AI
    /// roster can push its weakest one off for a transfer it wants
    /// (`portal_room`).
    held: &'a super::portal_room::Held,
    season: i32,
    /// Your staff's portal board when it works the portal for you (lane
    /// J11): your program and the entrants its reads call fits (sorted
    /// ids). None without a college seat.
    board: Option<(usize, &'a [u32])>,
}

/// Who wants an entrant (11.16) and what each program means to him: a
/// program where he would make the two-deep next season (proposed, not
/// confirmed); one with an open starting spot reaches out to anyone who
/// beats the backups it has left (fix list 1.10). Nobody else calls. His
/// decision day reads it (`portal_day`), and so does your staff's read of
/// his race while he shops (`portal_race`), by the same code.
#[allow(clippy::too_many_arguments)]
fn suitors(
    w: &World,
    mk: &PortalMarket,
    s: &Shop,
    i: usize,
    c: usize,
    why: Why,
    serious: bool,
    followed: Option<usize>,
) -> Vec<Suitor> {
    let pn = w.programs.len();
    let p0 = &w.people[i];
    let from = w.programs[c].division;
    let pos = p0.player.position;
    let k = pos.index();
    let perf = super::nil_bid::market_read(w, p0, &mk.unproven);
    let medians = mk.medians;
    let median = |d: Division| medians[d as usize][k];
    let left = portal_left(w, mk, i);
    let slots = |j: usize| w.programs[j].installed.places(pos).starters;
    let (counted, today_adds, bonds, pwant, norms, season) = (s.counted, s.adds, s.bonds, s.pwant, s.norms, s.season);
    // Sandbox mode (test switches): your offers land past your roster
    // limit, and NIL Go clears your collective's deals in full.
    let lift = w.sandbox(super::sandbox::Switch::RosterLimits);
    let go_free = nil_go_free(w);
    // Your program: every NIL dollar there is yours (Cain 2026-11-08).
    let yours = fo::college::paying(w);
    // A transfer weighs money more than the recruit he was (F3).
    let money = TransferMoney::of(w, mk, i);
    let wr: &World = w;
    // His injuries and trouble, which every staff that calls has asked about.
    let record = super::recruit_risk::record(w, p0);
    // His first days are over, and the staffs have had their nights at the
    // tape (`portal_files`).
    let called = mk.worked() && p0.cal.portal.is_some_and(|e| e.entered.add(portal_files::CALL_DAYS) <= w.today);
    // Where he would sit out his first season, and what the room is to him
    // over the seasons he has.
    let sits_at = sits_by_level(w, p0);
    let room_there = |j: usize, d: Division, me: f64, h: u8| {
        let (wants, early) = (&p0.family.own_wants, early_weight(p0.stars));
        if sits_at[d as usize] {
            mk.view.after_a_year(j, i, pos, wants, me, h, early)
        } else {
            (mk.view.open(j, i, pos, me, h), mk.view.fit(j, i, pos, wants, me, h, early))
        }
    };
    let mut out = (0..pn)
        .into_par_iter()
        .filter_map(|j| {
            // The service academies take no transfers (`ncaa::takes_transfers`):
            // no staff there calls him, yours included, and no tie, placement
            // or old coach of his opens that door.
            if !super::ncaa::takes_transfers(&wr.programs[j]) {
                return None;
            }
            let d = wr.programs[j].division;
            // A junior college plays nobody who has used its two seasons
            // (`eligibility::juco_open`), whoever knows him there.
            if d == Division::JUCO && !super::eligibility::juco_open(&wr.people[i]) {
                return None;
            }
            // Nobody moves to sit out the last season he has (`would_sit`).
            let sits = sits_at[d as usize];
            if sits && left < 2 {
                return None;
            }
            let bond = bonds.get(&(wr.people[i].player.id, j)).copied().unwrap_or(0.0);
            // Your offer (lane 10): your program has room for him if its
            // roster does, by the same level rules, and he weighs it by
            // the same wants, with your NIL money and the ties you built.
            if let Some(m) =
                pwant.filter(|m| m.program == j && (!m.staff || m.offers.contains_key(&wr.people[i].player.id)))
            {
                let o = m.offers.get(&wr.people[i].player.id)?;
                let limit = super::ncaa::roster_limits(&wr.programs[j], season).0;
                if j == c || (!lift && !o.forced && counted[j] + today_adds[j] >= limit) {
                    return None;
                }
                // His old head coach's new school takes him at any level (minor bug 86).
                if !(followed == Some(j) && why != Why::Dismissed) && !goes(why, from, d, serious, true) {
                    return None;
                }
                let p = &wr.people[i];
                let (role, nil, perf, edge) = place_at(wr, mk, i, from, j, Some((o.nil, o.coll)));
                // Your term weighs with him as an AI school's does (item 12).
                let nil = nil * super::nil_bid::term_weight(super::nil_bid::guarantee(p), o.years) * super::dealing::said(wr, j, i);
                // His room there as he reads it (room read lane RR2), over
                // the seasons he has left.
                let me = super::spot_room::me(wr, i, j);
                let h = super::spot_room::horizon(wr, p);
                let (room, fit) = room_there(j, d, me, h);
                // His bond with your staff (program fortunes item 4): what
                // your coaches built recruiting him out of high school, and
                // your staff's calls when you didn't make your own.
                let (calls, old) = super::fortunes::transfer_bond(wr, i, j);
                let mut u = utility(
                    norms,
                    &wr.high_schools,
                    p,
                    &p.family.own_wants,
                    &wr.programs[j],
                    wr.year,
                    nil,
                    0.6,
                    room,
                    TRANSFER_HOME,
                ) + fit
                        + o.bond
                        + bond
                        + old
                        + if o.called { 0.0 } else { calls }
                        // The Headhunter's First Call.
                        + super::ten::headhunter::transfer_lean(wr, p, j)
                        + money.extra(nil);
                // What you promised him, as far as he believes it, and your
                // staff's call when it works the portal and you didn't call.
                if let Some(kind) = o.promise {
                    u += super::folk::dialogue::promise_pull(wr, i, kind, role, perf, starter_bar(mk, j, k, slots(j))).0;
                }
                if m.staff && !o.called {
                    u += super::folk::dialogue::staff_call(wr, i, j, role, nil);
                }
                return Some((j, u, nil, role, edge, fit, None));
            }
            // What its own staff makes of him, once it has watched him
            // (`portal_files`), else his season as everyone reads it. After
            // his first days it is only still after him when it has, or
            // when it has a tie to him. Your board is your staff's own.
            let own = mk.own(j, p0.player.id);
            let tie = bond != 0.0 || followed == Some(j) || s.looked.contains(&(p0.player.id, j));
            if own.is_none() && called && !tie && s.board.is_none_or(|b| b.0 != j) {
                return None;
            }
            // His play read at that program's level (part D 15): D2 play
            // is discounted against FBS and FCS the way FCS play is
            // against FBS.
            let perf = own.unwrap_or(perf) - competition_discount(from) + competition_discount(d);
            // The year he sits is one his new staff doesn't get.
            let gets = portal_files::gets(left, sits);
            // Your staff's portal board reads his file itself.
            if let Some(r) = record.as_ref().filter(|_| s.board.is_none_or(|b| b.0 != j)) {
                let worry = super::recruit_risk::worry(super::recruit_risk::stance(wr, j), p0.player.id, r, true);
                if super::recruit_risk::out_on_transfer(worry, perf - median(d)) && bond == 0.0 && followed != Some(j) {
                    return None;
                }
            }
            // What it heard of how he works: whether it calls and what it
            // pays, never where he'd play.
            let heard = perf + super::character::college(wr, j, p0, left);
            let ahead = mk.depth[j][k].iter().take_while(|&&v| v >= perf).count();
            let limit = super::ncaa::roster_limits(&wr.programs[j], season).0;
            // A program with room on its roster also takes an entrant as
            // its third man at the spot (part B 9).
            let room = counted[j] + today_adds[j] + 5 <= limit;
            let deep = if room { 3 } else { 2 };
            // Your staff working the portal for you (lane J11) goes after
            // the men on its portal board, the ones its own reads call fits
            // at the positions the needs map calls thin or a hole, and no
            // one else: never by the market's read of his season.
            let board = s.board.filter(|b| b.0 == j).map(|b| b.1);
            let wanted = match board {
                Some(fits) => fits.binary_search(&wr.people[i].player.id).is_ok(),
                None => {
                    // A man who sits next fall fills no hole there next fall.
                    ahead < deep * slots(j) || (!sits && mk.open[j][k] > 0 && heard > mk.backups_best[j][k])
                }
            };
            // No count of transfers stops a staff: only its places under
            // the roster limit and whether he'd make its two-deep (realism
            // audit item 11, Cain 2026-11-15: "if there are no boundaries,
            // there are no boundaries"). Before, an AI staff stopped at ten
            // a cycle until the House limit, a stand-in from the world's
            // first build; real portal-heavy programs took 20-30 a cycle in
            // 2022-24, Colorado about 50 in 2023.
            if (!wanted && bond == 0.0) || j == c {
                return None;
            }
            // A roster its commitments fill to the limit can still make
            // room for him: its staff may push its weakest commitment at
            // his spot off (`portal_room`), read below once he'd have a role
            // there. One push frees one place, so a roster already over its
            // limit has none to give, and your own school's pulls are yours.
            let full = counted[j] + today_adds[j] >= limit;
            if full && (counted[j] + today_adds[j] > limit || super::front_office::program(wr) == Some(j)) {
                return None;
            }
            // A Division II, NAIA or Division III staff works the portal
            // in its own region (minor bug 246): an entrant from inside its
            // footprint, one playing in its state, or one it has ties to.
            // Every program that had a place for him called before, so a
            // transfer down drew offers from the whole country and 19% of
            // Division III's transfers came from 1,000 miles or more.
            // Proposed, not confirmed.
            if !in_reach(wr, j, i, c) && bond == 0.0 && !s.looked.contains(&(wr.people[i].player.id, j)) {
                return None;
            }
            // His old head coach's new school takes him at any level (minor bug 86).
            let allowed = (followed == Some(j) && why != Why::Dismissed)
                || goes(why, from, d, serious, perf >= median(d));
            // As good as what schools like it hold out for
            // (`PortalMarket::clears`). Your staff's board has its own bar,
            // from its reads.
            let level = transfer_level(&wr.programs[j], wr.year);
            let floored = board.is_none() && bond == 0.0 && mk.clears(level, k, heard, gets) < 0.0;
            if !allowed || floored {
                return None;
            }
            let p = &wr.people[i];
            let role = role_at(ahead, slots(j));
            if full && s.held.pushes(wr, j, i, role, perf - median(d)).is_none() {
                return None;
            }
            // Its top bid for him (the new NIL scheme, items 5-7), priced
            // against the others below once every suitor is known.
            let (school, coll, gross) = portal_nil(wr, j, p, (role, perf - median(d)), &mk.lifts, go_free == Some(j));
            // Your staff working the portal for you names no money: only
            // you do (Cain 2026-11-08, "I want the only offering control"),
            // so a man it brings in weighs the place alone.
            let (nil, bid) =
                if yours == Some(j) { (0.0, None) } else { ((school + coll) * rich(j), Some(gross * rich(j))) };
            // Its staff calls him within hours of his name going in (portal
            // recruiting): his position coach's pitch, as yours makes it.
            let me = super::spot_room::me(wr, i, j);
            let h = super::spot_room::horizon(wr, p);
            let (room, fit) = room_there(j, d, me, h);
            // His bond with the staff pitching him (program fortunes item
            // 4, Cain 2026-11-24): its calls at each coach's recruiting
            // rate, and what any of them built recruiting him out of high
            // school, so a coach who lost him gets him back more often.
            let (calls, old) = super::fortunes::transfer_bond(wr, i, j);
            let u = utility(norms, &wr.high_schools, p, &p.family.own_wants, &wr.programs[j], wr.year, nil, 0.6, room, TRANSFER_HOME)
                + fit
                + bond
                + calls
                + old
                + money.extra(nil)
                + super::folk::dialogue::staff_call(wr, i, j, role, nil)
                // Its head coach's word on his role, as far as he believes
                // it (promises lane P2).
                // Nobody can promise him next fall when he sits it.
                + super::folk::ai_promise::transfer(wr, i, j, role).filter(|_| !sits).map_or(0.0, |x| x.1);
            Some((j, u, nil, role, perf - median(d), fit, bid))
        })
        .collect::<Vec<Suitor>>();
    bid_for(wr, i, &mut out, &money, norms);
    out
}

/// The portal's bidding (the new NIL scheme, item 5): each AI program
/// that wants him comes in at its top bid; it pays the best rival's top
/// bid, never past its own, and while another program's place beats it,
/// the one behind raises to the least that wins him, up to its own top.
/// Each suitor's appeal is moved by the money terms only (his read of the
/// money, what a transfer weighs it by, the staff's call).
fn bid_for(w: &World, i: usize, out: &mut [Suitor], money: &TransferMoney, norms: &super::systems::SystemNorms) {
    let p = &w.people[i];
    let go_free = nil_go_free(w);
    let terms = |j: usize, role: PlayingTime, nil: f64| -> f64 {
        // The room's part is the same at any money, so it cancels.
        utility(norms, &w.high_schools, p, &p.family.own_wants, &w.programs[j], w.year, nil, 0.6, 0.0, TRANSFER_HOME)
            + money.extra(nil)
            + super::folk::dialogue::staff_call(w, i, j, role, nil)
    };
    // A suitor pays his buyout out of its bid (item 12: the school that
    // takes a man under contract pays it, on its own cap), and its term
    // weighs with him as a recruit's does.
    let buyout = p.cal.nil_buyout.max(0.0);
    // What its head coach and his position coach there talk him to
    // (`dealing`, delegation step 4): he is paid that much of his price, and
    // makes as much of it as of the whole.
    let pairs: Vec<(usize, f64)> =
        out.iter().filter(|s| s.6.is_some()).map(|s| (s.0, super::dealing::factor(w, s.0, i))).collect();
    let factor = |s: &Suitor| pairs.iter().find(|x| x.0 == s.0).map_or(1.0, |x| x.1);
    let weigh = |s: &Suitor, g: f64| -> f64 {
        cleared(
            &w.programs[s.0],
            &w.changes,
            w.today,
            (g - buyout).max(0.0),
            go_top(w, s.0, p, s.3, s.4),
            go_free == Some(s.0),
        ) * portal_term(w, p, s.3, s.4, money.left, g - buyout).1
            / factor(s)
    };
    // Each AI suitor's top bid and its appeal without the money terms.
    let tops: Vec<Option<f64>> = out.iter().map(|s| s.6).collect();
    let base: Vec<f64> = out.iter().map(|s| if s.6.is_some() { s.1 - terms(s.0, s.3, s.2) } else { 0.0 }).collect();
    let set = |s: &mut Suitor, k: usize, g: f64| {
        let nil = weigh(s, g);
        s.2 = nil;
        s.1 = base[k] + terms(s.0, s.3, nil);
        s.6 = Some(g);
    };
    let money_of = |k: usize, s: &Suitor| tops[k].unwrap_or(s.2);
    for k in 0..out.len() {
        let Some(top) = tops[k] else { continue };
        let rival = (0..out.len()).filter(|&x| x != k).map(|x| money_of(x, &out[x])).fold(0.0, f64::max);
        let j = out[k].0;
        let g = super::nil_bid::talked(top, rival * super::dealing::rival(w, j, i), factor(&out[k]));
        let g = fo::asking::pushed(w, p.player.id, j, g, top);
        set(&mut out[k], k, g);
    }
    // The bidding war: the program behind raises while it can win.
    for _ in 0..6 {
        let Some(lead) = (0..out.len()).max_by(|&a, &b| out[a].1.same_cmp(&out[b].1)) else { return };
        let bar = out[lead].1;
        let challenger = (0..out.len())
            .filter(|&k| k != lead && tops[k].is_some_and(|t| out[k].6.is_some_and(|g| t > g + 1.0)))
            .filter_map(|k| {
                let t = tops[k]?;
                let at_top = base[k] + terms(out[k].0, out[k].3, weigh(&out[k], t));
                (at_top > bar).then_some((at_top, k))
            })
            .max_by(|a, b| a.0.same_cmp(&b.0));
        let Some((_, k)) = challenger else { return };
        let (mut lo, mut hi) = (out[k].6.unwrap_or(0.0), tops[k].unwrap_or(0.0));
        for _ in 0..8 {
            let mid = 0.5 * (lo + hi);
            if base[k] + terms(out[k].0, out[k].3, weigh(&out[k], mid)) > bar {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        set(&mut out[k], k, hi);
    }
}

/// What a transfer weighs money by over the recruit he was (F3, Cain
/// 2026-11-12: "yes especially when coming from < FBS"). A recruit is
/// choosing where to grow up; a transfer knows what he is and how long he
/// has left. About twice on average for an FBS entrant, by his situation:
/// more with his last season ahead and no pro future, less for a real pro
/// prospect (the path to the league is his money), more for a man coming
/// from below FBS, whose first real money this is. Real: 62% of 377 FBS
/// players told On3 that NIL would factor into a transfer, where recruits
/// rank it sixth of seven reasons (sources in
/// `docs/reference/how-it-works/recruiting.md`). The sizes are proposed,
/// not confirmed, around the agreed average.
const TRANSFER_MONEY: f64 = 1.75;
/// With one season left and no pro future (half of it with two left).
const TRANSFER_LAST: f64 = 0.75;
/// A real pro prospect: his play six points or more over the FBS
/// starters at his spot (none at one point over).
const TRANSFER_PRO: f64 = 0.5;
/// Coming from below FBS.
const TRANSFER_UP: f64 = 0.4;

/// A transfer's money beyond `utility`'s own term for it.
struct TransferMoney {
    /// What he weighs money by over the recruit he was.
    more: f64,
    /// His own money weight ([`money_weights`]).
    weight: f64,
    /// His seasons left (a multi-year deal's term, item 12).
    left: u32,
    /// Everything he will have, money aside ([`lifetime_money`]).
    life: f64,
}

impl TransferMoney {
    fn of(w: &World, mk: &PortalMarket, i: usize) -> TransferMoney {
        TransferMoney::at(w, &w.people[i], transfer_money(w, mk, i), portal_left(w, mk, i))
    }

    fn at(w: &World, p: &Person, more: f64, left: u32) -> TransferMoney {
        let news = p.bg.news;
        TransferMoney {
            more,
            weight: money_weights(p, &p.family.own_wants, news).0,
            left,
            life: lifetime_money(p, w.year),
        }
    }

    /// What his clear top offer is worth per point of ln(ratio), at the
    /// portal's own size ([`TRANSFER_TOP_MONEY`]).
    fn top_weight(&self) -> f64 {
        lift_weight(TRANSFER_TOP_MONEY, self.weight, self.more)
    }

    /// `utility`'s money term again, `more` - 1 times.
    fn extra(&self, nil: f64) -> f64 {
        (self.more - 1.0) * self.weight * 1.5 * feel_against(self.life, nil)
    }

    /// The money that tops every other program's counts once more with a
    /// transfer too ([`top_money`]), by his heavier weight.
    fn top(&self, ranked: &mut [Suitor]) {
        let mut field = TopTwo::new();
        for r in ranked.iter() {
            field.add(r.0, r.2);
        }
        let weight = self.top_weight();
        for r in ranked.iter_mut() {
            r.1 += top_money(weight, r.2, field.other(r.0));
        }
    }
}

/// What a starter weighs money by before he enters (`elsewhere`), with the
/// portal's own numbers: a transfer's money weight ([`transfer_more`]) and
/// the clear top offer ([`top_money`]).
pub(crate) struct Purse(TransferMoney);

impl Purse {
    /// `left`: the seasons he has after this one; `over`: his play over the
    /// FBS starters at his spot.
    pub(crate) fn new(w: &World, i: usize, left: u32, over: Option<f64>) -> Purse {
        let p = &w.people[i];
        let more = if before_f3() { 1.0 } else { transfer_more(left, over, true) };
        Purse(TransferMoney::at(w, p, more, left))
    }

    /// What `there` is worth to him over `here`, a year's money each.
    pub(crate) fn over(&self, there: f64, here: f64) -> f64 {
        let t = &self.0;
        let feel = |x: f64| t.more * t.weight * 1.5 * feel_against(t.life, x);
        feel(there) - feel(here) + top_money(t.top_weight(), there, here)
    }
}

/// What program `j` is worth to player `p` with the money aside, on his own
/// wants ([`utility`]).
/// `i` is his place in the people; his room there is as he reads it
/// (`spot_room::open`).
pub(crate) fn place_appeal(w: &World, fits: &super::systems::PerSystem, i: usize, j: usize) -> f64 {
    let p = &w.people[i];
    let room = super::spot_room::open(w, i, j);
    utility_fit(fits, &w.high_schools, p, &p.family.own_wants, &w.programs[j], w.year, 0.0, 0.6, room, TRANSFER_HOME)
}

/// [`TRANSFER_MONEY`] for one entrant: his seasons left, his play read
/// against the FBS starters at his spot, the level he comes from.
fn transfer_money(w: &World, mk: &PortalMarket, i: usize) -> f64 {
    if before_f3() {
        return 1.0;
    }
    let p = &w.people[i];
    let from = p.college.map_or(Division::FBS, |c| w.programs[c].division);
    let median = mk.medians[Division::FBS as usize][p.player.position.index()];
    let play = super::nil_bid::market_read(w, p, &mk.unproven) - competition_discount(from);
    let left = portal_left(w, mk, i);
    transfer_more(left, median.is_finite().then_some(play - median), from == Division::FBS)
}

/// An entrant's seasons left to play. The season just played counts on
/// January 2 (`settle_eligibility`): a December entrant has it behind him
/// already.
fn portal_left(w: &World, mk: &PortalMarket, i: usize) -> u32 {
    let p = &w.people[i];
    let from = p.college.map_or(Division::FBS, |c| w.programs[c].division);
    let used = p.college_seasons + p.cal.count_pending as u32;
    let clock = (super::eligibility::clock_last(p) - mk.season + 1).max(0) as u32;
    super::eligibility::seasons_allowed(mk.season, from).saturating_sub(used).min(clock)
}

/// The term an AI suitor offers an entrant and the one he takes (the new
/// NIL scheme, item 12), with what it weighs against one year: (years,
/// weight).
fn portal_term(w: &World, p: &Person, role: PlayingTime, edge: f64, left: u32, money: f64) -> (u8, f64) {
    if money < super::nil_bid::TERM_FLOOR {
        return (1, 1.0);
    }
    let gv = super::nil_bid::guarantee(p);
    let t = super::nil_bid::term_taken(gv, super::nil_bid::transfer_term(w.today, role, edge, left));
    (t, super::nil_bid::term_weight(gv, t))
}

/// [`transfer_money`] from his situation: the seasons he has `left`, his
/// play `over` the FBS starters at his spot (None: no read), and whether
/// he comes from FBS.
pub(crate) fn transfer_more(left: u32, over: Option<f64>, fbs: bool) -> f64 {
    let last = match left {
        0 | 1 => 1.0,
        2 => 0.5,
        _ => 0.0,
    };
    let pro = over.map_or(0.0, |x| clamp((x - 1.0) / 5.0, 0.0, 1.0));
    TRANSFER_MONEY + TRANSFER_LAST * last * (1.0 - pro) - TRANSFER_PRO * pro + if fbs { 0.0 } else { TRANSFER_UP }
}

/// The place an entrant would have at program `j`: his role there, the
/// money it pays him (`yours`: your offer's number, None the usual; no
/// offer of yours, the program's usual), his play read at its level and
/// over its starters at his spot.
fn place_at(
    w: &World,
    mk: &PortalMarket,
    i: usize,
    from: Division,
    j: usize,
    yours: Option<(Option<f64>, Option<f64>)>,
) -> (PlayingTime, f64, f64, f64) {
    let p = &w.people[i];
    let pos = p.player.position;
    let k = pos.index();
    let d = w.programs[j].division;
    // Its own staff's read of him, once it has watched him (`portal_files`).
    let play = mk.own(j, p.player.id).unwrap_or_else(|| super::nil_bid::market_read(w, p, &mk.unproven));
    let perf = play - competition_discount(from) + competition_discount(d);
    let ahead = mk.depth[j][k].iter().take_while(|&&v| v >= perf).count();
    let role = role_at(ahead, w.programs[j].installed.places(pos).starters);
    let edge = perf - mk.medians[d as usize][k];
    // The program's top bid at the place he'd have (the new NIL scheme).
    let (school, coll, _) = portal_nil(w, j, p, (role, edge), &mk.lifts, nil_go_free(w) == Some(j));
    // Your numbers are all his money from you (every NIL dollar is yours,
    // Cain 2026-11-07): in two pots your revenue share and your collective
    // deal as NIL Go clears it at the place he'd have (B18); before, one
    // number. An offer without a number is the place alone.
    let nil = match yours {
        Some((None, None)) => 0.0,
        Some((x, c)) if super::ncaa::two_pots(w.today) => {
            // Sandbox mode's NIL Go switch: your deal clears in full.
            x.unwrap_or(0.0) + nil_go_at(w, j, c.unwrap_or(0.0), go_top(w, j, p, role, edge))
        }
        Some((x, c)) => x.unwrap_or(0.0) + c.unwrap_or(0.0),
        None => school + coll,
    };
    (role, nil, perf, edge)
}

/// The weakest starter he would have to beat at program `j` (None: a
/// starting place is open).
fn starter_bar(mk: &PortalMarket, j: usize, k: usize, slots: usize) -> Option<f64> {
    mk.depth[j][k].get(slots.max(1) - 1).copied()
}

/// An entrant's place at program `j` while he shops (portal recruiting):
/// his role, the money, his play read at its level and the starter he'd
/// have to beat. None outside a portal window.
pub(crate) fn portal_place(w: &World, i: usize, j: usize) -> Option<(PlayingTime, f64, f64, Option<f64>)> {
    let mk = w.portal_market.as_ref()?;
    let c = w.people[i].college?;
    let id = w.people[i].player.id;
    let yours = (fo::program(w) == Some(j)).then(|| {
        w.front_office
            .college
            .portal
            .iter()
            .find(|t| t.id == id && !t.settled)
            .map_or((None, None), |t| (t.nil, t.nil_coll))
    });
    let (role, nil, perf, _) = place_at(w, mk, i, w.programs[c].division, j, yours);
    let pos = w.people[i].player.position;
    Some((role, nil, perf, starter_bar(mk, j, pos.index(), w.programs[j].installed.places(pos).starters)))
}

/// Whether an entrant would play on two levels down or more (minor bug
/// 99): only for the love of the game.
fn plays_far_down(w: &World, label: i32, i: usize) -> bool {
    let seed = w.options.seed as u64 ^ ((label as u64) << 24) ^ 0xFA11;
    let love = (w.people[i].player.personality.love_of_game / 20.0).clamp(0.0, 1.0);
    key_uniform(seed ^ 0x57E9, w.people[i].player.id as u64) < love.same_powf(STEP_DOWN_POW)
}

/// The days his finalists host him on campus (portal recruiting): up to
/// three, spread over the days of his window that allow a visit on his
/// favorite's calendar (program `j`), one
/// every other such day at most. Real transfers take two to four visits of
/// 24 to 48 hours in the days after they enter, none in a dead period.
/// Proposed, not confirmed.
fn visit_days(w: &World, e: &super::PortalEntry, j: usize) -> Vec<Date> {
    let mut open = Vec::new();
    let mut d = e.entered.add(1);
    while d <= e.decide_by {
        if w.transfer_period(j, d).unofficial_visits() {
            open.push(d);
        }
        d = d.add(1);
    }
    let k = (open.len() / 2).min(3);
    (0..k).map(|n| open[((n + 1) * open.len()) / (k + 1) - 1]).collect()
}

/// His finalists' campus visits up to `upto`: the programs he likes best
/// (besides yours when you work him yourself: yours are the visits you
/// set) host him, each adding the visit's pull, how the place felt to him
/// and the head coach's sit-down at its end. `yours` is your program and
/// your case with him when you called him and your staff hosts him: the
/// sit-down adds to that case, not to a staff call he never had.
fn finalist_visits(
    w: &World,
    i: usize,
    e: &super::PortalEntry,
    ranked: &mut [Suitor],
    upto: Date,
    skip: Option<usize>,
    yours: Option<(usize, super::folk::case::Case)>,
) -> Vec<(usize, Date)> {
    let mut order: Vec<usize> = (0..ranked.len()).filter(|&k| Some(ranked[k].0) != skip).collect();
    order.sort_by(|&a, &b| ranked[b].1.same_cmp(&ranked[a].1).then(ranked[a].0.cmp(&ranked[b].0)));
    let days = order.first().map_or_else(Vec::new, |&k| visit_days(w, e, ranked[k].0));
    let mut hosts = Vec::new();
    for (n, &k) in order.iter().take(days.len()).enumerate() {
        if days[n] > upto {
            break;
        }
        let (j, _, nil, role, ..) = ranked[k];
        // Closed at this school that day: another division's calendar.
        if !w.transfer_period(j, days[n]).unofficial_visits() {
            continue;
        }
        ranked[k].1 += finalist_lift(w, i, j, e, role, nil, yours);
        hosts.push((j, days[n]));
    }
    hosts
}

/// What a finalist's campus visit adds to what program `j` means to him:
/// the visit's pull, how the campus felt and the staff's sit-down that ends
/// it (your case with him when `j` is yours).
fn finalist_lift(
    w: &World,
    i: usize,
    j: usize,
    e: &super::PortalEntry,
    role: PlayingTime,
    nil: f64,
    yours: Option<(usize, super::folk::case::Case)>,
) -> f64 {
    let before = yours.filter(|y| y.0 == j).map(|y| y.1);
    fo::portal::VISIT_PULL
        + fo::portal::feel(w, i, j, e.entered)
        + super::folk::dialogue::staff_campus(w, i, j, role, nil, before.as_ref())
}

/// What waiting in the portal for another offer is worth to a transfer
/// with only program `j` after him (recruit negotiation, gap 1): what `j`
/// would mean to him at the money a school of its level usually offers a
/// man like him there (`portal_usual`), less the campus visit he took with
/// it (the visit is `j`'s, not his wait's), as a recruit's wait is read
/// against `usual_nil_offer`. None when `j` isn't in his race. `place`: as
/// [`portal_race_at`].
pub(crate) fn portal_wait(w: &World, i: usize, j: usize, place: bool) -> Option<f64> {
    let (school, coll) = portal_usual(w, j, i);
    // Another staff's money, so what you or a coach you sent make of your own
    // dollar isn't in it.
    let usual = (school + coll) * rich(j) / super::dealing::said(w, j, i);
    let (ranked, hosts) = portal_ranked_hosts(w, i, Some((j, usual)), place);
    let r = ranked.iter().find(|r| r.0 == j)?;
    let mut wait = r.1;
    let p = &w.people[i];
    if hosts.iter().any(|h| h.0 == j)
        && let Some(e) = p.cal.portal
    {
        let pwant = fo::college::portal_wants(w);
        wait -= finalist_lift(w, i, j, &e, r.3, r.2, your_case(pwant.as_ref(), p.player.id));
    }
    if fo::program(w) == Some(j) {
        wait -= fo::portal::visit_pull(w, p.player.id);
    }
    Some(wait)
}

/// Your program and your case with an entrant you called, for the sit-down
/// your staff holds when it hosts him.
fn your_case(pwant: Option<&fo::college::PortalWants>, id: u32) -> Option<(usize, super::folk::case::Case)> {
    let m = pwant?;
    m.offers.get(&id).filter(|o| o.called).map(|o| (m.program, o.case))
}

/// The program you work an entrant for yourself (your own visits, not
/// your staff's), and the one he told yes to before his date.
fn yours_in(pwant: Option<&fo::college::PortalWants>, id: u32) -> (Option<usize>, Option<usize>) {
    let Some(m) = pwant else { return (None, None) };
    let Some(o) = m.offers.get(&id) else { return (None, None) };
    ((!m.staff || o.visited).then_some(m.program), o.committed.then_some(m.program))
}

/// Your staff's read of an entrant's race while he shops (portal
/// recruiting): every program that wants him, with what it means to him
/// today, best first. The same code his decision day runs (`suitors`),
/// with the calls made and the campus visits he has taken so far.
pub(crate) fn portal_race(w: &World, i: usize) -> Vec<(usize, f64)> {
    portal_ranked(w, i, None, false).into_iter().map(|r| (r.0, r.1)).collect()
}

/// [`portal_race`] with program `j`'s money at `nil` (None: its offer as
/// it stands), each entry (program, what it means to him, its money): the
/// commit read of a transfer's offer (recruit negotiation, item 9), weighed
/// as his decision weighs it. `place`: your offer counts whether or not your
/// roster has a place for him, as it does once you force his signing
/// (`front_office::portal::take_yes`).
pub(crate) fn portal_race_at(w: &World, i: usize, j: usize, nil: Option<f64>, place: bool) -> Vec<(usize, f64, f64)> {
    portal_ranked(w, i, nil.map(|x| (j, x)), place).into_iter().map(|r| (r.0, r.1, r.2)).collect()
}

/// [`portal_race`] with each program's money and the role he'd have. `swap`
/// (trial tooling only, `debug::portal_race_with`): one program's money
/// replaced by another figure, weighed as its own would be (his utility
/// there, its staff's call and, if it is a finalist, the sit-down that ends
/// his visit).
fn portal_ranked(w: &World, i: usize, swap: Option<(usize, f64)>, place: bool) -> Vec<Suitor> {
    portal_ranked_hosts(w, i, swap, place).0
}

/// [`portal_ranked`] with his finalists' visits so far (program, day).
fn portal_ranked_hosts(
    w: &World,
    i: usize,
    swap: Option<(usize, f64)>,
    place: bool,
) -> (Vec<Suitor>, Vec<(usize, Date)>) {
    let Some(mk) = w.portal_market.as_ref() else { return (Vec::new(), Vec::new()) };
    let p = &w.people[i];
    let (Some(e), Some(c)) = (p.cal.portal, p.college) else { return (Vec::new(), Vec::new()) };
    if e.on_hold() || e.entered > w.today {
        return (Vec::new(), Vec::new());
    }
    let id = p.player.id;
    let why = Why::from_reason(e.why);
    let followed = w.coach_follows.iter().find(|f| f.0 == id).map(|f| f.1);
    let mut pwant = fo::college::portal_wants(w);
    if let Some(o) = pwant.as_mut().filter(|_| place).and_then(|m| m.offers.get_mut(&id)) {
        o.forced = true;
    }
    let mut bonds = super::folk::backchannel::bonds(w);
    let looked = super::ground::favors::looked(w);
    for &(pid, j, b) in &w.coach_follows {
        let x = bonds.entry((pid, j)).or_insert(0.0);
        *x = x.max(b as f64);
    }
    let counted = counted_rosters(w, mk.season);
    // The places your other yeses hold tonight are taken (they sign first).
    let mut adds = vec![0usize; w.programs.len()];
    if let Some(m) = pwant.as_ref() {
        adds[m.program] = m
            .offers
            .iter()
            .filter(|&(&o, x)| {
                x.committed && o != id && fo::index_of(w, o).is_some_and(|k| w.people[k].cal.portal.is_some())
            })
            .count();
    }
    let held = super::portal_room::Held::of(w, mk.season);
    let shop = Shop {
        norms: &w.system_norms,
        pwant: pwant.as_ref(),
        bonds: &bonds,
        looked: &looked,
        counted: &counted,
        adds: &adds,
        held: &held,
        season: mk.season,
        board: super::scouting::portal_tape::fits_for(w),
    };
    let mut ranked = suitors(w, mk, &shop, i, c, why, mk.serious.contains(&i), followed);
    let money = TransferMoney::of(w, mk, i);
    let from = w.programs[c].division as usize;
    let (skip, said_yes) = yours_in(pwant.as_ref(), id);
    if why != Why::Dismissed && !plays_far_down(w, mk.label, i) {
        ranked.retain(|&(j, ..)| (w.programs[j].division as usize) < from + 2 || Some(j) == said_yes);
    }
    if let Some((j, nil)) = swap
        && let Some(r) = ranked.iter_mut().find(|r| r.0 == j)
    {
        let (was, role) = (r.2, r.3);
        let nil = nil * super::dealing::said(w, j, i);
        let at = |x: f64| {
            // The room's part is the same at any money, so it cancels.
            utility(
                shop.norms,
                &w.high_schools,
                p,
                &p.family.own_wants,
                &w.programs[j],
                w.year,
                x,
                0.6,
                0.0,
                TRANSFER_HOME,
            ) + money.extra(x)
                + super::folk::dialogue::staff_call(w, i, j, role, x)
        };
        r.1 += at(nil) - at(was);
        r.2 = nil;
    }
    money.top(&mut ranked);
    let hosts = finalist_visits(w, i, &e, &mut ranked, w.today, skip, your_case(pwant.as_ref(), id));
    ranked.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    (ranked, hosts)
}

/// A transfer's own weights on the six reasons, as [`reason_weights`] gives
/// a recruit's: in the portal he decides for himself, home keeps its whole
/// weight, and money counts by what a transfer weighs it over the recruit
/// he was ([`transfer_money`]; the usual figure outside a window).
pub(crate) fn transfer_weights(w: &World, i: usize) -> [f64; 6] {
    let p = &w.people[i];
    let wants = p.family.own_wants;
    let news = p.bg.news;
    let (money_w, path_w) = money_weights(p, &wants, news);
    let more = match w.portal_market.as_ref() {
        Some(mk) => transfer_money(w, mk, i),
        None if before_f3() => 1.0,
        None => TRANSFER_MONEY,
    };
    [
        wants.close_to_home + news.home_pull(),
        wants.playing_time + path_w,
        money_w * more,
        wants.development + path_w,
        wants.prestige,
        wants.academics,
    ]
}

/// Trial tooling (`debug`): what a transfer weighs money by over the
/// recruit he was ([`transfer_money`]), None outside a portal window.
#[cfg(feature = "debug")]
pub(crate) fn transfer_money_of(w: &World, i: usize) -> Option<f64> {
    w.portal_market.as_ref().map(|mk| transfer_money(w, mk, i))
}

/// Trial tooling (`debug`): [`portal_ranked`] as (program, what it means to
/// him, its money, the role he'd have there).
#[cfg(feature = "debug")]
pub(crate) fn portal_race_with(w: &World, i: usize, swap: Option<(usize, f64)>) -> Vec<(usize, f64, f64, PlayingTime)> {
    portal_ranked(w, i, swap, false).into_iter().map(|r| (r.0, r.1, r.2, r.3)).collect()
}

/// An entrant's id and his schools, best first, with what each means to him.
#[cfg(test)]
pub(crate) type Decided = (u32, Vec<(usize, f64)>);

#[cfg(test)]
thread_local! {
    /// Each entrant's schools as his decision day read them, best first,
    /// while a test keeps them.
    pub(crate) static DECIDED_ON: std::cell::RefCell<Option<Vec<Decided>>> =
        const { std::cell::RefCell::new(None) };
}

/// Entrants whose day has come decide (T3, T9): each shops among programs
/// that want him (11.16), best first; his first choice can fall through
/// while he waits. No school: his old one may take him back (portal regret),
/// or he leaves football. `force` decides everyone still waiting.
pub(crate) fn portal_day(w: &mut World, force: bool) {
    let norms = w.system_norms;
    let today = w.today;
    let Some(mut market) = w.portal_market.take() else {
        w.portal_pending.clear();
        return;
    };
    release_held(w, &mut market);
    let mut due: Vec<usize> = Vec::new();
    let mut waiting: Vec<usize> = Vec::new();
    for &i in &w.portal_pending {
        match w.people[i].cal.portal {
            Some(e) if force || e.decide_by <= today => due.push(i),
            Some(_) => waiting.push(i),
            None => {}
        }
    }
    if due.is_empty() {
        w.portal_market = Some(market);
        return;
    }
    // Your program wants only the entrants you offered (lane 10).
    let pwant = fo::college::portal_wants(w);
    // Those who told you yes sign first: the places they were promised
    // are theirs before anyone else's decision takes one. Then the best
    // first, by his season as the market reads it at the FBS (a small
    // college man's less its discount, as every staff reads him).
    let read: std::collections::HashMap<usize, f64> =
        due.iter().map(|&i| (i, super::nil_bid::market_read(w, &w.people[i], &market.unproven))).collect();
    let yes = |i: usize| yours_in(pwant.as_ref(), w.people[i].player.id).1.is_some();
    let seen = |i: usize| read[&i] - w.people[i].college.map_or(0.0, |c| competition_discount(w.programs[c].division));
    due.sort_by(|&a, &b| yes(b).cmp(&yes(a)).then(seen(b).same_cmp(&seen(a))).then(a.cmp(&b)));
    let pn = w.programs.len();
    let season = market.season;
    // The rosters change only after the day's decisions, so each program's
    // count under its limit is read once. Earlier days' landings are on the
    // rosters already, so only the day's own add to it (the market's `adds`
    // keeps the whole cycle's, for its cap of ten).
    let mut counted = counted_rosters(w, season);
    market.cuts = market_cuts(w, &market, &counted);
    let mut held = super::portal_room::Held::of(w, season);
    let mut today_adds = vec![0usize; pn];
    let seed = w.options.seed as u64 ^ ((market.label as u64) << 24) ^ 0xFA11;
    // The day's landings (person, program), applied to the rosters in
    // place: a full rebuild every portal day costs more than the decisions.
    let mut landings: Vec<(usize, usize)> = Vec::new();
    // Head starts and placements (C15, C16): the buyer or the friend wants
    // him; so does a head coach who took a new job and wants him along
    // (minor bug 86).
    let mut bonds = super::folk::backchannel::bonds(w);
    let looked = super::ground::favors::looked(w);
    for &(id, j, b) in &w.coach_follows {
        let e = bonds.entry((id, j)).or_insert(0.0);
        *e = e.max(b as f64);
    }
    for i in due {
        let Some(entry) = w.people[i].cal.portal else { continue };
        let why = Why::from_reason(entry.why);
        // Someone who left college meanwhile is out of the market.
        let Some(c) = w.people[i].college.filter(|_| w.people[i].stage == Stage::College) else {
            w.people[i].cal.portal = None;
            super::folk::backchannel::settled(w, w.people[i].player.id);
            continue;
        };
        let from = w.programs[c].division;
        let pos = w.people[i].player.position;
        let role = w.people[i].last_role;
        let label = market.label;
        let id = w.people[i].player.id;
        let today = w.today;
        let record = |w: &mut World, to: Option<usize>, fell_through: bool, returned: bool| {
            let landed = if returned { None } else { to.map(|j| w.programs[j].division) };
            count_landing(w, label, from, landed);
            if w.recording {
                w.recruiting_log.portal.push(super::PortalRecord {
                    year: label,
                    role,
                    why: why.reason(),
                    from,
                    // A player who went back to his old school found no new one.
                    to: if returned { None } else { to.map(|j| w.programs[j].division) },
                    id,
                    entered: entry.entered,
                    decided: today,
                    from_program: c,
                    to_program: to,
                    held: entry.held,
                    fell_through,
                    returned,
                });
            }
        };
        let perf = read[&i];
        let serious = market.serious.contains(&i);
        // A placement is read on this, his decision day, then spent (minor
        // bug 325: the Monday cleanup dropped it at entry, before the day).
        super::folk::backchannel::settled(w, id);
        // His old head coach's new school (minor bug 86), asked until he decides.
        let followed = w.coach_follows.iter().find(|f| f.0 == id).map(|f| f.1);
        // Whom he followed: the new school's head coach if they have a bond,
        // or he was his head coach (the summer lets go of a Just met bond
        // once they part), else an assistant who moved there (coach and
        // player bonds).
        let followed_head = followed.is_some_and(|j| {
            w.programs[j].head_coach.is_some_and(|c| {
                super::folk::bonds::bond(w, id, c).is_some() || w.people[i].college_staff.iter().any(|s| s.2 == Some(c))
            })
        });
        // His move is made: last season's reasons to leave are spent, so a
        // later window this offseason (spring, or a coaching change where he
        // landed) doesn't draw him again.
        w.people[i].cal.lean = 0.0;
        if serious && !entry.looking && w.people[i].rng.chance(PIPELINE.college_trouble.serious_quit_share) {
            let p = &mut w.people[i];
            p.cal.portal = None;
            p.stage = Stage::Done;
            p.note("After a serious incident no program would take him, and he never played again.");
            record(w, None, false, false);
            continue;
        }
        let k = pos.index();
        let medians = market.medians;
        let median = |d: Division| medians[d as usize][k];
        // Who wants him (11.16), and what each means to him.
        let mut ranked = {
            let shop = Shop {
                norms: &norms,
                pwant: pwant.as_ref(),
                bonds: &bonds,
                looked: &looked,
                counted: &counted,
                adds: &today_adds,
                held: &held,
                season,
                board: super::scouting::portal_tape::fits_for(w),
            };
            suitors(w, &market, &shop, i, c, why, serious, followed)
        };
        // Two levels down or more (an FBS player at Division II or below, an
        // FCS player at the NAIA or below) he plays on only for the love of
        // the game; most finish their degree instead. A dismissed player
        // restarts wherever he can (minor bug 99: about one FBS entrant in
        // five landed below FCS, real about 2% in Hudl's 2025 count).
        // He told you yes before his date (your offer cleared his bar): he
        // signs with you, whatever the rest would have done.
        let (skip, said_yes) = yours_in(pwant.as_ref(), id);
        if why != Why::Dismissed && !plays_far_down(w, label, i) {
            ranked.retain(|&(j, ..)| (w.programs[j].division as usize) < from as usize + 2 || Some(j) == said_yes);
        }
        // The money that tops every other program's counts once more (F3).
        TransferMoney::of(w, &market, i).top(&mut ranked);
        // His finalists hosted him on campus while he shopped.
        finalist_visits(w, i, &entry, &mut ranked, today, skip, your_case(pwant.as_ref(), id));
        ranked.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        #[cfg(test)]
        DECIDED_ON.with(|v| {
            if let Some(v) = v.borrow_mut().as_mut() {
                v.push((id, ranked.iter().map(|r| (r.0, r.1)).collect()));
            }
        });
        // His entry ends here, not before his schools are read: why he left
        // weighs in what each staff's call is worth to him (`claims::cares`),
        // on his decision day as in the race you saw while he shopped.
        w.people[i].cal.portal = None;
        let promised = said_yes.and_then(|j| ranked.iter().find(|r| r.0 == j).copied());
        // His first choice can fall through while he waits (T9): another
        // entrant takes the spot, or the staff moves on (about 1% a day).
        // A looker's wait counts from his last weekly look, not his entry.
        let since = if entry.looking { entry.decide_by.add(-7) } else { entry.entered };
        let waited = since.days_to(today).max(1) as f64;
        let fell = promised.is_none()
            && ranked.len() >= 2
            && key_uniform(seed, w.people[i].player.id as u64) > 0.99f64.same_powf(waited);
        let pick = if promised.is_some() {
            promised
        } else if fell {
            ranked.get(1).copied()
        } else {
            ranked.first().copied()
        };
        let age = w.people[i].row_age();
        let from_name = w.program_name(c).to_string();
        let what = why.phrase();
        let Some((j, _, nil, role, edge, _, bid)) = pick else {
            // Portal regret (T3): his old school may take him back the day
            // he first finds nothing. At fall camp the same word stands: only
            // one turned away then for want of room is asked back (a second
            // draw doubled the returns, 7% of entrants to 16% on seed 74).
            let back = (!entry.looking || force)
                && !matches!(why, Why::Dismissed | Why::Cut | Why::Told)
                && w.programs[c].plays(season)
                && counted[c] < super::ncaa::roster_limits(&w.programs[c], season).0
                && key_uniform(seed ^ 0xBAC, w.people[i].player.id as u64)
                    < if perf >= median(from) - 2.0 { 0.4 } else { 0.15 };
            // No deadline to pick a school (minor bug 337, real since 2025):
            // he stays in the portal and shops again each week as rooms
            // open, until fall camp.
            if !back && !force {
                let p = &mut w.people[i];
                if !entry.looking {
                    p.note("Found no school in his first days in the portal and kept looking.");
                }
                p.cal.portal = Some(super::PortalEntry { decide_by: today.add(7), looking: true, ..entry });
                waiting.push(i);
                continue;
            }
            w.coach_follows.retain(|f| f.0 != id);
            if force {
                w.log.portal_unplaced_at_camp += 1;
            }
            let p = &mut w.people[i];
            if back {
                p.note_again(
                    format!("Entered the portal at {age} {what}, found no new school and returned to {from_name}."),
                    || format!("Entered the portal again at {age} {what}, and again returned to {from_name}."),
                );
                w.log.portal_returned += 1;
            } else {
                p.stage = Stage::Done;
                p.note(format!("Entered the portal at {age} {what}, found no school and left football."));
            }
            record(w, if back { Some(c) } else { None }, false, back);
            continue;
        };
        if fell {
            let first = w.program_name(ranked[0].0).to_string();
            w.people[i].note(format!("His first choice, {first}, fell through while he waited."));
        }
        // A roster its commitments filled made room for him: its staff
        // tells its weakest commitment at his spot there is no place after
        // all (`portal_room`, the same read his race made).
        if counted[j] + today_adds[j] == super::ncaa::roster_limits(&w.programs[j], season).0
            && let Some(kid) = held.pushes(w, j, i, role, edge)
            && super::portal_room::push_off(w, j, kid, i)
        {
            held.remove(j, kid);
            counted[j] = counted[j].saturating_sub(1);
        }
        record(w, Some(j), fell, false);
        super::folk::roster_call::landed(w, i, j, label);
        w.coach_follows.retain(|f| f.0 != id);
        w.log.portal_landed += 1;
        if today > crate::calendar::YearDates::new(label).signing_day {
            w.log.portal_landed_after += 1;
        }
        market.adds[j] += 1;
        today_adds[j] += 1;
        // The room counts him as the staff that took him does, at its level.
        let play = market.own(j, id).unwrap_or(perf) - competition_discount(from)
            + competition_discount(w.programs[j].division);
        let sits = would_sit(w, &w.people[i], w.programs[j].division);
        if !sits && market.open[j][k] > 0 && play > market.backups_best[j][k] {
            market.open[j][k] -= 1;
            if w.people[i].last_role != Some(PlayingTime::Starter) {
                market.filled.resize(pn, [0; POSITION_COUNT]);
                market.filled[j][k] += 1;
            }
        }
        // He is in that room now, for the entrants still shopping (11.2).
        let at = market.depth[j][k].partition_point(|&v| v >= play);
        market.depth[j][k].insert(at, play);
        let (overall, seasons) = (w.people[i].player.overall(), w.people[i].college_seasons);
        let (read, left) = (super::spot_room::read_for(w, &w.people[i], j), super::spot_room::horizon(w, &w.people[i]));
        market.view.join(j, pos, i, overall, seasons, read, left);
        if w.recording {
            w.people[i].transfer_from = w.people[i].last_role;
        }
        let to = w.programs[j].division;
        let to_name = w.program_name(j).to_string();
        let step = if (to as usize) < from as usize {
            Step::Up
        } else if to == from {
            Step::Sideways
        } else {
            Step::Down
        };
        super::sports_act::moved(w, i, to);
        let (stars, starter, name) =
            (w.people[i].stars, w.people[i].last_role == Some(PlayingTime::Starter), w.people[i].name.clone());
        landings.push((i, j));
        // Your staff landed him: nobody of yours made the offer (sanity
        // check J10, the morning report).
        if pwant.as_ref().is_none_or(|m| !m.offers.contains_key(&id)) {
            fo::report::program(
                w,
                j,
                fo::Duty::Portal,
                Some(i),
                format!("Landed {name}, {} from {from_name}", pos.name()),
                fo::report::portal_why(w, i, id),
                fo::report::Door::to("portal_desk", "Take the portal back, or let him go from the roster"),
            );
        }
        // An AI head coach's word to him goes in the book (promises lane P2).
        if !sits {
            super::folk::ai_promise::log_transfer(w, i, j, role);
        }
        // His multi-year deal's buyout (the new NIL scheme, item 12): the
        // school that takes him pays it to his old one out of its bid (an
        // AI school) or its revenue share (yours); his term there, and the
        // money a year he weighed with it.
        let buyout = std::mem::take(&mut w.people[i].cal.nil_buyout);
        let your_years = fo::college::portal_years(w, j, w.people[i].player.id);
        let (term, nil) = {
            let p = &w.people[i];
            let gv = super::nil_bid::guarantee(p);
            let nil = nil / super::dealing::said(w, j, i);
            match bid {
                Some(_) => {
                    let g = bid.unwrap_or(0.0) - buyout;
                    let (t, wt) = portal_term(w, p, role, edge, portal_left(w, &market, i), g);
                    (t, nil / wt)
                }
                None => {
                    let t = super::nil_bid::term_taken(gv, your_years);
                    (t, nil / super::nil_bid::term_weight(gv, your_years))
                }
            }
        };
        if term >= 2 {
            w.log.nil_multi_transfers += 1;
        }
        // A head start agreed with his school (C15): its buyout where that
        // is the bigger, the rest of it out of the school's revenue share
        // on top of the bid.
        let agreed = super::folk::backchannel::buyout_due(w, id, j);
        let more = (agreed - buyout).max(0.0);
        if more > 0.0 && bid.is_some() {
            let c = &mut w.programs[j].collective;
            c.school = (c.school - more).max(0.0);
            c.budget = (c.budget - more).max(0.0);
        }
        if buyout > 0.0 {
            w.log.nil_buyouts += 1;
            w.log.nil_buyout_money += buyout;
        }
        if buyout + more > 0.0 {
            w.programs[c].collective.buyouts += buyout + more;
            fo::college::paid_buyout(w, j, w.people[i].player.id, buyout + more);
            let to_name = w.program_name(j).to_string();
            let paid = crate::numbers::money(buyout + more);
            let deal = if buyout > 0.0 { "his multi-year NIL deal" } else { "his deal" };
            w.people[i].note(format!("{to_name} paid the {paid} buyout on {deal}."));
        }
        // NIL Go reviews the third party's part of the bid that won him
        // (B18; the new NIL scheme, items 10 and 11), less the buyout.
        if let Some(g) = bid.filter(|_| super::ncaa::two_pots(today)) {
            let prog = &w.programs[j];
            let b = prog.collective.budget;
            let s = if b > 0.0 { (super::ncaa::school_pot(prog, today) / b).clamp(0.0, 1.0) } else { 0.0 };
            let coll = (g - buyout).max(0.0) * (1.0 - s);
            let top = go_top(w, j, &w.people[i], role, edge);
            let room = super::ncaa::share_room(prog, super::nil_bid::deal_year(today), &w.changes);
            let r = super::nil_bid::review(today, coll, top, room, nil_go_free(w) == Some(j));
            super::nil_bid::count(w, coll, &r);
            super::nil_bid::moved_in(w, j, r.moved);
            // Who still wants the refused part paid (`infractions::refused`);
            // your own deals come up on July 1, when they pay.
            if fo::program(w) != Some(j) {
                super::infractions::refused::keep(w, i, j, coll, &r, super::infractions::Gain::Moved, false);
            }
        }
        // Who reached him before he entered, and the collective's deal that
        // landed him in 2021-25 (infractions lane IF2).
        super::infractions::acts::landed(w, i, c, j, bid, label);
        let p = &mut w.people[i];
        p.pending_dip = Some(World::adjustment(p, step));
        p.college = Some(j);
        w.kept.note_college(i, j);
        p.path.push(j);
        p.transfers += 1;
        p.steered = false;
        p.on_notice = false;
        // He left the school chosen for him, free to choose for himself, and
        // goes on choosing for himself (minor bug 116: a later JUCO move up
        // read as the family's choice again).
        if why == Why::Steered {
            p.family.decider = Decider::Himself;
            p.family.set_word(super::background::GROWN_WORD);
        }
        if to == Division::JUCO {
            p.juco = true;
        }
        p.note(format!("Entered the portal at {age} {what} and moved from {from_name} to {to_name} ({}).", to.name()));
        if followed == Some(j) {
            let who = if followed_head { "head coach" } else { "position coach" };
            p.note_again(format!("He followed his old {who} there."), || {
                format!("Again he followed his old {who} there.")
            });
        }
        // His new collective's deal starts when he lands, on the place he
        // has there, and its July split keeps that place until he plays
        // (minor bug 100: he held nothing until July).
        if nil > 250_000.0 {
            p.cal.payday = true;
        }
        p.nil_income = nil + p.brand as f64;
        p.cal.nil_role = Some((role, edge as f32));
        // The bid that won him is his deal for the coming money year (the
        // new NIL scheme, item 5); a deal or keep offer from his old school
        // ends with his move.
        p.cal.nil_keep = None;
        let year = super::nil_bid::deal_year(today);
        let through = if term >= 2 { year + term as i32 - 1 } else { 0 };
        // Your offer's term goes on his file too (your desk pays the money).
        p.cal.nil_deal = (bid.is_some() || through > 0).then_some(super::nil_bid::NilDeal {
            year,
            amount: nil,
            kind: super::nil_bid::DealKind::Transfer,
            through,
        });
        if term >= 2 {
            let years = format!("His NIL deal there is guaranteed for {term} years.");
            p.note(years);
        }
        if sits {
            p.cal.transfer_sit = true;
            p.note(format!("Under the transfer rules of the day he had to sit out a season at {to_name}."));
            w.log.sit_out_transfers += 1;
        }
        if stars >= 4 || starter {
            let text = format!("{name} transfers from {from_name} to {to_name}.");
            // The names are linked, so the inbox's landings message matches
            // them (a display link only; nothing in the sim reads it).
            w.calendar.post(
                Event::new(today, CalLevel::College, Kind::Transfer, Loudness::Small, text)
                    .program(j)
                    .person(id, &name)
                    .school_link(c, &from_name)
                    .school_link(j, &to_name),
            );
        }
        super::ten::headhunter::landed(w, i, j);
        // The stories at his new school about his position hear it (sanity
        // check J3).
        crate::world::storylines::decided::joined(
            w,
            super::folk::Team::College(j),
            i,
            crate::world::storylines::decided::How::Transfer,
        );
    }
    w.portal_pending = waiting;
    if w.portal_pending.is_empty() {
        w.rebuild_rosters();
    } else {
        w.portal_market = Some(market);
        for (i, j) in landings {
            let roster = &mut w.programs[j].roster;
            let at = roster.partition_point(|&x| x < i);
            roster.insert(at, i);
        }
        // Anyone no longer on a college roster (gone, declared, moved) drops
        // off: each program's own list, so on all cores.
        let people = &w.people;
        w.programs.par_iter_mut().enumerate().for_each(|(j, prog)| {
            prog.roster.retain(|&i| people[i].stage == Stage::College && people[i].college == Some(j));
        });
    }
}

/// A player's stars as the NIL market weighs them on a roster (`nil_weight`:
/// payday's split and NIL Go's range).
fn star_nil(stars: u8) -> f64 {
    match stars {
        5 => 2.5,
        4 => 1.0,
        3 => 0.3,
        2 => 0.08,
        _ => 0.03,
    }
}

/// Collectives pay starters (minor bug 100: a flat split paid every P4
/// backup $10-30K, so 20% of Power 4 players earned under $10K against a
/// real 66.5%). A rotation player is worth this share of a starter in his
/// spot, a backup next to nothing; a newcomer with no college season is
/// paid on his stars, as the market read him; play against the level's
/// starters moves it about 3% a point (all proposed, not confirmed; minor
/// bug 335 took the play step from 5%, which alone spread Power 4 starters'
/// pay 2.2x from the 25th to the 90th percentile, against a real 1.7-2.2x
/// for all of it: The NIL Standard's 2026 starters, interior line
/// $424-787K, corners $476-802K, backs $458K-1M).
const NIL_ROTATION: f64 = 0.25;
const NIL_DEPTH: f64 = 0.02;
const NIL_FRESHMAN: f64 = 0.2;
const NIL_PLAY: f64 = 0.03;

/// How much his recruiting stars still price a player once he has played a
/// college season (minor bug 335): the market reads his college play, so
/// his stars count as `star_nil`^0.2 (a 3-star 0.79 of a 4-star, a 2-star
/// 0.60), where the square root before (0.55 and 0.28) gave Power 4
/// starters a 3.6x spread from their stars alone and paid the top tenth of
/// starting interior linemen $2.4M+ against a real $787K (The NIL
/// Standard's 2026 valuations of Power 4 starters: P25 $424K, median
/// $525K, P90 $787K; the College Sports Commission's 2025-26 pay, Power 4
/// offensive linemen paid at all: P90 $726K). Fitted to those figures.
const NIL_STARS_PLAYED: f64 = 0.2;

/// An interior lineman's market against a tackle's (minor bug 335): Power 4
/// starters' 2026 medians $525K and $907K (The NIL Standard); ESPN's 2025
/// and 2026 surveys put guards and centers at $200-700K and tackles at
/// $600K-1.3M. The going rates (`position_nil`) read one line range.
const NIL_IOL: f64 = 0.58;

/// A defensive tackle's market against an edge rusher's (minor bug 335):
/// tackles' typical 2026 starter $500K-1M (ESPN's survey, The NIL
/// Standard), their average $500-700K (247Sports), against an edge
/// rusher's median $929K (The NIL Standard): 0.65-0.81, the middle 0.73.
const NIL_DT: f64 = 0.73;

/// A player's weight in his collective's payroll before two pots (what
/// `nil_payouts` splits a budget by on 1 July until 2025): his role there
/// (None: no college season yet), his position's going rate, his stars and
/// how he played against the level's starters at his spot (`edge`,
/// points). From July 2025 the third party's money reads the bidding
/// market's price instead (`nil_bid::market_unit`).
pub(crate) fn nil_weight(role: Option<PlayingTime>, pos: Position, stars: u8, edge: f64) -> f64 {
    let line = match pos {
        Position::IOL => NIL_IOL,
        Position::DT => NIL_DT,
        _ => 1.0,
    };
    let market = line * position_nil(pos) / position_nil(Position::WR);
    let w = match role {
        None => return NIL_FRESHMAN * star_nil(stars) * market,
        Some(PlayingTime::Starter) => 1.0,
        Some(PlayingTime::Rotation) => NIL_ROTATION,
        _ => NIL_DEPTH,
    };
    // No top on his play (the new NIL scheme, item 7): the old +15 clamp
    // is gone, the −15 floor stays.
    w * star_nil(stars).same_powf(NIL_STARS_PLAYED) * market * (NIL_PLAY * edge.max(-15.0)).same_exp()
}

/// The top of NIL Go's range for program `j`'s third-party deal with him
/// as the market reads him today (the new NIL scheme, item 10: what
/// similar players cleared, `nil_bid::range_top`).
pub(crate) fn go_top_now(w: &World, j: usize, p: &Person, medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT]) -> f64 {
    let (role, edge) = market_read(p, w.programs[j].division, medians, chart_role(w, j, p));
    super::nil_bid::range_top(w, j, p, role, edge)
}

/// The top of NIL Go's range for a recruit's deal at program `j`, before
/// his first college season: his stars as the market reads them.
pub(crate) fn go_top_recruit(w: &World, j: usize, p: &Person) -> f64 {
    super::nil_bid::range_top(w, j, p, None, 0.0)
}

/// The top of NIL Go's range at program `j` for a man in `role` there,
/// `edge` points over its level's starters at his spot.
pub(crate) fn go_top(w: &World, j: usize, p: &Person, role: PlayingTime, edge: f64) -> f64 {
    super::nil_bid::range_top(w, j, p, Some(role), edge)
}

/// A collective's deal through NIL Go (B18): one it reviews is cleared up
/// to the top of his range; past it the deal isn't cleared, and the
/// collective resubmits it at the top (proposed, not confirmed: rejected
/// money stays with the collective that year).
pub(crate) fn nil_go(today: Date, deal: f64, top: f64) -> f64 {
    if super::ncaa::nil_go_reviews(today, deal, deal) { deal.min(top.max(600.0)) } else { deal }
}

/// A program's money for one player split into its two pots (B18): the
/// school's revenue share, paid as the school likes, and the collective's
/// deal as NIL Go clears it. The split follows the program's money: its
/// school pot over its whole budget. Before July 2025 it is all the
/// collective's, and nothing reviews it.
/// `free`: sandbox mode's NIL Go switch on your program (`nil_go_free`),
/// where NIL Go clears the collective's part in full.
pub(crate) fn pots(
    prog: &Program,
    rules: &crate::calendar::ChangeState,
    today: Date,
    money: f64,
    top: f64,
    free: bool,
) -> (f64, f64) {
    let total = prog.collective.budget;
    let s = if total > 0.0 { (super::ncaa::school_pot(prog, today) / total).clamp(0.0, 1.0) } else { 0.0 };
    let school = money * s;
    if free {
        return (school, money - school);
    }
    // What NIL Go denies moves into football's revenue share as far as the
    // room under the cap goes (the new NIL scheme, item 11).
    let room = super::ncaa::share_room(prog, super::nil_bid::deal_year(today), rules);
    let r = super::nil_bid::review(today, money - school, top, room, false);
    (school + r.moved, r.cleared)
}

/// The money a player gets from a program's usual offer once NIL Go has
/// read the collective's part (B18).
pub(crate) fn cleared(
    prog: &Program,
    rules: &crate::calendar::ChangeState,
    today: Date,
    money: f64,
    top: f64,
    free: bool,
) -> f64 {
    let (s, c) = pots(prog, rules, today, money, top, free);
    s + c
}

/// Sandbox mode's NIL Go switch (a test switch): your program, whose
/// collective's deals NIL Go clears in full; None otherwise. Every other
/// program's deals go through NIL Go as always.
pub(crate) fn nil_go_free(w: &World) -> Option<usize> {
    if w.sandbox(super::sandbox::Switch::NilGo) { fo::program(w) } else { None }
}

/// NIL Go on one of program `j`'s collective deals (`nil_go`), or the whole
/// deal for your program under sandbox mode's NIL Go switch.
pub(crate) fn nil_go_at(w: &World, j: usize, deal: f64, top: f64) -> f64 {
    if nil_go_free(w) == Some(j) { deal } else { nil_go(w.today, deal, top) }
}

/// A man who started a season at the school he is at: the men every
/// starters' bar reads (`nil_medians`, `bid_lifts`, `nil_bid::ShareBars`).
/// A newcomer carries his high school role and play until his first fall
/// camp, and a transfer who landed his old school's (`PersonCal::nil_role`,
/// cleared at camp), so neither is one. Before (the third party's refit,
/// 2026-11-25), the market's bars counted anyone on a college roster whose
/// last role was a starter's: from January's early enrollees to fall camp
/// that took in the signees, nearly all of them high school starters. On
/// seed 1's July 2026 payday 60% of the Power 4's "starters" had no
/// college season, and the bar sat 8 to 11 points under the real one at
/// every spot (quarterbacks 49.6 against 61.1), so 43% of the Power 4's
/// real starters read as playing 10 or more points over a median starter.
pub(crate) fn level_starter(p: &Person) -> bool {
    p.stage == Stage::College
        && p.last_role == Some(PlayingTime::Starter)
        && p.cal.nil_role.is_none()
        && college_season(p)
}

/// Starters' median play by division and position: one bar per division
/// and spot.
pub(crate) type Medians = [[f64; POSITION_COUNT]; DIVISION_COUNT];

thread_local! {
    /// The medians kept while a [`NilKept`] holds the world: its address
    /// (only to tell worlds apart, never read through), whether a screen
    /// holds it ([`NilKept::screen`]: the college players are read from
    /// the kept lists) and the medians once some read worked them out.
    static KEPT: std::cell::Cell<Option<(usize, bool, Option<Medians>)>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
thread_local! {
    /// How many reads took the kept medians (the tests).
    pub(crate) static KEPT_READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Keeps the NIL medians (`nil_medians`) for as long as it holds the
/// world, so a screen, a talk's fact sheet or a desk read that asks for
/// them many times walks the people once (speed lane SP7, 2026-12-02;
/// before, the Holiday dialog walked and sorted every person's play for
/// each meeting it previewed: 95% of its 10.1 s on the full-size world).
///
/// Why a hold and not a value kept all day: the medians read every college
/// man's stage, school, spot, role and last season, and the day's own
/// steps change those (a signee enrolls, a transfer lands, a coach moves a
/// man, the season ends overnight), so a value kept from the morning would
/// read differently from a fresh one later that day. While a `NilKept`
/// lives it borrows the world, so nothing can change it: every read in that
/// time gets exactly the fresh value, and results stay the same bit for bit
/// (`tests/nil.rs`, `kept_medians_are_fresh`). It belongs to its thread
/// (another thread works them out itself), and an inner hold on the same
/// world leaves the outer one's value in place.
pub struct NilKept<'a> {
    owner: bool,
    /// Every hold keeps every program's paid line and bids too
    /// (`PaidScope`) for as long as it lives, not one recruit's read: the
    /// recruiting board and Find priced each man's rival offers by reading
    /// every rival's class plan again for each man (Cain's long loading
    /// screens, 2026-12-21), and a recruit's fact sheet
    /// (`folk::claims::Reader`) read them again for each fact about each
    /// rival. The same values: the world can't change while it is open.
    _paid: PaidScope<'a>,
    _world: std::marker::PhantomData<&'a World>,
    // Stays on the thread that made it: the value is that thread's.
    _here: std::marker::PhantomData<*const ()>,
}

impl<'a> NilKept<'a> {
    pub fn new(w: &'a World) -> NilKept<'a> {
        Self::hold(w, false)
    }

    /// A screen's hold (the desks, the cap board): while it holds the
    /// world, the NIL medians, the bid lifts and the college market read
    /// each program's college players from the kept lists
    /// (`World::kept_college`) instead of walking everyone, and find the
    /// same men in the same order. The world's own reads never take it.
    pub fn screen(w: &'a World) -> NilKept<'a> {
        Self::hold(w, true)
    }

    fn hold(w: &'a World, screen: bool) -> NilKept<'a> {
        let at = w as *const World as usize;
        let owner = KEPT.with(|k| match k.get() {
            Some((a, ..)) if a == at => false,
            // Another world held on this thread (a tool's two worlds):
            // this one works its medians out on each read.
            Some(_) => false,
            None => {
                k.set(Some((at, screen, None)));
                true
            }
        });
        let _paid = PaidScope::open(w);
        NilKept { owner, _paid, _world: std::marker::PhantomData, _here: std::marker::PhantomData }
    }
}

impl Drop for NilKept<'_> {
    fn drop(&mut self) {
        if self.owner {
            KEPT.with(|k| k.set(None));
        }
    }
}

/// Whether a screen holds `w` on this thread ([`NilKept::screen`]): its
/// reads take the college players from the kept lists.
pub(crate) fn screen_read(w: &World) -> bool {
    let at = w as *const World as usize;
    KEPT.with(|k| matches!(k.get(), Some((a, true, _)) if a == at))
}

/// Everyone at the college stage at one of `programs`, in the people
/// list's order: from the kept lists under a screen's hold, else a walk of
/// everyone. The same men either way.
pub(crate) fn college_men(w: &World, programs: &[usize]) -> Vec<usize> {
    if super::scan::in_use() {
        // The scan table's rows (`World::people_where`): the same men, in
        // the people list's order, without reading each one.
        let mut on = vec![false; w.programs.len()];
        for &j in programs {
            on[j] = true;
        }
        return w
            .people_where(|r| {
                r.stage == Stage::College && r.college().is_some_and(|j| on.get(j).copied().unwrap_or(false))
            })
            .filter(|(_, p)| {
                p.stage == Stage::College && p.college.is_some_and(|j| on.get(j).copied().unwrap_or(false))
            })
            .map(|(i, _)| i)
            .collect();
    }
    if screen_read(w) {
        let kept = w.kept_college(programs);
        #[cfg(test)]
        assert_eq!(kept, walked_college(w, programs), "the kept college lists hold everyone a walk finds");
        kept
    } else {
        walked_college(w, programs)
    }
}

/// [`college_men`] by a walk of everyone.
fn walked_college(w: &World, programs: &[usize]) -> Vec<usize> {
    let mut on = vec![false; w.programs.len()];
    for &j in programs {
        on[j] = true;
    }
    (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::College && p.college.is_some_and(|j| on.get(j).copied().unwrap_or(false))
        })
        .collect()
}

/// Starters' median play by division and position, the bar a player's NIL
/// is read against (NaN where a level has no starter there), on the men
/// who started a season at their school (`level_starter`). Worked out once
/// while a [`NilKept`] holds the world.
pub(crate) fn nil_medians(w: &World) -> Medians {
    let at = w as *const World as usize;
    match KEPT.with(|k| k.get()) {
        Some((a, _, Some(m))) if a == at => {
            // Every test that reads a kept value checks it against a fresh
            // walk, bit for bit (SP7's first proof).
            #[cfg(test)]
            {
                let fresh = fresh_medians(w);
                assert!(
                    m.iter().flatten().zip(fresh.iter().flatten()).all(|(a, b)| a.same_bits() == b.same_bits()),
                    "kept NIL medians differ from a fresh walk"
                );
                KEPT_READS.with(|c| c.set(c.get() + 1));
            }
            m
        }
        Some((a, screen, None)) if a == at => {
            // With the scan table on, the fresh walk reads only the rows'
            // starters: the same men as the kept lists give, fewer read.
            let m = if screen && !super::scan::in_use() { screen_medians(w) } else { fresh_medians(w) };
            KEPT.with(|k| k.set(Some((at, screen, Some(m)))));
            m
        }
        _ => fresh_medians(w),
    }
}

/// [`nil_medians`] from every program's kept college players (a screen's
/// read): the men a walk finds, in its order.
fn screen_medians(w: &World) -> Medians {
    let all: Vec<usize> = (0..w.programs.len()).collect();
    let m = medians_of(w, college_men(w, &all).into_iter().map(|i| &w.people[i]));
    #[cfg(test)]
    {
        let fresh = fresh_medians(w);
        assert!(
            m.iter().flatten().zip(fresh.iter().flatten()).all(|(a, b)| a.same_bits() == b.same_bits()),
            "a screen's NIL medians differ from a fresh walk"
        );
    }
    m
}

/// [`nil_medians`] worked out from the people: one walk over everyone.
pub(crate) fn fresh_medians(w: &World) -> Medians {
    medians_of(w, w.people_where(|r| r.starter_who_played()).map(|(_, p)| p))
}

/// [`nil_medians`] from `men` (everyone, or everyone at the college stage).
fn medians_of<'a>(w: &World, men: impl Iterator<Item = &'a Person>) -> Medians {
    let mut v: [[Vec<f64>; POSITION_COUNT]; DIVISION_COUNT] = Default::default();
    for p in men {
        if level_starter(p)
            && let (Some(c), Some(perf)) = (p.college, p.last_performance.get())
        {
            v[w.programs[c].division as usize][p.player.position.index()].push(perf);
        }
    }
    let mut m = [[f64::NAN; POSITION_COUNT]; DIVISION_COUNT];
    for (d, list) in v.iter_mut().enumerate() {
        for (k, x) in list.iter_mut().enumerate() {
            x.sort_by(|a, b| a.same_cmp(b));
            if !x.is_empty() {
                m[d][k] = x[x.len() / 2];
            }
        }
    }
    m
}

/// Each money level's lift over its division at each spot (P4, the rest of
/// FBS, FCS, below; `nil_bid::level`): the median play of its starters
/// less the median of all its division's starters. Item 6's shares are a
/// median starter's at his own level, so the bid side reads a man against
/// the starters at his school's level, not the whole division: a median
/// Power 4 starter sits several points over the FBS median and was bid
/// as a star (2026-11-17, Cain "yes" to 2a). FCS and below read their own
/// division as it is (no lift).
pub(crate) fn bid_lifts(w: &World) -> super::nil_bid::Lifts {
    if !screen_read(w) || super::scan::in_use() {
        return lifts_of(w, w.people_where(|r| r.starter_who_played()).map(|(_, p)| p));
    }
    // A screen's read: only the FBS programs' college players, the men
    // the walk's test takes, in its order.
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS).collect();
    let lifts = lifts_of(w, college_men(w, &fbs).into_iter().map(|i| &w.people[i]));
    #[cfg(test)]
    {
        let fresh = lifts_of(w, w.people.iter());
        assert!(
            lifts.iter().flatten().zip(fresh.iter().flatten()).all(|(a, b)| a.same_bits() == b.same_bits()),
            "a screen's bid lifts differ from a fresh walk"
        );
    }
    lifts
}

/// [`bid_lifts`] from `men` (everyone, or the FBS programs' college players).
fn lifts_of<'a>(w: &World, men: impl Iterator<Item = &'a Person>) -> super::nil_bid::Lifts {
    let mut level: [[Vec<f64>; POSITION_COUNT]; 2] = Default::default();
    let mut fbs: [Vec<f64>; POSITION_COUNT] = Default::default();
    for p in men {
        if level_starter(p)
            && let (Some(c), Some(perf)) = (p.college, p.last_performance.get())
            && w.programs[c].division == Division::FBS
        {
            let k = p.player.position.index();
            fbs[k].push(perf);
            level[super::nil_bid::level(&w.programs[c]).min(1)][k].push(perf);
        }
    }
    let median = |v: &mut Vec<f64>| {
        v.sort_by(|a, b| a.same_cmp(b));
        (!v.is_empty()).then(|| v[v.len() / 2])
    };
    let mut lifts = [[0.0; POSITION_COUNT]; 4];
    for k in 0..POSITION_COUNT {
        let Some(all) = median(&mut fbs[k]) else { continue };
        for (l, list) in level.iter_mut().enumerate() {
            if let Some(m) = median(&mut list[k]) {
                lifts[l][k] = m - all;
            }
        }
    }
    lifts
}

/// A college player's weight in program `j`'s third-party money today:
/// his payroll weight before two pots (`nil_weight`), his market price's
/// unit from July 2025 (`nil_bid::market_unit`).
pub(crate) fn nil_value(
    w: &World,
    j: usize,
    p: &Person,
    medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT],
    two: bool,
) -> f64 {
    let (role, edge) = nil_read(p, w.programs[j].division, medians);
    if two {
        super::nil_bid::market_unit(w, j, p, role, edge)
    } else {
        nil_weight(role, p.player.position, recruiting_stars(p), edge)
    }
}

/// The role program `j`'s depth chart gives `p` today
/// (`season::program_chart`), for one man; a whole roster reads the chart
/// once (`roster_split`). None when he isn't on its roster.
pub(crate) fn chart_role(w: &World, j: usize, p: &Person) -> Option<PlayingTime> {
    let id = p.player.id;
    super::season::program_chart(w, &w.programs[j], &w.seat_order())
        .into_iter()
        .find(|&(i, _)| w.people[i].player.id == id)
        .map(|x| x.1)
}

/// How July 1 reads a man's market (the third party's refit, 2026-11-25):
/// his play as `nil_read` gives it, in the role his school's depth chart
/// gives him today (`chart`, `season::program_chart`), the chart fall camp
/// will set, not the role he had last season. A school pays the lineup it
/// expects to play. A man with no college season yet stays a newcomer
/// whatever the chart says: his market was his signing.
///
/// Before, the split read last season's roles until camp. On seed 1's
/// July 2026 payday a Power 4 school had 12.9 of last season's starters
/// on its roster and 8.4 of them on the chart's first line of 24, so most
/// starting jobs had nobody priced as a starter, the men who would take
/// them were priced as backups, and the third party's pot went to the few
/// who were: the returning starters on the first line took a median
/// $5.13M at quarterback and the other men on it $1.19M, $859K and $280K
/// at receiver, and the whole first line $467K at receiver against The
/// NIL Standard's $726K and $614K at tackle against $907K.
pub(crate) fn market_read(
    p: &Person,
    div: Division,
    medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT],
    chart: Option<PlayingTime>,
) -> (Option<PlayingTime>, f64) {
    let (role, edge) = nil_read(p, div, medians);
    (role.map(|r| chart.unwrap_or(r)), edge)
}

/// How the NIL market reads a college player today: his role (None: no
/// college season yet) and his play over the level's starters at his spot.
pub(crate) fn nil_read(
    p: &Person,
    div: Division,
    medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT],
) -> (Option<PlayingTime>, f64) {
    if !college_season(p) {
        return (None, 0.0);
    }
    // A transfer is paid on the place he landed in until he plays there.
    if let Some((role, edge)) = p.cal.nil_role {
        return (Some(role), edge as f64);
    }
    let m = medians[div as usize][p.player.position.index()];
    let edge = match p.last_performance.get() {
        Some(x) if m.is_finite() => x - m,
        _ => 0.0,
    };
    (p.last_role, edge)
}

/// A median starter's revenue share by position against a receiver's
/// (minor bug 336): the College Sports Commission's 2025-26 revenue-share
/// medians against a receiver's $112.5K: quarterbacks $230K, defensive
/// linemen $150K, offensive linemen $133K, backs $108.5K, tight ends $93K;
/// linebackers and defensive backs read as receivers and specialists at
/// 0.4 (not in the data). Real schools spread the share over most of the
/// roster, more to starters and by position, where the collectives pay
/// their starters; before bug 336 the share followed the collective's
/// split (a backup 0.02 of a starter), and Power 4 offensive linemen paid
/// at all took a median $26K against the Commission's $133K.
pub(crate) fn share_at(pos: Position) -> f64 {
    match pos {
        Position::QB => 2.04,
        Position::EDGE | Position::DT => 1.33,
        Position::OT | Position::IOL => 1.18,
        Position::RB => 0.96,
        Position::TE => 0.83,
        Position::WR | Position::LB | Position::CB | Position::S => 1.0,
        Position::K | Position::P | Position::LS => 0.4,
    }
}

/// A college season on his record: his latest row that isn't a mission or
/// service year (unsigned) is a college one. An early or summer enrollee's
/// is still his high school's.
pub(crate) fn college_season(p: &Person) -> bool {
    p.player
        .history
        .iter()
        .rev()
        .find(|h| h.playing_time != PlayingTime::Unsigned)
        .is_some_and(|h| h.level.is_college())
}

/// A man who didn't start, against a starter who plays as he does: a
/// school pays the play it sees and the snaps that play has earned. The
/// rotation, the men who played a fifth to half of a full starter's snaps
/// (`college::real_role`), take half a starter's standing at the same play;
/// everyone else with a season, the backups and the men who sat, two
/// fifths. Fitted on the seed 321 world's July 2026 payday, played on from
/// January 1 on the engine (`nil_scheme market`, 8,952 Power 4 men), the
/// first payday read on true roles. Split by standing on its rows with
/// rosters at ESPN's 115, the paid Power 4 medians run RB $110K, WR $118K,
/// TE $95K, OL $140K, LB $123K, DB $125K and QB $224K against the College
/// Sports Commission's $108.5K, $112.5K, $93K, $133K, $112.5K, $115K and
/// $230K, DL $180K against $150K (its rotation is the deepest), the 10th
/// percentile $26-27K ($17.5-25K). The world's own payday, whose July
/// rosters run 132 men from before only a school's excess over the limit
/// was designated, pays 99 men a school and reads RB $88K, WR $102K, CB
/// $103K, S $100K, LB $93K, OT $123K, DT $139K and QB $168K. Proposed, not
/// confirmed.
///
/// Before (2026-12-09), a non-starter's standing was 1.5 times the share
/// of the level's starters he outplays, fitted on seed 1's July 2026
/// payday, whose roles were still fall camp's (seed 1 was built on
/// 1 November, before a season's role was read from the games he played,
/// 7 November): camp held good young players back, so its backups outplayed
/// many starters. Read from the games, a backup outplays almost none (on
/// seed 321 a median 4%), so the Power 4's backups took about $36K and the
/// paid medians ran RB $42K, WR $46K, LB $42K and S $41K.
const SHARE_ROTATION: f64 = 0.5;
const SHARE_BENCH: f64 = 0.4;

/// The year a man grows before the season his share pays for, in points
/// of play: going into his second year he sat 4.6 points over his play
/// last season on that payday (SD 3.2), an older man 0.75 (SD 2.8), so a
/// school reads last season's freshman as the player he is now. Measured
/// on seed 1, rounded; proposed, not confirmed.
const SHARE_YOUNG: f64 = 4.5;
const SHARE_OLD: f64 = 0.5;

/// A man's standing in his school's revenue share (the NIL split by value,
/// 2026-11-24, realism audit item 14): his worth against a median starter
/// at his spot at his school's money level, his position left out. Before,
/// the share knew three roles (a starter 1, the rotation 0.45, everyone
/// else 0.25), so every role sat on one step: on seed 1's July 2026 payday
/// the paid Power 4 players' 10th percentile ran $82-202K by position
/// against the Commission's $17.5-25K, 66% of a roster made $100K against
/// a real 35-45%, and every backup quarterback was paid the same.
///
/// - A starter (a transfer in the place he landed, else his role last
///   season): his play against the level's median starter at his spot, 3%
///   a point, the market's own step and floor (`nil_bid::BID_PLAY`).
/// - Anyone else with a season to read: a starter's standing at his play,
///   read ahead for the year he grows (`SHARE_YOUNG`, `SHARE_OLD`), times
///   his role's part of it (`SHARE_ROTATION`, `SHARE_BENCH`).
/// - No play to read (no college season yet, or a season he sat out): his
///   stars as his school's level reads them (`ShareBars::stars`), the
///   market's read of a recruit.
///
/// `season` is the one the money year pays for (the July 1's year).
pub(crate) fn share_standing(p: &Person, level: usize, season: i32, bars: &super::nil_bid::ShareBars) -> f64 {
    let pos = p.player.position;
    let Some(play) = p.last_performance.get().filter(|_| college_season(p)) else {
        return bars.stars(level, recruiting_stars(p));
    };
    let role = p.cal.nil_role.map_or(p.last_role, |r| Some(r.0));
    if role == Some(PlayingTime::Starter) {
        let edge = bars.median(level, pos).map_or(0.0, |m| play - m);
        return (super::nil_bid::BID_PLAY * edge.max(super::nil_bid::BID_FLOOR)).same_exp();
    }
    let step = if super::eligibility::school_year(p, season) <= 2 { SHARE_YOUNG } else { SHARE_OLD };
    let part = if role == Some(PlayingTime::Rotation) { SHARE_ROTATION } else { SHARE_BENCH };
    let edge = bars.median(level, pos).map_or(0.0, |m| play + step - m);
    part * (super::nil_bid::BID_PLAY * edge.max(super::nil_bid::BID_FLOOR)).same_exp()
}

/// A man's weight in his school's revenue share: his standing
/// (`share_standing`) × his position's worth (`share_at`) to the power of
/// how much of it a man at his standing is paid. The level's median paid
/// man and anyone over him is paid all of it. Under him it fades, and is
/// gone a three-star's distance under a four-star (`nil_bid::star_bid`):
/// the Commission's paid 10th percentile is the same $17.5-25K at every
/// position, the money a school pays a man for being on the team. Over
/// him the worth of the school's first quarterback (`first`,
/// `first_quarterback`) keeps growing at the same rate, because one
/// quarterback plays: the Commission's paid quarterbacks run to 7 times
/// their median at the 90th percentile, where offensive linemen run to
/// 3.8 times theirs. With every quarterback's worth growing, a school's
/// second quarterback took a median $540K and up to $1.9M on that payday;
/// with only the first's he takes $380K and up to $818K.
///
/// The median paid man: a Power 4 school pays 75% of its roster
/// (`NIL_PAID_P4`), so he reads as a four-star (0.25; measured 0.30 on
/// seed 1's July 2026 payday); the other levels pay 29%
/// (`NIL_PAID_OTHER`), mostly their starters, so he is a median starter
/// (1.0; measured 0.82 in the Group of 5 and 0.93 in FCS). Proposed, not
/// confirmed.
pub(crate) fn share_weight(pos: Position, standing: f64, level: usize, first: bool) -> f64 {
    if standing <= 0.0 {
        return 0.0;
    }
    let star = super::nil_bid::star_bid;
    let mid = if level == 0 { star(4) } else { 1.0 };
    let paid = 1.0 + (standing / mid).same_ln() / (star(4) / star(3)).same_ln();
    let paid = if first && pos == Position::QB { paid.max(0.0) } else { paid.clamp(0.0, 1.0) };
    standing * share_at(pos).same_powf(paid)
}

/// A school's first quarterback among `men` (each his spot, his standing
/// and his overall): its best by standing, then by how good he is. One
/// quarterback plays, so only his worth keeps growing over the median paid
/// man's (`share_weight`). The read is the split's own, so a young
/// backup's year ahead can pass a returning starter's play.
fn first_quarterback(men: impl Iterator<Item = (Position, f64, f64)>) -> Option<usize> {
    men.enumerate()
        .filter(|(_, m)| m.0 == Position::QB)
        .max_by(|(_, a), (_, b)| a.1.same_cmp(&b.1).then(a.2.same_cmp(&b.2)))
        .map(|(k, _)| k)
}

/// A July split's two parts for one player (minor bug 336): the school's
/// revenue share by `share_weight` and the collective's money by
/// `nil_value`, each over its own roster total. In two pots only the
/// school's part is read from here: the third party's fills each man from
/// it up to his market price (`fill_to_market`). `money` is the
/// program's year of money and `s` the school's share of it. The
/// collective pays its roster `NIL_ROSTER` of its part before two pots and
/// keeps the rest for the year's recruits and transfers, and all of it in
/// two pots (`two`, minor bug 354); the school pays its whole revenue
/// share to the roster, as real schools do (before, it paid 0.6 of it too,
/// and on the shipped seed 41 world's July 2026 payday every Power 4
/// position's median ran about 0.64 of the College Sports Commission's
/// 2025-26 revenue-share medians once the split was spread).
pub(crate) fn july_split(money: f64, s: f64, share: (f64, f64), coll: (f64, f64), two: bool) -> (f64, f64) {
    let roster = money * if two { NIL_ROSTER_TWO } else { NIL_ROSTER };
    (money * s * share.0 / share.1.max(1e-9), roster * (1.0 - s) * coll.0 / coll.1.max(1e-9))
}
/// What a player holds going into a July split (`roster_split`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum NilHeld {
    /// Nothing: his split.
    None,
    /// A deal that stands as written (signed, landed on, multi-year).
    Fixed(f64),
    /// A keep-him offer: his floor, standing only past his split.
    Floor(f64),
}

/// What an AI school's player holds for money year `year`: a deal he
/// signed or landed on, a multi-year deal or a keep-him offer.
pub(crate) fn ai_held(p: &Person, year: i32) -> NilHeld {
    match p.cal.nil_deal.filter(|d| d.pays(year)) {
        Some(d) if d.kind == super::nil_bid::DealKind::Keep && !d.contract() => NilHeld::Floor(d.amount),
        Some(d) => NilHeld::Fixed(d.amount),
        None => NilHeld::None,
    }
}

/// An arrival on the July roster: a man who hasn't played a season at his
/// school yet (a signee, or a transfer who landed, `PersonCal::nil_role`).
pub(crate) fn arrival(p: &Person, div: Division, medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT]) -> bool {
    p.cal.nil_role.is_some() || nil_read(p, div, medians).0.is_none()
}

/// One man's place in a July split (`roster_split`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SplitRow {
    pub i: usize,
    /// His revenue share and the collective's money meant for him (before
    /// NIL Go), the rest of the money spread over the men without a deal.
    pub school: f64,
    pub coll: f64,
    /// The deal that fixes his money, if one stands.
    pub fixed: Option<f64>,
    /// The school's part of that deal: his revenue share by his standing,
    /// never past the deal (0 with no deal, or outside the paid set). The
    /// third party pays the rest of it.
    pub fixed_school: f64,
    /// In the set the school pays revenue share at all (item 13).
    pub paid: bool,
    /// How the split read his market (`market_read`): his role on the
    /// depth chart (None: no college season yet) and his play over his
    /// division's starters at his spot. NIL Go's range reads the same.
    pub role: Option<PlayingTime>,
    pub edge: f64,
}

/// The third party's money for each man of a roster in two pots (the third
/// party's refit, 2026-11-25): it fills every man from his revenue share
/// (`school`) up to the same multiple of his market price (`price`: the
/// year's money × `nil_bid::market_unit`, his school's top bid for him),
/// the multiple that spends `pot`. So a man's whole pay is his market
/// price wherever a third party pays him, and his revenue share where the
/// school already pays him more; the multiple is 1 when the roster's
/// prices add up to the money, over it at a school with money left after
/// every man is at his price, under it at one whose deals have taken the
/// room.
///
/// Before, the pot was split by a payroll weight of its own, whatever the
/// school paid the same man (`nil_bid::market_unit`).
pub(crate) fn fill_to_market(school: &[f64], price: &[f64], pot: f64) -> Vec<f64> {
    let fill = Fill::read(school, price, pot);
    school.iter().zip(price).map(|(s, v)| fill.pays(*s, *v)).collect()
}

/// The multiple of his market price a third party fills a roster's men to
/// (`fill_to_market`), so one more man can be read on it: what a deal
/// holder's split would be without his deal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fill {
    /// The multiple of his price each priced man is filled to.
    mu: f64,
    /// The last rounding, so the pot is spent to the dollar.
    trim: f64,
}

impl Fill {
    /// The fill that spends `pot` over the men of `school` and `price`.
    pub(crate) fn read(school: &[f64], price: &[f64], pot: f64) -> Fill {
        let total: f64 = price.iter().filter(|x| **x > 0.0).sum();
        if pot <= 0.0 || total <= 0.0 {
            return Fill { mu: 0.0, trim: 0.0 };
        }
        let filled = |mu: f64| -> f64 {
            school.iter().zip(price).filter(|x| *x.1 > 0.0).map(|(s, v)| (mu * v - s).max(0.0)).sum()
        };
        // At `hi` every priced man is over his share by the whole pot or more.
        let under: f64 = school.iter().zip(price).filter(|x| *x.1 > 0.0).map(|x| *x.0).sum();
        let (mut lo, mut hi) = (0.0, (pot + under) / total);
        for _ in 0..60 {
            let mu = 0.5 * (lo + hi);
            if filled(mu) > pot { hi = mu } else { lo = mu }
        }
        let got = filled(hi);
        Fill { mu: hi, trim: if got > 0.0 { pot / got } else { 0.0 } }
    }

    /// What the third party pays a man the school pays `school`, at market
    /// price `price` (0: no third-party money for him).
    pub(crate) fn pays(&self, school: f64, price: f64) -> f64 {
        if price > 0.0 { self.trim * (self.mu * price - school).max(0.0) } else { 0.0 }
    }
}

/// The July split an AI school makes (the new NIL scheme, items 5, 9 and
/// 13), and so the roster split your desk shows beside each box: who the
/// school pays at all (about 75% of a Power 4 roster and 29% elsewhere get
/// revenue share, the College Sports Commission's 2025-26 counts; by his
/// standing (`share_standing`) and how good he is, a deal holder like
/// anyone else, never a walk-on), each man's revenue share by his own weight
/// (`share_weight`), the third party's money on top up to his market price
/// (`fill_to_market`, on the role `chart` gives him: `market_read`), the
/// deals that stand (`held`), and the money left after them spread over
/// everyone else the same way. A man with no college season and no deal
/// gets no third-party money: his market was his signing, and he signed
/// for the scholarship. Before two pots the collective splits by payroll
/// weight (`july_split`). Before, your desk's going rate was a flat 0.6 of
/// this (the room kept for your offers), so it read well under what the
/// same man earned at a rival (2026-11-18); now your class's and
/// transfers' deals take their room the way an AI school's do.
#[allow(clippy::too_many_arguments)]
pub(crate) fn roster_split(
    w: &World,
    j: usize,
    roster: &[usize],
    year_money: f64,
    s: f64,
    two: bool,
    medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT],
    bars: &super::nil_bid::ShareBars,
    season: i32,
    chart: &[(usize, PlayingTime)],
    held: impl Fn(&Person, usize) -> NilHeld,
) -> Vec<SplitRow> {
    let div = w.programs[j].division;
    let level = super::nil_bid::level(&w.programs[j]);
    let chart: std::collections::HashMap<usize, PlayingTime> = chart.iter().copied().collect();
    let reads: Vec<(Option<PlayingTime>, f64)> =
        roster.iter().map(|&i| market_read(&w.people[i], div, medians, chart.get(&i).copied())).collect();
    let holds: Vec<NilHeld> = roster.iter().map(|&i| held(&w.people[i], i)).collect();
    let standing: Vec<f64> = roster.iter().map(|&i| share_standing(&w.people[i], level, season, bars)).collect();
    // The paid set fills by standing, a deal holder like anyone else: a
    // deal is paid whatever the set says (by the third party alone outside
    // it), so it needs no place of its own. Before (2026-11-25), every deal
    // holder came first, a keep-him offer's too, and once a class held
    // deals the men without one were out whatever their standing.
    let mut order: Vec<(f64, f64, usize)> =
        roster.iter().zip(&standing).map(|(&i, &at)| (at, w.people[i].player.overall(), i)).collect();
    order.sort_by(|a, b| b.0.same_cmp(&a.0).then(b.1.same_cmp(&a.1)));
    let frac = if level == 0 { NIL_PAID_P4 } else { NIL_PAID_OTHER };
    let n = (frac * roster.len() as f64).round() as usize;
    let paid_set: std::collections::HashSet<usize> =
        order.iter().filter(|o| !w.people[o.2].walk_on).take(n).map(|o| o.2).collect();
    // One quarterback plays: the first of the quarterbacks it pays.
    let first = first_quarterback(roster.iter().zip(&standing).map(|(&i, &at)| {
        let p = &w.people[i];
        (p.player.position, if paid_set.contains(&i) { at } else { f64::NEG_INFINITY }, p.player.overall())
    }));
    let share: Vec<f64> = roster
        .iter()
        .zip(&standing)
        .enumerate()
        .map(|(k, (&i, &at))| {
            if paid_set.contains(&i) {
                share_weight(w.people[i].player.position, at, level, first == Some(k))
            } else {
                0.0
            }
        })
        .collect();
    // Walk-ons and the deepest backups, outside the paid set, get nothing
    // from the collective either; in two pots neither does a man with no
    // college season, whose third-party money is the deal he signed.
    let coll_value: Vec<f64> = roster
        .iter()
        .zip(&reads)
        .map(|(&i, &(role, edge))| {
            let p = &w.people[i];
            let deep =
                !paid_set.contains(&i) && !matches!(role, None | Some(PlayingTime::Starter | PlayingTime::Rotation));
            if p.walk_on || deep {
                0.0
            } else if two {
                role.map_or(0.0, |_| super::nil_bid::market_unit_on(bars, level, p, role, edge))
            } else {
                nil_weight(role, p.player.position, recruiting_stars(p), edge)
            }
        })
        .collect();
    let shares: f64 = share.iter().sum();
    let row = |k: usize, school: f64, coll: f64, fixed: Option<f64>, fixed_school: f64| SplitRow {
        i: roster[k],
        school,
        coll,
        fixed,
        fixed_school,
        paid: paid_set.contains(&roster[k]),
        role: reads[k].0,
        edge: reads[k].1,
    };
    let floor = |h: NilHeld, split: f64| match h {
        NilHeld::None => None,
        NilHeld::Fixed(x) => Some(x),
        NilHeld::Floor(x) => (x > split).then_some(x),
    };
    if !two {
        let total: f64 = coll_value.iter().sum();
        let parts: Vec<(f64, f64, Option<f64>)> = (0..roster.len())
            .map(|k| {
                let (school, coll) = july_split(year_money, s, (share[k], shares), (coll_value[k], total), two);
                (school, coll, floor(holds[k], school + coll))
            })
            .collect();
        let fixed: f64 = parts.iter().filter_map(|x| x.2).sum();
        let rest: f64 = parts.iter().filter(|x| x.2.is_none()).map(|x| x.0 + x.1).sum();
        // The rest of the money splits over the rest of the roster.
        let lambda = if rest > 0.0 { ((year_money - fixed) / rest).max(0.0) } else { 0.0 };
        return parts
            .into_iter()
            .enumerate()
            .map(|(k, (school, coll, fixed))| row(k, school * lambda, coll * lambda, fixed, 0.0))
            .collect();
    }
    // Two pots. The split with nobody holding a deal: each man's revenue
    // share, and the third party's pot filling everyone to his price.
    let school: Vec<f64> =
        share.iter().map(|&mine| july_split(year_money, s, (mine, shares), (0.0, 1.0), two).0).collect();
    let price: Vec<f64> = coll_value.iter().map(|v| year_money * v).collect();
    let open = fill_to_market(&school, &price, year_money - school.iter().sum::<f64>());
    // The deals that stand as written, and the keep-him offers past it.
    let fixed: Vec<Option<f64>> = (0..roster.len()).map(|k| floor(holds[k], school[k] + open[k])).collect();
    if fixed.iter().all(|x| x.is_none()) {
        return (0..roster.len()).map(|k| row(k, school[k], open[k], None, 0.0)).collect();
    }
    // A deal holder's revenue share is his standing's too, never past his
    // deal, and the third party pays the rest of the deal; what a deal
    // under his share frees goes to the rest of the paid set by weight.
    // Before (2026-11-25), the school paid a deal in the program's ratio
    // of its two pots whatever his standing, so a three-star's $30K deal
    // was $19K of revenue share.
    let pot: f64 = school.iter().sum();
    let mut capped = vec![false; roster.len()];
    let rate = loop {
        let open_weight: f64 = (0..roster.len()).filter(|&k| !capped[k]).map(|k| share[k]).sum();
        let taken: f64 = (0..roster.len()).filter(|&k| capped[k]).filter_map(|k| fixed[k]).sum();
        let rate = if open_weight > 0.0 { (pot - taken).max(0.0) / open_weight } else { 0.0 };
        let over: Vec<usize> = (0..roster.len())
            .filter(|&k| !capped[k] && share[k] > 0.0 && fixed[k].is_some_and(|x| rate * share[k] > x))
            .collect();
        if over.is_empty() {
            break rate;
        }
        for k in over {
            capped[k] = true;
        }
    };
    let mut by_standing: Vec<f64> = share.iter().map(|&mine| rate * mine).collect();
    let mut fixed_school: Vec<f64> =
        (0..roster.len()).map(|k| fixed[k].map_or(0.0, |x| by_standing[k].min(x))).collect();
    // The money left after the deals. The rest keep their revenue shares
    // while it covers them and the third party fills them from what
    // remains; where the deals have overrun the third party's pot, the
    // rest's shares give way and the school covers the deals' gaps.
    let left = (year_money - fixed.iter().flatten().sum::<f64>()).max(0.0);
    let shares_left: f64 = (0..roster.len()).filter(|&k| fixed[k].is_none()).map(|k| by_standing[k]).sum();
    let keep = if shares_left > left { left / shares_left } else { 1.0 };
    if keep < 1.0 {
        let freed = (1.0 - keep) * shares_left;
        let gaps: f64 = (0..roster.len()).filter_map(|k| fixed[k].map(|x| x - fixed_school[k])).sum();
        if gaps > 0.0 {
            for (part, x) in fixed_school.iter_mut().zip(&fixed) {
                if let Some(x) = x {
                    let gap = x - *part;
                    *part += (freed * gap / gaps).min(gap);
                }
            }
        }
        for x in by_standing.iter_mut() {
            *x *= keep;
        }
    }
    let (rest_school, rest_price): (Vec<f64>, Vec<f64>) =
        (0..roster.len()).map(|k| if fixed[k].is_none() { (by_standing[k], price[k]) } else { (0.0, 0.0) }).unzip();
    let fill = Fill::read(&rest_school, &rest_price, left - keep * shares_left);
    // A deal holder's row carries his own split of what is left too, the
    // going rate your desk shows beside his deal.
    (0..roster.len())
        .map(|k| row(k, by_standing[k], fill.pays(by_standing[k], price[k]), fixed[k], fixed_school[k]))
        .collect()
}

/// The share of a collective's money its July split pays the roster before
/// two pots (bug 100's fit to Opendorse's 2021-25 NIL earnings).
pub(crate) const NIL_ROSTER: f64 = 0.6;
/// The same in two pots (minor bug 354): the whole collective part. At 0.6
/// Power 4 starters with a college season ran 20-55% under The NIL
/// Standard's 2026 medians on the shipped seed 41 world (QB $926K against
/// $2M), with the school's share already spread as real; the year's
/// signees and transfers are on the July roster, and the collective's
/// offers to them read its budget apart (proposed, not confirmed).
pub(crate) const NIL_ROSTER_TWO: f64 = 1.0;

/// A program's whole payroll weight (its roster by `nil_value`).
fn nil_pool(
    w: &World,
    j: usize,
    leaving: &std::collections::HashSet<usize>,
    medians: &[[f64; POSITION_COUNT]; DIVISION_COUNT],
) -> f64 {
    let two = super::ncaa::two_pots(w.today);
    w.programs[j]
        .roster
        .iter()
        .filter(|i| !leaving.contains(i))
        .map(|&i| nil_value(w, j, &w.people[i], medians, two))
        .sum()
}

/// What program `j` will go to for a transfer (11.16; the new NIL scheme,
/// items 5-7): its top bid, its whole NIL budget × his spot's share × his
/// talent there (the role he would have, his play against its level's
/// starters at his spot, no top), in its two pots as NIL Go would clear
/// the third party's part: (school, collective, the bid itself). A
/// starting quarterback who played well draws seven figures at a big
/// program; a backup lineman a few thousand.
pub(crate) fn portal_nil(
    w: &World,
    j: usize,
    p: &Person,
    (role, edge): (PlayingTime, f64),
    lifts: &super::nil_bid::Lifts,
    free: bool,
) -> (f64, f64, f64) {
    let prog = &w.programs[j];
    // Bid against the starters at its own level (`bid_lifts`); NIL Go's
    // range reads the payroll's weight, on his division's medians.
    let lift = lifts[super::nil_bid::level(prog)][p.player.position.index()];
    let talent = super::nil_bid::bid_talent(Some(role), recruiting_stars(p), edge - lift);
    // A man who would sit a season is worth less to it, a
    // torn knee or an arrest costs him money (`recruit_risk`), and what the
    // staff heard of how he works moves it (`character`).
    let gross = super::nil_bid::top_bid(super::sports_act::newcomer_budget(w, j), p.player.position, talent)
        * super::legacy::college::split_q(w, j, 1)
        * super::sports_act::bid_share(w, j, p)
        * super::recruit_risk::bid_share(w, j, p)
        * super::character::bid_share(w, j, p);
    let (school, coll) =
        pots(prog, &w.changes, w.today, gross, super::nil_bid::range_top(w, j, p, Some(role), edge), free);
    (school, coll, gross)
}

/// The collective's usual portal money for an entrant at program `j`, the
/// read his first answer to your offer measures it against (N1): his role
/// taken as the one he has now, his play read at that level. In its two
/// pots (B18): (the school's revenue share, the collective's cleared deal).
pub(crate) fn portal_usual(w: &World, j: usize, i: usize) -> (f64, f64) {
    let p = &w.people[i];
    if w.programs[j].collective.budget <= 0.0 {
        return (0.0, 0.0);
    }
    let medians = nil_medians(w);
    let div = w.programs[j].division;
    let from = p.college.map_or(div, |c| w.programs[c].division);
    let m = medians[div as usize][p.player.position.index()];
    let edge = match super::nil_bid::season_read(w, p) {
        Some(x) if m.is_finite() => x - competition_discount(from) + competition_discount(div) - m,
        _ => 0.0,
    };
    let role = p.last_role.unwrap_or(PlayingTime::Rotation);
    let (school, coll, _) = portal_nil(w, j, p, (role, edge), &bid_lifts(w), nil_go_free(w) == Some(j));
    (school, coll)
}

/// The top of NIL Go's range for an entrant at program `j` (B18), read the
/// way `portal_usual` reads him: his role as the one he has now, his play
/// at that level.
pub(crate) fn portal_top(w: &World, j: usize, i: usize) -> f64 {
    let p = &w.people[i];
    let medians = nil_medians(w);
    let div = w.programs[j].division;
    let from = p.college.map_or(div, |c| w.programs[c].division);
    let m = medians[div as usize][p.player.position.index()];
    let edge = match super::nil_bid::season_read(w, p) {
        Some(x) if m.is_finite() => x - competition_discount(from) + competition_discount(div) - m,
        _ => 0.0,
    };
    let role = p.last_role.unwrap_or(PlayingTime::Rotation);
    go_top(w, j, p, role, edge)
}

/// What moved a player's lean when July paid him far under his worth.
pub(crate) const FELL_SHORT: &str = "his NIL deal fell short of his worth";

/// July 1, the new money year (T3, 11.5): each collective (and from 2025
/// each school's revenue share) pays its roster; big money can backfire.
pub(crate) fn nil_payouts(w: &mut World) {
    use super::nil_bid;
    let pn = w.programs.len();
    w.rebuild_rosters();
    // The bars today's revenue shares and market prices read each man
    // against, kept in the book for the year (`nil_bid::ShareBars`), and
    // the star lift read from the same men.
    w.nil_book.bars = nil_bid::ShareBars::read(w);
    w.nil_book.star_lift = w.nil_book.bars.lift;
    // Your deals: every NIL dollar of yours is yours to hand out (lane 10;
    // Cain 2026-11-07), and every arrival has his (`fill_deals`).
    fo::college::fill_deals(w);
    let deals = fo::college::roster_deals(w);
    let today = w.today;
    let year = today.year();
    let two = super::ncaa::two_pots(today);
    // What each of your players' roster split gives him (an AI school's
    // July 1 at your program, `fo::college::splits_for`): the worth a deal
    // far under it falls short of.
    let worth: std::collections::HashMap<u32, f64> = deals.as_ref().map_or_else(Default::default, |d| {
        fo::college::splits_for(w, d.0, year).into_iter().map(|x| (x.0, x.1 + x.2)).collect()
    });
    // NIL Go's comparisons this July are last July's (item 10); a world
    // with none yet reads its programs' pots.
    if two && w.nil_book.year == 0 {
        w.nil_book = nil_bid::NilBook::from_pots(w);
    }
    // Each of your players as the day paid him (`fo::college::after_payouts`).
    let mut yours: Vec<fo::college::PaidMan> = Vec::new();
    // Your collective's deals NIL Go held back: (players, dollars).
    let mut held = (0usize, 0.0f64);
    let medians = nil_medians(w);
    let bars = w.nil_book.bars.clone();
    let go_free = nil_go_free(w);
    // Your depth chart's order, for the chart each school is paid on.
    let order = w.seat_order();
    // What each player cleared from third parties today, per unit of his
    // market price: next year's book.
    let mut book: Vec<(usize, f64)> = Vec::new();
    // What each money level's AI schools pay their arrivals today, as a
    // share of the year's money: (sum of shares, schools).
    let mut new_share = [(0.0f64, 0usize); 4];
    for j in 0..pn {
        // Buyouts paid in by the schools that took its players under
        // contract (item 12) are this year's money too.
        let buyouts = std::mem::take(&mut w.programs[j].collective.buyouts);
        let year_money = w.programs[j].collective.budget * super::legacy::college::split_q(w, j, 0) + buyouts;
        let roster = w.programs[j].roster.clone();
        if roster.is_empty() {
            continue;
        }
        let div = w.programs[j].division;
        let level = nil_bid::level(&w.programs[j]);
        // In two pots the third party pays the lineup the school expects
        // to play: each man in the role its depth chart gives him today
        // (`market_read`).
        let chart = if two { super::season::program_chart(w, &w.programs[j], &order) } else { Vec::new() };
        // From July 2025 the school's revenue share and the collective pay
        // apart, and NIL Go clears the collective's deals (B18).
        let s = {
            let prog = &w.programs[j];
            let b = prog.collective.budget;
            if b > 0.0 { (super::ncaa::school_pot(prog, today) / b).clamp(0.0, 1.0) } else { 0.0 }
        };
        let mut paid: Vec<(f64, usize)> = match deals.as_ref().filter(|d| d.0 == j) {
            Some(d) => {
                // A player paid far under what the roster split gives a man
                // in his role hears it from his family and his agent: his
                // lean toward the portal grows (proposed, not confirmed:
                // under half his split, a split of $25K or more).
                let mut v = Vec::with_capacity(roster.len());
                let on_chart: std::collections::HashMap<usize, PlayingTime> = chart.iter().copied().collect();
                for &i in &roster {
                    let (role, edge) = market_read(&w.people[i], div, &medians, on_chart.get(&i).copied());
                    let top = nil_bid::range_top(w, j, &w.people[i], role, edge);
                    let fair = worth.get(&w.people[i].player.id).copied().unwrap_or(0.0);
                    // Your revenue share and your collective deal, which NIL
                    // Go clears to the top of his range (B18); before two
                    // pots one deal. A player with no deal gets nothing.
                    let id = w.people[i].player.id;
                    let written = if two { d.2.get(&id).copied().unwrap_or(0.0) } else { 0.0 };
                    // Sandbox mode's NIL Go switch: your deals clear in full.
                    let r = nil_bid::review(today, written, top, 0.0, !two || go_free == Some(j));
                    nil_bid::count(w, written, &r);
                    super::infractions::refused::keep(w, i, j, written, &r, super::infractions::Gain::Paid, true);
                    let cleared = if two { r.cleared } else { 0.0 };
                    if written - cleared > 0.5 {
                        held.0 += 1;
                        held.1 += written - cleared;
                    }
                    let share = d.1.get(&id).copied().unwrap_or(0.0);
                    let money = share + cleared;
                    // A deal he agreed to with you in a talk this money year
                    // is his own yes, never a July upset; an offer under his
                    // number upset him the day you made it (negotiation
                    // item 5, `deals::offered`).
                    let agreed = super::folk::persona::deals::agreed_money(w, id, today.add(-365));
                    let p = &mut w.people[i];
                    p.cal.nil_school = share as f32;
                    // One leaving through the portal has no deal with you to
                    // be upset about: it ended the day he entered.
                    let leaving = p.cal.portal.is_some_and(|e| !e.on_hold());
                    let upset = !agreed && !leaving && fair >= 25_000.0 && money < 0.5 * fair && p.college_seasons < 4;
                    if upset {
                        p.cal.lean = clamp(p.cal.lean * 1.35 + 0.01, 0.0, 0.95);
                        p.cal.lean_events.push((today, FELL_SHORT, 1.35));
                    }
                    yours.push(fo::college::PaidMan {
                        man: fo::college::Unpaid { id, money, worth: fair, upset, walk_on: p.walk_on },
                        school: share,
                        coll: cleared,
                        leaving,
                    });
                    v.push((money, i));
                }
                v
            }
            None => {
                // The split (items 5, 9 and 13; `roster_split`): what each
                // man signed for or landed on stands, a keep-him offer is
                // his floor, and the rest of the money splits over the rest.
                let rows = roster_split(w, j, &roster, year_money, s, two, &medians, &bars, year, &chart, |p, _| {
                    ai_held(p, year)
                });
                if two && year_money > 0.0 {
                    let new: f64 =
                        rows.iter().filter(|r| arrival(&w.people[r.i], div, &medians)).filter_map(|r| r.fixed).sum();
                    new_share[level].0 += (new / year_money).min(1.0);
                    new_share[level].1 += 1;
                }
                let mut v = Vec::with_capacity(roster.len());
                for row in rows {
                    let i = row.i;
                    // NIL Go's book reads what he cleared per unit of his
                    // market price (item 10).
                    let u = nil_bid::market_unit_on(&bars, level, &w.people[i], row.role, row.edge);
                    let (school, cleared) = match row.fixed {
                        // In two pots the school pays its part of his deal,
                        // his revenue share by his standing and never past
                        // the deal, and the collective the rest; a deal
                        // holder past the paid set is paid by the collective
                        // alone (`roster_split`). Before two pots a deal
                        // splits in the program's ratio.
                        Some(x) if two => (row.fixed_school, x - row.fixed_school),
                        Some(x) if row.paid => (x * s, x * (1.0 - s)),
                        Some(x) => (0.0, x),
                        None => {
                            let top = nil_bid::range_top(w, j, &w.people[i], row.role, row.edge);
                            let room =
                                if two { super::ncaa::share_room(&w.programs[j], year, &w.changes) } else { 0.0 };
                            let r = nil_bid::review(today, row.coll, top, room, go_free == Some(j));
                            nil_bid::count(w, row.coll, &r);
                            super::nil_bid::moved_in(w, j, r.moved);
                            super::infractions::refused::keep(
                                w,
                                i,
                                j,
                                row.coll,
                                &r,
                                super::infractions::Gain::Paid,
                                true,
                            );
                            (row.school + r.moved, r.cleared)
                        }
                    };
                    // The book reads the market's own split: a deal made
                    // during the year was reviewed when it was made, and
                    // a signee's price reads his stars, not his place.
                    if row.fixed.is_none() && cleared > 0.0 && u > 0.0 {
                        book.push((level, cleared / u));
                    }
                    w.people[i].cal.nil_school = school as f32;
                    v.push((school + cleared, i));
                }
                v
            }
        };
        paid.sort_by(|a, b| b.0.same_cmp(&a.0));
        let team_median = {
            let mut v: Vec<f64> = roster.iter().filter_map(|&i| w.people[i].last_performance.get()).collect();
            v.sort_by(|a, b| a.same_cmp(b));
            if v.is_empty() { 50.0 } else { v[v.len() / 2] }
        };
        let mut jealousy = 0.0;
        for (k, &(money, i)) in paid.iter().enumerate() {
            let p = &mut w.people[i];
            // A new big deal is a payday (fix list 4.5). Proposed, not
            // confirmed: $250,000, where the top earners' backlash starts.
            if money > 250_000.0 && p.nil_income <= 250_000.0 {
                p.cal.payday = true;
            }
            // The year's deals are paid: next year's come in the winter, and
            // a multi-year deal moves on to its next year (item 12).
            p.cal.nil_deal = p.cal.nil_deal.and_then(|d| d.after_payday(year));
            p.cal.nil_keep = None;
            // Collectives pay most of it (about 82%); brand deals, which
            // follow fame and Aura (F15), come on top.
            p.cal.nil_paid = money as f32;
            let money = money + p.brand as f64;
            p.nil_income = money;
            // The top earners on a team: payouts can bring jealousy, complacency or pressure.
            if k < 3 && money > 250_000.0 {
                let perf = p.last_performance.get().unwrap_or(team_median);
                if perf < team_median {
                    p.bg.stability = clamp(p.bg.stability - 1.0, 1.0, 20.0);
                    jealousy += 0.2;
                    let age = p.row_age();
                    p.note(format!(
                        "At {age}, paid among the most on his team, he struggled and took heavy criticism."
                    ));
                } else if p.rng.chance(0.08) {
                    p.player.personality.work_ethic = clamp(p.player.personality.work_ethic - 1.0, 1.0, 20.0);
                    let age = p.row_age();
                    p.note(format!("At {age} a big NIL payday made him a little complacent."));
                }
            }
        }
        if jealousy > 0.0
            && let Some(hc) = w.programs[j].head_coach
        {
            super::staff::nudge_standing(w, hc, -0.3 * jealousy);
        }
    }
    if two {
        let share = new_share.map(|(x, n)| if n > 0 { x / n as f64 } else { 0.0 });
        nil_bid::read_book(w, book, share);
    }
    if deals.is_some() {
        fo::college::after_payouts(w, yours, held);
    }
}

/// The share of a roster the school pays revenue share at all (item 13):
/// the College Sports Commission's 2025-26 counts, 75% of Power 4 players
/// and 29% of the rest of Division I's.
const NIL_PAID_P4: f64 = 0.75;
const NIL_PAID_OTHER: f64 = 0.29;

/// A newcomer's weight in a July paid set a staff reads ahead
/// (`PaidLine::pays`: its signees' deals and the class's places still
/// open): a three-star's read, the same at every position
/// (`share_weight`).
fn arrival_weight() -> f64 {
    super::nil_bid::star_bid(3)
}

/// Next July's paid set at a school as its staff reads it while it signs a
/// class (Cain 2026-11-19, "yes": a school offers money only to recruits
/// who'll be in next July's paid set; the rest sign for the scholarship).
/// The set is `NIL_PAID_P4` or `NIL_PAID_OTHER` of the roster it expects
/// next July (the men it expects back, by `gone`, its signees and the
/// places its class plan still has), filled on merit: by each man's
/// standing and how good he is (`share_standing`, as `roster_split` orders
/// them), a deal holder like anyone else, never a walk-on. Before
/// (2026-11-25) a deal that stood as written came first, as July's split
/// then read it. Its signees who hold a deal are still counted ahead of a
/// new recruit (`deals`): each was inside the set when he signed. Before
/// July 2025's two pots every recruit a school wants can be offered money
/// (`open`).
pub(crate) struct PaidLine {
    /// Places in the set.
    places: f64,
    /// Each man expected in July's order: (his standing; overall; the
    /// chance he is there; his revenue-share weight), best first.
    keys: Vec<(f64, f64, f64, f64)>,
    /// The school's revenue share next July (`ncaa::school_pot`).
    pot: f64,
    /// Deal holders on top of `keys` (your desk's read of the signees).
    deals: f64,
    gate: bool,
    /// The school's money level (`nil_bid::level`).
    level: usize,
    /// The season the set is read for (the July it pays).
    season: i32,
    /// Its first quarterback among `keys` (`first_quarterback`): his
    /// place there, his standing and his weight were he not the first.
    first: Option<(usize, f64, f64)>,
}

impl PaidLine {
    #[allow(clippy::too_many_arguments)]
    fn read(
        prog: &Program,
        people: &[Person],
        signed: &[usize],
        sign_year: i32,
        bars: Option<(f64, f64)>,
        read: RosterRead,
        plan: &ClassPlan,
        deals: usize,
        sent: &Sent,
        share: &super::nil_bid::ShareBars,
    ) -> PaidLine {
        let gate = super::ncaa::two_pots(Date::ymd(sign_year, 7, 1));
        let level = super::nil_bid::level(prog);
        // Each man as the split will read him for the season he signs
        // for: (his place in July's order, his standing; overall; the
        // chance he is there; his standing; his spot).
        let man = |p: &Person, back: f64| {
            let at = share_standing(p, level, sign_year, share);
            (at, p.player.overall(), back, at, p.player.position)
        };
        let mut men = Vec::new();
        let mut july = 0.0;
        for &i in &prog.roster {
            let p = &people[i];
            if p.stage != Stage::College || p.cal.portal.is_some() || signed_ahead(p).is_some() || sent.cut(p) {
                continue;
            }
            let back = 1.0 - gone(p, prog, sign_year, bars, read, sent).0;
            july += back;
            if !p.walk_on && back > 0.0 {
                men.push(man(p, back));
            }
        }
        for &i in signed {
            let p = &people[i];
            july += 1.0;
            if !p.cal.signed.is_some_and(|s| s.walk_on) {
                men.push(man(p, 1.0));
            }
        }
        july += (plan.slots + plan.walk_on_room) as f64;
        men.sort_by(|a, b| b.0.same_cmp(&a.0).then(b.1.same_cmp(&a.1)));
        let qb = first_quarterback(men.iter().map(|m| (m.4, m.3, m.1)));
        let keys = men
            .iter()
            .enumerate()
            .map(|(k, m)| (m.0, m.1, m.2, share_weight(m.4, m.3, level, qb == Some(k))))
            .collect();
        let first = qb.map(|k| (k, men[k].3, share_weight(Position::QB, men[k].3, level, false)));
        let frac = if level == 0 { NIL_PAID_P4 } else { NIL_PAID_OTHER };
        let pot = super::ncaa::school_pot(prog, Date::ymd(sign_year, 7, 1));
        PaidLine {
            places: (frac * july).round(),
            keys,
            deals: deals as f64,
            gate,
            pot,
            level,
            season: sign_year,
            first,
        }
    }

    /// Whether the set takes a man of the school's own roster, at his
    /// standing for the season it pays (`share_standing`); never a walk-on.
    /// The gate on December's keep-him offers (`nil_bid::keep_offers`).
    pub(crate) fn takes(&self, p: &Person, share: &super::nil_bid::ShareBars) -> bool {
        let at = share_standing(p, self.level, self.season, share);
        !p.walk_on && self.pays(at, p.player.overall(), p.player.position).is_some()
    }

    /// A recruit's standing in this school's July split: his stars as its
    /// level reads them (`share_standing` for a man with no play to read).
    fn standing(&self, p: &Person, share: &super::nil_bid::ShareBars) -> f64 {
        share.stars(self.level, recruiting_stars(p))
    }

    /// What the school will pay a recruit in July's order at `standing`
    /// and `overall` at `pos`: None when he is outside the set (as many
    /// men ahead of him as it has places, or no place), else what the
    /// split would pay him, the floor of what it offers him (Cain
    /// 2026-11-19): the school's July revenue share × his weight over the
    /// set's (the men in it with him, as `roster_split` spreads it; the
    /// signees' deals and the class's places still open at a newcomer's
    /// weight, `arrival_weight`). Before the split by value his place was
    /// the role his staff saw him in from the depth at his spot, so on
    /// seed 1 the class of 2027's three-stars with a clear road signed at
    /// a starter's share ($124K at the median, against $177K for a
    /// four-star).
    fn pays(&self, standing: f64, overall: f64, pos: Position) -> Option<f64> {
        if !self.gate {
            return Some(0.0);
        }
        let ahead: f64 =
            self.keys.iter().take_while(|k| k.0 > standing || (k.0 == standing && k.1 > overall)).map(|k| k.2).sum();
        if self.deals + ahead + 1.0 > self.places {
            return None;
        }
        // A quarterback over every quarterback it has is its first, and
        // the man who was is paid as any other.
        let first = pos == Position::QB && self.first.is_none_or(|q| standing > q.1);
        let mine = share_weight(pos, standing, self.level, first);
        // The others in the set: the best `places - 1` men by July's order,
        // and the places left after the men it expects back go to the rest
        // of the class, each at a newcomer's weight.
        let mut left = self.places - 1.0 - self.deals;
        let mut others = self.deals * arrival_weight();
        for (at, k) in self.keys.iter().enumerate() {
            if left <= 0.0 {
                break;
            }
            let n = k.2.min(left);
            let weight = match self.first {
                Some(q) if first && q.0 == at => q.2,
                _ => k.3,
            };
            others += n * weight;
            left -= n;
        }
        others += left.max(0.0) * arrival_weight();
        Some(self.pot * mine / (mine + others).max(1e-9))
    }
}

/// Every program's July paid set for the coming money year as its staff
/// reads it today (`PaidLine`; its roster and plan as `class_outlook` reads
/// them, its signees' deals as the last signing stage left them): who a
/// school pays at all, for December's keep-him offers.
pub(crate) fn paid_lines(w: &World) -> Vec<PaidLine> {
    let sign_year = next_class(w);
    let read = RosterRead::today(w, sign_year);
    let sent = Sent::read(w, sign_year, read, None);
    let share = super::nil_bid::share_bars(w);
    w.programs
        .par_iter()
        .enumerate()
        .map(|(j, prog)| {
            let plan =
                class_plan(prog, &w.people, &[], sign_year, w.options.seed as u64, w.draft_bars, read, &sent, None);
            let deals = w.nil_book.signed_paid.get(j).copied().unwrap_or(0) as usize;
            PaidLine::read(prog, &w.people, &[], sign_year, w.draft_bars, read, &plan, deals, &sent, &share)
        })
        .collect()
}

/// What program `j`'s July split would pay recruit `i` (`PaidLine::pays`),
/// read today: its roster and plan as `class_outlook` reads them, and its
/// signees' deals as the last signing stage left them
/// (`NilBook::signed_paid`). The line is read once while the world stands
/// still (`PaidScope`).
fn pays_recruit(w: &World, j: usize, i: usize) -> Option<f64> {
    let paid = PaidScope::open(w);
    if !super::ncaa::two_pots(Date::ymd(paid.reads.sign_year, 7, 1)) {
        return Some(0.0);
    }
    let line = paid.line(j);
    let share = paid.share();
    let p = &w.people[i];
    let pays = line.pays(line.standing(p, share), p.player.overall(), p.player.position);
    if w.paid_memo.check {
        let fresh = pays_fresh(w, j, i);
        assert_eq!(pays.map(f64::same_bits), fresh.map(f64::same_bits), "kept paid line, {j} {i} {:?}", w.today);
        w.paid_memo.checked[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    pays
}

/// [`pays_recruit`] read fresh, every part again: what a kept read must
/// equal (`PaidMemo::check`).
fn pays_fresh(w: &World, j: usize, i: usize) -> Option<f64> {
    let sign_year = next_class(w);
    if !super::ncaa::two_pots(Date::ymd(sign_year, 7, 1)) {
        return Some(0.0);
    }
    let prog = &w.programs[j];
    let read = RosterRead::today(w, sign_year);
    let sent = Sent::read(w, sign_year, read, Some(j));
    let plan = class_plan(prog, &w.people, &[], sign_year, w.options.seed as u64, w.draft_bars, read, &sent, None);
    let deals = w.nil_book.signed_paid.get(j).copied().unwrap_or(0) as usize;
    let share = super::nil_bid::share_bars(w);
    let line = PaidLine::read(prog, &w.people, &[], sign_year, w.draft_bars, read, &plan, deals, &sent, &share);
    let p = &w.people[i];
    line.pays(line.standing(p, &share), p.player.overall(), p.player.position)
}

/// Every program's July paid set and its bids, kept while the world can't
/// change (speed lane SP5, 2026-12-02). A recruit's money list
/// (`money_field`) weighs each school on it, and each school's offer
/// (`usual_nil_parts`) prices the best of the rival offers, so every
/// school's class plan and paid line was read again for each school on his
/// list and each rival offer weighed: in the seed 321 world's January to
/// September, `class_plan`, `leaving`, `share_standing` and
/// `ahead_of_recruit` were 26% of all the time.
///
/// A read is kept only while a [`PaidScope`] is open. Every scope holds the
/// world borrowed, so nothing can change it while any scope is open, and
/// the last scope to close drops the reads: a kept read is always the one a
/// fresh read would give. The recruiting race's passes open one over the
/// whole pass; `pays_recruit`, `usual_nil_parts` and `money_field` open
/// their own (or join the one open). Not saved.
#[derive(Default)]
pub(crate) struct PaidMemo {
    /// How many scopes are open, and their reads.
    open: std::sync::Mutex<(usize, Option<std::sync::Arc<PaidReads>>)>,
    /// Tests: every kept read is checked against a fresh one, bit for bit.
    pub(crate) check: bool,
    /// Tests: the kept reads checked so far (lines, bids, then rooms).
    pub(crate) checked: [std::sync::atomic::AtomicUsize; 3],
    /// Tests: how often a scope opened with none open, so everything in it
    /// was read again.
    #[cfg(test)]
    pub(crate) opened: std::sync::atomic::AtomicUsize,
    /// Tests: how often this world's staffs' habits were read
    /// (`transfer_habit::Habits::read`, a walk over every college roster).
    #[cfg(test)]
    pub(crate) habit_reads: std::sync::atomic::AtomicUsize,
}

/// The reads a [`PaidScope`] keeps: today's class and roster read, and each
/// program's line and bids as they are first asked for.
struct PaidReads {
    sign_year: i32,
    read: RosterRead,
    /// The share bars, when the book holds none yet (`nil_bid::share_bars`).
    bars: std::sync::OnceLock<super::nil_bid::ShareBars>,
    kept: Box<[Kept]>,
    /// Each program's men as the public reads them, by position, the first
    /// time a room there is asked for (`spot_room::men_in`).
    men: Box<[std::sync::OnceLock<super::spot_room::Men>]>,
    /// Each class's kids by their place among the kids of their stars, from
    /// the class before `sign_year` on, the first time a kid of it is read
    /// ([`kept_places`]).
    places: [std::sync::OnceLock<super::spot_room::Places>; KEPT_CLASSES],
}

/// One program's line, and its bids by recruit (`recruit_bid`), each
/// worked out the first time it is asked for.
#[derive(Default)]
struct Kept {
    line: std::sync::OnceLock<PaidLine>,
    bids: std::sync::Mutex<std::collections::HashMap<usize, (f64, f64)>>,
}

/// An open read of the paid lines (`PaidMemo`): it holds the world
/// borrowed, so the world stands still while it is open.
pub(crate) struct PaidScope<'a> {
    w: &'a World,
    reads: std::sync::Arc<PaidReads>,
}

impl<'a> PaidScope<'a> {
    /// Opens a read, or joins the one open.
    pub(crate) fn open(w: &'a World) -> PaidScope<'a> {
        let mut g = w.paid_memo.open.lock().unwrap_or_else(|e| e.into_inner());
        let reads = match &g.1 {
            Some(r) => r.clone(),
            None => {
                #[cfg(test)]
                w.paid_memo.opened.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let sign_year = next_class(w);
                let r = std::sync::Arc::new(PaidReads {
                    sign_year,
                    read: RosterRead::today(w, sign_year),
                    bars: std::sync::OnceLock::new(),
                    kept: (0..w.programs.len()).map(|_| Kept::default()).collect(),
                    men: (0..w.programs.len()).map(|_| std::sync::OnceLock::new()).collect(),
                    places: Default::default(),
                });
                g.1 = Some(r.clone());
                r
            }
        };
        g.0 += 1;
        PaidScope { w, reads }
    }

    /// Tests: whether two scopes share one read.
    #[cfg(test)]
    pub(crate) fn same(&self, other: &PaidScope) -> bool {
        std::sync::Arc::ptr_eq(&self.reads, &other.reads)
    }

    /// The share bars in force (`nil_bid::share_bars`).
    fn share(&self) -> &super::nil_bid::ShareBars {
        if self.w.nil_book.bars.is_empty() {
            self.reads.bars.get_or_init(|| super::nil_bid::ShareBars::read(self.w))
        } else {
            &self.w.nil_book.bars
        }
    }

    /// Program `j`'s line, read the first time it is asked for (the read
    /// `paid_lines` makes for every program).
    fn line(&self, j: usize) -> &PaidLine {
        self.reads.kept[j].line.get_or_init(|| {
            let (w, r) = (self.w, &*self.reads);
            let prog = &w.programs[j];
            let sent = Sent::read(w, r.sign_year, r.read, Some(j));
            let plan =
                class_plan(prog, &w.people, &[], r.sign_year, w.options.seed as u64, w.draft_bars, r.read, &sent, None);
            let deals = w.nil_book.signed_paid.get(j).copied().unwrap_or(0) as usize;
            PaidLine::read(prog, &w.people, &[], r.sign_year, w.draft_bars, r.read, &plan, deals, &sent, self.share())
        })
    }

    /// Program `j`'s bid for recruit `i` (`recruit_bid`), worked out once.
    fn bid(&self, j: usize, i: usize, work: impl FnOnce() -> (f64, f64)) -> (f64, f64) {
        let kept = &self.reads.kept[j];
        if let Some(&b) = kept.bids.lock().unwrap_or_else(|e| e.into_inner()).get(&i) {
            if self.w.paid_memo.check {
                let fresh = work();
                assert_eq!(
                    (b.0.same_bits(), b.1.same_bits()),
                    (fresh.0.same_bits(), fresh.1.same_bits()),
                    "kept bid, {j} {i}"
                );
                self.w.paid_memo.checked[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            return b;
        }
        let b = work();
        kept.bids.lock().unwrap_or_else(|e| e.into_inner()).insert(i, b);
        b
    }
}

impl PaidMemo {
    /// Tests: whether a read is open.
    #[cfg(test)]
    pub(crate) fn is_open(&self) -> bool {
        self.open.lock().unwrap_or_else(|e| e.into_inner()).1.is_some()
    }
}

/// The classes a [`PaidScope`] keeps the places of: every one in high school
/// and the one before.
const KEPT_CLASSES: usize = 6;

/// Every kid of a class by his place among the kids of his stars
/// (`spot_room::places_among`), read once while a [`PaidScope`] is open: a
/// recruit is read against the room of every school on his list, and each
/// read walked the class's list again. None with no scope open.
pub(crate) fn kept_places<T>(w: &World, class_of: i32, f: impl FnOnce(&super::spot_room::Places) -> T) -> Option<T> {
    let reads = w.paid_memo.open.lock().unwrap_or_else(|e| e.into_inner()).1.clone()?;
    let at = usize::try_from(class_of - reads.sign_year + 1).ok()?;
    Some(f(reads.places.get(at)?.get_or_init(|| super::spot_room::places_among(w, class_of))))
}

/// Program `j`'s men as the public reads them (`spot_room::men_in`), read
/// once while a [`PaidScope`] is open, so a recruit weighing many schools
/// and the race's daily checks read each room's men once: the world stands
/// still while one is open, so they are the reads `men_in` would give.
/// None with no scope open.
pub(crate) fn kept_men<T>(w: &World, j: usize, f: impl FnOnce(&[Vec<(f64, u8, usize)>]) -> T) -> Option<T> {
    let reads = w.paid_memo.open.lock().unwrap_or_else(|e| e.into_inner()).1.clone()?;
    let men = reads.men.get(j)?.get_or_init(|| super::spot_room::men_in(w, j, None));
    Some(f(men))
}

impl Drop for PaidScope<'_> {
    fn drop(&mut self) {
        let mut g = self.w.paid_memo.open.lock().unwrap_or_else(|e| e.into_inner());
        g.0 -= 1;
        if g.0 == 0 {
            g.1 = None;
        }
    }
}

// --- Reads for your desk (lane 10) ---------------------------------------------------------

/// The collective's usual NIL offer to a recruit from program `j`: the
/// money the AI's signing day starts from (`offer_for` at the middle of a
/// board, without a rising program's reach or a booster's cash).
pub(crate) fn usual_nil_offer(w: &World, j: usize, i: usize) -> f64 {
    let (school, collective) = usual_nil_parts(w, j, i);
    (school + collective) * rich(j)
}

/// The collective's usual NIL offer to a recruit from program `j` in its two
/// pots (B18): (the school's revenue share, the collective's deal as NIL Go
/// clears it). Before July 2025 it is all the collective's.
pub(crate) fn usual_nil_parts(w: &World, j: usize, i: usize) -> (f64, f64) {
    nil_parts(w, j, i, super::deadlines::raised(w, w.people[i].player.id, j))
}

/// What program `j`'s best number adds for a recruit over the price it is
/// offering him, in appeal points: what a date on it is worth to him
/// (exploding offers).
pub(crate) fn raise_worth(w: &World, j: usize, i: usize) -> f64 {
    let _paid = PaidScope::open(w);
    let with = |best: bool| {
        let (school, collective) = nil_parts(w, j, i, best);
        appeal(w, i, j, Some((school + collective) * rich(j)))
    };
    (with(true) - with(false)).max(0.0)
}

/// [`usual_nil_parts`], at the price that wins him or at the school's
/// `best` number.
fn nil_parts(w: &World, j: usize, i: usize, best: bool) -> (f64, f64) {
    let prog = &w.programs[j];
    let p = &w.people[i];
    if prog.collective.budget <= 0.0 {
        return (0.0, 0.0);
    }
    // What wins him (the new NIL scheme, item 5): this school's top bid
    // priced against the best of the other schools that offered him.
    // Never under what his place in its July paid set pays (Cain
    // 2026-11-19). Each rival's line is read once (`PaidScope`).
    let _paid = PaidScope::open(w);
    let (top, floor) = recruit_bid(w, j, i);
    let rival = p.cal.offers.iter().filter(|&&k| k != j).map(|&k| recruit_top(w, k, i)).fold(0.0, f64::max);
    // Its head coach and the assistant who works him bargain over it
    // (`dealing`, delegation step 4); the usual number of your own program
    // is the market's.
    let (factor, heard) = if fo::program(w) == Some(j) {
        (1.0, 1.0)
    } else {
        (super::dealing::factor(w, j, i), super::dealing::rival(w, j, i))
    };
    let money = if best {
        top
    } else {
        let g = super::nil_bid::talked(top, rival * heard, factor);
        fo::asking::pushed(w, p.player.id, j, g, top)
    }
    .max(floor);
    pots(prog, &w.changes, w.today, money, go_top_recruit(w, j, p), nil_go_free(w) == Some(j))
}

/// Program `j`'s top bid for recruit `i` (the new NIL scheme, items 6 and
/// 8): its whole NIL budget × his spot's share × his stars × the chance he
/// plays in his first two years there, read from its roster today (the
/// signing stage reads the same from its live room).
/// Nothing when its July paid set would not take him (`PaidLine`, Cain
/// 2026-11-19), and never under what his place there pays.
pub(crate) fn recruit_top(w: &World, j: usize, i: usize) -> f64 {
    recruit_bid(w, j, i).0
}

/// [`recruit_top`] and the floor under any offer: (top, floor), worked
/// out once while the world stands still (`PaidScope`).
fn recruit_bid(w: &World, j: usize, i: usize) -> (f64, f64) {
    if w.programs[j].collective.budget <= 0.0 {
        return (0.0, 0.0);
    }
    PaidScope::open(w).bid(j, i, || recruit_bid_now(w, j, i))
}

/// [`recruit_bid`] worked out.
fn recruit_bid_now(w: &World, j: usize, i: usize) -> (f64, f64) {
    let prog = &w.programs[j];
    let p = &w.people[i];
    let pos = p.player.position;
    let ahead = ahead_of_recruit(w, j, i);
    let Some(floor) = pays_recruit(w, j, i) else {
        return (0.0, 0.0);
    };
    let chance = super::nil_bid::play_chance(ahead, prog.installed.places(pos).starters);
    let talent = super::nil_bid::star_at(w, super::nil_bid::level(prog), recruiting_stars(p));
    let top = super::nil_bid::top_bid(super::sports_act::newcomer_budget(w, j), pos, talent * chance)
        * super::legacy::college::split_q(w, j, 2)
        * super::recruit_risk::bid_share(w, j, p);
    (top.max(floor), floor)
}

/// The men on program `j` at recruit `i`'s spot within two years of him
/// who'd still be ahead of him when he arrives (`recruit_top`'s count).
pub(crate) fn ahead_of_recruit(w: &World, j: usize, i: usize) -> usize {
    let p = &w.people[i];
    let pos = p.player.position;
    let me = p.player.overall() + 6.0;
    w.programs[j]
        .roster
        .iter()
        .filter(|&&x| {
            let q = &w.people[x];
            x != i && q.player.position == pos && q.college_seasons <= 2 && q.player.overall() + 2.0 > me
        })
        .count()
}

/// The NIL money a recruit weighs from program `j` today: from your own
/// program what you promise (with the board yours, nothing but the
/// scholarship until you name a number; `money_from`), from any other its
/// usual offer.
pub(crate) fn offer_money(w: &World, j: usize, i: usize) -> f64 {
    fo::college::money_from(w, j, i).unwrap_or_else(|| usual_nil_offer(w, j, i))
}

/// The day his class's first commitment wave signs (its junior spring,
/// the first of the summer waves): offers before it are early ones.
pub(crate) fn first_wave(class_of: i32) -> Date {
    let (m, d) = super::clock::COMMIT_WAVES[0];
    Date::ymd(class_of - 1, m, d)
}

/// What a school means to a recruit today (lane 10): the same appeal his
/// signing day weighs (his decider's wants, the school, its money, his own
/// feel for it), with what each staff has done for him so far: the visits
/// he took, a commitment's hold. `nil` is the money on the table (None: the
/// money the school offers him today, `offer_money`). It leaves out the
/// position room and the relationship a staff builds over the year, which
/// signing day adds. Money that tops every other offer on his list counts
/// once more ([`top_money`], F3).
pub(crate) fn appeal(w: &World, i: usize, j: usize, nil: Option<f64>) -> f64 {
    let _paid = PaidScope::open(w);
    let nil = nil.unwrap_or_else(|| offer_money(w, j, i));
    appeal_in(w, i, j, nil, &money_field(w, i, None), View::Both)
}

/// What an official visit adds to a school's appeal: the weekend on campus.
pub(crate) const OFFICIAL_PULL: f64 = 0.02;
/// A visit's pull a contact (`appeal_in`); Capital lane C5 reads it.
pub(crate) const GAME_DAY_PULL: f64 = 0.004;
/// The facilities grade's own term in a recruit's name part (`six_parts`).
pub(crate) const FACILITIES_GRADE: f64 = 0.1;

/// What school `j`'s official visit adds to recruit `i`'s appeal: the
/// weekend on campus, hosted by its athletic director's raises for travel
/// and visits (people topic 12), its locker room (Capital lane C2, CP17),
/// the tour you chose for him (lane C4, CP20; none chosen adds none) and
/// dinner at your house, your partner with his family (coach life CL6,
/// answer 4). The commit read prices a visit he hasn't taken with it
/// (recruit negotiation, item 5).
pub(crate) fn official_lift(w: &World, i: usize, j: usize) -> f64 {
    let prog = &w.programs[j];
    let id = w.people[i].player.id;
    OFFICIAL_PULL
        * (1.0
            + super::folk::staffing::recruit_bonus(w, j)
            + super::capital::rooms::visit_lift(prog)
            + super::capital::tour::lift(w, id, j)
            + super::folk::program_family::dinner_share(w, id, j))
}

/// The seed his feel for a school is keyed by, his whole recruitment long.
pub(crate) fn feel_seed(w: &World, p: &Person) -> u64 {
    w.options.seed as u64 ^ (p.class_of as u64) << 20
}

/// [`appeal`] with the money on his list read already ([`money_field`]), in
/// the eyes given: the decision's, his own or his family's.
fn appeal_in(w: &World, i: usize, j: usize, nil: f64, field: &TopTwo, v: View) -> f64 {
    let p = &w.people[i];
    let prog = &w.programs[j];
    let wants = super::family_say::wants(p, v);
    // What the money is to him from the men who offer it (`dealing::said`).
    let nil = nil * super::dealing::said(w, j, i);
    let mut u = utility(
        &w.system_norms,
        &w.high_schools,
        p,
        &wants,
        prog,
        w.year,
        nil,
        0.6,
        super::spot_room::open(w, i, j),
        home_weight(&w.programs, p, w.year),
    );
    u += Side::of(w, p).feel(feel_seed(w, p), j, prog.head_coach, FEEL_SD, v);
    let contact = p.cal.visits.iter().filter(|v| v.0 == j).count().min(5) as f64;
    let official = p.cal.visits.iter().any(|v| v.0 == j && v.2 == super::Visit::Official);
    // The official visit's weekend; your athletic director's raises for
    // travel and visits host it better (people topic 12).
    // The locker room makes the official visit count for more, the
    // recruiting lounge the game days (Capital lane C2, CP17). The raise
    // and the room each add their own share of the weekend, and so does
    // the tour you chose for him (lane C4, CP20; none chosen adds none).
    let unofficial = p.cal.visits.iter().filter(|v| v.0 == j && v.2 == super::Visit::Unofficial).count().min(5) as f64;
    u += GAME_DAY_PULL * (contact + unofficial.min(contact) * super::capital::rooms::game_day_lift(prog))
        + if official { official_lift(w, i, j) } else { 0.0 };
    // What the head coach said in the living room (lane 14, D7).
    u += super::folk::dialogue::home_talk(p, j);
    if let Some(k) = p.cal.early_offers.iter().position(|o| o.0 == j) {
        u += if k == 0 { 0.02 } else { 0.01 };
    }
    // The word he gave holds him, and the decision; what his family would
    // rather have doesn't change with it.
    if v != View::Theirs && p.cal.commit.is_some_and(|c| c.0 == j) {
        u += held_word(w, p, j);
    }
    // A fence you promised around your state (talk facts lane L8).
    u += super::folk::press::fence_pull(w, p, j);
    if p.cal.signed.is_some_and(|s| s.program == j) {
        u += 10.0;
    }
    u + super::legacy::guys::recruit_lean(w, p.player.id, p.hs, j)
        + super::legacy::college::u_lean(w, j, p.player.position, p.stars)
        // Your son leans to your program (coach life CL6).
        + super::folk::program_family::son_lean(w, p.player.id, j)
        // The Headhunter's First Call and Not Signed Yet.
        + super::ten::headhunter::lean(w, p, j, if v == View::Theirs { 0.0 } else { commitment_hold(w, i) })
        + top_money(recruit_top_weight_by(p, &wants, w.year), nil, field.other(j))
}

/// What a school means to a recruit, reason by reason (board 8): six of
/// [`utility_fit`]'s terms as he weighs them, each in appeal points with the
/// school's score on it (0 to 1): close to home, playing time, NIL money,
/// coaching and development, winning and the name, academics. The seventh
/// is the rest of [`appeal`]: his ties and feel (visits, an early offer, a
/// commitment, the team he grew up with, a brother there, his school's
/// pipeline, the program's stories, his pull to stay home, his own feel).
/// NIL money carries what a clear top offer counts once more
/// ([`top_money`]). The seven add up to `appeal` exactly.
pub(crate) fn reason_parts(w: &World, i: usize, j: usize, nil: Option<f64>) -> [(f64, f64); 7] {
    let nil = nil.unwrap_or_else(|| offer_money(w, j, i));
    reasons_in(w, i, j, nil, View::Both)
}

fn reasons_in(w: &World, i: usize, j: usize, nil: f64, v: View) -> [(f64, f64); 7] {
    let _paid = PaidScope::open(w);
    let p = &w.people[i];
    let wants = super::family_say::wants(p, v);
    let field = money_field(w, i, None);
    let room = super::spot_room::open(w, i, j);
    let felt = nil * super::dealing::said(w, j, i);
    let mut six = six_parts(w, p, &w.programs[j], &wants, felt, room, home_weight(&w.programs, p, w.year));
    // The money that tops his list counts once more (F3), under money.
    six[2].0 += top_money(recruit_top_weight_by(p, &wants, w.year), felt, field.other(j));
    let rest = appeal_in(w, i, j, nil, &field, v) - six.iter().map(|x| x.0).sum::<f64>();
    [six[0], six[1], six[2], six[3], six[4], six[5], (rest, clamp(0.5 + rest / 0.4, 0.0, 1.0))]
}

/// [`reason_parts`]' seven, in appeal points, in the eyes given.
pub(crate) fn parts_by(w: &World, i: usize, j: usize, v: View) -> [f64; 7] {
    reasons_in(w, i, j, offer_money(w, j, i), v).map(|x| x.0)
}

/// Six of [`utility_fit`]'s terms for one program, as `wants` weigh them
/// (close to home, playing time, money, development, winning and the name,
/// academics), each (appeal points, the program's score 0 to 1). `room` is
/// the room at his spot there as he weighs it (`spot_room::open`), `home`
/// how much home still pulls him (1 for a transfer).
fn six_parts(
    w: &World,
    p: &Person,
    prog: &Program,
    wants: &super::background::Wants,
    nil: f64,
    room: f64,
    home: Home,
) -> [(f64, f64); 6] {
    let g = |c: GradeCat| prog.grades[c as usize] / 100.0;
    let close = closeness(home_miles(&w.high_schools, p, prog));
    let news = p.bg.news;
    let close_w = wants.close_to_home + news.home_pull();
    let prestige = (g(GradeCat::TitleChances)
        + g(GradeCat::StadiumAtmosphere)
        + g(GradeCat::Tradition)
        + stage_weight(p) * g(GradeCat::BrandExposure))
        / 4.0;
    let money = money_feel(p, w.year, nil);
    let (money_w, path_w) = money_weights(p, wants, news);
    // `appeal` and the portal read him at 0.6 of the way down a board.
    let playing = room * (0.6 + 0.4 * 0.6);
    let academics = g(GradeCat::Academics) * (0.5 + 0.5 * clamp((p.bg.gpa - 2.5) / 1.5, 0.0, 1.0));
    let development = super::dev_gap::development(p, prog);
    // The service years after an academy, under development: the road
    // after college ([`service_cost`]).
    let service = if super::ncaa::aid(prog, w.year + 1) == super::ncaa::Aid::Academy {
        service_cost(p, wants, path_w, w.year + 1)
    } else {
        0.0
    };
    let brand = brand_of(prog);
    let lv = recruit_level(prog, w.year);
    let mut name = 1.6 * lv * (0.5 + wants.prestige + wants.development)
        + (0.25 + wants.prestige) * name_read(prog, lv)
        + FACILITIES_GRADE * g(GradeCat::Facilities)
        + super::capital::rooms::campus_life_want(p) * (g(GradeCat::CampusLife) - 0.77)
        + wants.prestige * prestige;
    if p.stars == 5 {
        name += FIVE_STAR_PULL * brand.same_powi(3) * lv;
    }
    [
        (home.miles * close_w * close, close),
        ((wants.playing_time + path_w) * playing, playing),
        (money_w * money * 1.5, money.min(1.0)),
        ((wants.development + path_w) * development - service, development.clamp(0.0, 1.0)),
        (name, (prestige + brand) / 2.0),
        (wants.academics * academics, g(GradeCat::Academics)),
    ]
}

/// Program `j`'s roster for the portal's season as a transfer's decision
/// counts it (the players who return, the recruits signed for it and the
/// ones committed to it, with the yeses it holds) and its limit: a full one keeps its offer out of
/// every entrant's race (`suitors`). None outside a portal market.
pub(crate) fn portal_roster(w: &World, j: usize) -> Option<(usize, usize)> {
    let mk = w.portal_market.as_ref()?;
    let counted = counted_rosters(w, mk.season);
    let held = match fo::program(w) {
        Some(p) if p == j => {
            w.front_office.college.portal.iter().filter(|t| !t.settled && t.committed.is_some()).count()
        }
        _ => 0,
    };
    Some((counted[j] + held, super::ncaa::roster_limits(&w.programs[j], mk.season).0))
}

/// The season the open portal market's men play for next.
pub(crate) fn portal_season(w: &World) -> Option<i32> {
    w.portal_market.as_ref().map(|m| m.season)
}

/// What one program means to a transfer, reason by reason, as his decision
/// weighs it today ([`portal_ranked`]): close to home, the job (the program's
/// playing time grade and the room at his spot there), money (with what a
/// transfer weighs it by over the recruit he was and the clear top offer's
/// lift), development, winning and the name, academics, and the rest (the
/// staffs' calls and promises, his visits and how each campus felt, ties
/// and small pulls). The seven add up to `total` exactly.
#[derive(Clone, Debug)]
pub struct PortalReasons {
    pub program: usize,
    pub total: f64,
    pub nil: f64,
    pub role: PlayingTime,
    pub parts: [(f64, f64); 7],
    /// The day he took his finalist's visit there, if he has.
    pub hosted: Option<Date>,
}

/// Every program in a transfer's race today, best first, with its
/// [`PortalReasons`]. Empty when he isn't shopping.
pub(crate) fn portal_reasons(w: &World, i: usize) -> Vec<PortalReasons> {
    let Some(mk) = w.portal_market.as_ref() else { return Vec::new() };
    let (ranked, hosts) = portal_ranked_hosts(w, i, None, false);
    if ranked.is_empty() {
        return Vec::new();
    }
    let p = &w.people[i];
    let money = TransferMoney::of(w, mk, i);
    let mut field = TopTwo::new();
    for r in &ranked {
        field.add(r.0, r.2);
    }
    let top_w = money.top_weight();
    ranked
        .iter()
        .map(|&(j, total, nil, role, _, fit, _)| {
            let room = super::spot_room::open(w, i, j);
            let mut six = six_parts(w, p, &w.programs[j], &p.family.own_wants, nil, room, TRANSFER_HOME);
            six[1].0 += fit;
            six[2].0 += money.extra(nil) + top_money(top_w, nil, field.other(j));
            let rest = total - six.iter().map(|x| x.0).sum::<f64>();
            let job = match role {
                PlayingTime::Starter => 1.0,
                PlayingTime::Rotation => 0.6,
                _ => 0.25,
            };
            PortalReasons {
                program: j,
                total,
                nil,
                role,
                parts: [
                    six[0],
                    (six[1].0, job),
                    six[2],
                    six[3],
                    six[4],
                    six[5],
                    (rest, clamp(0.5 + rest / 0.4, 0.0, 1.0)),
                ],
                hosted: hosts.iter().find(|h| h.0 == j).map(|h| h.1),
            }
        })
        .collect()
}

/// How much each of the six reasons counts with whoever decides for him,
/// as [`reason_parts`] weighs them (close to home, playing time, money,
/// development, winning and the name, academics).
pub(crate) fn reason_weights(w: &World, i: usize) -> [f64; 6] {
    let p = &w.people[i];
    let wants = p.family.decider_wants;
    let news = p.bg.news;
    let (money_w, path_w) = money_weights(p, &wants, news);
    [
        home_weight(&w.programs, p, w.year).miles * (wants.close_to_home + news.home_pull()),
        wants.playing_time + path_w,
        money_w,
        wants.development + path_w,
        wants.prestige,
        wants.academics,
    ]
}

/// Money's weight for him (his family's need, against his drive) and the
/// path to the pros the ambitious kid weighs instead, as `utility_fit`.
fn money_weights(p: &Person, wants: &super::background::Wants, news: super::background::HomeNews) -> (f64, f64) {
    let need = clamp(0.25 + 0.75 * (1.0 - p.bg.money) + news.need(), 0.1, 1.2);
    let drive = clamp((p.family.ambition - 10.0) / 10.0, -1.0, 1.0);
    (wants.money * need * (1.0 - 0.35 * drive), 0.35 * drive.max(0.0) * wants.money)
}

// --- The clear top offer (playtest item F3, Cain 2026-11-12) --------------------------------

/// What the money that tops every other offer counts once more, per point
/// of his money weight and of ln(his money over the next offer)
/// ([`top_money`]). Real recruits rarely put money first and small gaps
/// lose to fit, but 1.5 to 2 times the next offer usually wins (Rashada
/// flipped at 1.46 times, Underwood at about 1.75 to 2; sources in
/// `docs/reference/how-it-works/recruiting.md`). Agreed 2026-11-12 at 0.6;
/// Cain 2026-12-17 ("If I see a player that's worth perhaps on paper 40K
/// and I offer him 250, I expect him to sign tonight"; "I'd rather make it
/// too easy"): sized on the seed 402 save's 15 November 2026 so a school
/// otherwise in his top ten is first on his list at least 65% of the time
/// at twice the field, 90% at five times and 97% at ten (measured 77%,
/// 98% and 100% for a power school on his list, 65%, 96% and 100% for one
/// coming in with a new offer, a Sun Belt school 24%, 67% and 86%;
/// proposed, not confirmed).
const TOP_MONEY: f64 = 3.5;

/// The clear top offer's size for a transfer (Cain 2026-12-17: "tone the
/// portal down"). He weighs money `more` times the recruit he was, and the
/// sums in the portal are big next to his lifetime money, so at the
/// recruit's 3.5 a power program at 1.5 times the best other money was
/// first for 98% of the entrants who had it in their top ten. At 0.3 it is
/// 69% at 1.5 times and 85%, 98% and 100% at 2, 5 and 10 times, near the
/// recruits' 77%, 98% and 100% (the seed 402 save's 8 January 2027 window,
/// `nil_pull portal`); his plain money term keeps it above them, since at
/// 0.6 and 1.0 it is 89% and 94% at double. Proposed, not confirmed.
const TRANSFER_TOP_MONEY: f64 = 0.3;

/// The next offer is read as at least this much: a multiple of pocket
/// money is no multiple, and a lone offer needs real money behind it to
/// stand out (proposed, not confirmed).
const TOP_MONEY_FLOOR: f64 = 10_000.0;

/// The hungrier, the steeper (Cain 2026-11-12: "a money hungry player
/// should be closer to 75%" at double the money): the lift grows with his
/// money weight over the usual recruit's (`HUNGRY_AT`) to this power. A
/// kid who weighs money less than the usual recruit still feels a clear
/// multiple as the usual recruit does (Cain 2026-12-17: "Anyone should
/// pick that").
const HUNGRY_POW: f64 = 0.5;
const HUNGRY_AT: f64 = 0.13;

// --- What a sum means to him (Cain 2026-12-17, option D) ------------------------------------

/// How much a sum weighs, in the old scale's units (where a million dollars
/// read as 1 to everyone): `MONEY_FEEL` x ln(1 + dollars over
/// everything he will have, [`lifetime_money`]). Every dollar adds and
/// nothing caps it (Cain 2026-12-17: "It should never have a limit to
/// itself"); it bends only where the sum is big next to what he has, so a
/// five-star with a first-round outlook feels his fifth million nearly as
/// his first and a poor two-star feels $250K as life-changing. Sized so a
/// three-star from a typical home feels a typical offer as he did on the
/// old curve, (dollars / $1M)^0.6 (proposed, not confirmed).
const MONEY_FEEL: f64 = 8.0;

/// What a man earns over a working life outside football, in today's
/// dollars, as he would see it at 17: about the middle of the Census and
/// Social Security estimates for a high school and a college graduate
/// ($1.6M and $2.8M, undiscounted), weighed down for distance (proposed,
/// not confirmed).
const WORK_LIFE: f64 = 1.5e6;

/// His family's money at the top of the scale (`bg.money` 1): household
/// net worth by `bg.money` cubed puts a middle family at $250K and the
/// 90th percentile at $1.46M, near the Federal Reserve's 2022 survey
/// ($193K median, $1.9M at the 90th; proposed, not confirmed).
const FAMILY_TOP: f64 = 2.0e6;

/// An NFL career's pay, in 2026 dollars, for a first-round pick and for a
/// later one: the 2026 rookie scale's mean (`rookie_scale_2026.csv`,
/// $28.2M and $6.0M) and the second deals the first-rounders who last
/// sign (proposed, not confirmed).
const FIRST_ROUND_CAREER: f64 = 45.0e6;
const LATER_CAREER: f64 = 7.0e6;

/// Everything he will have, money offers aside, as the world rates him:
/// a working life, his family's money and the NFL career his stars
/// usually bring (real draft rates by ESPN stars, classes 2013-2021,
/// `rates.json`), the career priced on the year's NFL cap. Never his
/// hidden potential: the world's read is his stars.
pub(crate) fn lifetime_money(p: &Person, year: i32) -> f64 {
    let family = FAMILY_TOP * p.bg.money.clamp(0.0, 1.0).same_powi(3);
    // (first round, any round)
    let (first, any) = match p.stars {
        5.. => (0.2098, 0.622),
        4 => (0.0341, 0.2442),
        3 => (0.0053, 0.0596),
        2 => (0.0013, 0.0214),
        _ => (0.0007, 0.0107),
    };
    use super::pro::money::price_cap;
    let career = (first * FIRST_ROUND_CAREER + (any - first) * LATER_CAREER) * price_cap(year) / price_cap(2026);
    WORK_LIFE + family + career
}

/// What `dollars` mean to him ([`MONEY_FEEL`]): every dollar adds, read
/// against everything he will have.
pub(crate) fn money_feel(p: &Person, year: i32, dollars: f64) -> f64 {
    feel_against(lifetime_money(p, year), dollars)
}

/// [`money_feel`] with his lifetime money read already.
pub(crate) fn feel_against(life: f64, dollars: f64) -> f64 {
    MONEY_FEEL * (dollars.max(0.0) / life).same_ln_1p()
}

/// Trial tooling (`debug`): the game as it was before the clear top offer
/// and the transfer's heavier money, so one build measures both on the
/// same players (`nil_pull`, `AFM_NIL_PULL=off`). The game has no switch.
#[cfg(feature = "debug")]
pub(crate) static BEFORE_F3: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn before_f3() -> bool {
    #[cfg(feature = "debug")]
    {
        BEFORE_F3.load(std::sync::atomic::Ordering::Relaxed)
    }
    #[cfg(not(feature = "debug"))]
    {
        false
    }
}

/// Trial tooling only: the programs whose money is multiplied, and by what
/// (a school that offers double, measured through signing day and the
/// portal by `nil_pull`). The game never builds it.
#[cfg(feature = "debug")]
pub(crate) static RICH: std::sync::RwLock<(Vec<usize>, f64)> = std::sync::RwLock::new((Vec::new(), 1.0));
/// Whether [`RICH`] names anyone: the only read a trial without it pays.
#[cfg(feature = "debug")]
pub(crate) static RICH_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What program `j`'s money is multiplied by in a trial (1 in the game).
fn rich(j: usize) -> f64 {
    #[cfg(feature = "debug")]
    {
        if !RICH_ON.load(std::sync::atomic::Ordering::Relaxed) {
            return 1.0;
        }
        let r = RICH.read().expect("the trial's list");
        if r.0.contains(&j) { r.1 } else { 1.0 }
    }
    #[cfg(not(feature = "debug"))]
    {
        let _ = j;
        1.0
    }
}

/// What a clear top offer is worth to him per point of ln(ratio), from his
/// own money weight ([`money_weights`]: his wants, his family's need, his
/// ambition); `more` is what a transfer weighs money by over the recruit
/// he was ([`transfer_money`]; 1 for a recruit).
pub(crate) fn top_money_weight(money_w: f64, more: f64) -> f64 {
    lift_weight(TOP_MONEY, money_w, more)
}

/// [`top_money_weight`] at `top` per point.
fn lift_weight(top: f64, money_w: f64, more: f64) -> f64 {
    let w = money_w.max(HUNGRY_AT);
    top * w * more * (w / HUNGRY_AT).same_powf(HUNGRY_POW)
}

/// The lift of money that tops every other offer: `weight`
/// ([`top_money_weight`]) × ln(his money over the best other money), the
/// ratio read in full: no limit (Cain 2026-12-17). Nothing for money that
/// tops no one.
pub(crate) fn top_money(weight: f64, mine: f64, other: f64) -> f64 {
    let other = other.max(TOP_MONEY_FLOOR);
    if mine <= other || before_f3() { 0.0 } else { weight * (mine / other).same_ln() }
}

/// The two best moneys on a player's list, each program counted once.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TopTwo {
    best: f64,
    at: usize,
    second: f64,
}

impl TopTwo {
    fn new() -> TopTwo {
        TopTwo { best: 0.0, at: usize::MAX, second: 0.0 }
    }

    fn add(&mut self, at: usize, money: f64) {
        if at == self.at {
            self.best = self.best.max(money);
        } else if money > self.best {
            (self.second, self.best, self.at) = (self.best, money, at);
        } else if money > self.second {
            self.second = money;
        }
    }

    /// The best money on the list besides program `at`'s own.
    fn other(&self, at: usize) -> f64 {
        if at == self.at { self.second } else { self.best }
    }
}

/// The money on a recruit's list today: every school with an offer out to
/// him (his offers, the early ones, his commitment, yours once you
/// offered), each at the money he would weigh from it ([`offer_money`]).
/// `with` sets one school's money, on his list or coming onto it.
pub(crate) fn money_field(w: &World, i: usize, with: Option<(usize, f64)>) -> TopTwo {
    // Each school on his list prices every other: their lines and bids are
    // read once (`PaidScope`).
    let _paid = PaidScope::open(w);
    let p = &w.people[i];
    let mine = fo::program(w).filter(|_| fo::college::offered_here(w, p.player.id));
    let mut field = TopTwo::new();
    let schools = p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0));
    for j in schools.chain(p.cal.commit.map(|c| c.0)).chain(mine).chain(with.map(|x| x.0)) {
        match with {
            Some((x, money)) if x == j => field.add(j, money * super::dealing::said(w, j, i)),
            _ => field.add(j, offer_money(w, j, i) * super::dealing::said(w, j, i)),
        }
    }
    field
}

/// What a recruit's clear top offer is worth to him ([`top_money_weight`]),
/// in the NIL era (`ncaa::nil_era`). A rogue booster's cash before it is
/// no public offer anyone can top or be topped by, and keeps the weight it
/// had (proposed, not confirmed).
fn recruit_top_weight(p: &Person, year: i32) -> f64 {
    recruit_top_weight_by(p, &p.family.decider_wants, year)
}

/// [`recruit_top_weight`] by the wants of whoever reads his offers.
fn recruit_top_weight_by(p: &Person, wants: &super::background::Wants, year: i32) -> f64 {
    if !super::ncaa::nil_era(year) {
        return 0.0;
    }
    let news = p.bg.news;
    top_money_weight(money_weights(p, wants, news).0, 1.0)
}

/// [`appeal`] for several schools at once, his list's money read once:
/// `with` sets one school's money, and every other school is weighed
/// against it too (the top offer it may no longer be).
pub(crate) fn appeals(w: &World, i: usize, schools: &[usize], with: Option<(usize, f64)>) -> Vec<f64> {
    let _paid = PaidScope::open(w);
    let field = money_field(w, i, with);
    schools
        .iter()
        .map(|&j| {
            let nil = match with {
                Some((x, money)) if x == j => money,
                _ => offer_money(w, j, i),
            };
            appeal_in(w, i, j, nil, &field, View::Both)
        })
        .collect()
}

/// [`appeals`] in the eyes given: what he alone, or his family alone, makes
/// of each school.
pub(crate) fn appeals_by(w: &World, i: usize, schools: &[usize], v: View) -> Vec<f64> {
    let _paid = PaidScope::open(w);
    let field = money_field(w, i, None);
    schools.iter().map(|&j| appeal_in(w, i, j, offer_money(w, j, i), &field, v)).collect()
}

/// How hard a recruit holds to the school he committed to, in appeal points.
pub(crate) fn commitment_hold(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    p.cal.commit.map_or(0.0, |c| held_word(w, p, c.0))
}

/// What the word he gave program `j` is worth to him today: less for a
/// while when he gave it on a date before he was ready
/// (`deadlines::held_share`), and what you did to hold him.
fn held_word(w: &World, p: &Person, j: usize) -> f64 {
    let given = super::deadlines::held_share(w, p.player.id, j);
    stickiness(p, &w.programs[j], w.year, heard(w, p, j)) * given + fought(w, p, j)
}

/// The class a program signs next: the seniors until February's signing
/// day, which can fall after the Super Bowl in the next football year.
pub(crate) fn next_class(w: &World) -> i32 {
    match &w.prev_dates {
        Some(p) if w.today <= p.signing_day => w.year,
        _ => w.year + 1,
    }
}

/// Your staff's class plan (lane 10): see `front_office::college::ClassOutlook`.
use super::front_office::college::ClassOutlook;

pub(crate) fn class_outlook(w: &World, j: usize) -> ClassOutlook {
    let signed = w
        .people_where(|r| super::scan::Row::is(r.signed, j))
        .filter(|(_, p)| signed_ahead(p).is_some_and(|s| s.program == j))
        .map(|(i, _)| i)
        .collect();
    outlook_with(w, j, signed)
}

/// `class_outlook` with the signees read from the program's kept list
/// (`World::kept_signees`), for a step that asks it of many programs.
pub(crate) fn class_outlook_kept(w: &World, j: usize) -> ClassOutlook {
    let mut signed = w.kept_signees(j);
    signed.retain(|&i| signed_ahead(&w.people[i]).is_some_and(|s| s.program == j));
    outlook_with(w, j, signed)
}

/// The class plan with the program's signees not yet on campus, in people
/// order.
fn outlook_with(w: &World, j: usize, signed: Vec<usize>) -> ClassOutlook {
    let sign_year = next_class(w);
    let read = RosterRead::today(w, sign_year);
    let prog = &w.programs[j];
    let sent = Sent::read(w, sign_year, read, Some(j));
    let plan = class_plan(prog, &w.people, &signed, sign_year, w.options.seed as u64, w.draft_bars, read, &sent, None);
    let (limit, signees) = super::ncaa::roster_limits(prog, sign_year);
    ClassOutlook {
        sign_year,
        need: plan.scholarship,
        slots: plan.slots,
        room: plan.room,
        limit,
        signees,
        whole_roster: plan.whole_roster,
        back: plan.back,
        signed_places: plan.signed_places,
        held: plan.held,
        cap_left: plan.cap_left,
        planned: prog
            .roster
            .iter()
            .map(|&i| &w.people[i])
            .filter(|p| sent.cut(p) && super::counts::returns_to_a_place(w, p, j, plan.whole_roster, sign_year))
            .count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sanity check J15: on the morning of each signing stage (the summer
    /// and fall weeks, December's early period and February's signing day)
    /// every FBS program's places in the stage are the board's, on a small
    /// world played through a year: the stage takes its class plan on the
    /// board's read of the roster.
    #[test]
    fn signing_stages_count_the_boards_places() {
        STAGE_PLACES.with(|v| *v.borrow_mut() = Some(Vec::new()));
        let w = World::new(super::super::WorldOptions {
            seed: 401,
            scale: 0.004,
            history_years: 1,
            engine_from: Some(2100),
            ..Default::default()
        });
        let rows = STAGE_PLACES.with(|v| v.borrow_mut().take()).unwrap();
        let fbs = w.programs.iter().filter(|p| p.division == Division::FBS).count();
        assert!(fbs > 100, "{fbs} FBS programs");
        let days: std::collections::BTreeSet<Date> = rows.iter().map(|r| r.0).collect();
        let on = |m: u32| days.iter().any(|d| d.month() == m);
        assert!(on(6) && on(10) && on(12) && on(2), "summer, fall, December and February stages: {days:?}");
        let mut open = 0;
        for (day, j, stage, board) in &rows {
            assert_eq!(stage, board, "{day:?}, {}: the stage's places and the board's", w.programs[*j].real_name);
            open += stage.0;
        }
        assert!(open > 0, "the classes have places");
    }

    /// Minor bug 424: your class plan reads today's date. On a January 1
    /// start the season just played is not settled until January 2, the
    /// declarers go by the January deadline and the January window is
    /// ahead: a senior who has used his seasons is leaving, a declarer is
    /// most likely gone and a backup may transfer, where the signing
    /// stages' "Final" read kept every one of them. A man you told he isn't
    /// in the plans is read as the window takes him. After the world's year
    /// rolls in February, the class after reads the season still to play.
    #[test]
    fn your_class_plan_counts_who_leaves_from_today() {
        let mut w = crate::tests::legacy::seat("scholarship");
        let mine = w.seat.and_then(|s| s.program).unwrap();
        w.add_class_aged(19);
        let year = w.year;
        let pool: Vec<usize> =
            (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(4).collect();
        let sign = year + 1;
        w.programs[mine].roster.clear();
        // (class, seasons used, season pending, role, his December plan)
        let made = [
            (sign - 4, 4, true, PlayingTime::Starter, None),
            (sign - 3, 2, true, PlayingTime::Starter, Some(true)),
            (sign - 2, 1, true, PlayingTime::Backup, None),
            (sign - 2, 1, true, PlayingTime::Starter, None),
        ];
        for (&i, &(class, used, pending, role, plan)) in pool.iter().zip(&made) {
            let q = &mut w.people[i];
            q.stage = Stage::College;
            q.college = Some(mine);
            q.class_of = class;
            q.college_seasons = used;
            q.cal.count_pending = pending;
            q.last_role = Some(role);
            q.cal.declare_plan = plan;
            q.walk_on = false;
            w.programs[mine].roster.push(i);
        }
        let [senior, declarer, backup, starter] = [pool[0], pool[1], pool[2], pool[3]];
        // January 1, before the season is settled and the window opens.
        w.today = Date::ymd(year + 1, 1, 1);
        assert_eq!(next_class(&w), sign);
        let read = RosterRead::today(&w, sign);
        let go = |w: &World, i: usize, told: bool| {
            let p = &w.people[i];
            let sent = Sent {
                told: if told { vec![p.player.id] } else { Vec::new() },
                leaves: w.leaves.clone(),
                ..Sent::default()
            };
            gone(p, &w.programs[mine], sign, w.draft_bars, read, &sent).0
        };
        assert_eq!(go(&w, senior, false), 1.0, "his fifth season, just played, is his last");
        assert!(go(&w, declarer, false) > 0.89, "he means to declare by the January deadline");
        let base = go(&w, backup, false);
        assert!(base > 0.2, "a backup may transfer in the January window: {base}");
        assert_eq!(go(&w, starter, false), 0.0);
        assert!(go(&w, starter, true) > super::super::folk::roster_call::TOLD_GO - 1e-9, "told he isn't in the plans");
        // Telling three men moves the board's places as the window will.
        let before = class_outlook(&w, mine).room;
        let extra: Vec<usize> =
            (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(3).collect();
        for &i in &extra {
            let q = &mut w.people[i];
            q.stage = Stage::College;
            q.college = Some(mine);
            q.class_of = sign - 2;
            q.college_seasons = 1;
            q.cal.count_pending = true;
            q.last_role = Some(PlayingTime::Starter);
            q.walk_on = false;
            w.programs[mine].roster.push(i);
        }
        let with = class_outlook(&w, mine).room;
        assert_eq!(before, with + 3, "three staying men take three places");
        let today = w.today;
        for &i in &extra {
            w.folk.told.insert(w.people[i].player.id, today);
        }
        let told = class_outlook(&w, mine).room;
        assert!(told >= with + 2, "three told men free their places: {with} then {told}");
        // A cut man is off the roster today: his place is open.
        w.folk.told.clear();
        let id = w.people[extra[0]].player.id;
        super::super::front_office::college::cut(&mut w, id).expect("cut");
        assert_eq!(class_outlook(&w, mine).room, with + 1, "a cut frees his place");
        // After the year rolls (the morning after the Super Bowl), the class
        // after: the season still to play counts for everyone.
        w.today = w.dates.start;
        let next = next_class(&w);
        assert_eq!(next, year + 1);
        let q = &mut w.people[senior];
        q.class_of = next - 4;
        q.college_seasons = 4;
        q.cal.count_pending = false;
        let read = RosterRead::today(&w, next);
        assert_eq!(read.played, Played::Ahead);
        assert_eq!(
            gone(&w.people[senior], &w.programs[mine], next, w.draft_bars, read, &Sent::default()).0,
            1.0,
            "his fifth season is to come"
        );
    }

    /// Division I's staffs call the best men their places can take: with
    /// more men in the portal than places the cut keeps the weak ones out,
    /// and a small college man's play counts less than an FBS man's.
    #[test]
    fn staffs_call_the_best_men_the_portal_has_for_their_places() {
        let depth = |x: f64| std::array::from_fn(|_| vec![x - 5.0, x - 2.0, x, x + 2.0, x + 5.0]);
        let mut levels: Vec<[Vec<f64>; POSITION_COUNT]> = vec![Default::default(); TRANSFER_LEVELS];
        levels[Division::FBS as usize] = depth(50.0);
        levels[Division::FCS as usize] = depth(44.0);
        levels[DIVISION_COUNT] = depth(54.0);
        let bars = DepthBars::new(levels, 3.0);
        let fbs = Division::FBS as usize;
        assert!(bars.at(fbs, 0, 2) < bars.at(fbs, 0, 1), "a man for one season must be as good as the middle");
        assert!(bars.at(DIVISION_COUNT, 0, 2) > bars.at(fbs, 0, 2), "a power conference asks more");
        assert!(bars.worth(fbs, 0, 50.0, 3) > bars.worth(fbs, 0, 50.0, 1), "seasons left are worth something");

        // Forty Division II men who played better on paper than thirty FBS
        // men did: read against the FBS they are no better.
        let d2 = 51.0 - competition_discount(Division::D2);
        let men: Vec<Called> = (0..70).map(|n| if n < 30 { (0, 49.0, [2; 3]) } else { (0, d2, [2; 3]) }).collect();
        assert_eq!(cut_by_level(&bars, [100, 100, 100], &men), [None; 3], "more places than men: no cut");
        let [p4, rest, fcs] = cut_by_level(&bars, [5, 10, 40], &men);
        assert_eq!(rest, Some(bars.worth(fbs, 0, 49.0, 2)), "15 places call 19 men, all of them FBS men");
        assert_eq!(p4, Some(bars.worth(DIVISION_COUNT, 0, 49.0, 2)));
        // 55 places call 71 men: everyone.
        assert_eq!(fcs, None);
        assert!(bars.worth(fbs, 0, d2, 2) < rest.unwrap(), "no FBS staff calls the Division II men");
        let more = cut_by_level(&bars, [5, 30, 40], &men);
        assert_eq!(more[1], Some(bars.worth(fbs, 0, d2, 2)), "35 places call 45 men, the small college men too");
    }

    /// The January room (Cain 2026-12-10): before the winter window a class
    /// plan keeps places at a position for the transfers that will replace
    /// the men its staff reads as entering the window, and the least transfer
    /// it would take there is the foot of its two-deep. A kept place goes to
    /// a recruit only when he reads at least as good as that transfer, so the
    /// staff never passes on a good enough recruit for one. Once the window
    /// is behind, nothing is kept.
    #[test]
    fn class_plans_keep_places_for_the_january_window() {
        let mut w = crate::tests::legacy::seat("scholarship");
        let mine = w.seat.and_then(|s| s.program).unwrap();
        w.add_class_aged(19);
        let year = w.year;
        let sign = year + 1;
        w.programs[mine].roster.clear();
        let wr: Vec<usize> = (0..w.people.len())
            .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].player.position == Position::WR)
            .take(6)
            .collect();
        assert_eq!(wr.len(), 6);
        for &i in &wr {
            let q = &mut w.people[i];
            q.stage = Stage::College;
            q.college = Some(mine);
            q.class_of = sign - 2;
            q.college_seasons = 1;
            q.cal.count_pending = true;
            q.last_role = Some(PlayingTime::Backup);
            q.walk_on = false;
            w.programs[mine].roster.push(i);
        }
        w.today = Date::ymd(year + 1, 1, 1);
        let read = RosterRead::today(&w, sign);
        let plan = |w: &World, read: RosterRead| {
            class_plan(
                &w.programs[mine],
                &w.people,
                &[],
                sign,
                w.options.seed as u64,
                w.draft_bars,
                read,
                &Sent::default(),
                Some(&Default::default()),
            )
        };
        let p = plan(&w, read);
        let k = Position::WR.index();
        let each = transfer_out(&w.people[wr[0]], read.portal_ahead(), Sent::default().word(&w.people[wr[0]]));
        let expect = (crate::rng::round_half_up(6.0 * each) as usize).min(p.scholarship[k]);
        assert!(expect >= 2, "six backups in the window: {each} each");
        assert_eq!(p.jan[k], expect, "the staff's read of who enters keeps their places");
        assert!(p.jan[k] <= p.scholarship[k]);
        assert_eq!(p.jan[Position::QB.index()], 0, "no one at quarterback to replace");
        let mut overall: Vec<f64> = wr.iter().map(|&i| w.people[i].player.overall()).collect();
        overall.sort_by(|a, b| b.same_cmp(a));
        assert_eq!(p.jan_bar[k], overall[5], "the foot of a three-receiver two-deep");
        // A kept place: open to anyone until the kept ones, then only to a
        // recruit at least as good as the transfer.
        let open = p.scholarship[k] - p.jan[k];
        let bar = p.jan_bar[k];
        assert!(p.place_open(k, open.saturating_sub(1), 0, f64::NEG_INFINITY) || open == 0);
        assert!(!p.place_open(k, open, 0, bar - 0.1), "a lesser recruit waits for January");
        assert!(p.place_open(k, open, 0, bar), "a tie goes to the recruit");
        assert!(!p.place_open(k, p.scholarship[k], 0, f64::INFINITY), "the position is full");
        assert!(first_fall(50.0, 70.0) > 50.0 && first_fall(50.0, 70.0) < jan_worth(50.0, 70.0));
        assert!(jan_worth(50.0, 70.0) > 50.0 && jan_worth(50.0, 70.0) < 70.0);
        assert_eq!(jan_worth(60.0, 55.0), 60.0, "a ceiling read below his film is his film");
        // The window behind: nothing kept.
        let after = plan(&w, RosterRead::settled(&w, sign));
        assert_eq!(after.jan, [0; POSITION_COUNT]);

        // The head coach's habit (Cain 2026-12-23): the staff holds that
        // share of the whole class for the window, fewer once it has signed
        // some, and once the rest is full no position is open to a recruit
        // who wouldn't play next fall.
        let planned = |w: &World, signed: &[usize], read: RosterRead| {
            let sent = Sent::read(w, sign, read, Some(mine));
            let habits = super::super::transfer_habit::Habits::read(w, sign);
            let p = class_plan(
                &w.programs[mine],
                &w.people,
                signed,
                sign,
                w.options.seed as u64,
                w.draft_bars,
                read,
                &sent,
                Some(&habits),
            );
            (p, habits)
        };
        let (h, habits) = planned(&w, &[], read);
        let lost = (0..POSITION_COUNT).map(|k| p.jan[k]).sum::<usize>() as f64 / h.slots as f64;
        let share = habits.share(w.programs[mine].id, lost).unwrap();
        assert_eq!(h.hold, crate::rng::round_half_up(share * h.slots as f64) as usize);
        assert!(h.hold > 0 && h.hold < h.slots, "{} of {}", h.hold, h.slots);
        assert_eq!(h.jan.iter().sum::<usize>(), h.hold, "every held place is kept somewhere");
        for pos in Position::ALL {
            let i = pos.index();
            assert!(h.jan[i] <= h.scholarship[i]);
            if pos.is_specialist() {
                assert_eq!(h.jan[i], 0);
            } else if h.scholarship[i] > 0 {
                let full = h.slots - h.hold;
                assert!(!h.place_open(i, 0, full, h.jan_bar[i] - 0.1), "{pos:?} waits for January");
                assert!(h.place_open(i, 0, full, h.jan_bar[i]), "{pos:?} takes a man who plays next fall");
            }
        }
        assert_eq!(planned(&w, &[], RosterRead::settled(&w, sign)).0.hold, 0, "the window behind: nothing held");
        // A head coach in his first season there takes more transfers than
        // the same man in his tenth.
        let c = w.programs[mine].head_coach.expect("a head coach");
        let mut by_time = |first: i32| {
            w.coaches[c].job.as_mut().unwrap().first = first;
            planned(&w, &[], read).0.hold
        };
        assert!(by_time(sign) > by_time(sign - 9), "a new head coach turns over the roster");
    }

    /// Minor bug 372: a playoff team's player of yours who means to enter the
    /// portal has no entry once his team is out, as one on a team outside the
    /// playoff has none before his talk. His held entry made `intents_day`
    /// skip him, so after his talk he neither entered nor stayed and read "In
    /// the portal" until fall camp.
    #[test]
    fn a_playoff_teams_entrant_of_yours_decides_after_his_talk() {
        let mut w = crate::tests::legacy::seat("college");
        let mine = w.seat.and_then(|s| s.program).unwrap();
        w.add_class_aged(19);
        let year = w.year;
        let room: Vec<usize> =
            (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
        for &i in &room {
            let q = &mut w.people[i];
            q.stage = Stage::College;
            q.college = Some(mine);
            q.class_of = year - 1;
            q.college_seasons = 1;
            q.last_role = Some(crate::player::PlayingTime::Backup);
            q.cal.lean = 0.9;
            w.programs[mine].roster.push(i);
        }
        // The window opens (which makes its market): both ask to see you.
        let close = w.today.add(15);
        portal_open(&mut w, super::super::clock::PortalWindow::Winter, close);
        assert_eq!(w.portal_intents.len(), 2, "both ask to see you");
        // The second one's team is in the playoff: he is on hold.
        let (b, id) = (room[1], w.people[room[1]].player.id);
        w.portal_intents.retain(|t| !t.is(id));
        w.people[b].cal.portal = Some(crate::world::PortalEntry {
            entered: HELD,
            decide_by: HELD,
            why: Why::PlayingTime.reason(),
            held: true,
            looking: false,
        });
        assert!(w.people[b].cal.portal.is_some_and(|e| e.on_hold()));
        let today = w.today;
        w.portal_market.as_mut().unwrap().held.push(Held {
            person: b,
            program: mine,
            window_day: today,
            extra: 0,
            decide_in: 4,
            why: Why::PlayingTime,
            bar: Some(0.3),
        });
        // His team is out (the test world has no playoff): he is released and
        // asks to see you, with no entry until then.
        portal_day(&mut w, false);
        assert!(w.people[b].cal.portal.is_none(), "he has no entry before his talk");
        assert!(w.portal_intents.iter().any(|t| t.is(id)), "he asked to see you");
        // His talk didn't change his mind: on his day he is in the portal
        // with his own day, no longer on hold.
        w.today = w.today.add(30);
        intents_day(&mut w);
        assert!(w.portal_intents.is_empty(), "both decided");
        let e = w.people[b].cal.portal.expect("he entered after his talk");
        assert!(!e.on_hold() && e.entered <= w.today, "he is in the portal on his day, not on hold");
    }

    /// A walk-on comes from the school's own state, or he can pay to go as
    /// far as he does.
    #[test]
    fn walk_ons_come_from_home() {
        let mut w = World::empty(super::super::WorldOptions { scale: 0.004, history_years: 0, ..Default::default() });
        w.add_class_aged(17);
        let at = |n: &str| w.programs.iter().find(|p| p.real_name == n).expect(n);
        let (iowa, navy) = (at("Iowa"), at("Navy"));
        let share = |prog: &Program, miles: f64, rich: bool| {
            let far: Vec<bool> = w
                .people
                .iter()
                .filter(|p| p.home_state != prog.state && (p.bg.money > 0.5) == rich)
                .map(|p| walks_on_at(p, prog, miles, w.year))
                .collect();
            assert!(far.len() > 100);
            far.iter().filter(|&&x| x).count() as f64 / far.len() as f64
        };
        for rich in [false, true] {
            let by_miles = [100.0, 400.0, 900.0, 1800.0].map(|m| share(iowa, m, rich));
            assert!(by_miles.windows(2).all(|x| x[0] > x[1]), "{by_miles:?}");
            assert!(by_miles[3] < 0.3, "{by_miles:?}");
        }
        assert!(share(iowa, 400.0, true) > share(iowa, 400.0, false) + 0.1);
        assert_eq!(share(navy, 1800.0, false), 1.0, "an academy pays every man's way");
        // A boy it offered once is asked wherever he lives.
        let far = w.people.iter().position(|p| p.home_state != iowa.state && !walks_on_at(p, iowa, 1800.0, w.year));
        let (far, iowa_id) = (far.expect("a boy who won't come that far"), iowa.id);
        w.people[far].cal.offers = vec![iowa_id];
        let iowa = &w.programs[iowa_id];
        assert!(walks_on_at(&w.people[far], iowa, 1800.0, w.year));
        let home = w.people.iter().filter(|p| p.home_state == iowa.state);
        assert!(home.clone().count() > 0 && home.clone().all(|p| walks_on_at(p, iowa, 200.0, w.year)));
    }

    /// Lane RW4: every mile past 1,000 still takes something from a school,
    /// to about 2,200, and a staff's time follows the miles, not the state
    /// line: a boy across the border counts for more than one across his
    /// own big state.
    #[test]
    fn miles_count_across_the_whole_country() {
        for m in 0..22 {
            let (a, b) = (f64::from(m) * 100.0, f64::from(m + 1) * 100.0);
            assert!(closeness(a) > closeness(b) + 0.02, "{a} to {b} miles");
        }
        assert!((closeness(0.0) - 1.0).abs() < 1e-12 && closeness(4_800.0) >= 0.0);
        // From 1,000 miles to 2,000 costs more than 300 to 500 does.
        let (far, near) = (closeness(1_000.0) - closeness(2_000.0), closeness(300.0) - closeness(500.0));
        assert!((1.0..2.0).contains(&(far / near)), "{far:.3} against {near:.3}");
        // Texarkana to Shreveport against El Paso to Houston.
        assert!(staff_time(closeness(70.0), false) > staff_time(closeness(670.0), true));
        // As far away, the state line adds less than the first 500 miles take.
        let line = staff_time(0.5, true) - staff_time(0.5, false);
        assert!(line > 0.0 && line < staff_time(closeness(0.0), false) - staff_time(closeness(500.0), false));
    }

    /// Minor bug 255: a recruit reads a school's distance from his own town
    /// to its campus. A Jacksonville kid has Georgia Southern, about 150
    /// miles off, nearer than Miami, about 330, where reading every school
    /// in his own state as 60 miles away had Miami at 0.96 and Georgia
    /// Southern at 0.52.
    #[test]
    fn closeness_reads_his_town() {
        let w = World::empty(super::super::WorldOptions { scale: 0.001, history_years: 0, ..Default::default() });
        let prog = |n: &str| w.programs.iter().find(|p| p.real_name == n).expect(n);
        let fl = geo::state_index("FL").unwrap();
        let jax = geo::place(fl, "Jacksonville");
        assert!(jax != (geo::STATE_CENTERS[fl].1, geo::STATE_CENTERS[fl].2), "the towns table has Jacksonville");
        let (gs, miami, uf) = (
            campus_miles(jax, prog("Georgia Southern")),
            campus_miles(jax, prog("Miami (FL)")),
            campus_miles(jax, prog("Florida")),
        );
        assert!((90.0..160.0).contains(&gs), "Georgia Southern {gs:.0} miles");
        assert!((280.0..380.0).contains(&miami), "Miami {miami:.0} miles");
        assert!(uf < gs, "Florida {uf:.0} miles");
        assert!(closeness(gs) > closeness(miami) + 0.2);
        // A school or town the tables lack reads his state's center.
        let center = home_place(&[], 0, fl);
        assert_eq!(center, (geo::STATE_CENTERS[fl].1, geo::STATE_CENTERS[fl].2));
    }

    /// Room read lane RR3 (Codex A1): a family that wants what he wants
    /// never steers him, whatever the schools offer, and one that wants the
    /// money does when it takes him past the school he would have picked.
    /// Before, every school was read at $100,000 and the same standing, so a
    /// school that won on its money read as his family's choice.
    #[test]
    fn a_family_steers_him_only_past_his_own_choice() {
        let mut w = World::empty(super::super::WorldOptions { scale: 0.001, history_years: 0, ..Default::default() });
        w.add_class_aged(17);
        let i = (0..w.people.len())
            .find(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool && p.bg.story.is_empty() && !p.player.position.is_specialist()
            })
            .expect("a recruit");
        let year = w.year.max(2025);
        w.people[i].family.decider = Decider::Parent;
        // A family that needs the money.
        w.people[i].bg.money = 0.1;
        w.people[i].family.ambition = 10.0;
        let own = super::super::background::Wants {
            money: 0.05,
            close_to_home: 0.05,
            playing_time: 0.2,
            academics: 0.05,
            development: 0.3,
            prestige: 0.35,
        };
        let family = super::super::background::Wants { money: 0.7, prestige: 0.05, development: 0.05, ..own };
        let mut view = RosterView::new(&w.programs, &w.people, &std::collections::HashSet::new());
        view.read_public(&w, &std::collections::HashSet::new(), year + 1);
        let fits = super::super::systems::fits(&w.people[i].player, w.people[i].player.position, &w.system_norms);
        let mut fbs: Vec<usize> = (0..w.programs.len()).filter(|&j| w.programs[j].power_conference(year)).collect();
        fbs.sort_by(|&a, &b| w.programs[b].prestige.same_cmp(&w.programs[a].prestige).then(a.cmp(&b)));
        let big = fbs[0];
        let at = |program: usize, money: f64| Stood {
            program,
            money,
            standing: 0.9,
            walk_on: false,
            ties: 0.1,
            theirs: 0.0,
        };
        let read = |w: &World, signed: usize, offers: &[Stood]| {
            let mut field = TopTwo::new();
            offers.iter().for_each(|o| field.add(o.program, o.money));
            let room = |j: usize| super::super::spot_room::open(w, i, j);
            let me = |j: usize| super::super::spot_room::me(w, i, j);
            let offers = Offers {
                w,
                view: &view,
                i,
                fits: &fits,
                home: Home { miles: 1.0, ties: 1.0 },
                field: &field,
                year,
                list: offers,
                room: &room,
                me: &me,
            };
            offers.chosen_for_him(signed)
        };
        // The bigger name, whose staff he is close to, against each smaller
        // one that pays more, by a little or by far.
        let close = |money: f64| Stood { ties: 0.6, ..at(big, money) };
        let pays = |small: usize, money: f64| [close(50_000.0), at(small, money)];
        let deals: Vec<(usize, f64)> =
            fbs[1..].iter().flat_map(|&s| (1..=12).map(move |k| (s, 50_000.0 * 1.5f64.same_powi(k)))).collect();
        for wants in [own, family] {
            (w.people[i].family.own_wants, w.people[i].family.decider_wants) = (wants, wants);
            for &(small, money) in &deals {
                let offers = pays(small, money);
                assert!(!read(&w, small, &offers) && !read(&w, big, &offers), "the same wants are no pressure");
            }
        }
        (w.people[i].family.own_wants, w.people[i].family.decider_wants) = (own, family);
        let &(small, money) = deals
            .iter()
            .find(|x| read(&w, x.0, &pays(x.0, x.1)))
            .expect("a school his family takes for its money over the name he wanted");
        let offers = pays(small, money);
        assert!(!read(&w, big, &offers), "the school he wanted himself");
        // The money's gap gone, his family has no reason to pass the bigger name.
        let even = [close(50_000.0), at(small, 50_000.0)];
        assert!(!read(&w, small, &even), "at the same money both put the bigger name first");
        // A walk-on place there is no choice over a scholarship here.
        let walk = [Stood { walk_on: true, money: 0.0, ..at(big, 0.0) }, at(small, money)];
        assert!(!read(&w, small, &walk), "he would give up a scholarship to walk on");
    }

    /// Lane RW3: the stay-home lean and the childhood team are as big as
    /// home is to whoever decides. A kid who puts home last carries about a
    /// third of the typical kid's ties, a family that wants him close more
    /// than the typical one, and the typical kid what he always did.
    #[test]
    fn home_ties_follow_his_home_want() {
        let mut w = World::empty(super::super::WorldOptions { scale: 0.001, history_years: 0, ..Default::default() });
        w.add_class_aged(17);
        let i = (0..w.people.len())
            .find(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool
                    && p.bg.story.is_empty()
                    && w.programs.iter().any(|q| q.division == Division::FBS && q.state == p.home_state)
            })
            .expect("a recruit with an FBS school in his state");
        let j =
            w.programs.iter().position(|q| q.division == Division::FBS && q.state == w.people[i].home_state).unwrap();
        let fits = super::super::systems::fits(&w.people[i].player, w.people[i].player.position, &w.system_norms);
        let base = w.people[i].family.decider_wants;
        // What the ties add at a home want: his appeal with them against
        // the same kid with neither.
        let ties = |w: &mut World, want: f64| {
            let wants = super::super::background::Wants { close_to_home: want, ..base };
            let u = |w: &World| {
                utility_fit(
                    &fits,
                    &w.high_schools,
                    &w.people[i],
                    &wants,
                    &w.programs[j],
                    w.year,
                    0.0,
                    0.5,
                    0.5,
                    Home { miles: 1.0, ties: 1.0 },
                )
            };
            w.people[i].stay_home = 0.3;
            w.people[i].childhood_team = Some(u16::try_from(j).unwrap());
            let with = u(w);
            w.people[i].stay_home = 0.0;
            w.people[i].childhood_team = None;
            with - u(w)
        };
        let full = 0.3 + CHILDHOOD_LEAN;
        let typical = ties(&mut w, TYPICAL_HOME_WANT);
        assert!((typical - full).abs() < 1e-9, "the typical kid's ties are their whole size: {typical}");
        let last = ties(&mut w, 0.05);
        assert!(last < 0.4 * full, "home last carries little of either: {last}");
        let close = ties(&mut w, 0.25);
        assert!(close > 1.5 * full, "a family that wants him close carries more: {close}");
    }

    /// Minor bug 256: the academies and the strict academic schools read the
    /// whole country for students they can admit, by their bar; a school
    /// without one reads only its region, its brand and the overflow states.
    #[test]
    fn academic_names_and_academies_read_the_country() {
        use super::super::program::{ACADEMIC_NATIONAL, academic_reach, rebuild_footprint};
        let mut w = World::empty(super::super::WorldOptions { scale: 0.001, history_years: 0, ..Default::default() });
        let at = |w: &World, n: &str| w.programs.iter().position(|p| p.real_name == n).expect(n);
        for (n, want) in
            [("Army", 1.0), ("Navy", 1.0), ("Air Force", 1.0), ("Stanford", 1.0), ("Duke", 0.75), ("Iowa", 0.0)]
        {
            let r = academic_reach(&w.programs[at(&w, n)]);
            assert!((r - want).abs() < 1e-9, "{n}: {r}");
        }
        let hi = geo::state_index("HI").unwrap();
        let (army, iowa) = (at(&w, "Army"), at(&w, "Iowa"));
        let flat = [0.0; 51];
        for j in [army, iowa] {
            let year = w.year;
            rebuild_footprint(&mut w.programs[j], &flat, year);
        }
        assert!(w.programs[army].footprint[hi] >= ACADEMIC_NATIONAL - 1e-9, "Army in Hawaii");
        assert!(w.programs[iowa].footprint[hi] < ACADEMIC_NATIONAL, "Iowa in Hawaii");
    }

    /// T1.5: each pick lands in its own round's night, counted on the
    /// board's real rounds: round 1 Thursday from 8 PM to before midnight,
    /// pick 33 opening Friday at 7 PM and round 3 done before midnight,
    /// Saturday from noon to the early evening.
    #[test]
    fn draft_picks_keep_to_their_nights() {
        let base: Vec<usize> = (0..32).collect();
        for year in [2005, 2015, 2025, 2026] {
            let board = super::super::franchise::draft_board(year, &base, 1.0, 7, &[]);
            let y = crate::calendar::YearDates::new(year);
            let t = pick_stamps(year, &board, 1.0, y.draft);
            for (k, &(_, r)) in board.iter().enumerate() {
                let day = (r > 1) as usize + (r > 3) as usize;
                assert!(t[k] >= y.draft[day], "{year} pick {} in round {r} at {}", k + 1, t[k]);
                assert_eq!(t[k].date, y.draft[day].date, "{year} pick {} in round {r} at {}", k + 1, t[k]);
                if k > 0 {
                    assert!(t[k] >= t[k - 1] || r != board[k - 1].1, "{year} pick {} runs backwards", k + 1);
                }
            }
            if year >= 2010 {
                assert_eq!(t[32], y.draft[1], "{year} pick 33");
                let end1 = t[31].minute;
                assert!((22 * 60 + 15..23 * 60 + 45).contains(&end1), "{year} round 1 ends {}", t[31]);
                let last = t[board.len() - 1].minute;
                assert!((17 * 60..20 * 60).contains(&last), "{year} the last pick at {}", t[board.len() - 1]);
            }
        }
    }

    /// The services' quotas count only the regular positions; a kicker,
    /// punter or long snapper ranked among them gets 3 stars at most.
    #[test]
    fn services_cap_specialists_at_three_stars() {
        let specialist = [false, true, false, true, false, false, false];
        let quotas = [(5, 1), (4, 2), (3, 1)];
        assert_eq!(service_stars(&specialist, &quotas), vec![5, 3, 4, 3, 4, 3, 0]);
        assert_eq!(service_stars(&[true, false], &[(5, 1)]), vec![3, 5]);
    }

    /// S5's speed floors lift a kid the services already rate ("a 2-star
    /// whose timed mix is the fastest 1 in 100 at his position becomes a 3
    /// or 4-star"), and the tier's lowest-ranked kid without a floor steps
    /// down to make room; a fast kid they don't rate stays unrated.
    #[test]
    fn speed_floors_lift_only_rated_kids() {
        let specialist = [false; 8];
        let quotas = [(4, 1), (3, 2), (2, 2)];
        assert_eq!(service_stars(&specialist, &quotas), vec![4, 3, 3, 2, 2, 0, 0, 0]);
        let floors = [0, 0, 0, 0, 3, 0, 3, 0];
        assert_eq!(service_stars_floored(&specialist, &floors, &quotas), vec![4, 3, 2, 2, 3, 0, 0, 0]);
    }

    /// A junior college is what a man takes without a Division I
    /// scholarship: it costs him one he holds, at a Power Four or an FCS
    /// school, whichever comes first, as a walk-on place does.
    #[test]
    fn a_junior_college_costs_him_the_division_one_scholarship() {
        let w = crate::tests::legacy::seat("scholarship");
        let at = |d: Division| w.programs.iter().find(|p| p.division == d).expect("a school at each level");
        let (fbs, fcs, d2, juco) = (at(Division::FBS), at(Division::FCS), at(Division::D2), at(Division::JUCO));
        let cost = |takes, over| place_given_up(Position::EDGE, takes, over);
        let (big, small) = (cost((juco, false), (fbs, false)), cost((juco, false), (fcs, false)));
        assert!(big > small && small > 0.5, "{big} and {small}");
        assert_eq!(big, cost((fcs, true), (fbs, false)), "the same as walking on");
        // Nothing the other way round, over a walk-on place, or over a
        // level a junior college often beats.
        assert_eq!(cost((fbs, false), (juco, false)), 0.0);
        assert_eq!(cost((juco, false), (fbs, true)), 0.0);
        assert_eq!(cost((juco, false), (d2, false)), 0.0);
    }

    /// F17: a recruit whose commitment fell through on signing day can walk
    /// on wherever his position has room, even when the plan's walk-on
    /// places and the class's slots are used. Under a whole-roster limit
    /// (the House era) he needs a place under it too.
    #[test]
    fn late_walk_on_needs_room_at_his_position() {
        let (wr, k) = (Position::WR.index(), Position::K.index());
        let mut plan = ClassPlan { walk_on_room: 1, room: 20, ..Default::default() };
        plan.walk_on[k] = 1;
        plan.open_at[wr] = 2;
        // The class filled every place under the limit and the specialist walk-on place.
        let full = [19, 1];
        assert!(plan.late_walk_on(wr, full, [1, 0]), "room at his position");
        assert!(!plan.late_walk_on(wr, full, [2, 0]), "his position is full");
        plan.whole_roster = true;
        assert!(!plan.late_walk_on(wr, full, [1, 0]), "no place under a whole-roster limit");
        assert!(plan.late_walk_on(wr, [17, 1], [1, 0]), "a place left under it");
        // The plan's own walk-on places still count as before.
        assert!(plan.late_walk_on(k, [19, 0], [0, 0]));
        assert!(!plan.late_walk_on(k, full, [0, 1]));
    }

    /// Official visits (T5): the class signing next, from September 1 of the
    /// senior year; from 2018 also April 1 to June 30 of the junior year.
    #[test]
    fn official_visits_follow_the_ncaa_calendar() {
        let ok = official_visit_allowed;
        // Before 2018: seniors only.
        assert!(!ok(2016, Date::ymd(2016, 5, 13), 2017, false), "junior spring");
        assert!(!ok(2016, Date::ymd(2016, 8, 19), 2017, false), "summer before the senior year");
        assert!(ok(2016, Date::ymd(2016, 9, 2), 2017, false), "senior fall");
        assert!(ok(2016, Date::ymd(2017, 1, 13), 2017, false), "senior January");
        assert!(!ok(2016, Date::ymd(2016, 10, 7), 2018, false), "a junior in the fall");
        // From 2018: the junior spring too.
        assert!(ok(2018, Date::ymd(2018, 5, 11), 2019, true), "junior spring");
        assert!(!ok(2018, Date::ymd(2018, 3, 23), 2019, true), "before April 1");
        assert!(!ok(2018, Date::ymd(2018, 8, 17), 2019, true), "summer before the senior year");
        assert!(ok(2018, Date::ymd(2018, 10, 5), 2019, true), "senior fall");
        assert!(!ok(2018, Date::ymd(2018, 10, 5), 2020, true), "a junior in the fall");
    }

    /// The short ways through a signing evening (world speed lane) say what
    /// the long ones do: a room weighed without building it is the same
    /// number to the last bit, and no recruit's fit falls outside its ends
    /// (`RosterView::fit_ends`), so an offer skipped on them is one he
    /// would have turned down.
    #[test]
    fn short_reads_of_a_room_match_the_long_ones() {
        let draw = |n: u64, lo: f64, hi: f64| lo + (hi - lo) * key_uniform(853, n);
        let mut n = 0;
        let mut next = |lo: f64, hi: f64| {
            n += 1;
            draw(n, lo, hi)
        };
        for round in 0..400 {
            for pos in Position::ALL {
                let mut view = RosterView {
                    players: vec![vec![Vec::new(); POSITION_COUNT]],
                    public: vec![vec![Vec::new(); POSITION_COUNT]],
                    unit: vec![std::array::from_fn(|_| next(45.0, 85.0))],
                    norm: [[65.0; POSITION_COUNT]; DIVISION_COUNT],
                    division: vec![0],
                    option: vec![round % 7 == 0],
                    ver: vec![[0; POSITION_COUNT]],
                };
                view.public[0][pos.index()] =
                    (0..round % 13).map(|x| (next(40.0, 95.0), next(1.0, 5.0) as u8, x)).collect();
                let wants = super::super::background::Wants {
                    money: next(0.0, 0.5),
                    close_to_home: next(0.0, 0.5),
                    playing_time: next(0.0, 0.6),
                    academics: next(0.0, 0.5),
                    development: next(0.0, 0.6),
                    prestige: next(0.0, 0.5),
                };
                let (who, me, early, h) = (round % 5, next(40.0, 95.0), early_weight((round % 6) as u8), 3);
                let (men, starters) = (view.men(0, pos), view.starters(0, pos));
                let room = super::super::spot_room::from_men(pos, starters, men, who, me).years(h);
                let worth = super::super::spot_room::worth_over(pos, starters, men, who, me, h);
                assert_eq!(worth.same_bits(), room.worth().same_bits(), "{pos:?} against {men:?}");
                assert_eq!(view.open(0, who, pos, me, h).same_bits(), room.as_grade().same_bits(), "{pos:?}");
                let fit = view.recruit_fit(0, who, pos, &wants, me, early);
                let (least, most) = view.fit_ends(0, pos, &wants, early);
                assert!(least - 1e-9 <= fit && fit <= most + 1e-9, "{pos:?}: {least} {fit} {most}");
            }
        }
    }
}
