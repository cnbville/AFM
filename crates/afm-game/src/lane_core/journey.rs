//! How a player came to his club, and trade history (Cain, 2027-01-02): the
//! words the screens show for `world::pro::journey`'s reads. The player
//! page's Moves tab and the line under his name; the Trade history page, a
//! club's or the league's, a season at a time.

use afm_engine::calendar::date_text;
use afm_engine::world::pro::journey::{self, Card, How, Item, Man, Move, Pick, School};
use afm_engine::world::{Stage, World, franchise};
use serde_json::{Value, json};

use crate::lane_squadboards::ordinal;
use crate::views::{self, TeamRef};

fn club(w: &World, t: usize) -> Value {
    views::team_brief(w, TeamRef::Nfl(t))
}

fn man(m: &Man) -> Value {
    json!({ "id": m.id.filter(|_| m.here), "name": m.name, "pos": m.pos.map(|p| p.name()) })
}

/// "2026 3rd-round pick", or "Pick 45 (2025 draft)" when a record gives only
/// the number.
fn pick_words(p: &Pick) -> String {
    match (p.round, p.number) {
        (Some(r), _) => format!("{} {}-round pick", p.year, ordinal(r)),
        (None, Some(n)) => format!("Pick {n} in the {} draft", p.year),
        (None, None) => format!("A {} pick", p.year),
    }
}

fn item(w: &World, x: &Item) -> Value {
    match x {
        Item::Man(m) => {
            let mut v = man(m);
            v["kind"] = json!("man");
            v
        }
        Item::Pick(p) => {
            let became: Vec<Value> = p
                .became
                .iter()
                .map(|b| {
                    let mut v = man(&b.man);
                    v["pick"] = json!(b.pick);
                    v
                })
                .collect();
            let note = match (became.len(), p.waiting) {
                (0, true) => "That draft is still to come.",
                (0, false) => "The records don't say who was taken with it.",
                (1, _) => "",
                _ => "The club had more than one pick that round: it was one of these.",
            };
            json!({
                "kind": "pick", "words": pick_words(p),
                "via": p.via.map(|t| w.nfl_team_name(t)),
                "became": became, "note": note,
            })
        }
    }
}

/// A trade for the screens: both clubs and what each got.
pub(crate) fn card(w: &World, c: &Card) -> Value {
    let sides: Vec<Value> = c
        .sides
        .iter()
        .map(|s| json!({ "team": club(w, s.club), "gets": s.gets.iter().map(|x| item(w, x)).collect::<Vec<_>>() }))
        .collect();
    json!({
        "date": date_text(c.date), "agreed": c.agreed.map(date_text), "sides": sides,
        // A side the record says nothing about: the screen shows its sentence.
        "thin": c.sides.iter().any(|s| s.gets.is_empty()), "text": c.text,
    })
}

fn how_words(h: How) -> &'static str {
    match h {
        How::Drafted => "Drafted",
        How::Trade => "Traded for",
        How::Undrafted => "Signed undrafted",
        How::Signed => "Signed",
        How::Claimed => "Claimed off waivers",
        How::Squad => "Signed to the practice squad",
        How::Future => "Signed to a future deal",
        How::Expansion => "Taken in the expansion draft",
        How::Founding => "Here when the records begin",
        How::Unknown => "Joined",
    }
}

fn when(m: &Move) -> Option<String> {
    m.date.map(date_text).or_else(|| m.season.map(|y| format!("{y} season")))
}

/// A signing note without its money: "… at 26: 3 years."
fn no_money(note: &str) -> String {
    match note.strip_suffix(" a year.").and_then(|s| s.rsplit_once(" at ")) {
        Some((head, _)) => format!("{head}."),
        None => note.to_string(),
    }
}

fn pro_move(w: &World, m: &Move) -> Value {
    let mut how = how_words(m.how).to_string();
    if let Some((round, pick)) = m.drafted {
        how = format!("Drafted in the {} round, pick {pick}", ordinal(round));
    }
    json!({
        "team": club(w, m.club), "from": m.from.map(|t| club(w, t)), "how": how, "traded": m.how == How::Trade,
        "when": when(m), "words": m.words.as_deref().map(no_money), "trade": m.trade.as_ref().map(|c| card(w, c)),
    })
}

fn school_move(w: &World, s: &School, class_of: i32) -> Value {
    let brief = |p| views::team_brief(w, TeamRef::College(p));
    let when = s.date.map(date_text).or_else(|| s.season.map(|y| format!("{y} season")));
    let how = match s.from {
        Some(_) => "Transferred",
        None => "Signed out of high school",
    };
    let when = when.or_else(|| s.from.is_none().then(|| format!("Class of {class_of}")));
    json!({
        "team": brief(s.program), "from": s.from.map(brief), "how": how, "traded": false,
        "when": when, "words": Value::Null, "trade": Value::Null,
    })
}

/// A player's moves, newest first: none for a high school player.
pub(crate) fn player(w: &World, i: usize) -> Value {
    let p = &w.people[i];
    let moves: Vec<Value> = match p.stage {
        Stage::College => journey::schools(w, i).iter().map(|s| school_move(w, s, p.class_of)).collect(),
        _ => journey::moves(w, i).iter().map(|m| pro_move(w, m)).collect(),
    };
    let on = match p.stage {
        Stage::College => true,
        _ => p.pro.as_ref().is_some_and(|c| c.team.is_some()),
    };
    json!({ "moves": moves, "on_club": on })
}

/// `trade_history` {team?, season?}: a season's trades, the league's or one
/// club's (an NFL team's index). The latest season with one by default.
pub(crate) fn history(w: &World, args: &Value) -> Value {
    let num = |k: &str| args.get(k).and_then(Value::as_i64);
    let team = num("team").map(|t| t as usize).filter(|&t| t < w.nfl.len());
    let seasons = journey::trade_seasons(w, team);
    let season = num("season").map(|y| y as i32).or_else(|| seasons.first().copied());
    let trades: Vec<Value> =
        season.map(|y| journey::season_trades(w, team, y).iter().map(|c| card(w, c)).collect()).unwrap_or_default();
    let clubs: Vec<Value> = franchise::active_teams_in(w, w.year)
        .into_iter()
        .map(|t| json!({ "id": t, "name": w.nfl_team_name(t) }))
        .collect();
    json!({
        "clubs": clubs, "team": team, "name": team.map(|t| w.nfl_team_name(t)),
        "seasons": seasons, "season": season, "trades": trades,
        "mine": match views::mine(w) { Some(TeamRef::Nfl(t)) => Some(t), _ => None },
    })
}
