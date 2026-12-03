# Tabs

A page's sections and its choices: tabs, the switch and the toggle, built by `stTabs`, `stSwitch` and `stToggle` in `showtime.js`, and chips for filters.

- `stTabs`: a page's sections, words on a hairline with the pick underlined in `--st-tab-mark`. `.large` over a page, `.sub` the second row as pills, `.inline` in a head that draws its own line. On phones move the top sections to `.st-tabbar`.
- `stSwitch`: one of a few choices, segments with hairline borders and the pick on a fill. `.small` for tables and toolbars, `.block` the full width, `.stack` long choices one a line, `.mine` the pick in `--st-mine` when the call is your own.
- `stToggle`: one thing on or off, a knob with its words. `.row` a full-width line in a list, `.small` for tables and toolbars.
- `.st-chips`: filters you can stack, in a line that scrolls sideways. Pressed chips invert to `fg`.

On the screens, never write a tab's role, `aria-selected` or an old row's class name by hand, and never dress a part beyond its colours and its place: CI fails on each.

Needs: `showtime.css`, `showtime.js` before the page's own scripts, and Archivo from Google Fonts.
