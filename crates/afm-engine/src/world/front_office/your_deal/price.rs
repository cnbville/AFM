//! What a deal costs the man who pays it, and how far he'd go (hidden).
//!
//! Every term is a sum a year to him: the pay; what he'd owe a coach he
//! lets go, by how often jobs like it end that way and how much would be
//! left then; less what he'd get back from one who leaves; the bonuses by
//! how often the program gets there; the staff's money; a project; the last
//! word on the roster. So a trade that costs him nothing more is a yes, and
//! asking for years where the guarantee is small costs him little, as it
//! does at a real table.

use super::{Bonus, Package, Term, longest, open_terms};
use crate::same::Same;
use crate::world::World;
use crate::world::bar::{self, Rung};
use crate::world::coach::{Contract, Employer, Role};
use crate::world::data::Division;
use crate::world::folk::boss::GoalKind;
use crate::world::folk::{Team, bar_goals};
use crate::world::front_office::market;
use crate::world::staff::{self, deals, pay};
use crate::world::storylines::credit;

/// How often a season ends with the coach let go, by job: FBS head coaches
/// about one in ten, NFL head coaches nearly one in five, assistants with
/// the staff they came with (the world's own reviews run at these rates).
const FIRED: [f64; 7] = [0.10, 0.08, 0.06, 0.18, 0.20, 0.18, 0.22];
/// How often one is hired away: seldom from a power conference job, more
/// from the rest of the FBS.
const AWAY: [f64; 4] = [0.04, 0.10, 0.08, 0.06];
/// What an offset saves him of what he'd owe: most coaches work again soon
/// (64.5% of fired FBS and NFL head coaches the next season,
/// `data/real-world/coach_after_firing.json`), many for far less.
const OFFSET_SAVES: f64 = 0.6;
/// A dollar of bonus weighs less than a dollar of pay: the season that
/// earns it brings the money it is paid from.
const BONUS_WEIGHT: f64 = 0.6;
/// Staff money he'd partly have spent anyway.
const STAFF_WEIGHT: f64 = 0.7;
/// The exit money he may get one day, as he weighs it today.
const EXIT_WEIGHT: f64 = 0.7;
/// A promised project, as a share of the job's pay line a year: it comes
/// out of donors' and the building budget's pockets more than his.
const PROJECT: f64 = 0.06;
/// The last word on an NFL roster, the same way: it costs a meddling owner
/// more.
const SAY: [f64; 2] = [0.12, 0.25];
/// How far past his first offer he goes for a man he wants with all his
/// heart, as a share of the pay.
const ROOM: f64 = 0.30;
/// The least he keeps in his pocket.
const POCKET: f64 = 0.04;

/// What a season pays on a job's usual deal, as shares of a year's pay
/// (deepest step of a ladder only). The top of the game reads from real
/// deals: Lane Kiffin's at LSU pays $150,000 for a first playoff round to
/// $1 million for the title on $13 million a year; Kirby Smart's can earn
/// $1.8 million more on $13.3 million, Dabo Swinney's $1.5 million on $11.1
/// million; lower pay carries bigger shares.
const POWER: [(Rung, f64); 8] = [
    (Rung::Bowl, 0.01),
    (Rung::TitleGame, 0.015),
    (Rung::ConferenceTitle, 0.035),
    (Rung::Playoffs, 0.03),
    (Rung::Round(2), 0.045),
    (Rung::Round(1), 0.06),
    (Rung::Round(0), 0.08),
    (Rung::Title, 0.12),
];
const FBS: [(Rung, f64); 8] = [
    (Rung::Bowl, 0.03),
    (Rung::TitleGame, 0.03),
    (Rung::ConferenceTitle, 0.08),
    (Rung::Playoffs, 0.08),
    (Rung::Round(2), 0.10),
    (Rung::Round(1), 0.13),
    (Rung::Round(0), 0.17),
    (Rung::Title, 0.25),
];
const SMALL: [(Rung, f64); 6] = [
    (Rung::ConferenceTitle, 0.05),
    (Rung::Playoffs, 0.03),
    (Rung::Round(2), 0.05),
    (Rung::Round(1), 0.07),
    (Rung::Round(0), 0.10),
    (Rung::Title, 0.15),
];
const NFL: [(Rung, f64); 5] = [
    (Rung::DivisionTitle, 0.03),
    (Rung::Playoffs, 0.04),
    (Rung::Round(1), 0.06),
    (Rung::Round(0), 0.08),
    (Rung::Title, 0.12),
];
const ASSISTANT: [(Rung, f64); 4] =
    [(Rung::Bowl, 0.04), (Rung::ConferenceTitle, 0.06), (Rung::Playoffs, 0.08), (Rung::Title, 0.12)];
const NFL_ASSISTANT: [(Rung, f64); 2] = [(Rung::Playoffs, 0.03), (Rung::Title, 0.08)];
/// The team's grades (academic bonuses are standard in college deals).
const GRADES: f64 = 0.01;

/// Where a mark stands on a ladder that pays its deepest step only: the
/// ladder and the step. None for a mark that pays on its own.
pub fn ladder(team: Team, mark: GoalKind) -> Option<(u8, u8)> {
    Some(match bar_goals::rung(team, mark)? {
        Rung::Bowl => (0, 0),
        Rung::Playoffs => (0, 1),
        Rung::Round(k) => (0, 7u8.saturating_sub(k)),
        Rung::Title => (0, 8),
        Rung::TitleGame => (1, 0),
        Rung::ConferenceTitle => (1, 1),
        _ => return None,
    })
}

/// The most one season can pay in bonuses: each ladder at its best step,
/// and every mark that pays on its own.
pub fn most(team: Team, bonuses: &[Bonus]) -> f64 {
    let mut best = [0.0f64; 2];
    let mut sum = 0.0;
    for b in bonuses {
        match ladder(team, b.mark) {
            Some((l, _)) => best[usize::from(l)] = best[usize::from(l)].max(b.pays),
            None => sum += b.pays,
        }
    }
    sum + best.iter().sum::<f64>()
}

/// The marks a job pays for and what its usual deal pays.
fn usual_bonuses(w: &World, e: Employer, role: Role, salary: f64) -> Vec<Bonus> {
    let team = Team::from_employer(e);
    let head = role == Role::HeadCoach;
    let list: &[(Rung, f64)] =
        match e {
            Employer::College(_) if !head => &ASSISTANT,
            Employer::College(p) if w.programs[p].division == Division::FBS => {
                if w.programs[p].power_conference(w.year) { &POWER } else { &FBS }
            }
            Employer::College(_) => &SMALL,
            Employer::Nfl(_) if head => &NFL,
            Employer::Nfl(_) => &NFL_ASSISTANT,
            _ => return Vec::new(),
        };
    let season = crate::world::folk::boss::goal_season(w, team);
    let games = crate::world::folk::boss::goal_games(w, team);
    let Some((level, _)) = bar::at(w, team) else { return Vec::new() };
    let mut out: Vec<Bonus> = list
        .iter()
        .filter(|(r, _)| bar_goals::open_to(w, team, *r, season))
        .map(|&(r, share)| Bonus { mark: bar_goals::goal(level, r, games), pays: said_bonus(salary * share) })
        .collect();
    if head && matches!(e, Employer::College(_)) {
        out.push(Bonus { mark: GoalKind::Grades, pays: said_bonus(salary * GRADES) });
    }
    out
}

/// A year's pay as it is written in a deal: to $50,000 from two million up,
/// $10,000 from half a million, $5,000 from $100,000, else $1,000.
pub fn said(x: f64) -> f64 {
    let step = match x {
        x if x >= 2_000_000.0 => 50_000.0,
        x if x >= 500_000.0 => 10_000.0,
        x if x >= 100_000.0 => 5_000.0,
        _ => 1_000.0,
    };
    (x / step).round() * step
}

/// A share as it is written in a deal: whole percents.
fn whole(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// A deal the world worked out as it is put on paper: the pay in the steps
/// people talk in, the shares in whole percents. Every place that names it
/// (his letter, the meeting, the table) then says the same sums.
pub(crate) fn written(k: Contract) -> Contract {
    Contract { salary: said(k.salary), buyout_share: whole(k.buyout_share), exit_share: whole(k.exit_share), ..k }
}

/// A bonus the same way: $50,000 steps from half a million, $25,000 from
/// $100,000, $5,000 from $20,000, else $500.
pub fn said_bonus(x: f64) -> f64 {
    let step = match x {
        x if x >= 500_000.0 => 50_000.0,
        x if x >= 100_000.0 => 25_000.0,
        x if x >= 20_000.0 => 5_000.0,
        _ => 500.0,
    };
    (x / step).round() * step
}

/// What a job usually pays a man who takes it, term by term: the middle of
/// the market, to hold an offer against.
pub fn usual(w: &World, e: Employer, role: Role) -> Package {
    let me = market::me(w).unwrap_or(0);
    let salary = said(staff::pay_for(w, e, role));
    let years = deals::length(w, me, e, role).clamp(1, i32::from(longest(w, e, role)));
    let (buyout, exit, offset) = deals::terms(w, me, e, role, years);
    Package {
        salary,
        years: years as u8,
        buyout: whole(buyout),
        exit: whole(exit),
        offset: offset && buyout > 0.0,
        bonuses: usual_bonuses(w, e, role, salary),
        ..Package::default()
    }
}

/// What a job's deal opens with at a salary: its usual terms, a little less
/// from a man who watches every dollar, and a guaranteed year more with a
/// bigger buyout where the job is volatile (update 2, S10).
pub(crate) fn opening(w: &World, e: Employer, role: Role, salary: f64, years: Option<u8>) -> Package {
    let mut p = usual(w, e, role);
    p.salary = if matches!(e, Employer::HighSchool(_)) { salary } else { said(salary) };
    p.bonuses = usual_bonuses(w, e, role, p.salary);
    let team = Team::from_employer(e);
    if role == Role::HeadCoach && matches!(e, Employer::College(_)) {
        // He'll see whether you noticed.
        if crate::world::folk::boss::boss(w, team).tight >= TIGHT {
            p.buyout = (p.buyout - TIGHT_BUYOUT).max(0.0);
            p.exit = (p.exit * TIGHT_EXIT).min(EXIT_MOST);
        }
    }
    if let Some((more, share)) = (role == Role::HeadCoach).then(|| credit::hazard(w, e)).flatten() {
        p.years = p.years.saturating_add(more);
        p.buyout = (p.buyout * (1.0 + share)).min(1.0);
    }
    if let Some(y) = years {
        p.years = y;
    }
    p.years = p.years.clamp(1, longest(w, e, role));
    p.buyout = whole(p.buyout);
    p.exit = whole(p.exit);
    p
}

/// How tight with money (1-20) he must be to start you under the usual
/// guarantee, by how much, and how much more he'd have you owe.
const TIGHT: f64 = 13.0;
const TIGHT_BUYOUT: f64 = 0.10;
const TIGHT_EXIT: f64 = 1.5;
/// The most of the rest a coach agrees to owe: P.J. Fleck's at Minnesota
/// started at $10 million, about two fifths of the deal.
pub const EXIT_MOST: f64 = 0.5;

/// How much he wants the man at this place on his list, 0 to 1: his first
/// name most, less down the list, give or take what only he knows; a
/// volatile job can't be choosy.
pub(crate) fn want(w: &World, e: Employer, role: Role, rank: usize) -> f64 {
    let volatile = role == Role::HeadCoach && credit::hazard(w, e).is_some();
    let (team, id) = Team::from_employer(e).parts();
    let his = super::draw(w, 0x11, (team.len() as u64) << 40 ^ (id as u64) << 16 ^ w.year as u64) - 0.5;
    (0.88 - 0.12 * rank as f64 + 0.24 * his + if volatile { 0.15 } else { 0.0 }).clamp(0.2, 1.0)
}

/// How much further than his first offer he'd go in all, a year: by how
/// much he wants you, within what the job can pay.
pub(crate) fn room(w: &World, e: Employer, role: Role, first: &Package, want: f64) -> f64 {
    let Some(me) = market::me(w) else { return 0.0 };
    match e {
        // Nothing but a paid assistant and a project to talk about: he can
        // do one of them, or both for a man the town wants.
        Employer::HighSchool(h) => {
            let r = w.high_schools[h].resources;
            stipend_line(w, h) * (0.5 + 1.3 * want * (0.4 + 0.6 * r))
        }
        _ => {
            let top = pay::reach(w, me, e, role);
            let open = first.salary;
            (open * ROOM * (0.35 + 0.65 * want)).min((top - open).max(0.0)).max(open * POCKET)
        }
    }
}

/// The yardstick of a high school's extras: what one more paid assistant
/// costs a year.
fn stipend_line(w: &World, h: usize) -> f64 {
    2_500.0 + 5_500.0 * w.high_schools[h].resources
}

/// How often a program gets to a mark that pays.
struct Chance {
    mark: GoalKind,
    /// The ladder it is a step of, and which step.
    step: Option<(u8, u8)>,
    share: f64,
}

/// What a deal costs him, term by term, at one job today.
pub struct Price {
    fired: f64,
    away: f64,
    /// What the staff's money comes to a year.
    staff: f64,
    project: f64,
    say: f64,
    chances: Vec<Chance>,
    wins: Vec<f64>,
    /// The most a buyout can come to, in years of pay
    /// (`sports_act::cap_years`).
    cap: f64,
}

impl Price {
    pub fn of(w: &World, e: Employer, role: Role) -> Price {
        let team = Team::from_employer(e);
        let head = role == Role::HeadCoach;
        let line = staff::pay_for(w, e, role);
        let (fired, away) = match e {
            Employer::College(_) if !head => (FIRED[5], AWAY[1]),
            Employer::College(p) => match w.programs[p].division {
                Division::FBS if w.programs[p].power_conference(w.year) => (FIRED[0], AWAY[0]),
                Division::FBS => (FIRED[0], AWAY[1]),
                Division::FCS => (FIRED[1], AWAY[2]),
                _ => (FIRED[2], AWAY[3]),
            },
            Employer::Nfl(_) => (if head { FIRED[3] } else { FIRED[6] }, 0.0),
            _ => (FIRED[4], 0.0),
        };
        let b = crate::world::folk::boss::boss(w, team);
        let project = line * PROJECT * (0.7 + 0.6 * b.tight / 20.0);
        let (staff, project) = match e {
            Employer::HighSchool(h) => (stipend_line(w, h) / super::SCHOOL_STAFF, stipend_line(w, h) * 0.8),
            // A college's support staff, an NFL club's assistants' pool; about
            // half the head coach's pay where no books are open yet.
            Employer::College(p) => (crate::world::finance::college::staff_line(w, p).unwrap_or(0.5 * line), project),
            Employer::Nfl(t) => (crate::world::finance::nfl::assistant_pool(w, t, w.year), project),
            Employer::Other(_) => (0.0, project),
        };
        let season = crate::world::folk::boss::goal_season(w, team);
        let chances = marks(w, e, role)
            .into_iter()
            .map(|mark| Chance { mark, step: ladder(team, mark), share: chance(w, team, mark, season) })
            .collect();
        Price {
            fired,
            away,
            staff,
            project,
            say: line * (SAY[0] + (SAY[1] - SAY[0]) * b.meddling / 20.0),
            chances,
            wins: (0..=17).map(|n| wins_chance(w, team, n)).collect(),
            cap: crate::world::sports_act::cap_years(w, e).unwrap_or(f64::INFINITY),
        }
    }

    /// The whole deal, a year.
    pub fn cost(&self, p: &Package) -> f64 {
        let y = f64::from(p.years.max(1));
        // A year added by a good season makes more of it left.
        let adds = p.roll.map_or(0.0, |n| self.wins.get(usize::from(n)).copied().unwrap_or(0.0));
        let (mut there, mut stays) = (1.0, 1.0);
        let (mut owed, mut back) = (0.0, 0.0);
        for t in 1..=p.years.max(1) {
            let left = y - f64::from(t) + adds * f64::from(t - 1);
            // Past the law's cap a bigger share of the rest pays no more.
            owed += there * self.fired * left.min(self.cap / p.buyout);
            back += stays * self.away * left.min(self.cap / p.exit);
            there *= 1.0 - self.fired;
            stays *= 1.0 - self.away;
        }
        let offset = if p.offset { OFFSET_SAVES } else { 1.0 };
        p.salary * (1.0 + p.buyout * offset * owed / y - p.exit * EXIT_WEIGHT * back / y)
            + self.bonuses(p) * BONUS_WEIGHT
            + p.staff * self.staff * STAFF_WEIGHT
            + if p.facility { self.project } else { 0.0 }
            + if p.say { self.say } else { 0.0 }
    }

    /// What the bonuses pay in an average season: the deepest step of each
    /// ladder, by how often the program gets to it.
    fn bonuses(&self, p: &Package) -> f64 {
        let mut sum = 0.0;
        let mut steps: Vec<(u8, u8, f64, f64)> = Vec::new();
        for b in &p.bonuses {
            let Some(c) = self.chances.iter().find(|x| x.mark == b.mark) else { continue };
            match c.step {
                Some((l, k)) => steps.push((l, k, b.pays, c.share)),
                None => sum += b.pays * c.share,
            }
        }
        steps.sort_by_key(|x| (x.0, x.1));
        let mut best = (u8::MAX, 0.0);
        for (l, _, pays, share) in steps {
            if best.0 != l {
                best = (l, 0.0);
            }
            let more: f64 = pays - best.1;
            if more > 0.0 {
                sum += more * share;
                best.1 = pays;
            }
        }
        sum
    }

    /// What one term of `to` adds over the same term of `from`, all else as
    /// in `from`.
    pub fn adds(&self, t: Term, from: &Package, to: &Package) -> f64 {
        let mut p = from.clone();
        p.take(t, to);
        self.cost(&p) - self.cost(from)
    }
}

/// The marks a job's deal can pay for.
fn marks(w: &World, e: Employer, role: Role) -> Vec<GoalKind> {
    if !open_terms(w, e, role).contains(&Term::Bonuses) {
        return Vec::new();
    }
    usual_bonuses(w, e, role, 1.0e6).into_iter().map(|b| b.mark).collect()
}

/// A team's last ten seasons: wins and what each reached.
pub(super) fn lately(w: &World, team: Team) -> Vec<(u32, Vec<Rung>)> {
    let year = w.year;
    let since = |y: i32| y >= year - 10 && y <= year;
    match team {
        Team::College(p) => w.programs[p]
            .seasons
            .iter()
            .filter(|s| since(s.year))
            .map(|s| (s.wins + s.vacated, bar::reached_college(s)))
            .collect(),
        Team::Nfl(t) => w
            .nfl_seasons
            .iter()
            .filter(|s| s.team == t && since(s.year))
            .map(|s| (s.wins, bar::reached_nfl(s)))
            .collect(),
        Team::High(h) => w.high_schools[h]
            .seasons
            .iter()
            .filter(|s| since(s.year))
            .map(|s| (s.wins + s.vacated, bar::reached_hs(s)))
            .collect(),
        Team::Other(_) => Vec::new(),
    }
}

/// How many of the program's last ten seasons a mark would have paid, and
/// how many it has.
pub fn paid_lately(w: &World, team: Team, mark: GoalKind) -> Option<(usize, usize)> {
    let seasons = lately(w, team);
    let r = match mark {
        GoalKind::Wins(n) => {
            return (!seasons.is_empty())
                .then(|| (seasons.iter().filter(|s| s.0 >= u32::from(n)).count(), seasons.len()));
        }
        m => bar_goals::rung(team, bar_goals::at_level(w, team, m))?,
    };
    (!seasons.is_empty()).then(|| (seasons.iter().filter(|s| s.1.contains(&r)).count(), seasons.len()))
}

/// How often the program reaches a mark: its own last ten seasons, steadied
/// by five of what its level's teams do.
fn chance(w: &World, team: Team, mark: GoalKind, season: i32) -> f64 {
    match mark {
        // Only a team clearly worse than most misses it.
        GoalKind::Grades => 0.8,
        GoalKind::BeatRival => 0.5,
        m => {
            let share = bar_goals::worth(w, team, m, season).map_or(0.05, |x| 0.5f64.same_powf(x));
            let (hit, n) = paid_lately(w, team, m).unwrap_or((0, 0));
            (hit as f64 + 5.0 * share) / (n as f64 + 5.0)
        }
    }
}

/// How often the program wins this many: the same read, on a season of
/// about its level's length.
fn wins_chance(w: &World, team: Team, n: u32) -> f64 {
    let (middle, spread) = match team {
        Team::Nfl(_) => (8.5, 1.9),
        _ => (6.5, 1.5),
    };
    let share = 1.0 / (1.0 + ((f64::from(n) - middle) / spread).same_exp());
    let seasons = lately(w, team);
    let hit = seasons.iter().filter(|s| s.0 >= n).count() as f64;
    (hit + 5.0 * share) / (seasons.len() as f64 + 5.0)
}
