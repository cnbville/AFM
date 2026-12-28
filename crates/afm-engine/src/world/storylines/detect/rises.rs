//! Rise stories for every position (developer loop lane DL8).
//!
//! Who opens a rise story: every starter, ranked among the starters at his
//! own spot by the season read the honors voters use (his stats and his
//! film against the season's ten best at his position: the college
//! position awards' `college::award_stats` and `award_film_weight`, the
//! pros' `pro::honors::stats_value` and `film_weight`). A guard who grades
//! as the league's best guard has a story the way a 1,500-yard back does.
//! The five box-score stats stay as the line when they fit his spot (a
//! back's rushing yards, a corner's interceptions).
//!
//! What the story names: where he came from. His stars, his offers, the
//! program that believed first and, for a pro, the round he went in and how
//! many times every club passed on him. When he is one of your finds
//! (Ground's `finds`), it names you.
//!
//! Every band is Claude's pick (proposed, not confirmed): a share of his
//! level's starters at the spot, written as places per starting slot a
//! team (`league::depth_slots`), so a spot with three starters a team has
//! three times the places.

use super::{K, open_id, open_of, pid, player_spot, pname, ran, s_player, team_of, tell};
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::storylines::{Story, fact, pi};
use crate::world::{Stage, World};

/// The bands, in places per starting slot a team. FBS has about 134
/// teams, so 5 a slot is about his level's top 4% at the spot, 12 its top
/// 9% and 20 its top 15%; the NFL's 32 clubs make 4 a slot its top 12%
/// and 6 its top 19%.
const COLLEGE_BREAKOUT: usize = 5;
const COLLEGE_FRESHMAN: usize = 12;
const COLLEGE_WALK_ON: usize = 20;
const NFL_BREAKOUT: usize = 4;
const NFL_GEM: usize = 6;
/// A breakout is for real when he ends the season within twice the band
/// he opened in (the old stat rule's 15 to open and 30 to hold).
const HOLD: usize = 2;

/// The first week a rise story may open: four games in.
const MIN_GAMES: u32 = 4;

/// A rise story's position code in its third number: 100 plus the
/// position's index (older saves kept a stat code 0-4 there).
const POS_CODE: i32 = 100;

/// One starter's season read and his place among the starters at his spot.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Read {
    pub i: usize,
    pub id: u32,
    pub pos: Position,
    /// 1 is the best at his spot.
    pub rank: usize,
}

/// The starter's band at his spot, in places.
fn band(pos: Position, per_slot: usize) -> usize {
    per_slot * crate::league::depth_slots(pos).starters
}

/// Each candidate's read against the season's ten best at his position,
/// by stats and by film, weighted as the honors voters weigh his spot; then
/// his rank among the candidates at his spot (ties by id).
pub(crate) fn ranked(mut cands: Vec<(usize, u32, Position, f64, f64, f64)>) -> Vec<Read> {
    let top_ten = |mut v: Vec<f64>| {
        v.sort_by(|a, b| b.same_cmp(a));
        let top = &v[..v.len().min(10)];
        (top.iter().sum::<f64>() / top.len().max(1) as f64).max(1.0)
    };
    let mut out = Vec::with_capacity(cands.len());
    cands.sort_by_key(|c| (c.2, c.1));
    for pos in Position::ALL {
        let at: Vec<&(usize, u32, Position, f64, f64, f64)> = cands.iter().filter(|c| c.2 == pos).collect();
        if at.is_empty() {
            continue;
        }
        let bs = top_ten(at.iter().map(|c| c.3).collect());
        let bf = top_ten(at.iter().map(|c| c.4).collect());
        let mut reads: Vec<(f64, u32, usize)> =
            at.iter().map(|c| ((1.0 - c.5) * c.3 / bs + c.5 * c.4 / bf, c.1, c.0)).collect();
        reads.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        out.extend(reads.into_iter().enumerate().map(|(r, (_, id, i))| Read { i, id, pos, rank: r + 1 }));
    }
    out
}

/// FBS starters four games in: a man who started at least half the games
/// he played, still on the team whose line it is. Punters and long
/// snappers have no read here (the college line keeps no punting and the
/// award voters give them no film).
pub(crate) fn college_reads(w: &World) -> Vec<Read> {
    let Some(c) = w.college.as_ref() else { return Vec::new() };
    let mut lines: Vec<(&u32, &crate::world::college::Line)> = c.lines.iter().collect();
    lines.sort_unstable_by_key(|x| *x.0);
    let cands = lines
        .into_iter()
        .filter(|(_, l)| l.games >= MIN_GAMES && w.programs.get(l.program).is_some_and(|p| p.division == Division::FBS))
        .filter_map(|(&id, l)| {
            let i = pi(w, id)?;
            let p = &w.people[i];
            let pos = p.player.position;
            let starts = c.starts.get(&id).copied().unwrap_or(0);
            if p.stage != Stage::College
                || p.college != Some(l.program)
                || matches!(pos, Position::P | Position::LS)
                || starts * 2 < l.games
            {
                return None;
            }
            let fw = crate::world::college::award_film_weight(pos);
            Some((i, id, pos, crate::world::college::award_stats(l, pos), l.grade_sum, fw))
        })
        .collect();
    ranked(cands)
}

/// NFL starters four games in, on the engine's graded lines (a season on
/// the stand-in has no grades and tells no rise).
pub(crate) fn nfl_reads(w: &World) -> Vec<Read> {
    let year = w.year;
    let mut cands = Vec::new();
    for club in &w.clubs {
        for &i in &club.roster {
            let p = &w.people[i];
            let pos = p.player.position;
            let Some(s) = p.pro.as_ref().and_then(|c| c.seasons.iter().rev().find(|s| s.year == year)) else {
                continue;
            };
            if s.games < MIN_GAMES || s.starts * 2 < s.games || s.stats.graded == 0 || pos == Position::LS {
                continue;
            }
            let fw = crate::world::pro::honors::film_weight(pos);
            cands.push((
                i,
                p.player.id,
                pos,
                crate::world::pro::honors::stats_value(&s.stats, pos),
                s.stats.grade_sum,
                fw,
            ));
        }
    }
    ranked(cands)
}

/// The box-score stat that is his spot's own line (passing yards for a
/// passer, sacks for a rusher), as an index into the five stats.
fn own_stat(pos: Position) -> Option<usize> {
    use Position::*;
    match pos {
        QB => Some(0),
        RB => Some(1),
        WR | TE => Some(2),
        EDGE | DT | LB => Some(3),
        CB | S => Some(4),
        _ => None,
    }
}

const NUM_NAMES: [&str; 5] = ["passing yards", "rushing yards", "receiving yards", "sacks", "interceptions"];

/// His rank in his own stat across the level, when it is among the level's
/// best (the old rise rule's list: 60 in FBS, 15 in the NFL), with the
/// count.
fn stat_place(w: &World, i: usize, college: bool) -> Option<(usize, f64, usize)> {
    let k = own_stat(w.people[i].player.position)?;
    let mine = super::weekly::season_nums(w, i)?[k];
    if mine <= 0.0 {
        return None;
    }
    let mut ahead = 0usize;
    if college {
        let c = w.college.as_ref()?;
        for (&id, l) in &c.lines {
            if w.programs.get(l.program).is_none_or(|p| p.division != Division::FBS) {
                continue;
            }
            let v = [l.pass_yds, l.rush_yds, l.rec_yds, l.sacks, l.ints as f64][k];
            if v > mine || (v == mine && id < pid(w, i)) {
                ahead += 1;
            }
        }
    } else {
        for club in &w.clubs {
            for &j in &club.roster {
                if let Some(n) = super::weekly::season_nums(w, j)
                    && (n[k] > mine || (n[k] == mine && j < i))
                {
                    ahead += 1;
                }
            }
        }
    }
    let list = if college { 60 } else { 15 };
    (ahead < list).then_some((k, mine, ahead + 1))
}

fn words(n: usize) -> String {
    const W: [&str; 13] =
        ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    W.get(n).map_or_else(|| n.to_string(), |s| s.to_string())
}

/// "the best guard in the country" or "the No. 4 guard in the league".
pub(crate) fn spot_rank(pos: Position, rank: i32, pro: bool) -> String {
    let spot = crate::world::storylines::tell::pos_word(pos.name());
    let place = if pro { "league" } else { "country" };
    if rank == 1 { format!("the best {spot} in the {place}") } else { format!("the No. {rank} {spot} in the {place}") }
}

/// This week's line on a rising starter: his own stat where it is among
/// the level's best, else his grade at his spot, with the weeks he has
/// held the top.
fn week_line(w: &World, r: &Read, weeks_top: i32, college: bool) -> String {
    let name = pname(w, r.i);
    if let Some((k, v, place)) = stat_place(w, r.i, college) {
        let n = v.round() as u32;
        let stat = NUM_NAMES[k];
        let stat = if n == 1 { stat.strip_suffix('s').unwrap_or(stat) } else { stat };
        let scope = if college { "country" } else { "league" };
        return format!(
            "{name} has {} {stat} this season, No. {place} in the {scope}, and grades as {}.",
            crate::world::folk::facts::thousands(n),
            spot_rank(r.pos, r.rank as i32, !college)
        );
    }
    let at = spot_rank(r.pos, r.rank as i32, !college);
    if r.rank == 1 && weeks_top >= 2 {
        format!("{name} has graded as {at} for {} weeks running.", words(weeks_top as usize))
    } else {
        format!("{name} has graded as {at} this season.")
    }
}

/// "a two-star", "unrated".
fn stars_word(n: u8) -> String {
    match n {
        1..=5 => format!("a {}-star", words(n as usize)),
        _ => "unrated".to_string(),
    }
}

/// How many times every club passed on a pick (the clubs in his draft),
/// in words; None for a first-round pick.
pub(crate) fn passed_on(w: &World, i: usize) -> Option<String> {
    let c = w.people[i].pro.as_ref()?;
    let Some((year, _, pick, _)) = c.draft else {
        return Some("Every club let him go undrafted.".to_string());
    };
    let clubs = (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(w, t, year)).count().max(1);
    match (pick as usize - 1) / clubs {
        0 => None,
        1 => Some("Every club passed on him at least once.".to_string()),
        2 => Some("Every club passed on him at least twice.".to_string()),
        n => Some(format!("Every club passed on him at least {} times.", words(n))),
    }
}

/// The program that offered him first, as far as the world knows: his
/// earliest dated early offer, or your find's offer when you were first
/// with no other offer on the table, or his only offer.
fn first_believer(w: &World, i: usize) -> Option<usize> {
    let p = &w.people[i];
    let id = p.player.id;
    let early = p.cal.early_offers.iter().min_by_key(|x| (x.1, x.0)).copied();
    let find = w.ground.finds.iter().find(|f| f.kid == id).map(|f| (f.prog as usize, f.date, f.offers));
    match (early, find) {
        (Some((j, d)), Some((k, e, _))) => Some(if e < d { k } else { j }),
        (Some((j, _)), None) => Some(j),
        (None, Some((k, _, 0))) => Some(k),
        _ => {
            let mut offers = p.cal.offers.clone();
            offers.sort_unstable();
            offers.dedup();
            (offers.len() == 1).then(|| offers[0])
        }
    }
}

/// Where he came from, in a line: his stars and offers out of high school
/// and who believed first; for a pro, the round he went in, out of where,
/// and how often every club passed on him.
pub(crate) fn came_from(w: &World, i: usize) -> String {
    let p = &w.people[i];
    let name = pname(w, i);
    let last = crate::world::names::surname_of(&name).to_string();
    let mut offers = p.cal.offers.clone();
    offers.extend(p.cal.early_offers.iter().map(|x| x.0));
    offers.sort_unstable();
    offers.dedup();
    let n = offers.len();
    let first = first_believer(w, i);
    let first_name = first.map(|j| w.program_name(j).to_string());
    let recruit = if p.walk_on {
        format!("{last} walked on, with {}.", if n == 0 { "no scholarship offer".to_string() } else { offer_count(n) })
    } else {
        let s = stars_word(p.stars);
        let only = n == 1 && first_name.is_some();
        match (n, &first_name) {
            (0, _) => format!("{last} was {s} recruit with no scholarship offer."),
            _ if only => {
                format!("{last} was {s} recruit, and {} was his only offer.", first_name.clone().unwrap_or_default())
            }
            (_, Some(f)) => format!("{last} was {s} recruit with {}, and {f} offered him first.", offer_count(n)),
            (_, None) => format!("{last} was {s} recruit with {}.", offer_count(n)),
        }
        .replace("was unrated recruit", "was an unrated recruit")
    };
    if p.stage != Stage::Pro {
        return recruit;
    }
    let school = p.path.last().map(|&j| w.program_name(j).to_string());
    let out = school.map_or_else(String::new, |s| format!(", out of {s}"));
    let draft = match p.pro.as_ref().and_then(|c| c.draft) {
        Some((_, round, pick, _)) => {
            const ORD: [&str; 13] = [
                "", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
                "eleventh", "twelfth",
            ];
            let round = ORD.get(round as usize).map_or_else(|| format!("round {round}"), |r| format!("the {r} round"));
            format!("{name} went in {round}, No. {pick} overall{out}.")
        }
        None => format!("{name} came into the league undrafted{out}."),
    };
    let passed = passed_on(w, i).map_or_else(String::new, |s| format!(" {s}"));
    format!("{draft}{passed} {recruit}")
}

fn offer_count(n: usize) -> String {
    // His offer list keeps his best eight.
    match n {
        1 => "one offer".to_string(),
        8.. => "eight or more offers".to_string(),
        _ => format!("{} offers", words(n)),
    }
}

/// When he is one of your finds: who found him, and when.
fn your_find(w: &World, i: usize) -> Option<String> {
    let id = w.people[i].player.id;
    let f = w.ground.finds.iter().find(|f| f.kid == id)?;
    let you = super::cname(w, f.you as usize);
    if you.is_empty() {
        return None;
    }
    let prog = w.programs.get(f.prog as usize).map(|p| p.name(w.options.names).to_string()).unwrap_or_default();
    let when = format!("{} {}", crate::calendar::text::month_name(f.date.month()), f.date.year());
    let others = match f.offers {
        0 => "before anyone else had".to_string(),
        1 => "when he had one other offer".to_string(),
        n => format!("when he had {} other offers", words(n as usize)),
    };
    let mut s = format!("{you} offered him at {prog} in {when}, as {} recruit, {others}.", stars_word(f.stars));
    if let Some(man) = f.man.filter(|&m| m != f.you) {
        let man = super::cname(w, man as usize);
        if !man.is_empty() {
            s.push_str(&format!(" {man} heard about him first."));
        }
    }
    if f.lost.is_some() {
        s.push_str(" He signed somewhere else.");
    }
    Some(s)
}

/// A rise story opened today: its first line names where he came from,
/// and you when he is your find.
fn opened(w: &mut World, id: u32, i: usize) {
    let mut text = came_from(w, i);
    if let Some(y) = your_find(w, i) {
        text.push(' ');
        text.push_str(&y);
    }
    fact(w, id, text, 2.0);
}

/// Opens and feeds one rise: a new story gets where he came from.
fn rise(w: &mut World, kind: K, r: &Read, weeks_top: i32, college: bool) {
    let subject = s_player(r.id);
    let open = open_id(w, kind, subject);
    // One rise a season: an ended one doesn't come back the same year.
    if open.is_none() && ran(w, kind, subject, None) {
        return;
    }
    let line = week_line(w, r, weeks_top, college);
    let s =
        player_spot(w, kind, r.i).nums([0, r.rank as i32, POS_CODE + r.pos as i32, weeks_top]).fact(line, 3.0).public();
    if let Some(id) = tell(w, s)
        && open.is_none()
    {
        opened(w, id, r.i);
    }
}

/// Each open rise's place at his spot this week, and the weeks he has held
/// the top in a row.
fn update(w: &mut World, kinds: &[K], reads: &[Read], pro: bool) {
    for &kind in kinds {
        for (id, _) in open_of(w, kind) {
            let Some(lead) = w.storylines.get(id).and_then(|s| s.lead_player()) else { continue };
            let Some(i) = pi(w, lead) else { continue };
            if (w.people[i].stage == Stage::Pro) != pro {
                continue;
            }
            let rank = reads.iter().find(|r| r.id == lead).map_or(99, |r| r.rank as i32);
            if let Some(k) = w.storylines.idx(id) {
                let n = &mut w.storylines.open[k].nums;
                n[1] = rank;
                n[3] = if rank == 1 { n[3] + 1 } else { 0 };
            }
        }
    }
}

/// The weeks this man has held the top of an open rise, this week
/// included.
fn weeks_top(w: &World, kind: K, r: &Read) -> i32 {
    if r.rank != 1 {
        return 0;
    }
    open_id(w, kind, s_player(r.id)).and_then(|id| w.storylines.get(id)).map_or(1, |s| s.nums[3].max(1))
}

/// The college season's rises: breakouts, freshmen and walk-ons, at every
/// spot, read against every FBS starter at his.
pub(crate) fn college(w: &mut World) {
    let reads = college_reads(w);
    update(w, &[K::Breakout, K::FreshmanStar, K::WalkOnStar], &reads, false);
    let mut opens: Vec<(K, Read)> = Vec::new();
    for r in &reads {
        let p = &w.people[r.i];
        if !team_of(w, r.i).is_some_and(|t| super::on(w, t)) {
            continue;
        }
        let was_starter = p.player.history.iter().rev().nth(1).is_some_and(|h| h.playing_time == PlayingTime::Starter);
        // A walk-on's rise is told as the walk-on star's, not also as a
        // breakout or a freshman star.
        if p.walk_on {
            if r.rank <= band(r.pos, COLLEGE_WALK_ON) {
                opens.push((K::WalkOnStar, *r));
            }
        } else if crate::world::eligibility::years_done(w, p) == 0 {
            if r.rank <= band(r.pos, COLLEGE_FRESHMAN) {
                opens.push((K::FreshmanStar, *r));
            }
        } else if !was_starter && r.rank <= band(r.pos, COLLEGE_BREAKOUT) {
            opens.push((K::Breakout, *r));
        }
    }
    for (kind, r) in opens {
        let top = weeks_top(w, kind, &r);
        rise(w, kind, &r, top, true);
    }
}

/// NFL rises: breakouts and late-round gems, at every spot.
pub(crate) fn nfl(w: &mut World) {
    let year = w.year;
    let reads = nfl_reads(w);
    update(w, &[K::Breakout, K::LateRoundGem], &reads, true);
    let mut opens: Vec<(K, Read)> = Vec::new();
    for r in &reads {
        let Some(c) = w.people[r.i].pro.as_ref() else { continue };
        let last = c.seasons.iter().rev().find(|s| s.year == year - 1);
        // A late pick's rise is told as the gem, not twice.
        let late = c.draft.is_none_or(|x| x.1 >= 5);
        if late && year - c.first_year <= 2 {
            if r.rank <= band(r.pos, NFL_GEM) {
                opens.push((K::LateRoundGem, *r));
            }
        } else if r.rank <= band(r.pos, NFL_BREAKOUT) && last.is_none_or(|s| s.starts == 0) {
            opens.push((K::Breakout, *r));
        }
    }
    for (kind, r) in opens {
        let top = weeks_top(w, kind, &r);
        rise(w, kind, &r, top, false);
    }
}

/// The story's position, when it was opened on a grade.
pub(crate) fn story_pos(s: &Story) -> Option<Position> {
    let k = s.nums[2] - POS_CODE;
    (0..Position::ALL.len() as i32).contains(&k).then(|| Position::ALL[k as usize])
}

/// Whether a rise held to the season's end: within `HOLD` times its band
/// for a breakout, within its band for a freshman. Stories from older saves
/// (opened on a stat) keep the old rule's ranks.
pub(crate) fn held(w: &World, s: &Story, kind: K) -> bool {
    let rank = s.nums[1];
    if rank <= 0 {
        return false;
    }
    let pro = s.team.is_some_and(|t| t.level() == crate::calendar::Level::Nfl)
        || s.lead_player().and_then(|id| pi(w, id)).is_some_and(|i| w.people[i].stage == Stage::Pro);
    let Some(pos) = story_pos(s) else {
        return rank <= if kind == K::Breakout { 30 } else { 40 };
    };
    let bar = match (kind, pro) {
        (K::Breakout, false) => HOLD * band(pos, COLLEGE_BREAKOUT),
        (K::Breakout, true) => HOLD * band(pos, NFL_BREAKOUT),
        (K::FreshmanStar, _) => band(pos, COLLEGE_FRESHMAN),
        _ => return false,
    };
    rank as usize <= bar
}
