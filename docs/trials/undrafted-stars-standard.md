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
