# Sanity check seed 402: the lane plan (2026-12-01)

Source: "Cain's answers (from 2026-12-01)" in `sanity-check-seed402.md`. Every group is agreed; the picks there are Claude's, Cain's to change. This file only says how to cut the work into threads and in what order. Planning only: nothing here is built, and passing a lane to a build thread is the coordinator's job with Cain's message attached.

Rules that shape the cut (project instructions): one item per thread, a written brief with a fixed scope, stop after two failed attempts, one final reply. Each lane updates its `docs/reference/how-it-works/` page and `GAPS.md` in its own PR.

## How conflicts were read

- Two lanes conflict when they edit the same lines or the same table. Different lines in one file merge fine; the real cost is a PR that goes `dirty` while CI runs (merge main in at once, merge on green).
- File overlap counted on `app/ui` (2026-12-01): `navAdd(` is in 38 files, `PLAYER_TABS.push` in 10, `<select` in 38 (app and reader), `toLocale` in 29, `hostTabs` in 1. The sidebar, player tabs, selects and dates share 7 to 20 files with each other, never the same lines.
- The shared single points are `app/ui/app.js` (the nav table, `api()`, `render`), `ui/showtime/`, the clock files (`world/clock.rs`, `world/sections.rs`, `lane_core/desk.rs`) and the one CSS/CI check list. Lanes that edit one of those run one at a time.

## The lanes

Model: O = Opus (engine, results logic, cross-cutting design), S = Sonnet (screens from agreed design, mechanical moves, lookups). Size is a guess from past lanes: S small about 3 to 5 h, M about 5 h, L about 7 to 8 h, to merge.

| Lane | Scope (one line) | Touches | Needs | Don't run with | Model | Size |
|---|---|---|---|---|---|---|
| **N1** | One sidebar table in one file, no `navAdd`, short opening list, search, test that fails on a missing screen | `app/ui/app.js` nav, the 38 `navAdd` files, new nav table file | none | N5, H2 (needs it), A1, K5 (all edit `app.js`) | S | M |
| **N5** | "Out of work" as a seat of its own with its short list | the nav table, `app.js:380` seat test | N1 | N1 | S | S |
| **N2** | One player tab table with groups and sub-tabs | `screens/core.js:1955`, the 10 `PLAYER_TABS.push` files | none (sub-tabs read better after K2) | O3 (same `core.js` page, different lines) | S | M |
| **N3** (with N4) | Host owns the one tab row; wrapped pages hand tabs up; fix the crumb and doubled title | `screens/hosts.js`, the 9 wrapped hosts, Capital's pages | N1 (sidebar entries), ideally K2 | N1, K2 | S | M |
| **K6** | Six undefined colours become Showtime tokens; CI check on every `var(--name)` | `ui/showtime/` tokens, 8 style files, `gameday.css:219`, CI | none | none | S | S |
| **K1** | Showtime menu + helper; replace all 162 `<select>`; CI check on new `<select` | `ui/showtime/`, 38 files in `app/ui`, 5 in `reader/ui` | none | other mass moves (K2, K3, K4, O1 screens) | S | L |
| **K2** | One tabs part and one switch part; move the 161 uses | `ui/showtime/`, 27 class names across screens | none | K1, K3, K4, N3 | S | M |
| **K3** | One table part, pinned name column, column picker; move the 144 tables | `ui/showtime/`, `app.css` `.tbl`, 31 files | none | K1, K2, K4, H1 | S | L |
| **K4** | One empty-state part (three slots); move the 425 lines | `ui/showtime/`, 58 files | none | K1, K2, K3 | S | L |
| **K5** | Loading state on every screen change; errors in place with reason and retry; autosave failure says why; toasts stop stacking, save toast drops the file path (small bugs with the same cause) | `app.js` `render` and `api()` error path, `autosave.rs` message | A1 (same `api()`) | N1, A1 | S | M |
| **A1** | A table of big commands in the game; refused without `confirmed`, answers with its consequence; `api()` shows the one dialog; list undo on the toast; test that fails on an unlisted roster, staff, contract or offer command | `Game::call` dispatch and the `lane_*` command files, `app.js` `api()`, the ~20 call sites without a confirm | none | N1, K5 (`app.js`), T5 (needs it) | O | L |
| **T1** | One open-decisions list in the engine (what, by when, what happens if you don't), read by Continue, Holiday, pinned row, inbox filter, Home. **Built 2026-12-01** (`world/decisions.rs`, `lane_core/needs.rs`): the holiday already comes back on the day a decision of yours that costs something lapses and names it, so T3 keeps the huge moments, the dialog and the other returns' reasons | `world/clock.rs`, `world/folk/scene.rs`, `lane_core/desk.rs`, `status`, new list module | none | T2, T3, T4, T6 | O | L |
| **T2** | A second gear that runs to the next thing that is yours or your game; empty stops say what comes next; the six-stop Continue stays. **Built 2026-12-03** (`world/for_you.rs`, `lane_core/for_you.rs`): Next for you beside Continue, 0.4 to 1.6 presses a day on the seed 402 world against 6.2 to 6.8 stops | `world/sections.rs` `next_stop`, `clock.rs`, the Continue screen button | T1 | T1, T3 | O | M |
| **T3** | Holiday stops for your huge moments only, others in the recap; dialog lists every huge date with its toggle; every return names its reason; no open decision passes silently. Closes Y2 (the same cause) | `world/clock.rs` `huge_for`, the holiday dialog screen, `calendar.md` line it replaces | T1 | T1, T2 | O | L |
| **T4** | One grouped recap for what happened while away; a full-screen moment only for the stop you stand on. **Built 2026-12-03** (`world/desk.rs`, `Desk::stand`, `Recap`; `lane_core/desk.rs`, `stand`, `recap_json`; `core.js`, `showRecap`): each moment knows when it happened, a stop the clock ran past keeps only its own section's moments full-screen and the rest come as one sheet by kind, kept on Your career's Big moments (`inbox.md`, "The big moments") | `lane_core/mail.rs` (5 places), `front_office/market.rs:867`, `desk.rs` `take_reveals`, the moments screen | T1 | T1, T6 (`mail.rs`) | S | M |
| **T5** | Signing day stop opens the board (who signs, letters as they come, who is out, a call each); "Finish the day" names what it skips through the confirm | `world/folk/handoff.rs:280`, signing day screen | A1, T1 | A1, T1 | S | M |
| **T6** | One digest per desk and week; unread badge counts what needs you; measured again on a full world. **Built 2026-12-03** (`world/desk.rs`, `Desk::fold`; `world/scouting/letters.rs`; `world/ground/standing.rs`, `post_routine`, `post_call_about`; `lane_core/desk.rs`, `quiet`; `nav.js`): scout trips and moves on your ground come as one digest a desk and week, a scout's find and a man's call about kids keep a letter (one a man a day), the badge counts what needs you and the unread rest is quiet beside it; measured on a small world with `inbox_check` (LSU, 9 Feb to 6 Sep: 1,552 letters to 885, median week 49 to 27, busiest 178 to 63, most kept unread 415 to 214); the full world not measured yet (`inbox.md`) | `world/scouting/letters.rs:198`, inbox screen | T1 | T4 | S | M |
| **TR-T7** | Trace only: why Leads and people on your ground only grow (keyed to you or the program), together with Y1's cause. Writes a note, no code | read-only; one full-world run (ask the cost first, or reuse the seed 402 saves) | none | none | O | S |
| **Y1** | When a job ends the desk closes with it (leads, recruiting mail, Ground and Capital pages stay with the program); out-of-work recap leads with your own story | Ground, Capital, leads, mail filing; `ground.md` `seed` | TR-T7 | T4, T6 (mail) | O | M |
| **TR-O4** | Trace only: why counts disagree (roster 109 beside "99 of 105"; the 2027 class as 47, 36, 29). Writes a note | read-only, one world | none | none | O | S |
| **O4** | One function per kind of count, every count says what it counts | from the trace | TR-O4 | whatever the trace names | S | M |
| **O1-engine** | One date-to-text helper in the engine, 19 Rust functions go through it | `calendar/` and the 19 formatters | none | O5 (text) | S | M |
| **O1-screens** | One date helper in the screens, 29 helpers and 47 inline calls move; CI check on `toLocale...String`; Ground report "Invalid Date"; Load list shows an out-of-work save in the game's date form (Y3) | 29 files in `app/ui` | O1-engine | K1, K2, K3, K4 (mass moves) | S | M |
| **O2** | One answer to "which season is this"; the 27 places move; Game day for a coach hired today reads the calendar (H2's last part) | 22 files in `app/ui`, the engine's season getter | none | O1-screens | S | M |
| **O3** | Label the big number where it stands ("89 among seniors") with a hover | `app.js:149` `lvlParts`, `core.js:1882` | none | N2 | S | S |
| **O5** | One text-joining helper that knows names; the 91 helpers move; the 411 `to_lowercase()` checked one by one. **Built 2026-12-09** (`text.rs`, `upper_first`, `lower_first`, `lower`, `line`; `tests/text_case.rs`; how it works in `docs/reference/how-it-works/text.md`) | Rust text across the engine | none | any Rust lane that writes text (T4, T5, T6, O1-engine) | S | L |
| **V1** | One ranking helper with a fixed tie-break for the Data section; find every other ranking out of a hash map; test that draws every screen twice from one save | `lane_data/coaches.rs:97`, the Data lanes, one world-building test (add it to a heavy shard) | none | none | S | S |
| **H1** | World step on the table part, fits its box, plain world names, "Recommended" first, seed and build on a detail line. **Built 2026-12-03** (`app/ui/pregame.js`, `worldName`, `onlineInfo`, `recommended`; how it works in `docs/game.md`, "The World step's table fits its box") | `pregame.js` World step | K3 | K3 | S | S |
| **H2** | Home shows the first week as a path; the notes meant for us leave setup (`pregame.js:790, 804`), CI check on "proposed, not confirmed" in the screens. **Built 2026-12-03** (`lane_core/first_week.rs`, `app/ui/screens/firstweek.js`, `.github/scripts/no_dev_notes.py`; how it works in `docs/reference/how-it-works/help.md`, "Your first week on Home"); Game day's part was O2's | Home screen, `pregame.js` | N1, T1, O2 | N1 | S | M |

Folded in, no lane of their own: Y2 (closes with T1 and T3, checked on a world run), Y3 (a row in O1-screens), N4 (with N3), the toast and save-toast small bugs (with K5), "Invalid Date" (with O1-screens). The other small bugs (the "Your first spring" text in September, the press conference mail 12 hours before kickoff, "Returned 0 yards by #0", "about 0 weeks", hats reading "HOWA", hover text shown as content on the portal desk) each get fixed at their cause; they are a few lines each, so one lane may carry them as the one allowed exception to one item per thread. Not in the numbered list because their causes are not named here: the lane's brief names each one from the report.

## Order (what has to come before what)

- T1 → T2, T3, T4, T6, T5, H2.
- A1 → T5, K5.
- N1 → N5, N3, H2.
- K3 → H1. K2 before N3 and N2 if wanted.
- O1-engine → O1-screens.
- TR-T7 → Y1. TR-O4 → O4.
- O2 → H2.

## Waves

A wave is a set that touches different lines, so it can run together. Rolling is better than strict waves: start the next lane the hour a slot frees, as long as its "Needs" is merged and its "Don't run with" is not running. Time per wave is its biggest lane (measured past lanes: big Opus lanes 7 to 8 h, small ones 3 to 5 h, then the Mac build; an estimate).

Wave size: 4 code lanes, two on Rust and two on screens. More than that and the `app.js`, `ui/showtime/` and clock-file collisions start, and every lane still has to pass CI. (Cain's calm mode of 2026-11-20 was two lanes; this plan asks for four because the pairs below share no files.)

| Wave | Lanes | Why they fit together |
|---|---|---|
| 1 | **T1**, **V1**, **N1**, **K6** (+ the two trace lanes, read-only) | T1 is clock and desk, V1 is the Data lanes; N1 is the nav table, K6 is colours and CI. No shared files. |
| 2 | **T2**, **A1**, **N2**, **N5** | T2 clock side, A1 command layer and `api()`; N2 player page, N5 the nav table once N1 is merged. A1 is the only one on `app.js` `api()`. |
| 3 | **T3**, **O2**, **N3 + N4**, **K1** | T3 clock and holiday dialog; O2 season getter; N3 hosts; K1 selects (the first screen mass move). |
| 4 | **T4**, **O1-engine**, **K2**, **O4** | T4 mail and moments; O1-engine the Rust date formatters; K2 the second mass move, after K1 merges; O4 from its trace. |
| 5 | **T6**, **Y1**, **K3**, **O3** | T6 and Y1 both touch mail, so they are the one pair to watch: if they clash, Y1 goes a wave later. K3 the third mass move. |
| 6 | **T5**, **O5**, **K4**, **H1** | O5 last of the Rust text lanes, once T4, T5, T6 and O1-engine are in; K4 the fourth mass move; H1 needs K3. |
| 7 | **O1-screens**, **K5**, **H2**, the small-bug lane | O1-screens the last mass move; K5 after A1 and N1; H2 after everything it reads. |

Mass moves (K1 to K4, O1-screens, O5) run one at a time. That is the main limit on speed: it is why the screens side is four to five waves long.

## Wave 1, My pick

T1, V1, N1, K6. T1 is the keystone (Continue, Holiday, the pinned row, the inbox and Home all read it, so five later lanes wait on it). N1 is the sidebar, Cain's first complaint. V1 and K6 are small, touch nothing else, and fill the slots at once. The two trace lanes cost one world run each and no code: start them too only if Cain says yes to the run.

## Status and start order (2026-12-02)

Merged (14 of 28): N1 #696, N2 #700, N3+N4 #710, N5 #711, K1 #702, K6 #695, A1 #708, T1 #697, V1 #699, O1-engine #701, O2 #707, O3 #715, O4 #704, Y1 #706 and #714. Not started: the 14 below. Brief for each = its row in the lane table above + its item's pick in `sanity-check-seed402.md` ("Cain's answers", groups 1 to 8) + its cause in "Causes". Each brief adds: read `docs/reference/how-it-works/sidebar.md` and the merged lane's PR for the model it follows.

Running beside them: speed lanes SP1 to SP7 (`speed-8gb-plan.md`) and hands-on J1, J4, J5, J6, J11, J14 mock-up (`sanity-check-seed402-hands-on-plan.md`).

**Start now (no collision):**

| Lane | Why it is clear | Keep out of |
|---|---|---|
| K2 | Screens and Showtime only; K1 and K6 merged | tables, empty states (K3, K4); `people.js` and the talk page lines J5 and J1 edit |
| K5 | `app.js` `render` and `api()` error path; A1 and N1 merged, no running lane edits `app.js` | the confirm dialog A1 owns |
| O1-screens | Date helper in the screens (engine half merged); different lines from K2 | `people.js`, the talk page (J5, J1) |
| T5 | `folk/handoff.rs:280` and the signing day screen; T1 and A1 merged | `clock.rs` beyond adding its open-decisions item; `handoff.rs` `one_on_one` (J12 later) |
| Small-bug lane (four of six) | "Returned 0 yards by #0", "about 0 weeks", hats reading "HOWA", "Your first spring" in September | the press conference mail (waits for T4) and the portal desk hover text (waits for J1 and J11) |

**Wait:**

| Lane | Waits on |
|---|---|
| T2 | SP3 (Lean Continue) merged: both change what Continue does and how it is measured |
| T3 | T2 (same clock functions) and SP1 (#721, holiday command) merged |
| T4 | SP3 (`lane_core/mail.rs`) merged. Then J2, J10 and J13 follow T4 and T6, as the hands-on plan says |
| T6 | T4 (both edit mail and the inbox badge) |
| K3 | K2 merged |
| K4 | K3 merged |
| H1 | K3 merged |
| H2 | SP2 (#727, Home linker) merged; and it runs before J14's build (both edit Home) |
| O5 | Last: every Rust lane that writes text (SP3 to SP7, T2 to T6, J lanes) merged; it touches the 411 `to_lowercase()` calls across the engine |
| Small-bug lane, last two | T4 (press conference mail); J1 and J11 (portal desk). **Built 2026-12-03:** the postgame memo is filed at the final whistle (`letters.rs`, `filed_at`); the portal desk's "Against every player's read at his level" went with J1's rewrite of the column on `stay_seen` (the read's levelling and limit are never heard), pinned by `tests::stay_seen` |
