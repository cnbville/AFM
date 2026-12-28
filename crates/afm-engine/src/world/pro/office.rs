//! AI front offices (section 5, topic 7): each team's general manager with
//! his style and hidden biases, its owner's traits, the fans' mood, and the
//! call to contend or rebuild, made in March and read again each week of the
//! season. Every trait is hidden (the game shows
//! only what a GM does). Spreads are Claude's, proposed, not confirmed.

use crate::calendar::{Date, Kind, Loudness};
use crate::positions::Position;
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::world::World;

/// A general manager (topic 7): his judgment, his lean and his biases
/// (3.1-3.10), each a strength from 0 (none) to 1.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Gm {
    pub name: String,
    pub since: i32,
    /// Judgment, 1-20 (mirrored into the league table's `draft_skill`).
    pub skill: f64,
    /// Topic 2 question 1: 0 reads stats and totals, 1 reads film and efficiency.
    pub film_lean: f64,
    /// 3.1 keeps backing a player he paid or traded big for.
    pub sunk_cost: f64,
    /// 3.2 gives up early on a slow developer.
    pub impatience: f64,
    /// 3.3 marks down the last regime's picks.
    pub not_my_guy: f64,
    /// 3.4 overpays his own veterans.
    pub loyalty: f64,
    /// 3.5 weighs last season over the body of work.
    pub recency: f64,
    /// 3.6 chases the last champion's style.
    pub copycat: f64,
    /// 3.7 trusts his own grades over the consensus.
    pub overconfidence: f64,
    /// 3.8 upside (1) over a safe floor (0).
    pub risk: f64,
    /// 3.9 name value (Pro Bowls, stats) over quieter production.
    pub name_value: f64,
    /// 3.10 a position he overvalues.
    pub fixation: Option<Position>,
    /// Topic 6.1: the classic (Jimmy Johnson) pick chart, or a flatter
    /// surplus-value chart.
    pub classic_chart: bool,
    /// Styles (topic 7): won't pay running backs; restructures every year
    /// (the Saints); void years and early extensions (the Eagles).
    pub pays_backs: bool,
    pub restructures: f64,
    pub early_extensions: f64,
}

impl Gm {
    /// Whether the draft of `year` was his. He is hired on Black Monday,
    /// in the January after season `since`, so the April draft that bears
    /// that season's year came before him and his first is the next one.
    pub fn drafted(&self, year: i32) -> bool {
        year > self.since
    }
}

/// An owner's hidden traits (3.11-3.17).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Owner {
    /// 3.11 hands-off (0) to Jerry Jones (1).
    pub meddling: f64,
    /// 3.12 his pet player (a person index), protected from benching and cuts.
    pub pet: Option<usize>,
    /// 3.13 will to put fully guaranteed money in escrow.
    pub cash_will: f64,
    /// 3.14 patience with a rebuild.
    pub patience: f64,
    /// 3.15 the pull to make a splash for the fans.
    pub pr: f64,
    /// 3.16 overrides the draft room for a big name or a local hero.
    pub draft_override: f64,
    /// 3.17 his trust in the GM, 0-1: rises and falls with results.
    pub trust: f64,
}

/// Where a team stands today (topic 7 question 1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    Contend,
    #[default]
    Middle,
    Rebuild,
}

/// Who holds the final say on the roster (topic 8): the GM in most
/// clubs, the head coach in some (Bill Belichick's Patriots, Pete Carroll's
/// Seahawks, Kyle Shanahan's 49ers by contract), the owner in a few (Jerry
/// Jones's Cowboys). It settles GM-coach disagreements over fit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Power {
    #[default]
    Gm,
    Coach,
    Owner,
}

impl Power {
    /// How much scheme fit weighs in the club's price of a player: a coach
    /// with the final say wants players for his system now.
    pub fn fit_weight(self) -> f64 {
        match self {
            Power::Gm => 1.0,
            Power::Coach => 1.4,
            Power::Owner => 0.9,
        }
    }
}

/// The power structure a club settles on when it hires (proposed, not
/// confirmed: about a fifth of clubs give the coach the final say, owners
/// who meddle most keep it themselves).
pub(crate) fn draw_power(rng: &mut Rng, owner: &Owner) -> Power {
    if owner.meddling > 0.8 && rng.chance(0.7) {
        Power::Owner
    } else if rng.chance(0.2) {
        Power::Coach
    } else {
        Power::Gm
    }
}

/// A team's front office.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Office {
    pub power: Power,
    pub gm: Gm,
    pub owner: Owner,
    /// The fans' mood, -1 to 1: results, hype, star signings, renewals.
    pub fans: f64,
    pub mode: Mode,
    /// Why it chose its mode, for pages and trials.
    pub why: String,
    /// GMs fired or replaced at this team, for trials.
    pub gm_changes: u32,
}

fn trait01(rng: &mut Rng, mean: f64) -> f64 {
    clamp(rng.normal(mean, 0.22), 0.0, 1.0)
}

/// A new general manager: judgment from the league's spread, biases each
/// drawn on their own; analytics (film lean, surplus charts) spread by era.
pub(crate) fn new_gm(rng: &mut Rng, year: i32, skill: f64, name: String) -> Gm {
    let era = clamp((year - 1995) as f64 / 30.0, 0.0, 1.0);
    let fixation = rng.chance(0.3).then(|| Position::ALL[rng.int(0, 10) as usize]);
    Gm {
        name,
        since: year,
        skill,
        film_lean: trait01(rng, 0.35 + 0.3 * era),
        sunk_cost: trait01(rng, 0.45),
        impatience: trait01(rng, 0.35),
        not_my_guy: trait01(rng, 0.4),
        loyalty: trait01(rng, 0.4),
        recency: trait01(rng, 0.45),
        copycat: trait01(rng, 0.4),
        overconfidence: trait01(rng, 0.45),
        risk: trait01(rng, 0.5),
        name_value: trait01(rng, 0.5 - 0.2 * era),
        fixation,
        classic_chart: rng.chance(0.85 - 0.5 * era),
        pays_backs: rng.chance(0.8 - 0.35 * era),
        restructures: trait01(rng, 0.25 + 0.2 * era),
        early_extensions: trait01(rng, 0.2 + 0.3 * era),
    }
}

pub(crate) fn new_owner(rng: &mut Rng) -> Owner {
    Owner {
        meddling: clamp(rng.normal(0.3, 0.25), 0.0, 1.0),
        pet: None,
        cash_will: trait01(rng, 0.5),
        patience: trait01(rng, 0.5),
        pr: trait01(rng, 0.4),
        draft_override: clamp(rng.normal(0.15, 0.2), 0.0, 1.0),
        trust: 0.7,
    }
}

/// Every team's front office at the start of history.
pub(crate) fn staff_offices(w: &mut World) {
    let year = w.year;
    let mut rng = Rng::new(w.options.seed ^ 0x0FF1_CE00);
    for t in 0..w.clubs.len() {
        let name = super::super::names::person_name(super::super::ethnicity::Ethnicity::White, year - 50, &mut rng);
        let since = year - rng.int(0, 8);
        let mut gm = new_gm(&mut rng, since, w.nfl[t].draft_skill, name);
        gm.skill = w.nfl[t].draft_skill;
        let owner = new_owner(&mut rng);
        let power = draw_power(&mut rng, &owner);
        w.clubs[t].office = Office { gm, owner, power, ..Default::default() };
    }
}

/// A new general manager takes over (fired, or hired away).
pub(crate) fn replace_gm(w: &mut World, t: usize, why: &str) {
    let year = w.year;
    let mut rng = w.rng.fork();
    let mut skill = crate::league::new_staff_rating(&mut rng);
    // Often another club's director of college scouting climbs to the
    // job (SK10); else a GM from outside.
    let name = match super::scouts::climb_to_gm(w, t, &mut rng) {
        Some((name, read, _)) => {
            skill = 0.5 * skill + 0.5 * read;
            name
        }
        None => {
            let eth = if rng.chance(0.15 + 0.15 * clamp((year - 1990) as f64 / 35.0, 0.0, 1.0)) {
                super::super::ethnicity::Ethnicity::Black
            } else {
                super::super::ethnicity::Ethnicity::White
            };
            super::super::names::person_name(eth, year - rng.int(38, 55), &mut rng)
        }
    };
    let old = std::mem::take(&mut w.clubs[t].office.gm.name);
    let mut gm = new_gm(&mut rng, year, skill, name.clone());
    // Copycats (3.6) take after the last champion's lean.
    if let Some(&(_, champ)) = w.nfl_champions.last()
        && champ != t
    {
        let c = &w.clubs[champ].office.gm;
        let pull = gm.copycat * 0.5;
        gm.film_lean += pull * (c.film_lean - gm.film_lean);
        gm.pays_backs = if rng.chance(pull) { c.pays_backs } else { gm.pays_backs };
    }
    w.nfl[t].draft_skill = skill;
    let office = &mut w.clubs[t].office;
    office.gm = gm;
    office.power = draw_power(&mut rng, &office.owner);
    office.owner.trust = 0.7;
    office.gm_changes += 1;
    let team = w.nfl[t].name;
    let text = format!("The {team} replace general manager {old} with {name} ({why}).");
    w.calendar.post(
        crate::calendar::Event::new(
            w.today,
            crate::calendar::Level::Nfl,
            crate::calendar::Kind::Coaching,
            crate::calendar::Loudness::Medium,
            text,
        )
        .team(t),
    );
}

/// How much of last year's trust in the GM an owner carries into this
/// season's read, the rest falling back to neutral (realism audit item 12;
/// proposed, not confirmed): good years bank credit that wears off.
pub(crate) const TRUST_FADE: f64 = 0.6;
const TRUST_NEUTRAL: f64 = 0.5;
/// Trust an owner loses in his GM for each head coach the GM hired that the
/// owner fired this season: the GM picked the wrong man (proposed, not
/// confirmed).
pub(crate) const HIRE_FIRED: f64 = 0.2;
/// The owner starts to move on from his GM below this trust, at
/// `GM_FIRE_RATE` per point of trust under it (proposed, not confirmed).
pub(crate) const GM_BAR: f64 = 0.45;
const GM_FIRE_RATE: f64 = 3.0;
/// Trust an owner gives or takes for each letter step his GM's class sits
/// above or below the middle (a B-) when the league grades it again three
/// years on (`scouting::grades`, `regrade`): an A+ class is worth about a
/// season three wins over what was expected, an F about one four under
/// (proposed, not confirmed).
pub(crate) const DRAFT_TRUST: f64 = 0.02;
/// A class re-graded this bad (D+ or worse) is the reason an owner names
/// when he lets his GM go and the coach stays.
const DRAFT_FAIL: u8 = 9;

/// The letter the league gave, this spring, to the class the club's GM
/// drafted three years ago, if he drafted it. Read on Black Monday, when
/// the year's label is still the season's, so this spring's draft bears
/// `w.year` and the class it re-graded `w.year - 3`.
pub(crate) fn his_regrade(w: &World, t: usize) -> Option<u8> {
    let year = w.year - 3;
    if !w.clubs.get(t)?.office.gm.drafted(year) {
        return None;
    }
    let d = w.scouting.grades.drafts.iter().find(|d| d.year == year && d.regraded)?;
    d.clubs.iter().find(|c| c.club as usize == t)?.later
}

/// What the owner's trust takes from his GM's drafts this year: the class
/// he drafted three years ago, as the league graded it again this spring
/// (GAPS, "GMs are never judged on their drafts"). Owners read what their
/// GM's picks became, not how the draft looked on the weekend.
pub(crate) fn draft_trust(w: &World, t: usize) -> f64 {
    his_regrade(w, t).map_or(0.0, |l| DRAFT_TRUST * (super::super::scouting::grades::LATER_MID - l as f64))
}

/// The owner's call on his GM, on Black Monday after the coaches' firings
/// (realism audit item 12): a GM whose own head coach was just fired loses
/// trust for the hire, then a GM under the bar is fired with odds by how far
/// under, the owner's patience and his time in the job (none in his first
/// two seasons). A fired GM whose club also fired its head coach goes in the
/// same sweep; one whose class was just re-graded D+ or worse goes over his
/// drafts. One in about 30 a year is hired away or retires besides.
pub(crate) fn gm_review(w: &mut World) {
    use crate::world::coach::{Employer, Role};
    let year = w.year;
    let cycle = super::super::staff::cycle_year(w);
    let n = w.clubs.len();
    // Head coaches fired this season (in the season or today), and which of
    // them the club's GM hired.
    let mut fired = vec![0u32; n];
    let mut his = vec![0u32; n];
    for c in &w.coaches {
        for s in c.history.iter().rev().take_while(|s| s.to >= cycle) {
            if let Employer::Nfl(t) = s.employer
                && t < n
                && s.role == Role::HeadCoach
                && s.to == cycle
                && s.ended.starts_with("fired")
            {
                fired[t] += 1;
                if s.from >= w.clubs[t].office.gm.since {
                    his[t] += 1;
                }
            }
        }
    }
    for t in 0..n {
        if !super::super::franchise::active_in(w, t, year) {
            continue;
        }
        let o = &mut w.clubs[t].office;
        o.owner.trust = clamp(o.owner.trust - HIRE_FIRED * his[t] as f64, 0.0, 1.0);
        let tenure = year - o.gm.since;
        let leash = match tenure {
            ..=1 => 0.0,
            2 => 0.3,
            3 => 0.7,
            _ => 1.0,
        };
        let p = clamp((GM_BAR - o.owner.trust) * GM_FIRE_RATE * (1.5 - o.owner.patience), 0.0, 0.95) * leash;
        if w.rng.chance(p) {
            let why = if fired[t] > 0 {
                "fired with the head coach"
            } else if his_regrade(w, t).is_some_and(|l| l >= DRAFT_FAIL) {
                "fired over his drafts"
            } else {
                "fired after the season"
            };
            replace_gm(w, t, why);
        } else if w.rng.chance(0.03) {
            replace_gm(w, t, "moved on");
        }
    }
}

/// The fans' mood after a season (topic 7 question 1): wins against
/// expectation, a playoff run, a title; a big market's fans and press turn
/// faster. Kept between -1 and 1, fading toward neutral.
pub(crate) fn fan_year(w: &mut World) {
    let Some(s) = w.nfl_season.as_ref() else { return };
    let n = s.wins.len().min(w.clubs.len());
    let games = s.weeks.len().max(16) as f64;
    let drafts: Vec<f64> = (0..n).map(|t| draft_trust(w, t)).collect();
    for t in 0..n {
        if !s.active[t] {
            continue;
        }
        let wins = s.wins[t] as f64 + 0.5 * s.ties[t] as f64;
        let over = (wins - s.expect[t]) / 3.0;
        let playoff = if s.seed[t].is_some() { 0.15 } else { -0.05 };
        let run = 0.1 * s.out_round[t].saturating_sub(1) as f64;
        let level = (wins / games - 0.5) * 1.2;
        let o = &mut w.clubs[t].office;
        o.fans = clamp(0.5 * o.fans + 0.3 * over + level + playoff + run, -1.0, 1.0);
        // The owner's trust in his GM follows results and the fans, and
        // what he did lately counts most (realism audit item 12): the old
        // read fades toward neutral first, so credit from good years wears
        // off in three or four seasons. His drafts count when the league
        // grades them again, three years on (`draft_trust`).
        let kept = TRUST_NEUTRAL + TRUST_FADE * (o.owner.trust - TRUST_NEUTRAL);
        o.owner.trust = clamp(kept + 0.1 * over + 0.08 * o.fans + drafts[t], 0.0, 1.0);
    }
}

/// The yearly call to contend or rebuild (topic 7 question 1), in March: the
/// GM's read of his roster, the quarterback's age and contract, the cap
/// ahead, the core's age, owner patience and the fans; a GM on the hot seat
/// (low trust) chases now. A readable reason is kept. The season then
/// changes it week by week (`course_week`).
pub(crate) fn choose_modes(w: &mut World) {
    let mean = league_strength(w);
    for t in super::super::franchise::active_teams_in(w, w.year) {
        let r = read_course(w, t, mean);
        let (mode, why) = if r.score > CHASE {
            (
                Mode::Contend,
                if r.qb_good && r.qb_young { "a young quarterback's window" } else { "a roster built to win now" },
            )
        } else if r.score < -CHASE && r.may_rebuild {
            (
                Mode::Rebuild,
                if r.qb_good { "an old core around the quarterback" } else { "no quarterback and a thin roster" },
            )
        } else {
            (Mode::Middle, if r.hot_seat { "a GM on the hot seat chasing wins" } else { "a team in between" })
        };
        let o = &mut w.clubs[t].office;
        o.mode = mode;
        o.why = why.to_string();
    }
}

/// How sure a GM must be to call his club a contender or a rebuild, on the
/// scale of `read_course` (a standard deviation of rosters is about 1).
const CHASE: f64 = 0.6;
/// How far back toward the middle a club must come in season before it gives
/// up a course it has taken, so one Sunday doesn't turn it round and back.
/// Proposed, not confirmed.
const COURSE_HOLD: f64 = 0.15;
/// Games played by which the record speaks for the roster in full: about
/// the trade deadline (week 9). Proposed, not confirmed.
const RECORD_GAMES: f64 = 8.0;
/// What a share of a season's wins is worth on the scale of the roster's
/// standard deviations: real clubs' win shares are about 0.19 apart
/// (nflverse games 2011-2025), so 1 / 0.19. Proposed, not confirmed.
const WIN_SHARE: f64 = 5.2;
/// The playoff odds under which a season is lost: a GM on the hot seat has
/// nothing left to chase and an impatient owner nothing left to wait for.
/// Proposed, not confirmed.
const LOST: f64 = 0.1;

/// What a GM reads his club's course from.
struct Course {
    /// Above `CHASE` a contender, below minus `CHASE` a rebuild.
    score: f64,
    qb_good: bool,
    qb_young: bool,
    hot_seat: bool,
    /// Whether the GM's job and his owner leave him room to rebuild.
    may_rebuild: bool,
}

/// The league's mean roster today.
fn league_strength(w: &World) -> f64 {
    let v: Vec<f64> =
        super::super::franchise::active_teams_in(w, w.year).into_iter().map(|t| w.nfl[t].strength()).collect();
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// The GM's read of where his club stands today. In March it is the roster
/// alone. As the season is played the wins he now expects to finish with
/// take the roster's place, in full by `RECORD_GAMES`; that count reads the
/// record and this week's roster for the games left, so men lost to injured
/// reserve move it too. A franchise quarterback counts whether he plays or is
/// on injured reserve: a club isn't torn down over his lost season.
fn read_course(w: &World, t: usize, mean: f64) -> Course {
    let year = w.year;
    let run = super::bargain::run(w, t);
    let told = run.as_ref().map_or(0.0, |r| clamp(r.played / RECORD_GAMES, 0.0, 1.0));
    let lost = told > 0.0 && super::bargain::race(w, t) < LOST;
    let qb = w.clubs[t]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| p.player.position == Position::QB)
        .filter(|p| p.pro.as_ref().is_some_and(|c| c.status != super::Status::PracticeSquad))
        .map(|p| &p.player)
        .max_by(|a, b| a.overall().same_cmp(&b.overall()).then(b.id.cmp(&a.id)));
    let qb_good = qb.is_some_and(|p| p.overall() >= 80.0);
    let qb_young = qb.is_some_and(|p| p.age <= 27);
    let mut ages = Vec::new();
    for pos in Position::ALL {
        let list = w.clubs[t].depth.get(pos.index()).map_or(&[][..], |d| d.as_slice());
        ages.extend(list.iter().take(super::depth_slots(pos).starters).map(|&i| w.people[i].player.age as f64));
    }
    let core_age = ages.iter().sum::<f64>() / ages.len().max(1) as f64;
    let space = super::space(w, t, year) / super::money::price_cap(year);
    let roster = (w.nfl[t].strength() - mean) / 1.5;
    let season = run.map_or(0.0, |r| WIN_SHARE * (r.expect / r.games - 0.5));
    let o = &w.clubs[t].office;
    let hot_seat = o.owner.trust < 0.35;
    let score = (1.0 - told) * roster
        + told * season
        // A good record without a franchise quarterback is a good record.
        + if qb_good { 0.6 } else { -0.3 * (1.0 - told) }
        + 0.3 * space
        - 0.15 * (core_age - 26.5)
        + if hot_seat && !lost { 0.5 } else { 0.0 }
        + 0.3 * o.fans * (1.0 - o.owner.patience);
    Course { score, qb_good, qb_young, hot_seat, may_rebuild: lost || !hot_seat && o.owner.patience > 0.3 }
}

/// Each Tuesday of the season every front office looks at where it stands
/// again: a contender that keeps losing, or loses its season to injuries,
/// starts to sell, and a club nobody gave a chance that keeps winning buys.
/// The course it settles on stands until March (`choose_modes`). Before, the
/// March call held all season, so a winless club still traded as a contender
/// at the deadline.
///
/// Real sellers of players from the kickoff to the deadline had won 40% of
/// their games and the buyers 57% (nflverse trades and games 2021-2025).
pub(crate) fn course_week(w: &mut World, d: Date) {
    let mean = league_strength(w);
    let buying = d <= w.dates.trade_deadline.date;
    for t in super::super::franchise::active_teams_in(w, w.year) {
        if super::bargain::run(w, t).is_none_or(|r| r.played < 1.0) {
            continue;
        }
        let r = read_course(w, t, mean);
        let was = w.clubs[t].office.mode;
        let bar = |m: Mode| if was == m { CHASE - COURSE_HOLD } else { CHASE };
        let mode = if r.score > bar(Mode::Contend) {
            Mode::Contend
        } else if r.score < -bar(Mode::Rebuild) && r.may_rebuild {
            Mode::Rebuild
        } else {
            Mode::Middle
        };
        if mode == was {
            continue;
        }
        let rec = record(w, t);
        let o = &mut w.clubs[t].office;
        o.mode = mode;
        o.why = match mode {
            Mode::Contend => format!("{rec} and buying for a run"),
            Mode::Middle => format!("{rec} and in between"),
            Mode::Rebuild => format!("{rec} and playing for next year"),
        };
        // What the league's reporters hear, while a trade can still be made.
        // Your own club's course is yours to say.
        if !buying || crate::world::front_office::seat_head_club(w, t) {
            continue;
        }
        let name = &w.nfl[t].name;
        let text = match mode {
            Mode::Contend => format!("The {name}, now {rec}, are calling around for help before the trade deadline."),
            Mode::Rebuild => format!("The {name}, now {rec}, are listening to offers for their veterans."),
            Mode::Middle => continue,
        };
        super::market::post(w, d, Some(t), None, Loudness::Small, Kind::News, text);
    }
}

/// A club's record this season, as a paper prints it: 3-5, 4-4-1.
fn record(w: &World, t: usize) -> String {
    let Some(s) = w.nfl_season.as_ref() else { return String::new() };
    let tied = if s.ties[t] > 0 { format!("-{}", s.ties[t]) } else { String::new() };
    format!("{}-{}{tied}", s.wins[t], s.losses[t])
}
