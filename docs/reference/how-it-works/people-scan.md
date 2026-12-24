# The people's scan table: how it works today

Built over main 401b50a on 2026-12-21 (Cain's long loading screens), before it merged. The walks inside a day played checked over main 9488501 on 2026-12-23.

## Quick answers

- What is the scan table? One small row a person (32 bytes) beside the people list, in the list's order, holding the fields the screens' walks filter on (`world/scan.rs`, `Row`).
- Why? Each person is one block of about 1.6 KB (`Person`), so a screen asking one field of everyone ("committed to us?", "in the portal?") read the whole people list, about 1.5 GB on a full-size world; an 8 GB Mac read much of it back from swap.
- What is in a row? His id, high school, class, college, commitment, signing, draft year, stage, position, home state, stars and twelve yes/no flags: holds an offer, a pro career, in the portal, whispered, walk-on, visits, late, drafted, junior college, started last season, an NIL role, played last season (`Row::of`).
- Is it ever out of date? No. `World::people` is a `People` (`world/scan.rs`): it reads as the plain list, and every change to a person goes through it. `people[i]` taken to change marks row `i`; any other change (`iter_mut`, `push`, `retain`, a `&mut` to the whole list) marks every row. A read of the table (`People::scan`) reads the marked rows again first (`tests/scan.rs`, `the_table_holds_the_people_every_day`).
- Does it change any result? No. A walk that uses it still asks each man it lets through the walk's own question, in the people list's order, so it finds the same men (`World::people_where`; `tests/scan.rs`, `walks_find_the_same_men_with_the_table`). A row's test is only a necessary condition of that question.
- When is it used? Only by commands that play no days (`afm-game`'s `Game::call`, `scan::Use`): the screens and your own moves. The world's own steps, days played, a world built or opened and the live game walk everyone as before, so a day's changes never rebuild the table between two of its walks (`big::TIME`).
- When is it built? Right after a world opens or a career starts, and brought up to date after days play, while the people are still in memory (`Game::call`, `TABLE_FRESH`). Otherwise the first walk that needs it builds it.
- Is it saved? No. A world file holds the people as before (`save.rs`, `in_parts`); a load starts a new table.
- What does it cost? 32 bytes a person, about 34 MB on a full-size world, and one walk of everyone after each Continue.
- Which walks read it? The class counts and offers out (`counts::class`, `class_members`, `offers_out`, `places_next`), the NIL starters' medians and bid lifts (`recruiting::fresh_medians`, `bid_lifts`, `college_men`, `class_outlook`), the college market (`nil_bid::Market::new`), the people coming to you (`persona/coming.rs`), the legacy strip's state tops and drafted counts (`legacy/college.rs`, `state_top`, `position_counts`), Home's drafted men (`crates/afm-game/src/lane_core/hero.rs`, `drafted`), Find's search pool and teammates (`crates/afm-game/src/lane_find/college.rs`, `fields.rs`), your personnel staff's watch list (`scouting/dept.rs`, `watch`), the desk's board seed and class places (`front_office/college.rs`, `seed`; `class_places.rs`, `read`), the portal desk's entrants and whispers and the class ranks (`crates/afm-game/src/lane_frontoffice/college.rs`), and squad needs' commitments (`needs.rs`, `map`). The kept lists of college men, signees and pros read the rows for the men they haven't seen yet (`kept.rs`, `kept_college`, `kept_signees`, `kept_pros`; `World::scan_rows`).
- What if a program or state number doesn't fit its field? Then every walk reads everyone, as before (`World::people_where`: under 65,535 programs and 255 states).

## A screen's hold keeps the paid lines too

A screen's NIL hold (`recruiting::NilKept::screen`: the college desks, the cap board, Home and Find) also keeps every program's July paid line and bids for the whole screen (`PaidScope`), so a recruit's rival offers read each rival's class plan once, not once a recruit. The hold borrows the world, so the values are what a fresh read gives (`PaidMemo`).

## What it does not cover

- Walks that read a program's roster man by man (each program's class plan and paid line, `class_plan`, `PaidLine::read`, `ahead_of_recruit`) still read those men: the recruiting board prices each board recruit's rival offers from every rival's roster.
- Find still reads each man its pool lets through (his ratings, file and film).
- Walks inside the world's own steps (a day played) do not read it. Those keep to one walk a step, not one a school or a player: the visit cuts (`infractions/case.rs`, `officials_since`) and who joined your class in the last month, for each recruit's fact sheet (`folk/claims/mod.rs`, `Reader::joined`, off the kept days, `World::kept_days`).

## Where the knobs are

- The row's fields and flags: `world/scan.rs`, `Row`, `Row::of`.
- Which commands read it: `crates/afm-game/src/lib.rs`, `Game::call`, `big::TIME`; built at once after `TABLE_FRESH`.

## Related pages

- [saves.md](saves.md): the people in files.
- [recruiting.md](recruiting.md): the NIL medians, kept lists and paid lines.
- [counts.md](counts.md): the class counts.
