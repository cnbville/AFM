# Phase 1B · Which offensive skills can a player practice together?

[Decision log](../gen-2-decisions.md) · [Phase 1A](phase-one.md) · [Play definitions](plays.md) · [Growth calculation](development.md)

**23 December 2026 · Q03 finding · D05 and D10 · First offensive comparison.** A receiver can fight through a jam and run a route on the same play, even if the ball goes elsewhere. The same receiver can also run 142 routes and never encounter a jam. Both happened in this trial. A rule that always pays for both skills invents work. A rule that pays only for the combination erases good work.

**Recommendation for review.** Count each player's actual tasks, keep credit for work done alone and let a coach direct limited attention when tasks overlap. Use an even split as a control. Leave the size of any extra benefit open. With the same total credit, alternating the coaching focus and dividing each opportunity produced very similar results. A coach who focused on one skill could still win a particular matchup.

## What a practice decision cost

The first, second and third receivers are the original depth chart ranks on each of 96 teams. On the usual schedule, all 96 third receivers ran at least 122 routes. **Twenty-four never faced a jam on a route.** One third receiver ran 142 routes, reached seven catch attempts and caught five balls. His two teammates had 61 and 59 chances to work on release and route together. He had zero. The first question for his coach is where he lines up and whom he faces.

We switched the first and third receivers in the practice order for cycles two and four. That moved 72 scheduled snaps per team, half of them pass calls. We kept the original order for every live period and the final exam. No extra practice was added. The results below follow the original player through the swap.

| Original rank | Median paired reps, usual → switch | Total paired reps, usual → switch | Mean route gain, usual → switch | Mean release gain, usual → switch |
|---|---:|---:|---:|---:|
| WR1 | 64 → 54 | 6,144 → 5,200 | 4.90 → 3.52 | 5.11 → 3.68 |
| WR2 | 61 → 61 | 5,882 → 5,870 | 5.17 → 5.16 | 5.34 → 5.33 |
| WR3 | 1 → 12 | 155 → 1,110 | 0.24 → 1.30 | 0.24 → 1.30 |

The room went from 12,181 paired opportunities to 12,180. Every third receiver now got at least four. The reported gains include **only the paired lesson** under the 50/50 calculation below. They exclude the value of all ordinary routes. A player with zero paired credit still did useful work.

On unfamiliar calls with the original order restored, the swap cost **0.24 team yards per scheduled pass** (paired difference −0.243 ± 0.198), 0.72 WR catches per 100 calls (−0.72 ± 0.59) and 1.12 percentage points of clean releases against jams (−1.12 ± 0.51). This measures the immediate cost in this particular script.

**What if WR1 is unavailable?** We moved the original WR3 to first, kept WR2 second and promoted WR4 to third for the same exam after each practice plan. A preliminary check caught the original WR1 appearing despite being placed last. We discarded those results and removed him from both test rosters. Every legal snap then included the original WR3. Compare the two practice plans within this replacement lineup.

- WR3’s jam win rate rose from **38.03% to 40.50%**, a gain of **2.48 ± 0.73 percentage points**. His new role tested the skill the coach had given him more chances to practice.
- Team yards per scheduled pass moved from 7.18 to 7.13 (−0.045 ± 0.111). That is inconclusive. The promoted player had 85 → 100 targets and 34 → 37 catches across 6,912 scheduled passes per plan. He received no target at all on 54 → 48 teams. Investigate his role in the [read order](plays.md) before judging his hands or the general value of rotating players.

This is evidence that practice access can change a specific matchup. It leaves open how often a coach should pay the immediate cost, whether the improvement lasts and what other schemes would do.

## Which opportunities actually coincided?

Each count below requires both opportunities on one legal snap for the same player. A loss still counts. The first and second columns of skills also define the two single-focus plans in this trial. The order of the names does not imply the order of the actions.

| Position | First skill | Second skill | Joint opportunities | What counted and what could fool us |
|---|---|---|---:|---|
| QB | Quick release | Footwork | 17,460 | Targeted throw reaching placement, excluding throwaways. The motion uses both skills. This cannot tell us whether the passer set his feet correctly. |
| RB | Ball carrier vision | Elusiveness | 19,987 | Designed run with possession and a recorded tackle or a missed tackle against the carrier. Both are proxies. A runner can be tackled immediately with no viable alternative. |
| WR | Route running | Release | 12,181 | A jam resolved at the line and the route advanced while a pass was possible. Of these, 10,220 were untargeted and 5,524 involved a held release. These groups overlap. |
| TE | Catching | Ball tracking | 2,975 | The player tracked the throw and reached the hands check. This included 582 without a completed catch. Another 1,148 flights never reached the hands check. |
| OT | Pass blocking | Footwork | 34,060 | A logged pass engagement on a pass call. Footwork enters the pass set against each rush type even though it has zero OT profile weight in the intake table. |
| IOL | Run blocking | Hand use | 41,596 | A logged non-pass block on a designed run. Hands enter the block calculation. This cannot grade the protection call or communication. |

The large totals for the line include several players per snap. No one can earn a second opportunity in the same skill by facing a second defender or spending another tick on the same play.

- **Other combinations worth trying.** WR route plus hands occurred 7,965 times, including catches and failures. WR body control and contested catch coincided 511 times. Tight ends had 16,190 run block and hand use opportunities. Backs ran a route and reached a hands check 2,463 times.
- **Competing assignments.** Tight ends ran 22,494 routes and logged 881 pass blocks. Zero player-snaps contained both. Reserves took 595 of the pass blocks. Backs also had zero pass block and route overlaps. A scan can end without contact. In this script, 73 of 93 marked back scans had no logged pass block. A missing block cannot grade the scan.
- **A tempting false positive.** AFM weighs speed, power and finesse when a rusher selects a move. An anchor lookup can occur before a speed rush. Require the actual move and the blocker who faced it before counting bull-rush work. See the pinned [rush selection and block calculation](https://github.com/cnbville/AFM/blob/9b23a51d8c45a668bb6d436209513cef084ce9f7/crates/afm-engine/src/game/sim.rs) and [throw, jam and catch routines](https://github.com/cnbville/AFM/blob/9b23a51d8c45a668bb6d436209513cef084ce9f7/crates/afm-engine/src/game/scrimmage.rs).

## Does the choice travel to new opponents?

We changed one position group at a time, including any reserves who earned credit. Everyone else kept the original ratings. The fresh opponent and call menu were the same across plans for that team. Higher is better in every row.

| New-play outcome | Fixed | First only | Second only | Alternate | 50/50 | 55/55 | 60/60 | 50/50 less first only |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| QB completions per 100 pass calls | 54.02 | 54.48 | 54.28 | 54.53 | 54.54 | 54.57 | 54.53 | +0.06 ± 0.71 |
| RB team yards per run call | 6.05 | 6.22 | 6.24 | 6.22 | 6.21 | 6.25 | 6.25 | −0.015 ± 0.113 |
| WR clean releases per 100 jams | 53.17 | 53.12 | 71.17 | 63.07 | 63.01 | 64.00 | 65.11 | +9.88 ± 1.04 |
| TE catches per 100 pass calls | 29.47 | 32.28 | 30.53 | 31.55 | 31.54 | 31.74 | 31.84 | −0.74 ± 0.37 |
| OT pass blocks won per 100 | 70.79 | 77.46 | 72.62 | 75.39 | 75.39 | 75.75 | 76.18 | −2.07 ± 0.52 |
| IOL run blocks won per 100 | 62.94 | 69.95 | 65.65 | 67.86 | 67.85 | 68.40 | 68.79 | −2.09 ± 0.51 |

The choice depends on what the coach wants. Release alone won the most jams. Route work alone yielded 24.06 WR catches per 100 pass calls, release alone 21.98 and the even split 23.67. Compared with release alone the split gained 1.69 ± 0.78 catches. Compared with routes alone the difference was −0.39 ± 0.72. No one should use only the jam column to pick a receiver plan.

Grade the line separately from team output. The even split gave both line groups more wins than fixed ratings, but focused blocking won about two more duels per hundred than the split. Even 60/60 fell short of focused blocking on both measures. The QB and RB comparisons between the even split and the first skill alone were inconclusive.

## Is there a benefit to learning both at once?

| Plan | Starters gaining at least three in both | Starters gaining at least five in both | Credit spent per eligible lesson |
|---|---:|---:|---:|
| Fixed | 0 | 0 | 0 |
| First only or second only | 0 | 0 | 100% in one skill |
| Alternate focus | 910 | 234 | 100% |
| Share 50/50 | 909 | 236 | 100% |
| Share 55/55 | 931 | 416 | 110% |
| Share 60/60 | 941 | 577 | 120% |

The denominator is 1,056 original starters, including 24 without a single paired opportunity. At 50/50 the five-point counts were QB 35/96, RB 14/96, WR 82/288, TE 2/96, OT 45/192 and IOL 58/288. Only 92 of 1,344 reserves got paired work, all tight ends. None of the reserves reached five in both skills. These thresholds describe the output of this formula. They have no status as player grades or targets.

**Why alternating looks so similar.** We split the credit after calculating the value of the joint workload. Alternating changes which skill receives an odd rep. Equal totals otherwise produce the same gains. The largest difference on either rating was 0.34 points. The experiment contains no extra memory, interference or reinforcement from teaching two linked cues together. The near tie is expected under this rule. The 55/55 and 60/60 plans assume more learning for the same time. Their larger counts cannot establish that the bonus exists.

## Can teammates manufacture a lesson?

We held the learner's ratings fixed and changed only OL run blocking on runs or QB short, medium and deep accuracy on passes. The low and high versions moved the relevant ratings by −12 and +12 within 1–99. These large shifts test sensitivity. The table counts player opportunities over the same scheduled calls. A play may end differently, including a penalty or a new target.

| Opportunity | Low | Original | High | High less low per team |
|---|---:|---:|---:|---:|
| RB carry and tackle proxy | 19,837 | 19,987 | 20,024 | +1.95 ± 0.68 |
| WR route and jam | 12,233 | 12,181 | 12,146 | −0.91 ± 0.65 |
| WR hands check | 7,464 | 7,986 | 8,320 | +8.92 ± 0.99 |
| TE ball tracking | 4,135 | 4,123 | 4,122 | −0.14 ± 0.22 |
| TE tracking and hands check | 2,779 | 2,975 | 3,156 | +3.93 ± 0.61 |

A better throw can genuinely create work. A TE with a less accurate passer still tracks nearly as many balls but gets fewer chances to catch them. Preserve the tracking opportunity even on an unreachable ball. Grade catching only when the ball reaches the hands check. The runner needs a stronger observation before permanent credit. The two line conditions had 596 player-snaps qualifying only with the weaker line and 783 only with the stronger one. Their small net difference hides substantial changes in which plays qualify.

## What we can currently observe

| Key skills by position | Event observed | Proxy only | Still open | Total |
|---|---:|---:|---:|---:|
| QB | 7 | 4 | 3 | 14 |
| RB | 3 | 2 | 4 | 9 |
| WR | 6 | 1 | 2 | 9 |
| TE | 9 | 0 | 4 | 13 |
| OT | 3 | 0 | 5 | 8 |
| IOL | 3 | 0 | 7 | 10 |
| **Offense** | **31** | **7** | **25** | **63** |

An event identifies a task or technique the engine used. It cannot certify correct execution or learning. A proxy marks a situation in which the skill might have mattered. Open means no sufficiently specific observation in this test. Frequency matters too. Only 12 TE jams appeared. No broad claim about TE release is warranted.

[Phase 1A](phase-one.md) changed 18 offensive keys in one driver. This test varied 11 keys and OT footwork in separate comparisons. Six of those keys overlap with 1A. The five new ones were QB quick release and footwork, RB elusiveness, TE tracking and IOL hand use. The 23 distinct keys span separate trials. Keep the original all-position result of 40/137 attached to its original experiment.

## How to check the comparison

1. **Population.** The isolated [engine revision](https://github.com/cnbville/AFM/tree/9b23a51d8c45a668bb6d436209513cef084ce9f7) matched the source used for the test after the observation patch. Use the [Phase 1A](phase-one.md) synthetic FBS West Coast generation, seed formula, balanced play menus and opponents. Cases 701–712 set reference workloads. Cases 801–896 are fresh evaluation teams. Each has 25 offensive players. The 11 starter slots are one QB, one RB, three WRs, one TE, two OTs and three IOLs.
2. **Work.** Four cycles each contain 36 practice and 72 live scripts with half runs and half passes. Both are fresh simulated snaps. Practice and live are exposure labels. We held ratings fixed while recording opportunities. Of 41,472 scheduled training snaps, 39,919 survived nullified plays and no-plays. Count once per player, skill and snap. Use runs for the RB and IOL comparison and passes for the other four. Named depth preferences stay fixed except in the explicit receiver tests. Identify eligibility on the field. A receiver can lose a jam or drop a catch and still get work.
3. **Credit.** For each player and cycle use only the joint practice count P and joint live count L. E is the larger of nine and the pilot mean joint opportunities per starter per cycle. Before the floor those means were QB 44.83, RB 52.25, WR 11.19, TE 5.58, OT 44.91 and IOL 36.56. Use x = 3P/E, y = 1.5L/E, s(t) = 2t/(1+t). The cycle credit is 2.70084911 × [0.35s(x) + 0.35s(y) + 0.30s(√(xy))]. Each eligible opportunity in a cycle gets an equal share. Alternate by player across cycles with the initial focus set by the parity of case plus rank. There is no charge for a second player doing his own job. This is a per-player budget. The staff calendar is still unmodeled.
4. **Ratings.** Add each skill's allocated credits on the [common cost curve](development.md), linear to 60 with exponentially rising marginal cost above it on a 32-point scale. Apply the inverse once. There is no personal ceiling. We excluded all other learning to isolate the paired portion. No earned work meant no change. Checks covered initial identities and ratings, bodies, untouched skills, credit totals, independent recomputation of final gains and matching calls outside the practice swap.
5. **Transfer.** Start from the original team and insert only the specified group's two ratings. Use a fifth opponent with four unseen run concepts and nine unseen passes. Each case supplies 72 scheduled calls of each relevant type, using the same seeds across plans. A nullified call contributes zero to yards, catches or completions per scheduled call. Block and release rates use logged duels, including multiple blocks on one play. The group result averages team rates equally. Opportunity totals can change. A different rate can reflect changed matchups as well as execution. Reported ± values are twice the sample standard error of 96 paired team differences. They are descriptive and unadjusted for multiple comparisons.

### Evidence files

- [Offensive skills](offense-skills.csv) covers all 94 positively weighted open entries and six other jobs. The 2% cutoff defines a key. The 1A and 1B columns mark inclusion in the respective rating tests. Blanks denote missing evidence. QB distance opportunities use nonzero placement shares at the release-to-aim distance. The bands overlap and cannot be summed into throws or paid as separate full throws.
- [Same-player combinations](offense-pairs.csv) lists 154 pairs with individually observed opportunities, including zero intersections. Use the call-type columns for the specific lesson. For example, 21,838 RB contacts include 1,851 on passes. Only 19,987 run opportunities entered the trial. A shared event definition can produce perfect overlap by construction.
- [All seven plans](offense-trials.csv) reports starter gains, reserve coverage, thresholds and results against each reference. A delta subtracts the named plan. A band is the half-width described above. The team-yardage column is per scheduled call.
- [Teammate changes](offense-support.csv) matches each opportunity by case, cycle, period, scheduled slot and player. The two “only” columns show events lost or gained. A zero-shift rerun reproduced the original event files for two test teams.
- [Replacement lineup](offense-replacement.csv) compares the usual practice order and the switch with WR1 absent from the exam. Each rate averages the team results. The jam percentages therefore differ slightly from pooling all duels.

## What to test next

**Offense.** Restore ordinary work alongside the paired portion within the same time budget. Grade a runner's available lanes and cut before contact. Distinguish whose job a free rusher was, which blocker faced a real power move and when a TE gave up a route to help. Include independent drills and coached film that can supply a scarce opportunity. Check retention after instruction stops. Keep the starter and replacement outcomes separate.

**Subsequent findings.** The [defense and specialist comparison](defense.md) covers EDGE, DT, LB, CB, S, K, P and LS on separate teams, including a test of solo credit for the nickel corner. The [remaining Phase 1 plan](phase-one.md) brings the two types of work together. Phase 1 remains open. This record changes no game rules, saves or production code.

[Return to shared decisions](../gen-2-decisions.md)
