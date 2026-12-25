//! A man of yours who thinks of sitting out the bowl comes to you first.
//!
//! Elsewhere a player headed for the draft skips his bowl on his own day
//! (`college::opt_outs`). At a program you run he tells you before he does:
//! he asks for a word (`coming::Come::Bowl`, a few a day), you get your talk,
//! and he gives his answer on his day (`day`). What he decided in a talk his
//! own mind played stands (`Move::PlayBowl`, `Move::SkipBowl`); else a man
//! you heard may be won over, by his trust in you, his mood and what the
//! talk did to both, and least of all a first-rounder with the most to lose
//! (`won_over`). One you never saw sits out, as he meant to.
//!
//! Every size here is proposed, not confirmed.

use super::World;
use super::college;
use super::folk;
use super::folk::persona::Them;
use super::folk::persona::mind::{Move, Window, spoken};
use super::schedule::{Game, GameKind};
use super::season::key_uniform;
use crate::calendar::{Date, Loudness};

/// One of your men who thinks of sitting out.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Doubt {
    pub id: u32,
    /// The day he asks to see you.
    pub asks: Date,
    /// The day he gives his answer.
    pub day: Date,
    /// How he stood with you, and his mood, before the talk.
    pub trust: f32,
    pub mood: f32,
}

/// Men who ask about the bowl a day.
const ASKS_A_DAY: usize = 3;

/// Your program, when you are its head coach: its men come to you first.
pub(crate) fn talks_first(w: &World) -> Option<usize> {
    super::front_office::program(w)
}

/// The men of yours who would sit out ask to see you, the highest picks
/// first: each man, his own day to say so and the day of the game.
pub(crate) fn ask(w: &mut World, mut men: Vec<(usize, Date, Date)>) {
    men.sort_by_key(|x| (w.people[x.0].cal.draft_read.map_or(9, |r| r.round), w.people[x.0].player.id));
    let doubts: Vec<Doubt> = men
        .into_iter()
        .enumerate()
        .map(|(k, (i, own, game))| {
            let p = &w.people[i];
            let asks = w.today.add(1 + (k / ASKS_A_DAY) as i32).min(game.add(-2)).max(w.today);
            Doubt { id: p.player.id, asks, day: own.max(asks.add(1)), trust: p.trust, mood: p.mood }
        })
        .collect();
    if let Some(cs) = w.college.as_mut() {
        cs.bowl_doubts = doubts;
    }
}

/// His doubt, while it stands.
pub fn doubt(w: &World, id: u32) -> Option<&Doubt> {
    w.college.as_ref()?.bowl_doubts.iter().find(|x| x.id == id)
}

/// Your program's first postseason game still to play.
fn game(w: &World) -> Option<&Game> {
    let p = talks_first(w)?;
    let cs = w.college.as_ref()?;
    cs.games
        .iter()
        .filter(|g| g.kind != GameKind::Regular && g.played.is_none() && g.involves(p))
        .min_by_key(|g| g.date)
}

/// What the game he would sit out is called.
pub fn game_name(w: &World) -> &'static str {
    game(w).map_or("bowl", |g| g.name.unwrap_or("playoff game"))
}

/// Who asks to see you about it today.
pub(crate) fn asking(w: &World) -> Vec<u32> {
    let Some(cs) = w.college.as_ref() else { return Vec::new() };
    cs.bowl_doubts.iter().filter(|x| x.asks <= w.today).map(|x| x.id).collect()
}

/// The bowl's decision as his mind has it: the game, and the day he gives
/// his answer by.
pub fn window(w: &World, id: u32) -> Option<Window> {
    let (x, g) = (doubt(w, id)?, game(w)?);
    let year = w.college.as_ref()?.year;
    Some(Window {
        key: format!("{WINDOW} {year}"),
        what: format!("The {} is on {}", game_name(w), spoken(g.date)),
        opens: x.asks,
        closes: x.day,
    })
}

/// How a bowl window's key starts.
pub const WINDOW: &str = "bowl";

/// What he decided in a talk his mind played: true for playing.
fn call(w: &World, id: u32) -> Option<bool> {
    let win = window(w, id)?;
    match w.folk.live.persona.minds.current(Them::Player(id), Some(win.key.as_str()))?.mv {
        Move::PlayBowl => Some(true),
        Move::SkipBowl => Some(false),
        _ => None,
    }
}

/// How movable a man is by the round he is read in, first to seventh and
/// undrafted: a first-rounder has millions riding on his knees.
const MOVABLE: [f64; 8] = [0.3, 0.5, 0.65, 0.8, 0.9, 1.0, 1.0, 1.0];
/// The share a talk wins over from a man with middling trust and mood.
const HEARD: f64 = 0.15;
/// What full trust against none is worth, and a mood from low to high.
const TRUST: f64 = 0.5;
const MOOD: f64 = 0.15;
/// What the talk itself did: its move of his trust and his mood.
const TALK: f64 = 2.0;
/// The most a talk ever wins over.
const MOST: f64 = 0.65;

/// The chance a man you talked to plays after all.
fn won_over(x: &Doubt, round: u32, trust: f32, mood: f32) -> f64 {
    let moved = (trust - x.trust + mood - x.mood) as f64;
    let pull = HEARD + TRUST * (trust as f64 - 0.5) + MOOD * mood as f64 + TALK * moved;
    pull.clamp(0.0, MOST) * MOVABLE[(round.clamp(1, 8) - 1) as usize]
}

/// The day's answers.
pub(crate) fn day(w: &mut World) {
    let today = w.today;
    let Some(cs) = w.college.as_ref().filter(|cs| cs.bowl_doubts.iter().any(|x| x.day <= today)) else { return };
    let year = cs.year;
    let due: Vec<Doubt> = cs.bowl_doubts.iter().filter(|x| x.day <= today).copied().collect();
    let mine = talks_first(w);
    // No game left to sit out: you turned it down, or you no longer coach
    // him and he does as he meant to.
    let on = mine.is_none() || game(w).is_some();
    let seed = w.options.seed as u64 ^ ((year as u64) << 20) ^ 0xB0E7;
    for x in due {
        let Some(i) = folk::person(w, x.id) else { continue };
        let p = &w.people[i];
        let (Some(c), Some(read)) = (p.college, p.cal.draft_read) else { continue };
        if !on || p.stage != super::Stage::College || p.cal.portal.is_some() {
            continue;
        }
        let heard = mine == Some(c) && w.folk.bonds.talked.get(&x.id).is_some_and(|&d| d >= x.asks);
        let plays = call(w, x.id)
            .unwrap_or_else(|| heard && key_uniform(seed, x.id as u64) < won_over(&x, read.round, p.trust, p.mood));
        if plays {
            let text = format!("{} told you he's playing in the {}.", folk::player_link(w, i), game_name(w));
            folk::post_mine_about(w, today, Loudness::Small, false, "people: bowl", &text, None, Some(x.id));
        } else {
            college::skips_bowl(w, i, today);
        }
    }
    if let Some(cs) = w.college.as_mut() {
        cs.bowl_doubts.retain(|x| x.day > today);
    }
}

/// His own picture of it, for his mind: `are` is "you are" or the like,
/// `your` "your".
pub(crate) fn words(w: &World, id: u32, are: &str, your: &str) -> Option<String> {
    let (x, g) = (doubt(w, id)?, game(w)?);
    Some(format!(
        "{are} thinking about sitting out the {} on {} to stay healthy for the NFL draft. An injury there could cost {your} place in it; sitting out leaves {your} team without a man in its last game. The answer is due by {}",
        game_name(w),
        spoken(g.date),
        spoken(x.day),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_talk_wins_a_late_pick_who_trusts_you_not_a_first_rounder() {
        let x = Doubt { id: 1, asks: Date(0), day: Date(1), trust: 0.5, mood: 0.0 };
        let late = won_over(&x, 6, 0.8, 0.3);
        let first = won_over(&x, 1, 0.8, 0.3);
        assert!(late > 0.4 && late <= MOST && first < 0.25, "{late:.2} {first:.2}");
        let cold = Doubt { trust: 0.3, mood: -0.2, ..x };
        assert_eq!(won_over(&cold, 6, 0.2, -0.3), 0.0, "a talk that went badly");
        assert!(won_over(&x, 6, 0.55, 0.05) > won_over(&x, 6, 0.5, 0.0), "a good talk counts");
    }
}
