//! His own way of talking (talk replies item 8, agreed by Cain
//! 2026-11-19): habits drawn once from his makeup, age and what he is, and
//! kept with him (the same keyed draw every time, so the same man talks
//! the same way in every talk). How he addresses you, how long he talks, a
//! way or two of putting things, and a phrase of his own. Before this 16
//! of 17 replies opened "Coach,", four said "I appreciate" and four echoed
//! your words back as a question: nothing gave a person his own voice.
//!
//! What he calls you comes from who you are to him (talk direction item 5,
//! agreed by Cain 2026-12-10, lane TD1): a candidate, a player, a recruit
//! or a family says "Coach" or "Coach" and your last name; your own staff
//! "Coach", or your first name once he's close; a boss, a booster, an
//! agent, a GM or another head coach your first name; a reporter "Coach".
//! He calls you anything at most one line in three, never two running
//! (`addressed`, `REST`). Before this a candidate's drawn "no title" and the rule
//! against opening on "Coach," left the voice with your first name: "Fair
//! enough, Cain."
//!
//! These are habits for the voice to play, never lines to paste. Every
//! size and pool here is Claude's, proposed, not confirmed.

use super::Them;
use super::makeup::{self, Makeup};
use super::wants::Kind;
use crate::calendar::born;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::Role;
use crate::world::folk::cast::Role as CastRole;
use crate::world::pronoun;

/// His habits in words for the voice's card, in the second person.
pub fn habits(w: &World, him: Them, coach: &str) -> Vec<String> {
    let kind = makeup::kind(w, him);
    let m = makeup::makeup(w, him);
    let age = age(w, him);
    let key = makeup::key(him);
    let roll = |salt: u64| crate::world::folk::roll(w, key ^ 0x5EEC_4000, salt);
    let z = Makeup::z;
    let mut out = Vec::new();
    let to_you = call(w, him, kind);
    out.push(pronoun::you(w).say(&address(to_you, kind, &m, age, coach, pronoun::you(w).she, roll(1))));
    out.push(length(&m, roll(2)).into());
    // One or two ways of putting things, by his makeup, each drawn.
    let mut ways: Vec<(&str, f64)> = vec![
        ("you open straight on the point, with no warm-up", 0.3 + 0.4 * z(m.temper) - 0.2 * z(m.warmth)),
        ("you think out loud a little before you land on what you mean", 0.25 + 0.3 * z(m.iq) - 0.2 * z(m.temper)),
        ("you use plain, short words", 0.3 - 0.3 * z(m.professionalism) - 0.2 * z(m.iq)),
        ("you talk football the way coaches do, in its own words", 0.15 + 0.5 * z(m.iq)),
        ("you have a dry sense of humour and let it show now and then", 0.2 + 0.3 * z(m.warmth) + 0.2 * z(m.ego)),
        ("you call things as you see them, bluntly", 0.2 + 0.4 * z(m.temper) - 0.3 * z(m.professionalism)),
        ("you soften a hard thing before you say it", 0.2 + 0.5 * z(m.warmth) - 0.3 * z(m.temper)),
        ("you bring things back to the people around you", 0.2 + 0.4 * z(m.warmth) + 0.2 * z(m.loyalty)),
        ("you speak in specifics more than feelings", 0.2 + 0.4 * z(m.professionalism)),
        ("you talk about yourself and what you've done more than most", 0.1 + 0.6 * z(m.ego)),
        ("you keep your cards close and say less than you know", 0.15 - 0.4 * z(m.honesty) - 0.2 * z(m.warmth)),
    ];
    for (k, x) in ways.iter_mut().enumerate() {
        x.1 = x.1.max(0.02) * (0.4 + roll(10 + k as u64));
    }
    ways.sort_by(|a, b| b.1.same_cmp(&a.1));
    let n = if roll(3) < 0.5 { 1 } else { 2 };
    out.extend(ways.iter().take(n).map(|x| x.0.to_string()));
    if let Some(p) = phrase(kind, &m, age, roll(4), roll(5)) {
        out.push(format!("a phrase of your own you use now and then, never twice in a row: \"{p}\""));
    }
    out
}

/// How old he is, when the world knows it.
fn age(w: &World, him: Them) -> u32 {
    match him {
        Them::Player(id) => {
            crate::world::folk::person(w, id).map_or(19, |i| born::age_or(w.people[i].born, w.today, 19))
        }
        Them::Coach(c) => w.coaches.get(c).map_or(45, |co| born::age_or(co.born, w.today, co.age)),
        Them::Kin(..) => 45,
        _ => super::assistant::of(w, him).map_or(50, |a| a.age_on(w.today)),
    }
}

/// Who you are to him, for what he calls you (talk direction item 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// "Coach", "Coach" and your last name, sometimes "sir", never your
    /// first name: a player, a recruit, a family, a candidate, a coach
    /// below you or elsewhere, a reporter, an official.
    Title,
    /// "Coach" or your first name: a man on your staff who's close to you.
    Close,
    /// "Coach" or your first name, more the name: a colleague on the staff
    /// you're an assistant on.
    Colleague,
    /// Your first name, never "Coach": a boss, a booster, an agent, a GM,
    /// another head coach, someone hiring you, your partner.
    First,
}

/// Who you are to him, by what he is and where he stands.
pub fn call(w: &World, him: Them, kind: Kind) -> Call {
    let head = makeup::your_coach(w)
        .and_then(|c| w.coaches.get(c))
        .and_then(|c| c.job)
        .is_none_or(|j| j.role == Role::HeadCoach);
    match kind {
        Kind::Player | Kind::Recruit | Kind::Transfer | Kind::Prospect | Kind::Family => Call::Title,
        Kind::Staff if !head => Call::Colleague,
        Kind::Staff if super::talk::lead::close(w, him) => Call::Close,
        Kind::Staff => Call::Title,
        // Another head coach, unless he's up for a job on your staff.
        Kind::OtherCoach => match him {
            Them::Coach(c)
                if !super::coaching::interviewing(w, c)
                    && w.coaches.get(c).and_then(|x| x.job).is_some_and(|j| j.role == Role::HeadCoach) =>
            {
                Call::First
            }
            _ => Call::Title,
        },
        Kind::Boss | Kind::Gm | Kind::Agent | Kind::Booster | Kind::Partner => Call::First,
        // Someone at another school or club: a reporter says "Coach", the
        // people who'd hire you your name.
        Kind::Outside => match him {
            Them::Cast(r, _) if r.role != CastRole::Reporter => Call::First,
            _ => Call::Title,
        },
        _ => Call::Title,
    }
}

/// How he addresses you, by who you are to him (`call`): Coach, Coach and
/// your last name, sir (ma'am to a woman), your first name, or nothing at
/// all (most of the time he just talks).
fn address(to_you: Call, kind: Kind, m: &Makeup, age: u32, coach: &str, she: bool, r: f64) -> String {
    let z = Makeup::z;
    let mut words = coach.split_whitespace();
    let first = words.next().unwrap_or(coach);
    let surname = crate::world::names::surname_of(coach);
    // "Coach Coach" for a coach whose last name is Coach (the test coach).
    let surname = if surname.eq_ignore_ascii_case("coach") { "" } else { surname };
    let first = if first.eq_ignore_ascii_case("coach") || first == surname { "" } else { first };
    let sir = if she { "ma'am" } else { "sir" };
    // Shares of each way, by who you are to him: (Coach, Coach + name, sir,
    // first name, nothing).
    let (a, b, c, d, e) = match to_you {
        Call::Title => match kind {
            Kind::Player | Kind::Recruit | Kind::Transfer | Kind::Prospect => {
                let formal = 0.15 + 0.25 * z(m.professionalism).max(0.0);
                (0.45, 0.1, formal, 0.0, 0.3)
            }
            Kind::Family => (0.4, 0.3, 0.05, 0.0, 0.25),
            Kind::Staff | Kind::OtherCoach | Kind::HsCoach if age >= 50 => (0.35, 0.1, 0.0, 0.0, 0.55),
            Kind::Staff | Kind::OtherCoach | Kind::HsCoach => (0.4, 0.15, 0.05, 0.0, 0.4),
            _ => (0.45, 0.15, 0.0, 0.0, 0.4),
        },
        Call::Close => (0.35, 0.0, 0.0, 0.3, 0.35),
        Call::Colleague => (0.25, 0.0, 0.0, 0.35, 0.4),
        Call::First => (0.0, 0.0, 0.0, 0.4, 0.6),
    };
    let t = r * (a + b + c + d + e);
    let never_first = if to_you == Call::Title { ", and never by his first name" } else { "" };
    let way = if t < a || (t < a + b && surname.is_empty()) {
        "\"Coach\"".to_string()
    } else if t < a + b {
        format!("\"Coach {surname}\"")
    } else if t < a + b + c {
        format!("\"{sir}\"")
    } else if t < a + b + c + d && !first.is_empty() {
        format!("by his first name, \"{first}\"")
    } else if to_you == Call::First {
        return "you address the coach by no title at all, never \"Coach\": you just talk to him".into();
    } else {
        return format!("you address the coach by no title at all: you just talk to him{never_first}");
    };
    format!("you call the coach {way}, but only now and then, never at the start of every line{never_first}")
}

/// What he says this line about calling you anything: nothing, when one
/// of his last two lines called you something (at most one line in three,
/// never two running; talk direction item 5). It takes the place of the
/// habit that says what he calls you (`rest`).
pub const REST: &str = "on this line you don't call the coach anything at all: no \"Coach\", no \"sir\" or \"ma'am\", no name (you did on one of your last two lines)";

/// His habits for a line right after he called you something: the one
/// that says what he calls you gives way to `REST`.
pub fn rest(habits: &mut Vec<String>) {
    match habits.iter().position(|h| h.starts_with("you call the coach") || h.starts_with("you address the coach")) {
        Some(k) => habits[k] = REST.into(),
        None => habits.push(REST.into()),
    }
}

/// Whether any of these lines of his calls you something: "Coach", "sir",
/// "ma'am" or your first name.
pub fn addressed(lines: &[&str], coach: &str) -> bool {
    let first = coach.split_whitespace().next().unwrap_or("");
    let first = if first.eq_ignore_ascii_case("coach") { "" } else { first };
    lines.iter().any(|l| {
        l.split(|c: char| !(c.is_alphanumeric() || c == '\'')).any(|x| {
            x == "Coach"
                || x.eq_ignore_ascii_case("sir")
                || x.eq_ignore_ascii_case("ma'am")
                || (!first.is_empty() && x == first)
        })
    })
}

/// How long he talks.
fn length(m: &Makeup, r: f64) -> &'static str {
    let z = Makeup::z;
    let x = 0.5 * z(m.warmth) + 0.4 * z(m.ego) - 0.4 * z(m.temper) + (r - 0.5);
    if x < -0.3 {
        "you're a man of few words: short answers, nothing extra"
    } else if x > 0.35 {
        "you talk freely and at some length when something matters to you"
    } else {
        "you say what you need to and stop"
    }
}

/// A phrase of his own, by his age and what he is, or none.
fn phrase(kind: Kind, m: &Makeup, age: u32, r: f64, pick: f64) -> Option<&'static str> {
    if r < 0.3 {
        return None;
    }
    let young = matches!(kind, Kind::Player | Kind::Recruit | Kind::Transfer | Kind::Prospect) && age < 24;
    let pool: &[&str] = if young {
        &["for real", "straight up", "I'm locked in", "on everything", "no doubt", "that's facts"]
    } else if Makeup::z(m.professionalism) > 0.3 {
        &["bottom line", "the way I see it", "here's the thing", "to be fair to everybody"]
    } else {
        &["look", "I'll tell you what", "at the end of the day", "I'll be honest with you", "here's where I'm at"]
    };
    Some(pool[((pick * pool.len() as f64) as usize).min(pool.len() - 1)])
}

/// The states of the Census South, where "yes sir" is the most at home
/// (talk direction item 21). Claude's pick of the region, proposed, not
/// confirmed.
pub const SOUTH: [&str; 17] =
    ["AL", "AR", "DE", "DC", "FL", "GA", "KY", "LA", "MD", "MS", "NC", "OK", "SC", "TN", "TX", "VA", "WV"];

/// How often a man answers his head coach's ask or order with "yes sir":
/// a player about half of those answers in the South and a third
/// elsewhere, a young coach half as often, a veteran pro rarely (talk
/// direction item 21, agreed by Cain 2026-12-11, sizes proposed, not
/// confirmed). His makeup leans it: a pro more, a proud man less.
pub const YES_SIR_SOUTH: f64 = 0.5;
pub const YES_SIR_ELSEWHERE: f64 = 0.33;
/// A young coach's share of a player's (half as often).
pub const YES_SIR_COACH: f64 = 0.5;
/// Under this age a coach is young. Proposed, not confirmed.
pub const YOUNG_COACH: u32 = 35;
/// A veteran pro's rate, anywhere: rarely.
pub const YES_SIR_VETERAN: f64 = 0.05;

/// His rate of "yes sir" to you on an answer to your ask or order: zero
/// unless you're his head coach (or the head coach he'd play or work for),
/// and zero once the relationship has turned nasty.
pub fn yes_sir_rate(w: &World, him: Them) -> f64 {
    use super::talk::leverage::{self, Respect};
    if super::talk::stakes::your_role(w) != "head coach" {
        return 0.0;
    }
    if !matches!(leverage::respect(w, him), Respect::Deep | Respect::Professional) {
        return 0.0;
    }
    let kind = makeup::kind(w, him);
    let south =
        |state: Option<usize>| state.and_then(|s| w.states.get(s)).is_some_and(|s| SOUTH.contains(&s.code.as_str()));
    let base = |home: bool| if home { YES_SIR_SOUTH } else { YES_SIR_ELSEWHERE };
    let age = age(w, him);
    let rate = match (kind, him) {
        (Kind::Player | Kind::Recruit | Kind::Transfer | Kind::Prospect, Them::Player(id)) => {
            let Some(i) = crate::world::folk::person(w, id) else { return 0.0 };
            let p = &w.people[i];
            let pro_years = p.pro.as_ref().map_or(0, |c| c.seasons.len());
            // A man on another team answers to his own head coach, not you.
            let yours = makeup::team_of(w, i).is_some_and(|t| Some(t) == crate::world::folk::Team::seat(w));
            if kind == Kind::Player && !yours {
                return 0.0;
            }
            if p.stage == crate::world::Stage::Pro && (age >= 26 || pro_years >= 4) {
                YES_SIR_VETERAN
            } else {
                base(south(Some(p.home_state)))
            }
        }
        (Kind::Staff, Them::Coach(c)) | (Kind::OtherCoach, Them::Coach(c))
            if age < YOUNG_COACH && (kind == Kind::Staff || super::coaching::interviewing(w, c)) =>
        {
            YES_SIR_COACH * base(south(w.coaches.get(c).and_then(|x| x.home_state)))
        }
        _ => return 0.0,
    };
    let m = makeup::makeup(w, him);
    let lean = (1.0 + 0.25 * Makeup::z(m.professionalism) - 0.2 * Makeup::z(m.ego)).clamp(0.6, 1.4);
    (rate * lean).clamp(0.0, 0.9)
}

/// Whether he says "yes sir" on this line, his answer to your ask or
/// order: a keyed roll on the talk and the line against his rate, never
/// when his last line called you anything (never two lines running).
pub fn yes_sir(w: &World, him: Them, scene: u32, line: usize, last_addressed: bool) -> bool {
    if last_addressed {
        return false;
    }
    let rate = yes_sir_rate(w, him);
    rate > 0.0
        && crate::world::folk::roll(w, makeup::key(him) ^ 0x7E55_1200, ((scene as u64) << 20) ^ line as u64) < rate
}

/// The habit for a "yes sir" line: it takes the place of the one that
/// says what he calls you, and of `REST`.
pub fn say_yes_sir(habits: &mut Vec<String>, she: bool) {
    let sir = if she { "ma'am" } else { "sir" };
    let h = format!(
        "this line answers the coach's ask or order: you answer it the way players and young coaches answer their head coach, with \"Yes {sir}\" (or \"No {sir}\" if you won't), and no other title or name on this line"
    );
    match habits
        .iter()
        .position(|x| x.starts_with("you call the coach") || x.starts_with("you address the coach") || x == REST)
    {
        Some(k) => habits[k] = h,
        None => habits.push(h),
    }
}
