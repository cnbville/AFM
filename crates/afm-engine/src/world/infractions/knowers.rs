//! Who knows, and who tells (lane IF3, `docs/design/infractions.md`, IN3):
//! every act has knowers, each carries it like a secret, and a knower tells
//! when a reason outweighs his ties.
//!
//! - The knowers (`knowers`): the man who did it, the other side (the
//!   recruit, his family, the client), anyone there, and those drawn when
//!   the act is kept (`draw`): the head coach or the position coach who
//!   knew, the rival school's coach who heard, a few men in the room for
//!   practice past the rules, a donor's circle, and whoever the man who did
//!   it or the other side told, by the grapevine's own listeners and odds
//!   (`persona::stores::listeners`, `pass_odds`).
//! - The month (`month`, on the first of each month): each knower keeps it
//!   or tells, by his reasons (honesty, a grudge, his own exposure, money,
//!   time and distance) against what holds him (loyalty, his own part in
//!   it, still being there). The paper trail, the press digging on its own,
//!   law enforcement and a rival watching find some without a knower
//!   (`eyes`). What comes out is a lead (`Lead`), kept in the store with its
//!   day, its channel and who told. More knowers and a longer run come out
//!   more often.
//! - Where it goes (`channel`): a man inside tells his own compliance office
//!   (at a high school the athletic director; at an NFL club the league, a
//!   player through the union); a man outside goes to the body or the
//!   press, the press more often with a grudge; a rival reports it. A lead
//!   a body takes up (`taken_up`, by where it came from: most die) starts an
//!   investigation at the place for a year, and while it's on everyone there
//!   talks more, to the investigators.
//!
//! A lead is not a case. A lead to a compliance office is heard there (lane
//! IF4, `office::hear`): reported to the body, sat on, or at your place
//! waiting for you; the office also finds some acts itself, as a fifth eye
//! (`office::sees`). The college case (IF5), the state associations (IF7,
//! `association`) and the league office (IF8, `league`) take leads on. A ghost
//! transfer from February 2026 is on the portal's record, so it always comes
//! out (`eyes`; your own in `folk::backchannel`). A press report of a
//! serious break at an FBS program or an NFL club is news.
//!
//! Your own acts at a college (C15's tampering, ghost transfers and paid
//! exits, your cover-ups and the rest) are on the knowers like anyone's
//! since lane IF6, and at a high school (a boy you pitched or a trainer
//! steered to you, practice past the state's rules) since lane IF7, and at a
//! club (the agent you heard a number from, practice past the CBA's limits)
//! since lane IF8; a college's practice past the rules keeps its own weekly
//! roll. Your
//! coach is never drawn as a knower: you learn of a break through your
//! office (`yours::bring`).
//!
//! Every draw is keyed, so nothing else in the world moves. Every size is
//! proposed, not confirmed: IF9's world measure sets them against the share
//! found and how it surfaces (a fifth self-reported in 2025).

use crate::same::Same;
use std::collections::{HashMap, HashSet};

use super::{Act, Aide, Channel, Knower, Lead, Org, Part, Party};
use crate::calendar::infractions::{self as book, RuleId as R, Weight, day};
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::world::coach::Employer;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::folk::persona::memory::Passed;
use crate::world::folk::persona::stores;
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

// --- Who knows --------------------------------------------------------------

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1F3_0000_0000 ^ salt
}

/// A steady key for a party, for the keyed draws.
pub(crate) fn key_of(p: Party) -> u64 {
    let (tag, v): (u64, u64) = match p {
        Party::You => (1, 0),
        Party::Coach(c) => (2, c as u64),
        Party::Player(id) => (3, id as u64),
        Party::Booster(j) => (4, j as u64),
        Party::Contact(o) => (
            5,
            match o {
                crate::world::folk::network::Other::Former(id) => id as u64,
                crate::world::folk::network::Other::Agent(a) => 1 << 40 | a as u64,
                crate::world::folk::network::Other::Ad(j, y) => 2 << 40 | (j as u64) << 16 | (y as u64 & 0xFFFF),
            },
        ),
        Party::Gm(t) => (6, t as u64),
        Party::Collective(j) => (7, j as u64),
        Party::Donor(id) => (8, id as u64),
        Party::Family(id) => (9, id as u64),
        Party::Agent(a) => (10, a as u64),
        Party::Aide(org, aide) => (11, org_key(org) << 4 | aide as u64),
        Party::Assistant(who) => (12, who),
    };
    tag << 56 | (v & 0x00FF_FFFF_FFFF_FFFF)
}

fn org_key(o: Org) -> u64 {
    match o {
        Org::Program(j) => j as u64,
        Org::School(h) => 1 << 32 | h as u64,
        Org::Club(t) => 2 << 32 | t as u64,
    }
}

/// The man as the people stores know him, when they do.
fn them(w: &World, p: Party) -> Option<Them> {
    match p {
        Party::Coach(c) => Some(Them::Coach(c)),
        Party::Player(id) => Some(Them::Player(id)),
        Party::Family(id) => Some(Them::Kin(id, 0)),
        Party::Agent(a) => Some(Them::Agent(a)),
        Party::Gm(t) => {
            use crate::world::folk::cast::{self, CastRef, Role};
            let r = CastRef::new(Team::Nfl(t), Role::Gm, 0);
            Some(Them::Cast(r, cast::get(w, r).term))
        }
        _ => None,
    }
}

/// Who a man on the grapevine is, as a party.
fn party_of(t: Them) -> Option<Party> {
    match t {
        Them::Player(id) => Some(Party::Player(id)),
        Them::Kin(id, _) => Some(Party::Family(id)),
        Them::Coach(c) => Some(Party::Coach(c)),
        Them::Agent(a) => Some(Party::Agent(a)),
        _ => None,
    }
}

/// His makeup: the people stores' read, a donor's own traits, an ordinary
/// man for someone the world keeps by job only.
pub(crate) fn makeup_of(w: &World, p: Party) -> Makeup {
    if let Party::Donor(id) = p {
        return w.capital.donor(id).map_or_else(Makeup::default, |d| Makeup {
            honesty: d.honesty as f64,
            warmth: d.warmth as f64,
            ego: d.ego as f64,
            patience: d.patience as f64,
            // His bond with the school is his loyalty to it.
            loyalty: (10.0 + 10.0 * (d.affinity as f64 - 0.5)).clamp(1.0, 20.0),
            ..Makeup::default()
        });
    }
    // A man the world no longer keeps: an ordinary one (and no scan of the
    // whole list for him).
    if let Party::Player(id) | Party::Family(id) = p
        && w.person_at(id).is_none()
    {
        return Makeup::default();
    }
    them(w, p).map_or_else(Makeup::default, |t| makeup::makeup(w, t))
}

/// The rules whose money or move reaches the other side's family too.
fn family_in(rule: R) -> bool {
    matches!(
        rule,
        R::RecruitInducement
            | R::NilInducement
            | R::UnclearedDeal
            | R::CapEvasion
            | R::AgentBenefits
            | R::Tampering
            | R::UndueInfluence
            | R::ResidencyFraud
    )
}

fn push(v: &mut Vec<(Party, Part)>, p: Party, part: Part) {
    if !v.iter().any(|x| x.0 == p) {
        v.push((p, part));
    }
}

/// Everyone who knows of an act, once each: the man who did it, the coach
/// who set up a collective's deal, the other side and his family when the
/// money or the move reached them, anyone there, then those drawn when it
/// was kept and those told (`Act::knew`).
pub fn knowers(a: &Act) -> Vec<(Party, Part)> {
    let mut v: Vec<(Party, Part)> = Vec::with_capacity(4 + a.knew.len());
    push(&mut v, a.by, Part::Did);
    if a.rule == R::NilInducement
        && let Some(s) = a.staff
    {
        push(&mut v, Party::Coach(s), Part::Did);
    }
    if let Some(o) = a.other {
        push(&mut v, o, Part::Gained);
        if let Party::Player(id) = o
            && family_in(a.rule)
        {
            push(&mut v, Party::Family(id), Part::Gained);
        }
    }
    for &x in &a.there {
        push(&mut v, x, Part::There);
    }
    for k in &a.knew {
        push(&mut v, k.who, k.part);
    }
    v
}

/// The chance the head coach knew of an act he didn't do himself (proposed,
/// not confirmed): a collective's deal tied to a signing in 2021-25 nearly
/// everyone on staff knew of; an analyst's scheme, an assistant's own act
/// or a booster's money less; a mistake or a player's own act rarely.
fn head_knew(a: &Act) -> f64 {
    if a.rule == R::NilInducement {
        return 0.6;
    }
    // Pay past the cap runs through his roster money: the staff does it
    // because he decided to.
    if a.rule == R::CapEvasion {
        return 1.0;
    }
    if !a.willful {
        return 0.05;
    }
    match a.by {
        Party::Gm(_) => 0.5,
        Party::Aide(_, Aide::Analyst) => 0.35,
        Party::Coach(_) | Party::Assistant(_) => 0.3,
        Party::Donor(_) | Party::Booster(_) | Party::Collective(_) | Party::Family(_) => 0.25,
        Party::Player(_) => 0.05,
        _ => 0.2,
    }
}

/// The chance the man closest to it on the staff (a paid recruit's
/// position coach) knew, when he didn't do it (proposed, not confirmed):
/// half when money reached his recruit, a player's own act as rarely as the
/// head coach.
fn staff_knew(a: &Act) -> f64 {
    match (a.rule, a.by) {
        (R::RecruitInducement | R::UnclearedDeal, _) => 0.5,
        // A player's own bet or sale is kept from his coaches as from the
        // head coach (Ohio State's 2010 sales reached one staff member).
        (_, Party::Player(_)) => 0.05,
        _ => 0.3,
    }
}

/// The coaches drawn as knowing a player's own bet or benefits when three in
/// ten did (worlds from before 21 December 2026) forget it past `staff_knew`,
/// on the same draw (`case::review`).
pub(crate) fn kept_from_coaches(w: &mut World) {
    let s = seed(w, 0x10);
    for (k, a) in w.infractions.acts.numbered_mut() {
        let (Party::Player(_), Some(c)) = (a.by, a.staff) else { continue };
        let u = key_uniform(s ^ 0x2, k as u64);
        if u >= staff_knew(a) && u < 0.3 && a.head != Some(c) {
            a.knew.retain(|x| x.who != Party::Coach(c) || x.part != Part::Knew);
        }
    }
}

/// The chance the school or club it was done against heard of it (proposed,
/// not confirmed): the boy's old high school coach most (he lost him and
/// hears where he went), a transfer's old staff when he mentions the call or
/// the timing gives it away, a false address least.
fn rival_hears(rule: R) -> f64 {
    match rule {
        R::UndueInfluence => 0.6,
        R::Tampering => 0.4,
        R::ResidencyFraud => 0.3,
        // The old club hears the price move early, and what his camp said.
        R::NflTampering => 0.35,
        _ => 0.2,
    }
}

/// The head coach at a place.
fn head_of(w: &World, o: Org) -> Option<usize> {
    match o {
        Org::Program(j) => w.programs.get(j)?.head_coach,
        Org::School(h) => w.high_schools.get(h)?.coach,
        Org::Club(t) => w.nfl.get(t)?.head_coach,
    }
}

/// The men who practice there now.
fn room(w: &World, o: Org) -> Vec<u32> {
    let team = match o {
        Org::Program(j) => Team::College(j),
        Org::School(h) => Team::High(h),
        Org::Club(t) => Team::Nfl(t),
    };
    crate::world::counts::roster(w, team).into_iter().map(|i| w.people[i].player.id).collect()
}

/// Men in the room who know of practice past the rules (proposed, not
/// confirmed: three, the players who'd talk to the union, a parent or a
/// reporter stand for the rest).
const ROOM: usize = 3;
/// The chance a donor in the payer's circle heard him talk about it, each
/// (proposed, not confirmed), and the most who hear.
const CIRCLE_HEARS: f64 = 0.15;
const CIRCLE_MOST: usize = 3;

/// Who else knows of an act when it is kept: the head coach and the man
/// closest to it, the player when his family asked, the rival who heard,
/// the men in the room, a donor's circle, and whoever the man who did it or
/// the other side told (one hop on the grapevine, keyed to the act). Your
/// coach is never drawn.
pub(crate) fn draw(w: &World, a: &Act, id: u32) -> Vec<Knower> {
    let mut out: Vec<Knower> = Vec::new();
    let you = makeup::your_coach(w);
    let mut all = knowers(a);
    let s = seed(w, 0x10);
    let k = id as u64;
    let mut add = |all: &mut Vec<(Party, Part)>, p: Party, part: Part| {
        if matches!(p, Party::Coach(c) if Some(c) == you) || p == Party::You || all.iter().any(|x| x.0 == p) {
            return;
        }
        all.push((p, part));
        out.push(Knower { who: p, part });
    };
    if let Some(h) = a.head
        && key_uniform(s ^ 0x1, k) < head_knew(a)
    {
        add(&mut all, Party::Coach(h), Part::Knew);
    }
    if let Some(c) = a.staff
        && key_uniform(s ^ 0x2, k) < staff_knew(a)
    {
        add(&mut all, Party::Coach(c), Part::Knew);
    }
    if let Party::Family(id) = a.by
        && key_uniform(s ^ 0x3, k) < 0.5
    {
        add(&mut all, Party::Player(id), Part::Knew);
    }
    if let Some(o) = a.against
        && let Some(c) = head_of(w, o)
        && key_uniform(s ^ 0x4, k) < rival_hears(a.rule)
    {
        add(&mut all, Party::Coach(c), Part::Rival);
    }
    if super::practice_rule(a.rule) {
        let mut men: Vec<(f64, u32)> =
            room(w, a.at).into_iter().map(|id| (key_uniform(s ^ 0x5, k << 32 ^ id as u64), id)).collect();
        men.sort_by(|x, y| x.0.same_cmp(&y.0));
        for (_, id) in men.into_iter().take(ROOM) {
            add(&mut all, Party::Player(id), Part::There);
        }
    }
    if let Party::Donor(id) = a.by
        && let Some(c) = w.capital.donor(id).and_then(|d| d.in_circle())
    {
        let mut n = 0;
        for d in w.capital.donors.iter().filter(|d| d.id != id && d.alive() && d.in_circle() == Some(c)) {
            if n < CIRCLE_MOST && key_uniform(s ^ 0x6, k << 32 ^ d.id as u64) < CIRCLE_HEARS {
                add(&mut all, Party::Donor(d.id), Part::Knew);
                n += 1;
            }
        }
    }
    // Whoever he told: the grapevine's own listeners and odds, as a secret
    // he'd want kept.
    let tellers: Vec<Party> = all
        .iter()
        .filter(|x| matches!(x.1, Part::Did | Part::Gained) && matches!(x.0, Party::Player(_) | Party::Family(_)))
        .map(|x| x.0)
        .collect();
    for p in tellers {
        let Some(t) = them(w, p) else { continue };
        let m = makeup::makeup(w, t);
        for (to, tie) in stores::listeners(w, t) {
            let Some(q) = party_of(to) else { continue };
            if key_uniform(s ^ 0x7, k << 40 ^ key_of(p).rotate_left(7) ^ key_of(q).rotate_left(23))
                < stores::pass_odds(&m, Passed::Secret(0), true, tie)
            {
                add(&mut all, q, Part::Knew);
            }
        }
    }
    out
}

// --- Who tells --------------------------------------------------------------

/// Where a knower stands to the place it happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    /// Dead, or never anyone to tell.
    Dead,
    /// On its staff or its roster now.
    Inside,
    /// Never one of its own: a family, a donor, an agent, a coach elsewhere.
    Outside,
    /// He was one of its own and moved on: graduated, drafted, another job.
    Gone,
    /// He left it on bad terms, or it turned on him: fired or let go,
    /// transferred out, a donor cut off, an agent his client dropped.
    Sour,
}

/// How far each stand frees him to tell (proposed, not confirmed): time and
/// distance two and a half times, a grudge eight.
const GONE: f64 = 2.5;
const SOUR: f64 = 8.0;

impl Tie {
    fn mult(self) -> f64 {
        match self {
            Tie::Dead => 0.0,
            Tie::Inside | Tie::Outside => 1.0,
            Tie::Gone => GONE,
            Tie::Sour => SOUR,
        }
    }
}

/// How long a staff aide the world keeps by job only stays (proposed, not
/// confirmed: three years).
const AIDE_YEARS: i32 = 3;

fn works_at(e: Employer, at: Org) -> bool {
    matches!((e, at), (Employer::College(a), Org::Program(b)) | (Employer::Nfl(a), Org::Club(b)) | (Employer::HighSchool(a), Org::School(b)) if a == b)
}

/// How a job ended badly, in the stint's own words.
fn sour_end(ended: &str) -> bool {
    ["fired", "let go", "not renewed", "not kept on", "show-cause", "reassigned", "to make room"]
        .iter()
        .any(|x| ended.contains(x))
}

/// Whether the man who did it still works at the place, for a collective's
/// deal the staff member who set it up.
pub(super) fn there(w: &World, a: &Act) -> bool {
    let who = match (a.by, a.staff) {
        (Party::Collective(_), Some(c)) => Party::Coach(c),
        (p, _) => p,
    };
    tie(w, who, a, w.today, &HashSet::new()) == Tie::Inside
}

/// Where a knower stands today. `cut`: donors whose payments came out.
pub fn tie(w: &World, p: Party, a: &Act, today: Date, cut: &HashSet<u32>) -> Tie {
    match p {
        Party::You => Tie::Dead,
        Party::Coach(c) => {
            let Some(co) = w.coaches.get(c) else { return Tie::Dead };
            if co.job.is_some_and(|j| works_at(j.employer, a.at)) {
                return Tie::Inside;
            }
            match co.history.iter().rev().find(|s| works_at(s.employer, a.at)) {
                Some(s) if sour_end(s.ended) => Tie::Sour,
                Some(_) => Tie::Gone,
                None => Tie::Outside,
            }
        }
        Party::Player(id) | Party::Family(id) => {
            // A man the world no longer keeps left football: time and
            // distance.
            let Some(i) = w.person_at(id) else { return Tie::Gone };
            let x = &w.people[i];
            let family = matches!(p, Party::Family(_));
            let inside = match a.at {
                Org::Program(j) => {
                    if x.stage == Stage::College && x.college == Some(j) {
                        true
                    } else if x.stage == Stage::College && x.path.contains(&j) {
                        // He transferred out: neither he nor his family
                        // owes it anything now.
                        return Tie::Sour;
                    } else {
                        false
                    }
                }
                Org::Club(t) => w.clubs.get(t).is_some_and(|c| c.roster.contains(&i)),
                Org::School(h) => matches!(x.stage, Stage::HighSchool | Stage::PrepSchool) && x.hs == h,
            };
            match (inside, family) {
                (true, false) => Tie::Inside,
                (true, true) => Tie::Outside,
                (false, _) => Tie::Gone,
            }
        }
        Party::Donor(id) => match w.capital.donor(id) {
            None => Tie::Dead,
            Some(d) if d.died => Tie::Dead,
            Some(_) if cut.contains(&id) => Tie::Sour,
            Some(d) if !d.alive() => Tie::Gone,
            Some(_) => Tie::Outside,
        },
        Party::Agent(ag) => {
            // An agent his client dropped (Reggie Bush's would-be agents told).
            let client = match a.other {
                Some(Party::Player(id)) => w.person_at(id),
                _ => None,
            };
            match client.and_then(|i| w.people[i].pro.as_ref()).map(|c| c.agent) {
                Some(Some(x)) if x != ag => Tie::Sour,
                _ => Tie::Outside,
            }
        }
        Party::Aide(..) => {
            let years = when(a).days_to(today) / 365;
            if years < AIDE_YEARS { Tie::Inside } else { Tie::Gone }
        }
        // Yours by name: gone once he coaches elsewhere or you do.
        Party::Assistant(who) => {
            if w.hs_assistant(who).is_some() && super::your_org(w) == Some(a.at) {
                Tie::Inside
            } else {
                Tie::Gone
            }
        }
        Party::Booster(j) => {
            if w.programs.get(j).is_some_and(|x| x.era.rogue.is_some()) {
                Tie::Outside
            } else {
                Tie::Gone
            }
        }
        // The man who did it, or his successor's word on him.
        Party::Gm(t) if w.clubs.get(t).is_some_and(|c| c.office.gm.since > when(a).year()) => Tie::Gone,
        Party::Gm(_) => Tie::Inside,
        Party::Collective(_) | Party::Contact(_) => Tie::Outside,
    }
}

/// A knower's chance a month to tell, by his part, for an ordinary man who
/// is still there, under no investigation (proposed, not confirmed: the man
/// who did it 0.5% a year, the other side 1%, a man who was there 2.4%, one
/// who knew 3%; a rival who heard 13%; the man who made a mistake owns up
/// to his office 30% a year). IF9 sets them so about half of Level I and II
/// acts come out within four years.
const DID: f64 = 0.0004;
const GAINED: f64 = 0.0008;
const THERE: f64 = 0.002;
const KNEW: f64 = 0.0025;
const RIVAL: f64 = 0.012;
const OWN_UP: f64 = 0.03;

/// How his makeup moves it, on the z of each trait (proposed, not
/// confirmed): honesty pushes a man who only knew (less one who took part),
/// a temper blurts it out, loyalty holds; a careful man owns up to his own
/// mistake.
const HONEST_KNEW: f64 = 1.0;
const HONEST_PART: f64 = 0.4;
const TEMPER: f64 = 0.3;
const LOYAL: f64 = 0.8;
const CAREFUL: f64 = 1.0;
/// The most the makeup multiplies it (traits run 1-20).
const MAKEUP_MOST: f64 = 8.5;

/// Under an investigation everyone talks more, and the men in it most:
/// telling first saves him (proposed, not confirmed: five times, ten for
/// the man who did it or gained).
const EXPOSED: f64 = 5.0;
const SAVE_HIMSELF: f64 = 2.0;
/// A big story is worth a book or a lawsuit to a man outside (proposed, not
/// confirmed: up to double at $250,000).
const STORY: f64 = 250_000.0;
/// A rival who tampers itself rarely reports another (proposed, not
/// confirmed: three in ten as often).
const GLASS: f64 = 0.3;
/// The most a month gives.
const MONTH_MOST: f64 = 0.5;

/// What a knower's reasons and ties come to before his makeup.
fn reach(part: Part, willful: bool, tie: Tie, exposed: bool, dollars: f64, run: f64, glass: bool) -> f64 {
    let base = match part {
        Part::Did if !willful => OWN_UP,
        Part::Did => DID,
        Part::Gained => GAINED,
        Part::There => THERE,
        Part::Knew => KNEW,
        Part::Rival => return RIVAL * if glass { GLASS } else { 1.0 } * (1.0 + run),
    };
    let mut x = base * tie.mult() * (1.0 + run);
    if exposed {
        x *= EXPOSED * if matches!(part, Part::Did | Part::Gained) { SAVE_HIMSELF } else { 1.0 };
    }
    if matches!(tie, Tie::Gone | Tie::Sour | Tie::Outside) && dollars > 0.0 {
        x *= 1.0 + (dollars / STORY).min(1.0);
    }
    x
}

/// A high school is a town: the coach who lost a boy signs his transfer
/// papers and sees where he plays on Friday, and boys and parents talk
/// (proposed, not confirmed: a rival four times as often, the other side
/// and the men there three times).
fn town(a: &Act, part: Part) -> f64 {
    match (a.at, part) {
        (Org::School(_), Part::Rival) => 4.0,
        (Org::School(_), Part::Gained | Part::There) => 3.0,
        _ => 1.0,
    }
}

/// His makeup's share of it.
fn lean(part: Part, willful: bool, m: &Makeup) -> f64 {
    let z = Makeup::z;
    if part == Part::Did && !willful {
        return (CAREFUL * z(m.professionalism)).same_exp();
    }
    let honest = if matches!(part, Part::Did | Part::Gained) { HONEST_PART } else { HONEST_KNEW };
    if part == Part::Rival {
        return (honest * z(m.honesty)).same_exp();
    }
    (honest * z(m.honesty) + TEMPER * z(m.temper) - LOYAL * z(m.loyalty)).same_exp()
}

/// A knower's chance this month to tell, all of it.
#[allow(clippy::too_many_arguments)]
pub fn odds(
    part: Part,
    willful: bool,
    m: &Makeup,
    tie: Tie,
    exposed: bool,
    dollars: f64,
    run: f64,
    glass: bool,
) -> f64 {
    (reach(part, willful, tie, exposed, dollars, run, glass) * lean(part, willful, m)).min(MONTH_MOST)
}

/// The act's day: an older file's act has none, so the February after its
/// year (a booster's payment, the only kind still hidden, on signing day).
pub fn when(a: &Act) -> Date {
    a.date.unwrap_or_else(|| Date::ymd(a.year + 1, 2, 1))
}

/// Years a scheme has gone on.
fn run_years(a: &Act) -> f64 {
    match (a.date, a.through) {
        (Some(d), Some(t)) if a.goes_on || t > d => d.days_to(t).max(0) as f64 / 365.0,
        _ => 0.0,
    }
}

/// Where a knower goes. A man inside goes to his own compliance office (at
/// a high school the athletic director); at an NFL club to the league, a
/// player through the union. A man outside goes to the body, or to the
/// press, more often with a grudge (proposed, not confirmed: two in ten,
/// four with one). Once an investigation is on, to the investigators.
const PRESS_OUTSIDE: f64 = 0.2;
const PRESS_SOUR: f64 = 0.4;

pub fn channel(a: &Act, part: Part, tie: Tie, exposed: bool, u: f64) -> Channel {
    if part == Part::Rival {
        return Channel::Rival;
    }
    if exposed {
        return Channel::Knower;
    }
    match tie {
        Tie::Inside => match a.at {
            Org::Club(_) => Channel::Knower,
            _ => Channel::Office,
        },
        Tie::Sour if u < PRESS_SOUR => Channel::Press,
        _ if tie != Tie::Sour && u < PRESS_OUTSIDE => Channel::Press,
        _ => Channel::Knower,
    }
}

/// What finds an act without a knower, a year: the paper trail, the press
/// digging on its own, law enforcement and a rival watching (proposed, not
/// confirmed). The eligibility audit, a contract the league reviews, a
/// betting monitor's alert, the Commission's audits, call logs, a post
/// online; a ghost transfer from February 2026 is on the portal's record.
/// What went off the books (a staff member's NIL arrangement, tampering
/// through a go-between) leaves the school's paper trail nothing.
pub fn eyes(w: &World, a: &Act, today: Date) -> [f64; 4] {
    let bets = super::acts::legal_bets(today);
    let big = a.dollars >= 50_000.0;
    let fbs = matches!(a.at, Org::Program(j) if w.programs.get(j).is_some_and(|p| p.division == Division::FBS));
    let run = run_years(a);
    match a.rule {
        R::RecruitInducement => [0.0, if big && fbs { 0.02 } else { 0.005 }, if big { 0.003 } else { 0.0 }, 0.0],
        R::ExtraBenefit => [0.03, 0.005, 0.0, 0.0],
        // The deal's paperwork names the collective, not the coach who set
        // it up: only someone in it shows his part (Florida State, 2024:
        // the transfer he met with).
        R::NilInducement => [0.0; 4],
        R::UnclearedDeal => [0.2, 0.02, 0.0, 0.0],
        R::CapEvasion => [0.2, 0.02, 0.0, 0.0],
        R::AgentBenefits => [0.02, 0.02, 0.005, 0.0],
        R::ImpermissibleContact => [if a.willful { 0.05 } else { 0.1 }, 0.0, 0.0, 0.0],
        // A go-between's calls are on no log the school or the NCAA can
        // read; only the story is left.
        R::Tampering if a.go_between => [0.0, 0.01, 0.0, 0.0],
        R::Tampering => [0.02, 0.01, 0.0, 0.0],
        R::GhostTransfer if a.date.is_some_and(|d| book::rule(R::GhostTransfer).in_force(d)) => [1.0, 0.0, 0.0, 0.0],
        R::StaffLimits => [0.1, 0.0, 0.0, 0.0],
        R::CountableHours => [0.05, 0.0, 0.0, 0.0],
        R::OffCampusScouting => [0.0, 0.01, 0.0, 0.1 * (1.0 + run)],
        R::IneligiblePlayer => [0.35, 0.0, 0.0, 0.0],
        R::Betting => [0.3 * bets, 0.0, 0.02, 0.0],
        R::ResidencyFraud => [0.15, 0.0, 0.0, 0.0],
        // Texas reviews every new boy's earlier school and coach on its own
        // form, and from 2024 each school with many transfers; elsewhere an
        // office notices now and then, and the local paper.
        R::UndueInfluence => [if texas(w, a) { 0.12 } else { 0.03 }, 0.02, 0.0, 0.0],
        R::HsPracticeDates => [0.0, 0.0, 0.0, 0.05],
        // A slip of the tongue in front of the cameras (the Jets' owner in
        // 2015, the Falcons' new passer in 2024), or a call on the logs.
        R::NflTampering => [0.01, 0.02, 0.0, 0.0],
        R::CapAndContracts => [0.6, 0.0, 0.0, 0.0],
        // Every club films its practices, and the league and the union can
        // ask for the film.
        R::NflPracticeLimits => [0.4, 0.02, 0.0, 0.0],
        R::InjuryReport => [0.15, 0.05, 0.0, 0.0],
        // Game-day staff check the balls and the sideline; a man filming or a
        // crowd too loud is there for the other club to see.
        R::GameIntegrity => [0.1, 0.05, 0.0, 0.1],
        R::NflGambling => [0.35 * bets, 0.0, 0.02, 0.0],
        _ => [0.0; 4],
    }
}

/// Whether an act is at a Texas high school.
fn texas(w: &World, a: &Act) -> bool {
    matches!(a.at, Org::School(h) if w.high_schools.get(h).is_some_and(|s| w.states[s.state].code == "TX"))
}

const EYES: [Channel; 4] = [Channel::Paper, Channel::Press, Channel::Law, Channel::Rival];

/// A year's chance as a month's.
fn monthly(p: f64) -> f64 {
    if p >= 1.0 { 1.0 } else { 1.0 - (1.0 - p.max(0.0)).same_powf(1.0 / 12.0) }
}

/// How long knowers still matter: past it most have moved on and no body
/// takes it up (proposed, not confirmed: eight years, twice the NCAA's
/// four-year limit).
pub const HORIZON: i32 = 8;

/// Whether a body can still take an act up today: not after its rule's
/// enforcement stopped (NIL in recruiting from the February 2024
/// injunction). A collective's own NIL deal tied to a signing is taken up
/// only when a staff member set it up: the NCAA charged both of its real NIL
/// cases on the staff's part (Miami 2023, Florida State 2024) and none on a
/// collective's deal alone, though nearly every deal of 2021-24 was one. A
/// booster's money held on a named recruit signing, asked for in a talk with
/// the head coach, has the staff's part in it.
pub(crate) fn pursued(a: &Act, today: Date) -> bool {
    book::rule(a.rule).unenforced_from.is_none_or(|u| today < day(u))
        && (a.rule != R::NilInducement || a.staff.is_some() || !matches!(a.by, Party::Collective(_)))
}

/// How often a body takes a lead up, by where it came from (proposed, not
/// confirmed; the investigation itself is lane IF5's): the school's own
/// report nearly always; from outside the school about one in five, the
/// NCAA's own rate (2025: 348 leads, 75 Division I cases opened, a fifth of
/// them self-reports, so about 60 of some 330 outside leads), a record or
/// the law twice that, the man who did it or gained by it telling it
/// first-hand a little more, a man who only heard of it, a story with no
/// source or a rival's complaint less.
pub fn holds(l: &Lead) -> f64 {
    match (l.channel, l.part) {
        (Channel::Office, _) => 0.9,
        (Channel::Paper | Channel::Law, _) => 0.4,
        (_, Some(Part::Did | Part::Gained)) => 0.3,
        (Channel::Rival, _) => 0.08,
        _ => 0.12,
    }
}

/// Whether a body takes up the `n`th lead in the store: keyed to the lead,
/// so it is the same each time it is looked at.
pub fn taken_up(w: &World, n: usize, l: &Lead) -> bool {
    let p = match w.infractions.acts[l.act as usize].at {
        // A state association's own desk (lane IF7).
        Org::School(_) => super::association::holds(l),
        // The league office (lane IF8).
        Org::Club(_) => super::league::holds(l),
        Org::Program(_) => holds(l),
    };
    key_uniform(seed(w, 0x30), n as u64) < p
}

/// How long an investigation asks people at a place (proposed, not
/// confirmed: a year, the NCAA's six months of investigation and the months
/// to agree on the allegations).
const INQUIRY_DAYS: i32 = 365;
/// A state association's, weeks (lane IF7, `association::inquiry_days`).
const INQUIRY_DAYS_HS: i32 = 60;
/// The league office's, months (lane IF8, `league::inquiry_days`).
const INQUIRY_DAYS_NFL: i32 = 150;

fn inquiry_days(o: Org) -> i32 {
    match o {
        Org::School(_) => INQUIRY_DAYS_HS,
        Org::Club(_) => INQUIRY_DAYS_NFL,
        Org::Program(_) => INQUIRY_DAYS,
    }
}

/// The men an investigation is asking about today, by place: a lead on a
/// Level I or II break a body took up (to the body, a rival, the press, a
/// record or the law, or the school's own report, `Lead::to_body`) starts
/// one for a year, and the leads it turns up don't stretch it; or a case
/// opened there in the last two years and not yet decided. Investigators
/// ask about the men in its allegations, the one who did each act and the
/// staff member who set it up, not every break anyone at the place ever
/// made: the interviews cover the matter in hand (Bylaw 19.2.3's duty to
/// cooperate is to answer about it). A Level III slip is handled on paper,
/// with nobody interviewed.
fn investigated(w: &World, today: Date) -> HashMap<Org, Vec<Party>> {
    let mut start: HashMap<Org, (Date, Vec<Party>)> = HashMap::new();
    for (n, l) in w.infractions.leads.iter().enumerate() {
        if !l.to_body() || l.day > today {
            continue;
        }
        let a = &w.infractions.acts[l.act as usize];
        if super::office::level_three(a) || !taken_up(w, n, l) {
            continue;
        }
        let e = start.entry(a.at).or_insert((l.day, Vec::new()));
        if e.0.days_to(l.day) > inquiry_days(a.at) {
            *e = (l.day, Vec::new());
        }
        asked(&mut e.1, a);
    }
    let mut s: HashMap<Org, Vec<Party>> = start
        .into_iter()
        .filter(|(o, (d, _))| d.days_to(today) <= inquiry_days(*o))
        .map(|(o, (_, v))| (o, v))
        .collect();
    for c in &w.infractions.cases {
        let on = c.steps.as_ref().map_or(!c.ruled, |x| {
            matches!(
                x.stage,
                super::case::Stage::Investigation | super::case::Stage::Allegations | super::case::Stage::Resolution
            )
        });
        if on && c.opened.is_some_and(|d| d.days_to(today) <= 730) {
            let v = s.entry(c.at).or_default();
            for &k in &c.acts {
                asked(v, &w.infractions.acts[k as usize]);
            }
        }
    }
    s
}

/// The men an act puts in an investigation's questions.
fn asked(v: &mut Vec<Party>, a: &Act) {
    for p in [Some(a.by), a.staff.map(Party::Coach)].into_iter().flatten() {
        if !v.contains(&p) {
            v.push(p);
        }
    }
}

/// Whether an investigation asks about an act: one is on at its place and
/// asks about the man who did it or the staff member who set it up.
fn exposed(under: &HashMap<Org, Vec<Party>>, a: &Act) -> bool {
    under.get(&a.at).is_some_and(|v| v.contains(&a.by) || a.staff.is_some_and(|c| v.contains(&Party::Coach(c))))
}

/// Whether a man who told in an old world still would: the desk's own draw
/// for him that month, with the investigation asking about the act or not
/// (`case::review`). What the eyes found, and a man since dead, stand.
pub(crate) fn still_told(w: &World, l: &Lead, exposed: bool, cut: &HashSet<u32>) -> bool {
    let (Some(p), Some(part)) = (l.teller, l.part) else { return true };
    let a = &w.infractions.acts[l.act as usize];
    let t = if part == Part::Rival { Tie::Outside } else { tie(w, p, a, l.day, cut) };
    if t == Tie::Dead {
        return true;
    }
    let (y, m, _) = l.day.parts();
    let tick = (y as u64) * 12 + m as u64;
    let u = key_uniform(seed(w, 0x20) ^ 0x2 ^ key_of(p), (l.act as u64) << 24 ^ tick);
    u < odds(part, a.willful, &makeup_of(w, p), t, exposed, a.dollars, run_years(a), false)
}

/// The men each college investigation asked about, replayed lead by lead
/// (`case::review`): the same year from the first lead a body took up, and
/// longer while a case it brought is undecided, as `investigated` reads it.
#[derive(Default)]
pub(crate) struct Inquiries {
    start: HashMap<Org, (Date, Vec<Party>)>,
    /// Each place's cases: opened, and decided when it was.
    cases: HashMap<Org, Vec<(Date, Option<Date>)>>,
}

impl Inquiries {
    pub(crate) fn new(w: &World) -> Inquiries {
        let mut cases: HashMap<Org, Vec<(Date, Option<Date>)>> = HashMap::new();
        for c in &w.infractions.cases {
            if let (Org::Program(_), Some(d)) = (c.at, c.opened) {
                cases.entry(c.at).or_default().push((d, c.decided));
            }
        }
        Inquiries { start: HashMap::new(), cases }
    }

    fn on(&self, at: Org, first: Date, day: Date) -> bool {
        first.days_to(day) <= INQUIRY_DAYS
            || self
                .cases
                .get(&at)
                .into_iter()
                .flatten()
                .any(|&(o, d)| first <= o && o <= day && d.is_none_or(|d| day < d) && o.days_to(day) <= 730)
    }

    /// Whether an investigation asks about an act on a day.
    pub(crate) fn ask(&self, a: &Act, day: Date) -> bool {
        self.start.get(&a.at).is_some_and(|(first, men)| {
            self.on(a.at, *first, day)
                && (men.contains(&a.by) || a.staff.is_some_and(|c| men.contains(&Party::Coach(c))))
        })
    }

    /// A body took a lead on an act up.
    pub(crate) fn took(&mut self, a: &Act, day: Date) {
        if super::office::level_three(a) {
            return;
        }
        let stale = self.start.get(&a.at).is_some_and(|e| !self.on(a.at, e.0, day));
        let e = self.start.entry(a.at).or_insert((day, Vec::new()));
        if stale {
            *e = (day, Vec::new());
        }
        asked(&mut e.1, a);
    }
}

/// Places that went after other men's players themselves in the last two
/// years (glass houses).
fn tampered(w: &World, today: Date) -> HashSet<Org> {
    w.infractions
        .acts
        .iter()
        .filter(|a| matches!(a.rule, R::Tampering | R::UndueInfluence | R::NflTampering))
        .filter(|a| a.date.is_some_and(|d| d.days_to(today) <= 730))
        .map(|a| a.at)
        .collect()
}

/// Donors the school cut off after a case found their payments.
pub(crate) fn cut_off(w: &World) -> HashSet<u32> {
    w.infractions
        .acts
        .iter()
        .filter(|a| a.case.is_some())
        .filter_map(|a| match a.by {
            Party::Donor(id) => Some(id),
            _ => None,
        })
        .collect()
}

/// Whether the monthly pass reads an act: hidden, dated, inside the
/// horizon and still something a body can take up. A high school's is shorter: an association
/// looks at this season and the last, and boys graduate.
pub(crate) fn live(a: &Act, today: Date) -> bool {
    let d = when(a);
    a.case.is_none()
        && a.out.is_none()
        && d <= today
        && match a.at {
            Org::School(_) => d.add(365 * super::association::LIMIT_YEARS) >= today,
            _ => a.through.unwrap_or(d).year() + HORIZON >= today.year(),
        }
        && pursued(a, today)
}

/// An act that came out this month: its place in the store, where, and who
/// told with his part (none when the eyes found it).
type Found = (u32, Channel, Option<(Party, Part)>);

/// The first of each month: the paper trail, the press, the law and a
/// rival find some acts; each knower of the rest keeps it or tells. What
/// comes out is a lead.
pub(crate) fn month(w: &mut World) {
    let today = w.today;
    let (y, m, _) = today.parts();
    let tick = (y as u64) * 12 + m as u64;
    let s = seed(w, 0x20);
    let you = makeup::your_coach(w);
    let found: Vec<Found> = {
        let w: &World = w;
        let under = investigated(w, today);
        let glass = tampered(w, today);
        let cut = cut_off(w);
        let mut found = Vec::new();
        for (k, a) in w.infractions.acts.numbered() {
            if !live(a, today) {
                continue;
            }
            let kk = (k as u64) << 24 ^ tick;
            // The eyes first: one draw across them.
            let e = eyes(w, a, today);
            let mut u = key_uniform(s ^ 0x1, kk);
            let mut seen = None;
            for (c, p) in EYES.iter().zip(e) {
                let pm = monthly(p);
                if u < pm {
                    seen = Some(*c);
                    break;
                }
                u -= pm;
            }
            // Then the place's own compliance office (lane IF4).
            if seen.is_none() && u < monthly(super::office::sees(w, a)) {
                seen = Some(Channel::Office);
            }
            if let Some(c) = seen {
                found.push((k, c, None));
                continue;
            }
            let exposed = exposed(&under, a);
            let run = run_years(a);
            let rival_glass = a.against.is_some_and(|o| glass.contains(&o));
            for (p, part) in knowers(a) {
                if p == Party::You || matches!(p, Party::Coach(c) if Some(c) == you) {
                    continue;
                }
                let t = if part == Part::Rival { Tie::Outside } else { tie(w, p, a, today, &cut) };
                if t == Tie::Dead {
                    continue;
                }
                let u = key_uniform(s ^ 0x2 ^ key_of(p), kk);
                let r = reach(part, a.willful, t, exposed, a.dollars, run, rival_glass) * town(a, part);
                if u >= (r * MAKEUP_MOST).min(MONTH_MOST) {
                    continue;
                }
                if u < (r * lean(part, a.willful, &makeup_of(w, p))).min(MONTH_MOST) {
                    let mut c = channel(a, part, t, exposed, key_uniform(s ^ 0x3 ^ key_of(p), kk));
                    // The compliance director who knew of it is the office:
                    // overruled, he goes to the body.
                    if c == Channel::Office && matches!(p, Party::Aide(_, Aide::Compliance)) && part == Part::Knew {
                        c = Channel::Knower;
                    }
                    found.push((k, c, Some((p, part))));
                    break;
                }
            }
        }
        found
    };
    for (k, c, who) in found {
        lead(w, k, c, who);
    }
    // The acts nothing can reach any more are let go each New Year.
    if m == 1 {
        super::store::sweep(w);
    }
}

/// An act comes out: the lead is kept, the act is out, and a press report
/// of a serious break at an FBS program or an NFL club is news.
pub fn lead(w: &mut World, k: u32, channel: Channel, who: Option<(Party, Part)>) {
    let day = w.today;
    w.infractions.leads.push(Lead {
        act: k,
        day,
        channel,
        teller: who.map(|x| x.0),
        part: who.map(|x| x.1),
        office: None,
    });
    w.infractions.acts[k as usize].out = Some(channel);
    if channel == Channel::Office {
        super::office::hear(w, w.infractions.leads.len() - 1);
    }
    // Your going around a school to its star, out where his school hears
    // it: from 2025 it sues (C15, on the knowers since lane IF6).
    if matches!(channel, Channel::Press | Channel::Rival) {
        crate::world::folk::backchannel::came_out(w, k);
    }
    if channel == Channel::Press
        && let Some((level, prog, text)) = report(w, &w.infractions.acts[k as usize])
    {
        let mut e = Event::new(day, level, Kind::News, Loudness::Small, text);
        if let Some(j) = prog {
            e = e.program(j);
        }
        w.calendar.post(e);
    }
}

/// A press report's words, for a willful break of the middle weight or
/// more at an FBS program or an NFL club.
fn report(w: &World, a: &Act) -> Option<(Level, Option<usize>, String)> {
    if !a.willful || book::rule(a.rule).weight == Weight::Minor {
        return None;
    }
    let (level, prog, place) = match a.at {
        Org::Program(j) if w.programs.get(j).is_some_and(|p| p.division == Division::FBS) => {
            (Level::College, Some(j), w.program_name(j).to_string())
        }
        Org::Club(t) if t < w.nfl.len() => (Level::Nfl, None, format!("the {}", w.nfl[t].name)),
        _ => return None,
    };
    let name = |p: Option<Party>| match p {
        Some(Party::Player(id)) => w.person_at(id).map(|i| w.people[i].name.clone()),
        _ => None,
    };
    let him = name(a.other).unwrap_or_else(|| "a recruit".into());
    let doer = match a.by {
        Party::Coach(c) if Some(c) == a.head => format!("{place}'s head coach"),
        Party::Coach(_) => format!("a {place} assistant"),
        Party::Donor(_) | Party::Booster(_) => format!("a {place} booster"),
        Party::Collective(_) => format!("{place}'s collective"),
        Party::Family(_) => "his family".into(),
        Party::Agent(_) => "an agent".into(),
        Party::Gm(_) => place.clone(),
        _ => format!("someone at {place}"),
    };
    let text = match a.rule {
        R::RecruitInducement if matches!(a.by, Party::Family(_)) => {
            format!("Reports: {him}'s family asked {place} for money to sign.")
        }
        R::RecruitInducement => format!("Reports: {doer} paid {him}'s family during his recruitment."),
        R::NilInducement => format!("Reports: {place}'s collective promised {him} a deal to sign."),
        R::UnclearedDeal => format!("Reports: {him} of {place} was paid outside NIL Go."),
        R::AgentBenefits => format!("Reports: an agent paid {him} and his family while he played at {place}."),
        R::Tampering => format!("Reports: {place} reached {him} before he entered the portal."),
        R::ExtraBenefit => {
            format!(
                "Reports: {} of {place} took benefits past the rules.",
                name(Some(a.by)).unwrap_or_else(|| "a player".into())
            )
        }
        R::Betting => format!(
            "Reports: {} of {place} bet on college games.",
            name(Some(a.by)).unwrap_or_else(|| "a player".into())
        ),
        R::OffCampusScouting => {
            format!("Reports: {place} sent people to future opponents' games to film their signals.")
        }
        R::NflTampering if matches!(a.other, Some(Party::Coach(_))) => {
            format!("Reports: {place} talked to their new head coach before they were allowed to.")
        }
        R::NflTampering if a.what.first().is_some_and(|x| x == super::league::UNDERCLASSMAN) => {
            format!("Reports: {place} called the family of {him} while he was off limits to NFL clubs.")
        }
        R::NflTampering if a.other.is_some() => {
            format!("Reports: {place} talked terms with {him} before they were allowed to.")
        }
        R::NflTampering => format!("Reports: {place} went after another club's man under contract."),
        R::GameIntegrity => format!(
            "Reports: {place} {}.",
            a.what.first().map_or("bent the rules on game day", |x| x.trim_end_matches('.'))
        ),
        R::CapAndContracts => format!("Reports: {place} kept pay off the cap through a side deal."),
        R::NflGambling => {
            format!(
                "Reports: {} of {place} bet against the league's policy.",
                name(Some(a.by)).unwrap_or_else(|| "a player".into())
            )
        }
        R::CapEvasion => format!("Reports: {place} paid past the cap through a side deal."),
        _ => format!("Reports: {place} broke the rules on {}.", crate::text::lower(book::rule(a.rule).name)),
    };
    Some((level, prog, text))
}

/// The acts a man knows of, by their number in the store: for the talks
/// and the interviews that ask him (IF6).
pub fn known_by(w: &World, p: Party) -> Vec<u32> {
    w.infractions.acts.numbered().filter(|(_, a)| knowers(a).iter().any(|x| x.0 == p)).map(|(k, _)| k).collect()
}

/// How a lead came out, in plain words ("the booster who paid told the
/// NCAA"), for the case and its news.
pub fn told(w: &World, l: &Lead) -> String {
    let a = &w.infractions.acts[l.act as usize];
    let body = match book::rule(a.rule).body {
        book::Body::Ncaa => "the NCAA",
        book::Body::Commission => "the College Sports Commission",
        book::Body::Association => "the state association",
        book::Body::League => "the league office",
    };
    let who = l.teller.map(|p| teller(a, p, l.part));
    if matches!(a.at, Org::Club(_)) {
        return match (l.channel, who) {
            (Channel::Office, _) => "the club reported it".into(),
            (Channel::Knower, Some(_)) if matches!(l.teller, Some(Party::Player(_))) && l.part == Some(Part::There) => {
                "a player went to the union".into()
            }
            (Channel::Knower, Some(x)) => format!("{x} told {body}"),
            (Channel::Rival, _) | (_, Some("a rival club's coach")) => "a rival club complained to the league".into(),
            (Channel::Press, Some(x)) => format!("{x} told a reporter"),
            (Channel::Press, None) => "a reporter dug it up".into(),
            (Channel::Paper, _) => paper(a.rule).into(),
            (Channel::Law, _) => "a criminal investigation turned it up".into(),
            _ => format!("{body} found it"),
        };
    }
    // A high school's compliance office is its athletic director.
    let school = matches!(a.at, Org::School(_));
    match (l.channel, who) {
        (Channel::Office, Some(x)) if school => format!("{x} told the athletic director and the school reported it"),
        (Channel::Office, None) if school => "the athletic office found it and the school reported it".into(),
        (Channel::Office, Some(x)) => format!("{x} told the compliance office and the school reported it"),
        (Channel::Office, None) => "the compliance office found it and the school reported it".into(),
        (Channel::Knower, Some(x)) => format!("{x} told {body}"),
        (Channel::Rival, _) => "a rival school reported it".into(),
        (Channel::Press, Some(x)) => format!("{x} told a reporter"),
        (Channel::Press, None) => "a reporter dug it up".into(),
        (Channel::Paper, _) => paper(a.rule).into(),
        (Channel::Law, _) => "a criminal investigation turned it up".into(),
        _ => format!("{body}'s investigators found it"),
    }
}

/// Who told, in plain words.
fn teller(a: &Act, p: Party, part: Option<Part>) -> &'static str {
    match (p, part) {
        (Party::Donor(_) | Party::Booster(_), Some(Part::Did)) => "the booster who paid",
        (Party::Donor(_) | Party::Booster(_), _) => "a booster who heard of it",
        (Party::Family(_), _) => "the player's family",
        (Party::Player(_), Some(Part::Did | Part::Gained)) => "the player himself",
        (Party::Player(_), _) => "a teammate",
        (Party::Coach(_), Some(Part::Rival)) if matches!(a.at, Org::Club(_)) => "a rival club's coach",
        (Party::Coach(c), Some(Part::Rival)) if Some(c) != a.head => "a rival school's coach",
        (Party::Coach(c), _) if Some(c) == a.head => "the head coach",
        (Party::Coach(_) | Party::Assistant(_), Some(Part::Did)) => "the coach who did it",
        (Party::Coach(_), _) => "a coach who knew",
        (Party::Agent(_), Some(Part::Gained)) => "an agent",
        (Party::Agent(_) | Party::Contact(super::Other::Agent(_)), _) if matches!(a.at, Org::Club(_)) => {
            "the player's agent"
        }
        (Party::Agent(_), _) => "an agent",
        (Party::Gm(_), _) => "the general manager",
        (Party::Aide(..), _) => "a staff member",
        _ => "someone who knew",
    }
}

/// The record that showed it.
fn paper(rule: R) -> &'static str {
    match rule {
        R::GhostTransfer => "the portal's record showed it",
        R::UnclearedDeal | R::CapEvasion => "NIL Go flagged the deal",
        R::NilInducement => "the deal's own paperwork showed it",
        R::Betting | R::NflGambling => "a betting monitor flagged it",
        R::CapAndContracts => "the league's contract review caught it",
        R::IneligiblePlayer => "the eligibility check caught it",
        R::ImpermissibleContact | R::Tampering | R::NflTampering => "the call logs showed it",
        R::ResidencyFraud => "the residency check caught it",
        R::UndueInfluence => "the review of his transfer papers caught it",
        R::InjuryReport => "the league's injury report review caught it",
        R::NflPracticeLimits => "the practice film showed it",
        R::GameIntegrity => "the league's game-day check caught it",
        R::StaffLimits | R::CountableHours => "the staff's own logs showed it",
        _ => "a record showed it",
    }
}
