# Teams weigh how a man works

2026-12-30, thread "Make AI teams weigh players' character". Free agency, trades, recruiting and the portal ignored what a man is like. Every size here is proposed, not confirmed.

## The cause

Only the NFL draft asked anybody. Every other market priced a man on his play, his body and trouble in the papers (`pro::market::case_cut`, `recruit_risk`). What the people who had him every day would say about his work reached no offer, no trade price, no recruiting board and no portal call.

## What real teams do

- **Working hard is paid for.** Whiting and Maynes (*Journal of Applied Psychology*, 2016) read 26,000 news stories on 440 receivers and linebackers drafted from 2006 to 2012. Working harder than asked and helping teammates went with better pro seasons, an earlier pick and more pay: $105,000 more in a receiver's first year and $143,000 in a linebacker's ([UCF](https://www.ucf.edu/news/nfl-draft-values-team-players-ucf-study-finds/), [strategy+business](https://www.strategy-business.com/blog/What-Hiring-Committees-Can-Learn-from-the-NFL-Draft)). We take that as roughly a tenth of what a drafted man made in his first year then; the articles don't give the average, so that share is our estimate.
- **Teams know more than outsiders.** In the same study clubs weighed it more than draft experts did, because clubs can ask the people around him.
- **Trouble is another matter.** It had no link to how they played, and arrested veterans were paid no less (Soebbing, Wicker and Watanabe 2023, 3,500 players). So trouble keeps the small prices it had, and this is about his work in the week.
- **Coaches ask first.** In a 2019 NCSA survey 35% of college coaches named character first, 23% ability. Hugh Freeze says he calls every head coach a transfer has played for.

## What a hard worker is worth in the game

Four national classes of 250,000 boys for each kind of career, followed to the end of their careers (`character_check class`). Beside a man of the same rating and age, a spread of work ethic (3.4 points) adds:

| | One season on | Three seasons on |
| --- | --- | --- |
| Standard: college, 19 | 0.32 | 0.94 |
| Standard: pro, 20 to 23 | 0.18 | 0.30 |
| Standard: pro, 26 to 27 | 0.06 | 0.14 |
| Standard: pro, 28 and older | 0.02 | nothing |
| Open: college, 19 | 0.71 | 2.03 |
| Open: pro, 20 to 23 | 0.88 | 2.21 |
| Open: pro, 26 to 27 | 0.51 | 1.56 |
| Open: pro, 28 to 30 | 0.53 | 1.38 |

Temper, professionalism, competitiveness and coachability added a tenth of that or nothing in a standard career, so teams read work alone.

## The fix

One reader, `world/character.rs`, for all four markets.

- **Who tells them.** His own team sees him every day. A coach who had him before knows him well. Everybody else calls people, and hears less the poorer its eye for people. What is heard counts by how sure it is. No market reads a hidden number, and none reads what a big contract would do to him: that stays with your own Judging Character.
- **What it is worth.** What his work adds over the seasons the team would have him, or what real teams pay for it where that is more: 0.75 points of play a spread. A man the calls speak well of costs about 8% more in the NFL. College bids count the same share of a man's pay (9% a spread of what a staff heard). On a recruiting board a spread is worth 0.2 spreads of film, a little less than scheme fit.
- **Who needs it most.** The worst NFL rosters count it 1.4 times, the best 0.6.
- **What it moves.** The price and the place on a board. Never the read of how he plays, so depth charts and cuts don't move.
- **Not twice.** In an Open career a recruit's projection already holds the hours he will put in, so recruiting boards add nothing there.
- **Yours.** Your NFL club goes by your own file. At a college the figure you see stays the market's.

## Before and after

One full-size world (seed 421), played from 1 January to 11 April 2026 as each kind of career, once with every team deaf (`AFM_CHARACTER=off`) and once with the fix (`character_check world`, `tools/character/read.py`). The two runs are the same world, so the same man's pay can be set beside itself. A spread is 3.4 points of work ethic.

| What a spread of work adds to the same man | Standard | Open |
| --- | --- | --- |
| NFL deals over $2M (333 and 304 men) | +2.6% ± 0.5 | +4.3% ± 0.6 |
| Transfers' money, FBS (1,968 and 2,117) | +5.1% ± 2.1 | +7.9% ± 2.1 |
| What a school pays to keep its own (4,406 and 4,320) | +6.0% | +6.1% |

- **Free agency.** The third of the men who work least got 2.2% less than before in a standard career and 3.8% less in an Open one; the third who work most got 3.7% and 5.1% more. In the Open world hard workers had been paid 4% *less* than others as good; now they are paid about the same or a little more.
- **Clubs keep the workers.** The men re-signed by their own club work harder (13.31 to 13.46 on average, 13.12 to 13.29 in the Open world), because their own club knows them best. The good men still without a club in April had worked a little harder than the usual pro; now they work a little less (13.19 to 12.97, 13.34 to 12.98).
- **The portal.** Men who land at a higher level than they did before the fix work harder than men who land lower (12.4 against 11.7, and 12.5 against 10.8 in the Open world).
- **Recruiting** (standard). Two-star recruits who reach the Power Four went from 11.37 to 11.56. Most of the class had committed before 1 January, so this is only February's part of it.
- **Trades.** About 20 in both, too few to read. A trade price is built on the same club price, and a test holds that it moves.
- **Nothing else moved.** Deals (801 to 810, 780 to 773), money (+2% and +1%), men over $5M a year, entrants, landings and Power Four landings are within what luck does. A day takes as long as before.

The first try counted only a man's own growth: a spread was worth 0.5% of an NFL deal in a standard career, far under what real teams pay. The second gave college 0.75 points of play, but a point moves a college bid by only 3%, so nothing showed. Both sizes are gone.
