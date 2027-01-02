//! Section 6b: training (`docs/design/training.md`). How a practice is
//! built and what each part grows, the week and the year on each level's
//! real rules, the time budget, each player's plan, load and practice
//! injuries, practice reps as battles, and growth landing as the work
//! happens (choice 1, confirmed).
//!
//! How growth lands: the yearly step (`development::develop_season`)
//! still decides a player's year at his checkpoint: ceilings, form,
//! injuries, ageing and how fast he grows. With `defer` it keeps the
//! growth itself back and stores the year's rate here (`Train`). Each week
//! his team's practice lands a share of it, family by family
//! (`land`): the share the level's calendar gives that week, moved by
//! what the week's practice really worked (`plan`, `work`). Shares adding
//! to one give exactly the yearly step's growth, so the default plan of an
//! average staff keeps the calibration (topic 12); a plan moves a young
//! player's year by up to about 15% either way (choice 2). At the next
//! checkpoint whatever the calendar never reached lands (`close_year`) and
//! his season row gets the rating he really ended on.

pub mod across;
pub mod attend;
pub mod days;
pub mod deals;
pub mod hours;
pub mod instruction;
pub mod jobs;
pub mod lived;
pub mod offseason;
pub mod plan;
pub mod practice;
pub mod prep;
pub mod room;
pub mod rules;
pub mod seat;
pub mod sports;
pub mod study;
pub mod testing;
pub mod week;
pub mod word;
pub mod work;

use crate::attributes::{Attr, AttributeGroup, Attributes, Category, MIN_RATING};
use crate::development::{Focus, GrowthCtx, declines, focus_cost, focus_take, grow_share, growth_age_factor};
use crate::player::{Level, Player};
use crate::positions::{Position, overall_for};
use crate::rng::{Rng, clamp};
use crate::same::Same;

/// What a period grows (topic 1): the attribute families of training.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Family {
    /// Strength and balance: the weight room.
    Strength,
    /// Speed, acceleration, agility, flexibility and jumping.
    Speed,
    /// Stamina: conditioning and the volume of practice.
    Conditioning,
    /// The skills of his position, taught in individual and group periods.
    Technique,
    /// Tackling, shedding, anchoring, running through contact, holding the
    /// ball: what only padded, live and thud reps teach.
    Contact,
    /// Kicking, punting and snapping.
    Kicking,
    /// Reading, knowing, deciding: meetings, film, walkthroughs, team reps.
    Mental,
}

pub const FAMILIES: usize = 7;

impl Family {
    pub const ALL: [Family; FAMILIES] = [
        Family::Strength,
        Family::Speed,
        Family::Conditioning,
        Family::Technique,
        Family::Contact,
        Family::Kicking,
        Family::Mental,
    ];
    pub fn name(self) -> &'static str {
        ["strength", "speed", "conditioning", "technique", "contact", "kicking", "mental"][self as usize]
    }
    pub fn label(self) -> &'static str {
        ["Strength", "Speed and movement", "Conditioning", "Technique", "Contact", "Kicking", "Mental"][self as usize]
    }
}

/// The family an attribute grows in.
pub fn family_of(a: Attr) -> Family {
    use Attr::*;
    match a {
        Strength | LowerBody | Balance => Family::Strength,
        Speed | Acceleration | Agility | Flexibility | Jumping => Family::Speed,
        Stamina => Family::Conditioning,
        Tackling | BlockShedding | BallSecurity | LegDrive | Anchor | RunBlocking | PowerRush | Press | Traffic
        | Physicality | Toughness => Family::Contact,
        _ if a.category() == Category::KickingAndSnapping => Family::Kicking,
        _ if a.profile().group == AttributeGroup::Mental => Family::Mental,
        _ => Family::Technique,
    }
}

/// A year's growth rate as the yearly step left it, packed small (every
/// player in the world carries one; memory gate).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GrowthYear {
    /// His age at the checkpoint; 0 when nothing is pending.
    pub age: u8,
    /// Bit 0 high school, 1 college, 2 redshirt year.
    pub flags: u8,
    /// Coaching as it sticks to him: 0.5 + v / 250.
    pub coach: u8,
    /// Playing time and level: v / 200.
    pub snaps: u8,
    /// His mood and his room's: 0.8 + v / 600.
    pub morale: u8,
    /// Strength staff and professionalism: 0.9 + v / 1200.
    pub physical: u8,
    /// The year's form times its injuries: v / 4000.
    pub form: u16,
    /// Coaching as it sticks to his physical attributes (minor bug 302):
    /// 0.5 + v / 250; 0 in an older save, which reads `coach`.
    #[serde(default)]
    pub pcoach: u8,
    /// Growth from results: the form of the skills results test when
    /// results replace the dice (item 14), against the year's `form`, as
    /// 2^((v - 128) / 32) (a byte, so the store stays small: 1/16 to 16
    /// times, steps of 2%). Flags bit 3: snaps land in season; bit 4:
    /// results replace the dice; bits 5-7: the level the year opened at
    /// (`Level as u8`).
    #[serde(default)]
    pub form_tested: u8,
    /// His head coach's Player Development: v / 100, 0 as 1 in an older
    /// save.
    #[serde(default)]
    pub head: u8,
}

/// A player's training store (section 6b, about 34 bytes): the year's
/// growth still landing, how much of each family's year the calendar has
/// reached, growth waiting to land, his running load and his practice
/// grade.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Train {
    pub year: GrowthYear,
    /// The calendar's reach into the year, per family, in 1/10000ths.
    pub covered: [u16; FAMILIES],
    /// Growth earned and not yet landed, per family, in 1/2000ths of a
    /// year (an AI player's growth lands in a few installments a block).
    #[serde(default)]
    pub due: [u8; FAMILIES],
    /// Bloom at the checkpoint in quarter years (development age = age - bloom).
    pub bloom4: i8,
    /// His position at the checkpoint (low four bits): the attributes it
    /// uses grow through the year, the rest settle at the checkpoint. The
    /// high four bits: his minutes a week on his plan's focus last week
    /// (individual practice, topic 5b), 0 never read (the usual 30), else
    /// 5 × (v − 1) minutes, 0 to 70 (a focus lifts no more past 60), so
    /// the store stays small.
    #[serde(default)]
    pub pos: u8,
    /// Load: this week's and the last weeks' (chronic), in tens of units.
    #[serde(default)]
    pub load: [u8; 2],
    /// His practice grade as his coaches see it, 1-100 (0: none yet).
    #[serde(default)]
    pub grade: u8,
    /// The last five weeks' prep words, three bits each, this week's
    /// lowest (update 2, lane 4: `prep`).
    #[serde(default)]
    pub prep: u16,
    /// Rust from a run of poor prep, in tenths of a point: reading and
    /// technique (`prep::record`).
    #[serde(default)]
    pub rust: [u8; 2],
}

fn q(v: f64, lo: f64, scale: f64) -> u8 {
    clamp(((v - lo) * scale).round(), 0.0, 255.0) as u8
}

/// Whether an attribute's growth lands through training: the skills his
/// position uses, and every man's body, since a quarterback and a kicker lift
/// and run with everybody else whatever their rating counts. The other
/// skills (a receiver's tackling) settle at the checkpoint.
pub fn defers(pos: Position, key: Attr) -> bool {
    key.profile().group == AttributeGroup::Physical || crate::positions::weight(pos, key) > 0.0
}

/// A save from when legs grew with technique and a spot that doesn't count
/// a body rating had its whole year paid on 1 August: what this year has paid
/// so far becomes what his weight room, speed work and conditioning have
/// reached by now, so the rest of the year is his to earn, once.
pub(crate) fn body_after_load(p: &mut Player) {
    prep::legs_after_load(p);
    if !p.train.pending() {
        return;
    }
    let g = p.train.ctx(p, None, p.prog.project());
    let dev_age = p.train.development_age();
    let reached = |f: Family| (p.train.landed(f) - f64::from(p.train.due[f as usize]) / 2000.0).max(0.0);
    let (mut attrs, mut ceil) = (p.attributes, p.ceilings);
    for a in Attr::ALL.into_iter().filter(|a| a.profile().group == AttributeGroup::Physical) {
        let paid = match crate::positions::weight(p.train.position(), a) > 0.0 {
            true if a == Attr::LowerBody => reached(Family::Technique),
            true => continue,
            false => 1.0,
        };
        if !deferred(p, a) {
            continue;
        }
        let rate = g.rate(a, growth_age_factor(dev_age, a.profile().growth_window));
        let now = reached(family_of(a));
        if now >= paid {
            grow_share(&mut attrs, &mut ceil, a, rate, now - paid, paid, 0.0);
        } else {
            let gap = crate::development::gap_before(ceil.get(a) - attrs.get(a), rate, paid - now, now);
            attrs.set(a, (ceil.get(a) - gap).max(MIN_RATING));
        }
    }
    p.attributes = attrs;
    p.ceilings = ceil;
}

/// Every man's body year put on the calendar once, in a file from before
/// (`World::train_rev`).
pub(crate) fn after_load(w: &mut crate::world::World) {
    if w.train_rev < crate::world::TRAIN_REV {
        w.people.iter_mut().for_each(|p| body_after_load(&mut p.player));
        w.train_rev = crate::world::TRAIN_REV;
    }
}

impl Train {
    /// The year opened at a checkpoint with growth held back.
    pub(crate) fn open(g: &GrowthCtx, age: u32, development_age: f64, pos: Position, load: [u8; 2]) -> Train {
        let flags = g.hs as u8 | (g.college as u8) << 1 | (g.redshirt as u8) << 2;
        let bloom = age as f64 - development_age;
        Train {
            year: GrowthYear {
                age: age.clamp(1, 255) as u8,
                flags,
                coach: q(g.coaching_boost, 0.5, 250.0),
                snaps: q(g.snaps_mult, 0.0, 200.0),
                morale: q(g.morale_mult, 0.8, 600.0),
                physical: q(g.physical_mult, 0.9, 1200.0),
                form: clamp((g.form * g.growth_multiplier * 4000.0).round(), 0.0, 65535.0) as u16,
                pcoach: q(g.physical_boost, 0.5, 250.0).max(1),
                form_tested: 0,
                head: q(g.head, 0.0, 100.0).max(1),
            },
            covered: [0; FAMILIES],
            due: [0; FAMILIES],
            bloom4: clamp((bloom * 4.0).round(), -127.0, 127.0) as i8,
            pos: pos.index() as u8,
            load,
            grade: 0,
            prep: 0,
            rust: [0, 0],
        }
    }

    /// The minutes a week he spent on his focus last week (the usual 30
    /// before any week was read).
    pub fn focus_minutes(&self) -> f64 {
        match self.pos >> 4 {
            0 => crate::development::USUAL_FOCUS_MINUTES,
            v => 5.0 * (v as f64 - 1.0),
        }
    }

    /// Keeps this week's minutes on his focus.
    pub fn add_focus_minutes(&mut self, minutes: f64) {
        let v = clamp((minutes / 5.0).round() + 1.0, 1.0, 15.0) as u8;
        self.pos = (self.pos & 0x0F) | (v << 4);
    }

    /// The focus minutes' bits alone, to carry them into a new year.
    pub(crate) fn focus_bits(&self) -> u8 {
        self.pos & 0xF0
    }

    pub fn pending(&self) -> bool {
        self.year.age > 0
    }

    /// His age while this year plays (the checkpoint's year has passed).
    pub(crate) fn age_now(&self) -> u32 {
        u32::from(self.year.age) + 1
    }

    /// Growth from results at the year's open: whether his snaps land in
    /// season, whether results replace the dice on the skills they test,
    /// the level, and those skills' form (times the year's injuries).
    pub(crate) fn open_results(&mut self, in_season: bool, replace: bool, level: Level, form_tested: f64) {
        self.year.flags = self.year.flags & 7 | (in_season as u8) << 3 | (replace as u8) << 4 | (level as u8) << 5;
        let form = self.year.form as f64 / 4000.0;
        let ratio = if replace && form > 1e-6 { form_tested / form } else { 1.0 };
        self.year.form_tested = clamp((128.0 + 32.0 * ratio.max(1e-9).same_log2()).round(), 0.0, 255.0) as u8;
    }

    /// His snaps land in the week he plays them this year.
    pub fn reps_in_season(&self) -> bool {
        self.pending() && self.year.flags & 8 != 0
    }

    pub(crate) fn level(&self) -> Level {
        [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL][((self.year.flags >> 5) as usize).min(4)]
    }

    /// The share of each family's year the calendar has reached, 0-1.
    pub fn landed(&self, f: Family) -> f64 {
        self.covered[f as usize] as f64 / 10000.0
    }

    pub fn position(&self) -> Position {
        Position::ALL[((self.pos & 0x0F) as usize).min(Position::ALL.len() - 1)]
    }

    /// Acute against chronic load: above about 1.3 a sudden jump.
    pub fn spike(&self) -> f64 {
        let (a, c) = (self.load[0] as f64, self.load[1] as f64);
        if c < 3.0 { if a > 6.0 { 1.6 } else { 1.0 } } else { a / c }
    }

    /// Takes a week's load (in units; tens stored), the chronic load
    /// following over about four weeks.
    pub fn add_load(&mut self, units: f64) {
        let a = clamp(units / 10.0, 0.0, 255.0);
        let c = 0.75 * self.load[1] as f64 + 0.25 * a;
        self.load = [a.round() as u8, c.round() as u8];
    }

    pub(crate) fn ctx(&self, p: &Player, focus: Option<Focus>, project: Option<Attr>) -> GrowthCtx {
        let y = &self.year;
        let personality = &p.personality;
        let pro_lesson = crate::development::pro_lesson(p, self.position(), self.level(), true);
        GrowthCtx {
            project,
            aptitude: crate::development::aptitude_lean(personality.traits.aptitude),
            level: self.level(),
            pro_lesson,
            feet_lesson: crate::development::feet_lesson(self.position(), pro_lesson),
            spot: self.position(),
            cost_mask: project.map_or(0, |a| crate::progression::cost_mask(self.position(), a)),
            coaching_boost: 0.5 + y.coach as f64 / 250.0,
            physical_boost: 0.5 + if y.pcoach == 0 { y.coach } else { y.pcoach } as f64 / 250.0,
            snaps_mult: y.snaps as f64 / 200.0,
            work_mult: 0.75 + personality.work_ethic * 0.025,
            form: y.form as f64 / 4000.0,
            growth_multiplier: 1.0,
            morale_mult: 0.8 + y.morale as f64 / 600.0,
            physical_mult: 0.9 + y.physical as f64 / 1200.0,
            head: if y.head == 0 { 1.0 } else { y.head as f64 / 100.0 },
            hs: y.flags & 1 != 0,
            college: y.flags & 2 != 0,
            redshirt: y.flags & 4 != 0,
            focus,
            focus_take: focus_take(p.takes_teaching()),
            tested: if y.flags & 16 != 0 { crate::results::tested(self.position(), self.level()) } else { 0 },
            form_tested: y.form as f64 / 4000.0 * ((y.form_tested as f64 - 128.0) / 32.0).same_exp2(),
        }
    }

    pub(crate) fn development_age(&self) -> f64 {
        self.year.age as f64 - self.bloom4 as f64 / 4.0
    }
}

/// Whether an attribute's growth this year lands through training: his
/// checkpoint position uses it, it still grows, and it doesn't decline.
fn deferred(p: &Player, key: Attr) -> bool {
    defers(p.train.position(), key) && grows(p, key)
}

/// Whether work moves an attribute at his age, at his job or not.
fn grows(p: &Player, key: Attr) -> bool {
    // Includes delayed team practice, snap bonuses, projections and year close.
    // A missed assignment is never filled in from a family balance.
    if p.learning.is_some() && crate::open_learning::teachable(key) {
        return false;
    }
    let t = &p.train;
    growth_age_factor(t.development_age(), key.profile().growth_window) > 0.01
        && !declines(t.position(), crate::lasting::years(p), key, t.year.age as f64, p.learning.is_some())
}

/// A cheap normal draw (four uniforms), for the many small installments.
fn quick_normal(rng: &mut Rng) -> f64 {
    (rng.next() + rng.next() + rng.next() + rng.next() - 2.0) * 1.732_050_8
}

/// Lands one installment: `share` of each family's year (shares over a
/// year add to about one; a plan moves them). `focus` is his plan's main
/// focus. The noise comes from its own keyed stream, so nothing else in
/// the world draws differently. Returns the overall gained.
pub fn land(p: &mut Player, share: &[f64; FAMILIES], focus: Option<Focus>, key: u64) -> f64 {
    land_with(p, share, focus, key, &[])
}

/// `land` with work of his own on single ratings, each an extra part of
/// that rating's year (`word::lifts`).
pub(crate) fn land_with(
    p: &mut Player,
    share: &[f64; FAMILIES],
    focus: Option<Focus>,
    key: u64,
    lifts: &[(Attr, f64)],
) -> f64 {
    let done: [f64; FAMILIES] = std::array::from_fn(|f| p.train.landed(Family::ALL[f]) - share[f]);
    land_adjusted(p, share, &done, focus, key, lifts)
}

/// `land` with the share of each family already landed given (`done`).
pub fn land_after(
    p: &mut Player,
    share: &[f64; FAMILIES],
    done: &[f64; FAMILIES],
    focus: Option<Focus>,
    key: u64,
) -> f64 {
    land_adjusted(p, share, done, focus, key, &[])
}

/// An amended lift changes the selected rating's work inside the original
/// landing. It never advances an entire family or creates a second draw.
fn land_adjusted(
    p: &mut Player,
    share: &[f64; FAMILIES],
    done: &[f64; FAMILIES],
    focus: Option<Focus>,
    key: u64,
    lifts: &[(Attr, f64)],
) -> f64 {
    if !p.train.pending() || share.iter().all(|&s| s <= 0.0) && lifts.is_empty() {
        return 0.0;
    }
    let before = p.overall();
    let g = p.train.ctx(p, focus, p.prog.project());
    let dev_age = p.train.development_age();
    let mut rng = Rng::new((key ^ (p.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x7A11) as u32);
    let (mut attrs, mut ceil) = (p.attributes, p.ceilings);
    let mut extra: Vec<(Attr, f64)> = Vec::new();
    for a in Attr::ALL {
        let own: f64 = lifts.iter().filter(|(target, _)| *target == a).map(|(_, extra)| extra).sum();
        let s = share[family_of(a) as usize] + own;
        if s <= 0.0 || !deferred(p, a) {
            continue;
        }
        let af = growth_age_factor(dev_age, a.profile().growth_window);
        let rate = g.rate(a, af);
        let noise = 0.5 * s.sqrt() * quick_normal(&mut rng);
        let d = done[family_of(a) as usize];
        let focused = focus.is_some_and(|f| f.has(a));
        let plain = if focused { focus_extra(&attrs, &ceil, a, g.plain().rate(a, af), s, d, noise) } else { 0.0 };
        grow_share(&mut attrs, &mut ceil, a, rate, s, d, noise);
        if focused {
            extra.push((a, attrs.get(a) - plain));
        }
    }
    // What the focus grew, his other key skills pay for (topic 5b).
    for (a, x) in extra {
        focus_cost(p.position, &p.attributes, &mut attrs, a, x);
    }
    p.attributes = attrs;
    p.ceilings = ceil;
    p.overall() - before
}

/// Lands work on a skill his job doesn't use, such as a corner's run
/// blocking: its year was paid at the checkpoint, so there is no weekly
/// landing for the work to ride on and it moves the rating by itself, by its
/// `part` of a year at the pace and inside the ceiling the year had.
fn alone(p: &Player, (attrs, ceilings): (&mut Attributes, &mut Attributes), a: Attr, part: f64) {
    if grows(p, a) {
        let age_factor = growth_age_factor(p.train.development_age(), a.profile().growth_window);
        grow_share(attrs, ceilings, a, p.train.ctx(p, None, None).rate(a, age_factor), part, 0.0, 0.0);
    }
}

/// Where a focused skill would have landed without the focus (the same
/// share and noise): what the focus added is the rest.
fn focus_extra(
    attrs: &Attributes,
    ceil: &Attributes,
    a: Attr,
    plain_rate: f64,
    share: f64,
    done: f64,
    noise: f64,
) -> f64 {
    let (mut at, mut ce) = (*attrs, *ceil);
    grow_share(&mut at, &mut ce, a, plain_rate, share, done, noise);
    at.get(a)
}

/// Lands what a game's snaps add to the year (growth from results, item
/// 1): with `before` of a starter's season already landed and `share`
/// more, each skill training lands takes the part of its year the rise
/// in the snaps' rate gives (`development::reps_ratio` raised to the
/// skill's experience weight, as the yearly step's snaps). Returns the
/// overall gained. Only a year opened with snaps landing in season. In an
/// open career the snaps add the same part to a year of everyday work, each
/// skill's by how much he uses it (`jobs`).
pub fn reps_land(p: &mut Player, before: f64, share: f64, focus: Option<Focus>) -> f64 {
    if !p.train.reps_in_season() || share <= 0.0 {
        return 0.0;
    }
    let start = p.overall();
    // His plan's focus counts on this part of the year as on the rest.
    let g = p.train.ctx(p, focus, p.prog.project());
    let dev_age = p.train.development_age();
    // A man who plays both ways learns each spot from the snaps he took
    // there.
    let seconds = jobs::Second::read(p);
    let own = 1.0 - seconds.iter().map(|s| s.games).sum::<f64>();
    let ratio = |part: f64, e: f64| {
        let at = |x: f64| crate::development::reps_ratio(x * part).same_powf(e);
        at(before + share) - at(before)
    };
    let (mut attrs, mut ceil) = (p.attributes, p.ceilings);
    let mut gave: Vec<(Attr, f64)> = Vec::new();
    let played = p.learning.map(|_| crate::open_learning::everyday_year(p.position) * g.learning(p.train.age_now()));
    let uses = jobs::Uses::read(p);
    let learns = |a: Attr| crate::open_learning::ripens(a, p.train.age_now()) * g.snaps(a);
    let carried =
        |pos, uses: &jobs::Uses| crate::carry::Carried::read(&p.attributes, pos, f64::from(p.train.age_now()), uses);
    let here = played.map(|_| carried(p.position, &uses));
    for a in Attr::ALL {
        let lesson = played.filter(|_| crate::open_learning::taught_at(p.position, a));
        if lesson.is_none() && !deferred(p, a) {
            continue;
        }
        let extra = ratio(own, a.profile().experience);
        if extra <= 0.0 {
            continue;
        }
        if let Some(year) = lesson {
            let year = year * learns(a) * uses.of(a) * crate::open_learning::stakes(g.level);
            let year = year * here.map_or(1.0, |c| c.lands(a));
            attrs.set(a, crate::open_learning::everyday(attrs.get(a), year * extra, 0.0));
            continue;
        }
        let af = growth_age_factor(dev_age, a.profile().growth_window);
        let rate = g.rate(a, af);
        let done = p.train.landed(family_of(a));
        let focused = focus.is_some_and(|f| f.has(a));
        let plain = if focused { focus_extra(&attrs, &ceil, a, g.plain().rate(a, af), extra, done, 0.0) } else { 0.0 };
        grow_share(&mut attrs, &mut ceil, a, rate, extra, done, 0.0);
        if focused {
            gave.push((a, attrs.get(a) - plain));
        }
    }
    for (a, x) in gave {
        focus_cost(p.position, &p.attributes, &mut attrs, a, x);
    }
    for there in &seconds {
        let year = crate::open_learning::everyday_year(there.pos) * g.learning(p.train.age_now());
        let carried = carried(there.pos, there.uses());
        for (a, lesson) in there.lessons(p.position) {
            let units = year
                * carried.lands(a)
                * learns(a)
                * lesson.games
                * ratio(there.games, a.profile().experience).max(0.0);
            attrs.set(a, crate::open_learning::everyday(attrs.get(a), units, 0.0));
        }
    }
    p.attributes = attrs;
    p.ceilings = ceil;
    p.overall() - start
}

/// Adds the calendar's reach this week to each family (capped at the
/// whole year), and returns the part of `base` still inside the year.
pub fn cover(t: &mut Train, base: &[f64; FAMILIES]) -> [f64; FAMILIES] {
    let mut out = [0.0; FAMILIES];
    for f in 0..FAMILIES {
        let left = (10000 - t.covered[f].min(10000) as i32) as f64 / 10000.0;
        let b = base[f].min(left).max(0.0);
        out[f] = b;
        t.covered[f] = (t.covered[f] as f64 + b * 10000.0).round().min(10000.0) as u16;
    }
    out
}

/// Adds earned growth to what waits to land; true when it should land now
/// (a family has a twelfth of a year waiting).
pub fn owe(t: &mut Train, s: &[f64; FAMILIES]) -> bool {
    let mut full = false;
    for f in 0..FAMILIES {
        let v = t.due[f] as f64 + s[f] * 2000.0;
        if v >= 255.0 {
            full = true;
        }
        t.due[f] = clamp(v.round(), 0.0, 255.0) as u8;
        full |= t.due[f] >= 167;
    }
    full
}

/// Lands what waits, and clears it.
pub fn settle(p: &mut Player, focus: Option<Focus>, key: u64) -> f64 {
    let due = p.train.due.map(|v| v as f64 / 2000.0);
    p.train.due = [0; FAMILIES];
    land(p, &due, focus, key)
}

/// Closes a year at the next checkpoint (topic 12): what waits lands, what
/// the calendar never reached lands now at the staff's default, and his
/// last season row ends on the rating he really reached.
pub fn close_year(p: &mut Player, focus: Option<Focus>) {
    if !p.train.pending() {
        return;
    }
    settle(p, focus, 0xC1);
    let mut rest = [0.0; FAMILIES];
    for (f, r) in rest.iter_mut().enumerate() {
        *r = (1.0 - p.train.covered[f] as f64 / 10000.0).max(0.0);
    }
    let done: [f64; FAMILIES] = std::array::from_fn(|f| p.train.landed(Family::ALL[f]));
    land_after(p, &rest, &done, focus, 0xC105E);
    usual_lessons(p, &rest, focus);
    let (load, prep, rust, focus) = (p.train.load, p.train.prep, p.train.rust, p.train.focus_bits());
    // Whether the year's snaps landed in season (flags bit 3) stays for
    // the next opening: a year that didn't (results off, unsigned at camp,
    // an older save) has its snaps read there instead.
    let year = GrowthYear { flags: p.train.year.flags & 8, ..GrowthYear::default() };
    p.train = Train { load, prep, rust, year, ..Train::default() };
    p.train.pos |= focus;
    let now = p.overall();
    if let Some(h) = p.history.last_mut() {
        h.overall = now;
    }
}

/// An open career's part of a year landed at the default: his lessons and
/// everyday work, and what fades (`instruction::usual_work`).
fn usual_lessons(p: &mut Player, rest: &[f64; FAMILIES], focus: Option<Focus>) {
    if p.learning.is_some() {
        let g = p.train.ctx(p, None, None);
        instruction::usual_work(p, &g, p.train.age_now(), rest, focus);
    }
}

/// The overall he ends the year on if the whole year's growth lands at
/// the default (no noise): the season row's end until the year closes.
pub fn projected_overall(p: &Player) -> f64 {
    let g = p.train.ctx(p, None, p.prog.project());
    let dev_age = p.train.development_age();
    let (mut attrs, mut ceil) = (p.attributes, p.ceilings);
    for a in Attr::ALL {
        if !deferred(p, a) {
            continue;
        }
        let af = growth_age_factor(dev_age, a.profile().growth_window);
        let rate = g.rate(a, af);
        grow_share(&mut attrs, &mut ceil, a, rate, 1.0, 0.0, 0.0);
    }
    if p.learning.is_some() {
        let mut q = p.clone();
        q.attributes = attrs;
        usual_lessons(&mut q, &[1.0; FAMILIES], None);
        attrs = q.attributes;
    }
    overall_for(p.position, &attrs)
}

/// The growth still ahead of him this year, in points of his overall, if
/// the rest of the year lands at the default (a debug and trial read; the
/// game shows only words).
pub fn ahead(p: &Player) -> f64 {
    if !p.train.pending() {
        return 0.0;
    }
    let mut q = p.clone();
    let mut rest = [0.0; FAMILIES];
    for (f, r) in rest.iter_mut().enumerate() {
        *r = (1.0 - q.train.covered[f] as f64 / 10000.0).max(0.0) + q.train.due[f] as f64 / 2000.0;
    }
    let done: [f64; FAMILIES] =
        std::array::from_fn(|f| q.train.landed(Family::ALL[f]) - q.train.due[f] as f64 / 2000.0);
    let before = q.overall();
    land_after(&mut q, &rest, &done, None, 1);
    // What his lessons still have ahead is the calendar's alone: nothing
    // of them waits to land.
    let left = std::array::from_fn(|f| (1.0 - q.train.landed(Family::ALL[f])).max(0.0));
    usual_lessons(&mut q, &left, None);
    q.overall() - before
}

/// His practice grades read as rating points on the depth chart (topic 8):
/// a grade of 60 is average; each 10 points over is about 1.2 rating
/// points, at most 3 either way (proposed, not confirmed).
pub fn impression(t: &Train) -> f64 {
    if t.grade == 0 {
        return 0.0;
    }
    clamp((t.grade as f64 - 60.0) / 10.0 * 1.2, -3.0, 3.0)
}
