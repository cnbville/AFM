# The scoreboard: how it works today

The grades goal's mark by level and roster size over main d5e0553 on 2026-12-25, before it merged. "Your collective" reads the donors' money alone over main 93cfc8c on 2026-12-24, before it merged. The season card reads its own season after the turn of the year over main 2762c18 on 2026-12-24, before it merged. Checked over main c6ccd41 on 2026-12-03, before it merged (sanity check J14, "One scoreboard for the job"). Goals from the program's bar and their tiers over main 98a7518 on 2026-12-22 (lane PB3), before it merged. The develop goal judged (logic lane L3) over main 501f201 on 2026-12-09, before it merged.

Every goal you are judged by in one place: your boss's goals, your class goals, your ambitions, your level's five chases, and your family's and the fans'. The whole board is on top of Your legacy; Home shows only what needs you; each screen where you act on a goal shows that goal's row on top. Each goal has a light, its number against its mark, the day it is judged and a door to the screen where you act on it.

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/` or `app/`.

## Quick answers

- Can the scoreboard and my boss's review disagree? No. The review's verdict on each goal is that goal's reading on the review day (`world/folk/boss.rs`, `judge`, `goal_met`, which is `world/folk/standing.rs`, `of`), and the board shows the same reading (`world/scoreboard.rs`, `board`). From the review day on, the reading is final.
- What are the lights? On course, At risk, Off course, Met, Missed, Not started and Coming (`world/scoreboard.rs`, `Light`, `Reading::light`).
- What is "At risk"? One result from flipping, either way: one win, one signature, one place, one man ruled out, a tenth of the seats (`Reading::close`, set by each goal kind in `world/folk/standing.rs`).
- How is a wins goal read before it is decided? By the pace your boss uses at his midseason check-in: the wins the record is on course for against his bar, Ahead is On course, On (within a win) is At risk, Behind is Off course (`world/folk/boss.rs`, `pace_to`; `world/folk/standing.rs`, `set_pace`).
- When is a wins goal met? The day of the last win it needed: wins don't come off (`standing.rs`, `wins`, `nth_win`).
- What does "go to a bowl" read? The bowl itself: picked on selection day is met, left out or banned is missed; before then six wins make you eligible (`standing.rs`, `postseason`, `BOWL_WINS`). Before J14 it read six wins.
- And below the FBS, where no team goes to a bowl? The goal is a place in the division's own playoff (`folk/bar_goals.rs`, `at_level`; an older save's bowl goal becomes it on load, `after_load`). Before the field is picked it reads the division's weekly ranking: in the field today, on its line (At risk) or out; picked or left out decides it the Sunday after the regular season, weeks before the FBS's selection day (`standing.rs`, `field_today`, `reached`; `world/schedule.rs`, `field_day`). Built over main 9371caf on 2026-12-24, before it merged.
- Which season does the card read in January? The season just played, until the next one opens: its games, its own table and polls for the quality wins and bad losses (`legacy/college.rs`, `resume_season`; an opponent ranked at kickoff or in the last ranking is a quality win), and its own selection day (`scoreboard.rs`).
- What does "make the playoffs" read in the NFL? The field: the seed Black Monday books (`NflSeason::seed`), and while the season runs the field as it would be seeded today (`world/nfl_year.rs`, `field`; `standing.rs`, `nfl_race`).
- What does "win the conference" read? College: the conference title (an independent has none to win and gets no such goal, `boss::draft_goals`); NFL: the division, a top-four seed; high school: the district (`standing.rs`, `title`).
- What does "beat the rival" read? This season's game with him: won is met, lost is missed. A season with no game with him is met (proposed, not confirmed). Last season's game doesn't count (`standing.rs`, `rival`). Before J14 it read the boosters' running want.
- What are "a good year" and "a special year" on the board? Your boss's stretch goals (`Goal.tier`, lane PB3): a miss costs you nothing. A milestone goal (the title game, a playoff round, the title) reads the ladder's own reading of the season (`standing.rs`, `reached`, `reach`), and "go unbeaten" the losses so far (`unbeaten`).
- What does "fill the stadium" read? The home crowds against the seats over the season's home games: 90% or more is met (`FULL_SHARE` = 0.9, proposed, not confirmed). Before J14 it read the record. Only colleges and NFL clubs get the goal, since only their gates are kept (`boss::draft_goals`).
- Does my boss's patience show? No. His last word to you shows, with where and when he said it: the last line he said to you in a meeting you held or his last letter, whichever is newer (`scoreboard.rs`, `last_word`). Above a college AD, the president's; above a principal, the superintendent's (`above`).
- What happens to a review I skip? He judges the season anyway, the same way, and his trust moves once for it; skipping costs its own 0.06 on top (`boss.rs`, `hand`, `judge`).
- Which season does the NFL review judge? The one just played: the review is in January, two days after Black Monday, still inside that football year (`boss.rs`, `day`, `meeting_days`). Before J14 it judged the season before.
- How long does a judged goal stay on the board? Seven days past the review (`KEEP_DAYS`, proposed, not confirmed).
- What does Home's card show? Only rows Off course, At risk and Coming, the next verdict, and the counts of the rest (`crates/afm-game/src/lane_legacy.rs`, `strip`; `app/ui/screens/legacy.js`, `lgHomeCard`).

## The one reading of a boss's goal

`world/folk/standing.rs`, `of(w, team, kind, season)` gives a `Reading`: `pass` (the verdict if it ran today), `decided` (nothing left can change it), `heading` (on course while open), `close` (one result from flipping), `started` (there is something to read), `now` (where it stands in words), `on` (the day it was decided early) and `scale` (its number against its mark). On and after the review day (`review_day`, the third of `boss::meeting_days`) every reading is decided. A season still to come reads Not started for the field goals.

- Wins: the season's book once written, else the games so far (`record`); met the day of the last win needed; open, by the pace (`pace_to`).
- Postseason: college as above; NFL as above; high school: your school is in its state's bracket once the bracket is out (`desk.in_playoffs`), and before the field the pace to a winning record (proposed, not confirmed); another league's season row.
- Title: college, once a mate has the title it is decided; before, the race for a place in the title game by the league's own rule that year (first in your division, or the top two; first without a title game; `league_rules::race`), by conference record, the best team without a place the line, within a game at risk. NFL: your division's lead today, within a game at risk (`nfl_race`). High school: leading the district (`hs_year::district_champion`), decided once the regular season is over.
- Rival: this season's game, the regular-season meeting before a postseason rematch.
- Recruiting: after signing day the class's place in the conference (`boss::class_rank`); before, the class as it stands today, commitments and signatures (`class_rank::scores`, the one formula every page reads), at risk at the mark or one place below it.
- Clean: no case opened against a man on the roster from the day after last season's review to this one's (`window`); a case can't be taken back, so the first one decides it missed.
- Grades: the men on your roster ruled out for grades this season (`ruled_out_for_grades`: sat for grades, ineligible after the fall term, or out of a high school game; a transfer sitting out his year doesn't count) against `grades_most`: one more than a typical team of your level and roster size has, so only a team clearly worse than most misses it. At risk at the mark or one over. The share of a roster a typical team has out (`grades_typical`, proposed, not confirmed; `grades_check` seed 839, scale 0.05): FBS 2.6%, FCS 2.9%, D2 3.1%, NAIA 4.9%, D3 4.0%, junior college 7.4%, high school 1.4%. That makes 4 for a 115-man FBS roster and 2 for a 70-man high school. On that world 67% (junior college) to 95% (D3) of teams met their mark, 85% of FBS. Only your boss asks it: AI coaches aren't judged on goals. Before 2026-12-25 it was 2 at every level.
- Develop (`world/folk/develop.rs`): the young men you start the season with, taken the eve of its first game (`given_day`: college the day before its first week, the NFL the day before kickoff, a high school the day before its state's first week, another league the day before its opener), once every man has had the year's development checkpoint, and kept in `Folk.young` with the overall and position his season row started on (`young_now`). Young is 25 or younger at a pro club, in his first two college seasons, or 15 or younger at a high school; kickers, punters and long snappers are left out (`young`). A man grew when his overall now at that position, less his start, beats the middle growth of the 40 men at the level his age who started the year nearest him (`NEAR`, ages widened up to 3 years to find them; fewer than 8 and he is not judged), read the same day from their own season rows on up to 60 of the level's other teams (`Peers`, `TEAMS_READ`). Met when half or more grew (`MET_SHARE`, proposed, not confirmed); at risk at the mark or one short. A man you let go counts as one who didn't grow (college: gone without the draft; NFL: off the books without a trade; `let_go`); one traded, retired, away, gone up a level or moved schools as a high schooler is left out. No young men is nothing held against you. The review freezes the count it judged (`freeze`), so the board keeps his verdict. Before the eve it reads Not started with the day. The board shows only the count, never a man's numbers. Before 2026-12-09 it was always met.
- Crowds: home attendance against `FULL_SHARE` of the seats, at risk when one more home game a tenth of the seats above or below the mark would flip it.
- A season term you bargained (`GoalKind::Measure`): the term's own verdict (`folk::terms::met`), heading by the record where it is about wins, a postseason or a title (`measure`).
- A high school principal's goals on the school desk read the same reading (`world/front_office/school.rs`, `principal_goal_now`).

## The board

`world/scoreboard.rs`, `board(w)` builds `Board { heads, rows, next }` for your seat, in five groups:

- Your boss (`boss_group`): his goals for the season (the class goal of the campaign is with the class goals), each through `standing::of`, a stored verdict kept once judged. The heading names him, the season and the day the goals were set, his last word and the one above him. A goal decided before his review reads "Met Sat 16 Oct" with "on his review in January". With no goals set, one Coming row names the goals meeting's day. A high school also shows the athletic director's and the booster club's goals (`school_rows`, `school::goal_now`).
- The class goals (`class_group`, college seat with a campaign): each held goal's Monday reading in the campaign's words: Done and Mostly are On course, Partly At risk, Missed Off course; settled, Mostly or better is Met. Judged when its class signs (early signing, then signing day). Before February a Coming row names the AD's talk and the February meeting.
- Your ambitions (`ambition_group`): each next step read like the season goal of the same words (`legacy/ambitions.rs`, `step_goal`, `standing`); a step no season decides (players drafted, years) reads On course with its count. A winning or even year counts only on a closed season (`ambitions::reached`).
- Your five chases (`chase_group`): each chase's light from its own word (`legacy/view.rs`, `Chase::light`), its line, and when it is judged (`chase_when`). "Your collective" (`l9`) counts the donors' money alone (`ncaa::donor_pot`); the school's revenue share is a line of its own.
- Your family and the fans (`others_group`): the family's year to stay (its graduation year) and the fans' rival game, read as the rival goal is.

The next verdict is the nearest day an open goal is judged, with the goals it reads (`next_verdict`). The days come from the calendar: the review, signing day, selection day, Black Monday, the title games, the rival's game.

## Doors and strips

Each row's door (`scoreboard::Door`) opens the screen where you act on it (`crates/afm-game/src/lane_legacy.rs`, `door_of`): wins and the rival the Schedule, a postseason or title the Standings, a class the Recruiting board, grades Training's This week (study hall), trouble People's Rules, crowds Finances' Gate, the goals meeting People's Boss, the class goals' meeting The meeting, a school's own goals the School office, an ambition Your legacy's Ambitions, a chase its own screen.

`legacy_page` carries the board as `board` (`board_json`). `legacy_strip { screen }` gives the rows whose door opens that screen, shown on top of it with "The scoreboard ›" (`app/ui/screens/legacy.js`, `LG_STRIPS`, `lgStrip`); `legacy_strip {}` gives Home's card.

## Where the knobs are

- `world/folk/standing.rs`: `FULL_SHARE` (0.9 of the seats, proposed, not confirmed), `BOWL_WINS` (6, the bowl line), `grades_typical` (the share of a roster ruled out for grades, by level).
- `world/scoreboard.rs`: `KEEP_DAYS` (7 days past the review, proposed, not confirmed).
- `world/folk/boss.rs`: `PACE_BAND` (1.0 win, the check-in's band), `meeting_days` (the goals meeting, the check-in and the review for each level).

## The week names the goal it serves

Ground's Monday letter ends with the goals the week serves, read off this board (`world/scoreboard.rs`, `Serves`, `serves_lines`; each week's `Serves` is set in `world/ground/week/beat.rs`). See ground.md, "The goal each week serves". Training's This week, the donor scenes and the letter's "Last week bought" don't name a goal yet (`GAPS.md`).

## Related pages

- [people.md](people.md): your boss's meetings, trust and the review's answers.
- [ground.md](ground.md): the campaign behind the class goals.
- [recruiting.md](recruiting.md): class rankings and signing days.
