# Can an injured EDGE use missed practice time?

**23 December 2026 · D12 · One college week beginning 7 September 2026**

[Decision log](../../gen-2-decisions.md) · [Test output](test-output.txt) · [384 paired results](paired-results.csv) · [Rust test](engine_week.rs) · [Recalculate the comparison](verify_evidence.py)

**The revised plan helped most of the 64 generated players, with small differences and some losses.** In the knee scenario it improved play recognition for all 64. Upper-body strength finished higher than the original plan for 54, tied for one and finished lower for nine. Three of the 54 still lost strength over the week.

## The comparison

The same injured player starts each plan with the same ratings and random key. Both keep the team's normal strength work and all 370 scheduled recovery minutes. The test changes the use of a 15-minute missed pass-rush priority inside a 30-minute coaching allocation. No replacement rush drill is credited.

| Plan | Film | Additional lifting | Unused | Total |
|---|---:|---:|---:|---:|
| Original injured schedule | 15 min | 0 min | 15 min | 30 min |
| Revised injured schedule | 20 min | 10 min | 0 min | 30 min |

Each of the **same 64 players** was tested twice, once with a knee restriction and once with a shoulder restriction. The comparison uses underlying ratings. The last column subtracts the original plan's end-of-week result from the revised plan's result, averaged across players.

| Rating and restriction | Higher | Tied | Lower | Mean difference |
|---|---:|---:|---:|---:|
| Play recognition, either scenario | 64 | 0 | 0 | +0.00900 |
| Upper-body strength, knee | 54 | 1 | 9 | +0.00256 |
| Lower-body strength, shoulder | 57 | 1 | 6 | +0.00253 |

**What happened relative to Monday?** With the revised plan, 51 of 64 gained upper-body strength in the knee scenario and 47 of 64 gained lower-body strength in the shoulder scenario. Player 1025 tied the original plan in both strength comparisons. No other rating changed in the isolated projections. These small differences do not establish a visible improvement in game performance.

## Inspect individual cases

These are the first cohort player, the first case that lost less strength and the largest negative difference in the knee scenario. Values below are rounded to five decimal places. The [full table](paired-results.csv) preserves nine decimals.

| EDGE | Skill | Start | Original finish | Revised finish | Difference |
|---|---|---:|---:|---:|---:|
| 1000 | Play recognition | 20.18828 | 20.21528 | 20.22429 | +0.00900 |
| 1000 | Upper-body strength | 30.83396 | 30.84550 | 30.84656 | +0.00105 |
| 1002 | Upper-body strength | 29.16894 | 29.15563 | 29.15596 | +0.00033 |
| 1045 | Play recognition | 22.19412 | 22.22112 | 22.23013 | +0.00900 |
| 1045 | Upper-body strength | 23.60611 | 23.55369 | 23.55239 | −0.00130 |

The test does not require the revised plan to win for every player. In AFM's [weekly growth calculation](https://github.com/cnbville/AFM/blob/68252ad559936ad1de7591ae4f00de994468a6d6/crates/afm-engine/src/training/mod.rs#L347), changing the amount of work also changes the size of the random adjustment. Keeping the key fixed matches the draw. Its effect on the rating can still differ. The comparison does not isolate a cause for each loss.

## Why the first result looked stronger

- **Reference** reproduces the earlier example with player 7 and play recognition set to 55. Each restriction uses 128 random keys on this one player. The revised plan beat the original for strength on all 128 keys in each scenario. The mean advantage was 0.00660 upper body and 0.00716 lower body.
- **Cohort** uses 64 distinct generated EDGE prospects, IDs 1000 through 1063, each created at age 18 with the generator's talent draw. Each keeps his generated ratings after season opening. The test uses key 0 for each pair and AFM also includes player ID in its random stream. No player was dropped or rerolled. The two samples answer different questions and are reported separately.

## What passed and what remains open

Both runs passed all **25 tests** with zero failures, ignored or filtered tests. All 384 paired rows matched between runs. Repeating the run checks reproducibility and adds no new players. The [test transcript](test-output.txt) lists the 17 module tests and eight fixture tests, including the 14-position check, film and field order, schedule restrictions, replay and the matched receiver ceilings.

The fixture uses AFM's calendar, schedule rules, workload absorption and physical growth. It checks recovery time, increased load and all 66 unrelated ratings. It supplies the restrictions, staff capacity, permission and evidence of completed activities. It projects only the selected strength rating from a temporary player. The no-spillover result applies to that isolation. Production writes, CPU decisions, full saves, recovery outcomes and long-term balance still need separate checks.

## Reproduce the result

The tested code used [AFM 68252ad5](https://github.com/cnbville/AFM/commit/68252ad559936ad1de7591ae4f00de994468a6d6), Rust 1.100.1 and an isolated engine-only workspace with the engine sources unchanged. The local build reported a warning while stripping debug information from a build script. Compilation and both test executions completed successfully. The transcript starts with the test runner. Its PAIR records are in the CSV.

To recalculate from the recorded data alone, run the following from the root of the decision-log branch.

```sh
python3 docs/design/gen-2/first-change/verify_evidence.py
```

For an engine replay, use a clean checkout of the pinned engine with this directory copied into the same path. The original run used cached dependencies with offline mode. The comparison below checks the emitted values against the CSV and fails on changed, missing or duplicated pairs.

```sh
kit=docs/design/gen-2/first-change
mkdir -p crates/afm-engine/tests
cp "$kit/engine_week.rs" crates/afm-engine/tests/gen2_focus_week.rs
cargo test --locked -p afm-engine --test gen2_focus_week -- --show-output --test-threads=1 > gen2-run.txt
python3 "$kit/verify_evidence.py" gen2-run.txt
```
