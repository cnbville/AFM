//! Every week from January to August has its beat (GR56): what is on the
//! year's real calendar that week, your beat and what is at stake, read from
//! each year's dates (`calendar::anchors`) and recruiting periods
//! (`calendar::recruiting_period`), never from a table of fixed dates. The
//! 35-week sheet in `docs/design/ground/months.md` is the 2026 reading of
//! these rules. From September the season runs and Ground goes on under it.

use crate::calendar::short_text;
use crate::calendar::{Date, Period, Weekday, YearDates};
use crate::world::World;
use crate::world::scoreboard::Serves;

/// One week's beat.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Beat {
    /// Week 1 is the week of January 1; weeks past 35 are the season's.
    pub week: u8,
    pub monday: Date,
    /// "Quiet", "Contact from 15 Apr", "Dead to 4 Feb, then quiet".
    pub period: String,
    /// What is on the calendar, dated, in order.
    pub on: Vec<(Date, String)>,
    /// Your beat ("The road opens Wednesday; the spring game is Saturday").
    pub beat: String,
    /// What is at stake.
    pub stake: String,
    /// Which goals on your scoreboard the week serves (the letter names them).
    pub serves: Serves,
}

impl Beat {
    /// The Monday letter's first line: "Week 16: the road opens Wednesday,
    /// the spring game is Saturday."
    pub fn line(&self) -> String {
        format!("Week {}: {}.", self.week, crate::text::lower_first(&self.beat))
    }
}

/// The season's dates a day belongs to (the football year runs from the
/// day after the Super Bowl; sanity check O2: `World::season_of`).
pub fn dates_for(w: &World, d: Date) -> YearDates {
    w.season_dates(w.season_of(d))
}

/// The week number of a Monday: week 1 holds January 1.
pub fn week_number(monday: Date) -> u8 {
    let jan1 = Date::ymd(monday.add(6).year(), 1, 1);
    let first = jan1.on_or_before(Weekday::Mon);
    (1 + first.days_to(monday).div_euclid(7)).clamp(1, 53) as u8
}

/// Memorial Day: the last Monday of May.
pub fn memorial_day(year: i32) -> Date {
    Date::last_weekday(year, 5, Weekday::Mon)
}

/// The day the May list comes in (GR57): the day after Memorial Day.
pub fn may_list_day(year: i32) -> Date {
    memorial_day(year).add(1)
}

/// The week's periods in words.
fn period_words(w: &World, monday: Date) -> String {
    if !crate::calendar::has_calendar(w.calendar_division()) {
        return "No recruiting calendar at your level".into();
    }
    let ps: Vec<Period> = (0..7).map(|k| w.your_period(monday.add(k))).collect();
    let name = |p: Period| match p {
        Period::Contact => "contact",
        Period::Evaluation => "evaluation",
        Period::Quiet => "quiet",
        Period::Dead => "dead",
    };
    let mut runs: Vec<(Period, i32)> = Vec::new();
    for (k, &p) in ps.iter().enumerate() {
        if runs.last().is_none_or(|r| r.0 != p) {
            runs.push((p, k as i32));
        }
    }
    let cap = crate::text::upper_first;
    match runs.len() {
        1 => cap(name(runs[0].0)),
        2 => {
            let (a, b) = (runs[0], runs[1]);
            if b.0 == Period::Dead || a.0 == Period::Dead && b.1 >= 4 {
                format!("{}, {} from {}", cap(name(a.0)), name(b.0), short_text(monday.add(b.1)))
            } else if a.0 == Period::Dead {
                format!("Dead to {}, then {}", short_text(monday.add(b.1 - 1)), name(b.0))
            } else {
                format!("{} from {}", cap(name(b.0)), short_text(monday.add(b.1)))
            }
        }
        _ => cap(&runs
            .iter()
            .map(|r| format!("{} from {}", name(r.0), short_text(monday.add(r.1))))
            .collect::<Vec<_>>()
            .join(", ")),
    }
}

/// The first and last day of a program's spring road in a season
/// (`road::window`).
pub fn spring_road(w: &World, prog: usize, season: i32) -> Option<(Date, Date)> {
    let open = |d: Date| super::road::window(w, prog, d) == Some(super::road::Window::Spring);
    let first = (0..92).map(|k| Date::ymd(season, 3, 1).add(k)).find(|&d| open(d))?;
    let mut last = first;
    while open(last.add(1)) {
        last = last.add(1);
    }
    Some((first, last))
}

/// The first day of a program's summer dead period, in June or July: FBS's
/// only (the FCS stays quiet to August, nobody below has one).
pub fn summer_dead(w: &World, prog: usize, season: i32) -> Option<Date> {
    (0..40).map(|k| Date::ymd(season, 6, 3).add(k)).find(|&d| w.period(prog, d) == Period::Dead)
}

/// The June camps you run: the second and third Saturdays. The dates your
/// staff adds are `scouting::camp::dates`.
pub fn camp_days(season: i32) -> [Date; 2] {
    [Date::nth_weekday(season, 6, Weekday::Sat, 2), Date::nth_weekday(season, 6, Weekday::Sat, 3)]
}

/// The January weeks the portal's window takes: the takeover's in your
/// first year, your own roster's in every later one. Ground's scenes rest
/// through them.
pub(crate) fn in_portal_weeks(monday: Date) -> bool {
    portal_first(monday, crate::calendar::anchors::january_window(monday.add(6).year() - 1).1)
}

fn portal_first(monday: Date, pc: Date) -> bool {
    monday.add(6).month() == 1 && monday <= pc
}

/// The week's beat.
pub fn beat(w: &World, monday: Date) -> Beat {
    let monday = monday.on_or_before(Weekday::Mon);
    let sun = monday.add(6);
    let week = week_number(monday);
    let y = dates_for(w, monday.add(3));
    // The January before a season's dates is the last season's, and the
    // spring's are this one's.
    let prev = if y.start > Date::ymd(sun.year(), 1, 1) { YearDates::new(y.season - 1) } else { y.clone() };
    let s = sun.year();
    let inside = |d: Date| d >= monday && d <= sun;
    let mut on: Vec<(Date, String)> = Vec::new();
    let mut add = |d: Date, t: &str| {
        if inside(d) {
            on.push((d, t.to_string()));
        }
    };
    // January: the portal and the takeover, the coaching changes, the
    // services' winter update, signing day.
    let (po, pc) = crate::calendar::anchors::january_window(s - 1);
    add(po, "The portal opens");
    add(pc, "The portal closes");
    add(Date::ymd(s, 1, 20), "High school coaching changes");
    for (d, k) in crate::world::scouting::services::update_days(s) {
        if k != "fall" {
            add(d, &format!("The services' {k} update"));
        }
    }
    let nsd = if prev.signing_day.year() == s { prev.signing_day } else { y.signing_day };
    add(nsd, "Signing day, 7 AM");
    // Lane G6: your AD's talk the day after, the February meeting the
    // Monday after, the coordinator at your door in your first season, and
    // the verdict the week before your first game.
    add(nsd.add(1), "Your AD's office: the class and what's next");
    add(nsd.add(1).on_or_after(Weekday::Mon), "The February meeting");
    if let Some(door) = w.ground.campaign.guide.door {
        add(door, "Your coordinator at your door");
    }
    if let Some(prog) = crate::world::ground::campaign::seat(w) {
        add(crate::world::ground::campaign::verdict_day(w, prog, y.season), "The verdict at the map");
    }
    let sat = monday.add(5);
    if crate::calendar::junior_day(w.calendar_division(), sat) {
        add(sat, "Junior day");
    }
    add(y.combine_start, "The NFL combine");
    // None under a Level Two penalty for grades (`apr`).
    let spring = !super::seat_program(w).is_some_and(|c| crate::world::apr::loses_spring(w, c, y.season));
    if spring {
        add(y.spring_practice.0, "Spring practice opens");
    }
    add(y.official_visits_from, "Official visits open for juniors");
    let prog = super::seat_program(w);
    let road = prog.and_then(|p| spring_road(w, p, y.season));
    if let Some((a, b)) = road {
        add(a, "The spring road opens");
        add(b, "The road closes");
    }
    if spring {
        add(y.spring_game, "The spring game");
    }
    add(y.draft[0].date, "The NFL draft");
    add(y.spring_term_end, "Your spring term ends");
    add(memorial_day(s), "Memorial Day");
    add(may_list_day(s), "The May list");
    add(y.summer_enrollment, "Your signees arrive");
    for (k, d) in camp_days(y.season).into_iter().enumerate() {
        add(d, if k == 0 { "Your first Saturday camp" } else { "Your second Saturday camp" });
    }
    if let Some(prog) = prog {
        for d in crate::world::scouting::camp::staff_days(w, prog, y.season) {
            add(d, "Your staff's camp");
        }
        for c in crate::world::combines::stops(y.season) {
            add(c.date, &format!("The {} open combine", c.city));
        }
        for s in crate::world::scouting::satellite::this_june(w, prog, y.season) {
            add(s.date, &format!("A satellite camp at {}", w.program_name(s.host as usize)));
        }
    }
    add(crate::world::hs_year::transfer_day(y.season), "High school transfers and reclasses");
    if let Some(d) = prog.and_then(|p| summer_dead(w, p, y.season)) {
        add(d, "The summer dead period opens");
    }
    add(Date::ymd(s, 7, 1), "NIL payday");
    add(Date::ymd(s, 7, 4), "The Fourth");
    add(y.media_days.0, "Media days open");
    add(y.media_days.1, "Media days close");
    add(y.coaches_preseason_poll, "The coaches' poll");
    add(y.fall_camp, "Fall camp opens");
    add(y.ap_preseason_poll, "The AP poll");
    add(y.hs_school_start, "High schools open");
    if let Some(d) = y.cfb_opener() {
        add(d, if y.cfb_week_number(d) == Some(0) { "Week 0" } else { "Week 1" });
    }
    on.sort_by_key(|x| x.0);
    on.dedup();
    let has = |t: &str| on.iter().find(|x| x.1.starts_with(t)).map(|x| x.0);
    let day = |d: Date| d.weekday().name();
    let period = period_words(w, monday);
    let open = |d: Date| road.is_some_and(|(a, b)| d >= a && d <= b);
    let (beat, stake, serves): (String, &str, Serves) = if let Some(d) = has("Signing day") {
        (format!("signing day is {}, then your AD's office", day(d)), "The class you start from", Serves::Class)
    } else if has("The February meeting").is_some() {
        ("the February meeting: the spring's goals, then the road plan".into(), "Your goals", Serves::Class)
    } else if has("The verdict at the map").is_some() {
        ("the verdict before the season".into(), "The verdict", Serves::Class)
    } else if portal_first(monday, pc) {
        // The takeover only while you are taking over.
        let first = if crate::world::ground::campaign::waits(w, monday.max(Date::ymd(s, 1, 1))) {
            "Ground waits: the takeover and the portal come first".to_string()
        } else if pc <= sun {
            format!("the portal comes first: it closes {}", day(pc))
        } else {
            format!("the portal comes first: it closes on {}", crate::calendar::day_text(pc))
        };
        (first, "Your roster", Serves::Season)
    } else if monday.month() == 1 && nsd > sun {
        if nsd <= sun.add(7) {
            ("the last calls and home visits before signing day".into(), "The class", Serves::Class)
        } else {
            (
                "your staff on the road: home visits with your commits and next year's schools".into(),
                "Saving the class; the first find",
                Serves::Class,
            )
        }
    } else if has("Spring practice opens").is_some() {
        (
            "spring practice opens: your first open practice for coaches".into(),
            "Warmth with many coaches",
            Serves::Class,
        )
    } else if has("Official visits open").is_some() {
        (
            "official visit invitations go out: the kids book their weekends for late May and June".into(),
            "Who visits",
            Serves::Class,
        )
    } else if let Some(d) = has("The spring road opens") {
        let mut b = format!("the road opens {}", day(d));
        if let Some(g) = has("The spring game") {
            b.push_str(&format!(", the spring game is {}", day(g)));
        }
        (b, "First leads", Serves::Class)
    } else if road.is_some_and(|(a, _)| a > sun && a.days_to(sun) > -8) {
        ("the road plan for the opening: who goes where first".into(), "Being first", Serves::Class)
    } else if let Some(d) = has("The road closes") {
        (format!("the road's last days: it closes {}", day(d)), "The days left", Serves::Class)
    } else if has("The NFL draft").is_some() && open(monday.add(1)) {
        ("the road, with your draft picks in every pitch".into(), "Proof", Serves::Class)
    } else if has("The services' spring update").is_some() && open(monday.add(1)) {
        ("the road, and your finds against the services' new lists".into(), "The hunt", Serves::Class)
    } else if open(monday.add(1)) && monday.month() <= 6 {
        ("the road: your men at high school spring practices".into(), "Names", Serves::Class)
    } else if has("The May list").is_some() {
        (
            "the May list, then your first official visit weekend after the road".into(),
            "Who gets your officials",
            Serves::Class,
        )
    } else if has("Your signees arrive").is_some() {
        ("your first real look at the class you signed; an official visit weekend".into(), "Commitments", Serves::Class)
    } else if has("Your first camp").is_some() || has("Your second camp").is_some() {
        ("your camp, and an official visit weekend".into(), "Names, times, offers", Serves::Class)
    } else if has("The summer dead period").is_some() {
        ("the phones: the kids decide after their officials".into(), "Commitments", Serves::Class)
    } else if has("NIL payday").is_some() {
        ("the announcements and the flips".into(), "Holding what you have", Serves::Class)
    } else if has("Media days open").is_some() {
        ("media days".into(), "Your name", Serves::Nothing)
    } else if sun.month() == 7 && monday.day() >= 18 {
        ("your state's coaches' convention and your AD's season goals".into(), "His season goals", Serves::Season)
    } else if sun.month() == 7 {
        ("a quiet July: a week off, if you take it".into(), "Rest, your family", Serves::Family)
    } else if has("Fall camp opens").is_some() || monday.month() == 8 && monday.day() < 17 {
        ("recruits at camp practice; the phones".into(), "The race in public", Serves::Class)
    } else if monday.month() == 8 {
        ("the verdict before the season".into(), "The verdict", Serves::Class)
    } else if has("Junior day").is_some() {
        (
            "junior day: the families on campus, and who you offer".into(),
            "The juniors' first look at you",
            Serves::Class,
        )
    } else {
        match w.your_period(monday.add(2)) {
            Period::Quiet => ("your campus: visits and the phones".into(), "Interest", Serves::Class),
            Period::Dead => ("the phones".into(), "Holding what you have", Serves::Class),
            Period::Evaluation => ("Friday nights and your evaluation days".into(), "Names", Serves::Class),
            Period::Contact => ("the road and home visits".into(), "Commitments", Serves::Class),
        }
    };
    Beat { week, monday, period, on, beat: crate::text::upper_first(&beat), stake: stake.to_string(), serves }
}
