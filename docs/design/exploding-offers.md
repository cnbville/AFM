# Exploding offers: a place only if he commits by a date

2026-12-25, from the last college pass (piece 29, first item) and the gap list. Cain asked for it as its own update on 2026-12-05. The coordinator gave the job on the night of 2026-12-25 under Cain's proxy ("You get proxy over everything in order to keep stuff running"). Every pick and every size below is Claude's: **proposed, not confirmed**. How it works today, with file and function: `docs/reference/how-it-works/recruiting.md`, "Exploding offers", and `live-talks.md`, "A date in a recruit's talk".

## The root cause

An offer had no end, and waiting cost a recruit nothing. An AI staff's offers were made fresh at each week's matching and he waited for his own decision day at no risk. Your ask to commit only checked whether he was ready tonight. So no staff could turn its last place at a spot into an answer, and no recruit ever had to ask himself whether the place would still be there.

The fix is one thing that both sides share: a date on an offer, kept in the world (`World::deadlines`), that a recruit weighs like everything else in his race.

## What real staffs do

Read as search excerpts, not whole articles; the links are there to check.

- Coaches give a family time to think, but also a deadline ([Bleacher Report](https://bleacherreport.com/articles/594279-college-athletics-recruiting-the-verbal-offer)). Most want an answer to a verbal offer within about a week, and a recruit can agree a date with the coach ([NCSA](https://www.ncsasports.org/recruiting/managing-recruiting-process/verbal-offers-and-commitments)). When he doesn't take it, the coach works down his list ([Stack](https://www.stack.com/?p=33440)).
- Some offers can only be accepted for a certain time. An average Power 5 program makes about 200 more offers than it can honor ([Sports Illustrated, 2019](https://www.si.com/college/2019/02/05/uncommittable-offers-recruiting-national-signing-day)).
- Summer 2025, a recruit on why he chose early: "There were a couple of schools I was looking at that asked me to commit early, really wanting to get me in their class" ([ESPN](https://www.espn.com/college-football/story/_/id/45869679/college-football-recruiting-2025-missed-summer-commits-five-stars-flips)).
- In the class of 2024, 327 of 1,738 Power 4 commitments broke, 18.8% ([247Sports](https://247sports.com/college/maryland/longformarticle/college-footballs-decommitment-reality-what-the-2024-recruiting-class-says-about-if-commitments-stick-or-not-234573678/)).
- What economists found about exploding offers in general: they bring early and worse matches ([Niederle and Roth, 2009](https://www.econbiz.de/Record/market-culture-how-rules-governing-exploding-offers-affect-market-performance/10010796348)), a deadline only helps the one who sets it in some cases ([Lippman and Mamer, 2012](https://ideas.repec.org/a/inm/ordeca/v9y2012i1p6-21.html)), and people turn such offers down more often than is good for them ([Brown and others, 2014](https://ideas.repec.org/p/txm/wpaper/20141006-001.html)).

No source gives a real count of deadlines per staff or how often one is kept, so the rates here are sized on the world's own books and marked as such.

## The picks

1. **Two kinds of date.** A date ends his place ("the offer is gone after Sunday"), or only what you added for it (a bigger NIL number, a promise on his role), and then your offer stands at what it was. The second is Cain's "commit by this date for a bigger promise".
2. **He never says yes to a school that isn't first with him.** A date lowers the lead you need over his next school, by what waiting now risks him. No date beats another school that is ahead.
3. **What he believes decides how much it presses.** He and his family read what they can see: how many places you have left at his spot, how far he stands above the recruits you usually get, whether your dates held before, whether you moved this one, and how far they trust you. Nobody believes a small school walks away from a five-star.
4. **A push has a price.** Under a week's notice, a proud kid, a family or a man who speaks for him, and a loyal or careful kid all raise the lead you need. So does what going early costs him: the official visit he hasn't had to the school next on his list, and the weeks before his own day while he hasn't had his official visit to the school that asks. So the time to name a day is right after he has been on campus, as real staffs do. A competitor likes the chase a little.
5. **People use the time they are given.** Nearly half answer on the last day, three in ten the day before, the rest in the second half of it. He gets his other official visits in first when he can.
6. **He may ask for more time, once.** His call or his family's comes as a letter, and you answer it: a week more, or the date stands. Giving the week they asked for costs nothing, and his family remembers it.
7. **On the day the offer really ends** unless you gave more time. Your class holds his place until then, so the man you told to wait waits. Offering him again later is allowed, and your next dates are believed less. When he picks another school after that, his letter and signing day's class page say your offer had run out, and why he let the day pass.
8. **A pressed yes is softer.** For two months his word holds him less, the further he was from giving it on his own. So a date can win you a recruit whom others then talk out of it.
9. **AI staffs work the same way**, and he answers their dates by the rule he answers yours. They put a date mostly on the last place at a spot when the next man on the board is about as good and could be gone soon, on the man they think would come, more often right after an official visit and when another school has put a date on him. They wait for a man far above their usual recruits. A hard, ambitious coach or one who needs a class does it more, a loyal one less. A staff may give a week more, keep its word on the day or let it slide, and a coach whose dates slide is believed less.
10. **You hear about a rival's date** on a man you're after from him or his people when you're one of his top three, now and then otherwise, and in any talk with him. It comes in time to act. When their date hurries him to them, his letter and the class page name it.
11. **High school recruits only.** A junior college player gives no verbal commitment in the game, and a transfer's window is his clock.

## In a talk

You can name the day in your own words: "I need to know by Friday", "that number is good until Sunday". The ear hears the deadline, and the game makes it what the button in his file is, waiting on your confirm.

- A day on the place he holds from you, a day on something more in the same line (a bigger number, a promise on his role), or a day on an offer you make in the same breath.
- He answers for that day, never for tonight, and he never gives his word on it in the talk. What he says is his own read, the same one that decides on the day.
- When he wouldn't say yes as it stands, he names up to two things he'd still want before then.
- On a day he already has: a later one is more time, the same one after he asked is your word that it stands, and an earlier one he reminds you of.
- The days other schools gave him are on his mind, and you know them once you have talked.

A deadline said to a transfer works as it did.

## The sizes

All proposed, not confirmed. The leads and pushes are in the race's own points: on that scale an official visit adds about 0.02 (`recruiting::OFFICIAL_PULL`), your staff calls a lead of 0.025 clear (`offer_read::CLEAR`), and a recruit commits on his own at a lead of 0.04 to 0.13, his bar (`front_office::college::hs_bar`).

| What | Size |
|---|---|
| The lead he needs, a date on his place | (his bar + push − 0.15 × belief when nobody else has offered) ÷ (1 + belief) |
| The lead he needs, a date on an extra | his bar + push − belief × what the extra is worth to him |
| Belief, a place | 0.6, + 0.25 / 0.2 / 0.08 with none, one or two places left at his spot, − 0.1 with three or more, − 0.12 a star above the school's usual recruit, + 0.08 a star below |
| Belief, an extra | 0.75, half of the star part, no places to count |
| Less belief | − 0.1 each time this date moved, − 0.15 for each earlier date from that school (two at most) |
| The coach's record | × (0.3 + 0.75 × (kept + 2) ÷ (kept + slid + 3)) |
| Trust in you | × (0.7 + 0.6 × the trust he and his family have in your word) |
| Push: notice | 0.025 for a day or two, 0.01 for three to six days, nothing from a week on |
| Push: pride, home, care, nerve | up to 0.02 by his ego; 0.008 parents or grandparents, 0.015 a handler; up to 0.008 each for loyalty and for a kid slow to adapt; − 0.006 at most for a competitor |
| Push: going early | 0.01 when he hasn't had his official visit to the school next on his list, half for a campus he knows; 0.002 a week until his own day, eight weeks at most, until his official visit to the school that asks |
| A pressed yes | his word's hold up to half less on the first day, back to full over 60 days |
| When the letters call a yes pressed | from 0.35 on a scale where 1 is a yes he was nowhere near giving on his own |
| When the read says he isn't in a hurry | from a lead of 0.1 on his own day, a recruit who means to choose in December or February |
| A place that went | that school leaves him alone for 45 days |
| AI staffs, a place | 0.074 a week at its most pressing: one place left, the next man as good, he would come today |
| AI staffs, a man who wouldn't come today | a tenth as often |
| AI staffs, a man far above their usual recruits | a third as often at 1.75 stars above, full up to half a star |
| AI staffs, their best number until a day | 0.03 a week for a man in the top 30% of the board they could pay over 15% and at least $2,500 a year more |
| How long an AI date runs | about a week, 3 to 21 days, to a Sunday when it is five days or more off, at least 3 days before his own day |
| Your longest date | 45 days, and never past the eve of your class's next signing day |
| Short notice at home | − 2 standing points with his family under a week, − 4 for a day or two, his high school coach half |
| Giving the week they asked for | + 1.5 with his family |
| Your name | a date moved unasked counts as a quarter of one that slid, one taken off or offered again after it passed as half, an offer pulled before its day as a whole one |

## The measure

Played 2026-12-25 with `commit_check` on one full-size world (seed 451, 19 March to 5 December 2026, stand-in games), three times on one build: no dates, this rate, and twice it (`AFM_DATES`; Actions, Commit check).

| | No dates | This rate | Twice it | Real |
|---|---|---|---|---|
| Power 4 commitments broken | 189 of 1,193 (15.8%) | 226 of 1,227 (18.4%) | 214 of 1,216 (17.6%) | 327 of 1,738 (18.8%), class of 2024 |
| Group of 5 | 351 of 1,479 (23.7%) | 383 of 1,512 (25.3%) | 337 of 1,520 (22.2%) |  |
| FCS | 369 of 2,098 (17.6%) | 366 of 2,117 (17.3%) | 391 of 2,120 (18.4%) |  |
| Four-stars | 94 of 435 (21.6%) | 119 of 459 (25.9%) | 116 of 460 (25.2%) |  |
| Five-stars | 29 of 86 (33.7%) | 34 of 89 (38.2%) | 34 of 87 (39.1%) | 11 five-stars flipped at least once, class of 2025 |
| Dates a program from 19 March (Power 4 / Group of 5 / FCS / below) | none | 3.8 / 3.5 / 2.5 / 0.5 | 6.6 / 6.8 / 4.8 / 1.0 | no count exists |
| Said yes by the day |  | 26% / 29% / 37% / 42% | 22% / 29% / 31% / 40% | |

- **What came of them at this rate:** Power 4, 258 set: 68 yes, 106 gone with the day, 59 let slide by the staff, 21 taken off, 4 lost to another school before the day; 43 of them were a best number until the day, not the place. A yes comes from 34% of the three-stars asked, 16% of the four-stars and 4 of 20 five-stars.
- **When:** FBS dates by month, March (from the 19th) 69, April 134, May 111, June 66, July 39, August 33, September 19, October 24, November 8.
- **Broken commitments stay where they were:** the three worlds differ by no more than one world's noise (about 1.1 points a side at the Power 4), and all three sit at or under the real rate. Under a day 17.5% of Power 4 commitments broke and on his own 18.5%; at the Group of 5 19.4% and 25.6%. A pressed yes breaks more often by rule, but only 13 of the 68 at Power 4 schools were pressed.
- **The first try was wrong** (same world, the build before): staffs asked every man they had offered, 7.5 dates a Power 4 program and 10.4 a Group of 5 one, and one in eight said yes. Two causes, both fixed where they started: a man who wouldn't come today was asked four tenths as often as one who would (now a tenth), and an AI school's date was held against the weeks he still meant to wait at full size while yours wasn't (now one rule for both).
- **Speed:** the dates take 42 s of the 262 days on a GitHub machine, about 0.16 s a day.

## What is left

- Transfers and junior college players have no dates (medium).
- Your own staff never proposes a date or sets one while it runs your board (medium).
- A staff that drops a commit because he visits another school, as Clemson's rule does ([Sports Illustrated](https://www.si.com/college/clemson/football/edge-recruit-decommits-clemson-shortly-after-breaking-unwritten-rule)), is its own thing and isn't in the game (medium).
