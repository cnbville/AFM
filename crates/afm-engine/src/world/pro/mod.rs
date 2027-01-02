//! Section 5: the living NFL (topic 1) and team management. Every pro is a
//! person who came up through high school and college: drafted and
//! undrafted players join a team and stay people, with a contract, a
//! roster spot, snaps, development, cuts, free agency and retirement. At
//! the start of history the league is filled with generated veterans spread
//! like a real roster; the world's own classes replace them.
//!
//! Each team's depth chart is mirrored into `World::nfl` (the league's
//! `Member` lists, each carrying the person's index), so the strength,
//! need and draft logic read real players.

pub mod asks;
pub mod bargain;
pub mod camp_jobs;
pub mod cfl;
pub mod climb;
pub mod games;
pub mod handshake;
pub mod honors;
pub mod journey;
pub mod kicks;
pub mod late;
pub mod leagues;
pub mod market;
pub mod money;
pub mod office;
pub mod other;
pub mod owners;
pub(crate) mod passed_over;
pub mod passers;
pub mod pay;
pub mod pay_cut;
pub mod pick_place;
pub mod playoff_pay;
pub mod price;
pub mod release;
pub mod reopen;
pub mod role;
pub mod roles;
pub mod scout_year;
pub mod scouts;
pub mod squad;
pub mod trades;

use super::folk::roster_call::LevelMarks;
use super::season::{key_normal, key_uniform};
use super::{Person, PersonCal, Stage, World};
use crate::calendar::{Date, Event, Kind, Level as CalLevel, Loudness};
use crate::league::{Member, depth_slots};
use crate::player::{Level, PlayingTime, ProspectOptions, generate_prospect};
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::{Rng, clamp, round_half_up};
use crate::same::Same;
use std::cell::Cell;

/// Where a pro is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Status {
    /// On a team's roster: the offseason roster, then the 53.
    Roster,
    PracticeSquad,
    /// Injured reserve (or the physically unable to perform list).
    Reserve,
    /// Unsigned: the street pool.
    FreeAgent,
    /// Playing in another league (index into `leagues`).
    Other(u8),
}

/// One pro season: where he played, how much and what he earned.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ProSeason {
    pub year: i32,
    pub team: Option<usize>,
    /// Games dressed and games started.
    pub games: u32,
    pub starts: u32,
    /// Offensive, defensive and special teams snaps.
    pub snaps: [u32; 3],
    /// The average strength (in standard deviations) of the teams he took
    /// his snaps against (topic 1.1: how hard the snaps were).
    pub opp: f64,
    /// Weeks on a practice squad and on injured reserve.
    pub ps_weeks: u32,
    pub ir_weeks: u32,
    /// Regular-season weeks on full pay status: on the roster (active or
    /// inactive) or on reserve, as the CBA counts an accrued season.
    #[serde(default)]
    pub full_pay_weeks: u32,
    /// Cash paid this league year, the playoffs' included.
    pub pay: f64,
    /// The league's playoff money inside `pay` (`playoff_pay`).
    #[serde(default, skip_serializing_if = "no_money")]
    pub postseason: f32,
    pub pro_bowl: bool,
    /// 1 first team, 2 second team.
    pub all_pro: u8,
    #[serde(deserialize_with = "crate::save::leaked")]
    pub awards: Vec<&'static str>,
    /// Game-day elevations from the practice squad (2020 on).
    pub elevations: u32,
    /// His statistics (filled by the engine games): the regular season's,
    /// as real season lines, records and career totals are.
    pub stats: crate::game::stats::StatLine,
    /// His playoff games, kept apart (minor bug 93: they were added to the
    /// season line, so a Super Bowl team's passer threw for 21 games).
    /// Boxed, since most seasons have none (memory diet item 3: a line is
    /// 630 bytes); written and read as the line itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playoffs: Option<Box<crate::game::stats::StatLine>>,
    /// Playoff games started (the playoff line keeps games, not starts).
    #[serde(default)]
    pub playoff_starts: u32,
    /// Regular-season games he started as he saw them:
    /// on for half the most snaps on his side (`games::field_start`).
    /// `starts` are the club's listed starters, whoever lined up. None
    /// for a row from before, which never counted them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_starts: Option<u32>,
}

fn no_money(x: &f32) -> bool {
    *x == 0.0
}

impl ProSeason {
    /// Offensive and defensive snaps, playoffs included (game experience).
    pub fn snaps_all(&self) -> u32 {
        self.snaps[0] + self.snaps[1] + self.playoffs.as_ref().map_or(0, |p| p.snaps_off + p.snaps_def)
    }

    /// Starts, playoffs included (who started for the team).
    pub fn starts_all(&self) -> u32 {
        self.starts + self.playoff_starts
    }

    /// Games dressed, playoffs included.
    pub fn games_all(&self) -> u32 {
        self.games + self.playoffs.as_ref().map_or(0, |p| p.games)
    }
}

/// A pro's career.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ProCareer {
    pub team: Option<usize>,
    pub status: Status,
    pub contract: Option<money::Contract>,
    /// Accrued seasons (six games on full pay status), for free agency,
    /// and credited seasons (three), for the minimum, waivers and the
    /// pension.
    pub accrued: u32,
    pub credited: u32,
    /// Draft year, round, pick and team; None for an undrafted player.
    pub draft: Option<(i32, u32, u32, usize)>,
    pub first_year: i32,
    pub seasons: Vec<ProSeason>,
    pub earnings: f64,
    /// Pay of a league year before his season has a row (a signing bonus in
    /// March): it goes on the row when there is one (`pay`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub early: Option<(i32, f64)>,
    pub agent: Option<usize>,
    /// Game sharpness, 0-1 (topic 1.2): drops while he is out of football
    /// and comes back within three games.
    pub sharpness: f64,
    /// Weeks unsigned in a row (topic 1.3).
    pub weeks_unsigned: u32,
    /// Weeks left out injured, read from `out_days` (shown on screens and
    /// read by every roster check).
    pub out_weeks: u32,
    /// Days left out injured, counted down each night (B1: day by day,
    /// as in college and high school); 0 when he can play.
    #[serde(default)]
    pub out_days: u32,
    /// On the reserve/PUP list: still hurt at the new league year, he comes
    /// back when healed without using one of the team's returns.
    pub pup: bool,
    /// Put on injured reserve before the final cutdown: out for the season,
    /// as the league's rule has it (your club's moves, minor bug 73).
    #[serde(default)]
    pub ir_out: bool,
    /// Every team he has been with, in order.
    pub teams: Vec<usize>,
    /// His entry in `World::alumni` (drafted and undrafted players).
    pub alumnus: Option<usize>,
    /// Signed a big new deal this offseason (fix list 4.5).
    pub paid: bool,
    /// A new team this year (an adjustment in camp).
    pub new_team: bool,
    /// Seasons on a practice squad (the eligibility limit).
    pub ps_seasons: u32,
    /// Times franchise or transition tagged by his current team.
    pub tags: u32,
    /// How each league team's staff sees him, set when he is graded:
    /// none until his first camp.
    pub last_grade: Option<f64>,
    /// This summer's preseason: grade points weighted by snaps, and snaps.
    pub preseason: (f64, f64),
    /// His ideal package while he is on the market (hidden; topic 5).
    pub ideal: Option<market::Ideal>,
    /// A starting job promised in his deal: (team, league year).
    pub promise: Option<(usize, i32)>,
    /// His trust in his team, 0-1 (promises kept, shopping rumors).
    pub trust: f64,
    pub hold: market::Hold,
    /// Asked for a trade.
    pub wants_out: bool,
    /// The request itself: why, the club's answer, whether it is out
    /// (`asks`). Kept a while after he takes it back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<asks::Ask>,
    /// A restricted free agent's tender until the offer sheet deadline.
    pub rfa: Option<money::Tender>,
    /// The team he last left (comp picks, waivers, loyalty).
    pub former: Option<usize>,
    /// He left it because his deal ran out, not because he was cut: only
    /// such a free agent counts toward the comp picks (real rule).
    pub expired: bool,
    /// Released and on waivers until the next claim time.
    pub on_waivers: bool,
    /// Came through the International Player Pathway.
    pub ipp: bool,
    /// Spring snaps abroad (an NFL Europe allocation), as a share of a season.
    pub spring_snaps: f64,
    /// Section 6 topic 2: grudges against teams that cut or traded him
    /// (team, strength 1-20), fading each year.
    pub grudges: Vec<(u8, u8)>,
    /// Section 6 topic 7: games left on a league suspension, and paid
    /// leave on the commissioner exempt list (weeks).
    pub suspended: u32,
    pub exempt: u32,
    /// His seasons in the other leagues (final build X7): the CFL, arena
    /// football, the spring leagues.
    #[serde(default)]
    pub other: Vec<other::OtherSeason>,
    /// His last off-field case and the league's ruling on it (live talks
    /// lane 8). It lives here and not in the market's lists, because a
    /// person's index moves when the world is compacted.
    #[serde(default)]
    pub case: Option<super::people::PastCase>,
    /// Where the season his `Person::last_role` was read from sits in time
    /// (code oddity 29, `role::write`: an NFL season at its Super Bowl,
    /// another league's at its opening day): a later write from an older
    /// season leaves it, so another league's season he sat out on its
    /// roster stands. Day 0 before.
    #[serde(default, skip_serializing_if = "unset")]
    pub role_from: crate::calendar::Date,
    /// The day he came to each club since 2027-01-02: (day, club). The
    /// clubs themselves are in `teams`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arrived: Vec<(crate::calendar::Date, u8)>,
    /// "I'll sign you help" broken (negotiation item 4): the league year it
    /// broke and the premium his next deal with your club carries (5% x
    /// his winning goal), until he signs again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help_owed: Option<(i32, f32)>,
    /// Years an academy graduate served between his draft and his rookie
    /// deal (`ncaa::active_first`): his deal's clock (the fifth-year
    /// option, rookie extensions) runs from the draft year plus these.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub served: u8,
    /// Cut at the final cutdown for this club's practice squad and on the
    /// wire: he signs with its squad if no club claims him
    /// (`market::claims`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub squad_for: Option<usize>,
    /// Termination pay he has claimed (`release`): once in a career, or
    /// twice after a small one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<release::Claim>,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

fn unset(d: &crate::calendar::Date) -> bool {
    d.0 == 0
}

impl ProCareer {
    /// He joins club `t` on day `d`.
    pub(crate) fn arrive(&mut self, t: usize, d: crate::calendar::Date) {
        self.teams.push(t);
        self.arrived.reserve_exact(1);
        self.arrived.push((d, t as u8));
    }

    pub(crate) fn new(team: Option<usize>, status: Status, year: i32) -> ProCareer {
        ProCareer {
            team,
            status,
            contract: None,
            accrued: 0,
            credited: 0,
            draft: None,
            first_year: year,
            seasons: Vec::new(),
            earnings: 0.0,
            early: None,
            agent: None,
            sharpness: 1.0,
            weeks_unsigned: 0,
            out_weeks: 0,
            out_days: 0,
            pup: false,
            ir_out: false,
            teams: team.into_iter().collect(),
            alumnus: None,
            paid: false,
            new_team: true,
            ps_seasons: 0,
            tags: 0,
            last_grade: None,
            preseason: (0.0, 0.0),
            ideal: None,
            promise: None,
            trust: 1.0,
            hold: market::Hold::None,
            wants_out: false,
            ask: None,
            rfa: None,
            former: None,
            expired: false,
            on_waivers: false,
            ipp: false,
            spring_snaps: 0.0,
            grudges: Vec::new(),
            suspended: 0,
            exempt: 0,
            other: Vec::new(),
            case: None,
            role_from: crate::calendar::Date(0),
            arrived: Vec::new(),
            help_owed: None,
            served: 0,
            squad_for: None,
            claims: Vec::new(),
        }
    }

    /// The league year his rookie deal began: his draft year, after any
    /// active duty he served first (`served`).
    pub fn deal_from(&self) -> Option<i32> {
        self.draft.map(|d| d.0 + i32::from(self.served))
    }

    /// On a team's books: the roster, practice squad or reserve lists.
    pub fn held(&self) -> bool {
        self.team.is_some() && matches!(self.status, Status::Roster | Status::PracticeSquad | Status::Reserve)
    }

    /// Out for at least `days` more days, counted down from tonight.
    pub fn hurt_for(&mut self, days: u32) {
        // A save from before keeps its weeks as days (as `heal_day` reads it).
        if self.out_days == 0 {
            self.out_days = self.out_weeks * 7;
        }
        self.out_days = self.out_days.max(days);
        self.out_weeks = self.out_days.div_ceil(7);
    }

    /// Out for exactly `days` more days (a doctor's new timeline).
    pub fn out_for(&mut self, days: u32) {
        self.out_days = days;
        self.out_weeks = days.div_ceil(7);
    }

    pub fn season_mut(&mut self, year: i32) -> &mut ProSeason {
        if self.seasons.last().is_none_or(|s| s.year != year) {
            let pay = self.early.take_if(|e| e.0 == year).map_or(0.0, |e| e.1);
            self.seasons.push(ProSeason { year, team: self.team, pay, field_starts: Some(0), ..Default::default() });
        }
        self.seasons.last_mut().unwrap()
    }
}

/// A franchise's football side beyond the league table: who it holds, its
/// depth chart and its books.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Club {
    /// Section 6: the support staff's heads, the room's mood and captains.
    pub support: super::people::Support,
    pub team_mood: f32,
    pub captains: Vec<usize>,
    /// The last season it named captains for (`folk::captain::vote_day`).
    #[serde(default)]
    pub captains_for: i32,
    /// Section 7: its personnel department and its file on each draft
    /// prospect (by player id), kept from the spring meetings to the
    /// undrafted rush, longer for a man who goes back to school.
    pub scouts: Vec<scouts::Scout>,
    pub files: std::collections::HashMap<u32, Vec<scouts::Look>>,
    /// Scouts who have left and whose looks its files still hold.
    #[serde(default)]
    pub former: Vec<scouts::Scout>,
    /// Everyone on its books: roster, practice squad and reserve lists.
    pub roster: Vec<usize>,
    /// The depth chart at each position, best first (the active roster).
    pub depth: Vec<Vec<usize>>,
    /// Dead money charged to each league year, charge by charge.
    pub dead: Vec<DeadCharge>,
    /// Unused cap carried into the next league year (2011 on).
    pub carryover: f64,
    /// The room left when a league year's regular season ended, with every
    /// charge of that year in: what carries over.
    pub unused: Option<(i32, f64)>,
    /// The systems its coordinators run (S3) and its own tape.
    pub installed: super::systems::Installed,
    pub film: crate::game::Film,
    /// Players brought back from injured reserve this season.
    pub ir_used: u32,
    /// Its general manager, owner and fans (topic 7).
    pub office: office::Office,
    /// Cash paid to players each league year (the spending floor), as it
    /// goes out (`pay`).
    pub cash: Vec<(i32, f64)>,
    /// Guaranteed salary and termination pay still owed to men it let go.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owes: Vec<pay::Owed>,
    /// Games each man (by player id) has been on its active or inactive
    /// list this season, for the playoffs' pay (`playoff_pay`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub listed: Vec<(u32, u8)>,
}

/// Why a team carries dead money.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DeadWhy {
    /// A cap casualty: released to clear room.
    CapCut,
    /// Any other release (cutdown, a roster move, a practice squad deal ending).
    Released,
    /// Guaranteed pay owed once a waived player clears waivers.
    Waived,
    /// An injury settlement for a player cut while hurt.
    Settlement,
    /// A roster deal replaced by a practice squad deal at cutdown.
    PracticeSquad,
    Retired,
    /// The bonus left with the seller of a traded player.
    Traded,
    /// Bonus spread over void years when a deal ends.
    Voided,
    /// Incentives settled after the season (can be a credit).
    Incentives,
    /// The pay a seller handed a traded player before the trade: the
    /// season's weekly checks already paid, and the offseason bonuses once
    /// the season is on (minor bug 123).
    PaidBeforeTrade,
    /// Salary a seller turned into a signing bonus and paid itself before
    /// a trade, so the buyer takes less (the trade finder's pay-down, TF12).
    PaidDown,
    /// The checks a deal had paid before a new one took its place the same
    /// year (a squad man signed to the 53).
    PaidEarlier,
    /// Termination pay for a veteran let go in season (`release`).
    Termination,
    /// What his next club has paid a man, off the guarantee this one owes
    /// him (offset language): a credit.
    Offset,
}

/// One dead-money charge, as real cap pages list them: the league year it
/// lands on, the amount and the player it is for.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct DeadCharge {
    pub year: i32,
    pub amount: f64,
    pub player: u32,
    pub why: DeadWhy,
}

/// A deal that ran out but still spreads bonus over void years: a new deal
/// that replaces it before the league year voids it can't make that bonus
/// vanish, so it lands on this year's cap at once as dead money.
pub(crate) fn settle_ended(w: &mut World, i: usize) {
    let year = w.year;
    let id = w.people[i].player.id;
    let Some(k) = w.people[i].pro.as_mut().and_then(|c| c.contract.as_mut()) else { return };
    if k.last_year() >= year {
        return;
    }
    let mut dead = 0.0;
    for y in k.years.iter_mut().filter(|y| y.year >= year) {
        dead += y.proration;
        y.proration = 0.0;
    }
    let t = k.team;
    if let Some(club) = w.clubs.get_mut(t) {
        club.add_dead(year, dead, id, DeadWhy::Voided);
    }
}

/// What a deal that ran out still spreads over later void years: it lands
/// on this year's cap on top of this year's own share when the league year
/// voids it, or when a new deal replaces it first.
pub fn void_ahead(w: &World, i: usize) -> f64 {
    let year = w.year;
    w.people[i]
        .pro
        .as_ref()
        .and_then(|c| c.contract.as_ref())
        .filter(|k| k.last_year() < year)
        .map_or(0.0, |k| k.years.iter().filter(|y| y.year > year).map(|y| y.proration).sum())
}

/// The same for a whole club: the void years still to land on this year's
/// cap at the new league year.
pub fn voids_ahead(w: &World, t: usize) -> f64 {
    if w.today >= w.dates.league_year.date {
        return 0.0;
    }
    w.clubs[t].roster.iter().map(|&i| void_ahead(w, i)).sum()
}

impl Club {
    /// The scout a look in its files names by `who`: a place in the
    /// department, or one of the men who have left (`scouts::FORMER`).
    pub fn scout(&self, who: u8) -> Option<&scouts::Scout> {
        match who.checked_sub(scouts::FORMER) {
            None => self.scouts.get(who as usize),
            Some(k) => self.former.get(k as usize),
        }
    }

    pub fn dead_in(&self, year: i32) -> f64 {
        self.dead.iter().filter(|d| d.year == year).map(|d| d.amount).sum()
    }
    pub(crate) fn add_dead(&mut self, year: i32, amount: f64, player: u32, why: DeadWhy) {
        if amount > 0.0 {
            self.dead.push(DeadCharge { year, amount, player, why });
        }
    }
    /// Room back for guaranteed pay his next club paid instead, in one line
    /// a man a year.
    pub(crate) fn credit_offset(&mut self, year: i32, amount: f64, player: u32) {
        let why = DeadWhy::Offset;
        match self.dead.iter_mut().find(|d| d.player == player && d.year == year && d.why == why) {
            Some(d) => d.amount -= amount,
            None => self.dead.push(DeadCharge { year, amount: -amount, player, why }),
        }
    }
}

// --- Rosters ------------------------------------------------------------------------

/// The people who left football are archived and the rest move up
/// (`World::compact`): every list that holds people by place follows them
/// (`map`: old place to new). Before this, a comp pick's free agent noted in
/// March pointed at someone else by the next March, so the formula awarded
/// almost no picks (trial 7 finding 7), and an owner lost his pet each
/// February.
pub(crate) fn remap_people(w: &mut World, map: &[Option<usize>]) {
    let at = |i: usize| map.get(i).copied().flatten();
    for c in w.clubs.iter_mut() {
        c.office.owner.pet = c.office.owner.pet.and_then(at);
        c.captains = c.captains.iter().filter_map(|&i| at(i)).collect();
    }
    // College captains are held by place too (bug check, build 9: they
    // pointed at other people from signing day to the next camp).
    for prog in w.programs.iter_mut() {
        prog.captains = prog.captains.iter().filter_map(|&i| at(i)).collect();
    }
    let book = &mut w.market.picks;
    book.cfa.retain_mut(|x| at(x.1).map(|i| x.1 = i).is_some());
    w.market.pending.retain_mut(|x| at(x.person).map(|i| x.person = i).is_some());
    w.market.sheets.retain_mut(|x| at(x.person).map(|i| x.person = i).is_some());
    // Off-field cases wait weeks for a ruling, across signing day (bug
    // check, build 9: a ruling landed on whoever took his place).
    w.market.cases.retain_mut(|x| at(x.person).map(|i| x.person = i).is_some());
    // The other leagues' rosters (later extras X7), and the Canadians still
    // in football (people are kept in id order).
    w.others.remap(map);
    let people = &w.people;
    w.others.nationals.retain(|id, _| people.binary_search_by_key(id, |p| p.player.id).is_ok());
}

/// Rebuilds every club's list from the people (after the yearly compaction
/// moves indices) and the mirror into the league table.
pub(crate) fn rebuild(w: &mut World) {
    let n = w.nfl.len();
    w.clubs.resize_with(n, Club::default);
    for c in w.clubs.iter_mut() {
        c.roster.clear();
    }
    for (i, p) in w.people.iter().enumerate() {
        if p.stage != Stage::Pro {
            continue;
        }
        if let Some(pro) = p.pro.as_ref()
            && pro.held()
            && let Some(t) = pro.team
        {
            w.clubs[t].roster.push(i);
        }
    }
    order_depths(w);
    mirror(w);
}

/// A team's view of a player (topic 7: each staff's own eyes): his overall
/// with a keyed misread that shrinks with the GM's judgment and the film
/// on him.
pub(crate) fn grade(w: &World, t: usize, i: usize) -> f64 {
    let p = &w.people[i];
    // A kicker's kicks count with his rating (realism audit item 18).
    let ovr = kicks::seen(w, i);
    let sd = read_doubt(w, t, i);
    ovr + sd * key_normal(w.options.seed as u64 ^ 0x6A0E ^ (t as u64) << 40, p.player.id as u64 ^ (w.year as u64) << 32)
}

/// How far team `t`'s read of player `i` can be off (one standard
/// deviation on the rating scale, `grade`'s misread): wider for a GM with a
/// weaker eye, narrower for every season of pro tape on him.
pub(crate) fn read_doubt(w: &World, t: usize, i: usize) -> f64 {
    let seasons = w.people[i].pro.as_ref().map_or(0, |c| c.seasons.len()) as f64;
    let skill = w.nfl.get(t).map_or(10.0, |x| x.draft_skill);
    crate::career::draft_board_noise(skill) * 0.6 / (1.0 + 0.4 * seasons)
}

/// How far behind an undrafted man starts in the fight for a job, in rating
/// points, because no club has seen him do it yet: thirty-two of them passed
/// on him in April, and a good August doesn't wipe that out. Without it a
/// class had 11 to 17 undrafted rookies starting right away, real 3, and the
/// drafted rounds had theirs (`docs/trials/undrafted-breakouts.md`).
/// Proposed, not confirmed.
const UNPROVEN: f64 = 5.0;
/// The parts of it a drafted man starts with, rounds one to seven (0 and 8
/// are the undrafted).
const PASSED_ON: [f64; 9] = [1.0, 0.0, 0.05, 0.15, 0.3, 0.4, 0.55, 0.8, 1.0];
/// The snaps on offense or defense that show a club all of him, and what a
/// season in the building shows by itself.
const SHOWN_SNAPS: f64 = 900.0;
const SHOWN_YEAR: f64 = 0.25;

/// The points still against a man in the depth chart (`UNPROVEN`).
fn unproven(pro: &ProCareer, year: i32) -> f64 {
    let round = pro.draft.map_or(0, |x| x.1 as usize).min(8);
    let snaps: u32 = pro.seasons.iter().map(|s| s.snaps[0] + s.snaps[1]).sum();
    let years = pro.seasons.iter().filter(|s| s.year < year).count() as f64;
    let shown = f64::from(snaps) / SHOWN_SNAPS + SHOWN_YEAR * years;
    UNPROVEN * PASSED_ON[round] * (1.0 - shown).max(0.0)
}

/// How good team `t` holds player `i` for when it names its starters: its
/// own grade, less for an old man and for one it has yet to see do it
/// (`unproven`, in an open career), more for what it drafted him to be
/// (`belief`) and for last season's starter here.
fn standing(w: &World, t: usize, i: usize, usual: &Usual) -> f64 {
    let p = &w.people[i];
    let mut v = grade(w, t, i);
    let Some(pro) = p.pro.as_ref() else { return v };
    let pos = p.player.position;
    let age = p.player.age as f64;
    // A standard career's quarterback counts as old only past his prime.
    let passer = pos == Position::QB && !w.open_development();
    let old = if passer { market::prime_end(pos) as f64 } else { 30.0 };
    if !pos.is_specialist() {
        v -= (age - old).max(0.0) * 0.6;
        if w.open_development() {
            v -= unproven(pro, w.year);
        }
    }
    if passer || w.open_development() && !pos.is_specialist() {
        v = v.max(belief(w, t, i, v, usual));
    }
    // Last season's starter here, his playoff starts counted. A club that has
    // just drafted its next quarterback in round one no longer holds the job
    // for the old one: the better man in its eyes plays.
    let started = |s: &ProSeason| s.team == Some(t) && s.starts_all() >= 8;
    let job = pro.seasons.iter().rev().take_while(|s| s.year >= w.year - 1).any(started)
        && !(passer && plans_on_quarterback(w, t) && !first_round_plan(w, t, i));
    if job && age < if passer { old + 1.0 } else { 32.0 } {
        v += if pos == Position::QB { 3.0 } else { 1.5 };
    }
    v
}

/// The points between what his club holds a man for and what he is
/// (`standing`), for the match engine, which names its starters from the
/// ratings: without them a club's depth chart said who dressed and never who
/// played. The kicking jobs go by the ratings alone.
pub(crate) fn held_for(w: &World, t: usize, i: usize) -> f64 {
    held_beside(w, t, i, &Usual::default())
}

/// [`held_for`] for many men at once: they share the league's usual starters.
pub(crate) fn held_beside(w: &World, t: usize, i: usize, usual: &Usual) -> f64 {
    let p = &w.people[i].player;
    if p.position.is_specialist() {
        return 0.0;
    }
    standing(w, t, i, usual) - p.overall()
}

/// How club `t` rates a man when it settles who starts at quarterback: by
/// what it holds him for, as its games do (`held_for`).
pub(crate) fn rated_qb(w: &World, t: usize, i: usize) -> f64 {
    w.people[i].player.overall() + held_for(w, t, i)
}

/// What clubs draft a man at a pick to be, in rating points beside
/// the league's usual starter: a top-10 pick a little better than him, the
/// 20th a point worse, and 2 points less each time the pick doubles. Real
/// quarterbacks by draft slot in their third to eighth seasons are worth 0.03,
/// 0.03, -0.01 and -0.01 expected points a dropback beside the league's for
/// picks 1-10, 11-32, 33-64 and 65-105, of the men who still play
/// (`data/real-world/qb_careers.json`). Proposed, not confirmed.
pub(crate) fn drafted_to_be(pick: f64) -> f64 {
    1.0 - 2.0 * (pick / 10.0).max(1.0).same_log2()
}

/// The league's usual starter at each position, read once a pass over the
/// clubs' men: it goes through every roster in the league.
#[derive(Default)]
pub(crate) struct Usual([Cell<Option<f64>>; POSITION_COUNT]);

impl Usual {
    fn at(&self, w: &World, pos: Position) -> f64 {
        let kept = &self.0[pos.index()];
        let v = kept.get().unwrap_or_else(|| usual_starter(w, pos));
        kept.set(Some(v));
        v
    }
}

/// The league's usual starter at a position: the middle club's last man in
/// the starting places, so its best quarterback and its third receiver.
fn usual_starter(w: &World, pos: Position) -> f64 {
    let places = depth_slots(pos).starters;
    let last = |c: &Club| {
        let men = c.roster.iter().map(|&i| &w.people[i].player).filter(|p| p.position == pos);
        let mut rated: Vec<f64> = men.map(|p| p.overall()).collect();
        rated.sort_by(|a, b| b.same_cmp(a));
        rated.get(places - 1).copied()
    };
    let mut all: Vec<f64> = w.clubs.iter().filter_map(last).collect();
    all.sort_by(f64::same_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// The last pick an open career's club holds a man for, about the end of
/// round three (Cain, 2026-12-30: "agreed"; `docs/trials/gen2-fine-tuning-2.md`).
/// Of 100 real first-rounders 7.3 never start in five years; in an open
/// career 17.6 never did without it and 10.4 with it, and what the later
/// picks play doesn't move.
pub(crate) const HELD_PICKS: u32 = 105;

/// The snaps that prove half of what a man is, first read at quarterback and
/// agreed for every position of an open career. Over real careers a
/// season of `n` dropbacks says as much about the next as `n / (n + 600)`
/// (nflverse 2006-2025), and 600 dropbacks are about 1,000 snaps.
const QB_SHOWN_SNAPS: f64 = 1000.0;

/// The share of what a club drafted a man to be that it still goes by, 0-1:
/// all of it before he plays, half after a season as its starter, a
/// third after two (`QB_SHOWN_SNAPS`). A season in the building shows some of
/// him by itself, as it does of an undrafted man (`SHOWN_YEAR`).
/// Agreed for an open career; a standard career's sizes are proposed, not
/// confirmed.
pub(crate) fn trust(w: &World, i: usize) -> f64 {
    let Some(c) = w.people[i].pro.as_ref() else { return 0.0 };
    let passer = w.people[i].player.position == Position::QB;
    let snaps: u32 = c.seasons.iter().map(|s| s.snaps[0] + if passer { 0 } else { s.snaps[1] }).sum();
    let years = c.seasons.iter().filter(|s| s.year < w.year).count() as f64;
    1.0 / (1.0 + f64::from(snaps) / QB_SHOWN_SNAPS + SHOWN_YEAR * years)
}

/// What club `t` holds a man it drafted for, when it rates him `now`:
/// as much of what it drafted him to be (`drafted_to_be`) as it still goes by
/// (`trust`), and what he is for the rest. Real clubs start a first-round
/// rookie who plays like a backup, 62 snaps in 100, and 72 in 100 a year
/// later, because the job is what they drafted him for and playing is how
/// they find out. In an open career they do it with every high pick
/// (`HELD_PICKS`), at any position but the specialists': a man who sits there
/// hardly grows, and four in ten first-rounders arrive under the league's
/// lowest starters. It reads the pick, the club and his snaps, never a hidden
/// number, and never the draft's own grade.
fn belief(w: &World, t: usize, i: usize, now: f64, usual: &Usual) -> f64 {
    let Some((_, _, pick, club)) = w.people[i].pro.as_ref().and_then(|c| c.draft) else { return now };
    if club != t || w.open_development() && !(1..=HELD_PICKS).contains(&pick) {
        return now;
    }
    now + trust(w, i) * (usual.at(w, w.people[i].player.position) + drafted_to_be(f64::from(pick)) - now)
}

/// The drafts a club goes by its plan at quarterback for, once it has used a
/// first-round pick on one.
const QB_PLAN_DRAFTS: i32 = 2;

/// Whether man `i` is a quarterback club `t` took in the first round of one
/// of its last [`QB_PLAN_DRAFTS`] drafts.
fn first_round_plan(w: &World, t: usize, i: usize) -> bool {
    let next = if w.today <= w.dates.draft[2].date { w.year } else { w.year + 1 };
    let p = &w.people[i];
    p.player.position == Position::QB
        && p.pro
            .as_ref()
            .and_then(|c| c.draft)
            .is_some_and(|(y, round, _, club)| club == t && round == 1 && (1..=QB_PLAN_DRAFTS).contains(&(next - y)))
}

/// Whether club `t` has its quarterback of the future already: a man it took
/// in the first round of one of the last two drafts. Real clubs with one
/// took another in rounds 1-3 in 2 of 83 drafts the year after and 4 of 77
/// the next, against 16 in 100 for any club; from the third they draft like
/// everyone else, and so do clubs that took theirs in rounds two or three
/// (nflverse, 1996-2025). An open career's draft has its own rule.
pub(crate) fn plans_on_quarterback(w: &World, t: usize) -> bool {
    !w.open_development() && w.clubs.get(t).is_some_and(|c| c.roster.iter().any(|&i| first_round_plan(w, t, i)))
}

/// Orders a team's active players at each position by its view of them:
/// last year's starter keeps the job unless clearly beaten, and staffs lean
/// from a fading veteran to the younger man (as the class model's camp).
pub(crate) fn order_depth(w: &mut World, t: usize) {
    order_beside(w, t, &Usual::default());
}

/// [`order_depth`] for every club.
fn order_depths(w: &mut World) {
    let usual = Usual::default();
    for t in 0..w.clubs.len() {
        order_beside(w, t, &usual);
    }
}

fn order_beside(w: &mut World, t: usize, usual: &Usual) {
    let mut depth: Vec<Vec<(usize, f64)>> = vec![Vec::new(); POSITION_COUNT];
    let trial = super::rest::trial(w, t);
    let job = super::qb_job::holder(w, super::stories::TeamKey::Nfl(t as u16));
    for &i in &w.clubs[t].roster {
        let p = &w.people[i];
        let Some(pro) = p.pro.as_ref() else { continue };
        if pro.status != Status::Roster {
            continue;
        }
        let pos = p.player.position;
        let mut v = standing(w, t, i, usual);
        if pro.out_weeks > 0 || pro.hold == market::Hold::Out {
            v -= 50.0;
        }
        // Out of the race, the young quarterback has the job (`world::rest`).
        if trial == Some(p.player.id) {
            v += 40.0;
        }
        // The man who took the job after a benching (`world::qb_job`).
        if job == Some(p.player.id) {
            v += 80.0;
        }
        // 3.12 the owner's pet keeps his job.
        if w.clubs[t].office.owner.pet == Some(i) {
            v += 4.0;
        }
        depth[pos.index()].push((i, v));
    }
    // A starter back from injury whose place the other man kept
    // (`world::fill_in`).
    for (out, man) in super::fill_in::behind(w, super::stories::TeamKey::Nfl(t as u16)) {
        let at = |id: u32| {
            let find = |v: &Vec<(usize, f64)>| v.iter().position(|x| w.people[x.0].player.id == id);
            depth.iter().enumerate().find_map(|(p, v)| find(v).map(|k| (p, k)))
        };
        if let (Some(o), Some(m)) = (at(out), at(man))
            && o.0 == m.0
        {
            depth[o.0][o.1].1 = depth[o.0][o.1].1.min(depth[m.0][m.1].1 - 0.01);
        }
    }
    let club = &mut w.clubs[t];
    club.depth = depth
        .into_iter()
        .map(|mut v| {
            v.sort_by(|a, b| b.1.same_cmp(&a.1));
            v.into_iter().map(|x| x.0).collect()
        })
        .collect();
}

/// The league table's depth charts from the people: each active player
/// with his rating and age, the practice squad below them.
pub(crate) fn mirror(w: &mut World) {
    for t in 0..w.nfl.len().min(w.clubs.len()) {
        mirror_club(w, t);
    }
}

/// A man signed today goes on his club's depth chart at once, and the
/// league table's copy of it with him, so the club's next call (the next
/// free agent, the next street signing, its draft need) sees him, as a real
/// front office knows whom it has just signed.
pub(crate) fn seat_signing(w: &mut World, t: usize) {
    if t < w.clubs.len() {
        order_depth(w, t);
        if t < w.nfl.len() {
            mirror_club(w, t);
        }
    }
}

/// [`mirror`] for one club.
fn mirror_club(w: &mut World, t: usize) {
    {
        let mut lists: [Vec<Member>; POSITION_COUNT] = Default::default();
        for pos in Position::ALL {
            let k = pos.index();
            let slots = depth_slots(pos);
            for (slot, &i) in w.clubs[t].depth.get(k).map_or(&[][..], |v| v.as_slice()).iter().enumerate() {
                let rating = kicks::seen(w, i);
                let p = &w.people[i].player;
                let role = if slot < slots.starters {
                    PlayingTime::Starter
                } else if slot < slots.starters + slots.rotation {
                    PlayingTime::Rotation
                } else {
                    PlayingTime::Backup
                };
                lists[k].push(Member { rating, age: p.age, id: Some(i as u32), role: Some(role), depth: None });
            }
        }
        for &i in &w.clubs[t].roster {
            let p = &w.people[i];
            if p.pro.as_ref().is_some_and(|c| c.status == Status::PracticeSquad) {
                let k = p.player.position.index();
                lists[k].push(Member {
                    rating: kicks::seen(w, i),
                    age: p.player.age,
                    id: Some(i as u32),
                    role: Some(PlayingTime::PracticeSquad),
                    depth: None,
                });
            }
        }
        w.nfl[t].depth = lists;
    }
}

/// Players a team holds with a status.
pub(crate) fn count(w: &World, t: usize, status: Status) -> usize {
    w.clubs[t].roster.iter().filter(|&&i| w.people[i].pro.as_ref().is_some_and(|c| c.status == status)).count()
}

/// The roster limit today: the offseason limit until cutdown day, then the
/// regular-season roster through the Super Bowl.
pub(crate) fn roster_limit(w: &World, d: Date) -> usize {
    let y = &w.dates;
    if d >= y.cutdown.date || d < y.league_year.date {
        w.rules.nfl_roster as usize
    } else {
        w.rules.nfl_offseason as usize
    }
}

// --- Money on the books -----------------------------------------------------------------

/// A team's cap charges in a league year: every contract it holds and its dead money.
/// A deal that runs out the year before still owes its void-year bonus: it
/// lands on this year's cap when the league year opens (real, and what
/// `market::open_league_year` charges), so the books count it from now.
/// Without it a club planned its February cuts on books $50-80M lighter
/// than the ones it opened March with.
pub fn payroll(w: &World, t: usize, year: i32) -> f64 {
    payroll_after(w, t, year, &[], &[])
}

/// A team's cap charges in a league year with the players `out` (people
/// indices) gone and contracts with the cap hits `inn` come in, read on the
/// same rule of 51 as `payroll` (the trade screen's books, NFL-003: while
/// only the 51 biggest count, a man who comes in may push another off the
/// count, so the room after a trade isn't the room less his hit). The dead
/// money a trade leaves is the caller's.
pub fn payroll_after(w: &World, t: usize, year: i32, out: &[usize], inn: &[f64]) -> f64 {
    // The offseason rule of 51 (real): until the first game only a team's
    // 51 biggest cap hits count. A stack buffer: this runs for every offer.
    let top51 = only_51_count(w, year);
    let mut buf = [0.0f64; 160];
    let mut n = 0;
    let mut all = 0.0;
    let mut voided = 0.0;
    for &hit in inn {
        all += hit;
        if n < buf.len() {
            buf[n] = hit;
            n += 1;
        }
    }
    for &i in &w.clubs[t].roster {
        if out.contains(&i) {
            continue;
        }
        if let Some(c) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref())
            && c.team == t
        {
            let last = c.last_year();
            if last < year {
                if last + 1 == year {
                    voided += c.years.iter().filter(|x| x.year >= year).map(|x| x.proration).sum::<f64>();
                }
                continue;
            }
            let hit = c.cap_hit(year);
            all += hit;
            if n < buf.len() {
                buf[n] = hit;
                n += 1;
            }
        }
    }
    let held = if top51 && n > TOP_51 {
        let hits = &mut buf[..n];
        hits.select_nth_unstable_by(TOP_51 - 1, |a, b| b.same_cmp(a));
        hits[..TOP_51].iter().sum()
    } else {
        all
    };
    held + voided + w.clubs[t].dead_in(year)
}

/// The offseason rule of 51.
const TOP_51: usize = 51;

/// How many of the 51 places that count in an offseason a club has nobody
/// under contract for in a league year.
pub(crate) fn open_places(w: &World, t: usize, year: i32) -> usize {
    let held = w.clubs[t]
        .roster
        .iter()
        .filter(|&&i| {
            let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
            k.is_some_and(|k| k.team == t && k.last_year() >= year)
        })
        .count();
    TOP_51.saturating_sub(held)
}

/// Whether only a club's 51 biggest cap hits count on a league year's
/// books today: the offseason, until the first game (real).
fn only_51_count(w: &World, year: i32) -> bool {
    money::cap_books(year) && (year > w.year || (year == w.year && w.today < w.dates.nfl_kickoff))
}

/// The hit that takes a released man's place on a club's books this league
/// year: while only the 51 biggest count (`payroll`), the 52nd biggest
/// comes in for a man among them, and a man outside them frees nothing but
/// takes on his dead money; 0 when every contract counts. So a release
/// makes `save - hit.min(next_in(..))` of room (`market::room_made`).
pub(crate) fn next_in(w: &World, t: usize, year: i32) -> f64 {
    if !only_51_count(w, year) {
        return 0.0;
    }
    let mut hits: Vec<f64> = w.clubs[t]
        .roster
        .iter()
        .filter_map(|&i| {
            let k = w.people[i].pro.as_ref()?.contract.as_ref()?;
            (k.team == t && k.last_year() >= year).then(|| k.cap_hit(year))
        })
        .collect();
    if hits.len() <= TOP_51 {
        return 0.0;
    }
    hits.select_nth_unstable_by(TOP_51, |a, b| b.same_cmp(a));
    hits[TOP_51]
}

/// The unused room a club carries into league year `year`: this year's from
/// last season's books, and next year's only once this season's books have
/// closed (`black_monday`), since until then nobody knows what will be left.
/// This year's carryover is spent this year or carried on as part of what is
/// left; it is never next year's too. Before, `space` added it to every year,
/// so a club that brought in $60M read $60M more room next year than it had.
pub fn carried_into(w: &World, t: usize, year: i32) -> f64 {
    let c = &w.clubs[t];
    if year == w.year {
        return c.carryover;
    }
    match c.unused {
        Some((y, room)) if y == w.year && year == y + 1 => carries_over(year, room),
        _ => 0.0,
    }
}

/// What of the room left at the end of league year `year - 1` comes along:
/// all of it from 2011 (real), nothing from a year without a cap.
fn carries_over(year: i32, room: f64) -> f64 {
    if year >= 2011 && money::capped(year - 1) { room } else { 0.0 }
}

/// The cap space a team has in a league year (the carryover added). With
/// no cap, the owner's budget plays the part: about the league's average
/// payroll, more for a free-spending owner (proposed, not confirmed). In
/// the uncapped 2010 owners budgeted on the 2009 cap, the free spenders
/// over it and the thrifty under (trial 7 finding 5; proposed, not
/// confirmed: 2% of it a point of the owner's spending from 10). What the
/// club has agreed with free agents and not signed yet is spent
/// (`market::agreed`), and while only the top 51 count it keeps room for
/// what counts from the first game (`season_reserve`).
pub fn space(w: &World, t: usize, year: i32) -> f64 {
    free_room(w, t, year) - season_reserve(w, year)
}

/// The room club `t` can still spend: the league's (`cap_room`) less what it
/// has agreed to.
pub(crate) fn free_room(w: &World, t: usize, year: i32) -> f64 {
    cap_room(w, t, year) - market::agreed(w, t, year)
}

/// The room the league's rules leave a team: the cap and what it carried
/// in, less its books today. Your own moves are checked against this (the
/// league stops you only at the cap); the reserve in `space` is a staff's
/// prudence, shown to you as advice.
pub fn cap_room(w: &World, t: usize, year: i32) -> f64 {
    let cap = money::price_cap(year);
    let spend = 0.02 * (w.nfl[t].owner - 10.0);
    let room = if money::capped(year) {
        cap + carried_into(w, t, year)
    } else if money::cap_books(year) {
        money::price_cap(year - 1) * (1.0 + spend) + carried_into(w, t, year)
    } else {
        cap * (0.95 + spend)
    };
    room - payroll(w, t, year)
}

/// See `season_reserve`.
const IN_SEASON_RESERVE: f64 = 0.05;

/// What `space` holds back in a league year while only the top 51 count, for
/// what counts from the first game: the rest of the 53, the practice squad
/// and injury replacements (proposed, not confirmed: 5% of the cap).
pub fn season_reserve(w: &World, year: i32) -> f64 {
    if money::cap_books(year) && (year > w.year || (year == w.year && w.today < w.dates.nfl_kickoff)) {
        money::price_cap(year) * IN_SEASON_RESERVE
    } else {
        0.0
    }
}

// --- Joining the league ------------------------------------------------------------------

/// A generated veteran for the league at the start of history: a full
/// person (name, family, high school and college) with a player at the
/// rating and age the slot calls for.
pub(crate) fn veteran(w: &mut World, pos: Position, rating: f64, age: u32, seed: u32) -> Person {
    let mut rng = Rng::new(seed);
    let id = w.next_person;
    w.next_person += 1;
    // His home: a state by its share of the drafted players, a high school there.
    let weights: Vec<(usize, f64)> = (0..w.states.len())
        .filter(|&s| !w.states[s].schools.is_empty())
        .map(|s| (s, crate::world::state_share::of(s).pros))
        .collect();
    let state = rng.weighted(&weights);
    let schools = &w.states[state].schools;
    let hs = schools[rng.int(0, schools.len() as i32 - 1) as usize];
    let z = rng.normal(2.6, 0.4);
    let mut player = generate_prospect(
        &mut rng,
        ProspectOptions { id: Some(id), position: Some(pos), age: Some(age), talent_z: Some(z) },
    );
    // He is at or near his peak: ceilings a little above today.
    let head = clamp(27.0 - age as f64, 0.0, 5.0) + rng.range(0.0, 1.5);
    let peak = rating + head;
    let pot = crate::positions::overall_for(pos, &player.ceilings).max(1.0);
    for a in crate::attributes::Attr::ALL {
        player.ceilings.set(a, clamp(player.ceilings.get(a) * peak / pot, 20.0, crate::attributes::RATING_BOUND));
    }
    for _ in 0..3 {
        let now = player.overall().max(1.0);
        for a in crate::attributes::Attr::ALL {
            player.attributes.set(
                a,
                clamp(
                    if now > 0.0 { player.attributes.get(a).max(1.0) * rating / now } else { rating },
                    20.0,
                    player.ceilings.get(a),
                ),
            );
        }
    }
    player.original_potential = crate::positions::overall_for(pos, &player.ceilings);
    let school = &w.high_schools[hs];
    let (mut bg, structure) = super::background::generate_background(
        super::background::BackgroundSeed {
            area_money: school.area_money,
            area_safety: school.area_safety,
            school_resources: school.resources,
            aptitude: player.personality.traits.aptitude_z(),
        },
        &mut rng,
    );
    let family = super::background::generate_family(&bg, Some(structure), &mut rng);
    super::background::apply_background(&mut player, &mut bg, &family, &mut rng);
    super::people::sync_new(&mut player, &bg, &family);
    if w.open_development() {
        crate::roots::recall(&mut player, w.states[state].culture, family.bloodline, Default::default(), 0.0);
    }
    let ethnicity = super::ethnicity::player_ethnicity(state, z, super::ethnicity::Plays::At(pos), None, &mut rng);
    let year = w.year;
    // His college: an FBS program by its prestige, a few from below; one
    // that had a team in his last college season (not a college still
    // waiting to start football, SK68).
    let last_season = year - age as i32 + 21;
    let colleges: Vec<(usize, f64)> = w
        .programs
        .iter()
        .filter(|p| p.division <= super::data::Division::FCS && p.plays(last_season))
        .map(|p| (p.id, if p.division == super::data::Division::FBS { p.prestige.max(0.05) } else { 0.05 }))
        .collect();
    let college = rng.weighted(&colleges);
    Person {
        name: super::names::person_name(ethnicity, year - age as i32, &mut rng),
        ethnicity,
        player,
        rng,
        bg,
        family,
        home_state: state,
        hs,
        stage: Stage::Pro,
        college: Some(college),
        class_of: year - age as i32 + 18,
        born: crate::calendar::born::birth_date(super::born_key(w.options.seed, id), age, year),
        followers: 0,
        spotlight: 0.0,
        brand: 0.0,
        stars: 0,
        camp_stars: 0,
        never_snaps: pos != Position::LS,
        visibility: 0.0,
        sit_out: 0.0,
        hs_transfers: 0,
        hs_since: 0,
        sports: Default::default(),
        last_role: None,
        hs_lines: Vec::new(),
        reps: None,
        last_performance: crate::player::OptF64::NONE,
        on_notice: false,
        gpa_trend: 0.0,
        incident: false,
        notes: Vec::new(),
        stay_home: 0.0,
        childhood_team: None,
        cal: PersonCal::default(),
        tests: Default::default(),
        pro: None,
        mood: 0.0,
        mood_why: 0,
        trust: 0.6,
        trust_in: u32::MAX,
        looks: super::looks::Looks::new(w.options.seed, id),
        later: crate::world::stored::Stored::new(super::Later {
            college_seasons: 4,
            path: vec![college],
            ..Default::default()
        }),
    }
}

/// Fills the league at the start of history (topic 1): every team that
/// plays gets a full offseason roster of generated veterans, spread like a
/// real roster by depth slot (the class model's background league), each
/// on a contract with one to four years left, and a pool of unsigned
/// veterans waits on the street.
/// The opening league's deals are a stand-in from each man's raw rating,
/// before there is a market to read him against, so they stop where the old
/// price curve did (1.08 times the top five): the first real markets set
/// the records from there (realism audit item 4; proposed, not confirmed).
const SEED_TOP: f64 = 91.18;

pub(crate) fn fill_league(w: &mut World) {
    let year = w.year;
    let n = w.nfl.len();
    w.clubs = vec![Club::default(); n];
    let mut rng = Rng::new(w.options.seed ^ 0x5E7E_4A45);
    let mut made: Vec<(Person, Option<usize>, f64)> = Vec::new();
    for t in 0..n {
        if !super::franchise::active_in(w, t, year) {
            continue;
        }
        let talent = crate::league::talent_of(&w.nfl[t], &mut rng);
        for pos in Position::ALL {
            let slots = depth_slots(pos);
            // The 53's slots, then camp bodies to the offseason roster (about
            // a third more, proposed, not confirmed).
            let extra = (slots.roster as f64 * 0.45).round() as usize;
            for slot in 0..slots.roster + extra {
                let s = slot.min(slots.roster - 1);
                let m = crate::league::new_background(
                    &mut rng,
                    pos,
                    s,
                    talent - if slot >= slots.roster { 1.0 } else { 0.0 },
                    slot >= slots.roster,
                );
                let seed = rng.next_u32();
                let p = veteran(w, pos, m.rating, m.age.clamp(21, 38), seed);
                made.push((p, Some(t), m.rating));
            }
        }
    }
    // The street: veterans between jobs (proposed, not confirmed: about
    // five per team).
    for _ in 0..(5 * n) {
        let pos = Position::ALL[rng.int(0, Position::ALL.len() as i32 - 1) as usize];
        let rating = clamp(rng.normal(66.0, 4.0), 50.0, 78.0);
        let age = rng.int(24, 33) as u32;
        let seed = rng.next_u32();
        let p = veteran(w, pos, rating, age, seed);
        made.push((p, None, rating));
    }
    // Each team's veteran deals fit under its cap the way real payrolls do
    // (proposed, not confirmed: 86-96% of the cap in the top 51).
    let cap = money::price_cap(year);
    let mut asks: Vec<f64> = made
        .iter()
        .map(|(p, team, rating)| match team {
            Some(_) => (cap
                * money::market_share(market::top5(w, year, p.player.position), rating.min(SEED_TOP))
                * market::decline(p.player.position, p.player.age))
            .max(money::minimum(year, p.player.age.saturating_sub(22))),
            None => 0.0,
        })
        .collect();
    for t in 0..n {
        let mut mine: Vec<usize> = (0..made.len()).filter(|&k| made[k].1 == Some(t)).collect();
        if mine.is_empty() {
            continue;
        }
        mine.sort_by(|&a, &b| asks[b].same_cmp(&asks[a]));
        let top: f64 = mine.iter().take(TOP_51).map(|&k| asks[k]).sum();
        let target = cap * (0.86 + 0.10 * key_uniform(w.options.seed as u64 ^ 0xCA9F, t as u64));
        if top > target {
            let f = target / top;
            for &k in &mine {
                let floor = money::minimum(year, made[k].0.player.age.saturating_sub(22));
                asks[k] = (asks[k] * f).max(floor);
            }
        }
    }
    for ((mut p, team, rating), apy) in made.into_iter().zip(asks) {
        let age = p.player.age;
        let accrued = age.saturating_sub(22);
        let mut c = ProCareer::new(
            team,
            if team.is_some() { Status::Roster } else { Status::FreeAgent },
            year - accrued as i32,
        );
        c.accrued = accrued;
        c.credited = accrued;
        c.new_team = false;
        c.sharpness = if team.is_some() { 1.0 } else { 0.8 };
        if let Some(t) = team {
            let grade = rating;
            let years_left = 1 + (key_uniform(w.options.seed as u64 ^ 0x7E4A, p.player.id as u64) * 4.0) as u32;
            let mut terms = money::Terms::flat(years_left, apy);
            terms.bonus_share = if grade >= 76.0 { 0.25 } else { 0.05 };
            terms.limit_first_year(money::price_cap(year) * money::FIRST_YEAR_MAX);
            c.contract = Some(money::build(t, money::Kind::Veteran, year, &terms));
        }
        p.note(format!("A pro since {} (generated veteran at the start of history).", year - accrued as i32));
        p.pro = Some(Box::new(c));
        w.people.push(p);
    }
    super::staff::calls::yearly(w, true);
    for t in 0..n {
        let g = super::guide::club_guidelines(w, t);
        let new = super::systems::Installed::default();
        let inst = super::systems::nfl_install(w, new, installers(w, t, &new), &g);
        w.clubs[t].installed = inst;
    }
    office::staff_offices(w);
    market::staff_agents(w);
    rebuild(w);
    market::set_ladders(w);
    for i in 0..w.people.len() {
        if w.people[i].stage == Stage::Pro {
            market::sign_agent(w, i);
        }
    }
}

/// A drafted player joins his team on his rookie deal.
pub(crate) fn join_drafted(w: &mut World, i: usize, t: usize, year: i32, pick: u32, round: u32) {
    let terms = money::rookie_terms(year, pick, round);
    let mut c = ProCareer::new(Some(t), Status::Roster, year);
    c.draft = Some((year, round, pick, t));
    c.arrived = vec![(w.today, t as u8)];
    c.contract = Some(money::build(t, money::Kind::Rookie, year, &terms));
    c.alumnus = w.recording.then(|| w.alumni.len().saturating_sub(1));
    w.people[i].pro = Some(Box::new(c));
    w.kept.note_pro(i);
    w.clubs[t].roster.push(i);
    market::sign_agent(w, i);
    // 3.12 a meddling owner's pet: his first-round quarterback.
    let owner = &w.clubs[t].office.owner;
    if round == 1 && w.people[i].player.position == Position::QB && owner.meddling > 0.6 && owner.pet.is_none() {
        w.clubs[t].office.owner.pet = Some(i);
    }
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(w, i, "drafted", &format!("round {round}, pick {pick}")));
    }
}

/// An academy graduate done with his active duty signs his rookie deal with
/// the club that drafted him and held his rights (`eligibility::Rights`),
/// at his pick's slot in this year's scale; the draft stays on his record as
/// it was. If the club is gone he is a free agent.
pub(crate) fn join_after_service(w: &mut World, i: usize, r: super::eligibility::Rights) {
    let year = w.year;
    let t = r.club as usize;
    if t < w.clubs.len() && super::franchise::active_in(w, t, year) {
        join_drafted(w, i, t, year, u32::from(r.pick), u32::from(r.round));
        let c = w.people[i].pro.as_mut().unwrap();
        c.draft = Some((i32::from(r.year), u32::from(r.round), u32::from(r.pick), t));
        c.served = (year - i32::from(r.year)).clamp(0, 255) as u8;
    } else {
        join_street(w, i);
    }
}

/// A man coming to the league with no club: the street pool, where the
/// market's weekly signings read him like any free agent.
pub(crate) fn join_street(w: &mut World, i: usize) {
    let year = w.year;
    w.people[i].pro = Some(Box::new(ProCareer::new(None, Status::FreeAgent, year)));
    w.kept.note_pro(i);
    market::sign_agent(w, i);
}

/// An undrafted player's team in the rush: the team where he has the
/// clearest path to the 53 (its depth at his position against his grade),
/// with some luck in who called first.
pub(crate) fn undrafted_team(w: &World, i: usize) -> usize {
    let p = &w.people[i];
    let pos = p.player.position;
    let limit = w.rules.nfl_offseason as usize;
    let all: Vec<usize> = (0..w.nfl.len()).filter(|&t| super::franchise::active_in(w, t, w.year)).collect();
    let open: Vec<usize> =
        all.iter().copied().filter(|&t| w.clubs.get(t).is_none_or(|c| c.roster.len() < limit)).collect();
    let teams = if open.is_empty() { all } else { open };
    let mut best = (teams.first().copied().unwrap_or(0), f64::MIN);
    for &t in &teams {
        let g = grade(w, t, i);
        let depth = w.nfl[t].depth[pos.index()].iter().filter(|m| m.rating >= g).count() as f64;
        let room = depth_slots(pos).roster as f64 - depth;
        let v = room + 1.5 * key_normal(w.options.seed as u64 ^ 0x0DFA, (t as u64) << 32 ^ p.player.id as u64);
        if v > best.1 {
            best = (t, v);
        }
    }
    best.0
}

/// An undrafted player signs with a team in the rush.
pub(crate) fn join_undrafted(w: &mut World, i: usize, t: usize, year: i32, terms: &money::Terms) {
    let terms = *terms;
    let mut c = ProCareer::new(Some(t), Status::Roster, year);
    c.arrived = vec![(w.today, t as u8)];
    c.contract = Some(money::build(t, money::Kind::Undrafted, year, &terms));
    c.alumnus = w.recording.then(|| w.alumni.len().saturating_sub(1));
    w.people[i].pro = Some(Box::new(c));
    w.kept.note_pro(i);
    w.clubs[t].roster.push(i);
    // The stories there about his position hear it (sanity check J3).
    crate::world::storylines::decided::joined(
        w,
        crate::world::folk::Team::Nfl(t),
        i,
        crate::world::storylines::decided::How::Undrafted,
    );
    market::sign_agent(w, i);
    // The next team in the rush sees him on its board.
    let p = &w.people[i].player;
    let m = Member { rating: p.overall(), age: p.age, id: Some(i as u32), role: None, depth: None };
    w.nfl[t].depth[p.position.index()].push(m);
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(w, i, "signed undrafted", ""));
    }
}

/// After the draft and the rush: depth charts from the people.
pub(crate) fn after_draft(w: &mut World) {
    order_depths(w);
    mirror(w);
}

/// A player moves to another team with his contract (an expansion draft
/// pick, a franchise move).
pub(crate) fn transfer(w: &mut World, i: usize, to: usize, why: &str) {
    let today = w.today;
    relocate(w, i, to, why);
    if let Some(c) = w.people[i].pro.as_mut().filter(|c| c.team == Some(to)) {
        c.arrived.reserve_exact(1);
        c.arrived.push((today, to as u8));
    }
}

/// `transfer` without a new arrival: his franchise moves and he goes with it.
fn relocate(w: &mut World, i: usize, to: usize, why: &str) {
    let Some(from) = w.people[i].pro.as_ref().and_then(|c| c.team) else { return };
    w.clubs[from].roster.retain(|&x| x != i);
    w.clubs[to].roster.push(i);
    let name = w.nfl[to].name;
    let p = &mut w.people[i];
    let c = p.pro.as_mut().unwrap();
    c.team = Some(to);
    if let Some(k) = c.contract.as_mut() {
        k.team = to;
    }
    c.teams.push(to);
    c.new_team = true;
    let age = p.row_age();
    p.note(format!("Moved to the {name} at {age} ({why})."));
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(w, i, "moved", why));
    }
}

/// A franchise moves (the Browns to Baltimore in 1996): its players,
/// contracts and books go with it.
pub(crate) fn move_club(w: &mut World, from: usize, to: usize, why: &str) {
    if w.clubs.len() <= from.max(to) {
        return;
    }
    for i in w.clubs[from].roster.clone() {
        relocate(w, i, to, why);
    }
    let dead = std::mem::take(&mut w.clubs[from].dead);
    w.clubs[to].dead.extend(dead);
    let owes = std::mem::take(&mut w.clubs[from].owes);
    w.clubs[to].owes.extend(owes);
    w.clubs[to].carryover += std::mem::take(&mut w.clubs[from].carryover);
    w.clubs[to].unused = w.clubs[from].unused.take().or(w.clubs[to].unused);
}

/// Fills a team's holes so it can field a team: at each position it signs
/// the best unsigned player there for the minimum, or, when the street has
/// nobody, a player from another league (the CFL, the Arena League, NFL
/// Europe; a generated person, as the veterans at the start of history).
/// `full` fills to the 53's depth (camp), otherwise to the starters and
/// rotation (after cutdown).
fn fill_holes(w: &mut World, d: Date, full: bool) {
    let year = w.year;
    for t in 0..w.clubs.len() {
        if !super::franchise::active_in(w, t, year) {
            continue;
        }
        for pos in Position::ALL {
            let s = depth_slots(pos);
            let need = if full { s.roster } else { s.starters + s.rotation };
            loop {
                let have = w.clubs[t]
                    .roster
                    .iter()
                    .filter(|&&i| {
                        let p = &w.people[i];
                        p.player.position == pos
                            && p.pro.as_ref().is_some_and(|c| c.status == Status::Roster && c.out_weeks == 0)
                    })
                    .count();
                if have >= need {
                    break;
                }
                let (i, price, kind) = street_or_new(w, t, pos, d);
                sign(w, i, t, d, price, 1, kind);
            }
        }
    }
}

/// The man club `t` fills a hole at a position with, his price a year and
/// the deal's kind: the best on the street it can have at his own price
/// (`late::off_the_street`), or, when the street has nobody, one from
/// another league for the minimum (see `fill_holes`).
fn street_or_new(w: &mut World, t: usize, pos: Position, d: Date) -> (usize, f64, money::Kind) {
    if let Some((i, price)) = late::off_the_street(w, t, pos, d) {
        let credited = w.people[i].pro.as_ref().map_or(0, |c| c.credited);
        let least = price <= money::minimum(w.year, credited);
        return (i, price, if least { money::Kind::Minimum } else { money::Kind::Veteran });
    }
    let year = w.year;
    let mut rng = w.rng.fork();
    let rating = clamp(rng.normal(61.0, 3.0), 52.0, 68.0);
    let age = rng.int(23, 28) as u32;
    let seed = rng.next_u32();
    let mut p = veteran(w, pos, rating, age, seed);
    let mut c = ProCareer::new(None, Status::FreeAgent, year);
    c.sharpness = 0.9;
    p.note(format!("Came to the NFL from another league at {age} (generated player)."));
    p.pro = Some(Box::new(c));
    w.people.push(p);
    (w.people.len() - 1, money::minimum(year, 0), money::Kind::Minimum)
}

/// Every team keeps its full roster and a full game-day squad, as real
/// teams do (trial 7 finding 18: a team short of bodies played most of a
/// season off the engine). Below the roster limit it signs the best
/// unsigned player at the spot it is thinnest for the minimum; at the
/// limit with too few healthy players to dress, its longest injury goes
/// to injured reserve to open the place. It pays for a signing by
/// restructuring, never by cutting someone else (a cut opens the place
/// again: three teams cut and re-signed every week in a test world). A
/// team that still can't afford the minimum plays short-handed, unless
/// it can't dress a full game-day squad (proposed, not confirmed).
fn fill_roster(w: &mut World, d: Date) -> bool {
    let year = w.year;
    let limit = roster_limit(w, d);
    let dress = w.rules.nfl_actives as usize;
    let mut changed = false;
    for t in 0..w.clubs.len() {
        if !super::franchise::active_in(w, t, year) {
            continue;
        }
        let mut signed = false;
        // Your club: your injured reserve and your free agency are yours
        // (minor bug 73); the fill only steps in when you can't dress a team.
        let mine = super::front_office::seat_head_club(w, t);
        let my_ir = mine && super::front_office::yours(w, t, super::front_office::Duty::InjuredReserve);
        let my_fa = mine && super::front_office::yours(w, t, super::front_office::Duty::FreeAgency);
        for _ in 0..limit {
            let on: Vec<usize> = w.clubs[t]
                .roster
                .iter()
                .copied()
                .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster))
                .collect();
            let out = |i: usize| w.people[i].pro.as_ref().map_or(0, |c| c.out_weeks);
            let healthy = on.iter().filter(|&&i| out(i) == 0).count();
            if on.len() >= limit {
                // The squad men it can elevate on game day dress too
                // (2020 on): a full 53 short by two still plays.
                if healthy + squad::elevation_cover(w, t) >= dress || my_ir {
                    break;
                }
                let Some(&i) = on.iter().filter(|&&i| out(i) > 0).max_by_key(|&&i| (out(i), std::cmp::Reverse(i)))
                else {
                    break;
                };
                let weeks = out(i);
                let c = w.people[i].pro.as_mut().unwrap();
                c.status = Status::Reserve;
                c.pup = false;
                // He sits the list's shortest stay, healed or not (real
                // rule, as at your club: `reserve::place`).
                c.hurt_for(7 * games::ir_minimum(year));
                changed = true;
                if mine {
                    let (nm, pos) = (w.people[i].name.clone(), w.people[i].player.position.name());
                    let why = format!(
                        "out {weeks} more week{}, and the roster needs the spot for a healthy {pos}; the list sits him at least {} games",
                        if weeks == 1 { "" } else { "s" },
                        games::ir_minimum(year)
                    );
                    super::front_office::report::club(
                        w,
                        t,
                        super::front_office::Duty::InjuredReserve,
                        Some(i),
                        format!("Put {nm} on injured reserve"),
                        why,
                        super::front_office::report::Door::to(
                            "fo_moves",
                            "Take injured reserve back, or bring him off it",
                        ),
                    );
                }
                continue;
            }
            if my_fa && healthy >= dress {
                break;
            }
            let thin = |p: Position| {
                let have = on.iter().filter(|&&i| out(i) == 0 && w.people[i].player.position == p).count();
                depth_slots(p).roster as i64 - have as i64
            };
            let pos = Position::ALL.into_iter().max_by_key(|&p| (thin(p), std::cmp::Reverse(p.index()))).unwrap();
            let (i, price, kind) = street_or_new(w, t, pos, d);
            let room = price * pay::share_left(w, d);
            if money::cap_books(year) && !super::front_office::cap_lifted(w, t) && space(w, t, year) < room {
                market::clear_room(w, t, d, false, room, false, None);
                if space(w, t, year) < room && healthy >= dress {
                    break;
                }
            }
            sign(w, i, t, d, price, 1, kind);
            signed = true;
            if mine {
                let nm = w.people[i].name.clone();
                let why = format!(
                    "{}, and your roster was thin at {}",
                    super::front_office::report::read_words(w, i),
                    pos.name()
                );
                super::front_office::report::club(
                    w,
                    t,
                    super::front_office::Duty::FreeAgency,
                    Some(i),
                    format!(
                        "Signed {nm} to a one-year deal at {}",
                        if kind == money::Kind::Minimum {
                            "the minimum".to_string()
                        } else {
                            crate::numbers::money(price)
                        }
                    ),
                    why,
                    super::front_office::report::Door::to("fo_market", "Take free agency back, or release him"),
                );
            }
        }
        changed |= signed;
    }
    changed
}

// --- The NFL year for the people ---------------------------------------------------------

/// The pro side of the NFL day (the team management side of the NFL
/// year, `docs/design/team-management.md`): re-signing talks and tags
/// before the league year, cap moves, the tampering window and the
/// market, comp picks, offer sheets, fifth-year options, trades in their
/// windows, extension talks, holdouts, camp, cutdown and waivers, the
/// weekly street in season, promises checked in week 1, the other leagues,
/// futures deals and the season's end.
/// The pros' steps of day `d` at day minute `t` (the six-part day). Office
/// hours hold the league's paperwork, the books and the camp; 11 AM the
/// day's moves on the wire; 1 PM the trade calls; 4 PM the deadlines (the
/// tags, the league year, the fifth-year options, cutdown and every day's
/// waiver claims, real 4 PM Eastern); 5 PM the free agents' agreed deals;
/// 9 PM the Hall of Fame class at NFL Honors; and the night of the Super
/// Bowl the season's end. Practice injuries come after each practice day
/// (`training::days`).
pub(crate) fn step(w: &mut World, d: Date, t: u16) {
    use super::clock::hour;
    if w.clubs.is_empty() {
        return;
    }
    let y = w.dates.clone();
    let mut changed = false;
    // Cutdown at the league's own deadline (4 PM Eastern; 6 PM in 2026).
    if d == y.cutdown.date && t == crate::calendar::zone::world_day(y.cutdown).1 {
        cutdown(w, d);
        fill_holes(w, d, false);
        fill_roster(w, d);
        changed = true;
    }
    match t {
        hour::OFFICE => {
            // Payday first: every move of the day reads what is paid.
            super::clock::timed("pro pay", || pay::day(w, d));
            if w.market.agents.is_empty() {
                market::staff_agents(w);
            }
            super::clock::timed("pro leagues", || leagues::day(w, d));
            handshake::day(w, d);
            // The books closed in January: from the day after the Super Bowl each
            // club knows the room it carries into the new league year.
            if d == y.start {
                set_carryover(w);
            }
            if d == y.tag_window_open {
                // The year's markets (after the real years, moved by last
                // year's deals), then its pay ladders: the veterans by
                // position after last season.
                market::set_shares(w);
                kicks::fill_rates(w);
                market::set_ladders(w);
                // Cap cuts and restructures start right after the season, so teams
                // can talk with their own free agents (real: February into March).
                set_carryover(w);
                market::cap_moves(w, d, true);
                market::resign_talks(w, d, false);
                changed = true;
            }
            if d == y.league_year.date.add(-1) {
                set_carryover(w);
                market::cap_moves(w, d, true);
                changed = true;
            }
            if d == y.comp_picks {
                trades::award_comp_picks(w, d);
            }
            if d == y.june_1
                || d == y.tag_long_term_deadline.date
                || d == y.veterans_report.add(-1)
                || d == y.nfl_kickoff.add(-3)
            {
                market::extension_talks(w, d, d != y.june_1);
                changed = true;
            }
            if d == y.veterans_report {
                market::holdouts(w, d, true);
                fill_holes(w, d, true);
                camp(w, d);
                changed = true;
            } else if d > y.veterans_report && d <= y.super_bowl && d.weekday() == crate::calendar::Weekday::Tue {
                market::holdouts(w, d, false);
            }
            // Trade requests: who asks, what his club says (`asks`).
            if d.weekday() == crate::calendar::Weekday::Tue {
                super::clock::timed("pro asks", || asks::week(w, d));
            }
            if d == y.nfl_kickoff {
                // From the first game every contract counts against the cap.
                market::cap_moves(w, d, false);
                opening_day_cap(w);
            }
            // Free agency start promises, after the club's fourth game.
            if y.nfl_weeks.get(3).is_some_and(|&g| d == g.add(2)) {
                market::check_promises(w);
            }
            // In season, each Tuesday: injured players to reserve.
            if d >= y.cutdown.date && d.weekday() == crate::calendar::Weekday::Tue && d <= y.super_bowl {
                super::clock::timed("pro heal", || heal_week(w));
                // Each front office looks at where its season stands again.
                if w.nfl_season.as_ref().is_some_and(|s| s.year == w.year && s.started) {
                    super::nfl_year::read_now(w);
                    office::course_week(w, d);
                }
            }
            // The league's rulings on their days, and a week served each
            // Tuesday (section 6).
            super::people::pro_rulings_day(w, d);
            if d.weekday() == crate::calendar::Weekday::Tue {
                super::clock::timed("pro trouble", || super::people::pro_trouble_week(w, d));
            }
        }
        hour::WIRE => {
            if d > y.league_year.date
                && d < y.cutdown.date
                && (d.days_to(y.league_year.date) % 7 == 0 || d.weekday() == crate::calendar::Weekday::Tue)
            {
                changed |= super::clock::timed("pro street", || street_signings(w, d, false));
            }
            // In season, each Tuesday: the street's calls, the unsigned
            // veteran's week (topic 1.3). Free agents work out that morning.
            if d >= y.cutdown.date && d.weekday() == crate::calendar::Weekday::Tue && d <= y.super_bowl {
                late::settle_due(w, d);
                changed |= super::clock::timed("pro poach", || squad::poach(w, d));
                changed |= super::clock::timed("pro street", || street_signings(w, d, true));
                changed |= super::clock::timed("pro fill", || fill_roster(w, d));
                changed |= super::clock::timed("pro squads", || squad::refill_squads(w, d));
                super::clock::timed("pro unsigned", || unsigned_week(w, d));
            }
        }
        hour::AFTERNOON => {
            // Two calls in March, as real clubs trade through the month after the
            // new league year, and camp's in mid-August, not July (minor bug 87:
            // real 14 player trades in March, 1 in July and 19 in August,
            // trades.csv 2021-2025; one March window made 7).
            if d == y.league_year.date.add(3)
                || d == y.league_year.date.add(10)
                || d == y.draft[0].date.add(-2)
                || d == y.veterans_report.add(21)
                || d == y.cutdown.date.add(-2)
            {
                trades::trade_window(w, d, trades::Window::Offseason);
                changed = true;
            }
            if d >= y.nfl_kickoff.add(5)
                && d < y.trade_deadline.date.add(-4)
                && d.weekday() == crate::calendar::Weekday::Tue
            {
                trades::trade_window(w, d, trades::Window::Season);
                changed = true;
            }
            // From late January clubs agree the trades that count from March.
            handshake::window(w, d);
            if d == y.trade_deadline.date.add(-4) || d == y.trade_deadline.date {
                trades::trade_window(w, d, trades::Window::Deadline);
                changed = true;
            }
            // The agents of the men allowed to look for a trade call around.
            if d.weekday() == crate::calendar::Weekday::Tue || d == y.trade_deadline.date {
                let window = if d >= y.trade_deadline.date.add(-4) {
                    trades::Window::Deadline
                } else if d >= y.nfl_kickoff {
                    trades::Window::Season
                } else {
                    trades::Window::Offseason
                };
                changed |= asks::shop(w, d, window);
            }
        }
        hour::DEADLINE => {
            if d == y.tag_deadline.date {
                market::resign_talks(w, d, true);
                market::tags_and_tenders(w, d);
                changed = true;
            }
            if d == y.league_year.date {
                league_year(w, d);
                handshake::complete(w, d);
                changed = true;
            }
            if d == y.fifth_year_option {
                market::fifth_year_options(w, d);
            }
            // Waiver claims each day a player is on the wire.
            super::clock::timed("pro claims", || market::claims(w, d));
        }
        hour::MARKET => {
            // The market: every day from the tampering window to two weeks into
            // the league year, then twice a week until the first game.
            if market::opens_on(&y, d) {
                super::clock::timed("pro market", || market::market_day(w, d));
                super::clock::timed("pro sheets", || market::offer_sheets(w, d));
                changed = true;
            }
        }
        hour::SHOW => {
            // The Hall of Fame class is named the Saturday before the Super Bowl,
            // from 2022 at NFL Honors on the Thursday (minor bug B37).
            let hall_day = if y.season + 1 >= 2022 { y.nfl_honors } else { y.super_bowl.add(-1) };
            if d == hall_day {
                honors::hall_vote(w, d);
            }
        }
        hour::OVERNIGHT => {
            // Off-field trouble lands overnight (section 6).
            super::clock::timed("pro trouble", || super::people::pro_arrests_day(w, d));
            // The league's books at the end of the day, after the market, the
            // draft's last pick and the cutdown's signings.
            changed |= market::under_the_cap(w, d);
        }
        hour::NIGHT => {
            // The preseason's games, at night.
            let weeks = preseason_dates(w);
            if let Some(k) = weeks.iter().position(|&x| x == d) {
                preseason_week(w, d, k, weeks.len());
            }
        }
        hour::LATE_NIGHT if d == y.super_bowl => {
            // Futures deals for the playoff teams, the spending floor, the season's end.
            let teams: Vec<usize> = w
                .nfl_season
                .as_ref()
                .map_or(Vec::new(), |s| (0..s.seed.len()).filter(|&t| s.seed[t].is_some()).collect());
            market::futures(w, d, &teams);
            market::cash_floor(w, d);
            season_end(w, d);
            changed = true;
        }
        _ => {}
    }
    if changed {
        super::clock::timed("pro depth", || {
            order_depths(w);
            mirror(w);
        });
    }
}

/// Cap use on opening day: each active team's payroll over its cap.
fn opening_day_cap(w: &mut World) {
    let year = w.year;
    let cap = money::price_cap(year);
    let teams = super::franchise::active_teams_in(w, year);
    let spread = |mut v: Vec<f64>| {
        v.sort_by(|a, b| a.same_cmp(b));
        if v.is_empty() { [0.0; 3] } else { [v[0], v[v.len() / 2], v[v.len() - 1]] }
    };
    let carry = |t: usize| if money::capped(year) { w.clubs[t].carryover } else { 0.0 };
    let used = spread(teams.iter().map(|&t| payroll(w, t, year) / (cap + carry(t))).collect());
    let dead = spread(teams.iter().map(|&t| w.clubs[t].dead_in(year) / cap).collect());
    let carried = spread(teams.iter().map(|&t| carry(t) / cap).collect());
    let m = w.market.year_mut(year);
    m.cap_use = used;
    m.dead = dead;
    m.carryover = carried;
}

/// Who puts in each kind of system at club `t`, over `inst` as it stands
/// (`staff::calls::installer`).
fn installers(w: &World, t: usize, inst: &super::systems::Installed) -> [Option<usize>; 3] {
    use super::systems::Kind;
    let tm = &w.nfl[t];
    [(Kind::Offense, tm.oc), (Kind::Front, tm.dc), (Kind::Shell, tm.dc)]
        .map(|(kind, c)| super::staff::calls::installer(w, c, tm.head_coach, &inst.by, kind))
}

/// The new league year (March): expiring deals end and their players hit
/// the market (`market::open_league_year`), the staffs install their
/// systems, last year's tape fades and each front office picks its course.
pub(crate) fn league_year(w: &mut World, d: Date) {
    // The owner's pet (3.12) is only his while he is on the team.
    for t in 0..w.clubs.len() {
        if let Some(i) = w.clubs[t].office.owner.pet
            && w.people.get(i).and_then(|p| p.pro.as_ref()).is_none_or(|c| c.team != Some(t))
        {
            w.clubs[t].office.owner.pet = None;
        }
    }
    market::open_league_year(w, d);
    // The staffs install their systems for the year (S3), and last year's
    // tape fades (a new head coach's team shows little of the old one).
    // Your answers at the install meeting (hands-on J18).
    let call = super::folk::install_meet::call_for(w, crate::calendar::Level::Nfl);
    // Each head coach settles whether he calls plays this season first.
    super::staff::calls::yearly(w, true);
    for t in 0..w.clubs.len() {
        let g = super::guide::club_guidelines(w, t);
        let old = w.clubs[t].installed;
        let by = installers(w, t, &old);
        let mut inst = super::systems::nfl_install(w, old, by, &g);
        let mine = w.seat_club(t);
        if let Some(pick) = call.filter(|_| mine) {
            inst = super::systems::with_call(old, inst, pick, by);
        }
        super::playbook::record(w, &old, &mut inst, super::coach::Employer::Nfl(t), w.year);
        if mine {
            super::folk::install_meet::installed(w, old, inst, call.is_some());
        }
        let tm = &w.nfl[t];
        let new_coach = tm.staff_years == 0;
        let c = &mut w.clubs[t];
        c.installed = inst;
        c.film.fade(if new_coach { 0.1 } else { 0.3 });
        c.ir_used = 0;
        c.listed.clear();
    }
    // The reserve lists end with the season (trial 8 finding 1: a healed
    // player whose team had no returns left sat on reserve for years). A
    // healed player is back on the offseason roster; one still hurt moves
    // to the reserve/PUP list and comes back when healed.
    for i in 0..w.people.len() {
        if w.people[i].stage != Stage::Pro {
            continue;
        }
        let Some(c) = w.people[i].pro.as_mut() else { continue };
        if c.status == Status::Reserve {
            c.ir_out = false;
            if c.out_weeks == 0 {
                c.status = Status::Roster;
                c.pup = false;
            } else {
                c.pup = true;
            }
        }
    }
    office::choose_modes(w);
    for i in 0..w.people.len() {
        if w.people[i].stage == Stage::Pro {
            market::sign_agent(w, i);
        }
    }
    order_depths(w);
    mirror(w);
}

/// Releases a player: he goes to the street; his remaining bonus and
/// guaranteed pay land on the team's cap as dead money (split over two
/// years after June 1).
pub(crate) fn release(w: &mut World, i: usize, d: Date, why: &str) {
    release_with(w, i, d, why, false, true, DeadWhy::Released);
}

/// A cut by the club's own football call (the final cutdown, room for a
/// man back from injured reserve): its word to him is marked first
/// (`club_lets_go`).
pub(crate) fn cut_by_club(w: &mut World, i: usize, d: Date, why: &str) {
    let team = w.people[i].pro.as_ref().and_then(|c| c.team);
    club_lets_go(w, i);
    release(w, i, d, why);
    // His stories close on it today, at every club (sanity check J3).
    if let Some(t) = team {
        crate::world::storylines::decided::gone(
            w,
            crate::world::folk::Team::Nfl(t),
            i,
            crate::world::folk::leaving::Exit::Released,
        );
    }
}

/// Your NFL club lets a man go by its own call, cut or traded (code
/// oddity 29): each open promise of his place made there is marked
/// (`talks::let_go`). Called before he leaves the roster. A deal that runs
/// out, an offer sheet left unmatched, a practice squad deal that ends,
/// an expansion draft, a franchise that moves or goes dark, and a man
/// released for his own conduct (team rules, a suspension) mark nothing:
/// he left on his own terms, and the promise lapses. Proposed, not
/// confirmed.
pub(crate) fn club_lets_go(w: &mut World, i: usize) {
    if let Some(t) = w.people[i].pro.as_ref().and_then(|c| c.team) {
        crate::world::folk::talks::let_go(w, i, t);
    }
}

/// From June 1 to the Super Bowl a release splits its dead money over
/// two league years by itself (real).
pub fn after_june1(w: &World, d: Date) -> bool {
    d >= w.dates.june_1 && d < w.dates.super_bowl
}

/// A release with its terms: `june1` splits the dead money (a June 1
/// release or a post-June 1 designation), `waivers` sends a player who
/// qualifies to the waiver wire, where a claiming team takes over his
/// contract (his old team then owes only the bonus already paid).
pub(crate) fn release_with(w: &mut World, i: usize, d: Date, why: &str, june1: bool, waivers: bool, cause: DeadWhy) {
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(
            w,
            i,
            if waivers { "released (waivers)" } else { "released" },
            why,
        ));
    }
    let year = w.year;
    let june1 = june1 || after_june1(w, d);
    let waive = waivers && market::waivable(w, i, d);
    // What he is owed to today, before anything is read off the deal.
    pay::settle(w, i, d);
    // A veteran's termination pay; on waivers, once no club has claimed him.
    let term = if waive { 0.0 } else { release::termination(w, i, d) };
    let week = weekly(w, i);
    let id_of = w.people[i].player.id;
    let Some(c) = w.people[i].pro.as_mut() else { return };
    let Some(t) = c.team else { return };
    let mut dead = (0.0, 0.0);
    // Read before the contract is cleared (update 3, F5): a veteran cut
    // with years left can hold it against the team.
    let expired = c.contract.as_ref().is_none_or(|k| k.last_year() < year);
    if let Some(k) = c.contract.as_ref() {
        dead = k.dead_if_cut(year, d, june1);
        if waive {
            dead.0 -= k.guaranteed_left(year, d);
        }
    }
    if waive {
        c.on_waivers = true;
        w.market.waivers = true;
        super::front_office::roster::waived(&mut w.front_office, id_of, d);
        // The pay he had stays with this club; the rest goes on the wire.
        pay::split(w, i, d);
        if let Some(k) = w.people[i].pro.as_mut().and_then(|c| c.contract.as_mut()) {
            for y in k.years.iter_mut().filter(|y| y.year >= year) {
                y.proration = 0.0;
            }
        }
    } else if let Some(k) = c.contract.take() {
        pay::owe(w, i, t, &k, d);
        release::owe(w, i, t, term, week, d);
    }
    let Some(c) = w.people[i].pro.as_mut() else { return };
    // A veteran cut before his deal ran out can hold it against the team
    // (section 6 topic 2): it hurts more the longer he was there.
    let years_there = c.seasons.iter().filter(|s| s.team == Some(t)).count() as f64;
    c.status = Status::FreeAgent;
    // A season-ending placement stays with the club that made it.
    c.ir_out = false;
    c.team = None;
    c.weeks_unsigned = 0;
    c.former = Some(t);
    c.squad_for = None;
    c.expired = false;
    c.rfa = None;
    c.hold = market::Hold::None;
    c.clear_ask();
    c.ideal = None;
    w.clubs[t].roster.retain(|&x| x != i);
    let id = w.people[i].player.id;
    if !expired && !matches!(cause, DeadWhy::Retired) {
        // Cut by a head coach he was close to: it hurts more (coach and
        // player bonds: x (1 + closeness)), and the bond takes the blow.
        let head = w.nfl[t].head_coach;
        if years_there >= 2.0 {
            let hurt = (years_there / 4.0).min(1.0) * crate::world::folk::bonds::betrayal(w, id, head) as f64;
            super::people::grudge(&mut w.people[i], t, hurt);
        }
        crate::world::folk::bonds::left_him(w, id, head, crate::world::folk::bonds::What::Cut);
    }
    w.clubs[t].add_dead(year, dead.0.max(0.0), id, cause);
    w.clubs[t].add_dead(year + 1, dead.1, id, cause);
    let name = w.nfl[t].name;
    let p = &mut w.people[i];
    let age = p.row_age();
    p.note(format!(
        "Released by the {name} at {age} ({why}): rated {}{}.",
        round_half_up(p.player.overall()),
        if waive { ", placed on waivers" } else { "" }
    ));
}

/// A week of his salary from here on.
pub(crate) fn weekly(w: &World, i: usize) -> f64 {
    let all = w.dates.nfl_weeks.len();
    w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(0.0, |k| k.check_left(w.year, all))
}

/// Carryover (2011 on, real): a team declares last league year's unused
/// room and it comes with the team. The room is the one left when the
/// season ended: a player released or retired since was paid for the year,
/// so his charge stays on that year's books.
fn set_carryover(w: &mut World) {
    let year = w.year;
    for t in 0..w.clubs.len() {
        w.clubs[t].carryover = match w.clubs[t].unused {
            Some((y, room)) if y == year - 1 => carries_over(year, room),
            _ => 0.0,
        };
    }
}

/// What a free agent asks for a year and for how long: his market price
/// by grade and age (the league's consensus grade, his overall, a kicker's
/// with his kicks), at least the minimum for his seasons.
/// The ask comes down the longer nobody calls: 4% of what is left a week
/// from the opening of the league year, about a third of it by the first
/// game, and in season for each week unsigned (real late deals: Rodgers in
/// June 2025 and Simmons in August 2024 at a third to a half of their last
/// ones; the size is proposed, not confirmed). A man the open market priced
/// goes on from there (`Ideal`). Before, it fell by 4% of the full price a
/// week, to nothing by the last week of August, so every man signed in
/// season played for the minimum.
pub(crate) fn ask(w: &World, i: usize, year: i32, d: Date) -> (f64, u32) {
    let p = &w.people[i];
    let c = p.pro.as_ref();
    let credited = c.map_or(0, |c| c.credited);
    let g = kicks::seen(w, i);
    let out = c.map_or(0, |c| c.weeks_unsigned);
    let weeks = (w.dates.league_year.date.days_to(d).max(0) / 7) as u32 + out;
    let min = money::minimum(year, credited);
    let years = money::usual_years(p.player.position, g, p.player.age);
    if let Some(id) = c.filter(|c| c.status == Status::FreeAgent).and_then(|c| c.ideal) {
        return ((id.apy * ASK_WEEK.same_powi(out as i32)).max(min), years.min(id.years));
    }
    let rel = market::market_grade(w, p.player.position, g);
    let price = money::price_cap(year)
        * market::going_share(w, year, p.player.position, rel)
        * market::decline(p.player.position, p.player.age)
        * ASK_WEEK.same_powi(weeks as i32);
    (price.max(min), years)
}

/// What is left of an unsigned man's ask after a week nobody called (`ask`).
const ASK_WEEK: f64 = 0.96;

/// Free agents find teams: each team with an opening at a position (fewer
/// players than the depth it carries, or a starter worse than him) and the
/// room to pay his price bids, and he signs with the best offer. In
/// season, only injuries open places. Proposed, not confirmed until the
/// full market (topic 5) replaces it.
fn street_signings(w: &mut World, d: Date, in_season: bool) -> bool {
    let year = w.year;
    // The places kept for the draft class until the draft (`market::draft_room`).
    let limit = roster_limit(w, d).saturating_sub(market::draft_room(w, d));
    // Until the first game the open market (`market::market_day`) handles
    // players priced above the street.
    let market = d < w.dates.nfl_kickoff;
    // In season a deal pays only the checks to come.
    let left = pay::share_left(w, d);
    let mut pool: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Pro
                && p.pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent && !c.on_waivers)
                && !(market && market::consensus(w, i) >= 66.0)
                && !w.market.pending.iter().any(|x| x.person == i)
        })
        .collect();
    pool.sort_by(|&a, &b| kicks::seen(w, b).same_cmp(&kicks::seen(w, a)));
    // The men each club has agreed with on the open market who haven't
    // signed yet: each takes a place on its books and at his spot.
    let mut coming = vec![0usize; w.clubs.len()];
    let mut coming_at = vec![[0usize; POSITION_COUNT]; w.clubs.len()];
    for x in &w.market.pending {
        coming[x.offer.team] += 1;
        coming_at[x.offer.team][w.people[x.person].player.position.index()] += 1;
    }
    let mut changed = false;
    for i in pool {
        let pos = w.people[i].player.position;
        let (price, years) = ask(w, i, year, d);
        let waits = release::waits(w, i, d);
        let mut best: Option<(usize, f64)> = None;
        for t in 0..w.clubs.len() {
            if !super::franchise::active_in(w, t, year)
                || w.clubs[t].roster.len() + coming[t] >= limit + if in_season { 20 } else { 0 }
                || super::front_office::yours(w, t, super::front_office::Duty::FreeAgency)
                || super::front_office::nfl::talking(w, t, i)
                || camp_jobs::spring_full(w, t, pos)
            {
                continue;
            }
            let active = count(w, t, Status::Roster) + coming[t];
            if active >= limit {
                continue;
            }
            let g = grade(w, t, i);
            let slots = depth_slots(pos);
            let healthy: Vec<f64> = w.clubs[t].depth[pos.index()]
                .iter()
                .filter(|&&j| w.people[j].pro.as_ref().is_some_and(|c| c.out_weeks == 0))
                .map(|&j| grade(w, t, j))
                .collect();
            let bodies = healthy.len() + coming_at[t][pos.index()];
            let need = if in_season {
                bodies < slots.starters + slots.rotation
            } else {
                bodies < slots.roster + slots.roster / 3
                    || healthy.get(slots.starters.saturating_sub(1)).is_some_and(|&x| x < g - 1.0)
            };
            if !need || space(w, t, year) < price * left || g < 58.0 {
                continue;
            }
            // He goes where he plays most: the starter he would beat, or a
            // team short of bodies at his spot.
            let worst = healthy.iter().take(slots.starters).copied().fold(f64::MAX, f64::min);
            let gain = if healthy.len() < slots.starters { 10.0 } else { g - worst };
            // A backup's place waits until after the first game, when a
            // veteran's whole season isn't owed (real).
            if waits && gain < release::WAIT {
                continue;
            }
            let v = gain + 0.5 * key_normal(w.options.seed as u64 ^ 0xF4EE ^ d.0 as u64, (t as u64) << 32 ^ i as u64);
            if best.is_none_or(|b| v > b.1) {
                best = Some((t, v));
            }
        }
        let Some((t, _)) = best else { continue };
        sign(w, i, t, d, price, years, money::Kind::Veteran);
        changed = true;
    }
    changed
}

/// A free agent signs with a team.
pub(crate) fn sign(w: &mut World, i: usize, t: usize, d: Date, apy: f64, years: u32, kind: money::Kind) {
    let year = w.year;
    let today = w.today;
    let mut terms = money::Terms::flat(years.max(1), apy);
    terms.bonus_share = if apy > money::minimum(year, 4) * 3.0 { 0.3 } else { 0.0 };
    terms.limit_first_year(money::price_cap(year) * money::FIRST_YEAR_MAX);
    let mut deal = money::build(t, kind, year, &terms);
    pay::in_season(w, &mut deal, d);
    let name = w.nfl[t].name;
    let p = &mut w.people[i];
    let c = p.pro.as_mut().unwrap();
    let new = c.teams.last() != Some(&t);
    c.team = Some(t);
    c.status = Status::Roster;
    c.contract = Some(deal);
    c.new_team |= new;
    c.paid = money::big_deal(apy, year);
    c.weeks_unsigned = 0;
    if new {
        c.arrive(t, today);
    }
    crate::world::people::pay_settled(p);
    let age = p.row_age();
    let when = if d >= w.dates.cutdown.date { " in season" } else { "" };
    p.note(format!(
        "Signed with the {name}{when} at {age}: {} year{} at {} a year.",
        years.max(1),
        if years.max(1) == 1 { "" } else { "s" },
        crate::numbers::money(apy)
    ));
    w.clubs[t].roster.push(i);
    seat_signing(w, t);
    // The stories there about his position hear it (sanity check J3).
    crate::world::storylines::decided::joined(
        w,
        crate::world::folk::Team::Nfl(t),
        i,
        crate::world::storylines::decided::How::Signed,
    );
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(w, i, "signed", &format!("{kind:?}")));
    }
}

/// Camp (the yearly checkpoint, as college fall camp): every pro develops
/// through the year (`development.rs`, NFL level) with his role from last
/// season, his staff's teaching and his surroundings; rookies and players
/// on a new team adjust.
fn camp(w: &mut World, d: Date) {
    super::coach::set_freedom_norms(w);
    super::people::pro_mood(w);
    let year = w.year;
    let league_strength = {
        let teams: Vec<f64> = (0..w.nfl.len())
            .filter(|&t| super::franchise::active_in(w, t, year))
            .map(|t| w.nfl[t].strength())
            .collect();
        teams.iter().sum::<f64>() / teams.len().max(1) as f64
    };
    let pros: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).collect();
    // Real injuries of men who never reached another step (retired, gone
    // undrafted) leave the log after about two years (audit item 1).
    let today = d;
    w.training.year_hurt.retain(|_, h| h.on.days_to(today) < 730);
    // What the pros' tools support on average at each position (trial 8
    // finding 3): habits are read against it.
    let mut centres = crate::tendencies::Centres::new();
    let mut usual = crate::lasting::Usual::default();
    for &i in &pros {
        let p = &w.people[i];
        if p.pro.as_ref().is_some_and(|c| c.team.is_some()) {
            centres.add(Level::NFL, p.player.position, &p.player.attributes);
            usual.add(&p.player);
        }
    }
    let focus = w.focus_by_person();
    let seat_mine: std::collections::HashSet<usize> = w.seat_roster().iter().copied().collect();
    let mut kept_ctx: Vec<(u32, crate::development::SeasonContext)> = Vec::new();
    let defer = !w.options.yearly_growth;
    let open_development = w.open_development();
    // The clubs' skill projects (the progression update, design item 16):
    // by pro season inside the step, the same room counts; your club's are
    // yours to set. NFL staffs run them as balanced staffs (proposed, not
    // confirmed).
    let projects: std::collections::HashMap<usize, Vec<crate::progression::Change>> = {
        use crate::progression::{Lean, Room, StaffAt, ai_room, moved, staff_code};
        let mut rooms: std::collections::HashMap<(usize, Room), Vec<usize>> = Default::default();
        let mut out = std::collections::HashMap::new();
        for &i in &pros {
            let p = &w.people[i];
            let Some(t) = p.pro.as_ref().and_then(|c| c.team) else { continue };
            let Some(room) = Room::of(p.player.position) else { continue };
            if !(w.seat_club(t) && w.controls(p.player.position)) {
                rooms.entry((t, room)).or_default().push(i);
            } else {
                // Your club's rooms are yours, but what he brought from his
                // last staff ends here as on any staff.
                let m = moved(&p.player, staff_code(StaffAt::Nfl, t));
                if !m.is_empty() {
                    out.insert(i, m);
                }
            }
        }
        let mut keys: Vec<(usize, Room)> = rooms.keys().copied().collect();
        keys.sort_by_key(|k| (k.0, k.1 as u8));
        for k in keys {
            let ids = &rooms[&k];
            let members: Vec<&crate::player::Player> = ids.iter().map(|&i| &w.people[i].player).collect();
            let seed = (year as u32).wrapping_mul(0x51_7CC1) ^ (k.0 as u32).wrapping_mul(0x2F0B) ^ (k.1 as u32) << 24;
            for (m, c) in
                ai_room(&members, k.1, Lean::BALANCED, w.nfl[k.0].coaching, 1.0, staff_code(StaffAt::Nfl, k.0), seed)
            {
                out.entry(ids[m]).or_insert_with(Vec::new).push(c);
            }
        }
        out
    };
    // A project takes the position coach's one-on-one minutes, so the rest
    // of the room gets a little less (design item 8): each club's rooms,
    // yours too, once this camp's changes land.
    let room_time: std::collections::HashMap<usize, f64> = {
        use crate::progression::{Room, room_time, runs_after};
        let mut rooms: std::collections::HashMap<(usize, Room), (usize, usize)> = Default::default();
        let mut keyed = Vec::new();
        for &i in &pros {
            let p = &w.people[i];
            let Some(t) = p.pro.as_ref().and_then(|c| c.team) else { continue };
            let Some(room) = Room::of(p.player.position) else { continue };
            let on = runs_after(&p.player, projects.get(&i).map_or(&[][..], |v| &v[..]));
            let e = rooms.entry((t, room)).or_default();
            e.0 += 1;
            e.1 += usize::from(on);
            keyed.push((i, (t, room), on));
        }
        keyed
            .into_iter()
            .filter(|x| !x.2)
            .map(|(i, k, _)| {
                let (n, on) = rooms[&k];
                (i, room_time(n, on))
            })
            .collect()
    };
    // His role on the depth chart.
    let role_of = |w: &World, i: usize| -> PlayingTime {
        let c = w.people[i].pro.as_ref().unwrap();
        match (c.team, c.status) {
            (None, _) | (_, Status::FreeAgent) | (_, Status::Other(_)) => PlayingTime::Unsigned,
            (_, Status::PracticeSquad) => PlayingTime::PracticeSquad,
            (Some(t), _) => {
                let pos = w.people[i].player.position;
                let slot = w.clubs[t].depth[pos.index()].iter().position(|&j| j == i).unwrap_or(usize::MAX);
                let s = depth_slots(pos);
                if slot < s.starters {
                    PlayingTime::Starter
                } else if slot < s.starters + s.rotation {
                    PlayingTime::Rotation
                } else {
                    PlayingTime::Backup
                }
            }
        }
    };
    // Each club's support departments by priority tier (support
    // departments): its players counted by role.
    let reads: Vec<([f64; 3], [f64; 3], [f64; 3])> = {
        use super::departments::{self as dp, Area};
        let mut counts = vec![[0usize; 3]; w.clubs.len()];
        for &i in &pros {
            if let Some(t) = w.people[i].pro.as_ref().and_then(|c| c.team)
                && t < counts.len()
            {
                counts[t][dp::tier_of(role_of(w, i))] += 1;
            }
        }
        (0..w.clubs.len())
            .map(|t| {
                let who = super::people::Who::Club(t);
                (
                    dp::tiers(w, who, Area::Strength, counts[t]),
                    dp::tiers(w, who, Area::Medical, counts[t]),
                    dp::tiers(w, who, Area::Diet, counts[t]),
                )
            })
            .collect()
    };
    // The league's typical staff and strength head (minor bug 302), so the
    // strength staff's share moves growth around the league's average.
    let (t_coach, t_strength) = {
        let live: Vec<usize> = (0..w.nfl.len()).filter(|&t| super::franchise::active_in(w, t, year)).collect();
        let n = live.len().max(1) as f64;
        let heads = live.iter().map(|&t| 10.0 + 10.0 * super::people::Support::z(w.clubs[t].support.strength.rating));
        let typ = live.first().and_then(|&t| {
            super::departments::typical_head(w, super::people::Who::Club(t), super::departments::Area::Strength)
        });
        (
            live.iter().map(|&t| super::staff::nfl_teaching(w, t)).sum::<f64>() / n,
            typ.unwrap_or_else(|| heads.sum::<f64>() / n),
        )
    };
    for i in pros {
        let (team, first, new_team, payday) = {
            let c = w.people[i].pro.as_ref().unwrap();
            let payday = c.paid && c.contract.as_ref().is_some_and(crate::training::deals::payday);
            (c.team, c.seasons.is_empty(), c.new_team, payday)
        };
        let role = role_of(w, i);
        let tier = super::departments::tier_of(role);
        // Strength, speed and conditioning (minor bug 302): the strength
        // staff takes 0.4 of the staff's pull there, as a college position
        // coach's share of technique. The strength department's read for
        // him (support departments).
        let (physical_coaching, strength_dev) = match team {
            Some(t) => {
                let dev = reads[t].0[tier] - t_strength;
                // The body's rooms around the league's typical (Capital
                // lane C6).
                let rooms = crate::world::capital::nfl::physical_lift(&w.capital, t);
                (Some(0.6 * super::staff::nfl_teaching(w, t) + 0.4 * (t_coach + dev) + rooms), dev)
            }
            None => (None, 0.0),
        };
        let (coaching, situation) = match team {
            Some(t) => {
                let tm = &w.nfl[t];
                let cast = (tm.strength() - league_strength) / 1.8;
                let org = (tm.organisation() - 11.5) / 2.5;
                let reliance = match w.people[i].player.position {
                    Position::QB => 1.0,
                    Position::WR | Position::TE | Position::RB => 0.7,
                    _ => 0.4,
                };
                (super::staff::nfl_teaching(w, t), clamp(reliance * (0.5 * cast + 0.5 * org), -1.0, 1.0))
            }
            None => (6.0, 0.0),
        };
        // The staff's style and scheme pull his habits (tendencies topic 3.5).
        let (style, scheme) = match team {
            Some(t) => {
                let tm = &w.nfl[t];
                let coord = if crate::world::systems::offense(w.people[i].player.position) { tm.oc } else { tm.dc };
                let hs = tm.head_coach.map(|c| w.coaches[c].style());
                let cs = coord.map(|c| w.coaches[c].style());
                let style = match (hs, cs) {
                    (Some(h), Some(c)) => Some(crate::tendencies::Style::blend(&h, &c)),
                    (h, c) => h.or(c),
                };
                let inst = w.clubs[t].installed;
                (style, Some((inst.offense(), inst.front())))
            }
            None => (None, None),
        };
        // Section 6: his mood and the room's, his strength and medical staff.
        let (morale, physical, medical) = {
            let p = &w.people[i];
            let room = team.map_or(0.0, |t| w.clubs[t].team_mood);
            let dept = team.map(|t| (reads[t].0[tier], reads[t].1[tier]));
            let (ph, me) = super::people::support_ctx(dept, -0.3, &p.player.personality);
            (super::people::morale(p, room), ph, me)
        };
        // Growth from results: last season's results close; a pro on a
        // team plays this season on the engine, when the NFL's games do
        // (`nfl_year::engine_games`): a stand-in season keeps the yearly
        // step's snaps.
        let closing = w.results.ledgers.remove(&w.people[i].player.id);
        let nfl_engine = w.options.nfl_on_engine(w.year) && !w.clubs.is_empty();
        let results = (w.options.results.on && team.is_some() && nfl_engine).then_some(w.options.results);
        // His real injuries since his last step (realism audit item 1),
        // when last season played on the engine.
        let today = w.today;
        let hurt = crate::world::season::real_hurts(w, Stage::Pro).then(|| w.training.take_hurt(w.people[i].player.id));
        // His bond with the coach who teaches him (coach and player bonds).
        let bond = crate::world::folk::bonds::coachability_lift(w, i);
        let p = &mut w.people[i];
        let hurt = hurt.map(|h| crate::world::season::hurt_for_step(&mut p.player, h, today));
        let mut adjustment = 0.0;
        if team.is_some() && (first || new_team) && role != PlayingTime::Unsigned {
            let step = if first {
                match p.college.map(|c| w.programs[c].division) {
                    Some(super::data::Division::FCS) => crate::career::Step::FcsToNfl,
                    Some(super::data::Division::FBS) | None => crate::career::Step::FbsToNfl,
                    _ => crate::career::Step::SmallCollegeToNfl,
                }
            } else {
                crate::career::Step::NewTeam
            };
            adjustment = crate::career::first_year_adjustment(&p.player, step, &mut p.rng).dip;
        }
        // Last season's real snaps, weighted by how strong the teams he
        // took them against were (topic 1.1; proposed, not confirmed: a
        // standard deviation of opponent strength is worth 10%). A season
        // on the stand-in has none: his role decides. Playoff snaps count
        // as reps; the strength is read from the regular season's.
        let snaps = p.pro.as_ref().and_then(|c| c.seasons.iter().find(|s| s.year == year - 1)).and_then(|s| {
            let reg = (s.snaps[0] + s.snaps[1]) as f64;
            let n = s.snaps_all() as f64;
            let graded = s.stats.graded > 0 || s.playoffs.as_ref().is_some_and(|p| p.graded > 0);
            (graded || n > 0.0).then(|| {
                let hard = if reg > 0.0 { s.opp / reg } else { 0.0 };
                n / games::NFL_SEASON_SNAPS as f64 * clamp(1.0 + 0.1 * hard, 0.8, 1.2)
            })
        });
        let spring = p.pro.as_ref().map_or(0.0, |c| c.spring_snaps);
        let snaps = if spring > 0.0 { Some(snaps.unwrap_or(0.0) + spring) } else { snaps };
        // Kickers, punters and snappers take no offensive or defensive
        // snaps, so a starter read none and grew as a backup: their role
        // decides, as in college and high school (minor bug 264).
        let snaps = snaps.filter(|_| !p.player.position.is_specialist());
        // A holdout misses camp and plays below his rating while he catches
        // up (proposed, not confirmed: a 0.3 dip; update 3, F1 fixed the sign).
        let missed_camp = if p.pro.as_ref().is_some_and(|c| c.hold == market::Hold::Out) { 0.3 } else { 0.0 };
        let ctx = crate::development::SeasonContext {
            adjustment,
            missed_camp,
            situation,
            payday,
            snaps,
            style,
            scheme,
            tend_centre: centres.get(Level::NFL, p.player.position),
            usual_habits: usual.get(p.player.position),
            morale,
            physical,
            medical,
            diet: team.map_or(0.0, |t| reads[t].2[tier]),
            head: team.map_or(0.0, |t| {
                super::ten::usual::develops(&w.coaches, w.nfl[t].head_coach, super::coach::CoachTier::Nfl)
            }),
            physical_coaching,
            strength_dev,
            focus: focus.get(&i).map(|x| x.0),
            focus2: focus.get(&i).and_then(|x| x.1),
            seat_plan: seat_mine.contains(&i),
            focus_minutes: p.player.train.focus_minutes(),
            defer,
            results,
            hurt,
            bond,
            room_time: room_time.get(&i).copied().unwrap_or(1.0),
            ..crate::development::SeasonContext::new(Level::NFL, clamp(coaching, 1.0, 20.0), role)
        };
        if open_development {
            p.player.learning.get_or_insert_default();
        }
        if let Some(l) = &closing {
            crate::results::close(&mut p.player, l);
        }
        crate::results::settle_reps(&mut p.player, closing.as_ref());
        // A season whose snaps didn't land in season is read at this
        // opening, spring snaps with it (`develop_season`).
        let read_late = crate::development::reads_late(&p.player, Level::NFL);
        let year_focus = ctx.focus.map(|a| crate::development::Focus::two(a, ctx.focus2, ctx.focus_minutes));
        crate::training::close_year(&mut p.player, year_focus);
        for &c in projects.get(&i).into_iter().flatten() {
            crate::progression::apply(&mut p.player, c);
        }
        let before = (p.player.prog.project(), p.player.prog.body_project());
        let report = crate::development::develop_season(&mut p.player, &ctx, &mut p.rng);
        // Your staff's word on his projects (a click, a dead end, one
        // dropped, a body project done).
        if ctx.seat_plan {
            kept_ctx.push((p.player.id, ctx));
            for n in crate::progression::news(before.0, before.1, &p.player, report.project_click) {
                let (dept, text) = n.words();
                let id = p.player.id;
                w.training.note(today, id, dept, format!("[[p:{id}|{}]] {text}.", p.name));
            }
        }
        if ctx.hurt.is_some() && report.rehab_due {
            let id = p.player.id;
            w.training
                .year_hurt
                .insert(id, crate::development::YearHurt { rehab: true, on: today, ..Default::default() });
        }
        // His spring snaps (OTAs, minicamp) land now as reps of the new
        // year, as they added to last season's snaps before.
        let spring_landed = if results.is_some() && spring > 0.0 && !p.player.position.is_specialist() && !read_late {
            crate::training::reps_land(&mut p.player, 0.0, spring, year_focus);
            Some(spring)
        } else {
            None
        };
        if let Some(log) = w.wlog.as_deref().filter(|_| w.recording) {
            crate::world::wlog::why::growth(log, (w.year, w.today), p.player.id, &ctx, [None; 3], &report);
        }
        if let Some(row) = p.player.history.last_mut() {
            row.team = team.into();
            row.depth = crate::player::DepthLabel::some(role.name());
            // The season's games missed are counted game by game
            // (`games::record`, minor bug 96), not the step's roll.
            row.games_missed = 0;
        }
        let c = p.pro.as_mut().unwrap();
        c.paid = false;
        c.new_team = false;
        c.spring_snaps = 0.0;
        c.preseason = (0.0, 0.0);
        c.season_mut(year).team = team;
        // The season's ledger: last season's rolled into his past, his
        // spring snaps landed. With practice on (item 16) every pro on a
        // team opens one, so his practice counts from his first season.
        let id = w.people[i].player.id;
        let mut l = closing.unwrap_or_default();
        l.roll(year);
        l.reps = spring_landed.unwrap_or(0.0) as f32;
        if spring_landed.is_some() || !l.past.is_empty() || results.is_some_and(|m| m.practice) {
            w.results.ledgers.insert(id, l);
        }
    }
    // Your men's contexts, kept for their forecasts.
    crate::world::forecast::keep(w, kept_ctx);
    let _ = d;
}

/// The preseason's game days by era: four weeks before 2021 (the Hall of
/// Fame game aside), none in 2020, three from 2021.
pub(crate) fn preseason_dates(w: &World) -> Vec<Date> {
    let y = &w.dates;
    match w.year {
        2020 => Vec::new(),
        ..=2019 => vec![y.preseason[0].add(-7), y.preseason[0], y.preseason[1], y.preseason[2]],
        _ => y.preseason.to_vec(),
    }
}

/// A preseason week on the engine: teams paired by a keyed draw, the
/// backups and rookies playing (see `games::preseason_side`).
fn preseason_week(w: &mut World, d: Date, week: usize, weeks: usize) {
    let year = w.year;
    let on = w.options.nfl_on_engine(year);
    if !on {
        return;
    }
    let seed = w.options.seed as u64 ^ (year as u64) << 20 ^ (week as u64) << 8 ^ 0x9E;
    let mut teams: Vec<usize> = (0..w.clubs.len()).filter(|&t| super::franchise::active_in(w, t, year)).collect();
    teams.sort_by(|&a, &b| key_uniform(seed, a as u64).same_cmp(&key_uniform(seed, b as u64)));
    let pairs: Vec<(usize, usize)> = teams.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).collect();
    let sides: Vec<Option<(games::Side, games::Side)>> = pairs
        .iter()
        .map(|&(h, a)| Some((games::preseason_side(w, h, week, weeks)?, games::preseason_side(w, a, week, weeks)?)))
        .collect();
    use rayon::prelude::*;
    let results: Vec<Option<(crate::game::GameResult, [games::Side; 2])>> = sides
        .into_par_iter()
        .zip(pairs.par_iter())
        .map(|(x, &(h, a))| {
            let (sa, sb) = x?;
            let v = games::venue(w, h, a, crate::calendar::Moment::at(d, 19, 0), false, -0.25);
            let r = crate::game::quick_game_in(
                &sa.team,
                &sb.team,
                Level::NFL,
                seed ^ (h as u64) << 8 ^ a as u64,
                Default::default(),
                v,
            );
            Some((r, [sa, sb]))
        })
        .collect();
    for (&(h, a), x) in pairs.iter().zip(results) {
        let Some((r, sides)) = x else { continue };
        games::record_preseason(w, &r, &sides);
        if w.logging() {
            let f = games::Fixture {
                home: h,
                away: a,
                at: crate::calendar::Moment::at(d, 19, 0),
                neutral: false,
                loud: -0.25,
                seed: 0,
                playoff: false,
            };
            let mut head = serde_json::Map::new();
            head.insert("week".into(), (week + 1).into());
            head.insert("kind".into(), "preseason".into());
            games::log_game(w, head, &f, &r, &sides);
        }
    }
    w.log.nfl_preseason_games += pairs.len() as u32;
}

/// The Hall of Fame Game (minor bug 146): two clubs open the preseason in
/// Canton with a game on top of their usual ones (real: 49 preseason games
/// a year from 2021, 65 before; called off in 2011, 2016 and 2020). The
/// clubs are a keyed draw (real: the league picks them, often a club with
/// a man in the year's class; proposed, not confirmed). Played in the late
/// summer evening under Canton's open sky, with backups and rookies.
pub(crate) fn hof_game(w: &mut World, d: Date) {
    let year = w.year;
    if !w.options.nfl_on_engine(year) {
        return;
    }
    let seed = w.options.seed as u64 ^ (year as u64) << 20 ^ 0x40F;
    let mut teams: Vec<usize> = (0..w.clubs.len()).filter(|&t| super::franchise::active_in(w, t, year)).collect();
    teams.sort_by(|&a, &b| key_uniform(seed, a as u64).same_cmp(&key_uniform(seed, b as u64)));
    let [h, a, ..] = teams[..] else { return };
    let weeks = preseason_dates(w).len() + 1;
    let (Some(sa), Some(sb)) = (games::preseason_side(w, h, 0, weeks), games::preseason_side(w, a, 0, weeks)) else {
        return;
    };
    let at = crate::calendar::Moment::at(d, 20, 0);
    let v = games::venue(w, h, a, at, true, -0.25);
    let r = crate::game::quick_game_in(
        &sa.team,
        &sb.team,
        Level::NFL,
        seed ^ (h as u64) << 8 ^ a as u64,
        Default::default(),
        v,
    );
    let sides = [sa, sb];
    games::record_preseason(w, &r, &sides);
    if w.logging() {
        let f = games::Fixture { home: h, away: a, at, neutral: true, loud: -0.25, seed: 0, playoff: false };
        let mut head = serde_json::Map::new();
        head.insert("week".into(), 0.into());
        head.insert("kind".into(), "preseason".into());
        head.insert("hall_of_fame_game".into(), true.into());
        games::log_game(w, head, &f, &r, &sides);
    }
    w.log.nfl_preseason_games += 1;
}

/// What the coaches' call to release a man takes off his cut score, where
/// the GM or the owner holds the final say (points of the club's grade;
/// proposed, not confirmed): the size of the desk's other camp judgments
/// (a GM's bias at full strength, a man hurt in camp), so the coaches' word
/// is one input among the desk's and never outweighs an early pick's
/// rookie deal.
pub const COACHES_RELEASE: f64 = 2.0;
/// Where the head coach holds the final say his staff's word carries half
/// again as much (the club's draft room weighs him the same way,
/// `scouts::eye`; proposed, not confirmed).
pub const COACH_SAY: f64 = 1.5;

/// How a club's staff ranks its players for the cut to 53 (see
/// `cutdown`), best first: (person, score). The front office's desk
/// (`desk_scores`) with its coaches' calls read in (`coaches_word`).
pub(crate) fn cut_scores(w: &World, t: usize) -> Vec<(usize, f64)> {
    cut_scores_at(w, t, None)
}

/// `cut_scores` with the coaches' calls read against the league's marks as
/// a pass over every club read them when it began (`coaches_word`).
pub(crate) fn cut_scores_at(w: &World, t: usize, marks: Option<&LevelMarks>) -> Vec<(usize, f64)> {
    let word = coaches_word(w, t, marks);
    let mut keep = desk_scores(w, t);
    for x in &mut keep {
        x.1 += word.get(&x.0).copied().unwrap_or(0.0);
    }
    keep.sort_by(|a, b| b.1.same_cmp(&a.1));
    keep
}

/// The coaches' calls on the club's men as its front office hears them
/// (spec `staff-urgency.md` 5), at the cutdown and in its spring moves
/// (`market::clear_room`): a man his coaches would release (he won't reach
/// the NFL mark for his job before his deal is up) loses `COACHES_RELEASE`
/// points, more where the head coach has the final say. "Sign or draft a
/// man over him" keeps him as depth and "keep him" is the desk's own read,
/// so neither moves his score. Under the world measure's before arm
/// (`AFM_URGENCY=off`) an AI club hears nothing.
///
/// `marks` are the league's marks as a pass over every club read them
/// when it began (`LevelMarks::nfl`; None reads them now). Every club
/// decides on the same morning, so no club's calls read a league the clubs
/// before it in the pass have already thinned.
pub(crate) fn coaches_word(w: &World, t: usize, marks: Option<&LevelMarks>) -> std::collections::HashMap<usize, f64> {
    use super::folk::{Team, roster_call};
    if !roster_call::ai_on() && Team::seat(w) != Some(Team::Nfl(t)) {
        return Default::default();
    }
    let say = if w.clubs[t].office.power == office::Power::Coach { COACH_SAY } else { 1.0 };
    roster_call::club_calls_at(w, t, marks)
        .into_iter()
        .filter(|c| c.mv == super::folk::roster_call::Move::MoveOn)
        .map(|c| (c.i, -COACHES_RELEASE * say))
        .collect()
}

/// Rating points the coaches read a man short of their bar by his last
/// season for each point of need his job adds, the desk's own step
/// (`career::need`: a point for every 2.5 under its line).
pub const COACHES_STEP: f64 = 2.5;
/// The most a starter's job the coaches want filled adds (proposed, not
/// confirmed): two thirds of the desk's own top read (3), as much as it
/// where the head coach has the final say (`COACH_SAY`).
pub const COACHES_NEED: f64 = 2.0;
/// A place in the two-deep behind the starters counts this share of a
/// starter's job, as a backup plays a share of a starter's snaps (proposed,
/// not confirmed).
pub const COACHES_DEPTH: f64 = 0.5;

/// One job a club's coaches want filled before the draft, as its front
/// office heard them when the draft opened (logic lane L4; `coaches_needs`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Called {
    pub club: usize,
    pub pos: Position,
    /// The man they want a man over (his place in the people list).
    pub i: usize,
    /// A starter's job, or a place in the two-deep behind the starters.
    pub starter: bool,
    /// The points of need the job adds at the club's picks, the final say
    /// read in.
    pub need: f64,
}

/// The jobs a club's coaches want filled before the draft (staff urgency
/// spec 4: the staff speaks "at the NFL before free agency, before the
/// draft and before the cutdown"; spec 5: the front office reads its
/// coaches' moves as input). Real clubs build the draft's needs from the
/// coaches' end-of-season grades on every man: a starter they would sign
/// or draft a man over (`Move::Over`: "Sign or draft a man over him and
/// keep him as depth") or release (`Move::MoveOn`) leaves his job open in
/// their plans, so the position is a need whatever the depth chart's
/// ratings say, and the same for a man behind the starters in the
/// two-deep. Men further down are camp bodies: no club's needs read them.
/// "Keep him" is the desk's own read (`career::need`), so it adds nothing,
/// as at the cutdown (`coaches_word`).
///
/// A job adds as much as the coaches read its man short of their bar by
/// his last season, on the desk's own step (`COACHES_STEP`), up to
/// `COACHES_NEED`; a two-deep place `COACHES_DEPTH` of that, and
/// `COACH_SAY` times as much where the head coach has the final say. In
/// order: each position's starters before its two-deep, the job wanted
/// filled most first, so the club's first pick there is the man over him.
/// Under the world measure's before arm (`AFM_URGENCY=off`) an AI club
/// hears nothing.
///
/// `marks` are the league's marks as the draft read them for every club
/// (`LevelMarks::nfl`; None reads them now).
pub(crate) fn coaches_needs(w: &World, t: usize, marks: Option<&LevelMarks>) -> Vec<Called> {
    use super::folk::{Team, roster_call};
    if t >= w.clubs.len() || (!roster_call::ai_on() && Team::seat(w) != Some(Team::Nfl(t))) {
        return Vec::new();
    }
    let say = if w.clubs[t].office.power == office::Power::Coach { COACH_SAY } else { 1.0 };
    let mut out: Vec<(Called, f64)> = roster_call::club_calls_at(w, t, marks)
        .into_iter()
        .filter(|c| c.mv != roster_call::Move::Keep)
        .filter_map(|c| {
            let starters = crate::game::roster::starters(c.spot).max(1);
            let starter = c.job == roster_call::Job::Starter;
            (starter || c.place.0 <= 2 * starters).then(|| {
                let short = ((c.bar - c.last) / COACHES_STEP).clamp(0.0, COACHES_NEED);
                let need = say * short * if starter { 1.0 } else { COACHES_DEPTH };
                (Called { club: t, pos: c.spot, i: c.i, starter, need }, c.now)
            })
        })
        .collect();
    out.sort_by(|a, b| {
        a.0.pos
            .index()
            .cmp(&b.0.pos.index())
            .then(b.0.starter.cmp(&a.0.starter))
            .then(b.0.need.same_cmp(&a.0.need))
            .then(a.1.same_cmp(&b.1))
    });
    out.into_iter().map(|x| x.0).collect()
}

/// The patience a rookie deal buys at the cut, by round (undrafted last),
/// for his first three seasons: the guaranteed money a club would eat and
/// its own pick it would admit was wrong (real clubs keep picks over the
/// men who play as well: Keefer 2017 on playing time by draft slot). Sized
/// on seed 661's 2025 cut to real week 1 53s of 2021-2025 (nflverse
/// weekly rosters: rounds one to seven on a 53 about 0.95, 0.93, 0.91,
/// 0.91, 0.84, 0.69 and 0.59, the misses mostly on reserve in the first
/// three; 207 to 224 drafted rookies a year, undrafted ones 32 to 67).
/// With the class model's (`PIPELINE.rookie_protection`, 9, 6, 4, 2.5,
/// 1.5, 1, 0.5) the world kept 0.79, 0.71, 0.63 and 0.39 of rounds four to
/// seven and sent 34 picks to practice squads (real 10 to 22); with these
/// 0.84, 0.80, 0.71 and 0.55, 20 picks on squads, 209 drafted rookies and
/// 63 undrafted ones on 53s in week 1. Proposed, not confirmed.
pub const CUT_PATIENCE: [f64; 9] = [0.0, 9.0, 7.0, 5.0, 4.5, 3.5, 3.0, 2.5, 0.0];

/// The front office's own ranking for the cut, before its coaches' calls:
/// its grade, camp, tape and rust, how he works in the week (`character`),
/// a rookie deal's patience, last year's starter, youth, a veteran backup's cost, the GM's biases, the owner's
/// pet and a man hurt in camp.
pub(crate) fn desk_scores(w: &World, t: usize) -> Vec<(usize, f64)> {
    let year = w.year;
    let mut keep: Vec<(usize, f64)> = Vec::new();
    for &i in &w.clubs[t].roster {
        let p = &w.people[i];
        let c = p.pro.as_ref().unwrap();
        if c.status == Status::Reserve {
            continue;
        }
        let pos = p.player.position;
        let seasons = c.seasons.iter().filter(|s| s.games > 0).count() as u32;
        let first = c.seasons.iter().all(|s| s.year == year);
        let adjusting = if first {
            -4.0
        } else if c.new_team {
            -1.0
        } else {
            0.0
        };
        let camp = 0.2 * adjusting + (p.player.personality.competitiveness - 10.0) * 0.03;
        // The preseason tape (proposed, not confirmed: a grade 10 points
        // above average over a full game's snaps is worth 1.5 points).
        let (g, n) = c.preseason;
        let tape = if n > 0.0 { clamp(0.15 * (g / n - 60.0) * (n / 60.0).min(1.0), -3.0, 3.0) } else { 0.0 };
        let seen = grade(w, t, i) + camp + tape - 3.0 * (1.0 - c.sharpness);
        let round = c.draft.map_or(9, |x| x.1);
        let protection = if seasons + c.ps_seasons < 3 && round <= 8 { CUT_PATIENCE[round as usize] } else { 0.0 };
        let starter = c.seasons.iter().any(|s| s.year == year - 1 && s.team == Some(t) && s.starts_all() >= 8);
        let youth = if pos.is_specialist() { 0.0 } else { 0.3 * (27.0 - p.player.age as f64) };
        let ovr = p.player.overall();
        let cost = if seasons >= 4 && ovr < crate::career::NFL_LEVELS.starter {
            (0.5 * (seasons as f64 - 3.0)).min(3.0)
        } else {
            0.0
        };
        // The GM's biases (3.1 sunk cost, 3.2 impatience, 3.3 "not my
        // guy") and the owner's pet (3.12).
        let gm = &w.clubs[t].office.gm;
        let mut bias = 0.0;
        if c.contract
            .as_ref()
            .is_some_and(|k| k.team == t && k.signed >= gm.since && k.apy() > money::price_cap(year) * 0.03)
        {
            bias += 2.0 * gm.sunk_cost;
        }
        if let Some((dy, r, _, dt)) = c.draft
            && dt == t
        {
            if r <= 3 && seasons >= 2 && ovr < crate::career::NFL_LEVELS.starter {
                bias -= 2.0 * gm.impatience;
            }
            if !gm.drafted(dy) {
                bias -= 2.0 * gm.not_my_guy;
            }
        }
        if w.clubs[t].office.owner.pet == Some(i) {
            bias += 10.0;
        }
        // Hurt in camp and not vested (`games::record_preseason`): a
        // borderline player out for half the season loses his place
        // (proposed, not confirmed: 2 points).
        let hurt = if c.out_weeks >= 6 { 2.0 } else { 0.0 };
        // His salary is owed for the season once he plays the opener here.
        let lock = if ovr < crate::career::NFL_LEVELS.starter { release::lock_cost(w, i, w.today) } else { 0.0 };
        // Two men who play alike: the one who works stays.
        let work = super::character::stays(w, t, i);
        keep.push((i, seen + work + protection + if starter { 3.0 } else { 0.0 } + youth - cost + bias - hurt - lock));
    }
    keep
}

/// The fewest men a club keeps at a position at the cut: every starter and
/// rotation man and one backup behind them (a specialist alone), so a game
/// day can be dressed. Real 53s in week 1 of 2021-2025 (nflverse weekly
/// rosters, 160 club-seasons) carry at the tenth percentile 2 quarterbacks,
/// 3 backs, 5 receivers, 3 tight ends, 3 tackles and 4 interior linemen,
/// 3 safeties; the front and the corners sit near it (the source's edge and
/// linebacker labels mix 3-4 and 4-3 outside linebackers). Below the
/// modern limit the share of it (`depth_slots`' roster times limit over
/// 53) caps it, the starters and rotation at the least. Before, each
/// position kept exactly its `depth_slots` roster, which adds up to 53, so
/// every club carried the same 53 by position: a club kept a weak man at a
/// thin spot and cut a better one at a deep spot, and a drafted rookie at
/// a deep spot went for an undrafted one at a thin spot (seed 661, 2025:
/// cut fourth to sixth-round picks rated 70.3 to 71.1 on average, kept
/// undrafted rookies 69.7). Proposed, not confirmed.
pub(crate) fn keep_fewest(pos: Position, limit: usize) -> usize {
    let s = depth_slots(pos);
    if pos.is_specialist() {
        return s.roster;
    }
    (s.starters + s.rotation + 1).min(s.roster * limit / 53).max(s.starters + s.rotation)
}

/// The most men a club keeps at a position at the cut: two past its usual
/// count (`depth_slots`' roster, the share of the limit), the quarterbacks
/// and specialists at it. Real week 1 53s of 2021-2025 carry at the
/// ninetieth percentile 3 quarterbacks, 5 backs, 7 receivers, 4 tight ends,
/// 6 tackles, 6 interior linemen, 6 defensive tackles, 8 corners and 5
/// safeties, and 8 receivers or corners at the most; 4 quarterbacks once
/// in 160. Proposed, not confirmed.
pub(crate) fn keep_most(pos: Position, limit: usize) -> usize {
    let usual = depth_slots(pos).roster * limit / 53;
    if pos == Position::QB || pos.is_specialist() { usual.max(keep_fewest(pos, limit)) } else { usual + 2 }
}

/// The league on cutdown morning as every club's cut reads it (each club
/// cuts against the league as it stood that morning, as with the coaches'
/// marks): each position's typical last man, over the clubs the mean of
/// each club's read of its man at the position's usual count there
/// (`depth_slots`' roster). A man's place in the best of the rest is his
/// score over his position's, so a club weighs a corner and a guard on one
/// scale: the ratings' levels differ by position, and on raw scores the
/// best of the rest went to tackles, guards and receivers (seed 661, 2025:
/// 5.0, 5.5 and 6.8 a club against a real 4.2, 5.1 and 5.9) and corners
/// went short (4.8 against 6.2).
pub(crate) struct CutMarks {
    last: [f64; POSITION_COUNT],
}

impl CutMarks {
    pub(crate) fn read(w: &World) -> CutMarks {
        let year = w.year;
        let mut sum = [0.0; POSITION_COUNT];
        let mut clubs = [0u32; POSITION_COUNT];
        for t in 0..w.clubs.len() {
            if !super::franchise::active_in(w, t, year) {
                continue;
            }
            let mut by: Vec<Vec<f64>> = vec![Vec::new(); POSITION_COUNT];
            for &i in &w.clubs[t].roster {
                let Some(c) = w.people[i].pro.as_ref() else { continue };
                if c.status == Status::Reserve || c.out_weeks > 0 {
                    continue;
                }
                by[w.people[i].player.position.index()].push(grade(w, t, i));
            }
            for pos in Position::ALL {
                let v = &mut by[pos.index()];
                v.sort_by(|a, b| b.same_cmp(a));
                let usual = depth_slots(pos).roster * w.rules.nfl_roster as usize / 53;
                if let Some(&g) = v.get(usual.max(1) - 1) {
                    sum[pos.index()] += g;
                    clubs[pos.index()] += 1;
                }
            }
        }
        let mut last = [0.0; POSITION_COUNT];
        for k in 0..POSITION_COUNT {
            last[k] = if clubs[k] > 0 { sum[k] / clubs[k] as f64 } else { 0.0 };
        }
        CutMarks { last }
    }
}

/// The staff's cut from its ranking (see `cutdown`): the 53 kept, the
/// practice squad and the players released, read against the league as it
/// stands now.
pub(crate) fn cut_split(w: &World, t: usize, keep: &[(usize, f64)]) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    cut_split_at(w, t, keep, &CutMarks::read(w))
}

/// `cut_split` against the league as it stood on cutdown morning: each
/// position's fewest first (`keep_fewest`), then the best of the rest by
/// each man's score over his position's typical last man (`CutMarks`), up
/// to each position's most (`keep_most`); then the squad, young players and
/// the veterans the rules allow, within `SQUAD_REACH` of the line on the
/// same scale.
pub(crate) fn cut_split_at(
    w: &World,
    t: usize,
    keep: &[(usize, f64)],
    marks: &CutMarks,
) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let year = w.year;
    let limit = w.rules.nfl_roster as usize;
    let ps = w.rules.nfl_practice_squad as usize;
    let pos_of = |i: usize| w.people[i].player.position;
    let over = |&(i, v): &(usize, f64)| (i, v - marks.last[pos_of(i).index()]);
    let mut chosen: Vec<usize> = Vec::new();
    let mut on = [0usize; crate::positions::POSITION_COUNT];
    for pos in Position::ALL {
        let n = keep_fewest(pos, limit);
        chosen.extend(keep.iter().filter(|x| pos_of(x.0) == pos).take(n).map(|x| x.0));
        on[pos.index()] = chosen.iter().filter(|&&i| pos_of(i) == pos).count();
    }
    let mut rest: Vec<(usize, f64)> = keep.iter().map(over).collect();
    rest.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    for &(i, _) in &rest {
        if chosen.len() >= limit {
            break;
        }
        let pos = pos_of(i);
        if !chosen.contains(&i) && on[pos.index()] < keep_most(pos, limit) {
            chosen.push(i);
            on[pos.index()] += 1;
        }
    }
    let value: std::collections::HashMap<usize, f64> = rest.iter().copied().collect();
    let (places, most) = squad::veteran_places(year);
    let young = |i: usize| squad::squad_eligible(w.people[i].pro.as_ref().unwrap(), w.people[i].player.age);
    let healthy = |i: usize| w.people[i].pro.as_ref().is_some_and(|c| c.out_weeks == 0);
    let cut_line = chosen.iter().map(|i| value[i]).fold(f64::MAX, f64::min);
    // The practice squad: young players with at most two seasons on a
    // roster, close to the line (the era's size; none before 1989),
    // and from 2014 a few veterans in the places the rules open to
    // them (`squad::veteran_places`).
    // Each position's places first, then any spot but a quarterback's or a
    // specialist's (minor bug 122, `squad::squad_places`).
    let mut squad: Vec<usize> = Vec::new();
    let mut vets = 0;
    let mut on = [0usize; crate::positions::POSITION_COUNT];
    // One healthy IPP player not kept on the 53 takes his own place (B25);
    // any other goes through the tests below, in an ordinary place.
    if let Some(&(i, _)) = keep.iter().find(|&&(i, _)| !chosen.contains(&i) && squad::ipp_place(w, i) && healthy(i)) {
        squad.push(i);
    }
    for strict in [true, false] {
        for &(i, v) in &rest {
            if chosen.contains(&i) || squad.contains(&i) || !squad::cut_room(w, &squad, i) {
                continue;
            }
            let c = w.people[i].pro.as_ref().unwrap();
            let pos = pos_of(i);
            let young = young(i);
            let vet = !young && vets < places && c.accrued <= most;
            let eligible = (young || vet) && v >= cut_line - SQUAD_REACH && c.out_weeks == 0;
            if eligible && squad::squad_fits(w, t, pos, on[pos.index()], ps, strict) {
                squad.push(i);
                on[pos.index()] += 1;
                vets += usize::from(vet);
            }
        }
    }
    let cut = keep.iter().map(|x| x.0).filter(|i| !chosen.contains(i) && !squad.contains(i)).collect();
    (chosen, squad, cut)
}

/// How far under the cut line (in a man's score over his position's
/// typical last man) a club still keeps a man for its practice squad (the
/// 7 points of before, on the new scale).
pub const SQUAD_REACH: f64 = 7.0;

/// Cutdown day (the class model's camp battle, on people): everyone at a
/// position is ranked on what the staff sees (its read of him, rust and a
/// first camp at the level), a rookie deal buys patience (`CUT_PATIENCE`,
/// for three years), last year's starter keeps an edge, teams lean young,
/// a veteran backup costs more than a rookie who plays as well and a man
/// his coaches would release loses ground (`coaches_word`). Each position
/// keeps its fewest, the best of the rest fill the 53 up to each one's
/// most (`cut_split_at`); young players close to the line are cut for the
/// practice squad and the rest are released. A man the rules send through
/// waivers goes on the wire before he signs with the squad, so another
/// club can claim him (`ProCareer::squad_for`).
pub(crate) fn cutdown(w: &mut World, d: Date) {
    let year = w.year;
    // Every club cuts on the same day, against the league as it stood that
    // morning.
    let marks = LevelMarks::nfl(w);
    let league = CutMarks::read(w);
    for t in 0..w.clubs.len() {
        if !super::franchise::active_in(w, t, year) {
            continue;
        }
        let keep = cut_scores_at(w, t, Some(&marks));
        // Your cut is yours (lane 10): your plan, and the staff's for
        // whatever you left open.
        let (chosen, squad, cut) = super::front_office::roster::seat_cutdown(w, t, &keep, &league)
            .unwrap_or_else(|| cut_split_at(w, t, &keep, &league));
        if super::front_office::club(w) == Some(t) {
            tell_cutdown(w, d, &chosen, &squad, &cut);
            super::front_office::report::club(
                w,
                t,
                super::front_office::Duty::Cutdown,
                None,
                format!(
                    "Cut the roster to {}: {} released, {} kept on the practice squad",
                    chosen.len(),
                    cut.len(),
                    squad.len()
                ),
                "by the camp and preseason tape and the coaches' calls, and the best young men kept on the squad"
                    .to_string(),
                super::front_office::report::Door::to(
                    "fo_moves",
                    "Take the cutdown back next year, or sign a released man",
                ),
            );
        }
        for i in chosen {
            // Kept while hurt in camp: injured reserve once the cutdown is
            // done; at your club your medical staff recommends it and you
            // decide (minor bug 73).
            let name = w.nfl[t].name;
            let you = super::front_office::reserve::you_decide(w, i);
            let p = &mut w.people[i];
            let c = p.pro.as_mut().unwrap();
            c.status = Status::Roster;
            // The in-season rule (`games::ir_due`): out past the list's
            // shortest stay and a week.
            let due = games::ir_due(c.out_days.max(c.out_weeks * 7), year);
            if due && you {
                let weeks = c.out_weeks;
                super::front_office::reserve::recommend(w, i, weeks);
            } else if due {
                let weeks = c.out_weeks;
                c.status = Status::Reserve;
                c.pup = false;
                let age = p.row_age();
                p.note(format!(
                    "Placed on injured reserve by the {name} at {age} after the cutdown (about {weeks} weeks)."
                ));
            }
        }
        for i in squad {
            // A man the rules send through waivers goes on the wire first,
            // and signs with the squad once he clears (`squad_for`,
            // `market::claims`); a vested veteran and a man in the IPP's
            // own place sign at once.
            if market::waivable(w, i, d) && !squad::ipp_place(w, i) {
                release_with(
                    w,
                    i,
                    d,
                    "cut at the final cutdown, for the practice squad",
                    false,
                    true,
                    DeadWhy::PracticeSquad,
                );
                w.people[i].pro.as_mut().unwrap().squad_for = Some(t);
                continue;
            }
            // A practice squad deal replaces his roster contract (real: a
            // weekly salary about a quarter of the rookie minimum's); a
            // bonus already paid stays on the cap.
            pay::settle(w, i, d);
            let c = w.people[i].pro.as_mut().unwrap();
            if let Some(old) = c.contract.take_if(|k| k.kind != money::Kind::PracticeSquad) {
                let (now, later) = old.dead_if_cut(year, d, true);
                let id = w.people[i].player.id;
                w.clubs[t].add_dead(year, now.max(0.0), id, DeadWhy::PracticeSquad);
                w.clubs[t].add_dead(year + 1, later, id, DeadWhy::PracticeSquad);
                pay::owe(w, i, t, &old, d);
                let terms = money::Terms::flat(1, pay::squad_season(w, t));
                let deal = money::build(t, money::Kind::PracticeSquad, year, &terms);
                w.people[i].pro.as_mut().unwrap().contract = Some(deal);
            }
            let c = w.people[i].pro.as_mut().unwrap();
            if c.status != Status::PracticeSquad {
                c.ps_seasons += 1;
            }
            c.status = Status::PracticeSquad;
            let name = possessive(w.nfl[t].name);
            let p = &mut w.people[i];
            let age = p.row_age();
            p.note(format!("Cut from the {name} roster at {age}, he stayed on the practice squad."));
        }
        for i in cut {
            // Waived/injured: unclaimed, he reverts to the club's injured
            // reserve for the year, with no return (real rule; a club
            // seldom claims a man who can't play now). A settlement is only
            // for a man soon fit to play elsewhere, who takes his release
            // and a few weeks' pay for it, so it goes by the list's own
            // rule (`games::ir_due`). Real week 1 lists of 2022-2025
            // (nflverse weekly rosters): 5.6 men a club, 2.4 of them with
            // no NFL season or off a practice squad the year before, and
            // three in four never back on a 53 that year.
            let out = w.people[i].pro.as_ref().map_or(0, |c| c.out_days.max(c.out_weeks * 7));
            if games::ir_due(out, year) {
                let name = w.nfl[t].name;
                let p = &mut w.people[i];
                let age = p.row_age();
                let c = p.pro.as_mut().unwrap();
                c.status = Status::Reserve;
                c.pup = false;
                c.ir_out = true;
                p.note(format!(
                    "Waived/injured by the {name} at {age}; unclaimed, he reverted to their injured reserve for the season."
                ));
                continue;
            }
            squad::settle_injury(w, t, i);
            cut_by_club(w, i, d, "cut at the final cutdown");
        }
    }
}

/// Your cutdown in one line (lane 10): how many went where, which of them
/// were your calls, and the best players let go, linked.
fn tell_cutdown(w: &mut World, d: Date, chosen: &[usize], squad: &[usize], cut: &[usize]) {
    use super::front_office::roster::Cut;
    let plan = &w.front_office.roster.plan;
    let yours = |list: &[usize], c: Cut| {
        list.iter().filter(|&&i| plan.iter().any(|x| x.0 == w.people[i].player.id && x.1 == c)).count()
    };
    let calls = [yours(chosen, Cut::Keep), yours(squad, Cut::Squad), yours(cut, Cut::Release)];
    let mut best: Vec<usize> = cut.to_vec();
    best.sort_by(|&a, &b| market::consensus(w, b).same_cmp(&market::consensus(w, a)));
    best.truncate(3);
    let names: Vec<String> = best.iter().map(|&i| describe(w, i)).collect();
    let mut text = format!("Your 53 is set: {} cut and {} kept on the practice squad.", cut.len(), squad.len());
    let n: usize = calls.iter().sum();
    if n > 0 {
        text += &format!(
            " Your own calls: {} kept, {} to the squad, {} cut; the staff made the rest.",
            calls[0], calls[1], calls[2]
        );
    } else {
        text += " Your staff made every call.";
    }
    if !names.is_empty() {
        text += &format!(
            " Among those let go: {}. Those with fewer than four seasons are on waivers until noon tomorrow; the veterans are free agents now.",
            names.join(", ")
        );
    }
    super::front_office::tell_about(w, d, text, false, &best);
}

/// Black Monday for the front offices (topic 7): the fans' verdict on the
/// season and the owner's trust in his GM. The owner's call on the GM comes
/// after the coaches' firings (`office::gm_review`).
pub(crate) fn black_monday(w: &mut World) {
    let year = w.year;
    // Termination pay is claimed, or its room comes back.
    release::claim_day(w);
    // The books close on the regular season: what is left carries over. A
    // club awarded but not playing yet had no cap to leave unused.
    for t in super::franchise::active_teams_in(w, year) {
        w.clubs[t].unused = Some((year, space(w, t, year).max(0.0)));
    }
    office::fan_year(w);
    // The last week's checks and games, then what the season earned him.
    let today = w.today;
    pay::day(w, today);
    market::settle_incentives(w);
    let out: Vec<usize> = w
        .nfl_season
        .as_ref()
        .map_or(Vec::new(), |s| (0..s.seed.len()).filter(|&t| s.active[t] && s.seed[t].is_none()).collect());
    market::futures(w, today, &out);
}

/// A week of the season for the lists: weeks on reserve and on the
/// practice squad, and your staff's returns of men already healed.
/// Injuries heal day by day (`heal_day`).
fn heal_week(w: &mut World) {
    let year = w.year;
    // The Tuesday after a regular-season Sunday.
    let today = w.today;
    let regular = w.dates.nfl_weeks.iter().any(|&s| today > s && today <= s.add(6));
    let pros: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).collect();
    for i in pros {
        let Some(c) = w.people[i].pro.as_mut() else { continue };
        let status = c.status;
        let team = c.team;
        let s = c.season_mut(year);
        match status {
            Status::Reserve => s.ir_weeks += 1,
            Status::PracticeSquad => s.ps_weeks += 1,
            _ => {}
        }
        if regular && team.is_some() && matches!(status, Status::Roster | Status::Reserve) {
            s.full_pay_weeks += 1;
        }
        // Your club with the duty at your staff also brings back one
        // already waiting healed (minor bug 73); every club brings a man
        // back the night he heals (`heal_day`).
        let c = w.people[i].pro.as_ref().unwrap();
        let pup = c.pup;
        if status == Status::Reserve
            && c.out_weeks == 0
            && !c.ir_out
            && let Some(t) = team
            && crate::world::front_office::seat_head_club(w, t)
            && !crate::world::front_office::reserve::you_decide(w, i)
            && (pup || w.clubs[t].ir_used < games::ir_returns_on(w) || crate::world::front_office::roster_lifted(w, t))
        {
            let d = w.today;
            back_from_reserve(w, i, t, pup, d);
        }
    }
}

/// Each night, after the day's games (B1): every injured pro is a day
/// closer, in season and out, NFL and the other leagues alike, and a man
/// who retired hurt heals too (the Tuesday rebuild and a loaded world's
/// first night count him, so a save plays on as the original). A player
/// healed today on injured reserve comes back while his team has returns
/// left (from 2012), else he waits out the season there; healed on the
/// reserve/PUP list he is back on the roster without using one. A save from
/// before keeps its weeks as days.
pub(crate) fn heal_day(w: &mut World, d: Date, y: &crate::calendar::YearDates) {
    let in_season = d >= y.cutdown.date && d <= y.super_bowl;
    if d.weekday() == crate::calendar::Weekday::Tue || w.hurt_pros.1 != Some(d.add(-1)) {
        let all =
            w.people.iter().filter(|p| p.pro.as_ref().is_some_and(|c| c.out_weeks > 0)).map(|p| p.player.id).collect();
        w.hurt_pros.0 = all;
    }
    w.hurt_pros.1 = Some(d);
    let mut list = std::mem::take(&mut w.hurt_pros.0);
    list.sort_unstable();
    list.dedup();
    let mut healed = Vec::new();
    list.retain(|&id| {
        let Ok(i) = w.people.binary_search_by_key(&id, |p| p.player.id) else { return false };
        let Some(c) = w.people[i].pro.as_mut() else { return false };
        if c.out_days == 0 && c.out_weeks > 0 {
            c.out_days = c.out_weeks * 7;
        }
        if c.out_days == 0 {
            return false;
        }
        c.out_days -= 1;
        c.out_weeks = c.out_days.div_ceil(7);
        if c.out_days == 0 && c.status == Status::Reserve {
            healed.push(i);
        }
        c.out_days > 0
    });
    w.hurt_pros.0 = list;
    for i in healed {
        let c = w.people[i].pro.as_ref().unwrap();
        let (pup, out) = (c.pup, c.ir_out);
        let Some(t) = c.team else { continue };
        // Placed before the cutdown: out for the season.
        if out {
            continue;
        }
        let returns = pup || (in_season && w.clubs[t].ir_used < games::ir_returns_on(w));
        // Your club's healed player waits for your word (minor bug 73), off
        // the PUP list too; nothing moves him without you.
        if crate::world::front_office::reserve::you_decide(w, i) {
            if returns || crate::world::front_office::roster_lifted(w, t) {
                crate::world::front_office::reserve::healed(w, i);
            }
            continue;
        }
        if !in_season {
            if pup {
                let c = w.people[i].pro.as_mut().unwrap();
                c.status = Status::Roster;
                c.pup = false;
            }
            continue;
        }
        if returns {
            back_from_reserve(w, i, t, pup, d);
        }
    }
}

/// A healed man back from injured reserve, using one of the season's
/// returns unless he was on the PUP list; a full roster lets its
/// lowest-rated healthy player at the deepest spot go.
fn back_from_reserve(w: &mut World, i: usize, t: usize, pup: bool, d: Date) {
    if !pup {
        w.clubs[t].ir_used += 1;
    }
    let c = w.people[i].pro.as_mut().unwrap();
    c.status = Status::Roster;
    c.pup = false;
    // Sandbox mode's roster limits: your club keeps everyone.
    let over =
        count(w, t, Status::Roster) > w.rules.nfl_roster as usize && !crate::world::front_office::roster_lifted(w, t);
    if over {
        // Room for him: the team lets its lowest-rated player go, how he
        // works and what it would owe him for nothing weighed in.
        let cut = w.clubs[t]
            .roster
            .iter()
            .copied()
            .filter(|&j| j != i && w.people[j].pro.as_ref().is_some_and(|c| c.status == Status::Roster))
            .min_by(|&a, &b| {
                let v = |j: usize| grade(w, t, j) + super::character::stays(w, t, j) + release::costs(w, j, d);
                v(a).same_cmp(&v(b))
            });
        if let Some(j) = cut {
            cut_by_club(w, j, d, "cut to make room for a player back from injured reserve");
        }
    }
}

/// The unsigned veteran's week (topic 1.3): he weighs his chance of a call
/// (his level against the last man on rosters at his position, the
/// injuries around the league) against his age, what he has earned, his
/// family's means and his love of the game. Most give up by midseason; a
/// few hold out for a call (proposed, not confirmed sizes).
fn unsigned_week(w: &mut World, d: Date) {
    let year = w.year;
    let mut floor = [f64::MAX; POSITION_COUNT];
    for t in 0..w.nfl.len() {
        for pos in Position::ALL {
            let s = depth_slots(pos);
            let list = &w.nfl[t].depth[pos.index()];
            if let Some(m) =
                list.iter().filter(|m| m.role != Some(PlayingTime::PracticeSquad)).nth(s.roster.saturating_sub(1))
            {
                floor[pos.index()] = floor[pos.index()].min(m.rating);
            }
        }
    }
    let pros: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            w.people[i].stage == Stage::Pro
                && w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent && !c.on_waivers)
                && !w.market.pending.iter().any(|x| x.person == i)
        })
        .collect();
    for i in pros {
        let seen = kicks::seen(w, i);
        let p = &mut w.people[i];
        let c = p.pro.as_mut().unwrap();
        c.weeks_unsigned += 1;
        // Out of football, he loses his edge (topic 1.2).
        let ethic = p.player.personality.work_ethic;
        c.sharpness = clamp(c.sharpness - 0.02 - 0.002 * (10.0 - ethic), 0.4, 1.0);
        let pos = p.player.position;
        let gap = seen - floor[pos.index()].min(99.0);
        let call = clamp(0.5 + gap / 8.0, 0.02, 0.95) * if pos == Position::QB { 1.3 } else { 1.0 };
        let age = p.player.age as f64;
        let love = p.player.personality.love_of_game;
        let rich = clamp(c.earnings / (money::price_cap(year) * 0.05), 0.0, 1.0);
        let weekly = clamp(
            0.03 + 0.05 * (1.0 - call) + 0.01 * (age - 28.0).max(0.0) + 0.02 * rich
                - 0.004 * (love - 10.0)
                - 0.01 * (1.0 - p.bg.money),
            0.005,
            0.4,
        );
        if p.rng.chance(weekly) {
            let weeks = c.weeks_unsigned;
            retire(w, i, d, &format!("unsigned for {}", crate::world::news::count(weeks, "week")));
        }
    }
}

/// He walks away: his career is written into his alumni record and he
/// leaves the league.
pub(crate) fn retire(w: &mut World, i: usize, d: Date, why: &str) {
    crate::world::stories::careers::retired(w, i);
    if w.people[i].pro.as_ref().is_some_and(|c| !c.seasons.is_empty()) {
        honors::hall_case(w, i);
    }
    // What old clubs still owe him is his, and what he earned to today.
    pay::owed_now(w, i);
    pay::settle(w, i, d);
    if w.people[i].pro.as_ref().is_some_and(|c| c.team.is_some()) {
        let year = w.year;
        let t = w.people[i].pro.as_ref().unwrap().team.unwrap();
        // A retiring player under contract leaves his bonus and this year's
        // checks on the cap; he walks away from the pay to come, guaranteed
        // or not (real).
        if let Some(k) = w.people[i].pro.as_mut().unwrap().contract.take() {
            let dead = k.dead_if_cut(year, d, d >= w.dates.june_1);
            let id = w.people[i].player.id;
            w.clubs[t].add_dead(year, dead.0 - k.guaranteed_left(year, d), id, DeadWhy::Retired);
            w.clubs[t].add_dead(year + 1, dead.1, id, DeadWhy::Retired);
        }
        w.clubs[t].roster.retain(|&x| x != i);
    }
    let p = &mut w.people[i];
    let age = p.row_age();
    p.note(format!("Retired at {age} ({why})."));
    p.stage = Stage::Done;
    if let Some(c) = p.pro.as_mut() {
        c.team = None;
        c.status = Status::FreeAgent;
    }
    if let Some(k) = p.pro.as_ref().and_then(|c| c.alumnus)
        && let Some(a) = w.alumni.get_mut(k)
    {
        a.pro = p.pro.clone();
        a.player = Some(crate::world::stored::KeptPlayer::new(&p.player));
        a.notes = p.notes.clone();
    }
    if w.logging() {
        w.log_why(crate::world::wlog::why::transaction(w, i, "retired", why));
    }
}

/// The season's end (the Super Bowl): seasons accrue and
/// each player decides whether to go on (the class model's retirement,
/// read on persons).
fn season_end(w: &mut World, d: Date) {
    let year = w.year;
    // The season's make rates, before anyone retires (realism audit item 18).
    kicks::set_rates(w);
    let pros: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).collect();
    let season_games = w.rules.nfl_games.max(1);
    // A season on the stand-in has no box scores: a player on a roster at
    // the end played the season, a starter started it.
    if !w.options.nfl_on_engine(year) {
        let games = if year >= 2021 { 17 } else { 16 };
        for t in 0..w.clubs.len() {
            for pos in Position::ALL {
                let starters = depth_slots(pos).starters;
                let list = w.clubs[t].depth.get(pos.index()).cloned().unwrap_or_default();
                for (slot, i) in list.into_iter().enumerate() {
                    let Some(c) = w.people[i].pro.as_mut() else { continue };
                    // A futures deal signed in January is for next season
                    // (an extension signed now for next season is not).
                    if c.contract.as_ref().is_some_and(|k| k.kind == money::Kind::Future && k.signed > year)
                        || c.seasons.last().is_some_and(|s| s.year == year && s.ps_weeks > 8)
                    {
                        continue;
                    }
                    let s = c.season_mut(year);
                    s.team = Some(t);
                    s.games = games;
                    s.starts = if slot < starters { games } else { 0 };
                }
            }
        }
    }
    // Pay went out week by week (`pay`): only what the last days left.
    pay::day(w, d);
    for &i in &pros {
        let p = &mut w.people[i];
        let c = p.pro.as_mut().unwrap();
        let held = c.held();
        let squad = c.status == Status::PracticeSquad;
        let s = c.season_mut(year);
        // Real (CBA Article 8): six or more regular-season games on full
        // pay status, active, inactive or on reserve, accrue a season. Before,
        // only games dressed counted, so a backup who dressed for 1-5 games or
        // a starter hurt in week 3 accrued nothing (minor bug 147: 233 free
        // agents a year against about 550). A file from before the weeks were
        // counted falls back on games; a man who dressed only in the playoffs
        // signed too late for one.
        let old_file = s.games == 0 && s.full_pay_weeks == 0 && s.playoffs.is_none() && !squad && s.ps_weeks == 0;
        let accrues = s.full_pay_weeks >= 6 || held && (s.games >= 6 || old_file);
        // A credited season (the pension's and the minimum's) needs three
        // games on full pay status (review of minor bug B36).
        let credits = s.full_pay_weeks >= 3 || held && (s.games >= 3 || old_file);
        // His season's row keeps the role he won, not only the one he had at
        // camp: half the games started make him a starter (minor bug 115: an
        // All-Pro who started the year behind someone read as a backup).
        let started = s.starts * 2 >= season_games;
        if accrues {
            c.accrued += 1;
        }
        if credits {
            c.credited += 1;
        }
        if started
            && let Some(h) = w.people[i].player.history.last_mut()
            && h.level == Level::NFL
        {
            h.playing_time = PlayingTime::Starter;
        }
    }
    // Where every man on a club stands at his position in the league, for the
    // men who weigh going on (`walks_away`). An open career's men and
    // quarterbacks still go by the rating itself.
    let places = (!w.open_development()).then(|| places(w, &pros));
    for (n, i) in pros.into_iter().enumerate() {
        let p = &w.people[i];
        let c = p.pro.as_ref().unwrap();
        let age = p.player.age as f64;
        let love = p.player.personality.love_of_game;
        let ovr = p.player.overall();
        let pos = p.player.position;
        if c.status == Status::FreeAgent {
            continue;
        }
        let (usual, mut standing) = match &places {
            Some(at) if pos != Position::QB => walks_away(pos, at[n]),
            _ if ovr >= 85.0 => (retire_age(pos), 0.35),
            _ if ovr >= 78.0 => (retire_age(pos), 0.6),
            _ => (retire_age(pos), 1.0),
        };
        let typical =
            usual + crate::lasting::years(&p.player) * 0.8 + (love - 10.0) * 0.2 - (p.player.wear - 6.0).max(0.0) * 0.3;
        if age > typical + 2.0 {
            standing += (1.0 - standing) * ((age - typical - 2.0) / 3.0).min(1.0);
        }
        // Pay still owed holds a man in the game (minor bug 147): real
        // players rarely walk away from a deal's next year (a retiring
        // player forfeits it and owes back unearned bonus), so a 29-year-old
        // star under a big deal retiring left $714M of dead money in one
        // year. Next year's pay as a share of the cap holds him, less as he
        // ages past his usual end, not at all four years past it (the size
        // of the hold is proposed, not confirmed).
        let owed =
            c.contract.as_ref().and_then(|k| k.year(year + 1)).map_or(0.0, |y| y.pay()) / money::price_cap(year + 1);
        let worn = clamp(1.0 - (age - typical) / 4.0, 0.0, 1.0);
        let hold = (-60.0 * owed * worn).same_exp();
        let chance = ((0.008 + 0.5 / (1.0 + (-(age - typical) / 1.3).same_exp())) * standing
            + (age - typical - 4.0).max(0.0) * 0.08)
            * hold;
        let roll = key_uniform(w.options.seed as u64 ^ 0x2E71 ^ (year as u64) << 32, p.player.id as u64);
        // A star who announced this as his last season keeps his word.
        let farewell = w.stories.careers.farewell_due(p.player.id, year);
        if roll < chance || farewell {
            retire(w, i, d, "end of the season");
        }
    }
}

/// Each man's place at his position among everyone on a club, best first, as
/// a share of the league's starting jobs there: 0.5 is the middle starter, 1
/// the last one.
fn places(w: &World, pros: &[usize]) -> Vec<f64> {
    let men: Vec<(Position, Option<f64>)> = pros
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            let on_a_club = p.pro.as_ref().is_some_and(|c| c.status != Status::FreeAgent);
            (p.player.position, on_a_club.then(|| p.player.overall()))
        })
        .collect();
    places_of(&men, super::franchise::active_teams_in(w, w.year).len())
}

/// `places` of these men, by position and rating (None: on no club, so he
/// counts for nobody and stands last), in a league of this many teams.
pub(crate) fn places_of(men: &[(Position, Option<f64>)], teams: usize) -> Vec<f64> {
    let mut ratings: Vec<Vec<f64>> = vec![Vec::new(); POSITION_COUNT];
    for &(pos, rating) in men {
        ratings[pos.index()].extend(rating);
    }
    for list in &mut ratings {
        list.sort_by(|a, b| b.same_cmp(a));
    }
    men.iter()
        .map(|&(pos, rating)| {
            let list = &ratings[pos.index()];
            let better = rating.map_or(list.len(), |mine| list.partition_point(|&r| r > mine));
            (better as f64 + 0.5) / (teams * depth_slots(pos).starters).max(1) as f64
        })
        .collect()
}

/// The usual age a man of a standard career walks away at, and how much of
/// the usual chance is his, by his `place` at his position (`places`). A man
/// with a starting job goes on at every position alike: of 100 real regulars 10
/// never play again at 29 or 30, 14 at 31 or 32 and 28 later, edge rushers 11,
/// 16 and 28 (nflverse, 2013 to 2025). A man without one goes at his
/// position's own age.
///
/// Until 2026-12-29 it was his rating, 78 and 85 at every position. A typical
/// starting tackle rates 84 and a typical starting edge rusher 78, so good
/// edge rushers walked away like men who couldn't find a job, 36 of 100 at 31
/// or 32 and 74 later, and men of 31 and older took 10 of 100 snaps (real 13;
/// `docs/trials/old-veterans.md`).
pub(crate) fn walks_away(pos: Position, place: f64) -> (f64, f64) {
    let own = retire_age(pos);
    let starts = clamp((LOST_JOB - place) / (LOST_JOB - 1.0), 0.0, 1.0);
    let usual = own + (own.max(STARTER_WALKS) - own) * starts;
    let stays = if place <= STAR {
        0.35
    } else if place <= 1.0 {
        0.35 + 0.25 * (place - STAR) / (1.0 - STAR)
    } else {
        1.0 - 0.4 * starts
    };
    (usual, stays)
}

/// The usual age a man with a starting job walks away at, where his position's
/// own isn't later. Proposed, not confirmed.
const STARTER_WALKS: f64 = 32.0;
/// The best quarter of the starters hardly ever stop (`walks_away`), and a man
/// half the league's jobs down the list has lost his. Proposed, not confirmed.
const STAR: f64 = 0.25;
const LOST_JOB: f64 = 1.5;

/// The usual age a player walks away at each position (the class model's).
fn retire_age(pos: Position) -> f64 {
    crate::career::retire_age(pos)
}

/// A team's possessive: "the Jaguars' camp", "the Washington Football Team's roster".
pub fn possessive(name: &str) -> String {
    if name.ends_with('s') { format!("{name}'") } else { format!("{name}'s") }
}

/// A short line on a pro for news and pages.
pub fn describe(w: &World, i: usize) -> String {
    let p = &w.people[i];
    let team = p.pro.as_ref().and_then(|c| c.team).map_or("free agent", |t| w.nfl[t].name);
    format!("{} ({}, {}, {})", p.name, p.player.position, p.player.age, team)
}

#[allow(dead_code)]
fn post(w: &mut World, d: Date, team: Option<usize>, loud: Loudness, text: String) {
    let mut e = Event::new(d, CalLevel::Nfl, Kind::Transfer, loud, text);
    if let Some(t) = team {
        e = e.team(t);
    }
    w.calendar.post(e);
}

/// What the league's clubs draft for (`league::demand_past`): each
/// position's share of the places they have to fill, past the men on no
/// club's books, the ones who have agreed to a deal and not signed it too.
pub fn demand(w: &World) -> [f64; POSITION_COUNT] {
    let free: Vec<(Position, f64, u32)> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.status == Status::FreeAgent)
        })
        .map(|i| (w.people[i].player.position, kicks::seen(w, i), w.people[i].player.age))
        .collect();
    crate::league::demand_past(&w.nfl, &free)
}
