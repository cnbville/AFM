//! What goes with your deal once it is signed: the bonuses a season earns,
//! paid the day it reaches them; the year a good season adds; the staff's
//! money and the last word on the roster, from the first day; and the
//! project he promised, which he starts within a year or lets you go for.
//!
//! Every coach's pay, years and exit money live on the coach
//! (`staff::deals`); this holds only what an AI coach's deal doesn't have,
//! so only your seat has one.
//!
//! Sizes are proposed, not confirmed.

use super::price;
use super::{Bonus, Mine, Package, longest, words, your_job};
use crate::calendar::{Date, Weekday};
use crate::numbers::money_deal;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::folk::boss::{self, AskKind, GoalKind};
use crate::world::folk::{Team, bar_goals, standing};
use crate::world::front_office::market;
use crate::world::staff::{deals, interim};
use crate::world::yours::{self, From, Group, Letter, News, Weight};

/// How long he has to start a project he promised in your deal.
const PROJECT_DAYS: i32 = 365;
/// The deals behind you the contract page still lists.
const DEALS_KEPT: usize = 12;
/// The days after his review in which the team's grades are read.
const GRADES_DAYS: i32 = 7;
/// Where a job's usual deal runs this many seasons, the last one of yours
/// makes people ask whether you're staying.
const LONG_DEAL: i32 = 3;

/// A bonus paid.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Paid {
    pub season: i32,
    pub mark: GoalKind,
    /// What it brought: past the steps below it already paid.
    pub amount: f64,
    pub on: Date,
}

/// Where the promised project stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Project {
    #[default]
    None,
    /// Promised, to be started by this day.
    Promised(Date),
    Started(Date),
    /// It never came: what you'd owe for leaving is off the deal.
    Fell(Date),
}

/// The deal you work under, beside the contract on your coach.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Live {
    pub employer: Employer,
    pub role: Role,
    pub signed: Date,
    pub package: Package,
    /// The first season its bonuses count for. A season before it still
    /// pays what the deal before it said (`before`).
    pub from: i32,
    #[serde(default)]
    pub before: Vec<Bonus>,
    #[serde(default)]
    pub paid: Vec<Paid>,
    /// The seasons that added a year.
    #[serde(default)]
    pub rolled: Vec<i32>,
    #[serde(default)]
    pub project: Project,
    /// Signed at the job's usual terms, with no talk about them.
    #[serde(default)]
    pub usual: bool,
    /// What the job was called when you signed: an interim's deal stays one
    /// after the tag is off.
    #[serde(default)]
    pub title: String,
}

/// A deal that is behind you.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Past {
    pub team: String,
    pub title: String,
    pub signed: Date,
    pub ended: Date,
    /// Its terms in a line.
    pub line: String,
    /// The bonuses it paid you.
    pub paid: f64,
}

impl Live {
    /// What a season pays at each mark.
    pub fn bonuses(&self, season: i32) -> &[Bonus] {
        if season < self.from { &self.before } else { &self.package.bonuses }
    }

    /// What a season has paid you so far.
    pub fn paid_in(&self, season: i32) -> f64 {
        self.paid.iter().filter(|p| p.season == season).map(|p| p.amount).sum()
    }
}

/// A deal starts: what it carries beside the pay is done today or put on
/// the calendar.
pub(crate) fn start(w: &mut World, e: Employer, role: Role, package: Package, first: i32) {
    let today = w.today;
    let team = Team::from_employer(e);
    let old = w.career.as_mut().and_then(|c| c.deal.live.take());
    let same = old.as_ref().is_some_and(|l| l.employer == e && l.role == role);
    let mut live = Live {
        employer: e,
        role,
        signed: today,
        from: first,
        before: Vec::new(),
        paid: Vec::new(),
        rolled: Vec::new(),
        project: Project::None,
        usual: false,
        title: market::your_title(w).unwrap_or_default(),
        package,
    };
    if let Some(l) = &old
        && same
    {
        // A new deal at the same job: the season being played still pays
        // what the old one said, and what he gave you before stays given.
        live.before = l.bonuses(first - 1).to_vec();
        live.paid = l.paid.clone();
        live.rolled = l.rolled.clone();
        live.project = l.project;
        live.package.say |= l.package.say;
    }
    if let Some(l) = old {
        end(w, l);
    }
    let staff = live.package.staff;
    if staff > 0.0 {
        boss::more_staff_money(w, team, staff as f32);
    }
    if let (true, Employer::Nfl(t)) = (live.package.say, e)
        && let Some(c) = w.clubs.get_mut(t)
    {
        c.office.power = crate::world::pro::office::Power::Coach;
    }
    if live.package.facility {
        live.project = Project::Promised(today.add(PROJECT_DAYS));
    }
    let promised = live.package.facility;
    if let Some(c) = w.career.as_mut() {
        c.deal.live = Some(live);
    }
    if promised {
        project_day(w, today);
    }
}

/// A deal goes behind you.
fn end(w: &mut World, l: Live) {
    let team = Team::from_employer(l.employer).name(w);
    let past = Past {
        team,
        title: if l.title.is_empty() { market::role_title(l.role) } else { l.title.clone() },
        signed: l.signed,
        ended: w.today,
        line: words::line(&l.package, l.employer),
        paid: l.paid.iter().filter(|p| p.on >= l.signed).map(|p| p.amount).sum(),
    };
    if let Some(c) = w.career.as_mut()
        && past.signed < past.ended
    {
        c.deal.past.push(past);
        if c.deal.past.len() > DEALS_KEPT {
            c.deal.past.remove(0);
        }
    }
}

/// The deal you work under: the one you signed, or the job's usual one
/// while there is none beside the contract yet (a career's first day, or one
/// from before you could talk terms).
pub fn of(w: &World) -> Option<Live> {
    let (me, e, role) = your_job(w)?;
    let live = w.career.as_ref()?.deal.live.as_ref().filter(|l| l.employer == e && l.role == role);
    Some(live.cloned().unwrap_or_else(|| usual_live(w, me, e, role)))
}

/// Whether you have yet to coach a game in the seasons your deal covers: no
/// boss redoes one that new. (Curt Cignetti's second deal at Indiana came
/// ten wins into his first season.)
pub(crate) fn unplayed(w: &World) -> bool {
    let (Some((me, ..)), Some(l)) = (your_job(w), of(w)) else { return false };
    let team = Team::from_employer(l.employer);
    // One at the job's usual terms is as old as the job.
    let first = w.coaches[me].job.filter(|_| l.usual).map_or(l.from, |j| j.first_season().min(l.from));
    (first..=w.year).all(|y| standing::record(w, team, y) == (0, 0))
}

/// The deal you work under as a package: its years are what is left of it
/// after the season `base`.
pub fn current(w: &World, base: i32) -> Option<Package> {
    let k = w.coaches[your_job(w)?.0].contract?;
    let live = of(w)?.package;
    Some(Package {
        salary: k.salary,
        years: (k.through - base).clamp(0, 20) as u8,
        buyout: k.buyout_share,
        exit: k.exit_share,
        offset: k.offset,
        ..live
    })
}

/// A job you hold with no deal of yours beside the contract (a career from
/// before talks, or its first day): the usual one for the job. Its bonuses
/// count from the season being played.
fn usual_live(w: &World, me: usize, e: Employer, role: Role) -> Live {
    let mut p = price::usual(w, e, role);
    let mut from = boss::goal_season(w, Team::from_employer(e));
    if let Some(k) = w.coaches[me].contract {
        p.salary = k.salary;
        p.buyout = k.buyout_share;
        p.exit = k.exit_share;
        p.offset = k.offset;
        p.years = (k.through - from + 1).clamp(1, i32::from(longest(w, e, role)).max(1)) as u8;
    }
    // The season being played counts too.
    if from > w.year && w.coaches[me].job.is_some_and(|j| j.first_season() < from) {
        from -= 1;
    }
    let signed = w.career.as_ref().and_then(|c| c.market.job_since).unwrap_or(w.today);
    Live {
        employer: e,
        role,
        signed,
        package: p,
        from,
        before: Vec::new(),
        paid: Vec::new(),
        rolled: Vec::new(),
        project: Project::None,
        usual: true,
        title: market::title_of(w, me).unwrap_or_default(),
    }
}

/// The deal's morning: the bonuses the season reached, a year earned, the
/// project he owes you.
pub(crate) fn day(w: &mut World, d: Date) {
    let job = your_job(w);
    let fits = |m: &Mine| m.live.as_ref().is_some_and(|l| job.is_some_and(|j| l.employer == j.1 && l.role == j.2));
    let Some(c) = w.career.as_ref() else { return };
    if !fits(&c.deal) {
        if let Some(l) = w.career.as_mut().and_then(|c| c.deal.live.take()) {
            end(w, l);
        }
        let Some((me, e, role)) = job else { return };
        let live = usual_live(w, me, e, role);
        if let Some(c) = w.career.as_mut() {
            c.deal.live = Some(live);
        }
    }
    // The last weeks of a season settle something most days, the rest of it
    // a week at a time.
    let (m, dom) = (d.month(), d.day());
    let busy = m == 12 || m == 1 || (m == 11 && dom >= 15) || m == 2;
    if busy || d.weekday() == Weekday::Mon {
        settle(w, w.year - 1);
        settle(w, w.year);
    }
    if d.weekday() == Weekday::Mon && dom <= 7 {
        project_day(w, d);
    }
}

/// Whether a season has reached a mark for good.
pub(crate) fn reached(w: &World, team: Team, mark: GoalKind, season: i32) -> bool {
    if let Some(r) = bar_goals::rung(team, bar_goals::at_level(w, team, mark)) {
        return standing::reached(w, team, season).0.contains(&r);
    }
    match mark {
        GoalKind::Wins(n) => standing::record(w, team, season).0 >= u32::from(n),
        m => {
            // Read at his review, on the roster the season was played with.
            let judged =
                standing::review_day(w, team, season).is_some_and(|r| (0..=GRADES_DAYS).contains(&r.days_to(w.today)));
            judged && standing::of(w, team, m, season).pass
        }
    }
}

/// What `season` owes you today: each ladder at its deepest step, less what
/// its lower steps already paid.
fn due(w: &World, live: &Live, team: Team, season: i32) -> Vec<(GoalKind, f64)> {
    let mut out: Vec<(GoalKind, f64)> = Vec::new();
    let mut best: Vec<(u8, u8, GoalKind, f64)> = Vec::new();
    let paid = |f: &dyn Fn(&GoalKind) -> bool| -> f64 {
        live.paid.iter().filter(|p| p.season == season && f(&p.mark)).map(|p| p.amount).sum()
    };
    for b in live.bonuses(season).iter().filter(|b| b.pays > 0.0) {
        let at = price::ladder(team, b.mark);
        // A mark paid already isn't read again.
        if at.is_none() && live.paid.iter().any(|p| p.season == season && p.mark == b.mark) {
            continue;
        }
        if !reached(w, team, b.mark, season) {
            continue;
        }
        match at {
            None => out.push((b.mark, b.pays)),
            Some((l, k)) => match best.iter_mut().find(|x| x.0 == l) {
                Some(x) if x.3 < b.pays => *x = (l, k, b.mark, b.pays),
                Some(_) => {}
                None => best.push((l, k, b.mark, b.pays)),
            },
        }
    }
    for (l, _, mark, pays) in best {
        let had = paid(&|m| price::ladder(team, *m).is_some_and(|x| x.0 == l));
        if pays > had + 1.0 {
            out.push((mark, pays - had));
        }
    }
    out
}

/// Pays what a season has earned, and adds the year it earned.
fn settle(w: &mut World, season: i32) {
    let Some((me, e, role)) = your_job(w) else { return };
    let Some(live) = w.career.as_ref().and_then(|c| c.deal.live.clone()) else { return };
    // Only a season you coached here counts.
    if w.coaches[me].job.is_none_or(|j| season < j.first_season()) {
        return;
    }
    let team = Team::from_employer(e);
    let today = w.today;
    let list = due(w, &live, team, season);
    if !list.is_empty() {
        let mut sum = 0.0;
        let mut names: Vec<String> = Vec::new();
        for &(mark, amount) in &list {
            sum += amount;
            names.push(crate::text::lower_first(&words::mark_name(team, mark)));
            if let Some(l) = w.career.as_mut().and_then(|c| c.deal.live.as_mut()) {
                l.paid.push(Paid { season, mark, amount, on: today });
            }
        }
        deals::bonus_paid(w, e, sum);
        let what = crate::text::list(&names);
        market::note(w, format!("Bonus: {} for {what}.", money_deal(sum)));
        let year = live.paid_in(season) + sum;
        let n = News::new(
            w,
            format!("job:bonus:{season}:{}", today.0),
            Group::Job,
            format!("Your deal pays you {} for {what}", money_deal(sum)),
        )
        .note(if year > sum + 1.0 {
            format!("The {season} season has paid you {} in bonuses.", money_deal(year))
        } else {
            "It goes out with this month's pay.".to_string()
        });
        yours::tell(w, n);
    }
    roll(w, me, e, role, &live, season);
}

/// A season at the wins your deal names adds a year to it.
fn roll(w: &mut World, me: usize, e: Employer, role: Role, live: &Live, season: i32) {
    let Some(n) = live.package.roll else { return };
    if season < live.from || live.rolled.contains(&season) {
        return;
    }
    let team = Team::from_employer(e);
    if standing::record(w, team, season).0 < u32::from(n) {
        return;
    }
    if let Some(l) = w.career.as_mut().and_then(|c| c.deal.live.as_mut()) {
        l.rolled.push(season);
    }
    let Some(mut k) = w.coaches[me].contract else { return };
    // Never past the longest deal the job signs.
    if k.through + 1 - season > i32::from(longest(w, e, role)) {
        return;
    }
    let was = k.through;
    k.through += 1;
    deals::write(w, me, k);
    let team_name = team.name(w);
    market::note(w, format!("{n} wins added a year to your deal: it runs through {}.", k.through));
    let news = News::new(
        w,
        format!("job:deal:{}", k.through),
        Group::Job,
        format!("Your deal runs a year longer, through {}", k.through),
    )
    .note(format!("{n} wins in {season} add a year, as it says in your deal."))
    .weight(Weight::Letter)
    .letter(Letter {
        from: From::Boss,
        subject: "The year you earned".into(),
        body: vec![
            format!("Coach, that was win number {n}. Your deal ran through {was}; it now runs through {}.", k.through),
            format!("It's in the contract, but I wanted to say it myself: {team_name} is glad to have you for it."),
        ],
    });
    yours::tell(w, news);
}

/// The project in your deal: he starts it as soon as the books and the
/// donors let him, and answers for it when a year has passed.
fn project_day(w: &mut World, d: Date) {
    let Some(live) = w.career.as_ref().and_then(|c| c.deal.live.clone()) else { return };
    let Project::Promised(until) = live.project else { return };
    let team = Team::from_employer(live.employer);
    let set = |w: &mut World, p: Project| {
        if let Some(l) = w.career.as_mut().and_then(|c| c.deal.live.as_mut()) {
            l.project = p;
        }
    };
    if let Ok(words) = boss::try_grant(w, team, AskKind::Facility) {
        set(w, Project::Started(d));
        let words = words.strip_prefix("Yes. ").unwrap_or(words);
        market::note(w, format!("The project in your deal starts. {words}"));
        let n = News::new(w, format!("job:project:{}", live.signed.0), Group::Job, "The project in your deal starts")
            .note(words.to_string());
        yours::tell(w, n);
        return;
    }
    if d <= until {
        return;
    }
    set(w, Project::Fell(d));
    let Some((me, _, _)) = your_job(w) else { return };
    let owed = w.coaches[me].contract.is_some_and(|k| k.exit_share > 0.0);
    if let Some(mut k) = w.coaches[me].contract.filter(|_| owed) {
        k.exit_share = 0.0;
        deals::write(w, me, k);
    }
    let who = super::across(w, live.employer, live.role).pro().he_cap();
    let note = if owed {
        format!("{who} had a year to start it. By your deal you owe nothing now if you leave.")
    } else {
        format!("{who} had a year to start it, and it never came.")
    };
    market::note(w, "The project in your deal never started.".into());
    let n = News::new(w, format!("job:project:{}", live.signed.0), Group::Job, "The project in your deal never came")
        .note(note)
        .weight(Weight::Letter)
        .letter(Letter {
            from: From::Boss,
            subject: "The building I promised".into(),
            body: vec![
                "Coach, I told you we'd break ground within the year, and we haven't. The money isn't there, and I'm not going to pretend it is.".into(),
                if owed {
                    "Your deal says what that costs me: if you leave, you owe us nothing. I hope you don't.".into()
                } else {
                    "I know what I signed. I'd rather you heard it from me than read it.".into()
                },
            ],
        });
    yours::tell(w, n);
}

/// How each mark of your deal stands this season, for the contract page.
pub struct Status {
    pub mark: GoalKind,
    pub pays: f64,
    pub name: String,
    /// "paid", "due" (there, and paid when the deal is next read), "reached"
    /// (there, and a bigger step of its ladder pays instead), "open" or
    /// "gone".
    pub state: &'static str,
    /// What it brought, and when.
    pub paid: Option<(f64, Date)>,
}

/// The season your deal's bonuses are on: the one under way or just over,
/// else the next one you coach.
pub fn bonus_season(w: &World, live: &Live) -> i32 {
    let team = Team::from_employer(live.employer);
    let next = boss::goal_season(w, team);
    let last = next - 1;
    let since = your_job(w).and_then(|(me, _, _)| w.coaches[me].job).map_or(next, |j| j.first_season());
    let over =
        standing::reached(w, team, last).1 && standing::review_day(w, team, last).is_none_or(|r| w.today > r.add(30));
    if last >= since && !over { last } else { next }
}

pub fn status(w: &World, live: &Live, season: i32) -> Vec<Status> {
    let team = Team::from_employer(live.employer);
    let over = season < w.year || standing::reached(w, team, season).1;
    let started = {
        let (a, b) = standing::record(w, team, season);
        a + b > 0
    };
    let coming = due(w, live, team, season);
    live.bonuses(season)
        .iter()
        .filter(|b| b.pays > 0.0)
        .map(|b| {
            let paid = live.paid.iter().find(|p| p.season == season && p.mark == b.mark);
            let hit = started && reached(w, team, b.mark, season);
            // The team's grades are read at his review, after the games.
            let graded = matches!(b.mark, GoalKind::Grades)
                && standing::review_day(w, team, season).is_none_or(|r| r.days_to(w.today) <= GRADES_DAYS);
            Status {
                mark: b.mark,
                pays: b.pays,
                name: words::mark_name(team, b.mark),
                state: if paid.is_some() {
                    "paid"
                } else if hit && coming.iter().any(|x| x.0 == b.mark) {
                    "due"
                } else if hit {
                    "reached"
                } else if over && !graded {
                    "gone"
                } else {
                    "open"
                },
                paid: paid.map(|p| (p.amount, p.on)),
            }
        })
        .collect()
}

/// Whether coach `c` is you, a head coach in the last season of his deal
/// with nothing signed after it, at a job whose deals run for years: the
/// lame duck recruits, players and families read your years left as (people
/// topic 14: "an extension is also a message"). An AI head coach's boss
/// signs or lets go of his man before it comes to that
/// (`staff::college_review`, `pay::nfl_kept`).
pub fn last_season(w: &World, c: usize) -> bool {
    let Some((me, e, Role::HeadCoach)) = your_job(w).filter(|j| j.0 == c) else { return false };
    deals::length(w, me, e, Role::HeadCoach) >= LONG_DEAL
        && !interim::is_interim(w, me)
        && w.coaches[me].contract.is_some_and(|k| k.through <= w.year)
}
