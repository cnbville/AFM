# Table

Every list: `<st-table>`, built by `stTable(attrs, head, body, how)` in `showtime.js` (README, "Table"). Words on the left and numbers on the right in tabular figures, hairline rules, quiet uppercase heads. The head and the pinned name column stay in view as the box scrolls. Past 15 rows it has a search and a count; from 8 columns, a column picker (a right click on a column's name opens it too).

- `attrs`: its classes join the part's. `.plain` for a few rows of words in a card, `.dense` for heavy data screens, `.big` for rows that come in as it scrolls.
- `how.pin`: the columns that stay put, 1 (the name) unless said. `how.text`: a table of words. `how.total` and `how.noun`: the count says "400 of 15,307 players".
- Rows: `.group` names the rows under it, `.sub` is a second line of the row above, `.mine` your own, `.on` the one picked.
- Sorting: a click on a column's name sorts it, high to low for numbers and A to Z for words; click again to turn it round, a third time to put the rows back. A cell's `data-v` is what it sorts by when its words aren't. `how.sort: false` keeps the screen's order. A head with `data-sort` is sorted by its screen instead.
- Cells: `.l` a word on the left, `.num` a number on the right, `.wrap`, `.div`, `.tick`.

On the screens, never write a table's tags, an `<st-table>` or an old table's class name by hand, and never dress the table beyond its colours and its place: CI fails on each.

Needs: `showtime.css`, `showtime.js` before the page's own scripts, and Archivo from Google Fonts.
