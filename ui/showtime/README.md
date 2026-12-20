# Showtime

The look of the All-22 mock draft room, made reusable. It feels like a streaming TV app: a dark room, the subject's own colors as light, frosted glass, huge outlined numbers and one big moment at a time.

It was built for the 2027 mock draft (home, player pages and the live draft studio). It works for any app that has a "star" item with its own color: a recipe, a project, a team, an album.

## Principles

1. **The room is dark, the subject is the light.** The background is near-black (`ground`). Color comes from the thing on screen through `accent` and `accent-2`. Change those two and the whole screen re-lights.
2. **One hero, one moment.** Each screen has one big thing: a hero, a card, a countdown. The full-screen reveal is saved for the climax.
3. **Glass over color, never over grey.** Frosted panels (`glass`) only sit over a `.st-room`, a hero or a photo.
4. **Numbers are shapes.** Ranks, picks and steps use the giant outlined numeral. Stats use condensed tabular figures.
5. **Calm, then motion.** Things rise in once, rooms drift slowly. Nothing bounces for attention except a real event (a trade call, the timer).

## Color

Dark is the main theme. Light is opt-in (`data-theme="light"`) for apps used in daylight, like a recipe app in a kitchen.

| Token | Use |
| --- | --- |
| `ground`, `raised`, `lift` | Page, cards on the page, tiles in cards. |
| `fill-1`, `fill-2`, `fill-3` | See-through fills: rest, control, hover. |
| `glass`, `edge` | Frosted panels and their 1px inner edge. |
| `fg`, `fg2`, `fg3` | Text: main, secondary, labels. `on-fg` is text on an `fg` fill. |
| `accent`, `accent-2` | The subject's colors. Swap per item. |
| `live`, `good`, `gold` | States only: happening now, positive, grade or warning. |

Text on a hero, poster or room is always white, because those surfaces are dark in both themes.

Use only names that exist. CSS gives no error for a `var(--name)` nobody defines: the property drops to its parent's value (white text on a white `fg` sign) or to the fallback after the comma, which never follows the light theme. In AFM, CI fails on such a name (`.github/scripts/css_vars.py`). A screen's own names go on its root; a part that can sit outside that root reads them with a Showtime fallback, `var(--sl-dim, var(--fg3))`.

## Type

One family, **Archivo**, used at three widths. That is the trick that makes it feel designed.

- **Wide** (`font-stretch:125%`, class `.st-wide`): brand and screen titles.
- **Normal**: names, body text. Hero names are 800 weight with tight tracking (`-0.04em`).
- **Condensed** (`font-stretch:68%`, class `.st-cond`): every big number. Timers, ranks, stats.
- **Labels**: 11px, 700, uppercase, `0.14em` tracking, in `fg3`.

Load it from Google Fonts: `family=Archivo:wdth,wght@62..125,400..900`.

## Space and shape

- Side gutter: 16px on phones up to 56px (`--gutter`). Standard gap between panels: `space-5` (18px).
- Corners grow with size: pills 7px, switches 10px, buttons 16px, rows 22px, panels 28px, sheets 32px, second-row tabs and chips fully round.
- Shadows are deep and soft (`shadow-card`, `shadow-float`), because the ground is dark.

## Motion

- Easing `--ease: cubic-bezier(.2,.8,.2,1)` for almost everything; `--ease-pop` for things that drop in.
- Entrances rise 24px and fade, staggered by 60ms.
- Rooms drift over 22-34s. Accent changes fade over 1s.
- Everything respects `prefers-reduced-motion`.

## Components

All classes start with `st-`. Put `class="st"` on the page body for the base styles.

Surfaces: Glass, Room. Showcase: Hero, Poster, Card, Moment. Live: NowCard, Banner, Sheet. Data: Row, Feed, Numbers, Meter, Table. Navigation: Tabs (with the switch, the toggle and chips), Chrome. Status: Pill, Loading, Error, Empty place. Actions: Button, Menu.

## Loading and errors

A page shows its own state in its own place, never in a toast over another page (sanity check seed 402, K5).

- **Loading** (`.st-loading`): what is loading as a label, the word and the seconds, and a short moving bar. Show it only once a page has taken longer than a blink (AFM waits 250 ms), so a quick page never flickers.
- **Error** (`.st-error`): a thin `live` rule down its left side, what didn't open as a label, one bold line, the reason in plain words, and the ways on: try again, go back, report it. Build it with `stError(attrs, label, what, why, ways)`: `what` and `ways` are markup, `label` and `why` are text. `small` is the part for a panel, a tab or a card whose call failed: the rest of the page stays.
- An error is never drawn as an empty place (`.st-none`): an empty place says there is nothing, an error says the call didn't answer. A state with nothing to show (not your seat, not yet) is an answer, so it is an empty place.
- **Working** (`.st-acting`, with `aria-busy="true"`): the control you pressed while the game works on its action. A button dims a little and a soft line moves along its foot; any other control (a chip, a row) only dims. It keeps its size and place, and a second press does nothing. AFM puts it on after the same 250 ms, so a quick action never blinks.

```html
<div class="st-loading" role="status"><span class="st-label">Trends</span><b>Loading · 0:07</b><div class="st-bar"><i></i></div></div>
<button class="st-btn primary st-acting" aria-busy="true">Offer a scholarship</button>
<div class="st-error" role="alert"><span class="st-label">Trends</span><b>This page didn't open</b><p>No such player.</p>
  <div class="st-actions"><button class="st-btn small primary">Try again</button><button class="st-btn small glass">Back</button></div></div>
```

```js
stError("small", "", "This didn't load", "The game isn't answering.", '<button class="st-btn small glass">Try again</button>')
```

## Menu

The dropdown is `<st-menu>`, in place of the browser's own `<select>`. The game had 162 of those, each dressed by its own screen, so menus looked and worked differently from page to page (sanity check seed 402, K1). The menu needs `showtime.js`, loaded before the page's own scripts. The game (`app/ui`) and the World Reader (`reader/ui`) keep exact copies of it.

Build a menu with the helper, never by hand:

```js
stMenu('class="small" data-act="year" aria-label="Season"', [[2026, "2026"], [2025, "2025"]], 2026)
```

- `attrs`: the menu's own attributes, as written on a tag. Escape what goes in them.
- `items`: `[value, text]`; `[value, text, { off, tip }]` for a choice shown but not open to pick (`off`) or with hover text (`tip`); a plain string or number; `{ group: "Label", items }` for a labelled group.
- `value`: the pick, compared as text, or a test `(v) => ...`. When nothing matches, the first choice that can be picked shows.
- New choices for a menu already on the page: `menu.innerHTML = stMenuItems(items, value)`.

It works as a `<select>` does: `.value`, `.selectedIndex`, `.options`, `.disabled`, a `name` in a form, and `input` and `change` events that bubble when the pick changes (none when you pick the same choice). It is as wide as its longest choice. It opens on a click, Space, Enter or an arrow key. A letter jumps to the next choice that starts with it, a list of more than 12 opens with a search box, and Escape or a click outside closes it. The list is drawn over the whole page, so a table, a card or a dialog never clips it.

- Sizes: 32px by default, the height of `.st-btn.small`; `.small` is 26px, for toolbars and table cells; `.large` is 40px, for forms.
- `.quiet` drops the fill, for a menu in a header or a line of text.
- A screen with its own look (Press Box, Ground, the game plan) dresses `st-menu` with its own tokens, as it does its buttons.

CI fails on a `<select>`, an `<option>` outside a `<datalist>`, a style rule or a selector for the select tag, an `<st-menu>` written by hand, and a copy of `showtime.js` or `showtime.css` that differs from this folder's (`.github/scripts/no_select.py`).

## Tabs and switches

Three parts for a page's sections and its choices, built by helpers in `showtime.js`. The game had 161 rows of tabs and switches under 27 class names (`seg` 70, `fm-seg` 22, `tabsline` 16 and more), each drawn and dressed by its own screen, so a row of tabs or a switch looked and worked differently from page to page (sanity check seed 402, K2). Build them with the helpers, never by hand:

```js
stTabs('aria-label="Draft room"', [["home", "Home"], ["board", "Board", { badge: 32 }]], "home", { act: "tab" })
stSwitch('class="small" aria-label="View"', [["table", "Table"], ["chart", "Chart"]], "table", { act: "view" })
stToggle('data-act="auto" data-v="0"', true, "Run the depth chart for me")
```

- **Tabs**, `stTabs(attrs, items, value, each)`: a page's sections. Words on a hairline; the picked one takes a 2px line in `--st-tab-mark`, the subject's accent unless the page sets its own (the pages in a gold look, such as the game plan, the squad boards and the boards, set their gold). Each tab is a `<button role="tab">` with `aria-selected`, or a link when it has an `href`. `class="large"` is the row over a page (a sidebar entry's pages); `class="sub"` the second row, a section's own tabs as pills under the first; `class="inline"` a row in a head that draws its own line under it.
- **Switch**, `stSwitch(attrs, items, value, each)`: one of a few choices (a view, a range, a side, a speed). Segments with hairline borders, the pick on a fill (Cain, 2026-10-21: "filters are segmented with hairline borders"). Each choice is a `<button>` with `aria-pressed`. A switch is as wide as its choices, even in a column that stretches its children. `class="small"` for a table or a toolbar; `block` fills the width and shares it out; `stack` puts long choices one a line; `mine` shows the pick in `--st-mine` (gold) where the call is your own, not the staff's.
- **Toggle**, `stToggle(attrs, on, html)`: one thing on or off, a knob with its words beside it. A click always flips it, so `attrs` carries the value it turns to. `class="row"` is a full-width line in a list of them; `small` for a table or a toolbar.
- **Chips**, `.st-chips` with `aria-pressed` buttons: filters you can stack, in a line that scrolls sideways. They have no helper.

The helpers take:

- `attrs`: the row's own attributes, as written on a tag. Its classes join the part's own. Escape what goes in them.
- `items`: `[value, html]`, with `html` the words as markup (escape the game's text in it); `[value, html, { badge, off, tip, attrs, href }]` for a count after the words (`badge`), a choice shown but not open to pick (`off`), hover text (`tip`), more attributes for its button (`attrs`) or a tab that is a link (`href`); or a plain string or number.
- `value`: the pick, compared as text, or a test `(v) => ...`. Only the first match is picked; when none matches, nothing is.
- `each`: what every choice carries for the page's own click handler. An object of data attributes, `{ act: "set", k: "pace" }`, gives each button those and `data-v` with its value; a function `(value, i) => attributes` gives its own.

The arrow keys move along a row of tabs or a switch, Home and End to its ends; Enter or Space picks, as on any button. A screen draws a row of tabs again with its new pick; none moves a tab's mark by hand.

A screen decides a part's colours (`--st-tab-mark`, `--st-mine`, or the theme's own on a page that stays dark, such as the film room's bar and the meeting room) and where it sits (margin, flex, order, its own alignment, the grid, width, `display: none`). Its look is Showtime's. The World Reader loads no Showtime styles, so `reader/ui/reader.css` draws the three parts in the Reader's colours. On phones a page's top sections move to `.st-tabbar` (Chrome).

CI fails on a tab's role or `aria-selected` written by hand on the screens, a retired class name (`seg`, `tabsline` and the rest) in a class attribute, a class list call, a selector or a style rule, and a screen's style rule for one of the parts that sets more than its colours and its place (`.github/scripts/tabs_switches.py`).

## Table

Every list on the screens is `<st-table>`, built by `stTable()` in `showtime.js`. The game had 151 tables in 34 files, each drawn and dressed by its own screen under its own class names (the shared `tbl` and 30 more): the shared one scrolled sideways and took the names with it, 11 were wider than the window at 1,440, long lists ran 10,000 px down the page or were cut without a word, and a fix to one reached one table only (sanity check seed 402, K3). Build a table with the helper, never by hand:

```js
stTable('class="dense" data-key="roster"', `<tr><th class="l">Name</th><th>Age</th><th>Ovr</th></tr>`, rows, { noun: ["player", "players"] })
```

- `attrs`: the table's own attributes, as written on a tag. Its classes join the part's: `plain` for a few rows of words in a card, `dense` for heavy data, `big` for a table whose rows come in as it scrolls. `data-key` names it: its hidden columns and its search are kept by that name (by its column names when it has none).
- `head`: the head's rows as markup, `<tr><th>..</th></tr>`. A first row of cells that span columns names their groups. `""` for none.
- `body`: the rows as markup, `<tr><td>..</td></tr>`. A row with `class="group"` names the rows under it; `class="sub"` is a second line of the row above.
- `how`: `pin`, the columns from the left that stay in view when the table scrolls sideways (1, the name, unless said; 0 to 3); `text`, a table of words (its cells sit left and wrap, and a column of numbers says `num`); `foot`, the foot's rows (a total); `total` and `noun`, so the count says "400 of 15,307 players" when the screen shows fewer; `find`, the search (on by itself past 15 rows); `cols`, the column picker (on by itself from 8 columns; a right click on a column's name opens it too); `tools` and `end`, the screen's own controls at the start and the end of the table's bar; `empty`, what an empty table says; `hidden`, the hidden columns when the screen keeps them itself (in a saved view), told back with an `st-columns` event.

The head stays at the top and the pinned columns at the left as the box scrolls, and take a solid fill once it has. Numbers read from the right in tabular figures and words from the left with `class="l"`. Cells: `num`, `l`, `wrap` (its words wrap), `div` (a hairline before it), `tick` (a narrow column of ticks), `sort2` (a second sort). Every table sorts by itself: a click on a column's name sorts by it (numbers high to low first, words A to Z), a second click turns it round and a third puts the rows back as the screen drew them. Empty cells ("—") stay at the bottom, rows sort inside their group, a second line stays with its row, and a cell sorts by its `data-v` when it has one (else by its words). The sort is kept by the table's name while the page is open. A table whose screen sorts (a head with `data-sort` and `aria-sort`), a `big` table and a table the screen cut (`total`) are left to their screens, and `sort: false` keeps a table's order (a depth chart, a play log). Rows: `mine` (your own), `on` (the one picked), `kbd` (the keyboard's), `hi`. The search reads every row, keeps a group's name while a row under it matches, and Escape clears it. A table drawn again in the same step (a sort, a page) keeps its scroll, set again once the game has fitted its box (`stTableFitted`). Ticks never draw the page again: the screen keeps them and `stTableTicks(table, ids, { row, all, allOn, mark })` sets the boxes (and each row's `on`) in place.

A screen decides a table's colours with the tokens (`--st-table-fg`, `--st-table-fg2`, `--st-table-label`, `--st-table-hair`, `--st-table-zebra`, `--st-table-hover`, `--st-table-head`, `--st-table-pin`, `--st-table-fill`, `--st-table-ring`, `--st-table-mine`, `--st-table-on`, `--st-table-mark`) and sizes (`--st-table-size`, `--st-table-pad`, `--st-table-head-size`, `--st-table-head-pad`, `--st-table-max` for the box's height, `--st-table-min` for the table's width), a row's tint (`--st-row`), a cell's (`--st-cell`), a drawing in a cell (`--st-fill`, an image such as a bar) and a mark at a row's left edge (`--st-mark`). It also sets a cell's colour and weight, how its words wrap and sit, the cursor, a column's width and where the table sits. Its look is Showtime's. Every token is named in `showtime.css`, unset, so the part falls back to its own look until a screen sets one. The game fits every table's box to the window (`--st-table-fit`, `fitBoxes` in `app.js`), so a long list keeps its head in view. The World Reader loads no Showtime styles, so `reader/ui/reader.css` draws the part in the Reader's colours.

CI fails on a table's tags (`<table>`, `<thead>`, `<tbody>`, `<tfoot>`, `<caption>`, `<colgroup>`) or a script that makes a table's parts, an `<st-table>` written by hand, a retired class name (`tbl`, `grouprow`, `tsec`, `pickcol`, `sorted-2`, `sorted-asc`, `sorted-desc`) in a class attribute, a class list call, a selector or a style rule, and a screen's style rule for the table or its cells that sets more than its colours and its place (`.github/scripts/one_table.py`).

## Empty places

A place with nothing in it yet is `.st-none`, built by `stEmpty()` in `showtime.js`. The game had 413 hand-written empty lines in 58 files under 22 class names: some said what fills them and when, most were one bare line, and none had a way to the place that fills them (sanity check seed 402, K4). Build one with the helper, never by hand:

```js
stEmpty("", "No saved searches.", "Build one in the player finder and press \"Watch\".", { label: "Open the player finder", screen: "finder" })
```

- **What** (the bold line): what is empty, in words. Markup, so escape the game's text in it.
- **When** (the quieter line): when it fills. Left out when there is nothing true to say.
- **Go** (the button): the way to the place that fills it. `{ label, screen, args }` links to a screen; `{ label, act, data }` is a button the screen handles (`data` becomes `data-` attributes); a string is markup already built. Left out when there is no such place.
- `attrs`: the part's own attributes, as written on a tag. Its classes join the part's: `small` for a card's corner or a table's cell.

A screen decides its colours (`--st-none-fg` for the bold line, `--st-none-fg2` for the quieter one) and where it sits (margin, grid, align-self, width). Its look is Showtime's. In a table with no rows, hand it to the table: `stTable(..., { empty: stEmpty("", "No offers yet.") })`. The World Reader loads no Showtime styles, so `reader/ui/reader.css` draws the part in the Reader's colours.

CI fails on a retired class name (`empty`, any name ending in `-empty`, `ver-none` and its kin) in a class attribute, a class list call, a selector or a style rule, on `class="st-none"` written by hand, and on a screen's style rule for the part that sets more than its colours and its place (`.github/scripts/one_empty.py`). `empty` stays on a slot that has nobody in it (`tr-slot`, `sb-plate`, `pl-row`), and `st-empty` is the table's own row.

## Using it in other apps

The pieces map onto any app that has a star item and a live moment.

| Draft room | Recipe app | Heavy program (analytics, admin, finance) |
| --- | --- | --- |
| Hero with player name | Hero with the dish name and its color | Hero with the project or account |
| Poster shelf of prospects | Shelf of recipes by mood | Shelf of recent reports |
| Big board rows | Ranked favorites | Ranked items, alerts |
| Live pick feed | Step-by-step cooking timeline | Job or event log |
| On-the-clock timer | Cooking timer for the current step | Running task with progress |
| Trade sheet with ledger | Ingredients sheet with totals | Approve-or-reject sheet with two sides |
| Combine tiles | Nutrition tiles | KPI tiles |
| Trait bars | Taste profile bars | Usage or health bars |
| The pick reveal | "Dinner is ready" | "Release shipped" |

For heavy programs: use a `dense` table, `fill-1` rows and the light theme if people stare at it all day. Keep the hero small and the room off on data screens; save them for the overview.

## Drop it in

One file holds the look: `showtime.css` (tokens plus components). Link it, add the Archivo font, set `class="st"` on `<body>`, then set `--accent` and `--accent-2` per item. A page with menus also loads `showtime.js`.
