//! What a person knows and what he tells you (sections 3.1, 3.2 and 10.1).
//!
//! He knows the world's own facts, filtered by where he stands: a fact
//! reaches him through a `Source` (he lived it, a close friend, he was
//! there, the tape). How sure he is follows his eye for it, the way sources
//! already work: the truth, plus his misread, plus his shade
//! (`scouting::file::source_says`, lane 6), which becomes everyone's rule.
//! What is true about him today comes from his fact sheet (`claims::Sheet`),
//! never from a new reader of the same thing.
//!
//! Asked, he tells you all of it (`telling`, Cain 2027-01-02). Lane N1
//! fills `Knows`.

use super::Them;
use crate::calendar::Date;
use crate::world::World;
use crate::world::folk::claims;
use crate::world::scouting::file::SourceSays;

/// What a question is about: one row of section 3.1's table, plus football
/// (section 9) and "I don't know" for what nobody stores (8.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Topic {
    /// His troubles at home: a birth, a wedding, a parent ill or dying, a
    /// divorce, money trouble, homesick (`folk/life.rs`).
    Life,
    /// His mood and why (`talks::Reason`).
    Mood,
    /// What he wants (`own_wants`, `decider_wants`, the NFL's `goals`).
    Wants,
    /// His portal thinking (`lean_checkpoint`).
    Portal,
    /// A case and whether he did it (`courts`, `Point::hid`).
    Case,
    /// A rule break, seen or unseen (`folk/rules.rs`, `memory::Unseen`).
    RuleBreak,
    /// Effort and practice (practice battles and grades).
    Effort,
    /// An injury as he feels it, or the diagnosis.
    Injury,
    /// What schools told a recruit (`case.rs`).
    Pitches,
    /// A recruit's NIL offers (`offer_for`, `portal_nil`).
    Nil,
    /// His grades (`ncaa_tier`).
    Grades,
    /// His character (`scouting/own.rs`, `file.rs`, `source_says`).
    Character,
    /// An opponent's habits: its calls, its checks, its plan.
    Opponent,
    /// A pro's market (`pro/market.rs`).
    Market,
    /// A club's needs, cap and grades (`pro/office.rs`).
    Club,
    /// A scout's file (`scouting/file.rs`).
    ScoutFile,
    /// Jobs opening and who's leaving (the carousel).
    Jobs,
    /// Your boss's goals and trust in you (`boss.rs`).
    Goals,
    /// The budget and the boosters' moods (`finance/college.rs`,
    /// `booster_push`).
    Money,
    /// Rules and open cases (`compliance.rs`, `calendar/rules.rs`).
    Rules,
    /// Who told whom what (`memory::Heard`).
    Grapevine,
    /// What he told you before, and whether it was true (`memory::HisLie`).
    HisWord,
    /// Football at his level (section 9): his own snaps, the play log, the
    /// scheme.
    Football,
    /// His life away from football, the small talk (personal talk,
    /// `home.rs`): home, family, where he's from, school, his day off, his
    /// kids. Open to anyone, in layers by how far he opens up.
    Home,
    /// Something nobody in the world stores: "I don't know", or his own
    /// opinion if he'd have one.
    Nothing,
    /// His own job here: how safe it is and his case for keeping it (a
    /// coach of yours: his years, the team since he came, his unit, his
    /// deal; your boss: where you stand with him). Before it, "why should
    /// I keep you?" went to `Jobs`, the openings elsewhere (Cain
    /// 2026-11-16).
    Job,
    /// The system he runs or would run: his offense, his front and
    /// coverage, how he'd use the players (`persona::coaching::scheme`).
    /// Before it, "what offense will you run?" went to `Football` and got
    /// his unit's points (Cain 2026-11-17).
    Scheme,
    /// His recruiting: his area, the recruits he's working and the ones who
    /// signed through him (`persona::coaching::recruiting`). Before it, "who
    /// have you been recruiting?" had nothing to answer with (Cain
    /// 2026-11-17).
    Recruiting,
}

/// How a fact reached him (3.1's "who knows it").
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Source {
    /// It's his own: he lived it, he plans it, he feels it.
    Himself,
    /// His family.
    Family,
    /// A close friend (a tie of 35 and up): the mood, and the why by tie.
    Friend,
    /// He was there: a teammate at the rule break, his unit at practice.
    There,
    /// He sees the room as its leader (a captain).
    Room,
    /// His job shows it: a trainer's diagnosis, a scout's file, a GM's
    /// board, the compliance office's cases.
    Job,
    /// The tape or the play log.
    Tape,
    /// He was at the other team (a transfer, a cut player, a coach who
    /// left).
    WasThere,
    /// Someone told him (`memory::Heard`), with its hops.
    Grapevine,
    /// The public story (the news, a public step in a case).
    Public,
}

/// One thing he knows today, as the game hands it to `telling`. Built fresh
/// for each question, never saved.
#[derive(Clone, Debug)]
pub struct Known {
    pub topic: Topic,
    /// The man it's about, when it isn't him.
    pub about: Option<Them>,
    pub from: Source,
    /// His eye for it, 1-20, as `source_says` reads it: a teammate's is his
    /// Football IQ and his years with the man, a high school coach's his
    /// recruiting rating, a GM's his judgment.
    pub eye: f64,
    /// The fact sheet's point it is, when it is one (`claims::Kind`).
    pub point: Option<claims::Kind>,
    /// A trait read, when it is one: `source_says`' own answer.
    pub says: Vec<SourceSays>,
    /// The fact as he holds it, in words the voice may use once released:
    /// the truth, his misread and his shade already in it.
    pub words: String,
    /// How sure he is, 0-1.
    pub sure: f32,
    /// The day it happened, or the day it comes.
    pub day: Option<Date>,
}

/// What he tells you, as the game decided it: everything he knows on it
/// (`telling`).
#[derive(Clone, Debug, Default)]
pub struct Told {
    /// What he says, in words for the voice. Empty: nothing stored on the
    /// question's own topic, so he answers from all he knows (`brief`).
    pub released: Vec<String>,
    /// The minutes it took.
    pub minutes: f32,
}

/// What a person knows (lane N1).
pub trait Knows {
    /// Everything he knows on a topic, about a man or about himself, today.
    fn knows(&self, w: &World, him: Them, topic: Topic, about: Option<Them>) -> Vec<Known>;
}
