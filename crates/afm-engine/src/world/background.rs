//! A player's hidden background (topic 1) and his family as actors (topic 5).
//!
//! Every influence here is noteworthy but never the driving factor: each one
//! nudges odds and adds texture, and personality decides how much it bites.

use crate::attributes::Attr;
use crate::calendar::Date;
use crate::player::Player;
use crate::rng::{Rng, clamp};
use crate::same::Same;

/// Who raised him (1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FamilyStructure {
    TwoParents,
    SingleParent,
    Grandparents,
    Foster,
}

impl FamilyStructure {
    pub fn phrase(self) -> &'static str {
        match self {
            FamilyStructure::TwoParents => "raised by both parents",
            FamilyStructure::SingleParent => "raised by a single parent",
            FamilyStructure::Grandparents => "raised by his grandparents",
            FamilyStructure::Foster => "grew up in foster care",
        }
    }
}

/// Who makes his big football decisions (topic 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Decider {
    Himself,
    Parent,
    Grandparent,
    /// A trainer or mentor close to the family.
    Handler,
}

/// How a parent shows up around his football (topic 5). Scouts pick this up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ParentStyle {
    CalmPrivate,
    LoudAtGames,
    SocialMedia,
    Absent,
}

/// Football bloodline (topic 5): noteworthy, never a driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Bloodline {
    None,
    CollegePlayer,
    NflPlayer,
}

/// What the decider wants from a school. Weights sum to 1.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Wants {
    pub money: f64,
    pub close_to_home: f64,
    pub playing_time: f64,
    pub academics: f64,
    /// Coaching, development and the pro pipeline.
    pub development: f64,
    /// Winning and the brand: titles, the stadium, being on TV.
    pub prestige: f64,
}

impl Wants {
    fn normalized(mut self) -> Wants {
        let s = self.money + self.close_to_home + self.playing_time + self.academics + self.development + self.prestige;
        let s = s.max(1e-9);
        self.money /= s;
        self.close_to_home /= s;
        self.playing_time /= s;
        self.academics /= s;
        self.development /= s;
        self.prestige /= s;
        self
    }

    /// Each want run through `f` with the same want of `other`.
    fn with(&self, other: &Wants, f: impl Fn(f64, f64) -> f64) -> Wants {
        Wants {
            money: f(self.money, other.money),
            close_to_home: f(self.close_to_home, other.close_to_home),
            playing_time: f(self.playing_time, other.playing_time),
            academics: f(self.academics, other.academics),
            development: f(self.development, other.development),
            prestige: f(self.prestige, other.prestige),
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Family {
    pub structure: FamilyStructure,
    pub decider: Decider,
    pub parent_style: ParentStyle,
    pub bloodline: Bloodline,
    /// What the decision weighs: his own priorities and his family's, by
    /// how much their word counts (`word`). What his family wants itself is
    /// `family_wants`.
    pub decider_wants: Wants,
    /// His ambition, 1-20 (hidden): an ambitious kid weighs the best path to
    /// the NFL over money (note 13).
    pub ambition: f64,
    /// The kid's own priorities, which take over once he is free to choose.
    pub own_wants: Wants,
    /// An older brother playing college football: index of his program, if any.
    pub older_brother_at: Option<usize>,
    /// Does he want to follow that brother, or make his own name elsewhere?
    pub follows_brother: bool,
    /// How much his family's word (or the handler's, when one decides)
    /// counts in his decision, 0 to 1. 0 in a file from before families had
    /// wishes of their own: they want what he decides on.
    #[serde(default)]
    pub word: f32,
    /// The program a parent played for or went to school at, which the
    /// family still pulls for (`world::family_say`).
    #[serde(default)]
    pub past: Option<u16>,
}

impl Family {
    /// What his family wants for him, whatever he wants himself: read back
    /// out of what the decision weighs, so it takes no room of its own.
    pub fn family_wants(&self) -> Wants {
        if self.word <= 0.0 {
            return self.decider_wants;
        }
        let k = self.word as f64;
        self.own_wants.with(&self.decider_wants, |own, both| (own + (both - own) / k).max(0.0))
    }

    /// Sets how much his family's word counts; what each side wants stays.
    pub fn set_word(&mut self, word: f64) {
        let theirs = self.family_wants();
        self.settle(&theirs, word);
    }

    fn settle(&mut self, theirs: &Wants, word: f64) {
        self.word = word as f32;
        let k = self.word as f64;
        self.decider_wants = self.own_wants.with(theirs, |own, fam| own + k * (fam - own));
    }

    /// Whether his family has wishes of its own.
    pub fn has_say(&self) -> bool {
        self.word > 0.0
    }
}

/// The six parts of a hidden background (1.1-1.6), plus mental health.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Background {
    /// Household money, 0 (poverty) to 1 (wealthy). Decides trainers, camps, travel ball.
    pub money: f64,
    /// Neighborhood safety, 0 (high crime) to 1 (safe).
    pub safety: f64,
    /// How steady his home is, 0-1. A two-parent home can still be chaotic.
    pub home_stability: f64,
    /// His high school's resources, 0-1 (weight room, staff, film, academic support).
    pub school_resources: f64,
    /// His exposure network, 0-1: coach connections, 7v7, camps. Rebuilt yearly.
    pub exposure_network: f64,
    /// Grade point average, 0-4.
    pub gpa: f64,
    /// Hidden mental health stability, 1-20 (follow-up answer 1).
    pub stability: f64,
    /// Hidden grit, 1-20: incidental hardship effect, read later by the match engine.
    pub grit: f64,
    /// Hidden tendency to fight for yards after contact, 1-20.
    pub yac_tendency: f64,
    /// A coach or mentor who keeps him busy and out of trouble.
    pub mentor: bool,
    /// What weighs on him at home, and since when: it pulls him toward home
    /// while it lasts (`HomeNews::days`), then goes (`folk::life`).
    #[serde(default)]
    pub news: HomeNews,
    #[serde(default)]
    pub news_on: Date,
    /// Life events so far, in plain words, for character reports.
    pub story: Vec<String>,
}

/// The hard news from home a player carries (gap 10, 2026-12-23). One at a
/// time, the one that pulls him home the hardest. Before, recruiting read a
/// "family crisis" off the words of his last story line, whatever its age:
/// a parent's job lost at 14 still pulled him at 21, and nothing but a job
/// or a death ever did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HomeNews {
    #[default]
    None,
    /// A parent lost a job.
    JobLoss,
    /// He lost someone close to him.
    Death,
    /// He is homesick where he is.
    Homesick,
    /// A parent is seriously ill.
    ParentIll,
}

impl HomeNews {
    /// What it adds to how much being near home matters to him (his six
    /// wants sum to 1). A death and a lost job as before; a sick parent the
    /// most, since being there is the point. Proposed, not confirmed.
    pub fn home_pull(self) -> f64 {
        match self {
            HomeNews::None => 0.0,
            HomeNews::JobLoss | HomeNews::Death => 0.15,
            HomeNews::Homesick => 0.2,
            HomeNews::ParentIll => 0.3,
        }
    }

    /// What it adds to his family's need of money. A death and a lost job
    /// as before; an illness costs a home as much. Proposed, not confirmed.
    pub fn need(self) -> f64 {
        match self {
            HomeNews::None | HomeNews::Homesick => 0.0,
            HomeNews::JobLoss | HomeNews::Death | HomeNews::ParentIll => 0.2,
        }
    }

    /// How long it weighs: a year, homesickness a school term and a bit (it
    /// fades over the first semester in the studies). Proposed, not
    /// confirmed.
    pub fn days(self) -> i32 {
        match self {
            HomeNews::Homesick => 180,
            _ => 365,
        }
    }
}

impl Background {
    /// News from home today. What weighs on him already stays when it pulls
    /// him harder.
    pub(crate) fn hear_from_home(&mut self, news: HomeNews, today: Date) {
        if self.news != news && self.news.home_pull() > news.home_pull() && !self.news_over(today) {
            return;
        }
        self.news = news;
        self.news_on = today;
    }

    /// What weighed on him has had its time.
    pub(crate) fn news_over(&self, today: Date) -> bool {
        self.news != HomeNews::None && self.news_on.days_to(today) >= self.news.days()
    }
}

/// Hardship 0-1 from money and safety.
pub fn hardship(bg: &Background) -> f64 {
    clamp(0.6 * (1.0 - bg.money) + 0.4 * (1.0 - bg.safety), 0.0, 1.0)
}

/// Is he "driven": work ethic and competitiveness together, -1 to 1.
pub fn drive(p: &Player) -> f64 {
    clamp((p.personality.work_ethic + p.personality.competitiveness - 20.0) / 14.0, -1.0, 1.0)
}

/// Inputs from the world that shape a new background.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct BackgroundSeed {
    /// The area's typical household money, 0-1.
    pub area_money: f64,
    /// The area's typical safety, 0-1.
    pub area_safety: f64,
    /// His high school's resources, 0-1.
    pub school_resources: f64,
    /// His learning aptitude as a z-score (`Traits::aptitude_z`; 0 for
    /// an average one).
    #[serde(default)]
    pub aptitude: f64,
}

/// GPA points a standard deviation of learning aptitude adds at 14.
pub const GPA_APTITUDE: f64 = 0.23;
/// The rest of his grades' luck at 14 (0.44 before aptitude, 0.39 at
/// aptitude's 0.21).
pub const GPA_LUCK: f64 = 0.375;

pub fn generate_background(seed: BackgroundSeed, rng: &mut Rng) -> (Background, FamilyStructure) {
    let money = clamp(seed.area_money + rng.normal(0.0, 0.18), 0.0, 1.0);
    // Safety follows money but not perfectly: poor towns can be safe, rich cities rough.
    let safety = clamp(0.5 * seed.area_safety + 0.3 * money + 0.2 + rng.normal(0.0, 0.15), 0.0, 1.0);
    let structure = rng.weighted(&[
        (FamilyStructure::TwoParents, 0.45 + 0.25 * money),
        (FamilyStructure::SingleParent, 0.38 - 0.15 * money),
        (FamilyStructure::Grandparents, 0.09),
        (FamilyStructure::Foster, 0.03),
    ]);
    // Foster homes are rarely wealthy households (trial 1 flag 3).
    let money = if structure == FamilyStructure::Foster { clamp(0.55 * money + 0.1, 0.0, 0.7) } else { money };
    let base_stability = match structure {
        FamilyStructure::TwoParents => 0.68,
        FamilyStructure::SingleParent => 0.55,
        FamilyStructure::Grandparents => 0.55,
        FamilyStructure::Foster => 0.35,
    };
    let home_stability = clamp(base_stability + 0.1 * (money - 0.5) + rng.normal(0.0, 0.18), 0.0, 1.0);
    // His grades carry part of his learning aptitude (Cain, 2026-12-04, and
    // about 0.5 on 2026-12-06): 0.23 a standard deviation of aptitude,
    // with the luck cut from 0.44 to 0.375 so the spread of grades stays
    // where it was. That is a correlation of about 0.5, between the
    // observed and the corrected one of intelligence with school grades
    // (Roth et al. 2015: 0.44 and 0.54), so a bright boy at a
    // poor school from an unsteady home can carry a 2.8, and his home,
    // his school and later his work ethic (`gpa_trend`) move the rest
    // (proposed, not confirmed). Growth never reads his grades.
    let gpa = clamp(
        3.05 + 0.5 * (home_stability - 0.5)
            + 0.35 * (seed.school_resources - 0.5)
            + GPA_APTITUDE * seed.aptitude
            + rng.normal(0.0, GPA_LUCK),
        0.8,
        4.0,
    );
    let stability = clamp(10.0 + 3.0 * (home_stability - 0.5) + rng.normal(0.0, 3.2), 1.0, 20.0);
    let bg = Background {
        money,
        safety,
        home_stability,
        school_resources: seed.school_resources,
        exposure_network: 0.0,
        gpa,
        stability,
        grit: 10.0,
        yac_tendency: 10.0,
        mentor: rng.chance(0.12 + 0.1 * (1.0 - money)),
        news: HomeNews::None,
        news_on: Date::default(),
        story: Vec::new(),
    };
    (bg, structure)
}

/// Who played football before him: one father in 25 in college, one in 200
/// in the NFL.
pub(crate) fn bloodline(rng: &mut Rng) -> Bloodline {
    rng.weighted(&[(Bloodline::None, 0.955), (Bloodline::CollegePlayer, 0.04), (Bloodline::NflPlayer, 0.005)])
}

pub fn generate_family(bg: &Background, structure_hint: Option<FamilyStructure>, rng: &mut Rng) -> Family {
    let structure = structure_hint.unwrap_or(if bg.home_stability > 0.6 {
        FamilyStructure::TwoParents
    } else {
        FamilyStructure::SingleParent
    });
    let decider = rng.weighted(&[
        (Decider::Himself, 0.45),
        (
            match structure {
                FamilyStructure::Grandparents => Decider::Grandparent,
                _ => Decider::Parent,
            },
            0.45,
        ),
        (Decider::Handler, 0.06 + 0.06 * (1.0 - bg.money)),
    ]);
    let parent_style = rng.weighted(&[
        (ParentStyle::CalmPrivate, 0.5),
        (ParentStyle::LoudAtGames, 0.2),
        (ParentStyle::SocialMedia, 0.18),
        (ParentStyle::Absent, if structure == FamilyStructure::Foster { 0.5 } else { 0.08 }),
    ]);
    let bloodline = bloodline(rng);
    let own_wants = Wants {
        money: rng.range(0.05, 0.3),
        close_to_home: rng.range(0.03, 0.25),
        playing_time: rng.range(0.1, 0.35),
        academics: rng.range(0.02, 0.2),
        development: rng.range(0.1, 0.35),
        prestige: rng.range(0.1, 0.35),
    }
    .normalized();
    let wishes = rng.next_u32();
    let ambition = clamp(rng.normal(10.0, 3.5), 1.0, 20.0);
    let mut family = Family {
        ambition,
        structure,
        decider,
        parent_style,
        bloodline,
        decider_wants: own_wants,
        own_wants,
        older_brother_at: None,
        follows_brother: rng.chance(0.55),
        word: 0.0,
        past: None,
    };
    if wishes_on() {
        own_wishes(bg, &mut family, wishes);
    } else {
        close_wishes(bg, &mut family, wishes);
    }
    family
}

/// The share of a family's wishes that are its son's too: they live in one
/// house and talk. The rest is drawn from who they are. Sized with
/// `family_split` so that families put another of his offers first about as
/// often as real ones do (36% of college-bound seniors weren't usually in
/// step with their parents on whether a school fit, Zinch, 600 seniors).
const SHARED: f64 = 0.1;
/// How much further a family's first concern stands out from the rest than
/// its circumstances alone would put it: most families have one or two things
/// they judge every school by. Proposed, not confirmed.
const CONCERN: f64 = 1.5;
/// How much a family's word counts, by who decides: himself, a parent or
/// grandparent, a handler. Over every boy it averages under a half: students
/// hold more sway than their parents but not full control (Huntington-Klein,
/// Economic Inquiry 2018), and 76% of seniors say their parents influenced
/// them, 18% that they counted most (Niche). Proposed, not confirmed.
const WORD: [f64; 3] = [0.18, 0.62, 0.5];
/// A parent who isn't around his football says less. Proposed, not confirmed.
const WORD_ABSENT: f64 = 0.15;

/// What a family wants for its son, from who they are and what they live
/// with, and how much their word counts. Each want is its own draw: a
/// household short of money weighs the money, a boy raised by one parent or
/// his grandparents is wanted closer, a steady home holds on to him, one with
/// money (and schooling) weighs the degree, a father who played the road to
/// the league, a loud one his snaps, one who posts about him the name. Next
/// to their sons, parents care more for school and less for a team's name
/// (Broekemier and Seshadri 1999, 395 seniors and their parents). A handler
/// wants the money, then his client in the league. Sizes proposed, not
/// confirmed; on average a deciding family adds what it did before (money,
/// home and school) to its son's wants.
pub(crate) fn own_wishes(bg: &Background, f: &mut Family, seed: u32) {
    let mut r = Rng::new(seed);
    let poor = 1.0 - bg.money;
    let when = |yes: bool, x: f64| if yes { x } else { 0.0 };
    let one = f.structure == FamilyStructure::SingleParent;
    let grand = f.structure == FamilyStructure::Grandparents || f.decider == Decider::Grandparent;
    let absent = f.parent_style == ParentStyle::Absent;
    let handler = f.decider == Decider::Handler;
    let drawn = if handler {
        Wants {
            money: r.range(0.3, 0.7),
            close_to_home: r.range(0.0, 0.06),
            playing_time: r.range(0.05, 0.2),
            academics: r.range(0.0, 0.04),
            development: r.range(0.1, 0.3),
            prestige: r.range(0.05, 0.2),
        }
    } else {
        Wants {
            money: r.range(0.02, 0.14) + poor * r.range(0.0, 0.38),
            close_to_home: 0.36 * r.next().same_powf(1.2)
                + 0.08 * bg.home_stability
                + when(one, 0.03)
                + when(grand, 0.06)
                - when(absent, 0.08),
            playing_time: r.range(0.02, 0.25) + when(f.parent_style == ParentStyle::LoudAtGames, 0.08),
            academics: r.range(0.0, 0.23) + 0.08 * bg.money + when(grand, 0.03),
            development: r.range(0.02, 0.25)
                + match f.bloodline {
                    Bloodline::None => 0.0,
                    Bloodline::CollegePlayer => 0.05,
                    Bloodline::NflPlayer => 0.12,
                },
            prestige: r.range(0.0, 0.26) + when(f.parent_style == ParentStyle::SocialMedia, 0.08),
        }
    };
    let drawn = drawn.with(&drawn, |x, _| x.max(0.0).same_powf(CONCERN)).normalized();
    let theirs = f.own_wants.with(&drawn, |own, fam| SHARED * own + (1.0 - SHARED) * fam);
    let at = match f.decider {
        Decider::Himself => 0,
        Decider::Parent | Decider::Grandparent => 1,
        Decider::Handler => 2,
    };
    let word = WORD[at] * r.range(0.7, 1.3) + if handler { 0.0 } else { 0.2 * (bg.home_stability - 0.6) }
        - when(absent && !handler, WORD_ABSENT);
    f.settle(&theirs, clamp(word, 0.05, 0.95));
}

/// What his family's word counts once he has left a school it chose and
/// decides for himself. Proposed, not confirmed.
pub(crate) const GROWN_WORD: f64 = 0.05;

/// The boy's side of how much his family's word counts: one who takes
/// coaching and holds on to his own people listens, a proud one goes his own
/// way. Proposed, not confirmed: a spread of about 0.05.
pub(crate) fn listens(f: &mut Family, p: &crate::player::Personality) {
    if !f.has_say() {
        return;
    }
    let by = 0.008 * (p.coachability - 10.0) + 0.008 * (p.traits.loyalty as f64 - 10.0)
        - 0.008 * (p.traits.ego as f64 - 10.0);
    f.set_word(clamp(f.word as f64 + by, 0.05, 0.95));
}

/// The measure's switch (`family_split`): `AFM_FAMILY_WISHES=off` draws a
/// family's wishes close to its son's, as they were until 23 December 2026.
pub(crate) fn wishes_on() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("AFM_FAMILY_WISHES").map_or(true, |v| v != "off"));
    *ON
}

fn close_wishes(bg: &Background, f: &mut Family, seed: u32) {
    let mut r = Rng::new(seed);
    let own = f.own_wants;
    f.decider_wants = match f.decider {
        Decider::Himself => own,
        Decider::Parent => Wants {
            money: own.money + 0.25 * (1.0 - bg.money) * r.next(),
            close_to_home: own.close_to_home + 0.2 * r.next(),
            academics: own.academics + 0.1 * r.next(),
            ..own
        }
        .normalized(),
        Decider::Grandparent => Wants {
            close_to_home: own.close_to_home + 0.25 * r.next(),
            academics: own.academics + 0.15 * r.next(),
            ..own
        }
        .normalized(),
        Decider::Handler => Wants { money: own.money + 0.45 * r.next(), ..own }.normalized(),
    };
}

/// Applies the background's small, lasting marks to a new 14-year-old.
///
/// - Hardship incidentally adds grit, a yards-after-contact tendency and a
///   little mental toughness, more so for a driven kid (1.1, 1.8). No nutrition effect.
/// - A fragile kid in hardship loses a little stability instead (1.8).
/// - A kid at a school without resources arrives a bit raw, with a small extra
///   share of untapped upside; a powerhouse kid arrives polished with a little
///   less room left (1.4). Neither is capped.
/// - A football bloodline means a slightly better frame and earlier teaching (topic 5).
pub fn apply_background(p: &mut Player, bg: &mut Background, family: &Family, rng: &mut Rng) {
    let h = hardship(bg);
    let d = drive(p);
    bg.grit = clamp(10.0 + 3.0 * h + 2.0 * d + rng.normal(0.0, 3.0), 1.0, 20.0);
    bg.yac_tendency = clamp(10.0 + 2.0 * h + 1.0 * d + rng.normal(0.0, 3.0), 1.0, 20.0);
    if d > 0.2 {
        // Hardship as fuel: a little extra toughness and hunger.
        p.personality.competitiveness = clamp(p.personality.competitiveness + h * rng.range(0.0, 1.5), 1.0, 20.0);
        let fuel = h * rng.range(0.0, 2.0);
        crate::athlete::move_ceiling(&mut p.ceilings, Attr::Toughness, fuel);
        crate::athlete::move_ceiling(&mut p.ceilings, Attr::Competitiveness, 0.5 * fuel);
    } else if d < -0.2 {
        bg.stability = clamp(bg.stability - h * rng.range(0.0, 2.5), 1.0, 20.0);
    }
    // Untapped upside vs polish. Technical skills are what a weight room, film
    // and staff teach early; the ceiling share is small.
    let raw = 0.5 - bg.school_resources; // +0.5 poorest, -0.5 richest
    for key in Attr::ALL {
        let profile = key.profile();
        if profile.group == crate::attributes::AttributeGroup::Physical {
            continue;
        }
        let room = p.ceilings.get(key) - p.attributes.get(key);
        // Arrives rawer or more polished: up to 6% of the gap.
        p.attributes.set(key, clamp(p.attributes.get(key) - 0.12 * raw * room, 1.0, p.ceilings.get(key)));
        // Hidden upside: up to about 1.5 points either way.
        let d = 3.0 * raw * rng.range(0.3, 1.0);
        crate::athlete::move_ceiling(&mut p.ceilings, key, d);
        p.ceilings.set(key, p.ceilings.get(key).max(1.0));
    }
    match family.bloodline {
        Bloodline::NflPlayer => {
            for key in [Attr::Strength, Attr::Speed, Attr::FootballIq] {
                let up = rng.range(0.0, 2.5);
                crate::athlete::move_ceiling(&mut p.ceilings, key, up);
                // The lower body with the upper (item 4b), no draw of its own.
                if key == Attr::Strength {
                    let l = Attr::LowerBody;
                    p.ceilings.set(l, clamp(p.ceilings.get(l) + up, 1.0, crate::attributes::RATING_BOUND));
                }
            }
            p.attributes.set(
                Attr::FootballIq,
                clamp(p.attributes.get(Attr::FootballIq) + 2.0, 1.0, p.ceilings.get(Attr::FootballIq)),
            );
        }
        Bloodline::CollegePlayer => {
            p.attributes.set(
                Attr::FootballIq,
                clamp(p.attributes.get(Attr::FootballIq) + 1.0, 1.0, p.ceilings.get(Attr::FootballIq)),
            );
        }
        Bloodline::None => {}
    }
    p.original_potential = p.potential();
}

/// The two risk recipes from 1.2, each 0-1. Worth noticing, never decisive.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Risk {
    /// High potential + bad surroundings + a bad family structure.
    pub disaster: f64,
    /// A perfect family and surroundings + low ambition.
    pub complacency: f64,
}

pub fn risk(p: &Player, bg: &Background) -> Risk {
    let gifted = clamp((p.outlook() - 60.0) / 20.0, 0.0, 1.0);
    let rough = (1.0 - bg.safety) * (1.0 - bg.home_stability);
    let mentor = if bg.mentor { 0.5 } else { 1.0 };
    let comfortable = bg.money * bg.safety * bg.home_stability;
    let low_ambition = clamp(-drive(p), 0.0, 1.0);
    Risk { disaster: gifted * rough * mentor, complacency: gifted * comfortable * low_ambition }
}

/// Multiplier on the chance of off-field trouble this year (about 0.7-1.9).
pub fn trouble_multiplier(p: &Player, bg: &Background) -> f64 {
    let r = risk(p, bg);
    let base = 1.0 + 0.55 * (1.0 - bg.safety) * if bg.mentor { 0.4 } else { 1.0 } - 0.25 * bg.home_stability;
    clamp(base * (1.0 + 1.2 * r.disaster) * (1.0 + (10.0 - bg.stability) * 0.03), 0.6, 2.2)
}

/// Background's push on his season situation, about -0.3 to +0.1. Fed into
/// development's `situation`, which nudges growth drive and form.
pub fn situation_push(p: &Player, bg: &Background) -> f64 {
    let r = risk(p, bg);
    -0.35 * r.complacency - 0.25 * r.disaster - (10.0 - bg.stability).max(0.0) * 0.012
        + if bg.mentor { 0.04 } else { 0.0 }
}

/// Chance he walks away from football this year for reasons off the field.
pub fn quit_chance(p: &Player, bg: &Background) -> f64 {
    let love = p.personality.love_of_game;
    clamp(0.004 + (10.0 - bg.stability).max(0.0) * 0.002 + (10.0 - love).max(0.0) * 0.002, 0.0, 0.05)
}

/// A yearly family or life event, "a bit more than rarely" (1.7, topic 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LifeEvent {
    FamilyMove,
    JobLoss,
    NewBaby,
    MentorStepsIn,
    NilChangesFamilyLife,
}

impl LifeEvent {
    pub fn phrase(self) -> &'static str {
        match self {
            LifeEvent::FamilyMove => "his family moved",
            LifeEvent::JobLoss => "a parent lost a job",
            LifeEvent::NewBaby => "a new baby at home",
            LifeEvent::MentorStepsIn => "a mentor stepped into his life",
            LifeEvent::NilChangesFamilyLife => "NIL money changed his family's life",
        }
    }
}

/// Rolls this year's life event, if any, and applies it. Returns it so the
/// world can react (a lost job can pull him toward a school near home).
/// Deaths, illness and the rest come week by week at every level
/// (`folk::life`); the 6.5% a year was theirs too until 2026-12-23, so the
/// others keep the rates they had.
pub fn roll_life_event(bg: &mut Background, age: u32, nil_income: f64, rng: &mut Rng) -> Option<LifeEvent> {
    let nil_line = LifeEvent::NilChangesFamilyLife.phrase();
    // It changes a family's life once (trial 1 flag 4).
    if nil_income > 150_000.0 && bg.money < 0.6 && !bg.story.iter().any(|s| s.contains(nil_line)) && rng.chance(0.5) {
        bg.money = clamp(bg.money + 0.3, 0.0, 1.0);
        bg.stability = clamp(bg.stability + 0.5, 1.0, 20.0);
        bg.story.push(format!("At {age}, {}.", LifeEvent::NilChangesFamilyLife.phrase()));
        return Some(LifeEvent::NilChangesFamilyLife);
    }
    if !rng.chance(0.0565) {
        return None;
    }
    let ev = rng.weighted(&[
        (LifeEvent::FamilyMove, 0.3),
        (LifeEvent::JobLoss, 0.25 + 0.1 * (1.0 - bg.money)),
        (LifeEvent::NewBaby, 0.15),
        (LifeEvent::MentorStepsIn, if bg.mentor { 0.0 } else { 0.15 }),
    ]);
    match ev {
        LifeEvent::FamilyMove => bg.home_stability = clamp(bg.home_stability - 0.05, 0.0, 1.0),
        LifeEvent::JobLoss => {
            bg.money = clamp(bg.money - rng.range(0.1, 0.25), 0.0, 1.0);
            bg.stability = clamp(bg.stability - rng.range(0.5, 2.0), 1.0, 20.0);
        }
        LifeEvent::NewBaby => bg.money = clamp(bg.money - 0.05, 0.0, 1.0),
        LifeEvent::MentorStepsIn => {
            bg.mentor = true;
            bg.stability = clamp(bg.stability + 1.0, 1.0, 20.0);
        }
        LifeEvent::NilChangesFamilyLife => {}
    }
    bg.story.push(format!("At {age}, {}.", ev.phrase()));
    Some(ev)
}

/// Stability slowly recovers toward his baseline: family, a good coach
/// relationship and team staff lift it (follow-up answer 1).
pub fn recover_stability(bg: &mut Background, support: f64) {
    let target = 10.0 + 3.0 * (bg.home_stability - 0.5) + 2.0 * support;
    bg.stability += (target - bg.stability) * 0.15;
    bg.stability = clamp(bg.stability, 1.0, 20.0);
}

/// What a scout can see of his background, sharper with a better scout (1.7).
/// `accuracy` is the scout's judging skill, 1-20.
pub fn character_report(p: &Player, bg: &Background, family: &Family, accuracy: f64, rng: &mut Rng) -> Vec<String> {
    let mut lines = Vec::new();
    let sees = |rng: &mut Rng, difficulty: f64| rng.chance(clamp((accuracy - difficulty) / 10.0 + 0.5, 0.05, 0.98));
    lines.push(format!("Home: {}.", family.structure.phrase()));
    if sees(rng, 6.0) {
        lines.push(
            match bg.money {
                m if m < 0.25 => "Grew up with very little money.",
                m if m < 0.5 => "Working-class household.",
                m if m < 0.8 => "Comfortable household.",
                _ => "Wealthy household.",
            }
            .to_string(),
        );
    }
    if sees(rng, 10.0) && bg.safety < 0.35 {
        lines.push("Comes from a rough neighborhood.".to_string());
    }
    if sees(rng, 8.0) {
        lines.push(
            match family.parent_style {
                ParentStyle::CalmPrivate => "Family is calm and private.",
                ParentStyle::LoudAtGames => "A parent is loud at games.",
                ParentStyle::SocialMedia => "A parent is very active on social media about him.",
                ParentStyle::Absent => "Parents are not around his football.",
            }
            .to_string(),
        );
    }
    if family.decider == Decider::Handler && sees(rng, 12.0) {
        lines.push("A handler close to the family steers his decisions.".to_string());
    }
    if family.bloodline == Bloodline::NflPlayer {
        lines.push("His father played in the NFL.".to_string());
    }
    if sees(rng, 14.0) {
        let s = bg.stability + rng.normal(0.0, (20.0 - accuracy).max(1.0) * 0.25);
        lines.push(
            if s < 7.0 {
                "Staff worry about how he handles setbacks."
            } else if s > 14.0 {
                "Unflappable; handles pressure well."
            } else {
                "Nothing unusual in how he handles pressure."
            }
            .to_string(),
        );
    }
    if sees(rng, 9.0) {
        let r = risk(p, bg);
        if r.disaster > 0.25 {
            lines.push("Big talent in a tough situation: needs structure around him.".to_string());
        }
        if r.complacency > 0.25 {
            lines.push("Everything has come easy; questions about his hunger.".to_string());
        }
    }
    if bg.mentor && sees(rng, 7.0) {
        lines.push("Has a mentor who keeps him on track.".to_string());
    }
    for s in &bg.story {
        if sees(rng, 8.0) {
            lines.push(s.clone());
        }
    }
    lines
}
