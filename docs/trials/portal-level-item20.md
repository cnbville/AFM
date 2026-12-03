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

## What waits on Cain

The era change lands FBS and is the root cause of item 20, but merging it alone puts FCS 47% over. See the decision in the thread. Sizes proposed, not confirmed.
