//! What you hear of a case at your place (screen gap 4 of 22 December
//! 2026): each step told once through "big for you" (`world::yours`), as a
//! recap line, a letter or a stop, at college, a high school and an NFL
//! club alike. The place you work at now decides it, not where the case
//! opened, so an old job's cases stay quiet once you leave, but for a
//! show-cause order on you.
//!
//! - It opens, its notice comes, it is ruled: a stop, with a letter.
//! - It closes with nothing proven, a fine, an appeal's answer, what you
//!   walked into on your first day: a letter.
//! - A slip handled on paper at college: a recap line.
//!
//! The ruling's letter is your boss's: each penalty with its number and how
//! long it runs, and what he asks of you now (`boss::hold_to_ban`). Which
//! step weighs what is proposed, not confirmed.

use super::arrive::{self, body_name, open_line, team_of};
use super::case::Stage;
use super::suspension::{By, UNTIL_HE_ANSWERS};
use super::{Forum, Org, Party, Penalty, coach_of, yours};
use crate::calendar::Date;
use crate::calendar::infractions::Body;
use crate::calendar::text::{date_words, date_words_year};
use crate::world::World;
use crate::world::folk::claims::words::{counted, list};
use crate::world::folk::persona::makeup::your_coach;
use crate::world::front_office::dollars;
use crate::world::yours::{self as big, Desk, From, Group, Letter, News, Weight};

/// Whether a case is at the place you work at today, and the place's to
/// hear about (a player's own case is his).
fn here(w: &World, c: u32) -> bool {
    w.career.is_some() && super::your_org(w) == Some(w.infractions.cases[c as usize].at) && !arrive::his_own(w, c)
}

/// The team as the screens number it (`News::about`).
fn page(at: Org) -> (u8, u32) {
    (
        2,
        match at {
            Org::Club(t) => t as u32,
            Org::Program(j) => 100_000 + j as u32,
            Org::School(h) => 1_000_000 + h as u32,
        },
    )
}

/// Who writes about it: your compliance office at a college, else your boss.
fn office(at: Org) -> From {
    if matches!(at, Org::Program(_)) { From::Office(Desk::Compliance) } else { From::Boss }
}

fn tell(w: &mut World, key: String, at: Org, weight: Weight, text: String, note: &str, letter: Letter) {
    let (kind, id) = page(at);
    let n = News::new(w, key, Group::Job, text).note(note).weight(weight).about(kind, id).letter(letter);
    big::tell(w, n);
}

fn letter(from: From, subject: &str, body: Vec<String>) -> Letter {
    Letter { from, subject: subject.into(), body }
}

/// "your program", "your club".
fn place(at: Org) -> &'static str {
    if matches!(at, Org::Club(_)) { "your club" } else { "your program" }
}

// --- It opens -----------------------------------------------------------------------------------

/// A body opened a case where you work.
pub(super) fn opened(w: &mut World, c: u32) {
    let x = &w.infractions.cases[c as usize];
    if !here(w, c) || x.steps.as_ref().is_none_or(|s| s.stage != Stage::Investigation) {
        return;
    }
    let (at, body, how) = (x.at, body_name(x), crate::text::lower_first(x.how.trim_end_matches('.')));
    let what = yours::case_words(w, c);
    let plays = yours::plays(w, c);
    let sits = yours::yours(w, c).and_then(|y| y.interview);
    let next = match at {
        _ if !plays => "The people who run the program answer it.".to_string(),
        Org::Program(_) if sits.is_none() => {
            "It asks in writing, through the compliance office. What you tell the staff is yours to say.".to_string()
        }
        Org::Program(_) => {
            let day =
                sits.map_or(String::new(), |d| format!(" Its investigator sits down with you on {}.", date_words(d)));
            format!("What you tell the staff before its interviews is yours to say.{day}")
        }
        _ => "It wants an answer from you.".to_string(),
    };
    let text = format!("{body} opened an investigation into {} over {what}", place(at));
    let body_lines = vec![
        format!("{text}. It came out when {how}."),
        next.clone(),
        "Nothing is proven yet. I'll keep you posted.".into(),
    ];
    let weight = if plays { Weight::Stop } else { Weight::Letter };
    let l = letter(office(at), &format!("{body} is looking into us"), body_lines);
    tell(w, format!("case:{c}:open"), at, weight, text, &next, l);
}

/// You took a job with cases open: what you walked into.
pub(super) fn inherited(w: &mut World, cases: &[u32]) {
    let Some(&first) = cases.first() else { return };
    let at = w.infractions.cases[first as usize].at;
    let mut body: Vec<String> =
        vec!["Something was open here before you took over, and you should have it in writing.".into()];
    for &c in cases {
        body.push(open_line(w, c));
        if let Some(d) = yours::yours(w, c).and_then(|y| y.interview).filter(|&d| d >= w.today && yours::plays(w, c)) {
            body.push(format!("Its investigator sits down with you on {}.", date_words(d)));
        }
    }
    let still = arrive::running(w, at);
    if !still.is_empty() {
        body.push(format!("From the last ruling: {}", still.join(" ")));
    }
    let plays = cases.iter().any(|&c| yours::plays(w, c));
    body.push(
        if plays {
            "It started before your time and none of it is held against you. How we answer it from here is yours."
        } else {
            "It started before your time and none of it is held against you."
        }
        .into(),
    );
    let who = body_name(&w.infractions.cases[first as usize]);
    let text = format!("{who} had a case open at {} when you took over", place(at));
    let note = open_line(w, first);
    let l = letter(office(at), "What you walked into", body);
    let day = w.today.0;
    tell(w, format!("case:{first}:walked:{day}"), at, Weight::Letter, text, &note, l);
}

/// The notice of allegations came.
pub(super) fn noticed(w: &mut World, c: u32) {
    if !here(w, c) {
        return;
    }
    let at = w.infractions.cases[c as usize].at;
    let what = yours::case_words(w, c);
    let plays = yours::plays(w, c);
    let commission = super::commission_seat::its(w, c);
    let (title, text, says) = if commission {
        (
            "The Commission's finding",
            "The College Sports Commission's finding came in",
            format!("The College Sports Commission's finding came in today. It says it can prove {what}."),
        )
    } else {
        (
            "The notice of allegations",
            "The NCAA's notice of allegations came in",
            format!("The NCAA's notice of allegations came in today. It charges the program over {what}."),
        )
    };
    let note = if plays && commission {
        "Accept it or take it to the neutral arbiter: the pick is yours."
    } else if plays {
        "Agree to the facts or contest them at a hearing: the path is yours to pick."
    } else {
        "The school answers it."
    };
    let l = letter(office(at), title, vec![says, note.into()]);
    let weight = if plays { Weight::Stop } else { Weight::Letter };
    tell(w, format!("case:{c}:notice"), at, weight, text.to_string(), note, l);
}

/// It closed with nothing to rule on, from the step it was at. A slip's
/// papers that came to nothing never reached you.
pub(super) fn closed(w: &mut World, c: u32, from: Stage) {
    if !here(w, c) || from == Stage::Letter {
        return;
    }
    let x = &w.infractions.cases[c as usize];
    let (at, body) = (x.at, body_name(x));
    let what = yours::case_words(w, c);
    let text = if from == Stage::Resolution {
        format!("The allegations over {what} weren't proven, and the case is closed")
    } else {
        format!("{body} closed its look at {}: nothing could be proven", place(at))
    };
    let l = letter(
        office(at),
        "The case is closed",
        vec![format!("{text}."), format!("It was about {what}. There is no ruling and no penalty.")],
    );
    tell(w, format!("case:{c}:closed"), at, Weight::Letter, text, "No ruling and no penalty.", l);
}

// --- A deal NIL Go refused, before the arbiter ----------------------------------------------------

/// Players of yours took refused deals to the arbiter on their own.
pub(super) fn appealed(w: &mut World, j: usize, who: &str, due: Date) {
    let at = Org::Program(j);
    let text = format!("{who} asked a neutral arbiter to overturn NIL Go on his deal");
    let note = format!("The arbiter decides by {}.", date_words(due));
    let l = letter(
        office(at),
        "A refused deal goes to the arbiter",
        vec![
            format!("{text}."),
            note.clone(),
            "It's his right and it isn't ours to stop. The Commission reads the program's other deals while it answers."
                .into(),
        ],
    );
    let day = w.today.0;
    tell(w, format!("refused:{day}:asked"), at, Weight::Letter, text, &note, l);
}

/// The arbiter's rulings on deals of yours: whose stand, and whose don't.
pub(super) fn arbitrated(w: &mut World, j: usize, won: &str, lost: &str) {
    let at = Org::Program(j);
    let mut v = Vec::new();
    if !won.is_empty() {
        v.push(format!("The arbiter let the deal stand for {won}. The collective pays what NIL Go had refused."));
    }
    if !lost.is_empty() {
        v.push(format!(
            "The arbiter agreed with NIL Go on {lost}. What it cleared is what gets paid, and that's final."
        ));
    }
    let text = "The neutral arbiter ruled on deals NIL Go had refused".to_string();
    let note = v.join(" ");
    let l = letter(office(at), "The arbiter's ruling", v);
    let day = w.today.0;
    tell(w, format!("refused:{day}:ruled"), at, Weight::Letter, text, &note, l);
}

/// Your school or your conference sat the head coach before any ruling:
/// you, or the man you work for.
pub(super) fn sat_down(w: &mut World, c: u32, coach: usize, games: u8, by: By, now: bool) {
    if !here(w, c) {
        return;
    }
    let at = w.infractions.cases[c as usize].at;
    let what = yours::case_words(w, c);
    let you = your_coach(w) == Some(coach);
    let man = if you { "You".to_string() } else { w.coaches[coach].name.clone() };
    let sit = if you { "sit" } else { "sits" };
    let when = match (now, games) {
        (true, 1) => "the next game".to_string(),
        (true, n) => format!("the next {}", counted(n as u32, "game")),
        (false, 1) => "the season's first game".to_string(),
        (false, n) => format!("the season's first {}", counted(n as u32, "game")),
    };
    let (text, why) = if games == UNTIL_HE_ANSWERS {
        (
            format!("{man} {sit} until the Commission has its answers"),
            "The participation agreement leaves the school no choice: whoever won't cooperate is out until he does."
                .to_string(),
        )
    } else if by == By::Conference {
        (
            format!("The conference suspends {} for {when}", if you { "you" } else { &man }),
            format!(
                "The commissioner has seen the NCAA's record on {what} and won't wait for its ruling. The games stay on the head coach's record."
            ),
        )
    } else {
        (
            format!("{man} {sit} out {when}: the school's own call"),
            format!(
                "The notice charges the head coach over {what}. We act first, and the NCAA counts these games toward its own."
            ),
        )
    };
    let l = letter(From::Boss, "Off the sideline", vec![format!("{text}."), why.clone()]);
    let weight = if you { Weight::Stop } else { Weight::Letter };
    let day = w.today;
    tell(w, format!("case:{c}:sat:{day:?}"), at, weight, text, &why, l);
}

// --- It is ruled -----------------------------------------------------------------------------------

/// A body ruled on a case where you work: your boss's letter with each
/// penalty and what he asks of you now.
pub(super) fn ruled(w: &mut World, c: u32) {
    show_cause(w, c);
    if !here(w, c) {
        return;
    }
    let at = w.infractions.cases[c as usize].at;
    let dropped = crate::world::folk::boss::hold_to_ban(w);
    let x = &w.infractions.cases[c as usize];
    let body = body_name(x);
    let what = yours::case_words(w, c);
    let lines = penalty_lines(w, c);
    let me = your_coach(w);
    let sits = x.penalties.iter().any(|p| match *p {
        Penalty::Suspension { coach, by: By::Ruling, .. } => {
            coach.is_none_or(|h| Some(h) == me) && head_here(w, at, me)
        }
        Penalty::CoachOut { coach, .. } => coach_of(w, coach) == me,
        _ => false,
    });
    let closes = x.penalties.iter().any(|p| matches!(p, Penalty::Postseason { .. }));
    let slip = x.steps.as_ref().is_some_and(|s| {
        s.grade.is_some_and(|g| {
            use crate::calendar::infractions::Grade;
            matches!(g, Grade::LevelIII | Grade::Secondary)
        })
    });
    // Your own practice week has its notice already (the game's
    // `mail::compliance::practice_cases`).
    let practice = x.rule(w).is_some_and(super::practice_rule)
        && x.acts.first().is_some_and(|&k| w.infractions.acts[k as usize].by == Party::You);
    let window = x.steps.as_ref().is_some_and(|s| s.stage == Stage::Decided)
        && w.infractions.open.contains(&c)
        && x.steps.as_ref().is_some_and(|s| s.appeal.is_none());
    let weight = match x.forum {
        _ if sits || closes => Weight::Stop,
        _ if practice || slip => Weight::Recap,
        Forum::Rules(Body::Ncaa) => Weight::Stop,
        _ if window => Weight::Stop,
        _ => Weight::Letter,
    };
    let text = format!("{body} ruled on {} over {what}", place(at));
    let note = if lines.is_empty() { "A warning, and no more.".to_string() } else { lines.join(" ") };
    let grade = grade_line(w, c);
    let mut body_lines = vec![match grade {
        Some(g) => format!("{body} ruled on us over {what}: {g}."),
        None => format!("{body} ruled on us over {what}."),
    }];
    if lines.is_empty() {
        body_lines.push("It is a warning, and no more.".into());
    } else {
        body_lines.push("What it costs us:".into());
        body_lines.extend(lines);
    }
    let y = yours::yours(w, c).and_then(|y| y.inherited);
    if y.is_some() && !yours::any_on_your_watch(w, c) {
        body_lines.push("It happened before you took over, and I don't hold it against you.".into());
    }
    if !dropped.is_empty() {
        body_lines.push(format!(
            "I'm taking {} off what I asked of you while that runs. Win your games and keep the program clean.",
            list(&dropped)
        ));
    }
    if window {
        body_lines.push("We can appeal it. Let's sit down and decide.".into());
    }
    let l = letter(From::Boss, &format!("{body}'s ruling"), body_lines);
    tell(w, format!("case:{c}:ruling"), at, weight, text, &note, l);
}

fn head_here(w: &World, at: Org, me: Option<usize>) -> bool {
    me.is_some() && team_of(at).head_coach(w) == me
}

/// The level, the class and the road a college ruling took.
fn grade_line(w: &World, c: u32) -> Option<String> {
    let x = &w.infractions.cases[c as usize];
    if x.forum != Forum::Rules(Body::Ncaa) {
        return None;
    }
    let s = x.steps.as_ref()?;
    let g = s.grade?.name();
    let level = s.class.map_or(g.to_string(), |k| format!("{g}, {}", crate::text::lower(k.words())));
    Some(s.path.map_or(level.clone(), |p| format!("{level}, through {}", p.words())))
}

/// A ruling's penalties, each a sentence with its number and how long it
/// runs.
pub fn penalty_lines(w: &World, c: u32) -> Vec<String> {
    let x = &w.infractions.cases[c as usize];
    let me = your_coach(w);
    match x.at {
        // The association's and the league's words carry their numbers and
        // days already.
        Org::School(_) => return own_words(w, super::association::words(w, x)),
        Org::Club(_) => return own_words(w, super::league::words(w, x)),
        Org::Program(_) => {}
    }
    let mut v = Vec::new();
    let fines: f64 =
        x.penalties.iter().map(|p| if let Penalty::Fine { dollars, .. } = p { *dollars } else { 0.0 }).sum();
    let mut fined = false;
    for p in &x.penalties {
        v.push(match *p {
            Penalty::Probation { until } => {
                let years = x.decided.map_or(1, |d| (d.days_to(until) as f64 / 365.25).round().max(1.0) as u32);
                format!("{} of probation, until {}.", upper(counted(years, "year")), date_words_year(until))
            }
            Penalty::Fine { .. } if fined => continue,
            Penalty::Fine { .. } => {
                fined = true;
                format!("{} in fines.", dollars(fines))
            }
            Penalty::Scholarships { total, a_season, until } => {
                format!("{} taken away, {a_season} a season through {until}.", upper(counted(total, "scholarship")))
            }
            Penalty::Postseason { years, until } => format!(
                "No postseason for {}, through the {until} season: no conference title game, bowl or playoff.",
                counted(years, "season")
            ),
            Penalty::Visits { cut, cap, until, .. } => {
                format!("Official visits down {:.0}%: {} at most until {}.", cut * 100.0, cap, date_words_year(until))
            }
            Penalty::Calls { from, until } => format!(
                "No recruiting calls for {}, until {}.",
                counted((from.days_to(until) / 7).max(1) as u32, "week"),
                date_words_year(until)
            ),
            Penalty::ShowCause { coach, years, until, .. } => {
                let a = if matches!(years, 8 | 11 | 18) { "An" } else { "A" };
                let who = if Some(coach) == me { "you".to_string() } else { w.coaches[coach].name.clone() };
                format!("{a} {years}-year show-cause order for {who}: no college job through {until}.")
            }
            Penalty::Suspension { games, season, coach, by, .. } => {
                let g = counted(games as u32, "game");
                let man = coach.or_else(|| team_of(x.at).head_coach(w));
                let (who, sit) = match man {
                    Some(h) if Some(h) == me => ("You".to_string(), "sit"),
                    Some(h) => (w.coaches[h].name.clone(), "sits"),
                    None => ("The head coach".to_string(), "sits"),
                };
                match by {
                    By::Ruling => format!("{who} {sit} out {g} of the {season} season."),
                    By::School => format!(
                        "The school's own {g} for {} in {season} count.",
                        if sit == "sit" { "you" } else { &who }
                    ),
                    By::Conference => continue,
                }
            }
            Penalty::Vacated { season, wins } => {
                format!("{} from {season} taken off the books.", upper(counted(wins, "win")))
            }
            Penalty::Ineligible { player, games, .. } => {
                let name = w.person_at(player).map_or("A player".to_string(), |i| w.people[i].name.clone());
                format!("{name} sits out {}.", counted(games as u32, "game"))
            }
            Penalty::Disassociation => "The booster is cut off from the program.".to_string(),
            Penalty::Warning => "A warning letter.".to_string(),
            Penalty::Referral => "It goes to NCAA enforcement.".to_string(),
            _ => continue,
        });
    }
    v
}

fn upper(s: String) -> String {
    crate::text::upper_first(&s)
}

/// Words that name you, said to you, each a sentence.
fn own_words(w: &World, v: Vec<String>) -> Vec<String> {
    let name = your_coach(w).map(|m| w.coaches[m].name.clone());
    v.into_iter()
        .map(|mut x| {
            if let Some(n) = &name {
                for verb in ["suspended", "fined"] {
                    x = x.replace(&format!("{n} {verb}"), &format!("you {verb}"));
                }
            }
            format!("{}.", upper(x))
        })
        .collect()
}

/// The NCAA put a show-cause order on you, wherever you work by now: your
/// next jobs are what it costs.
fn show_cause(w: &mut World, c: u32) {
    let Some((years, until)) = yours::your_show_cause(w, c) else { return };
    let at = w.infractions.cases[c as usize].at;
    let Org::Program(j) = at else { return };
    let school = w.program_name(j).to_string();
    let a = if matches!(years, 8 | 11 | 18) { "an" } else { "a" };
    let y = &w.dates;
    let stays = w.today >= y.fall_camp && w.today < y.fbs_regular_end && here(w, c);
    let text = format!("The NCAA gave you {a} {years}-year show-cause order over your time at {school}");
    let mut body = vec![
        format!(
            "The Committee on Infractions names you in {a} {years}-year show-cause order over your time at {school}."
        ),
        format!("No college will hire you through {until}. High school and NFL jobs stay open to you."),
    ];
    if stays {
        body.push(format!("You coach out the season at {school}; after it you're gone."));
    }
    let note = body[1..].join(" ");
    let l = letter(From::League, "A show-cause order on you", body);
    tell(w, format!("case:{c}:show-cause"), at, Weight::Stop, text, &note, l);
}

/// The appeal's answer.
pub(super) fn appeal(w: &mut World, c: u32, words: &str) {
    if !here(w, c) {
        return;
    }
    let x = &w.infractions.cases[c as usize];
    let (at, body) = (x.at, body_name(x));
    let l = letter(From::Boss, "The appeal's answer", vec![words.to_string()]);
    let text = format!("{body} answered your appeal");
    tell(w, format!("case:{c}:appeal"), at, Weight::Stop, text, words, l);
}
