//! The coaching market (realism audit item 6, Cain 2026-11-15): a coach's
//! pay is bid up by who else wants him and by his results, not set by the
//! job alone.
//!
//! - The job's line (`salary`) is now only what that employer usually pays
//!   for the job: its budget line.
//! - What it can pay at most (`cap`) is its line stretched: a college's
//!   line reads what its department earns (realism audit item 9 on the
//!   seed 321 world), an NFL owner's line his money.
//! - His market read (`refresh`, `read`) is what the market says he is
//!   worth on his rung: the men of one level and rung ranked by how hot
//!   they are, the jobs ranked by their lines, the k-th hottest man worth
//!   the k-th richest job's line, the top names more for the bidding.
//! - A man new to a job's level or rung is priced between the job's price
//!   and a raise on what he has been paid, by how far he has proven
//!   himself for it (`newcomer`).
//! - A search's offer (`offer`) beats what he makes and his read; his
//!   school can counter (`auction`): both go up until one can't, and the
//!   price lands just past the loser's top. He leaves at it or stays with
//!   the raise.
//! - A kept head coach after a good year, and an assistant whose deal runs
//!   out, re-sign at their read (`renewed`).
//!
//! Every size here is proposed, not confirmed.

use super::{deals, hotness, salary};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Contract, Employer, Role};
use crate::world::data::Division;

/// A college stretches its line this far for one man, by rung (head coach,
/// coordinator, position coach): Kirby Smart's $13.3M (2024) against the
/// SEC's $7.5M average and a MAC school's top $1.26M against its $0.85M
/// (USA Today), the best coordinators' $3M, the best position coaches'
/// $1M+. Before realism audit item 9 it was a share of a budget read by
/// prestige (7%, 1.6%, 0.6%), so a Group of 5 school could pay $4-6M.
const COLLEGE_STRETCH: [f64; 3] = [1.4, 1.5, 1.5];
/// An NFL owner stretches his line this far for the man he wants (Andy
/// Reid, reported over $20M).
const NFL_STRETCH: f64 = 1.6;
/// The top names of a rung go for more than the k-th line: they are bid on
/// by several jobs at once. Rank 0 gets 1 + this, fading by half a rank.
const TOP_PREMIUM: f64 = 0.25;
/// A search's first offer: the first name on its list gets this times the
/// line, each name further down 0.03 less, never under 0.85.
const FIRST_WANT: f64 = 1.15;
/// A man in a job wants this much more to move across or down; a promotion
/// pays its own way.
const MOVE_PREMIUM: f64 = 1.15;
const PROMOTION_PREMIUM: f64 = 1.05;
/// A man out of work has no leverage.
const OUT_OF_WORK: f64 = 0.9;
/// His school goes up to this much over his read (or his pay) to keep him,
/// the suitor up to this much over its first offer.
const KEEP_STRETCH: f64 = 1.25;
const SUITOR_STRETCH: f64 = 1.3;
/// The chance his school counters when it wants to keep him.
const COUNTER_CHANCE: f64 = 0.7;

/// A man new to a job's level and rung (Cain 2026-12-13: "If i'm taking a
/// risk on a highschool coach or coordinator. I shouldn't need 1.8 mil to
/// convince him"): the job's price is met only as far as he has proven
/// himself for it; the rest of the way he is priced from what he has been
/// paid, a raise on it, as Gus Malzahn went from Springdale High ($84K) to
/// Arkansas's offensive coordinator at $150K in 2006, about half what the
/// SEC's coordinators made (Talk Business, Arkansas records). The weight
/// on the job's price is this times his proof (half for coaching at all,
/// half for how far the level he made his name at shows against the job's
/// level: a high school man's 0.3 reads 0.65, an FCS man's 0.7 reads 0.85)
/// times his want for the step. Proposed, not confirmed.
const NEW_SHARE: f64 = 0.6;
/// The raise a man new to a job asks over what he has been paid.
const STEP_RAISE: f64 = 1.05;
/// A school or club pays even a newcomer as one of its men at the job: at
/// least this share of the job's line (Power 4 coordinators averaged $1.1M
/// in 2024, USA Today, and few are paid under a few hundred thousand).
/// Proposed, not confirmed.
const BAND_FLOOR: f64 = 0.15;

/// An NFL head coach's deal, in seasons.
const NFL_YEARS: i32 = 5;

/// Coaches' pay in a year against 2024's (`finance::data::coach_index`): the
/// one step from the pay lines, which are written in 2024 dollars, to the
/// year's own. A deal is struck in the dollars of its year and stays there:
/// a man on a five-year deal falls behind the market until he is extended.
pub(crate) fn year_index(year: i32) -> f64 {
    crate::world::finance::data::coach_index(year)
}

/// How far coaches' pay has moved over the last `years` seasons, 1 or more:
/// what keeps a man who signs again after a deal of that length level with
/// his job's line.
pub(crate) fn caught_up(w: &World, years: i32) -> f64 {
    (year_index(w.year) / year_index(w.year - years.max(0))).max(1.0)
}

fn rung_of(role: Role) -> u8 {
    match role {
        Role::HeadCoach => 0,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
        Role::PositionCoach(_) => 2,
    }
}

/// What he has been paid to do this job or more: his pay now and, for each
/// job he held, what its employer pays today for this job when he held it
/// at this rung or above, else for the job he held. None for a man with no
/// job on record (a fresh name drawn for a search).
fn proven_pay(w: &World, c: usize, role: Role) -> Option<f64> {
    let co = &w.coaches[c];
    let at = |e: Employer, held: Role| salary(w, e, if rung_of(held) <= rung_of(role) { role } else { held });
    let mut best: Option<f64> = None;
    let mut add = |x: f64| best = Some(best.map_or(x, |b: f64| b.max(x)));
    if co.job.is_some() || co.junior_now().is_some() {
        add(crate::world::folk::hiring::pay_now(w, c));
    }
    if let Some(j) = co.job {
        add(at(j.employer, j.role));
    }
    for s in &co.history {
        add(at(s.employer, s.role));
    }
    best.filter(|x| *x > 0.0)
}

/// The price of a job (`price`, what a proven man would get) for this man:
/// as far as he has proven himself for it, the price; the rest of the way
/// a raise on what he has been paid (`proven_pay`), never under the job's
/// band. A man who has been paid this job's line already, or more, has
/// proven himself for it and gets the price. His want for the step pulls it down: a young, ambitious man
/// takes less for the chance (`hiring::promotion_worth`).
pub(crate) fn newcomer(w: &World, c: usize, e: Employer, role: Role, price: f64) -> f64 {
    let Some(paid) = proven_pay(w, c, role) else { return price };
    let line = salary(w, e, role);
    let anchor = paid * STEP_RAISE;
    if paid >= line || anchor >= price {
        return price;
    }
    let job = super::employer_seen(w, e).shows;
    let his = super::earned(w, c).map_or(job, |s| s.shows);
    let proof = (his / job).clamp(0.0, 1.0);
    let co = &w.coaches[c];
    let worth = crate::world::folk::hiring::promotion_worth(co.personality.ambition, co.age);
    let want = (1.0 - 0.25 * (worth - 0.5)).clamp(0.6, 1.1);
    let k = (NEW_SHARE * (0.5 + 0.5 * proof) * want).clamp(0.0, 1.0);
    let blend = price.same_powf(k) * anchor.same_powf(1.0 - k);
    blend.max(BAND_FLOOR * line).min(price)
}

/// The market group of a job: (level, rung), or none for a high school and
/// the other leagues, which pay their own fixed ways.
fn group(w: &World, e: Employer, role: Role) -> Option<(u8, u8)> {
    let rung = match role {
        Role::HeadCoach => 0,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
        Role::PositionCoach(_) => 2,
    };
    let level = match e {
        Employer::College(p) => match w.programs[p].division {
            Division::FBS => 0,
            Division::FCS => 1,
            _ => 2,
        },
        Employer::Nfl(_) => 3,
        _ => return None,
    };
    Some((level, rung))
}

/// The most an employer can pay one man in a job a year.
pub(crate) fn cap(w: &World, e: Employer, role: Role) -> f64 {
    let line = salary(w, e, role);
    let rung = match role {
        Role::HeadCoach => 0,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
        Role::PositionCoach(_) => 2,
    };
    match e {
        Employer::College(_) => line * COLLEGE_STRETCH[rung],
        Employer::Nfl(_) => line * NFL_STRETCH,
        _ => line,
    }
}

/// The most an employer can pay this man a year: what it can pay for the
/// job, less what getting him out of his deal costs it a year of his new
/// one (`deals::moving_cost`). A rich school hardly feels a buyout; one
/// already at its top can't get the man.
pub(crate) fn reach(w: &World, c: usize, e: Employer, role: Role) -> f64 {
    let top = cap(w, e, role);
    (top - deals::moving_cost(w, c, e, role)).max(0.0)
}

/// Every college and NFL coach's market read on his rung, refreshed before
/// each carousel and each signing day (kept on the save, so a loaded world
/// plays the same).
pub(crate) fn refresh(w: &mut World) {
    let mut men: std::collections::HashMap<(u8, u8), Vec<(usize, f64)>> = Default::default();
    let mut lines: std::collections::HashMap<(u8, u8), Vec<f64>> = Default::default();
    for p in 0..w.programs.len() {
        if !w.programs[p].plays(w.year) && !w.programs[p].plays(w.year + 1) {
            continue;
        }
        let e = Employer::College(p);
        for role in super::college_roles() {
            let Some(g) = group(w, e, role) else { continue };
            lines.entry(g).or_default().push(salary(w, e, role));
        }
    }
    for t in 0..w.nfl.len() {
        if !crate::world::franchise::active_in(w, t, w.year) && !crate::world::franchise::active_in(w, t, w.year + 1) {
            continue;
        }
        let e = Employer::Nfl(t);
        for role in super::nfl_roles() {
            lines.entry((3, group(w, e, role).map_or(0, |g| g.1))).or_default().push(salary(w, e, role));
        }
    }
    for c in 0..w.coaches.len() {
        let Some(job) = w.coaches[c].job else { continue };
        let Some(g) = group(w, job.employer, job.role) else { continue };
        // Ranked as his own level's market sees him (coach standing reads
        // the résumé).
        let reader = super::employer_seen(w, job.employer);
        men.entry(g).or_default().push((c, hotness(w, c, reader)));
    }
    let mut read: Vec<(u32, f32)> = Vec::new();
    for (g, mut list) in men {
        let mut ls = lines.remove(&g).unwrap_or_default();
        if ls.is_empty() {
            continue;
        }
        ls.sort_by(|a, b| b.same_cmp(a));
        list.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        for (k, (c, _)) in list.into_iter().enumerate() {
            let line = ls[k.min(ls.len() - 1)];
            let premium = 1.0 + TOP_PREMIUM * (-(k as f64) / 2.0).same_exp();
            read.push((c as u32, (line * premium) as f32));
        }
    }
    // order-ok: a coach has one job, so one row.
    read.sort_by_key(|x| x.0);
    w.folk.staff.market = read;
    ensure_nfl_contracts(w);
}

/// Where his name places him on his rung's market today, 0 (the hottest)
/// to 1 (the coldest): the share of the men on his rung whose name is
/// hotter than his (`hotness`, read live: the order the market read pairs
/// to the pay lines). What a coach of yours knows of his own way out
/// (leverage lane LV1). None for a man with no rung (a high school or
/// another league's job) or alone on it. Each man is read as his own
/// level's market reads him, as `refresh` ranks them (coach standing reads
/// the résumé).
pub(crate) fn heat_place(w: &World, c: usize) -> Option<f64> {
    let job = w.coaches.get(c)?.job?;
    let g = group(w, job.employer, job.role)?;
    let mine = hotness(w, c, super::employer_seen(w, job.employer));
    let (mut n, mut hotter) = (0usize, 0usize);
    for (k, co) in w.coaches.iter().enumerate() {
        if k == c {
            continue;
        }
        let Some(j) = co.job else { continue };
        if group(w, j.employer, j.role) != Some(g) {
            continue;
        }
        n += 1;
        if hotness(w, k, super::employer_seen(w, j.employer)) > mine {
            hotter += 1;
        }
    }
    (n > 0).then_some(hotter as f64 / n as f64)
}

/// His market read on his rung, if he has one.
pub(crate) fn read(w: &World, c: usize) -> Option<f64> {
    let m = &w.folk.staff.market;
    m.binary_search_by_key(&(c as u32), |x| x.0).ok().map(|k| m[k].1 as f64)
}

/// NFL head coaches sign deals too (four or five years, all of it owed on
/// a firing): a world from before this change gives each one now.
fn ensure_nfl_contracts(w: &mut World) {
    let year = w.year;
    for t in 0..w.nfl.len() {
        let Some(c) = w.nfl[t].head_coach else { continue };
        if w.coaches[c].contract.is_some() {
            continue;
        }
        let since = w.coaches[c].job.map_or(year, |j| j.since);
        let line = salary(w, Employer::Nfl(t), Role::HeadCoach);
        let salary = line * (0.8 + 0.4 * w.coaches[c].reputation / 20.0);
        let mut through = since + 4;
        if through < year {
            through = year + (crate::world::folk::roll(w, 0x000C_0AC4, c as u64) * 3.0) as i32;
        }
        w.coaches[c].contract = Some(deals::deal(w, c, Employer::Nfl(t), Role::HeadCoach, salary, through, NFL_YEARS));
    }
}

/// A new NFL head coach's deal: five years, fully owed.
pub(crate) fn nfl_contract(w: &World, c: usize, t: usize, since: i32) -> Contract {
    let line = salary(w, Employer::Nfl(t), Role::HeadCoach);
    let salary = line * (0.8 + 0.4 * w.coaches[c].reputation / 20.0);
    deals::deal(w, c, Employer::Nfl(t), Role::HeadCoach, salary, since + 4, NFL_YEARS)
}

fn is_promotion(from: Role, to: Role) -> bool {
    let r = |x: Role| match x {
        Role::HeadCoach => 2,
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => 1,
        Role::PositionCoach(_) => 0,
    };
    r(to) > r(from)
}

/// A search's first offer to the man at `rank` on its list.
pub(crate) fn offer(w: &World, c: usize, e: Employer, role: Role, rank: usize) -> f64 {
    let line = salary(w, e, role);
    let top = reach(w, c, e, role);
    let want = (FIRST_WANT - 0.03 * rank as f64).max(0.85);
    // A man new to the level or the rung is priced as one (`newcomer`).
    let price = newcomer(w, c, e, role, line * want);
    let co = &w.coaches[c];
    let Some(job) = co.job else {
        return (price * OUT_OF_WORK).min(top);
    };
    let now = crate::world::folk::hiring::pay_now(w, c);
    let promotion = is_promotion(job.role, role);
    let mut x = price;
    x = x.max(now * if promotion { PROMOTION_PREMIUM } else { MOVE_PREMIUM });
    // His read prices him on his own rung and level only.
    if !promotion && group(w, job.employer, job.role) == group(w, e, role) {
        x = x.max(read(w, c).unwrap_or(0.0));
    }
    x.min(top)
}

/// The bidding when his school hears he means to go: it counters up to
/// what it would pay to keep him, the suitor answers up to its own top,
/// 5% at a time. Returns (the suitor's last offer, what he'd make if he
/// stays), or none when his school doesn't counter.
pub(crate) fn auction(w: &World, c: usize, offer: f64, e: Employer, role: Role) -> Option<(f64, f64)> {
    let co = &w.coaches[c];
    let job = co.job?;
    if !matches!(job.employer, Employer::College(_) | Employer::Nfl(_)) {
        return None;
    }
    // Your own staff is yours to keep or let go; the world doesn't counter
    // for you.
    let you = crate::world::front_office::market::me(w);
    let boss = match job.employer {
        Employer::College(p) => w.programs[p].head_coach,
        Employer::Nfl(t) => w.nfl[t].head_coach,
        _ => None,
    };
    if you.is_some() && (you == boss || you == Some(c)) {
        return None;
    }
    // It wants him back: his results at or over what was expected, or a
    // name above the middle of the profession as his school sees him.
    let good = co.recent.last().is_some_and(|&r| r >= 0.0) || super::standing_at(w, c, job.employer) >= 11.0;
    if !good || crate::world::folk::roll(w, 0xB1D5, (c as u64) << 20 ^ w.today.0 as u64) >= COUNTER_CHANCE {
        return None;
    }
    let keep = keep_top(w, c);
    if keep <= offer {
        return None;
    }
    let suitor = (offer * SUITOR_STRETCH).min(reach(w, c, e, role).max(offer));
    Some(if suitor > keep { (suitor.min(keep * 1.05), keep) } else { (suitor, keep.min(suitor * 1.05)) })
}

/// The most his school would pay to keep him: his read (or his pay, if
/// more) and a quarter on top, within what it can pay.
pub(crate) fn keep_top(w: &World, c: usize) -> f64 {
    let now = crate::world::folk::hiring::pay_now(w, c);
    let Some(job) = w.coaches[c].job else { return now };
    (now.max(read(w, c).unwrap_or(0.0)) * KEEP_STRETCH).min(cap(w, job.employer, job.role).max(now))
}

/// Sets a man's pay a year; an assistant's deal runs at least through next
/// season.
pub(crate) fn set(w: &mut World, c: usize, pay: f64) {
    let year = w.year;
    if deals::of(w, c).is_none() {
        crate::world::folk::staffing::sign(w, c);
        if let Some(k) = deals::assistant_mut(w, c) {
            k.salary = pay.round();
        }
        return;
    }
    let head = w.coaches[c].job.is_some_and(|j| j.role == Role::HeadCoach);
    if let Some(k) = w.coaches[c].contract.as_mut() {
        k.salary = pay.round();
        if !head {
            k.through = k.through.max(year + 1);
        }
    }
}

/// A kept man's new pay when his deal is redone: his read when the market
/// says more, else a small raise; never a cut, never past what his
/// employer can pay.
pub(crate) fn renewed(w: &World, c: usize, now: f64, raise: f64) -> f64 {
    let Some(job) = w.coaches[c].job else { return now };
    let top = cap(w, job.employer, job.role).max(now);
    (now * raise).max(read(w, c).unwrap_or(0.0)).min(top).max(now)
}

/// The hot names whose read is well over their pay: their schools extend
/// them before someone else comes calling (Smart's 2022 and 2024 deals).
pub(crate) fn underpaid(w: &World, c: usize, now: f64) -> bool {
    read(w, c).is_some_and(|r| r > now * 1.2)
}

/// He stayed for his school's counter: the raise, a year more on his deal,
/// and, for a head coach or a coordinator at the FBS or in the NFL, the news.
pub(crate) fn kept_by_counter(w: &mut World, c: usize, stay: f64, o: super::Opening) {
    let now = crate::world::folk::hiring::pay_now(w, c);
    let Some(job) = w.coaches[c].job else { return };
    if stay <= now * 1.01 {
        return;
    }
    set(w, c, stay);
    let year = w.year;
    if let Some(k) = w.coaches[c].contract.as_mut() {
        k.through = k.through.max(year + if job.role == Role::HeadCoach { 2 } else { 1 });
    }
    let big = match job.employer {
        Employer::College(p) => w.programs[p].division == Division::FBS,
        Employer::Nfl(_) => true,
        _ => false,
    };
    if !w.recording || !big || matches!(job.role, Role::PositionCoach(_)) {
        return;
    }
    let here = super::employer_title(w, job.employer);
    let there = super::employer_title(w, o.employer);
    let text = format!(
        "{here} {} {} {} with a raise and a longer deal after {there} came calling about its {} job.",
        if matches!(job.employer, Employer::Nfl(_)) { "keep" } else { "keeps" },
        job.role.name(),
        w.coaches[c].name,
        o.role.name()
    );
    match job.employer {
        Employer::College(p) => super::college_news(w, p, &[c], crate::world::news::NewsKind::CoachExtended, text),
        Employer::Nfl(t) => {
            let item = super::story(w, crate::world::news::NewsKind::CoachExtended, None, Some(t), &[c], text);
            w.news.push(item);
        }
        _ => {}
    }
}

/// A season this far over the program's bar brings its head coach a new
/// deal (marks, `bar::Marked::over`; lane PB3): the same step the boss's
/// goals call a good year (`folk::bar_goals::GOOD_OVER`).
pub const REWARD_OVER: f64 = crate::world::folk::bar_goals::GOOD_OVER;
/// A season this far over it, about from six wins to nine or ten, is a
/// breakthrough: the program extends him whatever is left on his deal,
/// before someone comes calling (proposed, not confirmed; Indiana gave Curt
/// Cignetti a new eight-year deal in November 2024, in his first season of
/// a six-year one).
pub const BREAKTHROUGH: f64 = 1.0;

/// A kept NFL head coach after the season: a season over the club's bar
/// (`over`, in marks; its win share where the club has no bar yet) with a
/// year or less left, a breakthrough, or a hot name the market prices well
/// over his pay, gets three more years at his read; an expiring deal after
/// a poor year that didn't cost him the job runs two more at the same pay.
pub(crate) fn nfl_kept(w: &mut World, c: usize, last_share: f64, over: Option<f64>) {
    let year = w.year;
    let Some(k) = w.coaches[c].contract else { return };
    let good = over.map_or(last_share >= 0.6, |x| x >= REWARD_OVER) || w.coaches[c].titles > 0;
    let leap = over.is_some_and(|x| x >= BREAKTHROUGH);
    let new = if good && (k.through - year <= 1 || leap || underpaid(w, c, k.salary)) {
        Contract { through: k.through.max(year + 3), salary: renewed(w, c, k.salary, 1.05), ..k }
    } else if k.through < year {
        Contract { through: year + 2, ..k }
    } else {
        return;
    };
    // Yours lies on a table first: you sign it or talk about it.
    use crate::world::front_office::your_deal;
    if your_deal::home::offered(w, c, your_deal::why_kept(k.through <= year), new) {
        return;
    }
    w.coaches[c].contract = Some(new);
    crate::world::folk::boss_moments::deal_moved(w, c, k);
}
