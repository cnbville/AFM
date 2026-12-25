# NFL outside runs: where the yards come from

State on 2026-12-25, 07:50 UTC: cause found, **nothing fixed yet**. The lane was paused before the first try at a fix (both tries of the stop rule are left). No engine code has changed.

World seed 659's NFL clubs of October 2025, 1,360 games on seed 1, backs' designed runs. "Tackle work" is pull request 1632 on top of 1602.

| Yards a carry | Outside | Inside | All |
| --- | --- | --- | --- |
| Main (`bbc14bac`) | 6.42 | 3.85 | 4.60 |
| Main with the tackle work | 5.77 | 3.87 | 4.42 |
| The same runs, stopped runs sorted by where they were stopped | 5.00 | 4.13 | 4.42 |
| Real (nflverse 2024) | 4.72 | 4.26 | 4.36 |

## Two causes

1. **The check sorts stopped runs wrongly (about 0.8 of the 1.05 yards left).** A run that never crosses the line has no crossing spot, so `match_check` sorts it by its call. An inside call that bounced outside counts as outside when it got through and as inside when it was stopped. Real play by play gives every run its side, stopped or not. 29.7% of the runs never cross; 3,577 of those 18,825 were inside calls stopped outside. This is also why outside runs stopped for no gain sat near 11% (real 23%) whatever the two earlier lanes changed.
2. **The ball reaches the runner to the edge before it could in life, so nobody inside can get there.**
   - The toss is played as a handoff right behind the center: the back has the ball 0.63 s after the snap, runs at full speed with no read (`press` 0) and crosses the line after 1.87 s, 8.4 yards wide. Backs on every other call cross after 2.2 to 3.1 s; the code's own real number is about 2.76 s. The nearest linebacker is unblocked five times in six but 2.6 yards inside him. A toss gains 7.70 (2,425 runs, 3.8% of the backs' runs); outside zone gains 4.38, inside zone 4.31.
   - The jet sweep has the same cause: the motion man takes it 0.22 s after the snap, 1.3 yards behind the line, also when the quarterback stands five yards back in the gun (half of them are from the gun or pistol). He crosses after 0.81 s. Receivers' jet sweeps gain 8.99 (2,600 runs). They aren't in the table, which counts backs only.

Real, from search summaries (the pages were not opened): jet sweeps 882 yards on 174 in 2017 and 1,883 on 309 in 2018, so 5.1 and 6.1 a carry ([PFF](https://www.pff.com/news/pro-examining-the-jet-sweep-revolution-of-the-2018-nfl-season)); tosses 4.4 a carry for the league without Derrick Henry, by Sports Info Solutions, season not stated ([Baltimore Banner](https://www.thebanner.com/sports/ravens-nfl/ravens-derrick-henry-toss-pitch-plays-running-offense-commanders-GR2QW57AINBYBGCGVYEK72ISEE)).

## Next (proposed, not confirmed, not measured)

1. The pitch and the jet handoff happen when and where the ball can get there. Toss: the quarterback stays near his spot, the back runs flat and catches it about 1.0 s after the snap, about 6 yards deep and 4 yards wide, then presses the edge at about 5 yards a second and reads his lane like any other back. Jet: in the gun the snap first needs its time to reach the quarterback, and the handoff is in front of him. These sizes are first guesses to measure.
2. Keep on the play record where a stopped run ended across the field, and use it in the three places `match_check` sorts runs and in the play by play's gap (`game_log::run_gap`, which gives stopped runs none).
3. Measure on the NFL, FBS and high school, alone and with the tackle work. By arithmetic only, tosses at 4.7 to 5 put outside runs at about 4.7 and all runs at about 4.3 with the tackle work (real 4.36), so watch the total.

Not checked: tosses and jets by call at FBS and high school (the same code; the option's notes give high school 10.8 a toss and 10.4 a jet sweep). Short outside runs still never go out of bounds (0.0% of 1 to 4 yard runs, real 12.9%), which is a cause of its own.

The trace build's patch, scripts and read-outs are in the project folder at `afm/nfl-wide-runs/`.
