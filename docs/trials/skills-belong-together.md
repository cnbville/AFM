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

## The rule

`carry.rs`, `data/skill_carriers.csv`. Each taught skill names what it stands on, position by position. For a safety's Blitzing: Acceleration and Physicality twice, Agility, Play Recognition, Anticipation and Tackling once. What carries it is a mean in which the weakest part counts most and a great one makes up for some of it. Where a skill has run ahead of what carries it, beside the usual man of his spot and age, the same lesson teaches less of it; where it lags, more. Nothing stops a skill. What he does far more often than the usual man may run further ahead (6.5 points at 2.7 times as often), since that lead is his playstyle's. Three quarters of a man's lead in all his skills count as his own, so a hard worker with a plain body still becomes good, at what suits him.

What each level learns on average doesn't change: the leads in the file are the usual man's.

Physicality no drill moves, so it is read for itself: it stands on upper and lower body strength (Cain: a strong man "automatically has" it). Every hit and every lift makes more of a strong man than of a weak one, and a strong boy starts more physical at 14. It doesn't come from strength alone: a strong man who avoids contact stays short of a strong one who never did.

## A national class, two seeds of 1,000,000 boys each

| | Before | **The links as built** |
| --- | --- | --- |
| NFL men 24 to 27, average and share at 90 or more | 71.7, 0.40% | **71.6, 0.30%** |
| NFL men 28 to 33 | 78.0, 3.72% | **78.0, 3.72%** |
| Linked skills at 90 or more | 3.4% | **2.9%** |
| Of those, with a part under 55 | 11% | **1%** |
| A skill and what carries it, together | +0.25 | **+0.49** |
| Corners' Man Coverage at 90 or more | 1.6% | **0.2%** |

A few hundred men a position stand behind the stars' rows, so half a point there is noise. The sizes (`REACH` 20, `OWN` 0.75) were chosen from eight on the same classes: a shorter reach or a bigger share of his own left 2% to 3% of the great skills without a part, a smaller share of his own cut the stars.

- Safeties at 90 or more in Blitzing average 64 in Physicality and the lowest has 61; before they averaged 57 and the lowest had 55. Only five to seven such men a class pair, so read this one in the worlds below.
- A first version that pulled every skill to the body alone linked them as well and cut the stars in half (90 or more from 2.65% to 1.4%): a man who outworked his body lost everywhere. That is what the three quarters are for.
- Great man coverage gets rarer, 0.2% against 1.6%: corners' bodies are much alike, so a corner has to win with all of it. The best corners end 2 to 3 points lower overall (the 95th of 100 at 75 against 78, the 99th at 80 against 82). The 95th of 100 at every other position is within 4 points of before, edges and linebackers higher (84 against 80, 85 against 82).

## The same man, by body

A freshman safety with Blitzing at 45, four college and five NFL seasons as the man his team sends (`carry/tests.rs`): with the whole package 91 before and 87 now, small and fast 91 and 88, a man who won't hit 91 and 82. The same seasons take a strong safety from 45 to 73 in Physicality and a weak one to 60 (both 64 before); a strong one who starts at 25 ends at 56.
