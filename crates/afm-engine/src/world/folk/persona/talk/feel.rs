//! Heat and patience during a talk (section 3.5). `Sized` plays them on
//! lane N1's sizes (`persona::feel`, from his makeup); `Plain` is the old
//! stand-in, kept for tests. Every number is proposed, not confirmed. The
//! game decides when he boils over, never the voice.

use super::super::Them;
use super::super::ear::{Act, How, Turn};
use super::super::feel::{self as n1, Stir};
use super::super::makeup;
use super::super::terms::Weighed;
use super::super::wants::{Boil, Heat, Patience, Want, Willing};
use super::store::Open;
use crate::player::Trait;
use crate::same::Same;
use crate::world::World;

/// Heat at which he boils over. Proposed, not confirmed.
pub const BOIL: f32 = 1.0;
/// Heat at which he walks out instead. Proposed, not confirmed.
pub const WALK: f32 = 1.35;
/// What a calm line takes off the heat. Proposed, not confirmed.
pub const COOL: f32 = 0.12;
/// What every line takes off his patience. Proposed, not confirmed.
pub const WEAR: f32 = 0.05;
/// More when nothing landed. Proposed, not confirmed.
pub const NOWHERE: f32 = 0.07;
/// Asking again after a no (section 11). Proposed, not confirmed.
pub const ASKED_AGAIN: f32 = 0.15;
/// How fast a line that went nowhere on a question he dodged or you'd
/// already asked wears him, against N1's rate, with your Relationships at
/// the top of the scale (20). Cain 2026-11-15: "we'll review the numbers
/// later": proposed, not confirmed.
pub const REPEAT_TOP: f32 = 0.5;
/// The same with your Relationships at the bottom (1). Proposed, not
/// confirmed.
pub const REPEAT_BOTTOM: f32 = 2.0;
/// Where your Relationships changes nothing: the middle of 1-20.
pub const REPEAT_MID: f32 = 10.5;

/// Whether a line got anywhere (section 14: "grinding costs time and
/// trust").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// Something moved: a hit landed, or a fresh question got an answer.
    Landed,
    /// Nothing moved.
    Nowhere,
    /// Nothing moved, and the line was a question he dodged or you'd
    /// already asked: it wears him by your Relationships (`repeat_wear`).
    Grind,
}

/// How much faster than N1's rate a grinding line wears him, by your own
/// Relationships (1-20): `REPEAT_BOTTOM` at 1, 1 at `REPEAT_MID`,
/// `REPEAT_TOP` at 20, even steps on a log scale between. A coach who's good
/// with people can ask twice without annoying him.
pub fn repeat_wear(relationships: f32) -> f32 {
    let r = relationships.clamp(1.0, 25.0);
    if r >= REPEAT_MID {
        REPEAT_TOP.same_powf((r - REPEAT_MID) / (20.0 - REPEAT_MID))
    } else {
        REPEAT_BOTTOM.same_powf((REPEAT_MID - r) / (REPEAT_MID - 1.0))
    }
}

/// Your Relationships rating (1-20): your coach's in the world, 10 with no
/// career.
pub fn your_relationships(w: &World) -> f32 {
    w.your_measured().map_or(10.0, |a| a.relationships) as f32
}

/// How a talk heats him up and wears him down (lane N1's to size).
pub trait Feeling: Sync {
    /// The heat after this line: insults, threats, a lie he catches as you
    /// say it, by his temper.
    fn heat(&self, w: &World, him: Them, open: &Open, t: &Turn, caught: usize) -> Heat;
    /// His patience after this line.
    fn patience(&self, w: &World, him: Them, open: &Open, t: &Turn, progress: Progress) -> Patience;
    /// What he does past his point, if he's there.
    fn boil(&self, w: &World, him: Them, open: &Open, heat: Heat) -> Option<Boil>;
    /// The heat at which he boils over.
    fn point(&self, _w: &World, _him: Them) -> f32 {
        BOIL
    }
    /// His patience as the talk opens.
    fn start(&self, _w: &World, _him: Them) -> Patience {
        Patience::default()
    }
}

/// Heat and patience on lane N1's sizes: what stirs him by his temper, ego
/// and professionalism, cooling by the minute; patience wearing while the
/// talk goes nowhere (faster or slower on a grind, by your Relationships)
/// and with each time you ask again after a no.
pub struct Sized;

/// What each hit on him stirs (N1's `Stir`).
fn stirs(him: Them, t: &Turn, caught: usize) -> Vec<Stir> {
    use super::super::ear::Item;
    let mut out = Vec::new();
    for h in t.hits.iter().filter(|h| h.hit.on == him) {
        let promise = matches!(h.hit.item, Item::Promise(_));
        match h.hit.how {
            How::Insulted => out.push(Stir::Insult),
            How::Threatened => out.push(Stir::Threat),
            How::Stung => out.push(Stir::Sting),
            How::Doubted if h.hit.item == Item::HisWord => out.push(Stir::Dodged),
            How::Reassured if promise && h.trust > 0.0 => out.push(Stir::Apology),
            How::Reassured | How::Respected if h.trust > 0.0 => out.push(Stir::Respect),
            how if how.lifting() && h.trust > 0.0 => out.push(Stir::Respect),
            _ => {}
        }
        if promise && matches!(h.hit.how, How::Insulted | How::Stung) {
            out.push(Stir::BrokenPromise);
        }
    }
    out.extend(std::iter::repeat_n(Stir::CaughtLie, caught));
    out.extend(t.weighed.iter().filter(|(_, x)| *x == Weighed::Lowball).map(|_| Stir::Lowball));
    out
}

impl Feeling for Sized {
    fn heat(&self, w: &World, him: Them, open: &Open, t: &Turn, caught: usize) -> Heat {
        let m = makeup::makeup(w, him);
        let mut h = n1::cool(&m, open.heat, t.minutes);
        for s in stirs(him, t, caught) {
            h = n1::stir(&m, h, s);
        }
        h
    }

    fn patience(&self, w: &World, him: Them, open: &Open, t: &Turn, progress: Progress) -> Patience {
        let m = makeup::makeup(w, him);
        let minutes = match progress {
            Progress::Grind => t.minutes * repeat_wear(your_relationships(w)),
            _ => t.minutes,
        };
        let mut p = n1::wear(&m, open.patience, minutes, progress == Progress::Landed);
        let again = t.asked.iter().filter(|(r, wl, _)| *wl == Willing::No && open.refused_before(r)).count();
        if again > 0 {
            p = n1::asked_again(&m, p, again.min(255) as u8);
        }
        if n1::done(p) { Patience(0.0) } else { p }
    }

    fn boil(&self, w: &World, him: Them, _open: &Open, heat: Heat) -> Option<Boil> {
        n1::boil(&makeup::makeup(w, him), heat)
    }

    fn point(&self, w: &World, him: Them) -> f32 {
        n1::point(&makeup::makeup(w, him))
    }

    fn start(&self, w: &World, him: Them) -> Patience {
        n1::start(w, him)
    }
}

/// The stand-in sizes.
pub struct Plain;

impl Feeling for Plain {
    fn heat(&self, w: &World, him: Them, open: &Open, t: &Turn, caught: usize) -> Heat {
        let temper = super::z(w, him, Trait::Temper);
        let prof = super::z(w, him, Trait::Professionalism);
        let mut up = 0.0f32;
        for h in t.hits.iter().filter(|h| h.hit.on == him) {
            up += match h.hit.how {
                How::Insulted => 0.32,
                How::Threatened => 0.22,
                How::Stung => 0.08,
                _ => 0.0,
            };
            if matches!(h.hit.item, super::super::ear::Item::Promise(_))
                && matches!(h.hit.how, How::Insulted | How::Stung)
            {
                up += 0.08;
            }
        }
        up += 0.25 * caught as f32;
        let k = (1.0 + 0.35 * temper - 0.15 * prof).clamp(0.4, 1.8);
        let calm = if up == 0.0 { COOL } else { 0.0 };
        let apology =
            t.hits.iter().any(|h| h.hit.on == him && h.hit.how == How::Reassured && h.trust > 0.0) as u8 as f32;
        Heat((open.heat.0 + up * k - calm - 0.05 * apology).max(0.0))
    }

    fn patience(&self, w: &World, him: Them, open: &Open, t: &Turn, progress: Progress) -> Patience {
        let prof = super::z(w, him, Trait::Professionalism);
        let k = (1.0 - 0.2 * prof).clamp(0.6, 1.4);
        let wear = WEAR
            + match progress {
                Progress::Landed => 0.0,
                Progress::Nowhere => NOWHERE,
                Progress::Grind => NOWHERE * repeat_wear(your_relationships(w)),
            };
        // Asking again after a no was charged where the request was read.
        let again = (open.patience.0 - t.patience.0).max(0.0);
        Patience((open.patience.0 - again - wear * k).min(1.0))
    }

    fn boil(&self, w: &World, him: Them, open: &Open, heat: Heat) -> Option<Boil> {
        if heat.0 < BOIL {
            return None;
        }
        let temper = super::z(w, him, Trait::Temper);
        Some(if heat.0 >= WALK || (open.boiled == Some(Boil::Loud) && temper > 0.5) {
            Boil::WalksOut
        } else if temper > 0.3 {
            Boil::Loud
        } else {
            Boil::Quiet
        })
    }
}

// ---------------------------------------------------------------------------
// He feels what you just said (talk direction item 8, lane TD4). Big news,
// a slight, praise that hits home, a no, a question about his kids: what a
// line means to him and how much it surprised him, shown as his makeup
// lets it, for three of your lines, half as strong each line. It changes
// how he talks and how open he is, never a deal's numbers. Before this the
// landing read gave the voice the same small words for small talk and
// life-changing news ("it helps a little"). Every size here is proposed,
// not confirmed, except the three lines, half each line and a guarded man
// showing a third, which are the spec's own sizes (also proposed there).

/// What he feels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Emotion {
    /// Good news on something he wants: a yes, a job, a place.
    Glad,
    /// Praise that hits home.
    Proud,
    /// A kind word on his family or his life, or you remembering it.
    Touched,
    /// A worry taken off him: an apology he believes, a promise kept.
    Relieved,
    /// A slight, a hard word on his family or his life, a promise broken.
    Hurt,
    /// An insult, a threat or a lowball to a man with a temper.
    Angry,
    /// A no, or bad news on something he wanted.
    LetDown,
    /// Bad news on something he has: his place, his job, his future.
    Shaken,
}

impl Emotion {
    pub fn good(self) -> bool {
        matches!(self, Emotion::Glad | Emotion::Proud | Emotion::Touched | Emotion::Relieved)
    }
}

/// What a feeling is about: one of his wants by its kind (the list's order
/// moves as wants are met, so never its place), or anything else on his
/// card.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum About {
    Want(super::super::wants::WantKind),
    Item(super::super::ear::Item),
}

/// How he feels after a line, kept on the talk while it lasts
/// (`store::Open::felt`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Felt {
    /// Who feels it: the one who answered the line.
    pub who: Them,
    pub feeling: Emotion,
    pub about: About,
    /// What it means to him, 0 to 1: how much what it touched weighs for
    /// him, times how hard the line hit it (`MEANS_TOP` is all of it).
    pub means: f32,
    /// How much it surprised him, 0 to 1.
    pub surprise: f32,
    /// How strong it was as it came: what it means, at half for a thing
    /// he saw coming (`SURPRISE_SHARE`).
    pub strength: f32,
    /// How much of it shows, from a third (a guarded man) to all of it (an
    /// open one), by his openness (`home::openness`).
    pub shows: f32,
    /// The talk's line it came on (`Open::lines` before that line).
    pub line: u8,
    /// How strong it is on the line this turn is about: `strength` on the
    /// line it came on, half as much each line after.
    pub now: f32,
}

/// The lines a feeling lasts: the line it came on and two more.
pub const FELT_LINES: u8 = 3;
/// What a feeling keeps each line after it came.
pub const FELT_FADE: f32 = 0.5;
/// The least of a feeling a guarded man lets show: "a savvy one about a
/// third"; an open man shows all of it.
pub const FELT_SHOWS_LEAST: f32 = 1.0 / 3.0;
/// The weight times how hard that means everything to him: his top want
/// (weight 1.6, `hits::weight`) hit as hard as a line hits.
pub const MEANS_TOP: f32 = 1.6;
/// The share of a feeling that rides on surprise: a thing he saw coming
/// is felt at half of what it means.
pub const SURPRISE_SHARE: f32 = 0.5;
/// Under this a line's feeling is no feeling: small talk.
pub const FELT_FLOOR: f32 = 0.12;
/// A clear feeling.
pub const FELT_CLEAR: f32 = 0.3;
/// A big one: big news, life-changing.
pub const FELT_BIG: f32 = 0.6;
/// A feeling still with him past this shows on his card; under it, it's
/// gone.
pub const FELT_TRACE: f32 = 0.06;
/// How far a feeling opens (glad, touched) or closes (hurt, angry) him on
/// his life, at full strength: his openness times 1 plus or minus this
/// (`home::Asked::lift`).
pub const FELT_OPENS: f64 = 0.2;
/// A temper at or past this (1-20) turns a slight to anger, not hurt.
pub const HOT_TEMPER: f64 = 13.0;

impl Felt {
    /// How strong it is on `line` (the talk's line count before it): half
    /// as strong each line after the one it came on, gone after
    /// `FELT_LINES` or under `FELT_TRACE`.
    pub fn at(&self, line: u8) -> f32 {
        let age = line.saturating_sub(self.line);
        if age >= FELT_LINES {
            return 0.0;
        }
        let x = self.strength * FELT_FADE.same_powi(i32::from(age));
        if x < FELT_TRACE { 0.0 } else { x }
    }

    /// Lines since it came: 0 on the line it came on.
    pub fn age(&self) -> u8 {
        if self.strength <= 0.0 || self.now >= self.strength {
            return 0;
        }
        // now = strength x FADE^age.
        ((self.now / self.strength).same_ln() / FELT_FADE.same_ln()).round().clamp(0.0, 255.0) as u8
    }

    /// How far it opens (+) or closes (-) him on his life on `line`.
    pub fn lift(&self, line: u8) -> f64 {
        let x = f64::from(self.at(line)) * FELT_OPENS;
        if self.feeling.good() { x } else { -x }
    }
}

/// One thing a line did to him, as a feeling.
struct Source {
    feeling: Emotion,
    about: About,
    /// His weight on what it touched (0.4-1.7, `hits::weight`) times how
    /// hard the line hit it.
    weighed: f32,
    surprise: f32,
}

/// What a hit on him is as a feeling, and how hard it hits: good news on a
/// want is gladness, praise pride, a kind word on his family or his life
/// touches him, a worry taken off relief; a sting on a want lets him down,
/// one on his family, his life, his word or a promise hurts, an insult
/// hurts (angers a hothead), a threat shakes him (angers a hothead).
/// `good` is how it actually moved him: a hit that moved him the other way
/// (a stake he doesn't buy) is no feeling.
fn of_hit(
    how: super::super::ear::How,
    item: &super::super::ear::Item,
    good: bool,
    hot: bool,
) -> Option<(Emotion, f32)> {
    use super::super::ear::{How, Item};
    use Emotion::*;
    let personal = matches!(item, Item::Family | Item::Life | Item::Friend(_));
    let want = matches!(item, Item::Want(_));
    Some(match (how, good) {
        (How::Staked, true) => (Glad, 1.0),
        (How::Reassured, true) if personal => (Touched, 0.8),
        (How::Reassured, true) if matches!(item, Item::Promise(_) | Item::Point(_)) => (Relieved, 0.7),
        (How::Reassured, true) if want => (Glad, 0.8),
        (How::Reassured, true) => (Proud, 0.6),
        (How::Respected, true) if personal => (Touched, 0.7),
        (How::Respected, true) => (Proud, 0.7),
        (How::Flattered, true) => (Proud, 0.3),
        (How::Stung, false) if want => (LetDown, 0.7),
        (How::Stung, false) => (Hurt, if personal || matches!(item, Item::Promise(_)) { 0.7 } else { 0.6 }),
        (How::Insulted, false) => (if hot { Angry } else { Hurt }, 1.0),
        (How::Threatened, false) => (if hot { Angry } else { Shaken }, 1.0),
        (How::Doubted, false) if want => (LetDown, 0.5),
        (How::Doubted, false) => (Hurt, 0.4),
        _ => return None,
    })
}

/// How much news on a want surprises him: good news on one he hasn't got,
/// or bad news on one he has, all of it; good news on one you've already
/// given him a little; bad news on one he was only after, half.
fn want_surprise(good: bool, met: bool) -> f32 {
    match (good, met) {
        (true, false) | (false, true) => 1.0,
        (true, true) => 0.3,
        (false, false) => 0.5,
    }
}

/// How much a hit surprised him. A repeat in this talk, or a point you made
/// before, is no news. Praise is never much news; a slight from a man he
/// trusts catches him more off guard; you remembering what he told you of
/// his life more than a first kind question; a promise broken all of it.
fn hit_surprise(w: &World, who: Them, h: &super::super::ear::Sized, open: &Open, met: bool) -> f32 {
    use super::super::ear::Item;
    let good = h.trust + h.mood > 0.0;
    let fresh = if h.hit.item == Item::Pride { open.times(&h.hit) == 0 } else { !h.faded };
    if !fresh {
        return 0.0;
    }
    let trust = makeup::trust(w, who) as f32;
    match &h.hit.item {
        Item::Want(_) => want_surprise(good, met),
        Item::Pride | Item::HisWord if good => 0.3,
        Item::Pride | Item::HisWord => 0.5 + 0.5 * trust,
        Item::Family | Item::Life | Item::Friend(_) if good => {
            if super::store::told_keys(w, who).is_empty() {
                0.5
            } else {
                0.8
            }
        }
        Item::Family | Item::Life | Item::Friend(_) => 0.8,
        Item::Promise(_) if good => 0.5,
        Item::Promise(_) => 1.0,
        Item::Point(_) => 0.6,
        _ => 0.3,
    }
}

/// His weight on one of his wants by kind (`hits::weight`'s scale: 0.4 to
/// 1.6 against his top want), and whether you've already given it; a want
/// not on his list weighs in the middle (1.0).
fn want_weight(wants: &[Want], k: super::super::wants::WantKind) -> (f32, bool) {
    let top = wants.iter().map(|x| x.weight).fold(0.0f32, f32::max).max(1e-3);
    match wants.iter().find(|x| x.kind == k) {
        Some(x) => (0.4 + 1.2 * (x.weight / top), x.met),
        None => (1.0, false),
    }
}

/// What the line did to him, as feelings: every hit on him (or, when his
/// family answers for him, on them), your yes or no to his ask, a decision
/// on him, your word on his future, and how he took an offer.
fn sources(w: &World, him: Them, who: Them, open: &Open, t: &Turn, wants: &[Want], acts: &[Act]) -> Vec<Source> {
    use super::super::ear::{How, Item, Reply};
    use super::super::terms::{Decision, Weighed};
    use super::super::wants::WantKind;
    use crate::world::folk::future::Word;
    let hot = makeup::makeup(w, who).temper >= HOT_TEMPER;
    let mut out = Vec::new();
    for h in t.hits.iter().filter(|h| h.hit.on == who || h.hit.on == him) {
        // How you said it is answered in kind on its own (`Turn.manner`),
        // and a fair challenge he owns (`Landing::Home`).
        if matches!(h.hit.item, Item::Manner | Item::Room | Item::Group(_)) || h.hit.how == How::Pressed {
            continue;
        }
        let net = h.trust + h.mood;
        if net.abs() < 0.002 {
            continue;
        }
        let Some((feeling, hard)) = of_hit(h.hit.how, &h.hit.item, net > 0.0, hot) else { continue };
        let Some(wt) = super::hits::weight(w, h.hit.on, &h.hit.item, wants) else { continue };
        let (about, met) = match &h.hit.item {
            Item::Want(k) => match wants.get(*k as usize) {
                Some(x) => (About::Want(x.kind), x.met),
                None => continue,
            },
            x => (About::Item(x.clone()), false),
        };
        out.push(Source { feeling, about, weighed: wt * hard, surprise: hit_surprise(w, who, h, open, met) });
    }
    let on_want = |feeling: Emotion, k: WantKind, hard: f32, surprise: Option<f32>| {
        let (wt, met) = want_weight(wants, k);
        let surprise = surprise.unwrap_or_else(|| want_surprise(feeling.good(), met));
        Source { feeling, about: About::Want(k), weighed: wt * hard, surprise }
    };
    for a in acts {
        match a {
            // Your yes or no to what he asked for.
            Act::Answer(Reply::Accept) => {
                if let Some(k) = open.asking() {
                    out.push(on_want(Emotion::Glad, k, 0.8, Some(0.5)));
                }
            }
            Act::Answer(Reply::Refuse) => {
                if let Some(k) = open.asking() {
                    out.push(on_want(Emotion::LetDown, k, 0.7, Some(0.5)));
                }
            }
            // A decision on him, nothing done until you make it so: big news
            // all the same.
            // A move he already said yes to is no news to him.
            Act::Decision(Decision::PositionMoved(to)) if matches!(who, Them::Player(id) if crate::world::folk::talks::his_move(w, id, *to)) =>
                {}
            Act::Decision(d) => {
                let (feeling, k, hard) = match d {
                    Decision::Starting => (Emotion::Glad, WantKind::Role, 0.8),
                    Decision::Benched | Decision::Suspended => (Emotion::Shaken, WantKind::Role, 0.8),
                    Decision::Redshirt => (Emotion::LetDown, WantKind::Role, 0.6),
                    Decision::PositionMoved(_) => (Emotion::Shaken, WantKind::Role, 0.5),
                    Decision::Cut | Decision::Traded | Decision::OfferPulled | Decision::CoachLetGo => {
                        (Emotion::Shaken, WantKind::Security, 1.0)
                    }
                };
                out.push(on_want(feeling, k, hard, None));
            }
            // Your word on his future (`future::plan`).
            Act::Future { word, .. } => {
                let (feeling, hard) = match word {
                    Word::Backed => (Emotion::Glad, 0.8),
                    Word::NoFuture => (Emotion::Shaken, 1.0),
                    Word::Elsewhere => (Emotion::LetDown, 0.8),
                    Word::LastChoice => (Emotion::Hurt, 0.8),
                };
                out.push(on_want(feeling, WantKind::Role, hard, None));
            }
            _ => {}
        }
    }
    // An offer: one he'd take, or would with more, on what he wants most
    // from it; a lowball a slight.
    let top = wants.iter().max_by(|a, b| a.weight.same_cmp(&b.weight)).map(|x| x.kind);
    for (_, wd) in &t.weighed {
        match (wd, top) {
            (Weighed::Yes, Some(k)) => out.push(on_want(Emotion::Glad, k, 0.8, Some(0.6))),
            (Weighed::Counter(_), Some(k)) => out.push(on_want(Emotion::Glad, k, 0.5, Some(0.5))),
            // An offer his family talks over is good news too (recruit
            // negotiation, item 6): nothing about it hurts.
            (Weighed::Later(_), Some(k)) => out.push(on_want(Emotion::Glad, k, 0.6, Some(0.5))),
            (Weighed::Lowball, _) => {
                let wt = super::hits::weight(w, who, &Item::Pride, wants).unwrap_or(0.8);
                out.push(Source {
                    feeling: if hot { Emotion::Angry } else { Emotion::Hurt },
                    about: About::Item(Item::Pride),
                    weighed: wt * 0.8,
                    surprise: 0.6,
                });
            }
            _ => {}
        }
    }
    out
}

/// How much of what he feels shows: a third for a guarded man (openness
/// 0.6), all of it for an open one (1.4), even steps between.
pub fn shows(w: &World, who: Them) -> f32 {
    shows_of(super::super::home::openness(w, who) as f32)
}

/// How much of a feeling shows at an openness (0.6-1.4).
pub fn shows_of(open: f32) -> f32 {
    (FELT_SHOWS_LEAST + (1.0 - FELT_SHOWS_LEAST) * (open - 0.6) / 0.8).clamp(FELT_SHOWS_LEAST, 1.0)
}

/// What he feels after this line (talk direction item 8): the strongest
/// thing the line did to him, by what it means to him and how much it
/// surprised him, or the feeling an earlier line left, half as strong each
/// line, when that is still the stronger. None in small talk.
pub fn felt(w: &World, him: Them, who: Them, open: &Open, t: &Turn, wants: &[Want], acts: &[Act]) -> Option<Felt> {
    let line = open.lines;
    let all: Vec<(Source, f32, f32, f32)> = sources(w, him, who, open, t, wants, acts)
        .into_iter()
        .map(|s| {
            let means = (s.weighed / MEANS_TOP).clamp(0.0, 1.0);
            let surprise = s.surprise.clamp(0.0, 1.0);
            let strength = means * (1.0 - SURPRISE_SHARE + SURPRISE_SHARE * surprise);
            (s, means, surprise, strength)
        })
        .collect();
    // The strongest thing the line did each way; a line that cheers and
    // stings at once leaves the stronger, less the other.
    let best = |good: bool| all.iter().filter(|x| x.0.feeling.good() == good).max_by(|a, b| a.3.same_cmp(&b.3));
    let new = match (best(true), best(false)) {
        (Some(a), Some(b)) if a.3 >= b.3 => Some((a, a.3 - b.3)),
        (Some(a), Some(b)) => Some((b, b.3 - a.3)),
        (Some(a), None) | (None, Some(a)) => Some((a, a.3)),
        (None, None) => None,
    }
    .filter(|x| x.1 >= FELT_FLOOR)
    .map(|((s, means, surprise, _), strength)| Felt {
        who,
        feeling: s.feeling,
        about: s.about.clone(),
        means: *means,
        surprise: *surprise,
        strength,
        shows: shows(w, who),
        line,
        now: strength,
    });
    match (new, carry(open, who)) {
        (None, c) => c,
        (Some(n), None) => Some(n),
        // The same way: the stronger holds.
        (Some(n), Some(c)) if n.feeling.good() == c.feeling.good() => Some(if n.strength >= c.now { n } else { c }),
        // The other way: they offset. Good news after a blow softens it, a
        // slight after good news takes the shine off.
        (Some(n), Some(c)) => {
            let left = n.strength - c.now;
            if left >= FELT_FLOOR {
                Some(Felt { strength: left, now: left, ..n })
            } else if -left >= FELT_TRACE {
                let k = -left / c.now;
                Some(Felt { strength: c.strength * k, now: c.now * k, ..c })
            } else {
                None
            }
        }
    }
}

/// The feeling an earlier line left with `who`, as strong as it still is
/// on this line, or None once it has faded.
pub fn carry(open: &Open, who: Them) -> Option<Felt> {
    let f = open.felt.as_ref().filter(|f| f.who == who)?;
    let now = f.at(open.lines);
    (now > 0.0).then(|| Felt { now, ..f.clone() })
}
