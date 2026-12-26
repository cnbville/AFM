//! The morning after a game is one page (sanity check seed 402, hands-on
//! J22; Cain agreed to the mock-up and its six picks on 2026-12-06): what
//! the game left behind, each part the built view with its door to the
//! full screen. The keys checked after the final whistle (the plan's
//! "Last game's keys"), your calls against your staff's and the calls
//! that decided it (the game page), your changes to the week's plan
//! (lane J21), your fourth downs as the bots read them (Media), the team
//! talk (People), the trainers' list, and what is still open from the
//! game (the postgame press conference, the staff meeting, the postgame
//! notes), which stay in the inbox too.
//!
//! It is the first tab on Game day from the morning after until the next
//! kickoff, and Home's last game links to it. "Finish the day" after your
//! game stops at 8 AM the next morning on it (`World::on_to_morning_after`).
//! Nothing here changes the world: it only reads.

use afm_engine::calendar::Date;
use afm_engine::player::PlayingTime;
use afm_engine::world::World;
use afm_engine::world::folk::scene::Kind;
use afm_engine::world::folk::{Team, talks};
use afm_engine::world::seat::SeatGame;
use serde_json::{Value, json};

use crate::lane_boards::flow::Wp;
use crate::views::{self, TeamRef, date_text};

/// The tab's name on Game day (the screens read it from here).
pub(crate) const TAB: &str = "The morning after";

/// With no next game on the schedule (the season over, a bowl not yet
/// picked) the page stays this many days after the game (proposed, not
/// confirmed: two weeks, a bye week's gap).
const NO_NEXT_DAYS: i32 = 14;
/// The trainers' rows shown before "+N more" (the mock-up's six).
const TRAINER_ROWS: usize = 6;
/// The calls that decided it: the biggest swings (the mock-up's three or
/// four).
const DECIDED: usize = 4;
/// A man below this mood is unhappy (Home's room slide, `hero.rs`; the
/// levers' row).
const UNHAPPY: f32 = -0.25;

/// Your last game and its index, while its morning after is up: from the
/// day after it until your next kickoff.
fn last(w: &World) -> Option<(usize, &SeatGame, usize, TeamRef)> {
    let (level, t) = w.seat_team()?;
    let (k, g) = w.seat_games().iter().enumerate().next_back()?;
    // The side you coached; a game of a team you have since left is not
    // this team's morning after.
    let side = g.mine.map(usize::from).filter(|&s| g.teams[s] == t).or_else(|| g.teams.iter().position(|&x| x == t))?;
    if w.today <= g.date {
        return None;
    }
    match super::next_game(w) {
        Some(n) if n.date == w.today && w.kickoff_come() => return None,
        Some(_) => {}
        None if g.date.days_to(w.today) > NO_NEXT_DAYS => return None,
        None => {}
    }
    Some((k, g, side, super::team_ref(level, t)))
}

/// The page's tab, when it is up: the game and its day (Game day's first
/// tab, Home's link, the stop card after "Finish the day").
pub(crate) fn open(w: &World) -> Option<Value> {
    let (k, g, _, _) = last(w)?;
    Some(json!({ "index": k, "date": g.date.0, "game": date_text(g.date), "tab": TAB }))
}

fn back_text(days: i32) -> String {
    if days <= 7 { format!("{days} d") } else { format!("{} wk", (days + 6) / 7) }
}

/// The whole page.
pub(crate) fn page(w: &World) -> Result<Value, String> {
    // No game yet: an answer (`none`), not a failure.
    let Some((k, g, mine, me)) = last(w) else {
        return Ok(json!({ "none": "No game's morning after is up: it opens the day after your game." }));
    };
    let s = &g.stats;
    let refs = [super::team_ref(g.level, g.teams[0]), super::team_ref(g.level, g.teams[1])];
    let names = crate::lane_boards::game_names(w, g, &refs);
    let (us, them) = (s.score[mine], s.score[1 - mine]);
    let result = if us > them {
        "win"
    } else if us < them {
        "loss"
    } else {
        "tie"
    };
    let overtime = s.plays.iter().any(|r| r.quarter > 4);
    let calls = super::page::calls(s, mine);
    let yours = calls["yours"]["snaps"].as_u64().unwrap_or(0);
    let staff = calls["staff"]["snaps"].as_u64().unwrap_or(0);
    let ran = match (yours, staff) {
        (0, _) => "staff",
        (_, 0) => "you",
        _ => "both",
    };
    // The next game, and a bye week between.
    let next = super::next_game(w).map(|n| {
        json!({
            "opp": views::team_brief(w, super::team_ref(g.level, n.opp)),
            "date": date_text(n.date),
            "home": n.home,
            "neutral": n.neutral,
            "in": w.today.days_to(n.date),
            "bye": g.date.days_to(n.date) > 9,
        })
    });
    // The keys, checked after the final whistle (G21).
    let keys = w.plans.keys.iter().rev().find(|x| x.date == g.date).map(|x| {
        json!({
            "keys": x.keys.iter().map(|(t, met, what)| json!({ "text": t, "met": met, "what": what })).collect::<Vec<_>>(),
            "met": x.keys.iter().filter(|k| k.1).count(),
            "of": x.keys.len(),
        })
    });
    let wp = Wp::of_game(w, g);
    let decided = super::page::key_plays(s, &names, &g.names, &wp, Some(mine), DECIDED);
    let changes = super::page::plan_back(w, s, mine, g.date, &names);
    let fourth = crate::lane_stories::game_report(w, g.date);
    Ok(json!({
        "index": k,
        "game": date_text(g.date),
        "today": date_text(w.today),
        "clock": w.clock_text(),
        "weekday": w.today.weekday().name(),
        "result": result,
        "overtime": overtime,
        "score": [us, them],
        "us": views::team_brief(w, refs[mine]),
        "them": views::team_brief(w, refs[1 - mine]),
        "home": mine == 0,
        "record": views::season_record(w, me).0,
        "ran": ran,
        "head": w.seat_head(),
        "next": next,
        "keys": keys,
        "calls": calls,
        "decided": decided,
        "changes": changes,
        "fourth": fourth,
        "talk": talk(w, g),
        "trainers": trainers(w, g, me),
        "taken": super::page::taken(w, s, mine, &names, g.date),
        "open": still_open(w, g),
    }))
}

/// The team talk about the game (People's button): the room, whether you
/// gave it since the game, and that it is open all week. Head coaches only.
fn talk(w: &World, g: &SeatGame) -> Value {
    if !w.seat_head() {
        return Value::Null;
    }
    let team = Team::seat(w);
    let mood = team.map_or(0.0, |t| talks::team_mood(w, t));
    let unhappy = team.map_or(0, |t| t.roster(w).iter().filter(|&&i| w.people[i].mood < UNHAPPY).count());
    let given = w.folk.scenes.iter().rev().find(|x| x.kind == Kind::TeamTalk && x.done && x.date >= g.date);
    let open = w.folk.scenes.iter().any(|x| x.kind == Kind::TeamTalk && !x.done);
    json!({
        "room": talks::mood_words(mood),
        "unhappy": unhappy,
        "open": open,
        "given": given.map(|x| match &x.handed {
            Some(who) => format!("{who} talked to them {}", x.date.weekday().name()),
            None => format!("Given {}", x.date.weekday().name()),
        }),
        "said": given.and_then(|x| x.outcome.first().cloned()),
    })
}

/// The trainers' list this morning: who was hurt in the game, then who is
/// still out, starters first. A school's list is the trainers' own
/// (`training.hurt`); a pro club's men are on its injury list (`out_weeks`,
/// the game's `hurt`).
fn trainers(w: &World, g: &SeatGame, me: TeamRef) -> Value {
    struct Row {
        id: u32,
        name: String,
        pos: &'static str,
        role: &'static str,
        starter: bool,
        game: bool,
        what: String,
        days: i32,
    }
    let mut rows: Vec<Row> = Vec::new();
    for k in views::roster_people(w, me) {
        let p = &w.people[k];
        let id = p.player.id;
        let hurt = w.training.hurt.iter().filter(|h| h.id == id && h.until > w.today).max_by_key(|h| h.until);
        let (what, days, game) = if let Some(h) = hurt {
            let what = h.kind.map_or("Non-football injury list".to_string(), |x| x.name().to_string());
            (what, w.today.days_to(h.until), h.how == "game" && h.from == g.date)
        } else if let Some(c) = p.pro.as_ref().filter(|c| c.out_weeks > 0) {
            let kind = w.training.other_hurt(id, w.today).and_then(|x| x.1);
            (kind.map_or("Injured".to_string(), |x| x.name().to_string()), c.out_weeks as i32 * 7, g.hurt.contains(&id))
        } else {
            continue;
        };
        rows.push(Row {
            id,
            name: p.name.clone(),
            pos: p.player.position.name(),
            role: afm_engine::world::eligibility::label_role(w, p).map_or("", views::role_words),
            starter: p.last_role == Some(PlayingTime::Starter),
            game,
            what,
            days,
        });
    }
    rows.sort_by(|a, b| b.game.cmp(&a.game).then(b.starter.cmp(&a.starter)).then(b.days.cmp(&a.days)));
    let from_game = rows.iter().filter(|r| r.game).count();
    let json_row = |r: &Row| json!({ "id": r.id, "name": r.name, "pos": r.pos, "role": r.role, "game": r.game, "what": r.what, "back": back_text(r.days) });
    let more: Vec<Value> = rows.iter().skip(TRAINER_ROWS).map(json_row).collect();
    json!({
        "from_game": from_game,
        "rows": rows.iter().take(TRAINER_ROWS).map(json_row).collect::<Vec<_>>(),
        "more": more,
    })
}

/// What is still open from the game: the postgame press conference, the
/// staff meeting the morning after, and the postgame notes not yet read.
/// They stay in the inbox too (pick 3).
fn still_open(w: &World, g: &SeatGame) -> Vec<Value> {
    let morning: Date = g.date.add(1);
    let mut v: Vec<Value> = w
        .folk
        .scenes
        .iter()
        .filter(|x| !x.done)
        .filter(|x| (x.kind == Kind::Press && x.date == g.date) || (x.kind == Kind::StaffMeeting && x.date == morning))
        .map(|x| {
            json!({
                "kind": "scene",
                "id": x.id,
                "title": x.title,
                "place": x.place,
                "first": x.lines.first().map(|l| json!({ "by": l.name, "text": l.text })),
            })
        })
        .collect();
    if let Some(c) = w.career.as_ref() {
        for m in c.desk.mails.iter().filter(|m| {
            m.date == g.date
                && !m.read
                && m.subject.starts_with("Postgame notes")
                && crate::lane_core::desk::shown(w, m)
        }) {
            v.push(json!({
                "kind": "mail",
                "id": m.id.to_string(),
                "title": "Postgame notes",
                "place": format!("From {}, {}", m.from, m.role),
                "first": Value::Null,
            }));
        }
    }
    v
}
