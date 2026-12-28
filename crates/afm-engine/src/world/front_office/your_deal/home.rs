//! The table at your own job: when your boss opens one, what he starts
//! with, and what signing it, leaving it or letting it run out does.
//!
//! He opens one after a season past the bar he set you, as he always did,
//! with the deal the world would have written for you; when your deal has
//! run out; when he takes an interim's tag off; when you ask for an
//! extension and he says yes; and when you show him another team's offer.
//! Where nothing you do used to mean your agent signed it (a good season, a
//! deal that ran out, the tag), nothing you do still means that: the last
//! day signs it as it lies. A talk you asked for lapses, and your old deal
//! runs on.
//!
//! A high school coach has no table at home: his pay is the district's
//! scale, a year at a time.
//!
//! Sizes are proposed, not confirmed.

use super::price;
use super::{Package, Table, Which, Why, across, draw, kept, longest, words, your_job};
use crate::calendar::{Date, date_text};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Contract, Employer, Role};
use crate::world::folk::boss::{self, AskKind};
use crate::world::folk::persona::talk::leverage::{self, Hand};
use crate::world::folk::{Team, boss_moments};
use crate::world::front_office::market;
use crate::world::staff::{deals, interim, pay};
use crate::world::yours::{self, From, Group, Letter, News, Weight};

/// How long a table at home stays open, and one for a deal he has to have
/// signed (the tag).
const OPEN_DAYS: i32 = 14;
const TAG_DAYS: i32 = 5;
/// What he opens with when you ask for a new deal: two seasons more and
/// this much more pay (the same ask was a flat two years and an eighth
/// more: the rest is yours to talk him to).
const ASKED_YEARS: i32 = 2;
const ASKED_RAISE: f64 = 1.06;
/// How much of another team's pay he puts up at once to keep you.
const MATCH: f64 = 0.95;
/// How far past his first offer he'd go for you: something for anyone,
/// more with his trust, more after a season over your bar, more where you
/// hold the better hand.
const ROOM: [f64; 3] = [0.04, 0.14, 0.08];
const HAND: [f64; 3] = [0.05, 0.02, 0.0];
const ROOM_LEAST: f64 = 0.03;
/// What you let out about your future moves it: interest from elsewhere
/// makes him go further, a promise in public that you'll stay takes the
/// worry off him. Read back this many days in a story that has ended.
const AIRED: [f64; 2] = [0.03, -0.03];
const AIRED_DAYS: i32 = 90;
/// The least a sure man goes further on the tag, and the most a man who
/// was close to letting you go does.
const TAG_ROOM: [f64; 2] = [0.14, 0.02];
/// The keep chance from which he pays to be sure of you.
const TAG_SURE: f64 = 0.6;
/// What it does to his trust: signing, walking off from a deal he offered,
/// showing him another team's offer, and one he wouldn't match.
const SIGN_TRUST: f32 = 0.01;
const LEAVE_TRUST: f32 = -0.02;
const SHOP_TRUST: f32 = -0.02;
/// How long before he'd hear of another offer again.
const SHOP_DAYS: i32 = 300;

/// The season before a new deal's first one: the one being played, or the
/// last one played.
pub fn base(w: &World, e: Employer) -> i32 {
    boss::goal_season(w, Team::from_employer(e)) - 1
}

/// Whether a table that is never answered is signed as it lies.
pub fn signs_itself(why: &Why) -> bool {
    matches!(why, Why::Season | Why::Expired | Why::Tag)
}

/// What the stories about your future have done to the talks: the leak and
/// the promise their own choices say weigh on them (`storylines::moves`).
fn aired(w: &World) -> f64 {
    use crate::world::storylines::{K, moves};
    let Some(me) = market::me(w) else { return 0.0 };
    let about = [K::YourContract, K::ExtensionTalks, K::NflWantsCoach, K::BigJobWantsCoach].map(K::id);
    let said = w
        .storylines
        .open
        .iter()
        .chain(w.storylines.ended.iter().filter(|s| s.closed.is_some_and(|d| d.days_to(w.today) <= AIRED_DAYS)))
        .filter(|s| about.contains(&s.kind) && s.lead_coach() == Some(me))
        .fold(0, |all, s| all | s.said);
    let on = |flag: u8, x: f64| if said & flag != 0 { x } else { 0.0 };
    on(moves::SAID_LEAK, AIRED[0]) + on(moves::SAID_PROMISE, AIRED[1])
}

/// How far he'd go at your own job, and how much he wants you.
fn room(w: &World, e: Employer, role: Role, first: &Package, why: &Why) -> (f64, f64) {
    let team = Team::from_employer(e);
    let trust = f64::from(boss::trust(w, team));
    let near = ((trust - 0.4) / 0.6).clamp(0.0, 1.0);
    let head = role == Role::HeadCoach;
    let over = if head { boss::season_over(w, team, base(w, e)).unwrap_or(0.0).clamp(0.0, 1.0) } else { 0.0 };
    let hand = match head.then(|| leverage::boss::yours(w, team)).flatten().map(|l| l.hand) {
        Some(Hand::Weak) => HAND[0],
        Some(Hand::Even) | None => HAND[1],
        Some(Hand::Strong) => HAND[2],
    };
    let me = your_job(w).map_or(0, |j| j.0);
    let top = match why {
        Why::Offer(_) => pay::keep_top(w, me),
        _ => pay::cap(w, e, role),
    };
    let share = ROOM[0] + ROOM[1] * near + ROOM[2] * over + hand + aired(w);
    let room = (first.salary * share).min((top - first.salary).max(0.0)).max(first.salary * ROOM_LEAST);
    let want = (0.35 + 0.45 * trust + 0.15 * over + if matches!(why, Why::Offer(_)) { 0.05 } else { 0.0 }).min(1.0);
    (room, want)
}

/// Your old deal's terms with a new deal's pay and length on them, the
/// bonuses kept up with the pay.
fn opening(w: &World, e: Employer, role: Role, me: usize, k: &Contract) -> Package {
    let b = base(w, e);
    let k = price::written(*k);
    let mut p = kept::current(w, b).unwrap_or_default();
    let old = w.coaches[me].contract.map_or(0.0, |k| k.salary);
    p.salary = k.salary.max(old);
    p.years = (k.through - b).clamp(1, i32::from(longest(w, e, role)).max(1)) as u8;
    p.buyout = k.buyout_share;
    p.exit = k.exit_share;
    p.offset = k.offset;
    // What you have already isn't given twice: a table at home starts at no
    // new staff money and no new project.
    p.staff = 0.0;
    p.facility = false;
    let usual = price::opening(w, e, role, p.salary, Some(p.years)).bonuses;
    p.bonuses = usual
        .into_iter()
        .map(|mut u| {
            if let Some(had) = p.bonuses.iter().find(|x| x.mark == u.mark) {
                u.pays = u.pays.max(had.pays);
            }
            u
        })
        .collect();
    p
}

fn table(w: &World, why: Why, first: Package, until: Date) -> Option<Table> {
    let (_, e, role) = your_job(w)?;
    let (room, want) = room(w, e, role, &first, &why);
    Some(Table {
        employer: e,
        role,
        why,
        opened: w.today,
        until,
        base: Some(base(w, e)),
        now: first.clone(),
        first,
        asked: None,
        rounds: Vec::new(),
        last: false,
        agreed: false,
        room,
        want,
        bluff: false,
    })
}

fn set(w: &mut World, t: Option<Table>) {
    if let Some(c) = w.career.as_mut() {
        c.deal.home = t;
    }
}

/// Your boss has a new deal for you, the one the world would have written:
/// it lies on the table and he tells you. False when it isn't yours to talk
/// about (the caller writes it as before).
pub(crate) fn offered(w: &mut World, c: usize, why: Why, k: Contract) -> bool {
    let Some((me, e, role)) = your_job(w).filter(|j| j.0 == c) else { return false };
    if matches!(e, Employer::HighSchool(_)) || interim::is_interim(w, me) {
        return false;
    }
    let first = opening(w, e, role, me, &k);
    // An expired deal has to be signed while it still runs.
    let mut until = w.today.add(OPEN_DAYS);
    if why == Why::Expired
        && let Some(old) = w.coaches[me].contract
    {
        let end = deals::ends(old.through);
        if end >= w.today.add(3) {
            until = until.min(end);
        }
    }
    let Some(t) = table(w, why, first, until) else { return false };
    let man = across(w, e, role);
    let said = words::opening(w, &t, &man);
    let deal = words::line(&t.now, e);
    let expired = t.why == Why::Expired;
    set(w, Some(t));
    market::note(w, format!("Offered a new deal at {}: {deal}.", market::employer_name(w, e)));
    let n = News::new(
        w,
        format!("job:table:{}", w.today.0),
        Group::Job,
        if expired {
            format!("Your deal is up, and {} offers you a new one", man.link)
        } else {
            format!("{} offers you a new deal", man.link)
        },
    )
    .note(format!(
        "{}. You can talk terms until {}; after that it's signed as it lies.",
        crate::text::upper_first(&deal),
        date_text(until)
    ))
    .weight(Weight::Stop)
    .about(yours::ABOUT_DEAL, 0)
    .letter(Letter {
        from: From::Boss,
        subject: if expired { "Your deal is up" } else { "A new deal for you" }.into(),
        body: vec![
            format!("Coach, {}", crate::text::lower_first(&said)),
            format!("What I have in mind: {deal}."),
            format!(
                "It's on the table until {}. Come and talk to me if there is something you need changed.",
                date_text(until)
            ),
        ],
    });
    yours::tell(w, n);
    true
}

/// He said yes to talking about an extension: two seasons more and a small
/// raise to start from.
pub(crate) fn granted(w: &mut World) -> bool {
    let Some((me, e, role)) = your_job(w) else { return false };
    let Some(k) = w.coaches[me].contract else { return false };
    if matches!(e, Employer::HighSchool(_)) || interim::is_interim(w, me) {
        return false;
    }
    // A better one that already lies there stays.
    if w.career.as_ref().is_some_and(|c| c.deal.home.is_some()) {
        return true;
    }
    let salary = pay::renewed(w, me, k.salary, ASKED_RAISE);
    let new = Contract { through: k.through.max(base(w, e)) + ASKED_YEARS, salary, ..k };
    let first = opening(w, e, role, me, &new);
    let t = table(w, Why::Asked, first, w.today.add(OPEN_DAYS));
    set(w, t);
    true
}

/// The numbers you said out loud when you asked are your first ask at the
/// table he just opened. Returns his answer.
pub(crate) fn typed(w: &mut World, money: Option<f64>, years: Option<u8>) -> Option<String> {
    let t = super::table(w, Which::Home).filter(|t| t.why == Why::Asked && t.rounds.is_empty())?;
    let mut ask = t.now.clone();
    if let Some(x) = money.filter(|x| *x > t.now.salary) {
        ask.salary = x;
    }
    if let Some(y) = years.filter(|y| *y > t.now.years) {
        ask.years = y;
    }
    if ask == t.now {
        return None;
    }
    let r = super::talk::step(w, Which::Home, &ask, Some(super::Term::Salary), false).ok()?;
    Some(format!("On the numbers you gave: \"{}\"", r.said))
}

/// Why you can't ask for a new deal today, if you can't.
pub fn cant_ask(w: &World) -> Option<String> {
    let Some((me, e, role)) = your_job(w) else { return Some("You have no job to talk about.".into()) };
    if matches!(e, Employer::HighSchool(_)) {
        return Some("A high school pays by the district's scale, a year at a time: there is no deal to redo.".into());
    }
    let who = across(w, e, role).pro().he_cap();
    if interim::is_interim(w, me) {
        return Some(match boss_moments::offer(w) {
            Some(_) => format!("{who} has offered you the job for good. Give your answer at the meeting."),
            None => format!("You're the interim. {who} decides about you after the season."),
        });
    }
    if w.coaches[me].contract.is_none() {
        return Some("You work without a contract here.".into());
    }
    if w.career.as_ref().is_some_and(|c| c.deal.home.is_some()) {
        return Some("There is an offer on the table already.".into());
    }
    if let Some(season) = kept::unplayed(w) {
        return Some(format!(
            "Your deal starts with the {season} season. {who} won't talk about a new one before you've coached a game in it."
        ));
    }
    if let Some(a) = w
        .folk
        .asks
        .iter()
        .rev()
        .find(|a| a.kind == AskKind::Extension && a.date.days_to(w.today) < crate::world::folk::asked::WINDOW)
    {
        return Some(format!(
            "You asked on {}. {who} won't go through it again before {}.",
            date_text(a.date),
            date_text(a.date.add(crate::world::folk::asked::WINDOW))
        ));
    }
    None
}

/// You ask your boss (an assistant his head coach) for a new deal.
pub fn ask(w: &mut World) -> Result<String, String> {
    if let Some(no) = cant_ask(w) {
        return Err(no);
    }
    let (_, e, role) = your_job(w).ok_or("You have no job.")?;
    let team = Team::from_employer(e);
    if role == Role::HeadCoach {
        let (yes, said) = boss::ask_now(w, team, AskKind::Extension);
        market::note(w, format!("Asked for a new deal: {}.", if yes { "he sat down with you" } else { "not now" }));
        return Ok(said.to_string());
    }
    let yes = draw(w, 0x81, w.today.0 as u64) < boss::chance(w, team, AskKind::Extension);
    let said = if yes {
        granted(w);
        "I'd like to keep you. Here is what they let me put in front of you."
    } else {
        "Not now. Coach your room, and ask me again when the season is behind us."
    };
    boss::nudge(w, team, if yes { -0.01 } else { -0.005 });
    w.folk.asks.push(boss::Ask { kind: AskKind::Extension, date: w.today, granted: yes, words: said.into() });
    market::note(
        w,
        format!("Asked for a new deal: {}.", if yes { "your head coach sat down with you" } else { "not now" }),
    );
    Ok(said.to_string())
}

/// Why you can't take this offer to your boss, if you can't.
pub fn cant_shop(w: &World, k: usize) -> Option<String> {
    let c = w.career.as_ref()?;
    let o = c.market.offers.get(k)?;
    let Some((me, e, role)) = your_job(w) else { return Some("You have no job to stay in.".into()) };
    if o.employer == e {
        return Some("That's your own team.".into());
    }
    if matches!(e, Employer::HighSchool(_)) {
        return Some("The district pays by its scale, whoever calls.".into());
    }
    if w.coaches[me].contract.is_none() || interim::is_interim(w, me) {
        return Some("You have no deal there he could change.".into());
    }
    if c.deal.home.is_some() {
        return Some("There is an offer from your own team on the table already.".into());
    }
    if let Some(d) = c.deal.shopped.filter(|d| d.days_to(w.today) < SHOP_DAYS) {
        let who = across(w, e, role).pro();
        return Some(format!(
            "You showed {} another offer on {}. {} won't do that twice in a year.",
            who.him(),
            date_text(d),
            who.he_cap()
        ));
    }
    None
}

/// You show your boss another team's offer: he puts up what he would to
/// keep you, or wishes you luck. What he'd pay to keep a coach is what
/// every school's counter in the game reads (`pay::keep_top`).
pub fn shop(w: &mut World, k: usize) -> Result<String, String> {
    if let Some(no) = cant_shop(w, k) {
        return Err(no);
    }
    let (me, e, role) = your_job(w).ok_or("You have no job.")?;
    let o = w.career.as_ref().and_then(|c| c.market.offers.get(k)).cloned().ok_or("That offer is gone.")?;
    let theirs = super::laid(w, &o).now;
    let old = w.coaches[me].contract.ok_or("You have no deal here.")?;
    let team = Team::from_employer(e);
    let man = across(w, e, role);
    let name = market::employer_name(w, o.employer);
    let today = w.today;
    if let Some(c) = w.career.as_mut() {
        c.deal.shopped = Some(today);
    }
    let trust = f64::from(boss::trust(w, team));
    let over = boss::season_over(w, team, base(w, e)).unwrap_or(0.0).clamp(-0.5, 1.0);
    boss::nudge(w, team, SHOP_TRUST);
    let top = pay::keep_top(w, me);
    let line = theirs.salary.min(top);
    let fights = 0.3 + 0.8 * (trust - 0.4) + 0.2 * over;
    let he = man.pro().he();
    if line <= old.salary * 1.01 || draw(w, 0x82, today.0 as u64) >= fights {
        let said = if line <= old.salary * 1.01 {
            "I can't match that, and I won't pretend I can. If you want to go, go with my blessing."
        } else {
            "I'm happy for you. But I don't bid for my own coach. It's your call."
        };
        market::note(w, format!("Showed {} {name}'s offer: {he} won't match it.", man.name));
        return Ok(said.into());
    }
    let b = base(w, e);
    let salary = (theirs.salary * MATCH).min(top).max(old.salary);
    let through = old.through.max(b + i32::from(theirs.years).min(i32::from(longest(w, e, role))));
    let first = opening(w, e, role, me, &Contract { through, salary, ..old });
    let t = table(w, Why::Offer(name.clone()), first, o.until);
    set(w, t);
    market::note(w, format!("Showed {} {name}'s offer: {he} made one to keep you.", man.name));
    Ok("Don't sign anything yet. I want you here, and I'm going to put that in writing.".into())
}

/// The tag's offer goes on a table for you to talk about: a man who was
/// sure of you has something left, one for whom it was close hardly any.
pub(crate) fn tag(w: &mut World, k: Contract, keep: f64) -> bool {
    let Some((me, e, role)) = your_job(w) else { return false };
    let first = opening(w, e, role, me, &k);
    let Some(mut t) = table(w, Why::Tag, first, w.today.add(TAG_DAYS)) else { return false };
    t.room = t.first.salary * if keep >= TAG_SURE { TAG_ROOM[0] } else { TAG_ROOM[1] };
    t.want = keep.clamp(0.2, 1.0);
    set(w, Some(t));
    true
}

/// Signs what lies on the table at home.
pub(crate) fn sign(w: &mut World) -> Result<String, String> {
    let t = super::table(w, Which::Home).ok_or("There is nothing on the table.")?;
    let (me, e, role) = your_job(w).filter(|j| j.1 == t.employer && j.2 == t.role).ok_or("That job is over.")?;
    let through = super::through(w, &t, t.now.years);
    let k = t.now.contract(through);
    set(w, None);
    if t.why == Why::Tag {
        boss_moments::tag_signed(w, k);
    } else {
        deals::write(w, me, k);
    }
    boss::nudge(w, Team::from_employer(e), SIGN_TRUST);
    let deal = words::line(&t.now, e);
    let first = t.base.map_or(w.year, |b| b + 1);
    kept::start(w, e, role, t.now, first);
    let name = market::employer_name(w, e);
    market::note(w, format!("Signed a new deal at {name}: {deal}."));
    let n = News::new(w, told_as(w, &t.why, through), Group::Job, format!("Your deal now runs through {through}"))
        .note(format!("{}.", crate::text::upper_first(&deal)));
    yours::tell(w, n);
    if t.why != Why::Tag {
        crate::world::staff::extended_news(w, me, through);
    }
    Ok(format!("You signed: {deal}. Your deal runs through the {through} season."))
}

/// The key a signed deal is told under: the tag's own when it comes off
/// with it, so the day has one line about it (`yours::watch`).
fn told_as(w: &World, why: &Why, through: i32) -> String {
    if *why == Why::Tag { boss_moments::key(w) } else { format!("job:deal:{through}") }
}

/// You leave the table: your old deal runs on, where there is one left.
pub(crate) fn leave(w: &mut World) -> Result<String, String> {
    let t = super::table(w, Which::Home).ok_or("There is nothing on the table.")?;
    match t.why {
        Why::Expired => {
            return Err("Your old deal is up: sign this one, keep talking, or resign from the job.".into());
        }
        Why::Tag => {
            set(w, None);
            return Ok(boss_moments::tag_declined(w));
        }
        _ => {}
    }
    set(w, None);
    if matches!(t.why, Why::Season | Why::Asked) {
        boss::nudge(w, Team::from_employer(t.employer), LEAVE_TRUST);
    }
    let through = your_job(w).and_then(|j| w.coaches[j.0].contract).map_or(w.year, |k| k.through);
    market::note(w, format!("Left the new deal unsigned: the old one runs through {through}."));
    Ok(format!("You left it unsigned. Your deal runs on as it was, through the {through} season."))
}

/// The table's morning, before you're up: one whose last day has passed is
/// signed as it lies or gone, and one for a job you no longer have is gone.
pub(crate) fn morning(w: &mut World, d: Date) {
    let Some(t) = super::table(w, Which::Home) else { return };
    if your_job(w).is_none_or(|j| j.1 != t.employer || j.2 != t.role) {
        set(w, None);
        return;
    }
    if t.until >= d {
        return;
    }
    if signs_itself(&t.why) {
        let deal = words::line(&t.now, t.employer);
        let through = super::through(w, &t, t.now.years);
        let key = told_as(w, &t.why, through);
        if sign(w).is_ok() {
            let n = News::new(w, key, Group::Job, format!("Your new deal is signed: it runs through {through}"))
                .note(format!("{}. You didn't answer, so it was signed as it lay.", crate::text::upper_first(&deal)))
                .weight(Weight::Letter)
                .letter(Letter {
                    from: From::Boss,
                    subject: "Your new deal is signed".into(),
                    body: vec![format!(
                        "Coach, I didn't hear from you, so I take it you're happy with it. It's signed as it was: {deal}."
                    )],
                });
            yours::tell(w, n);
        }
    } else {
        set(w, None);
        market::note(w, "Let the new deal on the table run out.".into());
        let n = News::new(w, format!("job:table:{}", t.opened.0), Group::Job, "The deal on your table ran out")
            .note("Your old one runs on.");
        yours::tell(w, n);
    }
}

/// Your deal ran out and nobody has said a word (an assistant's at signing
/// day, another league's head coach): the job's usual deal at a fair raise
/// goes on the table.
pub(crate) fn run_out(w: &mut World, d: Date) {
    if super::table(w, Which::Home).is_some() {
        return;
    }
    let Some((me, e, role)) = your_job(w) else { return };
    let Some(k) = w.coaches[me].contract else { return };
    let b = base(w, e);
    if k.through > b || d < w.dates.signing_day || interim::is_interim(w, me) {
        return;
    }
    let years = deals::length(w, me, e, role).max(1);
    let salary = pay::renewed(w, me, k.salary, pay::caught_up(w, years).max(1.03));
    let new = deals::deal(w, me, e, role, salary, b + years, years);
    offered(w, me, Why::Expired, new);
}

/// What a deal comes to in money, for the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worth {
    /// The pay of all its seasons, with the raise the contract carries.
    pub all: f64,
    /// What they'd owe you if they let you go on its first day, and once
    /// its first season is played.
    pub sure: f64,
    pub fired: f64,
    /// What would be owed for you if you left once its first season is
    /// played.
    pub leave: f64,
    /// The most a season can pay in bonuses.
    pub bonuses: f64,
}

/// What `p` comes to, signed on this table today: the sums the contract
/// itself will charge (`deals::owed`, `deals::exit_owed`,
/// `deals::step_up`).
pub fn worth(w: &World, t: &Table, p: &Package) -> Worth {
    let years = i32::from(p.years.max(1));
    let last = super::through(w, t, p.years.max(1));
    let from = last - years + 1;
    // The raise lands each 1 July past his first season there.
    let step = 1.0 + deals::yearly_step(w, t.employer).unwrap_or(0.0);
    let y = w.today.year();
    let july = if w.today < Date::ymd(y, 7, 1) { y } else { y + 1 };
    let here = if t.why == Why::Job { from } else { market::your_job(w).map_or(from, |j| j.first_season()) };
    let raised = july.max(here + 1);
    let pay = |season: i32| p.salary * step.same_powi((season - raised + 1).max(0));
    let left = pay(from) * f64::from(years - 1);
    // The college sports law's cap on both buyouts, a year of the pay then.
    let cap = |pay: f64, owed: f64| {
        crate::world::sports_act::cap_years(w, t.employer).map_or(owed, |years| owed.min(years * pay))
    };
    Worth {
        all: (from..=last).map(pay).sum(),
        sure: cap(p.salary, p.salary * f64::from(years) * p.buyout),
        fired: cap(pay(from), left * p.buyout),
        leave: cap(pay(from), left * p.exit),
        bonuses: price::most(Team::from_employer(t.employer), &p.bonuses),
    }
}

/// A line under the table's date: what doing nothing means.
pub fn if_nothing(t: &Table) -> String {
    let day = date_text(t.until);
    match &t.why {
        Why::Job => format!("Answer by {day}. After that they call the next name."),
        w if signs_itself(w) => format!("If you do nothing it's signed as it lies on {day}."),
        _ => format!("It's good until {day}. After that your old deal runs on."),
    }
}
