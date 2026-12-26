# Which training plan is worth the time?

**24 December 2026 · D02 and D12 · Build recommendation**

[Decision log](../../gen-2-decisions.md) · [Build plan](../build-day.md#reassigning-practice-time-during-injury) · [All EDGE results](time-edge.csv) · [All positions](time-positions.csv)

**Start with 15 extra minutes of film and 15 of permitted lifting when the schedule fits.** If the coach has only 15 minutes, offer a smaller split or the choice of one activity. Keep ordinary recovery first. The coach can leave time unused. These are suggested settings for review. The extra time and the change to weekly strength eligibility are separate proposals.

## How much does an extra half hour buy?

For 512 EDGEs with a knee restriction starting 24 August, the unchanged injured plan left the lost coaching time unused. Five extra film minutes and ten lifting minutes reproduce the previous trial. The longer plans use field time actually released after treatment. Everyone keeps the original 15 minutes of ordinary film.

Each difference below compares against the unchanged injury plan after eight weeks. The minute columns are weekly additions. Load is the total extra AFM workload across the eight weeks. The final two columns count players finishing higher after rounding each rating to a whole number.

| Extra film | Lift | Load | Recognition | Upper strength | Higher rounded recognition | Higher rounded strength |
|---:|---:|---:|---:|---:|---:|---:|
| 0 min | 15 min | 51 | 0 | +0.0213 | 0 | 9 |
| 5 min | 10 min | 34 | +0.0720 | +0.0158 | 32 | 7 |
| 15 min | 0 min | 0 | +0.2161 | 0 | 102 | 0 |
| 5 min | 25 min | 85 | +0.0720 | +0.0283 | 32 | 11 |
| **15 min** | **15 min** | **51** | **+0.2161** | **+0.0213** | **102** | **9** |
| 5 min | 55 min | 187 | +0.0720 | +0.0350 | 32 | 19 |
| 15 min | 45 min | 153 | +0.2161 | +0.0339 | 102 | 19 |

On the 15 + 15 plan, mean recognition started at 23.2563 and finished at 23.4724 unchanged or 23.6884 revised. Mean upper strength started at 29.3864 and finished at 29.6379 unchanged or 29.6592 revised. All 512 finished higher on recognition. Upper strength was higher for 498, unchanged for two and lower for 12. Nine rounded higher and one rounded lower.

**A small change can look large on a card.** [EDGE 106077](time-examples.csv) started at 38.66033 strength. He finished at 38.50342 without the revision and 38.49934 with it. A difference of −0.00408 appears as 39 versus 38 after rounding. Keep the underlying rating in the developer comparison. In the coach view, report the completed activity without promising points.

With the same 15 film minutes, moving from 15 to 45 lifting minutes used an additional four hours over eight weeks. It bought another 0.0126 strength points on average. The lift contribution saturates as AFM limits the amount absorbed per day and the influence of a weekly schedule on the year. A larger multiplier would change physical development across the game. This trial leaves the growth rate alone.

## Repeated absences

Same 512 EDGEs, knee restriction, 15 + 15 requested each eligible week. The two-spell case has two healthy weeks between absences. The four-spell case has one week between each pair.

| Schedule | Eligible weeks | Extra recognition | Extra strength | Higher / tied / lower | Strength difference in February |
|---|---:|---:|---:|---:|---:|
| Eight weeks from season opener | 8 | +0.2161 | +0.0213 | 498 / 2 / 12 | +0.0194 |
| Four weeks twice | 8 | +0.2161 | +0.0209 | 491 / 2 / 19 | +0.0191 |
| Two weeks four times | 8 | +0.2161 | +0.0209 | 492 / 2 / 18 | +0.0193 |
| Eight weeks starting in camp | 7 | +0.4726 | +0.0251 | 504 / 2 / 6 | +0.0228 |
| Eight weeks starting in summer | 0 | 0 | 0 | 0 / 512 / 0 | 0 |
| Twenty-four weeks from 27 July | 17 | +0.6785 | +0.0490 | 506 / 2 / 4 | +0.0460 |

For a shoulder restriction the same early-season eight weeks increased lower strength by 0.0209 points on average. Of the 512 EDGEs, 495 finished higher, three tied and 14 finished lower. The same film allocation yielded the same recognition advantage. Both plans miss the same field development.

## Where the weekly calculation stops

In the eight weeks from 24 August, 15 + 15 improved recognition for all 2,176 players. Upper strength finished higher for 1,358, tied for 784 and lower for 34. Lower strength finished higher for 1,347, tied for 785 and lower for 44. Look at [each position separately](time-positions.csv) before interpreting the ties.

**The six positions with no response already have physical growth.** AFM currently checks [position weight](https://github.com/cnbville/AFM/blob/68252ad559936ad1de7591ae4f00de994468a6d6/crates/afm-engine/src/training/mod.rs) when it decides which ratings to settle during weekly practice. For QB, WR, CB, S, K and P, both strength ratings follow the [annual calculation](https://github.com/cnbville/AFM/blob/68252ad559936ad1de7591ae4f00de994468a6d6/crates/afm-engine/src/development.rs) instead. In an uninjured neutral year, 762 of these 768 players changed upper strength at opening and 765 changed lower strength. Both ratings matched their post-opening values at year close for all 768.

Do not simply award these players the weekly gains on top of that annual growth. Test the timing change separately against uninjured controls, including other skills and overall. The build can demonstrate the time choice on an EDGE independently of that decision.

## How the comparison works

The [simulation](training_time.rs) starts with the same 2,176 generated prospects as the [duration study](stretches.md). Each is generated at age 18, then a deferred FBS year is opened. There are 512 EDGEs and 128 players at each other position. This is one 53-week college calendar and one random path per player. Each pair uses the same athlete, opening state, assigned restrictions and date keys.

- Seven plans × six schedules × two injury sites × 2,176 players give **182,784 paired comparisons**. Rows from different plans are repeated measurements on the same people. We compare each plan against an identical injured player whose coach leaves the missed field allocation unused.
- The six schedules include an eight-week absence from 24 August, the same time split into two or four spells, an eight-week camp start, eight weeks in summer and a 24-week stretch from 27 July. A knee restriction targets upper strength. A shoulder restriction targets lower strength. Film trains play recognition. Each position has its own field drill.
- Both players retain ordinary film and lifting. The test removes field work, fits replacements on the first eligible day and protects recovery, all remaining commitments and the day's original duration. A requested hour falls back to 30 or 15 minutes on the same day if necessary. A blocked week earns nothing extra. Counted minutes are **additional** to ordinary work.
- The new [settlement method](open_learning.rs) accepts the smaller of field time removed and space left after protected commitments. That total includes the missed priority. It cannot be added twice. The missed focus slot still caps film. Only additional lifting can use the rest. The previous call remains limited to the original priority. Both calls share one payment history.
- The simulation supplies permission, attendance, staff time and verified completion. The engine prices strength via actual absorbed work and existing growth limits. Only the chosen physical target is copied from the scratch projection. Lower strength currently uses the technique slot, so the projection supplies the weight-room clock there and restores the original clock afterward. A full integration still needs the proper target at the real physical write.
- The separate annual check uses a neutral, **uninjured** full year, all 68 attributes in the ordinary engine path, no special projection and no coaching reassignment. It records the raw bits of the other 66 ratings, records overall and closes the year twice. This measures the effect of moving settlement even if a coach changes nothing.
- The reload test serializes a generated EDGE and the weekly payment history through a four-week absence, two healthy weeks and a second four-week absence. It stages the full player before committing. A rejected replay cannot consume load, an annual share or another rating change. This is a player-level MessagePack round trip. Full career persistence remains untested.

These experiments measure the training calculation. They do not model medical outcomes, reinjury, game performance, missed snaps, autonomous coach choices, school-wide competition for staff, or altered healing from extra load. Whole-number results round each underlying rating to the nearest integer independently. They illustrate scale, without assuming the player card displays these exact numbers.

## Reproduce the comparison

Use an isolated checkout of [AFM 68252ad5](https://github.com/cnbville/AFM/commit/68252ad559936ad1de7591ae4f00de994468a6d6) with this branch's `docs/design/gen-2/first-change` directory copied in. The recorded run used an isolated copy of the engine crate with cached dependencies.

```sh
set -eu
kit=docs/design/gen-2/first-change
dest=$(mktemp -d)
mkdir -p crates/afm-engine/tests
cp "$kit/training_time.rs" crates/afm-engine/tests/gen2_time.rs
cargo test --locked -p afm-engine --test gen2_time -- --nocapture --test-threads=1 > "$dest/current.log"
sed -n 's/^YEAR,//p' "$dest/current.log" > "$dest/current-year.csv"
sed -n 's/^PAIR,//p' "$dest/current.log" > "$dest/current.csv"
sed -n 's/^DAY,//p' "$dest/current.log" > "$dest/schedule.csv"
python3 "$kit/verify_training_time.py" "$dest" "$dest"
for file in time-calendar.csv time-edge.csv time-examples.csv time-positions.csv
do
    cmp "$dest/$file" "$kit/$file"
done
```

[Verification code](verify_training_time.py) · [Test output and checksums](time-output.txt) · [Starter schedule](time-calendar.csv) · [Example players](time-examples.csv)

The output tables compare revised minus unchanged at the last restricted week. The columns ending in `end` use the common week of 8 February 2027. The `vs_split15` columns compare the strength result directly with the earlier five-film, ten-lift plan. Minor floating-point differences may occur on other platforms.
