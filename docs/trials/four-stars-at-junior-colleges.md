# Qualified four-stars at junior colleges

2026-12-27, thread "Keep qualified four-stars out of junior college", PR 1698. How it works: `docs/reference/how-it-works/recruiting.md` (rosters of a new world, Evaluation, *His school moves on*). Sizes are proposed, not confirmed.

## The gap

Four-stars with the grades and FBS offers signed with junior colleges because Division I classes filled first (seed 7: 20 of 492 in the class of 2012, 113 of 481 in 2014). In real life a four-star who starts at a junior college missed his grades or was in trouble. No case of a qualified, wanted one turned up, so real is close to 0 a class.

## Two causes, both fixed

1. **A new world's rosters filled with two big classes.** Colleges start empty. Two classes, their transfers and the walk-ons put on scholarship filled the 85 places and left together, so every fourth class after them found few places in the country: power programs had 25 places for the classes of 2007 and 2008, then 4.5 and 1.0, then 22.5. Now the limit opens a quarter at a time over the first four falls (`ncaa::opening_share`). This is the start-up part.
2. **On a signing day nobody could beat a commitment.** A staff graded its own commitments five film SDs up on its board, more than any recruit makes up. A class filled by August stayed shut, and a four-star who took his time found over 100 of about 112 classes full, with men three to five SDs below him in them. On the signing days the word now weighs what it weighs in the January room (`portal_room::word_kept`): 2 SDs over how easily the head coach lets a man go, 5 at most, and always 5 on your own board, where only you let a man go. Before the signing days a commitment holds as it did. This is the part that stays in later years.

## Measured

Seed 907 (first season 2006, full size, stand-in games), four-stars without kickers, punters and long snappers, qualified ones, at February's signing day:

| Class | Junior college, before | after | FBS scholarship, before | after | FCS scholarship, before | after | FBS walk-on, before | after |
|---|---|---|---|---|---|---|---|---|
| 2007 | 9 of 325 | 0 of 321 | 254 | 303 | 43 | 16 | 18 | 2 |
| 2008 | 0 of 286 | 1 of 287 | 272 | 237 | 14 | 40 | 0 | 9 |
| 2009 | 42 of 289 | 5 of 298 | 155 | 227 | 15 | 53 | 69 | 13 |
| 2010 | 84 of 335 | 11 of 332 | 92 | 204 | 1 | 102 | 132 | 14 |
| 2011 | 1 of 307 | 6 of 315 | 277 | 239 | 28 | 61 | 1 | 9 |
| 2012 | 1 of 275 | 0 of 275 | 267 | 263 | 7 | 11 | 0 | 1 |
| 2013 | 2 of 233 | 7 of 231 | 196 | 198 | 28 | 21 | 7 | 5 |
| 2014 | 34 of 258 | 4 of 261 | 153 | 202 | 15 | 45 | 54 | 10 |
| All | 173 of 2308 | 34 of 2320 | 1666 | 1873 | 151 | 349 | 281 | 63 |

- **How much was start-up.** With only the first fix, 70 of the 1,240 or so in the classes of 2007 to 2010 still went to a junior college (0, 17, 9 and 44), against 135 without it and 17 with both.
- **The rest.** 34 of 2,320 is 1.5%, the worst class 3.3%. Most of the ones looked at waited, had 60 to 119 full classes on their list and nobody left with a place.
- **Class sizes.** A power program signed 25, 25, 6, 3, 23, 22, 16 and 10 recruits on scholarship in the classes of 2007 to 2014 before, and 20, 16, 12, 12, 14, 18, 13 and 13 after. A Group of 5 program goes from 5 to 31 a class to 14 to 21, an FCS program from 0 to 18 to 8 to 13.
- **Stars by level.** Four-stars a power program 0.9 to 3.9 a class before, 2.4 to 4.2 after. Five-stars at power programs are the same within 0.1 in most classes.
- **Limits.** The scholarship and roster limits hold in both builds: they are the same number, opened in steps. In January 2015 a power program has about 42 walk-ons before and after, a Group of 5 program about 38, an FCS program about 30.

## Today's rules

Seed 661 from 8 July 2025 to late February 2026, before and after. Only the second fix can act here, since a world already built keeps its rosters.

- Qualified four-stars at a junior college on December's signing day: 0 or 1 of 242 before and after.

| Signed on scholarship by late February | Before | After |
|---|---|---|
| Power programs | 1,586 | 1,561 |
| of them four-stars and five-stars | 235 | 233 |
| Group of 5 | 2,024 | 2,007 |
| FCS | 3,017 | 2,918 |

- December's classes are 2% to 6% smaller (power programs 1,448 and 1,418, Group of 5 1,755 and 1,693, FCS 2,701 and 2,548). A staff that wants a far better man who decides in February keeps the place for him. Most of these places fill by late February, not all: 0.4 men a class at power programs and 0.8 at FCS programs are missing.

| Commitments broken | July to December, before | after | July to February, before | after | Real, class of 2024, whole cycle |
|---|---|---|---|---|---|
| Power programs | 14.7% | 16.1% | 14.6% | 17.2% | 18.8% |
| Group of 5 | 13.8% | 14.9% | 13.8% | 16.4% | |
| FCS | 13.3% | 14.1% | 13.7% | 17.2% | |

A first version let the weaker word count in every week of the summer. It broke 21.8%, 25.8% and 24.0% by December, because a better man who had not even committed pushed commitments out week after week. So the word gives way on the signing days only.

## The world checks

On the final code the shared test world (seed 7) passes the five-star check and the new four-star check. Three others are red:

- **Positions' race mix** (FBS quarterbacks 26.2% Black, real 21%) is red on main too, at 27.3% on the same day.
- **Captains who play** (97 of 127, line 80%) sits in a check that is red on main too, on an earlier line. Captains are voted in camp, and the vote counts men who can't play that fall: transfers sitting out a year and men without the grades. In worlds built on main 83% to 85% of captains play today.
- **How far apart teams' race mixes are** reads 8.7 points, line 9.0. Two full worlds built on main read 9.4 and 9.7 (real 13.7), and the luck of one world is about 0.6 either way, so the line is met or missed by chance. This change does not lower it: 11.2 before and 11.7 after on seed 907, and 13.1 before and after for the class of 2026 on seed 661.

## What is left

- **Fixed 2026-12-31** (`docs/trials/fbs-transfer-share.md`: the year is weighed before he moves). **History before 2021: too many transfers into FBS** (own job). A power team in January 2015 of the old build holds 12.6 men on scholarship who came from another four-year school, a Group of 5 team 10.1, an FCS team 8.7 (16.8, 10.5 and 8.6 after the fixes). The NCAA's count of scholarship men (Transfer Composition of Division I Teams, July 2022, its charts read by eye) has FBS at 3.4% to 4.3% from 2004 to 2018 (about 3 men), then 4.7%, 6.0% and 8.7% to 2021, and FCS at about 7% throughout; two-year college men are 7.4% to 10% of FBS, where the world has about 1%. Cause: until 2021 a transfer into FBS sat out a year, but the year is only booked once he has landed (`sits_there` in `portal_day`). Neither he nor the staff weighs it when he chooses (`suitors`). So backups move from one FBS team to another instead of down to where they could play, and a high school class gets 11 to 15 places instead of 20 to 25. That is why four-stars in those years still sign with FCS schools.
