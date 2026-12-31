//! How long he'll last, as people around him see it (`crate::lasting` holds
//! the truth): his build and his injuries anyone can see, his habits those
//! who are with him every day, and the body he was born with only his
//! doctors, never surely and better the older he gets. Never a number.

use crate::attributes::Attr;
use crate::lasting;
use crate::positions::Position;
use crate::rng::clamp;
use crate::world::people::{Who, support_of};
use crate::world::season::key_normal;
use crate::world::{Person, Stage, World};

/// The spread of the years men are born with (`lasting::born`).
const BORN_SPREAD: f64 = 1.0;

/// How the usual grown pro looks after himself, for a man who isn't one yet,
/// in the spreads of `lasting::habits`: 0.75 in a standard career and 1.95 in
/// an Open development one, where only men who work get that far (national
/// classes at 26 and up).
pub(super) fn college_habits(p: &crate::player::Player) -> f64 {
    if p.learning.is_some() { 1.95 } else { 0.75 }
}

/// One sign and who sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub who: &'static str,
    pub text: String,
    /// 1 for a sign he lasts longer, -1 for sooner, 0 for neither.
    pub way: i8,
}

/// What they add up to.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub words: String,
    pub way: i8,
    pub signs: Vec<Sign>,
}

fn way(years: f64, from: f64) -> i8 {
    i8::from(years >= from) - i8::from(years <= -from)
}

pub fn men(pos: Position) -> &'static str {
    match pos {
        Position::QB => "quarterbacks",
        Position::RB => "backs",
        Position::WR => "receivers",
        Position::TE => "tight ends",
        Position::OT => "tackles",
        Position::IOL => "guards and centers",
        Position::EDGE => "edge rushers",
        Position::DT => "defensive tackles",
        Position::LB => "linebackers",
        Position::CB => "corners",
        Position::S => "safeties",
        Position::K => "kickers",
        Position::P => "punters",
        Position::LS => "long snappers",
    }
}

/// His build, for anyone who knows the league: nothing unless it stands out.
pub fn build_sign(p: &Person) -> Option<Sign> {
    let pos = p.player.position;
    let y = lasting::build(&p.player);
    let text = match way(y, 0.4) {
        1 => format!("Light for his job, and light {} tend to last longer.", men(pos)),
        -1 => format!("Heavy for his job, and heavy {} tend to go sooner.", men(pos)),
        _ => return None,
    };
    Some(Sign { who: "His build", text, way: way(y, 0.4) })
}

/// The seasons he has lost to injury since high school, on every club's record.
pub fn injury_sign(p: &Person) -> Sign {
    let (text, way) = match lasting::lost_seasons(&p.player) {
        0 => ("Has not lost a season to injury since high school.".to_string(), 0),
        1 => (
            "Lost one season to injury since high school. Each takes something off a man's last seasons.".to_string(),
            -1,
        ),
        n => (
            format!("Lost {n} seasons to injury since high school. Each takes something off a man's last seasons."),
            -1,
        ),
    };
    Sign { who: "His record", text, way }
}

/// How he looks after himself, from a read of his habits in spreads beside
/// the usual man's.
pub fn habit_sign(who: &'static str, habits: f64) -> Option<Sign> {
    let text = match way(habits, 0.8) {
        1 => "Looks after himself like few do: sleep, food, treatment, extra work. Bodies like that hold up.",
        -1 => "Doesn't look after himself: skips treatment, eats what he likes. It catches up with a man.",
        _ => return None,
    };
    Some(Sign { who, text: text.into(), way: way(habits, 0.8) })
}

/// What a team's doctors make of the body he was born with, in years, and
/// how sure of it they can be: their misread of him lasts, a little less of
/// it the older he gets, since a body shows what it is made of late.
fn doctors(w: &World, who: Who, p: &Person) -> f64 {
    let rating = match support_of(w, who).medical.rating {
        0 => 10.0,
        r => f64::from(r),
    };
    let age = f64::from(p.player.age);
    let misread = clamp(1.3 - 0.09 * (age - 22.0), 0.6, 1.3) * super::file::sharp(rating);
    let key = match who {
        Who::Prog(k) => k as u64,
        Who::Club(t) => 1 << 32 | t as u64,
    };
    let seen =
        lasting::born(&p.player) + misread * key_normal(w.options.seed as u64 ^ 0x1A57 ^ key << 8, p.player.id.into());
    let (v, e) = (BORN_SPREAD * BORN_SPREAD, misread * misread);
    seen * v / (v + e)
}

/// The age he shows when the usual man at his position starts to fade: a
/// quarterback's throws, everyone else's quickness.
pub fn usual_age(pos: Position, open: bool) -> u32 {
    let key = if pos == Position::QB { Attr::MediumAccuracy } else { Attr::Speed };
    (22..45).find(|&a| crate::development::declines(pos, 0.0, key, f64::from(a), open)).unwrap_or(45)
}

/// The read of a man past high school on your team, or of any pro. None for
/// anyone else: a prospect's signs are in his file's medical notes.
pub fn read(w: &World, i: usize) -> Option<Read> {
    let p = &w.people[i];
    let mine = crate::world::chemistry::yours(w, p);
    let who = match p.stage {
        Stage::Pro => p.pro.as_ref().and_then(|c| c.team).map(Who::Club),
        Stage::College if mine => p.college.map(Who::Prog),
        _ => return None,
    };
    let pos = p.player.position;
    let mut signs = Vec::new();
    let mut years = lasting::build(&p.player) + lasting::injuries(&p.player);
    if mine && let Some(who) = who {
        let body = doctors(w, who, p);
        years += body;
        let text = match way(body, 0.5) {
            1 => "His joints and tendons look like a younger man's.",
            -1 => "His joints show more years than he has.",
            _ => "Nothing in his exams stands out for his age.",
        };
        signs.push(Sign { who: "Your doctors", text: text.into(), way: way(body, 0.5) });
        // A pro's habits have years behind them; a college man's are what he
        // does now.
        let habits = match p.player.game.cared {
            Some(_) => lasting::care(&p.player) / lasting::CARE,
            None => lasting::habits(&p.player) - college_habits(&p.player),
        };
        years += lasting::CARE * habits;
        signs.extend(habit_sign("Your strength coach", habits));
    }
    signs.push(injury_sign(p));
    signs.extend(build_sign(p));
    if !mine {
        signs.push(Sign {
            who: "Your doctors",
            text: "They haven't had him in, so how his body is made is a guess.".into(),
            way: 0,
        });
    }
    let men = men(pos);
    let words = match (way(years, 1.4), way(years, 0.6)) {
        (1, _) => format!("Built to last: he should hold up years longer than most {men}."),
        (-1, _) => format!("He could go early, well before most {men}."),
        (_, 1) => format!("He should last a little longer than most {men}."),
        (_, -1) => format!("He may go a little sooner than most {men}."),
        _ => format!("About as long as most {men}."),
    };
    Some(Read { words, way: way(years, 0.6), signs })
}
