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
| NFL deals over $2M (372 and 304 men) | +4.7% ± 0.8 | +4.3% ± 0.6 |
| Transfers' money, FBS (1,968 and 2,117) | +5.1% ± 2.1 | +7.9% ± 2.1 |
| What a school pays to keep its own (4,406 and 4,320) | +6.0% | +6.1% |

The standard runs are on main with PR 1747 (`old-backups.md`), where a free agent asks what clubs would pay, so a hard worker's agent hears it. Before that PR an NFL deal moved by 2.6% ± 0.5.

- **Free agency.** Set beside the middle third, the men who work least lost 5.5% in a standard career and 4.3% in an Open one; those who work most gained 4.4% and 4.6%. Before, hard workers were paid 2% (standard) and 4% (Open) *less* than others as good; now they are paid about the same or a little more.
- **Clubs keep the workers.** The men re-signed by their own club work a little harder (13.32 to 13.40 on average, 13.12 to 13.29 in the Open world), because their own club knows them best.
- **The portal.** Men who land at a higher level than they did before the fix work harder than men who land lower (12.4 against 11.7, and 12.5 against 10.8 in the Open world).
- **Recruiting** (standard, played on to 11 December 2026, a full recruiting year). The 1,227 recruits who went to a higher level than before work harder than the 1,245 who went to a lower one (11.8 against 10.7). Three-star men at the Power Four went from 11.50 to 11.73, two-star men at the rest of the FBS from 11.25 to 11.57. As many men of each star get there as before.
- **Trades.** 67 and 58 over the year, a gap luck makes on its own, and too few to read who goes. A trade price is built on the same club price, and a test holds that it moves. After these runs a young man still worth his draft slot was given the plain 9% a spread; before, his slot moved on the steeper curve of a veteran's price.
- **Nothing else moved.** Deals (800 to 814, 780 to 773), money (0% and +1%), men over $5M a year, entrants, landings and Power Four landings are within what luck does. A day takes as long as before.

The first try counted only a man's own growth: a spread was worth 0.5% of an NFL deal in a standard career, far under what real teams pay. The second gave college 0.75 points of play, but a point moves a college bid by only 3%, so nothing showed. Both sizes are gone.

## Still open

- **What a staff keeps and cuts.** College roster calls (`folk/roster_call.rs`), NFL cuts and practice squads don't ask how a man works, so two men who play the same are a coin toss there.
- **The forecast in Open careers.** Stars, offers and the portal's forecast count his future hours from what he really is (`training/hours.rs`, `foreseen`), so every school knows it equally well and nobody can be wrong about it.
- **College teams don't differ in need.** A bad NFL roster counts work more than a contender. College staffs all count it the same.
- **The real size for veterans and college.** The study is about drafted men's first-year pay. We found none for free agents, transfers or keep offers, so those use the same share.
