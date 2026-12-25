//! Press conferences and the reporters (people topic 9; final build lane 6).
//! Your availabilities follow each level's habits: the introductory press
//! conference, a Monday availability and a postgame podium in college, three
//! availabilities a week (Monday, Wednesday, Friday) and the postgame podium
//! in the NFL (the NFL's media policy: the head coach talks at least three
//! days each practice week and after every game, and a coach who skips is
//! fined), the local paper's call in high school. Reporters ask
//! from the facts of the week: last game, the quarterback battle, injuries,
//! the rival, the hot seat, a player in trouble. You answer with the moves
//! and tones of a talk: deflect, praise, take the blame, criticize a player
//! (public words count double), fire back, give a little or a lot about an
//! injury, or hand the opponent bulletin-board material. Reporters you treat
//! well get more and treat you softer; ones you freeze out dig, and a
//! reporter with sources inside the building prints what he hears.
//!
//! Sizes are Claude's picks (proposed, not confirmed).

use super::cast::{self, Cast, Role};
use super::claims::{self, Point};
use super::persona::talk::leverage::press as hand;
use super::scene::{self, Kind, Pick, Scene, Who};
use super::talks::{self, PromiseKind, PromiseTo, Reason};
use super::voice::{Facts, Speaker};
use super::{Team, facts, player_link};
use crate::calendar::{Date, Level, Loudness, Weekday};
use crate::player::{PlayingTime, Trait};
use crate::world::World;

/// The questions a press conference can bring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Q {
    Vision = 1,
    OldCoach,
    Battle,
    LastGame,
    Injury,
    Rival,
    HotSeat,
    Trouble,
    Recruiting,
    Player,
    /// A story you are in (update 2): its id is in the scene's `f[2]`.
    Story,
    /// A second story: its id in `f[3]`.
    Story2,
}

impl Q {
    fn from(v: u8) -> Option<Q> {
        Some(match v {
            1 => Q::Vision,
            2 => Q::OldCoach,
            3 => Q::Battle,
            4 => Q::LastGame,
            5 => Q::Injury,
            6 => Q::Rival,
            7 => Q::HotSeat,
            8 => Q::Trouble,
            9 => Q::Recruiting,
            10 => Q::Player,
            11 => Q::Story,
            12 => Q::Story2,
            _ => return None,
        })
    }
    fn key(self) -> &'static str {
        match self {
            Q::Vision => "vision",
            Q::OldCoach => "oldcoach",
            Q::Battle => "battle",
            Q::LastGame => "lastgame",
            Q::Injury => "injury",
            Q::Rival => "rival",
            Q::HotSeat => "hotseat",
            Q::Trouble => "trouble",
            Q::Recruiting => "recruiting",
            Q::Player => "player",
            Q::Story | Q::Story2 => "story",
        }
    }
}

/// Packs up to four questions into a scene's `a`.
fn pack(qs: &[Q]) -> u64 {
    qs.iter().take(4).enumerate().fold(0u64, |a, (k, q)| a | (*q as u64) << (8 * k))
}

fn question(s: &Scene, k: u8) -> Option<Q> {
    Q::from(((s.a >> (8 * k as u64)) & 0xFF) as u8)
}

/// The reporters on the beat, best known first.
fn reporters(w: &World, team: Team) -> Vec<Cast> {
    cast::all(w, team, Role::Reporter)
}

/// A key player for the questions: the quarterback, or the best starter.
fn key_player(w: &World, team: Team) -> Option<usize> {
    let r = team.roster(w);
    r.iter()
        .copied()
        .filter(|&i| {
            w.people[i].last_role == Some(PlayingTime::Starter)
                && w.people[i].player.position == crate::positions::Position::QB
        })
        .max_by(|&a, &b| w.people[a].player.overall().total_cmp(&w.people[b].player.overall()))
        .or_else(|| {
            r.iter()
                .copied()
                .max_by(|&a, &b| super::takeover::standing(w, a).total_cmp(&super::takeover::standing(w, b)))
        })
}

/// A quarterback battle: two at the top within a couple of points.
fn battle(w: &World, team: Team) -> Option<(usize, usize)> {
    let mut qbs: Vec<usize> =
        team.roster(w).into_iter().filter(|&i| w.people[i].player.position == crate::positions::Position::QB).collect();
    qbs.sort_by(|&a, &b| w.people[b].player.overall().total_cmp(&w.people[a].player.overall()));
    match qbs.as_slice() {
        [a, b, ..] if (w.people[*a].player.overall() - w.people[*b].player.overall()).abs() < 2.5 => Some((*a, *b)),
        _ => None,
    }
}

/// What the reporters will ask this time, from the week's facts, and the
/// stories you are in that they ask about (update 2).
fn questions(w: &World, team: Team, occasion: i64) -> (Vec<Q>, Vec<u32>) {
    let mut v = week_questions(w, team, occasion);
    if occasion == 0 {
        return (v, Vec::new());
    }
    use crate::world::storylines::{Family, moves};
    let ids = moves::press_stories(w, crate::world::storylines::team_key(team));
    // A story question replaces the week's own question on the same thing.
    for &id in &ids {
        match moves::press_family(w, id) {
            Some(Family::Seat) => v.retain(|q| *q != Q::HotSeat),
            Some(Family::Battle) => v.retain(|q| *q != Q::Battle),
            Some(Family::OffField) => v.retain(|q| *q != Q::Trouble),
            Some(Family::Rivalry) => v.retain(|q| *q != Q::Rival),
            _ => {}
        }
    }
    // The last game first, then the stories, then the rest.
    let at = usize::from(v.first() == Some(&Q::LastGame));
    for (k, _) in ids.iter().enumerate().rev() {
        v.insert(at.min(v.len()), if k == 0 { Q::Story } else { Q::Story2 });
    }
    v.truncate(4);
    let kept: Vec<u32> = ids.into_iter().take(2).collect();
    (v, kept)
}

/// Reporters ask about a case opened fewer than this many days ago.
pub const TROUBLE_NEW_DAYS: i32 = 21;

/// And about an arrest or court case whose next step (the charge, the
/// court date, the ruling) is this many days away or fewer, so a case is
/// asked about again as it comes back into the news. Cain's yes,
/// 2026-11-13.
pub const TROUBLE_NEXT_STEP_DAYS: i32 = 7;

/// The man in trouble: a case opened in the last three weeks, or an arrest
/// or court case with its next step a week or less away.
pub(crate) fn in_trouble(w: &World, team: Team) -> Option<usize> {
    let ids: Vec<u32> = team.roster(w).iter().map(|&i| w.people[i].player.id).collect();
    let c = w.folk.courts.open.iter().find(|c| ids.contains(&c.id) && asked_about(c, w.today))?;
    super::person(w, c.id)
}

/// Whether reporters ask about a case today (`in_trouble`).
fn asked_about(c: &super::courts::Case, today: Date) -> bool {
    use super::courts::Step;
    c.opened.days_to(today) < TROUBLE_NEW_DAYS
        || (matches!(c.step, Step::Arrest | Step::Charged | Step::Court)
            && today.days_to(c.next) <= TROUBLE_NEXT_STEP_DAYS)
}

/// The talking point behind a trouble question (talk facts item 13): the
/// case he is in, with its charge, the day and the step it has reached
/// (`arrest`, `charged`, `court`), read from the fact sheet. A case the
/// courts are not handling (an appeal, a grievance) has none.
fn case_of(sheet: &claims::Sheet) -> Option<Point> {
    sheet.get(claims::Kind::Arrest).filter(|p| p.get("charge").is_some()).cloned()
}

/// A starter who is out hurt.
fn hurt_starter(w: &World, team: Team) -> Option<usize> {
    team.roster(w).into_iter().find(|&i| {
        w.people[i].last_role == Some(PlayingTime::Starter) && w.people[i].pro.as_ref().is_some_and(|c| c.out_weeks > 0)
    })
}

/// The man a question is about: each question its own, the way reporters
/// ask about each man by name (minor bug 90).
fn subject(w: &World, team: Team, q: Q) -> Option<usize> {
    match q {
        Q::Trouble => in_trouble(w, team),
        Q::Injury => hurt_starter(w, team),
        Q::Battle => battle(w, team).map(|x| x.0),
        Q::LastGame | Q::Player => key_player(w, team),
        _ => None,
    }
}

fn week_questions(w: &World, team: Team, occasion: i64) -> Vec<Q> {
    let mut v = Vec::new();
    if occasion == 0 {
        v.push(Q::Vision);
        if w.folk.takeover.as_ref().is_some_and(|t| t.old_coach.is_some()) {
            v.push(Q::OldCoach);
        }
        if battle(w, team).is_some() {
            v.push(Q::Battle);
        } else if team.level() == Level::College {
            v.push(Q::Recruiting);
        }
        return v;
    }
    // Only a game from the last week is asked about (talk facts item 30).
    if facts::fresh_game(w, team).is_some() {
        v.push(Q::LastGame);
    }
    if in_trouble(w, team).is_some() {
        v.push(Q::Trouble);
    }
    // Only a job people talk about: the boss's seat is hot in public, or
    // your last season left you in heat (`staff::hot_seat`).
    let in_question = |c: usize| crate::world::staff::hot_seat::on(w, c) || crate::world::staff::hot_seat::talked(w, c);
    if w.career.as_ref().is_some_and(|c| in_question(c.coach)) {
        v.push(Q::HotSeat);
    }
    let next = facts::team_games(w, team).into_iter().find(|g| g.0 >= w.today);
    if let (Some(n), Some((r, ..))) = (next, facts::rival(w, team))
        && n.1 == r
    {
        v.push(Q::Rival);
    }
    if battle(w, team).is_some() && v.len() < 3 {
        v.push(Q::Battle);
    }
    if hurt_starter(w, team).is_some() && v.len() < 3 {
        v.push(Q::Injury);
    }
    if v.len() < 3 && key_player(w, team).is_some() {
        v.push(Q::Player);
    }
    v.truncate(3);
    v
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    let occasion = if s.kind == Kind::PressIntro { 0 } else { s.c };
    let (qs, stories) = questions(w, team, occasion);
    s.a = pack(&qs);
    for (k, id) in stories.iter().enumerate() {
        s.f[2 + k] = *id as f32;
    }
    s.c = occasion;
    let rs = reporters(w, team);
    for r in rs.iter().take(3) {
        s.who.push(Who::Cast(r.r.token()));
    }
    let room = match (team.level(), occasion) {
        (Level::HighSchool, _) => "The reporter from the local paper has a notebook and twenty minutes.".to_string(),
        (_, 0) => format!(
            "The room is full: the beat writers, the TV crews, the boosters along the back wall{}.",
            if team.level() == Level::College { ", the band's fight song still echoing from the lobby" } else { "" }
        ),
        (_, 2) => "Fifteen minutes after the final whistle. The cameras are already on.".to_string(),
        _ => format!(
            "The {} availability: the regulars, coffee, the same seats as always.",
            match s.date.weekday() {
                d @ (Weekday::Wed | Weekday::Fri) => d.name(),
                _ => Weekday::Mon.name(),
            }
        ),
    };
    s.narrate(room);
    if qs.is_empty() {
        s.narrate("Nobody has much to ask. You take a couple of soft ones and it's over.");
        s.end();
        return;
    }
    ask_next(w, s, team, 0);
}

/// A reporter as the scene names him: his name and his outlet.
fn reporter_name(r: Option<&Cast>) -> String {
    r.map_or_else(
        || "A reporter".to_string(),
        |c| match &c.reporter {
            Some(info) => format!("{}, {}", c.name, info.outlet),
            None => c.name.clone(),
        },
    )
}

/// The reporter who asks question k.
fn asker(w: &World, team: Team, k: u8) -> Option<Cast> {
    let rs = reporters(w, team);
    if rs.is_empty() {
        return None;
    }
    Some(rs[k as usize % rs.len()].clone())
}

fn ask_next(w: &mut World, s: &mut Scene, team: Team, k: u8) {
    let Some(q) = question(s, k) else {
        wrap(w, s, team);
        return;
    };
    let r = asker(w, team, k);
    let mut f = super::takeover::base_facts(w, team);
    // This question's own man, kept for its answer.
    let sub = subject(w, team, q);
    s.b = sub.map_or(0, |i| w.people[i].player.id as u64);
    if let Some(i) = sub {
        f.set("player", w.people[i].name.clone());
    }
    // A trouble or an injury question reads the man's sheet (talk facts item
    // 13): the charge and the step he has reached, the injury and the weeks.
    let sheet = sub.filter(|_| matches!(q, Q::Trouble | Q::Injury)).map(|i| claims::player(w, i));
    let case = sheet.as_ref().filter(|_| q == Q::Trouble).and_then(case_of);
    if let Some(c) = &case {
        c.fill(&mut f);
    }
    // A line that names the score, the opponent or the result gets them only
    // while the game is fresh; with none, such lines are skipped (talk facts
    // item 30), so no question dates a game from months ago.
    if let Some((won, us, them, opp)) = facts::fresh_game(w, team) {
        // Said the way a score is said: the winner's number first.
        f.set("score", format!("{}-{}", us.max(them), us.min(them)));
        f.set("opp", opp.name(w));
        f.set("result", if won { "win" } else { "loss" });
    }
    let (wn, l) = facts::record_now(w, team);
    f.set("record", format!("{wn}-{l}"));
    // The battle's two men, for the answers that name them.
    let fight = if q == Q::Battle { battle(w, team) } else { None };
    if let Some((a, b)) = fight {
        f.set("starter", w.people[a].name.clone());
        f.set("other", w.people[b].name.clone());
    }
    let story = story_of(s, q);
    // Your answers in the words of the question asked: each question is
    // asked from an angle of its topic with your words for each pick
    // (`press.a.*`, `data/lines/press_angles.txt` and `asked.txt`); the
    // topic's own questions keep its own words, which answer them.
    let mut said: Vec<(&str, String)> = Vec::new();
    let text = if let Some(id) = story {
        crate::world::storylines::moves::press_question(w, id)
    } else {
        let spk = r.as_ref().map_or_else(Speaker::default, |c| Speaker::cast(w, c));
        let you = Speaker::you(w);
        let mut pen = scene::pen(w, s, 10 + k as u64);
        // The step he has reached picks the reporter's words; a step with
        // no lines yet falls back to the plain question.
        let mut line = String::new();
        if let Some(step) = case.as_ref().and_then(|c| c.check("step")) {
            line = pen.line(&[&format!("press.q.trouble.{step}")], &spk, &f);
        }
        if line.is_empty() {
            let answers = format!("press.a.{}", q.key());
            if let Some((l, angle)) = pen.ask(&format!("press.q.{}", q.key()), &answers, &spk, &f) {
                line = l;
                for p in picks_of(q) {
                    if let Some(x) = pen.answer(&answers, angle.as_deref(), p, &you, &f) {
                        said.push((p, x));
                    }
                }
            }
        }
        pen.put(w);
        if line.is_empty() { q_fallback(w, q, &f, team) } else { line }
    };
    // A pick's words: the angle's, else the topic's own.
    let own = |p: &str| said.iter().find(|x| x.0 == p).map(|x| x.1.clone());
    let said = |p: &str, plain: &str| own(p).map_or_else(|| plain.to_string(), |x| format!("\"{x}\""));
    // A pick the code builds from the world: its own sentence, then the
    // angle's words after it.
    let then = |p: &str, lead: &str, plain: &str| match own(p) {
        Some(x) => format!("\"{lead} {x}\""),
        None if plain.is_empty() => format!("\"{lead}\""),
        None => format!("\"{lead} {plain}\""),
    };
    let name = reporter_name(r.as_ref());
    // Where he stands with you (leverage lane LV8): his hand under his
    // question when it isn't even, and whether he has a story with or
    // without you.
    let stands = r.as_ref().and_then(|c| hand::tell(w, s, c));
    let anyway = story.is_some() && r.as_ref().is_some_and(|c| hand::has_it_anyway(w, s, c));
    // The one asking is the one across from you: the room's other
    // reporters stay in it.
    if let Some(c) = &r {
        let tok = c.r.token();
        s.who.retain(|x| !matches!(x, Who::Cast(t) if *t == tok));
        s.who.insert(0, Who::Cast(tok));
    }
    let tell = r.as_ref().and_then(|c| c.reporter.as_ref().map(|info| (c.she, info))).map(|(she, info)| {
        let p = crate::world::pronoun::Pro::of_she(she);
        if info.lean < -0.3 {
            format!("{}'s been hard on you in print.", p.he_cap())
        } else if info.leaks {
            format!("{} knows more than {}'s asking.", p.he_cap(), p.he())
        } else {
            "A fair question.".to_string()
        }
    });
    let tell = match (tell, stands) {
        (Some(t), Some(x)) => Some(format!("{t} {x}")),
        (t, x) => t.or(x),
    };
    s.them(&name, text, tell);
    let base = 100 * (k as u32 + 1);
    match q {
        Q::Story | Q::Story2 => {
            if let Some(id) = story {
                let he = crate::world::pronoun::Pro::of_she(r.as_ref().is_some_and(|c| c.she)).he_cap();
                for (j, o) in crate::world::storylines::moves::press_menu(w, id).into_iter().enumerate() {
                    let hint = if anyway && o.mv == crate::world::storylines::moves::Move::Quiet {
                        format!("{} {he} has it with or without you: a no-comment won't cool it.", o.hint)
                    } else {
                        o.hint
                    };
                    s.pick(base + j as u32, o.label, o.mv.name(), o.mv.tone(), &hint);
                }
            }
        }
        Q::Vision => {
            s.pick(
                base,
                said("0", "\"We're here to win championships. Not someday. Now.\""),
                "Promise",
                "fiery",
                "The room loves it. The bar you'll be judged by goes up.",
            );
            s.pick(
                base + 1,
                said("1", "\"It's a process. We'll build it the right way.\""),
                "Tell it straight",
                "calm",
                "Lowers what people expect of your first year.",
            );
            s.pick(
                base + 2,
                said("2", "\"I want a team this town is proud of, on and off the field.\""),
                "Praise",
                "warm",
                "Safe and warm; your boss likes it.",
            );
        }
        Q::OldCoach => {
            s.pick(
                base,
                said("0", "\"He built a lot here. I'm grateful for what he left.\""),
                "Praise",
                "warm",
                "His people warm to you.",
            );
            s.pick(
                base + 1,
                said("1", "\"That's the past. I'm here to talk about what's next.\""),
                "Deflect",
                "calm",
                "Clean break; his loyalists notice.",
            );
        }
        Q::Battle => {
            if let Some((a, b)) = fight {
                s.pick(
                    base,
                    said("0", &format!("\"{} is our starter.\"", w.people[a].name)),
                    "Promise",
                    "firm",
                    "A public promise: break it and it costs double.",
                );
                s.pick(
                    base + 1,
                    said("1", &format!("\"It's open. {} and {} will compete.\"", w.people[a].name, w.people[b].name)),
                    "Challenge",
                    "calm",
                    "Competitors lift; nobody's promised anything.",
                );
                s.pick(
                    base + 2,
                    said("2", "\"I'm not going to get into the depth chart.\""),
                    "Deflect",
                    "calm",
                    "Gives the writers nothing.",
                );
            }
        }
        Q::LastGame => {
            let won = facts::last_game(w, team).is_some_and(|x| x.0);
            if won {
                s.pick(
                    base,
                    said("w0", "\"That's on the players. They earned it.\""),
                    "Praise",
                    "warm",
                    "The room hears you give them the credit.",
                );
                s.pick(
                    base + 1,
                    said("w1", "\"We left a lot out there. We can play better.\""),
                    "Challenge",
                    "firm",
                    "Keeps them hungry; some feel the win is never enough.",
                );
            } else {
                s.pick(
                    base,
                    said("l0", "\"That's on me. I have to coach better.\""),
                    "Take the blame",
                    "calm",
                    "Players respect it; your boss reads it either way.",
                );
                s.pick(base + 1, said("l1", "\"We didn't execute. Simple as that.\""), "Deflect", "calm", "Neutral.");
                if let Some(i) = sub {
                    s.pick(
                        base + 2,
                        said("l2", &format!("\"{} has to play better. Period.\"", w.people[i].name)),
                        "Criticize",
                        "fiery",
                        "Public criticism counts double with him and the room.",
                    );
                }
            }
        }
        Q::Injury => {
            // The injury and the weeks are his, from the sheet. Without
            // them the answer says only what is known (talk facts item 13).
            let hurt = sheet.as_ref().and_then(|x| x.get(claims::Kind::Hurt));
            let weeks = hurt.and_then(|p| p.get("weeks")).and_then(|x| x.parse::<u32>().ok());
            let injury = hurt.and_then(|p| p.get("injury"));
            s.pick(
                base,
                then("0", &injury_straight(injury, weeks), ""),
                "Tell it straight",
                "calm",
                "Honest: the opponent knows too.",
            );
            // "Day to day" stays the code's: it is said only of a man who is.
            let short = weeks.is_some_and(|n| n <= SHORT_WEEKS);
            s.pick(
                base + 1,
                match own("1") {
                    Some(x) if short => format!("\"Day to day. {x}\""),
                    Some(x) => format!("\"{x}\""),
                    None => injury_deflect(weeks).to_string(),
                },
                "Deflect",
                "calm",
                if matches!(team, Team::Nfl(_)) {
                    "The NFL fines clubs over injury reports."
                } else {
                    "Gives nothing away."
                },
            );
        }
        Q::Rival => {
            s.pick(
                base,
                said("0", "\"We're going to go down there and beat them.\""),
                "Promise",
                "fiery",
                "Bulletin-board material. Your fans love it; their locker room will too.",
            );
            s.pick(
                base + 1,
                said("1", "\"They're a good football team. It'll be a great game.\""),
                "Praise",
                "calm",
                "Nothing for their locker room wall.",
            );
        }
        Q::HotSeat => {
            s.pick(
                base,
                said("0", "\"I'm not worried about my job. I'm worried about this week.\""),
                "Deflect",
                "calm",
                "The standard answer; nobody's convinced.",
            );
            s.pick(
                base + 1,
                said("1", "\"The people writing that have never coached a down.\""),
                "Fire back",
                "fiery",
                "Your players like the fight. The writers and your boss don't.",
            );
            s.pick(
                base + 2,
                said("2", "\"The record is the record. I own it.\""),
                "Take the blame",
                "firm",
                "Honest; your boss respects it more than the writers do.",
            );
        }
        Q::Trouble => {
            // Your answers fit the case (talk facts item 13): what you say
            // about the process fits the step it has reached, a man already
            // out can't be suspended again, and a man who has been here
            // before is not "a good kid" in the same breath.
            let step = case.as_ref().and_then(|c| c.check("step"));
            let charge = case.as_ref().and_then(|c| c.get("charge"));
            let again = case.as_ref().is_some_and(|c| c.is("again", "yes"));
            let out = sheet.as_ref().is_some_and(|x| x.has(claims::Kind::Suspended));
            s.pick(base, then("0", trouble_deflect(step), ""), "Deflect", "calm", "The standard line.");
            if !out {
                s.pick(
                    base + 1,
                    then("1", &trouble_warn(charge), ""),
                    "Warn",
                    "firm",
                    "Firm in public; he hears it from the TV first.",
                );
            }
            s.pick(
                base + 2,
                then("2", trouble_praise(again), ""),
                "Praise",
                "warm",
                "Loyal to him; the boss would rather you said less.",
            );
        }
        Q::Recruiting => {
            s.pick(
                base,
                said("0", "\"We're going to build a fence around this state.\""),
                "Promise",
                "fiery",
                "High school coaches in the state like hearing it.",
            );
            s.pick(
                base + 1,
                said("1", "\"We'll recruit everywhere. Best players we can find.\""),
                "Tell it straight",
                "calm",
                "Neutral.",
            );
        }
        Q::Player => {
            if let Some(i) = sub {
                s.pick(
                    base,
                    said("0", &format!("\"{} is one of the best players I've coached.\"", w.people[i].name)),
                    "Praise",
                    "warm",
                    "Public praise counts double; an ego grows.",
                );
                s.pick(
                    base + 1,
                    said("1", &format!("\"{} knows what he has to do better.\"", w.people[i].name)),
                    "Challenge",
                    "firm",
                    "A public challenge, counted double.",
                );
                s.pick(
                    base + 2,
                    said("2", "\"I'm not going to single anyone out.\""),
                    "Deflect",
                    "calm",
                    "Nothing either way.",
                );
            } else {
                s.pick(base, "\"It's a team game.\"", "Deflect", "calm", "Nothing either way.");
            }
        }
    }
}

/// What you tell the press about his injury: the real one and how long
/// he is out, when the sheet has them (your words, without the quote marks).
fn injury_straight(injury: Option<&str>, weeks: Option<u32>) -> String {
    let out = weeks.map(|n| format!("He'll miss {}", claims::words::counted(n, "week")));
    match (injury, out) {
        (Some(i), Some(o)) => format!("It's {} {i}. {o}.", super::a_an(i)),
        (Some(i), None) => format!("It's {} {i}.", super::a_an(i)),
        (None, Some(o)) => format!("{o}."),
        (None, None) => "He's hurt, and he'll miss some time.".into(),
    }
}

/// The non-answer about his injury. "Day to day" is said only of a man
/// who is, since the league fines a report that doesn't hold.
fn injury_deflect(weeks: Option<u32>) -> &'static str {
    if weeks.is_some_and(|n| n <= SHORT_WEEKS) {
        "\"Day to day.\""
    } else {
        "\"We'll let the doctors speak to the timeline.\""
    }
}

/// A man out this many weeks or fewer is day to day. Claude's size,
/// proposed, not confirmed.
const SHORT_WEEKS: u32 = 2;

/// Your standard answer at the step his case has reached.
fn trouble_deflect(step: Option<&str>) -> &'static str {
    match step {
        Some("arrest") => {
            "We're aware he was arrested and we're gathering the facts. I won't say more until we have them."
        }
        Some("charged") => "He's been charged, and he'll have his day in court. I'm going to let that process work.",
        Some("court") => "It's in front of a judge. I'm not going to comment on a case that's in court.",
        _ => "We're aware of it. It's being handled internally.",
    }
}

/// Your firm answer. It names the charge when the sheet has it.
fn trouble_warn(charge: Option<&str>) -> String {
    match charge {
        Some(c) => format!("He's suspended indefinitely while {c} plays out. We hold our players to a standard."),
        None => "He's suspended indefinitely. We hold our players to a standard.".into(),
    }
}

/// Your loyal answer. A man in trouble before is not simply "a good kid".
fn trouble_praise(again: bool) -> &'static str {
    if again {
        "He's been through this before, and I'm standing by him while the process plays out."
    } else {
        "He's a good kid. Let the process play out."
    }
}

/// The picks a topic's answers are written for (`press.a.<topic>.<angle>.<pick>`):
/// the last game's by the result (`w` a win, `l` a loss), the rest in the
/// order the scene offers them. A pick the code builds from the world (an
/// injury, a case) says the angle's words after its own sentence.
fn picks_of(q: Q) -> &'static [&'static str] {
    match q {
        Q::Story | Q::Story2 => &[],
        Q::LastGame => &["w0", "w1", "l0", "l1", "l2"],
        Q::OldCoach | Q::Rival | Q::Recruiting | Q::Injury => &["0", "1"],
        _ => &["0", "1", "2"],
    }
}

/// The story a story question is about.
fn story_of(s: &Scene, q: Q) -> Option<u32> {
    let id = match q {
        Q::Story => s.f[2],
        Q::Story2 => s.f[3],
        _ => return None,
    };
    (id >= 1.0).then_some(id as u32)
}

fn q_fallback(w: &World, q: Q, f: &Facts, team: Team) -> String {
    let get = |k: &str| f.get(k).unwrap_or("").to_string();
    match q {
        Q::Story | Q::Story2 => "Coach, can you address the story everyone is talking about?".into(),
        Q::Vision => format!("Coach, what should {} fans expect in year one?", get("team")),
        Q::OldCoach => format!("How do you follow what {} built here?", get("old")),
        Q::Battle => "Have you decided on a starting quarterback?".into(),
        Q::LastGame => format!("Walk us through the {} against {}.", get("result"), get("opp")),
        Q::Injury => format!("What's the latest on {}?", get("player")),
        Q::Rival => format!("It's {} week. What does this game mean to you?", get("rival")),
        Q::HotSeat => format!("You're {}. Are you worried about your job?", get("record")),
        Q::Trouble if f.get("charge").is_some() => {
            format!("Can you address {} involving {}?", get("charge"), get("player"))
        }
        Q::Trouble => format!("Can you address the situation with {}?", get("player")),
        Q::Recruiting => format!(
            "How do you plan to recruit the state of {}?",
            team.state(w).and_then(|s| w.states.get(s)).map_or("this", |s| super::facts::state_name(&s.code))
        ),
        Q::Player => format!("What have you seen from {} this week?", get("player")),
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    let k = (code / 100).saturating_sub(1) as u8;
    let opt = code % 100;
    let Some(q) = question(s, k) else {
        wrap(w, s, team);
        return;
    };
    s.you(&scene::your_name(w), picked.label.clone());
    let sub = (s.b != 0).then(|| super::person(w, s.b as u32)).flatten();
    let deflect = picked.mv == "Deflect";
    // Reporters warm to answers with substance and cool on deflections, by
    // the hand each one holds.
    for r in reporters(w, team) {
        let by = if deflect { -0.015 * swallows(w, s, &r) } else { 0.01 };
        w.folk.mine.nudge(r.key(), by);
    }
    let boss = super::boss::boss(w, team);
    // Your public line, as the press has it (coach voice): the chip's tone,
    // aimed at the man when you criticize one of yours, at the rival when
    // you take him on.
    if let Some(t) = crate::game::talk::Tone::from_key(&picked.tone.to_lowercase()) {
        let mut m = super::persona::manner::Manner::of_tone(t);
        match (q, opt) {
            (Q::LastGame, 2) | (Q::Player, 1) => m.aim = 0.8,
            (Q::Rival, 0) | (Q::HotSeat, 1) => {
                m.heat = m.heat.max(0.75);
                m.aim = 0.05;
            }
            _ => {}
        }
        super::persona::manner::public(w, m);
    }
    match (q, opt) {
        (Q::Story | Q::Story2, o) => {
            if let Some(id) = story_of(s, q) {
                // A reporter who has the story with or without you (his
                // hand, leverage lane LV8) runs your no-comment in it, and
                // it stays as hot.
                let by = asker(w, team, k).filter(|c| deflect && hand::has_it_anyway(w, s, c));
                let out = crate::world::storylines::moves::press_answer(w, id, o, by.is_some());
                s.outcome.extend(out);
                if let Some(c) = by {
                    s.outcome.push(format!(
                        "{} has the story with or without you: your no-comment goes in it, and it runs as hot as before.",
                        c.name
                    ));
                }
            }
        }
        (Q::Vision, 0) => {
            w.folk.mine.expectation = (w.folk.mine.expectation + 0.3).min(1.0);
            s.outcome.push("You promised championships, in public.".into());
        }
        (Q::Vision, 1) => {
            w.folk.mine.expectation = (w.folk.mine.expectation - 0.15).max(-1.0);
            w.folk.mine.word_all(0.05);
        }
        (Q::Vision, _) => w.folk.mine.nudge(boss.key(), 0.03),
        (Q::OldCoach, 0) => {
            let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
            for i in team.roster(w) {
                if super::takeover::tie_to_old(w, i, old) > 0.4 {
                    w.people[i].trust = (w.people[i].trust + 0.03).min(1.0);
                }
            }
        }
        (Q::Battle, 0) => {
            if let Some(i) = sub {
                let id = w.people[i].player.id;
                talks::promise(w, PromiseTo::Player(id), PromiseKind::Start, 0);
                if let Some(p) = w.folk.promises.last_mut() {
                    p.public = true;
                }
                talks::mood_event(w, id, Reason::Praise, 0.15);
                if let Some((_, b)) = battle(w, team) {
                    let other = w.people[b].player.id;
                    talks::mood_event(w, other, Reason::Benched, -0.15);
                }
                s.outcome.push(format!("You named {} the starter in public.", w.people[i].name));
            }
        }
        (Q::Battle, 1) => {
            if let Some((a, b)) = battle(w, team) {
                for x in [a, b] {
                    let comp = (w.people[x].player.personality.competitiveness - 10.0) / 10.0;
                    let id = w.people[x].player.id;
                    talks::mood_event(w, id, Reason::Noise, 0.04 * comp as f32);
                }
            }
        }
        (Q::LastGame, 0) => {
            for i in team.roster(w) {
                w.people[i].trust = (w.people[i].trust + 0.01).min(1.0);
            }
            if facts::last_game(w, team).is_some_and(|x| !x.0) {
                w.folk.mine.nudge(boss.key(), if boss.honesty >= 12.0 { 0.02 } else { -0.01 });
            }
        }
        (Q::LastGame, 2) | (Q::Player, 1) => {
            if let Some(i) = sub {
                let id = w.people[i].player.id;
                let ego = w.people[i].player.personality.traits.z(Trait::Ego) as f32;
                let comp = ((w.people[i].player.personality.competitiveness - 10.0) / 10.0) as f32;
                let crit = q == Q::LastGame;
                let d = if crit { -0.24 - 0.1 * ego.max(0.0) } else { -0.04 + 0.12 * comp - 0.08 * ego.max(0.0) };
                w.people[i].trust = (w.people[i].trust + d * 0.6).clamp(0.0, 1.0);
                talks::mood_event(w, id, Reason::Noise, d);
                if crit {
                    for j in team.roster(w) {
                        if j != i {
                            w.people[j].trust = (w.people[j].trust - 0.008).max(0.0);
                        }
                    }
                    s.outcome.push(format!("You criticized {} in public. The room heard it too.", w.people[i].name));
                }
            }
        }
        (Q::Injury, 1) => {
            if matches!(team, Team::Nfl(_)) && super::roll(w, 0x1A7, w.today.0 as u64) < 0.08 {
                let text = "The league fined the club $25,000 over the injury report.".to_string();
                super::post_mine(w, w.today.add(9), Loudness::Small, false, "league: injury report", &text);
                s.outcome.push(text);
            }
        }
        (Q::Rival, 0) => {
            for i in team.roster(w) {
                let comp = ((w.people[i].player.personality.competitiveness - 10.0) / 10.0) as f32;
                w.people[i].mood = (w.people[i].mood + 0.03 * comp.max(0.0)).min(1.0);
            }
            w.folk.bulletin = facts::rival(w, team).map(|x| (x.0, w.today));
            s.outcome.push("Your words are on the rival's locker room wall by tonight.".into());
        }
        (Q::HotSeat, 1) => {
            // "They're wrong about me" is an argument, and every man in the
            // room knows your record (talk arguments lane WA5).
            let backed = record_backs(w, team);
            let fact = match backed {
                Some(true) => FIRE_BACKED,
                Some(false) => FIRE_AGAINST,
                None => 1.0,
            };
            for r in reporters(w, team) {
                let by = -0.08 * fact * swallows(w, s, &r);
                w.folk.mine.nudge(r.key(), by);
            }
            if let Some(ok) = backed {
                s.outcome.push(if ok {
                    "The room knows your record backs you up: most of them let it go.".into()
                } else {
                    "The room knows your record: firing back on it made it worse with them.".into()
                });
            }
            w.folk.mine.nudge(boss.key(), -0.04);
            for i in team.roster(w) {
                w.people[i].mood = (w.people[i].mood + 0.02).min(1.0);
            }
            s.outcome.push("You fired back at your critics.".into());
        }
        (Q::HotSeat, 2) => {
            w.folk.mine.nudge(boss.key(), 0.02);
            w.folk.mine.word_all(0.04);
        }
        (Q::Trouble, 1) => {
            if let Some(i) = sub {
                let id = w.people[i].player.id;
                w.people[i].trust = (w.people[i].trust - 0.1).max(0.0);
                if team.level() == Level::Nfl {
                    // A club can't sit him past four weeks (Article 42), and
                    // the league rules on the case: his next two games.
                    w.folk.out.retain(|x| x.0 != id);
                    let until = facts::team_games(w, team)
                        .iter()
                        .map(|g| g.0)
                        .filter(|&d| d >= w.today)
                        .nth(1)
                        .unwrap_or(w.today.add(14));
                    super::rules::sit(w, id, until, "suspended by the club".into(), Some(team));
                } else {
                    // The same ruling as in your office, until you take him
                    // back or his court day.
                    super::arrests::said_out(w, team, id);
                    let name = w.people[i].name.clone();
                    s.outcome.push(format!("{name} is suspended indefinitely: you can take him back in your rules."));
                }
                w.folk.mine.hard = (w.folk.mine.hard + 0.1).min(1.0);
                w.folk.mine.nudge(boss.key(), 0.03);
            }
        }
        (Q::Trouble, 2) => {
            if let Some(i) = sub {
                w.people[i].trust = (w.people[i].trust + 0.08).min(1.0);
                w.folk.mine.nudge(boss.key(), -0.04);
            }
        }
        (Q::Recruiting, 0) => {
            if let Some(st) = team.state(w) {
                w.folk.fence = Some((st, w.today));
            }
        }
        (Q::Player, 0) => {
            if let Some(i) = sub {
                let id = w.people[i].player.id;
                talks::mood_event(w, id, Reason::Praise, 0.16);
                if w.people[i].player.personality.traits.get(Trait::Ego) >= 13.0
                    && super::roll(w, 0xE90, id as u64) < 0.2
                {
                    w.people[i].player.personality.traits.shift(Trait::Ego, 0.5);
                }
            }
        }
        _ => {}
    }
    if q == Q::Trouble {
        follow_up(w, s, team, k, opt);
    }
    let next = k + 1;
    if question(s, next).is_some() {
        ask_next(w, s, team, next);
    } else {
        wrap(w, s, team);
    }
}

/// What firing back at your critics costs with the reporters when your
/// record backs you, and when it doesn't, against 1 when it says neither.
/// Proposed, not confirmed.
const FIRE_BACKED: f32 = 0.5;
const FIRE_AGAINST: f32 = 1.25;
/// A share of wins this high backs you, this low doesn't, over at least
/// this many games. Proposed, not confirmed.
const BACKED: (f32, f32, u32) = (0.6, 0.4, 3);

/// Whether your record backs you when you tell your critics they're wrong:
/// this season's once it has games enough, else the last one's.
fn record_backs(w: &World, team: Team) -> Option<bool> {
    let now = facts::record_now(w, team);
    let (won, lost) =
        if now.0 + now.1 >= BACKED.2 { now } else { facts::seasons(w, team, 1).last().map(|x| (x.wins, x.losses))? };
    if won + lost < BACKED.2 {
        return None;
    }
    let share = won as f32 / (won + lost) as f32;
    if share >= BACKED.0 { Some(true) } else { (share <= BACKED.1).then_some(false) }
}

/// How hard a reporter takes a deflection or being snapped at: one who has
/// his story whatever you say takes it harder, one who lives on your door
/// swallows more (his hand, leverage lane LV8). Proposed, not confirmed.
fn swallows(w: &World, s: &Scene, r: &Cast) -> f32 {
    use super::persona::talk::leverage::Hand;
    match hand::hand_of(w, s, r) {
        Hand::Strong => 1.25,
        Hand::Even => 1.0,
        Hand::Weak => 0.5,
    }
}

/// The reporter who asked about the man in trouble does not let it go: he
/// follows up on what you just said, in words that fit the case as it
/// stands now (talk facts item 13). It is a line and no new choice, so the
/// answer you gave stands and nothing else moves.
fn follow_up(w: &mut World, s: &mut Scene, team: Team, k: u8, opt: u32) {
    let key = match opt {
        0 => "deflect",
        1 => "warn",
        2 => "praise",
        _ => return,
    };
    let Some(i) = (s.b != 0).then(|| super::person(w, s.b as u32)).flatten() else { return };
    let mut f = super::takeover::base_facts(w, team);
    f.set("player", w.people[i].name.clone());
    if let Some(c) = case_of(&claims::player(w, i)) {
        c.fill(&mut f);
    }
    let r = asker(w, team, k);
    let spk = r.as_ref().map_or_else(Speaker::default, |c| Speaker::cast(w, c));
    let mut pen = scene::pen(w, s, 40 + k as u64);
    let line = pen.line(&[&format!("press.follow.trouble.{key}")], &spk, &f);
    pen.put(w);
    if !line.is_empty() {
        s.them(&reporter_name(r.as_ref()), line, None);
    }
}

fn wrap(w: &mut World, s: &mut Scene, team: Team) {
    let comms = cast::has(w, team, Role::Comms).then(|| cast::get(w, cast::CastRef::new(team, Role::Comms, 0)));
    s.narrate(match comms {
        Some(c) => format!("{} calls the last question. The cameras go dark.", c.name),
        None => "That's the last question.".into(),
    });
    if s.outcome.is_empty() {
        s.outcome.push("Nothing that will make a headline.".into());
    }
    s.end();
}

/// The postgame press conference (`day`, `c` 2): held at the podium a
/// quarter hour after your final whistle, that night or not at all. It
/// waits for you without stopping the clock, and the clock's sweeps hand
/// it to the communications office once its night is over, as they hand a
/// meeting (`scene::on_its_day`; lane T5 of the seed 402 sanity check:
/// before, it waited a week like a call, so "Finish the day" skipped it
/// with nothing on screen and its cost landed a week later).
pub(crate) fn postgame(s: &Scene) -> bool {
    s.kind == Kind::Press && s.c == 2
}

/// Skipped: the communications office reads a statement. The NFL fines a
/// head coach who skips his media obligations (proposed, not confirmed:
/// $25,000 for a first offense, as the league fined coaches in the 2010s);
/// in college and high school the reporters dig instead.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else { return };
    for r in reporters(w, team) {
        w.folk.mine.nudge(r.key(), -0.04);
    }
    s.handed = Some("the communications office".into());
    // The NFL's media policy and its fines; another league has neither
    // (minor bug B40).
    if matches!(team, Team::Nfl(_)) && s.kind == Kind::Press {
        let text = "The league fined you $25,000 for skipping your media obligations.".to_string();
        super::post_mine(w, w.today.add(3), Loudness::Small, false, "league: media policy", &text);
        s.outcome.push(text);
    } else {
        s.outcome.push(
            "You skipped it. The communications office read a statement, and the writers filled the space themselves."
                .into(),
        );
    }
}

/// Weekly in season: your availabilities, and stories from reporters with
/// sources inside your building.
/// A program's weekly press day (proposed, not confirmed: Monday for two
/// programs in five, Tuesday for two, Wednesday for one).
fn press_day(w: &World, team: Team) -> Weekday {
    let k = match team {
        Team::College(p) | Team::Nfl(p) | Team::High(p) | Team::Other(p) => p as u64,
    };
    let x = crate::world::season::key_uniform(w.options.seed as u64 ^ 0x9E55, k);
    if x < 0.4 {
        Weekday::Mon
    } else if x < 0.8 {
        Weekday::Tue
    } else {
        Weekday::Wed
    }
}

/// A press scene's hour, local (proposed, not confirmed): the weekly one at
/// the program's own hour (11 AM, noon or 1 PM), the NFL's at noon, the
/// local paper's call after practice (6:45 PM), the postgame podium a
/// quarter hour after the final whistle. The podium's is counted from the
/// game day's own midnight, so one after midnight (a late kickoff out
/// West) stays after its game: 2:15 AM the next morning is minute 1,575
/// (lane T5; before, it read as 2:15 AM of the game's own morning, and
/// the night's sweep handed it on before the game was over).
pub(super) fn press_hour(w: &World, s: &Scene) -> Option<u16> {
    let team = s.team?;
    if s.c == 2 {
        let (_, whistle) = w.seat_game_window(s.date)?;
        let at = w.local(whistle.add_minutes(15));
        let from = crate::calendar::Moment::at(s.date, 0, 0);
        return u16::try_from(crate::calendar::zone::minutes_between(from, at)).ok();
    }
    Some(match team {
        Team::High(_) => 18 * 60 + 45,
        Team::College(p) => [11 * 60, 12 * 60, 13 * 60]
            [(crate::world::season::key_uniform(w.options.seed as u64 ^ 0x9E56, p as u64) * 3.0) as usize % 3],
        _ => 12 * 60,
    })
}

/// How your stance with the press moves the odds that a reporter with
/// sources inside prints what he hears (talk facts lane L8, item 27): an
/// open door lets more out, a closed shop less, fair to all as before. Only
/// once you chose one (`Folk.media_chosen`). Claude's sizes (proposed, not
/// confirmed).
pub const LEAKS: [f64; 3] = [1.4, 0.5, 1.0];

fn leak_share(w: &World) -> f64 {
    if w.folk.media_chosen { LEAKS.get(w.folk.media_policy as usize).copied().unwrap_or(1.0) } else { 1.0 }
}

/// "A fence around the state" (talk facts lane L8, item 27): for a year
/// after you say it, your state's recruits and their high school coaches
/// hear a program that means to keep them home. A small lift in your
/// program's appeal to in-state recruits, a third of an early offer's
/// (`FENCE_PULL`), for `FENCE_DAYS`. Claude's sizes (proposed, not
/// confirmed).
pub const FENCE_PULL: f64 = 0.007;
pub const FENCE_DAYS: i32 = 365;

/// The fence's pull on recruit `p` for program `j` (`recruiting::appeal_in`).
pub(crate) fn fence_pull(w: &World, p: &crate::world::Person, j: usize) -> f64 {
    match w.folk.fence {
        Some((st, said))
            if p.home_state == st && said.days_to(w.today) <= FENCE_DAYS && w.seat_college() == Some(j) =>
        {
            FENCE_PULL
        }
        _ => 0.0,
    }
}

/// Your team and its games (`facts::team_games`).
type Covered = (Team, Vec<(Date, Team, bool)>);

/// Your team and its games when the press follows it on day `d`: in
/// season, from two weeks into the job (the NFL's from training camp).
fn covered(w: &World, d: Date) -> Option<Covered> {
    let team = Team::run(w)?;
    let since = w.folk.mine.since?;
    if since.days_to(d) < 14 {
        return None;
    }
    let games = facts::team_games(w, team);
    // The NFL's policy runs from training camp (veterans report).
    let camp = matches!(team, Team::Nfl(_)).then_some(w.dates.veterans_report);
    let in_season = games.first().is_some_and(|g| d >= camp.map_or(g.0.add(-6), |c| c.min(g.0.add(-6))))
        && games.last().is_some_and(|g| d <= g.0.add(1));
    in_season.then_some((team, games))
}

/// Postgame: the podium the day of a game (it waits for you), set at the
/// game day's dawn so it is on the day's list before any kickoff. Before,
/// the 1 PM press step set it, so a game that kicked off before 1 PM (a
/// noon kickoff) ended with no podium yet: the final whistle's screen and
/// "Finish the day" named nothing, and the podium came later and lapsed
/// unseen (full tests' game day check, after lane T5).
pub(crate) fn podium(w: &mut World, d: Date) {
    let Some((team, games)) = covered(w, d) else { return };
    if games.iter().any(|g| g.0 == d) && team.level() != Level::HighSchool {
        let mut s = Scene::new(Kind::Press, d, "Postgame press conference");
        s.c = 2;
        s.stops = false;
        s.team = Some(team);
        s.place = "The interview room under the stands".into();
        scene::add(w, s);
    }
}

pub(crate) fn day(w: &mut World, d: Date) {
    let Some((team, games)) = covered(w, d) else { return };
    let level = team.level();
    let nfl = matches!(team, Team::Nfl(_));
    // The NFL's media policy asks the head coach for at least three days
    // in each practice week, camp through the season (minor bug B39): the
    // Monday after the game, then Wednesday and Friday, the practice days
    // (a game on one of them moves nothing; that day's podium is enough).
    // College and the other leagues keep a Monday availability; the local
    // paper calls a high school coach on Thursday.
    let weekly = match level {
        Level::HighSchool => d.weekday() == Weekday::Thu,
        _ if nfl => {
            matches!(d.weekday(), Weekday::Mon | Weekday::Wed | Weekday::Fri) && !games.iter().any(|g| g.0 == d)
        }
        // Each program holds its weekly press on its own day (the six-part
        // day, topic 8: South Carolina's is Tuesday at 1 PM).
        Level::College => d.weekday() == press_day(w, team),
        _ => d.weekday() == Weekday::Mon,
    };
    if weekly {
        let title = match (level, d.weekday()) {
            (Level::HighSchool, _) => "The local paper calls",
            (_, Weekday::Tue) => "Tuesday press conference",
            (_, Weekday::Wed) => "Wednesday press availability",
            (_, Weekday::Fri) => "Friday press availability",
            _ => "Monday press availability",
        };
        let mut s = Scene::new(Kind::Press, d, title);
        s.c = 1;
        s.stops = false;
        s.team = Some(team);
        s.place = if level == Level::HighSchool { "On the phone".into() } else { "The media room".into() };
        scene::add(w, s);
    }
    // A reporter with sources inside prints what he hears when trust in you
    // runs low in the building (proposed, not confirmed: rare).
    if d.weekday() == Weekday::Wed {
        let leaker = reporters(w, team).into_iter().find(|r| r.reporter.as_ref().is_some_and(|x| x.leaks));
        if let Some(r) = leaker {
            let sour = team.roster(w).into_iter().filter(|&i| w.people[i].trust < 0.3).collect::<Vec<_>>();
            let rt = w.folk.mine.trust_of(r.key()).unwrap_or(0.5);
            if sour.len() >= 4 && rt < 0.5 && super::roll(w, 0x1EA4 ^ d.0 as u64, 1) < 0.35 * leak_share(w) {
                let who = player_link(w, sour[0]);
                let outlet = r.reporter.as_ref().map_or(String::new(), |x| x.outlet.clone());
                let text = format!(
                    "{} ({outlet}): sources describe growing frustration with the head coach inside the locker room.",
                    r.name
                );
                super::post_mine(w, d, Loudness::Medium, false, "media: report", &text);
                super::note(
                    w,
                    "press",
                    r.link(),
                    format!("Reported frustration in the room; your staff thinks one source is close to {who}."),
                    Some(crate::world::pronoun::Pro::of_she(r.she).say("He prints what his sources give him.")),
                );
                let b = super::boss::boss(w, team);
                w.folk.mine.nudge(b.key(), -0.03);
            }
        }
    }
}
