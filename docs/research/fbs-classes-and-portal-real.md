# Real FBS classes, rosters and the portal, 2025 and 2026 (research, 2026-12-01)

Research only. No world was run and no game code changed. It answers the signees lane from `docs/trials/future-run-seed321.md` ("Against real" and "Signees") and audit item 20 (`docs/trials/realism-audit-seed321.md`): what a real FBS class, roster and portal cycle looks like under the House limit, and where the world sits against it. Proposals at the end are **proposed, not confirmed**.

Reproduce the two tables with `python3 -I data/real-world/scripts/fbs_classes_portal.py OUT` (`fbs_classes_real.csv`, `fbs_transfers_real.csv`, both in `data/real-world/`).

## What could and could not be read

- **Read from the data itself** (GitHub raw files and release downloads open from the cloud environment): 247Sports commits by team and class, from the sportsdataverse `cfb_recruits` release, 2018 to 2026; and ESPN's rosters, every division, walk-ons in, from cfbfastR-data `rosters/csv`, 2021 to 2026. Counts below are mine from those files.
- **Reported only on 2026-12-01** (search summaries; ESPN, On3, CBS, NCAA.com, NBC, SI, Hudl and the others did not open from here, so no page was read): every portal count, the 23% and 18% falls, the scholarship counts.
- **Read since, on 2026-12-02** (thread "Fix falling FBS portal entries", once the cloud environment allowed ESPN and Front Office Sports): the portal counts of section 3, from the pages. Still only reported: On3's nearly 4,000 FBS players for 2026 (the site refuses automated readers), CBS's just shy of 3,300 scholarship players (no page at the address the search gave), the NCAA's later 18% and NBC's series.
- **Not found anywhere reachable:** a count of walk-ons a roster, a count of programs that fund all 105 places, an NCAA count of the 2026 window after it closed, any real figure for the 2027 class or later.

## 1. Real FBS classes (data)

247Sports commits to FBS programs, high school and junior college, rated or not; preferred walk-ons are not on the lists. Two program sets: the 131 the audit used, and the 138 FBS programs of `colleges.csv` (new members' earlier FCS classes included).

| Class | Signees, 131 programs | A program | Signees, 138 programs | Power 4 / rest (138) | Unrated |
|---|---|---|---|---|---|
| 2018 | 3,123 | 23.8 | 3,295 | 1,607 / 1,688 | 522 |
| 2019 | 3,200 | 24.4 | 3,339 | 1,635 / 1,704 | 775 |
| 2020 | 3,224 | 24.6 | 3,370 | 1,668 / 1,702 | 784 |
| 2021 | 2,849 | 21.7 | 2,967 | 1,536 / 1,431 | 692 |
| 2022 | 2,686 | 20.5 | 2,797 | 1,501 / 1,296 | 569 |
| 2023 | 3,037 | 23.2 | 3,171 | 1,619 / 1,552 | 351 |
| 2024 | 3,081 | 23.5 | 3,220 | 1,602 / 1,618 | 290 |
| **2025** (first House class) | **3,180** | 24.3 | 3,291 | 1,616 / 1,675 | 347 |
| **2026** | **3,356** | 25.6 | 3,491 | 1,714 / 1,777 | 316 |

- **Real classes did not jump under the House limit.** They fell in 2021 and 2022 (the covid-year eligibility and a crowded portal), then rose about 25% from 2022 to 2026 (2,686 to 3,356), 3% and 6% in the two House years. Median a program is 23 in 2024 to 2026; the mean is pulled up by a few very large classes (the largest in 2025 and 2026 are 83 and 69 on the 138 set, one program each).
- The repo's earlier "2,913 real" is the same release averaged over classes 2022 to 2026 and scaled by home-state matches (`talent_by_state.csv`); on the 131 set the plain mean of those five classes is 3,068. The 2026 class is still gaining late signees (3,275 in the older pull in `college_recruiting_classes.csv`, 3,356 now).
- **The world against it** (the log's year is the football year, so label 2024 is the class of 2025):

| World label (class) | World signees | Real class | World over real |
|---|---|---|---|
| 2024 (2025) | 4,485 | 3,180 | +41% |
| 2025 (2026) | 3,935 | 3,356 | +17% |
| 2026 (2027) | 3,288 | not signed yet | next real class at the recent growth would be about 3,500 |
| 2027 to 2034 | 3,664 to 3,950 | vs the 2026 class | +9% to +18% |

  So "signees run above real" is mostly the first two House classes. The world's 28 to 30 a program later is about 10% to 15% above the real 25.6, and real is still rising.

## 2. Real rosters and walk-ons (data, with a caveat)

ESPN's rosters per season, FBS programs (`fbs_transfers_real.csv`). The snapshot date inside a season is not recorded in the file, and designated (grandfathered) athletes stand outside the 105, so these are not "the 105 count".

| Season | Mean roster | Median | Programs over 105 |
|---|---|---|---|
| 2022 | 118.5 | 117 | 133 of 138 |
| 2023 | 117.1 | 118 | 130 |
| 2024 | 118.9 | 119 | 134 |
| 2025 | 114.7 | 113 | 124 |
| 2026 | 112.2 | 111 | 105 |

- Real rosters shrink slowly (119 to 112 in two seasons) and 33 of 138 programs sit at or under 105 in 2026. The world starts at 130 on 1 January 2026 (above every real snapshot) and ends at 104, which is below the real 2026 median and may be where real is going once the designated athletes age out (by about 2029) but is not where real is now.
- **Walk-ons: no real count found.** ESPN's file has no scholarship flag. What exists: a search summary that the SEC kept 85 scholarships for 2025, leaving about 20 walk-ons at each SEC roster (CBS Sports, not opened); the earlier repo measure of 7.6 a roster before the House limit; and a general claim that walk-ons were 20% to 40% of a team before it (an article, not a survey). The world's walk-ons end at 3% of a roster (about 3 a program).

## 3. Real portal cycles

Read from ESPN's and Front Office Sports' pages on 2026-12-02, except the two figures marked reported (the first version of this section, 2026-12-01, had every figure from search summaries). Each ESPN figure is "more than", so a floor. The world's label is the season just played, so the 2025 cycle (9 to 28 December 2024 and 16 to 25 April 2025) is label 2024 and the single window of 2 to 16 January 2026 is label 2025.

| Real cycle | All FBS players | FBS scholarship players | World (label) |
|---|---|---|---|
| 2025 (two windows) | more than 4,900 (ESPN) | more than 3,400 (ESPN) | 3,213 (2024) |
| 2026 (one window) | nearly 4,000 (On3, reported; CFBDepth the same) | more than 3,200 (ESPN); just shy of 3,300 (CBS Sports, reported) | 3,223 (2025) |

- Division I together, both read: more than 8,100 in 2025 (ESPN's 4,900 FBS and more than 3,200 FCS) and more than 6,700 in 2026 (ESPN, 2026-01-17), about 17% down. The world reads 6,283 and 6,261. Baker's 23% for FBS was said on 13 January with the window open until the 16th (Front Office Sports), so it is not a final count.
- Other figures that do not match these: On3's 4,201 for 2025 (On3's own count; the page that quotes it does not say whom it counts; it sits between ESPN's two, so it is neither all players nor scholarship players, and this section had it as the scholarship count until 2026-12-02), Hudl 3,681 and "3,200 and counting" for 2025 (tracked entrants only; older counts), NBC's NCAA series (FBS scholarship transfers 1,946 in 2021-22, 2,303 in 2022-23, 2,707 in 2023-24, and "over 3,700" players who transferred in 2024-25, which is moves, not entries), and a later ESPN line that the FBS scholarship total "surpassed 3,200 in 2024-25" (2025-09-17; the same writer had "more than 3,400" entering in May 2025). "More than 3,200 FBS scholarship players making moves in January" is ESPN's own count of the 2026 window (2026-02-17), read.
- Scholarship share of the all-player count: 3,400 of 4,900 is 69% in 2025 (75% in the first week of the December window: more than 1,500 of almost 2,000, ESPN); 3,200 to 3,300 of the reported 4,000 is 80% to 82% in 2026. So players without a scholarship were about 1,500 entries in 2025 and about 700 to 800 in 2026: the scholarship count hardly moved, and most of the real fall is players without one.
- **The entry rate is the larger gap.** Entrants over the roster stock (ESPN rows: 16,412 in 2024, 15,835 in 2025): about 30% in the 2025 cycle (read) and 25% in 2026 (on On3's reported 4,000). The world's all-roles rate is 18.2% on 17,676 at 1 January 2026. So the world is low on the rate, not only on the pool: the pool the world has (17,676, 130 a program) is bigger than real, and it still enters fewer. The earlier answer that "each role's yearly entry rate stays" was given on the premise that the world was at real in 2026; it was not (`future-run-seed321.md`, "Against real").
- **Landings, read from the rosters** (`fbs_transfers_real.csv`): players on an FBS roster in a season who were on another team's roster the season before. 2,340 from FBS programs (2025 season) and 2,366 (2026), plus 461 and 700 from lower divisions (a floor, since the lower divisions' rosters in the file are thin), and 1,118, 1,487, 1,788 from FBS in 2022, 2023, 2024. So real landings on FBS rosters about doubled from 2022 to 2025 and held in 2026 while entries fell (Division I about 17% on ESPN's counts; FBS 23% by Baker with the window still open). Against the 4,000 entrants of 2026, FBS-to-FBS landings alone are 59%; the NCAA's 2022 figure for any new aid school was 62.8%.
- **How many find a school, read 2026-12-02** (ESPN, 2026-01-17): more than 1,200 FBS scholarship players in the portal were still unsigned on 15 January 2026, "more than one-third of the FBS scholarship players in the portal" (some of them committed and not yet signed); in the 2024-25 cycle more than 97% of the Power 4 scholarship players who transferred ended up at a new school; and 39 FBS programs landed 20 or more transfers in the 2026 offseason.
- **The world's landings:** the 957 is only FBS-to-FBS; read from every origin the world lands 1,676 and 1,652 (2025 and 2026), about 60% and 54% of real, and 40% of real's FBS-to-FBS count. Real FBS programs bring in about 25.6 signees and about 22 players from other rosters a year, the world about 30 signees and 12. See section 6 (read 2026-12-02).

## 4. What the reader's panel now shows

`C40.entrants` (reader panel): the NCAA's 2021 and 2022 points stay; Hudl's 2025 point (3,681, which sat at the wrong label) and FCS 665 (a floor) are replaced by the all-player counts (label 2024: FBS 4,900 and FCS 3,200, read from ESPN's pages on 2026-12-02; label 2025: FBS 4,000, On3's, still reported and marked so in the panel's note) and a scholarship line (3,400 and 3,200, read; it was 4,201 and 3,300 until 2026-12-02). Two checks, added 2026-12-02, read the world against the counts that are both read and like for like: `C40.fbs_entrants_2025` (FBS, label 2024, real 4,900) and `C40.d1_entrants_2026` (Division I, label 2025, real 6,700; no data until the world has played past that cycle).

## 5. Proposals for Cain (proposed, not confirmed)

Each item stands on its own. They reopen item 1 of Cain's 2026-12-01 answers ("entry rates stay"), which was given on the wrong premise.

1. **Read the world's landings before anything is sized.** Read `C40.landed` (and the FBS destination share) on the future run's existing book, no world run, to see whether 957 is "players landing on an FBS roster from anywhere". Real is about 3,070 for 2026 (2,366 from FBS plus at least 700 from below). Yes / no. My pick: yes. It is free and every other item depends on it.
2. **Add a landings check to the reader.** A check "players landing on an FBS roster from another team" with real 2,801 (2025) and 3,066 (2026) from `fbs_transfers_real.csv`, beside `C40.fbs_found`. Yes / no. My pick: yes, once item 1 shows the world's count means the same thing.
3. **Raise the portal entry rate to real's.** One factor on every role's chance, so the shares by role stay: the world's 18% of a roster to about 25% (the 2026 cycle's, one window under the House limit), then re-measure on the queued re-run. Yes / no. My pick: yes, but only after item 1, since more entrants with the same landings leaves more players with no school.
4. **Size the class after the portal, not before.** Under the real calendar the January window lands about 3,000 players before the late signing period, and the class fills what is left. The plan today fills every open place with signees and then walk-ons; let it read the landed transfers first, so the class falls out of the holes that remain. Yes / no. My pick: yes, as the cause of the 41% and 17% (a class sized to a 105-place roster with no transfers landing is a bigger class).
5. **Keep walk-ons at 3% until a real count exists.** No reachable source counts them, and the ESPN roster surplus (112 to 115 against 105) is designated athletes as much as walk-ons. Yes / no. My pick: yes, keep; the roster size from 130 down to 104 is the part to compare on the re-run (real 2026 median 111).
6. **Real classes for the world's own check.** Replace the five-year mean in `C37.fbs_signees` by the real series per class (the CSV), so the check reads each class against its own real number. Yes / no. My pick: yes.

## 6. The world's landings, read (2026-12-02)

Read-only: the future run's existing book (`future-seed321-20261125-7071c19`, PR #667's run, before the rebuild lanes) through `future-read.yml`; no world run, no game code. Raw rows: `docs/trials/future-run-seed321-raw/read-6-landings.txt`. This answers item 1 above.

**What the 957 counts.** Only FBS entrants whose landing school is FBS. The book's `recruiting_log__portal` has one row a player a cycle (`from`, `to` and `to_program` are the divisions and the school he landed at; a player who went back to his old school has `to` empty, so he is not a landing; no row has the same school at both ends). The earlier query filtered `"from" = 'FBS'`, so everyone who came up from FCS, Division II, III or the NAIA was left out. Junior college players never land in FBS through the portal (their moves up are signees). The same rows count every window of the cycle, after signing day included.

**The like-for-like count.** A cycle's label Y is the season just played, so label 2024 is the real 2025 cycle (landing on 2025 rosters) and label 2025 the real 2026 cycle. Players landing on an FBS roster from another team's roster:

| Real season (world label) | World, all origins | of it from FBS | of it from below FBS | Real, all (FBS + below) | Real from FBS | Real from below (floor) |
|---|---|---|---|---|---|---|
| 2022 (2021) | 517 | 235 | 282 | not read | 1,118 | not read |
| 2023 (2022) | 983 | 599 | 384 | not read | 1,487 | not read |
| 2024 (2023) | 1,214 | 666 | 548 | not read | 1,788 | not read |
| **2025 (2024)** | **1,676** | 834 | 842 | **2,801** | 2,340 | 461 |
| **2026 (2025)** | **1,652** | 957 | 695 | **3,066** | 2,366 | 700 |

Later labels (the world after the House cycles): 1,312 (2026), 1,344, 1,196, 1,347, 1,292, 1,126, 1,354, 1,022, 1,095 (2034); from FBS 600 to 860.

- **The world lands 60% (2025) and 54% (2026) of real, not a third.** The 957 was the FBS-to-FBS part; the whole is 1,652. A program takes in about 12 transfers a year in the world against about 22 in real (3,066 over 138 programs), not 7 against 22.
- **The shortfall is all FBS-to-FBS.** The world lands 36% (2025) and 40% (2026) of real's FBS-to-FBS count (834 against 2,340; 957 against 2,366), and 21%, 40% and 37% in the three earlier years. From below FBS the world is at or above real's floor (842 against 461; 695 against 700), so that part is not short.
- **Entrants that found an FBS school.** 957 of the world's 3,223 FBS entrants (30%) in label 2025, against real's 2,366 of about 4,000 (59%). The world's other FBS entrants: 924 landed in FCS, 880 found no school or went back, the rest elsewhere. So the world is low on the landing side by more than on the entry side (entrants 81% of real in 2026, landings 40%).
- **The book's own checks do not read this.** `C40.fbs_found` (FBS entrants who found an NCAA scholarship school, 60.4% against the NCAA's 62.8% for 2021-22) is a share of FBS entrants who landed at a scholarship school (its exact definition was not re-read), not a count of FBS arrivals, so it can sit at real while the FBS-to-FBS count is well under real. `C40.landed` is a panel, with no real. `log_history.portal_landed` (12,844 in label 2025) counts landings at every level, junior colleges included, so it is not an FBS figure either.

**Caveats.** Real counts are name matches between two ESPN roster files, so they include every change of roster (a cut and re-signed player, a transfer without a portal entry, a name clash) and the world's are portal rows only. The lower-division real counts are a floor. The world's rows past label 2034 are partial (the run ends in 2035).

**Items 2 to 4, after the read** (each still proposed, not confirmed):

2. **Landings check: still holds, with the definition fixed.** Count every portal row with `to = 'FBS'` whatever the origin, and show FBS-to-FBS and from-below beside it, against real 2,801 and 3,066 (and 1,118, 1,487, 1,788 for the three years before). The world's all-origin count is 1,676 and 1,652; the 957 would have been compared with the wrong real figure.
3. **Raise the entry rate to 25%: does not hold as a first step.** The gap is in landings (FBS-to-FBS at 40% of real) far more than in entries (81%). Raising the rate alone adds entrants with no school: the world already leaves 880 of 3,223 FBS entrants with none. Hold it until the landing side is traced and fixed, then read what entry rate is left to close. Entry and landing share the 130-to-104 roster pool, so they should be read together on the queued re-run.
4. **Size the class after the portal: still holds, and the read supports it.** The world lands fewer transfers while its classes sit above real (41% and 17% in the first two House classes). The class plan (`class_plan`, `world/recruiting.rs`) counts a portal entrant's place as open to the class because he is leaving, and counts a transfer only once he has landed, so signees can take places the landing transfers would have filled. That is a reading of the code, not measured: nothing here proves how much of the 40% FBS-to-FBS gap it explains, and the first step is the landing trace in item 3.

## Gaps noticed

- **Logic (medium):** the world's FBS-to-FBS portal landings are 40% of real (section 6), and the class plan may lean on that (item 4); the landing side is untraced.
- **Tools (low):** `C37.fbs_signees` averages five classes across the first House jump (item 6); the portal row keeps no scholarship flag (`GAPS.md`).
- **Tools (low):** the portal figures were read from ESPN's and Front Office Sports' pages on 2026-12-02 (`rates.json`, `portal_entrants.fbs_cycles_2025_2026`), except two: On3's nearly 4,000 FBS players for 2026 (the site refuses automated readers) and CBS's just shy of 3,300 (no page at the address the search gave). An NCAA count of the 2026 window would settle both; NCAA.com does not open from the cloud environment.

## Sources

Read: [sportsdataverse `cfb_recruits` release](https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_recruits) (247Sports commits), [cfbfastR-data rosters](https://github.com/sportsdataverse/cfbfastR-data/tree/main/rosters/csv) (ESPN rosters). Read from the page on 2026-12-02: [Front Office Sports](https://frontofficesports.com/article/college-football-transfers-down-23-after-schools-started-paying-players/) and seven ESPN pieces (the list with dates is in `docs/trials/future-run-seed321.md`, "Sources for the real figures", and in `rates.json`). Reported through search summaries, pages not opened: [On3](https://www.on3.com/news/college-football-transfer-portal-winners-lsu-indiana-more/), [CBS Sports](https://picks-s1.cbssports.com/college-football/news/2026-college-football-transfer-portal-winners-losers/), [NBC Sports' tracker](https://www.nbcsports.com/college-football/news/college-football-2025-transfer-portal-tracker), [NCAA.com, "10 numbers"](https://www.ncaa.com/news/football/article/2026-01-16/10-numbers-breaking-down-2026-college-football-transfer-portal), [CBS on the SEC's 85 scholarships](https://www.cbssports.com/college-football/news/sec-maintains-85-scholarship-limit-for-2025-season-ahead-of-transformative-house-v-ncaa-settlement).
