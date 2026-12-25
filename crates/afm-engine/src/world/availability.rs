//! Can he play his team's next game, and if not, why (screen gaps 12-22,
//! gap 7). One answer the game day and every screen read: a college game
//! strips the season's list of men who sit (grades, a transfer year, the
//! portal, an opt-out, a cut), the men hurt and the men sitting by a ruling
//! or a team's rule (`college_game_bar`), and `out` says the same
//! in words for the depth chart, Squad, Home, the help and the inbox. A
//! high school reads `hs_year::can_play`'s bars, an NFL club its actives'.
//!
//! Before this the screens read only injuries, so the staff's chart made
//! an academically ineligible man the starter while the game sat him.

use super::{Stage, World, college::CollegeSeason, folk, under_limit};
use crate::calendar::{Date, date_text};
use crate::player::PlayingTime;

/// What keeps a man out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    /// Hurt, in a game or practice, or on the non-football list.
    Hurt,
    /// Academically ineligible, or held by a grades rule.
    Grades,
    /// Suspended or dismissed (his school, his league or the law).
    Suspended,
    /// Sitting out a transfer year.
    Transfer,
    /// In the transfer portal.
    Portal,
    /// Opted out of the rest of the season.
    OptedOut,
    /// Cut from the team.
    Cut,
    /// Sitting by your own team rule or a rest you gave.
    TeamRule,
}

impl Bar {
    /// The tag on a screen.
    pub fn label(self) -> &'static str {
        match self {
            Bar::Hurt => "Hurt",
            Bar::Grades => "Ineligible",
            Bar::Suspended => "Suspended",
            Bar::Transfer => "Transfer sit",
            Bar::Portal => "In the portal",
            Bar::OptedOut => "Opted out",
            Bar::Cut => "Cut",
            Bar::TeamRule => "Team rule",
        }
    }
}

/// Why he can't play: the bar and its words ("academically ineligible
/// this season").
#[derive(Clone, Debug, PartialEq)]
pub struct Out {
    pub bar: Bar,
    pub why: String,
}

impl Out {
    fn new(bar: Bar, why: impl Into<String>) -> Self {
        Out { bar, why: why.into() }
    }
}

/// The college game's own bars on day `d`: the season's list of men who sit
/// (`CollegeSeason::out`), the men hurt and the men sitting by a team's
/// rule. Every college game day and your game team read it, so the chart
/// and the game agree.
pub(crate) fn college_game_bar(w: &World, cs: &CollegeSeason, id: u32, d: Date) -> bool {
    cs.out.contains_key(&id) || w.training.hurt_out(id, d) || folk::rules::sitting(w, id, d)
}

fn season_word(why: &str) -> Bar {
    match why {
        "academically ineligible" => Bar::Grades,
        "sitting out a transfer year" => Bar::Transfer,
        "entered the transfer portal" => Bar::Portal,
        "cut from the team" => Bar::Cut,
        under_limit::OUT => Bar::Hurt,
        _ => Bar::OptedOut,
    }
}

/// Why `i` can't play his team's next game today, or None when he can.
/// Hurt comes first, then his level's own bars, then a team's rule.
pub fn out(w: &World, i: usize) -> Option<Out> {
    let p = w.people.get(i)?;
    let (id, d) = (p.player.id, w.today);
    if let Some(h) = w.training.hurt_on(id, d).filter(|h| h.from <= d) {
        let what = h.kind.map_or(h.how.clone(), |k| crate::text::lower(k.name()));
        return Some(Out::new(Bar::Hurt, format!("{what}, back about {}", date_text(h.until))));
    }
    if let Some((until, kind)) = w.training.other_hurt(id, d) {
        let what = kind.map_or("hurt".to_string(), |k| crate::text::lower(k.name()));
        return Some(Out::new(Bar::Hurt, format!("{what}, back about {}", date_text(until))));
    }
    match p.stage {
        Stage::College => {
            // The season's list once it is drawn, else his own flags (the
            // offseason: the same flags the list is drawn from).
            let listed = w.college.as_ref().filter(|c| c.started).and_then(|c| c.out.get(&id).copied());
            let flagged = if p.cal.sitting_transfer {
                Some("sitting out a transfer year")
            } else if p.cal.academic_sit {
                Some("academically ineligible")
            } else if p.cut_here().is_some() {
                Some("cut from the team")
            } else {
                None
            };
            if let Some(why) = listed.or(flagged) {
                let bar = season_word(why);
                let tail = match bar {
                    Bar::Grades if p.cal.fall_ineligible && !p.cal.academic_sit => " for the postseason",
                    Bar::Grades | Bar::Transfer | Bar::Hurt => " this season",
                    _ => "",
                };
                return Some(Out::new(bar, format!("{why}{tail}")));
            }
        }
        Stage::HighSchool => {
            if w.hs_grade_out_now(i) {
                return Some(Out::new(Bar::Grades, "out for grades this week"));
            }
            if p.sit_out > 0.0 || p.cal.sitting_transfer || p.last_role == Some(PlayingTime::Redshirt) {
                return Some(Out::new(Bar::Transfer, "sitting out a transfer"));
            }
        }
        _ => {
            if let Some(c) = &p.pro {
                if c.out_weeks > 0 {
                    return Some(Out::new(Bar::Hurt, format!("injured, {} wk", c.out_weeks)));
                }
                if c.suspended > 0 {
                    // One count holds the league's games and his club's.
                    let club = folk::leaving::club_games(w, id) >= c.suspended;
                    let yours = club && folk::Team::run(w).is_some_and(|t| t.roster(w).contains(&i));
                    let by = match (yours, club) {
                        (true, _) => "you",
                        (_, true) => "his club",
                        _ => "the league",
                    };
                    let games = super::news::count(c.suspended, "game");
                    return Some(Out::new(Bar::Suspended, format!("suspended by {by}, {games} to sit")));
                }
                if c.exempt > 0 {
                    return Some(Out::new(Bar::Suspended, "on the commissioner's exempt list"));
                }
            }
        }
    }
    sitting(w, id, d)
}

/// A ruling or a team's own sit in words (`rules::sitting`). Trouble on file
/// bars nobody by itself: only the games he still owes do.
fn sitting(w: &World, id: u32, d: Date) -> Option<Out> {
    if let Some(x) = folk::offfield::owed(w, id).filter(|_| folk::rules::sitting(w, id, d)) {
        let games = super::news::count(x.left() as u32, "game");
        return Some(match (x.off, x.ruled, x.why.is_empty()) {
            (true, ..) => Out::new(Bar::Suspended, "dismissed from the team"),
            (_, 0, false) if folk::Team::run(w).is_some() => {
                Out::new(Bar::TeamRule, format!("suspended by you, {games} to sit"))
            }
            (_, 0, _) => Out::new(Bar::Suspended, format!("suspended by his coach, {games} to sit")),
            _ if x.games == 0 => Out::new(Bar::Suspended, format!("ruled ineligible, {games} to sit")),
            _ => Out::new(Bar::Suspended, format!("suspended, {games} to sit")),
        });
    }
    if let Some(x) = w.folk.out.iter().filter(|x| x.0 == id && x.1 >= d).max_by_key(|x| x.1) {
        let why = if x.2.is_empty() { "sitting by a team rule".to_string() } else { x.2.clone() };
        let ends = match folk::arrests::open_ended(w, id, &why) {
            // "held out by your staff until you rule on his arrest" says it.
            Some(_) if why == folk::arrests::HELD => String::new(),
            Some(until) => format!(", {until}"),
            None => format!(", through {}", date_text(x.1)),
        };
        return Some(Out::new(Bar::TeamRule, format!("{why}{ends}")));
    }
    if let Some(&until) = w.folk.ai_out.get(&id).filter(|&&u| u >= d) {
        return Some(Out::new(Bar::Suspended, format!("suspended by his team through {}", date_text(until))));
    }
    if folk::grades_rule::sits_games(w, id) {
        return Some(Out::new(Bar::Grades, "held out by your grades rule until a grade check clears him"));
    }
    None
}

/// Whether `i` can play his team's next game today.
pub fn can_play(w: &World, i: usize) -> bool {
    out(w, i).is_none()
}
