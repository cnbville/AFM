//! Section 5 topic 6: trades, and the draft picks they move. Each GM prices
//! picks on his own chart (the classic Jimmy Johnson chart or a flatter
//! surplus-value chart), future picks discounted by his urgency; a player
//! is worth his value to the team over his remaining years minus what he
//! costs. Real rules: trades from the new league year to the deadline
//! (the Tuesday after week 9 in 2026), picks up to three drafts ahead
//! (compensatory picks tradable since 2017), no salary retention (the
//! remaining signing bonus accelerates onto the trading team's cap), a
//! physical can void a deal. Also the compensatory picks (topic 5 question
//! 4). Sizes are Claude's, proposed, not confirmed.

use super::market::{consensus, post};
use super::office::Mode;
use super::{cap_room, money};
use crate::calendar::{Date, Kind, Loudness};
use crate::league::depth_slots;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::season::key_uniform;
use std::collections::HashMap;

/// A compensatory pick (end of rounds 3-7).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct CompPick {
    pub year: i32,
    pub team: usize,
    pub owner: usize,
    pub round: u32,
    /// The value of the free agent it replaces, for the order in the round.
    pub value: f64,
    /// Free agency, supplemental (fewer than 32 earned), or the Rooney rule.
    pub kind: CompKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CompKind {
    FreeAgency,
    Supplemental,
    Diversity,
}

/// A trade on the books.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Trade {
    pub date: Date,
    pub buyer: usize,
    pub seller: usize,
    /// The player's id (a person's place moves when the world is compacted).
    pub player: u32,
    /// (draft year, round, original team) from buyer to seller.
    pub picks: Vec<(i32, u32, usize)>,
    /// The seller's later pick that went to the buyer with him.
    #[serde(default)]
    pub change: Option<(i32, u32, usize)>,
    pub text: String,
    /// The day the clubs shook hands, for a trade that waited for the new
    /// league year (`handshake`).
    #[serde(default)]
    pub agreed: Option<Date>,
    /// The seller's picks to the buyer besides `change`. `player` always
    /// goes from seller to buyer, `picks` from buyer to seller.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub got: Vec<(i32, u32, usize)>,
    /// Every other man in the trade and the club he went to. A record from
    /// before 2027-01-02 lists none (`journey` reads them off its text).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub men: Vec<(u32, usize)>,
}

/// Who owns each pick and which compensatory picks exist.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PickBook {
    /// (draft year, round, original team) → owner, for traded picks.
    pub owner: HashMap<(i32, u32, usize), usize>,
    pub comp: Vec<CompPick>,
    pub trades: Vec<Trade>,
    /// Qualifying free agents who changed teams: (league year, person,
    /// old team, new team, money a year).
    pub cfa: Vec<(i32, usize, usize, usize, f64)>,
    /// Minority coaches hired away as head coaches: (year, old team, offseasons there).
    pub diversity: Vec<(i32, usize, u32)>,
    /// Picks given up for a supplemental draft choice or by a ruling of the
    /// league office: (draft year, round, original team).
    #[serde(default)]
    pub forfeited: Vec<(i32, u32, usize)>,
    /// Each draft's board as it opened: (draft year, every slot's round and
    /// original club, by pick), so a traded pick can be followed to the man
    /// taken with it. Drafts held before 2027-01-02 have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<(i32, Vec<(u8, u8)>)>,
}

/// Who owns a forfeited pick: nobody, so nobody can trade it, spend it or
/// give it up again.
pub const NOBODY: usize = usize::MAX;

impl PickBook {
    /// Keeps a draft's slots as it opens.
    pub(crate) fn set_order(&mut self, year: i32, slots: Vec<(u8, u8)>) {
        self.order.retain(|o| o.0 != year);
        self.order.push((year, slots));
    }

    /// The pick number of `orig`'s slot in a round of a draft on record.
    pub(crate) fn number(&self, year: i32, round: u32, orig: usize) -> Option<u32> {
        let slots = &self.order.iter().find(|o| o.0 == year)?.1;
        let k = slots.iter().position(|&(r, o)| u32::from(r) == round && usize::from(o) == orig)?;
        Some(k as u32 + 1)
    }

    /// The (round, original club) of pick `pick` of a draft on record.
    pub(crate) fn slot(&self, year: i32, pick: u32) -> Option<(u32, usize)> {
        let slots = &self.order.iter().find(|o| o.0 == year)?.1;
        let s = slots.get((pick as usize).checked_sub(1)?)?;
        Some((u32::from(s.0), usize::from(s.1)))
    }

    /// The club that holds a pick, `NOBODY` once it is forfeited.
    pub fn owner_of(&self, year: i32, round: u32, orig: usize) -> usize {
        if self.forfeited.contains(&(year, round, orig)) {
            return NOBODY;
        }
        self.owner.get(&(year, round, orig)).copied().unwrap_or(orig)
    }
}

/// A club gives up a pick in a round of a coming draft (a supplemental
/// draft choice, a ruling of the league office): one it holds in that round,
/// its own first. Nothing when it holds none.
pub(crate) fn forfeit_pick(w: &mut World, team: usize, year: i32, round: u32) {
    let teams = super::super::franchise::active_teams_in(w, year);
    let holds = |&o: &usize| w.market.picks.owner_of(year, round, o) == team;
    if let Some(orig) = Some(team).filter(holds).or_else(|| teams.iter().copied().find(holds)) {
        w.market.picks.forfeited.push((year, round, orig));
    }
}

/// A forfeited pick given back (an appeal): the last one a club gave up in
/// that round. Whether there was one.
pub(crate) fn restore_pick(w: &mut World, team: usize, year: i32, round: u32) -> bool {
    let b = &mut w.market.picks;
    let held = |o: usize| b.owner.get(&(year, round, o)).copied().unwrap_or(o) == team;
    let Some(k) = b.forfeited.iter().rposition(|f| f.0 == year && f.1 == round && held(f.2)) else { return false };
    b.forfeited.remove(k);
    true
}

/// Hands over a pick (an offer sheet's compensation, a trade).
pub(crate) fn give_pick(w: &mut World, from: usize, to: usize, year: i32, round: u32) -> Option<usize> {
    // The giver's own pick in that round if he still has it, else one he
    // holds from another team.
    let teams = w.nfl.len();
    let orig = if w.market.picks.owner_of(year, round, from) == from {
        Some(from)
    } else {
        (0..teams).find(|&o| w.market.picks.owner_of(year, round, o) == from)
    };
    if let Some(o) = orig {
        w.market.picks.owner.insert((year, round, o), to);
    }
    orig
}

/// The draft board with owners: each (original team, round) slot handed to
/// the pick's owner, and this year's compensatory picks in place of the
/// keyed ones once free agency has awarded any.
/// Returns each slot's original club, in the board's order.
pub(crate) fn board_owners(w: &World, year: i32, board: &mut Vec<(usize, u32)>, base: &[usize]) -> Vec<usize> {
    let mut origs: Vec<usize> = board.iter().map(|s| s.0).collect();
    let comp: Vec<&CompPick> = w.market.picks.comp.iter().filter(|c| c.year == year).collect();
    if !comp.is_empty() {
        let mut full: Vec<(usize, u32)> = Vec::new();
        let mut first: Vec<usize> = Vec::new();
        let rounds = super::super::franchise::draft_rounds(year);
        let new = super::super::franchise::first_draft_in(w, year);
        for round in 1..=rounds {
            for t in super::super::franchise::round_order(year, round, base, &new) {
                full.push((t, round));
                first.push(t);
            }
            let mut extra: Vec<&&CompPick> = comp.iter().filter(|c| c.round == round).collect();
            extra.sort_by(|a, b| {
                (a.kind == CompKind::Diversity).cmp(&(b.kind == CompKind::Diversity)).then(b.value.same_cmp(&a.value))
            });
            for c in extra {
                full.push((c.owner, round | COMP));
                first.push(c.team);
            }
        }
        let scale = w.options.scale;
        let keep: Vec<usize> = if scale >= 1.0 {
            (0..full.len()).collect()
        } else {
            let n = ((full.len() as f64 * scale).round() as usize).max(1);
            (0..n).map(|i| ((i as f64 / scale) as usize).min(full.len() - 1)).collect()
        };
        *board = keep.iter().map(|&k| full[k]).collect();
        origs = keep.iter().map(|&k| first[k]).collect();
    }
    // A forfeited pick is gone from the board.
    let lost: Vec<(u32, usize)> = w.market.picks.forfeited.iter().filter(|f| f.0 == year).map(|f| (f.1, f.2)).collect();
    if !lost.is_empty() {
        let stays = |s: &(usize, u32)| s.1 & COMP != 0 || !lost.contains(&(s.1, s.0));
        let mut k = 0;
        origs.retain(|_| {
            let keep = stays(&board[k]);
            k += 1;
            keep
        });
        board.retain(stays);
    }
    for slot in board.iter_mut() {
        if slot.1 & COMP != 0 {
            slot.1 &= !COMP;
            continue;
        }
        slot.0 = w.market.picks.owner_of(year, slot.1, slot.0);
    }
    origs
}

/// Marks a compensatory slot while the board is built (owners are already set).
const COMP: u32 = 1 << 16;

// --- Charts ---------------------------------------------------------------------------------------------

/// The classic chart (Jimmy Johnson's, as teams used it from the 1990s):
/// pick 1 3,000 points, the end of round one about 590, round seven a few.
pub(crate) const CLASSIC: [(f64, f64); 23] = [
    (1.0, 3000.0),
    (2.0, 2600.0),
    (3.0, 2200.0),
    (4.0, 1800.0),
    (5.0, 1700.0),
    (8.0, 1400.0),
    (10.0, 1300.0),
    (16.0, 1000.0),
    (20.0, 850.0),
    (24.0, 740.0),
    (32.0, 590.0),
    (40.0, 500.0),
    (48.0, 420.0),
    (64.0, 270.0),
    (80.0, 190.0),
    (96.0, 116.0),
    (112.0, 76.0),
    (128.0, 42.0),
    (160.0, 27.0),
    (192.0, 14.0),
    (224.0, 2.0),
    (260.0, 1.0),
    (400.0, 0.5),
];

/// A flatter surplus-value chart (shaped after the public surplus charts:
/// the first pick about twice the 32nd), as they publish it, with 3,000 for
/// the first pick. A GM's points for a pick are `chart`.
const SURPLUS: [(f64, f64); 14] = [
    (1.0, 3000.0),
    (5.0, 2300.0),
    (10.0, 1900.0),
    (16.0, 1650.0),
    (32.0, 1400.0),
    (48.0, 1150.0),
    (64.0, 980.0),
    (96.0, 700.0),
    (128.0, 500.0),
    (160.0, 380.0),
    (192.0, 280.0),
    (224.0, 200.0),
    (260.0, 150.0),
    (400.0, 60.0),
];

/// How the flat chart's points read in the classic chart's: a whole draft's
/// 224 picks come to 61,085 points on the classic chart and 173,590 on the
/// flat one, and a draft is worth the same to its club whichever chart its
/// GM uses. The charts disagree about which picks carry the worth, never
/// about how much a point is, because players are priced in the same points
/// (`deal_price`: 10,000 for a cap-year). A late first is 590 on the
/// classic chart and 493 on the flat one, a mid third 190 and 296, a mid
/// seventh 6 and 81.
///
/// Before, both charts gave the first pick 3,000 points, so a point bought
/// about a third as much pick on the flat one: two GMs in three in 2026
/// sold a man worth 400 points for a fifth, and what they bid with bought
/// a classic-chart GM nothing. A 96-rated defensive tackle went for a
/// seventh. Proposed, not confirmed.
pub(crate) const FLAT_POINT: f64 = 61_085.0 / 173_590.0;

/// A pick's points on a GM's own chart, in the one currency players and
/// picks are both priced in (`on_chart` for a man's price).
pub fn chart(classic: bool, pick: f64) -> f64 {
    if classic { chart_at(&CLASSIC, pick) } else { FLAT_POINT * flat(pick) }
}

/// A man's price in picks (classic-chart points, `player_price`) on a GM's
/// own chart: what that chart gives the one pick that costs as much. A
/// sixth, 20 points, is 116 to a GM on the flat chart, and so is a man who
/// goes for a sixth. A price under nothing (a deal a club pays to be rid of)
/// reads the same way.
///
/// Two clubs' prices for a man are compared in picks. One club's price for
/// him is read on its own chart when it stands beside that club's picks
/// (`player_points`), and so the charts only disagree about how many small
/// picks make a big one.
///
/// Before, a man was worth the same points on both charts. On the flat one
/// even a late seventh is 80, so its GMs, two in three, never bought an
/// ordinary man, and the others bid a fourth for him.
pub fn on_chart(classic: bool, price: f64) -> f64 {
    if classic {
        return price;
    }
    (FLAT_POINT * across(&CLASSIC, &SURPLUS, price.abs())).same_copysign(price)
}

/// A GM's points on his own chart back in picks (`on_chart` the other way
/// round): 116 on the flat chart is a sixth, 20.
pub fn off_chart(classic: bool, points: f64) -> f64 {
    if classic {
        return points;
    }
    across(&SURPLUS, &CLASSIC, points.abs() / FLAT_POINT).same_copysign(points)
}

/// What table `to` gives the pick that table `from` gives `value`; past
/// either end it moves in step with that end.
fn across(from: &[(f64, f64)], to: &[(f64, f64)], value: f64) -> f64 {
    let (most, least) = (from[0].1, from[from.len() - 1].1);
    if value >= most {
        return value / most * to[0].1;
    }
    if value <= least {
        return value / least * to[to.len() - 1].1;
    }
    let k = from.iter().position(|x| x.1 <= value).unwrap_or(1).max(1);
    let ((a, va), (b, vb)) = (from[k - 1], from[k]);
    chart_at(to, a + (va - value) / (va - vb) * (b - a))
}

/// A man's price in picks as club `t` reads it (`on_chart`).
pub(crate) fn read_by(w: &World, t: usize, price: f64) -> f64 {
    on_chart(w.clubs[t].office.gm.classic_chart, price)
}

/// Club `t`'s points on its own chart back in picks (`off_chart`).
pub(crate) fn in_picks(w: &World, t: usize, points: f64) -> f64 {
    off_chart(w.clubs[t].office.gm.classic_chart, points)
}

/// The flat chart as published, the first pick at 3,000 (draft night's mix
/// of the two charts, `climb::Lens`).
pub(crate) fn flat(pick: f64) -> f64 {
    chart_at(&SURPLUS, pick)
}

pub(crate) fn chart_at(table: &[(f64, f64)], pick: f64) -> f64 {
    let p = pick.max(1.0);
    for k in 1..table.len() {
        let (a, va) = table[k - 1];
        let (b, vb) = table[k];
        if p <= b {
            let f = (p - a) / (b - a);
            return va + f * (vb - va);
        }
    }
    table.last().unwrap().1
}

/// A pick's value on a GM's chart: this year's picks at their slot (the
/// order is set once the season ends), later years at mid-round, and a
/// pick past the next draft priced later still, by how long its GM can
/// wait (`rounds_a_draft`).
pub(crate) fn pick_value(w: &World, t: usize, year: i32, round: u32, orig: usize) -> f64 {
    let teams = super::super::franchise::active_teams_in(w, w.year).len().max(1) as f64;
    let o = &w.clubs[t].office;
    let slot = if year == w.year && w.today < w.dates.draft[0].date {
        super::super::nfl_year::draft_order(w)
            .and_then(|order| order.iter().position(|&x| x == orig))
            .map_or(teams / 2.0, |k| k as f64 + 1.0)
    } else {
        teams / 2.0
    };
    let ahead = (year - w.year - if w.today < w.dates.draft[0].date { 0 } else { 1 }).max(0) as f64;
    let pick = (round - 1) as f64 * teams + slot + ahead * rounds_a_draft(o) * teams;
    chart(o.gm.classic_chart, pick)
}

/// A pick as the whole league prices it: the middle of its round on the
/// classic chart, a round later for each draft past the next
/// (`rounds_a_draft` at a club in between).
fn league_pick(w: &World, year: i32, round: u32) -> f64 {
    let next = if w.today < w.dates.draft[0].date { w.year } else { w.year + 1 };
    chart(true, (round as i32 - 1 + (year - next).max(0)) as f64 * 32.0 + 16.0)
}

/// How many rounds later a GM prices a pick for each draft past the next
/// (gap read 12-22, gap 3): real clubs price next year's pick about a
/// round later ("a future second is a third"). On draft night a club took
/// 0.40 of a mid-round pick's classic-chart points for next year's same
/// round (the median of 103 pick-for-pick trades, 2010-2025, quartiles
/// 0.26 to 0.49; nflverse `trades.csv`), and the same slot a round later
/// is 0.42 on that chart (a mid first 1,000 to 420, a mid second 420 to
/// 190). A contender wants now (a quarter round more), a rebuilding club
/// can wait (a quarter round less), and a GM whose owner's trust is fading
/// may not be there to use it (up to a quarter round more; a secure one a
/// quarter less): 0.5 to 1.5 rounds, 0.59 to 0.27 of a mid first.
///
/// Before, each club kept 70%, 82% or 92% a year by its plan, so a
/// contender paid with the farthest picks, which cost it least and were
/// worth nearly full to a rebuilding seller: half the picks paid for
/// players went two drafts past the next (real 7%). The sizes are
/// proposed, not confirmed.
pub(crate) fn rounds_a_draft(o: &super::office::Office) -> f64 {
    let plan = match o.mode {
        Mode::Contend => 0.25,
        Mode::Middle => 0.0,
        Mode::Rebuild => -0.25,
    };
    1.0 + plan + 0.5 * clamp(0.5 - o.owner.trust, -0.5, 0.5)
}

/// What a man is worth to a club in trade, in points on its GM's own chart,
/// to be set against its picks (`player_price` read by `on_chart`).
pub(crate) fn player_points(w: &World, t: usize, i: usize) -> f64 {
    read_by(w, t, player_price(w, t, i))
}

/// What a man is worth to a club in trade, in picks: classic-chart points,
/// so 20 is a sixth whichever chart its GM uses (topic 6 question 2,
/// "delicate"). His years on his deal, each for what it gives the club over
/// what it pays him (`deal_price`), at the club's own price for him and
/// less what its doctors read in his record.
///
/// For a man the league hasn't seen play, his draft slot stands in for
/// most of that (`price`).
///
/// A club trading for another club's man pays little for what it alone sees
/// in him (`OWN_READ`): of 31 clubs' reads the highest is the likeliest to
/// be wrong, and the club that holds it is the one that would win him.
pub fn player_price(w: &World, t: usize, i: usize) -> f64 {
    let own = price(w, t, i);
    let club = w.people[i].pro.as_ref().and_then(|c| c.team);
    let Some(club) = club.filter(|&c| c != t && own > 0.0) else { return own };
    held_down(w, t, own, league_price(w, club, i))
}

/// What club `t` pays for a man it makes `own` and the league `league`, in
/// picks (`OWN_READ`).
fn held_down(w: &World, t: usize, own: f64, league: f64) -> f64 {
    let trust = OWN_READ * clamp(w.clubs[t].office.gm.overconfidence, 0.0, 1.0);
    if own <= league { own } else { league + trust * (own - league) }
}

/// How much of its own read above the league's a club pays for in a trade,
/// at a GM with full trust in his own grades (`Gm::overconfidence`, about
/// 0.45 for the typical one, who pays for a fifth of it). A GM who knows
/// that the highest of many bids is mostly the biggest mistake holds his
/// own down (the winner's curse; Massey and Thaler, "The Loser's Curse",
/// 2013, on NFL clubs' overconfidence). Before, a club bid all it saw, so
/// each man went to the club that overrated him most: half the men traded
/// in season cost more than 147 points, a late third or better, where half
/// the real ones cost less than 17, a sixth (nflverse 2016-2025). Proposed,
/// not confirmed.
const OWN_READ: f64 = 0.5;

/// What the clubs besides his own, `club`, make of man `i`: the middle one's
/// price.
fn league_price(w: &World, club: usize, i: usize) -> f64 {
    let all: Vec<f64> = super::super::franchise::active_teams_in(w, w.year)
        .into_iter()
        .filter(|&t| t != club)
        .map(|t| price(w, t, i))
        .collect();
    middle(all)
}

fn middle(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::same_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

/// What a club counts for a man it gives another club in a trade, in picks:
/// its own price for him, or what he would bring from the others if they pay
/// more (`fetches`), and the bonus it has just paid him. A man handed over as
/// part of a payment, or asked for by you, is sold like any other.
///
/// Before, his own club's read was the whole price: a rebuilding club with
/// a 96-rated defensive tackle of 30 made him 44 points on a big deal and
/// gave him for a 78-rated receiver, on a day 20 clubs would have bid for
/// him and the second of them 600 points.
pub(crate) fn parting_price(w: &World, club: usize, to: usize, i: usize) -> f64 {
    let own = player_price(w, club, i);
    fetches(w, club, to, i).map_or(own, |f| own.max(f)) + super::bargain::sunk_bonus(w, i)
}

/// `parting_price` on the club's own chart.
pub(crate) fn parting(w: &World, club: usize, to: usize, i: usize) -> f64 {
    read_by(w, club, parting_price(w, club, to, i))
}

/// What the rest of the league would pay club `club` for man `i`, `to` left
/// out: the second-highest price among the clubs that would be in on him if
/// he were shopped (`shopped`: a hole he fills, both caps, his word), since
/// the highest only has to beat the next. None when fewer than two would be.
pub(crate) fn fetches(w: &World, club: usize, to: usize, i: usize) -> Option<f64> {
    use crate::world::front_office::deals;
    let all: Vec<(usize, f64)> = super::super::franchise::active_teams_in(w, w.year)
        .into_iter()
        .filter(|&t| t != club)
        .map(|t| (t, price(w, t, i)))
        .collect();
    let league = middle(all.iter().map(|x| x.1).collect());
    let mut bids: Vec<f64> = all
        .into_iter()
        .filter(|&(t, own)| {
            t != to
                && own > 0.0
                && super::bargain::upgrade(w, t, i) >= HOLE
                && super::asks::would_join(w, i, t)
                && !deals::waives_not(w, i, club, t)
                && cap_fits(w, w.today, t, club, i)
        })
        .map(|(t, own)| held_down(w, t, own, league))
        .collect();
    bids.sort_by(|a, b| b.same_cmp(a));
    bids.get(1).copied()
}

/// What he is worth on the evidence, in picks (gap read 12-22, gap 3): what
/// the league has seen of him in games against what it can only read from
/// where he was drafted. For a man the league hasn't seen play, his worth
/// is the worth of his draft slot, for the share of his rookie deal still to
/// run: another club can draft a man like him with that pick, so it pays no
/// more, and a club's own read of him counts only as he proves it. The share
/// fades as he plays (`unproven`). The club and GM that drafted him believe
/// in their pick (`BELIEF`).
///
/// Before, every year of his deal counted at the market's price for his
/// rating less his small rookie pay, as if the league had watched him play
/// it, while his own club counted only where he sat on today's chart: a
/// second-round backup was worth a star's price to a buyer and almost
/// nothing to the club that drafted him four months before. Of 440 men
/// traded on three full worlds over two years, 91 had been drafted that
/// spring, and 24 of the 42 trades that cost a first were for men in their
/// first two years (real 1.0 a year traded in his first league year and
/// one first in ten years for a man in his first two, nflverse 2016-2025).
pub(crate) fn price(w: &World, t: usize, i: usize) -> f64 {
    let shown = own_deal_price(w, t, i);
    let q = unproven(w, i);
    let mut pts = if q > 0.0 { q * draft_read(w, t, i) + (1.0 - q) * shown } else { shown };
    if pts > 0.0 {
        pts *= 1.0 - super::bargain::health_cut(super::bargain::doctors(w, t, i));
    }
    pts
}

/// Snaps on offense or defense that prove a man (a starter's season is
/// about 1,000 of a side's 1,050 to 1,100), and special teams snaps for a
/// kicker, punter or snapper (about 150 a season). Proposed, not confirmed.
pub const PROOF_SNAPS: f64 = 800.0;
pub const PROOF_KICKS: f64 = 120.0;

/// How much of a man's worth his draft slot still carries by league years
/// since he entered: all of it in his first, half in his second, a quarter
/// in his third, none after (by then three camps and preseasons have shown
/// what he is). Proposed, not confirmed.
pub const PRIOR_FADE: [f64; 3] = [1.0, 0.5, 0.25];

/// How much more the club and GM that drafted a man believe in him than
/// his slot (gap 3): GMs are judged on their picks (`Gm::drafted`), see him
/// every day in practice and almost never sell one in his first year (1.0
/// a year traded in his first league year, mostly late picks at cutdown or
/// men moved again; 5.3 in his second; nflverse 2016-2025). Proposed, not
/// confirmed.
pub const BELIEF: f64 = 1.25;

/// The share of his worth the league still reads from his draft slot,
/// 0-1: by league years since he entered (`PRIOR_FADE`), less the share of
/// a starter's season he has played (`PROOF_SNAPS`).
pub(crate) fn unproven(w: &World, i: usize) -> f64 {
    let Some(c) = w.people[i].pro.as_ref() else { return 0.0 };
    let entered = c.draft.map_or(c.first_year, |d| d.0);
    let last = if w.today < w.dates.draft[0].date { w.year - 1 } else { w.year };
    let Some(&fade) = PRIOR_FADE.get((last - entered).max(0) as usize) else { return 0.0 };
    let kick = w.people[i].player.position.is_specialist();
    let snaps: f64 =
        c.seasons.iter().map(|s| if kick { s.snaps[2] as f64 } else { (s.snaps[0] + s.snaps[1]) as f64 }).sum();
    let proof = (snaps / if kick { PROOF_KICKS } else { PROOF_SNAPS }).min(1.0);
    fade * (1.0 - proof)
}

/// What club `t` reads of a man from where he was drafted, in picks: his
/// slot (an undrafted man just past the last pick), for the share of his
/// deal still to run, times `BELIEF` at the club and GM that drafted him,
/// less what a recent off-field case takes off its price, and moved by what it
/// heard of his work in the week.
fn draft_read(w: &World, t: usize, i: usize) -> f64 {
    let Some(c) = w.people[i].pro.as_ref() else { return 0.0 };
    let Some(k) = c.contract.as_ref() else { return 0.0 };
    let teams = super::super::franchise::active_teams_in(w, w.year).len().max(1) as f64;
    let entered = c.draft.map_or(c.first_year, |d| d.0);
    let slot =
        c.draft.map_or(super::super::franchise::draft_rounds(entered) as f64 * teams + teams / 2.0, |d| d.2 as f64);
    let o = &w.clubs[t].office;
    let pts = chart(true, slot);
    let to_run = (k.last_year() - w.year) as f64 + 1.0 - paid_share(w, w.today);
    let share = clamp(to_run / k.real_years().max(1) as f64, 0.0, 1.0);
    let ours = c.draft.is_some_and(|d| d.3 == t && o.gm.drafted(d.0));
    pts * share
        * if ours { BELIEF } else { 1.0 }
        * (1.0 - super::market::price_cut(w, t, i))
        * super::super::character::pro_share(w, t, i)
}

/// What money buys: the first 5% of the cap of a man's worth a year, a good
/// starter's price at most spots. In March a club gets such a man for money
/// alone, and most clubs have money left, so nobody gives a pick of note for
/// one. A star it can't buy, so what a man is worth over this counts in full.
///
/// Real trades for one man by his next deal, nflverse trades and
/// over-the-cap contracts, 2016-2025, in classic points (middle price): up
/// to 0.8% of the cap a year 9, 0.8 to 1.5% 16, 1.5 to 3% 16, 3 to 4% 12, 4
/// to 6% 34, 6% and up 386, and what he was underpaid hardly showed: good
/// starters on the last cheap year of a rookie deal went for a sixth or a
/// seventh (Molden, Dotson, Jones). Before, every dollar a man was underpaid
/// counted as much as a star's, 10,000 points for a cap-year: half the men
/// traded in season cost more than 110 points, a fourth, where half the real
/// ones cost less than 16, a sixth. Proposed, not confirmed.
pub(crate) const MONEY_BUYS: f64 = 0.05;

/// What money is worth in picks: a fifth of what the same money is worth in a
/// star. The one time a club sold a pick for money alone (Osweiler to
/// Cleveland, March 2017), taking on 9.6% of a cap brought a second a year
/// off for a late fourth, about 200 points of 960. Proposed, not confirmed.
pub(crate) const MONEY_IN_PICKS: f64 = 0.2;

/// What each season further off counts against the one before: about what a
/// pick a draft further off does (`rounds_a_draft`: 0.42 on the classic
/// chart, 0.7 on the flat one). Real stars with three or more years left
/// cost little more than those with one or two (Buckner, Diggs, Hill, Brown,
/// Moore: 856 to 1,150). Before, a season four years off counted like this
/// one. Proposed, not confirmed.
const NEXT_SEASON: f64 = 0.65;

/// The seasons a rebuilding club expects to lose, this one among them, and
/// what a man of 27 or more counts for in them: a third. Before, every
/// season from his 27th birthday counted a third, so a rebuilding club
/// offered a star of 26 with six years on his deal for a third of his worth
/// in every window. Proposed, not confirmed.
const REBUILD_SEASONS: i32 = 2;
const REBUILD_USE: f64 = 0.35;

/// What dollars this year are worth in picks (`MONEY_IN_PICKS`): a bonus
/// paid and kept, a salary paid down.
pub(crate) fn money_price(w: &World, dollars: f64) -> f64 {
    10_000.0 * MONEY_IN_PICKS * dollars / money::price_cap(w.year)
}

/// What a man is worth to club `t` in picks on a deal that runs through
/// league year `last` and pays him `pay` dollars in each (this year's still
/// to come). Each season he gives the club its price for him
/// (`market::worth`), faded on his own position's curve (a back from 27, a
/// quarterback from 33), as a share of that year's cap: what is over
/// `MONEY_BUYS` counts in full, the rest less his pay at `MONEY_IN_PICKS`,
/// 10,000 points for a full cap-year, about three late firsts for a fifth of
/// the cap.
///
/// A season counts by the use the club has for it. This one counts only the
/// part still to play, and more to a club in the race (half again at even
/// odds, half at none; the trade finder's TF10, TF14, TF15); a rebuilding
/// club gets little from a veteran before it wins again (`REBUILD_USE`), so
/// it sells one with a year or two left cheaply; and each year further off
/// counts less (`NEXT_SEASON`). What he costs over his worth counts in full.
pub(crate) fn deal_price(w: &World, t: usize, i: usize, last: i32, pay: impl Fn(i32) -> f64) -> f64 {
    let year = super::handshake::first_year(w);
    let next = year > w.year;
    let a_year = super::market::worth_in_trade(w, t, i) / money::price_cap(w.year);
    let pos = w.people[i].player.position;
    let age = w.people[i].player.age;
    let rebuild = w.clubs[t].office.mode == Mode::Rebuild && age >= 27;
    let left = if next { 1.0 } else { 1.0 - paid_share(w, w.today) };
    let race = if next { super::bargain::planned_race(w, t) } else { super::bargain::race(w, t) };
    let now = super::market::decline(pos, age);
    let mut pts = 0.0;
    for y in year..=last {
        let on = y - year;
        let part = if on == 0 { left } else { 1.0 };
        let plays = a_year * super::market::decline(pos, age + (y - w.year) as u32) / now * part;
        let bought = plays.min(MONEY_BUYS * part);
        let gives = plays - bought + MONEY_IN_PICKS * (bought - pay(y) / money::price_cap(y));
        let used = if gives <= 0.0 {
            1.0
        } else if rebuild && on < REBUILD_SEASONS {
            REBUILD_USE
        } else if on == 0 {
            0.5 + race
        } else {
            1.0
        };
        pts += 10_000.0 * gives * used * NEXT_SEASON.same_powi(on);
    }
    pts
}

/// `deal_price` on the deal he has, on the evidence of his rating.
fn own_deal_price(w: &World, t: usize, i: usize) -> f64 {
    let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()) else { return 0.0 };
    deal_price(w, t, i, k.last_year(), |y| {
        if y == w.year {
            k.to_come(y)
        } else {
            k.year(y).map_or(0.0, |x| x.base + x.roster_bonus + x.workout + x.per_game)
        }
    })
}

// --- The trade market ------------------------------------------------------------------------------------

/// When a trade window opens: the offseason's (the new league year,
/// before the draft, camp, cutdown week), each week of the season before
/// the deadline, and deadline week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Window {
    Offseason,
    Season,
    Deadline,
    /// Between the deadline and the new league year: what clubs agree waits
    /// for it (`handshake`).
    Agreed,
}

/// One trade window: a team with a hole at a starting spot (a contender
/// more often, a rebuilding team less) calls teams with a starter-grade player there that they
/// value less (a rebuilding team, a surplus, a player who asked out). The
/// seller asks its own value of him, more from a GM who was fleeced by
/// this buyer before; the buyer pays with picks only up to its own value.
/// Then it calls around, and he goes to the club that pays most
/// (`shopped`, `close_deal`).
/// A deal can still die in talks or on a physical. Trial 9 finding 10,
/// traced with `MarketYear::trade_funnel`: about 40 calls a year, a deal
/// both sides value in half of them and a third of talks failing gave
/// 10-17 trades a year, against real several dozen (Front Office Sports
/// counts 15-22 players traded in season, kickoff to the deadline, in
/// 2020-24). So clubs call more in each window, and every week of the
/// season before the deadline is a window too, as real GMs call through
/// September and October (the rates proposed, not confirmed).
pub(crate) fn trade_window(w: &mut World, d: Date, window: Window) {
    let year = w.year;
    let teams: Vec<usize> = (0..w.clubs.len()).filter(|&t| super::super::franchise::active_in(w, t, year)).collect();
    fleece_book(w);
    let mut moved: Vec<usize> = Vec::new();
    for &buyer in &teams {
        // Your calls are your own (lane 10).
        if crate::world::front_office::yours(w, buyer, crate::world::front_office::Duty::Trades) {
            continue;
        }
        // Its biggest hole at a starting spot (an injury opens one in season).
        let mut holes: Vec<(Position, f64)> = Position::ALL
            .iter()
            .filter(|p| !p.is_specialist())
            .map(|&p| (p, super::handshake::need(w, buyer, p)))
            .filter(|x| x.1 >= 1.2)
            .collect();
        holes.sort_by(|a, b| b.1.same_cmp(&a.1));
        let Some(&(pos, _)) = holes.first() else { continue };
        let roll = key_uniform(w.options.seed as u64 ^ 0x7EAD ^ d.0 as u64, buyer as u64);
        // In season the calls build toward the deadline (minor bug 87: real
        // 2021-2025 has 2 player trades in September and 9 in October,
        // trades.csv; the world made 7 and 5).
        let weeks = w.dates.nfl_kickoff.days_to(d).max(0) as f64 / 7.0;
        let calls = match window {
            // Real clubs agreed 9 trades before a league year opened in
            // 2022-2026 and 7 in the month after (`handshake::calls`).
            Window::Offseason if d < w.dates.draft[0].date.add(-10) => 0.35,
            Window::Offseason => 0.45,
            Window::Season => 0.1 * (weeks / 5.0).clamp(0.15, 1.2),
            Window::Deadline => 0.45,
            Window::Agreed => super::handshake::official(w).map_or(0.0, |y| super::handshake::calls(d.days_to(y))),
        } * match w.clubs[buyer].office.mode {
            Mode::Contend => 1.5,
            Mode::Middle => 1.0,
            Mode::Rebuild => REBUILD_CALLS,
        }
            // How often this GM deals at all (TF18).
            * (0.5 + super::bargain::style(w, buyer).deals);
        if roll > calls {
            continue;
        }
        w.market.year_mut(year).trade_funnel[0] += 1;
        let mut reached = 0;
        if super::camp_jobs::spring_full(w, buyer, pos) {
            continue;
        }
        let starts = depth_slots(pos).starters;
        let there = super::handshake::next_depth(w, buyer, pos);
        let worst = there.iter().take(starts).map(|&j| super::grade(w, buyer, j)).fold(f64::MAX, f64::min);
        // Starting jobs its own men leave open in March: a body will do.
        let worst = if window == Window::Agreed && there.len() < starts { 60.0 } else { worst };
        let mut best: Option<(usize, usize, f64, f64)> = None;
        for &seller in &teams {
            if seller == buyer
                || w.market.fleece[buyer][seller] > 1500.0 && key_uniform(0xF1EE, (buyer * 64 + seller) as u64) < 0.6
            {
                continue;
            }
            for &i in w.clubs[seller].depth.get(pos.index()).map_or(&[][..], |v| v.as_slice()) {
                if moved.contains(&i) {
                    continue;
                }
                let c = w.people[i].pro.as_ref().unwrap();
                if c.contract.as_ref().is_none_or(|k| k.no_trade || k.team != seller) {
                    continue;
                }
                if w.clubs[seller].office.owner.pet == Some(i)
                    || !super::handshake::fit(w, i)
                    || !super::bargain::settled(w, i)
                    || super::handshake::spoken(w, w.people[i].player.id)
                    || c.contract.as_ref().is_some_and(|k| k.last_year() < super::handshake::first_year(w))
                {
                    continue;
                }
                let gb = super::grade(w, buyer, i);
                if gb < worst + HOLE {
                    continue;
                }
                reached = reached.max(1);
                let own = player_price(w, seller, i);
                let surplus_seller = {
                    let sm = w.clubs[seller].office.mode;
                    let starters = depth_slots(pos).starters;
                    let rank = w.clubs[seller].depth[pos.index()].iter().position(|&j| j == i).unwrap_or(9);
                    sm == Mode::Rebuild && w.people[i].player.age >= 26
                        || rank >= starters && !learning(w, i)
                        || c.may_go()
                        || crate::world::front_office::deals::on_block(w, seller, i)
                        // A veteran who costs the seller more than he is worth
                        // to it: real clubs shop him before cutting him (bug 87).
                        || own < 0.0 && w.people[i].player.age >= 27
                };
                if !surplus_seller {
                    continue;
                }
                reached = reached.max(2);
                let vb = player_price(w, buyer, i);
                let ask = asking(w, buyer, seller, i);
                if vb < ask {
                    continue;
                }
                if !cap_fits(w, d, buyer, seller, i) {
                    continue;
                }
                reached = reached.max(3);
                // The most for what he costs. Before, it was the most over
                // what he costs, which is a star's nearly every time: of men
                // worth 1.5% of the cap or more, 48% of those a club would
                // buy at the deadline were worth 6% or more, real 38%.
                if best.is_none_or(|b| vb / ask > b.2) {
                    best = Some((seller, i, vb / ask, ask));
                }
            }
        }
        {
            let f = &mut w.market.year_mut(year).trade_funnel;
            for k in 1..=reached {
                f[k] += 1;
            }
        }
        let Some((seller, i, _, ask)) = best else { continue };
        if close_deal(w, d, window, buyer, seller, i, ask) {
            moved.push(i);
        }
    }
    if window == Window::Offseason && d >= w.dates.cutdown.date.add(-7) {
        depth_trades(w, d, &teams, &mut moved);
    }
}

/// Whether man `i` is in his first league year: behind the starters he is
/// learning, not surplus, and a club that can't keep him on its 53 wants him
/// through waivers onto its practice squad, not a late pick for him. Real
/// clubs trade one such man a year (nflverse 2016-2025).
fn learning(w: &World, i: usize) -> bool {
    w.people[i].pro.as_ref().is_some_and(|c| c.draft.map_or(c.first_year, |x| x.0) == w.year)
}

/// The book of who got the better of whom, one row a club: what one took
/// from the other over the league's own prices, in picks (`league_price`,
/// `league_pick`). Before, the book read a man off his rating alone, 120
/// points for each one over 75, so a club that sold an 80-rated man for the
/// fifth he was worth was down as robbed of a second.
pub(crate) fn fleece_book(w: &mut World) {
    if w.market.fleece.len() < w.nfl.len() {
        w.market.fleece = vec![vec![0.0; w.nfl.len()]; w.nfl.len()];
    }
}

/// Whether both clubs' caps take a trade of player `i` on day `d`: the
/// league's own rule (`room_after`), the one your trades are held to
/// (`deals::books`), without the reserve the staffs hold back for signings
/// (minor bug 87: every club sat below that reserve in camp, so no player
/// was traded from the draft to September; real 30 a year, trades.csv
/// 2021-2025).
///
/// Before, the AI's trades took his whole pay off the buyer's room and gave
/// all of it back to the seller, even while only the 51 biggest hits count:
/// a buyer was refused a man who pushes another off its count, and a seller
/// could end over the cap, because the next man's hit comes onto its count
/// in his place.
pub(crate) fn cap_fits(w: &World, d: Date, buyer: usize, seller: usize, i: usize) -> bool {
    if w.people[i].pro.as_ref().is_none_or(|c| c.contract.is_none()) {
        return false;
    }
    // What a club has agreed with a free agent is spent too.
    let year = super::handshake::first_year(w);
    let after = |t, gone: &[usize], inn: &[usize]| room_after(w, d, t, gone, inn) - super::market::agreed(w, t, year);
    after(buyer, &[], &[i]) >= -1.0 && after(seller, &[i], &[]) >= -1.0
}

/// Club `t`'s room under the league's cap, in the league year the trade counts
/// for (`handshake::first_year`), once a trade on day `d` has taken the men `gone` off its books and put the men `inn` on
/// them. It takes on the pay still to come of the men it gets and keeps, of
/// the men it sends, the bonus and the pay it has handed out (`trade_cost`);
/// what counts is read on the rule of 51 until the first game
/// (`pro::payroll_after`).
pub(crate) fn room_after(w: &World, d: Date, t: usize, gone: &[usize], inn: &[usize]) -> f64 {
    let year = super::handshake::first_year(w);
    // What the buyer takes on and the seller keeps.
    let cost = |i: &usize| {
        let k = w.people[*i].pro.as_ref().and_then(|c| c.contract.as_ref());
        let c = k.map_or(TradeCost::default(), |k| trade_cost(w, k, d));
        if year > w.year { (c.buyer_next, c.seller_next) } else { (c.buyer, c.seller_now) }
    };
    let hits: Vec<f64> = inn.iter().map(|i| cost(i).0).collect();
    let kept: f64 = gone.iter().map(|i| cost(i).1).sum();
    cap_room(w, t, year) + super::payroll(w, t, year) - super::payroll_after(w, t, year, gone, &hits) - kept
}

/// The least a club asks for a man it would trade, in picks: about a late
/// seventh next year. Real clubs do let men go
/// for one: 55% of the veterans traded on under a third of their position's
/// top pay went for a sixth or less (nflverse trades and contracts,
/// 2011-2026). Before, the least was 30, a fifth, so a fairly paid man on a
/// one-year deal had no buyer. Proposed, not confirmed.
pub(crate) const LATE_PICK: f64 = 8.0;

/// How often a rebuilding club calls about a man against a club in between
/// (`trade_window`): its own price for him keeps it to men young enough to
/// be there when it wins again. Real, 2021-2025: clubs at .250 or worse are
/// 17% of the league at the deadline and 13% of the buyers. Before, a
/// rebuilding club never called. Proposed, not confirmed.
const REBUILD_CALLS: f64 = 0.75;

/// How much better than its weakest starter a club wants a man to grade
/// before it pays a pick for him.
const HOLE: f64 = 2.0;

/// The least a seller asks a club for player `i`, in picks: its walk-away,
/// less what it can't hold out for (TF9: a trade request, a holdout, his
/// last year, a cap squeeze), a late pick at the least, more from a GM this
/// buyer fleeced before.
pub(crate) fn asking(w: &World, buyer: usize, seller: usize, i: usize) -> f64 {
    let fleeced = w.market.fleece.get(buyer).and_then(|v| v.get(seller)).copied().unwrap_or(0.0);
    super::bargain::reservation(w, seller, i).max(LATE_PICK) * (1.05 + (fleeced / 5000.0).clamp(0.0, 0.3))
}

/// A club in on a man another club is shopping.
pub struct Bidder {
    pub club: usize,
    /// The most he is worth to it, in picks, and the package it would pay
    /// for that.
    pub top: f64,
    pub best: super::bargain::Package,
}

/// What a seller hears when it calls around about player `i`, once `caller`
/// has asked for him: every club with a hole he fills (he grades `HOLE`
/// above its weakest starter, as for a club that calls), room for him under
/// the cap and a value for him past the seller's ask, the one whose best
/// package is worth most to the seller first. A GM who trades a lot reaches
/// nearly everyone, one who seldom does about six clubs in ten.
///
/// The offers are built as every trade's are (`bargain::build`), and the
/// clubs bid against each other as they do when you shop a man
/// (`finder::rival`), so an AI club's man has the market yours has. Before,
/// the first club to call was the only one asked: it paid by its own top
/// and the seller's ask, whoever else would have paid more.
pub fn shopped(w: &World, d: Date, caller: usize, seller: usize, i: usize) -> Vec<Bidder> {
    use crate::world::front_office::{Duty, deals, yours};
    let reach = 0.5 + 0.5 * super::bargain::style(w, seller).deals;
    let id = w.people[i].player.id as u64;
    let mut bids: Vec<Bidder> = Vec::new();
    for b in super::super::franchise::active_teams_in(w, w.year) {
        if b == seller || yours(w, b, Duty::Trades) {
            continue;
        }
        if b != caller
            && (key_uniform(w.options.seed as u64 ^ 0x5409 ^ (d.0 as u64) << 8 ^ (b as u64) << 40, id) > reach
                || super::bargain::upgrade(w, b, i) < HOLE
                || !super::asks::would_join(w, i, b)
                || deals::waives_not(w, i, seller, b)
                || !cap_fits(w, d, b, seller, i))
        {
            continue;
        }
        let top = player_price(w, b, i);
        let ask = asking(w, b, seller, i);
        if top < ask {
            continue;
        }
        let least = read_by(w, seller, 0.95 * ask);
        let lim = super::bargain::Limits { back: true, draft_only: None, cond: true, change: true, least };
        if let Some(best) = super::bargain::build(w, b, seller, i, read_by(w, b, top), lim).filter(|p| p.worth >= least)
        {
            bids.push(Bidder { club: b, top, best });
        }
    }
    bids.sort_by(|a, b| b.best.worth.same_cmp(&a.best.worth).then(a.club.cmp(&b.club)));
    bids
}

/// Whether club `seller` would take `picks` for man `i`: what an AI seller
/// asks of a package in a trade window (`close_deal`), for your front office
/// answering a call while a suspension keeps you off the job.
pub(crate) fn would_sell(w: &World, seller: usize, i: usize, pk: &super::bargain::Package) -> bool {
    let ask = super::bargain::reservation(w, seller, i);
    super::bargain::priced(w, seller, i, pk) >= read_by(w, seller, 0.95 * ask)
}

/// Two clubs' talks over player `i`, from the seller's `ask` (in picks) to a
/// deal, a call to your club (which waits for your answer) or none. An AI seller
/// calls around first (`shopped`): he goes to the club that pays most, at a
/// price that beats the next one's best. Your own man isn't shopped for
/// you. Whether he is spoken for in this window.
#[allow(clippy::too_many_arguments)]
pub(crate) fn close_deal(
    w: &mut World,
    d: Date,
    window: Window,
    buyer: usize,
    seller: usize,
    i: usize,
    ask: f64,
) -> bool {
    let year = w.year;
    fleece_book(w);
    // TF20: the same bargain as yours. The price lands between the
    // seller's ask and the buyer's top by who bargains harder; talks
    // fail more often between two hard bargainers.
    let (sb, ss) = (super::bargain::style(w, buyer), super::bargain::style(w, seller));
    if key_uniform(w.options.seed as u64 ^ 0x7EAE ^ d.0 as u64, i as u64) < 0.2 + 0.3 * 0.5 * (sb.haggle + ss.haggle) {
        w.market.year_mut(year).trade_funnel[4] += 1;
        shopping_rumor(w, i, seller, d);
        return false;
    }
    let yours = crate::world::front_office::yours(w, seller, crate::world::front_office::Duty::Trades);
    let bids = if yours { vec![] } else { shopped(w, d, buyer, seller, i) };
    let buyer = bids.first().map_or(buyer, |b| b.club);
    let ask = if bids.is_empty() { ask } else { asking(w, buyer, seller, i) };
    let sb = super::bargain::style(w, buyer);
    // The price is his, on the buyer's chart.
    let top = player_points(w, buyer, i);
    let low = read_by(w, buyer, ask);
    let split = low + (top - low) * clamp(0.5 + 0.3 * (ss.haggle - sb.haggle), 0.2, 0.8);
    // The next club's best offer, as the winner prices it: he beats it.
    let next = |b: &Bidder| in_picks(w, buyer, super::bargain::priced(w, buyer, i, &b.best));
    let rival = bids.get(1).map_or(0.0, |b| read_by(w, buyer, 1.03 * next(b)));
    let price = split.max(rival).min(top);
    let least = read_by(w, seller, 0.95 * ask).max(bids.get(1).map_or(0.0, |b| b.best.worth));
    // A call to your club brings picks alone.
    let ai = !yours;
    let lim = super::bargain::Limits { back: ai, draft_only: None, cond: ai, change: ai, least };
    let built = super::bargain::build(w, buyer, seller, i, price, lim).filter(|p| p.worth >= least);
    // His picks come in steps: when none lands between, his best offer.
    let Some(mut pk) = built.or_else(|| bids.first().map(|b| b.best.clone())) else {
        w.market.year_mut(year).trade_funnel[5] += 1;
        return false;
    };
    // An owner with the last word signs off on a blockbuster (TF16).
    if super::bargain::blockbuster(w, i, &pk.picks)
        && (super::bargain::owner_yes(w, buyer, true, d.0 as u64 ^ i as u64) == Some(false)
            || !yours && super::bargain::owner_yes(w, seller, false, d.0 as u64 ^ i as u64) == Some(false))
    {
        w.market.year_mut(year).trade_funnel[5] += 1;
        return false;
    }
    // The physical reads his record (TF15): a failed one voids the deal; a
    // new finding has the buyer pay less (`reread`), and the seller goes on
    // if that still meets its walk-away.
    let (verdict, now) = super::bargain::exam(w, buyer, i, d.0 as u64);
    if verdict == super::bargain::Exam::Failed {
        let who = super::describe(w, i);
        post(
            w,
            d,
            Some(seller),
            Some(i),
            Loudness::Medium,
            Kind::Transfer,
            format!("A trade for {who} is voided after a failed physical."),
        );
        return false;
    }
    if verdict == super::bargain::Exam::Revised && !pk.picks.is_empty() {
        let least = read_by(w, seller, super::bargain::reservation(w, seller, i));
        let lim = super::bargain::Limits { least, ..lim };
        let Some(less) = super::bargain::reread(w, (buyer, seller), i, &pk, now, &lim) else { return false };
        pk = less;
    }
    // A call to your club waits for your answer (lane 10).
    if yours {
        crate::world::front_office::deals::call_in(w, d, buyer, seller, i, pk.picks);
        return true;
    }
    let others: Vec<usize> = bids.iter().skip(1).map(|b| b.club).collect();
    if window == Window::Agreed {
        let h = super::handshake::for_package(w, buyer, seller, i, &pk, &others);
        super::handshake::agree(w, h);
        return true;
    }
    execute(w, d, buyer, seller, i, &pk, window, &others);
    true
}

/// Cutdown week (minor bug 87): a club about to cut a player another club
/// would keep calls around first, so it gets something for him, as real
/// clubs do in August (about 19 player trades a year in August against 7 in
/// the rest of the offseason after the draft, nflverse 2021-2025). Each club
/// offers the men it would let go if the cutdown were today (`cutdown`'s own
/// read: releases, and the men it would waive for the practice squad past
/// their first year, `learning`).
/// A club wants one who grades 2+ above its worst man there among its usual
/// count (or fills an empty place) and is worth as much to it as the man he
/// pushes out, when both caps take the trade (`cap_fits`). Talks fail as in
/// any window; each club sells one and buys one a window.
///
/// His club has no use for him, so any pick is better than the wire, and the
/// price is what the second club would pay: the one that prices him highest
/// gets him for that, a late pick at the least, and never pays more than he
/// is worth to it. Before, his club asked its own price for a man it was
/// about to cut (its draft slot for a rookie), took it in picks on its own
/// chart, and nobody asked what they were worth to the buyer: a safety
/// drafted in the fourth round four months before, whom the buyer made 63
/// points, cost it a first two drafts on. Real, July to the kickoff,
/// 2016-2025: a middle price of 8 points, a seventh, for men worth up to
/// 0.8% of the cap a year, one in ten over 34.
pub(crate) fn depth_trades(w: &mut World, d: Date, teams: &[usize], moved: &mut Vec<usize>) {
    use crate::world::front_office::{Duty, yours};
    fleece_book(w);
    let marks = super::LevelMarks::nfl(w);
    let league = super::CutMarks::read(w);
    let mut bought: Vec<usize> = Vec::new();
    for &seller in teams {
        if yours(w, seller, Duty::Trades) {
            continue;
        }
        let (_, squad, cut) = super::cut_split_at(w, seller, &super::cut_scores_at(w, seller, Some(&marks)), &league);
        // (what he fetches, player, buyer)
        let mut best: Option<(f64, usize, usize)> = None;
        for i in cut.into_iter().chain(squad) {
            if moved.contains(&i)
                || w.people[i].player.position.is_specialist()
                || learning(w, i)
                || !super::bargain::movable(w, seller, i)
            {
                continue;
            }
            let mut wants: Vec<(f64, usize)> = teams
                .iter()
                .copied()
                .filter(|&b| b != seller && !bought.contains(&b) && !yours(w, b, Duty::Trades))
                .filter(|&b| !super::camp_jobs::spring_full(w, b, w.people[i].player.position))
                .filter_map(|b| keeps_over(w, d, seller, b, i).map(|v| (v, b)))
                .collect();
            wants.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
            let Some(&(top, buyer)) = wants.first() else { continue };
            let pays = wants.get(1).map_or(0.0, |x| x.0).min(top).max(DEPTH_LEAST);
            if best.is_none_or(|b| pays > b.0) {
                best = Some((pays, i, buyer));
            }
        }
        let Some((pays, i, buyer)) = best else { continue };
        if key_uniform(w.options.seed as u64 ^ 0xDE97 ^ d.0 as u64, i as u64) < 0.35 {
            continue;
        }
        // A late pick is the smallest coin. His club, which would cut him,
        // takes what comes to the price.
        let lim = super::bargain::Limits { change: true, ..Default::default() };
        let most = 1.08 * pays.max(LATE_PICK);
        let Some(paid) = super::bargain::few(w, (buyer, seller), pays, most, &lim) else { continue };
        let pk = super::bargain::Package {
            picks: paid.picks,
            change: paid.change,
            cost: paid.cost,
            worth: paid.worth,
            ..Default::default()
        };
        execute(w, d, buyer, seller, i, &pk, Window::Offseason, &[]);
        moved.push(i);
        bought.push(buyer);
    }
}

/// The least a club takes for a man it is about to cut, in picks: a seventh
/// two or three drafts on, which is what a conditional late pick comes to.
const DEPTH_LEAST: f64 = 1.0;

/// What club `b` would pay for man `i`, whom club `seller` is about to cut,
/// if it would keep him over a man of its own: in picks, `None` when it
/// wouldn't or the two caps don't take the trade.
fn keeps_over(w: &World, d: Date, seller: usize, b: usize, i: usize) -> Option<f64> {
    let pos = w.people[i].player.position;
    let slots = depth_slots(pos).roster;
    let list = &w.clubs[b].depth[pos.index()];
    let (worst, out) = if list.len() < slots {
        (60.0, None)
    } else {
        list.iter()
            .take(slots)
            .map(|&j| (super::grade(w, b, j), Some(j)))
            .fold((f64::MAX, None), |a, b| if b.0 < a.0 { b } else { a })
    };
    if super::grade(w, b, i) - worst < HOLE || !cap_fits(w, d, b, seller, i) {
        return None;
    }
    let v = player_price(w, b, i);
    (v >= out.map_or(0.0, |j| player_price(w, b, j))).then_some(v)
}

/// The share of a league year's pay a club has handed out by day `d`
/// (minor bug 123): base salary and per-game bonuses are paid in weekly
/// checks over the regular season, one a week with the bye (18 from 2021,
/// 17 from 1990, 16 before), so after week 9 of 18 half is paid.
pub(crate) fn paid_share(w: &World, d: Date) -> f64 {
    let weeks = &w.dates.nfl_weeks;
    if weeks.is_empty() {
        return 0.0;
    }
    weeks.iter().filter(|&&s| s < d).count() as f64 / weeks.len() as f64
}

/// What a buyer still owes on a traded player's league year (minor bug
/// 123): the checks to come, the offseason bonuses while the season has
/// not started, and his likely incentives. Before, the buyer took the
/// whole year's base on its cap and in cash.
pub(crate) fn left_to_pay(k: &money::Contract, year: i32, share: f64) -> f64 {
    k.year(year).filter(|y| !y.void).map_or(0.0, |y| {
        // What he has been paid is on the deal itself (`pay`); the share is
        // for one the books haven't reached yet.
        if k.paid.year == year {
            return k.to_come(year) + y.ltbe;
        }
        let bonuses = if share > 0.0 { 0.0 } else { y.roster_bonus + y.workout };
        (y.base + y.per_game) * (1.0 - share) + bonuses + y.ltbe
    })
}

/// This year's pay he has had, which stays with the club that trades him:
/// the other side of `left_to_pay`.
pub(crate) fn paid_so_far(k: &money::Contract, year: i32, share: f64) -> f64 {
    if k.paid.year == year {
        return k.paid.pay();
    }
    k.year(year).filter(|y| !y.void).map_or(0.0, |y| y.pay() + y.ltbe - left_to_pay(k, year, share))
}

/// The seller keeps what it has paid a player it trades (minor bug 123):
/// this league year's checks and bonuses so far stay on its cap and in its
/// cash. His deal carries only the rest to the buyer, whoever paid the
/// first part: a second trade in a year splits what the first one left.
pub(crate) fn keep_paid(w: &mut World, i: usize, seller: usize, d: Date) {
    let year = w.year;
    let id = w.people[i].player.id;
    let paid = super::pay::split(w, i, d);
    w.clubs[seller].add_dead(year, paid, id, super::DeadWhy::PaidBeforeTrade);
}

/// The bonus a seller keeps when it trades a player: his proration from
/// this league year on lands on its cap this year, or, from June 1 on, this
/// year's share stays and the later years' land next year, as with a
/// release (real; trial 7 finding 18: a trade once left a seller with half
/// the cap in dead money in one year, and it could no longer field a team).
/// Returns (this year, next year).
pub(crate) fn kept_bonus(k: &money::Contract, year: i32, june1: bool) -> (f64, f64) {
    let share = |pick: &dyn Fn(i32) -> bool| k.years.iter().filter(|y| pick(y.year)).map(|y| y.proration).sum::<f64>();
    if june1 { (share(&|y| y == year), share(&|y| y > year)) } else { (share(&|y| y >= year), 0.0) }
}

/// What trading a player on day `d` would leave with each club this league
/// year, from the same reads the trade books (`execute`, `deals::move_player`):
/// the buyer takes the pay still to come (`left_to_pay`); the seller keeps
/// what it has paid him this year and his bonus's proration (`kept_bonus`),
/// part of it on next year's cap from 1 June. `buyer_next` is next year's
/// pay and likely incentives, which go with him. No salary paydown. Once the
/// deadline has passed a trade counts from the next league year, so all of
/// it lands there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TradeCost {
    pub buyer: f64,
    pub buyer_next: f64,
    pub seller_now: f64,
    /// The bonus proration in `seller_now`; the rest is pay he has had.
    pub seller_bonus: f64,
    pub seller_next: f64,
}

pub fn trade_cost(w: &World, k: &money::Contract, d: Date) -> TradeCost {
    let year = w.year;
    let buyer_next = k.year(year + 1).filter(|y| !y.void).map_or(0.0, |y| k.cap_hit(y.year) - y.proration);
    if super::handshake::first_year(w) > year {
        let seller_next = kept_bonus(k, year + 1, false).0;
        return TradeCost { buyer_next, seller_next, ..Default::default() };
    }
    let (now, next) = kept_bonus(k, year, super::after_june1(w, d));
    TradeCost {
        buyer: left_to_pay(k, year, paid_share(w, d)),
        buyer_next,
        seller_now: now + k.paid_in(year).pay(),
        seller_bonus: now,
        seller_next: next,
    }
}

/// What a club that trades for a man today takes on in the league year the
/// trade counts for.
pub(crate) fn taken_on(w: &World, k: &money::Contract) -> f64 {
    let c = trade_cost(w, k, w.today);
    if super::handshake::first_year(w) > w.year { c.buyer_next } else { c.buyer }
}

/// How much being traded away stings (update 3, F6; section 6 topic 2):
/// a veteran of two or more years there who didn't ask out, less than a
/// cut since he keeps his deal (proposed, not confirmed: three quarters of
/// a cut's hurt). Read before the move.
pub(crate) fn trade_hurt(w: &World, i: usize, from: usize) -> f64 {
    // Dealt by a head coach he was close to: x (1 + closeness) (coach and
    // player bonds).
    let close = crate::world::folk::bonds::betrayal(w, w.people[i].player.id, w.nfl[from].head_coach) as f64;
    w.people[i].pro.as_ref().map_or(0.0, |c| {
        let years = c.seasons.iter().filter(|s| s.team == Some(from)).count() as f64;
        if c.wants_out || years < 2.0 { 0.0 } else { 0.75 * (years / 4.0).min(1.0) * close }
    })
}

/// An AI trade on the books (TF20): the player to the buyer, its package
/// to the seller (picks, a player back, a condition on a later pick), a
/// later pick of the seller's with the player, each player's bonus left on
/// the cap of the club he leaves. `others` bid for him too, best first.
#[allow(clippy::too_many_arguments)]
pub(crate) fn execute(
    w: &mut World,
    d: Date,
    buyer: usize,
    seller: usize,
    i: usize,
    pk: &super::bargain::Package,
    window: Window,
    others: &[usize],
) {
    use crate::world::front_office::deals;
    let year = w.year;
    let june1 = super::after_june1(w, d);
    let back: Vec<usize> = pk
        .back
        .iter()
        .filter_map(|&id| w.clubs[buyer].roster.iter().copied().find(|&j| w.people[j].player.id == id))
        .collect();
    let fair = consensus(w, i);
    let who = super::describe(w, i);
    let backs: Vec<String> = back.iter().map(|&j| super::describe(w, j)).collect();
    let picks: Vec<(i32, u32, usize)> = pk.picks.iter().map(|p| (p.year, p.round, p.orig)).collect();
    // What each club gave by the league's price, in picks, for the book of
    // who got the better of whom.
    let got = league_price(w, seller, i).max(0.0);
    let given = picks.iter().map(|p| league_pick(w, p.0, p.1)).sum::<f64>()
        + back.iter().map(|&j| league_price(w, buyer, j).max(0.0)).sum::<f64>()
        - pk.change.map_or(0.0, |p| league_pick(w, p.year, p.round));
    // The seller keeps the bonus already paid: its remaining proration
    // accelerates onto the seller's cap; the buyer takes the salary.
    for &(j, from) in std::iter::once(&(i, seller)).chain(back.iter().map(|j| (*j, buyer)).collect::<Vec<_>>().iter()) {
        let (now, later) = w.people[j]
            .pro
            .as_ref()
            .and_then(|c| c.contract.as_ref())
            .map_or((0.0, 0.0), |k| kept_bonus(k, year, june1));
        let id = w.people[j].player.id;
        w.clubs[from].add_dead(year, now, id, super::DeadWhy::Traded);
        w.clubs[from].add_dead(year + 1, later, id, super::DeadWhy::Traded);
        keep_paid(w, j, from, d);
        if let Some(k) = w.people[j].pro.as_mut().unwrap().contract.as_mut() {
            for y in k.years.iter_mut().filter(|y| y.year >= year) {
                y.proration = 0.0;
            }
        }
    }
    for p in &pk.picks {
        deals::move_pick(w, p, seller);
    }
    if let Some(p) = pk.change {
        deals::move_pick(w, &p, buyer);
    }
    if let Some((p, cond)) = pk.cond {
        let player = w.people[i].player.id;
        w.front_office.trades.conditionals.push(deals::Conditional {
            pick: p,
            from: buyer,
            to: seller,
            player,
            cond,
            season: year,
        });
    }
    w.market.fleece[seller][buyer] += (given - got).max(0.0);
    w.market.fleece[buyer][seller] += (got - given).max(0.0);
    // Named with the team he played for (trial 7 finding 17).
    let hurt = trade_hurt(w, i, seller);
    let (id, head) = (w.people[i].player.id, w.nfl[seller].head_coach);
    crate::world::folk::bonds::left_him(w, id, head, crate::world::folk::bonds::What::Traded);
    super::club_lets_go(w, i);
    super::transfer(w, i, buyer, "traded");
    // Both clubs' stories hear it today (sanity check J3).
    crate::world::storylines::decided::traded(w, i, seller, buyer);
    crate::world::people::grudge(&mut w.people[i], seller, hurt);
    for &j in &back {
        let hurt = trade_hurt(w, j, buyer);
        super::club_lets_go(w, j);
        super::transfer(w, j, seller, "traded");
        crate::world::storylines::decided::traded(w, j, buyer, seller);
        crate::world::people::grudge(&mut w.people[j], buyer, hurt);
        let c = w.people[j].pro.as_mut().unwrap();
        c.clear_ask();
        c.hold = super::market::Hold::None;
    }
    let to = w.nfl[buyer].name;
    let from = w.nfl[seller].name;
    let mut what: Vec<String> = backs;
    what.extend(pk.picks.iter().map(|p| {
        let c =
            pk.cond.filter(|c| c.0 == *p).map_or(String::new(), |(_, c)| format!(" (a round higher {})", c.words()));
        format!("a {} round {} pick{c}", p.year, p.round)
    }));
    let with = pk.change.map_or(String::new(), |p| format!(" and a {} round {} pick", p.year, p.round));
    let list = match what.len() {
        0 => String::new(),
        1 => what[0].clone(),
        _ => {
            let last = what.pop().unwrap();
            format!("{} and {last}", what.join(", "))
        }
    };
    let text = format!("The {from} trade {who}{with} to the {to} for {list}.");
    // The league heard of an agreed trade the day the clubs shook hands.
    let booked = window == Window::Agreed;
    let loud = if booked {
        Loudness::Small
    } else if fair >= 82.0 {
        Loudness::Big
    } else {
        Loudness::Medium
    };
    let news = match others {
        _ if booked => format!("Official with the new league year: {}", crate::text::lower_first(&text)),
        [] => text.clone(),
        [a] => format!("{text} The {} bid for him too.", w.nfl[*a].name),
        [a, b, ..] => format!("{text} The {} and the {} bid for him too.", w.nfl[*a].name, w.nfl[*b].name),
    };
    post(w, d, Some(buyer), Some(i), loud, Kind::Transfer, news);
    // Your staff's trade, for the morning report (sanity check J10).
    for (club, bought) in [(buyer, true), (seller, false)] {
        let pos = w.people[i].player.position.name();
        let (what, why) = if bought {
            (
                format!("Traded for {}", w.people[i].name),
                format!(
                    "{}, a {pos} for your biggest hole; the deal: {}",
                    crate::world::front_office::report::read_words(w, i),
                    text.trim_end_matches('.')
                ),
            )
        } else {
            (
                format!("Traded away {}", w.people[i].name),
                format!(
                    "{}, a {pos} it judged worth the return; the deal: {}",
                    crate::world::front_office::report::read_words(w, i),
                    text.trim_end_matches('.')
                ),
            )
        };
        crate::world::front_office::report::club(
            w,
            club,
            crate::world::front_office::Duty::Trades,
            Some(i),
            what,
            why,
            crate::world::front_office::report::Door::to("fo_trades", "Take trades back"),
        );
    }
    let my = w.market.year_mut(year);
    my.trades += 1;
    my.picks_traded += (picks.len() + pk.change.is_some() as usize) as u32;
    if window == Window::Deadline {
        my.deadline_trades += 1;
    }
    if matches!(window, Window::Season | Window::Deadline) {
        my.season_trades += 1;
    }
    let c = w.people[i].pro.as_mut().unwrap();
    let asked = c.wants_out;
    c.clear_ask();
    c.hold = super::market::Hold::None;
    if asked {
        w.market.year_mut(year).asks_traded += 1;
    }
    let player = w.people[i].player.id;
    let change = pk.change.map(|p| (p.year, p.round, p.orig));
    let men = back.iter().map(|&j| (w.people[j].player.id, seller)).collect();
    let got = Vec::new();
    w.market.picks.trades.push(Trade { date: d, buyer, seller, player, picks, change, text, agreed: None, got, men });
}

/// A shopping effort that leaks (topic 6 question 4): the player hears it;
/// a loyal veteran takes it worst.
pub(crate) fn shopping_rumor(w: &mut World, i: usize, seller: usize, d: Date) {
    // A man who asked out wants to hear it.
    if w.people[i].pro.as_ref().is_some_and(|c| c.wants_out) {
        return;
    }
    if key_uniform(0x5A0B ^ d.0 as u64, i as u64) > 0.3 {
        return;
    }
    let loyal = super::market::goals(w, i).loyalty;
    let name = w.nfl[seller].name;
    let p = &mut w.people[i];
    let age = p.row_age();
    let line = format!("Learned at {age} that the {name} had been shopping him.");
    // He hears it once a year (minor bug 116: the same leak twice).
    if p.notes.contains(&line) {
        return;
    }
    let c = p.pro.as_mut().unwrap();
    c.trust = clamp(c.trust - 0.1 - 0.2 * loyal, 0.0, 1.0);
    p.note(line);
    let who = super::describe(w, i);
    post(
        w,
        d,
        Some(seller),
        Some(i),
        Loudness::Small,
        Kind::News,
        format!("Reports: the {name} have been shopping {who}."),
    );
}

// --- Compensatory picks ------------------------------------------------------------------------------------

/// Notes a qualifying free agent (topic 5 question 4, real rules): an
/// unrestricted free agent whose deal ran out (not one who was cut) signing
/// with a new team before the cut-off (the Monday after the draft;
/// proposed, not confirmed).
pub(crate) fn note_cfa(w: &mut World, i: usize, from: usize, to: usize, apy: f64, d: Date) {
    let year = w.year;
    if year < 1993 || d > w.dates.draft[2].date.add(3) || d < w.dates.league_year.date {
        return;
    }
    if apy < money::minimum(year, 4) * 1.5 {
        return;
    }
    w.market.picks.cfa.push((year, i, from, to, apy));
    w.market.year_mut(year).cfa_noted += 1;
}

/// The comp picks, awarded at the league meeting for this year's draft
/// from last year's free agents (OverTheCap's public method): each
/// qualifying free agent gets a value from his money a year (ranked
/// against every contract in the league), his share of snaps (25% or
/// more) and his honors (All-Pro 20, Pro Bowl 5); the league's top 5% is a
/// third-round value, then fourth (10%), fifth (15%), sixth (25%) and
/// seventh (35%). Each free agent gained cancels one lost of the same round
/// (else the best lower one, else the lowest higher one); a team gets a
/// pick for each loss left, at most four, and the league 32 (the best
/// values); short of 32, the rest go as supplemental seventh-round picks
/// in draft order. A free agent cut by his new team before the season ends
/// doesn't count.
pub(crate) fn award_comp_picks(w: &mut World, d: Date) {
    let year = w.year;
    if year < 1994 {
        return;
    }
    let last = year - 1;
    // Every contract's value points in the league last season.
    let mut apys: Vec<f64> = Vec::new();
    for p in &w.people {
        if let Some(k) =
            p.pro.as_ref().filter(|c| c.seasons.iter().any(|s| s.year == last)).and_then(|c| c.contract.as_ref())
        {
            apys.push(k.apy());
        }
    }
    apys.sort_by(|a, b| a.same_cmp(b));
    let n = apys.len().max(1) as f64;
    let value = |w: &World, i: usize, apy: f64| -> f64 {
        let rank = apys.partition_point(|&x| x < apy) as f64;
        let c = w.people[i].pro.as_ref();
        let s = c.and_then(|c| c.seasons.iter().find(|s| s.year == last));
        let snaps = s.map_or(0.0, |s| (s.snaps[0] + s.snaps[1]) as f64 / super::games::NFL_SEASON_SNAPS as f64 * 100.0);
        let honors = s.map_or(0.0, |s| {
            if s.all_pro == 1 {
                20.0
            } else if s.pro_bowl {
                5.0
            } else {
                0.0
            }
        });
        rank + if snaps >= 25.0 { snaps.min(100.0) } else { 0.0 } + honors
    };
    let mut all: Vec<f64> = Vec::new();
    for (i, p) in w.people.iter().enumerate() {
        if let Some(k) =
            p.pro.as_ref().filter(|c| c.seasons.iter().any(|s| s.year == last)).and_then(|c| c.contract.as_ref())
        {
            all.push(value(w, i, k.apy()));
        }
    }
    all.sort_by(|a, b| b.same_cmp(a));
    let round_of = |v: f64| -> Option<u32> {
        let pct = all.partition_point(|&x| x > v) as f64 / all.len().max(1) as f64;
        match pct {
            p if p < 0.05 => Some(3),
            p if p < 0.10 => Some(4),
            p if p < 0.15 => Some(5),
            p if p < 0.25 => Some(6),
            p if p < 0.35 => Some(7),
            _ => None,
        }
    };
    let _ = n;
    let teams = w.nfl.len();
    let mut lost: Vec<Vec<(u32, f64)>> = vec![Vec::new(); teams];
    let mut gained: Vec<Vec<(u32, f64)>> = vec![Vec::new(); teams];
    let mut valued = 0;
    for &(y, i, from, to, apy) in &w.market.picks.cfa {
        if y != last {
            continue;
        }
        // Still with his new team when the season ended.
        let stayed =
            w.people[i].pro.as_ref().is_some_and(|c| c.seasons.iter().any(|s| s.year == last && s.team == Some(to)));
        if !stayed {
            continue;
        }
        let v = value(w, i, apy);
        let Some(r) = round_of(v) else { continue };
        valued += 1;
        lost[from].push((r, v));
        gained[to].push((r, v));
    }
    let mut awards: Vec<(usize, u32, f64)> = Vec::new();
    for t in 0..teams {
        let mut l = lost[t].clone();
        l.sort_by(|a, b| b.1.same_cmp(&a.1));
        let mut g = gained[t].clone();
        g.sort_by(|a, b| b.1.same_cmp(&a.1));
        for (gr, _) in g {
            let k = l
                .iter()
                .position(|x| x.0 == gr)
                .or_else(|| l.iter().position(|x| x.0 > gr))
                .or_else(|| l.iter().rposition(|x| x.0 < gr));
            if let Some(k) = k {
                l.remove(k);
            }
        }
        for (r, v) in l.into_iter().take(4) {
            awards.push((t, r, v));
        }
    }
    // Last year's free agents are settled.
    w.market.picks.cfa.retain(|x| x.0 >= year);
    awards.sort_by(|a, b| b.2.same_cmp(&a.2));
    awards.truncate(32);
    let earned = awards.len();
    for &(t, r, v) in &awards {
        w.market.picks.comp.push(CompPick { year, team: t, owner: t, round: r, value: v, kind: CompKind::FreeAgency });
    }
    // Supplemental picks to 32, in draft order, skipping a club the
    // formula already gave four: no club gets more than four a year (CBA;
    // minor bug 147: 6 club-years with five).
    if let Some(order) = super::super::nfl_year::draft_order(w) {
        let full: Vec<usize> = (0..teams).filter(|&t| awards.iter().filter(|a| a.0 == t).count() >= 4).collect();
        let open: Vec<usize> = order.iter().copied().filter(|t| !full.contains(t)).collect();
        for (k, &t) in open.iter().take(32usize.saturating_sub(earned)).enumerate() {
            w.market.picks.comp.push(CompPick {
                year,
                team: t,
                owner: t,
                round: 7,
                value: -(k as f64),
                kind: CompKind::Supplemental,
            });
        }
    }
    // The diversity picks (from 2021 drafts; topic 5 question 4b, Cain's
    // reading): longer than two offseasons with the team, a third-rounder;
    // shorter, by the losing team's standing: a worse team picks higher.
    let hires: Vec<(i32, usize, u32)> =
        w.market.picks.diversity.iter().copied().filter(|x| x.0 == year - 1 || x.0 == year - 2).collect();
    let order = super::super::nfl_year::draft_order(w).unwrap_or_default();
    for (_, t, tenure) in hires {
        if year < 2021 {
            continue;
        }
        let round = if tenure > 2 {
            3
        } else {
            let k = order.iter().position(|&x| x == t).unwrap_or(16) as f64 / order.len().max(1) as f64;
            if k < 0.34 {
                3
            } else if k < 0.67 {
                4
            } else {
                5
            }
        };
        w.market.picks.comp.push(CompPick { year, team: t, owner: t, round, value: 0.0, kind: CompKind::Diversity });
    }
    let total = w.market.picks.comp.iter().filter(|c| c.year == year).count() as u32;
    let supplemental =
        w.market.picks.comp.iter().filter(|c| c.year == year && c.kind == CompKind::Supplemental).count() as u32;
    let m = w.market.year_mut(year);
    m.comp_picks = total;
    m.cfa_valued = valued;
    m.comp_formula = earned as u32;
    m.comp_supplemental = supplemental;
    post(
        w,
        d,
        None,
        None,
        Loudness::Small,
        Kind::Date,
        format!("{total} compensatory picks are awarded for the {year} draft."),
    );
}

/// A minority assistant hired away as a head coach (the 2020 resolution):
/// his old team earns the diversity picks.
pub(crate) fn note_diversity_hire(w: &mut World, old: usize, offseasons: u32) {
    let year = w.year;
    if year >= 2020 {
        w.market.picks.diversity.push((year, old, offseasons));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_charts_fall_and_the_surplus_chart_is_flatter() {
        let mut last = (f64::MAX, f64::MAX);
        for p in 1..=260 {
            let c = (chart_at(&CLASSIC, p as f64), chart_at(&SURPLUS, p as f64));
            assert!(c.0 <= last.0 && c.1 <= last.1, "pick {p}");
            last = c;
        }
        // Real anchors: pick 1 is about five times pick 32 on the classic
        // chart and about twice on the surplus charts.
        let classic = chart_at(&CLASSIC, 1.0) / chart_at(&CLASSIC, 32.0);
        let surplus = chart_at(&SURPLUS, 1.0) / chart_at(&SURPLUS, 32.0);
        assert!((4.5..5.5).contains(&classic) && (1.8..2.4).contains(&surplus), "{classic} {surplus}");
    }
}
