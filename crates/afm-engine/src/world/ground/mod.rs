//! Ground, the offseason game (`docs/design/ground.md`). Lane G1a: the
//! areas and the map's data (`areas`). Lane G1b: the
//! people on your ground (`people`), one memory per person and holder
//! (`memory`) and standing on the four-level ladder (`standing`), with
//! day one read from the world's 30 years and your roots. Lane G7: people
//! in full (families, junior college and prep coaches, other college
//! staffs, trainers and 7v7 men with their kids, counselors with names),
//! the older stores reading through the one memory (`stores`), word that
//! travels (`word`), jobs that carry standing (`jobs`) and each person's
//! page (`card`).
//! Lane G3: your week (`week`): the meeting at the map, road days,
//! trips, the ledger, the day's calls and the beats.
//! Lane G4: news in order of standing (`news`), leads and their
//! blanks (`leads`), and finds, blooms, setbacks and misses (`finds`),
//! for your seat.
//! Lane G6: the offseason campaign (`campaign`): goals in February, the
//! race through spring, a verdict in August, your first offseason's guide
//! and the ground report's data.
//! Lane G11b: favors (`favors`), the economy of placing kids, switched off
//! with `WorldOptions.favors`.
//! Lane G5: the week's scenes played (`scenes`): the school visit, the
//! calls, your campus and the coaches' side, on the built scenes.
//! Lane G10: your staff's ground and the assistant seat (`staff`): your
//! men's areas on the map, each man's ground and mood, losing a man,
//! hiring for ground, and the assistant's desk.
//! Lane G9: the race (`ai`, `race`): every other program works its ground
//! by the same rules (areas, road days, calls, standing that builds and
//! fades) and its board reads what its people know; your seat sees the
//! race in signs (sheets, polos, what coaches tell you), rival recruiters
//! as people, wavering commits, claims that settle, rumors.
//! Lane DL1 (the developer's loop): people name the projection
//! (`projection`): every teller reads a kid two ways, what he is and what
//! he'll be, and says why when he claims the second.
//! Lane NR3 (national recruiting): your coaching tree (`tree`): your old
//! players and the men who learned under you call you about their kids
//! from wherever they coach, and the tree grows by itself.
//!
//! The store is sparse: only your seat's holders (your program, you and
//! your staff's men) keep memories, and only with people someone has dealt
//! with. Every other program's ground is read from its pipelines, its
//! footprint and its coaches' ties when asked (`standing::derived`); since
//! lane G9 the AI's own work sits on top of that in `Ground.ai`.

pub mod ai;
pub mod areas;
pub mod campaign;
pub mod card;
pub mod channels;
pub mod circuit;
pub mod favors;
pub mod finds;
pub mod from_away;
pub mod jobs;
pub mod leads;
pub mod memory;
pub mod movers;
pub mod news;
pub mod people;
pub mod pile;
pub mod power;
pub mod projection;
pub mod race;
pub mod scenes;
pub mod staff;
pub mod standing;
pub mod stores;
pub mod tree;
pub mod week;
pub mod window;
pub mod word;

pub use memory::{Memory, Moment};
pub use people::{Holder, Who};
pub use standing::Level;

use crate::calendar::Date;

/// A summer head coach inherits the coordinator's work in the first
/// winter. This is a career date, independent of the current season.
pub fn first_winter(w: &crate::world::World) -> Option<Date> {
    let c = w.career.as_ref()?;
    if w.ground.off || c.started.month() != 7 || c.role.is_some() || campaign::seat(w).is_none() {
        return None;
    }
    Some(Date::ymd(c.started.year() + 1, 1, 16))
}

pub fn staff_only(w: &crate::world::World, day: Date) -> bool {
    first_winter(w).is_some_and(|opens| day < opens)
}

/// The ground store on `World.ground`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Ground {
    /// One memory per person and holder (GR62), sorted by (who, holder).
    /// Split by holder: the program's and its men's rows go with a job
    /// change (`close`); yours, and others' about you, stay.
    pub memories: Vec<Memory>,
    /// Your coach and program the day one was read for: a new job reads it
    /// again (your own ties go with you, the program's stay: GR29).
    pub(crate) seeded: Option<(u32, u32)>,
    /// The level each person last told you he stands at with your staff,
    /// so moving up is said once (GR26). Sorted by who. The program's.
    pub(crate) told: Vec<(Who, u8)>,
    /// Things already paid into the memory (a kid who started, a pulled
    /// offer, a promise judged), by key. Sorted. Yours: a promise judged at
    /// a job you left is paid once, to your own word.
    pub(crate) done: Vec<u64>,
    /// Lane G4: the news your seat keeps, with its order (`news`). The
    /// program's.
    pub news: Vec<news::News>,
    /// Your leads, sorted by kid (`leads`). The program's.
    pub leads: Vec<leads::Lead>,
    /// Your personnel staff's sort of each lead's reel, sorted by kid
    /// (`pile`). The program's.
    pub sorts: Vec<pile::Sort>,
    /// Each teller's record with your staff, sorted by who. The program's.
    pub records: Vec<leads::Record>,
    /// When each coach last gave you his list, sorted by who. The program's.
    pub(crate) lists: Vec<(Who, Date)>,
    /// Your finds (`finds`), in the order you made them. Yours (each keeps
    /// its program).
    pub finds: Vec<finds::Find>,
    /// Kids from your ground nobody of yours saw, who bloomed elsewhere.
    /// The program's.
    pub misses: Vec<finds::Miss>,
    /// Your men's records as finders, sorted by coach. The program's.
    pub men: Vec<finds::Man>,
    /// Your name as a finder (noteworthy, never driving): points from
    /// blooms. Yours.
    pub finder: f32,
    /// Seniors under the academic line, by player id (sorted): crossing it
    /// is news. The program's.
    pub(crate) notq: Vec<u32>,
    /// The head coach of each school whose coach your staff knows, by school
    /// (sorted): a new man is news. The program's.
    pub(crate) heads: Vec<(u32, u32)>,
    /// The day's class values for the coach's read (not saved).
    #[serde(skip)]
    pub(crate) classes: leads::Classes,
    /// What your eye and your men's caught about kids in person (lane DL2,
    /// `scenes::eye`), newest last. The program's.
    pub noticed: Vec<scenes::eye::Noticed>,
    /// The day's marks your eye reads a kid against (not saved).
    #[serde(skip)]
    pub(crate) marks: scenes::eye::Marks,
    /// Word on its way to a man's ties and his area (GR62), by the day it
    /// lands. The program's (each carries it).
    pub(crate) travel: Vec<word::Travel>,
    /// The new levels people told you lately: (day, who, level), for the
    /// morning map's shading (GR26). Kept 60 days. The program's.
    pub ups: Vec<(crate::calendar::Date, Who, u8)>,
    /// High school head jobs whose man moved on: (school, the man, the
    /// day), until the next man is in (`jobs`). The world's: it ends itself.
    pub(crate) vacated: Vec<(u32, Who, crate::calendar::Date)>,
    /// Your week (lane G3): the plan, the road, the phone, the ledger. The
    /// program's.
    pub week: week::Week,
    /// Your offseason campaign (lane G6): goals, the verdict, the guide.
    /// The program's, but for the first offseason's guide, which is yours.
    pub campaign: campaign::Campaign,
    /// The favor book (lane G11b): switched off with `WorldOptions.favors`.
    /// The program's.
    pub favors: favors::Favors,
    /// The week's scenes played (lane G5). The program's.
    pub scenes: scenes::Book,
    /// Your staff's ground and the assistant seat (lane G10). The
    /// program's.
    pub staff: staff::StaffGround,
    /// Lane G9: the AI's ground, every other program's ties and areas.
    pub ai: ai::Ai,
    /// Lane G9: your side of the race (signs, wavering commits, claims).
    /// The program's.
    pub race: race::Race,
    /// The clock on the choice (DL5): the kids your coordinator wrote you
    /// about, each with the day his date goes public (one memo a date).
    /// The program's.
    pub(crate) clocks: Vec<(u32, Date)>,
    /// Test switch: the seat's ground stands still (the same-world check).
    #[serde(skip)]
    pub(crate) off: bool,
}

impl Ground {
    fn find(&self, who: Who, holder: Holder) -> Result<usize, usize> {
        self.memories.binary_search_by(|m| (m.who, m.holder).cmp(&(who, holder)))
    }

    pub fn get(&self, who: Who, holder: Holder) -> Option<&Memory> {
        self.find(who, holder).ok().map(|i| &self.memories[i])
    }

    /// Every memory of one person, in holder order (the list is kept
    /// sorted by person, then holder).
    pub fn about(&self, who: Who) -> &[Memory] {
        let from = self.memories.partition_point(|m| m.who < who);
        let to = from + self.memories[from..].partition_point(|m| m.who == who);
        &self.memories[from..to]
    }

    pub fn get_mut(&mut self, who: Who, holder: Holder) -> Option<&mut Memory> {
        self.find(who, holder).ok().map(move |i| &mut self.memories[i])
    }

    /// The memory, made from `base` the first time.
    pub(crate) fn entry(&mut self, who: Who, holder: Holder, base: impl FnOnce() -> Memory) -> &mut Memory {
        let i = match self.find(who, holder) {
            Ok(i) => i,
            Err(i) => {
                self.memories.insert(i, base());
                i
            }
        };
        &mut self.memories[i]
    }

    /// Every memory with one person, any holder.
    pub fn with(&self, who: Who) -> &[Memory] {
        let a = self.memories.partition_point(|m| m.who < who);
        let b = self.memories.partition_point(|m| m.who <= who);
        &self.memories[a..b]
    }

    pub(crate) fn told(&self, who: Who) -> u8 {
        self.told.binary_search_by(|t| t.0.cmp(&who)).map_or(0, |i| self.told[i].1)
    }

    pub(crate) fn set_told(&mut self, who: Who, level: u8) {
        match self.told.binary_search_by(|t| t.0.cmp(&who)) {
            Ok(i) => self.told[i].1 = level,
            Err(i) => self.told.insert(i, (who, level)),
        }
    }

    /// Marks a key paid; false if it already was.
    pub(crate) fn once(&mut self, key: u64) -> bool {
        match self.done.binary_search(&key) {
            Ok(_) => false,
            Err(i) => {
                self.done.insert(i, key);
                true
            }
        }
    }
}

/// A key from parts (FNV-1a over the words), the same every run.
pub(crate) fn key(parts: &[u64]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for p in parts {
        for b in p.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01B3);
        }
    }
    h
}

/// A number in [0, 1) from the world's seed and a key: people are made the
/// same every time, and nothing here draws on the world's random stream.
pub(crate) fn unit(seed: u32, parts: &[u64]) -> f64 {
    let mut z = key(parts) ^ (seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Your seat's ground each day: standing (lane G1b), then word on its way,
/// moves on the coaching carousel, your tree's calls (lane NR3), the 7v7
/// directors' and trainers' sheets (lane NR6), and the
/// older stores folded in.
pub(crate) fn day(w: &mut crate::world::World, d: crate::calendar::Date) {
    standing::day(w, d);
    if w.ground.off || standing::seat_program(w).is_none() {
        return;
    }
    word::day(w, d);
    jobs::day(w, d);
    tree::day(w, d);
    circuit::day(w, d);
    staff::day(w, d);
    favors::day(w, d);
    // The junior college and prep coaches' calls (lane NR4).
    movers::day(w, d);
    stores::sync(w);
    campaign::day(w, d);
    race::day(w, d);
    let cut = d.add(-60);
    w.ground.ups.retain(|u| u.0 >= cut);
}

/// The job ended (sanity check Y1, `seat::job_changed`): the program's
/// stores stay with the program, so your seat lets go of them; yours come
/// with you. Kept: your own memories and others' of you (your ties, your
/// roots, your word), the moments already paid, your finds and your name as
/// a finder, the first offseason's guide, the world's open jobs and the AI's
/// ground. A new college job reads its own day one (`standing::seed`).
pub(crate) fn close(w: &mut crate::world::World) {
    let you = w.career.as_ref().map(|c| c.coach as u32);
    let g = &mut w.ground;
    g.memories.retain(|m| you.is_some_and(|y| m.holder == Holder::Coach(y) || m.who == Who::Coach(y)));
    g.seeded = None;
    g.told.clear();
    g.news.clear();
    g.leads.clear();
    g.sorts.clear();
    g.records.clear();
    g.lists.clear();
    g.misses.clear();
    g.men.clear();
    g.notq.clear();
    g.heads.clear();
    g.classes = Default::default();
    g.noticed.clear();
    g.marks = Default::default();
    g.travel.clear();
    g.ups.clear();
    g.week = Default::default();
    let guide = std::mem::take(&mut g.campaign.guide);
    g.campaign = campaign::Campaign { guide, ..Default::default() };
    g.favors = Default::default();
    g.scenes = Default::default();
    g.staff = Default::default();
    g.race = Default::default();
    g.clocks.clear();
}

/// A file from before lane G7: the high school coach's credit with each
/// college staff moves into the memory.
pub(crate) fn after_load(w: &mut crate::world::World) {
    stores::after_load(w);
    // A proposal saved before the national power schools (NR2) reads its
    // spring stops now, not next February.
    let s = &w.ground.staff;
    if let (Some(p), Some(d)) = (s.program, s.proposal.date)
        && !s.proposal.powers_read
        && (p as usize) < w.programs.len()
    {
        let powers = staff::beats::propose(w, p as usize, d).powers;
        let s = &mut w.ground.staff.proposal;
        s.powers = powers;
        s.powers_read = true;
    }
}
