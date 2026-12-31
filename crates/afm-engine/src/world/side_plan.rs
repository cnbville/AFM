//! Your own side's plan (the coordinator's desk, lane DK1,
//! `docs/design/coordinator-desk.md`): a coordinator builds one side of the
//! week's plan and his head coach has his say on it.
//!
//! Which side is yours is `World::plan_sides`. The plan goes in over three
//! mornings from the day the draft is on your desk, and the head coach reads
//! all of it on the fourth (`days`): Monday to Thursday for a Saturday game,
//! Wednesday to Saturday for a Sunday one. Nothing here stops Continue: what
//! you skip goes in as your position coaches drew it.
//!
//! He asks for the five things a week's plan leans on (`game::week::Part`),
//! so every wish changes what your team shows and can be counted in the play
//! log afterwards. He reads the same film and men the plan is made from, and
//! adds an idea of his own, the room he came up in, his style and what your
//! games have shown him (`his_read`). He asks where that sits far enough
//! from your plan for a man like him (`bar`): one with his hand in
//! everything asks most weeks, one who leaves the plan to his coordinators
//! seldom does.
//!
//! You do it his way (`his_way`), or you make your case once (`case`): he
//! weighs your men's numbers, your side's last season and how far he trusts
//! you (`weigh`), and says yes, meets you halfway or says no. What you leave
//! alone goes in his way for nothing. Keeping your own against his wish
//! (`keep`, or a change of yours on the week's plan) costs some of his trust
//! on the morning he signs the plan off, and he may put his own back
//! (`settle`). A change made behind his back after that is his to find on
//! game day. After the game he says what he thinks, read off the snaps that
//! went your way (`word`).
//!
//! Only your own seat has any of this: every AI team's plan is made as it
//! always was. Every size here is Claude's pick (proposed, not confirmed).

use super::World;
use super::coach::{Employer, Group};
use super::desk::{Answer as Reply, act};
use super::folk::{Team, boss};
use super::plan_back;
use super::plans::{self, Next, WeekMade};
use super::staff::side_read::side_of;
use crate::calendar::{Date, Level};
use crate::game::GameTeam;
use crate::game::stats::GameStats;
use crate::game::week::{Part, WeekPlan, Why, step_of};
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::text::upper_first;

/// What he said to your case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Answer {
    Yes,
    /// He settles for a part of it.
    Half,
    No,
}

/// How a wish ended on the morning he signed the plan off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    /// His way, or the part of it he settled for.
    His,
    /// Your way, with his yes.
    Yours,
    /// Your way against his wish, and he let it stand.
    Stands,
    /// Your way against his wish, and he put his own back in.
    Overruled,
}

/// One thing your head coach wanted in a game's plan.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Wish {
    pub part: Part,
    /// The plan's step when he asked, the step he wanted, and the one he
    /// settles for (`Part::says`).
    pub from: i8,
    pub want: i8,
    pub to: i8,
    /// The morning he asked, and the one it is settled on.
    pub asked: Date,
    pub due: Date,
    /// Why he wants it, in his own words.
    pub why: Vec<String>,
    /// He asked as he read the finished plan, about a change of yours.
    pub late: bool,
    /// You made your case: his answer, and what he said.
    pub answer: Option<(Answer, String)>,
    /// You kept your own against it.
    pub kept: bool,
    /// How it ended, and what he said then (empty: nothing to say).
    pub end: Option<(End, String)>,
    /// The share of your snaps this season that showed the part, as he
    /// signed the plan off.
    pub usual: Option<f32>,
    /// His letter (`desk::Mail::id`); 0 when your position coaches had the
    /// plan that week.
    pub letter: u64,
}

impl Wish {
    /// Which way he wants it moved: +1 for more of the part, -1 for less.
    fn way(&self) -> i8 {
        (self.want - self.from).signum()
    }

    /// Whether a plan's step gives him what he settles for.
    pub fn met(&self, now: i8) -> bool {
        if self.way() > 0 { now >= self.to } else { now <= self.to }
    }

    /// How far a plan's step is from what he settles for.
    fn short(&self, now: i8) -> f64 {
        if self.met(now) { 0.0 } else { (self.to - now).abs() as f64 }
    }

    /// Whether it still waits for the morning he signs the plan off.
    pub fn open(&self) -> bool {
        self.end.is_none()
    }

    /// He heard you out and it isn't what the plan has: a no, or halfway.
    fn heard(&self) -> Option<Answer> {
        self.answer.as_ref().map(|a| a.0).filter(|&a| a != Answer::Yes)
    }
}

/// What he said about the plan after the game.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Word {
    pub part: Part,
    pub text: String,
    /// What it did to his trust in you.
    pub by: f32,
}

/// What your head coach wanted in one game's plan.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Asked {
    pub game: Date,
    pub opp: usize,
    /// The head coach (coach index).
    pub by: usize,
    pub wishes: Vec<Wish>,
    /// The morning he signed the plan off, and its step on each part then.
    pub signed: Option<(Date, [i8; 5])>,
    /// The parts you moved away from him after that.
    pub behind: Vec<Part>,
    /// What he said after the game.
    pub words: Vec<Word>,
}

/// How many games' wishes are kept (as many as the plan's look back).
const KEEP: usize = 6;

/// The side you run (0 offense, 1 defense) and the head coach you run it
/// for: None for a head coach and a position coach, and while another man
/// leads your team on game day (he is gone, suspended or out), who leaves
/// the plan to its coordinators.
pub fn yours(w: &World) -> Option<(usize, usize)> {
    let side = side_of(w.your_role()?)?;
    let hc = w.your_boss()?;
    (w.seat_leader() == Some(hc)).then_some((side, hc))
}

/// The man who leads your team in your head coach's place, for a coordinator:
/// his stand-in while he is suspended or out, the interim once he is gone.
/// None while your head coach leads it, or nobody does.
pub fn stand_in(w: &World) -> Option<usize> {
    side_of(w.your_role()?)?;
    w.seat_leader().filter(|&c| w.your_boss() != Some(c))
}

fn side_of_part(p: Part) -> usize {
    if p.offense() { 0 } else { 1 }
}

// ------------------------------------------------------------- the week's days

/// The mornings a game's plan goes in on: your three (`WORK`), and the one
/// your head coach signs it off on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Days {
    pub work: [Date; 3],
    pub sign: Date,
}

/// What each of your three mornings is for, and the parts of the call sheet
/// it covers (`plans::PARTS`). Real staffs put a plan in by the down: the
/// base downs first, then third down, then the red zone and the short yards.
pub const WORK: [(&str, &[usize]); 3] =
    [("First and second down", &[0, 1]), ("Third down", &[2]), ("Red zone, clock and shots", &[3, 4, 5])];

/// The days for a game: they start the morning the draft is on your desk
/// (`plans::ready_day`) and end the day before the game at the latest, so a
/// short week puts two on one morning.
pub fn days(w: &World, n: &Next) -> Days {
    let eve = n.date.add(-1);
    let first = plans::ready_day(w, n).min(eve);
    let sign = first.add(3).min(eve);
    let last = sign.add(-1).max(first);
    Days { work: [first, first.add(1).min(last), first.add(2).min(last)], sign }
}

/// This week's wishes: the ones for your next game.
pub fn this_week(w: &World) -> Option<&Asked> {
    let n = plans::next_game(w)?;
    let (_, hc) = yours(w)?;
    index(w, &n, hc).map(|i| &w.plans.asks[i])
}

fn index(w: &World, n: &Next, hc: usize) -> Option<usize> {
    w.plans.asks.iter().position(|a| a.game == n.date && a.opp == n.opp && a.by == hc)
}

/// The first wish of this week's that waits for you: open, not in the plan,
/// and you neither won it nor kept your own against it.
pub fn waiting(w: &World) -> Option<(&Asked, &Wish)> {
    let n = plans::next_game(w)?;
    let a = this_week(w)?;
    let yours = |x: &&Wish| x.kept || matches!(x.answer, Some((Answer::Yes, _)));
    let mut open = a.wishes.iter().filter(|x| x.open() && !yours(x)).peekable();
    open.peek()?;
    let plan = plans::week_plan(w, &plans::our_team(w)?, &n);
    open.find(|x| !x.met(plan.level(x.part))).map(|x| (a, x))
}

/// Whether your position coaches have the plan this week: they do what he
/// asks without a word to you.
fn handed(w: &World, n: &Next) -> bool {
    let l = &w.plans.levers;
    l.is_handed(plans::PLAN_LEVER, n.date) || l.is_off(plans::PLAN_LEVER, w.season_now())
}

// ----------------------------------------------------------- what he can see

/// Your own snaps this season with a part of the plan and without it: the
/// numbers you both argue from. First and second downs outside the red zone,
/// where the down and the field don't make the call for you.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Split {
    /// Snaps, and yards a play, with it.
    pub with: (u32, f64),
    /// The same without it.
    pub without: (u32, f64),
    /// How far your side did better with it, in standard errors: on defense
    /// fewer yards is better.
    pub z: f64,
}

/// Snaps on each side of the split before it says anything.
const FEW: u32 = 15;

/// The spread of a play's yards a small split is read with, and the snaps
/// that prior counts for.
const PLAY_SD: f64 = 8.0;
const PLAY_PRIOR: f64 = 40.0;

impl Split {
    /// Enough snaps both ways to go by.
    pub fn known(&self) -> bool {
        self.with.0 >= FEW && self.without.0 >= FEW
    }

    /// The share of the snaps that showed it.
    fn share(&self) -> Option<f32> {
        let all = self.with.0 + self.without.0;
        (all > 0).then(|| self.with.0 as f32 / all as f32)
    }
}

pub fn split(w: &World, p: Part) -> Split {
    let (mut n, mut sum, mut sq) = ([0u32; 2], [0.0f64; 2], [0.0f64; 2]);
    for (g, mine) in plans::own_games(w) {
        let ours = g.stats.plays.iter().filter(|r| (r.offense == mine) == p.offense() && r.offense < 2);
        for r in ours.filter(|r| plans::scout_counts(r) && r.down <= 2 && r.yardline_100 > 20.0) {
            if let Some(on) = p.showed(r) {
                let k = on as usize;
                n[k] += 1;
                sum[k] += r.yards;
                sq[k] += r.yards * r.yards;
            }
        }
    }
    let mean = [0, 1].map(|k| sum[k] / n[k].max(1) as f64);
    let mut s = Split { with: (n[1], mean[1]), without: (n[0], mean[0]), z: 0.0 };
    if s.known() {
        let spread: f64 = (0..2).map(|k| sq[k] - sum[k] * mean[k]).sum();
        let var = (spread + PLAY_PRIOR * PLAY_SD * PLAY_SD) / (n[0] as f64 + n[1] as f64 + PLAY_PRIOR);
        let z = (mean[1] - mean[0]) / (var / n[0] as f64 + var / n[1] as f64).sqrt();
        s.z = if p.offense() { z } else { -z };
    }
    s
}

/// How your men suit more of a part, in spreads between teams, before your
/// games have said it: the yards they add to the calls it brings
/// (`game::roster_fit`). None for the gun and motion, which it doesn't
/// price.
fn suits(team: &GameTeam, level: Level, p: Part) -> Option<f64> {
    use crate::game::playbook::{Coverage, Personnel, Pressure};
    use crate::game::roster_fit::{DefFit, LOOKS, OffFit, depth_men, depth_men_def, look_of};
    let lv = plans::level_of(level);
    let depth = crate::game::roster::depth_chart(team, 99.0);
    let league = team.league.as_deref();
    let mean = |f: &DefFit, on: &dyn Fn(Coverage, Pressure) -> bool| {
        let v: Vec<f64> = (0..LOOKS).filter(|&c| on(look_of(c).0, look_of(c).1)).map(|c| f.look[c] as f64).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    let four = |x: Pressure| x == Pressure::Four;
    match p {
        Part::Heavy => {
            let f = OffFit::of(&team.players, &depth_men(team, &depth), lv, league);
            let at = |g| 0.5 * (f.group_of(g, false) + f.group_of(g, true));
            Some((at(Personnel::P12) - at(Personnel::P11)) / SUITS[0])
        }
        // The defense's men are priced by the yards they give up.
        Part::Man => {
            let f = DefFit::of(&team.players, &depth_men_def(team, &depth, lv), lv, league);
            Some((mean(&f, &|c, x| four(x) && !c.is_man()) - mean(&f, &|c, x| four(x) && c.is_man())) / SUITS[1])
        }
        Part::Rush => {
            let f = DefFit::of(&team.players, &depth_men_def(team, &depth, lv), lv, league);
            Some((mean(&f, &|_, x| four(x)) - mean(&f, &|_, x| !four(x))) / SUITS[2])
        }
        Part::Gun | Part::Motion => None,
    }
}

/// The spread between teams of what their men add to two tight ends over
/// three receivers, to man over zone and to a blitz over a four-man rush, in
/// yards a play: 0.10, 0.33 and 0.04 over 136 FBS programs and 0.11, 0.29
/// and 0.04 over the 32 NFL clubs of a small world.
const SUITS: [f64; 3] = [0.1, 0.3, 0.04];

/// Your side's last season against what its men should have done
/// (`staff::side_read`: 0 for a side that did it, 1 a spread over), where you
/// ran one, and whether that was here. None when you ran no side last season
/// or it has no read.
fn last_season(w: &World) -> Option<(f64, bool)> {
    let c = &w.coaches[w.career.as_ref()?.coach];
    let year = w.season_now() - 1;
    let job = c.job?;
    let here = job.first_season() <= year;
    let (employer, role) = if here {
        (job.employer, job.role)
    } else {
        let s = c.history.iter().rev().find(|s| s.from <= year && year <= s.to)?;
        (s.employer, s.role)
    };
    let sides = match employer {
        Employer::College(p) => w.programs.get(p)?.seasons.iter().rev().find(|s| s.year == year)?.sides,
        Employer::Nfl(t) => w.nfl_seasons.iter().rev().find(|s| s.team == t && s.year == year)?.sides,
        _ => None,
    }?;
    Some((sides[side_of(role)?] as f64, here))
}

/// What he would show this week if the plan were his, in steps a part
/// (`WeekPlan::steps`), and where it comes from.
struct HisRead {
    plan: WeekPlan,
    roots: [f64; 5],
    seen: [f64; 5],
    why: Why,
}

/// His own lean on each part before any film: the room he came up in, how
/// physical he wants his team and how much he risks (`Coach::style`).
fn roots(w: &World, hc: usize) -> [f64; 5] {
    let c = &w.coaches[hc];
    let style = c.style();
    let (heavy, gun) = match c.came_up {
        Group::OL | Group::RB => (0.4, -0.2),
        Group::QB | Group::Receivers => (-0.4, 0.3),
        _ => (0.0, 0.0),
    };
    [heavy + 0.1 * (style.physical - 10.5), gun, 0.0, 0.0, 0.1 * (style.risk - 10.5)]
}

/// How much of a part's split he takes in, in steps a standard error, and
/// the most it moves him.
const SEEN: f64 = 0.35;
const SEEN_MOST: f64 = 0.7;

fn his_read(w: &World, team: &GameTeam, n: &Next, side: usize, hc: usize) -> HisRead {
    let roots = roots(w, hc);
    let seen = Part::ALL
        .map(|p| if side_of_part(p) == side { clamp(SEEN * split(w, p).z, -SEEN_MOST, SEEN_MOST) } else { 0.0 });
    let own = [0, 1, 2, 3, 4].map(|k| roots[k] + seen[k]);
    let (plan, why) = plans::week_by(w, team, n, hc, own);
    HisRead { plan, roots, seen, why }
}

/// How far your plan has to be from his own read before he asks, in steps:
/// less for a man with his hand in every plan (`Style::mould`), on the side
/// of the ball he came up on and for a side that fell short of its men, more
/// for a coordinator he trusts.
fn bar(w: &World, side: usize, hc: usize) -> f64 {
    let c = &w.coaches[hc];
    let mut x = ASKS[side] + clamp(0.17 * (10.5 - c.style().mould), -0.8, 0.9);
    if c.came_up != Group::Specialists {
        x += if c.came_up.offense() == (side == 0) { -0.25 } else { 0.15 };
    }
    x += 0.8 * (trust(w) - 0.5);
    x + last_season(w).map_or(0.0, |(r, _)| 0.15 * clamp(r, -1.5, 1.0))
}

/// The typical head coach's bar on each side: he asks a coordinator for
/// something in a little under half of his weeks. The defense has two parts
/// to the offense's three, so each asks sooner. Sized on an ordinary
/// coordinator (all tens), whose ideas are bolder than those of the weak
/// starter it was sized on before.
const ASKS: [f64; 2] = [2.05, 1.45];

fn trust(w: &World) -> f64 {
    Team::seat(w).map_or(0.5, |t| boss::trust(w, t)) as f64
}

// ------------------------------------------------------------------ the words

/// What a part of the plan is about, as a staff says it.
fn noun(p: Part) -> &'static str {
    match p {
        Part::Heavy => "the tight ends",
        Part::Gun => "the gun",
        Part::Motion => "the motion",
        Part::Man => "the coverage",
        Part::Rush => "the blitz",
    }
}

/// A step of the plan, as it reads after "the plan has".
fn has(p: Part, step: i8) -> String {
    if step == 0 { format!("{} as usual", noun(p)) } else { p.says(step).to_string() }
}

fn last_name(w: &World, c: usize) -> String {
    super::ground::staff::last(w, c)
}

/// "Moore wants more tight ends", "Moore wants the blitz as usual".
pub fn title(w: &World, a: &Asked, x: &Wish) -> String {
    format!("{} wants {}", last_name(w, a.by), has(x.part, x.want))
}

/// The plan's own side of it: "The plan has more three receivers."
pub fn plan_words(x: &Wish, now: i8) -> String {
    format!("The plan has {}.", has(x.part, now))
}

/// Yards a play as the staff says them: "4.6", and "0.0" just under none.
fn yards(x: f64) -> String {
    format!("{:.1}", (10.0 * x).round() / 10.0 + 0.0)
}

/// Your men's numbers on a part, or that there are too few snaps to go by
/// yet: "Your men gain 4.6 yards a play with two tight ends and 5.9
/// without, on 48 and 143 snaps."
pub fn numbers(p: Part, s: &Split) -> Option<String> {
    if !s.known() {
        return None;
    }
    let (a, b) = (yards(s.with.1), yards(s.without.1));
    let on = |what: &str| format!(", on {} and {} {what}.", s.with.0, s.without.0);
    Some(match p {
        Part::Heavy => format!("Your men gain {a} yards a play with two tight ends and {b} without{}", on("snaps")),
        Part::Gun => format!("Your backs gain {a} yards a run from the gun and {b} from under center{}", on("runs")),
        Part::Motion => format!("Your men gain {a} yards a play with motion and {b} without{}", on("snaps")),
        Part::Man => {
            format!("They gain {a} yards a throw against your man coverage and {b} against your zone{}", on("throws"))
        }
        Part::Rush => format!("They gain {a} yards a play when you blitz and {b} when you don't{}", on("snaps")),
    })
}

/// The same from him: "We've gained 4.6 yards a play with two tight ends and
/// 5.9 without."
fn his_numbers(p: Part, s: &Split) -> String {
    let (a, b) = (yards(s.with.1), yards(s.without.1));
    match p {
        Part::Heavy => format!("We've gained {a} yards a play with two tight ends and {b} without."),
        Part::Gun => format!("We've run for {a} yards from the gun and {b} from under center."),
        Part::Motion => format!("We've gained {a} yards a play with motion and {b} without."),
        Part::Man => format!("They've gained {a} yards a throw against our man and {b} against our zone."),
        Part::Rush => format!("They've gained {a} yards a play when we blitz and {b} when we don't."),
    }
}

/// What in the man himself makes him want more or less of a part.
fn root_words(w: &World, hc: usize, p: Part, more: bool) -> String {
    let c = &w.coaches[hc];
    let from = match c.came_up {
        Group::OL | Group::RB | Group::QB | Group::Receivers => {
            Some(format!("I came up coaching the {}. ", c.came_up.name()))
        }
        _ => None,
    };
    let says = match (p, more) {
        (Part::Heavy, true) => "I want us to lean on people.",
        (Part::Heavy, false) => "I want them spread out.",
        (Part::Gun, true) => "I want the quarterback to see the field.",
        (Part::Gun, false) => "I want the run coming downhill.",
        (_, true) => "I'd rather go after them than sit back.",
        (_, false) => "I'd rather make them drive the field than give up a big one.",
    };
    match from.filter(|_| p.offense()) {
        Some(f) => format!("{f}{says}"),
        None => says.to_string(),
    }
}

/// A part of his read this big, in steps, is a reason he gives.
const REASON: f64 = 0.2;

/// Why he wants it, in his words: the biggest one or two things in his read
/// that push that way, and where nothing does, that it's his own idea or
/// that their film asks for nothing.
fn reasons(w: &World, r: &HisRead, hc: usize, p: Part, want: i8, from: i8) -> Vec<String> {
    let more = want > from;
    let way = if more { 1.0 } else { -1.0 };
    let k = p as usize;
    let mut told: Vec<(f64, String)> = Vec::new();
    if way * r.seen[k] >= REASON {
        told.push((way * r.seen[k], his_numbers(p, &split(w, p))));
    }
    if way * r.roots[k] >= REASON {
        told.push((way * r.roots[k], root_words(w, hc, p, more)));
    }
    if let Some((x, words)) = r.why.film(p, more) {
        told.push((x, words));
    }
    told.sort_by(|a, b| b.0.same_cmp(&a.0));
    told.truncate(2);
    let mut out: Vec<String> = told.into_iter().map(|t| t.1).collect();
    if out.is_empty() {
        out.push(if want == 0 {
            "I see nothing on their film that asks for it.".into()
        } else {
            "It's my own idea for this week, not off their film.".into()
        });
    }
    out
}

/// The parts you moved after he signed the plan off, which he finds on game
/// day: "the blitz".
pub fn behind(a: &Asked) -> Vec<&'static str> {
    a.behind.iter().map(|&p| noun(p)).collect()
}

/// What a wish would do to the plan, before you say yes to it.
pub fn his_way_does(x: &Wish) -> String {
    let back = if x.to == 0 { " back" } else { "" };
    format!(
        "The plan goes{back} to {}. The parts of your call sheet you haven't marked ready are drafted again.",
        has(x.part, x.to)
    )
}

/// What keeping your own may cost, before you do it.
pub fn keep_does(w: &World, a: &Asked, x: &Wish) -> String {
    let no = if x.heard().is_some() { "against his answer" } else { "without a word to him" };
    format!(
        "The plan stays as you have it, {no}. It costs you some of {}'s trust, and he can put his own back in on {}.",
        last_name(w, a.by),
        x.due.weekday().name()
    )
}

/// How likely he looks to say yes.
pub fn odds_words(p: f64) -> &'static str {
    match p {
        p if p >= 0.75 => "He'll likely say yes",
        p if p >= 0.55 => "He's more likely than not to say yes",
        p if p >= 0.4 => "It could go either way",
        p if p >= 0.2 => "He'll take some convincing",
        _ => "He looks set on it",
    }
}

// ------------------------------------------------------------- making your case

/// One thing he weighs in your case.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub about: About,
    pub text: String,
    /// How far it speaks for you, or against you (the log odds of his yes).
    pub by: f64,
    /// What he says when it weighed most for his yes, and for his no.
    says: [&'static str; 2],
}

/// His yes and his no when nothing in your case stood out.
const PLAIN: [&str; 2] = ["All right. Go with yours, and make it work.", "I hear you. I still want it in."];

/// What a point is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    Men,
    LastSeason,
    Trust,
    Himself,
    Size,
}

/// What he will weigh, and the chance he says yes.
#[derive(Clone, Debug, PartialEq)]
pub struct Weigh {
    pub chance: f64,
    pub points: Vec<Point>,
}

/// A yes on the log odds for a coordinator with nothing to point to, and
/// what each thing adds: a standard error of your men's numbers, a spread of
/// how they suit it while there are none, a spread of last season's read, a
/// spread of trust (0.15), one of how much he keeps to himself (2.5), and a
/// step past the first of what he asks.
const CASE_BASE: f64 = -0.2;
const CASE_MEN: f64 = 0.7;
const CASE_SUITS: f64 = 0.4;
const CASE_SEASON: f64 = 0.5;
const CASE_TRUST: f64 = 0.9;
const CASE_HAND: f64 = 0.5;
const CASE_STEP: f64 = 0.5;

/// The share of cases he meets halfway, when what he asks is two steps or
/// more.
const HALFWAY: f64 = 0.2;

pub fn weigh(w: &World, team: &GameTeam, n: &Next, side: usize, hc: usize, x: &Wish) -> Weigh {
    let unit = if side == 0 { "offense" } else { "defense" };
    // For you: your men do worse his way.
    let way = -(x.way() as f64);
    let s = split(w, x.part);
    let men = match numbers(x.part, &s) {
        Some(text) => Point {
            about: About::Men,
            text,
            by: CASE_MEN * clamp(way * s.z, -2.5, 2.5),
            says: [
                "Your men are better your way, I can see that. Go with yours.",
                "Your own numbers say I'm right. I want it in.",
            ],
        },
        None => {
            let fit = suits(team, n.level, x.part).map_or(0.0, |f| clamp(way * f, -2.0, 2.0));
            let suit = match (x.part, way * fit > 0.0) {
                (Part::Heavy, true) => "suit two tight ends",
                (Part::Heavy, false) => "suit three receivers better",
                (Part::Man, true) => "suit man coverage",
                (Part::Man, false) => "suit zone better",
                (_, true) => "suit the blitz",
                (_, false) => "suit a four-man rush better",
            };
            let text = if fit.abs() >= 0.5 {
                format!("Too few snaps this season to go by, but your men {suit}.")
            } else {
                "Too few snaps this season to say what suits your men.".to_string()
            };
            let says = ["Your men suit it your way. Go with yours.", "Your men suit it my way. I want it in."];
            Point { about: About::Men, text, by: CASE_SUITS * fit, says }
        }
    };
    let season = match last_season(w) {
        Some((r, here)) => {
            let at = if here { format!("Your {unit}") } else { "Your side at your last job".to_string() };
            let text = match r {
                r if r >= 0.4 => format!("{at} did more than its men last season."),
                r if r <= -0.4 => format!("{at} fell short of its men last season."),
                _ => format!("{at} did about what its men should last season."),
            };
            let no = if here {
                "I left that side alone last season. I want it in."
            } else {
                "Your side fell short where you were last season. I want it in."
            };
            let says = ["Your side earned it last season. Go with yours.", no];
            Point { about: About::LastSeason, text, by: CASE_SEASON * clamp(r, -2.0, 2.0), says }
        }
        None => Point {
            about: About::LastSeason,
            text: "You ran no side last season, so there is nothing to point to.".into(),
            by: 0.0,
            says: PLAIN,
        },
    };
    let t = trust(w);
    let trusts = Point {
        about: About::Trust,
        text: Team::seat(w).map_or_else(String::new, |x| boss::over_you(w, x).words),
        by: CASE_TRUST * (t - 0.5) / 0.15,
        says: ["I trust you with it. Go with yours.", "I'm not there with you yet. I want it in."],
    };
    let mould = w.coaches[hc].style().mould;
    let himself = Point {
        about: About::Himself,
        text: match mould {
            m if m >= 13.0 => "He has his hand in every plan.",
            m if m <= 8.0 => "He leaves the plan to his coordinators.",
            _ => "He gives his coordinators some room.",
        }
        .into(),
        by: -CASE_HAND * (mould - 10.5) / 2.5,
        says: PLAIN,
    };
    let steps = x.short(x.from).max(1.0);
    let mut points = vec![men, season, trusts, himself];
    if steps > 1.0 {
        points.push(Point {
            about: About::Size,
            text: "It is a big change he asks for.".into(),
            by: -CASE_STEP * (steps - 1.0),
            says: PLAIN,
        });
    }
    let odds = CASE_BASE + points.iter().map(|p| p.by).sum::<f64>();
    Weigh { chance: 1.0 / (1.0 + (-odds).same_exp()), points }
}

/// What he says to your case: about the thing that weighed most his way or
/// yours.
fn answer_words(ans: Answer, x: &Wish, r: &Weigh) -> String {
    let (k, way) = match ans {
        Answer::Half => return format!("Meet me halfway: {}.", has(x.part, x.to)),
        Answer::Yes => (0, 1.0),
        Answer::No => (1, -1.0),
    };
    let most = r.points.iter().filter(|p| way * p.by >= 0.3).max_by(|a, b| (way * a.by).same_cmp(&(way * b.by)));
    most.map_or(PLAIN, |p| p.says)[k].to_string()
}

// ----------------------------------------------------------- the week's mornings

/// The morning's work on your side's plan (`folk::step`, before your day):
/// he asks the first morning the plan is on your desk, and reads all of it
/// on the last.
pub(crate) fn morning(w: &mut World, d: Date) {
    let Some((side, hc)) = yours(w) else { return };
    let Some(n) = plans::next_game(w) else { return };
    let drafted = w.plans.draft.as_ref().is_some_and(|x| x.game == n.date && x.opp == n.opp);
    let at = days(w, &n);
    if !drafted || d < at.work[0] {
        return;
    }
    let i = match index(w, &n, hc) {
        Some(i) => i,
        None => {
            w.plans.asks.push(Asked {
                game: n.date,
                opp: n.opp,
                by: hc,
                wishes: Vec::new(),
                signed: None,
                behind: Vec::new(),
                words: Vec::new(),
            });
            if w.plans.asks.len() > KEEP {
                w.plans.asks.remove(0);
            }
            let i = w.plans.asks.len() - 1;
            // A man who took the job after that morning finds the plan made.
            if d == at.work[0] || d < at.sign {
                ask(w, i, side, &n, at.sign.max(d.add(1)), false);
                return;
            }
            i
        }
    };
    settle(w, i, &n, d);
    if d >= at.sign && w.plans.asks[i].signed.is_none() {
        sign(w, i, side, &n, d);
    }
}

/// A part of the plan he sees another way: how far past his bar it is from
/// his own read (`bar`), the step it has and the step he wants.
pub(crate) struct Want {
    pub part: Part,
    pub over: f64,
    pub from: i8,
    pub want: i8,
}

/// Every part of your side he sees another way, the furthest first: never
/// one that a promise you gave a player speaks for.
fn wants(w: &World, side: usize, hc: usize, made: &WeekMade, his: &WeekPlan) -> Vec<Want> {
    let bar = bar(w, side, hc);
    let mine = Part::ALL.into_iter().filter(|&p| side_of_part(p) == side && made.promised[p as usize] == 0.0);
    let mut out: Vec<Want> = mine
        .map(|p| {
            let (his, now) = (his.steps(p), made.plan.steps(p));
            Want { part: p, over: (his - now).abs() - bar, from: step_of(now), want: step_of(his) }
        })
        .filter(|x| x.want != x.from)
        .collect();
    out.sort_by(|a, b| b.over.same_cmp(&a.over));
    out
}

/// What a head coach sees another way in a side's plan for a game.
#[cfg(test)]
pub(crate) fn sees(w: &World, team: &GameTeam, n: &Next, side: usize, hc: usize) -> Vec<Want> {
    let made = plans::week_made(w, team, n);
    wants(w, side, hc, &made, &his_read(w, team, n, side, hc).plan)
}

/// The most he asks for at once.
const MOST: usize = 2;

/// He asks for what he wants. `late`: he is reading the finished plan, so
/// only what you changed yourself and he hasn't asked about.
fn ask(w: &mut World, i: usize, side: usize, n: &Next, due: Date, late: bool) {
    let hc = w.plans.asks[i].by;
    let Some(team) = plans::our_team(w) else { return };
    let made = plans::week_made(w, &team, n);
    let read = his_read(w, &team, n, side, hc);
    let shows = if w.plans.week.game == Some(n.date) { w.plans.week.shows.clone() } else { Vec::new() };
    let mut found = wants(w, side, hc, &made, &read.plan);
    found.retain(|x| {
        let asked = w.plans.asks[i].wishes.iter().any(|y| y.part == x.part);
        x.over >= 0.0 && !asked && (!late || shows.iter().any(|s| s.part == x.part))
    });
    found.truncate(MOST);
    let quiet = handed(w, n);
    for x in found {
        let mut x = Wish {
            part: x.part,
            from: x.from,
            want: x.want,
            to: x.want,
            asked: w.today,
            due,
            why: reasons(w, &read, hc, x.part, x.want, x.from),
            late,
            answer: None,
            kept: false,
            end: None,
            usual: None,
            letter: 0,
        };
        if !quiet {
            x.letter = letter(w, i, side, n, &team, &x);
        }
        w.plans.asks[i].wishes.push(x);
    }
}

/// How much of his trust a step against his wish costs you: without a word
/// to him, and against the answer he gave you.
const COST_UNASKED: f64 = 0.02;
const COST_HEARD: f64 = 0.035;

/// The mornings his wishes are settled: what you left alone goes in his way,
/// what you kept against him costs you some of his trust, and he may put
/// his own back in.
fn settle(w: &mut World, i: usize, n: &Next, d: Date) {
    let hc = w.plans.asks[i].by;
    let mut said: Vec<String> = Vec::new();
    for k in 0..w.plans.asks[i].wishes.len() {
        let x = w.plans.asks[i].wishes[k].clone();
        if !x.open() || x.due > d {
            continue;
        }
        let Some(now) = level_now(w, n, x.part) else { continue };
        let usual = split(w, x.part).share();
        let (end, words) = if matches!(x.answer, Some((Answer::Yes, _))) {
            (End::Yours, String::new())
        } else if x.met(now) {
            (End::His, String::new())
        } else if !x.kept {
            (End::His, if x.letter == 0 { String::new() } else { put_in(&x) })
        } else {
            let gap = x.short(now);
            let cost = gap * if x.heard().is_some() { COST_HEARD } else { COST_UNASKED };
            if let Some(t) = Team::seat(w) {
                boss::nudge(w, t, -cost as f32);
            }
            let mut rng = roll(w, n, hc, x.part, 0x0E44);
            if rng.next() < overrules(w, hc, &x, now) {
                (End::Overruled, overruled(&x, now))
            } else {
                (End::Stands, stands(&x, now, n))
            }
        };
        if !words.is_empty() {
            said.push(words.clone());
        }
        let back = matches!(end, End::His | End::Overruled) && !x.met(now);
        let y = &mut w.plans.asks[i].wishes[k];
        y.end = Some((end, words));
        y.usual = usual;
        if back {
            // A promise you made since holds the part where it is.
            let _ = plans::set_show(w, x.part, Some(x.to));
        }
        shut(w, x.letter);
        // The step he signed for, when he settles it after the sign-off.
        let now = level_now(w, n, x.part);
        if let (Some(now), Some(s)) = (now, w.plans.asks[i].signed.as_mut()) {
            s.1[x.part as usize] = now;
        }
    }
    if !said.is_empty() {
        let opp = plans::team_name(w, n.level, n.opp);
        super::ground::staff::memo(w, d, MORNING, hc, format!("The plan for {opp}"), said, 1);
    }
}

/// He reads the finished plan: a change of yours too far from his own read
/// is one more wish, settled the next morning, and the plan as it stands is
/// what he signed.
fn sign(w: &mut World, i: usize, side: usize, n: &Next, d: Date) {
    ask(w, i, side, n, d.add(1), true);
    let Some(team) = plans::our_team(w) else { return };
    let plan = plans::week_plan(w, &team, n);
    w.plans.asks[i].signed = Some((d, Part::ALL.map(|p| plan.level(p))));
}

/// The chance he puts his own back in over a plan you kept against him: more
/// once he has given you his answer, for a man with his hand in every plan
/// and for a bigger gap, less the more he trusts you.
fn overrules(w: &World, hc: usize, x: &Wish, now: i8) -> f64 {
    let hand = 0.05 * (w.coaches[hc].style().mould - 10.5);
    let heard = if x.heard().is_some() { 0.25 } else { 0.0 };
    clamp(0.5 + heard + hand + 0.15 * (x.short(now) - 2.0) - (trust(w) - 0.5), 0.1, 0.95)
}

fn roll(w: &World, n: &Next, hc: usize, p: Part, salt: u32) -> Rng {
    let mine = (hc as u32 + 1).wrapping_mul(0x9E37_79B1) ^ (p as u32 + 1).wrapping_mul(0x85EB_CA6B);
    Rng::new(plans::key_of(w, n, 0) ^ mine ^ salt)
}

fn level_now(w: &World, n: &Next, p: Part) -> Option<i8> {
    plans::our_team(w).map(|t| plans::week_plan(w, &t, n).level(p))
}

fn put_in(x: &Wish) -> String {
    let to = has(x.part, x.to);
    match x.heard() {
        Some(_) => format!("{}, as I said.", upper_first(&to)),
        None => format!("You didn't come back to me on {}, so your coaches put it in: {to}.", noun(x.part)),
    }
}

/// What you did against him, as he says it.
fn against(x: &Wish, now: i8) -> String {
    let now = has(x.part, now);
    match x.heard() {
        Some(Answer::No) => format!("I said no and you kept {now}."),
        Some(_) => format!("We settled on {} and you put in {now}.", has(x.part, x.to)),
        None => format!("You left {now} in without a word to me."),
    }
}

fn overruled(x: &Wish, now: i8) -> String {
    format!("{} I put it back to {}.", against(x, now), has(x.part, x.to))
}

fn stands(x: &Wish, now: i8, n: &Next) -> String {
    format!("{} I'll let it stand. It's on you {}.", against(x, now), n.date.weekday().name())
}

// ---------------------------------------------------------------- your answers

/// A wish of this week's still open on a part: the week's place and its own.
fn find(w: &World, p: Part) -> Result<(Next, usize, usize), String> {
    let (_, hc) = yours(w).ok_or("Your head coach has no say in your plan this week.")?;
    let n = plans::next_game(w).ok_or("No game ahead to plan for.")?;
    let i = index(w, &n, hc).ok_or("He has asked for nothing this week.")?;
    let k = w.plans.asks[i]
        .wishes
        .iter()
        .position(|x| x.part == p)
        .ok_or_else(|| format!("He hasn't asked about {}.", noun(p)))?;
    if !w.plans.asks[i].wishes[k].open() {
        return Err(format!("{} has signed the plan off.", last_name(w, hc)));
    }
    Ok((n, i, k))
}

/// You do it his way: the plan goes to the step he asked for.
pub fn his_way(w: &mut World, p: Part) -> Result<(), String> {
    let (_, i, k) = find(w, p)?;
    plans::set_show(w, p, Some(w.plans.asks[i].wishes[k].to))?;
    let x = &mut w.plans.asks[i].wishes[k];
    x.kept = false;
    let id = x.letter;
    answered(w, id, act::HIS_WAY, None);
    Ok(())
}

/// You make your case, once: his answer comes on the spot. Halfway goes into
/// the plan as he says it.
pub fn case(w: &mut World, p: Part) -> Result<Answer, String> {
    let (n, i, k) = find(w, p)?;
    let (side, hc) = yours(w).ok_or("Your head coach has no say in your plan this week.")?;
    let x = w.plans.asks[i].wishes[k].clone();
    if x.answer.is_some() {
        return Err(format!("You made your case. {} gave you his answer.", last_name(w, hc)));
    }
    let team = plans::our_team(w).ok_or("Your team can't dress for a game yet.")?;
    if x.met(plans::week_plan(w, &team, &n).level(p)) {
        return Err("The plan is his way already.".into());
    }
    let read = weigh(w, &team, &n, side, hc, &x);
    let u = roll(w, &n, hc, p, 0xCA5E).next();
    let ans = if u < read.chance {
        Answer::Yes
    } else if (x.want - x.from).abs() >= 2 && u < read.chance + HALFWAY {
        Answer::Half
    } else {
        Answer::No
    };
    let y = &mut w.plans.asks[i].wishes[k];
    if ans == Answer::Half {
        // Halfway, and his way on an odd step.
        y.to = y.want - y.way() * ((y.want - y.from).abs() / 2);
    }
    let said = answer_words(ans, y, &read);
    y.answer = Some((ans, said.clone()));
    if ans != Answer::No {
        y.kept = false;
    }
    let (to, id) = (y.to, y.letter);
    if ans == Answer::Half {
        plans::set_show(w, p, Some(to))?;
    }
    answered(w, id, act::MAKE_CASE, Some(format!("You went to see him about it. “{said}”")));
    if ans == Answer::No {
        reopen(w, i, k);
    }
    Ok(ans)
}

/// You keep your own against his wish.
pub fn keep(w: &mut World, p: Part) -> Result<(), String> {
    let (n, i, k) = find(w, p)?;
    let now = level_now(w, &n, p).ok_or("Your team can't dress for a game yet.")?;
    let x = &mut w.plans.asks[i].wishes[k];
    if x.met(now) {
        return Err("The plan is his way already.".into());
    }
    x.kept = !matches!(x.answer, Some((Answer::Yes, _)));
    let id = x.letter;
    reopen(w, i, k);
    answered(w, id, act::KEEP_MINE, None);
    Ok(())
}

/// A part of the plan moved (`plans::set_show`): whether his wish on it is
/// met now, or you went your own way. After he signed the plan off, a part
/// moved away from what he signed is a change behind his back.
pub(crate) fn moved(w: &mut World, p: Part) {
    let Some((side, hc)) = yours(w).filter(|y| y.0 == side_of_part(p)) else { return };
    let Some(n) = plans::next_game(w) else { return };
    let Some(i) = index(w, &n, hc) else { return };
    let Some(team) = plans::our_team(w) else { return };
    let plan = plans::week_plan(w, &team, &n);
    let now = plan.level(p);
    if let Some(x) = w.plans.asks[i].wishes.iter_mut().find(|x| x.part == p && x.open()) {
        x.kept = !x.met(now) && !matches!(x.answer, Some((Answer::Yes, _)));
        return;
    }
    let Some((_, signed)) = w.plans.asks[i].signed else { return };
    w.plans.asks[i].behind.retain(|&b| b != p);
    let was = signed[p as usize];
    let wish = w.plans.asks[i].wishes.iter().find(|x| x.part == p);
    let away = match wish {
        // He settled it with you: away from what he wanted is behind him.
        Some(x) => now != was && x.short(now) > x.short(was),
        // Nothing asked: only what he would have asked about.
        None => {
            now != was && {
                let his = his_read(w, &team, &n, side, hc).plan.steps(p);
                (his - plan.steps(p)).abs() >= bar(w, side, hc)
            }
        }
    };
    if away {
        w.plans.asks[i].behind.push(p);
    }
}

// ------------------------------------------------------------------- his letter

/// When his letters come: before you are at work.
const MORNING: u16 = 7 * 60 + 10;

/// What the inbox files them under (`desk::Mail::keys`): your job.
const JOB: u16 = 1;

/// His wish as a letter you answer in place. It lapses on the morning he
/// signs the plan off.
fn letter(w: &mut World, i: usize, side: usize, n: &Next, team: &GameTeam, x: &Wish) -> u64 {
    let hc = w.plans.asks[i].by;
    let opp = opponent(w, n);
    let day = n.date.weekday().name();
    let ask = if x.want == 0 {
        format!("Leave {} as usual against {opp} on {day}.", noun(x.part))
    } else {
        format!("I want {} against {opp} on {day}.", x.part.says(x.want))
    };
    let first = if x.late {
        format!("I read the plan through. {ask} You changed it to {}.", has(x.part, x.from))
    } else {
        format!("{ask} {}", plan_words(x, x.from))
    };
    let subject = format!("{} against {}", upper_first(&has(x.part, x.want)), plans::team_name(w, n.level, n.opp));
    let mut m = super::ground::staff::memo_mail(w, w.today, MORNING, hc, subject, vec![first, x.why.join(" ")], 1);
    m.keys = JOB;
    let s = split(w, x.part);
    if s.known() {
        let (with, without) = split_names(x.part);
        let line = |name: &str, v: (u32, f64)| vec![name.to_string(), v.0.to_string(), yards(v.1)];
        let of = if side == 0 { "Yards a play" } else { "Yards a play against you" };
        m.table = vec![
            vec!["Your season, 1st and 2nd down".into(), "Snaps".into(), of.into()],
            line(with, s.with),
            line(without, s.without),
        ];
    }
    let odds = weigh(w, team, n, side, hc, x).chance;
    m.answers = vec![
        reply(HIS, his_way_does(x), act::HIS_WAY, x.part),
        reply(
            CASE,
            format!(
                "He weighs your men's numbers, your side's last season and how far he trusts you. {}.",
                odds_words(odds)
            ),
            act::MAKE_CASE,
            x.part,
        ),
    ];
    m.answer_by = Some(x.due.add(-1));
    m.if_not = "Your position coaches put it in his way.".into();
    let id = m.id;
    super::ground::staff::post(w, m);
    id
}

/// The rows' names in the letter's numbers.
fn split_names(p: Part) -> (&'static str, &'static str) {
    match p {
        Part::Heavy => ("Two tight ends or more", "Fewer"),
        Part::Gun => ("Runs from the gun", "Runs from under center"),
        Part::Motion => ("With motion", "Without"),
        Part::Man => ("Throws at man", "Throws at zone"),
        Part::Rush => ("With a blitz", "Without"),
    }
}

/// The two buttons, the same on the letter and on the plan.
pub const HIS: &str = "Do it his way";
pub const CASE: &str = "Make your case";
pub const MINE: &str = "Keep it my way";

fn reply(label: &str, does: String, act: u8, p: Part) -> Reply {
    Reply { label: label.into(), does, act, target: p as u32 }
}

/// The opponent as a link, or by name where he has no page.
fn opponent(w: &World, n: &Next) -> String {
    let name = plans::team_name(w, n.level, n.opp);
    match n.level {
        Level::College => format!("[[t:college:{}|{name}]]", n.opp),
        Level::Nfl => format!("[[t:nfl:{}|{name}]]", n.opp),
        _ => name,
    }
}

/// His letter carries the answer you gave, wherever you gave it, and what
/// he said to it.
fn answered(w: &mut World, id: u64, act: u8, said: Option<String>) {
    let Some(m) = mail(w, id) else { return };
    m.answered = m.answers.iter().position(|a| a.act == act).map(|k| k as u8).or(m.answered);
    m.read = true;
    m.body.extend(said);
}

/// After his no the letter waits again: his way, or yours against him.
fn reopen(w: &mut World, i: usize, k: usize) {
    let a = &w.plans.asks[i];
    let x = a.wishes[k].clone();
    let answers = vec![
        reply(HIS, his_way_does(&x), act::HIS_WAY, x.part),
        reply(MINE, keep_does(w, a, &x), act::KEEP_MINE, x.part),
    ];
    if let Some(m) = mail(w, x.letter) {
        m.answers = answers;
        m.answered = None;
    }
}

/// A wish settled without your answer: nothing on its letter to press.
fn shut(w: &mut World, id: u64) {
    if let Some(m) = mail(w, id).filter(|m| m.answered.is_none()) {
        m.answers.clear();
    }
}

fn mail(w: &mut World, id: u64) -> Option<&mut super::desk::Mail> {
    w.career.as_mut()?.desk.mails.iter_mut().find(|m| m.id == id && id != 0)
}

// --------------------------------------------------------------- after the game

/// Snaps that went your way before he judges them, and snaps of the side
/// before he counts what he asked for.
const JUDGED: u32 = 8;
const COUNTED: usize = 25;

/// His word after the game on one wish: off the snaps that went the way the
/// plan had it in the end, or that he hardly saw what he asked for where you
/// called the plays yourself. None on too few snaps.
fn word(s: &GameStats, mine: usize, x: &Wish) -> Option<Word> {
    let say = |text: String, by: f32| Some(Word { part: x.part, text, by });
    let on = plan_back::shown(s, mine, x.part);
    let more = x.way() > 0;
    let end = x.end.as_ref()?.0;
    let his = matches!(end, End::His | End::Overruled);
    if his && let Some(usual) = x.usual {
        let bit = if x.part.offense() { 1 } else { 2 };
        let yours = on.iter().filter(|r| r.0.yours & bit != 0).count();
        let share = on.iter().filter(|r| r.1).count() as f32 / on.len().max(1) as f32;
        let missing = if more { share < usual - MISSING } else { share > usual + MISSING };
        if missing && on.len() >= COUNTED && 2 * yours >= on.len() {
            return say(
                format!("I asked for {}. I saw it on {:.0}% of snaps.", has(x.part, x.to), 100.0 * share),
                -0.04,
            );
        }
    }
    let n = plan_back::Nums::of(on.iter().filter(|r| (r.1 == more) == his).map(|r| r.0), mine);
    if n.snaps < JUDGED {
        return None;
    }
    let (text, by) = match (end, n.good()) {
        (End::Yours, true) => ("You told me it would work, and it did.", 0.03),
        (End::Yours, false) => ("You talked me into it, and it gave us nothing.", -0.02),
        (End::Stands, true) => ("You went your own way, and it worked. I'll leave it there.", 0.02),
        (End::Stands, false) => ("You went your own way, and it gave us nothing. That one is on you.", -0.03),
        (_, true) => ("That's what I was after.", 0.0),
        (_, false) => ("It gave us nothing. That one was my call.", 0.0),
    };
    say(text.into(), by)
}

/// How far from the season's usual share, the wrong way, he counts as not
/// having got what he asked for.
const MISSING: f32 = 0.05;

/// What he says of a part you moved after he signed the plan off, and what
/// it costs you, once a game.
const BEHIND: &str = "That isn't the plan I signed off.";
const BEHIND_COST: f32 = -0.08;

/// What he has to say on a game: on each part you moved after he signed the
/// plan off, then on each other wish.
fn verdict(s: &GameStats, mine: usize, a: &Asked) -> Vec<Word> {
    let behind = a.behind.iter().enumerate().map(|(k, &part)| Word {
        part,
        text: BEHIND.into(),
        by: if k == 0 { BEHIND_COST } else { 0.0 },
    });
    let rest = a.wishes.iter().filter(|x| !a.behind.contains(&x.part)).filter_map(|x| word(s, mine, x));
    behind.chain(rest).collect()
}

/// His word on the game just kept (`World::keep_seat_game`), and what it
/// does to his trust.
pub(crate) fn after_game(w: &mut World) {
    let Some((_, hc)) = yours(w) else { return };
    let Some((_, t)) = w.seat_team() else { return };
    let Some(g) = w.seat_games().last() else { return };
    let mine = if g.teams[0] == t { 0 } else { 1 };
    let Some(i) = w.plans.asks.iter().position(|a| a.game == g.date && a.by == hc && a.words.is_empty()) else {
        return;
    };
    let words = verdict(&g.stats, mine, &w.plans.asks[i]);
    let by: f32 = words.iter().map(|x| x.by).sum();
    w.plans.asks[i].words = words;
    if let Some(team) = Team::seat(w).filter(|_| by != 0.0) {
        boss::nudge(w, team, by);
    }
}

/// His wishes for the game on `date` and the parts you moved behind his back
/// as lines of the plan's look back, each with the part it speaks for:
/// nothing for a head coach.
pub(super) fn look_back(w: &World, s: &GameStats, mine: usize, date: Date) -> Vec<(Part, plan_back::Line)> {
    let Some(a) = w.plans.asks.iter().find(|a| a.game == date) else { return Vec::new() };
    let last = last_name(w, a.by);
    let said = verdict(s, mine, a);
    let line = |part: Part, what: String, way: Option<bool>| {
        let on = plan_back::shown(s, mine, part);
        // The numbers of the snaps that went the way the plan had it.
        let n = plan_back::Nums::of(on.iter().filter(|r| way == Some(r.1)).map(|r| r.0), mine);
        let l = plan_back::Line {
            side: side_of_part(part) as u8,
            kind: "wish",
            what,
            came: plan_back::show_words(part, on.iter().filter(|r| r.1).count(), on.len()),
            snaps: n.snaps,
            epa: n.epa(),
            success: n.success(),
            coach: Some(a.by),
            view: said.iter().find(|x| x.part == part).map(|x| x.text.clone()),
        };
        (part, l)
    };
    let wishes = a.wishes.iter().filter(|x| !x.open()).map(|x| {
        let his = matches!(x.end, Some((End::His | End::Overruled, _)));
        let after = if a.behind.contains(&x.part) { " You changed it after he signed the plan off" } else { "" };
        line(x.part, format!("{}{after}", told(&last, x)), Some((x.way() > 0) == his))
    });
    let others = a.behind.iter().filter(|&&p| !a.wishes.iter().any(|x| x.part == p));
    let others = others.map(|&p| {
        let what = format!("You changed {} after {last} signed the plan off", noun(p));
        line(p, what, None)
    });
    wishes.chain(others).collect()
}

/// How a wish went: "Moore wanted more tight ends. You made your case and
/// kept your own."
fn told(last: &str, x: &Wish) -> String {
    let ask = format!("{last} wanted {}", has(x.part, x.want));
    match (x.end.as_ref().map(|e| e.0), x.answer.as_ref().map(|a| a.0)) {
        (Some(End::Yours), _) => format!("{ask}. You made your case and kept your own."),
        (Some(End::Stands), _) => format!("{ask}. You kept your own, and {last} let it stand."),
        (Some(End::Overruled), _) => format!("{ask}. You kept your own, and {last} put it back."),
        (_, Some(Answer::Half)) => format!("{ask}. You made your case, and settled on {}.", has(x.part, x.to)),
        _ => format!("{ask}, and it went in."),
    }
}

/// The last things he said about your plans, newest first, each with its
/// day: after a game, or as he signed one off.
pub fn last_said(w: &World) -> Vec<(Date, String)> {
    let Some((_, hc)) = yours(w) else { return Vec::new() };
    let of = |a: &Asked| -> Vec<(Date, String)> {
        let after = a.words.iter().map(|x| (a.game, x.text.clone()));
        let signed = a.wishes.iter().filter_map(|x| x.end.as_ref().map(|e| (x.due, e.1.clone())));
        after.chain(signed).filter(|x| !x.1.is_empty()).collect()
    };
    w.plans.asks.iter().rev().filter(|a| a.by == hc).flat_map(of).collect()
}
