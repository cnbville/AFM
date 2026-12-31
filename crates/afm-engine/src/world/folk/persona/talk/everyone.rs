//! Leverage for everyone else (lane LV9, `docs/design/leverage.md`,
//! "Factors by kind"): every kind of person no other lane holds gets the
//! shared read, so the stance, the fair challenge, asks, gives and wants
//! reach him (Cain 2026-12-09: "make the leverage read exhaustive").
//!
//! - **Your juniors**: a graduate assistant, analyst or quality-control
//!   coach, when you're the head coach. Young coaches line up for his post,
//!   it's year to year, and a graduate assistant's two years run out (a
//!   third only with 24 hours of classes done, NCAA Bylaw 11.01.3). Up for
//!   a full-time job on your staff, he's after his first one.
//! - **A coach on the same staff**, when you're an assistant: the head
//!   coach decides both your standings, and his record and name against
//!   yours set who carries more.
//! - **Your support staff**: a strength coach is the head coach's own hire
//!   and a new head coach usually brings his own; a trainer's medical call
//!   is his and the doctors' by rule (the NCAA's independent medical care
//!   rule: a coach can't overrule a medical hold, nor hire and fire the
//!   medical staff alone); academic support works the eligibility rules
//!   and answers to the athletic department; operations and the chief of
//!   staff are a head coach's own picks; the cap manager, a club's scouting
//!   director and communications answer above him.
//! - **A candidate in an interview**: his record wherever he is, a job of
//!   his own or none, his market, other schools after him, how soon you
//!   need the job filled, and good coaches out of work.
//! - **Coaches at other programs**: a peer by name and standing, a coach
//!   giving a reference, one calling with a player, a college coach calling
//!   you, the high school coach, about your player.
//! - **High school coaches** with their players, the schools after them,
//!   and his old players on your roster.
//! - **A recruit's circle**: a trainer with a kid, a feeder coach and the
//!   youth league's man with the boys they send up.
//! - **Other clubs' scouts**, **draft prospects** by where the boards have
//!   them, **officials** and **compliance** (the rules decide, not you), and
//!   **another school's people hiring you**.
//!
//! A reporter is the press's (LV8), a recruit's or player's family the
//! parents' (LV4); someone in your own life gets no read: it isn't that
//! kind of talk. The words are his own, in the second person, with only
//! numbers he'd know. Every size is Claude's (proposed, not confirmed).

use super::super::Them;
use super::super::coaching;
use super::super::makeup;
use super::super::wants::Kind;
use super::leverage::{
    CASE_BAR, COURTED_BY, Decides, FREE_BY, FREE_MANY, Factor, Frame, HAND_BAR, Hand, Leverage, MARKET_BY, NEEDS_BY,
    OLD, OPEN_BY, OPEN_MANY, Part, SEAT_HOT, WANTED, courted, free_coaches, openings, push, say, sum,
};
use super::reach;
use super::stakes;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Employer, Group, Post, Role};
use crate::world::departments::{self, Area};
use crate::world::folk::cast::{self, CastRef, Role as CastRole};
use crate::world::folk::claims::{rooms, words};
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::{Team, facts, staffing};
use crate::world::people::{self, Dept, Staffer};
use crate::world::staff::standing_at;

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed.

/// Young coaches who'd take a junior's post: what that costs his hand.
pub const LINE_UP_BY: f32 = 1.0;
/// A junior's post is year to year: letting him go costs you nothing.
pub const YEAR_TO_YEAR_BY: f32 = 0.5;
/// A graduate assistant in his last season of the two the rules allow.
pub const GA_YEARS: i32 = 2;
pub const GA_CLOCK_BY: f32 = 0.25;
/// A junior among the young coaches people talk about: his place among his
/// level's juniors by name, under this share.
pub const JUNIOR_HOT: f64 = 0.25;
pub const JUNIOR_HOT_BY: f32 = 0.5;
/// The room a junior helps with, grown well or poorly.
pub const ROOM_BY: f32 = 0.25;
/// A junior up for a full-time job on the staff he works on: he knows the
/// system and the players.
pub const SYSTEM_BY: f32 = 0.5;
/// A coach's name against yours (standing, 1-20, as one reader sees you
/// both): this far apart counts 0.5, `NAME_FAR` 1.
pub const NAME_OFF: f64 = 2.0;
pub const NAME_FAR: f64 = 4.0;
pub const NAME_BY: f32 = 0.5;
/// A support head's skill against the level's typical head (1-20): this far
/// apart either way.
pub const DEPT_OFF: f64 = 3.0;
pub const DEPT_BY: f32 = 0.75;
/// A support head who came with you, or the last head coach's man in a
/// takeover.
pub const YOUR_MAN_BY: f32 = 1.0;
pub const OLD_MAN_BY: f32 = 0.5;
/// A support head whose job answers above you, or whose call the rules give
/// him.
pub const ABOVE_BY: f32 = 0.5;
pub const RULES_BY: f32 = 1.0;
/// A candidate with a job of his own, a junior post elsewhere, or out of
/// work.
pub const EMPLOYED_BY: f32 = 0.5;
pub const POST_BY: f32 = 0.5;
pub const OUT_OF_WORK_BY: f32 = 1.0;
/// Camp this close (days) with the job still open.
pub const CAMP_SOON: i32 = 60;
pub const CAMP_BY: f32 = 0.5;
/// A team's record over its last seasons: a winning share at or over the
/// top, or at or under the bottom.
pub const RECORD_TOP: f32 = 0.6;
pub const RECORD_BOTTOM: f32 = 0.4;
pub const RECORD_BY: f32 = 0.5;
/// How many seasons a record reads back.
pub const SEASONS_BACK: usize = 3;
/// A kid held by stars: a blue chip, a three-star, a kid few want.
pub const BLUE_CHIP_BY: f32 = 1.0;
pub const THREE_STAR_BY: f32 = 0.5;
pub const FEW_WANT_BY: f32 = 0.5;
/// A kid with this many offers has schools enough to choose from.
pub const OFFERS_MANY: usize = 5;
pub const OFFERS_BY: f32 = 0.5;
/// A program's prestige against another's: this far apart is a step.
pub const STEP: f64 = 10.0;
pub const STEP_BY: f32 = 0.5;
/// His old players on your roster: a pipeline.
pub const PIPELINE_MANY: usize = 2;
pub const PIPELINE_BY: f32 = 0.5;
pub const PIPELINE_ONE_BY: f32 = 0.25;
/// An ambitious high school coach who'd like a college job one day.
pub const AMBITIOUS: f64 = 14.0;
/// Where the boards have a draft prospect, by round.
pub const ROUND_ONE_BY: f32 = 1.5;
pub const DAY_TWO_BY: f32 = 0.5;
pub const LATE_BY: f32 = 0.5;
pub const UNDRAFTED_BY: f32 = 1.5;
/// A college program with this many men on the draft boards is in every
/// club's book.
pub const PROSPECTS_MANY: usize = 3;
pub const PROSPECTS_BY: f32 = 0.5;
/// A ruling at the program this recent (seasons) still weighs.
pub const RULED_YEARS: i32 = 5;
pub const CASE_OPEN_BY: f32 = 0.5;

// ---------------------------------------------------------------------------
// The read.

/// What one of everyone else holds in a talk, or None for someone with no
/// read (a reporter, another club's trainer, a drawn staff member). `s` is
/// the talk's scene when there is one.
pub(super) fn read(w: &World, s: Option<&Scene>, him: Them, kind: Kind) -> Option<Leverage> {
    match (him, kind) {
        (Them::Coach(c), Kind::Staff) => same_staff(w, s, c),
        (Them::Cast(r, _), Kind::Staff) => support(w, s, him, r),
        (Them::Coach(c), Kind::OtherCoach | Kind::HsCoach) if coaching::interviewing(w, c) => candidate(w, s, c),
        (Them::Coach(c), Kind::HsCoach) => hs_coach(w, c),
        (_, Kind::OtherCoach) => other_coach(w, s, him),
        (_, Kind::Circle) => circle(w, s, him),
        (_, Kind::OtherScout) => scout(w, him),
        (Them::Player(id), Kind::Prospect) => prospect(w, s, id),
        (_, Kind::Official) => Some(official(w, him)),
        (_, Kind::Compliance) => Some(compliance(w, him)),
        (Them::Cast(r, _), Kind::Outside) => hiring(w, him, r),
        _ => None,
    }
}

/// The read from its parts: the case alone and the hand from everything.
fn build(him: Them, stake: String, decides: Decides, on_the_line: bool, f: Vec<Factor>, frame: Frame) -> Leverage {
    let case = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    let hand = Hand::of(sum(&f, None), HAND_BAR);
    Leverage { him, stake, decides, on_the_line, case, hand, factors: f, frame }
}

/// A man called in about his job (`Firing`), or a holdover the takeover
/// hasn't decided on.
fn called_in(s: Option<&Scene>, c: usize) -> bool {
    s.is_some_and(|s| s.kind == SceneKind::Firing && s.a == c as u64)
}

/// The days since you took over, while a holdover still feels on trial.
fn takeover_on(w: &World) -> bool {
    let Some(t) = w.folk.takeover.as_ref() else { return false };
    t.team.is_some()
        && t.team == Team::seat(w)
        && t.started.is_some_and(|d| d.days_to(w.today) <= stakes::HOLDOVER_DAYS)
}

fn you_head(w: &World) -> bool {
    stakes::your_role(w) == "head coach"
}

/// A team's wins and losses over its last `SEASONS_BACK` finished seasons.
fn record_back(w: &World, team: Team) -> (u32, u32) {
    facts::seasons(w, team, SEASONS_BACK).iter().fold((0, 0), |a, x| (a.0 + x.wins, a.1 + x.losses))
}

/// A record's weight: winning, losing or neither.
fn record_by(wins: u32, losses: u32) -> f32 {
    if wins + losses == 0 {
        return 0.0;
    }
    let share = wins as f32 / (wins + losses) as f32;
    if share >= RECORD_TOP {
        RECORD_BY
    } else if share <= RECORD_BOTTOM {
        -RECORD_BY
    } else {
        0.0
    }
}

/// A name's weight against another's (standing, 1-20, read by the same
/// eyes): plus when his is bigger.
fn name_by(his: f64, other: f64) -> f32 {
    let d = his - other;
    if d.abs() >= NAME_FAR {
        2.0 * NAME_BY * d.same_signum() as f32
    } else if d.abs() >= NAME_OFF {
        NAME_BY * d.same_signum() as f32
    } else {
        0.0
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

// ---------------------------------------------------------------------------
// Your staff: juniors, a coach on the same staff, support heads.

/// A junior on your staff when you're the head coach, or any coach on the
/// same staff when you're an assistant.
fn same_staff(w: &World, s: Option<&Scene>, c: usize) -> Option<Leverage> {
    if makeup::your_coach(w) == Some(c) {
        return None;
    }
    if you_head(w) {
        return junior(w, s, c);
    }
    colleague(w, c)
}

/// A graduate assistant, analyst or quality-control coach, when you're the
/// head coach: his post is yours to keep or end.
fn junior(w: &World, s: Option<&Scene>, c: usize) -> Option<Leverage> {
    if !staffing::my_junior(w, c) {
        return None;
    }
    let co = &w.coaches[c];
    let j = co.junior_now()?;
    let team = Team::seat(w)?;
    // Interviewing for a full-time job on your staff, he's after his first
    // one; called in, his post is on the line.
    let promo = interview_of(w, c).map(|sc| staffing::role_from(sc.b));
    let on_the_line = called_in(s, c) || promo.is_some();
    let post = j.post.name();
    let stake = match promo {
        Some(role) => format!("the {} job on his staff: your first full-time job", role.name()),
        None if on_the_line => format!("your post here as a {post}"),
        None => format!("your post here as a {post}, and your next step: a full-time job"),
    };
    let mut f = Vec::new();
    if let Some(role) = promo {
        push(&mut f, Part::Case, SYSTEM_BY, "you know his system and his players already");
        let e = team.employer();
        if free_coaches(w, role, standing_at(w, c, e), e) >= FREE_MANY {
            push(&mut f, Part::YourWayOut, -FREE_BY, "good coaches who've done this job are out of work and looking");
        }
    }
    // His post and its years are the card's own line (`stakes`).
    let season = (w.year - j.since).max(0) + 1;
    // The room he helps with, as the building sees its growth.
    if let Team::College(p) = team
        && j.group != Group::Specialists
        && let Some(pc) = w.programs[p].position_coaches[j.group as usize]
    {
        let t = w.coaches[pc].units[j.group as usize].growth_read();
        if t > rooms::TEACHING_BAR {
            push(&mut f, Part::Case, ROOM_BY, "the room you help with has grown more than most");
        } else if t < -rooms::TEACHING_BAR {
            push(&mut f, Part::Case, -ROOM_BY, "the room you help with hasn't grown the way it should");
        }
    }
    // His name among his level's young coaches, as the trade sees them.
    let level_of = |e: Employer| matches!(e, Employer::Nfl(_));
    let mine = level_of(j.employer);
    let peers: Vec<f64> = w
        .coaches
        .iter()
        .enumerate()
        .filter(|(k, x)| *k != c && x.junior_now().is_some_and(|y| level_of(y.employer) == mine))
        .map(|(_, x)| x.reputation)
        .collect();
    if !peers.is_empty() {
        let place = peers.iter().filter(|&&r| r > co.reputation).count() as f64 / peers.len() as f64;
        if place < JUNIOR_HOT {
            push(
                &mut f,
                Part::WayOut,
                JUNIOR_HOT_BY,
                "you're one of the young coaches people talk about: a full-time job could come your way",
            );
        }
    }
    if let Team::College(p) = team {
        let open = (0..w.programs.len())
            .filter(|&q| {
                q != p
                    && w.programs[q].division == w.programs[p].division
                    && w.programs[q].plays(w.year)
                    && w.programs[q].position_coaches[j.group as usize].is_none()
            })
            .count();
        if open >= OPEN_MANY && j.group != Group::Specialists {
            push(&mut f, Part::WayOut, OPEN_BY, "full-time jobs at your position are open at other schools right now");
        }
    }
    push(&mut f, Part::YourWayOut, -LINE_UP_BY, format!("young coaches line up for posts like yours as a {post}"));
    push(&mut f, Part::Cost, -YEAR_TO_YEAR_BY, "your post is year to year, so letting you go costs him nothing");
    // A graduate assistant's two years (a third only with 24 hours of
    // classes done).
    if j.post == Post::GradAssistant && season >= GA_YEARS && matches!(team, Team::College(_)) {
        push(
            &mut f,
            Part::Clock,
            -GA_CLOCK_BY,
            "your two years as a graduate assistant run out after this season, unless your classes earn you a third: you need a full-time job",
        );
    }
    let frame = if promo.is_some() { Frame::After } else { Frame::Job };
    Some(build(Them::Coach(c), stake, Decides::You, on_the_line, f, frame))
}

/// A coach on the same staff when you're an assistant: the head coach
/// decides both your standings.
fn colleague(w: &World, c: usize) -> Option<Leverage> {
    let me = makeup::your_coach(w)?;
    let co = w.coaches.get(c)?;
    let team = Team::seat(w)?;
    let mut f = Vec::new();
    if let Some(job) = co.job {
        his_record(w, c, team, job.role, &mut f, false);
    }
    let e = team.employer();
    let by = name_by(standing_at(w, c, e), standing_at(w, me, e));
    if by > 0.0 {
        push(&mut f, Part::Say, by, "your name in the game is bigger than his, and the head coach knows it");
    } else if by < 0.0 {
        push(&mut f, Part::Say, by, "his name in the game is bigger than yours, and the head coach knows it");
    }
    Some(build(Them::Coach(c), "your standing on the staff beside him".into(), Decides::Above, false, f, Frame::Job))
}

/// A coach's record at his job, wherever it is: the seasons, his unit
/// against the level's usual, the team's record since he came. `away`
/// names the school ("at Toledo"); else "here".
fn his_record(w: &World, c: usize, team: Team, role: Role, f: &mut Vec<Factor>, away: bool) {
    let Some(u) = rooms::unit(w, c) else { return };
    let at = if away { format!("at {}", team.name(w)) } else { "here".into() };
    let title = facts::coach_role(w, c);
    push(
        f,
        Part::Case,
        0.0,
        match u.years {
            0 => format!("you're the {title} {at}, hired after the last season, so its results aren't yours"),
            1 => format!("you've been the {title} {at} one season"),
            n => format!("you've been the {title} {at} {n} seasons"),
        },
    );
    if let Some((x, n)) = u.points {
        let scored = role == Role::OffensiveCoordinator;
        let usual = rooms::usual_points(team);
        let off = if scored { (x - usual) / usual } else { (usual - x) / usual };
        let by = if off.abs() >= super::leverage::FAR {
            super::leverage::UNIT_FAR_BY * off.same_signum() as f32
        } else if off.abs() >= super::leverage::OFF {
            super::leverage::UNIT_BY * off.same_signum() as f32
        } else {
            0.0
        };
        let side = if scored { "your offense scored" } else { "your defense gave up" };
        let unit = if scored { "an offense" } else { "a defense" };
        let usual_n = usual.round() as i64;
        let how = match by {
            b if b <= -super::leverage::UNIT_FAR_BY => format!("far worse than {unit} at that level usually does"),
            b if b < 0.0 => format!("well worse than {unit} at that level usually does"),
            b if b >= super::leverage::UNIT_FAR_BY => format!("far better than {unit} at that level usually does"),
            b if b > 0.0 => format!("well better than {unit} at that level usually does"),
            _ => format!("about what {unit} at that level usually does"),
        };
        push(f, Part::Case, by, format!("{side} {} a game over {n} games: {how} (about {usual_n})", x.round() as i64));
    } else if let Role::PositionCoach(_) = role {
        match u.form {
            Some(rooms::Form::Good) => {
                push(f, Part::Case, super::leverage::TEACH_BY, "your players have grown more than most under you")
            }
            Some(rooms::Form::Poor) => {
                push(f, Part::Case, -super::leverage::TEACH_BY, "your room hasn't grown the way it should under you")
            }
            _ => {}
        }
    }
    if u.wins + u.losses > 0 {
        let team_words = if away { team.name(w) } else { "the team".into() };
        push(
            f,
            Part::Case,
            record_by(u.wins, u.losses),
            format!("{team_words} is {}-{} since you took the job", u.wins, u.losses),
        );
    }
}

/// The support head the world keeps for a cast job, and his team's
/// department key: strength, medical (the trainer) and academic support.
fn head_of(w: &World, r: CastRef) -> Option<(Staffer, people::Who, Dept)> {
    let who = match r.team {
        Team::College(p) => people::Who::Prog(p),
        Team::Nfl(t) => people::Who::Club(t),
        _ => return None,
    };
    let dept = match r.role {
        CastRole::Strength => Dept::Strength,
        CastRole::Trainer => Dept::Medical,
        CastRole::Academic if matches!(r.team, Team::College(_)) => Dept::Academic,
        _ => return None,
    };
    let s = people::support_of(w, who);
    let st = dept.post(s).clone();
    (!st.name.is_empty()).then_some((st, who, dept))
}

fn area_of(d: Dept) -> Area {
    match d {
        Dept::Strength => Area::Strength,
        Dept::Medical => Area::Medical,
        Dept::Academic => Area::Academic,
        Dept::Analytics => Area::Analytics,
        Dept::Engagement => Area::Engagement,
    }
}

/// The man your trainer asks to rest in this meeting, when it's his ask.
fn rest(s: Option<&Scene>) -> Option<u32> {
    s.filter(|s| s.kind == SceneKind::Proposal && s.c == 2).map(|s| s.b as u32)
}

/// One of your support staff: what rides on it and who decides by his job
/// and the rules, his years and his department against the level's, the
/// men out of work who could take his job, and whose man he is.
fn support(w: &World, s: Option<&Scene>, him: Them, r: CastRef) -> Option<Leverage> {
    let team = Team::seat(w)?;
    if r.team != team {
        return None;
    }
    let p = cast::get(w, r);
    let college = matches!(team, Team::College(_));
    let mut f = Vec::new();
    let years = (w.year - p.since).max(0);
    let job = p.title.to_lowercase();
    push(
        &mut f,
        Part::Case,
        0.0,
        match years {
            0 => format!("you're in your first year as {job} here"),
            1 => format!("you've been {job} here one year"),
            n => format!("you've been {job} here {n} years"),
        },
    );
    let head = head_of(w, r);
    if let Some((st, who, dept)) = &head {
        if let Some(t) = departments::typical_head(w, *who, area_of(*dept)) {
            let d = st.rating as f64 - t;
            if d >= DEPT_OFF {
                push(&mut f, Part::Case, DEPT_BY, "you're known as one of the best at your job at this level");
            } else if d <= -DEPT_OFF {
                push(&mut f, Part::Case, -DEPT_BY, "your department is behind most at this level, and people know it");
            }
        }
        let free = w
            .support_market
            .free
            .iter()
            .filter(|x| x.dept == *dept && x.who.rating >= st.rating && x.out >= w.year - 1)
            .count();
        if free >= FREE_MANY {
            push(&mut f, Part::YourWayOut, -FREE_BY, "good people at your job are out of work and looking");
        }
        let age = if st.born > 0 { (w.year - st.born).max(0) as u32 } else { p.age };
        if age >= OLD {
            push(&mut f, Part::Needs, -NEEDS_BY, format!("at {age}, another job like this is hard to come by"));
        }
    } else if p.age >= OLD {
        push(&mut f, Part::Needs, -NEEDS_BY, format!("at {}, another job like this is hard to come by", p.age));
    }
    let me = makeup::your_coach(w);
    let head_coach = you_head(w);
    // Your say on her job and whether this talk touches it (talk direction
    // lane TD11, items 23 and 24).
    let whose = reach::whose(w, r);
    let touched = whose != reach::Whose::Out && reach::touched(w, s, him, r);
    // Above you on paper: her read of your sway upstairs, not the org
    // chart alone.
    let above = |f: &mut Vec<Factor>, who: &str| match whose {
        reach::Whose::Through(x) => push(f, Part::Say, reach::reach_by(x, ABOVE_BY), reach::reach_words(x, who)),
        _ => push(f, Part::Say, ABOVE_BY, format!("you answer to {who}, not to him")),
    };
    let (stake, decides, frame, on_the_line) = match r.role {
        // A week off he asks for a man who can play is no medical hold:
        // the coach decides it (`proposals`, the rest).
        CastRole::Trainer if rest(s).is_some() => {
            (
                "the week off you're asking the coach for, on a player cleared to play: no medical hold, but the coach's own call"
                    .to_string(),
                Decides::You,
                Frame::After,
                false,
            )
        }
        // The trainer's call on a player's health is his and the doctors'
        // by rule; he can't be hired or fired by the head coach alone.
        CastRole::Trainer => {
            push(
                &mut f,
                Part::Say,
                RULES_BY,
                if college {
                    "by the NCAA's rules a coach can't overrule a medical hold, and he can't hire or fire you on his own"
                } else {
                    "a player's medical calls are the doctors' and yours, and the league's concussion rules put an independent doctor on the sideline: he can't overrule them"
                },
            );
            // An NFL club's trainer works for the club: his job can ride on
            // a talk about his work, the medical calls never do.
            if touched {
                if let reach::Whose::Through(x) = whose {
                    push(&mut f, Part::Say, reach::reach_by(x, ABOVE_BY), reach::reach_words(x, "the club"));
                }
                (
                    "your job; the medical calls stay yours and the doctors'".to_string(),
                    Decides::Above,
                    Frame::Job,
                    true,
                )
            } else {
                ("the calls on his players' health".to_string(), Decides::Rules, Frame::Rules, false)
            }
        }
        // Academic support works the eligibility rules and answers to the
        // athletic department (a high school's counselor to the principal).
        // A head coach who wants the academic director gone can usually get
        // it done through the athletic director, by his hand there (item
        // 24); eligibility itself stays the rules'.
        CastRole::Academic => {
            if college {
                above(&mut f, "the athletic department");
                if let Team::College(p) = team
                    && let Some((by, words)) = reach::grades_case(w, p)
                {
                    push(&mut f, Part::Case, by, words);
                }
            } else {
                push(
                    &mut f,
                    Part::Say,
                    ABOVE_BY,
                    "you answer to the principal, not to him, and eligibility is the state association's rules",
                );
            }
            if touched {
                ("your job; eligibility itself stays the NCAA's rules".to_string(), Decides::Above, Frame::Job, true)
            } else {
                (
                    "his players' eligibility: their grades and their progress".to_string(),
                    Decides::Rules,
                    Frame::Rules,
                    false,
                )
            }
        }
        // Communications, the cap manager and an NFL club's scouting
        // director answer above the head coach.
        CastRole::Comms | CastRole::CapManager => {
            above(
                &mut f,
                if matches!(team, Team::Nfl(_)) { "the club's front office" } else { "the athletic department" },
            );
            let stake = if touched { "your job" } else { "how you work with him" };
            (stake.to_string(), Decides::Above, Frame::Job, touched)
        }
        CastRole::Personnel if matches!(team, Team::Nfl(_)) => {
            above(&mut f, "the general manager");
            let stake = if touched { "your job" } else { "how you work with him" };
            (stake.to_string(), Decides::Above, Frame::Job, touched)
        }
        // The strength coach, operations, the chief of staff and a
        // college's personnel director are the head coach's own picks.
        _ => {
            let mut on = false;
            if head_coach {
                let his_man = head.as_ref().and_then(|h| h.0.coach);
                if his_man.is_some() && his_man == me {
                    push(&mut f, Part::Say, YOUR_MAN_BY, "you came here with him: you're his man");
                } else if takeover_on(w) {
                    on = true;
                    push(
                        &mut f,
                        Part::YourWayOut,
                        -OLD_MAN_BY,
                        "a new head coach usually brings his own man for your job, and he's new here",
                    );
                }
            }
            on |= s.is_some_and(|s| s.kind == SceneKind::Firing) || touched;
            let stake =
                if on { "your job".to_string() } else { "your standing with him: your pay, your say".to_string() };
            (stake, if head_coach { Decides::You } else { Decides::Above }, Frame::Job, on)
        }
    };
    Some(build(him, stake, decides, on_the_line, f, frame))
}

// ---------------------------------------------------------------------------
// Coaches elsewhere: a candidate, a peer, a high school coach.

/// The open interview with him, if any.
fn interview_of(w: &World, c: usize) -> Option<&Scene> {
    w.folk.scenes.iter().find(|s| s.kind == SceneKind::Interview && !s.done && s.a == c as u64)
}

/// A candidate in an interview for your staff: the job rides on it, it
/// takes you both, and his record, his job or none, his market, the men out
/// of work and how soon you need it filled set his hand.
fn candidate(w: &World, s: Option<&Scene>, c: usize) -> Option<Leverage> {
    let sc = s.filter(|s| s.kind == SceneKind::Interview && s.a == c as u64).or_else(|| interview_of(w, c))?;
    let role = staffing::role_from(sc.b);
    let co = &w.coaches[c];
    let seat = Team::seat(w)?;
    let mut f = Vec::new();
    match co.job {
        // A graduate assistant, analyst or quality-control coach elsewhere:
        // a post to go back to, and this would be his first full-time job.
        None if co.junior_now().is_some() => {
            if let Some(j) = co.junior_now() {
                let at = crate::world::front_office::market::employer_name(w, j.employer);
                push(
                    &mut f,
                    Part::WayOut,
                    -POST_BY,
                    format!("you're a {} at {at}: this would be your first full-time job", j.post.name()),
                );
            }
        }
        Some(job) => {
            let team = Team::from_employer(job.employer);
            his_record(w, c, team, job.role, &mut f, true);
            push(&mut f, Part::WayOut, EMPLOYED_BY, "you have a job of your own: you don't need this one");
            if let Some(x) = courted(w, c) {
                push(&mut f, Part::WayOut, COURTED_BY, x);
            }
            match crate::world::staff::pay::heat_place(w, c) {
                Some(p) if p < WANTED => push(
                    &mut f,
                    Part::WayOut,
                    MARKET_BY,
                    "your name is among the hottest at your job: other schools would want you",
                ),
                Some(p) if p >= super::leverage::COLD => {
                    push(&mut f, Part::WayOut, -MARKET_BY, "few schools would come after you right now")
                }
                _ => {}
            }
        }
        None => {
            if let Some(last) = co.history.last() {
                let at = crate::world::front_office::market::employer_name(w, last.employer);
                push(
                    &mut f,
                    Part::Case,
                    record_by(last.wins, last.losses),
                    format!(
                        "you were the {} at {at} through {}, {}-{} in your time there",
                        last.role.name(),
                        last.to,
                        last.wins,
                        last.losses
                    ),
                );
            }
            push(&mut f, Part::WayOut, -OUT_OF_WORK_BY, "you're out of work, and this is a job");
        }
    }
    if openings(w, role, seat) >= OPEN_MANY {
        push(&mut f, Part::WayOut, OPEN_BY, "jobs like this one are open at other schools right now");
    }
    let e = seat.employer();
    if free_coaches(w, role, standing_at(w, c, e), e) >= FREE_MANY {
        push(&mut f, Part::YourWayOut, -FREE_BY, "good coaches who've done this job are out of work and looking");
    }
    let to_camp = w.today.days_to(w.dates.fall_camp);
    if (0..=CAMP_SOON).contains(&to_camp) {
        push(&mut f, Part::Clock, CAMP_BY, "camp opens soon, and he still has the job to fill");
    }
    let case = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    say(w, case, &mut f);
    let age = co.age_on(w.today);
    if age >= OLD {
        push(&mut f, Part::Needs, -NEEDS_BY, format!("at {age}, another job like this is hard to come by"));
    }
    let home = match seat {
        Team::College(p) => Some(w.programs[p].state),
        Team::High(h) => Some(w.high_schools[h].state),
        _ => None,
    };
    if home.is_some() && co.home_state == home && co.job.is_none_or(|j| team_state(w, j.employer) != home) {
        push(&mut f, Part::Needs, -NEEDS_BY, "this job would bring your family home");
    }
    let stake = format!("the {} job on his staff", role.name());
    Some(build(Them::Coach(c), stake, Decides::Both, true, f, Frame::After))
}

/// The state a team plays in.
fn team_state(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::College(p) => Some(w.programs[p].state),
        Employer::HighSchool(h) => Some(w.high_schools[h].state),
        _ => None,
    }
}

/// A coach at another program: a college coach calling you (the high school
/// coach) about your player, a coach you know calling with a player, a
/// reference on a man you'd hire, or a peer.
fn other_coach(w: &World, s: Option<&Scene>, him: Them) -> Option<Leverage> {
    match s.map(|s| s.kind) {
        Some(SceneKind::CollegeCall) => college_call(w, s?, him),
        Some(SceneKind::Backchannel) if s.is_some_and(|s| s.a != 0) => with_a_player(w, s?, him),
        Some(SceneKind::Reference) => {
            let Them::Coach(c) = him else { return None };
            let mut l = peer(w, c)?;
            l.stake = "your word on a coach you know, given as fairly as you would".into();
            l.decides = Decides::Him;
            Some(l)
        }
        _ => match him {
            Them::Coach(c) => peer(w, c),
            _ => None,
        },
    }
}

/// A coach at another program, by his name and his team against yours.
fn peer(w: &World, c: usize) -> Option<Leverage> {
    let me = makeup::your_coach(w)?;
    let co = w.coaches.get(c)?;
    let mut f = Vec::new();
    if let Some(job) = co.job {
        let team = Team::from_employer(job.employer);
        let (a, b) = record_back(w, team);
        if a + b > 0 {
            push(
                &mut f,
                Part::Case,
                record_by(a, b),
                format!("{} is {a}-{b} over its last {} seasons", team.name(w), SEASONS_BACK),
            );
        }
    }
    // Both names as his level sees them (his job, or the last he had).
    let by = match co.job.map(|j| j.employer).or_else(|| co.history.last().map(|x| x.employer)) {
        Some(e) => name_by(standing_at(w, c, e), standing_at(w, me, e)),
        None => name_by(co.reputation, w.coaches[me].reputation),
    };
    if by > 0.0 {
        push(&mut f, Part::Say, by, "your name in the game is bigger than his");
    } else if by < 0.0 {
        push(&mut f, Part::Say, by, "his name in the game is bigger than yours");
    }
    if let (Some(j), Some(Team::College(mine))) = (co.job, Team::seat(w))
        && let Employer::College(his) = j.employer
    {
        let d = w.programs[his].prestige - w.programs[mine].prestige;
        if d >= STEP {
            push(&mut f, Part::Say, STEP_BY, "your program is a bigger one than his");
        } else if d <= -STEP {
            push(&mut f, Part::Say, -STEP_BY, "his program is a bigger one than yours");
        }
    }
    Some(build(
        Them::Coach(c),
        "nothing of yours: he's a peer at another program".into(),
        Decides::Him,
        false,
        f,
        Frame::Peer,
    ))
}

/// A kid's standing in a recruitment: his stars, and how many schools want
/// him. Plus helps whoever holds him.
fn kid_held(w: &World, i: usize, f: &mut Vec<Factor>) {
    let x = &w.people[i];
    let spot = words::spot(x.player.position);
    match x.stars {
        n if n >= 4 => {
            push(f, Part::Case, BLUE_CHIP_BY, format!("{}, a {n}-star {spot}, is one every school wants", x.name))
        }
        3 => push(f, Part::Case, THREE_STAR_BY, format!("{}, a 3-star {spot}, has real interest", x.name)),
        _ => push(f, Part::Case, -FEW_WANT_BY, format!("few schools are after {}, a {spot}", x.name)),
    }
    let offers = x.cal.offers.len() + x.cal.early_offers.len();
    if offers >= OFFERS_MANY {
        push(f, Part::WayOut, OFFERS_BY, format!("{} holds {offers} offers", x.name));
    }
}

/// A college coach calls you, the high school coach, about your player: he's
/// after your word on him and your help, and the kid and his family decide.
fn college_call(w: &World, s: &Scene, him: Them) -> Option<Leverage> {
    let i = crate::world::folk::person(w, s.a as u32)?;
    let kid = w.people[i].name.clone();
    let prog = match him {
        Them::Coach(c) => w.coaches.get(c).and_then(|x| x.job).and_then(|j| match j.employer {
            Employer::College(p) => Some(p),
            _ => None,
        }),
        Them::Drawn(_, p) => Some(p as usize).filter(|&p| p < w.programs.len()),
        _ => None,
    }
    .or_else(|| Some(s.b as usize).filter(|&p| p < w.programs.len()))?;
    let mut f = Vec::new();
    // His program against the other schools after the kid.
    let mine = w.programs[prog].prestige;
    let others: Vec<usize> =
        crate::world::front_office::college::race_at(w, i).into_iter().map(|x| x.0).filter(|&p| p != prog).collect();
    if others.iter().any(|&p| w.programs[p].prestige - mine >= STEP) {
        push(&mut f, Part::Case, -STEP_BY, format!("{kid} holds offers from bigger programs than yours"));
    } else if !others.is_empty() && others.iter().all(|&p| mine - w.programs[p].prestige >= STEP) {
        push(&mut f, Part::Case, STEP_BY, format!("your program is the biggest after {kid}"));
    }
    // His old players from your school on his roster: history with you.
    if let Some(Team::High(h)) = Team::seat(w) {
        let n = w.programs[prog].roster.iter().filter(|&&k| w.people[k].hs == h).count();
        match n {
            0 => {}
            1 => push(&mut f, Part::Cost, PIPELINE_ONE_BY, "one of his old players is on your roster"),
            n => push(&mut f, Part::Cost, PIPELINE_BY, format!("{n} of his old players are on your roster")),
        }
    }
    Some(build(
        him,
        format!("your shot at {kid}"),
        Decides::Others("the kid and his family decide it, and his high school coach's word counts with them"),
        true,
        f,
        Frame::After,
    ))
}

/// A coach you know calls with a player he'd steer your way.
fn with_a_player(w: &World, s: &Scene, him: Them) -> Option<Leverage> {
    let i = crate::world::folk::person(w, s.a as u32)?;
    let mut f = Vec::new();
    kid_held(w, i, &mut f);
    let stake = format!("{}'s next step, and where you steer him", w.people[i].name);
    Some(build(
        him,
        stake,
        Decides::Others("the kid decides it, and your word counts with him"),
        false,
        f,
        Frame::Holds,
    ))
}

/// A high school coach, when you're at a college or a club: his players,
/// the schools after them, his old players on your roster, and his own
/// hopes of a college job.
fn hs_coach(w: &World, c: usize) -> Option<Leverage> {
    let Some(Team::High(h)) = makeup::coach_team(w, c) else { return None };
    let mut f = Vec::new();
    let roster = Team::High(h).roster(w);
    let best = roster.iter().copied().max_by(|&a, &b| {
        let (x, y) = (&w.people[a], &w.people[b]);
        x.stars.cmp(&y.stars).then(y.class_of.cmp(&x.class_of)).then(b.cmp(&a))
    });
    match best {
        Some(i) if w.people[i].stars >= 3 => {
            kid_held(w, i, &mut f);
            let more = roster.iter().filter(|&&k| k != i && w.people[k].stars >= 3).count();
            if more > 0 {
                push(
                    &mut f,
                    Part::Case,
                    THREE_STAR_BY,
                    format!("you have {} more colleges are after", plural(more, "player", "players")),
                );
            }
        }
        _ => push(&mut f, Part::Case, -BLUE_CHIP_BY, "you have no player most colleges are after right now"),
    }
    let (a, b) = record_back(w, Team::High(h));
    if a + b > 0 {
        push(
            &mut f,
            Part::Case,
            record_by(a, b) * 0.5,
            format!("your team is {a}-{b} over its last {SEASONS_BACK} seasons"),
        );
    }
    // Your program's roster: his old players, a pipeline that breaks with
    // him.
    if let Some(team @ (Team::College(_) | Team::Nfl(_))) = Team::seat(w) {
        let n = team.roster(w).into_iter().filter(|&k| w.people[k].hs == h).count();
        match n {
            0 => {}
            1 => push(&mut f, Part::Cost, PIPELINE_ONE_BY, "one of your old players is on his roster"),
            n => push(
                &mut f,
                Part::Cost,
                PIPELINE_BY,
                format!("{n} of your old players are on his roster: a pipeline he'd lose with you"),
            ),
        }
    }
    if makeup::makeup(w, Them::Coach(c)).ambition >= AMBITIOUS {
        push(&mut f, Part::Needs, -NEEDS_BY, "you'd like a college job one day, and a man like him could help");
    }
    Some(build(
        Them::Coach(c),
        "your players' recruitment".into(),
        Decides::Others("your players and their families decide it, and your word counts with them"),
        false,
        f,
        Frame::Holds,
    ))
}

// ---------------------------------------------------------------------------
// A recruit's circle, scouts, prospects.

/// A recruit's circle: a trainer calling with a kid, a feeder coach or the
/// youth league's man with the boys they send up.
fn circle(w: &World, s: Option<&Scene>, him: Them) -> Option<Leverage> {
    match him {
        Them::Cast(r, _) if matches!(r.role, CastRole::Feeder | CastRole::Youth) => {
            let mut f = Vec::new();
            let team = Team::seat(w)?;
            let (a, b) = record_back(w, team);
            // A program that wins keeps its own boys; one that loses loses
            // them to the private schools and the programs across town.
            let by = -record_by(a, b);
            if a + b > 0 && by != 0.0 {
                let words = if by < 0.0 {
                    format!("his program is {a}-{b} over its last {SEASONS_BACK} seasons: boys want to play there")
                } else {
                    format!("his program is {a}-{b} over its last {SEASONS_BACK} seasons: boys look elsewhere")
                };
                push(&mut f, Part::YourWayOut, by, words);
            }
            Some(build(
                him,
                "the boys you send up to his program".into(),
                Decides::Others("the boys and their families decide it, and your word counts with them"),
                false,
                f,
                Frame::Holds,
            ))
        }
        _ => {
            let s = s.filter(|s| s.a != 0)?;
            with_a_player(w, s, him)
        }
    }
}

/// Another club's scout: his read in his club's room, and what your
/// program's prospects mean to him.
fn scout(w: &World, him: Them) -> Option<Leverage> {
    let mut f = Vec::new();
    let seat = Team::seat(w)?;
    if matches!(seat, Team::Nfl(_)) {
        return Some(build(him, "what each club learns from the other".into(), Decides::Him, false, f, Frame::Peer));
    }
    let on_boards =
        seat.roster(w).into_iter().filter(|&k| w.people[k].cal.draft_read.is_some_and(|r| r.round <= 7)).count();
    if on_boards == 0 {
        push(
            &mut f,
            Part::YourWayOut,
            PROSPECTS_BY,
            "the boards have none of his players drafted: your look is one his players rarely get",
        );
    } else if on_boards >= PROSPECTS_MANY {
        push(
            &mut f,
            Part::YourWayOut,
            -PROSPECTS_BY,
            format!("the boards have {on_boards} of his players drafted: every club wants into his building"),
        );
    }
    Some(build(
        him,
        "his players' place on your club's board".into(),
        Decides::Others("your club's room decides it, and your read counts there"),
        false,
        f,
        Frame::Holds,
    ))
}

/// A draft prospect, when you're an NFL coach: where the boards have him,
/// and whether this talk counts toward it.
fn prospect(w: &World, s: Option<&Scene>, id: u32) -> Option<Leverage> {
    let i = crate::world::folk::person(w, id)?;
    let x = &w.people[i];
    let mut f = Vec::new();
    match x.cal.draft_read.map(|r| r.round) {
        Some(1) => push(&mut f, Part::Case, ROUND_ONE_BY, "the boards have you going in the first round"),
        Some(2..=3) => push(&mut f, Part::Case, DAY_TWO_BY, "the boards have you going on the second day"),
        Some(4..=5) => push(&mut f, Part::Case, 0.0, "the boards have you in the middle rounds"),
        Some(6..=7) => push(&mut f, Part::Case, -LATE_BY, "the boards have you going late, if at all"),
        _ => push(&mut f, Part::Case, -UNDRAFTED_BY, "the boards don't have you drafted"),
    }
    let on_the_line =
        s.is_some_and(|s| matches!(s.kind, SceneKind::CombineTalk | SceneKind::DraftTalk) && s.a == id as u64);
    Some(build(
        Them::Player(id),
        "where his club takes you in the draft".into(),
        Decides::Others("his club decides it in its draft room"),
        on_the_line,
        f,
        Frame::After,
    ))
}

// ---------------------------------------------------------------------------
// The rules: officials and compliance.

/// An official: the call is the crew's, and he answers to his league's
/// office, not to you.
fn official(w: &World, him: Them) -> Leverage {
    let mut f = Vec::new();
    let office = match Team::seat(w) {
        Some(Team::Nfl(_)) => "the league's officiating office",
        Some(Team::College(_)) => "the conference's coordinator of officials",
        _ => "the state association",
    };
    push(&mut f, Part::Say, RULES_BY, format!("you answer to {office}, not to him"));
    push(
        &mut f,
        Part::Cost,
        ABOVE_BY,
        "argue a call past a point and it's a flag on him: unsportsmanlike conduct, 15 yards",
    );
    build(him, "the call on the field".into(), Decides::Rules, false, f, Frame::Rules)
}

/// Compliance: what the program may do under the rules, his line to the
/// athletic director, and a case at the program.
fn compliance(w: &World, him: Them) -> Leverage {
    let mut f = Vec::new();
    // The NCAA's or the Commission's investigator on your case (infractions
    // lane IF6): their own staff's rules, and the case is theirs to make.
    if crate::world::infractions::yours::is_investigator(him) {
        let body = crate::world::infractions::yours::investigator_body(w, him);
        push(
            &mut f,
            Part::Say,
            RULES_BY,
            format!("you work for {body}'s enforcement staff: you answer to its rules, not to him"),
        );
        return build(him, format!("{body}'s case at his program"), Decides::Rules, false, f, Frame::Rules);
    }
    push(&mut f, Part::Say, RULES_BY, "you answer to the athletic director and the rules, not to him");
    if let Some(org) = crate::world::infractions::your_org(w) {
        let mut open = false;
        let mut last: Option<i32> = None;
        for (_, c) in crate::world::infractions::cases_at(w, org) {
            if !c.ruled {
                open = true;
            } else if !c.penalties.is_empty() {
                last = Some(last.map_or(c.year, |y: i32| y.max(c.year)));
            }
        }
        if open {
            push(&mut f, Part::Cost, CASE_OPEN_BY, "there's an open case at the program, so every call is watched");
        }
        if let Some(y) = last.filter(|&y| w.year - y <= RULED_YEARS) {
            push(
                &mut f,
                Part::Cost,
                CASE_OPEN_BY,
                format!("the program was punished in {y}, so another case would hit harder"),
            );
        }
    }
    build(him, "what the program may do under the rules".into(), Decides::Rules, false, f, Frame::Rules)
}

// ---------------------------------------------------------------------------
// Another school hiring you.

/// Another school's or club's people when they're hiring you: their job
/// against yours, your market and the men out of work they could hire.
fn hiring(w: &World, him: Them, r: CastRef) -> Option<Leverage> {
    if !matches!(
        r.role,
        CastRole::AthleticDirector
            | CastRole::President
            | CastRole::Principal
            | CastRole::SchoolAd
            | CastRole::Superintendent
            | CastRole::Owner
            | CastRole::OwnerKin
            | CastRole::TeamPresident
    ) {
        return None;
    }
    let me = makeup::your_coach(w)?;
    let you = &w.coaches[me];
    let mut f = Vec::new();
    let e = r.team.employer();
    if free_coaches(w, Role::HeadCoach, standing_at(w, me, e), e) >= FREE_MANY {
        push(&mut f, Part::WayOut, FREE_BY, "good head coaches are out of work and looking");
    }
    match you.job {
        Some(_) => {
            push(&mut f, Part::YourWayOut, -EMPLOYED_BY, "he has a job, so he doesn't need yours");
            if crate::world::staff::hot_seat::feel(w, me) >= SEAT_HOT {
                push(&mut f, Part::YourWayOut, EMPLOYED_BY, "his seat is hot where he is");
            }
        }
        None => push(&mut f, Part::YourWayOut, OUT_OF_WORK_BY, "he's out of work: he needs a job"),
    }
    if let Some(m) = super::leverage::market(w, me) {
        match m {
            "wanted" => {
                push(&mut f, Part::YourWayOut, -MARKET_BY, "his name is among the hottest: other schools want him too")
            }
            "cold" => push(&mut f, Part::YourWayOut, MARKET_BY * 0.5, "few schools are after him"),
            _ => {}
        }
    }
    if let (Team::College(his), Some(Team::College(mine))) = (r.team, Team::seat(w)) {
        let d = w.programs[his].prestige - w.programs[mine].prestige;
        if d >= STEP {
            push(&mut f, Part::Case, STEP_BY, "your job is a step up from his");
        } else if d <= -STEP {
            push(&mut f, Part::Case, -STEP_BY, "your job is a step down from his");
        }
    }
    let (a, b) = record_back(w, r.team);
    if a + b > 0 {
        push(&mut f, Part::Case, 0.0, format!("your team is {a}-{b} over its last {SEASONS_BACK} seasons"));
    }
    Some(build(him, "your head coaching job: whether he's your man".into(), Decides::Both, false, f, Frame::Holds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_reads_winning_or_losing_only_past_the_bars() {
        assert_eq!(record_by(0, 0), 0.0);
        assert_eq!(record_by(6, 4), RECORD_BY);
        assert_eq!(record_by(4, 6), -RECORD_BY);
        assert_eq!(record_by(5, 5), 0.0);
    }

    #[test]
    fn a_bigger_name_counts_more_the_further_apart() {
        assert_eq!(name_by(12.0, 11.0), 0.0);
        assert_eq!(name_by(13.0, 11.0), NAME_BY);
        assert_eq!(name_by(7.0, 11.0), -2.0 * NAME_BY);
    }
}
