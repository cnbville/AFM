//! The roster as the building knows it: every man with his job, his class
//! or his deal, the staff's read of him in words, and what is going on with
//! him; then the staff's calls on who to move on from and where the team is
//! strong and thin.

use crate::calendar::text::date_words;
use crate::numbers::money_said;
use crate::positions::Position;
use crate::same::Same;
use crate::world::folk::claims::words::spot;
use crate::world::folk::roster_call::{self, Move};
use crate::world::folk::{Team, facts};
use crate::world::norms::{self, Pool, Rated};
use crate::world::scouting::readers;
use crate::world::{Stage, World};

/// A man of yours as the staff has him.
pub(super) struct Man {
    pub i: usize,
    pub pos: Position,
    /// The staff's read of him now; None when nobody has read him yet.
    pub now: Option<f64>,
    pub starts: bool,
    /// The level's backup, starter and elite marks at his spot.
    pub marks: Option<[f64; 3]>,
}

fn stage_of(team: Team) -> Stage {
    match team {
        Team::High(_) => Stage::HighSchool,
        Team::College(_) => Stage::College,
        _ => Stage::Pro,
    }
}

fn pool(w: &World, team: Team) -> Option<Pool> {
    Some(match team {
        Team::High(h) => {
            Pool::Hs { state: Some(w.high_schools[h].state), class: Some(w.high_schools[h].classification), grade: 0 }
        }
        Team::College(j) => Pool::College(norms::tier(w.programs[j].division)),
        Team::Nfl(_) => Pool::Nfl,
        Team::Other(_) => return None,
    })
}

/// Every man on your roster as your staff reads him, by position, the
/// starters first.
pub(super) fn men(w: &World, team: Team) -> Vec<Man> {
    let roster = team.roster(w);
    let Some(pool) = pool(w, team) else { return Vec::new() };
    let staff = readers::seat_staff(w);
    let mut out = Vec::new();
    for pos in Position::ALL {
        let mut here: Vec<usize> = roster.iter().copied().filter(|&i| w.people[i].player.position == pos).collect();
        if here.is_empty() {
            continue;
        }
        here.sort_unstable();
        let starters = norms::starters_of(w, &roster, stage_of(team), pos);
        let marks = norms::marks(w, pool, pos, Rated::Overall).map(|m| [m.backup, m.starter, m.elite]);
        let mut v: Vec<Man> = here
            .into_iter()
            .map(|i| Man {
                i,
                pos,
                now: staff.and_then(|s| readers::read(w, s, w.people[i].player.id)).map(|r| r.2.now.0),
                starts: starters.contains(&i),
                marks,
            })
            .collect();
        v.sort_by(|a, b| {
            b.starts.cmp(&a.starts).then(b.now.unwrap_or(0.0).same_cmp(&a.now.unwrap_or(0.0))).then(a.i.cmp(&b.i))
        });
        out.extend(v);
    }
    out
}

/// The staff's read against the level, in words.
pub(super) fn read_words(now: f64, marks: [f64; 3], level: &str) -> String {
    let [backup, starter, elite] = marks;
    let high = starter + 0.5 * (elite - starter);
    match now {
        x if x >= elite => format!("one of the best {level} starters"),
        x if x >= high => format!("better than most {level} starters"),
        x if x >= starter - 1.5 => format!("a solid {level} starter"),
        x if x >= 0.5 * (backup + starter) => format!("below an average {level} starter"),
        x if x >= backup - 2.0 => format!("{level} backup quality"),
        _ => format!("below {level} backup quality"),
    }
}

pub(super) fn level_word(w: &World, team: Team) -> String {
    match team {
        Team::Nfl(_) => "NFL".into(),
        Team::College(j) => w.programs[j].division.name().to_string(),
        _ => "varsity".into(),
    }
}

/// What is going on with him that a coach would raise: hurt, in the portal,
/// out for grades, leaning to leave, his pay and his deal.
fn notes(w: &World, team: Team, i: usize) -> Vec<String> {
    let p = &w.people[i];
    let id = p.player.id;
    let mut v = Vec::new();
    if let Some(back) = w.training.back_on(id, w.today) {
        v.push(format!("hurt, back {}", date_words(back)));
    }
    match team {
        Team::Nfl(_) => {
            if let Some(k) = p.pro.as_ref().and_then(|c| c.contract.as_ref()) {
                let hit = k.cap_hit(w.year);
                v.push(if hit > 0.0 {
                    format!("{} against the cap in {}, deal through {}", money_said(hit), w.year, k.last_year())
                } else {
                    format!("deal through {}", k.last_year())
                });
            }
        }
        Team::College(_) => {
            if p.cal.portal.is_some() {
                v.push("in the portal".into());
            } else if crate::world::folk::drift::warned(w, id).is_some() {
                v.push("his coach thinks he may leave".into());
            }
            if p.cal.fall_ineligible || p.cal.spring_ineligible || p.cal.academic_sit {
                v.push("not eligible because of his grades".into());
            } else if (0.01..2.3).contains(&crate::world::grades::gpa(p)) {
                v.push(format!("a {:.1} GPA, close to the line", crate::world::grades::gpa(p)));
            }
            if let Some((s, c)) = crate::world::front_office::college::deal_of(w, id)
                && s + c > 0.0
            {
                v.push(format!("paid {} a year", money_said(s + c)));
            }
        }
        _ => {
            let n = p.cal.offers.len();
            if n > 0 {
                v.push(format!("{n} college {}", if n == 1 { "offer" } else { "offers" }));
            }
        }
    }
    v
}

/// The whole roster, a position a line, and where it is strong and thin.
pub(super) fn table(w: &World, team: Team, v: &mut Vec<String>) {
    let all = men(w, team);
    let level = level_word(w, team);
    let mut lines = Vec::new();
    let mut spots: Vec<(Position, f64)> = Vec::new();
    for pos in Position::ALL {
        let here: Vec<&Man> = all.iter().filter(|m| m.pos == pos).collect();
        if here.is_empty() {
            lines.push(format!("{}: nobody on the roster", spot(pos)));
            continue;
        }
        let each: Vec<String> = here
            .iter()
            .map(|m| {
                let p = &w.people[m.i];
                let who = match team {
                    Team::Nfl(_) => format!("{}, {}", p.player.age, facts::class_words(w, m.i)),
                    _ => facts::class_words(w, m.i),
                };
                let mut x = vec![who, if m.starts { "starts".into() } else { "backs up".into() }];
                if let (Some(now), Some(marks)) = (m.now, m.marks) {
                    x.push(read_words(now, marks, &level));
                }
                x.extend(notes(w, team, m.i));
                format!("{} ({})", p.name, x.join(", "))
            })
            .collect();
        lines.push(format!("{}: {}", spot(pos), each.join("; ")));
        // How his starters stand to the level's typical starter.
        let st: Vec<f64> = here.iter().filter(|m| m.starts).filter_map(|m| Some(m.now? - m.marks?[1])).collect();
        if !st.is_empty() && !pos.is_specialist() {
            spots.push((pos, st.iter().sum::<f64>() / st.len() as f64));
        }
    }
    super::part(v, "Every player on the roster, by position, as the staff reads him today", lines);
    spots.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.index().cmp(&b.0.index())));
    let name = |x: &[(Position, f64)]| x.iter().map(|x| spot(x.0)).collect::<Vec<_>>().join(", ");
    let strong: Vec<(Position, f64)> = spots.iter().copied().filter(|x| x.1 > 0.0).take(4).collect();
    let thin: Vec<(Position, f64)> = spots.iter().rev().copied().filter(|x| x.1 < 0.0).take(4).collect();
    let mut l = Vec::new();
    if !strong.is_empty() {
        l.push(format!(
            "Where the starters are strongest against the rest of the level, best first: {}",
            name(&strong)
        ));
    }
    if !thin.is_empty() {
        l.push(format!("Where the starters are weakest against the rest of the level, worst first: {}", name(&thin)));
    }
    super::part(v, "Strong and weak spots", l);
}

/// The most men named for each call.
const CALLS: usize = 8;

/// The staff's calls: who to move on from and whom to bring a man in over,
/// with the reason the staff gives.
pub(super) fn calls(w: &World, team: Team, v: &mut Vec<String>) {
    let calls = roster_call::seat_calls(w);
    for (mv, head) in [
        (Move::MoveOn, "Players the staff would move on from, with why"),
        (Move::Over, "Players the staff would bring in better men over, with why"),
    ] {
        let mut c: Vec<_> = calls.iter().filter(|c| c.mv == mv).collect();
        c.sort_by(|a, b| (a.now - a.line).same_cmp(&(b.now - b.line)).then(a.id.cmp(&b.id)));
        let l: Vec<String> = c
            .iter()
            .take(CALLS)
            .map(|c| format!("{} ({}): {}", w.people[c.i].name, spot(c.spot), roster_call::words(w, c)))
            .collect();
        super::part(v, head, l);
    }
    let _ = team;
}
