# The sidebar: how it works today

Checked against main at 3033800 on 2026-12-02 (lane N1 of the seed 402 sanity check, the sidebar from one table; lanes N3 and N4, one row of tabs and the path after a hand-over; lane N5, out of work as a seat of its own; lane K2, every row of tabs Showtime's).

Your life added as Your career's second tab (coach life lane CS1) over main 0813060 on 2026-12-08, before it merged.

Leads' and Your men's counts from the status (sanity check L6) over main a5500a1 on 2026-12-20, before it merged.

NFL Ground as one section at an NFL seat, in groups (2026-12-25) over main a013a5f, before it merged.

## Quick answers

- Where is the sidebar defined? In one table, `app/ui/nav.js`: `NAV_SECTIONS` (the sections in order), `NAV_WHEN` (what a line can ask of your career) and `NAV_SCREENS` (every screen the game has, one row each). No screen file adds to the sidebar; the frame draws the table (`app/ui/app.js`, `frame`, through `navHtml`).
- What are the sections? On top, with no name, the daily screens. Then Your team; the office (Front office at an NFL club or another league's club, Recruiting office at a college, Your school at a high school); Ground; NFL Ground (an NFL club); Scouting; Capital; Data; World (`NAV_SECTIONS`). A section with no line for your seat doesn't show.
- What is on top? Home, Your desk (a college assistant), Inbox, This week, Calendar, Ground zero (a new team's build year), Squad, Depth chart, Game day, Recruiting board (a college head coach) and My players (`NAV_SCREENS`, the rows with `sec: "daily"`). Out of work: Job market, Inbox, This week, Calendar and My players.
- Where are an NFL club's scouting and draft pages? All in NFL Ground (Cain, 2026-12-25: "i want everything under NFL ground"), in the mock-ups' three groups: NFL Ground (Find prospects, Draft data, Team needs, My pool, Compare), On the road (Schools & visits, This week, Film room, Evaluation, Department, Pro scouting, The hunt) and Draft (My draft board, Pre-draft, and the Draft room while the draft is live), then the open needs, each opening its job on Team needs (`NAV_GROUPS`, `navGroupsHtml`; the needs and the counts from `nflgSide` in `app/ui/screens/nflground.js`). A row's `sec` may differ by seat: the Scouting pages and Draft data are `{ nfl: "nflground", _: ... }`, so a college or high school seat keeps them in Scouting and Data, and so does out of work. My pool counts the men in your pools, This week your open names from days at schools.
- Which sections are open? The list on top always. Of the rest, only the section you are in: your screen's own line, or on a page opened from a link (a player, a game) the line you came from since your last click in the sidebar (`navHere`). Every other section is closed.
- How do I open a closed section? Click its name. It opens to look in, and opening another closes the one you opened before. Click an open section's name to close it, the one you are in included. A click on a screen in the sidebar, or a career opened, starts the sidebar short again (`navToggle`, `navRoot`; `app.js`, `go` with `root`).
- Can a closed section hide something waiting for me? No. A closed section shows its lines' counts added up, or "Live", and names its lines when you hover its name (`navHtml`).
- Which lines carry a count? Inbox (unread), This week (stories that need you), Leads (Ground's open leads), Your men (your men another school's search is waiting on), Draft room ("Live" while the NFL draft is live from your chair) and CFL Draft ("Live") (`badge` on the row). Leads and Your men read the game's status each day (`ground_leads`, `ground_courted`; `lane_leads::open_count`, `lane_groundstaff::courted_count`), so they are right before you open their screens; each screen sets its count again from what it loads, since a drop, an offer or a counter there changes it before the next status.
- Who sees which line? Your seat is the kind of team you coach, "college", "nfl", "hs" or "other" (a club in another league), or "out": out of work, with no team (`app/ui/app.js`, `seatKind`). A row lists the seats with a team that see it; a row with none is every one of theirs. Out of work is a seat of its own and sees only the rows marked `out: true` (`navSeated`). A row may also ask one thing of your career (`when`): the head coach's chair, an assistant's, a build year, a league that drafts, the CFL, the NFL draft live (`NAV_WHEN`); a section's own `when` would hold for every line in it.
- Why does a screen I know have no line? A screen another screen draws as a tab at your seat shows as a tab under that screen's line, not as a line of its own (`app/ui/screens/hosts.js`, `hostTabs`, `hostOf`; `navVisible`). At an NFL head coach's seat the Cap board is a tab of the Cap sheet; an NFL assistant has it as a line.
- What does out of work show? Its own short list (lane N5): on top Job market, Inbox, This week, Calendar and My players; World with News, Standings, Your career and the Handbook; Data with the league's pages (Stat history, Player analytics, Situations, Leaderboards, Team leaderboards, Trends, Compare, Stat finder, History, Prospects, Draft and recruiting, Coaches, Infractions, Glossary). Nothing about a team you don't have: Your team, the office, Ground, Scouting and Capital don't show, nor Your numbers, Next opponent, Team data and Money. Save and load are the sidebar's foot, as at every seat. The search finds the same lines, their tabs, Settings, Player finder, League money and Logos.
- Why does Home say Job market out of work? Out of work your Home is the job market (`app/ui/screens/core.js`, `screens.home`), so its line reads Job market with the job market's icon (`label` and `icon` by seat), the path says Job market, and a link to the job market opens Home, so one line lights (`app.js`, `screenFor`). Holding a job, Job market is a line in World.
- Which tabs does out of work get? A host's tabs list their seats too (`app/ui/screens/hosts.js`, `hostParts`): out of work has the tabs that name no seats and those that list "out". So Standings shows Standings and Other leagues (not the polls, which read your team), News shows News and Media, History shows History, and Your career all six of its tabs (Profile, Your life, Career story, Season chapters, Your legacy, Office). Capital's own tab row had the same `!seat ||` test until lane N3 took the row away.
- Which level do the Data pages open on out of work? The one you are looking for work at (`seatLevel`: your seat's level from the game's status), so a coach let go by an NFL club opens the NFL's numbers. Holding a job it is your team's level, as before.
- How does the search find screens? ⌘K and the search page list "Screens" first: every line your seat sees, every tab under them, and the pages marked `find` (Settings, Player finder, The year, League money, Logos, Draft record). The start of a name ranks before the start of a word, which ranks before anywhere in it, and a screen's own name before another name it goes by (`also`: Roster finds Squad, Hall of Fame finds History). Up to 8 (`navFind`; `app/ui/screens/core.js`, `openFind`, `screens.search`). One letter finds screens; from two letters the game also finds people, teams and the rest (`crates/afm-game/src/lane_core/pages.rs`, `find`).
- How many rows of tabs does a screen show? One of its own. A line whose screen draws several pages as tabs (a host: Your career, Standings, History, People, News, and by seat the Cap sheet, NIL, Squad, School and feeders) owns the tab row. A page with tabs of its own hands them up: they show as a second row of pills right under the host's, under the tab they belong to, never as a second full row further down the page (`app/ui/screens/hosts.js`, `hostDraw`, `hostLift`; `app/ui/screens/core.js`, `pageTabs`).
- Why does Your career's Profile tab open on "Overview", and Standings on "Regular season"? A second-row tab never carries the name of the tab above it. Your profile's first tab was "Profile" and Standings' was "Standings", so each showed twice (`core.js`, `YOU_TABS`, `STAND_TABS`). Season chapters' first tab, "Chapters", is "Overview" for the same reason (`storylines.js`, `screens.chapters`).
- Why do the Capital pages have no row of the Capital screens? The Capital section of the sidebar is how you move between them; the pages drew the same five names again as a row of their own, and that row is gone (`app/ui/screens/capital.js`).
- Why does the path at the top start fresh after a sidebar click that lands on another screen? A screen that hands its page to another one (Draft outlook to the Squad's Draft view at a college head coach's seat, Recruiting to the Recruiting board, an old key to the host that draws it) moves the route in place, so the click stays the start of the path (`app/ui/app.js`, `redirect`, `moveRoute`). Two screens built a new route instead and lost the click, so the path read "The hunt › Squad · Draft".
- Can a step in the path name the same thing twice? No. A screen names itself in one or two parts, and a second part that repeats the first is dropped: "The meeting at the map", not "The meeting at the map · The meeting at the map" (`app.js`, `title`).
- What stops a screen from missing the table? The test `nav_table::every_screen_is_in_the_sidebar_table` (`crates/afm-game/src/lib.rs`) reads `app/ui`: every screen registered in `screens` has exactly one row; each row is a line, a tab or a page; every line's section exists; every tab is a tab in `hosts.js`; no row is there twice; no other script adds to the sidebar. CI's screens job runs it.
- What keeps out of work's list honest? The test `nav_table::out_of_work_is_a_seat_of_its_own`: a row marked `out: true` is a line or a page the search finds, never in Your team, the office, Ground, Scouting or Capital, and asks nothing of a job; Home, Inbox, Calendar and Your career are on it; its list on top is six lines or fewer; and no script's seat test reads a missing seat as every seat (`!seat ||`, the cause of 28 dead lines after a firing in the seed 402 sanity check). CI's screens job runs it.

- Where is my archetype's page? The line on top named after your archetype ("Headhunter", or "Archetype" without one), for every career, out of work too (`nav.js`, `archetype`; [coach-attributes.md](coach-attributes.md), "The archetype's page"). Added 2027-01-02.

## The table

- Every row has `help`, the Handbook page its "?" opens ([help.md](help.md); test `nav_table::every_screen_opens_a_handbook_page`).
- A line is `{go, help, label, icon, sec, seats?, out?, when?, badge?, also?}`. `sec` may differ by seat as `label` does. A section in `NAV_GROUPS` shows its lines under group headings in the groups' order. `label`, `icon` and `also` may differ by seat (`{college: "NIL budget", _: "Cap"}`, Home's `{out: "Job market", _: "Home"}`); `label` may be a function (Evaluation's name by seat, `evName`). `out: true` puts the line on out of work's list. Lines show in the table's order inside their section.
- A tab is `{go, tab: true}`: a screen only ever drawn under another screen's line (Media under News, Polls under Standings, Legacy and Office under Your career).
- A page is `{go, page: true}`: opened from a link or a button (a player, a team, a game, a file, a talk). With a `label` and `find: true` the search finds it, at the seats it lists (out of work with `out: true`).
- The old sidebar remembered the sections you closed between sessions (`prefs.navShut`); the first load drops it, since the sidebar now opens short.

## One row of tabs (hosts)

- A host is `hostTabs(key, parts)`: the line's own page and the pages drawn as its tabs, each with the seats and the condition it needs. A host left with one page for your seat draws it bare, with its own row in place (`hostParts`, `hostDraw`).
- The host's row is the first row; a tab click keeps the tab in the route (`args.on`), so back returns to it (`CORE_MORE.hosttab`).
- A page marks its own row with `pageTabs(tabs(...))`; drawn by a host, the row is lifted into the host's bar as the second row (`.host-sub` in `app/ui/app.css`); drawn on its own (beside, or with one page left), it stands where the page puts it. A page that hands itself to another screen while a host draws it shows as that screen, without the host's row (an old Record book link opens Stat history).
- Every row of tabs is Showtime's `stTabs` (lane K2; `ui/showtime/README.md`, "Tabs and switches"). The hosts' rows, `tabs()` and the two rows that were hand-written (the race's polls, Varsity and JV) build it through `tabRow` (`core.js`); the player page's groups and its Development tab call it themselves (lane N2).
- The host's own row is `large`. The second row is Showtime's pill row, `.st-tabs.sub`: `hostLift` gives a lifted row that class, and the player page's tabs under its groups use it too, so a row of tabs under a row of tabs looks the same everywhere.
- A page's "Go to" line under a host drops the plain chips to the host's own tabs, and a line left empty goes (`gotoWithout`, `core.js`): Career story named Office and Your profile, Media named News and Other leagues named Standings, right under those tabs. A chip with a view of its own stays (Career story's Fourth downs opens Media's Grades).
- `hosts.js` loads last (`app/ui/index.html`), because a host takes each page as it stands when it runs. It used to load before 28 later scripts, so `data.js`'s wrap of History sat outside the host: Conference champions, State champions and awards by award showed no host row, and the Team history tab opened History again while one of them was picked.
- The test `one_tab_row::a_page_a_host_draws_hands_its_tab_row_up` (`crates/afm-game/src/lib.rs`) reads every page a host draws and fails on a tab row its screen draws in place (a call of `tabs`, `tabRow` or `stTabs` outside `pageTabs`). It reads the screen's own function, not helpers it calls. `one_tab_row::hosts_load_after_every_screen` fails when a script loads after `hosts.js`. CI's screens job runs both.

## Claude's picks, Cain's to change

Cain agreed on 2026-12-01 to one table and a sidebar that opens short (`docs/trials/sanity-check-seed402.md`, N1). These details are Claude's pick:

- The screens on top (the list above).
- The order of the sections after it.
- The office section's name by seat (Front office, Recruiting office, Your school).
- One section open to look in at a time beside the one you are in.
- A closed section showing its lines' counts.

Cain agreed on 2026-12-01 to one tab row per host page and a path that survives a hand-over (`docs/trials/sanity-check-seed402.md`, N3 and N4). These details are Claude's pick:

- The page's own tabs as a second row right under the host's, in the second row's pill look (`.st-tabs.sub`), above the page's head.
- "Overview" for Your profile's and Season chapters' first tabs and "Regular season" for Standings' first tab.
- Capital's pages without a row: the sidebar's Capital section alone moves between them, as Ground's section does.
- A hosted page's Go to line without the chips its host's row shows.

Cain agreed on 2026-12-01 that out of work is a seat of its own with a short list (N5). These details are Claude's pick (lane N5, Cain asleep, under his proxy):

- The list: the agreed Home, inbox, jobs, Your career, calendar, save and load, plus what works with no team and a coach between jobs reads in real life: This week, My players, News, Standings, the Handbook and the league's Data pages. The four Data pages about your own team and every team section stay out.
- Home reads Job market out of work, since that is what it shows; the Job market line in World is for a coach with a job.

## The Go to chips follow your seat

Added over main a5500a1 on 2026-12-20 (UI lane L6), before it merged.

- Each page's "Go to" line is a hand list (`GOTO` in `core.js`, and each screen's own line), but every chip asks the sidebar's table whether your seat has its screen before it draws (`gotoLine` through `navChip`, `nav.js`). Before (UI lane L6, 2026-12-20) every chip drew, so an NFL club's pages offered college desks' links, another league's club got a Standings chip that opened an empty page and out of work saw chips to a team's pages.
- A seat has a line's screen when the line shows in its sidebar, the line's `seats`, `out` and `when` read as the sidebar reads them (`navHas`); a line a host draws as a tab counts. A tab's screen: when a host draws it for the seat (its part's `seats`). A page: at the seats its row lists, at every seat when it lists none. A screen with no row is left to its page.
- A chip whose args name a team (`kind` and `id`) opens that team's page, which any seat reads, so it stays.
- Where a seat does a job on a screen of its own the chip goes there (`NAV_STAND_IN`): another league's club opens its league's table for Standings (`leagues_mine`), and out of work the Job market chip opens Home, which is the job market.
- The scouting, training and college desks' lines take five chips at most: they drop the chips a seat doesn't have before they count (`scGoto`, `trGoto`, `fcGoto`).

## Where the knobs are

- `app/ui/nav.js`: `NAV_SECTIONS` (the sections and their order), `NAV_SCREENS` (which screens are on top, each line's section, seats, out of work's list, label and count), `NAV_WHEN` (the conditions), `navFind` (up to 8 screens), `NAV_STAND_IN` and `navHas` (which Go to chips a seat keeps, and where they go).
- `app/ui/screens/hosts.js`: `HOSTS` (which screens are tabs of which, each tab's seats).
- `app/ui/app.js`: `seatKind` (your seat, "out" with no team), `seatLevel` (the level you coach at, or look for work at), `screenFor` (out of work the job market opens Home).
- `app/ui/app.css`: `.host-tabs` (the host's row), `.host-sub` (the second row) and `.subtabs` (the pills both second rows use).

## Related pages

- [help.md](help.md): the Handbook and the "?" on each screen.
- [inbox.md](inbox.md): what makes the Inbox's count.
- `docs/design/screens.md`, topic 1: the frame's design.
