# Menu

The dropdown, `<st-menu>`, built by `stMenu(attrs, items, value)` in `showtime.js`. It works as a `<select>` does, with Showtime's look and keys.

- Default 32px, beside `.st-btn.small`. `.small` (26px) for toolbars and table cells, `.large` (40px) for forms, `.quiet` with no fill for a header or a line of text.
- Groups (`{ group, items }`) get a small capital label. A choice marked `off` shows but can't be picked; `tip` is its hover text.
- More than 12 choices open with a search box. Letters jump to a choice; Escape closes.

On the screens, never write `<st-menu>` or `<select>` by hand: CI fails on both.

Needs: `showtime.css`, `showtime.js` before the page's own scripts, and Archivo from Google Fonts.
