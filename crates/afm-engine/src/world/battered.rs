//! A passer who keeps getting hit (Gen 2, D07): what each passer took this
//! season at every level, what last week's hits leave in his head today,
//! and the habit a beaten-up season can leave on a young man.
//!
//! In a game a sack or a hit as he throws moves only how long he holds the
//! ball and what his caller sends in next (`talk::Pulse::rattle`,
//! `calling::after_hit`). Here it is counted from the games' own plays, so
//! a game off the engine leaves nothing. No rating falls: what a bad year
//! can leave is one mild flaw (`craft::SCARS`), which is worked on like any
//! other. Every size is proposed, not confirmed.

use super::World;
use super::data::Division;
use super::season::key_uniform;
use super::stories::TeamKey;
use crate::attributes::Attr;
use crate::calendar::Date;
use crate::craft::{self, Craft};
use crate::game::rules::{TRAIT_STEP, trait_norm};
use crate::game::talk;
use crate::player::{Level, Player};
use crate::positions::Position;
use crate::same::Same;
use std::collections::BTreeMap;

/// Last week's hits stay with him this many days: a week's game, and a
/// Thursday before a Monday. A bye or a week out hurt clears them.
const WEEK: i32 = 11;
/// A level's usual count carries into the next season as this many games.
const USUAL_KEPT: f64 = 400.0;
/// Hits a team's passers take a game before a level has played (sacks and
/// hits as they throw; the engine's own NFL, FBS and high school games).
const USUAL: [f64; 3] = [5.0, 5.4, 5.2];
/// Dropbacks that make a man a starter this season: the NFL, college and
/// high school. About seven games' worth.
const STARTER: [u32; 3] = [230, 180, 120];
/// The rule reads men in their first seasons as a starter.
const YOUNG: u8 = 3;
/// The most hit fifth of a level's starters.
const TOP: f64 = 0.8;
/// Of the men the rule reads, about one in ten picks up a habit.
const SCAR: f64 = 0.10;
/// A level needs this many starters before its fifth means anything.
const FIELD: usize = 10;

/// A passer's season as the ones who hit him left it.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Season {
    pub season: i32,
    /// His level (`qb_job::grade`): each college division and each other
    /// league its own.
    pub grade: u16,
    pub dropbacks: u32,
    pub sacks: u32,
    /// Hits as he threw.
    pub hits: u32,
    /// His last game and how often he went down in it.
    pub last: Date,
    pub last_hits: u16,
    /// Seasons he has finished as a starter at this kind of level (high
    /// school, college, the pros).
    pub started: u8,
    /// The flaw a beaten-up season left or deepened (`Craft`'s index) and
    /// the season it came from: one a man, ever.
    pub scar: Option<(u8, i32)>,
}

impl Season {
    /// Every time he was put on the ground passing.
    pub fn taken(&self) -> u32 {
        self.sacks + self.hits
    }
    /// The share of his dropbacks he went down on.
    pub fn share(&self) -> f64 {
        self.taken() as f64 / self.dropbacks.max(1) as f64
    }
}

/// Every passer's season by player id, and how often a level's passers go
/// down in a team game: games and hits.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    pub men: BTreeMap<u32, Season>,
    usual: BTreeMap<u16, (f64, f64)>,
}

/// High school, the pros or college.
fn kind(grade: u16) -> usize {
    match grade {
        0 => 2,
        1 | 100.. => 0,
        _ => 1,
    }
}

/// The level his Composure is read against.
fn level_of(grade: u16) -> Level {
    match grade {
        0 => Level::HS,
        1 | 100.. => Level::NFL,
        g if g == 10 + Division::FBS as u16 => Level::FBS,
        g if g == 10 + Division::FCS as u16 => Level::FCS,
        _ => Level::SmallCollege,
    }
}

/// His Composure on his level's 1-20 scale, 10 typical.
fn composure(p: &Player, level: Level) -> f64 {
    (10.0 + (p.attributes.get(Attr::Composure) - trait_norm(level, Attr::Composure)) / TRAIT_STEP).clamp(1.0, 20.0)
}

impl Book {
    /// How often a level's passers go down in a team game.
    pub fn usual(&self, grade: u16) -> f64 {
        let u = self.usual.get(&grade).copied().unwrap_or_default();
        // Its first games are read against the level's own number.
        (u.1 + 20.0 * USUAL[kind(grade)]) / (u.0 + 20.0)
    }

    /// A team's game: `men` is each quarterback's dropbacks, sacks and hits
    /// as he threw.
    pub fn game(&mut self, grade: u16, season: i32, d: Date, men: &[(u32, [u32; 3])]) {
        if men.is_empty() {
            return;
        }
        let all: u32 = men.iter().map(|m| m.1[1] + m.1[2]).sum();
        let u = self.usual.entry(grade).or_default();
        *u = (u.0 + 1.0, u.1 + all as f64);
        if u.0 > 2.0 * USUAL_KEPT {
            *u = (u.0 / 2.0, u.1 / 2.0);
        }
        for &(id, [dropbacks, sacks, hits]) in men {
            let m = self.men.entry(id).or_default();
            if (m.season, m.grade) != (season, grade) {
                let started = if kind(m.grade) == kind(grade) { m.started } else { 0 };
                *m = Season { season, grade, started, scar: m.scar, ..Season::default() };
            }
            m.dropbacks += dropbacks;
            m.sacks += sacks;
            m.hits += hits;
            m.last = d;
            m.last_hits = (sacks + hits) as u16;
        }
    }

    /// What his last game leaves in his head on day `d`, as a share of a
    /// sack (`talk::carried`).
    pub fn carried(&self, id: u32, d: Date) -> f64 {
        let Some(m) = self.men.get(&id) else { return 0.0 };
        if !(1..=WEEK).contains(&m.last.days_to(d)) {
            return 0.0;
        }
        talk::carried(m.last_hits as f64 - self.usual(m.grade))
    }

    /// Every passer on a game team gets last week's hits for the game's day.
    pub fn mark(&self, team: &mut crate::game::GameTeam, d: Date) {
        for g in team.players.iter_mut().filter(|g| g.position == Position::QB) {
            g.battered = self.carried(g.id, d) as f32;
        }
    }

    /// Where he stands among his level's starters this season, 0 the least
    /// hit and 1 the most, with how many there are; None for a man who
    /// isn't one, or a level with too few.
    pub fn rank(&self, id: u32) -> Option<(f64, usize)> {
        let m = self.men.get(&id)?;
        if m.dropbacks < STARTER[kind(m.grade)] {
            return None;
        }
        let shares = self.starters(m.season, m.grade, 1.0);
        Some((place(&shares, m.share()), shares.len())).filter(|x| x.1 >= FIELD)
    }

    /// The shares of a level's starters, least hit first. `far` is how much
    /// of a season has been played.
    fn starters(&self, season: i32, grade: u16, far: f64) -> Vec<f64> {
        let least = far * STARTER[kind(grade)] as f64;
        let of = |m: &&Season| m.season == season && m.grade == grade && m.dropbacks as f64 >= least;
        let mut v: Vec<f64> = self.men.values().filter(of).map(|m| m.share()).collect();
        v.sort_by(f64::same_cmp);
        v
    }
}

/// The share of a level's starters hit less often than this.
fn place(sorted: &[f64], share: f64) -> f64 {
    sorted.partition_point(|&x| x < share) as f64 / (sorted.len() as f64 - 1.0).max(1.0)
}

/// The chance a beaten-up season leaves a habit on a man the rule reads:
/// about one in ten, more the more he was hit (`at`, his place among the
/// level's starters) and the further his Composure is under typical.
pub fn chance(at: f64, composure: f64) -> f64 {
    if at < TOP || composure >= 10.0 {
        return 0.0;
    }
    let hit = ((at - TOP) / (1.0 - TOP)).clamp(0.0, 1.0);
    let shaky = ((10.0 - composure) / 5.0).clamp(0.0, 1.0);
    SCAR * (0.5 + hit) * (0.5 + shaky)
}

/// After a game, with its lines booked: what each quarterback took.
pub(crate) fn after_game(w: &mut World, t: TeamKey, d: &super::qb_job::Day) {
    let (grade, season) = (super::qb_job::grade(w, t), w.season_of(w.today));
    let men: Vec<(u32, [u32; 3])> = (d.played.iter())
        .filter(|x| d.dressed(x.0))
        .map(|(id, x)| (*id, [x.dropbacks as u32, x.sacks as u32, x.hits as u32]))
        .collect();
    let today = w.today;
    w.battered.game(grade, season, today, &men);
}

/// The day's part: the January rule once a level's season is over (college
/// and high school after the title game, the pros after the Super Bowl),
/// and in December a word about your own young passer.
pub(crate) fn day(w: &mut World, d: Date) {
    let y = &w.dates;
    if d == y.title_game.add(5) {
        let s = y.season;
        season_over(w, s, |k| k != 0);
    }
    if let Some(s) = w.prev_dates.as_ref().filter(|p| d == p.super_bowl.add(1)).map(|p| p.season) {
        season_over(w, s, |k| k == 0);
        // Nobody else's last season is read again.
        w.battered.men.retain(|_, m| m.season >= s || m.scar.is_some() || m.started > 0 && m.season + 2 >= s);
    }
    if d == Date::ymd(w.dates.season, 12, 1) {
        warn(w);
    }
}

/// Is he in his first seasons as a starter? The pros go by their starts,
/// everyone below by the seasons counted here.
fn young(w: &World, i: usize, m: &Season) -> bool {
    if m.grade == 1
        && let Some(c) = &w.people[i].pro
    {
        return c.seasons.iter().filter(|s| s.year < m.season && s.starts_all() >= 8).count() < YOUNG as usize;
    }
    m.started < YOUNG
}

/// A level's season is over (`which` of high school 2, college 1 and the
/// pros 0). A young, shaky passer among the most hit may pick up a mild
/// habit from it, one a man ever; a man who carries such a habit and had
/// clean pockets this year loses a third of it.
fn season_over(w: &mut World, season: i32, which: impl Fn(usize) -> bool) {
    let mut grades: Vec<u16> =
        w.battered.men.values().filter(|m| m.season == season && which(kind(m.grade))).map(|m| m.grade).collect();
    grades.sort_unstable();
    grades.dedup();
    let key = (w.options.seed as u64) << 32 ^ (season as u64) << 8 ^ 0xBA77_E2ED;
    for g in grades {
        let shares = w.battered.starters(season, g, 1.0);
        let level = level_of(g);
        let least = STARTER[kind(g)];
        let of = |m: &Season| m.season == season && m.grade == g && m.dropbacks >= least;
        let men: Vec<(u32, Season)> = w.battered.men.iter().filter(|x| of(x.1)).map(|(id, m)| (*id, *m)).collect();
        for (id, m) in men {
            if let Some(x) = w.battered.men.get_mut(&id) {
                x.started = x.started.saturating_add(1);
            }
            let Some(i) = w.person_at(id) else { continue };
            if shares.len() < FIELD || w.people[i].player.position != Position::QB {
                continue;
            }
            let at = place(&shares, m.share());
            if let Some((c, _)) = m.scar {
                if at < 0.5
                    && let Some(c) = Craft::from_index(c as usize)
                {
                    craft::clean_year(&mut w.people[i].player, c);
                }
                continue;
            }
            let p = &w.people[i].player;
            if !young(w, i, &m) || key_uniform(key, id as u64) >= chance(at, composure(p, level)) {
                continue;
            }
            let draws = [key_uniform(key ^ 0x51, id as u64), key_uniform(key ^ 0x52, id as u64)];
            let Some(c) = craft::beaten_up(&mut w.people[i].player, draws) else { continue };
            if let Some(x) = w.battered.men.get_mut(&id) {
                x.scar = Some((c.index() as u8, season));
            }
            told(w, i, &m, c);
        }
    }
}

/// What a passer does since, in the words his page and his coach use.
pub fn habit(c: Craft) -> &'static str {
    match c {
        Craft::BackFoot => "He throws off his back foot now",
        Craft::FirstRead => "He doesn't get off his first read now",
        _ => "His eyes come down to the rush now",
    }
}

/// What his page says of the hits he took this season, or last once it is
/// over: "Hit on 31 of 100 dropbacks, the most in the conference." None for
/// a man who hardly played, or a season nobody counted.
pub fn line(w: &World, id: u32) -> Option<String> {
    let m = w.battered.men.get(&id)?;
    let now = w.season_of(w.today);
    if m.season < now - 1 || m.season < now && w.today.month() >= 8 || m.dropbacks < STARTER[kind(m.grade)] / 3 {
        return None;
    }
    let mut s = format!("Hit on {:.0} of 100 dropbacks", 100.0 * m.share());
    if let Some((at, _)) = w.battered.rank(id) {
        let level = match m.grade {
            0 => "in the country".to_string(),
            1 => "in the NFL".to_string(),
            100.. => "in the league".to_string(),
            g => {
                let d = Division::ALL.into_iter().find(|d| 10 + *d as u16 == g);
                format!("in {}", d.map_or("college", |d| if d == Division::FBS { "the FBS" } else { d.name() }))
            }
        };
        if at >= 1.0 {
            s.push_str(&format!(", the most {level}"));
        } else if most_in_conference(w, id, m) {
            s.push_str(", the most in the conference");
        } else if at >= TOP {
            s.push_str(&format!(", among the most {level}"));
        } else if at <= 1.0 - TOP {
            s.push_str(&format!(", among the fewest {level}"));
        }
    }
    s.push('.');
    // What it left on him is your staff's to say, of your own man.
    if let Some((c, season)) = m.scar
        && season == m.season
        && let Some(c) = Craft::from_index(c as usize)
        && let Some(i) = w.person_at(id)
        && w.people[i].player.craft.has(c)
        && w.seat_roster().contains(&i)
    {
        s.push_str(&format!(" {}.", habit(c)));
    }
    Some(s)
}

/// Nobody who starts in his conference went down on more of his dropbacks.
fn most_in_conference(w: &World, id: u32, m: &Season) -> bool {
    let of = |id: u32| -> Option<&str> {
        let p = &w.people[w.person_at(id)?];
        p.college.and_then(|c| w.programs.get(c)).map(|c| c.conference.as_str())
    };
    let least = STARTER[kind(m.grade)];
    let Some(conf) = of(id).filter(|_| kind(m.grade) == 1) else { return false };
    let mut rivals = 0;
    for (&o, x) in &w.battered.men {
        if o == id || x.season != m.season || x.grade != m.grade || x.dropbacks < least || of(o) != Some(conf) {
            continue;
        }
        rivals += 1;
        if x.share() >= m.share() {
            return false;
        }
    }
    rivals >= 4
}

/// At the whistle and the morning after your game of `date`: "Hit 11 times,
/// twice the usual." for a man who took enough to feel it in the next one,
/// unless a week off comes first.
pub fn after(w: &World, t: TeamKey, date: Date, taken: u32) -> Option<String> {
    let usual = w.battered.usual(super::qb_job::grade(w, t));
    let over = taken as f64 - usual;
    if over < 3.0 {
        return None;
    }
    let times = match taken as f64 / usual {
        x if x >= 2.75 => "three times the usual",
        x if x >= 1.75 => "twice the usual",
        _ => "well over the usual",
    };
    let next = super::plans::upcoming(w).into_iter().map(|n| date.days_to(n.date)).find(|&n| n > 0);
    let word = match next {
        Some(n) if n <= WEEK => " Expect him a little quicker with the ball next week.",
        Some(_) => " The week off clears it.",
        None => "",
    };
    Some(format!("Hit {taken} times, {times}.{word}"))
}

/// Your quarterback's coach tells you what the season left on your man.
fn told(w: &mut World, i: usize, m: &Season, c: Craft) {
    if !w.seat_roster().contains(&i) {
        return;
    }
    // His coach has seen it: it is on the Focus tab to work on.
    let id = w.people[i].player.id;
    let (code, today) = (c.index() as u8, w.today);
    if !w.seat_seen.iter().any(|s| s.id == id && s.code == code) {
        w.seat_seen.push(super::craft_work::Seen { id, code, day: today });
    }
    let name = w.people[i].name.clone();
    let body = vec![
        format!(
            "{name} went down on {} of {} dropbacks this season. {}, also when nobody is near him.",
            m.taken(),
            m.dropbacks,
            habit(c)
        ),
        "It isn't deep yet. It can be worked on: it's on his Focus tab. A year of clean pockets helps too.".to_string(),
    ];
    from_his_coach(w, i, format!("{name}: a habit from this season"), body);
}

/// In December, while there is time: your young passer is among the most
/// hit at his level.
fn warn(w: &mut World) {
    // With no game left there is nothing to protect him in: what the year
    // left on him is said once the season is over (`told`).
    if super::plans::next_game(w).is_none() {
        return;
    }
    let season = w.dates.season;
    for i in w.seat_roster().to_vec() {
        let id = w.people[i].player.id;
        let Some(m) = w.battered.men.get(&id).copied().filter(|m| m.season == season) else { continue };
        let far = 0.7;
        let shares = w.battered.starters(season, m.grade, far);
        if m.scar.is_some()
            || shares.len() < FIELD
            || (m.dropbacks as f64) < far * STARTER[kind(m.grade)] as f64
            || place(&shares, m.share()) < TOP
            || !young(w, i, &m)
            || !super::availability::can_play(w, i)
        {
            continue;
        }
        let name = w.people[i].name.clone();
        let body = vec![
            format!(
                "{name} is getting hit more than nearly anybody: he has gone down on {} of {} dropbacks. Young passers \
                 can pick up bad habits from a year like this.",
                m.taken(),
                m.dropbacks
            ),
            "What helps: a back or a tight end kept in, quicker calls, or a week off for him.".to_string(),
        ];
        from_his_coach(w, i, format!("{name} is taking a beating"), body);
    }
}

fn from_his_coach(w: &mut World, i: usize, subject: String, body: Vec<String>) {
    let from = super::folk::talks::position_coach_now(w, i).unwrap_or(usize::MAX);
    let d = w.today;
    super::ground::staff::memo(w, d, 9 * 60, from, subject, body, 1);
}
