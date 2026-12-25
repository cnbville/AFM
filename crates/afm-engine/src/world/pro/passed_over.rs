//! Why a man went undrafted, or slid, in the words the public would have:
//! doctors who failed his physical, clubs that took him off for his
//! character, or grades that sat below the public boards'. It goes in his
//! story, and the head coach of his college gets one letter on his own men
//! nobody picked (`tell`). Before, a man failed by all 32 clubs' doctors
//! left football with one line and no reason, and his coach's draft memo
//! named only the men who were picked.
//!
//! Only facts people would know are said: the injuries on his record and
//! about how many clubs, never a doctor's number. Proposed, not confirmed:
//! the shares of clubs below and the public rank that asks for a reason.

use std::collections::HashMap;

use super::scouts::{Board, clubs};
use crate::world::folk::{Team, player_link};
use crate::world::yours::{self, Desk, From, Group, Letter, News, Weight};
use crate::world::{Person, Stage, World};

/// The share of clubs that makes it a reason, and the one that makes it
/// "most clubs".
const SOME: f64 = 0.25;
const MOST: f64 = 0.5;

/// Going unpicked asks for a reason inside this public rank: six rounds of
/// picks, past which clubs simply liked other men.
const RANKED: usize = 200;

/// About how many clubs, for a share worth saying.
fn how_many(n: usize, of: usize) -> Option<&'static str> {
    let share = n as f64 / of.max(1) as f64;
    if n == 0 || share < SOME {
        None
    } else if n == of {
        Some("every club")
    } else if share >= MOST {
        Some("most clubs")
    } else {
        Some("a number of clubs")
    }
}

/// The injuries behind a failed physical, off his record.
pub(crate) fn injuries(p: &Person) -> String {
    use crate::player::DevelopmentEvent as E;
    let mut ages: Vec<String> =
        p.player.history.iter().filter(|h| h.events.has(E::MajorInjury)).map(|h| h.age.to_string()).collect();
    ages.dedup();
    let lasting = p.player.history.iter().any(|h| h.events.has(E::MajorInjury) && h.events.has(E::LostBurst));
    match (ages.len(), lasting) {
        (0, _) => "the injuries on his record".into(),
        (1, false) => format!("the major injury he had at {}", ages[0]),
        (1, true) => format!("the major injury he had at {}, which never healed right", ages[0]),
        (_, false) => format!("the major injuries he had at {}", crate::world::legacy::and_list(&ages)),
        (_, true) => {
            format!(
                "the major injuries he had at {}, not all of them healed right",
                crate::world::legacy::and_list(&ages)
            )
        }
    }
}

/// Why the clubs passed on him, in a sentence or two: None when nothing
/// stands out. `rank` is his place on the public's board, from 0.
pub(crate) fn why(w: &World, boards: &[Board], i: usize, rank: usize) -> Option<String> {
    let teams: Vec<usize> = clubs(w).into_iter().filter(|&t| t < boards.len()).collect();
    if teams.is_empty() {
        return None;
    }
    let p = &w.people[i];
    let failed = teams.iter().filter(|&&t| boards[t].failed.contains(&i)).count();
    let character = teams.iter().filter(|&&t| boards[t].character.contains(&i)).count();
    let mut said = Vec::new();
    if let Some(n) = how_many(failed, teams.len()) {
        said.push(format!("Doctors at {n} failed him on his physical, over {}.", injuries(p)));
    } else {
        // Short of failing him, they still cost him places on the boards.
        let worried = teams.iter().filter(|&&t| boards[t].worried.contains(&i)).count();
        if worried as f64 >= MOST * teams.len() as f64
            && let Some(n) = how_many(worried, teams.len())
        {
            said.push(format!("Doctors at {n} marked him down over {}.", injuries(p)));
        }
    }
    if let Some(n) = how_many(character, teams.len()) {
        said.push(format!("The scouts at {n} took him off the board over his character."));
    }
    if said.is_empty() && rank < RANKED {
        said.push(format!("The public boards had him {} overall; the clubs' own grades had him lower.", rank + 1));
    }
    (!said.is_empty()).then(|| said.join(" "))
}

/// The letter to the head coach of a college: what came of his own men
/// nobody picked, each who signed or was looked at with where, each whose
/// football is over with why. `left` is who the draft left, best first.
pub(crate) fn tell(w: &mut World, left: &[(usize, f64)], whys: &HashMap<usize, String>) {
    let Some(Team::College(c)) = Team::seat(w) else { return };
    let mut lines = Vec::new();
    let mut quiet = Vec::new();
    let (mut signed, mut over) = (0, 0);
    for &(i, _) in left {
        let p = &w.people[i];
        if p.college != Some(c) {
            continue;
        }
        let who = format!("{} ({})", player_link(w, i), p.player.position);
        let club = p.pro.as_ref().and_then(|x| x.team).map(|t| w.nfl_team_name(t));
        let why = whys.get(&i);
        match (p.stage, club) {
            (Stage::Pro, Some(club)) => {
                signed += 1;
                lines.push(format!("{who} signed with the {club} as an undrafted free agent."));
            }
            (Stage::Away, _) => lines.push(format!("{who} owes his active duty first; a club can sign him after it.")),
            _ => {
                over += 1;
                match why {
                    Some(why) => lines.push(format!("{who}: no club signed him. {why} His football is over.")),
                    None => quiet.push(who),
                }
            }
        }
    }
    if lines.is_empty() && quiet.is_empty() {
        return;
    }
    if !quiet.is_empty() {
        lines.push(format!("No club signed {}. Their football is over.", crate::world::legacy::and_list(&quiet)));
    }
    let count = |n: usize, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
    let text = format!(
        "Your players nobody drafted: {}, {}",
        count(signed, "signed with a club", "signed with clubs"),
        count(over, "is done playing", "are done playing")
    );
    let mut body = vec!["Coach, this is what came of our players nobody drafted.".to_string()];
    body.extend(lines);
    let n = News {
        at: w.dates.udfa_rush,
        ..News::new(w, format!("undrafted:{}", w.year), Group::Lost, text).weight(Weight::Letter).letter(Letter {
            from: From::Office(Desk::Communications),
            subject: "Our players nobody drafted".into(),
            body,
        })
    };
    yours::tell(w, n);
}
