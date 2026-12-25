//! The infractions rule book (lane IF0, `docs/design/infractions.md`, IN1):
//! one table of the rules a person can break at each level, each with the
//! body that enforces it, the era it holds (the day it starts and the day it
//! ends), what it covers, who it binds, its usual weight and what moves a
//! case up. Beside it, the NCAA's process by era, so the hidden history runs
//! its own era's book: major and secondary cases before August 2013, levels
//! after; negotiated resolutions from 2019; the College Sports Commission's
//! desk from July 2025.
//!
//! This lane only states the rules. Nothing in the world reads them yet, so
//! every world plays the same (the acts, knowers, cases and penalties are
//! lanes IF1 to IF9). Every rule carries its source. Where real life leaves a
//! size open it is written "proposed, not confirmed".
//!
//! The three pending real changes Cain added to calendar topic 11's fixed
//! list on 2026-12-09 (items 13 to 15) are named here as `Pending`, on the
//! rules they would change. Their yearly chances come with IF2 and IF5; until
//! then no rule here moves.

use super::Date;

/// Who enforces a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Body {
    /// NCAA enforcement and the Committees on Infractions (college).
    Ncaa,
    /// The College Sports Commission (college, from July 1, 2025): the cap
    /// and third-party deals through NIL Go.
    Commission,
    /// A state's high school association (UIL, CIF, FHSAA, GHSA, NSAA and
    /// the rest); each writes its own rules (IF7 adds them by state).
    Association,
    /// The NFL's league office and the commissioner.
    League,
}

impl Body {
    pub const ALL: [Body; 4] = [Body::Ncaa, Body::Commission, Body::Association, Body::League];

    pub fn name(self) -> &'static str {
        match self {
            Body::Ncaa => "NCAA",
            Body::Commission => "College Sports Commission",
            Body::Association => "State association",
            Body::League => "NFL league office",
        }
    }
}

/// How serious a rule's break usually is, before the case's own facts move
/// it. Each body reads it on its own scale (`grade`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Weight {
    /// Inadvertent, isolated, minimal (the NCAA's Level III).
    Minor,
    /// More than a minimal advantage (Level II).
    Middle,
    /// A serious threat to integrity (Level I).
    Serious,
}

/// The grade a finding carries on its body's scale in its era.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Grade {
    /// NCAA before August 1, 2013.
    Major,
    Secondary,
    /// NCAA from August 1, 2013.
    LevelI,
    LevelII,
    LevelIII,
    /// The Commission's own matter (no levels: warning letters, deals
    /// refused, referrals to the NCAA).
    Commission,
    /// A state association's own ruling.
    State,
    /// A league policy's own ruling.
    Policy,
}

impl Grade {
    pub fn name(self) -> &'static str {
        match self {
            Grade::Major => "major",
            Grade::Secondary => "secondary",
            Grade::LevelI => "Level I",
            Grade::LevelII => "Level II",
            Grade::LevelIII => "Level III",
            Grade::Commission => "Commission matter",
            Grade::State => "association ruling",
            Grade::Policy => "league ruling",
        }
    }
}

/// Who a rule binds: a person or party who can break it and be charged.
pub mod binds {
    pub const SCHOOL: u16 = 1;
    pub const HEAD_COACH: u16 = 1 << 1;
    pub const STAFF: u16 = 1 << 2;
    pub const PLAYER: u16 = 1 << 3;
    pub const RECRUIT: u16 = 1 << 4;
    pub const FAMILY: u16 = 1 << 5;
    pub const BOOSTER: u16 = 1 << 6;
    pub const COLLECTIVE: u16 = 1 << 7;
    pub const AGENT: u16 = 1 << 8;
    pub const CLUB: u16 = 1 << 9;
    pub const OWNER: u16 = 1 << 10;
    pub const EXECUTIVE: u16 = 1 << 11;

    pub const NAMES: [(u16, &str); 12] = [
        (SCHOOL, "school"),
        (HEAD_COACH, "head coach"),
        (STAFF, "staff"),
        (PLAYER, "player"),
        (RECRUIT, "recruit"),
        (FAMILY, "family"),
        (BOOSTER, "booster"),
        (COLLECTIVE, "collective"),
        (AGENT, "agent"),
        (CLUB, "club"),
        (OWNER, "owner"),
        (EXECUTIVE, "executive"),
    ];
}

/// What moves a case's grade or class up (Bylaw 19's aggravating factors,
/// the associations' and the league's own reads of the same facts).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Factor {
    /// Money: dollars paid or gained.
    Money,
    /// Intent: a willful act, not a mistake.
    Intent,
    /// A pattern: many acts, or one that went on.
    Pattern,
    /// A cover-up: lying, hiding records, asking others to.
    CoverUp,
    /// The head coach knew or took part (and, from August 2013, can't rebut
    /// his responsibility).
    HeadCoach,
    /// A repeat case inside a probation (or, before 2013, within five years).
    Repeat,
    /// Several people or players involved.
    Many,
}

impl Factor {
    pub fn name(self) -> &'static str {
        match self {
            Factor::Money => "money",
            Factor::Intent => "intent",
            Factor::Pattern => "a pattern",
            Factor::CoverUp => "a cover-up",
            Factor::HeadCoach => "the head coach involved",
            Factor::Repeat => "a repeat case",
            Factor::Many => "several people",
        }
    }
}

/// A pending real change on calendar topic 11's fixed list (items 13 to 15,
/// Cain 2026-12-09). Each comes through its real process, with a yearly
/// chance set in its lane (proposed, not confirmed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Pending {
    /// 13: the Commission's participation agreement takes effect (all 68
    /// power schools sign): its rulings bind schools, and the worst NIL
    /// breaches can cost a postseason. IF5 sets its chance.
    CommissionAgreement,
    /// 14: an engagement period before each portal window (sent back to the
    /// task force, August 2026): talks with contactable players become legal
    /// in a set window; earlier contact stays a case. IF2 and IF5.
    EngagementPeriod,
    /// 15: the reasonable-person standard for tampering (Proposal 2026-39,
    /// tabled October 2026): tampering charged on circumstantial evidence.
    /// IF2 and IF5.
    ReasonablePerson,
}

impl Pending {
    pub const ALL: [Pending; 3] = [Pending::CommissionAgreement, Pending::EngagementPeriod, Pending::ReasonablePerson];

    /// Its number on calendar topic 11's fixed list.
    pub fn item(self) -> u8 {
        match self {
            Pending::CommissionAgreement => 13,
            Pending::EngagementPeriod => 14,
            Pending::ReasonablePerson => 15,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Pending::CommissionAgreement => "The Commission's participation agreement takes effect",
            Pending::EngagementPeriod => "An engagement period before each portal window",
            Pending::ReasonablePerson => "The reasonable-person standard for tampering",
        }
    }
}

/// A day as (year, month, day), so the table can be a constant.
pub type Day = (i32, u32, u32);

/// Before every year the world plays (its history starts 30 years before
/// 2026): the rule has held as long as the world has.
pub const ALWAYS: Day = (1900, 1, 1);

pub fn day(d: Day) -> Date {
    Date::ymd(d.0, d.1, d.2)
}

/// Every rule in the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum RuleId {
    // --- College: the NCAA ---
    RecruitInducement,
    ExtraBenefit,
    NilInducement,
    AgentBenefits,
    ImpermissibleContact,
    Tampering,
    GhostTransfer,
    StaffLimits,
    CountableHours,
    OffCampusScouting,
    IneligiblePlayer,
    AcademicFraud,
    Betting,
    UnethicalConduct,
    FailureToCooperate,
    HeadCoachResponsibility,
    FailureToMonitor,
    InstitutionalControl,
    // --- College: the Commission ---
    UnclearedDeal,
    CapEvasion,
    // --- High school ---
    UndueInfluence,
    ResidencyFraud,
    HsIneligiblePlayer,
    HsPracticeDates,
    HsFalseReport,
    // --- NFL ---
    NflTampering,
    CapAndContracts,
    NflPracticeLimits,
    GameIntegrity,
    InjuryReport,
    NflGambling,
    PersonalConduct,
    NflFalseAnswer,
}

/// One rule: who enforces it, when it holds, what it covers, who it binds,
/// its usual weight and what moves a case up.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub id: RuleId,
    pub body: Body,
    /// The rule's short name, in plain words.
    pub name: &'static str,
    /// The bylaw, policy or rule it is, where there is one.
    pub cite: &'static str,
    /// What it covers, in plain words.
    pub what: &'static str,
    /// Who can break it (`binds`).
    pub binds: u16,
    /// Its usual weight before a case's facts.
    pub weight: Weight,
    /// What moves a case up.
    pub up: &'static [Factor],
    /// The first day it holds.
    pub from: Day,
    /// The first day it no longer holds (None: still in force).
    pub until: Option<Day>,
    /// The first day it is in force but no longer enforced (the February
    /// 2024 injunction on NIL in recruiting).
    pub unenforced_from: Option<Day>,
    /// The pending changes on calendar topic 11's list that would change it.
    pub pending: &'static [Pending],
    /// What a finding usually costs, in plain words, from the real record.
    pub costs: &'static str,
    /// Where the rule and its sizes come from.
    pub source: &'static str,
}

impl Rule {
    /// Whether the rule holds on a day.
    pub fn in_force(&self, d: Date) -> bool {
        day(self.from) <= d && self.until.is_none_or(|u| d < day(u))
    }

    /// Whether a break on a day can bring a case.
    pub fn enforced(&self, d: Date) -> bool {
        self.in_force(d) && self.unenforced_from.is_none_or(|u| d < day(u))
    }

    pub fn binds(&self, who: u16) -> bool {
        self.binds & who != 0
    }

    /// The parties it binds, in words.
    pub fn bound(&self) -> Vec<&'static str> {
        binds::NAMES.iter().filter(|(b, _)| self.binds & b != 0).map(|(_, n)| *n).collect()
    }

    /// Its usual grade on its body's scale on a day.
    pub fn grade(&self, d: Date) -> Grade {
        grade(self.body, self.weight, d)
    }
}

/// The NCAA's levels, from the 2012 enforcement overhaul (effective August
/// 1, 2013). Before, a case was major or secondary.
pub const LEVELS_FROM: Day = (2013, 8, 1);

/// A weight read on a body's scale in its era. Before the levels a
/// secondary violation was the isolated or inadvertent kind (Level III's
/// ground); everything bigger was major.
pub fn grade(body: Body, weight: Weight, d: Date) -> Grade {
    match body {
        Body::Ncaa if d < day(LEVELS_FROM) => match weight {
            Weight::Minor => Grade::Secondary,
            _ => Grade::Major,
        },
        Body::Ncaa => match weight {
            Weight::Minor => Grade::LevelIII,
            Weight::Middle => Grade::LevelII,
            Weight::Serious => Grade::LevelI,
        },
        Body::Commission => Grade::Commission,
        Body::Association => Grade::State,
        Body::League => Grade::Policy,
    }
}

use Factor::*;
use binds::*;

const NCAA_LEVELS: &str = "NCAA, Division I violation structure and levels (Winter 2023); Bylaw 19";
const NCAA_L3: &str = "NCAA, Standard Penalties for Level III Violations in Division I (updated August 2026)";

/// The rule book: every rule at every level and era. Sources are in the
/// design doc's "How it really works" and in `data/real-world/infractions.json`.
pub const RULES: &[Rule] = &[
    // ------------------------------------------------------------ NCAA
    Rule {
        id: RuleId::RecruitInducement,
        body: Body::Ncaa,
        name: "Paying a recruit",
        cite: "Bylaw 13.2 (offers and inducements)",
        what: "Cash, benefits or a job for a recruit or his family to sign, from the staff or a booster the staff knows of. Since July 2025 the school's own revenue share under the cap is legal pay, and a third party's deal goes through NIL Go; money outside both is still this.",
        binds: SCHOOL | HEAD_COACH | STAFF | BOOSTER | RECRUIT | FAMILY,
        weight: Weight::Serious,
        up: &[Money, Intent, Pattern, HeadCoach, CoverUp, Many],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        // Real: USC 2010; Tennessee 2023, $8 million and 28 scholarships over
        // five years.
        costs: "Level I: probation, a fine, scholarships (or their cost from July 2025), recruiting limits, a show-cause for the staff who paid, and vacated wins when he played.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::ExtraBenefit,
        body: Body::Ncaa,
        name: "Extra benefits",
        cite: "Bylaw 16.11",
        what: "Money, goods or favors for an enrolled player that other students don't get, from the staff or a booster. Selling his own name, gear or awards was this until NIL began on July 1, 2021.",
        binds: SCHOOL | STAFF | BOOSTER | PLAYER,
        weight: Weight::Middle,
        up: &[Money, Intent, Pattern, HeadCoach, CoverUp],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Level III to I by money: he sits games and repays (the reinstatement guidelines, 2023); a pattern brings probation and vacated wins.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::NilInducement,
        body: Body::Ncaa,
        name: "NIL as a recruiting inducement",
        cite: "Interim NIL policy (July 1, 2021) and the May 2022 booster guidance",
        what: "A collective's or booster's NIL deal used to land a recruit or a transfer. Enforcement stopped with the February 23, 2024 injunction; from July 1, 2025 the Commission's rules take its place.",
        binds: SCHOOL | STAFF | BOOSTER | COLLECTIVE | RECRUIT,
        // Both real decisions were Level II whatever the money, the deals'
        // number and whoever set it up (Miami's head coach in 2023, Florida
        // State's assistant in 2024): only a head coach's part hidden by a
        // cover-up moves it to Level I.
        weight: Weight::Middle,
        up: &[HeadCoach, CoverUp],
        from: (2021, 7, 1),
        until: Some((2025, 7, 1)),
        unenforced_from: Some((2024, 2, 23)),
        pending: &[],
        // Real: Florida State 2024 (Level II), two years' probation, the booster
        // cut off three years and the collective one.
        costs: "Level II: about two years' probation, the booster or collective cut off for years, and a suspension and a show-cause for the staff who set it up.",
        source: "NCAA interim NIL policy (2021); Florida State decision (January 2024); the Tennessee and Virginia injunction (February 23, 2024)",
    },
    Rule {
        id: RuleId::AgentBenefits,
        body: Body::Ncaa,
        name: "An agent's money",
        cite: "Bylaw 12.3",
        what: "A player or his family taking money or benefits from an agent for his pro career before his eligibility ends. An agent may represent him for NIL from July 2021.",
        binds: PLAYER | FAMILY | AGENT | STAFF,
        weight: Weight::Middle,
        up: &[Money, Intent, Pattern, HeadCoach],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "He loses his eligibility until reinstated; the games he played can be vacated.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::ImpermissibleContact,
        body: Body::Ncaa,
        name: "Contact outside the calendar",
        cite: "Bylaw 13.1 (contacts, calls, dead and quiet periods)",
        what: "Calls, texts, visits or contact with a recruit before the dates or outside the periods the calendar allows.",
        binds: STAFF | HEAD_COACH | BOOSTER,
        weight: Weight::Minor,
        up: &[Pattern, Intent, HeadCoach, Many],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Level III: the contact counts against his allowed ones (2-for-1, more in football), two weeks without calling him for each call; several become Level II.",
        source: NCAA_L3,
    },
    Rule {
        id: RuleId::Tampering,
        body: Body::Ncaa,
        name: "Tampering",
        cite: "Bylaw 13.1.1.3 (another school's player)",
        what: "Contact with another school's player, directly or through a third party, before he enters the portal (before October 2018, without his school's permission). From January 2026 the Board told enforcement to charge it with significant penalties; from June 2026 players in tampering cases must cooperate.",
        binds: SCHOOL | HEAD_COACH | STAFF | BOOSTER | COLLECTIVE | PLAYER,
        weight: Weight::Middle,
        up: &[Intent, Pattern, HeadCoach, Money, CoverUp],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[Pending::EngagementPeriod, Pending::ReasonablePerson],
        // Real: North Dakota 2026 (Level II), a year's probation, $25,000, a
        // week without calls in January, a one-game suspension and a one-year
        // show-cause for the assistant; the head coach not charged.
        costs: "Level II: about a year's probation, a fine, a stretch without calls in the portal window, fewer official visits, and a suspension and a show-cause for the staff who made contact.",
        source: "North Dakota decision (June 2026); Division I Board report (January 2026)",
    },
    Rule {
        id: RuleId::GhostTransfer,
        body: Body::Ncaa,
        name: "A ghost transfer",
        cite: "Division I Cabinet, ghost transfer rules (2026)",
        what: "A player who enrolls at a new school without entering the portal. It is on the portal's record, so it always comes out.",
        binds: SCHOOL | HEAD_COACH | STAFF | PLAYER,
        weight: Weight::Middle,
        up: &[Pattern],
        from: (2026, 2, 25),
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Automatic: the head coach sits half a season and the school pays 20% of the sport's budget.",
        source: "NCAA, ghost transfer rules adopted by the Division I Cabinet (2026)",
    },
    Rule {
        id: RuleId::StaffLimits,
        body: Body::Ncaa,
        name: "Too many coaches",
        cite: "Bylaw 11.7",
        what: "Staff beyond the countable coaches coaching or recruiting off campus.",
        binds: SCHOOL | HEAD_COACH | STAFF,
        weight: Weight::Minor,
        up: &[Pattern, Intent],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Level III: fewer coaches on the road for twice the days it went on.",
        source: NCAA_L3,
    },
    Rule {
        id: RuleId::CountableHours,
        body: Body::Ncaa,
        name: "Practice past the hours",
        cite: "Bylaw 17 (20 hours a week in season, 8 out of it; CARA)",
        what: "Required athletic activities past the week's hours or outside the season's dates.",
        binds: SCHOOL | HEAD_COACH | STAFF,
        weight: Weight::Minor,
        up: &[Pattern, Intent, HeadCoach, CoverUp],
        from: (1991, 8, 1),
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Level III: the hours given back twice over; a pattern is Level II.",
        source: "NCAA 2024-25 Infractions Annual Report; the 20-hour rule (1991)",
    },
    Rule {
        id: RuleId::OffCampusScouting,
        body: Body::Ncaa,
        name: "Scouting an opponent in person",
        cite: "Bylaw 11.6.1",
        what: "Staff scouting a future opponent's games in person, or using what someone else filmed there.",
        binds: SCHOOL | HEAD_COACH | STAFF,
        weight: Weight::Middle,
        up: &[Intent, Pattern, CoverUp, HeadCoach, Many],
        from: (1994, 8, 1),
        until: None,
        unenforced_from: None,
        pending: &[],
        // Real: Michigan 2025 (Level I with the cover-up), over $20 million with
        // the conversions, official visits down 25%, 14 weeks without calls, the
        // head coach three games, show-causes of 8 and 10 years.
        costs: "Level II, or Level I with a cover-up: heavy fines, fewer official visits, weeks without recruiting calls, games out for the head coach and show-causes of years.",
        source: "Michigan decision (August 2025)",
    },
    Rule {
        id: RuleId::IneligiblePlayer,
        body: Body::Ncaa,
        name: "Playing an ineligible man",
        cite: "Bylaws 12 and 14 (certification, progress, transfers)",
        what: "A player who competes before he is certified, without progress toward a degree, out of eligibility or while sitting out a transfer.",
        binds: SCHOOL | STAFF | PLAYER,
        weight: Weight::Minor,
        up: &[Pattern, Intent, Many],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Level III: $500 a game and $500 a player, up to $5,000 an incident; in a Level I or II case the wins he played in are vacated.",
        source: NCAA_L3,
    },
    Rule {
        id: RuleId::AcademicFraud,
        body: Body::Ncaa,
        name: "Academic fraud",
        cite: "Bylaw 14.02 (academic misconduct)",
        what: "Staff or tutors doing a player's work, changing grades or arranging credit he didn't earn.",
        binds: SCHOOL | STAFF | PLAYER,
        weight: Weight::Serious,
        up: &[Intent, Pattern, Many, CoverUp, HeadCoach],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Level I: vacated wins for every game the men played, probation, show-causes.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::Betting,
        body: Body::Ncaa,
        name: "Betting",
        cite: "Bylaw 10.3",
        what: "A player or staff member betting on a sport the NCAA runs, or passing on inside information. A change letting them bet on pro sports passed in October 2025 and was rescinded in November.",
        binds: STAFF | HEAD_COACH | PLAYER,
        weight: Weight::Serious,
        up: &[Pattern, Money, Intent],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Betting on his own team ends a college career; other bets cost a share of a season by the money (the reinstatement guidelines, 2023).",
        source: "NCAA sports betting reinstatement guidelines (2023); Inside the Infractions Process, 2025",
    },
    Rule {
        id: RuleId::UnethicalConduct,
        body: Body::Ncaa,
        name: "Lying to investigators",
        cite: "Bylaw 10.1",
        what: "False or misleading information to investigators or the school, or asking others to give it.",
        binds: HEAD_COACH | STAFF | PLAYER | BOOSTER,
        weight: Weight::Serious,
        up: &[Intent, HeadCoach],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        // Real: Ohio State's Jim Tressel 2011, a five-year show-cause.
        costs: "Level I on its own: a show-cause of years, and for a head coach usually the job.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::FailureToCooperate,
        body: Body::Ncaa,
        name: "Refusing to cooperate",
        cite: "Bylaw 19.2",
        what: "Refusing an interview or records, or destroying them. From June 2026 players in tampering cases must cooperate too.",
        binds: SCHOOL | HEAD_COACH | STAFF | PLAYER,
        weight: Weight::Serious,
        up: &[CoverUp, HeadCoach],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        // Real: Michigan 2025, where the committee found an "overwhelming"
        // cover-up.
        costs: "Level I: it counts against the school in the whole case, and a show-cause for the man who refused.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::HeadCoachResponsibility,
        body: Body::Ncaa,
        name: "Head coach responsibility",
        cite: "Bylaw 11.1.1.1",
        what: "A head coach is presumed responsible for his staff's violations unless he shows he promoted compliance and watched them.",
        binds: HEAD_COACH,
        weight: Weight::Middle,
        up: &[HeadCoach, Pattern],
        from: LEVELS_FROM,
        until: None,
        unenforced_from: None,
        pending: &[],
        // Real: North Dakota's head coach was not charged in 2026 because he
        // rebutted it.
        costs: "Suspensions for games (and from 2024 the days between them) and a show-cause. A head coach who shows he taught the rules and watched isn't charged.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::FailureToMonitor,
        body: Body::Ncaa,
        name: "Failure to monitor",
        cite: "Bylaw 2.8.1",
        what: "The school didn't watch an area well enough to catch the violations in it.",
        binds: SCHOOL,
        weight: Weight::Middle,
        up: &[Pattern, Many],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Level II: probation and the school's own corrective measures.",
        source: NCAA_LEVELS,
    },
    Rule {
        id: RuleId::InstitutionalControl,
        body: Body::Ncaa,
        name: "Lack of institutional control",
        cite: "Constitution 2.1",
        what: "Violations so wide or long that the school had no real control over its program.",
        binds: SCHOOL,
        weight: Weight::Serious,
        up: &[Pattern, Many, Repeat, HeadCoach],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        // Real: USC 2010, two postseasons and 30 scholarships; SMU 1987, the
        // death penalty.
        costs: "Level I: the biggest cases' penalties, postseasons and scholarships with them; a repeat major case within five years could cost whole seasons.",
        source: NCAA_LEVELS,
    },
    // ------------------------------------------------------- Commission
    Rule {
        id: RuleId::UnclearedDeal,
        body: Body::Commission,
        name: "A deal NIL Go didn't clear",
        cite: "House settlement; NIL Go (opened June 11, 2025); Proposal 2026-63",
        what: "A third-party deal over $600 not cleared through NIL Go, or refused and paid anyway. From August 2026 refusing to give enough information is grounds to refuse the deal.",
        binds: PLAYER | BOOSTER | COLLECTIVE | SCHOOL | AGENT,
        weight: Weight::Middle,
        up: &[Money, Intent, Pattern],
        from: (2025, 7, 1),
        until: None,
        unenforced_from: None,
        pending: &[Pending::CommissionAgreement],
        costs: "He can lose his eligibility; the Commission refers the school to NCAA enforcement. Postseason bans for the worst breaches wait on the participation agreement and NCAA bylaws.",
        source: "College Sports Commission; NCAA Proposal 2026-63",
    },
    Rule {
        id: RuleId::CapEvasion,
        body: Body::Commission,
        name: "Evading the cap",
        cite: "House settlement, the revenue-sharing cap",
        what: "A school paying past its cap, or pay dressed as a third party's NIL deal.",
        binds: SCHOOL | BOOSTER | COLLECTIVE,
        weight: Weight::Serious,
        up: &[Money, Intent, Pattern, CoverUp],
        from: (2025, 7, 1),
        until: None,
        unenforced_from: None,
        pending: &[Pending::CommissionAgreement],
        // Real: several power programs in 2026.
        costs: "Warning letters and investigations; binding penalties wait on the participation agreement.",
        source: "CBS Sports, the Commission's cap evasion investigations (2026); Front Office Sports",
    },
    // ------------------------------------------------------- High school
    Rule {
        id: RuleId::UndueInfluence,
        body: Body::Association,
        name: "Undue influence",
        cite: "Each state's recruiting rule (CIF Bylaw 510, NSAA, UIL and the rest)",
        what: "A coach, volunteer or booster talking a boy into transferring to play, or offering him something to.",
        binds: SCHOOL | HEAD_COACH | STAFF | BOOSTER | FAMILY,
        weight: Weight::Middle,
        up: &[Intent, Pattern, Many, HeadCoach],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "The boy out for part of a season or a whole one, the games he played forfeited, and the coach suspended or fined. The worst cases add probation or a year without the playoffs.",
        source: "NSAA ruling on Millard South (2025); CIF ruling on Turlock (2025)",
    },
    Rule {
        id: RuleId::ResidencyFraud,
        body: Body::Association,
        name: "False residency",
        cite: "Each state's residence and transfer rule",
        what: "A boy listed at an address he doesn't live at, or forms falsified to make him eligible.",
        binds: SCHOOL | HEAD_COACH | STAFF | FAMILY,
        weight: Weight::Serious,
        up: &[Intent, Many, CoverUp],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "The boy out for up to two years and every win he played in forfeited. If the coach knew, he is suspended and the program is on probation.",
        source: "UIL ruling on W.W. Samuell (2025)",
    },
    Rule {
        id: RuleId::HsIneligiblePlayer,
        body: Body::Association,
        name: "Playing an ineligible boy",
        cite: "Each state's eligibility rule",
        what: "A boy who plays while sitting out a transfer, without being enrolled, past his age or semesters, or failing grades.",
        binds: SCHOOL | HEAD_COACH | PLAYER,
        weight: Weight::Middle,
        up: &[Intent, Many, Pattern],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "The games he played forfeited. If the school knew, the coach is suspended and the program can lose the playoffs.",
        source: "FHSAA ruling on The First Academy (2025); WIAA ruling on Roosevelt (2025)",
    },
    Rule {
        id: RuleId::HsPracticeDates,
        body: Body::Association,
        name: "Practice outside the state's dates",
        cite: "Each state's practice calendar and limits",
        what: "Practice before the first allowed day, in pads too soon, or past the week's limits.",
        binds: SCHOOL | HEAD_COACH | STAFF,
        weight: Weight::Minor,
        up: &[Pattern, Intent],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Practices lost and a warning; probation for a repeat.",
        source: "State associations' practice rules",
    },
    Rule {
        id: RuleId::HsFalseReport,
        body: Body::Association,
        name: "Hiding a violation from the association",
        cite: "Each state's duty to report and false information rule (CIF Bylaw 202, UIL Section 27 and the rest)",
        what: "A coach or school that knows of a violation and hides it, or tells the association something false.",
        binds: SCHOOL | HEAD_COACH | STAFF | FAMILY,
        weight: Weight::Serious,
        up: &[Intent, CoverUp, Pattern],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "A heavier ruling than the violation it hid: the coach suspended, sometimes for a year or more, and the program on probation.",
        source: "CIF Bylaw 202; UIL ruling on W.W. Samuell (2025)",
    },
    // ------------------------------------------------------------ NFL
    Rule {
        id: RuleId::NflTampering,
        body: Body::League,
        name: "Tampering",
        cite: "The NFL Anti-Tampering Policy",
        what: "Talking terms with another club's player, coach or executive under contract, with a free agent before the negotiating window (two days before free agency since 2013), or with a college underclassman (or his family) his school hasn't cleared for scouts.",
        binds: CLUB | OWNER | EXECUTIVE | HEAD_COACH | AGENT,
        weight: Weight::Middle,
        up: &[Intent, Pattern, Many, Repeat],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Fines for the club, the general manager and the head coach, and a draft pick: a late one for early talks with a free agent, up to a first-rounder for a man under contract elsewhere.",
        source: "NFL rulings: the Falcons 2024 (a fifth-round pick, $250,000 and the GM $50,000); the Dolphins 2022 (a first and a third, the owner suspended to October and fined $1.5 million)",
    },
    Rule {
        id: RuleId::CapAndContracts,
        body: Body::League,
        name: "The cap and contract filing",
        cite: "The CBA's salary cap rules (from 1994)",
        what: "A payroll accounting error, a side deal not filed, or pay that dodges the cap.",
        binds: CLUB | EXECUTIVE | AGENT,
        weight: Weight::Middle,
        up: &[Intent, Money, Pattern],
        from: (1994, 3, 1),
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "A fine, and a draft pick: a late one for an error in the books, a third-rounder for pay hidden from the cap.",
        source: "NFL rulings: the 49ers 2024 (a fifth-round pick forfeited and a fourth moved back), the Broncos 2002 and 2005 (a third each)",
    },
    Rule {
        id: RuleId::NflPracticeLimits,
        body: Body::League,
        name: "Practice past the CBA's limits",
        cite: "The 2011 CBA (padded practices, offseason contact)",
        what: "Padded practices past the season's 14, or contact in the offseason program.",
        binds: CLUB | HEAD_COACH,
        weight: Weight::Minor,
        up: &[Pattern, Intent],
        from: (2011, 8, 4),
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "A week of offseason practices taken away and fines for the club and the head coach; a second time in a year, also a fourth-round pick.",
        source: "The 2011 CBA, Article 21; the Seahawks 2016, the Jaguars, 49ers and Cowboys 2021",
    },
    Rule {
        id: RuleId::GameIntegrity,
        body: Body::League,
        name: "The integrity of the game",
        cite: "The league's game operations and integrity rules",
        what: "Filming signals, bounties for injuring opponents, tampering with the ball or the equipment, false crowd noise, messages to the sideline during a game.",
        binds: CLUB | HEAD_COACH | STAFF | PLAYER | OWNER,
        weight: Weight::Serious,
        up: &[Intent, Pattern, CoverUp, HeadCoach, Many],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Fines and draft picks up to a first-rounder. Paying for injuries costs two second-rounders and the head coach a long suspension, up to a season.",
        source: "NFL rulings: the Patriots 2007 (a first and $750,000), 2015 (a first and a fourth, the passer four games) and 2020 (a third); the Saints 2012 (the head coach out a season, two second-rounders); the Falcons and Browns 2015",
    },
    Rule {
        id: RuleId::InjuryReport,
        body: Body::League,
        name: "The injury report",
        cite: "The league's injury report policy",
        what: "Listing a player's injury falsely or late.",
        binds: CLUB | HEAD_COACH | STAFF,
        weight: Weight::Minor,
        up: &[Intent, Pattern],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Fines for the club, and for the head coach when it is worse.",
        source: "NFL injury report policy",
    },
    Rule {
        id: RuleId::NflGambling,
        body: Body::League,
        name: "Gambling",
        cite: "The league's gambling policy",
        what: "Betting on NFL games, or on other sports from team facilities; inside information.",
        binds: PLAYER | STAFF | HEAD_COACH | EXECUTIVE,
        weight: Weight::Serious,
        up: &[Pattern, Money],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "A season for betting on NFL games; two games for betting on other sports at the club's building, then six, then a season.",
        source: "NFL ruling on Calvin Ridley (2022, a season); the policy of 29 September 2023",
    },
    Rule {
        id: RuleId::PersonalConduct,
        body: Body::League,
        name: "Personal conduct",
        cite: "The league's personal conduct policy (April 2007)",
        what: "Conduct off the field that the commissioner judges harms the league.",
        binds: PLAYER | HEAD_COACH | STAFF | EXECUTIVE | OWNER,
        weight: Weight::Middle,
        up: &[Pattern, Intent],
        from: (2007, 4, 10),
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "Suspensions by the conduct: six games for domestic violence, one to five for a fight or a weapon.",
        source: "NFL personal conduct policy (2007)",
    },
    Rule {
        id: RuleId::NflFalseAnswer,
        body: Body::League,
        name: "Hiding a violation from the league",
        cite: "The duty to cooperate with the league's investigations (the NFL Constitution and Bylaws; the personal conduct and gambling policies)",
        what: "Telling the league's investigators something false, or refusing to answer them.",
        binds: CLUB | HEAD_COACH | STAFF | EXECUTIVE | PLAYER | OWNER,
        weight: Weight::Serious,
        up: &[Intent, CoverUp, Pattern],
        from: ALWAYS,
        until: None,
        unenforced_from: None,
        pending: &[],
        costs: "A heavier ruling than the violation it hid: the head coach suspended for games, and more picks.",
        source: "NFL rulings: the Saints 2012 (the coaches misled the league's investigators), the Patriots 2015 (failure to cooperate)",
    },
];

/// A rule by its id.
pub fn rule(id: RuleId) -> &'static Rule {
    RULES.iter().find(|r| r.id == id).expect("every id has a rule")
}

/// The rules a body holds on a day.
pub fn in_force(body: Body, d: Date) -> impl Iterator<Item = &'static Rule> {
    RULES.iter().filter(move |r| r.body == body && r.in_force(d))
}

/// How a case runs at the NCAA on a day (`docs/design/infractions.md`, "The
/// process"). Each date is the real one; every field is a fact, not a size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Process {
    /// Level I, II and III (from August 1, 2013), else major and secondary.
    pub levels: bool,
    /// A case can end in a negotiated resolution: facts and penalties
    /// agreed, no appeal, no precedent (Division I from 2019).
    pub negotiated: bool,
    /// The parties pick their path after the notice of allegations; the
    /// selection step ended with Proposal 2026-69 (October 2026).
    pub selection_step: bool,
    /// Penalties come from the guidelines' table by level and class
    /// (aggravated, standard, mitigated), from August 2013.
    pub classes: bool,
    /// A show-cause carries restrictions to a school that hires the man
    /// (January 2024).
    pub show_cause_follows: bool,
    /// A suspension covers the activities between games too (2024).
    pub suspension_between_games: bool,
    /// Exemplary cooperation lifts a postseason ban in most cases (August
    /// 2024).
    pub cooperation_lifts_ban: bool,
    /// Scholarship cuts become a fine of the scholarships' cost, and a
    /// postseason ban a fine of the lost postseason money (the House era,
    /// July 1, 2025).
    pub house_conversions: bool,
    /// The Commission has its own desk for the cap and third-party deals
    /// (July 1, 2025).
    pub commission: bool,
    /// An approved negotiated resolution can guide later ones (Proposal
    /// 2026-71, October 2026).
    pub resolutions_guide: bool,
    /// A neutral administrator settles disputes during an investigation
    /// (Proposal 2026-70, October 2026).
    pub neutral_administrator: bool,
    /// Years before the notice of inquiry a violation can be charged, except
    /// a pattern, a willful act or one still going on.
    pub limit_years: u32,
}

/// The days the process changed. The year and month are real; where a
/// source gives only the month or the year the day is the first of the
/// Division I year or the month (proposed, not confirmed): negotiated
/// resolutions "implemented in Division I in 2019" (the 2023-24 annual
/// report), the Council's January 10 and June 26, 2024 penalty changes,
/// the August 2024 cooperation change, the House settlement's July 1, 2025,
/// and the Division I Cabinet's October 2026 meeting (Proposals 2026-69 to
/// 2026-71).
pub const NEGOTIATED_FROM: Day = (2019, 8, 1);
pub const SHOW_CAUSE_FOLLOWS_FROM: Day = (2024, 1, 10);
pub const SUSPENSION_BETWEEN_FROM: Day = (2024, 6, 26);
pub const COOPERATION_LIFTS_BAN_FROM: Day = (2024, 8, 1);
pub const HOUSE_FROM: Day = (2025, 7, 1);
pub const OCTOBER_2026: Day = (2026, 10, 15);

/// The NCAA's process on a day.
pub fn process(d: Date) -> Process {
    let on = |x: Day| d >= day(x);
    Process {
        levels: on(LEVELS_FROM),
        negotiated: on(NEGOTIATED_FROM),
        selection_step: on(NEGOTIATED_FROM) && !on(OCTOBER_2026),
        classes: on(LEVELS_FROM),
        show_cause_follows: on(SHOW_CAUSE_FOLLOWS_FROM),
        suspension_between_games: on(SUSPENSION_BETWEEN_FROM),
        cooperation_lifts_ban: on(COOPERATION_LIFTS_BAN_FROM),
        house_conversions: on(HOUSE_FROM),
        commission: on(HOUSE_FROM),
        resolutions_guide: on(OCTOBER_2026),
        neutral_administrator: on(OCTOBER_2026),
        limit_years: 4,
    }
}

/// Every day the book or the NCAA's process changes, in order: the eras the
/// hidden history runs through.
pub fn era_days() -> Vec<Day> {
    let mut v: Vec<Day> = RULES
        .iter()
        .flat_map(|r| [Some(r.from), r.until, r.unenforced_from])
        .flatten()
        .chain([
            LEVELS_FROM,
            NEGOTIATED_FROM,
            SHOW_CAUSE_FOLLOWS_FROM,
            SUSPENSION_BETWEEN_FROM,
            COOPERATION_LIFTS_BAN_FROM,
            HOUSE_FROM,
            OCTOBER_2026,
        ])
        .filter(|&x| x != ALWAYS)
        .collect();
    v.sort();
    v.dedup();
    v
}
