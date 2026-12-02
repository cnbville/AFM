# Game sanity check, seed 402: all findings in one place (2026-12-01)

Gathered on 2026-12-01 from `sanity-check-seed402.md` (the cause list, the full-size pass, Cain's answers), `sanity-check-seed402-plan.md`, the two traces (`-t7-trace.md`, `-O4-trace.md`), the run's notes in the project folder (`afm/sanity-check-402/findings.md`), the report (https://claude.ai/artifact/AAdwBYDVJM2NxAJwJmjWVL) and the last replies of the thread "Run the game sanity check on the iMac". Report only: this page builds nothing and decides nothing. The code pointer for every item is in `sanity-check-seed402.md` under the same ID. What this page adds to the earlier reports is listed at its end.

Written for Cain, so "you" is Cain. His copy to read and comment on: https://claude.ai/artifact/1TZ4V9NEPNkuNZTEjE9UMt.

Everything the sanity check found is on this page, once. It found 15 things wrong in how the game runs, 20 causes in the screens and 31 small bugs. It found no system improvements: the seven it named were written from memory afterwards, and they are marked here as guesses.

## How to read this

Every claim carries one of four labels.

| Label | What it means |
| --- | --- |
| LOGGED | Seen on screen during a run and written down at that moment, with the date and usually a screenshot. |
| COUNTED | A search over the whole code. The search and its full list are kept. |
| TRACED | The cause was read in the code afterwards. It was not measured again on a save. |
| IMPRESSION | Written from memory after the runs. Nobody looked for it at the time. A guess to test. |

Two runs stand behind the page.

- **The small world.** Seed 402 at 5% size, Louisville, head coach, three seasons from 9 February 2026 to 10 February 2029, in a browser at 1440 by 900. Continue by hand on five sample days, one game played live, Holiday for the rest.
- **The full world.** A test copy of your seed 321 world on your 8 GB iMac. Louisville again, from 1 January 2026 to 15 February 2027, Holiday in weekly steps.

Both runs spent almost every day on Holiday with the staff running things. That tests the screens and the clock. It does not test decisions, because nobody made one and followed it. So parts 1, 3 and 4 are solid, part 2 is guesses, and part 6, "Never checked", is long.

| Part | What is in it | How it was found | Needs you |
| --- | --- | --- | --- |
| 1. How the game runs: what is wrong | 15 items | Logged in play, causes traced in the code | Yes, a few: they are in part 7 |
| 2. What could lift the game | 0 found, 7 guesses | Impressions | Nothing until a real pass |
| 3. The screens | 20 causes | Logged in play, every occurrence counted | No: agreed, fixes picked |
| 4. Small bugs | 31 | Logged in play | No |

After those: what held up (5), what was never checked (6), what is open with you (7), where each fix stands (8) and where everything is (9).

## 1. How the game runs: what is wrong

Fifteen items in four groups. You agreed on 1 December that T1 to T7, Y1, Y2 and O4 are real problems. The full-world items (W) came after that and have no answer from you. Each fix is my pick and yours to change, unless its line says you agreed to it by name or that it waits for you.

### The game doesn't know what needs you

**T1. Four lists of "needs you", and the clock reads one.** LOGGED. Cause TRACED.

A mail marked "answer by Mon 31 Aug" was still open on 6 September. A holiday ran past NIL pay day with 22 players unset and said so afterwards. A story, "What happens to Jackson Breuer?", had you as the decider since 4 August with no date. On the full world, day one's inbox said "0 need you" while 4 meetings waited. On 1 January 12 meetings waited and on 2 January 14 family calls, and each one blocked Continue until it was handed off with its own confirm.

- Cause: the game keeps four separate lists: waiting meetings, mails with an answer-by day, your calendar deadlines, and stories you decide. Continue reads only the meetings.
- Pick: one list of open decisions in the game (what, by when, what happens if you don't). Continue, Holiday, the pinned row, the inbox and Home all read it.

**T2. Continue stops six times a day, whether or not anything is yours.** LOGGED. Cause TRACED.

On Tuesday 1 December it took five presses to finish one day, and three of the stops had nothing. On 20 August three presses in a row said "Nothing new for you". A year is about 2,190 presses. The only other gear is Holiday, where the staff makes every call.

- Cause: the stop is always the next of six fixed hours. That rule is yours, from 30 October: you wanted to answer an NIL offer the same day.
- Pick, agreed by you by name: Continue stays as it is. A second gear beside it runs to the next thing that is yours, or your next game. An empty stop says nothing needs you and names what comes next.

**T3. Holiday comes back for other leagues' big days and runs past yours.** LOGGED. Cause TRACED.

On the small world a holiday came back after 0 or 1 day with no reason given 38 times: on conference title day, the playoff rounds, the NFL playoff weekends, the Super Bowl and the NFL draft. The same holidays ran straight past your own NIL pay day. On the full world 62 of 111 holiday steps came back early, 47 with no reason and 25 after 0 days, three of those after more than 95 seconds of waiting. The Holiday dialog itself took 52 seconds to open there and listed 52 meetings for one week. It is 3,472 px tall, so its button is far below the fold, and a week started through it took 105 seconds.

- Cause: Holiday returns for any calendar day marked huge, whoever's day it is. The one exception is another level's regular-season game. Your own deadlines are not marked that way. "It always stops for the huge moments" is your rule from the calendar design.
- Pick, agreed by you by name: Holiday returns only for the huge moments that are yours. Other teams' and leagues' big days go into the recap. The dialog lists every huge date in the span with a "Stop for it" switch. Every return names its reason. No open decision passes silently: the staff member who would do it does it and the recap says what he did, or the holiday stops for it.
- Pick from the full-world pass: the dialog shows one line per kind of meeting, not 52 rows.

**T4. One full-screen moment per commit.** LOGGED. Cause TRACED.

Back from one holiday: "1 of 75" full-screen moments, one for each recruit who chose you or went elsewhere. Nothing else can be clicked while one is up.

- Cause: every commit and every miss makes its own moment. Nothing groups them.
- Pick: time away comes back as one grouped recap, each row opening its own page. A full-screen moment is only for something that happens at the stop you are standing on.

**T5. Signing day stops the clock and gives you nothing to do.** LOGGED.

It opens as a "LIVE" stop with the line "Signing day opens." and two mails. There is no list of who signs today and no button to the board.

- Pick: the stop opens the signing-day board the screens design already decided: who signs today, the letters as they come in, who is still out, a call on each.

**T6. The inbox fills with routine.** LOGGED. Cause TRACED.

Unread mail went 80, 147, 246 and 307 from August to January on the small world, and on 6 September 108 of the 147 were Recruiting. On the full world it went 160, 216, 248 and 339, then 999 by February. Every assistant's road trip is its own mail every evening, and "Morning clips" comes daily. On the full world one week of coaching moves sent 1,262 mails: 611 "X moves on" and about 500 "New coach at ...". That week 1,235 of the inbox's 1,538 mails were from the Recruiting office. The next January brought 685 in a week. An ordinary week brings 54. Between 4 and 28 mails needed you at any time, lost among the rest.

- Cause: one mail per person per event. There is no digest and no class of routine mail.
- Pick: reports that don't need you come as one digest per desk and week, coaching moves included. A find that needs you keeps its own mail. The unread badge counts what needs you, and the rest counts quietly beside it.

### Things that cost you with nothing on screen

**T5, second half. "Finish the day" skips the press conference without a word.** LOGGED. The cost TRACED.

After the first game the stop card said "kickoff at 7:30 PM, then postgame press conference at 11:00 PM". "Finish the day" jumped to Sunday 5 AM. No press conference was held, and no line said who took it or what it cost. In the code, the office reads a statement and each beat writer's trust in you drops. A boss meeting nobody attends costs his trust the same way.

- Corrected on this page: the earlier reports said no screen shows this cost. That was too strong. When you hand a meeting on yourself, the hand-off sheet shows the cost first ("Each beat writer's trust" goes down). It is missing where "Finish the day" skips the meeting for you. Other paths, such as a holiday handing meetings on, were not checked. Whether any screen shows a writer's trust itself was not searched.
- Pick: "Finish the day" names what it skips and what that costs before it does it. The press conference goes on the open-decisions list.

**Y2. What you leave alone gets worse, quietly.** LOGGED.

Players with no NIL deal on pay day: 22 in 2026, 40 in 2027, 57 in 2028 plus 16 under half their going rate. The holiday said so afterwards each time. Then the job: Louisville went 7-6 in 2026 and slid, and you were fired on 8 October 2028 at 10-21. No holiday return named the job as its reason before "You are out at Louisville".

- Cause: the same as T1 and T3. Pay day and a boss's patience are on no list that stops time.
- Not followed: what the unset NIL cost. Nobody checked who left, who complained or what a player did about it. On the full world the warning on 21 June said 35 players had nothing set, and pay day itself was not watched.
- Not checked: whether a warning was there and went unread. It could have sat in the mail (hundreds were unread) or in a boss's meeting that passed on holiday. The game also has a story called "The hot seat", and the run never looked for it. Read afterwards, not traced: an NFL owner's warning lands in your inbox and stops your day a week before he can act. For a college seat the how-it-works page names no such warning. There a firing in season can come on any Sunday from late September, once the season is bad enough for a coach already under pressure. Whether a college coach sees it coming some other way is open.
- Pick: a deadline that is yours stops Continue on its day, shows on the pinned row and on Home with what it costs to leave it, and never passes silently on Holiday.

**Your staff on holiday runs things, with gaps.** LOGGED.

It left NIL blank (Y2). It left meetings waiting: "Dinner with Timothy Wessling" was the stated reason for three holiday stops between March and August and still waited on 20 August. It kept taking commitments the class had no place for (the next item).

- Pick: T3's rule that no open decision passes silently.

**Your staff takes commitments the class has no place for.** LOGGED. The gap in the code is TRACED. That it explains this run is likely, not shown.

After a six-month holiday the class of 2027 stood at 47 commitments with "0 places to fill" and 81 offers out. On 5 January it read "36 in": about 11 had fallen out at the early signing period.

- Cause: the rule "a yes needs a place in the class" exists only on the board screen. The game's daily recruiting for your seat never checks it, so offers can turn into commitments past the plan. Signing then takes only as many as the plan has places for, by class and by position, and the rest decommit. AI schools work down their plan, so only your seat can do this. The trace calls this the likely cause of the 47, not the proven one.
- Fix, proposed and waiting for you: the game itself holds the rule, so a yes past the class waits for a place. It changes play: fewer commitments on holiday, and no mass decommits at signing.
- Not measured: how many of the 11 decommitted and how many flipped elsewhere.

### Nothing has an end or an owner

**T7. Leads never end.** LOGGED. Cause TRACED, from the code alone.

Small world: 153 open leads on day one and 2,905 seven months later. Full world: 241 on day one and 3,000 by 20 August. 3,000 is a hard cap. At the cap the oldest finished lead goes first, and when there is none the oldest open one is dropped without a word.

- Cause: nothing closes a lead when what it was about is over. A kid who committed elsewhere, signed or enrolled in college stays an open lead until you drop him by hand, and he keeps his extra weight on your recruiting board. Three smaller lists on your ground have the same shape. Rows that never leave also make the save bigger and every monthly pass longer.
- Fix from the trace, in work with Y1: a lead ends with a reason line when the kid commits elsewhere, signs, leaves high school or gets his fourth star. The cap never removes an open lead.
- Waiting for you: a name nobody worked for 60 days goes cold, with a one-line why. It changes what your board sees.
- Not counted on a save: how the open leads split (still live, committed elsewhere, signed, unworked).

**People on your ground: 7,017, and the screen lists 60.** LOGGED. Cause TRACED.

Small world: 132 people on day one and 1,300 seven months later. Full world: 283 on day one and 7,017 after a year.

- Cause: every touch makes a row, and so does word that reaches people who never met you. A tie that fades to nothing keeps its row.
- Fix from the trace, in work with Y1: the page counts and lists people at Known or better, plus anyone your staff dealt with in the last 90 days. The faded rows stay in memory, so nothing else changes.

**Y1. The old job follows you to the new one.** LOGGED. Cause TRACED.

Day one at Gallaudet: Leads showed "2,834 open", all of them Louisville's. The inbox had 255 unread, 192 of them Louisville's recruiting mail, some from November although the inbox says "kept 30 days". While you were out of work the "Previously" recap led with "Will Louisville get its new building?".

- Cause: nothing on your desk says whether it is yours or the program's. The reset on a job change was written before Ground, the inbox and stories existed, and they never joined it.
- Read in the code, not seen in play: the old school's leads weight the new school's recruiting board. An old team's story can still ask for your call and move a player's mood. A move between February and August carries the old school's Ground goals to the new school's verdict.
- Pick: when a job ends, the desk closes with it. The program's leads, its recruiting mail and its Ground and Capital pages stay with the program. What is yours comes with you. Out of work, the recap leads with your own story.

### Speed on a full-size world

**W1. Everything that touches the whole world takes minutes.** LOGGED on your iMac. Cause not traced.

| Measured | Small world (5%) | Full world, 8 GB iMac |
| --- | --- | --- |
| Open a world, then take the job | not timed | 270 s, then 138 s |
| Load a save | 5 s | 460 s, then 34 s for Home |
| Save | 4 s | 26 to 65 s |
| Save size | 208 to 281 MB | 1.83 to 2.25 GB |
| Memory the game holds | not measured | 4.9 GB on day one, 5.87 GB at its peak |
| One Continue press at a change of day part | not timed | 8 to 127 s |
| One week on holiday | not timed | 52 s off-season, 127 s in season |
| 4 September to 1 December on holiday | 2.5 to 6 minutes a season | 33.6 minutes |
| Handing the live game to your staff | not timed | 139 s |

A day played by hand is about 12 presses and 7 minutes of waiting. The busy texts promise "under a minute" and "about 20 seconds".

- Cause: not traced. The Mac was at its memory limit and swapped up to 2.8 GB, so part of every time is the machine. How much is swapping and how much is the game's own work is not separated.
- Next step, waiting for you: measure first on an 8 GB Mac where a load, a Continue press and a holiday week spend their time. Then the memory diet's last lane and whatever the measure names.
- Pick: the busy texts say what was really measured.

**W2. Five screens take 5 to 39 seconds on every visit, and the click looks dead.** LOGGED. Each screen's own cost not traced.

Trends 7 to 39 s, Rivals on your ground 6 to 26 s, Your numbers 5 to 16 s, Coaches (Data) 2 to 9 s, the NIL desk 3 to 12 s. On the first visit of a session 16 of the 62 screens took over 5 seconds. Nothing on screen says the game is working.

- Pick: the loading state from K5, and each of the five keeps what does not change between two stops of the clock.

## 2. What could lift the game: guesses only

The check found no system improvements by looking for them. After you asked, seven were written down from memory. All seven are IMPRESSION. Each one below shows what was logged under it, what nobody looked at, and what the game already has around it. The "already in the game" lines are read from the how-it-works pages and the run's notes, not checked in play. Six of the seven have built pieces around them, and the seventh (the big days) has a design that is already agreed. Three of them (4, 6 and 7) named a thing to build that the game already has in some form: standing orders, interviews about your record, and a legacy page with a coaching tree.

**1. "Your decisions never come back to you."**

- Logged under it: NIL unset for 22, 40 and 57 players (Y2).
- Never looked at: whether a player, an agent or a coach reacted. The run was on holiday with hundreds of mails unread. Its own notes show 6 one-on-ones waiting on the pinned row in January. What they were about was not read.
- Already in the game, not met in play: in a one-on-one a player asks his own questions (a buried man asks what it takes, a man with your promise open asks if it is still happening). A promise on how you'll use a player is judged game by game, with a warning from your staff.

**2. "A season doesn't build to anything."**

- Logged under it: the firing on 8 October 2028 with no stop naming the job before it (Y2).
- Never looked at: whether the boss, the press and the boosters build up in play.
- Already in the game, not met in play: your boss sets goals each season and meets you before the season, at midseason and after it. The midseason meeting follows how the season is going: ahead, on pace or behind. There is also a story called "The hot seat".

**3. "The big days aren't events."**

- Logged under it: signing day with nothing to do (T5) and the 75 moments after one holiday (T4).
- Never looked at: every other big day of the year. They passed on holiday.
- Already decided: the screens design has a signing-day board. Today's stop doesn't open it.

**4. "Your staff doesn't really run what you hand them."**

- Logged under it: on holiday the staff left NIL blank, left meetings waiting and took commitments past the class. Handing off is one confirm per meeting: 14 family calls on 2 January.
- Never looked at: whether standing orders exist.
- Already in the game, not met in play: standing duties, with a two-week preview of who runs each one and what you keep and give up. A hand-off sheet that shows what each choice does before you hand a meeting on.

**5. "You can't tell why you won or lost."**

- Logged under it: nothing. One game was played live, and what the game shows afterwards was not studied.
- Already in the game: the final card with the swing plays (logged as working) and a game page with 12 tabs (logged, not studied).

**6. "Out of work is a waiting room."**

- Logged under it: 28 of 53 sidebar entries dead (N5) and the recap about the old school (Y1).
- Never looked at: the job market. The run took one job through it and did not study it.
- Already in the game: Your career has "Job market" and "Jobs" tabs (logged). A job interview sits you in front of a panel that has your record in front of it, and an answer your record contradicts costs trust. The guess asked for interviews about what you actually did.

**7. "The world doesn't talk about you."**

- Logged under it: nothing. The news was never read for it.
- Already in the game: Your career has "Career story", "Season chapters", "Your legacy", "Coaching tree" and "Big moments" tabs (logged as names, not studied). News has five feeds: beat writers, national, recruiting, your level and fans. The guess asked for a legacy page and a coaching tree.

None of this says the seven are wrong. It says nobody has looked. A thing that is built and never felt in play is a gap of its own kind, and only a season played by hand can tell which is which.

## 3. The screens: agreed, fixes picked

Twenty causes. Each was LOGGED in play and then COUNTED by a search over the whole code, so a fix reaches every occurrence. You agreed to every group on 1 December and left the screen fixes to me ("agree, all the fixes are ux/ui i trust you to make the right decision"). The picks are mine and yours to change. Nothing in this part needs you.

### Navigation

- **N1. The sidebar.** 62 entries in 8 sections, 3.2 screens tall. Squad is entry 18, below the fold. "People" is in twice. Cause: every feature added its own entry when it shipped, and no one list owns the order. Pick: one sidebar table. It opens short: the daily screens on top, the section you are in open, the rest closed, and a search that jumps to any screen.
- **N2. The player page.** 18 tabs in one row that wraps to two. Same cause. Pick: about five tabs on top, each with its own sub-tabs.
- **N3. Two tab rows on fused pages.** Your career shows "Profile" twice and Standings shows "Standings" twice. Capital's five pages sit in the sidebar and again inside every Capital page. Cause: pages were fused by wrapping each old page whole. Pick: the host page owns the one tab row, and a wrapped page hands its tabs up as a second level.
- **N4. The path at the top is wrong after a redirect.** Draft outlook reads "The hunt › Squad · Draft", and a meeting's title doubles. Fixed with N3.
- **N5. Out of work, you get every seat's sidebar.** 53 entries, 28 of them dead: 12 throw an error and 16 open a blank page. Cause: with no job the game shows every seat's entries at once. Pick: "out of work" gets its own short sidebar (Home, the inbox, the jobs open to you, Your career, the calendar, save and load).

### Parts every screen builds for itself

One cause for all six: screens don't take their parts from Showtime, so a fix on one page never reaches the others. One rule behind the picks: a screen takes its parts from Showtime, and a part Showtime lacks is added there first.

- **K1. The 2005 dropdown.** 162 of the browser's own menus. The NIL screen alone has 102 to 109. Pick: one Showtime menu, all 162 replaced, and a check that blocks a new one.
- **K2. Tab rows and switches.** 161 of them in 27 different looks. Pick: one tabs part and one switch part.
- **K3. Wide tables and long lists.** 144 tables. They scroll sideways and the name column scrolls away: 11 are wider than the window, and NIL is 1,951 px wide. Long lists are cut without a word: the portal shows 400 of 15,307 and People on your ground 60 of 7,017. Four pages are over 10,000 px tall: Glossary 21,072, News 15,177, Coaches (Data) 12,780 and Prospects 10,637. Pick: one table part with a pinned name column, a column picker, a count and a search.
- **K4. Empty states.** 425 hand-written empty lines. Some say what fills them and when. Many are one bare line. Pick: one part with three slots: what this is, when it fills, and a button to the place that fills it.
- **K5. Loading and errors.** You click and nothing changes until the data is back. A failed call is a toast over the old screen. A failed autosave is one small red line with no reason. Pick: a loading state on every screen change, errors shown in place with the reason and a retry, and an autosave failure that says why and what to do.
- **K6. Colour names that don't exist.** Six colour names are used in 12 places and never defined. That is why the signs in "The stands" are white on white. Pick: they become Showtime tokens, with a check on every colour name.

### One fact, several forms

- **O1. Dates.** Six formats on screen: "Sun 8 Feb, 10 PM", "Mon 9 Feb 2026", "MON 9 FEB 2026", "Mon, February 9, 2026", "MON FEB 9, 2026" and "2026-02-09". Saved time reads "Today, 03:08", "03:08 AM" and "02:57 AM" in three places. 95 places in the code turn a date into text, and one of them prints "Invalid Date" on the Ground report. Pick: one date helper on each side and one family of formats ("Wed 4 Mar", with the year where it matters).
- **O2. Which season a screen opens on.** 27 places each choose their own default. Home's captain cards read "in 2025" all through 2026. On 6 September Leaderboards offered 2025, 2024 and 2023 while Player analytics showed 2026. On a world that starts on 1 January every screen shows the old season until December. Pick: one answer in the game to "which season is this".
- **O3. Two rating scales on one card.** A big red "82, FBS level" beside "Rating now 56-62", and "58" in the squad list. The headline beside the 82 reads "a camp body". Both scales are designed, and nothing on the card says they differ. Pick: both stay. The big number gets its label where it stands ("89 among seniors") and a line on hover.
- **O4. Counts that disagree.** Cause TRACED. The portal desk says "Your roster 109" beside "Roster cuts 99 of 105". The class of 2027 read "47 committed, 29 places" on a stop card, "47 signees and commitments" on Home and "36 in, 0 places left" on the portal desk. On the full world Home said "Class of 2026: 1 commitment" beside the board's "25 in (24 signed)", and Squad listed 132 men beside the team meeting's "106 players"; those two pairs were not traced on their own. Cause: eight screens count a class with eight different filters, and no label says which. "99 of 105" counts the season just played while everything beside it is about next fall. The room the game itself uses for the portal is a different, smaller number that no screen shows, so "6 to spare" is not the room you have. The 29 places are a forecast, and no screen says so. The NIL desk shows this season's places used while its deals pay next July's roster. Read in the code: from 10 January early enrollees leave every class count and join the 109, with no line saying so. Pick: every count says what it counts, and each kind of count has one function. The play side of this, your staff taking commitments past the class, is in part 1.
- **O5. Names lose their capitals.** "dinner with timothy wessling", "Thaddius's parents calls", "your depth chart before at Miami (FL)". Cause: text is joined in about 90 small helpers, and none knows that a phrase starts with a name. Pick: one text-joining helper that knows names.

### Big actions

- **A1. No confirmation.** Cutting a player, a redshirt, pulling a scholarship and firing a coach ask first. 27 other big buttons don't: pull an offer, cancel a visit, sign all, drop a lead, and on the NFL seat cut down, release, tag and propose a trade. The 8 NFL ones were read in the code, not clicked. Nothing can be undone. Cause: each button decides for itself, because the game has no list of its big commands. Pick: the game keeps that list and refuses a big command until you confirm. The dialog says what happens, to whom and whether it can be taken back. A move in the world gets no undo, as in real life. Your own lists (a board's order, a player taken off your list) do.

### Save and load

- **V1. One rank changes on reload.** 57 of 62 screens came back identical to the character. Four differed only by my own filters or a face still loading. One was real: on Coaches (Data), "Talent rank" puts teams with equal talent in a different order on every start. Pick: one ranking helper with a fixed tie-break, and a test that draws every screen twice from one save. With it, the Load list: an out-of-work save shows its day as "2029-02-10" with team and season blank, and gets the game's date form, "Out of work" and the last season coached.

### The first hour

- **H1. The one button a new player must press is off screen.** New career, World step: Download sits behind a sideways scroll, at 1440 wide and at the Mac app's two window sizes. World names are build talk ("Seed 321, 30 years of history, stops on Jan 1 (game 094635f)"), and none of the 14 listed is marked as the one to take. Pick: the table fits its box, each world gets a plain name, and the newest full world is marked "Recommended" and listed first.
- **H2. Day one has 62 doors and no first-week path.** Setup shows notes meant for us ("Starting values proposed, not confirmed"). Game day tells a coach hired today "Your season is over". "People to know first" is still on Home in January. The Handbook is 18 pages of reference. Pick: the short sidebar (N1), and Home shows your first week as a path, from the open-decisions list. This is not the beginner tutorial, which you paused.

## 4. Small bugs

Thirty-one, each in one place. All LOGGED. You agreed that each one in the report's list is fixed at its cause, with no discussion needed. Where a cause from part 1 or 3 applies, it is named in brackets. Five lines carry something that was in the run's notes and missing from the report, so they are new to you. They say "notes only".

### Game day

- Both scoreboard badges and the win bar are the same red when both teams' first colour is red (Indiana at Louisville). The kits on the field are fine.
- A touchback reads "Returned 0 yards by #0."
- The final card says "ankle sprain, about 0 weeks".
- "Staff to the end" asks for a confirm, but the game keeps playing behind the dialog: the clock ran from 7:39 to 6:42.
- The coin toss says "Receive, your staff's choice" beside the hint "Most winners defer". Notes only.
- The "Postgame press conference" mail arrives at 7:52 AM, twelve hours before kickoff.
- A donor's card reads "Where you stand: Has stopped listening" beside "With you: polite", for the same man in the same scene.
- The top bar says 4 PM during the 5:30 PM meeting, and 5 AM while the open stop says 7:00 AM.
- Stop cards list mails under times that don't fit: an "8:06 AM" mail first shows at the 10 PM stop.
- Game pages lists a played game as one bare line, and the game page has 12 tabs in one row.

### Meetings and the clock

- A meeting choice takes up to three clicks: pick an option, a dialog repeats both options, press again. Leave the screen and Continue is blocked with only a toast.
- "Dinner with Timothy Wessling" was the stated reason for three holiday stops and still waited in August.
- The pinned row under Continue takes 178 px at the top of every screen.

### Text

- The Ground report says "The report comes at the verdict, on Invalid Date" from February to September, and it is still headed "Your first spring" in September. [O1]
- Commit moments show hats reading "HOWA", "FIND" and "LOUI": the first four letters, not the school's short name.
- Home, "The road from here": the date and the text run together ("Mon 4 Jan 2027Transfer portal opens").
- "The early signing period opens today.." with two full stops, and a stop titled "5 AM TO 7:00 AM". [O5, O1]
- The portal desk shows hover text as content ("Against every player's read at his level"), and reads "Thin '26" and "Hole '26" on 5 January 2027. [O2]
- "Take the job?" tells a man with no job "You leave your job today".
- The new team's Squad says "Snaps and grades from the 2027 season's games" in February 2029. [O2]
- On NIL the header's collective total and the collective tile beside it differ, because the header adds revenue share.
- The NIL budget reads a negative amount left on day one of the full world.
- Home says "1,640 in the portal" nine days before the window opens (full world).

### Controls

- Squad shows the position chips twice, one row above the other.
- The same toast stacks when repeated: five presses, five copies. [K5]
- The Save toast shows the full file path. [K5]

### Setup

- Prestige words on the Job step: 20 or more schools read "A blue blood", Iowa State and Baylor among them, and FIU, Florida Atlantic and Army read "A national power" at rank 66 to 70 of 136. May be world data. The blue-blood count is notes only.
- "Build a new world" says "2-3 hours"; a 30-year world took over 5. Fields that don't apply stay live. The second half is notes only.
- The world build shows a bar and a clock, with no Cancel and no "season x of y". Notes only.
- Settings before a career hold only the version, the folder and the live-talk key. There are no display, text size, sound or autosave options. Notes only.
- If the list of worlds can't load, the line is "The worlds to download can't be listed right now" with no retry, and the reason is only in a hover.

## 5. What held up

- No screen crashed in six full passes on the small world or at six points of the year on the full one. The only broken text was "Invalid Date". The dead entries out of work (N5) are the one exception.
- A save loads back the same. On the small world a save took 4 s and a load 5 s, and the file grew from 208 to 281 MB over three seasons.
- Day-one Home: your first meetings in order, what the boss asks, what you could be first to do.
- Meetings show what a choice tends to do and then what it did ("29 players warmed to you, 0 cooled").
- The Holiday dialog previews each meeting with a "Stop for it" tick.
- The live game: the call sheet, your staff's pick marked, the final card with the swing plays.
- Load asks before closing a career, and a "Previously at" recap follows the load.
- The inbox already separates "Needs you". The idea is right; the clock doesn't read it.
- The "Go to" chips come from one helper. That is the pattern the rest should follow.
- Some empty states are good: My players, News and Capital say what fills them and when.
- On the small world a season on holiday took about 2.5 minutes.

## 6. Never checked

The check covered the screens and the clock and barely touched decisions. Against what you asked for, and the seven kinds of system gap you were shown as examples at the start:

| What the check was meant to cover | How far it got |
| --- | --- |
| The sidebar, the dropdowns, screens that feel off, every occurrence by search | Done: part 3 |
| Time that runs past things that need you | Done: T1 to T3 and Y2 |
| Inbox noise | Done: T6 |
| One idea on different scales on different screens | Done: O1 to O5 |
| Whether a save and reload keeps everything | Done: V1 |
| The first hour | Done in a browser (H1, H2). Not in the Mac app's own window |
| Decisions with no feedback later | Barely. Two turned up by accident: NIL left unset, and the skipped press conference. No decision was made on purpose and followed |
| Values shown but never used, or used but hidden | Barely. Two turned up by accident: the cost of a skipped press conference, and the portal room the game uses, which no screen shows (O4). No value was checked on purpose |
| System improvements that lift the game | Not done: seven guesses (part 2) |

What that leaves:

- **A season played by hand.** No holiday, every decision made, everything that comes back read. This is the pass that finds what the game is missing. It started on 1 December, on the small world, in the thread "Play a season by hand for system gaps".
- **Three checks, proposed on 1 December and not run.** Every command you can give, followed to what comes back to you, with 15 to 20 of them made by hand. Every number on a screen, checked that the game reads it. Every value the game decides with, checked that some screen shows it.
- **What NIL pay day did.** Who was unset is logged. What happened next is not.
- **The Mac app's own window.** A screenshot of it needs the Screen Recording permission on the iMac.
- **Live talks with a key, and a live draft day.**
- **The NFL and high school seats.** You said no: NCAA is the baseline.
- **How often autosave runs in play.**
- **Where the time goes on an 8 GB Mac** (W1), and what each of the five slow screens costs (W2).
- **Counts on a save for the two traces.** Both were read from the code. Not counted: how the leads and the people list split, the 10 men between "109" and "99", whether any of Home's 47 were juniors, and how many of the 11 lost commitments decommitted.

## 7. Open with you

Nothing here is new. Each was put to you once. Two have moved since and say so. The rest have no answer yet. They are named, not numbered, so an answer can't land on the wrong one.

- **Speed lane.** Should a thread first measure where a load, a Continue press and a holiday week spend their time on an 8 GB Mac? The pick was yes, before more screens. It was item 24 in the old thread.
- **Leads that end.** The part real life settles is in work with Y1: a lead ends when the kid commits elsewhere, signs, leaves high school or gets his fourth star. It was item 25. One part is still yours: a name nobody worked for 60 days goes cold, and comes back with new news.
- **One button for routine meetings.** Continue offers "hand today's routine meetings to my staff", with a line on what each will do. The pick was yes. It was item 26.
- **The Mac app's own window.** Grant the Screen Recording permission so the real window can be checked? The pick was no, since the screens are the same files. It was item 27.
- **A yes needs a place in the class.** The game itself holds the rule, so your staff stops taking commitments the class has no room for. It changes play. You were told in the trace's thread that it is proposed; it has no answer.
- **Live talks with a key.** You asked the cost and it is small. Not run without your yes.
- **The season by hand.** No longer open. It started in the thread "Play a season by hand for system gaps".
- **Housekeeping.** About 31 GB of test data sits on the iMac, in the game's folder under "sanity-check-402". Keep it if the speed lane is a yes, because that lane can reuse the saves. A stray copy of the report without pictures can be deleted: https://claude.ai/artifact/PvoNcGDTbFpBLY6CnXXMye.

## 8. Where each fix stands

As of 1 December, 23:10 Cain's time. The lanes and their order are in `sanity-check-seed402-plan.md`.

| Lane | What it fixes | Where it stands |
| --- | --- | --- |
| T1 | One list of what needs you | Pull request 697 open, checks running |
| N1 | The sidebar from one table | Pull request 696 open, checks running |
| K6 | Colour names that don't exist | Pull request 695 merged |
| V1 | The rank that changes on reload | In work |
| The two traces | Why lists only grow (T7, Y1) and why counts disagree (O4) | Done, both notes merged |
| T2, T3, T4, T5, T6 | Continue's second gear, Holiday, the recap, signing day, the digest | Not started. All wait on T1; T5 also on A1 |
| N5, N3 with N4, N2 | Out of work, fused pages, the player page | N2 in work. N5 and N3 not started: both wait on N1 |
| K1, K2, K3, K4, K5 | The menu, tabs, tables, empty states, loading | K1 built (thread "Replace the old dropdowns everywhere") and K2 built (thread "Unify tabs and switches"), each merged with its note. The rest not started: the big moves run one at a time, and K5 also waits on A1 |
| A1 | Big actions | Not started |
| O1, O2, O3, O4, O5 | Dates, the season, the scales, counts, capitals | O2, O4 and the engine half of O1 in work. O3, O5 and the screens half of O1 not started |
| Y1 | The desk closes with the job | In work, with the trace's fixes for leads that end and the People count. The cold-lead rule waits for you |
| H1, H2 | The first hour | Not started. H1 waits on K3; H2 on N1, T1 and O2 |
| Small bugs | One lane for the list in part 4 | Not started, last wave |
| Speed | Measure on an 8 GB Mac | Waits for your yes (part 7) |

## 9. Where everything is

- **The report with screenshots**, cause groups 1 to 10: https://claude.ai/artifact/AAdwBYDVJM2NxAJwJmjWVL.
- **In the repo**, under `docs/trials/`: `sanity-check-seed402.md` (the cause list with every code pointer and your answers), `sanity-check-seed402-plan.md` (the lane plan), `sanity-check-seed402-t7-trace.md` (T7 and Y1) and `sanity-check-seed402-O4-trace.md` (O4). `GAPS.md` has four entries from the check.
- **In the project folder**, `afm/sanity-check-402/`: `findings.md` (the notes written during the small-world run, which is what LOGGED rests on), `lists/` (every occurrence behind each count), 414 screenshots and the report's files.
- **On your iMac**, in the game's folder under `sanity-check-402`: the test copy of your world with three saves, the full-world pass's own report, 284 screenshots and the time of every call.
- The small-world run's saves are gone with the machine it ran on.
- **New on this page**, not in the earlier reports: one correction (what a skipped press conference costs is shown on the hand-off sheet, part 1), the "already in the game" lines in part 2, the table in part 6, and five small bugs that were only in the notes. One checker pass then compared the numbers and labels on this page with the sources, and what it flagged is corrected.

## What this page adds, with its sources

For the threads that build from this page. Everything else here is gathered from the sources in the first paragraph.

- **The press conference cost is shown on one path.** `crates/afm-engine/src/world/folk/handoff.rs`, the `Kind::Press | Kind::PressIntro` arm of the fixed hand-off: "A statement is read", with the bar "Each beat writer's trust" at -0.04; the boss's meetings are a skip ("Nobody can go for you") with the bar "<boss>'s trust in you" at -0.06. The sheet is `app/ui/screens/handoff.js`; how it works is in `docs/reference/how-it-works/people.md`, "Hand-off projections" ("A skip says its mood or trust cost in the bars"). So T5's "nothing on screen says so" holds for "Finish the day" (`app/ui/screens/gameday.js`, `lv-finish`, which ends the day with no confirm), not for a meeting you hand on yourself. Other paths (a holiday handing meetings on, the Continue gates) were not checked.
- **The "already in the game" lines of part 2** are read from `docs/reference/how-it-works/people.md` ("One-on-ones on his talking points", "He asks you"; "Promises on how you'll use him"; "The bosses and the outside, on the facts", the midseason pace; "Hand-off projections", a standing duty's next two weeks; "Your job interviews"), `staff-and-coaches.md` ("Your own job"), the tab names logged in `findings.md` (F8) and the News feeds in `app/ui/screens/core.js` (`FEEDS`). None was checked in play.
- **The college hot seat.** Read briefly, not traced. `staff-and-coaches.md`, "Firings during the season": an NFL seat goes hot in public with the owner's warning in your inbox, which stops your day, and he can act a week later (`world/staff/midseason.rs`, `SEAT_NOTICE`). The page names no warning for a college seat. There an in-season firing is a chance on Sundays from late September to mid November for a head coach in at least his second year, 5 or more games in, at 30% wins or fewer, 0.15 or more under expectation, and on a prove-it deal or after a year under expectation (`world/staff.rs`, `in_season_firings`). It has no notice step of its own. The story "The hot seat" is `hot_seat` in `world/storylines/catalogue.rs`. Whether that story, the boss's midseason meeting or anything else tells a college coach first was not traced.
- **Small bugs from the notes only** (`findings.md`): B7 (the coin toss hint), P3 (fields that stay live in the build dialog), P4 (no Cancel on the world build), P5 (the thin Settings page), P7 (the "blue blood" count).
