//! The clock on the choice (developer's loop lane DL5; national recruiting's
//! "The race, the clock and credit away from home"): on any kid you are
//! ahead on, the world's own dates say how long you have before every staff
//! can see what you see.
//!
//! Nothing here is a fixed sentence or a flat timer. It reads:
//!
//! - his next public dates: a regional showcase he goes to, the national
//!   finals he's invited to, a college's June camp, his season's first game
//!   (or Friday's game in season), each from the rule that plays that day
//!   (`times::regional_goes`, `national_invited`, `camp_host`;
//!   `hs_year::state_season_dates`), so the date the card names is the date
//!   the world will play, unless his calendar changes first (an offer moves
//!   his camps, a star brings an invitation);
//! - how long each kind of news takes to go public (`news::public_lag`),
//!   and a camp's host, who has the time the day he runs it;
//! - the services' next update after that (`services::next_update`);
//! - who has heard (`leads::who_else`) and who stands Known or better with
//!   his coach, and so hears his news before the public (`news::order`:
//!   Home the day it happens, Trusted a day later, Known on day 3).
//!
//! Your seat only, read on a page or once a day for the memo; the world
//! plays the same with it or without it. Sizes are the build's picks,
//! proposed, not confirmed: the memo at 10 days, the events looked for over
//! the next year, three staffs named.

use crate::calendar::{Date, Weekday, short_text};
use crate::world::ground::news::{self, What};
use crate::world::ground::people::{self, Who};
use crate::world::ground::standing::{self, Level};
use crate::world::scouting::services;
use crate::world::{Stage, World, hs_year, times};

/// The memo comes when a lead you value has this many days or fewer on its
/// clock (DL5's spec).
pub const MEMO_DAYS: i32 = 10;
/// How far ahead his calendar is read (build's pick).
pub const AHEAD_DAYS: i32 = 365;
/// The staffs named as close to his coach, at most (build's pick).
pub const CLOSE_SHOWN: usize = 3;

/// A public date on his calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A recruiting site's regional showcase, by its host state's index.
    Regional(usize),
    /// The sites' national finals.
    National,
    /// A college's one-day June camp, by program.
    Camp(usize),
    /// Your own June camp, to which you invited him: his time is the
    /// world's two days on, as at any college's camp.
    YourCamp,
    /// His season's first game.
    Opener,
    /// A Friday night in his season.
    Friday,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Regional(_) => "showcase",
            Kind::National => "finals",
            Kind::Camp(_) => "camp",
            Kind::YourCamp => "your_camp",
            Kind::Opener => "opener",
            Kind::Friday => "friday",
        }
    }

    /// A laser forty, timed where everyone sees it (not his season's film).
    pub fn timed(self) -> bool {
        matches!(self, Kind::Regional(_) | Kind::National | Kind::Camp(_) | Kind::YourCamp)
    }

    /// The news a date makes, for its lag to the public.
    fn what(self) -> What {
        match self {
            Kind::Camp(j) => What::Laser(0, Some(j as u32)),
            Kind::YourCamp => What::Laser(0, Some(0)),
            Kind::Regional(_) | Kind::National => What::Laser(0, None),
            Kind::Opener | Kind::Friday => What::BigGame,
        }
    }
}

/// One public date: the day, what it is, the day every staff has it, and
/// the program that has it the same day (a camp's host).
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub date: Date,
    pub kind: Kind,
    pub public: Date,
    pub host: Option<usize>,
}

/// A staff close to his coach: its level and the days after the news that
/// it hears.
#[derive(Clone, Copy, Debug)]
pub struct Close {
    pub prog: usize,
    pub level: Level,
    pub days: i32,
}

/// The clock on one kid.
#[derive(Clone, Debug)]
pub struct Clock {
    pub kid: u32,
    pub today: Date,
    /// His public dates ahead, in order (the first is the clock's).
    pub events: Vec<Event>,
    /// The services' first update once the first date is public (or the
    /// next one, when nothing is on his calendar).
    pub services: (Date, &'static str),
    /// His high school head coach, and who is close to him.
    pub coach: Option<Who>,
    pub close: Vec<Close>,
    /// Your own level with his coach.
    pub you: Level,
    /// Staffs that heard his news before you or offered him.
    pub heard: usize,
    /// He runs track this spring with meets still ahead.
    pub track: Option<Date>,
}

impl Clock {
    /// The first public date.
    pub fn next(&self) -> Option<&Event> {
        self.events.first()
    }

    /// Days until every staff has what the first date shows.
    pub fn days(&self) -> Option<i32> {
        self.next().map(|e| self.today.days_to(e.public))
    }
}

/// The program your seat holds, when it has ground.
fn seat(w: &World) -> Option<usize> {
    super::leads::seat(w)
}

/// Whether you are ahead on him: a high schooler still open to you (not
/// committed or signed, no offer of yours), whom the world rates low by the
/// find rule (`finds::under_line`), and whom your staff knows (a lead, a
/// look in your file, or a place on your board).
pub fn ahead(w: &World, prog: usize, i: usize) -> bool {
    let p = &w.people[i];
    if p.stage != Stage::HighSchool || p.class_of <= w.dates.season {
        return false;
    }
    if p.cal.signed.is_some() || p.cal.commit.is_some() {
        return false;
    }
    if p.cal.offers.contains(&prog) || p.cal.early_offers.iter().any(|o| o.0 == prog) {
        return false;
    }
    if !super::finds::under_line(w, prog, i) {
        return false;
    }
    let id = p.player.id;
    super::leads::lead(w, id).is_some_and(|l| l.live())
        || w.scouting.dept.looks.get(&id).is_some_and(|v| !v.is_empty())
        || w.front_office.college.board.iter().any(|t| t.id == id)
}

/// The clock on a kid you are ahead on, read today (None otherwise).
pub fn read(w: &World, id: u32) -> Option<Clock> {
    let prog = seat(w)?;
    let i = crate::world::scouting::place(w, id)?;
    if !ahead(w, prog, i) {
        return None;
    }
    Some(clock(w, prog, i, w.today.add(AHEAD_DAYS), None))
}

/// The clock, with his calendar read to `until`; `invited` is the national
/// finals' list when a pass already read it.
fn clock(w: &World, prog: usize, i: usize, until: Date, invited: Option<&[(usize, f64)]>) -> Clock {
    let d = w.today;
    let p = &w.people[i];
    let events = calendar(w, i, d, until, invited);
    let services = match events.first() {
        Some(e) => services::next_update(e.public.add(-1)),
        None => services::next_update(d),
    };
    let coach = people::head_coach_of(w, p.hs);
    let (close, you) = coach.map_or((Vec::new(), Level::Stranger), |c| close(w, prog, c));
    let heard = super::leads::who_else(w, p.player.id).len();
    let track = track(w, i, d);
    Clock { kid: p.player.id, today: d, events, services, coach, close, you, heard, track }
}

/// His public dates from tomorrow to `until`, in order: the showcases, the
/// finals, the June camps and his season's games, each by the rule that
/// plays it. One camp is named (the first); the later ones read the same.
fn calendar(w: &World, i: usize, d: Date, until: Date, invited: Option<&[(usize, f64)]>) -> Vec<Event> {
    let p = &w.people[i];
    let small = w.high_schools.get(p.hs).is_some_and(|h| h.prestige < 0.35 && !h.national);
    let ev = |date: Date, kind: Kind, host: Option<usize>| {
        let what = kind.what();
        let small = small && !what.paper();
        Event { date, kind, public: date.add(news::public_lag(what, date.year(), small)), host }
    };
    let mut v: Vec<Event> = Vec::new();
    let yours = times::camp_yours(w);
    let in_state: Vec<usize> = w
        .programs
        .iter()
        .enumerate()
        .filter(|(j, g)| g.state == p.home_state && times::camp_host_ok(g) && Some(*j) != yours)
        .map(|(j, _)| j)
        .collect();
    let mut owned: Option<Vec<(usize, f64)>> = None;
    for y in d.year()..=until.year() {
        let (regionals, finals) = times::showcase_dates(y);
        for (day, host) in regionals {
            if day <= d || day > until {
                continue;
            }
            let Some(s) = w.states.iter().position(|x| x.code == host) else { continue };
            if times::regional_goes(w, p, day, s) {
                v.push(ev(day, Kind::Regional(s), None));
            }
        }
        if finals > d && finals <= until && p.class_of - y == 1 {
            let list = match invited {
                Some(l) => l,
                None => owned.get_or_insert_with(|| times::national_invited(w, y)),
            };
            if let Some(&(_, odds)) = list.iter().find(|x| x.0 == i)
                && times::national_goes(w, p.player.id, finals, odds)
            {
                v.push(ev(finals, Kind::National, None));
            }
            owned = None;
        }
        // Your camp, when you invited him: he comes on its first day
        // (`scouting::dept`, the second Saturday of June).
        let yours_day = Date::nth_weekday(y, 6, Weekday::Sat, 2);
        if yours_day > d
            && yours_day <= until
            && w.scouting.dept.asks.iter().any(|a| a.0 == p.player.id && a.1 == crate::world::scouting::Kind::Camp)
        {
            v.push(ev(yours_day, Kind::YourCamp, yours));
        }
        // June's camps: the first he goes to.
        let june = Date::ymd(y, 6, 1);
        for k in 0..30 {
            let day = june.add(k);
            if day <= d || day > until {
                continue;
            }
            if let Some(h) = times::camp_host(w, p, day, yours, &in_state) {
                v.push(ev(day, Kind::Camp(h), Some(h)));
                break;
            }
        }
        // His season: the opener, or Friday's game while it runs. A senior's
        // last fall is the season before his class.
        if y < p.class_of
            && let Some(h) = w.high_schools.get(p.hs)
            && let Some(st) = w.states.get(h.state)
        {
            let (start, regular_end, _) = hs_year::state_season_dates(&st.code, y);
            if start > d && start <= until {
                v.push(ev(start, Kind::Opener, None));
            } else if start <= d && d < regular_end {
                let mut fri = d.add(1);
                while fri.weekday() != Weekday::Fri {
                    fri = fri.add(1);
                }
                if fri < regular_end && fri <= until {
                    v.push(ev(fri, Kind::Friday, None));
                }
            }
        }
    }
    v.sort_by_key(|e| (e.public, e.date));
    v
}

/// The staffs that hear his coach's news before the public (Known or
/// better, not holding a broken word), the closest first, and your level.
fn close(w: &World, prog: usize, coach: Who) -> (Vec<Close>, Level) {
    let d = w.today;
    let mut ix = standing::TieIndex::default();
    let all = standing::staffs(w, coach, &mut ix);
    let you = all.get(prog).map_or(Level::Stranger, |s| Level::of(s.0));
    let mut v: Vec<(f32, Close)> = all
        .iter()
        .enumerate()
        .filter(|&(j, s)| j != prog && s.0 >= Level::Known.floor())
        .filter(|&(_, s)| !w.ground.get(coach, s.1).is_some_and(|m| m.holding(d).is_some()))
        .map(|(j, s)| {
            let level = Level::of(s.0);
            let days = news::LEVEL_DAYS[3 - level as usize];
            (s.0, Close { prog: j, level, days })
        })
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.prog.cmp(&b.1.prog)));
    (v.into_iter().take(CLOSE_SHOWN).map(|x| x.1).collect(), you)
}

/// His next track meet this spring, when he runs track (a fast 100 is in
/// the paper the same day).
fn track(w: &World, i: usize, d: Date) -> Option<Date> {
    let p = &w.people[i];
    let y = d.year();
    if !times::runs_track_in(w, p, y) {
        return None;
    }
    let (first, last, _) = times::track_dates(y);
    let mut s = d.add(1).max(first);
    while s.weekday() != Weekday::Sat {
        s = s.add(1);
    }
    while s <= last {
        if times::runs_meet(w, p.player.id, s) {
            return Some(s);
        }
        s = s.add(7);
    }
    None
}

/// "the Georgia regional showcase", "Auburn's camp".
pub fn place(w: &World, e: &Event) -> String {
    match e.kind {
        Kind::Regional(s) => format!(
            "the {} regional showcase",
            crate::world::folk::facts::state_name(w.states.get(s).map_or("", |x| x.code.as_str()))
        ),
        Kind::National => "the national showcase finals".into(),
        Kind::Camp(j) => format!("{}'s camp", w.program_name(j)),
        Kind::YourCamp => "your camp".into(),
        Kind::Opener => "his season opener".into(),
        Kind::Friday => "Friday's game".into(),
    }
}

/// The clock's line: what is on his calendar and when every staff has it.
/// "He runs at the Georgia regional showcase on 5 Apr. If he runs what you
/// think, every staff has his time by 7 Apr; the services' spring update is
/// 12 May."
pub fn line(w: &World, c: &Clock) -> String {
    let svc = format!("the services' {} update is {}", c.services.1, short_text(c.services.0));
    let Some(e) = c.next() else {
        return format!("Nothing public is on his calendar this year; {svc}.");
    };
    let on = short_text(e.date);
    let by = short_text(e.public);
    match e.kind {
        Kind::Regional(_) | Kind::National => format!(
            "He runs at {} on {on}. If he runs what you think, every staff has his time by {by}; {svc}.",
            place(w, e)
        ),
        Kind::Camp(j) => {
            let host = w.program_name(j);
            format!("He camps at {host} on {on}. {host} has his time that day, every staff by {by}; {svc}.")
        }
        Kind::YourCamp => {
            format!("He comes to your camp on {on}. You have his time that day, every staff by {by}; {svc}.")
        }
        Kind::Opener => format!("His season opens {on}. A big night is in the box scores by {by}; {svc}."),
        Kind::Friday => format!("He plays Friday, {on}. A big night is in the box scores by {by}; {svc}."),
    }
}

/// Who is close to his coach, in a line: "Georgia State is Trusted with his
/// coach and hears his news a day after it happens. You're Known."
pub fn coach_line(w: &World, c: &Clock) -> String {
    let you = format!("You're {}.", level_word(c.you));
    if c.coach.is_none() {
        return String::new();
    }
    let Some(first) = c.close.first() else {
        return format!("No other staff is Known with his coach. {you}");
    };
    let when = match first.days {
        0 => "the day it happens".to_string(),
        1 => "a day after it happens".to_string(),
        n => format!("{n} days after it happens"),
    };
    let more = match c.close.len() {
        1 => String::new(),
        2 => format!(" {} is {} too.", w.program_name(c.close[1].prog), level_word(c.close[1].level)),
        _ => format!(" {} and {} are close too.", w.program_name(c.close[1].prog), w.program_name(c.close[2].prog)),
    };
    format!(
        "{} is {} with his coach and hears his news {when}.{more} {you}",
        w.program_name(first.prog),
        level_word(first.level)
    )
}

fn level_word(l: Level) -> &'static str {
    match l {
        Level::Stranger => "a Stranger",
        Level::Known => "Known",
        Level::Trusted => "Trusted",
        Level::Home => "Home",
    }
}

/// Before a day (his junior tape): how many public dates fall first and
/// how many times the services update.
pub fn before(c: &Clock, day: Date) -> (usize, usize) {
    let dates = c.events.iter().filter(|e| e.public < day).count();
    let mut n = 0;
    let mut u = services::next_update(c.today);
    while u.0 < day {
        n += 1;
        u = services::next_update(u.0);
    }
    (dates, n)
}

/// The day his junior tape is in: his junior season's regular season ends.
pub fn junior_tape(w: &World, i: usize) -> Option<Date> {
    let p = &w.people[i];
    let h = w.high_schools.get(p.hs)?;
    let st = w.states.get(h.state)?;
    Some(hs_year::state_season_dates(&st.code, p.class_of - 2).1)
}

/// The kids whose clock your coordinator watches: your live leads you
/// worked or were told he can play for you, and your board's recruits you
/// haven't offered; each one you are ahead on.
fn valued(w: &World, prog: usize) -> Vec<usize> {
    let mut ids: Vec<u32> = Vec::new();
    for l in w.ground.leads.iter().filter(|l| l.live()) {
        let worked = l.claim.is_some_and(|c| c >= 1)
            || super::leads::blanks(w, l.kid).iter().any(|f| f.asked || f.filled.is_some());
        if worked {
            ids.push(l.kid);
        }
    }
    ids.extend(w.front_office.college.board.iter().filter(|t| t.offered.is_none()).map(|t| t.id));
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter().filter_map(|id| crate::world::scouting::place(w, id)).filter(|&i| ahead(w, prog, i)).collect()
}

/// Each day for your seat: a memo from your coordinator when a kid you
/// value has `MEMO_DAYS` or fewer before his laser time or his opener goes
/// public (once a date; Friday nights in season don't write).
pub(crate) fn day(w: &mut World, prog: usize, d: Date) {
    w.ground.clocks.retain(|x| x.1 >= d);
    let kids = valued(w, prog);
    if kids.is_empty() {
        return;
    }
    let until = d.add(MEMO_DAYS);
    // The finals' list, once, when the finals fall inside the window.
    let finals = times::showcase_dates(d.year()).1;
    let invited = (finals > d && finals <= until).then(|| times::national_invited(w, d.year()));
    let mut out: Vec<(u32, Date, String, Vec<String>)> = Vec::new();
    for i in kids {
        let id = w.people[i].player.id;
        let soon = calendar(w, i, d, until, invited.as_deref());
        let Some(e) = soon.iter().find(|e| e.kind != Kind::Friday && d.days_to(e.public) <= MEMO_DAYS) else {
            continue;
        };
        if w.ground.clocks.iter().any(|x| x.0 == id && x.1 == e.public) {
            continue;
        }
        let c = clock(w, prog, i, until, invited.as_deref());
        let p = &w.people[i];
        let days = d.days_to(e.public);
        let subject = format!(
            "{}: {} before every staff sees him",
            p.name,
            if days == 1 { "1 day".into() } else { format!("{days} days") }
        );
        let first = Clock { events: vec![*e], ..c.clone() };
        let mut body = vec![line(w, &first)];
        let cl = coach_line(w, &c);
        if !cl.is_empty() {
            body.push(cl);
        }
        if c.heard > 0 {
            body.push(format!("{} {} on him already.", c.heard, if c.heard == 1 { "staff is" } else { "staffs are" }));
        }
        body.push("Offer before then and he's your find. After it, you're one staff of many.".into());
        out.push((c.kid, e.public, subject, body));
    }
    for (kid, public, subject, body) in out {
        let from = super::week::coordinator(w, prog)
            .map_or_else(|| "Recruiting office".to_string(), |c| w.coaches[c].name.clone());
        super::week::plan::memo(w, d, 7 * 60 + 40, &from, subject.clone(), body);
        if let Some(c) = w.career.as_mut()
            && let Some(m) = c.desk.mails.iter_mut().rev().find(|m| m.date == d && m.subject == subject)
        {
            m.ids = vec![kid];
            m.about = Some((0, kid));
        }
        w.ground.clocks.push((kid, public));
    }
}
