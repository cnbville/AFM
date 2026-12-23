//! Waiver claims: a club at its roster limit makes room for a claim only
//! with a release that frees cap room, never one whose dead money outweighs
//! what it saves; a claim beats the man it costs by what the club can be
//! sure of; a spot short of men is filled once, never by letting its own
//! men go; and your staff asks before it lets a starter or a captain go.

use crate::calendar::Date;
use crate::positions::Position;
use crate::world::front_office::{self as fo, Duty, Owner};
use crate::world::pro::{self, DeadWhy, Status, market, money};
use crate::world::{World, WorldOptions};

#[test]
fn a_full_club_never_cuts_a_big_contract_to_make_room_for_a_claim() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let (year, d) = (w.year, w.today);
    let june1 = pro::after_june1(&w, d);
    // The first club in the waiver order gets the first look.
    let t = market::waiver_order(&w, d)[0];
    let pos = Position::WR;
    let receivers = |w: &World| -> Vec<usize> {
        w.clubs[t]
            .roster
            .iter()
            .copied()
            .filter(|&j| {
                w.people[j].player.position == pos
                    && w.people[j].pro.as_ref().is_some_and(|c| c.status == Status::Roster && c.out_weeks == 0)
            })
            .collect()
    };
    let mine = receivers(&w);
    assert!(mine.len() >= 2, "the club has {} receivers", mine.len());
    // His worst receiver five months into a long extension: most of it
    // signing bonus, so a release now would cost far more than it saves.
    let worst = *mine.iter().min_by(|&&a, &&b| pro::grade(&w, t, a).total_cmp(&pro::grade(&w, t, b))).unwrap();
    let deal = money::build(
        t,
        money::Kind::Veteran,
        year,
        &money::Terms { bonus_share: 0.6, ..money::Terms::flat(5, 30.0e6) },
    );
    assert!(
        deal.cut_savings(year, d, june1) < -20.0e6,
        "the deal's release frees {}",
        deal.cut_savings(year, d, june1)
    );
    w.people[worst].pro.as_mut().unwrap().contract = Some(deal);
    // Room on the cap for any claim, and a roster at its limit.
    w.clubs[t].carryover += 400.0e6;
    let full = pro::count(&w, t, Status::Roster) as u32;
    w.rules.nfl_offseason = full;
    w.rules.nfl_roster = full;
    // The league's best receiver from elsewhere, young enough for waivers.
    let other = (0..w.people.len())
        .filter(|&i| {
            w.people[i].player.position == pos
                && w.people[i].pro.as_ref().is_some_and(|c| {
                    c.status == Status::Roster && c.team.is_some_and(|x| x != t) && c.contract.is_some()
                })
        })
        .max_by(|&a, &b| pro::grade(&w, t, a).total_cmp(&pro::grade(&w, t, b)))
        .unwrap();
    assert!(pro::grade(&w, t, other) >= pro::grade(&w, t, worst) + 2.0, "the claim is an upgrade on him");
    let c = w.people[other].pro.as_mut().unwrap();
    c.credited = 1;
    let k = c.contract.as_mut().unwrap();
    *k = money::build(k.team, money::Kind::Minimum, year, &money::Terms::flat(1, money::minimum(year, 1)));
    pro::release_with(&mut w, other, d, "a test release", false, true, DeadWhy::Released);
    assert!(w.people[other].pro.as_ref().unwrap().on_waivers);
    // What each receiver's release would free today.
    let frees: Vec<(usize, f64)> = mine
        .iter()
        .map(|&j| {
            let k = w.people[j].pro.as_ref().unwrap().contract.as_ref();
            (j, k.map_or(0.0, |k| if k.team == t { k.cut_savings(year, d, june1) } else { 0.0 }))
        })
        .collect();
    market::claims(&mut w, d);
    // He keeps his job: the club claims only with a cheaper release, or not at all.
    assert!(w.clubs[t].roster.contains(&worst), "the club cut its $150M receiver for a waiver claim");
    let id = w.people[worst].player.id;
    assert!(!w.clubs[t].dead.iter().any(|x| x.player == id), "dead money for the receiver it kept");
    // Whoever it let go freed cap room: his dead money no more than his cap number.
    let gone: Vec<(usize, f64)> = frees.into_iter().filter(|(j, _)| !w.clubs[t].roster.contains(j)).collect();
    if w.people[other].pro.as_ref().unwrap().team == Some(t) {
        assert_eq!(gone.len(), 1, "one receiver made room");
    }
    assert!(gone.iter().all(|x| x.1 >= 0.0), "a release that cost cap room: {gone:?}");
}

/// Club `t`'s healthy men on its 53 at `pos`.
fn healthy_at(w: &World, t: usize, pos: Position) -> Vec<usize> {
    w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&j| {
            w.people[j].player.position == pos
                && w.people[j].pro.as_ref().is_some_and(|c| c.status == Status::Roster && c.out_weeks == 0)
        })
        .collect()
}

/// Puts the best `n` men at `pos` from clubs other than `t` on the wire, on
/// minimum deals and young enough for waivers.
fn wire(w: &mut World, t: usize, pos: Position, n: usize, d: Date) -> Vec<usize> {
    let year = w.year;
    let mut v: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            w.people[i].player.position == pos
                && w.people[i].pro.as_ref().is_some_and(|c| {
                    c.status == Status::Roster && c.team.is_some_and(|x| x != t) && c.contract.is_some()
                })
        })
        .collect();
    v.sort_by(|&a, &b| pro::grade(w, t, b).total_cmp(&pro::grade(w, t, a)).then(a.cmp(&b)));
    v.truncate(n);
    for &i in &v {
        let c = w.people[i].pro.as_mut().unwrap();
        c.credited = 1;
        let k = c.contract.as_mut().unwrap();
        *k = money::build(k.team, money::Kind::Minimum, year, &money::Terms::flat(1, money::minimum(year, 1)));
        pro::release_with(w, i, d, "a test release", false, true, DeadWhy::Released);
    }
    v
}

/// The screen gaps read (2026-12-22): a club short of healthy receivers let
/// its own receivers go one by one for claims, the spot stayed short, and
/// the rule ran down the wire. Now the spot is filled once, by men who
/// beat the ones they cost, and the men let go come from spots with men to
/// spare.
#[test]
fn a_short_spot_is_filled_once_and_keeps_its_own_men() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let d = w.today;
    let t = market::waiver_order(&w, d)[0];
    let pos = Position::WR;
    // Its receivers hurt for a few weeks but two: short of the six it carries.
    let mine = healthy_at(&w, t, pos);
    assert!(mine.len() >= 3, "the club has {} receivers", mine.len());
    for &j in mine.iter().skip(2) {
        w.people[j].pro.as_mut().unwrap().out_weeks = 3;
    }
    let kept = healthy_at(&w, t, pos);
    let short = league_slots(pos).saturating_sub(kept.len());
    assert!(short > 0, "{} healthy receivers", kept.len());
    w.clubs[t].carryover += 400.0e6;
    w.rules.nfl_offseason = pro::count(&w, t, Status::Roster) as u32;
    w.rules.nfl_roster = w.rules.nfl_offseason;
    let before: Vec<usize> = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&j| w.people[j].pro.as_ref().is_some_and(|c| c.status == Status::Roster))
        .collect();
    let on = wire(&mut w, t, pos, 10, d);
    market::claims(&mut w, d);
    let took = on.iter().filter(|&&i| w.people[i].pro.as_ref().unwrap().team == Some(t)).count();
    assert!(took >= 1, "the first club in the order took none of the league's best receivers");
    assert!(took >= short.min(on.len()), "{took} claims for a spot {short} short");
    // Nobody it claimed was let go again, and its hurt receivers all stay.
    for &i in &on {
        let c = w.people[i].pro.as_ref().unwrap();
        assert!(c.team == Some(t) || c.former != Some(t), "claimed and let go again the same day");
    }
    for &j in mine.iter().skip(2) {
        assert!(w.clubs[t].roster.contains(&j), "it let a hurt receiver go");
    }
    // Filling the spot cost men at spots with men to spare; a receiver of
    // its own went only for a claim past the shortfall, an upgrade on him.
    let gone: Vec<usize> = before.iter().copied().filter(|j| !w.clubs[t].roster.contains(j)).collect();
    assert_eq!(gone.len(), took, "one man let go for each claim at a full 53");
    let own = gone.iter().filter(|&&j| w.people[j].player.position == pos).count();
    assert!(own <= took - short.min(took), "{own} of its receivers let go to fill a spot {short} short");
    for &j in gone.iter().filter(|&&j| w.people[j].player.position != pos) {
        let p = w.people[j].player.position;
        assert!(healthy_at(&w, t, p).len() >= league_slots(p), "{p:?} left short");
    }
}

fn league_slots(pos: Position) -> usize {
    crate::league::depth_slots(pos).roster
}

/// The front office read (2026-12-22): clubs claimed any man 2 points over
/// their worst at the spot, so the club reading him highest of 31 almost
/// always took him. A claim must now clear the man it costs by what the
/// club can be sure of (its read less its doubt) and what its own man is
/// worth for knowing the playbook.
#[test]
fn a_claim_beats_the_man_it_costs_by_what_the_club_is_sure_of() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let d = w.today;
    let t = market::waiver_order(&w, d)[0];
    let pos = Position::CB;
    let mine = healthy_at(&w, t, pos);
    let worst = *mine.iter().min_by(|&&a, &&b| pro::grade(&w, t, a).total_cmp(&pro::grade(&w, t, b))).unwrap();
    let floor = pro::grade(&w, t, worst);
    w.clubs[t].carryover += 400.0e6;
    w.rules.nfl_offseason = pro::count(&w, t, Status::Roster) as u32;
    w.rules.nfl_roster = w.rules.nfl_offseason;
    // A corner it reads 1 point over its worst: an upgrade by the old rule's
    // half, short of what it can be sure of.
    let i = (0..w.people.len())
        .filter(|&i| {
            w.people[i].player.position == pos
                && w.people[i]
                    .pro
                    .as_ref()
                    .is_some_and(|c| c.status == Status::Roster && c.team.is_some_and(|x| x != t))
        })
        .min_by(|&a, &b| {
            (pro::grade(&w, t, a) - floor - 1.0).abs().total_cmp(&(pro::grade(&w, t, b) - floor - 1.0).abs())
        })
        .unwrap();
    let _ = wire_one(&mut w, i, d);
    market::claims(&mut w, d);
    let sure = pro::grade(&w, t, i) - market::CLAIM_DOUBT * pro::read_doubt(&w, t, i);
    let took = w.people[i].pro.as_ref().unwrap().team == Some(t);
    assert_eq!(took, !w.clubs[t].roster.contains(&worst), "a claim at a full 53 costs its worst man");
    if took {
        assert!(sure >= floor + market::CLAIM_PLAYBOOK, "claimed on {sure:.1} over a man read {floor:.1}");
    }
    if sure < floor + market::CLAIM_PLAYBOOK {
        assert!(!took, "claimed a man it can't be sure beats its own");
    }
}

/// The next day's claims, at 4 PM as the clock runs them.
fn next_day(w: &mut World) {
    w.today = w.today.add(1);
    let d = w.today;
    market::claims(w, d);
}

fn wire_one(w: &mut World, i: usize, d: Date) -> usize {
    let year = w.year;
    let c = w.people[i].pro.as_mut().unwrap();
    c.credited = 1;
    let k = c.contract.as_mut().unwrap();
    *k = money::build(k.team, money::Kind::Minimum, year, &money::Terms::flat(1, money::minimum(year, 1)));
    pro::release_with(w, i, d, "a test release", false, true, DeadWhy::Released);
    i
}

/// Your staff holds waivers: a claim that would let a captain of yours go
/// waits a day for your word, on what needs you; left alone, the staff
/// passes and keeps him. A claim that lets a backup go is in the morning
/// letter with both men named.
#[test]
fn your_staff_asks_before_a_claim_costs_you_a_captain() {
    let mut w = super::legacy::seat("nfl");
    let t = fo::club(&w).unwrap();
    w.front_office.set_owner(Duty::Waivers, Owner::Staff);
    let d = w.today;
    let pos = Position::WR;
    let mine = healthy_at(&w, t, pos);
    let worst = *mine.iter().min_by(|&&a, &&b| pro::grade(&w, t, a).total_cmp(&pro::grade(&w, t, b))).unwrap();
    w.clubs[t].captains.push(worst);
    w.clubs[t].carryover += 400.0e6;
    w.rules.nfl_offseason = pro::count(&w, t, Status::Roster) as u32;
    w.rules.nfl_roster = w.rules.nfl_offseason;
    // Every other club passes: the claim is yours to make or not.
    let on = wire(&mut w, t, pos, 1, d);
    let i = on[0];
    for x in 0..w.clubs.len() {
        if x != t {
            w.clubs[x].carryover -= 1.0e12;
        }
    }
    let id = w.people[i].player.id;
    // In a career a man waived today waits a day on the wire.
    market::claims(&mut w, d);
    assert!(w.people[i].pro.as_ref().unwrap().on_waivers);
    next_day(&mut w);
    assert!(w.clubs[t].roster.contains(&worst), "the staff let a captain go for a claim");
    assert!(w.people[i].pro.as_ref().unwrap().on_waivers, "he waits on the wire for your word");
    assert!(w.front_office.roster.asked.contains(&id));
    let name = w.people[i].name.clone();
    assert!(
        crate::world::decisions::open(&w).iter().any(|x| x.what.contains(&name) && x.by.is_some()),
        "the ask isn't on what needs you"
    );
    // Left alone, the staff passes on him and the captain stays.
    next_day(&mut w);
    assert!(w.clubs[t].roster.contains(&worst));
    assert_ne!(w.people[i].pro.as_ref().unwrap().team, Some(t));

    // Not a captain now, and a fresh man on the wire: the staff claims him
    // and the letter's act names both men.
    w.clubs[t].captains.retain(|&x| x != worst);
    let today = w.today;
    let next = wire(&mut w, t, pos, 1, today)[0];
    market::claims(&mut w, today);
    next_day(&mut w);
    if w.people[next].pro.as_ref().unwrap().team == Some(t) {
        let act =
            w.front_office.report.acts.iter().rev().find(|a| a.duty == Duty::Waivers).expect("no act for the claim");
        assert_eq!(act.who.as_ref().map(|x| x.0), Some(w.people[next].player.id));
        let gone = act.gone.as_ref().expect("the act doesn't name the man let go");
        assert!(act.what.contains(&gone.1), "{}", act.what);
        assert!(!w.clubs[t].roster.iter().any(|&j| w.people[j].player.id == gone.0));
    }
}
