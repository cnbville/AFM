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

## Built (2026-12-22, Cain "go ahead" on both)

1. **Talent at 14 stops setting a boy's weight inside his position.** The frame he is drawn with sets it, whatever his talent (`athlete.rs`, `create`, `fitted_frame`). A typical 14-year-old is short of a draft prospect's weight by 14% (tackles, guards, centers and defensive tackles 21%, `boy_share`), and his programs put that on.
2. **The weight room aims at his potential as it stands each year** (`program_weight`, `development::weight_room_room`): the whole of his frame's weight from potential 69, down to a boy's share at 45, half the gap a year in high school and a third after. So lower levels stay smaller, and among drafted men the better prospect isn't the heavier one.

A man who changes position keeps what his programs put on him. Kickers and punters are on the weight room too. A world saved before takes the old talent pounds out of each frame when it loads; what each man weighs that day stays.

What a high school boy weighs was checked on real rosters for the first time (`data/real-world/hs_weights.json`: 98 varsity teams from MaxPreps and the ESPN 300, 2023-2026).

The sizes inside a position were set again on the new rule, on drafted men: `SPEED_FOR_SIZE`, `STRENGTH_FOR_SIZE`, `FEET_FOR_SIZE`, `BEND_FOR_SIZE`, `SIZE_FIT` and the linemen's heavy side (`heavy_side`). They are per 10 lb he plays at now, so they come out much closer to the slopes they give (linebackers' speed for size −9.0 before, −2.0 now). All proposed, not confirmed.

Drafted men, 32 classes of 250,000 on today's main with the fix (before: 16 classes on main 2c348d0). Log of the pick a 10 lb (minus means heavier men go earlier; a class's noise is about ±0.05 a spot), the raw forty in seconds a 10 lb, and the mean weight:

| Spot | Pick a 10 lb: before | now | real | Forty: before | now | real | Weight: now | real |
|---|---|---|---|---|---|---|---|---|
| QB | −0.22 | +0.04 | −0.22 (±0.22) | 0.044 | 0.047 | 0.041 | 223 | 223 |
| RB | −0.12 | +0.03 | −0.07 | 0.031 | 0.031 | 0.031 | 218 | 218 |
| WR | −0.26 | +0.01 | −0.07 | 0.019 | 0.018 | 0.018 | 200 | 201 |
| TE | −0.18 | −0.01 | −0.02 | 0.045 | 0.064 | 0.073 | 252 | 253 |
| OT | −0.21 | +0.02 | −0.04 | 0.048 | 0.056 | 0.047 | 318 | 316 |
| IOL | −0.16 | +0.00 | −0.05 | 0.056 | 0.043 | 0.048 | 313 | 311 |
| EDGE | −0.18 | +0.01 | −0.08 | 0.051 | 0.053 | 0.057 | 261 | 264 |
| DT | −0.20 | −0.03 | −0.01 | 0.045 | 0.069 | 0.066 | 307 | 308 |
| LB | −0.23 | +0.05 | −0.06 | 0.034 | 0.052 | 0.048 | 238 | 238 |
| CB | −0.32 | +0.01 | 0.00 | 0.017 | 0.029 | 0.018 | 194 | 194 |
| S | −0.17 | +0.01 | −0.05 | 0.006 | 0.015 | 0.005 | 207 | 207 |

The bench, 3-cone and shuttle a 10 lb sit near real too (the numbers are on each constant in `athlete.rs`); the 3-cone is still a little steep at safety (0.047 s, real 0.026) and linebacker (0.054, real 0.037). High school seniors' weights by where they sign (Division III and below, FCS, FBS, the top 300): receivers 174, 177, 181, 185 lb (ESPN 300 186); linebackers 203, 206, 211, 217 (220); corners 168, 171, 174, 179 (177); tackles 269, 275, 284, 296 (295); defensive tackles 258, 264, 273, 289 (296). 0.37% of college men are listed at 350 lb or more (real 0.41%, 0.10% before).

## Height without talent (2026-12-22)

Height had the same cause as weight: `talent_inches` gave a boy 0.09 in for every point of talent at 14 up to 78, at every spot. Drafted men's talents at 14 run from about 60 to 80, so the better prospect was the taller one all the way through the draft: a tackle went 16% earlier an inch (real 3%), a guard or center 15% (1%), a safety 13% (nothing).

Real levels do differ in height, and height can't be fed into a man like weight can. So the difference has to sit where real football puts it: below the men good enough to play college football. Read for the first time by position and level (`data/real-world/level_heights.json`): varsity seniors are listed 1 to 4 in under drafted men, linemen and quarterbacks most and backs and corners least, and their heights run wider; the FCS is within about an inch of the draft.

**Built.** From talent 60 at 14 up, a boy's height is his frame's, whatever his talent. Below it he is short of his frame by his spot's own gap, all of it at a typical high school player's 45, and more or less from boy to boy (`athlete.rs`, `fitted_height`, `TALL_ENOUGH_FROM`, `SHORT_BY`, `SHORT_VARIES`): a boy too short for his spot stops at high school or a small college. The staffs that place him still read his frame (`Body.frame_height`). Each spot's height fit was set again on drafted men. A saved world keeps every man's height; new classes get the new rule. All sizes proposed, not confirmed.

Drafted men, log of the pick an inch (minus means taller men go earlier). Before: 32 classes of 250,000 on main 9f1ad21. Now: 64 classes (two seeds; about ±0.03 of noise a spot):

| Spot | Pick an inch: before | now | real (95% band) | Mean height and spread, now | real |
|---|---|---|---|---|---|
| QB | −0.14 | −0.03 | −0.06 (±0.14) | 74.9 / 1.7 | 74.9 / 1.7 |
| RB | −0.03 | +0.01 | −0.06 (±0.05) | 70.9 / 1.9 | 70.8 / 1.8 |
| WR | −0.04 | +0.02 | −0.04 (±0.03) | 72.6 / 2.3 | 72.6 / 2.3 |
| TE | −0.13 | −0.07 | −0.07 (±0.06) | 76.4 / 1.4 | 76.4 / 1.4 |
| OT | −0.18 | −0.04 | −0.03 (±0.11) | 77.9 / 1.0 | 77.6 / 1.2 |
| IOL | −0.17 | −0.05 | −0.01 (±0.06) | 75.7 / 1.0 | 75.8 / 1.1 |
| EDGE | −0.15 | −0.05 | −0.15 (±0.08) | 75.7 / 1.3 | 75.6 / 1.4 |
| DT | −0.12 | −0.04 | −0.07 (±0.06) | 75.0 / 1.5 | 75.1 / 1.4 |
| LB | −0.08 | +0.02 | −0.04 (±0.06) | 73.6 / 1.3 | 73.5 / 1.4 |
| CB | −0.12 | −0.01 | −0.07 (±0.05) | 71.4 / 1.6 | 71.4 / 1.6 |
| S | −0.14 | 0.00 | 0.00 (±0.06) | 72.3 / 1.5 | 72.3 / 1.5 |

Grown heights by level (real ones listed, so a little over the tape). High school here is every boy who doesn't play in college; the FBS column leaves out the class's top 300:

| Spot | High school: before | now | real varsity seniors | FBS: before | now | real, power conferences and the rest |
|---|---|---|---|---|---|---|
| QB | 72.9 | 71.3 | 71.2 | 74.1 | 74.1 | 74.2, 73.9 |
| RB | 68.4 | 68.8 | 69.6 | 69.5 | 70.6 | 70.8, 70.1 |
| WR | 70.6 | 70.6 | 70.8 | 71.9 | 72.5 | 72.6, 72.1 |
| TE | 74.0 | 73.1 | 73.2 | 75.2 | 75.7 | 76.3, 75.9 |
| OT | 75.5 | 73.9 | 73.9 | 76.8 | 77.1 | 77.6, 76.5 |
| IOL | 73.4 | 71.7 | 71.9 | 74.4 | 74.7 | 75.7, 75.1 |
| EDGE | 73.3 | 72.5 | 72.6 | 74.5 | 75.1 | 75.7, 75.2 |
| DT | 73.0 | 71.4 | 71.8 | 74.1 | 74.2 | 75.1, 74.3 |
| LB | 71.4 | 71.1 | 71.6 | 72.6 | 73.2 | 73.7, 73.4 |
| CB | 69.3 | 69.4 | 70.1 | 70.5 | 71.1 | 72.1, 71.7 |
| S | 70.3 | 69.8 | 69.9 | 71.5 | 71.9 | 72.4, 71.9 |

Drafted men's weights and forties a 10 lb stayed where the weight work put them (tight ends 0.069 s over the two seeds, linebackers 0.059, a little steeper than before).

## Not traced

- Real edges go about 14% earlier an inch, the class sim's 4%: the class sim drafts on ratings alone, so what an edge's length is worth on the field doesn't reach his pick there.
- The test leagues' men and the veterans who open a world's history are made at their level (`body::adult_body`), where talent still moves height and weight.
- The ab_check as-recruited lens reads boys at 14 at the same overall, where talent sits past 78 and weight is frame only, so it reads the frame's speed for size per pound carried (−18 to −25 at linebacker), not what a drafted man carries.
