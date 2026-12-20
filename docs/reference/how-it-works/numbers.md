# Numbers and money on the screens: how it works today

Checked against main 5c8c2eb plus UI lane L6's "one number helper" on 2026-12-20, before it merged.

Paths are relative to `app/ui/`. The screens' dates have their own helper (`dates.js`, [dates.md](dates.md)); this page is its sibling for numbers.

## Quick answers

- Where does a number become text on a screen? In one file, `numbers.js`, loaded right after `dates.js` (`index.html`). Before it, 24 `toLocaleString()` calls wrote in the computer's own format and 11 in "en-US", and eight screens kept a money helper of their own, so on a Mac set to a European format one screen read "1.250" and the next "1,250", and one contract read "$450k", the next "$450K".
- Which form does a count take? "1,250" and "12.5": a comma between thousands and a point before decimals on every computer (`numText(v, digits)`, `Intl.NumberFormat("en-US")` kept once per number of decimals). A figure that rounds to nothing reads "0", never "-0".
- Which form does money take? Short on rows, cards, tiles and charts (`money(v)`): "$8,500" under $10,000, "$450K", "$12.5M", "$1.25B"; a loss "-$1.2M", and with `{ sign: true }` a gain "+$1.2M". It moves up a step once the rounded value would read 1,000, so $999,600 is "$1.0M", never "$1000K" (`stepped`). Every dollar where it counts (`moneyFull(v, digits)`): "$1,250,000" on a high school's budget lines and the booster club's account, "$0.12" with cents on the live talks' spend.
- Which form does a crowd take? `countShort(v)`: "8,500", "45K", "1.2M" (a player's followers, a recruit's following).
- What does a missing value show? "" from every helper, so each screen keeps its own mark for one ("-", "–", "—"): the cap sheet's `foM`, the boards' `bdMoney`, the coaches desk's `cdMoney` add theirs around `money`.
- Does the game's own text use the same forms? Mostly: its money lines write "$1.2M" and "$450K" too, but each lane keeps its own copy in Rust (`lane_people.rs`, `lane_ratings.rs` and others), some with two decimals ("$1.25M") and some stepping to "K" at $1,000. The screens' helper doesn't change text the game sends.
- What keeps it one helper? CI's "Every number comes from the one helper" (`.github/scripts/one_number_helper.py`): it fails on a `toLocaleString` or `Intl.NumberFormat` anywhere in the screens, a "$" put before a figure a screen rounded or scaled, and a figure scaled by a thousand, a million or a billion with a K, M or B after it. Left alone: `numbers.js`, Showtime's own `showtime.js` (the design system's file, kept the same as `ui/showtime/showtime.js` and loaded without the game's helpers; it writes "en-US" too), the What's new text and the 3D view's library.

## The forms

| Function | Example | Used for |
|---|---|---|
| `numText(v)` | "1,250" | Counts, crowds, seats, students, totals, table cells |
| `numText(v, 1)` | "12.5" | Rates and figures with decimals |
| `money(v)` | "$450K", "$12.5M" | Contracts, budgets, NIL, club values, ticket prices |
| `money(v, { sign: true })` | "+$1.2M" | Operating income and other changes |
| `moneyFull(v)` | "$1,250,000" | A budget line or an account to the dollar |
| `moneyFull(v, 2)` | "$0.12" | The live talks' spend |
| `countShort(v)` | "45K", "1.2M" | Followers |
