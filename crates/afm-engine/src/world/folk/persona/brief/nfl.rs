//! An NFL club's business as its people know it: who would bring what in a
//! trade and why, whom to go and get, the cap, the cuts that save money, the
//! deals that are up, the market and the draft.

use std::collections::HashSet;

use crate::calendar::text::date_words_year;
use crate::numbers::money_said;
use crate::positions::Position;
use crate::same::Same;
use crate::world::folk::Team;
use crate::world::folk::claims::words::spot;
use crate::world::folk::persona::club;
use crate::world::folk::persona::negotiate::{knows as desk, trade};
use crate::world::front_office::deals::{self, round_word};
use crate::world::pro::{self, bargain, handshake, market, money, release, trades};
use crate::world::{Stage, World};

/// How many men each list holds.
const TRADES: usize = 6;
const TARGETS: usize = 8;
const CUTS: usize = 6;
const DEALS_UP: usize = 12;
const MARKET: usize = 12;
const DRAFT: usize = 40;
const DRAFT_NEEDS: usize = 12;

/// "a third-round pick", or less than any pick.
fn worth_words(w: &World, points: f64) -> String {
    club::worth(w, points)
        .map_or_else(|| "less than any pick".into(), |r| format!("about a {}-round pick", round_word(r)))
}

/// The positions the club needs help at, worst first.
fn holes(w: &World, t: usize) -> Vec<Position> {
    let mut v: Vec<(Position, f64)> = Position::ALL
        .iter()
        .filter(|p| !p.is_specialist())
        .map(|&p| (p, crate::career::need(&w.nfl[t], p)))
        .filter(|x| x.1 >= desk::HOLE * 0.5)
        .collect();
    v.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.index().cmp(&b.0.index())));
    super::first(v.into_iter().map(|x| x.0).collect(), 6)
}

/// A man's name, spot and age.
fn man(w: &World, i: usize) -> String {
    let p = &w.people[i];
    format!("{} ({}, {})", p.name, spot(p.player.position), p.player.age)
}

/// Your own club.
pub(super) fn club(w: &World, t: usize, v: &mut Vec<String>) {
    let needs = holes(w, t);
    let mut l = vec![
        match w.clubs[t].office.mode {
            pro::office::Mode::Contend => "The club is going for it this year",
            pro::office::Mode::Middle => "The club is somewhere in the middle this year",
            pro::office::Mode::Rebuild => "The club is rebuilding: young players and picks",
        }
        .to_string(),
    ];
    if !needs.is_empty() {
        l.push(format!(
            "Where the club needs help, worst first: {}",
            needs.iter().map(|p| spot(*p)).collect::<Vec<_>>().join(", ")
        ));
    }
    l.push(club::count_words(w, t));
    super::part(v, "Where the club stands", l);
    for_trade(w, t, v);
    targets(w, t, &needs, v);
    cap(w, t, v);
    on_the_market(w, t, &needs, v);
    draft(w, &needs, v);
}

/// What the club's own men would bring, and why a man could go.
fn for_trade(w: &World, t: usize, v: &mut Vec<String>) {
    let mut all: Vec<(usize, f64)> = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&i| bargain::movable(w, t, i))
        .filter_map(|i| Some((i, trades::fetches(w, t, t, i)?)))
        .filter(|x| club::worth(w, x.1).is_some())
        .collect();
    all.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    let why = |i: usize| trade::why_move(w, t, i);
    let (spare, core): (Vec<_>, Vec<_>) = all.into_iter().partition(|x| !why(x.0).is_empty());
    let l: Vec<String> = spare
        .iter()
        .take(TRADES)
        .map(|&(i, p)| format!("{}: would bring {}; why him: {}", man(w, i), worth_words(w, p), why(i).join(", ")))
        .collect();
    super::part(
        v,
        "Players the club should trade first, what other clubs would pay today and why him (your answer to who to trade)",
        if l.is_empty() { vec!["Nobody the club could easily spare would bring a pick today".into()] } else { l },
    );
    let l: Vec<String> = core
        .iter()
        .take(TRADES)
        .map(|&(i, p)| format!("{}: would bring {}, but it would hurt the team", man(w, i), worth_words(w, p)))
        .collect();
    super::part(v, "Players who would bring the most, if the coach wants a bigger trade", l);
}

/// Men other clubs would move who would start here.
fn targets(w: &World, t: usize, needs: &[Position], v: &mut Vec<String>) {
    let mut all: Vec<(usize, usize, f64)> = Vec::new();
    for o in crate::world::franchise::active_teams_in(w, w.year).into_iter().filter(|&o| o != t) {
        for &i in &w.clubs[o].roster {
            if needs.contains(&w.people[i].player.position)
                && bargain::movable(w, o, i)
                && !trade::moves(w, o, i).is_empty()
            {
                let up = bargain::upgrade(w, t, i);
                if up > 0.0 {
                    all.push((i, o, up));
                }
            }
        }
    }
    all.sort_by(|a, b| b.2.same_cmp(&a.2).then(a.0.cmp(&b.0)));
    let l: Vec<String> = all
        .iter()
        .take(TARGETS)
        .map(|&(i, o, _)| {
            format!(
                "{}, {}: better than who starts here now; they'd want {}",
                man(w, i),
                w.nfl[o].name,
                worth_words(w, trades::asking(w, t, o, i))
            )
        })
        .collect();
    super::part(v, "Players other clubs might trade who would help here, best first", l);
}

/// The cap: the room, the biggest numbers on it, the cuts that save money
/// and the deals that are up.
fn cap(w: &World, t: usize, v: &mut Vec<String>) {
    let y = w.year;
    let roster = &w.clubs[t].roster;
    let mut l = Vec::new();
    if money::capped(y) {
        l.push(format!(
            "Cap room in {y}: {} of a {} cap",
            money_said(pro::cap_room(w, t, y)),
            money_said(money::price_cap(y))
        ));
        let mut hits: Vec<(usize, f64)> = roster
            .iter()
            .filter_map(|&i| Some((i, w.people[i].pro.as_ref()?.contract.as_ref()?.cap_hit(y))))
            .filter(|x| x.1 > 0.0)
            .collect();
        hits.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        l.push(format!(
            "The biggest cap numbers: {}",
            hits.iter()
                .take(6)
                .map(|&(i, h)| format!("{} {}", w.people[i].name, money_said(h)))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        let mut cuts: Vec<(usize, release::IfCut)> = roster
            .iter()
            .filter_map(|&i| Some((i, release::if_cut(w, i, w.today, false)?)))
            .filter(|x| x.1.saves > 1.5e6)
            .collect();
        cuts.sort_by(|a, b| b.1.saves.same_cmp(&a.1.saves).then(a.0.cmp(&b.0)));
        // A cut that saves money is only one to think about when the man
        // isn't worth his number: the staff would move on, or other clubs
        // wouldn't pay a pick for him on that deal.
        let calls: HashSet<usize> = crate::world::folk::roster_call::seat_calls(w)
            .into_iter()
            .filter(|c| c.mv != crate::world::folk::roster_call::Move::Keep)
            .map(|c| c.i)
            .collect();
        let c: Vec<String> = cuts
            .iter()
            .filter(|x| calls.contains(&x.0))
            .take(CUTS)
            .map(|(i, c)| {
                format!("{} saves {} and leaves {} in dead money", man(w, *i), money_said(c.saves), money_said(c.now))
            })
            .collect();
        if !c.is_empty() {
            l.push(format!("Cuts that make sense for the money: {}", c.join("; ")));
        }
    }
    let coming = handshake::first_year(w);
    let mut up: Vec<(usize, f64)> = roster
        .iter()
        .copied()
        .filter(|&i| {
            w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).is_some_and(|k| k.last_year() <= coming.max(y))
        })
        .map(|i| (i, crate::world::front_office::nfl::market_read(w, i).1))
        .collect();
    up.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    if !up.is_empty() {
        l.push(format!(
            "Our players whose deals end soonest and what the market would pay them a year: {}",
            up.iter()
                .take(DEALS_UP)
                .map(|&(i, m)| {
                    let last = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(y, |k| k.last_year());
                    format!("{}, deal through {last}, about {}", man(w, i), money_said(m))
                })
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    super::part(v, "The cap and the contracts", l);
}

/// Free agents today, and the men whose deals are up around the league.
fn on_the_market(w: &World, t: usize, needs: &[Position], v: &mut Vec<String>) {
    let fits = |i: usize| needs.contains(&w.people[i].player.position);
    let listed = |mut all: Vec<(usize, f64)>, with_club: bool| -> Vec<String> {
        all.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
        // The best at the needs first: at most three a position.
        let mut n = [0usize; crate::positions::POSITION_COUNT];
        all.into_iter()
            .filter(|x| {
                let k = &mut n[w.people[x.0].player.position.index()];
                *k += 1;
                *k <= 3
            })
            .take(MARKET)
            .map(|(i, _)| {
                let club = w.people[i].pro.as_ref().and_then(|c| c.team).filter(|_| with_club);
                let now = club.map_or(String::new(), |o| format!(", {} now", w.nfl[o].name));
                format!(
                    "{}{now}: about {} a year",
                    man(w, i),
                    money_said(crate::world::front_office::nfl::market_read(w, i).1)
                )
            })
            .collect()
    };
    let free: Vec<(usize, f64)> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.team.is_none() && c.contract.is_none()) && fits(i)
        })
        .map(|i| (i, market::consensus(w, i)))
        .collect();
    super::part(v, "Free agents today at the spots the club needs, best first", listed(free, false));
    if !deals::window_open(w) {
        let coming = handshake::first_year(w);
        let up: Vec<(usize, f64)> = crate::world::franchise::active_teams_in(w, w.year)
            .into_iter()
            .filter(|&o| o != t)
            .flat_map(|o| w.clubs[o].roster.iter().copied())
            .filter(|&i| {
                fits(i)
                    && w.people[i]
                        .pro
                        .as_ref()
                        .and_then(|c| c.contract.as_ref())
                        .is_some_and(|k| k.last_year() < coming)
            })
            .map(|i| (i, market::consensus(w, i)))
            .collect();
        super::part(
            v,
            "Players whose deals run out this spring at the spots the club needs, best first",
            listed(up, true),
        );
    }
}

/// Where the public has a man in the coming draft.
pub(super) fn public_rank(w: &World, id: u32) -> Option<String> {
    let r = crate::world::scouting::board::published_ranks(w).into_iter().find(|x| x.0 == id)?;
    Some(format!("The public boards have him number {} in the draft (a first round is {} picks)", r.1 + 1, w.nfl.len()))
}

/// The coming draft as the public has it, and the best at the needs.
fn draft(w: &World, needs: &[Position], v: &mut Vec<String>) {
    let mut r: Vec<(usize, usize)> = crate::world::scouting::board::published_ranks(w)
        .into_iter()
        .filter_map(|(id, k)| Some((k, crate::world::folk::person(w, id)?)))
        .collect();
    r.sort_unstable();
    let row = |k: usize, i: usize| {
        let p = &w.people[i];
        let school = p.college.map_or(String::new(), |c| format!(", {}", w.program_name(c)));
        format!("{}. {} ({}{school})", k + 1, p.name, spot(p.player.position))
    };
    let mut l: Vec<String> = [Some(&w.dates), w.prev_dates.as_ref()]
        .into_iter()
        .flatten()
        .map(|d| d.draft[0].date)
        .filter(|d| *d >= w.today)
        .min()
        .map(|d| format!("The {} draft opens on {}", d.year(), date_words_year(d)))
        .into_iter()
        .collect();
    if r.is_empty() {
        l.push("No public board of the class is out yet".into());
    } else {
        l.push(format!(
            "The public board: {}",
            r.iter().take(DRAFT).map(|&(k, i)| row(k, i)).collect::<Vec<_>>().join("; ")
        ));
        let n: Vec<String> = r
            .iter()
            .skip(DRAFT)
            .filter(|x| needs.iter().take(3).any(|p| *p == w.people[x.1].player.position))
            .take(DRAFT_NEEDS)
            .map(|&(k, i)| row(k, i))
            .collect();
        if !n.is_empty() {
            l.push(format!("Further down the board at the spots the club needs: {}", n.join("; ")));
        }
    }
    super::part(v, "The draft", l);
}

/// Another club's GM: his men, whom he'd move and for what, and which of
/// yours would help him.
pub(super) fn other_club(w: &World, o: usize, v: &mut Vec<String>) {
    let mut l = vec![format!("You run the {}", w.nfl[o].name)];
    let (won, lost) = crate::world::folk::facts::record_now(w, Team::Nfl(o));
    if won + lost > 0 {
        l.push(format!("Record this season: {won}-{lost}"));
    }
    let needs = holes(w, o);
    if !needs.is_empty() {
        l.push(format!(
            "Spots YOUR OWN club is weak at: {}",
            needs.iter().map(|p| spot(*p)).collect::<Vec<_>>().join(", ")
        ));
    }
    let Some(Team::Nfl(t)) = Team::seat(w) else { return };
    let mut mine: Vec<(usize, f64)> = w.clubs[o]
        .roster
        .iter()
        .copied()
        .filter(|&i| bargain::movable(w, o, i) && !trade::moves(w, o, i).is_empty())
        .map(|i| (i, trades::asking(w, t, o, i)))
        .filter(|x| club::worth(w, x.1).is_some())
        .collect();
    mine.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    super::part(v, "Your club", l);
    let l: Vec<String> = mine
        .iter()
        .take(TARGETS)
        .map(|&(i, p)| {
            format!(
                "{}: the coach would have to give you {}; why you'd move him: {}",
                man(w, i),
                worth_words(w, p),
                trade::why_move(w, o, i).join(", ")
            )
        })
        .collect();
    super::part(v, "YOUR OWN players you'd trade away, and what the coach would have to give you for each", l);
    let mut his: Vec<(usize, f64)> = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&i| needs.contains(&w.people[i].player.position) && bargain::movable(w, t, i))
        .map(|i| (i, bargain::upgrade(w, o, i)))
        .filter(|x| x.1 > 0.0)
        .collect();
    his.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    // What he'd give: his own price for the man, never more than it takes to
    // beat the next club.
    let give = |i: usize| {
        let own = trades::player_price(w, o, i);
        trades::fetches(w, t, t, i).map_or(own, |x| x.min(own))
    };
    let l: Vec<String> = his
        .iter()
        .take(TARGETS)
        .map(|&(i, _)| format!("{}: you'd give the coach {} for him", man(w, i), worth_words(w, give(i))))
        .collect();
    super::part(
        v,
        "THE COACH'S players you'd like to get for your club (they play for him, never for you), best fit first, and what you'd give for each",
        l,
    );
}
