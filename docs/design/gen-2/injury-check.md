# Open development in AFM · injury checks

[Decision log](../gen-2-decisions.md) · [How to play](build-day.md#use-the-feature) · [All 168 comparisons](injury-check.csv) · [Test source](../../../crates/afm-engine/src/training/instruction/tests.rs) · [Run output](injury-check.txt)

## What changed for a player

Take an EDGE working on finesse rush and play recognition. The healthy test week starts both at 55, with an old ceiling of 55. Each skill ends at 55.0270. A copy with an old rush ceiling of 85 finishes at the same ratings. A repeat payment on the same Monday is rejected. Closing the year twice adds no missed lessons. The same test covers a position drill plus recognition at all 14 positions. The three specialists use their kicking calendar and finish at 55.0405.

While the EDGE is out, the rush drill earns nothing. Compare keeping the schedule with moving 15 minutes to film and, when allowed, 15 minutes to the unaffected strength rating. Both copies have the same normal study, treatment, injury dates, role and physical randomness. All numbers below measure the difference between **two injured copies** after 16 weeks. A positive result does not mean injury is beneficial.

| Missed field work | Extra recognition | Extra strength | Stronger | Same | Lower |
|---|---:|---:|---:|---:|---:|
| EDGE, knee, two weeks | +0.0540 | +0.0077 | 477 | 9 | 26 |
| EDGE, knee, eight weeks | +0.2161 | +0.0310 | 500 | 9 | 3 |
| EDGE, knee, two four-week stretches | +0.2161 | +0.0311 | 499 | 9 | 4 |
| EDGE, knee, four two-week stretches | +0.2161 | +0.0311 | 497 | 9 | 6 |
| EDGE, knee, alternating weeks | +0.2161 | +0.0292 | 499 | 9 | 4 |
| EDGE, knee, twelve weeks | +0.3241 | +0.0466 | 501 | 9 | 2 |
| EDGE, shoulder, eight weeks | +0.2161 | +0.0290 | 504 | 8 | 0 |
| OT, knee, two four-week stretches | +0.2161 | +0.0336 | 62 | 1 | 1 |
| CB, knee, two four-week stretches | +0.2161 | 0 | 0 | 64 | 0 |
| LS, knee, two four-week stretches | +0.3241 | +0.0314 | 63 | 0 | 1 |

**Read the scale carefully.** Strength here is upper body after a knee restriction and lower body after a shoulder restriction. Even an eight-week advantage for an EDGE averages about three hundredths of one point. Some players finish slightly lower because physical development keeps its original variation. The test compares internal ratings before the staff's rounding and scouting uncertainty.

## What was measured

- **1,344 distinct generated players** aged 18. The sample has 512 EDGEs and 64 players at each other position. Each player appears in 12 matched comparisons, for 16,128 pairs. These are repeated schedules on the same people.
- **Six schedules per site.** Miss two, eight or twelve weeks from the start. For two stretches, miss four, attend four, miss four, attend four. For four stretches, alternate two missed with two attended. For eight single weeks, miss every other week starting with the first.
- **AFM college calendar** starting Monday 24 August 2026. Specialists use their own role. Other players cycle through three roles. Players start with identical scores of 55 for the selected drill and recognition so that the schedule can be isolated. Physical ratings and growth retain individual differences. The test supplies the injury and the two priorities. It calls AFM's timetable, restrictions, share calculation and settlement directly.
- **16,128 pairs recorded extra film at least once.** 11,520 recorded extra lifting. QB, WR, CB, S, K and P settle strength annually under this model, so they get the extra film only. Across all pairs the target rating finished higher 11,194 times, tied 4,776 times and lower 158 times. No other physical or technical rating changed between copies.
- This is a controlled comparison with scheduled work, without transfers, future changes of coach or random injury incidence. A career clock test separately checks the actual coaching commands and persistence. The [older prototype](first-change/training-time.md) used different inputs and must be kept separate.

## Reproduce

From the repository root, capture the serial run and check that all 168 rows match.

```sh
cargo test --locked -p afm-engine --lib open_development -- --test-threads=1 --nocapture > /tmp/afm-open-run.txt 2>&1
python3 tools/gen2-injury-report.py /tmp/afm-open-run.txt > /tmp/afm-open-run.csv
diff -u docs/design/gen-2/injury-check.csv /tmp/afm-open-run.csv
```

On the test Mac, the large unoptimized engine unit-test binary exceeded the Apple ARM relocation limit at both 256 and 1,024 code generation units. In an isolated copy we kept the module declarations for development, growth_reps, legacy, progression, speed_size and training in `crates/afm-engine/src/tests/mod.rs` and left its helper functions intact. All other engine Rust files matched the branch byte for byte. The library's in-module tests, including open learning and instruction, remained intact. The game binary and game tests use the original workspace. The transcript starts at the test runner and omits local file paths and compiler output.
