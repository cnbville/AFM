//! What the man across the table says, what you see while he says it, and
//! the terms in plain words. No sum he keeps to himself is ever in here.

use super::{Across, Answer, Package, Round, SCHOOL_STAFF, Table, Term, Why, draw};
use crate::numbers::money_deal;
use crate::text::list;
use crate::world::World;
use crate::world::bar::Rung;
use crate::world::coach::{Employer, Role};
use crate::world::folk::boss::GoalKind;
use crate::world::folk::{Team, bar_goals};

/// How often what you see is what he means.
const HONEST_TELL: f64 = 0.75;

/// One of his lines: one you haven't had from him at this table, or else the
/// one you had longest ago. `at` is the round he last said it in.
fn pick<'a>(w: &World, what: u64, salt: u64, list: &[&'a str], at: impl Fn(&str) -> Option<usize>) -> &'a str {
    let oldest = list.iter().map(|x| at(x)).min().flatten();
    let from: Vec<&'a str> = list.iter().copied().filter(|x| at(x) == oldest).collect();
    let k = (draw(w, 0x50 + what, salt) * from.len() as f64) as usize;
    from[k.min(from.len() - 1)]
}

/// A count of years: "one year", "six years".
pub fn years_said(n: u8) -> String {
    format!("{} year{}", count(n), if n == 1 { "" } else { "s" })
}

fn count(n: u8) -> String {
    const NAMES: [&str; 11] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    NAMES.get(usize::from(n)).map_or_else(|| n.to_string(), |s| (*s).to_string())
}

pub fn percent(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

/// A mark that pays a bonus, by its name on a contract.
pub fn mark_name(team: Team, mark: GoalKind) -> String {
    let nfl = matches!(team, Team::Nfl(_));
    match (mark, bar_goals::rung(team, mark)) {
        (GoalKind::Wins(n), _) => format!("{n} wins"),
        (GoalKind::Grades, _) => "Every player eligible".into(),
        (GoalKind::BeatRival, _) => "A win over your rival".into(),
        (_, Some(r)) => match r {
            Rung::Bowl => "A bowl game",
            Rung::TitleGame => "The conference title game",
            Rung::ConferenceTitle => "The conference title",
            Rung::DivisionTitle => "The division title",
            Rung::DistrictTitle => "The district title",
            Rung::Playoffs => {
                if nfl {
                    "The playoffs"
                } else {
                    "The playoff"
                }
            }
            Rung::Round(2) => "A quarterfinal",
            Rung::Round(1) => {
                if nfl {
                    "The conference title game"
                } else {
                    "A semifinal"
                }
            }
            Rung::Round(0) => {
                if nfl {
                    "The Super Bowl"
                } else {
                    "The title game"
                }
            }
            Rung::Title => {
                if nfl {
                    "Winning the Super Bowl"
                } else {
                    "The national title"
                }
            }
            r => return crate::text::upper_first(&r.words()),
        }
        .into(),
        (g, None) => crate::text::upper_first(&g.words(team.level())),
    }
}

/// A term as he offers it, in a sentence.
fn offered(t: Term, was: &Package, p: &Package, school: bool) -> String {
    match t {
        Term::Salary => format!("{} a year", money_deal(p.salary)),
        Term::Years => years_said(p.years),
        Term::Buyout => format!("{} of the rest if we let you go", percent(p.buyout)),
        Term::Exit if p.exit <= 0.0 => "nothing owed if you leave".into(),
        Term::Exit => format!("{} of the rest if you leave us", percent(p.exit)),
        Term::Offset => "no offset".into(),
        Term::Bonuses if was.bonus_sum() <= 0.0 => "bonuses".into(),
        Term::Bonuses => "bigger bonuses".into(),
        Term::Roll => p.roll.map_or("no year added".into(), |n| format!("a year more for {} wins", count(n))),
        Term::Staff if school => "one more paid assistant".into(),
        Term::Staff => format!("{} more for your staff", percent(p.staff)),
        Term::Facility if school => "a push for a bond".into(),
        Term::Facility => "the building project, in writing".into(),
        Term::Say => "the last word on the roster".into(),
    }
}

/// A term of a deal in a few words, from your side of the table: what a
/// round moved, and what a deal carries.
pub fn term(t: Term, p: &Package, e: Employer) -> String {
    let school = matches!(e, Employer::HighSchool(_));
    match t {
        Term::Salary => format!("{} a year", money_deal(p.salary)),
        Term::Years => years_said(p.years),
        Term::Buyout if p.buyout <= 0.0 => "nothing owed if they let you go".into(),
        Term::Buyout => format!("{} of the rest if they let you go", percent(p.buyout)),
        Term::Exit if p.exit <= 0.0 => "nothing owed if you leave".into(),
        Term::Exit => format!("{} of the rest owed if you leave", percent(p.exit)),
        Term::Offset if p.offset => "an offset".into(),
        Term::Offset => "no offset".into(),
        Term::Bonuses => {
            let most = super::price::most(Team::from_employer(e), &p.bonuses);
            if most > 0.0 { format!("bonuses of up to {} a season", money_deal(most)) } else { "no bonuses".into() }
        }
        Term::Roll => {
            p.roll.map_or("no year for a good season".into(), |n| format!("a year more for {} wins", count(n)))
        }
        Term::Staff if school => {
            if p.staff > 0.0 {
                "one more paid assistant".into()
            } else {
                "no new assistant".into()
            }
        }
        Term::Staff if p.staff > 0.0 => format!("{} more for your staff", percent(p.staff)),
        Term::Staff => "no new staff money".into(),
        Term::Facility if school => if p.facility { "a push for a bond" } else { "no bond push" }.into(),
        Term::Facility => if p.facility { "a building project" } else { "no building project" }.into(),
        Term::Say => if p.say { "the last word on the roster" } else { "the general manager's last word" }.into(),
    }
}

/// What one deal says that another doesn't, term by term.
pub fn changes(from: &Package, to: &Package, e: Employer) -> Vec<String> {
    Term::ALL.into_iter().filter(|&t| to.better(t, from).abs() > 1e-6).map(|t| term(t, to, e)).collect()
}

/// Why he can't do a term, in his job's words.
fn reason(w: &World, table: &Table, t: Term, ask: &Package, salt: u64) -> String {
    let nfl = matches!(table.employer, Employer::Nfl(_) | Employer::Other(_));
    let school = matches!(table.employer, Employer::HighSchool(_));
    let assistant = table.role != Role::HeadCoach;
    // At your own job he talks to a man he knows.
    let home = table.why != Why::Job;
    let s = |l: &[&'static str]| pick(w, 7, salt ^ t as u64, l, |x| table.said_at(x)).to_string();
    match t {
        Term::Salary if assistant => s(&[
            "The pay comes from upstairs, and they gave me a ceiling for this chair.",
            "I can't pay one assistant that and look the others in the eye.",
            "I'd be taking it from somebody else on this staff.",
        ]),
        Term::Salary if nfl && home => s(&[
            "I know what this league pays, and I'm not setting the market.",
            "I've counted what you did for us. It's in the number already.",
        ]),
        Term::Salary if nfl => s(&[
            "I know what this league pays, and I'm not setting the market.",
            "That's what you get once you've won here.",
            "I'm paying for what you do here, not for what you did before.",
        ]),
        Term::Salary => s(&[
            "I'd have to explain that pay to the board, and I can't.",
            "The pay you want is more than this job has room for.",
            "I have twenty other sports and one budget.",
        ]),
        Term::Years => {
            let n = years_said(ask.years);
            let said = |x: &str| x.replace("{n}", &n).replace("{N}", &crate::text::upper_first(&n));
            let lines = if !(nfl || assistant) {
                [
                    "Nobody on the board will sign {n}. Win, and we'll add them as we go.",
                    "{N} on paper is {n} I have to pay for if it goes wrong.",
                ]
            } else if home {
                [
                    "I'm not ready to go to {n}. Show me a good season first.",
                    "{N} is further than I look ahead with anybody.",
                ]
            } else {
                [
                    "I don't sign anyone for {n} before I've seen them work here.",
                    "{N} is a long time to be wrong about somebody I've never worked with.",
                ]
            };
            said(pick(w, 7, salt ^ t as u64, &lines, |x| table.said_at(&said(x))))
        }
        Term::Buyout => s(&[
            "I've watched schools pay men for years not to coach. I'm not signing up for all of it.",
            "If it goes wrong, I need to be able to afford it going wrong.",
        ]),
        Term::Exit => s(&[
            "If somebody comes for you in two years, I need more than a handshake.",
            "I'm not a stop on the way to somewhere else.",
        ]),
        Term::Offset => s(&[
            "If somebody else is paying you by then, we shouldn't be paying you too.",
            "The offset stays. It's in every deal I sign.",
        ]),
        Term::Bonuses => s(&[
            "I'll gladly pay for titles. Not that much, though.",
            "The bonuses you want would cost me more than the trophy brings in.",
        ]),
        Term::Roll => s(&[
            "I'm not adding a year for a season we'd have expected anyway.",
            "Years are earned one at a time here.",
        ]),
        Term::Staff if school => s(&[
            "The district gives me so many stipends, and every one of them is spoken for.",
            "I'd have to take that stipend from another sport.",
        ]),
        Term::Staff => s(&[
            "The staff money comes out of the same pot as yours.",
            "I've already budgeted for your staff, and I went as high as I could.",
        ]),
        Term::Facility if school => s(&[
            "A bond is up to the voters, and the board isn't ready to ask them.",
            "The boosters just paid for the last thing we promised.",
        ]),
        Term::Facility if nfl => s(&[
            "I'm not putting concrete in a coach's contract.",
            "The building is my business. Ask me again when you've won something in it.",
        ]),
        Term::Facility => s(&[
            "I can't promise a building before the money for it is raised.",
            "Every coach wants a building. The donors decide when.",
        ]),
        Term::Say => s(&[
            "I hired a general manager to have the last word on the roster, and that's where it stays.",
            "You coach them, the general manager picks them. That's how I want this club run.",
        ]),
    }
}

/// His answer to a round, in his own words. `was` is what lay on the table
/// before it.
pub(super) fn reply(w: &World, t: &Table, man: &Across, was: &Package, r: &Round, salt: u64) -> String {
    let (ask, next, answer, last) = (&r.asked, &r.now, r.answer, r.last);
    let school = matches!(t.employer, Employer::HighSchool(_));
    let warm = man.warmth >= 13.0 && man.temper < 14.0;
    let hard = man.temper >= 14.0;
    let s = |what: u64, l: &[&'static str]| pick(w, what, salt, l, |x| t.said_at(x)).to_string();
    let home = t.why != Why::Job;
    let given: Vec<Term> = Term::ALL.into_iter().filter(|&x| next.better(x, was) > 1e-6).collect();
    let gave_up = Term::ALL.into_iter().any(|x| ask.better(x, was) < -1e-6);
    // The biggest thing he still says no to: what you led with, else the pay.
    let refused: Vec<Term> = Term::ALL.into_iter().filter(|&x| ask.better(x, next) > 1e-6).collect();
    let no = r
        .lead
        .filter(|x| refused.contains(x))
        .or_else(|| refused.iter().copied().find(|x| *x != Term::Salary))
        .or_else(|| refused.first().copied());
    let why = no.map(|x| reason(w, t, x, ask, salt));
    // The ask he has just said no to, put up again.
    let again = t.rounds.last().is_some_and(|x| x.answer == Answer::Held && x.asked == *ask);
    let mut out: Vec<String> = Vec::new();
    match answer {
        Answer::Yes => {
            out.push(if gave_up && !given.is_empty() {
                s(1, &[
                    "You give me that, I'll give you this. We have a deal.",
                    "That I can live with. It costs me the same either way. Done.",
                ])
            } else if warm {
                s(1, &[
                    "You know what? Yes. I want you here, and I don't want to do this over a few dollars.",
                    "That works for us. Let's get it signed and go to work.",
                ])
            } else if hard {
                s(1, &["Fine. You've got it. Now sign it.", "Done. Don't make me regret it."])
            } else {
                s(1, &["Done. I'll have it drawn up today.", "All right. We have a deal, Coach."])
            });
        }
        Answer::Moved => {
            out.push(if warm {
                s(2, &["I want this to work, so I went back over it.", "I hear you. Let me see how far I can come."])
            } else if hard {
                s(2, &["All right. Listen.", "You're expensive, you know that?"])
            } else {
                s(2, &["Here is what I can do.", "I looked at it again."])
            });
            let v: Vec<String> = given.iter().map(|&x| offered(x, was, next, school)).collect();
            out.push(format!("I can do {}.", list(&v)));
            if let Some(x) = why {
                out.push(x);
            }
        }
        Answer::Held => {
            if again {
                out.push(s(10, &["You asked me that already.", "The same ask gets the same answer, Coach."]));
            } else if let Some(x) = why {
                out.push(x);
            }
            if !last {
                out.push(s(3, &[
                    "Ask me for something I can do.",
                    "Give me something back and we can keep talking.",
                    "I'm not moving on that.",
                ]));
            }
        }
        Answer::Wild => out.push(if hard {
            s(4, &[
                "Is that a joke? Nobody in this job gets that. Come back when you're serious.",
                "Who told you to ask for that? No. Start over.",
            ])
        } else {
            s(4, &[
                "Coach, nobody in a job like this gets that. Come back with something I can read to the end.",
                "I think we're talking about two different jobs. That isn't close.",
            ])
        }),
        Answer::Walked => out.push(if hard {
            s(5, &["Then we're done. I have another man who wants this job.", "No. That was it. Good luck, Coach."])
        } else {
            s(5, &[
                "Then I don't think this is going to work. I have to call the next man on my list. I'm sorry, Coach.",
                "I told you that was all I had. I'm going to go another way.",
            ])
        }),
    }
    if last && !matches!(answer, Answer::Yes | Answer::Walked) {
        out.push(if answer == Answer::Held && t.last {
            s(
                6,
                &[
                    "I told you. That's where I stop.",
                    "My answer hasn't changed. It's on the table: take it or leave it.",
                ],
            )
        } else if home {
            s(6, &["That's as far as I go, Coach.", "That's my last number. Think about it and tell me."])
        } else {
            s(
                6,
                &[
                    "That's my last number.",
                    "That's all of it, Coach. I'm not coming back with another one.",
                    "Take it home, talk it over, and give me a yes or a no.",
                ],
            )
        });
    }
    out.join(" ")
}

/// What you see while he says it. Most of the time it shows what he has
/// left; sometimes it's only how he sits.
pub(super) fn tell(
    w: &World,
    t: &Table,
    man: &Across,
    left: f64,
    answer: Answer,
    (last, bluff): (bool, bool),
    salt: u64,
) -> String {
    let honest = draw(w, 0x61, salt) < HONEST_TELL;
    let p = man.pro();
    let him = |x: &str| x.replace("{He}", p.he_cap()).replace("{he}", p.he()).replace("{his}", p.his());
    let s = |l: &[&'static str]| pick(w, 8, salt, l, |x| t.rounds.iter().rposition(|r| r.tell == him(x)));
    let line = match answer {
        Answer::Yes => s(&["{He} holds out {his} hand.", "{He} smiles and puts {his} hand out."]),
        Answer::Walked => {
            s(&["{He} has the phone in {his} hand before you reach the door.", "{He} closes the folder and stands up."])
        }
        Answer::Wild => {
            s(&["{He} laughs, then sees that you mean it.", "{He} leans back and says nothing for a while."])
        }
        _ if last => {
            let real = if honest { !bluff } else { bluff };
            if real {
                s(&[
                    "{He} closes the folder and caps {his} pen.",
                    "{He} holds your eye until you look away.",
                    "{He} pushes {his} chair back and gets up.",
                ])
            } else {
                s(&[
                    "{He} says it a little too fast.",
                    "{He} looks down at {his} papers when {he} says it.",
                    "{He} says it, but {he} makes no move to get up.",
                ])
            }
        }
        _ => {
            if (left > 0.5) == honest {
                s(&[
                    "{He} writes it down without stopping to think.",
                    "{He} doesn't look at {his} notes once.",
                    "{He} seems in no hurry to finish.",
                ])
            } else {
                s(&[
                    "{He} does the sum twice before {he} says it.",
                    "{He} takes a long look at the paper first.",
                    "{He} steps out to make a call before {he} answers.",
                ])
            }
        }
    };
    him(line)
}

/// His opening line, before anyone has asked for anything.
pub fn opening(w: &World, t: &Table, man: &Across) -> String {
    let salt = super::talk::id(t);
    let s = |l: &[&'static str]| pick(w, 9, salt, l, |_| None).to_string();
    let expired = "Your deal is up, and I'd like to keep going. This is what I have in mind.";
    match &t.why {
        Why::Job if matches!(t.employer, Employer::HighSchool(_)) => s(&[
            "The pay is the district's scale, so there isn't much to haggle over. If you need something else to do this job, tell me now.",
            "I can't move the pay, that's the district. Ask me about the rest.",
        ]),
        Why::Job if t.role != Role::HeadCoach => s(&[
            "I want you on my staff. This is what they let me offer you.",
            "You're the one I want in that room. Here's the deal I can get you.",
        ]),
        Why::Job if man.tight >= 13.0 => s(&[
            "It's a fair offer. I think you'll find it's a fair offer.",
            "This is what the job pays. We don't throw money around here.",
        ]),
        Why::Job => s(&[
            "We want you to run this program. Read it, and tell me what you need.",
            "This is the job, on paper. I'd like an answer soon, but I'd rather have the right one.",
        ]),
        Why::Season => s(&[
            "You gave us more than I asked for. I don't want anybody else calling you before I do something about it.",
            "After a year like that, I'd rather talk now than when somebody else is on the phone.",
        ]),
        Why::Expired if man.patience >= 13.0 => format!("{expired} There's no hurry between us."),
        Why::Expired => expired.into(),
        Why::Asked => s(&[
            "You asked, and I said I'd sit down with you. This is where I'd start.",
            "All right, let's talk about it. Here's what I have in mind.",
        ]),
        Why::Tag => "You want more than I put in front of you. All right, tell me what it takes.".into(),
        Why::Offer(team) => {
            format!("So {team} called. I'm glad you came to me first. This is what I can do to keep you.")
        }
    }
}

/// Why a term lies badly for you, against what the job usually gets a man.
pub fn low(t: Term, now: &Package, usual: &Package) -> Option<String> {
    Some(match t {
        Term::Salary if now.salary < usual.salary * 0.93 => "Under what this job pays.".into(),
        Term::Years if now.years < usual.years => {
            format!("Shorter than usual: this job gets {}.", years_said(usual.years))
        }
        Term::Buyout if now.buyout < usual.buyout - 0.04 => {
            format!("Under the usual guarantee of {}.", percent(usual.buyout))
        }
        Term::Exit if now.exit > usual.exit + 0.04 => {
            format!("You'd owe more than usual to leave ({}).", percent(usual.exit))
        }
        _ => return None,
    })
}

/// The deal in a line, for a letter, a log and the news: "six years at
/// $5.6 million a year, 80% guaranteed".
pub fn line(p: &Package, e: Employer) -> String {
    if matches!(e, Employer::HighSchool(_)) {
        let mut v = vec![format!("{} a year on the district's scale", money_deal(p.salary))];
        if p.staff > 0.0 {
            v.push("one more paid assistant".into());
        }
        if p.facility {
            v.push("a push for a bond".into());
        }
        return list(&v);
    }
    let mut v = vec![format!("{} at {} a year", years_said(p.years), money_deal(p.salary))];
    if p.buyout > 0.0 {
        v.push(format!("{} of the rest owed if they let you go", percent(p.buyout)));
    }
    if p.staff >= SCHOOL_STAFF / 2.0 {
        v.push(format!("{} more for your staff", percent(p.staff)));
    }
    if p.facility {
        v.push("a building project".into());
    }
    if p.say {
        v.push("the last word on the roster".into());
    }
    list(&v)
}
