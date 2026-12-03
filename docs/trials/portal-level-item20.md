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

## The choice taken (confirmed by Cain, 2026-12-03)

The era change lands FBS and is the root cause of item 20, but merging it alone puts FCS 47% over. Under Cain's night proxy (2026-12-03) the coordinator took the thread's recommended option: an FCS lane first, then both changes merge together, measured on one world. The FBS change waits on its branch (`claude/project-thread-6owien`, draft PR #771). Cain confirmed it on the thread's card the same morning ("FCS lane first, then merge"). The era sizes are proposed, not confirmed too.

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
