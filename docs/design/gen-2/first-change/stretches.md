# What changes over several injuries?

**24 December 2026 · D12 · College development prototype**

[Decision log](../../gen-2-decisions.md) · [Build plan](../build-day.md#reassigning-practice-time-during-injury) · [All 16 EDGE patterns](stretches.csv) · [All 14 positions](stretch-positions.csv) · [Player examples](stretch-examples.csv)

**Eight missed weeks left a measurable but small advantage.** Among 512 EDGEs with a knee restriction, 498 finished stronger after the coach reassigned time, two tied and 12 finished weaker than under the unchanged injury plan. Only seven had a higher whole-number strength rating. By February the average advantage was still 0.0144 points. The larger cost was the 0.2161 points of finesse rush missed in both plans.

**Build recommendation.** Keep the choice to redirect time. Deduct recovery and check the schedule every week, including when a player gets hurt again. Do not start a fresh training allowance for a second injury. Show the coach how many minutes went to each activity and which ones can currently develop a rating. Six positions spent time lifting with no rating response in the current physical model. Resolve that before promising a strength benefit across the roster. The owner has approved the choice of activities. The five-minute and ten-minute split remains a test setting.

## One eight-week knee injury

The same players start on 24 August. These are means of the underlying ratings at the end of the last restricted week. The two injured plans share the same starting state and randomness. A third copy stays healthy to price the missed drill.

| EDGE rating | Start | Healthy | Injured, unchanged | Injured, 5 extra film + 10 lift | Revised minus unchanged |
|---|---:|---:|---:|---:|---:|
| Play recognition | 23.2563 | 23.4724 | 23.4724 | 23.5444 | +0.0720 |
| Upper-body strength | 29.3864 | 29.6379 | 29.6379 | 29.6537 | +0.0158 |
| Finesse rush | 28.0630 | 28.2791 | 28.0630 | 28.0630 | 0 |

All 512 improved on the unchanged plan in play recognition. The median strength advantage was 0.0140 points. The 10th and 90th percentiles were 0.0039 and 0.0300. Four weeks after the injury, the mean strength difference was +0.0156. All 498 initial leaders were still ahead in the week of 8 February. All 12 who finished behind were still behind. The rush gap against the healthy player also persisted. These ratings serve different purposes, so the table does not add them into one score.

Three [individual results](stretch-examples.csv) show the first ID in each outcome group. The strength calculation includes both the player's existing limits and variation in weekly growth. A higher training workload cannot guarantee a positive difference.

| EDGE ID | Initial strength | Unchanged | Revised | Difference at return |
|---|---:|---:|---:|---:|
| 106001 | 33.729595 | 33.967068 | 33.983273 | +0.016205 |
| 106130 | 42.690437 | 42.690437 | 42.690437 | 0 |
| 106004 | 24.270576 | 24.162691 | 24.162373 | −0.000319 |

## Duration and recurrence

Each row uses the same 512 EDGEs with a knee restriction. Higher, tied and lower compare strength at the end of the last missed week against the unchanged injury plan. All gains are mean differences in rating points. The rightmost column compares every case on the same February date. All start 24 August except the 24-week case, which starts 27 July to leave four weeks of follow-up inside the same calendar.

| Time out | Sessions used | Extra recognition | Extra strength | Higher / tied / lower | Extra strength in February |
|---|---:|---:|---:|---:|---:|
| 1 week | 1 | +0.0090 | +0.0019 | 437 / 2 / 73 | +0.0017 |
| 2 weeks | 2 | +0.0180 | +0.0039 | 467 / 2 / 43 | +0.0035 |
| 4 weeks | 4 | +0.0360 | +0.0078 | 480 / 2 / 30 | +0.0070 |
| 2 + 2 weeks | 4 | +0.0360 | +0.0080 | 487 / 2 / 23 | +0.0073 |
| 6 weeks | 6 | +0.0540 | +0.0119 | 492 / 2 / 18 | +0.0108 |
| 8 weeks | 8 | +0.0720 | +0.0158 | 498 / 2 / 12 | +0.0144 |
| 4 + 4 weeks | 8 | +0.0720 | +0.0154 | 490 / 2 / 20 | +0.0142 |
| 2 + 2 + 2 + 2 weeks | 8 | +0.0720 | +0.0155 | 492 / 2 / 18 | +0.0143 |
| 12 weeks | 12 | +0.1080 | +0.0233 | 499 / 2 / 11 | +0.0215 |
| 6 + 6 weeks | 12 | +0.0956 | +0.0232 | 495 / 2 / 15 | +0.0215 |
| 16 weeks | 15 | +0.1136 | +0.0279 | 500 / 2 / 10 | +0.0260 |
| 24 weeks | 17 | +0.2262 | +0.0357 | 506 / 2 / 4 | +0.0336 |

Two-spell cases have two healthy weeks between restrictions. Four-spell cases have one healthy week between each pair. A player resumes his drill in those gaps. [Matched February comparisons](stretch-repeat.csv) show that splitting eight weeks into two stretches increased the strength advantage for 246 players, left two even and reduced it for 264. The mean difference was −0.00022 points. Four stretches changed it by −0.00012. There is no consistent reward for restarting.

The 6 + 6 case is a useful exception. All 512 earned less extra film development than after 12 consecutive missed weeks. The second stretch reached the annual focus limit. They also kept 0.0373 more rush points on average because the healthy gap occurred earlier, when the field drill still had funding.

## Eight weeks at different dates

| First Monday | Sessions used | Extra recognition | Extra strength | Rush lost against healthy |
|---|---:|---:|---:|---:|
| 2 March | 5 | +0.0804 | +0.0132 | 0.2411 |
| 1 June | 0 | 0 | 0 | 0 |
| 3 August | 7 | +0.1576 | +0.0181 | 0.6414 |
| 24 August | 8 | +0.0720 | +0.0158 | 0.2161 |
| 2 November | 5 | +0.0236 | +0.0087 | 0.0708 |

The summer schedule had no normal field priority to give up. Camp concentrated a larger share of the year's instruction in fewer weeks. On 16 November only 0.0124 of a starter's annual focus allocation remained. The following two weeks still had time for lifting but no further focus credit. This is why the build needs both the actual schedule and the player's remaining allocation.

## Strength by position

For the eight weeks starting 24 August, **all 2,176 players** finished higher on play recognition under the revised plan for both restrictions. The two sets of film results are identical by construction. The physical response depends on the position.

| Position | Players | Higher upper strength with knee restriction | Higher lower strength with shoulder restriction |
|---|---:|---:|---:|
| RB | 128 | 123 | 120 |
| TE | 128 | 121 | 117 |
| OT | 128 | 125 | 124 |
| IOL | 128 | 122 | 126 |
| EDGE | 512 | 498 | 495 |
| DT | 128 | 125 | 119 |
| LB | 128 | 120 | 123 |
| LS | 128 | 123 | 123 |
| QB, WR, CB, S, K and P | 128 each | 0 each | 0 each |

For the eight eligible positions together, upper strength finished higher for 1,357 of 1,408, tied for 16 and lower for 35. Lower strength finished higher for 1,347, tied for 17 and lower for 44. In the shoulder case, the 512 EDGEs averaged +0.0155 lower strength with 495 higher, three tied and 14 lower.

All **24,576** comparisons for the other six positions tied on strength across the full schedule matrix. In this engine version the weekly physical calculation uses the [position weight check](https://github.com/cnbville/AFM/blob/68252ad559936ad1de7591ae4f00de994468a6d6/crates/afm-engine/src/training/mod.rs). Both strength targets have zero weight for those positions. This is an engine limitation. It provides no evidence about the ability of real athletes to train.

## What the simulation measures

All players are fresh AFM prospects generated at age 18 with varied talent. The same 512 EDGEs and 128 players at each of the other 13 positions go through all 16 patterns under each restriction. Each player keeps one player-specific random path across the calendar. The paired plans share the same identity, starting ratings, date keys and restrictions. The two injury sites and the 16 schedules reuse people. **69,632 pairs represent 2,176 distinct players.** The extra EDGE sample gives a better read on the owner's example. Team-wide averages would overrepresent EDGEs.

1. Open a deferred college development year. Use the 53 Mondays beginning 9 February 2026 in the AFM college calendar. Apply the default team plan with a starter role or a specialist role. Follow the healthy path to each first absence, then copy that player's actual state into the two injured plans.
2. Reserve 15 minutes each for the position drill and play recognition. With the player held out, both plans remove field work, keep ordinary lifting and protect all recovery periods. The unchanged plan leaves the lost field allocation unused. The revised plan adds five film minutes and ten lifting minutes on the first permitted day that fits within the original time. A knee restriction targets upper strength. A shoulder restriction targets lower strength.
3. Require a fully available field priority on the healthy schedule, staff film time, room after treatment, a legal day and a legal week. Additional permission, staff capacity and completion are supplied by the fixture. The coach cannot reclaim time if the schedule already had no field work. No missed work carries forward.
4. Move through each Monday in order. Update the player's load, calendar shares, current ratings, physical limits and focus payment history. Restore ordinary practice in every healthy gap. The fixture checks that a restricted week gives zero field gain, both injured plans agree on field skill and the other 65 ratings stay fixed. The healthy path measures forgone drill work.
5. Compare the end of the last restricted week, four **calendar** weeks later and the week of 8 February 2027 for everyone. Some return weeks have no coached practice. A difference of zero means the stored ratings match. A higher result can still be below the player's starting rating.

The [Rust fixture](injury_spells.rs) exercises AFM's actual weekly schedule, restrictions, work absorption, calendar coverage and physical `land` calculation with the [candidate focus module](open_learning.rs). It isolates the selected physical rating on a scratch player. For lower strength the fixture temporarily maps the strength calendar to the slot that currently looks up technique, then restores that clock. The exercise keeps the normal physical eligibility rule and the weekly random draws. No general technique credit is issued for lifting.

The body calculation prices work separately from net load. In the five spring practice weeks the lift increases absorbed strength work while the game's daily load floor leaves the recorded weekly increase at zero. Inspect [the calendar](stretch-calendar.csv) before using recorded load as evidence of completion.

**Limits.** One simulated college calendar, one generated cohort, one random path per player and a fixed time split. These are imposed absences with permitted exercise. They do not predict injury rates, healing, reinjury or injury-driven physical decline. There is no live career, game performance, staff competition, missed-snap learning, preparation penalty, AI batching or save/reload in this comparison. The first release still needs the actual per-attribute write and real drill evidence. The test only measures the isolated contribution of reallocating the selected time.

## Reproduce the results

Use a clean checkout of [the tested AFM engine](https://github.com/cnbville/AFM/commit/68252ad559936ad1de7591ae4f00de994468a6d6) with this branch's `docs/design/gen-2/first-change` directory copied in. The recorded runs used the engine crate in an isolated workspace with cached dependencies. From the repository root run

```sh
set -eu
kit=docs/design/gen-2/first-change
mkdir -p crates/afm-engine/tests
cp "$kit/injury_spells.rs" crates/afm-engine/tests/gen2_spells.rs
cp "$kit/engine_week.rs" crates/afm-engine/tests/gen2_focus_week.rs
dest=$(mktemp -d)
cargo test --locked -p afm-engine --test gen2_focus_week --test gen2_spells -- --nocapture --test-threads=1 > "$dest/run.txt"
sed -n 's/^ROW,//p' "$dest/run.txt" > "$dest/spells-raw.csv"
sed -n 's/^CAL,//p' "$dest/run.txt" > "$dest/stretch-calendar.csv"
python3 "$kit/summarize_spells.py" "$dest/spells-raw.csv" "$dest/stretch-calendar.csv" "$dest"
for file in stretches.csv stretch-positions.csv stretch-repeat.csv stretch-examples.csv stretch-calendar.csv
do
    cmp "$kit/$file" "$dest/$file"
done
```

[Run transcript and checksum](stretch-output.txt) · [Verification script](summarize_spells.py) · [Earlier one-week comparison](evidence.md)

The two Rust targets share the same 17 module tests. The 25-test target adds eight engine tests and the 18-test target adds this longitudinal test, giving **26 distinct tests**. Two executions of the longitudinal test generated identical calendar and individual CSV files. The raw CSV is regenerated by the commands above. Small platform differences in floating-point math may change the last digits.

**Reading the files.** `out` means the end of the last restricted week. `plus4` means four weeks later. `final` means the common February endpoint. `used` counts weeks with a valid replacement session. `focus_share` records the remaining weekly football allocation after the annual limit. `body_base` and `body_edit` in the calendar are shares of physical development. In player files, `body` means the targeted strength rating and `film` means play recognition. `field` is the drill rating shared by both injured plans. The summaries use paired differences before averaging. Whole-number comparisons round each player's two underlying ratings independently to the nearest integer. The 10th and 90th percentiles use nearest ranks.
