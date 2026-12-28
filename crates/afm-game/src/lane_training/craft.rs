//! The Development tab's flaws and tools (individual practice topics 9,
//! 9b and 9c): his points of emphasis with their stage and tape, what the
//! staff has seen, the new skills he could learn, and the projection
//! before you pick one. Every number is your staff's read through its
//! eye: the gains, the weeks and the ratings are ranges, and a flaw the
//! staff named wrong is projected as the staff believes it.

use afm_engine::attributes::Attr;
use afm_engine::craft::{self, Craft, FULL, Kind, Point, Stage, Teach};
use afm_engine::development::{AgeOn, age_on, usual_decline_age};
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::craft_work::{self as cw, Tag};
use afm_engine::world::{Person, World};
use serde_json::{Value, json};

use crate::reads;
use crate::views::{TeamRef, date_text};
use afm_engine::calendar::month_text;

/// Up to this many weeks the projection looks ahead (three years).
const LOOK_WEEKS: u32 = 156;

/// A fixed lean in -1..1 for this player and key (the staff's own misread).
fn lean(reader: u64, id: u32, k: u64) -> f64 {
    let mut z = reader ^ (id as u64) << 22 ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xC7AF;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

/// How well his position coach spots flaws, in a word.
pub(super) fn eye_words(eye: f64) -> &'static str {
    if eye >= 15.0 {
        "sharp"
    } else if eye >= 11.0 {
        "good"
    } else if eye >= 7.0 {
        "fair"
    } else {
        "weak"
    }
}

/// How sure the staff is of a flaw: its eye and the reps it has seen.
fn sure_words(eye: f64, shows: u32) -> &'static str {
    let s = eye / 20.0 + (shows as f64 / 30.0).min(1.0) * 0.5;
    if s >= 1.0 {
        "sure"
    } else if s >= 0.7 {
        "fairly sure"
    } else if s >= 0.45 {
        "not sure yet"
    } else {
        "only a guess"
    }
}

/// Is he on board (topic 8.1, in plain words)?
fn buy_in_words(b: f64) -> &'static str {
    if b >= 0.85 {
        "fully"
    } else if b >= 0.65 {
        "mostly"
    } else if b >= 0.45 {
        "half"
    } else {
        "not really"
    }
}

/// The size the staff believes a flaw or tool is (0-1): the truth when
/// he carries it, a believed one when the staff named it wrong.
fn believed(w: &World, i: usize, c: Craft, reader: u64) -> f64 {
    let p = &w.people[i].player;
    match p.craft.get(c) {
        Some(it) => it.sev(),
        _ if c.is_flaw() => 0.5 + 0.2 * lean(reader, p.id, 900 + c as u64),
        _ => 0.0,
    }
}

/// A gain in rating points in its own situation, as the staff reads it
/// (the middle of its range and the range).
fn gain_read(truth: f64, eye: f64, reader: u64, id: u32, k: u64) -> (f64, [i64; 2]) {
    let half = 0.5 + (20.0 - eye.clamp(1.0, 20.0)) / 12.0;
    let mid = (truth + lean(reader, id, k) * half * 0.6).max(0.0);
    (mid, [(mid - half).max(0.0).round() as i64, (mid + half).round() as i64])
}

/// The point's label: a flaw's or tool's name, or a rating's.
pub(crate) fn point_label(pt: Point) -> String {
    match pt {
        Point::Craft(c) => c.name().to_string(),
        Point::Rating(a) => format!("{}, all round", a.label()),
    }
}

/// The points he works: yours, else the staff's (named flaws, else the
/// staff's rating focus), with who set them.
pub(super) fn points_now(w: &World, id: u32) -> (Vec<Point>, &'static str) {
    let mine = w.points_of(id);
    if !mine.is_empty() {
        return (mine, "you");
    }
    let staff: Vec<Point> = w.staff_points_of(id).into_iter().map(Point::Craft).collect();
    if !staff.is_empty() {
        return (staff, "staff");
    }
    (w.staff_focus(id).map(Point::Rating).into_iter().collect(), "staff")
}

/// One tape-book row for the screen.
fn tag_json(t: &Tag) -> Value {
    json!({ "date": date_text(t.day), "d": t.day.0, "shows": t.shows, "lost": t.lost })
}

/// The minutes one point gets: his week's (the film room's for a mental
/// one), split over his points.
fn point_minutes(w: &World, id: u32, point: Point, n: usize) -> f64 {
    let (field, film) = w.minutes_of(id);
    let mental = point.craft().map_or_else(
        || w.open_development() && point.rating().profile().group == afm_engine::attributes::AttributeGroup::Mental,
        |c| c.info().mental,
    );
    let m = if mental { film } else { field };
    let usable = if w.open_development() { m.min(afm_engine::open_learning::FOCUS_MINUTES) } else { m };
    usable / n.max(1) as f64
}

/// The flaws and tools part of the Development tab.
pub(super) fn tab(w: &World, t: TeamRef, i: usize, eye: f64) -> Value {
    let reader = crate::views::reader_key(w);
    let p = &w.people[i];
    let id = p.player.id;
    let pos = p.player.position;
    let (points, by) = points_now(w, id);
    let named = w.seen_of(id);
    let tags: Vec<&Tag> = w.tags_of(id).collect();
    let notes: Vec<&afm_engine::training::seat::Note> =
        w.training.notes.iter().rev().filter(|n| n.id == id && n.date <= w.today).collect();
    let (field, film) = w.minutes_of(id);
    let buy = craft::buy_in(&p.player, p.trust as f64);
    let teacher = super::teacher(w, t, i);
    let pts: Vec<Value> = points
        .iter()
        .enumerate()
        .map(|(k, &pt)| {
            let c = pt.craft();
            let mins = point_minutes(w, id, pt, points.len());
            let mut v = json!({
                "n": k + 1,
                "code": pt.code(),
                "kind": match c { Some(c) if c.is_flaw() => "flaw", Some(_) => "tool", None => "rating" },
                "name": point_label(pt),
                "rating": pt.rating().label(),
                "by": by,
                "minutes": mins.round(),
            });
            if let Some(c) = c {
                let it = p.player.craft.get(c);
                let st = it.map_or(Stage::Learning, |it| craft::stage(c, it));
                let mine: Vec<&&Tag> = tags.iter().filter(|t| t.code == c as u8).collect();
                let games: Vec<Value> = mine.iter().filter(|t| !t.practice).map(|t| tag_json(t)).collect();
                let practice: Vec<Value> = mine.iter().filter(|t| t.practice).map(|t| tag_json(t)).collect();
                let sum = |v: &[&&Tag]| v.iter().fold((0u32, 0u32), |a, t| (a.0 + t.shows as u32, a.1 + t.lost as u32));
                let g: Vec<&&Tag> = mine.iter().filter(|t| !t.practice).copied().collect();
                let first = sum(&g[..g.len().min(4)]);
                let last = sum(&g[g.len().saturating_sub(4)..]);
                let what = c.name().to_lowercase();
                let note = notes.iter().find(|n| n.text.to_lowercase().contains(&what));
                v["what"] = json!(c.info().what);
                v["tell"] = json!(c.info().tell);
                v["stage"] = json!(st as u8);
                v["stage_words"] = json!(st.words());
                v["weeks"] = json!(it.map_or(0, |it| it.weeks()));
                v["games"] = json!(games);
                v["practice"] = json!(practice);
                v["before"] = json!({ "shows": first.0, "lost": first.1 });
                v["now"] = json!({ "shows": last.0, "lost": last.1 });
                v["game_rows"] = json!(g.len());
                v["note"] = note.map_or(Value::Null, |n| json!({ "date": date_text(n.date), "text": n.text }));
                v["since"] = json!(named.iter().find(|x| x.0 == c).map(|x| date_text(x.1)));
            }
            v
        })
        .collect();
    // What the staff has seen (topic 4): flaws and tools it named.
    let since = w.today.add(-56);
    let seen: Vec<Value> = named
        .iter()
        .map(|&(c, day)| {
            let mine: Vec<&&Tag> = tags.iter().filter(|t| t.code == c as u8).collect();
            let shows: u32 = mine.iter().map(|t| t.shows as u32).sum();
            // His games lately: the reps in its situation, and those lost.
            let late = mine.iter().filter(|t| !t.practice && t.day.days_to(since) <= 0);
            let (g_shows, lost) = late.fold((0u32, 0u32), |a, t| (a.0 + t.shows as u32, a.1 + t.lost as u32));
            let held = p.player.craft.get(c).map(|it| craft::stage(c, it));
            let (mid, range) = gain_read(FULL * believed(w, i, c, reader), eye, reader, id, c as u64);
            json!({
                "code": Point::Craft(c).code(),
                "kind": if c.is_flaw() { "flaw" } else { "tool" },
                "name": c.name(),
                "what": c.info().what,
                "tell": c.info().tell,
                "rating": c.owner().label(),
                "gain": mid.round(),
                "gain_range": range,
                "named": date_text(day),
                "shows": g_shows,
                "lost": lost,
                "stage": held.map(|st| st as u8),
                "stage_words": held.map(|st| st.words()),
                "sure": sure_words(eye, shows),
                "on": points.contains(&Point::Craft(c)),
            })
        })
        .collect();
    // Losses on tape the staff can't put a name to yet (topic 4.4).
    let unexplained: u32 = tags
        .iter()
        .filter(|t| t.day.days_to(since) <= 0 && !named.iter().any(|x| x.0 as u8 == t.code))
        .filter(|t| Craft::from_index(t.code as usize).is_some_and(|c| c.is_flaw()))
        .map(|t| t.lost as u32)
        .sum();
    // New skills he could learn (topic 2's tools at his spot, not yet his):
    // the staff's read of what each would add, biggest first.
    let mut tools: Vec<(f64, Value)> = Craft::for_position(pos)
        .filter(|c| c.info().kind == Kind::Tool && !named.iter().any(|x| x.0 == *c))
        .filter(|&c| p.player.craft.get(c).is_none_or(|it| craft::stage(c, it) != Stage::Games))
        .map(|c| {
            let have = p.player.craft.sev(c);
            let (mid, range) = gain_read(FULL * (0.6 - have).max(0.1), eye, reader, id, 300 + c as u64);
            let w8 = afm_engine::positions::weight(pos, c.owner());
            (
                mid * (0.5 + w8),
                json!({
                    "code": Point::Craft(c).code(),
                    "kind": "tool",
                    "name": c.name(),
                    "what": c.info().what,
                    "rating": c.owner().label(),
                    "gain": mid.round(),
                    "gain_range": range,
                    "started": have > 0.0,
                    "on": points.contains(&Point::Craft(c)),
                }),
            )
        })
        .collect();
    tools.sort_by(|a, b| b.0.same_cmp(&a.0));
    json!({
        "by": by,
        "set": w.points_of(id).len(),
        "points": pts,
        "seen": seen,
        "unexplained": unexplained,
        "tools": tools.into_iter().take(4).map(|x| x.1).collect::<Vec<_>>(),
        "eye": eye_words(eye),
        "teacher": teacher,
        "minutes": { "field": field.round(), "film": film.round() },
        "today": w.today.0,
        "buy_in": buy_in_words(buy),
        "ratings": super::focus_options(pos, w.open_development()),
    })
}

/// The seasons he has left with you, this one included (None for a pro).
pub(super) fn seasons_left(w: &World, i: usize) -> Option<u32> {
    use afm_engine::world::Stage as S;
    let p = &w.people[i];
    match p.stage {
        S::College => {
            use afm_engine::world::eligibility;
            Some(
                eligibility::seasons_left(p, eligibility::division_of(p, &w.programs), eligibility::next_season(w))
                    .max(1),
            )
        }
        S::HighSchool | S::PrepSchool => Some(((p.class_of - w.year).max(0) as u32 + 1).min(4)),
        _ => None,
    }
}

// The first manual selection replaces the staff's entire automatic list.
fn projected_count(points: &[Point], pick: Point, replaces_staff: bool) -> usize {
    if replaces_staff {
        1
    } else if points.contains(&pick) {
        points.len()
    } else {
        (points.len() + 1).min(2)
    }
}

#[test]
fn open_development_first_manual_priority_uses_the_whole_period() {
    let field = Point::Rating(Attr::FinesseRush);
    let film = Point::Rating(Attr::PlayRecognition);
    assert_eq!(projected_count(&[field], film, true), 1);
    assert_eq!(projected_count(&[field, film], film, true), 1);
    assert_eq!(projected_count(&[field], film, false), 2);
    assert_eq!(projected_count(&[field], field, false), 1);
    assert_eq!(projected_count(&[field, film], film, false), 2);
}

/// The projection before you pick (topic 9c): what this point gets him and
/// when, against his clock, through the staff's eye.
pub(super) fn project(w: &World, i: usize, eye: f64, code: u8) -> Result<Value, String> {
    let pt = Point::from_code(code).ok_or("No such focus.")?;
    let reader = crate::views::reader_key(w);
    let p = &w.people[i];
    let id = p.player.id;
    let pos = p.player.position;
    if let Some(c) = pt.craft()
        && !c.fits(pos)
    {
        return Err("That isn't a skill at his position.".into());
    }
    let rating = pt.rating();
    // No focus moves it: say what does instead of a projection.
    if pt.craft().is_none()
        && let Err(e) = drillable(w, rating)
    {
        return Ok(
            json!({ "code": code, "name": point_label(pt), "rating": rating.label(), "kind": "rating", "stuck": e }),
        );
    }
    let attrs = reads::attributes(w, i);
    let read = attrs.iter().find(|x| x.0 == rating).map(|x| x.1).unwrap_or(reads::Read::NotSeen);
    let (points, by) = points_now(w, id);
    let n = projected_count(&points, pt, by == "staff");
    let mins = point_minutes(w, id, pt, n);
    let half_eye = 0.15 + (20.0 - eye.clamp(1.0, 20.0)) / 40.0;
    let (teaching, _) = cw::room(w, pos);
    let buy = craft::buy_in(&p.player, p.trust as f64);
    let mut v = json!({
        "code": code,
        "name": point_label(pt),
        "rating": rating.label(),
        "kind": match pt.craft() { Some(c) if c.is_flaw() => "flaw", Some(_) => "tool", None => "rating" },
        "minutes": mins.round(),
        "buy_in": buy_in_words(buy),
        "on": points.contains(&pt),
    });
    // His skill in that situation now and once it holds (topic 9c.2).
    if let (Some(c), reads::Read::Range(lo, hi)) = (pt.craft(), read) {
        let size = FULL * believed(w, i, c, reader);
        let (gain, _) = gain_read(
            if c.is_flaw() { size } else { FULL * (0.6 - p.player.craft.sev(c)).max(0.1) },
            eye,
            reader,
            id,
            if c.is_flaw() { c as u64 } else { 300 + c as u64 },
        );
        let (now_lo, now_hi) = if c.is_flaw() {
            (lo as f64 - gain, hi as f64 - gain)
        } else {
            (lo as f64 + FULL * p.player.craft.sev(c), hi as f64 + FULL * p.player.craft.sev(c))
        };
        let fixed = if c.is_flaw() { (lo as f64, hi as f64) } else { (now_lo + gain, now_hi + gain) };
        v["situation"] = json!({
            "now": [now_lo.round().max(1.0), now_hi.round().min(reads::SHOWN_TOP)],
            "fixed": [fixed.0.round().max(1.0), fixed.1.round().min(reads::SHOWN_TOP)],
            "tell": c.info().tell,
        });
        // When it holds in games (topic 9c.4), on a copy of him as the
        // staff believes him (a wrong name is projected as if it were his).
        let mut q = p.player.clone();
        if c.is_flaw() && !q.craft.has(c) {
            q.craft.set(c, believed(w, i, c, reader));
        }
        // Counted on your calendar: only the weeks your staff has
        // individual time for it move it (on the field, or in the film room
        // for a film-room one).
        let on: Vec<bool> = afm_engine::training::seat::work_weeks(w, LOOK_WEEKS)
            .into_iter()
            .map(|(field, film)| if c.info().mental { film } else { field })
            .collect();
        let weeks = |m: f64| craft::weeks_to_hold_on(&q, c, &Teach { teaching, minutes: m, buy_in: buy }, &on);
        let left = seasons_left(w, i);
        let at = |wk: u32| w.today.add(7 * wk as i32);
        let hold = weeks(mins).map(|wk| {
            let lo = ((wk as f64) * (1.0 - half_eye)).round().max(0.0) as u32;
            let hi = ((wk as f64) * (1.0 + half_eye)).round() as u32;
            // The seasons of payoff after it holds: a season's games run
            // from September to December.
            let pay = left.map(|l| {
                (0..l)
                    .filter(|&k| {
                        let y = w.year + k as i32 + if w.today.month() >= 12 || w.today.month() <= 1 { 1 } else { 0 };
                        afm_engine::calendar::Date::ymd(y, 10, 15) >= at(wk)
                    })
                    .count()
            });
            // The months it holds between, as the card says them ("Mar 2026").
            json!({ "weeks": wk, "weeks_range": [lo, hi], "from": month_text(at(lo)), "to": month_text(at(hi)), "payoff": pay })
        });
        let more = weeks(mins + 15.0);
        v["hold"] = hold.unwrap_or(Value::Null);
        v["sooner"] = json!(match (weeks(mins), more) {
            (Some(a), Some(b)) if a > b => Some(a - b),
            _ => None,
        });
        v["seasons_left"] = json!(left);
        v["sure"] = json!(sure_words(eye, w.tags_of(id).filter(|t| t.code == c as u8).map(|t| t.shows as u32).sum()));
        v["mine"] = json!(!c.is_flaw() || p.player.craft.has(c));
    }
    if w.open_development() && afm_engine::open_learning::drilled(rating) {
        let (pays, rest) = p.player.learning.unwrap_or_default().next_week(rating, w.today.0);
        v["fresh"] = json!(fresh_words(pays, rest, points.iter().any(|x| x.rating() == rating)));
    }
    // The rating it grows, by the year's end, with it and without (topic
    // 5b.6), and by his last season (9c.5), grown on copies of him.
    let open = w.open_development();
    let years = seasons_left(w, i).unwrap_or(if open { 3 } else { 2 }).clamp(1, 4);
    // The minutes it gets over the coming year, not last week's alone.
    let year_mins = cw::focus_minutes_ahead(w, id, rating) / n as f64;
    if pt.craft().is_none() {
        v["minutes"] = json!(year_mins.round());
    }
    let grown = cw::focus_projection(w, id, rating, year_mins, years);
    // Each read moves the staff's own read of him now by what the copies
    // grew, so the projection and today's range never disagree.
    let truth = p.player.attributes.get(rating);
    let wide = |x: f64, k: f64| -> Value {
        let grow = (2.0 + (20.0 - eye.clamp(1.0, 20.0)) / 5.0) * (k - 1.0);
        match read {
            reads::Read::Range(lo, hi) => {
                let d = x - truth;
                json!([
                    (lo as f64 + d - grow).round().clamp(1.0, reads::SHOWN_TOP),
                    (hi as f64 + d + grow).round().clamp(1.0, reads::SHOWN_TOP)
                ])
            }
            reads::Read::NotSeen => Value::Null,
        }
    };
    // The two ranges stand as far apart as the gap says, whole points.
    if let Some(&(without, with)) = grown.first() {
        let gap = (with - without).round();
        v["year_end"] = json!({
            "without": wide(without, 1.0),
            "with": wide(without + gap, 1.0),
            "gap": gap,
            "minutes": year_mins.round(),
            "why": (gap < 1.0).then(|| little_words(p, rating, year_mins, without - truth)),
        });
    }
    if let Some(&(without, with)) = grown.last() {
        let gap = (with - without).round();
        v["last_season"] = json!({
            "years": years,
            "without": wide(without, 1.5),
            "with": wide(without + gap, 1.5),
            "gap": gap,
        });
        // A rating on its way down: say that age does it.
        if without < truth - 0.5 && age_on(&p.player, rating, years - 1) == AgeOn::Falling {
            v["age"] = json!(age_words(pos, rating, p.player.learning.is_some()));
        }
    }
    // Year by year in an open career, where a focus adds up over them.
    if open {
        let row = |(k, &(without, with)): (usize, &(f64, f64))| {
            let guess = 1.0 + 0.25 * k as f64;
            let gap = (with - without).round();
            json!({ "without": wide(without, guess), "with": wide(without + gap, guess), "gap": gap })
        };
        v["years"] = Value::Array(grown.iter().enumerate().map(row).collect());
    }
    // A body rating's years run from today, a taught skill's end with the
    // football year.
    v["from_today"] = json!(!(open && afm_engine::open_learning::teachable(rating)));
    // Two points share his individual time.
    if n == 2 {
        let other = points.iter().copied().find(|&x| x != pt);
        v["split"] = json!(other.map(|o| {
            let whole = if o.craft().is_some() {
                point_minutes(w, id, o, 1)
            } else {
                cw::focus_minutes_ahead(w, id, o.rating())
            };
            let name = if o.craft().is_some() { point_label(o) } else { o.rating().label().to_string() };
            json!({ "with": name, "from": whole.round(), "to": (whole / 2.0).round(), "set": points.len() > 1 || points.contains(&pt) })
        }));
    }
    v["now"] = read.json();
    v["eye"] = json!(eye_words(eye));
    Ok(v)
}

/// How fresh a drill is for him (open careers, Cain's D05): what it pays
/// next week against one he hasn't done lately, as a label and a line.
fn fresh_words(pays: f64, rest: u32, on: bool) -> [String; 2] {
    let less = (100.0 * (1.0 - pays)).round();
    let more = (100.0 * (1.0 / pays - 1.0)).round();
    let back = format!("about {rest} week{}", if rest == 1 { "" } else { "s" });
    if pays >= afm_engine::open_learning::AS_NEW {
        ["Fresh".into(), "The same drill pays less every week, and rest brings it back.".into()]
    } else if !on {
        ["Not rested yet".into(), format!("He worked on it lately. It is back to fresh in {back}.")]
    } else if pays > 0.75 {
        ["Still paying".into(), format!("It pays {less}% less than a new drill now.")]
    } else {
        [
            "Getting stale".into(),
            format!("A new drill would pay about {more}% more now. This one is fresh again after {back} of rest."),
        ]
    }
}

/// Whether individual work slows a rating's fall with age: a skill's, never
/// the body's.
fn slows(a: Attr) -> bool {
    a.profile().group != afm_engine::attributes::AttributeGroup::Physical
}

/// Why a rating goes down whatever he works on.
fn age_words(pos: Position, a: Attr, open: bool) -> String {
    format!(
        "Age takes it down, not the focus: {}'s {} usually starts to go around {:.0}. {}",
        crate::lane_help::article(pos),
        afm_engine::text::lower(a.label()),
        usual_decline_age(pos, a, open),
        if slows(a) {
            "Work on it slows that, by up to a third."
        } else {
            "Individual work doesn't slow the body's decline."
        }
    )
}

/// Why a focus shows less than a point in a year: his age, his minutes, or
/// how close he is to where he is heading (`alone`: what he gains without it).
fn little_words(p: &Person, a: Attr, minutes: f64, alone: f64) -> String {
    match age_on(&p.player, a, 0) {
        AgeOn::Falling if slows(a) => {
            "Little difference: age takes from it now, and work on it only slows that.".into()
        }
        AgeOn::Falling => "Little difference: age takes from it now, and individual work doesn't slow the body.".into(),
        AgeOn::Grown => "Little difference: his growing years for it are behind him.".into(),
        AgeOn::Growing if minutes < 12.0 => {
            format!("Little difference: he gets only about {minutes:.0} min a week for it over the year.")
        }
        AgeOn::Growing if alone < 1.0 => "Little difference: he is close to where he can get in it.".into(),
        AgeOn::Growing => format!(
            "Little difference: he grows about {alone:.0} on his own, and {minutes:.0} min a week adds less than a point to that."
        ),
    }
}

/// Whether a focus can go on a skill: six of them only move with what he
/// goes through in an open career.
pub(crate) fn drillable(w: &World, a: Attr) -> Result<(), String> {
    if w.open_development() && afm_engine::open_learning::lived(a) {
        return Err(format!("No drill moves {}. {}", a.label(), crate::lane_help::lives(a)));
    }
    Ok(())
}

/// Sets his points of emphasis from the screen's codes (topic 5): at most
/// two, each a rating, or a flaw or tool at his spot. Returns the flaw he
/// turned down, if any.
pub(super) fn set(w: &mut World, id: u32, codes: &[u8]) -> Result<Option<String>, String> {
    let i = crate::views::person_index(w, id).ok_or("No such player.")?;
    let pos = w.people[i].player.position;
    let mut pts = Vec::new();
    for &c in codes.iter().take(2) {
        let pt = Point::from_code(c).ok_or("No such focus.")?;
        if let Point::Craft(k) = pt
            && !k.fits(pos)
        {
            return Err("That isn't a skill at his position.".into());
        }
        if let Point::Rating(a) = pt {
            if !Attr::ALL.contains(&a) {
                return Err("No such skill.".into());
            }
            drillable(w, a)?;
        }
        pts.push(pt);
    }
    Ok(w.set_points(id, &pts).map(|c| c.name().to_string()))
}
