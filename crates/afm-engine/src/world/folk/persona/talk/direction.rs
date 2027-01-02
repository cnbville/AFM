//! Your direction (talk direction lane TD3, items 1, 2 and 6).
//!
//! The ear reads where you take the talk, beside what your line does: what
//! to talk about now, what to leave for later, what not to talk about
//! (`Steer`, item 1). The talk keeps it until you change it or its moment
//! comes (`Kept` on `store::Open`, item 2): he answers inside it, and his
//! own asks wait for their moment (`moment`, item 6): when you give him the
//! floor, when the talk reaches the subject, at the wrap-up, straight away
//! when it's his talk, or when it can't wait. Before it the game queued his
//! heaviest want from your second line on, so asked about himself Malcolm
//! Finley answered and turned to "the room or the scheme" in the same
//! breath (Cain 2026-12-10: "it's why he talks about scheme after i
//! specifically told him i want to focus on private first").
//!
//! Every size here is proposed, not confirmed.

use super::super::ear::{Act, Reading};
use super::super::knows::Topic;
use super::super::wants::{Want, WantKind};
use super::lead::Leads;
use crate::world::World;
use crate::world::folk::talks::Subject as TalkSubject;

/// What a talk can be on, as people steer one: coarse on purpose, since
/// "let's keep this about your family" or "we'll get to money" names a
/// part of life, never one of the game's topics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    /// The man himself and his life away from football: his family, home,
    /// where he's from, how he came up, who he is.
    Him,
    /// Football: the scheme, his role, his work, the job's football.
    Football,
    /// Money: pay, a contract, NIL, the budget.
    Money,
    /// His own future: his career and next step, other jobs, the portal, his
    /// own draft.
    Future,
    /// Classes and grades.
    School,
    /// The program or the club: its goals, its name, its recruiting, its
    /// draft picks and trades.
    Program,
}

impl Subject {
    pub const ALL: [Subject; 6] =
        [Subject::Him, Subject::Football, Subject::Money, Subject::Future, Subject::School, Subject::Program];

    /// The ear's word for it.
    pub fn key(self) -> &'static str {
        match self {
            Subject::Him => "him",
            Subject::Football => "football",
            Subject::Money => "money",
            Subject::Future => "future",
            Subject::School => "school",
            Subject::Program => "program",
        }
    }

    pub fn of_key(k: &str) -> Option<Subject> {
        Subject::ALL.into_iter().find(|s| s.key() == k.trim())
    }

    /// What it means, for the ear's form.
    pub fn meaning(self) -> &'static str {
        match self {
            Subject::Him => {
                "the listener himself and his life away from football: his family, home, where he's from, how he came up, who he is"
            }
            Subject::Football => "football: the scheme, his role, his work, the job's football",
            Subject::Money => "money: pay, a contract, NIL, the budget",
            Subject::Future => {
                "his own future: his career and next step, other jobs, the portal, being drafted himself"
            }
            Subject::School => "his classes and grades",
            Subject::Program => "the program or club: its goals, its name, its recruiting, its draft picks and trades",
        }
    }

    /// In his card's words, about him; `club` at an NFL club.
    fn his_words(self, club: bool) -> &'static str {
        match self {
            Subject::Program if club => "the club",
            Subject::Him => "you and your life",
            Subject::Football => "football",
            Subject::Money => "money",
            Subject::Future => "your future",
            Subject::School => "school",
            Subject::Program => "the program",
        }
    }

    /// In "Heard as", from your side; `club` at an NFL club.
    fn heard_words(self, club: bool) -> &'static str {
        match self {
            Subject::Program if club => "the club",
            Subject::Him => "him",
            Subject::Football => "football",
            Subject::Money => "money",
            Subject::Future => "his future",
            Subject::School => "school",
            Subject::Program => "the program",
        }
    }
}

/// A question's topic as a subject; none for a topic that is no part of
/// life on its own (what he wants, a case, the grapevine, an open floor).
pub fn of_topic(t: Topic) -> Option<Subject> {
    Some(match t {
        Topic::Home | Topic::Life | Topic::Mood | Topic::Character => Subject::Him,
        Topic::Football
        | Topic::Scheme
        | Topic::Effort
        | Topic::Opponent
        | Topic::Injury
        | Topic::Recruiting
        | Topic::ScoutFile => Subject::Football,
        Topic::Nil | Topic::Money | Topic::Market => Subject::Money,
        Topic::Jobs | Topic::Job | Topic::Portal | Topic::Pitches => Subject::Future,
        Topic::Grades => Subject::School,
        Topic::Goals | Topic::Club => Subject::Program,
        Topic::Wants
        | Topic::Case
        | Topic::RuleBreak
        | Topic::Rules
        | Topic::Grapevine
        | Topic::HisWord
        | Topic::Nothing => return None,
    })
}

/// What one of his wants is about.
pub fn of_want(k: WantKind) -> Subject {
    match k {
        WantKind::Role
        | WantKind::Development
        | WantKind::Scheme
        | WantKind::Winning
        | WantKind::Players
        | WantKind::Kids => Subject::Football,
        WantKind::Money | WantKind::Security | WantKind::Fee | WantKind::Scholarship => Subject::Money,
        WantKind::Career | WantKind::Draft | WantKind::Loyalty | WantKind::Name => Subject::Future,
        WantKind::Family | WantKind::Friends | WantKind::Place | WantKind::Time => Subject::Him,
        WantKind::Academics => Subject::School,
        WantKind::Goals | WantKind::Club | WantKind::Booster(_) => Subject::Program,
    }
}

/// A one-on-one's subject (`talks::Subject`) as a subject; none for his
/// behavior, which is the matter at hand, never a part of life he steers.
pub fn of_talk(s: TalkSubject) -> Option<Subject> {
    Some(match s {
        TalkSubject::Role | TalkSubject::Usage | TalkSubject::Team => Subject::Football,
        TalkSubject::Money => Subject::Money,
        TalkSubject::Life | TalkSubject::Friend => Subject::Him,
        TalkSubject::Future => Subject::Future,
        TalkSubject::Behavior => return None,
    })
}

/// Where your line takes the talk (item 1), as the ear read it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Steer {
    /// What to talk about now: "tell me about you before the technical
    /// stuff", "alright, let's talk offense", "I'm just catching up".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub now: Option<Subject>,
    /// What waits for later in the talk: "we'll get to money".
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub later: Vec<Subject>,
    /// What not to talk about: "no football today".
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub closed: Vec<Subject>,
}

impl Steer {
    pub fn is_empty(&self) -> bool {
        self.now.is_none() && self.later.is_empty() && self.closed.is_empty()
    }

    /// "Heard as": "your lead: him now, football later"; `club` at an NFL
    /// club, where the program is the club.
    pub fn heard(&self, club: bool) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        let mut parts: Vec<String> = Vec::new();
        if let Some(n) = self.now {
            parts.push(format!("{} now", n.heard_words(club)));
        }
        if !self.later.is_empty() {
            parts.push(format!("{} later", list(self.later.iter().map(|s| s.heard_words(club)))));
        }
        if !self.closed.is_empty() {
            parts.push(format!("no {}", list(self.closed.iter().map(|s| s.heard_words(club)))));
        }
        Some(format!("your lead: {}", parts.join(", ")))
    }
}

/// The direction the talk keeps (item 2): set by your lines, kept until you
/// change it or its moment comes.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Kept {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub now: Option<Subject>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub later: Vec<Subject>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub closed: Vec<Subject>,
}

impl Kept {
    pub fn is_empty(&self) -> bool {
        self.now.is_none() && self.later.is_empty() && self.closed.is_empty()
    }

    /// Whether you put this off or closed it.
    pub fn put_off(&self, s: Subject) -> bool {
        self.later.contains(&s) || self.closed.contains(&s)
    }

    /// Opening a subject takes it off later and closed.
    fn open(&mut self, s: Subject) {
        self.later.retain(|x| *x != s);
        self.closed.retain(|x| *x != s);
    }

    /// The direction on his card, in his own terms (`pronoun::Pro::say`
    /// turns "he" into the coach's own).
    pub fn card(&self, club: bool) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(n) = self.now {
            out.push(format!(
                "He wants to talk about {} now: stay on it, and keep your own business for when he moves on or gives you room",
                n.his_words(club)
            ));
        }
        if !self.later.is_empty() {
            out.push(format!(
                "He put off {} for later in the talk: leave it until he gets there or gives you room",
                list(self.later.iter().map(|s| s.his_words(club)))
            ));
        }
        if !self.closed.is_empty() {
            out.push(format!(
                "He doesn't want to talk about {} today: leave it alone unless it can't wait",
                list(self.closed.iter().map(|s| s.his_words(club)))
            ));
        }
        out
    }
}

fn list<'a>(xs: impl Iterator<Item = &'a str>) -> String {
    let v: Vec<&str> = xs.collect();
    match v.as_slice() {
        [] => String::new(),
        [a] => a.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The direction after your line (item 2): what your line said about where
/// the talk goes, then where your questions took it. A question on a
/// subject other than the one you set moves the talk there (you moved on,
/// so the subject you set is done), and a question on something you put
/// off or closed opens it again: you went there yourself.
pub fn keep(before: &Kept, reading: &Reading) -> Kept {
    let mut k = before.clone();
    let st = &reading.steer;
    for s in &st.later {
        if !k.later.contains(s) {
            k.later.push(*s);
        }
        k.closed.retain(|x| x != s);
        if k.now == Some(*s) {
            k.now = None;
        }
    }
    for s in &st.closed {
        if !k.closed.contains(s) {
            k.closed.push(*s);
        }
        k.later.retain(|x| x != s);
        if k.now == Some(*s) {
            k.now = None;
        }
    }
    if let Some(n) = st.now {
        k.open(n);
        k.now = Some(n);
    }
    // Where your questions went, when your line set no subject itself.
    if st.now.is_none() {
        for a in &reading.acts {
            let Act::Question { topic, .. } = a else { continue };
            let Some(s) = of_topic(*topic) else { continue };
            if k.now.is_some_and(|n| n != s) || k.put_off(s) {
                k.open(s);
                k.now = Some(s);
                break;
            }
        }
    }
    k
}

/// Lines from the end of a talk that are its wrap-up: he may raise what's
/// on his mind. Proposed, not confirmed.
pub const WRAP_LINES: u8 = 2;

/// Days ahead inside which a dated thing can't wait (the spec's size).
pub const CLOCK_DAYS: i32 = 7;

/// His moment (item 6): whether something of his on `on` may come up on
/// this line. `floor`: you gave him the floor. `wrap`: the talk is winding
/// down. `questioned`: your line put a question to him. `urgent`: it
/// presses on him and its clock is short. A subject you closed stays closed
/// unless it can't wait; in his own talk his business is his to raise; in
/// yours he waits for the floor, the wrap-up or the subject you set, and
/// with no subject set he answers what you ask before he raises his own.
#[allow(clippy::too_many_arguments)]
pub fn moment(
    k: &Kept,
    leads: Option<Leads>,
    on: Option<Subject>,
    floor: bool,
    wrap: bool,
    questioned: bool,
    urgent: bool,
) -> bool {
    if urgent {
        return true;
    }
    if on.is_some_and(|s| k.closed.contains(&s)) {
        return false;
    }
    if leads == Some(Leads::Him) || floor || wrap {
        return true;
    }
    match (k.now, on) {
        (Some(n), Some(s)) => n == s,
        (Some(_), None) => false,
        (None, Some(s)) if k.later.contains(&s) => false,
        (None, _) => leads != Some(Leads::You) || !questioned,
    }
}

/// Whether one of his wants can't wait (item 6, the spec's size): it weighs
/// 0.5 or more (`home::PRESSING`) and its clock is inside 7 days. The clocks
/// the world keeps: his job decided in this very talk, and a dated point on
/// a player's fact sheet on the same subject.
pub fn urgent(w: &World, him: super::super::Them, want: &Want, on_the_line: bool) -> bool {
    if want.weight < super::super::home::PRESSING {
        return false;
    }
    if on_the_line && matches!(want.kind, WantKind::Security | WantKind::Career) {
        return true;
    }
    let super::super::Them::Player(id) = him else { return false };
    let Some(i) = crate::world::folk::person(w, id) else { return false };
    let sheet = crate::world::folk::claims::player(w, i);
    let on = of_want(want.kind);
    sheet.known().any(|p| {
        of_talk(crate::world::folk::talk_points::subject_of(p.kind)) == Some(on)
            && p.due.or(p.day).is_some_and(|d| (0..=CLOCK_DAYS).contains(&w.today.days_to(d)))
    })
}

/// Whether a point he came in with can't wait to be said (item 6): an open
/// case every time, and trouble or his life when it presses on him.
pub fn point_urgent(p: &crate::world::folk::claims::Point) -> bool {
    p.kind == crate::world::folk::claims::Kind::Arrest
        || (p.mind >= super::super::home::PRESSING && (p.kind.is_life() || p.kind.is_trouble()))
}
