//! What each practice gave back (training topic 8, "read its summary";
//! the hands-on sanity check's 3.5): the week's charted team snaps by the
//! day they were practised (`training::practice::day_logs`), each day shown
//! once its practice is over: the offense against the defense, the
//! scrimmage, who stood out, the one-on-ones, the coaches' notes and who
//! was hurt; then the same for each period, which can be watched
//! (`lane_views`), and what the week has put in so far, by concept family.

use afm_engine::calendar::{Date, Moment, Weekday};
use afm_engine::game::playbook::Family;
use afm_engine::training::days::seat_practice_end;
use afm_engine::training::plan::{Kind, Period as Planned, SITUATIONS};
use afm_engine::training::practice::period_snaps;
use afm_engine::training::seat::{DayLine, DayLog, PeriodLog, WeekLog};
use afm_engine::world::World;
use serde_json::{Value, json};

use super::{grade_words, link_player};
use crate::views::{TeamRef, date_text, mine, person_index};

/// The day a report is for.
fn date_of(l: &WeekLog, d: &DayLog) -> Date {
    l.monday.add(d.day as i32)
}

/// When that practice ended, Eastern.
fn end_of(w: &World, l: &WeekLog, d: &DayLog) -> Moment {
    seat_practice_end(w, date_of(l, d))
}

/// The days of a week whose practice is over, in order.
pub(super) fn shown<'a>(w: &'a World, l: &'a WeekLog) -> impl Iterator<Item = &'a DayLog> + 'a {
    let now = w.now();
    l.days.iter().filter(move |d| end_of(w, l, d) <= now)
}

/// Whether the week's last practice is over, so its grades and battles are
/// all in (a week logged before the day reports counts as over).
pub(super) fn week_over(w: &World, l: &WeekLog) -> bool {
    l.days.last().is_none_or(|d| end_of(w, l, d) <= w.now()) || l.monday.add(7) <= w.today
}

/// A period of a practice that is over, with charted snaps.
pub(crate) struct Period<'a> {
    pub week: &'a WeekLog,
    pub log: &'a PeriodLog,
    pub date: Date,
    plan: Option<&'a Planned>,
}

impl<'a> Period<'a> {
    /// The period at `at` in the plan of the practice on `day` (the date's
    /// number). None before that practice is over.
    pub fn find(w: &'a World, day: i32, at: usize) -> Option<Period<'a>> {
        let l = w.training.log.iter().rev().find(|l| (0..7).contains(&(day - l.monday.0)))?;
        let d = shown(w, l).find(|d| date_of(l, d).0 == day)?;
        let log = d.periods.iter().find(|p| p.at as usize == at)?;
        let plan = l.week.days.get(d.day as usize).and_then(|x| x.periods.get(at));
        Some(Period { week: l, log, date: date_of(l, d), plan })
    }

    /// "Tuesday: Situations, third down".
    pub fn title(&self) -> String {
        let day = Weekday::ALL[(self.date.0 - self.week.monday.0).clamp(0, 6) as usize].name();
        format!("{day}: {}", self.plan.map_or("Practice".to_string(), period_label))
    }

    /// Whether the film's play `n` (counted from 1) is one of its snaps.
    pub fn has(&self, n: u32) -> bool {
        self.log.plays.iter().any(|&k| k as u32 + 1 == n)
    }
}

/// A period's name with its situation: "Situations, third down". A team
/// period past base is this week's install against the opponent's looks.
fn period_label(p: &Planned) -> String {
    let what =
        SITUATIONS.get(p.what as usize).filter(|_| p.what > 0 && matches!(p.kind, Kind::Team | Kind::Situations));
    match what {
        Some(x) => format!("{}, {}", p.name(), afm_engine::text::lower(x)),
        None => p.name(),
    }
}

/// Who won the day, from the offense's snaps on schedule (proposed, not
/// confirmed: over half the offense's, two in five or fewer the defense's).
fn verdict(x: &DayLine) -> &'static str {
    if x.snaps == 0 {
        return "no team snaps";
    }
    let r = x.won as f64 / x.snaps as f64;
    if r > 0.5 {
        "the offense won the day"
    } else if r <= 0.4 {
        "the defense won the day"
    } else {
        "an even day"
    }
}

/// Who won a period, on the day's lines. A handful of snaps says little.
fn period_verdict(x: &DayLine) -> &'static str {
    if x.snaps < 4 {
        return "too few snaps to say";
    }
    match verdict(x) {
        "the offense won the day" => "the offense won it",
        "the defense won the day" => "the defense won it",
        _ => "even",
    }
}

fn line_json(x: &DayLine) -> Value {
    json!({
        "snaps": x.snaps,
        "won": x.won,
        "pct": if x.snaps == 0 { 0 } else { (100.0 * x.won as f64 / x.snaps as f64).round() as u32 },
        "touchdowns": x.touchdowns,
        "big": x.big,
        "takeaways": x.takeaways,
        "sacks": x.sacks,
        "verdict": verdict(x),
    })
}

/// A position coach's word on a man after the day, through his eye (the
/// grade the staff see). None when you coach his room yourself.
fn coach_note(w: &World, t: Option<TeamRef>, id: u32, grade: u8) -> Option<String> {
    coach_says(w, t, id, &format!("was {} today", grade_words(grade)))
}

/// "Receivers coach Dale Pratt: Marcus Webb (WR) " and what he says of him.
fn coach_says(w: &World, t: Option<TeamRef>, id: u32, says: &str) -> Option<String> {
    let i = person_index(w, id)?;
    let c = super::teacher(w, t?, i);
    if c["you"].as_bool().unwrap_or(false) {
        return None;
    }
    let name = c["name"].as_str()?;
    let title = c["title"].as_str().unwrap_or("coach");
    Some(format!("{} {name}: {} {says}.", afm_engine::text::upper_first(title), link_player(w, id),))
}

/// The coaches on one period: his best man, the one who had it worst when
/// he lost his reps, and the man who missed his assignment most.
fn period_notes(w: &World, t: Option<TeamRef>, p: &PeriodLog) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(&(id, g)) = p.best.first().filter(|x| x.1 >= 57) {
        v.extend(coach_says(w, t, id, &format!("was {}", grade_words(g))));
    }
    if let Some(&(id, g)) = p.worst.first().filter(|x| x.1 <= 56) {
        v.extend(coach_says(w, t, id, &format!("was {}", grade_words(g))));
    }
    if let Some(&(id, n)) = p.busts.first() {
        let times = match n {
            1 => "once".to_string(),
            2 => "twice".to_string(),
            n => format!("{n} times"),
        };
        v.extend(coach_says(w, t, id, &format!("missed his assignment {times}")));
    }
    v
}

/// One period of a practice: what was planned, and what its charted snaps
/// gave back. A period of drills has minutes only.
fn period_json(w: &World, l: &WeekLog, d: &DayLog, at: usize, p: &Planned) -> Value {
    let mut v = json!({
        "at": at,
        "kind": p.kind.name(),
        "label": period_label(p),
        "min": p.min,
        "contact": p.contact.label(),
        "reps": period_snaps(p).round(),
    });
    let Some(x) = d.periods.iter().find(|x| x.at as usize == at) else { return v };
    let named = |v: &[(u32, u8)]| {
        v.iter().map(|&(id, g)| json!({ "link": link_player(w, id), "grade": g })).collect::<Vec<_>>()
    };
    let mut line = line_json(&x.line);
    line["verdict"] = json!(period_verdict(&x.line));
    let families: Vec<Value> = x
        .families
        .iter()
        .filter_map(|f| {
            let fam = Family::ALL.get(f.family as usize)?;
            Some(
                json!({ "name": fam.name(), "offense": fam.offense(), "reps": f.reps, "won": f.won, "busts": f.busts }),
            )
        })
        .collect();
    v["gave"] = json!({
        "line": line,
        "best": named(&x.best),
        "worst": named(&x.worst),
        "battles": x.battles.iter().map(|&(a, b, x, y)| json!({ "a": link_player(w, a), "b": link_player(w, b), "aw": x, "bw": y })).collect::<Vec<_>>(),
        "busts": x.busts.iter().map(|&(id, n)| json!({ "link": link_player(w, id), "n": n })).collect::<Vec<_>>(),
        "families": families,
        "notes": period_notes(w, mine(w), x),
        "film": !l.film.is_empty(),
        // A one-on-one period's two stations, side by side.
        "ones": (p.kind == Kind::OneOnOnes).then(|| json!({
            "rush": x.ones[0], "held": x.ones[1], "routes": x.ones[2], "caught": x.ones[3],
        })),
        "seven": p.kind == Kind::SevenOnSeven,
    });
    v
}

/// What the week's practices so far have put in: each concept family with
/// its charted reps, how often its own side won them and missed
/// assignments, and how well your two-deep knows it now. A family on this
/// week's call sheet with no rep yet is there too. None before the week's
/// first practice is over.
pub(super) fn installs(w: &World, monday: Date) -> Option<Value> {
    let l = w.training.log.iter().rev().find(|l| l.monday == monday)?;
    let mut sum: Vec<(u32, u32, u32)> = vec![(0, 0, 0); Family::ALL.len()];
    for f in shown(w, l).flat_map(|d| &d.periods).flat_map(|p| &p.families) {
        let x = sum.get_mut(f.family as usize)?;
        *x = (x.0 + f.reps as u32, x.1 + f.won as u32, x.2 + f.busts as u32);
    }
    if sum.iter().all(|x| x.0 == 0) {
        return None;
    }
    let sheet = afm_engine::world::plans::sheet_families(w);
    let grasp = crate::lane_gameplan::installs::grasp_by_family(w);
    let rows: Vec<Value> = Family::ALL
        .iter()
        .filter_map(|&f| {
            let (reps, won, busts) = sum[f as usize];
            let on_sheet = sheet.iter().any(|x| x.0 == f);
            if reps == 0 && !on_sheet {
                return None;
            }
            let know = grasp.as_ref().map(|(ready, v)| (v[f as usize], v[f as usize] >= *ready));
            Some(json!({
                "name": f.name(),
                "offense": f.offense(),
                "reps": reps,
                "pct": if reps == 0 { None } else { Some((100.0 * won as f64 / reps as f64).round()) },
                "busts": busts,
                "sheet": on_sheet,
                "now": know.map(|x| (100.0 * x.0).round()),
                "ready": know.map(|x| x.1),
            }))
        })
        .collect();
    Some(json!({
        "rows": rows,
        "ready": grasp.map(|x| (100.0 * x.0).round()),
        "left": l.days.len() - shown(w, l).count(),
    }))
}

/// One practice's report.
pub(super) fn day_json(w: &World, l: &WeekLog, d: &DayLog) -> Value {
    let date = date_of(l, d);
    let t = mine(w);
    let day = l.week.days.get(d.day as usize);
    let periods: Vec<Value> = day
        .map(|x| {
            x.periods
                .iter()
                .enumerate()
                .filter(|(_, p)| p.kind.on_field())
                .map(|(at, p)| period_json(w, l, d, at, p))
                .collect()
        })
        .unwrap_or_default();
    let named = |v: &[(u32, u8)]| {
        v.iter().map(|&(id, g)| json!({ "link": link_player(w, id), "grade": g })).collect::<Vec<_>>()
    };
    let mut notes: Vec<String> = Vec::new();
    notes.extend(d.best.first().and_then(|&(id, g)| coach_note(w, t, id, g)));
    notes.extend(d.worst.first().and_then(|&(id, g)| coach_note(w, t, id, g)));
    let hurt: Vec<Value> = w
        .training
        .hurt
        .iter()
        .filter(|h| h.how == "practice" && h.from == date)
        .map(|h| json!({ "link": link_player(w, h.id), "what": h.kind.map_or(h.how.clone(), |k| k.name().to_string()), "until": date_text(h.until) }))
        .collect();
    json!({
        "date": date_text(date),
        // The day a period's film is asked for by (`Period::find`).
        "day": date.0,
        "weekday": Weekday::ALL[(d.day as usize).min(6)].name(),
        "today": date == w.today,
        "minutes": day.map_or(0, |x| x.field()),
        "periods": periods,
        "team": line_json(&d.team),
        "scrimmage": d.scrimmage.as_ref().map(line_json),
        "best": named(&d.best),
        "worst": named(&d.worst),
        "battles": d.battles.iter().map(|&(a, b, x, y)| json!({ "a": link_player(w, a), "b": link_player(w, b), "aw": x, "bw": y })).collect::<Vec<_>>(),
        "notes": notes,
        "hurt": hurt,
    })
}

/// This week's practices that are over, newest first.
pub(super) fn this_week(w: &World, monday: Date) -> Vec<Value> {
    let Some(l) = w.training.log.iter().rev().find(|l| l.monday == monday) else { return Vec::new() };
    let mut v: Vec<Value> = shown(w, l).map(|d| day_json(w, l, d)).collect();
    v.reverse();
    v
}

/// The practices that ended in (`from`, `now`], each as one line for the
/// stop card, with its moment: the day's verdict, its scrimmage, the man
/// who stood out, the one-on-one with the most reps and who was hurt.
pub(crate) fn stop_rows(w: &World, from: Moment, now: Moment) -> Vec<(Moment, String)> {
    let mut out = Vec::new();
    for l in w.training.log.iter().rev().take(2) {
        for d in &l.days {
            let at = end_of(w, l, d);
            if at <= from || at > now {
                continue;
            }
            let date = date_of(l, d);
            let mut s = format!(
                "Practice over: {} charted team snaps, {} ({}% on schedule).",
                d.team.snaps,
                verdict(&d.team),
                if d.team.snaps == 0 { 0 } else { (100.0 * d.team.won as f64 / d.team.snaps as f64).round() as u32 }
            );
            if let Some(x) = &d.scrimmage {
                s.push_str(&format!(
                    " In the scrimmage the offense scored {} {} on {} snaps; the defense took the ball away {} {} and had {} {}.",
                    x.touchdowns,
                    if x.touchdowns == 1 { "touchdown" } else { "touchdowns" },
                    x.snaps,
                    x.takeaways,
                    if x.takeaways == 1 { "time" } else { "times" },
                    x.sacks,
                    if x.sacks == 1 { "sack" } else { "sacks" },
                ));
            }
            if let Some(&(id, g)) = d.best.first() {
                s.push_str(&format!(" {} stood out ({g}).", link_player(w, id)));
            }
            if let Some(&(a, b, x, y)) = d.battles.first() {
                s.push_str(&format!(" {} beat {} {x}-{y} in their one-on-ones.", link_player(w, a), link_player(w, b)));
            }
            let hurt = w.training.hurt.iter().filter(|h| h.how == "practice" && h.from == date).count();
            if hurt > 0 {
                s.push_str(&format!(" {hurt} hurt."));
            }
            out.push((at, s));
        }
    }
    out
}
