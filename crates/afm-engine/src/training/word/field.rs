//! His word on the field (2026-12-31; before, a yes to special teams, to
//! playing hurt or to reporting to camp was kept nowhere, so nothing
//! changed). Three asks, each kept on the same sheet as his own work and
//! each with its effect where that decision is made:
//!
//! - **Special teams** (`On::Units`): your special teams coach puts him on
//!   the kickoff, punt and return units, a starter too, for as long as he
//!   puts in the week's special teams work (`works_units`; the picks are
//!   `flow::kick_unit`, `gunners` and `cover_pick`). A week he coasts, he
//!   comes off them. Your own boards still go first. It runs to the end of
//!   the season, on weeks with a game.
//! - **Playing hurt** (`On::Hurt`): the medical staff decides first
//!   (`cleared`): never on a head or neck injury, a torn ligament or
//!   tendon or a broken bone, and only once the part is healed far enough,
//!   later with a strict trainer. Then it is up to him (`plays_hurt`, his
//!   toughness and his competitiveness), two days before the game
//!   (`day`). He plays below himself on a part that goes again more easily
//!   (`mark`). In a game he is hurt in, he pushes to stay in or go back.
//! - **Reporting** (`On::Report`): he comes to the voluntary weeks he would
//!   have skipped, as far as he lives up to it (`comes`), and is less ready
//!   to hold out on report day (`ready_to_report`).
//!
//! Every size here is proposed, not confirmed.

use super::*;
use crate::attributes::Attr;
use crate::calendar::YearDates;
use crate::game::GameTeam;
use crate::positions::Position;
use crate::training::rules::Frame;
use crate::world::folk::usage::What;
use crate::world::front_office::planned;
use crate::world::pro::Status;
use crate::world::pro::market::Hold;

/// Special teams periods a week: kickoff, punt and the returns.
const PERIODS: u8 = 3;
/// How much of a healing time has to be behind him before the medical staff
/// lets him try: with a head trainer who will bring a man back early
/// (`life::would_rush`), and with a strict one.
const HEALED: [f64; 2] = [0.6, 0.85];
/// What a hurt that is pain more than damage takes off that (a bruise, ribs,
/// a hand, a shoulder: a man can tape it and not make it worse).
const PAIN: f64 = 0.15;
/// The medical staff rules on a man this many days before the game.
const STATUS_DAY: i32 = 2;
// The odds he goes when he is cleared, as a logistic's parts: the usual man
// on a part three quarters healed goes about two times in three, near the
// 73% of men listed as probable who played (TeamRankings, NFL reports).
const GOES: f64 = 1.3;
const TOUGH: f64 = 0.7;
const COMPETES: f64 = 0.5;
/// What a part not healed at all takes from it.
const RAW: f64 = 2.5;
/// How much his word adds to his chance to play on when he is hurt in a
/// game, for a man sure to live up to it.
const WISH: f64 = 0.15;
/// The part of what an injury costs a man who plays on it that is left the
/// day he comes back, for each part of it still to heal: all of it with two
/// thirds or more still to go.
const SORE: f64 = 1.5;
/// How much his word takes off his push to hold out (`market::holdouts`,
/// where 0.3 holds in and 0.4 holds out).
const READY: f64 = 0.3;

/// The words that name one of the three, beside the asks' own names.
const FIELD: [(&str, On); 41] = [
    ("special teams", On::Units),
    ("special team", On::Units),
    ("kickoff team", On::Units),
    ("kickoff unit", On::Units),
    ("kickoff coverage", On::Units),
    ("kick coverage", On::Units),
    ("cover kick", On::Units),
    ("covering kick", On::Units),
    ("cover punt", On::Units),
    ("covering punt", On::Units),
    ("punt team", On::Units),
    ("punt unit", On::Units),
    ("punt coverage", On::Units),
    ("coverage unit", On::Units),
    ("coverage team", On::Units),
    ("return unit", On::Units),
    ("gunner", On::Units),
    ("play hurt", On::Hurt),
    ("playing hurt", On::Hurt),
    ("play injured", On::Hurt),
    ("play through", On::Hurt),
    ("playing through", On::Hurt),
    ("through the pain", On::Hurt),
    ("through the injury", On::Hurt),
    ("through my injury", On::Hurt),
    ("through your injury", On::Hurt),
    ("tough it out", On::Hurt),
    ("report to camp", On::Report),
    ("reporting to camp", On::Report),
    ("report for camp", On::Report),
    ("report on time", On::Report),
    ("be at camp", On::Report),
    ("being at camp", On::Report),
    ("show up to camp", On::Report),
    ("show up for camp", On::Report),
    ("otas", On::Report),
    ("minicamp", On::Report),
    ("offseason program", On::Report),
    ("offseason workouts", On::Report),
    ("voluntary", On::Report),
    ("summer workouts", On::Report),
];

/// Which of the three the words name, each once, in the order they do.
/// Getting other men to do it is not his own.
pub(super) fn named(words: &str) -> Vec<On> {
    let said = plain(words);
    if OTHERS.iter().any(|x| said.contains(&format!(" {x} "))) {
        return Vec::new();
    }
    let mut at: Vec<(usize, On)> =
        FIELD.iter().filter_map(|&(x, on)| said.find(&format!(" {x}")).map(|k| (k, on))).collect();
    at.sort_by_key(|x| x.0);
    let mut out: Vec<On> = Vec::new();
    for (_, on) in at {
        if !out.contains(&on) {
            out.push(on);
        }
    }
    out
}

/// Whether there is anything to hold this man to: what to tell you when
/// there isn't.
pub(super) fn moot(w: &World, i: usize, on: On) -> Option<String> {
    let p = &w.people[i];
    let name = &p.name;
    match on {
        On::Units => {
            use Position::*;
            let why = match p.player.position {
                QB => "a quarterback doesn't cover kicks",
                K | P => "the kicking game is his job already",
                OT | IOL => "your linemen already block for the field goals, and they don't cover kicks",
                _ => return None,
            };
            Some(format!("{name} says yes, but it changes nothing: {why}."))
        }
        On::Hurt => {
            let c = folk::persona::office::doctor::chart(w, i);
            let kind = c.kind.filter(|_| c.hurt()).filter(|&k| never(k))?;
            Some(format!(
                "{name} says yes, but it isn't his call or yours: nobody plays on {}. Your medical staff has him out.",
                an(kind)
            ))
        }
        On::Report => (!comes_by_choice(w, p))
            .then(|| format!("{name} says yes, but camp isn't a choice at this level: he'd be there anyway.")),
        _ => None,
    }
}

/// Some weeks before his camp are his to skip: an NFL offseason, a high
/// school's summer, a college's before 2013 (`rules::book`).
fn comes_by_choice(w: &World, p: &Person) -> bool {
    p.stage != Stage::College || report_day(w, p).year() < 2013
}

fn an(kind: InjuryKind) -> String {
    format!("{} {}", folk::a_an(kind.name()), kind.name())
}

/// Injuries no one plays on, whatever anyone says.
fn never(k: InjuryKind) -> bool {
    use InjuryKind::*;
    matches!(k, Concussion | Neck | Acl | Achilles | Fracture)
}

// ---------------------------------------------------------------------------
// The days it runs to.

/// Until when this word holds, from today.
pub(super) fn until(w: &World, i: usize, on: On) -> Date {
    match on {
        On::Report => report_day(w, &w.people[i]),
        _ => season_end(w, &w.people[i]),
    }
}

/// The last day of the season that is on or comes next.
fn season_end(w: &World, p: &Person) -> Date {
    let end = |y: &YearDates| match p.stage {
        Stage::Pro => y.super_bowl.add(1),
        Stage::College => y.title_game.add(1),
        _ => Date::ymd(y.season, 12, 31),
    };
    let this = end(&w.dates);
    let over = Team::seat(w).is_some_and(|t| late(w.today, this) && planned::season_over(w, t, w.today));
    if this > w.today && !over { this } else { end(&YearDates::new(w.dates.season + 1)) }
}

/// In the last weeks a season can still be on.
fn late(d: Date, end: Date) -> bool {
    d.days_to(end) < 100
}

/// The next day his team reports to camp.
fn report_day(w: &World, p: &Person) -> Date {
    let of = |y: &YearDates| match p.stage {
        Stage::Pro => y.veterans_report,
        Stage::College => p.college.map_or(y.veterans_report, |c| super::super::week::program_frame(w, y, c).camp),
        _ => {
            let code = w.high_schools.get(p.hs).and_then(|h| w.states.get(h.state)).map(|s| s.code.as_str());
            let Some(code) = code else { return y.veterans_report };
            let (start, _, finals) = crate::world::hs_year::state_season_dates(code, y.season);
            Frame::high(y, start, finals, crate::calendar::data::hs_calendar(code).spring_ball).camp
        }
    };
    let this = of(&w.dates);
    if this > w.today { this } else { of(&YearDates::new(w.dates.season + 1)) }
}

/// Your team's game from `a` to `b`, both days in.
fn game_in(w: &World, a: Date, b: Date) -> Option<Date> {
    let team = Team::seat(w)?;
    let whole = w.seat_games.iter().map(|g| g.date);
    planned::games(w, team).into_iter().chain(whole).filter(|&d| d >= a && d <= b).min()
}

/// How long he said it for, in words.
pub(super) fn how_long(w: &World, i: usize, on: On, until: Date) -> String {
    match on {
        On::Units => "every week there's a game, through the season".into(),
        On::Report => {
            format!("the voluntary weeks he could skip and camp on {}", date_text(until))
        }
        _ => {
            let c = folk::persona::office::doctor::chart(w, i);
            if c.hurt() {
                "starting with the injury he has now, through the season".into()
            } else {
                "through the season".into()
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Special teams.

/// The special teams work he does in the week from `d`, with `owed` periods
/// of it left.
fn periods(w: &World, i: usize, x: &Word, d: Date, owed: u8) -> (Date, u8, u8) {
    let key = w.options.seed as u64 ^ (d.0 as u64) << 20 ^ 0x57EA;
    (d, sessions(lives_up(w, &w.people[i], x, d), key, x.id, owed), owed)
}

/// He said it today: the special teams work left this week.
pub(super) fn starts(w: &mut World, k: usize, i: usize) {
    let d = w.today;
    let x = &w.training.words[k];
    let on = x.on;
    if on == On::Units && x.ahead.is_none() {
        // The units work from Tuesday to Thursday.
        let owed = (4 - d.weekday().index()).clamp(0, i32::from(PERIODS)) as u8;
        let ahead = (owed > 0).then(|| periods(w, i, x, d, owed));
        w.training.words[k].ahead = ahead;
    }
    // Your word that he is off special teams: he let you off it.
    if on == On::Units {
        let id = w.people[i].player.id;
        for p in w.folk.promises.iter_mut() {
            let his = p.to == PromiseTo::Player(id) && p.kept.is_none();
            if his && p.terms.usage.is_some_and(|u| u.what == What::Teams && u.most) {
                folk::talks::close_quietly(p, d, false);
            }
        }
    }
}

/// Whether he put in enough of the week's work to be on the units.
fn works_units(x: &Word) -> bool {
    x.ahead.is_some_and(|(_, done, due)| due > 0 && 3 * done >= 2 * due)
}

/// His week behind Monday `d` on the units, and the one ahead.
fn units_week(w: &mut World, k: usize, i: usize, d: Date) {
    let x = &w.training.words[k];
    let played = game_in(w, d.add(-7), d.add(-1)).is_some();
    if let Some((_, done, due)) = x.ahead.filter(|_| played) {
        let free = hurt(w, x.id, i, d).is_none();
        w.training.words[k].weeks.push(if free {
            Week { monday: d, done, due }
        } else {
            Week { monday: d, done: 0, due: 0 }
        });
    }
    let x = &w.training.words[k];
    let ahead = periods(w, i, x, d, PERIODS);
    w.training.words[k].ahead = Some(ahead);
}

// ---------------------------------------------------------------------------
// Playing hurt.

/// How far his part is healed on day `d`, 0 to 1.
fn healed(h: &super::super::seat::Healing, d: Date) -> f64 {
    let whole = f64::from(h.from.days_to(h.back).max(1));
    clamp(f64::from(h.from.days_to(d)) / whole, 0.0, 1.0)
}

/// Whether your medical staff lets him play on it at that point.
fn cleared(w: &World, team: Team, kind: InjuryKind, healed: f64) -> bool {
    use InjuryKind::*;
    let strict = !folk::life::would_rush(w, team);
    let pain = matches!(kind, Bruise | Ribs | Hand | Shoulder);
    !never(kind) && healed >= HEALED[usize::from(strict)] - if pain { PAIN } else { 0.0 }
}

/// The odds he goes on it: how tough he is for his level and how much he
/// hates to sit, how he meant it, and how far it has healed.
fn plays_hurt(w: &World, i: usize, x: &Word, healed: f64) -> f64 {
    let p = &w.people[i];
    let level = p.level(&w.programs);
    let tough = (p.player.attributes.get(Attr::Toughness) - crate::game::rules::trait_norm(level, Attr::Toughness))
        / (3.5 * crate::game::rules::TRAIT_STEP);
    let said = w.options.seed as u64 ^ (x.again.0 as u64) << 20 ^ 0x5A1D;
    let z = GOES
        + TOUGH * tough
        + COMPETES * (p.player.personality.competitiveness - 10.0) / 3.5
        + f64::from(x.meant)
        + MOOD * f64::from(p.mood)
        + if stakes(w, x.id).is_empty() { 0.0 } else { STAKE }
        + 0.5 * TAKES * key_normal(said, x.id as u64)
        - RAW * (1.0 - healed);
    1.0 / (1.0 + (-z).same_exp())
}

/// Each morning: a man who gave you his word to play hurt, whose part isn't
/// healed, with a game two days away or less.
pub(crate) fn day(w: &mut World, d: Date) {
    if !w.training.words.iter().any(|x| x.on == On::Hurt && x.end.is_none()) {
        return;
    }
    let Some(team) = Team::seat(w) else { return };
    let Some(game) = game_in(w, d, d.add(STATUS_DAY)) else { return };
    for k in 0..w.training.words.len() {
        let x = &w.training.words[k];
        let ruled = x.weeks.last().is_some_and(|y| y.monday >= game) || x.ahead.is_some_and(|a| a.0 >= game);
        if x.on != On::Hurt || x.end.is_some() || ruled {
            continue;
        }
        let Some(i) = w.person_at(x.id) else { continue };
        let id = x.id;
        // One he would be back from by then is no word to keep.
        let Some(h) = w.training.healing.get(&id).copied().filter(|h| h.from < d && h.back > game) else { continue };
        if !team.roster(w).contains(&i) || w.people[i].pro.as_ref().is_some_and(|c| c.status != Status::Roster || c.pup)
        {
            continue;
        }
        let at = healed(&h, game);
        // Playing on it already, he goes on.
        let on_it = !folk::persona::office::doctor::chart(w, i).hurt();
        if !on_it && !cleared(w, team, h.kind, at) {
            let x = &mut w.training.words[k];
            x.ahead = Some((game, 0, 0));
            if !std::mem::replace(&mut x.warned, true) {
                let who = folk::player_link(w, i);
                let text = format!(
                    "{who} gave you his word to play through the {}, but your medical staff won't let him yet. They look at him again before each game.",
                    h.kind.name()
                );
                tell(w, d, id, On::Hurt, text);
            }
            continue;
        }
        let key = w.options.seed as u64 ^ (game.0 as u64) << 20 ^ 0x4087;
        let goes = on_it || key_uniform(key, id as u64) < plays_hurt(w, i, x, at);
        w.training.words[k].weeks.push(Week { monday: game, done: u8::from(goes), due: 1 });
        if on_it {
            continue;
        }
        let who = folk::player_link(w, i);
        let what = h.kind.name();
        let text = if goes {
            folk::life::plays_through(w, i, d);
            format!(
                "Your medical staff cleared {who} to play through the {what}, and he kept his word: he goes. He won't be all the way himself, and it can go again."
            )
        } else {
            format!(
                "Your medical staff would let {who} play through the {what}. He gave you his word he would, and he told them it isn't right: he sits this one."
            )
        };
        tell(w, d, id, On::Hurt, text);
    }
}

/// He was hurt in a game and stayed in, or went back in: his word kept.
pub(crate) fn hurt_in_game(w: &mut World, d: Date, inj: &crate::game::sim::Injury) {
    if !(inj.plays_on || inj.back.is_some()) || never(inj.kind) {
        return;
    }
    let mine = |x: &&mut Word| x.id == inj.id && x.on == On::Hurt && x.end.is_none();
    if let Some(x) = w.training.words.iter_mut().find(mine)
        && x.weeks.last().is_none_or(|y| y.monday < d)
    {
        x.weeks.push(Week { monday: d, done: 1, due: 1 });
    }
}

/// Your team's men for the game on `d`: on the units by their word, how much
/// one of them will play through, and what a part he was brought back early
/// on takes from him while it heals.
pub fn mark(w: &World, team: &mut GameTeam, d: Date) {
    if w.training.words.is_empty() && w.folk.rushed.is_empty() {
        return;
    }
    for g in team.players.iter_mut() {
        for x in w.training.words.iter().filter(|x| x.id == g.id && x.end.is_none()) {
            match x.on {
                On::Units => g.units = works_units(x),
                On::Hurt => {
                    g.grit = w.person_at(x.id).map_or(0.0, |i| (WISH * plays_hurt(w, i, x, 1.0)) as f32);
                }
                _ => {}
            }
        }
        let early = w.folk.rushed.iter().any(|x| x.0 == g.id);
        let h = w.training.healing.get(&g.id).filter(|h| early && h.from < d && h.back > d);
        if let Some(h) = h {
            let left = clamp(SORE * (1.0 - healed(h, d)), 0.0, 1.0);
            for &(a, cost) in h.kind.hampers() {
                g.attrs.set(a, g.attrs.get(a) * (1.0 - cost * left));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Reporting.

/// Whether he comes to a voluntary week of yours: the weeks he would have
/// come to anyway, and with his word, the others as far as he lives up to it.
pub(crate) fn comes(w: &World, p: &Person, d: Date, key: u64) -> bool {
    if super::super::week::attends(&p.player, key) {
        return true;
    }
    let mine = |x: &&Word| x.id == p.player.id && x.on == On::Report && x.end.is_none();
    let Some(x) = w.training.words.iter().find(mine) else { return false };
    match x.ahead {
        Some((on, done, _)) if on == d => done > 0,
        _ => key_uniform(key ^ 0x4E90, u64::from(x.id)) < lives_up(w, p, x, d),
    }
}

/// Whether a man with his word to be there is at the voluntary program this
/// week.
pub(crate) fn there(w: &World, id: u32) -> bool {
    let x = w.training.words.iter().find(|x| x.id == id && x.on == On::Report && x.end.is_none());
    x.is_some_and(|x| x.ahead.is_some_and(|(_, done, _)| done > 0))
}

/// Your team's week from `d` as it landed: who of the men with their word
/// on it was away from a voluntary week.
pub(crate) fn came(w: &mut World, d: Date, voluntary: bool, absent: &[u32]) {
    for x in w.training.words.iter_mut().filter(|x| x.on == On::Report && x.end.is_none()) {
        x.ahead = voluntary.then(|| (d, u8::from(!absent.contains(&x.id)), 1));
    }
}

/// What his word takes off his push to hold out on report day.
pub(crate) fn ready_to_report(w: &World, i: usize, d: Date) -> f64 {
    let p = &w.people[i];
    let x = w.training.words.iter().find(|x| x.id == p.player.id && x.on == On::Report && x.end.is_none());
    x.map_or(0.0, |x| READY * lives_up(w, p, x, d))
}

fn report_week(w: &mut World, k: usize, i: usize, d: Date) {
    let x = &mut w.training.words[k];
    if let Some((_, done, due)) = x.ahead.take() {
        x.weeks.push(Week { monday: d, done, due });
    }
    if d >= x.until {
        let out = w.people[i].pro.as_ref().is_some_and(|c| c.hold == Hold::Out);
        let x = &mut w.training.words[k];
        match x.weeks.last_mut().filter(|y| y.monday == d) {
            Some(y) => (y.done, y.due) = (y.done + u8::from(!out), y.due + 1),
            None => x.weeks.push(Week { monday: d, done: u8::from(!out), due: 1 }),
        }
    }
}

/// How far a holdout or a hold-in lets his word to report stand.
pub(super) fn held_out(w: &World, i: usize, end: End) -> End {
    match w.people[i].pro.as_ref().map_or(Hold::None, |c| c.hold) {
        Hold::Out => End::Broken,
        Hold::In if end == End::Kept => End::Partly,
        _ => end,
    }
}

// ---------------------------------------------------------------------------

/// The Monday of one of the three.
pub(super) fn monday(w: &mut World, k: usize, i: usize, d: Date) {
    match w.training.words[k].on {
        On::Units => units_week(w, k, i, d),
        On::Report => report_week(w, k, i, d),
        _ => {}
    }
    let x = &w.training.words[k];
    let season = matches!(x.on, On::Units | On::Hurt)
        && late(d, x.until)
        && Team::seat(w).is_some_and(|t| planned::season_over(w, t, d));
    if d >= x.until || season {
        close(w, k, i, d);
    } else if x.on != On::Hurt && x.slips() {
        slide(w, k, i, d);
    }
}
