# Zones at the sticks (realism audit item 11, lane D4): stopped after two attempts

2026-12-11. The ask (Cain's "agree" of 2026-12-10, the drive-scoring trace's queue): underneath zones sink to the sticks on third and long and rally to tackle short of them. Stopped by the stop rule after two attempts, neither landed. Nothing in the engine changed. The trial code is in the project folder at `afm/zones-sticks-d4/` (`attempts-1-and-2.patch`, `real_d4.py`, `eng_d4.py`).

Measured on `match_check nfl 2976 1` (main f1f4878, lane D3 merged) with `AFM_PLAYLOG`, against nflverse 2023-25 regular seasons with FTN's charting and the participation file's man or zone (throws only, no sacks, scrambles or throwaways; outside the red zone, win probability 10-90%; engine games within 14 points).

## What the real games and the engine show

Throws against zone, by third-down distance (a catch "short" came short of the line to gain in the air):

| against zone | 3rd and 4-6 | 3rd and 7-9 | 3rd and 10+ | 1st and 2nd |
|---|---|---|---|---|
| yards after a short catch, real | 5.1 | 5.1 | 6.5 | 5.9 |
| yards after a short catch, engine | 6.2 | 6.0 | 5.9 | 5.1 |
| short catches converted, real | 52.3% | 33.9% | 12.9% | |
| short catches converted, engine | 64.4% | 49.0% | 20.3% | |
| thrown past the sticks, real | 63.8% | 48.3% | 30.2% | |
| thrown past the sticks, engine | 64.3% | 47.8% | 38.0% | |

Against man the engine converts short catches at or under real (3rd and 7-9: 39.6%, real 51.2%), so over every coverage third down is near real (40.9% converted, real 39.8%) and the excess is zone's.

The cause is not where the zones stand. Real zone defenses give up a yard less after a short catch on third down than on first and second (5.1 against 5.9): they sit at the sticks and come up on what is thrown in front of them. The engine's zone gives up a yard more on third down than early (6.0 against 5.1). The likely reason is which short throws the engine's passer makes on third down: since lane D3 a man short of the sticks needs 2.5 yards more window before the clock (`sticks_need`), so the short catches that happen are the wide-open ones, with room to run. That is a guess from the numbers, not traced.

## Attempt 1: the zones sink and hold

On third and fourth down a hook, curl or middle zone (landmark 7 yards or deeper) dropped to a yard past the sticks when that was deeper, at most 13 yards, and over a route short of the sticks kept his depth a yard short of them (an undisciplined man came down halfway toward the route at a Discipline of 0). Result: short catches against zone on 3rd and 7-9 converted 46.3% (49.0% before), on 3rd and 10+ 19.3% (20.3%); throws past the sticks on 3rd and 10+ 33.7% (38.0%); yards after a short catch unchanged (6.1). Drives that don't end the half scored 44.0% (44.2% before, real 42.0%). Right direction, too small: on third and 7-9 the landmarks (9 and 10 yards) are already past the sticks, so only the hold moved, and holding deeper leaves the short man more room.

## Attempt 2: the rally in pursuit

Added to attempt 1: on third and fourth down a defender in front of a carrier short of the line to gain aimed to meet him half a yard short of it, where his angle took him past it (`pursue_cap`, the last man's deep angle). Result: yards after a short catch against zone rose (3rd and 7-9 7.2, 3rd and 4-6 7.1) and conversions didn't fall; drives scored 44.2%. Pulling the aim point short of the sticks cuts the pursuer's lead, so the carrier gets past him. Dropped.

## What a next lane would need

1. Trace the short catches on third down first: the receiver's window at the catch and the nearest defender's distance, against the same throws on first and second down, to prove or drop the selection guess above.
2. If it holds, the fix is in the passer's wait (`sticks_need`), lane D3's code, not in the zones, and needs Cain's yes as a change to a built lane.
3. The rally, if still needed, belongs in when an underneath man breaks on a short throw (`ball_react`), not in the pursuit angle.
