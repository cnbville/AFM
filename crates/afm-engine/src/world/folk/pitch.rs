//! The recruit and portal conversation (talk facts design, section 6, "How
//! a call flows"; lane L5): your home visit with a high school recruit and
//! whoever decides for him, and your call, home visit and campus sit-down
//! with a transfer, all on the fact sheet (`claims::recruit`).
//!
//! 1. **He opens on what changed** since you last spoke (an event on his
//!    sheet he hasn't talked through with you), else on where you stand:
//!    the first talk, a while since you called, your last season.
//! 2. **Each exchange** he asks about a group (what he weighs most, unless
//!    he dresses it up) or leaves you room. You get up to three answers,
//!    your best proof in that group with your staff's read of its strength;
//!    "be straight" when your proof is weak; free questions that use no
//!    exchange (what he's looking for, who decides or why he left, what his
//!    other schools tell him, how things are at home); "bring up something
//!    else", every group of yours.
//! 3. **He reacts** and says why: it is what he came for, a rival told him
//!    the same, he remembers it, it isn't his thing. His words can differ
//!    from what reached him, and your read of people decides whether you
//!    catch it.
//! 4. **A promise** for a transfer, as built (`front_office::portal`).
//! 5. **The file keeps** what he brought up, how he took each point and
//!    what he told you (`pulls`), and the school's case keeps what landed
//!    (`case`).
//!
//! A call is `case::CALL_EXCHANGES` exchanges, a sit-down
//! `case::SIT_DOWN_EXCHANGES`. Handed to your staff, the position coach
//! makes the case in one step, as every AI staff does, and brings back what
//! his own read caught.
//!
//! Lines: each part tries the design's new key first (section 8) and falls
//! back to the recruiting lines' parts and then to today's lines, so the
//! talk plays before the bank run fills the new parts. Hidden numbers (his
//! wants, the lean, the case) pick parts and never appear in a line.
//!
//! Every size here is Claude's (proposed, not confirmed); the case's cap
//! and the 3 and 6 exchanges are Cain's (2026-11-12, in `case.rs`).

use super::case::{
    self, CALL_EXCHANGES, Case, FAMILY_EXCHANGES, MESSAGE, MESSAGE_EXCHANGES, PHONE, SIT_DOWN_EXCHANGES,
};
use super::claims::{self, Ear, Family, Group, Kind, Point, Sheet, Tier};
use super::dialogue::{self, ON_CAMPUS};
use super::pledge;
use super::pulls::{Ev, Pull, Where};
use super::reach;
use super::scene::{self, Kind as Scenes, Pick, PickKind, Scene};
use super::voice::{self, Facts, Speaker};
use crate::player::{PlayingTime, Trait};
use crate::same::Same;
use crate::text::upper_first;
use crate::world::background::{Bloodline, Decider, FamilyStructure};
use crate::world::front_office::portal;
use crate::world::{Stage, World};

/// After his first question, how often an exchange opens on another
/// question of his (else he leaves you room). Proposed, not confirmed.
pub const ASK_SHARE: f64 = 0.65;
/// How far chance moves which group he asks about, against how much he
/// weighs it. Proposed, not confirmed.
pub const ASK_NOISE: f32 = 0.2;
/// The answers shown to his question. Proposed, not confirmed.
pub const ANSWERS: usize = 3;
/// He lights up at a point that lands from this much care (1.0 is a want
/// of average weight). Proposed, not confirmed.
pub const LIT_CARE: f32 = 1.15;
/// Under this much care a point isn't his thing. Proposed, not confirmed.
pub const COOL_CARE: f32 = 0.8;
/// A money-minded recruit with a handler or greed this high dresses up
/// what he wants this often: he says development (section 7, "about 1 in
/// 3"). Proposed, not confirmed.
pub const DRESS_RATE: f64 = 1.0 / 3.0;
/// The greed (1-20) from which a money-minded recruit may dress it up.
/// Proposed, not confirmed.
pub const DRESS_GREED: f64 = 14.0;
/// Recruits who keep it close: a point that reached them reads as polite.
/// Proposed, not confirmed.
pub const GUARDED_SHARE: f64 = 0.25;
/// Recruits who are polite about everything: a point that isn't their
/// thing reads as polite. Proposed, not confirmed.
pub const POLITE_SHARE: f64 = 0.3;
/// How often a read catches his words and his reaction parting, from a
/// people rating of 1 to one of 20. Proposed, not confirmed.
pub const CATCH: (f64, f64) = (0.1, 0.9);
/// He doesn't know what matters most when his top two weigh within this.
/// Proposed, not confirmed.
pub const UNSURE_GAP: f32 = 0.15;
/// He draws a line from this much care for one thing. Proposed, not
/// confirmed.
pub const DEALBREAKER: f32 = 2.0;
/// A talk after this many days of nothing opens on the silence. Proposed,
/// not confirmed.
pub const SILENCE_DAYS: i32 = 42;
/// A season of this many wins is a good year to bring up, this few a bad
/// one. Proposed, not confirmed.
pub const GOOD_YEAR: u32 = 9;
/// A bad year: this many wins or fewer. Proposed, not confirmed.
pub const BAD_YEAR: u32 = 4;
/// A talk closes warm when its case moved this much at a sit-down (half
/// on a call). Proposed, not confirmed.
pub const CLOSE_WARM: f32 = 0.01;
/// His ambition (1-20) that makes him "driven to reach the league" at
/// home. Proposed, not confirmed.
pub const AMBITIOUS: f64 = 15.0;

// The picks' codes. 709, 711, 712 and 719 keep today's meanings.
const LOOKING: u32 = 709;
const PROMISE_START: u32 = 711;
const PROMISE_ROLE: u32 = 712;
/// A transfer told how you'd use him (the promises on usage): only from
/// your words.
const PROMISE_USAGE: u32 = 713;
const LEAVE: u32 = 719;
const POINT: u32 = 7100;
const STRAIGHT: u32 = 7300;
const GROUP: u32 = 7500;
const BACK: u32 = 7509;
const ELSE: u32 = 7510;
const PROMISE_MENU: u32 = 7520;
/// Straight about a group you have no point in (7530 + the group).
const STRAIGHT_GROUP: u32 = 7530;
/// A promise to a high school recruit (lane L6): this plus its kind
/// (`pledge::Kind`).
const PROMISE_RECRUIT: u32 = 731;
/// A message about one thing that happened (lane L6): this plus the
/// event's place in the catalogue.
const NEWS: u32 = 7700;
const DECIDES: u32 = 7601;
const OTHERS: u32 = 7602;
const HOME: u32 = 7603;

/// `St.ask` for a question about a group you have no point in: this plus
/// the group.
const ASK_GROUP: u8 = 200;

/// The view the picks show (`St.nav`).
const NAV_ASKED: u8 = 0;
const NAV_MENU: u8 = 9;
const NAV_PROMISE: u8 = 8;

/// A talk's state between answers, kept in the scene's `c`.
#[derive(Clone, Copy, Debug, Default)]
struct St {
    /// Exchanges used.
    used: u8,
    /// The point his question is about (`Kind::ALL` place + 1), `ASK_GROUP`
    /// + the group when you have no point in it, 0 when he left you room.
    ask: u8,
    /// What the picks show: his question, a group (1-7), the group menu,
    /// the promise.
    nav: u8,
    /// Free questions asked: what he's after, who decides (why he left),
    /// the others, home.
    free: u8,
    /// Answers given straight in this talk.
    straight: u8,
    /// Groups he asked about.
    asked: u8,
    /// Groups you made a point in.
    made: u8,
    /// 1 once the talk has wound down to the promise.
    stage: u8,
}

impl St {
    fn of(s: &Scene) -> St {
        let c = s.c.max(0) as u64;
        St {
            used: (c & 0xF) as u8,
            ask: (c >> 4 & 0xFF) as u8,
            nav: (c >> 12 & 0xF) as u8,
            free: (c >> 16 & 0xF) as u8,
            straight: (c >> 20 & 0xFF) as u8,
            asked: (c >> 28 & 0x7F) as u8,
            made: (c >> 36 & 0x7F) as u8,
            stage: (c >> 44 & 0x3) as u8,
        }
    }
    fn put(self, s: &mut Scene) {
        s.c = ((self.used as u64 & 0xF)
            | (self.ask as u64) << 4
            | (self.nav as u64 & 0xF) << 12
            | (self.free as u64 & 0xF) << 16
            | (self.straight as u64) << 20
            | (self.asked as u64 & 0x7F) << 28
            | (self.made as u64 & 0x7F) << 36
            | (self.stage as u64 & 0x3) << 44) as i64;
    }
}

/// Who the talk is with, and where.
struct Talk {
    i: usize,
    id: u32,
    j: usize,
    transfer: bool,
    ear: Ear,
    at: Where,
    scene: Scenes,
    /// The group his family called about (lane L6): their question first.
    lead: Option<Group>,
}

impl Talk {
    fn phone(&self) -> bool {
        self.at == Where::Call
    }
    fn scale(&self) -> f32 {
        match self.at {
            Where::Call => PHONE,
            Where::Message => MESSAGE,
            _ => 1.0,
        }
    }
    fn limit(&self) -> u8 {
        (match (self.scene, self.at) {
            (_, Where::Message) => MESSAGE_EXCHANGES,
            (Scenes::FamilyCall, _) => FAMILY_EXCHANGES,
            (_, Where::Call) => CALL_EXCHANGES,
            _ => SIT_DOWN_EXCHANGES,
        }) as u8
    }
    fn setting(&self) -> &'static str {
        match self.at {
            Where::Call => "call",
            Where::Message => "message",
            _ => "visit",
        }
    }
    /// A sit-down: a living room, or your office at the end of a visit.
    fn sit_down(&self) -> bool {
        matches!(self.at, Where::Home | Where::Campus)
    }
    /// He speaks for himself: a transfer, and a recruit on the phone or in
    /// a message.
    fn himself(&self) -> bool {
        self.transfer || self.ear == Ear::Himself
    }
}

fn talk(w: &World, s: &Scene) -> Option<Talk> {
    let id = s.a as u32;
    let i = super::person(w, id)?;
    let j = s.b as usize;
    if j >= w.programs.len() {
        return None;
    }
    let (transfer, ear, at) = match s.kind {
        Scenes::HomeVisit => (false, Ear::Decider, Where::Home),
        Scenes::PortalCall => (true, Ear::Himself, Where::Call),
        Scenes::PortalVisit => (true, Ear::Himself, if s.f[1] == ON_CAMPUS { Where::Campus } else { Where::Home }),
        Scenes::RecruitCall => (false, Ear::Himself, Where::Call),
        Scenes::RecruitMessage => (false, Ear::Himself, Where::Message),
        Scenes::FamilyCall => (false, Ear::Decider, Where::Call),
        Scenes::OfficialTalk => (false, Ear::Decider, Where::Campus),
        _ => return None,
    };
    let lead = reach::family_about(s).map(|x| x.1);
    Some(Talk { i, id, j, transfer, ear, at, scene: s.kind, lead })
}

/// Why there is nothing left to talk about, if so.
fn over(w: &World, t: &Talk) -> Option<&'static str> {
    let p = &w.people[t.i];
    if t.transfer {
        p.cal.portal.is_none().then_some("He has made his choice: there is nothing left to talk about.")
    } else {
        (p.stage != Stage::HighSchool || p.cal.signed.is_some())
            .then_some("He has signed: there is nothing left to talk about.")
    }
}

fn you(w: &World) -> Option<usize> {
    w.career.as_ref().map(|c| c.coach)
}

/// Who speaks for him: a transfer himself; at a high school recruit's
/// home whoever decides, in that voice. Only a parent carries the parent
/// tag; a grandparent who raised him keeps the family's style (loud,
/// online, calm) but is never the parent who isn't around; a trainer and a
/// recruit who decides himself speak in neither.
fn speaker(w: &World, t: &Talk) -> Speaker {
    // He speaks for himself (on the phone, in a message, a transfer): the
    // lines his family says about him ("We want to know he'll be better
    // when he leaves. How?") are not his (Cain 2026-11-22).
    if t.himself() {
        let mut sp = Speaker::player(w, t.i);
        sp.tags.push("himself");
        return sp;
    }
    const STYLE: [&str; 4] = ["loud", "online", "calm", "absent"];
    let mut sp = Speaker::parent(w, t.i);
    match w.people[t.i].family.decider {
        Decider::Himself => {
            sp.tags.retain(|x| *x != "parent" && !STYLE.contains(x));
            sp.tags.push("himself");
        }
        Decider::Grandparent => {
            sp.tags.retain(|&x| x != "parent" && x != "absent");
            sp.tags.push("grandparent");
        }
        Decider::Handler => {
            sp.tags.retain(|x| *x != "parent" && !STYLE.contains(x));
            sp.tags.push("handler");
        }
        Decider::Parent => {}
    }
    sp
}

/// "does" or "do" after who decides ("His parents do the talking").
fn verb(who: &str, one: &'static str, many: &'static str) -> &'static str {
    if who == "His parents" { many } else { one }
}

/// The pronoun for whoever decides for him (`dialogue::decider_words`):
/// "They" for his parents, and for a guardian or trainer the game draws no
/// sex for.
fn caller_pronoun(who: &str) -> &'static str {
    match who {
        "His mother" | "His grandmother" => "She",
        "His father" => "He",
        _ => "They",
    }
}

/// The name on his side's lines.
/// Who says his side's lines, by the name a typed talk gives the same
/// person (`persona::talk::channels::name`): the opening read "Him: That
/// ship has sailed", the typed talk's own replies came under his name, and
/// the voice, seeing "Him" in the talk so far, took the opening for
/// someone else's and greeted the coach as if they'd never spoken (Cain
/// 2026-11-22).
fn who(w: &World, t: &Talk) -> String {
    use super::persona::{Them, talk::channels};
    let p = &w.people[t.i];
    if t.himself() || p.family.decider == Decider::Himself {
        p.name.clone()
    } else {
        channels::name(w, Them::Kin(t.id, 0))
    }
}

fn first(n: &str) -> String {
    n.split_whitespace().next().unwrap_or(n).to_string()
}

/// The facts every line of the talk may use: his first name, your school,
/// you, his position.
fn base(w: &World, t: &Talk) -> Facts {
    let p = &w.people[t.i];
    let me = scene::your_name(w);
    let last = crate::world::names::surname_of(&me).to_string();
    Facts::new()
        .with("name", first(&p.name))
        .with("team", w.program_name(t.j).to_string())
        .with("coach", format!("Coach {last}"))
        .with("you", last)
        .with("pos", p.player.position.to_string())
}

/// One line from the first part in `keys` the speaker can say.
fn say(w: &mut World, s: &Scene, k: u64, keys: &[String], sp: &Speaker, f: &Facts) -> Option<String> {
    let mut pen = scene::pen(w, s, k);
    let out = keys.iter().find_map(|key| pen.part(key, sp, f)).map(|x| voice::tidy(&x));
    pen.put(w);
    out
}

/// The point a pick stands on, by its place in the catalogue.
fn kind_at(n: u32) -> Option<Kind> {
    Kind::ALL.get(n as usize).copied()
}

fn place_of(k: Kind) -> u32 {
    Kind::ALL.iter().position(|&x| x == k).unwrap_or(0) as u32
}

/// His words for a group, when he tells you what he weighs.
fn told_words(g: Group) -> &'static str {
    match g {
        Group::PlayingTime => "playing time",
        Group::Money => "the money",
        Group::School => "the school",
        Group::Home => "staying close to home",
        Group::People => "the coaches",
        Group::League => "getting to the league",
        Group::Winning => "winning",
    }
}

/// Today's pitch key for a group (the line bank's `homevisit.ask.<drive>`
/// and `portal.ask.<drive>`).
fn drive(g: Group) -> &'static str {
    match g {
        Group::PlayingTime => "playing",
        Group::Money => "nil",
        Group::School => "school",
        Group::Home => "distance",
        Group::People => "family",
        Group::League => "development",
        Group::Winning => "winning",
    }
}

/// The recruiting lines' aspect a point's reaction can borrow.
fn aspect(k: Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Stadium => "atmosphere",
        Kind::Exposure => "brand",
        Kind::AfterFootball => "campus",
        Kind::Conference => "conference",
        Kind::Buildings => "facilities",
        Kind::Tenure | Kind::YourGuys => "prestige",
        Kind::Titles | Kind::PositionU => "tradition",
        _ => return None,
    })
}

fn bit(g: Group) -> u8 {
    1 << g as u8
}

// ---------------------------------------------------------------------------
// How he is.

fn care(w: &World, t: &Talk) -> [f32; 7] {
    claims::group_cares(&w.people[t.i], t.ear)
}

/// What he weighs most.
fn top_group(c: &[f32; 7]) -> Group {
    Group::ALL.into_iter().max_by(|a, b| c[*a as usize].same_cmp(&c[*b as usize]).then(b.cmp(a))).unwrap()
}

/// He follows the money and says development (section 7): money-minded,
/// with a handler or greed of `DRESS_GREED`, about `DRESS_RATE` of them.
fn dresser(w: &World, t: &Talk) -> bool {
    let p = &w.people[t.i];
    let c = care(w, t);
    if top_group(&c) != Group::Money {
        return false;
    }
    let handler = t.ear == Ear::Decider && p.family.decider == Decider::Handler;
    // hidden: his greed is a gate only.
    let greedy = p.player.personality.traits.get(Trait::Greed) >= DRESS_GREED;
    (handler || greedy) && super::roll(w, 0xD2E5, p.player.id as u64) < DRESS_RATE
}

fn guarded(w: &World, t: &Talk) -> bool {
    super::roll(w, 0x6A2D, w.people[t.i].player.id as u64) < GUARDED_SHARE
}

fn polite(w: &World, t: &Talk) -> bool {
    super::roll(w, 0x9017, w.people[t.i].player.id as u64) < POLITE_SHARE
}

/// What a point did, and what he says it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Took {
    /// It reached him.
    Lit,
    /// It landed, without moving him much.
    Flat,
    /// He cares and didn't believe you (you oversold it).
    Doubted,
    /// It isn't his thing.
    Cool,
    /// Words only: polite.
    Polite,
}

fn truth(care: f32, lean: f32, tier: Tier) -> Took {
    if care < COOL_CARE {
        Took::Cool
    } else if tier == Tier::Weak && care > 1.0 && lean <= 0.0 {
        Took::Doubted
    } else if lean > 0.0 && care >= LIT_CARE {
        Took::Lit
    } else {
        Took::Flat
    }
}

/// What he says a point did: the same, unless he dresses up the money,
/// keeps it close or is polite about everything.
fn shown(w: &World, t: &Talk, g: Group, truth: Took) -> Took {
    if dresser(w, t) {
        if g == Group::Money && truth == Took::Lit {
            return Took::Cool;
        }
        if g == Group::League {
            return Took::Lit;
        }
    }
    match truth {
        Took::Lit if guarded(w, t) => Took::Polite,
        Took::Cool if polite(w, t) => Took::Polite,
        x => x,
    }
}

/// Whether a read catches his words parting from his reaction: your own
/// people rating, or the coach's when your staff has the talk.
fn catches(w: &World, coach: Option<usize>, salt: u64) -> bool {
    let r = match coach {
        Some(c) => w.coaches[c].measured().relationships,
        None => w.your_ability().map_or(10.0, |a| a.relationships),
    };
    let p = CATCH.0 + (CATCH.1 - CATCH.0) * ((r - 1.0) / 19.0).clamp(0.0, 1.0);
    super::roll(w, 0xCA7C ^ salt, w.today.0 as u64) < p
}

/// The evidence his words leave on the file.
fn words_ev(x: Took) -> Ev {
    match x {
        Took::Lit => Ev::TookWell,
        Took::Doubted => Ev::Doubted,
        Took::Cool => Ev::Cool,
        Took::Flat | Took::Polite => Ev::Polite,
    }
}

/// A row on his file.
fn note(w: &mut World, t: &Talk, group: u8, ev: Ev, by: Option<usize>) {
    let today = w.today;
    let decider = super::pulls::decider_rows(w, t.i) && t.ear == Ear::Decider;
    let from = if by.is_some() { Where::Staff } else { t.at };
    w.folk.pulls.note(today, Pull { who: t.id, group, ev, from, on: today, by, decider });
}

/// The case this talk adds to.
fn case_for<'a>(w: &'a mut World, t: &Talk) -> Option<&'a mut Case> {
    if t.transfer { portal::case_mut(w, t.id) } else { Some(case::case_mut(w, t.i, t.j)) }
}

/// What reaches him from what your staff can back up, for a staff's case
/// in one step.
fn backing(w: &World, t: &Talk) -> [f64; 7] {
    if t.transfer {
        let (role, nil) = portal::place(w, t.i, t.j);
        case::transfer_backing(w, t.i, t.j, role, nil)
    } else {
        case::backing(w, t.i, t.j)
    }
}

// ---------------------------------------------------------------------------
// Your words.

fn tier_words(t: Tier) -> &'static str {
    match t {
        Tier::Elite => "the best on his list",
        Tier::Strong => "among the best on his list",
        Tier::Fair => "the middle of his list",
        Tier::Weak => "weak next to his list: you'd be overselling it",
    }
}

fn commas(s: &str) -> String {
    let Ok(n) = s.parse::<i64>() else { return s.to_string() };
    let d = n.abs().to_string();
    let mut out = String::new();
    for (k, c) in d.chars().enumerate() {
        if k > 0 && (d.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// Your point in your own words when the bank has none for it: what the
/// fact is, and how it stands on his list. Only what the sheet holds.
fn claim_words(pt: &Point, tier: Tier) -> String {
    // A fact the words need and the point lacks: plain words instead, never
    // a sentence with a hole in it.
    let missing = std::cell::Cell::new(false);
    let g = |h: &str| match pt.get(h).filter(|x| !x.is_empty()) {
        Some(x) => x.to_string(),
        None => {
            missing.set(true);
            String::new()
        }
    };
    let n = |h: &str| match pt.get(h).and_then(|x| x.parse::<i64>().ok()) {
        Some(x) => x,
        None => {
            missing.set(true);
            0
        }
    };
    let opt = |h: &str| pt.get(h).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    let spot = g("spot");
    let said = match pt.kind {
        Kind::Room => match pt.check("depth") {
            Some("thin") => format!(
                "We're thin at {spot}: {} coming back for {} starting spots. You'd compete from day one.",
                n("staying"),
                n("starters")
            ),
            Some("crowded") => {
                format!("We have {} at {spot} coming back. You'd have to earn it, and you can.", n("staying"))
            }
            Some("open") => {
                format!("We have {} at {spot} coming back, and none of them keeps you off the field.", n("staying"))
            }
            _ => format!("There's room at {spot}: {} coming back and {} moving on.", n("staying"), n("leaving")),
        },
        Kind::Role => match pt.check("role") {
            Some("starter") => format!("We see you starting at {spot}."),
            Some("rotation") => format!("We see you in the rotation at {spot} from the start."),
            _ => format!("You'd come in as depth at {spot} and push from there."),
        },
        Kind::QbRivals => match pt.get("rival") {
            Some(r) => format!("{r} is in the room. Beat him out and the job is yours."),
            None => "No quarterback here stands between you and the job.".into(),
        },
        Kind::Scheme => {
            if pt.is("new", "yes") {
                format!("We're putting in {}, and a {spot} like you fits it.", g("system"))
            } else {
                format!("We run {}. Let me show you where a {spot} fits it.", g("system"))
            }
        }
        Kind::OfferRate => match pt.check("gap") {
            Some("over") => format!("Our offer is over the going rate at {spot}."),
            Some("at") => format!("Our offer is right at the going rate at {spot}."),
            _ => "Our offer is real, and it's in writing.".into(),
        },
        Kind::OfferOthers => "Put our offer next to the others before you decide.".into(),
        Kind::FamilyNeed => "This offer can take some weight off your family.".into(),
        Kind::Brand => {
            if pt.is("name", "big") {
                "You have a name already. Here it grows.".into()
            } else {
                "You've built a following. We'll help you grow it.".into()
            }
        }
        Kind::Degree => match pt.check("academics") {
            Some("top") | Some("research") => {
                format!("A degree from {} opens doors for the rest of your life.", g("school"))
            }
            _ => format!("You'll leave {} with a degree.", g("school")),
        },
        Kind::Support => "Our academic people will keep you on track and eligible.".into(),
        Kind::AfterFootball => {
            format!("Life after football starts here: {} and {} look after their own.", g("school"), g("town"))
        }
        Kind::Drive => {
            if pt.is("drive", "day") {
                format!("{} is {} miles from here. Your family can make every home game.", g("home"), n("miles"))
            } else {
                format!("It's about {} hours to {}. We'll help your family get here.", n("hours"), g("home"))
            }
        }
        Kind::ChildhoodTeam => format!("You grew up cheering for {}. Now you can wear it.", g("school")),
        Kind::HomeState => format!("Stay home. Play in front of {}.", g("state")),
        Kind::HsMates => format!("{} from {} are here already. You'd walk in with friends.", g("names"), g("hs")),
        Kind::Brother => format!("Your brother is here at {}.", g("school")),
        Kind::Tenure => match pt.check("seat") {
            Some("long") => format!("I've been here {}. I'm not going anywhere.", g("seasons")),
            Some("new") => "I'm new here, and I'm building this around players like you.".into(),
            Some("hot") => "People talk about my job. I'm here to win now, and I need players like you.".into(),
            Some("ending") => {
                "My contract runs through this season. I plan on being here a lot longer than that, and I want you in on it."
                    .into()
            }
            Some("interim") => {
                "I'm the interim head coach. I'm coaching for this job, and I want to build it with players like you."
                    .into()
            }
            _ => format!("I've been here {}, and we're just getting started.", g("seasons")),
        },
        Kind::PositionCoach => {
            let mut x = format!("{} would coach you. He has been doing it {} years", g("pc"), n("years"));
            if opt("picks") > 0 {
                x.push_str(&format!(" and has sent {} to the league", opt("picks")));
            }
            x.push('.');
            if let (Some(b), Some(r)) = (pt.get("best"), pt.get("best_round")) {
                x.push_str(&format!(" {b} went in the {r} round."));
            }
            x
        }
        Kind::Coordinator => {
            let mut x = format!("{} runs our {}", g("coord"), g("side"));
            match opt("drafted") {
                0 => x.push_str(", and he'll coach you hard."),
                d => x.push_str(&format!(". {d} of his players went to the league in the last ten drafts.")),
            }
            if let (Some(b), Some(r)) = (pt.get("best"), pt.get("best_round")) {
                x.push_str(&format!(" {b} went in the {r} round."));
            }
            x
        }
        Kind::HsCoachTie => match pt.get("hs_coach") {
            Some(c) => format!("{c} and I go back. {} kids do well here.", g("hs")),
            None => format!("{} kids do well here.", g("hs")),
        },
        Kind::YourWord => "Ask anyone I've coached: when I promise something, I keep it.".into(),
        Kind::WhyLeft => match pt.check("why") {
            Some("coaching_change") => "Your coach left. I'm not going anywhere.".into(),
            Some("money") => "You want to be paid what you're worth. Let's talk about that.".into(),
            Some("move_up") => "You want to play at a higher level. This is it.".into(),
            Some("bigger_stage") => "You want a bigger stage. Come see ours.".into(),
            Some("graduate") => "You have your degree and a year to play. Make it count here.".into(),
            Some("playing_time") | Some("depth_chart") | Some("cut") => {
                "You want to play. Here you'll get your shot.".into()
            }
            _ => "You want a fresh start. This is the place for it.".into(),
        },
        Kind::PicksAtPosition => format!(
            "We've had {} at {spot} drafted in ten years. {} went in the {} round.",
            g("picks_words"),
            g("best"),
            g("best_round")
        ),
        Kind::PicksOverall => {
            let mut x = format!("We've had {} drafted in the last three drafts", g("picks_words"));
            if opt("first_round") > 0 {
                x.push_str(&format!(", {} in the first round", opt("first_round")));
            }
            x.push('.');
            x
        }
        Kind::YourGuys => format!("I've coached {} players who made the league: {}.", n("guys"), g("names")),
        Kind::PositionU => format!("They call us {}. There's a reason.", g("u")),
        Kind::ProDay => format!("{} NFL clubs came to our pro day.", n("clubs")),
        Kind::Titles => {
            if opt("titles") > 0 {
                format!("We've won {} national titles here.", opt("titles"))
            } else if opt("conference_titles") > 0 {
                format!("We've won {} conference titles here.", opt("conference_titles"))
            } else if pt.get("last_record").is_some() {
                format!("We went {} last season.", g("last_record"))
            } else {
                "There's a tradition here. You feel it the first day on campus.".into()
            }
        }
        Kind::TitleOdds => match pt.check("level") {
            Some("contender") => "We're playing for a title this year.".into(),
            Some("in_the_hunt") => "We're in the hunt this year.".into(),
            _ => "We're building something you can be part of.".into(),
        },
        Kind::Stadium => format!("{} people fill our place in {} on Saturdays.", commas(&g("seats")), g("town")),
        Kind::Exposure => {
            if pt.is("power", "yes") {
                "We're on national TV most Saturdays. Scouts see every snap.".into()
            } else {
                "Our games are on TV, and the scouts know where to find us.".into()
            }
        }
        Kind::Conference => format!("You'd play in the {} every week.", g("conference")),
        Kind::Rival => match pt.check("series") {
            Some("ahead") => format!("{} against {}: we lead that series.", g("game"), g("rival")),
            _ => format!("{} against {} is the game of the year here.", g("game"), g("rival")),
        },
        Kind::Buildings => {
            if pt.is("stage", "open") {
                format!("We just opened {}.", g("building"))
            } else {
                format!("{} opens in {}.", g("building"), n("opens"))
            }
        }
        _ => format!("Let me tell you about {}.", crate::text::lower(pt.kind.group().map_or("us", |g| g.name()))),
    };
    let said = if missing.get() {
        format!("Let me tell you about {}.", crate::text::lower(pt.kind.group().map_or("us", |g| g.name())))
    } else {
        said
    };
    let tail = match (pt.proof.is_some(), tier) {
        (true, Tier::Elite) => " Nobody on your list can match that.",
        (true, Tier::Strong) => " Few on your list can.",
        _ => "",
    };
    format!("{said}{tail}")
}

/// Your honest answer when your proof is weak, when the bank has none.
fn straight_words(pt: &Point) -> String {
    group_straight_words(pt.kind.group())
}

fn group_straight_words(g: Option<Group>) -> String {
    let g = crate::text::lower(g.map_or("this", |g| g.name()));
    format!("I'll be straight with you: on {g}, others on your list can show you more than we can.")
}

/// "Be straight" about a group you have no point in.
fn straight_group_pick(w: &World, s: &Scene, t: &Talk, g: Group) -> Pick {
    let me = Speaker::you(w);
    let f = base(w, t);
    let look = voice::Look::new(w, (s.id as u64) << 16 ^ 0x5760 ^ g as u64);
    let words = [format!("recruit.pitch.straight.{}", g.key()), "recruit.pitch.straight.any".to_string()]
        .iter()
        .find_map(|k| look.part(k, &me, &f))
        .map(|x| voice::tidy(&x))
        .unwrap_or_else(|| group_straight_words(Some(g)));
    Pick {
        label: format!("\"{words}\""),
        mv: "Be straight".into(),
        tone: "calm".into(),
        hint: "You have nothing to show him there. No pull, and he believes your word a little more.".into(),
        code: STRAIGHT_GROUP + g as u32,
        ..Pick::default()
    }
}

/// Your words for a point: the bank's part for it and your proof, else your
/// own.
fn pitch_words(w: &World, s: &Scene, t: &Talk, pt: &Point, tier: Tier, straight: bool) -> String {
    let me = Speaker::you(w);
    let f = pt.facts(&base(w, t));
    let g = pt.kind.group().map_or("any", |g| g.key());
    let keys: Vec<String> = if straight {
        vec![
            format!("recruit.pitch.straight.{}", pt.kind.key()),
            format!("recruit.pitch.straight.{g}"),
            "recruit.pitch.straight.any".into(),
        ]
    } else {
        vec![format!("recruit.pitch.{}.{}", pt.kind.key(), tier.key())]
    };
    let look = voice::Look::new(w, (s.id as u64) << 16 ^ place_of(pt.kind) as u64 ^ (straight as u64) << 12);
    let said = keys
        .iter()
        .find_map(|k| look.part(k, &me, &f))
        .map(|x| voice::tidy(&x))
        .unwrap_or_else(|| if straight { straight_words(pt) } else { claim_words(pt, tier) });
    match developed_words(&look, &me, &f, pt) {
        Some(more) if !straight => format!("{said} {more}"),
        _ => said,
    }
}

/// Your record with kids rated like him, after your picks at his position
/// (developer's loop lane DL9): how many came in at or under your line,
/// and how many of those nobody else offered. None when none did.
fn developed_words(look: &voice::Look, me: &Speaker, f: &Facts, pt: &Point) -> Option<String> {
    let n = |h: &str| pt.get(h).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    if pt.kind != Kind::PicksAtPosition || n("low") == 0 {
        return None;
    }
    let key = if n("alone") > 0 { "recruit.pitch.developed.alone" } else { "recruit.pitch.developed" };
    let plain = || {
        let low = crate::text::upper_first(pt.get("low_words").unwrap_or_default());
        let line = pt.get("stars_line").unwrap_or("three stars");
        match n("alone") {
            0 => format!("{low} of them came in as {line} or fewer."),
            _ => format!(
                "{low} of them came in as {line} or fewer, and {} had no other offer.",
                pt.get("alone_words").unwrap_or_default()
            ),
        }
    };
    Some(look.part(key, me, f).map(|x| voice::tidy(&x)).unwrap_or_else(plain))
}

/// Your staff's note on a point: its read of your proof and, once his file
/// has it, how much the group seems to matter to him.
fn point_hint(w: &World, t: &Talk, pt: &Point, tier: Tier) -> String {
    let mut h = if pt.proof.is_some() {
        format!("Your staff reads this as {}.", tier_words(tier))
    } else {
        "His own story: no school's proof to grade.".to_string()
    };
    if let Some(g) = pt.kind.group() {
        let file = super::pulls::file(w, t.i);
        if let Some(k) = file.iter().position(|r| r.group == g && r.rows > 0) {
            let r = file[k];
            if k < 2 && r.score > 0.0 {
                h.push_str(" His file says it matters to him.");
            } else if r.score < 0.0 {
                h.push_str(" His file says it isn't his thing.");
            }
            if r.conflict {
                h.push_str(" His words and his reactions disagree on it.");
            }
        }
    }
    h
}

// ---------------------------------------------------------------------------
// The talk.

/// Your points he can hear today: the known ones on the sheet, not made
/// already in this talk (the scene `talk`: a call left open overnight is
/// still one talk, a call and a sit-down on one day are two).
fn on_table<'a>(w: &World, t: &Talk, talk: u32, sheet: &'a Sheet) -> Vec<&'a Point> {
    let today = w.today;
    sheet
        .points
        .iter()
        .filter(|p| p.known && matches!(p.kind.family(), Family::Pitch(_)))
        .filter(|p| !w.folk.talked.in_talk(today, talk, t.id, p))
        .collect()
}

/// A group's points, your best proof first.
fn best_in<'a>(pts: &[&'a Point], g: Group) -> Vec<&'a Point> {
    let mut v: Vec<&Point> = pts.iter().copied().filter(|p| p.kind.group() == Some(g)).collect();
    v.sort_by(|a, b| {
        let (x, y) = (a.tier().unwrap_or(Tier::Fair), b.tier().unwrap_or(Tier::Fair));
        let (sx, sy) = (a.proof.map_or(0.0, |p| p.strength), b.proof.map_or(0.0, |p| p.strength));
        y.cmp(&x).then(sy.same_cmp(&sx)).then(a.kind.cmp(&b.kind))
    });
    v
}

fn point_pick(w: &World, s: &Scene, t: &Talk, pt: &Point) -> Pick {
    let tier = pt.tier().unwrap_or(Tier::Fair);
    let words = pitch_words(w, s, t, pt, tier, false);
    let g = pt.kind.group().map_or("", |g| g.name());
    Pick {
        label: format!("\"{words}\""),
        mv: g.to_string(),
        tone: "warm".into(),
        hint: point_hint(w, t, pt, tier),
        code: POINT + place_of(pt.kind),
        ..Pick::default()
    }
    .on(pt.kind.key())
}

fn straight_pick(w: &World, s: &Scene, t: &Talk, pt: &Point) -> Pick {
    let words = pitch_words(w, s, t, pt, Tier::Weak, true);
    Pick {
        label: format!("\"{words}\""),
        mv: "Be straight".into(),
        tone: "calm".into(),
        hint: "No pull, and he believes your word a little more.".into(),
        code: STRAIGHT + place_of(pt.kind),
        ..Pick::default()
    }
    .on(pt.kind.key())
}

/// The free questions, the other groups, the promise and the way out.
fn rest_picks(w: &World, t: &Talk, st: &St, out: &mut Vec<Pick>) {
    let free = |code: u32, label: &str, mv: &str, hint: &str| {
        Pick { label: label.into(), mv: mv.into(), tone: "warm".into(), hint: hint.into(), code, ..Pick::default() }
            .of(PickKind::Free)
    };
    if st.free & 1 == 0 {
        out.push(free(
            LOOKING,
            "\"Before I say anything, tell me what you're looking for.\"",
            "Ask him",
            "He tells you what he weighs. It uses no time.",
        ));
    }
    if st.free & 2 == 0 && t.scene != Scenes::FamilyCall {
        out.push(if t.transfer {
            free(DECIDES, "\"Why did you leave?\"", "Ask him", "His reason, in his words. It uses no time.")
        } else {
            free(DECIDES, "\"Who has the final say in this?\"", "Ask him", "Who decides at home. It uses no time.")
        });
    }
    if st.free & 4 == 0 {
        out.push(free(
            OTHERS,
            "\"What are the other schools telling you?\"",
            "Ask him",
            "What his other schools are selling. It uses no time.",
        ));
    }
    if st.free & 8 == 0 && !t.transfer {
        out.push(free(HOME, "\"How are things at home?\"", "Ask them", "The family's side. It uses no time."));
    }
    out.push(
        Pick {
            label: "Bring up something else".into(),
            mv: "Your points".into(),
            tone: "calm".into(),
            hint: "Every group you can speak to.".into(),
            code: ELSE,
            ..Pick::default()
        }
        .of(PickKind::Nav),
    );
    if (t.transfer && portal::promised(w, t.id).is_none()) || (!t.transfer && can_promise(w, t)) {
        out.push(
            Pick {
                label: "Make him a promise".into(),
                mv: "Promise".into(),
                tone: "firm".into(),
                hint: if t.transfer {
                    "A starting job or a real role, checked after he arrives."
                } else {
                    "A start, a role, his position, an early chance or no redshirt, checked once he's yours."
                }
                .into(),
                code: PROMISE_MENU,
                ..Pick::default()
            }
            .of(PickKind::Nav),
        );
    }
    out.push(Pick {
        label: match t.at {
            _ if t.transfer || t.phone() => "\"Think it over. Call me anytime.\"".into(),
            Where::Campus => "\"Thanks for coming. Think it over.\"".into(),
            _ => "\"Thank you for having me. Think it over.\"".into(),
        },
        mv: "Wrap up".into(),
        tone: "calm".into(),
        hint: "Ends the talk.".into(),
        code: LEAVE,
        ..Pick::default()
    });
}

fn promise_picks(w: &World, s: &mut Scene, t: &Talk, back: bool) {
    if !t.transfer {
        // A high school recruit: the five things coaches promise them.
        let pos = w.people[t.i].player.position;
        for k in pledge::Kind::ALL {
            s.picks.push(
                Pick {
                    label: k.label(pos),
                    mv: "Promise".into(),
                    tone: if k == pledge::Kind::Start { "firm" } else { "warm" }.into(),
                    hint: k.hint().into(),
                    code: PROMISE_RECRUIT + k as u32,
                    ..Pick::default()
                }
                .of(PickKind::Final),
            );
        }
        // How you'd use him (the promises on usage): only in your words,
        // so a typed line reaches it and no chip shows it.
        s.reach.push(
            Pick {
                label: pledge::Kind::Usage.label(pos),
                mv: "Promise".into(),
                tone: "firm".into(),
                hint: pledge::Kind::Usage.hint().into(),
                code: PROMISE_RECRUIT + pledge::USAGE as u32,
                ..Pick::default()
            }
            .of(PickKind::Final),
        );
    } else {
        transfer_promise_picks(s);
    }
    if back {
        s.picks.push(
            Pick {
                label: "Not yet".into(),
                mv: "Back".into(),
                tone: "calm".into(),
                hint: String::new(),
                code: BACK,
                ..Pick::default()
            }
            .of(PickKind::Nav),
        );
    }
    s.picks.push(Pick {
        label: if t.transfer { "\"Think it over. Call me anytime.\"" } else { "\"Think it over. We'll talk soon.\"" }
            .into(),
        mv: "Leave it there".into(),
        tone: "calm".into(),
        hint: String::new(),
        code: LEAVE,
        ..Pick::default()
    });
}

/// A transfer's two promises, as built.
fn transfer_promise_picks(s: &mut Scene) {
    s.picks.push(
        Pick {
            label: "\"You'll start for us. You have my word.\"".into(),
            mv: "Promise a starting job".into(),
            tone: "firm".into(),
            hint: "Checked after his first game with you.".into(),
            code: PROMISE_START,
            ..Pick::default()
        }
        // A promise binds you: a typed line that reaches it is asked first.
        .of(PickKind::Final),
    );
    s.picks.push(
        Pick {
            label: "\"You'll have a real role, every week.\"".into(),
            mv: "Promise a real role".into(),
            tone: "warm".into(),
            hint: "Checked at the season's end.".into(),
            code: PROMISE_ROLE,
            ..Pick::default()
        }
        .of(PickKind::Final),
    );
    s.reach.push(
        Pick {
            label: "\"Here's how we'll use you.\"".into(),
            mv: "Promise".into(),
            tone: "firm".into(),
            hint: "Checked game by game, from the play log.".into(),
            code: PROMISE_USAGE,
            ..Pick::default()
        }
        .of(PickKind::Final),
    );
}

/// The picks for where the talk stands.
fn picks(w: &World, s: &mut Scene, t: &Talk, st: &St, sheet: &Sheet) {
    s.picks.clear();
    s.reach.clear();
    let pts = on_table(w, t, s.id, sheet);
    let mut out: Vec<Pick> = Vec::new();
    if st.nav == NAV_PROMISE || st.stage == 1 {
        promise_picks(w, s, t, st.stage == 0);
        return;
    }
    // A message: you name one thing (lane L6).
    if t.at == Where::Message && !(1..=7).contains(&st.nav) {
        return message_picks(w, s, t, &pts, sheet);
    }
    if (1..=7).contains(&st.nav) {
        let g = Group::ALL[st.nav as usize - 1];
        let v = best_in(&pts, g);
        for p in &v {
            out.push(point_pick(w, s, t, p));
        }
        if let Some(p) = v.first().filter(|p| p.tier() == Some(Tier::Weak)) {
            out.push(straight_pick(w, s, t, p));
        }
        out.push(
            Pick { label: "Back".into(), mv: "Back".into(), tone: "calm".into(), code: BACK, ..Pick::default() }
                .of(PickKind::Nav),
        );
    } else if st.nav == NAV_MENU || st.ask == 0 {
        for g in Group::ALL {
            let n = pts.iter().filter(|p| p.kind.group() == Some(g)).count();
            if n == 0 {
                continue;
            }
            out.push(
                Pick {
                    label: g.name().into(),
                    mv: "Bring up".into(),
                    tone: "calm".into(),
                    hint: format!("{n} point{} you can make.", if n == 1 { "" } else { "s" }),
                    code: GROUP + g as u32,
                    ..Pick::default()
                }
                .of(PickKind::Nav),
            );
        }
        if st.nav == NAV_MENU && st.ask != 0 {
            out.push(
                Pick {
                    label: "Back to his question".into(),
                    mv: "Back".into(),
                    tone: "calm".into(),
                    code: BACK,
                    ..Pick::default()
                }
                .of(PickKind::Nav),
            );
        }
        let mut rest = Vec::new();
        rest_picks(w, t, st, &mut rest);
        out.extend(rest.into_iter().filter(|p| p.code != ELSE));
    } else {
        let (asked, g) = match st.ask.checked_sub(ASK_GROUP) {
            Some(k) => (None, Group::ALL[k as usize % 7]),
            None => {
                let k = kind_at(st.ask as u32 - 1);
                (k, k.and_then(Kind::group).unwrap_or(Group::PlayingTime))
            }
        };
        let v = best_in(&pts, g);
        for p in v.iter().take(ANSWERS) {
            out.push(point_pick(w, s, t, p));
        }
        if v.is_empty() {
            out.push(straight_group_pick(w, s, t, g));
        } else if v.first().is_some_and(|p| p.tier() == Some(Tier::Weak)) {
            // Straight about the point he asked, or your best one.
            if let Some(p) = asked.and_then(|k| pts.iter().find(|p| p.kind == k)).or(v.first()) {
                out.push(straight_pick(w, s, t, p));
            }
        }
        rest_picks(w, t, st, &mut out);
    }
    for p in &pts {
        let code = POINT + place_of(p.kind);
        if !out.iter().any(|x| x.code == code) {
            s.reach.push(point_pick(w, s, t, p));
        }
    }
    // A promise you could make from here is in reach of a typed line too
    // (live talks lane 10): "you'll start as a freshman" lands on the
    // promise it means, asked first, as the menu's chip would.
    if out.iter().any(|p| p.code == PROMISE_MENU) {
        let mut v = s.clone();
        v.picks.clear();
        v.reach.clear();
        promise_picks(w, &mut v, t, false);
        s.reach.extend(v.picks.into_iter().chain(v.reach).filter(|p| p.kind == PickKind::Final));
    }
    s.picks = out;
}

/// The promise a typed line means, by the reader's kind (live talks lane
/// 10; the promise design, section 9): for a high school recruit one of
/// the five (a start, a role, his position, an early chance, no redshirt),
/// for a transfer a starting job or a real role. Its code, when the talk
/// can reach it now (`scene::options`), else none.
pub fn typed_promise(s: &Scene, kind: &str) -> Option<u32> {
    let hs = match kind {
        "start" | "ahead_of" => Some(pledge::Kind::Start),
        "role" | "touches" | "place" => Some(pledge::Kind::Role),
        "position" => Some(pledge::Kind::Position),
        "early_chance" => Some(pledge::Kind::Early),
        "no_redshirt" => Some(pledge::Kind::NoRedshirt),
        _ => None,
    };
    // How you'd use him: only from your words, never a chip, so it is
    // reachable wherever the five are.
    if kind == "usage" {
        let codes = [PROMISE_RECRUIT + pledge::USAGE as u32, PROMISE_USAGE];
        return scene::options(s).into_iter().map(|p| p.code).find(|c| codes.contains(c));
    }
    let transfer = match kind {
        "start" | "ahead_of" => Some(PROMISE_START),
        "role" | "touches" | "place" => Some(PROMISE_ROLE),
        _ => None,
    };
    let codes = [hs.map(|k| PROMISE_RECRUIT + k as u32), transfer];
    scene::options(s).into_iter().map(|p| p.code).find(|c| codes.contains(&Some(*c)))
}

/// The talking point a pick in a recruit's talk stands on, when it is a
/// point you make (live talks lane 10: the writer's card reads his
/// reaction to it).
pub fn point_of(code: u32) -> Option<Kind> {
    (POINT..STRAIGHT).contains(&code).then(|| kind_at(code - POINT)).flatten()
}

/// The group he asks about next (section 7, "What he brings up"): what he
/// weighs most among those not asked yet and not already answered in this
/// talk (with a little chance), whether or not you have a point in it;
/// after his first question, never one that isn't his thing. A dresser
/// asks about the league where he means money; a guarded recruit asks what
/// sounds good, whatever he weighs.
fn asks(w: &World, t: &Talk, asked: u8, made: u8, seed: u64) -> Option<Group> {
    let mut c = care(w, t);
    if dresser(w, t) {
        c[Group::League as usize] = c[Group::League as usize].max(c[Group::Money as usize]);
        c[Group::Money as usize] = c[Group::Money as usize].min(COOL_CARE * 0.9);
    } else if guarded(w, t) {
        c = [1.0; 7];
    }
    let first = asked == 0;
    Group::ALL
        .into_iter()
        .filter(|&g| asked & bit(g) == 0 && made & bit(g) == 0 && (first || c[g as usize] >= COOL_CARE))
        .map(|g| {
            let x = c[g as usize] * (1.0 + ASK_NOISE * crate::game::talk::normal(seed, g as u64) as f32);
            (x, g)
        })
        .max_by(|a, b| a.0.same_cmp(&b.0).then(b.1.cmp(&a.1)))
        .map(|x| x.1)
}

/// The next exchange: he asks about a group or leaves you room, until the
/// talk's exchanges are used.
fn next_beat(w: &mut World, s: &mut Scene, t: &Talk, mut st: St) {
    if st.used >= t.limit() {
        return wrap_up(w, s, t, st);
    }
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let pts = on_table(w, t, s.id, &sheet);
    if pts.is_empty() {
        return wrap_up(w, s, t, st);
    }
    let firsts = st.asked == 0;
    let ask_now = firsts || super::roll(w, 0xA5C ^ (s.id as u64) << 8, st.used as u64) < ASK_SHARE;
    let seed = (s.id as u64) << 20 ^ (st.used as u64) << 4 ^ 0xA5C0;
    st.nav = NAV_ASKED;
    let heard = if firsts { Ev::BroughtUp } else { Ev::AskedLater };
    // His family called about something: their question first (lane L6).
    let lead = t.lead.filter(|_| firsts);
    let asked = lead.or_else(|| ask_now.then(|| asks(w, t, st.asked, st.made, seed)).flatten());
    let pt = asked.and_then(|g| {
        pts.iter()
            .copied()
            .filter(|p| p.kind.group() == Some(g))
            .max_by(|a, b| a.mind.same_cmp(&b.mind).then(b.kind.cmp(&a.kind)))
            .cloned()
    });
    match (asked, pt) {
        // He asks about a group you have no point in: you can be straight
        // with him, or bring up something else.
        (Some(g), None) => {
            st.asked |= bit(g);
            st.ask = ASK_GROUP + g as u8;
            let sp = speaker(w, t);
            let keys = vec![
                format!("recruit.ask.{}", g.key()),
                format!("{}.ask.{}", if t.transfer { "portal" } else { "homevisit" }, drive(g)),
            ];
            let ask = say(w, s, 20 + st.used as u64, &keys, &sp, &base(w, t))
                .unwrap_or_else(|| format!("What can you tell me about {}?", told_words(g)));
            let name = who(w, t);
            s.them(&name, ask, None);
            note(w, t, g as u8, heard, None);
        }
        (Some(g), Some(pt)) => {
            st.asked |= bit(g);
            st.ask = place_of(pt.kind) as u8 + 1;
            let sp = speaker(w, t);
            let f = pt.facts(&base(w, t));
            let mut keys = vec![format!("recruit.ask.{}", pt.kind.key())];
            if pt.kind == Kind::PicksAtPosition {
                keys.push("recruit.record.ask".into());
            }
            if pt.kind == Kind::Tenure && pt.is("seat", "new") {
                keys.push("recruit.you.new".into());
            }
            keys.push(format!("{}.ask.{}", if t.transfer { "portal" } else { "homevisit" }, drive(g)));
            let lead = if firsts || super::roll(w, 0x5EC0 ^ s.id as u64, st.used as u64) >= 0.5 {
                None
            } else {
                say(w, s, 10 + st.used as u64, &["recruit.want.second".into()], &sp, &base(w, t))
            };
            let ask = say(w, s, 20 + st.used as u64, &keys, &sp, &f)
                .unwrap_or_else(|| format!("What can you tell me about {}?", told_words(g)));
            let text = match lead {
                Some(l) => format!("{l} {ask}"),
                None => ask,
            };
            let name = who(w, t);
            s.them(&name, text, None);
            note(w, t, g as u8, heard, None);
        }
        (None, _) => {
            st.ask = 0;
            let name = if t.transfer || w.people[t.i].family.decider == Decider::Himself {
                first(&w.people[t.i].name)
            } else {
                dialogue::decider_words(w, t.i).to_string()
            };
            s.narrate(format!("{name} {} the floor to you.", verb(&name, "leaves", "leave")));
        }
    }
    picks(w, s, t, &st, &sheet);
    st.put(s);
}

/// The exchanges are used: a transfer's promise if none is made, else the
/// close.
fn wrap_up(w: &mut World, s: &mut Scene, t: &Talk, mut st: St) {
    if t.transfer && portal::promised(w, t.id).is_none() && st.stage == 0 {
        st.stage = 1;
        st.nav = NAV_PROMISE;
        s.picks.clear();
        s.reach.clear();
        promise_picks(w, s, t, false);
        st.put(s);
        return;
    }
    // A high school recruit at a sit-down, holding your offer: the promise
    // before you go (lane L6).
    if !t.transfer && t.sit_down() && can_promise(w, t) && st.stage == 0 {
        st.stage = 1;
        st.nav = NAV_PROMISE;
        s.picks.clear();
        s.reach.clear();
        promise_picks(w, s, t, false);
        st.put(s);
        return;
    }
    close(w, s, t, &st);
}

/// How a talk that moved your case by `d` ended: "warm", "flat" or
/// "cool" (a call's warm bar is a call's size).
pub fn mood_of(d: f32, phone: bool) -> &'static str {
    mood_at(d, if phone { PHONE } else { 1.0 })
}

/// `mood_of` for a talk of any size (a message is a quarter).
fn mood_at(d: f32, scale: f32) -> &'static str {
    if d >= CLOSE_WARM * scale {
        "warm"
    } else if d >= 0.0 {
        "flat"
    } else {
        "cool"
    }
}

/// The talk ends: his last words, what it came to, and (for a transfer)
/// the talk on his file and whether he has heard enough.
fn close(w: &mut World, s: &mut Scene, t: &Talk, st: &St) {
    let d = s.f[0];
    let mood = mood_at(d, t.scale());
    let sp = speaker(w, t);
    let f = base(w, t);
    if let Some(x) = say(w, s, 90, &[format!("recruit.close.{}.{mood}", t.setting())], &sp, &f) {
        let name = who(w, t);
        s.them(&name, x, None);
    }
    s.outcome.push(
        match mood {
            "warm" => "He leans your way: the talk gave him what he came for.",
            "flat" => "Polite. He'll think it over.",
            _ => "It cooled him: you sold what he doesn't weigh, or what you can't back up.",
        }
        .to_string(),
    );
    finish(w, s, t, d, st.made);
}

/// The talk's end, however it ended: a transfer's talk goes on his file,
/// and he may have heard enough.
fn finish(w: &mut World, s: &mut Scene, t: &Talk, delta: f32, made: u8) {
    s.end();
    if t.transfer {
        let groups: Vec<String> =
            Group::ALL.into_iter().filter(|&g| made & bit(g) != 0).map(|g| g.name().to_lowercase()).collect();
        let said = if groups.is_empty() { "listening".to_string() } else { groups.join(", ") };
        // A save from before the case: fold the leans its talks kept into
        // the case before this talk takes its place in the list.
        let _ = portal::case_mut(w, t.id);
        portal::talked(w, t.id, s.f[1], delta, &said);
        if let Some(x) = portal::after_talk(w, t.id) {
            s.outcome.push(x);
        }
    }
}

/// Your point to him: it lands by the case's formula, counts once in a
/// talk and again (smaller) in a later one, and he reacts.
fn make_point(w: &mut World, s: &mut Scene, t: &Talk, mut st: St, k: Kind, picked: &Pick) {
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let Some(pt) = sheet.get(k).filter(|p| p.known).cloned() else {
        s.narrate("That's no longer something you can say to him.");
        return next_beat(w, s, t, st);
    };
    let Some(g) = k.group() else { return next_beat(w, s, t, st) };
    let today = w.today;
    let tier = pt.tier().unwrap_or(Tier::Fair);
    let me = scene::your_name(w);
    s.you(&me, picked.label.trim_matches('"'));
    let lean = t.scale() * case::lands(w, pt.care, tier, you(w));
    let heard = w.folk.talked.remembers(today, t.id, &pt);
    // A point new to this case counts in full and starts its comebacks
    // again, though he heard it from you for another (a school you left, or
    // a case made fresh since).
    let place = place_of(k) as usize;
    let fresh = case_for(w, t).is_some_and(|c| !c.heard(place));
    if fresh {
        w.folk.talked.forget_point(t.id, &pt);
    }
    let again = if fresh { 1.0 } else { w.folk.talked.again_in(today, s.id, t.id, &pt) };
    let delta = match case_for(w, t) {
        Some(c) => {
            c.hear(place);
            c.add(g, lean, again, today)
        }
        None => 0.0,
    };
    // He says he remembers it: it added again (a half, a quarter), or it
    // added nothing new.
    let came_back = heard && again > 0.0 && again < 1.0;
    let stale = heard && again == 0.0;
    s.f[0] += delta;
    w.folk.talked.note_in(today, s.id, t.id, &pt, lean > 0.0, &picked.code.to_string());
    st.made |= bit(g);
    st.used += 1;
    // His reaction: what it did, what he says it did, and whether you
    // catch the difference.
    let real = truth(pt.care, lean, tier);
    let says = shown(w, t, g, real);
    let sp = speaker(w, t);
    let mut f = pt.facts(&base(w, t));
    let rival = claims::rival_for(w, t.i, t.j, k).filter(|r| r.2);
    if let Some((r, ..)) = rival {
        f.set("rival_school", w.program_name(r).to_string());
    }
    let cares = matches!(says, Took::Lit | Took::Doubted);
    let mood = match says {
        Took::Lit => "good",
        Took::Flat | Took::Polite => "flat",
        Took::Doubted | Took::Cool => "bad",
    };
    let mut keys: Vec<String> = Vec::new();
    // He says it's the part that matters only when he shows it.
    let again_said = came_back && lean > 0.0 && matches!(says, Took::Lit | Took::Flat);
    if again_said {
        keys.push(format!("recruit.react.again.{}", g.key()));
        keys.push("recruit.react.again.any".into());
    }
    if rival.is_some() && says != Took::Lit {
        keys.push(format!("recruit.compare.{}", g.key()));
        keys.push("recruit.compare.any".into());
    }
    keys.push(format!("recruit.react.{}.{}.{}", k.key(), tier.key(), if cares { "cares" } else { "doesnt" }));
    if k == Kind::PicksAtPosition && says != Took::Cool {
        let record = match tier {
            Tier::Elite | Tier::Strong => "strong",
            Tier::Fair => "mixed",
            Tier::Weak => "weak",
        };
        keys.push(format!("recruit.record.{record}"));
    }
    if k == Kind::Tenure && says == Took::Lit && pt.is("seat", "long") {
        keys.push("recruit.you.long".into());
    }
    if let Some(a) = aspect(k) {
        match says {
            Took::Lit if tier >= Tier::Strong => keys.push(format!("recruit.aspect.{a}.good")),
            Took::Doubted => keys.push(format!("recruit.aspect.{a}.weak")),
            Took::Cool | Took::Polite => keys.push(format!("recruit.aspect.{a}.cool")),
            _ => {}
        }
    }
    keys.push(format!("{}.react.{mood}", if t.transfer { "portal" } else { "homevisit" }));
    let line = say(w, s, 30 + st.used as u64, &keys, &sp, &f).unwrap_or_default();
    let parted = real != says && !(real == Took::Flat && says == Took::Polite);
    let caught = parted && catches(w, None, (t.id as u64) << 8 ^ place_of(k) as u64);
    let tell = caught.then(|| {
        if real == Took::Lit {
            "Your read: that reached him, whatever he says.".to_string()
        } else if says == Took::Polite {
            "Your read: he's being polite. It isn't his thing.".to_string()
        } else {
            "Your read: the right words, but it didn't reach him.".to_string()
        }
    });
    let name = who(w, t);
    if !line.is_empty() {
        s.them(&name, line, tell);
    } else if let Some(x) = tell {
        s.narrate(x);
    }
    note(w, t, g as u8, words_ev(says), None);
    if caught {
        note(w, t, g as u8, if real == Took::Lit { Ev::CaughtLit } else { Ev::CaughtFlat }, None);
    }
    s.outcome.push(format!(
        "{}: {}",
        g.name(),
        match says {
            _ if again_said => "he remembered it, and it still helped.",
            _ if stale => "he'd heard it from you before. It added nothing new.",
            Took::Lit => "what he came for.",
            Took::Flat | Took::Polite if rival.is_some() => "another school told him the same.",
            Took::Flat | Took::Polite => "polite.",
            Took::Doubted => "he didn't believe you could back it up.",
            Took::Cool => "not his thing.",
        }
    ));
    next_beat(w, s, t, st);
}

/// Straight with him where your proof is weak: no pull, and he believes
/// your word a little more.
fn be_straight(w: &mut World, s: &mut Scene, t: &Talk, st: St, k: Kind, picked: &Pick) {
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let Some(pt) = sheet.get(k).cloned() else { return next_beat(w, s, t, st) };
    let Some(g) = k.group() else { return next_beat(w, s, t, st) };
    straight_on(w, s, t, st, g, Some(&pt), picked)
}

/// A straight answer on a group: about a point whose proof is weak, or a
/// group you have nothing to show him in.
fn straight_on(w: &mut World, s: &mut Scene, t: &Talk, mut st: St, g: Group, pt: Option<&Point>, picked: &Pick) {
    let today = w.today;
    let me = scene::your_name(w);
    s.you(&me, picked.label.trim_matches('"'));
    if let Some(c) = case_for(w, t) {
        c.straight = c.straight.saturating_add(1);
        c.on = c.on.max(today);
    }
    if let Some(pt) = pt {
        w.folk.talked.note_in(today, s.id, t.id, pt, false, "straight");
    }
    st.straight = st.straight.saturating_add(1);
    st.made |= bit(g);
    st.used += 1;
    let cares = care(w, t)[g as usize] >= LIT_CARE;
    let sp = speaker(w, t);
    let f = pt.map_or_else(|| base(w, t), |p| p.facts(&base(w, t)));
    let mut keys = Vec::new();
    if let Some(pt) = pt {
        keys.push(format!("recruit.react.straight.{}.{}", pt.kind.key(), if cares { "cares" } else { "doesnt" }));
    }
    keys.push("recruit.react.straight.any".into());
    keys.push(format!("{}.react.flat", if t.transfer { "portal" } else { "homevisit" }));
    if let Some(x) = say(w, s, 40 + st.used as u64, &keys, &sp, &f) {
        let name = who(w, t);
        s.them(&name, x, None);
    }
    s.outcome
        .push(format!("{}: you were straight with him. No pull, and he believes your word a little more.", g.name()));
    // Honesty that costs you builds his trust, on the same rule as a line
    // (talk arguments item 8): once a kind a year, when he weighs it.
    if super::persona::talk::honest::costs(w, s, g) {
        let kind = super::persona::talk::honest::Kind::of(g);
        if !super::persona::talk::honest::chip(w, s, kind).is_empty() {
            s.outcome.push(format!("{}: it cost you, and he trusts you a little more for it.", g.name()));
        }
    }
    next_beat(w, s, t, st);
}

// ---------------------------------------------------------------------------
// The free questions.

/// "What are you looking for?": his top two in his own words (a dresser
/// names the league for the money), or that he doesn't know yet.
fn looking(w: &mut World, s: &mut Scene, t: &Talk) {
    let c = care(w, t);
    let mut order: Vec<Group> = Group::ALL.to_vec();
    order.sort_by(|a, b| c[*b as usize].same_cmp(&c[*a as usize]).then(a.cmp(b)));
    let dress = dresser(w, t);
    let mut told = order.clone();
    if dress
        && let (Some(m), Some(l)) =
            (told.iter().position(|&g| g == Group::Money), told.iter().position(|&g| g == Group::League))
    {
        told.swap(m, l);
    }
    let me = scene::your_name(w);
    s.you(
        &me,
        if t.transfer {
            "Before I sell you anything, tell me what you're looking for."
        } else {
            "Before I say anything, tell me what you're looking for."
        },
    );
    let sp = speaker(w, t);
    let name = who(w, t);
    let unsure = c[order[0] as usize] - c[order[1] as usize] < UNSURE_GAP;
    // A guarded recruit keeps it close, as a recruit unsure of his own mind
    // says he's still working it out; only your read can tell them apart.
    let close = !dress && guarded(w, t);
    if (unsure || close) && !dress {
        let x = say(w, s, 50, &["recruit.want.unsure".into()], &sp, &base(w, t))
            .unwrap_or_else(|| "Honestly? I'm still working that out.".into());
        let read = if unsure || !catches(w, None, (t.id as u64) << 8 ^ 0x100C) {
            "He doesn't know yet what matters most, or isn't saying."
        } else {
            "Your read: he knows what he wants. He's keeping it to himself."
        };
        s.them(&name, x, Some(read.into()));
        return;
    }
    let (a, b) = (told[0], told[1]);
    let f = base(w, t).with("first", told_words(a)).with("second", told_words(b));
    let keys =
        vec![format!("recruit.tell.{}", a.key()), if t.transfer { "portal.tell" } else { "homevisit.tell" }.into()];
    let x = say(w, s, 51, &keys, &sp, &f)
        .unwrap_or_else(|| format!("{}, then {}.", upper_first(told_words(a)), told_words(b)));
    s.them(&name, x, Some(format!("{} first, then {}.", a.name(), crate::text::lower(b.name()))));
    if c[order[0] as usize] >= DEALBREAKER
        && !dress
        && let Some(x) = say(w, s, 52, &["recruit.want.dealbreaker".into()], &sp, &base(w, t))
    {
        s.them(&name, x, None);
    }
    note(w, t, a as u8, Ev::ToldFirst, None);
    note(w, t, b as u8, Ev::ToldSecond, None);
}

/// Who decides at his home, in their words.
fn decides(w: &mut World, s: &mut Scene, t: &Talk) {
    let p = &w.people[t.i];
    let (code, plain, note_words) = match p.family.decider {
        Decider::Himself => (0u8, "It's my call. My family's behind whatever I pick.", "He decides himself."),
        Decider::Parent => match p.family.structure {
            FamilyStructure::TwoParents => (1, "We'll decide together, as a family.", "His parents decide."),
            FamilyStructure::Foster => (1, "I'll have the last word on this.", "His guardian decides."),
            _ => (1, "I'll have the last word on this.", "His mother decides."),
        },
        Decider::Grandparent => (2, "I'll have the last word on this.", "His grandmother decides."),
        Decider::Handler => (3, "He listens to me on this. I'll have the last word.", "His trainer decides."),
    };
    let split = crate::world::family_say::split(w, t.i);
    let himself = t.himself() || p.family.decider == Decider::Himself;
    let me = scene::your_name(w);
    s.you(&me, "Who has the final say in this?");
    let sp = speaker(w, t);
    // A family behind whatever he picks isn't one that wants him elsewhere.
    let own_call = split.is_some() && code == 0;
    let x = (!own_call)
        .then(|| say(w, s, 53, &["recruit.tell.decides".into()], &sp, &base(w, t)))
        .flatten()
        .unwrap_or_else(|| if own_call { "It's my call in the end.".into() } else { plain.into() });
    let name = who(w, t);
    s.them(&name, x, Some(note_words.into()));
    if let Some(d) = split {
        s.them(&name, d.said(himself, code == 3), crate::world::family_say::file_words(w, t.i));
    }
    note(w, t, code, Ev::Decides, None);
}

/// Why a transfer left, and where he stood, in his words.
fn why_left(w: &mut World, s: &mut Scene, t: &Talk) {
    let p = &w.people[t.i];
    let why = p.cal.portal.map(|e| e.why).unwrap_or("");
    let (key, g) = match why {
        "coaching change" => (Some("coach"), Some(Group::People)),
        "move up" => (Some("up"), Some(Group::League)),
        "money" => (Some("money"), Some(Group::Money)),
        "bigger stage" => (Some("stage"), Some(Group::League)),
        "graduate transfer" => (Some("grad"), None),
        "playing time" | "spring depth chart" => (Some("snaps"), Some(Group::PlayingTime)),
        "steered" => (Some("choice"), None),
        "closer to home" => (Some("home"), Some(Group::Home)),
        _ => (None, None),
    };
    let role = match p.last_role {
        Some(PlayingTime::Starter) => Some("starter"),
        Some(PlayingTime::Backup) | Some(PlayingTime::Redshirt) => Some("backup"),
        _ => None,
    };
    let me = scene::your_name(w);
    s.you(&me, "Why did you leave?");
    let sp = speaker(w, t);
    let f = base(w, t);
    let mut said: Vec<String> = Vec::new();
    match key.and_then(|k| say(w, s, 54, &[format!("transfer.why.{k}")], &sp, &f)) {
        Some(x) => said.push(x),
        None => said.push("I needed a new place. That's all there is to it.".into()),
    }
    if let Some(x) = role.and_then(|r| say(w, s, 55, &[format!("transfer.role.{r}")], &sp, &f)) {
        said.push(x);
    }
    s.them(&who(w, t), said.join(" "), None);
    if let Some(g) = g {
        note(w, t, g as u8, Ev::BroughtUp, None);
    }
}

/// What his other schools are selling, as he tells it: one that pays more,
/// one closer to home, one that sees him starting, or that your money is
/// the biggest he has seen.
fn others(w: &mut World, s: &mut Scene, t: &Talk) {
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let mut key: Option<(&str, Option<usize>)> = None;
    let money = claims::rival_for(w, t.i, t.j, Kind::OfferOthers);
    if let Some((r, _, true)) = money
        && sheet.has(Kind::OfferOthers)
    {
        key = Some(("money", Some(r)));
    }
    if key.is_none()
        && let Some((r, _, true)) = claims::rival_for(w, t.i, t.j, Kind::Drive)
    {
        key = Some(("closer", Some(r)));
    }
    if key.is_none()
        && t.transfer
        && let Some((r, v, true)) = claims::rival_for(w, t.i, t.j, Kind::Role)
        && v >= claims::sheet::PROOF[0] * 0.9
    {
        key = Some(("start", Some(r)));
    }
    if key.is_none() && sheet.get(Kind::OfferOthers).and_then(Point::tier) == Some(Tier::Elite) {
        key = Some(("you_money", None));
    }
    let me = scene::your_name(w);
    s.you(&me, "What are the other schools telling you?");
    let sp = speaker(w, t);
    let mut f = base(w, t);
    if let Some((_, Some(r))) = key {
        f.set("rival_school", w.program_name(r).to_string());
    }
    let x = key
        .and_then(|(k, _)| say(w, s, 56, &["recruit.tell.others".into(), format!("recruit.other.{k}")], &sp, &f))
        .unwrap_or_else(|| "They all say about the same things.".into());
    let name = who(w, t);
    s.them(&name, x, None);
}

/// "How are things at home?": one thing about the family's life that is
/// true, in their words.
fn home(w: &mut World, s: &mut Scene, t: &Talk) {
    let p = &w.people[t.i];
    let age = p.player.age;
    let this_year =
        |phrase: &str| p.bg.story.iter().any(|x| x.starts_with(&format!("At {age},")) && x.contains(phrase));
    let ever = |phrase: &str| p.bg.story.iter().any(|x| x.contains(phrase));
    use crate::world::background::LifeEvent as L;
    let mut facts: Vec<&str> = Vec::new();
    use crate::world::background::HomeNews;
    let asked = match p.bg.news {
        HomeNews::Death => Some(("death", super::life::Event::Death)),
        HomeNews::ParentIll => Some(("sick_parent", super::life::Event::ParentIll)),
        _ => None,
    };
    facts.extend(asked.map(|x| x.0));
    if this_year(L::JobLoss.phrase()) {
        facts.push("job_loss");
    }
    if this_year(L::NewBaby.phrase()) {
        facts.push("new_baby");
    }
    if this_year(L::FamilyMove.phrase()) {
        facts.push("family_move");
    }
    if ever(L::NilChangesFamilyLife.phrase()) {
        facts.push("nil_changed");
    }
    // hidden: the household's money and his grades are gates only.
    let money = p.family_money();
    if money < claims::NEED_MONEY {
        facts.push("money_tight");
    } else if money > 0.7 {
        facts.push("money_fine");
    }
    match p.family.structure {
        FamilyStructure::SingleParent => facts.push("single_parent"),
        FamilyStructure::Grandparents => facts.push("grandparents"),
        FamilyStructure::Foster => facts.push("foster"),
        FamilyStructure::TwoParents => {}
    }
    match p.family.bloodline {
        Bloodline::NflPlayer => facts.push("bloodline_nfl"),
        Bloodline::CollegePlayer => facts.push("bloodline_college"),
        Bloodline::None => {}
    }
    if p.family.older_brother_at.is_some() {
        facts.push(if p.family.follows_brother { "brother_follow" } else { "brother_own" });
    }
    if p.bg.mentor {
        facts.push("mentor");
    }
    if crate::world::grades::gpa(p) < claims::GRADE_LINE {
        facts.push("grades_low");
    }
    if p.family.ambition >= AMBITIOUS {
        facts.push("ambitious");
    }
    let me = scene::your_name(w);
    s.you(&me, "How are things at home?");
    let sp = speaker(w, t);
    let f = base(w, t);
    let n = facts.len().max(1);
    let start = (s.id as usize) % n;
    let mut said = None;
    for k in 0..facts.len() {
        let fact = facts[(start + k) % n];
        if let Some(x) = say(w, s, 57, &[format!("recruit.bg.{fact}")], &sp, &f) {
            said = Some(x);
            // He or his people told you: you know it from now on.
            if let Some((_, e)) = asked.filter(|a| a.0 == fact) {
                super::life::tell(w, w.people[t.i].player.id, Some(e));
            }
            break;
        }
    }
    let name = who(w, t);
    s.them(&name, said.unwrap_or_else(|| "We're doing all right, thank you for asking.".into()), None);
}

// ---------------------------------------------------------------------------
// The opening.

/// Where a program stands against the schools that have offered him: his
/// leverage, which sets his tone before you say a word (Cain 2026-11-22: a
/// quarterback with no offers took an SEC school's call with "Nobody's got
/// me yet, just so you know": "it's arrogant and not at all how a 0 offer
/// QB would talk to a SEC school").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// A clear step above every school that has offered him, or nobody
    /// has: a look from you is the best thing in his recruitment.
    Step,
    /// About the level of his best offer.
    Level,
    /// Below his best offer.
    Below,
}

/// A clear step in program prestige (0-1): about the gap from a good Group
/// of Five program to a Power Four one. Proposed, not confirmed.
const STEP: f64 = 0.1;

/// Where program `j` stands against the schools that have offered him
/// (his race, `j` itself left out), by program prestige.
pub fn reach(w: &World, i: usize, j: usize, transfer: bool) -> Reach {
    let race = if transfer { portal::race(w, i) } else { crate::world::front_office::college::race_at(w, i) };
    let best = race.iter().filter(|r| r.0 != j).map(|r| w.programs[r.0].prestige).fold(f64::NEG_INFINITY, f64::max);
    let you = w.programs[j].prestige;
    if !best.is_finite() || you >= best + STEP {
        Reach::Step
    } else if you >= best - STEP {
        Reach::Level
    } else {
        Reach::Below
    }
}

/// How warm he is to you: where you stand on his list once you've offered;
/// before that, how your program sits against the schools that have (a kid
/// a clear step below you is eager, not guarded: being off his list only
/// means you haven't offered).
fn warmth(w: &World, t: &Talk) -> &'static str {
    let race = if t.transfer { portal::race(w, t.i) } else { crate::world::front_office::college::race_at(w, t.i) };
    match race.iter().position(|r| r.0 == t.j) {
        Some(0 | 1) => "warm",
        Some(2 | 3) => "polite",
        Some(_) => "guarded",
        None => match reach(w, t.i, t.j, t.transfer) {
            Reach::Step => "eager",
            Reach::Level => "polite",
            Reach::Below => "guarded",
        },
    }
}

/// What changed since you last spoke, most on his mind first: the events
/// on his sheet he hasn't talked through with you. An opener names its
/// event by the point's own facts: a coach who left with no name on the
/// point would read as you.
fn news<'a>(w: &World, t: &Talk, sheet: &'a Sheet) -> Vec<&'a Point> {
    let today = w.today;
    sheet
        .points
        .iter()
        .filter(|p| p.known && p.kind.family() == Family::Event)
        .filter(|p| p.kind != Kind::CoachLeft || p.get("coach").is_some())
        .filter(|p| !w.folk.talked.remembers(today, t.id, p))
        .collect()
}

/// Where the two of you stand, when nothing changed: a commitment, the
/// first talk, a long silence, your last season, or picking up again.
fn history(w: &World, t: &Talk, sheet: &Sheet, warm: &str) -> (Vec<String>, Facts) {
    let p = &w.people[t.i];
    let f = base(w, t);
    if !t.transfer
        && let Some((c, ..)) = p.cal.commit
    {
        return (vec![if c == t.j { "recruit.committed.you" } else { "recruit.committed.elsewhere" }.into()], f);
    }
    let last = w.folk.talked.with(t.id).map(|r| r.on).max();
    let today = w.today;
    match last {
        // A first talk with a school a step above him: the step shows.
        None if w.folk.pulls.of(t.id).next().is_none() => {
            let mut keys = vec!["recruit.history.first".to_string()];
            if warm == "eager" {
                keys.insert(0, "recruit.history.first.eager".into());
            }
            (keys, f)
        }
        Some(d) if d.days_to(today) > SILENCE_DAYS => (vec!["recruit.history.silence".into()], f),
        _ => {
            let year = |pt: &Point| pt.get("last_year").and_then(|y| y.parse::<i32>().ok());
            if let Some(pt) = sheet.get(Kind::Titles).filter(|pt| year(pt).is_some_and(|y| y >= w.year - 1))
                && let Some(rec) = pt.get("last_record")
            {
                let wins = rec.split('-').next().and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
                let f = f.clone().with("last_record", rec.to_string());
                if wins >= GOOD_YEAR {
                    return (vec!["recruit.team.good_year".into()], f);
                }
                if wins <= BAD_YEAR {
                    return (vec!["recruit.team.bad_year".into()], f);
                }
            }
            (vec!["recruit.history.again".into()], f)
        }
    }
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let Some(t) = talk(w, s) else { return s.end() };
    if let Some(why) = over(w, &t) {
        s.outcome.push(why.into());
        return s.end();
    }
    // One talk with him at a time: one you left open ends as it stands.
    let open: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|x| x.id != s.id && x.a == s.a && x.opened && !x.done)
        .filter(|x| x.kind.is_pitch())
        .map(|x| x.id)
        .collect();
    for id in open {
        scene::leave(w, id, left);
    }
    let p = &w.people[t.i];
    let kid = super::player_link(w, t.i);
    let change = reach::family_about(s).and_then(|(ev, _)| change_of(w, &t, ev, true));
    let room = if let Some(r) = setting_words(w, &t, &kid, change.as_deref()) {
        r
    } else if !t.transfer {
        match p.family.decider {
            Decider::Himself => format!("{kid} and his family sit across from you. He does the talking."),
            _ => {
                let d = dialogue::decider_words(w, t.i);
                format!("{kid} sits beside {}. {d} {} the talking.", crate::text::lower(d), verb(d, "does", "do"))
            }
        }
    } else if t.at == Where::Campus {
        format!(
            "{kid} sits across your desk at the end of his visit. He has seen the place; now he wants straight answers."
        )
    } else if t.at == Where::Home {
        format!("{kid} sits across from you in his family's living room. He does the talking.")
    } else {
        format!("{kid} picks up. Every staff with a place for him has called.")
    };
    s.narrate(room);
    let sp = speaker(w, &t);
    let name = who(w, &t);
    let f = base(w, &t);
    // A message: you write first, about one thing (lane L6).
    if t.at == Where::Message {
        s.f[0] = 0.0;
        let st = St::default();
        let sheet = claims::recruit(w, t.i, t.j, t.ear);
        picks(w, s, &t, &st, &sheet);
        st.put(s);
        return;
    }
    // His family called you: they say what changed (lane L6).
    if let Some((ev, _)) = reach::family_about(s) {
        family_opens(w, s, &t, ev);
        s.f[0] = 0.0;
        return next_beat(w, s, &t, St::default());
    }
    let warm = warmth(w, &t);
    if let Some(x) = say(w, s, 1, &[format!("recruit.open.{}.{warm}", t.setting())], &sp, &f) {
        s.them(&name, x, None);
    }
    // He answers the call or says hello; the rest is his own business.
    let own = s.lines.len();
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let mut opened = false;
    // He opens on the first of them he has words for; the rest wait for
    // another talk.
    let evs: Vec<Point> = news(w, &t, &sheet).into_iter().cloned().collect();
    for ev in evs {
        let ff = ev.facts(&f);
        if let Some(x) = say(w, s, 2, &[format!("recruit.open.{}", ev.kind.key())], &sp, &ff) {
            s.them(&name, x, None);
            let today = w.today;
            w.folk.talked.note_in(today, s.id, t.id, &ev, false, "open");
            opened = true;
            break;
        }
    }
    if !opened {
        let (keys, ff) = history(w, &t, &sheet, warm);
        if let Some(x) = say(w, s, 3, &keys, &sp, &ff) {
            s.them(&name, x, None);
        }
    }
    s.f[0] = 0.0;
    next_beat(w, s, &t, St::default());
    // You called him, went to see him or sat him down: you lead, so the
    // news he heard and what he wants from you wait for their moment
    // (talk direction items 3 and 6; Cain 2026-12-13, Emmanuel Wright's
    // call: "Arizona State got you on Saturday" and "I want wins" before
    // the coach said a word, and the ear then heard the coach's first
    // line as an answer to them).
    if super::persona::talk::lead::asked(w, s) == Some(super::persona::talk::lead::Asked::You) {
        scene::hold_own(w, s, own);
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let Some(t) = talk(w, s) else { return s.end() };
    if let Some(why) = over(w, &t) {
        s.outcome.push(why.into());
        return s.end();
    }
    let mut st = St::of(s);
    match code {
        LOOKING => {
            looking(w, s, &t);
            st.free |= 1;
        }
        DECIDES => {
            if t.transfer {
                why_left(w, s, &t);
            } else {
                decides(w, s, &t);
            }
            st.free |= 2;
        }
        OTHERS => {
            others(w, s, &t);
            st.free |= 4;
        }
        HOME => {
            home(w, s, &t);
            st.free |= 8;
        }
        ELSE => st.nav = NAV_MENU,
        BACK => st.nav = if st.ask == 0 { NAV_MENU } else { NAV_ASKED },
        PROMISE_MENU => st.nav = NAV_PROMISE,
        c if (GROUP..GROUP + 7).contains(&c) => st.nav = (c - GROUP) as u8 + 1,
        PROMISE_START | PROMISE_ROLE | PROMISE_USAGE => {
            return promise(w, s, &t, st, (code - PROMISE_START) as u8, picked);
        }
        c if (PROMISE_RECRUIT..=PROMISE_RECRUIT + pledge::USAGE as u32).contains(&c) && !t.transfer => {
            return recruit_promise(w, s, &t, st, (c - PROMISE_RECRUIT) as u8, picked);
        }
        c if (NEWS..NEWS + 100).contains(&c) && t.at == Where::Message => {
            return match kind_at(c - NEWS) {
                Some(k) => send_news(w, s, &t, st, k, picked),
                None => close(w, s, &t, &st),
            };
        }
        LEAVE => {
            let me = scene::your_name(w);
            s.you(&me, picked.label.trim_matches('"'));
            if st.used > 0 || st.stage > 0 {
                return close(w, s, &t, &st);
            }
            s.outcome.push("You listened and left it there.".into());
            return finish(w, s, &t, 0.0, 0);
        }
        c if (POINT..STRAIGHT).contains(&c) => {
            return match kind_at(c - POINT) {
                Some(k) => make_point(w, s, &t, st, k, picked),
                None => next_beat(w, s, &t, st),
            };
        }
        c if (STRAIGHT..GROUP).contains(&c) => {
            return match kind_at(c - STRAIGHT) {
                Some(k) => be_straight(w, s, &t, st, k, picked),
                None => next_beat(w, s, &t, st),
            };
        }
        c if (STRAIGHT_GROUP..STRAIGHT_GROUP + 7).contains(&c) => {
            return straight_on(w, s, &t, st, Group::ALL[(c - STRAIGHT_GROUP) as usize], None, picked);
        }
        _ => {}
    }
    if st.nav == NAV_ASKED && st.ask == 0 {
        st.nav = NAV_MENU;
    }
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    picks(w, s, &t, &st, &sheet);
    st.put(s);
}

/// Your promise of a role to a transfer (as built: kept on his file,
/// checked after he arrives); then the talk closes.
fn promise(w: &mut World, s: &mut Scene, t: &Talk, st: St, kind: u8, picked: &Pick) {
    let me = scene::your_name(w);
    s.you(&me, picked.label.trim_matches('"'));
    let term = s.heard.as_ref().and_then(|h| h.promise.as_ref()).and_then(|p| p.usage);
    let read = match (kind, term) {
        (2, Some(u)) => portal::promise_usage(w, t.id, u),
        (2, None) => None,
        _ => portal::promise(w, t.id, kind),
    };
    let Some(read) = read else {
        s.outcome.push("Your staff has no place for him to promise: the roster is full, or he can't come.".into());
        return close(w, s, t, &st);
    };
    let key = match read {
        (_, _, PlayingTime::Starter) if kind == 0 => "knows",
        (_, b, _) if b >= 0.6 => "believes",
        _ => "doubts",
    };
    let sp = speaker(w, t);
    let f = base(w, t);
    if let Some(x) = say(
        w,
        s,
        60,
        &[format!("recruit.promise.{}.{key}", ["start", "role"][kind as usize % 2]), format!("portal.promise.{key}")],
        &sp,
        &f,
    ) {
        s.them(&who(w, t), x, None);
    }
    s.outcome.push(
        match key {
            "knows" => "He knows he'd start anyway: the promise adds little, and it binds you.",
            "believes" => "He believes you. It's the promise he wanted to hear.",
            _ => "He's heard promises before. He isn't sure he believes yours.",
        }
        .to_string(),
    );
    let what = match (kind, term) {
        (2, Some(u)) => u.words(),
        (0, _) => "him a starting job".into(),
        _ => "him a real role".into(),
    };
    s.outcome.push(format!("You promised {what}."));
    close(w, s, t, &st);
}

/// A talk you left open, ended by another you started with him: what you
/// said stands, and nobody adds to it. Any talk with him beginning ends
/// it so (`persona::talk::wrap::up`), not only another of these.
pub(crate) fn left(w: &mut World, s: &mut Scene) {
    let Some(t) = talk(w, s) else { return };
    let st = St::of(s);
    s.handed = Some("nobody".into());
    if st.used > 0 || st.stage > 0 {
        s.outcome.push("You spoke with him again before this talk ended. Your case stands as you left it.".into());
        finish(w, s, &t, s.f[0], st.made)
    } else {
        s.outcome.push("You listened and left it there.".into());
        finish(w, s, &t, 0.0, 0)
    }
}

/// Your staff takes the talk: the position coach for his spot makes the
/// case in one step, as every AI staff does, and brings back what he asked
/// and how he took it, as far as the coach's own read catches. A talk you
/// started and left stands as you left it.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    let Some(t) = talk(w, s) else { return };
    let st = St::of(s);
    if over(w, &t).is_some() {
        s.handed = Some("nobody".into());
        return;
    }
    if st.used > 0 || st.stage > 0 {
        s.handed = Some("nobody".into());
        s.outcome.push("Your case stands. Nobody made more of it for you.".into());
        return finish(w, s, &t, s.f[0], st.made);
    }
    // His family's call your staff returns (a memo left a week, or one you
    // handed on): what they called about is talked through, as when you
    // take it yourself (`family_opens`), so they don't call about it again.
    if let Some((ev, _)) = reach::family_about(s) {
        let sheet = claims::recruit(w, t.i, t.j, t.ear);
        if let Some(pt) = sheet.get(ev) {
            let today = w.today;
            w.folk.talked.note_in(today, s.id, t.id, pt, false, "family");
        }
    }
    let c = dialogue::caller(w, t.i, t.j);
    let back = backing(w, &t);
    let one = case::one_step(w, t.i, t.j, c, t.ear, back, t.limit() as usize, t.scale(), s.id as u64 ^ 0x7070);
    let delta = match case_for(w, &t) {
        Some(x) => {
            let before = x.total();
            x.merge(&one);
            x.total() - before
        }
        None => 0.0,
    };
    // What he asked the coach, and how he took each point, as far as the
    // coach's read catches.
    if let Some(g) = asks(w, &t, 0, 0, s.id as u64 ^ 0x7071) {
        note(w, &t, g as u8, Ev::BroughtUp, c);
    }
    let cares = care(w, &t);
    let covered = case::covered(&one);
    for &g in &covered {
        let k = g as usize;
        let tier = Tier::of(back[k] as f32);
        let real = truth(cares[k], one.groups[k], tier);
        let says = shown(w, &t, g, real);
        note(w, &t, g as u8, words_ev(says), c);
        let parted = real != says && !(real == Took::Flat && says == Took::Polite);
        if parted && catches(w, c, (t.id as u64) << 8 ^ 0x57A ^ k as u64) {
            note(w, &t, g as u8, if real == Took::Lit { Ev::CaughtLit } else { Ev::CaughtFlat }, c);
        }
    }
    s.handed = Some(c.map_or("your staff".to_string(), |c| w.coaches[c].name.clone()));
    let said: Vec<String> = covered.iter().map(|g| crate::text::lower(g.name())).collect();
    s.outcome.push(if said.is_empty() {
        "He listened more than he sold.".to_string()
    } else {
        format!("He made the case for {}.", claims::words::list(&said))
    });
    let made = covered.iter().fold(0u8, |m, &g| m | bit(g));
    finish(w, s, &t, delta, made);
}

/// What handing a recruit or transfer talk to the man who would make it
/// (hand-off projections): your pull from the same case against your staff
/// man's, at both ends of your read of his ratings. His wants come from
/// your file on him (`pulls::file`), never his true numbers.
pub(crate) struct HandPitch {
    pub caller: Option<usize>,
    /// The man is you: your own coach record makes the case.
    pub mine: bool,
    /// Your read of his Recruiting and Relationships; None when nobody on
    /// your staff would make the case.
    pub rec: Option<(u8, u8)>,
    pub rel: Option<(u8, u8)>,
    /// The pull your best talk would make, and the handed talk's at the low
    /// and high end of your read, in the case's appeal points.
    pub yours: f32,
    pub hand: [f32; 2],
    /// Where his file leans (the first two groups with something behind
    /// them) with your proof there.
    pub top: Vec<(Group, Tier)>,
    /// How often the man catches a polite answer at the ends of your read
    /// of his Relationships, and how often you do.
    pub catch: [f64; 2],
    pub yours_catch: f64,
    pub exchanges: usize,
    /// You could promise something to a high school recruit here.
    pub promise: bool,
    /// The talk is already under way: nobody makes more of it for you.
    pub stands: bool,
    /// The recruit has made his choice or signed: there is nothing to say.
    pub over: bool,
}

fn catch_rate(rel: f64) -> f64 {
    CATCH.0 + (CATCH.1 - CATCH.0) * ((rel - 1.0) / 19.0).clamp(0.0, 1.0)
}

/// His wants as your file reads them: a group with rows behind it by its
/// score, the rest at an even share.
fn file_cares(w: &World, t: &Talk) -> [f32; 7] {
    let mut care = [1.0f32; 7];
    for r in super::pulls::file(w, t.i) {
        if r.rows > 0 {
            care[r.group as usize] = (1.0 + 0.5 * r.score).clamp(claims::CARE_RANGE.0, claims::CARE_RANGE.1);
        }
    }
    care
}

pub(crate) fn hand_pitch(w: &World, s: &Scene) -> Option<HandPitch> {
    if !s.kind.is_pitch() || s.done {
        return None;
    }
    let t = talk(w, s)?;
    let st = St::of(s);
    let caller = dialogue::caller(w, t.i, t.j);
    let you = w.your_measured()?;
    // With nobody else at the seat, the talk is handed to your own coach
    // record: no read, you know your own ratings.
    let is_you = caller == w.career.as_ref().map(|c| c.coach);
    let own = |x: f64| (x.round() as u8, x.round() as u8);
    let read = |key: &str| {
        let c = caller?;
        if is_you {
            let a = w.coaches[c].measured();
            return Some(own(if key == "recruiting" { w.coaches[c].recruit_eye() } else { a.relationships }));
        }
        crate::world::staff_read::coach_read(w, c, key)
    };
    let (rec, rel) = (read("recruiting"), read("relationships"));
    let care = file_cares(w, &t);
    let back = backing(w, &t);
    let points = t.limit() as usize;
    let scale = t.scale();
    // Your own talk: only what your sheet holds for him, at its own proof. A
    // staff makes its case on what the school has to offer; you can't bring
    // up draft picks nobody has had.
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let (mut my_care, mut my_back) = ([0.0f32; 7], [0.0f64; 7]);
    for p in on_table(w, &t, s.id, &sheet) {
        let Some(k) = p.kind.group().map(|g| g as usize) else { continue };
        my_care[k] = care[k];
        my_back[k] = my_back[k].max(p.tier().unwrap_or(Tier::Fair).value() as f64);
    }
    let skill = case::your_skill(you.relationships);
    let mine = case::one_step_rated(&my_care, my_back, skill, 0.0, t.j, points, scale, 0, w.today);
    // The handed talk, over a fixed set of draws of his man's read of the
    // listener, at each end of your read of his ratings.
    let pull = |r: f64, p: f64| -> f32 {
        const DRAWS: u64 = 48;
        let skill = if is_you { case::your_skill(p) } else { case::skill_of(r, p) };
        let sd = case::noise_of(r);
        (0..DRAWS)
            .map(|k| case::one_step_rated(&care, back, skill, sd, t.j, points, scale, 0xBA5E ^ k << 8, w.today).total())
            .sum::<f32>()
            / DRAWS as f32
    };
    let (rl, rh) = rec.map_or((10.0, 10.0), |r| (r.0 as f64, r.1 as f64));
    let (pl, ph) = rel.map_or((10.0, 10.0), |r| (r.0 as f64, r.1 as f64));
    let mut file = super::pulls::file(w, t.i);
    file.retain(|r| r.rows > 0 && r.score > 0.0);
    let top = file.iter().take(2).map(|r| (r.group, Tier::of(back[r.group as usize] as f32))).collect();
    Some(HandPitch {
        caller,
        mine: is_you,
        rec,
        rel,
        yours: mine.total(),
        hand: [pull(rl, pl), pull(rh, ph)],
        top,
        catch: [catch_rate(pl), catch_rate(ph)],
        yours_catch: catch_rate(you.relationships),
        exchanges: points,
        promise: can_promise(w, &t),
        stands: st.used > 0 || st.stage > 0,
        over: over(w, &t).is_some(),
    })
}

// ---------------------------------------------------------------------------
// The recruit's other talks (lane L6): calls, messages, his family's call,
// the official visit's sit-down, and promises to a high school recruit.

/// Where the talk happens, for the talks lane L6 added (None for the
/// living room and a transfer's talks, which say it as before).
fn setting_words(w: &World, t: &Talk, kid: &str, change: Option<&str>) -> Option<String> {
    let p = &w.people[t.i];
    let d = dialogue::decider_words(w, t.i);
    Some(match t.scene {
        Scenes::RecruitCall => format!("{kid} picks up. Your staff has kept his number warm."),
        Scenes::RecruitMessage => {
            let noun = crate::calendar::contact::Medium::of(w.programs[t.j].division, w.today).noun();
            format!("You write {kid} a {noun}. One thing, said well.")
        }
        // The call names what changed (talk arguments, fixed along the way
        // 1): "Something changed" left the call with no subject.
        Scenes::FamilyCall => match (p.family.decider, change) {
            (Decider::Himself, Some(c)) => {
                format!("{kid} calls you about {c}. He wants to hear from you what it means for him.")
            }
            (Decider::Himself, None) => {
                format!("{kid} calls you. Something changed, and he wants to hear it from you.")
            }
            // "His parents calls you" read wrong: the verb and the pronoun
            // follow who calls (`verb`, `caller_pronoun`).
            (_, Some(c)) => {
                let (calls, they) = (verb(d, "calls", "call"), caller_pronoun(d));
                let wants = if they == "They" { "want" } else { "wants" };
                format!(
                    "{d} {calls} you about {kid}, after {c}. {they} {wants} to hear from you what it means for him."
                )
            }
            (_, None) => {
                let they = caller_pronoun(d);
                let wants = if they == "They" { "want" } else { "wants" };
                let (calls, they) = (verb(d, "calls", "call"), crate::text::lower(they));
                format!("{d} {calls} you about {kid}. Something changed, and {they} {wants} to hear it from you.")
            }
        },
        Scenes::OfficialTalk => match p.family.decider {
            Decider::Himself => format!(
                "{kid} sits across your desk at the end of his official visit, his family beside him. He does the talking."
            ),
            _ => format!(
                "{kid} sits across your desk at the end of his official visit. {d} {} the talking.",
                verb(d, "does", "do")
            ),
        },
        _ => return None,
    })
}

/// His family's opening on the call: what changed, in their words, and
/// that change is talked through.
fn family_opens(w: &mut World, s: &mut Scene, t: &Talk, ev: Kind) {
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let sp = speaker(w, t);
    let name = who(w, t);
    let f = base(w, t);
    let Some(pt) = sheet.get(ev).cloned() else { return };
    let ff = pt.facts(&f).with("what", change_words(ev, &pt, true));
    let plain = |h: &str| pt.get(h).unwrap_or("").to_string();
    let fallback = match ev {
        Kind::CoachLeft => format!("We saw {} is gone. Who's going to coach him now?", plain("coach")),
        Kind::CommitAtSpot | Kind::SigneeAtSpot => {
            format!("We heard {} is coming to play {}. Where does that leave him?", plain("name"), plain("spot"))
        }
        Kind::TransferIn => {
            format!("{} is transferring in at {}. Where does that leave him?", plain("name"), plain("spot"))
        }
        Kind::YourJob => "We keep reading about your job. Will you be there for him?".to_string(),
        Kind::NewOffer => format!("{} offered him. Tell us why we should stay with you.", plain("school")),
        _ => "Something changed, Coach. We wanted to hear it from you.".to_string(),
    };
    let keys = [format!("recruit.family.{}", ev.key()), "recruit.family.any".to_string()];
    let x = say(w, s, 2, &keys, &sp, &ff).unwrap_or(fallback);
    s.them(&name, x, None);
    let today = w.today;
    w.folk.talked.note_in(today, s.id, t.id, &pt, false, "family");
}

/// What a family call is about, as a noun phrase ("Darius Hill signing
/// with you at corner"), with you as the coach (`coach`) or as his school
/// for his own card (talk arguments, fixed along the way 1).
fn change_words(ev: Kind, pt: &Point, coach: bool) -> String {
    let g = |h: &str| pt.get(h).unwrap_or("").to_string();
    let (you, your) = if coach { ("you", "your") } else { ("his school", "his") };
    match ev {
        Kind::CoachLeft => format!("{} leaving {your} staff", g("coach")),
        Kind::CommitAtSpot => format!("{} committing to {you} at {}", g("name"), g("spot")),
        Kind::SigneeAtSpot => format!("{} signing with {you} at {}", g("name"), g("spot")),
        Kind::TransferIn => format!("{} transferring in at {}", g("name"), g("spot")),
        Kind::YourJob => format!("the talk about {your} job"),
        Kind::NewOffer => format!("an offer from {}", g("school")),
        _ => format!("news from {your} school"),
    }
}

fn change_of(w: &World, t: &Talk, ev: Kind, coach: bool) -> Option<String> {
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    sheet.get(ev).map(|pt| change_words(ev, pt, coach))
}

/// What his family's call is about, said to you as the coach: "the talk
/// about your job", "an offer from Alabama" (the list of who asks for you,
/// the letters).
pub fn family_about_words(w: &World, s: &Scene) -> Option<String> {
    let (ev, _) = reach::family_about(s)?;
    let t = talk(w, s)?;
    change_of(w, &t, ev, true).map(|x| super::plain(&x))
}

/// What his family's call is about, for his own card: the change at the
/// coach's school, in plain words (talk arguments, fixed along the way 1).
pub fn family_change(w: &World, s: &Scene) -> Option<String> {
    let (ev, _) = reach::family_about(s)?;
    let t = talk(w, s)?;
    change_of(w, &t, ev, false).map(|x| super::plain(&x))
}

/// Whether you can make a high school recruit a promise: your offer is out
/// and his case with you holds none.
fn can_promise(w: &World, t: &Talk) -> bool {
    !t.transfer
        && t.at != Where::Message
        && crate::world::front_office::college::offered_here(w, t.id)
        && pledge::on_case(w, t.i, t.j).is_none()
}

/// Your words about something that happened, for a message: only an event
/// you can name from the sheet.
fn news_words(pt: &Point) -> Option<String> {
    let g = |h: &str| pt.get(h).filter(|x| !x.is_empty()).map(str::to_string);
    let when = g("when").map(|x| format!(" {x}")).unwrap_or_default();
    Some(match pt.kind {
        Kind::HisGame => format!("Saw you played {}{when}. How'd it go?", g("opp")?),
        Kind::NewOffer => format!("Heard {} offered you{when}. You've earned every one of them.", g("school")?),
        Kind::YourWin => format!("Big one for us{when}: {} over {}. Wish you'd been there.", g("score")?, g("opp")?),
        Kind::TrackTime => format!("Saw your {} time{when}. That's real speed.", g("event")?),
        Kind::CampForty => format!("Heard about the forty at {}{when}. Keep stacking.", g("place")?),
        Kind::RankUpdate if pt.is("move", "up") => format!("Saw you moved up in the rankings{when}. Stay hungry."),
        Kind::AllState => "Congratulations on all-state. Nobody earned it more.".to_string(),
        Kind::TitleRun => format!("What a run: {} went {}. Be proud of that.", g("school")?, g("record")?),
        Kind::TopSchools if pt.is("in", "yes") => "Saw your list. Glad we're on it.".to_string(),
        _ => return None,
    })
}

/// A message's picks: something that happened, or one point of yours.
fn message_picks(w: &World, s: &mut Scene, t: &Talk, pts: &[&Point], sheet: &Sheet) {
    let mut out: Vec<Pick> = Vec::new();
    for ev in news(w, t, sheet).into_iter().filter_map(|p| news_words(p).map(|x| (p, x))).take(3) {
        out.push(
            Pick {
                label: format!("\"{}\"", ev.1),
                mv: "Keep in touch".into(),
                tone: "warm".into(),
                hint: "No pitch: it keeps you in his life. No pull.".into(),
                code: NEWS + place_of(ev.0.kind),
                ..Pick::default()
            }
            .on(ev.0.kind.key()),
        );
    }
    for g in Group::ALL {
        let n = pts.iter().filter(|p| p.kind.group() == Some(g)).count();
        if n == 0 {
            continue;
        }
        out.push(
            Pick {
                label: g.name().into(),
                mv: "Write about".into(),
                tone: "calm".into(),
                hint: format!(
                    "{n} point{} you can make. A message lands at a quarter of a sit-down.",
                    if n == 1 { "" } else { "s" }
                ),
                code: GROUP + g as u32,
                ..Pick::default()
            }
            .of(PickKind::Nav),
        );
    }
    out.push(Pick {
        label: "Don't send it".into(),
        mv: "Leave it".into(),
        tone: "calm".into(),
        hint: String::new(),
        code: LEAVE,
        ..Pick::default()
    });
    s.picks = out;
    s.reach.clear();
    for p in pts {
        s.reach.push(point_pick(w, s, t, p));
    }
}

/// A message about something that happened: he answers, and it is talked
/// through. No pull: keeping in touch is a contact, not a pitch.
fn send_news(w: &mut World, s: &mut Scene, t: &Talk, mut st: St, k: Kind, picked: &Pick) {
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let me = scene::your_name(w);
    s.you(&me, picked.label.trim_matches('"'));
    if let Some(pt) = sheet.get(k).cloned() {
        let today = w.today;
        w.folk.talked.note_in(today, s.id, t.id, &pt, false, "message");
        let sp = speaker(w, t);
        let f = pt.facts(&base(w, t));
        let warm = warmth(w, t);
        let keys = [format!("recruit.message.{}", k.key()), format!("recruit.message.thanks.{warm}")];
        let x = say(w, s, 70, &keys, &sp, &f).unwrap_or_else(|| {
            match warm {
                "warm" => "Appreciate you, Coach! Means a lot.",
                "polite" => "Thanks, Coach. Appreciate it.",
                _ => "Thanks.",
            }
            .to_string()
        });
        let name = who(w, t);
        s.them(&name, x, None);
    }
    st.used += 1;
    st.put(s);
    s.outcome.push("You kept in touch. No pitch and no pull: he heard from you.".into());
    finish(w, s, t, 0.0, 0);
}

/// Your promise to a high school recruit: it goes on his case with you and
/// pulls by how far they believe it (`pledge::make`); then the talk closes.
fn recruit_promise(w: &mut World, s: &mut Scene, t: &Talk, st: St, k: u8, picked: &Pick) {
    let me = scene::your_name(w);
    s.you(&me, picked.label.trim_matches('"'));
    let Some(kind) = pledge::Kind::of(k) else { return close(w, s, t, &st) };
    if !can_promise(w, t) {
        s.outcome.push("You've made him a promise already, or your offer isn't out.".into());
        return close(w, s, t, &st);
    }
    // How you'd use him: the term from your words.
    let term = s.heard.as_ref().and_then(|h| h.promise.as_ref()).and_then(|p| p.usage);
    let made = match (kind, term) {
        (pledge::Kind::Usage, Some(u)) => pledge::make_usage(w, t.i, t.j, u, t.ear),
        (pledge::Kind::Usage, None) => None,
        _ => pledge::make(w, t.i, t.j, kind, t.ear),
    };
    let Some((_, belief)) = made else { return close(w, s, t, &st) };
    let key = if belief >= pledge::BELIEVES { "believes" } else { "doubts" };
    let sp = speaker(w, t);
    let f = base(w, t);
    let keys = [format!("recruit.promise.{}.{key}", kind.key()), format!("recruit.promise.hs.{key}")];
    let name = who(w, t);
    if let Some(x) = say(w, s, 60, &keys, &sp, &f) {
        s.them(&name, x, None);
    }
    s.outcome.push(
        if key == "believes" {
            "They believe you. It's what they wanted to hear, and it binds you."
        } else {
            "They've heard promises before. They aren't sure they believe yours."
        }
        .to_string(),
    );
    let pos = w.people[t.i].player.position;
    let what = match (kind, term) {
        (pledge::Kind::Usage, Some(u)) => u.words(),
        _ => kind.words(pos),
    };
    s.outcome.push(format!("You promised {what}. It's checked once he's yours."));
    close(w, s, t, &st);
}

// ---------------------------------------------------------------------------
// Live talks v3, lane N5a: the same talk from typed lines. A typed line
// makes the same points, the same promises and the same end as the chips,
// through these doors, without the chips' lines (the voice says his).

/// Who a recruit's or a transfer's talk is with (lane N5a).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct With {
    /// His place in the people, and his id.
    pub i: usize,
    pub id: u32,
    /// Your program.
    pub j: usize,
    pub transfer: bool,
    /// Who hears it: him, or whoever decides for him.
    pub ear: Ear,
    pub at: Where,
    /// A call lands at half of a sit-down, a message at a quarter.
    pub scale: f32,
    /// The exchanges the talk allows (a call 3, a sit-down 6, a message 1,
    /// the family's call 2: Cain's 3 and 6, 2026-11-12).
    pub limit: u8,
}

/// Who a recruit's or a transfer's talk is with, if it is one.
pub fn with(w: &World, s: &Scene) -> Option<With> {
    let t = talk(w, s)?;
    Some(With {
        i: t.i,
        id: t.id,
        j: t.j,
        transfer: t.transfer,
        ear: t.ear,
        at: t.at,
        scale: t.scale(),
        limit: t.limit(),
    })
}

/// A point a typed line makes: the point itself, its group, what it adds
/// in full at this talk's scale (`case::lands`, the chip's own size), how
/// much of it counts again (`Talked::again`), how much he cares and your
/// proof.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typed {
    pub kind: Kind,
    pub group: Group,
    pub lean: f32,
    pub again: f32,
    pub care: f32,
    pub tier: Tier,
}

/// The points you can still make in this talk: the sheet's pitch points
/// you know, not made yet in it (the chips' own list, `on_table`).
pub fn typed_points(w: &World, s: &Scene) -> Vec<Kind> {
    let Some(t) = talk(w, s) else { return Vec::new() };
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    on_table(w, &t, s.id, &sheet).into_iter().map(|p| p.kind).collect()
}

/// The point a typed line makes: `kind` when you can make it now, else
/// your best point in `group` (the best chip in that group). None when
/// there's nothing left to say there in this talk.
pub fn typed_point(w: &World, s: &Scene, kind: Option<Kind>, group: Option<Group>) -> Option<Typed> {
    let t = talk(w, s)?;
    if exchanges_left(w, s) == 0 {
        return None;
    }
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let pts = on_table(w, &t, s.id, &sheet);
    let pt = match kind {
        Some(k) => pts.iter().find(|p| p.kind == k).copied(),
        None => best_in(&pts, group?).first().copied(),
    }?;
    typed_of(w, &t, s, pt)
}

/// A point on the table as a typed line makes it.
fn typed_of(w: &World, t: &Talk, s: &Scene, pt: &Point) -> Option<Typed> {
    let g = pt.kind.group()?;
    let tier = pt.tier().unwrap_or(Tier::Fair);
    let lean = t.scale() * case::lands(w, pt.care, tier, you(w));
    let place = place_of(pt.kind) as usize;
    let case = if t.transfer { portal::case_of(w, t.id) } else { case::of(&w.people[t.i], t.j) };
    let fresh = case.is_none_or(|c| !c.heard(place));
    let again = if fresh { 1.0 } else { w.folk.talked.again_in(w.today, s.id, t.id, pt) };
    Some(Typed { kind: pt.kind, group: g, lean, again, care: pt.care, tier })
}

/// What `land_typed` would move your case by with this point at `lean`,
/// read before the line lands (the landing read, agreed by Cain
/// 2026-11-17): the case keeps the best point in each group and its cap,
/// so a point a better one already covers moves nothing.
pub fn typed_moves(w: &World, s: &Scene, p: &Typed, lean: f32) -> f32 {
    let Some(t) = talk(w, s) else { return 0.0 };
    let case = if t.transfer { portal::case_with(w, t.id) } else { Some(case::case_now(&w.people[t.i], t.j)) };
    case.map_or(0.0, |mut c| c.add(p.group, lean, p.again, w.today))
}

/// Whether you have something that backs a point (`kind`, else anything in
/// `group`), made in this talk already or not: a point you know, from the
/// pitch.
pub fn typed_backed(w: &World, s: &Scene, kind: Option<Kind>, group: Option<Group>) -> bool {
    let Some(t) = talk(w, s) else { return false };
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    sheet.points.iter().any(|p| {
        p.known
            && matches!(p.kind.family(), Family::Pitch(_))
            && match kind {
                Some(k) => p.kind == k,
                None => group.is_some() && p.kind.group() == group,
            }
    })
}

/// His reaction to a typed point, as he shows it (the chip's own rule:
/// he may dress it up, keep it close or be polite).
pub fn typed_reaction(w: &World, s: &Scene, p: &Typed, lean: f32) -> Option<Ev> {
    let t = talk(w, s)?;
    Some(words_ev(shown(w, &t, p.group, truth(p.care, lean, p.tier))))
}

/// Makes a typed point real as `make_point` does, without its lines: the
/// case (the best point in each group, comebacks at a half and a quarter),
/// what he has heard from you and the row on his file. `lean` is what the
/// game sized it to, never over the chip's `Typed.lean`. Returns what the
/// case moved.
pub fn land_typed(w: &mut World, s: &mut Scene, p: &Typed, lean: f32) -> f32 {
    let Some(t) = talk(w, s) else { return 0.0 };
    let mut st = St::of(s);
    st.made |= bit(p.group);
    st.used += 1;
    st.put(s);
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let Some(pt) = sheet.get(p.kind).cloned() else { return 0.0 };
    let today = w.today;
    let place = place_of(p.kind) as usize;
    let fresh = case_for(w, &t).is_some_and(|c| !c.heard(place));
    if fresh {
        w.folk.talked.forget_point(t.id, &pt);
    }
    let again = if fresh { 1.0 } else { w.folk.talked.again_in(today, s.id, t.id, &pt) };
    let delta = match case_for(w, &t) {
        Some(c) => {
            c.hear(place);
            c.add(p.group, lean, again, today)
        }
        None => 0.0,
    };
    let code = (POINT + place_of(p.kind)).to_string();
    w.folk.talked.note_in(today, s.id, t.id, &pt, lean > 0.0, &code);
    let says = shown(w, &t, p.group, truth(p.care, lean, p.tier));
    note(w, &t, p.group as u8, words_ev(says), None);
    delta
}

/// What he told you he wants in a typed talk, on his file as the chips'
/// "tell me what you're looking for" puts it (`tell`): the first group he
/// named as what matters most, the next as what comes next.
pub fn told_typed(w: &mut World, s: &Scene, groups: &[Group]) {
    let Some(t) = talk(w, s) else { return };
    for (g, ev) in groups.iter().zip([Ev::ToldFirst, Ev::ToldSecond]) {
        note(w, &t, *g as u8, ev, None);
    }
}

/// A typed straight answer on a group (the chip's "be straight"): no pull,
/// and he believes your promises a little more.
pub fn straight_typed(w: &mut World, s: &mut Scene, g: Group, kind: Option<Kind>) {
    let Some(t) = talk(w, s) else { return };
    let mut st = St::of(s);
    st.straight = st.straight.saturating_add(1);
    st.made |= bit(g);
    st.used += 1;
    st.put(s);
    let today = w.today;
    if let Some(c) = case_for(w, &t) {
        c.straight = c.straight.saturating_add(1);
        c.on = c.on.max(today);
    }
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    if let Some(pt) = kind.and_then(|k| sheet.get(k)).cloned() {
        w.folk.talked.note_in(today, s.id, t.id, &pt, false, "straight");
    }
}

/// Whether being straight with him on group `g` is true (talk arguments
/// item 8): your proof there is weak next to his list, or you have none
/// (the chip's "be straight"); on his playing time also when the room at
/// his spot is shut to him (as many men ahead of him as it has starting
/// places), or when your staff plans no starting job for a
/// transfer.
pub fn straight_backed(w: &World, s: &Scene, g: Group) -> bool {
    let Some(t) = talk(w, s) else { return false };
    if g == Group::PlayingTime && place_shut(w, s) {
        return true;
    }
    claims::recruit(w, t.i, t.j, t.ear)
        .points
        .iter()
        .filter(|p| p.known && matches!(p.kind.family(), Family::Pitch(_)) && p.kind.group() == Some(g))
        .filter_map(|p| p.tier())
        .max()
        .is_none_or(|x| x == Tier::Weak)
}

/// Whether the place at his spot is shut to him as a newcomer, as he can
/// see it (talk arguments item 8): yes when as many of the men staying have
/// shown more than he has as it has starting places
/// (`spot_room::Room::shut`), or your staff plans no starting job for a
/// transfer; no when nobody he can see keeps him from starting
/// (`Room::clear`); None between, where nobody can prove it either way.
pub fn place(w: &World, s: &Scene) -> Option<bool> {
    let t = talk(w, s)?;
    if t.transfer {
        return Some(crate::world::recruiting::portal_place(w, t.i, t.j).is_some_and(|x| x.0 != PlayingTime::Starter));
    }
    let r = crate::world::spot_room::room(w, t.i, t.j);
    if r.shut() {
        Some(true)
    } else if r.clear() {
        Some(false)
    } else {
        None
    }
}

/// The place at his spot is shut to him (`place`).
pub fn place_shut(w: &World, s: &Scene) -> bool {
    place(w, s) == Some(true)
}

/// A promise of `kind` you won't make him (talk arguments item 8), in its
/// words, when you couldn't have backed it: it doesn't look likely from
/// the room at his spot (`likely` under `bar`), or for a transfer your
/// staff's plan for him doesn't hold it. None when you could have, when
/// his case already holds that promise from you, or for a kind this talk
/// can't promise.
pub fn unbacked(w: &World, s: &Scene, kind: &str, bar: f64) -> Option<String> {
    let t = talk(w, s)?;
    if t.transfer {
        let k = transfer_kind(kind)?;
        if portal::promised(w, t.id).is_some_and(|x| x.0 == k) {
            return None;
        }
        let (role, ..) = crate::world::recruiting::portal_place(w, t.i, t.j)?;
        let holds = match k {
            0 => role == PlayingTime::Starter,
            _ => matches!(role, PlayingTime::Starter | PlayingTime::Rotation),
        };
        return (!holds).then(|| if k == 0 { "a starting job".into() } else { "a real role".into() });
    }
    let (k, parts) = promise_parts(w, s, kind)?;
    if case::of(&w.people[t.i], t.j).is_some_and(|c| c.promise == k as u8 + 1) {
        return None;
    }
    (parts.likely < bar).then(|| k.words(w.people[t.i].player.position))
}

/// The exchanges this talk still has for your points (a call 3, a
/// sit-down 6, a message 1, the family's call 2): one point an exchange,
/// as the chips make them.
pub fn exchanges_left(w: &World, s: &Scene) -> u8 {
    talk(w, s).map_or(0, |t| t.limit().saturating_sub(St::of(s).used))
}

/// A point in your words, as its chip would say it (the ear's card and
/// the screen's ideas).
pub fn typed_point_words(w: &World, s: &Scene, k: Kind) -> Option<String> {
    let t = talk(w, s)?;
    let sheet = claims::recruit(w, t.i, t.j, t.ear);
    let pt = sheet.get(k)?;
    let tier = pt.tier().unwrap_or(Tier::Fair);
    Some(pitch_words(w, s, &t, pt, tier, false))
}

/// What he weighs in each group (1.0 as much as the rest), from where he
/// sits in this talk: his own or his decider's.
pub fn typed_cares(w: &World, s: &Scene) -> Option<[f32; 7]> {
    let t = talk(w, s)?;
    Some(care(w, &t))
}

/// Whether a promise can be made in this talk now: a high school recruit
/// with your offer out and no promise on his case yet (not by message), or
/// a transfer with none yet.
pub fn can_promise_now(w: &World, s: &Scene) -> bool {
    let Some(t) = talk(w, s) else { return false };
    if t.transfer {
        return portal::promised(w, t.id).is_none();
    }
    can_promise(w, &t)
}

/// Why a promise said in this talk can't be made (`can_promise_now` is
/// false), so "Heard as" and the voice say what it was rather than drop it.
#[derive(Clone, Debug, PartialEq)]
pub enum NoPromise {
    /// He holds your promise already: `same` when this line says it again,
    /// with what he holds in words ("a starting job").
    Held { same: bool, what: String },
    /// Your offer isn't out to him.
    NoOffer,
    /// Said by message: a promise is made in a talk or a call.
    Message,
}

/// Why a promise of `kind` ("start", "role", "usage" ...) can't be made in
/// this talk now, or None when it can (or this isn't a recruit's talk).
/// Before this a promise said a second time dropped out of "Heard as" and
/// left only "a question" (Hayden Sowder II's transfer call, 2026-12-12).
pub fn promise_blocked(w: &World, s: &Scene, kind: &str) -> Option<NoPromise> {
    let t = talk(w, s)?;
    if can_promise_now(w, s) {
        return None;
    }
    if t.transfer {
        let (held, _) = portal::promised(w, t.id)?;
        let what = match held {
            0 => "a starting job".to_string(),
            1 => "a real role".to_string(),
            _ => usage_words(w, t.id, t.j),
        };
        let said = if kind == "usage" { Some(2) } else { transfer_kind(kind) };
        return Some(NoPromise::Held { same: said == Some(held), what });
    }
    if let Some(held) = pledge::on_case(w, t.i, t.j) {
        let what = match held {
            pledge::Kind::Usage => usage_words(w, t.id, t.j),
            k => k.words(pledge::spot_on(w, t.i, t.j)),
        };
        let said = if kind == "usage" { Some(pledge::Kind::Usage) } else { hs_kind(kind) };
        return Some(NoPromise::Held { same: said == Some(held), what });
    }
    if t.at == Where::Message {
        return Some(NoPromise::Message);
    }
    Some(NoPromise::NoOffer)
}

/// A usage promise on his file in words ("how you'd use him" when its term
/// is gone).
fn usage_words(w: &World, id: u32, j: usize) -> String {
    pledge::usage_on(w, id, j).map_or_else(|| "how you'd use him".to_string(), |u| u.words())
}

/// How far he would believe a promise of this kind ("start", "role",
/// "position", "early_chance", "no_redshirt"), before you make it (the
/// voice says how he takes it). A transfer's start or role is read as
/// `portal::promise` reads it.
pub fn promise_belief(w: &World, s: &Scene, kind: &str) -> Option<f64> {
    let t = talk(w, s)?;
    if t.transfer {
        let k = transfer_kind(kind)?;
        let (role, _, perf, bar) = crate::world::recruiting::portal_place(w, t.i, t.j)?;
        return Some(dialogue::promise_pull(w, t.i, k, role, perf, bar).1);
    }
    let k = hs_kind(kind)?;
    Some(pledge::belief(w, k, t.i, t.j, t.ear))
}

/// The parts of a recruit's belief in a promise of `kind`, with the kind
/// (talk arguments item 5: the voice hears why he believes it or not). A
/// transfer's start or role as `portal::promise` reads it (`promise_belief`,
/// the same parts), its kind the high school one of the same words. None
/// for a kind this talk can't promise.
pub fn promise_parts(w: &World, s: &Scene, kind: &str) -> Option<(pledge::Kind, super::promise::Parts)> {
    let t = talk(w, s)?;
    if t.transfer {
        let k = transfer_kind(kind)?;
        let (_, _, perf, bar) = crate::world::recruiting::portal_place(w, t.i, t.j)?;
        let hs = if k == 0 { pledge::Kind::Start } else { pledge::Kind::Role };
        return Some((hs, dialogue::transfer_parts(w, t.i, k, perf, bar)));
    }
    let k = hs_kind(kind)?;
    Some((k, pledge::parts(w, k, t.i, t.j, t.ear)))
}

/// The high school promise a typed kind is, if it is one.
pub(crate) fn hs_kind(kind: &str) -> Option<pledge::Kind> {
    Some(match kind {
        "start" | "ahead_of" => pledge::Kind::Start,
        "role" | "touches" | "place" => pledge::Kind::Role,
        "position" => pledge::Kind::Position,
        "early_chance" => pledge::Kind::Early,
        "no_redshirt" => pledge::Kind::NoRedshirt,
        _ => return None,
    })
}

fn transfer_kind(kind: &str) -> Option<u8> {
    match kind {
        "start" | "ahead_of" => Some(0),
        "role" | "touches" | "place" => Some(1),
        _ => None,
    }
}

/// The spot a typed promise is about: the one your words named, else his.
pub(crate) fn promised_spot(w: &World, i: usize, p: &scene::PromiseRead) -> crate::positions::Position {
    p.position
        .filter(|_| p.kind == "position")
        .and_then(|k| crate::positions::Position::ALL.get(k as usize).copied())
        .unwrap_or(w.people[i].player.position)
}

/// A promise said in a typed line, counted the moment you say it (live
/// talks v3, question 4): the chip's promise (`pledge::make`, or a
/// transfer's `portal::promise`), with a usage term when your words named
/// one, on the spot your words named (`PromiseRead::position`). Returns
/// your promise in words and how far he believes it, or None when the talk
/// can't make one (one made already, your offer isn't out, no place for
/// him).
pub fn promise_typed(w: &mut World, s: &Scene, p: &scene::PromiseRead) -> Option<(String, f64)> {
    let (kind, term) = (p.kind.as_str(), p.usage);
    let t = talk(w, s)?;
    if !can_promise_now(w, s) {
        return None;
    }
    if t.transfer {
        let (_, belief, _) = match (kind, term) {
            ("usage", Some(u)) => portal::promise_usage(w, t.id, u)?,
            _ => portal::promise(w, t.id, transfer_kind(kind)?)?,
        };
        let what = match (kind, term) {
            ("usage", Some(u)) => u.words(),
            _ if transfer_kind(kind) == Some(0) => "him a starting job".into(),
            _ => "him a real role".into(),
        };
        return Some((what, belief));
    }
    let pos = promised_spot(w, t.i, p);
    let (k, made) = match (kind, term) {
        ("usage", Some(u)) => (pledge::Kind::Usage, pledge::make_usage(w, t.i, t.j, u, t.ear)),
        _ => {
            let k = hs_kind(kind)?;
            (k, pledge::make_at(w, t.i, t.j, k, pos, t.ear))
        }
    };
    let (_, belief) = made?;
    let what = match (k, term) {
        (pledge::Kind::Usage, Some(u)) => u.words(),
        _ => k.words(pos),
    };
    Some((what, belief))
}

/// The talk's end from typed lines, as the chips end it: a transfer's talk
/// goes on his file, and he may have heard enough. `delta` is what the
/// talk moved the case.
pub fn end_typed(w: &mut World, s: &mut Scene, delta: f32) {
    let Some(t) = talk(w, s) else { return s.end() };
    let made = Group::ALL.iter().filter(|&&g| typed_made(w, &t, g)).fold(0u8, |m, &g| m | bit(g));
    s.outcome.push(
        match mood_at(delta, t.scale()) {
            "warm" => "He leans your way: the talk gave him what he came for.",
            "flat" => "Polite. He'll think it over.",
            _ => "It cooled him: you sold what he doesn't weigh, or what you can't back up.",
        }
        .to_string(),
    );
    finish(w, s, &t, delta, made);
}

/// Whether this case has a point in a group (for the file's words).
fn typed_made(w: &World, t: &Talk, g: Group) -> bool {
    let case = if t.transfer { portal::case_of(w, t.id) } else { case::of(&w.people[t.i], t.j) };
    case.is_some_and(|c| c.has(g))
}

#[cfg(test)]
mod tests {
    /// "His parents calls you" (Cain 2026-12-20, from PR 1280): the verb and
    /// the pronoun follow whoever decides for him.
    #[test]
    fn the_family_call_agrees_with_who_calls() {
        let said = |d: &str| {
            let they = super::caller_pronoun(d);
            let wants = if they == "They" { "want" } else { "wants" };
            format!("{d} {} you. {they} {wants} to hear it.", super::verb(d, "calls", "call"))
        };
        assert_eq!(said("His parents"), "His parents call you. They want to hear it.");
        assert_eq!(said("His mother"), "His mother calls you. She wants to hear it.");
        assert_eq!(said("His grandmother"), "His grandmother calls you. She wants to hear it.");
        assert_eq!(said("His father"), "His father calls you. He wants to hear it.");
        assert_eq!(said("His guardian"), "His guardian calls you. They want to hear it.");
    }
}
