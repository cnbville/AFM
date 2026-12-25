# The NFL draft: how it works today

Checked against main at 7933e49 with update 3 lane 7 on 2026-10-28, the hunt (next update lane 11) on 2026-10-30, L12's league fixes (minor bugs 97, 134) on dd2ece1 on 2026-10-30, and the pick times (minor bug 159) on 2026-10-31. The six-part day (player immersion I1) checked on 2026-11-05, before it merged to main. Early entry (the early entrants lane) checked on 2026-11-14. The CFL's scouts and drafts (SK77) checked over main 24d6db0 on 2026-11-15, before it merged. Live talks lane N5e (a leak told to one GM, your staff's smoke read, the rush's word of you) checked over main 149d810 on 2026-11-15, before it merged. Scheme fit on every board checked over main fe1a33e on 2026-11-15, before it merged. Role grading and the club's own candidates checked over main fe1a33e on 2026-11-15, before it merged. The one franchise chance (realism audit item 4) checked over main bbd4a30 on 2026-11-25, before it merged. The desks' draft grades and the look back three years on (developer's loop lane DL10) built over main 421159c on 2026-12-06, before it merged. The coaches' calls in the draft's needs (logic lane L4) built over main b745c35 on 2026-12-10, before it merged. Academy graduates who serve before they play (`ncaa::active_first`, `reserve_places`, `service_wait`; `recruiting::service_years`, `SERVICE_WAIT_COST`) built over main d2a92f2 on 2026-12-20, before it merged. Pro scouts listing a man against an NFL club's room checked over main 3e376b8 on 2026-12-22, before it merged. The boards' demand by position (the places clubs have to fill) built over main 1e3b6fe on 2026-12-22, before it merged. Trades on the clock at the real price (gap 4, `climb.rs`) built over main cbd4dcf on 2026-12-23, before it merged. The December read, projected rounds, public boards and mocks on the clubs' scale (`world/draft_scale.rs`) built over main 58a89c1 on 2026-12-23, before it merged. The need that reads the club's own picks, an empty starting job as a hole, a draft that goes on when one club runs out of men, your staff's pick from your board's order, and the undrafted rush and tryouts on the camp books (Codex's NFL-001 redone on main) checked over main a5781b7 on 2026-12-24, before it merged. The class as one answer everything reads (`scouting/public.rs`, `Window`) built over main e2cc4e9 on 2026-12-24, before it merged.

The doctors' read of a healed injury, only an examined man failing, and why nobody drafted him (`medical_truth`, `passed_over.rs`) built over main 2762c18 on 2026-12-24, before it merged.

Late picks that read backup places, and a specialist's need against the man a club could sign for nothing, checked over main 9fbfa0c on 2026-12-24, before it merged.

When bowl opt-outs are decided checked over main f6a05a12 on 2026-12-24, who skips over main 28eb0820 on 2026-12-25, before they merged.

What gets out about prospects' medicals (`scouting/med_news.rs`) built over main abb9980 on 2026-12-24, before it merged.

What the public makes of workouts (`scouting/workouts.rs`) built over main 79b85fd0 on 2026-12-25, before it merged.

One reading behind the public's boards, ranks and mocks, and today's mock spots (`public::Reading`, `mock_spots`), built over main 13ff9b9a on 2026-12-25, before it merged.

## Quick answers

- Who picks whom? Each club takes the player with the best value on its own board: board grade + position value + need - a top-of-draft damp (`world/recruiting.rs`, `draft_value`, `draft_step`).
- Where does a club's board grade come from? Its own file read (scouts, GM, coaches, combine) blended with the public grade by how sure it is; a GM who trusts himself leans on the public less (`world/pro/scouts.rs`, `read`, `board_from`).
- What is the "public grade"? The December read, put on one scale across positions by the places clubs have to fill, plus a 1-point keyed draw. It orders the pool; the public rank adds his position's value (`world/recruiting.rs`, `draft_reads`, `draft_begin`).
- How much is a quarterback worth over an average position? About 12 board points at grade 85, if the club needs one; an edge rusher graded 90 about 5 (the `BOARD_PER_CAP` comment says 7) (`world/recruiting.rs`, `draft_position_value`, `BOARD_PER_CAP`).
- Why does the best QB go so early? A starting QB almost never reaches free agency, so a club without a young franchise QB adds what it would lose by settling for the next QB on its board to the class's best one, in rounds 1-2 until the first QB is taken (`recruiting.rs`, `qb_scarcity`).
- How does a board weigh one position against another? By the places the league's clubs have to fill there, never by how many men declared: with 10% of the openings at linebacker, a tenth of the board's draftable men are linebackers before position value and need move them. See "What clubs draft for" (`league.rs`, `demand`; `level_rating.rs`, `PositionAligner::by_demand`).
- Does need matter? Yes: need = clamp((line - weakest starter)/2.5, -1.5, 3) + 1 if he is 31+, read past the men the club has already drafted at that position this draft (each pick fills the weakest starting job first; once every starting job is answered, need is -1.5 × 0.37 / the first backup's share of snaps there, so -3.7 at quarterback and -1.5 at kicker), and a starting job with nobody in it is a hole (+3) until a pick fills it (`career::need_planned`, `NEED_FLOOR`, `NEED_CAP`; `DraftRun::made_at`). From round 4 need reads depth too ("Late rounds" below). Before 2026-12-24 a pick only joined the depth chart as a backup, so a club with a weak starter read the same need after taking a man there, and one seed 651 draft took 22.7 quarterbacks (real 12.2), with 17% of clubs taking two or more (real 1.4%; now 17.7 and 1.6%, 40 replays); an empty kicker, punter or snapper job read 0. The line is the line being the league's middle weakest starter at that position (`league::starter_lines`), plus the job the club's coaches want filled there (below), halved in rounds 1-2, × the GM's own style 0.5-1.5 (`career.rs`, `need`; `recruiting.rs`, `draft_value`).
- Do a club's coaches shape its draft? Yes (logic lane L4): each starter's job they would bring a man in over, or release him from, adds a point of need for every 2.5 rating points they read him short of their bar by his last season, up to 2; a man in the two-deep half that; half again where the head coach has the final say. Each man the club drafts at the position answers one (`world/pro/mod.rs`, `coaches_needs`; `recruiting.rs`, `called_need`). See "The coaches' calls" under Picking.
- Does a team with a young franchise QB draft another early? Rarely: need is -8 when its best QB is 82+ and 30 or younger, on the depth chart or on the league's read of his tape, numbers and name, or when he made a Pro Bowl in either of his last two seasons, read once when the draft opens (`career::need_planned`, `FRANCHISE_QB`; `recruiting::franchise_qb`, `DraftRun::franchise`; the public mocks the same), and the QB position value is gated by need (`draft_value`, `qb_gate`). Before 2026-12-24 a 27-year-old Pro Bowl starter rated 81 left his club reading a need, and on the seed 651 world the Eagles took a quarterback in round 2 in 32 of 40 drafts (0.82 a draft behind a Pro Bowl starter 31 or younger, real about 0.15: Mills 2021, Hooker 2023, Milroe 2025).
- Does the combine change a prospect's grade? Not by a flat shift. It adds shared measurements to every club's file, so a club that barely saw him learns a lot (`world/pro/scouts.rs`, `combine`; `world/recruiting.rs`, `combine`). The public's boards move on the published results their own way ("What the public makes of workouts").
- Do freak athletes go early? Yes: +2.0 grade points per full Dynamic Link once he has tested (1.0 on film) (`world/pro/scouts.rs`, `read`, `DRAFT_GIFT`).
- Does his production count? Yes, in every career: 2.5 grade points a spread over the typical starter at his spot, his last season most (`world/production.rs`, `DRAFT_POINTS`; "Production", below).
- What is a grade made of? Four things: his film, his production, his tests and body, and what he can still learn. His page shows his place at his position by each ("Where he stands for the draft"; `world/draft_case.rs`).
- Do small-school players get marked down? Yes: FCS -1, D2/JUCO -5, NAIA -6, D3 -7 grade points, and film reads 1.2× or 1.5× noisier (`world/pro/scouts.rs`, `competition_discount`, `read`).
- Do red flags cost picks? -4 per suspension, -8 per dismissal in every grade; character worry costs up to a few more; very bad reads go on the do-not-draft list (`career.rs`, `PIPELINE.red_flag_discount`; `scouts.rs`, `board_from`).
- Do service academy players go straight to the pros? Only when the rule of their draft year lets them. Otherwise a drafted graduate serves his active duty first while the club holds his rights, and clubs mark him down for the wait. See "Academy graduates" (`world/ncaa.rs`, `active_first`, `reserve_places`; `world/recruiting.rs`, `service_years`).
- Do public boards and mocks move after a workout? Yes, on the published results: a man climbs or falls by how his combine or pro day compares with what men ranked where he was usually run, and most of the talk cools by the draft. See "What the public makes of workouts" (`world/scouting/workouts.rs`).
- Do public boards and mocks hear about medical worries? Yes, from the week after the combine: a club's word that its doctors failed a man or have a major concern may come out on a Wednesday, and boards, mocks and public ranks price it. The clubs' own boards don't read it. See "What gets out about medicals" (`world/scouting/med_news.rs`).
- Who is in the coming draft's class today? Every declared man, and every college player at a four-year school three years out of high school and out of the portal whose time to declare is still running: until the deadline's 3 PM Eastern step in mid-January, and for a team still playing past it until four days after the title game (`world/scouting/public.rs`, `Window::holds`, `class`). See "The class".
- Who declares early? Each underclassman weighs the round he hears against his age, his degree, his family's need, the NIL pay he would give up, his position, a new head coach and his make-up, each a term on the log-odds of going; the mid-December advisory grade redraws it (`world/early_entry.rs`, `lean`; `world/recruiting.rs`, `draft_reads`, `advisory_grades`). See "The December read and declaring".
- Are there draft-day trades? Yes, at the price real clubs pay, the classic chart's gap, in as many picks as it takes (`world/pro/climb.rs`, `on_clock`).
- What does it cost to move from 11 to 1? 1,750 classic points, more than his second (470), his third (210) and next year's first (420) together, so hardly any club can pay it (`climb.rs`, `gap`, `package`).
- How does the undrafted rush work? Each club calls the best left on its board (grade 50+) with a bonus pool; each player picks the best path to the 53 (`world/pro/scouts.rs`, `rush`).
- What does a first pick earn? From 2011, four years at about 5.1% of the cap a year (1.5% at the end of round one, 0.4% in round seven); before 2011 up to twice that at the top, with longer deals (`world/pro/money.rs`, `rookie_terms`, `rookie_scale_share`).
- Are there compensatory picks? From 1994: up to 32 a year at the end of rounds 3-7 for net free agents lost, at most four per club, topped up to 32 with supplemental 7ths; diversity picks from 2021 (`world/pro/trades.rs`, `award_comp_picks`).
- Can an owner overrule the draft room? In round one, with chance 0.15 × his `draft_override`; he takes the first 5-star, or in-state 4-star, in the top 40 left (`world/recruiting.rs`, `draft_step`).
- Can a prospect refuse a club? Rarely: a top QB (score 85+, ego z > 1, a parent or handler deciding) with the first pick held by a weak team, 12%; that club puts him on its do-not-draft list (`world/scouting/predraft.rs`, `choose`, `on_boards`).
- Does a club's hunt change its board? Yes: on draft day the man a club has hunted all year reads 2 points higher on its board, so it trades up for him sooner; a quarterback who refuses your club is taken and his rights traded to the club that wants him most in the next 32 picks, for its pick and its next first. See [hunt.md](hunt.md) (`world/recruiting.rs`, `draft_begin`, `draft_value`; `world/scouting/live.rs`, `refused`).

## The draft order and the slots

- Order: last season's teams sorted by the playoff round they went out in, then record, worst first (`world/nfl_year.rs`, `order_from`, `draft_order`).
- Rounds: 12 through 1992, 8 in 1993, 7 from 1994 (`world/franchise.rs`, `draft_rounds`). Expansion teams' places in 1995, 1999 and 2002 by the real rules (`franchise.rs`, `round_order`).
- Comp slots per round from 1994: rounds 3-7 get 6, 4, 6, 8, 9 (scaled by league size). Until free agency awards them they go to keyed teams (`franchise.rs`, `comp_picks`, `draft_board`). Once awarded they sit at the end of their round, the best value first, diversity picks last (`world/pro/trades.rs`, `board_owners`).
- Traded picks go to their owners; a pick forfeited in a supplemental draft is removed (`trades.rs`, `board_owners`).
- A world smaller than full size keeps every k-th pick (`franchise.rs`, `draft_board`).
- Pick times: round 1 Thursday from 8 PM ET, rounds 2-3 Friday from 7 PM, rounds 4-7 Saturday from noon. Each pick takes 0.6 of its round's clock in rounds 1-3 and 0.5 on Saturday, counted on the board's own rounds (comp picks included), after a 10-minute opening and with 5 minutes between rounds on a day; in a smaller world each pick stands for the real picks it thins out, and a day that would run past the next session or midnight is squeezed (minor bug 159). So round 1 ends near 11:15 PM (10:40 PM with 2026's 8-minute clock), pick 33 comes at 7 PM Friday, round 3 ends near 11 PM and the last pick near 6:20 PM Saturday. Draft-day trades post 2 minutes before their pick (`recruiting.rs`, `pick_stamps`, `draft_end`).

## The class: who can be in the coming draft

One answer everything reads (`world/scouting/public.rs`, `Window`, since 2026-12-24):

- **In the class** (`holds`): he has declared, or he is a college player at a four-year school (no junior college), at least three years out of high school (`YEARS_OUT`, `old_enough`), out of the portal, with time left to declare (`undecided`).
- **His time** (`decides_by`): the declaration deadline, or four days after the title game for a player whose team has a game on or after the deadline and who didn't opt out. Either way it ends with that day's 3 PM Eastern step, when `recruiting::declarations` acts.
- **The public's ranked list** (`ranks`, `prospects`): the men of the class the analysts have a read on, from 1 August before the draft; earlier only a declared man. So an underclassman who hasn't decided keeps his rank through December and early January, and a man who went back to school drops off the day his time runs out, off the weekly boards already out too (`consensus`, `still_in`). A board's risers and fallers and the "Draft stock" news compare only men who can still be in the draft. The first board after the analysts' December read has no risers or fallers, since that read brings the underclassmen on (`board_before`).
- **The clubs' lists** (`listed`): the declared and the seniors (a year past their first draft, `senior`). A club writes up an underclassman once he declares.
- **His next draft** (`next_draft`): the coming one while he is in its class, a later one after that.
- Before 2026-12-24 the public dropped every undeclared man on 1 January, two weeks before the deadline, so its boards, mocks and ranks held only the early entrants until the seniors came in at the deadline. About ten other places kept their own copy of the three-year rule or the deadline, some without the playoff teams' later day.

## The December read and declaring

`world/recruiting.rs`, `draft_reads` (after the regular season):

- Who: college players 3+ years out of high school, not at a junior college.
- Pro position: pro scouts project him at his best NFL position, weighed against an NFL club's room: the men they read that December by position against each position's places on a 53 (`league::depth_slots`), read as one class of 25 with his own place left out (`athlete::pro_open`, `better_position_in`; `recruiting.rs`, `draft_reads`); he moves there on draft morning (`draft_begin`). Before 2026-12-22 they weighed fit alone and listed about 2% of the class's guards at tackle and 1.7% of its defensive tackles on the edge, and almost none the other way (the class sim, `career.rs`, does the same against the men listed so far). Sizes proposed, not confirmed.
- Read: `scout_player` at accuracy 13 (8 for a small-school player whose stats footprint flagged him) on his projected self (`scouting.rs`, `scout_player`). The code comment calls the flagged read "truer", but a lower accuracy in `scout_player` gives a wider error.
- Grade = film + production + room - red flags, and in an open career + his tests (`recruiting.rs`, `public_read`; [open-development.md](open-development.md), "What others see in him"; in a standard career his ceilings already say what his body is). Film = the read of his overall, less the competition discount. Production is the next section. Room = (0.25 + 0.2 × youth) × (what he can become - overall), youth = clamp((23 - age)/3, 0, 1). What he can become is his hidden potential in a standard career and the forecast in an open one ([open-development.md](open-development.md), "What others see in him").
- The parts are kept beside the read (`PersonCal::draft_parts`: `DraftParts` with `film`, `made`, `room` and `tests`); a read from a file before they were kept has none.
- Score (the public's ranking number) = his grade on the clubs' scale ("What clubs draft for", below) + position value × the round's weight where his grade stands (1.0 to pick 32, 0.6 at 96, 0.3 from 192, in between by grade) (`world/draft_scale.rs`, `DraftScale::score`). Before 2026-12-23 it was the raw grade plus position value, so a position whose raw grades run high was projected and mocked too often whatever the clubs' boards said.
- Round = where his score ranks against the draft's slots; beyond the slots he is "round 8", projected undrafted (`career.rs`, `draft_round`). December ranks every man who could come out. Once the last early entrant's days to take it back are over the declared class is read again on its own, and again after each later college all-star game (`recruiting.rs`, `class_is_set`; `clock.rs`, `class_set`).
- Each underclassman draws a first plan from his lean (`world/early_entry.rs`, `lean`), on where he reads on the board as a smooth round: 1 + 7 × (rank - 1) / picks (8 = just past the last pick).
- The lean (early entrants lane, 2026-11-14; every size proposed, not confirmed): chance = logistic(sum of parts), capped 0.97. The parts, in log-odds:
  - The round he hears (`BY_ROUND`, at the top of each round): 3.0, 0.05, -0.85, -1.45, -2.05, -2.45, -2.85, then -3.45 just past the draft and 1.5 less each round further down.
  - Age: +0.55 for a fourth year out of high school, +0.35 more for a fifth; a true junior read past round 2.5 -0.25.
  - Degree done (`cal.graduated`): +0.6.
  - Family need = 0.6 × hardship + 0.4 × clamp(3 × the decider's money want): +1.6 × (need - 0.35).
  - NIL (from 2021): r = NIL income / what going is worth to him (`slot_value`: the era's rookie deal in the middle of his round, `money::rookie_terms`, its guaranteed share × its years + a year of the rest × the share such picks see, `KEEPS`: 0.95, 0.85, 0.75, 0.65, 0.55, 0.5, 0.45; past the draft 0.3 of a year of an undrafted deal); -4.5 × r / (r + 0.3).
  - The rookie scale (2011 CBA): +1.5 for anyone read past the first round, a third of it in the 2012 draft, two thirds in 2013, all from 2014.
  - Position (his pro position): backs +0.45, quarterbacks -0.3, kickers, punters and snappers -0.9.
  - A new head coach this cycle (`hc_changed`): +0.4.
  - Make-up (trait z = (trait - 10)/10): +0.7 ambition, +0.3 ego, +0.25 greed, -0.4 loyalty.
  - The part that weighed most is kept (`cal.declare_why`) and goes in his note: "Declared early ... (projected round 4, weighing most his degree done)"; a prospect read in rounds 1-3 who stays gets a note at the deadline with his reason.
  - Fitted on two test-size worlds' dumped choices (`AFM_ENTRY_DUMP`, debug builds) against the NFL's lists (special eligibility plus degree finishers): 128 in 2021, 100 in 2022, 82 in 2023, 70 in 2025, 63 in 2026; about 95-135 a year in 2016-2020; undrafted underclassmen 28 in the 2021 draft, 5 in 2024 (CBS Sports, April 2025). `entry_check` prints each year beside the real count.
- December 15, the advisory committee (`advisory_grades`; date in `world/clock.rs`; update 2 lane 8, SK21): who asks is every underclassman projected in rounds 1-7 or planning to go. From 1994 the committee answers; from 2014 five names a school (an AI staff sends its five best scores, more for a projected first-rounder; your program sends the names on your list, `own::request_advisory`) with three answers (1, 2, 3 = return to school), before 2014 a round 1-8. Advisory = round(December round + 1.5 × a keyed draw). A junior not sent decides on round(December round + 2.4 × a keyed draw) with no grade. The plan is redrawn from his lean on the middle of that round × your stay-or-go talk's factor (`own::talk_factor`) for your own players.
- Bowl opt-outs: decided on Selection Day's afternoon, once the bowls are set at noon and this December's reads are in (`college.rs`, `opt_outs`; `world/clock.rs`, `afternoon`). To 2026 the reads come a week before; from 2027 both fall on the same Sunday, and before 2026-12-24 the choice was made at noon on the previous December's round and plan. Who: a senior with no season left or an underclassman who plans to go, read inside the draft or within half a draft of it (before 2026-12-25 only rounds 1-3 could, which left 8 to 17 a year). His round counts only the men who are leaving (`leaving_rounds`): the December read ranks every man who could enter, and on the seed 661 world half the men it reads in rounds 4 to 7 were staying in school, which pushed the seniors behind them down (60 men sit out that December, 37 on the old count; at least 78 in the busiest real year). Chance by round for a bowl (`OPT_OUT`): 0.85, 0.62, 0.5, 0.36, 0.28, 0.18, 0.12, and 0.05 undrafted; a major bowl takes a quarter off; the playoff 0.03 in round 1 and 0.005 in rounds 2-3. Times the era's share (`opt_out_era`: next to none to 2015, 0.05 in 2016, 0.45 in 2019, 1.0 from 2022) and his love of the game, competitiveness and his family's money want. At a program you run he asks to see you first (`college-postseason.md`). He says so on his own day before the game (sizes proposed, not confirmed).
- Announcements: each on his own day between his last game (or the advisory date) and the deadline, sooner with competitiveness; seniors who have used their eligibility enter at the deadline; playoff teams' players after their last game (`declarations`, `Declare::Soft`, `Deadline`).
- Withdrawals: a declared early entrant (his plan was to go) with advisory round 5+ withdraws 30% of the time, unless he opted out of his bowl (`declarations`, `Declare::Withdraw`). A senior who passed on his extra COVID year can't: before the early entrants lane thousands of them a year "withdrew" in 2021-2024 and went back to school.
- The COVID year: a senior with only that year left decides at the deadline (`eligibility::covid_return_chance`).

## Production

`world/production.rs` (Cain, 2026-12-24: "a WR with 2-3 elite skills, 50 TDs and MVP must be a first pick"). In standard and open careers alike.

- What it reads: his box score a game in the points the award voters read, plus his play grades where a position has few numbers, lifted or cut 3% a point of schedule (`points`, `Row::of`).
- Against whom: the typical starter at his spot in his own division that season, in spreads, from -2 to 4.5 (`bars`, `season`).
- Which seasons: the last one, and the one before it at half, each by how much of a starter's season he was on the field. A man who barely played reads half a spread under the typical starter (`made`, `BEFORE`, `UNPROVEN`, `PRIOR`).
- Smaller divisions: FCS numbers count half, the ones below a third (`level`).
- Who reads it: the December read, the public desks and every club's board (`recruiting::draft_reads`; `pro/scouts.rs`, `read_src`). A two-year star reads about 2.3 spreads, 5.9 points.
- A world whose games keep no box scores has no production to read (`Production::made`).
- The size comes from three full worlds (seeds 421, 431 and 451) and 20 real drafts of award winners and stat leaders (`data/real-world/production_draft.json`; `production_check`, or the Draft check workflow with `check` on `production`). Shares in round 1 / rounds 2-3 / rounds 4-7 / undrafted:

| Points a spread | Award winners | Stat leaders | Best season at his position |
| --- | --- | --- | --- |
| Real | 66 / 21 / 12 / 0 | 20 / 28 / 27 / 24 | about 62 / 24 / 13 / 1 |
| 0 (before) | 35 / 16 / 24 / 25 | 32 / 14 / 14 / 40 | 36 / 27 / 23 / 14 |
| 1.6 | 38 / 21 / 28 / 13 | | 48 / 38 / 7 / 7 |
| 2.5 (used) | 40 / 26 / 24 / 10 | 34 / 19 / 29 / 18 | 53 / 37 / 3 / 7 |
| 4 | 46 / 25 / 22 / 7 | | 66 / 25 / 2 / 7 |

- The first round stays as good: its men average 79.0 overall at any of these sizes. Past 2.5 the stat leaders, already in round 1 more often than in real drafts, go higher still. Proposed, not confirmed.

## All-star games, combine and pro days

- All-star invites by December score, in order Senior Bowl (110), Shrine (110), HBCU Legacy (90, from 2022, HBCU conferences only), NFLPA (100, from 2012); at most two of each specialist. Skips: the top 15 of the pool in round 1 60%, the rest of round 1 35%, round 2 10%, others 2% (`recruiting.rs`, `all_star_invites`).
- All-star week: every club's area scout (and a national at the Senior Bowl) files a look, and the public grade and score move 0.3 × (an accuracy-16 read - grade), capped ±2 (`recruiting.rs`, `all_star_game`; `world/pro/scouts.rs`, `all_star`).
- Combine invites: the best 330 (× world scale) declared prospects by the staffs' reads, and anyone projected in rounds 1-7 past that (real 319-337 a year, nflverse 2000-2026; minor bug 97) (`recruiting.rs`, `combine_invites`).
- Combine: shared measurements into every file (none in a year its workouts were cancelled; none for a prospect who chose to skip them), the clubs' interviews (60, 45 from 2020), a note on anyone whose published results are 1.8 sd above his position's invitees and a news line on the one of them his day moved most (`best_testers`, `Workout::worth`; since 2026-12-25 the results, not his ratings), and one "combine moment" for the 40 furthest under what his weight predicts (4.25 + 0.0042 × (weight - 180)), if 0.12 s or more (`recruiting.rs`, `combine`; `scouts.rs`, `combine`; `world/scouting/predraft.rs`, `combine_moments`).
- Pro days: March to early April, FBS and FCS programs only; untested prospects measured (hand times, 0.05 s fast); clubs grading him 66+ send a coach (`world/nfl_year.rs`, `new_season`; `scouts.rs`, `pro_day`; `world/scouting/file.rs`, `tests`). Each is counted (SK20): clubs whose best read there is 60+ came, 74+ sent a head man; kept three years in `Scouting::pro_days` and read by recruiting ([scouting.md](scouting.md), "The fresh look").
- Pre-draft training: every declared prospect's speed, acceleration and agility measurements read up to +2.0 points for a hard worker with money (2 × clamp((work ethic - 6)/12) × (0.5 + 0.5 × money)), less the staff's test-reading discount (`world/scouting/file.rs`, `read`, `training`). The "testing camp" choice flag is shown in words only; nothing reads it.

## The prospect's own choices

`world/scouting/predraft.rs`, `choose` (January 20) and the spring:

- Skip the combine workouts (test at the pro day): round 1, 0.25 + 0.1 × ego z (positive ego only).
- Turn down the Senior Bowl: rounds 1-2, 0.2 + 0.1 × ego z (positive ego only).
- Testing camp: 0.35 + 0.15 × work ethic z + 0.3 × money. Words only.
- A round-1 QB throws for only some clubs: 40%. Words only.
- Turn down a club's top-30 visit: round 1 and score 80+, 0.08 + 0.05 × ego z (positive ego only) per club; that club's file gets no visit (`declines`).
- Leaks: Wednesdays in March-April, each club 35% a week; 0.15 + 0.2 × GM overconfidence of them are smokescreens (`leaks`). On draft morning a club picking within 10 places ahead of a leaking club adds up to 1.5 × (1 - GM skill/20, max 0.8) per leak (0.9 × for a fake), capped 2 points (`leak_pull`, `on_boards`).
- Your war room can plant a leak (`plant`); other clubs read it the same way. A leak you tell one GM on a call is heard by his club only (`Leak.to`, live talks lane N5e). Your staff's read of a leak (real or smoke) is `persona::draft::smoke::read`, from the club's record, its visits, its need and its slot, never the truth (`live-talks.md`, "Live talks v3, lane N5e").
- In the undrafted rush your club's offer also weighs a man's word of you: 1.0 roster place of path per point of his trust in you over 0.5 (`persona::draft::remember::rush_pull`; proposed, not confirmed). Other clubs are unchanged.

## What gets out about medicals

`world/scouting/med_news.rs` (2026-12-24; every size proposed, not confirmed). Before it, a man every club's doctors had failed kept his public rank until draft night.

- **What can come out**: one club's verdict on one man, a failed physical or a major concern (`pro/scouts.rs`, `doctors_word`, the same verdict its board uses). Only from doctors who examined him (the combine, a top-30 visit) and only over a major or moderate injury on his record. Never a doctor's number, his durability, or how many clubs kept quiet. A man who is only frail, with no injury to talk about, makes no news.
- **When**: every Wednesday night after the combine ends and before the draft, in Thursday morning's news. For a man projected in rounds 1-2 a club that failed him talks 6% of weeks and one with a major concern 2.5% (`FAILED_OUT`, `MAJOR_OUT`), twice that in the last two weeks, once the April rechecks are in (`RECHECKED`, `RECHECK_DAYS`); rounds 3-4 at 0.6 of it, rounds 5-7 at 0.3, a man read as undrafted never (`asked_about`). Your own club's doctors keep quiet.
- **What it costs him with the public**: (6 × clubs that failed him + 4.5 × clubs with a major concern) / (clubs out + 4) grade points (`price`; `FAILED_COST`, `MAJOR_COST`, `DOUBT`). One club's word counts a fifth of what it costs him on that club's board, four clubs' half.
- **Who reads it**: the desks' boards and mocks and the consensus (`public.rs`, `Reading`), the public rank all spring (`board.rs`, `public_ranks`) and on draft night (`recruiting.rs`, `draft_begin_on`), and your staff's mock in the draft room (`lane_draftroom/sim.rs`). December's read itself never moves, so the clubs' boards, which blend it, are unchanged: each club has its own doctors.
- **Where you see it**: a news line at the first word, the first failed physical and the fourth club; the public boards' rows, the pre-draft season's Medical worries, his file, and "Medical worry" on your own players' draft outlook.
- **Real**: in 2026 four or five clubs' doctors were reported to have flagged Jermod McCoy's knee after the combine; a last mock still had him 18th and he went 101st. In 2016 the worries over Jaylon Smith's and Myles Jack's knees were in the news weeks before they fell to round two.
- **Measured** on the 2026 draft of two full-size worlds (stand-in games), the public's read on draft day without the news and with it. Seed 651: 21 men in the news; of the public's top 50, 3 went undrafted without it and 0 with it, of its top 100, 8 and 5; the men 30 to 32 clubs had failed fell from 31st, 37th and 42nd to 96th, 118th and 123rd and went undrafted. Seed 421: 42 men in the news; the top 100 kept 5 undrafted men, and a man 13 clubs had failed fell from 24th to 52nd (he went 259th). First-rounders named in the desks' mocks moved by two at most. One club's major concern costs a man about 10 places in the public's top 60. Such a man can still go early: his own worried club isn't the one that takes him.

## What the public makes of workouts

`world/scouting/workouts.rs` (2026-12-25; every size proposed, not confirmed). Before it nothing after December read a workout, so no public board, mock or rank moved on the combine or a pro day.

- **What it reads**: the published results (`file::tests`, the six drills everyone sees on his file) and his weight that day, never a rating, his potential or a club's file. Against the real combine men at his position: each drill's average at his weight, its spread and what a spread better has gone with in log picks (`data/real-world/workout_stock.csv`, nflverse 2005-2025). A pro day's hand-timed 40 has its 0.05 s added back (`HAND_TIME`).
- **His stock** (`Workout::stock`): what the day was worth less what men picked where the public had him that morning usually show (`EXPECTED`: 0.94 log picks at the top, 0.195 less for each log place down). So a first-rounder who tests like a first-rounder stays put.
- **How far it moves him** (`moved`, `lift`): stock × (0.5 + 0.4 × e^(-days/21)) log places, at 3.2 points of the public's scale to a log place (`SETTLED`, `BUZZ`, `BUZZ_DAYS`, `POINTS`). 0.69 halves his place. Just over half of the first move is left in late April.
- **When**: the night the combine ends for everyone who worked out there, and at his school's pro day for a man who didn't (`combine`, `pro_day`). A man who tests nowhere, a kicker, a punter and a long snapper don't move.
- **Who reads it**: `public::spring_news` adds it to the medical news, and the desks' boards and mocks, the consensus, the public rank and draft night's public order all read that. December's read (`cal.draft_read`) never moves, so the clubs' boards are unchanged: each club files the measurements itself.
- **Where you see it**: a line on the public boards' rows, "Moved by their workouts" on the pre-draft page, his file, and "Up" or "Down after his workout" on your own players' draft outlook, once it moved him a fifth of his place (`TALKED`, `words`).
- **The rank past 50**: the public rank follows the desks' boards as deep as they go, 100 names each (`public::deep_consensus`). Before, a man who slipped off the consensus top 50 went where the score alone had him, often past 80th.
- **An analyst's own second thoughts** drift over 8 weeks (`drift`, `DRIFT_WEEKS`). Drawn new each week, they moved a top-40 man a third of his place with no news.
- **Real**: after the 2025 and 2026 combines the top 40's three biggest risers climbed 8 to 27 places on the consensus and the three biggest fallers dropped 5 to 13, a spread of about 0.4 log places; Dillon Thieneman went 40th, 13th, then 21st two weeks out (`workout_stock.json`).
- **Measured** on the 2026 draft of one full-size world (seed 651, stand-in games, `workout_check`), the day before the combine's results against a week after: a spread of 0.38 in the top 40, and none without the workouts. The median man there moved about a fifth of his place. Three men from 47th to 77th came into the top 32; the biggest falls inside the first round were 25 to 44 places, longer than the real ones, two of them quarterbacks with 5.12 and 5.44 in the 40. Of the public's top 100 on draft morning, 4 went undrafted with the workouts and 4 without.

## Public rank and mock spot

Two different public numbers about the same prospect on the same day (`world/scouting/public.rs`, `board.rs`; sizes proposed, not confirmed):

- **Public rank**: his place in the class by the analysts' big boards together, whoever picks where. The consensus top 50, then the rest of the desks' 100-deep boards, then the public's score (`board::public_ranks`). A man on one desk's board only counts for that one desk, so he ranks far lower than that desk has him.
- **Mock spot**: the pick, or the span from his earliest to his latest, where the desks' latest mocks have him, and how many of them do (`public::mock_spots`: "12 · 1 of 3 mocks"). A mock gives each club the best value for it: his place on that desk's board, the club's need and the one chance at the class's best quarterback. Boards come out on Tuesdays, mocks on Thursdays, from mid-December to the draft.
- **Only today's mocks count.** A man a desk has dropped from round one is no longer mocked there. Until 2026-12-25 the draft board and the draft outlook showed the best pick any desk had ever given him that season.
- **One reading behind both** (`public::Reading`): December's raw grades on the draft's one scale ("What clubs draft for") as the class and the league's open places stand on the day the boards are drawn, plus the spring's news. It stands until the next boards, for Thursday's mocks, the ranks past the boards and the desks' grades of the clubs' classes after the draft (`Season::reading`, `Reading::standing`); when the class is read again (December, late January) it starts over. Until 2026-12-25 the boards and ranks used the score fixed in December or January and only the mocks read the league's open places anew, so a position the clubs ran short of climbed in the mocks and not on the boards. Read anew on a Thursday the contracts had just run out, it put 13 quarterbacks in the mocks' first rounds.
- **Measured** (`mock_check <world> gap <day>`, the seed 651 world's 2026 class, each Friday from 9 January to draft morning, his earliest pick in a mock against his public rank): the middle man stands 10 to 17 places apart, the widest each week 57 to 74, 1 to 13 of about 60 men over 50 places and nobody over 100. Before, the number on the draft board stood 25 to 41 places off for the middle man, 120 to 584 at the widest and about 10 men a week over 100; the latest mocks alone 12 to 17, 77 to 574 and 2 a week. What is left is one desk that sees a man better than the others do, and a club's need.
- **Real**: Cole Strange went 29th where boards had him about 80th, Alex Leatherwood 17th from 45th, and a first-rounder on average about 9 places from his consensus rank (public write-ups, read through web search). A single analyst's mock strays further than the picks do.

## A club's board

`world/pro/scouts.rs`, `read` and `board_from` (draft morning, `world/recruiting.rs`, `draft_begin`):

- Its read of each prospect it filed: grade (as on [scouting.md](scouting.md)), its variance, its character risk.
- Put on the draft's one scale with every position (`level_rating.rs`, `PositionAligner::for_draft`; "What clubs draft for" below). Specialists climb a ladder against the class instead, capped at the grade found at 18% of the draft (kickers), 27% (punters), 70% (long snappers).
- Blend: weight on its own read 1/max(var, 0.25); on the public grade (1.5 - GM overconfidence)/16.
- Character: minus 1.0 × max(risk - 0.5, 0). Do-not-draft if risk ≥ 2.5, or a dismissal with risk ≥ 1.0.
- Hard minimums (SK17): do-not-draft under one of the GM's own lines (`own::ai_minimums`, keyed by the GM; about a third hold one), or at your club under one of yours set to drop.
- The read itself carries the shared tape tilt, the analytics look, a member club's service list in the fall, area contacts and your word as a college coach (`own::word_lift`) ([scouting.md](scouting.md), "The fresh look").
- The job he'd play for this club (role grading, 2026-11-15; `world/pro/roles.rs`, `role`; `scouts.rs`, `club_role` and `board_from`). Each club grades a wide receiver as an outside or a slot receiver, a corner as an outside corner or a nickel, a safety as a deep or a box safety in a single-high shell (Cover 3, man pressure) and as one two-deep safety in a two-high shell (Cover 2 leans 0.75 deep, quarters even), an edge as a 4-3 hand-down end or a 3-4 stand-up rusher by its front, a tackle as a three-technique or nose in a 4-3 and a 3-4 end or nose in a 3-4, a linebacker as a Mike, Will or (4-3 only) Sam. His rating at a job is 0.35 × (that job's lean - the mean of his position's other jobs' leans) / 2 on the depth chart's spot leans (`spots::lean_value`; the receiver's two, the edge's two and the 3-4 end are new leans of the same shape in `roles.rs`). A part-time job loses 6 points per share of snaps it misses, at the engine's shares: nickel, Sam and a 3-4 nose 0.65 of snaps in sub packages, the slot by the offense's three-receiver share (air raid and spread 0.95, West Coast 0.6, wide zone 0.5, power gap 0.4). He is graded at the best of the club's jobs, read from the club's own file (each attribute's centre, his listed size), centred on the club's filed prospects at his position so a position keeps its place on the board. Stored per prospect in `Board.role`. All sizes proposed, not confirmed.
- A prospect it never filed: the public grade + 3 × a keyed draw.
- Scheme fit (every club, yours too): + 2.0 × the final say's fit weight (coach 1.4, GM 1.0, owner 0.9; `office::Power::fit_weight`) × his fit to the club's own systems as its own file reads him (`readers::read`, then `systems::read_fit` on the attribute centres it has seen). No fit until the file has seen every attribute the systems ask about. Stored per prospect in `Board.fit` (`FIT_BOARD`, `club_fit`; proposed, not confirmed: the market's size). A 3-4 club and a 4-3 club grade the same edge rusher apart this way.
- What it does not read: the GM's position fixation (only the market reads it, `world/pro/market.rs`) or the GM's film lean.

## What clubs draft for

`league.rs`, `demand`, `Team::openings`, `leave_chance`; `level_rating.rs`, `PositionAligner::by_demand` (2026-12-22; sizes proposed, not confirmed):

- **The places**: each club's roster places at a position (`depth_slots`). A place nobody holds is open; a place held is open by the chance the man is gone in a year: 0.19 + 0.22 / (1 + e^(-(age - the position's retirement age + 0.7)/0.8)), fitted on every opening-day roster of 2013-2025. A position's share of the league's open places is its demand. It moves with the league: an old linebacker room opens places.
- **The scale**: a position climbs a ladder of three rungs, at 12%, 35% and all of its share of the picks. Its man at each rung is worth the whole class's grade at the same depth. A man between two rungs falls between their grades; past either end he moves at the ladder's own slope. The ladders set the order. The board's best then stand as far apart as the class's best (its 1st, 2nd, 4th, 8th and so on read the class's grade at the same rank), so a club's own opinion moves men no further than it did: 2.4 first-rounders a class from outside the public top 50 before, 2.6 now, 1 to 3 in real drafts. Position value, need, fit and each club's own read come on top.
- **No quota**: nothing counts picks by position. A club still takes the best value on its own board.
- **Real life**: places times how often they open gives QB 4.5%, RB 9.7, WR 12.8, TE 7.2, OT 6.7, IOL 9.7, EDGE 10.2, DT 9.7, LB 9.8, CB 11.4, S 8.4; the real drafts gave 4.8, 8.8, 12.7, 5.8, 8.3, 8.4, 11.0, 8.3, 10.1, 12.2, 7.9. A position group's picks swing from year to year by half to four fifths of what chance alone would give, so clubs fill places more than they follow the class (`data/real-world/draft_demand.json`).
- **Before**: each position was lined up on its own entrants (their middle man and best 1%), so every position went at about the same rate per man who declared.
- **Measured** on 12 classes of the class sim, same seeds, drafted share before, now (on main's weights by frame) and real: LB 7.7, 9.9, 10.1; EDGE 10.0, 10.7, 11.0; IOL 11.4, 9.3, 8.4; OT 10.8, 7.7, 8.3; DT 8.7, 9.9, 8.3; TE 5.7, 5.6, 5.8; CB 10.9, 12.0, 12.2; S 7.1, 7.5, 7.9; WR 12.5, 12.1, 12.7; RB 7.1, 7.3, 8.8; QB 6.3, 6.0, 4.8. Summed gap to real 15.0 points before, 7.8 now.
- **In a living world** (quarter size, seed 709, six drafts, 390 picks, each made on both scales from the same morning): LB 7.2 to 10.0, IOL 12.8 to 8.5, EDGE 15.9 to 12.1, RB 6.2 to 8.5; TE 3.6 to 8.7 and OT 7.7 to 5.1 go past real, on 20 to 34 picks each. Summed gap 22.1 to 16.1, where chance alone gives about 12 on so few picks (`draft_need_check demand new`).
- **Your board** reads the same scale (`scouting/board.rs`, `seat_grades`). So do the December read and its rounds, the public desks' boards and mocks, your staff's mock and the class sim's projected picks (`world/draft_scale.rs`, `DraftScale`, `worth`; `career.rs`, `projected_picks`; 2026-12-23). They keep their own errors, and none reads a club's board, its coaches' calls or the man it hunts.
- **Your moves on it** (2026-12-24; `scouting/board.rs`, `place`, `ordered`): a man you move holds the place you gave him (`SeatBoard::moved`, for that draft), whatever is reported on him later, until you move someone past him or give him back to your staff ("Back to No. ..." on the board). Everyone else stands in your staff's order around the men you placed, so new reports keep moving them. On draft night the places count the men already taken, so the ones left keep their order. A settled split in a meeting moves its man the same way, and settling between leaves him where he is (`own.rs`, `settle`). Before, one move stored the whole top 400 as your order and later reports moved nobody on it. A save from then loads with the same order: the longest run of men in your staff's order goes back to the staff, the rest count as your moves (`thaw`). A place, not a grade, is kept because the grades themselves move: on a small world (seed 863) the 10th man's grade went from 77 in January to 86 in April, so a man held at his January grade fell about 6 places near the top. "Your board" on the prospect card, the prospects table, the combine floor and the scouting file reads the whole board (`yours`), moves or none.
- **How well the public reads it** (`mock_check`, the seed 661 world from December 2025, drafts 2026 and 2027, before the shared scale and after; real in `data/real-world/mock_accuracy.json`): the summed gap between the positions mocked in round one and picked there 40 to 25 points, between the positions read as drafted and drafted 35 to 15; first-rounders a last mock names 15 to 18 (real about 25), right clubs 1.2 and 1.3 (real 5 to 9, and chance alone gives about 0.6), points of 96 18 to 21 (real 37); the consensus board's top 50 picked in the first 50 61% to 66% (real 80%); early entrants in 2027 46 to 51 (real 58 to 128). Knowing the public's own read exactly would name 22, so most of what is left is that read, which only the all-star games move after December.

## Picking

`world/recruiting.rs`, `draft_value` and `draft_step`. Each pick looks at the top 300 left by the public order plus the best 60 left on the club's own board below them, so a sleeper its scouts love is in reach (`candidates`, 2026-11-15; 60 proposed, not confirmed). The live draft's trade calls weigh each club's same list (`scouting/live.rs`, `offers`).

- Round factor rf: rounds 1-2 1.0, 3-4 0.6, 5-7 0.3.
- Position value = 140 × (market value at his position - at an average position), market value = 0.004 + (top-five share - 0.004) × clamp((grade - 66)/24, 0, 1)^1.6, on draft-day top-five shares: QB 0.234, EDGE 0.148, OT 0.135, CB 0.131, DT 0.112, WR 0.110, TE 0.090, RB 0.088, LB 0.080, S and IOL 0.075, K 0.023, P 0.015, LS 0.007; average 0.111 (`draft_top5`, `market_value`, `VETERAN_MEAN`).
- QB gate: position value × max(clamp((need + 2)/4, 0.2, 1), 1 - (pick - 1)/8), so at the first picks any team takes the best QB.
- Damp: a great player at a position other than QB, EDGE or OT loses 0.35 × (grade - 85) × (1 - (pick - 1)/10) near the top.
- Need: the depth chart against the league's middle weakest starter at the position (`DraftRun::need`, `career::need_at`, `league::starter_lines`; before 2026-12-22 one line of 78 for every position, so the weakest of three guards and centers read as a hole at most clubs and the one tight end didn't; the public mocks read the same lines since 2026-12-23; the market, trades and the hunt still read 78, `career::need`) plus the coaches' part (below) and, from round 4, the places behind the starters (next bullet), × 0.5 in rounds 1-2 × the GM's style (0.5 + a keyed uniform, fixed for the team).
- Late rounds (2026-12-24): a pick answers a need only as far as men taken in its round turn into that player, over an undrafted man (`career::need_in_round`; sizes proposed, not confirmed).
  - A starter's job: need above 0 counts 1.0 in rounds 1-3, then 0.55, 0.45, 0.20 and 0.15 (`FINDS_A_STARTER`; 43% of real third-rounders start by their second season, 25, 21, 11 and 8% after that, 3% of the undrafted). Need below 0 stays whole.
  - A backup place: 0 in rounds 1-3, then 0.91, 0.84, 0.64 and 0.45 (`FINDS_DEPTH`; 88% of real third-rounders play six games or more as rookies, 82, 77, 63 and 50% after that, 19% of the undrafted).
  - Which backup place: at each position the one the club most wants filled, how far its man falls short of the league's middle man at that place (2.5 points a step, up to 3; an empty place 3) × how much such a man plays (`career::depth_need`, `backup_snaps`, `league::depth_lines`: the third corner 0.59 of the snaps, the second tight end 0.49, the backup quarterback 0.15).
  - The real numbers are in `data/real-world/late_picks.json`.
- Specialists only with need above 0, and never two at one specialist spot in a draft. A kicker, punter or snapper has one job and that job is filled whoever the club drafts: of about 12 clubs a season with a new kicker in week 1, 8 sign a veteran and as many undrafted rookies as drafted ones win the rest. So a pick answers the need only by the man's lead over the best man the club, on its own board, could expect to sign once the draft is over, one point of need for every 2.5 rating points (`DraftRun::over_free_man`; each man left is gone by then or not by his public rank against the picks to come, `climb::gone_by`). No count is set anywhere.
- Specialists a draft, 40 replays (real 2.15 kickers, 1.96 punters and 0.35 snappers, nflverse 2000-2025; 2.2, 2.3 and 0.8 over the last ten): seed 651's 2026 draft 1.8, 2.6 and 0.0 (5.0, 4.2 and 1.5 earlier the same day, when need read only starting jobs, so a below-par kicker was a club's one need left late), seed 451's 3.1, 3.0 and 0.3 (5.3, 3.0 and 2.0). Clubs taking two or more quarterbacks: 0.0% and 2.9% (1.7% and 9.0%; real 1.4%). Still off: about 8 defensive linemen too many in rounds 5-7, too few receivers and tight ends in one world or the other, and too many quarterbacks in rounds 1-3 (12.6 and 9.4, real 5.4). Codex's rule of only a generational kicker or punter in round 7 and no snapper was not taken.
- A club with no man left it can take passes its pick, and the draft goes on for the rest (before 2026-12-24 the whole draft ended, `draft_step`). Your staff's pick on the clock is under "The live draft" below.
- The one franchise chance (realism audit item 4, 2026-11-25): in rounds 1-2, until the draft's first QB is taken, a club whose own starter is not a young franchise QB (`career::need` above -7) adds the full drop from the best QB on its own board to the second best (worth = board grade + QB position value × rf) to the best one. Only the best QB on its board gets it, and nobody once a QB is gone; a club with a young franchise QB never does (`qb_scarcity`, `draft_scale::franchise_chance`, `QB_SCARCITY` 1.0; proposed, not confirmed). On the seed 321 world rebuilt on the stand-in: first picks QBs 33% to 60% (real 73%), top 5 18% to 25% (28.5%), top 10 12% to 17% (19.1%), round one 3.2 to 3.5 a draft (3.0); half the drop, lifting the best QB left each time, gave 53% but 4.4 in round one (`draft_qb_check`).
- Value = grade + position value + need - damp + the franchise chance; the highest wins. The pick's reason names need (need ≥ 1: the coaches' call by the man's name, "their coaches wanted a man over X, their starter at S", where their part is at least the desk's, else "they were thin behind their starters at X" where the backup places weigh more, else the weakest starter's rating, or that they had nobody there), premium position (value ≥ 2, with the rookie-deal saving), a trade up, or best player left.
- A pick joins the club's depth chart at once as a background member, so the next pick's need sees him (`draft_step`).
- The coaches' calls (logic lane L4, 2026-12-10): when the draft opens every club's coaches make their calls on every man, the league's marks read once for every club (`roster_call::club_calls_at`, `LevelMarks::nfl`; your staff's calls at your club). Each starter's job they would bring a man in over or release him from adds (their bar - their read of him at his last season) / 2.5 points of need at the position, up to 2 (`COACHES_STEP`, `COACHES_NEED`); a man in the two-deep behind the starters half that (`COACHES_DEPTH`); 1.5 times as much where the head coach has the final say (`COACH_SAY`); Keep and the camp bodies nothing (`pro::coaches_needs`, kept on the run as `DraftRun::called`). From round 4 a call for a man in the two-deep counts as a backup place, and the others as a starter's job ("Late rounds" above; `club_need`). The club's next open call at a position counts, starters first and the job wanted filled most first; each man it drafts there answers one (`called_need`). The QB gate and the franchise chance read the same need. The public reads (the desks' mocks, your war room's mock of other clubs) still read only the depth chart. Sizes proposed, not confirmed. Measured with `draft_need_check` on seed 557 (the staff urgency spec, "The draft, measured"): round 1 picks went to another man 17% of the time, positions stayed as close to real, and a club's second man at one spot in rounds 1-3 fell from 6.8% to 4.3% of picks.

## Trades on the clock

`world/pro/climb.rs` (gap 4 of the 12-22 gap read, 2026-12-23; sizes proposed, not confirmed). `on_clock` is AI to AI, never your club unless you act:

- **The market's price** is the classic chart's gap between the two picks that swap (`gap`), whatever chart each GM reads for himself: real buyers paid 1.00 of it at the median in rounds one and two and 0.79 to 0.97 in rounds three to five, at the top as in the middle (nflverse `trades.csv`, 2010-2025). Before, the club on the clock sold on its own chart, and most GMs of 2026 read the surplus chart, where pick 1 is worth 1.6 times pick 11, so pick 43 moved a club from 11 to 1.
- **Who calls** (`bids`): every club in the next 32 picks (`REACH`), by round (`CALLS` 2.5, 5.0, 2.5, 0.8, 0.7, 0.25, 0.25) x its GM's own appetite for deals (`bargain::style`, 0.15 to 0.85) x 1 / (1 + (places / 9 in round one, 14 after)^2) (`FAR`).
- **What it would pay**: what the best man on its board is worth to it over whom it expects by waiting (each man still there or not by the public order, `gone_by`), x the chance that man is gone by then. A man is worth the slot he'd go at on its own board, and one who stands clear of the rest more than pick 1. Its GM goes 0.6 to 1 of the way from the chart's price to that, by his trust in his own grades (`believed`, `CONVICTION`, `OVERTRUST`). It pays when that beats the picks by 15% (`EDGE`).
- **What the seller takes** (`least`): the chart's price, or as much more as covers the man he gives up on the same terms.
- **A rival on the phone** lifts the price half of the way from the chart's to what the second club would pay (`bid_to`, `BIDDING`).
- **The picks** (`package`): up to five on top of the swap (`MOST`), each at least 12% of the price, this draft's first, then next year's with them, then, for a move into round one only, the year after's (`horizon`; of 610 real pick-for-pick trades on draft days 2002-2025, 3 of the 127 for a first held a pick two drafts away and 1 of the 483 for a later pick; before, a club gave a first two drafts away to move from 96 to 77); the set that costs the buyer least. A later draft's pick is priced as the same pick a round later for each draft ahead, 0.5 to 1.5 rounds by how long that club can wait (`trades::rounds_a_draft`; next year's mid first is 0.42 of this year's on the classic chart, real 0.40; it was 0.85). A pick is promised once a night (`DraftRun::promised`).
- A GM on the surplus chart mixes 0.35 of it into what picks are worth to him (`OWN_CHART`): he sells at the market's price more readily and moves up less often.
- Measured with `draft_trade_check` on the 2026 drafts of three full worlds (seeds 421, 451 and 651), 24 drafts each, before, after and real (nflverse, 2010-2025; the top five and ten 2006-2025):

  | | before | after | real |
  |---|---|---|---|
  | first-round moves a draft | 10.2 | 4.4 | 5.1 |
  | into the top ten | 2.7 | 2.0 | 1.2 |
  | into the top five | 1.3 | 1.0 | 0.35, and about 0.4 more before draft night |
  | price of a top-five pick, of the chart's gap | 0.3 to 0.8 | 1.0 or more | about 1.0 |
  | price in round two | 1.8 to 2.2 | 1.0 | 1.0 |
  | picks added in round one | 1.0 | 1.9 | 1.7 |
  | all trades | 37.8 | 23.8 | about 32 |
  | round two moves | 7.1 | 3.0 | 6.5 |

  The top five swing with the class: none in seed 421, 1.6 a draft in 651.
- Charts (`world/pro/trades.rs`, `CLASSIC`, `SURPLUS`): classic pick 1 3,000, pick 32 590, pick 64 270, pick 224 2; surplus pick 1 3,000, pick 32 1,400, pick 64 980, pick 224 200. A new GM uses the classic chart with chance 0.85 - 0.5 × era (era 0 in 1995 to 1 in 2025) (`world/pro/office.rs`, `new_gm`).

## The live draft (your war room)

`world/scouting/live.rs`:

- Opens on draft day when you run an NFL club that holds a pick (an assistant's club drafts on its own, `readers::seat_front_office`; checked over main fc365765 on 2026-12-24, before it merged); AI picks run to your turn (`start`, `advance`).
- The draft runs three days (the six-part day): round 1 the first night, rounds 2 and 3 the second, 4 to 7 the last day (`world/recruiting.rs`, `night_of`). Each night's picks join their clubs that night, each at its own minute (`draft_night`, `commit_picks`, `pick_stamps`). After a night's last pick your war room waits for the next night while the clock runs on (`LiveDraft.waiting`, `holds`, `open_night`). See [clock.md](clock.md).
- Pick clock (minutes): 15 in round 1, 10 in round 2 and 5 after until 2007; then 10, 7, 5 for rounds 3-6, 4 in round 7; round 1 is 8 from 2026 (`clock_minutes`). If time runs out the next club in the round jumps in and you pick after it (`timeout`).
- Your staff's pick: the man at the top of what's left on your board when you moved him up there yourself, otherwise the best on the club's own values, with a man you moved graded as the staff's men beside him (`over`). Never a man on your do-not-draft list or one the club wouldn't take (`staff_choice`; `world/scouting/board.rs`, `ordered`).
- Offers while you're on the clock: the clubs that would pay most to come up, at most three, at the price AI clubs pay each other, with a rival's bid (`offers`, `climb::offers`).
- Trading up: the club above asks from your next pick what it would take from anyone, and at least what another club on the phone would pay (`quote`, `climb::quote`, `trade_up`).
- Tiers on your board by rank per team: top-ten grades, round 1, late 1-2, round 2, 2-3, round 3, rounds 4-5, rounds 6-7 (`board.rs`, `tier_of_rank`). "Out on a limb" = 12 places or 35% of your rank from the public (`board.rs`, `limb`).

## The draft room (update 2, lane 9C)

`afm-game`, `lane_draftroom/room.rs`, `view` (the war room's data plus the board), `lane_draftroom/sim.rs`, `run`:

- The chance a man is there at your pick: your staff's mock run 400 times (`RUNS`) from the pick on the clock to your next one. Each club takes the best of the public grade + what his position is worth at the pick + its need off its depth chart at that round, backup places included (`DraftRun::need_at_pick`), a specialist's only by his lead over the man left after the draft on the public grades (`draft_scale::worth`, what the clubs' own value starts from; position value left out before 2026-12-23) + the franchise chance on the best QB left + a class draw (sd 2.0, `PLAYER_SD`) + its own draw (sd 2.2, `CLUB_SD`). Kickers, punters and snappers only from round 4 with need above 0. Never a club's own board. A fixed stream: the same room gives the same numbers.
- Candidates: the public's top (2 × picks away + 40). Anyone below them is there for sure.
- The strip: the next six picks before yours (not your own), each club's top three needs (need above 0) and the mock's most frequent pick with its share.
- Your pick: the best need-fit (top three needs) with a chance of 50%+, else the best man with 50%+.
- Your needs: your club's starting jobs (`scouting/jobs.rs`; [scouting.md](scouting.md), "Your open jobs") on the needs map, Hole 100, Thin 75, Average 45, Solid 20, Strength 5; 0.6 × the fall still to come + 0.4 × the one after; the job that asks most at a position decides; the kicker and punter left out (`own_needs`). A job you closed, or drafted a man for in rounds 1-3 of this draft, asks for 5 (NFL Ground lane NF2, over main 28eef41 on 2026-12-25; before that a job stayed on the list after you had drafted a man for it).
- Cards: your top 40 on a board that keeps the men taken (their grade from your club's board), so the numbers don't move. Flags: V on your top-30 visit list, M your doctors' medical grade 2+ (a major concern; `readers::read`), C your board's character risk 1.0+.
- Trade calls: values on your GM's chart (`trades::chart`, classic or surplus); a later draft's pick as the same pick a round later for each draft ahead (`climb::future_points`). Analytics speaks when 6+ of 10 mocks keep one of your top 15 need-fits there at the caller's pick, else your director.
- Picks so far: amber when a man went 4+ picks before your board had him.

`lane_draftroom/outlook.rs`, `view` (college and high school seats):

- Who: at a college, its players in college or declared with high school class + 3 ≤ the draft year + 1, and those drafted (or signed undrafted) in the last draft; at a high school, its former players the same way.
- Status: drafted (round, pick, club), undrafted, declared, deciding (while his time to declare runs, "The class" above), back for another year (after it), eligible next year.
- The advisory committee's round shows at a college only (it writes to the school). The NFL scouts' word is the December read's round ± 1. The public's rank is the latest consensus top 50; the mock is where the desks' latest mocks have him ("Public rank and mock spot").
- Your staff's read: your own player's range at a college, the public's wide read from a high school; set against `World::draft_bars` (what it took to go in rounds 1-2 and 3-4 last year).

## The undrafted rush

`world/pro/scouts.rs`, `rush`, called from `world/recruiting.rs`, `draft_end`:

- Room per club = the offseason roster limit - roster - this year's picks.
- Bonus pool per club: $75,000 × (cap that year / 2011 cap) (`udfa_pool`).
- Each club calls its best players left with grade 50+ not on its do-not-draft list, room + 4 at a time; the pool is split by (n - k)²; its top three also get 50%, 30% and 15% of the minimum guaranteed. Clubs keep calling down their boards until full or out of names.
- Each player, best first, takes the offer with the highest path + 0.6 × cash + 0.8 if a coach knew him + 0.3 if home + luck. Path = the position's roster slots - teammates rated at least his self-view (overall + 3 × ego z). Cash in units of 0.04% of the cap. Luck sd = 1.6 - agent skill/20.
- Your club calls only your priority free agent list, once, with its terms cut to your pool; with no list your scouts pick the best left, room clamped 4-20 (`live.rs`, `rush`, `default_pfa`).
- Nobody signed him: rookie minicamp tryouts at up to 12 per club (board grade 46+); each club signs one with chance 0.08 + 0.01 × clamp(overall - 50, 0, 10). A club whose books are at the offseason limit holds no tryout and signs nobody (`full`). The rest leave football (`world/scouting/pro.rs`, `minicamp_tryouts`). The rush's signings land on the books before the tryouts, so the tryouts read the places left.
- A drafted or undrafted player credits his college's pipelines: round 1 1.0, rounds 2-3 0.8, later 0.5, undrafted 0.25 (`recruiting.rs`, `draft_end`, `credit_impact`).

## Why nobody drafted him

- Each board keeps the men its doctors failed, the ones they have a major concern on and the ones it took off for their character (`scouts.rs`, `Board.failed`, `worried`, `character`).
- After the last pick a reason is read off all 32 boards (`world/pro/passed_over.rs`, `why`): doctors at a quarter of the clubs or more ("a number of clubs", "most clubs" from half, "every club"), with his major injuries by age and whether one never healed right; doctors at half the clubs or more who marked him down over them without failing him; the scouts at as many clubs over his character; or, for a man in the public's top 200 with neither, grades that sat lower than the public's. It never says a doctor's number.
- It goes in his story ("Nobody drafted him. ...") before what came next, on a first-rounder's slide line too (`note_slide`), and at the head of his page once his football is over (`crates/afm-game/src/lane_core/pages.rs`, `ended`).
- The head coach of his college gets one letter after the undrafted rush, "Our players nobody drafted": who signed where, whose football is over and why (`passed_over::tell`, through `yours::tell`).
- Real: the Ravens' general manager says 10 to 15 players a year fail their physical or have other red flags on their board. Before, one injury counted up to three times and never healed: about 25 of the public's top 350 failed at each club and eight men at all 32. The same 2026 draft replayed with the fix (seed 651, stand-in games): 3.8 a club, 9.4 with character, and two men failed by all 32, one after three major injuries and one whose injury never healed right.

## Rookie contracts

`world/pro/money.rs`:

- From 2011: four years, a year's value = `rookie_scale_share` of the cap: pick 1 5.13%, pick 32 1.50%, pick 33 1.20%, pick 64 0.58%, falling to 0.40% (`rookie_terms`, `rookie_scale_share`).
- Before 2011: round 1 × (1 + (1 - (pick - 1)/31)), so pick 1 about twice the scale; years 6 for picks 1-16, 5 rest of round 1, 4 in rounds 2-3, 3 later (4 at most before 1994).
- Bonus share and guarantee: round 1 picks 1-20 65% bonus + 35% base guarantee; rest of round 1 55% + 20%; round 2 35% + 10%; round 3 20%; later 8%. Offsets in round 1. Never below the minimum.
- Undrafted: three years at the minimum plus the rush bonus, with any guaranteed base on top (`undrafted_offer`).
- Fifth-year option on round-one picks, decided from 2014: taken when the club's worth of him is at least 95% of the option price; your club decides its own (`world/pro/market.rs`, `fifth_year_options`).
- A meddling owner (0.6+) with no pet makes his first-round QB his pet (`world/pro/mod.rs`, `join_drafted`).

## Compensatory picks

`world/pro/trades.rs`, `award_comp_picks` (on the comp-pick date each spring, from 1994):

- Each qualifying free agent from last year (still with his new team at season's end) is valued: his pay's rank among all contracts + snap share (if 25%+) + 20 for All-Pro or 5 for a Pro Bowl.
- Round by percentile of that value: top 5% round 3, 10% round 4, 15% round 5, 25% round 6, 35% round 7; below, nothing.
- Each gain cancels a loss of the same round (else a loss in a later round, else the latest loss in an earlier round). A club gets a pick for each loss left, at most four; the league keeps the best 32; short of 32, supplemental 7ths go in draft order.
- Diversity picks (from 2021 drafts): a minority assistant hired away as a head coach (from 2020) earns his old club a pick in each of the next two drafts: round 3 if he was there more than two offseasons, else round 3, 4 or 5 by the club's place in the draft order (first third, middle, last) (`award_comp_picks`, `note_diversity_hire`).

## Academy graduates

A graduate of Army, Navy or Air Force is commissioned on graduating and owes five years of active duty (`ncaa::SERVICE_YEARS`). Whether he can play first depends on the rule of his draft year (`ncaa::active_first`, `reserve_places`, `service_wait`; sizes proposed, not confirmed). Recruits weigh the same rule as it stood on their signing day (`ncaa::pro_door`, the recruiting page):

- Through the 2004 draft he serves his full five years first.
- From 2005 (the Alternative Service Option, then the 2008 rule) he serves two years, then may move to the reserve and play.
- In 2016 (the Defense Department's May 2016 policy, Keenan Reynolds' year) and in 2020-2022 (the November 2019 memorandum's deferral) he goes straight to the pros.
- In 2017-2019 and 2023-2024 two years again (the April 2017 rescission, the FY2023 defense act).
- From 2025 the defense acts' reserve route: up to 3 graduates an academy in 2025 and 5 a year from 2026 go straight to the Selected Reserve and play. The places go to his academy's men in the order they sign, picks first, then undrafted signings. Past the cap he serves two years. The real cap counts every sport, and the world plays only football, so football has all of it. The House's FY2027 bill would lift the cap; it isn't law in the world.

What it does:

- No academy underclassman declares early (`early_entry::lean`, `Why::Service`): past his second year a cadet who leaves owes his service or his schooling's cost. No academy man enters the supplemental draft (`scouting/supp.rs`, `eligible`).
- On draft day every club's value of a man who would serve takes 4 board points off for each year he waits (`recruiting::SERVICE_WAIT_COST`, in `draft_value`; proposed, not confirmed), so two years cost him about two rounds and five years nearly the whole draft. The pick's reason says he owes the years, and he joins no depth chart yet.
- A drafted man who serves goes to `Stage::Away` with `AwayKind::Service` until the summer his active years end; the club holds his rights (`eligibility::Rights`: club, draft year, round, pick). His screens read "Serving" and "the X hold his rights". He ages and rusts like any man away (`season.rs`, `Stage::Away`).
- At the summer roads the year his service ends (`eligibility::summer_roads`, `service_done`) he signs his rookie deal with the club that held his rights at his pick's slot in that year's scale (`pro::join_after_service`). The draft stays on his record as it was; his deal's clock (the fifth-year option, rookie extensions) runs from the year he signed (`ProCareer::served`, `deal_from`). If the club is gone he comes as a free agent.
- In the rush no club calls an academy man who would serve first. One graded 50 or more publicly (`SERVICE_FA_GRADE`) serves and, if he is 26 or younger when he is done (`SERVICE_FA_AGE`), comes to the league as a free agent (Brett Toth's road); the rest leave football at graduation.
- The calendar log counts the drafted men who serve and those who come back (`service_picks`, `service_returns`).

## The supplemental draft

`world/scouting/supp.rs` (through 2019, the second Wednesday of July):

- Eligible: college players three years out who lost eligibility this year and would go in the first four rounds of a regular draft (overall at least last draft's round 3-4 bar, 70 before any draft; minor bug 134: every such player of 55+ entered, 21-40 a year) (`eligible`).
- Each club bids from overall + 4 × a draw × (1.4 - 0.04 × GM skill): round 2 at 74+, 3 at 70+, 5 at 66+, 7 at 63+. The earliest round wins; ties by a lottery weighted to worse teams. The winner forfeits that round next year and signs him on an undrafted deal (`hold`).

## After the draft

- What it took to go in rounds 1-2 and 3-4 is kept as overall bars for staffs to read their underclassmen against (`recruiting.rs`, `draft_end`, `w.draft_bars`).
- A public top-32 player who slides 40+ picks gets a note (`scouts.rs`, `note_slide`).
- Mocks are scored, your class kept for the look-back, files cleared and scouting departments turned over (`world/scouting/mod.rs`, `after_draft`; `scouts.rs`, `after_rush`).
- The desks grade every club's class, and the draft from three years ago is graded again (`world/scouting/grades.rs`, `after_draft`; next section).

## Draft grades and looking back (lane DL10)

- **When:** the day after the draft's last day each working draft analyst desk grades every club's class; at the same moment the draft from three years before is graded again (`world/scouting/grades.rs`, `after_draft`, `weekend`, `regrade`). Both are news; a seat's club gets its own line (`weekend_news`, `regrade_news`).
- **The weekend grade reads:** the desk's own grade of each drafted man (`public::Reading::by_desk`: the public grade on the scale the desks last drew on, its lasting lean, the week's noise, its bias and the tape), ranked among the men drafted. His place on the desk's board is the pick slot of that rank. A class scores its men's points at those places on the classic pick chart (`pro::trades::chart`, `CLASSIC`) minus the points of the picks spent, plus half of how far its points sit from the league's average (the talent it adds) (`class_scores`, `TALENT` 0.5). A man a desk never graded sits at his own pick.
- **It does not read:** need, scheme fit or hidden ratings.
- **Letters:** scores are curved across the league: the middle class gets a B, one step (a third of a letter) for each 0.55 of a spread, never below a D, plus each desk's lasting generosity of up to about 0.4 of a step (`letters`, `WEEKEND_MID` 4, `WEEKEND_STEP` 0.55, `WEEKEND_FLOOR` 10, `DESK_TILT`). The desks' letters averaged give the class's weekend letter; their scores summed give its place.
- **Three years on:** each drafted man's points from his first three NFL seasons: a start 1, a game off the bench 0.25, a Pro Bowl 6, a second-team All-Pro 6 more, a first-team 12 (`pro_worth`). The men are ranked by them (a redraft; ties share their places), each place read as the pick slot of that rank, and the classes scored the same way as on the weekend. Letters curve around a B- with a step for each 0.4 of a spread, A+ to F (`LATER_MID` 5, `LATER_STEP` 0.4). The news names the best class with its weekend letter and the three steals (the men the redraft moves furthest up the chart who played).
- **The desks' record:** each desk's weekend letter held if it is within a letter (three steps) of the re-grade; kept on the desk as `grade_record` (classes re-graded, held) and shown on the public boards and Find's desks list.
- **Men who leave football** are dropped from the people list each February, so each class keeps its men's points so far and refreshes them on the year-end book, just before (`refresh`, called from `world/clock.rs`, `signing_day_and_book`).
- **Kept:** twelve drafts (`KEEP`). The screens: Data, Draft and recruiting, Draft, the Grades tab (`crates/afm-game/src/lane_data/class_grades.rs`, `draft_grades`).

## Lane 7's draft fixes (update 3, F2-F4, F19-F23, bug 28)

- The December read's second look reads at accuracy 18 against everyone else's 13 (F4; `world/scouting/predraft.rs`).
- A quarterback who throws only for some clubs throws for the first twelve in the order and a few his agent picks; the rest see his pro day numbers (F20; `predraft.rs`, `throws_for`). Private workouts wait for it (F22; `world/scouting/dept.rs`, `asks_day`).
- Your department's instructions reach your board: "Players who fit what we run" adds 3 points a unit of fit on top of every board's own fit read, "Lean on the analytics" gives the numbers a voice of 1.1 and a point each for youth, production and testing (F21; `world/pro/scouts.rs`, `club_fit`, `numbers_lean`; `world/scouting/readers.rs`).
- AI boards read medicals: the combine's invitees and a club's top-30 visitors by its own doctors, the rest from the records; a minor concern about 1.5 grade points, a major one 3-6, a failed physical off the board (F23; `scouts.rs`, `medical_cost`). Only a club whose doctors examined him can fail him; a read as bad from the records costs 6 points and he stays on the board. A major injury weighs 1.0 the season it happened, 0.5 with a season behind it, 1.5 for good when it never healed right (`LostBurst`); a moderate one 0.25 in the last two seasons, 0.1 before (`medical_truth`, `MAJOR_FRESH` and the rest). The 1.5 wear a major one leaves (`development::MAJOR_WEAR`) is taken out, so each injury counts once (proposed, not confirmed).
- The public analysts' production lean reads his production, not a flat bonus (bug 28; `world/scouting/public.rs`, `desk_eye`).

## Where the knobs are

- `world/recruiting.rs`: `draft_top5`, `veteran_top5`, `VETERAN_MEAN`, `VETERAN_MIN`, `BOARD_PER_CAP` 140, `market_value` (66/24/1.6), `specialist_draft_discount`, `competition_discount`, round factors in `draft_value` and `draft_reads`, the advisory 1.5 sd, the 30% withdrawal, all-star sizes and skip odds, the combine extra 60, the owner-override 0.15.
- `world/early_entry.rs`: `BY_ROUND`, `PAST_DRAFT`, `KEEPS` and the sizes in `parts` (age, degree, family need, NIL, the rookie scale, position, a new coach, make-up).
- `career.rs`: `need`, `PIPELINE.draft_picks` 257, `PIPELINE.udfa_ratio`, `PIPELINE.red_flag_discount` (4, 8), `draft_round`, `FINDS_A_STARTER`, `FINDS_DEPTH`, `backup_snaps`, `BACKUP_SNAPS` 0.37, `NEED_STEP` 2.5 (proposed, not confirmed).
- `world/pro/mod.rs`: the coaches' part of need, `COACHES_STEP` 2.5, `COACHES_NEED` 2.0, `COACHES_DEPTH` 0.5, `COACH_SAY` 1.5 (proposed, not confirmed).
- `world/pro/scouts.rs`: `DRAFT_GIFT`, the board blend (0.25 floor, /16, 1.5 - overconfidence), do-not-draft lines 2.5 and 1.0, `udfa_pool`, the rush's weights.
- `world/pro/climb.rs`: `REACH`, `MOST`, `SMALL`, `CLOSE`, `BOTHER`, `EDGE`, `BIDDING`, `CALLS`, `FAR`, `OWN_CHART`, `CONVICTION`, `OVERTRUST`.
- `world/pro/trades.rs`: `CLASSIC`, `SURPLUS`, `award_comp_picks` percentiles. `world/franchise.rs`: `draft_rounds`, `comp_picks`.
- `world/pro/money.rs`: `rookie_terms`, `rookie_scale_share`, `undrafted_offer`.
- `world/scouting/predraft.rs`: choice odds, `declines`, leak odds, `leak_pull` 1.5 and cap 2.
- `world/scouting/med_news.rs`: `FAILED_OUT`, `MAJOR_OUT`, `RECHECKED`, `RECHECK_DAYS`, `FAILED_COST`, `MAJOR_COST`, `DOUBT`, `SEVERAL`, `asked_about` (all proposed, not confirmed).
- `world/scouting/live.rs`: `clock_minutes`.
- `afm-game/src/lane_draftroom/sim.rs`: `RUNS` 400, `PLAYER_SD` 2.0, `CLUB_SD` 2.2; `room.rs`: `CARDS` 40, `WATCH` 15, `verdict_need`.
- `world/scouting/pro.rs`: minicamp 12 per club, grade 46, sign odds.
- `level_rating.rs`: `PositionAligner::for_draft` specialist caps.
- `world/scouting/grades.rs`: `WEEKEND_MID`, `WEEKEND_STEP`, `WEEKEND_FLOOR`, `LATER_MID`, `LATER_STEP`, `DESK_TILT`, `TALENT`, `HELD`, `KEEP`, the points in `pro_worth` and `college_worth`, `ROUND_POINTS` (all proposed, not confirmed).

## Related pages

- The CFL's own draft (its scouts, the Bureau, the combines, the Global Draft, your CFL draft room): `nfl.md`, "The CFL scouts and drafts".
- [scouting.md](scouting.md): the files and reads the boards are built from.
- [nfl.md](nfl.md): contracts, free agency and trades outside the draft.
- [recruiting.md](recruiting.md): the college pipelines a pick credits.
- [development.md](development.md): potential and youth that the grade projects.
- [people.md](people.md): ego, ambition and family that drive declaring and the rush.
