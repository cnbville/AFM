//! His own hours (open careers, Cain 2026-12-24): the film at night and the
//! throws after practice, beside everything his team's week holds. They
//! take the place of the standard career's fixed work ethic number in what
//! he learns, because anyone can see them and they change: his drive sets
//! where they start, then his job, the man pushing him or in his way, the
//! men he shares a room with (`room`), his mood, his contract, another sport, summer classes and your talks move them.
//!
//! Twice the typical man's hours teach him 41% more and half of them 29%
//! less (`worth`), which puts about 20% between two typical pros, 30%
//! in college and about 6% in high school (`SHOWS`); at college they count
//! for more in his first years and less in his last (`pays`). The
//! NCAA's 2025 GOALS study has FBS players at 45 hours a week on their
//! sport against the 20 a staff may run, most of the rest games, travel and
//! treatment; Kyler Murray's 2022 contract asked for four hours of film on
//! his own a week. Every size here is proposed, not confirmed.

#[cfg(test)]
mod tests;

use super::across::{self, Across};
use super::room::{Room, Rooms, Side};
use super::rules::Tier;
use super::seat;
use crate::attributes::Attr;
use crate::calendar::Date;
use crate::calendar::text::date_text;
use crate::game::rules::{TRAIT_STEP, trait_norm};
use crate::player::{Level, Personality, Player, Trait};
use crate::positions::{POSITION_COUNT, Position};
use crate::same::Same;
use crate::world::folk::Team;
use crate::world::folk::life::Event;
use crate::world::people::Why;
use crate::world::program::Program;
use crate::world::{Person, Stage, World};
use rayon::prelude::*;
use std::collections::HashMap;

/// A typical man's hours a week by level.
pub fn typical(tier: Tier) -> f64 {
    match tier {
        Tier::High => 3.0,
        Tier::College => 5.0,
        Tier::Pro => 6.0,
    }
}

/// Nobody works more than three times the typical man's hours on his own,
/// and nobody less than a tenth of them.
const MOST: f64 = 3.0;
const LEAST: f64 = 0.1;

/// Hours beside the typical man's, as a logarithm (0 the typical man's
/// own), into what they are worth to what he learns.
pub fn worth(hours: f64) -> f64 {
    (hours.clamp(LEAST.same_ln(), MOST.same_ln()) / 2.0).same_exp()
}

/// How much his own hours count at college, by his age while the year plays
/// (18 or younger to 23 or older; a true freshman's is 19): the power on what
/// they are worth, 1 as they stand. So 1.6 in his first college year, 1.2 in
/// his second, 0.5 in his third and 0.2 after it. A raw freshman has the most
/// to win from extra work, and an old hand has most of what it can give. In
/// high school and in the NFL they count as they stand, and what his games
/// teach him never counts them.
///
/// At 1 every year the hardest workers' edge was paid again each year and
/// never closed: the best 15 men at a spot still gained 3.0 points in their
/// fourth year and 2.5 in their fifth (2.3 and 2.0 in a standard career), so
/// older men filled the first round (`docs/trials/juniors-round-one.md`).
/// The coordinator's pick on the night of 2026-12-31 in Cain's place, his to
/// change: proposed, not confirmed. All 1 takes it back.
const PAYS: [f64; 6] = [1.6, 1.6, 1.2, 0.5, 0.2, 0.2];

/// What his own hours, worth `own` beside the usual man's, add to what he
/// learns at `age` and `level` (`PAYS`). The usual man's stay at 1.
pub fn pays(own: f64, age: u32, level: Level) -> f64 {
    match tier_of(level) {
        Tier::College => own.same_powf(PAYS[(age.clamp(18, 23) - 18) as usize]),
        Tier::High | Tier::Pro => own,
    }
}

/// What a man's own hours are worth to what he learns this year, for his
/// page.
pub fn teaches(p: &Player, own: &Own) -> f64 {
    pays(own.worth(), p.train.age_now(), p.train.level())
}

/// How far his makeup shows in his hours, by `Tier`. A boy lives at home, his
/// school runs his week and his habits are still forming, so what he does on
/// his own says little of the man he'll be. At college nobody wakes him: the
/// hours are his, and that is where the workers pull away. A pro's job
/// brings the lazy ones back toward the rest.
///
/// So the order of a class isn't settled at 14. With the same share in high
/// school as after it, the boys who worked were ahead at 18 and pulled
/// further away every year: 5 of 100 freshmen from the bottom fifth reached
/// the usual senior's level, against 11 in a standard class and 12 with
/// these (whole classes of 250,000, `docs/trials/open-development-risers.md`).
/// People do settle with age: the order of a trait like this one holds less
/// from year to year in the teens than at any age after 25 (Bleidorn et al.,
/// Psychological Bulletin 2022). Sizes proposed, not confirmed.
const SHOWS: [f64; 3] = [0.3, 1.6, 1.0];

/// Where his hours start, beside a man of middling drive: his work ethic,
/// and a little his professionalism, as far as they show where he plays.
pub fn natural(p: &Personality, tier: Tier) -> f64 {
    shows(tier) * drive(p)
}

/// The drive behind it, wherever he plays.
pub(super) fn drive(p: &Personality) -> f64 {
    let ethic = (p.work_ethic - 10.0) / 3.5;
    let habits = (p.traits.get(Trait::Professionalism) - 10.0) / 3.5;
    0.3 * ethic + 0.1 * habits
}

/// How much of what the men beside him do reaches his hours: a high school
/// runs his week for him, so little of it does there.
pub(super) fn reach(tier: Tier) -> f64 {
    shows(tier).min(1.0)
}

fn shows(tier: Tier) -> f64 {
    match tier {
        Tier::High => SHOWS[0],
        Tier::College => SHOWS[1],
        Tier::Pro => SHOWS[2],
    }
}

pub(crate) fn tier_of(level: Level) -> Tier {
    match level {
        Level::HS => Tier::High,
        Level::NFL => Tier::Pro,
        _ => Tier::College,
    }
}

/// The usual man's `natural` at each level, by `Level`.
pub type Usual = [f32; 5];

/// That in a league whose players all grew up in an open career: the ones
/// who worked are the ones who made it, most of all in the pros. A forecast
/// and a year no calendar plays read it; the world's weeks read its own men
/// (`usual`).
pub(crate) const GROWN: Usual = [0.0, 0.25, 0.21, 0.17, 0.48];

/// What a man's own hours are worth at a level by his makeup alone, in a
/// league that grew up this way.
pub(crate) fn usual_worth(p: &Personality, level: Level) -> f64 {
    worth(natural(p, tier_of(level)) - f64::from(GROWN[level as usize]))
}

/// What the hours of the usual man at `now` are worth beside the men at
/// `then`, working as men do there.
pub(crate) fn usual_there(now: Level, then: Level) -> f64 {
    let (from, to) = (tier_of(now), tier_of(then));
    worth(f64::from(GROWN[now as usize]) * shows(to) / shows(from) - f64::from(GROWN[then as usize]))
}

/// What anyone who sees how he works at `now` takes his hours to be worth
/// at `then`: the same habits beside the men there, as far as they show
/// today. A boy's hardly do, so nobody knows who will work at college.
pub(crate) fn foreseen(p: &Personality, now: Level, then: Level) -> f64 {
    let (now, there) = (tier_of(now), tier_of(then));
    worth(natural(p, now) - f64::from(GROWN[then as usize]) * shows(now) / shows(there))
}

/// The usual man's `natural` at each level today. His hours count beside
/// theirs, so a level learns at its own pace whoever makes it there.
pub(crate) fn usual(w: &World) -> Usual {
    let mut sums = [(0.0, 0.0); 5];
    for p in &w.people {
        if let Some(level) = level(p, &w.programs) {
            let (sum, men) = &mut sums[level as usize];
            *sum += natural(&p.player.personality, tier_of(level));
            *men += 1.0;
        }
    }
    std::array::from_fn(|k| if sums[k].1 > 0.0 { (sums[k].0 / sums[k].1) as f32 } else { GROWN[k] })
}

/// The usual man's `natural` at each level as of this week.
fn usual_now(w: &World) -> Usual {
    w.career.as_ref().and_then(|c| c.usual_drive).unwrap_or(GROWN)
}

/// That at this man's level, and what a room does to the usual man there.
pub(super) fn beside(w: &World, p: &Person) -> (f64, f64) {
    let Some(l) = level(p, &w.programs).map(|l| l as usize) else { return (0.0, 0.0) };
    let felt = w.career.as_ref().and_then(|c| c.rooms.as_ref()).map_or(0.0, |r| r.felt[l]);
    (usual_now(w)[l].into(), felt.into())
}

/// The usual man's Competitiveness at each level today: a fighter is one
/// beside the men around him. `trait_norm` is what the men who dress have,
/// so read on it nearly every man behind a starter was short of fire and
/// whole levels let their work go.
pub(crate) fn usual_fire(w: &World) -> Usual {
    let mut sums = [(0.0, 0.0); 5];
    for p in &w.people {
        if let Some(level) = level(p, &w.programs) {
            let (sum, men) = &mut sums[level as usize];
            *sum += p.player.attributes.get(Attr::Competitiveness);
            *men += 1.0;
        }
    }
    std::array::from_fn(|k| if sums[k].1 > 0.0 { (sums[k].0 / sums[k].1) as f32 } else { 0.0 })
}

/// That at this man's level, as of this week.
pub(super) fn fire_beside(w: &World, p: &Person) -> Option<f64> {
    let usual = w.career.as_ref()?.usual_fire?;
    level(p, &w.programs).map(|l| usual[l as usize].into())
}

/// The level a man plays at, by his team.
pub(super) fn level(p: &Person, programs: &[Program]) -> Option<Level> {
    Some(match team(p)? {
        Team::High(_) => Level::HS,
        Team::College(c) => crate::world::division_level(programs[c].division),
        Team::Nfl(_) | Team::Other(_) => Level::NFL,
    })
}

/// His place at his spot: whether he has a job, and how far (rating points)
/// the nearest man is on the other side of the line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub starts: bool,
    pub gap: f32,
    /// That man, by his place in `World::people`; none where nobody else
    /// plays the spot.
    pub rival: Option<u32>,
    /// A younger man has the job.
    pub passed: bool,
    /// How strong the best voice in his room is beside his own, 0 to 1
    /// (`VOICE`), and whose it is.
    pub led: f32,
    pub leader: Option<u32>,
    /// What the men beside him do to his hours (`room`).
    pub room: Room,
    /// What a practice snap teaches him by who is across (`across`).
    pub across: Across,
}

/// The `Trait::Leadership` a room's best voice speaks with at 0 and at 1.
/// A man without a job is heard less.
const VOICE: [f64; 2] = [8.0, 18.0];
const UNHEARD: f64 = 0.8;

impl Spot {
    /// How close the fight for the job is: 1 for an even one.
    pub(super) fn fight(self) -> f64 {
        if self.rival.is_none() { 0.0 } else { (-f64::from(self.gap) / 4.0).same_exp() }
    }
}

/// What moves a man's hours, in the order his page gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cause {
    Drive,
    Job,
    Fight,
    Buried,
    Room,
    Home,
    Mood,
    Contract,
    Sport,
    Study,
    Talk,
}

pub const CAUSES: usize = 11;

impl Cause {
    pub const ALL: [Cause; CAUSES] = [
        Cause::Drive,
        Cause::Job,
        Cause::Fight,
        Cause::Buried,
        Cause::Room,
        Cause::Home,
        Cause::Mood,
        Cause::Contract,
        Cause::Sport,
        Cause::Study,
        Cause::Talk,
    ];
}

/// A man's own hours this week: the typical man's of his level, what moves
/// his, and the extra sessions you set that he really does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    pub typical: f64,
    /// By `Cause`, as logarithms.
    pub parts: [f64; CAUSES],
    /// Extra film and technique in his plan, in hours.
    pub asked: f64,
    /// The sessions he gave you his word on and did last week, in hours
    /// (`word::sworn`).
    pub sworn: f64,
    /// His place at his spot, for the words (`reasons`).
    pub spot: Option<Spot>,
}

impl Own {
    fn beside(&self) -> f64 {
        self.parts.iter().sum::<f64>().clamp(LEAST.same_ln(), MOST.same_ln())
    }

    pub fn hours(&self) -> f64 {
        (self.typical * self.beside().same_exp() + self.asked + self.sworn).min(self.typical * MOST)
    }

    /// What the hours are worth to what he learns, against the typical
    /// man's.
    pub fn worth(&self) -> f64 {
        worth((self.hours() / self.typical).same_ln())
    }

    /// The hours a cause adds or costs him: its share of what all of them
    /// do together, so they add up to his hours beside the typical man's.
    pub fn moved(&self, cause: Cause) -> f64 {
        let all = self.parts.iter().sum::<f64>();
        let per = if all.abs() < 1e-6 { 1.0 } else { (self.beside().same_exp() - 1.0) / all };
        self.typical * self.parts[cause as usize] * per
    }
}

/// Hours in words, to the half hour: "5", "6.5".
pub fn in_words(hours: f64) -> String {
    format!("{}", (hours * 2.0).round() / 2.0)
}

/// A talk moves one of your players' own hours by `by` (a logarithm, open
/// careers): what happened, in words. None for a man whose hours aren't
/// yours to move.
pub fn moved_by_talk(w: &mut World, id: u32, by: f64) -> Option<String> {
    let i = w.person_at(id)?;
    let before = seat::hours_of(w, i)?.hours();
    let today = w.today;
    w.training.urge(id, today, by);
    let after = seat::hours_of(w, i)?.hours();
    let (name, b, a) = (&w.people[i].name, in_words(before), in_words(after));
    Some(if a == b {
        format!("{name}'s own work stays at about {b} hours a week.")
    } else {
        let way = if after > before { "up" } else { "down" };
        format!("{name} will put in about {a} hours a week on his own, {way} from {b}. It wears off over ten weeks.")
    })
}

/// One reason behind a man's own hours: the hours it adds or costs him a
/// week, and what it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Reason {
    pub hours: f64,
    pub words: String,
}

/// Why one of your players' own hours stand where they do beside the
/// typical man's, the biggest reason first. Less than a tenth of an hour
/// isn't worth a word.
pub fn reasons(w: &World, i: usize, own: &Own) -> Vec<Reason> {
    let mut out: Vec<Reason> = Cause::ALL
        .iter()
        .map(|&c| Reason { hours: own.moved(c), words: cause_words(w, i, own, c) })
        .chain([
            Reason { hours: own.asked, words: "The extra sessions in his plan.".into() },
            Reason {
                hours: own.sworn,
                words: "The sessions he gave you his word on, as he did them last week.".into(),
            },
        ])
        .filter(|r| r.hours.abs() >= 0.1)
        .collect();
    out.sort_by(|a, b| b.hours.abs().same_cmp(&a.hours.abs()));
    out
}

fn cause_words(w: &World, i: usize, own: &Own, c: Cause) -> String {
    let p = &w.people[i];
    let (id, more) = (p.player.id, own.parts[c as usize] > 0.0);
    let rival =
        own.spot.and_then(|s| w.people.get(s.rival? as usize)).map_or("the man ahead of him", |r| r.name.as_str());
    match c {
        Cause::Drive if more => "He's driven: film and extra work are part of his day.".into(),
        Cause::Drive => "He does what's asked of him and not much more.".into(),
        Cause::Job => "The job is his, and the work comes with it.".into(),
        Cause::Fight if own.spot.is_some_and(|s| s.starts) => format!("{rival} is pushing him for the job."),
        Cause::Fight => format!("He's close to taking {rival}'s job."),
        Cause::Buried if more => format!("He's a long way behind {rival}, and he can't stand it."),
        Cause::Buried => format!("He's a long way behind {rival}."),
        Cause::Room => super::room::words(w, own.spot.map_or(Room::default(), |s| s.room)),
        Cause::Home => match home_event(w, id, w.today) {
            Some((e, true)) => format!("He {}.", e.words()),
            _ => "Something is going on that he hasn't told you about.".into(),
        },
        Cause::Mood => match Why::from_u8(p.mood_why) {
            Why::Settled if more => "He's in good spirits.".into(),
            Why::Settled => "His mood is down.".into(),
            Why::Coach => "He doesn't trust his head coach.".into(),
            y => format!("He's {}.", y.words()),
        },
        Cause::Contract => super::deals::words(&p.player.personality, more).into(),
        Cause::Sport => match p.sports.now(w.today) {
            Some(s) => format!("It's {} season.", s.name()),
            None => "His other sport is in season.".into(),
        },
        Cause::Study => match super::study::words(w, p) {
            Some(takes) if more => {
                format!("Summer class takes {takes}, but he holds on to his football more than most.")
            }
            Some(takes) => format!("Summer class takes {takes}."),
            None => "He has no summer class: more of the day is his.".into(),
        },
        Cause::Talk => {
            let day = w.training.urged_day(id, w.today).map_or_else(String::new, |d| format!(" on {}", date_text(d)));
            format!("Your talk with him{day} {}.", if more { "pushed him" } else { "put him off it" })
        }
    }
}

/// What his world brings to a man's own hours this week, beside his drive.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Life {
    /// The usual man's `natural` at his level (`usual`).
    pub usual: f64,
    /// What his room does to the usual man there (`Rooms::felt`).
    pub felt: f64,
    /// The usual man's Competitiveness there (`usual_fire`); `None` reads
    /// him beside the men who dress.
    pub fire: Option<f64>,
    pub spot: Option<Spot>,
    /// What goes on at home takes this much (`homes`).
    pub home: f64,
    /// He is in another sport's season.
    pub sport: bool,
    /// What summer classes do to his week beside the usual man's of his level
    /// (`study::Study::of`).
    pub study: f64,
    /// What your last talk about it still does (`SeatTraining::urged`).
    pub talk: f64,
    /// The hours of extra film and technique in his plan that he really
    /// does.
    pub asked: f64,
    /// The hours his word to you gives him (`word::sworn`).
    pub sworn: f64,
}

/// What a long line ahead of a man does to his hours, and what each spread
/// of his Competitiveness moves that: the usual man lets go, one in three or
/// so works more than he would with a job.
const BURIED: f64 = -0.25;
const CHIP: f64 = 0.5;

/// His Competitiveness beside the usual man's of his level, in spreads. It
/// moves with what he goes through (`lived`): a younger man who passes him
/// raises it.
fn fire(p: &Person, tier: Tier, usual: Option<f64>) -> f64 {
    let level = match tier {
        Tier::High => Level::HS,
        Tier::Pro => Level::NFL,
        Tier::College => p.player.train.level(),
    };
    let level = if tier == Tier::College && !level.is_college() { Level::FBS } else { level };
    let a = Attr::Competitiveness;
    let usual = usual.unwrap_or_else(|| trait_norm(level, a));
    ((p.player.attributes.get(a) - usual) / (3.5 * TRAIT_STEP)).clamp(-2.5, 2.5)
}

/// A man's own hours in the week of day `d`, in league year `year` (for his
/// contract).
pub(crate) fn read(p: &Person, tier: Tier, (year, d): (i32, Date), life: Life) -> Own {
    let mut parts = [0.0; CAUSES];
    let mut set = |c: Cause, v: f64| parts[c as usize] = v;
    set(Cause::Drive, natural(&p.player.personality, tier) - life.usual - life.felt);
    if let Some(s) = life.spot {
        // The job brings the work with it; a man close behind or just ahead
        // brings more. A man far from the field lets it go, unless he is one
        // who can't stand sitting there.
        set(Cause::Job, if s.starts { 0.1 } else { 0.0 });
        set(Cause::Fight, 0.2 * s.fight());
        set(Cause::Room, s.room.moves());
        if !s.starts {
            let far = 1.0 - (-f64::from(s.gap) / 10.0).same_exp();
            set(Cause::Buried, far * (BURIED + CHIP * fire(p, tier, life.fire)));
        }
    }
    set(Cause::Home, life.home);
    set(Cause::Mood, 0.25 * f64::from(p.mood.clamp(-1.0, 1.0)));
    set(Cause::Contract, super::deals::moves(p, year, d));
    if life.sport {
        set(Cause::Sport, -0.35);
    }
    set(Cause::Study, life.study);
    set(Cause::Talk, life.talk);
    Own { typical: typical(tier), parts, asked: life.asked, sworn: life.sworn, spot: life.spot }
}

/// Every player's own hours as the world stands today, by `World::people`:
/// what his makeup, his spot, his home, his mood and his contract bring,
/// without your talks, his plan or another sport (`open_check` reads it).
pub fn everyone(w: &World) -> Vec<Option<Own>> {
    let (homes, usual, fire) = (homes(w, w.today), usual(w), usual_fire(w));
    let (spots, rooms) = spots(w, usual);
    let study = super::study::Study::read(w, w.today);
    let one = |(i, p): (usize, &Person)| {
        let level = level(p, &w.programs)?;
        let tier = tier_of(level);
        let home = homes.get(&p.player.id).copied().unwrap_or(0.0);
        let (usual, fire) = (usual[level as usize].into(), Some(fire[level as usize].into()));
        let felt = rooms.felt[level as usize].into();
        let study = study.of(p, &w.programs);
        let life = Life { usual, felt, fire, spot: spots[i], home, study, ..Default::default() };
        Some(read(p, tier, (w.year, w.today), life))
    };
    w.people.par_iter().enumerate().map(one).collect()
}

/// How long something at home takes hours from him, in days.
const HOME_DAYS: f64 = 90.0;

/// What a life event takes from his own hours the week it happens.
fn takes(e: Event) -> f64 {
    match e {
        Event::ParentIll | Event::Death | Event::Divorce => 0.3,
        Event::Birth => 0.2,
        Event::Homesick | Event::MoneyTrouble => 0.15,
        Event::Wedding | Event::Community | Event::Graduation => 0.0,
    }
}

/// What goes on at home on day `d`: the event that takes the most from each
/// man's own hours, less every week, by his id.
pub(crate) fn homes(w: &World, d: Date) -> HashMap<u32, f64> {
    let mut out: HashMap<u32, f64> = HashMap::new();
    for h in &w.folk.life.events {
        let since = f64::from(h.date.days_to(d));
        let cost = takes(h.event) * (1.0 - since / HOME_DAYS);
        if since >= 0.0 && cost > 0.0 {
            let least = out.entry(h.id).or_default();
            *least = least.min(-cost);
        }
    }
    out
}

/// `homes` for one man.
pub(crate) fn home_of(w: &World, id: u32, d: Date) -> f64 {
    w.folk.life.events.iter().filter(|h| h.id == id).fold(0.0, |least: f64, h| {
        let since = f64::from(h.date.days_to(d));
        if since < 0.0 { least } else { least.min(-takes(h.event) * (1.0 - since / HOME_DAYS)) }
    })
}

/// The event `homes` reads for one man, and whether you know of it.
pub fn home_event(w: &World, id: u32, d: Date) -> Option<(Event, bool)> {
    let cost =
        |h: &crate::world::folk::life::Happening| takes(h.event) * (1.0 - f64::from(h.date.days_to(d)) / HOME_DAYS);
    let mut mine: Vec<_> = w.folk.life.events.iter().filter(|h| h.id == id && h.date <= d && cost(h) > 0.0).collect();
    mine.sort_by(|a, b| cost(b).same_cmp(&cost(a)));
    mine.first().map(|h| (h.event, h.told))
}

/// The team a man plays for.
pub(super) fn team(p: &Person) -> Option<Team> {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Some(Team::High(p.hs)),
        Stage::College => Some(Team::College(p.college?)),
        Stage::Pro => Some(Team::Nfl(p.pro.as_ref()?.team?)),
        _ => None,
    }
}

/// A team's kind (0 a high school, 1 a program, 2 a club) and its place in
/// the world.
pub(super) fn place(t: Team) -> (u32, usize) {
    match t {
        Team::High(k) => (0, k),
        Team::College(k) => (1, k),
        Team::Nfl(k) | Team::Other(k) => (2, k),
    }
}

/// A man in his team's line at a spot: the team and spot, his rating there
/// and his place in `World::people`.
pub(super) type Row = (u64, f64, u32);

fn row(w: &World, i: usize) -> Option<Row> {
    let p = &w.people[i];
    let (kind, unit) = place(team(p)?);
    let key = (u64::from(kind) << 32 | unit as u64) * POSITION_COUNT as u64 + p.player.position.index() as u64;
    Some((key, p.player.overall(), i as u32))
}

/// The spot a line is at.
pub(super) fn spot_of(m: &Row) -> Position {
    Position::ALL[(m.0 % POSITION_COUNT as u64) as usize]
}

/// And its team.
pub(super) fn team_of(m: &Row) -> u64 {
    m.0 / POSITION_COUNT as u64
}

/// Lines every spot up as its coaches do, by rating.
fn sort(rows: &mut [Row]) {
    rows.par_sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.same_cmp(&a.1)).then(a.2.cmp(&b.2)));
}

/// Gives each man of whole teams his place in his line (`rows` in order),
/// beside the usual man's `natural` and the rooms of each level.
fn line_up(w: &World, rows: &[Row], usual: Usual, felt: &Rooms, mut give: impl FnMut(usize, Spot)) {
    let man = |m: &Row| &w.people[m.2 as usize].player;
    for team in rows.chunk_by(|a, b| team_of(a) == team_of(b)) {
        // Who each man works against, from the same rooms.
        let level = level(&w.people[team[0].2 as usize], &w.programs).unwrap_or(Level::NFL);
        let rooms = across::Rooms::read(level, team.iter().map(|m| (spot_of(m), m.1)));
        let side = Side::read(level, team);
        let drive = f64::from(usual[level as usize]) / shows(tier_of(level));
        for men in team.chunk_by(|a, b| a.0 == b.0) {
            let spot = spot_of(&men[0]);
            let beside = felt.of(w, drive, level, side, men);
            let jobs = crate::league::depth_slots(spot).starters;
            // The two strongest voices in the room: the first one hears the
            // other.
            let mut voices = [None::<(f64, u32)>; 2];
            for (k, m) in men.iter().enumerate() {
                let voice = man(m).personality.traits.get(Trait::Leadership) * if k < jobs { 1.0 } else { UNHEARD };
                if voices[0].is_none_or(|v| voice > v.0) {
                    voices = [Some((voice, m.2)), voices[0]];
                } else if voices[1].is_none_or(|v| voice > v.0) {
                    voices[1] = Some((voice, m.2));
                }
            }
            for (k, m) in men.iter().enumerate() {
                let starts = k < jobs;
                let other = if starts { men.get(jobs) } else { men.get(jobs - 1) };
                let gap = other.map_or(0.0, |o| (m.1 - o.1).abs()) as f32;
                let passed = !starts && other.is_some_and(|o| man(o).age < man(m).age);
                let leader = voices.into_iter().flatten().find(|v| v.1 != m.2);
                let led = leader.map_or(0.5, |v| ((v.0 - VOICE[0]) / (VOICE[1] - VOICE[0])).clamp(0.0, 1.0)) as f32;
                let (rival, leader) = (other.map(|o| o.2), leader.map(|v| v.1));
                let (across, room) = (rooms.man(spot, k, m.1), beside[k]);
                give(m.2 as usize, Spot { starts, gap, rival, passed, led, leader, room, across });
            }
        }
    }
}

/// Every man's place at his spot, by `World::people`, and the rooms of every
/// level, beside the usual man's `natural` there.
pub(crate) fn spots(w: &World, usual: Usual) -> (Vec<Option<Spot>>, Rooms) {
    let mut rows: Vec<Row> = (0..w.people.len()).into_par_iter().filter_map(|i| row(w, i)).collect();
    sort(&mut rows);
    let mut rooms = Rooms::read(w, &rows);
    let mut out = vec![None; w.people.len()];
    let mut sums = [(0.0, 0.0); 5];
    line_up(w, &rows, usual, &rooms, |i, s| {
        if let Some(l) = level(&w.people[i], &w.programs) {
            let (sum, men) = &mut sums[l as usize];
            *sum += s.room.moves();
            *men += 1.0;
        }
        out[i] = Some(s);
    });
    rooms.felt = sums.map(|(sum, men)| if men > 0.0 { (sum / men) as f32 } else { 0.0 });
    (out, rooms)
}

/// The places of one team's men, beside the rest as of this week.
pub(crate) fn team_spots(w: &World, roster: &[usize]) -> HashMap<usize, Spot> {
    let mut out = HashMap::with_capacity(roster.len());
    let mut rows: Vec<Row> = roster.iter().filter_map(|&i| row(w, i)).collect();
    sort(&mut rows);
    let none = Rooms::default();
    let rooms = w.career.as_ref().and_then(|c| c.rooms.as_ref()).unwrap_or(&none);
    line_up(w, &rows, usual_now(w), rooms, |i, s| {
        out.insert(i, s);
    });
    out
}
