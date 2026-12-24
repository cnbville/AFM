# Why the best Group of 5 teams aren't as good as real ones (trace, 2026-12-23)

Thread "Let top Group of 5 teams compete", from Cain's gap research ask (2026-12-23). Stopped after two attempts by the stop rule: nothing merged in the engine. Raw rows, the measuring tool (`g5_check.rs`) and the scripts are in the project folder at `afm/g5-compete/`.

## The gap

- Engine worlds 431 and 451 (2024-25): the 2nd-best Group of 5 team sits at the 62nd-66th percentile of FBS (real 80th). The power-to-Group of 5 gap is 23-25 points a game (real 17.7).
- A full-size world on main 5780e30 (seed 761, 10 years of history, stand-in games), against real cfbfastR rosters and schedules: 2016-21 the Group of 5's best teams sit at real. From 2022 the Group of 5 squeezes together: its strength spread is 0.54-0.60 of FBS's (real 0.69-0.72), its 2nd best at the 59th-66th percentile (real 72nd-80th).
- So the cause lives in the portal years.

## Ruled out

- The Group of 5's stars: by last school it has 16-20% of draft picks (real 15% before 2024, 7% in 2024-25).
- Recruiting's sorting by tier: three-stars are drafted at 12.1% from power schools and 5.2% from the Group of 5 (real 9.5% and 3.3%).
- Results following recruiting too tightly: r 0.58 (real 0.67).
- Schools reading their own unplayed backups too high: a power backup who never played reads 49.9, one who played 50.0.

## Attempt 1: the portal's bar by tier (built, measured, not merged)

A school calls an entrant only if his play clears the weakest quarter of the starters at its level, minus 2 (minus 3 more a step down; `recruiting::suitors`). Every FBS school read the bar of all FBS starters. The attempt gave each tier its own bar and made a power man at a Group of 5 school a step down. The diff is `afm/g5-compete/tools/tier-bar-attempt.diff`.

Measured on seed 761 through the 2027 season, old bar against new on the same build:

| | old bar | new bar | real 2025 |
|---|---|---|---|
| Power leavers to the Group of 5, January 2027 | 257 | 190 | 604 |
| Group of 5 leavers to the Group of 5 | 248 | 154 | 504 |
| Lower-division men into a Group of 5 school | 5.2 | 7.2 | 4.4 |
| 2027: 2nd-best Group of 5 team's percentile | 0.59 | 0.60 | 0.72-0.80 |
| 2027: power-to-Group of 5 gap (strength points) | 6.63 | 6.54 | |

Every flow moved away from real, so it was not merged.

## Attempt 2: the January 2027 probe (why the bar didn't land)

Every FBS entrant's race on 11 January 2027, both bars (`g5_check probe`):

- The new bar does open the calls: power entrants with at least one Group of 5 offer went from 36% to 64%.
- But a Group of 5 school still lands about 12 transfers a year from every origin (866 old, 846 new; real about 20). Its roster has no more room. The extra calls only changed who fills the room. Lower-division men, who clear the lower bar too, took more of it.
- Power schools call almost no FBS entrant: 0.00-0.09 power offers per power entrant. Real power-to-power moves are the biggest flow (714 in 2025). The power bar is the weakest quarter of power starters (57-61), and most entrants are backups reading 50.

## The cause, as far as traced

FBS rosters have room for about half the real transfers. On seed 761 a power school lands 8.8 transfers a cycle (real 19.7) and a Group of 5 school 12.4 (real about 20). In the real portal years the best Group of 5 teams are built from those places: power backups who start for them. In the world the room goes to high school signees and the few transfers left over. Not traced yet: whether the room is eaten by high school classes (the probe world's FBS signees read about 34 a school for 2025-26, real about 22-25; that count may include men a plain class count leaves out, so measure it first), by too few men leaving FBS rosters, or by who commits first taking a place a better man would have had.

## Gaps raised

- **FBS schools take half the real transfers** (high): a power school 2.6 from other power schools a cycle (real 10.5) and 2.3 from the Group of 5 (6.8); a Group of 5 school 3.7 from power schools (8.6). Trace the room first: high school class sizes since 2022, leavers per roster and who fills the last places.
- **Power schools never call FBS backups** (high): their bar is their own weakest starters, so a power backup who would be a power school's rotation man gets no power offer.
- **A place goes to whoever commits first** (medium): a school with one place takes the first entrant who picks it, not the best one it called.
