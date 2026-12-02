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
- Corners grow with size: pills 7px, buttons 16px, rows 22px, panels 28px, sheets 32px, tabs fully round.
- Shadows are deep and soft (`shadow-card`, `shadow-float`), because the ground is dark.

## Motion

- Easing `--ease: cubic-bezier(.2,.8,.2,1)` for almost everything; `--ease-pop` for things that drop in.
- Entrances rise 24px and fade, staggered by 60ms.
- Rooms drift over 22-34s. Accent changes fade over 1s.
- Everything respects `prefers-reduced-motion`.

## Components

All classes start with `st-`. Put `class="st"` on the page body for the base styles.

Surfaces: Glass, Room. Showcase: Hero, Poster, Card, Moment. Live: NowCard, Banner, Sheet. Data: Row, Feed, Numbers, Meter, Table. Navigation: Tabs, Chrome. Status: Pill, Loading, Error. Actions: Button, Menu.

## Loading and errors

A page shows its own state in its own place, never in a toast over another page (sanity check seed 402, K5).

- **Loading** (`.st-loading`): what is loading as a label, the word and the seconds, and a short moving bar. Show it only once a page has taken longer than a blink (AFM waits 250 ms), so a quick page never flickers.
- **Error** (`.st-error`): a thin `live` rule down its left side, what didn't open as a label, one bold line, the reason in plain words, and the ways on: try again, go back, report it.

```html
<div class="st-loading" role="status"><span class="st-label">Trends</span><b>Loading · 0:07</b><div class="st-bar"><i></i></div></div>
<div class="st-error" role="alert"><span class="st-label">Trends</span><b>This page didn't open</b><p>No such player.</p>
  <div class="st-actions"><button class="st-btn small primary">Try again</button><button class="st-btn small glass">Back</button></div></div>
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

For heavy programs: use `.st-table.dense`, `fill-1` rows and the light theme if people stare at it all day. Keep the hero small and the room off on data screens; save them for the overview.

## Drop it in

One file holds the look: `showtime.css` (tokens plus components). Link it, add the Archivo font, set `class="st"` on `<body>`, then set `--accent` and `--accent-2` per item. A page with menus also loads `showtime.js`.
