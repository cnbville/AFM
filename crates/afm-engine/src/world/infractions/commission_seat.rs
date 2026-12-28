//! Your part when the College Sports Commission comes (infractions lanes
//! IF5 and IF6, `docs/design/infractions.md`, IN9): a deal NIL Go never
//! cleared, or pay past the cap, at your college. The same scene kind as
//! the NCAA's meetings (`Kind::Compliance`, `yours`), with your director of
//! compliance across: the Commission's letters go through the school's
//! compliance office.
//!
//! - **It asks** (`ASK`): your word to the staff before the answers go back,
//!   then the man who was paid. He gives the money back (the Commission's
//!   own way for a player to keep his eligibility; he can say no), he sits
//!   until it's settled (the games count), or he plays on.
//! - **It sits down with you** (`yours::INTERVIEW`, `sits_down`): only when a
//!   coach or the school was in it, or you knew. An ordinary deal is
//!   answered on paper.
//! - **It finds** (`FINDING`): you accept, or take it to the neutral arbiter
//!   the House settlement set up, where thin proof can fall. Whoever still
//!   has the money can still give it back.
//!
//! And before any of it (`REFUSED`): the deals of yours NIL Go refused on
//! July 1, when the money is worth a meeting. Let them go, put the school
//! behind them at the neutral arbiter, or have the school's marketing
//! partner pay the rest, which evades the cap (`refused`).
//!
//! What you did for it counts in the ruling (`eased`): your own report, a
//! staff that cooperated and money given back. A lie, a refusal or a story
//! got straight isn't the Commission's to rule on: it goes to the NCAA.
//!
//! Every size is proposed, not confirmed.

use super::case::{self, Path, Stage};
use super::yours::{self, Word};
use super::{Act, Channel, Forum, Org, Party, refused};
use crate::calendar::Date;
use crate::calendar::infractions::{self as book, Body, RuleId as R};
use crate::same::Same;
use crate::world::folk::claims::words::list;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::folk::persona::office::rules;
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::folk::talks::{self, Reason};
use crate::world::folk::{self, Team};
use crate::world::season::key_uniform;
use crate::world::{Stage as Life, World};

/// The moments (`Scene.b`), after the league's (`club_seat`).
/// The Commission asks about a deal: your word, and the man (`Scene.a`: the case).
pub const ASK: u64 = 31;
/// Its finding: accept it or go to the arbiter (`Scene.a`: the case).
pub const FINDING: u64 = 32;
/// The deals of yours NIL Go refused (`refused::Store::yours`; `Scene.a`:
/// the day they came up).
pub const REFUSED: u64 = 33;

/// Whether a moment is one of the Commission's.
pub(super) fn mine(b: u64) -> bool {
    matches!(b, ASK | FINDING | REFUSED)
}

/// The picks that can't be undone (`yours::FINAL`).
pub(super) const FINAL: [u32; 6] = [912, 921, 931, 932, 942, 943];

// --- Sizes (proposed, not confirmed) ------------------------------------------------

/// Days you have to answer a finding, and from accepting it to the ruling.
pub(super) const ANSWER_DAYS: i32 = 14;
const ACCEPTED_DAYS: i32 = 5;
/// Days before the arbiter (the House settlement's arbitrations are meant
/// to be decided within 45 days).
const ARBITER_DAYS: i32 = refused::ARBITER_DAYS;
/// Whether a man gives the money back when you ask, on the log-odds scale:
/// most do, since keeping it costs him games; less the greedier he is and
/// the less he trusts you.
const GIVES: f64 = 1.2;
const GIVES_GREED: f64 = 1.5;
const GIVES_PRO: f64 = 0.7;
const GIVES_TRUST: f64 = 2.0;
/// His mood once the money is gone, more for a greedy man, and when you sit
/// him before anyone has ruled.
const GAVE_MOOD: f32 = 0.1;
const SAT_MOOD: f32 = 0.08;

fn seed(w: &World, salt: u64) -> u64 {
    w.options.seed as u64 ^ 0x1FC_0000_0000 ^ salt
}

// --- Whose, and who -----------------------------------------------------------------------

/// Whether a case is before the Commission.
pub(crate) fn its(w: &World, c: u32) -> bool {
    w.infractions.cases.get(c as usize).is_some_and(|x| x.forum == Forum::Rules(Body::Commission))
}

fn program(w: &World, c: u32) -> Option<usize> {
    match w.infractions.cases.get(c as usize)?.at {
        Org::Program(j) => Some(j),
        _ => None,
    }
}

/// The players a Commission case is about who are still at the program: the
/// other side of a deal it charges.
pub(super) fn men(w: &World, c: u32) -> Vec<(u32, String)> {
    let Some(j) = program(w, c) else { return Vec::new() };
    let mut v: Vec<(u32, String)> = Vec::new();
    for &k in &w.infractions.cases[c as usize].acts {
        let a = &w.infractions.acts[k as usize];
        if book::rule(a.rule).body != Body::Commission {
            continue;
        }
        if let Some(Party::Player(id)) = a.other
            && !v.iter().any(|x| x.0 == id)
            && let Some(i) = folk::person(w, id)
            && w.people[i].stage == Life::College
            && w.people[i].college == Some(j)
        {
            v.push((id, w.people[i].name.clone()));
        }
    }
    v
}

/// Those who still have the money.
fn holding(w: &World, c: u32) -> Vec<(u32, String)> {
    let mut v = men(w, c);
    if let Some(y) = yours::yours(w, c) {
        v.retain(|x| !y.repaid.contains(&x.0));
    }
    v
}

fn names(v: &[(u32, String)]) -> String {
    list(&v.iter().map(|x| x.1.clone()).collect::<Vec<_>>())
}

/// Whether the Commission's investigator sits down with you: a coach or the
/// school was in it, it's about the cap, or you did it or knew. Anything
/// else is answered on paper through the compliance office.
pub(super) fn sits_down(w: &World, c: u32) -> bool {
    w.infractions.cases[c as usize].acts.iter().any(|&k| {
        let a = &w.infractions.acts[k as usize];
        a.rule == R::CapEvasion || matches!(a.by, Party::Coach(_) | Party::Aide(..)) || yours::you_knew(a)
    })
}

/// Whether an act in a Commission case is the NCAA's to rule on: how
/// someone met its questions, not the deal.
pub(super) fn conduct(a: &Act) -> bool {
    matches!(a.rule, R::UnethicalConduct | R::FailureToCooperate)
}

/// What a school did right before a ruling, 0-3: it reported the deal
/// itself, its staff was told to cooperate and nobody lied or refused, and
/// every man paid gave it back. The Commission has said a school that does
/// these can expect less.
pub(super) fn eased(w: &World, c: u32) -> Vec<case::Factor> {
    let x = &w.infractions.cases[c as usize];
    let mut v = Vec::new();
    if x.channel == Channel::Office {
        v.push(case::Factor::SelfReport);
    }
    let Some(y) = yours::yours(w, c) else { return v };
    if y.word == Some(Word::Cooperate) && !x.acts.iter().any(|&k| conduct(&w.infractions.acts[k as usize])) {
        v.push(case::Factor::Cooperation);
    }
    if !y.repaid.is_empty() && holding(w, c).is_empty() {
        v.push(case::Factor::Corrective);
    }
    v
}

/// The games a man still owes of `games`: none once he gave the money back,
/// less the ones he sat on your word before the ruling.
pub(super) fn owes(w: &World, c: u32, id: u32, games: u8) -> u8 {
    let Some(y) = yours::yours(w, c) else { return games };
    if y.repaid.contains(&id) {
        return 0;
    }
    let (Some(d), Some(j)) = (y.sat, program(w, c)) else { return games };
    let sat = folk::facts::team_games(w, Team::College(j)).iter().filter(|g| (d..w.today).contains(&g.0)).count();
    games.saturating_sub(sat.min(u8::MAX as usize) as u8)
}

// --- The meetings -----------------------------------------------------------------------------

fn scene_for(w: &World, c: u32, b: u64, day: Date, title: &str) -> Option<Scene> {
    let team = Team::College(program(w, c)?);
    let mut s = Scene::new(Kind::Compliance, day, title);
    s.b = b;
    s.a = c as u64;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office".into();
    s.who.push(yours::director_who(w, team));
    for (id, _) in men(w, c) {
        s.who.push(Who::Player(id));
    }
    Some(s)
}

/// The Commission asks about a deal at your program, or was asking when you
/// took it over.
pub(super) fn opened(w: &mut World, c: u32, day: Date, title: &str) {
    if let Some(s) = scene_for(w, c, ASK, day, title) {
        scene::add(w, s);
    }
}

/// Its finding is in.
pub(super) fn found(w: &mut World, c: u32, day: Date) {
    // Whoever you sat stays out until it's settled.
    hold(w, c);
    if let Some(s) = scene_for(w, c, FINDING, day, "The College Sports Commission's finding") {
        scene::add(w, s);
    }
}

/// NIL Go refused deals of yours: what do you want to do about them.
pub(super) fn refused(w: &mut World) {
    let Some(j) = refused::waiting(w).first().map(|x| x.program) else { return };
    let team = Team::College(j);
    let mut s = Scene::new(Kind::Compliance, w.today, "The deals NIL Go refused");
    s.b = REFUSED;
    s.a = w.today.0 as u64;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office".into();
    s.who.push(yours::director_who(w, team));
    for x in refused::waiting(w).iter().take(5) {
        s.who.push(Who::Player(x.player));
    }
    scene::add(w, s);
}

/// The case a meeting is about, while its step still waits for you.
fn live(w: &World, s: &Scene, stage: Stage) -> Option<u32> {
    let c = s.a as u32;
    let at = w.infractions.cases.get(c as usize)?.steps.as_ref()?.stage;
    (at == stage && its(w, c) && yours::plays(w, c)).then_some(c)
}

fn director(w: &World, s: &Scene) -> (Option<Them>, String) {
    let d = s.team.and_then(|t| rules::director(w, t));
    let name = d.and_then(|d| rules::name(w, d));
    (d, name.unwrap_or_else(|| "Your director of compliance".into()))
}

fn lines(w: &World, s: &mut Scene, c: u32) {
    let v: Vec<String> = w.infractions.cases[c as usize]
        .acts
        .iter()
        .take(5)
        .map(|&k| {
            let a = &w.infractions.acts[k as usize];
            let money = if a.dollars >= 1.0 {
                format!(" ({})", crate::world::front_office::dollars(a.dollars))
            } else {
                String::new()
            };
            format!("{}{money}.", yours::act_words(w, a))
        })
        .collect();
    for l in v {
        s.narrate(l);
    }
}

fn open_ask(w: &mut World, s: &mut Scene) {
    let Some(c) = live(w, s, Stage::Investigation) else {
        s.narrate("The Commission has moved on.");
        return s.end();
    };
    let (_, name) = director(w, s);
    let how = crate::text::lower_first(w.infractions.cases[c as usize].how.trim_end_matches('.'));
    s.them(
        &name,
        format!(
            "Coach, the College Sports Commission wrote to us. It's looking into {}, after {how}. {}Its questions come through my office, and it wants the paperwork and an answer from everyone who touched it.",
            yours::case_words(w, c),
            yours::before_you(w, c)
        ),
        None,
    );
    lines(w, s, c);
    s.them(&name, "What do I tell the staff?", None);
    s.pick(
        911,
        "\"Give them everything. Everyone tells the truth.\"",
        "Cooperate",
        "calm",
        "Your men are likelier to tell what they know, which helps prove it. The Commission goes easier on a school that cooperates.",
    );
    s.pick(
        912,
        "\"Let's get our story straight before anyone answers.\"",
        "Story straight",
        "sly",
        "Fewer of your men tell the truth. If one of them tells, asking them to shade it goes to the NCAA as unethical conduct, a Level I.",
    );
    s.pick(913, "\"Leave it to the lawyers.\"", "Say nothing", "calm", "Each man answers as he would.");
}

/// What happens with the man while it runs: asked at the letter, and again
/// at the finding for whoever still has the money.
fn ask_man(w: &World, s: &mut Scene, c: u32, asked: bool) {
    let (_, name) = director(w, s);
    let v = holding(w, c);
    let who = names(&v);
    let one = v.len() == 1;
    let finding = s.b == FINDING;
    if !asked {
        s.them(
            &name,
            if finding {
                format!("{who} can still give the money back. The Commission clears a player who does.")
            } else {
                format!(
                    "Then there's {who}. A player who cancels the deal and gives the money back keeps his eligibility. One who doesn't can lose games over it."
                )
            },
            None,
        );
        s.pick(
            921,
            format!("\"I'll tell {who} to give it back.\""),
            "Give it back",
            "firm",
            "He can say no. If he does it, he stays eligible and the ruling is lighter, but the money is gone and he feels it.",
        );
    }
    if !finding {
        s.pick(
            922,
            format!("\"{who} {} until it's settled.\"", if one { "sits" } else { "sit" }),
            "Sit him",
            "firm",
            if w.infractions.cases[c as usize].acts.iter().any(|&k| w.infractions.acts[k as usize].rule == R::CapEvasion) {
                "The games he misses now count toward whatever the Commission rules. A look at the cap can take a year or more."
            } else {
                "The games he misses now count toward whatever the Commission rules. It can take two to six months."
            },
        );
    }
    s.pick(
        923,
        if finding {
            format!("\"{who} {} what they give him.\"", if one { "serves" } else { "serve" })
        } else {
            format!("\"{who} {} until they rule.\"", if one { "plays" } else { "play" })
        },
        if finding { "Take the games" } else { "Play him" },
        "calm",
        if finding {
            "He keeps the money and sits out his games."
        } else {
            "He's on the field for now. If the Commission proves it, he sits out games then."
        },
    );
}

/// Holds whoever still has the money out until the case's next step, once
/// you've said he sits.
fn hold(w: &mut World, c: u32) {
    let Some(j) = program(w, c) else { return };
    let sat = yours::yours(w, c).is_some_and(|y| y.sat.is_some());
    let Some(due) = w.infractions.cases[c as usize].steps.as_ref().map(|x| x.next).filter(|_| sat) else { return };
    for (id, _) in holding(w, c) {
        let why = "held out by the school while the College Sports Commission looks into his deal".to_string();
        folk::rules::sit(w, id, due, why, Some(Team::College(j)));
    }
}

/// Whether a man gives the money back when his head coach asks: his greed
/// and professionalism, and his trust in you (keyed to the case and him).
fn gives(w: &World, c: u32, id: u32) -> bool {
    let him = Them::Player(id);
    let m = makeup::makeup(w, him);
    let z = GIVES - GIVES_GREED * Makeup::z(m.greed)
        + GIVES_PRO * Makeup::z(m.professionalism)
        + GIVES_TRUST * (makeup::trust(w, him) - 0.5);
    key_uniform(seed(w, 0x1), (c as u64) << 32 ^ id as u64) < 1.0 / (1.0 + (-z).same_exp())
}

/// You ask the men who still have the money to give it back. Those who won't.
fn give_back(w: &mut World, s: &mut Scene, c: u32) -> Vec<(u32, String)> {
    let (mut did, mut not) = (Vec::new(), Vec::new());
    for x in holding(w, c) {
        if gives(w, c, x.0) {
            let greed = Makeup::z(makeup::makeup(w, Them::Player(x.0)).greed) as f32;
            talks::mood_event(w, x.0, Reason::Discipline, -GAVE_MOOD * (1.0 + greed).max(0.2));
            if let Some(i) = folk::person(w, x.0) {
                let age = w.people[i].player.age;
                w.people[i].note(format!("At {age} he gave back the money from a deal NIL Go never cleared."));
            }
            yours::yours_mut(w, c).repaid.push(x.0);
            did.push(x);
        } else {
            not.push(x);
        }
    }
    if !did.is_empty() {
        s.outcome.push(format!(
            "{} {} the deal and {} the money back.",
            names(&did),
            if did.len() == 1 { "cancels" } else { "cancel" },
            if did.len() == 1 { "gives" } else { "give" }
        ));
    }
    if !not.is_empty() {
        s.outcome.push(format!("{} won't give it back.", names(&not)));
    }
    not
}

/// Your pick on the man. True once it is settled; a man who won't give it
/// back leaves you the other picks.
fn answer_man(w: &mut World, s: &mut Scene, c: u32, code: u32) -> bool {
    let v = holding(w, c);
    match code {
        921 => {
            let not = give_back(w, s, c);
            if not.is_empty() {
                return true;
            }
            let (_, name) = director(w, s);
            s.them(&name, format!("I asked. {} won't give it back. So what do we do?", names(&not)), None);
            ask_man(w, s, c, true);
            return false;
        }
        922 => {
            let today = w.today;
            yours::yours_mut(w, c).sat = Some(today);
            hold(w, c);
            for (id, _) in &v {
                talks::mood_event(w, *id, Reason::Discipline, -SAT_MOOD);
            }
            s.outcome.push(format!("{} {} until it's settled.", names(&v), if v.len() == 1 { "sits" } else { "sit" }));
        }
        _ if s.b == ASK => s.outcome.push(format!(
            "{} {} until the Commission rules.",
            names(&v),
            if v.len() == 1 { "plays" } else { "play" }
        )),
        _ => {}
    }
    true
}

fn answer_ask(w: &mut World, s: &mut Scene, code: u32) {
    let Some(c) = live(w, s, Stage::Investigation) else { return s.end() };
    match code {
        911 => {
            yours::yours_mut(w, c).word = Some(Word::Cooperate);
            s.outcome.push("Your staff hears it from you: the Commission gets everything, and the truth.".into());
        }
        912 => {
            yours::yours_mut(w, c).word = Some(Word::Straight);
            let k = yours::straight_act(w, c);
            yours::yours_mut(w, c).straight = k;
            s.outcome.push("You sit the staff down and go over what everyone remembers.".into());
        }
        913 => s.outcome.push("The school's lawyers answer the Commission.".into()),
        _ => {
            if answer_man(w, s, c, code) {
                s.end();
            }
            return;
        }
    }
    if holding(w, c).is_empty() {
        return s.end();
    }
    ask_man(w, s, c, false);
}

fn open_finding(w: &mut World, s: &mut Scene) {
    let Some(c) = live(w, s, Stage::Allegations) else {
        s.narrate("It has been answered.");
        return s.end();
    };
    let (_, name) = director(w, s);
    s.them(
        &name,
        format!(
            "Coach, the Commission's finding is in. It says it can prove this. {}We have two weeks to answer.",
            yours::before_you(w, c)
        ),
        None,
    );
    lines(w, s, c);
    s.narrate(costs(w, c));
    s.them(&name, "We can accept it, or take it to the neutral arbiter. What do you want to do?", None);
    s.pick(931, "\"We accept it.\"", "Accept it", "calm", "The ruling comes within days, on what it found.");
    s.pick(
        932,
        "\"We take it to the arbiter.\"",
        "Go to the arbiter",
        "firm",
        "About six weeks. What rests on thin proof can fall; the arbiter's word is final (the first ruling, on Nebraska's deals in May 2026, went the Commission's way).",
    );
}

/// What the finding costs if it stands, as your director reads the rules
/// today.
fn costs(w: &World, c: u32) -> String {
    let what = match case::commission_would(w, c) {
        case::Commission::Warns => "a warning letter to the school",
        case::Commission::Refers => "a referral to NCAA enforcement, which opens its own case",
        case::Commission::Fines => "a fine on the school",
        case::Commission::Bans => "a fine and a season without a postseason",
    };
    let v = holding(w, c);
    let man = if v.is_empty() { String::new() } else { format!(", and games out for {}", names(&v)) };
    format!("What it costs if it stands: {what}{man}.")
}

fn answer_finding(w: &mut World, s: &mut Scene, code: u32) {
    let Some(c) = live(w, s, Stage::Allegations) else { return s.end() };
    match code {
        931 => accept(w, s, c),
        932 => {
            yours::yours_mut(w, c).path = Some(Path::Arbiter);
            let day = w.today.add(ARBITER_DAYS);
            let x = case::steps_mut(w, c);
            x.stage = Stage::Resolution;
            x.path = Some(Path::Arbiter);
            x.next = day;
            hold(w, c);
            s.outcome.push(format!(
                "The school takes it to the arbiter, who decides by {}.",
                crate::calendar::text::date_words(day)
            ));
            // The arbiter weighs the deal, not the money: whoever has it
            // waits for the answer.
            return s.end();
        }
        _ => {
            if answer_man(w, s, c, code) {
                s.end();
            }
            return;
        }
    }
    let sat = yours::yours(w, c).is_some_and(|y| y.sat.is_some());
    if sat || holding(w, c).is_empty() {
        return s.end();
    }
    ask_man(w, s, c, false);
}

fn accept(w: &mut World, s: &mut Scene, c: u32) {
    yours::yours_mut(w, c).path = Some(Path::Accepted);
    let soon = w.today.add(ACCEPTED_DAYS);
    let x = case::steps_mut(w, c);
    x.path = Some(Path::Accepted);
    x.next = x.next.min(soon);
    s.outcome.push("The school accepts the finding.".into());
}

// --- The deals NIL Go refused ------------------------------------------------------------------

fn open_refused(w: &mut World, s: &mut Scene) {
    let v = refused::waiting(w);
    if v.is_empty() {
        s.narrate("There is nothing left to settle.");
        return s.end();
    }
    let (_, name) = director(w, s);
    let money = crate::world::front_office::dollars;
    let sum: f64 = v.iter().map(|x| x.unpaid).sum();
    s.them(
        &name,
        format!(
            "Coach, NIL Go cleared part of what the collective wrote for {} and refused the rest, {} in all. As it stands {} only what cleared.",
            refused::names(w, &v),
            money(sum),
            if v.len() == 1 { "he gets" } else { "they get" }
        ),
        None,
    );
    let lines: Vec<String> = v
        .iter()
        .take(5)
        .map(|x| {
            let who = folk::person(w, x.player).map_or(String::new(), |i| w.people[i].name.clone());
            format!("{who}: {} written, {} cleared.", money(x.asked), money(x.cleared))
        })
        .collect();
    for l in lines {
        s.narrate(l);
    }
    s.them(&name, "Do we leave it, or do something about it?", None);
    s.pick(941, "\"We leave it. They get what cleared.\"", "Leave it", "calm", "Nothing more happens from your side.");
    s.pick(
        942,
        "\"We take it to the arbiter.\"",
        "Go to the arbiter",
        "firm",
        "About six weeks, and the arbiter's word is final. The further a deal is past what players like him are paid, the worse the odds. The Commission reads the program's other deals while it answers.",
    );
    s.pick(
        943,
        "\"It's settled. Our marketing partner is signing them.\"",
        "Pay it another way",
        "sly",
        &format!(
            "The rest is paid as a deal with the school's marketing partner, and your director isn't told what it is. {}",
            yours::warning(w, R::CapEvasion, "someone at the collective, each man you do it for and his family")
        ),
    );
}

fn answer_refused(w: &mut World, s: &mut Scene, code: u32) {
    let v = refused::waiting(w);
    let who = refused::names(w, &v);
    match code {
        942 => {
            w.infractions.refused.yours.clear();
            refused::appeal(w, &v, true);
            s.outcome.push(format!(
                "The school takes the deals of {who} to the arbiter, who decides by {}.",
                crate::calendar::text::date_words(w.today.add(ARBITER_DAYS))
            ));
        }
        943 => {
            w.infractions.refused.yours.clear();
            for x in &v {
                refused::hide(w, x, Party::You);
            }
            s.outcome.push(format!("The school's marketing partner pays {who} what NIL Go refused."));
        }
        _ => {
            refused::let_go(w);
            s.outcome.push("The deals stay as NIL Go cleared them.".into());
        }
    }
    s.end();
}

// --- The scenes ---------------------------------------------------------------------------------------

pub(super) fn open(w: &mut World, s: &mut Scene) {
    match s.b {
        ASK => open_ask(w, s),
        REFUSED => open_refused(w, s),
        _ => open_finding(w, s),
    }
}

pub(super) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    match s.b {
        ASK => answer_ask(w, s, code),
        REFUSED => answer_refused(w, s, code),
        _ => answer_finding(w, s, code),
    }
}

/// Not answered in time: the school's lawyers answer and the man plays on;
/// the school accepts a finding and he serves his games; a refused deal
/// stays refused.
pub(super) fn hand(w: &mut World, s: &mut Scene) {
    if s.b == REFUSED {
        refused::let_go(w);
        s.outcome.push("The deals stay as NIL Go cleared them.".into());
    } else if s.b == ASK {
        if s.step == 0 {
            s.outcome.push("The school's lawyers answer the Commission.".into());
        }
    } else if let Some(c) =
        live(w, s, Stage::Allegations).filter(|&c| yours::yours(w, c).is_none_or(|y| y.path.is_none()))
    {
        accept(w, s, c);
    }
}

/// The words a handoff shows (`yours::hand_words`).
pub(super) fn hand_words(b: u64) -> [&'static str; 5] {
    match b {
        ASK => [
            "Leave it to the lawyers",
            "The school's lawyers answer the Commission, and the player stays on the field until it rules.",
            "What your staff is told, and what happens with the player meanwhile.",
            "Your word",
            "What you tell your staff, and whether the player gives it back, sits or plays.",
        ],
        REFUSED => [
            "Leave them refused",
            "The players get what NIL Go cleared, and no more from the school.",
            "Whether the school goes to the arbiter over the deals NIL Go refused.",
            "Your call",
            "Leave them, take them to the arbiter, or pay them another way.",
        ],
        _ => [
            "Accept the finding",
            "The school accepts the Commission's finding, and the player sits out his games.",
            "Whether the school takes it to the arbiter, and whether the money goes back.",
            "Your answer",
            "Accept it, or take it to the arbiter.",
        ],
    }
}
