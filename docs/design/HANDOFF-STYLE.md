# AFM style handoff (for the outside design team: Rive, Figma)

Written 2026-12-19 for Cain, so the design team does not have to look the style up again. Every value below was read from the app's own files on that day (commit `4bc9be7`). If a value here and the file disagree, **the file wins**; the check commands at the end find drift fast.

Rule for anything animated: **the game decides, Rive only draws what the game says** (the screen fills the file's view model from `Game::call`; the file sends events back as commands). A Rive file never owns a number, a name or an outcome.

## 1. The look in one paragraph

AFM is calm, dense and luxurious: a dark room, hairline-edged panels, ivory text, one gold for what is yours or what a building adds, amber only for what is slipping or wrong. Big numbers are condensed, labels are small spaced capitals, nothing bounces unless a real event happened. It should read like a broadcast truck and a front office at night, never like a generic dashboard, a mobile game or a SaaS template.

There are four "looks" in the app. Screens say which one in the first comment of their CSS file.

| Look | Where | Feel |
| --- | --- | --- |
| **Press Box** | Almost every data and management screen (Capital, Ground, Data, game plan, squad boards, talks, schedule, calendar, You page, team page, Home slides B and C) | Dark raised panels on hairlines, ivory text, one gold, amber for trouble. **This is the default look. Use it unless told otherwise.** |
| **Showtime base** | Heroes, player pages, the draft room, the frame (sidebar, top bar) | Streaming-TV look: near-black room, the team's own two colours as light (`--accent`, `--accent-2`), frosted glass, huge outlined numerals |
| **Broadcast** | Depth chart, needs map, Home slide A | A night stadium scene, dark in both themes |
| **Pregame** | Opening screen, Load game, the six new-career steps | FM-style graphite with one floodlight amber (`#f0b44c`), always dark, no theme switch |

## 2. Colour

### 2.1 Showtime tokens (the base for every look)

Source: `app/ui/showtime.css` (`:root`, then `:root[data-theme="light"]`); mirror in `ui/showtime/tokens.json` and `ui/showtime/showtime.css`. Dark is the main theme; light is opt-in with `data-theme="light"` on `<html>`.

| Token | Dark | Light | Use |
| --- | --- | --- | --- |
| `--ground` | `#07080b` | `#f5f5f7` | The page |
| `--raised` | `#121419` | `#ffffff` | Cards and panels on the page |
| `--lift` | `#1c1f27` | `#ebecf0` | Tiles inside a card, menu lists |
| `--fill-1` | `rgba(255,255,255,.06)` | `rgba(0,0,0,.04)` | Quiet fill: stat tiles, rows at rest, chips |
| `--fill-2` | `rgba(255,255,255,.14)` | `rgba(0,0,0,.07)` | Controls, pills, meter tracks, the picked row |
| `--fill-3` | `rgba(255,255,255,.22)` | `rgba(0,0,0,.12)` | Hover of a fill-2 control, the picked pill tab |
| `--glass` | `rgba(255,255,255,.075)` | `rgba(255,255,255,.62)` | Frosted panel, always with a blur behind |
| `--hair` | `rgba(255,255,255,.10)` | `rgba(0,0,0,.08)` | The 1px line on everything |
| `--edge` | `rgba(255,255,255,.14)` | `rgba(0,0,0,.10)` | A stronger edge: focus, open menus, glass |
| `--scrim` | `rgba(0,0,0,.5)` | `rgba(20,20,26,.32)` | Behind a sheet |
| `--chrome` | `rgba(12,13,17,.72)` | `rgba(250,250,252,.72)` | Sidebar, top bar, hover cards (blurred) |
| `--fg` | `#f4f5f7` | `#0b0c0f` | Main text |
| `--fg2` | `#b1b6c0` | `#4a4f59` | Secondary text |
| `--fg3` | `#7c818c` | `#6b707a` | Labels, hints |
| `--on-fg` | `#08090c` | `#ffffff` | Text on an `--fg` fill (the primary button) |
| `--live` | `#ff375f` | `#e0244b` | Happening now, errors, "down" deltas |
| `--good` | `#30d158` | `#1a8f3f` | Positive, "up" deltas, a toggle that is on |
| `--gold` | `#ffd60a` | `#a67c00` | Grade, yours, warning |
| `--accent` | `#a71930` | `#a71930` | The subject's colour (the game sets it per team at run time, `app/ui/app.js` line 262) |
| `--accent-2` | `#322f2b` | `#322f2b` | The subject's second colour |

Text on a hero, poster or room is always white (`#fff` or `#f4f5f7`) because those surfaces are dark in both themes.

### 2.2 The Press Box palette

Press Box screens do not invent colours. Each screen sets a small token set on its own root class, read from the same few values. The values below are the ones in use today (sources in section 9).

| Role | Dark | Light | Use |
| --- | --- | --- | --- |
| **Panel** | `#101217` | `#ffffff` | A Press Box panel: dark, a touch darker than `--raised` |
| **Ivory** (text, pips, "on" marks) | `#e8e6e0` (Capital) or `--fg` `#f4f5f7` | `#1d2026` (Capital) or `--fg` | Main text on a panel. Warm ivory for text that is meant to feel like paper; `--fg` for everything else |
| **Warm text** (headings of a block, hot items) | `#e8dcc0` (`--sl-warm`) | `#6f5418` | A sand-coloured heading, "warm" heat |
| **Gold, the one accent** | `#f1be48` | `#a67c00` | What is yours, the picked row, the tab line, the focus ring, heat, what a building adds |
| Gold wash | `rgba(241,190,72,.14)` bg, `.06` soft, `.10` fill | `rgba(166,124,0,.12)` etc. | Gold chip backgrounds and selected rows |
| Gold ring | `rgba(241,190,72,.45)` | `rgba(166,124,0,.5)` | 1px ring round a gold chip or card |
| **Amber, for slipping** | `#f0a35e` (`--sl-bad`, `--dp-bad`, `--sb-bad`) | `#b5541c` | Low, behind, wrong. Never decoration |
| Amber, Capital and Ground | `#ffb340` (`--cp-amber`, `--grd-amber`) | `#b9771a` | The same job on those screens |
| Amber wash | `rgba(240,163,94,.12)` to `.14` bg, `.55` bar | `rgba(181,84,28,.10)` | Amber chip backgrounds and bars |
| **Good** | `#8fd19e` (`--sl-good`) | `#1a8f3f` | A calm green, used rarely and only for a real positive |
| Cool grey | `#b1b6c0` (`--sl-cool`) | `#5b616c` | Cold heat, neutral numbers |
| Text 2 / 3 / dim / faint | `#d4d7dd` / `#9a9fa9` / `#8a8f9a` / `#6b707a` | `#2c3038` / `#4f545e` / `#5b616c` / `#6b707a` | Steps of quiet text |
| Panel line | `rgba(255,255,255,.06)` | `rgba(0,0,0,.07)` | A row divider inside a panel |
| Row, soft, hover, chip | `.045`, `.03`, `.05`, `.06` white | `.06`, `.03`, `.04`, `.05` black | Fills at rest and on hover |
| Track, track dim | `rgba(255,255,255,.22)`, `.08` | `rgba(0,0,0,.16)`, `.07` | Bar tracks, hairline tick marks |
| Sheet / scrim | `#12141a` / `rgba(4,5,7,.62)` | `#ffffff` / `rgba(20,20,26,.38)` | A modal sheet and what is behind it |
| Map sea / blank / away | `#0b0d12` / `#171a21` / `#12141a` | `#e8ebf0` / `#dde1e8` / `#eceff3` | Ground's map |
| Map you / rival | `#2f6fff` / `#f07a1c` | `#1f55d6` / `#c25b0c` | The only saturated colours in the app: your signal and your rival on the map |
| Rating scale | `#f4efe9` (`--rate-lo`) to `#c8102e` (`--rate-hi`) | same | White at the bottom of the scale, deep red at the top, the same on every team's page |

When to use each:

- **Gold** means "yours" or "this is what it adds" or "the pick". One gold per screen region. If two things are gold, one of them is wrong.
- **Amber** means something is slipping, low, behind or wrong. If everything is amber, nothing is. Never use it for "warning decoration" or buttons.
- **Ivory / `--fg`** carries the text. Do not use pure white on panels; pure white (`#fff`) is only for text on heroes, posters and rooms.
- **`--live` red** is only for "now", errors and falling numbers. **`--good` green** is only a toggle that is on or a real positive.
- Bars are **monochrome** (ivory or `--fg` at about `.32` to `.55` white on a `.08` track). Gold bar `rgba(241,190,72,.75)` marks your own line. Amber bar `rgba(240,163,94,.55)` marks the low one.
- Colour never carries meaning alone. Pair it with a word, a mark or a position.

**Known drift (be aware, do not "fix" in your files):** the same role has two or three values today. Gold is `#f1be48` on Storylines, game plan and squad boards, `#ffd60a` (Showtime's `--gold`) on Capital and in the base tokens. Amber is `#f0a35e` on Storylines, game plan and squad boards, `#ffb340` on Capital and Ground, `#f0b44c` on Pregame. For new design work use **gold `#f1be48` and amber `#f0a35e`** (the Press Box core), and say so in your file. A single-gold/single-amber cleanup would be an app change, not yours.

### 2.3 Warm film room (data screens)

Data screens sit on a "warm film room": `app/ui/app.css` `:root`. Table hairlines are warm, not white.

| Token | Dark | Light |
| --- | --- | --- |
| `--warm-glass` | `rgba(28,22,18,.82)` | `rgba(255,251,246,.92)` |
| `--warm-hair` | `rgba(255,214,170,.09)` | `rgba(80,50,20,.10)` |
| `--warm-zebra` | `rgba(255,220,180,.025)` | `rgba(120,80,30,.035)` |
| Table head and pinned column | `color-mix(in oklab, #121419 92%, #2a1a10)` | same mix on `--raised` |

Backdrop (`.film::before`): radial of the team's `--accent` mixed 30% into `#3a2210` at top-left, `--accent-2` 22% into `#2a1a0c` at top-right, over a vertical `#120d0a` to `--ground` fade at `.9` opacity. Light: the same radials at 14% and 9% over `#f8f4ef` to `--ground`.

## 3. Type

One family, **Archivo** (variable: width 62 to 125, weight 100 to 900, by Omnibus-Type, SIL Open Font License 1.1), shipped inside the app: `app/ui/fonts/archivo-latin.woff2`, `archivo-latin-ext.woff2`; `@font-face` in `app/ui/app.css`; stack `--font-sans: "Archivo", ui-sans-serif, system-ui, -apple-system, "Segoe UI", sans-serif`. Google Fonts axis string if you need it: `Archivo:wdth,wght@62..125,400..900`. In Figma use Archivo with the width axis (Expanded / Normal / Condensed) or the nearest static widths; in Rive embed the variable file or the static cuts you export from it.

**Three widths is the trick. Use all three.**

| Width | CSS | Use |
| --- | --- | --- |
| Wide | `font-stretch:120%` to `125%`, 800, tracking `-.01em` | Brand, page titles (`.h1` 28px / 120%, `.sl-h1` 28px / 125%), hero names in a room |
| Normal | 100% | Names, body, table text |
| Condensed | `font-stretch:68%`, 800 to 900 | Every big number: timers, ranks, KPIs, stat tiles, row numbers, jersey and step numerals |

Sizes and weights in use:

| Role | Size / weight / extras | Source class |
| --- | --- | --- |
| Page title | 28px, 800, wide 120 to 125%, `-.01em` to `-.02em`, line 1.05 | `.h1`, `.sl-h1` |
| Smaller page title | 22px to 26px, 800, `-.01em`, line 1.1 | `.grd-top h1`, `.cc-top h1` |
| Hero title | `clamp(52px, 8.6vw, 128px)`, 800, line .88, `-.04em` | `.st-hero h1` |
| Now-card title | `clamp(26px, 3.8vw, 48px)`, 800, wide 125%, line .95 | `.st-now h1` |
| Panel title | 15px, 700 (17px, 800 on Capital panels) | `.panel > h2`, `.cc-pb h2` |
| Row name | 13px to 15px, 700 | table and row names |
| Body | 14px (`body.st`), 13px to 13.5px in panels, line 1.4 to 1.45 | `body.st`, `.cc-note` 12.5px |
| Small / sub | 12px to 12.5px, `--fg2` or `--fg3` | `.sub`, `.small` |
| **Label** | 11px (10px to 10.5px in tight places), 700, uppercase, tracking `.14em`, `--fg3` | `.st-label`, `.cc-lab`, `.side .sec` |
| Table cell | 13px dense (15px default), tabular figures | `--st-table-size` |
| Table head | 10.5px, 700, uppercase, tracking `.1em`, `--fg3` | `--st-table-head-size` |
| Big stat | 24px 800 (tiles), 26px condensed (KPIs), 32px condensed (tiles), 40px condensed (`.sl-num.big`), 54px outlined row number | `.tp-tiles b`, `.st-kpis b`, `.st-tiles b` |
| Timer | `clamp(56px, 7vw, 84px)`, condensed 800, line .85 | `.st-timer b` |
| Giant outlined numeral | condensed 900, line .8, transparent fill, 2px stroke at 22% of `--fg` | `.st-outline` |

Rules: numbers are always **tabular** (`font-variant-numeric: tabular-nums`). Labels are always small capitals with wide tracking. Hero names tighten to `-.04em`. Never use another family. Never use italic for emphasis (use weight or `--fg`).

## 4. Space, radii, borders, shadows

**Spacing** (`--space-*`): 4, 8, 12, 16, 18, 24, 36, 56 px. Side gutter `--gutter: max(16px, min(4vw, 56px))`. Gap between panels: 18px (`--space-5`), 12px to 14px inside a Press Box page. Page padding in the app: `22px 26px 60px`, panels in a grid with 18px gap. Frame: sidebar `232px`, top bar `60px`.

**Radii:** 7px pills and badges (`--radius-xs`), 10px switches, menus and fields, 12px small buttons (`--radius-sm`), 16px buttons and table boxes (`--radius-md`), 22px rows and `.panel` (`--radius-lg`), 28px glass panels (`--radius-xl`), 32px sheets (`--radius-2xl`), fully round for tabs-as-pills, chips, search and icon buttons (`999px`). Press Box panels are 18px (Capital, Ground map) to 22px to 24px (`.sl .panel`). **Corners grow with the size of the thing.**

**Borders: almost never a border.** A 1px edge is drawn as an inset shadow so it takes no space: `box-shadow: inset 0 0 0 1px var(--hair)`. Stronger edge `var(--edge)`. A picked or yours item gets the same ring in gold at 45%. A gold-bordered note: `inset 0 0 0 1px color-mix(in oklab, var(--gold) 45%, transparent)`. A selected nav item: `inset 3px 0 0 var(--accent)` on the left.

**Shadows (deep and soft because the ground is dark):**

| Token | Value |
| --- | --- |
| `--shadow-card` | `0 18px 40px rgba(0,0,0,.45)` |
| `--shadow-float` | `0 30px 60px rgba(0,0,0,.6)` |
| `--shadow-sheet` | `0 40px 100px rgba(0,0,0,.7)` |
| `--shadow-glass` | `inset 0 1px 0 rgba(255,255,255,.2), 0 20px 50px rgba(0,0,0,.28)` |
| Press Box building | `inset 0 0 0 1px var(--hair), 0 14px 22px -18px rgba(0,0,0,.85)` |

**Blur** (`--blur-*`): 12, 22, 30, 40 px. Glass uses `blur(30px) saturate(1.7)`. Frosted chrome (sidebar, top bar, hover cards) `blur(22px or 30px) saturate(1.6 to 1.7)` over `--chrome`.

**Focus:** `3px solid var(--fg)`, offset 3px on the base; Press Box screens use a 2px gold ring (`outline: 2px solid var(--sl-gold); outline-offset: 2px`).

## 5. Motion

- **Easing:** `--ease: cubic-bezier(.2,.8,.2,1)` for almost everything. `--ease-pop: cubic-bezier(.2,.9,.25,1.2)` only for things that drop in (a banner).
- **Durations:** hover and colour change `.15s` to `.2s`; menu opens `.14s`; hover cards and context menus `.16s` to `.18s` (`st-rise`); fades `.3s`; sheets and big moments `.5s` (`st-up`); hero copy rises `.7s`, each line staggered **60ms** (`.06s`, `.12s`, `.18s`); toggle knob `.2s`; button hover scale `1.04` (`.98` on press) in `.18s`.
- **Entrances** rise 24px and fade (`st-rise`), staggered. **Slide-in feed rows** 14px down (`st-slide`, `.7s`). **Drop-in banner** 30px down at scale `.94` (`st-drop`).
- **Ambient light** drifts slowly: rooms 22s, 28s and 34s alternate loops (`st-drift`, blurred blobs, 90px blur, opacity `.7`). Sway of hero light rays 14s.
- **Loading** is a short 3px to 5px bar scanning left to right (`st-scan`, `1.1s` ease-in-out alternate). It only appears after **250 ms**, so a quick page never flickers. An action in flight dims its button to `.6`/`.8` and moves a soft line along its foot (`st-glint`, `1.1s`).
- **Pulse** (`st-pulse`, 1.6s) only for a live event.
- **Nothing bounces for attention except a real event** (a trade call, the timer, a live game).
- **Reduced motion:** the page honours `prefers-reduced-motion` and the app also sets `html.calm`; every animation drops to `.01ms` and runs once. Your Rive and Figma prototypes must have a still state for this.

## 6. Components

All Showtime components start with `st-`. Source: `app/ui/showtime.css`; behaviour and helper functions (`stTabs`, `stSwitch`, `stToggle`, `stTable`, `stMenu`, `stEmpty`, `stError`) in `app/ui/showtime.js`. Rules for building them live in `ui/showtime/README.md`. Screens never redraw a part; they set its colour tokens and place it.

### Cards and panels

- **Panel** (`.panel`): `--raised` fill, radius 22px, padding `16px 18px`, gap 12px, 1px hair inset edge. Title 15px 700 with a quiet 12px `--fg3` count on the right.
- **Press Box panel**: fill `#101217` (light `#ffffff`), radius 18px, padding `14px 16px`, 1px hair inset edge, gap 10px. A warning panel swaps the edge for amber at 45%.
- **Tile** (`.tp-tiles div`): `--raised`, radius 18px, padding `12px 14px`, a 24px 800 tabular number over an 11.5px `--fg3` caption.
- **Mini card** (`.tp-pc`): `--fill-1`, radius 16px, padding 14px, hair edge.
- **Glass panel** (`.st-glass`): `--glass`, 28px radius, 30px blur, `--edge` ring plus `--shadow-glass`. Only over a room, a hero or a photo, **never over plain grey**.
- **Feature card** (`.st-card`): 300px wide, 30px radius, `--raised`, a 190px coloured top in the subject's accent gradient with a faint giant numeral, a 24px title below.
- **Hover card** (`.peek`): 300px, 18px radius, `--chrome` with a 24px blur, 14px padding, hair ring, `--shadow-sheet`.
- **Sheet** (`.st-sheet`): 560px max, 32px top radius, 90% `--raised` with a 40px blur, a grab bar (40x5, `--fill-3`) on top.

### Buttons

| Kind | Look |
| --- | --- |
| Primary (`.st-btn.primary`) | `--fg` fill, `--on-fg` text, 16px radius, padding `13px 22px`, 16px 700. In the app `Continue` is `10px 20px`, 14px, 14px radius |
| Glass (`.st-btn.glass`) | `--fill-2`, text `--fg`, 18px blur; hover `--fill-3` |
| Small (`.st-btn.small`) | `8px 14px`, 13px, 12px radius |
| Icon (`.st-icon-btn`) | 44px circle (34px in the top bar), `--fill-2` |
| Press Box button (`.cc-btn`) | 11.5px 700 in `--fg`, `--fill-1`, 999px radius, hair ring, min height 28px (`.big` is 13px, min 40px); hover `--fill-2` |
| Hover / press | scale 1.04 / .98; disabled opacity .4 |

Only **one** primary button per view region. Amber is never a button colour. In Capital and Ground, the gold ring (2px, offset 2px) is the focus style.

### Badges, pills, tags, chips

- **Pill** (`.st-pill`): 11px 800, tracking `.04em`, 7px radius, `--fill-2`; `.good`, `.gold` (22% wash), `.live` (solid `--live` with a pulsing white dot).
- **Tag** (`.tag`): 11px 600, 999px radius, `--fill-1`, hair ring. `.gold` has a gold 70% ring and a 14% wash; `.due` is solid `--live` at 70%; `.soft` is text only.
- **Sidebar badge** (`.badge`): 18px high, 11px 800, `--fill-2`, round. `.quiet` has no fill.
- **Chip** (`.st-chips button`): 13px 600, hair border, round; picked is a full `--fg` fill with `--on-fg` text. Chips scroll sideways.
- **Pips** (`.cap-pips`): 9px squares, 2px radius, `--fill-2`; on = ivory, up = gold.
- **Stars**: gold, 12px, 1px tracking, empty stars `--fill-3`.

### Tables

`<st-table>` built by `stTable()`; never a bare `<table>`. Dense: 13px cells, `7px 10px` padding, 10.5px uppercase `--fg3` heads (tracking `.1em`), tabular numbers right-aligned, words left (`.l`). Hairline rule under each row (`--st-table-hair`; warm in data screens, `--sl-line` in Press Box). Zebra rows only on the warm tables (`--warm-zebra`); Press Box tables have **flat rows, no zebra**. Head and pinned first column stay in view and take a solid fill once scrolled. Hover tints the row (`--sl-hover`), your own row (`mine`) is a gold wash `rgba(241,190,72,.14)`, the picked row takes a 3px gold mark at its left edge. Group rows are 10.5px capitals. Long lists scroll in a box that fits the window; a search appears past 15 rows; a column picker past 8 columns.

### Tabs, switches, toggles, menus

- **Tabs** (`stTabs`): words on a hairline, 13.5px 600, `--fg2`, 22px between tabs; the picked one is `--fg` with a **2px line** in `--st-tab-mark` (accent, or **gold on Press Box**). `large` 15px; `sub` is a pill row on `--fill-1` with the pick on `--fill-3`.
- **Switch** (`stSwitch`): segments with hairline borders, 10px radius, 12.5px 600, min height 28px, the pick on `--fill-2`. `mine` shows the pick in gold.
- **Toggle** (`stToggle`): 30x18 track, 14px white knob, track `--fill-3` off and `--good` on, knob travels 12px in `.2s`.
- **Menu** (`<st-menu>`): 32px high, 10px radius, `--fill-1` with a hair ring, 13px 500; list on `--lift` with `--shadow-float`, 14px radius, 28px rows, a check mark for the pick, a search box past 12 choices. Never a native `<select>`.

### Bars and meters

- **Range bar** (`.rg`): the staff's read of a rating is a range, not a number. 6px track `--fill-2`, radius 6px, the range as a bar inside, a 12px 700 tabular number beside it (64px track + 46px number). "No staff read" is a dashed track; "your own estimate" is an outlined bar (`1.5px --fg2`). Exact truth only shows under the sandbox's truth switch, in gold.
- **Meter** (`.st-meter`): label, 8px track `--fill-2`, fill gradient `--accent` to `--fg` (Press Box: flat `--fg`, 5px to 8px), a right-aligned number. Estimated meters have a dashed track.
- **Bar row** (`.barrow`): `120px 1fr 54px`, 8px bar.
- **Sparkline**: 1.6px round line, gold for hot, sand `#e8dcc0` for warm, cool grey `#b1b6c0` for cold, with a faint gold wash under it.

### Page furniture

- **Sidebar**: 232px, `--chrome` with a 22px blur, 1px right hair; group heads are 11px capitals with `.14em`; items 13.5px 600, 7px 10px padding, 10px radius; current item `--fill-2` with a 3px accent bar on the left.
- **Top bar**: 60px, `--chrome` blur, 1px bottom hair; crumb 13px, date block 13px bold over 11.5px `--fg3`; the search is a round 240px field.
- **Hero** (`.st-hero`): full-bleed, 420 to 720px, the team's accent gradient, light rays, a giant outlined numeral at 16% white, white text. Heroes stay dark in both themes.
- **Feed** (`.st-feed`): 24px rank, 32px mark, name 14px 700, sub 12px; the current row on `--fill-2` with an `--edge` ring.
- **Mark** (`.st-mark`): rounded square, radius 26% of its size, team accent fill, white initials.

## 7. States

| State | Look |
| --- | --- |
| Rest | `--fill-1` on `--hair` |
| Hover | One step up: `--fill-1` to `--fill-2`, `--fill-2` to `--fill-3`; a row nudges 4px right; a poster scales 1.06 |
| Pressed / picked | `--fill-2` or `--fill-3`; the picked row also gets a gold wash and a 3px gold mark on its left edge; a tab gets its 2px line |
| Focus | 2px ring (gold on Press Box, `--fg` elsewhere), 2px offset. Never remove it |
| Disabled | Opacity `.4` to `.45`, no hover, the default cursor |
| Working | `.st-acting`: dimmed, a soft line moving along the foot, a second press does nothing; shown only after 250 ms |
| Loading (`.st-loading`) | A small label, the word and the seconds ("Loading · 0:07"), a 3px scanning bar. Never a spinner |
| Empty (`.st-none`, `stEmpty()`) | A bold 14px line saying what is empty, a quiet 13px line saying when it fills, and a button to the place that fills it |
| Error (`.st-error`) | A 3px `--live` rule down the left, a label, one bold 20px line, the reason in plain words, and ways on (try again, back, report). `small` for a panel or tab. **An error is never drawn as an empty place** |
| Slipping | Amber on the number or word, an amber 45% ring on the panel, never a fill |
| Yours | Gold: ring, wash, mark, or tab line |
| Estimated / unknown | Dashed track, outline instead of fill, `--fg3` text |

## 8. Do and don't

**Do**

- Start from Press Box: dark panels on hairlines, ivory text, one gold, amber only for slipping.
- Let hairlines do the structure. Prefer a 1px inset edge and space over boxes inside boxes.
- Make big numbers condensed and tabular; make labels small, spaced capitals.
- Use the three widths of Archivo. Wide for titles, condensed for numbers.
- Show data dense and calm: 12px to 13px body text, 7px row padding, no empty hero space on a data screen. Keep the hero small and the room off on data screens.
- Show the staff's reads as ranges and words, never exact hidden numbers.
- Design both themes (dark first, light is a real theme, not an afterthought) and a reduced-motion still.
- Give every state its place: loading, empty, error, working, disabled.
- Name each Rive input after the game's own fields and keep one name contract per scene.
- Use real football words and real football shapes (yard lines, gaps, formations) where a picture helps.

**Don't**

- No gradients on panels and buttons beyond the hero and the team accent, no neon, no glow on text, no drop shadows on dark panels beyond the tokens.
- No saturated fills in Press Box. The only saturated colours are the team's accent, your signal blue and your rival orange on the Ground map, and `--live` for "now".
- No second accent. No purple, no teal, no rainbow category colours; use ivory and grey steps.
- No pure white on panels and no pure black backgrounds (`--ground` is `#07080b`).
- No rounded-everything: corners grow with size, and most Press Box things are 12px to 22px, not pills.
- No emoji, no cartoon icons, no stock sports clip art, no generic SaaS dashboard cards, no "juvenile" decoration (Cain's word for early Rive padlock and card ideas).
- No font other than Archivo. No italics for emphasis. No ALL CAPS beyond the small labels.
- No bounce, shake, confetti or looping idle motion on a data screen. Motion is for a real event or a calm drift.
- No spinners and no toasts for page errors (a page shows its own state in its own place).
- No dollar figures on screens unless the game already shows them.
- No face photos (the game draws heads itself, `docs/design/faces.md`).
- Do not put a number the game does not own into a Rive file.

## 9. Source files (check for drift)

| What | File |
| --- | --- |
| Tokens, components, motion, reduced motion | `app/ui/showtime.css` (identical to `ui/showtime/showtime.css` except its first line, the Google Fonts import) |
| Token list in data form, with usage notes | `ui/showtime/tokens.json` |
| Design system rules, helpers and components | `ui/showtime/README.md`, `ui/showtime/examples/` |
| Helper functions (`stTabs`, `stTable`, `stMenu`, `stSwitch`, `stToggle`, `stEmpty`, `stError`) | `app/ui/showtime.js` (copy in `ui/showtime/showtime.js`) |
| Fonts | `app/ui/fonts/` (`README.md` has the licence), `@font-face` in `app/ui/app.css` |
| The frame, panels, range bars, warm film room, rating scale | `app/ui/app.css` |
| Press Box tokens (gold, amber, ivory, track and line steps, dark and light) | `app/ui/screens/storylines.css` (`.sl`), `app/ui/screens/gameplan.css` (`.dp`), `app/ui/screens/squadboards.css` (`.sb`) |
| Press Box on Capital and Ground (panel, ivory, amber `#ffb340`, map colours) | `app/ui/screens/capital.css`, `capitalcampus.css`, `ground.css` |
| Press Box on talks | `app/ui/screens/talk.css` |
| Press Box team page and tiles | `app/ui/screens/core.css` (search "Press Box", about line 720) |
| Home hero slides (Broadcast A, Press Box B and C) | `app/ui/screens/hero.css` |
| Pregame look (graphite and floodlight amber) | `app/ui/pregame.css` |
| Per-team accent at run time | `app/ui/app.js` (search `--accent`) |
| Style rules the CI enforces | `.github/scripts/css_vars.py`, `no_select.py`, `tabs_switches.py`, `one_table.py`, `one_empty.py`, `one_owner.py` |
| The design spec for screens | `docs/design/screens.md` |

Quick drift checks (run from the repo root):

```sh
# Did the token file change since this handoff? (commit 4bc9be7)
git log --oneline 4bc9be7..HEAD -- app/ui/showtime.css app/ui/app.css ui/showtime
# The Press Box golds and ambers in use
grep -rhoE "\-\-(sl|dp|sb|cp|grd)-(gold|bad|amber):[^;]+" app/ui/screens | sort | uniq -c
# Every colour token Showtime defines
sed -n '2,50p' app/ui/showtime.css
```

If any of those show a change, read the file and update this one in the same PR.
