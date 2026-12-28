//! Leverage and respect (lane LV1, `docs/design/leverage.md`): what each
//! side holds in a talk, read from the world, so a person carries himself
//! from where he really stands (Cain 2026-12-09: "people don't understand
//! the position or the leverage they hold"). Before this a holdover
//! defensive coordinator whose defense gave up 38 points a game had his
//! record on the card as "what you can point to", was told to fight with
//! reasons, argued with the new head coach as if he held the cards, and a
//! fair question on his numbers read as a doubt that didn't land.
//!
//! One read for every talk, in parts: what rides on it, who decides, his
//! case against the bar, his way out, yours, what a break costs, the
//! clock, others with a say and his own needs. The relationship sets the
//! respect, not the hand. Each kind of person fills its own factors in
//! `read`; the shared parts (his stance on the card, a fair challenge, his
//! asks, what he gives up, his wants, the line bank's facts, respect) work
//! for any kind with a read. Filled so far: a coach on your staff when
//! you're the head coach (lane LV1), your players (lane LV2, `player`), a
//! reporter on your beat (lane LV8, `press`), your boss (lane LV5,
//! `boss`), a booster or a booster club's president talking with you as
//! his team's head coach (lane LV7, `booster`), recruits, transfers and
//! their families, and the families of your players (lanes LV3 and LV4,
//! `recruit`, which folded in the recruit's old offers line), and everyone
//! else (lane LV9, `everyone`): your graduate assistants, analysts and
//! quality-control coaches, your support staff, a coach on the same staff
//! when you're an assistant, a candidate in an interview, coaches at other
//! programs, high school coaches, a recruit's circle, other clubs' scouts,
//! draft prospects, officials, compliance and another school's people
//! hiring you.
//!
//! The words are his own, in the second person, with only numbers he'd
//! know (no hidden value, no dollar figure). Every size is Claude's
//! (proposed, not confirmed).
//!
//! A negotiation call is read from the deal itself (lane LV6,
//! `negotiate::leverage`): the agent across the desk, or a pro who handles
//! his own deal, and another club's GM, from the desk's own deal math, each
//! with a frame of its own (`Frame::Deal`, `Frame::Trade`).

use super::super::Them;
use super::super::ear::{Hit, How, Item};
use super::super::makeup::{self, Makeup};
use super::super::wants::{Kind, Want, WantKind};
use super::stakes::{self, Holdover};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::bonds::{self, Step};
use crate::world::folk::cast::Role as CastRole;
use crate::world::folk::claims::rooms::{self, Form};
use crate::world::folk::persona::{coaching, review};
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::{Team, facts};

pub mod boss;
mod player;
pub mod press;
pub mod recruit;

/// How strong a hand is: his case alone (`Leverage::case`) or everything
/// together (`Leverage::hand`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    Weak,
    Even,
    Strong,
}

impl Hand {
    pub fn of(sum: f32, bar: f32) -> Hand {
        if sum <= -bar {
            Hand::Weak
        } else if sum >= bar {
            Hand::Strong
        } else {
            Hand::Even
        }
    }

    /// The line bank's word.
    pub fn key(self) -> &'static str {
        match self {
            Hand::Weak => "weak",
            Hand::Even => "even",
            Hand::Strong => "strong",
        }
    }
}

/// The parts of the read (the spec's "The shared read").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// His case against the bar.
    Case,
    /// What he can do if this goes badly.
    WayOut,
    /// What you can do without him, as far as he can see it.
    YourWayOut,
    /// Your record as he reads it, when he judges your work (your boss,
    /// lane LV5): plus counts against you. Never his own case, so a
    /// challenge to him is never fair on it (`judge`).
    YourCase,
    /// What a break costs either side.
    Cost,
    /// Deals ending, windows, the time of year.
    Clock,
    /// Others with a say.
    Say,
    /// His own needs.
    Needs,
}

/// One thing that counts for or against him.
#[derive(Clone, Debug, PartialEq)]
pub struct Factor {
    pub part: Part,
    /// Plus helps him, minus hurts him.
    pub by: f32,
    /// In the second person, as he knows it.
    pub words: String,
}

/// Who decides what rides on the talk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decides {
    /// The coach talking with him.
    You,
    /// He does.
    Him,
    /// Both sides: a deal.
    Both,
    /// Someone above the coach.
    Above,
    /// The rules decide it, not either of them: an official's call, a
    /// compliance ruling, a medical hold (lane LV9).
    Rules,
    /// Others decide it, in these words (lane LV9): a recruit and his
    /// family with a coach's word counting, a club's draft room.
    Others(&'static str),
}

/// What kind of stake it is to him, which sets the words of his stance
/// (lane LV9): LV1's job talk, or one of everyone else's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    /// His job or his standing, yours (or your boss's) to decide: a coach,
    /// a junior or a support head on your staff. Your players, the press
    /// and your boss (your job, his to decide) keep this card's words too;
    /// their stances are their own (`player::stance`, `press::stance`,
    /// `boss::stance`).
    Job,
    /// Something he's after that you decide, or that takes you both: a job
    /// on your staff, a place on your club's board, your word on a kid.
    After,
    /// Something he holds that you want: his players, a kid he'd steer, a
    /// job he can offer you, his read in his club's room.
    Holds,
    /// Neither holds anything over the other: a coach at another program,
    /// one of you the bigger name.
    Peer,
    /// The rules decide it: he applies them and doesn't bend them.
    Rules,
    /// A contract across the desk on a negotiation call: his client's deal
    /// with your club, or his own when he handles it himself (lane LV6). He
    /// carries himself by the market's numbers.
    Deal,
    /// A trade between his club and yours, or the talk about one (lane
    /// LV6). He carries himself by both clubs' needs.
    Trade,
}

/// What one person holds in a talk.
#[derive(Clone, Debug, PartialEq)]
pub struct Leverage {
    pub him: Them,
    /// What rides on it, in his words ("your job").
    pub stake: String,
    pub decides: Decides,
    /// What rides on it is in play now: a holdover you haven't decided on,
    /// a man you called in about his job.
    pub on_the_line: bool,
    /// His case against the bar alone: whether a challenge on his work is
    /// fair.
    pub case: Hand,
    /// Everything together.
    pub hand: Hand,
    pub factors: Vec<Factor>,
    /// What kind of stake it is, which sets the words of his stance.
    pub frame: Frame,
}

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed (the spec's "Sizes").

/// A case at this sum or past it either way is strong or weak.
pub const CASE_BAR: f32 = 1.0;
/// A hand at this sum or past it either way is strong or weak.
pub const HAND_BAR: f32 = 1.5;
/// A unit's points this far off the level's usual (a share) count 1, and
/// past `FAR` 1.5.
pub const OFF: f64 = 0.15;
pub const FAR: f64 = 0.30;
pub const UNIT_BY: f32 = 1.0;
pub const UNIT_FAR_BY: f32 = 1.5;
/// A position coach's teaching record.
pub const TEACH_BY: f32 = 0.75;
/// The team's record since he came: a winning share at or over the top,
/// or at or under the bottom.
pub const RECORD_TOP: f32 = 0.6;
pub const RECORD_BOTTOM: f32 = 0.4;
pub const RECORD_BY: f32 = 0.5;
/// His unit this much better or worse than the season before.
pub const TREND: f64 = 0.15;
pub const TREND_BY: f32 = 0.5;
/// Signings through him over the last classes that count, and what they
/// count.
pub const SIGNED_MANY: usize = 3;
pub const SIGNED_BY: f32 = 0.25;
/// His place on his rung's market (0 the hottest): wanted under the first,
/// cold at or over the second.
pub const WANTED: f64 = 0.25;
pub const COLD: f64 = 0.6;
pub const MARKET_BY: f32 = 1.0;
/// A school courting him now.
pub const COURTED_BY: f32 = 1.0;
/// Open jobs like his right now.
pub const OPEN_MANY: usize = 2;
pub const OPEN_BY: f32 = 0.25;
/// A man on your staff who could step up; good coaches out of work.
pub const STEP_UP_BY: f32 = 0.5;
pub const FREE_MANY: usize = 3;
pub const FREE_BY: f32 = 0.5;
/// His deal: seasons left and the share owed that make letting him go
/// cost, and what a deal ending after this season costs him.
pub const LEFT_MANY: i32 = 2;
pub const OWED_MUCH: f64 = 0.45;
pub const DEAL_BY: f32 = 0.5;
/// Players at "In his corner" or closer.
pub const CLOSE_MANY: usize = 3;
pub const CLOSE_BY: f32 = 0.5;
pub const CLOSE_FEW_BY: f32 = 0.25;
/// Unsigned commits who came through him.
pub const COMMITS_MANY: usize = 2;
pub const COMMITS_BY: f32 = 0.5;
pub const COMMIT_BY: f32 = 0.25;
/// A donor this warm to him.
pub const DONOR_WARM: f32 = 0.75;
pub const DONOR_BY: f32 = 0.25;
/// Your own seat this hot (`hot_seat::feel`).
pub const SEAT_HOT: f64 = 0.5;
pub const SEAT_BY: f32 = 0.5;
/// His age, his roots and his pay against his market.
pub const OLD: u32 = 60;
pub const NEEDS_BY: f32 = 0.25;
pub const PAY_OVER: f64 = 1.1;
pub const PAY_UNDER: f64 = 0.9;
/// To keep a job on the line he takes less pay down to the higher of his
/// market and this share of his pay: a weak hand, an even one.
pub const FLOOR_WEAK: f64 = 0.75;
pub const FLOOR_EVEN: f64 = 0.9;
/// While his job is on the line, his career, money and scheme weigh this
/// much as they would: a weak hand, an even one.
pub const WANTS_WEAK: f32 = 0.3;
pub const WANTS_EVEN: f32 = 0.6;
/// Respect is worn to the minimum at this trust or under.
pub const NASTY_TRUST: f32 = 0.2;
/// The most reasons each way the card names.
pub const REASONS: usize = 3;

// ---------------------------------------------------------------------------
// The read.

/// What he holds in a talk, or None for a kind not filled yet (the spec's
/// lanes LV2-LV9). `s` is the talk's scene when there is one.
pub fn read(w: &World, s: Option<&Scene>, him: Them) -> Option<Leverage> {
    // A negotiation call: the deal, for the agent and the GM (lane LV6).
    if let Some(l) = s.and_then(|s| super::super::negotiate::leverage::read(w, s, him)) {
        return Some(l);
    }
    match (him, makeup::kind(w, him)) {
        // A junior post, or a coach on the same staff when you're an
        // assistant, is everyone else's (lane LV9).
        (Them::Coach(c), Kind::Staff) => staff(w, s, c).or_else(|| super::everyone::read(w, s, him, Kind::Staff)),
        (Them::Cast(..), Kind::Boss) => boss::read(w, him),
        (Them::Player(id), Kind::Player) => player::read(w, s, id),
        (Them::Player(id), Kind::Recruit | Kind::Transfer) => recruit::read(w, id),
        (Them::Kin(id, slot), Kind::Family) => recruit::family(w, s, id, slot),
        (Them::Cast(r, term), Kind::Outside) if r.role == CastRole::Reporter => press::read(w, s, r, term),
        (Them::Cast(r, term), Kind::Booster) => super::booster::read(w, s, r, term),
        // Lane LV9: everyone else. A reporter is the press's (LV8).
        (Them::Cast(r, _), k @ (Kind::Staff | Kind::Circle | Kind::OtherScout | Kind::Outside))
            if r.role != CastRole::Reporter =>
        {
            super::everyone::read(w, s, him, k)
        }
        (
            Them::Coach(_) | Them::Drawn(..) | Them::ProScout(_),
            k
            @ (Kind::OtherCoach | Kind::HsCoach | Kind::Circle | Kind::OtherScout | Kind::Official | Kind::Compliance),
        )
        | (Them::Player(_), k @ Kind::Prospect) => super::everyone::read(w, s, him, k),
        _ => None,
    }
}

/// A player of yours whose place on the team is in play now, read without
/// a talk (told he isn't in the plans, in the portal, a pro on the bubble):
/// the cheap gate before his wants read his hand (lane LV2).
pub fn place_on_the_line(w: &World, him: Them) -> bool {
    matches!(him, Them::Player(id) if player::place_on_the_line(w, id))
}

/// How much money weighs to a recruit, a transfer or a family while what
/// rides on the talk is in play now (lanes LV3 and LV4): a kid you haven't
/// offered doesn't haggle over money, the less the weaker his hand
/// (`Leverage::wants_share`). 1 for everyone else.
pub fn money_share(w: &World, him: Them) -> f32 {
    read(w, None, him)
        .filter(|l| l.on_the_line && (recruit::is(l) || recruit::is_family(l)))
        .map_or(1.0, |l| l.wants_share())
}

/// A coach on your staff, when you're the head coach and so decide his
/// job: a junior post or another assistant's talk has no read.
fn staff(w: &World, s: Option<&Scene>, c: usize) -> Option<Leverage> {
    if stakes::your_role(w) != "head coach" || makeup::your_coach(w) == Some(c) {
        return None;
    }
    let co = w.coaches.get(c)?;
    let job = co.job?;
    let team = Team::from_employer(job.employer);
    if Team::seat(w) != Some(team) {
        return None;
    }
    let hold = stakes::holdover(w, c);
    let firing = s.is_some_and(|s| s.kind == SceneKind::Firing && s.a == c as u64);
    let on_the_line = hold == Some(Holdover::OnTheLine) || firing;
    let stake = if hold.is_some() || firing {
        "your job".to_string()
    } else {
        "your standing on his staff: your pay, your title, your say".to_string()
    };
    let mut f: Vec<Factor> = Vec::new();
    case(w, c, team, job.role, &mut f);
    let case_hand = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    way_out(w, c, job.role, team, &mut f);
    your_way_out(w, c, job.role, team, &mut f);
    cost(w, c, team, &mut f);
    say(w, case_hand, &mut f);
    needs(w, c, team, &mut f);
    let hand = Hand::of(sum(&f, None), HAND_BAR);
    Some(Leverage {
        him: Them::Coach(c),
        stake,
        decides: Decides::You,
        on_the_line,
        case: case_hand,
        hand,
        factors: f,
        frame: Frame::Job,
    })
}

pub(crate) fn sum(f: &[Factor], part: Option<Part>) -> f32 {
    f.iter().filter(|x| part.is_none_or(|p| x.part == p)).map(|x| x.by).sum()
}

pub(crate) fn push(f: &mut Vec<Factor>, part: Part, by: f32, words: impl Into<String>) {
    f.push(Factor { part, by, words: words.into() });
}

/// His case: his unit against the level's usual and its place in the
/// conference, the team's record since he came, the trend from the season
/// before, a position coach's teaching, the players who signed through him.
fn case(w: &World, c: usize, team: Team, role: Role, f: &mut Vec<Factor>) {
    let Some(u) = rooms::unit(w, c) else { return };
    // How long he has held the job: a man hired after the last season owns
    // none of its results.
    let title = facts::coach_role(w, c);
    push(
        f,
        Part::Case,
        0.0,
        match u.years {
            0 => format!(
                "you're the {title} here, hired after the last season, so you haven't coached a game here yet and its results aren't yours"
            ),
            1 => format!("you've been the {title} here one season"),
            n => format!("you've been the {title} here {n} seasons"),
        },
    );
    let scored = role == Role::OffensiveCoordinator;
    if let Some((x, n)) = u.points {
        let usual = rooms::usual_points(team);
        // Above zero is good, whichever side he coaches.
        let off = if scored { (x - usual) / usual } else { (usual - x) / usual };
        let by = if off.abs() >= FAR {
            UNIT_FAR_BY * off.same_signum() as f32
        } else if off.abs() >= OFF {
            UNIT_BY * off.same_signum() as f32
        } else {
            0.0
        };
        let side = if scored { "your offense scored" } else { "your defense gave up" };
        let mut words = format!("{side} {} a game over {n} games", x.round() as i64);
        if let Some((y, _)) = review::season_of(w, team)
            && let Some((rank, of, label)) = review::points_rank(w, team, y, scored)
        {
            words += &format!(", {} of {of} {label}", review::ordinal(rank));
        }
        let unit = if scored { "an offense" } else { "a defense" };
        let usual_n = usual.round() as i64;
        words += &match by {
            b if b <= -UNIT_FAR_BY => format!(": far worse than {unit} at this level usually does (about {usual_n})"),
            b if b < 0.0 => format!(": well worse than {unit} at this level usually does (about {usual_n})"),
            b if b >= UNIT_FAR_BY => format!(": far better than {unit} at this level usually does (about {usual_n})"),
            b if b > 0.0 => format!(": well better than {unit} at this level usually does (about {usual_n})"),
            _ => format!(": about what {unit} at this level usually does"),
        };
        push(f, Part::Case, by, words);
        if let Some(t) = trend(w, c, team, scored) {
            push(f, Part::Case, t.0, t.1);
        }
    } else if let Role::PositionCoach(_) = role {
        match u.form {
            Some(Form::Good) => push(f, Part::Case, TEACH_BY, "your players have grown more than most under you"),
            Some(Form::Poor) => push(f, Part::Case, -TEACH_BY, "your room hasn't grown the way it should under you"),
            _ => {}
        }
    }
    if u.wins + u.losses > 0 {
        let share = u.wins as f32 / (u.wins + u.losses) as f32;
        let by = if share >= RECORD_TOP {
            RECORD_BY
        } else if share <= RECORD_BOTTOM {
            -RECORD_BY
        } else {
            0.0
        };
        push(f, Part::Case, by, format!("the team is {}-{} since you took the job", u.wins, u.losses));
    }
    if matches!(team, Team::College(_)) {
        let n = coaching::signed_through(w, c).len();
        if n >= SIGNED_MANY {
            push(
                f,
                Part::Case,
                SIGNED_BY,
                format!("{n} of the players signed here in the last classes came through you"),
            );
        }
    }
}

/// His unit's points a game against the season before, when he coached
/// both: (what it counts, the words).
fn trend(w: &World, c: usize, team: Team, scored: bool) -> Option<(f32, String)> {
    let job = w.coaches.get(c)?.job?;
    let (level, id) = review::level_of(team)?;
    let (y, now) = review::season_of(w, team)?;
    if job.first_season() > y - 1 {
        return None;
    }
    let before = w.tally_squad(level, y - 1, id).filter(|s| s.games >= review::MIN_GAMES)?;
    let per = |s: &crate::world::tally::squads::Season| {
        f64::from(if scored { s.points_for } else { s.points_against }) / f64::from(s.games.max(1))
    };
    let (a, b) = (per(&now), per(&before));
    let better = if scored { (a - b) / b.max(1.0) } else { (b - a) / b.max(1.0) };
    let was = b.round() as i64;
    if better >= TREND {
        Some((TREND_BY, format!("that's better than the season before ({was} a game)")))
    } else if better <= -TREND {
        Some((-TREND_BY, format!("that's worse than the season before ({was} a game)")))
    } else {
        None
    }
}

/// His market as a word for the line bank: wanted, some or cold. None for
/// a man with no rung (a high school or another league's job).
pub fn market(w: &World, c: usize) -> Option<&'static str> {
    if courted(w, c).is_some() {
        return Some("wanted");
    }
    let place = crate::world::staff::pay::heat_place(w, c)?;
    Some(if place < WANTED {
        "wanted"
    } else if place >= COLD {
        "cold"
    } else {
        "some"
    })
}

/// A school courting him now (your staff on Ground): its name and the job.
pub(super) fn courted(w: &World, c: usize) -> Option<String> {
    let x = w.ground.staff.courted.iter().find(|x| x.man as usize == c)?;
    Some(format!(
        "{} is talking to you about its {} job",
        crate::world::front_office::market::employer_name(w, x.employer),
        x.role.name()
    ))
}

/// His way out: his name on his rung's market, a school courting him now,
/// open jobs like his.
fn way_out(w: &World, c: usize, role: Role, team: Team, f: &mut Vec<Factor>) {
    if let Some(x) = courted(w, c) {
        push(f, Part::WayOut, COURTED_BY, x);
    }
    match crate::world::staff::pay::heat_place(w, c) {
        Some(p) if p < WANTED => {
            push(f, Part::WayOut, MARKET_BY, "your name is among the hottest at your job: other schools would want you")
        }
        Some(p) if p >= COLD => push(f, Part::WayOut, -MARKET_BY, "few schools would come after you right now"),
        _ => {}
    }
    if openings(w, role, team) >= OPEN_MANY {
        push(f, Part::WayOut, OPEN_BY, "jobs like yours are open at other schools right now");
    }
}

/// Coordinator jobs open at other programs of his division now.
pub(super) fn openings(w: &World, role: Role, team: Team) -> usize {
    let Team::College(mine) = team else { return 0 };
    let div = w.programs[mine].division;
    (0..w.programs.len())
        .filter(|&p| p != mine && w.programs[p].division == div && w.programs[p].plays(w.year))
        .filter(|&p| match role {
            Role::OffensiveCoordinator => w.programs[p].oc.is_none(),
            Role::DefensiveCoordinator => w.programs[p].dc.is_none(),
            _ => false,
        })
        .count()
}

/// Your way out as he can see it: a man on your staff who could run his
/// side, good coaches out of work who have done his job. Each man's
/// standing as your level sees him (coach standing reads the résumé).
fn your_way_out(w: &World, c: usize, role: Role, team: Team, f: &mut Vec<Factor>) {
    let e = team.employer();
    let at = |k: usize| crate::world::staff::standing_at(w, k, e);
    let rep = at(c);
    let me = makeup::your_coach(w);
    if let (Role::OffensiveCoordinator | Role::DefensiveCoordinator, Some(side)) = (role, role.offense()) {
        let up = facts::assistants(w, team)
            .into_iter()
            .filter(|&(k, r)| {
                k != c
                    && Some(k) != me
                    && matches!(r, Role::PositionCoach(g) if g != Group::Specialists && g.offense() == side)
                    && at(k) >= rep
            })
            .max_by(|a, b| at(a.0).same_cmp(&at(b.0)).then(b.0.cmp(&a.0)));
        if let Some((k, _)) = up {
            push(
                f,
                Part::YourWayOut,
                -STEP_UP_BY,
                format!(
                    "{} on his staff could run the {} himself",
                    w.coaches[k].name,
                    if side { "offense" } else { "defense" }
                ),
            );
        }
    }
    if free_coaches(w, role, rep, e) >= FREE_MANY {
        push(f, Part::YourWayOut, -FREE_BY, "good coaches who've done your job are out of work and looking");
    }
}

/// Coaches out of work and free to hire, at this standing or better, who
/// have done this job or a bigger one: each man's standing as the people
/// at `e` see him (coach standing reads the résumé).
pub(super) fn free_coaches(w: &World, role: Role, rep: f64, e: Employer) -> usize {
    let at = |k: usize| crate::world::staff::standing_at(w, k, e);
    let rung = |r: Role| match r {
        Role::HeadCoach => 0,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
        Role::PositionCoach(_) => 2,
    };
    w.coaches
        .iter()
        .enumerate()
        .filter(|&(k, x)| {
            x.job.is_none()
                && !x.retired
                && x.junior_now().is_none()
                && x.show_cause.is_none_or(|y| y < w.year)
                && x.history.last().is_some_and(|s| rung(s.role) <= rung(role))
                && at(k) >= rep
        })
        .count()
}

/// What a break costs: what's left on his deal, the players close to him,
/// the commits who came through him, a donor who thinks the world of him.
fn cost(w: &World, c: usize, team: Team, f: &mut Vec<Factor>) {
    if let Some(d) = crate::world::staff::deals::of(w, c) {
        let left = d.through - w.year;
        if d.through <= w.year {
            push(f, Part::Clock, -DEAL_BY, "your deal ends after this season, so letting you go costs him nothing");
        } else if left >= LEFT_MANY && crate::world::staff::deals::owed_share(w, c) >= OWED_MUCH {
            push(
                f,
                Part::Cost,
                DEAL_BY,
                format!(
                    "you have {left} seasons left on your deal, and letting you go means paying out a good part of it"
                ),
            );
        }
    }
    let close: Vec<usize> = team
        .roster(w)
        .into_iter()
        .filter(|&i| bonds::step_with(w, w.people[i].player.id, Some(c)) >= Step::InHisCorner)
        .collect();
    match close.len() {
        0 => {}
        n if n >= CLOSE_MANY => push(
            f,
            Part::Cost,
            CLOSE_BY,
            format!("{n} of the players would follow you anywhere: losing you would hit them hard"),
        ),
        _ => push(f, Part::Cost, CLOSE_FEW_BY, format!("{} would follow you anywhere", w.people[close[0]].name)),
    }
    if let Team::College(p) = team {
        let class = crate::world::front_office::college::next_class(w);
        let commits: Vec<usize> = w
            .people
            .iter()
            .enumerate()
            .filter(|(_, x)| {
                x.class_of == class
                    && matches!(x.stage, crate::world::Stage::HighSchool | crate::world::Stage::PrepSchool)
                    && x.cal.signed.is_none()
                    && x.cal.commit.is_some_and(|k| k.0 == p)
            })
            .map(|(i, _)| i)
            .filter(|&i| crate::world::scouting::dept::recruiter_for(w, p, i) == Some(c))
            .collect();
        match commits.len() {
            0 => {}
            n if n >= COMMITS_MANY => push(
                f,
                Part::Cost,
                COMMITS_BY,
                format!("{n} of the class's commits came here through you, and they could waver if you go"),
            ),
            _ => push(
                f,
                Part::Cost,
                COMMIT_BY,
                format!("{}, a commit, came here through you", w.people[commits[0]].name),
            ),
        }
        let warm = w.capital.donors.iter().any(|d| {
            d.alive() && d.home == p as u32 && d.bond(c as u32).is_some_and(|b| b.met > 0 && b.warmth >= DONOR_WARM)
        });
        if warm {
            push(f, Part::Cost, DONOR_BY, "a big donor thinks the world of you");
        }
    }
}

/// Others with a say: the head coach's own seat. Hot, he needs results
/// now, which cuts against a poor unit and for a good one.
pub(super) fn say(w: &World, case: Hand, f: &mut Vec<Factor>) {
    let Some(you) = makeup::your_coach(w) else { return };
    if crate::world::staff::hot_seat::feel(w, you) < SEAT_HOT {
        return;
    }
    match case {
        Hand::Weak => push(
            f,
            Part::Say,
            -SEAT_BY,
            "he's under pressure to win now, and your side of the ball is where it went wrong",
        ),
        Hand::Strong => push(
            f,
            Part::Say,
            SEAT_BY,
            "he's under pressure to win now, and your side of the ball is one of the things that works",
        ),
        Hand::Even => {}
    }
}

/// His own needs: his age, his roots, his pay against his market.
fn needs(w: &World, c: usize, team: Team, f: &mut Vec<Factor>) {
    let co = &w.coaches[c];
    let age = co.age_on(w.today);
    if age >= OLD {
        push(f, Part::Needs, -NEEDS_BY, format!("at {age}, another job like this is hard to come by"));
    }
    if let Team::College(p) = team
        && co.home_state == Some(w.programs[p].state)
    {
        push(f, Part::Needs, -NEEDS_BY, "your family's roots are here, and you don't want to move them");
    }
    if let (Some(d), Some(m)) = (crate::world::staff::deals::of(w, c), crate::world::staff::pay::read(w, c)) {
        if d.salary > m * PAY_OVER {
            push(f, Part::Needs, -NEEDS_BY, "you're paid more here than another school would pay you");
        } else if d.salary < m * PAY_UNDER {
            push(f, Part::Needs, NEEDS_BY, "you're paid less here than your name would get elsewhere");
        }
    }
}

// ---------------------------------------------------------------------------
// What the read drives.

impl Leverage {
    /// He judges your work (your boss): your record is on his card as he
    /// reads it, and what rides on the talk is yours.
    pub fn judges(&self) -> bool {
        self.factors.iter().any(|x| x.part == Part::YourCase)
    }

    /// The card's "Your leverage": what rides on it and who decides, his
    /// record as it stands (or yours, as he reads it), the reasons that
    /// count most each way, and how he carries himself.
    pub fn card(&self, m: &Makeup) -> Vec<String> {
        let mut out = self.facts();
        let stance = self.stance(m);
        if !stance.is_empty() {
            out.push(stance);
        }
        out
    }

    /// The card's facts without how he carries himself: what rides on it
    /// and who decides, the records and the reasons each way. A mind's
    /// picture takes these and never the stance (talk understanding,
    /// section 5: nothing on it tells him how to carry himself).
    pub fn facts(&self) -> Vec<String> {
        self.facts_as(true)
    }

    /// The facts for his own mind's picture (talk understanding, section
    /// 5). While the stake is on the line now, or a decision of his is open
    /// (`deciding`: a transfer window he can act in), the whole hand: what rides
    /// on the talk, the records, the reasons each way. Otherwise what is at
    /// stake for him on the team and his record, and not the reasons each
    /// way: a talk with nothing on the line isn't a negotiation, and
    /// briefed like one he turned a greeting toward his place (2026-12-19,
    /// Cain: "way too goal oriented"; replayed, the greeting went to his
    /// place in 4 of 5 talks with the brief and 0 of 12 without it).
    pub fn picture_facts(&self, deciding: bool) -> Vec<String> {
        self.facts_as(self.on_the_line || deciding)
    }

    fn facts_as(&self, about_the_talk: bool) -> Vec<String> {
        let mut out = Vec::new();
        let judges = self.judges();
        let who = match self.decides {
            Decides::You => "he decides it",
            Decides::Him => "you decide it",
            Decides::Both => "it takes both of you",
            Decides::Above if judges => "it's decided above you, and your word counts in it",
            Decides::Above => "it's decided above him",
            Decides::Rules => "the rules decide it, not him",
            Decides::Others(x) => x,
        };
        // A family's stake names who in it decides (lane LV4).
        if recruit::is_family(self) {
            out.push(format!("What rides on this for your family: {}", self.stake));
        } else if !about_the_talk {
            out.push(format!("What's at stake for you on this team: {}, and {who}", self.stake));
        } else {
            let rides = if judges { "What rides on this" } else { "What rides on this for you" };
            out.push(format!("{rides}: {}, and {who}", self.stake));
        }
        let record = |part: Part| -> Vec<&str> {
            self.factors.iter().filter(|x| x.part == part).map(|x| x.words.as_str()).collect()
        };
        let (yours, his) = (record(Part::Case), record(Part::YourCase));
        if !yours.is_empty() {
            // A booster's case is his standing with you, not a record (lane
            // LV7); a recruit, a transfer or a family stands on where he
            // stands (lanes LV3 and LV4). A man on your staff stands on his
            // record here; everyone else on his record wherever it is, or on
            // what he holds.
            let head = super::booster::case_head(self).or(recruit::heading(self)).unwrap_or(match self.frame {
                Frame::Job => "Your record here, as it stands",
                Frame::Holds => "What you hold, as it stands",
                // Across the desk, his client's case or his club's (lane LV6).
                Frame::Deal if matches!(self.him, Them::Agent(_)) => "Your client's case, as it stands",
                Frame::Deal => "Your case, as it stands",
                Frame::Trade => "Where your club stands",
                _ => "Your record, as it stands",
            });
            out.push(format!("{head}: {}", yours.join("; ")));
        }
        if !his.is_empty() {
            out.push(format!("His record here, as you read it: {}", his.join("; ")));
        }
        if !about_the_talk {
            return out;
        }
        let reason = |x: &&Factor| x.part != Part::Case && x.part != Part::YourCase;
        let mut good: Vec<&Factor> = self.factors.iter().filter(reason).filter(|x| x.by > 0.0).collect();
        good.sort_by(|a, b| b.by.same_cmp(&a.by));
        let mut bad: Vec<&Factor> = self.factors.iter().filter(reason).filter(|x| x.by < 0.0).collect();
        bad.sort_by(|a, b| a.by.same_cmp(&b.by));
        let words = |v: &[&Factor]| v.iter().take(REASONS).map(|x| x.words.as_str()).collect::<Vec<_>>().join("; ");
        if !good.is_empty() {
            out.push(format!("What you have going for you: {}", words(&good)));
        }
        if !bad.is_empty() {
            out.push(format!("What works against you: {}", words(&bad)));
        }
        out
    }

    /// How he carries himself, by his hand and whether the stake is on the
    /// line now, coloured by his makeup (never what his hand is).
    pub fn stance(&self, m: &Makeup) -> String {
        // A stake that isn't his job or standing with you has its own
        // stance by what it is to him (lane LV9): a draft prospect is after
        // his spot, not playing for you.
        match self.frame {
            Frame::Job => {}
            // On a negotiation call the agent and the GM carry themselves by
            // the deal (lane LV6), a pro on his own deal too.
            Frame::Deal | Frame::Trade => return super::super::negotiate::leverage::stance(self, m),
            Frame::After => return self.after(m),
            Frame::Holds => return holds(self.hand).to_string(),
            Frame::Peer => return peer(self.hand).to_string(),
            Frame::Rules => return RULES.to_string(),
        }
        // Your boss judges your work and carries himself as the one who
        // does (lane LV5).
        if self.judges() {
            return boss::stance(self, m);
        }
        // A recruit, a transfer or a family carries himself as one (lanes
        // LV3 and LV4); a player as a player: his play and his choices,
        // never a coach's deal (lane LV2).
        if recruit::is(self) || recruit::is_family(self) {
            return recruit::stance(self, m);
        }
        if matches!(self.him, Them::Player(_)) {
            return player::stance(self, m);
        }
        if press::is(self) {
            return press::stance(self, m);
        }
        if let Some(x) = super::booster::stance(self, m) {
            return x;
        }
        let base = match (self.on_the_line, self.hand) {
            (true, Hand::Weak) => {
                "Your hand is weak, and you know it. So you own your numbers first, plainly and specifically, with no excuses and without blaming the players, the last staff or the schedule. Then you show him exactly what you'd change: in your scheme, your staff, how you teach, what the film showed you. You ask what he needs from you, and you'd take less to stay: less pay or a short deal. You never lecture him, test him or tell him what he should do: he's the one deciding"
            }
            (true, Hand::Even) => {
                "It could go either way, and you know it. You own what went wrong, specifically, argue what went right with the facts behind it, and say exactly what you'd change. You ask what he needs from you; you don't demand anything, and you don't lecture him"
            }
            (true, Hand::Strong) => {
                "Your hand is strong, and you know it. You make your case with confidence, on the facts, and you can let him know you'd have options, without a threat you don't mean"
            }
            (false, Hand::Weak) => {
                "You're in no position to push for anything: you keep your head down and do the work"
            }
            (false, Hand::Even) => "",
            (false, Hand::Strong) => "You've earned some room: you can push for what you want, on the facts",
        };
        if !self.on_the_line {
            return base.to_string();
        }
        let charges = "When he raises your job or your work, answer his charges one by one; when he's on something else, you're on it with him";
        let then = if m.temper >= 14.0 {
            "If he makes it final, it stings and he hears it, though you stay a pro about it"
        } else if m.ego >= 14.0 && self.hand == Hand::Strong {
            "You won't beg: you argue on your record, and if he makes it final, you tell him he's making a mistake"
        } else if m.ego >= 14.0 {
            "Owning it costs your pride, but you do it: you won't grovel, and you don't argue a record the numbers don't back"
        } else if m.loyalty >= 13.0 {
            "You argue through your players and recruits, what they need and what you've built with them; if he makes it final, you ask about them before yourself"
        } else {
            "If he makes it final, you keep your dignity and ask what comes next: your deal, your players"
        };
        format!("{base}. {charges}. {then}")
    }

    /// The lowest pay he'd take to keep a job that's on the line: the
    /// higher of his market and a share of his pay by his hand. None when
    /// he'd take no cut (a strong hand, nothing on the line, or a market
    /// that pays him what he makes already).
    pub fn floor(&self, w: &World, pay: f64) -> Option<f64> {
        let Them::Coach(c) = self.him else { return None };
        if !self.on_the_line || self.frame != Frame::Job {
            return None;
        }
        let share = match self.hand {
            Hand::Weak => FLOOR_WEAK,
            Hand::Even => FLOOR_EVEN,
            Hand::Strong => return None,
        };
        let market = crate::world::staff::pay::read(w, c).unwrap_or(0.0);
        let floor = (pay * share).max(market).round();
        (floor < pay).then_some(floor)
    }

    /// How a man after something you decide carries himself (lane LV9): a
    /// job on your staff, a place on your club's board, your word on a kid.
    /// The man who needs it more owns the hard parts first and never
    /// lectures the one deciding; a man who's wanted can say so, without a
    /// bluff he doesn't mean.
    fn after(&self, m: &Makeup) -> String {
        let base = match (self.on_the_line, self.hand) {
            (true, Hand::Weak) => {
                "You need this more than he needs you, and you know it. So you own the hard parts of your record first, plainly and specifically, with no excuses and without blaming anyone. Then you show him exactly what you'd bring and ask what he's looking for. You bend on the terms, and you never lecture him, test him or tell him what he should do: it's his call"
            }
            (true, Hand::Even) => {
                "It could go either way, and you know it. You own what went wrong, make your case on what went right with the facts behind it, show him what you'd bring and ask what he's looking for; you don't demand anything"
            }
            (true, Hand::Strong) => {
                "You're wanted, and you know it. You make your case with confidence, on the facts, you can say what you'd want from it, and you can let him know others want you too, without a bluff you don't mean"
            }
            (false, Hand::Weak) => {
                "You need him more than he needs you, and you know it: you're keen, and you don't push"
            }
            (false, Hand::Even) => "",
            (false, Hand::Strong) => "You know you're wanted: you can take your time and ask your own questions",
        };
        if !self.on_the_line {
            return base.to_string();
        }
        let charges = "When he raises your record or your work, answer it point by point; when he's on something else, you're on it with him";
        let then = if m.temper >= 14.0 {
            "If he says no, it stings and he hears it, though you stay a pro about it"
        } else if m.ego >= 14.0 && self.hand == Hand::Strong {
            "You won't sell yourself short: if he passes, you tell him plainly he's making a mistake"
        } else if m.ego >= 14.0 {
            "Owning the hard parts costs your pride, but you do it: you won't grovel, and you don't oversell a record the numbers don't back"
        } else if m.loyalty >= 13.0 {
            "You talk about the people you'd bring along and what you'd build with them, more than about yourself"
        } else {
            "If he says no, you keep your dignity and thank him for his time"
        };
        format!("{base}. {charges}. {then}")
    }

    /// How much his career, money and scheme weigh while his job is on the
    /// line: less the weaker his hand. A boss's wants are his own whatever
    /// rides on your job.
    pub fn wants_share(&self) -> f32 {
        if self.judges() {
            return 1.0;
        }
        match (self.on_the_line, self.hand) {
            (true, Hand::Weak) => WANTS_WEAK,
            (true, Hand::Even) => WANTS_EVEN,
            _ => 1.0,
        }
    }
}

/// How a man who holds something you want carries himself (lane LV9): his
/// players, a kid he'd steer, a job he can offer you, his read in his
/// club's room.
fn holds(hand: Hand) -> &'static str {
    match hand {
        Hand::Strong => {
            "You hold something he wants, and you both know it. You can take your time, ask your own questions and make him earn it, without a bluff you don't mean"
        }
        Hand::Even => "",
        Hand::Weak => {
            "What you hold doesn't count for much with him, and you know it: you're glad of his interest, you help where you can, and you don't make demands"
        }
    }
}

/// How a coach at another program carries himself, by which of the two is
/// the bigger name (lane LV9).
fn peer(hand: Hand) -> &'static str {
    match hand {
        Hand::Strong => {
            "You're the bigger name of the two, and you both know it: you're at ease and sure of yourself, and you never talk down to him"
        }
        Hand::Even => "You talk as equals",
        Hand::Weak => {
            "He's the bigger name of the two, and you both know it: you're glad of his time, and you don't posture or puff yourself up"
        }
    }
}

/// How a man the rules speak through carries himself (lane LV9): an
/// official, compliance, a trainer or doctor on a medical call. His hand
/// doesn't move it.
const RULES: &str = "This is the rules' call, not his and not yours alone: you explain the rule and how it applies, plainly, you don't bend it for a win or argue it into the ground, and his heat doesn't move you or make you take it personally";

/// A challenge on his work that his own numbers back is fair
/// (`How::Pressed`, set by the game, never the ear): a doubt or a sting on
/// his pride, his job, his career or his scheme while his case is weak, or
/// even with something in it against him; a doubt on what he just told you
/// while his case is weak and his job is on the line; his job named as on
/// the line while it truly is. A player's work is also his role and his
/// draft, and his role is his job (lane LV2). A booster's work is what he
/// wants for his money, and his stake his pass (`booster::stake_want`). A
/// challenge his numbers don't back (a man with no record here has nothing
/// to back it), and any insult, stays as the ear heard it, and so does any
/// challenge to a man who judges your work (your boss): his own case
/// doesn't ride on the talk.
pub fn judge(lev: Option<&Leverage>, wants: &[Want], h: &Hit) -> Hit {
    let Some(l) = lev.filter(|l| l.him == h.on && l.case != Hand::Strong && !l.judges()) else { return h.clone() };
    let backed = l.case == Hand::Weak || l.factors.iter().any(|x| x.part == Part::Case && x.by < 0.0);
    let want = |k: u8| wants.get(k as usize).map(|x| x.kind);
    // On a negotiation call his work is the deal, as the desk reads it (lane
    // LV6).
    if matches!(l.frame, Frame::Deal | Frame::Trade) {
        return super::super::negotiate::leverage::judge(l, backed, wants, h);
    }
    let player = matches!(l.him, Them::Player(_));
    let work = match h.item {
        Item::Pride => true,
        Item::Want(k) => {
            matches!(want(k), Some(WantKind::Security | WantKind::Career | WantKind::Scheme | WantKind::Booster(_)))
                || player && matches!(want(k), Some(WantKind::Role | WantKind::Draft))
        }
        _ => false,
    };
    let job = matches!(h.item, Item::Want(k)
        if want(k) == Some(WantKind::Security)
            || player && want(k) == Some(WantKind::Role)
            || want(k).is_some_and(|x| super::booster::stake_want(l, x)));
    let fair = match h.how {
        // A question to a recruit or his family is a question (Cain
        // 2026-11-22: "You don't see your accuracy as a problem?"); only a
        // hard truth said outright is pressed (lanes LV3 and LV4).
        How::Doubted if recruit::is(l) || recruit::is_family(l) => false,
        How::Doubted if h.item == Item::HisWord => l.case == Hand::Weak && l.on_the_line,
        How::Doubted | How::Stung => work && backed,
        How::Threatened => job && l.on_the_line,
        _ => false,
    };
    if fair { Hit { how: How::Pressed, ..h.clone() } } else { h.clone() }
}

// ---------------------------------------------------------------------------
// Respect (the spec's "Respect"): for every kind.

/// How much respect he shows the coach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Respect {
    /// The college and high school game's respect for a head coach.
    Deep,
    /// A professional's: the NFL and the outside.
    Professional,
    /// A boss's for the coach he hired.
    Boss,
    /// Worn to the minimum: the relationship borders on nasty.
    Worn,
    /// Not that kind of talk: someone in the coach's own life.
    None,
}

/// His respect for the coach: the default by the level and who he is to
/// the coach, worn only when his trust is at `NASTY_TRUST` or under.
pub fn respect(w: &World, him: Them) -> Respect {
    let kind = makeup::kind(w, him);
    if kind == Kind::Partner {
        return Respect::None;
    }
    if super::trust_of(w, him) <= NASTY_TRUST {
        return Respect::Worn;
    }
    if kind == Kind::Boss {
        return Respect::Boss;
    }
    let amateur = matches!(Team::seat(w), Some(Team::College(_) | Team::High(_)));
    // A booster is the college and high school game's own (lane LV7): he
    // respects the head coach the way it does, however much he gives. A man
    // interviewing for your staff talks to the head coach he'd work for
    // (lane LV9).
    let inside = matches!(
        kind,
        Kind::Staff
            | Kind::Player
            | Kind::Recruit
            | Kind::Transfer
            | Kind::Family
            | Kind::HsCoach
            | Kind::Circle
            | Kind::Booster
    ) || matches!(him, Them::Coach(c) if coaching::interviewing(w, c));
    // A college coach after a high school coach's players talks to him with
    // the deference the recruiting trail runs on: the high school coach
    // opens the door to his players (lane LV9).
    let recruiter = matches!(Team::seat(w), Some(Team::High(_)))
        && matches!(him, Them::Coach(c) if w.coaches.get(c).and_then(|x| x.job).is_some_and(|j| matches!(j.employer, Employer::College(_))));
    // A college player sizing up his future with an NFL head coach talks to
    // him as he would his own (lane LV9).
    if (amateur && (inside || recruiter)) || kind == Kind::Prospect { Respect::Deep } else { Respect::Professional }
}

/// A man who answers to you takes your ask and owns it, and a
/// disagreement goes up to you once, then it's done your way (talk
/// direction item 21, lane TD10): your own players and the men on your
/// staff, when you're the head coach. Empty for anyone else. Whether he
/// does it, and on what terms, stays the game's (`asks`): this is how he
/// carries it.
fn owns_words(w: &World, him: Them, head: bool) -> String {
    if !head || !yours(w, him) {
        return String::new();
    }
    " He's your head coach: when he asks or tells you to do something and you're doing it, you take it and own it in your own words (\"I'm on it\"), with no condition the card doesn't give you; when you disagree you tell him once, plainly, and once he's heard you and still wants it, it's done his way. Asked about yourself, you never refuse him the question: if you're not ready to tell him, you say so respectfully, never \"I'd rather not get into it\".".into()
}

/// One of your own: a man on your staff or a player on the team you coach.
fn yours(w: &World, him: Them) -> bool {
    match (makeup::kind(w, him), him) {
        (Kind::Staff, _) => true,
        (Kind::Player, Them::Player(id)) => crate::world::folk::person(w, id)
            .is_some_and(|i| makeup::team_of(w, i).is_some_and(|t| Some(t) == Team::seat(w))),
        _ => false,
    }
}

/// He answers to you as his head coach: one of your own when you're the
/// head coach. Asked about himself he never refuses you the question, and
/// your pressing him on it is your right, not a push (Cain 2026-12-12).
pub fn answers_to_you(w: &World, him: Them) -> bool {
    stakes::your_role(w) == "head coach" && yours(w, him) && respect(w, him) != Respect::Worn
}

/// The card's "Respect", in his terms. Empty for someone in the coach's
/// own life.
pub fn respect_words(w: &World, him: Them) -> String {
    // Football's own forms (talk direction item 21, lane TD10, agreed by
    // Cain 2026-12-11): it shows in what you say and how, and in "Coach"
    // and "yes sir" where your way of talking puts them, never piled on.
    // Before this the line banned "yes sir" outright (Claude's reading of
    // Cain's "organic and natural", 2026-12-10).
    let natural = "It shows naturally, the way it does in football: in what you say and how, and in \"Coach\" or \"yes sir\" only where your way of talking puts them, never piled on, never an empty \"with all due respect\"";
    let game = if matches!(Team::seat(w), Some(Team::High(_))) { "high school" } else { "college" };
    let head = stakes::your_role(w) == "head coach";
    let coach = if head { "a head coach" } else { "a coach" };
    let owns = owns_words(w, him, head);
    match respect(w, him) {
        Respect::None => String::new(),
        Respect::Deep => format!(
            "You respect him and his job the way people in the {game} game respect {coach}: you can disagree and say so plainly, but you never talk down to him, mock him, lecture him or curse at him. When you hold something back or push back, you do it with the deference the {game} game gives {coach}: a careful answer that leaves the door open, or your reason said respectfully, never a flat refusal, a retort, his own words turned back on him or telling him what he can or can't do.{owns} {natural}"
        ),
        Respect::Professional => format!(
            "You treat him with a professional's respect: blunt when it's needed, never belittling, never mocking him or cursing at him.{owns} {natural}"
        ),
        Respect::Boss => boss::respect_words(w, him, natural),
        Respect::Worn => {
            let broke =
                him.promise_to().is_some_and(|to| w.folk.promises.iter().any(|p| p.to == to && p.kept == Some(false)));
            let why = if broke { "he broke his word to you" } else { "you don't trust him at all" };
            format!(
                "The relationship has turned nasty ({why}): your respect for him is worn down to the bare minimum. You're civil, short and cold, and you curse at him only past your point"
            )
        }
    }
}
