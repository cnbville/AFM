# New deals and contract years by who he is

2026-12-26, thread "Make new deals depend on personality" (step 1 of the personality plan). Cain: "make it personality based yes" (16 October), "you'll never truly change a player, gives more meaning to scouting on personality" (26 December). Every size here is proposed, not confirmed. How it works: `docs/reference/how-it-works/open-development.md`, "His own hours".

## The cause

A big deal took 11% off every pro's own hours and the last year of a deal gave every pro 10%, whoever he was. Four places carried the rule, each reading the contract its own way:

- Void years counted, so a man in the last real year of a deal with void years behind it was not in a contract year.
- A tag or a one-year deal over 3% of the cap read as "he has his big contract", though he plays for the next one. That was 54 of the 201 men just paid in the test world.
- In an open career the dip ended in August, when the growth step clears the flag. A deal signed in March never touched the season it was signed for.

One function reads all of it now (`training/deals.rs`).

## What real research says

- Pay seasons lift some numbers a little and the season after signing drops: [White and Sheldon 2013](https://www.sciencedaily.com/releases/2014/01/140122170622.htm), more than 230 NBA and MLB players over ten years; [Owsik and Tan 2025](https://kerrymtan.github.io/econ/research/NBA_OwsikTan.pdf) found only the drop, in the regular season after the deal.
- NFL studies disagree with each other: [a Skidmore thesis](https://creativematter.skidmore.edu/econ_studt_schol/79) on 59 offensive players found a lift and then a drop, [a Journal of Applied Sport Management study](https://voljournals.utk.edu/jasm/vol9/iss4/5) found contract-year men below the rest.

Read from summaries, not the full papers. They fit an effect that is small for the usual man, mixed across men and gone after about a season, which is what a read by makeup gives. None of them sizes it by personality, so the sizes below are the plan's own.

## The sizes

The 2,930 pros of the Gen 2 test world (July 2025, seed 823):

| His own hours | Least moved | Usual man | Most moved | On average |
| --- | --- | --- | --- | --- |
| After a big deal | 80 of 100 change under 3% | 0 | 7 of 100 lose over 15%, 30% at the end | -2.7% (before: -11% for all) |
| Last year of a deal | 41 of 100 gain under 3% | +5% | 1 in 10 gain 20% | +7.7% (before: +10.5% for all) |

- **Two receivers there with the same deal:** Jackson Ross, who loves the work, loses nothing. Chad Turner loses 23%.
- **The league learns as much as before:** +0.13% over the old rule with every man's real contract, inside the 0.5% allowed. A standard career's own time: +0.12%.
- **A lost season after a payday** reads the same makeup in place of work ethic alone. The odds keep their average: 4.2% for the men just paid (4.3% before), 6.0% for college men paid over $250,000 (6.1%).
- **Over whole careers** (200,000 of twelve years, simulated from the same men): a contract year first sized for the few who live for the next deal cost the league 1.1% of its learning, so it reaches further down now.

## Full worlds: every level holds

Each world was played twice from the same morning, once with the new rule and once on main (Draft check, `growth`; the runs are of commit `ae0d1357`, before one last tidy-up of how small extensions count).

| Seed 421, new rule against main | Open career, 11 seasons, college games played | Standard career, 8 seasons, stand-in games |
| --- | --- | --- |
| NFL average, last January | 75.6 against 75.5 | 75.2 against 75.1 |
| NFL, the best 1 in 100 | 89.5 against 89.6 | 90.6 against 90.6 |
| FBS average | 55.1 against 55.3 | 55.1 against 55.2 |
| Small college average | 46.2 against 46.2 | 45.7 against 45.7 |
| High school average | 27.7 against 27.7 | 27.7 against 27.7 |
| NFL points a team | 23.0 against 22.9 | 22.9 against 23.0 |

- In no January did a level's average part by more than 0.25.
- NFL stars (as good as the best 1 in 100 at the start): 26 against 26 in the open career, 39 against 33 in the standard one. Two runs of the same code differ by about 5, so the 39 is at the edge of luck.
- What a contract does to NFL hours spreads wider between men (0.06 to 0.07 against 0.05) around a slightly lower mean (+0.04 against +0.05 to +0.06).
- The same pair on seed 431 is read in pull request 1692.
