//! Live talks v3, lane N5a: recruiting (`docs/design/live-talks-persona.md`,
//! sections 6.3 to 6.5). Your home visits, calls, messages, his family's
//! call, the official visit's sit-down and a transfer's call and visit play
//! as v3 talks: the ear reads your line, the game decides, the voice
//! answers as him (or as whoever decides for him).
//!
//! What a typed line does in a recruit's talk, all by the game's own rules:
//!
//! - **Your points land on your case** (`case.rs`), never on a mood: a hit
//!   on one of his wants makes your best point in its group, a hit on a
//!   point makes that point, each sized by the chips' own formula
//!   (`case::lands`, `pitch::typed_point`). One point an exchange, as the
//!   chips make them, and no more points than the talk has exchanges
//!   (`cap`). Wording never beats the best chip (lane 9's rule).
//! - **His trust in you** falls on a jab (an insult, a threat, a sting to
//!   his family) and rises only on honesty that costs you (talk arguments
//!   item 8, `honest`): a hard truth the world backs about his role or your
//!   program, or refusing a promise you can't back, a little, once a kind a
//!   year, as the chip's "be straight" does. A hard truth is that chip in
//!   words (`How::Straight`): no pull, no trust lost, and he believes your
//!   promises more.
//! - **Questions** are lane N1's (what he knows and how he tells it); claims
//!   are lane 10's checks, with lane 10's costs when he catches you.
//! - **A promise** counts the moment you say it (question 4): the chip's
//!   promise (`pledge::make`, a transfer's `portal::promise`).
//! - **Offers** are lane N3's (`Deals`, against his best other school); a
//!   yes or a "let me talk to my mom" waits on your confirm, and confirmed
//!   it is made real on the recruiting desk (`real`).
//! - **Asking him to commit** runs the desk's own commitment rule
//!   (`college::board_check`, a transfer's `portal::check`): he says yes
//!   only when he would commit to you today.
//! - **An invitation to visit** gets his answer as he hears it, by the
//!   desk's own rule (`college::visit_reply`), and the voice says that
//!   answer. A yes waits on your confirm, and the desk then sets the visit
//!   on that date with his word kept (`college::take_visit`). A no from a
//!   recruit firm with another school comes with your staff's read of what
//!   might unsettle him (`case::unsettle`).
//! - **The family's answer on its day** (`day`): weighed again with their
//!   say, made real on a yes, and either way a line in your inbox.
//!
//! Every size here is Claude's (proposed, not confirmed).

use super::super::Them;
use super::super::deals::{self, Agreement};
use super::super::ear::{Act, HisAsk, Hit, How, Item, Landing, Reading, Sized, Turn};
use super::super::makeup;
use super::super::room::{Channel, Place, Present, Room, Seat};
use super::super::stores;
use super::super::terms::{Counter, Give, Offer, Request, Valuing, Weighed};
use super::super::wants::{Want, WantKind, Willing};
use super::store::Open;
use super::{DEALS, hits};
use crate::calendar::date_text;
use crate::calendar::{Date, Loudness};
use crate::same::Same;
use crate::world::World;
use crate::world::background::Decider;
use crate::world::folk::claims::{self, Group, Stated, truth::STANDING};
use crate::world::folk::doubt::{self, Said};
use crate::world::folk::pitch::{self, Typed, With};
use crate::world::folk::promise::Hearer;
use crate::world::folk::pulls::{Ev, Where};
use crate::world::folk::scene::{Kind as SceneKind, PromiseRead, Scene};
use crate::world::folk::{self as folk, case, pledge};
use crate::world::front_office::{self, college::VisitKind};

/// The recruit's talks that play as v3.
pub const KINDS: [SceneKind; 7] = [
    SceneKind::HomeVisit,
    SceneKind::OfficialTalk,
    SceneKind::RecruitCall,
    SceneKind::RecruitMessage,
    SceneKind::FamilyCall,
    SceneKind::PortalCall,
    SceneKind::PortalVisit,
];

/// A flattering line sells at this share of the point it flatters.
/// Proposed, not confirmed.
pub const FLATTER: f32 = 0.5;
/// The most one line can cost his trust in you (the worst chip in a
/// recruit's talk is a caught oversell, lane 10). Proposed, not confirmed.
pub const TRUST_FLOOR: f32 = -0.04;
/// The most points his card lists that you could still make. Proposed, not
/// confirmed.
pub const MAX_POINTS: usize = 8;
/// A line landed with him when its point moved your case at least this
/// share of what your best point could right now (agreed by Cain
/// 2026-11-17, the landing read).
pub const LANDED_SHARE: f32 = 0.5;
/// Less than this on your case, either way, is no move at all.
pub(super) const MOVED: f32 = 1e-5;

/// How much a fair hard truth or a question you left unanswered costs a
/// recruit's trust when your program is a clear step above every school
/// that has offered him, or nobody has (`pitch::Reach::Step`): a kid with
/// no offers hears an SEC coach's honest read of his game as interest, not
/// a slight (Cain 2026-11-22: "Your athleticism is great but your accuracy
/// is lacking", said to a quarterback with no offers, "didn't land").
/// Proposed, not confirmed.
pub const EAGER_EAR: f32 = 0.5;

/// What his leverage does to a fair hard truth's cost (a sting, a dodge):
/// `EAGER_EAR` a step below you, else in full. An insult or a threat hurts
/// whoever says it.
pub fn eager(w: &World, x: &With) -> f32 {
    if pitch::reach(w, x.i, x.j, x.transfer) == pitch::Reach::Step { EAGER_EAR } else { 1.0 }
}

/// The wants a man names when he tells you what he wants
/// (`knowing::wants_known`: three for himself, his family or his agent).
const TOLD_WANTS: usize = 3;

/// Whether a scene is a recruit's talk.
pub fn is_recruit(k: SceneKind) -> bool {
    KINDS.contains(&k)
}

/// Who the talk is with, if it's a recruit's talk.
pub fn with(w: &World, s: &Scene) -> Option<With> {
    if !is_recruit(s.kind) {
        return None;
    }
    pitch::with(w, s)
}

/// Whether he decides for himself.
fn decides_himself(w: &World, x: &With) -> bool {
    x.transfer || w.people[x.i].family.decider == Decider::Himself
}

/// Who answers for him: his decider (family slot 0), or a parent when he
/// decides himself.
pub fn family_voice(w: &World, x: &With) -> (Them, Seat) {
    if decides_himself(w, x) { (Them::Kin(x.id, 1), Seat::Family) } else { (Them::Kin(x.id, 0), Seat::Decider) }
}

/// The room (5.5, 5.6): a living room with whoever decides for him, your
/// office at the end of an official visit with the family, a call or a
/// text with him, his family's call through the one who called, a
/// transfer on his own.
pub fn room(w: &World, s: &Scene) -> Option<Room> {
    let x = with(w, s)?;
    let him = Present { who: Them::Player(x.id), seat: Seat::Across, speaks: true };
    let (fam, seat) = family_voice(w, &x);
    let family = Present { who: fam, seat, speaks: true };
    let with_family = !decides_himself(w, &x);
    let (channel, present) = match (s.kind, x.at) {
        // Whoever called is the one on the line (talk arguments, fixed along
        // the way 4): a kid who decides for himself made the call, so the
        // opening and every reply are his, under his name. Before, the
        // opening came under his name and the replies under "his family".
        (SceneKind::FamilyCall, _) if !with_family => (Channel::Phone, vec![him]),
        (SceneKind::FamilyCall, _) => (Channel::Through(fam), vec![him, family]),
        (_, Where::Message) => (Channel::Text, vec![him]),
        (_, Where::Call) => (Channel::Phone, vec![him]),
        (_, Where::Home) if with_family => (Channel::InPerson(Place::Home), vec![him, family]),
        (_, Where::Home) => (Channel::InPerson(Place::Home), vec![him]),
        (_, _) if with_family => (Channel::InPerson(Place::Office), vec![him, family]),
        _ => (Channel::InPerson(Place::Office), vec![him]),
    };
    Some(Room { channel, present })
}

/// The case group a want of his is about.
pub fn group_of(k: WantKind) -> Option<Group> {
    Some(match k {
        WantKind::Role | WantKind::Security => Group::PlayingTime,
        WantKind::Money => Group::Money,
        WantKind::Academics => Group::School,
        WantKind::Place | WantKind::Family => Group::Home,
        WantKind::Friends | WantKind::Loyalty => Group::People,
        WantKind::Development | WantKind::Career => Group::League,
        WantKind::Winning | WantKind::Name => Group::Winning,
        _ => return None,
    })
}

/// His card (5.2): his wants (his decider's with his own), the points you
/// could still make to him in this talk in your chips' words, his pride,
/// your promise to him, his family, and what he told you before.
pub fn items(w: &World, s: &Scene, wants: &[Want]) -> Option<Vec<(Item, String)>> {
    let x = with(w, s)?;
    let mut out = Vec::new();
    for (k, v) in wants.iter().enumerate() {
        out.push((Item::Want(k as u8), format!("what he wants: {}", super::items::want_words(v.kind))));
    }
    let cares = pitch::typed_cares(w, s).unwrap_or([1.0; 7]);
    let mut pts = pitch::typed_points(w, s);
    pts.sort_by(|a, b| {
        let c = |k: &claims::Kind| k.group().map_or(0.0, |g| cares[g as usize]);
        c(b).same_cmp(&c(a)).then(a.cmp(b))
    });
    for k in pts.into_iter().take(MAX_POINTS) {
        let Some(g) = k.group() else { continue };
        let words = pitch::typed_point_words(w, s, k).unwrap_or_default();
        out.push((
            Item::Point(k.key().to_string()),
            format!("what you can tell him ({}): {}", g.name(), folk::plain(&words)),
        ));
    }
    out.push((Item::Pride, "his pride".into()));
    if let Some(p) = promise_words(w, &x) {
        out.push((Item::HisWord, format!("your promise to him: {p}")));
    }
    out.push((Item::Family, "his family".into()));
    Some(out)
}

/// Your promise to him in words, if you made one.
fn promise_words(w: &World, x: &With) -> Option<String> {
    if x.transfer {
        return front_office::portal::promised(w, x.id)
            .map(|(k, _)| if k == 0 { "a starting job".into() } else { "a real role".into() });
    }
    let pos = w.people[x.i].player.position;
    pledge::on_case(w, x.i, x.j).map(|k| k.words(pos))
}

/// The point a hit makes, if any: a point on his card, or your best point
/// in the group of the want, or his family's (close to home).
pub(super) fn target(w: &World, s: &Scene, item: &Item, wants: &[Want]) -> Option<Typed> {
    match item {
        Item::Point(key) => pitch::typed_point(w, s, claims::Kind::from_key(key), None),
        Item::Want(k) => pitch::typed_point(w, s, None, group_of(wants.get(*k as usize)?.kind)),
        Item::Family => pitch::typed_point(w, s, None, Some(Group::Home)),
        _ => None,
    }
}

/// The group a hit is about, when it has one.
pub(super) fn group_for(item: &Item, wants: &[Want]) -> Option<Group> {
    match item {
        Item::Point(key) => claims::Kind::from_key(key).and_then(|k| k.group()),
        Item::Want(k) => wants.get(*k as usize).and_then(|x| group_of(x.kind)),
        Item::Family => Some(Group::Home),
        _ => None,
    }
}

/// Whether a person in the room hears for his case: him, or his family.
pub(super) fn on_case(x: &With, who: Them) -> bool {
    matches!(who, Them::Player(id) | Them::Kin(id, _) if id == x.id)
}

/// One hit, sized for a recruit (question 1): the case pull it makes
/// (carried in `Sized.mood`: a recruit has no mood toward you) and what it
/// costs his trust in you. None when it names nothing real for him.
pub fn size(w: &World, s: &Scene, h: &super::super::ear::Hit, wants: &[Want], open: &Open) -> Option<Sized> {
    let x = with(w, s)?;
    if !on_case(&x, h.on) {
        return None;
    }
    let fade = hits::AGAIN_IN_TALK.same_powi(open.times(h) as i32);
    let ear = 0.6 + 0.8 * makeup::trust(w, h.on) as f32;
    let floor = case::POINT_RANGE.0 * x.scale;
    let pt = target(w, s, &h.item, wants);
    // A jab at him or his people lands on his trust beside the argument,
    // never as a point on a want (talk arguments item 4): a sting to his
    // family was filed under close to home. A line about home itself (a
    // hit on his want) is still a home point.
    let grouped = group_for(&h.item, wants).is_some() && h.item != Item::Family;
    let ego = super::z(w, Them::Player(x.id), crate::player::Trait::Ego).max(0.0);
    let temper = super::z(w, Them::Player(x.id), crate::player::Trait::Temper).max(0.0);
    let (trust, lean) = match h.how {
        // A stake reads as reassurance on the recruiting desk, which
        // prices its own pitch (`pitch`).
        How::Reassured | How::Respected | How::Staked => (0.0, pt.map_or(0.0, |p| p.lean)),
        How::Flattered => (0.0, pt.map_or(0.0, |p| FLATTER * p.lean)),
        // A doubt about his people is a jab (item 4).
        How::Doubted if h.item == Item::Family => (-0.02 * ear * eager(w, &x), 0.0),
        // A doubt on his things is a question (lane LV3); a straight answer
        // (`honest::read`) makes no pull and costs no trust.
        How::Doubted | How::Pressed | How::Straight => (0.0, 0.0),
        // A line's purpose (`purpose::recast`) on a recruit: a rally, the
        // bar or belief in him is half a pitch on what it touched; a dare,
        // honest gloom or banter pulls nothing and costs nothing.
        How::Rallied | How::Believed | How::Standard => (0.0, pt.map_or(0.0, |p| 0.5 * p.lean)),
        How::Dared | How::Candid | How::Teased => (0.0, 0.0),
        How::Stung => (-0.02 * ear * eager(w, &x), if grouped { 0.5 * floor } else { 0.0 }),
        How::Insulted => (-(0.07 + 0.04 * ego) * ear, if grouped { floor } else { 0.0 }),
        How::Threatened => (-(0.05 + 0.03 * temper) * ear, if grouped { floor } else { 0.0 }),
    };
    // A fair hard truth (`leverage::judge`) costs nothing and is kept, so
    // "Heard as" says it hit home (leverage lane LV3).
    if trust == 0.0 && lean == 0.0 && !matches!(h.how, How::Doubted | How::Pressed | How::Straight) {
        return None;
    }
    Some(Sized { hit: h.clone(), trust: trust * fade, mood: lean * fade, faded: fade < 1.0 })
}

/// The hit `hits::dodged` adds for a question you left unanswered.
fn dodge(h: &Sized) -> bool {
    h.hit.item == Item::HisWord && h.hit.how == How::Doubted && h.trust < 0.0
}

/// Whether a hit is on something your case can make a point of: a point,
/// one of his wants, his family.
fn on_point(item: &Item) -> bool {
    matches!(item, Item::Point(_) | Item::Want(_) | Item::Family)
}

/// Holds a line inside the chips' caps: one point an exchange (the best
/// positive pull, else the worst), none once the talk's exchanges are
/// used, and each person's trust no lower than `TRUST_FLOOR`. Only a point
/// pulls: how you said it (your manner, `Item::Manner`) lands on his trust
/// beside the point, never in its place. Before, a caring manner's lift
/// was weighed against the point as if it were a pull, won, and left no
/// point to land (the landing read, agreed by Cain 2026-11-17).
pub fn cap(w: &World, s: &Scene, hits: &mut [Sized]) {
    // A question you left unanswered (`hits::dodged`, sized for anyone):
    // his leverage reads it as it reads a sting.
    if let Some(x) = with(w, s) {
        let k = eager(w, &x);
        for h in hits.iter_mut().filter(|h| on_case(&x, h.hit.on) && dodge(h)) {
            h.trust *= k;
        }
    }
    let left = pitch::exchanges_left(w, s);
    for h in hits.iter_mut().filter(|h| !on_point(&h.hit.item)) {
        h.mood = 0.0;
    }
    let best = (0..hits.len()).filter(|&k| hits[k].mood > 0.0).max_by(|&a, &b| hits[a].mood.same_cmp(&hits[b].mood));
    let worst = (0..hits.len()).filter(|&k| hits[k].mood < 0.0).min_by(|&a, &b| hits[a].mood.same_cmp(&hits[b].mood));
    let keep = best.or(worst);
    for (k, h) in hits.iter_mut().enumerate() {
        if left == 0 || Some(k) != keep {
            h.mood = 0.0;
        }
    }
    let mut people: Vec<Them> = hits.iter().map(|h| h.hit.on).collect();
    people.dedup();
    for p in people {
        let sum: f32 = hits.iter().filter(|h| h.hit.on == p).map(|h| h.trust).sum();
        if sum < TRUST_FLOOR {
            let k = TRUST_FLOOR / sum;
            for h in hits.iter_mut().filter(|h| h.hit.on == p) {
                h.trust *= k;
            }
        }
    }
}

/// The point a line makes on your case after `cap`, and the pull it lands
/// at (never over the chip's own size): what `apply` lands and the landing
/// read measures.
fn kept(w: &World, s: &Scene, hits: &[Sized], wants: &[Want]) -> Option<(Typed, f32)> {
    let h = hits.iter().find(|h| h.mood != 0.0)?;
    let p = target(w, s, &h.hit.item, wants)?;
    let lean = if h.mood > 0.0 { h.mood.min(p.lean.max(0.0)) } else { h.mood };
    Some((p, lean))
}

/// The straight answer a line gives when it makes no point (the chip's "be
/// straight"): a hard truth the world backs on something in a group
/// (`honest::read` reads it, `How::Straight`), with exchanges left. The
/// group, and the point when the line named one. Before lane WA3 any doubt
/// on his things was one, backed or not, and a sting never was.
fn straight(w: &World, s: &Scene, hits: &[Sized], wants: &[Want]) -> Option<(Group, Option<claims::Kind>)> {
    let h = hits.iter().find(|h| h.hit.how == How::Straight)?;
    let g = group_for(&h.hit.item, wants)?;
    if pitch::exchanges_left(w, s) == 0 {
        return None;
    }
    let kind = match &h.hit.item {
        Item::Point(key) => claims::Kind::from_key(key),
        _ => None,
    };
    Some((g, kind))
}

/// Whether you have something that backs what a hit named, made in this
/// talk already or not.
fn backed(w: &World, s: &Scene, item: &Item, wants: &[Want]) -> bool {
    match item {
        Item::Point(key) => pitch::typed_backed(w, s, claims::Kind::from_key(key), None),
        _ => pitch::typed_backed(w, s, None, group_for(item, wants)),
    }
}

/// The most a point you can make to him could move your case right now,
/// said in full: the landing read's yardstick. Only a point a line can
/// make counts: each point his card lists, and the best point in the
/// group of each want of his or of his family (`target`). A point the card
/// leaves off can't be named, so it sets no bar.
pub fn best_now(w: &World, s: &Scene, wants: &[Want]) -> f32 {
    if pitch::exchanges_left(w, s) == 0 {
        return 0.0;
    }
    items(w, s, wants)
        .unwrap_or_default()
        .iter()
        .filter_map(|(item, _)| target(w, s, item, wants))
        .map(|p| pitch::typed_moves(w, s, &p, p.lean))
        .fold(0.0, f32::max)
}

/// A recruit's line read on your case, in the case's own size (the landing
/// read, agreed by Cain 2026-11-17). It landed when its point moved your
/// case at least `LANDED_SHARE` of what your best point could right now
/// (`best_now`), and helped a little when it moved it less. It didn't land
/// when it cost his trust past a player's lower bar (`hits::PLAYER_BARS`)
/// or cost your case, and cost you a little when it cost his trust less.
/// A line that named a point and moved nothing says when the talk's
/// exchanges are spent or nothing of yours backs it; said again in the
/// same talk, it moved nothing; a fresh point his case already holds as
/// well or better is covered. With no point, a straight answer or a warm
/// word that lifts his trust helps a little; a line with no warm word that
/// moved nothing and cost next to nothing gets no landing words. Read in
/// `turn` after `cap`, before anything lands.
pub fn landing(w: &World, s: &Scene, room: &Room, reading: &Reading, hits: &[Sized], wants: &[Want]) -> Landing {
    let Some(x) = with(w, s) else { return Landing::Untouched };
    let here = |who: Them| on_case(&x, who) && room.present.iter().any(|p| p.who == who);
    // What the line put to him as a point: warm words or flattery on
    // something your case can make a point of.
    let warm =
        |how: How| matches!(how, How::Reassured | How::Respected | How::Staked | How::Flattered) || how.lifting();
    let named: Vec<&Hit> = reading.hits.iter().filter(|h| here(h.on) && on_point(&h.item) && warm(h.how)).collect();
    let mine: Vec<&Sized> = hits.iter().filter(|h| on_case(&x, h.hit.on)).collect();
    // Nothing on him or his family touched nothing of his, and nor does
    // how you said it alone (a greeting said warmly, Cain 2026-11-18). A
    // hit the game sizes as nothing (a warm word on his pride: only how you
    // said it reaches his trust) still touched him, and moved nothing.
    if !mine.iter().any(|h| h.hit.item != Item::Manner) && !reading.hits.iter().any(|h| here(h.on)) {
        return Landing::Untouched;
    }
    let trust: f32 = mine.iter().map(|h| h.trust).sum();
    let moved = kept(w, s, hits, wants).map_or(0.0, |(p, lean)| pitch::typed_moves(w, s, &p, lean));
    let (up, down) = hits::PLAYER_BARS;
    let small = hits::SMALL * up;
    if trust < down || moved < -MOVED {
        return Landing::Missed;
    }
    if moved > MOVED {
        return if moved >= LANDED_SHARE * best_now(w, s, wants) { Landing::Landed } else { Landing::Little };
    }
    if trust < -small {
        return Landing::Cost;
    }
    // A hard truth his own standing backs: he can't argue it (leverage
    // lane LV3).
    if mine.iter().any(|h| h.hit.how == How::Pressed) {
        return Landing::Home;
    }
    if straight(w, s, hits, wants).is_some() {
        return Landing::Little;
    }
    if !named.is_empty() {
        if pitch::exchanges_left(w, s) == 0 {
            return Landing::Spent;
        }
        if !named.iter().any(|h| backed(w, s, &h.item, wants)) {
            return Landing::Unbacked;
        }
    }
    if trust > small {
        return Landing::Little;
    }
    // A fresh point that moved nothing: his case already holds as much.
    let fresh = mine.iter().any(|h| h.mood > 0.0 && !h.faded);
    if fresh && kept(w, s, hits, wants).is_some() {
        return Landing::Covered;
    }
    // "It didn't move him" is for a line that tried to: a warm word on
    // something of his. A hard question or a criticism he's heard already
    // that cost next to nothing is a question, with no landing words (Cain
    // 2026-11-22: "You don't see your accuracy as a problem?" read "it
    // didn't move him").
    if !reading.hits.iter().any(|h| here(h.on) && warm(h.how)) {
        return Landing::Untouched;
    }
    Landing::Nothing
}

/// What the voice may say about the talk's points (after `cap`): only that
/// his case is heard for today once the talk's exchanges are spent. How he
/// takes a point is the weighing's (`weigh::words`), in his terms with its
/// reason: before, the voice was handed stock lines ("That doesn't matter
/// much to me", "That's exactly what I'm looking for") and said them even
/// when they didn't fit (talk arguments item 5).
pub fn released(w: &World, s: &Scene, hits: &[Sized]) -> Vec<String> {
    let mut out = Vec::new();
    if pitch::exchanges_left(w, s) == 0
        && hits.iter().any(|h| matches!(h.hit.how, How::Reassured | How::Respected | How::Staked))
    {
        out.push("He has heard your case for today.".into());
    }
    out
}

/// A claim about where he'll stand is a promise about what he'll see
/// (lane 10's rule): a first place or ahead of a named player is a start,
/// anything else a role.
pub fn standing_promise(x: &With, facts: &[Stated]) -> Option<PromiseRead> {
    let f =
        facts.iter().find(|f| STANDING.contains(&f.kind.as_str()) && (f.about.is_none() || f.about == Some(x.id)))?;
    let v = f.value.to_lowercase();
    let first = ["start", "1st", "first", "the ones", "number one", "no. 1", "day one"].iter().any(|k| v.contains(k));
    let kind = if f.kind == "depth_rank" && first || f.kind == "ahead_of_him" { "start" } else { "role" };
    Some(PromiseRead { kind: kind.into(), claim: Some(f.clone()), ..PromiseRead::default() })
}

/// The belief past which his reason is what made him believe you, and
/// under which it is what holds him back (the words only; the promise's
/// size is the promise layer's). How likely it looks holds him back only
/// under `promise::FAR_FETCHED`, where it starts to cost belief. Proposed,
/// not confirmed.
const DOUBT_PARTS: (f64, f64, f64, f64) = (0.6, 0.5, crate::world::folk::promise::FAR_FETCHED, 0.95);

/// How he takes a promise as you make it, in his terms with its reason,
/// for the voice (talk arguments item 5): before, the voice was handed
/// "I've heard promises before. I'm not sure I believe yours." and said it
/// almost word for word (Andreas Jones's family call, 2026-12-06).
/// `son`: his family hears it for him, so the promise is to their son
/// (lane WA2).
pub fn promise_weighed(w: &World, s: &Scene, p: &PromiseRead, son: bool) -> String {
    let to = if son { "him" } else { "you" };
    // One he can't make now is said for what it is (the repeat on Hayden
    // Sowder II's transfer call, 2026-12-12): before, the voice heard "he
    // has made one already, or his offer isn't out" for all of them.
    match pitch::promise_blocked(w, s, &p.kind) {
        None => {}
        Some(pitch::NoPromise::Held { same: true, what }) => {
            let what = his_terms(&what, son);
            let take = held_take(w, s, p, son);
            return format!(
                "The coach promised {to} {what} again: he made {to} that promise already, and saying it twice adds nothing to it. React to hearing it again as a person would{take}"
            );
        }
        Some(pitch::NoPromise::Held { same: false, what }) => {
            let what = his_terms(&what, son);
            return format!(
                "The coach promised {to} something more, on top of the promise he already made {to} ({what}): only that first promise is on the file, so this one is talk"
            );
        }
        Some(pitch::NoPromise::NoOffer) => {
            return format!(
                "The coach promised {to} something, but his offer isn't out to {to} yet: until it is, a promise is only talk"
            );
        }
        Some(pitch::NoPromise::Message) => {
            return format!(
                "The coach promised {to} something by message: a promise counts when he says it in a talk or a call, so this one is talk"
            );
        }
    }
    match taken(w, s, p, son) {
        Some((what, verdict)) => format!("The coach promised {to} {what}. {verdict}"),
        None if p.kind == "usage" && p.usage.is_some() => {
            format!("The coach told {to} how he'd use {}: you take it in", if son { "him" } else { "you" })
        }
        None => format!("The coach promised {to} something this talk can't hold him to: it counts for nothing"),
    }
}

/// A promise of his kind as he'd take it today, in his terms ("your first
/// season") with his verdict and its reason: None for one this talk can't
/// hold you to.
fn taken(w: &World, s: &Scene, p: &PromiseRead, son: bool) -> Option<(String, String)> {
    let x = with(w, s)?;
    let pos = pitch::promised_spot(w, x.i, p);
    let yours = |k: pledge::Kind| match k {
        pledge::Kind::Usage if son => "how he'd use him".to_string(),
        pledge::Kind::Usage => "how he'd use you".to_string(),
        _ if son => k.words(pos),
        _ => k.words(pos).replace("his ", "your ").replace("he'd", "you'd"),
    };
    if let Some((k, parts)) = pitch::promise_parts(w, s, &p.kind) {
        // A transfer hears a starting job or a real role with you, not his
        // first season's.
        let what = match (x.transfer, k) {
            (true, pledge::Kind::Start) => "a starting job".to_string(),
            (true, _) => "a real role".to_string(),
            _ => yours(k),
        };
        let (spot, his) = if son { ("his spot", "he") } else { ("your spot", "you") };
        // The odds as he reads them: a transfer's from his play last
        // season against the starter he'd have to beat (`portal_place`,
        // both public), a high school recruit's from the room he can see.
        let likely_no = if x.transfer {
            format!(
                "from how {his} and the starters at {spot} played last season, {his} would have to beat a man who played better"
            )
        } else {
            format!("from what you can see of the room at {spot}, it doesn't look likely")
        };
        let (trust, record, likely, _) = DOUBT_PARTS;
        if parts.belief() >= pledge::BELIEVES {
            let why = if parts.trust >= trust {
                "you trust him".to_string()
            } else if parts.record > record {
                "his staff has a name for keeping its word".to_string()
            } else if parts.likely >= likely && x.transfer {
                format!("it fits how {his} played last season against the starters at {spot}")
            } else if parts.likely >= likely {
                format!("it fits what you can see of the room at {spot}")
            } else {
                "it's what you wanted to hear".to_string()
            };
            return Some((what, format!("You believe him: {why}")));
        }
        // What holds him back most (`doubt::holds_back`); with nothing short,
        // it's only his word so far.
        let h = Hearer::Out(x.j, x.ear);
        let why = doubt::why(w, x.i, h, &parts, &likely_no, if son { Said::Family } else { Said::You })
            .unwrap_or_else(|| "you haven't seen him keep a promise yet".into());
        return Some((what, format!("You don't fully believe it yet: {why}")));
    }
    let what = if matches!(p.kind.as_str(), "start" | "ahead_of") { "a starting job" } else { "a real role" };
    let b = pitch::promise_belief(w, s, &p.kind)?;
    Some((
        what.to_string(),
        if b >= pledge::BELIEVES {
            "You believe him".to_string()
        } else {
            "You don't fully believe it yet: you haven't seen him keep a promise yet".to_string()
        },
    ))
}

/// A promise on his file, in the coach's words ("a start in his first
/// season"), as the one who hears it would say it.
fn his_terms(what: &str, son: bool) -> String {
    if let Some(rest) = what.strip_prefix("how you'd use him") {
        return format!("how he'd use {}{rest}", if son { "him" } else { "you" });
    }
    if son { what.to_string() } else { what.replace("his ", "your ").replace("he'd", "you'd") }
}

/// How he takes the promise he already holds, said again: his verdict on
/// it today, for the voice.
fn held_take(w: &World, s: &Scene, p: &PromiseRead, son: bool) -> String {
    taken(w, s, p, son).map_or_else(String::new, |(_, v)| format!(". On the promise itself: {v}"))
}

/// Whether a promise said to a recruit is one this talk makes (`apply`
/// makes it through `pitch::promise_typed`): your offer is out, his case
/// holds none, and it is a kind the desk can hold you to.
pub fn promise_counts(w: &World, s: &Scene, p: &PromiseRead) -> bool {
    pitch::can_promise_now(w, s)
        && (pitch::promise_belief(w, s, &p.kind).is_some() || (p.kind == "usage" && p.usage.is_some()))
}

/// Whether a line says again the promise he holds from you (a standing
/// claim that matches it counts as one).
pub fn repeats(w: &World, s: &Scene, p: &PromiseRead) -> bool {
    matches!(pitch::promise_blocked(w, s, &p.kind), Some(pitch::NoPromise::Held { same: true, .. }))
}

/// A promise this talk can't make, for "Heard as": said again (one he
/// holds), or why the game can't hold you to it. Before, it dropped out
/// and a line of "I can promise you, you'll be starting. How does that
/// sound?" read as "a question" alone (2026-12-12).
pub fn not_made(w: &World, s: &Scene, p: &PromiseRead, t: &mut Turn) {
    use pitch::NoPromise;
    match pitch::promise_blocked(w, s, &p.kind) {
        Some(NoPromise::Held { same: true, what }) => t.repeated.push(what),
        Some(NoPromise::Held { same: false, what }) => t.unheld.push(format!("he holds your promise of {what}")),
        Some(NoPromise::NoOffer) => t.unheld.push("your offer isn't out to him".into()),
        Some(NoPromise::Message) => t.unheld.push("a promise isn't made by message".into()),
        None => {}
    }
}

/// Whether he'd do what you ask, where the recruiting desk decides it:
/// commit (its own rule), and shut it down (only once he's yours). None:
/// lane N3's `Asks` decides.
pub fn willing(w: &World, s: &Scene, r: &Request) -> Option<(Willing, String)> {
    let x = with(w, s)?;
    match r {
        Request::Commit => Some(if ready(w, &x) {
            (Willing::Yes, "He's ready: he commits to you.".into())
        } else if !offered(w, &x) {
            // A bare "commit" with no offer out (recruit negotiation, item
            // 10): what he'd need, in his terms, the offer first.
            let mut out = vec!["He'd need your offer before he could commit.".to_string()];
            out.extend(path_words(w, s, &x, &Offer::default(), false));
            (Willing::No, out.join(" "))
        } else if !x.transfer && front_office::college::race_ready(w, x.j, x.id) {
            // His yes waits for a place in your class (`class_room`).
            (Willing::No, waits_words(w, x.j, x.id, "say yes"))
        } else {
            // What would get him there, said plainly (items 5 and 8), in
            // place of "he wants to see his other schools through".
            (Willing::No, path_words(w, s, &x, &held_offer(w, s, &x), true).join(" "))
        }),
        Request::ShutDown if !committed_here(w, &x) => {
            Some((Willing::No, "He hasn't committed to you: there's nothing to shut down for you.".into()))
        }
        _ => None,
    }
}

/// The plain words for an offer he takes up and an ask he turns down, as
/// the conversation says them (`talk::mod`).
pub(super) const TAKES: &str = "He'd take that.";
pub(super) const WONT: &str = "He won't do that.";

/// Whether your offer is out to him.
fn offered(w: &World, x: &With) -> bool {
    if x.transfer { front_office::portal::offered_to(w, x.id) } else { front_office::college::offered_here(w, x.id) }
}

/// Whether he's committed to you.
fn committed_here(w: &World, x: &With) -> bool {
    if x.transfer {
        front_office::portal::committed_to(w, x.id)
    } else {
        w.people[x.i].cal.commit.is_some_and(|c| c.0 == x.j)
    }
}

/// Whether he'd commit to you today, by the desk's own rule.
pub fn ready(w: &World, x: &With) -> bool {
    if x.transfer { front_office::portal::ready(w, x.id) } else { front_office::college::commit_ready(w, x.j, x.id) }
}

/// The offer he holds from you today, as a deal: your money (none named:
/// nothing but the scholarship).
pub fn standing_offer(w: &World, x: &With) -> Offer {
    let money = if x.transfer {
        front_office::portal::offered_money(w, x.id)
    } else {
        front_office::college::money_from(w, x.j, x.i)
    };
    Offer { gives: money.filter(|m| *m > 0.0).map(Give::Money).into_iter().collect(), ..Offer::default() }
}

/// The offer he answers from in this talk: the last one he'd take, still
/// waiting on your confirm, else the one he holds. Before, a talk that went
/// on past "I'd take that" forgot it: what he named next was read on the old
/// offer, and your yes to it put his ask on the table without the money he
/// had just taken, so he answered with a new ask.
fn held_offer(w: &World, s: &Scene, x: &With) -> Offer {
    super::store::open(w, s.id).and_then(|o| o.taken.clone()).unwrap_or_else(|| standing_offer(w, x))
}

/// Where your offer stands with him today, as your staff reads it (recruit
/// negotiation, item 1): None before your offer is out.
pub fn stands(w: &World, x: &With) -> Option<front_office::offer_read::Shown> {
    if !offered(w, x) {
        return None;
    }
    if x.transfer { front_office::portal::read_shown(w, x.i) } else { front_office::college::hs_read(w, x.i) }
}

/// Where an offer you just made would stand, as your staff reads it, for
/// its confirm card.
pub fn offer_stands(w: &World, him: Them, o: &Offer) -> Option<front_office::offer_read::Shown> {
    let (i, r) = deals::offer_stands(w, him, o)?;
    Some(front_office::offer_read::shown(w, i, &r))
}

/// The offer you left with his family that they haven't answered yet, in
/// its words (recruit negotiation, item 3).
pub fn left_with(w: &World, him: Them) -> Option<String> {
    let today = w.today;
    w.folk.live.persona.owed.iter().find(|o| o.with == him && o.by > today).map(|o| folk::plain(&o.offer.words))
}

/// What a recruit's offer card shows beside the offer (items 1 and 3): your
/// staff's read of where it would stand, and the offer it replaces.
pub fn card_read(w: &World, him: Them, o: &Offer) -> Option<(front_office::offer_read::Shown, Option<String>)> {
    let shown = offer_stands(w, him, o)?;
    Some((shown, left_with(w, him)))
}

/// How much he says about what would get him to commit (item 5): more each
/// time it comes up in the talk, sooner for an open man (openness 1.15 and
/// up starts a step on), later for a guarded one (under 0.9 a step back).
fn path_level(w: &World, s: &Scene, x: &With) -> i32 {
    let told = super::store::open(w, s.id).map_or(0, |o| o.path_told) as i32;
    let voice = if decides_himself(w, x) { Them::Player(x.id) } else { family_voice(w, x).0 };
    let open = super::super::home::openness(w, voice);
    let base = if open >= 1.15 {
        1
    } else if open < 0.9 {
        -1
    } else {
        0
    };
    told + base
}

/// What would get him to commit to you today, in his terms and honestly
/// (recruit negotiation, items 5 and 8): he wasn't planning to commit yet
/// and says so; the cheapest things first (a visit, a real chance to play),
/// money only when money is what's missing, and his number only once he's
/// said the rest (`path_level`), never below it. `asked` when you asked him
/// to commit: he answers that.
pub fn path_words(w: &World, s: &Scene, x: &With, o: &Offer, asked: bool) -> Vec<String> {
    let Some(path) = deals::commit_path(w, Them::Player(x.id), o) else { return Vec::new() };
    if path.read.commits() {
        return vec!["That's what he needed: on that he'd commit to you today.".into()];
    }
    let level = path_level(w, s, x);
    let next = path.read.next.map(|k| w.program_name(k).to_string());
    let leads = path.read.leads(deals::RECRUIT_MARGIN);
    let mut out = Vec::new();
    match (leads, &next) {
        (true, _) => out.push(
            if asked {
                "He's honest with you: he wasn't planning to commit yet, but most of what you've put in front of him sounds good, and you're ahead for him."
            } else {
                "He's honest with you: he wasn't planning to commit now, but most of what you've put in front of him sounds good, and it puts you ahead for him."
            }
            .into(),
        ),
        (false, Some(n)) => out.push(format!("He's honest with you: right now {n} is ahead for him.")),
        (false, None) => {}
    }
    if level < 0 {
        out.push("He doesn't say more than that yet: the door stays open.".into());
        return out;
    }
    out.extend(path_wants(w, x, &path, level));
    if !path.reachable {
        out.push(match &next {
            Some(n) => format!("Nothing more you could add would settle it today: he wants to hear {n} out first."),
            None => "Nothing more you could add would settle it today: he wants to see his recruitment through.".into(),
        });
    }
    out
}

/// What he'd want from you before he commits, the cheapest things first,
/// at how much of it he says today ([`path_level`]).
fn path_wants(w: &World, x: &With, path: &deals::CommitPath, level: i32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if path.visit {
        out.push(if x.transfer {
            "He wants to see the campus first.".into()
        } else {
            "They want to see the campus first: an official visit.".into()
        });
    }
    if path.role {
        out.push("He'd want to know he gets a real chance to play early.".into());
    }
    if let Some(b) = path.family.and_then(|b| folk::person(w, b)) {
        out.push(format!(
            "Family matters most to him: he'd want {}, family of his, offered a scholarship too.",
            w.people[b].name
        ));
    }
    if path.money_short {
        match path.money {
            Some(m) if level >= 1 => out.push(format!(
                "If you can make sure he's financially okay, about {} a year, he'd commit to you.",
                super::super::terms::money_words(m)
            )),
            Some(_) => out.push("If you can make sure he's financially okay, he'd be ready to commit.".into()),
            None => {}
        }
    }
    out
}

/// What he'd still want from you before a day you name (exploding offers):
/// the first two things on his path, when he says that much, and the same
/// on the table as his ask.
pub(super) fn wants_by(w: &World, s: &Scene, x: &With, o: &Offer) -> (Vec<String>, Option<Counter>) {
    let Some(path) = deals::commit_path(w, Them::Player(x.id), o) else { return Default::default() };
    let level = path_level(w, s, x);
    if path.read.commits() || level < 0 {
        return Default::default();
    }
    let mut wants = path_wants(w, x, &path, level);
    wants.truncate(2);
    (wants, path_counter(w, s, x, o))
}

/// What he named that you can say yes to (recruit negotiation, item 5): a
/// real role and the figure he said would get him there, on the table as
/// his counter, so "okay, we'll do it" is an offer of them. None when he
/// named neither.
fn path_counter(w: &World, s: &Scene, x: &With, o: &Offer) -> Option<Counter> {
    let path = deals::commit_path(w, Them::Player(x.id), o)?;
    let level = path_level(w, s, x);
    if path.read.commits() || level < 0 {
        return None;
    }
    let mut c = Counter::default();
    if path.role {
        c.gives.push(Give::Role(1));
        c.asks.push(Give::Role(1).words());
    }
    if let Some(b) = path.family
        && let Some(k) = folk::person(w, b)
    {
        c.gives.push(Give::Scholarship(Some(b)));
        c.asks.push(format!("an offer for {}", w.people[k].name));
    }
    // A figure past your budget is his to name, never yours on the table.
    if let Some(m) = path.money.filter(|_| level >= 1 && !path.past_budget) {
        c.gives.push(Give::Money(m));
        c.asks.push(format!("{} a year in NIL", super::super::terms::money_words(m)));
    }
    (!c.gives.is_empty()).then_some(c)
}

/// Your staff's note when the figure he named is past what's left in your
/// NIL budget (gap 3): said plainly, under his line, never his words.
fn budget_note(w: &World, s: &Scene, x: &With, o: &Offer) -> Option<String> {
    let path = deals::commit_path(w, Them::Player(x.id), o)?;
    let m = path.money.filter(|_| path.past_budget && path_level(w, s, x) >= 1)?;
    let room = front_office::college::money_room(w, x.id).unwrap_or(0.0);
    Some(format!(
        "His number, {} a year, is past the {} left in your NIL budget: it isn't yours to offer unless you free money first.",
        super::super::terms::money_words(m),
        super::super::terms::money_words(room)
    ))
}

/// He commits on this offer: the visit no longer stands between you (gap
/// 4). Before, the voice still saw "they want to see the campus first"
/// from earlier in the talk, or an official visit set, and had him say
/// he'd commit after the visit while the game took his commitment today.
fn commit_words(w: &World, x: &With) -> String {
    let base = "That's what he needed, nothing more: on that offer he'd commit to you today, once you confirm it, and he tells you so now.";
    use front_office::college::{VisitKind, VisitState};
    let desk = &w.front_office.college;
    let set = if x.transfer {
        desk.portal
            .iter()
            .filter(|t| t.id == x.id && !t.settled)
            .flat_map(|t| t.visits.iter())
            .any(|v| v.kind == VisitKind::Official && v.state == VisitState::Set)
    } else {
        desk.visits
            .iter()
            .any(|v| v.id == x.id && v.kind == VisitKind::Official && v.state == VisitState::Set && v.date >= w.today)
    };
    if set {
        format!(
            "{base} He commits now, not after his official visit: the visit can still go ahead as a committed player's."
        )
    } else {
        format!("{base} He doesn't need a visit or more time first: nothing else stands between you.")
    }
}

/// Whether a recruit is committed to your program now.
pub fn committed_to_you(w: &World, him: Them) -> bool {
    let Them::Player(id) = him else { return false };
    let (Some(i), Some(j)) = (folk::person(w, id), front_office::program(w)) else { return false };
    w.people[i].cal.commit.is_some_and(|c| c.0 == j)
}

/// A yes that waits for a place in your class, in your staff's words: the
/// class is full of commitments (`college::no_place_for`). A plan full at
/// his position never stops one you asked for (`college::commit_ready`).
fn waits_words(w: &World, j: usize, id: u32, act: &str) -> String {
    let why = front_office::college::no_place_words(w, j, id);
    format!("He'd {act}, but {}.", why.unwrap_or_else(|| "your class has no place for him yet".to_string()))
}

/// Your offer would make him commit to you today: on your confirm, the
/// desk takes his commitment (`board_check`, a transfer's `portal::check`).
pub fn commit_on_offer(w: &mut World, him: Them) -> Option<String> {
    let Them::Player(id) = him else { return None };
    let i = folk::person(w, id)?;
    if front_office::offer_read::is_transfer(w, i) {
        front_office::portal::check(w, id)
    } else {
        let j = front_office::program(w)?;
        if !front_office::college::commit_ready(w, j, id) {
            return front_office::college::race_ready(w, j, id)
                .then(|| format!("{} {}", waits_words(w, j, id, "commit"), front_office::college::FORCE_HINT));
        }
        front_office::college::board_check(w, j, id)
    }
}

/// Runs a request the recruiting desk owns, once he agreed: commit runs
/// the desk's commitment (`board_check`, `portal::check`). None: lane
/// N3's `Asks::run` runs it.
pub fn run(w: &mut World, s: &Scene, r: &Request) -> Option<Vec<String>> {
    let x = with(w, s)?;
    match r {
        Request::Commit => {
            let said = if x.transfer {
                front_office::portal::check(w, x.id)
            } else {
                front_office::college::board_check(w, x.j, x.id)
            };
            Some(vec![said.unwrap_or_else(|| "He holds off after all.".into())])
        }
        _ => None,
    }
}

/// The first day an official visit could be set for him (a transfer's
/// campus visit), with the desk's word for it.
pub fn visit_day(w: &World, x: &With) -> Option<Date> {
    let dates = if x.transfer {
        front_office::portal::visit_dates(w, x.id, VisitKind::Official)
    } else {
        front_office::college::visit_dates(w, x.id, VisitKind::Official)
    };
    dates.first().map(|d| d.0)
}

/// What he answers when you invite him to an official visit on `d`, by
/// the desk's own rule (`college::visit_reply`, a transfer's
/// `portal::visit_reply`), decided as he hears it so his words and the desk
/// agree: the confirm then sets the visit he said yes to.
pub fn visit_reply(w: &World, x: &With, d: Date) -> Result<String, String> {
    if x.transfer {
        front_office::portal::visit_reply(w, x.id, VisitKind::Official, d)
    } else {
        front_office::college::visit_reply(w, x.id, VisitKind::Official, d)
    }
}

/// Sets the visit he said yes to in the talk, on its first open date: the
/// rules checked again, his word kept (he isn't asked twice).
pub fn set_visit(w: &mut World, s: &Scene) -> String {
    let Some(x) = with(w, s) else { return "That talk is over.".into() };
    let Some(d) = visit_day(w, &x) else { return "There's no open date for his visit.".into() };
    let r = if x.transfer {
        front_office::portal::take_visit(w, x.id, VisitKind::Official, d)
    } else {
        front_office::college::take_visit(w, x.id, VisitKind::Official, d)
    };
    match r {
        Ok(t) | Err(t) => t,
    }
}

/// The visit request's name on a confirm card (`Request::Other`).
pub const VISIT: &str = "official visit";

/// His own asks with what he'd want given (question 3): lane N3's counter
/// to the deal you haven't made, from what he wants most.
pub fn his_ask_gives(w: &World, him: Them, ask: &mut HisAsk) {
    if let Weighed::Counter(c) = DEALS.weigh(w, him, &Offer::default()) {
        ask.gives = c.gives;
        ask.terms = c.terms;
    }
}

/// Makes what lane N3 left real on the recruiting desk (question 4: you
/// confirmed it): his scholarship, the money you said (a NIL promise; a
/// transfer's offer), his brother's offer, how you'd use him. A staff job
/// for his coach is the hiring screen's. Returns the desk's words.
pub fn real(w: &mut World, him: Them, a: &Agreement) -> Vec<String> {
    let Them::Player(id) = him else { return Vec::new() };
    let Some(i) = folk::person(w, id) else { return Vec::new() };
    let transfer = w.people[i].cal.portal.is_some() && w.people[i].stage != crate::world::Stage::HighSchool;
    let mut out = Vec::new();
    let money = a.left.iter().find_map(|g| if let Give::Money(x) = g { Some(*x) } else { None });
    let scholarship = a.left.iter().any(|g| matches!(g, Give::Scholarship(None)));
    let say = |r: Result<String, String>| match r {
        Ok(t) | Err(t) => t,
    };
    if transfer {
        if scholarship || money.is_some() {
            out.push(say(front_office::college::portal_offer(w, id, money, None)));
        }
    } else {
        if scholarship || (money.is_some() && !front_office::college::offered_here(w, id)) {
            out.push(say(front_office::college::offer(w, id)));
        }
        if money.is_some() {
            out.push(say(front_office::college::set_promise(w, id, money, None)));
        }
    }
    for g in &a.left {
        match g {
            // A promise of his role in the deal goes on his case as the
            // chips' promise does (recruit negotiation: the read counted it).
            Give::Role(_) | Give::NoRedshirt | Give::Position(_) => out.extend(role_pledge(w, i, transfer, g)),
            Give::Scholarship(Some(b)) => out.push(say(front_office::college::offer(w, *b))),
            Give::StaffJob(_) => out.push("A job for his coach is set on the hiring screen.".into()),
            Give::EarlyEnrol => out.push("Early enrolment is his to choose when he signs.".into()),
            Give::Outside(_) => out.push("Your staff won't touch money outside the rules.".into()),
            _ => {}
        }
    }
    for u in &a.left_terms {
        let made = if transfer {
            front_office::portal::promise_usage(w, id, *u).is_some()
        } else {
            let (j, ear) = (front_office::program(w), claims::Ear::Decider);
            j.and_then(|j| pledge::make_usage(w, i, j, *u, ear)).is_some()
        };
        if made {
            out.push(format!("You promised {}. It's checked once he's yours.", u.words()));
        }
    }
    out
}

/// A role in a recruit's deal made a promise on his case (`pledge::make`,
/// a transfer's `portal::promise`). None when one is there already.
pub(crate) fn role_pledge(w: &mut World, i: usize, transfer: bool, g: &Give) -> Option<String> {
    let id = w.people[i].player.id;
    let start = matches!(g, Give::Role(0));
    let spot = if let Give::Position(p) = g { crate::positions::Position::ALL.get(*p as usize).copied() } else { None };
    if transfer {
        // Nothing on a transfer's file holds a position.
        if spot.is_some() {
            return None;
        }
        front_office::portal::promise(w, id, if start { 0 } else { 1 })?;
        return Some(format!(
            "You promised him {}. It's checked once he's yours.",
            if start { "a starting job" } else { "a real role" }
        ));
    }
    let j = front_office::program(w)?;
    let k = match g {
        Give::Role(0) => pledge::Kind::Start,
        Give::NoRedshirt => pledge::Kind::NoRedshirt,
        Give::Position(_) => pledge::Kind::Position,
        _ => pledge::Kind::Role,
    };
    let ear = crate::world::folk::pulls::deciding_ear(w, i);
    let pos = spot.unwrap_or(w.people[i].player.position);
    pledge::make_at(w, i, j, k, pos, ear)?;
    Some(format!("You promised {}. It's checked once he's yours.", k.words(pos)))
}

/// The game's turn for a recruit's talk, on top of lane N4's (`turn`
/// calls this once it has played the acts): his asks with gives, a
/// family's "let me think" waiting on your confirm, and what the desk
/// decides about commit.
pub fn turn(w: &World, s: &Scene, reading: &Reading, promises: &[PromiseRead], t: &mut Turn) {
    let Some(x) = with(w, s) else { return };
    let him = Them::Player(x.id);
    for a in &mut t.his_asks {
        his_ask_gives(w, him, a);
    }
    for (o, wd) in &t.weighed {
        if let Weighed::Later(_) = wd {
            t.confirm.push(super::super::ear::Confirm::Offer(o.clone()));
        }
    }
    // A day you need his answer by (exploding offers): what he'd do by then
    // is his answer to the ask, in place of tonight's.
    let dated = super::dates::turn(w, s, &x, reading, promises, t);
    // Where his answer leaves you (recruit negotiation, items 2, 5 and 6):
    // an offer that is his number to commit is a same-day yes; one that
    // leads his list short of it keeps the talk open, and he says honestly
    // what would get him there. Asked to commit, his answer said it already
    // (`willing`).
    let asked = t.asked.iter().any(|(r, wl, _)| *r == Request::Commit && *wl == Willing::No);
    let took =
        t.weighed.iter().rev().find(|(_, wd)| matches!(wd, Weighed::Yes | Weighed::Later(_))).map(|x| x.0.clone());
    // "What would it take for you to commit?" is answered as the ask is,
    // with what would get him there on the offer he holds (item 5).
    let asks_path = !asked
        && !dated
        && took.is_none()
        && offered(w, &x)
        && reading
            .acts
            .iter()
            .any(|a| matches!(a, Act::Question { words, .. } if words.to_lowercase().contains("commit")));
    if asks_path {
        t.say.released.extend(path_words(w, s, &x, &held_offer(w, s, &x), false));
        t.path_told = true;
    }
    // What he names goes on the table, so a yes to it is an offer of it.
    if t.counter.is_none() && (asked || asks_path) {
        t.counter = path_counter(w, s, &x, &held_offer(w, s, &x));
    }
    if let Some(o) = took
        && let Some(path) = deals::commit_path(w, him, &o)
    {
        t.led |= path.read.leads(deals::RECRUIT_MARGIN);
        if path.read.commits() {
            if asked {
                // He'd commit on the offer in the same line: no "not ready".
                if let Some((_, no)) = willing(w, s, &Request::Commit) {
                    t.say.released.retain(|x| *x != no);
                }
                if let Some(k) = t.say.released.iter().position(|x| x == WONT) {
                    t.say.released.remove(k);
                }
            }
            t.say.released.push(commit_words(w, &x));
        } else if !asked && !dated {
            t.say.released.extend(path_words(w, s, &x, &o, false));
            t.path_told = true;
            if t.counter.is_none() {
                t.counter = path_counter(w, s, &x, &o);
            }
            t.notes.extend(budget_note(w, s, &x, &o));
        }
    } else if asked || asks_path {
        t.notes.extend(budget_note(w, s, &x, &held_offer(w, s, &x)));
    }
    t.path_told |= asked;
    for act in &reading.acts {
        if let Act::Invite(super::super::ear::Invite::Visit) = act {
            match visit_day(w, &x) {
                Some(d) => {
                    // What the coach did, from the recruit's side (it read
                    // "You invite him", the talks audit of 2026-11-16).
                    t.say.heard.push(format!("He invites you to an official visit on {}", date_text(d)));
                    // The invite is his to take, not one he'll "hear more
                    // about" (the general invite's words).
                    t.say.released.retain(|x| x != "He'll hear more about that once it's set.");
                    // His answer is decided now, by the desk's own rule, and
                    // the voice says that answer: before, the voice was told
                    // only the date and said yes, and the desk rolled his
                    // answer on your confirm (Cain 2026-11-18: "he verbally
                    // offers a visit but then when I press the confirm
                    // button it tells me that he is firm").
                    match visit_reply(w, &x, d) {
                        Ok(_) => {
                            t.say
                                .released
                                .push(format!("His answer: yes, he'll take the official visit on {}.", date_text(d)));
                            t.confirm.push(super::super::ear::Confirm::Request(Request::Other(VISIT.into())));
                        }
                        Err(no) => {
                            t.say.released.push(format!("His answer: no. {no}"));
                            if !x.transfer
                                && let Some(j) = front_office::program(w)
                                && let Some(i) = folk::person(w, x.id)
                                && let Some(c) = front_office::college::firm_with(w, i, j, VisitKind::Official, d)
                            {
                                t.notes.push(case::unsettle(w, i, j, c));
                            }
                        }
                    }
                }
                None => t.say.released.push("There's no open date for a visit now.".into()),
            }
        }
    }
}

/// Makes a recruit's line real (`apply` calls this in place of the
/// one-on-one's trust and mood): trust on whoever was hit, the one point
/// on your case, a straight answer, and every promise said. Returns what
/// the talk's outcome should say.
pub fn apply(w: &mut World, id: u32, t: &Turn, promises: &[PromiseRead], wants: &[Want]) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == id) else { return };
    let mut s = w.folk.scenes[k].clone();
    let Some(x) = with(w, &s) else { return };
    for h in &t.hits {
        if h.trust != 0.0 {
            stores::nudge_trust(w, h.hit.on, h.trust);
        }
    }
    if let Some((p, lean)) = kept(w, &s, &t.hits, wants) {
        let delta = pitch::land_typed(w, &mut s, &p, lean);
        s.f[0] += delta;
        s.outcome.push(format!(
            "{}: {}",
            p.group.name(),
            match pitch::typed_reaction(w, &s, &p, lean) {
                Some(Ev::TookWell) => "what he came for.",
                Some(Ev::Doubted) => "he didn't believe you could back it up.",
                Some(Ev::Cool) => "not his thing.",
                _ => "polite.",
            }
        ));
    } else if let Some((g, kind)) = straight(w, &s, &t.hits, wants) {
        pitch::straight_typed(w, &mut s, g, kind);
        s.outcome.push(format!(
            "{}: you were straight with him. No pull, and he believes your word a little more.",
            g.name()
        ));
    }
    // What he told you he wants goes on his file, the two he put first
    // (the chips' own "tell me what you're looking for"), so "What pulls
    // him" says what he said.
    if t.wants_told.iter().any(|who| on_case(&x, *who)) {
        let mut groups: Vec<Group> = Vec::new();
        for (k, _) in super::super::wanting::raw(w, Them::Player(x.id)).into_iter().take(TOLD_WANTS) {
            if let Some(g) = group_of(k)
                && !groups.contains(&g)
            {
                groups.push(g);
            }
        }
        groups.truncate(2);
        pitch::told_typed(w, &s, &groups);
    }
    // Honesty that costs you lifts his trust (talk arguments item 8).
    let honest = super::honest::apply(w, t);
    s.outcome.extend(honest);
    // Promises count as you say them; a claim about where he'll stand is
    // one too (one the check reads as about what he'll see: a fact about
    // the room or a place he won't have is none).
    let facts: Vec<Stated> =
        t.claims.iter().filter(|(_, tr)| *tr == claims::Truth::Later).map(|(f, _)| f.clone()).collect();
    let standing = if promises.is_empty() { standing_promise(&x, &facts) } else { None };
    // One that hangs on a day is made with it, once you confirm the day.
    let now = promises.iter().filter(|p| !super::dates::carries(t, p));
    for p in now.chain(standing.iter()) {
        if let Some((what, belief)) = pitch::promise_typed(w, &s, p) {
            let words = if belief >= pledge::BELIEVES {
                "They believe you. It binds you."
            } else {
                "They've heard promises before. They aren't sure they believe yours."
            };
            s.outcome.push(format!("You promised {what}. {words} It's checked once he's yours."));
        }
    }
    w.folk.scenes[k] = s;
    // Talking with you, he or his people tell you the days other schools
    // gave him.
    crate::world::deadlines::talk::told_you(w, x.id);
}

/// Ends a recruit's talk from typed lines as the chips end it: what the
/// talk came to, and a transfer's file.
pub fn end(w: &mut World, s: &mut Scene) {
    let d = s.f[0];
    // Your offer led his list in this talk: it ends warmly whatever it is to
    // his number, and you keep the credit for it (recruit negotiation, item
    // 6). Nothing you held back costs you.
    if super::store::open(w, s.id).is_some_and(|o| o.led) {
        s.outcome.push(
            "He's grateful: your offer is ahead of the others for him. He isn't committing today, and the door is open."
                .into(),
        );
    }
    pitch::end_typed(w, s, d);
}

/// Each evening: the answers recruits' families owe you come due (lane N3's
/// `Owed`), weighed again with their say. A yes is made real (you
/// confirmed the offer when you left it with them); every answer is a
/// line in your inbox.
pub fn day(w: &mut World, d: Date) {
    if w.folk.live.persona.owed.is_empty() {
        return;
    }
    rivals(w, d);
    let due = deals::due_where(w, &DEALS, deals::is_recruit);
    for (o, wd) in due {
        let Them::Player(id) = o.with else { continue };
        let Some(i) = folk::person(w, id) else { continue };
        let name = w.people[i].name.clone();
        let offer = folk::plain(&o.offer.words);
        let text = match wd {
            Weighed::Yes => {
                let a = deals::agree(w, &DEALS, o.with, &o.offer);
                let mut done = real(w, o.with, &a);
                // With their say had, the offer may be his number now: he
                // commits that day (recruit negotiation, item 5).
                done.extend(commit_on_offer(w, o.with));
                format!("{name}'s family called back: yes to your offer ({offer}). {}", done.join(" "))
            }
            Weighed::Counter(c) => {
                format!("{name}'s family called back about your offer ({offer}): {}", c.asks.join("; "))
            }
            Weighed::Lowball => format!("{name}'s family called back: your offer ({offer}) isn't close."),
            _ => format!("{name}'s family called back: no to your offer ({offer})."),
        };
        folk::post_mine(w, d, Loudness::Small, true, "A family's answer on your offer", &text);
    }
}

/// A rival who moves while his family weighs your offer (recruit
/// negotiation, item 4): a new school ahead of the one you left it against,
/// or that school meaning `deals::RIVAL_MOVE` more to him, is a call to you
/// before their answer's day, once, with your staff's read of where you
/// stand now. A raise you made on the desk since replaces the number they
/// weigh (item 3).
fn rivals(w: &mut World, d: Date) {
    let owed: Vec<(usize, super::super::memory::Owed)> = w
        .folk
        .live
        .persona
        .owed
        .iter()
        .enumerate()
        .filter(|(_, o)| o.by > d && deals::is_recruit(w, o.with))
        .map(|(k, o)| (k, o.clone()))
        .collect();
    let Some(j) = front_office::program(w) else { return };
    for (k, o) in owed {
        let Them::Player(id) = o.with else { continue };
        let Some(i) = folk::person(w, id) else { continue };
        // Your desk's number, if you raised it there since.
        let x = if front_office::offer_read::is_transfer(w, i) {
            front_office::portal::offered_money(w, id)
        } else {
            front_office::college::money_from(w, j, i)
        };
        let had = o.offer.gives.iter().find_map(|g| if let Give::Money(m) = g { Some(*m) } else { None });
        if let Some(x) = x
            && had.is_some_and(|m| x > m)
            && let Some(e) = w.folk.live.persona.owed.get_mut(k)
        {
            for g in e.offer.gives.iter_mut() {
                if let Give::Money(m) = g {
                    *m = x;
                }
            }
        }
        if o.warned {
            continue;
        }
        let Some((was, then)) = o.next else { continue };
        let Some((now, mean)) = deals::rival_now(w, i, j) else { continue };
        if now == was && mean < then + deals::RIVAL_MOVE {
            continue;
        }
        if let Some(e) = w.folk.live.persona.owed.get_mut(k) {
            e.warned = true;
        }
        let name = w.people[i].name.clone();
        let school = w.program_name(now).to_string();
        let read = offer_stands(w, o.with, &o.offer);
        let text = format!(
            "{name}'s family called: {school} {} while they weigh your offer. Their answer still comes by {}.{}",
            if now == was { "came back stronger" } else { "came in strong" },
            date_text(o.by),
            read.map_or(String::new(), |r| format!(" Your staff's read now: {}.", r.words))
        );
        folk::post_mine(w, d, Loudness::Small, true, "A rival moved on a recruit you're waiting on", &text);
    }
}
