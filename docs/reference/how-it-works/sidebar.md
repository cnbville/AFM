# The sidebar: how it works today

Checked against main at c648c3c on 2026-12-01 (lane N1 of the seed 402 sanity check, the sidebar from one table; lanes N3 and N4, one row of tabs and the path after a hand-over).

## Quick answers

- Where is the sidebar defined? In one table, `app/ui/nav.js`: `NAV_SECTIONS` (the sections in order), `NAV_WHEN` (what a line can ask of your career) and `NAV_SCREENS` (every screen the game has, one row each). No screen file adds to the sidebar; the frame draws the table (`app/ui/app.js`, `frame`, through `navHtml`).
- What are the sections? On top, with no name, the daily screens. Then Your team; the office (Front office at an NFL club or another league's club, Recruiting office at a college, Your school at a high school); Ground; Scouting; Capital; Data; World (`NAV_SECTIONS`). A section with no line for your seat doesn't show.
- What is on top? Home, Your desk (a college assistant), Inbox, This week, Calendar, Ground zero (a new team's build year), Squad, Depth chart, Game day, Recruiting board (a college head coach) and My players (`NAV_SCREENS`, the rows with `sec: "daily"`).
- Which sections are open? The list on top always. Of the rest, only the section you are in: your screen's own line, or on a page opened from a link (a player, a game) the line you came from since your last click in the sidebar (`navHere`). Every other section is closed.
- How do I open a closed section? Click its name. It opens to look in, and opening another closes the one you opened before. Click an open section's name to close it, the one you are in included. A click on a screen in the sidebar, or a career opened, starts the sidebar short again (`navToggle`, `navRoot`; `app.js`, `go` with `root`).
- Can a closed section hide something waiting for me? No. A closed section shows its lines' counts added up, or "Live", and names its lines when you hover its name (`navHtml`).
- Which lines carry a count? Inbox (unread), This week (stories that need you), Leads (Ground's leads), Your men (Ground staff work waiting), Draft room ("Live" while the NFL draft is live from your chair) and CFL Draft ("Live") (`badge` on the row).
- Who sees which line? A row lists its seats: "college", "nfl", "hs" and "other" (a club in another league); a row with none is every seat's. It may also ask one thing of your career (`when`): a job, the head coach's chair, an assistant's, a career open, a build year, a league that drafts, the CFL, the NFL draft live (`NAV_WHEN`). A section's own `when` holds for every line in it: Your team needs a job.
- Why does a screen I know have no line? A screen another screen draws as a tab at your seat shows as a tab under that screen's line, not as a line of its own (`app/ui/screens/hosts.js`, `hostTabs`, `hostOf`; `navVisible`). At an NFL head coach's seat the Cap board is a tab of the Cap sheet; an NFL assistant has it as a line.
- What does out of work show? Every line that needs no job, from every seat's list (`navSeated`). Out of work has no seat of its own yet; that is lane N5. Your team, Squad, Depth chart and Game day need a job.
- How does the search find screens? ⌘K and the search page list "Screens" first: every line your seat sees, every tab under them, and the pages marked `find` (Settings, Player finder, The year, League money, Logos, Draft record). The start of a name ranks before the start of a word, which ranks before anywhere in it, and a screen's own name before another name it goes by (`also`: Roster finds Squad, Hall of Fame finds History). Up to 8 (`navFind`; `app/ui/screens/core.js`, `openFind`, `screens.search`). One letter finds screens; from two letters the game also finds people, teams and the rest (`crates/afm-game/src/lane_core/pages.rs`, `find`).
- How many rows of tabs does a screen show? One of its own. A line whose screen draws several pages as tabs (a host: Your career, Standings, History, People, News, and by seat the Cap sheet, NIL, Squad, School and feeders) owns the tab row. A page with tabs of its own hands them up: they show as a second row of pills right under the host's, under the tab they belong to, never as a second full row further down the page (`app/ui/screens/hosts.js`, `hostDraw`, `hostLift`; `app/ui/screens/core.js`, `pageTabs`).
- Why does Your career's Profile tab open on "Overview", and Standings on "Regular season"? A second-row tab never carries the name of the tab above it. Your profile's first tab was "Profile" and Standings' was "Standings", so each showed twice (`core.js`, `YOU_TABS`, `STAND_TABS`). Season chapters' first tab, "Chapters", is "Overview" for the same reason (`storylines.js`, `screens.chapters`).
- Why do the Capital pages have no row of the Capital screens? The Capital section of the sidebar is how you move between them; the pages drew the same five names again as a row of their own, and that row is gone (`app/ui/screens/capital.js`).
- Why does the path at the top start fresh after a sidebar click that lands on another screen? A screen that hands its page to another one (Draft outlook to the Squad's Draft view at a college head coach's seat, Recruiting to the Recruiting board, an old key to the host that draws it) moves the route in place, so the click stays the start of the path (`app/ui/app.js`, `redirect`, `moveRoute`). Two screens built a new route instead and lost the click, so the path read "The hunt › Squad · Draft".
- Can a step in the path name the same thing twice? No. A screen names itself in one or two parts, and a second part that repeats the first is dropped: "The meeting at the map", not "The meeting at the map · The meeting at the map" (`app.js`, `title`).
- What stops a screen from missing the table? The test `nav_table::every_screen_is_in_the_sidebar_table` (`crates/afm-game/src/lib.rs`) reads `app/ui`: every screen registered in `screens` has exactly one row; each row is a line, a tab or a page; every line's section exists; every tab is a tab in `hosts.js`; no row is there twice; no other script adds to the sidebar. CI's screens job runs it.

## The table

- A line is `{go, label, icon, sec, seats?, when?, badge?, also?}`. `label` may differ by seat (`{college: "NIL budget", _: "Cap"}`) or be a function (Evaluation's name by seat, `evName`). Lines show in the table's order inside their section.
- A tab is `{go, tab: true}`: a screen only ever drawn under another screen's line (Media under News, Polls under Standings, Legacy and Office under Your career).
- A page is `{go, page: true}`: opened from a link or a button (a player, a team, a game, a file, a talk). With a `label` and `find: true` the search finds it.
- The old sidebar remembered the sections you closed between sessions (`prefs.navShut`); the first load drops it, since the sidebar now opens short.

## One row of tabs (hosts)

- A host is `hostTabs(key, parts)`: the line's own page and the pages drawn as its tabs, each with the seats and the condition it needs. A host left with one page for your seat draws it bare, with its own row in place (`hostParts`, `hostDraw`).
- The host's row is the first row; a tab click keeps the tab in the route (`args.on`), so back returns to it (`CORE_MORE.hosttab`).
- A page marks its own row with `pageTabs(tabs(...))`; drawn by a host, the row is lifted into the host's bar as the second row (`.host-sub` in `app/ui/app.css`); drawn on its own (beside, or with one page left), it stands where the page puts it. A page that hands itself to another screen while a host draws it shows as that screen, without the host's row (an old Record book link opens Stat history).
- The hosts' rows, `tabs()` and the two rows that were hand-written (the race's polls, Varsity and JV) come from `tabRow` (`core.js`). The player page's groups and its Development tab draw their own rows (lane N2); K2 brings every row to one part.
- The second row has the pill look of the player page's groups (`.subtabs` in `app/ui/app.css`), so a row of tabs under a row of tabs looks the same everywhere.
- A page's "Go to" line under a host drops the plain chips to the host's own tabs, and a line left empty goes (`gotoWithout`, `core.js`): Career story named Office and Your profile, Media named News and Other leagues named Standings, right under those tabs. A chip with a view of its own stays (Career story's Fourth downs opens Media's Grades).
- `hosts.js` loads last (`app/ui/index.html`), because a host takes each page as it stands when it runs. It used to load before 28 later scripts, so `data.js`'s wrap of History sat outside the host: Conference champions, State champions and awards by award showed no host row, and the Team history tab opened History again while one of them was picked.
- The test `one_tab_row::a_page_a_host_draws_hands_its_tab_row_up` (`crates/afm-game/src/lib.rs`) reads every page a host draws and fails on a tab row its screen draws in place. It reads the screen's own function, not helpers it calls. `one_tab_row::hosts_load_after_every_screen` fails when a script loads after `hosts.js`. CI's screens job runs both.

## Claude's picks, Cain's to change

Cain agreed on 2026-12-01 to one table and a sidebar that opens short (`docs/trials/sanity-check-seed402.md`, N1). These details are Claude's pick:

- The screens on top (the list above).
- The order of the sections after it.
- The office section's name by seat (Front office, Recruiting office, Your school).
- One section open to look in at a time beside the one you are in.
- A closed section showing its lines' counts.

Cain agreed on 2026-12-01 to one tab row per host page and a path that survives a hand-over (`docs/trials/sanity-check-seed402.md`, N3 and N4). These details are Claude's pick:

- The page's own tabs as a second row right under the host's, in the player page's pill look, above the page's head.
- "Overview" for Your profile's and Season chapters' first tabs and "Regular season" for Standings' first tab.
- Capital's pages without a row: the sidebar's Capital section alone moves between them, as Ground's section does.
- A hosted page's Go to line without the chips its host's row shows.

## Where the knobs are

- `app/ui/nav.js`: `NAV_SECTIONS` (the sections and their order), `NAV_SCREENS` (which screens are on top, each line's section, seats, label and count), `NAV_WHEN` (the conditions), `navFind` (up to 8 screens).
- `app/ui/screens/hosts.js`: `HOSTS` (which screens are tabs of which).
- `app/ui/app.css`: `.host-tabs` (the host's row), `.host-sub` (the second row) and `.subtabs` (the pills both second rows use).

## Related pages

- [help.md](help.md): the Handbook and the "?" on each screen.
- [inbox.md](inbox.md): what makes the Inbox's count.
- `docs/design/screens.md`, topic 1: the frame's design.
