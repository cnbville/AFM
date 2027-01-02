# Trade offers against real ones (2 January 2027)

Cain, in his own career (Detroit, NFL start 1 January 2026, seed 929, Open development):

- Contending clubs offered a fourth, a sixth and a seventh for his quarterback of 86 to 89 with two years left.
- Arizona's GM answered an ask of two firsts, a second and a later first for EDGE Salvador Bertke with "That isn't close. We'd be giving you a lot more than we get."
- The Raiders offered 1,434 points for a man; told so, the Vikings came back with 1,496, made up of small picks.
- "Why is a 32nd first round pick ranked the same as a first pick."

Every size below is proposed, not confirmed.

## What real clubs pay

`data/real-world/trade_offers.json`, made by `scripts/trade_offers.py` from nflverse's trades, contracts, drafts and games. Points are the classic chart's: 3,000 the first pick, 590 the 32nd, 190 a mid third, 76 a mid fourth, 34 a fifth, 20 a sixth, 8 a seventh.

**One man for picks, 2011-2026, by the rank of his next deal at his position over the league's starting places** (a quarter, the middle, three quarters and the best tenth of the trades):

| His rank | Dear positions (top five paid 9% of the cap or more: EDGE, WR, DT, CB, OT) | The others |
| --- | --- | --- |
| best tenth | 381 / 803 / 1,147 / 1,184 (19) | 190 / 706 / 1,454 (4) |
| to a fifth | 33 / 190 / 386 / 856 (20) | 10 / 42 / 366 / 420 (9) |
| to a third | 34 / 81 / 202 / 428 (23) | 8 / 24 / 68 / 190 (20) |
| to half | 8 / 27 / 48 / 232 (37) | 8 / 20 / 23 / 35 (9) |
| to three quarters | 8 / 19 / 34 / 156 (64) | 8 / 14 / 20 / 54 (27) |
| the last starters | 8 / 12 / 26 / 30 (45) | 8 / 12 / 34 / 42 (31) |
| behind them | 6 / 12 / 20 / 49 (46) | 2 / 12 / 20 / 40 (42) |

- The price climbs steeply with how good he is. How long he is signed and what he is paid hardly show in it.
- **Quarterbacks** traded alone, by their place among the league's passers over their last three seasons (expected points a dropback), 2002-2026: 11th to 20th a middle of 134 and a mean of 307; 21st to 30th a middle of 20 and a mean of 118 (Garoppolo 420, Wentz 463, Ryan 181, Mayfield 34, Campbell 20, Minshew 20, Keenum 6). Clubs with nobody who bought one under 33 to start paid a middle of 568 (Wentz twice, Taylor, Darnold, Schaub, Bradford, Alex Smith twice, Cassel).
- **How an offer is built** (552 trades): under 45 points one pick in 92%, a third of them with a late one back; 45 to 200 points one in 60% and two in 39%; 200 to 400 two in 67%; 400 to 800 one in 30%, two in 45%, three in 15%; over 800 as often one as two, three or four. The best pick is 90% or more of what was given in the middle trade and two thirds in nine of ten. Picks two drafts further on are 4% of those for a cheap man and next to none for a dear one.
- **Where a first falls**, 24 seasons: September's betting lines go with the place that season at 0.53 and with the next three at 0.31, 0.23 and 0.19. The worst fifth in September picked 10th on average (half of them 4th to 16th), the best fifth 24th (18th to 29th). The record after eight games goes with the place at 0.76, after fourteen at 0.90.
- Star trades: Ramsey 1,454, Mack 1,325 (2018), Revis 1,184, Waddle 1,190 (2026), Adams 1,168 (2022), Buckner 1,150, Hill 1,147, McDuffie 1,131 (2026), Clark 799, Von Miller 610, Burns 543.
- Offers build up in real life too: first bids at 40 to 75% of the final price, clubs who go up two or three times, and a best offer that stands (Stafford 2021, McCaffrey 2022).

## Why the game was off

1. **A pick stood in the middle of its round until the season had set the order.** The worst club's first cost what the champion's did, on 1 January too. Now `pick_place.rs`: where it is expected to fall.
2. **Need was read as a misread.** A club's price was pulled toward the middle club's so that no one wins a man by mistake. The middle club has a quarterback. So a club without one paid as if it had. Now only its read of how good he is gets pulled.
3. **One line for every position.** What he was worth over 5% of the cap counted in full and everything under it at a fifth. Real prices climb steeply and smoothly; quarterbacks climb more gently. Now `price.rs`: what he adds to the lineup, season by season.
4. **Need, the chart and "surplus" were three different reads for buyer and seller.** Now one sum: what the position gives with him less what it gives without him.
5. **No club made cap room for a trade.** On 1 January 9 to 19 of 31 clubs never called, whoever it was; in February 20 to 26. Real clubs turn salaries into bonuses. Now so do these, for a starter.
6. **From January to March** next year's prices read this year's men, and a hurt man under contract wasn't counted at his position.
7. **Flat-chart GMs added small picks up at far more than they trade for**, so your ask looked twice as dear as your man: Arizona read Bertke at 877 and the four picks at 1,779. Picks and men now add up in the same points for everyone (with the fix for clubs that ran out of picks).
8. **An offer was piled up from what the next draft held**, and a club asked for more built a new one from nothing. So a first could become five later picks. Of 107 asks on 13 March it moved 28 times, nine of them without the best pick it had offered.
9. **A GM only ever asked for more.** Past twice what he was getting he said "That isn't close" and stopped.
10. **The margin ate whole sixths and sevenths**: 8 points at the least, a quarter of a small deal.

## What changed

See `docs/reference/how-it-works/nfl.md`, "Trades and picks": where a pick is expected to fall, what makes the price, how many picks, asked for more, a club makes room for a starter, the other GM's answer to your offer.
