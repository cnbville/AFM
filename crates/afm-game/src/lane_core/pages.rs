//! The pages' data beyond the first playable's views: Home (9a-9e), the
//! player page (S1-S3), hover cards (L5), search across everything (S6),
//! compare, the history books, playoff brackets, news feeds with their
//! certainty and story chains, the coach page, your career page and the
//! team page. Every line of text that names a team or a person carries the
//! link markup (`links`), and nothing hidden is shown.

use afm_engine::calendar::date_text;
use afm_engine::calendar::iso;
use afm_engine::same::Same;
use std::collections::HashMap;

use afm_engine::attributes::Attr;
use afm_engine::body::body_now;
use afm_engine::calendar::{Date, Event, Kind, Level as CalLevel, Loudness};
use afm_engine::level_rating::Standing;
use afm_engine::player::Level;
use afm_engine::positions::{Position, weight};
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::desk::Head;
use afm_engine::world::prizes as won;
use afm_engine::world::records::{Book, RECORD_STATS, STREAKS, Scope};
use afm_engine::world::staff::deals;
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use super::links::{self, Linker, Named};
use super::mail::{self, tidy};
use super::textfind::{Best, has_ci, starts_ci};
use super::{desk, people, prizes, tables};
use crate::reads;
use crate::views::{self, TeamRef};

/// Events in a range that a filter keeps, newest first.
fn events_in(w: &World, from: Date, to: Date, keep: impl Fn(&Event) -> bool) -> Vec<(Date, &Event)> {
    let mut v: Vec<(Date, &Event)> = w
        .calendar
        .events
        .range(from..=to)
        .flat_map(|(d, evs)| evs.iter().map(move |e| (*d, e)))
        .filter(|(_, e)| keep(e))
        .collect();
    v.reverse();
    v
}

/// What kind of scene a story's poster draws (9c).
fn scene(e: &Event) -> &'static str {
    let t = e.text.as_str();
    match e.kind {
        Kind::Game if t.contains(" beat ") => "game",
        Kind::Game => "game",
        Kind::Commitment | Kind::Signing | Kind::Offer | Kind::Visit => "recruit",
        Kind::Transfer => "portal",
        Kind::Coaching => "coach",
        Kind::Award | Kind::Ceremony => "award",
        Kind::DraftPick | Kind::DraftChoice => "draft",
        Kind::Weather => "weather",
        Kind::Poll => "poll",
        Kind::RuleChange => "office",
        Kind::Breakout => "rise",
        Kind::Practice => "practice",
        _ if t.contains("injur") => "injury",
        _ if t.contains("record") => "record",
        _ => "news",
    }
}

fn kicker(e: &Event) -> &'static str {
    match e.kind {
        Kind::Game => "Result",
        Kind::Commitment => "Commitment",
        Kind::Signing => "Signing",
        Kind::Offer => "Offer",
        Kind::Visit => "Visit",
        Kind::Transfer => "Portal",
        Kind::Coaching => "Coaching",
        Kind::Award => "Honors",
        Kind::Ceremony => "Ceremony",
        Kind::DraftPick | Kind::DraftChoice => "Draft",
        Kind::Weather => "Weather",
        Kind::Poll => "Poll",
        Kind::RuleChange => "League office",
        Kind::Breakout => "Rising",
        Kind::Practice => "Practice",
        Kind::Whisper => "Word is",
        Kind::Window | Kind::Deadline => "Calendar",
        // Your own meetings, talks and pressers (people's dated slots) and
        // the week's rhythm.
        Kind::Slot => "Your day",
        Kind::Rhythm => "The week",
        _ => "News",
    }
}

// ---- Home (9a-9e) ----

pub fn dashboard(w: &World) -> Value {
    let me = views::mine(w);
    let status = views::status(w);
    let Some(me) = me else { return json!({ "status": status }) };
    let colors = views::team_colors(w, me);
    let team_name = views::team_name(w, me);
    let rec = views::record_text(w, me);
    let yours = views::yours_test(w);
    let rivals = mail::rivals(w, me);
    let today = w.today;

    // The lines Home quotes, linked once.
    let recent = events_in(w, today.add(-21), today, |e| e.kind != Kind::Slot && e.kind != Kind::Rhythm);
    let texts: Vec<&str> = recent.iter().map(|(_, e)| e.text.as_str()).collect();
    let linker = Linker::new(w, &texts, matches!(me, TeamRef::HighSchool(_)));

    // 9a: the hero's slides: the three big ones first (lane 16, HH1-HH4),
    // then the season's own.
    let mut slides = super::hero::slides(w, me);
    if let Some(g) = views::next_game(w, me) {
        let opp = &g["opp"];
        let side = if g["neutral"].as_bool().unwrap_or(false) {
            "Neutral site"
        } else if g["home"].as_bool().unwrap_or(false) {
            "Home"
        } else {
            "Away"
        };
        let ground = g["where"].as_str().unwrap_or(side);
        let days = g["in"].as_i64().unwrap_or(0);
        slides.push(json!({
            "kind": "game",
            "kicker": if days == 0 { "Game day".to_string() } else { format!("Next game · in {days} day{}", if days == 1 { "" } else { "s" }) },
            "title": format!("{} {}", g["at"].as_str().unwrap_or("vs"), opp["name"].as_str().unwrap_or("")),
            "sub": dotted(&[g["date"].as_str(), g["name"].as_str(), Some(ground)]),
            "colors": opp["colors"],
            "go": { "screen": "team", "args": opp["ref"], "label": "Scout them" },
            "stat": rec,
            "stat_label": views::record_note(w, me),
        }));
    } else if let Some(r) = views::road(w, me) {
        // Still in the playoff with the round before still to play.
        let days = r["in"].as_i64().unwrap_or(0);
        let meets = r["opponent"].as_str().map(|o| format!("You meet {o}"));
        slides.push(json!({
            "kind": "game",
            "kicker": format!("Next game · in {days} day{}", if days == 1 { "" } else { "s" }),
            "title": r["name"],
            "sub": dotted(&[r["date"].as_str(), r["where"].as_str(), meets.as_deref()]),
            "colors": colors,
            "go": { "screen": "standings", "args": { "tab": "Playoffs" }, "label": "See the bracket" },
            "stat": rec,
            "stat_label": views::record_note(w, me),
        }));
    }
    // The last game of the job you have: a game you coached somewhere else
    // is no news here, and its film isn't yours any more.
    let since = w.career.as_ref().and_then(|c| c.desk.of_since.or(Some(c.started)));
    let last_game = w.seat_games().iter().enumerate().next_back().filter(|(_, g)| since.is_none_or(|s| g.date >= s));
    if let Some((k, g)) = last_game {
        let side = usize::from(match me {
            TeamRef::College(i) | TeamRef::Nfl(i) | TeamRef::HighSchool(i) | TeamRef::Other(i) => g.teams[0] != i,
        });
        let (us, them) = (g.stats.score[side], g.stats.score[1 - side]);
        slides.push(json!({
            "kind": "result",
            "kicker": format!("Last game · {}", date_text(g.date)),
            "title": format!("{} {us}, {} {them}", g.names[side], g.names[1 - side]),
            "sub": if us > them { "A win. The film is ready." } else if us < them { "A loss. The film is ready." } else { "A tie." },
            "colors": colors,
            // While its morning after is up, the slide opens it (sanity
            // check J22, pick 2); the page links the game's own page.
            "go": if crate::lane_gameday::after::open(w).is_some() {
                json!({ "screen": "gameday", "args": { "tab": crate::lane_gameday::after::TAB }, "label": "The morning after" })
            } else {
                json!({ "screen": "game", "args": { "index": k }, "label": "Game page" })
            },
            "stat": format!("{us}-{them}"),
            "stat_label": if us > them { "Won" } else { "Lost" },
        }));
    }
    for (d, e) in recent.iter().filter(|(_, e)| yours(e) && e.loud >= Loudness::Medium).take(2) {
        slides.push(json!({
            "kind": scene(e),
            "kicker": format!("{} · {}", kicker(e), date_text(*d)),
            "title": tidy(&linker.event(e)),
            "sub": team_name,
            "colors": colors,
        }));
    }
    if let TeamRef::College(p) = me {
        // The class signing next, as the board counts it (`counts::class`).
        use afm_engine::world::counts;
        let year = afm_engine::world::front_office::college::next_class(w);
        let class = counts::class(w, p, year);
        if class.total() > 0 {
            let members = counts::class_members(w, p, year);
            let stars: f64 = members.iter().map(|m| w.people[m.0].stars as f64).sum::<f64>() / members.len() as f64;
            slides.push(json!({
                "kind": "recruit",
                "kicker": format!("Class of {year}"),
                "title": class.words(),
                "sub": format!("Average {stars:.2} stars"),
                "colors": colors,
                "go": { "screen": "recruiting", "args": {}, "label": "Recruiting board" },
                "stat": class.total(),
                "stat_label": "In the class",
            }));
        }
    }
    slides.push(json!({
        "kind": "team",
        "kicker": "Your team",
        "title": team_name,
        "sub": views::team_line(w, me),
        "colors": colors,
        "go": { "screen": "team", "args": me.json(), "label": "Team page" },
        "stat": rec,
        "stat_label": views::record_note(w, me),
    }));

    // 9b: tracked players.
    let tracked = desk::my_players(w)["rows"].as_array().cloned().unwrap_or_default();

    // 9c: storylines as posters: your team, your rivals, your people.
    let rival_names: Vec<Named> = rivals.iter().map(|&t| Named::new(w, t)).collect();
    let mut stories = Vec::new();
    for (d, e) in &recent {
        if stories.len() >= 4 {
            break;
        }
        let about = yours(e) || rival_names.iter().any(|n| n.is_in(&e.text));
        if !about || e.loud < Loudness::Medium && !yours(e) {
            continue;
        }
        stories.push(json!({
            "scene": scene(e),
            "kicker": kicker(e),
            "date": date_text(*d),
            "text": tidy(&linker.event(e)),
            "loud": e.loud.name(),
            "mine": yours(e),
        }));
    }

    // Your first week as a path (sanity check H2), on top while it lasts.
    let first_week = super::first_week::path(w);

    // 9d: the next seven days and the boss's latest word. In your first
    // week its meetings are on the path, so the panel leaves them to it.
    let seat = w.seat;
    let mut week: Vec<Value> = events_in(w, today, today.add(7), |e| {
        yours(e) || (e.loud >= Loudness::Medium && seat.is_none_or(|s| s.cares(e)))
    })
    .into_iter()
    .filter(|(d, e)| first_week.is_none() || !super::first_week::on_path(w, *d, e.rule))
    .rev()
    .take(10)
    .map(|(d, e)| json!({ "date": date_text(d), "in": today.days_to(d), "text": tidy(&linker.event(e)), "mine": yours(e), "kind": kicker(e) }))
    .collect();
    if let Some(g) = views::next_game(w, me)
        && g["in"].as_i64().is_some_and(|n| n <= 7)
    {
        week.insert(
            0,
            json!({ "date": g["date"], "in": g["in"], "text": format!("{} {}{}", g["at"].as_str().unwrap_or("vs"), links::team_as(TeamRef::from_args(w, &g["opp"]["ref"]).unwrap_or(me), g["opp"]["name"].as_str().unwrap_or("")), g["name"].as_str().map_or_else(String::new, |n| format!(" · {n}"))), "mine": true, "kind": "Game" }),
        );
    } else if let Some((date, days, text)) = views::road(w, me).and_then(|_| views::next_up(w, me))
        && days <= 7
    {
        week.insert(0, json!({ "date": date, "in": days, "text": text, "mine": true, "kind": "Game" }));
    }
    let (boss_name, boss_role) = people::boss(w, me);
    let boss_mail = w.career.as_ref().and_then(|c| {
        c.desk.mails.iter().rev().find(|m| m.from == boss_name && matches!(m.head, Head::School | Head::Club))
    });
    // Your job when it isn't settled: the interim's tag, or his offer, or a
    // new deal waiting for your answer.
    let interim = w.career.as_ref().filter(|k| afm_engine::world::staff::interim::is_interim(w, k.coach)).map(|_| {
        if afm_engine::world::folk::boss_moments::offer(w).is_some() {
            "Interim head coach. The offer to take the tag off waits for your answer."
        } else {
            "Interim head coach. The athletic director decides on the job after the regular season."
        }
    });
    let deal = {
        use afm_engine::world::front_office::your_deal::{Which, table};
        table(w, Which::Home).map(|t| format!("A new deal lies on your table until {}.", date_text(t.until)))
    };
    let boss = json!({
        "job": deal.clone().or(interim.map(String::from)),
        "deal": deal.is_some(),
        "name": boss_name,
        "role": boss_role,
        "subject": boss_mail.map(|m| m.subject.clone()),
        "line": boss_mail.and_then(|m| m.body.iter().find(|l| l.len() > 40).map(|l| links::strip(l))),
        "mail": boss_mail.map(|m| m.id.to_string()),
        "date": boss_mail.map(|m| date_text(m.date)),
    });

    // 9e: the team in words, and around football.
    let words = team_words(w, me);
    let around: Vec<Value> = recent
        .iter()
        .filter(|(_, e)| {
            !yours(e) && (e.loud == Loudness::Huge || (e.loud >= Loudness::Big && seat.is_none_or(|s| s.cares(e))))
        })
        .take(8)
        .map(|(d, e)| json!({ "date": date_text(*d), "text": tidy(&linker.event(e)), "kind": kicker(e) }))
        .collect();
    let mail_rows = desk::list(w, &json!({}))["rows"]
        .as_array()
        .map(|r| r.iter().take(6).cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    json!({
        "status": status,
        "team": { "name": team_name, "colors": colors, "ref": me.json(), "record": rec, "line": views::team_line(w, me) },
        "slides": slides,
        "tracked": tracked,
        "stories": stories,
        "week": week,
        "boss": boss,
        "words": words,
        "around": around,
        "mail": mail_rows,
        // People to know first: the first week's frame under the hero, gone
        // once the week is (it stayed on Home for good before, H2).
        "know": super::first_week::first_day(w).map(|_| super::hero::know(w, me)),
        // What needs you (the open-decisions list): each with its day and
        // what happens if you leave it. In your first week the path holds
        // it, so Home shows the path in its place.
        "needs": super::needs::rows(w),
        // The other side of the desk: what you're waiting on.
        "waiting_on": crate::lane_people::holds::waiting(w),
        // Yours this week (J23): what is yours to do and not yet done,
        // each with its door. Nothing on it stops Continue.
        "levers": super::levers::row(w),
        "first_week": first_week,
        // Your energy and your next night at home (coach life CS1).
        "life": super::life::strip(w),
    })
}

/// Your team in a few sentences (9e): record, streak, last result,
/// scoring, and where it stands.
fn team_words(w: &World, t: TeamRef) -> Vec<String> {
    let mut out = Vec::new();
    let games = w.seat_games();
    let side = |g: &afm_engine::world::seat::SeatGame| match t {
        TeamRef::College(i) | TeamRef::Nfl(i) | TeamRef::HighSchool(i) | TeamRef::Other(i) => {
            usize::from(g.teams[0] != i)
        }
    };
    let season: Vec<_> =
        games.iter().filter(|g| g.date.year() == w.today.year() || g.date.days_to(w.today) < 200).collect();
    if season.is_empty() {
        let note = views::record_note(w, t);
        out.push(if note.starts_with("in ") {
            format!("No games yet this season: {} {note}.", views::record_text(w, t))
        } else {
            "No games yet this season.".to_string()
        });
    } else {
        let (mut pf, mut pa, mut won) = (0i32, 0i32, 0u32);
        for g in &season {
            let s = side(g);
            pf += g.stats.score[s];
            pa += g.stats.score[1 - s];
            won += u32::from(g.stats.score[s] > g.stats.score[1 - s]);
        }
        let n = season.len() as f64;
        out.push(format!(
            "{won}-{} in the games we have film on, scoring {:.1} a game and allowing {:.1}.",
            season.len() as u32 - won,
            pf as f64 / n,
            pa as f64 / n
        ));
        let mut streak = 0;
        let mut kind = None;
        for g in games.iter().rev() {
            let s = side(g);
            let win = g.stats.score[s] > g.stats.score[1 - s];
            if kind.is_none_or(|k| k == win) {
                kind = Some(win);
                streak += 1;
            } else {
                break;
            }
        }
        if streak >= 2 {
            out.push(format!("{} straight {}.", streak, if kind == Some(true) { "wins" } else { "losses" }));
        }
    }
    if let TeamRef::College(p) = t {
        let prog = &w.programs[p];
        out.push(format!(
            "{} in the {}; {}.",
            views::record_text(w, t),
            prog.conference,
            afm_engine::text::lower(views::prestige_words(prog.prestige_rel))
        ));
    }
    out
}

// ---- The player page (S1-S3) ----

/// The five mental attributes that matter most at a position (S2).
fn key_mental(pos: Position) -> [&'static str; 5] {
    use Position as P;
    match pos {
        P::QB => ["decisions", "anticipation", "composure", "footballIq", "communication"],
        P::RB => ["footballIq", "toughness", "composure", "competitiveness", "concentration"],
        P::WR | P::TE => ["concentration", "competitiveness", "composure", "footballIq", "physicality"],
        P::OT | P::IOL => ["footballIq", "communication", "discipline", "toughness", "physicality"],
        P::EDGE | P::DT => ["motor", "playRecognition", "physicality", "toughness", "discipline"],
        P::LB => ["playRecognition", "footballIq", "communication", "toughness", "motor"],
        P::CB | P::S => ["anticipation", "playRecognition", "concentration", "discipline", "composure"],
        P::K | P::P | P::LS => ["composure", "concentration", "discipline", "competitiveness", "footballIq"],
    }
}

fn level_name(l: Level) -> &'static str {
    match l {
        Level::HS => "High school",
        Level::FBS => "FBS",
        Level::FCS => "FCS",
        Level::SmallCollege => "Small college",
        Level::NFL => "NFL",
        #[allow(unreachable_patterns)]
        _ => "Other",
    }
}

/// His level rating as the screens get it (sanity check O3): the number
/// with the words that say where it stands, `{ "n": 89, "words": "among
/// seniors" }`, null for a pro or a player nobody of yours has seen.
fn level_rating(w: &World, k: usize) -> Value {
    level_read(w, k).map_or(Value::Null, standing_json)
}

/// A level rating for the screens, the one form every page sends (sanity
/// check O3): the screens draw it with `standing()` (`app.js`), so the
/// number never shows without its words.
pub(crate) fn standing_json(s: Standing) -> Value {
    json!({ "n": s.rating, "words": s.words() })
}

/// His level badge from your staff's read (minor bugs 49-52): your staff's
/// overall now placed on the scale of his newest season's group (his class
/// at high school, every FBS player in college), with where it stands.
/// Nothing for a pro or a player nobody of yours has seen.
pub(crate) fn level_read(w: &World, k: usize) -> Option<Standing> {
    let p = w.people.get(k)?;
    let last = p.player.history.len().checked_sub(1)?;
    let centre = reads::seen(w, k).now?.0;
    afm_engine::world::level_from_read(w, k, last, centre)
}

/// Measurables with where each was taken (S2).
/// Inches to the nearest eighth, as the combine writes them (32 3/8").
pub(crate) fn eighths(x: f64) -> String {
    let e = (x * 8.0).round() as i64;
    let (whole, part) = (e / 8, e % 8);
    match part {
        0 => format!("{whole}\""),
        4 => format!("{whole} 1/2\""),
        2 | 6 => format!("{whole} {}/4\"", part / 2),
        _ => format!("{whole} {part}/8\""),
    }
}

fn measurables(w: &World, k: usize) -> Vec<Value> {
    let p = &w.people[k];
    let b = &afm_engine::body::body_now(&p.player);
    let at = match p.stage {
        Stage::HighSchool | Stage::PrepSchool => format!("{} roster, school-listed", w.school_name(p.hs)),
        Stage::College => format!("{} spring measurements", p.college.map_or("Team", |c| w.program_name(c))),
        Stage::Away => format!("{} roster, school-listed, before he left", w.school_name(p.hs)),
        Stage::CflPool => {
            if p.player.history.is_empty() {
                "School-listed".to_string()
            } else {
                "CFL Combine".to_string()
            }
        }
        Stage::Declared | Stage::Pro | Stage::Done => {
            if p.pro.as_ref().and_then(|c| c.draft).is_some() || p.cal.combine_invite {
                "NFL combine, Indianapolis".to_string()
            } else {
                "Pro day".to_string()
            }
        }
    };
    // Minor bug 24: a high schooler's page shows what his school lists,
    // not his true body.
    let (ht, wt) = if matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::Away) {
        afm_engine::world::scouting::file::listed(&p.player)
    } else {
        (b.height, b.weight)
    };
    let mut v = vec![
        json!({ "label": "Height", "value": views::ft_in(ht), "at": at }),
        json!({ "label": "Weight", "value": format!("{:.0} lb", wt), "at": at }),
    ];
    // His recorded times (speed update S6e): his best at each event, as
    // MileSplit and the camps print them, with how each was timed.
    v.extend(times_rows(w, p));
    if matches!(p.stage, Stage::College | Stage::Declared | Stage::Pro | Stage::Done) {
        v.push(json!({ "label": "Arm", "value": eighths(b.arm), "at": at }));
        v.push(json!({ "label": "Hand", "value": eighths(b.hand), "at": at }));
        v.push(json!({ "label": "Wingspan", "value": eighths(b.wingspan), "at": at }));
    }
    let tested = matches!(p.stage, Stage::Declared | Stage::Pro | Stage::Done)
        && (p.cal.combine_invite || p.pro.as_ref().is_some_and(|c| c.draft.is_some()));
    if tested {
        let mut rng = afm_engine::rng::Rng::new(p.player.id ^ 0x00C0_FFEE);
        let c = afm_engine::body::combine(&p.player, &mut rng);
        v.push(json!({ "label": "40-yard dash", "value": format!("{:.2} s", c.forty), "at": at }));
        v.push(json!({ "label": "Bench (225)", "value": format!("{:.0} reps", c.bench), "at": at }));
        v.push(json!({ "label": "Vertical", "value": format!("{:.1} in", c.vertical), "at": at }));
        v.push(json!({ "label": "Broad jump", "value": format!("{}'{:.0}\"", (c.broad / 12.0) as u32, c.broad % 12.0), "at": at }));
        v.push(json!({ "label": "3-cone", "value": format!("{:.2} s", c.cone), "at": at }));
        v.push(json!({ "label": "Shuttle", "value": format!("{:.2} s", c.shuttle), "at": at }));
    }
    v
}

/// The height and weight a screen shows (minor bug 24): his true body for
/// your own players and anyone past high school, an outside high
/// schooler's school listing until your staff has measured him.
pub(crate) fn shown_body(w: &World, p: &afm_engine::world::Person, own: bool) -> (f64, f64) {
    let b = body_now(&p.player);
    if own || !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) || crate::reads::hs_tested(w, p.player.id)
        // An open combine's posted sheet is public (national recruiting NR11).
        || w.times.mark(p.player.id).is_some()
    {
        (b.height, b.weight)
    } else {
        afm_engine::world::scouting::file::listed(&p.player)
    }
}

/// A high schooler's best recorded time at each event (the forty and its
/// split from a laser, the 100m and 200m from the track), where and how.
pub(crate) fn times_rows(w: &World, p: &afm_engine::world::Person) -> Vec<Value> {
    use afm_engine::world::times::{At, Event, Timed};
    let all = w.times.of(p.player.id);
    let mut out = Vec::new();
    for (ev, label) in [
        (Event::Forty, "40-yard dash"),
        (Event::Split, "10-yard split"),
        (Event::M100, "100 m"),
        (Event::M200, "200 m"),
    ] {
        // Electronic first; a hand time only when there is nothing else.
        let best = |hand: bool| {
            all.iter()
                .filter(|t| t.event == ev && (t.timed == Timed::Hand) == hand)
                .min_by(|a, b| a.secs.same_cmp(&b.secs).then(b.date.0.cmp(&a.date.0)))
        };
        let Some(t) = best(false).or_else(|| best(true)) else { continue };
        let place = match t.at {
            At::Meet => "Track meet".to_string(),
            At::StateMeet => "State meet".to_string(),
            At::Camp(j) => format!("{} camp", w.program_name(j as usize)),
            At::Regional => {
                let s = afm_engine::world::combines::event_name(w, p.player.id, t.date);
                afm_engine::text::upper_first(s.trim_start_matches("the ").trim_start_matches("a "))
            }
            At::National => "National showcase finals".to_string(),
            At::School => "School-listed".to_string(),
        };
        let how = match t.timed {
            Timed::Laser => "laser",
            Timed::Fat => "fully automatic",
            Timed::Hand => "hand-timed",
        };
        let dec = if t.timed == Timed::Hand && matches!(ev, Event::M100 | Event::M200) { 1 } else { 2 };
        out.push(json!({
            "label": label,
            "value": format!("{:.*} s", dec, t.secs),
            "at": format!("{place}, {how}, {}", views::date_text(t.date)),
        }));
    }
    out
}

/// The honor teams a player made, by season: (2026, "First-team All-SEC").
fn honor_teams_of(w: &World, id: u32) -> impl Iterator<Item = (i32, String)> + '_ {
    let named = w.stats.honors.get(&id).map_or(&[][..], |h| &h.named);
    named.iter().map(|n| (n.year as i32, afm_engine::text::upper_first(&afm_engine::world::honor_teams::words(w, n))))
}

/// Every season's stat line he has: high school, college, NFL.
pub(crate) fn seasons(w: &World, k: usize) -> Vec<Value> {
    let p = &w.people[k];
    let id = p.player.id;
    let mut v = Vec::new();
    for l in &p.hs_lines {
        let g = |s: afm_engine::world::records::Stat| {
            use afm_engine::world::hs_year::HsStat as H;
            use afm_engine::world::records::Stat as S;
            let h = match s {
                S::Att => H::Att,
                S::Cmp => H::Cmp,
                S::PassYds => H::PassYds,
                S::PassTd => H::PassTd,
                S::Int => H::Int,
                S::Rush => H::Rush,
                S::RushYds => H::RushYds,
                S::RushTd => H::RushTd,
                S::Rec => H::Rec,
                S::RecYds => H::RecYds,
                S::RecTd => H::RecTd,
                S::Tackles => H::Tackles,
                S::Tfl => H::Tfl,
                S::Sacks => H::Sacks,
                S::Ints => H::Ints,
                S::Pbus => H::Pbus,
                S::FgMade => H::FgMade,
                S::FgAtt => H::FgAtt,
                _ => return 0.0,
            };
            l.get(h)
        };
        v.push(json!({
            "year": l.year, "level": "High school",
            "team": views::team_brief(w, TeamRef::HighSchool(l.school as usize)),
            "pos": l.pos.name(), "games": l.games, "line": mail::stat_line(l.pos, g),
        }));
    }
    let book = w.stats.career(id);
    let mut college: Vec<(i32, Value)> = book
        .iter()
        .map(|r| {
            (r.year as i32, json!({
                "year": r.year, "level": r.division.name(),
                "team": views::team_brief(w, TeamRef::College(r.program as usize)),
                "pos": r.pos.name(), "games": r.games, "line": mail::stat_line(r.pos, |s| r.get(s)),
                "all_america": w.stats.honors.get(&id).is_some_and(|h| h.all_america.iter().any(|a| a.0 == r.year as i32)),
                "honor_teams": honor_teams_of(w, id).filter(|n| n.0 == r.year as i32).map(|n| n.1).collect::<Vec<_>>(),
            }))
        })
        .collect();
    // A college year without games has no line in the stat book: a redshirt
    // year, or a season lost to injury. It still shows, so his years in
    // school add up to his class (Cain, 2026-11-02: an RS Sr with three
    // seasons). Only for a year the book kept lines for at his level: a
    // world's history played on the stand-in has none for anyone.
    let rows: Vec<_> =
        p.player.history.iter().filter(|h| matches!(h.level, Level::FBS | Level::FCS | Level::SmallCollege)).collect();
    // Both books end with his last finished season; his coaches' book
    // starts with the world's first season, so his rows line up from the end.
    let skip = rows.len().checked_sub(p.college_staff.len());
    for (i, &(year, prog, _, _)) in p.college_staff.iter().enumerate() {
        if book.iter().any(|r| r.year as i32 == year) || prog >= w.programs.len() {
            continue;
        }
        let division = w.programs[prog].division;
        if !w.stats.year(year).iter().any(|r| r.division == division) {
            continue;
        }
        let h = skip.map(|s| rows[s + i]);
        let line = match h {
            Some(h)
                if h.playing_time == afm_engine::player::PlayingTime::Redshirt
                    && !afm_engine::world::eligibility::every_year_counts(year, division) =>
            {
                "Redshirt year: practiced, no games"
            }
            Some(h) if h.games_missed > 0 => "Did not play: hurt",
            _ => "Did not play",
        };
        college.push((
            year,
            json!({
                "year": year, "level": division.name(),
                "team": views::team_brief(w, TeamRef::College(prog)),
                "pos": h.map_or(p.player.position, |h| h.position).name(), "games": 0, "line": line,
            }),
        ));
    }
    college.sort_by_key(|c| c.0);
    v.extend(college.into_iter().map(|c| c.1));
    if let Some(c) = &p.pro {
        for s in &c.seasons {
            let line = afm_engine::world::records::from_line(&s.stats);
            v.push(json!({
                "year": s.year, "level": "NFL",
                "team": s.team.map(|t| views::team_brief(w, TeamRef::Nfl(t))),
                "pos": p.player.position.name(), "games": s.games, "starts": s.starts,
                "line": if s.games > 0 { mail::stat_line(p.player.position, |k| line[k as usize] as f64) } else { "Did not play".to_string() },
                "pro_bowl": s.pro_bowl, "all_pro": s.all_pro, "awards": s.awards,
            }));
            // His playoff games on their own row, as the league keeps them.
            if let Some(po) = s.playoffs.as_ref() {
                let line = afm_engine::world::records::from_line(po);
                v.push(json!({
                    "year": s.year, "level": "NFL playoffs",
                    "team": s.team.map(|t| views::team_brief(w, TeamRef::Nfl(t))),
                    "pos": p.player.position.name(), "games": po.games, "starts": s.playoff_starts,
                    "line": mail::stat_line(p.player.position, |k| line[k as usize] as f64),
                }));
            }
        }
    }
    // Seasons in the other leagues (the CFL, arena football, the spring
    // leagues), in the order played.
    let others = crate::lane_money::other_career_rows(w, k);
    if !others.is_empty() {
        v.extend(others);
        v.sort_by_key(|r| r["year"].as_i64().unwrap_or(0));
    }
    v
}

/// His lines in your kept games (the game logs and splits, S3).
fn game_logs(w: &World, id: u32) -> (Vec<Value>, Vec<Value>) {
    let mut logs = Vec::new();
    let (mut home, mut away, mut neutral) = ([0f64; 4], [0f64; 4], [0f64; 4]);
    for (k, g) in w.seat_games().iter().enumerate() {
        let at_neutral = w.game_neutral(g);
        for side in 0..2 {
            let Some(l) = g.stats.players[side].get(&id) else { continue };
            let opp = &g.names[1 - side];
            let (us, them) = (g.stats.score[side], g.stats.score[1 - side]);
            let mut parts = Vec::new();
            if l.att > 0 {
                parts.push(format!("{}/{}, {:.0} yds, {} TD, {} INT", l.cmp, l.att, l.pass_yds, l.pass_td, l.int));
            }
            if l.rush > 0 {
                parts.push(format!("{} car, {:.0} yds, {} TD", l.rush, l.rush_yds, l.rush_td));
            }
            if l.targets > 0 {
                parts.push(format!("{} rec, {:.0} yds, {} TD", l.rec, l.rec_yds, l.rec_td));
            }
            if l.tackles + l.assists > 0 || l.sacks > 0.0 || l.ints > 0 {
                parts.push(format!("{} tkl, {:.1} sk, {} INT", l.tackles + l.assists, l.sacks, l.ints));
            }
            let yards = l.pass_yds + l.rush_yds + l.rec_yds;
            let tds = (l.pass_td + l.rush_td + l.rec_td) as f64;
            let split = if at_neutral {
                &mut neutral
            } else if side == 0 {
                &mut home
            } else {
                &mut away
            };
            split[0] += 1.0;
            split[1] += yards;
            split[2] += tds;
            split[3] += (l.tackles + l.assists) as f64;
            logs.push(json!({
                "index": k, "date": date_text(g.date), "opp": format!("{} {opp}", if side == 0 || at_neutral { "vs" } else { "at" }),
                "result": format!("{} {us}-{them}", if us > them { "W" } else if us < them { "L" } else { "T" }),
                "line": if parts.is_empty() { "Played".to_string() } else { parts.join(" · ") },
            }));
        }
    }
    logs.reverse();
    let split = |name: &str, s: [f64; 4]| json!({ "name": name, "games": s[0], "yards": if s[0] > 0.0 { s[1] / s[0] } else { 0.0 }, "td": s[2], "tackles": if s[0] > 0.0 { s[3] / s[0] } else { 0.0 } });
    let mut splits = if logs.is_empty() { Vec::new() } else { vec![split("Home", home), split("Away", away)] };
    if neutral[0] > 0.0 {
        splits.push(split("Neutral", neutral));
    }
    (logs, splits)
}

/// The seasons he played for you, and the contacts you logged (S3).
fn with_you(w: &World, k: usize) -> Value {
    let Some(c) = &w.career else { return Value::Null };
    let p = &w.people[k];
    let id = p.player.id;
    let mut seasons: Vec<Value> = p
        .college_staff
        .iter()
        .filter(|s| s.2 == Some(c.coach))
        .map(|s| json!({ "year": s.0, "team": views::team_brief(w, TeamRef::College(s.1)) }))
        .collect();
    if let Some(pro) = &p.pro
        && let Some(TeamRef::Nfl(t)) = views::mine(w)
    {
        seasons.extend(
            pro.seasons
                .iter()
                .filter(|s| s.team == Some(t) && s.year >= c.started.year())
                .map(|s| json!({ "year": s.year, "team": views::team_brief(w, TeamRef::Nfl(t)) })),
        );
    }
    let contacts: Vec<Value> = c
        .desk
        .contacts
        .iter()
        .rev()
        .filter(|x| x.kind == 0 && x.id == id)
        .take(20)
        .map(|x| json!({ "date": date_text(x.date), "what": x.what }))
        .collect();
    json!({ "seasons": seasons, "contacts": contacts, "listed": desk::is_listed(w, id) })
}

/// His recruitment (S3): stars, offers with their days, visits, the commit.
fn recruiting(w: &World, k: usize) -> Value {
    let p = &w.people[k];
    let cal = &p.cal;
    let mut offers: Vec<Value> = cal
        .early_offers
        .iter()
        .map(|&(j, d)| json!({ "team": views::team_brief(w, TeamRef::College(j)), "date": date_text(d) }))
        .collect();
    for &o in &cal.offers {
        if !cal.early_offers.iter().any(|x| x.0 == o) {
            offers.push(json!({ "team": views::team_brief(w, TeamRef::College(o)), "date": Value::Null }));
        }
    }
    let visits: Vec<Value> = cal
        .visits
        .iter()
        .map(|&(j, d, v)| {
            json!({ "team": views::team_brief(w, TeamRef::College(j)), "date": date_text(d), "kind": match v {
                afm_engine::world::Visit::Official => "Official visit",
                afm_engine::world::Visit::Unofficial => "Unofficial visit",
                afm_engine::world::Visit::DropIn => "Coach drop-in",
                #[allow(unreachable_patterns)]
                _ => "Contact",
            } })
        })
        .collect();
    json!({
        "stars": p.stars,
        "camp_stars": p.camp_stars,
        "class_of": p.class_of,
        "offers": offers,
        "visits": visits,
        "commit": cal.commit.map(|(j, d, walk)| json!({ "team": views::team_brief(w, TeamRef::College(j)), "date": date_text(d), "walk_on": walk })),
        "signed": cal.signed.map(|s| json!({ "team": views::team_brief(w, TeamRef::College(s.program)), "date": date_text(s.date), "early": s.early_enrollee })),
        "all_state": match cal.all_state { 2 => Some("First-team all-state"), 1 => Some("All-state honorable mention"), _ => None },
        "test": cal.test_score,
    })
}

/// Where else he could play (S2): your staff's read of him at the
/// positions it reads him best at, from his file (minor bug 54); his listed
/// position only while nobody of yours has seen him.
fn position_fit(w: &World, k: usize) -> Vec<Value> {
    let p = &w.people[k];
    let s = reads::seen(w, k);
    if s.positions.is_empty() {
        return vec![json!({ "pos": p.player.position.name(), "read": Value::Null, "now": true })];
    }
    s.positions
        .iter()
        .map(|&(pos, (lo, hi))| json!({ "pos": pos.name(), "read": [lo, hi], "now": pos == p.player.position }))
        .collect()
}

/// Why he stands where he does in the coming draft: the four parts of the
/// public's grade (`draft_case`).
fn draft_case(w: &World, k: usize) -> Value {
    afm_engine::world::draft_case::of(w, k).map_or(Value::Null, |c| {
        // The season they judge, which may still be waiting for its bowl.
        let season = afm_engine::world::production::last_line(w, w.people[k].player.id).map(
            |(year, pos, line)| json!({ "year": year, "line": mail::stat_line(pos, |s| f64::from(line[s as usize])) }),
        );
        json!({
            "year": c.year, "pos": c.position.name(), "place": c.place, "class": c.class,
            "at_spot": c.at_spot, "spot": c.spot, "film": c.film, "made": c.made, "body": c.body,
            "room": c.room, "by_age": c.by_age, "on_film": c.on_film, "clean": c.clean, "season": season,
        })
    })
}

/// How long he'll last, in the words of the people who see him, beside the
/// age the usual man at his position starts to fade.
fn lasts(w: &World, k: usize) -> Value {
    use afm_engine::world::scouting::lasts as sl;
    let Some(r) = sl::read(w, k) else { return Value::Null };
    let p = &w.people[k].player;
    let qb = p.position == afm_engine::positions::Position::QB;
    json!({
        "words": r.words, "way": r.way, "men": sl::men(p.position),
        "fade": if qb { "start to lose their throws" } else { "start to lose a step" },
        "age": sl::usual_age(p.position, w.open_development()),
        "signs": r.signs.iter().map(|s| json!({ "who": s.who, "text": s.text, "way": s.way })).collect::<Vec<_>>(),
    })
}

/// Where he comes from (open careers): what he did before high school, the
/// points each part put him ahead or behind the typical boy at 14, and what
/// is left of it today.
fn roots(w: &World, k: usize) -> Value {
    use afm_engine::training::sports::Sport;
    use afm_engine::world::background::Bloodline;
    use afm_engine::world::legacy::and_list;
    let p = &w.people[k];
    let Some(past) = p.player.learning.as_ref().map(|l| l.past()).filter(|x| x.known()) else { return Value::Null };
    let boy = matches!(p.stage, Stage::HighSchool | Stage::PrepSchool);
    let mut rows: Vec<Value> = Vec::new();
    // Whole points, so the start on the card is the sum of its rows.
    let mut start = 0;
    let mut row = |text: String, points: f64| {
        let points = points.round() as i32;
        start += points;
        rows.push(json!({ "text": text, "points": points }));
    };
    let began = past.began();
    row(
        match began {
            0..=9 => format!("He began tackle football at {began}, earlier than most."),
            10..=11 => format!("He began tackle football at {began}, about when most do."),
            12..=13 => format!("He began tackle football at {began}, later than most."),
            14 => "He first played tackle football in high school.".into(),
            _ => format!("He took up football at {began}, after another sport."),
        },
        past.years(),
    );
    if began < 14 {
        let good = past.coaches();
        let words = match good {
            x if x >= 0.5 => "His youth coaches were better than most.",
            x if x <= -0.5 => "His youth coaches taught him less than most do.",
            _ => "His youth coaches were about as good as most.",
        };
        row(words.into(), good);
    }
    match past.father() {
        Bloodline::NflPlayer => row("His father played in the NFL.".into(), past.family()),
        Bloodline::CollegePlayer => row("His father played in college.".into(), past.family()),
        Bloodline::None => {}
    }
    let sports: Vec<Sport> = past.sports().all().collect();
    if !sports.is_empty() {
        let does: Vec<String> = sports
            .iter()
            .map(|s| {
                match (s, boy) {
                    (s, true) => s.does(),
                    (Sport::Basketball, _) => "played basketball",
                    (Sport::Wrestling, _) => "wrestled",
                    (Sport::Track, _) => "ran track",
                    (Sport::Baseball, _) => "played baseball",
                    (Sport::Throws, _) => "threw the shot",
                }
                .to_string()
            })
            .collect();
        let taught: Vec<String> = Attr::ALL
            .into_iter()
            .filter(|&a| sports.iter().any(|&s| afm_engine::roots::shares(s, a)) && weight(p.player.position, a) > 0.0)
            .map(|a| a.label().to_string())
            .collect();
        let when = if boy { "" } else { " in high school" };
        let gave = if taught.is_empty() { String::new() } else { format!(", which taught him {}", and_list(&taught)) };
        row(format!("He also {}{when}{gave}. It took time from football.", and_list(&does)), past.split());
    }
    // The same share of it is left as of his real start.
    let real = past.at_start();
    let kept = if real == 0.0 { 0.0 } else { past.left(f64::from(p.age_on(w.today))) / real };
    json!({ "rows": rows, "start": start, "from": began.max(14), "left": (f64::from(start) * kept).round() as i32 })
}

/// How his football ended, for the head of his page: the last line of his
/// story, and why nobody drafted him when that is said just before it.
/// None while he plays.
fn ended(p: &afm_engine::world::Person) -> Option<String> {
    if p.stage != Stage::Done {
        return None;
    }
    let last = p.notes.last()?.to_string();
    let why = p.notes.iter().rev().nth(1).filter(|n| n.starts_with("Nobody drafted him."));
    Some(why.map_or(last.clone(), |n| format!("{n} {last}")))
}

pub fn profile(w: &World, id: u32) -> Result<Value, String> {
    let mut v = views::player(w, id)?;
    let k = views::person_index(w, id).ok_or("That player is no longer in football.")?;
    let p = &w.people[k];
    let team = views::team_of(w, p);
    let mental: Vec<Value> = key_mental(p.player.position)
        .iter()
        .filter_map(|key| {
            v["groups"]
                .as_array()?
                .iter()
                .flat_map(|g| g["attrs"].as_array().into_iter().flatten())
                .find(|a| a["key"] == *key)
                .cloned()
        })
        .collect();
    let (logs, splits) = game_logs(w, id);
    let honors = w.stats.honors.get(&id).map(|h| {
        json!({
            "awards": h.awards.iter().map(|(y, a)| json!({ "year": y, "award": a })).collect::<Vec<_>>(),
            // Honors from before the teams were kept, beside the teams.
            "all_america": h.all_america.iter().filter(|(y, _)| !h.named.iter().any(|n| n.nation && n.year as i32 == *y)).map(|(y, d)| json!({ "year": y, "division": d.name() })).collect::<Vec<_>>(),
            "all_conference": (h.all_conference as usize).saturating_sub(h.named.iter().filter(|n| !n.nation && n.division != afm_engine::world::data::Division::JUCO).count()),
            "teams": honor_teams_of(w, id).map(|(y, what)| json!({ "year": y, "what": what })).collect::<Vec<_>>(),
            "hall": h.inducted,
        })
    });
    // His league's, his state's and the junior colleges' awards.
    let others: Vec<Value> =
        won::of_player(w, id).map(|x| json!({ "year": x.year, "award": won::words(w, x) })).collect();
    let nfl_awards: Vec<Value> =
        w.nfl_book.awards.iter().filter(|a| a.2 == id).map(|a| json!({ "year": a.0, "award": a.1 })).collect();
    let stories: Vec<String> = p.notes.iter().rev().take(40).map(|s| s.to_string()).collect();
    v["jersey"] = json!(team.and_then(|t| people::jersey(w, t, k)));
    // The name he goes by, wherever he shows (stories, A14).
    v["nick"] = json!(w.nickname_of(id));
    v["level_rating"] = level_rating(w, k);
    // The truth behind his reads, only while the truth switch is lifted:
    // the page holds both, so its Truth switch flips with no new call. A
    // normal career's page carries no truth key at all.
    let truth = crate::truth::full(w, k);
    if !truth.is_null() {
        v["truth"] = truth;
    }
    // When he can sign with your team and his first day with it (Cain, 2026-11-15).
    v["joining"] = json!(crate::joining::line(w, id));
    v["measurables"] = json!(measurables(w, k));
    v["key_mental"] = json!(mental);
    v["fit"] = json!(position_fit(w, k));
    v["seasons"] = json!(seasons(w, k));
    if let Some(c) = p.pro.as_deref() {
        v["pro"]["finance"] = super::player_money::profile(w, k, c, p.stage);
    }
    // How he came to his club or school, and his earlier moves.
    v["journey"] = super::journey::player(w, k);
    v["game_logs"] = json!(logs);
    v["splits"] = json!(splits);
    v["honors"] = json!(honors);
    v["other_awards"] = json!(others);
    v["nfl_awards"] = json!(nfl_awards);
    v["with_you"] = with_you(w, k);
    v["draft_case"] = draft_case(w, k);
    v["roots"] = roots(w, k);
    v["lasts"] = lasts(w, k);
    v["recruiting"] = recruiting(w, k);
    v["stage"] = json!(format!("{:?}", p.stage));
    v["listed"] = json!(desk::is_listed(w, id));
    // Your own college player: what a cut would do (minor bug 60).
    // His planned cut, yours alone to see (summer start, lane SS4).
    v["planned_cut"] = {
        use afm_engine::world::front_office::planned;
        json!(planned::of(w, planned::Who::Player(id)).map(|p| crate::lane_planned::row(w, p)))
    };
    v["college_cut"] = json!(afm_engine::world::front_office::college::cut_words(w, id).ok());
    // Every move that fits him for your seat (minor bugs 62-63).
    let moves = super::moves::player(w, id);
    v["cut_button"] = json!(super::moves::cut_button(w, id, &moves));
    v["moves"] = json!(moves);
    v["career_story"] = json!(stories);
    v["ended"] = json!(ended(p));
    // What you changed on him by hand in the editor, for the note at the
    // top of his page (`editor::touched`).
    v["edited"] = afm_engine::world::editor::touched(w, id);
    v["initials"] = json!(p.name.split_whitespace().filter_map(|s| s.chars().next()).take(2).collect::<String>());
    v["colors"] = match team {
        Some(t) => json!(views::team_colors(w, t)),
        // A club in another league lights the page in its colours.
        None => v["team"]["colors"].clone(),
    };
    v["level_name"] = json!(p.player.history.last().map(|h| level_name(h.level)));
    v["positions_detail"] = json!(
        p.player
            .position_history
            .iter()
            .map(|(age, pos)| json!({ "age": age, "pos": pos.name(), "where": "" }))
            .collect::<Vec<_>>()
    );
    Ok(v)
}

// ---- Hover cards (L5) ----

/// A player's stat lines for his hover card and the compare table: the last
/// season filed, named by its year, and the season being played so far.
/// A college season is filed only when its title game finishes, and an NFL
/// season's regular season when it is booked on Black Monday, so in between
/// the line so far is its own row (`records::season_so_far`), never passed
/// off as last season's. A pro's own seasons come before his college ones.
fn season_lines(w: &World, k: usize) -> Value {
    let p = &w.people[k];
    let id = p.player.id;
    let open = afm_engine::world::records::season_so_far(w, id);
    let college = || w.stats.career(id).last().map(|r| (r.year as i32, mail::stat_line(r.pos, |s| r.get(s))));
    let pro = || {
        let open_pro = open.as_ref().filter(|o| o.level == CalLevel::Nfl).map(|o| o.year);
        p.pro.as_ref().and_then(|c| c.seasons.iter().rev().find(|s| s.games > 0 && Some(s.year) != open_pro)).map(|s| {
            let line = afm_engine::world::records::from_line(&s.stats);
            (s.year, mail::stat_line(p.player.position, |k| line[k as usize] as f64))
        })
    };
    let last = if p.stage == Stage::Pro { pro().or_else(college) } else { college().or_else(pro) };
    let now = open.map(|o| {
        let tail = match o.level {
            CalLevel::College if views::team_of(w, p).is_some_and(|t| t.plays_bowls(w)) => "bowls and playoffs to come",
            _ => "the rest of the season and the playoffs to come",
        };
        (format!("{}, so far ({tail})", o.year), mail::stat_line(o.pos, |s| o.stats[s as usize] as f64))
    });
    json!({
        "last": last.as_ref().map(|l| &l.1), "last_label": last.as_ref().map(|l| format!("{} season", l.0)),
        "now": now.as_ref().map(|n| &n.1), "now_label": now.as_ref().map(|n| &n.0),
    })
}

pub fn peek(w: &World, args: &Value) -> Result<Value, String> {
    let kind = args.get("kind").and_then(Value::as_str).unwrap_or("");
    let num = args.get("id").and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())));
    match kind {
        "player" => {
            let id = num.ok_or("Missing id.")? as u32;
            let k = views::person_index(w, id).ok_or("No longer in football.")?;
            let p = &w.people[k];
            let team = views::team_of(w, p);
            let own = team.is_some_and(|t| views::is_mine(w, t));
            let lines = season_lines(w, k);
            Ok(json!({
                "kind": "player", "id": id, "name": p.name, "pos": p.player.position.name(), "age": p.age_on(w.today),
                "class": views::class_text(w, p), "spent": crate::views::spent(w, p), "team": team.map(|t| views::team_brief(w, t)), "where": views::where_now(w, p),
                "ht": views::ft_in(shown_body(w, p, own).0), "wt": shown_body(w, p, own).1.round(), "stars": p.stars,
                "read": reads::overall(w, k).json(), "yours": reads::mine(w, k).json(),
                "level_rating": level_rating(w, k), "last": lines["last"], "last_label": lines["last_label"], "now": lines["now"], "now_label": lines["now_label"], "status": views::status_text(w, p),
                "listed": desk::is_listed(w, id), "noted": desk::has_note(w, id),
                "jersey": team.and_then(|t| people::jersey(w, t, k)),
                "initials": p.name.split_whitespace().filter_map(|s| s.chars().next()).take(2).collect::<String>(),
                "own": own,
                "moves": super::moves::player(w, id),
            }))
        }
        "coach" => {
            let c = num.ok_or("Missing id.")? as usize;
            let v = views::coach(w, c)?;
            Ok(
                json!({ "kind": "coach", "id": c, "name": v["name"], "age": v["age"], "reputation": v["reputation"], "job": v["job"], "titles": v["titles"], "came_up": v["came_up"] }),
            )
        }
        // A team's hover card comes asked by the team's own kind.
        "team" | "nfl" | "college" | "hs" => {
            let t = TeamRef::from_args(w, args)?;
            let mut v = views::team_brief(w, t);
            v["kind"] = json!("team");
            v["record"] = json!(views::record_text(w, t));
            v["line"] = json!(views::team_line(w, t));
            v["coach"] = json!(match t {
                TeamRef::College(p) => w.programs[p].head_coach.map(|c| w.coaches[c].name.clone()),
                TeamRef::HighSchool(h) => w.high_schools[h].coach.map(|c| w.coaches[c].name.clone()),
                TeamRef::Nfl(i) => w
                    .coaches
                    .iter()
                    .find(|c| c.job.is_some_and(|j| j.employer == Employer::Nfl(i) && j.role == Role::HeadCoach))
                    .map(|c| c.name.clone()),
                TeamRef::Other(f) => afm_engine::world::pro::other::head_coach(w, f).map(|c| w.coaches[c].name.clone()),
            });
            v["next"] = views::next_game(w, t).unwrap_or(Value::Null);
            Ok(v)
        }
        // A club in another league (later extras X7).
        "other" => {
            let fr = num.ok_or("Missing id.")? as usize;
            let t = crate::lane_money::league_team(w, fr)?;
            let mut v = t["team"].clone();
            v["kind"] = json!("team");
            v["line"] =
                json!(format!("{} · {}", t["league"]["name"].as_str().unwrap_or(""), t["city"].as_str().unwrap_or("")));
            v["record"] =
                t["record"]["text"].as_str().map_or(Value::Null, |r| json!(format!("{r} in {}", t["record"]["year"])));
            v["coach"] = t["staff"].get(0).map_or(Value::Null, |c| c["name"].clone());
            v["next"] = t["upcoming"].get(0).cloned().unwrap_or(Value::Null);
            Ok(v)
        }
        "game" => {
            let k = num.ok_or("Missing index.")? as usize;
            let g = w.seat_games().get(k).ok_or("That game is not kept.")?;
            Ok(
                json!({ "kind": "game", "index": k, "date": date_text(g.date), "names": g.names, "score": g.stats.score }),
            )
        }
        _ => Err("Nothing to show.".into()),
    }
}

// ---- Search everything (S6) ----
// Screens are found on the screens' side, from the sidebar's table
// (`app/ui/nav.js`, `navFind`), which knows the seat's screens and tabs.

/// How many players the bar lists, and how many matches it only counts.
const FIND_PLAYERS: usize = 12;

pub fn find(w: &World, q: &str) -> Value {
    let q = q.trim();
    if q.chars().count() < 2 {
        return json!({ "groups": [] });
    }
    let ql = q.to_lowercase();
    let hit = |s: &str| has_ci(s, &ql);
    let mut groups = Vec::new();
    // Players: active first, then by stars and age. Every person in the
    // world is looked at on each keystroke (over a million in a full world),
    // so nothing here allocates per person and only the best twelve are kept
    // (`textfind`), where it once lower-cased every name three times and
    // sorted every match.
    let mut best = Best::new(FIND_PLAYERS);
    for (k, p) in w.people.iter().enumerate() {
        if !hit(&p.name) {
            continue;
        }
        let mut s = if p.stage == Stage::Done { 0 } else { 100 };
        if starts_ci(&p.name, &ql) {
            s += 50;
        }
        if views::team_of(w, p).is_some_and(|t| views::is_mine(w, t)) {
            s += 200;
        }
        if desk::is_listed(w, p.player.id) {
            s += 150;
        }
        s += p.stars as i32 * 5;
        best.offer(s, k);
    }
    let matched = best.seen();
    let players: Vec<Value> = best
        .into_items()
        .into_iter()
        .map(|k| {
            let p = &w.people[k];
            json!({ "kind": "player", "id": p.player.id, "name": p.name, "sub": format!("{} · {} · {}", p.player.position.name(), views::where_now(w, p), views::class_text(w, p)) })
        })
        .collect();
    if !players.is_empty() {
        groups.push(json!({ "name": "Players", "items": players, "more": matched.saturating_sub(FIND_PLAYERS) }));
    }
    let coaches: Vec<Value> = w
        .coaches
        .iter()
        .enumerate()
        .filter(|(_, c)| hit(&c.name))
        .take(8)
        .map(|(i, c)| {
            let job = views::coach(w, i).ok().and_then(|v| v["job"].as_object().map(|j| format!("{} {}", j.get("name").and_then(Value::as_str).unwrap_or(""), j.get("role").and_then(Value::as_str).unwrap_or(""))));
            json!({ "kind": "coach", "id": i, "name": c.name, "sub": job.or_else(|| afm_engine::world::staff::roads::words(w, i)).unwrap_or_else(|| "Out of coaching".into()) })
        })
        .collect();
    if !coaches.is_empty() {
        groups.push(json!({ "name": "Coaches", "items": coaches }));
    }
    let mut teams: Vec<Value> = Vec::new();
    for p in &w.programs {
        if hit(w.program_name(p.id)) {
            teams.push(json!({ "kind": "team", "ref": TeamRef::College(p.id).json(), "name": w.program_name(p.id), "sub": format!("{} · {}", p.division.name(), p.conference), "colors": views::team_colors(w, TeamRef::College(p.id)) }));
        }
    }
    for i in 0..w.nfl.len() {
        let n = w.nfl_team_name(i);
        if hit(&n) {
            teams.push(json!({ "kind": "team", "ref": TeamRef::Nfl(i).json(), "name": n, "sub": "NFL", "colors": views::team_colors(w, TeamRef::Nfl(i)) }));
        }
    }
    let mut schools = 0;
    for h in &w.high_schools {
        if schools < 8 && hit(w.school_name(h.id)) {
            schools += 1;
            teams.push(json!({ "kind": "team", "ref": TeamRef::HighSchool(h.id).json(), "name": w.school_name(h.id), "sub": format!("High school · {}, {}", h.town, w.states[h.state].code) }));
        }
    }
    teams.truncate(12);
    if !teams.is_empty() {
        groups.push(json!({ "name": "Teams and schools", "items": teams }));
    }
    // Towns: high schools and colleges in a town.
    let mut towns: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for h in &w.high_schools {
        if towns.len() >= 6 {
            break;
        }
        if hit(&h.town) && seen.insert((h.town.clone(), h.state)) {
            let code = &w.states[h.state].code;
            towns.push(json!({ "kind": "finder", "name": format!("{}, {code}", h.town), "sub": "Players from this town", "args": { "filters": [{ "field": "town", "op": "=", "value": format!("{}, {code}", h.town) }] } }));
        }
    }
    if !towns.is_empty() {
        groups.push(json!({ "name": "Towns", "items": towns }));
    }
    let games: Vec<Value> = w
        .seat_games()
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, g)| g.names.iter().any(|n| hit(n)))
        .take(5)
        .map(|(k, g)| json!({ "kind": "game", "index": k, "name": w.game_line(g), "sub": date_text(g.date) }))
        .collect();
    if !games.is_empty() {
        groups.push(json!({ "name": "Games", "items": games }));
    }
    let mut records: Vec<Value> = Vec::new();
    // The books in one order: the first six hits are the same each search,
    // not whichever the store's hash map hands out first.
    let mut books: Vec<_> = w.stats.books.iter().collect();
    books.sort_by(|a, b| a.0.cmp(b.0));
    for ((scope, book), list) in books {
        if records.len() >= 6 {
            break;
        }
        let Scope::Division(d) = scope else { continue };
        let book_hit = hit(&book_name(*book));
        for e in list.iter().take(3) {
            if book_hit || hit(&e.name) {
                records.push(json!({ "kind": "history", "name": format!("{} · {}", e.name, book_name(*book)), "sub": format!("{} record · {} in {}", d.name(), fmt_book(*book, e.value), e.year), "args": { "tab": "records", "division": d.name() } }));
                break;
            }
        }
    }
    if !records.is_empty() {
        groups.push(json!({ "name": "Records", "items": records }));
    }
    let notes: Vec<Value> = desk::notes(w)["notes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|n| n["text"].as_str().is_some_and(hit))
        .take(5)
        .map(|n| json!({ "kind": "note", "name": n["text"], "sub": format!("{} · {}", n["date"].as_str().unwrap_or(""), n["page"].as_str().unwrap_or("")), "about": n["about"] }))
        .collect();
    if !notes.is_empty() {
        groups.push(json!({ "name": "Your notes", "items": notes }));
    }
    // Newest first, stopping at the fifth (not the whole inbox's list).
    let mails: Vec<Value> = desk::find(w, q, 5)
        .into_iter()
        .map(|m| json!({ "kind": "mail", "id": m["id"], "name": m["subject"], "sub": format!("{} · {}", m["from"].as_str().unwrap_or(""), m["day"].as_str().unwrap_or("")) }))
        .collect();
    if !mails.is_empty() {
        groups.push(json!({ "name": "Mail", "items": mails }));
    }
    json!({ "groups": groups })
}

fn book_name(b: Book) -> String {
    match b {
        Book::Season(i) => format!("Season {}", RECORD_STATS.get(i).map_or("record", |s| s.name())),
        Book::Career(i) => format!("Career {}", RECORD_STATS.get(i).map_or("record", |s| s.name())),
        Book::Streak(i) => STREAKS.get(i).map_or("Streak".to_string(), |s| s.to_string()),
        Book::WinStreak => "Consecutive wins".to_string(),
        Book::Game(_) | Book::RateSeason(_) | Book::RateCareer(_) => afm_engine::text::upper_first(&b.name()),
    }
}

/// A record's number as the books print it: yards and counts whole, sacks
/// and tackles for loss in halves (bug 36: "4695.9 yards").
fn fmt_value(v: f64) -> String {
    format!("{v:.0}")
}

fn fmt_halves(v: f64) -> String {
    let h = (v * 2.0).round() / 2.0;
    if h.fract() == 0.0 { format!("{h:.0}") } else { format!("{h:.1}") }
}

fn fmt_book(b: Book, v: f64) -> String {
    let stat = match b {
        Book::Season(i) | Book::Career(i) => RECORD_STATS.get(i).copied(),
        _ => None,
    };
    match stat {
        Some(afm_engine::world::records::Stat::Sacks | afm_engine::world::records::Stat::Tfl) => fmt_halves(v),
        _ => fmt_value(v),
    }
}

// ---- Compare (S8) ----

pub fn compare(w: &World, args: &Value) -> Value {
    let ids: Vec<u32> = args
        .get("ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_u64().map(|x| x as u32)).take(5).collect())
        .unwrap_or_default();
    let all = args.get("all").and_then(Value::as_bool).unwrap_or(false);
    let at: Vec<(u32, usize)> = ids.iter().filter_map(|&id| Some((id, views::person_index(w, id)?))).collect();
    // The skills shown: by default only those in play at the compared men's
    // positions, the same list the player page's Attributes tab uses
    // (`attrs::in_play`); men at different spots show every skill in play
    // at any of them. `all` shows all 67.
    let mut spots: Vec<Position> = Vec::new();
    for &(_, k) in &at {
        let pos = w.people[k].player.position;
        if !spots.contains(&pos) {
            spots.push(pos);
        }
    }
    let shown: std::collections::HashSet<&'static str> =
        spots.iter().flat_map(|&p| crate::lane_ratings::attrs::in_play(p)).map(|a| a.key()).collect();
    let mut total = 0;
    let players: Vec<Value> = at
        .iter()
        .filter_map(|&(id, k)| {
            let v = views::player(w, id).ok()?;
            let lines = season_lines(w, k);
            let groups: Vec<Value> = v["groups"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|g| {
                    let attrs: Vec<Value> = g["attrs"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|t| all || t["key"].as_str().is_some_and(|key| shown.contains(key)))
                        .cloned()
                        .collect();
                    (!attrs.is_empty()).then(|| json!({ "name": g["name"], "attrs": attrs }))
                })
                .collect();
            total = v["groups"].as_array().into_iter().flatten().map(|g| g["attrs"].as_array().map_or(0, Vec::len)).sum();
            Some(json!({
                "id": id, "name": v["name"], "pos": v["pos"], "age": v["age"], "team": v["team"], "class": v["class"],
                "ht": v["ht"], "wt": v["wt"], "stars": v["stars"], "ovr": v["ovr"], "groups": groups, "mine": v["mine"], "yours": v["yours"],
                "level_rating": level_rating(w, k),
                "last": lines["last"], "last_label": lines["last_label"], "now": lines["now"], "now_label": lines["now_label"],
            }))
        })
        .collect();
    json!({
        "players": players,
        "all": all,
        "spots": spots.iter().map(|p| p.name()).collect::<Vec<_>>(),
        "in_play": shown.len(),
        "total": total,
        "hidden": total.saturating_sub(shown.len()),
    })
}

// ---- History (records, Hall of Fame, awards, the coaching carousel, drafts) ----

pub fn history(w: &World, args: &Value) -> Value {
    let tab = args.get("tab").and_then(Value::as_str).unwrap_or("records");
    let mine_div = match views::mine(w) {
        Some(TeamRef::College(p)) => w.programs[p].division,
        _ => afm_engine::world::data::Division::FBS,
    };
    let div = args
        .get("division")
        .and_then(Value::as_str)
        .and_then(afm_engine::world::data::Division::parse)
        .unwrap_or(mine_div);
    let years: Vec<i32> = (w.options.start_year - w.options.history_years as i32..=w.year).rev().collect();
    // Which record book (minor bug 40): a level's, one of its conferences'
    // or a state's high schools'. The conferences and states that keep one.
    let mut confs: Vec<String> = w
        .stats
        .books
        .keys()
        .filter_map(|(s, _)| match s {
            Scope::Conference(d, c) if *d == div => Some(c.clone()),
            _ => None,
        })
        .collect();
    confs.sort();
    confs.dedup();
    let mut states: Vec<String> = w
        .stats
        .books
        .keys()
        .filter_map(|(s, _)| match s {
            Scope::State(k) => w.states.get(*k).map(|x| x.code.clone()),
            _ => None,
        })
        .collect();
    states.sort();
    states.dedup();
    let my_conf = match views::mine(w) {
        Some(TeamRef::College(p)) if w.programs[p].division == div => Some(w.programs[p].conference.clone()),
        _ => None,
    };
    let my_state = match views::mine(w) {
        Some(TeamRef::College(p)) => w.states.get(w.programs[p].state).map(|s| s.code.clone()),
        Some(TeamRef::HighSchool(h)) => w.states.get(w.high_schools[h].state).map(|s| s.code.clone()),
        _ => None,
    };
    let kind = args.get("book").and_then(Value::as_str).unwrap_or("level");
    let conf = args
        .get("conf")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|c| confs.contains(c))
        .or(my_conf.filter(|c| confs.contains(c)))
        .or_else(|| confs.first().cloned());
    let state = args
        .get("state")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|c| states.contains(c))
        .or(my_state.filter(|c| states.contains(c)))
        .or_else(|| states.first().cloned());
    let scope = match kind {
        "conference" if conf.is_some() => Scope::Conference(div, conf.clone().unwrap_or_default()),
        "state" if state.is_some() => state
            .as_deref()
            .and_then(|c| w.states.iter().position(|s| s.code == c))
            .map_or(Scope::Division(div), Scope::State),
        _ => Scope::Division(div),
    };
    let kind = match scope {
        Scope::Division(_) => "level",
        Scope::Conference(..) => "conference",
        Scope::State(_) => "state",
        Scope::Nfl => "nfl",
    };
    let body = match tab {
        "records" => {
            let mut books: Vec<(Book, &Vec<afm_engine::world::records::RecordEntry>)> = w
                .stats
                .books
                .iter()
                .filter(|((s, _), _)| *s == scope)
                .map(|((_, b), l)| (*b, l))
                .collect();
            books.sort_by_key(|x| x.0);
            json!(books
                .iter()
                .map(|(b, list)| json!({
                    "name": book_name(*b),
                    "rows": list.iter().take(10).enumerate().map(|(i, e)| json!({
                        // A streak is a team's: no player link, and a high
                        // school's streak names its school.
                        "rank": i + 1, "value": fmt_book(*b, e.value), "name": e.name,
                        "id": if *b == Book::WinStreak { Value::Null } else { json!(e.id) },
                        "team": if e.program < w.programs.len() {
                            Some(views::team_brief(w, TeamRef::College(e.program)))
                        } else if *b == Book::WinStreak && (e.id as usize) < w.high_schools.len() {
                            Some(views::team_brief(w, TeamRef::HighSchool(e.id as usize)))
                        } else {
                            None
                        },
                        "year": if e.from != e.year && e.from != 0 { format!("{}-{}", e.from, e.year) } else { e.year.to_string() },
                        "live": e.live,
                    })).collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>())
        }
        "nfl_records" => json!(w
            .nfl_book
            .records
            .iter()
            .map(|r| json!({ "stat": r.stat.to_string(), "career": r.career, "value": if r.stat.contains("sack") { fmt_halves(r.value) } else { fmt_value(r.value) }, "holder": r.holder, "year": r.year, "world": r.world }))
            .collect::<Vec<_>>()),
        "hall" => {
            let mut v: Vec<Value> = w
                .stats
                .hall
                .iter()
                .rev()
                // Each member links to his page (minor bug 41): a player by id,
                // a coach by his index.
                .map(|h| json!({ "year": h.year, "name": h.name, "coach": h.coach, "id": h.who.filter(|_| !h.coach), "coachId": h.who.filter(|_| h.coach), "level": format!("College Football Hall of Fame · {}", h.division.name()), "teams": h.programs.iter().map(|&p| views::team_brief(w, TeamRef::College(p))).collect::<Vec<_>>(), "why": h.why }))
                .collect();
            v.extend(w.nfl_book.hall.iter().rev().map(|h| json!({ "year": h.0, "id": h.1, "name": h.2, "pos": h.3.name(), "level": "Pro Football Hall of Fame", "why": h.4 })));
            v.extend(w.nfl_book.hall_coaches.iter().rev().map(|h| json!({ "year": h.0, "name": h.2, "coach": true, "coachId": h.1, "level": "Pro Football Hall of Fame", "why": h.3 })));
            v.sort_by_key(|x| std::cmp::Reverse(x["year"].as_i64().unwrap_or(0)));
            json!(v)
        }
        "awards" => {
            // The newest season whose awards are given (sanity check O2): the
            // college awards in December, the NFL's before the Super Bowl.
            let held = w
                .stats
                .honors
                .values()
                .flat_map(|h| h.awards.iter().map(|a| a.0))
                .chain(w.nfl_book.awards.iter().map(|a| a.0))
                .chain(w.nfl_book.coach_awards.iter().map(|a| a.0))
                .chain(w.prizes.won.iter().map(|x| x.year as i32));
            let asked = args.get("year").and_then(Value::as_i64).map(|y| y as i32);
            let year = views::newest_year(asked, held, w.season_shown(CalLevel::World));
            let mut v: Vec<Value> = Vec::new();
            for (id, h) in &w.stats.honors {
                for (y, a) in &h.awards {
                    if *y == year {
                        v.push(json!({ "award": a, "id": id, "name": h.name, "pos": h.pos.map(|p| p.name()), "level": "College" }));
                    }
                }
            }
            for a in w.nfl_book.awards.iter().filter(|a| a.0 == year) {
                v.push(json!({ "award": a.1, "id": a.2, "name": a.3, "team": views::team_brief(w, TeamRef::Nfl(a.4)), "level": "NFL" }));
            }
            // The coaches' awards (minor bug B31), linked by coach index.
            for a in w.nfl_book.coach_awards.iter().filter(|a| a.0 == year) {
                v.push(json!({ "award": a.1, "coach": true, "coachId": a.2, "name": a.3, "team": views::team_brief(w, TeamRef::Nfl(a.4)), "level": "NFL" }));
            }
            // The coaches' awards in college and high school, and the
            // high school players' (`world/prizes.rs`): the whole country's,
            // and your own league's and state's. Every league's and state's
            // are under "By award".
            for x in w.prizes.won.iter().filter(|x| x.year as i32 == year && (x.prize.national() || prizes::near(w, x))) {
                v.push(prizes::row(w, x));
            }
            v.sort_by(|a, b| a["level"].as_str().cmp(&b["level"].as_str()).then(a["award"].as_str().cmp(&b["award"].as_str())));
            json!({ "year": year, "rows": v })
        }
        "carousel" => {
            // The newest coaching cycle with a move in it (sanity check O2).
            let held = w
                .news
                .iter()
                .filter(|n| matches!(n.kind, afm_engine::world::news::NewsKind::CoachHired | afm_engine::world::news::NewsKind::CoachFired | afm_engine::world::news::NewsKind::CoachLeft | afm_engine::world::news::NewsKind::CoachExtended))
                .map(|n| n.year);
            let asked = args.get("year").and_then(Value::as_i64).map(|y| y as i32);
            let year = views::newest_year(asked, held, w.season_now());
            let names: Vec<String> = w
                .news
                .iter()
                .rev()
                .filter(|n| n.year == year && matches!(n.kind, afm_engine::world::news::NewsKind::CoachHired | afm_engine::world::news::NewsKind::CoachFired | afm_engine::world::news::NewsKind::CoachLeft | afm_engine::world::news::NewsKind::CoachExtended))
                .map(|n| n.text.clone())
                .collect();
            let lk = Linker::new(w, &names.iter().map(String::as_str).collect::<Vec<_>>(), false);
            json!({ "year": year, "rows": w.news.iter().rev().filter(|n| n.year == year && matches!(n.kind, afm_engine::world::news::NewsKind::CoachHired | afm_engine::world::news::NewsKind::CoachFired | afm_engine::world::news::NewsKind::CoachLeft | afm_engine::world::news::NewsKind::CoachExtended)).take(300).map(|n| json!({
                "date": n.date.map(date_text), "kind": format!("{:?}", n.kind).replace("Coach", ""),
                "text": lk.link_refs(&n.text, &n.refs, &n.program.map(TeamRef::College).into_iter().collect::<Vec<_>>()),
            })).collect::<Vec<_>>() })
        }
        "drafts" => {
            // The newest draft held (sanity check O2): this year's from the
            // night it is made, in place of a cutover in May.
            let held = w.people.iter().filter_map(|p| p.pro.as_ref()?.draft.map(|d| d.0));
            let asked = args.get("year").and_then(Value::as_i64).map(|y| y as i32);
            let year = views::newest_year(asked, held, w.today.year());
            let mut picks: Vec<(u32, u32, &afm_engine::world::Person, usize)> = w
                .people
                .iter()
                .filter_map(|p| p.pro.as_ref().and_then(|c| c.draft).filter(|d| d.0 == year).map(|d| (d.1, d.2, p, d.3)))
                .collect();
            picks.sort_by_key(|x| (x.0, x.1));
            json!({ "year": year, "rows": picks.iter().map(|(r, pk, p, t)| json!({
                "round": r, "pick": pk, "id": p.player.id, "name": p.name, "pos": p.player.position.name(),
                "team": views::team_brief(w, TeamRef::Nfl(*t)),
                "college": p.path.last().map(|&c| views::team_brief(w, TeamRef::College(c))),
            })).collect::<Vec<_>>() })
        }
        _ => {
            // Champions by year, each title at the level it was won at: a
            // program that moved up keeps its FCS titles as FCS (bug 293).
            let mut rows: Vec<Value> = Vec::new();
            for p in &w.programs {
                for s in p.seasons.iter().filter(|s| s.national_title) {
                    rows.push(json!({ "year": s.year, "level": views::season_division(p, s).name(), "team": views::team_brief(w, TeamRef::College(p.id)), "record": format!("{}-{}", s.wins, s.losses), "coach": s.coach.map(|c| json!({ "id": c, "name": w.coaches[c].name })) }));
                }
            }
            for (y, t) in &w.nfl_champions {
                rows.push(json!({ "year": y, "level": "NFL", "team": views::team_brief(w, TeamRef::Nfl(*t)), "record": "Super Bowl" }));
            }
            rows.sort_by_key(|x| std::cmp::Reverse(x["year"].as_i64().unwrap_or(0)));
            json!(rows)
        }
    };
    json!({ "tab": tab, "division": div.name(), "years": years, "body": body, "book": kind, "conf": conf, "state": state, "confs": confs, "states": states })
}

/// The parts there are, with dots between.
fn dotted(parts: &[Option<&str>]) -> String {
    parts.iter().flatten().copied().collect::<Vec<_>>().join(" · ")
}

// ---- Playoff brackets ----

/// A college bracket for the page: every round's games, each side a team
/// with its seed, a bye, or the game it waits for.
fn tree_json(w: &World, t: &afm_engine::world::postseason::Tree) -> Value {
    use afm_engine::world::postseason::Slot;
    let rounds: Vec<Value> = t
        .rounds
        .iter()
        .enumerate()
        .map(|(r, round)| {
            let games: Vec<Value> = round
                .ties
                .iter()
                .map(|tie| {
                    let sides: Vec<Value> = tie
                        .sides
                        .iter()
                        .enumerate()
                        .map(|(k, s)| match *s {
                            Slot::Team(x) => json!({
                                "team": views::team_brief(w, TeamRef::College(x)),
                                "seed": t.seeds.get(&x),
                                "score": tie.score.map(|p| p[k]),
                                "won": tie.won == Some(k) && !tie.bye(),
                            }),
                            Slot::Bye => json!({ "text": "Bye" }),
                            Slot::Winner(i) => {
                                let from = r.checked_sub(1).and_then(|p| t.rounds[p].ties.get(i));
                                let text = match from.map(|f| f.sides) {
                                    Some([Slot::Team(a), Slot::Team(b)]) => {
                                        format!("Winner of {} and {}", w.program_name(a), w.program_name(b))
                                    }
                                    _ => "To be decided".to_string(),
                                };
                                json!({ "text": text })
                            }
                        })
                        .collect();
                    if tie.bye() {
                        return json!({ "sides": sides, "bye": true });
                    }
                    let place = tie
                        .place
                        .as_ref()
                        .map(|p| p.text())
                        .or_else(|| tie.home.map(|h| format!("At {}", w.program_name(h))));
                    json!({ "sides": sides, "name": tie.name, "date": date_text(tie.date), "where": place })
                })
                .collect();
            json!({ "name": round.name, "games": games })
        })
        .collect();
    json!({
        "rounds": rounds,
        "pending": false,
        "champion": t.champion.map(|c| views::team_brief(w, TeamRef::College(c))),
    })
}

pub fn brackets(w: &World, args: &Value) -> Value {
    let level = args.get("level").and_then(Value::as_str).unwrap_or(match views::mine(w) {
        Some(TeamRef::Nfl(_)) => "nfl",
        Some(TeamRef::HighSchool(_)) => "hs",
        _ => "college",
    });
    match level {
        "nfl" => {
            let names = ["Wild Card", "Divisional round", "Conference championships", "Super Bowl"];
            let games = w.nfl_fixtures(None);
            let rounds: Vec<Value> = (19..=22)
                .map(|wk| {
                    let gs: Vec<Value> = games
                        .iter()
                        .filter(|g| g.week == wk)
                        .map(|g| json!({ "home": views::team_brief(w, TeamRef::Nfl(g.home)), "away": views::team_brief(w, TeamRef::Nfl(g.away)), "score": g.score, "date": g.when.map(date_text) }))
                        .collect();
                    json!({ "name": names[wk - 19], "games": gs })
                })
                .collect();
            json!({ "level": "nfl", "title": format!("{} NFL playoffs", w.nfl_season_year().unwrap_or(w.year)), "rounds": rounds })
        }
        "hs" => {
            // The state's season keeps only who is still alive, not each
            // round's pairings, so the page shows your own road through the
            // playoffs: your games after the last regular-season week.
            let Some(TeamRef::HighSchool(h)) = views::mine(w) else { return json!({ "rounds": [] }) };
            let s = &w.high_schools[h];
            let last_regular = w.hs_fixtures(h).iter().map(|f| f.date).max();
            let rounds: Vec<Value> = last_regular
                .map(|last| {
                    w.seat_games()
                        .iter()
                        .enumerate()
                        .filter(|(_, g)| g.date > last && g.date.days_to(last) > -60 && g.teams.contains(&h))
                        .enumerate()
                        .map(|(i, (k, g))| {
                            let score = [g.stats.score[0].max(0) as u32, g.stats.score[1].max(0) as u32];
                            json!({ "name": format!("Round {}", i + 1), "games": [json!({
                                "home": views::team_brief(w, TeamRef::HighSchool(g.teams[0])), "away": views::team_brief(w, TeamRef::HighSchool(g.teams[1])),
                                "score": score, "date": date_text(g.date), "page": k,
                            })] })
                        })
                        .collect()
                })
                .unwrap_or_default();
            json!({ "level": "hs", "title": format!("{} {} playoffs · your road", w.states[s.state].code, views::hs_class(w, h)), "rounds": rounds, "pending": rounds.is_empty() })
        }
        _ => {
            use afm_engine::world::data::Division;
            let div = args.get("division").and_then(Value::as_str).and_then(Division::parse).unwrap_or(
                match views::mine(w) {
                    Some(TeamRef::College(p)) => w.programs[p].division,
                    _ => Division::FBS,
                },
            );
            // This season's from the day the field is set, and last season's
            // until this season's first game.
            let now = w.playoff_trees(div, false);
            let begun = w.college_fixtures(None).iter().any(|g| g.score.is_some());
            let mut trees = if now.is_empty() && !begun { w.playoff_trees(div, true) } else { now };
            // California's bracket first for one of its schools.
            if let Some(TeamRef::College(p)) = views::mine(w) {
                trees.sort_by_key(|t| !t.seeds.contains_key(&p));
            }
            let title = |season: i32, state: bool| {
                if state {
                    format!("{season} California community college playoff")
                } else {
                    format!("{season} {} playoff", div.name())
                }
            };
            let mut shown = trees.iter().map(|t| {
                let mut v = tree_json(w, t);
                v["title"] = json!(title(t.season, t.state));
                v
            });
            let mut v = shown.next().unwrap_or_else(|| {
                let set = if div == Division::FBS {
                    format!("on {}", date_text(w.dates.selection_day))
                } else {
                    "the Sunday after the regular season".to_string()
                };
                json!({
                    "title": title(w.college_year().unwrap_or(w.year), false), "rounds": [], "pending": true,
                    "why": format!("The field is set {set}. The whole bracket shows here from then on, every round with its day and its place."),
                })
            });
            v["more"] = json!(shown.collect::<Vec<_>>());
            v["level"] = json!("college");
            v["division"] = json!(div.name());
            v
        }
    }
}

// ---- News feeds: the beat, the national desk, recruiting (the fans are
// `lane_gameday::fans`) ----

fn certainty(e: &Event) -> &'static str {
    match e.kind {
        Kind::Whisper => "Rumour",
        Kind::Breakout | Kind::Visit => "Reported",
        _ => "Confirmed",
    }
}

pub fn feed(w: &World, args: &Value) -> Value {
    let kind = args.get("kind").and_then(Value::as_str).unwrap_or("beat");
    // The fans: the town, the call-in show and the board (people topic 9).
    if kind == "fans" {
        return crate::lane_gameday::fans::feed(w);
    }
    let chain = args.get("chain").and_then(Value::as_str).unwrap_or("");
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(80) as usize;
    let me = views::mine(w);
    let yours = views::yours_test(w);
    let seat = w.seat;
    let from = w.today.add(-120);
    let rivals: Vec<Named> = match me {
        Some(t) if kind == "beat" => mail::rivals(w, t).into_iter().map(|r| Named::new(w, r)).collect(),
        _ => Vec::new(),
    };
    let keep = |e: &Event| -> bool {
        if e.kind == Kind::Slot || e.kind == Kind::Rhythm {
            return false;
        }
        match kind {
            "beat" => yours(e) || rivals.iter().any(|n| n.is_in(&e.text)),
            "national" => e.loud >= Loudness::Big,
            "recruits" => e.level == CalLevel::Recruiting,
            "level" => seat.is_none_or(|s| s.cares(e)) && e.loud >= Loudness::Medium,
            _ => true,
        }
    };
    let evs = events_in(w, from, w.today, keep);
    let texts: Vec<&str> = evs.iter().take(400).map(|(_, e)| e.text.as_str()).collect();
    let lk = Linker::new(w, &texts, matches!(me, Some(TeamRef::HighSchool(_))));
    let (paper, _) = me.map(|t| people::paper(w, t)).unwrap_or((people::NATIONAL_PAPER.to_string(), String::new()));
    // Story chains: each item's subjects (the people and teams it links);
    // an earlier item sharing one is the story so far.
    let mut items: Vec<(Value, Vec<String>)> = Vec::new();
    let mut seen_subject: HashMap<String, usize> = HashMap::new();
    for (d, e) in evs.iter().take(400) {
        let text = tidy(&lk.event(e));
        let subjects: Vec<String> = subjects_in(&text);
        if !chain.is_empty() && !subjects.iter().any(|s| s == chain) {
            continue;
        }
        let source = match kind {
            "beat" => paper.clone(),
            "recruits" => "The recruiting wire".to_string(),
            _ => people::NATIONAL_PAPER.to_string(),
        };
        // H6: a story about one of your people says why, as your staff sees it.
        let why = me.filter(|_| yours(e)).and_then(|t| {
            // One person's story only: a roundup of five commitments has no single why.
            let mut people = e.refs.iter().filter_map(|r| match r.to {
                afm_engine::calendar::Link::Person(id) => Some(id),
                _ => None,
            });
            match (people.next(), people.next()) {
                (Some(id), None) => crate::lane_help::news_why(w, t, *d, id),
                _ => None,
            }
        });
        items.push((
            json!({ "date": date_text(*d), "text": text, "kind": kicker(e), "certainty": certainty(e), "source": source, "loud": e.loud.name(), "mine": yours(e), "scene": scene(e), "why": why }),
            subjects,
        ));
        if items.len() >= limit {
            break;
        }
    }
    // Count, for each item, the older items on the same story.
    for k in (0..items.len()).rev() {
        let mut best: Option<(String, usize)> = None;
        for s in &items[k].1 {
            let n = *seen_subject.get(s).unwrap_or(&0);
            if n > 0 && best.as_ref().is_none_or(|b| n > b.1) {
                best = Some((s.clone(), n));
            }
        }
        for s in items[k].1.clone() {
            *seen_subject.entry(s).or_default() += 1;
        }
        if let Some((s, n)) = best {
            items[k].0["chain"] = json!({ "key": s, "count": n });
        }
    }
    let rows: Vec<Value> = items.into_iter().map(|x| x.0).collect();
    json!({ "kind": kind, "rows": rows, "chain": if chain.is_empty() { Value::Null } else { json!(chain) } })
}

/// The link targets a marked-up line names ("p:12", "t:college:4").
fn subjects_in(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    for part in text.split("[[").skip(1) {
        if let Some(target) = part.split('|').next()
            && (target.starts_with("p:") || target.starts_with("t:") || target.starts_with("c:"))
        {
            v.push(target.to_string());
        }
    }
    v
}

// ---- The coach page ----

pub fn coach_page(w: &World, c: usize) -> Result<Value, String> {
    let mut v = views::coach(w, c)?;
    let co = &w.coaches[c];
    let mut places = afm_engine::world::staff::place::Places::yours(w);
    let tree: Vec<Value> = w
        .coaches
        .iter()
        .enumerate()
        .filter(|(_, x)| x.mentor == Some(c))
        .map(|(i, x)| {
            json!({ "id": i, "name": x.name, "job": views::coach(w, i).ok().map(|v| v["job"].clone()), "reputation": places.words(i) })
        })
        .collect();
    let mut developed: Vec<Value> = w
        .people
        .iter()
        .filter(|p| p.college_staff.iter().any(|s| s.2 == Some(c) || s.3 == Some(c)))
        .filter_map(|p| p.pro.as_ref().and_then(|x| x.draft).map(|d| (p, d)))
        .map(|(p, d)| json!({ "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "year": d.0, "round": d.1, "pick": d.2, "team": views::team_brief(w, TeamRef::Nfl(d.3)) }))
        .collect();
    developed.sort_by_key(|x| std::cmp::Reverse(x["year"].as_i64().unwrap_or(0)));
    developed.truncate(60);
    v["tree"] = json!(tree);
    v["awards"] = json!(prizes::coach(w, c));
    v["developed"] = json!(developed);
    v["contract"] = json!(
        deals::of(w, c)
            .map(|k| json!({ "through": k.through, "salary": k.salary.round(), "buyout": deals::owed(w, c).round() }))
    );
    // Your read of him (update 2, Q2) comes with having him on your staff.
    v["your_staff"] = json!(afm_engine::world::staff_read::of_coach(w, c).is_some());
    // His closest players today (coach and player bonds), as your staff
    // sees them: for you and the men on your staff.
    let yours = w.career.as_ref().is_some_and(|k| k.coach == c) || v["your_staff"] == json!(true);
    v["closest"] = json!(if yours {
        afm_engine::world::folk::bonds::closest(w, c, 8)
            .into_iter()
            .filter_map(|(id, step)| {
                let k = views::person_index(w, id)?;
                let p = &w.people[k];
                Some(json!({ "id": id, "name": p.name, "pos": p.player.position.name(), "step": step }))
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    });
    // What he holds, for the men on your staff.
    v["holds"] = crate::lane_people::holds::coach(w, c);
    v["mentor_line"] = json!(co.mentor.and_then(|m| w.coaches.get(m)).map(|m| links::coach(m.id, &m.name)));
    // How you come across (coach voice): the words for your read, from your
    // lines and the reputation you came in with. Yours only.
    if w.career.as_ref().is_some_and(|k| k.coach == c) {
        v["voice"] = json!(afm_engine::world::folk::persona::manner::your_read(w).map(|x| {
            let mut words = x.1;
            words[..1].make_ascii_uppercase();
            words
        }));
    }
    v["record"] = rec_record(w, c);
    v["notes"] = json!(w.career.as_ref().map(|k| {
        k.desk
            .notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.about == Some((mail::ABOUT_COACH, c as u32)))
            .map(|(i, n)| json!({ "k": i, "date": date_text(n.date), "text": n.text, "page": n.page }))
            .collect::<Vec<_>>()
    }));
    Ok(v)
}

/// His recommendation record (SK30): who he wanted, who he passed on, how
/// they turned out, and how often you overruled him. Null without calls.
fn rec_record(w: &World, c: usize) -> Value {
    use afm_engine::world::front_office::chain;
    let calls = chain::record(w, c);
    if calls.is_empty() {
        return Value::Null;
    }
    let settled: Vec<_> = calls.iter().filter(|x| x.settled.is_some()).collect();
    let right = settled.iter().filter(|x| x.settled == Some(true)).count();
    let rows: Vec<Value> = calls
        .iter()
        .take(40)
        .map(|x| {
            let (name, pos) = views::person_index(w, x.id)
                .map(|k| (w.people[k].name.clone(), w.people[k].player.position.name()))
                .unwrap_or_default();
            json!({
                "id": x.id, "name": name, "pos": pos, "date": date_text(x.date),
                "call": if x.wanted { "Wanted him" } else { "Passed" },
                "you": if x.overruled { "Overruled" } else { "Agreed" },
                "turned": x.turned, "right": x.settled,
            })
        })
        .collect();
    json!({
        "wanted": calls.iter().filter(|x| x.wanted).count(),
        "passed": calls.iter().filter(|x| !x.wanted).count(),
        "overruled": calls.iter().filter(|x| x.overruled).count(),
        "settled": settled.len(), "right": right,
        "heart": chain::heart(w, c) < 1.0,
        "rows": rows,
    })
}

// ---- Your career page: the tree, your contract, the job market ----

pub fn career_page(w: &World) -> Value {
    let Some(c) = &w.career else { return Value::Null };
    let mut v = views::you(w);
    let co = &w.coaches[c.coach];
    v["contract"] = json!(co.contract.as_ref().map(|k| json!({ "through": k.through, "salary": k.salary.round(), "buyout": deals::owed(w, c.coach).round(), "exit": deals::exit_owed(w, c.coach, Role::HeadCoach).round(), "buyout_share": k.buyout_share })));
    v["deal"] = crate::lane_frontoffice::your_deal::mine_json(w);
    v["exit"] = json!(crate::lane_frontoffice::setup::exit_line(w, c.coach));
    // Where your job stands, as your staff would tell you.
    v["stand"] = crate::lane_people::holds::you(w);
    v["owed"] = json!(crate::lane_frontoffice::setup::owed_lines(w, c.coach));
    v["mentor"] =
        json!(co.mentor.and_then(|m| w.coaches.get(m)).map(
            |m| json!({ "id": m.id, "name": m.name, "job": views::coach(w, m.id).ok().map(|x| x["job"].clone()) })
        ));
    v["tree"] =
        json!(w
        .coaches
        .iter()
        .enumerate()
        .filter(|(_, x)| x.mentor == Some(c.coach))
        .map(|(i, x)| json!({ "id": i, "name": x.name, "job": views::coach(w, i).ok().map(|v| v["job"].clone()) }))
        .collect::<Vec<_>>());
    // The job market: head jobs that opened this year at your level and the
    // one above, from the news desk's firings and departures.
    let open: Vec<Value> = w
        .news
        .iter()
        .rev()
        .filter(|n| n.year >= w.year - 1 && matches!(n.kind, afm_engine::world::news::NewsKind::CoachFired | afm_engine::world::news::NewsKind::CoachLeft))
        .filter_map(|n| n.program.map(|p| (n, p)))
        .take(30)
        .map(|(n, p)| {
            let prog = &w.programs[p];
            json!({
                "team": views::team_brief(w, TeamRef::College(p)),
                "line": format!("{} · {}", prog.division.name(), prog.conference),
                "date": n.date.map(date_text),
                "filled": prog.head_coach.and_then(|h| w.coaches.get(h)).filter(|h| h.job.is_some_and(|j| j.since >= n.year)).map(|h| json!({ "id": h.id, "name": h.name })),
                "prestige": views::prestige_words(prog.prestige_rel),
            })
        })
        .collect();
    v["market"] = json!(open);
    v["stock"] = json!(views::coach_standing_words(w, c.coach));
    v
}

// ---- The team page ----

pub fn team_page(w: &World, t: TeamRef) -> Value {
    let mut v = views::team(w, t);
    let rivals = mail::rivals(w, t);
    v["rivals"] = json!(rivals.iter().take(8).map(|&r| views::team_brief(w, r)).collect::<Vec<_>>());
    v["ref"] = t.json();
    let name = Named::new(w, t);
    let lines: Vec<(Date, &Event)> = events_in(w, w.today.add(-60), w.today, |e| match t {
        TeamRef::College(p) => e.program == Some(p) || name.is_in(&e.text),
        TeamRef::Nfl(i) => e.nfl_team == Some(i) || name.is_in(&e.text),
        TeamRef::HighSchool(_) | TeamRef::Other(_) => name.is_in(&e.text),
    });
    let texts: Vec<&str> = lines.iter().take(20).map(|(_, e)| e.text.as_str()).collect();
    let lk = Linker::new(w, &texts, matches!(t, TeamRef::HighSchool(_)));
    v["news"] = json!(
        lines
            .iter()
            .take(20)
            .map(|(d, e)| json!({ "date": date_text(*d), "text": tidy(&lk.event(e)), "kind": kicker(e) }))
            .collect::<Vec<_>>()
    );
    v["coach"] = json!(
        match t {
            TeamRef::College(p) => w.programs[p].head_coach,
            TeamRef::HighSchool(h) => w.high_schools[h].coach,
            TeamRef::Nfl(i) => w
                .coaches
                .iter()
                .position(|c| c.job.is_some_and(|j| j.employer == Employer::Nfl(i) && j.role == Role::HeadCoach)),
            TeamRef::Other(f) => afm_engine::world::pro::other::head_coach(w, f),
        }
        .map(|c| json!({ "id": c, "name": w.coaches[c].name }))
    );
    if let TeamRef::College(p) = t {
        // The team's statistical leaders in the season college shows today
        // (sanity check O2): the one under way, from its open book, once
        // its first game is played; else the one before.
        use afm_engine::world::records::{STAT_COUNT, Stat};
        let year = w.season_shown(CalLevel::College);
        let filed = w.stats.year(year);
        let open = filed.is_empty() && year == w.season_now();
        let lines: Vec<(u32, Position, [f32; STAT_COUNT])> = if open {
            afm_engine::world::marks::season_now(w, afm_engine::world::marks::Tier::College, None)
                .into_iter()
                .filter(|l| l.team == p)
                .map(|l| (l.id, l.pos, l.all))
                .collect()
        } else {
            filed
                .iter()
                .filter(|r| r.program as usize == p)
                .map(|r| (r.id, r.pos, std::array::from_fn(|i| r.get(Stat::ALL[i]) as f32)))
                .collect()
        };
        let mut leaders = Vec::new();
        for (label, key) in [
            ("Passing", Stat::PassYds),
            ("Rushing", Stat::RushYds),
            ("Receiving", Stat::RecYds),
            ("Tackles", Stat::Tackles),
            ("Sacks", Stat::Sacks),
        ] {
            if let Some((id, pos, all)) = lines.iter().max_by(|a, b| a.2[key as usize].same_cmp(&b.2[key as usize]))
                && all[key as usize] > 0.0
            {
                let name = views::person_index(w, *id).map(|k| w.people[k].name.clone()).unwrap_or_default();
                leaders.push(json!({ "label": label, "id": id, "name": name, "pos": pos.name(), "line": mail::stat_line(*pos, |s| all[s as usize] as f64), "year": year }));
            }
        }
        v["leaders"] = json!(leaders);
        v["leaders_year"] = json!(year);
        v["leaders_open"] = json!(open);
    }
    super::team_page::blocks(w, t, &mut v);
    let _ = tables::COLS.len();
    v
}

/// Lines from another screen linked (L1 helper for other lanes' pages).
pub fn linked(w: &World, args: &Value) -> Value {
    let texts: Vec<String> = args
        .get("texts")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let schools = args.get("schools").and_then(Value::as_bool).unwrap_or(false);
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let lk = Linker::new(w, &refs, schools);
    json!({ "texts": texts.iter().map(|t| tidy(&lk.link(t, &[]))).collect::<Vec<_>>() })
}

// ---- The calendar month ----

fn parse_day(s: &str) -> Option<Date> {
    let mut it = s.split('-').map(|x| x.parse::<i32>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next().flatten().unwrap_or(1));
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| Date::ymd(y, m as u32, d as u32))
}

/// One month of the calendar (topic 4 on screen): every day with your games
/// (and their scores once played), the moments that concern you, and the
/// loud ones for everyone. A picked day lists everything posted on it.
pub fn calendar_month(w: &World, args: &Value) -> Value {
    let picked = args.get("day").and_then(Value::as_str).and_then(parse_day);
    let focus = picked.or_else(|| args.get("month").and_then(Value::as_str).and_then(parse_day)).unwrap_or(w.today);
    let first = Date::ymd(focus.year(), focus.month(), 1);
    let next = if focus.month() == 12 {
        Date::ymd(focus.year() + 1, 1, 1)
    } else {
        Date::ymd(focus.year(), focus.month() + 1, 1)
    };
    let prev = if focus.month() == 1 {
        Date::ymd(focus.year() - 1, 12, 1)
    } else {
        Date::ymd(focus.year(), focus.month() - 1, 1)
    };
    let start = first.add(-(first.weekday() as i32));
    let yours = views::yours_test(w);
    let my_slot = views::my_slot_test(w);
    // Your games this month, with the kept game's page when there is one.
    let me = views::mine(w);
    let mut games: HashMap<i32, Value> = HashMap::new();
    let kept = w.seat_games();
    let page_of = |d: Date| kept.iter().position(|g| g.date == d);
    match me {
        Some(TeamRef::College(p)) => {
            for f in w
                .college_fixtures(Some(p))
                .into_iter()
                .filter(|f| f.date >= start && f.date < next.add(7) && !f.cancelled)
            {
                let home = f.home == p;
                let opp = if home { f.away } else { f.home };
                let score = f.score.map(|s| if home { s } else { [s[1], s[0]] });
                games.insert(f.date.0, json!({ "opp": views::team_brief(w, TeamRef::College(opp)), "at": f.versus(p), "name": f.name, "where": f.ground(p), "score": score, "page": page_of(f.date) }));
            }
            if let Some(r) = w.playoff_road(p).filter(|r| r.date >= start && r.date < next.add(7)) {
                games.insert(r.date.0, json!({ "opp": Value::Null, "waits": r.opponent(w), "at": "vs", "name": r.name, "where": r.ground(), "score": Value::Null, "page": Value::Null }));
            }
        }
        Some(TeamRef::Nfl(t)) => {
            for f in w.nfl_fixtures(Some(t)) {
                let Some(d) = f.when.filter(|d| *d >= start && *d < next.add(7)) else { continue };
                let home = f.home == t;
                let opp = if home { f.away } else { f.home };
                let score = f.score.map(|s| if home { s } else { [s[1], s[0]] });
                games.insert(d.0, json!({ "opp": views::team_brief(w, TeamRef::Nfl(opp)), "at": f.versus(t), "name": Value::Null, "score": score, "page": page_of(d) }));
            }
        }
        Some(TeamRef::HighSchool(h)) => {
            for f in w.hs_fixtures(h).into_iter().filter(|f| f.date >= start && f.date < next.add(7)) {
                let home = f.home == h;
                let opp = if home { f.away } else { f.home };
                let score = kept.iter().find(|g| g.date == f.date).map(|g| {
                    let s = usize::from(g.teams[0] != h);
                    [g.stats.score[s].max(0) as u32, g.stats.score[1 - s].max(0) as u32]
                });
                games.insert(f.date.0, json!({ "opp": views::team_brief(w, TeamRef::HighSchool(opp)), "at": if home { "vs" } else { "at" }, "name": if f.playoff { Some("Playoffs") } else { None }, "score": score, "page": page_of(f.date) }));
            }
        }
        Some(TeamRef::Other(fr)) => {
            for (d, opp, home, score, round) in afm_engine::world::pro::other::season_games(w, fr) {
                if d < start || d >= next.add(7) {
                    continue;
                }
                let score = score.map(|s| [s[0] as u32, s[1] as u32]);
                let vs =
                    if home || w.neutral_game(afm_engine::calendar::Level::Other, [fr, opp], d) { "vs" } else { "at" };
                games.insert(d.0, json!({ "opp": views::team_brief(w, TeamRef::Other(opp)), "at": vs, "name": (round > 0).then_some("Playoffs"), "score": score, "page": page_of(d) }));
            }
        }
        None => {}
    }
    let dates: Vec<(Date, String)> = views::fixed_dates(w, &[focus.year() - 1, focus.year(), focus.year() + 1]);
    let mut weeks = Vec::new();
    let mut d = start;
    while d < next || weeks.len() < 5 {
        let mut days = Vec::new();
        for _ in 0..7 {
            let evs: Vec<&Event> = w
                .calendar
                .on_day(d)
                .filter(|e| my_slot(e) || !matches!(e.kind, Kind::Slot | Kind::Rhythm | Kind::Game))
                .filter(|e| {
                    yours(e)
                        || my_slot(e)
                        || e.loud >= Loudness::Big
                        || matches!(e.kind, Kind::Date | Kind::Deadline | Kind::Window)
                            && e.loud >= Loudness::Medium
                            && w.seat.is_some_and(|s| s.cares(e))
                })
                .collect();
            let texts: Vec<&str> = evs.iter().map(|e| e.text.as_str()).take(4).collect();
            let lk = Linker::new(w, &texts, matches!(me, Some(TeamRef::HighSchool(_))));
            let fixed: Vec<Value> = dates
                .iter()
                .filter(|x| x.0 == d)
                .map(|x| json!({ "text": x.1, "kind": "Date", "mine": false, "loud": "Medium" }))
                .collect();
            days.push(json!({
                "iso": iso(d), "day": d.day(), "in_month": d >= first && d < next, "today": d == w.today, "past": d < w.today,
                "game": games.get(&d.0),
                "items": fixed.iter().cloned().chain(evs.iter().take(4).map(|e| json!({ "text": tidy(&lk.event(e)), "kind": kicker(e), "mine": yours(e) || my_slot(e), "loud": e.loud.name() }))).collect::<Vec<_>>(),
                "more": evs.len().saturating_sub(4),
            }));
            d = d.add(1);
        }
        weeks.push(days);
        if d >= next {
            break;
        }
    }
    // The picked day in full.
    let day = picked.map(|p| {
        let evs: Vec<&Event> = w.calendar.on_day(p).filter(|e| my_slot(e) || !matches!(e.kind, Kind::Slot | Kind::Rhythm)).collect();
        let texts: Vec<&str> = evs.iter().map(|e| e.text.as_str()).take(60).collect();
        let lk = Linker::new(w, &texts, matches!(me, Some(TeamRef::HighSchool(_))));
        json!({
            "iso": iso(p), "pretty": date_text(p), "in": w.today.days_to(p), "game": games.get(&p.0),
            "items": dates.iter().filter(|x| x.0 == p).map(|x| json!({ "text": x.1, "kind": "Date", "mine": false, "loud": "Medium" }))
                .chain(evs.iter().take(60).map(|e| json!({ "text": tidy(&lk.event(e)), "kind": kicker(e), "mine": yours(e) || my_slot(e), "loud": e.loud.name() }))).collect::<Vec<_>>(),
            "kept": p >= w.today.add(-400),
        })
    });
    let ahead = views::calendar(w);
    json!({
        "title": afm_engine::calendar::month_words(focus),
        "month": format!("{:04}-{:02}", focus.year(), focus.month()),
        "prev": format!("{:04}-{:02}", prev.year(), prev.month()),
        "next": format!("{:04}-{:02}", next.year(), next.month()),
        "today": iso(w.today),
        "weeks": weeks,
        "day": day,
        "ahead": ahead["items"].as_array().map(|a| a.iter().take(24).cloned().collect::<Vec<_>>()),
    })
}
