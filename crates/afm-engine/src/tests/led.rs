//! Who led each game (`world::led`): a suspended head coach's games go on
//! his stand-in's record and off what his boss judges, at every level and in
//! your seat; a coach out sick keeps his; a man who leaves in season has the
//! games he led and the next man none of them; and a season saved halfway
//! ends the same.

use crate::calendar::{Date, Level};
use crate::world::coach::Employer;
use crate::world::data::Division;
use crate::world::infractions::association::Out;
use crate::world::infractions::suspension::{self, By};
use crate::world::infractions::{self as inf, Channel, Forum, Org, Penalty};
use crate::world::led::{self, Tally};
use crate::world::schedule::{Game, GameKind, Played};
use crate::world::staff::review;
use crate::world::{World, WorldOptions, college, hs_year, nfl_year};

fn tiny() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    w.start_recording();
    w
}

fn record(w: &World, c: usize) -> (u32, u32) {
    w.career_record(c)
}

/// The world as a save file gives it back.
fn reloaded(w: &World, name: &str) -> World {
    let f = std::env::temp_dir().join(format!("afm-led-{name}-{}.afmworld", std::process::id()));
    crate::save::write_world(w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f).unwrap();
    std::fs::remove_file(&f).ok();
    r
}

/// Head coach `c` off the sideline for `days` days from today.
fn sits(w: &mut World, c: usize, days: i32) {
    let (from, until) = (w.today, w.today.add(days));
    w.infractions.held.coaches.push(Out { coach: c, from, until, games: 4, case: 0 });
}

// --- The NFL -------------------------------------------------------------------------------

/// The NFL season on its first morning.
fn kicked_off(w: &World) -> nfl_year::NflSeason {
    let mut s = nfl_year::new_season(w);
    let n = w.nfl.len();
    (s.started, s.z, s.staff, s.expect) = (true, vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    s
}

/// A club with a full staff, its season under way with no game played.
fn club(w: &mut World) -> (usize, usize) {
    let s = kicked_off(w);
    let t = (0..w.nfl.len())
        .find(|&t| s.active[t] && w.nfl[t].head_coach.is_some() && w.nfl[t].oc.is_some() && w.nfl[t].dc.is_some())
        .expect("a staffed club");
    w.nfl_season = Some(s);
    w.today = Date::ymd(w.year, 9, 1);
    w.infractions.held.coaches.clear();
    (t, w.nfl[t].head_coach.unwrap())
}

/// A week: club `t` wins or loses a game it should win half the time.
fn week(w: &mut World, t: usize, won: bool) {
    w.today = w.today.add(7);
    let out = led::kickoff(w, Level::Nfl);
    let s = w.nfl_season.as_mut().unwrap();
    if won {
        s.wins[t] += 1;
    } else {
        s.losses[t] += 1;
    }
    s.expect[t] += 0.5;
    led::played(w, out);
}

fn black_monday(w: &mut World) {
    let d = w.dates.black_monday;
    w.today = d;
    nfl_year::black_monday(w, d);
}

#[test]
fn an_nfl_stand_in_has_the_games_of_the_suspension() {
    let mut w = tiny();
    let (t, hc) = club(&mut w);
    let e = Employer::Nfl(t);
    let r0 = record(&w, hc);
    for _ in 0..3 {
        week(&mut w, t, true);
    }
    // Four games off the sideline, all lost.
    sits(&mut w, hc, 29);
    let i = w.nfl_head(t).expect("a coordinator has the games");
    assert_ne!(i, hc);
    let i0 = record(&w, i);
    for _ in 0..4 {
        week(&mut w, t, false);
    }
    assert_eq!(record(&w, i), (i0.0, i0.1 + 4), "his the day they are played");
    assert_eq!(record(&w, hc), (r0.0 + 3, r0.1), "none of them the head coach's");
    let own = led::own(&w, e, hc);
    assert_eq!((own.wins, own.losses, own.expected), (3, 0, 1.5));
    let seat = w.nfl_seat_reads().into_iter().find(|r| r.team == t).expect("the owner's read");
    assert_eq!((seat.wins, seat.losses), (3, 0), "the owner reads him on the games he led");
    // Saved here, the season ends the same.
    let mut again = reloaded(&w, "nfl");
    assert_eq!(again.led, w.led);
    for w in [&mut w, &mut again] {
        for k in 0..10 {
            week(w, t, k % 2 == 0);
        }
        assert_eq!(led::season_coach(w, e, w.year, led_total(w, t)), Some(hc), "most of it was his");
        // What he is judged on: 8-5, with four games as his roster should do.
        assert_eq!(led::judged(w, e, w.year, hc, 8, 9), (10, 7));
        black_monday(w);
        assert_eq!(record(w, hc), (r0.0 + 8, r0.1 + 5));
        assert_eq!(record(w, i), (i0.0, i0.1 + 4));
        let row = w.nfl_seasons.iter().rev().find(|s| s.team == t).unwrap();
        assert_eq!((row.wins, row.losses, row.coach), (8, 9, Some(hc)), "the club's season is whole");
    }
}

fn led_total(w: &World, t: usize) -> Tally {
    led::nfl_season(w.nfl_season.as_ref().unwrap(), t)
}

/// The owner's review reads the season he led: the same season with and
/// without a stand-in's four losses.
#[test]
fn the_owner_does_not_judge_him_on_games_he_missed() {
    let read = |out: bool| {
        let mut w = tiny();
        let (t, hc) = club(&mut w);
        for k in 0..13 {
            week(&mut w, t, k % 2 == 0);
        }
        if out {
            sits(&mut w, hc, 29);
        }
        for _ in 0..4 {
            week(&mut w, t, false);
        }
        w.nfl_seasons.push(nfl_year::NflTeamSeason {
            year: w.year,
            team: t,
            wins: 7,
            losses: 10,
            ties: 0,
            coach: Some(hc),
            round: 0,
            division_title: false,
            sides: None,
        });
        w.nfl[t].win_share = vec![0.5, 7.0 / 17.0];
        let job = w.coaches[hc].job.unwrap();
        review::nfl(&w, hc, t, job, 0.0)
    };
    let (led, missed) = (read(false), read(true));
    assert!(missed.gain > led.gain + 0.1, "{} against {}", missed.gain, led.gain);
    assert!((missed.gain - (9.0 / 17.0 - 0.5)).abs() < 1e-9, "four games at his roster's even chance");
    assert!(missed.mark >= led.mark);
}

#[test]
fn an_nfl_coach_fired_in_season_keeps_his_games_and_his_interim_gets_only_his_own() {
    use crate::world::staff::leave;
    let mut w = tiny();
    let (t, hc) = club(&mut w);
    let (r0, name0) = (record(&w, hc), w.coaches[hc].reputation);
    for k in 0..10 {
        week(&mut w, t, k == 0);
    }
    crate::world::staff::fire_nfl_head(&mut w, t, hc, (1, 9));
    assert!(w.coaches[hc].job.is_none());
    assert_eq!(record(&w, hc), (r0.0 + 1, r0.1 + 9));
    assert!(w.coaches[hc].reputation < name0, "one win in ten costs him his name");
    let i = w.nfl[t].head_coach.expect("an interim");
    let i0 = record(&w, i);
    for _ in 0..7 {
        week(&mut w, t, true);
    }
    assert_eq!(record(&w, i), (i0.0 + 7, i0.1), "live");
    let e = Employer::Nfl(t);
    assert_eq!(led::season_coach(&w, e, w.year, led_total(&w, t)), Some(hc), "ten games to seven");
    let vs = led::vs_expectation(&w, e, w.year, i, led_total(&w, t));
    assert!((vs - 3.5 / 17.0).abs() < 1e-9, "seven wins where three and a half were due");
    // He walks away before the season's end: his games go with him.
    leave(&mut w, i, "left for another job");
    assert_eq!(record(&w, i), (i0.0 + 7, i0.1));
    assert_eq!(led::uncredited(&w, e).games(), 0);
}

#[test]
fn a_sick_coach_keeps_his_games() {
    let mut w = tiny();
    let (t, hc) = club(&mut w);
    let r0 = record(&w, hc);
    let until = w.today.add(40);
    w.folk.life.out.push((hc as _, until));
    assert_ne!(w.nfl_head(t), Some(hc), "a coordinator has the team");
    for _ in 0..4 {
        week(&mut w, t, true);
    }
    assert!(w.led.is_empty());
    assert_eq!(record(&w, hc), (r0.0 + 4, r0.1), "real life credits the head coach");
}

/// Your own suspension: your games stop at the ones you led, and your owner
/// reads you on them.
#[test]
fn your_own_suspension_is_your_stand_ins_record() {
    let mut w = super::legacy::seat("nfl");
    w.start_recording();
    let s = kicked_off(&w);
    w.nfl_season = Some(s);
    w.today = Date::ymd(w.year, 9, 1);
    let you = w.career.as_ref().unwrap().coach;
    let Some(crate::world::folk::Team::Nfl(t)) = crate::world::folk::Team::seat(&w) else { panic!("an NFL seat") };
    let r0 = record(&w, you);
    week(&mut w, t, true);
    sits(&mut w, you, 15);
    week(&mut w, t, false);
    week(&mut w, t, false);
    assert_eq!(record(&w, you), (r0.0 + 1, r0.1));
    let seat = w.nfl_seat_reads().into_iter().find(|r| r.team == t).unwrap();
    assert_eq!((seat.wins, seat.losses, seat.expect), (1, 0, 0.5));
}

/// A file from before the store, saved after a firing in season: the fired
/// man, whom no file credited, gets his games, and the interim only his own.
#[test]
fn an_older_file_s_fired_coach_gets_his_games_once() {
    let mut w = tiny();
    let (t, hc) = club(&mut w);
    let r0 = record(&w, hc);
    for _ in 0..6 {
        week(&mut w, t, false);
    }
    crate::world::staff::fire_nfl_head(&mut w, t, hc, (0, 6));
    // As the older version left it.
    w.led.clear();
    let s = w.coaches[hc].history.last_mut().unwrap();
    s.losses -= 6;
    let mut w = reloaded(&w, "old");
    assert_eq!(record(&w, hc), (r0.0, r0.1 + 6));
    assert_eq!(led::uncredited(&w, Employer::Nfl(t)).games(), 0);
    led::after_load(&mut w);
    assert_eq!(record(&w, hc), (r0.0, r0.1 + 6), "once");
}

/// A save made after the next season is drawn up and before its opener,
/// with an interim still on last season's list, opens: there is no game to
/// credit yet, and the win chances aren't read (it crashed on loading).
#[test]
fn a_save_before_the_opener_with_an_interim_opens() {
    let mut w = tiny();
    let (t, hc) = club(&mut w);
    week(&mut w, t, false);
    crate::world::staff::fire_nfl_head(&mut w, t, hc, (0, 1));
    assert!(w.folk.staff.interims.iter().any(|x| x.0 as usize == t), "an interim");
    let r = record(&w, hc);
    let s = nfl_year::new_season(&w);
    assert!(!s.started && s.expect.is_empty());
    w.nfl_season = Some(s);
    assert_eq!(record(&reloaded(&w, "summer"), hc), r);
}

// --- College -------------------------------------------------------------------------------

/// An FBS program with a full staff, its season under way and its opener on
/// or before September 5 (some open a week later).
fn program(w: &mut World) -> (usize, usize) {
    let mut cs = college::new_season(w);
    cs.started = true;
    cs.credited = vec![(0, 0); w.programs.len()];
    let p = (0..w.programs.len())
        .find(|&p| {
            let q = &w.programs[p];
            q.division == Division::FBS
                && q.head_coach.is_some()
                && q.oc.is_some()
                && q.dc.is_some()
                && cs.games.iter().any(|g| g.involves(p) && g.date <= Date::ymd(cs.year, 9, 5))
        })
        .expect("a staffed program");
    w.college = Some(cs);
    (p, w.programs[p].head_coach.unwrap())
}

fn saturday(w: &mut World, p: usize, won: bool) {
    let out = led::kickoff(w, Level::College);
    let r = &mut w.college.as_mut().unwrap().results[p];
    if won {
        r.wins += 1;
    } else {
        r.losses += 1;
    }
    r.expected += 0.5;
    led::played(w, out);
    let other = (0..w.programs.len()).find(|&x| x != p).unwrap();
    let mut g = Game::new(w.today, p, other, Division::FBS, GameKind::Regular);
    g.played = Some(Played::default());
    w.college.as_mut().unwrap().games.push(g);
    suspension::played(w, &[p]);
}

/// The day's part of a suspension (`backchannel::day`), each day to `d`.
fn to(w: &mut World, d: Date) {
    while w.today < d {
        w.today = w.today.add(1);
        crate::world::folk::backchannel::day(w, w.today);
    }
}

fn suspend(w: &mut World, p: usize, games: u8) {
    let season = w.dates.season;
    let forum = Forum::Rules(crate::calendar::infractions::Body::Ncaa);
    let mut c = inf::Case::new(w, forum, Org::Program(p), Channel::Paper);
    c.ruled = true;
    c.penalties.push(Penalty::Suspension {
        program: p,
        season,
        interim: None,
        games,
        coach: None,
        from: None,
        served: 0,
        by: By::Ruling,
    });
    w.infractions.cases.push(c);
}

#[test]
fn a_college_stand_in_has_the_games_of_the_suspension() {
    let mut w = tiny();
    let (p, hc) = program(&mut w);
    let e = Employer::College(p);
    let r0 = record(&w, hc);
    // Two cases against the same man: three games and four.
    suspend(&mut w, p, 3);
    suspend(&mut w, p, 4);
    w.today = Date::ymd(w.dates.season, 8, 31);
    let d = Date::ymd(w.dates.season, 9, 5);
    to(&mut w, d);
    let i = w.programs[p].sideline.expect("a stand-in");
    assert_eq!(led::chair(&w, e), Some(hc), "the team is still his");
    let i0 = record(&w, i);
    for _ in 0..4 {
        saturday(&mut w, p, false);
        let d = w.today.add(7);
        to(&mut w, d);
    }
    assert_eq!(w.programs[p].sideline, None, "he is back after the longer one");
    assert_eq!(record(&w, i), (i0.0, i0.1 + 4));
    assert_eq!(record(&w, hc), r0);
    let mut again = reloaded(&w, "college");
    for w in [&mut w, &mut again] {
        for _ in 0..8 {
            saturday(w, p, true);
        }
        assert_eq!(record(w, hc), (r0.0 + 8, r0.1), "live");
        let y = w.college.as_ref().unwrap().year;
        // 8-4 on the field; judged as if his team did as it should without him.
        assert_eq!(led::judged(w, e, y, hc, 8, 4), (10, 2));
        college::record_regular_season(w);
        assert_eq!(record(w, hc), (r0.0 + 8, r0.1));
        assert_eq!(record(w, i), (i0.0, i0.1 + 4));
        assert_eq!(w.programs[p].seasons.last().unwrap().coach, Some(hc));
        let vs = *w.coaches[hc].recent.last().unwrap();
        assert!((vs - 4.0 / 12.0).abs() < 1e-9, "eight wins where four were due: {vs}");
    }
}

/// Out for most of a season: the season's row is the stand-in's, the goodwill
/// it moves is still the suspended man's.
#[test]
fn a_long_suspension_keeps_his_goodwill_his() {
    let mut w = tiny();
    let (p, hc) = program(&mut w);
    let e = Employer::College(p);
    suspend(&mut w, p, 12);
    w.today = Date::ymd(w.dates.season, 8, 31);
    let d = Date::ymd(w.dates.season, 9, 5);
    to(&mut w, d);
    let i = w.programs[p].sideline.unwrap();
    for k in 0..12 {
        saturday(&mut w, p, k < 2);
    }
    college::record_regular_season(&mut w);
    let y = w.college.as_ref().unwrap().year;
    assert_eq!(w.programs[p].seasons.last().unwrap().coach, Some(i));
    assert_eq!(led::judged_coach(&w, e, y, Some(i)), Some(hc));
    assert_eq!(led::judged(&w, e, y, hc, 2, 10), (6, 6), "he led none of it: neither good nor bad");
    assert_eq!(*w.coaches[hc].recent.last().unwrap(), 0.0);
    let name = w.bars.college.len();
    crate::world::bar::book_college(&mut w, y);
    assert!(w.bars.college.len() >= name);
    assert_eq!(w.bars.college[p].seasons.last().unwrap().coach, Some(hc as u32));
}

/// Fired while he sits out: the stand-in is the interim for good, and stays
/// on the sideline past the day the suspension would have ended.
#[test]
fn a_man_fired_during_his_suspension_does_not_come_back() {
    let mut w = tiny();
    let (p, hc) = program(&mut w);
    suspend(&mut w, p, 3);
    let r0 = record(&w, hc);
    w.today = Date::ymd(w.dates.season, 8, 31);
    let d = Date::ymd(w.dates.season, 9, 5);
    to(&mut w, d);
    let i = w.programs[p].sideline.unwrap();
    let i0 = record(&w, i);
    saturday(&mut w, p, true);
    crate::world::staff::leave(&mut w, hc, "fired");
    assert_eq!(led::chair(&w, Employer::College(p)), Some(i));
    let d = Date::ymd(w.dates.season, 10, 15);
    to(&mut w, d);
    assert_eq!(w.programs[p].sideline, Some(i));
    saturday(&mut w, p, true);
    college::record_regular_season(&mut w);
    assert_eq!(record(&w, i), (i0.0 + 2, i0.1));
    assert_eq!(record(&w, hc), r0);
}

// --- High school ---------------------------------------------------------------------------

#[test]
fn a_high_school_stand_in_has_the_games_and_the_forfeits() {
    let mut w = tiny();
    w.hs_season = Some(hs_year::new_season(&w));
    let h = (0..w.high_schools.len()).find(|&h| w.high_schools[h].coach.is_some()).unwrap();
    let hc = w.high_schools[h].coach.unwrap();
    // His offensive coordinator: any other school's head coach moved over.
    let i = w.high_schools.iter().filter_map(|x| x.coach).find(|&c| c != hc).unwrap();
    crate::world::staff::leave(&mut w, i, "let go by the new staff");
    crate::world::staff::hire(&mut w, i, Employer::HighSchool(h), crate::world::coach::Role::OffensiveCoordinator);
    let e = Employer::HighSchool(h);
    let (r0, i0) = (record(&w, hc), record(&w, i));
    w.today = Date::ymd(w.year, 9, 4);
    let friday = |w: &mut World, won: bool| {
        w.today = w.today.add(7);
        let out = led::kickoff(w, Level::HighSchool);
        let r = &mut w.hs_season.as_mut().unwrap().results[h];
        if won {
            r.wins += 1;
        } else {
            r.losses += 1;
        }
        r.expected += 0.5;
        led::played(w, out);
    };
    friday(&mut w, true);
    sits(&mut w, hc, 15);
    friday(&mut w, true);
    let ineligible = w.today;
    friday(&mut w, true);
    for _ in 0..7 {
        friday(&mut w, true);
    }
    assert_eq!(record(&w, i), (i0.0 + 2, i0.1));
    // A win under the stand-in taken back comes off his record.
    {
        let r = &mut w.hs_season.as_mut().unwrap().results[h];
        r.wins -= 1;
        r.losses += 1;
    }
    let y = w.year;
    led::forfeited(&mut w, e, y, ineligible);
    assert_eq!(record(&w, i), (i0.0 + 1, i0.1 + 1));
    let st = w.high_schools[h].state;
    let mut again = reloaded(&w, "hs");
    for w in [&mut w, &mut again] {
        let d = w.hs_season.as_ref().unwrap().states[st].finals;
        w.today = d;
        hs_year::finish_state(w, st, d);
        assert_eq!(record(w, hc), (r0.0 + 8, r0.1));
        assert_eq!(record(w, i), (i0.0 + 1, i0.1 + 1));
        assert_eq!(w.high_schools[h].seasons.last().unwrap().coach, Some(hc));
    }
}

/// With no coordinator on its books, the assistant who had the team steps
/// up into the empty chair with the games on his record; at your school the
/// teacher who has been with you longest keeps them.
#[test]
fn a_school_with_no_coordinator_still_credits_the_man_who_led() {
    for yours in [false, true] {
        let mut w = if yours { super::legacy::seat("hs") } else { tiny() };
        w.start_recording();
        let mut hs = hs_year::new_season(&w);
        let h = w.seat_school().unwrap_or_else(|| w.high_schools.iter().position(|x| x.coach.is_some()).unwrap());
        let e = Employer::HighSchool(h);
        for c in [w.high_schools[h].oc, w.high_schools[h].dc].into_iter().flatten() {
            crate::world::staff::leave(&mut w, c, "stepped away");
        }
        let hc = w.high_schools[h].coach.unwrap();
        w.today = Date::ymd(w.year, 9, 11);
        hs.states[w.high_schools[h].state].start = Date::ymd(w.year, 8, 1);
        w.hs_season = Some(hs);
        sits(&mut w, hc, 15);
        for won in [true, false] {
            let out = led::kickoff(&w, Level::HighSchool);
            let r = &mut w.hs_season.as_mut().unwrap().results[h];
            if won {
                r.wins += 1;
            } else {
                r.losses += 1;
            }
            led::played(&mut w, out);
            w.today = w.today.add(7);
        }
        let row = w.led.iter().find(|x| x.at == e).expect("on the store");
        if !yours {
            let i = w.high_schools[h].oc.expect("he has the chair now");
            assert_eq!(row.coach, Some(i));
            assert_eq!((w.coaches[i].wins, w.coaches[i].losses), (1, 1));
            continue;
        }
        assert_eq!(row.coach, None, "a teacher on your list is no coach of the world");
        assert!(w.high_schools[h].oc.is_none(), "the chair is yours to fill");
        let staff = &w.career.as_ref().unwrap().hs_staff;
        let first = staff.iter().map(|a| a.since).min().unwrap();
        let k = staff.iter().position(|a| a.led == (1, 1)).expect("on his record");
        assert_eq!(staff[k].since, first);
        assert_eq!(staff.iter().filter(|a| a.led != (0, 0)).count(), 1);
        // He takes the games with him when he moves up.
        let c = crate::world::hs_assistants::to_world(&mut w, k).unwrap();
        assert_eq!(w.career_record(c), (1, 1));
    }
}
