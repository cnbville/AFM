# Game sanity check, seed 402 (2026-12-01)

**All findings in one place:** `sanity-check-seed402-all-findings.md` gathers this page, the full-size pass, the two traces and the run's notes, each item once and marked logged, counted, traced or impression. Start there; this page keeps the code pointer for every item.

A triple-A sanity check of the game around the football, not of the football: the sidebar, screens that feel off, old controls, empty and error states, big actions without confirmation, decisions without feedback, time that doesn't stop for you, inbox noise, one concept on several scales, save and load, the first hour. Cain asked for the shared cause of each gap in the code and every occurrence, proven by search. Report only: nothing here is built. Cain's answers of 2026-12-01 are at the end of this page ("Cain's answers"). Nothing goes on an update list without Cain's yes to that item and that list.

Code read at main `ba7d246`. The report with screenshots: https://claude.ai/artifact/AAdwBYDVJM2NxAJwJmjWVL. Screenshots, the running notes and the full occurrence lists are in the project folder at `afm/sanity-check-402/` (`findings.md`, `lists/`, `screenshots/`).

## How it was run

- World: seed 402, 3 years of history, 5% size (`AFM_WORLD_LOG=off afm_world 402 3 <folder> 0.05`). All 136 FBS programs and the NFL are there; high schools are thinned. A full build was lost to a machine restart, so list sizes, inbox volume and screen speed need a second look on a full world.
- Career: Louisville, head coach, hired 9 Feb 2026. Screens served by `afm_play` in a browser at 1440 by 900, driven with Playwright. The Mac app's own shell was not checked, nor the NFL and high school seats, live talks with a key, or a live draft. A full-size world was measured afterwards on Cain's iMac: "The full-size pass on the iMac" below.
- Continue by hand on sample days (day one, 20 Aug, game day 5 Sep, 1 and 2 Dec). Holiday for the rest, every early return logged. One game played live.
- All 62 sidebar screens visited (text and screenshot kept) on day one, 20 Aug 2026, 6 Sep 2026 before and after a save and reload, and after three seasons.

## Causes, most important first

Each row: the cause, where it lives, how many occurrences and the search that counts them, the fix at the source. Impact in brackets.

### 1. Navigation has no single owner

- **N1 The sidebar (high).** 62 entries in 8 sections for a college head coach, 2,456 px tall in a 761 px window; Squad is entry 18. `app/ui/app.js:340` `NAV` holds 18 base entries; each lane adds its own while its script loads: 63 `navAdd(` calls in 37 files and 4 `NAV_SECS.splice` calls (`capital.js:14`, `data.js:17`, `frontoffice.js:9`, `scouting.js:86`). Search: `grep -n -o "navAdd({[^}]*})" app/ui/*.js app/ui/screens/*.js`. Fix: one sidebar table in one file (sections, order, seats), no `navAdd`, a test that fails on a screen missing from the table.
- **N2 The player page's 18 tabs (high).** 6 base tabs at `screens/core.js:1955` plus 12 `PLAYER_TABS.push` calls in 10 files. Fix: one tab table with groups.
- **N3 Fusing by wrapping (medium).** `screens/hosts.js` `hostTabs` wraps old pages (9 hosts), each keeps its own title and tabs, so two tab rows show ("Profile" twice on Your career; Standings twice). Capital's five pages are in the sidebar and again as a row inside each page. Fix: the host owns the one tab row; a wrapped page hands its tabs up as a second level.
- **N4 The crumb after a redirect (low).** Draft outlook reads "The hunt › Squad · Draft"; a meeting's title doubles.
- **N5 Out of work, every seat's entries show (high).** After a firing the sidebar had 53 entries and 28 were dead (12 throw an error toast, 16 open a blank page): the old school's Ground and Capital, the NFL's Draft board, Pre-draft, Draft room and Pro scouting, Standings twice. Cause: `app/ui/app.js:380` shows an entry when `!n.seats || !seat || n.seats.includes(seat)`; with no job `seat` is null, so all 33 seat-limited `navAdd` entries pass. Fix: "out of work" is a seat of its own in the one sidebar table.

### 2. Screens don't take their parts from Showtime

Showtime has 67 component classes; `app/ui` defines 107 class families of its own in 68 style files (about 9,850 rules). `.st-tabs`, `.st-table` and `.st-card` are used 0 times; 509 of 944 `<button>` tags don't use `st-btn`.

- **K1 Native dropdowns (high).** 162 `<select>`: 157 in `app/ui` (37 files), 5 in `reader/ui`; 25 class names, 52 with none, 51 style rules. Showtime has no menu. Search: `grep -n -o "<select[^>]*>" -r app/ui reader/ui --include=*.js`. Per screen: NIL 102 to 109, Play designer 17, Scouting 17, The meeting 11, Player analytics 11. Fix: one Showtime menu and helper, replace all, a CI check against new `<select`.
- **K2 Tab rows and switches (medium).** 161 uses under 27 class names (`seg` 70, `fm-seg` 22, `tabsline` 16, ...). Fix: one tabs part and one switch part.
- **K3 Wide tables (medium).** 144 tables in 31 files; the shared `.tbl` (`app.css:160`, 29 uses) scrolls sideways and pins no name column; 16 style rules re-declare the table look. NIL is 1,951 px wide at 1440. Fix: one table part with a pinned first column and a column picker.
- **K4 Empty states (medium).** 425 hand-written empty lines in 58 files, 22 class names. Fix: one part with three slots (what this is, when it fills, a button to the place that fills it).
- **K5 Loading and errors (medium).** No loading state (`app.js:694 render` draws when the data is back); an error is a toast and the old screen stays (`app.js:733`). A failed autosave is a small red line with no reason.
- **K6 Colour names that don't exist (low).** `--bg`, `--amber`, `--fg1`, `--muted`, `--sl-panel` and `--surface` are used (12 places, 8 style files) and never defined; `gameday.css:219` is why the signs in "The stands" are white on white. Fix: a CI check that every `var(--name)` in the screens is a Showtime token or defined in its file.

### 3. Time, and what needs you

- **T1 Four lists of "needs you" (high).** Waiting meetings (`world/folk/scene.rs`, the only one Continue reads, `world/clock.rs:1240`), mails with an answer-by day (`afm-game/src/lane_core/desk.rs:97`, the clock can't see it), your calendar deadlines (`status.next`), stories you decide (`status.stories_need`). Fix: one open-decisions list in the engine (what, by when, what happens if you don't), read by Continue, Holiday, the pinned row, the inbox filter and Home.
- **T2 Continue stops six times a day by rule (high).** `world/sections.rs:240 next_stop`. Five presses for Tue 1 Dec, three with nothing. Fix: a gear that runs to the next thing that is yours or the next game.
- **T3 Holiday (high).** It comes back for any "huge" calendar event that isn't another level's regular-season game (`world/clock.rs:1277 huge_for`): a college coach's holiday returned after 0 or 1 day with an empty reason 14 times between 2 Dec 2026 and 14 Feb 2027 and 38 times in the run, on conference title day, the playoff rounds, the NFL playoff weekends, the Super Bowl and the NFL draft. It ran past the NIL pay day with 22 players unset in 2026 and 40 in 2027.
- **T4 Moments (medium).** One full-screen moment per commit and per miss, no grouping (`afm-game/src/lane_core/mail.rs:682, 1189, 1223, 1602, 1899`, `world/front_office/market.rs:867`, `lane_core/desk.rs:638 take_reveals`): "1 of 75" after a holiday.
- **T5 Big days with nothing to do (medium).** Signing day is a live stop with no action. "Finish the day" after a game skips the 11 PM press conference: the office reads a statement and each beat writer's trust drops (`world/folk/handoff.rs:280`), and nothing on screen says so.
- **T6 Inbox volume (medium).** Unread 80, 147, 246, 307 from August to January on the small world; one mail per assistant per trip (`world/scouting/letters.rs:198`), daily clips.
- **T7 Lists that only grow (medium).** Leads 153 to 2,905 in seven months; people on your ground 132 to 1,300. Cause not traced.

### 4. One fact, several forms

- **O1 Dates (medium).** 19 date-to-text functions in Rust, 29 date helpers and 47 inline `toLocale...String` calls in the screens; six formats on screen; "Invalid Date" on the Ground report (`groundreport.js:48`).
- **O2 The season a screen opens on (medium).** 27 places in 22 files read a `year` or `season` argument with their own fallback. Home's captains read "in 2025" all through 2026.
- **O3 Rating scales (medium).** Lists draw the staff's read with `range()` (`app.js:111`, 80 calls); the player page's big number is the level standing (`app.js:149 lvlParts`, one use, `core.js:1882`), unlabelled.
- **O4 Counts that disagree (medium).** Roster 109 beside "99 of 105"; the 2027 class as 47, 36 and 29. Not traced to one cause.
- **O5 Capitals in joined text (low).** 11 lower-case-first helpers, 80 capitalizing helpers, 411 `to_lowercase()` calls; none knows a phrase starts with a name.

### 5. Big actions

- **A1 Confirmation is each button's choice (high).** One helper, `sure()` (`app.js:1127`), 58 calls in 21 files; the game has no table of big commands. Without a confirm: `fo-college.js:1144, 1140, 1160, 1068, 1066, 1067, 1099`; `fo-nfl.js:344, 520, 521, 451, 414, 478, 495, 550`; `finder.js:300, 308, 309`; `scouting.js:920, 929, 953`; `fo-school.js:373`; `evaluate.js:302, 303, 330`; `groundleads.js:329`; `film.js:527`. No undo. Fix: the game marks big commands, refuses them without `confirmed` and returns the consequence; `api()` shows the one dialog.

### 6. Save and load

- **V1 (medium).** 57 of 62 screens identical after save and reload. Coaches (Data) changes: "Talent rank" ranks values out of a hash map, so ties land in a different order each start (`afm-game/src/lane_data/coaches.rs:97`). Fix: one ranking helper with a fixed tie-break.

### 7. The first hour

- **H1 (high).** New career, World step: the table is 1,153 px in a 1,010 px box, so Download is off screen; world names are build talk; no recommended world.
- **H2 (medium).** 62 doors on day one, no first-week path; notes meant for us in setup (`pregame.js:790, 804`); "Your season is over" on Game day for a coach hired today.

### 8. After three seasons

Three seasons took about 25 minutes of holiday on the small world. Louisville went 7-6 in 2026, then slid; fired 8 Oct 2028 at 10-21, out of work to 10 Feb 2029, then the Gallaudet (D3) head job. Six full passes over the sidebar screens: no crash, and the only broken text was "Invalid Date".

- **Y1 The old job follows you (high).** Day one at the new school: Leads "2,834 open" (the old school's), 255 unread mails of which 192 are the old school's recruiting. Out of work, the "Previously" recap leads with the old school's building story. Cause not traced; nothing closes the desk when a job ends.
- **Y2 What you leave alone gets worse quietly (high).** NIL unset on pay day: 22 players in 2026, 40 in 2027, 57 in 2028. No holiday return named the job as its reason before the firing. Same cause as T1 and T3.
- **Y3 Saves (fine).** 208 MB on day one, 241 MB in September 2026, 281 MB in February 2029; save 4 s, load 5 s; the second reload comparison differed only on the Coaches rank (V1). The Load list shows an out-of-work save's day as "2029-02-10" with team and season blank.

## Small bugs

See the report's list: the Ground report's "Invalid Date" and "Your first spring" in September, the press conference mail 12 hours before kickoff, "Returned 0 yards by #0", "about 0 weeks", hats reading "HOWA", toasts that stack, the save toast's file path, hover text shown as content on the portal desk, and the rest.

## What works

Day-one Home, meeting previews and results, the Holiday dialog's per-meeting preview, the live game's call sheet and final card, the Load confirm and the "Previously at" recap, the "Go to" chips from one helper (`core.js:118 gotoFor`).

## The full-size pass on the iMac (2026-12-01, evening)

The cloud run used a 5% world. This pass measured what that could not show. Report only.

- Machine: Cain's iMac (iMac19,2, 6 cores, 8 GB, Fusion Drive, macOS 15.7.9). Code: main `052f9c0`, the game code of `ba7d246`.
- World: a test copy of Cain's own full-size world (seed 321, 30 years, stands on 1 Jan 2026). Louisville, head coach, hired 1 Jan 2026, played to 15 Feb 2027 (401 game days) with the holiday command in weekly steps and Continue by hand on sample days. `AFM_AI_FAKE=1`.
- All 62 sidebar screens opened at six points (day one twice, 20 Aug, 4 Sep, 1 Dec, 6 Jan, 15 Feb): no error toast, no console error, no blank screen. After a load everything checked came back identical.
- The Mac was at its memory limit and swapping, so every time below is partly the machine. The run's notes, timings and 284 screenshots are on the iMac in `~/Library/Application Support/AFM/sanity-check-402/imac-pass/`.

| Measured | Small world (5%) | Full world, 8 GB iMac |
| --- | --- | --- |
| Open a world, then take the job | not timed | 270 s, then 138 s |
| Load a save | 5 s | 460 s, then 34 s for Home |
| Save, save size | 4 s, 208 to 281 MB | 65 s and 26 s, 1.83 to 2.25 GB |
| Memory `afm_play` holds | not measured | 4.9 GB day one, 5.87 GB peak (swap 2.8 GB) |
| Continue at a change of day part | not timed | 8 to 127 s |
| A week on holiday | not timed | 52 s off-season, 127 s in season |
| 4 Sep to 1 Dec on holiday | 2.5 to 6 min a season | 33.6 min |
| Holiday dialog, time to open | not timed | 51.6 s |
| Unread mail, Aug / Sep / Dec / Jan | 80 / 147 / 246 / 307 | 160 / 216 / 248 / 339, 999 by Feb 2027 |
| Most mail in one week | not measured | 1,262 (median week 54) |
| Leads | 153 to 2,905 | 241 to 3,000 by August |
| People on your ground | 132 to 1,300 | 283 to 7,017 (the screen lists 60) |
| Portal in January | not counted | 15,307 (the list shows 400) |

New causes (W), and old ones confirmed:

- **W1 Whole-world steps take minutes (high).** Open, load, save, Continue at a day part, a holiday week, handing over the live game (139 s). The busy texts promise "under a minute" (`app/ui/pregame.js:1286`) and "about 20 seconds" (`app/ui/app.js:958`). Cause not traced: swapping and the game's own work are not separated. Fix: measure on an 8 GB Mac first; then memory diet lane M3 and what the measure names. Traced 2026-12-02 in `speed-8gb-seed321.md`: holiday weeks take as long on a cloud machine as here, so they are the game's own work; the rest is the Mac bringing memory back, since the game holds 4.9 to 6.4 GB and nearly every click and every day reads the whole people list (1.7 to 3.5 GB).
- **W2 Five screens take 5 to 39 s with no loading state (high).** Trends 7 to 39 s, Rivals on your ground 6 to 26 s, Your numbers 5 to 16 s, Coaches (Data) 2 to 9 s, the NIL desk 3 to 12 s, on every visit. Same cause as K5 (`app/ui/app.js:694`); each screen's own cost not traced. Measured in `speed-8gb-seed321.md`: all but Your numbers read 1.8 to 2.1 GB a visit, the whole people list.
- **W3 The Holiday dialog (high).** 51.6 s to open, 3,472 px tall, 52 meetings listed for one week, the button below a scroll. `people_holiday_preview` (`crates/afm-game/src/lane_people.rs:149`) works out each meeting in the span. Traced in `speed-8gb-seed321.md`: 95% of it is the NIL medians, which walk and sort every person again for each meeting (`world/recruiting.rs`, `nil_medians`).
- **W4 One week of coaching moves sends 1,262 mails (high).** 611 "X moves on" and about 500 "New coach at ...". Traced: `crates/afm-engine/src/world/ground/jobs.rs:94` posts one mail for each known person who moves and `:157` one for each new head coach at a school you knew. Fix: T6's digest.
- **W5 Leads hit a hard cap (high). The same cause as the T7 trace (`sanity-check-seed402-t7-trace.md`), now measured at full size.** `crates/afm-engine/src/world/ground/leads.rs:125`, `KEPT = 3000`. Nothing ends a lead by rule; at the cap the oldest settled or dropped lead goes, else the oldest open one, silently (`:273`). Fix: a lead ends when its reason ends (the kid signs, his class leaves, you pass).
- **W6 Lists the screen cannot hold (medium).** People on your ground 7,017 with 60 listed (a faded tie keeps its row, see the T7 trace); the portal list is cut at 400 (`crates/afm-game/src/lane_frontoffice/college.rs:1720`); Glossary 21,072 px, News 15,177 px, Coaches (Data) 12,780 px, Prospects 10,637 px. Fix: K3's table part with a count and a search.
- **W7 Meetings stop Continue one at a time (medium).** 12 on 1 Jan, 14 family calls on 2 Jan, each handed to staff with its own confirm. Day one's inbox says "0 need you" while 4 meetings wait. Same cause as T1.
- **T3 confirmed.** 62 of 111 holiday steps came back early, 47 with no reason, 25 after 0 days.
- **H1 confirmed at the app's window sizes.** The window is 1,280 by 800 when not maximized, 1,024 by 640 at its smallest (`app/src-tauri/tauri.conf.json`); Download is outside the box at both.
- **O2 confirmed.** On a world that starts on 1 Jan every screen reads the old season until December.
- **O4, two more.** Home "Class of 2026: 1 commitment" beside the board's "25 in (24 signed)"; Squad 132 men (limit 105) beside the team meeting's "106 players". Still not traced.
- **K3.** 11 tables wider than the window at 1,440.
- **Small.** The NIL budget reads "-$500 left" on day one; "Invalid Date" on the Ground report at all six points.

Not checked: the Mac app's own window (a screenshot needs the Screen Recording permission), how often autosave runs in play, what happened on NIL pay day.

## Cain's answers (from 2026-12-01)

From the thread "Discuss the 23 sanity check items". Discussion only: nothing here is on an update list, and nothing is built until the whole check (the iMac pass included) is done.

How Cain wants it: the problem explained first, then the fix. On the navigation group he answered "agree, all the fixes are ux/ui i trust you to make the right decision". Read as: he agrees a group is a real problem, and where a fix only changes how the screens look and work, Claude picks it and tells him; a fix that changes how the game plays still goes to him. Picks made under that trust are marked "Claude's pick, Cain's to change".

Where the discussion stands: every group is answered. Groups 2 and 3: "agree, trust you for the fixes" (2026-12-01 18:32 UTC). Groups 4 to 8, the small bugs and the two picks that touch rules he set (T2, T3): "agree on all" (2026-12-01 19:52 UTC), his answer to the message that put T2 and T3 to him by name and laid out the rest of the problems. Still open: T7 and O4 have no pick because their cause is not traced, and the iMac pass may add items.

Nothing here is on an update list. Passing any of it to a build thread is the coordinator's, with Cain's message attached, once the whole check is done.

Two of group 3's findings touch rules Cain set himself. He was told so before he answered, and the two picks (T2, T3 below) were put to him in the thread by name; he agreed to both on 2026-12-01 ("agree on all"):
- T2: Continue stopping at every section, six times a day, is Cain's decision of 2026-10-30 (`docs/design/day-sections.md`, topic 1: he wanted an answer to an NIL offer the same day, not a day later).
- T3: holiday mode stopping for every huge moment is the agreed rule in `docs/design/calendar.md` ("It always stops for the huge moments, like the draft"). The empty reason line is a plain bug either way.

### 1. Navigation: agreed as a problem (2026-12-01)

Claude's picks, Cain's to change:

- **N1.** One sidebar table in one file (sections, order, seats), no `navAdd`, a test that fails on a screen missing from the table. The sidebar opens short: the daily screens on top, the section you are in open, every other section closed, and a search that jumps to any screen. Which screens count as daily is set when the lane is briefed.
- **N2.** One player tab table with groups: about five on the top row, each with its own sub-tabs. Built 2026-12-01 (thread "Group the player page tabs"): `PLAYER_TAB_GROUPS` in `screens/core.js` holds every tab; the 11 tabs the lanes slid in after a named one now only draw (`playerTab(name, {show, draw})`) and a test fails on a tab missing from the table. The groups (Claude's pick, Cain's to change): Profile (Overview, Shape, Attributes, Body and testing, Tendencies), Reports (Reports, Scouting, At our place), Development (your own players, with its own four parts), Stats (Stats, Data, Trends, Passing), Career (Career, Contract, School, Recruiting, Story), Personal (People, History with you, Notes): six on the top row for your own player, five for anyone else's. A group's tabs are pills under the row, as the Development tab's own were, and a group opens on the tab you last had open in it.
- **N3.** The host owns the one tab row; a wrapped page hands its tabs up as a second level.
- **N4.** Fixed with N3 (the crumb after a redirect, the meeting's doubled title).
- **N5.** "Out of work" is a seat of its own in the sidebar table with a short list (Home, the inbox, the jobs open to you, Your career, the calendar, save and load). The exact list is set when the lane is briefed. Built 2026-12-01 (thread "Give out of work its own sidebar"): out of work is the seat "out" (`seatKind`) and sees only the rows marked `out: true`; the same cause (a missing seat read as every seat) was also in the tabs over a page (`hosts.js`, `hostParts`) and Capital's tab row (`capTabs`, since removed by lane N3), and the Data pages opened on college for any coach out of work (`seatLevel`). Claude's picks, Cain's to change: the list is Job market (out of work your Home is the job market, so its line says so), Inbox, This week, Calendar and My players on top, News, Standings, Your career and the Handbook, and the league's 13 Data pages; how it works in `docs/reference/how-it-works/sidebar.md`.

### 2. Screens and Showtime: agreed as a problem (2026-12-01)

Claude's picks, Cain's to change. The rule behind all six: a screen takes its parts from Showtime, and a part Showtime lacks is added to Showtime first.

- **K1.** One Showtime menu and a helper, all 162 `<select>` replaced (the reader's 5 too), a CI check against a new `<select`. Built 2026-12-01 (thread "Replace the old dropdowns everywhere"): `<st-menu>` and `stMenu()` in `ui/showtime/showtime.js`, the game and the Reader keeping exact copies; all 162 in 38 files moved, with their screens' own select rules. Claude's picks, Cain's to change: the menu works as a `<select>` does for the screens' code (`.value`, `change`), so no handler changed its logic; it opens with a search box past 12 choices; 32px by default (the small button's height), `small` 26px, `large` 40px, `quiet`; a screen with its own look (Press Box, Ground, the game plan, the new-career pages) dresses it with its own tokens. The check (`.github/scripts/no_select.py`) also fails on an `<option>` outside a `<datalist>`, a rule or selector for the select tag, a hand-written `<st-menu>` and a copy of Showtime's script or styles that differs; run on main it names all 162.
- **K2.** One tabs part and one switch part in Showtime; the 161 uses under 27 names move to them. Built 2026-12-02 (thread "Unify tabs and switches"): `stTabs()`, `stSwitch()` and `stToggle()` in `ui/showtime/showtime.js` with their styles in `showtime.css`, the game and the Reader keeping exact copies; every row of tabs and every switch moved in 70 files of the game and 5 of the Reader, with their screens' own rules (`seg`, `fm-seg`, `tabsline` and 34 more names retired). Claude's picks, Cain's to change: tabs are words on a hairline with the pick underlined, the look agreed in section 10 ("Tabs are underlined, filters are segmented with hairline borders"), the mark in the subject's accent or the page's gold; a second row is pills (`sub`), and a host lifts a page's own row into its bar as that second row; a switch is hairline segments with the pick on a fill, `small` for tables and toolbars, `block` for the full width, `stack` for long choices one a line, `mine` for your own call in gold; a third part, the toggle (a knob), for the old switches that were one thing on or off (an On and Off pair, a lone pressed button); a screen sets only a part's colours and its place, and the film room's bar and the meeting room keep the dark theme's colours; chips stay for filters you can stack; the arrow keys move along a row. The check (`.github/scripts/tabs_switches.py`) fails on a tab's role or `aria-selected` written by hand, a retired name in markup, a class list call, a selector or a style rule, and a screen's rule that dresses a part beyond its colours and its place; run on main it names 380.
- **K3.** One table part with a pinned name column and a column picker; the 144 tables move to it. Built 2026-12-03 (thread "Unify the tables"): `stTable()` in `ui/showtime/showtime.js` with its styles in `showtime.css` (the game and the Reader keeping exact copies), a pinned name column, a column picker (from 8 columns, kept in the browser), a count and a search (past 15 rows); every table moved, 151 in 34 files (the game's 144 and the Reader's 7), with app.css's `.tbl` and the screens' own table rules (`tbl` and 30 more names) gone. Claude's picks, Cain's to change: the rank and the name both stay put on ranked tables (leaders, analytics, power, the scouting boards, the stories' leaders), and after a follow-up (#766, 36 more tables) game lists keep the date and the opponent, play lists the quarter and the clock and logs of people the date and the name (the visits tables can't: their recruit is the fourth column, past the part's three pins); the count says "400 of 15,307" where the game cuts a list (the portal, the analytics); word tables (the evaluation pages, the schedule, the find room) sit left and wrap; the leaders keep their own Columns menu, which asks the game for stats it keeps, and the find room its own views, search and pager, so the part's picker and search stay off there; the Press Box pages' tables are flat (no zebra) in their own colours; sizes are the game's dense defaults except the rooms with their own look (the letters, the scoreboards, the depth cards, the start screens, the find room, the schedule, the front office). The check (`.github/scripts/one_table.py`) fails on a table's tags or a script that makes them, a hand-written `<st-table>`, a retired name in markup, a class list call, a selector or a style rule, and a screen's rule that dresses the table beyond its colours and its place.
- **K4.** One empty-state part with three slots (what this is, when it fills, a button to the place that fills it); the 425 hand-written lines move to it. Built 2026-12-03 (thread "Build sanity-check item K4"): `stEmpty()` and `.st-none` in `ui/showtime/` (copies kept in the game and the Reader), 413 lines in 58 files moved by script (two by hand, four in the Reader), the old class names and their rules gone, `one_empty.py` in CI. Claude's picks, Cain's to change (proposed, not confirmed): the part is a bold "what" line, a quieter "when" line and an optional button, no box or icon; a second sentence in an old line became the "when" slot; a line with no certain place to send you has no button, and nothing was invented for the slots; an error shown in place of a list moved to the same part; `empty` stays as a state on a slot with nobody in it (a depth-chart spot).
- **K5.** A loading state on every screen change. A screen that fails shows the error in its own place with the reason and a retry, not a toast over the old screen. A failed autosave says why and what to do.
- **K6.** The six undefined colour names become Showtime tokens, and a CI check that every `var(--name)` in the screens is a Showtime token or defined in its file. Built 2026-12-01 (thread "Fix undefined colour tokens"): the 12 places, the World Reader's 2 (`--sub`, `--faint`), and 16 more of the same cause one level down, a name another screen sets on its own root, used where that root isn't (Capital's tabs on four of its six screens, the CFL screen, the cap panel's "Over the cap", `.dim` outside the Press Box screens, the live game's sideline word card, the note line the game plan and the new-career pages borrow from Ground). Claude's picks, Cain's to change: text on an `fg` fill takes `on-fg`; the coverage rows the note calls amber take the screen's own amber (`--sl-bad`); a missed tip and "Over the cap" take `live`; a borrowed name keeps its screen's value and falls back to Showtime elsewhere. The check reads each page's own files (the game, the World Reader, Showtime), not one file: the Press Box names on `.sl` serve 30 screens by design. It can't see where a name is used; that and the class names screens share are in `GAPS.md`.

### 3. Time, and what needs you: agreed as a problem (2026-12-01)

Claude's picks, Cain's to change. T2 and T3 touch rules he set; both were put to him by name and agreed on 2026-12-01.

- **T1.** One open-decisions list in the engine (what, by when, what happens if you don't), read by Continue, Holiday, the pinned row, the inbox filter and Home. The four lists of today feed it or go.
- **T2 (agreed by Cain, 2026-12-01).** Continue keeps stopping at every section, as Cain set it. A second gear beside it runs to the next thing that is yours (an item on the open-decisions list coming due, an answer you are waiting for coming back, a meeting or call at its hour, a live moment, your game) and plays the empty sections through. An empty stop says that nothing needs you and names what comes next.
- **T3 (agreed by Cain, 2026-12-01; it replaces `calendar.md`'s "always stops for the huge moments").** Holiday returns for the huge moments that are yours and no longer for other teams' and other levels' (conference title day and the playoff rounds when you are not in them, the NFL playoffs, the Super Bowl and the NFL draft for a college coach); those go in the return's recap. The holiday dialog lists every huge date inside the span beside the meetings, each with the built "Stop for it" toggle, on for yours and off for the rest. Every return names its reason. No open decision passes silently: the staff member who would do it at an AI program does it and the recap says what he did, or the holiday stops for it, and the dialog shows which before you leave.
- **T4.** What happened while you were away comes as one grouped recap (commits, misses and the rest by kind, each row opening its own page). A full-screen moment is for something that happens at the stop you are standing on.
- **T5.** Signing day's stop opens the board the screens design already decided (`docs/design/screens.md`: "signing day hour by hour", "signing day → the board"): who signs today, the letters as they come in, who is still out, a call on each. "Finish the day" names what it skips and what that costs before it does it (the postgame press conference: the office reads a statement and the beat writers' trust drops), through the big-actions confirm (A1); the press conference is an item on the open-decisions list.
- **T6.** Reports that don't need you come as one digest per desk and week (scouting trips as rows in one mail, as the recruiting desk's digest already does); a find that needs you keeps its own mail. The unread badge counts what needs you, and the rest counts quietly beside it. Measured again on a full world.
- **T7.** No pick: the cause is not traced. Trace it on a full world first, together with Y1 (nothing closes a lead when a job ends). Traced 2026-12-01 from the code in `sanity-check-seed402-t7-trace.md`: the cause, every store it touches and a proposed fix (its part 4, a name nobody worked goes cold, waits for Cain).

### 4. One fact, several forms: agreed as a problem (2026-12-01)

Claude's picks, Cain's to change:

- **O1.** One date-to-text helper in the engine and one in the screens, with one family of formats in the form the first playable's design already uses ("Wed 4 Mar", with the year where the year matters, hours on your local clock). The 19 Rust functions, 29 helpers and 47 inline calls go through them, and a CI check stops a new inline `toLocale...String`. Engine half built 2026-12-01 (thread "Use one date format in the engine"): `calendar/text.rs` is the one helper (how it works in `docs/reference/how-it-works/dates.md`). The count was larger than 19: 45 functions, about 40 month and weekday tables and 11 clocks went through it, `Date::pretty` ("Sat Sep 5, 2026") is gone, five talk lines that showed "2026-03-04" now say "4 March", the world log's "4:00pm ET ET" reads "4 PM ET", and the Ground report's dates are ISO data again (the engine half of its "Invalid Date"). About 45 hand-written dates and hours in lines follow the same form ("pay on 1 July", "4 PM ET"). Claude's picks, Cain's to change: day first everywhere, whole month names in what people say ("4 March") and short ones on rows ("4 Mar"); one hour form, "7 PM" on the hour and "7:30 PM" off it (the day-sections design's form), so a stop reads "5 AM to 7 AM"; "ET" only on a league rule's own hour; each place keeps the year it showed before; the league's term "post-June 1" keeps its name. Screens half built 2026-12-02 (thread "Fix dates on the screens"): `app/ui/dates.js` is the screens' one helper, in the engine's forms (how it works in `docs/reference/how-it-works/dates.md`, "The screens"). 30 screen files moved onto it; every local month table, clock and `toLocaleDateString` is gone, and no screen calls the browser's `Date` for a day of the game. Twelve places that cut the engine's text apart ("Wed 4 Mar 2026" with its weekday or year sliced off) now get the form they show from the game; the Data section's raw "2026-10-04" reads "4 Oct 2026"; hand-written dates read day first ("Requests close 10 December", "since 1 July 2023", "Play on to 1 January"); the waiver wire's "4 p.m." reads "4 PM ET"; a screen handed text where it wants ISO shows the text, never "Invalid Date". A CI check (`.github/scripts/one_date_helper.py`) fails on any date written another way. Not in it: numbers (24 calls use the computer's own number format, 11 "en-US") and the World Reader's ISO dates (`GAPS.md`).
- **O2.** One answer in the game to "which season is this" (the season today belongs to, and the season a screen opens on), read by all 27 places. No screen keeps its own fallback. Built 2026-12-01 (thread "Settle which season a screen shows"; `world/which_season.rs`, `docs/reference/how-it-works/clock.md`, "Which season is this"). The cause: the game had no answer to "which season is this", so each place worked it out itself, and screens that read only filed seasons could not see the season under way (college is filed at the title game, high school at each state's final). Of the 27 places, 23 were season defaults: 22 now read the one answer, and the Ground's week calendar keeps its calendar year, since its weeks run from January to August of one year; 4 read a draft pick's or a row's own year and are not defaults. Every other rule of the same cause moved with them (22 more, found by search): each rule that turned a date into a season (cutovers in January, February, March, June and July in the self-scout, the squad board, the quick filter, the boards, the game plan's words, the calendar, the handbook, the chapters, the stories, the fourth-down reports, the told lines, the deal clauses, a hire's results clauses, the career's first season, the high school install, the schedule's dates, the Ground's dates, the test tool), the team page's leaders, the staff's read of your games and the negotiation's. Home's captains and the leaderboards read the open season. Game day reads the calendar for a coach hired today (H2's last part). Claude's picks, Cain's to change: the schedule opens on the season under way from the day after the Super Bowl (it showed last season until a month before the opener); a page of events opens on its newest year; a deal's season goals, NIL clauses and a hire's results clauses read the season your team's next game belongs to (a hire in August with the season ahead reads this season; it read the next one from August, and in January the season just ended).
- **O3.** The two scales stay as designed (`docs/design/screens.md`: lists show the staff's read as a range, the player page's level rating shows as a number). The big number gets its label where it stands ("89 among seniors") and a line on hover that says what it is and that lists show the read as a range.
  Built 2026-12-02 (thread "Label the big rating number"; how it works in `docs/reference/how-it-works/ratings.md`, "Level ratings"). The cause: the game sent the standing as one finished string, "Senior level 89", built in four places, and each screen labelled it its own way ("Level", "Level rating", nothing); the read card cut the number off its words with a pattern and showed it alone in large type. Now the engine names the group once ("among seniors", "among FBS players"), the game sends the number and its words in one form, and every screen draws it with one helper: the peek, the read card, the hero pill, compare and the squad boards' season card, with a test that fails on a screen that draws it without its words. The hover's first line says where the read puts him and gives the same read as his rating's range ("Lists show the same read as his rating, a range:" and the range). The same cause one level down, fixed with it: the hover counted who rated above him by age where the world groups high schoolers by class, and the seat test's check of the hover never ran. Claude's picks, Cain's to change: "among FBS players" for every college player (FCS and smaller colleges are read on the FBS scale, as the hover says), and "Level rating" as the row's name on the peek and in compare.
- **O4.** Traced 2026-12-01 (`sanity-check-seed402-O4-trace.md`): no screen shares a count function, and the board's "a yes needs a place" rule lives on the screen only, so the staff took commitments past the class. The fix pieces are in the note. The rule for the fix: every count on screen says what it counts (on the roster, counting toward the limit, signed, committed, offered), and each kind of count has one function. Cain said yes to the class places on 2026-12-01 ("agreed": your staff stop taking commitments once the class is full). Built 2026-12-01 (lane O4): one function per kind of count in `world/counts.rs` with its own words, every screen and the game logic reading it, the class's places in the engine (`front_office::college::class_room`) for the board and your staff's commitments, and `crates/afm-game/tests/counts_agree.rs` walking a season to 10 January; how it works in `docs/reference/how-it-works/counts.md`.
- **O5.** One helper that joins text and knows which pieces are names, so a marked name never loses its capital. The 91 helpers move to it and the 411 `to_lowercase()` calls are checked one by one.

### 5. Big actions: agreed as a problem (2026-12-01)

Claude's pick, Cain's to change:

- **A1.** The game marks big commands in one table (cuts, releases, tags, trades, signings, firings, promotions, cancelled visits, pulled offers and the like). A big command without `confirmed` is refused and answers with its consequence (what happens, to whom, what it costs, whether it can be taken back), and `api()` shows the one dialog. A test fails on a command that changes a roster, a staff, a contract or an offer and is not in the table. A move in the world gets no undo, as in real life: the confirm carries the consequence instead. Your own lists (a board's order, a player taken off your list) get an undo on the toast, where nothing happened in the world.

### 6. Save and load: agreed as a problem (2026-12-01)

Claude's picks, Cain's to change:

- **V1.** One ranking helper with a fixed tie-break, used by every ranking in the Data section; a search for every other place that ranks or lists out of a hash map; a test that draws every screen twice from one save and compares.
  Built 2026-12-01 (thread "Fix Data rank ties after reload"; how it works in `docs/reference/how-it-works/records-and-data.md`, "Ranks and ties"). Rows that tie share a rank (1, 2, 2, 4) and list by id: Claude's pick, Cain's to change. The search found the same cause on the recruiting, portal, Concepts and Money pages, the game page and the NFL scouting coverage list, all fixed; and a second save and load bug beside it (the Data pages' kept seasons were not dropped when another world opened), fixed.
- **Y3, the Load list.** An out-of-work save's row shows the day in the game's date form (O1), "Out of work" for the team and the last season coached. The rest of Y3 is fine. Built 2026-12-02 with O1-screens: an out-of-work career's save gets a card with no team, "Out of work", your last job and "Last coached 2028" (`crates/afm-game/src/cards.rs`, `out_of_work`); the Load list, its side panel and the opening page read it, and an older save without one is told by its file's name (`app/ui/pregame.js`, `saveOut`).

### 7. The first hour: agreed as a problem (2026-12-01)

Claude's picks, Cain's to change:

- **H1.** The World step's table takes the table part (K3) and fits its box, so Download is always on screen. Each world gets a plain name (its start year and its years of history), and the newest full world that fits this version of the game is marked "Recommended" and listed first. The seed and the build go to a detail line.
- **H2.** The short sidebar (N1) takes the 62 doors away. Home shows your first week as a path: the first meetings at their hours and the first things that are yours, from the open-decisions list (T1), each with its button. This is not a tutorial: the beginner tutorial (Football 101) is its own update, paused by Cain. The notes meant for us leave the setup screens (`app/ui/pregame.js:790, 804`), with a CI check against "proposed, not confirmed" in the screens. Game day reads the calendar for a coach hired today (his first game and its date) in place of "Your season is over", the same cause as O2.

### 8. After three seasons: agreed as a problem (2026-12-01)

Claude's picks, Cain's to change:

- **Y1.** When a job ends, the desk closes with it: the program's leads, its recruiting mail (filed under the old job and out of the unread count) and its Ground and Capital pages stay with the program. What is yours comes with you, as Ground already does for people (a new job drops the old program's memories and keeps your own, `docs/reference/how-it-works/ground.md`, `seed`). Out of work, the recap leads with your own story (how it ended, your record, the jobs open to you). The cause is not traced: first find what each list is keyed to (you or the program), together with T7.
- **Y2.** The same cause and the same fix as T1 and T3, the open-decisions list. A deadline that is yours stops Continue on its day, shows on the pinned row and on Home with what it costs to leave it, and never passes silently on Holiday.

### The small bugs

No discussion needed: each one in the report's list is fixed at its cause.
