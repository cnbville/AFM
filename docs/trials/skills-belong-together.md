# Skills that belong together (Gen 2, 2 January 2027)

Cain: "I've noticed a lot of skills that should be linked are not … I have a safety with 99 blitzing but with 50 physicality, which makes no sense because as a safety the only way blitzing can be elite if he has the entire package."

## Cause

In an Open development career every taught skill of a man grows at one pace: his work, his coaches, his hours and his own plays. Nothing asked what he brings to the skill. In a standard career the skill limits do (two thirds body, a third makeup). Open careers dropped the limits on purpose and nothing took their place, so a hard worker's skills all rise together whatever his body, and the match between skill and body that a boy has at 14 is gone by the time he is a pro.

Read on the three full worlds with an open past (seeds 859, 881, 929), NFL men of 24 to 31:

- Two taught skills of one man go together at 0.8 to 0.9. A skill and the body under it go together at about 0 (from -0.3 to +0.2), a skill and the makeup under it at 0.3 to 0.5.
- NFL safeties with 300 snaps or more: 110 of 560 have Blitzing at 90 or more, and 68 of those 110 have Physicality under 65. On the standard world 651 it is about 15 of 160, 4 of them under 65.
- It is the same everywhere: passers with Throw on Move 99 and Agility 38 to 42, an edge with Finesse Rush 102 and Flexibility 40, a receiver with Route Running 100 and Agility 51, a tackle with Pass Blocking 98 and Agility 44, a corner with Man Coverage 99 and Flexibility 51.

## What real blitzers have

nflverse, PFR's charting 2018 to 2025 and the combine:

- Safeties get pressure on 15.6% of their blitzes, corners on 16.6%, linebackers on 15.3%.
- Weight doesn't matter for a safety (correlation 0.02), nor does the bench press (0.08). The best are men who hit and arrive fast, big or not: a 203-pound man has 18 sacks.
- Corners who tackle more a game get home more (+0.48), and so do faster ones (-0.46 with the forty). One of the best weighs 185 pounds.

So size is not what it takes. Playing fast and physical is.

## The rule tried

`carry.rs`, `data/skill_carriers.csv`. Each taught skill names what it stands on, position by position. For a safety's Blitzing: Acceleration and Physicality twice, Agility, Play Recognition, Anticipation and Tackling once. What carries it is a mean in which the weakest part counts most and a great one makes up for some of it. Where a skill has run ahead of what carries it, beside the usual man of his spot and age, the same lesson teaches less of it; where it lags, more. Nothing stops a skill. Seven tenths of a man's lead in all his skills count as his own, so a hard worker with a plain body still becomes good, at what suits him.

What each level learns on average doesn't change: the leads in the file are the usual man's.

## A national class, 1,000,000 boys each

| | Today | Body counts fully, half as far ahead (10, 0.8) | **Chosen (20, 0.7)** |
| --- | --- | --- | --- |
| NFL men 24 to 27, average and 90 or more | 71.7, 0.32% | 72.7, 0.44% | 71.9, 0.41% |
| NFL men 28 to 33 | 78.1, 3.37% | 78.9, 4.86% | 78.2, 3.70% |
| Skills at 90 or more | 2.7% | 4.7% | 3.2% |
| Of those, with a part under 55 | 9% | 3% | **1%** |
| A skill and what carries it, together | +0.26 | +0.55 | **+0.54** |

A first version that pulled every skill to the body alone linked them as well and cut the stars in half (90 or more from 2.65% to 1.4%): a man who outworked his body lost everywhere. That is what the seven tenths are for.
