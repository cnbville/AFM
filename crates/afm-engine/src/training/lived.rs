//! What a man goes through (open careers, Cain 2026-12-24, topic 4). Six
//! ratings are never drilled and nobody can put a focus on them. His life
//! in football moves them:
//!
//! - Composure: close fourth quarters and playoff snaps.
//! - Toughness: practice in pads and games, playing hurt and coming back
//!   from an injury. A second big one takes some.
//! - Discipline: growing up, his coach's rules, and what happens after a
//!   flag.
//! - Motor: his shape, hard practices, the leaders in his room, and what he
//!   does on his own, for the men who came up after that was built.
//! - Competitiveness: a fight for his job, or a younger man passed him.
//! - Physicality: the hits he gives and takes in practice and games, by
//!   what he does on his snaps, and the weight room.
//!
//! They settle as he grows up: all of it through 19, less every year, and
//! nothing from 30, but for the biggest moments. Nothing fades. The higher
//! a man plays, the more he goes through, and the typical man goes as far as
//! in a standard career. Every size here is proposed, not confirmed.

#[cfg(test)]
mod tests;

use super::Family;
use super::hours::{Spot, place, team};
use super::instruction::Days;
use super::jobs::{self, Uses};
use crate::attributes::Attr;
use crate::calendar::Date;
use crate::development::GrowthCtx;
use crate::open_learning::everyday;
use crate::player::{DevelopmentEvent, Level, Player};
use crate::positions::{POSITION_COUNT, Position};
use crate::world::folk::{Team, offfield::rules_factor, rules::RuleKind};
use crate::world::{Person, World};
use rayon::prelude::*;

/// How much of a close game comes down to one man at each spot, by
/// `Position::index`: the passer has every snap, the kick is one man's alone,
/// a corner is by himself with his receiver, and a lineman is one of five.
/// So the same games settle a quarterback more than a guard. The typical man
/// of a roster stands near 1. Proposed, not confirmed.
const COMES_DOWN_TO: [f64; POSITION_COUNT] = [3.3, 2.0, 2.0, 0.3, 0.3, 0.3, 0.3, 0.3, 0.3, 2.5, 0.6, 3.5, 3.5, 0.3];

/// What a year of major college football adds to each for a typical man of
/// 19, in points of work.
pub fn usual_year(a: Attr, pos: Position) -> f64 {
    match a {
        Attr::Discipline => 3.3,
        Attr::Motor | Attr::Toughness | Attr::Physicality => 1.9,
        Attr::Composure => 1.7 * COMES_DOWN_TO[pos.index()],
        Attr::Competitiveness => 1.3,
        _ => 0.0,
    }
}

/// How much a year at a level puts a man through against that one: the
/// higher he plays, the harder the practices, the hits and the games.
pub(crate) fn asks(level: Level) -> f64 {
    match level {
        Level::HS => 0.45,
        Level::SmallCollege => 0.79,
        Level::FCS => 0.92,
        Level::FBS => 1.0,
        Level::NFL => 2.4,
    }
}

/// How much of who he is still moves at an age.
pub(crate) fn settles(age: u32) -> f64 {
    ((30.0 - f64::from(age)) / 11.0).clamp(0.0, 1.0)
}

/// The biggest moments reach a veteran too.
fn reaches(age: u32) -> f64 {
    settles(age).max(0.3)
}

/// What stands around a man at his spot and on his team this week.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Around {
    /// How close the fight for his job is, 0 to 1 (`hours::Spot::fight`).
    pub fight: f64,
    /// A younger man has his spot.
    pub passed: bool,
    /// How strong the best voice in his room is, 0 to 1.
    pub led: f64,
    /// How firm his head coach's rules are against the typical staff's of
    /// his level (1).
    pub firm: f64,
}

/// The typical man's.
impl Default for Around {
    fn default() -> Self {
        Self { fight: 0.36, passed: false, led: 0.5, firm: 1.0 }
    }
}

impl Around {
    /// A man on no team, or alone at his spot, fights nobody for it.
    pub(crate) fn of(spot: Option<Spot>, firm: f64) -> Around {
        match spot {
            Some(s) => Around { fight: s.fight(), passed: s.passed, led: f64::from(s.led), firm },
            None => Around { fight: 0.0, firm, ..Around::default() },
        }
    }
}

/// How firm a team's rules are, against the typical staff's of its level.
pub(crate) fn firm(w: &World, t: Option<Team>) -> f64 {
    (2.0 - rules_factor(w, t)).clamp(0.5, 1.5)
}

/// The same for every high school, program and club.
#[derive(Default)]
pub(crate) struct Firm([Vec<f64>; 3]);

impl Firm {
    pub(crate) fn read(w: &World) -> Firm {
        let all = |n: usize, t: fn(usize) -> Team| (0..n).into_par_iter().map(|k| firm(w, Some(t(k)))).collect();
        Firm([all(w.high_schools.len(), Team::High), all(w.programs.len(), Team::College), all(w.nfl.len(), Team::Nfl)])
    }

    pub(crate) fn of(&self, p: &Person) -> f64 {
        let at = team(p).map(place);
        at.and_then(|(kind, k)| self.0[kind as usize].get(k).copied()).unwrap_or(1.0)
    }
}

/// How much of a typical man's year each part of it makes.
const PADS: f64 = 0.4;
const GAMES: f64 = 0.6;
const GROWING_UP: f64 = 0.3;
const PRESSURE: f64 = 0.7;
const LIFTING: f64 = 0.4;
/// The share of a starter's season the typical man of a roster plays.
const TYPICAL_SNAPS: f64 = 0.45;

/// What practice's hits and games' make of a typical man's Physicality in a
/// year. Two of three head impacts of six Division I teams came in practice
/// (McCrea and others, 2021). The NFL allows 14 padded practices in a
/// season, so there it is the other way round.
fn hits(level: Level) -> (f64, f64) {
    if level == Level::NFL { (0.2, 0.4) } else { (0.4, 0.2) }
}

/// What a season's snaps under pressure are worth to his composure, against
/// a typical man's year: the first ones teach the most. `share` of a
/// starter's season of them.
fn poise(share: f64) -> f64 {
    1.4 * share.max(0.0).sqrt()
}

/// A week of it. `days.passed` is the calendar's part of the year and
/// `days.worked` the part of its work he did.
pub(crate) fn week(p: &mut Player, g: &GrowthCtx, age: u32, days: &Days) {
    let part = days.passed[Family::Mental as usize];
    let did = |f: Family| days.worked[f as usize];
    let a = &days.around;
    // Last season's snaps, spread over the weeks, for a man whose games
    // don't land one by one (`game`).
    let played = g.played();
    let fight = 0.4 + 1.6 * a.fight + if a.passed { 0.6 } else { 0.0 };
    let asks = asks(g.level);
    let (practice, games) = hits(g.level);
    let his = Uses::read(p).lesson(Attr::Physicality);
    let hits = if p.position.is_specialist() {
        (practice + games) * did(Family::Contact)
    } else {
        practice * did(Family::Contact) * his.practice + games * part * played / TYPICAL_SNAPS * his.games
    };
    // A man who keeps at it when nobody watches goes harder when they do.
    let past = p.learning.unwrap_or_default().past();
    let own = if past.works_as_he_plays() { days.own } else { 1.0 };
    let year = [
        (Attr::Motor, did(Family::Conditioning) * (0.8 + 0.4 * a.led) * own),
        (Attr::Physicality, LIFTING * did(Family::Strength) + hits),
        (Attr::Competitiveness, part * fight),
        (Attr::Discipline, part * a.firm),
        (Attr::Toughness, PADS * did(Family::Contact) + GAMES * part * played / TYPICAL_SNAPS),
        (Attr::Composure, part * (GROWING_UP + PRESSURE * poise(played))),
    ];
    for (skill, share) in year {
        moves(p, skill, usual_year(skill, p.position) * asks * share * settles(age));
    }
}

fn moves(p: &mut Player, a: Attr, units: f64) {
    if units != 0.0 {
        // A hit makes more of a strong man than of a weak one (`carry`).
        let units = if a == Attr::Physicality && units > 0.0 {
            units * crate::carry::hardens(&p.attributes, p.position, f64::from(p.train.age_now()))
        } else {
            units
        };
        p.attributes.set(a, everyday(p.attributes.get(a), units, 0.0));
    }
}

/// The part of his season a game was.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Played {
    /// Its snaps, as a share of a starter's season.
    pub share: f64,
    /// His snaps under pressure this season before it, and in it.
    pub before: f64,
    pub pressure: f64,
    /// He played on a part that hadn't healed.
    pub hurt: bool,
    /// Flags on him.
    pub flags: u32,
    /// How his staff answers one (`rules::RuleKind::Conduct`, 0 to 3).
    pub answer: u8,
}

/// Snaps under pressure in a full starter's season.
const PRESSURE_SNAPS: f64 = 80.0;
/// A game played hurt, a comeback and a second big injury, in points.
const HURT_GAME: f64 = 0.12;
const COMEBACK: f64 = 0.6;
const BROKEN: f64 = 1.5;
/// Days out: a big injury, and the least a man comes back from.
const BIG: i32 = 56;
const LONG: i32 = 28;
/// Days after he was due back that he still plays sore.
const SORE: i32 = 14;

/// What a game puts him through.
pub(crate) fn game(p: &mut Player, g: Played) {
    let age = p.train.age_now();
    let level = p.train.ctx(p, None, None).level;
    let asks = asks(level);
    let season = |n: f64| poise(n / PRESSURE_SNAPS);
    let close =
        usual_year(Attr::Composure, p.position) * asks * PRESSURE * (season(g.before + g.pressure) - season(g.before));
    moves(p, Attr::Composure, close * reaches(age));
    let tough = usual_year(Attr::Toughness, p.position) * asks * GAMES * g.share / TYPICAL_SNAPS * settles(age);
    moves(p, Attr::Toughness, tough + if g.hurt { HURT_GAME * reaches(age) } else { 0.0 });
    // The hits of his own plays: a back who runs inside gives and takes more
    // of them than one who runs routes.
    if !p.position.is_specialist() {
        let his = Uses::read(p).lesson(Attr::Physicality).games;
        let year = usual_year(Attr::Physicality, p.position) * asks * hits(level).1;
        moves(p, Attr::Physicality, year * his * g.share / TYPICAL_SNAPS * settles(age));
    }
    moves(p, Attr::Discipline, f64::from(g.flags.min(3)) * learned(g.answer) * reaches(age));
}

/// What a flag or a broken rule teaches him, by how hard it was answered:
/// let go, he does it again.
fn learned(answer: u8) -> f64 {
    [-0.15, 0.05, 0.1, 0.15][usize::from(answer.min(3))]
}

/// Your ruling on a broken rule (`severity` as `rules::Response` counts it,
/// a talk at 0).
pub(crate) fn ruled(p: &mut Player, severity: u8) {
    if p.learning.is_some() {
        moves(p, Attr::Discipline, 3.0 * learned(severity.saturating_add(1)) * reaches(p.train.age_now()));
    }
}

/// How his team's staff answers a flag on him.
pub(crate) fn answer(w: &World, p: &Person) -> u8 {
    use crate::world::folk::rules::{ai_book, standard};
    let book = |b: &crate::world::folk::rules::Rulebook| b.strict(RuleKind::Conduct);
    let Some(t) = team(p) else { return 0 };
    if Team::run(w) == Some(t) {
        return book(&w.folk.rules);
    }
    match t.head_coach(w).filter(|&c| c < w.coaches.len()) {
        Some(c) => book(&ai_book(w, c, t.level())),
        None => book(&standard(t.level())),
    }
}

/// Whether he plays on day `d` with a part that hasn't healed.
pub(crate) fn plays_hurt(w: &World, id: u32, d: Date) -> bool {
    w.training.healing.get(&id).is_some_and(|h| h.from < d && d < h.back.add(SORE))
}

/// One of the six on a man's page: what moved it this season, and whether
/// that does more for him than for the typical man (1), less (-1) or about
/// as much.
pub struct Told {
    pub skill: Attr,
    pub pull: i8,
    pub words: String,
}

/// What each of the six stands on for one of your men (open careers).
pub fn story(w: &World, i: usize) -> Vec<Told> {
    let Some(st) = w.training_team().filter(|_| w.open_development()) else { return Vec::new() };
    let spot = super::hours::team_spots(w, &st.roster).remove(&i);
    let around = Around::of(spot, firm(w, team(&w.people[i])));
    let id = w.people[i].player.id;
    let season = w.results.ledgers.get(&id).filter(|l| l.year == w.year);
    let (pressure, flags, sore) = season.map_or((0.0, 0, 0), |l| (l.pressure, l.flags, l.sore));
    let name = |x: Option<u32>| x.and_then(|k| w.people.get(k as usize)).map_or("a teammate", |p| p.name.as_str());
    let (rival, leader) = (name(spot.and_then(|s| s.rival)), name(spot.and_then(|s| s.leader)));
    let times = |n: u32, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
    let healing = w.training.healing.get(&id);
    let back = healing.filter(|h| h.back <= w.today && h.from.days_to(h.back) >= LONG);
    let told = |skill, pull, words| Told { skill, pull, words };
    let snaps = f64::from(pressure);
    let mine = w.people[i].player.learning.filter(|l| l.past().works_as_he_plays());
    let own = mine.and_then(|l| l.own()).unwrap_or(1.0);
    vec![
        told(
            Attr::Composure,
            if snaps > 1.5 * TYPICAL_SNAPS * PRESSURE_SNAPS { 1 } else { 0 },
            match pressure.round() as u32 {
                0 => "No close fourth quarter or playoff snap this season yet.".into(),
                n => format!("{} in close fourth quarters and playoffs this season.", times(n, "snap", "snaps")),
            },
        ),
        told(
            Attr::Toughness,
            i8::from(sore > 0 || back.is_some()),
            match (back, sore) {
                (Some(h), _) => {
                    format!("He came back from {} out.", times(h.from.days_to(h.back) as u32 / 7, "week", "weeks"))
                }
                (_, 0) => "Practice in pads and games build it.".into(),
                (_, n) => format!("He played hurt in {} this season.", times(n.into(), "game", "games")),
            },
        ),
        told(
            Attr::Discipline,
            if around.firm > 1.1 { 1 } else { -i8::from(around.firm < 0.9) },
            format!(
                "{} this season. {}",
                if flags == 0 { "No flag".to_string() } else { times(flags.into(), "flag", "flags") },
                match around.firm {
                    x if x > 1.1 => "The rules here are stricter than most.",
                    x if x < 0.9 => "The rules here are looser than most.",
                    _ => "The rules here are about as strict as most.",
                }
            ),
        ),
        told(
            Attr::Motor,
            motor_pull(around.led, own),
            format!(
                "{}{}",
                match around.led {
                    x if x > 0.65 => format!("{leader} sets the tone in his room."),
                    x if x < 0.35 => "Nobody in his room sets the tone.".into(),
                    _ => "Conditioning and hard practices build it.".into(),
                },
                match own {
                    x if x > 1.1 => " He puts in more work on his own than most.",
                    x if x < 0.9 => " He puts in less work on his own than most.",
                    _ => "",
                }
            ),
        ),
        told(
            Attr::Competitiveness,
            if around.passed || around.fight > 0.5 { 1 } else { -i8::from(around.fight < 0.1) },
            match spot {
                Some(s) if s.passed => format!("{rival} is younger and has the job."),
                Some(s) if s.fight() > 0.5 && s.starts => format!("{rival} is right behind him."),
                Some(s) if s.fight() > 0.5 => format!("He's right behind {rival}."),
                Some(s) if s.fight() < 0.1 && s.starts => "Nobody is close to taking his job.".into(),
                Some(s) if s.fight() < 0.1 => "He's a long way from a job.".into(),
                _ => "The fight for a job builds it.".into(),
            },
        ),
        hitting(w, i),
    ]
}

/// Whether his room and his own hours do more for his Motor than most men's.
fn motor_pull(led: f64, own: f64) -> i8 {
    match (0.8 + 0.4 * led) * own {
        x if x > 1.06 => 1,
        x if x < 0.94 => -1,
        _ => 0,
    }
}

/// Physicality on his page: how often he hits somebody against most men at
/// his spot, and whether his games or his practices gave him more of it this
/// season.
fn hitting(w: &World, i: usize) -> Told {
    let p = &w.people[i].player;
    let skill = Attr::Physicality;
    let told = |pull, words| Told { skill, pull, words };
    let level = jobs::level_now(p);
    let log = p.jobs.as_deref().filter(|l| l.at == p.position && l.snaps() >= 1.0);
    let (Some(level), Some(log), false) = (level, log, p.position.is_specialist()) else {
        return told(0, "The hits of his own plays and the weight room build it.".into());
    };
    let rate = |jobs: &mut dyn Iterator<Item = (jobs::Job, f64)>| {
        (100.0 * jobs.map(|(job, x)| x * jobs::contact(p.position, job)).sum::<f64>()).round()
    };
    let his = rate(&mut log.shares());
    let most = rate(&mut jobs::jobs_at(p.position).iter().copied().zip(jobs::usual(level, p.position).iter().copied()));
    let uses = Uses::read(p);
    let lesson = uses.lesson(skill);
    // Hits come by the snap, whatever a full season at his spot is.
    let own = crate::open_learning::own_job(p.position, level);
    let season = w.results.ledgers.get(&p.id).filter(|l| l.year == w.year).map_or(0.0, |l| f64::from(l.reps) / own);
    let (practice, games) = hits(level);
    let games = games * season / TYPICAL_SNAPS * lesson.games;
    let practice = practice * p.train.landed(Family::Contact) * lesson.practice;
    let from = match () {
        _ if season <= 0.0 => "It all came in practice this season.",
        _ if games > practice => "Games gave him more of it than practice this season.",
        _ => "Practice gave him more of it than games this season.",
    };
    let pull = match uses.times(skill) {
        x if x > 1.1 => 1,
        x if x < 0.9 => -1,
        _ => 0,
    };
    told(pull, format!("{his} hits given or taken per 100 snaps, {most} for most men at his spot. {from}"))
}

/// Monday in the training room, for every team: who came back from a long
/// injury in the last week, and who went down with another big one.
pub(crate) fn training_room(w: &mut World, d: Date) {
    let last_week = |x: Date| x <= d && d < x.add(7);
    let room: Vec<_> = w
        .training
        .healing
        .iter()
        .map(|(&id, h)| (id, h.from.days_to(h.back), last_week(h.back), last_week(h.from)))
        .filter(|&(_, out, back, down)| back && out >= LONG || down && out >= BIG)
        .collect();
    for (id, out, back, down) in room {
        let Some(p) = w.person_at(id).map(|i| &mut w.people[i].player) else { continue };
        let reach = reaches(p.train.age_now());
        if back {
            moves(p, Attr::Toughness, COMEBACK * f64::from(out.min(4 * LONG)) / f64::from(2 * LONG) * reach);
        }
        if down && out >= BIG && p.history.iter().any(|h| h.events.has(DevelopmentEvent::MajorInjury)) {
            moves(p, Attr::Toughness, -BROKEN);
        }
    }
}
