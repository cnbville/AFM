//! Mood follows the season being played (people gaps 2 and 8, 2026-12-22).
//!
//! Fall camp reads each player's mood from what is known then: last
//! season's record, his role, the room (`people::read`). Until this lane
//! nothing read the season itself, so a winless team was as happy in
//! December as in August and a benching upset nobody away from your team.
//!
//! Now every team keeps how its season feels (`Room::feel`, -1 to 1). Each
//! game moves it by the result against what the team could hope for, so a
//! favorite that loses is hurt more than a team nobody gave a chance. It
//! starts from last year's record as camp read it, and once the games stop
//! it fades by a quarter a month (the people design, topic 3). A man's mood
//! moves with it by his own weights, the same ones the camp read uses: how
//! competitive he is and how steady he is. His trust in his head coach
//! moves a little with it, and so does the room: its mood is read again
//! from its men after each game, and a sour room pulls on them the next.
//!
//! His place is read the way he sees it (`seen`): from his snaps, never the
//! depth chart, and only once two games in a row say the same. Losing it
//! costs him what a camp read would have made of the smaller role.
//!
//! Every move is a difference (the feel now less the feel before), so
//! nothing piles up: a team back to even is back where it started. All
//! sizes proposed, not confirmed.

use std::collections::{BTreeMap, HashMap};

use super::talks::{self, Reason};
use super::{Team, bonds};
use crate::calendar::Date;
use crate::game::GameResult;
use crate::player::{PlayingTime, Trait};
use crate::world::people::{self, Why};
use crate::world::ten::sizes;
use crate::world::{Stage, World};

/// How much of the season's feel one game is worth: about the last month of
/// football makes most of it.
const GAME: f32 = 0.2;
/// A title game or a playoff round is worth more.
const BIG_GAME: f32 = 0.35;
/// A game's feel: the result itself, the result against the hopes for it
/// (1 less the chance they had), and a rout on top.
const RESULT: f64 = 0.5;
const HOPES: f64 = 0.9;
const ROUT: f64 = 0.15;
/// The margin where a rout starts, and where it counts in full.
const ROUT_POINTS: (f64, f64) = (17.0, 38.0);
/// The season he is in weighs this much more than last year's record does
/// at camp.
const LIVE: f64 = 1.8;
/// What a full step of the feel moves his trust in his head coach.
const TRUST: f64 = 0.1;
/// What is left of the feel, and of what stories left on the room, after a
/// month without a game.
const MONTH: f32 = 0.75;
/// Days since the last game before the season starts to fade.
const QUIET_DAYS: i32 = 21;
/// Shares of his side's snaps: he starts from `START` and has lost the job
/// under `LOST`; he rotates from `ROTATE` and is out of it under `OUT`.
const START: f64 = super::seen::START_SHARE;
const LOST: f64 = 0.4;
const ROTATE: f64 = 0.2;
const OUT: f64 = 0.1;
/// Games in a row that make a change real to him (`claims::player`'s
/// PLACE_HOLDS).
const HOLDS: i8 = 2;
/// Games into a season before a changed place is a job won or lost: until
/// then the games only correct the role camp gave him.
const SETTLED: u8 = 2;
/// A benching he already felt (your ruling, a named starter, a story) in
/// this many days counts toward this one.
const SAME_BENCHING: i32 = 28;
/// An injury of four weeks or more, and one that ends his season.
const HURT: f32 = -0.05;
const SEASON_OVER: f32 = -0.12;

/// A man's place as his games show it.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Man {
    id: u32,
    /// The role his season started from.
    base: PlayingTime,
    /// The role he sees himself in now.
    now: PlayingTime,
    /// Games in a row that say more (up) or less (down).
    turn: i8,
}

/// One team's season as its players feel it.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Room {
    /// How the season feels, -1 to 1.
    pub feel: f32,
    /// The feel before each of the last three games, oldest first.
    before: Vec<(Date, f32)>,
    /// The room's mood its men's moods made when it was last read; what
    /// `team_mood` holds beyond it came from stories.
    level: f32,
    /// The room's mood as its men last took it in.
    taken: f32,
    /// What the last loss still weighs on the feel, and the day the team is
    /// over it by your Leadership. Yours only: every other room takes a loss
    /// as part of its season.
    sting: f32,
    over: Option<Date>,
    /// Games this season.
    games: u8,
    /// College and NFL: each man's place, by id.
    men: Vec<Man>,
}

/// Every team's season, by `Team::key`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Seasons(BTreeMap<u64, Room>);

impl Seasons {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A finished game, as its two rooms take it.
pub(crate) struct Played {
    pub teams: [Team; 2],
    /// The first team won; None for a tie.
    pub won: Option<bool>,
    /// The first team's chance before kickoff.
    pub chance: f64,
    /// The first team's margin, when the score is a real one.
    pub margin: Option<i32>,
    /// A title game or a playoff round.
    pub big: bool,
}

/// Each side's share of its side of the ball's snaps, by player.
pub(crate) type Shares = [HashMap<u32, f64>; 2];

/// The snap shares of a game on the engine: his snaps over the most any
/// teammate played on his side of the ball, the better of the two sides for
/// a man who plays both.
pub(crate) fn shares(r: &GameResult) -> Shares {
    std::array::from_fn(|s| {
        let lines = &r.stats.players[s];
        let top = |f: fn(&crate::game::stats::StatLine) -> u32| lines.values().map(f).max().unwrap_or(0).max(1) as f64;
        let (off, def) = (top(|l| l.snaps_off), top(|l| l.snaps_def));
        lines.iter().map(|(&id, l)| (id, (l.snaps_off as f64 / off).max(l.snaps_def as f64 / def))).collect()
    })
}

/// What a game feels like to a side, about -1.5 to 1.5.
fn game_feel(won: Option<bool>, chance: f64, margin: Option<i32>) -> f64 {
    let (sign, got) = match won {
        Some(true) => (1.0, 1.0),
        Some(false) => (-1.0, 0.0),
        None => (0.0, 0.5),
    };
    let rout = margin.map_or(0.0, |m| {
        ((m.abs() as f64 - ROUT_POINTS.0) / (ROUT_POINTS.1 - ROUT_POINTS.0)).clamp(0.0, 1.0) * ROUT * sign
    });
    RESULT * sign + HOPES * (got - chance) + rout
}

/// Fall camp has read the moods: the season to come starts from there.
/// `last` is last season's record as the read took it (-1 to 1), `taken`
/// the room's mood it read, `mood` the room's mood it left.
pub(crate) fn camp(
    w: &mut World,
    team: Team,
    last: f64,
    (taken, mood): (f32, f32),
    roster: &[usize],
    roles: &HashMap<usize, PlayingTime>,
) {
    let mut men: Vec<Man> = roster
        .iter()
        .filter_map(|&i| {
            let role = *roles.get(&i)?;
            let p = &w.people[i].player;
            (!p.position.is_specialist() && follows(role)).then_some(Man { id: p.id, base: role, now: role, turn: 0 })
        })
        .collect();
    men.sort_unstable_by_key(|m| m.id);
    let room = Room { feel: (last / LIVE) as f32, level: mood, taken, men, ..Default::default() };
    w.folk.season.0.insert(team.key(), room);
}

/// A high school's camp: a new season with nothing behind it.
pub(crate) fn school_camp(w: &mut World, h: usize) {
    w.folk.season.0.remove(&Team::High(h).key());
}

/// A role his snaps can change: a redshirt and a practice squad man know
/// they aren't playing.
fn follows(r: PlayingTime) -> bool {
    matches!(r, PlayingTime::Starter | PlayingTime::Rotation | PlayingTime::Backup)
}

/// A game is over: both rooms feel it, and each man sees where he stands.
pub(crate) fn played(w: &mut World, g: &Played, shares: Option<&Shares>) {
    for side in 0..2 {
        let (won, chance, margin) =
            if side == 0 { (g.won, g.chance, g.margin) } else { (g.won.map(|x| !x), 1.0 - g.chance, g.margin) };
        let x = game_feel(won, chance, margin) as f32;
        let rate = if g.big { BIG_GAME } else { GAME };
        let team = g.teams[side];
        let mut room = take(w, team);
        // A loss the team wasn't over yet was with it in this game; the
        // season itself goes on from where it stood without it.
        let stood = room.feel + room.sting;
        let to = (stood + rate * (x - stood)).clamp(-1.0, 1.0);
        let over = over_in(w, team).filter(|_| won == Some(false));
        room.sting = if over.is_some() { sizes::LOSS_WEIGHS as f32 } else { 0.0 };
        let to = to - room.sting;
        room.over = over.map(|days| w.today.add(days));
        room.before.push((w.today, stood));
        if room.before.len() > 3 {
            room.before.remove(0);
        }
        room.games = room.games.saturating_add(1);
        let roster = team.roster(w);
        if let Some(s) = shares {
            places(w, team, &mut room, &roster, &s[side]);
        }
        settle(w, team, &mut room, &roster, to, 1.0);
        w.folk.season.0.insert(team.key(), room);
    }
}

/// The days until your team is over a loss, by your Leadership; None for a
/// team another man leads.
fn over_in(w: &World, team: Team) -> Option<i32> {
    let ten = head(w, team).and_then(|c| w.coaches[c].ten())?;
    Some(sizes::days_over_a_loss(ten.leadership).round() as i32)
}

/// Every day: the teams that are over their last loss.
pub(crate) fn over_it(w: &mut World, d: Date) {
    let done: Vec<u64> =
        w.folk.season.0.iter().filter(|(_, r)| r.over.is_some_and(|x| x <= d)).map(|(&k, _)| k).collect();
    for k in done {
        let team = team_of(k);
        let mut room = take(w, team);
        let to = room.feel + std::mem::take(&mut room.sting);
        room.over = None;
        let roster = team.roster(w);
        settle(w, team, &mut room, &roster, to, 1.0);
        w.folk.season.0.insert(k, room);
    }
}

/// The first of the month: where the games are over, the season fades, good
/// and bad alike, and so does what stories left on the room.
pub(crate) fn month(w: &mut World, d: Date) {
    if d.day() != 1 {
        return;
    }
    let quiet: Vec<u64> = w
        .folk
        .season
        .0
        .iter()
        .filter(|(_, r)| r.before.last().is_some_and(|x| x.0.days_to(d) >= QUIET_DAYS))
        .map(|(&k, _)| k)
        .collect();
    for k in quiet {
        let team = team_of(k);
        let mut room = take(w, team);
        let to = if room.feel.abs() < 0.02 { 0.0 } else { room.feel * MONTH };
        if to != 0.0 || room.feel != 0.0 {
            let roster = team.roster(w);
            settle(w, team, &mut room, &roster, to, MONTH);
        }
        w.folk.season.0.insert(k, room);
    }
}

fn team_of(key: u64) -> Team {
    let i = (key & 0xFFFF_FFFF) as usize;
    match key >> 32 {
        1 => Team::College(i),
        2 => Team::Nfl(i),
        3 => Team::High(i),
        _ => Team::Other(i),
    }
}

/// The team's season, out of the store while it moves. A team with none (a
/// save from before this lane, in mid-season) starts even, its room as it
/// stands.
fn take(w: &mut World, team: Team) -> Room {
    if let Some(r) = w.folk.season.0.get_mut(&team.key()) {
        return std::mem::take(r);
    }
    let roster = team.roster(w);
    let taken = talks::team_mood(w, team);
    let level = people::room_now(w, team, &roster, &|i| w.people[i].last_role).unwrap_or(0.0);
    Room { level, taken, ..Default::default() }
}

/// Moves the team's men from the feel they had to `to`, with what the room
/// did since they last took it in, then reads the room again. `stories` is
/// what stays of what stories put on the room.
fn settle(w: &mut World, team: Team, room: &mut Room, roster: &[usize], to: f32, stories: f32) {
    let now = talks::team_mood(w, team);
    let (feel, pull) = ((to - room.feel) as f64, (now - room.taken) as f64);
    room.feel = to;
    room.taken = now;
    let coach = head(w, team).map_or(u32::MAX, |c| c as u32);
    for &i in roster {
        let p = &mut w.people[i];
        let s = people::steps(p);
        p.mood = (p.mood as f64 + LIVE * s.win * feel + s.room * pull).clamp(-1.0, 1.0) as f32;
        if p.trust_in == coach && coach != u32::MAX {
            // A loyal man's faith in his coach moves less with the results.
            let loyal = p.player.personality.traits.z(Trait::Loyalty);
            let step = TRUST * (1.0 - 0.2 * loyal).clamp(0.4, 1.6);
            p.trust = (p.trust as f64 + step * feel).clamp(0.0, 1.0) as f32;
        }
        why(p, LIVE * s.win * to as f64);
    }
    read_again(w, team, room, roster, now, stories);
}

/// The room named its captains: its mood is read again with the men who
/// hold it now, and its men take that in with the next game.
pub(crate) fn reread(w: &mut World, team: Team) {
    let mut room = take(w, team);
    let roster = team.roster(w);
    let now = talks::team_mood(w, team);
    read_again(w, team, &mut room, &roster, now, 1.0);
    w.folk.season.0.insert(team.key(), room);
}

/// The room's mood from its men's moods, over what stories put on it
/// (`stories` of it stays). `now` is the mood it had.
fn read_again(w: &mut World, team: Team, room: &mut Room, roster: &[usize], now: f32, stories: f32) {
    let men = &room.men;
    let role = |i: usize| {
        let p = &w.people[i];
        men.binary_search_by_key(&p.player.id, |m| m.id).map(|k| men[k].now).ok().or(match team {
            Team::College(_) => p.last_role,
            _ => None,
        })
    };
    if let Some(level) = people::room_now(w, team, roster, &role) {
        let left = (now - room.level) * stories;
        room.level = level;
        let mood = (level + left).clamp(-1.0, 1.0);
        match team {
            Team::College(k) => w.programs[k].team_mood = mood,
            Team::Nfl(t) => w.clubs[t].team_mood = mood,
            _ => {}
        }
    }
}

/// The head coach a team's players answer to.
fn head(w: &World, team: Team) -> Option<usize> {
    match team {
        Team::College(k) => w.programs[k].head_coach,
        Team::Nfl(t) => w.nfl[t].head_coach,
        Team::High(h) => w.high_schools[h].coach,
        Team::Other(_) => None,
    }
}

/// The main reason behind a mood the season has moved, by the camp read's
/// own lines: unhappy, it is the losing unless something else already was;
/// happy, the winning; in between he is settled. A worry the season has no
/// say in (money, home, the room, his coach) stays his.
fn why(p: &mut crate::world::Person, season: f64) {
    let was = Why::from_u8(p.mood_why);
    let now = match was {
        Why::Money | Why::Life | Why::Room | Why::Coach => was,
        Why::Role if p.mood < -0.15 => was,
        Why::HappyRole if p.mood > 0.15 => was,
        _ if p.mood < -0.15 && season < -0.05 => Why::Losing,
        _ if p.mood > 0.15 && season > 0.05 => Why::Winning,
        _ => Why::Settled,
    };
    p.mood_why = now as u8;
}

/// He could have played and didn't: not hurt, not suspended, not left off
/// by a rule, not held back with nothing left to play for. A game he missed
/// for one of those says nothing.
pub(crate) fn could_play(w: &World, team: Team, i: usize) -> bool {
    let p = &w.people[i];
    let id = p.player.id;
    if super::rules::sitting(w, id, w.today) {
        return false;
    }
    match team {
        Team::Nfl(t) => {
            p.pro
                .as_ref()
                .is_some_and(|c| c.status == crate::world::pro::Status::Roster && c.out_weeks == 0 && c.out_days == 0)
                && !crate::world::rest::held_back(w, t, id)
        }
        Team::College(_) => {
            p.stage == Stage::College
                && !w.training.hurt_out(id, w.today)
                && !w.college.as_ref().is_some_and(|cs| cs.out.contains_key(&id))
        }
        _ => false,
    }
}

/// The role a game showed him, from the one he sees himself in: a job is
/// held a little under the share that wins it, so a rotation near the line
/// doesn't flip every week.
fn shown(now: PlayingTime, share: f64) -> PlayingTime {
    use PlayingTime::*;
    if share >= START || now == Starter && share >= LOST {
        Starter
    } else if share >= ROTATE || now != Backup && share >= OUT {
        Rotation
    } else {
        Backup
    }
}

/// Each man's place after a game, and what a changed one does to him.
fn places(w: &mut World, team: Team, room: &mut Room, roster: &[usize], shares: &HashMap<u32, f64>) {
    let mut men: Vec<Man> = Vec::with_capacity(roster.len());
    let mut moved: Vec<(usize, Man, PlayingTime)> = Vec::new();
    for &i in roster {
        let p = &w.people[i];
        let id = p.player.id;
        if p.player.position.is_specialist() {
            continue;
        }
        let known = room.men.binary_search_by_key(&id, |m| m.id).ok().map(|k| room.men[k]);
        // A redshirt or a practice squad man has no place to lose.
        if known.is_none() && team_role(p, team).is_some_and(|r| !follows(r)) {
            continue;
        }
        let out = !could_play(w, team, i);
        let share = shares.get(&id).copied().unwrap_or(0.0);
        let Some(mut m) = known else {
            // New here since camp: his first game is where he starts from.
            if !out {
                let now = shown(PlayingTime::Backup, share);
                men.push(Man { id, base: now, now, turn: 0 });
            }
            continue;
        };
        if !out {
            let to = shown(m.now, share);
            let step = people::role_value(to) - people::role_value(m.now);
            let way = if step > 0.0 { 1 } else { -1 };
            m.turn = if step == 0.0 {
                0
            } else if m.turn * way > 0 {
                m.turn + way
            } else {
                way
            };
            if m.turn.abs() >= HOLDS {
                let was = m;
                m.now = to;
                m.turn = 0;
                if room.games <= SETTLED {
                    m.base = to;
                }
                moved.push((i, was, to));
            }
        }
        men.push(m);
    }
    men.sort_unstable_by_key(|m| m.id);
    room.men = men;
    let real = room.games > SETTLED;
    for (i, was, to) in moved {
        role_changed(w, team, i, was, to, real);
    }
}

/// His role as the staff filed it, for a man the games haven't placed.
fn team_role(p: &crate::world::Person, team: Team) -> Option<PlayingTime> {
    match team {
        Team::College(_) => p.last_role,
        _ => p
            .pro
            .as_ref()
            .filter(|c| c.status == crate::world::pro::Status::PracticeSquad)
            .map(|_| PlayingTime::PracticeSquad),
    }
}

/// His place changed and he has seen it twice: his mood moves by what the
/// camp read makes of the step, and a job lost under the one his season
/// started from costs his head coach some of his trust. A man who filled in
/// and goes back to the bench gives back what the chance gave him and holds
/// nothing against anyone. `real`: the season is past its first games, so
/// this is a job won or lost, not camp's guess corrected.
fn role_changed(w: &mut World, team: Team, i: usize, was: Man, to: PlayingTime, real: bool) {
    let coach = head(w, team);
    let p = &w.people[i];
    let id = p.player.id;
    let ease = people::role_ease(bonds::close(w, id, coach) as f64);
    let care = people::role_care(p);
    let [base, from, now] = [was.base, was.now, to].map(people::role_value);
    // Under his season's starting role a smaller one hurts, eased by a coach
    // he is close to; above it he has gained.
    let part = |v: f64| (v - base) * if v < base { ease } else { 1.0 };
    let mut by = (people::steps(p).role * care * (part(now) - part(from))) as f32;
    let lost = real && now < from && now < base;
    let yours = Team::seat(w) == Some(team);
    if lost && yours {
        // What a benching you made or a story told has already cost him.
        let today = w.today;
        let felt: i32 = w.folk.moods.iter().find(|x| x.0 == id).map_or(0, |x| {
            x.1.iter()
                .filter(|n| n.1 == Reason::Benched as u8 && n.2 < 0 && n.0.days_to(today) <= SAME_BENCHING)
                .map(|n| n.2 as i32)
                .sum()
        });
        by = (by - felt as f32 / 100.0).min(0.0);
    }
    let gained = real && now > from && now > base;
    if yours && (lost || gained) {
        talks::mood_event(w, id, if lost { Reason::Benched } else { Reason::JobWon }, by);
    } else {
        let p = &mut w.people[i];
        p.mood = (p.mood + by).clamp(-1.0, 1.0);
    }
    let p = &mut w.people[i];
    if real && coach.is_some_and(|c| p.trust_in == c as u32) {
        let cost = |v: f64| people::ROLE_TRUST * care * part(v).min(0.0);
        p.trust = (p.trust as f64 + cost(now) - cost(from)).clamp(0.0, 1.0) as f32;
    }
    if lost && p.mood < -0.15 {
        p.mood_why = Why::Role as u8;
    } else if gained && p.mood > 0.15 {
        p.mood_why = Why::HappyRole as u8;
    }
}

/// A long injury (four weeks or more), hard on him and harder when it ends
/// his season.
pub(crate) fn hurt(w: &mut World, id: u32, days: i32) {
    let Some(i) = super::person(w, id) else { return };
    let p = &w.people[i];
    let pro = p.stage == Stage::Pro;
    let (y, m, _) = w.today.parts();
    let end = if m < 3 {
        Date::ymd(y, m, 1)
    } else if pro {
        Date::ymd(y + 1, 1, 8)
    } else {
        Date::ymd(y, 12, 1)
    };
    let over = w.today.add(days) >= end;
    let by = (if over { SEASON_OVER } else { HURT }) * (1.0 + 0.05 * (10.0 - p.bg.stability as f32)).clamp(0.6, 1.5);
    if Team::seat(w).is_some_and(|t| t.roster(w).contains(&i)) {
        talks::mood_event(w, id, if over { Reason::SeasonOver } else { Reason::LongInjury }, by);
    } else {
        let p = &mut w.people[i];
        p.mood = (p.mood + by).clamp(-1.0, 1.0);
    }
}

/// The team a player's season is with.
fn his_team(p: &crate::world::Person) -> Option<Team> {
    match p.stage {
        Stage::College => p.college.map(Team::College),
        Stage::Pro => p.pro.as_ref().and_then(|c| c.team).map(Team::Nfl),
        Stage::HighSchool => Some(Team::High(p.hs)),
        _ => None,
    }
}

/// What the season has put into his mood: the day of its last game and the
/// size, None before a game is played.
pub fn part(w: &World, i: usize) -> Option<(Date, f32)> {
    let p = &w.people[i];
    let room = w.folk.season.0.get(&his_team(p)?.key())?;
    let day = room.before.last()?.0;
    Some((day, (LIVE * people::steps(p).win) as f32 * room.feel))
}

/// What the season moved his mood by in the last `days` days.
pub fn moved(w: &World, i: usize, days: i32) -> f32 {
    let p = &w.people[i];
    let Some(room) = his_team(p).and_then(|t| w.folk.season.0.get(&t.key())) else { return 0.0 };
    let from = room.before.iter().find(|x| x.0.days_to(w.today) <= days);
    from.map_or(0.0, |x| (LIVE * people::steps(p).win) as f32 * (room.feel - x.1))
}

/// How a team's season feels to its players, -1 to 1 (0 with no season
/// kept).
pub fn feel(w: &World, team: Team) -> f32 {
    w.folk.season.0.get(&team.key()).map_or(0.0, |r| r.feel)
}

/// What the season has done to a team's room, for its screens; None while
/// it has done little.
pub fn room_why(w: &World, team: Team) -> Option<&'static str> {
    let r = w.folk.season.0.get(&team.key()).filter(|r| r.games > 0)?;
    match r.feel {
        x if x > 0.25 => Some("the season has lifted it"),
        x if x < -0.25 => Some("the season has worn on it"),
        _ => None,
    }
}

/// The role his season started from and the one his games show him now
/// (`mood_check`); None while no game has placed him.
pub fn place(w: &World, i: usize) -> Option<(PlayingTime, PlayingTime)> {
    let p = &w.people[i];
    let room = w.folk.season.0.get(&his_team(p)?.key())?;
    let k = room.men.binary_search_by_key(&p.player.id, |m| m.id).ok()?;
    Some((room.men[k].base, room.men[k].now))
}
