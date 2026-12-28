//! Who the passer looks at first, on the screens (Gen 2, D06,
//! `afm_engine::game::first_look`): the order on a play's card, the First
//! look menu with what each name does, and the sentence after the play.

use afm_engine::game::first_look::{FirstLook, Look, LookWhy, SheetCard, Tag, sheet_card};
use afm_engine::game::live::{LookCard, LookHow, LookMan};
use afm_engine::game::playbook::{Backfield, Formation, Motion, ORole, Personnel, Set};
use afm_engine::game::roster::{Depth, depth_chart};
use afm_engine::game::stats::PlayRecord;
use afm_engine::game::{GameTeam, PlayType};
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_engine::training::seat::{SheetKind, SheetPlay};
use afm_engine::world::World;
use serde_json::{Value, json};

use crate::views::person_index;

/// A name as the screens print it.
type NameOf<'a> = &'a dyn Fn(u32) -> String;

/// His last name, as a card has room for.
pub(crate) fn last(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let end =
        words.len() - words.last().is_some_and(|w| matches!(*w, "Jr." | "Sr." | "II" | "III" | "IV" | "V")) as usize;
    words.get(1..end.max(1)).filter(|w| !w.is_empty()).map_or(name.to_string(), |w| w.join(" "))
}

/// A player's name in your world, for the cards.
pub(crate) fn name_in(w: &World, id: u32) -> String {
    person_index(w, id).map_or(format!("No. {id}"), |i| w.people[i].name.clone())
}

/// Your side's depth chart as it dresses.
pub(crate) fn depth_of(team: &GameTeam, level: Level) -> Depth {
    depth_chart(team, if level == Level::HS { 4.0 } else { 99.0 })
}

fn formation(p: &SheetPlay) -> Formation {
    Formation { personnel: p.personnel, backfield: p.backfield, set: p.set, strength: 1.0, motion: Motion::None }
}

/// The name on a call: who, and whether he is theirs.
fn look_json(l: Option<Look>, name: NameOf) -> Value {
    l.map_or(Value::Null, |l| {
        json!({
            "id": l.man, "name": name(l.man), "theirs": l.theirs,
            "by": match l.tag {
                Tag::You => "you",
                Tag::Matchup => "the matchup",
                Tag::Word => "your word",
                Tag::Plan => "the week's plan",
                Tag::Feed => "a ball he's waiting for",
            },
        })
    })
}

/// A sheet line's order before the game: the men of your depth chart, "on 8
/// of 10" where the staff trades places. Nothing on a run or a design.
pub(crate) fn sheet_order(team: &GameTeam, depth: &Depth, level: Level, p: &SheetPlay, name: NameOf) -> Value {
    let SheetKind::Pass(i) = p.play else { return Value::Null };
    let f = formation(p);
    let Some(c) = sheet_card(team, depth, level, &f, i as usize, p.look) else { return Value::Null };
    let named_out = p.look.is_some_and(|l| !l.theirs) && !c.named;
    json!({
        "reads": c.reads,
        "order": c.order.iter().map(|m| json!({
            "id": m.id, "name": last(&name(m.id)), "route": m.route.name(), "of10": m.of10,
        })).collect::<Vec<_>>(),
        "alert": c.alert,
        "named": look_json(p.look, name),
        "named_out": named_out,
    })
}

/// A pass in the play library with your men in it, from the gun with three
/// receivers: "1 Chase (dig), 2 Brown (flat)", or who a screen goes to.
pub(crate) fn book_order(team: &GameTeam, depth: &Depth, level: Level, i: usize, name: NameOf) -> String {
    let f = Formation {
        personnel: Personnel::P11,
        backfield: Backfield::Shotgun,
        set: Set::Doubles,
        strength: 1.0,
        motion: Motion::None,
    };
    let Some(c) = sheet_card(team, depth, level, &f, i, None) else { return String::new() };
    let men = c.order.iter().enumerate().map(|(k, m)| match c.reads {
        true => format!("{} {} ({})", k + 1, last(&name(m.id)), m.route.name()),
        false => last(&name(m.id)),
    });
    let men = men.collect::<Vec<_>>();
    if c.reads { men.join(", ") } else { format!("to {}", men.join(" or ")) }
}

/// The First look menu of a sheet line: every man who could be named with
/// what it does, then their corners.
pub(crate) fn sheet_menu(
    team: &GameTeam,
    depth: &Depth,
    level: Level,
    p: &SheetPlay,
    corners: &[(u32, String)],
    name: NameOf,
) -> Value {
    let SheetKind::Pass(i) = p.play else { return Value::Null };
    let f = formation(p);
    let card = |look: Option<Look>| sheet_card(team, depth, level, &f, i as usize, look);
    if !card(None).is_some_and(|c| c.reads) {
        return Value::Null;
    }
    let mut men = Vec::new();
    for (pos, n) in [(Position::WR, 6), (Position::TE, 3), (Position::RB, 3)] {
        for &k in depth.list(pos).iter().take(n) {
            let id = team.players[k].id;
            let Some(c) = card(Some(Look { man: id, theirs: false, tag: Tag::You })) else { continue };
            men.push(json!({
                "id": id, "name": name(id), "pos": format!("{pos:?}"), "ok": c.named,
                "how": how_on_sheet(&c),
            }));
        }
    }
    json!({
        "men": men,
        "corners": corners.iter().map(|c| json!({ "id": c.0, "name": c.1 })).collect::<Vec<_>>(),
        "now": p.look.map_or(String::new(), |l| key(&l)),
    })
}

/// What naming him does, from the sheet's card with him on it.
fn how_on_sheet(c: &SheetCard) -> String {
    match (c.named, c.alert, c.order.first()) {
        (true, false, Some(m)) => format!("lines up where the play looks first ({})", m.route.name()),
        (true, true, Some(m)) => format!("an alert: his {} first, then the play", m.route.name()),
        _ => "has no route on this play".to_string(),
    }
}

/// A look as the menus send it: "ours 12" or "theirs 24", nothing as drawn.
pub(crate) fn key(l: &Look) -> String {
    format!("{} {}", if l.theirs { "theirs" } else { "ours" }, l.man)
}

/// The first look a menu sent back, None as drawn.
pub(crate) fn parse(s: &str) -> Result<Option<Look>, String> {
    let s = s.trim();
    if s.is_empty() || s == "drawn" {
        return Ok(None);
    }
    let (side, id) = s.split_once(' ').ok_or("Pick a man for the first look.")?;
    let man = id.parse().map_err(|_| "Pick a man for the first look.")?;
    Ok(Some(Look { man, theirs: side == "theirs", tag: Tag::You }))
}

/// A live call's card: the order, the menu and the warnings your word and
/// their coverage give you.
pub(crate) fn live_card(c: &LookCard, today: &[&PlayRecord], name: NameOf) -> Value {
    let order = |v: &[LookMan]| -> Vec<Value> {
        v.iter()
            .map(|m| json!({ "id": m.id, "name": last(&name(m.id)), "route": m.route.name(), "at": place(m.role) }))
            .collect()
    };
    let men: Vec<Value> = c
        .men
        .iter()
        .map(|m| {
            let route = m.order.first().map_or("", |x| x.route.name());
            let (ok, how) = match m.how {
                LookHow::Seat => (true, format!("lines up where the play looks first ({route})")),
                LookHow::Alert => (true, format!("an alert: his {route} first, then the play")),
                LookHow::ComesIn => (true, format!("comes in for the play ({route})")),
                LookHow::NoRoute => (false, "has no route on this play".to_string()),
                LookHow::Out => (false, "can't play".to_string()),
            };
            json!({ "id": m.id, "name": name(m.id), "ok": ok, "how": how, "order": order(&m.order) })
        })
        .collect();
    let first = c.order.first().map(|m| m.id);
    json!({
        "reads": c.reads,
        "order": order(&c.order),
        "named": look_json(c.look, name),
        "now": c.look.map_or(String::new(), |l| key(&l)),
        "men": men,
        "corners": c.corners.iter().map(|&id| json!({ "id": id, "name": name(id) })).collect::<Vec<_>>(),
        "owed": c.owed.map(|id| format!("You owe {} looks: he isn't first on this one.", last(&name(id)))),
        "price": first.and_then(|id| price(id, today, name)),
    })
}

/// The place a man lines up in, for the card.
fn place(r: ORole) -> &'static str {
    match r {
        ORole::X | ORole::Z => "outside",
        ORole::Slot | ORole::Slot2 | ORole::Slot3 => "slot",
        ORole::TE | ORole::TE2 | ORole::TE3 => "tight end",
        ORole::RB | ORole::FB => "back",
        _ => "",
    }
}

/// What feeding him costs, when his defense has answered: from the snaps
/// they put a second man on him.
fn price(id: u32, today: &[&PlayRecord], name: NameOf) -> Option<String> {
    let on: Vec<&FirstLook> = today.iter().filter_map(|r| r.first_look.as_deref()).collect();
    let recent = &on[on.len().saturating_sub(20)..];
    let two = recent.iter().filter(|l| l.doubled == id).count();
    (two >= 3).then(|| {
        format!(
            "They have put a second man on {} on {two} of your last {} passes: his mates see single coverage.",
            last(&name(id)),
            recent.len()
        )
    })
}

/// What happened on the passer's looks, for the line under a play: "First
/// look Chase, covered by two. Second look Higgins, 14 yards." None on a play
/// kept from before the first look was, and on one he didn't read.
pub(crate) fn after(r: &PlayRecord, name: NameOf) -> Option<String> {
    let l = r.first_look.as_deref()?;
    let who = |id: u32| last(&name(id));
    let why = match l.why {
        LookWhy::Card | LookWhy::Tag(Tag::Word | Tag::Plan) => "",
        LookWhy::Tag(Tag::You) => ", your call",
        LookWhy::Tag(Tag::Matchup) => ", the matchup they liked",
        LookWhy::Tag(Tag::Feed) => ", called to get him a ball",
        LookWhy::Alone => ", left alone outside",
        LookWhy::Hot => ", hot with a free rusher coming",
        LookWhy::Covered(_) | LookWhy::Checked(_) => "",
    };
    let before = match l.why {
        LookWhy::Checked(_) => "Checked out of it at the line. ".to_string(),
        LookWhy::Covered(_) if l.card != l.man => {
            format!("A corner sat deep on {}, so he worked the play. ", who(l.card))
        }
        _ => String::new(),
    };
    let first = who(l.man);
    let on = match (l.on_him, l.doubled == l.man) {
        (0, _) => "open",
        (1, false) => "covered",
        _ => "covered by two",
    };
    let got = |r: &PlayRecord| match (r.interception, r.complete) {
        (true, _) => "picked off".to_string(),
        (_, true) => match r.yards.round() as i32 {
            0 => "no gain".to_string(),
            1 => "1 yard".to_string(),
            y => format!("{y} yards"),
        },
        _ => "incomplete".to_string(),
    };
    let nth = ["", "First", "Second", "Third", "Fourth", "Fifth"];
    let aimed = r.kind == PlayType::Pass && !r.throw_away && r.target.is_some();
    Some(match (l.thrown, r.target.filter(|_| aimed)) {
        (1, Some(_)) => format!("{before}First look {first}{why}: {}.", got(r)),
        (n, Some(t)) if n > 1 && t != l.man => format!(
            "{before}First look {first}{why}, {on}. {} look {}, {}.",
            nth.get(n as usize).copied().unwrap_or("Last"),
            who(t),
            got(r)
        ),
        (_, Some(t)) if t == l.man => format!("{before}First look {first}{why}: he came back to him, {}.", got(r)),
        (_, Some(t)) => format!("{before}First look {first}{why}, {on}. Came to {}, {}.", who(t), got(r)),
        _ => format!("{before}First look {first}{why}, {on}."),
    })
}

/// How often he looked at a man first among these plays.
pub(crate) fn firsts<'a>(plays: impl Iterator<Item = &'a PlayRecord>, id: u32) -> usize {
    plays.filter(|r| !r.nullified && r.first_look.as_deref().is_some_and(|l| l.man == id)).count()
}
