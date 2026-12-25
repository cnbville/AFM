//! The plan's look back (lane J21): after a game, each change you made to
//! the week's plan or call sheet gets one line from the play log: how
//! often it came up, what it did in the numbers the game page uses (snaps,
//! EPA a play for your team, success by the 40/60/100 rule), and your
//! coordinator's view in his own words where you overruled him. A change
//! that never came up says so.
//!
//! The changes are read off the plan the game was played on (`capture`)
//! and kept with the game (`keep`, from `World::keep_seat_game`), since
//! the next week's plan replaces it. The counts are read off the game's
//! play log (`lines`). Nothing here moves the world: it only reads.
//!
//! The eight kinds (the plan's pick 6, proposed, not confirmed): a play
//! added, a play kept against your coordinator's cut mark, a play of his
//! you cut, a play moved up a box (the script's order), an "if they do
//! this" line (yours on, or his off), a player instruction, a game rule
//! changed for this game and your say on what the team shows this week
//! (`game::week::Show`).

use super::World;
use super::live_seat::GameRules;
use super::plans::{self, Entry, KEPT, MOVED, ORDERS, Play, WET, YOURS};
use crate::calendar::Date;
use crate::game::live::{FourMinute, FourthChart, Tempo, TimeoutRule, TwoChart};
use crate::game::playbook::{PASS_CONCEPTS, pass_concept};
use crate::game::roster::IFS;
use crate::game::sheet;
use crate::game::stats::{GameStats, PlayRecord, PlayType};
use crate::game::week::{Part, Show};
use crate::tendencies::Instruction;
use crate::text::upper_first;
use crate::training::seat::{SHEET, SheetKind, SheetPlay};
use crate::world::folk::noun;

/// One change you made to a game's plan.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// A play you added to a box (the box's key with its hash).
    Added(u8, Play),
    /// A play of his you kept against his cut mark.
    Kept(u8, Play),
    /// A play of his you cut, with his reason for it.
    Cut(u8, Play, String),
    /// A play of his you moved up its box, and its place now (from 1).
    Moved(u8, Play, u8),
    /// An "if they do this" line (`roster::IFS`) you put on.
    IfOn(u8),
    /// One of your staff's "if they do this" lines you took off.
    IfOff(u8),
    /// A player instruction: the man and the instruction (`plans::ORDERS`).
    Order(u32, u8),
    /// The game rules changed for this game: the standing ones and the
    /// game's.
    Rules(GameRules, GameRules),
    /// What the team showed more or less of that week: his step and yours.
    Show(Show),
}

/// A change and who it overruled: the side (0 offense, 1 defense, 2 the
/// kicking game or the whole team) and the coordinator who drafted that
/// side (None when it was you, or nobody's call to overrule).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Change {
    pub side: u8,
    pub kind: Kind,
    pub by: Option<usize>,
}

/// A game's changes.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChangeSet {
    pub date: Date,
    pub changes: Vec<Change>,
}

/// How many games' changes are kept (as many as the keys).
const KEEP: usize = 6;

/// The changes you made to the plan for the game on `date`, read off the
/// plan while it is still that game's (the draft, the week and the game
/// rules for that day). None when you changed nothing.
pub fn capture(w: &World, date: Date) -> Option<ChangeSet> {
    let mut out: Vec<Change> = Vec::new();
    let (oc, dc) = plans::callers(w);
    let draft = w.plans.draft.as_ref().filter(|d| d.game == date);
    let not_you = |c: Option<usize>| c.filter(|&c| w.coaches.get(c).is_some_and(|x| !x.is_yours()));
    let by = [not_you(draft.map_or(oc, |d| d.by[0])), not_you(draft.map_or(dc, |d| d.by[1]))];
    if let Some(d) = draft {
        for (s, list) in [&d.off, &d.def].into_iter().enumerate() {
            sheet_changes(list, &d.cut, s as u8, by[s], &mut out);
        }
    }
    let wk = &w.plans.week;
    if wk.game == Some(date) {
        let opp = draft.map(|d| d.opp).or_else(|| opponent(w, date));
        if let (Some(ifs), Some(opp), Some((level, _))) = (wk.ifs.as_ref(), opp, w.seat_team()) {
            let staff = plans::staff_ifs(&plans::opp_film(w, level, opp));
            for k in 0..IFS.len() as u8 {
                let side = if_side(k);
                let kind = match (ifs.contains(&k), staff.contains(&k)) {
                    (true, false) => Kind::IfOn(k),
                    (false, true) => Kind::IfOff(k),
                    _ => continue,
                };
                out.push(Change { side, kind, by: by[side as usize] });
            }
        }
        for &(id, k) in &wk.orders {
            let side = ORDERS.get(k as usize).map_or(2, |o| order_side(o.0));
            out.push(Change { side, kind: Kind::Order(id, k), by: None });
        }
        for &s in &wk.shows {
            let side = if s.part.offense() { 0 } else { 1 };
            out.push(Change { side, kind: Kind::Show(s), by: by[side as usize] });
        }
    }
    if let Some((d, r)) = w.gameday.week_rules
        && d == date
        && r != w.gameday.rules
    {
        out.push(Change { side: 2, kind: Kind::Rules(w.gameday.rules, r), by: None });
    }
    (!out.is_empty()).then_some(ChangeSet { date, changes: out })
}

/// A side's sheet changes: each line you added, kept against his cut or
/// moved up (the dry version's line, and a wet line only where the dry
/// version has no such line), and each of his lines you cut that is not
/// back on its box.
pub fn sheet_changes(list: &[Entry], cut: &[Entry], side: u8, by: Option<usize>, out: &mut Vec<Change>) {
    let dry_has = |e: &Entry| list.iter().any(|x| x.marks & WET == 0 && x.k == e.k && x.play == e.play);
    for (i, e) in list.iter().enumerate() {
        if e.marks & WET != 0 && dry_has(e) {
            continue;
        }
        if out.iter().any(|c| c.side == side && same_line(&c.kind, e.k, &e.play)) {
            continue;
        }
        if e.marks & YOURS != 0 {
            out.push(Change { side, kind: Kind::Added(e.k, e.play), by: None });
            continue;
        }
        if e.marks & KEPT != 0 {
            out.push(Change { side, kind: Kind::Kept(e.k, e.play), by });
        }
        if e.marks & MOVED != 0 {
            let place = list[..i].iter().filter(|x| x.k == e.k && x.marks & WET == e.marks & WET).count() + 1;
            out.push(Change { side, kind: Kind::Moved(e.k, e.play, place.min(255) as u8), by });
        }
    }
    for e in cut {
        let back = list.iter().any(|x| x.k == e.k && x.play == e.play);
        if !back && !out.iter().any(|c| matches!(&c.kind, Kind::Cut(k, p, _) if *k == e.k && *p == e.play)) {
            out.push(Change { side, kind: Kind::Cut(e.k, e.play, e.why.clone()), by });
        }
    }
}

fn same_line(k: &Kind, key: u8, play: &Play) -> bool {
    match k {
        Kind::Added(a, p) | Kind::Kept(a, p) | Kind::Moved(a, p, _) => *a == key && p == play,
        _ => false,
    }
}

/// The opponent of your game on `date`, from the games kept.
fn opponent(w: &World, date: Date) -> Option<usize> {
    let (_, t) = w.seat_team()?;
    let g = w.seat_games().iter().rev().find(|g| g.date == date)?;
    g.teams.iter().copied().find(|&x| x != t)
}

/// The side an "if they do this" line changes: the offense's draws and
/// screens, running it more and attacking a corner; the defense's spy, the
/// bracket and the safety down.
pub fn if_side(k: u8) -> u8 {
    match k {
        0 | 4 | 5 => 0,
        _ => 1,
    }
}

/// The side an instruction for the week is on: 2 for the kick returns.
pub fn order_side(i: Instruction) -> u8 {
    match i {
        Instruction::Slide | Instruction::ProtectBall | Instruction::TakeShots | Instruction::HighAndTight => 0,
        Instruction::KeepContain | Instruction::NoSnapGuessing | Instruction::WrapUp | Instruction::StayHome => 1,
        Instruction::KneelDeeperThan(_) | Instruction::FairCatchInsideTen => 2,
    }
}

/// Keep the changes of the game just kept (`World::keep_seat_game`).
pub(crate) fn keep(w: &mut World) {
    let Some(date) = w.seat_games().last().map(|g| g.date) else { return };
    if w.plans.back.iter().any(|c| c.date == date) {
        return;
    }
    let Some(set) = capture(w, date) else { return };
    w.plans.back.push(set);
    if w.plans.back.len() > KEEP {
        w.plans.back.remove(0);
    }
}

/// The changes of the game on `date`: kept with it, or read off the plan
/// while it is still that game's (the final whistle of a live game, before
/// the day keeps it).
pub fn for_game(w: &World, date: Date) -> Option<ChangeSet> {
    w.plans.back.iter().find(|c| c.date == date).cloned().or_else(|| capture(w, date))
}

// ------------------------------------------------------------ the lines

/// A change's line after the game.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Line {
    /// 0 offense, 1 defense, 2 the kicking game or the whole team.
    pub side: u8,
    /// "added", "kept", "cut", "moved", "if", "order", "rule", "show" or
    /// "wish" (your head coach's, `side_plan`).
    pub kind: &'static str,
    /// What you changed: "You added 11 gun doubles · mesh to Third and
    /// medium". Players as "#id" (the screens put their names in).
    pub what: String,
    /// How often it came up and what it did, or that it never came up.
    pub came: String,
    /// The snaps the numbers are on (0: none, or no numbers for it).
    pub snaps: u32,
    /// EPA a play for your team on those snaps.
    pub epa: Option<f64>,
    /// Successful snaps (40/60/100) among them, as a share 0-100.
    pub success: Option<f64>,
    /// The coordinator you overruled, and his view in his own words.
    pub coach: Option<usize>,
    pub view: Option<String>,
}

/// What the lines need beyond the game: your designs, for their names and
/// their numbers in the playbook.
#[derive(Clone, Copy, Default)]
pub struct Ctx<'a> {
    pub designs: &'a [crate::training::seat::SavedDesign],
    pub design_ids: &'a [usize],
}

impl<'a> Ctx<'a> {
    pub fn of(w: &'a World) -> Ctx<'a> {
        Ctx { designs: &w.training.designs, design_ids: &w.training.design_ids }
    }
}

/// The lines of a game's changes, for your side `mine`.
pub fn lines(s: &GameStats, mine: usize, set: &ChangeSet, ctx: Ctx) -> Vec<Line> {
    let mut v = Vec::new();
    for c in &set.changes {
        match &c.kind {
            Kind::Rules(from, to) => v.extend(rule_lines(s, mine, from, to)),
            k => v.push(line(s, mine, c, k, ctx)),
        }
    }
    v
}

/// The lines for your team's game on `date` (`for_game`, `lines`). What your
/// head coach wanted in a side you ran for him comes first, in place of your
/// own line on that part (`side_plan::look_back`).
pub fn game_lines(w: &World, s: &GameStats, mine: usize, date: Date) -> Vec<Line> {
    let his = super::side_plan::look_back(w, s, mine, date);
    let mut set = for_game(w, date).unwrap_or(ChangeSet { date, changes: Vec::new() });
    set.changes.retain(|c| !matches!(&c.kind, Kind::Show(x) if his.iter().any(|h| h.0 == x.part)));
    let mut v: Vec<Line> = his.into_iter().map(|h| h.1).collect();
    v.extend(lines(s, mine, &set, Ctx::of(w)));
    v
}

fn scrimmage(r: &PlayRecord) -> bool {
    matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble) && !r.nullified
}

/// The snaps of a part's side that say something about it, each with whether
/// it showed the part (`Part::showed`).
pub(super) fn shown(s: &GameStats, mine: usize, p: Part) -> Vec<(&PlayRecord, bool)> {
    let ours = |r: &&PlayRecord| (r.offense == mine) == p.offense() && r.offense < 2;
    s.plays.iter().filter(ours).filter_map(|r| p.showed(r).map(|b| (r, b))).collect()
}

/// The numbers on some snaps, for your team: snaps, EPA a play, success.
pub(super) struct Nums {
    pub(super) snaps: u32,
    epa: f64,
    ok: u32,
}

impl Nums {
    pub(super) fn of<'a>(plays: impl Iterator<Item = &'a PlayRecord>, mine: usize) -> Nums {
        let mut n = Nums { snaps: 0, epa: 0.0, ok: 0 };
        for r in plays {
            let ours = r.offense == mine;
            n.snaps += 1;
            n.epa += if ours { r.epa } else { -r.epa };
            n.ok += (r.on_schedule() == ours) as u32;
        }
        n
    }
    pub(super) fn epa(&self) -> Option<f64> {
        (self.snaps > 0).then_some(self.epa / self.snaps as f64)
    }
    pub(super) fn success(&self) -> Option<f64> {
        (self.snaps > 0).then_some(100.0 * self.ok as f64 / self.snaps as f64)
    }
    /// Good for your team: more than half successful, or EPA above zero.
    pub(super) fn good(&self) -> bool {
        self.epa().unwrap_or(0.0) > 0.0 || 2 * self.ok > self.snaps
    }
}

fn box_name(k: u8) -> String {
    let (base, hash) = sheet::split(k);
    let name = crate::text::lower(SHEET.get(base as usize).copied().unwrap_or("the sheet"));
    match hash {
        1 => format!("{name} on the left hash"),
        2 => format!("{name} on the right hash"),
        _ => name,
    }
}

fn ordinal(n: u32) -> String {
    let s = match (n % 10, n % 100) {
        (1, x) if x != 11 => "st",
        (2, x) if x != 12 => "nd",
        (3, x) if x != 13 => "rd",
        _ => "th",
    };
    format!("{n}{s}")
}

/// A play's name: the offense's as your coordinator says it, the
/// defense's coverage and pressure.
pub fn play_words(p: &Play, ctx: Ctx) -> String {
    match p {
        Play::Off(sp) => plans::play_name(sp, ctx.designs),
        Play::Def(c, pr) => format!("{}, {}", c.name(), pr.name()),
    }
}

/// The snap is in the box's situations (`sheet::boxes`, read off the play
/// log, on the box's hash; the script's are the offense's scripted calls, and the defense's
/// its first normal early downs).
fn in_box(r: &PlayRecord, k: u8, def_script: &[u32]) -> bool {
    let (base, hash) = sheet::split(k);
    // A hash's box: the ball on that hash, or in the middle (which reads
    // both hashes' lists).
    if hash > 0 && matches!(r.hash, 1 | 2) && r.hash != hash {
        return false;
    }
    let yl = r.yardline_100;
    let off = r.offense.min(1);
    let diff = r.score[off] - r.score[1 - off];
    if (base == sheet::TWO_POINT) != (r.kind == PlayType::TwoPoint) {
        return false;
    }
    match base {
        sheet::SCRIPT => r.call_why == "the opening script" || def_script.contains(&r.n),
        sheet::SHOTS => (1..=2).contains(&r.down) && (35.0..=65.0).contains(&yl),
        sheet::TWO_POINT => r.kind == PlayType::TwoPoint,
        sheet::TWO_MINUTE => {
            (r.quarter >= 4 && ((r.clock <= 120.0 && diff <= 0) || (r.clock <= 300.0 && diff < 0)))
                || (r.quarter == 2 && r.clock <= 120.0 && r.hurry)
        }
        sheet::FOUR_MINUTE => r.quarter == 4 && (1..=16).contains(&diff) && r.clock <= 300.0,
        sheet::BACKED_UP => yl >= 90.0,
        sheet::GOAL_LINE => yl <= 3.0,
        sheet::RED_ZONE => yl <= 20.0,
        sheet::FIRST => r.down == 1,
        sheet::SECOND_LONG => r.down == 2 && r.togo >= 7.0,
        sheet::SECOND_MEDIUM => r.down == 2 && (4.0..7.0).contains(&r.togo),
        sheet::SECOND_SHORT => r.down == 2 && r.togo < 7.0,
        sheet::THIRD_SHORT => r.down >= 3 && r.togo <= 3.0,
        sheet::THIRD_MEDIUM => r.down >= 3 && r.togo > 3.0 && r.togo <= 6.0,
        sheet::THIRD_LONG => r.down >= 3 && r.togo > 6.0,
        _ => false,
    }
}

/// The play log's words name this play: the same run (with or without a
/// throw tagged on) or the same throw (with or without the run fake), from
/// any look, as the call sheet reads a box (`sheet::off_call`).
pub fn called(r: &PlayRecord, p: &Play, ctx: Ctx) -> bool {
    match p {
        Play::Off(sp) => off_called(&r.call, sp, ctx),
        Play::Def(c, pr) => {
            let x = format!("{}, {}", c.name(), pr.name());
            r.defense_call == x || r.defense_call.starts_with(&format!("{x}, "))
        }
    }
}

fn off_called(call: &str, p: &SheetPlay, ctx: Ctx) -> bool {
    let call = call.trim_end_matches(" (audible)");
    match p.play {
        SheetKind::Run(run) => {
            let n = run.name();
            [format!("{n} left"), format!("{n} right")].iter().any(|x| call.ends_with(&format!(" {x}")))
                || call.contains(&format!(" {n} with "))
        }
        SheetKind::Pass(i) => throw_called(call, pass_concept(i as usize).name),
        SheetKind::Design(k) => {
            ctx.design_ids.get(k as usize).is_some_and(|&id| throw_called(call, pass_concept(id).name))
        }
    }
}

/// A throw named at the call's end, and no longer concept's name that
/// ends it too.
fn throw_called(call: &str, name: &str) -> bool {
    let ends = |n: &str| call.ends_with(&format!(" {n}"));
    !call.contains(" with ")
        && ends(name)
        && !PASS_CONCEPTS.iter().any(|c| c.name.len() > name.len() && c.name.ends_with(name) && ends(c.name))
}

/// The defense's first early downs its script fits, as many as it has
/// plays (the snaps its script is called on, `sheet::def_call`).
fn def_script(s: &GameStats, mine: usize, n: usize) -> Vec<u32> {
    s.plays
        .iter()
        .filter(|r| r.offense != mine && scrimmage(r))
        .filter(|r| sheet::script_down(r.quarter, r.down, r.togo) && r.yardline_100 > 20.0 && r.yardline_100 < 90.0)
        .take(n.min(12))
        .map(|r| r.n)
        .collect()
}

fn line(s: &GameStats, mine: usize, c: &Change, k: &Kind, ctx: Ctx) -> Line {
    let mut l = Line {
        side: c.side,
        kind: "",
        what: String::new(),
        came: String::new(),
        snaps: 0,
        epa: None,
        success: None,
        coach: c.by,
        view: None,
    };
    // The side's snaps: your offense's, or theirs against your defense.
    let ours = |r: &&PlayRecord| (r.offense == mine) == (c.side == 0) && r.offense < 2;
    let snap = |r: &&PlayRecord| scrimmage(r) || r.kind == PlayType::TwoPoint;
    let ds = def_script(s, mine, 12);
    let set = |l: &mut Line, n: &Nums| {
        l.snaps = n.snaps;
        l.epa = n.epa();
        l.success = n.success();
    };
    match k {
        Kind::Added(key, p) | Kind::Kept(key, p) | Kind::Moved(key, p, _) => {
            let name = play_words(p, ctx);
            let bx = box_name(*key);
            let plays: Vec<&PlayRecord> = s
                .plays
                .iter()
                .filter(ours)
                .filter(snap)
                .filter(|r| in_box(r, *key, if c.side == 1 { &ds } else { &[] }) && called(r, p, ctx))
                .collect();
            let n = Nums::of(plays.iter().copied(), mine);
            set(&mut l, &n);
            let verb = if c.side == 1 { "called" } else { "run" };
            l.came = if n.snaps == 0 {
                format!("Never {verb} in {bx}.")
            } else {
                let first = ordinal(plays[0].n);
                format!(
                    "{} {} {} in {bx}, first on the {first} snap of the game.",
                    upper_first(verb),
                    n.snaps,
                    noun(n.snaps, "time")
                )
            };
            match k {
                Kind::Added(..) => {
                    l.kind = "added";
                    l.what = format!("You added {name} to {bx}");
                }
                Kind::Kept(..) => {
                    l.kind = "kept";
                    l.what = format!("You kept {name} in {bx} against the cut mark");
                    l.view = (n.snaps > 0).then(|| {
                        if n.good() {
                            "It held up. We still hadn't repped it the way I like.".to_string()
                        } else {
                            "That's what I was afraid of: we hadn't repped it enough to call it.".to_string()
                        }
                    });
                    if n.snaps == 0 {
                        l.view = Some("I'd have cut it: we hadn't repped it enough to call it.".into());
                    }
                }
                _ => {
                    let Kind::Moved(_, _, place) = k else { unreachable!() };
                    l.kind = "moved";
                    l.what = format!("You moved {name} up to {} in {bx}", ordinal(*place as u32));
                    l.view = Some(if n.snaps == 0 {
                        "I had it further down. It never came to it.".to_string()
                    } else if n.good() {
                        "Good call bringing it up.".to_string()
                    } else {
                        "I had it further down for a reason.".to_string()
                    });
                }
            }
        }
        Kind::Cut(key, p, why) => {
            l.kind = "cut";
            let bx = box_name(*key);
            l.what = format!("You cut {} from {bx}", play_words(p, ctx));
            let plays: Vec<&PlayRecord> = s
                .plays
                .iter()
                .filter(ours)
                .filter(snap)
                .filter(|r| in_box(r, *key, if c.side == 1 { &ds } else { &[] }))
                .collect();
            let n = Nums::of(plays.iter().copied(), mine);
            set(&mut l, &n);
            l.came = if n.snaps == 0 {
                format!("{} never came up.", upper_first(&bx))
            } else {
                format!("{} came up {} {} without it.", upper_first(&bx), n.snaps, noun(n.snaps, "time"))
            };
            l.view = Some(if why.is_empty() {
                "I had it on there for a reason.".to_string()
            } else {
                format!("I had it in because it {}.", lower_reason(why))
            });
        }
        Kind::IfOn(k) | Kind::IfOff(k) => {
            l.kind = "if";
            let (when, then) = IFS[*k as usize % IFS.len()];
            let line = format!("“{}: {}”", when, crate::text::lower(then));
            let fired = s.fired.iter().find(|f| f.0 as usize == mine && f.1 == *k).copied();
            if matches!(c.kind, Kind::IfOn(_)) {
                l.what = format!("You put on the line {line}");
                match fired {
                    None => l.came = "Its trigger never showed, so it never fired.".into(),
                    Some((_, _, at, man)) => {
                        let (n, words) = after_line(s, mine, *k, at, man);
                        set(&mut l, &n);
                        l.came = format!("It fired after the {} snap. {words}", ordinal(at));
                    }
                }
                l.view = Some("Their film hadn't shown it, so I'd left it off.".into());
            } else {
                l.what = format!("You took off the staff's line {line}");
                let them = 1 - mine;
                let roster = |id: u32| s.players[them].contains_key(&id);
                // A corner is a man who covered on their side; the trigger
                // only names one who gave up the catches.
                let shown = crate::game::flow::plan_trigger(*k, &s.plays, mine, roster, roster);
                match shown {
                    None => {
                        l.came = "Its trigger never showed: it would not have fired.".into();
                        l.view = None;
                    }
                    Some((why, _)) => {
                        l.came = format!("Its trigger showed ({why}), and with the line off nothing changed.");
                        l.view = Some("That line was on the board for this. I'd have had it on.".into());
                    }
                }
            }
        }
        Kind::Order(id, k) => {
            l.kind = "order";
            let ins = ORDERS.get(*k as usize).map(|o| o.0).unwrap_or(Instruction::WrapUp);
            l.what = format!("You told #{id}: {}", crate::text::lower_first(&ins.label()));
            let (n, words) = order_line(s, mine, *id, ins);
            if let Some(n) = n {
                set(&mut l, &n);
            }
            l.came = words;
        }
        Kind::Show(x) => {
            l.kind = "show";
            let (his, yours) = (x.part.says(x.his), x.part.says(x.to));
            l.what = if x.to == 0 {
                format!("You dropped the plan for {his}")
            } else if x.his == 0 {
                format!("You asked for {yours}")
            } else {
                format!("You asked for {yours} where the plan had {his}")
            };
            let on = shown(s, mine, x.part);
            l.came = show_words(x.part, on.iter().filter(|x| x.1).count(), on.len());
            if x.to != 0 {
                // The snaps that went the way you asked.
                let n = Nums::of(on.iter().filter(|r| r.1 == (x.to > 0)).map(|r| r.0), mine);
                set(&mut l, &n);
                l.view = (n.snaps > 0).then(|| {
                    if n.good() {
                        "Good call. It gave us something this week.".to_string()
                    } else if x.his == 0 {
                        "I'd have left it as it was.".to_string()
                    } else {
                        format!("I had {his} in for a reason.")
                    }
                });
            } else {
                l.view = Some(format!("I had {his} in for a reason."));
            }
        }
        Kind::Rules(..) => {}
    }
    // Nobody drew it up but you: there is no other view to hear.
    if l.coach.is_none() {
        l.view = None;
    }
    l
}

/// How often the team showed one of the week's five things.
pub(super) fn show_words(p: Part, n: usize, of: usize) -> String {
    if of == 0 {
        return "It never came up.".into();
    }
    let share = (100.0 * n as f64 / of as f64).round();
    let (what, snaps) = match p {
        Part::Heavy => ("Two tight ends or more", "snaps"),
        Part::Gun => ("From the gun", "runs"),
        Part::Motion => ("Motion", "snaps"),
        Part::Man => ("Man coverage", "throws"),
        Part::Rush => ("A blitz", "snaps"),
    };
    format!("{what} on {n} of {of} {snaps} ({share}%).")
}

/// His reason as the end of "I had it in because it ...": most reasons
/// read as what the play does ("gets us the yard ...", "beats the Cover 3
/// ..."); one that names a thing reads after "it was".
fn lower_reason(why: &str) -> String {
    let w = why.trim_end_matches('.');
    let verbs = ["gets", "keeps", "beats", "breaks", "stays", "sets", "routes", "is "];
    if verbs.iter().any(|v| w.starts_with(v)) { w.to_string() } else { format!("was {w}") }
}

/// What a fired line did after it fired: the snaps it changed and the
/// words.
fn after_line(s: &GameStats, mine: usize, k: u8, at: u32, man: u32) -> (Nums, String) {
    let them = 1 - mine;
    let after = |r: &&PlayRecord| r.n > at && scrimmage(r);
    let before = |r: &&PlayRecord| r.n <= at && scrimmage(r);
    match k {
        0 => {
            let p: Vec<&PlayRecord> = s
                .plays
                .iter()
                .filter(after)
                .filter(|r| r.offense == mine && (r.call.contains("draw") || r.call.contains("screen")))
                .collect();
            let n = Nums::of(p.into_iter(), mine);
            let w = if n.snaps == 0 {
                "No draw or screen was called after it.".to_string()
            } else {
                format!("{} {} and screens after it.", n.snaps, noun(n.snaps, "draw"))
            };
            (n, w)
        }
        1 => {
            let scr = |f: &dyn Fn(&&PlayRecord) -> bool| {
                s.plays.iter().filter(|r| r.offense == them && r.scramble).filter(|r| f(r)).count()
            };
            let (b, a) = (scr(&before), scr(&after));
            let p: Vec<&PlayRecord> =
                s.plays.iter().filter(after).filter(|r| r.offense == them && r.kind != PlayType::Run).collect();
            let n = Nums::of(p.into_iter(), mine);
            (n, format!("Their quarterback scrambled {b} {} before it and {a} after.", noun(b, "time")))
        }
        2 | 5 => {
            let (off, at_him): (usize, fn(&PlayRecord, u32) -> bool) =
                if k == 2 { (them, |r, m| r.target == Some(m)) } else { (mine, |r, m| r.defender == Some(m)) };
            let p: Vec<&PlayRecord> =
                s.plays.iter().filter(after).filter(|r| r.offense == off && at_him(r, man)).collect();
            let catches = p.iter().filter(|r| r.complete).count();
            let yards: f64 = p.iter().filter(|r| r.complete).map(|r| r.yards).sum();
            let n = Nums::of(p.into_iter(), mine);
            let who = format!("#{man}");
            let w = if k == 2 {
                format!(
                    "{who} was thrown at {} {} after it: {catches} {}, {yards:.0} yards.",
                    n.snaps,
                    noun(n.snaps, "time"),
                    noun(catches, "catch")
                )
            } else {
                format!(
                    "We went at {who} {} {} after it: {catches} {}, {yards:.0} yards.",
                    n.snaps,
                    noun(n.snaps, "time"),
                    noun(catches, "catch")
                )
            };
            (n, w)
        }
        3 => {
            let runs = |f: &dyn Fn(&&PlayRecord) -> bool| -> Vec<&PlayRecord> {
                s.plays.iter().filter(|r| r.offense == them && r.kind == PlayType::Run).filter(|r| f(r)).collect()
            };
            let ypc = |v: &[&PlayRecord]| v.iter().map(|r| r.yards).sum::<f64>() / v.len().max(1) as f64;
            let (b, a) = (runs(&before), runs(&after));
            let w = format!(
                "They ran for {:.1} a carry before it and {:.1} on {} {} after.",
                ypc(&b),
                ypc(&a),
                a.len(),
                noun(a.len(), "carry")
            );
            (Nums::of(a.into_iter(), mine), w)
        }
        _ => {
            let share = |f: &dyn Fn(&&PlayRecord) -> bool| {
                let v: Vec<&PlayRecord> = s.plays.iter().filter(|r| r.offense == mine).filter(|r| f(r)).collect();
                let runs = v.iter().filter(|r| r.kind == PlayType::Run).count();
                (100.0 * runs as f64 / v.len().max(1) as f64, v.len())
            };
            let ((b, _), (a, na)) = (share(&before), share(&after));
            let p: Vec<&PlayRecord> =
                s.plays.iter().filter(after).filter(|r| r.offense == mine && r.kind == PlayType::Run).collect();
            let n = Nums::of(p.into_iter(), mine);
            let w = if na == 0 {
                "We had no more snaps after it.".to_string()
            } else {
                format!("We ran on {b:.0}% of snaps before it and {a:.0}% after.")
            };
            (n, w)
        }
    }
}

/// What a player instruction met in the game, from his plays.
fn order_line(s: &GameStats, mine: usize, id: u32, ins: Instruction) -> (Option<Nums>, String) {
    let them = 1 - mine;
    let real = |r: &&PlayRecord| !r.nullified;
    let p = |f: &dyn Fn(&PlayRecord) -> bool| -> Vec<&PlayRecord> {
        s.plays.iter().filter(real).filter(|r| f(r)).collect()
    };
    let never = |what: &str| (None, format!("It never came up: {what}."));
    match ins {
        Instruction::Slide => {
            let runs = p(&|r| {
                r.offense == mine && r.carrier == Some(id) && matches!(r.kind, PlayType::Run | PlayType::Scramble)
            });
            if runs.is_empty() {
                return never("he never ran with it");
            }
            let slid = runs.iter().filter(|r| r.tend.slid).count();
            let n = Nums::of(runs.iter().copied(), mine);
            let w = format!("He ran {} {} and slid on {slid}.", n.snaps, noun(n.snaps, "time"));
            (Some(n), w)
        }
        Instruction::ProtectBall => {
            let drops = p(&|r| {
                r.offense == mine
                    && r.passer == Some(id)
                    && matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble)
            });
            if drops.is_empty() {
                return never("he never dropped back");
            }
            let away = drops.iter().filter(|r| r.throw_away).count();
            let sacks = drops.iter().filter(|r| r.kind == PlayType::Sack).count();
            let lost = drops.iter().filter(|r| r.interception || r.fumble_lost).count();
            let n = Nums::of(drops.iter().copied(), mine);
            let w = format!(
                "On {} {}: {away} thrown away, {sacks} {}, {lost} {}.",
                n.snaps,
                noun(n.snaps, "dropback"),
                noun(sacks, "sack"),
                noun(lost, "turnover")
            );
            (Some(n), w)
        }
        Instruction::TakeShots => {
            let shots =
                p(&|r| r.offense == mine && r.passer == Some(id) && r.kind == PlayType::Pass && r.air_yards >= 20.0);
            if shots.is_empty() {
                return never("he threw nothing 20 yards downfield");
            }
            let hit = shots.iter().filter(|r| r.complete).count();
            let yards: f64 = shots.iter().filter(|r| r.complete).map(|r| r.yards).sum();
            let n = Nums::of(shots.iter().copied(), mine);
            let w = format!(
                "He threw {} {} 20 yards or more downfield, {hit} caught for {yards:.0} yards.",
                n.snaps,
                noun(n.snaps, "ball")
            );
            (Some(n), w)
        }
        Instruction::HighAndTight => {
            let touches = p(&|r| r.offense == mine && (r.carrier == Some(id) || (r.target == Some(id) && r.complete)));
            if touches.is_empty() {
                return never("he never had the ball");
            }
            let fum = touches.iter().filter(|r| r.fumbled == Some(id)).count();
            let n = Nums::of(touches.iter().copied(), mine);
            let w = format!("{} {}, {fum} {}.", n.snaps, noun(n.snaps, "touch"), noun(fum, "fumble"));
            (Some(n), w)
        }
        Instruction::KeepContain => {
            let on = |r: &PlayRecord| r.on_field[1].contains(&id);
            let runs = p(&|r| {
                r.offense == them && on(r) && (r.scramble || (r.kind == PlayType::Run && r.carrier == r.passer))
            });
            let snaps = p(&|r| r.offense == them && on(r) && scrimmage(r)).len();
            if snaps == 0 {
                return never("he never played a snap on defense");
            }
            let yards: f64 = runs.iter().map(|r| r.yards).sum();
            let n = Nums::of(runs.iter().copied(), mine);
            let w = format!(
                "On his {snaps} {} their quarterback got out {} {} for {yards:.0} yards.",
                noun(snaps, "snap"),
                n.snaps,
                noun(n.snaps, "time")
            );
            (Some(n), w)
        }
        Instruction::NoSnapGuessing => {
            let on = |r: &PlayRecord| r.on_field[1].contains(&id);
            let snaps = p(&|r| r.offense == them && on(r) && scrimmage(r)).len();
            if snaps == 0 {
                return never("he never played a snap on defense");
            }
            let early = s
                .plays
                .iter()
                .flat_map(|r| r.penalties.iter())
                .filter(|f| {
                    f.2 == id
                        && matches!(f.0, crate::game::sim::FoulKind::Offside | crate::game::sim::FoulKind::NeutralZone)
                })
                .count();
            let press = p(&|r| r.offense == them && (r.pressures.contains(&id) || r.sackers.contains(&id))).len();
            (
                None,
                format!(
                    "On his {snaps} {}: {early} {} for jumping the snap, {press} {}.",
                    noun(snaps, "snap"),
                    noun(early, "flag"),
                    noun(press, "pressure")
                ),
            )
        }
        Instruction::WrapUp => {
            let made = p(&|r| r.offense == them && r.tacklers.contains(&id)).len();
            let missed =
                s.plays.iter().filter(real).flat_map(|r| r.missed_tackles.iter()).filter(|x| x.0 == id).count();
            let strips = p(&|r| r.forced_fumble == Some(id)).len();
            if made + missed == 0 {
                return never("he was never in on a tackle");
            }
            (
                None,
                format!(
                    "{made} {}, {missed} missed, {strips} {}.",
                    noun(made, "tackle"),
                    noun(strips, "forced fumble")
                ),
            )
        }
        Instruction::StayHome => {
            let jumps: Vec<bool> =
                s.plays.iter().filter(real).filter_map(|r| r.tend.jump.filter(|j| j.0 == id).map(|j| j.1)).collect();
            let at = p(&|r| r.offense == them && r.defender == Some(id) && r.kind == PlayType::Pass);
            if at.is_empty() && jumps.is_empty() {
                return never("nobody threw at him");
            }
            let right = jumps.iter().filter(|x| **x).count();
            let n = Nums::of(at.iter().copied(), mine);
            let w = format!(
                "Thrown at {} {}; he jumped {} {} ({right} right).",
                n.snaps,
                noun(n.snaps, "time"),
                jumps.len(),
                noun(jumps.len(), "route")
            );
            (Some(n), w)
        }
        Instruction::KneelDeeperThan(_) => {
            let deep: Vec<bool> = s
                .plays
                .iter()
                .filter(real)
                .filter(|r| r.kind == PlayType::Kickoff && r.returner == Some(id))
                .filter_map(|r| r.tend.deep_kick)
                .collect();
            if deep.is_empty() {
                return never("no kick reached him in the end zone");
            }
            let out = deep.iter().filter(|x| **x).count();
            (
                None,
                format!(
                    "{} {} reached him in the end zone; he brought {out} out.",
                    deep.len(),
                    noun(deep.len(), "kick")
                ),
            )
        }
        Instruction::FairCatchInsideTen => {
            let inside: Vec<bool> = s
                .plays
                .iter()
                .filter(real)
                .filter(|r| r.kind == PlayType::Punt && r.returner == Some(id))
                .filter_map(|r| r.tend.fielded_inside_10)
                .collect();
            if inside.is_empty() {
                return never("no punt came down inside the 10 to him");
            }
            let fielded = inside.iter().filter(|x| **x).count();
            (
                None,
                format!(
                    "{} {} came down inside the 10; he fielded {fielded}.",
                    inside.len(),
                    noun(inside.len(), "punt")
                ),
            )
        }
    }
}

fn fourth_words(f: FourthChart) -> &'static str {
    match f {
        FourthChart::Staff => "your staff's own lean",
        FourthChart::Numbers => "by the numbers",
        FourthChart::Aggressive => "aggressive",
        FourthChart::Conservative => "conservative",
    }
}

fn two_words(t: TwoChart) -> &'static str {
    match t {
        TwoChart::Staff => "your staff's call",
        TwoChart::Chart => "by the chart",
        TwoChart::Kick => "always kick",
    }
}

fn timeout_words(t: TimeoutRule) -> &'static str {
    match t {
        TimeoutRule::Staff => "timeouts as the staff likes",
        TimeoutRule::KeepTwo => "keep two timeouts",
        TimeoutRule::KeepOne => "keep one timeout",
        TimeoutRule::Free => "use timeouts freely",
    }
}

fn four_words(f: FourMinute) -> &'static str {
    match f {
        FourMinute::Staff => "the staff's call",
        FourMinute::RunItOut => "run it out",
        FourMinute::KeepAttacking => "keep attacking",
    }
}

fn tempo_words(t: Tempo) -> &'static str {
    match t {
        Tempo::Normal => "normal tempo",
        Tempo::Hurry => "no-huddle",
        Tempo::Milk => "milk the clock",
    }
}

/// A line for each game rule you changed for this game.
fn rule_lines(s: &GameStats, mine: usize, from: &GameRules, to: &GameRules) -> Vec<Line> {
    let mut v = Vec::new();
    let ours: Vec<&PlayRecord> = s.plays.iter().filter(|r| r.offense == mine && !r.nullified).collect();
    let mut push = |what: String, came: String, n: Option<Nums>| {
        let mut l =
            Line { side: 2, kind: "rule", what, came, snaps: 0, epa: None, success: None, coach: None, view: None };
        if let Some(n) = n {
            l.snaps = n.snaps;
            l.epa = n.epa();
            l.success = n.success();
        }
        v.push(l);
    };
    if from.fourth != to.fourth || from.cells != to.cells {
        let fourth: Vec<&PlayRecord> = ours.iter().copied().filter(|r| r.down == 4).collect();
        let went: Vec<&PlayRecord> = fourth.iter().copied().filter(|r| scrimmage(r)).collect();
        let made = went.iter().filter(|r| r.first_down || r.touchdown).count();
        let kicked = fourth.iter().filter(|r| matches!(r.kind, PlayType::Punt | PlayType::FieldGoal)).count();
        let what = if from.fourth != to.fourth {
            format!("4th downs {} for this game (standing: {})", fourth_words(to.fourth), fourth_words(from.fourth))
        } else {
            "Your own cells on the 4th-down chart for this game".to_string()
        };
        let came = if fourth.is_empty() {
            "It never came up: no 4th down.".to_string()
        } else {
            format!(
                "{} 4th {}: went for it {} {}, made {made}; kicked {kicked}.",
                fourth.len(),
                noun(fourth.len(), "down"),
                went.len(),
                noun(went.len(), "time")
            )
        };
        let n = (!went.is_empty()).then(|| Nums::of(went.into_iter(), mine));
        push(what, came, n);
    }
    if from.two != to.two {
        let tries: Vec<&PlayRecord> = ours.iter().copied().filter(|r| r.kind == PlayType::TwoPoint).collect();
        let made = tries.iter().filter(|r| r.touchdown || r.first_down).count();
        let kicks = ours.iter().filter(|r| r.kind == PlayType::ExtraPoint).count();
        let what = format!("Two-point tries {} for this game (standing: {})", two_words(to.two), two_words(from.two));
        let came = if tries.is_empty() && kicks == 0 {
            "It never came up: no try.".to_string()
        } else {
            format!("Went for two {} {}, made {made}; kicked {kicks}.", tries.len(), noun(tries.len(), "time"))
        };
        push(what, came, None);
    }
    if from.timeouts != to.timeouts {
        let left = s.timeouts_left.map(|h| h[mine]);
        let what = format!(
            "{} for this game (standing: {})",
            upper_first(timeout_words(to.timeouts)),
            timeout_words(from.timeouts)
        );
        push(what, format!("Timeouts left at the half: {}; at the end: {}.", left[0], left[1]), None);
    }
    if from.four != to.four {
        let late: Vec<&PlayRecord> =
            ours.iter().copied().filter(|r| scrimmage(r) && in_box(r, sheet::FOUR_MINUTE, &[])).collect();
        let firsts = late.iter().filter(|r| r.first_down).count();
        let what = format!("Four-minute: {} for this game (standing: {})", four_words(to.four), four_words(from.four));
        let came = if late.is_empty() {
            "It never came up: no lead to protect late.".to_string()
        } else {
            format!(
                "{} {} with the lead late, {firsts} first {}.",
                late.len(),
                noun(late.len(), "snap"),
                noun(firsts, "down")
            )
        };
        let n = (!late.is_empty()).then(|| Nums::of(late.into_iter(), mine));
        push(what, came, n);
    }
    if from.tempo != to.tempo {
        let snaps: Vec<&PlayRecord> = ours.iter().copied().filter(|r| scrimmage(r)).collect();
        let hurry: Vec<&PlayRecord> = snaps.iter().copied().filter(|r| r.hurry).collect();
        let what =
            format!("{} for this game (standing: {})", upper_first(tempo_words(to.tempo)), tempo_words(from.tempo));
        let came = format!("No huddle on {} of {} {}.", hurry.len(), snaps.len(), noun(snaps.len(), "snap"));
        let n = (!hurry.is_empty()).then(|| Nums::of(hurry.into_iter(), mine));
        push(what, came, n);
    }
    v
}
