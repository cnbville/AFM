//! Your 53, the practice squad and the waiver wire (lane 10): your cut to
//! 53 (the staff's ranking for whatever you leave open), the four you
//! protect each week, signing players to the squad and up to the 53, and
//! your waiver claims, decided in the league's claim order by the
//! market's own `claims`.

use crate::calendar::{Date, Moment, Weekday, zone};
use crate::same::Same;
use crate::world::World;
use crate::world::character;
use crate::world::clock::hour;
use crate::world::pro::{self, Status, market, money, squad};

use super::Duty;

/// What your cut plan does with a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cut {
    Keep,
    Squad,
    Release,
}

/// Your roster desk.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RosterDesk {
    /// Your cut plan by player id (players you leave out are the staff's call).
    pub plan: Vec<(u32, Cut)>,
    /// The practice squad players you protect this week.
    pub protect: Vec<u32>,
    /// Your waiver claims: (player id, the player you'd let go to make room).
    pub claims: Vec<(u32, Option<u32>)>,
    /// Players put on the wire, with the day (the claim period), league-wide.
    pub wire: Vec<(u32, Date)>,
    /// Men on the wire your staff asked you about (a claim that would let a
    /// starter or a captain go, `pro::market::claims`): it doesn't ask
    /// twice, and passes on him if you leave it.
    pub asked: Vec<u32>,
    /// Your men on the wire you waived to sign back to your practice squad
    /// if no club claims them (`to_squad`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub back: Vec<u32>,
}

/// Whether the final cuts are made: from cutdown's deadline to the end of
/// the season (the football year turns the day after the Super Bowl) a
/// roster changes by the move, on the day, and there is no cut to plan.
pub fn cuts_made(w: &World) -> bool {
    w.now() >= w.dates.cutdown
}

/// Your cut to 53 on cutdown day, when the cutdown is yours: your plan
/// first, then the staff's ranking for every place you left open.
pub(crate) fn seat_cutdown(
    w: &World,
    t: usize,
    keep: &[(usize, f64)],
    league: &pro::CutMarks,
) -> Option<(Vec<usize>, Vec<usize>, Vec<usize>)> {
    // Your plan stands whoever holds the cutdown; the staff fills the rest (SC6).
    if !super::yours(w, t, Duty::Cutdown) && !(super::seat_head_club(w, t) && !w.front_office.roster.plan.is_empty()) {
        return None;
    }
    let plan = &w.front_office.roster.plan;
    let limit = w.rules.nfl_roster as usize;
    let of = |i: usize| plan.iter().find(|x| x.0 == w.people[i].player.id).map(|x| x.1);
    // The staff's own cut, for the places you left open.
    let (staff53, staff_ps, _) = pro::cut_split_at(w, t, keep, league);
    // Sandbox mode's roster limits: every player you keep or mark for the
    // squad stays, past 53 and past the squad's size (the staff still fills
    // only to the real sizes).
    let lifted = super::roster_lifted(w, t);
    let keeps = if lifted { usize::MAX } else { limit };
    let mut chosen: Vec<usize> = keep.iter().map(|x| x.0).filter(|&i| of(i) == Some(Cut::Keep)).take(keeps).collect();
    for &i in staff53.iter().chain(keep.iter().map(|x| &x.0)) {
        if chosen.len() >= limit {
            break;
        }
        if of(i).is_none() && !chosen.contains(&i) {
            chosen.push(i);
        }
    }
    let (places, most) = squad::veteran_places(w.year);
    let mut vets = 0;
    let mut squad_list: Vec<usize> = Vec::new();
    // The one IPP player in his own place passes without the tests and
    // takes no veteran place, as in the staff's cut (`cut_split`).
    let own = |l: &[usize], i: usize| squad::ipp_place(w, i) && !l.iter().any(|&x| squad::ipp_place(w, x));
    let young = |i: usize| squad::squad_eligible(w.people[i].pro.as_ref().unwrap(), w.people[i].player.age);
    let eligible = |l: &[usize], i: usize, vets: usize| {
        let c = w.people[i].pro.as_ref().unwrap();
        own(l, i) || young(i) || (vets < places && c.accrued <= most)
    };
    for &(i, _) in keep {
        if chosen.contains(&i) || of(i) != Some(Cut::Squad) || (!lifted && !squad::cut_room(w, &squad_list, i)) {
            continue;
        }
        if eligible(&squad_list, i, vets) {
            vets += usize::from(!own(&squad_list, i) && !young(i));
            squad_list.push(i);
        }
    }
    for &i in &staff_ps {
        if !squad::cut_room(w, &squad_list, i) {
            continue;
        }
        if !chosen.contains(&i) && of(i).is_none() && !squad_list.contains(&i) && eligible(&squad_list, i, vets) {
            vets += usize::from(!own(&squad_list, i) && !young(i));
            squad_list.push(i);
        }
    }
    let cut: Vec<usize> = keep.iter().map(|x| x.0).filter(|i| !chosen.contains(i) && !squad_list.contains(i)).collect();
    Some((chosen, squad_list, cut))
}

/// Whether a player can go to a practice squad this year.
pub fn squad_ok(w: &World, i: usize) -> bool {
    w.people[i].pro.as_ref().is_some_and(|c| {
        let (places, most) = squad::veteran_places(w.year);
        squad::squad_eligible(c, w.people[i].player.age) || (places > 0 && c.accrued <= most)
    })
}

/// Sets a player's place in your cut plan (None hands him back to the staff).
pub fn set_plan(w: &mut World, id: u32, cut: Option<Cut>) -> Result<(), String> {
    let t = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if w.people[i].pro.as_ref().and_then(|c| c.team) != Some(t) {
        return Err("He isn't yours.".into());
    }
    // A plan made in season once waited for next year's cutdown, with nothing
    // on the page to say so (screen gaps read, gap 15).
    if cuts_made(w) {
        return Err("The final cuts are made. In season, release him today on Roster moves.".into());
    }
    if cut == Some(Cut::Squad) && !squad_ok(w, i) {
        return Err("He has too many seasons for the practice squad.".into());
    }
    let lifted = super::roster_lifted(w, t);
    let plan = &mut w.front_office.roster.plan;
    plan.retain(|x| x.0 != id);
    if let Some(c) = cut {
        plan.push((id, c));
    }
    let keeps = plan.iter().filter(|x| x.1 == Cut::Keep).count();
    if keeps > w.rules.nfl_roster as usize && !lifted {
        plan.retain(|x| x.0 != id);
        return Err(format!("You already keep {} players: release one first.", keeps - 1));
    }
    Ok(())
}

/// The squad players you protect this week, when the squad is yours.
pub(crate) fn protected(w: &World, t: usize) -> Option<Vec<u32>> {
    let mine = &w.front_office.roster.protect;
    (super::yours(w, t, Duty::PracticeSquad) || super::seat_head_club(w, t) && !mine.is_empty()).then(|| mine.clone())
}

/// Protects (or stops protecting) a squad player: four a week from 2020.
pub fn set_protect(w: &mut World, id: u32, on: bool) -> Result<(), String> {
    let year = w.year;
    let n = squad::protected_count(year);
    if n == 0 {
        return Err("Squad players can't be protected before 2020.".into());
    }
    let r = &mut w.front_office.roster.protect;
    r.retain(|&x| x != id);
    if on {
        if r.len() >= n {
            return Err(format!("You protect {n} already."));
        }
        r.push(id);
    }
    Ok(())
}

/// Why a man good enough for another club's 53 won't sign to your squad.
fn turns_down(w: &World, o: usize) -> String {
    format!("He won't sign to a practice squad: the {} would have him on their 53.", w.nfl[o].name)
}

/// Signs a free agent to your practice squad for the weeks left. A man
/// another club would have on its 53 says no.
pub fn sign_to_squad(w: &mut World, id: u32) -> Result<String, String> {
    let t = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let year = w.year;
    let d = w.today;
    let size = squad::squad_size(w, t);
    if size == 0 {
        return Err("There are no practice squads in this era.".into());
    }
    if d < w.dates.cutdown.date || d > w.dates.super_bowl {
        return Err("Practice squads run from cutdown day to the end of the season.".into());
    }
    let c = w.people[i].pro.as_ref().ok_or("Not a pro.")?;
    if c.status != Status::FreeAgent || c.on_waivers {
        return Err("He isn't a free agent.".into());
    }
    if !squad::squad_room(w, t, i) {
        return Err("He isn't eligible for your squad (seasons, or no veteran place left).".into());
    }
    if let Some(o) = market::wanted(w, i, t) {
        return Err(turns_down(w, o));
    }
    if !super::roster_lifted(w, t) && pro::count(w, t, Status::PracticeSquad) >= size {
        return Err(format!("Your squad is full ({size})."));
    }
    let terms = money::Terms::flat(1, pro::pay::squad_season(w, t));
    let mut deal = money::build(t, money::Kind::PracticeSquad, year, &terms);
    pro::pay::in_season(w, &mut deal, d);
    let name = pro::possessive(w.nfl[t].name);
    let today = w.today;
    let p = &mut w.people[i];
    let c = p.pro.as_mut().unwrap();
    c.team = Some(t);
    c.status = Status::PracticeSquad;
    c.contract = Some(deal);
    c.ps_seasons += 1;
    c.weeks_unsigned = 0;
    if c.teams.last() != Some(&t) {
        c.arrive(t, today);
        c.new_team = true;
    }
    let age = p.row_age();
    p.note(format!("Signed to the {name} practice squad at {age}."));
    w.clubs[t].roster.push(i);
    // The stories there about his position hear it (sanity check J3).
    crate::world::storylines::decided::joined(
        w,
        crate::world::folk::Team::Nfl(t),
        i,
        crate::world::storylines::decided::How::Squad,
    );
    let pname = w.people[i].name.clone();
    let text = format!("Signed {pname} to the practice squad.");
    super::note(w, text.clone(), Some(id));
    Ok(text)
}

/// How your player would leave today: over the waiver wire, where any club
/// can take him and his contract, or free to sign anywhere at once (a
/// veteran of four credited seasons before the trade deadline, a practice
/// squad player always).
pub fn over_waivers(w: &World, i: usize) -> bool {
    market::waivable(w, i, w.today)
}

/// What sending one of your 53 to your practice squad today would do, or
/// why it can't be done: he is let go first, as the rules have it, and
/// signs back once no club has claimed him.
pub fn to_squad_words(w: &World, id: u32) -> Result<String, String> {
    let t = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let c = w.people[i].pro.as_ref().ok_or("Not a pro.")?;
    if c.team != Some(t) || c.status != Status::Roster {
        return Err("He isn't on your 53.".into());
    }
    if !cuts_made(w) || w.today > w.dates.super_bowl {
        return Err("Practice squads run from cutdown day to the end of the season.".into());
    }
    if c.out_weeks > 0 {
        return Err("He's hurt: release him with a settlement, or put him on injured reserve.".into());
    }
    let size = squad::squad_size(w, t);
    if size == 0 {
        return Err("There are no practice squads in this era.".into());
    }
    if !squad::squad_room(w, t, i) {
        return Err("He has too many seasons for the practice squad, or its veteran places are full.".into());
    }
    // A place is held for every man you waived to bring back.
    let lifted = super::roster_lifted(w, t);
    if !lifted && pro::count(w, t, Status::PracticeSquad) + w.front_office.roster.back.len() >= size {
        return Err(format!("Your squad is full ({size})."));
    }
    let wanted = market::wanted(w, i, t);
    Ok(if over_waivers(w, i) {
        let mut text = "He goes on waivers today. If no club claims him by 4 PM ET tomorrow, he signs to your practice squad; a club that claims him keeps him, on his contract.".to_string();
        if wanted.is_some() {
            text += " Your pro scouts think another club would have him on its 53: don't count on getting him back.";
        }
        text
    } else if let Some(o) = wanted {
        return Err(turns_down(w, o));
    } else {
        "He has the seasons to skip waivers: he's released and signs to your practice squad today.".to_string()
    })
}

/// Sends one of your 53 to your practice squad: released today, he signs
/// back at once if he skips waivers, else when he clears them (`day`).
pub fn to_squad(w: &mut World, id: u32) -> Result<String, String> {
    to_squad_words(w, id)?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let name = w.people[i].name.clone();
    super::nfl::release(w, id, false)?;
    if w.people[i].pro.as_ref().is_some_and(|c| c.on_waivers) {
        w.front_office.roster.back.push(id);
        return Ok(format!(
            "{name} is on waivers. If no club claims him by 4 PM ET tomorrow, he signs to your practice squad."
        ));
    }
    sign_to_squad(w, id)
}

/// Signs one of your squad players up to the 53 (a minimum deal through
/// next season, as most are).
pub fn sign_up(w: &mut World, id: u32) -> Result<String, String> {
    let t = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let year = w.year;
    let c = w.people[i].pro.as_ref().ok_or("Not a pro.")?;
    if c.team != Some(t) || c.status != Status::PracticeSquad {
        return Err("He isn't on your practice squad.".into());
    }
    let limit = roster_limit(w);
    if !super::roster_lifted(w, t) && pro::count(w, t, Status::Roster) >= limit {
        return Err(format!("Your roster is at {limit}: release someone first."));
    }
    let apy = money::minimum(year, c.credited);
    if money::cap_books(year)
        && !super::cap_lifted(w, t)
        && pro::cap_room(w, t, year) < apy * pro::pay::share_left(w, w.today)
    {
        return Err("No cap room for the minimum.".into());
    }
    let mut deal = money::build(t, money::Kind::Veteran, year, &money::Terms::flat(2, apy));
    pro::pay::in_season(w, &mut deal, w.today);
    pro::pay::replaced(w, i, w.today);
    let p = &mut w.people[i];
    let c = p.pro.as_mut().unwrap();
    c.status = Status::Roster;
    c.contract = Some(deal);
    let age = p.row_age();
    p.note(format!("Signed up from the practice squad to the 53 at {age}."));
    w.market.year_mut(year).signed_up += 1;
    let pname = w.people[i].name.clone();
    let text = format!("Signed {pname} up to the 53.");
    super::note(w, text.clone(), Some(id));
    Ok(text)
}

/// Marks a player put on the wire today (every club's), so a career can
/// see him for the claim period.
pub(crate) fn waived(fo: &mut super::FrontOffice, id: u32, d: Date) {
    fo.roster.wire.retain(|x| x.1.days_to(d) <= 2 && x.0 != id);
    fo.roster.wire.push((id, d));
}

/// The players waived today: in a career they wait a day on the wire, as
/// the real claim period (till 4 p.m. the next day) has it.
pub(crate) fn held_on_wire(w: &World, d: Date) -> Vec<u32> {
    if w.career.is_none() || super::club(w).is_none() {
        return Vec::new();
    }
    w.front_office.roster.wire.iter().filter(|x| x.1 == d).map(|x| x.0).collect()
}

/// Your claim on a waived player, when it is your turn in the order:
/// Some(the player you let go) if you claimed him and can take his deal.
pub(crate) fn seat_claim(w: &World, t: usize, i: usize, limit: usize) -> Option<Option<usize>> {
    let id = w.people[i].player.id;
    let &(_, drop) = w.front_office.roster.claims.iter().find(|x| x.0 == id)?;
    let year = w.year;
    let cost = w.people[i].pro.as_ref()?.contract.as_ref().map_or(0.0, |k| k.cap_hit(year));
    if money::cap_books(year) && !super::cap_lifted(w, t) && pro::cap_room(w, t, year) < cost {
        return None;
    }
    let full = !super::roster_lifted(w, t) && pro::count(w, t, Status::Roster) >= limit;
    let drop =
        drop.and_then(|d| super::index_of(w, d)).filter(|&j| w.people[j].pro.as_ref().and_then(|c| c.team) == Some(t));
    if full && drop.is_none() {
        return None;
    }
    Some(if full { drop } else { None })
}

/// When a claim on a man on the wire is decided: 4 PM ET the day after he
/// was waived, as the real claim period has it (`held_on_wire`,
/// `pro::market::claims`), or the next 4 PM when the desk has no day for
/// him.
pub fn claim_due(w: &World, id: u32) -> Moment {
    let at = |d: Date| zone::moment(d, hour::DEADLINE);
    if let Some(&(_, d)) = w.front_office.roster.wire.iter().find(|x| x.0 == id) {
        return at(d.add(1));
    }
    let today = at(w.today);
    if w.now() < today { today } else { at(w.today.add(1)) }
}

/// When a change to the squad players you protect takes hold: the next
/// Tuesday's moves (11 AM ET), when other clubs sign squad players to their
/// 53 (`pro::squad::poach`), from cutdown day to the Super Bowl. None once
/// the season is over: squads form again at the next cutdown.
pub fn protect_from(w: &World) -> Option<Moment> {
    let now = w.now();
    let mut d = w.today.max(w.dates.cutdown.date);
    while d <= w.dates.super_bowl {
        let at = zone::moment(d, hour::WIRE);
        if d.weekday() == Weekday::Tue && at > now {
            return Some(at);
        }
        d = d.add(1);
    }
    None
}

/// Puts in (or takes back) a waiver claim.
pub fn claim(w: &mut World, id: u32, drop: Option<u32>, on: bool) -> Result<(), String> {
    let _t = super::club(w).ok_or("You don't run an NFL club.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    if on && !w.people[i].pro.as_ref().is_some_and(|c| c.on_waivers) {
        return Err("He isn't on waivers.".into());
    }
    w.front_office.roster.claims.retain(|x| x.0 != id);
    if on {
        w.front_office.roster.claims.push((id, drop));
    }
    Ok(())
}

/// The desk's day: claims on players who left the wire are done; the cut
/// plan is cleared once the cutdown has passed (every day after it, so a
/// plan a save filed in season for next year's goes too), and the men you
/// waived to bring back sign to your squad once they clear.
pub(crate) fn day(w: &mut World, d: Date) {
    if d > w.dates.cutdown.date {
        w.front_office.roster.plan.clear();
    }
    bring_back(w, d);
    // An ask about a man who has left the wire is done.
    if !w.front_office.roster.asked.is_empty() {
        let asked = std::mem::take(&mut w.front_office.roster.asked);
        let at = super::indices(w, &asked);
        w.front_office.roster.asked = asked
            .into_iter()
            .filter(|id| at.get(id).is_some_and(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.on_waivers)))
            .collect();
    }
    let ids: Vec<u32> = w.front_office.roster.claims.iter().map(|x| x.0).collect();
    if ids.is_empty() {
        return;
    }
    let at = super::indices(w, &ids);
    let t = super::club(w);
    let mut told: Vec<(usize, String)> = Vec::new();
    let mut keep: Vec<(u32, Option<u32>)> = Vec::new();
    for (id, drop) in w.front_office.roster.claims.clone() {
        let Some(&i) = at.get(&id) else { continue };
        let c = w.people[i].pro.as_ref();
        if c.is_some_and(|c| c.on_waivers) {
            keep.push((id, drop));
            continue;
        }
        let name = w.people[i].name.clone();
        let won = t.is_some() && c.and_then(|c| c.team) == t;
        told.push((
            i,
            if won {
                format!("Your claim on {name} came through: he's yours.")
            } else {
                match c.and_then(|c| c.team) {
                    Some(o) => format!("The {} were ahead of you in the order and claimed {name}.", w.nfl[o].name),
                    None => format!("{name} cleared waivers: your claim lapsed."),
                }
            },
        ));
    }
    w.front_office.roster.claims = keep;
    for (i, text) in told {
        let id = w.people[i].player.id;
        super::note(w, text.clone(), Some(id));
        super::tell_about(w, d, text, false, &[i]);
    }
}

/// The men you waived to sign back to your squad who have left the wire:
/// one no club claimed signs, and you hear how each went.
fn bring_back(w: &mut World, d: Date) {
    if w.front_office.roster.back.is_empty() {
        return;
    }
    let back = std::mem::take(&mut w.front_office.roster.back);
    let at = super::indices(w, &back);
    let mut wait = Vec::new();
    for id in back {
        let Some(&i) = at.get(&id) else { continue };
        let Some(c) = w.people[i].pro.as_ref() else { continue };
        // You run another club now: he was your old one's to bring back.
        if c.former != super::club(w) {
            continue;
        }
        if c.on_waivers {
            wait.push(id);
            continue;
        }
        let name = w.people[i].name.clone();
        let text = match c.team {
            Some(o) => {
                format!("The {} claimed {name} off waivers: he won't be back on your practice squad.", w.nfl[o].name)
            }
            None => match sign_to_squad(w, id) {
                Ok(_) => format!("{name} cleared waivers and signed to your practice squad."),
                Err(why) => format!("{name} cleared waivers but didn't sign to your practice squad: {why}"),
            },
        };
        super::tell_about(w, d, text, false, &[i]);
    }
    w.front_office.roster.back = wait;
}

/// Your staff's ranking for the cut (best first, with each player's
/// score) and the cut it would make: (ranking, the 53, the squad).
pub fn staff_cut(w: &World, t: usize) -> (Vec<(usize, f64)>, Vec<usize>, Vec<usize>) {
    let keep = pro::cut_scores(w, t);
    let (a, b, _) = pro::cut_split(w, t, &keep);
    (keep, a, b)
}

/// The men how they work in the week moves in your staff's cut, each with
/// the reason in words: where the same cut without it would put them
/// elsewhere (`character::stays`).
pub fn by_work(w: &World, t: usize, keep: &[(usize, f64)]) -> Vec<(usize, &'static str)> {
    let mut bare: Vec<(usize, f64)> = keep.iter().map(|&(i, s)| (i, s - character::stays(w, t, i))).collect();
    bare.sort_by(|a, b| b.1.same_cmp(&a.1));
    let (now, without) = (pro::cut_split(w, t, keep), pro::cut_split(w, t, &bare));
    let place = |x: &(Vec<usize>, Vec<usize>, Vec<usize>), i: usize| match (x.0.contains(&i), x.1.contains(&i)) {
        (true, _) => 2,
        (_, true) => 1,
        _ => 0,
    };
    keep.iter()
        .filter_map(|&(i, _)| match place(&now, i).cmp(&place(&without, i)) {
            std::cmp::Ordering::Greater => Some((i, "The way he works every day earns him the place.")),
            std::cmp::Ordering::Less => Some((i, "Men who work harder took the place.")),
            std::cmp::Ordering::Equal => None,
        })
        .collect()
}

/// The roster limit today for your moves: 90 from the football year's
/// start (the day after the Super Bowl: reserve/future deals count) to the
/// cutdown, 53 in the season.
pub fn roster_limit(w: &World) -> usize {
    if w.today < w.dates.cutdown.date { w.rules.nfl_offseason as usize } else { w.rules.nfl_roster as usize }
}

/// Where your club stands in today's waiver order (1 is first).
pub fn waiver_place(w: &World, t: usize) -> Option<usize> {
    pro::market::waiver_order(w, w.today).iter().position(|&x| x == t).map(|k| k + 1)
}

/// Players a club holds with a status.
pub fn count(w: &World, t: usize, s: Status) -> usize {
    pro::count(w, t, s)
}
