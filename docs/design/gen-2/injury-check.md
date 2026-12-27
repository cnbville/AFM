# Open development in AFM · injury checks

[Decision log](../gen-2-decisions.md) · [How to play](build-day.md#use-the-feature) · [All 168 comparisons](injury-check.csv) · [Test source](../../../crates/afm-engine/src/training/instruction/tests.rs) · [Run output](injury-check.txt)

**Since 27 December 2026 every position lifts.** The tables below are from 24 December. QB, WR, CB, S, K and P got film only then. They now lift the healthy half of the body too, and a week whose own drill was film no longer costs anybody the lift. Today's numbers are in [how it works](../../reference/how-it-works/open-development.md), "Hurt players".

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

## Two four-week absences at every position

The same player missed weeks 1–4 and 9–12 of a 16-week trial. Compare two injured copies, one keeping its schedule and one using available time for film and cleared strength work. Each injury site was tested separately. The table shows the average change from reassignment in rating points. The three counts in parentheses mean **higher / tied / lower** strength than the copy that kept its schedule.

| Position | Players | Missed field drill | Extra recognition | Knee injury, upper strength | Shoulder injury, lower strength |
|---|---:|---|---:|---:|---:|
| QB | 64 | Quick release | +0.2161 | Film only | Film only |
| RB | 64 | Ball security | +0.2161 | +0.0232 (60 / 2 / 2) | +0.0227 (61 / 3 / 0) |
| WR | 64 | Route running | +0.2161 | Film only | Film only |
| TE | 64 | Catching | +0.2161 | +0.0288 (61 / 2 / 1) | +0.0268 (62 / 2 / 0) |
| OT | 64 | Pass blocking | +0.2161 | +0.0336 (62 / 1 / 1) | +0.0312 (62 / 1 / 1) |
| IOL | 64 | Hand use | +0.2161 | +0.0282 (63 / 0 / 1) | +0.0277 (63 / 0 / 1) |
| EDGE | 512 | Finesse rush | +0.2161 | +0.0311 (499 / 9 / 4) | +0.0293 (502 / 8 / 2) |
| DT | 64 | Block shedding | +0.2161 | +0.0329 (64 / 0 / 0) | +0.0317 (64 / 0 / 0) |
| LB | 64 | Tackling | +0.2161 | +0.0302 (63 / 0 / 1) | +0.0287 (64 / 0 / 0) |
| CB | 64 | Man coverage | +0.2161 | Film only | Film only |
| S | 64 | Zone coverage | +0.2161 | Film only | Film only |
| K | 64 | Long kick accuracy | +0.3241 | Film only | Film only |
| P | 64 | Punt placement | +0.3241 | Film only | Film only |
| LS | 64 | Long snapping | +0.3241 | +0.0314 (63 / 0 / 1) | +0.0296 (64 / 0 / 0) |

All 1,344 players received extra film in this test. Of the 960 who also trained the unaffected area, 935 finished stronger, 14 tied and 11 finished lower after the knee spells. After the shoulder spells, 942 finished stronger, 14 tied and 4 finished lower. The other 384 players had annual strength updates. The differences in the table are small enough to disappear on a rounded player card.

## Two absences and two returns on an NFL roster

The [weekly transcript](injury-check.txt) follows one generated EDGE on the user team and another on a computer team. The test set two three-week injuries and ran the game's Monday training routine 12 times. These are controlled absences. They do not predict how often a player will be hurt.

| User team's EDGE 2366 | Finesse rush | Regular film | Extra film | Extra strength |
|---|---:|---:|---:|---|
| Weeks 1–3, knee | 0 min | 45 min | 45 min | 45 min upper body |
| Weeks 4–6, cleared | 45 min | 45 min | 0 min | 0 min |
| Weeks 7–9, shoulder | 0 min | 45 min | 45 min | 45 min lower body |
| Weeks 10–12, cleared | 45 min | 45 min | 0 min | 0 min |

Every row totals three weeks. In an injured week the player spent 30 minutes on film including 15 reassigned from missed practice. His first field assignment resumed on each return. Both EDGEs had a recorded settlement on all 12 Mondays. Calling each Monday a second time left both players' ratings, training and learning records unchanged. The game also kept the same user work reports and training log length. The CPU check covers payment and replay. The minutes in this table describe the user player only.

## Computer teams on one Monday

On 14 September 2026 the game assigned the drills for **870 college players on 330 computer-controlled teams**. We copied the same practice five times, changing only the imposed injury condition. Each player had the same team, assignment and starting ratings in every copy. We checked all 68 ratings for each player, including the 190 whose assignment was outside the technical group. The coach’s own roster was excluded.

An initial request for 64 per position stopped before measurement because only 38 long snappers were eligible. The repeat used those 38 and 64 players at each other position. We deliberately included both technical and other work where possible. One player counts once per condition. This is a drill comparison. The proportions do not estimate league injury rates or typical team selections.

| Comparison | Rating compared | Players | Higher | Tied | Lower | Mean difference in points |
|---|---|---:|---:|---:|---:|---:|
| Unspecified injury versus neck | All 68 ratings | 870 | 0 | 870 | 0 | 0 |
| Back versus neck, technical drill | Play recognition | 680 | 680 | 0 | 0 | +0.032163 |
| Knee versus back, weekly strength and technical drill | Upper strength | 387 | 288 | 34 | 65 | +0.002141 |
| Shoulder versus back, weekly strength and technical drill | Lower strength | 387 | 299 | 33 | 55 | +0.002149 |

A neck restriction and an unknown injury both block replacement work. The back restriction permits film alone. None of the 190 other assignments changed any rating across conditions. Of the 680 technical assignments, 293 were at positions that settle strength annually. Those showed no strength change across conditions. No comparison changed a rating outside its intended target.

Of 64 EDGEs, 48 had technical work. All 48 showed higher recognition in the film comparison. For those same 48, upper strength after a knee injury was higher in 32 cases, unchanged in five and lower in 11. Lower strength after a shoulder injury was higher in 35, unchanged in four and lower in nine. The [physical training calculation](../../../crates/afm-engine/src/training/mod.rs) keeps its normal variation. A single practice can produce a slightly lower rating, even with a small positive average. These comparisons measure rating differences. They do not reconstruct minutes from a computer player’s ratings.

## College practice through the year boundary

The [calendar test](../../../crates/afm-game/src/open_development_tests.rs) creates a college head coach from the generated seed 7 world. It advances the game's daily clock and sets a knee absence, waits for his return, then sets a shoulder absence for the same EDGE, player 129680. The test only supplies the injury dates and site, the two priorities and the recovery choice. The game determines eligibility, actual time, training credit and the next year's roster.

| Monday sessions in 2026 | Finesse rush | Regular film | Extra film | Total film | Extra strength |
|---|---:|---:|---:|---:|---|
| 17–31 August, knee | 0 | 45 | 45 | 90 | 45 upper body |
| 7–21 September, back | 45 | 45 | 0 | 45 | 0 |
| 28 September–12 October, shoulder | 0 | 45 | 45 | 90 | 45 lower body |
| 19 October–2 November, back | 45 | 45 | 0 | 45 | 0 |

Each row totals three weeks in minutes. The 15 extra minutes of film and 15 extra minutes of strength came from the wider practice time the player missed. The two ordinary focus assignments still split one 30-minute period. The player received zero field credit on all six restricted Mondays and returned to his field assignment on all six cleared Mondays.

The corrected game and its immediate predecessor agreed on all 12 Monday sessions. Each restored its own 82 work records exactly after advancing to 2027. The corrected game also reopened the earlier four example saves and showed the same dates, plans, current injury status and completed work on each player record.

An earlier test build had 77 team records at the start of 2027. The count measures the number of records saved, independent of how much players improved. Each test checks the records against its own career immediately before saving. It does not compare the entire world or establish that separate revisions produce the same future roster.

The patch adapted to 93159189 also ran a complete year on a separately generated seed 7 world. Its EDGE 129239 completed the same work on each of the 12 dates as the packaged game’s EDGE 129680. The older game restored all 88 of its team’s work reports in 2027. The two games used independent rosters. The offline check compares every Monday with the original transcript and rejects changed dates, minutes and return records. The package includes **Local-year-4-1.csv** for the older game and **College-weekly-4.csv** for the packaged game.

## Two priorities across one college roster

The coach assigned two skills from each player's menu to all 98 Penn State players in a separate copy of the first fall example. Each of the next four Mondays used the game calendar, from 24 August through 14 September 2026. Each player had exactly one dated work record per week. “Both completed” counts sessions with 15 minutes for each assignment out of all the player’s weeks. The final column counts how often both underlying ratings rose between the start and end of that day, among the completed pairs. Other events can move those ratings too.

| Position | Priorities | Players | Both completed | Both rose |
|---|---|---:|---:|---:|
| QB | Release speed + Play recognition | 6 | 23 / 24 | 23 / 23 |
| RB | Ball security + Play recognition | 11 | 44 / 44 | 44 / 44 |
| WR | Route running + Release off the line | 9 | 36 / 36 | 36 / 36 |
| TE | Catching + Play recognition | 6 | 20 / 24 | 20 / 20 |
| OT | Pass blocking + Play recognition | 9 | 36 / 36 | 36 / 36 |
| IOL | Hand use + Play recognition | 11 | 44 / 44 | 44 / 44 |
| EDGE | Finesse rush + Play recognition | 9 | 33 / 36 | 32 / 33 |
| DT | Block shedding + Play recognition | 7 | 24 / 28 | 24 / 24 |
| LB | Tackling + Play recognition | 10 | 40 / 40 | 39 / 40 |
| CB | Man coverage + Play recognition | 11 | 39 / 44 | 39 / 39 |
| S | Zone coverage + Play recognition | 4 | 14 / 16 | 13 / 14 |
| K | Long kick accuracy + Play recognition | 3 | 12 / 12 | 11 / 12 |
| P | Punt placement + Play recognition | 1 | 4 / 4 | 4 / 4 |
| LS | Long snapping + Play recognition | 1 | 4 / 4 | 4 / 4 |
| Total | All pairs | 98 | 373 / 392 | 369 / 373 |

**The 13 positions other than quarterback.** Those 92 players accounted for 368 player-weeks. They completed both assignments in 350. Both ratings rose in **346 of the 350**. The five other offensive positions had 180 of 180, the five defensive positions had 147 of 150 and the three specialist positions had 19 of 20. The four exceptions were one each at EDGE, LB, S and K. The other 18 player-weeks included missed field work.

Count players separately from practices. Of 98 players, 95 finished both assignments together at least once. All 95 improved both ratings on at least one of those Mondays. Three missed the field on all four dates. Of the 89 who completed both priorities all four times, 85 improved both ratings every Monday. All nine receivers did that on route running and release. On 24 August, WR 97801 went from 66.1697 to 66.1920 in route running and from 48.6315 to 48.6585 in release. Both changes are too small to count on a visible whole-point increase.

All 19 missed pairs occurred when the player was out. In each, his field assignment had zero minutes and he completed 15 ordinary minutes of play recognition. The receipt records extra work separately. The roster includes just one punter and one long snapper. This run checks coverage and attendance on the actual schedule. It cannot estimate a population success rate or the effect of one drill in isolation.

The corrected game repeated this roster trial after the change to physical attendance. The two games produced identical practice records for all 392 player-weeks, including the diagnostic values for temporary losses. Four tables matched exactly. Comparing the same fields in each copy resolved an initial false mismatch. The comparison rejected six separate changes to recorded ratings, minutes and diagnostic values.

### Why four completed pairs showed a loss

A second run reproduced all 392 records, including dates, players, minutes, extra work and raw ratings. On copies of the players before and after each practice, the test called [AFM’s preparation recovery routine](../../../crates/afm-engine/src/training/prep.rs) to remove only the temporary deductions that the game tracks. Both ratings then rose in **373 of 373** completed pairs. The field skill stayed unchanged to within 0.00002 points in **19 of 19** absences. These copies had no effect on a career or save.

| Date | Player | Raw change in first / second rating | Change after removing temporary deductions on copies |
|---|---|---:|---:|
| 7 September | EDGE 107276 | −0.673 / −0.773 | +0.027 / +0.027 |
| 7 September | S 128828 | −0.373 / −0.473 | +0.027 / +0.027 |
| 14 September | LB 89329 | +0.027 / −0.473 | +0.027 / +0.027 |
| 14 September | K 134661 | +0.041 / −0.759 | +0.041 / +0.041 |

For the knee example on 24 August, Goodwin's rush and recognition ratings changed by −0.900 and −0.546 during the day. His preparation deductions had increased by 0.9 and 0.6. Removing those on copies left 0.000 for the missed drill and +0.054 for 30 minutes of recognition. The coach can see which work happened even while a player's current rating falls. The game keeps the normal preparation penalties.

### Changing only the old ceilings

We replayed Monday 24 August 2026 three times with the same 98 college players across all 14 positions. The first copy kept the original limits. The second set each teachable limit to the player's current rating. The third set it 25 points above that rating. We checked 5,488 teachable entries per copy, left all 12 physical and power limits untouched and verified that no other player field changed before practice. Every preview also left its player unchanged.

All three copies produced the same 196 focus previews, 98 individual reports, learning and training records, and 6,664 end-of-day rating values. Of the 94 players who completed both assignments, **94 finished above both deliberately tight limits**. The four who missed the field were a TE, an EDGE, a DT and a CB. All four recorded zero field minutes and 15 ordinary film minutes. None finished above either test limit. A completed session can coincide with a temporary drop in preparation.

Excluding quarterbacks leaves 92 players, of whom 88 finished both drills. All 88 exceeded both imposed limits. The offline check compares player IDs, assignments, minutes and all four before and after values with the first Monday of the four-week test. They match on the same roster.

This checks the effect of obsolete ceilings on one real practice and its previews. It does not estimate how often a natural season crosses old limits or establish that scouting and roster decisions ignore them.

## Film and an ordinary strength priority

The [attendance test](../../../crates/afm-engine/src/training/instruction/tests.rs) pairs play recognition with each of the 12 ratings that stay on the physical model. It runs each pair in both orders. That gives 48 comparisons across four attendance conditions. In all 48, reversing the priorities preserved the physical share, final ratings and learning history. The same split applied to the physical focus for game snaps. Standard careers kept their first-priority rule.

| What the player attended | Physical priority | Play recognition |
|---|---:|---:|
| Full field and film periods | 15 min | 15 min |
| Film only while injured | 0 min | 15 min |
| 40% of field time, full film | 6 min | 15 min |
| Neither period | 0 min | 0 min |

This tests an ordinary assignment. The additional lift after a missed technical drill is scheduled separately. The [nine engine tests](injury-check.txt) also include the two NFL absences and the 16,128 injury comparisons.

### Swapping the two priorities in a college career

The controlled Monday was 14 September 2026 at Penn State. Nine tackles, 11 interior offensive linemen, six defensive tackles and seven EDGEs started from identical ratings across all four copies. The same 11 players had a knee injury in each copy, another 11 a shoulder injury, and 11 were healthy. Everyone chose film and unaffected lifting when allowed. Each group tried upper-body strength with play recognition in both orders, then a position drill with recognition in both orders. These are 33 players and 132 reports.

| Check | Earlier game | Corrected game |
|---|---:|---:|
| Upper-body rating with film first, knee injury | 11 of 11 higher | 0 of 11 different |
| Upper-body rating with film first, shoulder injury | 9 of 11 higher | 0 of 11 different |
| Upper-body rating with film first, healthy players | 0 of 11 different | 0 of 11 different |
| Recorded ordinary strength minutes for healthy players, either order | 0 of 11 correct | 11 of 11 correct |
| Difference between orders in replacement work with a missed drill | 0 of 22 different | 0 of 22 different |

For example, IOL 86345 started at 65.0206 upper-body strength. In the earlier game, he finished at 65.1191 with strength first and 65.1417 with film first. The corrected game gave 65.1191 both ways. He had a knee restriction. Both orders now record zero minutes of ordinary strength and 15 minutes of film. The full day's change includes other AFM effects. The difference between orders isolates the defect.

Selecting a football drill instead of ordinary strength changed what he could do during injury. When he missed hand-use practice he completed 30 minutes of recognition, including 15 extra, and 15 minutes of upper-body work. With a shoulder restriction the lift went to the lower body instead. All 44 such reports across the two orders showed the correct replacement. The other 88 had no replacement work. Reloading all four saves restored every pair and report. This test leaves the decision about annual strength timing untouched.

The actual Plan and Progress templates rendered all 132 reloaded reports and the 12 weekly examples on both tabs. The test checked all 676 lines in those 288 renderings for the assignment, completed time and any part that came from reassigned work.

## What was measured

- **1,344 distinct generated players** aged 18. The sample has 512 EDGEs and 64 players at each other position. Each player appears in 12 matched comparisons, for 16,128 pairs. These are repeated schedules on the same people.
- **Six schedules per site.** Miss two, eight or twelve weeks from the start. For two stretches, miss four, attend four, miss four, attend four. For four stretches, alternate two missed with two attended. For eight single weeks, miss every other week starting with the first.
- **AFM college calendar** starting Monday 24 August 2026. Specialists use their own role. Other players cycle through three roles. Players start with identical scores of 55 for the selected drill and recognition so that the schedule can be isolated. Physical ratings and growth retain individual differences. The test supplies the injury and the two priorities. It calls AFM's timetable, restrictions, share calculation and settlement directly.
- **16,128 pairs recorded extra film at least once.** 11,520 recorded extra lifting. QB, WR, CB, S, K and P settle strength annually under this model, so they get the extra film only. Across all pairs the target rating finished higher 11,194 times, tied 4,776 times and lower 158 times. No other physical or technical rating changed between copies.
- This is a controlled comparison with scheduled work, without transfers, future changes of coach or random injury incidence. A career clock test separately checks the actual coaching commands and persistence. The [older prototype](first-change/training-time.md) used different inputs and must be kept separate.

## Reproduce

From the repository root, capture the full serial run, repeat the injury trial independently, and check all 168 rows. Use a fresh directory to keep other results intact.

```sh
reports="$(mktemp -d)"
export RUST_MIN_STACK=16777216
cargo test --locked -p afm-engine --lib open_development -- --test-threads=1 --nocapture > "$reports/run.txt" 2>&1
cargo test --locked -p afm-engine --lib open_development_repeated_spells_by_position -- --test-threads=1 --nocapture > "$reports/repeat.txt" 2>&1
python3 tools/gen2-injury-report.py "$reports/run.txt" --repeat "$reports/repeat.txt" > "$reports/results.csv"
diff -u docs/design/gen-2/injury-check.csv "$reports/results.csv"
```

The [report checker](../../../tools/gen2-injury-report.py) requires all nine controls in the full run. It verifies the drill and role at each position, the number eligible for lifting, and twelve consecutive Mondays for the same NFL player. It compares all counts and rating differences in the second run before printing any CSV data. To verify just the included transcript, run `python3 tools/gen2-injury-report.py docs/design/gen-2/injury-check.txt`.

On the test Mac, the large unoptimized engine unit-test binary exceeded the Apple ARM relocation limit at both 256 and 1,024 code generation units. In an isolated copy we kept the module declarations for development, growth_reps, legacy, progression, speed_size and training in `crates/afm-engine/src/tests/mod.rs` and left its helper functions intact. All other engine Rust files matched the branch byte for byte. The library's in-module tests, including open learning and instruction, remained intact. The game binary and game tests use the original workspace. The transcript starts at the test runner and omits local file paths and compiler output.

### Focused engine check on Apple silicon

Use this fallback **from the repository root** when the full test binary cannot link. It needs Python 3, Rust and disk space for a new build. The subshell uses a new directory for the engine copy, Cargo target and reports. It does not change the checkout. The six retained module declarations include shared helpers. The test filters below select 154 different learning, growth and calendar checks, then nine open development checks. Only the injury trial runs twice.

```sh
(
set -eu
scratch="$(mktemp -d)"
echo "Focused AFM results in $scratch"
python3 - "$scratch" <<'PY'
from pathlib import Path
import re, shutil, sys
source, dest = Path.cwd(), Path(sys.argv[1]).resolve()
for name in ("Cargo.toml", "Cargo.lock"):
    shutil.copyfile(source / name, dest / name)
(dest / "crates").mkdir()
engine = Path("crates/afm-engine")
shutil.copytree(source / engine, dest / engine)
for path in [*source.joinpath("crates").iterdir(), source / "app", source / "data",
             source / "docs", source / "tools", source / "ui"]:
    if path.exists() and path != source / engine:
        (dest / path.relative_to(source)).symlink_to(path, target_is_directory=path.is_dir())
mods = dest / engine / "src/tests/mod.rs"
keep = {"development", "growth_reps", "legacy", "progression", "speed_size", "training"}
pattern = r"^(?:pub(?:\(crate\))? )?mod (\w+);\n"
text = re.sub(pattern, lambda m: m[0] if m[1] in keep else "", mods.read_text(), flags=re.M)
if set(re.findall(pattern, text, re.M)) != keep:
    raise SystemExit("Engine test declarations changed. Check the selection.")
mods.write_text(text)
PY
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 RUST_MIN_STACK=16777216 RAYON_NUM_THREADS=2
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_DEV_OPT_LEVEL=0 CARGO_PROFILE_TEST_OPT_LEVEL=0
export CARGO_PROFILE_DEV_CODEGEN_UNITS=256 CARGO_PROFILE_TEST_CODEGEN_UNITS=256
focused() {
    cargo --locked --config 'profile.dev.package."*".opt-level=0' test \
        --manifest-path "$scratch/Cargo.toml" --target-dir "$scratch/target" \
        -p afm-engine --lib -- --test-threads=1 --nocapture "$@"
}
focused open_learning::tests:: tests::development:: tests::growth_reps:: tests::training:: \
    tests::progression:: tests::speed_size:: training::rules::tests:: calendar:: world::clock::tests:: \
    world::which_season::tests:: world::college::tests:: world::hs_year::tests:: world::nfl_year::tests:: \
    > "$scratch/related.txt" 2>&1
grep '^test result: ok. 154 passed; 0 failed; 0 ignored;' "$scratch/related.txt"
focused open_development > "$scratch/run.txt" 2>&1
focused open_development_repeated_spells_by_position > "$scratch/repeat.txt" 2>&1
python3 tools/gen2-injury-report.py "$scratch/run.txt" --repeat "$scratch/repeat.txt" > "$scratch/results.csv"
diff -u docs/design/gen-2/injury-check.csv "$scratch/results.csv"
)
```

With a game-only patch, compare against the copy of `injury-check.csv` in the evidence folder instead. This procedure omits unrelated test modules. It cannot certify the full engine suite.
