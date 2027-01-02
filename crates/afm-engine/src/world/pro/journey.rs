//! A player's way to his club, and every trade with both sides (Cain,
//! 2027-01-02: "I should be able to see trade history"). Reads only: the
//! trades on the books (`PickBook::trades`, the same records the GM's talk
//! reads), the draft, his career's clubs, his notes and season rows.
//!
//! Records written before 2027-01-02 are thinner: they list no man given as
//! payment, no draft-night pick received and no draft order. Those are read
//! off the record's own sentence; what it doesn't say is left unsaid.

use std::collections::HashMap;

use serde::Serialize;

use crate::calendar::Date;
use crate::positions::Position;
use crate::world::pro::trades::Trade;
use crate::world::{Person, Stage, World};

/// A man a trade or a pick names.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Man {
    /// None when the record names him and the world no longer knows which
    /// man that was.
    pub id: Option<u32>,
    pub name: String,
    pub pos: Option<Position>,
    /// He still has a player page.
    pub here: bool,
}

/// A man taken with a traded pick.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Became {
    pub pick: u32,
    pub man: Man,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Pick {
    /// The draft's year.
    pub year: i32,
    /// None for a pick the record gives only by its number.
    pub round: Option<u32>,
    /// The club whose pick it was, when not the one that gave it.
    pub via: Option<usize>,
    /// Its number in the draft, once the order is set and kept.
    pub number: Option<u32>,
    /// Who was taken with it: one man, or every man it can have been when
    /// an old draft's order can't tell two of a club's picks apart.
    pub became: Vec<Became>,
    /// That draft hasn't been held.
    pub waiting: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Item {
    Man(Man),
    Pick(Pick),
}

/// What one club got.
#[derive(Clone, Debug, Serialize)]
pub struct Side {
    pub club: usize,
    pub gets: Vec<Item>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Card {
    pub date: Date,
    /// The league year it counts in.
    pub season: i32,
    /// The day the clubs shook hands, for a trade that waited for the new
    /// league year.
    pub agreed: Option<Date>,
    /// The club the lead man (or the higher pick) went to, then the other.
    pub sides: [Side; 2],
    /// The record's own sentence.
    pub text: String,
}

const GONE: &str = "A player no longer on record";

/// The league year a day falls in: January and February still belong to
/// the season before.
pub fn season_of(d: Date) -> i32 {
    if d.month() < 3 { d.year() - 1 } else { d.year() }
}

struct Taken {
    man: Man,
    pick: u32,
}

/// The drafts on record, read once for many cards.
pub struct Reader<'w> {
    w: &'w World,
    /// (draft year, pick number) → the man taken.
    picks: HashMap<(i32, u32), Taken>,
    /// (draft year, round, club that picked) → pick numbers, in order.
    by_club: HashMap<(i32, u32, usize), Vec<u32>>,
    /// (draft year, round) → the round's first pick.
    starts: HashMap<(i32, u32), u32>,
    years: std::collections::HashSet<i32>,
}

impl<'w> Reader<'w> {
    pub fn new(w: &'w World) -> Reader<'w> {
        let mut r = Reader {
            w,
            picks: HashMap::new(),
            by_club: HashMap::new(),
            starts: HashMap::new(),
            years: Default::default(),
        };
        for p in w.people.iter() {
            if let Some(d) = p.pro.as_ref().and_then(|c| c.draft) {
                r.add(d, man_here(p));
            }
        }
        for a in w.alumni.iter() {
            if let (Some(k), Some(d)) = (a.player.as_ref(), a.pro.as_ref().and_then(|c| c.draft)) {
                let man = Man { id: Some(k.id), name: a.name.clone(), pos: Some(a.position), here: false };
                r.add(d, man);
            }
        }
        for v in r.by_club.values_mut() {
            v.sort_unstable();
        }
        r
    }

    fn add(&mut self, (year, round, pick, club): (i32, u32, u32, usize), man: Man) {
        if self.picks.contains_key(&(year, pick)) {
            return;
        }
        self.picks.insert((year, pick), Taken { man, pick });
        self.by_club.entry((year, round, club)).or_default().push(pick);
        let first = self.starts.entry((year, round)).or_insert(pick);
        *first = (*first).min(pick);
        self.years.insert(year);
    }

    fn became(&self, year: i32, pick: u32) -> Option<Became> {
        self.picks.get(&(year, pick)).map(|t| Became { pick: t.pick, man: t.man.clone() })
    }

    /// A pick named by (year, round, original club), as `from` gave it.
    fn pick(&self, (year, round, orig): (i32, u32, usize), from: usize) -> Pick {
        let via = (orig != from).then_some(orig);
        let waiting = !self.years.contains(&year) && year >= self.w.year;
        let mut out = Pick { year, round: Some(round), via, number: None, became: Vec::new(), waiting };
        if let Some(n) = self.w.market.picks.number(year, round, orig) {
            out.number = Some(n);
            out.became = self.became(year, n).into_iter().collect();
            return out;
        }
        // A draft before the order was kept: the men the pick's last owner
        // took in that round.
        let owner = self.w.market.picks.owner_of(year, round, orig);
        let Some(cands) = self.by_club.get(&(year, round, owner)) else { return out };
        let mut found: Vec<u32> = cands.clone();
        if found.len() > 1
            && let Some(at) = self.place(year, orig)
        {
            let start = self.starts.get(&(year, round)).copied().unwrap_or(1);
            let far = |&n: &u32| (i64::from(n) - i64::from(start) - at).abs();
            let near: Vec<u32> = found.iter().copied().filter(|n| far(n) <= 2).collect();
            if near.len() == 1 && found.iter().all(|n| *n == near[0] || far(n) > 3) {
                found = near;
            }
        }
        if found.len() == 1 {
            out.number = Some(found[0]);
        }
        out.became = found.into_iter().filter_map(|n| self.became(year, n)).collect();
        out
    }

    /// Where in each round a club picked that year, read off the rounds it
    /// kept its own pick and made no other.
    fn place(&self, year: i32, orig: usize) -> Option<i64> {
        let mut at: Vec<i64> = (1..=7)
            .filter(|&r| self.w.market.picks.owner_of(year, r, orig) == orig)
            .filter_map(|r| match self.by_club.get(&(year, r, orig))?.as_slice() {
                &[n] => Some(i64::from(n) - i64::from(*self.starts.get(&(year, r))?)),
                _ => None,
            })
            .collect();
        at.sort_unstable();
        at.get(at.len() / 2).copied()
    }

    /// A pick known only by its number (an old draft-night record).
    fn numbered(&self, year: i32, number: u32) -> Pick {
        let became: Vec<Became> = self.became(year, number).into_iter().collect();
        let waiting = !self.years.contains(&year) && year >= self.w.year;
        Pick { year, round: None, via: None, number: Some(number), became, waiting }
    }

    fn man(&self, id: u32) -> Man {
        if let Some(i) = self.w.person_at(id) {
            return man_here(&self.w.people[i]);
        }
        let gone = self.w.alumni.iter().find(|a| a.player.as_ref().is_some_and(|k| k.id == id));
        match gone {
            Some(a) => Man { id: Some(id), name: a.name.clone(), pos: Some(a.position), here: false },
            None => Man { id: Some(id), name: GONE.into(), pos: None, here: false },
        }
    }

    /// The man of that name who went from `from` to `to`.
    fn named(&self, name: &str, from: usize, to: usize) -> Man {
        let went = |teams: &[usize]| teams.windows(2).any(|x| x == [from, to]);
        let here = self.w.people.iter().find(|p| p.name == name && p.pro.as_ref().is_some_and(|c| went(&c.teams)));
        if let Some(p) = here {
            return man_here(p);
        }
        let gone = self.w.alumni.iter().find(|a| a.name == name && a.pro.as_ref().is_some_and(|c| went(&c.teams)));
        match gone {
            Some(a) => {
                Man { id: a.player.as_ref().map(|k| k.id), name: a.name.clone(), pos: Some(a.position), here: false }
            }
            None => Man { id: None, name: name.to_string(), pos: None, here: false },
        }
    }

    /// A trade on the books with both sides.
    pub fn card(&self, t: &Trade) -> Card {
        let (buyer, seller) = (t.buyer, t.seller);
        let mut to_buyer: Vec<Item> = Vec::new();
        let mut to_seller: Vec<Item> = Vec::new();
        let old = t.got.is_empty() && t.men.is_empty();
        let mut lead = (t.player != u32::MAX).then(|| self.man(t.player));
        // One of your own trades recorded before 2027-01-02 with only a man
        // sent away put him on the wrong side: its sentence says who sent.
        let sent = old && lead.as_ref().is_some_and(|m| sent_by(self.w, t, &m.name));
        if sent {
            to_seller.extend(lead.take().map(Item::Man));
        }
        // A man the world no longer keeps still has his name in the sentence.
        if let Some(m) = lead.as_mut().filter(|m| m.name == GONE)
            && let Some(n) = named_men(&t.text).first()
        {
            m.name = (*n).to_string();
            m.id = None;
        }
        to_buyer.extend(lead.map(Item::Man));
        for &(id, club) in &t.men {
            let side = if club == buyer { &mut to_buyer } else { &mut to_seller };
            side.push(Item::Man(self.man(id)));
        }
        let night = old && t.text.contains(" trade up to pick ");
        if night {
            let year = t.date.year();
            let numbers = pick_numbers(&t.text);
            to_buyer.extend(numbers.first().map(|&n| Item::Pick(self.numbered(year, n))));
            to_seller.extend(numbers.iter().skip(1).map(|&n| Item::Pick(self.numbered(year, n))));
        } else if old {
            let paid = format!(" to the {} for ", self.w.nfl_team_name(buyer));
            if let Some((_, list)) = t.text.split_once(&paid) {
                to_seller.extend(named_men(list).into_iter().map(|n| Item::Man(self.named(n, buyer, seller))));
            }
        }
        for &p in &t.got {
            to_buyer.push(Item::Pick(self.pick(p, seller)));
        }
        if let Some(p) = t.change {
            to_buyer.push(Item::Pick(self.pick(p, seller)));
        }
        for &p in &t.picks {
            // An old draft night record has the later picks only here; its
            // original club it did not keep.
            let mut pick = self.pick(p, buyer);
            if night {
                pick.via = None;
            }
            to_seller.push(Item::Pick(pick));
        }
        Card {
            date: t.date,
            season: season_of(t.date),
            agreed: t.agreed,
            sides: [Side { club: buyer, gets: to_buyer }, Side { club: seller, gets: to_seller }],
            text: t.text.clone(),
        }
    }

    /// Every trade he was part of, oldest first, with the club he went to.
    fn trades_of(&self, id: u32, name: &str) -> Vec<(usize, Card)> {
        let tag = format!("{name} (");
        let mut out = Vec::new();
        for t in &self.w.market.picks.trades {
            let lead = t.player == id;
            let other = t.men.iter().any(|m| m.0 == id);
            let maybe = t.got.is_empty() && t.men.is_empty() && t.text.contains(&tag);
            if !(lead || other || maybe) {
                continue;
            }
            let card = self.card(t);
            let holds = |s: &Side| s.gets.iter().any(|x| matches!(x, Item::Man(m) if m.id == Some(id)));
            if let Some(s) = card.sides.iter().find(|s| holds(s)) {
                out.push((s.club, card.clone()));
            }
        }
        out
    }
}

fn man_here(p: &Person) -> Man {
    Man { id: Some(p.player.id), name: p.name.clone(), pos: Some(p.player.position), here: true }
}

/// Whether the record's sentence has its buyer sending `name` away.
fn sent_by(w: &World, t: &Trade, name: &str) -> bool {
    let start = format!("The {} trade ", w.nfl_team_name(t.buyer));
    let to = format!(" to the {} for ", w.nfl_team_name(t.seller));
    t.text.strip_prefix(&start).and_then(|rest| rest.split_once(&to)).is_some_and(|(gave, _)| gave.contains(name))
}

/// The "pick N" numbers of a sentence, in order.
fn pick_numbers(text: &str) -> Vec<u32> {
    text.split("pick ")
        .skip(1)
        .filter_map(|s| s.split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok()))
        .collect()
}

/// The men named in a list as `describe` writes them: "Name (QB, 27,
/// Lions)".
fn named_men(list: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = list;
    while let Some((before, after)) = rest.split_once(" (") {
        let Some((inside, next)) = after.split_once(')') else { break };
        // A pick's condition is in brackets too: a man's have two commas.
        if inside.matches(", ").count() == 2 {
            let name = before.rsplit(", ").next().unwrap_or(before);
            let name = name.rsplit(" and ").next().unwrap_or(name);
            let name = name.rsplit(" trade ").next().unwrap_or(name);
            out.push(name.trim());
        }
        rest = next;
    }
    out
}

/// A season's trades, a club's or the league's, newest first.
pub fn season_trades(w: &World, club: Option<usize>, season: i32) -> Vec<Card> {
    let r = Reader::new(w);
    let mine = |t: &&Trade| club.is_none_or(|c| t.buyer == c || t.seller == c);
    let mut v: Vec<&Trade> =
        w.market.picks.trades.iter().filter(mine).filter(|t| season_of(t.date) == season).collect();
    v.sort_by_key(|t| std::cmp::Reverse(t.date));
    v.into_iter().map(|t| r.card(t)).collect()
}

/// The league years with a trade, newest first.
pub fn trade_seasons(w: &World, club: Option<usize>) -> Vec<i32> {
    let mut v: Vec<i32> = w
        .market
        .picks
        .trades
        .iter()
        .filter(|t| club.is_none_or(|c| t.buyer == c || t.seller == c))
        .map(|t| season_of(t.date))
        .collect();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v.dedup();
    v
}

// --- How a pro came to each club -----------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum How {
    Drafted,
    Trade,
    Undrafted,
    Signed,
    Claimed,
    Squad,
    Future,
    Expansion,
    /// On the club when the world's records begin.
    Founding,
    Unknown,
}

#[derive(Clone, Debug, Serialize)]
pub struct Move {
    pub club: usize,
    pub from: Option<usize>,
    pub how: How,
    /// The day, when a record keeps it.
    pub date: Option<Date>,
    /// The season he first played there, when no day is kept.
    pub season: Option<i32>,
    /// The draft: round and pick.
    pub drafted: Option<(u32, u32)>,
    /// What his own record says of it (a signing's terms).
    pub words: Option<String>,
    pub trade: Option<Card>,
}

/// How a note says he arrived, and how.
fn arrival(note: &str) -> Option<How> {
    let starts = |s: &str| note.starts_with(s);
    Some(if starts("Signed with the ") && note.contains("undrafted") {
        How::Undrafted
    } else if starts("Claimed off waivers") {
        How::Claimed
    } else if starts("Signed to the ") || starts("Cleared waivers and signed") {
        How::Squad
    } else if starts("Signed a reserve/future") {
        How::Future
    } else if starts("Signed with the ") || starts("Signed off the ") {
        // Off another club's practice squad is to its 53.
        How::Signed
    } else if starts("Moved to the ") && note.contains("(traded)") {
        How::Trade
    } else if starts("Moved to the ") && note.contains("expansion") {
        How::Expansion
    } else if starts("A pro since ") {
        How::Founding
    } else {
        return None;
    })
}

/// How pro `i` came to each of his clubs, newest first.
pub fn moves(w: &World, i: usize) -> Vec<Move> {
    let p = &w.people[i];
    let Some(c) = p.pro.as_deref() else { return Vec::new() };
    let r = Reader::new(w);
    let trades = r.trades_of(p.player.id, &p.name);
    let mut clubs: Vec<usize> = c.teams.clone();
    if let Some(d) = c.draft
        && clubs.first() != Some(&d.3)
    {
        clubs.insert(0, d.3);
    }
    clubs.dedup();
    let (mut note, mut trade, mut arrived, mut season) = (0, 0, 0, i32::MIN);
    let mut out = Vec::new();
    for (k, &club) in clubs.iter().enumerate() {
        let from = k.checked_sub(1).map(|j| clubs[j]);
        let mut m =
            Move { club, from, how: How::Unknown, date: None, season: None, drafted: None, words: None, trade: None };
        let name = w.nfl_team_name(club);
        let drafted = c.draft.filter(|d| k == 0 && d.3 == club);
        if let Some((year, round, pick, _)) = drafted {
            m.how = How::Drafted;
            m.season = Some(year);
            m.drafted = Some((round, pick));
        } else if let Some(at) = trades.iter().skip(trade).position(|t| t.0 == club && from.is_some()) {
            let card = trades[trade + at].1.clone();
            trade += at + 1;
            m.how = How::Trade;
            m.date = Some(card.date);
            m.trade = Some(card);
        }
        // His own note of the day he came (the terms of a signing).
        if m.how != How::Drafted {
            let found = p.notes.iter().enumerate().skip(note).find_map(|(n, s)| {
                let how = arrival(s)?;
                (s.contains(&name) || how == How::Founding && k == 0).then_some((n, how, s))
            });
            if let Some((n, how, s)) = found {
                note = n + 1;
                if m.how == How::Unknown {
                    m.how = how;
                    m.words = Some(s.clone()).filter(|_| how != How::Founding);
                }
            }
        }
        if m.how == How::Unknown
            && k == 0
            && c.contract.as_ref().is_some_and(|x| x.kind == super::money::Kind::Undrafted)
        {
            m.how = How::Undrafted;
        }
        if let Some(at) = c.arrived.iter().skip(arrived).position(|a| usize::from(a.1) == club) {
            m.date = Some(c.arrived[arrived + at].0);
            arrived += at + 1;
        }
        let first = c.seasons.iter().find(|s| s.team == Some(club) && s.year >= season).map(|s| s.year);
        if let Some(y) = m.date.map(season_of).or(m.season).or(first) {
            season = y;
        }
        if m.date.is_none() && m.season.is_none() && m.how != How::Founding {
            m.season = first;
        }
        out.push(m);
    }
    out.reverse();
    out
}

// --- How a college player came to his school -----------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct School {
    pub program: usize,
    /// The school he left for it; None out of high school.
    pub from: Option<usize>,
    pub date: Option<Date>,
    /// His first season there.
    pub season: Option<i32>,
}

/// A college player's schools, newest first.
pub fn schools(w: &World, i: usize) -> Vec<School> {
    let p = &w.people[i];
    let Some(now) = p.college.filter(|_| p.stage == Stage::College) else { return Vec::new() };
    let mut path = p.path.clone();
    if path.last() != Some(&now) {
        path.push(now);
    }
    path.dedup();
    let mut out = Vec::new();
    for (k, &program) in path.iter().enumerate() {
        let from = k.checked_sub(1).map(|j| path[j]);
        let date = from.and_then(|from| {
            w.recruiting_log
                .portal
                .iter()
                .rev()
                .find(|x| x.id == p.player.id && x.from_program == from && x.to_program == Some(program))
                .map(|x| x.decided)
        });
        let season = p.college_staff.iter().find(|s| s.1 == program).map(|s| s.0);
        out.push(School { program, from, date, season });
    }
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_gives_up_its_men_and_pick_numbers() {
        let list = "Joe Hall (WR, 27, Lions), Al Poe Jr. (CB, 24, Lions) and a 2026 round 3 pick (a round higher if he starts)";
        assert_eq!(named_men(list), ["Joe Hall", "Al Poe Jr."]);
        let one = "The A trade Bo Cruz (S, 27, A) to the B for a 2024 round 7 pick.";
        assert_eq!(named_men(one), ["Bo Cruz"]);
        let text = "The A trade up to pick 12 with the B, giving pick 20, pick 51 and a 2027 round 1 pick.";
        assert_eq!(pick_numbers(text), [12, 20, 51]);
    }
}
