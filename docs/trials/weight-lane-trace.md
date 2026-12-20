# Weight lane: where a man's weight really costs him (traced, stopped)

Thread "Make weight hold the point of attack", 2026-12-20. The agreed item (value model, GAPS "Weight only slows a man"): a man's weight holds the point of attack and helps stop the run, not only slows him. Traced on main 6b721d6's engine (acb10ef for the runs). One build attempt, not landed. Stopped by the two-attempt rule's spirit: the trace shows the item's premise is wrong, so a second attempt on the run side would tune the wrong thing. Every size here is a measure, nothing changed in the game.

## The short answer

The run side already pays weight at about real. What makes weight cost so much in the value tables is two other things:

1. **The pass rush.** A heavier edge, and to a lesser degree a heavier tackle, loses far more pressures and sacks than real heavier rushers do.
2. **The frame of the twin test.** The tables add 10 lb and keep every rating, so the forty slows him by 0.033 s. Real heavier corners at the same draft slot are only 0.015 s slower (nflverse combine, 2005 on). So most of a corner's or slot's charge is a man real football rarely has.

## How it was measured

- Twin games on the level's typical team, one man 10 lb heavier and 10 lb lighter, same games (a scratch twin tool like the value-gap lane's `value_trace`). 10,000 pairs at the NFL, seed 161. Again with his forty held, to split the speed from the rest.
- `ab_check` on main, NFL, 4,000+ games an arm: `dt_weight`, `edge_weight`, `lb_weight`, `cb_weight`, `s_weight`, each against real NFL slopes with the draft slot held (`data/real-world/ab_real.json`).

## The run side is at real

Per play, pure arms (ratings held), against real held equal:

| Job | Missed tackles | Run stops at 3 yards or less | Run tackles 10+ yards on |
|---|---|---|---|
| Linebacker | in band | in band | in band |
| Corner | in band | in band | in band |
| Edge | in band | in band | – |
| Safety | in band | too small (0.1× real) | none where real has one |

A heavier tackle sheds 6 points more of his run blocks (284 to 330 lb) and the carry loses 0.035 yards a 10 lb. An edge 20 lb heavier sheds 10% more and makes 8% more stops. Real tackles' run play is not charted, so there is no real number to size the tackle against.

The safety's misses are his job, not his body: real heavier safeties play near the box (more run tackles), and the engine puts every safety in the same job. That is the existing GAPS entry on the heavy safety in the box.

## Attempt 1: the push by mass (not landed)

The pair on a run block moves at a speed that reads no mass. The attempt moved it by Newton's ratio of the two men's mass against the typical pair's. A 20 lb heavier tackle then saved 0.03 EPA a game on runs (main 0.16 already, noise ±0.06). On the NFL test league (4,000 games) yards a carry went 4.650 to 4.610 and points 25.12 to 24.82. The tackle's weight slope on yards a carry got smaller (-0.16 to -0.11 from 284 to 330 lb). Nothing moved his value, so it was taken out.

## Where the cost really is

Twin games, NFL, 20 lb heavier against 20 lb lighter (diff per 20 lb):

| Job | Defense EPA a game (worse +) | From dropbacks | From runs | What moves |
|---|---|---|---|---|
| Edge (273 lb) | +0.26 | +0.38 | -0.12 | his sacks -42%, pressures -25% |
| Edge, forty held | +0.25 | +0.35 | -0.10 | his sacks -36%, pressures -23% |
| Tackle (313 lb) | +0.31 | +0.47 | -0.16 | his sacks -40%, team sacks -0.15 |
| Tackle, forty held | +0.17 | +0.27 | -0.10 | his sacks still -34% |
| Mike (236 lb) | +0.46 | +0.51 | -0.05 | thrown at 24% less |
| Mike, forty held | +0.34 | +0.43 | -0.09 | thrown at 23% less |
| Corner (197 lb) | +0.48 | +0.48 | 0.00 | – |
| Corner, forty held | -0.11 (noise) | -0.18 | +0.08 | – |

`ab_check`, pure arms against real held equal, per 10 lb:

| Job | Pressures a snap | Sacks a snap | Sacks a pressure |
|---|---|---|---|
| Edge (243 / 264 / 285) | -0.32 pts, real -0.02 (16×) | -0.25 pts, real -0.03 | -2.7 pts, real -0.49 (5.5×) |
| Tackle (284 / 307 / 330) | -0.38 pts, real -0.22 (1.8×) | -0.16 pts, real -0.06 (2.6×) | – |

As recruited (the generator's men at the same overall) the tackle's pressures are at real and his sacks 1.7× real; the edge's pressures and sacks are far over real both ways.

- **The edge.** Bug 358 (2026-11-09) cut a heavy edge's reach to the passer by 0.07 yards every 10 lb (`WEIGHT_REACH`) when heavy edges finished +0.53 points of sacks a pressure per 10 lb (real -0.49). It gave -0.41 then. Now it is -2.7, likely from the lanes since (the pocket, the four-man rush's late win, the QB under pressure): the cut now over-corrects. His pressures were already too weight-shy in November (-0.42 a 10 lb, real -0.02, match-engine.md bug 286). With his forty held he still loses 23% of his pressures and 36% of his sacks per 20 lb, so it is not his top speed: his burst off the snap reads his weight (`rush_feet`, `sprint_tau` and `grip`), his reach is cut, and his power move barely reads his mass (0.08 a rating point a pound).
- **The tackle.** His sacks fall a third with his forty held, so it is not his speed. His get-off reads 0.64 Acceleration points a pound (bug 285, sized when heavy tackles pressured more than real); now his pressures fall 1.8× as fast with weight as real ones do, his sacks 2.6×.
- **The Mike.** A heavier linebacker is thrown at a quarter less even with his forty held: the job placement reads his weight (`spots.rs`), so he covers less and his coverage worth goes. The blitz lean is not it: with it off he still costs +0.34 and is thrown at 24% less.
- **The corner and slot.** All speed: with the forty held a heavier corner costs nothing.

## Proposed next lanes (Cain's yes needed, sizes proposed, not confirmed)

1. Weight in the pass rush: an edge's and a tackle's weight against real pressures and sacks (the reach cut, the burst, the power move's mass), checked on the freak tail at the NFL, FBS and high school.
2. The value model's weight row against real like for like: real held slopes include the speed real heavier men keep at the same slot; the engine's twin keeps the ratings and slows him. Either compare the engine's "as recruited" row or move the twin's forty by the real slope at his position. Built 2026-12-20 the second way, on the report (`docs/value-vs-real.md`, "Weight like for like"; `tools/value/vs_real.py`; real forties by position in `data/real-world/forty_weight.json`).
3. A heavier Mike's job: why the placement takes a heavier linebacker out of coverage at the same ratings.

Lane 1 built 2026-12-20 (Cain's yes the same day): `docs/match-engine.md`, "Weight in the pass rush".

Lane 3 built 2026-12-20 (Cain's yes the same day; thread "Keep heavy middle linebackers on coverage"). The placement was not the cause: on the typical NFL team a Mike 10 or 20 lb heavier keeps the Mike job and every snap (57 a game at every weight, with or without his forty held), since your order names the jobs there, and his rating at Mike stays above his rating at Sam and Will. What fell was the book: a throw was charged to the nearest defender within 4 yards of the catch point, and the heavier man's hips turn later (`lb_hips`, sized on real completions allowed), so he trailed out of the book. With `lb_hips` off his throws charged fell only 6% from 20 lb lighter to 20 lb heavier, 19% with it on. A throw is now charged to the man responsible in the coverage, as the charters do: his throws charged -2.2% a 10 lb (real -2.5%) and his completions allowed +0.5 pts (real +0.9), and the linebackers' throws charged a snap went from 0.042 to 0.065 (real 0.063). How it works: `docs/reference/how-it-works/match-engine.md`, "The defender charged with a throw".
