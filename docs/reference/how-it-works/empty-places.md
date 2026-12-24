# Empty places: how it works today

Checked against main at cbd4dcf on 2026-12-23 (screen gap 21, before it merged).

## Quick answers

- What does a place with nothing in it show? One part with three slots: what is empty (a bold line), when it fills (a quieter line) and a button to the place that fills it. The last two are left out when there is nothing true to say in them (`ui/showtime/showtime.js`, `stEmpty`; `ui/showtime/showtime.css`, `.st-none`).
- Who builds it? Every screen, through `stEmpty(attrs, what, when, go)`. `what` and `when` are markup, so a screen escapes the game's words in them; `go` is `{ label, screen, args }` for a link to a screen, `{ label, act, data }` for a button the screen handles, or markup already built (`stEmpty`).
- How many lines moved to it? 413 hand-written empty lines in 58 files under 22 class names (`empty` 299 times, `gd-empty`, `pg-empty`, `fr-empty` and the rest), by a script that read each one's string and wrote the call in its place; two more by hand (`pulls.js`, `quickfilter.js`) and four in the World Reader (`reader/ui/reader.js`, `charts.js`).
- Where did "when it fills" come from? Where a line already had a second sentence it became the `when` slot (the script split at the first full stop followed by a capital). Where the line named a place ("Find recruits", "the player finder") it became the button. A line with neither stays one slot: nothing was invented for it.
- Which lines have a button now? About a dozen where the place that fills them is certain: your players and saved searches (the player finder), the inbox (the calendar), recruits and visits (Find recruits, your board), last season's stories (its chapters), your own plays (the designer), a school's recruits by state, your games (the schedule), and the quick filter's "Nobody matches" (Clear the quick filter) (`app/ui/screens/core.js`, `fo-college.js`, `boards.js`, `storylines.js`, `training.js`, `quickfilter.js`; `app/ui/app.js`).
- What does a list say when your own filters emptied it? Which filters, and a "Clear filters" button: the Inbox, every table's filters and chips, the squad's unit and class switches, the player finder, Find recruits, the recruiting board and lists, the portal desk, the draft board, prospects, free agency, the job market's search, the hiring search, the leaderboards, play by play and the people log. A screen builds it with `stFiltered(key, what, on, clear)`: `on` names each filter that is on, `clear` puts the list back, and with nothing on it gives null so the list says its own words (`app/ui/screens/core.js`, `stFiltered`). The squad's quick filter keeps its own "Clear the quick filter".
- What about an error shown where a list should be (`esc(e.message)`)? It moved to the same part as its one line: the old class names are gone, and the page-level failure (K5) keeps its own part, `.st-error` ([loading-and-errors.md](loading-and-errors.md)).
- In a table with no rows? The table's own `empty` option takes the same part (`stTable(..., { empty: stEmpty(...) })`), in a row of its own (`tr.st-empty`).
- Is the old class name still allowed anywhere? Only `empty` on a slot that has nobody in it (`tr-slot`, `sb-plate`, `pl-row`), and `st-empty`, the table's row. CI fails on every other use (`.github/scripts/one_empty.py`).
- Can a screen restyle it? Its colours (the `--st-none-fg` and `--st-none-fg2` tokens, or `color`) and its place (margin, grid, align-self, width). Its size, padding and fonts are Showtime's. `small` as a class tightens it for a card's corner or a table's cell.
- The World Reader? It loads no Showtime styles, so `reader/ui/reader.css` draws the part in the Reader's colours.

## What it reads and what it doesn't

- The part reads only what it is handed. It never decides whether a place is empty or why: the screen does, and says it in its own words.
- A "what" that is an error message (a call that failed in a panel) is shown the same way as an empty line; the part does not tell them apart.

## Where the knobs are

- `ui/showtime/showtime.css`: `--st-none-fg` and `--st-none-fg2`, the part's two text colours (unset until a screen sets them). The part's sizes (14px bold line, 13px quieter line, 62ch wide) are written in its rules, proposed, not confirmed.

## Related pages

- [loading-and-errors.md](loading-and-errors.md)
- [sidebar.md](sidebar.md)
