# Body leans read on drafted men at the same draft slot (2026-12-21)

The gap from PR 1293: `ab_check`'s as-recruited groups compared boys at 14 (their ceilings) with real NFL men, and the sign of a row flipped whenever the draw changed, so a body lean sized on them could point the wrong way. The ask: move the body-size fits to drafted men at the same draft slot, re-check every lean sized on the old lens and refit any that is off, and write the rule into the A/B tool's docs.

All runs on main at bafba04 with PRs 1268 (no `lb_hips`), 1284 (the frame tilt) and 1287 (speed for size) merged on top, as they will stand, seed 1, 4,000 NFL games an arm.

## What changed in the tools

- `ab_check`'s NFL as-recruited groups are drafted men as they were on draft day, from 32 career-sim classes of 250,000 (`ab::Lens::Drafted`): the 240 nearest the league man's overall at his position, a sixth at each end by the body number, his skills moved together to the league man's overall. Rows are checked against real at the same draft slot (`held`), not the raw slope. College and high school keep the boys (`Lens::Boys`), and so does the NFL with `AFM_AB_LENS=boys`.
- `AFM_AB_DRAFT_SEED` grows another draft, so a row's own lens noise can be read; `AFM_AB_DRAFTED` keeps a draft on disk.
- `bench_check` reads the bench at the same slot with its standard error, and the 3-cone and short shuttle by weight at the same slot against a new real file, `data/real-world/agility_weight.json` (nflverse combine 2005-2025).
- The rule is on `docs/reference/how-it-works/ab-tests.md`: size every body-to-skill or body-to-drill fit on drafted men at the same draft slot, never on boys at 14.

## The leans, re-checked

Per 10 lb inside the position, drafted men, against real at the same slot.

| Lean | Read | Engine | Real (95% band) | Verdict |
|---|---|---|---|---|
| Linebacker coverage lean (`LEAN_LB` 2, `LEAN_LB_SLOW` 1.5) | `ab_check lb_weight`, two drafts | catch rate +1.51 / +0.91 pts, yards a target +0.24 / +0.14, run stops +0.13 / +0.06 pts, missed tackles -0.29 / -0.23 pts | +0.92 [+0.10, +1.73], +0.11 [-0.02, +0.23], +0.15 [+0.01, +0.29], -0.53 [-0.94, -0.13] | In the band on 12 of 12 rows on draft 1 and 10 of 12 on draft 2 (run tackles a snap and pressures just out, on that draft only). Kept. |
| Safety coverage lean (`LEAN_S` 1.2) | `ab_check s_weight`, two drafts | catch rate +1.41 / +1.63 pts, breakups -1.41 / -1.52 pts | +0.24 [-0.60, +1.09], -0.05 [-0.52, +0.42] | Heavy safeties cover worse than real on both drafts. Refit tried at 0: draft 1 flipped (catch -0.82, breakups +1.21), draft 2 didn't move (+1.33, -1.26). The men drawn move these rows more than the lean or real's band does, so the lean can't be sized on this lens; kept at 1.2. |
| Strength for size (`STRENGTH_FOR_SIZE`, PR 1263) | `bench_check`, bench at the same slot | QB 1.03, RB 1.18, WR 1.23, TE 0.46, OT 0.66, IOL 0.60, EDGE 0.69, DT 0.84, LB 1.42, CB 1.21, S 1.34 reps (se 0.08 to 0.23) | 0.79 raw, 0.89, 1.12, 0.44, 0.43, 0.41, 0.78, 0.58, 0.89, 1.05, 1.79 | Sized at the same overall (LB 1.12 there); at the slot all in the band but linebackers (+0.53, about 2.2 joint errors). One more point of `STRENGTH_FOR_SIZE` at every spot moved linebackers by +0.04 reps, so the knob can't reach it: not refit. |
| Frame tilt (`FRAME_TILT`, PR 1284) | – | – | – | Takes the selection's tilt off boys' leanings inside a spot; it is sized to zero on the generator's own boys, not against a real slope, so the lens doesn't apply. Its lean changes are the two rows above. |
| Speed for size (`SPEED_FOR_SIZE`, PR 1287) | `bench_check`, forty at the same slot | QB 0.059, RB 0.030, WR 0.021, TE 0.063, OT 0.056, IOL 0.060, EDGE 0.051, DT 0.052, LB 0.036, CB 0.024, S 0.010 s | 0.053, 0.031, 0.018, 0.069, 0.058, 0.055, 0.051, 0.060 [0.053, 0.068], 0.044 [0.035, 0.053], 0.021, 0.007 | Already sized on this lens. All in the band; defensive tackles a hair under it, inside the engine's own error. Kept. |
| 3-cone and shuttle by weight (PR 1268's note) | `bench_check`, at the same slot | 3-cone OT 0.044, IOL 0.052, DT 0.035, TE 0.037, LB 0.009, WR 0.051; EDGE 0.054, RB 0.048, QB 0.056, CB 0.030, S 0.032 s | 0.114, 0.099, 0.103, 0.079, 0.037, 0.031; 0.068, 0.042, 0.062, 0.016, 0.026 | Never fitted. The engine's drill adds 0.062 s a 10 lb at every spot, but the drafted men's agility comes out heavier at the line and lighter at receiver, so heavy linemen, tight ends and linebackers run the 3-cone too quick for their size and receivers too slow; corners, safeties, backs, quarterbacks and edges sit in the band. The shuttle reads the same. Its own lane: agility for size by spot, as speed for size. |

## Why the safety rows move with the men

A safety group is about 40 men drawn once, and drafted safeties at one overall are two kinds of men: the light end are often men built like corners (Press 31 to 47 points over the heavy end on every draft), the heavy end men built like linebackers. Which of each a draft holds moves their coverage by more than a point of lean does. The games' bands don't hold this; a second draft does. Linebackers read the same on both drafts, so their lean stands.

## Left

- The 3-cone and shuttle by weight at the line, tight end, linebacker and receiver (above).
- Linebackers bench 0.5 reps a 10 lb more than real at the same slot, and the draw's strength for size barely reaches it; where the tie comes from (growth, the weight program or who is drafted) isn't traced.
- A lens that reads every drafted man's weight in the games, not two tails, would size the safety lean; the tails can't.
