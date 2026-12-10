# National reach and the developer's eye: the seed 411 world (2026-12-09)

Thread "Measure DL6 and NR15 on a world". Cain's cost yes on 2026-12-09 ("and world runs sp11 hour agree"). It measures only: nothing is fixed here, and every cause below is the likely one from the code, for Cain's yes or no.

## What it measures

- **National recruiting's NR15** (`docs/design/national-recruiting.md`): how far kids go, the share of each tier's class from out of state against the real share, and who finds the raw kids.
- **The developer's loop's DL6** (`docs/design/developer-loop.md`): rivals who project, whether a sharp-eyed staff finds a gem first.
- **Neither lane is built.** NR15 needs NR1 to NR12, and DL6 is wave 3. So this is the "before" read on today's code: the marks those lanes must move, measured the way they will be measured after.

RESULTS

## The world

- Seed 411 (new), full size, 20 years of history (2006-2025 after the 12 spin-up seasons), every game on the stand-in, as `star_mix build` makes a world. Main at df71c5a.
- The tool: `national_check` (`crates/afm-tools/src/bin/national_check.rs`), run on GitHub by `.github/workflows/national-check.yml`. It builds the world, writes its rows as CSV, plays one more year and writes that class too.
- The rows: every program's place, prestige by year and its staff's eye by position group as each class signs; every FBS and FCS signee of the last classes with his high school's town, stars, the services' projection and his true ceiling (debug); the class that just signed with its offers, dated early offers and each program's first dated contact; every draft entrant with his stars, colleges and pick.
- Classes read: only the classes still whole. A player who has left the world (drafted, out of football) is an alumnus, not a person, so an older class in the people list is only the men still in it.
- The reader: `python3 -I tools/national/read.py <rows>`. The rows and the run's log are in the project folder at `afm/national-reach/`.

## The real side

`data/real-world/national_reach.json`, from `data/real-world/scripts/national_reach.py` (open data, no key):

- **Signees:** the 12,460 rated FBS signees of classes 2021-2025 in the sportsdataverse `cfb_recruits` release that the cfbfastR rosters place by hometown (79% to 84% of a class, matched by name at his signing school in his class's season or the next). Out of state when his hometown's state isn't the campus's. Miles from his hometown to the campus, the campus placed where the world places it (`hs_towns.csv`, `world/geo.rs`), so both sides measure alike.
- **Tiers:** FBS programs ranked by their classes 2021-2025 (each class's best 15 grades averaged, a missing place at 70), top 10, 11-25, 26-65 and 66 on. The world is read on its own prestige ranks the season before each class signed, and on real's tiers put on its programs by name.
- **Draft picks:** the 3,077 picks of 2014-2025, each matched to a listed recruit two to six years earlier at his own college, or at another school whose rosters show he played there; never a lone name elsewhere.
- **Stars:** the world's star tiers follow this same release's counts a class (`rates.json`, "recruits per star"), so a star means the same on both sides.
- **What differs:** real's hometown is the rosters'; the world's is his high school's town (the family's home state gives the same share within a point). Real's list holds junior college signees too (the world's first went to junior college shown beside it). Real covers the signees the rosters place; the 16% to 21% they miss are spread over every program.
