# A corner's speed in coverage: traced, one bug fixed

Thread "Price a corner's speed like real", 2026-12-20. The gap (PR 1243, `docs/value-vs-real.md`, section 5): in the engine a corner 0.1 s faster in the forty is worth 0.47 points a game; real charting shows about 0.01, but that read counted only the balls thrown at him. Traced on main 5036657. Two attempts on the coverage itself changed nothing; the trace then found a bug in the travelling corner, fixed here. Sizes measured, the fix itself proposed, not confirmed.

## The short answer

1. **Real play, counting the throws he takes away, pays a corner's speed at most 0.04 a game for 0.1 s.** A faster corner is not thrown at less and gives up no fewer yards a dropback he is on the field (`data/real-world/cb_speed.json`).
2. **The engine's biggest piece was a bug.** The travelling corner (C1: the better deep corner goes to the burner's side in man) was decided at the snap, after both corners had lined up on their own sides. A corner who travelled started across the field from his man, so a defense that travelled played worse than one that never did. A faster corner travelled more often, so his twin paid for it.
3. **Fixed, the price falls from 0.52 to 0.32 a game for 0.1 s** on the same twin games. That is still about eight times real's most. What is left is below.

## Real: every dropback he is on the field

`data/real-world/scripts/cb_speed_real.py` (method in `data/real-world/README.md`): 503 corner seasons of 300+ dropbacks, 162 men, 240,000 dropbacks, 2018-2025, draft slot and season held. Per 0.1 s faster:

| What | Real | 95% |
| --- | --- | --- |
| Targets a dropback | +0.0025 | -0.0019 to +0.0068 |
| Yards a dropback | +0.014 | -0.024 to +0.051 |
| Yards a target | -0.02 | -0.16 to +0.12 |
| Yards after the catch | -0.15 | -0.28 to -0.02 |
| Depth of target | +0.34 | +0.10 to +0.58 |
| Yards a dropback, 2023 on, his defense's man share held | +0.062 | -0.024 to +0.147 |

So a faster corner is not thrown at less. He is thrown at deeper and gives up less after the catch, and the two cancel. At 28 dropbacks a game the yards' band tops out at about 0.04 points a game. Pricing a throw he takes away as gone or as going to a teammate moves it by under 0.02 yards a dropback.

The offense's side, for the burner plan: the two-high share is 39.9% of dropbacks, and a receiver 0.1 s faster draws two-high about 0.7 percentage points more often (FTN 2023-25, both teams' seasons held). Burners get no more cushion (Next Gen Stats: 5.95 yards at 4.2-4.35, 6.02 at 4.42-4.5) and no more separation (2.89, 2.87).

## The engine, before the fix

Twin games on the NFL typical team, seed 161, 10,000 pairs, the first corner's Speed and Acceleration +8 against -8 (0.2 s apart), same games (a scratch twin tool, `cover_trace`, in the project folder at `afm/value-model/corner-speed/`):

- Points allowed -1.04 (z -9.3), so 0.52 a game for 0.1 s. Dropbacks' EPA -1.53, runs' +0.21.
- His own targets -0.19 a game, their EPA -0.23. The biggest piece: throws to the outside receivers in man with nobody within 4 yards (6.7 yards open, 0.85 EPA each), -0.26 and -0.21 a game, mostly 5 to 15 yards out.
- By rating (±8): Speed -0.64, Acceleration -0.50, Agility -0.15, Man Coverage -0.45.
- A receiver 0.1 s faster gains 0.17 yards of separation (real 0.04) and 7.7% more targets.

## Attempt 1: the man defender's pace (not landed)

A man defender chases at up to his own top speed, a receiver runs his route at 0.88 of his. Capping the chase at 0.88 of the defender's top speed moved the league by its noise (points 24.9, separation 3.97) and the twin not at all (-1.14), since the cap still scales with his own speed. Taken out.

## Attempt 2: the burner's cushion (not landed)

Against a feared burner his corner backs off (`align_defense`). Taking that away left the twin at -1.00. Taken out. Splitting the rest of the burner plan: the safeties' depth and lean off -1.15, the two-high lean off -1.07, the travelling corner off -0.51.

## The cause: the travelling corner

His man was 6 yards or more from him at the throw 0.27 times a game for the fast twin and 0.74 for the slow one, on a hitch, a screen, a curl or a sit as much as deep, thrown 1.6 to 2.9 s in with no bite on a fake. That is alignment, not speed. In the code, `align_defense` lined each outside corner up on his own side; then `assign_defense` decided the travel at the snap and swapped whose man each took. The corner who travelled started across the field. With travel off the defense allowed 19.36 points against 19.80 with it on: the coordinator's answer to a burner made his defense worse.

The fix (`game/scrimmage.rs`, `travels`): the travel is decided before the defense lines up, with the same chance and the same read of each corner's deep speed, and `align_defense` puts the two corners on each other's sides, so each lines up across from the man he takes.

## After the fix

| | Before | After |
| --- | --- | --- |
| Twin, points allowed for 0.2 s (z) | -1.04 (-9.3) | -0.64 (-5.8) |
| Twin, dropbacks' EPA | -1.53 | -0.81 |
| Twin, his targets a game | -0.19 | -0.20 |
| League, points a team game (real 22.51) | 24.64 | 24.26 |
| League, pass yards (real 218.6) | 212.7 | 204.9 |
| League, rush yards (real 118.0) | 123.4 | 126.5 |
| League, Cover 1 EPA a target (real +0.179) | +0.198 | +0.145 |
| League, Cover 0 EPA a target (real +0.171) | +0.197 | +0.154 |

League: `match_check nfl 4000`, seed 1. The man coverages went from above real to below it, and the offense runs a little more.

## What is left

- **A corner's speed still pays about 0.32 a game for 0.1 s, real at most 0.04.** His own targets still fall 0.2 a game with 0.2 s of speed, where real faster corners are thrown at as often. The man defender's chase reads his speed against the receiver's on every route, and the receiver's separation by speed is four times real (0.17 yards for 0.1 s against 0.04), so the same mirror overpays both men.
- **Receivers are about a yard more open than real** (3.9 yards at the catch, Next Gen Stats 2.9).
- **The two-high answer to a burner** was about two and a half times real's: 1.3 fewer two-high calls a game when the corner is 0.2 s faster, where real offenses with a receiver 0.2 s faster see about 0.5 more (0.7 percentage points of about 35 dropbacks for 0.1 s). Sized on real on 2026-12-21 (below, "The two-high lean, sized on real").
- **League passing fell** to 204.9 yards a team game (real 218.6) once the travelling defense lined up right.

## Next lane: separation from speed (2026-12-21)

Thread "Bring receiver separation from speed to real" took the burner's cushion out after all: on the receiver's side it was the whole speed premium against man (an X 0.2 s faster gained 0.48 yards of separation on man throws under 10 air yards, 0.09 without it; real about none). It moved the corner's price only a little (0.31 to 0.26 a game for 0.1 s on its twins). Separation is now kept as Next Gen Stats keeps it, to the defender nearest the receiver: wide receivers 3.53 yards (real 2.88). What is left and the numbers are in `docs/match-engine.md`, "Separation from speed".

## The two-high lean, sized on real (2026-12-21)

Thread "Stop defenses over-rotating against burners", over main 970d959.

**Cause.** The whole answer comes from one lean in the coverage call: two-high shells × (1 + 0.8 × fear), where fear rises from 0 when the fastest receiver is 2 points of deep speed past the corners to 1 at 10 (`make_plan`). The 0.8 was a guess ("as teams played Tyreek Hill's Dolphins"), never sized on charting. With the lean off, the corner twin moves two-high by +0.08 a game (z 0.6) and man coverage by -0.05: nothing else in the call reads his speed.

**Fix.** `calling::SHELL_FEAR` = 0.3, the same lean at real's size. The shape stays: only a receiver clearly faster than the corners draws it, as in real, where the 4.2-4.33 receivers see 42.3% two-high and the rest 38.8% to 40.3%.

Twin games on the NFL typical team, seed 161, Speed and Acceleration ±8 (0.2 s), two-high calls a game:

| Who is faster | 0.8 | 0.3 | Real |
| --- | --- | --- | --- |
| His X receiver, two-high against him (3,000 pairs) | +1.37 (2.0 points a 0.1 s) | +0.48 (0.70) | 0.7 (95% -0.15 to +1.5) |
| His first corner, two-high by his defense (0.8: 3,000; 0.3: 6,000) | -1.25 (1.73) | -0.45 (0.62) | about 0.7 the other way |

Percentage points of dropbacks in brackets. The corner twin's points allowed for 0.2 s: -0.82 with 0.8 (3,000 pairs, se 0.21), -0.71 with 0.3 (6,000, se 0.14), -0.46 with the lean off (3,000). The bigger lean played the slow corner's defense into shells that cost it points, so a little of the corner's price was this lean; most of it is the chase above.

League, `match_check`, seed 1 (NFL 4,000 games, FBS 2,000): NFL points 24.85 to 24.59, pass yards 214.8 to 212.7, two-high 48.8% to 47.4% of dropbacks; FBS points 25.40 to 25.31, two-high 47.8% to 45.9%.

**Left.** The league's two-high share sits above real at every lean: 47.4% of NFL dropbacks, where FTN charts 39.9% (2023-25) and the 2025 mix 43.1% (Cover 2 22.9%, Cover 4 10.1%, Cover 6 5.4%, 2-man 4.7%, `engine_targets.json`). That comes from the coordinators' own shell mixes and the situation's leans, not from the burner. Sized on real on 2026-12-21: the mixes now play 40.2% (`docs/match-engine.md`, "Two-high shells sized on real calls").

## The passer's window (2026-12-21)

Thread "Bring a corner's speed value to real", over main a9ea1d0. His targets kept falling with his speed because the passer's window (`window`) read each defender's own top speed and sprint, so a fast corner's man looked covered before the race was run. The window now reads the typical starter's at his position (`read_pace`), and his speed plays at the catch. On 20,000 NFL twin pairs (seed 161) the price fell from 0.41 to 0.16 points a game for 0.1 s, his targets went from -0.29 a game to -0.05 for 0.2 s (real about none) and his deep targets from -0.11 to -0.03. What is left and the league numbers are in `docs/match-engine.md`, "The passer's window reads a typical defender's speed".
