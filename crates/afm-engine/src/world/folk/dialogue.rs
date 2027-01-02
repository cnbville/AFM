//! Talks off the game day (dialogue D7-D9, D11-D13, lane 14): a home
//! visit's talk with a recruit and the family member who decides (D7, its
//! talk in `pitch` since talk facts lane L5); a
//! combine interview as a timed talk (D8); the high school coach taking a
//! college staff's call about one of his players (D9); your own job
//! interviews (D11); the weekly staff meeting where a coordinator argues
//! for a change (D12); the players-only meeting a losing streak brings
//! (D13); agents in their own voice in contract talks (D10). What each
//! does comes from the people in it; the AI's head
//! coaches make the same home visits and their captains call the same
//! meetings. Sizes are Claude's picks (proposed, not confirmed).

use super::Team;
use super::cast::{self, Role as CastRole};
use super::claims::rooms;
use super::scene::{self, Kind, Pick, Scene, Who};
use super::voice::{Facts, Pen, Speaker};
use crate::calendar::{Date, Event, Kind as CalKind, Level, Loudness, Weekday};
use crate::player::{PlayingTime, Trait};
use crate::same::Same;
use crate::text::upper_first;
use crate::world::coach::{Employer, Role};
use crate::world::{Stage, World};

/// What these talks keep between days.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct State {
    /// Your word to a college staff about one of your players (D9).
    pub calls: Vec<CallWord>,
    /// Your job interviews: (employer, role, how it went, the day).
    pub interviews: Vec<(Employer, Role, f32, Date)>,
    /// The last staff meeting's case, checked after the next game (D12).
    pub case: Option<Case>,
    /// Players-only meetings: (team, day), the last per team kept.
    pub players_only: Vec<(Team, Date)>,
    /// The last week a college staff called you (D9).
    pub called: Option<Date>,
    /// The last game a staff meeting followed (D12).
    pub met: Option<Date>,
    /// The last change that went in, whole or half: his case and its day.
    /// He gives it time (`CASE_RESTS`) before he brings the same one again.
    #[serde(default)]
    pub changed: Option<(u8, Date)>,
}

/// What you told a college staff about a player (D9).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct CallWord {
    pub id: u32,
    pub program: usize,
    pub date: Date,
    /// 0 sold him, 1 straight, 2 protected him.
    pub word: u8,
    /// What the staff asked about that was a real worry: 0 none, 1 his
    /// grades, 2 his character.
    pub concern: u8,
    pub settled: bool,
    /// What a call in your own words came to (live talks v3, lane N5a):
    /// how much you covered for him, were straight and sold him, each
    /// line weighed as said. None for a chip, which `word` says alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<CallSaid>,
}

/// Everything your own words on a college staff's call did, added up: a
/// claim that covers for him by how far it is from the truth, a straight
/// word, a word that sells him, each about 1 for one plain line.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CallSaid {
    pub cover: f32,
    pub straight: f32,
    pub sold: f32,
}

/// A coordinator's case at the staff meeting (D12).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Case {
    pub coach: usize,
    /// 0 more pressure, 1 more zone, 2 run more, 3 throw more.
    pub kind: u8,
    /// 0 agreed, 1 halfway, 2 overruled.
    pub said: u8,
    pub date: Date,
    /// The unit's points (scored for the offense, allowed for the defense)
    /// in the game before.
    pub before: i32,
    /// Your own case instead of his (live talks LT17): the move you made
    /// (`MOVES`), argued against his numbers. `said` is 2 then: you
    /// overruled his case.
    #[serde(default)]
    pub mine: Option<u8>,
}

fn z(v: f64) -> f64 {
    (v - 10.0) / 10.0
}

fn line(w: &mut World, s: &Scene, k: u64, key: &str, who: &Speaker, f: &Facts) -> String {
    let mut pen = scene::pen(w, s, k);
    // A speaker no tagged version fits says one of the plain ones.
    let t = pen
        .part(key, who, f)
        .or_else(|| pen.part(key, &Speaker { key: who.key, tags: Vec::new() }, f))
        .map(|x| super::voice::tidy(&x))
        .unwrap_or_default();
    pen.put(w);
    t
}

// ---------------------------------------------------------------------------
// D7: the home visit, and D7b a transfer's call, home visit and campus
// sit-down (portal recruiting, Cain 2026-11-07: "there is no reason why I
// shouldn't have the same options with a portal player that I have with an
// HS player"). The talks themselves are `pitch` (talk facts lane L5, on the
// fact sheet); what each school's talks add up to is its case (`case`).
// Here: setting the talks up, and every AI staff's case in one step, the
// same formula on the program's own grades. Every program that wants a
// transfer calls (real practice: within hours of his name going into the
// database), and his finalists host him on campus.

/// Where a transfer talk happens (a scene's `f[1]`).
pub(crate) const ON_PHONE: f32 = 0.0;
pub(crate) const AT_HOME: f32 = 1.0;
pub(crate) const ON_CAMPUS: f32 = 2.0;

/// A promise's pull at its fullest, in appeal points: a starting job, a
/// real role (proposed, not confirmed: a starting job about the size of
/// a sold official visit and a good living room together, as real
/// transfers, quarterbacks above all, choose on the job they're promised).
const PROMISE_PULL: [f64; 2] = [0.06, 0.035];

/// What the head coaches' talks in a living room add to a school's pull
/// on a recruit: its case (`case::pull`).
pub(crate) fn home_talk(p: &crate::world::Person, j: usize) -> f64 {
    super::case::pull(p, j)
}

/// Your home visit is set: its talk waits on the day.
pub(crate) fn home_visit_set(w: &mut World, id: u32, j: usize, d: Date) {
    let Some(i) = super::person(w, id) else { return };
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::HomeVisit, d, format!("Home visit: {name}"));
    s.place = format!("The {} family's living room, {}", last_name(&name), w.high_schools[w.people[i].hs].town.clone());
    s.a = id as u64;
    s.b = j as u64;
    s.who = vec![Who::Player(id), Who::Group(decider_words(w, i).to_string())];
    scene::add(w, s);
}

/// A visit called off takes its talk with it.
pub(crate) fn home_visit_off(w: &mut World, id: u32, why: &str) {
    for s in w.folk.scenes.iter_mut().filter(|s| s.kind == Kind::HomeVisit && s.a == id as u64 && !s.done) {
        s.outcome.push(why.to_string());
        s.handed = Some("nobody".into());
        s.end();
    }
}

pub(super) fn last_name(n: &str) -> &str {
    crate::world::names::surname_of(n)
}

/// Who decides in his family, in words.
pub(crate) fn decider_words(w: &World, i: usize) -> &'static str {
    use crate::world::background::{Decider, FamilyStructure};
    let p = &w.people[i];
    match p.family.decider {
        Decider::Himself => "He decides himself",
        Decider::Grandparent => "His grandmother",
        Decider::Handler => "His trainer",
        Decider::Parent => match p.family.structure {
            // The one family read the talk's own cards use (`pronoun::family`),
            // so a single father's call isn't filed as his mother's.
            FamilyStructure::SingleParent if crate::world::folk::persona::home::single_dad(w, i) => "His father",
            FamilyStructure::SingleParent => "His mother",
            FamilyStructure::Grandparents => "His grandmother",
            FamilyStructure::Foster => "His guardian",
            FamilyStructure::TwoParents => "His parents",
        },
    }
}

/// The man who calls a recruit or a transfer for a staff: his position
/// coach, else the head coach.
pub(crate) fn caller(w: &World, i: usize, j: usize) -> Option<usize> {
    let group = crate::world::coach::Group::of(w.people[i].player.position);
    w.programs[j].position_coaches[group as usize].or(w.programs[j].head_coach)
}

fn talk_seed(w: &World, i: usize, j: usize, salt: u64) -> u64 {
    w.options.seed as u64 ^ (w.people[i].player.id as u64) << 20 ^ (j as u64) << 44 ^ salt
}

/// A staff's call to a transfer it wants: every AI staff's, and yours when
/// your staff works the portal: its case in one step, a call's points at a
/// call's pull (`case::PHONE`).
pub(crate) fn staff_call(w: &World, i: usize, j: usize, role: PlayingTime, nil: f64) -> f64 {
    staff_call_case(w, i, j, role, nil).total() as f64
}

fn staff_call_case(w: &World, i: usize, j: usize, role: PlayingTime, nil: f64) -> super::case::Case {
    use super::case;
    let back = case::transfer_backing(w, i, j, role, nil);
    let c = caller(w, i, j);
    case::one_step(
        w,
        i,
        j,
        c,
        super::claims::Ear::Himself,
        back,
        case::CALL_EXCHANGES,
        case::PHONE,
        talk_seed(w, i, j, 0xCA11),
    )
}

/// A finalist's head coach with him at the end of his campus visit: what
/// his sit-down adds to the case before it, the staff's call or (for your
/// program when you called him) your own case. More scenes never raise
/// the ceiling: each group counts once, under the one cap.
pub(crate) fn staff_campus(
    w: &World,
    i: usize,
    j: usize,
    role: PlayingTime,
    nil: f64,
    before: Option<&super::case::Case>,
) -> f64 {
    use super::case;
    let call = match before {
        Some(c) => *c,
        None => staff_call_case(w, i, j, role, nil),
    };
    let back = case::transfer_backing(w, i, j, role, nil);
    let hc = w.programs[j].head_coach;
    let sit = case::one_step(
        w,
        i,
        j,
        hc,
        super::claims::Ear::Himself,
        back,
        case::SIT_DOWN_EXCHANGES,
        1.0,
        talk_seed(w, i, j, 0xCA5E),
    );
    let mut both = call;
    both.merge(&sit);
    (both.total() - call.total()) as f64
}

/// A promise to a transfer of how you'd use him (beside 0, a starting job,
/// and 1, a real role): it pulls as a real role, believed by its own term.
pub(crate) const USAGE: u8 = 2;

/// A promise's pull on a transfer (0 a starting job, 1 a real role) with
/// the role he'd have and how far he believes it: by what playing time
/// means to him and what it adds to that role. Yours and an AI staff's
/// (`ai_promise::transfer`).
pub(crate) fn transfer_pull(w: &World, i: usize, kind: u8, role: PlayingTime, belief: f64) -> f64 {
    let pt = super::claims::group_cares(&w.people[i], super::claims::Ear::Himself)
        [super::claims::Group::PlayingTime as usize] as f64;
    let k = (kind as usize).min(1);
    PROMISE_PULL[k] * pt * transfer_adds(k, role) * belief
}

/// What a promise adds to the role he'd have anyway.
fn transfer_adds(k: usize, role: PlayingTime) -> f64 {
    match (k, role) {
        (0, PlayingTime::Starter) => 0.15,
        (0, PlayingTime::Rotation) => 0.6,
        (0, _) => 1.0,
        (_, PlayingTime::Starter) => 0.0,
        (_, PlayingTime::Rotation) => 0.2,
        _ => 0.6,
    }
}

/// Your promise of a role to a transfer (0 a starting job, 1 a real role):
/// its pull at his decision and how far he believes it, 0-1. It pulls by
/// what playing time means to him and what it adds to the role he'd have
/// with you anyway; he believes it by your name for keeping your word
/// (straight with players), how you are with people, the answers you gave
/// him straight (`case::Case::belief`), and, for a starting job, how close
/// his play is to the starter's he'd have to beat (`bar`, both read at your
/// level).
pub(crate) fn promise_pull(
    w: &World,
    i: usize,
    kind: u8,
    role: PlayingTime,
    perf: f64,
    bar: Option<f64>,
) -> (f64, f64) {
    let belief = transfer_parts(w, i, kind, perf, bar).belief();
    (transfer_pull(w, i, kind, role, belief), belief)
}

/// The parts of a transfer's belief in your promise (`promise_pull`), for
/// the reason he believes it or not (the voice's real reason, 2026-12-12).
/// His belief (the promises design, sections 4 and 9; lane P1): the
/// trail's name and the answers you gave him straight in place of trust,
/// and for a starting job how close his play is to the starter's he'd
/// have to beat. For how you'd use him ([`USAGE`]), how likely the term
/// kept beside his file looks (`usage::likely`), as a recruit reads it
/// (`pledge::make_usage`): one doubt for what he says, his race and his
/// decision (room read lane RR3).
pub(crate) fn transfer_parts(w: &World, i: usize, kind: u8, perf: f64, bar: Option<f64>) -> super::promise::Parts {
    let j = match super::Team::seat(w) {
        Some(super::Team::College(c)) => c,
        _ => w.people[i].college.unwrap_or(0),
    };
    let plausible = match (kind, bar) {
        (USAGE, _) => super::pledge::usage_on(w, w.people[i].player.id, j)
            .map_or(super::pledge::USAGE_UNREAD, |u| super::usage::likely(w, i, &u)),
        (0, Some(b)) => (1.0 - 0.06 * (b - perf).max(0.0)).clamp(0.3, 1.0),
        _ => 1.0,
    };
    super::promise::parts_out(w, i, j, super::claims::Ear::Himself, plausible)
}

/// Your talk with a transfer is set: a call now, a sit-down at his home or
/// at the end of his campus visit on its day.
pub(crate) fn transfer_talk(w: &mut World, id: u32, j: usize, d: Date, at: f32) -> u32 {
    let Some(s) = transfer_scene(w, id, j, d, at) else { return 0 };
    scene::add(w, s)
}

/// Your staff's first call to a transfer on your list (delegation step 3):
/// the coach over his room makes your case, as a call you hand on. The
/// call's scene, done.
pub(crate) fn staff_transfer_call(w: &mut World, id: u32, j: usize, d: Date) -> Option<u32> {
    let mut s = transfer_scene(w, id, j, d, ON_PHONE)?;
    s.with_staff = true;
    let sid = scene::add_taken(w, s);
    scene::hand(w, sid).ok().map(|s| s.id)
}

fn transfer_scene(w: &World, id: u32, j: usize, d: Date, at: f32) -> Option<Scene> {
    let i = super::person(w, id)?;
    let name = w.people[i].name.clone();
    let from = w.people[i].college.map(|c| w.program_name(c).to_string()).unwrap_or_default();
    let (kind, title, place) = if at == ON_CAMPUS {
        (
            Kind::PortalVisit,
            format!("Official visit: {name}"),
            format!("Your office, the end of {}'s visit", first_of(&name)),
        )
    } else if at == AT_HOME {
        (
            Kind::PortalVisit,
            format!("Home visit: {name}"),
            format!("The {} family's living room, {}", last_name(&name), w.high_schools[w.people[i].hs].town.clone()),
        )
    } else {
        (Kind::PortalCall, format!("A call to {name}"), format!("On the phone with {} of {from}", first_of(&name)))
    };
    let mut s = Scene::new(kind, d, title);
    s.place = place;
    s.a = id as u64;
    s.b = j as u64;
    s.f[1] = at;
    s.stops = at != ON_PHONE;
    s.who = vec![Who::Player(id)];
    Some(s)
}

/// A transfer's visit called off takes its talk with it (the talk at
/// that place on that day).
pub(crate) fn transfer_visit_off(w: &mut World, id: u32, d: Date, at: f32, why: &str) {
    for s in w
        .folk
        .scenes
        .iter_mut()
        .filter(|s| s.kind == Kind::PortalVisit && s.a == id as u64 && s.date == d && s.f[1] == at && !s.done)
    {
        s.outcome.push(why.to_string());
        s.handed = Some("nobody".into());
        s.end();
    }
}

fn first_of(n: &str) -> &str {
    n.split_whitespace().next().unwrap_or(n)
}

// ---------------------------------------------------------------------------
// D9: a college staff calls the high school coach.

/// Wednesdays in the recruiting year: now and then a college staff that
/// wants one of your players calls you about him. A call to his coach is
/// allowed in any recruiting period.
pub(crate) fn college_calls(w: &mut World, d: Date) {
    let Some(h) = crate::world::scouting::hs::school(w) else { return };
    if d.weekday() != Weekday::Wed {
        return;
    }
    if w.folk.dialogue.called.is_some_and(|c| c.days_to(d) < 13) {
        return;
    }
    let sign = w.dates.season + 1;
    let mut cands: Vec<(usize, usize)> = Vec::new();
    for &i in &w.high_schools[h].roster {
        let p = &w.people[i];
        if p.stage != Stage::HighSchool || p.cal.signed.is_some() || p.class_of > sign + 1 {
            continue;
        }
        if let Some(&j) = p.cal.offers.iter().find(|&&j| super::roll(w, 0xD9, (j as u64) << 32 ^ d.0 as u64) < 0.5) {
            cands.push((i, j));
        }
    }
    if cands.is_empty() || super::roll(w, 0xD9A, d.0 as u64) > 0.6 {
        return;
    }
    let (i, j) = cands[(super::roll(w, 0xD9B, d.0 as u64) * cands.len() as f64) as usize % cands.len()];
    w.folk.dialogue.called = Some(d);
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::CollegeCall, d, format!("{} calls about {name}", w.program_name(j)));
    s.stops = false;
    s.place = "Your office, between classes".into();
    s.a = w.people[i].player.id as u64;
    s.b = j as u64;
    s.c = concern(&w.people[i]) as i64;
    s.who = vec![Who::Player(w.people[i].player.id)];
    scene::add(w, s);
}

/// A real worry a college staff would ask about: 1 his grades, 2 his
/// character, 0 none.
pub(crate) fn concern(p: &crate::world::Person) -> u8 {
    let trouble = p.incident
        || p.player.history.iter().any(|h| {
            h.events.has(crate::player::DevelopmentEvent::Suspended)
                || h.events.has(crate::player::DevelopmentEvent::Dismissed)
        });
    if crate::world::grades::gpa(p) < 2.5 {
        1
    } else if trouble || p.player.personality.traits.get(Trait::Professionalism) <= 6.0 {
        2
    } else {
        0
    }
}

fn call_open(w: &mut World, s: &mut Scene) {
    let id = s.a as u32;
    let j = s.b as usize;
    let Some(i) = super::person(w, id) else { return s.end() };
    let kid = super::player_link(w, i);
    let school = w.program_name(j).to_string();
    let caller = w.programs[j].position_coaches[crate::world::coach::Group::of(w.people[i].player.position) as usize]
        .or(w.programs[j].head_coach);
    let (cname, sp) = match caller {
        Some(c) => (w.coaches[c].name.clone(), Speaker::coach(w, c)),
        None => (
            format!("{school}'s recruiting coordinator"),
            Speaker { key: 0xD9C0 ^ j as u64, tags: vec!["coach", "college"] },
        ),
    };
    if let Some(c) = caller {
        s.who.push(Who::Coach(c));
    }
    let about = ["football", "grades", "character"][s.c.clamp(0, 2) as usize];
    let f = Facts::new().with("name", w.people[i].name.split_whitespace().next().unwrap_or("").to_string());
    let ask = line(w, s, 1, &format!("hscall.ask.{about}"), &sp, &f);
    s.narrate(format!("{cname} from {school} is on the line about {kid}."));
    s.them(&cname, ask, None);
    let worry = s.c != 0;
    s.pick(
        901,
        "\"He's the best player I've coached. Take him.\"",
        "Sell him",
        "warm",
        "More staffs look at his film. If he busts, your word costs you with them.",
    );
    s.pick(
        902,
        if worry {
            "\"I'll be straight with you. Here's what you need to know.\""
        } else {
            "\"Here's who he is, the good and the work he has left.\""
        },
        "Be straight",
        "calm",
        "Your word holds its value with them, whatever he becomes.",
    );
    s.pick(
        903,
        if worry {
            "\"There's nothing there. He's a good kid.\""
        } else {
            "\"He's a good player. You've seen the film.\""
        },
        if worry { "Protect him" } else { "Keep it short" },
        "firm",
        if worry {
            "It may help him now. If it comes out later, they won't trust you again."
        } else {
            "Says little either way."
        },
    );
}

fn call_answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let word = (code.saturating_sub(901)).min(2) as u8;
    let concern = s.c.clamp(0, 2) as u8;
    s.you(&scene::your_name(w), picked.label.trim_matches('"'));
    call_word(w, s, word, concern);
    s.end();
}

/// Your word on a college staff's call by a chip (your own words land
/// through `call_said`, weighed as said): 0 you sold him, 1 you were
/// straight, 2 you covered for him or kept it short. `concern` is the
/// worry they asked about that your word is judged on a year later (1 his
/// grades, 2 his character, 0 none). It reaches his recruitment as a call
/// you made would, goes on the trail, and is settled by `settle_calls`.
pub(crate) fn call_word(w: &mut World, s: &mut Scene, word: u8, concern: u8) {
    let id = s.a as u32;
    let j = s.b as usize;
    // Selling and a straight word both reach his recruitment the way a
    // call you made would (scouting/hs.rs promos).
    let strength = match word {
        0 => 2,
        1 if concern == 0 => 1,
        1 => 0,
        _ => 1,
    };
    w.scouting.hs.promoted.push(crate::world::scouting::hs::Promo {
        id,
        program: Some(j),
        date: w.today,
        strength,
        settled: None,
        warmth: 0.0,
    });
    w.folk.dialogue.calls.push(CallWord { id, program: j, date: w.today, word, concern, settled: false, said: None });
    // Your word to a college staff reaches the trail (the promises design,
    // section 4).
    w.folk.mine.word(
        super::Name::Trail,
        if word == 1 {
            0.02
        } else if word == 2 && concern > 0 {
            -0.03
        } else {
            0.0
        },
    );
    s.outcome.push(call_outcome(word, concern).to_string());
}

/// What your word on a college staff's call came to, in words.
pub(crate) fn call_outcome(word: u8, concern: u8) -> &'static str {
    match (word, concern) {
        (0, _) => "You sold him. They'll look harder at his film.",
        (1, 0) => "You told them who he is. They'll weigh it with the film.",
        (1, _) => "You told them. They'll weigh it, and they'll remember you were straight.",
        (_, 0) => "You kept it short.",
        _ => "You covered for him. If it comes out, they'll remember that too.",
    }
}

/// How much a sharp caller discounts a sell or a cover he can't see on
/// film, by his judgement (-1 to 1 around an ordinary man's), and what
/// telling him two things about the same worry costs your word now with a
/// sharp one. Proposed, not confirmed.
pub const CALL_SHARP: f64 = 0.25;
pub const CALL_MIXED: f64 = 0.03;

/// Your word on a college staff's call in your own words (live talks v3,
/// lane N5a), weighed as you said it rather than read as one of the chip's
/// three words: how hard you pushed him reaches his recruitment on the
/// promo's own scale (a sell and a cover push, a straight word on the
/// worry holds him back, a sharp caller discounts what he can't see on
/// film); the trail hears each part; a year on each part is settled
/// against what came true (`settle_calls`). At one plain line each it lands
/// where the chip does. `sharp` is the caller's judgement, -1 to 1.
pub(crate) fn call_said(w: &mut World, s: &mut Scene, said: CallSaid, concern: u8, sharp: f64) {
    let id = s.a as u32;
    let j = s.b as usize;
    let worry = concern > 0;
    let (cover, straight, sold) =
        (f64::from(said.cover).min(2.0), f64::from(said.straight).min(2.0), f64::from(said.sold).min(2.0));
    let push =
        1.0 + (0.6 * sold + 0.25 * cover) * (1.0 - CALL_SHARP * sharp) - if worry { 0.6 * straight } else { 0.0 };
    let strength = push.clamp(0.0, 2.0).round() as u8;
    w.scouting.hs.promoted.push(crate::world::scouting::hs::Promo {
        id,
        program: Some(j),
        date: w.today,
        strength,
        settled: None,
        warmth: 0.0,
    });
    // The word that stands for it where one word is read (the chip's
    // order: a cover, a straight word, a sell, else short).
    let word = if cover > 0.0 {
        2
    } else if straight > 0.0 {
        1
    } else if sold > 0.0 {
        0
    } else {
        2
    };
    w.folk.dialogue.calls.push(CallWord {
        id,
        program: j,
        date: w.today,
        word,
        concern,
        settled: false,
        said: Some(said),
    });
    let trail = 0.02 * straight.min(1.0) - if worry { 0.03 * cover.min(1.0) } else { 0.0 };
    w.folk.mine.word(super::Name::Trail, trail as f32);
    // Two things on the same worry: a sharp caller hears it now.
    let mixed = worry && cover > 0.0 && straight > 0.0;
    if mixed && sharp > 0.0 {
        let now = crate::world::scouting::hs::credibility(w, j);
        w.scouting.hs.credibility.insert(j, (now - CALL_MIXED * sharp).clamp(0.05, 0.95) as f32);
    }
    let about = if concern == 1 { "his grades" } else { "his character" };
    let mut out: Vec<String> = Vec::new();
    if cover > 0.0 && worry {
        out.push(format!("You covered for him on {about}. If it comes out, they'll remember."));
    }
    if straight > 0.0 {
        out.push(if worry {
            format!("You were straight about {about}. They'll remember that.")
        } else {
            "You told them who he is.".into()
        });
    }
    if mixed {
        out.push(if sharp > 0.0 {
            "They heard two different things from you, and they noticed.".into()
        } else {
            "They heard two different things from you.".into()
        });
    }
    if sold > 0.0 {
        out.push(match strength {
            2 => "You sold him. They'll look harder at his film.".into(),
            1 => "You put in a good word. They'll weigh it with the film.".into(),
            _ => "Your good word didn't outweigh the rest.".into(),
        });
    }
    if out.is_empty() {
        out.push(call_outcome(word, if worry { concern } else { 0 }).to_string());
    }
    s.outcome.extend(out);
}

/// A year after each call: a worry you hid that came true costs you with
/// that staff; one you told them about earns your word some weight,
/// whatever he became.
pub(crate) fn settle_calls(w: &mut World, d: Date) {
    let mut changes: Vec<(usize, f64, usize)> = Vec::new();
    for (k, c) in w.folk.dialogue.calls.iter().enumerate() {
        if c.settled || c.date.add(365) > d {
            continue;
        }
        let Some(i) = super::person(w, c.id) else {
            changes.push((c.program, 0.0, k));
            continue;
        };
        let p = &w.people[i];
        let came_true = match c.concern {
            1 => p.cal.academic_sit || p.cal.spring_ineligible || p.cal.fall_ineligible || p.college.is_none(),
            2 => p.cal.trouble || p.incident,
            _ => false,
        };
        let delta = match c.said {
            // Your own words: each part settled on its own, by how much of
            // it you said; one plain line of each is the chip's size.
            Some(x) if c.concern > 0 => {
                let (cover, straight, sold) =
                    (f64::from(x.cover).min(1.5), f64::from(x.straight).min(1.0), f64::from(x.sold).min(1.0));
                let told = 0.04 * straight * (1.0 - cover.min(1.0));
                let hid = if came_true { 0.10 * cover + 0.06 * sold * (1.0 - straight) } else { 0.0 };
                (told - hid).max(-0.16)
            }
            Some(_) => 0.0,
            None => match (c.word, c.concern > 0, came_true) {
                (1, true, _) => 0.04,
                (2, true, true) => -0.10,
                (0, true, true) => -0.06,
                _ => 0.0,
            },
        };
        changes.push((c.program, delta, k));
    }
    for (prog, delta, k) in changes {
        w.folk.dialogue.calls[k].settled = true;
        if delta != 0.0 {
            let now = crate::world::scouting::hs::credibility(w, prog);
            crate::world::ground::stores::set_credit(w, prog, (now + delta).clamp(0.05, 0.95) as f32);
        }
    }
    w.folk.dialogue.calls.retain(|c| !c.settled || c.date.add(800) > d);
}

// ---------------------------------------------------------------------------
// D11: your job interviews.

/// You put your name in for a head job whose search decides later: the
/// committee sits you down first.
/// A seat nobody holds sits you down today and fills when the talk is
/// over (`decides` None).
pub(crate) fn interview_set(w: &mut World, e: Employer, r: Role, decides: Option<Date>) -> Option<Date> {
    if r != Role::HeadCoach {
        return None;
    }
    let today = w.today;
    let d = decides.map_or(today, |x| today.add(2).min(x.add(-1)).max(today.add(1)));
    let team = Team::from_employer(e);
    let panel = panel(w, team);
    let mut s = Scene::new(
        Kind::JobInterview,
        d,
        format!("Interview: {}", crate::world::front_office::market::employer_name(w, e)),
    );
    s.team = Some(team);
    s.place = match team {
        Team::Nfl(_) | Team::Other(_) => "The owner's suite".into(),
        Team::College(_) => "A hotel conference room near the airport".into(),
        Team::High(_) => "The principal's office".into(),
    };
    s.a = employer_key(e);
    s.c = decides.is_none() as i64;
    s.who = panel.iter().map(|c| Who::Cast(c.r.token())).collect();
    scene::add(w, s);
    Some(d)
}

fn employer_key(e: Employer) -> u64 {
    match e {
        Employer::College(p) => p as u64,
        Employer::Nfl(t) => 1 << 32 | t as u64,
        Employer::HighSchool(h) => 2 << 32 | h as u64,
        Employer::Other(f) => 3 << 32 | f as u64,
    }
}

fn employer_of(k: u64) -> Employer {
    let i = (k & 0xFFFF_FFFF) as usize;
    match k >> 32 {
        0 => Employer::College(i),
        1 => Employer::Nfl(i),
        2 => Employer::HighSchool(i),
        _ => Employer::Other(i),
    }
}

/// The committee: a high school's principal and athletic director, a
/// college's athletic director and president, an NFL owner and his GM.
fn panel(w: &World, team: Team) -> Vec<cast::Cast> {
    let roles: &[CastRole] = match team {
        Team::High(_) => &[CastRole::Principal, CastRole::SchoolAd],
        Team::College(_) => &[CastRole::AthleticDirector, CastRole::President],
        Team::Nfl(_) | Team::Other(_) => &[CastRole::Owner, CastRole::Gm],
    };
    roles.iter().filter_map(|&r| cast::all(w, team, r).into_iter().next()).collect()
}

/// What a committee wants to hear, from the job and the people on it:
/// the plan (0 win now, 1 build it, 2 develop), the staff (0 bring your
/// own, 1 keep the good ones, 2 the best available) and the past (0 own a
/// failure, 1 point to results, 2 the people you made), the job you lost
/// (0 own it, 1 the man you worked for, 2 not enough time) and where the
/// players come from (`PLAYERS`, by level).
fn wants_of(w: &World, team: Team, panel: &[cast::Cast]) -> [u8; 5] {
    let mean = |f: fn(&cast::Cast) -> f64| panel_mean(panel, f);
    let (patience, warm, meddle) = (mean(|c| c.patience), mean(|c| c.warmth), mean(|c| c.meddling));
    let good = match team {
        Team::College(p) => w.programs[p].prestige_rel >= 0.6,
        Team::Nfl(t) => {
            let (wi, l, _) = w.nfl_record(t);
            wi >= l
        }
        _ => false,
    };
    let plan = if good && patience < 11.0 {
        0
    } else if matches!(team, Team::High(_)) || patience >= 13.0 {
        2
    } else {
        1
    };
    let staff = if meddle >= 13.0 {
        1
    } else if good {
        2
    } else {
        0
    };
    let past = if warm >= 13.0 {
        2
    } else if patience >= 12.0 {
        0
    } else {
        1
    };
    // A patient committee believes a job can end too soon, a warm one calls
    // the man you worked for, and everyone else wants you to own it.
    let last = if patience >= 14.0 {
        2
    } else if warm >= 12.0 {
        1
    } else {
        0
    };
    let players = match team {
        // The big names recruit the country; one in a hurry wants grown men
        // from the portal; the rest live off the schools around them.
        Team::College(_) if good => 1,
        Team::College(_) if patience < 9.0 => 2,
        Team::College(_) => 0,
        // An owner with his hands in it keeps the picks with his GM.
        Team::Nfl(_) | Team::Other(_) => {
            if meddle >= 12.0 {
                0
            } else if patience >= 11.0 {
                1
            } else {
                2
            }
        }
        Team::High(_) => {
            if warm >= 12.0 {
                0
            } else if patience >= 11.0 {
                1
            } else {
                2
            }
        }
    };
    [plan, staff, past, last, players]
}

fn panel_mean(panel: &[cast::Cast], f: fn(&cast::Cast) -> f64) -> f64 {
    panel.iter().map(f).sum::<f64>() / panel.len().max(1) as f64
}

/// The questions a committee can ask, in `QUESTIONS`' order.
const PLAN: usize = 0;
const STAFF: usize = 1;
const PAST: usize = 2;
const LAST: usize = 3;
const PLAYERS: usize = 4;

/// The three questions this committee asks you, in its own order. One is
/// always about you: the job you were let go from within the year, else your
/// record. The other two are what is on its mind: a losing season or an
/// impatient board asks for the plan, a meddling one for the staff, one that
/// draws few players for where they come from. What weighs most comes first,
/// and each committee leans its own way a little. Sizes are proposed, not
/// confirmed.
fn questions(w: &World, team: Team, panel: &[cast::Cast]) -> [usize; 3] {
    let z = |f: fn(&cast::Cast) -> f64| cast::Cast::z(panel_mean(panel, f));
    let seed = panel.first().map_or(0, |c| c.key());
    let own = |q: usize| 0.5 * crate::world::ground::unit(w.options.seed, &[0x1A7E, seed, w.year as u64, q as u64]);
    let losing = super::facts::seasons(w, team, 1).last().is_some_and(|s| s.losses > s.wins);
    let few = match team {
        Team::College(p) => 0.4 - w.programs[p].prestige_rel,
        _ => 0.0,
    };
    let mut other = [
        (0.9 - 0.5 * z(|c| c.patience) + if losing { 0.3 } else { 0.0 } + own(PLAN), PLAN),
        (0.8 + 0.8 * z(|c| c.meddling) + own(STAFF), STAFF),
        (0.8 + 0.5 * few + own(PLAYERS), PLAYERS),
    ];
    other.sort_by(|a, b| b.0.same_cmp(&a.0));
    let you = if super::farewell::lost(w).is_some() {
        (1.2 + own(LAST), LAST)
    } else {
        let past = rooms::past(w);
        let weak = past.games() >= rooms::RESULTS_GAMES && past.losses > past.wins;
        (0.8 + if weak { 0.3 } else { 0.0 } + own(PAST), PAST)
    };
    let mut asked = [other[0], other[1], you];
    asked.sort_by(|a, b| b.0.same_cmp(&a.0));
    asked.map(|x| x.1)
}

const QUESTIONS: [(&str, [&str; 3]); 5] = [
    (
        "plan",
        [
            "\"We win now. This roster can.\"",
            "\"We build it the right way, year by year.\"",
            "\"We find players and develop them.\"",
        ],
    ),
    (
        "staff",
        [
            "\"I'm bringing my own people.\"",
            "\"I'll keep the good ones you have.\"",
            "\"I'll hire the best coaches I can get.\"",
        ],
    ),
    (
        "past",
        [
            "\"Let me tell you about the year it went wrong.\"",
            "\"Look at what my teams did.\"",
            "\"Look at the people who came through my rooms.\"",
        ],
    ),
    (
        "last",
        [
            "\"That one is on me. I can tell you what I'd do differently.\"",
            "\"Call them. Ask the people I worked for.\"",
            "\"It takes longer than they gave me.\"",
        ],
    ),
    (
        "players",
        [
            "\"I start with the high schools around here.\"",
            "\"I go wherever the best ones are.\"",
            "\"The portal first. I want grown men in there now.\"",
        ],
    ),
];

/// Where the players come from, at a high school and with a club.
const PLAYERS_HS: [&str; 3] = [
    "\"From the hallways. I'll know every kid in this building.\"",
    "\"From the middle school. I start with them in the spring.\"",
    "\"Winning brings them out. They come once we win.\"",
];
const PLAYERS_PRO: [&str; 3] = [
    "\"Your scouts pick them. I coach the men I get.\"",
    "\"We pick them together, every one.\"",
    "\"I want the last word on the roster.\"",
];
const PLAYERS_LABELS: [[&str; 3]; 3] = [
    ["Close to home", "Anywhere", "The portal"],
    ["The hallways", "The middle school", "Winning"],
    ["Your scouts pick", "Together", "The last word"],
];

/// The level a committee hires for, in `PLAYERS_LABELS`' order.
fn level_of(team: Team) -> usize {
    match team {
        Team::College(_) => 0,
        Team::High(_) => 1,
        Team::Nfl(_) | Team::Other(_) => 2,
    }
}

const LABELS: [[&str; 3]; 5] = [
    ["Win now", "Build it", "Develop"],
    ["Your own staff", "Keep the good ones", "The best available"],
    ["Own a failure", "Point to results", "The people"],
    ["Own it", "Call them", "Not enough time"],
    PLAYERS_LABELS[0],
];

/// The code of one answer (`PLAIN_ANSWER` sits between the first three
/// questions' and the last two's).
fn code_of(q: usize, k: usize) -> u32 {
    if q < 3 { 931 + 3 * q as u32 + k as u32 } else { 941 + 3 * (q as u32 - 3) + k as u32 }
}

/// The question and the answer a code stands for.
fn answer_of(code: u32) -> (usize, u8) {
    match code {
        PLAIN_ANSWER => (PAST, 3),
        c if c > PLAIN_ANSWER => (((c - 941) / 3 + 3) as usize, ((c - 941) % 3) as u8),
        c => (((c - 931) / 3) as usize, ((c - 931) % 3) as u8),
    }
}

/// One answer to an interview question: its code, which of the three it
/// is (3 the plain answer), its words, the label on its button, and, when
/// your record contradicts it, the hint that says so.
struct Answer {
    code: u32,
    k: u8,
    text: String,
    label: String,
    /// It names your record (the year, the record, the man drafted).
    backed: bool,
    against: Option<String>,
}

/// What you can say to a question, given your record (item 19). An answer
/// your record backs names it: the year it went wrong, the record, the man
/// drafted. One your record contradicts (a losing or even record, or none,
/// held up as results; a failure the record doesn't show; people when no
/// one of yours was drafted) is still on the table in plain words, with a
/// hint that says the panel has your record in front of it: said, it costs
/// their trust (`against_cost`; Cain's yes, 2026-11-13). A winning record
/// over too few games is thin, not contradicted: its plain words cost
/// nothing. When your record backs none of the three, a plain answer stands
/// beside them (`PLAIN_ANSWER`), so there is always an honest one.
///
/// The job you lost: the man you worked for speaks for you when he said he
/// would (`farewell`), and a man who hasn't forgotten how you left does the
/// opposite.
fn interview_answers(w: &World, team: Team, q: usize, past: &rooms::Past) -> Vec<Answer> {
    let mut out = Vec::new();
    let lost = if q == LAST { super::farewell::lost(w) } else { None };
    for k in 0..3usize {
        let code = code_of(q, k);
        let label = if q == PLAYERS { PLAYERS_LABELS[level_of(team)][k] } else { LABELS[q][k] }.to_string();
        let plain = match (q, level_of(team)) {
            (PLAYERS, 1) => PLAYERS_HS[k],
            (PLAYERS, 2) => PLAYERS_PRO[k],
            _ => QUESTIONS[q].1[k],
        }
        .to_string();
        let (text, backed, against) = if let (Some((at, him, word)), 1) = (&lost, k) {
            match word {
                Some(true) => (format!("\"Call {him}, and ask how I work.\""), true, None),
                Some(false) => (plain, false, Some(format!("{him} hasn't forgotten how you left {at}."))),
                None => (plain, false, None),
            }
        } else if q == PAST {
            match k {
                0 => match past.failure() {
                    Some(x) => (format!("\"Let me tell you about {x}. It went wrong, and I know why.\""), true, None),
                    None => (
                        plain,
                        false,
                        Some(
                            "Your record shows no losing season, and no losing stretch of 8 games or more.".to_string(),
                        ),
                    ),
                },
                1 => match past.record_words(true).filter(|_| past.strong()) {
                    Some(r) => (format!("\"Look at what my teams did: {r}.\""), true, None),
                    // A short winning record: thin, not contradicted.
                    None if past.games() > 0 && past.wins > past.losses => (plain, false, None),
                    None => {
                        let why = match past.record_words(false) {
                            Some(r) => format!("Your record is {r}."),
                            None => "You have no record of your own yet.".to_string(),
                        };
                        (plain, false, Some(why))
                    }
                },
                _ => match past.people() {
                    Some(d) => (
                        format!(
                            "\"Look at the people who came through my rooms. {}, a {}-round pick in {}.\"",
                            d.name,
                            super::claims::words::round_word(d.round),
                            d.year
                        ),
                        true,
                        None,
                    ),
                    None => (plain, false, Some("No player of yours has been drafted.".to_string())),
                },
            }
        } else {
            (plain, false, None)
        };
        let against = against.map(|why| match q {
            LAST => format!("{why} They will hear it when they call: this costs their trust."),
            _ => format!("{why} They have your record in front of them: this costs their trust."),
        });
        out.push(Answer { code, k: k as u8, text, label, backed, against });
    }
    if q == PAST && !out.iter().any(|a| a.backed) {
        // Said as the record allows: a coach with games behind him has a
        // record, only not one of the three kinds.
        let (text, label) = if past.games() == 0 && !past.as_head {
            (PLAIN_TEXT, "No record yet")
        } else {
            (PLAIN_TEXT_RECORD, "Judge the plan")
        };
        out.push(Answer {
            code: PLAIN_ANSWER,
            k: 3,
            text: text.into(),
            label: label.into(),
            backed: false,
            against: None,
        });
    }
    out
}

/// An answer your record contradicts loses what it would have earned (only
/// the bad part of how it lands stays) and costs the panel's trust: this
/// much from a panel that shrugs off a sales pitch (honesty 5 or lower on
/// the 1-20 scale) ...
pub const INTERVIEW_AGAINST_LEAST: f64 = 0.15;
/// ... up to this much from an honest one (honesty 15 and up), between them
/// on a straight line. A miss is -0.3 and a hit 0.45 on the same scale.
/// Proposed, not confirmed.
pub const INTERVIEW_AGAINST_MOST: f64 = 0.3;

/// What an answer your record contradicts costs the panel's trust, by how
/// honest the panel is (rule 5 of the talk facts design: against the facts,
/// a cost).
fn against_cost(panel: &[cast::Cast]) -> f64 {
    let honesty = panel.iter().map(|c| c.honesty).sum::<f64>() / panel.len().max(1) as f64;
    let t = (0.5 + cast::Cast::z(honesty)).clamp(0.0, 1.0);
    INTERVIEW_AGAINST_LEAST + (INTERVIEW_AGAINST_MOST - INTERVIEW_AGAINST_LEAST) * t
}

/// What the panel says when your answer is one your record contradicts, if
/// the bank has nothing it can say.
const AGAINST_PLAIN: [&str; 3] = [
    "We went through your record before you came in. We didn't find that year.",
    "We have your record in front of us. That isn't what it says.",
    "We looked for your players in the draft. We didn't find any.",
];

/// The answer that stands beside the three when your record backs none of
/// them (a first-time head coach with no seasons, no stretch that went
/// wrong and no one drafted, or a record that is neither a winning one nor
/// a losing one over enough games). It lands between a hit and a miss,
/// like an answer one step from what they want, and costs no trust.
/// Proposed, not confirmed.
pub const PLAIN_ANSWER: u32 = 940;
const PLAIN_TEXT: &str = "\"I haven't run my own program yet. Judge me on how I'd build one.\"";
const PLAIN_TEXT_RECORD: &str = "\"My record is what it is. Judge me on how I'd build yours.\"";

fn interview_ask(w: &mut World, s: &mut Scene) {
    let slot = s.step.min(2) as usize;
    let team = s.team.unwrap_or(Team::from_employer(employer_of(s.a)));
    let panel = panel(w, team);
    let q = questions(w, team, &panel)[slot];
    let Some(c) = panel.get(slot % panel.len().max(1)) else { return s.end() };
    let sp = Speaker::cast(w, c);
    // The numbers behind the case reach the words (item 19): the chair's
    // last season and your own record. The fact part comes first; a part
    // with nothing to say falls back to today's plain question.
    let past = rooms::past(w);
    let mut f = Facts::new();
    rooms::chair(w, team, &mut f);
    past.fill(&mut f);
    if let Some((at, him, _)) = super::farewell::lost(w) {
        f.set("old_team", at);
        f.set("old_boss", him);
    }
    let key = match q {
        PLAYERS => format!("players.{}", ["college", "hs", "pro"][level_of(team)]),
        _ => QUESTIONS[q].0.to_string(),
    };
    let mut t = line(w, s, 10 + q as u64, &format!("interview.ask.{key}.facts"), &sp, &f);
    if t.is_empty() {
        t = line(w, s, 10 + q as u64, &format!("interview.ask.{key}"), &sp, &Facts::new());
    }
    s.them(&c.name, t, None);
    for a in interview_answers(w, team, q, &past) {
        s.pick(a.code, a.text, &a.label, "calm", a.against.as_deref().unwrap_or(""));
    }
}

fn interview_open(w: &mut World, s: &mut Scene) {
    let team = s.team.unwrap_or(Team::from_employer(employer_of(s.a)));
    let names: Vec<String> =
        panel(w, team).iter().map(|c| format!("{}, {}", c.link(), crate::text::lower(&c.title))).collect();
    s.narrate(format!("Across the table: {}.", names.join(" and ")));
    interview_ask(w, s);
}

fn interview_answer(w: &mut World, s: &mut Scene, code: u32) {
    let (q, k) = answer_of(code);
    let slot = s.step.min(2) as usize;
    let team = s.team.unwrap_or(Team::from_employer(employer_of(s.a)));
    let panel = panel(w, team);
    let want = wants_of(w, team, &panel);
    let aura = w.career.as_ref().map_or(10.0, |c| c.you.aura());
    let past = rooms::past(w);
    let answer = interview_answers(w, team, q, &past).into_iter().find(|x| x.k == k);
    let against = answer.as_ref().is_some_and(|x| x.against.is_some());
    // Each answer: on what they want, a miss, or between; how you come
    // across (Aura) carries every answer a little. The plain answer of a
    // coach with no record is between.
    let hit: f64 = if k == 3 {
        0.0
    } else if k == want[q] {
        0.45
    } else if (k as i16 - want[q] as i16).abs() == 1 {
        0.0
    } else {
        -0.3
    };
    // An answer your record contradicts: they have the record in front of
    // them. It can't earn the hit it was aiming at, and it costs their trust.
    let hit = if against { hit.min(0.0) - against_cost(&panel) } else { hit };
    s.f[slot] = (hit + 0.015 * (aura - 10.0)) as f32;
    let said = answer.map_or_else(|| QUESTIONS[q].1[(k as usize).min(2)].to_string(), |x| x.text);
    s.you(&scene::your_name(w), said.trim_matches('"'));
    if let Some(c) = panel.get(slot % panel.len().max(1)) {
        let sp = Speaker::cast(w, c);
        // What the panel makes of the number you just gave them (item 19):
        // a line that names it, before how they take it.
        // An answer your record contradicts gets the record read back to
        // you instead.
        if q == PAST && k < 3 {
            let mut f = Facts::new();
            rooms::chair(w, team, &mut f);
            past.fill(&mut f);
            let part = ["failure", "results", "people"][k as usize];
            let key = if against {
                format!("interview.react.past.against.{part}")
            } else {
                format!("interview.react.past.{part}")
            };
            let mut t = line(w, s, 40 + k as u64, &key, &sp, &f);
            if t.is_empty() && against {
                t = AGAINST_PLAIN[k as usize].to_string();
            }
            if !t.is_empty() {
                s.them(&c.name, t, None);
            }
        }
        let mood = if hit > 0.0 {
            "good"
        } else if hit < 0.0 {
            "bad"
        } else {
            "flat"
        };
        let t = line(w, s, 20 + q as u64, &format!("interview.react.{mood}"), &sp, &Facts::new());
        s.them(&c.name, t, None);
    }
    s.b |= against as u64;
    if slot < 2 {
        s.step = (slot + 1) as u8;
        interview_ask(w, s);
        s.step = slot as u8;
        return;
    }
    interview_close(w, s);
}

/// A job interview you wrapped up by talking before its last question
/// (live talks, `persona::talk::wrap`): the committee scores what it heard.
pub(crate) fn settle(w: &mut World, s: &mut Scene) {
    if s.kind == Kind::JobInterview {
        interview_close(w, s);
    }
}

/// The committee's verdict on the interview, and the seat filled after.
fn interview_close(w: &mut World, s: &mut Scene) {
    // What a typed talk did to the committee counts too (live talks v3,
    // the older meetings: `persona::meetings::after`); 0 with no talk.
    let score = s.f[0] + s.f[1] + s.f[2] + s.f[3];
    let e = employer_of(s.a);
    w.folk.dialogue.interviews.retain(|x| !(x.0 == e && x.1 == Role::HeadCoach));
    w.folk.dialogue.interviews.push((e, Role::HeadCoach, score, w.today));
    s.outcome.push(
        if score > 0.6 {
            "They liked what they heard. You'll be on the short list."
        } else if score > -0.2 {
            "A fair interview. It's up to the rest of your record now."
        } else {
            "It didn't go your way. They wanted to hear something else."
        }
        .to_string(),
    );
    if s.b == 1 {
        s.outcome.push("What they know about you didn't back what you told them.".into());
    }
    s.end();
    if s.c == 1 {
        fill_after(w, s, e);
    }
}

fn interview_hand(w: &mut World, s: &mut Scene) {
    let e = employer_of(s.a);
    w.folk.dialogue.interviews.retain(|x| !(x.0 == e && x.1 == Role::HeadCoach));
    w.folk.dialogue.interviews.push((e, Role::HeadCoach, -1.0, w.today));
    s.handed = Some("nobody".into());
    s.outcome.push("You missed the interview. The committee noticed.".into());
    if s.c == 1 {
        fill_after(w, s, e);
    }
}

/// A seat nobody holds is filled once you have sat down with them: by you,
/// or by the best name they have.
fn fill_after(w: &mut World, s: &mut Scene, e: Employer) {
    use crate::world::front_office::market;
    let prestige = crate::world::staff::prestige_of(w, e);
    crate::world::staff::fill_now(w, e, Role::HeadCoach, prestige);
    let name = market::employer_name(w, e);
    let offered =
        w.career.as_ref().is_some_and(|c| c.market.offers.iter().any(|o| o.employer == e && o.role == Role::HeadCoach));
    let got = crate::world::staff::holder(w, e, Role::HeadCoach);
    // Told to your face; one you missed answers by letter.
    if got.is_some() && s.handed.is_none() {
        crate::world::front_office::answers::answered(w, e, Role::HeadCoach);
    }
    s.outcome.push(if offered {
        format!("{name} wants you. Their offer is on your job market page.")
    } else {
        match got {
            Some(h) => format!("{name} went with {}.", w.coaches[h].name),
            None => format!("{name} didn't find its man yet."),
        }
    });
}

/// What your interview adds to a committee's read of you (market `bonus`).
pub(crate) fn interview_bonus(w: &World, e: Employer, r: Role) -> f64 {
    w.folk
        .dialogue
        .interviews
        .iter()
        .filter(|x| x.0 == e && x.1 == r && x.3.days_to(w.today) <= 120)
        .map(|x| x.2 as f64)
        .sum()
}

// ---------------------------------------------------------------------------
// D12: the weekly staff meeting.

/// A win by three scores or more leaves nobody asking for a change.
const EASY_WIN: i32 = 17;
/// A change is for the next game: with none inside two weeks (the season
/// over, a bowl a month off) nobody asks for one.
const CASE_AHEAD: i32 = 14;
/// Days a change that went in gets before the same coordinator asks for
/// more of it: three games.
const CASE_RESTS: i32 = 21;

/// The case a coordinator brings after a game, from what he saw in it:
/// the coordinator, the case and his unit's points. He needs a reason:
/// his unit fell short (28 or more allowed; under 28 scored) and its own
/// numbers say what would help. A game won going away gives none.
pub(crate) fn case_from(w: &World, g: &crate::world::seat::SeatGame, me: usize) -> Option<(usize, u8, i32)> {
    let team = Team::seat(w)?;
    let [oc, dc] = super::gametalk::coordinators(w, team);
    let side = if g.teams[0] == me { 0 } else { 1 };
    let them = 1 - side;
    let st = &g.stats;
    let [allowed, scored] = [st.score[them], st.score[side]];
    if scored - allowed >= EASY_WIN {
        return None;
    }
    let ours = &st.team[side];
    let theirs = &st.team[them];
    let carries = ours.plays.saturating_sub(ours.dropbacks).max(1) as f64;
    let ypc = ours.rush_yards / carries;
    let run_share = carries / ours.plays.max(1) as f64;
    let pressure = theirs.pressures as f64 / theirs.dropbacks.max(1) as f64;
    // Changed lately: he lets it work before he asks for the same again.
    let fresh = |kind: u8| w.folk.dialogue.changed.is_none_or(|(k, d)| k != kind || d.days_to(w.today) >= CASE_RESTS);
    let defense = [(pressure < 0.28, 0), (theirs.explosive >= 6, 1)];
    let offense = [(ypc >= 5.0 && run_share < 0.48, 2), (ypc < 3.3 && run_share > 0.45, 3)];
    let pick = |cases: [(bool, u8); 2]| cases.into_iter().find(|&(why, kind)| why && fresh(kind)).map(|x| x.1);
    let dc_case = dc.filter(|_| allowed >= 28).and_then(|c| Some((c, pick(defense)?, allowed)));
    dc_case.or_else(|| oc.filter(|_| scored < 28).and_then(|c| Some((c, pick(offense)?, scored))))
}

/// The morning after each of your games the staff meets (college on
/// Sunday, the NFL on Monday, a high school on Saturday): a coordinator
/// with a reason for a change has his case waiting for you when there is
/// a next game to change it for, and the last case is checked against the
/// game.
pub(crate) fn staff_meeting_day(w: &mut World, d: Date) {
    if w.career.as_ref().is_some_and(|c| c.role.is_some()) {
        return;
    }
    let Some((_, me)) = w.seat_team() else { return };
    let Some(g) = w.seat_games.last().filter(|g| g.date <= d && g.date.days_to(d) <= 1) else { return };
    if w.folk.dialogue.met.is_some_and(|m| m >= g.date) {
        return;
    }
    let g = g.clone();
    w.folk.dialogue.met = Some(g.date);
    check_case(w, &g, me);
    let ahead = crate::world::plans::upcoming(w).into_iter().find(|n| n.date > g.date);
    if ahead.is_none_or(|n| d.days_to(n.date) > CASE_AHEAD) {
        return;
    }
    let Some((coach, kind, before)) = case_from(w, &g, me) else { return };
    // The morning after the game (this step runs before the day's games).
    let date = g.date.add(1);
    let role = if kind <= 1 { "DC" } else { "OC" };
    let mut s = Scene::new(Kind::StaffMeeting, date, format!("Staff meeting: your {role} wants a change"));
    s.place = format!("The staff room, {}", crate::calendar::clock(7 * 60));
    s.a = coach as u64;
    s.b = kind as u64;
    s.c = before as i64;
    s.who = vec![Who::Coach(coach)];
    scene::add(w, s);
}

const CASES: [(&str, &str); 4] = [
    ("pressure", "more pressure"),
    ("zone", "more zone coverage"),
    ("run", "running it more"),
    ("pass", "throwing it more"),
];

/// Every move the plan can make at a staff meeting: his four cases, then
/// the two the other way on defense (live talks LT17: your own case).
pub const MOVES: [&str; 6] = [
    "more pressure",
    "more zone coverage",
    "running it more",
    "throwing it more",
    "less pressure",
    "more man coverage",
];

/// The moves you can make instead of his case (LT17, picks 954-959): the
/// others on his side of the ball, the menu short.
pub fn own_moves(his: u8) -> Vec<u8> {
    let side: &[u8] = if his <= 1 { &[0, 1, 4, 5] } else { &[2, 3] };
    side.iter().copied().filter(|&m| m != his).collect()
}

/// A move as the setting it changes, its way and its step, the terms a
/// typed game plan ask is heard in (`scene::PlanAsk`).
pub fn move_plan(m: u8) -> (&'static str, i8) {
    match m {
        0 => ("pressure", 1),
        1 => ("man", -1),
        2 => ("run", 1),
        3 => ("run", -1),
        4 => ("pressure", -1),
        _ => ("man", 1),
    }
}

/// The game the meeting follows: the morning after it (`staff_meeting_day`
/// sets the scene for the day after the game).
fn meeting_game(w: &World, s: &Scene) -> Option<crate::world::seat::SeatGame> {
    let (_, me) = w.seat_team()?;
    w.seat_games.iter().rev().find(|g| g.date.add(1) == s.date && (g.teams[0] == me || g.teams[1] == me)).cloned()
}

/// Where the game plan's guideline stands now and where an answer to the
/// case would move it, as shares (`shift_plan` moves it: `k` is 1.0 for
/// agreeing, 0.5 for halfway). Pressure, man coverage and the run share are
/// what the four cases move.
pub(crate) fn plan_step(w: &World, kind: u8, k: f64) -> (f64, f64) {
    let g = &w.plans.guide;
    match kind {
        0 => {
            let now = g.pressure.to.unwrap_or(0.3);
            (now, (now + 0.08 * k).clamp(0.05, 0.7))
        }
        1 => {
            let now = g.man.to.unwrap_or(0.4);
            (now, (now - 0.1 * k).clamp(0.05, 0.9))
        }
        2 => {
            let now = g.run.to.unwrap_or(0.44);
            (now, (now + 0.06 * k).clamp(0.2, 0.75))
        }
        3 => {
            let now = g.run.to.unwrap_or(0.44);
            (now, (now - 0.06 * k).clamp(0.2, 0.75))
        }
        4 => {
            let now = g.pressure.to.unwrap_or(0.3);
            (now, (now - 0.08 * k).clamp(0.05, 0.7))
        }
        _ => {
            let now = g.man.to.unwrap_or(0.4);
            (now, (now + 0.1 * k).clamp(0.05, 0.9))
        }
    }
}

/// One step of each move on the plan's guideline (`plan_step`): pressure
/// 8 points, man coverage 10, the run share 6.
pub(crate) const PLAN_STEP: [f64; 6] = [0.08, 0.1, 0.06, 0.06, 0.08, 0.1];

/// What the plan's guideline is for each move, in words.
pub(crate) const PLAN_WORDS: [&str; 6] =
    ["Pressure", "Man coverage", "The run share", "The run share", "Pressure", "Man coverage"];

fn pct(x: f64) -> i64 {
    (100.0 * x).round() as i64
}

fn meeting_open(w: &mut World, s: &mut Scene) {
    let c = s.a as usize;
    let kind = (s.b as usize).min(3);
    let sp = Speaker::coach(w, c);
    let name = w.coaches[c].name.clone();
    // The numbers behind the case reach the words (item 19): the game he is
    // arguing from. The fact part comes first; with the game gone from the
    // file, today's plain case stands.
    let game = meeting_game(w, s).zip(w.seat_team()).map(|(g, (_, me))| rooms::case(&g, me));
    let mut f = Facts::new();
    if let Some(n) = &game {
        n.fill(&mut f);
    }
    let mut t = String::new();
    if game.is_some() {
        t = line(w, s, 1, &format!("staffmeet.case.{}.facts", CASES[kind].0), &sp, &f);
    }
    if t.is_empty() {
        t = line(w, s, 1, &format!("staffmeet.case.{}", CASES[kind].0), &sp, &Facts::new());
    }
    s.narrate(format!("{} has the floor first, as he asked.", super::coach_link(w, c)));
    s.them(&name, t, None);
    if let Some(n) = &game {
        s.docs.push(case_doc(kind, n));
    }
    let (now, full) = plan_step(w, kind as u8, 1.0);
    let (_, half) = plan_step(w, kind as u8, 0.5);
    s.pick(
        951,
        format!("\"Do it. {} this week.\"", upper_first(CASES[kind].1)),
        "Agree",
        "calm",
        &format!(
            "{} in the plan goes from {}% to {}%. He owns it if it goes wrong.",
            PLAN_WORDS[kind],
            pct(now),
            pct(full)
        ),
    );
    s.pick(
        952,
        "\"Some of it. Meet me halfway.\"",
        "Halfway",
        "calm",
        &format!("{} goes from {}% to {}%. Nobody's happy, nobody's wrong.", PLAN_WORDS[kind], pct(now), pct(half)),
    );
    s.pick(
        953,
        "\"No. We stay with the plan.\"",
        "Overrule",
        "firm",
        "If his unit struggles again, he'll remember you said no.",
    );
    // Your own case instead (live talks LT17, question 5's short menu).
    for m in own_moves(kind as u8) {
        let (now, to) = plan_step(w, m, 1.0);
        s.pick(
            954 + m as u32,
            format!("\"No. I want {} this week.\"", MOVES[m as usize]),
            &format!("Your own call: {}", MOVES[m as usize]),
            "firm",
            &format!(
                "{} goes from {}% to {}%. He'll argue from his numbers, and it's on you if it goes wrong.",
                PLAN_WORDS[m as usize],
                pct(now),
                pct(to)
            ),
        );
    }
}

/// The game's numbers beside the case, as the box score has them.
fn case_doc(kind: usize, n: &rooms::Case) -> super::scene::Doc {
    use super::scene::{Doc, DocRow};
    let row = |a: &str, b: String| DocRow { pid: None, cells: vec![a.to_string(), b] };
    let rows = if kind <= 1 {
        vec![
            row("Points allowed", n.allowed.to_string()),
            row("Their passers pressured", format!("{}%", n.pressure)),
            row("Explosive plays they had", n.big.to_string()),
        ]
    } else {
        vec![
            row("Points scored", n.scored.to_string()),
            row("Yards a carry", format!("{:.1}", n.ypc)),
            row("Share of your plays that were runs", format!("{}%", n.run_share)),
        ]
    };
    Doc {
        title: format!(
            "{} {} {}-{}",
            match n.score[0].cmp(&n.score[1]) {
                std::cmp::Ordering::Greater => "Beat",
                std::cmp::Ordering::Less => "Lost to",
                std::cmp::Ordering::Equal => "Tied",
            },
            n.opp,
            n.score[0],
            n.score[1]
        ),
        note: format!("The game against {}, the numbers he is pointing at.", n.opp),
        cols: vec![String::new(), "Last game".into()],
        rows,
    }
}

fn meeting_answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let c = s.a as usize;
    let kind = (s.b as u8).min(3);
    // Your own case (LT17): a move on his side of the ball, one full step.
    let mine = code.checked_sub(954).map(|m| m as u8).filter(|m| own_moves(kind).contains(m));
    let said = if mine.is_some() { 2 } else { (code.saturating_sub(951)).min(2) as u8 };
    if let Some(m) = mine {
        shift_plan(w, m, 1.0);
    } else if said < 2 {
        shift_plan(w, kind, if said == 0 { 1.0 } else { 0.5 });
        w.folk.dialogue.changed = Some((kind, w.today));
    }
    w.folk.dialogue.case = Some(Case { coach: c, kind, said, date: w.today, before: s.c as i32, mine });
    s.you(&scene::your_name(w), picked.label.trim_matches('"'));
    let sp = Speaker::coach(w, c);
    let mood = ["yes", "half", "no"][said as usize];
    let t = line(w, s, 2, &format!("staffmeet.reply.{mood}"), &sp, &Facts::new());
    s.them(&w.coaches[c].name.clone(), t, None);
    s.outcome.push(match (mine, said) {
        (Some(m), _) => {
            format!("Your own call: {} this week. He argued from his numbers; it's yours now.", MOVES[m as usize])
        }
        (_, 0) => format!("You agreed: {} this week.", CASES[kind as usize].1),
        (_, 1) => format!("Halfway: a little {} this week.", CASES[kind as usize].1.trim_start_matches("more ")),
        _ => "You overruled him. The plan stands.".into(),
    });
    s.end();
}

fn meeting_hand(w: &mut World, s: &mut Scene) {
    // Your assistant head coach runs the meeting: the coordinator gets
    // half of what he asked.
    let kind = (s.b as u8).min(3);
    shift_plan(w, kind, 0.5);
    w.folk.dialogue.changed = Some((kind, w.today));
    w.folk.dialogue.case =
        Some(Case { coach: s.a as usize, kind, said: 1, date: w.today, before: s.c as i32, mine: None });
    s.handed = Some("your assistant head coach".into());
    s.outcome.push("Half the change went in.".into());
}

/// Moves the game plan's guideline toward the coordinator's case.
pub(crate) fn shift_plan(w: &mut World, kind: u8, k: f64) {
    use crate::game::guide::{Firm, Want};
    let g = &mut w.plans.guide;
    let firm = Firm::default();
    match kind {
        0 => {
            let now = g.pressure.to.unwrap_or(0.3);
            g.pressure = Want::new((now + 0.08 * k).clamp(0.05, 0.7), g.pressure.to.map_or(firm, |_| g.pressure.firm));
        }
        1 => {
            let now = g.man.to.unwrap_or(0.4);
            g.man = Want::new((now - 0.1 * k).clamp(0.05, 0.9), g.man.to.map_or(firm, |_| g.man.firm));
        }
        2 => {
            let now = g.run.to.unwrap_or(0.44);
            g.run = Want::new((now + 0.06 * k).clamp(0.2, 0.75), g.run.to.map_or(firm, |_| g.run.firm));
        }
        3 => {
            let now = g.run.to.unwrap_or(0.44);
            g.run = Want::new((now - 0.06 * k).clamp(0.2, 0.75), g.run.to.map_or(firm, |_| g.run.firm));
        }
        4 => {
            let now = g.pressure.to.unwrap_or(0.3);
            g.pressure = Want::new((now - 0.08 * k).clamp(0.05, 0.7), g.pressure.to.map_or(firm, |_| g.pressure.firm));
        }
        _ => {
            let now = g.man.to.unwrap_or(0.4);
            g.man = Want::new((now + 0.1 * k).clamp(0.05, 0.9), g.man.to.map_or(firm, |_| g.man.firm));
        }
    }
    w.plans.guide_set = Some(w.today);
}

/// How the unit did in the game after a case: -1 badly (the defense gave
/// up 28 or more, the offense scored under 17), 1 well (17 or fewer
/// allowed, 28 or more scored), else 0.
pub(crate) fn case_went(case: &Case, pts: i32) -> i8 {
    let defense = case.kind <= 1;
    let bad = if defense { pts >= 28 } else { pts < 17 };
    let good = if defense { pts <= 17 } else { pts >= 28 };
    if bad {
        -1
    } else if good {
        1
    } else {
        0
    }
}

/// What a case does to the coordinator's trust in you after the next game:
/// overruled and his unit struggled again -0.06, overruled and it went well
/// +0.01; agreed and it worked +0.03, agreed and it didn't -0.01. Your own
/// case instead (live talks LT17) at the same sizes: it went wrong, as an
/// overrule that went wrong; it worked, as an agreed case that worked.
pub(crate) fn case_trust(case: &Case, pts: i32) -> f32 {
    let went = case_went(case, pts);
    let (bad, good) = (went < 0, went > 0);
    match (case.mine.is_some(), case.said, bad, good) {
        (true, _, true, _) => -0.06,
        (true, _, _, true) => 0.03,
        (true, ..) => 0.0,
        (_, 2, true, _) => -0.06,
        (_, 2, _, true) => 0.01,
        (_, 0, _, true) => 0.03,
        (_, 0, true, _) => -0.01,
        _ => 0.0,
    }
}

/// Last week's case, checked against the game since: overruled and his
/// unit struggled again costs his trust in you; agreed and it worked earns
/// a little.
fn check_case(w: &mut World, g: &crate::world::seat::SeatGame, me: usize) {
    let Some(case) = w.folk.dialogue.case.take() else { return };
    if g.date <= case.date {
        w.folk.dialogue.case = Some(case);
        return;
    }
    let side = if g.teams[0] == me { 0 } else { 1 };
    let pts = if case.kind <= 1 { g.stats.score[1 - side] } else { g.stats.score[side] };
    let bad = case_went(&case, pts) < 0;
    let by = case_trust(&case, pts);
    if by != 0.0 {
        w.folk.mine.nudge(super::coach_key(case.coach), by);
    }
    if case.said == 2 && bad {
        let name = w.coaches[case.coach].name.clone();
        let text = match case.mine {
            Some(_) => {
                format!("{name} hasn't forgotten his numbers said otherwise. His unit struggled after your call.")
            }
            None => format!("{name} hasn't forgotten you overruled him. His unit struggled again."),
        };
        super::note(w, "staff", "Staff meeting".into(), text, None);
    }
}

// ---------------------------------------------------------------------------
// D13: the players-only meeting.

/// Mondays: a team on a losing streak (three in a row) may hold a
/// players-only meeting, called by its captains; what it does to the room
/// comes from them. Every college and NFL team, and yours at any level.
pub(crate) fn players_only_day(w: &mut World, d: Date) {
    if d.weekday() != Weekday::Mon {
        return;
    }
    let mut teams: Vec<(Team, Vec<usize>)> = Vec::new();
    if let Some(cs) = w.college.as_ref() {
        let mut lost: std::collections::BTreeMap<usize, Vec<(Date, bool)>> = std::collections::BTreeMap::new();
        for g in cs.games.iter().filter(|g| g.date < d && g.date.days_to(d) <= 40) {
            let Some(p) = g.played.filter(|p| !p.cancelled) else { continue };
            lost.entry(g.home).or_default().push((g.date, p.score[0] < p.score[1]));
            lost.entry(g.away).or_default().push((g.date, p.score[1] < p.score[0]));
        }
        for (t, mut v) in lost {
            v.sort_by_key(|x| x.0);
            if v.len() >= 3 && v.iter().rev().take(3).all(|x| x.1) && v.last().is_some_and(|x| x.0.days_to(d) <= 3) {
                teams.push((Team::College(t), w.programs[t].captains.clone()));
            }
        }
    }
    if w.nfl_season.is_some() {
        let mut lost: std::collections::BTreeMap<usize, Vec<(Date, bool)>> = std::collections::BTreeMap::new();
        for f in w.nfl_fixtures(None) {
            let (Some(when), Some(sc)) = (f.when, f.score) else { continue };
            if when >= d || when.days_to(d) > 30 {
                continue;
            }
            lost.entry(f.home).or_default().push((when, sc[0] < sc[1]));
            lost.entry(f.away).or_default().push((when, sc[1] < sc[0]));
        }
        for (t, mut v) in lost {
            v.sort_by_key(|x| x.0);
            if v.len() >= 3 && v.iter().rev().take(3).all(|x| x.1) && v.last().is_some_and(|x| x.0.days_to(d) <= 2) {
                let caps = w.clubs.get(t).map(|c| c.captains.clone()).unwrap_or_default();
                teams.push((Team::Nfl(t), caps));
            }
        }
    }
    // Your high school (or other league) team, from your own games.
    if let Some(seat) = Team::seat(w)
        && matches!(seat, Team::High(_) | Team::Other(_))
    {
        let me = match seat {
            Team::High(h) | Team::Other(h) => h,
            _ => 0,
        };
        let last: Vec<bool> = w
            .seat_games
            .iter()
            .rev()
            .take(3)
            .filter(|g| g.date.days_to(d) <= 30)
            .map(|g| {
                let s = if g.teams[0] == me { 0 } else { 1 };
                g.stats.score[s] < g.stats.score[1 - s]
            })
            .collect();
        if last.len() == 3 && last.iter().all(|&x| x) {
            teams.push((seat, Vec::new()));
        }
    }
    let mut usual: Vec<(std::mem::Discriminant<Team>, (f64, f64))> = Vec::new();
    for (team, caps) in teams {
        if w.folk.dialogue.players_only.iter().any(|x| x.0 == team && x.1.days_to(d) < 21) {
            continue;
        }
        let kind = std::mem::discriminant(&team);
        let norm = match usual.iter().find(|x| x.0 == kind) {
            Some(x) => x.1,
            None => {
                let n = usual_leaders(w, team);
                usual.push((kind, n));
                n
            }
        };
        players_only(w, team, caps, norm, d);
    }
}

/// Who leads a players-only meeting: the captains, or when a team has
/// none its natural leaders (leadership, then years).
fn meeting_leaders(w: &World, team: Team, caps: &[usize]) -> Vec<usize> {
    if !caps.is_empty() {
        return caps.to_vec();
    }
    let mut v = team.roster(w);
    v.sort_by(|&a, &b| {
        let s = |i: usize| {
            w.people[i].player.personality.traits.get(Trait::Leadership) + 0.3 * w.people[i].player.age as f64
        };
        s(b).same_cmp(&s(a))
    });
    v.truncate(2);
    v
}

/// The best leadership and the professionalism a meeting's leaders bring
/// at teams of this kind, on average. Captains are picked for both, so a
/// meeting goes well or badly against the usual captain, not the average
/// player: with ordinary captains it neither lifts the room nor sinks it.
fn usual_leaders(w: &World, team: Team) -> (f64, f64) {
    let teams: Vec<(Team, &[usize])> = match team {
        Team::College(_) => w
            .programs
            .iter()
            .enumerate()
            .filter(|(_, p)| p.plays(w.year))
            .map(|(k, p)| (Team::College(k), p.captains.as_slice()))
            .collect(),
        Team::Nfl(_) => w.clubs.iter().enumerate().map(|(k, c)| (Team::Nfl(k), c.captains.as_slice())).collect(),
        Team::High(_) => (0..w.high_schools.len()).map(|h| (Team::High(h), &[][..])).collect(),
        Team::Other(_) => (0..w.others.teams.len()).map(|f| (Team::Other(f), &[][..])).collect(),
    };
    let (mut lead, mut pro, mut n) = (0.0, 0.0, 0.0);
    for (t, caps) in teams {
        let caps = meeting_leaders(w, t, caps);
        if caps.is_empty() {
            continue;
        }
        let (l, p) = leaders_read(w, &caps);
        lead += l;
        pro += p;
        n += 1.0;
    }
    if n == 0.0 { (10.0, 10.0) } else { (lead / n, pro / n) }
}

/// The leaders' best leadership and their average professionalism.
fn leaders_read(w: &World, caps: &[usize]) -> (f64, f64) {
    let t = |i: usize, k: Trait| w.people[i].player.personality.traits.get(k);
    let lead = caps.iter().map(|&i| t(i, Trait::Leadership)).fold(0.0, f64::max);
    let pro = caps.iter().map(|&i| t(i, Trait::Professionalism)).sum::<f64>() / caps.len() as f64;
    (lead, pro)
}

fn players_only(w: &mut World, team: Team, caps: Vec<usize>, usual: (f64, f64), d: Date) {
    let roster = team.roster(w);
    let caps = meeting_leaders(w, team, &caps);
    if caps.is_empty() {
        return;
    }
    let t = |i: usize, k: Trait| w.people[i].player.personality.traits.get(k);
    let (lead, pro) = leaders_read(w, &caps);
    let ego = caps.iter().map(|&i| t(i, Trait::Ego)).fold(0.0, f64::max);
    let temper = caps.iter().map(|&i| t(i, Trait::Temper)).fold(0.0, f64::max);
    let key = match team {
        Team::College(p) => p as u64,
        Team::Nfl(t) => 1 << 32 | t as u64,
        Team::High(h) => 2 << 32 | h as u64,
        Team::Other(f) => 3 << 32 | f as u64,
    };
    // They call one if their leaders are the kind who would.
    if super::roll(w, 0xD13, key ^ (d.0 as u64) << 36) > (0.2 + 0.05 * (lead - 10.0)).clamp(0.05, 0.6) {
        return;
    }
    let noise = 0.03 * crate::game::talk::normal(w.options.seed as u64 ^ 0xD130, key ^ (d.0 as u64) << 36);
    let heated = ego >= 15.0 && temper >= 13.0;
    // How it goes comes from the captains (D13), against the usual ones.
    let delta = (0.06 * z(10.0 + lead - usual.0) + 0.03 * z(10.0 + pro - usual.1) - if heated { 0.06 } else { 0.0 }
        + noise)
        .clamp(-0.08, 0.1) as f32;
    w.folk.dialogue.players_only.retain(|x| x.0 != team);
    w.folk.dialogue.players_only.push((team, d));
    let yours = Team::seat(w) == Some(team);
    let ids: Vec<u32> = roster.iter().map(|&i| w.people[i].player.id).collect();
    if yours {
        for id in ids {
            super::talks::mood_event(w, id, super::talks::Reason::Room, delta);
        }
    } else {
        for &i in &roster {
            w.people[i].mood = (w.people[i].mood + delta).clamp(-1.0, 1.0);
        }
    }
    // Word gets out: to you through your staff, sometimes to the papers.
    let name = team.name(w);
    let cap = w.people[caps[0]].name.clone();
    let how = if delta > 0.03 {
        "Word is it cleared the air."
    } else if delta < -0.02 {
        "Word is it got heated."
    } else {
        "Nobody is saying much about it."
    };
    let leak = super::roll(w, 0xD131, key ^ (d.0 as u64) << 36) < if delta < 0.0 { 0.5 } else { 0.3 };
    if yours {
        // You weren't in the room: a staff member hears it from a player,
        // unless the papers have it first.
        let text = if leak {
            format!(
                "You read it before anyone told you: your captains, {cap} first among them, held a players-only meeting after the third loss. {how}"
            )
        } else {
            format!(
                "Your captains, {cap} first among them, held a players-only meeting after the third loss. A position coach heard about it from a player. {how}"
            )
        };
        super::note(w, "talk", "Players-only meeting".into(), text, None);
    }
    let loud = matches!(team, Team::Nfl(_))
        || matches!(team, Team::College(p) if w.programs[p].division == crate::world::Division::FBS)
        || yours;
    if leak && loud {
        let level = match team {
            Team::Nfl(_) | Team::Other(_) => Level::Nfl,
            Team::High(_) => Level::HighSchool,
            Team::College(_) => Level::College,
        };
        let mut e = Event::new(
            d,
            level,
            CalKind::News,
            Loudness::Small,
            format!("Sources: {name} held a players-only meeting after three straight losses. {how}"),
        );
        match team {
            Team::College(p) => e = e.program(p),
            Team::Nfl(t) => e = e.team(t),
            _ => {}
        }
        w.calendar.post(e);
    }
}

// ---------------------------------------------------------------------------
// D8: the combine interview as a timed talk.

/// The minutes each topic takes, and a follow-up.
/// Minutes each topic takes in an 18-minute combine room; a longer room
/// (a top-30 visit, an official visit's sit-down) goes deeper on each.
const COMBINE_COST: [u8; 5] = [6, 4, 4, 3, 3];

fn topic_minutes(s: &Scene, k: usize) -> u8 {
    ((COMBINE_COST[k] as f32 * s.f[0] / 18.0).round() as u8).clamp(1, 60)
}

fn press_cost(s: &Scene) -> u8 {
    ((2.0 * s.f[0] / 18.0).round() as u8).clamp(2, 10)
}

/// A flagged worry's question (live talks LT11): the shortest topics'
/// minutes in an 18-minute room, deeper in a longer one.
fn worry_cost(s: &Scene) -> u8 {
    ((crate::world::scouting::own::WORRY_MINUTES as f32 * s.f[0] / 18.0).round() as u8).clamp(1, 60)
}

/// The minutes a typed question takes beyond its topic's, by its length
/// (live talks LT11): one for every 150 characters. They come off the
/// clock and never add to the topic's minutes, so a long question only
/// costs. Proposed, not confirmed.
pub const TYPED_CHARS_A_MINUTE: u16 = 150;

fn typed_minutes(s: &Scene) -> u8 {
    s.heard.as_ref().map_or(0, |h| (h.len / TYPED_CHARS_A_MINUTE).min(10) as u8)
}

/// The worries your scouts flagged (bits 32-44 of `b`) and those you asked
/// (bits 48-60), by trait.
const FLAGGED: u32 = 32;
const ASKED: u32 = 48;

fn worry_bits(s: &Scene, at: u32) -> Vec<usize> {
    (0..crate::world::scouting::file::TRAITS).filter(|k| (s.b >> (at + *k as u32)) & 1 == 1).collect()
}

/// Opens a timed interview with a player (an NFL seat's combine
/// interview, or any interview room open with him today).
pub fn start_combine_talk(w: &mut World, id: u32, room: &str) -> Result<u32, String> {
    let rooms = crate::world::scouting::own::rooms(w, id);
    let (room, minutes) = rooms.into_iter().find(|r| r.0 == room).ok_or("That room isn't open with him today.")?;
    let i = super::person(w, id).ok_or("No such player.")?;
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::CombineTalk, w.today, format!("{room}: {name}"));
    s.stops = false;
    s.place = if room.starts_with("Combine") { "A hotel suite in Indianapolis".into() } else { "Your office".into() };
    s.a = id as u64;
    s.c = minutes as i64;
    s.f[0] = minutes as f32;
    s.who = vec![Who::Player(id)];
    s.outcome.clear();
    // The room's name rides in the scene's title; the minutes in `c`.
    Ok(scene::add(w, s))
}

pub(crate) fn spent_of(s: &Scene) -> [u8; 5] {
    let mut v = [0u8; 5];
    for (k, x) in v.iter_mut().enumerate() {
        *x = ((s.b >> (6 * k)) & 0x3F) as u8;
    }
    v
}

fn set_spent(s: &mut Scene, v: [u8; 5]) {
    let keep = s.b & !((1u64 << 30) - 1);
    s.b = keep | v.iter().enumerate().fold(0u64, |a, (k, &x)| a | (x.min(63) as u64) << (6 * k));
}

/// The minutes spent on each interview topic so far (`own::TOPICS` order).
pub(crate) fn spent_on(s: &Scene) -> [u8; 5] {
    spent_of(s)
}

/// Adds minutes to an interview topic (live talks N5e: a typed question
/// on it).
pub(crate) fn spend_topic(s: &mut Scene, t: crate::world::scouting::own::Topic, minutes: u8) {
    let mut v = spent_of(s);
    let k = t as usize;
    v[k] = v[k].saturating_add(minutes).min(63);
    set_spent(s, v);
    s.f[2] = k as f32;
}

/// A follow-up on a topic asks the worries your scouts flagged on it
/// straight out (live talks N5e, lane 6's rule).
pub(crate) fn ask_flagged(s: &mut Scene, t: crate::world::scouting::own::Topic) {
    for k in worry_bits(s, FLAGGED) {
        if crate::world::scouting::own::worry_topic(k) == t {
            s.b |= 1u64 << (ASKED + k as u32);
        }
    }
}

pub(crate) fn combine_picks(s: &mut Scene) {
    let left = s.c.max(0) as u8;
    let spent = spent_of(s);
    for (k, t) in crate::world::scouting::own::TOPICS.iter().enumerate() {
        let cost = topic_minutes(s, k);
        if cost <= left && spent[k] == 0 {
            s.pick(961 + k as u32, format!("{} ({cost} min)", t.words()), t.words(), "calm", "");
        }
    }
    // The worries your scouts flagged, each its own question (LT11).
    let asked = worry_bits(s, ASKED);
    let cost = worry_cost(s);
    for k in worry_bits(s, FLAGGED) {
        if cost <= left && !asked.contains(&k) {
            s.pick(
                970 + k as u32,
                format!("{} ({cost} min)", crate::world::scouting::own::worry_words(k)),
                "Flagged worry",
                "firm",
                "Your scouts flagged it. A question aimed at it reads it closer than the topic around it.",
            );
        }
    }
    let press = press_cost(s);
    if s.f[1] > 0.0 && left >= press {
        s.pick(
            967,
            format!("\"Stay on that. Why?\" ({press} min)"),
            "Press him",
            "firm",
            "A follow-up shows how he handles being pushed.",
        );
    }
    s.pick(969, "\"That's our time. Thanks for coming in.\"", "Wrap it up", "calm", "");
}

fn combine_open(w: &mut World, s: &mut Scene) {
    let Some(i) = super::person(w, s.a as u32) else { return s.end() };
    let kid = super::player_link(w, i);
    for k in crate::world::scouting::own::flagged_worries(w, s.a as u32) {
        s.b |= 1u64 << (FLAGGED + k as u32);
    }
    s.narrate(format!("{kid} sits down. The clock on the wall says {} minutes.", s.c));
    combine_picks(s);
}

fn combine_answer(w: &mut World, s: &mut Scene, code: u32) {
    let id = s.a as u32;
    let Some(i) = super::person(w, id) else { return s.end() };
    let name = w.people[i].name.clone();
    if code == 969 || s.c <= 0 {
        return combine_close(w, s);
    }
    let long = typed_minutes(s);
    if (970..970 + crate::world::scouting::file::TRAITS as u32).contains(&code) {
        // A flagged worry, asked straight out (LT11): his answer is his
        // topic's, and the file reads that trait closer.
        let k = (code - 970) as usize;
        let t = crate::world::scouting::own::worry_topic(k);
        let cost = worry_cost(s);
        s.b |= 1u64 << (ASKED + k as u32);
        s.c -= cost as i64;
        s.you(&scene::your_name(w), crate::world::scouting::own::worry_question(k));
        let answer = crate::world::scouting::own::answer_line(w, i, t);
        s.them(&name, answer, None);
        s.f[1] = 1.0;
        s.f[2] = crate::world::scouting::own::TOPICS.iter().position(|x| *x == t).unwrap_or(4) as f32;
    } else if code == 967 {
        // The follow-up: pushed, a composed man answers, a hot one bristles.
        // Composed beside the men at his position as good as he is.
        let p = &w.people[i];
        let nerve = crate::attributes::Attr::Composure;
        let comp = crate::world::scouting::usual::stands(w, p, nerve, p.player.attributes.get(nerve));
        let temper = p.player.personality.traits.get(Trait::Temper);
        let sp = Speaker::player(w, i);
        let mood = if comp >= 0.0 && temper < 13.0 {
            "steady"
        } else if temper >= 14.0 {
            "bristles"
        } else {
            "shaken"
        };
        let t = line(w, s, 30 + s.step as u64, &format!("combine.press.{mood}"), &sp, &Facts::new());
        let tell = match mood {
            "steady" => "He held your eyes and didn't hurry.",
            "bristles" => "His jaw set. He leaned back.",
            _ => "He looked at the table and started over.",
        };
        s.you(&scene::your_name(w), "Stay on that. Why?");
        s.them(&name, t, Some(tell.into()));
        let press = press_cost(s);
        s.c -= press as i64;
        s.f[1] = 0.0;
        let mut v = spent_of(s);
        let k = s.f[2] as usize;
        v[k.min(4)] = v[k.min(4)].saturating_add(press).min(63);
        set_spent(s, v);
        // Pushed past the stock answer: his script peels (live talks N5e).
        crate::world::folk::persona::draft::coached::press(w, id, crate::world::scouting::own::TOPICS[k.min(4)]);
    } else {
        let k = ((code - 961) as usize).min(4);
        let t = crate::world::scouting::own::TOPICS[k];
        let cost = topic_minutes(s, k);
        let mut v = spent_of(s);
        v[k] = cost;
        set_spent(s, v);
        s.c -= cost as i64;
        s.you(&scene::your_name(w), t.words());
        let answer = crate::world::scouting::own::answer_line(w, i, t);
        s.them(&name, answer, None);
        // A coached answer your read hears (live talks N5e).
        if let Some(tell) = crate::world::folk::persona::draft::coached::rehearsed(w, i, t) {
            s.narrate(tell);
        }
        // A follow-up fits every question but the whiteboard (live talks
        // N5e: the stock questions too, to get past a coached answer).
        s.f[1] = if k != 0 { 1.0 } else { 0.0 };
        s.f[2] = k as f32;
    }
    if long > 0 {
        // A long question eats his answer time (LT11).
        s.c -= long as i64;
        s.narrate(format!(
            "Your question took {} to ask.",
            if long == 1 { "a minute".to_string() } else { format!("{long} minutes") }
        ));
    }
    if s.c <= 0 {
        s.narrate("A knock on the door: time.");
        return combine_close(w, s);
    }
    s.narrate(format!("{} minutes left.", s.c));
    combine_picks(s);
}

pub(crate) fn combine_close(w: &mut World, s: &mut Scene) {
    let id = s.a as u32;
    let spent: Vec<(crate::world::scouting::own::Topic, u8)> =
        crate::world::scouting::own::TOPICS.iter().zip(spent_of(s)).filter(|x| x.1 > 0).map(|(t, m)| (*t, m)).collect();
    let room = s.title.split(':').next().unwrap_or("Combine interview").to_string();
    let worry = worry_cost(s);
    let worries: Vec<(u8, u8)> = worry_bits(s, ASKED).into_iter().map(|k| (k as u8, worry)).collect();
    if spent.is_empty() && worries.is_empty() {
        s.outcome.push("You let him go without a question.".into());
    } else {
        match crate::world::scouting::own::interview_with(w, id, &room, spent, worries) {
            Ok(t) => s.outcome.push(format!("{t} His answers are in his file.")),
            Err(e) => s.outcome.push(e),
        }
    }
    s.end();
}

// ---------------------------------------------------------------------------
// D10: agents in their own voice.

/// An agent's temper, 1-20: a steady draw per agent (the market keeps his
/// honesty, not his temper).
pub fn agent_temper(w: &World, a: usize) -> f64 {
    (10.0 + 3.5 * crate::world::season::key_normal(w.options.seed as u64 ^ 0xA6E7_7E30, a as u64)).clamp(1.0, 20.0)
}

fn agent_speaker(w: &World, a: usize) -> Speaker {
    let ag = &w.market.agents[a];
    let mut tags: Vec<&'static str> = vec!["agent"];
    if ag.honesty >= 0.75 {
        tags.push("straight");
    } else if ag.honesty < 0.45 {
        tags.push("slick");
    }
    let t = agent_temper(w, a);
    if t >= 14.0 {
        tags.push("hot");
    } else if t <= 7.0 {
        tags.push("calm");
    }
    match ag.size {
        3 => tags.push("big"),
        1 => tags.push("small"),
        _ => {}
    }
    Speaker { key: 0xA6E0_0000 ^ a as u64, tags }
}

/// What a player's agent says in a contract talk (D10): the market decides
/// the part (in range, apart, a bluff) and the numbers; the words are his,
/// from his honesty and temper. A bluff from an honest man comes out
/// forced; a slick one's comes out smooth, and vague all the same. With no
/// agent, or no line, the plain words stand. He remembers what he has said
/// to you, as everyone in the talks does (minor bug 314).
pub fn agent_says(w: &mut World, i: usize, part: &str, facts: &Facts, plain: String) -> String {
    match agent_part(w, i, part, facts) {
        Some(t) => format!("\"{t}\""),
        None => plain,
    }
}

/// One part of his agent's bank in his voice, or None when the player has
/// no agent or the bank has no version he can say with these facts.
fn agent_part(w: &mut World, i: usize, part: &str, facts: &Facts) -> Option<String> {
    let a = w.people[i].pro.as_ref().and_then(|c| c.agent).filter(|&a| a < w.market.agents.len())?;
    let who = agent_speaker(w, a);
    let salt = part.bytes().fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64));
    let seed = w.today.0 as u64 ^ (w.people[i].player.id as u64) << 24 ^ salt << 40;
    let mut pen = Pen::take(w, seed);
    let said = pen.part(&format!("agent.{part}"), &who, facts).map(|x| super::voice::tidy(&x));
    pen.put(w);
    said.filter(|t| !t.is_empty())
}

/// What his agent says his client wants besides money (item 25): the
/// strongest of his role, winning, city, security, staying near home and
/// (with his own club) loyalty, when it pulls him past the bar, in the
/// agent's voice, next to a fact about your club where the want has one
/// (the man ahead of him on your chart, your last record). None when only
/// the money pulls him, or when the bank has no line yet: the talk then
/// goes on as it did. Returns the want's key with the words, in quotes.
pub fn agent_wants(w: &mut World, i: usize, club: usize, own_club: bool) -> Option<(&'static str, String)> {
    use rooms::Want;
    let want = rooms::top_want(w, i, own_club)?;
    let mut f = Facts::new().with("name", w.people[i].name.clone()).with("club", w.nfl_team_name(club));
    rooms::club_facts(w, i, club, want, &mut f);
    let parts: Vec<String> = match want {
        Want::Role if f.get("ahead").is_some() => vec!["wants.role.ahead".into(), "wants.role".into()],
        Want::Winning => match f.get("form") {
            Some(form) => vec![format!("wants.winning.{form}")],
            None => Vec::new(),
        },
        _ => vec![format!("wants.{}", want.key())],
    };
    parts.iter().find_map(|p| agent_part(w, i, p, &f)).map(|t| (want.key(), format!("\"{t}\"")))
}

// ---------------------------------------------------------------------------
// The scenes' dispatch (scene.rs).

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    match s.kind {
        k if k.is_pitch() => super::pitch::open(w, s),
        Kind::CollegeCall => call_open(w, s),
        Kind::JobInterview => interview_open(w, s),
        Kind::StaffMeeting => meeting_open(w, s),
        Kind::CombineTalk => combine_open(w, s),
        _ => s.end(),
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    match s.kind {
        k if k.is_pitch() => super::pitch::answer(w, s, code, picked),
        Kind::CollegeCall => call_answer(w, s, code, picked),
        Kind::JobInterview => interview_answer(w, s, code),
        Kind::StaffMeeting => meeting_answer(w, s, code, picked),
        Kind::CombineTalk => combine_answer(w, s, code),
        _ => s.end(),
    }
}

pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    match s.kind {
        k if k.is_pitch() => super::pitch::hand(w, s),
        Kind::CollegeCall => {
            s.handed = Some("your voicemail".into());
            s.outcome.push("You never called back. They'll go on the film.".into());
        }
        Kind::JobInterview => interview_hand(w, s),
        Kind::StaffMeeting => meeting_hand(w, s),
        Kind::CombineTalk => combine_close(w, s),
        _ => {}
    }
}
