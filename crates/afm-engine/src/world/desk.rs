//! Your desk (section 10, topics 1, 3, 5 and 8; the final build's inbox
//! 10a-10i and "my players"): the mail you keep for 30 days, what you read,
//! saved and answered, your notes on anything with the page each was
//! written on, your "my players" list with the first look your staff took,
//! and searches you saved as watches.
//!
//! The screens write it; nothing in the world reads it. An answer you pick
//! acts through the world's own fields (a player's mood and trust), and the
//! game crate says in words what it did.

use crate::calendar::{Date, Moment};
use crate::world::folk::Team;

/// Whose desk it is (sanity check Y1): the job its new mail belongs to. A
/// job change files the mail under the job it was open for
/// (`seat::job_changed`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DeskOf {
    /// A file from before the job hook: set on load.
    #[default]
    Unknown,
    /// Out of work: what comes now is your own (the job search).
    Nobody,
    Job(Team),
}

impl DeskOf {
    pub fn of(team: Option<Team>) -> DeskOf {
        team.map_or(DeskOf::Nobody, DeskOf::Job)
    }
}

/// The letterhead a mail is printed on (10a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Head {
    /// Your university's athletic department (or a high school district).
    School,
    /// A conference or state association office.
    Conference,
    /// The NCAA or the NFL's league office.
    League,
    /// Your NFL club.
    Club,
    /// A player agency.
    Agency,
    /// A newspaper's masthead: the morning clips.
    Paper,
    /// A person's own plain email.
    Email,
    /// An internal staff memo.
    Memo,
}

/// One mail. Text fields carry the link markup the screens draw
/// (`[[p:12|Name]]` and the like, see the game crate's `lane_core::links`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Mail {
    /// Stable id: the same mail is never filed twice.
    pub id: u64,
    pub date: Date,
    /// Minutes after midnight it arrived.
    pub minute: u16,
    pub head: Head,
    /// The letterhead's organisation and its second line (an address, a
    /// department, a section).
    pub org: String,
    pub org_line: String,
    /// Sender's name and role, and who it is to.
    pub from: String,
    pub role: String,
    pub to: String,
    pub subject: String,
    pub body: Vec<String>,
    /// A table in the letter: column names, then rows.
    #[serde(default)]
    pub table: Vec<Vec<String>>,
    #[serde(default)]
    pub attach: Vec<String>,
    pub sign: String,
    /// The keywords (10e) as bits, see the game crate's `KEYWORDS`.
    pub keys: u16,
    /// The page the mail is about (opened beside it): kind and id.
    #[serde(default)]
    pub about: Option<(u8, u32)>,
    /// Picked answers (10i): two or three, with what each does.
    #[serde(default)]
    pub answers: Vec<Answer>,
    #[serde(default)]
    pub answered: Option<u8>,
    #[serde(default)]
    pub answer_by: Option<Date>,
    pub read: bool,
    pub saved: bool,
    /// How loud the moment behind it was (0 small to 3 huge).
    pub loud: u8,
    /// The players it names (an answer may act on all of them).
    #[serde(default)]
    pub ids: Vec<u32>,
    /// The team whose colours print the letterhead (the game crate's code).
    #[serde(default)]
    pub org_team: Option<u32>,
    /// Why it happened, as your staff sees it (update 3, H6): the two or
    /// three biggest reasons, linked text.
    #[serde(default)]
    pub why: Vec<String>,
    /// How many entries a compound message holds (the list shows it as a
    /// badge when it is more than one): the day's 212 portal entrants, of
    /// which the table names the few that matter.
    #[serde(default)]
    pub count: u32,
    /// The analyst's weekly leads (live talks lane 4): 0 for any other mail,
    /// 1 when the writer's part is wanted (the game's own table stands until
    /// you open it with a key), 2 once it is written.
    #[serde(default)]
    pub leads: u8,
    /// What happens if you don't answer by `answer_by`, in words (the
    /// open-decisions list, `world::decisions`). Empty: the list says it
    /// in general words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub if_not: String,
    /// The job it was filed under once you left it (sanity check Y1): read,
    /// its answers gone, kept under that team's name until it clears. None
    /// for the desk you have now.
    #[serde(default)]
    pub job: Option<Team>,
}

/// The answers that only file the reply or add names to your list: a mail
/// whose answers are all of these never waits on you (`decisions`). The
/// game crate's `mail::act` numbers every other act after these.
pub mod act {
    /// Files the reply; nothing in the world changes.
    pub const ACK: u8 = 0;
    /// Every player the mail names goes on "my players".
    pub const LIST_ALL: u8 = 3;
    /// The player (target) goes on "my players".
    pub const LIST_ONE: u8 = 4;
    /// The first `target` players the mail names go on "my players".
    pub const LIST_FIRST: u8 = 9;

    /// You do your head coach's wish for your side's plan his way (target:
    /// the part of the plan, `game::week::Part`; `side_plan`).
    pub const HIS_WAY: u8 = 15;
    /// You make your case against it (target: the same).
    pub const MAKE_CASE: u8 = 16;
    /// You keep your own against his no (target: the same).
    pub const KEEP_MINE: u8 = 17;

    /// Whether an answer only files the reply or adds names to a list.
    pub fn files_only(act: u8) -> bool {
        matches!(act, ACK | LIST_ALL | LIST_ONE | LIST_FIRST)
    }
}

/// Whether a letter's stamp has come on the clock (the six-part day: mail
/// arrives at its stamp, written on your local clock).
pub fn arrived(w: &super::World, m: &Mail) -> bool {
    w.has_come(w.seat_zone().to_eastern(crate::calendar::Moment { date: m.date, minute: m.minute }))
}

/// One picked answer: its words, what it will do, and the act behind it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Answer {
    pub label: String,
    /// What it does, in words, shown before you pick and kept after.
    pub does: String,
    /// The act (see the game crate's `mail::Act`) and its target id.
    pub act: u8,
    pub target: u32,
}

/// A note you wrote about anything but a single player (players' notes stay
/// on `seat::Career::notes`): a coach, a team, a game, a mail, or nothing.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DeskNote {
    pub date: Date,
    pub text: String,
    /// The page it was written on ("Inbox · Spring practice plan").
    pub page: String,
    /// What it is about: kind (see the game crate) and id, with its name.
    pub about: Option<(u8, u32)>,
    pub about_name: String,
}

/// A player on your "my players" list (scouting topic 18), with what your
/// staff and the public thought of him the day he went on it.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Listed {
    pub id: u32,
    pub since: Date,
    /// Your staff's read of him then (low, high), 0 when not seen.
    pub read: (u8, u8),
    /// His public stars then.
    pub stars: u8,
    /// How he got on it: 0 you added him, 1 a watch found him, 2 an answer.
    pub how: u8,
}

/// A saved search that watches for new players (screens topic 3).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Watch {
    pub name: String,
    /// The search as the screens wrote it (JSON).
    pub query: String,
    pub since: Date,
    /// Players already matched and told.
    pub seen: Vec<u32>,
    /// The players its last mail named, until you open the search (a
    /// saved search of the find pages, update 2 lane 7).
    #[serde(default)]
    pub fresh: Vec<u32>,
}

/// Contacts you made from the inbox (congratulations, calls), for the
/// people who keep track of ties: who, what and when.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Contact {
    /// 0 a player (id), 1 a coach (index).
    pub kind: u8,
    pub id: u32,
    pub date: Date,
    pub what: String,
}

/// A reveal waiting to be shown (screens topic 9). The first nine fields
/// are the original pop-up; the rest dress the big-moment show (the hat
/// table, the quiet reveals, the facts under the name) and are empty in a
/// save from before it.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Reveal {
    pub date: Date,
    /// commit, signing, miss, hire, fired, title, record, hall, first.
    pub kind: String,
    pub kicker: String,
    pub number: String,
    pub name: String,
    pub sub: String,
    pub verdict: String,
    /// The page it opens: kind and id.
    pub about: Option<(u8, u32)>,
    pub colors: [String; 2],
    /// The short token in the verdict box ("QB1", "1st", "18 yrs"); empty
    /// for none. Always words or a rank, never a potential number.
    #[serde(default)]
    pub token: String,
    /// A quiet reveal (a miss, a firing): dark room, no rays.
    #[serde(default)]
    pub quiet: bool,
    /// The small facts under the verdict: label, then the value in bold.
    #[serde(default)]
    pub facts: Vec<(String, String)>,
    /// Cards under the verdict: a heading and its lines (a why, a quote
    /// with its speaker as the heading).
    #[serde(default)]
    pub cards: Vec<(String, Vec<String>)>,
    /// The hat table: a recruit's finalists (name and colours); `chosen`
    /// is the cap he picks up. Empty: no ceremony.
    #[serde(default)]
    pub hats: Vec<(String, [String; 2])>,
    #[serde(default)]
    pub chosen: usize,
    /// The room the ceremony is held in (his high school's gym).
    #[serde(default)]
    pub room: String,
    /// A record's old and new marks: label, value text, share of the new.
    #[serde(default)]
    pub bars: Vec<(String, String, f32)>,
    /// A career laid out in steps: age or year, then what happened.
    #[serde(default)]
    pub steps: Vec<(String, String)>,
    /// The other page it can open, with the label on its button.
    #[serde(default)]
    pub also: Option<(String, u8, u32)>,
    /// A pill beside the verdict: its words and your staff's reason (a
    /// recruit who commits to you and can't sign as things stand,
    /// hands-on lane J17).
    #[serde(default)]
    pub flag: Option<(String, String)>,
    /// When it happened, Eastern (sanity check T4): its letter's stamp, its
    /// line's moment or the minute the job ended. None when only its day is
    /// known (a record, a first start), and in a save from before.
    #[serde(default)]
    pub at: Option<Moment>,
    /// The key of the news that told it (`world::yours`), when that news
    /// stops the clock: the moment brings you back, so it plays instead of
    /// going into the recap (`Desk::stand`).
    #[serde(default)]
    pub news: String,
}

/// What happened while you were away (sanity check T4): the big moments of
/// a stretch the clock ran past the stop Continue would have made, from
/// the stop you left to the one you came back to. They come together as
/// one grouped recap, not one full-screen moment each.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Recap {
    /// The stop you left and the stop you came back to (Eastern).
    pub from: Moment,
    pub to: Moment,
    /// In the order they were made.
    pub reveals: Vec<Reveal>,
    /// Handed to the screens once; it stays for Your career's Big moments
    /// until the next one.
    pub seen: bool,
    /// What else the stretch holds that is no full-screen moment (sanity
    /// check T3): other teams' and levels' big days, what your staff did
    /// with what you left, what lapsed.
    #[serde(default)]
    pub also: Vec<Also>,
    /// The news for you told in the stretch (`world::yours`): your games
    /// and record, who was hurt, left and joined, your job and your staff.
    #[serde(default)]
    pub news: Vec<super::yours::News>,
}

/// One line of a recap that has no moment to play: its group, its day and
/// its words (with the names the screens link).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Also {
    /// `elsewhere` (a huge day that is not yours), `staff` (what the man
    /// who took it did) or `lapsed` (what ended while you were away).
    pub kind: String,
    pub at: Moment,
    pub text: String,
    /// The names in `text` the screens link.
    #[serde(default)]
    pub refs: Vec<crate::calendar::Ref>,
    pub program: Option<usize>,
    pub nfl_team: Option<usize>,
    /// The second line: what he did, or what it cost.
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Desk {
    /// Kept mail, oldest first.
    pub mails: Vec<Mail>,
    /// Mail you deleted: its id and date, forgotten once it would have cleared.
    pub gone: Vec<(u64, Date)>,
    /// The day the inbox was last filed through.
    pub through: Option<Date>,
    pub notes: Vec<DeskNote>,
    pub listed: Vec<Listed>,
    /// Players the list adds by itself that you took off it.
    pub unlisted: Vec<u32>,
    pub watches: Vec<Watch>,
    pub contacts: Vec<Contact>,
    /// Reveals still to show.
    pub reveals: Vec<Reveal>,
    /// Reveals already made (ids), so none is shown twice.
    pub revealed: Vec<u64>,
    /// The reveals already shown, newest last (capped), so one can be
    /// played again from the page that holds it.
    #[serde(default)]
    pub shown: Vec<Reveal>,
    /// The seat the "You're hired" reveal last played for (a team code),
    /// so a new job gets its own.
    #[serde(default)]
    pub hired_for: Option<u32>,
    /// Players whose first NFL start the desk already told (a player you
    /// wrote a note on at 14 to 16).
    #[serde(default)]
    pub first_told: Vec<u32>,
    /// Your former players whose landing a "Portal landings" message
    /// told, and the day it was filed, so none is told twice.
    #[serde(default)]
    pub landed: Vec<(u32, Date)>,
    /// Whose desk it is now: a job change files the old job's mail
    /// (sanity check Y1).
    #[serde(default)]
    pub of: DeskOf,
    /// The day it became so: a job's mail is the mail from that day on
    /// (what came while you were out of work stays yours).
    #[serde(default)]
    pub of_since: Option<Date>,
    /// The stop you last stood on and the stop Continue would have made
    /// after it, Eastern (sanity check T4): a clock that ran past that next
    /// stop played the time between without you (`stand`).
    #[serde(default)]
    pub stood: Option<(Moment, Moment)>,
    /// The last recap of what happened while you were away (T4).
    #[serde(default)]
    pub recap: Option<Recap>,
    /// Your players already told as ruled out for something other than an
    /// injury (grades, a suspension, a transfer year, a team rule), so the
    /// letter on the day he is ruled out comes once (screen gaps 12-22,
    /// gap 7). A man who can play again leaves it.
    #[serde(default)]
    pub ruled_out: Vec<u32>,
    /// The letters that asked nothing of you in your calm first month, each
    /// behind the day's one staff note: (the letter, the note).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tucked: Vec<(u64, u64)>,
}

/// Days mail is kept (10d): it clears the morning it turns 31 days old.
pub const KEEP_DAYS: i32 = 30;

/// The day a routine report of `d` reaches you in its desk's weekly digest
/// (sanity check T6): the Monday after, as the recruiting desk's digest.
pub fn digest_day(d: Date) -> Date {
    d.add(1).on_or_after(crate::calendar::Weekday::Mon)
}

/// When a weekly digest is stamped: 8 AM on its Monday.
pub const DIGEST_MINUTE: u16 = 8 * 60;

impl Desk {
    /// The staff note a letter is behind (the calm first month).
    pub fn behind(&self, mail: u64) -> Option<u64> {
        self.tucked.iter().find(|t| t.0 == mail).map(|t| t.1)
    }

    /// Clears mail older than 30 days (saved mail stays) and forgets old
    /// deletions.
    pub fn clear_old(&mut self, today: Date) {
        self.mails.retain(|m| m.saved || m.date.days_to(today) <= KEEP_DAYS);
        self.gone.retain(|g| g.1.days_to(today) <= KEEP_DAYS + 1);
        // A letter is behind its note while both are here.
        if !self.tucked.is_empty() {
            let here: std::collections::BTreeSet<u64> = self.mails.iter().map(|m| m.id).collect();
            self.tucked.retain(|t| here.contains(&t.0) && here.contains(&t.1));
        }
        if self.revealed.len() > 400 {
            let cut = self.revealed.len() - 400;
            self.revealed.drain(..cut);
        }
        if self.landed.len() > 600 {
            let cut = self.landed.len() - 600;
            self.landed.drain(..cut);
        }
        if self.contacts.len() > 2000 {
            let cut = self.contacts.len() - 2000;
            self.contacts.drain(..cut);
        }
    }

    /// The job you left takes its mail with it (sanity check Y1): every mail
    /// of the desk you had (`days` says which: from the day it was yours)
    /// is filed under its team, read, an unanswered one without its answers
    /// (you can't act at a job you left; an answered one keeps what you
    /// picked), and it clears on its own day.
    pub fn file_under(&mut self, team: Team, days: impl Fn(Date) -> bool) {
        for m in self.mails.iter_mut().filter(|m| m.job.is_none() && days(m.date)) {
            m.job = Some(team);
            m.read = true;
            if m.answered.is_none() {
                m.answers.clear();
                m.answer_by = None;
            }
        }
    }

    /// You stand at a stop (sanity check T4). `now` is the stop, `next` the
    /// stop Continue would make after it and `section` the first minute of
    /// the section this stop closes, all Eastern. When the clock came here
    /// no further than the stop Continue would have made from the last one
    /// (one section, or your game from kickoff to the final whistle), you
    /// were there: every big moment made since plays full-screen. When it
    /// ran past it (a holiday, Finish the day, a jump, a run through
    /// sections), only the moments that happened in this stop's own section
    /// still play; the rest go into one recap, and one whose hour isn't
    /// known goes there too. A recap not yet handed to the screens takes
    /// the next stretch's as well.
    ///
    /// `news` is the news for you (`world::yours`): what was told in the
    /// stretch the clock ran past goes into the recap with it. News that
    /// stopped the clock and has a moment of its own (a firing) is why you
    /// are here, not something you missed: its moment plays, and the recap
    /// leaves both out.
    pub fn stand(&mut self, now: Moment, next: Moment, section: Moment, news: &[super::yours::News]) {
        if let Some((left, then)) = self.stood
            && now > then
        {
            let mut told: Vec<super::yours::News> =
                news.iter().filter(|n| n.at > left && n.at <= now).cloned().collect();
            let stopped = |r: &Reveal| told.iter().any(|n| n.key == r.news && n.weight == super::yours::Weight::Stop);
            let (away, here): (Vec<Reveal>, Vec<Reveal>) = std::mem::take(&mut self.reveals)
                .into_iter()
                .partition(|r| r.at.is_none_or(|a| a < section) && !stopped(r));
            told.retain(|n| !here.iter().any(|r| r.news == n.key));
            self.reveals = here;
            if !away.is_empty() || !told.is_empty() {
                match self.recap.as_mut().filter(|r| !r.seen) {
                    Some(r) => {
                        r.reveals.extend(away);
                        for n in told {
                            match r.news.iter_mut().find(|x| x.key == n.key) {
                                Some(x) => *x = n,
                                None => r.news.push(n),
                            }
                        }
                        r.to = now;
                    }
                    None => {
                        self.recap = Some(Recap {
                            from: left,
                            to: now,
                            reveals: away,
                            seen: false,
                            also: Vec::new(),
                            news: told,
                        })
                    }
                }
            }
        }
        self.stood = Some((now, next));
    }

    /// Adds lines to the recap of the stretch from `from` to `to` (sanity
    /// check T3): the one waiting to be shown takes them, else they open
    /// one. Nothing to add leaves the recap as it was.
    pub fn add_also(&mut self, from: Moment, to: Moment, rows: Vec<Also>) {
        if rows.is_empty() {
            return;
        }
        match self.recap.as_mut().filter(|r| !r.seen) {
            Some(r) => {
                r.also.extend(rows);
                r.to = to;
            }
            None => {
                self.recap = Some(Recap { from, to, reveals: Vec::new(), seen: false, also: rows, news: Vec::new() })
            }
        }
    }

    /// The recap waiting to be handed to the screens, if any.
    pub fn fresh_recap(&self) -> Option<&Recap> {
        self.recap.as_ref().filter(|r| !r.seen)
    }

    /// Whether a mail id is filed or was deleted.
    pub fn has(&self, id: u64) -> bool {
        self.mails.iter().any(|m| m.id == id) || self.gone.iter().any(|g| g.0 == id)
    }

    pub fn unread(&self) -> usize {
        self.mails.iter().filter(|m| !m.read).count()
    }

    /// Files a routine report as one entry of its desk's weekly digest
    /// (sanity check T6): reports that don't need you come as one mail a
    /// desk and week, on the Monday after at 8 AM, as the recruiting desk's
    /// digest does. `blank` is the digest as it opens (its id names the
    /// desk and the week, see `digest_day`; its body the opening line);
    /// `lines` and `ids` are this report's, and `subject` words the digest
    /// by how many reports it holds. A digest you deleted takes no more.
    pub fn fold(&mut self, blank: Mail, lines: Vec<String>, ids: &[u32], subject: impl Fn(u32) -> String) {
        if self.gone.iter().any(|g| g.0 == blank.id) {
            return;
        }
        let id = blank.id;
        if !self.mails.iter().any(|m| m.id == id) {
            self.mails.push(blank);
            self.mails.sort_by_key(|m| (m.date, m.minute));
        }
        let Some(m) = self.mails.iter_mut().find(|m| m.id == id) else { return };
        m.body.extend(lines);
        for &i in ids {
            if !m.ids.contains(&i) {
                m.ids.push(i);
            }
        }
        if m.about.is_none() {
            m.about = ids.first().map(|&i| (0, i));
        }
        m.count += 1;
        m.subject = subject(m.count);
        m.read = false;
    }

    pub fn is_listed(&self, id: u32) -> bool {
        self.listed.iter().any(|l| l.id == id)
    }
}
