# Long loading screens on the 8 GB Mac (2026-12-21)

Cain: "I'm getting way too many loading screens that take around 1 or 2 minutes" (M1 MacBook Pro, 8 GB, summer 2025 South Carolina save, app 0.2.1062). Trace only, no code change merged: the stop rule after one build attempt that didn't move the measure, because the real fix is structural (below).

## What his Mac logged

`logs/slow-calls.log` (every call of 2 s or more), 13 to 20 December, 179 calls:

| Call | Count | Own time, median | Own time, max |
|---|---|---|---|
| load (open a save) | 7 | 39 s | 118 s |
| save | 7 | 28 s | 31 s |
| people_say (a talk line) | 7 | 11 s | 40 s |
| dashboard (Home) | 18 | 4 s | 17 s |
| portal_desk | 8 | 10 s | 37 s |
| legacy_strip (on most screens) | 13 | 2 s | 28 s |
| recruit_board | 10 | 4 s | 21 s |
| sb_depth, sb_needs | 6 | 3 to 18 s | 41 s |
| find_recruits | 3 | 2 s | 24 s |

Quick calls queue behind a slow one (one game, one call at a time): after the 118 s load, six small calls each waited 15 to 17 s; on 20 December the cap board waited 52 s for 0.1 s of its own work. Continue, Next and Holiday are not in the log. His Mac had 2.9 of 4 GB swap in use with the game closed. The same screen swings from 3 to 37 s, the mark of swapping.

## The same screens in the cloud

Seed 661 summer world (`world-2025-seed661-29y-takeover-d7eed0c`), South Carolina, career seed 7, 8 July 2025; `afm/loading-screens/` in the project folder (`sc.py`, `steps-main.tsv`). The game holds 4.7 GB. Each screen takes 0.1 to 1.3 s of work here, but reads (pages it touches) 1.4 to 2.3 GB of the 4.7 GB:

| Screen | Work | Memory read |
|---|---|---|
| Home | 1.0 s | 2.28 GB |
| legacy strip | 0.26 s | 1.37 GB |
| portal desk | 0.98 s | 2.16 GB |
| recruit board | 1.33 s | 2.14 GB |
| cap board | 0.19 s | 1.86 GB |
| Find recruits | 0.77 s | 1.67 GB |
| squad needs | 0.28 s | 2.01 GB |

On an 8 GB Mac that holds the OS, the window and 4.7 GB of game, most of that is read back from compressed memory or swap: seconds per GB.

## The cause

A screen asks a question of every person (about 0.9 million on this world): "committed to us?", "a three-star in our state's class?", "drafted in the last ten years?", "in the portal?". Each person is one 1,584-byte block (`size_of::<Person>()`, 1,032 of it his `Player`: ratings, habits, body, history), so reading one field of everyone reads the whole people list (about 1.4 GB here), and the calendar and pro career behind each man bring the rest. Sampled with gdb, each screen has its own walks: Home `counts::class` (four times) and the NIL medians, the legacy strip `legacy::college::position_counts` (seven walks, one a position group) then `state_top`, the portal desk two walks of its own, the recruit board `counts::class` and `recruiting::class_plan` for rival bids, the squad's needs `needs::map` and `plans::knowers`. There are 45 whole-people walks in `afm-game` and 178 in the engine.

## The attempt that didn't move it

Short kept lists (`world/kept.rs`) for three walks: each program's commits and offers for `counts::class`, the portal's movers for the portal desk, the pros for `position_counts`, under a screen's hold. The answers were the same, but each screen still read 1.4 to 2.3 GB (`steps-kept-try.tsv`): the next walk on the same screen reads the same pages. A list per walk is dozens of lanes. The patch is `afm/loading-screens/kept-lists-try.patch`, not merged.

## What would fix it (proposed, not confirmed)

The fix is in how a person is laid out, not in each screen: the fields every walk filters on kept apart from the bulk, so a walk reads a few tens of MB, not the whole people list. Options and questions are in the thread's reply.
