# Commitments that break all year, measured

2026-12-23, thread "Let recruits switch schools all year" (recruiting gap 4 of the 2026-12-22 read, calendar T5.1). Built and measured in one lane. Every size is proposed, not confirmed.

## The cause

- A commitment weighed 10 utility points in every week before signing day, where the hold itself weighs 0.18 at most. So no other school could win a committed recruit until December, whatever happened to either side.
- A school told a commitment it had no place for him only on a signing day.
- A second cause showed up while measuring. Before fall camp every class plan read who would leave in the winter from last season's roles, and freshmen and new transfers had none. So spring classes were about a quarter too small, and on the first morning of camp every class grew by a third at once.

## What was built

- **He changes his mind.** Any week, another school can win him when it beats his hold on his school plus the bar of his word (`WORD_BAR` 0.3, times his own makeup: loyalty, love of the game, ego, ambition, a handler). He flips to a school he knows, or opens his recruitment to see one he doesn't.
- **His school moves on.** A staff with no place left for him tells him in the weeks before signing day, not on it. A staff that is full at his position now and then drops its last man there for a clearly better recruit who wants to come.
- **Your commits warn you first.** One of yours who wants out wavers for a week, with your one call to hold him.
- **Class plans before camp read the season to come**, from today's depth chart with the summer's arrivals in it.
- How it works: `docs/reference/how-it-works/recruiting.md`, "When a commitment breaks".

## How it was run

`commit_check` on the full-size seed 451 world, NCAA penalties lifted (it was built while nearly every FBS school was under a ban), played on the stand-in from 19 March to 5 December 2026. Real numbers and their sources: `data/real-world/decommits.json`.

## What it found

| Scholarship commitments broken | Before | Now | Real |
|---|---|---|---|
| Power 4 | 7.1% (130 of 1,831) | 21.1% (497 of 2,360) | 18.8% (327 of 1,738, class of 2024) |
| Group of 5 | 4.7% | 24.6% | not found |
| FCS | 3.7% | 21.5% | not found |
| Three-stars | 6.5% | 29.3% | |
| Four-stars | 13.3% | 28.0% | 15 to 17% (the top 100) |
| Five-stars | 26.9% | 26.4% (19 of 72) | |

| When, at the Power 4 | Before | Now | Real (43 dated) |
|---|---|---|---|
| March to May | 1% | 5% | 5% |
| June to August | 0% | 33% | 26% |
| September and October | 15% | 35% | 14% |
| 1 to 25 November | 0% | 14% | 23% |
| From 26 November | 85% | 12% | 33% |

- Why, at the Power 4: 202 he chose another school (117 flips, 85 reopened to look), 207 his school moved on (120 no place left, 87 a better recruit), 68 a coach left, 20 other. Real data on that split wasn't found.
- Class places at FBS schools went from 4,337 in March to 4,358 on 31 July and 4,604 after camp opened (3,136, 3,403 and 4,604 before). The first two weeks of August hold 56 of the 497 breaks.
- 206 kids broke more than one commitment, 13 of them three times or more.

## What is still off

- Signing week holds 12% of the breaks, real a third, and September and October too many. A real kid's last-minute change follows the early period's own pressure (final visits, last bids), which the weeks before signing day don't carry.
- Blue chips still move more than real.
- The real monthly split is 43 dated cases from eight team pages, so only its shape is a target. One world, one year, on the stand-in.
- `WORD_BAR` was tried at 0.1 (24% of Power 4 commitments broken), 0.2 (22 to 23%) and 0.3.
