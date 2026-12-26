//! The one door between the world and a grade: it lays what anyone can see
//! of a man on his card. His position, his birthday, his stat lines, his
//! film, his teams' scores, his test day and his awards go through it, and
//! nothing else may: no rating, no ceiling, no trait, no star count, and
//! nothing worked out from one.

use super::formula::{
    Award, Evidence, Grade, HEIGHT, M, NEVER_PLAYED, SEASONS, Season as Played, Table, Tests, WEIGHT, grade,
};
use super::season::{self, Season, level_of};
use crate::calendar::Date;
use crate::positions::Position;
use crate::world::data::Division;
use crate::world::records::{SeasonRecord, Stat, StatSet, from_line};
use crate::world::scouting::file::listed;
use crate::world::{Person, World};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// How many games the typical FBS team has played before a season in
/// progress counts as filmed for a man with no filmed season behind him
/// (proposed, not confirmed): before that the stat book says more.
const HALF_SEASON: f64 = 6.0;

/// What a roster listing adds to a man (`file::listing`), in inches and
/// pounds: until he is measured everyone reads him that much smaller
/// (proposed, not confirmed).
const LISTED_UP: [f64; 2] = [0.75, 6.0];

/// The national player of the year awards that count (the Lou Groza Award
/// says what a kicker's kicks already do).
const AWARDS: [&str; 7] = [
    "Davey O'Brien Award",
    "Doak Walker Award",
    "Biletnikoff Award",
    "John Mackey Award",
    "Outland Trophy",
    "Butkus Award",
    "Jim Thorpe Award",
];

/// The four distances the stat book counts field goals by.
const BANDS: [(Stat, Stat); 4] = [
    (Stat::FgAttU30, Stat::FgMadeU30),
    (Stat::FgAtt30s, Stat::FgMade30s),
    (Stat::FgAtt40s, Stat::FgMade40s),
    (Stat::FgAtt50, Stat::Fg50Made),
];

/// A measure as the stat book has it: what he did and his chances, good is
/// up. None for what the book doesn't keep.
fn from_book(m: M, r: &SeasonRecord, field_goals: &[f64; 4]) -> Option<[f64; 2]> {
    let s = |k: Stat| r.get(k);
    let (y, n) = match m {
        M::AirYards => (s(Stat::AirYds), s(Stat::Att)),
        M::SackSaved => (-s(Stat::Sacked), s(Stat::Pressured)),
        M::OverExpected => (s(Stat::Cmp) - s(Stat::XCmp), s(Stat::Att)),
        M::PressureRate => (-s(Stat::Pressured), s(Stat::Dropbacks)),
        M::Picked => (-s(Stat::Int), s(Stat::Att)),
        M::Missed => (s(Stat::ForcedMissed), s(Stat::Rush) + s(Stat::Rec)),
        M::RushTd => (s(Stat::RushTd), s(Stat::Rush)),
        M::YardsAfter => (s(Stat::Yaco), s(Stat::Rush)),
        M::YardsRoute => (s(Stat::RecYds), s(Stat::Routes)),
        M::TdRoute => (s(Stat::RecTd), s(Stat::Routes)),
        M::TargetsRoute => (s(Stat::Targets), s(Stat::Routes)),
        M::Separation => (s(Stat::SepSum), s(Stat::Targets)),
        M::PressureAllowed => (-s(Stat::PressuresAllowed), s(Stat::PbSnaps)),
        M::RunBlockWins => (s(Stat::RbWins), s(Stat::RbSnaps)),
        M::RushWins => (s(Stat::RushWins), s(Stat::RushSnaps)),
        M::SacksRush => (s(Stat::Sacks), s(Stat::RushSnaps)),
        M::LossTackles => (s(Stat::Tfl), s(Stat::SnapsDef)),
        M::Tackles => (s(Stat::Tackles), s(Stat::SnapsDef)),
        M::Stops => (s(Stat::Stops), s(Stat::SnapsDef)),
        M::BrokenUp => (s(Stat::Pbus) + s(Stat::Ints), s(Stat::CovSnaps)),
        M::BallPlays => (s(Stat::Pbus) + s(Stat::Ints), s(Stat::TgtAllowed)),
        M::TargetsSaved => (-s(Stat::TgtAllowed), s(Stat::CovSnaps)),
        M::GradeAll => (s(Stat::GradeSum), s(Stat::Graded)),
        M::KicksOver => (BANDS.iter().zip(field_goals).map(|(b, e)| s(b.1) - s(b.0) * e).sum(), s(Stat::FgAtt)),
        M::Touchbacks => (s(Stat::KickoffTb), s(Stat::Kickoffs)),
        M::PuntAverage => (s(Stat::PuntYds), s(Stat::Punts)),
        M::PuntInside => (s(Stat::PuntIn20), s(Stat::Punts)),
        _ => return None,
    };
    (n > 0.0).then_some([y, n])
}

/// The snaps a season counts by at a position (`snaps_are` in the tables).
fn snaps(pos: Position, r: &SeasonRecord) -> f64 {
    use Position::*;
    r.get(match pos {
        QB => Stat::Dropbacks,
        RB => Stat::Rush,
        WR | TE => Stat::Routes,
        OT | IOL => Stat::PbSnaps,
        EDGE | DT => Stat::RushSnaps,
        LB => Stat::SnapsDef,
        CB | S => Stat::CovSnaps,
        K => Stat::FgAtt,
        P => Stat::Punts,
        LS => Stat::SnapsSt,
    })
}

/// One of the last three seasons, ready to read.
struct One<'a> {
    year: i32,
    /// The season being played: its lines so far, in the order of the ids.
    /// A finished season's are in the stat book.
    running: Option<Vec<SeasonRecord>>,
    film: Option<Cow<'a, Season>>,
    /// Whether its film alone picks the filmed table.
    counts: bool,
    teams: Cow<'a, [[f32; 2]]>,
    /// What the typical FBS man at a position did by the stat book.
    typical: BTreeMap<(usize, M), f64>,
    field_goals: [f64; 4],
}

/// The three seasons a grade reads, as they stand today.
pub struct Past<'a> {
    w: &'a World,
    seasons: Vec<One<'a>>,
}

/// How strong the programs were in a season nobody kept the games of: its
/// points a game, and the schedule it played in the nearest season whose
/// games are still held (proposed, not confirmed).
fn from_points(w: &World, year: i32, near: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut v: Vec<Option<[f64; 2]>> = w
        .programs
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let s = p.seasons.iter().rev().find(|s| s.year == year)?;
            let g = f64::from(s.wins + s.losses);
            if g < 1.0 || s.points == [0, 0] {
                return None;
            }
            let schedule = near.get(k).map_or(0.0, |x| f64::from(x[1]));
            let margin = (f64::from(s.points[0]) - f64::from(s.points[1])) / g;
            Some([margin * g / (g + season::PULL) + schedule, schedule])
        })
        .collect();
    let (sum, n) = w
        .programs
        .iter()
        .zip(&v)
        .filter(|(p, _)| p.division == Division::FBS)
        .filter_map(|(_, s)| *s)
        .fold((0.0, 0.0), |t, s| (t.0 + s[0], t.1 + 1.0));
    let middle = if n > 0.0 { sum / n } else { 0.0 };
    v.iter_mut().map(|s| s.map_or([0.0; 2], |s| [(s[0] - middle) as f32, s[1] as f32])).collect()
}

impl<'a> Past<'a> {
    pub fn of(w: &'a World) -> Past<'a> {
        let running = w.college.as_ref().filter(|cs| cs.started && !cs.book.is_empty());
        let last = running.map(|cs| cs.year).or_else(|| w.stats.year_index.last().map(|x| x.0));
        let Some(last) = last else { return Past { w, seasons: Vec::new() } };
        let held = |year: i32| {
            [w.college.as_ref(), w.college_prev.as_ref()]
                .into_iter()
                .flatten()
                .find(|cs| cs.year == year && cs.games.iter().any(|g| g.played.is_some()))
        };
        let mut seasons: Vec<One> = Vec::with_capacity(SEASONS);
        for year in (last - SEASONS as i32 + 1..=last).rev() {
            let now = running.filter(|cs| cs.year == year);
            let film = match now {
                Some(cs) => w.draft_film.so_far(w, cs),
                None => w.draft_film.finished(year).map(Cow::Borrowed),
            };
            let teams: Cow<[[f32; 2]]> = match (&film, held(year)) {
                (Some(Cow::Borrowed(s)), _) => Cow::Borrowed(&s.teams),
                (Some(Cow::Owned(s)), _) => Cow::Owned(s.teams.clone()),
                (None, Some(cs)) => Cow::Owned(season::strengths(w, &cs.games)),
                (None, None) => {
                    let near = seasons.last().map_or(&[][..], |s| &s.teams[..]);
                    Cow::Owned(from_points(w, year, near))
                }
            };
            let counts = film.is_some()
                && now.is_none_or(|cs| {
                    let fbs = |t: usize| w.programs[t].division == Division::FBS;
                    let played = cs.games.iter().filter(|g| g.played.is_some());
                    let sides = played.flat_map(|g| [g.home, g.away]).filter(|&t| fbs(t)).count() as f64;
                    sides >= HALF_SEASON * w.programs.iter().filter(|p| p.division == Division::FBS).count() as f64
                });
            let running = now.map(|cs| {
                let mut rows: Vec<SeasonRecord> = cs
                    .book
                    .iter()
                    .filter(|(_, l)| l.games > 0)
                    .filter_map(|(id, l)| {
                        Some(SeasonRecord {
                            id,
                            year: year as i16,
                            division: w.programs[l.program].division,
                            pos: l.pos?,
                            program: l.program as u16,
                            games: l.games.min(255) as u8,
                            footprint: 0,
                            sos: 0.0,
                            s: StatSet::from(from_line(&l.line)),
                        })
                    })
                    .collect();
                rows.sort_unstable_by_key(|r| r.id);
                rows
            });
            let rows: &[SeasonRecord] = running.as_deref().unwrap_or_else(|| w.stats.year(year));
            let mut kicks = [[0.0; 2]; 4];
            for r in rows.iter().filter(|r| r.get(Stat::FgAtt) > 0.0) {
                for (t, (att, made)) in kicks.iter_mut().zip(BANDS) {
                    t[0] += r.get(att);
                    t[1] += r.get(made);
                }
            }
            let field_goals = kicks.map(|[n, y]| if n > 0.0 { y / n } else { 0.0 });
            let typical = typical_of(rows, &field_goals);
            seasons.push(One { year, running, film, counts, teams, typical, field_goals });
        }
        Past { w, seasons }
    }

    /// The last season's year.
    pub fn last(&self) -> Option<i32> {
        self.seasons.first().map(|s| s.year)
    }

    fn row<'b>(&'b self, one: &'b One, id: u32) -> Option<&'b SeasonRecord> {
        match &one.running {
            Some(v) => v.binary_search_by_key(&id, |r| r.id).ok().map(|k| &v[k]),
            None => {
                let mine = self.w.stats.by_player.get(&id)?;
                mine.iter().map(|&k| &self.w.stats.seasons[k as usize]).find(|r| i32::from(r.year) == one.year)
            }
        }
    }

    /// Whether the filmed table grades him: one of his seasons was filmed.
    fn filmed(&self, id: u32) -> bool {
        self.seasons.iter().any(|s| s.counts && s.film.as_ref().is_some_and(|f| f.filmed(id)))
    }

    /// A man's card and the table that reads it. `day` is draft day.
    pub fn card(&self, p: &Person, day: Date) -> (Evidence, &'static Table) {
        let (id, pos) = (p.player.id, p.player.position);
        let mut e = Evidence::blank(pos, years_old(p, day));
        let table = if self.filmed(id) { Table::film() } else { Table::book() };
        e.measures =
            table.at(pos).map_or_else(Vec::new, |t| t.measures.iter().map(|m| (m.m, [[0.0; 2]; SEASONS])).collect());
        for (k, one) in self.seasons.iter().enumerate() {
            let Some(r) = self.row(one, id) else { continue };
            let [team, schedule] = one.teams.get(r.program as usize).copied().unwrap_or_default().map(f64::from);
            let below = f64::from(u8::from(level_of(r.division) > 0));
            e.seasons[k] = Played { snaps: snaps(pos, r), team, schedule, below };
            for (m, seasons) in &mut e.measures {
                if let Some(x) = one.measure(r, pos, *m) {
                    seasons[k] = x;
                }
            }
        }
        // A man who never played still comes from somewhere: without a snap
        // the formula would read his level as the average FBS team's.
        if e.seasons.iter().all(|s| s.snaps <= 0.0)
            && let (Some(one), Some(t)) = (self.seasons.first(), p.college)
        {
            let [team, schedule] = one.teams.get(t).copied().unwrap_or_default().map(f64::from);
            let below = f64::from(u8::from(level_of(self.w.programs[t].division) > 0));
            e.seasons[0] = Played { snaps: NEVER_PLAYED, team, schedule, below };
        }
        e.tests = self.tests(p);
        e.awards = self.awards(id);
        (e, table)
    }

    /// His grade.
    pub fn grade(&self, p: &Person, day: Date) -> Option<Grade> {
        let (e, table) = self.card(p, day);
        grade(&e, table)
    }

    /// What he did on his test day; until then his size as his school lists
    /// it, without the inch and the pounds every listing adds.
    fn tests(&self, p: &Person) -> Tests {
        if let Some(&t) = self.w.draft_film.marks.get(&p.player.id) {
            return t;
        }
        let (height, weight) = listed(&p.player);
        let mut t: Tests = [None; 10];
        t[HEIGHT] = Some(height - LISTED_UP[0]);
        t[WEIGHT] = Some(weight - LISTED_UP[1]);
        t
    }

    fn awards(&self, id: u32) -> Vec<(u8, Award)> {
        let Some(last) = self.last() else { return Vec::new() };
        let kind = |name: &str| match name {
            "Heisman Trophy" => Some(Award::Heisman),
            a if AWARDS.contains(&a) => Some(Award::Other),
            _ => None,
        };
        let held = self.w.stats.honors.get(&id).into_iter().flat_map(|h| h.awards.iter().copied());
        // This season's, before they go on his record.
        let new = self.w.college.iter().flat_map(|cs| cs.awards.iter().filter(|a| a.1 == id).map(|a| (cs.year, a.0)));
        let mut v: Vec<(u8, Award)> = held
            .chain(new)
            .filter(|&(year, _)| year <= last && last - year < SEASONS as i32)
            .filter_map(|(year, name)| Some(((last - year + 1) as u8, kind(name)?)))
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

impl One<'_> {
    /// His rate at a measure against the typical man at `pos`, and his
    /// chances: from the film where the season was filmed, else from the
    /// stat book. A season at another position counts too.
    fn measure(&self, r: &SeasonRecord, pos: Position, m: M) -> Option<[f64; 2]> {
        if let Some(f) = &self.film
            && let Some([rate, n]) = f.rate(r.id, m)
        {
            return Some([rate - f.typical(pos, m)?, n]);
        }
        let [y, n] = from_book(m, r, &self.field_goals)?;
        Some([y / n - self.typical.get(&(pos.index(), m))?, n])
    }
}

/// What the typical FBS man at each position did, all of them together, at
/// every measure of either table the stat book keeps.
fn typical_of(rows: &[SeasonRecord], field_goals: &[f64; 4]) -> BTreeMap<(usize, M), f64> {
    let lists: Vec<Vec<M>> = Position::ALL
        .iter()
        .map(|&pos| {
            let mut v: Vec<M> = [Table::film(), Table::book()]
                .iter()
                .filter_map(|t| t.at(pos))
                .flat_map(|t| t.measures.iter().map(|m| m.m))
                .collect();
            v.sort_unstable();
            v.dedup();
            v
        })
        .collect();
    let mut sums: BTreeMap<(usize, M), [f64; 2]> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.division == Division::FBS) {
        let pos = r.pos.index();
        for &m in &lists[pos] {
            if let Some([y, n]) = from_book(m, r, field_goals) {
                let t = sums.entry((pos, m)).or_default();
                t[0] += y;
                t[1] += n;
            }
        }
    }
    sums.into_iter().map(|(k, [y, n])| (k, y / n)).collect()
}

/// A test day's numbers as the card has them.
pub(super) fn marks(c: &crate::body::Combine, b: &crate::body::Body) -> Tests {
    // A test day kept from before the split was has none (0).
    let split = (c.split > 0.0).then_some(c.split);
    let [forty, vertical, broad, cone, shuttle, bench, height, weight, arm] =
        [c.forty, c.vertical, c.broad, c.cone, c.shuttle, c.bench, b.height, b.weight, b.arm].map(Some);
    [forty, split, vertical, broad, cone, shuttle, bench, height, weight, arm]
}

/// His age in years on a day, from his birthday; without one, a boy on time
/// for his class.
fn years_old(p: &Person, day: Date) -> f64 {
    let born = if p.born == crate::calendar::born::UNKNOWN { Date::ymd(p.class_of - 18, 3, 1) } else { p.born };
    f64::from(born.days_to(day)) / 365.25
}
