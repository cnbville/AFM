//! His own business: what he knows on every topic the game keeps, about
//! himself and about a man the line names, never only the topic the
//! question was put under; and a player's own room and teammates.

use super::super::Them;
use super::super::knowing;
use super::super::knows::{Knows, Topic};
use super::super::makeup;
use super::super::negotiate;
use super::super::wants::Kind;
use super::roster;
use crate::calendar::text::date_words;
use crate::world::folk::claims::words::spot;
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::{Team, facts};
use crate::world::{Stage, World};

/// Every topic the game keeps facts on, as a man's file reads it.
const TOPICS: [(Topic, &str); 24] = [
    (Topic::Wants, "what he wants"),
    (Topic::Mood, "his mood"),
    (Topic::Football, "his football"),
    (Topic::Portal, "leaving"),
    (Topic::Pitches, "what others pitch"),
    (Topic::Nil, "his money"),
    (Topic::Market, "his market"),
    (Topic::Injury, "his body"),
    (Topic::Life, "his life"),
    (Topic::Grades, "school"),
    (Topic::Effort, "his work"),
    (Topic::Character, "what he's like"),
    (Topic::Case, "his case"),
    (Topic::RuleBreak, "rules"),
    (Topic::Job, "the job"),
    (Topic::Goals, "the goals"),
    (Topic::Money, "the budget"),
    (Topic::Club, "the club"),
    (Topic::ScoutFile, "the scouting"),
    (Topic::Scheme, "the scheme"),
    (Topic::Recruiting, "recruiting"),
    (Topic::Opponent, "the next opponent"),
    (Topic::Jobs, "jobs open"),
    (Topic::Grapevine, "what he hears"),
];

/// Facts on each topic, each once.
fn all(w: &World, knows: &dyn Knows, me: Them, about: Option<Them>, most: usize) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for (t, label) in TOPICS {
        let words: Vec<String> = knows
            .knows(w, me, t, about)
            .into_iter()
            .map(|k| k.words)
            .filter(|x| {
                let new = !x.is_empty() && !seen.contains(x);
                if new {
                    seen.push(x.clone());
                }
                new
            })
            .take(most)
            .collect();
        if !words.is_empty() {
            out.push(format!("On {label}: {}", words.join("; ")));
        }
    }
    out
}

/// His own business, and his client's or his son's when he speaks for one.
pub(super) fn business(w: &World, knows: &dyn Knows, s: Option<&Scene>, me: Them, v: &mut Vec<String>) {
    super::part(v, "Your own business (here \"he\" is you)", all(w, knows, me, None, 6));
    let client = s
        .map(|s| negotiate::facet(w, s))
        .and_then(|f| negotiate::subject(w, f))
        // A draft talk is about one prospect.
        .or_else(|| s.filter(|s| s.kind == SceneKind::DraftTalk && s.a != 0).map(|s| s.a as u32))
        .filter(|id| me != Them::Player(*id))
        .and_then(|id| crate::world::folk::person(w, id));
    if let Some(i) = client {
        let about = Them::Player(w.people[i].player.id);
        let mut l = all(w, knows, me, Some(about), 6);
        if s.is_some_and(|s| s.kind == SceneKind::DraftTalk) {
            let id = w.people[i].player.id;
            l.insert(0, format!("He is a {}, {}", spot(w.people[i].player.position), facts::class_words(w, i)));
            l.extend(super::nfl::public_rank(w, id));
            if super::building(w, me).is_some() {
                l.extend(super::super::evaluate::words(w, me, id));
            }
        }
        let head = format!("{}, whom this talk is about (\"him\" in the coach's questions)", w.people[i].name);
        super::part(v, &head, l);
    }
    if matches!(makeup::kind(w, me), Kind::Recruit | Kind::Transfer | Kind::Family)
        && let Some(i) = match me {
            Them::Player(id) | Them::Kin(id, _) => crate::world::folk::person(w, id),
            _ => None,
        }
    {
        favourites(w, i, v);
    }
}

/// The schools he'd pick today, in his order: his honest answer to "who
/// leads?" and "where do I stand?".
fn favourites(w: &World, i: usize, v: &mut Vec<String>) {
    use crate::world::front_office::{college, portal};
    let transfer = w.people[i].cal.portal.is_some();
    let race = if transfer { portal::race(w, i) } else { college::race_at(w, i) };
    if race.is_empty() {
        return;
    }
    let you = crate::world::front_office::program(w);
    let names: Vec<String> = race
        .iter()
        .take(5)
        .enumerate()
        .map(|(k, x)| {
            let first = if k == 0 { ", his number one today" } else { "" };
            let yours = if Some(x.0) == you { " (the coach's school)" } else { "" };
            format!("{}. {}{yours}{first}", k + 1, w.program_name(x.0))
        })
        .collect();
    let mut l = vec![format!("If he had to choose today: {}", names.join("; "))];
    if !transfer
        && let Some(j) = you
        && college::outlook(w, j).sign_year == w.people[i].class_of
        && let Some((d, what)) = college::next_signing(w)
    {
        l.push(format!(
            "When he decides: by the {} on {} at the latest, sooner if a school settles it for him",
            crate::text::lower(&what),
            crate::calendar::text::date_words(d)
        ));
    }
    if let Some(j) = you
        && let Some(k) = race.iter().position(|x| x.0 == j)
    {
        l.push(match k {
            0 => "The coach's school leads with him today".to_string(),
            k => format!(
                "{} {} ahead of the coach's school with him today",
                k,
                if k == 1 { "school is" } else { "schools are" }
            ),
        });
    }
    super::part(
        v,
        "His decision (true today: when the coach asks who leads, where he stands or when he decides, say it)",
        l,
    );
}

/// A man the line names, as `me` knows him.
pub(super) fn about(w: &World, knows: &dyn Knows, me: Them, id: u32) -> Vec<String> {
    if me == Them::Player(id) {
        return Vec::new();
    }
    let Some(i) = crate::world::folk::person(w, id) else { return Vec::new() };
    let p = &w.people[i];
    let mut l = all(w, knows, me, Some(Them::Player(id)), 4);
    if let Some(back) = w.training.back_on(id, w.today) {
        l.push(format!("Hurt, back {}", date_words(back)));
    }
    if super::building(w, me).is_some() {
        l.extend(super::super::evaluate::words(w, me, id));
        if let Some(c) = crate::world::folk::roster_call::seat_calls(w).iter().find(|c| c.i == i) {
            l.push(format!("The staff's call: {}", crate::world::folk::roster_call::words(w, c)));
        }
        l.extend(super::super::review::player_place(w, i));
    }
    l.into_iter().map(|x| format!("{}: {x}", p.name)).collect()
}

/// What he would want on his next deal: his ask where a deal can be talked
/// about, else what the market pays a man like him. He never brings it up
/// (`own_pay`), but asked by his coach he says it.
pub(super) fn next_deal(w: &World, i: usize, v: &mut Vec<String>) {
    use crate::numbers::money_said;
    use crate::world::front_office::{college, nfl};
    let p = &w.people[i];
    let x = match p.stage {
        Stage::Pro => match nfl::asking(w, p.player.id) {
            Ok(a) => format!("You'd want about {} a year over {} years", money_said(a.apy), a.years),
            Err(_) => {
                let (lo, hi) = nfl::market_read(w, i);
                format!(
                    "You'd want what the market pays a man like you: {} to {} a year",
                    money_said(lo),
                    money_said(hi)
                )
            }
        },
        Stage::College => match college::market_price(w, i) {
            Some(m) if m > 0.0 => {
                format!("You'd want what the market pays a man like you: about {} a year", money_said(m))
            }
            _ => return,
        },
        _ => return,
    };
    super::part(
        v,
        "Your next deal (never bring it up yourself; when the coach asks what you want, say the number first, then that your agent or your family does the talking)",
        vec![x],
    );
}

/// A player's own room first, then the men who start: he sees them every
/// day.
pub(super) fn teammates(w: &World, team: Team, me: usize, v: &mut Vec<String>) {
    let pos = w.people[me].player.position;
    let level = roster::level_word(w, team);
    let men = roster::men(w, team);
    let say = |m: &roster::Man| {
        let p = &w.people[m.i];
        let mut x = vec![facts::class_words(w, m.i), if m.starts { "starts".into() } else { "backs up".into() }];
        if let (Some(now), Some(marks)) = (m.now, m.marks) {
            x.push(roster::read_words(now, marks, &level));
        }
        if let Some(back) = w.training.back_on(p.player.id, w.today) {
            x.push(format!("hurt, back {}", date_words(back)));
        }
        let you = if m.i == me { ", you" } else { "" };
        format!("{}{you} ({})", p.name, x.join(", "))
    };
    let room: Vec<String> = men.iter().filter(|m| m.pos == pos).map(say).collect();
    super::part(v, &format!("Your room, {}, best first", spot(pos)), vec![room.join("; ")]);
    let mut by: Vec<String> = Vec::new();
    for p in crate::positions::Position::ALL.into_iter().filter(|p| *p != pos) {
        let s: Vec<String> = men.iter().filter(|m| m.pos == p && m.starts).map(say).collect();
        if !s.is_empty() {
            by.push(format!("{}: {}", spot(p), s.join("; ")));
        }
    }
    super::part(v, "The men who start at the other spots, as you see them", by);
    let captains: Vec<String> = match team {
        Team::College(j) => w.programs[j].captains.clone(),
        Team::Nfl(t) => w.clubs[t].captains.clone(),
        _ => Vec::new(),
    }
    .into_iter()
    .filter_map(|i| Some(w.people.get(i)?.name.clone()))
    .collect();
    if !captains.is_empty() {
        super::part(v, "The captains", vec![captains.join(", ")]);
    }
    // The teammates he's closest to.
    let him = Them::Player(w.people[me].player.id);
    let mut close: Vec<(u8, usize)> = team
        .roster(w)
        .into_iter()
        .filter(|&i| i != me)
        .map(|i| (knowing::stand(w, him, i).tie, i))
        .filter(|x| x.0 >= 35)
        .collect();
    close.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let l: Vec<String> = close
        .iter()
        .take(5)
        .map(|&(_, i)| {
            let mut x: Vec<String> = [Topic::Mood, Topic::Portal, Topic::Effort]
                .iter()
                .flat_map(|t| knowing::knows(w, him, *t, Some(Them::Player(w.people[i].player.id))))
                .map(|k| k.words)
                .collect();
            x.dedup();
            x.truncate(4);
            format!(
                "{}: {}",
                w.people[i].name,
                if x.is_empty() { "nothing out of the ordinary".into() } else { x.join("; ") }
            )
        })
        .collect();
    super::part(v, "Your closest teammates and what you know of them", l);
}
