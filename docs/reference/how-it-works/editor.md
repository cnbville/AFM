# The in-game editor: how it works today

The growth table's kept read (`growth::cached`) checked over main 0bc974ea on 2026-12-27, before it merged.

Checked against main at 5036657 on 2026-12-20 (edits reach the game's kept reads at once; the note on his page).

## Quick answers

- What is it? A switch in Settings that gives every player's page an Editor tab: type over any number on any player for your own A/B tests (`world/editor.rs`, `Editor`, `apply`; `app/ui/screens/editor.js`). It is not sandbox mode: sandbox lifts your own limits and shows the truth but never changes a player ([sandbox.md](sandbox.md)).
- Is it on by default? No. `Editor::on` is false on every career; it loads off from an older save (`#[serde(default)]` on `Career::editor`, `world/seat.rs`).
- What happens the first time it goes on? The career is marked for good: `Editor::since` is the day, it stays when the editor goes off, the save's header carries it (`WorldMeta::edited`, `save.rs`) and Load game shows an "Edited" badge (`app/ui/pregame.js`). A confirm card asks first (`editorPanel`, `editor.js`).
- Who can be edited? Any player in the world, at any level or club, found by his player id (`editor.rs`, `person_of`).
- What can be edited? Every skill now (1 to 150, `RATING_BOUND`; the screens read 99+ past 99), each skill's ceiling, the limit of the 17 skills that have one, consistency, temperament, recovery, injury proneness, wear, bloom, longevity, the six technique knacks and the body knack, work ethic, coachability, competitiveness, love of the game, the eight traits, aura, learning aptitude, all 15 tendencies, the grown body (height, weight, frame weight, arm, hand, wingspan), age, position, his pro contract and a college man's NIL deal, brand money and followers (`editor.rs`, `Slot`, `parse`, `range`).
- Does a skill typed over its ceiling pull the ceiling up? Yes, unless "Keep ceilings and limits where they are" is on: a skill above its ceiling lifts the ceiling to it, and a ceiling (or skill) above its limit lifts the limit, so the next development step doesn't pull him back (`apply`, the `keep` argument).
- Does an edited man stay edited? As far as the game's own rules let him, unless a skill is padlocked: a 99 speed man of 31 still declines, and growth, injuries and coaching move him as they move anyone (`docs/reference/how-it-works/development.md`).
- What does the padlock do? A padlock holds one skill of one player at the number he has saved. After every step of the daily clock and at every day's end the world puts a locked skill back to its number, and lifts its ceiling and limit to it if either sits under, so growth, decline, training and injuries can't hold past the step (`editor.rs`, `lock`, `keep_locks`; called from `clock.rs`, `run_step` and `end_day`). A career with no padlock pays one check. A game played inside a step reads him at the number he was put back to. Unlocked skills behave as always; the padlock is per skill, not a whole-player freeze.
- How is a padlock set and taken off? The Lock button on a skill's row (the Editor tab asks you to save typed changes first) runs `editor_lock {id, skill, on}`. Locking and unlocking are each one logged edit with its own Undo (undoing a lock opens it, undoing an unlock locks him at the number he held). Typing a new number over a locked skill, or undoing that edit, moves the padlock with it. Only you lock numbers; the AI and the world read a locked man like any other.
- Does the game see an edit at once? Yes. Every read a screen keeps for the day is keyed by `World::moment`: the day and how many times you changed someone's numbers (`World::people_edited`, one more for every edit, padlock and Undo; `editor.rs`, `apply`, `lock`, `undo`). So the next screen reads him again: your staff's reads of every skill and his overall (`reads.rs`, `seen`; `lane_find/staff.rs`, `cache_key`), the Worth tab (it reads those, and its ladder of the level's starters, `tab.rs`, `ladder`), the season's marks (`lane_ratings.rs`, `marks_cached`), the squad boards' unit table and body pools (`lane_squadboards.rs`, `unit_table`; `body.rs`, `pools`, `target_pool`), the five-season forecast (`forecast.rs`, `Key`) and the portal's stay read (`stay_seen.rs`, `kept_ctx`). On the page the truth kept for the day and the hover cards are dropped too (`editor.js`, `edtFresh`). Your staff's read is still a read: it sits around his new numbers by what your staff has seen of him, so a man your staff has no file on still reads Not seen. What the world stores on its own clock moves at its own time: the services' stars at their next update, his season's level rating at the season's end, his role on the depth chart when his staff next sets it. The fits of the whole world (the growth table, read again as the clock moves on, the season's gap fit and physical growth fit) are not read again for one man.
- Does his page say I edited him? Yes. The card at the top right of his page carries a gold note while any edit of yours stands on him or a skill of his is padlocked: "You changed his development by hand" when one touches how he develops (his skills, their ceilings and limits, padlocks, the hidden development traits, learning aptitude, knacks, work ethic and the rest of his makeup, his body or his age), else "You edited him by hand", with the count since the first, the three latest changes and his padlocks, and a link to the Editor tab while the editor is on (`touched`, `change_kind`; the profile's `edited`; `app/ui/screens/worth.js`, `pwvEdited`). An undone edit drops out. Training focus and plans are play, not edits, and don't count.
- Do the AI and the world treat him differently? No. Nothing reads the editor's log or special-cases an edited man; the books, depth charts and engine read his numbers like any other's.
- Can I take an edit back? Yes. Every edit is logged with each value before and after, and Undo puts each one back last first (`undo`). Anything you edited since on those same fields is overwritten, and an undone edit stays on the log, marked.
- How is a limit set? A limit is the rank map's part plus a player's own part in half points, so the editor finds the smallest own part that makes the limit reach the number typed (`progression.rs`, `set_limit`, `set_over`); it tops out at 127.5 over the map. The log keeps the own part, so Undo gives back the exact byte.
- How does a contract edit work? The form's years, a year's pay, the signing bonus's share of the total and the guaranteed base's share lay out a new deal from this league year with the same builder every signing uses (`pro/money.rs`, `build`, `Terms`); the club and kind stay, so the cap and every book recalculate from the contracts. Only a player on a club's books has one (`change_contract`). No cap, roster or first-year-pay rule is checked.
- How does a NIL edit work? A college man's deal for the coming money year: a year's amount and how many years it runs, 0 takes it away. His school's budget can go below nothing and shows red; nothing is checked (`change_nil`; [recruiting.md](recruiting.md)).
- How does an age edit work? His birth date moves by whole years, keeping the day, because every age the game shows counts from it; his class, eligibility and contract stay as they were (`Slot::Age`, `write`).

## Where it sits

- `Editor` (on, since, the log, the next edit's number, the padlocks) is on `Career`, so it saves and loads with the career (`world/seat.rs`).
- Commands: `editor`, `editor_set {on}`, `editor_view {id}`, `editor_apply {id, edits, keep}` (`edits` is an object of field key to value), `editor_lock {id, skill, on}`, `editor_undo {n, id}` and `editor_log {id}` (`crates/afm-game/src/lane_editor.rs`). `status` carries `editor`, which shows the tab and a gold Editor badge in the sidebar (`views.rs`, `app/ui/app.js`).
- Field keys: `a.<skill>` now, `c.<skill>` ceiling, `l.<skill>` limit, `h.*` hidden traits, `k.0` to `k.6` knacks, `p.*` and `t.*` personality, `n.<i>` tendencies, `b.*` body, `x.age`, `x.position`, `m.brand`, `m.followers`, and the whole changes `contract` and `nil`.
- A batch is checked before anything is written: a bad key, a word where a number goes, an unknown position or a contract for a man with no club fails the batch and changes nothing. A number is held to its range (`range`).

## What it does not do

- It does not edit coaches, staff, clubs or schools (players only, Cain 2026-12-17).
- It does not lock anything but a skill's number: hidden traits, personality, tendencies and the body are written once and the world moves them as it always does.
- A skill is held against the world's steps only; a second edit of the same skill by you is yours to make (it moves the padlock).
- It does not check the cap, roster limits, NIL budgets or eligibility for the edit.

## Where the knobs are

- `world/editor.rs`: `keep_locks` (when padlocks are put back), `range` (each field's lowest and highest number), `TRAIT_KEYS`.
- `attributes.rs`: `RATING_BOUND` (150), the top a skill, ceiling or limit can be set to.

## Related pages

- [sandbox.md](sandbox.md)
- [ratings.md](ratings.md)
- [development.md](development.md)
- [progression.md](progression.md)
- [saves.md](saves.md)
