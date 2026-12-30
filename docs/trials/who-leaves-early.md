# Who leaves early for the draft

2026-12-30, for Cain ("yes, but depends on their personality", 2026-12-29, on pick 2 of [gen2-fine-tuning.md](gen2-fine-tuning.md)). Built for Open development careers first; standard careers follow at the end. **Every size is proposed, not confirmed.** How it works: [draft.md](../reference/how-it-works/draft.md), "Who leaves early in an open career".

## Root cause

A junior was told a round counted against everyone who could come out. Of the best 257 men on December's board 62 in 100 could go back to school, and 55 in 100 of those did, so a man who would have gone in the third round heard the fifth and stayed. And who he is hardly counted: his makeup moved his odds by about 0.3 (log-odds), so two juniors told the same round chose nearly alike.

## What real juniors do

- Real drafts (`data/real-world/draft_years_out.json`): 20 of 100 picks in 2023-26 were three years out of high school, 16 in 2026. By round: 59, 30, 17, 13 (rounds 4-5), 7 (rounds 6-7).
- Winning keeps nobody: each team win raises a junior's odds of leaving by 2 to 3 in 100, each game he plays by 3 to 5 (Humphreys, Chikish and von Allmen, Journal of Sports Economics, 2024).
- Men who chose name their belief in themselves, the people around them, pressure and fear of getting hurt (University of Tennessee dissertation, 1997).
- Undrafted early entrants: 28 of 128 in 2021, 5 of 58 in 2024.

## How it was sized and measured

1. Every junior's choice was written down in two worlds played three drafts (4,200 choices), and the new choice was tried on the same men until each round matched.
2. Eight full worlds, each 12 seasons from 1 January 2026 with every college and NFL game played: seeds 421, 431, 451 and 651, four before (luck 201) and four after (luck 202). New luck, so nothing is compared with older worlds.

## Result

In 100 unless said otherwise. The range is the lowest and highest of four worlds.

| | Before | Now | Real |
| --- | --- | --- | --- |
| Picks three years out, drafts 2028-37 | 11.0 (10.5 to 11.7) | 15.9 (15.2 to 16.9) | 16 to 20 |
| ... drafts 2031-37 only | 10.0 | 14.3 | 16 to 20 |
| ... round 1 / 2 / 3 | 29 / 18 / 12 | 36 / 24 / 17 | 59 / 30 / 17 |
| ... rounds 4-5 / 6-7 | 8 / 4 | 12 / 9 | 13 / 7 |
| Picks four / five years out, 2031-37 | 23 / 67 | 27 / 59 | 34 / 34 (12 are older) |
| Picks aged 22 or younger | 27 | 35 | 42 (2013-25) |
| Third-year men who leave, a draft | 29 | 45 | |
| ... and go undrafted | 10 | 17 | 9 (2024) to 22 (2021), all early entrants |
| FBS men's growth, first to fourth January | +7.0 | +7.0 | |

The rounds leave out picks who weren't among December's best 700 (about 30 a draft, few of them third-year men).

**Same round, different man.** Everyone with a year left, by the round he would go in, in drafts 2028-37. "Holds" is the third whose ambition, ego and loyalty hold him back most, "pulls" the third they pull most.

| Round | Before: holds / pulls | Now: holds / pulls |
| --- | --- | --- |
| 1 | 84 / 91 | 87 / 94 |
| 2 | 79 / 80 | 79 / 92 |
| 3 | 64 / 76 | 73 / 84 |
| 4 | 48 / 67 | 57 / 72 |
| 5 | 43 / 51 | 42 / 68 |
| 6 | 31 / 40 | 34 / 56 |
| 7 | 24 / 29 | 24 / 47 |
| 1 to 7 | 55 / 62 | 55 / 72 |

The men held back leave as often as before; nearly all the new leavers are men it suits. With everything else held level, ambition now weighs 0.98 on the odds (0.56 before), ego 0.81 (0.19) and loyalty -0.77 (-0.41).

**Nothing else moved.** College men grow the same at every position, drafted stars, starters by star and the undrafted who start stay inside one world's luck. NFL snaps by men of 22 or younger go from 3.8 to 4.3 (real 6.9). What a year of youth is worth beyond the pick stays about zero (0.3 before, 0.2 now, luck 1.1; real 2.6).

## What is left

- **Round 1 has too few third-year men, and it is not their choice.** 88 of 100 who would go in round 1 leave, and 80 in round 2. But only 37 of 100 men on the first 32 places of the board are three years out (48 in the first drafts of a career), because fifth-year men are ahead of them. A bigger push doesn't fix it: rounds 3 to 7 are at real already and would go past it. With rounds 1 and 2 at real the whole would be about 18 of 100.
- Standard careers had the same misread, and their notes could name the wrong side's reason: both fixed the same day ("Standard careers", below).

Tools: `open_check` writes `entry.csv`, `tools/gen2/young.py` reads it. Runs: before 52636149824, 52636152595, 52636154788, 52636156926; after 52651868078, 52651870856, 52651873722, 52651876337; reads 52689227249 (young) and 52689224934 (careers).

## Standard careers

2026-12-30, the same fault in the other kind of career. **No size changed.** How it works: [draft.md](../reference/how-it-works/draft.md), "The round he hears".

**Root cause.** A junior was told his rank among everyone who could come out. Of December's best 257 men 71 in 100 have a year left, and 47 in 100 of those plan to stay. So the men who would go in round 5 heard round 6, those of round 6 heard 7 or later, and those of round 7 heard they wouldn't be drafted. Nobody told that asks for a grade, so hardly any of them came out.

**The fix.** Each man ahead of him counts by the chance he is in the draft, the count Open development careers use (`early_entry::places`), now one piece of code for both.

**Tried on paper first** (`entry_fit.py`, four finished worlds, 40 drafts, seeds 421, 431, 451 and 651): the model with the old round gives the shares the worlds had, and with the right round and today's sizes it gives the real ones but for round 1. So the sizes stay.

RESULTS_HERE

**His reason.** The note followed the side his odds leaned to: a man who went against them carried a reason for the other choice. And the rookie scale, which pulls everybody alike, stood in 46 of 100 leavers' notes as "his age". Now the reason is the biggest of his own on the side he chose, in the words Open development careers use.
