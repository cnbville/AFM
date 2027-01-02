//! A booster's hand (leverage lane LV7, `docs/design/leverage.md`, "Factors
//! by kind"): what a booster or a high school's booster club president holds
//! when he talks with you, the head coach of his team. Before this every
//! booster's card said only "you give money to his program", so the program's
//! biggest giver with the athletic director's ear and a coach on the hot seat
//! talked like a man with one gift among many, and a small giver could talk
//! like he owned the place.
//!
//! What rides on it is his money and what it buys him, and he decides it; in
//! the locker room test (`backers`) it is his pass, and you decide it. His
//! case is his standing to push: what he has given, your record here, your
//! word to him and how sold he is on you. His way out is his other school and
//! where else his money can go; yours, the other donors who give on his
//! level. A break costs the program his share of the collective's money, a
//! pledge he could hold back, his circle's money and, when he has paid
//! recruits under the table, the risk it comes out. The drive's clock, his
//! pull with the people above you and your seat (a program caught with
//! boosters paying keeps them at arm's length), and his own needs (his kids
//! on your team, his school, what only you can give him) count too. The
//! shared parts (a fair challenge, respect) are `leverage`'s; his stance is
//! his own (his money is his to give, not a job you decide).
//!
//! Every fact is one he'd know, in the second person, in words: no dollar
//! figure and no hidden value (his wealth is read only against other donors').
//! Every size is Claude's (proposed, not confirmed).

use super::super::Them;
use super::super::makeup::{self, Makeup};
use super::super::wants::WantKind;
use super::leverage::{
    CASE_BAR, Decides, Factor, Frame, HAND_BAR, Hand, Leverage, NEEDS_BY, Part, RECORD_BOTTOM, RECORD_TOP, SEAT_HOT,
    push, sum,
};
use super::stakes;
use crate::same::Same;
use crate::world::World;
use crate::world::capital::donors::{self, Donor};
use crate::world::capital::drive::{self, Stage};
use crate::world::folk::cast::{self, CastRef, Role, Want};
use crate::world::folk::scene::Scene;
use crate::world::folk::talks::PromiseTo;
use crate::world::folk::{Team, backers, facts};
use crate::world::infractions::{Org, Party};
use crate::world::program::NilTrend;
use crate::world::staff::hot_seat;

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed.

/// His gift gives him a voice: the program's top booster's (its biggest
/// giver, or the first of its boosters), and the booster club's president.
pub const GIFT_BY: f32 = 0.5;
/// His payments to recruits came out (the world cuts a payer off for
/// good, `infractions::acts::payers`).
pub const CUT_OFF_BY: f32 = 1.5;
/// Your record here: a winning share at or over `leverage::RECORD_TOP` cuts
/// his case, at or under `leverage::RECORD_BOTTOM` makes it.
pub const RESULTS_BY: f32 = 0.5;
/// You broke your word to him; he heard you broke it to a friend of his.
pub const WORD_BY: f32 = 0.5;
pub const HEARD_BY: f32 = 0.25;
/// How sold he is on you, once you've met (his warmth toward you, 0-1):
/// sold at or over, not sold at or under.
pub const SOLD: f32 = 0.75;
pub const UNSOLD: f32 = 0.35;
pub const WARM_BY: f32 = 0.5;
/// His other school's pull on his giving: this share or more counts more.
pub const ALSO_MUCH: f32 = 0.3;
pub const ALSO_BY: f32 = 0.5;
pub const ALSO_SOME_BY: f32 = 0.25;
/// While a drive is open, his lean to the players' money or to buildings
/// this far from even (-1 to 1) is somewhere else his money can go.
pub const LEAN_FAR: f32 = 0.4;
pub const LEAN_BY: f32 = 0.25;
/// Other donors here who could give what he gives.
pub const PEERS_MANY: usize = 3;
pub const PEERS_BY: f32 = 0.5;
/// The collective's money falling, or a big giver gone.
pub const DRYING_BY: f32 = 0.25;
/// His money against the collective's: the biggest single giver, a big
/// share at or over `SHARE_BIG`, a small one under `SHARE_SMALL`.
pub const POT_TOP_BY: f32 = 1.0;
pub const SHARE_BIG: f64 = 0.12;
pub const POT_BIG_BY: f32 = 0.5;
pub const SHARE_SMALL: f64 = 0.06;
pub const POT_SMALL_BY: f32 = 0.25;
/// A pledge with this share or more still to come, and what it counts.
pub const PLEDGE_MOST: f64 = 0.5;
pub const PLEDGE_BY: f32 = 0.5;
pub const PLEDGE_SOME_BY: f32 = 0.25;
/// An old-money circle follows his lead.
pub const CIRCLE_BY: f32 = 0.25;
/// Payments to recruits under the table inside the NCAA's four years: made
/// under the last staff, made on your watch, and his own fear of it.
pub const PAID_YEARS: i32 = 4;
pub const PAID_BY: f32 = 0.5;
pub const PAID_YOURS_BY: f32 = 0.75;
pub const EXPOSED_BY: f32 = 0.25;
/// A high school: the booster club's money, a local booster's.
pub const CLUB_BY: f32 = 0.5;
pub const HS_GIFT_BY: f32 = 0.25;
/// The drive counting on his lead gift.
pub const LEAD_BY: f32 = 0.5;
/// His pull with the people above you: the biggest giver's, anyone else's.
pub const PULL_BY: f32 = 0.5;
pub const PULL_SMALL_BY: f32 = 0.25;
/// Your seat: hot, or safe on a winning record; a new man's backing.
pub const SEAT_BY: f32 = 0.5;
pub const NEW_BY: f32 = 0.25;
/// The program caught with boosters paying recruits inside the NCAA's four
/// years: the people above you keep boosters at arm's length.
pub const CAUGHT_BY: f32 = 0.25;
/// His kids play for you (a booster club's president).
pub const KIDS_BY: f32 = 0.5;
/// His bond with the school at or over this: he'd never walk away.
pub const HOME: f32 = 0.85;

// ---------------------------------------------------------------------------
// The read.

/// A booster or a booster club's president: his hand when he talks with you,
/// the head coach of his team. None for anyone else, another team's booster,
/// or an assistant's talk (the head coach is the one his money and his pull
/// work on).
pub fn read(w: &World, s: Option<&Scene>, r: CastRef, term: u16) -> Option<Leverage> {
    if !matches!(r.role, Role::Booster | Role::ClubPresident) {
        return None;
    }
    let team = Team::seat(w)?;
    if r.team != team || !matches!(team, Team::College(_) | Team::High(_)) || stakes::your_role(w) != "head coach" {
        return None;
    }
    let c = cast::get(w, r);
    if c.term != term {
        return None;
    }
    let b = c.booster.as_ref()?;
    let you = makeup::your_coach(w)?;
    let pass = s.is_some_and(backers::is_pass_test);
    let club = r.role == Role::ClubPresident;
    let college = matches!(team, Team::College(_));
    let nil = matches!(team, Team::College(p) if w.programs.get(p).is_some_and(|pr| crate::world::ncaa::nil_open(pr, w.year)));
    let donor = donors::of_booster(w, r, term).and_then(|id| w.capital.donor(id));
    let paid = donor.map_or(Paid::None, |d| paid(w, team, d.id, you));
    let rec = record(w, team, you);
    let caught = caught(w, team);
    let stake = if pass {
        "your pass: the run of the building, the sideline and the locker room"
    } else if club {
        "the booster club's money and what it buys the team"
    } else if nil {
        "your money: what you give the program and its collective, and what it buys you"
    } else {
        "your money: what you give the program, and what it buys you"
    };
    let mut f: Vec<Factor> = Vec::new();
    case(w, r, term, b, club, college, donor, paid, you, rec, &mut f);
    let case_hand = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    if let Some(d) = donor {
        way_out(w, team, d, nil, &mut f);
        your_way_out(w, team, d, nil, &mut f);
    }
    cost(w, team, b, club, nil, donor, paid, &mut f);
    if let Some(d) = donor {
        clock(w, team, d, &mut f);
    }
    say(w, b, you, rec, caught, &mut f);
    needs(b, club, college, donor, paid, &mut f);
    let all = Hand::of(sum(&f, None), HAND_BAR);
    Some(Leverage {
        him: Them::Cast(r, term),
        stake: stake.into(),
        decides: if pass { Decides::You } else { Decides::Him },
        // His pass is in your hands now; his money never is.
        on_the_line: pass,
        case: case_hand,
        hand: all,
        factors: f,
        // His standing with you and the program: the booster's own stance
        // and case heading (`stance`, `case_head`) take the card's words.
        frame: Frame::Job,
    })
}

/// A booster or a booster club's president, by how the talks hold him.
pub fn is_booster(him: Them) -> bool {
    matches!(him, Them::Cast(r, _) if matches!(r.role, Role::Booster | Role::ClubPresident))
}

/// Your record with this team since you took over: wins, losses and the
/// seasons you finished here (this season's games so far count until its
/// row is written).
fn record(w: &World, team: Team, you: usize) -> (u32, u32, u32) {
    let rows = facts::seasons(w, team, 100);
    let mine: Vec<&facts::Season> = rows.iter().filter(|s| s.coach == Some(you)).collect();
    let (mut wins, mut losses) = mine.iter().fold((0, 0), |a, s| {
        let (x, y) = facts::his_row(w, team, you, s);
        (a.0 + x, a.1 + y)
    });
    if !rows.iter().any(|s| s.year == w.dates.season) {
        let (a, b) = facts::coach_record(w, team, you);
        wins += a;
        losses += b;
    }
    (wins, losses, mine.len() as u32)
}

/// His payments to recruits under the table at your program, as he knows
/// them: none, found out (the world cuts a payer off for good), or still
/// hidden inside the NCAA's four years, under the last staff or on your
/// watch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Paid {
    None,
    Found,
    Hidden { yours: bool },
}

fn paid(w: &World, team: Team, id: u32, you: usize) -> Paid {
    let Team::College(p) = team else { return Paid::None };
    let mine: Vec<_> =
        w.infractions.acts.iter().filter(|a| a.by == Party::Donor(id) && a.at == Org::Program(p)).collect();
    if mine.iter().any(|a| a.case.is_some() || a.out.is_some()) {
        return Paid::Found;
    }
    let hidden: Vec<_> = mine.iter().filter(|a| w.year - a.year < PAID_YEARS).collect();
    if hidden.is_empty() {
        return Paid::None;
    }
    Paid::Hidden { yours: hidden.iter().any(|a| a.head == Some(you)) }
}

/// Your program caught with boosters paying recruits, in a case opened
/// inside the NCAA's four years.
fn caught(w: &World, team: Team) -> bool {
    let Team::College(p) = team else { return false };
    w.infractions.cases.iter().any(|c| {
        c.at == Org::Program(p)
            && w.year - c.year < PAID_YEARS
            && c.acts.iter().any(|&k| {
                w.infractions.acts.get(k as usize).is_some_and(|a| matches!(a.by, Party::Booster(_) | Party::Donor(_)))
            })
    })
}

/// His gift in his own words: the program's gift lists keep the third
/// person.
fn gift(words: &str) -> String {
    words.replace("his name", "your name")
}

/// His case: what he has given, your record here, your word to him and how
/// sold he is on you.
#[allow(clippy::too_many_arguments)]
fn case(
    w: &World,
    r: CastRef,
    term: u16,
    b: &cast::BoosterInfo,
    club: bool,
    college: bool,
    donor: Option<&Donor>,
    paid: Paid,
    you: usize,
    rec: (u32, u32, u32),
    f: &mut Vec<Factor>,
) {
    if paid == Paid::Found {
        push(
            f,
            Part::Case,
            -CUT_OFF_BY,
            "your payments to recruits came out: whatever you've given, you have no standing to push here now",
        );
    } else if club {
        push(
            f,
            Part::Case,
            GIFT_BY,
            "you run the booster club: its money pays for the team's meals, travel and equipment, and that gives you a voice here",
        );
    } else if college && (b.big || r.slot == 0) {
        push(f, Part::Case, GIFT_BY, format!("you gave {}, and it gives you a voice here", gift(&b.gift)));
    } else {
        push(f, Part::Case, 0.0, format!("you gave {}", gift(&b.gift)));
    }
    let (wins, losses, _) = rec;
    if wins + losses == 0 {
        push(f, Part::Case, 0.0, "he hasn't coached a game here yet, so there's nothing to judge him on");
    } else {
        let share = wins as f32 / (wins + losses) as f32;
        let by = if share >= RECORD_TOP {
            -RESULTS_BY
        } else if share <= RECORD_BOTTOM {
            RESULTS_BY
        } else {
            0.0
        };
        push(f, Part::Case, by, format!("the team is {wins}-{losses} since he took over"));
    }
    // Your word to him, then what he heard from his circle, then how sold
    // he is on you: one reason, the one that explains the rest.
    let to = PromiseTo::Cast(r, term);
    let bond = donor.and_then(|d| d.bond(you as u32));
    let broken =
        w.folk.promises.iter().any(|p| p.to == to && p.kept == Some(false)) || bond.is_some_and(|x| x.broken > 0);
    if broken {
        push(f, Part::Case, WORD_BY, "he broke his word to you");
    } else if bond.is_some_and(|x| x.heard > 0) {
        push(f, Part::Case, HEARD_BY, "your friends say he broke his word to one of them");
    } else if let Some(x) = bond.filter(|x| x.met > 0) {
        if x.warmth >= SOLD {
            push(f, Part::Case, -WARM_BY, "you're sold on him and what he's building");
        } else if x.warmth <= UNSOLD {
            push(f, Part::Case, WARM_BY, "you aren't sold on him");
        }
    }
}

/// His way out: his other school, and where else his money can go while a
/// drive is open.
fn way_out(w: &World, team: Team, d: &Donor, nil: bool, f: &mut Vec<Factor>) {
    let Team::College(p) = team else { return };
    if let Some(q) = d.also.filter(|&q| q as usize != p && (q as usize) < w.programs.len()) {
        let by = if d.also_pull >= ALSO_MUCH { ALSO_BY } else { ALSO_SOME_BY };
        push(
            f,
            Part::WayOut,
            by,
            format!("you give to {} too, and more of your money could go there", w.program_name(q as usize)),
        );
    }
    if nil && drive::open_drive(&w.capital, p).is_some() {
        if d.nil_lean <= -LEAN_FAR {
            push(
                f,
                Part::WayOut,
                LEAN_BY,
                "you'd rather your money go to the players through the collective than into a building, and you can put it there",
            );
        } else if d.nil_lean >= LEAN_FAR {
            push(
                f,
                Part::WayOut,
                LEAN_BY,
                "you'd rather your money go into a building than into the collective, and you can put it there",
            );
        }
    }
}

/// Your way out as he sees it: other donors who give on his level, and the
/// collective's money falling.
fn your_way_out(w: &World, team: Team, d: &Donor, nil: bool, f: &mut Vec<Factor>) {
    let Team::College(p) = team else { return };
    let peers = w
        .capital
        .donors
        .iter()
        .filter(|x| x.alive() && x.home == p as u32 && x.id != d.id && x.capacity >= d.capacity)
        .count();
    if peers >= PEERS_MANY {
        push(f, Part::YourWayOut, -PEERS_BY, "other donors here give on your level, and the program can lean on them");
    } else if peers == 0 {
        push(f, Part::YourWayOut, PEERS_BY, "no one else here gives on your level");
    }
    if matches!(w.programs[p].collective.trend, NilTrend::Falling | NilTrend::BoosterLeft) {
        let what = if nil { "the collective's money" } else { "the program's booster money" };
        push(f, Part::YourWayOut, DRYING_BY, format!("{what} has been falling, so every dollar counts"));
    }
}

/// What a break costs the program: his share of the collective's money, a
/// pledge he could hold back, his circle's money, and payments that could
/// come out; at a high school, what the booster club's money pays for.
#[allow(clippy::too_many_arguments)]
fn cost(
    w: &World,
    team: Team,
    b: &cast::BoosterInfo,
    club: bool,
    nil: bool,
    donor: Option<&Donor>,
    paid: Paid,
    f: &mut Vec<Factor>,
) {
    let p = match team {
        Team::College(p) => p,
        _ => {
            if club {
                push(
                    f,
                    Part::Cost,
                    CLUB_BY,
                    "the booster club's money pays for what the district won't: without it, the team goes without",
                );
            } else {
                push(f, Part::Cost, HS_GIFT_BY, "your money pays for things the district won't");
            }
            return;
        }
    };
    let what = if nil { "the collective's money" } else { "the program's booster money" };
    let pot = w.programs[p].collective.boosters();
    if b.big {
        push(
            f,
            Part::Cost,
            POT_TOP_BY,
            if nil {
                "you're the collective's biggest single giver: without your money, the program feels it"
            } else {
                "you're the program's biggest single giver: without your money, it feels it"
            },
        );
    } else if pot > 0.0 && b.yearly > 0.0 {
        let share = b.yearly / pot;
        if share >= SHARE_BIG {
            push(f, Part::Cost, POT_BIG_BY, format!("you give a big share of {what}"));
        } else if share < SHARE_SMALL {
            push(f, Part::Cost, -POT_SMALL_BY, format!("what you give is a small part of {what}"));
        }
    }
    let Some(d) = donor else { return };
    // The money he promised and hasn't paid: the most still to come.
    if let Some(x) = w
        .capital
        .pledges
        .iter()
        .filter(|x| x.donor == d.id && x.program == p as u32 && x.open() && x.total > 0.0)
        .max_by(|a, b| a.left().same_cmp(&b.left()))
    {
        let room = x.room.and_then(|k| donors::ROOMS.get(k as usize)).map_or_else(
            || if x.drive != 0 { "the drive".to_string() } else { "the program".to_string() },
            |r| format!("the {r}"),
        );
        let most = x.left() / x.total >= PLEDGE_MOST;
        push(
            f,
            Part::Cost,
            if most { PLEDGE_BY } else { PLEDGE_SOME_BY },
            format!(
                "you've pledged money to {room}, and {} of it is still to come: you could hold the rest back",
                if most { "most" } else { "some" }
            ),
        );
    }
    if let Some(c) = d.in_circle().and_then(|c| w.capital.circle(c)).filter(|c| c.old) {
        push(f, Part::Cost, CIRCLE_BY, format!("your friends in {} give here too, and they follow your lead", c.name));
    }
    if let Paid::Hidden { yours } = paid {
        let (by, whose) = if yours {
            (
                PAID_YOURS_BY,
                ", on his watch: crossing you could bring it out, and it would cost his program scholarships and bowl games and could put his own name in it",
            )
        } else {
            (PAID_BY, ": crossing you could bring it out, and it would cost the program scholarships and bowl games")
        };
        push(
            f,
            Part::Cost,
            by,
            format!(
                "you've paid recruits who signed here under the table{whose}. It's your secret: you'd never say a word of it to him, or hint at it"
            ),
        );
    }
}

/// The clock: the drive in its quiet or public phase, counting on his lead
/// gift, before he has pledged to it.
fn clock(w: &World, team: Team, d: &Donor, f: &mut Vec<Factor>) {
    let Team::College(p) = team else { return };
    let Some(k) = drive::open_drive(&w.capital, p) else { return };
    let x = &w.capital.drives[k];
    if !matches!(x.stage, Stage::Quiet | Stage::Public) || !x.lead.contains(&d.id) {
        return;
    }
    if w.capital.pledges.iter().any(|q| q.donor == d.id && q.drive == x.id) {
        return;
    }
    push(
        f,
        Part::Clock,
        LEAD_BY,
        format!(
            "the drive for the new {} is in {}, and it's counting on a lead gift from you",
            x.kind,
            x.stage.words()
        ),
    );
}

/// Others with a say: the people above you he has the ear of, and your
/// seat. A hot seat makes their ear his weapon; a safe one, a new man's
/// backing, takes it away. A program caught with boosters paying keeps
/// them at arm's length.
fn say(w: &World, b: &cast::BoosterInfo, you: usize, rec: (u32, u32, u32), caught: bool, f: &mut Vec<Factor>) {
    if !b.close_to.is_empty() {
        push(f, Part::Say, if b.big { PULL_BY } else { PULL_SMALL_BY }, format!("you have the ear of {}", b.close_to));
    }
    if caught {
        push(
            f,
            Part::Say,
            -CAUGHT_BY,
            "the program was caught with boosters paying recruits, so the people running the school keep boosters at arm's length now",
        );
    }
    let (wins, losses, seasons) = rec;
    // A man's own read of his seat looks at his last seasons, at his last
    // job too: here only once he has finished one, or once it has gone hot
    // in public.
    let feel = hot_seat::feel(w, you);
    if hot_seat::on(w, you) || (seasons >= 1 && feel >= SEAT_HOT) {
        push(
            f,
            Part::Say,
            SEAT_BY,
            "his seat is hot: the people above him are weighing his job, and they listen to the people who pay the program's bills",
        );
    } else if wins + losses == 0 {
        push(f, Part::Say, -NEW_BY, "he's new: the people who hired him stand behind him for now");
    } else if seasons >= 1 && feel <= 0.0 && wins as f32 / (wins + losses) as f32 >= RECORD_TOP {
        push(f, Part::Say, -SEAT_BY, "his job is safe: winning keeps the people above him behind him");
    }
}

/// His own needs: his kids on your team, his school, what only you can give
/// him, and his fear of his payments coming out.
fn needs(b: &cast::BoosterInfo, club: bool, college: bool, donor: Option<&Donor>, paid: Paid, f: &mut Vec<Factor>) {
    if club {
        push(f, Part::Needs, -KIDS_BY, "your kids play for him: you need him on their side");
    }
    if let Some(d) = donor.filter(|d| d.affinity >= HOME) {
        push(
            f,
            Part::Needs,
            -NEEDS_BY,
            if d.alum {
                "you went to school here, and you'd never walk away from it"
            } else {
                "this program is part of your life, and you'd never walk away from it"
            },
        );
    }
    let yours = match b.wants.first() {
        Some(Want::Access) if college => Some("access: the sideline, the team plane, the coaches' box"),
        Some(Want::Access) => Some("access: the sideline and the locker room"),
        Some(Want::SayInHires) => Some("a say in who he hires"),
        Some(Want::SayOnPlayer) => Some("a say on a player you like"),
        Some(Want::OldSchool) if college => Some("your old high school's best players recruited"),
        _ => None,
    };
    if let Some(x) = yours {
        push(f, Part::Needs, -NEEDS_BY, format!("what you want most for your money ({x}) is his to give"));
    }
    if matches!(paid, Paid::Hidden { .. }) {
        push(f, Part::Needs, -EXPOSED_BY, "if your payments ever came out, the school would cut you off for good");
    }
}

// ---------------------------------------------------------------------------
// What the read drives for a booster.

/// How a booster carries himself, by his hand and whether his pass is in
/// your hands now, coloured by his makeup (never what his hand is). The
/// football is always yours: he can say what people are saying and what he
/// expects, never how to coach. None for anyone else (`Leverage::stance`).
pub fn stance(l: &Leverage, m: &Makeup) -> Option<String> {
    if !is_booster(l.him) {
        return None;
    }
    let base = match (l.on_the_line, l.hand) {
        (true, Hand::Strong) => {
            "He's deciding whether you keep your pass, and you're a man this program can't afford to cross. You push back: you remind him what your money has built and whose ear you have, without a threat you don't mean. You don't beg"
        }
        (true, Hand::Even) => {
            "He's deciding whether you keep your pass. You make your case once, calmly: what you've given and why you were there. If he says no, you take it, though it stings"
        }
        (true, Hand::Weak) => {
            "He's deciding whether you keep your pass, and you know you crossed a line. You own it, you don't argue, and you leave it in his hands"
        }
        (false, Hand::Strong) => {
            "Your hand is strong, and you know it: this program needs your money more than you need to give it. You say plainly what you expect your money to buy, and you can let him know it has other places to go, without a threat you don't mean"
        }
        (false, Hand::Even) => {
            "You're one of the people this program counts on, not the one it can't do without. You say what you'd like your money to do and ask how he sees it; you don't make demands"
        }
        (false, Hand::Weak) => {
            "Your hand is weak, and you know it: the program would do fine without your money. You ask, you don't push"
        }
    };
    let football = "Football is his job: you can tell him what people are saying and what you expect, and put in a word for a player you like, but never how to coach";
    let then = if m.ego >= 14.0 && l.hand == Hand::Strong {
        ". You're used to being listened to, and it shows"
    } else if m.temper >= 14.0 {
        ". When something he says doesn't sit right, it shows, though you keep your voice down"
    } else if m.warmth >= 14.0 {
        ". You'd rather keep this friendly, and you say things in a way that keeps it so"
    } else {
        ""
    };
    Some(format!("{base}. {football}{then}"))
}

/// The want his stake is, when it is in your hands now (his pass in the
/// locker room test): naming it as on the line is pressing, not a threat.
pub fn stake_want(l: &Leverage, k: WantKind) -> bool {
    l.on_the_line && is_booster(l.him) && k == WantKind::Booster(Want::Access)
}

/// The card's heading for his case: a booster's case is his standing with
/// you, not a record of his own.
pub fn case_head(l: &Leverage) -> Option<&'static str> {
    is_booster(l.him).then_some("Your case with him, as it stands")
}
