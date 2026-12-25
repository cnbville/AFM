//! Your own contract, negotiated (`front_office::your_deal`): what you sign
//! is what you agreed; a trade that costs him nothing is a yes; he has a
//! last number, and now and then says it early; the bonuses a season earns
//! are paid once; a deal at home is signed, left or runs out by its own
//! rules; a high school talks about help and a project, never pay; your
//! agent does the talking and you sign; and the last season of a deal makes
//! people ask.

use super::legacy::seat;
use super::program_heat::season;
use crate::calendar::Date;
use crate::world::World;
use crate::world::bar::Rung;
use crate::world::coach::{Contract, Employer, Role};
use crate::world::data::Division;
use crate::world::folk::boss::{self, AskKind, GoalKind};
use crate::world::folk::{Team, asked, bar_goals};
use crate::world::front_office::market;
use crate::world::front_office::your_deal::{
    self, Answer, Package, Term, Which, Why, agent, home, kept, price, price::Price, talk, words,
};
use crate::world::program::Post;
use crate::world::staff::{hot_seat, leave};
use crate::world::yours::{News, Weight};

fn me(w: &World) -> usize {
    market::me(w).unwrap()
}

fn deal(w: &World) -> &your_deal::Mine {
    &w.career.as_ref().unwrap().deal
}

fn contract(w: &World) -> Contract {
    w.coaches[me(w)].contract.unwrap()
}

fn news(w: &World, key: &str) -> Option<News> {
    w.career.as_ref()?.yours.news.iter().rev().find(|n| n.key.starts_with(key)).cloned()
}

/// The power conference programs that aren't yours.
fn powers(w: &World) -> Vec<usize> {
    let mine = Team::seat(w);
    (0..w.programs.len())
        .filter(|&p| {
            let x = &w.programs[p];
            x.division == Division::FBS && x.power_conference(w.year) && Some(Team::College(p)) != mine
        })
        .collect()
}

fn power(w: &World) -> usize {
    powers(w)[0]
}

/// Opens a job and puts its offer on your table.
fn offered(w: &mut World, e: Employer, r: Role) -> usize {
    if let Some(h) = crate::world::staff::holder(w, e, r) {
        leave(w, h, "fired");
    }
    market::offer(w, e, r, 0.5, 0);
    let o = &w.career.as_ref().unwrap().market.offers;
    o.iter().position(|o| o.employer == e && o.role == r).unwrap()
}

fn on_table(w: &World, which: Which) -> Package {
    your_deal::table(w, which).unwrap().now
}

/// A season with games for college `p` under the deal you have today: nobody
/// talks about a new one before that.
fn played(w: &mut World, p: usize) {
    let (c, from) = (me(w), kept::of(w).unwrap().from);
    w.year = w.year.max(from);
    w.programs[p].seasons.retain(|s| s.year < from);
    w.programs[p].seasons.push(season(from, 8, 4, c, Post::default()));
}

/// The pay, the years, both buyouts, the offset and what goes with them are
/// what lay on the table when you signed, and what you asked for first came
/// first.
#[test]
fn what_you_sign_is_what_you_agreed() {
    let mut w = seat("nfl");
    let e = Employer::College(power(&w));
    let k = offered(&mut w, e, Role::HeadCoach);
    let first = on_table(&w, Which::Offer(k));
    let line = &w.career.as_ref().unwrap().market.offers[k];
    assert_eq!((line.pay, line.years), (first.salary, first.years), "the offer says what lies on the table");
    assert!(first.bonuses.iter().any(|b| b.mark == GoalKind::Reach(Rung::Title) && b.pays > 0.0), "{first:?}");

    let mut ask = first.clone();
    ask.salary *= 1.1;
    ask.exit = 0.0;
    ask.roll = Some(9);
    let r = talk::step(&mut w, Which::Offer(k), &ask, Some(Term::Roll), false).unwrap();
    assert_eq!(r.answer, Answer::Moved, "{r:?}");
    let now = on_table(&w, Which::Offer(k));
    assert_eq!(now, r.now);
    assert!(now.better(Term::Roll, &first) > 0.0, "what matters most to you came first: {now:?}");
    market::accept(&mut w, k).unwrap();
    let (c, j) = (contract(&w), w.coaches[me(&w)].job.unwrap());
    assert_eq!(j.employer, e);
    assert_eq!((c.salary, c.buyout_share, c.exit_share, c.offset), (now.salary, now.buyout, now.exit, now.offset));
    assert_eq!(c.through, j.first_season() + i32::from(now.years) - 1);
    let live = deal(&w).live.clone().unwrap();
    assert_eq!((live.employer, live.package), (e, now));
}

/// Less pay for more of a guarantee costs him the same: he says yes on the
/// spot, however little he wants to pay, and shakes on it once.
#[test]
fn a_trade_that_costs_him_nothing_is_a_yes() {
    let mut w = seat("nfl");
    let e = Employer::College(power(&w));
    let k = offered(&mut w, e, Role::HeadCoach);
    let first = on_table(&w, Which::Offer(k));
    let mut ask = first.clone();
    ask.salary = price::said(first.salary * 0.85);
    ask.years += 1;
    ask.offset = false;
    let p = Price::of(&w, e, Role::HeadCoach);
    assert!(p.cost(&ask) < p.cost(&first), "{} {}", p.cost(&ask), p.cost(&first));
    let r = talk::step(&mut w, Which::Offer(k), &ask, None, false).unwrap();
    assert_eq!((r.answer, &r.now), (Answer::Yes, &ask), "{r:?}");
    assert!(talk::step(&mut w, Which::Offer(k), &first, None, false).is_err(), "you shook on it");
}

/// Over many tables: he never goes past his limit, he runs out of numbers,
/// some of his last numbers aren't, and a man you push past a true one can
/// call the next name. An ask out of this world moves nothing.
#[test]
fn he_has_a_last_number() {
    let mut w = seat("nfl");
    let all = powers(&w);
    let (mut early, mut walked, mut held) = (0, 0, 0);
    for s in 0..60u32 {
        w.career.as_mut().unwrap().seed = s;
        let e = Employer::College(all[s as usize % all.len()]);
        let k = offered(&mut w, e, Role::HeadCoach);
        let which = Which::Offer(k);
        let t = your_deal::table(&w, which).unwrap();
        let p = Price::of(&w, e, Role::HeadCoach);
        let top = p.cost(&t.first) + t.room;
        if s % 3 == 0 {
            let mut wild = t.now.clone();
            wild.salary *= 3.0;
            let r = talk::step(&mut w, which, &wild, None, false).unwrap();
            assert_eq!((r.answer, &r.now), (Answer::Wild, &t.now));
        }
        let mut last_at = None;
        for n in 0..12 {
            let Some(t) = your_deal::table(&w, which) else { break };
            let before = t.rounds.last().map(|r| (r.said.clone(), r.tell.clone()));
            let mut ask = t.now.clone();
            ask.salary = ask.salary.max(t.first.salary) * 1.08;
            let Ok(r) = talk::step(&mut w, which, &ask, Some(Term::Salary), false) else {
                assert!(!talk::can_ask(&w, &your_deal::table(&w, which).unwrap()), "round {n}");
                break;
            };
            assert!(p.cost(&r.now) <= top + 1.0, "past his limit: {r:?}");
            assert!(!r.said.is_empty() && !r.said.contains('{') && !r.tell.contains('{'), "{r:?}");
            if let Some((said, tell)) = before {
                assert!(said != r.said && tell != r.tell, "the same words twice running: {r:?}");
            }
            if r.last && last_at.is_none() {
                last_at = Some((n, r.now.salary));
            }
            if let Some((at, sum)) = last_at
                && n > at
            {
                early += u32::from(r.now.salary > sum);
                held += u32::from(r.answer == Answer::Held);
                walked += u32::from(r.answer == Answer::Walked);
            }
        }
        assert!(last_at.is_some(), "seed {s}: he never came to a last number");
        if let Some(c) = w.career.as_mut() {
            c.market.offers.clear();
            c.market.passed.clear();
        }
    }
    assert!(early > 0, "a last number that wasn't");
    assert!(walked > 0 && held > 0, "walked {walked}, held {held}");
}

/// Winning a bowl and then more is paid step by step, each step once, and
/// a season at the wins in your deal adds a year once.
#[test]
fn a_season_pays_what_it_reached_once() {
    let mut w = seat("scholarship");
    let (c, y) = (me(&w), w.year);
    let Team::College(p) = Team::seat(&w).unwrap() else { panic!() };
    let mut d = Date::ymd(y, 12, 10);
    let mut next = |w: &mut World| {
        d = d.add(1);
        w.today = d;
        kept::day(w, d);
    };
    next(&mut w);
    let live = deal(&w).live.clone().unwrap();
    assert!(live.usual && live.paid.is_empty(), "a deal nobody talked about is the job's usual one");
    let team = Team::College(p);
    let pays = |r: Rung| {
        live.package.bonuses.iter().find(|b| bar_goals::rung(team, b.mark) == Some(r)).map_or(0.0, |b| b.pays)
    };
    assert!(pays(Rung::Bowl) > 0.0 && pays(Rung::Playoffs) > pays(Rung::Bowl), "{:?}", live.package.bonuses);
    if let Some(l) = w.career.as_mut().and_then(|c| c.deal.live.as_mut()) {
        l.package.roll = Some(8);
    }
    let coming = kept::status(&w, &live, y + 1);
    assert!(coming.iter().all(|s| s.state == "open"), "a season nobody has scheduled yet is all ahead of it");
    let through = contract(&w).through;
    w.programs[p].seasons.push(season(y, 9, 3, c, Post { bowl: true, ..Default::default() }));
    next(&mut w);
    let paid = |w: &World| deal(w).live.as_ref().unwrap().paid_in(y);
    assert_eq!(paid(&w), pays(Rung::Bowl));
    assert!(news(&w, "job:bonus:").unwrap().text.contains("bowl"), "{:?}", news(&w, "job:bonus:"));
    let longer = contract(&w).through;
    assert_eq!(longer, through + 1, "nine wins past the eight in your deal");
    next(&mut w);
    assert_eq!((paid(&w), contract(&w).through), (pays(Rung::Bowl), longer), "once");
    w.programs[p].seasons.last_mut().unwrap().post.playoff = Some(3);
    next(&mut w);
    assert_eq!(paid(&w), pays(Rung::Playoffs), "the deeper step pays what the bowl hadn't");
    // On to the title game before the deal is read again: that step is on
    // its way, and the semifinal under it pays nothing of its own.
    w.programs[p].seasons.last_mut().unwrap().post.playoff = Some(0);
    let at = |w: &World, r: Rung| {
        let rows = kept::status(w, &kept::of(w).unwrap(), y);
        rows.into_iter().find(|s| bar_goals::rung(team, s.mark) == Some(r)).map(|s| s.state)
    };
    assert_eq!((at(&w, Rung::Round(0)), at(&w, Rung::Round(1))), (Some("due"), Some("reached")));
    next(&mut w);
    assert_eq!(paid(&w), pays(Rung::Round(0)));
    assert_eq!((at(&w, Rung::Round(0)), at(&w, Rung::Round(1))), (Some("paid"), Some("reached")));
    assert_eq!((at(&w, Rung::Bowl), at(&w, Rung::Title)), (Some("paid"), Some("gone")), "the title itself got away");
}

/// A deal at home: nothing is yours until you sign it. One he offered on
/// his own is signed as it lies on its last day, one you asked for lapses,
/// and yours can be left while the old one runs.
#[test]
fn a_new_deal_at_home_waits_for_you() {
    let mut w = seat("scholarship");
    let c = me(&w);
    let old = contract(&w);
    let better = Contract { through: old.through + 1, salary: old.salary * 1.05, ..old };
    assert!(home::offered(&mut w, c, Why::Season, better));
    assert_eq!(contract(&w), old, "nothing moved yet");
    assert_eq!(news(&w, "job:table:").unwrap().weight, Weight::Stop);
    let t = your_deal::table(&w, Which::Home).unwrap();
    assert!(t.now.salary >= old.salary && your_deal::through(&w, &t, t.now.years) == better.through, "{t:?}");
    w.today = t.until;
    home::morning(&mut w, t.until);
    assert_eq!(contract(&w), old, "its last day is yours");
    w.today = t.until.add(1);
    home::morning(&mut w, t.until.add(1));
    assert_eq!(contract(&w).through, better.through, "signed as it lay");
    let n = news(&w, "job:deal:").unwrap();
    assert!(n.weight == Weight::Letter && n.letter.is_some(), "he writes that it's signed");
    assert!(deal(&w).home.is_none());

    // One you asked for.
    let signed = contract(&w);
    assert!(home::granted(&mut w));
    let t = your_deal::table(&w, Which::Home).unwrap();
    assert!(t.why == Why::Asked && !home::signs_itself(&t.why));
    w.today = t.until.add(1);
    home::morning(&mut w, t.until.add(1));
    assert_eq!(contract(&w), signed, "you never signed it");
    assert!(home::granted(&mut w));
    your_deal::leave(&mut w, Which::Home).unwrap();
    assert_eq!(contract(&w), signed);

    // One that ran out can't be left; it can be signed.
    let up = Contract { through: home::base(&w, w.coaches[c].job.unwrap().employer) + 3, ..signed };
    assert!(home::offered(&mut w, c, Why::Expired, up));
    assert!(your_deal::leave(&mut w, Which::Home).is_err());
    your_deal::sign(&mut w, Which::Home).unwrap();
    assert_eq!(contract(&w).through, up.through);
}

/// You ask your boss for a new deal once you have coached a game under the
/// old one: a man who trusts you puts one on the table, and you can't ask
/// again right away. Another team's offer on his desk is a table too, once a
/// year.
#[test]
fn you_ask_for_a_new_deal_or_show_him_an_offer() {
    let mut w = seat("scholarship");
    let team = Team::seat(&w).unwrap();
    let Team::College(p) = team else { panic!() };
    let key = boss::boss(&w, team).key();
    let (c, y) = (me(&w), w.year);
    w.coaches[c].job.as_mut().unwrap().first = y;
    w.programs[p].seasons.retain(|s| s.year < y);
    assert!(home::cant_ask(&w).is_some_and(|x| x.contains("before you've coached a game in it")));
    let typed = asked::money(&w, team, AskKind::Extension, &asked::Case::default());
    assert!(!typed.yes && typed.why == [asked::Why::TooSoon], "{typed:?}");
    w.programs[p].seasons.push(season(y, 8, 4, c, Post::default()));
    // Three years in, not your first.
    w.folk.mine.since = Some(w.today.add(-1_100));
    let (start, mut yes, mut no) = (w.today, 0, 0);
    for s in 0..24 {
        w.today = start.add(s);
        w.folk.mine.set_trust(key, 0.95);
        w.folk.asks.clear();
        w.career.as_mut().unwrap().deal = Default::default();
        assert!(home::cant_ask(&w).is_none());
        home::ask(&mut w).unwrap();
        assert!(home::cant_ask(&w).is_some(), "one ask at a time");
        if deal(&w).home.is_some() { yes += 1 } else { no += 1 }
    }
    assert!(yes > no && no > 0, "{yes} yes, {no} no");
    w.today = start;
    w.career.as_mut().unwrap().deal = Default::default();

    let mut old = contract(&w);
    old.salary *= 0.6;
    w.coaches[c].contract = Some(old);
    let e = Employer::College(power(&w));
    let (mut fights, mut blesses) = (0, 0);
    for s in 0..24 {
        w.career.as_mut().unwrap().seed = s;
        w.career.as_mut().unwrap().deal = Default::default();
        w.folk.mine.set_trust(key, 0.8);
        let k = offered(&mut w, e, Role::HeadCoach);
        assert!(home::cant_shop(&w, k).is_none());
        home::shop(&mut w, k).unwrap();
        match your_deal::table(&w, Which::Home) {
            Some(t) => {
                fights += 1;
                assert!(matches!(t.why, Why::Offer(_)) && t.now.salary >= old.salary, "{t:?}");
                let until = w.career.as_ref().unwrap().market.offers[k].until;
                assert_eq!(t.until, until, "his answer has to beat theirs");
            }
            None => blesses += 1,
        }
        assert!(home::cant_shop(&w, k).is_some(), "not twice in a year");
        w.career.as_mut().unwrap().market.offers.clear();
    }
    assert!(fights > 0 && blesses > 0, "{fights} fought, {blesses} didn't");
}

/// A high school pays by the district's scale: no contract, no pay talk.
/// One more paid assistant and a project are what a principal can give.
#[test]
fn a_high_school_talks_about_help_not_pay() {
    let mut w = seat("nfl");
    let h = w.high_schools.iter().position(|s| s.coach.is_some()).unwrap();
    let e = Employer::HighSchool(h);
    let k = offered(&mut w, e, Role::HeadCoach);
    assert_eq!(your_deal::open_terms(&w, e, Role::HeadCoach), [Term::Staff, Term::Facility]);
    let first = on_table(&w, Which::Offer(k));
    let mut ask = first.clone();
    ask.salary *= 2.0;
    assert!(talk::step(&mut w, Which::Offer(k), &ask, None, false).is_err(), "pay isn't up for talk");
    ask.staff = 0.1;
    let mut got = false;
    for _ in 0..8 {
        let Ok(r) = talk::step(&mut w, Which::Offer(k), &ask, Some(Term::Staff), false) else { break };
        assert_eq!(r.now.salary, first.salary);
        got |= r.now.staff > 0.0;
        if r.answer == Answer::Yes {
            break;
        }
    }
    assert!(got, "a man who wants you finds one more stipend");
    let before = crate::world::hs_staff::staff_size(&w.high_schools[h]);
    market::accept(&mut w, k).unwrap();
    assert!(w.coaches[me(&w)].contract.is_none(), "a stipend, not a contract");
    assert_eq!(crate::world::hs_assistants::stipends(&w, h), before + 1, "one more paid assistant");
    assert!(home::cant_ask(&w).unwrap().contains("scale"));
}

/// A project in your deal is started within the year, or what you'd owe
/// for leaving is off it.
#[test]
fn a_promised_project_is_built_or_costs_him() {
    let mut w = seat("scholarship");
    let (c, d) = (me(&w), w.today);
    kept::day(&mut w, d);
    let mut k = contract(&w);
    k.exit_share = 0.3;
    w.coaches[c].contract = Some(k);
    if let Some(l) = w.career.as_mut().and_then(|c| c.deal.live.as_mut()) {
        l.project = kept::Project::Promised(d.add(30));
    }
    // The first Mondays of the months he has.
    let monday = |mut x: Date| {
        while x.weekday() != crate::calendar::Weekday::Mon || x.day() > 7 {
            x = x.add(1);
        }
        x
    };
    for x in [monday(d), monday(d.add(31)), monday(d.add(62))] {
        w.today = x;
        kept::day(&mut w, x);
    }
    match deal(&w).live.as_ref().unwrap().project {
        kept::Project::Started(_) => assert_eq!(contract(&w).exit_share, 0.3),
        kept::Project::Fell(_) => {
            assert_eq!(contract(&w).exit_share, 0.0);
            assert_eq!(news(&w, "job:project:").unwrap().weight, Weight::Letter);
        }
        x => panic!("{x:?} a month past its day"),
    }
}

/// An assistant talks to his head coach, about his own deal.
#[test]
fn an_assistant_talks_with_his_head_coach() {
    let mut w = seat("scholarship");
    let p = power(&w);
    let e = Employer::College(p);
    // A head coach whose exit money eats the whole of a coordinator's pay
    // isn't offered the job.
    assert!(market::too_dear(&mut w, e, Role::OffensiveCoordinator, 0));
    let c = me(&w);
    let mut free = contract(&w);
    free.exit_share = 0.0;
    w.coaches[c].contract = Some(free);
    assert!(!market::too_dear(&mut w, e, Role::OffensiveCoordinator, 0));
    let k = offered(&mut w, e, Role::OffensiveCoordinator);
    let open = your_deal::open_terms(&w, e, Role::OffensiveCoordinator);
    assert!(open.contains(&Term::Exit) && !open.contains(&Term::Staff) && !open.contains(&Term::Facility));
    let man = your_deal::across(&w, e, Role::OffensiveCoordinator);
    assert_eq!(
        (man.name, man.title.as_str()),
        (w.coaches[w.programs[p].head_coach.unwrap()].name.clone(), "Head coach")
    );
    let mut ask = on_table(&w, Which::Offer(k));
    ask.salary *= 1.05;
    talk::step(&mut w, Which::Offer(k), &ask, None, false).unwrap();
    let now = on_table(&w, Which::Offer(k));
    market::accept(&mut w, k).unwrap();
    assert_eq!(contract(&w).salary, now.salary);
    // At home the ask is his head coach's to answer, once a game is played.
    assert!(home::ask(&mut w).is_err());
    played(&mut w, p);
    for s in 0..40 {
        w.career.as_mut().unwrap().seed = s;
        w.folk.asks.clear();
        home::ask(&mut w).unwrap();
        if deal(&w).home.is_some() {
            break;
        }
    }
    let t = your_deal::table(&w, Which::Home).expect("one head coach in forty sits down with him");
    assert_eq!(t.role, Role::OffensiveCoordinator);
    // His deal ran out: a new one lies there from signing day.
    w.career.as_mut().unwrap().deal.home = None;
    let mut k = contract(&w);
    k.through = w.year;
    w.coaches[c].contract = Some(k);
    let day = w.dates.signing_day;
    w.today = day.add(-1);
    home::run_out(&mut w, day.add(-1));
    assert!(deal(&w).home.is_none(), "it still runs");
    w.today = day;
    home::run_out(&mut w, day);
    let t = your_deal::table(&w, Which::Home).unwrap();
    assert!(t.why == Why::Expired && your_deal::through(&w, &t, t.now.years) > w.year, "{t:?}");
}

/// Your agent reads the man and does the talking; you sign.
#[test]
fn your_agent_does_the_talking() {
    let mut w = seat("scholarship");
    if w.market.agents.is_empty() {
        crate::world::pro::market::staff_agents(&mut w);
    }
    let list = agent::candidates(&w);
    assert!(list.len() >= 3, "{list:?}");
    if let Some(no) = list.iter().find(|x| x.no.is_some()) {
        assert!(agent::hire(&mut w, no.agent).is_err(), "too big for you yet");
    }
    let who = list.iter().filter(|x| x.no.is_none()).max_by_key(|x| x.size).unwrap().clone();
    agent::hire(&mut w, who.agent).unwrap();
    assert!(agent::candidates(&w).iter().all(|x| x.agent != who.agent));
    let e = Employer::College(power(&w));
    let mut better = 0;
    for s in 0..12 {
        w.career.as_mut().unwrap().seed = s;
        let k = offered(&mut w, e, Role::HeadCoach);
        let first = on_table(&w, Which::Offer(k));
        let said = agent::finish(&mut w, Which::Offer(k)).unwrap();
        assert!(said.starts_with(&who.name), "{said}");
        if let Some(t) = your_deal::table(&w, Which::Offer(k)) {
            let p = Price::of(&w, e, Role::HeadCoach);
            better += u32::from(p.cost(&t.now) > p.cost(&first));
            assert!(t.rounds.iter().all(|r| r.agent));
        }
        w.career.as_mut().unwrap().market.offers.clear();
    }
    assert!(better >= 8, "{better} of 12 tables better for it");
    agent::drop(&mut w).unwrap();
    assert!(deal(&w).agent.is_none());
}

/// In the last season of your deal people ask whether you're staying; a
/// new one ends the talk.
#[test]
fn the_last_season_of_your_deal_makes_people_ask() {
    let mut w = seat("scholarship");
    let c = me(&w);
    let mut k = contract(&w);
    k.through = w.year + 2;
    w.coaches[c].contract = Some(k);
    assert!(!hot_seat::unsure(&w, c));
    k.through = w.year;
    w.coaches[c].contract = Some(k);
    assert!(hot_seat::unsure(&w, c) && hot_seat::deal_ending(&w, c) && !hot_seat::on(&w, c));
    assert!(home::granted(&mut w));
    your_deal::sign(&mut w, Which::Home).unwrap();
    assert!(!hot_seat::unsure(&w, c));
}

/// A career and an offer from before the talks load, and the offer lies on
/// a table made from its pay and its years.
#[test]
fn a_save_from_before_the_talks_loads() {
    let mut w = seat("nfl");
    let e = Employer::College(power(&w));
    offered(&mut w, e, Role::HeadCoach);
    let mut v = serde_json::to_value(w.career.as_ref().unwrap()).unwrap();
    v.as_object_mut().unwrap().remove("deal");
    let o = v["market"]["offers"][0].as_object_mut().unwrap();
    o.remove("table");
    let (pay, years) = (o["pay"].as_f64().unwrap(), o["years"].as_u64().unwrap());
    w.career = Some(serde_json::from_value(v).unwrap());
    let t = your_deal::table(&w, Which::Offer(0)).unwrap();
    assert_eq!((t.now.salary, u64::from(t.now.years)), (price::said(pay), years));
    assert!(deal(&w).home.is_none() && deal(&w).live.is_none());
    let mut ask = t.now.clone();
    ask.salary *= 1.05;
    talk::step(&mut w, Which::Offer(0), &ask, None, false).unwrap();
    assert!(!words::line(&t.now, e).is_empty());
}
