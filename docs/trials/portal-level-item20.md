# Realism audit item 20: the portal's level (2026-12-03)

Thread "Raise FBS portal entrants to real", under Cain's proxy. One world traced twice, nothing merged. The era change is on the branch `claude/project-thread-6owien` (draft PR), held for Cain's call on FCS below.

## How it was measured

Seed 433, full scale, 8 history years, every game on the stand-in (`entry_check 1.0 8 433 2100`, about 3 hours a run), with a temporary trace in `portal_open` that printed each window's FBS and FCS players coming back (by role, on aid or walk-on), the entrants and why. Run 1 is main; run 2 is main with the new era factors. Both runs are the same world up to 2022. The trace is not in the branch.

## What the trace shows

| Label (real cycle) | Era | FBS world | FBS walk-ons | FBS real | FCS world | FCS real |
|---|---|---|---|---|---|---|
| 2022 | 1.0 | 2,827 | 984 | 2,918 (NCAA) | 2,676 | 2,085 (NCAA) |
| 2023, main | 1.2 | 2,734 | 960 | not read | | |
| 2024, main (2025 cycle) | 1.45 | 3,434 | 1,403 | more than 4,900 (ESPN) | | more than 3,200 (ESPN) |
| 2025, main (Jan 2026) | 1.885 | 3,235 | 995 | nearly 4,000 (On3, reported) | | |
| 2023, run 2 | 1.6 | 3,505 | 1,267 | not read | 3,234 | not read |
| 2024, run 2 | 2.35 | 5,271 | 2,296 | more than 4,900 | 4,711 | more than 3,200 |
| 2025, run 2 | 2.379 | 4,132 | 1,102 | nearly 4,000 | 3,997 | Division I more than 6,700 |

1. **The root cause is the era step.** Main's era factor for 2024 (1.45) was a ratio of counts (4,200, On3's count, over the NCAA's 2,918) and was never measured on a world. The world does not follow it one for one: from 2022 to 2024 the factor rose 45% and the count 21%. The winter window's draws do follow it (1,084 to 1,595 lean-driven entrants, ×1.47), but the cuts and dismissals (about a fifth of entrants) don't grow with an era, and the spring window draws from the players the winter window left (685 to 739, ×1.08). So the world reached 70% of the real 2025 cycle.
2. **The gap is scholarship players, not walk-ons.** On main the world's FBS walk-on entrants in the 2025 cycle are 1,403, near the real 1,500 or so without a scholarship; its scholarship entrants are 2,031 against more than 3,400. So the earlier read that "most of the gap looks like walk-ons" doesn't hold on this world.
3. **With the era sized on the world, FBS lands.** Run 2: 5,271 in the 2025 cycle (real more than 4,900) and 4,132 in January 2026 (reported nearly 4,000), a fall of 22% (real 18% to 23%). The January window's factor is 1.83 × 1.3: the × 1.3 still takes the spring's players (main's January draw matched the winter and spring windows of the year before), and 1.83 is the House era's flow, below 2024's.
4. **FCS overshoots, and that was hidden before.** Every division shares the era factor, and real FCS grew about as much as FBS (×1.53 against ×1.68, 2022 to the 2025 cycle). But the world's FCS was already 28% over real in 2022 (2,676 against 2,085), and the old under-delivering era hid that: main's FCS reads near real in 2024 (3,070) only because the two errors cancel. With the era fixed, FCS reads 4,711 in the 2025 cycle, 47% over the floor.
5. **Why FCS is high.** Two parts, both outside this lane. (a) FCS rosters run about 126 a program before the House limit (14,059 players coming back in 2022 across 128 programs), against about 100 to 110 real: about 33 walk-ons coming back a program. (b) An FCS player enters at an FBS player's rate in the world (19.0% against 18.7% of those coming back in 2022), where real FCS players enter at about 0.85 of the FBS rate per roster place (NCAA 2022: 16% against 19%; the 2025 cycle: about 25% against 30%). Together they make about the 28% to 47%.
6. **Division II, NAIA, Division III and junior colleges** share the factor too and would grow the same way. No real count exists for their football portal.

## The choice taken (proposed, not confirmed)

The era change lands FBS and is the root cause of item 20, but merging it alone puts FCS 47% over. Under Cain's night proxy (2026-12-03) the coordinator took the thread's recommended option: an FCS lane first, then both changes merge together, measured on one world. The FBS change waits on its branch (`claude/project-thread-6owien`, draft PR #771). Cain's card in the thread is still open; proposed, not confirmed. The era sizes are proposed, not confirmed too.

## Handoff for the FCS lane

**Start from** the branch `claude/project-thread-6owien` (the era factors: 2023 1.6, 2024 2.35, from 2025 1.83 × 1.3), so FCS is measured under the era that lands FBS. The lane's PR carries both changes, or merges after #771 is taken in.

**Root cause 1: FCS rosters are oversized.** Before the House limit an FCS program carries about 126 players (14,059 coming back in the 2022 winter across 128 programs, about 87% of a roster), against about 100 to 110 real. The extra is walk-ons: about 33 come back a program, against 77 on aid. The aid side is the FCS rule of 85 players on aid (`ncaa::scholarship_rules`). Look at how a class plan fills walk-on places at FCS (`recruiting.rs`, `class_plan`, `plan.walk_on_room`) and why walk-ons stay on. FBS runs about 130 against about 119 real, a smaller version of the same thing; check whether the cause is shared. Find a real count of FCS roster sizes first (ESPN's rosters in cfbfastR-data `rosters/csv` cover every division, `docs/research/fbs-classes-and-portal-real.md` section 2 reads FBS from them).

**Root cause 2: an FCS player enters at an FBS player's rate.** In the world, 19.0% of FCS players coming back entered in 2022 against 18.7% at FBS. Real FCS players enter at about 0.85 of the FBS rate per roster place (NCAA 2022: 2,085 of about 12,800 against 2,918 of about 15,500; the 2025 cycle: more than 3,200 against more than 4,900 on about 16,400 FBS roster places). The lean's base is the same by role in every division (`college.rs`, `lean_checkpoint`; `PIPELINE.portal_entry`), and the day's read is levelled per division (`stay_read.rs`). Find what keeps real FCS players home (money in play, partial aid, where a backup can go: an FBS backup has FCS as a step down with aid, an FCS backup has Division II) and build it into the lean from his situation. A flat FCS factor is the stopgap the card turned down.

**What the lane must measure.** One world with the trace this thread used (a temporary `eprintln` in `portal_open` behind an env var, per division: players coming back by role and aid, entrants by role, aid and why; the code, the summing script and both runs' traces are in the project folder at `afm/item20-portal/`, not on the branch): `entry_check 1.0 8 433 2100` with the env var, about 3 hours plus a 10-minute build (`CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_LTO=off ... -j 3`). Targets, labels as the world counts them:
- FCS: 2022 near 2,085 (NCAA); 2024 (the 2025 cycle) a little over 3,200 (ESPN, a floor).
- FBS stays where the branch puts it: 2024 a little over 4,900, 2025 near 4,000.
- Division I in 2025 (January 2026) over 6,700 (ESPN, a floor).
- FCS rosters near the real count it finds.
- If roster sizes change, FBS signees and transfers landing move too: read them against `fbs-classes-and-portal-real.md`.

## The FCS lane's findings (2026-12-03, thread "Fix FCS rosters and portal rate")

Under Cain's night proxy. Nothing in the engine was changed: the two causes above do not hold as written, and the one that remains needs a design choice. Proposed, not confirmed: everything below that is a recommendation.

### What was measured

- **Real rosters** (ESPN, cfbfastR-data `rosters/csv`, every player listed on a team, walk-ons in; counted 2026-12-03): a team's players in the file, FBS 118.6 (2022), 119.1 (2024), 115.1 (2025), 112.6 (2026); FCS 108.5 (2022, 117 teams), 106.8 (2025, 120 teams), 105.6 (2026, 122 teams). The 2023 and 2024 files list few FCS players, so those two years are not read.
- **The world, fall camp**, seed 442, scale 0.25, 6 years of history on the branch's era (`AFM_SQUAD_TRACE`, a temporary trace; the patch, the trace and the run's output are in the project folder at `afm/item20-portal/`): FBS 121.9 (2022), 121.8 (2023), 123.9 (2024), then 133.9 in 2025; FCS 110.0, 110.0, 108.8, then 120.9 in 2025. A second world (seed 441, played on to February 2027) read 123.5 FBS and 120.8 FCS in the fall of 2026 (the House limit, with the real 112.6 and 105.6).
- **The portal**, the same traced run, entrants a cycle (label as the world counts it): FBS 2,723 (2022), 5,057 (2024), 4,118 (2025); FCS 2,436, 4,773, 3,639. Real: FBS 2,918, more than 4,900, nearly 4,000; FCS 2,085, more than 3,200, and Division I more than 6,700 in the cycle of January 2026 (the world's 7,757).

### Cause 1 does not hold before the House limit

FCS rosters before the House limit are at real: 110.0 (2022) against 108.5, and 108.8 (2024) against 106.8; FBS 121.9 against 118.6. The earlier "126 a program" was the winter pool (14,059 across 128 programs, 110 a program) read as 87% of a roster, but the pool is the whole squad: the seniors are still on it in December. So the pre-House pool is real, and the 2024 FCS count (the 2025 cycle) is not high because of roster size. The squad plan (`recruiting::class_plan`, FCS 108) holds.

What is over is the House years. From 2025 the limit counts every body except the "designated" walk-ons, and the world designates every walk-on who was on a roster in 2024-25 (`counts::takes_a_place`: `walk_on && class_of <= HOUSE_START`). The aid places then fill to the limit and the walk-ons sit on top: 133.9 FBS in 2025 (real 115.1) and 120.9 FCS (real 106.8), 13% to 16% over; 123.5 and 120.8 in 2026 (real 112.6 and 105.6). The real rule exempts only the athletes a school would otherwise have had to cut: about 10 an FBS program and next to none at FCS, because an FCS roster was already near 105. The same excess is the January 2026 window's pool, so it adds to FCS 3,639 and FBS 4,118 in that cycle. Recommendation: designate only as many walk-ons as the program was over the limit (best first), not all of them; this needs a stored flag on the person (a save field), so it is its own lane.

### Cause 2 holds, and is larger than the 0.85 first read

The world's FCS entry rate per player on the winter pool is the FBS rate: 18.1% against 18.2% in 2022 on the traced world, 38.8% against 35.6% in 2024. Real: FCS about 0.85 of FBS per roster place in 2022, and 3,200 over 4,900 on pools of about 13,000 and 16,400 in the 2025 cycle (0.76 of FBS's rate). Where the extra FCS entrants sit in 2024 (a pool of 12,303 against FBS's 14,224): steered kids 475 (FBS 216), told 382 (FBS 33), moving up 103, playing time 1,705 and coaching change 788. The steered and told paths have no pool to scale by, and the steered path multiplies by the era (`recruiting.rs`, `u < 0.45 * era`: at 2.35 every steered kid enters), so it is the part that grew most.

Real FCS players leave less, from ESPN's own rosters (2025 to 2026, players not in their last year): FCS 72.7% stay, 6.1% appear on another listed roster, 21.2% on none; FBS 63.1%, 17.6%, 19.3%. So an FCS player who leaves is much less likely to land where the data can see him (22% of leavers against 48% at FBS), while the world lands 85% of FCS entrants (any division) against 82% at FBS. The structure that keeps real FCS players home is the landing odds, which a player reads from last year's class. A flat factor would hide it, and a landing rate that makes FCS leavers as rare as real is its own change to the portal's market, so no number is built here.

### What was and was not done

- Nothing merged: PR #771 (the era) still lands FBS and still puts FCS 49% over in the 2025 cycle (4,773 against more than 3,200), so it stays a draft.
- No fix was built for either cause: cause 1 is not the cause, the House-year exemption is a design change (a saved flag), and cause 2 needs a choice between landing odds in the lean and a sized steered path. One traced world (about 90 minutes at scale 0.25, 6 years) is the cost of each measure.
- Next lane, proposed, not confirmed: (1) landing odds by level in the entry lean, read from the last cycle's landings by origin, with the steered path read as a lean and not as the era times a flat 45%; (2) designated walk-ons only up to a program's excess over the limit. Measure both on one world: FCS 2022 near 2,085, the 2025 cycle a little over 3,200, Division I in January 2026 over 6,700, FBS unchanged, FCS squads near 106 from 2025.

## The FCS lane, built (2026-12-04, thread "Build FCS portal landing odds")

Cain agreed to the lane on 2026-12-03 ("agree"). Built in PR #799, which carries #771's era step, so both land together. The walk-on rule went in its own lane (PR #795).

**What changed.** Every portal decision is tallied by the level a man left (`recruiting::PortalLandings`, kept in the spin-up too). At fall camp an FCS player's lean is multiplied by his level's landing odds: the share of last cycle's FCS entrants who landed at a Division I school over FBS's share, to the power 0.3 (`landing_read`, `LANDING_WEIGHT`). The weight is sized on real counts, not on the world: FCS enters at about 0.8 of FBS's rate per roster place where 0.46 as many of its leavers land on a Division I roster, and ln 0.8 / ln 0.46 = 0.29. The first run read the odds at full weight and put FCS at about 0.41 of FBS, far under real, so the weight was added before the measured runs. A steered kid's one decision after year one runs on his lean, pushed × 2.5 at fall camp (`STEERED_PUSH`), not 45% times the era. Sizes proposed, not confirmed.

**What the world lands on its own.** Seed 453's history: FCS entrants land in Division I at 0.36 to 0.45 of FBS's rate (2012 to 2019), near real's 0.46 (ESPN rosters 2025 to 2026). So the landing side was already real; only the entry side ignored it.

**Measured** (seed 453, 0.25 scale, 6 history years; traces in the project folder at `afm/item20-portal/`, `trace-seed453-landing*.err`). Entrants a cycle, label as the world counts it:

| | before the walk-on rule | with it (main) | real |
|---|---|---|---|
| FBS 2022 | 2,646 | 2,646 | 2,918 |
| FCS 2022 | 1,801 | 1,801 | 2,085 |
| FBS 2024 (2025 cycle) | 4,934 | 5,058 | more than 4,900 |
| FCS 2024 (2025 cycle) | 3,402 | 3,341 | more than 3,200 |
| FBS 2025 (January 2026) | 3,867 | 3,576 | nearly 4,000 (reported) |
| FCS 2025 | 2,740 | 2,323 | |
| Division I January 2026 | 6,607 | 5,899 | more than 6,700 |

- FCS's rate per player against FBS's: 0.80 in 2022 (real 0.85), 0.84 in 2024 (real 0.76), 0.70 in 2025. Before the lane it was 1.0 to 1.09.
- FCS steered entrants in 2024: 127 (seed 442 before: 475).
- Before the lane, seed 442: FCS 2,436 (2022) and 4,773 (2024).

**What is left** (in `GAPS.md`): the January 2026 window is 12% under real since the walk-on rule shrank its pool, so the January era factor wants resizing on a world with the rule (its own item); 2022 runs 9% to 14% under at both levels; levels below Division I don't read landing odds.
