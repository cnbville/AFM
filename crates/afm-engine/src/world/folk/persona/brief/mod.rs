//! What someone knows when you ask him anything (Cain 2027-01-02: "if I ask
//! a player something, they just tell me. If I ask a coach something, they
//! just tell me. If I ask someone something, they just tell me").
//!
//! Before this, a question was answered from one row of facts: the one the
//! ear's topic pointed to (`knowing::knows`). A question that fit no topic,
//! or asked for an opinion ("which players should we trade?"), found an
//! empty row, and the game's answer was "He doesn't know". Now the one who
//! answers carries a file of everything a person in his place knows today,
//! read from the save: the team's year, every man on the roster with the
//! staff's read of him, who the staff would move on from and who would
//! bring something in a trade, the money, the needs, the draft or the
//! recruiting board, the schedule, and his own business on every topic. Any
//! question is answered from it, and an opinion is a pick from it with its
//! reason.
//!
//! What is in it is true in the save or the staff's own read, in words. No
//! rating, potential or hidden number is here. It reads the same all day,
//! so a talk pays for it once (the voice's card keeps it in its cached
//! part).
//!
//! How many of each list he carries is Claude's (proposed, not confirmed).

mod college;
mod nfl;
mod own;
mod roster;

use super::Them;
use super::knows::Knows;
use super::makeup;
use super::wants::Kind;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::facts;
use crate::world::folk::scene::Scene;

/// The one who answers works for your team, or answers for it, so he knows
/// the building's business.
pub fn building(w: &World, me: Them) -> Option<Team> {
    (matches!(makeup::kind(w, me), Kind::Boss | Kind::Staff | Kind::Compliance) || super::draft::scouts::yours(w, me))
        .then(|| Team::seat(w))
        .flatten()
}

/// One of your own players.
fn your_player(w: &World, me: Them) -> Option<(Team, usize)> {
    let team = Team::seat(w)?;
    let i = makeup::index(w, me).filter(|_| matches!(me, Them::Player(_)))?;
    team.roster(w).contains(&i).then_some((team, i))
}

/// Everything he knows that a question of yours could be about, a fact a
/// line, in headed parts.
pub fn of(w: &World, knows: &dyn Knows, s: Option<&Scene>, me: Them) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    if let Some(team) = building(w, me) {
        team_year(w, team, &mut v);
        roster::table(w, team, &mut v);
        match team {
            Team::Nfl(t) => nfl::club(w, t, &mut v),
            Team::College(j) => college::program(w, j, &mut v),
            _ => {}
        }
        roster::calls(w, team, &mut v);
        played(w, team, &mut v);
        expects(w, team, me, &mut v);
        schedule(w, team, &mut v);
        staff(w, team, &mut v);
        said_of_coach(w, team, me, &mut v);
    } else if let Some((team, i)) = your_player(w, me) {
        team_year(w, team, &mut v);
        own::teammates(w, team, i, &mut v);
        own::next_deal(w, i, &mut v);
        schedule(w, team, &mut v);
        staff(w, team, &mut v);
        said_of_coach(w, team, me, &mut v);
    } else if let Some(club) = super::negotiate::gm_club(w, me) {
        nfl::other_club(w, club, &mut v);
    } else if makeup::kind(w, me) == Kind::Booster
        && let Some(team) = Team::seat(w)
    {
        team_year(w, team, &mut v);
        schedule(w, team, &mut v);
        if let Team::College(j) = team {
            college::public_class(w, j, &mut v);
        }
    }
    own::business(w, knows, s, me, &mut v);
    v
}

/// What anyone in the room knows, for an answer in front of your players:
/// the team's year, the next games and dates and who coaches here. What the
/// staff thinks of a man stays out of a room of them.
pub fn in_front_of_players(w: &World) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(team) = Team::seat(w) {
        team_year(w, team, &mut v);
        schedule(w, team, &mut v);
        staff(w, team, &mut v);
    }
    v
}

/// A man the line names, as the one who answers knows him: every fact he
/// has on him, whatever the question's topic.
pub fn about(w: &World, knows: &dyn Knows, me: Them, id: u32) -> Vec<String> {
    own::about(w, knows, me, id)
}

/// A part of the file: its heading and its lines, left out when empty.
fn part(v: &mut Vec<String>, head: &str, lines: Vec<String>) {
    if !lines.is_empty() {
        v.push(format!("[{head}]"));
        v.extend(lines);
    }
}

/// The team's year: how it stands, its last seasons, its money, its goals.
fn team_year(w: &World, team: Team, v: &mut Vec<String>) {
    let mut l = Vec::new();
    l.extend(super::review::standing(w, team));
    let (won, lost) = facts::record_now(w, team);
    if won + lost > 0 {
        l.push(format!("Record this season: {won}-{lost}"));
    }
    for s in facts::seasons(w, team, 4).iter().rev() {
        let note = if s.note.is_empty() { String::new() } else { format!(", {}", s.note) };
        l.push(format!("{}: {}-{}{note}", s.year, s.wins, s.losses));
    }
    l.extend(facts::money_words(w, team).into_iter().map(|(k, x)| format!("{k}: {x}")));
    let goals: Vec<String> = w
        .folk
        .goals
        .iter()
        .filter(|g| g.season >= w.dates.season)
        .map(|g| {
            format!(
                "{} ({})",
                crate::world::folk::bar_goals::said(
                    g.tier,
                    crate::world::folk::commit::goal_words(w, g.kind, team.level()),
                    "not demanded"
                ),
                g.season
            )
        })
        .collect();
    if !goals.is_empty() {
        l.push(format!("The goals set for the coach: {}", goals.join("; ")));
    }
    part(v, "The team", l);
}

/// How each side played its latest season. With no numbers on file (the
/// engine hasn't played one yet) he judges it by the record and the men,
/// and never makes a number or a play up.
fn played(w: &World, team: Team, v: &mut Vec<String>) {
    let sides = super::review::sides(w, team);
    if sides.is_empty() {
        let l = "No statistics of last season are on file: asked what went wrong or well, answer from the record and from the spots where the starters are weakest or strongest, by name, and never describe plays or numbers you don't have";
        part(v, "How the team played", vec![l.into()]);
    }
    for (season, side, l) in sides {
        part(v, &format!("{side} in {season}"), l);
    }
}

/// What your boss would ask of the season before he has set the goals: the
/// same list his goals meeting opens with, so "what do you expect from me?"
/// gets the wins and the milestone today.
fn expects(w: &World, team: Team, me: Them, v: &mut Vec<String>) {
    use crate::world::folk::{bar_goals, boss, cast, commit};
    let season = boss::goal_season(w, team);
    let his = matches!(me, Them::Cast(r, _) if r.role == cast::boss_role(team));
    if !his || w.folk.goals.iter().any(|g| g.season == season) {
        return;
    }
    let l = boss::draft_all(w, team)
        .into_iter()
        .map(|(g, tier)| bar_goals::said(tier, commit::goal_words(w, g, team.level()), "not demanded"))
        .collect();
    let head =
        format!("What you expect of the coach in {season} (when he asks, tell him this; you put it in writing later)");
    part(v, &head, l);
}

/// The next games and the dates coming up.
fn schedule(w: &World, team: Team, v: &mut Vec<String>) {
    let mut l: Vec<String> = facts::team_games(w, team)
        .into_iter()
        .filter(|g| g.0 >= w.today)
        .take(4)
        .map(|(d, other, home)| {
            format!(
                "{}: {} {}",
                crate::world::folk::claims::words::date_words(d),
                if home { "home against" } else { "at" },
                other.name(w)
            )
        })
        .collect();
    l.extend(
        facts::due(w, team)
            .into_iter()
            .filter(|x| x.0 >= w.today)
            .take(6)
            .map(|(d, x)| format!("{}: {x}", crate::world::folk::claims::words::date_words(d))),
    );
    part(v, "Coming up", l);
}

/// What the players say about the coach when he isn't there: how far they
/// trust him, all of them together, and how he comes across.
fn said_of_coach(w: &World, team: Team, me: Them, v: &mut Vec<String>) {
    use super::manner;
    let men = team.roster(w);
    if men.is_empty() {
        return;
    }
    let trust =
        men.iter().map(|&i| makeup::trust(w, Them::Player(w.people[i].player.id))).sum::<f64>() / men.len() as f64;
    let mut l = vec![
        match trust {
            x if x >= 0.68 => "The players are behind him",
            x if x >= 0.56 => "Most of the players like what they've seen of him",
            x if x >= 0.44 => "The players are still making up their minds about him",
            x if x >= 0.34 => "A good part of the players aren't sold on him",
            _ => "The players don't trust him",
        }
        .to_string(),
    ];
    if let Some(p) = manner::seen_of(w, me)
        .filter(|s| s.weight >= 1.0)
        .map(|s| manner::prototypes(&s.manner, None).0)
        .or_else(|| manner::start_pick(w))
    {
        l.push(format!("How he comes across to them: {}", crate::text::lower(p.about().trim_end_matches('.'))));
    }
    part(v, "What the players say about the coach", l);
}

/// Who works here.
fn staff(w: &World, team: Team, v: &mut Vec<String>) {
    let l: Vec<String> = facts::assistants(w, team)
        .into_iter()
        .filter_map(|(c, role)| Some(format!("{}, {}", w.coaches.get(c)?.name, role.name())))
        .collect();
    if !l.is_empty() {
        part(v, "The coaches on the staff", vec![l.join("; ")]);
    }
    // Who runs the building, and how the team has done since he came.
    use crate::world::folk::cast::{self, CastRef, Role};
    let years = facts::seasons(w, team, 40);
    let l: Vec<String> = [
        Role::Owner,
        Role::President,
        Role::AthleticDirector,
        Role::Gm,
        Role::Principal,
        Role::SchoolAd,
        Role::Personnel,
        Role::CapManager,
        Role::Academic,
        Role::Strength,
        Role::Trainer,
    ]
    .into_iter()
    .filter(|&r| cast::has(w, team, r))
    .map(|r| {
        let c = cast::get(w, CastRef::new(team, r, 0));
        let mut x = format!("{}, {}, since {}", c.name, crate::text::lower(&c.title), c.since);
        if matches!(r, Role::Gm | Role::AthleticDirector) {
            let (won, lost) =
                years.iter().filter(|s| s.year >= c.since).fold((0u32, 0u32), |n, s| (n.0 + s.wins, n.1 + s.losses));
            if won + lost > 0 {
                x.push_str(&format!(" (the team is {won}-{lost} since)"));
            }
        }
        x
    })
    .collect();
    part(v, "Who runs the building", l);
}

/// Said in a list of at most `n`.
fn first<T>(v: Vec<T>, n: usize) -> Vec<T> {
    v.into_iter().take(n).collect()
}
