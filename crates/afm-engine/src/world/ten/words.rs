//! The ten in words for the screens: how good a coach is at each, what it
//! does today in one plain number, how he gets better at it and what the
//! comparison leaves the same. Every number comes from `sizes`, so a page
//! never says something the world doesn't do.

use super::{Attr, sizes};

/// How good he is, in words (5 weak, 10 ordinary, 16 one of the best).
pub fn mastery(v: f64) -> &'static str {
    match v {
        v if v < 4.0 => "Just starting out",
        v if v < 7.0 => "Weak",
        v if v < 9.0 => "Below the ordinary coach",
        v if v < 11.5 => "Ordinary",
        v if v < 13.5 => "Good",
        v if v < 15.5 => "Very good",
        v if v < 17.5 => "One of the best",
        _ => "Nobody does it better",
    }
}

/// What an attribute does, as one comparison.
pub struct Effect {
    /// The situation both numbers are for.
    pub situation: &'static str,
    /// Why it matters for your next decision.
    pub why: &'static str,
    /// What the comparison leaves the same.
    pub same: &'static str,
    /// The work that makes you better at it.
    pub work: &'static str,
}

impl Attr {
    pub fn effect(self) -> Effect {
        match self {
            Attr::Evaluation => Effect {
                situation: "How far off your first read of a man can be",
                why: "The closer your read, the fewer players and coaches turn out to be somebody else after you take them.",
                same: "The same man and the same film",
                work: "Judge players yourself: watch film to a verdict, see them in person, sit in on interviews, make the picks. What you hand to your scouts teaches you less.",
            },
            Attr::Relationships => Effect {
                situation: "How long until a new man trusts you",
                why: "A man who trusts you hears bad news from you, stays when others call and tells you what is wrong.",
                same: "The same man, the same time together",
                work: "Talk to people yourself: one on one, in their homes, on the phone, at their door. Each talk counts, and the tenth of a week teaches less than the first.",
            },
            Attr::Negotiation => Effect {
                situation: "What a man you want signs for",
                why: "Money you keep on one deal is money for the next man.",
                same: "The same man and the same market",
                work: "Make the offers yourself: NIL, contracts, trades, your coaches' deals and your own.",
            },
            Attr::Development => Effect {
                situation: "A young starter rated 60 after two years with you",
                why: "Everybody on your team gets there sooner, from the first string to the last.",
                same: "The same player, the same snaps and the same position coach",
                work: "Plan the practice week yourself, pick your players' focus points and run projects with them.",
            },
            Attr::Leadership => Effect {
                situation: "How long your team carries a loss",
                why: "A team that is over it plays the next game as itself.",
                same: "The same team and the same loss",
                work: "Lead it yourself: team meetings, your captains, the talks before the game, at halftime and after it.",
            },
            Attr::Scheme => Effect {
                situation: "How many of your 22 starters fit what you run",
                why: "A man who fits plays above his rating; one who doesn't plays below it.",
                same: "The same roster and the same playbook",
                work: "Work on what you run: install plays, draw your own, choose who plays where and meet your staff about it.",
            },
            Attr::Preparation => Effect {
                situation: "How many of their 20 favorite plays you know before the kickoff",
                why: "Your defense sees them coming, and your call sheet has the answer.",
                same: "The same opponent and the same film room",
                work: "Study the next opponent yourself and build the week's plan and your call sheet.",
            },
            Attr::Adjustments => Effect {
                situation: "How deep into a game you find the answer to what hurts you",
                why: "An answer in the second quarter still wins games. One in the fourth is often too late.",
                same: "The same game and the same opponent",
                work: "Call plays yourself, change the plan during games and talk through halftime.",
            },
            Attr::GameManagement => Effect {
                situation: "How often the advice on your screen is right in a hard decision",
                why: "Fourth downs, timeouts and two-point tries decide the close ones.",
                same: "The same 20 decisions, all of them close",
                work: "Make the calls yourself: fourth downs, timeouts, challenges, onside kicks, the end of each half.",
            },
            Attr::Discipline => Effect {
                situation: "How many flags your team draws in a game",
                why: "A flag gives away a first down you had already stopped.",
                same: "The same players and the same officials",
                work: "Set your rules and hold to them, and rule on trouble yourself.",
            },
        }
    }

    /// The number behind the effect, and whether less is better.
    pub fn number(self, v: f64) -> f64 {
        match self {
            Attr::Evaluation => 10.0 * sizes::misread(v),
            Attr::Relationships => sizes::weeks_to_trust(v),
            Attr::Negotiation => 100.0 * (sizes::price(v) - 1.0),
            Attr::Development => sizes::after_two_years(v),
            Attr::Leadership => sizes::days_over_a_loss(v),
            Attr::Scheme => sizes::starters_that_fit(v),
            Attr::Preparation => v,
            Attr::Adjustments => sizes::answers_at(v),
            Attr::GameManagement => 20.0 * sizes::advice_right(v),
            Attr::Discipline => sizes::flags_a_game(v),
        }
    }

    pub fn less_is_better(self) -> bool {
        matches!(
            self,
            Attr::Evaluation
                | Attr::Relationships
                | Attr::Negotiation
                | Attr::Leadership
                | Attr::Adjustments
                | Attr::Discipline
        )
    }

    /// The effect's number in words, to a tenth: small steps show.
    pub fn says(self, v: f64) -> String {
        let n = self.number(v);
        let t = tenth(n.abs());
        match self {
            Attr::Evaluation => format!("{t} points off"),
            Attr::Relationships => format!("{t} weeks"),
            Attr::Negotiation if n.abs() < 0.05 => "The market".into(),
            Attr::Negotiation => format!("{t}% {}", if n < 0.0 { "less" } else { "more" }),
            Attr::Development => t,
            Attr::Leadership => format!("{t} days"),
            Attr::Scheme => format!("{t} of 22"),
            Attr::Preparation => format!("{t} of 20"),
            Attr::Adjustments => format!("{t} minutes"),
            Attr::GameManagement => format!("{t} of 20"),
            Attr::Discipline => format!("{t} flags"),
        }
    }

    /// The step between two values, in the effect's own unit ("+0.4").
    pub fn step(self, from: f64, to: f64) -> String {
        let d = self.number(to) - self.number(from);
        let unit = if self == Attr::Negotiation { "%" } else { "" };
        match tenth(d.abs()).as_str() {
            "0" => "No change yet".into(),
            t => format!("{}{t}{unit}", if d < 0.0 { "−" } else { "+" }),
        }
    }
}

fn tenth(v: f64) -> String {
    let s = format!("{v:.1}");
    s.strip_suffix(".0").map_or(s.clone(), str::to_string)
}
