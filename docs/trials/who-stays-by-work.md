# Who stays, by how he works

2026-12-31, thread "Weigh work habits in roster cuts". College staffs moved on from men, and NFL clubs made their final cuts and picked practice squads, without asking how hard anybody works. Every size here is proposed, not confirmed.

## The cause

PR 1759 (`teams-weigh-character.md`) gave every market one reader of how a man works (`world/character.rs`), but only where a team pays: free agency, trades, recruiting, the portal. The three places where a team picks between its own men each run on a ranking of their own, and none asked the people who have him every day:

- the college staff's call on each man (`folk/roster_call.rs`),
- an NFL club's cut ranking (`pro::desk_scores`), which also picks the practice squad,
- the smaller choices after it: filling a squad place in season, reserve/future deals, who makes way for a claim or for a man back from reserve.

Two men who played alike were a coin toss there, in the one place where a team knows a man best.

## What real teams do

- **It decides the last places.** Jacksonville's Liam Coen said in September 2026 that two veterans, Ameer Abdullah and Jahlani Tavai, made his 53 partly for how they work ([Roundtable](https://roundtable.io/sports/nfl/jaguars/news/jaguars-hc-coen-explains-why-rb-abdullah-and-lb-tavai-earned-roster-spots)).
- **Colleges too.** Nebraska's Matt Rhule described building his 105 as 57 men, about 38 backups behind them, then roughly ten who may never play but practice well and help the culture ([Rivals](https://nebraska.rivals.com/news/rhule-on-roster-construction-and-getting-to-the-105-limit)).
- **Men who were there say the same** of the last places on a roster ([Sam Acho and Clif Marshall](https://www.samacho.com/resources/how-nfl-players-make-the-53-man-roster-nfl-training-camp-secrets-with-sam-acho-cliff-marshall), [Sports Illustrated](https://www.si.com/nfl/2016/09/01/nfl-53rd-man-nfl-roster-spots-jeremiah-george-hayes-pullard-scooby-wright)).
- We read these as search excerpts; the pages are blocked from here. Nobody we found has measured it for cuts or undrafted men, so the size stays the one real pay gives (Whiting and Maynes 2016, drafted men).

## The fix

The same reader and the same size as in the markets, at the place each choice is made.

- **NFL** (`character::stays`): a spread of work (3.4 trait points) counts 0.75 points of play for a man the club has past this season or can bring along on its squad, half that for the season alone, more in an Open career, where work adds more. The worst rosters count it 1.4 times, the best 0.6. It sits beside the read of how he plays, never in it.
- **College** (`character::stays_at_college`): his staff asks that much less of a man who works before it moves on from him, and that much more of one who coasts: 0.38 points of play a spread with one fall left, 0.56 with two, 0.75 with more.
- **Once.** An NFL club's coaches make roster calls too, and the front office listens to them. The front office already counts his work, so those calls leave it out.
- **You see it.** Your staff's roster report says when his work made the call ("The way he works every day earns him the place."), and so does the staff's pick on the Cutdown screen. Your own staff goes by your own file: nothing until somebody has told you.

## Before and after

**The same morning, read twice** (`character_check stays`): every club's cut and every college staff's calls, with how each man works and without it. Two full worlds, seed 661 on the eve of the 2025 cut and seed 421 on 1 January 2026.

| The NFL's cut | Seed 661 | Seed 421 | 661, Open | 421, Open |
| --- | --- | --- | --- | --- |
| Places on the 53 that change hands | 42 | 37 | 77 | 57 |
| Work of the men who gain one, and lose one | 16.8, 10.2 | 16.8, 9.6 | 16.0, 9.9 | 16.4, 10.2 |
| Rating of the men who gain one, and lose one | 72.7, 72.3 | 71.4, 71.7 | 70.6, 71.0 | 71.1, 71.2 |
| How far behind he was without it | 0.5 (most 1.0) | 0.5 (most 1.4) | 1.1 (most 3.7) | 0.9 (most 2.5) |
| Last year's starters kept, with and without | 551, 552 of 565 | 509, 508 of 510 | 558, 561 of 569 | 510, 509 of 510 |
| Drafted rookies on the 53, with and without | 206, 209 | 187, 192 | 213, 220 | 183, 189 |

The Open columns read each world on the day it was opened, as if the cut were that day; seed 421's are in January. So about one place a club changes hands, between men who play alike.

**The cut played to week 1** (seed 661, `cut_check`, the same world with only the markets hearing it and with everybody): drafted rookies on a 53 181 both ways, undrafted rookies 43 to 42, second-year undrafted men 65 to 68, every position within 0.1 men a club, waiver claims 84 to 77.

**The winter window played** (seed 421, 1 to 25 January, both arms):

| | Before | After |
| --- | --- | --- |
| Men told they aren't in the plans | 301 | 303 |
| How they work | 10.2 | 9.3 |
| Told in this arm only (61 and 53 men): how they work | 11.8 | 7.5 |
| Told in this arm only: their rating | 38.1 | 39.7 |
| Men in the portal | 7,722 | 7,686 |
| FBS men rated 55 and up in the portal | 966 | 967 |

Staffs move on from as many men as before, a little better players on average who work much less. Nobody told in the FBS is rated over 52, so no starter is among them.

**What it does to a staff's list.** Read over every man on 1 January, Power Four and other FBS staffs' lists hold (1,822 to 1,828 and 2,260 to 2,266 men they would move on from), the FCS grows by 2% and Division II by 6% (2,103 to 2,232 of 17,000; 13% in an Open career). We thought Division II men were being read beside harder workers and tried reading each man beside his own level: the list stayed the same (2,235), so that try is gone. More men sit just above a staff's bar than just below it, so anything new a staff learns pushes more of them under. The window itself doesn't grow: the men told are at most a quarter of a program's usual entrants, the ones furthest under their bar first, so this decides who they are and not how many.

## Still open

- **Leaders and competitors are read straight** (low). A college staff keeps a man it sees as a leader, and camp lifts a competitive man in the NFL's cut ranking, both from what he really is, so no staff can be wrong about it.
- **A claim doesn't ask** (low). A club weighs how its own man works before it lets him go for a claimed one, but not how the claimed man works.
- **Claims on cut day** (medium, not from this change). This world makes 84 claims before the change and 77 after; the league made 33 in 2026, and an earlier build made 43.
