# Searches that read interest

Thread "Make coach searches read interest", 2026-12-10. Lane "Searches that read interest" of the CL7 carousel lanes (`docs/handoff/agreed-not-built.md`, 10b; Cain "agree on all 4" on 2026-12-10 to the proposal in `docs/trials/sitting-head-coaches.md`). Every size here is proposed, not confirmed.

## The cause

A search's list never read whether the job is a step up for the man it calls (`staff::candidate_pool`, `hottest`). An FBS head job's short list was the trade's 15 hottest names: head coaches at programs as big as the job or bigger, who answer no far under the bar. On seed 529 before the fix, 282 of 286 FBS head searches called a sitting FBS head coach first, 79% of their calls went to sitting FBS head coaches, 96% of those calls read under the bar (median pull −0.19), and they said yes 1.5% of the time. Every other college search showed the same: 81-99% of its calls under the bar.

His answer was never the problem: a sitting head coach whose pull was over the bar said yes 37% of the time, 37.3% expected.

## The fix (`world/staff.rs`)

- **The read** (`interest`): before a college or NFL search calls a man, it reads the pull he would weigh at its best offer, with the same parts and sizes as his own answer (`pull_parts`, shared with `weigh_offer`), on what the trade sees from outside: the job against his own by level, prestige and rung, the money against his pay, a first head job, the NFL's pull and a college title won, the roster he'd leave, a high school dynasty, his age and years settled, his roots and his seat. His ambition reads as a typical man's (10). His family, his mood on your staff, how his head coach talks to him, being overruled and his own ambitions stay his own.
- **Three answers**: a read at the bar (0.03) or over is a step up, and so is a man out of work. A read under `CALL_FLOOR` (−0.03, three spreads under the bar, where under 0.2% of men take a move seriously) is a clear step down: he isn't called unless his seat is hot in public (`hot_seat::on`). Between the two he'd listen.
- **Who can't move** (`free_to_move`, which his own answer reads too): a man hired this cycle, out on his doctor's orders, with his NFL team still playing, stepped away for his health, or let go from an FBS or NFL staff when the job is two levels down. A search doesn't call him.
- **The lists** (`candidate_pool`, `callable`): every college list (the short list, the in-state names, the 40 random draws, the out-of-work names, the NFL coordinators, high school coaches, the program's juniors, the let-go men in the room, the free list) and every NFL list (its coordinators, out-of-work NFL coaches, the FBS names, other-league head coaches, the free list) leaves out a clear step down. A head job's short lists take their hottest names only from the men it is a step up for: the 15 hottest, the 4 in-state names and an FBS job's 3 NFL coordinators; an NFL head job's 8 FBS names and 2 other-league head coaches.
- **The school's own coordinators** (second try, below): a college head search also looks at its own coordinators. Before, they came in only as the fallback once every name outside had said no.
- **Your boss's hotter names** (`hotter_names`, leverage lane LV5): at a college or in the NFL, the hotter names who'd take your job are the men it is a step up for, read the same way. Before, a college head coach counted when his program was no more than a step above yours.
- Not changed: his answer (`weigh_offer`, bit for bit), the search's score and its walk of 20 calls, high school and other-league searches.

## What was run

- **`family_check`** on seed 529, scale 0.03, 10 years of history, every game on the stand-in: main 876d72f (before) and the lane's first try (after), side by side on 4 cores, 35 and 33 minutes; then the second try (after2) alone. The before world reads like the trace's (`docs/trials/sitting-head-coaches.md`).
- Read with `python3 -I tools/coach_life/interest.py 2016 before=<dir> after=<dir> after2=<dir>`. Seasons 2016-2025.
- No speed cost seen: the shipped code's world took 26 minutes alone, the before world 35 beside the first try's.

## Results

**FBS head searches** (2016-2025; calls to men in jobs, the measure's log; "after" is the first try, "after2" the shipped code):

| | Before | After | After2 |
|---|---|---|---|
| Searches | 286 | 299 | 289 |
| Calls a search, median | 15 | 3 | 3 |
| First call to a sitting FBS head coach | 282 | 110 | 115 |
| Calls to sitting FBS head coaches | 79% | 36% | 37% |
| Of those, under the bar | 96% (median −0.19) | 35% (+0.04) | 42% (+0.04) |
| Sitting FBS head coaches' yes | 1.5% | 18.7% | 17.3% |
| FBS coordinators' yes | 18% | 29% | 35% |
| FCS head coaches called, yes | 23, 57% | 41, 54% | 28, 50% |
| Searches that never called a head coach the job was a step up for | 65% | 46% | 52% |

Why: the short list is the hottest of the men the job is a step up for, so a search no longer spends its calls on head coaches at bigger programs. A sitting head coach it calls is now one the job pulls (median pull +0.04, against −0.19), and he says yes about as often as his pull says.

**Every search, calls under the bar** (the share of calls to men in jobs whose own pull read under 0.03): FBS coordinator 85% to 61%, FBS position coach 81% to 51%, FCS head coach 88% to 43%, FCS coordinator 96% to 49%, FCS position coach 89% to 48%, Division II coordinator 92% to 74%, Division III head coach 96% to 63%, Division III position coach 99% to 98%, NFL head coach 8% to 6%, NFL coordinator 91% to 87%; high school and other-league searches unchanged (they don't read it). Why: a clear step down is no longer called, but a man who'd listen still is. A lateral move (a Division III position coach to another, an NFL coordinator to another club) reads near nothing for most men, so most of those calls still end in no.

**FBS head coach hires by where the man was** (real 2021-2025: head coach 49%, assistant 37%, NFL 5%, the school's own man 9.2%, 26.2 hires a season, `data/real-world/coach_moves.json`):

| | Hires a season | Head coach | Assistant | NFL | Same school |
|---|---|---|---|---|---|
| Before | 28.5 | 28.1% (8.0) | 48.1% (13.7) | 3.9% (1.1) | 20.0% (5.7) |
| After | 32.7 | 34.3% (11.2) | 62.1% (20.3) | 3.7% (1.2) | 0.0% (0) |
| After2 | 31.8 | 31.1% (9.9) | 63.2% (20.1) | 3.5% (1.1) | 2.2% (0.7) |
| Real | 26.2 | 49% (12.8) | 37% (9.6) | 5% (1.4) | 9.2% (2.4) |

Head coaches from FCS: 1.4 a season before, 2.4 after2 (real about 2.4: about 12 of the 64 in 2021-2025). The noise on one world's share is about ±2.6 points, so the first and second tries read alike on head coaches.

Why the share moved only part of the way:
- The world opens more FBS head jobs than real: 31.8 a season against 26.2. FBS head coaches are fired or let go in 13.3% of seasons (13.7% before), and now 7.4% leave for another job (5.8% before): each sitting head coach hired opens his old job, the chain real carousels have. The extra jobs go to coordinators.
- Coordinators come first and say yes twice as often. A search's first call went to a coordinator in 159 of 289 searches, and coordinators said yes 35% of the time against a sitting head coach's 17%: a first head job pulls a coordinator by 0.12 or more and a rung up, while a college head coach's chance is × 0.75 (minor bug 124) and the sitting head coaches a job is a step up for are mostly small steps (median pull +0.04). The search's score doesn't weigh head coaching experience, which real athletic directors weigh first.
- 2.4 FBS head coaches a season leave for an NFL head job (24 in ten seasons, 23 before; real about 2 sitting FBS head coaches in 2016-2025, Matt Rhule in 2020 and Jim Harbaugh in 2024).
- The school's own coordinator got the job only as the fallback when all 20 calls said no (116 of 286 searches before; 28 after2). The second try puts him on the list, where he competes on the same score with the state's edge (`knows_state`) and won 7 of 318 (2.2%, real 9.2%).

**FBS seasons by how they ended:**

| | Seasons | Ended | Left for another job | Fired or let go |
|---|---|---|---|---|
| Head coach, before | 1,360 | 22.0% | 5.8% | 13.7% |
| Head coach, after2 | 1,360 | 23.5% | 7.4% | 13.3% |
| Coordinator, before | 2,720 | 56.4% | 18.0% | 37.0% |
| Coordinator, after2 | 2,718 | 63.5% | 21.7% | 40.7% |

Real: 17.6% of FBS programs a season had a new head coach in 2000-2025 (`college_people.json`), 19.6% in the 2021-2025 cycles; about 40% of FBS coordinators a season (`docs/trials/coordinator-turnover.md`). Why the coordinators' rose: FBS coordinators who left on their own, 49 a season before and 59 after2, went to other FBS coordinator jobs (24 to 28 a season; FBS coordinator searches hear yes 20% of the time, 7% before), FBS head jobs elsewhere (10 to 17, the school's own 5.7 to 0.7) and NFL coordinator jobs (6.2 to 8.8). More head jobs changing hands lets more coordinators go with them.

**Moves a season, every level:** voluntary (left for another job, hired the same cycle) 1,201 before, 1,629 after2; after a firing or a gap 1,216 and 1,487. Why: searches end with a man in a job far more often than with a man out of work, the school's own coordinator or a made-up young assistant, and every man in a job who moves opens his old one.

**NFL hires** (men with a job before): head coaches 76 before, 77 after2, by where they were alike (FBS head coaches 23 and 24, NFL coordinators 53 and 52). NFL coordinators 108 and 140, of them FBS coordinators 69 and 89.

## What it means

- The agreed fix works as asked: searches at every college level and in the NFL no longer call men for whom the job is a clear step down, a head job's short list is the men it is a step up for, and the yes rates follow the pull.
- More sitting head coaches move up (8.0 to 9.9 a season, real 12.8), FCS winners move up at the real rate, and FBS head coaches leave for bigger jobs at about the real rate. The share of FBS head jobs they get rose from 28% to 31%, not to 49%.
- What holds it back was hidden before by searches that failed: the world opens a fifth more FBS head jobs a season than real (firings: the program's bar and hot seat design, agreed 2026-12-10), the search's score doesn't weigh head coaching experience, and the NFL hires sitting FBS head coaches ten times as often as real. Coordinators fill what's left, so assistants are now 63% of hires (48% before, real 37%), the school's own man 2% (20% before, real 9%), and FBS coordinators change jobs in 64% of seasons (56% before, real about 40%).
- Stopped after two tries (the stop rule). What's left is in `GAPS.md`.
- Cain, 2026-12-13 ("okay"): yes to a lane where a head search weighs each man's record as a head coach (queue 10b, decisions section 38).

## Reproduce

- `cargo build --release -p afm-tools --bin family_check`, then `family_check 0.03 10 529 <dir>` for each arm (about 30 minutes on 4 cores, two side by side 35).
- `python3 -I tools/coach_life/interest.py 2016 before=<dir> after=<dir>`.
- Raw files: the project folder, `afm/searches-read-interest/` (before, after, after2: `offers.csv`, `moves.csv`, `years.csv`, gzipped).
