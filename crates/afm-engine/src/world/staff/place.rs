//! A coach's standing in words, by his place among the men at his job
//! (words by place, Cain 2026-12-10). Standing is the trade's one scale
//! (`coach::Seen`), and at FBS and the NFL it crowds the top: on seed 557
//! 84% of FBS head coaches and 94% of the NFL's stood at 16 or more, where
//! a fixed cut called a man "One of the best in the game". In the real
//! trade that is a handful of men. So the words read where a man ranks:
//! "One of the best in the game" is the top handful at his job across FBS
//! and the NFL (5 head coaches, 10 coordinators a side, 5 coaches of each
//! position room), and everyone else reads by the share of the men at his
//! job who stand above him. One scale, here, for every screen and talk.
//!
//! Whose view (coach standing reads the résumé): a reader places a man in
//! the higher of two fields, the reader's own and the man's. An FBS or NFL
//! seat, or no seat, places every man among the trade's men at his job; a
//! high school seat places a high school man among his state's, and a man
//! from a level above among that level's. Each field ranks its men as its
//! own level sees them (`staff::standing_by`), so a state title coach is
//! one of the best in his state's high school football and, to an FBS
//! search, an unproven head coach.
//!
//! Sizes proposed, not confirmed: the handful (5 head coaches, 10
//! coordinators a side, 5 coaches a room at the trade; a smaller field's
//! handful the same share of it, at least one) and the bands below it
//! (to a fifth of the field above him highly regarded, to 45% well
//! regarded, to 75% respected, to 95% little known, then unproven, as is
//! anyone who would stand below every man at the job).

use crate::same::Same;
use std::cmp::Ordering;
use std::collections::HashMap;

use super::{live, standing_by};
use crate::world::World;
use crate::world::coach::{CoachTier, Employer, Group, Role, Seen, seen_at};
use crate::world::data::Division;
use crate::world::front_office::market::state_name;
use crate::world::pro::other;

/// The field a man is placed in: the men who hold his job there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    /// FBS and the NFL: the trade's own field.
    Trade,
    /// A college division below FBS.
    College(Division),
    /// Another pro league (`pro::other::league_of`).
    League(u8),
    /// A state's high schools (an index into `World::states`): a high
    /// school coach's name is made in his state.
    HighSchool(usize),
}

impl Field {
    /// The field an employer's coaches work in.
    pub fn of(w: &World, e: Employer) -> Field {
        match e {
            Employer::Nfl(_) => Field::Trade,
            Employer::College(p) => match w.programs[p].division {
                Division::FBS => Field::Trade,
                d => Field::College(d),
            },
            Employer::Other(f) => Field::League(other::league_of(f)),
            Employer::HighSchool(h) => Field::HighSchool(w.high_schools[h].state),
        }
    }

    /// How high the field stands: the trade; FCS and the other leagues
    /// (as the trade reads them, `staff::employer_tier`); the small
    /// colleges; the high schools.
    fn level(self) -> u8 {
        match self {
            Field::Trade => 3,
            Field::College(Division::FCS) | Field::League(_) => 2,
            Field::College(_) => 1,
            Field::HighSchool(_) => 0,
        }
    }

    /// How the field's own people see a man's standing (`coach::Seen`).
    fn seen(self) -> Seen {
        seen_at(match self {
            Field::Trade => CoachTier::Fbs,
            Field::College(Division::FCS) | Field::League(_) => CoachTier::Fcs,
            Field::College(_) => CoachTier::SmallCollege,
            Field::HighSchool(_) => CoachTier::HighSchool,
        })
    }

    /// The field's name before a rung: "FBS and NFL", "Division II",
    /// "Texas high school".
    fn name(self, w: &World, rung: Rung) -> String {
        match self {
            Field::Trade => rung.trade_field().into(),
            Field::College(d) => division_words(d).0.into(),
            Field::League(k) => league_words(w, k).into(),
            Field::HighSchool(s) => format!("{} high school", state(w, s)),
        }
    }

    /// Where its best men are the best: "in the game", "in the FCS", "in
    /// Texas high school football".
    fn the_best(self, w: &World) -> String {
        match self {
            Field::Trade => "in the game".into(),
            Field::College(d) => format!("in {}", division_words(d).1),
            Field::League(k) => format!("in the {}", league_words(w, k)),
            Field::HighSchool(s) => format!("in {} high school football", state(w, s)),
        }
    }
}

/// A division below FBS in words: before a rung, and as a place.
fn division_words(d: Division) -> (&'static str, &'static str) {
    match d {
        Division::FBS => ("FBS", "the FBS"),
        Division::FCS => ("FCS", "the FCS"),
        Division::D2 => ("Division II", "Division II"),
        Division::NAIA => ("NAIA", "the NAIA"),
        Division::D3 => ("Division III", "Division III"),
        Division::JUCO => ("junior college", "junior college football"),
    }
}

/// Another league's name in a line: its short name where it has one.
fn league_words(w: &World, k: u8) -> &'static str {
    match other::league_short(k) {
        "" | "NFLE" => other::league_name(k, w.year),
        s => s,
    }
}

fn state(w: &World, s: usize) -> &'static str {
    w.states.get(s).map_or("", |x| state_name(&x.code))
}

/// A man's job, for his place: head coach, coordinator of a side, or the
/// coach of a position room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rung {
    Head,
    Offense,
    Defense,
    Room(Group),
}

impl Rung {
    pub fn of(role: Role) -> Rung {
        match role {
            Role::HeadCoach => Rung::Head,
            Role::OffensiveCoordinator => Rung::Offense,
            Role::DefensiveCoordinator => Rung::Defense,
            Role::PositionCoach(g) => Rung::Room(g),
        }
    }

    /// A rung from a job's role as the world's records name it
    /// ("HeadCoach", "PositionCoach:DL"), for the book and the World
    /// Reader.
    pub fn named(role: &str) -> Option<Rung> {
        Some(match role {
            "HeadCoach" => Rung::Head,
            "OffensiveCoordinator" => Rung::Offense,
            "DefensiveCoordinator" => Rung::Defense,
            r => {
                let g = r.strip_prefix("PositionCoach:")?;
                Rung::Room(*Group::ALL.iter().find(|x| format!("{x:?}") == g)?)
            }
        })
    }

    /// The men at the trade who read "One of the best in the game"
    /// (proposed, not confirmed: 5 head coaches, 10 coordinators a side, 5
    /// coaches of a room).
    pub fn handful(self) -> usize {
        match self {
            Rung::Head | Rung::Room(_) => 5,
            Rung::Offense | Rung::Defense => 10,
        }
    }

    /// The trade's men at the rung in real football today: 136 FBS
    /// programs and 32 NFL clubs, and the FBS programs' rooms alone (NFL
    /// position coaches aren't in the world).
    fn trade_men(self) -> f64 {
        match self {
            Rung::Room(_) => 136.0,
            _ => 168.0,
        }
    }

    /// The trade's field at the rung in words: "FBS and NFL", and "FBS"
    /// for a room (NFL position coaches aren't in the world).
    pub fn trade_field(self) -> &'static str {
        match self {
            Rung::Room(_) => "FBS",
            _ => "FBS and NFL",
        }
    }

    /// The rung's men in words: "head coaches", "offensive line coaches".
    pub fn men(self) -> String {
        match self {
            Rung::Head => "head coaches".into(),
            Rung::Offense => "offensive coordinators".into(),
            Rung::Defense => "defensive coordinators".into(),
            Rung::Room(g) => {
                let t = g.coach_title();
                if t.ends_with("coach") { format!("{t}es") } else { format!("{t}s") }
            }
        }
    }
}

/// A standing in words, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Word {
    /// The top handful of his field at his job.
    Best,
    Highly,
    Well,
    Respected,
    Little,
    Unproven,
}

impl Word {
    pub const ALL: [Word; 6] = [Word::Best, Word::Highly, Word::Well, Word::Respected, Word::Little, Word::Unproven];

    /// The words below the top handful, each up to the share of the men at
    /// his job who stand above him (proposed, not confirmed).
    const BANDS: [(f64, Word); 4] =
        [(0.20, Word::Highly), (0.45, Word::Well), (0.75, Word::Respected), (0.95, Word::Little)];

    /// The word for a man with `ahead` of the `of` other men at his job
    /// above him, where the top `handful` are the best.
    pub fn by_place(ahead: usize, of: usize, handful: usize) -> Word {
        if ahead < handful {
            return Word::Best;
        }
        let share = ahead as f64 / of.max(1) as f64;
        Word::BANDS.iter().find(|b| share < b.0).map_or(Word::Unproven, |b| b.1)
    }

    /// The word as the trade's field reads it, for a screen.
    pub fn trade_words(self) -> &'static str {
        match self {
            Word::Best => "One of the best in the game",
            w => w.plain(),
        }
    }

    /// The words of the bands below the best, the same in every field.
    fn plain(self) -> &'static str {
        match self {
            Word::Best => "One of the best",
            Word::Highly => "Highly regarded",
            Word::Well => "Well regarded",
            Word::Respected => "Respected",
            Word::Little => "Little known",
            Word::Unproven => "Unproven",
        }
    }
}

/// Where a man stands among the men at his job in a field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub field: Field,
    pub rung: Rung,
    /// The men at his job in the field who stand above him.
    pub ahead: usize,
    /// The men at his job in the field, him aside.
    pub of: usize,
    pub word: Word,
}

impl Place {
    /// The share of the men at his job who stand above him, 0-1.
    pub fn share(&self) -> f64 {
        self.ahead as f64 / self.of.max(1) as f64
    }

    /// His standing in words, for a screen: "One of the best in the game",
    /// "One of the best in Texas high school football", "Respected".
    pub fn words(&self, w: &World) -> String {
        match self.word {
            Word::Best => format!("One of the best {}", self.field.the_best(w)),
            x => x.plain().into(),
        }
    }

    /// The same inside a line: "one of the best in the game".
    pub fn line(&self, w: &World) -> String {
        crate::text::lower_first(&self.words(w))
    }

    /// Whose view the words are: "among FBS and NFL head coaches".
    pub fn among(&self, w: &World) -> String {
        format!("among {} {}", self.field.name(w, self.rung), self.rung.men())
    }
}

/// A man's key in his field's order: his standing as the field sees it,
/// then his titles, then the older record.
#[derive(Clone, Copy, Debug)]
struct Key {
    value: f64,
    titles: u32,
    id: usize,
}

/// Best first.
fn order(a: &Key, b: &Key) -> Ordering {
    b.value.same_cmp(&a.value).then(b.titles.cmp(&a.titles)).then(a.id.cmp(&b.id))
}

/// The men at a job in a field, best first.
fn field_order(w: &World, field: Field, rung: Rung) -> Vec<Key> {
    let seen = field.seen();
    let mut v: Vec<Key> = live(w)
        .filter_map(|co| {
            let j = co.job?;
            (Rung::of(j.role) == rung && Field::of(w, j.employer) == field).then(|| Key {
                value: standing_by(w, co.id, seen),
                titles: co.career_titles,
                id: co.id,
            })
        })
        .collect();
    v.sort_by(order);
    v
}

/// The field's handful: the trade's by count; a smaller field's the same
/// share of its men, at least one.
fn handful(field: Field, rung: Rung, men: usize) -> usize {
    let top = rung.handful();
    if field == Field::Trade {
        return top;
    }
    ((top as f64 * men as f64 / rung.trade_men()).round() as usize).clamp(1, top)
}

/// Where a man works and at what job: his job, else his off-field post (a
/// graduate assistant or an analyst is read with his room's coaches), else
/// the later of his last job and his last post.
fn home(w: &World, c: usize) -> Option<(Field, Rung)> {
    let co = &w.coaches[c];
    if let Some(j) = co.job {
        return Some((Field::of(w, j.employer), Rung::of(j.role)));
    }
    if let Some(j) = co.junior_now() {
        return Some((Field::of(w, j.employer), Rung::Room(j.group)));
    }
    let job = co.history.last().map(|s| (s.to, Field::of(w, s.employer), Rung::of(s.role)));
    let post = co.junior.map(|j| (j.until.unwrap_or(j.since), Field::of(w, j.employer), Rung::Room(j.group)));
    match (job, post) {
        (Some(a), Some(b)) if b.0 > a.0 => Some((b.1, b.2)),
        (Some(a), _) => Some((a.1, a.2)),
        (None, Some(b)) => Some((b.1, b.2)),
        (None, None) => None,
    }
}

/// The field your seat reads from: your job's, the trade's with no seat
/// (as `staff::seen_by_you`).
pub fn your_field(w: &World) -> Field {
    w.your_coach().and_then(|y| y.job).map_or(Field::Trade, |j| Field::of(w, j.employer))
}

/// Places men as one reader sees them, keeping each field's order once it
/// is read, so a list of men walks the coaches once a field.
pub struct Places<'w> {
    w: &'w World,
    reader: Field,
    orders: HashMap<(Field, Rung), Vec<Key>>,
}

impl<'w> Places<'w> {
    /// For a reader in `reader`'s field.
    pub fn new(w: &'w World, reader: Field) -> Places<'w> {
        Places { w, reader, orders: HashMap::new() }
    }

    /// As your seat reads them.
    pub fn yours(w: &'w World) -> Places<'w> {
        Places::new(w, your_field(w))
    }

    /// A man's place. A man with no job on record is read as one of the
    /// reader's own, at the room he came up in.
    pub fn of(&mut self, c: usize) -> Place {
        let w = self.w;
        let co = &w.coaches[c];
        let (home, rung) = home(w, c).unwrap_or((self.reader, Rung::Room(co.came_up)));
        let field = if self.reader.level() > home.level() { self.reader } else { home };
        self.place(field, rung, Key { value: standing_by(w, c, field.seen()), titles: co.career_titles, id: c })
    }

    /// Where a man who isn't in the world yet would stand at a job in a
    /// field, with `standing` as that field reads it (your road, before
    /// your career starts).
    pub fn of_new(&mut self, standing: f64, field: Field, rung: Rung) -> Place {
        self.place(field, rung, Key { value: standing, titles: 0, id: usize::MAX })
    }

    fn place(&mut self, field: Field, rung: Rung, me: Key) -> Place {
        let w = self.w;
        let order_of = self.orders.entry((field, rung)).or_insert_with(|| field_order(w, field, rung));
        let ahead = order_of.partition_point(|x| order(x, &me) == Ordering::Less);
        let member = order_of.get(ahead).is_some_and(|x| x.id == me.id);
        let of = order_of.len() - usize::from(member);
        let word = Word::by_place(ahead, of, handful(field, rung, order_of.len()));
        Place { field, rung, ahead, of, word }
    }

    /// His standing in words, for a screen.
    pub fn words(&mut self, c: usize) -> String {
        let p = self.of(c);
        p.words(self.w)
    }

    /// His standing in words inside a line.
    pub fn line(&mut self, c: usize) -> String {
        let p = self.of(c);
        p.line(self.w)
    }
}

/// A man's place as your seat reads him.
pub fn yours(w: &World, c: usize) -> Place {
    Places::yours(w).of(c)
}

/// His standing in words as your seat reads him: one scale for every
/// screen.
pub fn words_for_you(w: &World, c: usize) -> String {
    Places::yours(w).words(c)
}
