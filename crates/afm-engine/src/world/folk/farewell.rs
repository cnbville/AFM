//! The talk on the day you lose your job (college pass, M44). The boss who
//! let you go tells you himself: the athletic director, the owner or the
//! principal for a head coach, the head coach for his assistant (the boss
//! again when nobody holds the head job). It is a meeting on the day itself,
//! played by its picks (`boss::by_picks`), and it stops the clock like any
//! meeting. The parting letter (`front_office::parting`) says the same
//! reasons, so a talk you skip costs nothing but what you'd have asked for.
//!
//! What you can ask him:
//! - why. He says it straight, from the reasons read the day you went.
//! - to tell your players yourself. His yes rides on how you leave; the
//!   ones closest to you get half of the hurt back (`bonds::coach_left`).
//! - to speak for you when schools call. His yes rides on what is left of
//!   his trust, how warm he is and what ended the job. A yes is weighed by
//!   every search that reads you this year (`word`, `market::bonus`).
//!
//! You can leave on good terms or tell him what you think, and a proud man
//! answers the phone too.
//!
//! Sizes are proposed, not confirmed.

use super::bonds;
use super::boss;
use super::cast::Cast;
use super::scene::{Kind, Scene, Who};
use super::{Team, scene};
use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::{Job, Role};

/// The scene code of the talk (a boss meeting, beside `boss_moments`').
pub const CODE: i64 = 8;

const WHY: u32 = 111;
const TEAM: u32 = 112;
const WORD: u32 = 113;
const THANKS: u32 = 114;
const ANGER: u32 = 115;

/// What is left of his trust (with his warmth and how it ended) from which
/// he lets you tell the players, and from which he speaks for you.
const TELL: f32 = 0.25;
const SPEAK: f32 = 0.4;
/// What a good word is worth with a committee: the least, and what each
/// point over `SPEAK` adds. A man from the state is 0.5 (`market::bonus`).
const GOOD: f32 = 0.2;
const MORE: f32 = 0.6;
/// What a proud man who heard your anger says for you.
const BAD: f32 = -0.25;
/// The ego from which he does.
const PROUD: f64 = 11.0;
/// How long a word holds: one hiring year.
const HOLDS: i32 = 365;
/// The share of the hurt your players get back when they hear it from you.
const EASED: f32 = 0.5;

/// The job you lost last, as the man who let you go sees it. Kept on your
/// market until the next job.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Out {
    pub team: Team,
    pub role: Role,
    pub day: Date,
    pub why: String,
    /// His reasons, in his words to you.
    pub reasons: Vec<String>,
    /// The head coach who let you go, when you were his assistant.
    pub by: Option<usize>,
    /// What was left of his trust in you that day.
    pub trust: f32,
    /// What he says for you when a search calls, in a search's points (0:
    /// nothing either way).
    #[serde(default)]
    pub word: f32,
}

/// The head coach you worked for in a job (None: you were the head coach, or
/// nobody holds the head job now).
pub(crate) fn over(w: &World, job: Job) -> Option<usize> {
    use crate::world::coach::Employer;
    if job.role == Role::HeadCoach {
        return None;
    }
    match job.employer {
        Employer::College(p) => w.programs[p].head_coach,
        Employer::Nfl(t) => w.nfl[t].head_coach,
        Employer::HighSchool(s) => w.high_schools[s].coach,
        Employer::Other(f) => crate::world::pro::other::head_coach(w, f),
    }
}

/// Whether this boss meeting is that talk.
pub(crate) fn ours(s: &Scene) -> bool {
    s.kind == Kind::BossMeeting && s.c == CODE
}

/// The head coach across from you in this talk (None: another meeting, or
/// your boss).
pub(crate) fn coach(w: &World, s: &Scene) -> Option<usize> {
    out(w).filter(|_| ours(s))?.by
}

fn out(w: &World) -> Option<&Out> {
    w.career.as_ref()?.market.last_out.as_ref()
}

/// Files the talk for today. The people side has changed hands already
/// (`market::left`), so it isn't one of the old job's meetings; your next
/// job closes it if you never went.
pub(crate) fn file(w: &mut World, o: Out) {
    let team = o.team;
    let coach = o.by.is_some();
    if let Some(c) = w.career.as_mut() {
        c.market.last_out = Some(o);
    }
    let mut s = Scene::new(Kind::BossMeeting, w.today, "Why you're out, face to face");
    s.c = CODE;
    s.team = Some(team);
    s.place = match (coach, team) {
        (true, _) => "The head coach's office",
        (_, Team::College(_)) => "The athletic director's office",
        (_, Team::Nfl(_) | Team::Other(_)) => "The owner's suite",
        _ => "The principal's office",
    }
    .into();
    scene::add_listed(w, s);
}

/// How the job ended, for what he says and what he'll do.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    /// Your conduct ended it.
    Cause,
    /// Nobody's fault: the program or the club is gone.
    Gone,
    /// A high school that keeps you as a teacher.
    Teaching,
    /// A new head coach brings his own staff.
    NewStaff,
    Midseason,
    Fired,
}

fn end(o: &Out) -> End {
    match o.why.as_str() {
        x if x.contains("for cause") => End::Cause,
        x if x.contains("dropped football") || x.contains("went dark") || x.contains("folded") => End::Gone,
        "stipend not renewed" => End::Teaching,
        x if x.contains("new staff") || x.contains("new head coach") || x.contains("make room") => End::NewStaff,
        x if x.contains("during the season") => End::Midseason,
        _ => End::Fired,
    }
}

/// How much he has left for you: his trust, his warmth and how it ended.
fn left_for_you(o: &Out, warmth: f64) -> f32 {
    let how = match end(o) {
        End::Cause => -1.0,
        End::Gone => 0.3,
        End::NewStaff => 0.1,
        _ => 0.0,
    };
    o.trust + 0.02 * (warmth as f32 - 10.0) + how
}

/// Who sits across from you.
struct Across {
    name: String,
    link: String,
    /// The head coach, or your boss as the cast keeps him.
    coach: Option<usize>,
    key: u64,
    warmth: f64,
    ego: f64,
}

fn across(w: &World, o: &Out, b: &Cast) -> Across {
    // The head coach who let you go, while he is still a coach of the world.
    if let Some(c) = o.by.and_then(|c| w.coaches.get(c)) {
        return Across {
            name: c.name.clone(),
            link: super::coach_link(w, c.id),
            coach: Some(c.id),
            key: super::coach_key(c.id),
            warmth: c.personality.loyalty,
            ego: c.personality.ambition,
        };
    }
    Across { name: b.name.clone(), link: b.link(), coach: None, key: b.key(), warmth: b.warmth, ego: b.ego }
}

pub(crate) fn open(w: &World, s: &mut Scene, b: &Cast) {
    let Some(o) = out(w) else {
        s.narrate("That door is closed. You have moved on.");
        s.end();
        return;
    };
    let him = across(w, o, b);
    s.who.push(match him.coach {
        Some(c) => Who::Coach(c),
        None => Who::Cast(b.r.token()),
    });
    s.narrate(if him.warmth >= 12.0 {
        format!("{} comes around the desk, shuts the door and sits down next to you.", him.link)
    } else {
        format!("{} stays behind the desk. The paperwork is already on it.", him.link)
    });
    s.them(
        &him.name,
        match end(o) {
            End::Cause => "I won't dress it up. After what came out, you can't coach here, not for one more day.",
            End::Gone => "This isn't about you. There is no team left to coach, and I wanted you to hear it from me.",
            End::Teaching => {
                "We're not bringing you back as a football coach. Your classroom is yours for as long as you want it."
            }
            End::NewStaff => {
                "I'm bringing my own people. It isn't about your work, and I know that doesn't help you today."
            }
            End::Midseason => {
                "I'm making the change today. I know there are games left. I'd rather you hear it in this room than on the radio."
            }
            End::Fired if him.coach.is_some() => "I'm letting you go. I need something different in your room.",
            End::Fired => "I'm making a change, and it starts today. I wanted you to hear it from me first.",
        },
        None,
    );
    picks(s, o);
}

fn picks(s: &mut Scene, o: &Out) {
    if s.a & 1 == 0 {
        s.pick(
            WHY,
            "\"Tell me why. All of it.\"",
            "Ask why",
            "calm",
            "He says it straight: what counted, and what he'd do differently in your next job.",
        );
    }
    if s.a & 2 == 0 && !matches!(o.team, Team::Other(_)) {
        s.pick(
            TEAM,
            "\"Let me tell my players myself.\"",
            "Tell your players",
            "firm",
            "If he agrees, the ones closest to you take it better. A bad ending makes him say no.",
        );
    }
    if s.a & 4 == 0 {
        s.pick(
            WORD,
            "\"Will you speak for me when other teams call?\"",
            "Ask for his word",
            "calm",
            "What is left of his trust decides. A yes counts with every search this year; a no costs nothing.",
        );
    }
    s.pick(THANKS, "\"Thank you for the chance.\"", "Shake his hand", "warm", "You leave on good terms.");
    s.pick(
        ANGER,
        "\"You never gave me a real shot at this.\"",
        "Tell him what you think",
        "hot",
        "You get it off your chest. A proud man remembers it when other teams call him about you.",
    );
}

/// What he'd have you do differently, from what counted against you.
fn advice(o: &Out) -> &'static str {
    let said = |x: &str| o.reasons.iter().any(|r| r.contains(x));
    match end(o) {
        End::Cause => "Wherever you go next, they will ask you about this. Tell them the truth before they find it.",
        End::Gone => "Nothing you did would have changed it. Tell them that when they ask.",
        _ if said("asked you to") => {
            "Next time, settle what a good season is before you play it. Then talk about it while there's still time to change it."
        }
        _ if said("believe") => "Next time, bring the bad news yourself, early. I stopped hearing it from you.",
        End::NewStaff => "Stay close to the coaches you trust. The next job comes from one of them.",
        _ => "Win early in the next one. People are patient only after they've seen something.",
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, b: &Cast, code: u32) {
    let Some(o) = out(w).cloned() else {
        s.end();
        return;
    };
    let him = across(w, &o, b);
    match code {
        WHY => {
            s.a |= 1;
            let why = match (o.reasons.is_empty(), end(&o)) {
                (false, _) => o.reasons.join(" "),
                (_, End::Cause) => "You know what it was. I have to answer for this place.".into(),
                (_, End::Gone) => "The money wasn't there anymore. It had nothing to do with the football.".into(),
                (_, End::NewStaff) => "I know how these men work and they know me. That's all it is.".into(),
                _ => "It wasn't one thing. I stopped seeing where this was going.".into(),
            };
            s.them(&him.name, why, None);
            s.them(&him.name, advice(&o), None);
            s.outcome.push("You asked him why, and he told you.".into());
            picks(s, &o);
        }
        TEAM => {
            s.a |= 2;
            if left_for_you(&o, him.warmth) < TELL {
                s.them(&him.name, "No. They're hearing it now, from us. I need them to get one message today.", None);
                s.outcome.push("He didn't let you tell your players yourself.".into());
            } else {
                let n = eased(w, &o);
                s.them(&him.name, "They should hear it from you. Take the time you need. The room is yours.", None);
                s.narrate("Nobody talks when you walk in. You tell them, and then you go around the room.");
                s.outcome.push(match n {
                    0 => "You told your players yourself.".into(),
                    1 => "You told your players yourself. The one closest to you takes it better than he would have."
                        .to_string(),
                    n => format!(
                        "You told your players yourself. The {n} closest to you take it better than they would have."
                    ),
                });
            }
            picks(s, &o);
        }
        WORD => {
            s.a |= 4;
            let left = left_for_you(&o, him.warmth);
            if left < SPEAK {
                s.them(
                    &him.name,
                    "If they call, I'd have to tell them why you're not here. You're better off leaving me out of it.",
                    None,
                );
                s.outcome.push("He won't speak for you when other teams call. It costs you nothing.".into());
            } else {
                say(w, GOOD + MORE * (left - SPEAK));
                s.them(
                    &him.name,
                    if left >= SPEAK + 0.2 {
                        "Give them my number. I'll tell them they'd be lucky to have you."
                    } else {
                        "I'll tell them the truth: you worked at it and you did right by the players. It just didn't work here."
                    },
                    None,
                );
                s.outcome
                    .push(format!("{} speaks for you: every search that weighs you this year hears it.", him.link));
            }
            picks(s, &o);
        }
        ANGER => {
            w.folk.mine.nudge(him.key, -0.1);
            if him.ego >= PROUD {
                say(w, BAD);
                s.them(&him.name, "I think we're done here. Leave your keys at the front desk.", None);
                s.outcome.push(format!(
                    "You told him what you think. {} won't forget it, and other teams will call him about you.",
                    him.link
                ));
            } else {
                s.them(&him.name, "You're entitled to that. I hope it goes better for you somewhere else.", None);
                s.outcome.push("You told him what you think. He let it go.".into());
            }
            s.end();
        }
        _ => {
            w.folk.mine.nudge(him.key, 0.05);
            s.them(&him.name, "Good luck, Coach. I mean that.", None);
            s.outcome.push("You left on good terms.".into());
            s.end();
        }
    }
}

fn say(w: &mut World, word: f32) {
    if let Some(o) = w.career.as_mut().and_then(|c| c.market.last_out.as_mut()) {
        o.word = word;
    }
}

/// Your players hear it from you: the ones close to you get part of the
/// hurt back. Returns how many.
fn eased(w: &mut World, o: &Out) -> usize {
    let me = w.career.as_ref().map(|c| c.coach);
    let mut n = 0;
    for i in o.team.roster(w) {
        let c = bonds::close(w, w.people[i].player.id, me);
        if c < bonds::FELT {
            continue;
        }
        let p = &mut w.people[i];
        p.mood = (p.mood + EASED * bonds::HURT * c).clamp(-1.0, 1.0);
        n += 1;
    }
    n
}

/// You didn't go: the letter said it all.
pub(crate) fn hand(s: &mut Scene) {
    s.handed = Some("nobody: you didn't go".into());
    s.outcome.push("You didn't go. What they had to say is in the letter.".into());
}

/// What your last boss's word is worth with a search today, in its points.
pub(crate) fn word(w: &World) -> f64 {
    out(w).filter(|o| o.day.days_to(w.today) <= HOLDS).map_or(0.0, |o| f64::from(o.word))
}

/// The job you were let go from within the year, for a committee that asks
/// about it: its team, the man who let you go, and whether he speaks for you (None: you never asked him). None for a team that is
/// gone: there is nothing to ask.
pub(crate) fn lost(w: &World) -> Option<(String, String, Option<bool>)> {
    let o = out(w).filter(|o| end(o) != End::Gone && o.day.days_to(w.today) <= HOLDS)?;
    let him = across(w, o, &boss::boss(w, o.team));
    Some((o.team.name(w), him.name, (o.word != 0.0).then_some(o.word > 0.0)))
}

/// What your last boss says about you when a search calls, for the Job
/// market page and the interview: whether it is good, and the words.
pub fn word_said(w: &World) -> Option<(bool, String)> {
    let o = out(w).filter(|o| o.word != 0.0 && o.day.days_to(w.today) <= HOLDS)?;
    let him = across(w, o, &boss::boss(w, o.team));
    let team = o.team.name(w);
    Some(if o.word > 0.0 {
        (true, format!("{} speaks for you when a search calls {team}. It counts with every job this year.", him.link))
    } else {
        (false, format!("{} hasn't forgotten how you left {team}, and tells the searches that call.", him.link))
    })
}
