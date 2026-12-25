# FCS standouts moving up: where this stands

Paused 2026-12-25 (Cain: "from now on, scale it down"). Nothing is built and nothing is measured yet. The cause below is read from the code on main `fd6fefa6`. The plan is proposed, not confirmed.

## The gap

Men a school, September 2026 to September 2027 on seed 421 (`docs/trials/january-transfer-habit.md`, "Measured together"), against real rosters (`data/real-world/roster_flow.json`, 2026):

| New men from FCS | World | Real |
|---|---|---|
| Power 4 | 2.2 | 3.2 |
| Rest of FBS | 1.7 | 6.1 |

Real FCS schools lose 5.4 men a year to the FBS, 3.5 of them to schools outside the Power 4. These world numbers are from before PR 1565, PR 1594 and PR 1619.

**The real number from Division II and below is a floor, not a target.** `roster_flow.json` says 0.5 at the rest of FBS (the world has 4.7). ESPN's files list few rosters below Division I, so most men who come from there read as "not listed before". Find a better count before cutting that flow to 0.5.

## Likely cause

A man below FBS has one road up, and it doesn't read who he is.

- `recruiting::moves_up` asks him to beat the median starter of all FBS by a point. Most real movers go to schools outside the Power 4, where the starters are weaker.
- `recruiting::move_up_chance` then gives everyone who clears it the same chance: 0.15, or 0.24 where his school has little money, times the window's flow.
- The weighing of money and a bigger stage by his makeup is closed to him. `stay_read::weighed`, `stay_read::chances`, `elsewhere::best` and `elsewhere::coming_back` read FBS starters only.

So an FCS starter good enough for a school outside the Power 4 has only a starter's small lean, and the FBS staffs fill those places with other men.

## Plan

1. Measure how many FCS men would play at a school a level up, how many clear today's bar and how many enter.
2. Let a man below FBS weigh what waits a level up the way an FBS starter does: schools where he would play, his play less the level's discount, money and stage by greed, ambition, ego and loyalty. It replaces the flat chance.
3. Keep these in step: the staffs' class plans (`who_leaves`, `moves_up_all`, `stay_read::chances`), the head starts sold on men moving up (C15), where a man who moves up may land (`Why::MoveUp`), the graduate window's `starter_up`, and the year out under the college sports law (`sports_act::sit_hold`).
4. Check that men from Division II and below don't grow with it.

## Open pull requests in the same code

- **PR 1627** (every staff watches transfers) changes who wants an entrant (`suitors`), not who enters. In its own year on seed 421 the rest of FBS takes 2.5 men from below (5.0 before) and 1.9 from FCS (1.6 before), and Power 4 takes 1.7 from FCS (2.2 before). Measure on main with it in.
- **PR 1586** (signing day) changes nothing about who enters. It conflicts with main.

## How to measure

A full-size year takes 20 to 25 minutes on 4 cores.

1. `roster_flow <January 2026 world> 0 <September world>`
2. `play_on <September world> 122 <January 2027 world>`
3. `roster_flow from <September world> <January 2027 world>`, once on main and once on the fix
