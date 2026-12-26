//! Who the passer looks at first (Gen 2 decision D06: the call sets the
//! read). A pass concept carries its reads in order, and the man in the first
//! read's place is the man he looks at first. Everything that can move that
//! first look belongs to the call and is settled before the snap, where a
//! coach can read it on the card:
//!
//! - where the best receiver lines up (`SEAT_MAX`): the staff puts him in the
//!   place the play reads first, the likelier the better he is;
//! - who runs the inside route the play looks at first, the tight end or the
//!   slot receiver (`inside_chance`, `playbook::turned`);
//! - a tag on the call (`Look`): "First look: Chase", or whoever a corner
//!   covers. You put one on a call, an AI staff puts one on some of its own
//!   (`MATCHUP`), and a promise about a man's targets is kept through one.
//!
//! What the passer still decides himself is on the play's record with its
//! reason (`FirstLook::why`): a man left alone outside, a tag he drops
//! because the deep man sits on it, the hot throw against a free rusher.
//!
//! Before 26 December 2026 the snap itself put another man first in secret:
//! on 43 of 100 ordinary NFL dropbacks he looked first at somebody other than
//! the play's first read (28 for the best receiver, 13 for a weak corner's
//! man, 3 alone outside deep), and no screen said so. Sizes proposed, not
//! confirmed; the real numbers and the runs behind them are in
//! `docs/match-engine.md`, "Your call sets the passer's first look".

use super::playbook::{
    Drop, Formation, ORole, OffCall, PassConcept, Personnel, PlayKind, Route, drawn, pass_concept, reads_in, route_in,
    turned,
};
use super::roster::{Depth, GamePlayer, GameTeam};
use crate::attributes::Attr;
use crate::player::Level;
use crate::positions::Position;
use crate::rng::clamp;

/// Why a call names a first look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tag {
    /// You named him on the call.
    You,
    /// The play caller goes at a matchup he likes.
    Matchup,
    /// Your word to him on his shots or his part in the passing game.
    Word,
    /// The week's plan: the passing game runs through him.
    Plan,
}

/// The first look named on a call: one of the offense's men, or whoever a
/// defender covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Look {
    /// The man named, by player id.
    pub man: u32,
    /// He plays for the defense: the passer looks at the man he covers.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub theirs: bool,
    pub tag: Tag,
}

impl Look {
    pub fn at(man: u32, tag: Tag) -> Look {
        Look { man, theirs: false, tag }
    }
}

/// Why the passer looked first at the man he did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LookWhy {
    /// The play reads him first.
    #[default]
    Card,
    /// The call named him.
    Tag(Tag),
    /// The call named another man, whose deep route a deep man sat on: the
    /// passer went through the play.
    Covered(Tag),
    /// Left alone outside with nobody deep on his side.
    Alone,
    /// The call named another man, and the play he checked to at the line
    /// has no route for him.
    Checked(Tag),
    /// A free rusher was on him before he could read the play: the ball went
    /// at once to the man he found.
    Hot,
}

/// Who the passer looked at first on a dropback, for the play's log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FirstLook {
    /// The first man on the call's card.
    pub card: u32,
    /// The man he looked at first.
    pub man: u32,
    pub why: LookWhy,
    /// The defenders on that man when the passer left him or threw to him, up
    /// to 3 (0 open).
    #[serde(default, skip_serializing_if = "none")]
    pub on_him: u8,
    /// Which of his looks he threw to: 1 the first, 0 no throw.
    #[serde(default, skip_serializing_if = "none")]
    pub thrown: u8,
    /// The receiver the defense sent a second man to, by player id (0 none).
    #[serde(default, skip_serializing_if = "nobody")]
    pub doubled: u32,
}

fn nobody(x: &u32) -> bool {
    *x == 0
}

fn none(x: &u8) -> bool {
    *x == 0
}

impl FirstLook {
    /// He looked first at the man the call says.
    pub fn as_called(&self) -> bool {
        self.card == self.man
    }
}

/// The highest chance the best receiver on the field stands where the play
/// looks first. A better man is there more often and never always, so the
/// defense can't read the play from his place.
pub const SEAT_MAX: f64 = 0.9;

/// The chance the staff puts a receiver `gap` points better than the man the
/// depth chart has there in the place the play looks at first.
pub fn seat_chance(gap: f64) -> f64 {
    if knob("LK_SEAT", 1.0) == 0.0 {
        return 0.0;
    }
    super::scrimmage::feed_chance(gap).min(SEAT_MAX)
}

/// The chance the slot receiver, not the tight end, runs the inside route a
/// play looks at first, by how many points the better receiver he is: at
/// `INSIDE_EVEN` for two men as good, between `INSIDE_MIN` and its opposite.
const INSIDE_EVEN: f64 = 0.5;
const INSIDE_PER_POINT: f64 = 0.03;
const INSIDE_MIN: f64 = 0.1;

pub fn inside_chance(gap: f64) -> f64 {
    clamp(knob("LK_IN", INSIDE_EVEN) + knob("LK_INP", INSIDE_PER_POINT) * gap, INSIDE_MIN, 1.0 - INSIDE_MIN)
}

/// The chance a back's screen is set up for the tight end, by how many
/// points the better man after the catch he is for his kind: at `END_SCREEN`
/// for two as good, `END_SCREEN_POINT` more a point, at most half. Real NFL
/// tight ends catch 26 of 100 screens that go to one of the two (FTN
/// charting, 2022-25).
const END_SCREEN: f64 = 0.26;
const END_SCREEN_POINT: f64 = 0.01;

pub fn end_screen_chance(gap: f64) -> f64 {
    clamp(knob("LK_TES", END_SCREEN) + END_SCREEN_POINT * gap, 0.0, 0.5)
}

/// What a man does with the ball once he has caught it short: how a staff
/// picks who gets the screen.
const RUN_AFTER: &[(Attr, f64)] = &[
    (Attr::Elusiveness, 0.3),
    (Attr::BallCarrierVision, 0.2),
    (Attr::Acceleration, 0.2),
    (Attr::Balance, 0.15),
    (Attr::LegDrive, 0.15),
];

/// His edge after the catch over his position's typical starter at the level.
pub(crate) fn after_catch(level: Level, p: &GamePlayer) -> f64 {
    RUN_AFTER.iter().map(|&(a, w)| w * (p.a(a) - super::synthetic::typical_starter(level, p.position, a))).sum()
}

/// A pass whose first look can be named: a dropback or a boot with a
/// progression, not a screen, a throw off a run call, or the last heave of a
/// half.
pub fn can_name(call: &OffCall) -> bool {
    match call.kind {
        PlayKind::Pass(i) => !call.hail && !call.laterals && has_reads(pass_concept(i)),
        _ => false,
    }
}

/// The concept is read in order, not thrown to one man.
pub fn has_reads(c: &PassConcept) -> bool {
    !matches!(c.drop, Drop::Screen | Drop::Bubble) && c.reads.len() > 1
}

/// The call sends the man on this route out: a man kept in to block, or one
/// who blocks first and slips out late, can't be the first look.
pub fn sent_out(route: Route) -> bool {
    !matches!(route, Route::Block | Route::CheckRelease)
}

/// How often a play caller names a matchup on a pass of his own, for a
/// caller of the usual creativity and a man as good for his kind as the man
/// across from him; how it grows a point of edge; and what is left of it
/// against a defense that keeps two men on him.
pub const MATCHUP: f64 = 0.1;
pub const MATCHUP_EDGE: f64 = 0.05;
pub const MATCHUP_TWO_ON: f64 = 0.4;

/// A man in a sheet card's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetMan {
    /// The man who stands there most often, by player id.
    pub id: u32,
    pub route: Route,
    /// On how many calls of ten he does (10 when it is always him).
    pub of10: u8,
}

/// What a pass on your sheet looks like before the game: the men of the depth
/// chart in the order the passer looks at them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SheetCard {
    pub order: Vec<SheetMan>,
    /// Its first look can be named (`has_reads`).
    pub reads: bool,
    /// The name on the call stands: he is dressed and has a route. False on a
    /// call with no name.
    pub named: bool,
    /// He keeps his own route: the passer looks there first, then goes
    /// through the play.
    pub alert: bool,
}

/// The depth chart's men in a group's places, by role.
fn chart(depth: &Depth, p: Personnel) -> Vec<(ORole, usize)> {
    let (mut wr, mut te, mut rb) = (0, 0, 0);
    let next = |pos: Position, k: &mut usize| {
        let i = depth.list(pos).get(*k).copied();
        *k += 1;
        i
    };
    p.roles()
        .iter()
        .filter_map(|&r| {
            let i = match r {
                ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3 => next(Position::WR, &mut wr),
                ORole::TE | ORole::TE2 | ORole::TE3 => next(Position::TE, &mut te),
                ORole::RB | ORole::FB => next(Position::RB, &mut rb),
                _ => None,
            };
            i.map(|i| (r, i))
        })
        .collect()
}

/// The card of a pass on your sheet, from the depth chart alone, with the
/// chances the snap draws on (`seat_chance`, `inside_chance`). None for a run
/// and a group with nobody to throw to.
pub fn sheet_card(
    team: &GameTeam,
    depth: &Depth,
    level: Level,
    f: &Formation,
    i: usize,
    look: Option<Look>,
) -> Option<SheetCard> {
    let c = pass_concept(i);
    let p = f.personnel;
    let ps = &team.players;
    let refs = super::scrimmage::feed_refs(team.league.as_deref());
    let hands = |k: usize| super::scrimmage::receiving_read(level, &ps[k], refs);
    let mut men = chart(depth, p);
    let wide = |r: ORole| matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3);
    let tight = |r: ORole| matches!(r, ORole::TE | ORole::TE2 | ORole::TE3);
    let at = |men: &[(ORole, usize)], r: ORole| men.iter().position(|x| x.0 == r);
    let list = |men: &[(ORole, usize)], inside: bool| -> Vec<(ORole, SheetMan)> {
        let c = drawn(i, inside);
        reads_in(c, f)
            .iter()
            .filter_map(|&r| at(men, r).map(|k| (r, men[k].1)))
            .map(|(r, k)| (r, SheetMan { id: ps[k].id, route: route_in(c, f, r), of10: 10 }))
            .collect()
    };
    let mut card = SheetCard { reads: has_reads(c), ..SheetCard::default() };
    if !card.reads {
        // The back's screen is the tight end's on the calls that send him out
        // for it (`end_screen_chance`); the play names its man, or both.
        let end = match (at(&men, ORole::TE), at(&men, ORole::RB)) {
            (Some(t), Some(b)) if turned(i).is_some() => {
                end_screen_chance(after_catch(level, &ps[men[t].1]) - after_catch(level, &ps[men[b].1]))
            }
            _ => 0.0,
        };
        let to = |inside: bool, p: f64| {
            let m = list(&men, inside).into_iter().next().map(|x| x.1);
            let of10 = (10.0 * p).round() as u8;
            m.filter(|_| of10 > 0).map(|m| SheetMan { of10, ..m })
        };
        card.order = [to(false, 1.0 - end), to(true, end)].into_iter().flatten().collect();
        return (!card.order.is_empty()).then_some(card);
    }
    let both = turned(i).is_some() && at(&men, ORole::Slot).is_some() && at(&men, ORole::TE).is_some();
    let on =
        |men: &[(ORole, usize)]| look.filter(|l| !l.theirs).and_then(|l| men.iter().position(|x| ps[x.1].id == l.man));
    // A named man off the group's chart comes in for the last of his kind.
    if let Some(l) = look.filter(|l| !l.theirs)
        && on(&men).is_none()
        && let Some(k) = ps.iter().position(|x| x.id == l.man)
    {
        let kind = |r: ORole| match ps[k].position {
            Position::WR => wide(r),
            Position::TE => tight(r),
            Position::RB => r == ORole::RB,
            _ => false,
        };
        if let Some(x) = men.iter_mut().rev().find(|x| kind(x.0)) {
            x.1 = k;
        }
    }
    let first = |men: &[(ORole, usize)], inside: bool| {
        reads_in(drawn(i, inside), f).iter().copied().find(|&r| at(men, r).is_some())
    };
    let trade = |men: &mut Vec<(ORole, usize)>, a: usize, r: ORole| {
        if let Some(b) = at(men, r) {
            let t = men[a].1;
            men[a].1 = men[b].1;
            men[b].1 = t;
        }
    };
    if let Some(a) = on(&men) {
        let role = men[a].0;
        let seat = [false, true].into_iter().filter(|&t| !t || both).find_map(|t| {
            let to = first(&men, t)?;
            (to == role || wide(to) && wide(role) || tight(to) && tight(role)).then_some((t, to))
        });
        if let Some((t, to)) = seat {
            trade(&mut men, a, to);
            card.named = true;
            card.order = list(&men, t).into_iter().map(|x| x.1).collect();
            return Some(card);
        }
        let route = route_in(c, f, role);
        if sent_out(route) {
            (card.named, card.alert) = (true, true);
            let id = ps[men[a].1].id;
            card.order = vec![SheetMan { id, route, of10: 10 }];
            card.order.extend(list(&men, false).into_iter().map(|x| x.1).filter(|m| m.id != id));
            return Some(card);
        }
    }
    let q = match (at(&men, ORole::Slot), at(&men, ORole::TE)) {
        (Some(s), Some(t)) if both => inside_chance(hands(men[s].1) - hands(men[t].1)),
        _ => 0.0,
    };
    let inside = q >= 0.5;
    let to = first(&men, inside)?;
    let mut share = if inside { q } else { 1.0 - q };
    if wide(to)
        && let Some(a) = at(&men, to)
    {
        let best = (0..men.len())
            .filter(|&k| wide(men[k].0))
            .fold(a, |b, k| if hands(men[k].1) > hands(men[b].1) { k } else { b });
        if best != a {
            let p = seat_chance(hands(men[best].1) - hands(men[a].1));
            if p >= 0.5 {
                trade(&mut men, best, to);
                share *= p;
            } else {
                share *= 1.0 - p;
            }
        }
    }
    card.named = look.is_some_and(|l| l.theirs);
    card.order = list(&men, inside).into_iter().map(|x| x.1).collect();
    if let Some(m) = card.order.first_mut() {
        m.of10 = (10.0 * share).round().clamp(1.0, 10.0) as u8;
    }
    (!card.order.is_empty()).then_some(card)
}

/// TEMPORARY sizing knobs.
pub fn knob(name: &'static str, d: f64) -> f64 {
    static M: std::sync::OnceLock<std::collections::HashMap<String, f64>> = std::sync::OnceLock::new();
    let m = M.get_or_init(|| {
        std::env::vars().filter(|x| x.0.starts_with("LK_")).filter_map(|(k, v)| Some((k, v.parse().ok()?))).collect()
    });
    m.get(name).copied().unwrap_or(d)
}
