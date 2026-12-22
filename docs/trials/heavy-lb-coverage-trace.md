# Heavy linebackers in coverage: traced, no fix owed (2026-12-21)

The gap from PR 1284: at the same overall, heavier linebackers came out with Flexibility +8.8 and Contested Catch +6.0 over 12 lb and allowed 1.75 points fewer catches per 10 lb (real +0.69 raw). The ask was to trace the cause and fix it.

## What was measured

All on PR 1284 (the frame tilt), PR 1287 (speed for size) and PR 1268 (no `lb_hips`) built together, seed 1. Two lenses:

1. **Boys at 14** (`ab_check lb_weight`'s as-recruited groups): the generator's natural linebackers at the NFL man's overall, the low and high sixth by weight among 42 men within 1.5 points, their ceilings as ratings.
2. **Drafted men at the same draft slot** (`bench_check 40000 385 250000 32`, 32 classes of 250,000 grown through high school and college and drafted; 608 linebackers): the lens the real combine (`forty_weight.json`) and PFR's coverage slopes (`ab_real.json`) are read at.

Per 10 lb, inside the position:

| | Boys at 14, same overall | Drafted, same overall | Drafted, same slot | Real |
|---|---|---|---|---|
| Forty (s) | +0.31 | +0.043 | +0.036 | +0.044 (raw and held) |
| Speed (points) | -25 | -1.0 | -0.4 | – |
| Man Coverage | -1.5 to -5.0 | -0.4 | +0.3 | – |
| Zone Coverage | -2.4 | -1.1 | -0.2 | – |
| Pursuit | -2.3 to -4.6 | -0.9 | +0.1 | – |
| Flexibility | +1.5 | +2.3 | +2.9 | – |
| Contested Catch | +1.5 | -0.4 | +0.7 | – |
| Catch rate allowed (pts) | +2.85 [+2.31, +3.38] | – | – | +0.69 raw, +0.92 held [+0.10, +1.73] |

The same men with their ratings held and only the weight moved (`ab_check`'s pure arms, 225 / 237 / 249 lb): catch rate allowed +0.45 points per 10 lb, yards a target +0.09, inside the real held band.

Before PR 1287 the boys at 14 ran +0.11 s slower per 10 lb and allowed +3.49 points (before PR 1284, -1.75: the gap as reported). FBS and high school read the same way (boys at 14: +2.04 and +1.28 points per 10 lb, forty +0.32 and +0.18 s).

## Why

- **The drafted lens is inside real.** A drafted linebacker 10 lb heavier than one taken at the same slot runs 0.036 s slower (real 0.044) and carries the same coverage skills within a point. His body alone allows +0.45 points of catches per 10 lb, so the total sits inside the real held band (+0.10 to +1.73), a little under its middle.
- **The as-recruited lens is not the real one.** Boys at 14 at the same overall carry the speed-for-size draw at its full size (PR 1287 sizes it larger than the slope it gives, because the years to the draft pull it back). So a heavy boy is 25 speed points slower and covers worse than real. Before PR 1287 the draw ran the other way inside a spot, and before PR 1284 the frame tilt added Flexibility and Contested Catch. The reported gap and today's opposite one are the same lens read on three versions of the draw.
- **It isn't position moves.** 592 of the 608 drafted linebackers were linebackers at 14, and they read the same as all 608.

So no change to the draw or the engine is owed for coverage. The body lean (`athlete::LEAN_LB`, `LEAN_LB_SLOW`) was sized on the as-recruited lens; on the drafted lens it leaves about no coverage trade, and the outcome is still inside the real band.

## Left

- `ab_check`'s as-recruited weight groups read boys at 14, not men as they reach the level, so they disagree with real combine and charting slopes wherever the years to the draft change a weight tie (at linebacker by 7 times on the forty). Every row read as recruited against a real raw slope carries this.
- Speed for size shrinks from 25 points per 10 lb in boys at 14 to 1 point among drafted men at the same overall, and position moves don't explain it. Where it goes (the weight program, growth, or who gets drafted) isn't traced.
- Drafted linebackers gain Flexibility with weight (+2.9 per 10 lb at the same slot, +3.5 raw), from the frame's physical blend. The engine reads it only in a man's turn (`man_job`, 0.4 of 0.003 s a point), so it barely moves coverage. No real number sizes it.
