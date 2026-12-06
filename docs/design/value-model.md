# The value model, step 1: measure what wins

Design in progress with Cain, started 2026-12-05 (thread "Design how the world values players"). Every pick below is **proposed, not confirmed** until Cain answers its topic. Step 1 changes no game result and nothing in the world: it builds tables and a check.

## Why

The gap test on the developer's mindset (`docs/trials/gap-test-scouting-eye-unit-identity.md`, "The root cause") found that the world values players by one hand-set position overall (`positions.rs`, read 206 times in 61 files), which the engine never informs. Engine-measured fit is a small bolt-on per man. So evaluators differ only by noise, nobody values a man by what he does next to his teammates, no room has an identity, and nobody earns credit for seeing what others missed. Cain agreed to that root on 2026-12-05 and to treating it as its own issue.

The direction offered (proposed, not confirmed), in six steps:

1. Measure what wins, from the engine: worth by job, scheme, level and teammates, plus a skill-by-skill check of the engine against real football. **This doc.**
2. AI staffs, draft boards and the market read that model instead of the overall.
3. Each staff and club reads it through its own beliefs and philosophy.
4. Context: worth reads the teammates; a room's identity is stored; recruits weigh how they'd be used.
5. Credit: reputations as an evaluator and a developer.
6. Screens.

The overall stays on screen and as the services' and public's consensus.

## What is measured today

- `data/fit_values.csv` (lane SF11, 2026-11-21): what a point of each watched rating and of weight is worth in points a game, job by job, in each system. FBS only, on the typical team only, one straight line per rating, no teammates. Measured before the pass rush, tackle, second-level and quarterback-run lanes of 2026-11-25 to 27.
- `data/roster_values.csv` (lane SF10): what each call gains from the caller's own men, for the call lean.
- `ab_check`: one input moved for a whole position, against real NFL slopes (`data/real-world/ab_real.json`).

Nothing measures: a man's worth at the NFL, FCS or high school; curves (a 95 against an 85); height, arms, hands, the forty's pieces, tendencies, flaws and tools, Dynamic Links or chemistry; teammates (a blocking receiver beside a vision back, a doubled edge beside a gap tackle); worth against the man who would play instead.

From the moneyball table in the gap test (section 8): some ratings that carry real weight in the overall are paid nothing by the engine at their position (an offensive lineman's Strength, a tight end's Catching, a corner's Press, an edge's Power Rush), and some the overall barely weighs carry most of the engine's worth (a back's Speed, a tight end's Run Blocking).

## Topics

Each topic is brought to Cain on its own, problem first, with one question and a pick.

### 1. What worth is counted in, and against whom

- Counted in team points a game while he is on the field (scored plus kept off the board), never his own stats. So a man's pull on the defense counts as his: an edge who draws the double team is paid for the sacks his partner gets because of it.
- Proposed: worth counted above replacement at his job, as real front offices and WAR do. Replacement is the level's typical second man at his job (college: the typical backup there; the NFL: the typical man just past the 53). The table also keeps worth against the typical starter, so step 4 can read a roster's own backup.
- Kept two ways: worth "to anyone" (over the level-wide replacement: the market's number, the same for every team) and worth "to your team" (over his own team's next man up, read in step 4). A deep team values a man less than a thin one, as in real life.
- **Agreed** (Cain, 2026-12-06): "agree, but make sure every valuable attribute is taken into account". So topic 2 covers every input, and topic 6 makes sure a skill real football values is not left at zero.

### 2. Every input the engine reads

All 67 ratings, the body (height, weight, arms, hands, the forty's pieces), the 15 tendencies, flaws and tools, Dynamic Links and chemistry. An input the engine never reads gets worth 0 and goes to topic 6's list. Realism is the floor, so no question here.

### 3. Curves, not lines

Worth measured along each input's range, from the level's replacement to its best, so a 95 is not read as an 85 plus ten more of the same. Moves wide enough to see the curve, fitted as a curve. No question here.

### 4. Teammates

Every man is moved at once in every game (as SF11 does), so how two moves work together comes out of the same games. Proposed: pairs on the same side whose work shares a play (the blockers and the carrier, the rushers together, the rush and the coverage, the passer and each receiver), kept only past 2.5 of their noise as SF11's weights are. A pilot on FBS sizes the noise and the games needed before the full run. Question to come: how wide the pair list goes against its cost.

### 5. Levels and schemes

One table per level (high school, FCS, FBS, NFL), every system as today. No question here.

### 6. The engine against real football, skill by skill

Each input's worth by position against real evidence (the real slopes in `ab_real.json`, positional value from the real draft and contracts, play-level charting). The engine is the world's truth, so a skill real football pays and the engine doesn't is an engine gap for `GAPS.md` and its own engine lane, never patched in the table. The value table always shows what the engine pays.

- Known today from the fit table (2026-11-21, before the pass rush, tackle and quarterback-run lanes, so some may pay now): about nothing for an offensive lineman's Strength (and a tackle's Anchor), a tight end's Catching, a corner's Press, Ball Tracking and Communication, an edge's Power Rush and a receiver's Release. Height, arms, hands, tendencies, flaws and tools and Dynamic Links were never priced.
- **Agreed** (Cain, 2026-12-06): "fix the engine". Not a borrowed real-world number.

### 7. Measured again with the engine

Every table carries the engine commit it was measured on. A workflow reruns them when an engine lane moves results, as `call_values` is rerun today. Question to come: run on every engine lane, or in batches.

### 8. Nobody in the world sees it

The measured model is the world's truth. Staffs, services and you read it through your own eyes (step 3). Exact values only in debug and trial tools, as potential is. No question here.

## Cost (estimate until the pilot)

SF11's table took 200,000 FBS games, 39 minutes on 4 cores. Step 1 adds three levels, more inputs, curves and pairs, so more games each. The FBS pilot comes first and sizes the rest. Every heavy run is asked first with its cost.

## What step 1 does not do

No world reads it yet (step 2 on), no screens, no change to any game.

## Cain's answers

- **Topic 1, 2026-12-06:** agreed: worth in team points a game above replacement, both "to anyone" and "to your team", on the condition that every valuable attribute is taken into account. Before agreeing he asked how an okay starter differs from an elite one (the size above replacement: about +1 against +4 and up, as WAR reads), how it scales for good and bad teams (the two numbers), and to see it on the real screens: the mock-ups are on the canvas https://claude.ai/artifact/Xd26f5DoPLX7Hz1hnjfWV8 and the real Attributes tab with worth drawn in is in the project folder at `afm/value-model/` (Louisville save, today's measured slopes, a guessed replacement mark). That screen showed the root: today's strip calls a corner's Communication his best skill, and the engine pays it nothing at his job.
- **Topic 6, 2026-12-06:** "fix the engine": when a skill real football values pays about nothing in the engine, it gets an engine fix in its own lane, and the value table keeps showing what the engine pays, never a borrowed real-world number (my pick, his answer).
