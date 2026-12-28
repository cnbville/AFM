//! The draft, live in your war room (topic 11): the AI clubs pick at the
//! pace you choose and the draft waits for your club's turn. On the clock
//! the phone rings (clubs below you offering to move up, priced on their
//! own charts), you can call a club above you, take a player from your
//! board, let the clock run out (the next club may jump in, as the Vikings
//! found in 2003) or hand the pick to your staff. After the last pick the
//! undrafted rush opens in the same room: your priority free agents get
//! your calls with the bonus and guarantee you set (topic 12).

use super::super::recruiting::{self, DraftRun};
use crate::same::Same;
use crate::world::World;
use crate::world::pro::climb::{self, Swap};
use crate::world::pro::scouts::Offer;

/// One line in the war room's feed.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Feed {
    pub pick: u32,
    pub round: u32,
    pub team: usize,
    /// The player taken (id), or None for a trade or a note.
    pub player: Option<u32>,
    pub text: String,
}

/// A club's offer for your pick while you're on the clock, or what a club
/// above you asks for its own.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct TradeOffer {
    pub from: usize,
    /// The slot that changes hands with the pick (index into the board):
    /// theirs when they come up, yours when you do.
    pub their_slot: usize,
    /// The buyer's later slots in this draft that come with it, and his
    /// picks in later drafts (draft year, round).
    pub slots: Vec<usize>,
    pub futures: Vec<(i32, u32)>,
    /// Who they want, as your staff guesses it.
    pub after: Option<u32>,
}

/// The draft while your war room is open.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct LiveDraft {
    pub run: DraftRun,
    pub team: usize,
    pub feed: Vec<Feed>,
    /// (The offers in a save made mid-draft before 2026-12-23 are dropped:
    /// the phones ring again.)
    #[serde(default, rename = "calls")]
    pub offers: Vec<TradeOffer>,
    /// Seconds used on your current pick (the real clock for the era runs
    /// in the room; the game counts what you've used when you act).
    pub used: u32,
    /// The rush is open: every pick is in.
    pub rush: bool,
    /// Your last pick, for the reveal: (pick, player id).
    pub revealed: Option<(u32, u32)>,
    /// The draft night under way (0 to 2: round 1, rounds 2 and 3, rounds
    /// 4 to 7).
    #[serde(default)]
    pub night: usize,
    /// The night's picks are in: the room waits for the next night while
    /// the clock runs on.
    #[serde(default)]
    pub waiting: bool,
}

/// Whether your war room holds the clock: open, on a night under way.
pub fn holds(w: &World) -> bool {
    w.scouting.live.as_ref().is_some_and(|l| !l.waiting) || crate::world::pro::cfl::holds(w)
}

/// The next night opens: the AI picks run to your turn again.
pub(crate) fn open_night(w: &mut World, k: usize) {
    if let Some(l) = w.scouting.live.as_mut() {
        l.night = l.night.max(k);
        l.waiting = false;
    }
    advance(w, Until::Yours);
}

/// When the next night opens, while the room waits.
pub fn next_night(w: &World) -> Option<crate::calendar::Moment> {
    let l = w.scouting.live.as_ref().filter(|l| l.waiting)?;
    w.dates.draft.get(l.night + 1).copied()
}

/// One pick on the record: pick, round, club, player id, name, position,
/// school, why.
pub type PickLine = (u32, u32, usize, u32, String, String, String, String);

/// The war room's last draft, kept for its page and the look-back.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct DraftRecord {
    pub year: i32,
    pub team: usize,
    /// Every pick: pick, round, club, player id, name, position, school, why.
    pub picks: Vec<PickLine>,
    pub trades: Vec<String>,
    /// The rush: player id, name, club, bonus, whether you'd called him.
    pub rush: Vec<(u32, String, usize, f64, bool)>,
}

/// The pick clock by era, minutes per round (real): 15 in round 1 and 10 in
/// round 2 until 2008; then 10, 7, 5 for rounds 3 to 6 and 4 in round 7;
/// round 1 down to 8 minutes from 2026. Rounds 3-7 had 5 minutes before
/// 2008 too (from memory: the 2008 change cut only rounds 1 and 2).
pub fn clock_minutes(year: i32, round: u32) -> u32 {
    match (year, round) {
        (..=2007, 1) => 15,
        (..=2007, 2) => 10,
        (..=2007, _) => 5,
        (2026.., 1) => 8,
        (_, 1) => 10,
        (_, 2) => 7,
        (_, 7) => 4,
        _ => 5,
    }
}

/// Opens the war room on draft day when you run an NFL club that drafts
/// this year. The AI picks run up to your first turn. Returns false (the
/// draft runs whole) without one: an assistant's club picks on its own.
pub(crate) fn start(w: &mut World, run: &mut DraftRun) -> bool {
    let Some(team) = super::readers::seat_front_office(w) else {
        return false;
    };
    // A club without a pick this year watches the draft on television.
    if !run.board.iter().any(|s| s.0 == team) {
        return false;
    }
    let live = LiveDraft {
        run: std::mem::take(run),
        team,
        feed: Vec::new(),
        offers: Vec::new(),
        used: 0,
        rush: false,
        revealed: None,
        night: 0,
        waiting: false,
    };
    w.scouting.live = Some(live);
    w.scouting.board.for_year(w.year);
    if let Some(l) = &w.scouting.live {
        let grades = grades(w, l);
        let public: std::collections::HashMap<u32, usize> =
            l.run.public_rank.iter().map(|(&i, &r)| (w.people[i].player.id, r)).collect();
        super::lookback::snapshot(w, &grades, &public);
    }
    let text =
        format!("The {} draft is on. Your war room is open: the picks run to your turn and wait for you.", w.year);
    let d = w.today;
    w.calendar.post(
        crate::calendar::Event::new(
            d,
            crate::calendar::Level::Nfl,
            crate::calendar::Kind::DraftPick,
            crate::calendar::Loudness::Huge,
            text,
        )
        .team(team)
        .decision()
        .rule("Your war room"),
    );
    advance(w, Until::Yours);
    true
}

/// How far the room runs on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Until {
    /// One pick.
    Next,
    /// To your club's turn.
    Yours,
    /// To the end of this round (stops at yours on the way).
    Round,
}

/// Whether your club is on the clock now.
pub fn on_clock(l: &LiveDraft) -> bool {
    !l.rush && !l.waiting && !l.run.done() && !night_over(l) && l.run.board[l.run.next as usize - 1].0 == l.team
}

/// After a pick: when the night's last pick is in, its picks go on the
/// books and the room waits for the next night.
fn close_night(w: &mut World, l: &mut LiveDraft) {
    if !l.rush && !l.waiting && night_over(l) {
        recruiting::commit_picks(w, &mut l.run);
        l.waiting = true;
        l.offers.clear();
    }
}

/// Whether the next pick belongs to a later night than the one under way.
fn night_over(l: &LiveDraft) -> bool {
    !l.run.done() && recruiting::night_of(l.run.board[l.run.next as usize - 1].1) > l.night
}

/// The AI picks until `until` or your turn. A club that trades into a pick
/// shows in the feed before its pick.
pub fn advance(w: &mut World, until: Until) {
    let Some(mut l) = w.scouting.live.take() else { return };
    let start_round = l.run.board.get(l.run.next as usize - 1).map_or(0, |s| s.1);
    loop {
        if l.run.done() {
            l.rush = true;
            break;
        }
        // The night's last pick is in: its picks go on the books, and the
        // room waits for the next night (the six-part day).
        if l.waiting {
            break;
        }
        if night_over(&l) {
            recruiting::commit_picks(w, &mut l.run);
            l.waiting = true;
            l.offers.clear();
            break;
        }
        if on_clock(&l) {
            if l.offers.is_empty() {
                l.offers = offers(w, &l);
            }
            break;
        }
        let round = l.run.board[l.run.next as usize - 1].1;
        if until == Until::Round && round != start_round {
            break;
        }
        let before = l.run.swaps.len();
        recruiting::draft_step(w, &mut l.run, Some(l.team), None);
        push_feed(w, &mut l, before);
        if until == Until::Next {
            if l.run.done() {
                l.rush = true;
            } else if night_over(&l) {
                recruiting::commit_picks(w, &mut l.run);
                l.waiting = true;
            } else if on_clock(&l) && l.offers.is_empty() {
                l.offers = offers(w, &l);
            }
            break;
        }
    }
    w.scouting.live = Some(l);
}

fn push_feed(w: &World, l: &mut LiveDraft, swaps_before: usize) {
    for s in &l.run.swaps[swaps_before..] {
        let round = l.run.board[s.2 as usize - 1].1;
        l.feed.push(Feed {
            pick: s.2,
            round,
            team: s.0,
            player: None,
            text: format!(
                "Trade: the {} move up to pick {} with the {}, giving {}.",
                w.nfl[s.0].name, s.2, w.nfl[s.1].name, s.3
            ),
        });
    }
    if let Some(&(i, pick, t, ref why)) = l.run.picked.last()
        && l.feed.last().is_none_or(|f| f.pick != pick || f.player.is_none())
    {
        let p = &w.people[i];
        let school = p.college.map_or("", |c| w.program_name(c));
        let short = why.split(';').next().unwrap_or("").to_string();
        l.feed.push(Feed {
            pick,
            round: l.run.board[pick as usize - 1].1,
            team: t,
            player: Some(p.player.id),
            text: format!("The {} take {}, {}, {school}: {short}.", w.nfl[t].name, p.name, p.player.position),
        });
    }
}

/// Your pick: a player from the pool, by id.
pub fn pick(w: &mut World, id: u32) -> Result<(), String> {
    let mut l = w.scouting.live.take().ok_or("The draft isn't live.")?;
    if !on_clock(&l) {
        w.scouting.live = Some(l);
        return Err("You're not on the clock.".into());
    }
    let Some(i) = l.run.pool.iter().map(|x| x.0).find(|&i| w.people[i].player.id == id) else {
        w.scouting.live = Some(l);
        return Err("He's no longer on the board.".into());
    };
    let pk = l.run.next;
    recruiting::draft_step(w, &mut l.run, Some(l.team), Some(i));
    if super::predraft::refuses(w, id, l.team) {
        refused(w, &mut l, i, pk);
    }
    let n = l.run.swaps.len();
    push_feed(w, &mut l, n);
    l.revealed = Some((pk, id));
    l.offers.clear();
    l.used = 0;
    if l.run.done() {
        l.rush = true;
    }
    close_night(w, &mut l);
    w.scouting.live = Some(l);
    Ok(())
}

/// You took a man whose camp said he won't play for you (the hunt's risk,
/// SK67): he won't sign, so his rights go to the club further down the
/// order that wants him most, for its next pick and its next first, as the
/// Chargers traded Eli Manning to the Giants on draft day (2004) and the
/// Colts John Elway to Denver (1983). With no taker he stays yours.
fn refused(w: &mut World, l: &mut LiveDraft, i: usize, pk: u32) {
    let id = w.people[i].player.id;
    let from = l.run.next as usize - 1;
    let mut best: Option<(f64, usize)> = None;
    for s in from..l.run.board.len().min(from + 32) {
        let t = l.run.board[s].0;
        if t == l.team || super::predraft::refuses(w, id, t) {
            continue;
        }
        let g = l.run.boards.get(t).and_then(|b| b.grade.get(&i).copied());
        if let Some(v) = g
            && best.is_none_or(|b| v > b.0)
        {
            best = Some((v, s));
        }
    }
    let Some((_, s)) = best else { return };
    let buyer = l.run.board[s].0;
    l.run.board[s].0 = l.team;
    let pos = w.people[i].player.position.index();
    if let Some(m) = w.nfl[l.team].depth[pos].pop() {
        w.nfl[buyer].depth[pos].push(m);
    }
    let (you, them, name) = (w.nfl[l.team].name, w.nfl[buyer].name, w.people[i].name.clone());
    if let Some(last) = l.run.picked.last_mut().filter(|x| x.0 == i) {
        last.2 = buyer;
        last.3 = format!(
            "he refused to play for the {you}, who took him and traded his rights to the {them} for pick {} and a {} first",
            s + 1,
            l.run.year + 1
        );
    }
    l.run.futures.push((l.run.swaps.len(), l.run.year + 1, 1));
    l.run.swaps.push((buyer, l.team, pk, format!("pick {} for {name}'s rights", s + 1), None));
}

/// Your staff's pick: the man at the top of what's left on your board when
/// you moved him up there yourself (your word), otherwise the man your front
/// office values most at this pick, as every other club's draft room reads
/// him: its board, with a man you moved graded at the place you gave him, his position's worth
/// and your needs at this pick (`recruiting::draft_value`), so it drafts a
/// backup quarterback over a starter's job only as a club would, never by
/// grade alone.
pub fn staff_choice(w: &World, l: &LiveDraft) -> Option<u32> {
    let pick = l.run.next;
    let board = &w.scouting.board;
    let grades = grades(w, l);
    // How far your places are over (or under) your staff's grades.
    let over = super::board::over(w, &grades);
    let value = |i: usize| {
        let id = w.people[i].player.id;
        if board.is_dnd(id) {
            return None;
        }
        recruiting::draft_value(w, &l.run, l.team, i, pick).map(|v| {
            let over = over.get(&id).copied().unwrap_or(0.0);
            (id, v.0 + over, over)
        })
    };
    let left: std::collections::HashMap<u32, usize> =
        l.run.pool.iter().map(|&(i, _)| (w.people[i].player.id, i)).collect();
    if !board.moved.is_empty() {
        let top = super::board::ordered(w, &grades).into_iter().find_map(|id| value(left[&id]));
        if let Some((id, _, over)) = top
            && over > 0.0
        {
            return Some(id);
        }
    }
    recruiting::candidates(&l.run, l.team)
        .into_iter()
        .map(|k| l.run.pool[k].0)
        .chain(board.moved.iter().filter_map(|x| left.get(&x.0).copied()))
        .filter_map(value)
        .max_by(|a, b| a.1.same_cmp(&b.1).then(b.0.cmp(&a.0)))
        .or_else(|| l.run.pool.iter().find_map(|&(i, _)| value(i)))
        .map(|x| x.0)
}

/// Your club's grade of every player left (player id to the aligned grade).
pub fn grades(w: &World, l: &LiveDraft) -> std::collections::HashMap<u32, f64> {
    let b = l.run.boards.get(l.team);
    l.run
        .pool
        .iter()
        .map(|&(i, public)| {
            let g = b.and_then(|b| b.grade.get(&i).copied()).unwrap_or(public);
            (w.people[i].player.id, g)
        })
        .collect()
}

/// Your club's grade of every player taken so far.
pub fn taken_grades(w: &World, l: &LiveDraft) -> Vec<(u32, f64)> {
    let Some(b) = l.run.boards.get(l.team) else { return Vec::new() };
    l.run.picked.iter().filter_map(|x| b.grade.get(&x.0).map(|&g| (w.people[x.0].player.id, g))).collect()
}

/// The clock ran out: the next club may pick first, and you stay on the
/// clock for the pick after (real: the Vikings in 2003, the Ravens and the
/// Chiefs in 2003 and 2011).
pub fn timeout(w: &mut World) -> Result<(), String> {
    let mut l = w.scouting.live.take().ok_or("The draft isn't live.")?;
    let slot = l.run.next as usize - 1;
    if !on_clock(&l) || slot + 1 >= l.run.board.len() || l.run.board[slot + 1].1 != l.run.board[slot].1 {
        // Nobody behind you in the round: the pick is made for you.
        w.scouting.live = Some(l);
        return auto_pick(w);
    }
    let other = l.run.board[slot + 1].0;
    l.run.board.swap(slot, slot + 1);
    l.feed.push(Feed {
        pick: slot as u32 + 1,
        round: l.run.board[slot].1,
        team: l.team,
        player: None,
        text: format!(
            "Time ran out on the {}. The {} jump in and turn in their card.",
            w.nfl[l.team].name, w.nfl[other].name
        ),
    });
    let before = l.run.swaps.len();
    recruiting::draft_step(w, &mut l.run, Some(l.team), None);
    push_feed(w, &mut l, before);
    l.offers.clear();
    l.used = 0;
    if !l.run.done() && on_clock(&l) {
        l.offers = offers(w, &l);
    }
    w.scouting.live = Some(l);
    Ok(())
}

/// Hands this pick to your staff.
pub fn auto_pick(w: &mut World) -> Result<(), String> {
    let l = w.scouting.live.as_ref().ok_or("The draft isn't live.")?;
    if !on_clock(l) {
        return Err("You're not on the clock.".into());
    }
    match staff_choice(w, l) {
        Some(id) => pick(w, id),
        None => {
            let mut l = w.scouting.live.take().unwrap();
            let before = l.run.swaps.len();
            recruiting::draft_step(w, &mut l.run, None, None);
            push_feed(w, &mut l, before);
            if l.run.done() {
                l.rush = true;
            }
            close_night(w, &mut l);
            w.scouting.live = Some(l);
            Ok(())
        }
    }
}

/// The offers that ring while you're on the clock, never more than three at
/// once: the clubs that would pay most to come up for the man they want
/// (`climb::offers`, the price AI clubs pay each other).
fn offers(w: &World, l: &LiveDraft) -> Vec<TradeOffer> {
    climb::offers(w, &l.run, l.run.next as usize - 1)
        .into_iter()
        .map(|(s, after)| TradeOffer { after: Some(w.people[after].player.id), ..TradeOffer::of(s.buyer, s) })
        .collect()
}

impl TradeOffer {
    fn of(from: usize, s: Swap) -> TradeOffer {
        TradeOffer { from, their_slot: s.their_slot, slots: s.slots, futures: s.futures, after: None }
    }
    fn swap(&self, buyer: usize, seller: usize) -> Swap {
        Swap { buyer, seller, their_slot: self.their_slot, slots: self.slots.clone(), futures: self.futures.clone() }
    }
}

/// You take an offer: you move down to their slot (and get what they add);
/// the room runs on to your new turn.
pub fn accept(w: &mut World, k: usize) -> Result<(), String> {
    let mut l = w.scouting.live.take().ok_or("The draft isn't live.")?;
    let Some(o) = l.offers.get(k).cloned() else {
        w.scouting.live = Some(l);
        return Err("That offer is gone.".into());
    };
    let pick = l.run.next;
    let sw = o.swap(o.from, l.team);
    let before = l.run.swaps.len();
    recruiting::apply_swap(&mut l.run, pick, &sw);
    push_feed(w, &mut l, before);
    l.offers.clear();
    l.used = 0;
    w.scouting.live = Some(l);
    Ok(())
}

/// What a club above you wants to give you its pick (you call it): your next
/// pick plus what the move is worth to it, and past any club bidding against
/// you (`climb::quote`), or None if you have nothing to cover it.
pub fn quote(w: &World, l: &LiveDraft, their_slot: usize) -> Option<TradeOffer> {
    if their_slot + 1 < l.run.next as usize || their_slot >= l.run.board.len() {
        return None;
    }
    climb::quote(w, &l.run, l.team, their_slot).map(|s| TradeOffer::of(s.seller, s))
}

/// You trade up to `their_slot` on the quote: your next pick and what was
/// added go to them, and their pick comes to you (taken when it comes up).
pub fn trade_up(w: &mut World, their_slot: usize) -> Result<(), String> {
    let mut l = w.scouting.live.take().ok_or("The draft isn't live.")?;
    let Some(q) = quote(w, &l, their_slot) else {
        w.scouting.live = Some(l);
        return Err("They won't move down for what you have.".into());
    };
    let seller = q.from;
    let what = recruiting::apply_swap(&mut l.run, their_slot as u32 + 1, &q.swap(l.team, seller));
    l.feed.push(Feed {
        pick: their_slot as u32 + 1,
        round: l.run.board[their_slot].1,
        team: l.team,
        player: None,
        text: format!(
            "Trade: the {} move up to pick {} with the {}, giving {what}.",
            w.nfl[l.team].name,
            their_slot + 1,
            w.nfl[seller].name
        ),
    });
    l.offers.clear();
    w.scouting.live = Some(l);
    Ok(())
}

/// The undrafted rush (topic 12): your calls go out with the terms on your
/// priority free agent list (cut to your bonus pool), every club calls at
/// once, each player takes his best path, and the draft closes.
pub fn rush(w: &mut World) -> Result<DraftRecord, String> {
    let mut l = w.scouting.live.take().ok_or("The draft isn't live.")?;
    if !l.rush {
        // Anything left is picked by your staff first, every night left.
        l.night = 2;
        l.waiting = false;
        w.scouting.live = Some(l);
        while w.scouting.live.as_ref().is_some_and(|l| !l.rush) {
            advance(w, Until::Yours);
            if w.scouting.live.as_ref().is_some_and(on_clock) {
                auto_pick(w)?;
            }
        }
        l = w.scouting.live.take().ok_or("The draft isn't live.")?;
    }
    let team = l.team;
    let pool_cap = crate::world::pro::scouts::udfa_pool(l.run.year);
    let mut spent = 0.0;
    let mut mine: Vec<(usize, Offer)> = Vec::new();
    let left: std::collections::HashMap<u32, usize> =
        l.run.pool.iter().map(|x| (w.people[x.0].player.id, x.0)).collect();
    let mut pfa = w.scouting.board.pfa.clone();
    if pfa.is_empty() {
        pfa = default_pfa(w, &l);
    }
    // Sandbox mode's money switch: your bonuses go past the pool.
    let free = w.sandbox(crate::world::sandbox::Switch::Money);
    for (id, bonus, gtd) in pfa {
        let Some(&i) = left.get(&id) else { continue };
        let b = if free { bonus as f64 } else { (bonus as f64).min((pool_cap - spent).max(0.0)) };
        spent += b;
        mine.push((i, Offer { team, bonus: b, guarantee: gtd as f64 }));
    }
    let called: std::collections::HashSet<usize> = mine.iter().map(|x| x.0).collect();
    let year = l.run.year;
    let picks: Vec<PickLine> = l
        .run
        .picked
        .iter()
        .map(|&(i, pk, t, ref why)| {
            let p = &w.people[i];
            (
                pk,
                l.run.board[pk as usize - 1].1,
                t,
                p.player.id,
                p.name.clone(),
                p.player.position.to_string(),
                p.college.map_or(String::new(), |c| w.program_name(c).to_string()),
                why.clone(),
            )
        })
        .collect();
    let trades: Vec<String> = l.feed.iter().filter(|f| f.player.is_none()).map(|f| f.text.clone()).collect();
    let signed = recruiting::draft_end(w, l.run, Some((team, mine)));
    let rush = signed
        .iter()
        .map(|&(i, o)| (w.people[i].player.id, w.people[i].name.clone(), o.team, o.bonus, called.contains(&i)))
        .collect();
    let rec = DraftRecord { year, team, picks, trades, rush };
    w.scouting.last_draft = Some(rec.clone());
    Ok(rec)
}

/// Your scouts' priority free agents when you set none: the best players
/// left on your board, a few more than you have room for, the bonus pool
/// split toward the top.
pub fn default_pfa(w: &World, l: &LiveDraft) -> Vec<(u32, u32, u32)> {
    let grades = grades(w, l);
    let order = super::board::ordered(w, &grades);
    let room = w.rules.nfl_offseason as usize;
    // The picks on the books are on the roster already.
    let have = w.clubs.get(l.team).map_or(0, |c| c.roster.len())
        + l.run.picked.iter().filter(|x| x.2 == l.team && x.1 > l.run.committed).count();
    let n = room.saturating_sub(have).clamp(4, 20);
    let pool = crate::world::pro::scouts::udfa_pool(l.run.year);
    let min_pay = crate::world::pro::money::minimum(l.run.year, 0);
    let ids: Vec<u32> = order.into_iter().filter(|id| !w.scouting.board.is_dnd(*id)).take(n).collect();
    let k = ids.len();
    let total: f64 = (0..k).map(|j| ((k - j) as f64).same_powi(2)).sum::<f64>().max(1.0);
    ids.into_iter()
        .enumerate()
        .map(|(j, id)| {
            let bonus = pool * ((k - j) as f64).same_powi(2) / total;
            let gtd = match j {
                0 => 0.5,
                1 => 0.3,
                2 => 0.15,
                _ => 0.0,
            } * min_pay;
            (id, bonus.round() as u32, gtd.round() as u32)
        })
        .collect()
}

/// The war room closes on its own (a day played from the debug tools):
/// your staff makes the night's picks left, and after the last night the
/// rush runs on your list.
pub(crate) fn finish(w: &mut World) {
    // A CFL draft with your club's room open (SK77): your staff picks.
    crate::world::pro::cfl::finish(w);
    // The night under way: your staff makes its picks left. After the last
    // night the rush runs on your list.
    while let Some(l) = w.scouting.live.as_ref() {
        if l.waiting {
            return;
        }
        if l.rush {
            let _ = rush(w);
            return;
        }
        if on_clock(l) {
            if auto_pick(w).is_err() {
                let _ = rush(w);
                return;
            }
        } else {
            advance(w, Until::Yours);
        }
    }
}
