//! Scenes (people topic 5, takeover item 1): a meeting, a talk, a press
//! conference or a call, played as a scene. The person, where you are, what
//! he says, and your answers picked as moves, over two to five exchanges.
//! Each kind of scene lives in its own module; this one keeps them, opens
//! them on their day, hands the ones you skip to your staff, and stops
//! Continue on the morning of a meeting that waits for you.

use super::{Team, voice};
use crate::calendar::date_text;
use crate::calendar::{Date, Loudness};
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    // Taking over (T1-T23).
    TeamMeeting,
    PressIntro,
    BossFirst,
    Holdover,
    StaffReport,
    OneOnOne,
    Recruiting,
    Academic,
    Trainer,
    Booster,
    Media,
    Tour,
    Plan,
    Parents,
    Feeder,
    HireReaction,
    OldCoach,
    // The rest of a career.
    Press,
    TeamTalk,
    BossMeeting,
    StaffLine,
    Interview,
    Firing,
    Discipline,
    ReachOut,
    Trip,
    StarPower,
    SecondOpinion,
    Ritual,
    ParentCall,
    Proposal,
    JobCall,
    Leaders,
    FlightRisks,
    Gm,
    Family,
    /// A story you are in (update 2, the storyline engine).
    Story,
    /// A call from someone you know with an offer (coaching C15, C18, C19).
    Backchannel,
    // Dialogue talks (next update, lane 14).
    /// A college head coach in a recruit's living room (D7).
    HomeVisit,
    /// A college coach calls you, the high school coach, about a player (D9).
    CollegeCall,
    /// Your own job interview (D11).
    JobInterview,
    /// The weekly staff meeting: a coordinator argues for a change (D12).
    StaffMeeting,
    /// A timed combine interview (D8).
    CombineTalk,
    /// Your call to a transfer in the portal (portal recruiting).
    PortalCall,
    /// Your sit-down with a transfer: at his home, or at the end of his
    /// campus visit.
    PortalVisit,
    /// A December signee asks to be let out of his signing once his head
    /// coach is gone (Jan 1 start).
    SigneeRelease,
    // Talk facts lane L6: the recruit's other talks.
    /// Your call to a high school recruit, on the era's contact rules.
    RecruitCall,
    /// Your message to a high school recruit: one exchange.
    RecruitMessage,
    /// Whoever decides for a recruit calls you about something that changed.
    FamilyCall,
    /// Your case at the end of a recruit's official visit, in your office.
    OfficialTalk,
    /// A meeting with your leadership council, or your captains (live
    /// talks v3, lane N5d).
    Council,
    /// A meeting with one position room (group talks, item 9): `a` is the
    /// room (`coach::Group`).
    PositionRoom,
    /// A negotiation (live talks v3, lane N5b): a call with a pro's agent,
    /// another club's GM, a prospect in the undrafted rush, or an agent
    /// calling back (`Scene.b`, `persona::negotiate`).
    Negotiation,
    /// The draft side's talks (lane N5e, `persona::draft::scene`): his
    /// family, your security director, a scout, a pro scout, the draft
    /// room, a rival GM, the draft-day call.
    DraftTalk,
    // Live talks v3, lane N5c: staff, bosses and money.
    /// A sit-down you call with someone in your building: an assistant, the
    /// team doctor, the academic or compliance director, a booster
    /// (`persona::office`).
    Sitdown,
    /// A reference call about a coach you might hire (question 10).
    Reference,
    /// Your part in a rules matter (infractions lane IF6,
    /// `infractions::yours`): your compliance director brings you a break,
    /// the enforcement staff's inquiry and interview, the allegations and
    /// the athletic director after the decision; the moment is `Scene.b`,
    /// the act or case `Scene.a`.
    Compliance,
    /// One of Ground's week scenes (lane G5): the school visit, the calls,
    /// your campus and the coaches' side; its kind is `Scene.b`
    /// (`ground::scenes::Kind`).
    Ground,
    /// Your own life (coach life lane CL3, `dating`): meeting someone, a
    /// date, and her asking where it's going; the moment is `Scene.b`, her
    /// key `Scene.a`.
    Date,
    /// Capital's scenes (lane C4): a lunch or dinner with a donor, a room of
    /// donors, the call on a named donor's name; its kind is `Scene.b`
    /// (`capital::scenes::Kind`).
    Capital,
    /// The meeting before the season's install (hands-on J18): each
    /// coordinator's case for what goes in, and your answers
    /// (`install_meet`); `a` is the install day.
    InstallMeeting,
    /// Your room is a captain short in season (`captain::day`): a captain
    /// comes by, and you let the room vote, name your man or play on.
    Captains,
}

impl Kind {
    /// A meeting a head coach's staff takes as a matter of course, the
    /// kind Continue's "Hand today's routine meetings to my staff" hands on
    /// (the seed 402 sanity check, item 26, agreed by Cain 2026-12-01): the
    /// recruiting phone work a program's recruiters make and return (a
    /// call or message to a recruit, his family's call, a call to a
    /// transfer), a parent's call, the commits' calls at a takeover and the
    /// takeover's briefings that leave you notes. Anything with your boss,
    /// the press, a player's own talk, a ruling, a hire or a deal, and the
    /// head coach's own sit-downs (a home visit, an official visit's case,
    /// a transfer's visit), stays yours. Which kinds: Claude's pick,
    /// proposed, not confirmed.
    pub fn routine(self) -> bool {
        matches!(
            self,
            Kind::RecruitCall
                | Kind::RecruitMessage
                | Kind::FamilyCall
                | Kind::PortalCall
                | Kind::ParentCall
                | Kind::Recruiting
                | Kind::StaffReport
                | Kind::Academic
                | Kind::Trainer
                | Kind::Tour
                | Kind::Plan
                | Kind::HireReaction
        )
    }

    /// A recruit or transfer conversation on the fact sheet (`pitch`).
    pub fn is_pitch(self) -> bool {
        matches!(
            self,
            Kind::HomeVisit
                | Kind::PortalCall
                | Kind::PortalVisit
                | Kind::RecruitCall
                | Kind::RecruitMessage
                | Kind::FamilyCall
                | Kind::OfficialTalk
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::TeamMeeting => "Team meeting",
            Kind::PressIntro => "Introductory press conference",
            Kind::BossFirst => "Meeting with your boss",
            Kind::Holdover => "Staff meeting",
            Kind::StaffReport => "The state of the team",
            Kind::OneOnOne => "One-on-one",
            Kind::Recruiting => "Recruiting meeting",
            Kind::Academic => "Academic and conduct report",
            Kind::Trainer => "Trainer's report",
            Kind::Booster => "Booster meeting",
            Kind::Media => "The beat reporters",
            Kind::Tour => "Program tour",
            Kind::Plan => "The first weeks' plan",
            Kind::Parents => "Parents' meeting",
            Kind::Feeder => "Feeder tour",
            Kind::HireReaction => "How the world took your hire",
            Kind::OldCoach => "The old coach",
            Kind::Press => "Press conference",
            Kind::TeamTalk => "Team talk",
            Kind::BossMeeting => "Meeting with your boss",
            Kind::StaffLine => "Staff talk",
            Kind::Interview => "Interview",
            Kind::Firing => "Letting a coach go",
            Kind::Discipline => "Discipline",
            Kind::ReachOut => "Reaching out",
            Kind::Trip => "On the road",
            Kind::StarPower => "Star player",
            Kind::SecondOpinion => "Second opinion",
            Kind::Ritual => "Rookie ritual",
            Kind::ParentCall => "A parent calls",
            Kind::Proposal => "Staff proposal",
            Kind::JobCall => "A call",
            Kind::Leaders => "The leaders of the room",
            Kind::FlightRisks => "Who might leave",
            Kind::Gm => "The general manager",
            Kind::Family => "At home",
            Kind::Story => "Storyline",
            Kind::Backchannel => "A call from someone you know",
            Kind::Negotiation => "A negotiation",
            Kind::HomeVisit => "Home visit",
            Kind::CollegeCall => "A college calls",
            Kind::JobInterview => "Job interview",
            Kind::StaffMeeting => "Weekly staff meeting",
            Kind::CombineTalk => "Combine interview",
            Kind::PortalCall => "A call to a transfer",
            Kind::PortalVisit => "Transfer visit",
            Kind::SigneeRelease => "A signee asks out",
            Kind::RecruitCall => "A call to a recruit",
            Kind::RecruitMessage => "A message to a recruit",
            Kind::FamilyCall => "His family calls",
            Kind::OfficialTalk => "Official visit: your case",
            Kind::Council => "The leadership council",
            Kind::PositionRoom => "A position room",
            Kind::DraftTalk => "The draft side",
            Kind::Sitdown => "A sit-down",
            Kind::Reference => "A reference call",
            Kind::Compliance => "A compliance matter",
            Kind::Ground => "Ground",
            Kind::Date => "A date",
            Kind::Capital => "Donors",
            Kind::InstallMeeting => "The install meeting",
            Kind::Captains => "The captains",
        }
    }
}

/// Who is in the scene, for the screens' links and faces.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Who {
    Player(u32),
    Coach(usize),
    /// A cast person by link token ("college:12:Booster:0").
    Cast(String),
    Group(String),
}

/// One line said in a scene: by the scene's narration (0), you (1), the
/// other side (2) or someone else in the room (3); a tell your read catches.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Said {
    pub by: u8,
    pub name: String,
    pub text: String,
    pub tell: Option<String>,
    /// How it went over (a one-on-one's answers): his trust and mood moving,
    /// as far as your read catches it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub went: Option<String>,
    /// Your own words, when you typed this line instead of picking a chip
    /// (live talks): `text` keeps the chip's words, which the game read it
    /// as, and the screen shows these.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typed: Option<String>,
}

/// An answer you can pick: what you say, the move and tone it is, and what
/// it tends to do (people topic 5; inbox item 10i).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Pick {
    pub label: String,
    pub mv: String,
    pub tone: String,
    pub hint: String,
    pub code: u32,
    /// The talking point it stands on: its kind's key (`claims::Kind::key`,
    /// talk facts design, section 14). Empty on a plain pick.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub point: String,
    /// What picking it does to the talk.
    #[serde(skip_serializing_if = "PickKind::is_plain")]
    pub kind: PickKind,
}

/// What picking an option does to the talk (talk facts design, section 14;
/// a name shared with the live talks plan).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PickKind {
    /// An answer: it uses an exchange of the talk.
    #[default]
    Plain,
    /// It uses no exchange (asking what he is looking for).
    Free,
    /// It moves around the talk ("bring up something else", back). A typed
    /// line is never read as one.
    Nav,
    /// It can't be undone (a firing, a release, a ruling): a typed line
    /// that reaches it is asked about first.
    Final,
}

impl PickKind {
    pub fn is_plain(&self) -> bool {
        *self == PickKind::Plain
    }
}

impl Pick {
    /// The same pick, standing on a talking point (its kind's key).
    pub fn on(mut self, point: &str) -> Pick {
        self.point = point.to_string();
        self
    }
    /// The same pick, of a kind.
    pub fn of(mut self, kind: PickKind) -> Pick {
        self.kind = kind;
        self
    }
}

/// What a typed line carried (live talks, the core): the reader's labels,
/// turned into the scene's own terms by the game. `say` puts it on
/// `Scene.heard` for the one answer it lands on, so an answer function can
/// read what it needs beyond the pick, and clears it right after. It is
/// never saved: the reading is saved as the pick.
///
/// Every field a later lane needs is here, so no lane adds one: lane 6
/// reads `words`, `len`, `facts` and `plan`; lane 7 `facts`; lanes 9 and 10
/// `tone`, `facts` and `promise`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    /// The option it landed on (a code in the scene's `picks` or `reach`).
    pub pick: u32,
    /// The tone it was said in: "fiery", "warm", "firm" or "calm", or empty.
    pub tone: String,
    /// Your words, as typed (at most `LIMIT` characters).
    pub words: String,
    /// Their length in characters.
    pub len: u16,
    /// Each fact you stated, as the reader labelled it. The game checks
    /// them (`claims::check`), never the AI.
    pub facts: Vec<super::claims::Stated>,
    /// A promise the line made, as read, or none. The game judges it, never
    /// the AI (the promise design, `afm/promises/proposal.md`, decides how).
    pub promise: Option<PromiseRead>,
    /// A game plan ask (a staff meeting): which setting, which way, how far.
    pub plan: Option<PlanAsk>,
    /// The people the line named, by their ids.
    pub named: Vec<u32>,
}

/// The longest typed line a talk takes, in characters.
pub const LIMIT: usize = 400;

/// A promise as the reader heard it, in the terms a promise can carry
/// (the promise design's section 3, proposed, not confirmed): what he gets,
/// by when, on what condition and against whom. Labels, not sizes: the game
/// decides what each means and what keeping it takes.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PromiseRead {
    /// "start", "role", "touches", "ahead_of", "position", "place",
    /// "contract", "stay".
    pub kind: String,
    /// "next_game", "opener", "midseason", "this_season", "next_season" or
    /// empty for none said.
    pub by: String,
    /// "stat", "practice", "conduct", "grades", "body", "health" or empty.
    pub condition: String,
    /// The condition in the coach's words ("three tackles a game"), empty
    /// when none.
    pub condition_words: String,
    /// The teammate he would play ahead of, by id.
    pub against: Option<u32>,
    /// Who it's made to in a room (group talks, item 3): a man, one of the
    /// room's groups or the whole room, as the ear tagged it; none for the
    /// man across.
    pub to: Option<super::persona::Them>,
    /// The claim it was heard from, when the line stated where he stands
    /// rather than promising it in so many words (the promise design,
    /// section 11: "you're my starter" is a promise about what he'll see).
    pub claim: Option<super::claims::Stated>,
    /// How you'll use him, when the kind is "usage" (`usage::read`).
    pub usage: Option<super::usage::Usage>,
    /// The spot a "position" promise names (the position's index): the new
    /// one when you'd move him, his own when he'd stay there. None when the
    /// words named none.
    pub position: Option<u8>,
    /// A promise none of the kinds names, on one fact of the catalogue
    /// (kind "fact", custom promises lane PW2, `parts::heard`).
    pub fact: Option<super::parts::heard::FactRead>,
}

/// A game plan ask read from a typed line (lane 6's staff meeting).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanAsk {
    /// The setting's key ("pressure", "man", "run").
    pub setting: String,
    /// +1 more, -1 less.
    pub direction: i8,
    /// How far, in the setting's own steps (1 for one step).
    pub step: u8,
}

/// A table beside a scene (a report): column heads and rows of cells with
/// link marks; a row about a player carries his id, so the screens can add
/// your staff's read.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Doc {
    pub title: String,
    pub note: String,
    pub cols: Vec<String>,
    pub rows: Vec<DocRow>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DocRow {
    pub pid: Option<u32>,
    pub cells: Vec<String>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Scene {
    pub id: u32,
    pub kind: Kind,
    pub date: Date,
    pub title: String,
    /// Where and when ("Ross-Ade Pavilion, the team room, 7:30 PM").
    pub place: String,
    pub who: Vec<Who>,
    pub lines: Vec<Said>,
    pub picks: Vec<Pick>,
    pub docs: Vec<Doc>,
    pub step: u8,
    pub done: bool,
    /// Continue stops on its morning (a dated meeting), or it waits for you
    /// without stopping (a press availability, a call).
    pub stops: bool,
    pub opened: bool,
    /// What changed, in words, once it ends.
    pub outcome: Vec<String>,
    /// Handed to your staff (who), when you didn't hold it yourself.
    pub handed: Option<String>,
    /// The scene's own state: the person or thing it is about and what has
    /// happened so far (subject, running effects).
    pub a: u64,
    pub b: u64,
    pub c: i64,
    pub f: [f32; 4],
    pub team: Option<Team>,
    /// When it is held, minutes after your local midnight (the six-part
    /// day: a meeting keeps its real hour; None opens it at the day's first
    /// stop).
    #[serde(default)]
    pub minute: Option<u16>,
    /// The moment the scene was added. A meeting born in a step isn't
    /// handed to your staff by that same step's end-of-day sweep
    /// (`scene::day`): you get the day to hold it first.
    #[serde(default)]
    pub born: Option<crate::calendar::Moment>,
    /// The options behind "bring up something else" (talk facts design,
    /// section 14): a talk shows a few answers at a time and keeps the
    /// rest here, so a typed line can reach every one of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reach: Vec<Pick>,
    /// The talking points made in a one-on-one (talk facts lane L4): each
    /// kind's key, what you did with it last, and what it did to trust and
    /// mood together; kept in `Folk.talked` when the talk ends.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub made: Vec<(String, String, f32)>,
    /// What you wanted from it when you handed it on (sanity check J12):
    /// a stay-or-go talk's aim, set as it is handed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aim: Option<super::aim::Aim>,
    /// His first words, held (talk direction lane TD1, item 3): in a talk
    /// you lead that takes typed lines, a man you called in doesn't speak
    /// before you do. He says them on his first answer (`lead::held_words`);
    /// a chip answered first or a hand to your staff says them as written
    /// (`release_held`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<Said>,
    /// What is held is his own business, not the matter you called him
    /// about (talk direction item 6, Cain 2026-12-13: a recruit you called
    /// opened on your loss and his pull before you said a word): it waits
    /// for its moment as a one-on-one's does, not for your first line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held_own: bool,
    /// He asked for this talk himself (Cain 2026-12-21: "Kaden Wilson wants
    /// a word after the meeting" opened as if you had called him in): a
    /// player who came to your door with his own ask, an agent who rang
    /// about his deadline. Set where the meeting is filed for his ask
    /// (`coming::file`, `crowd::held`, `talks::portal_ask`,
    /// `talks::promise_asks`), read by who leads the talk
    /// (`lead::asked`), his opening line and his mind's picture.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub his_ask: bool,
    /// Your staff holds it on its day in your calm first month (`calm`): it
    /// doesn't stop the day and waits on no answer of yours, until you take
    /// it yourself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub with_staff: bool,
    /// What a typed line carried beyond its pick (live talks), set by `say`
    /// for the one answer it lands on and cleared right after. Never saved.
    #[serde(skip)]
    pub heard: Option<Heard>,
    /// The picks that were on the table when you answered, set by `land`
    /// for the one answer it lands and cleared right after. Never saved.
    #[serde(skip)]
    pub table: Vec<Pick>,
}

impl Scene {
    pub fn new(kind: Kind, date: Date, title: impl Into<String>) -> Scene {
        Scene {
            id: 0,
            kind,
            date,
            title: title.into(),
            place: String::new(),
            who: Vec::new(),
            lines: Vec::new(),
            picks: Vec::new(),
            docs: Vec::new(),
            step: 0,
            done: false,
            stops: true,
            opened: false,
            outcome: Vec::new(),
            handed: None,
            a: 0,
            b: 0,
            c: 0,
            f: [0.0; 4],
            team: None,
            minute: None,
            born: None,
            reach: Vec::new(),
            made: Vec::new(),
            aim: None,
            held: Vec::new(),
            held_own: false,
            his_ask: false,
            with_staff: false,
            heard: None,
            table: Vec::new(),
        }
    }

    /// Puts what was on the table back, without the pick just used.
    pub fn keep_table(&mut self, used: u32) {
        self.picks.extend(self.table.iter().filter(|p| p.code != used).cloned());
    }

    /// Moves his lines written from line `from` on to `held`: a man you
    /// called in doesn't speak before you do (talk direction lane TD1).
    /// Narration stays where it was.
    pub fn hold_from(&mut self, from: usize) {
        let mut k = from.min(self.lines.len());
        while k < self.lines.len() {
            if self.lines[k].by > 1 {
                let l = self.lines.remove(k);
                self.held.push(l);
            } else {
                k += 1;
            }
        }
    }

    /// His held first words, said now, before your answer: a chip answered
    /// before you typed a line, or your staff took the talk. The talk reads
    /// as it would with no typed lines.
    pub fn release_held(&mut self) {
        let held = std::mem::take(&mut self.held);
        self.lines.extend(held);
        self.held_own = false;
    }

    pub fn narrate(&mut self, text: impl Into<String>) {
        self.lines.push(Said { by: 0, name: String::new(), text: text.into(), tell: None, went: None, typed: None });
    }

    /// What this scene says of the one person it is with, in that person's
    /// own words (`pronoun::Pro::say`): the narration and tells from line
    /// `from` on, the picks' moves and hints (and a label that isn't a
    /// quote), the documents and the outcome. Spoken lines stay as said: a
    /// "he" there can be anyone the speaker talks about. Scenes write their
    /// words once, for a man; a woman's scene reads "she" through this one
    /// read (Cain 2026-12-11: screens used masculine words for women).
    pub fn in_words_of(&mut self, pro: crate::world::pronoun::Pro, from: usize) {
        if pro == crate::world::pronoun::Pro::HE {
            return;
        }
        for l in self.lines.iter_mut().skip(from) {
            if l.by == 0 {
                l.text = pro.say(&l.text);
            }
            if let Some(t) = l.tell.as_mut() {
                *t = pro.say(t);
            }
        }
        for p in self.picks.iter_mut() {
            if !p.label.starts_with('"') && !p.label.starts_with('\u{201c}') {
                p.label = pro.say(&p.label);
            }
            p.mv = pro.say(&p.mv);
            p.hint = pro.say(&p.hint);
        }
        for d in self.docs.iter_mut() {
            d.note = pro.say(&d.note);
            for c in d.cols.iter_mut() {
                *c = pro.say(c);
            }
            for r in d.rows.iter_mut() {
                for c in r.cells.iter_mut() {
                    *c = pro.say(c);
                }
            }
        }
        for o in self.outcome.iter_mut() {
            *o = pro.say(o);
        }
    }
    pub fn you(&mut self, name: &str, text: impl Into<String>) {
        self.lines.push(Said { by: 1, name: name.to_string(), text: text.into(), tell: None, went: None, typed: None });
    }
    pub fn them(&mut self, name: &str, text: impl Into<String>, tell: Option<String>) {
        self.lines.push(Said { by: 2, name: name.to_string(), text: text.into(), tell, went: None, typed: None });
    }
    pub fn other(&mut self, name: &str, text: impl Into<String>) {
        self.lines.push(Said { by: 3, name: name.to_string(), text: text.into(), tell: None, went: None, typed: None });
    }
    pub fn pick(&mut self, code: u32, label: impl Into<String>, mv: &str, tone: &str, hint: &str) {
        self.picks.push(Pick {
            label: label.into(),
            mv: mv.into(),
            tone: tone.into(),
            hint: hint.into(),
            code,
            ..Pick::default()
        });
    }
    pub fn end(&mut self) {
        self.done = true;
        self.picks.clear();
        self.reach.clear();
    }
}

/// A seeded pen for one step of one scene: the same scene replays the same.
/// Put it back with `pen.put(w)` when the step is written.
pub fn pen(w: &mut World, s: &Scene, k: u64) -> voice::Pen {
    let seed = (w.folk.base as u64) << 20 ^ (s.id as u64) << 8 ^ s.step as u64 ^ k << 40;
    voice::Pen::take(w, seed)
}

/// A line from the bank for one step of a scene, or `fallback` while the
/// part has no version this speaker can say. A tree that reads the facts
/// asks for its new part this way, so it plays from its first merge and
/// never says something its facts don't back (talk facts design, section
/// 15, rule 3).
pub(crate) fn bank_line(
    w: &mut World,
    s: &Scene,
    k: u64,
    key: &str,
    who: &voice::Speaker,
    f: &voice::Facts,
    fallback: &str,
) -> String {
    let mut pen = pen(w, s, k);
    let line = pen.line(&[key], who, f);
    pen.put(w);
    if line.is_empty() { fallback.to_string() } else { line }
}

/// Adds a scene for you: it gets its id and, when it stops Continue, a line
/// on the calendar waiting on your answer.
/// The rule on a meeting's calendar line (`add`): the line is the meeting's,
/// and the meeting is its own entry on the open-decisions list.
pub const CAL_RULE: &str = "people: meeting";

pub fn add(w: &mut World, s: Scene) -> u32 {
    add_with(w, s, true)
}

/// Adds a scene your staff takes the moment it comes (a recruit's family
/// calling the coach who recruits him, `reach::day`): its record, with no
/// letter of its own; the man who took it tells you in his memo.
pub(crate) fn add_taken(w: &mut World, s: Scene) -> u32 {
    add_with(w, s, false)
}

/// Adds a meeting one letter tells you of beside others of its kind (the
/// men who asked to see you about leaving, `letters::for_leavers`): on your
/// calendar as any meeting, with no letter of its own.
pub(crate) fn add_listed(w: &mut World, s: Scene) -> u32 {
    add_with(w, s, false)
}

/// The moment of the step the clock is playing; dawn's lines are stamped
/// "all day", so a scene made then is born at dawn's minute.
pub(crate) fn step_now(w: &World) -> crate::calendar::Moment {
    match w.calendar.now {
        Some((_, m)) if m.timed() => m,
        Some((d, _)) => crate::calendar::zone::moment(d, super::super::clock::hour::DAWN),
        None => w.now(),
    }
}

fn add_with(w: &mut World, mut s: Scene, letter: bool) -> u32 {
    w.folk.next_scene += 1;
    s.id = w.folk.next_scene;
    s.team = s.team.or(Team::seat(w));
    // You are in every scene of yours: nobody across the table from you,
    // and nobody "also in the room", is you.
    if let Some(me) = crate::world::stories::seat_coach(w) {
        s.who.retain(|x| *x != Who::Coach(me));
    }
    s.born = Some(step_now(w));
    if s.minute.is_none() {
        s.minute = hour_in(&s.place).or_else(|| default_hour(w, &s));
    }
    let letter = super::calm::file(w, &mut s, letter);
    let id = s.id;
    if s.stops {
        let text = cal_text(&s);
        // The install meeting is one of your huge dates: a holiday comes
        // back for it (hands-on J18).
        let loud = if s.kind == Kind::InstallMeeting { Loudness::Huge } else { Loudness::Medium };
        super::post_mine(w, s.date, loud, true, CAL_RULE, &text);
    }
    if letter {
        super::letters::for_scene(w, &s);
    }
    // A call that rings already open (an agent calling back) begins here.
    if s.opened && !s.done {
        super::persona::talk::wrap::for_new(w, &s);
    }
    // A man who may leave is never lost: he is on the page of those who
    // asked (the calm first month).
    let leaver = s.with_staff && crate::world::portal_day::is_asked(&s);
    w.folk.scenes.push(s);
    trim(w);
    if leaver {
        super::calm::page(w);
    }
    id
}

/// How many meetings the list keeps once the finished ones are dropped.
pub const KEPT: usize = 80;

/// Keeps the list short by dropping the oldest finished meetings, never one
/// that is still open. An open meeting ends only on its own way: you hold
/// it, hand it on, or the day's sweeps hand it to your staff after its hour
/// or lapse it a week on (`day`, `overnight`), each with its own record.
/// The list once dropped the oldest open meeting whenever all 80 were open,
/// so a summer of portal and family calls deleted the first team meeting
/// on the calendar and a discipline ruling counting down, with no word
/// (screen gaps 12-22, gap 3). Open meetings stay bounded by those sweeps.
fn trim(w: &mut World) {
    while w.folk.scenes.len() > KEPT {
        let Some(k) = w.folk.scenes.iter().position(|x| x.done) else { break };
        w.folk.scenes.remove(k);
    }
}

/// A scene's line on the calendar: its title, after the kind of meeting
/// when the title alone doesn't say it ("Team meeting: Your first athletics
/// period", but "The trainer's report" alone).
fn cal_text(s: &Scene) -> String {
    let title = super::plain(&s.title);
    let kind = s.kind.name();
    let last = kind.rsplit(' ').next().unwrap_or(kind).trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    if title.is_empty() {
        kind.to_string()
    } else if title.to_lowercase().contains(&last) {
        title
    } else {
        format!("{kind}: {title}")
    }
}

/// The coach a staff meeting is about, when it is about one (a holdover
/// you meet, a firing, an interview, a coach's proposal to start a man).
pub(crate) fn subject_coach(w: &World, s: &Scene) -> Option<usize> {
    let one = match s.kind {
        Kind::Holdover | Kind::Firing | Kind::Interview => true,
        Kind::Proposal => matches!(s.c, 1 | 4 | 5),
        _ => false,
    };
    (one && s.a < w.coaches.len() as u64).then_some(s.a as usize)
}

/// The player a meeting is about, one of your men: a one-on-one, a
/// parent's call, a rule break or an arrest, a second opinion, a star's
/// ask. Closed when he leaves your team (sanity check J4,
/// `leaving::close`).
pub(crate) fn subject_player(s: &Scene) -> Option<u32> {
    let one =
        matches!(s.kind, Kind::OneOnOne | Kind::ParentCall | Kind::Discipline | Kind::SecondOpinion | Kind::StarPower);
    (one && s.a <= u32::MAX as u64).then_some(s.a as u32)
}

/// Who a meeting is with before it opens: the man it is about, as the
/// calendar knows him. A meeting names who's across only as its opener
/// writes its first lines (`begin`), so a meeting set for a later day had
/// nobody in it: a player's "wants a word after the meeting" showed no man
/// and no read on him until its morning (Cain 2026-12-20). The page for a
/// later meeting reads this; the opener still fills the room on the day.
pub fn across(w: &World, s: &Scene) -> Vec<Who> {
    if !s.who.is_empty() {
        return s.who.clone();
    }
    if let Some(id) = subject_player(s) {
        return vec![Who::Player(id)];
    }
    // The trainer brings his rest proposal himself.
    if s.kind == Kind::Proposal && s.c == 2 {
        return super::proposals::trainer(w, s).map(|c| vec![Who::Cast(c.r.token())]).unwrap_or_default();
    }
    subject_coach(w, s).map(|c| vec![Who::Coach(c)]).unwrap_or_default()
}

/// Clears the calendar's "waiting on you" mark for a scene once it is held
/// or handed, and the "still your call" lines an earlier talk about the
/// same coach left: this meeting decided him.
fn clear_mark(w: &mut World, s: &Scene) {
    if let Some(c) = subject_coach(w, s) {
        super::settle_calls(w, c);
    }
    let text = cal_text(s);
    // Its world day: a line posted after midnight Eastern is filed under
    // the next date.
    for (_, list) in w.calendar.events.range_mut(s.date..=s.date.add(1)) {
        for e in list.iter_mut().filter(|e| e.needs_decision && e.text == text) {
            e.needs_decision = false;
        }
    }
}

/// The scene with this id, opened (its first lines written) if it hasn't
/// been yet.
pub fn open(w: &mut World, id: u32) -> Option<Scene> {
    let k = w.folk.scenes.iter().position(|s| s.id == id)?;
    // A meeting your staff had is yours once you go to it.
    if w.folk.scenes[k].date <= w.today {
        super::calm::yours(w, id);
    }
    if !w.folk.scenes[k].opened && !w.folk.scenes[k].done {
        let mut s = w.folk.scenes[k].clone();
        begin(w, &mut s);
        if let Some(slot) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
            *slot = s;
        }
    }
    w.folk.scenes.iter().find(|s| s.id == id).cloned()
}

/// His first words, from line `from` on, wait for his first answer in a
/// talk you lead while your talks take typed lines (talk direction lane
/// TD1, item 3: "a head coach interviewing a candidate leads"; Cain's
/// discipline meeting, where the player he called in spoke first). With no
/// typed lines the talk plays on its picks, which answer what he said, so
/// he says it as it opens.
pub fn hold_first(w: &World, s: &mut Scene, from: usize) {
    if w.typed_talks {
        s.hold_from(from);
    }
}

/// His own business, from line `from` on (the news he heard, what he
/// wants from you), waits for its moment in a talk you lead while your
/// talks take typed lines (talk direction items 3 and 6): you called him,
/// so he answers the call, you set the subject, and he brings his own when
/// you give him room, the subject turns to it or the talk winds down
/// (`direction::moment`). Before this only a one-on-one's opener waited;
/// a recruit you called said hello, brought up your last loss and told you
/// what he wants before your first word (Cain 2026-12-13). With no typed
/// lines he says it as it opens, since the chips answer it.
pub fn hold_own(w: &World, s: &mut Scene, from: usize) {
    if w.typed_talks {
        s.hold_from(from);
        s.held_own = !s.held.is_empty();
    }
}

/// A talk begins: its first lines are written. Every other talk under way
/// with someone in its room wraps up first, the way a goodbye ends it:
/// you can't be with a man in two places at once (`wrap::for_new`; Cain
/// 2026-12-10: "if i start a second convo with the same person, the first
/// should be wrapped up"). Handing a meeting to your staff begins nothing
/// of yours (`hand_with`).
fn begin(w: &mut World, s: &mut Scene) {
    s.opened = true;
    super::persona::talk::wrap::for_new(w, s);
    dispatch_open(w, s);
    // A meeting that names who's across only as it opens.
    if !s.done {
        super::persona::talk::wrap::for_new(w, s);
    }
}

/// You pick an answer.
pub fn answer(w: &mut World, id: u32, code: u32) -> Result<Scene, String> {
    land(w, id, code, None)
}

/// The scene kinds that take no typed line (live talks, the core): press
/// and media were decided against (Cain 2026-11-07), and a story meeting's
/// moves are public statements on a page of their own, and how the world
/// took your hire is the papers, with nobody across (the older meetings'
/// thread, 2026-11-15). A one-on-one takes
/// typed lines once its hook is filled (`talks::ONE_ON_ONE_TYPED`, lane 9).
pub const NO_BOX: [Kind; 5] = [Kind::Press, Kind::PressIntro, Kind::Media, Kind::Story, Kind::HireReaction];

/// What `say` answers when a typed line reaches a pick that can't be undone
/// and the reading was not confirmed. The game layer asks first.
pub const ASK_FIRST: &str = "That can't be undone, so say which you meant first.";

/// The options a typed line can reach in this exchange: the picks on the
/// table and those behind "bring up something else" (`reach`), never one
/// that only moves around the talk.
pub fn options(s: &Scene) -> Vec<&Pick> {
    s.picks.iter().chain(s.reach.iter()).filter(|p| p.kind != PickKind::Nav).collect()
}

/// Whether a scene takes a typed line now: it is open and not over, its
/// kind takes them, a person is in it, and it has an option a line can
/// land on.
pub fn takes_typed(s: &Scene) -> bool {
    let kind_ok = !NO_BOX.contains(&s.kind) && (s.kind != Kind::OneOnOne || super::talks::ONE_ON_ONE_TYPED);
    kind_ok && s.opened && !s.done && !s.who.is_empty() && !options(s).is_empty()
}

/// Whether landing on this pick from a typed line asks first: the pick is
/// marked final, or the core's table lists it (`finals`).
pub fn asks_first(s: &Scene, p: &Pick) -> bool {
    p.kind == PickKind::Final || super::finals::is_final(s.kind, p.code) || super::captain::taken::armed(s, p.code)
}

/// A typed line (live talks, the core): it lands on one of the options the
/// scene can reach in this exchange (`options`), through the same dispatch
/// as a click, so the line bank picks its line with the same seeds and the
/// world after is the same as after the chip. What the line carried beyond
/// the pick rides on `Scene.heard` for that one answer. Your words go on the
/// scene's own line for the pick (`Said.typed`), never on a second line.
///
/// A pick that can't be undone (`asks_first`) is refused unless the reading
/// was confirmed, so no caller can skip the ask-first step. A one-on-one
/// reads its option from its own hook (`talks::one_on_one_say`).
pub fn say(w: &mut World, id: u32, mut heard: Heard, confirmed: bool) -> Result<Scene, String> {
    let s = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?;
    if s.done {
        return Err("That meeting is over.".into());
    }
    if !takes_typed(s) {
        return Err("This talk takes no typed lines.".into());
    }
    if heard.words.trim().is_empty() {
        return Err("Say something first.".into());
    }
    if heard.words.chars().count() > LIMIT {
        return Err(format!("A line is {LIMIT} characters at most."));
    }
    let code = if s.kind == Kind::OneOnOne {
        super::talks::one_on_one_say(w, s, &heard).ok_or("That answer isn't on the table.")?
    } else {
        heard.pick
    };
    // A talk's move may be said in any tone (screens topic 8), typed as
    // clicked (`talks::same_move`).
    let talk = s.kind == Kind::OneOnOne;
    let p = options(s)
        .into_iter()
        .find(|p| p.code == code || talk && super::talks::same_move(p.code, code))
        .ok_or("That answer isn't on the table.")?;
    if asks_first(s, p) && !confirmed {
        return Err(ASK_FIRST.into());
    }
    heard.pick = code;
    heard.len = heard.words.chars().count().min(u16::MAX as usize) as u16;
    // A claim about where your player stands is a promise about what he'll
    // see (the promise design, section 11).
    if let Some(p) = super::claims::truth::standing_promise(w, s, &heard) {
        heard.promise = Some(p);
    }
    let promise = heard.promise.clone().zip(super::claims::truth::your_player(w, s));
    let (facts, before) = (heard.facts.clone(), super::claims::check::before(w, s));
    let made = w.folk.promises.len();
    land(w, id, code, Some(heard))?;
    // The pick's own answer logs a promise on the reading's terms when it
    // makes one (a one-on-one's promise); the line adds none beyond it.
    if let Some((p, him)) = promise.filter(|_| w.folk.promises.len() == made) {
        super::talks::typed_promise(w, id, him, &p);
    }
    super::claims::check::landed(w, id, &facts, before);
    w.folk.scenes.iter().find(|s| s.id == id).cloned().ok_or_else(|| "No such meeting.".into())
}

/// Lands an answer, clicked (`heard` none) or typed. The scene is written
/// back into the world after, and `heard` is cleared first and after, so a
/// later chip never finds an old one.
///
/// What is on the table after: an answer that ends the meeting clears it,
/// and one that moves the meeting on lays the next picks. One that does
/// neither (a question of yours, an errand on the side) isn't your answer
/// to him, so the rest of the table stays as it was, without the pick you
/// used. The answer reads the table as it was from `Scene.table`: `picks`
/// is empty for the next ones it lays.
fn land(w: &mut World, id: u32, code: u32, heard: Option<Heard>) -> Result<Scene, String> {
    let k = w.folk.scenes.iter().position(|s| s.id == id).ok_or("No such meeting.")?;
    let mut s = w.folk.scenes[k].clone();
    s.heard = None;
    if s.done {
        return Err("That meeting is over.".into());
    }
    if s.date > w.today && !s.opened {
        return Err(format!("That meeting is set for {}.", date_text(s.date)));
    }
    if !s.opened {
        begin(w, &mut s);
    }
    // His first words, held for a typed line, come before your answer.
    s.release_held();
    // A talk's move may be said in any tone (screens topic 8).
    let talk = matches!(s.kind, Kind::OneOnOne);
    let Some(mut picked) = s
        .picks
        .iter()
        .chain(s.reach.iter())
        .find(|p| p.code == code)
        .or_else(|| s.picks.iter().find(|p| talk && super::talks::same_move(p.code, code)))
        .cloned()
    else {
        return Err("That answer isn't on the table.".into());
    };
    if picked.code != code {
        picked.tone = super::takeover::Tone::from(code % 10).name().to_string();
        picked.code = code;
    }
    s.table = std::mem::take(&mut s.picks);
    let before = s.lines.len();
    let words = heard.as_ref().map(|h| h.words.clone());
    s.heard = heard;
    dispatch_answer(w, &mut s, code, &picked);
    s.heard = None;
    if !s.done && s.picks.is_empty() {
        s.keep_table(code);
    }
    s.table.clear();
    if let Some(words) = words {
        put_typed(&mut s, before, &picked.label, words, your_name(w));
    }
    s.step = s.step.saturating_add(1);
    if s.done {
        clear_mark(w, &s);
        log_scene(w, &s);
    }
    if let Some(slot) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
        *slot = s.clone();
    }
    Ok(s)
}

/// Puts typed words on the line the answer wrote for you. An answer that
/// ends the meeting without a line of yours gets one, with the chip's
/// words, just before what it wrote, so the transcript still shows what you
/// said. A meeting that goes on gets no extra line, so there the words
/// ride only on the poll's answer.
fn put_typed(s: &mut Scene, before: usize, label: &str, words: String, name: String) {
    let from = before.min(s.lines.len());
    match s.lines[from..].iter_mut().find(|l| l.by == 1) {
        Some(l) => l.typed = Some(words),
        None if s.done => {
            let line = Said { by: 1, name, text: label.to_string(), typed: Some(words), ..Said::default() };
            s.lines.insert(from, line);
        }
        None => {}
    }
}

/// Hands a scene to your staff: it plays out the way your staff would
/// play it (calendar topic 10). A stay-or-go talk carries your standing
/// order (`aim`).
pub fn hand(w: &mut World, id: u32) -> Result<Scene, String> {
    hand_with(w, id, None)
}

/// Hands a scene to your staff with what you want from it (sanity check
/// J12): the aim you picked on the sheet, else your standing order. Only a
/// stay-or-go talk takes one (`aim::takes_aim`).
pub fn hand_with(w: &mut World, id: u32, aim: Option<super::aim::Aim>) -> Result<Scene, String> {
    let k = w.folk.scenes.iter().position(|s| s.id == id).ok_or("No such meeting.")?;
    let mut s = w.folk.scenes[k].clone();
    if s.done {
        return Err("That meeting is over.".into());
    }
    hand_away(w, &mut s, aim);
    // What only you could answer, handed on: he was left waiting.
    super::persona::coming::handed(w, &mut s);
    s.done = true;
    s.picks.clear();
    clear_mark(w, &s);
    log_scene(w, &s);
    if s.with_staff {
        super::calm::held(w, &s);
    }
    if let Some(slot) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
        *slot = s.clone();
    }
    Ok(s)
}

/// Meetings that stay yours on your doctor's orders: your home, your own
/// career and the calls you choose to make. Everything else on your calendar
/// is your acting head coach's while you're out.
fn yours_when_out(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Family
            | Kind::Date
            | Kind::JobInterview
            | Kind::JobCall
            | Kind::Backchannel
            | Kind::ReachOut
            | Kind::Negotiation
            | Kind::Interview
            | Kind::Firing
            | Kind::Reference
            | Kind::Sitdown
            | Kind::Compliance
    )
}

/// Meetings a suspension leaves yours: your home, your own career, your
/// case, and your employer where the ban reaches only your team (an athletic
/// director or a principal is neither staff nor a player; an NFL club's ban
/// is the whole club's).
fn yours_when_suspended(kind: Kind, nfl: bool) -> bool {
    matches!(
        kind,
        Kind::Family
            | Kind::Date
            | Kind::JobInterview
            | Kind::JobCall
            | Kind::Backchannel
            | Kind::ReachOut
            | Kind::Compliance
    ) || !nfl && matches!(kind, Kind::BossFirst | Kind::BossMeeting)
}

/// Meetings nobody can hold for you, which wait until you're back: your
/// boss, and under a suspension the calls on your staff and players that are
/// yours to make.
fn waits_for_you(kind: Kind, suspended: bool) -> bool {
    matches!(kind, Kind::BossFirst | Kind::BossMeeting)
        || suspended
            && matches!(kind, Kind::Interview | Kind::Firing | Kind::Reference | Kind::Sitdown | Kind::Negotiation)
}

/// Whether `kind` stays yours while you're off the job: by the suspension's
/// rules when you're barred, else by your doctor's orders'.
fn stays_yours(w: &World, kind: Kind, suspended: bool) -> bool {
    let nfl = matches!(w.seat_team(), Some((crate::calendar::Level::Nfl, _)));
    if suspended { yours_when_suspended(kind, nfl) } else { yours_when_out(kind) }
}

/// Whether you can start a meeting of `kind` today: not while you're out on
/// your doctor's orders or barred by your own suspension, unless it is one
/// `cover` leaves yours. The error says why, and the day you can again.
pub fn can_hold(w: &World, kind: Kind) -> Result<(), String> {
    use crate::world::infractions::sitting;
    let suspended = sitting::barred(w, w.today);
    if !suspended && super::you::out_now(w).is_none() || stays_yours(w, kind, suspended) {
        return Ok(());
    }
    let why = if suspended { "You're suspended" } else { "You're home on your doctor's orders" };
    Err(off_words(why, back_on_duty(w)))
}

/// Whether you may make a roster move today (an offer, a cut, NIL, a trade
/// answer): not while your suspension bars you, by the same rule and words as
/// `can_hold`. Your doctor's orders leave these yours.
pub fn can_move(w: &World) -> Result<(), String> {
    use crate::world::infractions::sitting;
    if !sitting::barred(w, w.today) {
        return Ok(());
    }
    Err(off_words("You're suspended", sitting::back_from(w)))
}

/// Why you can't, and the first day you can again.
fn off_words(why: &str, back: Option<crate::calendar::Date>) -> String {
    match back {
        Some(d) => format!("{why}. You can do this again on {}.", crate::calendar::date_text(d)),
        None => format!("{why}. You can do this again once it's over."),
    }
}

/// The first day you're back on the job, within a year and more.
fn back_on_duty(w: &World) -> Option<crate::calendar::Date> {
    (1..=400).map(|k| w.today.add(k)).find(|&d| !super::you::off_duty(w, d))
}

/// Out on your doctor's orders (coach life CL1) or barred by your own
/// suspension (`sitting::barred`), today's meetings are your acting head
/// coach's: he meets the press and runs the rest, and nobody holds it
/// against you. What nobody can stand in for waits until you're back. Run at
/// the end of every clock step.
pub(crate) fn cover(w: &mut World) {
    use crate::world::infractions::sitting::{self, Leads};
    let sick = super::you::out_now(w);
    let suspended = sitting::barred(w, w.today);
    if sick.is_none() && !suspended {
        return;
    }
    let due: Vec<(u32, Kind, Option<u16>)> = w
        .folk
        .scenes
        .iter()
        .filter(|s| !s.done && s.date <= w.today && !stays_yours(w, s.kind, suspended))
        .map(|s| (s.id, s.kind, s.minute))
        .collect();
    if due.is_empty() {
        return;
    }
    // A suspended man's games, and so his meetings, are the sideline's.
    let man = match sick.as_ref() {
        Some(_) => super::you::your_stand_in(w).map(Leads::Coach),
        None => sitting::leads(w),
    };
    let name = man.and_then(|m| match m {
        Leads::Coach(c) => Some(w.coaches[c].name.clone()),
        Leads::Teacher(k) => w.hs_assistant(k).map(|a| a.name.clone()),
    });
    let who = name.map_or_else(|| "your staff".to_string(), |n| format!("{n}, your acting head coach"));
    let back = match sick {
        Some(out) if !suspended => out.back,
        _ => back_on_duty(w).unwrap_or(w.today.add(400)),
    };
    for (id, kind, minute) in due {
        if waits_for_you(kind, suspended) {
            reschedule(w, id, back, minute);
        } else {
            take_while_out(w, id, &who);
        }
    }
}

/// `who` takes meeting `id` for you. Where your staff's ordinary hand would
/// cost you somebody's trust or mood for not being there, nothing is
/// charged: you're home on your doctor's orders, or suspended.
fn take_while_out(w: &mut World, id: u32, who: &str) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == id) else { return };
    let mut s = w.folk.scenes[k].clone();
    let by = crate::text::upper_first(who);
    s.handed = Some(who.to_string());
    match s.kind {
        Kind::Press | Kind::PressIntro => s.outcome.push(format!("{by} met the press.")),
        Kind::Booster if super::backers::is_pass_test(&s) => hand_away(w, &mut s, None),
        Kind::Booster
        | Kind::Parents
        | Kind::ParentCall
        | Kind::OldCoach
        | Kind::StarPower
        | Kind::Proposal
        | Kind::TeamMeeting => s.outcome.push(format!("{by} covered it while you're out.")),
        // Your staff's own routine, at no cost.
        Kind::Recruiting | Kind::FlightRisks | Kind::Trainer => super::takeover::settle(w, &mut s),
        _ => hand_away(w, &mut s, None),
    }
    close_for_you(w, s);
}

/// Closes a meeting somebody else settled for you.
pub(crate) fn close_for_you(w: &mut World, mut s: Scene) {
    s.done = true;
    s.picks.clear();
    clear_mark(w, &s);
    log_scene(w, &s);
    let id = s.id;
    if let Some(slot) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
        *slot = s;
    }
}

/// Your staff plays a meeting the way they would: with `aim` when you
/// picked one, else your standing order.
fn hand_away(w: &mut World, s: &mut Scene, aim: Option<super::aim::Aim>) {
    s.aim = super::aim::for_hand(w, s, aim);
    if !s.opened {
        s.opened = true;
        // A recruit talk you never opened is your staff's alone: opening it
        // would put his first question and the news on your own file.
        if !s.kind.is_pitch() {
            dispatch_open(w, s);
        }
    }
    // What he would have said as it opened is on the record of how your
    // staff played it.
    s.release_held();
    dispatch_hand(w, s);
    // Your staff's meeting teaches you nothing.
    crate::world::ten::growth::handed(w, s.id);
}

/// Takes a meeting's line off the calendar: it moved, or it won't be held.
pub(crate) fn off_calendar(w: &mut World, s: &Scene) {
    let text = cal_text(s);
    // A line posted after midnight Eastern is filed under the next date.
    for (_, list) in w.calendar.events.range_mut(s.date..=s.date.add(1)) {
        list.retain(|e| !(e.rule == CAL_RULE && e.text == text));
    }
}

/// Moves a meeting that waits to another day and hour, its calendar line
/// with it (the portal's opening day, `portal_day`). Its letter keeps the
/// day it was written for.
pub(crate) fn reschedule(w: &mut World, id: u32, date: Date, minute: Option<u16>) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == id && !s.done) else { return };
    let was = w.folk.scenes[k].clone();
    let text = cal_text(&was);
    off_calendar(w, &was);
    let s = &mut w.folk.scenes[k];
    s.date = date;
    s.minute = minute;
    if s.stops {
        super::post_mine(w, date, Loudness::Medium, true, CAL_RULE, &text);
    }
}

/// Whether a meeting set for a later day can be moved up to today: one
/// that is about one man (a player or a coach) and hasn't opened, so you
/// can call him in now the way a real coach would (Cain 2026-12-21: a
/// player's "wants a word after the meeting" opened only on its morning,
/// and Talk on his page led to the same locked meeting). A check-in is
/// held where you are the day it is made, never set ahead.
pub fn can_move_up(w: &World, s: &Scene) -> bool {
    !s.done
        && !s.opened
        && s.date > w.today
        && !super::talks::is_check_in(s)
        && matches!(across(w, s).as_slice(), [Who::Player(_) | Who::Coach(_)])
}

/// Calls a man in today for a meeting set for a later day. The meeting is
/// the same one: its title, what it is about, who asked for it and why stay
/// as they were, and only its day moves (its calendar line with it, its hour
/// to the day's first stop). It costs what it would have cost on its day.
pub fn move_up(w: &mut World, id: u32) -> Result<(), String> {
    let s = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?;
    if s.done {
        return Err("That meeting is over.".into());
    }
    if s.opened || s.date <= w.today {
        return Err("That meeting is open already.".into());
    }
    if !can_move_up(w, s) {
        return Err("That meeting can't be moved up.".into());
    }
    let today = w.today;
    super::calm::yours(w, id);
    reschedule(w, id, today, None);
    Ok(())
}

/// Sets how loud a meeting's calendar line is (an arrest of a starter is a
/// huge moment of yours, hands-on J19, so a holiday comes back for it).
pub(crate) fn loud(w: &mut World, id: u32, loud: Loudness) {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id && s.stops) else { return };
    let (text, date) = (cal_text(s), s.date);
    if let Some(list) = w.calendar.events.get_mut(&date) {
        for e in list.iter_mut().filter(|e| e.rule == CAL_RULE && e.text == text) {
            e.loud = loud;
        }
    }
}

/// What the clock's sweeps do with a meeting you didn't hold: hand it to
/// your staff, or, for an arrest, hold the man for your ruling (J19). An
/// arrest already held waits for you.
fn sweep(w: &mut World, id: u32) {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id) else { return };
    if super::arrests::interim(s) {
        if !super::arrests::is_held(w, s) {
            super::arrests::hold(w, id);
        }
        return;
    }
    let _ = hand(w, id);
}

/// Ends a scene you left open without handing it on: `end` writes what
/// it came to, and what was said stands.
pub(crate) fn leave(w: &mut World, id: u32, end: impl FnOnce(&mut World, &mut Scene)) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == id) else { return };
    let mut s = w.folk.scenes[k].clone();
    if s.done {
        return;
    }
    end(w, &mut s);
    s.done = true;
    s.picks.clear();
    clear_mark(w, &s);
    log_scene(w, &s);
    if let Some(slot) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
        *slot = s;
    }
}

/// The meetings waiting for you on a morning: Continue stops for them.
pub fn due(w: &World, d: Date) -> Option<String> {
    let n = w.folk.scenes.iter().filter(|s| !s.done && s.stops && s.date == d).count();
    if n == 0 {
        return None;
    }
    let first = w.folk.scenes.iter().find(|s| !s.done && s.stops && s.date == d)?;
    let title = super::plain(&first.title);
    Some(if n == 1 { cal_text(first) } else { format!("{} meetings today, starting with {title}", n) })
}

/// The meetings waiting for you right now: dated ones whose hour has come
/// (or that have no hour) and that you have neither held nor handed on.
/// Continue does not pass them: you hold each one or hand it to your staff
/// first. One that is still ahead today does not wait yet.
pub fn waiting(w: &World) -> Vec<&Scene> {
    let now = w.now();
    let z = w.seat_zone();
    let mut v: Vec<&Scene> = w
        .folk
        .scenes
        .iter()
        .filter(|s| !s.done && s.stops && s.date <= w.today)
        .filter(|s| match s.minute {
            Some(m) if s.date == w.today => z.to_eastern(crate::calendar::Moment::at(s.date, m / 60, m % 60)) <= now,
            _ => true,
        })
        .collect();
    v.sort_by_key(|s| s.id);
    v
}

/// Today's routine meetings (`Kind::routine`): every one that stops you,
/// dated today or left from before, that you have neither held nor handed
/// on, the ones whose hour is still ahead today too, in the order they
/// came. Continue's "Hand today's routine meetings to my staff" hands
/// them all on at once; a call made later today still rings.
pub fn routine_today(w: &World) -> Vec<&Scene> {
    let mut v: Vec<&Scene> =
        w.folk.scenes.iter().filter(|s| !s.done && s.stops && s.date <= w.today && s.kind.routine()).collect();
    v.sort_by_key(|s| s.id);
    v
}

/// The moment a meeting that stops you starts to wait for you: its hour
/// (a scene with no hour, your first section of its day), or the moment it
/// was made when that came later (a call made after its hour rings as it
/// is made).
pub fn rings(w: &World, s: &Scene) -> crate::calendar::Moment {
    let z = w.seat_zone();
    let at = match s.minute {
        Some(m) => z.to_eastern(crate::calendar::Moment::at(s.date, m / 60, m % 60)),
        None => crate::calendar::zone::moment(s.date, z.stops(s.date)[0]),
    };
    s.born.map_or(at, |b| at.max(b))
}

/// A meeting or call that has started to ring since the clock last stood
/// (any not in `before`, the ones already waiting): Continue stands for it
/// at once (`clock::continue_until_needed`).
pub fn rings_now(w: &World, before: &[u32]) -> bool {
    let now = w.now();
    w.folk
        .scenes
        .iter()
        .any(|s| !s.done && s.stops && s.date <= w.today && !before.contains(&s.id) && rings(w, s) <= now)
}

/// Whether a scene is held at its hour or not at all: a meeting that stops
/// you, and the postgame press conference, which waits for you without
/// stopping the clock (`press::postgame`). The sweeps hand it on once its
/// hour has passed; a scene that waits for you some other way (a weekly
/// press availability, a call, a ruling) lapses a week on.
pub fn on_its_day(s: &Scene) -> bool {
    s.stops || super::press::postgame(s)
}

/// The end of the clock's day (1 AM, the day runs from 5 AM): a meeting
/// that stops you and whose hour has passed is handed to your staff. A
/// holiday or a jump comes back at the first section of the next day,
/// before the office hour that `day` hands at, so without this a meeting
/// of the last evening (a Ground call at 3 PM on the day before it ends)
/// would still be waiting when the holiday ends, late and still stopping.
pub(crate) fn overnight(w: &mut World, d: Date) {
    let now = crate::calendar::zone::moment(d, super::super::clock::hour::OVERNIGHT);
    let z = w.seat_zone();
    let late: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| !s.done && (on_its_day(s) || s.with_staff) && s.date <= d)
        // One made in this same step (a call at 1 AM) can't have waited.
        .filter(|s| !s.born.is_some_and(|b| b >= now))
        .filter(|s| match s.minute {
            Some(m) if s.date == d => z.to_eastern(crate::calendar::Moment::at(s.date, m / 60, m % 60)) < now,
            _ => true,
        })
        .map(|s| s.id)
        .collect();
    for id in late {
        sweep(w, id);
    }
}

/// The end of a day: a meeting you didn't hold (and the postgame press
/// conference, `on_its_day`) is handed to your staff; a scene that waited
/// a week (a weekly press availability, a call) lapses the same way.
pub(crate) fn day(w: &mut World, d: Date) {
    // A meeting with its hour waits for it: it is handed only once its hour
    // has passed (the six-part day, topic 8), the next morning's office
    // hours at the latest.
    let now = crate::calendar::zone::moment(d, super::super::clock::hour::OFFICE);
    let z = w.seat_zone();
    // A scene born in this very step (the desk's family call, made at the
    // same office hour) is yours for the day: it can't have waited. Nor can
    // one made this morning while "Finish the day" plays to the morning
    // after (a coordinator's 7 AM case, an hour before this step in
    // Mountain time).
    let born_to_wait =
        if w.calendar.morning_after { crate::calendar::zone::moment(d, super::super::clock::hour::DAWN) } else { now };
    let due = |s: &Scene| {
        if s.born.is_some_and(|b| b >= born_to_wait) {
            return false;
        }
        match s.minute {
            Some(m) if s.date == d => z.to_eastern(crate::calendar::Moment::at(s.date, m / 60, m % 60)) < now,
            _ => s.date <= d,
        }
    };
    let late: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| !s.done && if on_its_day(s) || s.with_staff { due(s) } else { s.date.add(7) <= d })
        .map(|s| s.id)
        .collect();
    for id in late {
        sweep(w, id);
    }
}

fn log_scene(w: &mut World, s: &Scene) {
    // A talk a story's private move opened tells its story (J9).
    crate::world::storylines::private::ended(w, s);
    let text = if s.outcome.is_empty() {
        match &s.handed {
            Some(h) => format!("Handed to {h}."),
            None => "Held.".to_string(),
        }
    } else {
        s.outcome.join(" ")
    };
    let source = match &s.handed {
        Some(h) => format!("{} (handed to {h})", s.kind.name()),
        None => s.kind.name().to_string(),
    };
    let topic = match s.kind {
        Kind::Press | Kind::PressIntro | Kind::Media => "press",
        Kind::BossFirst | Kind::BossMeeting => "boss",
        Kind::Booster => "boosters",
        Kind::OneOnOne
        | Kind::TeamMeeting
        | Kind::TeamTalk
        | Kind::Parents
        | Kind::ParentCall
        | Kind::Council
        | Kind::Captains
        | Kind::PositionRoom => "talk",
        Kind::Holdover | Kind::StaffLine | Kind::Interview | Kind::Firing | Kind::Proposal => "staff",
        Kind::Discipline | Kind::Ritual => "rules",
        Kind::ReachOut | Kind::Trip | Kind::JobCall | Kind::Backchannel => "network",
        Kind::Story => "press",
        Kind::HomeVisit
        | Kind::CollegeCall
        | Kind::CombineTalk
        | Kind::PortalCall
        | Kind::PortalVisit
        | Kind::SigneeRelease
        | Kind::RecruitCall
        | Kind::RecruitMessage
        | Kind::FamilyCall
        | Kind::OfficialTalk
        | Kind::DraftTalk => "recruiting",
        Kind::JobInterview => "network",
        Kind::StaffMeeting | Kind::Sitdown | Kind::Reference | Kind::InstallMeeting => "staff",
        Kind::Ground => "recruiting",
        Kind::Capital => "boosters",
        Kind::Date => "life",
        _ => "place",
    };
    super::note(w, topic, source, format!("{}: {text}", s.title), None);
}

fn dispatch_open(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::OneOnOne
        | Kind::TeamMeeting
        | Kind::TeamTalk
        | Kind::Parents
        | Kind::ParentCall
        | Kind::StaffLine
        | Kind::Council
        | Kind::PositionRoom => super::talks::open(w, s),
        Kind::Press | Kind::PressIntro => super::press::open(w, s),
        Kind::BossFirst | Kind::BossMeeting => super::boss::open(w, s),
        Kind::Discipline | Kind::Ritual => super::rules::open(w, s),
        Kind::ReachOut | Kind::Trip | Kind::JobCall => super::network::open(w, s),
        Kind::Interview | Kind::Firing | Kind::Proposal => super::staffing::open(w, s),
        Kind::StarPower | Kind::SecondOpinion | Kind::Family => super::life::open(w, s),
        Kind::Story => crate::world::storylines::moves::open(w, s),
        Kind::Backchannel => super::backchannel::open(w, s),
        Kind::Negotiation => super::persona::negotiate::open(w, s),
        Kind::HomeVisit
        | Kind::CollegeCall
        | Kind::JobInterview
        | Kind::StaffMeeting
        | Kind::CombineTalk
        | Kind::PortalCall
        | Kind::PortalVisit
        | Kind::RecruitCall
        | Kind::RecruitMessage
        | Kind::FamilyCall
        | Kind::OfficialTalk => super::dialogue::open(w, s),
        Kind::DraftTalk => super::persona::draft::scene::open(w, s),
        Kind::Sitdown | Kind::Reference => super::persona::office::open(w, s),
        Kind::Compliance => crate::world::infractions::yours::open(w, s),
        Kind::Ground => crate::world::ground::scenes::open(w, s),
        Kind::Date => super::dating::open(w, s),
        Kind::Capital => crate::world::capital::scenes::open(w, s),
        Kind::InstallMeeting => super::install_meet::open(w, s),
        Kind::Captains => super::captain::meet(w, s),
        _ => super::takeover::open(w, s),
    }
}

fn dispatch_answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    match s.kind {
        Kind::OneOnOne
        | Kind::TeamMeeting
        | Kind::TeamTalk
        | Kind::Parents
        | Kind::ParentCall
        | Kind::StaffLine
        | Kind::Council
        | Kind::PositionRoom => super::talks::answer(w, s, code, picked),
        Kind::Press | Kind::PressIntro => super::press::answer(w, s, code, picked),
        Kind::BossFirst | Kind::BossMeeting => super::boss::answer(w, s, code, picked),
        Kind::Discipline | Kind::Ritual => super::rules::answer(w, s, code, picked),
        Kind::ReachOut | Kind::Trip | Kind::JobCall => super::network::answer(w, s, code, picked),
        Kind::Interview | Kind::Firing | Kind::Proposal => super::staffing::answer(w, s, code, picked),
        Kind::StarPower | Kind::SecondOpinion | Kind::Family => super::life::answer(w, s, code, picked),
        Kind::Story => crate::world::storylines::moves::answer(w, s, code, picked),
        Kind::Backchannel => super::backchannel::answer(w, s, code, picked),
        Kind::Negotiation => super::persona::negotiate::answer(w, s, code),
        Kind::HomeVisit
        | Kind::CollegeCall
        | Kind::JobInterview
        | Kind::StaffMeeting
        | Kind::CombineTalk
        | Kind::PortalCall
        | Kind::PortalVisit
        | Kind::RecruitCall
        | Kind::RecruitMessage
        | Kind::FamilyCall
        | Kind::OfficialTalk => super::dialogue::answer(w, s, code, picked),
        Kind::DraftTalk => super::persona::draft::scene::answer(w, s, code, picked),
        Kind::Sitdown | Kind::Reference => super::persona::office::answer(w, s, code, picked),
        Kind::Compliance => crate::world::infractions::yours::answer(w, s, code),
        Kind::Ground => crate::world::ground::scenes::answer(w, s, code),
        Kind::Date => super::dating::answer(w, s, code),
        Kind::Capital => crate::world::capital::scenes::answer(w, s, code),
        Kind::InstallMeeting => super::install_meet::answer(w, s, code, picked),
        Kind::Captains => super::captain::answer(w, s, code),
        _ => super::takeover::answer(w, s, code, picked),
    }
}

fn dispatch_hand(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::OneOnOne | Kind::TeamMeeting | Kind::TeamTalk | Kind::Parents | Kind::ParentCall | Kind::StaffLine => {
            super::talks::hand(w, s)
        }
        Kind::Press | Kind::PressIntro => super::press::hand(w, s),
        Kind::BossFirst | Kind::BossMeeting => super::boss::hand(w, s),
        Kind::Discipline | Kind::Ritual => super::rules::hand(w, s),
        Kind::ReachOut | Kind::Trip | Kind::JobCall => super::network::hand(w, s),
        Kind::Interview | Kind::Firing | Kind::Proposal => super::staffing::hand(w, s),
        Kind::StarPower | Kind::SecondOpinion | Kind::Family => super::life::hand(w, s),
        Kind::Story => crate::world::storylines::moves::hand(w, s),
        Kind::Backchannel => super::backchannel::hand(w, s),
        Kind::Negotiation => super::persona::negotiate::hand(w, s),
        Kind::HomeVisit
        | Kind::CollegeCall
        | Kind::JobInterview
        | Kind::StaffMeeting
        | Kind::CombineTalk
        | Kind::PortalCall
        | Kind::PortalVisit
        | Kind::RecruitCall
        | Kind::RecruitMessage
        | Kind::FamilyCall
        | Kind::OfficialTalk => super::dialogue::hand(w, s),
        Kind::DraftTalk => super::persona::draft::scene::hand(w, s),
        Kind::Sitdown | Kind::Reference => super::persona::office::hand(w, s),
        Kind::Compliance => crate::world::infractions::yours::hand(w, s),
        Kind::Ground => crate::world::ground::scenes::hand(w, s),
        Kind::Date => super::dating::hand(w, s),
        Kind::Capital => crate::world::capital::scenes::hand(w, s),
        Kind::InstallMeeting => super::install_meet::hand(w, s),
        Kind::Captains => super::captain::hand(w, s),
        _ => super::takeover::hand(w, s),
    }
}

/// Your name for scenes: "Coach Hale" to players, your full name in print.
pub fn your_last(w: &World) -> String {
    let n = w.career.as_ref().map_or("Coach".to_string(), |c| c.you.name.clone());
    let parts: Vec<&str> = n.split_whitespace().collect();
    match parts.as_slice() {
        [.., l, s] if matches!(*s, "Jr." | "II" | "III" | "IV") => l.to_string(),
        [.., l] => l.to_string(),
        _ => n,
    }
}

pub fn your_name(w: &World) -> String {
    w.career.as_ref().map_or("You".to_string(), |c| c.you.name.clone())
}

/// The hour a place line names ("the team room, 7:30 PM", "11 AM", as
/// `calendar::clock` writes it; a line bank's "7:30 p.m." too), in
/// minutes after midnight.
pub fn hour_in(place: &str) -> Option<u16> {
    let low = place.to_lowercase().replace("a.m.", "am").replace("p.m.", "pm");
    let word = |x: &str| low.split(|c: char| !c.is_ascii_alphanumeric()).any(|t| t == x);
    // The last " am" or " pm" that ends a word.
    let last = |pat: &str| {
        low.match_indices(pat)
            .map(|(k, _)| k)
            .filter(|&k| low[k + pat.len()..].chars().next().is_none_or(|c| !c.is_ascii_alphanumeric()))
            .last()
    };
    let (k, pm) = match (last(" am"), last(" pm")) {
        (Some(a), Some(p)) => (a.max(p), p > a),
        (Some(a), None) => (a, false),
        (None, Some(p)) => (p, true),
        _ if word("noon") => return Some(12 * 60),
        _ if word("midnight") => return Some(0),
        _ => return None,
    };
    let start = low[..k].rfind(|c: char| !(c.is_ascii_digit() || c == ':')).map_or(0, |i| i + 1);
    let t = &low[start..k];
    let (h, m) = match t.split_once(':') {
        Some((h, m)) => (h.parse::<u16>().ok()?, m.parse::<u16>().ok()?),
        None => (t.parse::<u16>().ok()?, 0),
    };
    if !(1..=12).contains(&h) || m > 59 {
        return None;
    }
    let h24 = match (h, pm) {
        (12, false) => 0,
        (12, true) => 12,
        (h, true) => h + 12,
        (h, false) => h,
    };
    Some(h24 * 60 + m)
}

/// A meeting's hour where its line names none (the six-part day, topic 8,
/// proposed, not confirmed): the boss in office hours (10 AM), a booster
/// or the parents in the evening (7 PM), a recruit by phone at night
/// (8 PM), a player or a staff talk after practice, the weekly press at the
/// program's own hour. Others open at the day's first stop.
fn default_hour(w: &World, s: &Scene) -> Option<u16> {
    let after_practice = || {
        let (level, t) = w.seat_team()?;
        let tier = match level {
            crate::calendar::Level::HighSchool => crate::training::rules::Tier::High,
            crate::calendar::Level::Nfl => crate::training::rules::Tier::Pro,
            _ => crate::training::rules::Tier::College,
        };
        let d =
            crate::training::days::practice_start(w, tier, t, s.date) + crate::training::days::practice_length(tier);
        Some(d + 15)
    };
    match s.kind {
        Kind::BossFirst | Kind::BossMeeting | Kind::Firing | Kind::Interview | Kind::Plan => Some(10 * 60),
        Kind::Booster | Kind::Parents => Some(19 * 60),
        Kind::Recruiting | Kind::ReachOut => Some(20 * 60),
        Kind::OneOnOne
        | Kind::Discipline
        | Kind::StarPower
        | Kind::Trainer
        | Kind::StaffReport
        | Kind::StaffLine
        | Kind::Captains => after_practice(),
        Kind::Press => super::press::press_hour(w, s),
        Kind::PressIntro => Some(12 * 60),
        _ => None,
    }
}

#[cfg(test)]
mod hour_tests {
    #[test]
    fn hours_in_place_lines() {
        assert_eq!(super::hour_in("Ross-Ade Pavilion, the team room, 7:30 PM"), Some(19 * 60 + 30));
        assert_eq!(super::hour_in("The media room, 11 AM"), Some(11 * 60));
        assert_eq!(super::hour_in("The athletic director's office, 3 PM"), Some(15 * 60));
        assert_eq!(super::hour_in("Your practice fields, 8 AM: stations"), Some(8 * 60));
        assert_eq!(super::hour_in("The team room, 7:30 p.m."), Some(19 * 60 + 30));
        assert_eq!(super::hour_in("The principal's office, 12 AM"), Some(0));
        assert_eq!(super::hour_in("The media room"), None);
        assert_eq!(super::hour_in("The facility's auditorium, noon"), Some(12 * 60));
        assert_eq!(super::hour_in("The weight room, in the afternoon"), None);
    }
}
