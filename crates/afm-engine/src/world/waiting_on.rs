//! What you are waiting on: everything you have asked for or offered that
//! somebody else has yet to answer, in one list.
//!
//! `decisions` is what waits on you; this is the other side of the desk.
//! Before it each wait had only its own page (the NIL number on the
//! player's row, a coach's "let me sleep on it" in his talks, the trade
//! finder's clubs in the finder), and Next for you kept a list of its own
//! for two of them. Every reader now reads this one: Next for you
//! (`for_you::Start`), your people page and Home.
//!
//! It is read, never stored: each entry comes from the store that owns it,
//! so an entry closes the moment its store does.

use super::World;
use super::coach::{Employer, Role};
use super::folk::persona::Them;
use super::folk::persona::draft::scouts::Question;
use super::folk::persona::talk::channels;
use super::folk::{self, staffing};
use super::front_office::college::MoneyKind;
use super::front_office::finder::State;
use super::front_office::nfl::{TalkKind, TalkState};
use super::front_office::{errands, market};
use super::scouting::Kind;
use crate::calendar::{Date, Moment};

/// What an answer is owed on, so a reader can tell when it's in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    /// Your NIL or revenue-share number to a player or a recruit.
    Money(u32, MoneyKind),
    /// A question you sent one of your staff about a prospect.
    Question(Question),
    /// A look you asked your scouts for.
    Look(u32, Kind),
    /// Clubs you called on the trade finder about a player of yours.
    Clubs(u32),
    /// A trade you agreed to, on its way to the league office.
    Closing(u32),
    /// Your offer to a free agent.
    FreeAgent(u32),
    /// Your offer to a coach.
    Coach(usize),
    /// Your offer in a talk, which he took home.
    Owed(Them),
    /// A man who told you he'd decide once he has seen something.
    Decides(Them),
    /// A donor's gift that waits on a recruit signing.
    Gift(u32),
    /// A job you applied for.
    Job(Employer, Role),
    /// A kid you brought your head coach.
    Push(u32),
    /// A coach you sent to talk for you (`front_office::errands`, its id).
    Errand(u32),
}

/// One answer you're waiting on.
#[derive(Clone, Debug)]
pub struct Wait {
    pub source: Source,
    /// Who owes it, with a link to his page where he has one.
    pub who: String,
    /// What you asked, in plain words after his name.
    pub what: String,
    /// The day you asked, when it's on file.
    pub since: Option<Date>,
    /// When the answer is due. None: he answers when he's ready.
    pub by: Option<Moment>,
}

fn man(w: &World, id: u32) -> String {
    folk::person(w, id).map_or_else(
        || super::marks::name_of(w, id).unwrap_or_else(|| "a player".to_string()),
        |i| folk::player_link(w, i),
    )
}

fn them(w: &World, who: Them) -> String {
    match who {
        Them::Player(id) => man(w, id),
        Them::Coach(c) if c < w.coaches.len() => folk::coach_link(w, c),
        _ => channels::name(w, who),
    }
}

/// The money you put to him, as the desk names it.
fn money_words(kind: MoneyKind) -> &'static str {
    match kind {
        MoneyKind::Promise => "your NIL number",
        MoneyKind::Portal => "your money for a transfer",
        MoneyKind::Deal => "your number for his next deal",
    }
}

/// Everything you're waiting on today, the soonest answer first and the
/// ones with no day last.
pub fn open(w: &World) -> Vec<Wait> {
    let mut out: Vec<Wait> = Vec::new();
    if w.career.is_none() {
        return out;
    }
    let today = w.today;
    let day = |d: Date| Some(Moment { date: d, minute: Moment::ALL_DAY });
    let mut add = |source, who: String, what: String, since, by| out.push(Wait { source, who, what, since, by });

    for r in w.front_office.college.reactions.iter().filter(|r| r.due.is_some_and(|m| !w.has_come(m))) {
        add(Source::Money(r.id, r.kind), man(w, r.id), money_words(r.kind).into(), Some(r.date), r.due);
    }
    for q in w.folk.live.persona.draft.questions.iter().filter(|q| !q.done) {
        let what = format!("your question on {}", man(w, q.id));
        add(Source::Question(*q), them(w, q.by), what, Some(q.asked), day(q.due));
    }
    for &(id, kind, asked) in &w.scouting.dept.asks {
        let what = format!("{} on {}", crate::text::lower_first(kind.name()), man(w, id));
        add(Source::Look(id, kind), "Your scouts".into(), what, Some(asked), None);
    }
    for e in w.front_office.errands.list.iter().filter(|e| e.state == errands::State::Out) {
        let by = Some(crate::calendar::zone::moment(e.back.0, e.back.1));
        let what = format!("his talk with {}", man(w, e.player));
        add(Source::Errand(e.id), errands::coach_name(w, e.order.coach), what, Some(e.sent), by);
    }
    if let Some(s) = &w.front_office.trades.shop {
        let waits: Vec<_> = s.bids.iter().filter(|b| b.state == State::Waiting).collect();
        if !s.closed && !waits.is_empty() {
            let who = match waits[..] {
                [b] => format!("The {}", w.nfl[b.club].name),
                _ => format!("{} clubs", waits.len()),
            };
            // An open request is answered all at once, a private call on
            // each club's own day.
            let by = match s.replies_at {
                Some((d, m)) => Some(crate::calendar::zone::moment(d, m)),
                None => waits.iter().map(|b| b.due).max().and_then(day),
            };
            let what = format!("offers for {}", man(w, s.player));
            add(Source::Clubs(s.player), who, what, Some(s.opened), by);
        }
        if let Some(c) = s.closing.as_ref().filter(|c| !s.closed && c.result.is_none()) {
            let steps = c.owners.iter().map(|o| &o.1).chain(&c.deal).chain(std::iter::once(&c.physical));
            let left: Vec<_> = steps.filter(|x| x.done.is_none()).collect();
            if let Some(last) = left.iter().max_by_key(|x| x.due) {
                let what = format!("the trade of {}: {}", man(w, s.player), crate::text::lower_first(&last.what));
                add(Source::Closing(s.player), format!("The {}", w.nfl[c.club].name), what, None, day(last.due));
            }
        }
    }
    let club = super::front_office::club(w);
    for t in w.front_office.nfl.talks.iter().filter(|t| t.kind == TalkKind::FreeAgent) {
        let Some(i) = folk::person(w, t.player) else { continue };
        let pending = w.market.pending.iter().find(|p| p.person == i && Some(p.offer.team) == club);
        let (what, by) = match (t.state, pending) {
            (TalkState::Agreed, Some(p)) if p.verbal => {
                ("agreed to your terms: he signs when the league year opens", day(w.dates.league_year.date))
            }
            (TalkState::Agreed, p) => {
                ("agreed to your offer: he signs unless a better one sways him", p.and_then(|p| day(p.until)))
            }
            (TalkState::Standing, _) => ("your contract offer", None),
            _ => continue,
        };
        add(Source::FreeAgent(t.player), folk::player_link(w, i), what.into(), Some(t.opened), by);
    }
    for t in w.folk.hiring.talks.iter().filter(|t| t.closed.is_none() && t.coach < w.coaches.len()) {
        if let Some((d, _)) = &t.thinking {
            let what = format!("your offer as {}", crate::text::lower(staffing::role_from(t.role).name()));
            let since = t.log.last().map_or(t.opened, |x| x.0);
            add(Source::Coach(t.coach), folk::coach_link(w, t.coach), what, Some(since), day(*d));
        }
    }
    let live = &w.folk.live.persona;
    for o in live.owed.iter().filter(|o| o.by >= today) {
        add(Source::Owed(o.with), them(w, o.with), "the offer you left with him".into(), Some(o.made), day(o.by));
    }
    // A man's newest decision, when it is to wait for something he named.
    for (k, d) in live.minds.decisions.iter().enumerate() {
        let newer = live.minds.decisions[k + 1..].iter().any(|x| x.with == d.with);
        if let Some(x) = d.wait.as_ref().filter(|x| !newer && !x.woke && x.last >= today) {
            let what = format!("his decision: he wants to see {} first", x.to_see.trim().trim_end_matches('.'));
            add(Source::Decides(d.with), them(w, d.with), what, Some(d.day), day(x.wake));
        }
    }
    if let folk::Team::College(p) = folk::Team::seat(w).unwrap_or(folk::Team::Other(0)) {
        use super::capital::book;
        let held = |g: &&book::Gift| g.state == book::State::Held && g.program == p as u32;
        for g in w.capital.book.iter().filter(held) {
            let (Some(x), Some(d)) = (g.part.waits, w.capital.donor(g.donor)) else { continue };
            let what = format!("his gift, once {} signs with you", man(w, x.recruit));
            let what = if d.she { super::pronoun::Pro::SHE.say(&what) } else { what };
            add(Source::Gift(g.id), d.name.clone(), what, Some(g.made), day(x.by));
        }
    }
    if let Some(c) = &w.career {
        let searches = if c.market.applied.is_empty() { Vec::new() } else { super::staff::searches(w) };
        for &(e, r, d) in c.market.applied.iter().filter(|x| super::staff::holder(w, x.0, x.1).is_none()) {
            let by = searches.iter().find(|s| s.0 == e && s.1 == r).map(|s| s.2);
            let what = format!("your name for its {} job", crate::text::lower(r.name()));
            add(Source::Job(e, r), market::employer_name(w, e), what, Some(d), by.and_then(day));
        }
    }
    for p in w.ground.staff.desk.pushes.iter().filter(|p| p.verdict == 0) {
        let what = format!("his word on {}, the kid you brought him", man(w, p.id));
        add(Source::Push(p.id), "Your head coach".into(), what, Some(p.date), day(p.ready));
    }
    out.sort_by_key(|x| (x.by.is_none(), x.by, x.since));
    out
}
