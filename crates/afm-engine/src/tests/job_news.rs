//! Big news about your own job, told properly (college pass piece 7): a
//! firing stops a holiday with your boss's reasons, the interim's offer and
//! a new athletic director are meetings with an answer, a goal you moved
//! shows old and new, a boss you just met has no patience to lose, a seat
//! that waits for its head coach says so, an offer ends with its day, and a
//! high school coach finishes the school year.

use super::legacy::{seat, you};
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::boss::{self, Goal, GoalKind};
use crate::world::folk::boss_moments as moments;
use crate::world::folk::{Team, scene};
use crate::world::front_office::your_deal::{self, Which, Why, home, kept, talk};
use crate::world::front_office::{market, parting};
use crate::world::seat::Job;
use crate::world::staff::{deals, interim, leave, roads};
use crate::world::yours::{News, Weight};
use crate::world::{World, WorldOptions};

fn news(w: &World, key: &str) -> Option<News> {
    w.career.as_ref()?.yours.news.iter().rev().find(|n| n.key.starts_with(key)).cloned()
}

fn me(w: &World) -> usize {
    market::me(w).unwrap()
}

fn goal(w: &World, kind: GoalKind, tier: u8) -> Goal {
    Goal { kind, season: w.year, deal: 0, met: None, set_on: w.today, talk: false, tier }
}

/// Fired while you're away: the holiday is over that day, the letter says
/// why in your boss's own reasons and what you are owed, and the card
/// counts the seasons you coached there.
#[test]
fn a_firing_ends_a_holiday_with_the_reasons() {
    let mut w = seat("college");
    let c = me(&w);
    w.folk.goals = vec![goal(&w, GoalKind::Postseason, 0), goal(&w, GoalKind::Wins(11), 2)];
    let start = w.today;
    let back = crate::world::clock::holiday_to_with(&mut w, start.add(10), &mut |w| {
        if w.today == start.add(3) && w.coaches[c].job.is_some() {
            leave(w, c, "fired");
        }
    });
    assert!(back.day <= start.add(4), "back on {:?}, fired on {:?}", back.day, start.add(3));
    assert!(w.coaches[c].job.is_none());
    let n = news(&w, parting::KEY).expect("told");
    assert_eq!(n.weight, Weight::Stop);
    assert!(back.why.iter().any(|x| x.contains("You're out at")), "{:?}", back.why);
    let body = n.letter.unwrap().body.join(" ");
    assert!(body.contains("I asked you to") && body.contains("owed"), "{body}");
    assert!(!body.contains("11"), "a special season's goal is no reason: {body}");
    let r = w.career.as_ref().unwrap().desk.reveals.last().unwrap();
    assert!(r.kind == "fired" && r.sub.starts_with("before your first game"), "{} {}", r.number, r.sub);
    // Your own choice never stops anything.
    let mut w = seat("college");
    roads::resign(&mut w).unwrap();
    assert!(news(&w, parting::KEY).is_none());
}

/// An interim with the athletic director's offer on the table.
fn offered(keep: f64) -> (World, usize, u32) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2025, ..Default::default() });
    w.recording = true;
    w.today = w.dates.fall_camp.add(-21);
    let p = (0..w.programs.len()).find(|&p| w.programs[p].head_coach.is_some()).unwrap();
    let c = w.start_career(&you(), Job::College(p), 5);
    assert!(interim::is_interim(&w, c));
    w.today = w.dates.fbs_regular_end.add(1);
    let mut k = w.coaches[c].contract.unwrap();
    k.through += 4;
    k.salary *= 2.0;
    moments::offer_job(&mut w, k, keep, " after a 7-5 season");
    let id = w.folk.scenes.iter().find(|s| moments::ours(s)).unwrap().id;
    (w, c, id)
}

/// The offer stops the clock and has three answers: sign, talk terms, or
/// turn it down. The tag stays on until you sign.
#[test]
fn the_interim_answers_his_offer() {
    let (mut w, c, id) = offered(0.8);
    let first = moments::offer(&w).unwrap().0;
    assert_eq!(news(&w, "job:interim:").unwrap().weight, Weight::Stop);
    let s = scene::open(&mut w, id).unwrap();
    assert_eq!(s.picks.iter().map(|p| p.code).collect::<Vec<_>>(), [95, 96, 97]);
    let asks: Vec<bool> = s.picks.iter().map(|p| scene::asks_first(&s, p)).collect();
    assert_eq!(asks, [true, false, true], "a typed yes or no is asked back first");
    let s = scene::answer(&mut w, id, 96).unwrap();
    assert!(s.done && interim::is_interim(&w, c), "the whole deal is on your table, the tag still on");
    let t = your_deal::table(&w, Which::Home).unwrap();
    assert!(t.why == Why::Tag && t.now.salary >= first.salary.floor(), "{t:?}");
    let put = t.now.clone();
    let raised = |w: &mut World| {
        let mut ask = your_deal::table(w, Which::Home).unwrap().now;
        ask.salary *= 1.1;
        talk::step(w, Which::Home, &ask, None, false).unwrap().now.salary / first.salary
    };
    let sure = raised(&mut w);
    assert!(sure > 1.02, "he was sure of you, so there is more in it: {sure}");
    your_deal::sign(&mut w, Which::Home).unwrap();
    assert!(!interim::is_interim(&w, c));
    assert!(w.coaches[c].contract.unwrap().salary > first.salary);
    assert!(w.news.iter().any(|n| n.text.contains("removes the interim tag")));

    // A close call has hardly anything more in it; left unsigned, you're out.
    let (mut w, c, id) = offered(0.4);
    scene::open(&mut w, id).unwrap();
    scene::answer(&mut w, id, 96).unwrap();
    let close = raised(&mut w);
    assert!(close < 1.02 && close < sure, "{close} against {sure}");
    your_deal::leave(&mut w, Which::Home).unwrap();
    assert!(w.coaches[c].job.is_none() && moments::offer(&w).is_none());
    assert_eq!(w.coaches[c].history.last().unwrap().ended, roads::DECLINED);

    // Turned down at once, the same.
    let (mut w, c, id) = offered(0.4);
    scene::open(&mut w, id).unwrap();
    scene::answer(&mut w, id, 97).unwrap();
    assert!(w.coaches[c].job.is_none() && moments::offer(&w).is_none());

    // Signed in his office, or skipped and signed as it stands (a letter
    // says so): the deal his table opens with, too new to be redone, and
    // told once.
    for skipped in [false, true] {
        let (mut w, c, id) = offered(0.8);
        w.career.as_mut().unwrap().market.job_since = Some(w.dates.fall_camp.add(-21));
        let today = w.today;
        kept::day(&mut w, today);
        assert!(home::cant_ask(&w).unwrap().contains("offered you the job"));
        if skipped {
            scene::hand(&mut w, id).unwrap();
        } else {
            scene::open(&mut w, id).unwrap();
            scene::answer(&mut w, id, 95).unwrap();
        }
        assert_eq!(w.coaches[c].contract.unwrap().through, first.through);
        assert!(!interim::is_interim(&w, c));
        let live = kept::of(&w).unwrap();
        assert!(!live.usual && live.package == put, "{live:?} against {put:?}");
        let past = w.career.as_ref().unwrap().deal.past.last().unwrap();
        assert_eq!((past.title.as_str(), live.title.as_str()), ("Interim head coach", "Head coach"));
        assert!(home::cant_ask(&w).unwrap().contains("before you've coached a game in it"));
        assert_eq!(news(&w, "job:interim:").unwrap().letter.is_some(), skipped);
        assert!(news(&w, "job:deal:").is_none());
    }
}

/// A new athletic director is a stop and a first meeting, where a patient
/// one drops what isn't done and an impatient one holds you to it.
#[test]
fn a_new_athletic_director_sits_down_with_you() {
    for patient in [true, false] {
        let mut w = seat("college");
        let team = Team::seat(&w).unwrap();
        let Team::College(p) = team else { panic!("a college seat") };
        w.programs[p].ad.as_mut().unwrap().patience = if patient { 18.0 } else { 3.0 };
        w.folk.goals = vec![goal(&w, GoalKind::Postseason, 0), goal(&w, GoalKind::Wins(11), 1)];
        w.folk.scenes.clear();
        moments::new_boss(&mut w, "Old Director");
        let n = news(&w, "job:boss:").unwrap();
        assert!(n.weight == Weight::Stop && n.text.contains("your new athletic director"), "{}", n.text);
        let id = w.folk.scenes[0].id;
        let is_patient = boss::boss(&w, team).patience >= 11.0;
        assert_eq!(is_patient, patient, "the cast reads the director's own patience");
        let s = scene::open(&mut w, id).unwrap();
        assert!(!s.docs.is_empty(), "the goals are on the desk");
        let s = scene::answer(&mut w, id, 106).unwrap();
        assert!(s.done);
        let left = w.folk.goals.iter().filter(|g| g.tier == 0).count();
        assert_eq!(left, usize::from(!patient), "{:?}", s.outcome);
        assert_eq!(boss::dropped_goals(&w, w.year).count(), usize::from(patient));
        assert_eq!(w.folk.goals.iter().filter(|g| g.tier == 1).count(), 1, "a good year stays");
    }
}

/// A deal the world moved after your review is a letter with both terms.
#[test]
fn a_moved_deal_is_a_letter_with_old_and_new() {
    let mut w = seat("college");
    let c = me(&w);
    let old = w.coaches[c].contract.unwrap();
    moments::deal_moved(&mut w, c, old);
    assert!(news(&w, "job:deal:").is_none(), "nothing moved");
    let mut k = old;
    k.through += 2;
    k.salary *= 1.2;
    deals::write(&mut w, c, k);
    moments::deal_moved(&mut w, c, old);
    let n = news(&w, "job:deal:").unwrap();
    let l = n.letter.unwrap();
    assert_eq!(l.subject, "Your new deal");
    let (was, is) = (old.through.to_string(), k.through.to_string());
    assert!(l.body[0].contains(&was) && l.body[0].contains(&is), "{:?}", l.body);
}

/// A lowered goal keeps the bar he set first, a goal back at that bar is no
/// move, and one he took off is on the dropped list.
#[test]
fn a_moved_goal_says_old_and_new() {
    let mut w = seat("college");
    let y = w.year;
    let level = Team::seat(&w).unwrap().level();
    w.folk.goals = vec![goal(&w, GoalKind::Wins(8), 0), goal(&w, GoalKind::Postseason, 0)];
    let lower = |w: &mut World, n: u32, deal: i8| {
        let was = boss::expected(w, y);
        for g in &mut w.folk.goals {
            if matches!(g.kind, GoalKind::Wins(_)) {
                g.kind = GoalKind::Wins(n as _);
                g.deal = deal as _;
            }
        }
        boss::goals_moved(w, y, &was);
    };
    lower(&mut w, 7, -1);
    lower(&mut w, 6, -1);
    let (word, why) = boss::deal_words(&w, &w.folk.goals[0], level);
    assert_eq!(word, "Lowered");
    assert!(why.contains('8') && !why.contains('7'), "{why}");
    let said = boss::moves_said(&w, y, level);
    assert!(said.contains('8') && said.contains('6'), "{said}");
    lower(&mut w, 8, 0);
    assert!(boss::moves_said(&w, y, level).is_empty(), "back where it was");
    let was = boss::expected(&w, y);
    w.folk.goals.retain(|g| g.kind != GoalKind::Postseason);
    boss::goals_moved(&mut w, y, &was);
    assert_eq!(boss::dropped_goals(&w, y).collect::<Vec<_>>(), [GoalKind::Postseason]);
}

/// Low trust on the first day is a doubt, not patience you lost.
#[test]
fn a_boss_you_just_met_has_no_patience_to_lose() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let key = boss::boss(&w, team).key();
    w.folk.mine = Default::default();
    w.folk.mine.set_trust(key, 0.4);
    assert!(!boss::fell(&w, team), "he never trusted you more");
    assert_eq!(boss::trust_short(0.4, false), "Not sold on you yet");
    w.folk.mine.set_trust(key, 0.6);
    w.folk.mine.set_trust(key, 0.4);
    assert!(boss::fell(&w, team));
    assert_eq!(boss::trust_short(0.4, true), "Losing patience");
}

/// An assistant's seat with no head coach over it waits for him.
#[test]
fn a_seat_without_a_head_coach_waits() {
    let mut w = seat("nfl");
    let mine = Team::seat(&w).unwrap();
    let p = (0..w.programs.len())
        .find(|&p| {
            w.programs[p].division == Division::FBS && w.programs[p].head_coach.is_some() && w.programs[p].oc.is_some()
        })
        .unwrap();
    assert_ne!(mine, Team::College(p));
    let (hc, oc) = (w.programs[p].head_coach.unwrap(), w.programs[p].oc.unwrap());
    leave(&mut w, oc, "fired");
    let at = |w: &World| {
        market::openings(w)
            .into_iter()
            .find(|o| o.employer == Employer::College(p) && o.role == Role::OffensiveCoordinator)
            .map(|o| o.waits)
    };
    assert_eq!(at(&w), Some(false));
    leave(&mut w, hc, "fired");
    assert_eq!(at(&w), Some(true));
}

/// Opens program `p`'s job `r` and puts an offer for it on your table.
fn an_offer(w: &mut World, p: usize, r: Role) {
    let e = Employer::College(p);
    if let Some(h) = crate::world::staff::holder(w, e, r) {
        leave(w, h, "fired");
    }
    market::offer(w, e, r, 0.5, 0);
}

/// An offer is off your table the morning after its last day.
#[test]
fn an_offer_ends_with_its_day() {
    let mut w = seat("nfl");
    let p = (0..w.programs.len()).find(|&p| w.programs[p].oc.is_some()).unwrap();
    an_offer(&mut w, p, Role::OffensiveCoordinator);
    let until = w.career.as_ref().unwrap().market.offers[0].until;
    w.today = until;
    market::morning(&mut w, until);
    assert_eq!(w.career.as_ref().unwrap().market.offers.len(), 1, "its last day is yours");
    w.today = until.add(1);
    market::morning(&mut w, until.add(1));
    assert!(w.career.as_ref().unwrap().market.offers.is_empty());
}

/// A high school coach who signs in the winter finishes the school year,
/// the seat is held for him, and he starts the day after it ends. A head
/// job above high school starts at once.
#[test]
fn a_high_school_coach_finishes_the_school_year() {
    let mut w = seat("hs");
    let c = me(&w);
    let old = w.coaches[c].job.unwrap().employer;
    w.today = crate::calendar::Date::ymd(w.year, 2, 10);
    let p = (0..w.programs.len()).find(|&p| w.programs[p].oc.is_some() && w.programs[p].head_coach.is_some()).unwrap();
    let (e, r) = (Employer::College(p), Role::OffensiveCoordinator);
    an_offer(&mut w, p, r);
    let said = market::accept(&mut w, 0).unwrap();
    assert!(said.contains("finish the school year"), "{said}");
    assert_eq!(w.coaches[c].job.unwrap().employer, old, "still teaching");
    assert!(market::held(&w, e, r), "nobody else is hired for it");
    let starts = w.career.as_ref().unwrap().market.signed.as_ref().unwrap().starts;
    assert!(starts > w.today.add(80), "{starts:?}");
    w.today = starts.add(-1);
    market::morning(&mut w, starts.add(-1));
    assert_eq!(w.coaches[c].job.unwrap().employer, old);
    w.today = starts;
    market::morning(&mut w, starts);
    let j = w.coaches[c].job.unwrap();
    assert!(j.employer == e && j.role == r && w.career.as_ref().unwrap().market.signed.is_none());
    assert_eq!(news(&w, "job:signed:").unwrap().weight, Weight::Stop);

    let mut w = seat("hs");
    w.today = crate::calendar::Date::ymd(w.year, 2, 10);
    an_offer(&mut w, p, Role::HeadCoach);
    market::accept(&mut w, 0).unwrap();
    assert_eq!(w.coaches[me(&w)].job.unwrap().employer, e);
}
