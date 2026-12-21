# Where a heavier man's speed gap goes from 14 to the draft (2026-12-21)

The gap from PR 1293: at the same overall a linebacker 10 lb heavier is about 25 speed points slower at 14 (the generator's draw, `ab_check`'s as-recruited lens) but only 1 point slower among drafted men, while the drafted forty gap sits at real (0.043 s per 10 lb, real 0.044). The ask was to find where it goes (the weight program, growth or the draft) and fix it at the root if it's unreal.

## How it was measured

PR 1287 (speed for size) and PR 1284 (the frame tilt) built together, the draw PR 1293 read. 32 classes of 250,000 in the class sim (`simulate_cohort`, the seeds `bench_check` uses), each boy kept at 14 after placement and at 17, each drafted man followed back to his boy at 14 (8,224 drafted men, 608 linebackers). The speed number is the forty's mix, 0.75 speed + 0.25 burst. The real draft numbers are nflverse's combine 2005-2025, drafted men only, read as `data/real-world/scripts/forty_weight.py` reads them (95% bands, robust). The tracer and the real script are in the project folder at `afm/speed-for-size-trace/`.

## Where it goes, at linebacker

Speed mix points per 10 lb inside the spot:

| Lens | Points per 10 lb |
|---|---|
| Boys at 14, the spot's top 3% by talent, same talent | −18.4 |
| Drafted men, their boy at 14, same talent at 14 | −8.6 |
| Drafted men at the draft, same talent at 14 | −7.5 |
| Drafted men at the draft, same talent at 14 and same draft overall | −7.5 |
| Drafted men at the draft, same draft overall | −0.9 |
| Drafted men at the draft, raw | +0.2 |

- **The weight program: little.** A drafted man weighs 0.87 lb for each pound his boy at 14 was projected to (2 lb heavier on average), and that moves the gap from −8.6 to −7.5.
- **Growth: little.** A heavier boy grows 0.46 points less speed per 10 lb on the way to the draft, and a drafted man keeps 0.94 of his speed ceiling at 14 point for point.
- **The draft: not by speed.** Held at the same talent at 14, the drafted gap is −7.5 whether or not the draft overall is held too.
- **Where it goes: talent at 14 sets his pounds.** `athlete::talent_size` gives a boy about 1.5 lb a point of talent under 78 (and the placement's target, `position_weight`, the same again), and drafted men's talents at 14 run wide (linebackers' 10th to 90th percentile 60 to 80, sd 7.6), because potential moves on the way. So among drafted men a heavier man is mostly one who was the better boy at 14: 0.74 lb a point of talent at 14, against 0.43 lb a pound of frame. The better boy is also faster at a spot that reads speed (`speed_lean`, 0.76 at linebacker). Holding the draft overall doesn't hold talent at 14, so the two cancel: −7.5 becomes −0.9.
- **Why −18 to −25 at 14.** Among the top boys talent is past 78, where `talent_size` stops adding pounds, so their weights differ only by frame, and a linebacker carries about half his frame's distance (`lb_weight`) and the placement keeps 0.4 of that. `SPEED_FOR_SIZE` (−9.0 a 10 lb of fitted weight, PR 1287) read per pound he carries is −18 to −25.

Every spot reads the same way: holding talent at 14, the drafted gap is 2 to 8 times the gap at the same draft overall at the spots that read speed for size (QB −4.0 against −2.0, TE −6.9 against −2.3, DT −5.9 against −2.1, IOL −4.9 against −2.3, OT −4.2 against −2.0, EDGE −3.0 against −1.5).

## Is it unreal? Yes, at the draft

Real drafted men's weight inside a position barely moves where they are picked. In the engine heavier men are picked much earlier, at every spot but backs and quarterbacks:

| Spot | Engine: log of the pick per 10 lb | Real (95% band) | Engine, same talent at 14 |
|---|---|---|---|
| QB | −0.24 | −0.39 (±0.21) | +0.07 |
| RB | −0.06 | −0.08 (±0.07) | +0.06 |
| WR | −0.21 | −0.06 (±0.05) | +0.08 |
| TE | −0.17 | −0.02 (±0.06) | +0.09 |
| OT | −0.21 | −0.02 (±0.11) | +0.04 |
| IOL | −0.15 | −0.06 (±0.07) | +0.09 |
| EDGE | −0.18 | −0.08 (±0.08) | +0.03 |
| DT | −0.26 | −0.01 (±0.06) | +0.08 |
| LB | −0.21 | −0.04 (±0.09) | +0.14 |
| CB | −0.29 | −0.03 (±0.09) | +0.15 |
| S | −0.16 | −0.05 (±0.09) | +0.09 |

Held at the same talent at 14, a heavier drafted man is picked a little later (he is slower for his size), so the whole "heavier goes earlier" is talent at 14 carried in his pounds. It also hides the speed for size in the raw forty: drafted linebackers' forty per 10 lb is 0.030 s raw (real 0.048, band 0.038-0.058), defensive tackles' 0.043 (real 0.066, 0.057-0.075), edges' 0.046 (real 0.057, 0.047-0.066). At the same draft overall they sit at real only because `SPEED_FOR_SIZE` was sized larger than the gap it gives to make up for it (PR 1287 says so).

High school shows it too: among the top 5% at 17 by overall, a heavier boy is faster raw at corner (+4.0 speed mix points per 10 lb, forty −0.041 s), safety (+4.6), receiver (+3.1) and linebacker (+1.4), where real drafted men at those spots run 0.005 to 0.048 s slower per 10 lb. No real high school forty by weight was read, so this is a pointer, not a measure.

## Why no fix in this lane

The cause is a design rule, not a size: a boy's talent at 14 sets his pounds inside his spot (`talent_size`, read at creation by `fitted_size` and in every placement and weight room through `position_weight`). Real football has a size gap between levels (draft prospects are bigger than lower-level players), and `talent_size` is how the generator gets it. Moving it to where it comes from in real life (the level he plays at, or his potential as it is each year) changes every new player's body, and the inside-a-spot draws sized on today's lens (`SPEED_FOR_SIZE` in PR 1287, `STRENGTH_FOR_SIZE` in PR 1263, `SIZE_FIT`) would be sized again on it. So it needs Cain's yes first; the proposal is in the thread reply. Proposed, not confirmed.

## Not traced

- Height: `talent_size` adds inches with talent the same way (+0.6 in at talent 78 and up, −2.8 in at 45), so a taller drafted man may also be picked earlier than real. Not measured.
- The ab_check as-recruited lens reads boys at 14 at the same overall, where talent sits past 78 and weight is frame only, so it reads the frame's speed for size per pound carried (−18 to −25 at linebacker), not what a drafted man carries.
