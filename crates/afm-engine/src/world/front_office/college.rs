//! Your college desk (lane 10): the recruiting board, scholarship offers,
//! visits, the transfer portal and NIL, made by you through the recruiting
//! code every AI staff runs on.
//!
//! How it plugs in (first playable topic 6: where you choose, the AI's
//! choice for your team is skipped):
//! - **Board.** Your board holds the recruits you follow, in your order.
//!   On each commitment wave and signing day the matching offers down your
//!   board instead of your staff's: commitments first, then your order.
//!   Each recruit weighs your offer by the same appeal, relationship and
//!   room as any AI offer, and holds the best one. Your staff takes no yes
//!   past the NCAA's signee cap or the roster limit, and goes past its plan
//!   at a position only for a better man; you can take any ready recruit's
//!   yourself (Force Sign, `take_yes`). Where `fill_board` is on, your
//!   recruiting coordinator offers down his own board at a position whose
//!   spots your offers don't cover, and says so.
//! - **Visits.** Your program hosts only the visits you set: official
//!   visits on the NCAA's days (seniors from September 1, juniors April 1
//!   to June 30 from 2018, never in a dead period, five a recruit, the fall
//!   ones on home weekends), unofficial ones on any day but a dead period,
//!   the head coach's home visit in a contact period, and drop-ins at his
//!   practice in evaluation weeks. A recruit says yes or no when you ask,
//!   by what he thinks of you against the others recruiting him.
//! - **Portal.** Your program wants only the entrants you offer; each one
//!   weighs your offer with the same wants, room and money as any other.
//!   Before the winter window you can sit down with your own players (your
//!   relationships rating sways them, as an AI head coach's sways his), and
//!   reach out quietly to a player elsewhere (tampering: never punished,
//!   but it can leak).
//! - **NIL.** Every NIL dollar is yours (Cain 2026-11-07): from July 2021
//!   the collective's money, and from July 2025 both pots, the school's
//!   revenue share and the collective's deals (NIL Go reviews those). A
//!   recruit you name numbers for weighs them (minor bug 59), and so does a
//!   portal entrant you offer (minor bug 76); on July 1 your roster is paid
//!   your deals, which stand from year to year. There is no staff duty.
//!
//! A duty handed to your staff runs exactly as the AI's. The desk keeps
//! person ids (people move when the world compacts each year).

use crate::calendar::date_text;
use crate::same::Same;
use crate::text::upper_first;
use std::collections::HashMap;

use super::{Duty, Owner, dollars, indices, key, note, tell};
use crate::calendar::{Date, Event, Kind, Level, Loudness, Period, Weekday, recruiting_period};
use crate::positions::Position;
use crate::world::program::Admit;
use crate::world::recruiting::{self as rec, recruiting_stars};
use crate::world::{Stage, Visit, World, counts, data::Division, ncaa};

/// How near a school feels and the miles from his home to it, as his own
/// choice reads them: the screens show the same.
pub use crate::world::recruiting::{closeness, miles_to_campus};

/// Who put a recruit on your board or made his offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Source {
    #[default]
    You,
    /// Your recruiting coordinator, filling a spot you left him.
    Coordinator,
    /// Already recruited by the staff before you took the job or the duty.
    Inherited,
}

/// Where a recruit stands with you, as the desk last saw it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Standing {
    #[default]
    Open,
    CommittedHere,
    SignedHere,
    CommittedElsewhere,
    SignedElsewhere,
    /// On campus with you.
    Enrolled,
    /// Enrolled elsewhere, or out of football.
    Gone,
}

/// One recruit on your board.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Target {
    pub id: u32,
    pub added: Date,
    pub by: Source,
    /// The day your scholarship offer went out, if it has.
    pub offered: Option<Date>,
    /// The day you pulled it.
    pub pulled: Option<Date>,
    /// The head coach's own target: he gives this recruit his time.
    pub priority: bool,
    /// Your NIL promise a year in dollars (in two pots the school's revenue
    /// share); None with `nil_coll` None too is none (the scholarship alone),
    /// whoever holds the board (Cain 2026-11-08).
    pub nil: Option<f64>,
    /// Your collective deal for him a year in two pots (B18): yours to set
    /// as the revenue share is (Cain 2026-11-07); NIL Go reviews it.
    #[serde(default)]
    pub nil_coll: Option<f64>,
    /// The years your NIL promise is guaranteed for (the new NIL scheme,
    /// item 12): 2-4 a multi-year deal, 0 or 1 one year at a time.
    #[serde(default)]
    pub years: u8,
    /// Your coordinator's reason, when he made the offer.
    #[serde(default)]
    pub why: Option<String>,
    #[serde(default)]
    pub seen: Standing,
}

/// A kind of visit you can set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VisitKind {
    Official,
    Unofficial,
    Home,
    DropIn,
}

impl VisitKind {
    pub const ALL: [VisitKind; 4] = [VisitKind::Official, VisitKind::Unofficial, VisitKind::Home, VisitKind::DropIn];
    pub fn key(self) -> &'static str {
        match self {
            VisitKind::Official => "official",
            VisitKind::Unofficial => "unofficial",
            VisitKind::Home => "home",
            VisitKind::DropIn => "drop_in",
        }
    }
    pub fn from_key(k: &str) -> Option<VisitKind> {
        VisitKind::ALL.into_iter().find(|v| v.key() == k)
    }
    pub fn name(self) -> &'static str {
        match self {
            VisitKind::Official => "Official visit",
            VisitKind::Unofficial => "Unofficial visit",
            VisitKind::Home => "Home visit",
            VisitKind::DropIn => "Drop-in at practice",
        }
    }
    fn visit(self) -> Visit {
        match self {
            VisitKind::Official => Visit::Official,
            VisitKind::Unofficial => Visit::Unofficial,
            VisitKind::Home => Visit::Home,
            VisitKind::DropIn => Visit::DropIn,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum VisitState {
    /// Set and accepted: it happens on its day.
    Set,
    Done,
    /// He said no when you asked.
    Declined,
    /// It didn't happen (he signed elsewhere, the rules closed it, you cancelled).
    Off,
}

/// A visit you set.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub id: u32,
    pub kind: VisitKind,
    pub date: Date,
    pub state: VisitState,
    /// His answer, or what happened, in words.
    pub note: String,
}

/// A transfer you chase.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PortalTarget {
    pub id: u32,
    pub added: Date,
    pub offered: Option<Date>,
    /// Your NIL number a year (in two pots the school's revenue share);
    /// None with `nil_coll` None too is no money, the place alone.
    pub nil: Option<f64>,
    /// Your collective deal for him a year in two pots (B18); NIL Go
    /// reviews it.
    #[serde(default)]
    pub nil_coll: Option<f64>,
    /// The years your NIL offer is guaranteed for (item 12): 2-4 a
    /// multi-year deal, 0 or 1 one year.
    #[serde(default)]
    pub years: u8,
    /// A quiet word before he entered (tampering), and whether it leaked.
    pub contacted: Option<Date>,
    pub leaked: bool,
    /// The program he played for when you added him.
    pub from: usize,
    /// Already told about his decision.
    pub settled: bool,
    /// Your talks with him while he shops (portal recruiting): the latest
    /// call, home visit and campus talk, each with its pull.
    #[serde(default)]
    pub talks: Vec<PortalTalk>,
    /// Your visits with him: a campus visit, a home visit.
    #[serde(default)]
    pub visits: Vec<Plan>,
    /// How your campus felt to him on his visit, in appeal points.
    #[serde(default)]
    pub feel: Option<f32>,
    /// Your promise of a role (0 a starting job, 1 a real role) and its day.
    #[serde(default)]
    pub promise: Option<(u8, Date)>,
    /// The day he told you yes: your offer cleared his bar.
    #[serde(default)]
    pub committed: Option<Date>,
    /// The day you last called him.
    #[serde(default)]
    pub called: Option<Date>,
    /// Your case with him (talk facts lane L5, `folk::case`): the best
    /// point made in each group across your calls and visits, under one
    /// cap. It replaces the pull of `talks`, which a save from before it
    /// still reads.
    #[serde(default, skip_serializing_if = "crate::world::folk::case::Case::is_empty")]
    pub case: crate::world::folk::case::Case,
    /// Where you stood in his race the last time your desk read it
    /// (`portal::stand`), kept for the why when he picks someone else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stand: Option<Stand>,
    /// You took him past a full roster ("Force Sign", `portal::take_yes`):
    /// your offer counts as a place he has.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub forced: bool,
    /// The day your staff told you he is ready to be closed (`portal::day`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closing: Option<Date>,
}

/// Where you stand with a transfer, reason by reason (Cain 2026-11-14:
/// "agree on all"): his top schools and yours as his decision weighs each
/// today. The true parts stay here; the screens show them only through
/// your staff's read (facts, ranges, who wins each row).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stand {
    pub date: Date,
    /// How many programs are after him.
    pub schools: u16,
    /// His top three besides you, then yours, each with its place.
    pub rows: Vec<StandRow>,
}

/// One program in [`Stand`].
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StandRow {
    pub program: usize,
    /// Its place in his race, from 1.
    pub place: u16,
    /// The money he weighs from it a year.
    pub nil: f32,
    /// The role he'd have there.
    pub role: crate::player::PlayingTime,
    /// The seven reasons in appeal points (close to home, the job, money,
    /// development, winning and the name, academics, the rest); they add up
    /// to what the program means to him.
    pub parts: [f32; 7],
    /// The day he took his finalist's visit there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hosted: Option<Date>,
}

/// One of your talks with a transfer: where (0 on the phone, 1 at his
/// home, 2 on your campus), its pull on him in appeal points and what you
/// sold.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PortalTalk {
    pub date: Date,
    pub at: u8,
    pub lean: f32,
    pub pitch: String,
}

/// A sit-down with one of your own players before the winter window.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Talk {
    pub id: u32,
    pub date: Date,
    /// What it does to his lean at the window (1.0 no change).
    pub factor: f64,
    pub answer: String,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CollegeDesk {
    /// Your board was set up from your staff's work when you took over.
    pub seeded: bool,
    /// The program the desk belongs to (a new job starts a new desk).
    pub program: Option<usize>,
    pub board: Vec<Target>,
    pub visits: Vec<Plan>,
    pub portal: Vec<PortalTarget>,
    pub talks: Vec<Talk>,
    /// Your roster's NIL deals, a year each: (id, the school's revenue share
    /// in two pots, the whole deal before). Every NIL dollar is yours (Cain
    /// 2026-11-07): a deal stands each money year until you change it or he
    /// leaves, a player who arrives starts on what he signed for, and the
    /// contracts you inherit at a new job are the old staff's (`seed`).
    /// The game never sets one at the going rate by itself (Cain
    /// 2026-11-08): a player without one is paid nothing. A $0 deal is kept.
    pub deals: Vec<(u32, f64)>,
    /// Your roster's collective deals in two pots (B18), a year each: (id,
    /// the deal as you wrote it; NIL Go clears it to his range).
    pub coll_deals: Vec<(u32, f64)>,
    /// The players whose deal is still the old staff's (`seed`): marked on
    /// the NIL desk until you set his number or he leaves.
    #[serde(default)]
    pub inherited: Vec<u32>,
    /// What each recruit who signed with you signed for, until he arrives:
    /// (id, revenue share, collective deal).
    pub signed: Vec<(u32, f64, f64)>,
    /// The money year the deals were last set for (its July); deals stand
    /// from year to year, so it only dates them.
    pub deals_year: i32,
    /// The NIL rules this desk was brought up to (`NIL_REV`; 0 on a desk
    /// from before).
    pub nil_rev: u8,
    /// Your players already reported in the portal this year.
    pub left: Vec<u32>,
    /// The class signing next when the board was last rolled over.
    pub class: i32,
    /// Each player's first answer to your money (N1), the latest for each
    /// player and kind of offer.
    pub reactions: Vec<Reaction>,
    /// The last day of your fresh start at this job: a new staff resets the
    /// board it inherits, so pulling the old staff's offers until then
    /// costs you nothing with the recruits or their coaches. None on a
    /// desk from before the fresh start existed.
    pub fresh_until: Option<Date>,
    /// Your open tryout this season (lane B): who came out and who you kept.
    pub tryout: Option<super::walk_ons::Tryout>,
    /// Your calls and messages to recruits, and their families' calls to
    /// you (talk facts lane L6): what the era's contact rules count.
    pub reach: Vec<crate::world::folk::reach::Reach>,
    /// Buyouts you paid to bring in transfers under a multi-year deal at
    /// another school (item 12): (id, dollars, the money year it came out
    /// of your revenue share).
    pub buyouts: Vec<(u32, f64, i32)>,
    /// Where you stood in each race you are in when the last day closed
    /// (lane J6, `places::close_day`): the daily lists and the man's file
    /// read today's race against it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<super::places::Place>,
    /// What moved the class's places, day by day, and the yes that waits
    /// for one (lane J7, `class_places::close_day`).
    #[serde(skip_serializing_if = "super::class_places::Book::is_empty")]
    pub class_places: super::class_places::Book,
    /// Your last signing days as their letters left them, and why each
    /// recruit you offered chose another school (`signing_day`).
    #[serde(skip_serializing_if = "super::signing_day::Book::is_empty")]
    pub sign_days: super::signing_day::Book,
    /// Quiet NIL cuts (summer start, section 9): next July's deal cut on
    /// the desk today, kept from him until his season is over.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub quiet: Vec<super::quiet_cut::Quiet>,
    /// The men you told your staff to keep when it cuts to the roster limit
    /// (ids): they go last (`under_limit::keep`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keep: Vec<u32>,
    /// What the last NIL payday paid, and whom it left with nothing
    /// (`after_payouts`): the collective's letter and the NIL desk read it
    /// until the next one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<Payday>,
}

/// One 1 July at your program as it was paid.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Payday {
    pub at: crate::calendar::Moment,
    /// The school's revenue share, and the collective's deals as NIL Go
    /// cleared them (the whole of it before two pots).
    pub school: f64,
    pub coll: f64,
    /// How many players were paid something.
    pub players: u32,
    /// The players who were paid nothing or took their number badly: the
    /// upset ones first, then by their worth.
    pub men: Vec<Unpaid>,
}

/// A player 1 July paid nothing, or far under his worth.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unpaid {
    pub id: u32,
    pub money: f64,
    /// What the roster split gives a man in his role (`splits_for`).
    pub worth: f64,
    /// He took it badly: his lean toward the portal grew.
    pub upset: bool,
    pub walk_on: bool,
}

/// One of your players on 1 July, as `recruiting::nil_payouts` paid him.
pub(crate) struct PaidMan {
    pub man: Unpaid,
    pub school: f64,
    pub coll: f64,
    /// He is in the portal and leaving: his deals ended the day he entered.
    pub leaving: bool,
}

/// How long a new head coach's fresh start lasts, the day he takes over
/// counted (proposed, not confirmed): about a month, the weeks a new staff
/// takes to go through the old staff's offers and commitments and decide
/// whom it re-offers.
pub const FRESH_DAYS: i32 = 30;

/// Which money a player answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MoneyKind {
    /// Your NIL promise to a recruit.
    Promise,
    /// Your money for a portal entrant.
    Portal,
    /// A roster player's deal for the money year.
    Deal,
}

/// How a player took your money, in one word for a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mood {
    Thrilled,
    Pleased,
    Fine,
    WantsMore,
    Insulted,
}

impl Mood {
    pub fn key(self) -> &'static str {
        match self {
            Mood::Thrilled => "thrilled",
            Mood::Pleased => "pleased",
            Mood::Fine => "fine",
            Mood::WantsMore => "wants_more",
            Mood::Insulted => "insulted",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Mood::Thrilled => "Thrilled",
            Mood::Pleased => "Pleased",
            Mood::Fine => "Fine with it",
            Mood::WantsMore => "Wants more",
            Mood::Insulted => "Took it badly",
        }
    }
}

/// A player's first answer to your money (N1): he answers at once, and his
/// decision still follows on his own timeline.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Reaction {
    pub id: u32,
    pub kind: MoneyKind,
    pub date: Date,
    /// The number he answered (yours: the school's money in two pots).
    pub money: f64,
    pub mood: Mood,
    pub text: String,
    /// When his answer reaches you, Eastern: the next section (the six-part
    /// day; None for an answer from before it, already in).
    #[serde(default)]
    pub due: Option<crate::calendar::Moment>,
}

// --- What the shared recruiting code reads ---------------------------------------------

/// One of your offers for a signing stage.
#[derive(Clone, Debug)]
pub(crate) struct StageOffer {
    pub person: usize,
    pub priority: bool,
    /// The money he weighs from your promise (in two pots your revenue
    /// share plus your collective deal as NIL Go would clear it; B18): with
    /// the board yours and no number, none. None: your coordinator's usual
    /// offer.
    pub nil: Option<f64>,
}

/// Your board for a signing stage, when the board is yours.
pub(crate) struct StageBoard {
    pub program: usize,
    pub offers: Vec<StageOffer>,
    pub fill: bool,
    /// The men whose yes you took past your staff's plan, and whether each
    /// opened a place past a full class (`class_places::forced`).
    pub forced: Vec<(u32, bool)>,
}

/// Your program when the duty is yours.
fn mine(w: &World, d: Duty) -> Option<usize> {
    let j = super::program(w)?;
    super::yours_program(w, j, d).then_some(j)
}

/// Your program for an action on a duty you hold; the staff's words when
/// the duty is theirs (an action half-run beside them would be ignored).
fn need(w: &World, d: Duty) -> Result<usize, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    if w.front_office.owner(d) == Owner::You {
        return Ok(j);
    }
    Err(match d {
        Duty::Board => "Your recruiting coordinator runs the board now: take it back to offer and rank yourself.",
        Duty::Visits => "Your staff sets the visits now: take visits back to plan your own.",
        Duty::Portal => "Your staff works the portal now: take it back to chase transfers yourself.",
        _ => "Your collective sets the money now: take NIL back first.",
    }
    .into())
}

/// Your program when its board is yours to work, or why it isn't.
pub(crate) fn board_mine(w: &World) -> Result<usize, String> {
    need(w, Duty::Board)
}

/// The recruits whose offer you pulled.
pub(crate) fn pulled(w: &World) -> std::collections::HashSet<u32> {
    w.front_office.college.board.iter().filter(|t| t.pulled.is_some()).map(|t| t.id).collect()
}

/// Your board for a signing stage. Whoever holds the board, only the
/// offers you made or signed go out (SK26); the fill switch is your
/// standing word to your coordinator for the open spots.
pub(crate) fn stage_board(w: &World) -> Option<StageBoard> {
    let j = super::program(w)?;
    let desk = &w.front_office.college;
    let live: Vec<&Target> = desk.board.iter().filter(|t| t.offered.is_some() && t.pulled.is_none()).collect();
    let at = indices(w, &live.iter().map(|t| t.id).collect::<Vec<_>>());
    // Every offer carries your number and only yours, your coordinator's
    // too: with none it is the scholarship alone (Cain 2026-11-08, "I want
    // the only offering control"; `money_from`).
    let offers = live
        .iter()
        .filter_map(|t| {
            let person = *at.get(&t.id)?;
            let nil =
                Some(promised(t).map_or(0.0, |(x, c)| weighed(w, person, x, c)) * term_weight(w, person, t.years));
            Some(StageOffer { person, priority: t.priority, nil })
        })
        .collect();
    let forced = super::class_places::forced(w, rec::next_class(w));
    Some(StageBoard { program: j, offers, fill: w.front_office.fill_board, forced })
}

pub(crate) fn visits_program(w: &World) -> Option<usize> {
    mine(w, Duty::Visits)
}

/// Your program and the recruits you set an official visit for, still to
/// come: the world's bookings save his slot for it and, with your staff on
/// visits, leave your school alone (SC6).
pub(crate) fn planned_officials(w: &World) -> Option<(usize, std::collections::HashSet<u32>)> {
    let j = super::program(w)?;
    let ids: std::collections::HashSet<u32> = w
        .front_office
        .college
        .visits
        .iter()
        .filter(|v| v.state == VisitState::Set && v.kind == VisitKind::Official && v.date >= w.today)
        .map(|v| v.id)
        .collect();
    (!ids.is_empty()).then_some((j, ids))
}

/// Your offer to a portal entrant: the money, the ties and the work behind
/// it (a quiet word, your talks and his visit), your promise of a role,
/// whether you called him, hosted him and he told you yes.
pub(crate) struct PortalOffer {
    /// Your revenue share for him (the whole deal before two pots).
    pub nil: Option<f64>,
    /// Your collective deal for him in two pots; NIL Go reviews it.
    pub coll: Option<f64>,
    /// Its term (item 12).
    pub years: u8,
    pub bond: f64,
    pub promise: Option<u8>,
    pub called: bool,
    /// Your case with him (what a staff sit-down on his visit adds to).
    pub case: crate::world::folk::case::Case,
    pub visited: bool,
    pub committed: bool,
    /// He has a place whatever your roster holds (`portal::take_yes`).
    pub forced: bool,
}

pub(crate) struct PortalWants {
    pub program: usize,
    pub offers: HashMap<u32, PortalOffer>,
    /// Your staff runs the portal: entrants you didn't offer are theirs.
    pub staff: bool,
}

/// A quiet word before he entered is worth a little at decision time
/// (proposed, not confirmed: 0.05 appeal points, the size of a childhood
/// lean's quarter).
const CONTACT_BOND: f64 = 0.05;

pub(crate) fn portal_wants(w: &World) -> Option<PortalWants> {
    let j = super::program(w)?;
    let staff = mine(w, Duty::Portal).is_none();
    let raised = 1.0 + crate::world::folk::staffing::recruit_bonus(w, j);
    let offers = w
        .front_office
        .college
        .portal
        .iter()
        // A settled target's offer and yes were for a window he has
        // decided: a later one starts fresh.
        .filter(|t| t.offered.is_some() && !t.settled)
        .map(|t| {
            (
                t.id,
                PortalOffer {
                    // Your numbers for him (minor bug 76; every NIL dollar is
                    // yours, Cain 2026-11-07).
                    nil: t.nil,
                    coll: t.nil_coll,
                    years: t.years,
                    bond: if t.contacted.is_some() { CONTACT_BOND } else { 0.0 } + super::portal::effort(t, raised),
                    promise: t.promise.map(|p| p.0),
                    // A talk still open counts: your case is written as you
                    // talk, before the talk goes on his list.
                    called: !t.talks.is_empty() || !t.case.is_empty(),
                    case: super::portal::case_now(t),
                    visited: super::portal::visited(t),
                    committed: t.committed.is_some(),
                    forced: t.forced,
                },
            )
        })
        .collect::<HashMap<_, _>>();
    // With your staff on the portal, your own offers stand and it works the
    // rest as the AI's staffs do (SC6).
    if staff && offers.is_empty() {
        return None;
    }
    Some(PortalWants { program: j, offers, staff })
}

/// Your stay talks: (program, each player's factor, whether your staff
/// runs the portal and talks to the rest as the AI's would; SC6).
pub(crate) fn stay_talks(w: &World) -> Option<(usize, HashMap<u32, f64>, bool)> {
    let j = super::program(w)?;
    let staff = mine(w, Duty::Portal).is_none();
    let talks: HashMap<u32, f64> = w.front_office.college.talks.iter().map(|t| (t.id, t.factor)).collect();
    if staff && talks.is_empty() {
        return None;
    }
    Some((j, talks, staff))
}

/// Each player's deal in one pot: id to dollars a year.
pub type Deals = HashMap<u32, f64>;

/// The NIL rules a desk was last brought up to: 1 is Cain's 2026-11-07
/// change (every NIL dollar is yours, deals that stand, the collective's
/// deal yours to set), 2 his 2026-11-08 answers (no deal at the going rate
/// unless you set it). A desk from before is brought up once on load
/// (`after_load`).
pub const NIL_REV: u8 = 2;

/// Whether the desk pays program `j`'s players: your own program while you
/// are its head coach.
fn pays(w: &World, j: usize) -> bool {
    w.front_office.college.program == Some(j) && super::program(w) == Some(j)
}

/// Your program while the desk pays it: every NIL dollar there is yours,
/// so no one else names money for it (Cain 2026-11-08).
pub fn paying(w: &World) -> Option<usize> {
    super::program(w).filter(|&j| pays(w, j))
}

/// The next NIL payday, when your desk's numbers are paid: 1 July at the
/// office hour (`recruiting::nil_payouts`), this year's until it has
/// passed, then next year's.
pub fn payday(w: &World) -> crate::calendar::Moment {
    use crate::calendar::zone;
    use crate::world::clock::hour;
    let this = zone::moment(w.dates.money_year, hour::OFFICE);
    if w.now() < this { this } else { zone::moment(Date::ymd(w.dates.money_year.year() + 1, 7, 1), hour::OFFICE) }
}

/// Your NIL deals: (program, each player's revenue share (the whole deal
/// before two pots), each player's collective deal as you wrote it). NIL is
/// always yours (Cain 2026-11-07), so July 1 pays your players by these;
/// `fill_deals` gives every arrival his first.
pub(crate) fn roster_deals(w: &World) -> Option<(usize, Deals, Deals)> {
    let j = super::program(w)?;
    if !pays(w, j) {
        return None;
    }
    let desk = &w.front_office.college;
    Some((j, desk.deals.iter().copied().collect(), desk.coll_deals.iter().copied().collect()))
}

/// Your deals as July 1 would pay them today, for a screen: the ones set,
/// and for an arrival without one the deal `fill_deals` will give him
/// (what he signed for, or your portal offer). None for a program the desk
/// doesn't pay.
pub fn deals_now(w: &World, j: usize) -> Option<(Deals, Deals)> {
    if !pays(w, j) {
        return None;
    }
    let desk = &w.front_office.college;
    // A man out of eligibility has no July payday (`on_payroll`), whatever
    // the desk still holds before `fill_deals` drops it.
    let off: std::collections::HashSet<u32> = w.programs[j]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| off_payroll(w, p, j))
        .map(|p| p.player.id)
        .collect();
    let mut school: Deals = desk.deals.iter().copied().filter(|d| !off.contains(&d.0)).collect();
    let mut coll: Deals = desk.coll_deals.iter().copied().filter(|d| !off.contains(&d.0)).collect();
    for (id, s, c) in first_deals(w, j) {
        if let Some(x) = s {
            school.insert(id, x);
        }
        if let Some(x) = c {
            coll.insert(id, x);
        }
    }
    Some((school, coll))
}

/// The season before the one the next July payday pays for (`payday`):
/// last season until this July's payday, then the season in play. A July
/// payday pays the season that follows it, so from July 1 to fall camp a
/// man going into his last season has no payday left (Cain 2026-12-20:
/// players in their confirmed last season don't count against the NIL
/// after July 1 of their final year). Before, the read turned at fall
/// camp, when the engine starts counting the season in play
/// (`cal.count_pending`), so in those six weeks every such senior still
/// held next July's room: his deal stayed in the budget and on the split.
pub(super) fn payday_label(w: &World) -> i32 {
    payday(w).date.year() - 1
}

/// Whether one of program `j`'s college players is on next July's payroll:
/// on its roster with a season left to play. A man whose eligibility has
/// run out is paid nothing on July 1 (he is gone by then: the declaration
/// deadline or his team's last game takes him into the draft pool), so his
/// deal ends the day his last season is counted and its money is free for
/// your recruits and transfers (Cain 2026-12-12: "players with no
/// elgiiblties NIL should immediately taken of the books in order to be
/// used for new recruits"). Before, every desk read kept him until he left
/// the roster in January: his deal held its room in the budget, and the
/// split gave him a going rate, so a $0 for him read as a lowball, an
/// underpaid man on his sheet and a family's money call.
pub fn on_payroll(w: &World, p: &crate::world::Person, j: usize) -> bool {
    p.stage == Stage::College && p.college == Some(j) && payroll_seasons(w, p, j) > 0
}

/// The July paydays he has left at program `j` (0 is off the payroll): the
/// seasons after the one in play (`eligibility::seasons_after`). The NIL
/// desk's "Yrs left" and the cap screen's read it, so a man out of
/// eligibility never shows a year left beside "Off the payroll".
pub fn payroll_seasons(w: &World, p: &crate::world::Person, j: usize) -> u32 {
    use crate::world::eligibility as el;
    let (division, label) = (w.programs[j].division, payday_label(w));
    // From July 1 to fall camp the season in play is not counted yet, but
    // next July's payday comes after it: a season sure to count is read as
    // played (`eligibility::sure_to_count`), as fall camp will count it.
    if label == w.year && w.today < w.dates.fall_camp && !p.cal.count_pending && el::sure_to_count(p, division, label) {
        el::seasons_after_played(p, division, label)
    } else {
        el::seasons_after(p, division, label)
    }
}

/// One of program `j`'s college players with no season left: on its
/// roster and off next July's payroll (`on_payroll`).
pub fn off_payroll(w: &World, p: &crate::world::Person, j: usize) -> bool {
    p.stage == Stage::College && p.college == Some(j) && !on_payroll(w, p, j)
}

/// How many of your scholarship players July 1 would pay nothing as your
/// desk stands today: (on the roster, signed and still to enroll). No
/// revenue share and no collective deal (`deals_now`, and what a signee
/// signed for). The signees count from the first day, so the number doesn't
/// jump the week they arrive. One of yours in the portal and leaving is not
/// counted (`first_deals`), and neither is a walk-on: he came without money
/// and expects none. (0, 0) for a program the desk doesn't pay (the
/// open-decisions list's NIL payday).
pub fn without_deal(w: &World, j: usize) -> (usize, usize) {
    let Some((school, coll)) = deals_now(w, j) else { return (0, 0) };
    let roster = &w.programs[j].roster;
    let here: std::collections::HashSet<u32> = roster.iter().map(|&i| w.people[i].player.id).collect();
    let coming = w.front_office.college.signed.iter().filter(|x| !here.contains(&x.0) && x.1 + x.2 <= 0.0).count();
    let on_roster = roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| !p.walk_on && on_payroll(w, p, j))
        .filter(|p| p.cal.portal.is_none_or(|e| e.on_hold()))
        .filter(|p| {
            let id = p.player.id;
            school.get(&id).copied().unwrap_or(0.0) + coll.get(&id).copied().unwrap_or(0.0) <= 0.0
        })
        .count();
    (on_roster, coming)
}

/// Each of your players' money next year as he knows it (the stay read,
/// 2026-11-18): his revenue share and his collective deal as NIL Go clears
/// it, by id, as July 1 will pay it, except a quiet cut not yet told,
/// where he still knows his old deal (`quiet_cut::heard`); a player with
/// no deal is paid nothing. Empty when the desk doesn't pay program `j`.
pub fn next_year_pay(w: &World, j: usize) -> HashMap<u32, f64> {
    let Some((mut school, mut coll)) = deals_now(w, j) else { return HashMap::new() };
    for q in w.front_office.college.quiet.iter().filter(|q| q.heard.is_none()) {
        school.insert(q.id, q.was.0);
        coll.insert(q.id, q.was.1);
    }
    let two = ncaa::two_pots(w.today);
    let medians = rec::nil_medians(w);
    let mut pay = HashMap::new();
    for &i in &w.programs[j].roster {
        let p = &w.people[i];
        if !on_payroll(w, p, j) {
            continue;
        }
        let id = p.player.id;
        let c = coll.get(&id).copied().unwrap_or(0.0);
        let c = if two && c > 0.0 { rec::nil_go_at(w, j, c, rec::go_top_now(w, j, p, &medians)) } else { c };
        pay.insert(id, school.get(&id).copied().unwrap_or(0.0) + c);
    }
    pay
}

/// $500 steps for a going rate; the collective's rounds down when NIL Go
/// holds some of it back, so the going rate never sits above his range.
fn round_rate(x: f64) -> f64 {
    (x / 500.0).round() * 500.0
}
fn round_coll(x: f64, held: f64) -> f64 {
    if held > 0.5 { (x / 500.0).floor() * 500.0 } else { round_rate(x) }
}

/// Each arrival of yours without a deal in a pot, with the deal he starts
/// on there (`fill_deals`): (id, revenue share if missing, collective deal
/// if missing). A recruit who signed with you starts on what he signed
/// for, a transfer you offered on your offer (nothing with no number).
/// Anyone else (a walk-on, a transfer your staff brought in, a man who
/// came back) has no deal and is paid nothing until you set his: the game
/// never names money for you (Cain 2026-11-08, "no automatic" deals; the
/// going rate is only an estimate on the desk).
fn first_deals(w: &World, j: usize) -> Vec<(u32, Option<f64>, Option<f64>)> {
    let two = ncaa::two_pots(w.today);
    let desk = &w.front_office.college;
    let school: std::collections::HashSet<u32> = desk.deals.iter().map(|d| d.0).collect();
    let coll: std::collections::HashSet<u32> = desk.coll_deals.iter().map(|d| d.0).collect();
    w.programs[j]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| on_payroll(w, p, j))
        // One of yours in the transfer portal is leaving: his deals ended the
        // day he entered, and an old offer of yours to him (a transfer you
        // brought in, settled since) gives him no new one (minor bug 375).
        // One still on hold for a playoff run is playing for you.
        .filter(|p| p.cal.portal.is_none_or(|e| e.on_hold()))
        .filter_map(|p| {
            let id = p.player.id;
            let (s, c) = (!school.contains(&id), two && !coll.contains(&id));
            if !(s || c) {
                return None;
            }
            let (ys, yc) = if let Some(x) = desk.signed.iter().find(|x| x.0 == id) {
                (x.1, x.2)
            } else {
                let t = desk.portal.iter().find(|t| t.id == id && t.offered.is_some())?;
                (t.nil.unwrap_or(0.0), t.nil_coll.unwrap_or(0.0))
            };
            // Before two pots it is one deal.
            let (ys, yc) = if two { (ys, yc) } else { (ys + yc, 0.0) };
            Some((id, s.then_some(ys), c.then_some(yc)))
        })
        .collect()
}

/// Every arrival of yours gets the deal he came for, pot by pot (Cain
/// 2026-11-07: every NIL dollar is yours; `first_deals`). A player who left
/// or has no season left loses his deals (a man who comes back starts
/// again), and a signee's
/// numbers wait only while he is signed with you.
pub fn fill_deals(w: &mut World) {
    let Some(j) = ready(w) else { return };
    // A man out of eligibility is off the payroll the day his last season
    // is counted (`on_payroll`): his deals end and their money is free.
    let roster: std::collections::HashSet<u32> = w.programs[j]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| on_payroll(w, p, j))
        .map(|p| p.player.id)
        .collect();
    // A signee's entry waits while he is signed with you or until he is on
    // the roster with his deal.
    let waiting: Vec<u32> =
        w.front_office.college.signed.iter().map(|x| x.0).filter(|id| !roster.contains(id)).collect();
    let at = indices(w, &waiting);
    let stale: std::collections::HashSet<u32> = waiting
        .into_iter()
        .filter(|id| !at.get(id).is_some_and(|&i| w.people[i].cal.signed.is_some_and(|s| s.program == j)))
        .collect();
    let first = first_deals(w, j);
    let desk = &mut w.front_office.college;
    desk.deals.retain(|d| roster.contains(&d.0));
    desk.coll_deals.retain(|d| roster.contains(&d.0));
    desk.inherited.retain(|id| roster.contains(id));
    desk.signed.retain(|x| !stale.contains(&x.0));
    for (id, s, c) in first {
        if let Some(x) = s {
            desk.deals.push((id, x));
        }
        if let Some(x) = c {
            desk.coll_deals.push((id, x));
        }
    }
    desk.signed.retain(|x| !roster.contains(&x.0));
}

/// What a recruit who signs with you signed for, kept until he arrives
/// (`fill_deals`): your numbers, and with none nothing (the stage weighed
/// none, whoever made the offer: Cain 2026-11-08).
fn record_signed(w: &mut World, j: usize) {
    let ids: Vec<u32> = w
        .front_office
        .college
        .board
        .iter()
        .filter(|t| t.offered.is_some() && t.pulled.is_none())
        .map(|t| t.id)
        .collect();
    let at = indices(w, &ids);
    let mut add: Vec<(u32, f64, f64)> = Vec::new();
    for t in w.front_office.college.board.iter().filter(|t| t.offered.is_some() && t.pulled.is_none()) {
        let Some(&i) = at.get(&t.id) else { continue };
        let p = &w.people[i];
        if !p.cal.signed.is_some_and(|s| s.program == j && !s.walk_on)
            || w.front_office.college.signed.iter().any(|x| x.0 == t.id)
        {
            continue;
        }
        let (s, c) = promised(t).unwrap_or((0.0, 0.0));
        add.push((t.id, s, c));
    }
    w.front_office.college.signed.extend(add);
}

/// A desk from before Cain's 2026-11-08 answers, brought up once on load.
/// Every deal you set stands at its number, whichever money year you set
/// it for; a signee waiting to enroll keeps what he signed for (your
/// numbers, else the old staff's usual split where your staff made the
/// offer, else nothing); open offers keep only your own numbers; anyone
/// else has no deal until you set it (Cain: "no automatic" deals), and
/// the inbox says how many. A desk the last version brought up (rule 1)
/// already put the going rate in every empty box: those deals stand, and
/// the inbox says so. Nothing for a world without a college seat.
pub(crate) fn after_load(w: &mut World) {
    let rev = w.front_office.college.nil_rev;
    if rev >= NIL_REV {
        return;
    }
    let Some(j) = super::program(w) else { return };
    if w.front_office.college.program != Some(j) {
        return;
    }
    if rev == 0 {
        let board_yours = mine(w, Duty::Board).is_some();
        let ids: Vec<u32> = w.front_office.college.board.iter().map(|t| t.id).collect();
        let at = indices(w, &ids);
        let mut signees: Vec<(u32, f64, f64)> = Vec::new();
        for t in w.front_office.college.board.iter().filter(|t| t.offered.is_some() && t.pulled.is_none()) {
            let Some(&i) = at.get(&t.id) else { continue };
            if !w.people[i].cal.signed.is_some_and(|x| x.program == j && !x.walk_on) {
                continue;
            }
            let (ys, yc) = match promised(t) {
                Some(x) => x,
                None if !board_yours || t.by != Source::You => {
                    let (s, c) = usual_parts(w, j, t.id);
                    (round_rate(s), round_rate(c))
                }
                None => (0.0, 0.0),
            };
            signees.push((t.id, ys, yc));
        }
        let desk = &mut w.front_office.college;
        for (id, s, c) in signees {
            if !desk.signed.iter().any(|x| x.0 == id) {
                desk.signed.push((id, s, c));
            }
        }
    }
    w.front_office.college.nil_rev = NIL_REV;
    fill_deals(w);
    let today = w.today;
    if rev == 0 {
        let (none, _) = short_deals(w, j);
        if none > 0 {
            tell(
                w,
                today,
                format!(
                    "Every NIL dollar is yours now. {} no deal yet and 1 July pays {} nothing: the going rate beside each box on the NIL desk is only an estimate. Set theirs there.",
                    if none == 1 { "1 player has".to_string() } else { format!("{none} players have") },
                    if none == 1 { "him" } else { "them" }
                ),
                true,
            );
        }
    } else {
        tell(
            w,
            today,
            "The last version put the going rate in every empty NIL box on your roster. Those deals stand until you change them; \"Clear every deal\" on the NIL desk empties them, and nothing is filled for you again.".into(),
            true,
        );
    }
}

/// A player's deal: (revenue share, collective deal as written).
pub fn deal_of(w: &World, id: u32) -> Option<(f64, f64)> {
    let desk = &w.front_office.college;
    let s = desk.deals.iter().find(|d| d.0 == id).map(|d| d.1);
    let c = desk.coll_deals.iter().find(|d| d.0 == id).map(|d| d.1);
    (s.is_some() || c.is_some()).then(|| (s.unwrap_or(0.0), c.unwrap_or(0.0)))
}

/// A player's deal as your desk's next move reads it: what is set, and an
/// arrival's first deal in a pot that has none yet (`first_deals`, which
/// `fill_deals` writes before any change). The game's questions read it,
/// so they say what the desk will do.
pub fn deal_now(w: &World, id: u32) -> Option<(f64, f64)> {
    let have = deal_of(w, id);
    let Some(j) = paying(w) else { return have };
    // A man out of eligibility has no deal left (`on_payroll`).
    if super::index_of(w, id).is_some_and(|i| off_payroll(w, &w.people[i], j)) {
        return None;
    }
    match first_deals(w, j).into_iter().find(|x| x.0 == id) {
        Some((_, s, c)) => {
            let (hs, hc) = have.unwrap_or((0.0, 0.0));
            Some((s.unwrap_or(hs), c.unwrap_or(hc)))
        }
        None => have,
    }
}

/// Your numbers on a recruit: (revenue share, collective deal), None with
/// neither set.
fn promised(t: &Target) -> Option<(f64, f64)> {
    (t.nil.is_some() || t.nil_coll.is_some()).then(|| (t.nil.unwrap_or(0.0), t.nil_coll.unwrap_or(0.0)))
}

/// The junior college men who had your offer on signing day and went back
/// for the season they have left there (`juco_road`), in one letter.
pub(crate) fn went_back(w: &mut World, men: &[usize]) {
    let line = |i: usize| {
        let p = &w.people[i];
        (
            format!("{} ({})", p.name, p.player.position),
            p.college.map_or(String::new(), |c| w.program_name(c).to_string()),
        )
    };
    let text = match men {
        [] => return,
        &[i] => {
            let (who, school) = line(i);
            format!(
                "{who} turned down your offer and goes back to {school} for the season he has left there. He can move up next winter."
            )
        }
        _ => {
            let names: Vec<String> =
                men.iter().take(6).map(|&i| line(i)).map(|(who, at)| format!("{who}, {at}")).collect();
            let more = if men.len() > 6 { format!("; and {} more", men.len() - 6) } else { String::new() };
            format!(
                "{} turned down your offers and go back for the season they have left there: {}{more}. They can move up next winter.",
                count(men.len(), "junior college player"),
                names.join("; ")
            )
        }
    };
    let schools: Vec<usize> = men.iter().take(6).filter_map(|&i| w.people[i].college).collect();
    note(w, text.clone(), (men.len() == 1).then(|| w.people[men[0]].player.id));
    super::tell_links(w, w.today, text, false, &men[..men.len().min(6)], &schools);
}

/// After a signing stage: your coordinator's offers go on your board with
/// his reason, the commitments he told there was no place (J16) are off
/// it, and every offer of yours stays on the recruit's list.
/// `signing_day`: the coordinator's offers went out on a signing morning.
pub(crate) fn after_stage(
    w: &mut World,
    j: usize,
    coordinator: &[u32],
    told: &[u32],
    final_day: bool,
    signing_day: bool,
) {
    let today = w.today;
    if !told.is_empty() {
        told_no_place(w, j, told);
    }
    if !coordinator.is_empty() {
        let at = indices(w, coordinator);
        let outlook = rec::class_outlook(w, j);
        let mut added = 0;
        for &id in coordinator {
            let Some(&i) = at.get(&id) else { continue };
            let pos = w.people[i].player.position;
            let open = outlook.need[pos.index()];
            let why = format!(
                "Your recruiting coordinator offered him: {pos} had {} open in the class and your board didn't cover it.",
                count(open, "spot")
            );
            let desk = &mut w.front_office.college;
            match desk.board.iter_mut().find(|t| t.id == id) {
                Some(t) if t.offered.is_some() && t.pulled.is_none() => {}
                Some(t) => {
                    t.offered = Some(today);
                    t.pulled = None;
                    t.by = Source::Coordinator;
                    t.why = Some(why);
                    added += 1;
                }
                None => {
                    desk.board.push(Target {
                        id,
                        added: today,
                        by: Source::Coordinator,
                        offered: Some(today),
                        pulled: None,
                        priority: false,
                        nil: None,
                        nil_coll: None,
                        years: 0,
                        why: Some(why),
                        seen: Standing::Open,
                    });
                    added += 1;
                }
            }
        }
        for &id in coordinator {
            let Some(&i) = at.get(&id) else { continue };
            let new = w
                .front_office
                .college
                .board
                .iter()
                .any(|t| t.id == id && t.offered == Some(today) && t.by == Source::Coordinator);
            if !new {
                continue;
            }
            let (name, pos) = (w.people[i].name.clone(), w.people[i].player.position);
            let why = format!(
                "{}: {} had {} open in the class and your board didn't cover it",
                super::report::read_words(w, i),
                pos.name(),
                count(outlook.need[pos.index()], "spot")
            );
            super::report::program_standing(
                w,
                j,
                Duty::Board,
                Some(i),
                format!("Offered {name} a {}", offer_word(w, j)),
                why,
                super::report::Door::to("recruit_board", "Pull the offer, or turn his fill switch off"),
            );
        }
        if added > 0 {
            let who = coordinator_name(w, j);
            // On a signing day the men he offers can't sign the same morning
            // (`recruiting::run_signing_stage`): the next one is theirs, and
            // yours to settle first.
            let when = if signing_day {
                " None of them signs today: pull the ones you don't want before the next signing day."
            } else {
                ""
            };
            tell(
                w,
                today,
                format!(
                    "{who} offered {} where your board left spots open. They're on your board, marked as his. His offers carry no NIL money: set yours in each recruit's file.{when}",
                    count(added, "recruit")
                ),
                false,
            );
        }
    }
    if !final_day {
        // Your offers stay on each recruit's list for the visits ahead.
        let ids: Vec<u32> = w
            .front_office
            .college
            .board
            .iter()
            .filter(|t| t.offered.is_some() && t.pulled.is_none())
            .map(|t| t.id)
            .collect();
        let at = indices(w, &ids);
        for id in ids {
            if let Some(&i) = at.get(&id) {
                let offers = &mut w.people[i].cal.offers;
                if !offers.contains(&j) {
                    offers.push(j);
                }
            }
        }
    }
    // What each signee signed for becomes his deal when he arrives.
    record_signed(w, j);
    // The stage's commitments and signatures reach you the same day.
    scan_board(w, j, today);
}

/// Signing day's commitments without a place at your program (J16): your
/// recruiting coordinator told them this morning (`class_places::no_place`).
/// Each one's offer is pulled on your board, and his move from here is no
/// flip (`scan_board` reads him as an open recruit); the morning report and
/// your inbox say who and why.
fn told_no_place(w: &mut World, j: usize, told: &[u32]) {
    let today = w.today;
    let at = indices(w, told);
    let mut names = Vec::new();
    let mut who = Vec::new();
    for &id in told {
        if let Some(t) = w.front_office.college.board.iter_mut().find(|t| t.id == id) {
            t.pulled = Some(today);
            t.priority = false;
            t.seen = Standing::Open;
        }
        let Some(&i) = at.get(&id) else { continue };
        let (name, pos) = (w.people[i].name.clone(), w.people[i].player.position);
        names.push(format!("{name} ({})", pos.name()));
        who.push(i);
        super::report::program_standing(
            w,
            j,
            Duty::Board,
            Some(i),
            format!("Told {name} there was no place for him in the class"),
            "Signing day came with the class over its places, and he was among the last of your commitments on your board, so his yes had no place".to_string(),
            super::report::Door::to("recruit_board", "Your board"),
        );
    }
    if names.is_empty() {
        return;
    }
    let coordinator = coordinator_name(w, j);
    let n = names.len();
    let list = match names.as_slice() {
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    let text = format!(
        "{coordinator} told {list} this morning that the class had no place left for {}: the class was over its places and {} the last of your commitments on your board. {} free to sign elsewhere. Hearing it on signing day stays with {} families and high school coaches.",
        if n == 1 { "him" } else { "them" },
        if n == 1 { "he was among" } else { "they were" },
        if n == 1 { "He is" } else { "They are" },
        if n == 1 { "his" } else { "their" },
    );
    note(w, text.clone(), None);
    super::tell_about(w, today, text, false, &who);
}

/// July 1 with your deals: the players paid far under their share take it
/// badly, and the day's result is kept (`Payday`), so the collective's
/// letter and the NIL desk name everyone it left with nothing. A walk-on
/// paid nothing is kept too, marked as one.
pub(crate) fn after_payouts(w: &mut World, roster: Vec<PaidMan>, held: (usize, f64)) {
    let today = w.today;
    // NIL Go's word on your collective deals (B18).
    if held.0 > 0 {
        tell(
            w,
            today,
            format!(
                "NIL Go didn't clear your collective deals for {} as written: {} over what players like them are paid. The collective resubmitted each at the top of his range.",
                count(held.0, "player"),
                dollars(held.1)
            ),
            false,
        );
    }
    let (school, coll) = roster.iter().fold((0.0, 0.0), |t, m| (t.0 + m.school, t.1 + m.coll));
    let players = roster.iter().filter(|m| m.man.money > 0.0).count() as u32;
    let mut men: Vec<Unpaid> =
        roster.into_iter().filter(|m| m.man.upset || (m.man.money <= 0.0 && !m.leaving)).map(|m| m.man).collect();
    men.sort_by(|a, b| b.upset.cmp(&a.upset).then(b.worth.same_cmp(&a.worth)).then(a.id.cmp(&b.id)));
    let upset: Vec<(u32, f64)> = men.iter().filter(|m| m.upset).map(|m| (m.id, m.money)).collect();
    let at = indices(w, &upset.iter().map(|m| m.0).collect::<Vec<_>>());
    for (id, money) in upset {
        if let Some(&i) = at.get(&id) {
            let p = &mut w.people[i];
            let age = p.row_age();
            p.note(if money > 0.0 {
                format!(
                    "At {age} his NIL deal ({}) fell well short of what players like him were paid; he took it badly.",
                    dollars(money)
                )
            } else {
                format!("At {age} he got no NIL deal while players like him were paid; he took it badly.")
            });
        }
    }
    // The office hour it is paid at, as `payday` names it: the step that
    // pays runs with the clock still on the stop before.
    let at = crate::calendar::zone::moment(today, crate::world::clock::hour::OFFICE);
    w.front_office.college.paid = Some(Payday { at, school, coll, players, men });
}

// --- The desk's day ------------------------------------------------------------------------

pub(crate) fn day(w: &mut World, d: Date) {
    let Some(j) = ready(w) else { return };
    super::chain::day(w, j, d);
    // Every arrival starts on what he signed for (every NIL dollar is yours).
    fill_deals(w);
    super::quiet_cut::day(w, j, d);
    run_visits(w, j, d);
    scan_board(w, j, d);
    roll_class(w, j);
    scan_portal(w, j, d);
    super::portal::day(w, j, d);
    crate::world::folk::reach::day(w, j, d);
    board_bar(w, j);
    reminders(w, j, d);
    if d == w.dates.start {
        prune(w);
    }
}

/// The desk for your program, set up from your staff's work the first
/// time it is read (the day you take the job) and after a move.
pub fn ready(w: &mut World) -> Option<usize> {
    let j = super::program(w)?;
    if w.front_office.college.program != Some(j) {
        // A new job: a new desk, set up from the staff's work there, and a
        // fresh start to go through the board you inherit.
        let fresh_until = Some(w.today.add(FRESH_DAYS - 1));
        w.front_office.college = CollegeDesk { program: Some(j), fresh_until, nil_rev: NIL_REV, ..Default::default() };
    }
    if !w.front_office.college.seeded {
        seed(w, j);
    }
    Some(j)
}

/// Once signing day has passed, the class that signed is on the roster and
/// leaves the board, each name after its news has reached you (the day's
/// scan sets what you last saw of him).
fn roll_class(w: &mut World, j: usize) {
    let next = rec::next_class(w);
    let ids: Vec<u32> = w.front_office.college.board.iter().map(|t| t.id).collect();
    let at = indices(w, &ids);
    let (people, programs) = (&w.people, &w.programs);
    w.front_office.college.board.retain(|t| {
        at.get(&t.id).is_some_and(|&i| {
            let p = &people[i];
            is_juco_recruit(programs, p)
                || (matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) && p.class_of >= next)
                || late_recruit(p)
                || t.seen != standing(programs, p, j)
        })
    });
    w.front_office.college.class = next;
}

/// Takes over your staff's recruiting where it stands: every recruit who
/// holds your program's offer, or committed or signed with it, goes on
/// your board as already offered, in the order the staff valued them.
pub fn seed(w: &mut World, j: usize) {
    let today = w.today;
    let next = rec::next_class(w);
    let mut found: Vec<(u8, u8, Date, u32)> = Vec::new();
    // A recruit of the class signing next or younger, signed, committed or
    // offered here (an offer of either kind shows on his row).
    let rows = w.people_where(|r| {
        use crate::world::scan::Row;
        r.recruit_stage()
            && r.class_of >= next
            && (Row::is(r.signed, j) || Row::is(r.commit, j) || r.has(Row::HAS_OFFERS))
    });
    for (_, p) in rows {
        // The class signing next and the younger ones; a class that has
        // signed is the roster's now.
        if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) || p.class_of < next {
            continue;
        }
        // A letter signed elsewhere binds him (walk-on places too): he
        // isn't a recruit for you any more, so he never lands on the board
        // you inherit. A verbal commitment elsewhere is another matter: it
        // can flip, so he stays, shown as committed elsewhere.
        if p.cal.signed.is_some_and(|s| s.program != j) {
            continue;
        }
        let signed = p.cal.signed.is_some_and(|s| s.program == j && !s.walk_on);
        let committed = p.cal.commit.is_some_and(|c| c.0 == j && !c.2);
        let early = p.cal.early_offers.iter().find(|o| o.0 == j).map(|o| o.1);
        let offered = p.cal.offers.contains(&j);
        if !(signed || committed || early.is_some() || offered) {
            continue;
        }
        let rank = if signed {
            0
        } else if committed {
            1
        } else {
            2
        };
        found.push((rank, 5 - recruiting_stars(p).min(5), early.unwrap_or(today), p.player.id));
    }
    found.sort();
    // A recruit who signed before you took over signed for the old staff's
    // usual money: that is his first deal when he arrives (`fill_deals`).
    let pre: Vec<(u32, f64, f64)> = found
        .iter()
        .filter(|f| f.0 == 0)
        .map(|f| {
            let (s, c) = usual_parts(w, j, f.3);
            (f.3, round_rate(s), round_rate(c))
        })
        .collect();
    {
        let desk = &mut w.front_office.college;
        for x in pre {
            if !desk.signed.iter().any(|y| y.0 == x.0) {
                desk.signed.push(x);
            }
        }
    }
    // The roster you inherit keeps the deals the old staff gave it (Cain's
    // yes 2026-11-08), at each player's market price (Cain 2026-11-17,
    // `inherited_deals`). They stand until you change them.
    let two = ncaa::two_pots(w.today);
    let inherited = inherited_deals(w, j);
    let desk = &mut w.front_office.college;
    for (id, s, c) in inherited {
        if desk.deals.iter().any(|d| d.0 == id) {
            continue;
        }
        desk.deals.push((id, s));
        if two && !desk.coll_deals.iter().any(|d| d.0 == id) {
            desk.coll_deals.push((id, c));
        }
        desk.inherited.push(id);
    }
    for (_, _, when, id) in found {
        if desk.board.iter().any(|t| t.id == id) {
            continue;
        }
        desk.board.push(Target {
            id,
            added: when,
            by: Source::Inherited,
            offered: Some(when),
            pulled: None,
            priority: false,
            nil: None,
            nil_coll: None,
            years: 0,
            why: Some("Your staff offered him before you took over the board.".into()),
            seen: Standing::Open,
        });
    }
    desk.seeded = true;
    let ids: Vec<u32> = desk.board.iter().map(|t| t.id).collect();
    let at = indices(w, &ids);
    for t in w.front_office.college.board.iter_mut() {
        if let Some(&i) = at.get(&t.id) {
            t.seen = standing(&w.programs, w_people(&w.people, i), j);
        }
    }
}

fn w_people(people: &[crate::world::Person], i: usize) -> &crate::world::Person {
    &people[i]
}

/// Where a recruit stands with program `j`.
pub fn standing(programs: &[crate::world::program::Program], p: &crate::world::Person, j: usize) -> Standing {
    if p.stage == Stage::College || p.stage == Stage::Pro || p.stage == Stage::Declared {
        if p.cal.signed.is_none() && p.college == Some(j) && p.path.len() <= 1 {
            return Standing::Enrolled;
        }
        if p.cal.signed.is_none() && p.college.is_some_and(|c| c != j) && !is_juco_recruit(programs, p) {
            return Standing::Gone;
        }
    }
    if p.stage == Stage::Done {
        return Standing::Gone;
    }
    match (p.cal.signed, p.cal.commit) {
        (Some(s), _) if s.program == j => Standing::SignedHere,
        (Some(_), _) => Standing::SignedElsewhere,
        (_, Some(c)) if c.0 == j => Standing::CommittedHere,
        (_, Some(_)) => Standing::CommittedElsewhere,
        _ => Standing::Open,
    }
}

/// A junior college player still looking to move up: a recruit. One who
/// moved up is his school's player, and one who came down from a four-year
/// school plays his fall there first (`eligibility::juco_player`).
pub fn is_juco_recruit(programs: &[crate::world::program::Program], p: &crate::world::Person) -> bool {
    p.cal.signed.is_none() && crate::world::eligibility::juco_player(p, programs)
}

/// The day's changes on your board, in a few inbox lines.
fn scan_board(w: &mut World, j: usize, d: Date) {
    let ids: Vec<u32> = w.front_office.college.board.iter().map(|t| t.id).collect();
    if ids.is_empty() {
        return;
    }
    let at = indices(w, &ids);
    // (mine first, his stars, the recruit, the other school, the line)
    let mut lines: Vec<(u8, u8, usize, Option<usize>, String)> = Vec::new();
    let mut signed_here: Vec<(u8, usize, String)> = Vec::new();
    let mut changes: Vec<(usize, Standing)> = Vec::new();
    for (k, t) in w.front_office.college.board.iter().enumerate() {
        let Some(&i) = at.get(&t.id) else {
            changes.push((k, Standing::Gone));
            continue;
        };
        let p = &w.people[i];
        let now = standing(&w.programs, p, j);
        if now == t.seen {
            continue;
        }
        changes.push((k, now));
        // A man your date let go is still one you want to hear of.
        let tracked = t.offered.is_some() || t.priority || crate::world::deadlines::last_on(w, t.id, j).is_some();
        let stars = recruiting_stars(p);
        let who = format!("{} ({}, {})", p.name, p.player.position, stars_text(stars));
        let other = |c: usize| w.program_name(c).to_string();
        let commit = p.cal.commit.map(|c| c.0);
        let signed = p.cal.signed.map(|s| s.program);
        match (t.seen, now) {
            (_, Standing::CommittedHere) => lines.push((0, stars, i, None, format!("{who} commits to you."))),
            (_, Standing::SignedHere) => signed_here.push((stars, i, who.clone())),
            (Standing::CommittedHere, Standing::Open) => {
                lines.push((0, stars, i, None, format!("{who} decommitted from you and reopened his recruitment.")))
            }
            (Standing::CommittedHere, Standing::CommittedElsewhere) => lines.push((
                0,
                stars,
                i,
                commit,
                format!("{who} flipped his commitment to {}.", other(commit.unwrap())),
            )),
            (Standing::CommittedHere, Standing::SignedElsewhere) => {
                lines.push((0, stars, i, signed, format!("{who} flipped and signed with {}.", other(signed.unwrap()))))
            }
            (_, Standing::CommittedElsewhere) if tracked => {
                lines.push((1, stars, i, commit, format!("{who} commits to {}.", other(commit.unwrap()))))
            }
            (_, Standing::SignedElsewhere) if tracked => {
                lines.push((1, stars, i, signed, format!("{who} signs with {}.", other(signed.unwrap()))))
            }
            _ => {}
        }
    }
    for (k, s) in changes {
        w.front_office.college.board[k].seen = s;
    }
    // The best names first, every name and school linked.
    if !signed_here.is_empty() {
        signed_here.sort_by_key(|s| std::cmp::Reverse(s.0));
        let n = signed_here.len();
        let shown: Vec<&(u8, usize, String)> = signed_here.iter().take(6).collect();
        let text = if n == 1 {
            format!("{} signed with you.", signed_here[0].2)
        } else {
            let more = if n > 6 { format!(", and {} more", n - 6) } else { String::new() };
            format!(
                "{} signed with you today: {}{more}.",
                count(n, "recruit"),
                shown.iter().map(|s| s.2.as_str()).collect::<Vec<_>>().join(", ")
            )
        };
        let who: Vec<usize> = shown.iter().map(|s| s.1).collect();
        note(w, text.clone(), None);
        super::tell_about(w, d, text, false, &who);
    }
    lines.sort_by_key(|l| (l.0, std::cmp::Reverse(l.1)));
    let (mine_lines, other_lines): (Vec<_>, Vec<_>) = lines.into_iter().partition(|l| l.0 == 0);
    for (_, _, i, school, text) in mine_lines {
        note(w, text.clone(), Some(w.people[i].player.id));
        super::tell_links(w, d, text, false, &[i], &school.into_iter().collect::<Vec<_>>());
    }
    if !other_lines.is_empty() {
        let n = other_lines.len();
        let shown = &other_lines[..n.min(if n <= 2 { 2 } else { 4 })];
        let text = if n <= 2 {
            shown.iter().map(|l| l.4.as_str()).collect::<Vec<_>>().join(" ")
        } else {
            format!(
                "{} you offered chose other schools: {}",
                count(n, "recruit"),
                shown.iter().map(|l| l.4.trim_end_matches('.')).collect::<Vec<_>>().join("; ")
            ) + if n > 4 { "; and more." } else { "." }
        };
        let who: Vec<usize> = shown.iter().map(|l| l.2).collect();
        let schools: Vec<usize> = shown.iter().filter_map(|l| l.3).collect();
        super::tell_links(w, d, text, false, &who, &schools);
    }
}

/// Your portal targets' decisions, and your own players entering.
fn scan_portal(w: &mut World, j: usize, d: Date) {
    // Your players who entered.
    let mut entered: Vec<(u32, String)> = Vec::new();
    for &i in &w.programs[j].roster {
        let p = &w.people[i];
        if p.stage == Stage::College
            && p.college == Some(j)
            && let Some(e) = p.cal.portal
            && e.entered <= d
            && !w.front_office.college.left.contains(&p.player.id)
        {
            entered.push((p.player.id, format!("{} ({}, {})", p.name, p.player.position, e.why)));
        }
    }
    if !entered.is_empty() {
        let n = entered.len();
        let names: Vec<String> = entered.iter().map(|e| e.1.clone()).collect();
        w.front_office.college.left.extend(entered.iter().map(|e| e.0));
        let text = if n == 1 {
            format!("{} entered the transfer portal.", names[0])
        } else {
            let more = if n > 5 { format!(", and {} more", n - 5) } else { String::new() };
            format!("{n} of your players entered the transfer portal: {}{more}.", names[..n.min(5)].join(", "))
        };
        tell(w, d, text, false);
    }
    // Your targets who decided.
    let ids: Vec<u32> = w.front_office.college.portal.iter().filter(|t| !t.settled).map(|t| t.id).collect();
    if ids.is_empty() {
        return;
    }
    let at = indices(w, &ids);
    let mut lines = Vec::new();
    let mut settle = Vec::new();
    let mut promises = Vec::new();
    // He decided without landing with you: a yes he told you is spent.
    let mut spent = Vec::new();
    for t in w.front_office.college.portal.iter().filter(|t| !t.settled) {
        let Some(&i) = at.get(&t.id) else {
            settle.push(t.id);
            continue;
        };
        let p = &w.people[i];
        if p.cal.portal.is_some() {
            continue;
        }
        let who = format!("{} ({})", p.name, p.player.position);
        let landed = p.stage == Stage::College && p.college == Some(j) && p.path.last() == Some(&j) && t.from != j;
        if !landed && t.committed.is_some() {
            spent.push(t.id);
        }
        if landed {
            lines.push(format!("{who} transfers to you from {}.", w.program_name(t.from)));
            settle.push(t.id);
            // Your promise when he came is yours to keep now.
            if let Some((kind, _)) = t.promise {
                promises.push((t.id, kind));
            }
        } else if p.stage == Stage::College && p.college.is_some_and(|c| c != t.from) {
            let to = w.program_name(p.college.unwrap()).to_string();
            if t.offered.is_some() {
                lines.push(format!("{who} chose {to} over your offer."));
            }
            settle.push(t.id);
        } else if p.stage == Stage::Done {
            settle.push(t.id);
        } else if p.stage == Stage::College && p.college == Some(t.from) && p.transfers == 0 {
            // Back at his old school, or never entered: nothing to say yet.
            if w.dates.start == d {
                settle.push(t.id);
            }
        }
    }
    for t in w.front_office.college.portal.iter_mut() {
        if settle.contains(&t.id) {
            t.settled = true;
        }
        if spent.contains(&t.id) {
            t.committed = None;
        }
    }
    for &id in &settle {
        super::portal::close_visits(w, id, "He made his choice before the day came.");
    }
    for text in lines {
        note(w, text.clone(), None);
        tell(w, d, text, false);
    }
    for (id, kind) in promises {
        use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
        // How you'd use him (the promises on usage): his term, judged from
        // his first game with you.
        if kind == 2 {
            let u = crate::world::folk::pledge::usage_on(w, id, j);
            talks::promise_usage(w, id, crate::world::folk::promise::Terms { usage: u, ..Default::default() });
            continue;
        }
        talks::promise(w, PromiseTo::Player(id), PromiseKind::Join(kind), 0);
    }
}

/// Reminders before your level's days: the night before signing opens, and
/// the deals before July 1 when the money is yours.
fn reminders(w: &mut World, j: usize, d: Date) {
    let y = w.dates.clone();
    let tomorrow = d.add(1);
    let signing = [
        (y.early_signing, "The early signing period opens tomorrow"),
        (Some(y.signing_day), "National signing day is tomorrow"),
    ];
    for (day, what) in signing {
        if day == Some(tomorrow) && mine(w, Duty::Board).is_some() {
            let o = rec::class_outlook(w, j);
            let desk = &w.front_office.college;
            let ids: Vec<u32> =
                desk.board.iter().filter(|t| t.offered.is_some() && t.pulled.is_none()).map(|t| t.id).collect();
            let at = indices(w, &ids);
            let here = ids
                .iter()
                .filter_map(|id| at.get(id))
                .filter(|&&i| matches!(standing(&w.programs, &w.people[i], j), Standing::CommittedHere))
                .count();
            let open = ids.len().saturating_sub(here);
            tell(
                w,
                d,
                format!(
                    "{what}. {} committed, {} still open, {} left in the class.",
                    count(here, "recruit"),
                    count(open, "offer"),
                    count(o.slots, "place")
                ),
                false,
            );
        }
    }
    // Two weeks before July 1: who your deals leave short (every NIL dollar
    // is yours, Cain 2026-11-07).
    if ncaa::nil_era(d.year()) && d == Date::ymd(d.year(), 6, 15) {
        fill_deals(w);
        let (none, low) = short_deals(w, j);
        if none + low > 0 {
            let mut parts = Vec::new();
            if none > 0 {
                parts.push(if none == 1 {
                    "1 player has nothing set".into()
                } else {
                    format!("{none} players have nothing set")
                });
            }
            if low > 0 {
                parts.push(if low == 1 {
                    "1 player is under half his going rate".into()
                } else {
                    format!("{low} players are under half their going rate")
                });
            }
            tell(
                w,
                d,
                format!("Your NIL deals pay on 1 July: {}. Set them on the NIL desk.", parts.join(", and ")),
                true,
            );
        }
    }
}

/// Your players with no money on July 1, and those under half the going
/// rate for their role (the July 1 check that grows a portal lean reads
/// the same line).
fn short_deals(w: &World, j: usize) -> (usize, usize) {
    // One walk for the NIL medians however often this reads them (SP7).
    let _kept = rec::NilKept::new(w);
    let two = ncaa::two_pots(w.today);
    let medians = rec::nil_medians(w);
    let (mut none, mut low) = (0, 0);
    let all = splits(w, j);
    let at = indices(w, &all.iter().map(|x| x.0).collect::<Vec<_>>());
    for (id, s, c, _) in all {
        let Some(&i) = at.get(&id) else { continue };
        let p = &w.people[i];
        let (ds, dc) = deal_of(w, id).unwrap_or((0.0, 0.0));
        let paid = if two { ds + rec::nil_go_at(w, j, dc, rec::go_top_now(w, j, p, &medians)) } else { ds };
        let fair = s + c;
        if paid < 1.0 && fair >= 1_000.0 {
            none += 1;
        } else if fair >= 25_000.0 && paid < 0.5 * fair && p.college_seasons < 4 {
            low += 1;
        }
    }
    (none, low)
}

/// A new football year: past visits, settled transfers and the class that
/// enrolled leave the desk.
fn prune(w: &mut World) {
    let today = w.today;
    let desk = &mut w.front_office.college;
    desk.visits.retain(|v| v.date >= today.add(-200));
    desk.portal.retain(|t| !t.settled || t.added >= today.add(-120));
    desk.talks.clear();
    desk.left.clear();
    desk.board.retain(|t| !matches!(t.seen, Standing::Gone | Standing::Enrolled | Standing::SignedElsewhere));
}

// --- Visits ---------------------------------------------------------------------------------

/// Your home games' Saturdays this season (on campus: a neutral site is no
/// place for an official visit).
fn home_saturdays(w: &World, j: usize) -> Vec<Date> {
    home_games(w, j).into_iter().map(|g| g.0).collect()
}

/// Your home games on campus this season, with the opponent, in order.
pub fn home_games(w: &World, j: usize) -> Vec<(Date, usize)> {
    let mut v: Vec<(Date, usize)> = w.college.as_ref().map_or_else(Vec::new, |c| {
        c.games.iter().filter(|g| g.home == j && g.site.is_none()).map(|g| (g.date, g.away)).collect()
    });
    v.sort();
    v
}

/// Why a visit can't happen on a day, on your division's recruiting
/// calendar; None when it can.
pub fn visit_rule(w: &World, i: usize, kind: VisitKind, d: Date) -> Option<String> {
    let Some(j) = super::program(w) else { return Some("You have no college job.".into()) };
    let p = &w.people[i];
    let y = &w.dates;
    if d <= w.today {
        return Some("That day has passed.".into());
    }
    if d > y.super_bowl {
        return Some("Visits are set within this football year.".into());
    }
    if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) && !is_juco_recruit(&w.programs, p) {
        return Some("He isn't a recruit.".into());
    }
    if p.cal.signed.is_some() {
        return Some("He has signed: no more visits.".into());
    }
    let period = w.period(j, d);
    // Sandbox mode's contact rules (a test switch): any period, no visit
    // counts. Who may visit when (the class signing next) still holds.
    let lift = w.sandbox(crate::world::sandbox::Switch::ContactRules);
    let sign_year = rec::next_class(w);
    let senior = p.class_of <= sign_year;
    let taken = |v: Visit| p.cal.visits.iter().filter(|x| x.2 == v).count();
    let planned = |k: VisitKind| {
        w.front_office
            .college
            .visits
            .iter()
            .filter(|x| x.id == p.player.id && x.kind == k && x.state == VisitState::Set)
            .count()
    };
    match kind {
        VisitKind::Official => {
            if d.weekday() != Weekday::Fri {
                return Some("An official visit is a weekend: it starts on a Friday.".into());
            }
            if !lift && !period.official_visits() {
                return Some(format!("No official visits in a {}.", period.name()));
            }
            let junior_officials = w.changes.rules(y.season).junior_officials;
            if !rec::official_visit_allowed(y.season, d, p.class_of, junior_officials) {
                return Some(if p.class_of > sign_year + 1 || (p.class_of == sign_year + 1 && !junior_officials) {
                    "Only the class signing next may take official visits.".to_string()
                } else if p.class_of == sign_year + 1 {
                    "Juniors may take official visits only from 1 April to 30 June.".to_string()
                } else {
                    "Seniors take official visits from 1 September.".to_string()
                });
            }
            if !lift && (p.cal.visits.iter().any(|v| v.0 == j && v.2 == Visit::Official) || planned(kind) > 0) {
                return Some("One official visit to a school, by NCAA rule.".into());
            }
            if !lift
                && let Some(cap) = rec::official_cap(d)
                && taken(Visit::Official) + planned(kind) >= cap
            {
                return Some("He has used his five official visits.".into());
            }
            if (9..=11).contains(&d.month()) && !home_saturdays(w, j).contains(&d.add(1)) {
                return Some("In the fall an official visit is built around a home game.".into());
            }
            if !lift
                && w.programs[j].division == Division::FBS
                && let Some((cap, start)) = rec::school_official_cap(d)
            {
                let set = w
                    .front_office
                    .college
                    .visits
                    .iter()
                    .filter(|x| x.kind == VisitKind::Official && x.state == VisitState::Set && x.date >= start)
                    .count();
                if rec::officials_hosted(w, start)[j] + set >= cap {
                    return Some(format!(
                        "Your school has hosted its {cap} official visitors this cycle, the FBS limit."
                    ));
                }
            }
            // An NCAA case's cut on official visitors (infractions lanes IF5
            // and IF6): what is left on the day, less the visits you have
            // set before it.
            if !lift && let Some(left) = crate::world::infractions::case::visits_left_at(w, j, d) {
                let set = w
                    .front_office
                    .college
                    .visits
                    .iter()
                    .filter(|x| x.kind == VisitKind::Official && x.state == VisitState::Set && x.date >= w.today)
                    .count() as u32;
                if left <= set {
                    return Some("Your NCAA case cut your official visits, and you have none left this year.".into());
                }
            }
        }
        VisitKind::Unofficial => {
            if !lift && !period.unofficial_visits() {
                return Some("No visits at all in a dead period.".into());
            }
            if d.weekday() != Weekday::Sat {
                return Some("Families come on a Saturday.".into());
            }
            if (9..=11).contains(&d.month()) && !home_saturdays(w, j).contains(&d) {
                return Some("In the fall he comes for a home game.".into());
            }
            if planned(kind) > 0 {
                return Some("He already has an unofficial visit set with you.".into());
            }
        }
        VisitKind::Home => {
            if !lift && period != Period::Contact {
                return Some(format!("Home visits only in a contact period (this is {}).", period.a_name()));
            }
            if !lift && !senior {
                return Some("The head coach visits seniors at home.".into());
            }
            if d.weekday() == Weekday::Sun {
                return Some("Not on a Sunday.".into());
            }
            if !lift && (p.cal.visits.iter().any(|v| v.0 == j && v.2 == Visit::Home) || planned(kind) > 0) {
                return Some("One home visit by the head coach in the cycle.".into());
            }
        }
        VisitKind::DropIn => {
            if !lift && !period.off_campus() {
                return Some(format!(
                    "Coaches watch practice only in an evaluation or contact period (this is {}).",
                    period.a_name()
                ));
            }
            // A contact period is for his season too, but he has no Friday
            // game in the winter's or the spring's.
            if !lift && period == Period::Contact && !(9..=11).contains(&d.month()) {
                return Some("Drop-ins are for his season, September to November.".into());
            }
            if d.weekday() != Weekday::Fri {
                return Some("Your coaches drop in on Fridays, game day at his school.".into());
            }
            if !lift && p.class_of > sign_year + 1 {
                return Some("Your coaches watch juniors and seniors.".into());
            }
            if planned(kind) > 0 {
                return Some("A drop-in is already set.".into());
            }
        }
    }
    None
}

/// What a visit day is called on program `j`'s calendar: its period, or an
/// open day where the level has none.
pub fn day_words(w: &World, j: usize, p: Period) -> String {
    if crate::calendar::has_calendar(w.programs[j].division) { p.name().into() } else { "open day".into() }
}

/// The days a visit could be set in the coming weeks, each with a word.
pub fn visit_dates(w: &World, id: u32, kind: VisitKind) -> Vec<(Date, String)> {
    let Some(i) = super::index_of(w, id) else { return Vec::new() };
    let Some(j) = super::program(w) else { return Vec::new() };
    let homes = home_saturdays(w, j);
    let opp =
        |d: Date| w.college.as_ref().and_then(|c| c.games.iter().find(|g| g.home == j && g.date == d)).map(|g| g.away);
    let mut v = Vec::new();
    let mut d = w.today.add(1);
    let end = w.dates.super_bowl.min(w.today.add(150));
    while d <= end && v.len() < 24 {
        if visit_rule(w, i, kind, d).is_none() {
            let sat = if kind == VisitKind::Official { d.add(1) } else { d };
            let word = match opp(sat) {
                Some(o) if homes.contains(&sat) => format!("home game against {}", w.program_name(o)),
                _ => day_words(w, j, w.period(j, d)),
            };
            v.push((d, word));
        }
        d = d.add(1);
    }
    v
}

/// Whether he says yes, and why, in words: by what he thinks of you
/// against the others recruiting him (the same appeal signing day uses).
fn answer(w: &World, i: usize, j: usize, kind: VisitKind, d: Date) -> Result<String, String> {
    let p = &w.people[i];
    let offered = offered_here(w, p.player.id);
    let mut schools: Vec<usize> = p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).collect();
    if let Some(c) = p.cal.commit {
        schools.push(c.0);
    }
    schools.retain(|&x| x != j);
    schools.sort_unstable();
    schools.dedup();
    let mut ranked: Vec<(f64, usize)> = schools.iter().map(|&x| (rec::appeal(w, i, x, None), x)).collect();
    let mine = rec::appeal(w, i, j, None) - if offered { 0.0 } else { 0.12 };
    ranked.sort_by(|a, b| b.0.same_cmp(&a.0));
    let ahead: Vec<usize> = ranked.iter().filter(|r| r.0 > mine).map(|r| r.1).collect();
    let draw = key(w, 0x1515 ^ kind as u64, p.player.id as u64 ^ (d.0 as u64) << 32);
    let committed_elsewhere = p.cal.commit.filter(|c| c.0 != j);
    let firm = firm_with(w, i, j, kind, d).is_some();
    let name = |x: usize| w.program_name(x).to_string();
    let first = p.name.split_whitespace().next().unwrap_or("He").to_string();
    match kind {
        VisitKind::Official => {
            if firm {
                return Err(format!(
                    "{first} is firm with {}: he won't spend a visit on you.",
                    name(committed_elsewhere.unwrap().0)
                ));
            }
            // His official visits left: the NCAA's five to June 2023; since
            // then no limit, but his weekends hold about five.
            let used = p.cal.visits.iter().filter(|v| v.2 == Visit::Official).count();
            // Sandbox mode's contact rules: no cap on his official visits.
            let capped = rec::official_cap(d).is_some() && !w.sandbox(crate::world::sandbox::Switch::ContactRules);
            let left = rec::OFFICIAL_VISITS.saturating_sub(used).max(usize::from(!capped));
            let unvisited_ahead =
                ahead.iter().filter(|&&x| !p.cal.visits.iter().any(|v| v.0 == x && v.2 == Visit::Official)).count();
            if unvisited_ahead < left || (unvisited_ahead == left && draw < 0.4) {
                Ok(yes_words(&first, kind, d))
            } else {
                let keep: Vec<String> = ahead.iter().take(2).map(|&x| name(x)).collect();
                Err(format!(
                    "{first} said no: he's keeping his {} for {}.",
                    if !capped {
                        "free weekends".to_string()
                    } else if left == 1 {
                        "last official visit".to_string()
                    } else {
                        format!("{left} official visits")
                    },
                    keep.join(" and ")
                ))
            }
        }
        VisitKind::Unofficial => {
            let miles = crate::world::recruiting::home_miles(&w.high_schools, p, &w.programs[j]);
            let money = p.bg.money;
            let far = (miles / 700.0) * (1.2 - money);
            if !firm && ahead.len() <= 5 && draw > far.min(0.95) {
                Ok(yes_words(&first, kind, d))
            } else if firm {
                Err(format!("{first} is firm with {} and won't make the trip.", name(committed_elsewhere.unwrap().0)))
            } else {
                Err(format!("{first}'s family can't make the trip ({:.0} miles, at their own cost).", miles))
            }
        }
        VisitKind::Home => {
            if !offered {
                return Err("A home visit follows an offer: offer him first.".into());
            }
            if firm && draw > 0.6 {
                Err(format!(
                    "{first}'s family thanked you, but he's firm with {}.",
                    name(committed_elsewhere.unwrap().0)
                ))
            } else {
                Ok(yes_words(&first, kind, d))
            }
        }
        VisitKind::DropIn => Ok(yes_words(&first, kind, d)),
    }
}

/// His yes to a visit, in the desk's words.
fn yes_words(first: &str, kind: VisitKind, d: Date) -> String {
    match kind {
        VisitKind::Official => format!("{first} accepted: the weekend of {} is set.", date_text(d)),
        VisitKind::Unofficial => format!("{first} and his family will come on {}, at their own cost.", date_text(d)),
        VisitKind::Home => format!("{first}'s family will host you on {}.", date_text(d)),
        VisitKind::DropIn => format!("Your coaches will watch {first} practice on {}.", date_text(d)),
    }
}

/// The school he is committed to, when he is firm enough with it to turn a
/// visit to you down: its pull on him beats yours (with your offer, or
/// without one) by more than half his commitment's hold, on the day's own
/// draw (a quarter of the days he hears you out anyway). Your case moves
/// your side of it: a point that lands in a talk can unsettle him.
pub fn firm_with(w: &World, i: usize, j: usize, kind: VisitKind, d: Date) -> Option<usize> {
    let p = &w.people[i];
    let c = p.cal.commit.filter(|c| c.0 != j)?.0;
    let draw = key(w, 0x1515 ^ kind as u64, p.player.id as u64 ^ (d.0 as u64) << 32);
    (firm_gap(w, i, j, c) > 0.0 && draw > 0.25).then_some(c)
}

/// How far school `c`'s pull on him beats yours (with your offer, or less
/// without one) past half his commitment's hold, in appeal points: above 0
/// he is firm with it on most days (`firm_with`).
pub fn firm_gap(w: &World, i: usize, j: usize, c: usize) -> f64 {
    let mine = rec::appeal(w, i, j, None) - if offered_here(w, w.people[i].player.id) { 0.0 } else { 0.12 };
    rec::appeal(w, i, c, None) - mine - 0.5 * rec::commitment_hold(w, i)
}

/// The rules of a visit you'd set, and who it's with: (his index, your
/// program).
fn visit_check(w: &World, id: u32, kind: VisitKind, d: Date) -> Result<(usize, usize), String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such recruit.")?;
    match visit_rule(w, i, kind, d) {
        Some(why) => Err(why),
        None => Ok((i, j)),
    }
}

/// What he'd answer if you asked him to a visit on `d` now, without
/// setting it: the rules, then his yes or no (`set_visit`'s own). A talk
/// asks this when you invite him, so his words and the desk agree.
pub fn visit_reply(w: &World, id: u32, kind: VisitKind, d: Date) -> Result<String, String> {
    let (i, j) = visit_check(w, id, kind, d)?;
    answer(w, i, j, kind, d)
}

/// Sets a visit, if the rules allow it and he says yes. A no he gave
/// because he is firm with another school comes with your staff's read of
/// what might unsettle him (`case::unsettle`).
pub fn set_visit(w: &mut World, id: u32, kind: VisitKind, d: Date) -> Result<String, String> {
    // A visit you set stands while your staff plans the rest (SC6).
    let (i, j) = visit_check(w, id, kind, d)?;
    let reply = answer(w, i, j, kind, d);
    let reply = match (reply, firm_with(w, i, j, kind, d)) {
        (Err(no), Some(c)) => Err(format!("{no} {}", crate::world::folk::case::unsettle(w, i, j, c))),
        (r, _) => r,
    };
    record_visit(w, id, i, j, kind, d, reply)
}

/// Sets a visit he already said yes to in a talk: the rules checked again
/// (a date gone since), his word kept rather than asked again.
pub fn take_visit(w: &mut World, id: u32, kind: VisitKind, d: Date) -> Result<String, String> {
    let (i, j) = visit_check(w, id, kind, d)?;
    let first = w.people[i].name.split_whitespace().next().unwrap_or("He").to_string();
    record_visit(w, id, i, j, kind, d, Ok(yes_words(&first, kind, d)))
}

/// A visit's answer on the desk: set or declined, with its note.
fn record_visit(
    w: &mut World,
    id: u32,
    i: usize,
    j: usize,
    kind: VisitKind,
    d: Date,
    reply: Result<String, String>,
) -> Result<String, String> {
    let (state, text) = match &reply {
        Ok(t) => (VisitState::Set, t.clone()),
        Err(t) => (VisitState::Declined, t.clone()),
    };
    w.front_office.college.visits.push(Plan { id, kind, date: d, state, note: text.clone() });
    if kind == VisitKind::Home && state == VisitState::Set {
        crate::world::folk::dialogue::home_visit_set(w, id, j, d);
    }
    let name = w.people[i].name.clone();
    note(w, format!("{} for {name} on {}: {text}", kind.name(), date_text(d)), Some(id));
    reply
}

pub fn cancel_visit(w: &mut World, id: u32, kind: VisitKind) -> Result<String, String> {
    super::program(w).ok_or("You have no college job.")?;
    let v = w
        .front_office
        .college
        .visits
        .iter_mut()
        .find(|v| v.id == id && v.kind == kind && v.state == VisitState::Set)
        .ok_or("No such visit is set.")?;
    v.state = VisitState::Off;
    v.note = "You called it off.".into();
    if kind == VisitKind::Home {
        crate::world::folk::dialogue::home_visit_off(w, id, "You called it off.");
    }
    Ok(format!("{} called off.", kind.name()))
}

/// The day's visits happen: each on the rules of the day, with how it went.
fn run_visits(w: &mut World, j: usize, d: Date) {
    let due: Vec<usize> = w
        .front_office
        .college
        .visits
        .iter()
        .enumerate()
        .filter(|(_, v)| v.state == VisitState::Set && v.date == d)
        .map(|(k, _)| k)
        .collect();
    for k in due {
        let (id, kind) = (w.front_office.college.visits[k].id, w.front_office.college.visits[k].kind);
        let Some(i) = super::index_of(w, id) else {
            w.front_office.college.visits[k].state = VisitState::Off;
            continue;
        };
        // The rules of the day (a signature or a closed window ends it).
        // Sandbox mode's contact rules lift the window and the counts.
        let lift = w.sandbox(crate::world::sandbox::Switch::ContactRules);
        let p = &w.people[i];
        let off = if p.cal.signed.is_some() {
            Some("He signed before the day came.".to_string())
        } else if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) && !is_juco_recruit(&w.programs, p) {
            Some("He is no longer a recruit.".to_string())
        } else if !lift && !w.period(j, d).unofficial_visits() {
            Some("A dead period closed it.".to_string())
        } else if !lift
            && kind == VisitKind::Official
            && p.cal.visits.iter().any(|v| v.0 == j && v.2 == Visit::Official)
        {
            // One official visit to a school, and five in all to June 2023
            // (the rules re-checked on the day: your staff may have booked
            // one; SC6).
            Some("He already took his official visit to you.".to_string())
        } else if !lift
            && kind == VisitKind::Official
            && rec::official_cap(d)
                .is_some_and(|cap| p.cal.visits.iter().filter(|v| v.2 == Visit::Official).count() >= cap)
        {
            Some("He used all his official visits.".to_string())
        } else {
            None
        };
        if let Some(why) = off {
            if kind == VisitKind::Home {
                crate::world::folk::dialogue::home_visit_off(w, id, &why);
            }
            let v = &mut w.front_office.college.visits[k];
            v.state = VisitState::Off;
            v.note = why;
            continue;
        }
        // How it went: his own feel for the school shows on campus (the
        // same feel his signing day weighs), and a head coach's visit
        // shows the room.
        let lean = feel_word(w, i, j);
        w.kept.note_day(d, i);
        let p = &mut w.people[i];
        p.cal.visits.push((j, d, kind.visit()));
        let age = p.row_age();
        let school = w.programs[j].name(w.options.names).to_string();
        let (name, stars, pos) = (p.name.clone(), recruiting_stars(p), p.player.position);
        p.note(match kind {
            VisitKind::Official => format!("At {age} he took an official visit to {school}."),
            VisitKind::Unofficial => format!("At {age} he visited {school} unofficially, with his family."),
            VisitKind::Home => format!("At {age} {school}'s head coach visited him at home."),
            VisitKind::DropIn => format!("At {age} {school}'s coaches watched him practice."),
        });
        let text = match kind {
            VisitKind::Official => format!("{name} ({pos}) spent his official visit with you. {lean}"),
            VisitKind::Unofficial => format!("{name} ({pos}) came to campus with his family. {lean}"),
            VisitKind::Home => format!("You sat with {name}'s family at home. {lean}"),
            VisitKind::DropIn => format!("Your coaches watched {name} ({pos}) practice; his file has a new live look."),
        };
        let v = &mut w.front_office.college.visits[k];
        v.state = VisitState::Done;
        v.note = text.clone();
        tell(w, d, text, false);
        // Your case at the end of his official visit (talk facts L6).
        if kind == VisitKind::Official {
            crate::world::folk::reach::official_talk(w, id, j, d);
        }
        if kind == VisitKind::Official && stars >= 4 {
            let text = format!("{stars}-star {name} takes an official visit to {school}.");
            w.calendar.post(
                Event::new(d, Level::Recruiting, Kind::Visit, Loudness::Small, text)
                    .program(j)
                    .rule("NCAA: official visits"),
            );
        }
        match kind {
            VisitKind::Official => w.log.official_visits += 1,
            VisitKind::Unofficial => w.log.unofficial_visits += 1,
            _ => w.log.drop_ins += 1,
        }
    }
}

/// How a visit went, in his words: his own feel for the school, and his
/// family's where it is far from his.
fn feel_word(w: &World, i: usize, j: usize) -> String {
    let p = &w.people[i];
    let seed = rec::feel_seed(w, p);
    let side = crate::world::family_say::Side::of(w, p);
    let z = side.his_feel(seed, j);
    let family = side.their_feel(seed, j);
    let apart = match family - z {
        _ if p.family.decider == crate::world::background::Decider::Handler => "",
        x if x > FAMILY_APART => " His family liked it more than he did.",
        x if x < -FAMILY_APART => " His family left with more doubts than he did.",
        _ => "",
    };
    let his: &str = match z {
        z if z > 1.0 => "He came away sold on the place.",
        z if z > 0.3 => "He liked what he saw.",
        z if z > -0.3 => "He was polite, hard to read.",
        z if z > -1.0 => "He left lukewarm.",
        _ => "It didn't click for him.",
    };
    format!("{his}{apart}")
}

/// How far a family's feel for a school must sit from his to show on a
/// visit, in spreads. Proposed, not confirmed.
const FAMILY_APART: f64 = 1.2;

// --- Board, offers and the money ------------------------------------------------------------

pub(crate) fn offered_here(w: &World, id: u32) -> bool {
    w.front_office.college.board.iter().any(|t| t.id == id && t.offered.is_some() && t.pulled.is_none())
}

/// The NIL money a recruit weighs from your program `j` today (None for
/// another school). An offer carries only what you promise, as a real one
/// does: a scholarship offer needs no money behind it, so with no number
/// it is the scholarship alone (Cain's bug report, 2026-11-06), whoever
/// made the offer: your coordinator never names money (Cain 2026-11-08, "I
/// want the only offering control"). In two pots your collective deal
/// comes beside it (B18).
pub(crate) fn money_from(w: &World, j: usize, i: usize) -> Option<f64> {
    if super::program(w) != Some(j) {
        return None;
    }
    let id = w.people[i].player.id;
    let t = w.front_office.college.board.iter().find(|t| t.id == id);
    let years = t.map_or(0, |t| t.years);
    Some(t.and_then(promised).map_or(0.0, |(x, c)| weighed(w, i, x, c)) * term_weight(w, i, years))
}

/// Your two yearly numbers on a recruit as you set them, (the school's, the
/// collective's); before July 2025 the first is all of it.
pub fn numbers(w: &World, id: u32) -> (Option<f64>, Option<f64>) {
    w.front_office.college.board.iter().find(|t| t.id == id).map_or((None, None), |t| (t.nil, t.nil_coll))
}

/// What two numbers of yours would weigh with recruit `i`, on the term you
/// offer him ([`money_from`] for numbers you haven't set).
pub(crate) fn money_at(w: &World, i: usize, (nil, coll): (Option<f64>, Option<f64>)) -> f64 {
    let years = promise_years(w, w.people[i].player.id);
    weighed(w, i, nil.unwrap_or(0.0), coll.unwrap_or(0.0)) * term_weight(w, i, years)
}

/// The same for a transfer, on the term of your offer to him.
pub(crate) fn portal_money_at(w: &World, i: usize, school: f64, coll: f64) -> f64 {
    let j = super::program(w).unwrap_or(0);
    weighed(w, i, school, coll) * term_weight(w, i, portal_years(w, j, w.people[i].player.id))
}

/// What your term weighs with him against one year of the same money (the
/// new NIL scheme, item 12): his own read of a guarantee.
fn term_weight(w: &World, i: usize, years: u8) -> f64 {
    crate::world::nil_bid::term_weight(crate::world::nil_bid::guarantee(&w.people[i]), years)
}

/// Your promise to a recruit as he'd be paid it a year (his numbers, NIL
/// Go clearing your collective deal) and its term as he takes it: the
/// multi-year deal he signs with you (item 12).
pub(crate) fn signee_term(w: &World, j: usize, i: usize) -> Option<(u8, f64)> {
    if super::program(w) != Some(j) || !ncaa::two_pots(w.today) {
        return None;
    }
    let id = w.people[i].player.id;
    let t = w.front_office.college.board.iter().find(|t| t.id == id)?;
    let years = crate::world::nil_bid::term_taken(crate::world::nil_bid::guarantee(&w.people[i]), t.years);
    let amount = promised(t).map_or(0.0, |(x, c)| weighed(w, i, x, c));
    (years >= 2 && amount > 0.0).then_some((years, amount))
}

/// The years on your promise to a recruit (item 12); 0 with none.
pub(crate) fn promise_years(w: &World, id: u32) -> u8 {
    w.front_office.college.board.iter().find(|t| t.id == id).map_or(0, |t| t.years)
}

/// The term of your portal offer to `id` at program `j` (item 12); 0 when
/// it isn't yours.
pub(crate) fn portal_years(w: &World, j: usize, id: u32) -> u8 {
    if super::program(w) != Some(j) {
        return 0;
    }
    w.front_office.college.portal.iter().find(|t| t.id == id && t.offered.is_some()).map_or(0, |t| t.years)
}

/// A buyout program `j` paid to bring `id` in (item 12): yours comes out
/// of this money year's revenue share.
pub(crate) fn paid_buyout(w: &mut World, j: usize, id: u32, amount: f64) {
    if super::program(w) == Some(j) {
        let year = crate::world::nil_bid::deal_year(w.today);
        w.front_office.college.buyouts.push((id, amount, year));
    }
}

/// Sets the years of your NIL offer to a recruit on your board or a
/// transfer you chase, or offers one of your players a multi-year deal on
/// what he has now (the new NIL scheme, item 12). A recruit or transfer
/// weighs the guarantee as he decides; a player of yours answers at once:
/// he takes it if he values a guarantee, and from then on his deal can be
/// raised but not lowered until it runs out, and leaving owes half of what
/// is left. 1 is one year at a time.
pub fn set_term(w: &mut World, id: u32, years: u8) -> Result<String, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    if !ncaa::two_pots(w.today) {
        return Err("Multi-year NIL deals come with revenue sharing, from 1 July 2025.".into());
    }
    if !(1..=4).contains(&years) {
        return Err("A deal runs one to four years.".into());
    }
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let name = w.people[i].name.clone();
    let words = |n: u8| if n >= 2 { format!("guaranteed for {n} years") } else { "one year at a time".to_string() };
    let on_roster = w.people[i].college == Some(j) && w.people[i].stage == Stage::College;
    if !on_roster {
        let desk = &mut w.front_office.college;
        if let Some(t) = desk.board.iter_mut().find(|t| t.id == id) {
            t.years = years;
            return Ok(format!("Your NIL promise to {name} is {}.", words(years)));
        }
        if let Some(t) = desk.portal.iter_mut().find(|t| t.id == id) {
            t.years = years;
            return Ok(format!("Your NIL offer to {name} is {}.", words(years)));
        }
        return Err("He isn't on your board, your portal list or your roster.".into());
    }
    let year = deals_year(w);
    let now = w.people[i].cal.nil_deal.filter(|d| d.contract() && d.last() >= year);
    if let Some(d) = now {
        return Err(format!("His deal is already guaranteed through the {} money year.", d.last()));
    }
    if years < 2 {
        return Ok(format!("{name} stays on a one-year deal."));
    }
    // The seasons his money years pay for, from the first one on.
    let seasons = crate::world::eligibility::seasons_open(w, &w.people[i], w.programs[j].division, year);
    if (seasons as u8) < years {
        return Err(format!("He has {seasons} seasons left to play."));
    }
    fill_deals(w);
    let (s, c) = deal_of(w, id).unwrap_or((0.0, 0.0));
    let amount = s + coll_cleared(w, j, id, c);
    if amount <= 0.0 {
        return Err("Set his deal first: a multi-year deal guarantees the money he has.".into());
    }
    let gv = crate::world::nil_bid::guarantee(&w.people[i]);
    if crate::world::nil_bid::term_taken(gv, years) < 2 {
        let text = format!("{name} would rather sign one year at a time and sell himself again next year.");
        return Ok(text);
    }
    let p = &mut w.people[i];
    p.cal.nil_deal = Some(crate::world::nil_bid::NilDeal {
        year,
        amount,
        kind: crate::world::nil_bid::DealKind::Keep,
        through: year + years as i32 - 1,
    });
    let age = p.row_age();
    p.note(format!("At {age} he signed a multi-year NIL deal: {} a year for {years} years.", dollars(amount)));
    Ok(format!("{name} signed for {} a year, {}.", dollars(amount), words(years)))
}

/// The money year your player's multi-year deal runs through, and what it
/// guarantees him a year, while it has years to pay (item 12).
pub fn contract_of(w: &World, id: u32) -> Option<(i32, f64)> {
    let i = super::index_of(w, id)?;
    let year = deals_year(w);
    w.people[i].cal.nil_deal.filter(|d| d.contract() && d.last() >= year).map(|d| (d.last(), d.amount))
}

/// What a recruit weighs from your numbers (B18): in two pots your
/// revenue share plus your collective deal as NIL Go would clear it (every
/// NIL dollar is yours, Cain 2026-11-07); before July 2025 one number is
/// all of it.
fn weighed(w: &World, i: usize, school: f64, coll: f64) -> f64 {
    if coll <= 0.0 {
        return school;
    }
    // Sandbox mode's NIL Go switch: your deal clears in full.
    if ncaa::two_pots(w.today) && rec::nil_go_free(w).is_none() {
        let Some(j) = super::program(w) else { return school + coll };
        school + rec::nil_go(w.today, coll, rec::go_top_recruit(w, j, &w.people[i]))
    } else {
        school + coll
    }
}

/// Whether a person can be recruited by you now.
pub fn recruitable(w: &World, i: usize) -> Result<(), String> {
    let p = &w.people[i];
    let sign_year = rec::next_class(w);
    let hs = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool);
    if !(hs || is_juco_recruit(&w.programs, p)) {
        return Err(format!("{} isn't a high school or junior college recruit.", p.name));
    }
    if hs && p.class_of > sign_year + 2 {
        return Err("Too young: staffs recruit from the sophomore class up.".into());
    }
    if hs && p.class_of < sign_year && !late_recruit(p) {
        return Err("His class has signed.".into());
    }
    Ok(())
}

/// A recruit nobody signed in February who is still looking (lane B): he
/// can sign on a late signing day until summer enrollment.
pub fn late_recruit(p: &crate::world::Person) -> bool {
    p.cal.late && p.cal.signed.is_none() && matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::College)
}

/// The late signing days still to come (lane B): the next one and the
/// last, summer enrollment, while the late recruits are looking.
pub fn late_days(w: &World) -> Option<(Date, Date)> {
    let l = w.late_signing.as_ref()?;
    let mut d = w.today.add(1).max(l.from.add(1));
    while d < l.last && d.weekday() != crate::calendar::Weekday::Wed {
        d = d.add(1);
    }
    Some((d.min(l.last), l.last))
}

pub fn add(w: &mut World, id: u32) -> Result<String, String> {
    super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    recruitable(w, i)?;
    if w.front_office.college.board.iter().any(|t| t.id == id) {
        return Err("He's on your board already.".into());
    }
    let today = w.today;
    let seen = standing(&w.programs, &w.people[i], super::program(w).unwrap());
    w.front_office.college.board.push(Target {
        id,
        added: today,
        by: Source::You,
        offered: None,
        pulled: None,
        priority: false,
        nil: None,
        nil_coll: None,
        years: 0,
        why: None,
        seen,
    });
    Ok(format!("{} is on your board.", w.people[i].name))
}

pub fn remove(w: &mut World, id: u32) -> Result<String, String> {
    let desk = &w.front_office.college;
    let t = desk.board.iter().find(|t| t.id == id).ok_or("He isn't on your board.")?;
    if t.offered.is_some() && t.pulled.is_none() {
        return Err("Pull his offer first.".into());
    }
    w.front_office.college.board.retain(|t| t.id != id);
    Ok("Taken off your board.".into())
}

/// Moves a recruit to place `to` (0 = top) on your board.
pub fn reorder(w: &mut World, id: u32, to: usize) -> Result<String, String> {
    need(w, Duty::Board)?;
    let b = &mut w.front_office.college.board;
    let k = b.iter().position(|t| t.id == id).ok_or("He isn't on your board.")?;
    let t = b.remove(k);
    let to = to.min(b.len());
    b.insert(to, t);
    Ok(format!("Moved to No. {}.", to + 1))
}

/// The most targets the head coach can give his own time (proposed, not
/// confirmed: about a class and a half; a real head coach closes on the
/// top of the board).
pub const PRIORITY_MAX: usize = 35;

pub fn set_priority(w: &mut World, id: u32, on: bool) -> Result<String, String> {
    need(w, Duty::Board)?;
    let n = w.front_office.college.board.iter().filter(|t| t.priority && t.id != id).count();
    // Sandbox mode's hours switch: your own time for every target.
    if on && n >= PRIORITY_MAX && !w.sandbox(crate::world::sandbox::Switch::YourHours) {
        return Err(format!("You can give your own time to {PRIORITY_MAX} targets at most."));
    }
    let t = w.front_office.college.board.iter_mut().find(|t| t.id == id).ok_or("He isn't on your board.")?;
    t.priority = on;
    Ok(if on { "He's one of yours: you'll give him your own time." } else { "His position coach leads." }.into())
}

/// The note of a recruit's first offer, which says whether he had one.
pub(crate) const FIRST_OFFER: &str = "he got his first college offer";

/// What your offer to a recruit is called: a scholarship, or a roster place
/// at a school that gives none (`ncaa::offer_word`, the season he arrives).
pub fn offer_word(w: &World, j: usize) -> &'static str {
    ncaa::offer_word(&w.programs[j], w.year + 1)
}

/// A scholarship offer. A recruit off your board goes on it.
pub fn offer(w: &mut World, id: u32) -> Result<String, String> {
    let j = need(w, Duty::Board)?;
    let text = offer_at(w, j, id, Source::You, None)?;
    // Your film look, and any coach of yours it overrules (SK25, SK28).
    super::chain::on_offer(w, id);
    let yes = offer_check(w, j, id).map(|t| format!(" {t}")).unwrap_or_default();
    Ok(text + &yes)
}

/// Whether you can offer him today, whoever he is to you, or why not.
pub fn offer_rule(w: &World, id: u32) -> Result<(), String> {
    offer_open(w, need(w, Duty::Board)?, id).map(|_| ())
}

/// Whether the offers you have out are yours to pull today: the board is
/// yours and he hasn't signed.
pub fn pull_rule(w: &World, id: u32) -> Result<(), String> {
    let j = need(w, Duty::Board)?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    not_signed_here(w, j, i)
}

fn not_signed_here(w: &World, j: usize, i: usize) -> Result<(), String> {
    if w.people[i].cal.signed.is_some_and(|s| s.program == j) {
        return Err("He signed his letter with you: only a release frees him.".into());
    }
    Ok(())
}

/// Who he is to an offer from program `j`: his place in the world, or why
/// he can't be offered.
pub(crate) fn offer_open(w: &World, j: usize, id: u32) -> Result<usize, String> {
    let i = super::index_of(w, id).ok_or("No such player.")?;
    recruitable(w, i)?;
    // A junior college mover has played college football: a transfer.
    if w.people[i].stage == Stage::College {
        no_transfers(w, j)?;
    }
    if !crate::world::recruiting::can_admit(&w.programs[j], &w.people[i]) {
        return Err(NO_FILE.into());
    }
    match w.people[i].cal.signed {
        Some(s) if s.program != j => {
            Err(format!("He signed with {}: a signed letter binds him.", w.program_name(s.program)))
        }
        Some(_) => Err("He has signed with you.".into()),
        None => Ok(i),
    }
}

/// An offer the chain brought you, signed (SK26): it goes out whoever
/// holds the board, marked as your staff's with the coach's word.
pub(crate) fn offer_by_chain(w: &mut World, j: usize, id: u32, why: String) -> Result<String, String> {
    offer_at(w, j, id, Source::Coordinator, Some(why))
}

fn offer_at(w: &mut World, j: usize, id: u32, by: Source, why: Option<String>) -> Result<String, String> {
    let i = offer_open(w, j, id)?;
    let today = w.today;
    if !w.front_office.college.board.iter().any(|t| t.id == id) {
        add(w, id)?;
    }
    let t = w.front_office.college.board.iter_mut().find(|t| t.id == id).unwrap();
    if t.offered.is_some() && t.pulled.is_none() {
        return Err("He holds your offer already.".into());
    }
    t.offered = Some(today);
    t.pulled = None;
    t.by = by;
    t.why = why;
    // An offer back after its date took the place away: the date meant less
    // than you said (exploding offers).
    crate::world::deadlines::yours::came_back(w, id, j);
    // He hears it now: the offer is on his list, and an early one is remembered.
    let sign_year = rec::next_class(w);
    let word = offer_word(w, j);
    w.kept.note_day(today, i);
    let p = &mut w.people[i];
    if !p.cal.offers.contains(&j) {
        p.cal.offers.push(j);
    }
    // A pulled offer leaves his lists, so his history says whether he has
    // had a first one already.
    let first =
        p.cal.early_offers.is_empty() && p.cal.offers.len() <= 1 && !p.notes.iter().any(|n| n.contains(FIRST_OFFER));
    // An offer before his class's first commitment wave (his junior
    // spring) is an early one, as the staffs' dated offers to his class
    // are (their last pass comes at junior days): he remembers who came
    // first, and his file lists it in order.
    if (p.class_of > sign_year || today < rec::first_wave(p.class_of)) && !p.cal.early_offers.iter().any(|o| o.0 == j) {
        p.cal.early_offers.push((j, today));
    }
    let school = w.programs[j].name(w.options.names).to_string();
    let age = p.row_age();
    if first {
        p.note(format!("At {age} {FIRST_OFFER}, a {word} from {school}."));
    } else {
        p.note(format!("At {age} {school} offered him a {word}."));
    }
    let (name, pos, stars) = (p.name.clone(), p.player.position, recruiting_stars(p));
    note(w, format!("Offered {name} ({pos}) a {word}."), Some(id));
    if stars >= 4 {
        w.calendar.post(
            Event::new(
                today,
                Level::Recruiting,
                Kind::Offer,
                Loudness::Small,
                format!("{school} offers {stars}-star {pos} {name}."),
            )
            .program(j),
        );
    }
    // Your find, if the world still rates him low (Ground lane G4).
    crate::world::ground::finds::on_offer(w, j, id, today);
    let gpa = rec::eligibility_gpa(w.people[i].bg.gpa, w.people[i].cal.test_score, w.people[i].class_of);
    let warn = if rec::ncaa_tier(w.programs[j].division, gpa) == rec::Eligibility::NonQualifier {
        " His transcript is under the academic line today: he can't sign unless it comes up."
    } else {
        match w.programs[j].admits(w.people[i].bg.gpa) {
            Admit::Clean => "",
            Admit::Special => {
                " His transcript is under your school's own bar: he'd be one of the class's few exceptions."
            }
            Admit::No => {
                " Your admissions office won't take his transcript as it stands: he can't sign unless it comes up."
            }
        }
    };
    Ok(format!("Offer out to {name}.{warn}"))
}

/// Pulls an offer. A commitment goes with it.
pub fn pull(w: &mut World, id: u32) -> Result<String, String> {
    let j = need(w, Duty::Board)?;
    let (text, free) = pull_at(w, j, id, true)?;
    // A coach of yours who wanted him is overruled, unless the offer was
    // the old staff's and your fresh start is on.
    super::chain::on_pull(w, id, !free);
    Ok(text)
}

/// A pull your staff asked for, signed (SK26).
pub(crate) fn pull_by_chain(w: &mut World, j: usize, id: u32) -> Result<String, String> {
    pull_at(w, j, id, true).map(|x| x.0)
}

/// The last day of your fresh start at this job, while it lasts.
pub fn fresh_until(w: &World) -> Option<Date> {
    w.front_office.college.fresh_until.filter(|&d| w.today <= d)
}

/// Whether pulling this offer costs you nothing: an offer the old staff
/// made, pulled in your fresh start (a new staff resets the board).
pub fn free_pull(w: &World, t: &Target) -> bool {
    t.by == Source::Inherited && t.offered.is_some() && t.pulled.is_none() && fresh_until(w).is_some()
}

/// The old staff's offers still out to recruits who haven't signed:
/// (id, committed to you), in board order.
pub fn inherited_out(w: &World) -> Vec<(u32, bool)> {
    let Some(j) = super::program(w) else { return Vec::new() };
    let board = &w.front_office.college.board;
    let at = indices(w, &board.iter().map(|t| t.id).collect::<Vec<_>>());
    board
        .iter()
        .filter(|t| t.by == Source::Inherited && t.offered.is_some() && t.pulled.is_none())
        .filter_map(|t| {
            let p = &w.people[*at.get(&t.id)?];
            (p.cal.signed.is_none()).then(|| (t.id, p.cal.commit.is_some_and(|c| c.0 == j)))
        })
        .collect()
}

/// Pulls several offers at once (the board's ticks): each one a pull as
/// above, in one line for the desk.
pub fn pull_many(w: &mut World, ids: &[u32]) -> Result<String, String> {
    let j = need(w, Duty::Board)?;
    // Pulled, commitments among them, not free, commitments among those, held none.
    let mut c = [0usize; 5];
    for &id in ids {
        let committed = super::index_of(w, id).is_some_and(|i| w.people[i].cal.commit.is_some_and(|c| c.0 == j));
        match pull_at(w, j, id, false) {
            Ok((_, free)) => {
                super::chain::on_pull(w, id, !free);
                c[0] += 1;
                c[1] += committed as usize;
                c[2] += !free as usize;
                c[3] += (committed && !free) as usize;
            }
            Err(_) => c[4] += 1,
        }
    }
    if c[0] == 0 {
        return Err("None of them holds an offer you can pull.".into());
    }
    let text = pulled_words(c);
    note(w, text.clone(), None);
    Ok(text)
}

/// Pulls every offer the old staff made that is still out (the fresh
/// start's reset): the commitments too, unless `keep_commits`. The
/// recruits pulled leave your board, so the board left is yours.
pub fn reset_board(w: &mut World, keep_commits: bool) -> Result<String, String> {
    need(w, Duty::Board)?;
    let ids: Vec<u32> = inherited_out(w).into_iter().filter(|&(_, c)| !keep_commits || !c).map(|x| x.0).collect();
    if ids.is_empty() {
        return Err("No offer of the old staff's is still out.".into());
    }
    let text = pull_many(w, &ids)?;
    w.front_office.college.board.retain(|t| !(t.pulled.is_some() && ids.contains(&t.id)));
    drop_signed_elsewhere(w, super::program(w).unwrap_or(usize::MAX));
    Ok(format!("{text} They're off your board."))
}

/// Takes off the board every inherited name who signed with another school:
/// a signed letter binds him, so the old staff's offer to him is no
/// business of yours. Commitments elsewhere stay (they can flip).
fn drop_signed_elsewhere(w: &mut World, j: usize) {
    let ids: Vec<u32> = w.front_office.college.board.iter().map(|t| t.id).collect();
    let at = indices(w, &ids);
    let (people, programs) = (&w.people, &w.programs);
    w.front_office.college.board.retain(|t| {
        t.by != Source::Inherited
            || !at.get(&t.id).is_some_and(|&i| matches!(standing(programs, &people[i], j), Standing::SignedElsewhere))
    });
}

/// A new save that starts with no offers out (the setup's switch): the
/// old staff's offers to every recruit who hasn't signed are pulled on
/// your first day, commitments with them, and leave your board, so you
/// build your own. Returns (offers pulled, commitments among them).
pub fn start_clean(w: &mut World) -> (usize, usize) {
    let Some(j) = ready(w) else { return (0, 0) };
    let out = inherited_out(w);
    let commits = out.iter().filter(|x| x.1).count();
    let mut n = 0;
    for &(id, _) in &out {
        if pull_at(w, j, id, false).is_ok() {
            n += 1;
        }
    }
    let gone: Vec<u32> = out.iter().map(|x| x.0).collect();
    w.front_office.college.board.retain(|t| !gone.contains(&t.id));
    drop_signed_elsewhere(w, j);
    if n > 0 {
        let today = w.today;
        let school = w.programs[j].name(w.options.names).to_string();
        let held = if commits > 0 { format!(", {} with them", count(commits, "commitment")) } else { String::new() };
        tell(
            w,
            today,
            format!(
                "A clean board: {school}'s {} from before you came {} pulled on your first day{held}. A new staff resets the board, so no recruit or high school coach holds it against you. The players who signed stay signed.",
                count(n, "offer"),
                if n == 1 { "was" } else { "were" }
            ),
            false,
        );
        note(w, format!("Started with a clean board: {} pulled{held}.", count(n, "offer")), None);
    }
    (n, commits)
}

/// The desk's line for a bulk pull: [pulled, commitments among them, not
/// free, commitments among those, held no offer].
fn pulled_words([n, commits, costly, costly_commits, skipped]: [usize; 5]) -> String {
    let mut text = format!("Pulled {}", count(n, "offer"));
    if commits > 0 {
        text += &format!(", {} with them", count(commits, "commitment"));
    }
    text += ".";
    let schools = if costly_commits > 0 { " A pulled commitment's high school remembers." } else { "" };
    if costly == 0 {
        text += " They were the old staff's: a new staff resets the board, and it costs you nothing.";
    } else if costly < n {
        let free = n - costly;
        text += &format!(
            " {} the old staff's and cost nothing; the rest were yours.{schools}",
            if free == 1 { "One was".to_string() } else { format!("{free} were") }
        );
    } else {
        text += schools;
    }
    if skipped > 0 {
        text += &format!(" {} held no offer to pull.", count(skipped, "other"));
    }
    text
}

/// One pull: the offer leaves his list (an early one too, so it doesn't
/// come back at the next signing stage), a commitment goes with it. Off
/// your fresh start, a pulled commitment cools his high school toward you
/// and makes the news; `log` writes the desk's line. Returns the words and
/// whether it was free.
fn pull_at(w: &mut World, j: usize, id: u32, log: bool) -> Result<(String, bool), String> {
    let i = super::index_of(w, id).ok_or("No such player.")?;
    not_signed_here(w, j, i)?;
    let today = w.today;
    let fresh = fresh_until(w).is_some();
    // A commitment your class has no place for (J16): pulling his offer is
    // telling him so, in time for him to find another school.
    let no_room = super::class_places::over(w).contains(&id);
    let t = w.front_office.college.board.iter_mut().find(|t| t.id == id).ok_or("He isn't on your board.")?;
    if t.offered.is_none() || t.pulled.is_some() {
        return Err("He holds no offer from you.".into());
    }
    let free = fresh && t.by == Source::Inherited;
    t.pulled = Some(today);
    t.priority = false;
    let told = no_room && !free && w.people[i].cal.commit.is_some_and(|c| c.0 == j);
    if told {
        t.seen = Standing::Open;
    }
    // A day running on the offer goes with it.
    crate::world::deadlines::yours::pulled(w, id, j);
    if told {
        super::class_places::no_place(w, i, j, today, super::class_places::Told::You);
        let name = w.people[i].name.clone();
        let text = format!(
            "Told {name} there's no place for him in the class; his commitment is over. He has time to find another school, and his family and high school coach heard it from you."
        );
        if log {
            note(w, text.clone(), Some(id));
        }
        super::class_places::refresh_over(w);
        return Ok((text, free));
    }
    let school = w.programs[j].name(w.options.names).to_string();
    let p = &mut w.people[i];
    p.cal.offers.retain(|&x| x != j);
    // An early offer pulled is gone too: the next signing stage puts every
    // early offer back on his list, and the first school to offer keeps an
    // edge with him.
    p.cal.early_offers.retain(|o| o.0 != j);
    let committed = p.cal.commit.is_some_and(|c| c.0 == j);
    let age = p.row_age();
    let name = p.name.clone();
    let mut text =
        if free { format!("Pulled the old staff's offer to {name}.") } else { format!("Pulled the offer to {name}.") };
    if committed {
        let blue = recruiting_stars(p) >= 4;
        p.cal.commit = None;
        w.log.decommits += 1;
        w.log.blue_broken += blue as u32;
        if free {
            // A new staff going through the commitments it inherited: the
            // kid and his coach know how a coaching change goes.
            p.note(format!(
                "At {age} {school}'s new staff pulled the offer the old staff had made, and his commitment with it."
            ));
            text = format!(
                "Pulled the old staff's offer to {name}; his commitment is over. A new staff resets the board: it costs you nothing."
            );
        } else {
            p.note(format!("At {age} {school} pulled its offer, and his commitment with it."));
            text = format!(
                "Pulled the offer to {name}; his commitment is over. His high school's staff won't forget it soon."
            );
            pulled_commit_cost(w, j, i);
        }
        if let Some(t) = w.front_office.college.board.iter_mut().find(|t| t.id == id) {
            t.seen = Standing::Open;
        }
    } else if free {
        p.note(format!("At {age} {school}'s new staff pulled the offer the old staff had made."));
    } else {
        p.note(format!("At {age} {school} pulled its offer."));
    }
    if log {
        note(w, text.clone(), Some(id));
    }
    // A commitment ended makes room: the men without a place are read again.
    if committed {
        super::class_places::refresh_over(w);
    }
    Ok((text, free))
}

/// A pulled commitment's share of a story with recruits: a three-star's
/// pull weighs on the program's recruiting read about as a middling bad
/// story does, fading by half a week (`Program::story_push`). Proposed,
/// not confirmed.
const PULL_STORY: f32 = 0.006;

/// A commitment pulled is rivals' material with every recruit for a few
/// weeks (`Program::story_push`, read by every recruit's appeal).
pub(crate) fn pull_story(w: &mut World, j: usize, stars: u8) {
    let prog = &mut w.programs[j];
    prog.story_push = (prog.story_push - PULL_STORY * stars.max(1) as f32 / 3.0).max(-0.05);
}

/// What pulling a commitment's offer costs program `j` on your desk: his
/// high school's staff remembers (its pipeline cools), a three-star or
/// better makes the news, and the story is rivals' material with every
/// recruit for a few weeks (`pull_story`, shared with an AI staff's push
/// for a transfer, `portal_room`).
fn pulled_commit_cost(w: &mut World, j: usize, i: usize) {
    let today = w.today;
    let (hs, id, name) = (w.people[i].hs, w.people[i].player.id, w.people[i].name.clone());
    let stars = recruiting_stars(&w.people[i]);
    if let Some(e) = w.programs[j].hs_pipeline.get_mut(&hs) {
        e.0 *= 0.85;
    }
    pull_story(w, j, stars);
    if stars >= 3 {
        let school = w.programs[j].name(w.options.names).to_string();
        w.calendar.post(
            Event::new(
                today,
                Level::Recruiting,
                Kind::Commitment,
                Loudness::Small,
                format!("{school} pulls its offer to {stars}-star commit {name}."),
            )
            .program(j)
            .person(id, &name),
        );
    }
}

/// Why these two numbers can't be your promise to him today: the era, your
/// school's own rule, the pots there are and what your budget has left.
pub(crate) fn promise_rule(w: &World, j: usize, id: u32, nil: Option<f64>, coll: Option<f64>) -> Result<(), String> {
    if !ncaa::nil_era(w.today.year()) && !(w.today >= Date::ymd(ncaa::NIL_START, 7, 1)) {
        return Err("NIL deals are allowed from 1 July 2021.".into());
    }
    academy_nil(w, j)?;
    super::index_of(w, id).ok_or("No such player.")?;
    // Only your budget limits the numbers (minor bug 61).
    if nil.is_some_and(|x| x < 0.0) || coll.is_some_and(|x| x < 0.0) {
        return Err("A promise can't be below nothing.".into());
    }
    if coll.is_some() && !ncaa::two_pots(w.today) {
        return Err("Before 1 July 2025 the collective's money is one pot: promise one number.".into());
    }
    let b = budget(w, j);
    let before = w.front_office.college.board.iter().find(|t| t.id == id).and_then(promised);
    let (cur_s, cur_c) = before.unwrap_or((0.0, 0.0));
    // Your hunt draws on what you set aside for him (SK67).
    let banked = if crate::world::hunt::is_yours(w, id) { b.hunt } else { 0.0 };
    if let Some(x) = nil
        && !b.fits_new(x - cur_s - banked)
    {
        return Err(b.short_new());
    }
    if let Some(x) = coll
        && !b.fits_coll(x - cur_c)
    {
        return Err(format!("That's more than the {} left in the collective.", dollars(b.coll_left.max(0.0))));
    }
    Ok(())
}

/// Writes your two numbers for a recruit down, the rules asked already
/// (`promise_rule`): what he says to them is the caller's (a coach you sent
/// has his answer, `errands`). Your promise as it stands now.
pub(crate) fn put_promise(
    w: &mut World,
    id: u32,
    nil: Option<f64>,
    coll: Option<f64>,
) -> Result<Option<(f64, f64)>, String> {
    // A number for a recruit off your board puts him on it, as an offer does.
    if (nil.is_some() || coll.is_some()) && !w.front_office.college.board.iter().any(|t| t.id == id) {
        add(w, id)?;
    }
    let t = w.front_office.college.board.iter_mut().find(|t| t.id == id).ok_or("He isn't on your board.")?;
    t.nil = nil;
    t.nil_coll = coll;
    Ok(promised(t))
}

/// Your NIL promise to a recruit: the revenue share and, in two pots, the
/// collective deal (every NIL dollar is yours, Cain 2026-11-07). None in
/// both: no money, the scholarship alone. Each call sets both numbers.
pub fn set_promise(w: &mut World, id: u32, nil: Option<f64>, coll: Option<f64>) -> Result<String, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    promise_rule(w, j, id, nil, coll)?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let two = ncaa::two_pots(w.today);
    let before = w.front_office.college.board.iter().find(|t| t.id == id).and_then(promised);
    let after = put_promise(w, id, nil, coll)?;
    // He answers at once (N1); his decision keeps its own clock.
    let r = promise_reaction(w, i, j, before, after);
    let said = remember(w, r);
    // Enough for him, he commits now (the satisfaction bar).
    let yes = offer_check(w, j, id).map(|t| format!(" {t}")).unwrap_or_default();
    Ok(match after {
        Some((x, c)) if two => {
            format!(
                "Your promise: {} revenue share and a {} collective deal a year. {said}{yes}",
                dollars(x),
                dollars(c)
            )
        }
        Some((x, _)) => format!("Your NIL promise: {} a year. {said}{yes}", dollars(x)),
        None => format!("No money promised: your offer is the {} alone. {said}{yes}", offer_word(w, j)),
    })
}

/// The most one yearly number for him from you could be today (recruit
/// negotiation, gap 3): what is left in your NIL budget (the revenue share
/// in two pots) with what you already hold out to him, which the new
/// number replaces, and your hunt's money set aside for him, as
/// `set_promise` and `portal_offer` check it. None with no college job or
/// the budget lifted.
pub fn money_room(w: &World, id: u32) -> Option<f64> {
    let j = super::program(w)?;
    let b = budget(w, j);
    if b.unlimited {
        return None;
    }
    let desk = &w.front_office.college;
    let held = match desk.portal.iter().find(|t| t.id == id && !t.settled) {
        Some(t) => t.nil.unwrap_or(0.0),
        None => {
            let cur = desk.board.iter().find(|t| t.id == id).and_then(promised).map_or(0.0, |x| x.0);
            cur + if crate::world::hunt::is_yours(w, id) { b.hunt } else { 0.0 }
        }
    };
    Some((b.for_new + held).max(0.0))
}

/// Your NIL money this year, and where it is going.
#[derive(Clone, Copy, Debug, Default)]
pub struct Budget {
    /// The collective's money and the school's revenue share together.
    pub total: f64,
    pub revenue_share: f64,
    pub collective: f64,
    /// The two pots are apart (from July 1, 2025; B18): the school's
    /// revenue share and the collective's booster money, each yours to hand
    /// out (Cain 2026-11-07); NIL Go reviews the collective's deals.
    pub two_pots: bool,
    /// The revenue share in two pots, the whole collective before.
    pub yours: f64,
    /// Your collective deals for the roster, as NIL Go clears them (two
    /// pots only).
    pub collective_roster: f64,
    /// What NIL Go holds back from them, over the players' ranges.
    pub nil_go_held: f64,
    /// Your roster's deals (the revenue share in two pots).
    pub roster: f64,
    /// Promised to recruits who hold your offer or signed it (paid once
    /// they arrive).
    pub recruits: f64,
    /// Offered to portal targets.
    pub portal: f64,
    /// Set aside for your hunt and not yet promised to him (SK67).
    pub hunt: f64,
    pub left: f64,
    /// The part of `yours` only players who finished a season here may be
    /// paid from (the college sports law's retention fund, once signed).
    pub retention: f64,
    /// What of `left` a recruit, a transfer or a man who hasn't finished a
    /// season here can still be paid: `left` itself without the fund.
    pub for_new: f64,
    /// The collective's pot in two pots, as you hand it out: your roster's
    /// collective deals as written, recruits' and portal targets'.
    pub coll_roster: f64,
    pub coll_recruits: f64,
    pub coll_portal: f64,
    pub coll_left: f64,
    /// Sandbox mode's NIL budget switch (a test switch) on your program:
    /// you can offer past `left`, `coll_left` and the revenue-sharing cap;
    /// both stay the true figures and go below nothing.
    pub unlimited: bool,
}

impl Budget {
    /// Does `more` new money fit in your revenue share (or the one pot
    /// before July 2025)? Always, with the budget lifted.
    pub fn fits(&self, more: f64) -> bool {
        self.unlimited || more <= self.left + 1.0
    }

    /// Does `more` new money for a man who hasn't finished a season here (a
    /// recruit, a transfer) fit? He can't be paid from the retention fund.
    pub fn fits_new(&self, more: f64) -> bool {
        self.unlimited || more <= self.for_new + 1.0
    }

    /// Why new money for a newcomer doesn't fit.
    pub fn short_new(&self) -> String {
        let what = if self.two_pots { "revenue share" } else { "NIL budget" };
        if self.for_new < self.left - 0.5 {
            return format!(
                "That's more than the {} left for newcomers: the rest of your revenue share is the retention fund, \
                 only for players who finished a season with you.",
                dollars(self.for_new.max(0.0))
            );
        }
        format!("That's more than the {} left in your {what}.", dollars(self.left.max(0.0)))
    }

    /// Does `more` new money fit in the collective's pot? Always, with the
    /// budget lifted.
    pub fn fits_coll(&self, more: f64) -> bool {
        self.unlimited || more <= self.coll_left + 1.0
    }
}

/// Whether one of your players came after the last season (a transfer who
/// landed, an early enrollee): on July 1 he hasn't finished a season with
/// you, so the retention fund can't pay him. From July 1 the next deals are
/// for the July after the season he is about to play.
pub(crate) fn newcomer(w: &World, p: &crate::world::Person) -> bool {
    let year = deals_year(w);
    year == w.today.year() && (p.cal.nil_role.is_some() || p.class_of >= year)
}

pub fn budget(w: &World, j: usize) -> Budget {
    let prog = &w.programs[j];
    let total = prog.collective.budget;
    let two_pots = ncaa::two_pots(w.today);
    let revenue_share = ncaa::school_pot(prog, w.today);
    let desk = &w.front_office.college;
    // The deals of players still on the roster; deals stand from year to
    // year (`fill_deals`).
    // A man out of eligibility holds no room (`on_payroll`).
    let roster_ids: Vec<(u32, usize)> = prog
        .roster
        .iter()
        .copied()
        .filter(|&i| on_payroll(w, &w.people[i], j))
        .map(|i| (w.people[i].player.id, i))
        .collect();
    let on: HashMap<u32, usize> = roster_ids.iter().copied().collect();
    // Your deals as July 1 would pay them (a player without one counts on
    // the deal he starts on); a program the desk doesn't pay counts none of
    // its own and the collective's split stands beside it.
    let now = deals_now(w, j);
    let mine_here = now.is_some();
    let (school_now, coll_now) = now.unwrap_or_default();
    // Summed in roster order, so the totals never depend on a map's order.
    let sum = |v: &Deals| -> f64 { roster_ids.iter().filter_map(|x| v.get(&x.0)).sum() };
    let roster = sum(&school_now);
    let coll_roster = if two_pots { sum(&coll_now) } else { 0.0 };
    // NIL Go on your collective deals (B18), or on the usual split.
    let (mut cleared, mut held) = (0.0, 0.0);
    if two_pots && mine_here && !coll_now.is_empty() {
        let medians = rec::nil_medians(w);
        for &(id, i) in &roster_ids {
            let Some(&x) = coll_now.get(&id) else { continue };
            let p = &w.people[i];
            let c = rec::nil_go_at(w, j, x, rec::go_top_now(w, j, p, &medians));
            cleared += c;
            held += x - c;
        }
    } else if two_pots && !mine_here {
        for x in splits(w, j) {
            cleared += x.2;
            held += x.3;
        }
    }
    // A signee's numbers count from his signature until he arrives.
    let signed: std::collections::HashSet<u32> = desk.signed.iter().map(|x| x.0).collect();
    let live = || {
        desk.board
            .iter()
            .filter(|t| t.offered.is_some() && t.pulled.is_none() && !signed.contains(&t.id) && !on.contains_key(&t.id))
    };
    let waiting = || desk.signed.iter().filter(|x| !on.contains_key(&x.0));
    let out = || desk.portal.iter().filter(|t| t.offered.is_some() && !t.settled);
    // Your board and portal are only your own program's.
    let (recruits, coll_recruits, portal, coll_portal) = if mine_here {
        (
            live().filter_map(|t| t.nil).sum::<f64>() + waiting().map(|x| x.1).sum::<f64>(),
            live().filter_map(|t| t.nil_coll).sum::<f64>() + waiting().map(|x| x.2).sum::<f64>(),
            // With the buyouts you agreed to and he hasn't answered (C15).
            out().filter_map(|t| t.nil).sum::<f64>() + crate::world::folk::backchannel::held_buyouts(w, j),
            out().filter_map(|t| t.nil_coll).sum::<f64>(),
        )
    } else {
        (0.0, 0.0, 0.0, 0.0)
    };
    let hunt = crate::world::hunt::reserve(w, j);
    // Buyouts (item 12): paid in by schools that took your players under a
    // multi-year deal, and paid out of this money year's revenue share for
    // the transfers you took under one.
    let year = crate::world::nil_bid::deal_year(w.today);
    let buyouts_in = if mine_here { prog.collective.buyouts } else { 0.0 };
    let buyouts_out: f64 = if mine_here { desk.buyouts.iter().filter(|b| b.2 == year).map(|b| b.1).sum() } else { 0.0 };
    let yours = if two_pots { revenue_share } else { total } + buyouts_in - buyouts_out;
    let collective = (total - revenue_share).max(0.0);
    let coll_pot = if two_pots { collective } else { 0.0 };
    let left = yours - roster - recruits - portal - hunt;
    // The retention fund pays the men you had first, so newcomers can take
    // everything outside it.
    let retention = if two_pots { prog.collective.retention.min(revenue_share) } else { 0.0 };
    let for_new = if retention > 0.0 {
        let new: f64 =
            roster_ids.iter().filter(|x| newcomer(w, &w.people[x.1])).filter_map(|x| school_now.get(&x.0)).sum();
        left.min(yours - retention - new - recruits - portal - hunt)
    } else {
        left
    };
    Budget {
        total,
        revenue_share,
        collective,
        two_pots,
        yours,
        collective_roster: cleared,
        nil_go_held: held,
        roster,
        recruits,
        portal,
        hunt,
        left,
        retention,
        for_new,
        coll_roster,
        coll_recruits,
        coll_portal,
        coll_left: coll_pot - coll_roster - coll_recruits - coll_portal,
        unlimited: super::program(w) == Some(j) && w.sandbox(crate::world::sandbox::Switch::NilBudget),
    }
}

/// Each player's usual money this money year, the roster split an AI
/// school's July 1 makes (`rec::roster_split`): (id, the part you hand
/// out, the collective's own deal as NIL Go clears it, what NIL Go holds
/// back). In two pots (B18) the first is the school's revenue share and
/// the collective pays the second itself; before, the first is all of it.
fn splits(w: &World, j: usize) -> Vec<(u32, f64, f64, f64)> {
    split_rows(w, j, deals_year(w), true)
}

/// [`splits`] for money year `year` as July 1 makes it, the class and
/// transfers all signed (the payday's own read; the tools).
pub fn splits_for(w: &World, j: usize, year: i32) -> Vec<(u32, f64, f64, f64)> {
    split_rows(w, j, year, false)
}

/// The roster split for money year `year`.
///
/// The money is the whole year's, as an AI school's (2026-11-18; before,
/// 0.6 of it, the room kept for your offers, so a starter's roster split
/// read well under what the same man earned at a rival). The deals that
/// stand take their room first, the way an AI school's do (`your_holds`):
/// a deal on his file (signed, landed on, multi-year) and the signees not
/// on the roster yet. Ahead of July 1 (`ahead`) at your program, a class
/// and transfers still to come keep their room: the share of the year's
/// money AI schools at your money level paid their arrivals last July
/// (`NilBook::new_share`), less what your signees and arrivals hold on
/// file. July 1 itself (`ahead` false) reads the deals your arrivals came
/// on as an AI school reads its own. Each man's going rate is his own
/// split of what is left, a deal holder's too, and no number you set on
/// the desk moves anyone's going rate ahead of July 1.
fn split_rows(w: &World, j: usize, year: i32, ahead: bool) -> Vec<(u32, f64, f64, f64)> {
    // One walk for the NIL medians however often this reads them (SP7).
    let _kept = rec::NilKept::new(w);
    let prog = &w.programs[j];
    let two = ncaa::two_pots(w.today);
    // Next July's payroll: a man out of eligibility has no going rate.
    let roster: Vec<usize> = prog.roster.iter().copied().filter(|&i| on_payroll(w, &w.people[i], j)).collect();
    let medians = rec::nil_medians(w);
    let s = if two && prog.collective.budget > 0.0 {
        (ncaa::school_pot(prog, w.today) / prog.collective.budget).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (holds, held_new, waiting) = your_holds(w, j, &roster, year, !ahead);
    let year_money = prog.collective.budget * crate::world::legacy::college::split_q(w, j, 0) + prog.collective.buyouts;
    let to_come = if ahead && super::program(w) == Some(j) {
        let share = w.nil_book.new_share[crate::world::nil_bid::level(prog)];
        (share * year_money - held_new - waiting).max(0.0)
    } else {
        0.0
    };
    let money = (year_money - waiting - to_come).max(0.0);
    let bars = crate::world::nil_bid::share_bars(w);
    // The depth chart the split pays on (`rec::market_read`).
    let chart = if two { crate::world::season::program_chart(w, prog, &w.seat_order()) } else { Vec::new() };
    let rows = rec::roster_split(w, j, &roster, money, s, two, &medians, &bars, year, &chart, |_, i| {
        holds.get(&i).copied().unwrap_or(rec::NilHeld::None)
    });
    // Sandbox mode's NIL Go switch: nothing held back from your roster.
    let free = rec::nil_go_free(w) == Some(j);
    let mut room = if two { ncaa::share_room(prog, year, &w.changes) } else { 0.0 };
    rows.into_iter()
        .map(|row| {
            let id = w.people[row.i].player.id;
            if !two {
                return (id, row.school + row.coll, 0.0, 0.0);
            }
            // NIL Go clears the collective's part to the top of his range
            // and moves what it denies into the revenue share while the cap
            // has room, as on an AI school's July 1.
            let top = crate::world::nil_bid::range_top(w, j, &w.people[row.i], row.role, row.edge);
            let r = crate::world::nil_bid::review(w.today, row.coll, top, room, free);
            room -= r.moved;
            (id, row.school + r.moved, r.cleared, (row.coll - r.cleared - r.moved).max(0.0))
        })
        .collect()
}

/// What each of your players holds going into the roster split, by index,
/// what your arrivals' deals hold of it, and what the signees not on the
/// roster yet take of the year's money:
/// a deal he holds on his file (`rec::ai_held`: signed, landed on, a
/// multi-year deal, an old staff's keep-him offer), else, with `desk`, the
/// deal you gave an arrival who hasn't played a season here (a recruit who
/// signed with you, a transfer you took), where it pays him something.
/// Everyone else is on his split.
fn your_holds(
    w: &World,
    j: usize,
    roster: &[usize],
    year: i32,
    desk: bool,
) -> (HashMap<usize, rec::NilHeld>, f64, f64) {
    let div = w.programs[j].division;
    let medians = rec::nil_medians(w);
    let two = ncaa::two_pots(w.today);
    let mine = deals_now(w, j);
    let at = |id: u32| -> f64 {
        let Some((school, coll)) = mine.as_ref() else { return 0.0 };
        let c = coll.get(&id).copied().unwrap_or(0.0);
        school.get(&id).copied().unwrap_or(0.0) + if two { coll_cleared(w, j, id, c) } else { c }
    };
    let mut holds = HashMap::new();
    let mut held_new = 0.0;
    for &i in roster {
        let p = &w.people[i];
        let arrival = rec::arrival(p, div, &medians);
        let h = match rec::ai_held(p, year) {
            rec::NilHeld::None if arrival && desk => {
                let x = at(p.player.id);
                if x > 0.5 { rec::NilHeld::Fixed(x) } else { rec::NilHeld::None }
            }
            h => h,
        };
        if let (true, rec::NilHeld::Fixed(x)) = (arrival, h) {
            held_new += x;
        }
        if h != rec::NilHeld::None {
            holds.insert(i, h);
        }
    }
    let on: std::collections::HashSet<u32> = roster.iter().map(|&i| w.people[i].player.id).collect();
    let waiting = if mine.is_some() {
        w.front_office.college.signed.iter().filter(|x| !on.contains(&x.0)).map(|x| x.1 + x.2).sum()
    } else {
        0.0
    };
    (holds, held_new, waiting)
}

/// Each of program `j`'s players' market price a year (Cain 2026-11-17):
/// what wins him from the rest of the market, the best rival's top bid
/// for him, never past his own school's (`nil_bid::Market::bid`, the price
/// an AI school's December keep-him offer starts from), read for every
/// player with a season's play and a season left. A player no rival would
/// start or rotate has none.
pub fn market_prices(w: &World, j: usize) -> HashMap<u32, f64> {
    let market = crate::world::nil_bid::Market::new(w);
    w.programs[j]
        .roster
        .iter()
        .copied()
        .filter(|&i| on_payroll(w, &w.people[i], j))
        .filter_map(|i| market.bid(w, i).map(|b| (w.people[i].player.id, b.0)))
        .collect()
}

/// One college player's market price a year (`market_prices`), None
/// with no rival bid or no season left.
pub fn market_price(w: &World, i: usize) -> Option<f64> {
    let p = &w.people[i];
    let j = p.college.filter(|_| p.stage == Stage::College)?;
    if !on_payroll(w, p, j) {
        return None;
    }
    crate::world::nil_bid::Market::new(w).bid(w, i).map(|b| b.0)
}

/// The deals the old staff leaves you at a new job (Cain 2026-11-17, "go"):
/// (id, revenue share, collective deal), the second 0 before two pots.
/// Before, every player inherited the payroll split, so a star the market
/// paid $4.2M last year came to you at about $1.5M and felt cheated from
/// the first day, while an AI school would have kept him at his price.
///
/// - A deal he signed for the coming money year (as a recruit, a transfer,
///   or a multi-year deal) stands as written.
/// - Anyone else staying is paid his market price (`market_prices`) or
///   what his school and collective paid him last July, the higher, where
///   that is above the payroll split (`splits`, the going rate); else, and
///   for a man leaving, the split.
/// - Each is split between the pots the way the AI's July 1 splits a deal
///   (`rec::pots`): the program's ratio, the collective's part cleared by
///   NIL Go to the top of his range and the rest moved into the revenue
///   share where the cap has room.
/// - The raises come out of the money left for new offers this year (after
///   the class that signed and the hunt's reserve). Where a pot can't hold
///   them, the raises shrink first, then every split takes the same cut,
///   never below nothing (`fit`; proposed, not confirmed). Only deals he
///   signed can leave a pot short.
fn inherited_deals(w: &World, j: usize) -> Vec<(u32, f64, f64)> {
    // One walk for the NIL medians however often this reads them (SP7).
    let _kept = rec::NilKept::new(w);
    let two = ncaa::two_pots(w.today);
    let year = deals_year(w);
    let prog = &w.programs[j];
    let medians = rec::nil_medians(w);
    let free = rec::nil_go_free(w) == Some(j);
    let market = market_prices(w, j);
    let at: HashMap<u32, usize> = prog.roster.iter().map(|&i| (w.people[i].player.id, i)).collect();
    // His money in the two pots, as July 1 would pay it.
    let parts = |i: usize, money: f64| -> (f64, f64) {
        if !two {
            return (money, 0.0);
        }
        let top = if free { f64::INFINITY } else { rec::go_top_now(w, j, &w.people[i], &medians) };
        rec::pots(prog, &w.changes, w.today, money, top, free)
    };
    // Each row: (id, how it was priced, school, collective, his split in
    // each pot, NIL Go holds some of his split back).
    let mut rows: Vec<(u32, Priced, f64, f64, f64, f64, bool)> = Vec::new();
    for (id, s, c, held) in splits(w, j) {
        let Some(&i) = at.get(&id) else { continue };
        let p = &w.people[i];
        let signed = p.cal.nil_deal.filter(|d| d.pays(year) && d.kind != crate::world::nil_bid::DealKind::Keep);
        let (kind, price) = match signed {
            Some(d) => (Priced::Signed, Some(d.amount)),
            // A man leaving (headed to the draft or the portal, cut) has no
            // market here: the split, as before. A man with no season left
            // is off the payroll and gets no deal (`on_payroll`, `splits`).
            None if p.cal.declare_plan == Some(true) || p.cal.portal.is_some() || p.cut_here().is_some() => {
                (Priced::Split, None)
            }
            None => {
                let x = market.get(&id).copied().unwrap_or(0.0).max(p.nil_paid());
                (Priced::Market, (x > s + c).then_some(x))
            }
        };
        match price {
            Some(x) => {
                let (school, coll) = parts(i, x);
                rows.push((id, kind, school, coll, s, c, held > 0.5));
            }
            None => rows.push((id, Priced::Split, s, c, s, c, held > 0.5)),
        }
    }
    // What a pot has left for the roster once the signed class and the
    // hunt's reserve are counted (no deal is set yet).
    let b = budget(w, j);
    let school = fit(b.left, b.unlimited, &rows.iter().map(|r| (r.1, r.2, r.4)).collect::<Vec<_>>());
    let coll = if two {
        fit(b.coll_left, b.unlimited, &rows.iter().map(|r| (r.1, r.3, r.5)).collect::<Vec<_>>())
    } else {
        vec![0.0; rows.len()]
    };
    rows.into_iter()
        .zip(school.into_iter().zip(coll))
        .map(|(r, (s, c))| {
            // A priced collective deal is cleared to his range: rounding
            // never takes it past; the split's rounds as the going rate does.
            let c = if r.1 == Priced::Split {
                round_coll(c, if r.6 { 1.0 } else { 0.0 })
            } else {
                (c / 500.0).floor() * 500.0
            };
            (r.0, round_rate(s), c)
        })
        .collect()
}

/// How an inherited deal was priced (`inherited_deals`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Priced {
    /// A deal he signed for the coming year: it stands as written.
    Signed,
    /// His market price or last year's pay, above the split.
    Market,
    /// The payroll split.
    Split,
}

/// One pot's inherited deals fitted to what it has left (`left`): rows of
/// (how priced, the amount, his split). Signed deals stand. Where the pot
/// can't hold everything, the market raises over the split shrink first,
/// by the same share; where it can't hold even the splits, every split
/// takes the same cut, never below nothing (proposed, not confirmed).
pub(crate) fn fit(left: f64, unlimited: bool, rows: &[(Priced, f64, f64)]) -> Vec<f64> {
    let sum = |k: Priced, f: fn(&(Priced, f64, f64)) -> f64| -> f64 { rows.iter().filter(|r| r.0 == k).map(f).sum() };
    let signed = sum(Priced::Signed, |r| r.1);
    let market = sum(Priced::Market, |r| r.1);
    let floor = sum(Priced::Market, |r| r.1.min(r.2));
    let split = sum(Priced::Split, |r| r.1);
    if unlimited || signed + market + split <= left {
        return rows.iter().map(|r| r.1).collect();
    }
    if market > floor && signed + floor + split <= left {
        let mu = (left - signed - floor - split) / (market - floor);
        return rows
            .iter()
            .map(|r| match r.0 {
                Priced::Market => r.1.min(r.2) + mu * (r.1 - r.1.min(r.2)),
                _ => r.1,
            })
            .collect();
    }
    let base = floor + split;
    let lambda = if base > 0.0 { ((left - signed) / base).clamp(0.0, 1.0) } else { 1.0 };
    rows.iter()
        .map(|r| match r.0 {
            Priced::Signed => r.1,
            Priced::Market => r.1.min(r.2) * lambda,
            Priced::Split => r.1 * lambda,
        })
        .collect()
}

/// One of your players' deals: his revenue share and his collective deal
/// a year (in two pots; before, one deal), each left as it is when None.
/// The deal stands every money year until you change it (`fill_deals`).
pub fn set_deal(w: &mut World, id: u32, school: Option<f64>, coll: Option<f64>) -> Result<String, String> {
    // A service academy makes no deals at all (`academy_nil`).
    if let Some(j) = super::program(w) {
        academy_nil(w, j)?;
    }
    // A man out of eligibility has no payday to set: a $0 is what he has
    // already, and nobody answers it.
    if let Some(text) = no_payday(w, id, school, coll)? {
        return Ok(text);
    }
    // A quiet cut is kept from him: a number set here would tell him.
    if super::quiet_cut::of(w, id).is_some() {
        return Err("His deal is on a quiet plan: change the plan's numbers, or take it off first.".into());
    }
    let (j, i) = put_deal(w, id, school, coll)?;
    let (s, c) = deal_of(w, id).unwrap_or((0.0, 0.0));
    // He answers at once (N1); the money lands on July 1.
    let r = deal_reaction(w, i, j, s, c);
    let said = remember(w, r);
    let name = &w.people[i].name;
    Ok(if ncaa::two_pots(w.today) {
        format!("{name}: {} revenue share and a {} collective deal a year, from 1 July. {said}", dollars(s), dollars(c))
    } else {
        format!("{name}: {} a year in NIL, from 1 July. {said}", dollars(s))
    })
}

/// Fills every empty box with the going rate, the usual split rounded to
/// $500: a player with no money in a pot, or $0, gets the usual where it is
/// $500 or more and the pot's money left covers it. (boxes filled, empty
/// boxes there were). No answers: nobody was singled out.
pub fn set_usual_deals(w: &mut World) -> Result<(usize, usize), String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    fill_deals(w);
    let two = ncaa::two_pots(w.today);
    let (mut filled, mut blank) = (0, 0);
    for (id, s, c, held) in splits(w, j) {
        // A quiet cut's numbers are yours, the blank one too.
        if super::quiet_cut::of(w, id).is_some() {
            continue;
        }
        let (have_s, have_c) = deal_of(w, id).unwrap_or((0.0, 0.0));
        if have_s <= 0.0 {
            blank += 1;
            if s >= 500.0 && put_deal(w, id, Some(round_rate(s)), None).is_ok() {
                filled += 1;
            }
        }
        if two && have_c <= 0.0 {
            blank += 1;
            if c >= 500.0 && put_deal(w, id, None, Some(round_coll(c, held))).is_ok() {
                filled += 1;
            }
        }
    }
    Ok((filled, blank))
}

/// Every deal on your roster set to nothing, both pots: the players paid
/// nothing on July 1 until you set their numbers. The deals cleared.
pub fn clear_deals(w: &mut World) -> Result<usize, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    ready(w);
    let ids: Vec<u32> = w.programs[j]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| on_payroll(w, p, j))
        .map(|p| p.player.id)
        .collect();
    // Multi-year deals stand (item 12).
    let ids: Vec<u32> = ids.into_iter().filter(|&id| contract_of(w, id).is_none()).collect();
    let two = ncaa::two_pots(w.today);
    let desk = &mut w.front_office.college;
    desk.deals.retain(|d| !ids.contains(&d.0));
    desk.coll_deals.retain(|d| !ids.contains(&d.0));
    desk.inherited.retain(|id| !ids.contains(id));
    for &id in &ids {
        desk.deals.push((id, 0.0));
        if two {
            desk.coll_deals.push((id, 0.0));
        }
    }
    Ok(ids.len())
}

/// One of your players out of eligibility (`on_payroll`): his deals are
/// gone (`fill_deals`), so a $0 is taken as it is, with no answer from him
/// and nothing held against you (Cain 2026-12-12: "or at least i shouldnt
/// be punished for setting it to 0"), and any other number is refused.
/// None for anyone else.
fn no_payday(w: &mut World, id: u32, school: Option<f64>, coll: Option<f64>) -> Result<Option<String>, String> {
    let Some(j) = super::program(w) else { return Ok(None) };
    let Some(i) = super::index_of(w, id) else { return Ok(None) };
    let p = &w.people[i];
    if !off_payroll(w, p, j) {
        return Ok(None);
    }
    let name = p.name.clone();
    if school.is_some_and(|x| x > 0.5) || coll.is_some_and(|x| x > 0.5) {
        return Err(format!(
            "{name} has no eligibility left: no NIL payday comes for him, and his money is free for your recruits."
        ));
    }
    fill_deals(w);
    Ok(Some(format!("{name} has no eligibility left: he is off the payroll, and his money is free for your recruits.")))
}

/// A service academy's players are service members, barred from NIL money
/// by the federal ethics rules (`ncaa::nil_open`), so your desk there
/// makes no deals.
fn academy_nil(w: &World, j: usize) -> Result<(), String> {
    if ncaa::service_academy(&w.programs[j]) {
        return Err("Your players are service members: federal ethics rules bar them from NIL money.".into());
    }
    Ok(())
}

/// Sets one deal: (program, his index).
pub(crate) fn put_deal(
    w: &mut World,
    id: u32,
    school: Option<f64>,
    coll: Option<f64>,
) -> Result<(usize, usize), String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    if !ncaa::nil_era(w.today.year()) && w.today < Date::ymd(ncaa::NIL_START, 6, 1) {
        return Err("NIL deals are allowed from 1 July 2021.".into());
    }
    academy_nil(w, j)?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if w.people[i].college != Some(j) || w.people[i].stage != Stage::College {
        return Err("He isn't on your roster.".into());
    }
    if !on_payroll(w, &w.people[i], j) {
        return Err("He has no eligibility left: no NIL payday comes for him.".into());
    }
    if school.is_none() && coll.is_none() {
        return Err("Missing amount.".into());
    }
    // Only your budget limits a deal (minor bug 61).
    if school.is_some_and(|x| x < 0.0) || coll.is_some_and(|x| x < 0.0) {
        return Err("A deal can't be below nothing.".into());
    }
    let two = ncaa::two_pots(w.today);
    if coll.is_some() && !two {
        return Err("Before 1 July 2025 the collective's money is one pot: set one deal.".into());
    }
    // The deals he has stand (`fill_deals` gives him his first).
    fill_deals(w);
    let (old_s, old_c) = deal_of(w, id).unwrap_or((0.0, 0.0));
    // A multi-year deal (item 12) can be raised, never lowered, until it
    // runs out.
    if let Some((last, _)) = contract_of(w, id)
        && (school.is_some_and(|x| x < old_s - 0.5) || coll.is_some_and(|x| x < old_c - 0.5))
    {
        return Err(format!("His deal is guaranteed through the {last} money year: you can raise it, not lower it."));
    }
    // Only new money needs room: a cut always fits, even in a pot that is
    // already over (a budget that shrank, or sandbox deals).
    let b = budget(w, j);
    if let Some(x) = school
        && x > old_s + 0.5
        && !(if newcomer(w, &w.people[i]) { b.fits_new(x - old_s) } else { b.fits(x - old_s) })
    {
        return Err(if b.fits(x - old_s) {
            b.short_new()
        } else {
            let what = if two { "revenue share" } else { "NIL budget" };
            format!("That's more than the {} left in your {what}.", dollars(b.left.max(0.0)))
        });
    }
    if let Some(x) = coll
        && x > old_c + 0.5
        && !b.fits_coll(x - old_c)
    {
        return Err(format!("That's more than the {} left in the collective.", dollars(b.coll_left.max(0.0))));
    }
    let year = deals_year(w);
    let desk = &mut w.front_office.college;
    desk.deals_year = year;
    // Your number now, not the old staff's.
    desk.inherited.retain(|&x| x != id);
    // A $0 deal is kept: it pays him nothing.
    if let Some(x) = school {
        desk.deals.retain(|d| d.0 != id);
        desk.deals.push((id, x));
    }
    if let Some(x) = coll {
        desk.coll_deals.retain(|d| d.0 != id);
        desk.coll_deals.push((id, x));
    }
    // A raise on a multi-year deal raises it for the rest of its term.
    if contract_of(w, id).is_some() {
        let (s, c) = deal_of(w, id).unwrap_or((0.0, 0.0));
        let amount = s + coll_cleared(w, j, id, c);
        if let Some(d) = w.people[i].cal.nil_deal.as_mut() {
            d.amount = d.amount.max(amount);
        }
    }
    Ok((j, i))
}

/// The money year a deal set today first pays: this July's, or next
/// July's once it has paid.
pub fn deals_year(w: &World) -> i32 {
    let y = w.today.year();
    if w.today >= Date::ymd(y, 7, 1) { y + 1 } else { y }
}

/// The going rate for each player, the usual split (minor bug 100): in two
/// pots (B18) the school's revenue share, before the whole of it.
pub fn usual_deals(w: &World, j: usize) -> Vec<(u32, f64)> {
    splits(w, j).into_iter().map(|x| (x.0, x.1)).collect()
}

/// The collective's going rate for each player in two pots (B18): (id, the
/// usual collective deal as NIL Go clears it, what it would hold back).
/// Empty before July 2025.
pub fn collective_deals(w: &World, j: usize) -> Vec<(u32, f64, f64)> {
    if !ncaa::two_pots(w.today) {
        return Vec::new();
    }
    splits(w, j).into_iter().map(|x| (x.0, x.2, x.3)).collect()
}

/// What NIL Go clears of a collective deal for one of your players (B18):
/// up to the top of his range.
pub fn coll_cleared(w: &World, j: usize, id: u32, deal: f64) -> f64 {
    let Some(i) = super::index_of(w, id) else { return deal };
    if !ncaa::two_pots(w.today) {
        return deal;
    }
    let medians = rec::nil_medians(w);
    let p = &w.people[i];
    rec::nil_go_at(w, j, deal, rec::go_top_now(w, j, p, &medians))
}

// --- First answers to your money (N1) ------------------------------------------------------

/// How money reads against what he measures it by: the best offer he has
/// heard, what he makes, what players like him get (proposed, not
/// confirmed: 1.5, 1.1, 0.85 and 0.5 of it).
fn mood_of(money: f64, reference: f64) -> Mood {
    if reference < 1_000.0 {
        return if money >= 1_000.0 { Mood::Pleased } else { Mood::Fine };
    }
    match money / reference {
        r if r >= 1.5 => Mood::Thrilled,
        r if r >= 1.1 => Mood::Pleased,
        r if r >= 0.85 => Mood::Fine,
        r if r >= 0.5 => Mood::WantsMore,
        _ => Mood::Insulted,
    }
}

/// The six things a family weighs, in `reason_weights` order.
const WANTS: [&str; 6] =
    ["being close to home", "playing time", "the money", "his development", "winning and the name", "academics"];

/// Where money sits among his wants (0: first), and his first want.
fn money_place(weights: &[f64; 6]) -> (usize, &'static str) {
    let place = weights.iter().filter(|&&x| x > weights[2]).count();
    let top = (0..6).max_by(|&a, &b| weights[a].same_cmp(&weights[b])).unwrap_or(2);
    (place, WANTS[top])
}

/// Who speaks for a recruit: he, or whoever decides with him.
fn speaker(d: crate::world::background::Decider) -> (&'static str, &'static str) {
    use crate::world::background::Decider as D;
    match d {
        D::Himself => ("He", "he"),
        D::Parent => ("His parents", "his parents"),
        D::Grandparent => ("His grandparents", "his grandparents"),
        D::Handler => ("His trainer", "his trainer"),
    }
}

fn place_words(rank: usize) -> &'static str {
    match rank {
        0 => "first on his list",
        1 => "second on his list",
        2 => "third on his list",
        3 | 4 => "in his top five",
        _ => "outside his top five",
    }
}

/// Keeps his answer for the next section (the six-part day: he gets back
/// to you soon, not at once and not the next day). Returns when.
pub(crate) fn remember(w: &mut World, mut r: Reaction) -> String {
    let (d, m) = w.next_section_stop();
    let due = crate::calendar::zone::moment(d, m);
    r.due = Some(due);
    let text = format!("He'll get back to you by {}.", w.clock_of(due));
    answered(w, r);
    text
}

/// Keeps an answer of his, in place of his last one about the same money.
pub(crate) fn answered(w: &mut World, r: Reaction) {
    let desk = &mut w.front_office.college;
    desk.reactions.retain(|x| !(x.id == r.id && x.kind == r.kind));
    desk.reactions.push(r);
    // A long career keeps the latest few hundred.
    if desk.reactions.len() > 400 {
        desk.reactions.remove(0);
    }
}

/// A player's latest answer to your money of a kind.
pub fn reaction(w: &World, id: u32, kind: MoneyKind) -> Option<&Reaction> {
    w.front_office
        .college
        .reactions
        .iter()
        .rev()
        .find(|r| r.id == id && r.kind == kind && r.due.is_none_or(|m| w.has_come(m)))
}

/// The answers that reached you between two moments (the section stop's
/// list).
pub fn answers_between(w: &World, from: crate::calendar::Moment, to: crate::calendar::Moment) -> Vec<&Reaction> {
    w.front_office.college.reactions.iter().filter(|r| r.due.is_some_and(|m| m > from && m <= to)).collect()
}

/// A recruit's first answer to your promise (N1): the money he would weigh
/// from you against the best his other schools usually offer, where it
/// leaves you on his list, and where he stands. He measures you only by
/// the money on the table: who offered him is public and each school's
/// usual offer reads only his stars and its budget, never what he is
/// really worth, and a lone offer has nothing to beat (Cain's bug report,
/// 2026-11-06). Read from the same appeal his decision weighs; his
/// decision itself still comes on his own timeline. `before` and `after`
/// are your numbers (None: nothing promised).
fn promise_reaction(w: &World, i: usize, j: usize, before: Option<(f64, f64)>, after: Option<(f64, f64)>) -> Reaction {
    let p = &w.people[i];
    // No number: the scholarship alone (`money_from`).
    let unpromised = 0.0;
    let mine_before = before.map_or(unpromised, |(x, c)| weighed(w, i, x, c));
    let mine_after = after.map_or(unpromised, |(x, c)| weighed(w, i, x, c));
    let mut schools: Vec<usize> = p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).collect();
    schools.extend(p.cal.commit.map(|c| c.0));
    schools.retain(|&x| x != j);
    schools.sort_unstable();
    schools.dedup();
    let others: Vec<(usize, f64, f64)> =
        schools.iter().map(|&x| (x, rec::usual_nil_offer(w, x, i), rec::appeal(w, i, x, None))).collect();
    let best = others.iter().copied().max_by(|a, b| a.1.same_cmp(&b.1)).filter(|b| b.1 >= 1_000.0);
    let (place, top) = money_place(&rec::reason_weights(w, i));
    let cares = place < 3;
    // With no other money on the table, any money of yours is a plus and
    // none is what he has anyway (`mood_of`).
    let mood = match mood_of(mine_after, best.map_or(0.0, |b| b.1)) {
        Mood::Insulted if !cares => Mood::WantsMore,
        Mood::Thrilled if !cares => Mood::Pleased,
        m => m,
    };
    let (who, who_l) = speaker(p.family.decider);
    let name = |x: usize| w.program_name(x).to_string();
    let mut v: Vec<String> = Vec::new();
    // In two pots NIL Go reads your collective deal against his range (B18).
    if ncaa::two_pots(w.today)
        && let Some((x, c)) = after
        && c >= 1_000.0
        && mine_after - x + 1.0 < c
    {
        v.push(format!(
            "NIL Go would clear {} of your {} collective deal, the top of his range: he'd weigh {} a year from you.",
            dollars(mine_after - x),
            dollars(c),
            dollars(mine_after)
        ));
    }
    v.push(match (mood, best) {
        (Mood::Thrilled, _) => format!("{who} called it the best money on the table by a distance."),
        (Mood::Pleased, Some(b)) if mine_after > b.1 => {
            format!("It tops {}'s money (about {}).", name(b.0), dollars(b.1))
        }
        (Mood::Pleased, None) => "No other school has put money on the table for him, so yours stands out.".into(),
        (Mood::Pleased, _) => format!("It's more than {who_l} expected from you."),
        (Mood::Fine, Some(b)) => format!("It's in line with {}'s money (about {}).", name(b.0), dollars(b.1)),
        (Mood::Fine, None) => {
            format!("No other school has put money on the table for him: your {} is what counts.", offer_word(w, j))
        }
        (Mood::WantsMore, Some(b)) if b.1 > mine_after => {
            format!("{} offers more, about {}, and {who_l} let you know.", name(b.0), dollars(b.1))
        }
        (Mood::WantsMore, _) => format!("{who} hoped for more, and let you know."),
        (Mood::Insulted, Some(b)) if b.1 > mine_after => {
            format!("{who} took it as a lowball: {} offers about {}.", name(b.0), dollars(b.1))
        }
        (Mood::Insulted, _) => format!("{who} took it as a lowball."),
    });
    if !cares {
        v.push(format!("Money isn't what decides it for him: {top} is."));
    }
    if let Some(s) = p.cal.signed {
        v.push(if s.program == j {
            "He has signed with you.".into()
        } else {
            format!("He has signed with {}.", name(s.program))
        });
    } else {
        if offered_here(w, p.player.id) {
            // Your money read against theirs and theirs against yours: money
            // that tops his list counts once more (`rec::appeals`, F3).
            let all: Vec<usize> = std::iter::once(j).chain(others.iter().map(|o| o.0)).collect();
            let rank = |m: f64| {
                let a = rec::appeals(w, i, &all, Some((j, m)));
                a[1..].iter().filter(|&&o| o > a[0]).count()
            };
            let (r0, r1) = (rank(mine_before), rank(mine_after));
            v.push(if others.is_empty() {
                "Yours is his only offer so far.".into()
            } else if r1 < r0 {
                format!("It moved you up: you're {} now.", place_words(r1))
            } else if r1 > r0 {
                format!("You slipped: you're {} now.", place_words(r1))
            } else {
                format!("You're still {}.", place_words(r1))
            });
        } else {
            v.push("Without an offer from you, it's only a number to him.".into());
        }
        v.push(match p.cal.commit {
            Some(c) if c.0 == j && mine_after + 1.0 >= mine_before => {
                "He's committed to you, and it firms him up.".into()
            }
            Some(c) if c.0 == j => "He's committed to you, but he noticed the cut.".into(),
            Some(c) => format!("He's committed to {}, but he'll think it over before signing day.", name(c.0)),
            None => "He'll decide in his own time.".into(),
        });
    }
    Reaction {
        id: p.player.id,
        kind: MoneyKind::Promise,
        date: w.today,
        money: after.map_or(unpromised, |(x, c)| x + c),
        mood,
        text: v.join(" "),
        due: None,
    }
}

/// A portal entrant's first answer to your money (N1): what he weighs from
/// you against what he makes now and the usual portal money for him at your
/// place, whether money moves him, and his decision date.
fn portal_reaction(w: &World, i: usize, j: usize, after: Option<(f64, f64)>) -> Reaction {
    // One walk for the NIL medians however often this reads them (SP7).
    let _kept = rec::NilKept::new(w);
    let p = &w.people[i];
    let (school, coll) = rec::portal_usual(w, j, i);
    let usual = school + coll;
    let two = ncaa::two_pots(w.today);
    // Your offer without a number is the place alone (every NIL dollar is
    // yours, Cain 2026-11-07); NIL Go reads your collective deal (B18).
    let cleared = |c: f64| if two && c > 0.0 { rec::nil_go_at(w, j, c, rec::portal_top(w, j, i)) } else { c };
    let money = after.map_or(0.0, |(x, c)| x + cleared(c));
    let now = (p.nil_income - p.brand as f64).max(0.0);
    let reference = now.max(usual);
    // What he weighs as a transfer: money counts more than it did when he
    // was a recruit (`rec::transfer_weights`, F3).
    let (place, top) = money_place(&rec::transfer_weights(w, i));
    let cares = place < 3;
    let mood = match mood_of(money, reference) {
        Mood::Insulted if !cares => Mood::WantsMore,
        Mood::Thrilled if !cares => Mood::Pleased,
        m => m,
    };
    let mut v: Vec<String> = Vec::new();
    if let Some((x, c)) = after
        && two
        && c >= 1_000.0
        && x + cleared(c) + 1.0 < x + c
    {
        v.push(format!(
            "NIL Go would clear {} of your {} collective deal: he'd make {} a year with you.",
            dollars(cleared(c)),
            dollars(c),
            dollars(money)
        ));
    }
    let raise = now >= 1_000.0 && money > now;
    v.push(match mood {
        Mood::Thrilled => "He called it the best money he's seen in the portal.".into(),
        Mood::Pleased if raise => format!("It's a raise on the {} he makes now.", dollars(now)),
        Mood::Pleased => "It's more than he expected.".into(),
        Mood::Fine if now >= 1_000.0 => format!("It's about what he makes now ({}).", dollars(now)),
        Mood::Fine => "It's about what he expected.".into(),
        Mood::WantsMore if now > money => format!("He makes {} now and wants a raise to move.", dollars(now)),
        Mood::WantsMore => format!("It's under what he expected (about {}).", dollars(usual)),
        Mood::Insulted if now > money => format!("He took it as a lowball: he makes {} now.", dollars(now)),
        Mood::Insulted => "He took it as a lowball.".into(),
    });
    if !cares {
        v.push(format!("Money isn't what decides it for him: {top} is."));
    }
    if let Some(e) = p.cal.portal {
        v.push(format!("He decides by {}.", date_text(e.decide_by)));
    }
    Reaction {
        id: p.player.id,
        kind: MoneyKind::Portal,
        date: w.today,
        money: after.map_or(0.0, |(x, c)| x + c),
        mood,
        text: v.join(" "),
        due: None,
    }
}

/// A roster player's first answer to the deal you set (N1): his year's
/// money against what players like him are paid (the usual split) and
/// what he made this year. It only reads: on July 1 a deal under half his
/// worth (a worth of $25K or more) still grows his lean toward the portal.
pub(crate) fn deal_reaction(w: &World, i: usize, j: usize, amount: f64, mine_coll: f64) -> Reaction {
    let p = &w.people[i];
    let id = p.player.id;
    let two = ncaa::two_pots(w.today);
    let (usual, coll) = splits(w, j).into_iter().find(|x| x.0 == id).map_or((0.0, 0.0), |x| (x.1, x.2));
    // Your collective deal as NIL Go clears it (every NIL dollar is yours,
    // Cain 2026-11-07).
    let paid = if two { coll_cleared(w, j, id, mine_coll) } else { 0.0 };
    let total = amount + paid;
    // His worth: what players like him get (the going rate), or his
    // market price where a rival would pay more (Cain 2026-11-17).
    let split = usual + if two { coll } else { 0.0 };
    let market = market_price(w, i).unwrap_or(0.0);
    let fair = split.max(market);
    let role = if market > split { "other schools would pay him" } else { "players like him get" };
    let last = p.nil_paid();
    let counts = fair >= 25_000.0 && p.college_seasons < 4;
    let mood = match mood_of(total, fair) {
        Mood::Insulted if !counts => Mood::WantsMore,
        m => m,
    };
    let mut v: Vec<String> = Vec::new();
    if two && mine_coll >= 1_000.0 {
        if paid + 1.0 < mine_coll {
            v.push(format!(
                "NIL Go would clear {} of your {} collective deal, the top of his range: he'd make {} a year.",
                dollars(paid),
                dollars(mine_coll),
                dollars(total)
            ));
        } else {
            v.push(format!("With your {} collective deal, he'd make {} a year.", dollars(paid), dollars(total)));
        }
    }
    v.push(match mood {
        Mood::Thrilled => format!("He's thrilled: well past what {role} (about {}).", dollars(fair)),
        Mood::Pleased => format!("He's pleased: more than {role} (about {}).", dollars(fair)),
        Mood::Fine => format!("He's fine with it: about what {role}."),
        Mood::WantsMore => format!("He expected more, about {}, but he'll live with it.", dollars(fair)),
        Mood::Insulted => format!(
            "He feels underpaid: {role} about {}. If it stands on 1 July, the portal will look better to him.",
            dollars(fair)
        ),
    });
    if last >= 5_000.0 && total < 0.8 * last {
        v.push(format!("It's a cut from the {} he made this year.", dollars(last)));
    }
    Reaction { id, kind: MoneyKind::Deal, date: w.today, money: amount + mine_coll, mood, text: v.join(" "), due: None }
}

// --- The portal -----------------------------------------------------------------------------

/// A head start bought from a smaller school (C15): your offer waits for
/// him in the portal, when the portal is yours to work.
pub(crate) fn head_start(w: &mut World, id: u32) -> Result<(), String> {
    need(w, Duty::Portal)?;
    let today = w.today;
    let t = portal_target(w, id)?;
    t.offered = Some(today);
    Ok(())
}

pub(crate) fn portal_target(w: &mut World, id: u32) -> Result<&mut PortalTarget, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.stage != Stage::College {
        return Err(format!("{} isn't a college player.", p.name));
    }
    if p.college == Some(j) {
        return Err("He plays for you.".into());
    }
    may_transfer(w, i, j)?;
    let from = p.college.unwrap_or(0);
    let today = w.today;
    let desk = &mut w.front_office.college;
    if !desk.portal.iter().any(|t| t.id == id && !t.settled) {
        desk.portal.retain(|t| t.id != id);
        desk.portal.push(PortalTarget {
            id,
            added: today,
            offered: None,
            nil: None,
            nil_coll: None,
            years: 0,
            contacted: None,
            leaked: false,
            from,
            settled: false,
            talks: Vec::new(),
            visits: Vec::new(),
            feel: None,
            promise: None,
            committed: None,
            called: None,
            case: Default::default(),
            stand: None,
            forced: false,
            closing: None,
        });
    }
    Ok(desk.portal.iter_mut().find(|t| t.id == id).unwrap())
}

/// Why these two numbers can't be your offer to a transfer today: the era,
/// your school's own rule, the pots there are and what your budget has left.
pub(crate) fn portal_money_rule(
    w: &World,
    j: usize,
    id: u32,
    nil: Option<f64>,
    coll: Option<f64>,
) -> Result<(), String> {
    if (nil.is_some() || coll.is_some()) && !ncaa::nil_era(w.today.year()) {
        return Err("NIL deals are allowed from 1 July 2021.".into());
    }
    if nil.is_some() || coll.is_some() {
        academy_nil(w, j)?;
    }
    let two = ncaa::two_pots(w.today);
    if coll.is_some() && !two {
        return Err("Before 1 July 2025 the collective's money is one pot: offer one number.".into());
    }
    // Only your budget limits the numbers (minor bug 61).
    if nil.is_some_and(|x| x < 0.0) || coll.is_some_and(|x| x < 0.0) {
        return Err("An offer can't be below nothing.".into());
    }
    let b = budget(w, j);
    let (old_s, old_c) = w
        .front_office
        .college
        .portal
        .iter()
        .find(|t| t.id == id && !t.settled)
        .map_or((0.0, 0.0), |t| (t.nil.unwrap_or(0.0), t.nil_coll.unwrap_or(0.0)));
    if let Some(x) = nil
        && !b.fits_new(x - old_s)
    {
        return Err(b.short_new());
    }
    if let Some(x) = coll
        && !b.fits_coll(x - old_c)
    {
        return Err(format!("That's more than the {} left in the collective.", dollars(b.coll_left.max(0.0))));
    }
    Ok(())
}

/// Your offer to a transfer on his file, the rules asked already: what he
/// says to it is the caller's (a coach you sent has his answer, `errands`).
pub(crate) fn put_portal_offer(w: &mut World, id: u32, nil: Option<f64>, coll: Option<f64>) -> Result<(), String> {
    let today = w.today;
    let t = portal_target(w, id)?;
    t.offered = Some(today);
    t.nil = nil;
    t.nil_coll = coll;
    let text = super::index_of(w, id).map(|i| format!("Offered portal entrant {} a place.", w.people[i].name));
    if let Some(text) = text {
        note(w, text, Some(id));
    }
    Ok(())
}

pub fn portal_offer(w: &mut World, id: u32, nil: Option<f64>, coll: Option<f64>) -> Result<String, String> {
    let (i, j) = portal_offer_rule(w, id)?;
    portal_money_rule(w, j, id, nil, coll)?;
    put_portal_offer(w, id, nil, coll)?;
    let after = (nil.is_some() || coll.is_some()).then(|| (nil.unwrap_or(0.0), coll.unwrap_or(0.0)));
    let name = w.people[i].name.clone();
    // He answers at once (N1), and decides by his date.
    let r = portal_reaction(w, i, j, after);
    let said = remember(w, r);
    // Enough for him, he says yes now (the satisfaction bar).
    let yes = super::portal::check(w, id).map(|t| format!(" {t}")).unwrap_or_default();
    Ok(format!("Offer out to {name}. {said}{yes}"))
}

/// A service academy takes no transfers (`ncaa::takes_transfers`): a man
/// who has played college football anywhere, junior college included,
/// would start over as a first-year, so you can't call, offer or reach
/// out to one there.
pub(crate) fn no_transfers(w: &World, j: usize) -> Result<(), String> {
    if ncaa::takes_transfers(&w.programs[j]) {
        return Ok(());
    }
    Err(NO_TRANSFERS.into())
}

/// Whether program `j` could take a man who has played college football:
/// no academy can (`no_transfers`), and a junior college nobody who has
/// used its two seasons (`eligibility::juco_open`).
pub(crate) fn may_transfer(w: &World, i: usize, j: usize) -> Result<(), String> {
    no_transfers(w, j)?;
    let p = &w.people[i];
    if w.programs[j].division == Division::JUCO && !crate::world::eligibility::juco_open(p) {
        return Err(format!("{} has played his two seasons: no junior college can take him.", p.name));
    }
    Ok(())
}

/// Why an academy can't offer a boy who hasn't applied
/// (`recruiting::can_admit`), in its own words.
pub const NO_FILE: &str = "He hasn't applied to the academy: no nomination, no medical exam, no candidate file. The appointment is the academy's, so without a file there is nothing to offer him.";

/// Why an academy can't work the portal, in its own words.
pub const NO_TRANSFERS: &str = "The academy takes no transfers: every cadet starts here as a first-year, so a man who has played college football elsewhere would start over. Your roster comes from high school and the prep school.";

/// Whether you can offer a transfer a place today (his place in the world
/// and your program), or why not.
pub fn portal_offer_rule(w: &World, id: u32) -> Result<(usize, usize), String> {
    // Your offer stands while your staff works the rest of the portal (SC6).
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    // His word that he will go is not his entry: until his day, held for
    // his team's playoff run or not, an offer is tampering too.
    if !w.people[i].cal.portal.is_some_and(|e| e.open(w.today)) {
        return Err("He isn't in the portal: an offer before he enters is tampering. Reach out quietly instead.".into());
    }
    may_transfer(w, i, j)?;
    portal_yes(w, id)?;
    Ok((i, j))
}

/// He told you yes, so the offer stands as it is; else you may change or
/// pull it.
pub fn portal_yes(w: &World, id: u32) -> Result<(), String> {
    if said_yes(w, id) { Err(SAID_YES.into()) } else { Ok(()) }
}

/// He told you yes on the offer as it stands: it holds until he signs tonight.
const SAID_YES: &str = "He's told you yes on this offer. He signs tonight.";

fn said_yes(w: &World, id: u32) -> bool {
    w.front_office.college.portal.iter().any(|t| t.id == id && !t.settled && t.committed.is_some())
}

pub fn portal_pull(w: &mut World, id: u32) -> Result<String, String> {
    portal_yes(w, id)?;
    let t = w.front_office.college.portal.iter_mut().find(|t| t.id == id && !t.settled).ok_or("No offer to pull.")?;
    t.offered = None;
    Ok("Offer pulled.".into())
}

pub fn portal_forget(w: &mut World, id: u32) -> Result<String, String> {
    portal_yes(w, id)?;
    // Forgetting a man with your offer out would pull it without the
    // question a pull asks (big actions, lane A1): as on your board, the
    // offer comes off first.
    if w.front_office.college.portal.iter().any(|t| t.id == id && !t.settled && t.offered.is_some()) {
        return Err("Pull his offer first.".into());
    }
    w.front_office.college.portal.retain(|t| t.id != id || t.settled);
    Ok("Taken off your portal list.".into())
}

/// A quiet word with a player at another school before he enters
/// (tampering). Real staffs do it through a trainer, a 7v7 coach or a
/// family friend; the NCAA rarely proves it, and the world never punishes
/// it. It can leak (proposed, not confirmed: one time in eight).
pub fn portal_contact(w: &mut World, id: u32) -> Result<String, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    may_transfer(w, i, j)?;
    if w.people[i].cal.portal.is_some_and(|e| e.open(w.today)) {
        return Err("He's in the portal: you may call him openly.".into());
    }
    if w.front_office.college.portal.iter().any(|t| t.id == id && t.contacted.is_some() && !t.settled) {
        return Err("You've reached out already.".into());
    }
    let today = w.today;
    let leak = key(w, 0x7A3F, id as u64 ^ (today.year() as u64) << 32) < 0.125;
    let name = w.people[i].name.clone();
    let from = w.people[i].college.unwrap_or(0);
    {
        let p = &mut w.people[i];
        // A door opened: his lean toward leaving grows a little, more when
        // he was already thinking of it.
        let f = 1.25;
        p.cal.lean = (p.cal.lean * f + 0.01).min(0.95);
        p.cal.lean_events.push((today, "another school reached out quietly", f));
    }
    let t = portal_target(w, id)?;
    t.contacted = Some(today);
    t.leaked = leak;
    let school = w.programs[j].name(w.options.names).to_string();
    note(w, format!("Reached out quietly to {name} ({}).", w.program_name(from)), Some(id));
    if leak {
        let text = format!(
            "Reports: {school} reached out to {name} of {} before he entered the portal.",
            w.program_name(from)
        );
        w.calendar.post(Event::new(today, Level::College, Kind::News, Loudness::Small, text.clone()).program(from));
        tell(w, today, format!("It leaked. {text} His coaches are furious; the NCAA has asked no questions."), false);
        return Ok(format!("Word reached {name}, but it leaked to the press."));
    }
    Ok(format!("Word reached {name} through a family friend. Nobody else knows."))
}

/// Whether you can sit down with him about staying (his place in the
/// world), or why not.
pub fn keep_rule(w: &World, id: u32) -> Result<usize, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.college != Some(j) || p.stage != Stage::College {
        return Err("He isn't on your roster.".into());
    }
    if p.cal.portal.is_some() {
        return Err("He's in the portal already.".into());
    }
    if w.front_office.college.talks.iter().any(|t| t.id == id) {
        return Err("You've sat down with him this year.".into());
    }
    Ok(i)
}

/// Sits down with one of your players before the winter window: your
/// relationships rating sways him the way an AI head coach sways his own
/// (the same formula, 0.75 to 1.25 on his lean).
pub fn keep_talk(w: &mut World, id: u32) -> Result<String, String> {
    let i = keep_rule(w, id)?;
    let p = &w.people[i];
    let rel = w.career.as_ref().map_or(10.0, |c| w.coaches[c.coach].measured().relationships);
    let factor = (1.0 - 0.03 * (rel - 10.0)).clamp(0.75, 1.25);
    let first = p.name.split_whitespace().next().unwrap_or("He").to_string();
    let lean = p.cal.lean;
    let draw = key(w, 0x7A1C, id as u64);
    let role = p.last_role;
    let answer = if lean < 0.02 {
        format!("{first} looked surprised: he isn't going anywhere.")
    } else if factor < 0.95 && draw < 0.6 {
        format!("{first} heard you out and said he wants to finish what he started here.")
    } else if matches!(role, Some(crate::player::PlayingTime::Backup | crate::player::PlayingTime::Redshirt)) {
        format!("{first} was honest: he wants a place where he plays. He'll think it over.")
    } else if factor > 1.05 {
        format!("{first} didn't say much. It didn't feel like it landed.")
    } else {
        format!("{first} said he'd think it over.")
    };
    let today = w.today;
    // He has already told you he wants to leave: your word lands before
    // his decision, not at a window already open.
    if w.portal_intents.iter().any(|t| t.is(id)) && w.people[i].cal.lean > 0.0 {
        let p = &mut w.people[i];
        p.cal.lean *= factor;
        p.cal.lean_events.push((
            today,
            if factor < 1.0 { "his head coach asked him to stay" } else { "his head coach didn't fight to keep him" },
            factor,
        ));
    }
    w.front_office.college.talks.push(Talk { id, date: today, factor, answer: answer.clone() });
    note(w, format!("Sat down with {}: {answer}", w.people[i].name), Some(id));
    Ok(answer)
}

// --- Cuts (minor bug 60) ---------------------------------------------------------------------

/// What cutting one of your players does, in your staff's words, or why
/// you can't. A walk-on is simply off the team. A scholarship player's aid
/// follows the era's rule (`ncaa::aid_kept`): from 2015-16 a power
/// conference school can't take it away for football reasons, so he keeps
/// it while he stays in school; elsewhere, and before, it isn't renewed.
pub fn cut_words(w: &World, id: u32) -> Result<String, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.stage != Stage::College || p.college != Some(j) {
        return Err("He isn't on your roster.".into());
    }
    if p.cut_here().is_some() {
        return Err("You've cut him already.".into());
    }
    if p.cal.portal.is_some() {
        return Err("He's in the portal already.".into());
    }
    let out = if rec::window_open(w, j) {
        "He's off the team today and enters the transfer portal, or leaves football if nobody takes him."
    } else {
        "He's off the team today and enters the next transfer window, or leaves football if nobody takes him."
    };
    Ok(format!("{out} {}", cut_costs(w, p, j)))
}

/// What a cut does to his scholarship and to your limit, as his question
/// says it today and when it is planned (`planned`).
pub fn cut_costs(w: &World, p: &crate::world::Person, j: usize) -> String {
    let prog = &w.programs[j];
    let season = w.dates.season;
    let limit = ncaa::roster_limits(prog, season).0;
    let whole = ncaa::whole_roster_limit(prog, season);
    let frees = rec::takes_a_place(p, whole, season) && !counts::out_for_season(w, p, j, whole, season);
    let none = ncaa::no_aid_words(prog, season);
    let aid = if ncaa::aid(prog, season) == ncaa::Aid::Academy {
        "The academy still pays his way: he stays at the academy, on the team or off it.".to_string()
    } else if let Some(why) = none {
        format!("{why}, so there's no scholarship to settle.")
    } else if p.walk_on {
        "He's a walk-on, with no scholarship to settle.".to_string()
    } else if let Some(rule) = crate::world::sports_act::aid_rule(w, j) {
        format!("His scholarship is guaranteed ({rule}): he keeps it while he stays in school.")
    } else {
        "You won't renew his scholarship: it ends with this school year.".to_string()
    };
    let place = if !frees {
        String::new()
    } else if whole {
        format!(" He no longer counts against your {limit}.")
    } else {
        format!(" His place under your {limit} goes to next year's class.")
    };
    format!("{aid}{place}")
}

/// A player's deals end (his revenue share and his collective deal): when
/// you cut him, and when he enters the transfer portal, since his NIL ends
/// there (`recruiting::enter_portal`) and the money you can promise is not
/// short by a deal nobody is paid (minor bug 375). Only your own roster has
/// deals, so for anyone else this does nothing.
pub(crate) fn drop_deals(w: &mut World, id: u32) {
    w.front_office.college.deals.retain(|d| d.0 != id);
    w.front_office.college.coll_deals.retain(|d| d.0 != id);
    w.front_office.college.inherited.retain(|&x| x != id);
}

/// Cuts one of your players (minor bug 60): off the roster and out of your
/// games today, his NIL deal ended, and into the next transfer window,
/// where he can move to a program at his level or below (or leaves
/// football). Real coaches cut at any time; it can't be undone.
pub fn cut(w: &mut World, id: u32) -> Result<String, String> {
    let words = cut_words(w, id)?;
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let today = w.today;
    // A planned cut of him is done with.
    super::planned::forget(w, super::planned::Who::Player(id));
    // Cut by you: the bond takes the blow (coach and player bonds).
    let me = w.career.as_ref().map(|k| k.coach);
    crate::world::folk::bonds::left_him(w, id, me, crate::world::folk::bonds::What::Cut);
    let aid_kept = !w.people[i].walk_on && crate::world::sports_act::aid_kept(w, j);
    let school = w.program_name(j).to_string();
    let (name, pos, loud) = {
        let p = &mut w.people[i];
        p.cal.cut = Some(crate::world::CollegeCut { program: j as u16, date: today, aid_kept });
        p.cal.lean_events.push((today, "cut from the team", 1.0));
        p.nil_income = 0.0;
        let age = p.row_age();
        p.note(format!("Cut from {school} at {age}."));
        (p.name.clone(), p.player.position, p.stars >= 4 || p.last_role == Some(crate::player::PlayingTime::Starter))
    };
    w.programs[j].roster.retain(|&x| x != i);
    // His stories close on it today (sanity check J3).
    crate::world::storylines::decided::gone(
        w,
        crate::world::folk::Team::College(j),
        i,
        crate::world::folk::leaving::Exit::Released,
    );
    drop_deals(w, id);
    // A multi-year deal ends with no buyout: you sent him away (item 12).
    w.people[i].cal.nil_deal = None;
    if let Some(cs) = w.college.as_mut() {
        cs.out.insert(id, "cut from the team");
    }
    if loud {
        let text = format!("{name} ({pos}) is no longer with {school}.");
        w.calendar
            .post(Event::new(today, Level::College, Kind::News, Loudness::Small, text).program(j).person(id, &name));
    }
    rec::cut_enters(w, i);
    let text = format!("Cut {name}. {words}");
    note(w, text.clone(), Some(id));
    Ok(text)
}

// --- Words --------------------------------------------------------------------------------

/// The best recruiter on your staff: the man who runs your board when you
/// hand it over.
pub fn coordinator(w: &World, j: usize) -> Option<usize> {
    let prog = &w.programs[j];
    [prog.oc, prog.dc].into_iter().chain(prog.position_coaches).flatten().max_by(|&a, &b| {
        w.coaches[a].measured().recruiting.same_cmp(&w.coaches[b].measured().recruiting).then(b.cmp(&a))
    })
}

pub fn coordinator_name(w: &World, j: usize) -> String {
    match coordinator(w, j) {
        Some(c) => format!("Your recruiting coordinator, {},", w.coaches[c].name),
        None => "Your recruiting coordinator".into(),
    }
}

pub(crate) fn stars_text(s: u8) -> String {
    if s == 0 { "unranked".into() } else { format!("{s}-star") }
}

fn count(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}

/// Positions in board order.
pub const BOARD_ORDER: [Position; 14] = [
    Position::QB,
    Position::RB,
    Position::WR,
    Position::TE,
    Position::OT,
    Position::IOL,
    Position::EDGE,
    Position::DT,
    Position::LB,
    Position::CB,
    Position::S,
    Position::K,
    Position::P,
    Position::LS,
];

pub fn division_of(w: &World, j: usize) -> Division {
    w.programs[j].division
}

/// Your staff's class plan: the scholarship spots it would fill at each
/// position for the class signing next, how many the class can still take,
/// the roster's open places and the NCAA's limits.
#[derive(Clone, Debug)]
pub struct ClassOutlook {
    pub sign_year: i32,
    pub need: [usize; crate::positions::POSITION_COUNT],
    pub slots: usize,
    pub room: usize,
    pub limit: usize,
    pub signees: usize,
    pub whole_roster: bool,
    /// What `room` and `slots` are made of (sanity check J7, `class_places`):
    /// the men on the roster expected back (a sum of chances), the signees
    /// and signed transfers taking a place, the specialists' walk-on places
    /// the plan keeps under the limit, and the yearly signing cap left.
    /// `room` is the limit less `back` and `signed_places` rounded, and
    /// `slots` is `room` less `held`, held to `cap_left`.
    pub back: f64,
    pub signed_places: usize,
    pub held: usize,
    pub cap_left: usize,
    /// The men with a place it leaves out because you planned their cuts.
    pub planned: usize,
}

pub fn outlook(w: &World, j: usize) -> ClassOutlook {
    rec::class_outlook(w, j)
}

/// The NCAA's limit on official visits a recruit may take on day `d`:
/// five to June 30, 2023, none since (minor bug B1).
pub fn official_cap(d: crate::calendar::Date) -> Option<usize> {
    rec::official_cap(d)
}

pub use rec::{PortalReasons, multi_transfers_free, would_sit};

pub fn next_class(w: &World) -> i32 {
    rec::next_class(w)
}

/// How a recruit sees the schools after him, as your staff hears it: each
/// school recruiting him with its appeal (your own with your promise), best
/// first. The numbers stay in the engine's units; the screens turn them
/// into words.
pub fn race(w: &World, id: u32) -> Vec<(usize, f64)> {
    let Some(i) = super::index_of(w, id) else { return Vec::new() };
    race_at(w, i)
}

pub fn race_at(w: &World, i: usize) -> Vec<(usize, f64)> {
    let schools = offered_by(w, i);
    let appeals = rec::appeals(w, i, &schools, None);
    let mut v: Vec<(usize, f64)> = schools.into_iter().zip(appeals).collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// The schools with an offer out to him today, yours too, in id order.
pub(crate) fn offered_by(w: &World, i: usize) -> Vec<usize> {
    let p = &w.people[i];
    let j = super::program(w);
    let mut schools: Vec<usize> = p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)).collect();
    if let Some(c) = p.cal.commit {
        schools.push(c.0);
    }
    if let Some(s) = p.cal.signed {
        schools.push(s.program);
    }
    if let Some(j) = j
        && offered_here(w, p.player.id)
    {
        schools.push(j);
    }
    schools.sort_unstable();
    schools.dedup();
    schools
}

/// A recruit's satisfaction bar for your offer (Cain 2026-11-07: a
/// recruit happy with your offer shouldn't wait for his commitment wave),
/// in `race`'s units: how far you must lead the next school before he
/// commits to you on the spot. It follows when he'd decide anyway (T5.2):
/// a summer committer needs less, a February signer more, each his own by
/// his traits and his draw (`portal::own_bar`). Real recruits commit on
/// the spot to a dream offer; the rest wait for their visits. Proposed,
/// not confirmed: 0.04 for the earliest wave up to 0.13 for a February
/// signer, against a feel for a school of about 0.07 either way.
pub fn hs_bar(w: &World, i: usize) -> f64 {
    let base = match w.people[i].cal.commit_timing {
        Some(crate::world::CommitTiming::Summer(n)) => 0.04 + 0.01 * n.min(4) as f64,
        Some(crate::world::CommitTiming::Early) => 0.1,
        _ => 0.13,
    };
    super::portal::own_bar(w, i, base)
}

/// With no other school after him, he weighs your offer against waiting
/// for one (proposed, not confirmed).
pub(crate) const HS_ALONE: f64 = 0.06;

/// Your staff's read of where you stand against a recruit's bar: 0 far
/// off, 1 there (the screens' meter).
pub fn hs_meter(w: &World, i: usize) -> Option<f64> {
    hs_read(w, i).map(|x| x.meter)
}

/// Your staff's read of where your offer stands with a recruit today, in
/// words and as the meter (recruit negotiation, item 1;
/// `offer_read::shown`).
pub fn hs_read(w: &World, i: usize) -> Option<super::offer_read::Shown> {
    let j = super::program(w)?;
    let r = super::offer_read::read(w, i, j, None, 0.0)?;
    Some(super::offer_read::shown(w, i, &r))
}

/// Each morning: the recruits holding your offer who now clear their bar,
/// as far as your staff takes a yes without you (`class_room`), read once
/// and again after each commitment the morning takes, since a flip takes a
/// place no offer held for him.
fn board_bar(w: &mut World, j: usize) {
    let ids: Vec<u32> = w
        .front_office
        .college
        .board
        .iter()
        .filter(|t| t.offered.is_some() && t.pulled.is_none())
        .map(|t| t.id)
        .collect();
    let mut left = ids.as_slice();
    while !left.is_empty() {
        // Nobody commits between two men who aren't taken, so the world
        // stands still from one commitment to the next and every school's
        // line and room is read once for all of them (`PaidScope`), not
        // again for each man.
        let next = {
            let _paid = rec::PaidScope::open(w);
            let mut room: Option<(HashMap<u32, bool>, crate::world::counts::PlacesLeft)> = None;
            left.iter()
                .position(|&id| {
                    race_ready(w, j, id) && room.get_or_insert_with(|| class_room_with(w, j)).0.get(&id) != Some(&false)
                })
                .zip(room.map(|r| r.1))
        };
        let Some((k, places)) = next else { break };
        commit_with(w, j, left[k], &places);
        left = &left[k + 1..];
    }
}

/// A recruit of the class signing next who holds your offer, leads his
/// race for you by his bar and has a place in your class commits to you
/// now (one committed elsewhere flips), and signs at the first signing day
/// open to him. Some words for you. You asked him yourself, so your
/// staff's plan at his position doesn't stop it (`commit_ready`).
pub(crate) fn board_check(w: &mut World, j: usize, id: u32) -> Option<String> {
    if !commit_ready(w, j, id) {
        return None;
    }
    commit_here(w, j, id)
}

/// The same after an offer or a number from your board: a man your staff
/// would take commits at once (`class_room`), and one past the plan at his
/// position is yours to take (`take_yes`), so offers sent together to one
/// position don't fill the class with it.
fn offer_check(w: &mut World, j: usize, id: u32) -> Option<String> {
    if !race_ready(w, j, id) {
        return None;
    }
    if class_room(w, j).get(&id) != Some(&false) {
        return commit_here(w, j, id);
    }
    no_place_words(w, j, id).map(|n| format!("He'd say yes today, but {n}. {FORCE_HINT}"))
}

/// [`offer_check`] for what comes with a date (`deadlines::yours::set`): a
/// man it already wins over commits now, and needs no day.
pub(crate) fn yes_now(w: &mut World, j: usize, id: u32) -> Option<String> {
    offer_check(w, j, id)
}

/// He says yes to your date (`deadlines::yours::says_yes`): he commits
/// that evening, whatever the class did meanwhile (`commit_with`).
pub(crate) fn date_yes(w: &mut World, j: usize, id: u32) -> Option<String> {
    commit_here(w, j, id)
}

/// Your date passed without his word (`deadlines::yours::passed`). `back`
/// None: the offer went with it, and he stays on your board without one.
/// Else only what came with the date goes: your numbers before it come
/// back, when money hung on it. Never a pulled offer: the day was agreed.
pub(crate) fn date_passed(w: &mut World, id: u32, back: Option<Option<(Option<f64>, Option<f64>)>>) {
    let Some(t) = w.front_office.college.board.iter_mut().find(|t| t.id == id) else { return };
    match back {
        None => {
            t.offered = None;
            t.priority = false;
        }
        Some(Some((nil, coll))) => (t.nil, t.nil_coll) = (nil, coll),
        Some(None) => {}
    }
}

/// Where the override is, for every line that says a yes waits.
pub(crate) const FORCE_HINT: &str = "Force Sign, in his menu under More, takes his yes at once.";

/// Why you can't take a recruit's yes yourself today (`take_yes`), or None
/// when he waits only for your word.
pub fn force_block(w: &World, id: u32) -> Option<String> {
    let Some(j) = super::program(w) else { return Some("You have no college job.".into()) };
    let Some(i) = super::index_of(w, id) else { return Some("No such player.".into()) };
    if w.people[i].cal.commit.is_some_and(|c| c.0 == j) {
        return Some("He's committed to you already.".into());
    }
    if !offered_here(w, id) {
        return Some("He doesn't hold your offer.".into());
    }
    (!race_ready(w, j, id)).then(|| "He isn't ready to say yes today.".into())
}

/// Force Sign (Cain 2026-12-23: a spot opened "irregardless of the other
/// persons "wait""): you take a ready recruit's
/// yes yourself, whoever runs your board. Neither your staff's plan at his
/// position nor a full class stops it: past a full class he opens a place
/// of his own (`class_places::force`), so nobody else in the class loses
/// his, and the roster is yours to bring under its limit. A man who isn't
/// ready to say yes is never forced.
pub fn take_yes(w: &mut World, id: u32) -> Result<String, String> {
    if let Some(why) = force_block(w, id) {
        return Err(why);
    }
    let j = super::program(w).ok_or("You have no college job.")?;
    let waits = class_room(w, j).get(&id) == Some(&false);
    let full = crate::world::counts::places_left(w, j).open == 0;
    let text = commit_here(w, j, id).ok_or("No such player.")?;
    if waits {
        super::class_places::force(w, id, full);
    }
    Ok(text)
}

/// Why a recruit or a transfer can't say yes to you on the spot today (the
/// Headhunter's Not Signed Yet), or Ok: he holds your offer and has sat
/// across from you.
pub(crate) fn spot_open(w: &World, j: usize, i: usize) -> Result<(), String> {
    let p = &w.people[i];
    let id = p.player.id;
    if p.cal.portal.is_some() {
        return super::portal::spot_open(w, id);
    }
    if p.stage != Stage::HighSchool && p.stage != Stage::PrepSchool || p.cal.signed.is_some() {
        return Err("He isn't a recruit who can still say yes.".into());
    }
    if p.cal.commit.is_some_and(|c| c.0 == j) {
        return Err("He's committed to you already.".into());
    }
    if !offered_here(w, id) {
        return Err("Offer him first.".into());
    }
    let sat = p.cal.visits.iter().any(|v| v.0 == j) || crate::world::folk::dialogue::home_talk(p, j) != 0.0;
    if !sat {
        return Err("He says it to your face: have him on a visit or sit down in his home first.".into());
    }
    Ok(())
}

/// He says yes on the spot, whatever he told anybody else.
pub(crate) fn spot_yes(w: &mut World, j: usize, id: u32) -> Result<String, String> {
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if w.people[i].cal.portal.is_some() {
        return super::portal::spot_yes(w, id);
    }
    let full = crate::world::counts::places_left(w, j).open == 0;
    commit_here(w, j, id).ok_or("No such player.")?;
    if full {
        super::class_places::force(w, id, true);
    }
    Ok(format!("{} said yes on the spot. He's yours, and nobody talks him out of it.", w.people[i].name))
}

/// What Force Sign leads to, for its confirm: where his yes puts the class.
#[derive(Clone, Copy, Debug)]
pub struct ForceRead {
    /// How many commitments past the class's places he makes it, 0 when it
    /// has a place for him.
    pub over: usize,
    /// How many of them hold places you opened, his among them: men who
    /// have to leave the roster, for no commitment loses his place for him.
    pub opened: usize,
    /// His number at his position, and your staff's plan there.
    pub at: usize,
    pub plan: usize,
    /// The limit the class counts against, on the whole roster or on
    /// scholarships, and the season it binds.
    pub limit: usize,
    pub whole_roster: bool,
    pub season: i32,
}

pub fn force_read(w: &World, id: u32) -> Option<ForceRead> {
    let j = super::program(w)?;
    let i = super::index_of(w, id)?;
    let now = super::class_places::read(w, j);
    let left = crate::world::counts::places_left(w, j);
    let o = outlook(w, j);
    let pos = w.people[i].player.position.index();
    let plan = o.need[pos];
    let over = (1 - now.raw()).max(0) as usize;
    let opened = super::class_places::forced(w, now.year).iter().filter(|f| f.1).count();
    Some(ForceRead {
        over,
        opened: over.min(opened + 1),
        whole_roster: o.whole_roster,
        at: plan + left.past[pos] - left.at[pos] + 1,
        plan,
        limit: now.limit as usize,
        season: now.year,
    })
}

/// His commitment to you, taken: the board's line and the inbox's.
fn commit_here(w: &mut World, j: usize, id: u32) -> Option<String> {
    let left = crate::world::counts::places_left(w, j);
    commit_with(w, j, id, &left)
}

/// [`commit_here`] with the class's places read already (`counts::places_left`
/// today, before he commits).
fn commit_with(w: &mut World, j: usize, id: u32, left: &crate::world::counts::PlacesLeft) -> Option<String> {
    let i = super::index_of(w, id)?;
    let p = &w.people[i];
    let from = p.cal.commit.map(|c| w.program_name(c.0).to_string());
    let today = w.today;
    let past = no_place(left, p.player.position) == Some(NoPlace::Position);
    let date = crate::world::deadlines::yours::open(w, id).copied();
    let dated = date.filter(|x| today >= x.answers);
    rec::commit_now(w, i, j, today, false);
    // You gave your word on his place, so he has it even when the class
    // filled up meanwhile: he opens one of his own, as a Force Sign does.
    if date.is_some() && left.open == 0 {
        super::class_places::force(w, id, true);
    }
    // The morning scan has heard it from you already.
    let seen = standing(&w.programs, &w.people[i], j);
    if let Some(t) = w.front_office.college.board.iter_mut().find(|t| t.id == id) {
        t.seen = seen;
    }
    let p = &mut w.people[i];
    if p.cal.commit_timing.is_none_or(|t| t > crate::world::CommitTiming::Early) {
        p.cal.commit_timing = Some(crate::world::CommitTiming::Early);
    }
    let (name, pos) = (p.name.clone(), p.player.position);
    let text = match (from, dated) {
        (Some(old), None) => {
            format!("{name} ({pos}) flips his commitment from {old} to you: your offer was what he wanted.")
        }
        (Some(old), Some(x)) => format!(
            "{name} ({pos}) flips his commitment from {old} to you before your date of {} runs out.",
            crate::calendar::text::date_words(x.by)
        ),
        (None, None) => {
            format!("{name} ({pos}) commits to you: your offer was what he wanted, and he's done waiting.")
        }
        (None, Some(x)) => crate::world::deadlines::yours::yes_words(w, i, &x),
    };
    let text = if past { format!("{text} He is past your staff's plan at {pos}.") } else { text };
    note(w, text.clone(), Some(id));
    tell(w, today, text.clone(), false);
    Some(text)
}

/// Whether a recruit would commit to you today if you asked him
/// (`board_check`'s rule without doing it): he would say yes
/// (`race_ready`) and the class has a place left your dates don't hold for
/// others. A full plan at his position doesn't stop you, only your staff
/// (`class_room`). Live talks
/// v3 (lane N5a): asking him to commit runs `board_check`.
pub(crate) fn commit_ready(w: &World, j: usize, id: u32) -> bool {
    race_ready(w, j, id) && !matches!(class_full(w, j, id), Some(NoPlace::Class | NoPlace::Held))
}

/// Whether the class itself has no place for him, whatever your staff's
/// plan at his position: full of commitments, or down to the places your
/// dates hold for other men.
pub(crate) fn class_full(w: &World, j: usize, id: u32) -> Option<NoPlace> {
    use crate::world::deadlines::{open_on, yours::held};
    let open = crate::world::counts::places_left(w, j).open;
    if open_on(w, id, j).is_some() {
        None
    } else if open == 0 {
        Some(NoPlace::Class)
    } else {
        (open <= held(w, j).all).then_some(NoPlace::Held)
    }
}

/// Whether a recruit would say yes to you today: of the class signing
/// next, holding your offer, not yours already, and leading his race for
/// you by his bar.
pub(crate) fn race_ready(w: &World, j: usize, id: u32) -> bool {
    let Some(i) = super::index_of(w, id) else { return false };
    let p = &w.people[i];
    if p.stage != Stage::HighSchool
        || p.cal.signed.is_some()
        || p.class_of != rec::next_class(w)
        || p.cal.commit.is_some_and(|c| c.0 == j)
        || !offered_here(w, id)
    {
        return false;
    }
    // His lead for you against his bar, a sole offer's against waiting for
    // another (recruit negotiation, `offer_read`).
    super::offer_read::read(w, i, j, None, 0.0).is_some_and(|r| r.commits())
}

/// Whether your staff takes a yes from each recruit holding your offer
/// without asking you, by player id: the rule its daily commitments keep.
/// A place is taken by a commitment, never by an offer: more offers out
/// than places is how recruiting works.
///
/// - The class is full of commitments (`counts::places_left`): no yes is
///   taken, by your staff or by you (Cain 2026-12-01).
/// - The class and his position have a place: the first yeses take them,
///   as at every AI school.
/// - A place a date of yours holds for another man isn't given away while
///   the day runs (`deadlines::yours::held`); the man himself has it.
/// - The class has places but the commitments at his position fill your
///   staff's plan there: the plan is guidance, not a limit (Cain
///   2026-12-23). Your staff takes him when talent beats need (`over_plan`,
///   as an AI staff does); any other is your call (`take_yes`), and his
///   offer stands meanwhile.
///
/// When several say yes on one morning, your board's order decides who
/// goes first (`board_bar`). A commitment you hold keeps his place. One
/// committed elsewhere who would flip needs a place as an open one does.
/// Recruits of another class, the signed and the gone are not in it.
pub fn class_room(w: &World, j: usize) -> HashMap<u32, bool> {
    class_room_with(w, j).0
}

/// [`class_room`] with the class's places it is read from.
fn class_room_with(w: &World, j: usize) -> (HashMap<u32, bool>, crate::world::counts::PlacesLeft) {
    let left = crate::world::counts::places_left(w, j);
    let live: Vec<u32> = w
        .front_office
        .college
        .board
        .iter()
        .filter(|t| t.offered.is_some() && t.pulled.is_none())
        .map(|t| t.id)
        .collect();
    let at = super::indices(w, &live);
    let held = crate::world::deadlines::yours::held(w, j);
    // Whether a recruit nobody has yet, at a position with places left,
    // stands above the man being read: your board is best first.
    let mut open_above = false;
    let mut room = HashMap::new();
    for id in live {
        let Some(&i) = at.get(&id) else { continue };
        let p = &w.people[i];
        if p.class_of != left.year {
            continue;
        }
        let pos = p.player.position;
        match standing(&w.programs, p, j) {
            Standing::CommittedHere => {
                room.insert(id, true);
            }
            s @ (Standing::Open | Standing::CommittedElsewhere) => {
                let dated = held.all > 0 && crate::world::deadlines::open_on(w, id, j).is_some();
                let takes = match no_place_beside(&left, pos, &held, dated) {
                    None => true,
                    Some(NoPlace::Class | NoPlace::Held) => false,
                    Some(NoPlace::Position) => !open_above && over_plan(&left, pos),
                };
                room.insert(id, takes);
                open_above |= s == Standing::Open && left.at[pos.index()] > 0;
            }
            _ => {}
        }
    }
    (room, left)
}

/// Whether your staff may go past its plan at a position without you, for a
/// recruit above everyone still open at the positions with places left:
/// the AI staffs' own rule (`recruiting::OVER_PLAN`, talent beats need),
/// read on your board's order. Kickers, punters and snappers follow the
/// plan exactly.
fn over_plan(left: &crate::world::counts::PlacesLeft, pos: Position) -> bool {
    !pos.is_specialist() && left.past[pos.index()] < rec::OVER_PLAN
}

/// Why your staff doesn't take a yes for the class signing next
/// (`class_room`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPlace {
    /// The commitments you hold fill the class's places.
    Class,
    /// The class has places, but the commitments you hold at his position
    /// fill your staff's plan there: your call (`take_yes`).
    Position,
    /// The last place, in the class or at his position, is held for a man
    /// you gave a date (`deadlines::yours::held`).
    Held,
}

impl NoPlace {
    /// The board's key for the pill.
    pub fn key(self) -> &'static str {
        match self {
            NoPlace::Class => "class",
            NoPlace::Position => "position",
            NoPlace::Held => "held",
        }
    }

    /// Your staff's words for a yes that waits.
    pub fn words(self, pos: Position) -> String {
        match self {
            NoPlace::Class => "your class has no place for him yet: the commitments you hold fill it".to_string(),
            NoPlace::Position => format!(
                "the commitments you hold at {} fill your staff's plan there: the class has places, so taking him is your call",
                pos.name()
            ),
            NoPlace::Held => "the last place is held for a man you gave a date".to_string(),
        }
    }
}

/// Why a yes at `pos` finds the class or your staff's plan at his position
/// full, among the places left (`class_room`).
pub fn no_place(left: &crate::world::counts::PlacesLeft, pos: Position) -> Option<NoPlace> {
    if left.open == 0 {
        Some(NoPlace::Class)
    } else if left.at[pos.index()] == 0 {
        Some(NoPlace::Position)
    } else {
        None
    }
}

/// [`no_place`] with the places your dates hold taken out
/// (`deadlines::yours::held`). `dated`: he is one of the men they are held
/// for, so his is there whatever fills the class.
fn no_place_beside(
    left: &crate::world::counts::PlacesLeft,
    pos: Position,
    held: &crate::world::deadlines::yours::Held,
    dated: bool,
) -> Option<NoPlace> {
    if dated {
        return None;
    }
    let k = pos.index();
    no_place(left, pos)
        .or_else(|| (left.open <= held.all || (held.at[k] > 0 && left.at[k] <= held.at[k])).then_some(NoPlace::Held))
}

/// What a yes meets in program `j`'s class today: its places left and the
/// ones your dates hold. Reading them walks the class plan, so whoever asks
/// about more than one recruit reads them once.
pub struct PlacesToday {
    j: usize,
    left: crate::world::counts::PlacesLeft,
    held: crate::world::deadlines::yours::Held,
}

impl PlacesToday {
    pub fn read(w: &World, j: usize) -> PlacesToday {
        PlacesToday {
            j,
            left: crate::world::counts::places_left(w, j),
            held: crate::world::deadlines::yours::held(w, j),
        }
    }

    /// Why a recruit holding your offer has no place in the class today, or
    /// None when he has one (`class_room`).
    pub fn why(&self, w: &World, id: u32) -> Option<NoPlace> {
        let i = super::index_of(w, id)?;
        let dated = crate::world::deadlines::open_on(w, id, self.j).is_some();
        no_place_beside(&self.left, w.people[i].player.position, &self.held, dated)
    }

    /// The same in your staff's words, with the man and the day a held
    /// place waits for.
    pub fn words(&self, w: &World, id: u32) -> Option<String> {
        let why = self.why(w, id)?;
        let pos = w.people[super::index_of(w, id)?].player.position;
        let at = (self.left.open > self.held.all).then_some(pos);
        if why == NoPlace::Held
            && let Some((name, day)) = crate::world::deadlines::yours::holder(w, self.j, at)
        {
            let day = crate::calendar::text::date_words(day);
            return Some(match at {
                Some(p) => format!("the last place at {} is held for {name} until {day}", p.name()),
                None => format!("the last place in your class is held for {name} until {day}"),
            });
        }
        Some(why.words(pos))
    }
}

/// [`PlacesToday::why`] for one recruit.
pub fn no_place_for(w: &World, j: usize, id: u32) -> Option<NoPlace> {
    PlacesToday::read(w, j).why(w, id)
}

/// [`PlacesToday::words`] for one recruit.
pub fn no_place_words(w: &World, j: usize, id: u32) -> Option<String> {
    PlacesToday::read(w, j).words(w, id)
}

/// What program `j` means to a recruit today, in `race`'s units (your own
/// program with your NIL promise).
pub fn appeal_of(w: &World, i: usize, j: usize) -> f64 {
    rec::appeal(w, i, j, None)
}

/// What a school means to a recruit reason by reason (board 8), in
/// `race`'s units: close to home, playing time, NIL money, coaching and
/// development, winning and the name, academics, and his ties and feel.
/// Each is (appeal points, the school's score 0-1); they add up to its
/// appeal in `race`.
pub fn reasons(w: &World, i: usize, j: usize) -> [(f64, f64); 7] {
    rec::reason_parts(w, i, j, None)
}

/// How much each of the six weighed reasons counts with whoever decides for
/// him. True values: a screen shows them only through your staff's read.
pub fn reason_weights(w: &World, i: usize) -> [f64; 6] {
    rec::reason_weights(w, i)
}

/// How firmly a committed recruit holds, in the same units as `race`.
pub fn hold(w: &World, i: usize) -> f64 {
    rec::commitment_hold(w, i)
}

/// The collective's usual NIL offer to a recruit from your program.
pub fn usual_offer(w: &World, j: usize, id: u32) -> f64 {
    super::index_of(w, id).map_or(0.0, |i| rec::usual_nil_offer(w, j, i))
}

/// The usual offer to a recruit from program `j` as you hand it out (B18):
/// (the part you set, the collective's own deal as NIL Go clears it). In
/// two pots the first is the school's revenue share; before July 2025 it is
/// the whole offer and the second is nothing.
pub fn usual_parts(w: &World, j: usize, id: u32) -> (f64, f64) {
    let Some(i) = super::index_of(w, id) else { return (0.0, 0.0) };
    let (school, coll) = rec::usual_nil_parts(w, j, i);
    if ncaa::two_pots(w.today) { (school, coll) } else { (school + coll, 0.0) }
}

/// The NIL money a recruit weighs from program `j` today: from yours what
/// you promise as he weighs it (in two pots your revenue share and what NIL
/// Go would clear of your collective deal, B18), nothing but the
/// scholarship without a number while the board is yours; from any other
/// school its usual offer.
pub fn weighed_offer(w: &World, j: usize, id: u32) -> f64 {
    let Some(i) = super::index_of(w, id) else { return 0.0 };
    rec::offer_money(w, j, i)
}

/// Whether his transcript meets your division's academic line today (the
/// NCAA's, or the NAIA's own; none in Division III or at junior colleges)
/// and your school's own (`Program::admits`).
pub fn qualifies(w: &World, j: usize, i: usize) -> &'static str {
    let p = &w.people[i];
    let gpa = rec::eligibility_gpa(p.bg.gpa, p.cal.test_score, p.class_of);
    if w.programs[j].admits(p.bg.gpa) == Admit::No {
        return "Not admitted yet";
    }
    match rec::ncaa_tier(w.programs[j].division, gpa) {
        rec::Eligibility::Qualifier => "Qualifier",
        rec::Eligibility::AcademicRedshirt => "Academic redshirt",
        rec::Eligibility::NonQualifier => "Not qualified yet",
    }
}

/// The pill on a recruit who can't sign with program `j` as things stand
/// (hands-on lane J17, Cain 2026-12-06).
pub const CANT_SIGN: &str = "Can't sign yet";

/// Your staff's word on a recruit the academic line keeps from signing with
/// program `j` as things stand (hands-on lane J17): the signing stage skips
/// an offer to a man under it (`recruiting::run_signing_stage`), so on
/// signing day he signs elsewhere or nowhere. None when he would qualify or
/// sign as an academic redshirt. The words name what he needs, from what
/// his file shows: his core GPA and, through the class of 2020, his test
/// score on the NCAA's sliding scale (`recruiting::eligibility_gpa`). A
/// three-star or better a term's work from the line may still get there by
/// summer school, as the signing stage lets him. A school with admissions
/// of its own (`Program::admits`) has the same word for a man under them.
/// It reads today's transcript, so it goes the day he qualifies.
pub fn short_of_line(w: &World, j: usize, i: usize) -> Option<String> {
    let p = &w.people[i];
    let div = w.programs[j].division;
    let gpa = p.bg.gpa;
    let elig = rec::eligibility_gpa(gpa, p.cal.test_score, p.class_of);
    let bar = w.programs[j].admissions_bar;
    if rec::ncaa_tier(div, elig) != rec::Eligibility::NonQualifier {
        let shown = (gpa * 100.0).round() / 100.0;
        return (w.programs[j].admits(gpa) == Admit::No).then(|| {
            // The school's exceptions stop at a C average.
            let line = if w.programs[j].special_admits > 0 { LINE_TO_SIGN } else { bar };
            let bends = if line < bar {
                format!(" asks {bar:.2} and makes no exception under {line:.2}")
            } else {
                format!(" asks {bar:.2}")
            };
            format!(
                "Your staff: his core GPA is {shown:.2}, and your admissions office{bends}. As things stand he can't sign with you: he needs {:.2} more first.",
                (line - shown).max(0.01)
            )
        });
    }
    let level = if div == Division::D2 { "Division II" } else { "Division I" };
    // The GPA as his file shows it, to two places.
    let shown = (gpa * 100.0).round() / 100.0;
    let under = gpa < LINE_TO_SIGN;
    // Through the class of 2020 a test score had to meet the sliding scale
    // at his GPA, and at 2.00 once he reaches it.
    let test_short = p.cal.test_score.filter(|_| p.class_of <= 2020).and_then(|score| {
        let at = gpa.max(LINE_TO_SIGN);
        let want = ((980.0 + 464.0 * (2.3 - at)) / 10.0).ceil() as u32 * 10;
        (score < want).then_some((score, want))
    });
    let mut s = match (under, test_short) {
        (true, None) => format!(
            "Your staff: his core GPA is {shown:.2}, under the NCAA's {level} line of 2.00. As things stand he can't sign with you: he needs {:.2} more first.",
            (LINE_TO_SIGN - shown).max(0.01)
        ),
        (true, Some((score, want))) => format!(
            "Your staff: his core GPA is {shown:.2}, under the NCAA's {level} line of 2.00, and at 2.00 his {score} SAT is short of the sliding scale's {want}. As things stand he can't sign with you."
        ),
        (false, Some((score, want))) => format!(
            "Your staff: his {score} SAT is short of the NCAA's sliding scale for his {shown:.2} core GPA. As things stand he can't sign with you: {level} needs an SAT of {want} at that GPA, or a 2.30 core GPA."
        ),
        // The line reads only these two; a man it stops is under one of them.
        (false, None) => return None,
    };
    if gpa + rec::TERM_LIFT >= rec::line_to_sign(p.cal.test_score, p.class_of) && recruiting_stars(p) >= 3 {
        s.push_str(" He's close: summer school and retaken courses could still get him there.");
    }
    Some(s)
}

/// The NCAA's core GPA to sign at all, in Division I and II (`ncaa_tier`),
/// and the least a school's own admissions take (`Program::admits`).
const LINE_TO_SIGN: f64 = 2.0;

/// The transfer windows around today: this season's winter window, the
/// spring one after it, last season's spring one, and a coaching change's
/// own window when one is set. Each: (opens, closes, name).
pub fn windows(w: &World) -> Vec<(Date, Date, &'static str)> {
    use crate::world::clock::{PortalWindow, portal_windows};
    let mut v = Vec::new();
    for season in [w.year - 1, w.year] {
        let rule = w.changes.rules(season).transfer;
        for (open, close, which) in portal_windows(season, rule) {
            let name = match which {
                PortalWindow::Winter => "Winter window",
                PortalWindow::Spring => "Spring window",
                PortalWindow::CoachChange => "Coaching change window",
                PortalWindow::Graduate => "Graduate transfers",
            };
            v.push((open, close, name));
        }
    }
    // The carousel's window is only for players whose head coach changed:
    // shown when yours did (review of minor bug B12).
    let changed = w.seat_college().is_some_and(|p| w.programs[p].hc_changed == crate::world::staff::cycle_year(w));
    if let Some((open, close)) = w.coach_window
        && changed
    {
        v.push((open, close, "Coaching change window"));
    }
    // Your own hire's window for your players (minor bug B15).
    if let Some((_, open, close)) = w.folk.window
        && !v.iter().any(|x| x.0 == open && x.1 == close)
    {
        v.push((open, close, "Coaching change window"));
    }
    v.retain(|x| x.1 >= w.today.add(-30));
    v.sort_by_key(|x| x.0);
    v
}

/// The next transfer window still to close, the open one first: (opens,
/// closes, name). Every screen that names the portal's next window reads
/// it here (minor bugs B12-B15).
pub fn next_window(w: &World) -> Option<(Date, Date, &'static str)> {
    windows(w).into_iter().find(|x| x.1 >= w.today)
}

/// The recruiting year's dates ahead (your level's calendar): commitment
/// waves, junior days, the first official visits, the NCAA's periods as
/// they change, the signing days and the money year. Each: (day, words).
pub fn key_dates(w: &World) -> Vec<(Date, String)> {
    let y = &w.dates;
    let s = y.season;
    let mut v: Vec<(Date, String)> = vec![
        (Date::ymd(s, 3, 20), "Commitment wave after junior days".into()),
        (Date::ymd(s, 4, 30), "Commitment wave after the spring evaluation period".into()),
        (Date::ymd(s, 6, 15), "Commitment wave after June camps and visits".into()),
        (Date::ymd(s, 8, 31), "Commitment wave before senior seasons".into()),
        (Date::ymd(s, 9, 1), "Seniors may take official visits".into()),
        (Date::ymd(s, 10, 31), "Commitment wave in the fall".into()),
        (y.signing_day, "National signing day".into()),
    ];
    let div = w.calendar_division();
    for (first, _) in crate::calendar::junior_spans(div, s) {
        v.push((first, "Junior days open: juniors visit campus on Saturdays".into()));
    }
    if let Some(p) = &w.prev_dates
        && p.signing_day >= w.today
    {
        v.push((p.signing_day, "National signing day".into()));
    }
    if w.changes.rules(s).junior_officials {
        v.push((Date::ymd(s, 4, 1), "Juniors may take official visits (to 30 June)".into()));
    }
    if let Some(e) = y.early_signing {
        v.push((e, "Early signing period opens".into()));
    }
    if ncaa::nil_era(s) {
        v.push((y.money_year, "The NIL money year starts: deals are paid".into()));
    }
    for (open, close, name) in windows(w) {
        v.push((open, format!("{name} opens (to {})", date_text(close))));
    }
    // Your division's recruiting periods as they change.
    let mut d = w.today;
    let mut last = recruiting_period(div, d);
    while d < y.super_bowl {
        d = d.add(1);
        let p = recruiting_period(div, d);
        if p != last {
            v.push((d, format!("{} begins", upper_first(p.name()))));
            last = p;
        }
    }
    v.retain(|x| x.0 >= w.today);
    v.sort_by_key(|x| x.0);
    v
}

/// The next day letters can be signed: the early period, then February's
/// national signing day.
pub fn next_signing(w: &World) -> Option<(Date, &'static str)> {
    let y = &w.dates;
    let mut v: Vec<(Date, &'static str)> = vec![(y.signing_day, "National signing day")];
    if let Some(p) = &w.prev_dates {
        v.push((p.signing_day, "National signing day"));
    }
    if let Some(e) = y.early_signing {
        v.push((e, "Early signing period"));
    }
    v.into_iter().filter(|s| s.0 >= w.today).min_by_key(|s| s.0)
}

/// The recruiting period today on your own calendar, in words, and what it
/// allows.
pub fn period_today(w: &World) -> (&'static str, &'static str) {
    if !crate::calendar::has_calendar(w.calendar_division()) {
        return ("no recruiting calendar", "Your level sets no periods: visits, calls and home visits on any day.");
    }
    let p = w.your_period(w.today);
    let rule = match p {
        Period::Contact => "In-person contact on and off campus: home visits, official and unofficial visits.",
        Period::Evaluation => "Coaches may watch practices and games but not talk off campus; visits on campus.",
        Period::Quiet => "Contact only on your campus: official and unofficial visits, no home visits.",
        Period::Dead => "No in-person contact at all: calls, messages and offers only.",
    };
    (p.name(), rule)
}

/// What your staff learns about a recruit's family by being around them:
/// who decides and what weighs with them, plus his transcript. The screens
/// turn it into sentences, never numbers.
#[derive(Clone, Copy, Debug)]
pub struct FamilyRead {
    pub decider: crate::world::background::Decider,
    pub money: f64,
    pub close_to_home: f64,
    pub playing_time: f64,
    pub academics: f64,
    pub development: f64,
    pub prestige: f64,
    pub gpa: f64,
}

pub fn family_read(w: &World, i: usize) -> FamilyRead {
    let p = &w.people[i];
    let x = &p.family.decider_wants;
    FamilyRead {
        decider: p.family.decider,
        money: x.money,
        close_to_home: x.close_to_home,
        playing_time: x.playing_time,
        academics: x.academics,
        development: x.development,
        prestige: x.prestige,
        gpa: p.bg.gpa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::recruiting::SignStage;
    use crate::world::seat::{Job, You};
    use crate::world::{Person, WorldOptions};

    fn you() -> You {
        You {
            name: "Test Coach".into(),
            age: 44,
            ethnicity: crate::world::ethnicity::Ethnicity::White,
            home_state: 0,
            ex_pro: false,
            reputation: 10.0,
            renown: 10.0,
            played: None,
            ability: crate::world::ten::Ability::all(10.0),
            contacts: 10.0,
            path: Default::default(),
            style: Default::default(),
            road: String::new(),
            yours: Default::default(),
            profile: Default::default(),
            born: crate::calendar::born::unknown(),
            aura: 0.0,
            came_up: None,
            she: false,
        }
    }

    /// A tiny world with three high school classes, with or without your
    /// career at an FBS program.
    fn world(career: bool) -> (World, usize) {
        let mut w = World::empty(WorldOptions { scale: 0.002, ..Default::default() });
        for age in [17, 16, 15] {
            w.add_class_aged(age);
        }
        // A scholarship school: the service academies give none.
        let j = w.programs.iter().position(|p| p.division == Division::FBS && !ncaa::service_academy(p)).unwrap();
        if career {
            w.start_career(&you(), Job::College(j), 7);
        }
        (w, j)
    }

    fn recruit(w: &World, class_of: i32, nth: usize) -> usize {
        let mut v: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool && p.class_of == class_of && !p.player.position.is_specialist()
            })
            .collect();
        v.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()));
        v[nth.min(v.len() - 1)]
    }

    /// Without a career nothing in the desk reaches the world: every hook
    /// answers None and the desk's day leaves the world as it was.
    #[test]
    fn a_world_without_a_career_is_untouched() {
        let (mut w, _) = world(false);
        assert!(stage_board(&w).is_none());
        assert!(visits_program(&w).is_none());
        assert!(portal_wants(&w).is_none());
        assert!(stay_talks(&w).is_none());
        assert!(roster_deals(&w).is_none());
        let before = serde_json::to_string(&w.front_office).unwrap();
        let today = w.today;
        day(&mut w, today);
        assert_eq!(serde_json::to_string(&w.front_office).unwrap(), before);
        let first = w.people[0].player.id;
        assert!(offer(&mut w, first).is_err());
    }

    /// A duty handed to your staff runs as the AI's: the hooks give the
    /// visit days and the portal nothing of yours, the board's offers wait
    /// on your signature (SK26) and an offer of your own is refused with
    /// the staff's words; a visit or portal offer you make yourself still
    /// stands (SC6). NIL is never the staff's: every NIL dollar is yours
    /// (Cain 2026-11-07).
    #[test]
    fn a_staff_duty_runs_like_the_ai() {
        let (mut w, _) = world(true);
        assert!(stage_board(&w).is_some(), "the board is yours by default");
        assert!(visits_program(&w).is_some());
        assert!(portal_wants(&w).is_some());
        for d in [Duty::Board, Duty::Visits, Duty::Portal, Duty::Nil] {
            w.front_office.set_owner(d, Owner::Staff);
        }
        assert_eq!(w.front_office.owner(Duty::Nil), Owner::You, "NIL can't be handed off");
        fill_deals(&mut w);
        assert!(roster_deals(&w).is_some(), "July 1 pays your deals");
        // SK26: a board handed to your staff still waits on your
        // signature, so the signing stage keeps reading it.
        assert!(stage_board(&w).is_some());
        assert!(visits_program(&w).is_none());
        assert!(portal_wants(&w).is_none());
        assert!(stay_talks(&w).is_none());
        let class = rec::next_class(&w);
        let id = w.people[recruit(&w, class, 0)].player.id;
        let e = offer(&mut w, id).unwrap_err();
        assert!(e.contains("coordinator"), "{e}");
        let soon = w.today.add(10);
        // A visit you set yourself is weighed on the calendar's rules, not
        // refused for the staff's duty (SC6).
        if let Err(e) = set_visit(&mut w, id, VisitKind::Unofficial, soon) {
            assert!(!e.contains("staff"), "{e}");
        }
    }

    /// Visits keep the NCAA's calendar: nothing in a dead period, a home
    /// visit only in a contact period and only for a senior, an official
    /// starts on a Friday and is the class signing next's, one per school.
    #[test]
    fn visits_keep_the_ncaa_calendar() {
        let (w, j) = world(true);
        let class = rec::next_class(&w);
        let senior = recruit(&w, class, 3);
        let soph = recruit(&w, class + 2, 3);
        let y = &w.dates;
        let mut d = w.today.add(1);
        let (mut dead, mut contact_home, mut open_saturday) = (0, 0, 0);
        while d <= y.super_bowl {
            let period = w.period(j, d);
            if period == Period::Dead {
                dead += 1;
                for k in VisitKind::ALL {
                    assert!(visit_rule(&w, senior, k, d).is_some(), "{} on a dead day {}", k.name(), date_text(d));
                }
            }
            if period != Period::Contact {
                assert!(visit_rule(&w, senior, VisitKind::Home, d).is_some());
            } else if d.weekday() != Weekday::Sun {
                contact_home += 1;
                assert!(visit_rule(&w, senior, VisitKind::Home, d).is_none(), "home visit on {}", date_text(d));
                assert!(visit_rule(&w, soph, VisitKind::Home, d).is_some(), "a sophomore at home");
            }
            if d.weekday() != Weekday::Fri {
                assert!(visit_rule(&w, senior, VisitKind::Official, d).is_some());
            }
            assert!(visit_rule(&w, soph, VisitKind::Official, d).is_some(), "a sophomore's official");
            if period != Period::Dead && d.weekday() == Weekday::Sat && !(9..=11).contains(&d.month()) {
                open_saturday += 1;
                assert!(visit_rule(&w, soph, VisitKind::Unofficial, d).is_none(), "unofficial {}", date_text(d));
            }
            d = d.add(1);
        }
        assert!(dead > 0 && contact_home > 0 && open_saturday > 0, "{dead} {contact_home} {open_saturday}");
    }

    /// Your board goes through the world's own signing day: your offer is on
    /// his list, a recruit nobody else wants who holds only your offer signs
    /// with you, and one you never offered gets no scholarship from you.
    #[test]
    fn your_offers_go_through_the_signing_day() {
        let (mut w, j) = world(true);
        w.front_office.fill_board = false;
        let class = rec::next_class(&w);
        // The class's last two qualifiers (no specialists): no AI board reaches them.
        let div = w.programs[j].division;
        let mut v: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool
                    && p.class_of == class
                    && !p.player.position.is_specialist()
                    && rec::ncaa_tier(div, rec::eligibility_gpa(p.bg.gpa, p.cal.test_score, class))
                        == rec::Eligibility::Qualifier
            })
            .collect();
        v.sort_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()));
        let (low, other) = (v[0], v[1]);
        let id = w.people[low].player.id;
        offer(&mut w, id).unwrap();
        assert!(w.people[low].cal.offers.contains(&j));
        let b = stage_board(&w).unwrap();
        assert_eq!(b.offers.len(), 1);
        assert_eq!(b.offers[0].person, low);
        let season = w.dates.season;
        rec::signing_stage(&mut w, SignStage::Final, season);
        // A scholarship signee (walk-ons stay with your staff).
        let signed = |p: &Person| p.cal.signed.filter(|s| !s.walk_on).map(|s| s.program);
        assert_eq!(signed(&w.people[low]), Some(j), "{}", w.people[low].name);
        assert_ne!(signed(&w.people[other]), Some(j), "never offered, never signed with you");
    }

    /// A recruit under the NCAA's line to sign carries your staff's word,
    /// naming what he needs (hands-on lane J17); an academic redshirt, a
    /// qualifier carry none, a man a school's own admissions refuse has its
    /// word, and it goes the day his grades clear the line.
    #[test]
    fn a_recruit_who_cant_sign_says_what_he_needs() {
        let (mut w, j) = world(true);
        let class = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).min().unwrap();
        let i = recruit(&w, class, 0);
        let set = |w: &mut World, gpa: f64, test: Option<u32>, class_of: i32, stars: u8| {
            let p = &mut w.people[i];
            p.bg.gpa = gpa;
            p.cal.test_score = test;
            p.class_of = class_of;
            p.stars = stars;
            p.camp_stars = stars;
        };
        set(&mut w, 1.95, None, class, 2);
        let why = short_of_line(&w, j, i).expect("under 2.00 he can't sign");
        assert!(why.contains("1.95") && why.contains("2.00") && why.contains("0.05 more"), "{why}");
        assert!(why.contains("can't sign with you") && !why.contains("close"), "{why}");
        // A three-star or better a little under it may still get there.
        set(&mut w, 1.90, None, class, 3);
        assert!(short_of_line(&w, j, i).unwrap().contains("He's close"));
        // Far under it, no.
        set(&mut w, 1.60, None, class, 4);
        assert!(!short_of_line(&w, j, i).unwrap().contains("close"));
        // His grades clear the line: an academic redshirt signs, and so
        // does a qualifier.
        set(&mut w, 2.10, None, class, 3);
        assert_eq!(short_of_line(&w, j, i), None);
        set(&mut w, 2.60, None, class, 3);
        assert_eq!(short_of_line(&w, j, i), None);
        // Through the class of 2020 the test had to meet the sliding scale
        // at his GPA: 980 + 464 x (2.3 - 2.1) is 1,073, so 1,080.
        set(&mut w, 2.10, Some(900), 2019, 3);
        let why = short_of_line(&w, j, i).expect("short of the scale");
        assert!(why.contains("900 SAT") && why.contains("1080") && why.contains("2.30"), "{why}");
        set(&mut w, 2.10, Some(1100), 2019, 3);
        assert_eq!(short_of_line(&w, j, i), None);
        // Division III has no initial-eligibility line, but its schools
        // have admissions of their own.
        set(&mut w, 1.50, None, class, 3);
        let d3 = w.programs.iter().position(|p| p.division == Division::D3 && p.admissions_bar == 2.5).unwrap();
        let why = short_of_line(&w, d3, i).expect("no school takes him");
        assert!(why.contains("asks 2.50") && why.contains("0.50 more") && !why.contains("NCAA"), "{why}");
        assert!(short_of_line(&w, j, i).is_some());
        set(&mut w, 2.40, None, class, 3);
        assert_eq!(short_of_line(&w, d3, i), None, "an exception can still reach him");
    }

    /// `n` recruits of the class at one position, each holding only an offer
    /// from you and easy to please, so each would say yes to it; the plan's
    /// places there. Nobody else is on your board.
    fn eager(w: &mut World, j: usize, past: usize) -> (Position, usize, Vec<u32>) {
        w.front_office.fill_board = false;
        w.front_office.college.board.clear();
        let class = rec::next_class(w);
        let left = crate::world::counts::places_left(w, j);
        let pos = Position::ALL
            .into_iter()
            .filter(|p| !p.is_specialist() && left.at[p.index()] > 0)
            .min_by_key(|p| left.at[p.index()])
            .unwrap();
        let room = left.at[pos.index()];
        assert!(left.open >= room + past, "the class has places past the plan at {pos:?}: {left:?}");
        let men: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool && p.class_of == class && p.cal.commit.is_none() && p.cal.signed.is_none()
            })
            .take(room + past)
            .collect();
        assert_eq!(men.len(), room + past);
        for &i in &men {
            let p = &mut w.people[i];
            p.player.position = pos;
            p.cal.offers.clear();
            p.cal.early_offers.clear();
            p.cal.commit_timing = Some(crate::world::CommitTiming::Summer(0));
            p.family.decider = crate::world::background::Decider::Himself;
            let t = &mut p.player.personality.traits;
            (t.ego, t.ambition, t.loyalty) = (1, 1, 20);
            p.player.personality.love_of_game = 20.0;
        }
        (pos, room, men.iter().map(|&i| w.people[i].player.id).collect())
    }

    fn here(w: &World, j: usize, id: u32) -> bool {
        w.people.iter().any(|p| p.player.id == id && p.cal.commit.is_some_and(|c| c.0 == j))
    }

    /// The plan at a position is guidance (Cain 2026-12-23): your staff
    /// takes two men past it on its own, the next waits for your word, and
    /// Force Sign takes him at once while the class has places.
    #[test]
    fn the_plan_at_a_position_waits_for_your_word_and_force_sign_takes_him() {
        let (mut w, j) = world(true);
        let (pos, room, ids) = eager(&mut w, j, rec::OVER_PLAN + 1);
        for &id in &ids {
            offer(&mut w, id).unwrap();
        }
        let yes: Vec<bool> = ids.iter().map(|&id| here(&w, j, id)).collect();
        assert_eq!(yes, [vec![true; room + rec::OVER_PLAN], vec![false]].concat(), "the plan and two past it");
        let last = *ids.last().unwrap();
        assert!(race_ready(&w, j, last), "he would say yes");
        assert_eq!(class_room(&w, j).get(&last), Some(&false), "not without your word");
        assert_eq!(no_place_for(&w, j, last), Some(NoPlace::Position), "the class has places");
        board_bar(&mut w, j);
        assert!(!here(&w, j, last), "the morning leaves him to you");
        let r = force_read(&w, last).unwrap();
        assert_eq!((r.over, r.opened, r.at), (0, 0, r.plan + rec::OVER_PLAN + 1), "{r:?}");
        let text = take_yes(&mut w, last).unwrap();
        assert!(here(&w, j, last) && text.contains("past your staff's plan"), "{text}");
        assert_eq!(super::super::class_places::forced(&w, rec::next_class(&w)), vec![(last, false)]);
        assert_eq!(crate::world::counts::places_left(&w, j).past[pos.index()], rec::OVER_PLAN + 1);
        assert_eq!(take_yes(&mut w, last).unwrap_err(), "He's committed to you already.");
    }

    /// Every man waiting on your board is read on the same morning, so the
    /// schools after them are read once for all of them, not again for each
    /// man: until 2026-12-24 a full board took most of a career's day.
    #[test]
    fn a_morning_reads_every_school_once_for_the_whole_board() {
        let (mut w, j) = world(true);
        let (_, room, ids) = eager(&mut w, j, rec::OVER_PLAN + 5);
        // The desk is this program's, as the career's first day sets it.
        w.front_office.college.program = Some(j);
        for &id in &ids {
            offer(&mut w, id).unwrap();
        }
        let waiting = &ids[room + rec::OVER_PLAN..];
        assert!(waiting.len() == 5 && waiting.iter().all(|&id| race_ready(&w, j, id) && !here(&w, j, id)));
        let reads = |w: &World| w.paid_memo.opened.load(std::sync::atomic::Ordering::Relaxed);
        let before = reads(&w);
        board_bar(&mut w, j);
        assert_eq!(reads(&w) - before, 1, "the morning's yeses");
        assert!(waiting.iter().all(|&id| !here(&w, j, id)), "they wait for your word");
        let before = reads(&w);
        let today = w.today;
        super::super::places::close_day(&mut w, today);
        assert_eq!(reads(&w) - before, 1, "the day's close on every race");
        assert_eq!(w.front_office.college.places.iter().filter(|p| waiting.contains(&p.id)).count(), 5);
    }

    /// Your staff goes past its plan only for a man above everyone still
    /// open at a position with places left, so a class doesn't fill with
    /// one position.
    #[test]
    fn your_staff_goes_past_the_plan_only_for_the_better_man() {
        let (mut w, j) = world(true);
        let (pos, room, ids) = eager(&mut w, j, 1);
        let left = crate::world::counts::places_left(&w, j);
        let other = Position::ALL
            .into_iter()
            .find(|p| *p != pos && !p.is_specialist() && left.at[p.index()] > 0)
            .expect("another position with places left");
        let class = rec::next_class(&w);
        // A recruit still open at that position, best on your board.
        let star = (0..w.people.len())
            .find(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool
                    && p.class_of == class
                    && p.cal.commit.is_none()
                    && p.cal.signed.is_none()
                    && !ids.contains(&p.player.id)
            })
            .unwrap();
        w.people[star].player.position = other;
        let id = w.people[star].player.id;
        offer(&mut w, id).unwrap();
        w.people[star].cal.commit = None;
        for &id in &ids {
            offer(&mut w, id).unwrap();
        }
        let last = ids[room];
        assert!(!here(&w, j, last), "the man above him is still open");
        assert_eq!(class_room(&w, j).get(&last), Some(&false));
        // Nobody above him is open any more: your staff takes him.
        w.people[star].cal.commit = Some((j, w.today, false));
        board_bar(&mut w, j);
        assert!(here(&w, j, last));
    }

    /// Force Sign past a full class (Cain 2026-12-23): your staff takes
    /// nobody, you take him at once, he opens a place of his own, and
    /// nobody in the class, he included, is without one for it.
    #[test]
    fn force_sign_opens_a_place_in_a_full_class() {
        let (mut w, j) = world(true);
        let (_, _, ids) = eager(&mut w, j, 1);
        let last = *ids.last().unwrap();
        // The class filled by commitments at other spots.
        let class = rec::next_class(&w);
        let open = crate::world::counts::places_left(&w, j).open;
        let today = w.today;
        let fill: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool
                    && p.class_of == class
                    && p.cal.commit.is_none()
                    && p.cal.signed.is_none()
                    && !ids.contains(&p.player.id)
            })
            .take(open)
            .collect();
        for i in fill {
            w.people[i].cal.commit = Some((j, today, false));
        }
        assert_eq!(crate::world::counts::places_left(&w, j).open, 0);
        let text = offer(&mut w, last).unwrap();
        assert!(!here(&w, j, last) && race_ready(&w, j, last) && text.contains("Force Sign"), "{text}");
        board_bar(&mut w, j);
        assert!(!here(&w, j, last), "your staff never goes past the class");
        let r = force_read(&w, last).unwrap();
        assert_eq!((r.over, r.opened), (1, 1), "{r:?}");
        // Who isn't ready is never forced.
        let cold = w.people.iter().find(|p| p.stage == Stage::HighSchool && p.class_of == class + 1).unwrap().player.id;
        assert!(take_yes(&mut w, cold).is_err());
        take_yes(&mut w, last).unwrap();
        assert!(here(&w, j, last));
        super::super::class_places::close_day(&mut w, today);
        assert_eq!(super::super::class_places::forced(&w, class), vec![(last, true)]);
        assert!(super::super::class_places::over(&w).is_empty(), "nobody is without a place for him");
    }

    /// "Past the class" with places left (Cain 2026-12-21: "how can i be
    /// getting Past the class notifications while simultanouisly having 13
    /// places left?"): an offer holds no place. With more offers out than
    /// places and no commitment yet, every one of them has a place for his
    /// yes, as at every AI school; only commitments fill the class.
    #[test]
    fn offers_out_hold_no_places() {
        let (mut w, j) = world(true);
        w.front_office.fill_board = false;
        let class = rec::next_class(&w);
        let left = crate::world::counts::places_left(&w, j);
        let pos = Position::ALL.into_iter().filter(|p| !p.is_specialist()).max_by_key(|p| left.at[p.index()]).unwrap();
        assert!(left.at[pos.index()] >= 1 && left.open >= 1, "a place to fill at {pos:?}: {left:?}");
        let many = left.open.max(left.at[pos.index()]) + 3;
        let men: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                p.stage == Stage::HighSchool && p.class_of == class && p.cal.commit.is_none() && p.cal.signed.is_none()
            })
            .take(many)
            .collect();
        assert_eq!(men.len(), many);
        let today = w.today;
        for &i in &men {
            w.people[i].player.position = pos;
            let id = w.people[i].player.id;
            w.front_office.college.board.push(Target {
                id,
                added: today,
                by: Source::Inherited,
                offered: Some(today),
                pulled: None,
                priority: false,
                nil: None,
                nil_coll: None,
                years: 0,
                why: None,
                seen: Standing::Open,
            });
        }
        let fits = class_room(&w, j);
        for &i in &men {
            let id = w.people[i].player.id;
            assert_eq!(fits.get(&id), Some(&true), "an offer above him holds no place");
            assert_eq!(no_place_for(&w, j, id), None);
        }
        // The words a full class and a full position give.
        let full = crate::world::counts::PlacesLeft { open: 0, ..left };
        assert_eq!(no_place(&full, pos), Some(NoPlace::Class));
        let mut at = left.at;
        at[pos.index()] = 0;
        let spot = crate::world::counts::PlacesLeft { at, ..left };
        assert_eq!(no_place(&spot, pos), Some(NoPlace::Position));
        assert!(NoPlace::Position.words(pos).contains(pos.name()));
    }

    #[test]
    fn a_cut_player_leaves_the_roster_and_his_aid_follows_the_era() {
        // Minor bug 59: a college head coach can cut his own players. A
        // walk-on is simply off the team; a scholarship player's aid
        // follows the era's rule; both enter the next transfer window.
        let (mut w, j) = world(true);
        let season = w.dates.season;
        let kids: Vec<usize> =
            (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
        for (k, &i) in kids.iter().enumerate() {
            let p = &mut w.people[i];
            p.stage = Stage::College;
            p.college = Some(j);
            p.path = vec![j];
            p.walk_on = k == 0;
        }
        w.rebuild_rosters();
        let (walk, schol) = (kids[0], kids[1]);
        assert!(w.programs[j].roster.contains(&walk));
        let id = w.people[walk].player.id;
        assert!(cut_words(&w, id).unwrap().contains("walk-on"));
        cut(&mut w, id).unwrap();
        assert!(w.people[walk].cut_here().is_some());
        assert!(!w.programs[j].roster.contains(&walk));
        w.rebuild_rosters();
        assert!(!w.programs[j].roster.contains(&walk), "a rebuild keeps him off");
        assert!(cut(&mut w, id).is_err(), "a cut happens once");
        // A scholarship player: guaranteed at a power program from 2015-16.
        let sid = w.people[schol].player.id;
        let kept = ncaa::aid_kept(&w.programs[j], season);
        let words = cut_words(&w, sid).unwrap();
        assert_eq!(words.contains("guaranteed"), kept, "{words}");
        cut(&mut w, sid).unwrap();
        assert_eq!(w.people[schol].cal.cut.unwrap().aid_kept, kept);
        // Off the roster, and leaving at the next window: his place goes to
        // next year's class under either limit.
        assert!(!rec::takes_a_place(&w.people[schol], true, season));
        assert!(!rec::takes_a_place(&w.people[schol], false, season));
        // The next window takes him.
        let close = w.today.add(14);
        rec::portal_open(&mut w, crate::world::clock::PortalWindow::Winter, close);
        let entry = w.people[walk].cal.portal.expect("a cut walk-on enters the next window");
        assert_eq!(entry.why, "cut");
        // At another school the cut no longer holds.
        let other = (0..w.programs.len()).find(|&q| q != j).unwrap();
        w.people[schol].college = Some(other);
        assert!(w.people[schol].cut_here().is_none());
    }

    #[test]
    fn scholarships_are_guaranteed_at_power_programs_from_2015_and_in_division_one_from_2024() {
        let (w, _) = world(false);
        let fbs = |power: bool| {
            w.programs
                .iter()
                .find(|p| p.division == Division::FBS && p.power_conference(2015) == power && !ncaa::service_academy(p))
                .unwrap()
        };
        assert!(!ncaa::aid_kept(fbs(true), 2014) && ncaa::aid_kept(fbs(true), 2015));
        assert!(!ncaa::aid_kept(fbs(false), 2023) && ncaa::aid_kept(fbs(false), 2024));
        assert_eq!(ncaa::aid_rule(fbs(true), 2024), Some("the power conferences' 2015 rule"));
        let d2 = w.programs.iter().find(|p| p.division == Division::D2).unwrap();
        assert!(!ncaa::aid_kept(d2, 2026));
    }
}
