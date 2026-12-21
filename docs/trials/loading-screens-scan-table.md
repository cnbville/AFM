# The scan table: what the slow screens read now

2026-12-21, thread "Build the small scan table for fast screens". Cain chose the small scan table on the card in "Cut the long loading screens" (the trace: `docs/trials/loading-screens-8gb.md`, PR 1308). How it works: `docs/reference/how-it-works/people-scan.md`.

## How it was measured

- The seed 661 summer world (29 years of history, 4.7 GB in memory), a college career at South Carolina on 8 July 2025, career seed 7.
- `afm_play` in a browser build, each screen called twice in a row. "Read" is the memory the screen touched (Referenced in `/proc/<pid>/smaps` after `clear_refs`), the number that decides how much an 8 GB Mac reads back from swap.
- Main is 401b50a. Every answer was compared with main's byte for byte (two visits of each screen, three days played, every screen again): all 37 the same.

## Second visit, GB read

| Screen | Main | Scan table | CPU seconds, main → now |
|---|---|---|---|
| Home (dashboard) | 2.28 | 1.03 | 0.9 → 0.4 |
| Legacy strip | 1.37 | 0.06 | 0.2 → 0.02 |
| Portal desk | 1.99 | 0.56 | 0.5 → 0.4 |
| Recruiting board | 1.95 | 0.80 | 1.1 → 0.3 |
| Cap board | 1.86 | 0.33 | 0.4 → 0.06 |
| Find recruits | 1.67 | 0.84 | 0.5 → 0.3 |
| Squad needs | 2.01 | 0.21 | 0.3 → 0.06 |
| Depth chart (no walk, for scale) | 0.19 | 0.19 | 0.1 |

After three days played, every screen again: the same answers as main, and about the same reads (Home 1.08, the board 0.87, Find 0.90, the portal 0.61, the cap board 0.37, squad needs 0.26).

First visits: the table is built when a world opens or a career starts and after each Continue, while the people are still in memory, so most first visits read what a second does. Two still read more the first time: the recruiting board (1.91, the season's growth fit for the players' roads, kept for the season in `road.rs`) and the portal desk (0.94, its kept lists' first fill).

## What is still read, and why

Counted by memory region on the second visit:

- **Recruiting board, 0.39 GB of people.** It prices each board recruit's rival offers (`recruiting::usual_nil_parts`), which reads every rival program's roster man by man (its class plan, `class_plan`; its paid line, `PaidLine::read`; the men ahead of him, `ahead_of_recruit`). One read a program a screen now (`NilKept::screen` holds the paid lines), but the men are still read once.
- **Find recruits, 0.50 GB of people.** The men its pool lets through, each read for his ratings, file and film (`lane_find/fields.rs`, `scouting/dept.rs`).
- **Home, 0.42 GB of people.** The dashboard's reads of the roster and the class, plus the guided week's tasks after it.
- **Portal desk, 0.19 GB of people and 0.13 GB of other heap.** Every portal entrant read for his row.
- The rest of each screen's read is the malloc arenas (the men's own lists, the folk stores), 0.1 to 0.4 GB.

## Gaps

- The recruiting board and Find still read 0.4 to 0.5 GB of men: each rival's roster read for the class plan and paid line. A compact roster read per program (the class plan's own fields) would cut it. Impact: medium.
- Nothing in the world's own day steps uses the table, so Continue's walks read everyone as before. Impact: medium (Continue was not in the slow-calls log).
