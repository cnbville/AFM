# Undrafted stars in standard careers

2026-12-31, thread "Let undrafted stars emerge in standard careers". In standard careers about 1 of 100 Pro Bowlers went undrafted, in real life 6. Every size here is proposed, not confirmed. Open development (Gen 2) careers play exactly as before.

How it's read: as in `old-backups.md`. `open_check` plays a full-size world on in a standard career with NFL games on the engine (Draft check workflow, `check` on `growth`), beside the real NFL (`data/real-world/undrafted_breakouts.json`, `career_order.json`). "Before" is main after PR 1747.

## The cause

**A pro hardly moved after the draft, so the draft's order held for good.** How good a man can become (his hidden ceiling) was half open at 21 to 23, a fifth at 24 to 26 and shut from 27. What he did as a pro counted for almost nothing. It's what Gen 2 careers had (PR 1697).

- A year's change differed by about 1 point between men. The order of all pros held 0.97 from one year to the next, and 0.79 over five.
- A pick said as much about a man's snaps in his sixth season (0.54) as in his third (0.52). In real life it fades, from 0.52 to 0.44.
- Undrafted men got their chance. About 4 a class started in year one and 8 in year two, as in real life (3 and 9). Then it stopped: 5 in year five, real 12.

What it was not:

- **The draft sees too much.** A pick tells the snaps of year one as well as a real one does (0.59, real 0.61).
- **They never make a roster.** They start as often as real ones in their first two seasons.
- **The depth chart.** It decides who starts at every position since PR 1747.

## The fix

`development.rs`, `pro_year`, standard careers only. How each piece works is in `docs/reference/how-it-works/development.md`, "What a pro makes of himself".

1. **A pro's own year moves him, up and down.** His work, how he takes to his coaches, his club, his mood, a hidden knack for a craft and some luck, all read beside the usual pro. It moves craft and reads, never the body.
2. **For a few the game slows down.** About 1 pro in 60 a year takes a leap worth about 5 points of overall, over three seasons. Hard workers and competitors get it more often. Without it undrafted men started as often as real ones and hardly ever reached the top.
3. **A rookie has a little of his ceiling yet to earn.** It keeps the league as good as it was, since the men who rise stay and the men who fall leave.
4. **He settles.** The pro year counts in full for four seasons, then a quarter less with each, and ends as a skill nears the age it fades at his position.

No cap was put on anybody. Potential stays hidden.

## What it did

Four full worlds (seeds 421, 431, 451, 651), 12 seasons each, read over 2031 to 2037. Averages of the four.

| | Before | Now | Real |
|---|---|---|---|
| Undrafted in 100 Pro Bowlers | 1.1 | 3.2 | 6.2 |
| First round in 100 Pro Bowlers | 65 | 57 | 41 to 47 |
| Rounds 4 to 7 in 100 Pro Bowlers | 3.6 | 7.0 | 16 to 22 |
| Undrafted in 100 starters | 6.4 | 12.2 | 13.1 |
| A pick tells a man's snaps in year 4 | 0.52 | 0.47 | 0.49 |
| The same in year 5 | 0.55 | 0.47 | 0.47 |
| The same in year 6 | 0.54 | 0.46 | 0.44 |
| Snaps of men of 25 and 26, in 100 | 27.1 | 25.1 | 25.0 |
| Snaps of men of 31 and older, in 100 | 11.6 | 13.9 | 12.1 |
| The usual man on a club, overall | 74.7 | 74.2 | |
| Points a team game | 24.4 | 24.6 | 22.5 |

By world, undrafted in 100 Pro Bowlers: 5.6, 1.1, 2.3 and 3.8, against 2.5, 0.2, 0.7 and 1.1 before. One world still decides little: 74 men make a Pro Bowl each season, and a single star counts several times.

**Why it works.** The draft's order now fades the way it does in real life, so a starter's place is open to the men who came in behind him. The leaps make the few who go on to the top.

**Undrafted in 100 starters by position, before, now and real:** QB 4.0, 11.2, 3.3. RB 7.4, 8.2, 9.4. WR 7.3, 11.7, 15.0. TE 5.6, 11.7, 9.8. Tackles 7.3, 13.8 and guards and centers 10.5, 16.5, real line 15.5. EDGE 3.4, 8.0 and DT 2.7, 8.9, real line 8.2. LB 7.7, 11.3, 12.1. CB 5.4, 15.6 and S 5.7, 12.6, real backs 16.2.

## What was tried on the way

- **The first version: even years, no leap, a small cost every year.** Undrafted starters came to 12.5, Pro Bowlers to 2.9. The cost made ordinary veterans fade two years early, which the growth tests caught.
- **A bigger spread instead of the leap.** Undrafted men started too often before they reached the top.
- **The leap with a yearly cost.** Pro Bowlers 6.5 and 1.1 on two worlds. The cost is now taken once, in the first season.

The test of when quarterbacks peak had a limit of 28 without a source. Real ones have their best season at 26.5 on average (`data/real-world/best_season.json`), so it reads that now.

## Still off

- **High: first-round quarterbacks lose their jobs too soon.** They play 47, 48 and 45 of 100 snaps in years two to four, 59, 53 and 58 before, real 72, 59 and 55. And 11 of 100 starting quarterbacks went undrafted, real 3. Nearly all of a quarterback's rating is craft, so every year can move him past another, and only 32 play.
- **High: undrafted and late-round Pro Bowlers are still about half of real.** The first round holds 57 of 100. The draft still puts the best men on top a little too surely.
- **Medium: first-rounders who never start** went from 7 to 11 of 100, real about 7.
- **Medium: men of 31 and older** play 13.9 of 100 snaps, real 12.1, tackles most.
- **Low: a career's first seasons.** Pros already in the league when a career starts have had no pro years, so it takes about four seasons to show in full.
