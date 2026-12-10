# Big actions: how it works today

Checked against main at c648c3c on 2026-12-01 (lane A1 of the seed 402 sanity check, confirm every big action first). "Finish the day" asking first (lane T5, `big::TIME_ASKS`) checked over main 9b1f810 on 2026-12-02, before it merged. The promises a move would break (custom promises lane PW1, `big::word`) added over main 501f201 on 2026-12-10, before it merged.

## Quick answers

- What is a big action? A command that makes a move in the world: a cut, a release, a tag or tender, a trade, a signing, a draft pick, a hire, a raise, an offer made or pulled, a visit called off, a walk-on kept or put on scholarship, a redshirt set, a job taken. Every one is a row in one table, `big::TABLE` (`crates/afm-game/src/big/mod.rs`), 54 rows today.
- What happens when I click one? The game refuses it without your yes and answers with its consequence: what happens, to whom, what it costs and whether it can be taken back. The screens show that in one dialog and send the command again with `confirmed: true` (`big::gate`, `Game::call`; `app/ui/app.js`, `api`, `bigSure`).
- Did anything happen before I said yes? No. The gate runs before the command, and a test checks that the world's rosters, staffs, contracts and offers are the same after a refusal (`crates/afm-game/tests/big_actions.rs`, `asked`).
- Where do the words come from? From the same functions the screens use beside the move: the trainer's word on injured reserve (`front_office/reserve.rs`, `place_words`, `activate_words`), a college cut's cost (`front_office/college.rs`, `cut_words`), a walk-on's scholarship (`front_office/walk_ons.rs`, `scholarship_words`), a release's dead money (`crates/afm-game/src/lane_frontoffice/nfl.rs`, `cap_moves`), a tag's price (`front_office/nfl.rs`, `tag_prices`), a tender's price (`pro/money.rs`, `tender_price`), the redshirt rule (`front_office/redshirt.rs`, `read`), the fresh start's free pulls (`front_office/college.rs`, `free_pull`, `inherited_out`). The rest are written in `crates/afm-game/src/big/said.rs`.
- Can I undo a move? No. A move in the world gets no undo, as in real life: the confirm carries the consequence instead (Cain's pick, 2026-12-01).
- What can I undo? Your own lists, where nothing happened in the world: a player off your list (`list_remove`), a recruit off your board (`recruit_remove`, `recruit_remove_many`), a transfer off your portal list (`portal_forget`), a recruit moved on your board (`recruit_move`) and a man moved on your draft board (`board_move`). The toast says what changed and takes it back on a click (`crates/afm-game/src/big/undo.rs`; `app/ui/app.js`, `toast`).
- How long does an undo last? Only the latest change to your lists keeps one, and only once; a later change, a day played or a world opened clears it (`Game::call`, `undo`). Only the row it touched goes back, at its old place, so nothing done since is lost (`undo::apply`).
- Does a meeting's answer ask first? Only an answer that can't be undone: letting a coach go, a ruling above a warning, a signee let out, a job taken, a promise and the other picks the talks already mark final (`world/folk/finals.rs`, `FINAL`; `PickKind::Final`; `world/folk/scene.rs`, `asks_first`). Its dialog quotes your line and what the answer does: an answer that lets a coach go names him, his post and what his deal still owes, the same sum his meeting says and the books keep (`world/folk/staffing.rs`, `owed`, `owed_words`); a one-on-one's move gets what your staff expects (`world/folk/talks.rs`, `expect`); any other meeting's answer gets the meeting's own words for the pick (`big/said.rs`, `answer_words`). Every other answer lands on the click (`big/said.rs`, `people_answer`).
- Does calling a coach in to let him go ask? No: calling him in moves nothing, and he can still stay. The answer that lets him go asks (`people_fire` opens the meeting; the firing's picks 70-72 are final).
- What about a move I ask for in a live talk? The talk's own card is its one confirm, and it now carries the same words as the dialog (`crates/afm-game/src/live_talk/persona/actions.rs`, `check`). The card's steps run through `Game::run`, after your yes.
- What about ticking many recruits? Offers and pulls go in one call with one question (`recruit_offer_many`, `recruit_pull_many`); taking them off the board is one call with one undo (`recruit_remove_many`) (`app/ui/screens/core.js`, `moveBarAct`).
- How does the game know a new command is a move? The watch: in debug builds and every test, each command not in the table and not a day played is checked against fingerprints of every roster, staff, contract and offer, and a command that changed one panics with its name and "give it a row in big::TABLE" (`big::before`, `big::after`, `big/print.rs`). The app turns it off; `AFM_WATCH_BIG=1` turns it on anywhere, `0` off (`big::watching`).
- Does playing time ever ask? One command does: the live game's "Finish the day" (`finish_day`) plays the rest of the day to tomorrow's first stop, and when anything lapses on the way (the postgame press conference, a meeting of tonight, a letter or a calendar call due today) it asks first, naming each with what happens instead and what it costs (`big::TIME_ASKS`, `big/said.rs`, `finish_day`, from `world/decisions.rs`, `tonight`; the dialog's `kind` is "time"). With nothing to skip it plays at once. The tools' `day` never asks. `api()` takes a `busy` option that drops the busy box while the question is open and puts it back after your yes (`app/ui/app.js`).
- What does the watch leave alone? Commands that play days, build, open or load a world, start a career, run the draft's clock or play a game (`big::TIME`), the talk card that lands a move you already confirmed (`big::CONFIRMS`, `talk_confirm`), a typed line's final reading landed from its own card (`people_say` with the reading you picked, `big::final_reading`), and a table command that asked first. A table command whose arguments ask nothing (a trade call turned down, a meeting's answer that isn't final) is watched like any other, so it can't make a move without its question (`big::before`).

## The table

Each row is a command, what it changes (roster, staff, contract or offer) and a function that reads the world and the call's arguments into the dialog's words, or into nothing when the call makes no move: a trade call turned down (`fo_call` without `yes`), new trade terms walked away from (`tf_revised` without `yes`), a CFL offer not taken (`cfl_offer` without `say: take`), a meeting's answer that isn't final (`big/said.rs`).

- College desk: `recruit_offer`, `recruit_offer_many`, `camp_offer`, `recruit_pull`, `recruit_pull_many`, `recruit_reset`, `chain_sign`, `chain_sign_all`, `visit_cancel`, `portal_offer`, `portal_pull`, `portal_visit_cancel`, `college_cut`, `college_scholarship`, `tryout_keep`, `redshirt_set`.
- High school: `hs_pitch` (the illegal pitch to a family, with what it costs if it comes out), `eval_athlete` (an athlete from another sport asked to come out).
- Outside players: `l7_outside_sign`.
- NFL desk: `fo_offer`, `fo_tag`, `fo_tender`, `fo_rescind`, `fo_restructure`, `fo_release`, `fo_trade_propose`, `fo_call`, `fo_sign_squad`, `fo_sign_up`, `ir_place`, `ir_back`; the trade finder's `tf_accept`, `tf_revised` (new terms after the physical, taken), `tf_dump` (a salary dump, done on the spot) and `tf_night` (a player for a club's picks on draft night).
- Draft rooms: `draft_pick`, `draft_auto`, `draft_accept`, `draft_trade_up`, `draft_rush`, `cfl_pick`, `cfl_auto`, `cfl_offer`.
- Staff: `people_offer`, `hiring_offer`, `people_raise`, `people_junior_hire`, `people_junior_pick`, `eval_sign`, `eval_hire`, `eval_let_go`, `eval_review_close` (your May review closed early: your scouts let go, promoted and raised), `market_accept` (a job taken).
- Meetings: `people_answer`, only for a final pick.

What is not in the table, and why: plans that wait for a date or a deadline (a cutdown plan `fo_plan`, a waiver claim `fo_claim`, a fifth-year option `fo_option`, a match on an offer sheet `fo_sheet`, a practice-squad protection `fo_protect`, a supplemental bid `supp_bid`, the NIL desk's numbers until July 1 `nil_set`, `nil_usual`, `nil_clear`, a recruit's NIL promise `recruit_promise`), the depth chart and practice, setting a visit (`visit_set`, called off with a question), the trading block (`fo_block`), and reads.

## The refusal and the dialog

- The refusal is the command's error, JSON: `{"confirm": {"cmd", "kind", "title", "what", "cost", "back", "ok", "word"}}` (`big::refusal`).
- **The promises it would break** (custom promises lane PW1, 2026-12-10): `word` lists every open promise at your seat the move goes against, each in words ("It breaks your word to Marcus Hill: that he keeps his place on the team through ..."; at most four, then how many more). `big::word` reads the move as a cut (`college_cut`, `fo_release`), a trade (`fo_trade_propose`'s players you give, `fo_call`, `tf_accept`, `tf_revised`, `tf_dump`, `tf_night`), a man added at a position (`recruit_offer`, `camp_offer`, `portal_offer`, a `chain_sign` offer, `fo_offer`, `fo_sign_squad`, `draft_pick`, `cfl_pick`, `l7_outside_sign`), a coach let go (`people_answer` on a firing or a holdover told you're bringing your own man) or a job taken (`market_accept`), and `folk::parts::warn::breaks` names the promises: a promise of his place or care for him on a cut or a trade, a promise that a coach stays (or "may break" one about a system he installed) when he's let go, a signings cap a new man would pass, and a promise that you'd stay when you take a job. Built kinds and promises in your own words alike. The dialog shows each as its own line in the live colour (`bigSure`, `.sub.word`).
- `api()` reads it (`bigAsk`), shows the shared dialog with the title in bold and what, cost and back as its small lines (`bigSure`, on `dialog`, the same look as every other question), and sends the call again with `confirmed: true`. Only `true` counts as a yes (`big::confirmed`).
- A no throws a quiet error the callers' toasts drop (`BIG_NO`, `toast`), so a screen's catch never shows a word for it.
- The screens no longer ask before a table command themselves; a test reads every screen file and fails on a `sure()` line naming one (`big/tests.rs`, `the_screens_leave_the_asking_to_the_game`).

## The watch

- Four fingerprints, one each for rosters, staffs, contracts and offers (`big/print.rs`, `of`):
  - Rosters: each person's stage, college, high school, cut and portal flags, a pro's club, status and waivers; every program's and club's roster; draft picks that changed hands (sorted), trades, comp and forfeited picks; the live draft's slots and progress.
  - Staffs: every coach's job, junior post and retirement; each program's head coach, coordinators, position coaches, sideline coach, support heads and department size; each club's scouts; your personnel posts.
  - Contracts: each person's signing, walk-on status, pro contract and tender.
  - Offers: each person's offers, early offers and commitment (your board's offers and pulls are these: the board mirrors them, and fills itself from them the first time you open it at a new job); your portal offers, which live on your desk alone, while the desk is your current job's.
- What it does not read: ratings, moods, notes, plans, depth charts, visits set, NIL desk numbers. A screen that reads or plans never trips it.
- It runs around `Game::call`: before the command (`big::before`) and after it and its after-hooks (`big::after`).
- It reads lists as who is in them, not their order: a depth chart, a roster or a board moved around is no move. Taking a man whose offer you pulled off your board moves nothing.
- Forgetting a transfer whose offer is out would pull it without the question, so the desk says to pull it first, as your board does (`front_office/college.rs`, `portal_forget`).

## Where the knobs are

- `big::TABLE`, `big::TIME`, `big::TIME_ASKS`, `big::CONFIRMS` (`crates/afm-game/src/big/mod.rs`).
- The words: `crates/afm-game/src/big/said.rs` (proposed, not confirmed).
- What the watch reads: `crates/afm-game/src/big/print.rs`.
- Which lists undo: `crates/afm-game/src/big/undo.rs`, `stash`.

## Related pages

- [live-talks.md](live-talks.md): talks as a shortcut, whose card is the one confirm.
- [people.md](people.md): meetings, firings and the picks that can't be undone.
- [recruiting.md](recruiting.md): offers, pulls and the fresh start.
- [nfl.md](nfl.md): releases, tags, tenders and trades.
