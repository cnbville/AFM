# What happened before the box score?

[Decision log](../gen-2-decisions.md) · [Development](development.md) · [Scouting](pathway.md)

**A call creates a job. A player may get an opportunity to execute part of it. The result still depends on teammates, opponents, timing and chance.** Keep those steps separate when grading, teaching and scouting.

Consider a first-down shot against two high safeties. The outside receiver wins his release. The safety widens to him. A blitzer comes through before the throw develops. The passer hits the back underneath. The receiver can work on release and route timing and may have moved the safety. Nobody learned whether he could catch that pass. The passer may have made exactly the right decision. The free rusher may reveal a protection mistake, a conflict in assignments or a defender beating his man. A pressure flag alone cannot distinguish them.

## What prompted the engine review

The historical study inventoried 46 concepts and 900 formation–role entries. In 900 synthetic games across five levels there were 54,816 dropbacks. Of 51,807 ordinary pass orders, 13,007 had automatic receiver promotion and 20,335 opened with a different role after all changes. The counts overlap. A ranking-only perturbation changed the first role in 4,506 of 12,000 scripted Stick calls. Ranking can affect deployment and play choice before the snap. Once the call and tag are fixed, improving a teammate's actual release or route should affect the football picture through his execution.

A separate opening test found 632 possible X openings on 3,381 Four Verticals calls. Of those, 462 were untargeted and 201 had no recorded main or outlet evaluation. On Mills the relevant role was outside the read list on all 709 such openings. These were film-review candidates under a particular geometric screen. They cannot establish 709 missed throws.

**The first alert prototype failed a football test.** On 6,236 common third-and-three Stick looks the conditional alert gained 2.20 more yards per play but converted only 3,573 versus 4,313 and turned it over 148 versus 85 times. Preserve short-yardage purpose. A later first-down X go alert on Four Verticals tested a different decision.

In another check, 2,228 of 48,708 named throws were graded in an accuracy band with zero weight in the original release blend. The engine used distance forward from release to intended point while results used depth from scrimmage. Preserve initial weights, intended point, true miss and any receiver rescue. A charting band is a risky substitute for the skill the engine actually exercised.

## The missing outside receiver

A reconstruction of the earlier mixed-practice, Four Verticals-live test matched 288 player-cycle summaries and 5,472 skill rows. The added trace established what the old aggregate could not.

| Stage | Count |
|---|---:|
| Scheduled live calls | 20,736 |
| Legal calls with the tracked WR at X on the go route | 19,435 |
| X began fourth | 19,408 |
| Ordinary progression reached him when fourth | 8 |
| Hidden rating rule promoted him first | 27 |
| Expanded search considered X on any snap | 3,680 |
| Last recorded commitment to X | 33 |
| Booked targets to X | 28 |
| Outside reach / defense intervened on a reachable pass / hands test | 19 / 4 / 5 |
| Catches / charged drops | 5 / 0 |

The searches can overlap. All 28 targets came from the expanded scan. Four sacks and a scramble separate commitments from targets. Two interceptions are included in the 23 failed targets. The back was eligible as an outlet from the second read. Among 15,312 targets the back got 6,940, slot 5,004, Z 2,401, TE 939 and X 28. X ran 19,433 routes, faced 6,192 jams and had 3,856 delays. The passer faced pressure 10,044 times. Paying only catches would erase almost everything those two players worked on.

At the first decision sample, X's projected point was beyond current range on 9,352 of 19,208 snaps with a sample. Range includes the diagonal from the QB after his drop. Another diagnostic found 2,464 plays with a precommitment tick, projected depth of at least 20 yards, modeled window at least a yard, no urgency or scramble extension and pressure at or below 0.6. X never entered the main candidate scan on 2,258. Separately, 91 plays met the depth and window test only after commitment and before release. That second count omits the pressure screen. A fleeting window, a legal read and a bad decision are different judgments.

A second all-vertical sample illustrated concentration. One of 72 receivers accounted for 64 of 69 live hands checks. His starting catching was already 83.45. When promoted first, he got 83 targets and 56 catches on 141 calls. When fourth, he got zero targets on 117 calls. His passer's range changed too. This selected case cannot establish causation.

### Frozen-player comparison

A 52,272-call pilot preceded a 104,112-call check with 72 different pairs, changed opponents and a changed defensive menu. These totals include receiver swaps, Stick and Inside Zone. Each row here has 5,184 scheduled first-down Four Verticals calls. Accepted penalties and no-plays account for different legal totals.

| Order | Legal | X targets / catches | Slot / Z targets | Picks | Yards per legal call |
|---|---:|---:|---:|---:|---:|
| Existing | 4,927 | 56 / 29 | 1,322 / 501 | 250 | 5.91 |
| Stop promotion, consume its draw | 4,935 | 17 / 5 | 1,877 / 28 | 256 | 5.18 |
| Written order, remove draw | 4,934 | 11 / 3 | 1,880 / 31 | 236 | 5.35 |
| X always first | 4,911 | 1,843 / 432 | 92 / 25 | 226 | 5.89 |
| Conditional X go alert | 4,926 | 173 / 56 | 1,773 / 31 | 243 | 5.75 |

The ordinary order was slot, TE, Z, X, back. Disabling hidden promotion alone with its draw retained cost 0.73 yards per legal play, paired interval −1.14 to −0.37. The same mechanism had supplied many Z opportunities. X always first buried the other routes. The alert checked time, projected depth, at least half a yard of modeled window and estimated safety closing distance at the first read. Those thresholds are test choices. Across 161 activations legal in both variants it added 49 X catches versus zero and raised team picks from 7 to 14. It improved yards by 0.40 over written order, but the difference against existing AFM was uncertain.

Under the alert, an extreme strong-X swap gave 1,207 targets and 486 X catches. A strong-slot swap left X at 172 and 57. On Stick, boosting X in existing AFM moved him first on 3,489 of 4,931 legal calls, displacing the TE from the slot sit / TE flat pair. The proposed next shot test reads the outside go and adjacent seam together, keys the help defender and preserves the hot outlet. Mirror the test. Avoid a universal safety-count rule.

For film reconstruction, case 6912 rank 8, key 1749761407, committed to the back under pressure at 2.30 seconds. X first cleared the window test at 2.60 when the ball came out. Case 6924 rank 1, key 2650311483, had a projected 3.62-yard window at 2.30 with 5.73 yards of range left. These explain why time of commitment belongs in the evidence.

### What stayed after extra attention stopped?

Earlier first priority added 38.44 WR yards per game while active. After removal the difference was −1.35, interval −3.66 to +0.79. Four Verticals priority prevented zero delays in 13,724 matched jams. Redirecting 6% of existing five-skill gains to release prevented 285 in 13,563. This supports checking a taught action later. The five-skill budget itself was retired.

Six later schedules on the same 72 pairs used 36 practice and 72 live calls per cycle for four cycles. Each schedule had 31,104 calls. The higher rate affected all 19 measured jobs. Do not mix this sample with the concentration example above.

| Practice / live | Players with any hands work, ordinary | Ordinary catching gain | Gain at +25% | Ordinary route gain |
|---|---:|---:|---:|---:|
| Mixed / mixed | 72/72 | 9.79 | 12.32 | 10.43 |
| Mixed / Four Verticals | 72/72 | 3.43 | 4.36 | 9.13 |
| Four Verticals / Four Verticals | 6/72 | 0.026 | 0.031 | 7.85 |

One raw pair in class 6901 gained 14.33 deep accuracy and zero catching on verticals throughout. Mixed practice with the live menu unchanged gave seven practice hands checks, zero live hands checks, +2.89 catching, +11.50 deep accuracy and +4.82 medium. Mixed work throughout gave that WR 23 checks and +7.89 catching. This is a coaching tradeoff for one pair.

## The tight end and the protection label

First TEs averaged 194 routes and 2.86 logged pass blocks over four mixed cycles in the all-position study. The pilot reference was only 0.58 logged pass blocks per cycle. Among 130 first-TE cycles with exactly one, the unadjusted denominator gave 1.44 lesson points on average. A minimum reference volume of nine reduced this to 0.34 across 130 such cycles. The guard affects other low-volume jobs too. The counts do not guarantee identical events in the two treatments.

In a separate frozen test, 24 teams each ran 72 Play-Action Shots per variant. A duplicate registered play had to match the original record on every seed. The Max protection label coexists with an explicit corner route for the first TE. He ran 1,630 routes on 1,633 legal plays with 60 hands checks and no booked pass blocks. Giving him an explicit block and removing him from the reads produced 1,615 assignments and 662 logged blocks. The breakdown was 61/537 against four rushers, 123/529 against an LB blitz and 478/549 against a DB blitz.

The log can omit some help and released contact. Keep separate records for scan, assignment, pickup, engagement, recovery, release and result. A correct check with nobody to block can demonstrate recognition. It supplies no direct evidence of sustaining contact.

## Engine review register

These are proposed tests and open engineering questions. The first experiment should preserve the existing movement and contact model as a control. The historical method used synthetic calls and private observation, with no change to public stats.

| ID | Boundary to investigate | Falsification or recovery check |
|---|---|---|
| R1 | Movement, contact, coverage execution, throwing, catching | Isolate a timing, speed, spacing or arrival problem before rebuilding a physical subsystem. |
| R2 | Staff choices, dependencies and promises | Change private receiver rank alone after the call is fixed. Preserve the called role. Then change real skill and let execution differ. Respect literal existing target promises until expiry. Track new designed opportunities separately. |
| R3 | Concept-specific reads | Vary safety rotation after an identical shell, picked-up versus free rusher and a win just before versus after commitment. Compare Stick and X alert on first-and-ten, third-and-three and third-and-six. Report conversions, turnovers and concentration alongside yards. |
| R4 | Option reads | Re-run Bubble, Slant and Glance separately on the target revision. Clone at the first real choice, preserve draws and genuine nested decisions. Compare both forks with a matched pass mix and vary conflict defender, leverage, box, blocking, pressure and yards after catch. |
| R5 | Responsibility over time | Preserve assignment changes, help, clear-outs and switches. A player nearest the ball need not have owed the route. An empty zone is not a successful coverage challenge by itself. |
| R6 | Execution and attribution | Hold placement constant and swap hands, then reverse. Test pass protection, actual rush move, helper, stunt and contain. Test an action's predictive value against unfamiliar opponents before using it as a long-term grade. |
| R7 | Permanent growth | Observe first. Stress one repeated family, equivalent renamed calls, varied jobs and zero exposure. A routine play cannot train every skill merely through volume. |
| R8 | Versions, speed and recovery | Compare an isolated reference build with per-game versioning. Check omitted version, old replays, mixed parallel games, custom play IDs, missing roles, live answers, interruption and reload. Record hashes, peak memory, save size, load and season times. |
| R9 | Access to evidence | Compare diagnostic logs to box scores, film, player boards and CPU inputs. Reject a route by which unearned information reaches a consumer. |

**Option evidence is revision-sensitive.** An older fork experiment found follow versus a fixed mix worth −2.28 points per 100 on Bubble (1,692 pairs), +1.14 on Slant (1,779) and +2.65 on Glance (2,102). Slant's interval included zero. Zone Read and Triple Option were separate run decisions. Later code changed RPO logic. Retire the earlier diagnosis as a claim about today's behavior. Preserve the fork design.

### Where to check the code

Paths are relative to [the engine source](../../../crates/afm-engine/src/). Reconfirm symbols on the chosen revision.

- Intent and legal alternatives live in `game/playbook.rs` and `game/designer.rs`. Check personnel, missing receivers, motion, checks, tags and custom concepts after resolution.
- Setup, personnel and replay pass through `game/flow.rs`, `game/live.rs` and `game/replay.rs`. A delegated live game may rebuild from earlier inputs.
- Read choice, pressure, routes and help live in `game/scrimmage.rs`. Inspect the ordinary read, late search, `window`, `rpo_pull`, `read_option` and `option_pitch`. Contact and release records are also in `game/sim.rs`.
- Check `game/stats.rs`, `game/reads.rs`, `game/kicking.rs` and `results/mod.rs` for credit, special teams and downstream effects. A short private event should preserve game, snap, participant, duty, opponent, help, observable cue, timings, commitment, execution and confidence. Preserve unknowns.
- Compare recording on/off and worker counts using the reference hash tools and match-engine tests. Verify high school, small college, FCS, FBS and NFL separately. Test the cost of compact per-week skill records against full histories, transfers, overflow and midweek saves. Reuse existing technique records where valid. No memory budget or migration plan has been approved.
