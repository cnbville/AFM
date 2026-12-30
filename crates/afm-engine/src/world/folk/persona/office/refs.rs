//! A coach's references before you hire (question 10, brought back
//! 2026-11-15): you call someone who worked with him and ask what you want
//! to know. Each answer is his read of one side of the man, through his eye
//! (the seasons they shared) and his agenda (C43's: a head coach keeping
//! his man undersells him, his athletic director a little, an old
//! staff-mate talks him up), straighter the warmer you are with him and the
//! more honest he is. What he tells you goes on the coach's page as an
//! honest read of that facet (`coach_look::Asked` with its facet), and you
//! owe him a favour for the call (C43's).
//!
//! Who you can call is C43's list (`coach_look::sources`). Anyone else who
//! worked beside him (your own staff included) can be asked about him in
//! any talk, through the same reads, but only a reference call puts it on
//! his page as one.

use super::super::Them;
use super::super::ear::{Act, Reading, Turn};
use super::super::knows::{Answer, Known, Source, Topic};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, GROUP_COUNT};
use crate::world::folk::cast::{self, CastRef, Role as CastRole};
use crate::world::folk::coach_look::{self, AMBITION, Asked};
use crate::world::ten::Attr;
use crate::world::folk::network::{self, Other, Whom};
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::folk::voice::{self, Facts, Pen, Speaker};
use crate::world::folk::{self as folk, Team};
use crate::world::pronoun::Pro;

/// A reference as a person: C43's source as the talk holds him.
pub fn them(w: &World, src: coach_look::Source) -> Them {
    match src {
        coach_look::Source::Coach(k) => Them::Coach(k),
        coach_look::Source::Ad(p, _) => {
            super::cast_them(w, CastRef::new(Team::College(p), CastRole::AthleticDirector, 0))
        }
    }
}

/// Opens a reference call about coach `c` with one of his sources (C43's
/// codes: `c<coach>` or `a<program>.<year>`). Half an hour of your week,
/// as C43's honest read costs, and a favour you owe him.
pub fn start(w: &mut World, c: usize, src: &str) -> Result<u32, String> {
    w.coaches.get(c).ok_or("No such coach.")?;
    let src = coach_look::Source::parse(src).ok_or("No such reference.")?;
    let list = coach_look::sources(w, c);
    let (label, _, _) = list.into_iter().find(|x| x.1 == src).ok_or("He can't speak to that coach.")?;
    if !folk::talks::spend(w, 0.5) {
        return Err("Your week is full.".into());
    }
    let him = them(w, src);
    let who = match him {
        Them::Coach(k) => Who::Coach(k),
        Them::Cast(r, _) => Who::Cast(r.token()),
        _ => return Err("No such reference.".into()),
    };
    let name = w.coaches[c].name.clone();
    let mut s = Scene::new(Kind::Reference, w.today, format!("A reference call about {name}"));
    s.a = c as u64;
    s.b = match src {
        coach_look::Source::Coach(k) => k as u64,
        coach_look::Source::Ad(p, y) => 1 << 40 | (p as u64) << 16 | (y as u64 & 0xFFFF),
    };
    s.stops = false;
    s.place = "A phone call".into();
    s.who = vec![who, Who::Coach(c)];
    s.narrate(format!("{label} picks up. You want to know about {}.", folk::coach_link(w, c)));
    let id = scene::add(w, s);
    // The favour (C43): you owe him one for his time and his honesty.
    match src {
        coach_look::Source::Coach(k) => {
            network::touch(w, k, 0.02);
            network::owe(w, Whom::Coach(k), format!("a reference on {name}"));
        }
        coach_look::Source::Ad(p, y) => {
            network::touch_other(w, Other::Ad(p, y), 0.02, "a call about a coach");
            network::owe(w, Whom::Other(Other::Ad(p, y)), format!("a reference on {name}"));
        }
    }
    Ok(id)
}

/// The facets a question reads (`coach_look::FACETS`'s indexes; ambition
/// is `AMBITION`): his football (scheme, game management, preparation, how
/// his players grow), the man (relationships, discipline, leadership), his
/// recruiting (his eye, relationships, what he signs men for), his work
/// (leadership, preparation), whether he'll stay (ambition).
pub fn facets(topic: Topic) -> Vec<usize> {
    let of = |l: &[Attr]| l.iter().map(|&a| a as usize).collect();
    match topic {
        Topic::Football | Topic::Opponent => {
            of(&[Attr::Scheme, Attr::GameManagement, Attr::Preparation, Attr::Development])
        }
        Topic::Scheme => of(&[Attr::Scheme]),
        Topic::Character | Topic::HisWord => of(&[Attr::Relationships, Attr::Discipline, Attr::Leadership]),
        Topic::Pitches | Topic::Nil | Topic::Recruiting => {
            of(&[Attr::Evaluation, Attr::Relationships, Attr::Negotiation])
        }
        Topic::Effort => of(&[Attr::Leadership, Attr::Preparation]),
        Topic::Jobs | Topic::Job | Topic::Wants | Topic::Market => vec![AMBITION],
        _ => Vec::new(),
    }
}

/// A facet in words, for his answer.
fn facet_words(f: usize) -> &'static str {
    match Attr::ALL.get(f) {
        Some(Attr::Evaluation) => "judging players",
        Some(Attr::Relationships) => "how he is with players",
        Some(Attr::Negotiation) => "getting a deal done",
        Some(Attr::Development) => "making his players better",
        Some(Attr::Leadership) => "getting players to play hard for him",
        Some(Attr::Scheme) => "his scheme",
        Some(Attr::Preparation) => "getting a team ready for the next opponent",
        Some(Attr::Adjustments) => "changing with the game",
        Some(Attr::GameManagement) => "running a game",
        Some(Attr::Discipline) => "discipline",
        None => "what he wants next",
    }
}

/// Seasons two coaches shared a staff, and whether `a` was `b`'s boss. A
/// graduate assistant's or analyst's post counts: his head coach and his
/// athletic director know him.
fn shared(w: &World, a: usize, b: usize) -> (u32, bool) {
    let spans = |c: usize| {
        let co = &w.coaches[c];
        let mut v: Vec<(Employer, i32, i32, bool)> = co
            .history
            .iter()
            .map(|s| (s.employer, s.from, s.to, s.role == crate::world::coach::Role::HeadCoach))
            .collect();
        if let Some(j) = co.job {
            v.push((j.employer, j.since, w.year, j.role == crate::world::coach::Role::HeadCoach));
        }
        if let Some(j) = co.junior_now() {
            v.push((j.employer, j.since, w.year, false));
        }
        v
    };
    let (x, y) = (spans(a), spans(b));
    let mut years = 0;
    let mut boss = false;
    for p in &x {
        for q in y.iter().filter(|q| q.0 == p.0) {
            let n = (p.2.min(q.2) - p.1.max(q.1) + 1).max(0) as u32;
            years += n;
            boss |= n > 0 && p.3;
        }
    }
    (years, boss)
}

/// What a reference brings to a facet read: how straight he is (0-1) and
/// which way his agenda leans it (rating points, + oversold). C43's
/// agenda: his current boss keeps a good man (-1), an athletic director a
/// little (-0.6), an old staff-mate talks him up (+0.7); how straight:
/// 0.25 + 0.4 x your warmth + 0.25 x his honesty / 20 + 0.2 x a keyed draw
/// for the day (C43's 0.35 + 0.45 x warmth + 0.3 x draw, with his honesty
/// in it). Proposed, not confirmed.
pub fn agenda(w: &World, him: Them, c: usize) -> Option<(f32, f32, f64)> {
    let co = &w.coaches[c];
    let (keep, eye, warm) = match him {
        Them::Coach(k) if k != c => {
            let (years, boss) = shared(w, k, c);
            if years == 0 {
                return None;
            }
            let now_boss = co.job.is_some_and(|j| coach_look::boss_of(w, j.employer) == Some(k));
            let keep = if now_boss {
                -1.0
            } else if boss {
                0.0
            } else {
                0.7
            };
            let m = super::super::makeup::makeup(w, him);
            // His eye for a man he worked with: his judgment of people,
            // and 0.8 a season shared (5 at most).
            let eye = (0.6 * m.judgement + 0.8 * f64::from(years.min(5)) + 2.0).min(20.0);
            (keep, eye, network::warmth(w, k))
        }
        Them::Cast(r, _) if r.role == CastRole::AthleticDirector => {
            let Team::College(p) = r.team else { return None };
            let there = co.job.is_some_and(|j| j.employer == Employer::College(p))
                || co.junior_now().is_some_and(|j| j.employer == Employer::College(p))
                || co.history.iter().any(|s| s.employer == Employer::College(p));
            if !there {
                return None;
            }
            let since = w.programs[p].ad.as_ref().map_or(0, |a| a.since);
            (-0.6, 11.0, network::warmth_other(w, Other::Ad(p, since)))
        }
        _ => return None,
    };
    let honesty = super::super::makeup::makeup(w, him).honesty;
    // His own draw for the day: two people you call the same day aren't
    // straight with you by the same luck.
    let u = folk::roll(w, 0x4E58 ^ c as u64 ^ super::super::makeup::key(him).rotate_left(23), w.today.0 as u64) as f32;
    let straight = (0.25 + 0.4 * warm + 0.25 * honesty as f32 / 20.0 + 0.2 * u).clamp(0.0, 1.0);
    let lean = keep * (1.0 - straight) * 3.0;
    Some((straight, lean, eye))
}

/// His read of one facet, 1-20: the truth, his agenda's lean and his eye's
/// miss (up to 3 points either way for a poor eye).
pub fn read(w: &World, him: Them, c: usize, f: usize) -> Option<f64> {
    let (_, lean, eye) = agenda(w, him, c)?;
    let miss =
        folk::roll_n(w, 0x4E59 ^ (c as u64) << 8 ^ f as u64, super::super::makeup::key(him)) * 3.0 * (20.0 - eye)
            / 20.0;
    Some((coach_look::truth(w, c, f) + lean as f64 + miss).clamp(1.0, 20.0))
}

fn band(x: f64) -> &'static str {
    match x {
        x if x >= 16.0 => "as good as anyone he's worked with at",
        x if x >= 13.0 => "good at",
        x if x >= 10.0 => "fine at",
        x if x >= 7.0 => "not strong at",
        _ => "a real weakness:",
    }
}

/// He's on a reference call, giving you his read of another coach: a
/// question there is about that coach, never his own coaching (talk
/// direction lane TD6).
pub fn giving(w: &World, him: Them) -> bool {
    let Them::Coach(k) = him else { return false };
    w.folk.scenes.iter().any(|s| !s.done && s.kind == Kind::Reference && s.b >> 40 == 0 && s.b as usize == k)
}

/// What he knows about the coach a question is about.
pub fn knows(w: &World, him: Them, topic: Topic, about: Option<Them>) -> Vec<Known> {
    let Some(Them::Coach(c)) = about else { return Vec::new() };
    if c >= w.coaches.len() || Them::Coach(c) == him {
        return Vec::new();
    }
    let Some((_, _, eye)) = agenda(w, him, c) else { return Vec::new() };
    let name = w.coaches[c].name.clone();
    let mut words: Vec<String> = Vec::new();
    match topic {
        Topic::Case | Topic::RuleBreak | Topic::Rules => {
            words.push(match w.coaches[c].show_cause {
                Some(y) if y >= w.year => format!("{name} is under an NCAA show-cause order through {y}"),
                Some(y) => format!("{name} had an NCAA show-cause order that ran out in {y}"),
                None => format!("nothing on {name} with the NCAA that he knows of"),
            });
        }
        _ => {
            for f in facets(topic) {
                let Some(r) = read(w, him, c, f) else { continue };
                words.push(if f == AMBITION {
                    match r {
                        x if x >= 15.0 => format!("{name} wants a head job, and soon"),
                        x if x >= 11.0 => format!("{name} wants to move up when it's right"),
                        _ => format!("{name} would stay somewhere he's happy"),
                    }
                } else {
                    format!("{name} is {} {}", band(r), facet_words(f))
                });
            }
        }
    }
    if words.is_empty() {
        return Vec::new();
    }
    vec![Known {
        topic,
        about,
        from: Source::WasThere,
        eye,
        point: None,
        says: Vec::new(),
        words: words.join("; "),
        sure: (0.35 + 0.65 * eye / 20.0) as f32,
        day: None,
    }]
}

/// The bank's parts an honest read is worded from (references.txt).
pub const PARTS: [&str; 10] = [
    "ref.honest.open.top",
    "ref.honest.open.good",
    "ref.honest.open.fine",
    "ref.honest.open.poor",
    "ref.honest.best.top",
    "ref.honest.best.good",
    "ref.honest.worst.weak",
    "ref.honest.worst.poor",
    "ref.honest.wants.high",
    "ref.honest.wants.low",
];

/// He or she for a reference: the one shared read (`pronoun::of`).
pub fn pronoun(w: &World, him: Them) -> Pro {
    crate::world::pronoun::of(w, him)
}

/// How a reference's take on the man reads against the coaches he knows
/// at the man's level, in that level's spread (`coach::level_ability`):
/// the whole man, the best side he has seen of him, the worst. Proposed,
/// not confirmed.
const TAKE_TOP: f64 = 1.3;
const TAKE_GOOD: f64 = 0.3;
const TAKE_FINE: f64 = -0.9;
const BEST_TOP: f64 = 1.7;
const BEST_GOOD: f64 = 0.6;
const WORST_WEAK: f64 = -0.6;
const WORST_POOR: f64 = -1.5;
/// Where he's headed, when it shows: ambition on its own 1-20 (the
/// world's coaches around 10, 3.5 apart). Proposed, not confirmed.
const WANTS_HIGH: f64 = 14.0;
const WANTS_LOW: f64 = 6.5;

/// The level the man coaches at now (his job, his junior post, else his
/// last job): its typical coach and how far apart its coaches are.
fn level_at(w: &World, c: usize) -> (f64, f64) {
    let co = &w.coaches[c];
    let e =
        co.job.map(|j| j.employer).or(co.junior_now().map(|j| j.employer)).or(co.history.last().map(|s| s.employer));
    let tier = e.map_or(crate::world::coach::CoachTier::Fcs, |e| crate::world::staff::employer_tier(w, e));
    crate::world::coach::level_ability(tier)
}

/// The sides of the man a reference has seen (`coach_look::FACETS`'s
/// indexes). A coach who worked beside him: how his players grow, his
/// scheme and how he prepares, his game when he runs a side, his
/// leadership, his discipline, how he is with players and, at a college,
/// his eye and his deals. An athletic director: the man around the
/// building, his leadership, discipline, players and eye.
fn seen(w: &World, him: Them, c: usize) -> Vec<usize> {
    use crate::world::coach::Role as Job;
    if matches!(him, Them::Cast(..)) {
        return [Attr::Leadership, Attr::Discipline, Attr::Relationships, Attr::Evaluation].map(|a| a as usize).into();
    }
    let co = &w.coaches[c];
    let mut v = vec![Attr::Development, Attr::Scheme, Attr::Preparation];
    let role = co.job.map(|j| j.role).or(co.history.last().map(|s| s.role));
    if matches!(role, Some(Job::HeadCoach | Job::OffensiveCoordinator | Job::DefensiveCoordinator)) {
        v.extend([Attr::GameManagement, Attr::Adjustments]);
    }
    v.extend([Attr::Leadership, Attr::Discipline, Attr::Relationships]);
    let at =
        co.job.map(|j| j.employer).or(co.junior_now().map(|j| j.employer)).or(co.history.last().map(|s| s.employer));
    if matches!(at, Some(Employer::College(_))) {
        v.extend([Attr::Evaluation, Attr::Negotiation]);
    }
    v.into_iter().map(|a| a as usize).collect()
}

/// A side of the man as a reference names it: "He's really good at
/// {what}."
fn what(f: usize) -> &'static str {
    match Attr::ALL.get(f) {
        Some(Attr::Evaluation) => "judging players",
        Some(Attr::Relationships) => "connecting with players",
        Some(Attr::Negotiation) => "getting deals done",
        Some(Attr::Development) => "making players better",
        Some(Attr::Leadership) => "getting players to play hard",
        Some(Attr::Scheme) => "putting a scheme together",
        Some(Attr::Preparation) => "preparing a team for the next game",
        Some(Attr::Adjustments) => "adjusting when things change",
        Some(Attr::GameManagement) => "managing a game",
        Some(Attr::Discipline) => "keeping a room in line",
        None => "knowing what he wants",
    }
}

/// A reference's honest read of the whole man in his own words (C43's
/// honest read, asked from his Ratings tab): his take on him against the
/// coaches he knows at the man's level, the best side he has seen of him
/// and the worst when it lags, and where he's headed when it shows. Each
/// comes from his own read of that side (`read`: his eye and his agenda),
/// so two people who know the man tell you different things, and the
/// wording comes from the bank (`ref.honest.*`), so it doesn't go stale.
/// None when he never worked with him, or the bank has nothing he can say.
pub fn honest_words(w: &mut World, him: Them, c: usize) -> Option<String> {
    let reads: Vec<(usize, f64)> =
        seen(w, him, c).into_iter().filter_map(|f| read(w, him, c, f).map(|r| (f, r))).collect();
    let best = *reads.iter().max_by(|a, b| a.1.same_cmp(&b.1))?;
    let worst = *reads.iter().min_by(|a, b| a.1.same_cmp(&b.1))?;
    let (mean, sd) = level_at(w, c);
    let z = |r: f64| (r - mean) / sd;
    let take = z(reads.iter().map(|x| x.1).sum::<f64>() / reads.len() as f64);
    let mut parts: Vec<(&str, Option<usize>)> = vec![(
        match take {
            x if x >= TAKE_TOP => "ref.honest.open.top",
            x if x >= TAKE_GOOD => "ref.honest.open.good",
            x if x >= TAKE_FINE => "ref.honest.open.fine",
            _ => "ref.honest.open.poor",
        },
        None,
    )];
    match z(best.1) {
        x if x >= BEST_TOP => parts.push(("ref.honest.best.top", Some(best.0))),
        x if x >= BEST_GOOD => parts.push(("ref.honest.best.good", Some(best.0))),
        _ => {}
    }
    if worst.0 != best.0 {
        match z(worst.1) {
            x if x <= WORST_POOR => parts.push(("ref.honest.worst.poor", Some(worst.0))),
            x if x <= WORST_WEAK => parts.push(("ref.honest.worst.weak", Some(worst.0))),
            _ => {}
        }
    }
    match read(w, him, c, AMBITION) {
        Some(a) if a >= WANTS_HIGH => parts.push(("ref.honest.wants.high", None)),
        Some(a) if a <= WANTS_LOW => parts.push(("ref.honest.wants.low", None)),
        _ => {}
    }
    let role = match him {
        Them::Coach(k) => {
            let co = &w.coaches[c];
            let now = co.job.map(|j| j.employer).or(co.junior_now().map(|j| j.employer));
            if now.is_some_and(|e| coach_look::boss_of(w, e) == Some(k)) || shared(w, k, c).1 { "boss" } else { "mate" }
        }
        _ => "ad",
    };
    let who = match him {
        Them::Coach(k) => Speaker::coach(w, k),
        Them::Cast(r, _) => Speaker::cast(w, &cast::get(w, r)),
        _ => return None,
    };
    let seed = w.today.0 as u64 ^ (c as u64) << 20 ^ super::super::makeup::key(him).rotate_left(29);
    let mut pen = Pen::take(w, seed);
    let mut said: Vec<String> = Vec::new();
    for (key, f) in parts {
        let mut facts = Facts::new().with("role", role);
        if let Some(f) = f {
            facts.set("what", what(f));
        }
        if let Some(x) = pen.part(key, &who, &facts) {
            said.push(x);
        }
    }
    pen.put(w);
    let text = voice::tidy(&said.join(" "));
    (!text.is_empty()).then_some(text)
}

/// After a line on a reference call: each question he answered about the
/// coach goes on the coach's page as an honest read of its facets (a
/// partial answer the first only), with his straightness and lean.
pub fn after(w: &mut World, id: u32, him: Them, reading: &Reading, t: &Turn) -> Vec<String> {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id) else { return Vec::new() };
    if s.kind != Kind::Reference {
        return Vec::new();
    }
    let label = super::super::talk::channels::name(w, him);
    // Who he is as a source (`coach_look::Source::code`), from the call's
    // own record of him (`start`).
    let src = if s.b >> 40 == 1 {
        coach_look::Source::Ad((s.b >> 16 & 0xFF_FFFF) as usize, (s.b & 0xFFFF) as i32).code()
    } else {
        coach_look::Source::Coach(s.b as usize).code()
    };
    let questions = reading.acts.iter().filter_map(|a| match a {
        Act::Question { topic, about, .. } => Some((*topic, *about)),
        _ => None,
    });
    let mut out = Vec::new();
    for ((topic, about), told) in questions.zip(t.told.iter()) {
        let Some(Them::Coach(c)) = about else { continue };
        let Some((straight, lean, _)) = agenda(w, him, c) else { continue };
        let take = match told.answer {
            Answer::Straight => usize::MAX,
            Answer::Partly => 1,
            _ => 0,
        };
        let today = w.today;
        let fs: Vec<usize> = facets(topic).into_iter().take(take).collect();
        for &f in &fs {
            let words = told.released.first().cloned().unwrap_or_default();
            coach_look::look_mut(w, c).asked.push(Asked {
                who: label.clone(),
                date: today,
                straight,
                lean,
                words,
                facet: Some(f as u8),
                old_facet: None,
                src: src.clone(),
            });
        }
        if !fs.is_empty() {
            out.push(format!("His read is on {}'s page.", w.coaches[c].name));
        }
    }
    out
}
