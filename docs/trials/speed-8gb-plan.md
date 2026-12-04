# Speed fixes: the lane plan (2026-12-02)

Source: `speed-8gb-seed321.md`. Cain on 2026-12-02: "agreed on all, build propasal for immediate fix". Read as yes to the note's picks: items 1 to 9 and 11 yes, item 10 (faster world files) no for now. This file cuts the work into threads and says what each brief holds. It is planning only.

Rules that shape the cut (project instructions): one item per thread, a written brief with a fixed scope, stop after two failed attempts with a short note, one final reply. Anything the world runs keeps identical results per seed. `GAPS.md` and this file stay out of code PRs, because every lane would edit the same lines; a small docs PR after the merge carries those edits.

## What every lane shares

- **The world.** The iMac pass's world: release `world-2026-seed321-jan2026-094635f` in `cnbville/afm-worlds` (`.afmworld.001` and `.002`, `.afmdata.tar.001` and `.002`, 4.7 GB). Open it in `afm_play`, take the Louisville job (college 54) and play on to the date the lane needs. 1 January to 28 September took 43 minutes on 4 cores.
- **The build.** Release with `RUSTFLAGS="-C force-frame-pointers=yes"` and no debug info, plus a 16 GB swap file. With debug info the build ran out of memory on a 15 GB machine.
- **The measure.** `afm/speed-8gb/tools/drive.py` gives each step's wall and CPU time, resident memory, memory read and swap; `rep.sh` gives flat profiles. The before numbers are in `afm/speed-8gb/runs/`.
- **Same results.** Two proofs. First, a test on a small world: the new value equals the old computation at every read over a played stretch, bit for bit. Second, on the full-size world, the store fingerprints (`world::wlog::why::fingerprints`) are equal before and after the same played days. Screen-only lanes (SP2, SP4) need only the first kind, on what the screen shows.
- **Cost.** Each lane plays the full-size world twice over its stretch: about 10 to 60 minutes of the cloud machine.
- **The PR.** A patch note (players get a faster game), the before and after numbers, and a how-it-works page update only where the page names the code path that changed.

## The lanes

Model: O = Opus, S = Sonnet. Size from past lanes: S about 3 to 5 hours to merge, M about 5, L about 7 to 8.

| Lane | Item | Scope | Touches | Waits on | Model | Size |
|---|---|---|---|---|---|---|
| SP1 | 1 Hand back after holidays | `memory::hand_back()` after the holiday and save commands, as Continue, open and load do | `afm-game/src/lib.rs` | none | S | S |
| SP2 | 2 Home by id | `Linker::new` finds the people a line names by binary search on the id-ordered list | `afm-game/src/views.rs` | none | S | S |
| SP3 | 3 Lean Continue | `people_mail` and `plans::knowers` stop walking every person, then any other whole pass the Continue measure finds | `lane_core/mail.rs`, `world/plans.rs` | none | O | M |
| SP4 | 4 Lean screens | Trends, Rivals on your ground, Coaches (Data), the NIL desk and the cap board stop walking every person | `lane_data/trends.rs`, `lane_race.rs`, `lane_data/coaches.rs`, `lane_frontoffice/college.rs`, `lane_boards.rs` | none (leaves the NIL medians to SP7) | O | M |
| SP5 | 5 Recruiting once a day | each program's class plan and paid line read once a day | `world/recruiting.rs`, `world/nil_bid.rs` | none | O | M |
| SP6 | 6 Standing once a day | Ground news reads a person's standing once a day, after finding what inside it costs | `world/ground/news.rs`, `standing.rs` | none | O | M |
| SP7 | 7 NIL medians once a day | `nil_medians` once a day; its 14 callers read the kept one | `world/recruiting.rs`, `front_office/college.rs`, `nil_bid.rs` | none | O | S |
| SP8 | 8 Fresh load | a small spec for Cain's yes, then its build | `app/src-tauri`, `afm-game` | build after SP1 to SP7 | O | design S, build L |
| SP11 | 11 iMac measure | the same steps on Cain's iMac through Remote Control | Cain's iMac | SP1 to SP4 in a Mac build he has | S | S |
| SP9 | 9 Hold less | a design round on a high schooler's record | docs | SP11 | O | M |

SP1 to SP7 and SP8's design start at once. They touch different code; SP5 and SP7 share `recruiting.rs` but not its functions. SP1 and SP2 are the quickest relief: the end of a holiday week and Home. Each merge reaches the Mac app in its next build.

## The briefs

### SP1, hand back after holidays (item 1)
- Cause: the holiday and save commands never call `memory::hand_back()`. After a season holiday week 0.8 GB of freed memory stays held until the next Continue (6.25 to 5.47 GB).
- Fix: call it at the end of both, as the Continue arm does (`afm-game/src/lib.rs`).
- Done when: after a season holiday week the game holds what a Continue leaves (about 5.5 GB on the full-size world), and a save leaves it where it was.

### SP2, Home by id (item 2)
- Cause: `Linker::new` (`views.rs`) walks all 1.17 million people to find the few a line names. Home builds two (inbox and news), so each Home reads 1.7 GB.
- Fix: look each named id up with a binary search on `w.people`, which is kept in id order (`folk::person`'s note). Not `folk::person` itself: its fallback walks everyone when a man is no longer in the list.
- Done when: Home and Inbox read under 0.1 GB and link the same people as before.

### SP3, lean Continue (item 3)
- Cause: after every Continue `people_mail` (`lane_core/mail.rs`) walks every person for your program's commitments, signings, portal moves and offers. For your team's games `plans::leak` walks every person for former men who know your plan (`plans::knowers`, `world/plans.rs`).
- Fix: read the dated records those come from, or keep the short lists (your program's recruits, your former men) as the world changes. Keep the order the old loops gave, so every sum stays bit-identical. Then measure a plain Continue again and take any other whole pass on its path.
- Done when: neither walks every person, a plain Continue's memory read is measured again (2.4 to 3.5 GB now) with what is left named, and both proofs pass.

### SP4, lean screens (item 4)
- Cause: each of the five reads 1.8 to 2.1 GB a visit, the size of the people list. Not traced one by one.
- Fix: per screen, find the pass and read only what it shows (ids, rosters, kept lists). Leave `nil_medians` to SP7.
- Done when: each reads a small part of that (aim: under 0.2 GB a visit) and shows the same as before.
- Built 2026-12-02 (PR #745): Trends and Coaches. Not lean yet: Rivals, the cap board and the NIL desk, each needing a kept list.
- The cap board's signees: agreed by Cain 2026-12-03 ("agree"), built 2026-12-04 (PR #797): each program keeps the men who signed there (`World::kept_signees`, `world/kept.rs`), so `counts::places_next` no longer walks everyone. On the full-size world (Louisville, career seed 7, second visit) the cap board went from 2.31 to 1.86 GB on 1 January and 1.94 to 1.47 GB on 12 February, the Squad's needs from 2.31 to 1.87 GB; every screen answer and the store fingerprints the same before and after. Not under 0.2 GB yet: what is left is the NIL medians (`recruiting::nil_medians` through `usual_deals`, a walk of everyone each visit), its own item.
- Rivals: agreed by Cain 2026-12-03 ("agree"), built 2026-12-04 (PR #801): the world keeps each person's high school, class and stars as a row beside the people list, in its order (`World::kept_talents`, `world/kept.rs`), noted by every writer of a school or stars, so `standing::talents` (Rivals, the Ground map, the staff page, the campaign) adds the same weights in the same order without walking everyone. On the full-size world (Louisville, career seed 7, second visit) Rivals went from 1.75 to 0.05 GB and 0.42 to 0.24 s on 1 January, and from 1.50 to 0.17 GB after six holiday weeks (mid February); every Rivals screen byte-identical and the store prints equal before and after. Left: in February Rivals still takes 4 to 5 s of CPU a visit, before and after, not traced.
- The NIL desk's college players: agreed by Cain 2026-12-03 ("agree"), built 2026-12-04 (PR #796): each program keeps its college players (`World::kept_college`, `world/kept.rs`), and a screen's hold (`NilKept::screen`, the NIL desk and the college cap board) reads the NIL medians, the bid lifts and `nil_bid::Market::new`'s rival rosters from it; the world's own reads still walk everyone. On the full-size world (Louisville, career seed 7, second visit on 1 January) the NIL desk went from 2.09 to 0.49 GB and 0.29 to 0.10 s; six weeks on it read 0.40 to 0.54 GB a visit. Every screen answer (4 screens on 1 January, 14 weekly NIL desk and cap board reads) and the store fingerprints the same before and after. Not under 0.2 GB: the medians read every college player at every division; a kept list of the starters needs notes in the season's parallel role writes, its own item (`GAPS.md`).

### SP5, recruiting once a day (item 5)
- Cause: `pays_recruit` works out a program's `RosterRead`, `told_ids`, `class_plan`, `share_bars` and `PaidLine` again for every recruit it weighs, and `recruit_bid` and `usual_nil_parts` call it for every rival offer. The all-programs read just above it already builds every program's line once. In the January to September run, `class_plan`, `leaving`, `share_standing` and `ahead_of_recruit` were 26% of all the time.
- Fix: one read per program per day, again only when that program's roster or signees change that day.
- Done when: an off-season week loses most of that share, and both proofs pass.

### SP6, standing once a day (item 6)
- Cause: Ground news works out a person's standing (`standing::derived`) for every news item. In the 6 to 13 April week that was 76% of 418 s. Check first what inside it costs: its family branch looks the son up with `folk::person`, whose fallback walks everyone when he is gone; then `program_part`.
- Fix: where it starts. If it is the lookup, the fix is the id-ordered search, not a cache.
- Done when: that week takes about as long as a median week (46 s here), and both proofs pass.

### SP7, NIL medians once a day (item 7)
- Cause: `recruiting::nil_medians` walks and sorts every person's NIL money on each call, and its 14 callers call it often: the Holiday dialog once per meeting (95% of its 10.1 s), the talk facts and the desks.
- Fix: work it out once a day and keep it with the day.
- Done when: the Holiday dialog opens in under a second on the full-size world, and both proofs pass.

### SP8, fresh load (item 8)
- Cause: a load frees the old world first, and freeing walks every person, so a squeezed Mac reads the old world back from swap only to throw it away. Held to 3 GB, a load brought back 5.46 GB against 1.79 GB for an open.
- Design first (docs only, for Cain's yes): the game in a second process that the app starts again on a load. What moves out of `app/src-tauri/src/main.rs`, how the page's calls reach it, the autosave, errors and a crash. The build comes after SP1 to SP7.
- Spec: `docs/design/fresh-load.md` (2026-12-02), agreed by Cain with all four questions the same day.
- Built 2026-12-03 (`crates/afm-game/src/host.rs`, `app/src-tauri/src/main.rs`); the capped-run measure waits for SP11 or the next iMac pass.

### SP11, iMac measure (item 11)
- Once SP1 to SP4 are in a Mac build Cain has: the same steps as `run1.py` and `run2.py` on his full-size saves through Remote Control, with `vm_stat` and swap use at each step. About an hour with the iMac left alone, so ask Cain for the hour first.
- It also says whether the autosave is part of the slow Continues (`GAPS.md`).

### SP9, hold less (item 9)
- After SP11: what a high schooler's 1,584 bytes hold and which of them his years use, with sizes, as yes or no proposals. 2-byte ratings stay out (memory diet item 12, Cain's no).
