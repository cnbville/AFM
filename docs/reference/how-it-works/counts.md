# Counts: how it works today

Checked against main at 14ea887 on 2026-12-03 (sanity check O4, "Make every count agree", and hands-on lane J7, "Class places running short").

Built over main at 25f9f6d on 2026-12-04: the kept signees for the cap board (`places_next` reads each program's kept list, `World::kept_signees`).

Every number a screen shows of a roster, of the places a roster takes under its limit, of a recruiting class or of the class's places left comes from one function in `world/counts.rs`, and the game logic that counts the same thing reads the same function. Each count carries its own words, so two numbers side by side say what each counts. The screens get a count through `crates/afm-game/src/counts.rs` as `{ n, label, words, ... }`: `n` the number, `label` what it counts without the number, `words` the two together with the parts.

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/` or `app/`.

## Quick answers

- How many men are on my roster? Everyone on the team's books today, a man out of football left out: `counts::roster` (`world/counts.rs`). The Squad, the roster list, the portal desk's roster, Home's room, the cap board's line and a high school's team page all show this number, in the same words ("132 on the roster (26 whose college football is over, 3 in the portal)").
- Who is "whose college football is over"? A man on the roster whose last season is played or who declared for the draft (the road the talks call draft bound, `counts::done`). He is on the roster until he leaves and not in the team room (`counts::playing_on`, read by the game day room in `world/folk/persona/gameday/group.rs`, `in_room`).
- How long does a declared man stay on the roster? Until the rosters are rebuilt or the withdrawal date, whichever comes first: the program's roster list keeps him (`Program.roster`), and the count follows it.
- What does "roster places used in 2026" count? The places the roster on the books today takes under the named season's limit (`counts::places_used`, `takes_a_place`): under the House limit every man but the designated walk-ons, before it the men on aid and the specialist walk-ons; a cut man, a man who declared and a 2020 senior back for his COVID year take none. The camp trim (`world/folk/roster_call.rs`, `over_limit`), the walk-on desk (`world/front_office/walk_ons.rs`) and the cap board read it.
- What does "roster places taken for 2027" count? Next fall's places: the men who come back to a place (not in the portal, not declaring, not out of seasons, not signed elsewhere) and the signees not yet on campus (`counts::places_next`). The portal's market and the recruiting matching read the same rules for every program at once (`recruiting.rs`, `counted_rosters`). The portal desk and the cap board show it.
- Who is in a class? Every recruit committed to the program (a high schooler, a prep school or junior college player) in the class he arrives in, every signee not yet on campus (his class is next fall's), and every new man on campus before his first season in the class arriving next fall, walk-ons apart (`counts::class`, `in_class`, `arrives`).
- What do "offers out, not yet answered" count? Recruits of the class who hold the program's offer, are not committed or signed to it and are not signed anywhere (a man committed elsewhere can still flip). Your own offers are read from your board, since a signing stage rewrites a recruit's list of offers (`counts::class`, `offer_out`, `board_offers`).
- What does "places left, your staff's estimate" count? The class plan's places for the class signing next, less the scholarship commitments it holds, in all and at each position (`counts::places_left`, `left_of`; the plan is `recruiting.rs`, `class_outlook`). It is a forecast: the plan reads who it expects to leave before next fall.
- Why can next fall read over the limit while my staff's estimate shows no places left? They count different things. "Places taken for 2027" counts only who returns as of today and the signees (`counts::places_next`); the estimate and the class plan's "room for N more next fall" (`recruiting.rs`, `class_plan`, `room`) count each man as 1 less his chance of leaving before next fall (`gone`). So after signing day next fall can read over the limit while the estimate still shows places: the plan expects men to go in the windows and the declarations, and the count waits until they do.
- Why does Home's class differ from the board's in the spring? Two classes. From the February signing day to fall camp the board counts the class signing next (the year after) and Home's room counts the class arriving next fall (`front_office::college::next_class` against `counts::next_fall`). Each names its year. From fall camp to signing day they are one class and one number.
- Does your staff take a commitment past the class? No (Cain, 2026-12-01). A yes from a recruit on your board waits for a place in the class signing next, at his position and in all, counted down your board's order (`front_office::college::class_room`, read by `commit_ready` and `board_bar`). "Past the class" beside his offer on the board says so.
- Do AI schools keep the same rule? Yes, in their own way: their commitments come from the matching (`recruiting.rs`, `run_signing_stage`: the summer's weekly commitment waves and each signing stage), which works down each school's class plan at each position; a commitment a school holds is honored past it.
- What checks that the screens agree? `crates/afm-game/tests/counts_agree.rs` walks a college seat's first year on holiday to 10 January and on each stop reads every screen's count of the roster, the places and the class against these functions.

## Rosters

- `roster(w, team)`: the indices on a team's books today: a college program's roster list, an NFL club's books (its roster, practice squad and reserve lists), a high school's roster, another league's team; a man whose stage is Done is on none (`world/counts.rs`, `roster`). `world/folk/mod.rs`, `Team::roster`, and `crates/afm-game/src/views.rs`, `roster_people`, read it, so every screen list of a roster starts here.
- `roster_count(w, team)`: the roster counted with its parts. College: the men whose college football is over (`done`) and the men in the portal. NFL: the front office's own counts by list (`world/pro/`, `count`, the ones the cutdown and the roster limit read). The words: "on the roster" at a school, "on the books: the roster, the practice squad and reserve" at a club (`RosterCount::label`, `parts`, `words`, `text`).
- `playing_on(w, team)`: the team room, the roster less the men whose college football is over.

## Places under the limit

- `takes_a_place(p, whole_roster, season)`: the rule above, in one place. `signee_takes_a_place` is its rule for a signee not yet enrolled, `returns_to_a_place` its rule for a man on the books next fall, `signee_place` the school a signee counts at (a junior college mover is still on his old roster and counts only at his new school).
- `places_used(w, j, season)`: the places taken (`used`), the men on aid (`aid`) and every college player on the roster (`men`, a declared man out), with the season's limit (`ncaa::roster_limits`) and whether it is the House era's whole-roster limit (`ncaa::whole_roster_limit`). `open` and `over` are the room left and the men over.
- `places_next(w, j, season)`: the same for next fall (`next_fall`: next year once fall camp has passed, else this year), from who returns and the signees. The signees come from the program's kept list of men who signed there (`World::kept_signees`, `world/kept.rs`), each asked again (`signee_place`), not from a walk of everyone (speed lane SP4's leftover: the cap board read 2.3 GB a visit).
- The words: "99 of 105 roster places used in 2026", "88 of 105 roster places taken for 2027"; before the House era "places under the scholarship limit" (`Places::label`, `words`).

## Classes

- `class(w, j, year)`: the class at each position, committed, signed and on campus, on scholarship and walk-ons apart, the early enrollees among the signees, and the offers out at each position. `class_members` lists the men.
- The words: "47 in the class of 2027: 35 committed, 11 signed, 1 on campus" (`Class::words`); with walk-ons in it, "..., 3 of them walk-ons".
- Home's slide and the board, the map, the team page and the depth view's offseason steps count the class signing next; Home's room counts the class arriving next fall; the handbook's class line counts the commitments to the class signing next and the signees arriving next fall; the calendar's recruiting lane counts each class by its year (`crates/afm-game/src/lane_core/hero.rs`, `room`; `pages.rs`, `dashboard`; `crates/afm-game/src/lane_frontoffice/college.rs`, `class_plan`, `map`; `crates/afm-game/src/lane_core/team_page.rs`, `college_books`; `crates/afm-game/src/lane_schedule/year.rs`, `recruit_counts`; `crates/afm-game/src/counts.rs`, `commits_and_signees`). The map shows the class on scholarship by home state, walk-ons apart.
- `places_left(w, j)`: the class's places still open, in all (the plan's `slots` less the scholarship commitments) and at each position (the plan's `need` less the commitments there). The board, the map and the depth view show it as "N places left, your staff's estimate".

## The class's places and your staff's commitments

- `front_office::college::class_room(w, j)`: for each recruit holding your open offer, whether a yes from him has a place in the class signing next. The places left (`places_left`) go to your open offers down your board's order, in all and at his position. A commitment you hold keeps his place. One committed elsewhere who would flip needs a place as an open one does and holds none for those below him. Recruits of another class, the signed and the gone are not in it.
- `commit_ready` is the race ready (`race_ready`: a high schooler of the class, unsigned, holding your offer, his lead over the field past his own bar) and a place in the class. Your staff's daily commitments (`board_bar`, `board_check`) and a recruit's yes in a talk (`world/folk/persona/talk/recruit.rs`, `willing`) read it, so a yes past the class waits: "He'd say yes, but your class has no place for him yet". The board's "Past the class" reads the same function (`crates/afm-game/src/lane_frontoffice/college.rs`, `board`).
- A place opens when one above him signs elsewhere, you pull an offer above him or move him up your board; his offer stands meanwhile.

## What moved the class's places

- The number has named parts: `places left = min(room - held, cap left) - committed`, where `room` is the roster limit less the men your staff expects back (a sum of chances) and the signees and signed transfers taking a place, rounded; `held` the walk-on places your staff keeps for specialists; `cap left` the yearly signing cap. `recruiting::class_outlook` returns them (`ClassOutlook::back`, `signed_places`, `held`, `cap_left`), `class_places::Parts` adds the commitments and the men by name, and `Parts::sum` lists them as the rows the class plan tab shows ("Roster limit 105, men your staff expects back, signed, kept for specialist walk-ons, committed to you").
- The screens cut the number off at zero (`counts::left_of`). `Parts::raw` keeps the minus, so a class that holds four commitments for two places says "2 over" on the board's tile and the ledger.
- Your desk keeps the parts when each day closes (4:00 AM, `world/front_office/class_places.rs`, `close_day`, stored on `CollegeDesk::class_places`) and writes a dated line for each part that moved since the last close, with the men it names: the transfer who signed, the recruit who committed or left, and the men your staff expected to leave who stayed or went (`recruiting::class_chances`, their chance of being back). The parts are compared one at a time in a fixed order (signings, commitments, the men expected to stay, the specialists' places, the cap, the roster limit), so the lines of a day add up to the move of the number exactly. A man counts as moved when his chance of being back changes by 5 points or more; a line names three men and says "and N more".
- Lines are kept for the class signing next (60 at most) and dropped when the class rolls over in February. The board shows the last five under the hero and the plan tab twelve, with the sum.
- A recruit holding your open offer who would say yes (`race_ready`) and has no place (`class_room`) is on the needs list, one entry for each man naming him (`decisions::Source::ClassPlace`, kind "A yes waits for a place"), from the day he began to wait, until he commits, signs elsewhere, is pulled or gets a place. Nothing lapses with it.
- One letter from your director of player personnel the day a yes first waits, with the men, the estimate, what took the places lately and what you can do (`crates/afm-game/src/lane_core/mail/places.rs`). A second only when more men wait than the last letter spoke of (`Book::alert`); it starts again once nobody waits.
- It stays an estimate by your staff, and every screen says so. Only your seat's desk keeps it, and nothing in the world reads it. Sizes (60 lines, 3 names, the 5-point move) are proposed, not confirmed.

## Where the knobs are

- `class_places.rs`: `KEEP_LINES`, `NAMED` and `MOVED` (proposed, not confirmed). Otherwise none: the counts only count. The words are in `world/counts.rs` (`RosterCount::label`, `Places::label`, `Class::label`, `PlacesLeft::label`) and `crates/afm-game/src/counts.rs` (`offers_words`).

## Related pages

- [recruiting.md](recruiting.md): the class plan, offers, the board, signing and the portal.
- [people.md](people.md): the roster calls and the camp trim.
- [squad-filter.md](squad-filter.md): the Squad's list.
