# Which practice changes a player?

[Decision log](../gen-2-decisions.md) · [What changed after review](history.md) · [Play evidence](plays.md) · [Next trial](phase-one.md)

**Read the experiments in order.** The first set asked whether different jobs can produce different skills. The second estimated what that might do to a class. The third isolated each position in actual plays. They have different populations, ratings and denominators. A gain in one column cannot be substituted into another.

## E1 · Competing ways to reward real work

Across stages the early isolated study used 2,355,264 training calls, 186,624 evaluation calls and 6,912 automatic games. Its final field test followed 72 synthetic QB/WR pairs across 12 classes and 16 conditions. It tracked ten QB, five WR and four CB skill slots over four annual updates with shared physical paths. Other teachable skills stayed fixed. The following tuning sample had 36 different cases. The last two columns compare mean four-year growth across the 19 ratings.

| Candidate | Points per measured QB / WR / CB skill over three years | Reserve share | Extra gain from quadrupling a repeated live call |
|---|---:|---:|---:|
| Linear per action | 7.49 / 8.30 / 6.63 | 50% | 143.0% |
| Diminishing per action | 7.75 / 7.84 / 6.87 | 67% | 38.0% |
| Discount repeated situations | 12.09 / 7.89 / 3.09 | 64% | 36.6% |
| Practice, game and rehearsal | 7.91 / 7.53 / 7.03 | 71% | 25.1% |
| Bonus for other tasks on a snap | 8.60 / 8.75 / 5.22 | 61% | 55.2% |
| Follow-up favoring practice | 7.90 / 7.50 / 7.03 | 83% | 14.4% |
| Follow-up limiting reinforcement to practiced work | 7.91 / 7.47 / 7.05 | 76% | 12.2% |
| Finite period with independent rewards | 7.89 / 7.57 / 7.01 | 69% | 0.34% |

Five refinements included prior-year rehearsal and a different response curve. Three passed a provisional screen. The leading comparison, called **window**, measures a player's actual work against the ordinary workload for that position and skill. A practice rep can teach alone. Applying something practiced carries extra value. There is no automatic broad award for being on the field.

### Reproduce the candidate calculation

Let E be reference exposure from a separate sample. A usual period has 36 practice calls and 72 live calls. For one player and skill, p and l count eligible practice and live work. C is a test multiplier for feedback on that pairing, ordinarily 1.

```text
P = 3p / E
L = 1.5l / E
s(x) = 2x / (1 + x)
work = 2.70084911 × [0.35 s(P) + 0.35 s(L) + 0.30 C s(sqrt(P L))]
cost(r) = min(r,60) + 32 × expm1(max(r−60,0) / 32)
level(w) = min(w,60) + 32 × log1p(max(w−60,0) / 32)
new rating = level(cost(old rating) + work)
```

This common cost rises above 60. No personal cap enters the update. The 25% variant multiplies work by 1.25 before conversion. In the 288-live-call stress comparison the experiment explicitly divided L by four. It imposed the time limit. A real week, missed sessions, repetition across related concepts and equivalent work at different levels remain uncalibrated. Budget the time once, count one action per player and skill, and avoid rewarding a single motion twice through blended labels.

## E2 · Specialization survived a new call sheet

| Four-year result | Longer calls | Quick calls |
|---|---:|---:|
| Short accuracy | +7.69 | +11.89 |
| Deep accuracy | +11.08 | +3.95 |
| Play recognition | +10.76 | +10.50 |
| WR catching | +7.93 | +11.61 |
| Deep completions on unfamiliar concepts | 523/1,340 | 490/1,369 |
| Automatic game yards per dropback | 6.70 | 6.71 |

All 72 passers specialized in the expected direction. That uniformity itself warrants scrutiny. The unfamiliar deep advantage was 3.24 percentage points with a paired 95% interval from 1.19 to 5.03. It was uncertain in automatic games. The quick group had advantages elsewhere. Matching experience totals is insufficient evidence of learning transfer.

- **Uniform growth control.** The linked offense gained 6.916 yards per dropback, flat increases 6.921 and frozen ratings 6.036. The linked minus flat interval was −0.345 to +0.305. On defense the trained CB side allowed 6.73 against 6.94 fixed and 6.67 flat.
- **Higher rewards.** A 25% increase added 0.273 yards per unfamiliar call, interval +0.136 to +0.387. The automatic-game result was +0.094 yards per dropback, interval −0.195 to +0.387. Completion rates went from 58.79% to 60.06% on unfamiliar calls and 60.27% to 60.38% in games.
- **Volume.** Repeating Four Verticals 72 versus 288 times moved deep gains from 10.32 to 10.35 under the imposed time limit. The later yardage difference was +0.007, interval −0.017 to +0.035. This does not resolve an unlimited weekly schedule.
- **School opportunity.** Separate 72-case tests gave regular work with weaker feedback +9.39 per tested QB skill and limited work with stronger feedback +7.95. At ordinary feedback, 72 live calls gave +10.46, 18 gave +7.23 and practice alone +3.67. The feedback inputs of 0.65 and 1.35 were deliberately contrasting cases. School selection, real competition and an actual staff were absent. Earlier 2.47× and 3.87× starter advantages mixed several causes. Suggested 14% and 24% differences against different reserves were hypotheses.

## E3 · Why the upper end is still open

This was a **projection** on 24 historical synthetic classes. The sample comprised high-school graduates from the top 4% by position, with 2,895 QBs, 6,798 WRs and 4,960 CBs. Researchers reassigned recorded four-year histories and used flat growth for unmeasured jobs. These are 14,653 inputs to a projection. They did not play 14,653 independent careers.

Well-rounded meant at least three quarters of key teachable skills at the corresponding Original class medians or higher. Exceptional meant reaching the Original within-class, within-position 99th percentile of weighted open skills. The counts measure different things.

| Path | Well-rounded QB | Exceptional QB | Exceptional WR | Exceptional CB |
|---|---:|---:|---:|---:|
| Original | 650 | 48 | 72 | 72 |
| Flat | 314 | 4 | 7 | 15 |
| Ordinary linked | 321 | 4 | 7 | 15 |
| Linked rescaled to Original mean | 380 | 4 | 7 | 17 |
| Replayed with 25% higher rewards | 583 | 5 | 11 | 20 |

At the same QB mean of 52.73, Original's spread was 5.77 and the linked projection's 3.14. Giving one fixed quarter all individual feedback for four years produced 15 exceptional QBs and excluded 2,172 from individual review. The research recommendation is to reject that trade. Test plausible sources of shared learning, changing access and differences in preparation. Do not select winners at birth to fill a quota.

### Paired lessons and a moving benchmark

Of 571 QBs initially in the bottom fifth at medium accuracy, 42 reached both Original medium and deep graduation medians under Original. A noisy diagnosis targeted the lowest estimated quarter for two years and reassessed in year three. The proposed lesson replaces half of the 35% practice term across ten covered tasks.

| Projected full-work path | Clear both fixed marks | Clear both contemporary medians |
|---|---:|---:|
| Linked without a lesson | 0 | 0 |
| Ordinary reward raised by 25% in the calculation | 0 | 0 |
| Full reward to both with game reinforcement | 324 | 92 |
| Even split with game reinforcement | 34 | 13 |
| 50% of displaced practice to each | 41 | 14 |
| 55% to each | 64 | 28 |
| 60% to each | 87 | 35 |

A 55% pair spends 110% of displaced value across two genuine tasks. Applying that to every label would manufacture growth. An earlier calculation took 17.5% of all linked work and discounted exposure twice. That gave 53 regular, 1 late and 0 limited successes. Correcting funding and the second discount yielded 64, 20 and 7 on the final histories. Earlier tuning histories gave 58, 23 and 3. These are projected lessons. The live comparison is still open.

## E4 · What transferred with the passer held fixed?

A separate 12-team pilot calibrated 96 synthetic FBS rosters, first 48 and another 48. Four representative cycles used 36 practice and 72 live calls per scrimmage unit, plus separate specialist periods of 16 and 32. The study compared 38 non-QB position–skill combinations, 801,792 scheduled scrimmage calls and 202,752 specialist operations including exams and repeated controls. The 12-point technique copies and the LB and TE follow-ups were extra. No aging, full seasons or transfers. Current AFM synthetic players retained their initial correlations.

For each exam, restore the original team and insert the mixed-practice gains of **one** group including its reserves. Use a fresh opponent and the same test seeds. The following are pooled results. The favorable column counts numerical improvements among 96 paired teams, excluding ties. A logged block can be one of several entries in a snap.

| Group | Measure | Original roster | That group trained | Favorable |
|---|---|---:|---:|---:|
| RB | Team yards per called run | 6.29 | 6.36 | 53 |
| WR | Group catches per 100 pass calls | 22.60 | 28.28 | 81 |
| TE | Group catches per 100 pass calls | 32.16 | 40.19 | 90 |
| OT | Logged losses | 5,148/20,690 | 3,828/20,352 | 93 |
| IOL | Logged losses | 9,910/35,263 | 7,255/33,778 | 95 |
| EDGE | Logged wins | 4,331/21,489 | 5,254/21,728 | 94 |
| DT | Logged wins | 7,766/29,870 | 9,931/31,197 | 96 |
| LB | Misses among tackles and misses | 573/5,387 | 503/5,780 | 67 |
| CB | Team yards allowed per pass call | 9.62 | 8.98 | 69 |
| S | Team yards allowed per pass call | 9.62 | 9.00 | 84 |
| K | Field goals made out of 12,288 | 8,440 | 9,061 | 96 |
| P | Inside the 20 out of 12,288 | 4,328 | 4,446 | 61 |
| LS | Bad snaps out of 24,576 | 46 | 22 | 23 |

**Player and team outcomes can diverge.** RB vision rose 8.69 points, but yards went 6.24 to 6.41 in the first half and 6.35 to 6.30 in the repeat. A carry is a weak proxy for reading a lane. The WR group caught more, yet team passing went 7.93 to 7.86 yards per call. The control recorded 41,529 untargeted WR routes in mixed training. OT losses fell alongside pressure, 29.09% to 26.58%. DT changed rushing allowed from 7.35 to 7.02. On long snaps 73 teams tied. These group effects cannot be added.

### Same time, different practice

Run-heavy used 27 runs and 9 passes, pass-heavy the reverse. The live script stayed balanced. RB vision gained 9.45 versus 7.37, but RB protection 8.18 versus 11.33. TE run blocking went 9.36 versus 7.58. OT protection went 6.96 versus 8.95, IOL 7.57 versus 9.77. EDGE shedding gained 9.71 versus 7.63, DT hand use 7.27 versus 9.34.

Facing man families on 15 versus 3 of 18 practice passes gave CB man +9.41 versus +6.60 and CB zone +6.95 versus +10.06. Safety zone remained close at +8.28 versus +8.54. A safety can play zone in a man call. Fourteen field goals with two punts versus the reverse produced K long accuracy +10.05 versus +6.18, P placement +6.42 versus +10.06 and LS snapping +8.54 in both. The holder earned no punt credit.

### The linebacker correction

The fixed list names Sam, Mike and Will. The generic count of two selected Sam and Mike. The nickel and the tested three-four base use Mike and Will. Forty of 96 Sams received no work. Four-man versus frequent linebacker rush practice originally gave +2.02 versus +6.39 on the first 48. With the original definition across 96 it was +2.03 versus +6.48. Including all three gives **+2.45 versus +7.95**. The two regulars alone give +3.37 versus +10.95. The workload reference still needs recalibration by actual package.

A follow-up reproduced all 5,760 original LB skill rows, then swapped Sam with Mike in practice cycle two and Will in cycle four. The live order stayed fixed. Among the 40 unused Sams, practice rose from zero to 69.2 snaps, live stayed zero, tackling rose 1.84, zone 2.21 and blitzing 1.53. Mike's tackling growth fell from 10.77 to 9.20 and Will's from 11.16 to 9.52. A real choice has a cost. The ideal rotation is open.

### The raw technique comparison

Copies of the second 48 teams began 12 points lower on each tested non-QB technique with physical tools fixed. With live work only, mixed work and mixed work paid 25% more respectively, OT protection gained 3.72, 10.27 and 12.59. DT shedding gained 3.62, 10.19 and 12.53. CB man gained 3.78, 10.50 and 12.88. K long accuracy gained 3.72, 10.47 and 12.95. TE protection gained just 0.53, 1.06 and 1.32.

At the higher rate 73 of 96 tackles recovered their original **starting** protection rating. Their normally skilled copies developed too and finished 9.27 ahead on average. Zero of 48 first tight ends erased the protection gap. These lowered profiles were deliberate stress cases, with no inference about their natural frequency.

[Why the tight end saw so little protection work](plays.md) · [What Phase 1 changed](phase-one.md)
