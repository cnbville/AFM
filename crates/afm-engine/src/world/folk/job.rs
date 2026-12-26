//! A job change in the people layer (sanity check Y1, its people side):
//! when a job ends, the old school's things stay with it and what is yours
//! comes with you (Cain, 2026-12-01). `seat::job_changed` hands the people
//! side over at every move (a firing, another job, a promotion at another
//! team), `takeover::begin` at a career's start; a promotion at the same
//! team keeps everything. Before, only a career's start did it, so a new
//! job kept the old one's meetings, goals, asks and cases, and your time
//! at the job counted from the old job's first day.
//!
//! The job's, and they stay with it: its open meetings (closed, kept in the
//! log), your boss's goals and your asks of him, your open rule cases, his
//! yes to more staff or recruiting money, the dead money for the staff you
//! fired there, the takeover file, the public bar you set there, the chart
//! changes its players hadn't seen, the tones its room has heard, your
//! leadership council, the bulletin-board line you handed its rival and
//! the fence you put around its state, the staff meeting's case, your open
//! hiring talks and the promises you made the coaches you hired there, the
//! new staff's calls to its commits, and the contract offers its agents
//! hadn't answered. Your promises to its people were judged or closed the
//! day you left (`talks::job_left`, `job_taken`). What a room weighs from
//! your rulings, the precedent and how even-handed you were, is what that
//! room saw (`this_job`).
//!
//! Yours, and they come with you: your names (the new room starts from what
//! it heard of you along the trail, or from the agents in the NFL), how the
//! world reads you, each person's trust in you and your word, your people
//! log, network, tips and reads of coaches, your rulebook once you have set
//! it (else the new level's standard book), your media stance, how you
//! talk, your job interviews, the calls about other jobs and your family,
//! and the stories that cast you by name. The players' own stay theirs: a
//! suspension or a leave, an injury you rushed, their bonds, moods and
//! ties.

use super::Team;
use super::scene::Kind;
use crate::calendar::{Date, Level};
use crate::world::World;

/// Who took a meeting that closed because you left the job: nobody.
pub const LEFT: &str = "nobody: you left the job";

/// Meetings that are yours wherever you work: your own job interviews, the
/// calls about other jobs and the all-star invitations, your family, and
/// someone you're seeing (a move decides whether she comes:
/// `dating::moved`).
pub fn yours(k: Kind) -> bool {
    matches!(k, Kind::JobInterview | Kind::JobCall | Kind::Family | Kind::Date)
}

/// Whether something dated `d` happened at the job you have now: on or
/// after its first day (always, with no job on file).
pub fn this_job(w: &World, d: Date) -> bool {
    w.folk.mine.since.is_none_or(|s| d >= s)
}

/// A job change: the people side changes hands when the team changed
/// (`Mine.team` is whose it is). Returns whether it did.
pub(crate) fn changed(w: &mut World) -> bool {
    let now = Team::seat(w);
    if w.folk.mine.team == now {
        return false;
    }
    hand_over(w, now, None);
    true
}

/// A career's first job (`takeover::begin`): the people side is the job's
/// from today, whatever the store held before.
pub(crate) fn start(w: &mut World) {
    let now = Team::seat(w);
    hand_over(w, now, None);
}

/// A file saved after a job change from before this hook (`seat`'s
/// `job_after_load`): the people side still held the job you left. What
/// carries a date goes by the day the job you have now began; what doesn't
/// goes by whose team or roster it is.
pub(crate) fn after_load(w: &mut World) {
    let now = Team::seat(w);
    if w.career.is_none() || w.folk.mine.team == now {
        return;
    }
    let since = w.career.as_ref().and_then(|c| if now.is_some() { c.market.job_since } else { c.market.out_since });
    hand_over(w, now, Some(since.unwrap_or(w.today)));
}

/// Hands the people side to `now` (None: out of work). `cut`: None on the
/// day of the move, when all of the old job's goes; an old file's day the
/// job it has now began, when only what came before it goes and what no
/// date or roster tells apart is left as it was.
fn hand_over(w: &mut World, now: Option<Team>, cut: Option<Date>) {
    let today = w.today;
    let live = cut.is_none();
    let before = |d: Date| cut.is_none_or(|c| d < c);
    // The old job's open meetings close, as at a career's start; a story
    // that still casts you stays yours (`storylines::seat_changed` let go
    // of the others first).
    let stories: Vec<u32> = w.storylines.open.iter().filter(|s| s.you.is_some()).map(|s| s.id).collect();
    let mut closed = Vec::new();
    for s in w.folk.scenes.iter_mut().filter(|s| {
        !s.done
            && s.team.is_some()
            && s.team != now
            && !yours(s.kind)
            && !(s.kind == Kind::Story && stories.contains(&(s.a as u32)))
    }) {
        s.done = true;
        s.picks.clear();
        s.handed = Some(LEFT.into());
        closed.push(s.clone());
    }
    // Nobody holds them, so the days ahead don't name them.
    for s in &closed {
        super::scene::off_calendar(w, s);
    }
    super::persona::office::prune(w);
    // Who is on the team you have now: what is about anyone else's men
    // stays with them.
    let roster: Vec<u32> = now.map_or(Vec::new(), |t| t.roster(w).iter().map(|&i| w.people[i].player.id).collect());
    let f = &mut w.folk;
    // Your boss's goals, your asks of him and your open rule cases.
    f.goals.retain(|g| !before(g.set_on));
    f.goal_moves.retain(|m| !before(m.on));
    // The young men a develop goal judged were the old job's.
    f.young.retain(|y| now == Some(y.team));
    f.asks.retain(|a| !before(a.date));
    f.cases.retain(|v| !before(v.date));
    // What your people there noticed about their men.
    f.checks.noticed.retain(|n| !before(n.date));
    if live {
        // His yes to more staff, recruiting or squad money was for that job. The
        // buyouts of the staff you let go there stay on its books.
        f.staff.recruit_bonus = 0.0;
        f.staff.pool_bonus = 0.0;
        f.staff.squad_bonus = 0.0;
        // Its room heard those tones.
        f.mine_tones.clear();
    }
    if f.takeover.as_ref().is_some_and(|t| t.team != now) {
        f.takeover = None;
        f.pushed_rehab = false;
    }
    if f.commit_calls.is_some_and(|(p, ..)| now != Some(Team::College(p))) {
        f.commit_calls = None;
        f.commits_heard.clear();
    }
    if f.bulletin.is_some_and(|(_, d)| before(d)) {
        f.bulletin = None;
    }
    if f.fence.is_some_and(|(_, d)| before(d)) {
        f.fence = None;
    }
    if f.dialogue.case.is_some_and(|c| before(c.date)) {
        f.dialogue.case = None;
    }
    // Your offers to coaches for that staff end, and so do the promises you
    // made the coaches you hired there.
    for t in f.hiring.talks.iter_mut().filter(|t| t.closed.is_none() && before(t.opened)) {
        t.closed = Some(today);
        t.thinking = None;
        t.log.push((today, "You left the job; the offer went with it.".into()));
    }
    f.hiring.promises.retain(|p| p.kept.is_some() || !before(p.made));
    // Its players: the chart changes they hadn't seen, your council, and
    // the deals their agents hadn't answered.
    f.mine.unseen.retain(|x| roster.contains(&x.0));
    f.rules.council.retain(|id| roster.contains(id));
    // Grades holds are the old school's (TD13).
    f.rules.held.retain(|x| roster.contains(&x.0));
    f.rules.flagged.retain(|id| roster.contains(id));
    f.live.persona.ready.retain(|r| roster.contains(&r.player));
    // A book you never set is the new level's standard book.
    if !f.rules.set
        && !f.rules.rules.is_empty()
        && let Some(t) = now
    {
        let std = super::rules::standard(t.level());
        f.rules.rules = std.rules;
        f.rules.rituals = std.rituals;
    }
    let m = &mut f.mine;
    m.team = now;
    m.since = now.map(|_| cut.unwrap_or(today));
    if live {
        // The public bar you set was that job's; the new room starts from
        // what it has heard of you.
        m.expectation = 0.0;
        if let Some(t) = now {
            m.names = m.carried(t.level() == Level::Nfl);
            m.named = true;
            m.straight = m.names.iter().sum::<f32>() / 3.0;
        }
    }
}
