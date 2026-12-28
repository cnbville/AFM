//! Draft-night trades (gap read 12-22, gap 4; `world/pro/climb.rs`): a move
//! up costs the classic chart's gap, as in real trades, whatever chart the
//! club on the clock reads for itself.

use super::front_office::nfl_world;
use crate::same::Same;
use crate::world::World;
use crate::world::pro::climb::{self, Asset, Swap, bid_to, gap, package};
use crate::world::pro::scouts::Board;
use crate::world::pro::trades::{CLASSIC, chart_at};
use crate::world::recruiting::{self, DraftRun, draft_step};

const YEAR: i32 = 2026;

/// A pick as a club at a middling place sees it: a later draft's a round
/// later for each draft ahead.
fn pick(slot: Option<usize>, year: i32, round: u32) -> Asset {
    let at = slot.map_or((round as f64 - 0.5 + (year - YEAR) as f64) * 32.0, |s| s as f64 + 1.0);
    let price = chart_at(&CLASSIC, at);
    Asset { slot, future: (year, round), price, cost: price, worth: price }
}

/// The later picks of the club at pick 11 (index 10): its own slot in every
/// round, and its picks in the next two drafts.
fn eleventh() -> Vec<Asset> {
    let mut a: Vec<Asset> = (1..7).map(|r| pick(Some(10 + 32 * r), YEAR, 0)).collect();
    a.extend([1, 2].into_iter().flat_map(|y| (1..=7).map(move |r| pick(None, YEAR + y, r))));
    a
}

fn paid(a: &[Asset], p: &[usize]) -> f64 {
    p.iter().map(|&k| a[k].price).sum()
}

#[test]
fn the_first_pick_cannot_be_had_for_a_second() {
    let a = eleventh();
    // The gap's example: 11 to 1 for pick 43. It covers a quarter of it.
    assert!(a[0].slot == Some(42) && a[0].price < 0.3 * gap(0, 10));
    match package(&a, gap(0, 10)) {
        None => {}
        Some(p) => assert!(p.len() >= 4 && paid(&a, &p) >= 0.95 * gap(0, 10)),
    }
    // Up to 3, a real price: next year's first and more (San Francisco paid
    // two later firsts and a third to go from 12 to 3 in 2021).
    let p = package(&a, gap(2, 10)).expect("he can cover it");
    assert!(p.len() >= 2 && paid(&a, &p) >= 0.95 * gap(2, 10));
}

#[test]
fn a_deal_takes_this_drafts_picks_first() {
    let a = eleventh();
    // Three places up from 11: the third covers it, so nothing later goes.
    let near = package(&a, gap(7, 10)).unwrap();
    assert!(near.iter().all(|&k| a[k].slot.is_some()), "{:?}", near.iter().map(|&k| a[k].slot).collect::<Vec<_>>());
    // Up to 3 next year's first goes, and the year after's stays.
    let far = package(&a, gap(2, 10)).unwrap();
    assert!(far.iter().any(|&k| a[k].future.0 == YEAR + 1));
    assert!(far.iter().all(|&k| a[k].future.0 <= YEAR + 1));
}

#[test]
fn a_rival_lifts_the_price_and_never_past_the_top() {
    assert_eq!(bid_to(2.0, None), 1.0);
    let one = bid_to(2.0, Some(1.4));
    assert!(one > 1.0 && one < 1.4);
    assert!(bid_to(1.3, Some(3.0)) <= 1.3);
}

/// A made-up draft on the real clubs: every club once a round, and 300 men
/// whose grades fall as real boards' do, each club a little apart on each.
fn night(w: &World) -> DraftRun {
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(w, t, w.year)).collect();
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| !w.people[i].player.position.is_specialist()).collect();
    let mut boards = vec![Board::default(); w.clubs.len()];
    let mut pool = Vec::new();
    for (k, &i) in men.iter().take(300).enumerate() {
        let grade = 90.0 - 6.0 * (1.0 + k as f64).same_ln();
        pool.push((i, grade));
        for &t in &clubs {
            let own = crate::world::season::key_uniform(t as u64, k as u64) - 0.5;
            boards[t].grade.insert(i, grade + 9.0 * own);
        }
    }
    let board = (1..=7).flat_map(|r| clubs.iter().map(move |&t| (t, r))).collect();
    DraftRun { year: w.year, board, pool, boards, next: 1, ..Default::default() }
}

/// "pick 11, pick 43 and a 2027 round 1 pick" as the slots in it.
fn slots(what: &str) -> Vec<usize> {
    let words: Vec<&str> = what.split([' ', ',']).collect();
    words.windows(2).filter(|x| x[0] == "pick").filter_map(|x| x[1].parse::<usize>().ok()).map(|p| p - 1).collect()
}

#[test]
fn clubs_pay_the_chart_and_promise_a_pick_once() {
    let (mut w, you) = nfl_world();
    let mut run = night(&w);
    let start = run.board.clone();
    while draft_step(&mut w, &mut run, Some(you), None) {}
    assert!(run.swaps.len() >= 8, "{} trades", run.swaps.len());
    for (k, s) in run.swaps.iter().enumerate() {
        let (buyer, seller, slot) = (s.0, s.1, s.2 as usize - 1);
        assert!(buyer != you && seller != you, "your phone is yours");
        let gave = slots(&s.3);
        // At the seller's read of what waits (0.5 to 1.5 rounds a draft).
        let price: f64 = gave[1..].iter().map(|&q| chart_at(&CLASSIC, q as f64 + 1.0)).sum::<f64>()
            + run.given(k).map(|(y, r)| chart_at(&CLASSIC, climb::later_slot(&w, seller, y, r, run.year))).sum::<f64>();
        let share = price / gap(slot, gave[0]);
        assert!(share >= 0.94, "pick {} for {} is {share:.2} of the chart's gap", slot + 1, s.3);
    }
    let mut given: Vec<(usize, i32, u32)> = run.futures.iter().map(|&(k, y, r)| (run.swaps[k].0, y, r)).collect();
    let all = given.len();
    given.sort_unstable();
    given.dedup();
    assert_eq!(given.len(), all, "a later pick promised twice");
    // Every slot still belongs to somebody, one trade after another.
    let mut held = start;
    for s in &run.swaps {
        held[s.2 as usize - 1].0 = s.0;
        for q in slots(&s.3) {
            assert_eq!(held[q].0, s.0, "{} gave a pick it didn't hold", w.nfl[s.0].name);
            held[q].0 = s.1;
        }
    }
    assert_eq!(held, run.board);
}

#[test]
fn only_a_first_costs_a_pick_two_drafts_away() {
    let (w, _) = nfl_world();
    let run = night(&w);
    let last = |slot: usize| {
        let k = slot + 19;
        let a = climb::assets(&w, &run, run.board[k].0, run.board[slot].0, slot, k);
        a.iter().map(|x| x.future.0).max().unwrap()
    };
    // Up from 20 to 1 the first two drafts away is on the table; from 96 to
    // 77 it stays home (Green Bay paid it on the test world).
    assert_eq!(last(0), run.year + 2);
    assert_eq!(last(76), run.year + 1);
}

#[test]
fn every_pick_in_a_deal_changes_hands() {
    let (mut w, you) = nfl_world();
    let mut run = night(&w);
    let (seller, buyer) = (run.board[0].0, run.board[10].0);
    assert!(seller != buyer && buyer != you && seller != you);
    let year = run.year;
    let sw = Swap { buyer, seller, their_slot: 10, slots: vec![42, 74], futures: vec![(year + 1, 1), (year + 2, 2)] };
    let what = recruiting::apply_swap(&mut run, 1, &sw);
    assert_eq!(what, format!("pick 11, pick 43, pick 75, a {} round 1 pick and a {} round 2 pick", year + 1, year + 2));
    assert_eq!([0, 10, 42, 74].map(|q| run.board[q].0), [buyer, seller, seller, seller]);
    assert!(run.promised(buyer, year + 1, 1) && run.promised(buyer, year + 2, 2) && !run.promised(seller, year + 1, 1));
    // Kept in a save made mid-draft, and one from before opens.
    let v = serde_json::to_value(&run).unwrap();
    let back: DraftRun = serde_json::from_value(v.clone()).unwrap();
    assert!(back.promised(buyer, year + 2, 2));
    let mut old = v;
    old.as_object_mut().unwrap().remove("futures");
    old["swaps"][0][4] = serde_json::json!(3);
    let old: DraftRun = serde_json::from_value(old).unwrap();
    assert!(old.promised(buyer, year + 1, 3), "a save from before keeps its promise");
    run.pool.clear();
    recruiting::commit_picks(&mut w, &mut run);
    assert_eq!(w.market.picks.owner_of(year + 1, 1, buyer), seller);
    assert_eq!(w.market.picks.owner_of(year + 2, 2, buyer), seller);
}
