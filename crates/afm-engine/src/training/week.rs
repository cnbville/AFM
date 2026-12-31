//! The world's training week (topic 11, topic 12 choice 1): every Monday
//! each team's staff plan the week by their styles under the day's rules
//! (`plan::styled`, `plan::fit`), and every player's growth lands by what
//! the week really worked for his role. Teams with the same plan shape
//! share one worked-out week, so a full world's Monday stays quick. Your
//! own team runs its real plan (`seat::week`).

use super::plan::{Kind, Slot, Template, Week, Who, extras, fit, fit_block, neutral, styled, week_from};
use super::rules::{BLOCKS, Block, Book, Counts, Frame, Tier, block_limits, book, weekly_base};
use super::seat::Place;
use super::work::{ROLES, Role, ratio, week_load, week_work};
use super::{FAMILIES, cover, owe, settle};
use crate::calendar::{Date, Weekday, YearDates};
use crate::player::Level;
use crate::rng::clamp;
use crate::same::Same;
use crate::tendencies::Style;
use crate::world::data::Division;
use crate::world::{Stage, World};
use rayon::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
struct OpenRole {
    instruction: super::instruction::Instruction,
    recovery: Option<super::instruction::RecoverySlot>,
    out_ratio: [f64; FAMILIES],
    out_load: f64,
}

/// What one shape of week gives each role.
#[derive(Clone, Debug)]
pub struct TeamWeek {
    /// Role-specific individual work, before player restrictions.
    open: Option<Box<[OpenRole; ROLES]>>,
    pub block: Block,
    /// The week's practice ratio against the neutral week, per role.
    pub r: [[f64; FAMILIES]; ROLES],
    /// Load units per role.
    pub load: [f64; ROLES],
    /// Full-contact and on-field minutes against the neutral week's (the
    /// NFL's practice injury risk).
    pub risk: f64,
    /// The players' own time: nothing required.
    pub own: bool,
    pub voluntary: bool,
    /// The week's live team snaps (`practice::team_snaps`).
    pub battle: Vec<(super::plan::Kind, super::plan::Who, u8, f32)>,
    /// What the week gives each role for its prep (TR36, TR42).
    pub prep: super::prep::PrepWeek,
    /// For college and high school practice injuries (update 3, F13): days
    /// with field work, full contact against the neutral week's (to the
    /// 0.7) and the week's mobility work (`seat::limber_of`).
    pub practices: f64,
    pub contact: f64,
    pub limber: f64,
    /// The days with field work, Monday first (bit k): a practice injury
    /// lands on one of them.
    pub field_days: u8,
    /// The part of each role's snaps against the scout team, or on it
    /// (`across::scout_share`).
    pub(super) scout: [f64; ROLES],
    /// Where each role's work is in the week: a day a man misses isn't in
    /// his training (`attend`).
    pub(super) shape: [super::attend::Shape; ROLES],
}

/// The year's frames: each college division, the NFL, each state.
pub struct Frames {
    pub college: [Frame; 6],
    pub college_weeks: [[u8; BLOCKS]; 6],
    pub pro: Frame,
    pub pro_weeks: [u8; BLOCKS],
    pub states: Vec<(Frame, [u8; BLOCKS], &'static str, bool)>,
    /// The programs under a practice penalty (`world::apr`), their own year.
    pub cut: std::collections::BTreeMap<usize, (Frame, [u8; BLOCKS])>,
}

impl Frames {
    pub fn new(w: &World, y: &YearDates) -> Frames {
        let college = DIVISIONS.map(|d| division_frame(y, d));
        let college_weeks = college.map(|f| f.weeks());
        let pro = Frame::pro(y, false);
        let states = (0..w.states.len())
            .map(|s| {
                let (f, code, heat) = state_frame(w, y, s);
                (f, f.weeks(), code, heat)
            })
            .collect();
        let cut = (0..w.programs.len())
            .filter(|&c| practice_cut(w, c, y.season) != (0, 0))
            .map(|c| {
                let f = program_frame(w, y, c);
                (c, (f, f.weeks()))
            })
            .collect();
        Frames { college, college_weeks, pro, pro_weeks: pro.weeks(), states, cut }
    }

    /// A program's own year: its division's, less what a penalty takes.
    pub fn program(&self, c: usize, d: Division) -> (&Frame, &[u8; BLOCKS]) {
        self.cut.get(&c).map_or_else(|| self.division(d), |x| (&x.0, &x.1))
    }

    pub fn division(&self, d: Division) -> (&Frame, &[u8; BLOCKS]) {
        (&self.college[d as usize], &self.college_weeks[d as usize])
    }
}

/// The college divisions in `Frames::college` order.
const DIVISIONS: [Division; 6] =
    [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO];

/// A program's practice penalty for a low Academic Progress Rate
/// (`world::apr`) in the football year of `season`: until summer the last
/// season's ruling still holds, from the season on this one's.
pub fn practice_cut(w: &World, c: usize, season: i32) -> (u8, u8) {
    let era = &w.programs[c].era;
    let spring = era.practice_cut(season - 1);
    (if spring >= 2 { spring } else { 0 }, era.practice_cut(season))
}

/// Program `c`'s frame for the football year of `y`.
pub fn program_frame(w: &World, y: &YearDates, c: usize) -> Frame {
    division_frame(y, w.programs[c].division).cut(practice_cut(w, c, y.season))
}

/// A college division's frame for the football year of `y`.
pub fn division_frame(y: &YearDates, d: Division) -> Frame {
    let (end, spring) = match d {
        Division::FBS => (y.conference_championships, true),
        Division::FCS => (y.fcs_regular_end, true),
        // Division III has no spring practice.
        Division::D3 => (y.d2_regular_end, false),
        Division::JUCO => (y.juco_regular_end, true),
        _ => (y.d2_regular_end, true),
    };
    let mut f = Frame::college(y, end, spring);
    f.big = d == Division::FBS;
    f
}

/// A usual team's year at a level, a week at a time: the time of year, whether
/// the week ends in a game, and the team snaps its practices run (`battle`).
/// For a tool that reads a season outside a world (`job_mix`).
#[allow(clippy::type_complexity)]
pub fn usual_year(level: Level, season: i32) -> Vec<(Block, bool, Vec<(Kind, Who, u8, f32)>)> {
    let y = YearDates::new(season);
    let (tier, state, f) = match level {
        Level::HS => (Tier::High, "TX", Frame::high(&y, Date::ymd(season, 8, 28), Date::ymd(season, 12, 5), true)),
        Level::NFL => (Tier::Pro, "", Frame::pro(&y, false)),
        Level::FBS => (Tier::College, "", division_frame(&y, Division::FBS)),
        Level::FCS => (Tier::College, "", division_frame(&y, Division::FCS)),
        Level::SmallCollege => (Tier::College, "", division_frame(&y, Division::D2)),
    };
    let first = f.start.on_or_after(Weekday::Mon);
    (0..60)
        .map(|k| first.add(7 * k))
        .take_while(|&monday| monday <= f.end)
        .map(|monday| {
            let block = block_of_week(&f, monday);
            let games = usual_games(tier, block, monday);
            let week = work_out_for(tier, &f, monday, &Style::default(), &games, false, state, false, 0, false).0;
            (block, !games.is_empty(), if week.own { Vec::new() } else { week.battle })
        })
        .collect()
}

/// State `s`'s high school frame for the football year of `y`, with the
/// state's code and whether it has a heat rule.
pub fn state_frame(w: &World, y: &YearDates, s: usize) -> (Frame, &'static str, bool) {
    let cal = crate::calendar::data::hs_calendar(&w.states[s].code);
    let (start, finals) =
        w.hs_season.as_ref().and_then(|h| h.states.get(s)).map(|x| (x.start, x.finals)).unwrap_or_else(|| {
            let (a, _, f) = crate::world::hs_year::state_season_dates(&w.states[s].code, y.season);
            (a, f)
        });
    (Frame::high(y, start, finals, cal.spring_ball), cal.state, cal.heat_rule)
}

/// The days the camp has run (acclimatization), -1 before it.
pub fn camp_day(f: &Frame, d: Date) -> i32 {
    let start = if f.tier == Tier::Pro { f.report } else { f.camp };
    if d < start { -1 } else { start.days_to(d) }
}

/// The week's seven rule books.
pub fn books(f: &Frame, monday: Date, state: &str, heat: bool) -> [Book; 7] {
    std::array::from_fn(|k| {
        let d = monday.add(k as i32);
        let b = f.block(d);
        Book { big: f.big, ..book(f.tier, b, f.season, camp_day(f, d), state, heat) }.cut(f.cut_on(b, d))
    })
}

/// The week's block: Wednesday's.
pub fn block_of_week(f: &Frame, monday: Date) -> Block {
    f.block(monday.add(2))
}

/// A style read in three steps (protective, middle, physical and so on),
/// for sharing worked-out weeks.
fn bucket(st: &Style) -> u8 {
    let b = |v: f64| {
        if v < 8.0 {
            0u8
        } else if v > 13.0 {
            2
        } else {
            1
        }
    };
    b(st.physical) * 9 + b(st.freedom) * 3 + b(st.risk)
}

fn bucket_style(k: u8) -> Style {
    let v = |x: u8| [5.0, 10.5, 16.0][x as usize];
    Style { physical: v(k / 9), freedom: v(k / 3 % 3), risk: v(k % 3), ..Style::default() }
}

/// The days of a week a state's heat rule cuts (update 3, F9): July to
/// September days with a 3 pm heat index of 104 F or more, as bits from
/// Monday, with each day's index.
pub fn hot_days(seed: u64, state: usize, code: &str, monday: Date) -> (u8, [f64; 7]) {
    let mut bits = 0u8;
    let mut hi = [0.0; 7];
    for (k, h) in hi.iter_mut().enumerate() {
        let date = monday.add(k as i32);
        if !(7..=9).contains(&date.parts().1) {
            continue;
        }
        *h = crate::calendar::weather::weather_at(seed, state, code, date, 15).heat_index();
        if *h >= 104.0 {
            bits |= 1 << k;
        }
    }
    (bits, hi)
}

/// A heat rule's cut (update 3, F9): on a hot day the practice runs an hour,
/// moved to the evening or indoors; every field period shrinks to fit and
/// the meetings and the weight room stay. Returns the days it cut.
pub fn heat_cut(wk: &mut Week, hot: u8) -> u8 {
    let mut cut = 0u8;
    for (k, day) in wk.days.iter_mut().enumerate() {
        if hot & (1 << k) == 0 || day.game {
            continue;
        }
        let field: f64 = day.periods.iter().filter(|p| p.kind.on_field()).map(|p| p.min as f64).sum();
        if field <= 60.0 {
            continue;
        }
        let f = 60.0 / field;
        for p in day.periods.iter_mut().filter(|p| p.kind.on_field()) {
            p.min = (p.min as f64 * f).round() as u8;
        }
        day.periods.retain(|p| !p.kind.on_field() || p.min > 0);
        cut |= 1 << k;
    }
    cut
}

/// Works out a week for a staff style and the week's games: the plan, the
/// neutral plan, and what each role gets against it. `hot` is the days a
/// heat rule cuts (`hot_days`).
#[allow(clippy::too_many_arguments)]
pub fn work_out(
    tier: Tier,
    f: &Frame,
    monday: Date,
    style: &Style,
    games: &[Date],
    bowl: bool,
    state: &str,
    heat: bool,
    hot: u8,
) -> (TeamWeek, Week) {
    work_out_for(tier, f, monday, style, games, bowl, state, heat, hot, false)
}

#[allow(clippy::too_many_arguments)]
fn work_out_for(
    tier: Tier,
    f: &Frame,
    monday: Date,
    style: &Style,
    games: &[Date],
    bowl: bool,
    state: &str,
    heat: bool,
    hot: u8,
    open: bool,
) -> (TeamWeek, Week) {
    let block = block_of_week(f, monday);
    let bk = books(f, monday, state, heat);
    let mut wk = staff_week(tier, f, monday, games, bowl, state, heat, &|s| styled(tier, s, style));
    if heat {
        heat_cut(&mut wk, hot);
    }
    let nk = staff_week(tier, &f.whole(), monday, games, bowl, state, heat, &|s| neutral(tier, s));
    let mut team = team_week(f, block, &bk, &wk, &nk);
    if open && !team.own {
        let camp = block == Block::Camp;
        let hurt = super::seat::own_week(&wk, &super::seat::Plan::default(), true, false);
        team.open = Some(Box::new(Role::ALL.map(|role| {
            let minutes = |place| super::seat::focus_minutes(&wk, &nk, &wk, role, camp, place, None);
            OpenRole {
                instruction: super::instruction::Instruction::from_week(
                    &wk,
                    &nk,
                    role,
                    camp,
                    (minutes(Place::Field), minutes(Place::Film)),
                ),
                recovery: super::instruction::recovery_slot(&wk, &hurt, &nk, &bk, role, camp),
                out_ratio: ratio(&week_work(&hurt, role, camp, 1.0), &week_work(&nk, role, camp, 1.0)),
                out_load: week_load(&hurt, role, camp).0,
            }
        })));
    }
    (team, wk)
}

/// The games a staff plans an earlier week of the block around: one a
/// week in season, on the level's usual day.
pub fn usual_games(tier: Tier, block: Block, monday: Date) -> Vec<Date> {
    if block != Block::Season {
        return Vec::new();
    }
    vec![monday.add(match tier {
        Tier::Pro => 6,
        Tier::College => 5,
        Tier::High => 4,
    })]
}

/// A staff's week from its templates, fitted to the day's books and to
/// what is left of the block's counts (the earlier weeks of the block
/// rebuilt the same way), so the AI never passes a block's limits.
#[allow(clippy::too_many_arguments)]
pub fn staff_week(
    tier: Tier,
    f: &Frame,
    monday: Date,
    games: &[Date],
    bowl: bool,
    state: &str,
    heat: bool,
    tpl: &dyn Fn(Slot) -> Template,
) -> Week {
    let block = block_of_week(f, monday);
    let build = |m: Date, g: &[Date]| {
        let slot = Slot::of(block, !g.is_empty(), bowl);
        let mut wk = week_from(slot, m, g, &tpl(slot), &tpl(Slot::Bye));
        extras(f, m, &mut wk);
        fit(&mut wk, &books(f, m, state, heat));
        wk
    };
    let mut wk = build(monday, games);
    let lim = block_limits(tier, block, f.season);
    if lim == Counts::unlimited() {
        return wk;
    }
    let mut used = Counts::default();
    let mut m = monday;
    while m.add(-7) >= f.start && block_of_week(f, m.add(-7)) == block {
        m = m.add(-7);
    }
    while m < monday {
        let mut before = build(m, &usual_games(tier, block, m));
        fit_block(&mut before, &used, &lim);
        used.add_week(&before);
        m = m.add(7);
    }
    fit_block(&mut wk, &used, &lim);
    wk
}

/// What a planned week gives each role against the neutral week.
pub fn team_week(f: &Frame, block: Block, bk: &[Book; 7], wk: &Week, nk: &Week) -> TeamWeek {
    let camp = block == Block::Camp;
    let mut r = [[1.0; FAMILIES]; ROLES];
    let mut load = [0.0; ROLES];
    for role in Role::ALL {
        let a = week_work(wk, role, camp, 1.0);
        let b = week_work(nk, role, camp, 1.0);
        r[role as usize] = ratio(&a, &b);
        load[role as usize] = week_load(wk, role, camp).0;
    }
    let (_, full, field) = week_load(wk, Role::Starter, camp);
    let (_, nfull, nfield) = week_load(nk, Role::Starter, camp);
    let risk = if nfield > 0.0 {
        clamp(((full + 10.0) / (nfull + 10.0)).sqrt() * ((field + 30.0) / (nfield + 30.0)).same_powf(0.3), 0.5, 2.0)
    } else {
        1.0
    };
    let own = bk.iter().all(|b| !b.coaches);
    let voluntary = bk.iter().any(|b| b.voluntary);
    let _ = f;
    let battle = if own { Vec::new() } else { super::practice::team_snaps(wk) };
    let prep = super::prep::prep_week(wk, nk, camp, own);
    let practices = wk.days.iter().filter(|x| x.periods.iter().any(|p| p.kind.on_field())).count() as f64;
    let field_days = super::seat::field_days(wk);
    let contact = ((full + 10.0) / (nfull + 10.0)).same_powf(0.7);
    let limber = super::seat::limber_of(wk, nk);
    let scout = super::across::scout_share(wk, camp);
    TeamWeek {
        block,
        open: None,
        r,
        load,
        risk,
        own,
        voluntary,
        battle,
        prep,
        practices,
        contact,
        limber,
        field_days,
        scout,
        shape: Role::ALL.map(|role| super::attend::Shape::of(wk, role, camp, 1.0)),
    }
}

/// Whether he comes to a voluntary week (NFL phases and OTAs, summer
/// workouts): most do; veterans with little to prove skip some
/// (proposed, not confirmed).
pub fn attends(p: &crate::player::Player, key: u64) -> bool {
    let age = p.age as f64;
    let chance = clamp(0.9 + 0.015 * (p.personality.work_ethic - 10.0) - 0.04 * (age - 29.0).max(0.0), 0.45, 0.99);
    crate::world::season::key_uniform(key, p.id as u64) < chance
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    tier: u8,
    unit: u16,
    style: u8,
    mask: u8,
    bowl: bool,
    /// A practice penalty (`practice_cut`).
    cut: (u8, u8),
}

/// Monday: plan every team's week and land the growth it earned.
pub(crate) fn monday(w: &mut World, d: Date) {
    if w.options.yearly_growth {
        return;
    }
    let open = w.open_development();
    let (mut usual, mut fire) = (super::hours::GROWN, None);
    if open {
        if w.career.as_ref().and_then(|c| c.last_instruction).is_some_and(|paid| paid >= d) {
            return;
        }
        usual = super::hours::usual(w);
        fire = Some(super::hours::usual_fire(w));
        if let Some(career) = w.career.as_mut() {
            career.last_instruction = Some(d);
            career.open_sessions.clear();
            career.usual_drive = Some(usual);
            career.usual_fire = fire;
        }
        super::lived::training_room(w, d);
        super::jobs::meet_systems(w);
    }
    let y = w.dates.clone();
    let frames = Frames::new(w, &y);
    let seed = w.options.seed as u64 ^ (d.0 as u64) << 24 ^ 0x7EA1;
    let pkey = super::prep::key(w.options.seed as u64, d);
    // Your team first: its real plan, its battles, its notes.
    super::word::monday(w, d);
    w.training.skips.turn(d);
    // Who is in summer school this week: class takes hours from his own work.
    crate::world::classes::summer_school(w, d);
    let study = super::study::Study::read(w, d);
    let seat_people = crate::world::clock::timed("training seat", || super::seat::week(w, d, &frames));
    // The week's games by team.
    let next = |x: Date| x >= d && x < d.add(7);
    let mut college_games: HashMap<usize, Vec<Date>> = HashMap::new();
    let mut bowl: Vec<bool> = vec![false; w.programs.len()];
    if let Some(cs) = w.college.as_ref() {
        for g in &cs.games {
            if next(g.date) {
                college_games.entry(g.home).or_default().push(g.date);
                college_games.entry(g.away).or_default().push(g.date);
            }
            if g.kind != crate::world::schedule::GameKind::Regular && g.date >= d {
                bowl[g.home] = true;
                bowl[g.away] = true;
            }
        }
    }
    let mut nfl_games: HashMap<usize, Vec<Date>> = HashMap::new();
    if let Some(s) = w.nfl_season.as_ref() {
        for (k, wk) in s.weeks.iter().enumerate() {
            let Some(&sun) = y.nfl_weeks.get(k) else { continue };
            for (g, &(a, b)) in wk.iter().enumerate() {
                // A game a storm put off is played on its new day.
                let moved = s.slots.get(k).and_then(|v| v.get(g)).filter(|x| x.storm.is_some()).map(|x| x.at.date);
                let day = moved.unwrap_or(sun);
                if next(day) {
                    nfl_games.entry(a).or_default().push(day);
                    nfl_games.entry(b).or_default().push(day);
                }
            }
        }
    }
    let state_games: Vec<Vec<Date>> = w
        .hs_season
        .as_ref()
        .map(|h| {
            h.states
                .iter()
                .map(|s| s.weeks.iter().chain(s.rounds.iter()).copied().filter(|&x| next(x)).collect())
                .collect()
        })
        .unwrap_or_default();
    // Each team's week shape.
    let style_of = |c: Option<usize>| c.map_or_else(Style::default, |c| w.coaches[c].style());
    let mask = |g: &[Date]| g.iter().fold(0u8, |m, x| m | 1 << d.days_to(*x).clamp(0, 6));
    let mut keys: Vec<Key> = Vec::new();
    // Each team's key read on all cores, in team order (world speed lane).
    let prog_key: Vec<Key> = w
        .programs
        .par_iter()
        .enumerate()
        .map(|(c, p)| Key {
            tier: 1,
            unit: p.division as u16,
            style: bucket(&style_of(p.head_coach)),
            mask: college_games.get(&c).map_or(0, |g| mask(g)),
            bowl: bowl[c],
            cut: practice_cut(w, c, y.season),
        })
        .collect();
    let club_key: Vec<Key> = (0..w.nfl.len())
        .map(|t| Key {
            tier: 2,
            unit: 0,
            style: bucket(&style_of(w.nfl[t].head_coach)),
            mask: nfl_games.get(&t).map_or(0, |g| mask(g)),
            bowl: false,
            cut: (0, 0),
        })
        .collect();
    let school_key: Vec<Key> = w
        .high_schools
        .par_iter()
        .with_min_len(256)
        .map(|h| Key {
            tier: 0,
            unit: h.state as u16,
            style: bucket(&style_of(h.coach)),
            mask: state_games.get(h.state).map_or(0, |g| mask(g)),
            bowl: false,
            cut: (0, 0),
        })
        .collect();
    keys.extend(prog_key.iter().chain(club_key.iter()).chain(school_key.iter()).copied());
    keys.sort_by_key(|k| (k.tier, k.unit, k.style, k.mask, k.bowl, k.cut));
    keys.dedup();
    // Each heat-rule state's hot days this week (update 3, F9).
    let hot: Vec<u8> = frames
        .states
        .iter()
        .enumerate()
        .map(|(s, (_, _, code, heat))| if *heat { hot_days(w.options.seed as u64, s, code, d).0 } else { 0 })
        .collect();
    let worked: HashMap<Key, TeamWeek> = keys
        .par_iter()
        .map(|k| {
            let games: Vec<Date> = (0..7).filter(|i| k.mask & (1 << i) != 0).map(|i| d.add(i)).collect();
            let st = bucket_style(k.style);
            let tw = match k.tier {
                0 => {
                    let (f, _, code, heat) = &frames.states[k.unit as usize];
                    work_out_for(Tier::High, f, d, &st, &games, false, code, *heat, hot[k.unit as usize], open).0
                }
                1 => {
                    let f = &frames.college[k.unit as usize].cut(k.cut);
                    work_out_for(Tier::College, f, d, &st, &games, k.bowl, "", false, 0, open).0
                }
                _ => work_out_for(Tier::Pro, &frames.pro, d, &st, &games, false, "", false, 0, open).0,
            };
            (*k, tw)
        })
        .collect();
    // Practice battles on the engine: every college and NFL team runs a
    // sample of its week's team snaps (choice 3).
    let cap_of = |tw: &TeamWeek| if tw.own { 0 } else { super::practice::ai_cap(tw.block) };
    let wr: &World = w;
    use crate::world::clock::timed;
    let mut ai: Vec<(Vec<usize>, super::practice::AiTeam)> = timed("training teams", || {
        (0..wr.programs.len())
            .into_par_iter()
            .filter_map(|c| {
                let tw = worked.get(&prog_key[c])?;
                let cap = cap_of(tw);
                if cap == 0 || wr.seat_program(c) || tw.battle.is_empty() {
                    return None;
                }
                let prog = &wr.programs[c];
                let cached = wr.college.as_ref().and_then(|cs| cs.teams.get(c)).and_then(|t| t.clone());
                let mut team = cached.or_else(|| crate::world::season::game_team(wr, prog))?;
                // The division's own typical men (realism audit, the run lean).
                team.league = wr.college.as_ref().and_then(|cs| crate::world::college::league_of(wr, cs, c));
                crate::world::qb_job::apply(wr, crate::world::stories::TeamKey::College(c as u32), &mut team);
                let level = crate::world::division_level(prog.division);
                Some((prog.roster.clone(), super::practice::AiTeam { team, level, snaps: tw.battle.clone(), cap }))
            })
            .collect()
    });
    ai.extend(
        (0..wr.nfl.len().min(wr.clubs.len()))
            .into_par_iter()
            .filter_map(|t| {
                let tw = worked.get(&club_key[t])?;
                let cap = cap_of(tw);
                if cap == 0 || wr.seat_club(t) || tw.battle.is_empty() {
                    return None;
                }
                // The whole healthy club, its practice squad too (minor bug 361).
                let team = crate::world::pro::games::practice_side(wr, t)?.team;
                Some((
                    wr.clubs[t].roster.clone(),
                    super::practice::AiTeam { team, level: crate::player::Level::NFL, snaps: tw.battle.clone(), cap },
                ))
            })
            .collect::<Vec<_>>(),
    );
    timed("training battles", || super::practice::world_battles(w, ai, seed ^ 0xBA77));
    let school_snaps: Vec<usize> =
        school_key.iter().map(|k| worked.get(k).filter(|tw| !tw.battle.is_empty()).map_or(0, cap_of)).collect();
    timed("training schools", || super::practice::school_grades(w, &school_snaps, seed ^ 0x5C4));
    // NFL clubs' practice risk for the week's practice injuries.
    w.training.club_risk = club_key.iter().map(|k| worked[k].risk as f32).collect();
    // Your club practises your own week (`seat::week` set its risk).
    if w.training.my_risk > 0.0
        && let Some(t) = (0..w.training.club_risk.len()).find(|&t| w.seat_club(t))
    {
        w.training.club_risk[t] = w.training.my_risk;
    }
    // Each pro's place on his club's depth chart.
    let mut pro_role: HashMap<usize, Role> = HashMap::new();
    for (t, c) in w.clubs.iter().enumerate() {
        if t >= w.nfl.len() {
            break;
        }
        for (pos, list) in crate::positions::Position::ALL.iter().zip(c.depth.iter()) {
            let s = crate::league::depth_slots(*pos);
            for (k, &i) in list.iter().enumerate() {
                let role = if pos.is_specialist() {
                    Role::Specialist
                } else if k < s.starters {
                    Role::Starter
                } else if k < s.starters + s.rotation {
                    Role::Backup
                } else {
                    Role::Young
                };
                pro_role.insert(i, role);
            }
        }
    }
    let mut skip = vec![false; w.people.len()];
    for i in seat_people {
        skip[i] = true;
    }
    // The strength staffs' testing days (TR5) on the same key as yours.
    let test_key = super::seat::seat_seed(w, d) ^ 0x7E57;
    // His years in his team's playbook (`playbook::years`), read before
    // the people are taken to work on.
    let book_years: Vec<f32> = {
        let ww: &World = w;
        ww.people.par_iter().map(|p| crate::world::playbook::years(ww, p, ww.year) as f32).collect()
    };
    // Where each man stands at his spot and what goes on at home move his
    // own hours (open careers).
    let ((spots, rooms), firm) =
        if open { (super::hours::spots(w, usual), super::lived::Firm::read(w)) } else { Default::default() };
    // Home keeps a man from sessions in every career (`attend`).
    let homes = super::hours::homes(w, d);
    let felt = rooms.felt;
    if let Some(career) = w.career.as_mut().filter(|_| open) {
        career.rooms = Some(rooms);
    }
    // His head coach's rule on lifts and his answers move the lifts he skips
    // (`attend::rule`). A man who never skips one isn't asked.
    let led: Vec<f64> = {
        let ww: &World = w;
        let firm = super::attend::rule::Firm::all(ww);
        let asked =
            |p: &crate::world::Person| p.stage == Stage::College || super::attend::ordinary(&p.player).own > 0.0;
        ww.people.par_iter().map(|p| if asked(p) { super::attend::rule::pull(ww, &firm, p, d) } else { 0.0 }).collect()
    };
    let mut skipped: Vec<u8> = vec![0; w.people.len()];
    let (people, programs, schools) = (&mut w.people, &w.programs, &w.high_schools);
    let training = &w.training;
    let others_hurt = &training.others_hurt;
    let n_progs = programs.len();
    let _ = n_progs;
    let year = w.year;
    // Stars missing a voluntary week (TR11: it makes news).
    let missing: Vec<usize> = people
        .par_iter_mut()
        .zip(skipped.par_iter_mut())
        .enumerate()
        .filter_map(|(i, (p, skipped))| {
            if skip[i] || (open && super::instruction::given(&p.player, d.0)) {
                return None;
            }
            let (frame, weeks, tw, role) = match p.stage {
                Stage::HighSchool | Stage::PrepSchool => {
                    let s = schools[p.hs].state;
                    let (f, wk, _, _) = &frames.states[s];
                    (f, wk, worked.get(&school_key[p.hs]), Role::of(p.player.position, p.last_role))
                }
                Stage::College => {
                    let c = p.college?;
                    let (f, wk) = frames.program(c, programs[c].division);
                    (f, wk, worked.get(&prog_key[c]), Role::of(p.player.position, p.last_role))
                }
                Stage::Declared => {
                    let (f, wk) = frames.division(Division::FBS);
                    (f, wk, None, Role::Young)
                }
                Stage::Pro => {
                    let team = p.pro.as_ref().and_then(|c| c.team);
                    let tw = team.and_then(|t| club_key.get(t)).and_then(|k| worked.get(k));
                    (&frames.pro, &frames.pro_weeks, tw, *pro_role.get(&i).unwrap_or(&Role::Young))
                }
                // On a mission or in the service nobody teaches him, and
                // what he learned fades (open careers).
                Stage::Away if open => {
                    let (f, wk) = frames.division(Division::FBS);
                    (f, wk, None, Role::Young)
                }
                // A U Sports or global prospect trains with a school or
                // club the world doesn't run (SK77).
                Stage::Done | Stage::Away | Stage::CflPool => return None,
            };
            let block = block_of_week(frame, d);
            // Open careers use the same Monday check as the user roster.
            // A later return cannot release a practice after clearance.
            // Keep the original three-day grace period in standard play.
            let injury = if open {
                training.other_hurt(p.player.id, d).or_else(|| {
                    p.pro.as_ref().and_then(|c| training.pro_restriction(p.player.id, d, c.out_days, c.out_weeks))
                })
            } else {
                None
            };
            let out = if open {
                injury.is_some()
            } else {
                p.pro.as_ref().is_some_and(|c| super::prep::out_this_week(c.out_weeks))
                    || others_hurt.get(&p.player.id).is_some_and(|x| x.0 > d.add(3))
            };
            let absent = tw.is_some_and(|tw| !tw.own && tw.voluntary) && !attends(&p.player, pkey);
            // Every team's strength staff tests on its level's testing days
            // (TR5); the records stay with the team for whoever coaches it
            // next. Hurt players and those away from a voluntary week don't.
            if let Some(tw) = tw
                && !tw.own
                && !out
                && !absent
                && let Some(k) = super::plan::testing_day(frame, d)
                && let Some(team) = super::testing::team_of(p)
            {
                let row = super::seat::test_row(&p.player, test_key);
                p.tests.record(super::testing::Entry::new(d.add(k as i32), team, &row, false));
            }
            // Not at a voluntary week, he doesn't take the team week's load
            // (update 3, F10).
            // Who was there: one record of his week for his prep, his growth
            // and his load (`attend`).
            let tier = match p.stage {
                Stage::HighSchool | Stage::PrepSchool => Tier::High,
                Stage::Pro => Tier::Pro,
                _ => Tier::College,
            };
            // A high schooler's other sport (topic 10).
            let sport = if matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) {
                super::sports::ratio_now(p.sports, block, d)
            } else {
                None
            };
            let home = homes.get(&p.player.id).copied().unwrap_or(0.0);
            let (went, usually) = match tw {
                Some(tw) if !tw.prep.none => {
                    let c = super::attend::chance(p, tier, block, home, year, d);
                    let s = &tw.shape[role as usize];
                    let there = !tw.own && !tw.voluntary && !out && !absent && sport.is_none();
                    let c = if there { c.led(led[i]) } else { c.voluntary() };
                    let went = super::attend::roll(p.player.id, c, s.on, s.lifts, pkey);
                    *skipped = went.lifts_skipped(s.lifts);
                    (went, c.usual)
                }
                _ => Default::default(),
            };
            let load = match tw {
                Some(tw) if !tw.own && !out && !absent => tw.load[role as usize] * tw.shape[role as usize].load(went),
                _ => 150.0,
            };
            let open_role = tw.and_then(|t| t.open.as_deref()).map(|roles| &roles[role as usize]);
            let restricted = open_role.filter(|_| out && !absent && sport.is_none());
            let assignment = (open && p.player.train.pending()).then(|| {
                let drill = (super::instruction::staff_drill(&p.player, d.0), None);
                let instruction = open_role
                    .map(|r| r.instruction)
                    .unwrap_or_default()
                    .restricted(out, absent || sport.is_some())
                    .by_staff(true);
                let makeup = restricted
                    .and_then(|r| r.recovery)
                    .filter(|slot| injury.is_some_and(|h| slot.before_return(d, h.0)))
                    .and_then(|slot| slot.plan(&p.player, injury.and_then(|h| h.1), 2, drill));
                (drill, instruction, makeup)
            });
            let load =
                restricted.map_or(load, |r| r.out_load) + assignment.and_then(|(_, _, m)| m).map_or(0.0, |m| m.load);
            p.player.train.add_load(load);
            // The week's prep (TR36-TR42): what he really did, a run of it
            // rusting or winning back his reading and technique.
            match tw {
                Some(tw) if !tw.prep.none => {
                    let years = book_years[i] as f64;
                    use super::prep::Status;
                    let status = if out {
                        Status::Out
                    } else if absent {
                        Status::Absent
                    } else if sport.is_some() {
                        Status::Away
                    } else {
                        Status::Full
                    };
                    let pw = &tw.prep;
                    let pr = super::prep::read(
                        &p.player,
                        &pw.r[role as usize],
                        pw.game,
                        pw.test,
                        pw.days,
                        status,
                        tier,
                        frame.season,
                        years,
                        went,
                    );
                    super::prep::record(&mut p.player, pr.word, pr.mental);
                }
                _ => super::prep::record(&mut p.player, 0, 0.5),
            }
            let star = absent
                && p.stage == Stage::Pro
                && p.last_role == Some(crate::player::PlayingTime::Starter)
                && p.player.overall() >= 82.0;
            if !p.player.train.pending() {
                return star.then_some(i);
            }
            // What the year has to give reads the whole year: a penalty's
            // lost practice shows in the work against it (`work_out`).
            let base = match p.college.filter(|_| p.stage == Stage::College) {
                Some(c) => {
                    let (f, wk) = frames.division(programs[c].division);
                    weekly_base(f, wk, block_of_week(f, d))
                }
                None => weekly_base(frame, weeks, block),
            };
            let mut staged = p.player.train;
            let b = cover(&mut staged, &base);
            let own = |p: &crate::world::Person| [super::offseason::own_effort(p, year, d); FAMILIES];
            let mut r = match tw {
                Some(tw) if !tw.own && !absent => tw.r[role as usize],
                _ => own(p),
            };
            if let Some((_, sr)) = sport {
                for f in 0..FAMILIES {
                    r[f] *= sr[f];
                }
            }
            // Hurt: rehab keeps a little of the body work, nothing else.
            let attend = if let Some(role) = restricted {
                r = role.out_ratio;
                1.0
            } else if out {
                r = [0.6, 0.4, 0.4, 0.1, 0.0, 0.2, 0.5];
                0.7
            } else {
                1.0
            };
            let mut s = super::work::share(&b, &r, attend);
            // The sessions he wasn't at (`attend`).
            if let Some(tw) = tw
                && !tw.own
                && !absent
                && !out
            {
                tw.shape[role as usize].charge(&mut s, went, usually);
            }
            // A run of poor prep slows the season's growth (TR40).
            super::prep::slow(&p.player.train, &mut s);
            // Summer classes take hours from his own work (`study`); in an
            // open career they are in his hours (`hours::read`).
            if !open {
                study.charge(p, programs, &mut s);
            }
            if let Some((pair, instruction, makeup)) = assignment {
                let days = super::instruction::Days {
                    passed: b,
                    worked: match p.stage {
                        Stage::Away => [0.0; FAMILIES],
                        _ if out => super::instruction::classroom(&b, &r, attend),
                        _ => s,
                    },
                    own: super::hours::read(
                        p,
                        tier,
                        (year, d),
                        super::hours::Life {
                            usual: super::hours::level(p, programs).map_or(0.0, |l| usual[l as usize].into()),
                            felt: super::hours::level(p, programs).map_or(0.0, |l| felt[l as usize].into()),
                            fire: super::hours::level(p, programs).and_then(|l| Some(fire?[l as usize].into())),
                            spot: spots[i],
                            home,
                            sport: sport.is_some(),
                            study: study.of(p, programs),
                            ..Default::default()
                        },
                    )
                    .worth(),
                    around: super::lived::Around::of(spots[i], firm.of(p)),
                    across: match (tw, spots[i]) {
                        (Some(tw), Some(s)) if !out && !absent => s.across.week(tw.scout[role as usize]),
                        _ => 1.0,
                    },
                };
                // Land injury weeks immediately, using the same single physical
                // pass as the seat. The ordinary CPU balance can still wait.
                if restricted.is_some() {
                    let lift: Vec<_> =
                        makeup.and_then(|m| m.additional(&p.player, &b, &r, attend)).into_iter().collect();
                    let result = super::instruction::land_week(
                        &mut p.player,
                        d.0,
                        staged,
                        &days,
                        s,
                        None,
                        seed,
                        pair,
                        instruction,
                        makeup,
                        &lift,
                    );
                    debug_assert!(result.is_ok(), "invalid CPU recovery plan: {result:?}");
                    return star.then_some(i);
                }
                if super::instruction::apply(&mut p.player, d.0, &days, pair, instruction, None).is_err() {
                    return star.then_some(i);
                }
            }
            p.player.train = staged;
            let last = frame.block(d.add(7)) != block;
            if owe(&mut p.player.train, &s) || last {
                settle(&mut p.player, None, seed);
            }
            star.then_some(i)
        })
        .collect();
    for (i, &n) in skipped.iter().enumerate().filter(|x| *x.1 > 0) {
        w.training.skips.add(w.people[i].player.id, n);
    }
    if block_of_week(&frames.pro, d) == Block::Otas {
        absent_news(w, &missing);
    }
    // Practice injuries on every other college and high school team (update
    // 3, F13), by your team's rules: the block's rate, the week's contact
    // against the neutral week's, his proneness and load spike, a quarter
    // for specialists, the week's mobility work. Not for a player hurt
    // already or absent from a voluntary week.
    let hurt_seed = w.options.seed ^ d.0 as u32 ^ 0x1A7E;
    // Each program's strength staff guard on muscle strains and backs
    // (minor bug 303), against its division's typical head.
    // With the sports scientists' (support departments, question 5).
    let guards: Vec<f64> = (0..w.programs.len())
        .map(|k| {
            let lab = w.programs[k].campus.level(crate::world::capital::rooms::Room::SportsScience);
            crate::world::departments::game_guard(w, crate::world::people::Who::Prog(k), lab)
        })
        .collect();
    let others_hurt = &w.training.others_hurt;
    let training = &w.training;
    let new_hurt: Vec<(crate::calendar::Moment, u32, Date, crate::game::sim::InjuryKind)> = w
        .people
        .par_iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if skip[i] {
                return None;
            }
            let (tw, tier, team) = match p.stage {
                Stage::HighSchool | Stage::PrepSchool => (worked.get(&school_key[p.hs])?, Tier::High, p.hs),
                Stage::College => (worked.get(&prog_key[p.college?])?, Tier::College, p.college?),
                _ => return None,
            };
            if tw.own || tw.practices == 0.0 || others_hurt.get(&p.player.id).is_some_and(|x| x.0 > d) {
                return None;
            }
            if tw.voluntary && !attends(&p.player, pkey) {
                return None;
            }
            let id = p.player.id;
            let role = Role::of(p.player.position, p.last_role);
            let exposure = if role == Role::Specialist { 0.25 } else { 1.0 };
            let spike = p.player.train.spike();
            let chance = super::seat::injury_chance(
                tier,
                tw.block,
                tw.practices,
                tw.contact,
                p.player.injury_proneness,
                exposure,
                spike,
            ) * (0.77 + 0.23 * tw.limber);
            let guard = if tier == Tier::College { guards[team] } else { 1.0 };
            let soft = super::seat::soft_tissue(spike) * tw.limber;
            // The part he is healing from or came back from goes again more
            // easily (engine gaps item 17).
            let weak = training.weak(id, d);
            let chance = chance
                * super::seat::practice_guarded(tw.contact, soft, guard)
                * super::seat::practice_weak(tw.contact, soft, guard, weak);
            let mut rng = crate::rng::Rng::new(hurt_seed ^ id.wrapping_mul(0x9E37_79B1));
            if !rng.chance(chance) {
                return None;
            }
            let kind = super::seat::weak_practice_kind(&mut rng, tw.contact, soft, guard, weak);
            let weeks = super::seat::injury_weeks(tier, kind, &mut rng) * (1.3 - 0.03 * p.player.game.recovery);
            let (weeks, _) = crate::game::sim::again_weeks(weak, kind, weeks);
            let days = (weeks * 7.0).round().max(1.0) as i32;
            // A day the team practiced (the six-part day: it shows when
            // that day's practice ends).
            let day = super::seat::injury_day(&mut rng, tw.field_days)?;
            let at = super::days::practice_end(w, tier, team, d.add(day));
            Some((at, id, d.add(day + days), kind))
        })
        .collect();
    w.training.others_pending.extend(new_hurt);
    // The week's growth reaches the college teams kept for the season.
    refresh_college_teams(w);
}

/// Stars missing a voluntary OTA week make the news (TR11): the three best
/// a week, by name and club.
fn absent_news(w: &mut World, missing: &[usize]) {
    use crate::calendar::{Level, Loudness};
    use crate::world::stories::{TeamKey, news, post};
    let mut list: Vec<usize> = missing.to_vec();
    list.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()));
    for i in list.into_iter().take(3) {
        let Some(t) = w.people[i].pro.as_ref().and_then(|c| c.team) else { continue };
        let (name, id) = (w.people[i].name.clone(), w.people[i].player.id);
        let club = w.nfl_team_name(t);
        let pos = w.people[i].player.position.name();
        let text = format!("{name} ({pos}) is not at voluntary OTAs with the {club} this week.");
        let e = news(w, Level::Nfl, Loudness::Small, Some(TeamKey::Nfl(t as u16)), text)
            .person(id, &name)
            .club_link(t, &club);
        post(w, e);
    }
}

/// The college teams the season keeps (built at camp) take the players'
/// ratings as they stand now, and their practice impressions.
pub(crate) fn refresh_college_teams(w: &mut World) {
    let seat = w.seat_college();
    // The coach on each sideline, as the game team reads him
    // (`season::game_team`).
    let heads: Vec<Option<usize>> = w
        .programs
        .iter()
        .map(|p| {
            crate::world::folk::you::head_for(
                w,
                crate::world::coach::Employer::College(p.id),
                p.sideline.or(p.head_coach),
            )
        })
        .collect();
    let people = &w.people;
    let Some(cs) = w.college.as_mut() else { return };
    let programs = &w.programs;
    cs.teams.par_iter_mut().enumerate().for_each(|(c, t)| {
        let Some(t) = t.as_mut() else { return };
        let Some(prog) = programs.get(c) else { return };
        let by_id: HashMap<u32, usize> = prog.roster.iter().map(|&i| (people[i].player.id, i)).collect();
        for g in t.players.iter_mut() {
            if let Some(&i) = by_id.get(&g.id) {
                g.refresh(&people[i].player);
                // How he comes into this week's game (dialogue D4).
                (g.mood, g.belief) = crate::world::season::game_mind(&people[i], seat == Some(c), heads[c]);
            }
        }
    });
}

/// Template days for a slot, your own where you set them (`seat`).
pub fn template_of(templates: &[(Slot, Template)], tier: Tier, slot: Slot, style: &Style) -> Template {
    templates.iter().find(|(s, _)| *s == slot).map_or_else(|| styled(tier, slot, style), |(_, t)| t.clone())
}
