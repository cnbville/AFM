# Sanity check seed 402, T7 with Y1: why lists only grow (trace, 2026-12-01)

Trace lane TR-T7 from `sanity-check-seed402-plan.md`. Trace only: no code changed. Code read at main `862d072`.

The check's numbers (seed 402, 5% world, Louisville): Leads 153 open on day one to 2,905 seven months later; People on your ground 132 to 1,300. After a move to Gallaudet: Leads "2,834 open" (Louisville's), 255 unread mails of which 192 are Louisville's recruiting letters; out of work, "Previously" leads with "Will Louisville get its new building?".

How it was traced: from the code alone. The check's saves lived in its cloud container and are gone, and no new world was run. Every claim below is a line of code found by search. The split of the 1,300 people by source still needs a save to count (see "Measure in the fix lane").

## Root cause

Your seat's stores were each written with no owner and no end. Nothing closes a lead or a person's row when what it was about is over, and nothing says whether a store is yours or the program's, so a new job inherits all of it. The only things that remove an entry are a size cap, your own Drop button, and a hand-written reset list in `market::hired` and `market::left` that the later lanes (Ground, the inbox, stories) never joined.

## Every place it occurs

### No end: lists that only grow

| Store | What adds to it | What removes it today | Where |
|---|---|---|---|
| Leads (`Ground.leads`) | A coach's list (once a month a school, up to 6 names), news (calls and the paper), tips, your camp, another kid's tape, a kid you saw | Only your Drop button (`leads::drop`) and the cap of 3,000 (`leads::KEPT`, `add`), which then removes the oldest settled lead, or else the oldest open one, silently | `world/ground/leads.rs` |
| "Open" | Every lead not dropped (`leads::open`); the screen's count is that list (`lane_leads.rs`, `list`) | Nothing reads the kid: a lead on a boy who committed elsewhere, signed, enrolled in college or got his fourth star stays open | `leads.rs:243`, `lane_leads.rs:135` |
| People on your ground (`Ground.memories`) | Every touch makes a row: a visit, a call, a list, the phone, scenes, the network sync (`stores::sync`), and word that travels (`word.rs:163`): a big moment reaches the 40 most talented schools in the area (`AREA_MAX`), people who never met you | Only a man leaving your staff (`standing::month`), a counselor's tenure ending (`jobs::counselor_changed`) and a new job (`standing::seed`). The monthly fade takes points to 0 and keeps the row | `world/ground/standing.rs`, `word.rs` |
| The People page count | Every person with any row for your staff (`lane_ground_people.rs`, `people_list`), at any level, Stranger included, and people who only heard of you | Nothing | `lane_ground_people.rs:526` |
| Smaller ones with the same shape | `Ground.done` (every paid moment key, forever), `Ground.lists` (each coach's last list day), `Ground.records` | Nothing | `world/ground/mod.rs` |

The inflow is mostly real work. A staff on the road in spring hears hundreds of names, and the check measured no inflow bug. What is not real is that a name never leaves: a real staff's area man checks a name within days, and a kid who commits, signs or graduates is off the list by itself. Here a lead stays open until you drop it by hand, so seven months of names pile up near the cap.

### No owner: what a new job inherits (Y1)

`market::hired` and `market::left` (`world/front_office/market.rs:706` and `:792`) clear the front office, the depth chart, focus, the book, the minutes and the game plan. Everything below is missing from that list, and has no job key of its own:

| Store | Whose it should be | What happens now | Where |
|---|---|---|---|
| Leads, news, tellers' records, coaches' list days, the academic-line and head-coach watch lists (`Ground.leads`, `news`, `records`, `lists`, `notq`, `heads`) | The program's | Kept. On day one at Gallaudet, Louisville's 2,834 leads are "open", and they weight Gallaudet's recruiting board (`leads::Board::of` adds 4 or more to every open lead's kid) | `world/ground/mod.rs`, `leads.rs:931` |
| Misses and your men's finder records (`Ground.misses`, `men`) | The program's (they are the old staff's men and areas) | Kept | `finds.rs` |
| The campaign (`Ground.campaign`: goals, the February area levels, flips and losses) | The program's | Kept. A job change between February and August carries the old school's goals to the new school's verdict | `ground/campaign/mod.rs` |
| People rows (`Ground.memories`) | Split by holder, already right | Reset only when you are hired again (`standing::seed`, on a new coach and program pair). Out of work the old rows stay and stand still, because Ground's day stops without a seat program | `standing.rs:489` |
| Your finds and your name as a finder (`Ground.finds`, `finder`) | Yours | Kept, and right: each find carries its program (`Find.prog`) | `finds.rs` |
| Mail (`Career.desk.mails`) | Each mail its job's | A mail has no job on it (`world/desk.rs`, `Mail`). Louisville's letters stay unread at the new job. Out of work, the filing returns at once (`lane_core/mail.rs`, `after_days`, on `views::mine` being none), so `clear_old` never runs either: the 30-day clear stops and November's letters are still there in February | `world/desk.rs:37`, `lane_core/mail.rs:540`, `:615` |
| Your stories (`Story.you`) | The team's while it is your team; yours only where you are cast by name | A one-way latch: the weekly pass keeps it (`s.you = you.or(s.you)`, `storylines/mod.rs:1434`), and `credit::hired` adopts the new team's stories but never lets the old ones go. So "Previously" (`lane_storylines.rs`, `previously`, reading `view::mine`) leads with Louisville's building | `storylines/mod.rs:1434`, `credit.rs:339` |
| Capital | The program's | Right already: every Capital store is the program's in the world, read through `seat_program`. The dead Louisville Capital entries out of work are the sidebar's (N5), not Capital's | `world/capital/` |

Stores that did choose show the pattern that works: Ground's staff store keeps its program and starts again on a new one (`ground/staff/mod.rs:161`), the recruiting desk keeps its program (`front_office/college.rs:279`), the inbox's hire reveal keeps its team (`desk.rs`, `hired_for`), the scouting file its takeover (`dept.inherited`). Four stores each wrote their own owner check. The rest never had one, and nothing makes a new store pick.

## Other systems touched

- **Recruiting**: old leads weight the new program's board (above). Within one job, a lead on a kid who committed elsewhere keeps his lead weight on your board.
- **Player mood**: a latched story still sends its mood hits through your own talks path (`storylines/effects.rs:209`, `talks::mood_event`), so an old team's benched player is treated as yours.
- **Story meetings and Continue**: `moves.rs:1513` and `:1587` read `s.you`, so an old team's story can still ask for your call.
- **Saves and speed**: rows that never leave grow the save (208, 241, 281 MB over three seasons in the check) and every monthly pass over `Ground.memories`.
- **The inbox count** (T6) and the out-of-work sidebar (N5) both show these stores; they are fixed in their own lanes.
- Not touched: the match engine, NIL money, contracts, player growth.

## Proposed fix at the source

Proposed, not confirmed. Part 1 is Y1 as Cain agreed it ("when a job ends the desk closes with it"); parts 2 and 3 are T7's pick, which had none; part 4 changes how the game plays and is for Cain.

1. **One job-change hook with an owner for every seat store.** `market::left` and `market::hired` call one function (`seat::job_changed`) that closes the old program's stores: Ground's leads, news, records, lists, `notq`, `heads`, misses, men and the campaign; the old program's people rows (moved there from `standing::seed`, so they go when you leave, not when you are hired again); the old job's mail, filed (read, out of the unread count, kept 30 days under the old job's name) with a job code on each `Mail`; and every story whose only tie was the team (the latch becomes `s.you = you`, keeping a story that casts you by name). Yours stays: finds, your finder name, your own people rows and roots. Each seat store says in a comment which it is, and a test takes two jobs and checks that every program store is empty for the old program. Mail filing and its 30-day clear also run while you are out of work.
2. **A lead ends when what it is about ends.** It settles out with a reason line when he commits elsewhere ("Committed to Auburn, 3 July"; back if he decommits), signs anywhere, leaves high school, or the public gives him a fourth star (he is on every board). Your offer moves him to your recruiting board, and the lead card stays on his file. Real life settles this, so it is not a question. The cap then never removes an open lead; if it still bites, it removes the oldest settled one only.
3. **"People on your ground" counts your ground.** The page counts and lists people at Known or better, plus anyone your staff dealt with in the last 90 days. A person who only heard word of you shows once he is Known. The rows stay in the store, because a faded row is a real memory (a row reads its own points, never the day-one value, `standing::points`), so every reading stays the same.
4. **For Cain: your area man checks new names.** A real staff's area man looks at a name within days and keeps or drops it. Proposal: a lead nobody worked (no blank filled, no news, no claim of "can play for you") for 60 days goes cold, with his one-line why ("Watched his tape: not our level yet."). It comes back with new news. It changes what your board sees, so it waits for his yes.

## Measure in the fix lane

The fix lane counts on a save, before and after: open leads by state (open, committed elsewhere, signed, in college, four stars, unworked over 60 days) and people rows by source (contact, word only, network) and level. It reports Leads and People at day one, August and a job change. Parts 1 to 3 change only what your seat keeps, shows and puts on your own board: other programs play the same, and the change to your board (no weight from closed or old leads) is the fix itself.
