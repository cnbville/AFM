# Research for realism

Research done on the old Claude account in its last week (from 2026-10-14), so the new account can use it. Research only: these files never change the engine or a design spec. Every figure has a source; gaps are said plainly. Anything that points to a design change is listed as a proposal for Raichel, marked "proposed, not confirmed".

| Area | File | Feeds | State |
|---|---|---|---|
| 1. Engine and tactics targets | [engine-and-tactics.md](engine-and-tactics.md) | Engine physics fixes and their trial 4 checks, plays and tactics research list, trial 3 finding 6 | Done 2026-10-14 |
| 2. 2026 rules and money (NCAA after House, NFL CBA and cap) | [rules-and-money-2026.md](rules-and-money-2026.md) | Section 5, calendar, world money and eligibility | Done 2026-10-14 |
| 3. Real baselines for trial 3 findings, dataset gaps | [trial3-baselines.md](trial3-baselines.md) | Trial 3 findings 1-9, `data/real-world/README.md` gaps | Done 2026-10-14 |
| 4. Development and injuries | [development-and-injuries.md](development-and-injuries.md) | Section 6b, player model, in-game injuries | Done 2026-10-14 |
| 5. High school playoff formats and practice limits | [hs-playoff-formats.md](hs-playoff-formats.md) | Open question Q2, high school world, section 6b | Done 2026-10-14 (a few gaps listed) |
| 6. Media, social media and fans (NFL, college, high school) | [media-and-social.md](media-and-social.md) | Section 6 topic "media, social media and fans" | Done 2026-10-18 (gaps listed) |
| 7. The real NIL and revenue-share split (by sport, position, star level, the House settlement) | [nil-split-by-sport.md](nil-split-by-sport.md) | Realism audit item 14 (NIL spread), `world/ncaa.rs`, `world/recruiting.rs` | Done 2026-11-24 (Opendorse PDFs not opened; proposals not confirmed); proposal 4 built 2026-11-25, sizes not confirmed |
| 8. Scheme sequencing | [sequencing.md](sequencing.md) | Section 12: direction set-ups, play action and the run game, predictability, upsets by spread, coverages, Big Data Bowl terms, the series library | Done 2026-11-24 |
| 9. The 24-team College Football Playoff (2027 on) | [cfp-24-team.md](cfp-24-team.md) | Calendar, college postseason, conference title games, schedules, money | Done 2026-12-10 (Cain answered both questions; details proposed, not confirmed) |
| 10. What PFF data could do, and what its terms allow | [pff-brainstorm.md](pff-brainstorm.md) | Every lane stalled for per-man or college charting; the PFF Pro question | Done 2026-12-20 (four questions for Cain) |
| 11. Real throw speed by age and level, and a velocity-to-rating map for Arm Strength | [throw-speed.md](throw-speed.md) | QB Arm Strength curve (54 elite high school, 76 draft, 79 peak), `game/scrimmage.rs` ball speed | Done 2026-12-21 (curve not too wide; sources thin, nothing for ages 14 to 16; map proposed, not confirmed) |

Each figure is labelled **[published]** (someone else's study or official source, linked), **[computed]** (Claude's arithmetic on raw real data, dataset named, script in `data/real-world/scripts/`) or **[estimated]** (Claude's judgment or model, such as an upper limit). Engine targets and proposals are Claude's reading, not data.

A plain-words summary of each area's findings is in [findings-summary.md](findings-summary.md).

Data files and the scripts that make them live in `data/real-world/` (see its README).
