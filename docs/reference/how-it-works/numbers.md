# Numbers and money on the screens: how it works today

Checked against main 5c8c2eb plus UI lane L6's "one number helper" on 2026-12-20, before it merged; the game's own text checked against main e91554a plus "one number helper for the game's text" on 2026-12-20.

Paths are relative to `app/ui/`. The screens' dates have their own helper (`dates.js`, [dates.md](dates.md)); this page is its sibling for numbers.

## Quick answers

- Where does a number become text on a screen? In one file, `numbers.js`, loaded right after `dates.js` (`index.html`). Before it, 24 `toLocaleString()` calls wrote in the computer's own format and 11 in "en-US", and eight screens kept a money helper of their own, so on a Mac set to a European format one screen read "1.250" and the next "1,250", and one contract read "$450k", the next "$450K".
- Which form does a count take? "1,250" and "12.5": a comma between thousands and a point before decimals on every computer (`numText(v, digits)`, `Intl.NumberFormat("en-US")` kept once per number of decimals). A figure that rounds to nothing reads "0", never "-0".
- Which form does money take? Short on rows, cards, tiles and charts (`money(v)`): "$8,500" under $10,000, "$450K", "$12.5M", "$1.25B"; a loss "-$1.2M", and with `{ sign: true }` a gain "+$1.2M". It moves up a step once the rounded value would read 1,000, so $999,600 is "$1.0M", never "$1000K" (`stepped`). Every dollar where it counts (`moneyFull(v, digits)`): "$1,250,000" on a high school's budget lines and the booster club's account, "$0.12" with cents on the live talks' spend.
- Which form does a crowd take? `countShort(v)`: "8,500", "45K", "1.2M" (a player's followers, a recruit's following).
- What does a missing value show? "" from every helper, so each screen keeps its own mark for one ("-", "–", "—"): the cap sheet's `foM`, the boards' `bdMoney`, the coaches desk's `cdMoney` add theirs around `money`.
- Does the game's own text use the same forms? Yes. Mail, news, notes, reports, the season page and talk cards write every figure through `crates/afm-engine/src/numbers.rs` (`afm_engine::numbers`), with the screens' rules: `num` and `num_text` ("1,250"), `money` ("$8,500", "$450K", "$12.5M", "$1.25B"), `money_signed` ("+$1.2M"), `money_full` ("$1,250,000") and `count_short` ("45K"). Before it about thirty lanes kept a copy of their own in Rust, some writing "$1.25M" with two decimals and some stepping to "K" at $1,000 where the screens step at $10,000.
- Are the two helpers really the same? Both are held to one table of cases, `crates/afm-engine/data/number_forms.json`: the Rust side in `numbers.rs`'s own test, the screens' side in CI's `node .github/scripts/number_forms.js`. Rounding is half up: a size on its exact value, as the screens' `toFixed` rounds it ($12,450,000 is "$12.4M", since 12.45 is stored a hair under), a figure on its shortest form, as `Intl.NumberFormat` does (12.45 with one decimal is "12.5"). Change one helper and the table, or CI fails on the other.
- How does a talk say money? `money_said` and `count_said`, at the same sizes in words, because a person says them and the talks' number check (`live_talk/filter.rs`, `numbers`) reads "million", never "M": "$8,500", "$450,000", "$12.5 million", "$1.25 billion", "1.2 million followers". News prose that already said "million" keeps it the same way (a buyout, the salary cap, a pledge). A deal's terms in a talk (`persona/terms.rs`, `money_words`) and a fine say every dollar (`money_full`, "$2,750,000"), at the table's step for a deal ($50,000 past a million). Your own contract as people say it keeps the second decimal, "$5.65 million" (`money_deal`), since one would make it $5.7 million.
- What keeps the game's text on its helper? CI's "Every number in the game's text comes from its helper" (`.github/scripts/one_number_text.py`): in `afm-engine` and `afm-game` it fails on a "$" put before a format placeholder or glued on by hand, a placeholder with K, M, B, "million" or "billion" after it, and thousands grouped by hand. Left alone: `numbers.rs`, tests, `debug.rs`, the live talks' own cost checks (`live_talk/checks/`) and the game crate's measuring programs (`src/bin/`). The tools (`afm-tools`) and the World Reader app keep their own forms: developers read them.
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

## The game's own text

| Function | Example | Used for |
|---|---|---|
| `numbers::num(n)` | "1,250" | Counts in text: crowds, students, players |
| `numbers::num_text(v, 1)` | "12.5" | Figures with decimals |
| `numbers::money(v)` | "$450K", "$12.5M" | Notes, news lines, mail, reports, rows the game sends as text |
| `numbers::money_signed(v)` | "+$1.2M" | A change either way |
| `numbers::money_full(v, 0)` | "$1,250,000" | A fine, a pool, a deal's terms in a talk |
| `numbers::money_said(v)` | "$450,000", "$12.5 million" | What a person says, and news prose in words |
| `numbers::money_deal(v)` | "$450,000", "$5.65 million" | A sum in your own contract, said or written in a letter |
| `numbers::count_short(v)` | "45K", "2.3M people" | Followers on a file, a market's people |
| `numbers::count_said(v)` | "1.2 million" | Followers in what a person says |
