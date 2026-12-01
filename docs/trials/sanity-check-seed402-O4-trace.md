# Sanity check seed 402, lane TR-O4: why counts disagree (trace, 2026-12-01)

Trace only: no code changed. Source of the problem: O4 in `sanity-check-seed402.md` and the findings in the project folder at `afm/sanity-check-402/findings.md` (S3 and the portal desk line). The seed 402 saves from the cloud run were not reachable from this thread, so every cause below is read from the code at main `HEAD` of 2026-12-01; the numbers are the run's. Nothing here is measured again.

## What Cain saw

- Portal desk, 5 Jan 2027: the "Your roster" tab says 109, and the "Roster cuts" step beside it says "99 of 105".
- The class of 2027: Home "47 signees and commitments arrive in June" and the board "47 in, 29 places to fill, 33 offers out" on 1 Dec 2026; the portal desk "Class of 2027: 36 in, 0 places left" on 5 Jan 2027. In August, after the holiday, the board read "47 commits, 0 places to fill, 81 offers out".

## Root cause

Nobody owns "who is on my roster" or "who is in my class". Every screen walks `programs[j].roster` or all `people` with its own filter (stage, class year, board or not, which season, cut men, walk-ons), and the label never says which filter it used, so two true numbers sit side by side and read as a contradiction.

A second cause sits under the class numbers: the rule "a yes needs a place in the class" lives only on the board screen. The engine's daily commit path doesn't check it, so the staff kept taking commitments past the class's places, and the early signing period then dropped the extra ones. That is why the same class read 47 and then 36.

## Roster: 109 against "99 of 105"

| Count | Where | Who it counts |
|---|---|---|
| "Your roster" 109 | `lane_frontoffice/college.rs`, `portal` (`roster`) | Every man on `prog.roster` at stage College with `college == j`: portal entrants, men you cut, seniors with no season left and declarers included. |
| "Roster cuts 99 of 105" | `app/ui/screens/depthview.js`, `dvSteps` step 1, from `lane_boards/cap.rs`, `college` (`scholarships.counted`) | The same men through `recruiting::takes_a_place` for `w.college_year()`: men you cut, the House era's designated walk-ons (a walk-on from the class of 2025 or before) and a COVID senior drop out. So 109 less 99 is those 10. |
| NIL desk "Roster places used" | `app/ui/screens/fo-college.js:853`, same `cap.rs` numbers | Same as above. |
| Squad "All N" | `views.rs`, `roster_people` | Everyone on `prog.roster` except stage Done: a declared man stays in. |
| The portal's room (engine) | `recruiting.rs`, `counted_rosters` | Next fall: men who take a place, less portal entrants, declarers and men with no season left, plus signees not yet enrolled. Never shown. |
| The class plan's room (engine) | `recruiting.rs`, `class_plan` (`returning`, `room`) | Next fall as a forecast: each man counted as 1 minus his chance of leaving (`gone`), plus signees. Shown only as "places left". |

The plainest mismatch: on 5 Jan "99 of 105" counts the season just played (`college_year()` is still 2026 until the year rolls in February), while everything else on the portal desk is about next fall. It counts portal entrants, finished seniors and declarers as places used. The engine's own room for next fall (`counted_rosters`) is a different, smaller number that no screen shows. So "6 to spare" isn't the room the portal actually has.

## The class: 47, 47, 36 (and 0 or 29 places)

| Count | Where | Who it counts |
|---|---|---|
| Home "47 signees and commitments" | `lane_core/hero.rs:1931` | Every high schooler committed or signed to you, any class year. A junior's commitment for 2028 counts; a prep school man doesn't. |
| Board "47 in" and the portal step "36 in" | `lane_frontoffice/college.rs`, `class_plan` (game crate); `fo-college.js:171`, `depthview.js:226` | Only men on your board, class signing next, standing CommittedHere or SignedHere. A commitment not on your board isn't counted. An early enrollee (from 10 Jan) reads Enrolled and drops out. |
| Recruiting map "commits" | `lane_frontoffice/college.rs:1320` | Its own class list, with slots as plan plus signees. |
| Calendar class bar | `lane_schedule/year.rs`, `recruit_counts` | Class year given, high school or prep school, all your commits (board or not). |
| Handbook | `lane_handbook.rs:1013` | High schoolers only, any class year. |
| Pages strip | `lane_core/pages.rs:160` | Commitments only (signees left out), any class year. |
| Needs map, recruiting list | `lane_squadboards/needs.rs:460`, `views.rs:3373` | High school or prep, any class year. |
| Ground zero (new program) | `lane_groundzero.rs:280` | Anyone signed or committed, any stage. |

That's eight counters for one idea, with no two filters the same.

### Why the class went from 47 to 36

- In August the board said 47 commits and 0 places. The board's own rule ("Past the class": a yes waits until a place opens, `college.rs`, `board`, `committable`; how-it-works `recruiting.md`, the "Past the class" answer) is worked out in the game crate for the screen only.
- The engine's daily path for your board doesn't read that rule. `front_office::college::board_bar` runs `board_check` and then `commit_ready`, which checks the class year, the offer and the race lead against his bar, and never the class's places or his position's (`front_office/college.rs:4060`). So on holiday your recruiting coordinator's offers turned into commitments past the plan. AI schools' commitments come through the weekly matching, which works down each school's plan (`recruiting.rs`: "The class plan stands at each position ... A commitment you hold is honored past it").
- At a signing stage the matching signs only up to the plan's places, by class and by position (`recruiting.rs`, `run_signing_stage`: `taken[j] < plan.slots`, `plan.scholarship[i]`). The commitments past them fall through and decommit (the `None` arm). Between 1 Dec and 5 Jan the early signing period did this to about 11 of the 47.
- "29 places" in December next to "0" in August is the plan's forecast moving: its room is 105 less the men it expects back (`gone`), and after the season more men are expected to leave. Those places are counted for the class as a whole, while signing checks each position too, so men can fall through at a full position even with places left in the class. No screen says that the number is a forecast.

The early enrollees (10 Jan, `calendar/anchors.rs`) don't explain the 5 Jan number. They will, though, move men out of every class count and into the 109 five days later, with no line saying so.

## Other systems the same cause touches

- **Recruiting and signing (game logic):** the commit rule split described above. It is also likely what S3 is (the staff on holiday taking commitments past the class), and what puts 75 commit moments in the queue after a holiday (S4).
- **The portal:** the engine reads room from `counted_rosters` while you read room from "99 of 105". Your decisions in the window rest on a number the engine doesn't use.
- **NIL and money:** the NIL desk shows the same "places used" as the roster step (this season), while deals pay next July's roster.
- **Saves:** none. Every count is worked out from stored people when it is read, and nothing count-specific is saved.
- **The match engine and development:** none. They read the depth chart, not these counts.
- **The NFL and high school seats:** not traced here. The NFL's `roster_count` (`views.rs:1852`) and high school's (`team_page.rs:409`) are plain lengths; the same rule should cover them.

## The fix at the source (for lane O4)

The rule for the fix is already agreed: every count on screen says what it counts, and each kind of count has one function (`sanity-check-seed402.md`, "O4"). From the trace, the pieces are:

1. **One engine module for counts** (for example `world/counts.rs`), every screen and the engine reading it, and no screen filtering `roster` or `people` itself:
   - `on_roster(w, team)`: everyone on the team today, the 109.
   - `places_used(w, j, season)`: under the limit for a named season, from `takes_a_place`.
   - `next_fall(w, j)`: who takes a place next fall, the same rule `counted_rosters` uses, so the portal's room and the screen are one number.
   - `class(w, j, year)`: one class year, split into committed, signed and enrolled early, board or not.
   - `places_left(w, j)`: the plan's forecast, total and by position, labelled as your staff's estimate.
2. **Labels from the function, not the screen:** "on the roster", "places used this season" or "places taken next fall", "in the class of 2027 (committed, signed, enrolled)", "places left, your staff's estimate".
3. **Move `committable` into the engine** and have both the board and `commit_ready` read it, so a yes past the class waits on the engine as the screen already says it does. This changes how the game plays (fewer commitments on holiday, no mass decommits at signing). It follows the rule the board and the module doc already state, but treat it as proposed, not confirmed, until Cain sees it.
4. **A test** that walks a holiday through 10 January on a small world and checks that every screen's count of the roster and of the class comes from these functions and agrees (the CI check the O4 rule asks for).

## What wasn't measured

- The split of the 10 men between 109 and 99 (cut men, designated walk-ons). It is read from the code, not counted on the save.
- Whether any of Home's 47 were juniors. If none were, Home and the board matched on 1 Dec by chance of the filters.
- How many of the 11 who fell out of the class were decommits at the early signing period and how many were flips elsewhere. The fix lane's test can read it on its own world.
