//! People name the projection (the developer's loop, lane DL1,
//! `docs/design/developer-loop.md`, "DL1: people name the projection").
//!
//! - **Two reads.** Every teller who brings you a kid (his coach's list, a
//!   tip from a coach, a trainer, a 7v7 man or a tipper) reads him two
//!   ways: his film today, as before, and what he'll be: his ceiling (the
//!   overall his ratings reach at today's ceilings, `ceiling`), each with the
//!   same miss by the teller's eye (`miss`: 1.5 + 0.45 × (20 − eye)). The
//!   film read is placed among his class's film, the projection among his
//!   class's ceilings.
//! - **The cut.** A kid goes on a list when either read clears your
//!   level's floor; the claim is the better read's (`folk::tips::two_way`).
//! - **The claim.** When what he'll be claims more than what he is, it's a
//!   projection, and the teller says why from what is true of him (`why`):
//!   he grew this year or is still growing, a frame for more weight, a late
//!   start on the field, a new spot, another sport, a better spot by the
//!   teller's eye, young for his class, a fast learner, a parent who
//!   played. With nothing true to say, he doesn't make the claim.
//! - **His agenda** pushes the projection up the way it pushes the size and
//!   speed he gives (`PUSH` points of ceiling at a full lean).
//! - **His record** (`settle`): every claimed lead's word settles once the
//!   kid's road shows, as a find's does (two college seasons, the pros or
//!   out of football), on the tips' test for its claim at your level. A
//!   find's bloom or bust settles it first. A projection's settling comes
//!   to your desk as your staff's memo, and one that didn't hold costs the
//!   teller with you: his record.
//! - **The lines** are the bank's (`data/lines/ground.txt`,
//!   `ground.project.*`), never one fixed sentence.
//!
//! Every Ground channel that ranks kids by `leads::worth` (a school's
//! weight room, your camp's stations and pit, a coach's practice) reads
//! the better of a kid's two places in his class. At the NFL an area scout
//! notes an unlisted senior when his read of the man at 24 reaches the
//! list's median man at 24 (`pro/scouts.rs`, `at_24`).
//!
//! Every size is the build's pick, proposed, not confirmed.

use crate::body::{body_at, body_now};
use crate::calendar::Date;
use crate::player::{Level as RowLevel, PlayingTime};
use crate::positions::Position;
use crate::same::Same;
use crate::training::sports::Sport;
use crate::world::background::Bloodline;
use crate::world::folk::claims::words::spot;
use crate::world::folk::voice::{Facts, Pen, Speaker};
use crate::world::season::key_normal;
use crate::world::{Person, Stage, World};

use super::people::Who;

/// Points of ceiling a teller's agenda adds at a full lean: about a quarter
/// of a class's spread in ceilings (about 7 points), the share his size and
/// speed are pushed (0.6 in of a 2.6 in spread, 0.08 s of 0.3 s).
pub const PUSH: f64 = 2.0;

/// Keeps a teller's projection miss apart from his film miss.
pub(crate) const SALT: u64 = 0xD1_9E0C;

/// The two reasons a teller gives at most.
pub const REASONS: usize = 2;

/// A grown inch and a half in the year is a growth he talks about; an inch
/// still to come is "still growing"; 15 lb his frame carries and he hasn't
/// put on is "a frame".
pub const GREW: f64 = 1.5;
pub const ROOM: f64 = 1.0;
pub const FRAME_LB: f64 = 15.0;

/// A fast learner through the teller's eye: his aptitude a spread above the
/// middle (about the top sixth).
pub const LEARNS: f64 = 1.0;

/// The miss a teller's read of a kid has, by his eye (1-20): his film
/// read's and his projection's alike.
pub fn miss(eye: f64) -> f64 {
    1.5 + 0.45 * (20.0 - eye).max(0.0)
}

/// What a kid will be, on his film's scale: the overall his ratings reach
/// (`Player::outlook`, which moves as he grows), never under his film. A kicker's is his film: a leg is found at
/// camps, not projected.
pub(crate) fn ceiling(p: &Person, played: &[f64]) -> f64 {
    let film = crate::world::recruiting::film_raw(p, played);
    if p.player.position.kicks() { film } else { p.player.outlook().max(film) }
}

/// Where a read ranks among a class's sorted values, 0-1.
pub(crate) fn rank_in(v: &[f64], read: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.partition_point(|&x| x < read) as f64 / v.len() as f64
}

/// Every part of the bank a teller's projection reads: the two openers and
/// each reason's (`Why::key`).
pub const PARTS: &[&str] = &[
    "ground.project.raw",
    "ground.project.more",
    "ground.project.grew",
    "ground.project.growing",
    "ground.project.frame",
    "ground.project.late_none",
    "ground.project.late_one",
    "ground.project.new_spot",
    "ground.project.sport_track",
    "ground.project.sport_throws",
    "ground.project.sport_basketball",
    "ground.project.sport_wrestling",
    "ground.project.sport_baseball",
    "ground.project.spot",
    "ground.project.young",
    "ground.project.learns",
    "ground.project.blood_nfl",
    "ground.project.blood_college",
];

/// A true reason a kid will be more than he is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    /// He grew this many inches in the year.
    Grew(f64),
    /// He has an inch or more still to grow.
    Growing,
    /// His weight now and what his frame carries grown (lb).
    Frame { now: f64, then: f64 },
    /// Seasons on the field (a starter or in the rotation) of his high
    /// school years so far: 0 or 1.
    Late(u8),
    /// He moved to his spot within the year, from this one.
    NewSpot(Position),
    /// His other sport.
    Sport(Sport),
    /// The spot the teller would play him at.
    Spot(Position),
    /// Young for his class.
    Young,
    /// He learns fast.
    Learns,
    /// A parent who played: in the NFL, or in college.
    Blood { nfl: bool },
}

impl Why {
    /// Its part of the bank: `ground.project.<key>`.
    pub fn key(self) -> &'static str {
        match self {
            Why::Grew(_) => "ground.project.grew",
            Why::Growing => "ground.project.growing",
            Why::Frame { .. } => "ground.project.frame",
            Why::Late(0) => "ground.project.late_none",
            Why::Late(_) => "ground.project.late_one",
            Why::NewSpot(_) => "ground.project.new_spot",
            Why::Sport(Sport::Track) => "ground.project.sport_track",
            Why::Sport(Sport::Throws) => "ground.project.sport_throws",
            Why::Sport(Sport::Basketball) => "ground.project.sport_basketball",
            Why::Sport(Sport::Wrestling) => "ground.project.sport_wrestling",
            Why::Sport(Sport::Baseball) => "ground.project.sport_baseball",
            Why::Spot(_) => "ground.project.spot",
            Why::Young => "ground.project.young",
            Why::Learns => "ground.project.learns",
            Why::Blood { nfl: true } => "ground.project.blood_nfl",
            Why::Blood { nfl: false } => "ground.project.blood_college",
        }
    }
}

/// Inches as people say them: "an inch", "an inch and a half", "two
/// inches", rounded to the half inch.
pub fn inches_words(x: f64) -> String {
    let halves = (x * 2.0).round().max(1.0) as u32;
    let (whole, half) = (halves / 2, halves % 2 == 1);
    let n = |k: u32| match k {
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        _ => "six",
    };
    match (whole, half) {
        (0, _) => "half an inch".into(),
        (1, false) => "an inch".into(),
        (1, true) => "an inch and a half".into(),
        (k, false) => format!("{} inches", n(k)),
        (k, true) => format!("{} and a half inches", n(k)),
    }
}

/// His high school seasons on the field so far (a starter or in the
/// rotation), and his high school seasons.
fn seasons_on_field(p: &Person) -> (u8, u8) {
    let rows = p.player.history.iter().filter(|r| r.level == RowLevel::HS);
    let (mut on, mut all) = (0u8, 0u8);
    for r in rows {
        all = all.saturating_add(1);
        on = on.saturating_add(matches!(r.playing_time, PlayingTime::Starter | PlayingTime::Rotation) as u8);
    }
    (on, all)
}

/// The true reasons a kid will be more than he is, the strongest first, at
/// most `REASONS`: what his teller can see of him (`eye`, 1-20, reads the
/// two that take an eye: a better spot and how fast he learns; `key` is
/// the teller's own, so his read of a kid holds from one call to the
/// next). Nothing a teller couldn't know: his growth, frame, seasons and
/// spots are his records; his other sport is the meets' and box scores';
/// his bloodline is the family's own word.
pub(crate) fn why(w: &World, i: usize, eye: f64, key: u64) -> Vec<Why> {
    let p = &w.people[i];
    // A kid in high school, or one moving up from a junior college or a
    // prep year (lane NR4): the late grower's second chance.
    let kid = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) || super::movers::mover(w, p);
    if !kid || p.player.position.kicks() {
        return Vec::new();
    }
    let id = p.player.id as u64;
    let mut v: Vec<(f64, Why)> = Vec::new();
    // His growth: the year's inches and what's still to come.
    let age = crate::body::age_now(&p.player);
    let now = body_now(&p.player);
    let ago = body_at(&p.player, age - 1.0);
    let grew = now.height - ago.height;
    let room = p.player.body.height - now.height;
    if grew >= GREW {
        v.push(((0.4 + 0.2 * (grew - GREW)).min(0.9), Why::Grew(grew)));
    } else if room >= ROOM {
        v.push(((0.3 + 0.2 * (room - ROOM)).min(0.7), Why::Growing));
    }
    // His frame: the weight it carries grown that he hasn't put on.
    let then = p.player.body.weight;
    if then - now.weight >= FRAME_LB {
        v.push(((0.3 + (then - now.weight - FRAME_LB) / 50.0).min(0.8), Why::Frame { now: now.weight, then }));
    }
    // A late start: one season or none on the field of two or more.
    let (on, all) = seasons_on_field(p);
    if all >= 2 && on <= 1 {
        v.push((0.7 - 0.2 * on as f64, Why::Late(on)));
    }
    // New to his spot within the year.
    let moves = &p.player.position_history;
    if moves.len() >= 2 {
        let ((moved, to), (_, from)) = (moves[moves.len() - 1], moves[moves.len() - 2]);
        if to == p.player.position && from != to && moved + 1 >= p.player.age {
            v.push((0.45, Why::NewSpot(from)));
        }
    }
    // Another sport: length and feet (track, basketball), leverage and
    // power (wrestling, the throws), hands and hips (baseball).
    // The one that says most, his winter's first.
    let worth = |s: Sport| match s {
        Sport::Track | Sport::Basketball => 0.5,
        Sport::Wrestling | Sport::Throws => 0.4,
        Sport::Baseball => 0.3,
    };
    if let Some(s) = p.sports.all().reduce(|a, b| if worth(b) > worth(a) { b } else { a }) {
        v.push((worth(s), Why::Sport(s)));
    }
    // A better spot, by his eye (a coach's placing eye, `athlete::Eye`).
    let look = crate::athlete::Eye::coach(eye).staff((key as u32) ^ 0xD1);
    if let Some(to) = crate::athlete::better_position(&p.player, look, 0.05) {
        v.push((0.55, Why::Spot(to)));
    }
    // Young for his class: under 17 1/4 on 1 September of his senior year.
    if p.born != crate::calendar::born::UNKNOWN {
        let age = (Date::ymd(p.class_of - 1, 9, 1).0 - p.born.0) as f64 / 365.25;
        if age < 17.25 {
            v.push((0.35, Why::Young));
        }
    }
    // How fast he learns, through his eye (the miss a first read of a
    // hidden trait has, `scenes::eye::read_miss`). In an open career nobody
    // learns faster by nature.
    let t = &p.player.personality.traits;
    if t.aptitude != 0 && p.player.learning.is_none() {
        let read = t.aptitude_z() + super::scenes::eye::read_miss(eye) * key_normal(key ^ 0xA97, id);
        if read >= LEARNS {
            v.push((0.4, Why::Learns));
        }
    }
    match p.family.bloodline {
        Bloodline::NflPlayer => v.push((0.45, Why::Blood { nfl: true })),
        Bloodline::CollegePlayer => v.push((0.3, Why::Blood { nfl: false })),
        Bloodline::None => {}
    }
    v.sort_by(|a, b| b.0.same_cmp(&a.0));
    v.into_iter().take(REASONS).map(|x| x.1).collect()
}

/// A teller's own key: his reads of a kid hold from one call to the next.
pub(crate) fn teller_key(who: Option<Who>, tipper: u64) -> u64 {
    match who {
        Some(Who::Coach(c)) => super::key(&[0xD1, 1, c as u64]),
        Some(Who::Trainer(f)) => super::key(&[0xD1, 2, f as u64]),
        Some(Who::SevenOnSeven(f)) => super::key(&[0xD1, 3, f as u64]),
        Some(Who::Counselor(h)) => super::key(&[0xD1, 4, h as u64]),
        Some(Who::Family(k)) => super::key(&[0xD1, 5, k as u64]),
        Some(Who::Prep(k)) => super::key(&[0xD1, 6, k as u64]),
        None => super::key(&[0xD1, 7, tipper]),
        Some(Who::Player(id)) => super::key(&[0xD1, 8, id as u64]),
    }
}

/// A teller's voice for the bank: a coach's own, your player's own (lane
/// NR5), anyone else's by his kind.
pub(crate) fn speaker(w: &World, who: Option<Who>, salt: u64) -> Speaker {
    if let Some(Who::Player(id)) = who
        && let Some(i) = crate::world::folk::person(w, id)
    {
        return Speaker::player(w, i);
    }
    match who {
        Some(Who::Coach(c)) if (c as usize) < w.coaches.len() => Speaker::coach(w, c as usize),
        _ => {
            let tag = match who {
                Some(Who::Trainer(_)) => "trainer",
                Some(Who::SevenOnSeven(_)) => "camp",
                Some(Who::Family(_)) => "parent",
                Some(Who::Counselor(_)) => "counselor",
                Some(Who::Prep(_)) => "prep",
                _ => "tipper",
            };
            Speaker { key: super::key(&[0xD1_5EA4, salt]), tags: vec![tag] }
        }
    }
}

/// The fallback for a part the bank has no version of for this speaker.
fn fallback(k: Why) -> String {
    match k {
        Why::Grew(g) => format!("He grew {} this year.", inches_words(g)),
        Why::Growing => "He's still growing.".into(),
        Why::Frame { now, then } => {
            format!("He's {} now, and his frame will carry {}.", (now / 5.0).round() * 5.0, (then / 5.0).round() * 5.0)
        }
        Why::Late(0) => "He's barely been on the field.".into(),
        Why::Late(_) => "He's only had one season on the field.".into(),
        Why::NewSpot(from) => format!("He only moved over from {} this year.", spot(from)),
        Why::Sport(s) => format!("He {} too.", s.does()),
        Why::Spot(to) => format!("He's a {} if you ask me.", spot(to)),
        Why::Young => "He's young for his class.".into(),
        Why::Learns => "He learns fast.".into(),
        Why::Blood { nfl: true } => "His dad played in the league.".into(),
        Why::Blood { nfl: false } => "His dad played in college.".into(),
    }
}

/// What a teller says about the kid's projection, in his own voice: how
/// he plays today (raw, or good with more to come) and his reasons, from
/// the bank. `his` is true when the teller is the kid's own coach (he
/// says "for us").
pub(crate) fn words(w: &mut World, i: usize, why: &[Why], raw: bool, who: &Speaker, his: bool, seed: u64) -> String {
    let (pos, school) = {
        let p = &w.people[i];
        (p.player.position, w.school_name(p.hs).to_string())
    };
    let mut f = Facts::new()
        .with("pos", spot(pos))
        .with("where", if his { "for us".to_string() } else { format!("at {school}") });
    for &k in why {
        match k {
            Why::Grew(g) => f.set("grew", inches_words(g)),
            Why::Frame { now, then } => {
                f.set("now", format!("{}", (now / 5.0).round() * 5.0));
                f.set("then", format!("{}", (then / 5.0).round() * 5.0))
            }
            Why::NewSpot(from) => f.set("from", spot(from)),
            Why::Spot(to) => f.set("spot", spot(to)),
            _ => &mut f,
        };
    }
    let mut pen = Pen::take(w, seed);
    let open = if raw { "ground.project.raw" } else { "ground.project.more" };
    let mut out = vec![pen.part(open, who, &f).unwrap_or_else(|| {
        if raw { "He's raw right now.".to_string() } else { "He's good now, and he's not close to done.".to_string() }
    })];
    for &k in why {
        out.push(pen.part(k.key(), who, &f).unwrap_or_else(|| fallback(k)));
    }
    pen.put(w);
    out.join(" ")
}

/// The road a kid's lead settles on (the tips' test, `folk::tips::settle`):
/// None while it hasn't shown (two college seasons, the pros, or out of
/// football), else whether the claim held at your level.
fn held(w: &World, i: usize, claim: u8, level: u8, old: bool) -> Option<bool> {
    let p = &w.people[i];
    let pro = p.pro.is_some() || p.stage == Stage::Pro;
    // A man away on a mission or a military term hasn't shown his road.
    let shown = pro
        || p.college_seasons >= 2
        || !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::College | Stage::Away);
    if !shown && !old {
        return None;
    }
    let lvl = p.college.map_or(0, |c| crate::world::folk::tips::rank(w.programs[c].division));
    Some(match claim {
        0 => p.college.is_some() || pro,
        1 => pro || (p.college_snaps >= 150 && lvl >= level),
        _ => pro || (p.college_snaps >= 400 && lvl >= level),
    })
}

/// Where a kid's road has him, in words (the settling memo).
fn road_words(w: &World, i: usize) -> String {
    let p = &w.people[i];
    if let Some((_, round, _, _)) = p.pro.as_ref().and_then(|x| x.draft) {
        return format!("drafted in round {round}");
    }
    if p.pro.is_some() || p.stage == Stage::Pro {
        return "in the pros".into();
    }
    match p.college {
        Some(c) => {
            let seasons = p.college_seasons;
            format!(
                "at {}, {} snaps in {} {}",
                w.program_name(c),
                p.college_snaps,
                seasons,
                if seasons == 1 { "season" } else { "seasons" }
            )
        }
        None => "out of football".into(),
    }
}

/// A lead six years old settles as missed (the tips' rule).
const OLD_DAYS: i32 = 6 * 365;

/// September 1: each claimed lead whose teller is a person on your ground
/// and whose word hasn't settled settles once the kid's road shows, on the
/// tips' test for its claim at your level (a kid who became your find
/// settles by his bloom or bust instead, `finds`). A projection's settling
/// comes to your desk as your staff's memo.
pub(crate) fn settle(w: &mut World, prog: usize, d: Date) {
    if !(d.parts().1 == 9 && d.parts().2 == 1) {
        return;
    }
    let level = crate::world::folk::tips::rank(w.programs[prog].division);
    let mut done: Vec<(u32, bool, bool)> = Vec::new();
    for l in &w.ground.leads {
        if l.word.is_some() || l.from.is_none() || l.since > d || w.ground.finds.iter().any(|f| f.kid == l.kid) {
            continue;
        }
        let Some(c) = l.claim else { continue };
        let old = l.since.add(OLD_DAYS) <= d;
        let r = match crate::world::scouting::place(w, l.kid) {
            Some(i) => held(w, i, c, level, old),
            None => Some(false),
        };
        if let Some(h) = r {
            done.push((l.kid, h, l.projected));
        }
    }
    for (kid, h, projected) in done {
        let Some(who) = super::leads::settle(w, kid, h) else { continue };
        if !projected {
            continue;
        }
        let Some(i) = crate::world::scouting::place(w, kid) else { continue };
        let name = w.people[i].name.clone();
        let teller = super::people::name(w, who);
        let road = road_words(w, i);
        let record = super::leads::record_words(w, who);
        let (subject, first) = if h {
            (format!("{teller} was right about {name}"), format!("{name} is {road}: the player {teller} said he'd be."))
        } else {
            (
                format!("{name} wasn't what {teller} said"),
                format!("{name} is {road}: not the player {teller} said he'd be."),
            )
        };
        super::standing::post_memo(w, who, d, subject, vec![first, format!("{teller}'s word with you: {record}.")], 1);
    }
}
