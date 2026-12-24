# The Handbook and help: how it works today
The "?" read from the sidebar's table, and 13 new pages, over main 97dc9cf on 2026-12-24, before it merged.
 Checked against main at e581227 (with update 3 lanes 1, 6, 7, 9 and 16) on 2026-11-01.
 The minor bugs hotfix batch 6 (minor bugs 185-240, the tutorial catalogue's B items) checked over main 1a99583 on 2026-11-03.
 Your first week on Home (sanity check seed 402, H2) checked over main b831498 on 2026-12-03, before it merged.
The Handbook explains the game's systems in its own pages, with live examples from your save. The Help setting decides how much the game guides you: the guided first week, the first-time notes and the warnings.

## Quick answers
- How many Handbook pages are there? 32. Most are in `app/ui/screens/handbook-pages.js`; Home (`screens/hero.js`), New teams (`groundzero.js`), The hunt (`hunt.js`) and the two talk pages (`talk.js`) add their own with `hbAdd`. 14 of them have a live example from your save (`PAGES`, `crates/afm-game/src/lane_handbook.rs`), and The hunt too.
- Which level comes first on a page? Yours: high school, college or the NFL; another league's club reads the NFL first (`lane_handbook.rs`, `order`).
- Do the live examples show true ratings? No. Every player number is your staff's read, a range (`lane_handbook.rs`, `by_read`, `read_of`, through `reads::overall` and `reads::attributes`). The body page's strips use the level's starters' true forties, but only as an anonymous spread with no names (`lane_handbook.rs`, `field`).
- What does the "?" in a screen's header do? Opens that screen's page in the side panel, under a host the tab you're on (`app/ui/screens/handbook.js`, `hb8Q`; `hosts.js`, `hostShown`). The page is the `help` of the screen's row in `app/ui/nav.js` (one a seat where it differs, such as `capboard`); `hbScreen` only adds what the screen itself shows, marked with numbers.
- Which screens have no "?"? The rows with `help: false`: the Handbook itself, setup, load, settings, search, logos, faces and the studio. A line or a tab always has a page, and the test `nav_table::every_screen_opens_a_handbook_page` fails on a row with none, on a page that doesn't exist and on two pages under one id. Before 2026-12-24 the map was apart from the table and a screen it didn't name opened the calendar page.
- What are the Help levels? Full, Hints only, Off; Full is the default (`crates/afm-engine/src/world/help.rs`, `Level`).
- What does each level do? Full: the guided week, first-time notes and warnings. Hints only: notes and warnings, no guided week. Off: none of the three (`lane_handbook.rs`, `week_mail`, `first_notes`, `warnings_on`). The warnings are lane 6's lineup notes, which check `warnings_on` before writing (`lane_core/mail.rs`, `lineup_mail`).
- Where is Help set? On setup's last step and in Settings, Help (`handbook.js`, the `setupPage` and `screens.settings` wrappers; command `l8_help_set`).
- What does setup offer? Full on the first career on this computer, Hints only after that (`handbook.js`, the `startArgs` wrapper, `prefs.careers`).
- When does a guided week start? On the first day at a new team, if Help is Full (`lane_handbook.rs`, `after_days`). Turning Full on in Settings within six days of starting a job starts one from that day (`set_level`).
- Who sends the week's memos? Your No. 2: the coordinator with the higher reputation; the head coach if you're an assistant; at high school the coordinator who's been there longest; else a club's chief of staff (`lane_handbook.rs`, `number_two`).
- How many tasks? Six, one a day: depth chart, game plan, training week (your roster at another league's club), then three for your level (`lane_handbook.rs`, `plan`, `TASKS`).
- How does a task tick? A look task when you open its screen (`l8_seen`); a do task when its command succeeds (`set_depth` or `dp_depth_set`, `plans_set` or `dp_rules_set`, `practice_week` or `practice_template`), or by "Mark done" (`lane_handbook.rs`, `after_call`, `tick`).
- What does Home show in my first week? A path of your first seven days at the job, at any Help level: the week's meetings at their hours, what waits on your call and, with Help on Full, the day's task from your No. 2 (`lane_core/first_week.rs`, `path`). See "Your first week on Home" below.
- When does the Getting started card show? After the first week, while Help is Full and a task is still open; during the week the path shows the tasks on their days. It goes when all six tasks are done, or Help is no longer Full (`lane_handbook.rs`, `started`; `app/ui/screens/handbook.js`, the `screens.home` wrapper).
- Which moments get a first-time note? College: early signing, signing day, the portal window, selection day, the declare deadline. NFL: the combine, the draft, the trade deadline, the playoffs. High school: early signing, the state playoffs (`lane_handbook.rs`, `moments`).
- Can a first-time note come twice? No. Each moment's key is kept in the save once sent (`world/help.rs`, `Help::firsts`).

## The save
- `Career::help` holds the level, your current team, jobs counted, the day you started there, the week and its tasks, the moments already noted, and pages read (`world/help.rs`, `Help`; `world/seat.rs`, `Career`). Old saves load with Full and no week (`#[serde(default)]`).

## The pages
- Each page has a group, a title, a lede, four "how it works" points, a line per level, where it shows up in the game (screen links) and related pages (`handbook-pages.js`, `HB.pages`).
- The command `l8_page` returns the live example, your level's order, who on your staff explains it, the page's dates in the next 31 days ("soon") and the pages with a date near ("due"); it marks the page read unless it's the side panel (`lane_handbook.rs`, `page`, `year_marks`).
- Live examples per page: the best player's read at his spot and two others (ratings); the fastest player's forty read, the same at 15 lb more, and the level's spread (body); your range against the next opponent's best (scouting); potential words (development); the strongest habit (tendencies); a player's links; your class or your offers (recruiting); portal entries (portal); the draft class read (draft); the biggest cap hit and room (contracts); the game plan's choices (gameplan); the training week (training); moods (people); the next dates (calendar) (`lane_handbook.rs`, `live_*`).
- A later lane adds a page with `hbAdd`, names it as `help` on its screen's row in `nav.js`; an arm in `live` gives it an example (`handbook-pages.js` header; `lane_handbook.rs`, `live`).

## The guided week
- The memos are dated on each task's day at 7:05, from your No. 2, with the task, why now and two links: the screen and its Handbook page. A done task's memo isn't sent (`lane_handbook.rs`, `week_mail`).
- The level's three tasks: high school two-way players, practice limits and Friday night; college the recruiting board, the contact calendar and the portal; the NFL the 53-man cut, the cap and the practice squad; another league the schedule, the league and the CFL's ratio or (elsewhere) the staff (`lane_handbook.rs`, `plan`; minor bug 225, B41). The Handbook's "Player page" links open your quarterback your staff rates highest at the named tab (`page`'s `player`; minor bug 237, B53).
- The asks use your save: starters back, your state's contact and practice rules, the next game, your class count, the recruiting period, the portal window, the cutdown date, your cap room, the practice squad's size (`lane_handbook.rs`, `task_text`).

## Your first week on Home
- When does it show? From the first day of the job you hold until its eighth day, at every Help level and every seat (`lane_core/first_week.rs`, `first_day`, `DAYS`). The first day is the day your people side changed hands (`folk.mine.since`), else the day the market gave you the job, else your career's first day. Seven days, at any Help level: proposed, not confirmed (Claude's pick under Cain's proxy, 2026-12-03).
- Why it exists: day one at a new job showed the hero, a "Needs you" panel that lists a meeting only from its day, and the guided week only with Help on Full, which setup offers only on your first career on a computer. A coach on his second career saw no first week at all (the seed 402 sanity check, H2).
- What is on it: every meeting of the week at your team and your own, on its day at its hour, read with the open-decisions list's own rule (`world/decisions.rs`, `is_meeting`; `first_week.rs`, `meetings`, `meeting_row`); everything else on the open-decisions list under today, with its own row (`decision_row`, `lane_core/needs.rs`, `row`); and with Help on Full your No. 2's task for each day (`lane_handbook.rs`, `path_tasks`). In a job taken in the winter rush (`rushing`), the four tasks the takeover's meetings tick (keep or let go, the first team meeting, who might leave, the signees) are those meetings on the path, so they aren't listed twice (`MET`). Open decisions under today and the tasks on their days: proposed, not confirmed (Claude's picks under Cain's proxy).
- How a meeting row reads: its hour, or "First thing" for a meeting set with none, which waits for you from your first section of its day (`at_text`; `world/folk/scene.rs`, `rings`); then held, handed on (to whom, or not held and why), waiting now (its hour has come: Continue waits for it), open today, or still ahead; its button is "Hold it", "Open it", "Rule on it" (a call to rule on), "On the calendar" or "How it went", all opening the meeting's page (`meeting_row`). A decision's button says where it goes: "Read it", "Open it", "The story", "The NIL desk" (`decision_row`).
- How it ticks: nothing is stored. Each row comes from the store that owns it on every read: a meeting once held or handed on, a task once it ticks or by "mark done", a decision once its store closes it (`path`). The head counts what is done of the meetings and tasks; decisions are counted as waiting on you.
- What it changes on Home: the path sits on top and takes the place of the "Needs you" panel for the week; "The next seven days" leaves the week's meetings to it; "People to know first" shows only in that week, so it no longer stays on Home in January (`lane_core/pages.rs`, `dashboard`; `first_week.rs`, `on_path`; `app/ui/screens/core.js`, `screens.home`). The Getting started card waits for the week to end (`handbook.js`).
- Which days are open: today, tomorrow and an earlier day with something still open; a click opens or closes any day, kept while the app is open (`app/ui/screens/firstweek.js`, `fwDay`).
- An empty week (no meetings, nothing waiting, Help not Full) shows no path, and Home is as before (`path`).

## First-time notes
- A note goes out when a moment's date has passed since you started the job, within 14 days, and wasn't noted before; it comes from the staff member in charge (`lane_handbook.rs`, `first_notes`, `moments`). Dates come from the calendar (`calendar/anchors.rs`, `YearDates`; high school from `world/hs_year.rs`, `state_season_dates`).

## Where the knobs are
- `TASKS` and `plan` (the week), `moments` (first times), the 6-day and 14-day windows (`after_days`, `set_level`, `first_notes`), the 31-day "soon" window (`page`), all in `crates/afm-game/src/lane_handbook.rs`.
- `DAYS` (the first week's seven days on Home) in `crates/afm-game/src/lane_core/first_week.rs`.

## Related pages
- [ratings.md](ratings.md), [body.md](body.md), [scouting.md](scouting.md), [development.md](development.md), [tendencies.md](tendencies.md), [recruiting.md](recruiting.md), [draft.md](draft.md), [nfl.md](nfl.md), [training.md](training.md), [people.md](people.md), [staff-and-coaches.md](staff-and-coaches.md)
