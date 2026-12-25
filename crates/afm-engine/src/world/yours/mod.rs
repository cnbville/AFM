//! Big for you (screen gaps of 2026-12-22, the shared piece): the one place
//! that decides "this is big for you" and then does what that takes. Before
//! it, each part of the game sent its own letter, stopped the clock its own
//! way and put its own moments in the holiday recap, and many forgot: a
//! month on holiday came back with no game results, no record, no word of
//! the starting quarterback's injury or of ten players leaving.
//!
//! A part of the game that has news for you calls `tell` with one `News`.
//! Its `weight` says what follows:
//! - `Recap`: it goes in the recap of what happened while you were away,
//!   and nowhere else (you were there to see it otherwise: the game page,
//!   the roster, the letters that already exist);
//! - `Letter`: also a letter on your desk, from the sender it names;
//! - `Stop`: also stops Continue, Next for you and a holiday at the stop
//!   after it is told, with its words as the reason.
//!
//! News can also stop Next for you alone (`News::gear`): big enough that you
//! would want the day to pause, not to bring you back from a holiday. A
//! target of your own who picks another school is the first (his memo
//! already comes from your personnel staff, so it has no letter here).
//!
//! Each piece of news has a `key`: telling the same key again replaces the
//! words and the moment and keeps the heavier weight, so a later part (an
//! interim decision meeting, a ruling) can make a line the watcher wrote
//! into a letter or a stop without a second line.
//!
//! The watcher (`watch`) is the first teller: at every stop it compares
//! your team with what it saw last and tells your games with your record,
//! long injuries, the players who entered the portal, left or joined, your
//! staff's changes and your job's (your deal, the interim tag, your
//! athletic director) and your own targets who chose another school. At
//! college it also tells the day your postseason is picked (`selection`). It only reads the world and writes this store, so
//! the world plays the same with or without it.
//!
//! Proposed, not confirmed: the weights, the groups' order and what the
//! watcher counts as news.

mod selection;
mod watch;

pub use selection::{late as selection_late, news as selection_news};
pub use watch::watch;

use super::World;
use crate::calendar::Moment;

/// The recap's groups for news, in the order the recap shows them: what
/// happened on the field first, then who you lost and gained, your job,
/// and your staff.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Group {
    /// Your games and your record after each.
    Results,
    /// Your players out for weeks.
    Hurt,
    /// Players who entered the portal or left your team.
    Lost,
    /// Players who joined your team.
    Gained,
    /// Your own job: your deal, the interim tag, your boss, a ruling on
    /// your program.
    Job,
    /// The men on your staff who came and went.
    Staff,
    /// Your own recruiting targets who chose another school.
    Missed,
}

impl Group {
    pub const ALL: [Group; 7] =
        [Group::Results, Group::Hurt, Group::Lost, Group::Gained, Group::Job, Group::Staff, Group::Missed];

    /// The key the screens group by.
    pub fn key(self) -> &'static str {
        match self {
            Group::Results => "games",
            Group::Hurt => "hurt",
            Group::Lost => "left",
            Group::Gained => "joined",
            Group::Job => "job",
            Group::Staff => "coaches",
            Group::Missed => "missed",
        }
    }

    /// The group's heading in the recap.
    pub fn title(self) -> &'static str {
        match self {
            Group::Results => "Your games",
            Group::Hurt => "Hurt",
            Group::Lost => "Left your team",
            Group::Gained => "Joined your team",
            Group::Job => "Your job",
            Group::Staff => "Your staff changed",
            Group::Missed => "Your targets who chose another school",
        }
    }

    /// The token on each of its rows.
    pub fn token(self) -> &'static str {
        match self {
            Group::Results => "Game",
            Group::Hurt => "Hurt",
            Group::Lost => "Out",
            Group::Gained => "In",
            Group::Job => "Job",
            Group::Staff => "Staff",
            Group::Missed => "Missed",
        }
    }
}

/// What a piece of news does past the recap. Each weight does what the
/// lighter ones do too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Weight {
    /// In the recap when you were away.
    #[default]
    Recap,
    /// And a letter on your desk.
    Letter,
    /// And it stops the clock at the stop after it.
    Stop,
}

/// Who a letter is from. The game writes it on that sender's letterhead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum From {
    /// Your boss: the athletic director, the owner or GM, the principal.
    Boss,
    /// The head coach of the team on the letterhead, about his own staff.
    Head,
    /// A man on your own staff, by his desk.
    Office(Desk),
    /// The league office (the NCAA through your compliance office, the
    /// NFL's, a state association).
    League,
    /// Your chief of staff: anything that has no one else to write it.
    #[default]
    Staff,
}

/// The desks a staff memo comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Desk {
    Trainer,
    Compliance,
    Personnel,
    Academics,
    Communications,
}

/// The letter a piece of news brings at `Weight::Letter` and up. With no
/// subject the news' own words are the subject; with no body its note is.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Letter {
    pub from: From,
    pub subject: String,
    pub body: Vec<String>,
}

/// One piece of news for you.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct News {
    /// Names it: the same key told again is the same news.
    pub key: String,
    /// When it happened (Eastern): the recap of a stretch takes the news
    /// told inside it.
    pub at: Moment,
    pub group: Group,
    pub weight: Weight,
    /// The line, with the link markup the screens draw (`[[p:12|Name]]`).
    pub text: String,
    /// The second line: why, or what it means for you.
    #[serde(default)]
    pub note: String,
    /// The news in a few words, for a folded row ("[[p:12|Name]] (WR)").
    /// Empty: the line itself.
    #[serde(default)]
    pub short: String,
    /// 0: named on its own row. 1: a row the recap may fold into "and 6
    /// more" when its group runs long (a backup who left, a freshman who
    /// joined).
    #[serde(default)]
    pub rank: u8,
    /// The page it opens: kind (0 player, 1 coach, 2 team, 3 game, 4 the deal
    /// on your table, `ABOUT_DEAL`) and id.
    #[serde(default)]
    pub about: Option<(u8, u32)>,
    /// The letter, for `Weight::Letter` and up (None: a staff memo in the
    /// news' own words).
    #[serde(default)]
    pub letter: Option<Letter>,
    /// The team its letter comes from, when it isn't the one you have now:
    /// the school or club that let you go.
    #[serde(default)]
    pub team: Option<super::folk::Team>,
    /// Next for you stands for it, whatever its weight; a holiday plays on.
    #[serde(default)]
    pub gear: bool,
}

impl News {
    /// A recap line told now, rank 0, no page.
    pub fn new(w: &World, key: impl Into<String>, group: Group, text: impl Into<String>) -> News {
        News {
            key: key.into(),
            at: w.now(),
            group,
            weight: Weight::Recap,
            text: text.into(),
            note: String::new(),
            short: String::new(),
            rank: 0,
            about: None,
            letter: None,
            team: None,
            gear: false,
        }
    }

    pub fn note(mut self, note: impl Into<String>) -> News {
        self.note = note.into();
        self
    }

    pub fn weight(mut self, weight: Weight) -> News {
        self.weight = weight;
        self
    }

    pub fn short(mut self, short: impl Into<String>) -> News {
        self.short = short.into();
        self
    }

    pub fn rank(mut self, rank: u8) -> News {
        self.rank = rank;
        self
    }

    pub fn about(mut self, kind: u8, id: u32) -> News {
        self.about = Some((kind, id));
        self
    }

    pub fn letter(mut self, letter: Letter) -> News {
        self.letter = Some(letter);
        self
    }

    /// Next for you stands for it; a holiday plays on.
    pub fn gear(mut self) -> News {
        self.gear = true;
        self
    }

    /// The words that stop the clock for it: its line without the link
    /// markup.
    pub fn plain(&self) -> String {
        super::folk::plain(&self.text)
    }
}

/// News about the deal on your table (`front_office::your_deal`): its page.
pub const ABOUT_DEAL: u8 = 4;

/// Days news is kept: past a month's holiday and its recap.
pub const KEEP_DAYS: i32 = 60;

/// The store on your career: the news, and what the watcher saw last.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Yours {
    /// Oldest first.
    pub news: Vec<News>,
    /// Your team as the watcher last saw it (None before its first look).
    #[serde(default)]
    pub seen: Option<watch::Seen>,
}

impl Yours {
    /// The news told inside the stretch after `from` up to `to`.
    pub fn between(&self, from: Moment, to: Moment) -> impl Iterator<Item = &News> {
        self.news.iter().filter(move |n| n.at > from && n.at <= to)
    }
}

/// Tells you a piece of news: the one door every part of the game uses.
/// The same key replaces the words and the moment, and keeps the heavier
/// weight. Out of a career it does nothing.
pub fn tell(w: &mut World, n: News) {
    let today = w.today;
    let Some(c) = w.career.as_mut() else { return };
    put(&mut c.yours, n);
    c.yours.news.retain(|x| x.at.date.days_to(today) <= KEEP_DAYS);
}

fn put(y: &mut Yours, n: News) {
    match y.news.iter_mut().find(|x| x.key == n.key) {
        Some(old) => {
            let weight = old.weight.max(n.weight);
            let letter = n.letter.clone().or(old.letter.take());
            *old = News { weight, letter, ..n };
        }
        None => y.news.push(n),
    }
    y.news.sort_by_key(|x| x.at);
}

/// The news that stops the clock, told after `from` up to `to`, in words:
/// a holiday's return reads it (Next for you: `gear_stops`).
pub fn stops(w: &World, from: Moment, to: Moment) -> Vec<String> {
    w.career
        .as_ref()
        .map(|c| c.yours.between(from, to).filter(|n| n.weight == Weight::Stop).map(News::plain).collect())
        .unwrap_or_default()
}

/// The news Next for you stands for, told after `from` up to `to`, in words:
/// what stops the clock for everyone, and what stops only it (`News::gear`).
pub fn gear_stops(w: &World, from: Moment, to: Moment) -> Vec<String> {
    w.career
        .as_ref()
        .map(|c| c.yours.between(from, to).filter(|n| n.weight == Weight::Stop || n.gear).map(News::plain).collect())
        .unwrap_or_default()
}

/// Whether news whose key starts with `prefix` stopped the clock after
/// `from` up to `to`.
pub fn stopped_for(w: &World, prefix: &str, from: Moment, to: Moment) -> bool {
    w.career
        .as_ref()
        .is_some_and(|c| c.yours.between(from, to).any(|n| n.weight == Weight::Stop && n.key.starts_with(prefix)))
}

/// The news that brings a letter, told by now: the game writes each once
/// (its id comes from the key).
pub fn letters(w: &World) -> Vec<&News> {
    let now = w.now();
    w.career
        .as_ref()
        .map(|c| c.yours.news.iter().filter(|n| n.weight >= Weight::Letter && n.at <= now).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::Date;

    fn at(d: i32) -> Moment {
        Moment::at(Date(d), 12, 0)
    }

    fn news(key: &str, d: i32, weight: Weight, text: &str) -> News {
        News {
            key: key.into(),
            at: at(d),
            group: Group::Job,
            weight,
            text: text.into(),
            note: String::new(),
            short: String::new(),
            rank: 0,
            about: None,
            letter: None,
            team: None,
            gear: false,
        }
    }

    /// The same key told again is one piece of news: the new words and
    /// moment, the heavier weight.
    #[test]
    fn a_key_told_again_replaces_and_keeps_the_heavier_weight() {
        let mut y = Yours::default();
        put(&mut y, news("job:deal", 10, Weight::Letter, "Your deal runs through 2030."));
        put(&mut y, news("job:deal", 12, Weight::Recap, "Your deal runs through 2031."));
        assert_eq!(y.news.len(), 1);
        assert_eq!(y.news[0].weight, Weight::Letter);
        assert_eq!(y.news[0].text, "Your deal runs through 2031.");
        assert_eq!(y.news[0].at, at(12));
        put(&mut y, news("other", 11, Weight::Recap, "x"));
        assert_eq!(y.news.iter().map(|n| n.key.as_str()).collect::<Vec<_>>(), ["other", "job:deal"]);
    }

    /// A stretch takes what was told after its start, up to its end.
    #[test]
    fn a_stretch_takes_what_was_told_inside_it() {
        let mut y = Yours::default();
        for d in [9, 10, 11, 12] {
            put(&mut y, news(&format!("n{d}"), d, Weight::Recap, "x"));
        }
        let keys: Vec<&str> = y.between(at(10), at(12)).map(|n| n.key.as_str()).collect();
        assert_eq!(keys, ["n11", "n12"]);
    }

    #[test]
    fn groups_come_in_the_recap_order() {
        let mut g = Group::ALL.to_vec();
        g.sort();
        assert_eq!(g, Group::ALL.to_vec());
        assert_eq!(Group::ALL[0], Group::Results);
    }
}
