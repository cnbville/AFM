# In-state searches: college searches call and weigh the coaches who know their state

Thread "Weigh in-state coaches in searches", 2026-12-10. Lane 2 of the CL7 carousel lanes (`docs/handoff/agreed-not-built.md`, 10b; Cain: "agreed" to the five questions of `docs/trials/cl7-family-moves.md`). Every size here is proposed, not confirmed.

## The cause

A college search drew its names from the whole country and scored them with nothing about where they coach or recruit (`staff::candidate_pool`, `fill_opening`). A coach already in the state was on the list only by chance, about his state's share of the programs, and gained nothing for knowing the state. Only his own side read geography: +0.03 going home, and since CL7 his family's pull, which a move within the state doesn't carry. So the world hired from another school in the same state 1.4% of the time before CL7 and 4.3% after it (seed 529), against 8.4% real.

Real searches lean on the state. The athletic director, the boosters and the state's press have watched the coaches in their state every fall, and a man whose recruiting ties are in the state's high schools is a selling point (Joey McGuire Baylor to Texas Tech, Sonny Dykes SMU to TCU, Troy Taylor Sacramento State to Stanford, Dell McGee Georgia to Georgia State).

## The fix (`world/staff.rs`)

1. **The list** (`candidate_pool`): a college head search also calls the 4 best-known coaches who fit the job at programs in its own state, a coordinator search 3 (`NEAR_HEAD`, `NEAR_COORD`, by the same `hotness` as the national short list).
2. **The score** (`fill_opening`, `knows_state`): every college search (head, coordinator and position coach) adds `NEAR_EDGE` (1.0 point) times how well the man knows its state, 0 to 1: half for coaching there now (or last, between jobs), half for his recruiting ties to its high schools (`Work::ties`, built from the players he coached out of them; 1 − e^(−ties / 1.5)), and 0.15 for a man who grew up there, capped at 1. Ties to a state count wherever he coaches now, so an Oklahoma assistant with deep Texas ties reads as knowing Texas too.
3. Not changed: his own answer (`weigh_offer`) and the offer bar, the NFL's searches and the high schools' (a high school's list is its state already).

## What was run

- **`family_check`** on seed 563 (new), scale 0.03, 10 years of history, every game on the stand-in, on main 6ef54f8 with PR 942. Five worlds, the same but for the fix: without it, and with `NEAR_EDGE` at 1.0, 1.3, 2.0 and 3.5 (a temporary switch for the measure only, taken out before the merge; the shipped code is the 1.0 world's). About 50 minutes each, three and then two side by side on 4 cores.
- Read with `tools/coach_life/in_state.py` (FBS head coach hires by where they came from) and `family_moves.py`. Recorded seasons 2016-2025 unless they say otherwise; 2005-2025 has more hires and less noise.
- Real: `data/real-world/coach_moves.json` (131 FBS head coach hires of the 2021-2025 cycles).

## Results

**FBS head coach hires from another school in the same state:**

| | 2016-2025 | 2005-2025 |
|---|---|---|
| Real (2021-2025) | 8.4% (11 of 131) | |
| Without the fix | 4.4% (12 of 271) | 3.3% (15 of 455) |
| 1.0 (shipped) | 10.5% (29 of 276) | 11.2% (50 of 445) |
| 1.3 | 10.5% (30 of 287) | 9.5% (43 of 455) |
| 2.0 | 12.8% (35 of 273) | 12.6% (55 of 435) |
| 3.5 | 23.0% (60 of 261) | 20.4% (84 of 412) |

1.0 sits 2 points over real, inside the noise of both (about ±1.8 points for the world, ±2.4 for real's 131 hires). 1.0 and 1.3 read the same; below 1.0 most of the share comes from the list alone, which wasn't run apart.

**Who they are.** In the 1.0 world's 29: 17 FBS coordinators, 6 FCS head coaches, 5 FBS head coaches, 1 NFL man. Real's 11: 5 assistants, 4 FCS head coaches, 1 FBS head coach, 1 NFL man. The same shape, a little heavier on coordinators.

**Every voluntary move** (left for another job, hired the same cycle, all levels): within the state 8.0% before, 13.8% after; 166 a season within the state against 94 before, 1,039 to another state against 1,085. No real count of all coaches' moves by state was found.

**What else moved:**
- FBS head coaches' turnover: 20.2% of seasons end before, 21.0% after (real 18.0%). Sitting head coaches' share of FBS head hires: 28% before, 31% after (real 49%).
- FBS coordinators: 55.1% of seasons end before, 58.3% after (real about 40%). A move within the state carries no family pull, so more coordinators say yes; 1.3 and 2.0 give 57.4% and 57.7%. It widens the coordinator turnover gap the CL7 measure found; that gap has its own lane (trace why coordinators change jobs so often).
- FBS head hires from the same school: 14.4% before, 14.9% after (real 9.2%; new gap below).

## Caveats

- One seed on a tiny world, on the stand-in. A world's single share of 30 in-state hires moves about 2 points between runs.
- The list's 4 and 3 and the score's halves are not sized apart: only their sum was read against the one real share.
- Main moved after these worlds were built. One change reaches the searches: coach standing now reads the résumé (PR 953), so the hottest names, the in-state 4 and 3 included, are ranked by a level's own read of a man's standing. The in-state code is the measured code; its share on the new standing wasn't measured again.

## Reproduce

```
cargo build --release -p afm-tools --bin family_check
family_check 0.03 10 563 in-state
python3 -I tools/coach_life/in_state.py <world folders...>
```

The before and every size's `moves.csv` and `years.csv` are in the project folder at `afm/in-state-searches/`.
