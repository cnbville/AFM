//! Losing your job, told properly (college pass piece 7, item 1). Your
//! boss's reasons are read while the seat is still yours (your record, what
//! he asked of you, how far his trust fell), then every place that says it
//! uses the same ones: the news that stops Continue, Next for you and a
//! holiday (`world::yours`), the letter, and the big moment's card.
//!
//! What counts as a reason is Claude's pick, proposed, not confirmed.

use crate::world::World;
use crate::world::coach::{Job, Role};
use crate::world::folk::farewell::{self, Out};
use crate::world::folk::{Team, boss, coach_key, facts};
use crate::world::staff::deals;
use crate::world::yours::{self, Group, Letter, News, Weight};

/// The first words of the news' key: one a job lost.
pub const KEY: &str = "job:out:";

/// Whether you ended the job yourself: news, never a stop.
pub(crate) fn own_choice(why: &str) -> bool {
    use crate::world::staff::roads;
    matches!(why, roads::RESIGNED | roads::RETIRED | roads::DECLINED | crate::world::folk::you::STEPPED_AWAY)
}

/// What he can point to, read before the seat empties.
pub(super) struct Parting {
    team: Option<Team>,
    title: String,
    record: (u32, u32),
    /// Sentences in his words to you.
    reasons: Vec<String>,
    role: Role,
    /// The head coach you worked for (None: you answered to the boss).
    by: Option<usize>,
    /// His trust in you that day.
    trust: f32,
}

/// The most missed goals he names.
const NAMED: usize = 3;

pub(super) fn read(w: &World, job: Option<Job>) -> Parting {
    let team = Team::seat(w);
    let role = job.map(|j| j.role);
    let title = role.map_or("coach", |r| r.name()).to_string();
    // The man you answered to: your job is gone from the books already, so
    // the seat can't say it (`boss::trust`).
    let by = job.and_then(|j| farewell::over(w, j));
    let role = role.unwrap_or(Role::HeadCoach);
    let Some(t) = team else {
        return Parting { team, title, record: (0, 0), reasons: Vec::new(), role, by, trust: 0.5 };
    };
    let key = by.map_or_else(|| boss::boss(w, t).key(), coach_key);
    let trust = w.folk.mine.trust_of(key).unwrap_or(0.5);
    let record = facts::record_now(w, t);
    let mut reasons = Vec::new();
    if record.0 + record.1 > 0 {
        reasons.push(format!("The record this season is {}-{}.", record.0, record.1));
    }
    // What your boss asked of you: a head coach's goals (an assistant
    // answers to his head coach, who sets none).
    if role == Role::HeadCoach {
        let level = t.level();
        let season = w.folk.goals.iter().filter(|g| g.season <= w.year && g.tier == 0).map(|g| g.season).max();
        let missed: Vec<String> = w
            .folk
            .goals
            .iter()
            .filter(|g| Some(g.season) == season && g.tier == 0)
            .filter(|g| !g.met.unwrap_or_else(|| boss::goal_met(w, t, g.kind, g.season)))
            .take(NAMED)
            .map(|g| g.kind.words(level))
            .collect();
        if !missed.is_empty() {
            reasons.push(format!("I asked you to {}, and that hasn't happened.", crate::text::list(&missed)));
        }
    }
    // The coordinator your owner wanted gone and you kept.
    if by.is_none() {
        reasons.extend(crate::world::folk::owner_press::parting(w));
    }
    if w.folk.mine.fell(key) && trust < boss::LOW {
        reasons.push("I no longer believe it is about to turn.".into());
    }
    Parting { team, title, record, reasons, role, by, trust }
}

/// The job as the man who let you go sees it, for his talk with you.
pub(super) fn out(w: &World, why: &str, p: &Parting) -> Option<Out> {
    Some(Out {
        team: p.team?,
        role: p.role,
        day: w.today,
        why: why.to_string(),
        reasons: p.reasons.clone(),
        by: p.by,
        trust: p.trust,
        word: 0.0,
    })
}

/// The key of today's news that you lost a job.
pub(super) fn key(w: &World) -> String {
    format!("{KEY}{}", w.today.0)
}

/// What he owes you on the deal, in his words.
fn owed(w: &World, me: usize) -> String {
    let today = w.today;
    match w.finance.severance.iter().rev().find(|s| s.coach == Some(me as u32) && s.from == today) {
        Some(s) => format!(
            "You are owed {} for the rest of your deal, paid by the month until {}{}.",
            crate::numbers::money_said(deals::left(w, s)),
            crate::calendar::date_text(s.until),
            if s.offset { ", less what your next job pays you" } else { "" }
        ),
        None => "Nothing more is owed on your deal.".into(),
    }
}

/// Tells you that you lost the job at `name` for `why`. Returns the
/// reveal's reason lines.
pub(super) fn tell(w: &mut World, me: usize, name: &str, why: &str, p: Parting) -> Vec<String> {
    let said = crate::world::pronoun::to_you(why);
    let owed = owed(w, me);
    let (won, lost) = p.record;
    let record = if won + lost > 0 { format!(" You went {won}-{lost}.") } else { String::new() };
    let mut body = vec![format!("You are out as {} at {name}, effective today: {said}.", p.title)];
    if !p.reasons.is_empty() {
        body.push(p.reasons.join(" "));
    }
    body.push(owed.clone());
    body.push("I'm in my office today if you want to hear it from me.".into());
    body.push("Your job market page lists what's open and what else you can do until the next job.".into());
    let mut n = News::new(w, key(w), Group::Job, format!("You're out at {name}: {said}"))
        .note(format!("{}{owed}", if record.is_empty() { String::new() } else { format!("{} ", record.trim()) }))
        .weight(Weight::Stop)
        .letter(Letter { from: yours::From::Boss, subject: format!("Your job at {name}"), body });
    n.team = p.team;
    yours::tell(w, n);
    let mut card = vec![format!("{}.", crate::text::upper_first(&said))];
    card.extend(p.reasons);
    card.push(owed);
    card
}
