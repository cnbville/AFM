//! A game of yours that gets another day (`world::moved`): your plan, the
//! coordinators' draft, the game rules and everything else made for it go
//! along.

use super::legacy::seat;
use crate::calendar::weather::Severe;
use crate::calendar::{Date, Level, Weekday};
use crate::game::live::FourthChart;
use crate::game::week::{Part, WeekPlan};
use crate::training::seat as training;
use crate::world::front_office::college::{Plan, VisitKind, VisitState, home_games};
use crate::world::ground::week::{Slot, SlotKind};
use crate::world::live_seat::GameRules;
use crate::world::plan_back::{self, Change};
use crate::world::plans::{self, Draft, Next, PLAN_LEVER, TALK_LEVER, Week};
use crate::world::schedule::Played;
use crate::world::side_plan::{Asked, Wish};
use crate::world::storms::{self, Storm, at_college};
use crate::world::{World, college, moved};

/// Your college team in its season, dressed.
fn college_year() -> World {
    let mut w = seat("college");
    let mut cs = college::new_season(&w);
    cs.teams = w.programs.iter().map(|p| crate::world::season::game_team(&w, p)).collect();
    cs.coaches = w.programs.iter().map(|p| crate::world::season::coach_context(&w, p)).collect();
    cs.men = college::division_men(&w, &cs.teams);
    (cs.started, cs.on_engine) = (true, true);
    w.college = Some(cs);
    w
}

/// The staff's night on today's date.
fn night(w: &mut World) {
    let today = w.today;
    plans::day(w, today);
}

/// The game's place on the schedule.
fn place(w: &World, n: &Next) -> usize {
    let me = w.seat_college().unwrap();
    let c = w.college.as_ref().unwrap();
    c.games.iter().position(|g| g.date == n.date && g.involves(me)).unwrap()
}

/// Its teams, home and away.
fn teams(w: &World, k: usize) -> [usize; 2] {
    let g = &w.college.as_ref().unwrap().games[k];
    [g.home, g.away]
}

const RULES: GameRules = GameRules {
    fourth: FourthChart::Conservative,
    two: crate::game::live::TwoChart::Chart,
    tempo: crate::game::live::Tempo::Normal,
    timeouts: crate::game::live::TimeoutRule::Staff,
    four: crate::game::live::FourMinute::Staff,
    cells: [0; 7],
};

/// A week's work for your next game: the defense's sheet and one part of
/// the offense's approved, your say on one of the week's changes, an order,
/// a snap limit, the game rules, the matchup plan, a tape and the levers.
fn work(w: &mut World) -> Next {
    let n = plans::next_game(w).expect("a game ahead");
    w.today = plans::plan_day(n.level, n.date);
    let today = w.today;
    plans::day(w, today);
    assert_eq!(w.plans.draft.as_ref().map(|d| (d.game, d.opp)), Some((n.date, n.opp)));
    plans::review(w, 1, None, true, Vec::new()).unwrap();
    plans::review(w, 0, Some(1), true, Vec::new()).unwrap();
    let made = plans::week_made(w, &plans::our_team(w).unwrap(), &n);
    let part = Part::ALL.into_iter().find(|&p| p.offense() && made.promised[p as usize] < 1.0).unwrap();
    let to = if made.staff.level(part) > 0 { -2 } else { 2 };
    plans::set_show(w, part, Some(to)).unwrap();
    let id = plans::our_team(w).unwrap().players[0].id;
    let wk = plans::week_mut(w);
    wk.orders.push((id, 0));
    wk.limits.push((id, 20));
    w.gameday.week_rules = Some((n.date, RULES));
    w.gameday.plan.date = Some(n.date);
    w.gameday.plan.spy = Some(true);
    w.gameday.studied.push((n.date, n.date.add(-7), n.opp, 3));
    w.plans.levers.open(PLAN_LEVER, n.date, today);
    w.plans.levers.hand(TALK_LEVER, n.date, true, today);
    let wish = Wish {
        part: Part::Rush,
        from: 0,
        want: 2,
        to: 2,
        asked: today,
        due: n.date.add(-1),
        why: Vec::new(),
        late: false,
        answer: None,
        kept: false,
        end: None,
        usual: None,
        letter: 0,
    };
    let asked = Asked {
        game: n.date,
        opp: n.opp,
        by: 0,
        wishes: vec![wish],
        signed: Some((today, [0; 5])),
        behind: Vec::new(),
        words: Vec::new(),
    };
    w.plans.asks.push(asked);
    n
}

/// The work as it stood before the game moved.
struct Before {
    draft: Draft,
    week: Week,
    idea: WeekPlan,
    changes: Vec<Change>,
}

fn idea(w: &World, n: &Next) -> WeekPlan {
    plans::week_plan(w, &plans::our_team(w).unwrap(), n)
}

fn before(w: &World, n: &Next) -> Before {
    let changes = plan_back::capture(w, n.date).expect("your changes").changes;
    assert!(changes.len() >= 3, "{changes:?}");
    Before { draft: w.plans.draft.clone().unwrap(), week: w.plans.week.clone(), idea: idea(w, n), changes }
}

/// Everything that was made for `n` is now under `to`, unchanged.
fn followed(w: &World, before: &Before, n: &Next, to: Date) {
    let now = plans::next_game(w).expect("still a game ahead");
    assert_eq!((now.date, now.opp, now.due), (to, n.opp, n.date), "the same game on its new day");
    let mut draft = before.draft.clone();
    draft.game = to;
    assert_eq!(w.plans.draft.as_ref(), Some(&draft), "the same sheet, as you approved it");
    let mut week = before.week.clone();
    week.game = Some(to);
    assert_eq!(w.plans.week, week);
    assert_eq!(idea(w, &now), before.idea, "the coordinators' idea is the game's, not the day's");
    assert_eq!(w.gameday.rules_for(to), RULES);
    assert_eq!((w.gameday.plan.date, w.gameday.plan.spy), (Some(to), Some(true)));
    assert!(w.gameday.studied.contains(&(to, n.date.add(-7), n.opp, 3)));
    assert!(w.plans.levers.is_opened(PLAN_LEVER, to));
    assert!(w.plans.levers.is_handed(TALK_LEVER, n.date), "the team talk's is its week's");
    let a = w.plans.asks.last().unwrap();
    assert_eq!((a.game, a.wishes[0].due), (to, to.min(n.date).add(-1)));
    assert_eq!(w.training.plan.game, Some(to));
    let changes = plan_back::capture(w, to).map(|c| c.changes);
    assert_eq!(changes.as_ref(), Some(&before.changes), "and the look back after it has your changes");
}

#[test]
fn the_plan_follows_a_game_a_storm_moves() {
    let mut w = college_year();
    let me = w.seat_college().unwrap();
    let games = w.college.as_ref().unwrap().games.clone();
    let clean = w.plans.clone();
    let mut seen = 0;
    for seed in 0..4000 {
        w.options.seed = seed;
        let hit = games.iter().find(|g| g.involves(me) && at_college(&w, g, g.date).is_some()).cloned();
        let Some(g) = hit else { continue };
        w.today = g.date.add(-4);
        // Where the storm sends it: only the ones that stay your next game.
        let sent = |w: &mut World| {
            for d in [-3, -2] {
                w.today = g.date.add(d);
                let today = w.today;
                storms::college(w, today);
            }
        };
        sent(&mut w);
        let k = games.iter().position(|x| x.date == g.date && x.home == g.home).unwrap();
        let now = w.college.as_ref().unwrap().games[k].clone();
        let day = now.date;
        w.college.as_mut().unwrap().games = games.clone();
        (w.plans, w.today) = (clean.clone(), g.date.add(-4));
        if now.played.is_some() || now.storm.is_none() || g.date.days_to(day).abs() > 2 {
            continue;
        }
        let n = work(&mut w);
        assert_eq!(n.date, g.date);
        let was = before(&w, &n);
        sent(&mut w);
        followed(&w, &was, &n, day);
        // The staff's night leaves it alone.
        night(&mut w);
        assert_eq!(w.plans.week.orders, was.week.orders);
        assert_eq!(w.plans.draft.as_ref().unwrap().status, was.draft.status);
        seen += 1;
        break;
    }
    assert!(seen > 0, "no storm in reach of your team");
}

#[test]
fn the_rest_of_a_stopped_game_is_played_on_the_same_plan() {
    let mut w = college_year();
    w.today = w.dates.cfb_weeks[2].add(-3);
    let n = work(&mut w);
    let k = place(&w, &n);
    let pair = teams(&w, k);
    let was = before(&w, &n);
    // Moved a day by a storm, then stopped by lightning on it.
    let (first, second) = (n.date.add(1), n.date.add(2));
    w.college.as_mut().unwrap().games[k].date = first;
    moved::game(&mut w, Level::College, pair, n.date, Some(first));
    w.today = first;
    w.college.as_mut().unwrap().games[k].date = second;
    moved::stopped(&mut w, Level::College, pair, first, second);
    followed(&w, &was, &n, second);
    assert_eq!(w.plans.moved.len(), 1, "one move is remembered a game");
}

#[test]
fn a_game_sent_past_another_waits_on_the_shelf() {
    let mut w = college_year();
    w.today = w.dates.cfb_weeks[2].add(-3);
    let n = work(&mut w);
    let k = place(&w, &n);
    let pair = teams(&w, k);
    let was = before(&w, &n);
    let other = plans::upcoming(&w)[1];
    let to = other.date.add(7);
    // Any game of yours that day makes room.
    let me = w.seat_college().unwrap();
    let c = w.college.as_mut().unwrap();
    for g in c.games.iter_mut().filter(|g| g.date == to && g.involves(me)) {
        g.played = Some(Played { cancelled: true, ..Default::default() });
    }
    c.games[k].date = to;
    moved::game(&mut w, Level::College, pair, n.date, Some(to));
    assert!(w.plans.draft.is_none() && w.plans.week == Default::default(), "nothing of it is on the other game");
    assert_eq!(w.gameday.rules_for(other.date), w.gameday.rules);
    assert_eq!(w.plans.shelf.len(), 1);
    // The game in between is planned on its own, its rules too.
    w.today = plans::plan_day(other.level, other.date);
    night(&mut w);
    assert_eq!(w.plans.draft.as_ref().unwrap().game, other.date);
    assert!(w.plans.week.orders.is_empty() && !w.plans.week.keys.is_empty());
    w.gameday.week_rules = Some((other.date, GameRules::default()));
    // Then it is next again: yours is as you left it.
    w.today = other.date.add(1);
    night(&mut w);
    let (old, d) = (&was.draft, w.plans.draft.as_ref().unwrap());
    assert_eq!((d.game, d.opp, d.status), (to, n.opp, old.status));
    assert_eq!(d.def, old.def, "the side you approved");
    assert!(d.every_box_filled());
    let wk = &w.plans.week;
    assert_eq!(wk.game, Some(to));
    assert_eq!((&wk.orders, &wk.shows), (&was.week.orders, &was.week.shows));
    assert!(wk.limits.is_empty() && !wk.keys.is_empty(), "that week's snap limits are over, the keys are new");
    assert_eq!(w.gameday.rules_for(to), RULES);
    assert_eq!(w.gameday.plan.spy, Some(true));
    assert!(w.plans.shelf.is_empty());
    let a = w.plans.asks.iter().find(|a| a.game == to).unwrap();
    assert!(a.signed.is_none(), "your head coach reads it again");
}

/// A career whose next game a storm moved a day before the work followed
/// it: only the schedule knew.
fn old_career() -> (World, Next, Before) {
    let mut w = college_year();
    w.today = w.dates.cfb_weeks[2].add(-3);
    let n = work(&mut w);
    let was = before(&w, &n);
    let k = place(&w, &n);
    let g = &mut w.college.as_mut().unwrap().games[k];
    (g.date, g.storm) = (n.date.add(1), Some(Storm { from: n.date, why: Severe::Blizzard }));
    (w, n, was)
}

#[test]
fn a_career_with_a_moved_game_gets_its_work_back() {
    let (mut w, n, was) = old_career();
    moved::after_load(&mut w);
    followed(&w, &was, &n, n.date.add(1));
    // Loaded again, nothing changes.
    let plans = format!("{:?}", w.plans);
    moved::after_load(&mut w);
    assert_eq!(format!("{:?}", w.plans), plans);
}

#[test]
fn a_plan_already_drawn_up_for_the_new_day_stays() {
    let (mut w, n, _) = old_career();
    let to = n.date.add(1);
    // Two days ahead the staff planned from scratch, and your week went.
    w.today = n.date.add(-2);
    night(&mut w);
    let redrawn = w.plans.draft.clone().unwrap();
    assert_eq!(redrawn.game, to);
    let was = idea(&w, &plans::next_game(&w).unwrap());
    moved::after_load(&mut w);
    assert_eq!(w.plans.draft, Some(redrawn));
    assert_eq!(idea(&w, &plans::next_game(&w).unwrap()), was);
    // What was left behind comes along.
    assert_eq!(w.gameday.rules_for(to), RULES);
    assert!(w.gameday.studied.iter().all(|s| s.0 == to) && w.plans.levers.is_opened(PLAN_LEVER, to));
}

#[test]
fn a_moved_home_game_takes_its_guests_along() {
    let mut w = college_year();
    let games = w.college.as_ref().unwrap().games.clone();
    let me = w.seat_college().unwrap();
    let home = home_games(&w, me).into_iter().map(|g| g.0);
    let sat = home.filter(|d| d.weekday() == Weekday::Sat && (9..=11).contains(&d.month())).nth(1).unwrap();
    let away = w.college.as_ref().unwrap().games.iter().find(|g| g.date == sat && g.home == me).unwrap().away;
    let mut go = |to: Option<Date>| {
        w.college.as_mut().unwrap().games = games.clone();
        w.today = sat.add(-3);
        let visit =
            |id: u32, kind: VisitKind, date: Date| Plan { id, kind, date, state: VisitState::Set, note: String::new() };
        w.front_office.college.visits = vec![
            visit(1, VisitKind::Official, sat.add(-1)),
            visit(2, VisitKind::Unofficial, sat),
            visit(3, VisitKind::Home, sat),
            visit(4, VisitKind::Official, sat.add(13)),
        ];
        w.ground.week.monday = Some(sat.add(-5));
        w.ground.week.slots = vec![Slot {
            date: sat,
            minute: 600,
            kind: SlotKind::DonorRoom,
            title: format!("{} before kickoff: Them", crate::world::capital::week::SUITE_TITLE),
            reason: String::new(),
            yours: true,
            man: None,
            who: None,
            school: None,
            line: None,
            donor: None,
        }];
        let g = w.college.as_mut().unwrap().games.iter_mut().find(|g| g.date == sat && g.home == me).unwrap();
        match to {
            Some(c) => g.date = c,
            None => g.played = Some(Played { cancelled: true, ..Default::default() }),
        }
        moved::game(&mut w, Level::College, [me, away], sat, to);
        let v = &w.front_office.college.visits;
        assert_eq!((v[2].date, v[2].state), (sat, VisitState::Set), "a home visit has nothing to do with the game");
        assert_eq!(v[3].date, sat.add(13), "nor has another game's official visit");
        let suite = w.ground.week.slots.first().map(|s| (s.date, s.yours));
        ([(v[0].date, v[0].state), (v[1].date, v[1].state)], suite)
    };
    use VisitState::{Off, Set};
    let (fri, sun, later) = (sat.add(-1), sat.add(1), sat.add(21));
    assert_eq!(go(Some(sun)), ([(fri, Set), (sun, Set)], Some((sun, true))), "Sunday is still his weekend");
    assert_eq!(go(Some(fri)), ([(fri, Set), (fri, Set)], Some((fri, true))));
    assert_eq!(go(Some(later)), ([(later.add(-1), Set), (later, Set)], None), "that week draws its own suite");
    assert_eq!(go(None), ([(fri, Off), (sat, Off)], None));
}

#[test]
fn your_own_practice_week_has_its_game_day_where_the_game_is() {
    let mut w = college_year();
    w.today = w.dates.cfb_weeks[2].add(-3);
    let n = plans::next_game(&w).unwrap();
    let monday = crate::world::ground::week::monday_of(n.date);
    w.today = monday;
    let st = w.training_team().unwrap();
    let mut wk = training::planned(&w, &st, monday).week;
    let sat = monday.days_to(n.date) as usize;
    assert!(wk.days[sat].game);
    wk.days[1].periods.clear();
    w.training.this_week = Some((monday, wk.clone()));
    let k = place(&w, &n);
    let pair = teams(&w, k);
    let to = n.date.add(-1);
    w.college.as_mut().unwrap().games[k].date = to;
    moved::game(&mut w, Level::College, pair, n.date, Some(to));
    let now = w.training.this_week.clone().unwrap().1;
    let games: Vec<bool> = now.days.iter().map(|d| d.game).collect();
    assert_eq!(games.iter().position(|&g| g), Some(sat - 1), "{games:?}");
    assert_eq!(games.iter().filter(|&&g| g).count(), 1);
    assert_eq!(now.days[..sat - 1], wk.days[..sat - 1], "the days you wrote stay");
}
