# Head coaching experience

Thread "Rank head coaches by their record", 2026-12-13. Lane "Head coaching experience" of the carousel queue (`docs/handoff/agreed-not-built.md`, 10b; Cain "okay" on 2026-12-13 to the question in `docs/trials/searches-read-interest.md`). Every size here is proposed, not confirmed.

## The cause

A head search ranked a sitting or former head coach and a coordinator on the same terms (`coach::candidate_score` and the head job's lines in `staff::fill_opening`): his standing and form as the search sees them, the needs' reads, the state's edge and age. His form (`Work::recent`) is his team's season against expectation whatever his role, so a coordinator and his head coach carry the same form, and nothing read that one of them had run a program. Real athletic directors and search firms weigh that first: 64 of 131 new FBS head coaches in 2021-2025 were head coaches (49%, `data/real-world/coach_moves.json`). On seed 529 after searches read interest, 31% were.

## The fix (`world/staff.rs`, `head_record`)

- Every college and NFL head search adds his record as a head coach to the score: level × sure × (`HEAD_EXP` 3 + `HEAD_WIN` 10 × (his win share − 0.5)). A high school's search reads its own way, as before.
- Every head job he held or holds counts, each season and game fading by 0.85 a year since the job ended (`HEAD_FADE`): an athletic director reads the last jobs first.
- The win share is read against a season of .500 (12 games, `HEAD_PRIOR_GAMES`), so one short stint says little. Sure = his faded head seasons / (them + 2).
- Level: a head job at the search's level or above counts in full; below it, at the square of the share the trade sees of that level against the search's own (`seen_at`): an FCS record at 0.49 to an FBS search, Division II and smaller at 0.2, a high school at 0.09. A Group of 5 coach at FBS is at the search's level: his record speaks for him in full.
- An NFL or other-league owner reads only pro head jobs. Owners doubt college success carries over (11.11), which the score already prices (the −6.4 doubt), and NFL head jobs already go to sitting FBS head coaches ten times as often as real (`GAPS.md`).
- Examples to an FBS search: an FBS head coach four seasons in at 36-12 reads +3.3, at 12-36 +0.7 (he has still run a program); an FCS head coach at 36-12 +1.6; a coordinator who has never been a head coach 0.
- Not changed: who a search calls (`candidate_pool`, `interest`), his answer (`weigh_offer`), coordinator and position searches, high school searches. No draw is added, so the score's noise stream is the same.

## What was run

- `family_check` on seed 529, scale 0.03, 10 years of history, every game on the stand-in, from main 748edec with the lane's code behind a temporary knob (removed before the PR): before (the term at zero, main bit for bit), after (first try: `HEAD_EXP` 2.5, the level share not squared) side by side on 4 cores (41 minutes each), then after2 (the shipped sizes) alone (34 minutes).
- Read with `python3 -I tools/coach_life/interest.py 2016 before=<dir> after=<dir> after2=<dir>`. Seasons 2016-2025.
- The before world reads near the last lane's after2 (31.1% head coaches then, 32.9% now): main moved between the two.

## Results

**FBS head coach hires by where the man was** (2016-2025; real 2021-2025: head coach 49%, assistant 37%, NFL 5%, the school's own man 9.2%, 26.2 hires a season):

| | Hires a season | Head coach | Of them from FBS | From FCS | From below FCS | Let go first | Assistant | NFL | Same school |
|---|---|---|---|---|---|---|---|---|---|
| Before | 31.3 | 32.9% (10.3) | 7.1 | 2.9 (9.3%) | 0.3 | 0.7 | 61.3% | 4.2% | 1.6% |
| After | 34.5 | 42.6% (14.7) | 9.5 | 4.8 (13.9%) | 0.4 | 0.6 | 51.6% | 4.1% | 1.7% |
| After2 | 36.4 | 40.4% (14.7) | 10.6 | 3.8 (10.4%) | 0.3 | 1.5 | 52.5% | 5.8% | 1.4% |
| Real | 26.2 | 49% (12.8) | about 9.5 | 2.4 (9.2%) | | | 37% | 5% | 9.2% |

One world's share moves about ±2.6 points by noise, so the two tries read alike on head coaches as a whole; they differ on where the head coaches came from.

Why:
- Head coaches went from 33% to 40% of new FBS head coaches. A search's first call went to a sitting FBS head coach in 156 of 322 searches (112 of 282 before), 48% of its calls to men in jobs (39%). The searches that never called a head coach the job was a step up for fell from 53% to 40%.
- The first try read an FCS record at 0.7 of an FBS one, the share the trade's standing sees, and FCS head coaches took 13.9% of the jobs (real 9.2%). An athletic director discounts wins against FCS teams more than the trade's standing does: the second try reads the record at the square of that share (0.49), and FCS head coaches took 10.4%, FBS head coaches 29% (23% before; real about 36%: the real list counts about five interim and associate head coaches among its 64).
- It stops short of 49% because a sitting head coach says yes less often than a coordinator (17.5% of calls against 27-45%; a college head coach's chance is × 0.75, minor bug 124) and each one hired opens his own job: FBS head jobs a season rose from 31.3 to 36.4 (real 26.2), and coordinators fill the extra ones. FBS head coaches left for another job in 9.6% of seasons (6.8% before) and were fired or let go in 11.6% (11.9%).
- Men let go as head coaches now come back as head coaches a little more (0.7 to 1.5 a season): their record counts, faded and by how they won.

**Every head search** (calls to men in jobs, under the bar, yes; before then after2): FBS 809, 30%, 32% to 1,059, 36%, 28%; FCS 1,359, 42%, 27% to 1,451, 50%, 25%; Division II 2,689, 62%, 15% to 3,848, 69%, 11%; Division III 1,844, 59%, 22% to 3,474, 72%, 14%; NAIA 1,406, 51%, 19% to 2,323, 55%, 14%; junior colleges 617, 53%, 23% to 915, 70%, 15%; NFL 104, 3%, 52% to 147, 7%, 41%. Why: every college head search now ranks head coaches first, and head coaches say yes less often than assistants for whom a head job is the first, so searches make more calls. Coordinator and position searches move only through the world's other moves.

**NFL head coach hires** (2016-2025, from where): before NFL coordinators 54, sitting FBS head coaches 14, NFL head coaches 1; after2 NFL coordinators 46, FBS head coaches 27, NFL head coaches 0. The NFL's score reads only pro head jobs, so this moves only through the world (which FBS head coaches stand where, and their form). It was 23 of 76 on the last lane's worlds: the known gap, now wider on this world, not traced (`GAPS.md`).

**FBS coordinators** ended 64.2% of seasons before, 64.8% after2 (real about 40%; the program's bar lane PB5).

## What it means

- The agreed fix works as asked: a winning head coach now comes before a coordinator with the same buzz, every college head search ranks a man who has run a program first, and FCS winners move up at about the real share.
- Head coaches rose from 33% to 40% of new FBS head coaches (real 49%). What holds the rest: the world opens 36 FBS head jobs a season against 26 real, a sitting head coach's chance is × 0.75 against a coordinator's first head job, and the NFL takes FBS head coaches far more than real.
- Two tries, the second shipped (the stop rule). What's left is in `GAPS.md`.

## Reproduce

- `cargo build --release -p afm-tools --bin family_check`, then `family_check 0.03 10 529 <dir>` (about 34 minutes alone on 4 cores, 41 two side by side). The before arm needs the term at zero: build main 748edec.
- `python3 -I tools/coach_life/interest.py 2016 before=<dir> after2=<dir>`.
- Raw files: the project folder, `afm/head-coaching-experience/` (before, after, after2: `offers.csv`, `moves.csv`, `years.csv`, gzipped; `read.txt` the full read).
