# Loading, errors and toasts: how it works today

Checked against main at b9fd867 on 2026-12-09 (UI lane L6, an action's own wait, before it merged). A failed load shown as an error came against ab2c1eb the same day (UI lane L6). First written for lane K5 of the seed 402 sanity check (2026-12-02).

## Quick answers

- When does a page show that it is loading? Once it has taken longer than 250 ms, so a quick page never blinks (`app/ui/app.js`, `LOADING_AFTER`, `render`, `pageLoading`).
- What does a page I opened show while it loads? The frame at once with the sidebar on its line and the path naming it, and in the page's own place Showtime's loading part: the page's name, "Loading" and a short moving bar; from 2 seconds on, the time it has taken ("Loading · 0:07") (`pageLoading`, `loadingPart`, `loadingClock`; `ui/showtime/showtime.css`, `.st-loading`).
- And the page I am on, drawn again (a tab, a sort, a filter, after Continue)? It stays as it is, dimmed, with the top bar's moving line, so its scroll and the tab you clicked keep their place (`pageLoading`; `app/ui/app.css`, `.view[aria-busy="true"]`).
- How does it tell the two apart? By the route: a new route (a link, the sidebar, back and forward, the path) is a page you opened; the route on screen drawn again is the page you are on (`S.shown`, set when a page draws whole and cleared when one fails).
- What does a page that fails show? In its own place, never a toast over the page you left: its name, "This page didn't open", why, and the ways on: Try again, Back (when there is a page to go back to) and Report the bug (`pageFailed`, `failedPart`; `.st-error`). Try again draws the same page again (`pageretry`).
- Where does the why come from? From where it failed (`callError`, `failedWhy`): the game's own answer as it is ("No such player."); the line to the game in the browser build ("The game isn't answering: the page lost its line to it (is afm_play still running?)."); or a bug in the page's own code, with its words ("A bug in this page stopped it: ...").
- The pages before a career (the opening screen, Load game, the new career's steps)? The same in their own look: the loading part under the page's title, and a failure with Try again and Main menu (`pageLoading`, `pageFailed`, `pgPage`; `app/ui/pregame.css`, `.pg-main[aria-busy="true"]`).
- A panel, a tab or a card whose call failed? Showtime's error part, small, in its own place: "This didn't load", why (the same `failedWhy`) and Try again, which draws the screen again, or the page beside when the panel is there; the rest of the page stays (`app/ui/app.js`, `panelFailed`, the `panelretry` act; `ui/showtime/showtime.js`, `stError`). Before, a failed panel showed the error in the empty part, the same as "nothing here", with no Try again.
- Then how does a screen tell "nothing to show" from "failed"? The game says which. A state with nothing to show is an answer, `{ "none": why }`, which the screen draws with `stEmpty`; an error is only a call that failed. The pages that used to answer their states as errors now answer `none`: Campus, Donors, The drive, Project and Pecking order when you aren't the college head coach (or the campus isn't set yet), Your seat at a college seat or before your rooms are set, Your desk, Your men and the Ground report at a seat they aren't for, the morning after before your first game, a coach's Ratings tab for a man not on your staff, and the locker room on a day with no game (`{ "status": "closed", "none": why }`) (`crates/afm-game/src/lane_capital*.rs`, `lane_groundstaff.rs`, `lane_campaign.rs`, `lane_gameday/after.rs`, `lane_gameday/talk.rs`, `room`, `lane_ratings.rs`).
- Hover tips (a rating's range, a help term)? A failed call says why in the tip and is asked again on the next hover; only an answer is kept (`app/ui/screens/ratings.js`, `RR.cache`; `help.js`, `HP.cache`).
- Can a screen draw a failure as empty again? CI fails on a `catch` that hands its error to `stEmpty` or a screen's own empty helper (`.github/scripts/one_empty.py`, `failed_as_empty`). The one known exception, ground zero's Plans pages, says so in its catch and in `GAPS.md`.
- The page beside? The same: a new page there shows the loading part, a page drawn again dims, and a failure says why with Try again (`app/ui/screens/core.js`, `drawBeside`, `besideretry`).
- A button whose call failed with no catch in its handler? The game's answer shows in a toast; before, nothing showed at all. A bug in the screen's own code stays in the console (`app.js`, the `unhandledrejection` listener).
- A button I press that asks the game? Once its action has run for 250 ms and while the game works on one of its calls, the button (or chip, row or box) dims a little and a soft line moves along its foot; it carries aria-busy for screen readers. A quick action never blinks (`app/ui/app.js`, `acting`, `actPaint`; `ui/showtime/showtime.css`, `.st-acting`).
- Pressing it again while it works? Nothing happens until the first press is done, so a slow action is never sent twice. The same click going through a second handler is still one action (`acting`, the event it started on).
- An action that asks me first (a "Sure?" box, a big action's check)? The sign goes down while the box waits on you, since the game isn't working then, and comes back once you say yes and the game works again (`api` counts the calls in flight, `apiBusy`, and drops the dialog's wait).
- A pick from a small menu a button opened (Which room?, a raise, a talk subject)? The button that opened it shows the sign while the game works on the pick (`screens/core.js`, `menuAt`).
- What ends the sign? The action's end, or the control itself when the page draws again (the new page has its own loading state).
- Do toasts stack? Not the same words: a new toast with the words of one on screen takes its place, with its own time, click and undo. At most 4 show at once, the oldest going first (`toast`, `TOASTS_MAX`).
- What does the save toast say? The save's name as the Load page lists it, 'Saved as "Cain 2026".', not the file's path. The game answers the name beside the path, from the one function the Load page reads too (`crates/afm-game/src/lib.rs`, the `save` arm; `crates/afm-game/src/setup.rs`, `save_name`).
- A save by hand that fails? Its toast names the save, why and what to do: 'Could not save "Cain 2026": the disk is full. Free some space on the disk, then save again.' (`setup.rs`, `write`; `crates/afm-game/src/files.rs`, `write_failed`).
- A failed autosave? It says why and what to do over the Save button, with Save now: [saves.md](saves.md), "Autosave".

## What it reads and what it doesn't

- The loading state reads only time: how long the page's own drawing has taken. It does not know how long a page will take, so it never promises a time.
- A Continue, a holiday or a save keeps its own busy word and box (`cont`, `showBusy`); the loading state is only for drawing a page.
- An action's own wait (a button that asks the game, then draws) is the button's: a page shows the loading state only while it draws.
- The button's sign reads only whether its action is still running and whether the game is working on a call (any call: a page's other call in the same moment counts too). It does not know how long an action will take.
- It works because every click handler runs its action through `acting` and awaits it, and every action awaits or returns the calls it makes. Before lane L6 most handlers ran with nobody awaiting them (`coreAct` dropped the screen handler's promise, and many handlers dropped their own call's), so nothing could tell a button was busy. A new click handler or action that drops its call's promise shows no sign: await it.
- A Continue, a holiday or a save shows its busy box; the button's sign stays down while that box is up.
- A menu's change (`st-menu` and the other `change` handlers that ask the game) shows the sign on the menu while the game works on a call its handlers started (`app/ui/app.js`, the capturing `change` listener). A right-click menu's item runs through `acting` on the control under the menu's place, though the menu closes first (`screens/core.js`, `ctxMenu`).

## Where the knobs are

- `app/ui/app.js`: `LOADING_AFTER` (250 ms, also when a button's sign shows) and `TOASTS_MAX` (4), both proposed, not confirmed. The button's look (dimmed to 0.8, a 2 px line moving over 1.1 s) is in `ui/showtime/showtime.css`, `.st-acting`, `st-glint`, proposed, not confirmed. The clock on a loading part starts at 2 seconds (in loadingClock). A toast's time on screen is unchanged: 4.2 to 12 seconds by its length, 8 for a stop that opens its desk.
- `crates/afm-game/src/files.rs`, `write_failed`: the reasons a write fails, in words (the disk full or over its quota, not allowed, read-only, out of memory, else the system's own words).

## Related pages

- [saves.md](saves.md)
- [sidebar.md](sidebar.md)
- [big-actions.md](big-actions.md)
