# Undrafted starters in Gen 2

2026-12-31. Open development careers only; a standard career plays as before. Sizes proposed, not confirmed.

**The question:** after the second fine-tuning round about 15 of 100 NFL starters in an Open career were undrafted, real 13. Safeties were worst, 22 against 17. Does the draft grade miss them, does a class hold too many, or do clubs start them too easily?

A starter is a man with half of his side's snaps over a season. Every number is the mean of four full worlds (seeds 421, 431, 451 and 651) played on for twelve seasons with college and NFL games on the engine, read over 2031 to 2037. Real is 2013 to 2025.

## Before

| | Starters a season | real | Undrafted in 100 | real |
|---|---|---|---|---|
| Safeties | 86.4 | 67.3 | 21.6 | 16.7 |
| Corners | 70.7 | 81.8 | 9.1 | 16.2 |
| Defensive tackles | 54.6 | 40.4 | 18.0 | 8.0 |
| Tight ends | 38.3 | 32.1 | 18.0 | 10.3 |
| Quarterbacks | 30.3 | 29.8 | 11.8 | 3.6 |
| Offensive tackles | 70.2 | 61.5 | 17.5 | 14.9 |
| Inside linemen | 92.4 | 95.8 | 17.4 | 15.9 |
| Linebackers | 60.6 | | 16.4 | 13.6 |
| Receivers | 83.4 | 75.4 | 16.6 | 15.5 |
| Running backs | 23.3 | 19.1 | 7.5 | 8.9 |

## The cause

It isn't the draft and it isn't the class. As many of the best safeties as start, picked by how good they are, hold 16 undrafted men in 100, the real number. The clubs play too many safeties, and the extra ones are the men behind the starters. Two things did it.

1. **A club's doubt stopped at the first places.** An Open career's club rates an undrafted man 5 points under what he is until it has seen him play. That decided who was first and second. Who learns the nickel, who comes on as the fifth or sixth back, who spells a tackle and which edge comes inside all went by the bare ratings. So an undrafted rookie skipped the doubt there: 2.6 undrafted rookie safeties a season played half the snaps (real 0.3), and 1.0 tackles (real 0.1).
2. **A loop between the third safety and the third corner.** They fight for the fifth back's job on their ratings. In an Open career a man grows by what he plays. So a safety who wins that job learns the corner's work, the corner who lost it stops learning, and the next year more safeties win. The gap between them went from 0.7 points in 2026 to 5.4 in 2038, and safeties on the field a club from 2.15 to 2.70 by 2035 (real 2.14), with corners from 2.70 to 2.14 (real 2.69). It runs by two routes: the fifth back's own job, and the corners' list itself. A safety who has played corner is listed there at no cost, so he takes the second corner's place and the nickel too. The first fix closed only the first route, and safeties on the field still went to 2.58 by 2037.

## The fix

- What a club holds a man for now counts at every place it gives him on the field (`GamePlayer::held`).
- In the fight for the fifth and sixth back's job, and on the corners' list, a safety is read beside his league's own third safeties and corners of that season. What the group has gained since an Open career's first season is taken off. A safety who is better than the usual third safety still wins the job.

The sizes are the first season's own gap, measured in the four worlds: 1.7 points behind at the nickel's job, 2.5 ahead at the strong safety's and 6.1 behind on the corners' list.

## After

The same four worlds, two ways: main without the fix, and with it. "Main" is the four runs of `juniors-round-one.md` before that change (other luck), so luck is still in these numbers: one world's share for a position moves by 3 to 5.

| | Starters a season: main | fixed | real | Undrafted in 100: main | fixed | real |
|---|---|---|---|---|---|---|
| Safeties | 85.8 | 72.9 | 67.3 | 21.6 | 18.0 | 16.7 |
| Corners | 69.3 | 83.4 | 81.8 | 8.5 | 11.4 | 16.2 |
| Tight ends | 39.0 | 38.9 | 32.1 | 16.3 | 17.8 | 10.3 |
| Quarterbacks | 30.1 | 30.2 | 29.8 | 13.8 | 11.6 | 3.6 |
| Offensive tackles | 73.0 | 69.5 | 61.5 | 20.5 | 17.3 | 14.9 |
| Inside linemen | 90.6 | 92.6 | 95.8 | 19.6 | 22.2 | 15.9 |
| Receivers | 83.0 | 82.3 | 75.4 | 15.6 | 16.3 | 15.5 |
| Running backs | 23.0 | 23.8 | 19.1 | 7.5 | 10.1 | 8.9 |
| Everyone | 672.9 | 676.1 | 632.5 | 16.1 | 16.3 | 13.3 |

- **Safeties and corners hold their places.** Safeties on the field a club: 2.30 in 2037 (2.65 without the fix, real 2.14). Corners: 2.55 (2.18, real 2.69).
- **Undrafted rookie safeties who start:** 0.7 a season, from 2.6 (real 0.3).
- **First-round picks who never start in five years:** 8.3 in 100, from 10.3 (real 6.6).
- **Pro Bowlers who went undrafted:** 3.2 in 100, from 2.8 (real 6.2). They stay possible, and too few.
- **The share over all positions didn't move.** The places safeties gave up went to corners, and inside linemen came out higher, most of it one world (28.8 in seed 431, the other three 16.8 to 23.0). What brings the whole share to real is the college side: with extra work paid by college year it is 13.2 (`juniors-round-one.md`), merged after these runs and not in them. The two together haven't been played.
- **Not explained:** defensive tackles (61.0 starters a season, 19.7 undrafted in 100, real about 40 and 8) and quarterbacks.

## Tried before, not again

More age weight in the draft grade, a bigger doubt, a longer doubt, weights taught by true ratings and learning every weight again: none of them moved it (`gen2-fine-tuning-2.md`).

## Read it again

The Draft check workflow: `check` on `growth` with `games` on `college`, then `check` on `misses` with `runs` as `name=<run id>:open` (`tools/gen2/undrafted_why.py`). `tests/third_backs.rs` holds the two rules.
