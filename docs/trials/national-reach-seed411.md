# National reach and the developer's eye: the seed 411 world (2026-12-09)

Thread "Measure DL6 and NR15 on a world". Cain's cost yes on 2026-12-09 ("and world runs sp11 hour agree"). It measures only: nothing is fixed here, and every cause below is the likely one from the code, for Cain's yes or no.

## What it measures

- **National recruiting's NR15** (`docs/design/national-recruiting.md`): how far kids go, the share of each tier's class from out of state against the real share, and who finds the raw kids.
- **The developer's loop's DL6** (`docs/design/developer-loop.md`): rivals who project, whether a sharp-eyed staff finds a gem first.
- **Neither lane is built.** NR15 needs NR1 to NR12, and DL6 is wave 3. So this is the "before" read on today's code: the marks those lanes must move, measured the way they will be measured after.

## In short

- **How far kids go is close to real.** The world's FBS signees come from out of state 64% of the time (real 66%), from a median 260 miles (real 295), and a program's in-state share has a median of 32% (real 30%). Program by program the in-state shares follow real at 0.80, state by state at 0.86.
- **The mix of distances is off.** Too few come from 500 to 1,000 miles (15%, real 22%). The top 10 reach far but skip the middle (23% from 1,000+ miles, real 14%). The Group of 5 stays near home (60% out of state, real 67%).
- **The design's "top 10 sign 45% out of state (real about 55%)" doesn't hold.** At full size the top 10 sign 61% out of state. Real is 66%, not 55%: the 55% was main's world at tenth size.
- **The raw kids are found near home, late and mostly below FBS.** 5,577 kids of the class of 2026 hold a ceiling at the median FBS signee's or better on 2 stars or less. 18% signed at FBS, 45% below FCS and 24% nowhere. The first program to contact one is below FBS 87% of the time.
- **A sharp eye finds no gems.** The sharpest third of staffs signs no more gems than the dullest (23% against 26% of their signees), and the first staff to reach a raw kid has the sharper eye half the time, as chance would have it.
- **Late bloomers stay near home.** The drafted 2-stars and unrated signed first 43% out of state (real 63%), a median 149 miles away (real 274), and 37% at FBS (real at least 50%).

## How far FBS signees go

FBS scholarship signees of classes 2025-2027 in the world (12,357, about 4,100 a class), real classes 2021-2025 (12,460):

| | Out of state | Median miles | Under 250 | 250-500 | 500-1,000 | 1,000+ | A program's in-state share, median (p10-p90) |
|---|---|---|---|---|---|---|---|
| World | 64% | 260 | 48% | 26% | 15% | 11% | 32% (16%-70%) |
| Real | 66% | 295 | 45% | 21% | 22% | 13% | 30% (12%-64%) |

- **At real overall.** The share from out of state, the median distance and the spread of in-state shares across programs all sit within a few points of real. The family's home state gives the same 64% as his high school's.
- **The 500-1,000-mile band is a third short; 250-500 is a quarter over.** Out-of-state kids come from the next state over, not from the region beyond it. Why, from the code (not traced kid by kid): a recruit's pull to a school falls with distance as 1 / (1 + (miles/300)^2), 0.5 at 300 miles and 0.12 at 800 (`recruiting.rs`, `closeness`), and a program works an area only where its footprint is 0.15 or more (`ground::ai::plan`, `REACH_FLOOR`). Past its own region a program's footprint is the national tier (FBS programs above 0.55 prestige) or the overflow spill (the Group of 5 at 0.45 × the state's overflow × (1 − miles/1,800)), so the middle distances read thin for everyone but the top names.
- **Each class reads alike** (2025: 66%, 2026: 63%, 2027: 63% out of state), though the world's classes run larger than real's: 4,206 and 4,262 FBS scholarship signees from high school in 2025 and 2026, against real's 3,180 and 3,356 with junior college (`docs/research/fbs-classes-and-portal-real.md`; logged in `GAPS.md`, "FBS signees run above real").

## By tier

The world's own prestige ranks the season before each class signed (real: its tiers by class strength):

| Tier | World out of state | Real | World median miles | Real | World 500-1,000 / 1,000+ | Real |
|---|---|---|---|---|---|---|
| Top 10 | 61% | 66% | 342 | 340 | 14% / 23% | 24% / 14% |
| 11-25 | 67% | 65% | 300 | 246 | 18% / 14% | 18% / 11% |
| 26-65 | 69% | 67% | 299 | 325 | 19% / 13% | 22% / 13% |
| 66 on | 61% | 66% | 228 | 281 | 12% / 7% | 22% / 13% |

- **Every tier sits within 5 points of real.** Real is flat at 65-67% from the top 10 down; the world is 61-69%.
- **The top 10 reach far and skip the middle.** A quarter of their signees come from 1,000 miles or more (real 14%) and a seventh from 500-1,000 (real a quarter), and their in-state share is higher (median 39%, real 30%). Why: a program at prestige 0.8 or more always works the five richest areas at its level wherever they are (`NATIONAL_PRESTIGE`, `NATIONAL_AREAS`), so it recruits at home and in the far talent hubs, and its footprint, not those hubs, covers the region in between.
- **The bottom tier is too local** (61% out of state from a median 228 miles, real 66% from 281). The Group of 5 below says why.
- **Real's tiers on the world's programs by name** read the same: top 10 63% (real 66%), 11-25 68% (65%), 26-65 69% (67%), 66 on 60% (66%).

## By conference group

| Group | World out of state | Real | World median miles | Real | World in-state median | Real |
|---|---|---|---|---|---|---|
| SEC | 65% | 63% | 251 | 238 | 27% | 34% |
| Big Ten | 73% | 69% | 322 | 330 | 26% | 31% |
| ACC | 67% | 66% | 302 | 307 | 29% | 31% |
| Big 12 | 62% | 63% | 345 | 347 | 29% | 30% |
| Notre Dame | 93% | 93% | 627 | 552 | 7% | 7% |
| Group of 5 | 60% | 67% | 226 | 286 | 36% | 28% |

- **The power conferences and Notre Dame are at real** within 4 points.
- **The Group of 5 is too local.** 7 points fewer from out of state, 60 miles closer, and all 12 programs most local against real are outside the 2026 power conferences, most of them away from the big talent states: Missouri State signs 52% in state (real 15%), Temple 47% (13%), Eastern Michigan 44% (14%), Liberty 39% (12%), Charlotte 41% (15%), Coastal Carolina 39% (14%), Old Dominion 37% (12%), Navy 28% (7%). Real ones fill their classes from Florida, Georgia and Texas. Why, from the code: a Group of 5 staff's only reach past its region is the overflow spill, 0.45 × the state's overflow × (1 − miles/1,800), so Florida reads about 0.2 from 900 miles and a mid-sized state under the 0.15 floor; the services' lists show it every 2-star in its own state but 3-stars only in the states its men work (`run_signing_stage`, the gate after `region`); and the kid's pull to a school 800 miles away is 0.12.

## By stars

| Stars at signing | World out of state | Real | World median miles | Real |
|---|---|---|---|---|
| 5 | 56% | 60% | 199 | 249 |
| 4 | 56% | 61% | 246 | 256 |
| 3 | 61% | 67% | 238 | 294 |
| 2 or less (unrated too) | 67% | 69% | 275 | 335 |

- **Every band is within 6 points of real**, the rated ones a little more local than real.
- **The mix differs a lot.** The world's FBS signees are 57% 2-stars or unrated (real 16%), 38% 3-stars (72%), 5% 4-stars (11%) and 1% 5-stars (1%). In the class of 2026, 40% of the world's 3-stars took no FBS scholarship (FCS 14%, junior college 8%, Division II, III and NAIA 9%, an FBS walk-on place 3%, none 6%) while FBS gave 2,206 scholarships to 2-stars. The 3-star-and-better tiers are the same size on both sides (about 3,000 a class in the world, 3,000-3,200 listed in real classes 2023-2025), so this is where the world's FBS staffs sign, not a different scale; the world's 2-star tier is far wider than real's list (about 3,200 a class against about 300 listed in 2023-2025). Not traced; a new entry in `GAPS.md`.

## Program by program and state by state

- **138 programs:** the in-state shares correlate 0.80 with real; the world is 2 points more local on average, 10 points apart on average.
- **Most local against real:** the Group of 5 list above, plus Washington State (49%, real 26%), South Florida (80%, 56%), Appalachian State (49%, 26%) and ULM (30%, 10%).
- **Least local against real:** Southern Miss signs 16% in state (real 63%), Virginia Tech 22% (44%), Maryland 25% (45%), Missouri 13% (32%), Georgia Tech 41% (60%), Mississippi State 28% (46%), BYU 27% (45%), UCLA 43% (60%, and from a median 443 miles against real's 231), Oklahoma State 14% (31%), NC State 24% (39%), North Texas 65% (79%), SMU 63% (77%). No one cause: these sit beside a bigger in-state name or in reach of a rich neighbour, and were not traced one by one.
- **42 states:** the share of a state's FBS signees from that state correlates 0.86 with real. Too local against real: Florida 72% (real 60%), Washington 44% (26%), Pennsylvania 36% (22%), Arizona 29% (15%), Idaho 26% (12%), Connecticut 26% (12%), New York 22% (10%), Colorado 22% (11%), Delaware 13% (2%). Not local enough: Mississippi 23% (45%), Nebraska 16% (26%), Wisconsin 18% (25%). Florida fits the thin middle band: real programs 500-1,000 miles away take many Floridians, the world's take fewer, so more stay in Florida. The small talent states fit the Group of 5's short reach: their programs can't reach far, so they sign their own.

## Draft picks by stars at signing

Drafts 2014-2025: the world's 3,097 picks, real's 3,077:

| Stars | World share of picks | Real | World first round | Real |
|---|---|---|---|---|
| 5 | 13% | 11% | 45% | 33% |
| 4 | 21% | 25% | 12% | 14% |
| 3 | 48% | 39% | 7% | 10% |
| 2 | 12% | 6% | 4% | 5% |
| Unrated | 5% | 18% | 1% | 6% |

- **The low-rated make 17% of the world's picks, real 24%.** Real's unrated include 10% of picks never listed at all (walk-ons, kids the lists missed, junior college and lower-division players, and some names that didn't match), so real's true share is a little under 24%; the world's 3-star-and-better pool (about 3,000 a class) is larger than real's listed one in the classes these drafts came from (1,600-2,600, classes 2008-2021), which puts some of real's 2-stars at 3 stars. Both lean the same way, so the world's shortfall is real but under 7 points. Logged as "Stars against the draft" (`GAPS.md`).
- **Five-stars go in the first round 45% of the time (real 33%).** Outside this measure's scope; noted, not logged again.

## Where the drafted late bloomers started

The drafted 2-stars and unrated:

| | Signed first at Power 4 | Group of 5 | FCS | Lower | Drafted from Power 4 | Group of 5 | FCS | Moved school | Out of state | Median miles |
|---|---|---|---|---|---|---|---|---|---|---|
| World (531 picks) | 18% | 19% | 23% | 40% | 54% | 21% | 17% | 48% | 43% | 149 |
| Real (750 picks) | 23% | 27% | 8% | 41% not listed | 48% | 31% | 15% | 40% | 63% | 274 |

Real's first school is known only for the 439 listed at a school, so its row reads 171 Power 4, 205 Group of 5 and 63 FCS out of 750, and the 311 never listed (41%) as their own column; the world's "lower" is Division II, NAIA, Division III and junior college.

- **The world's late bloomers start nearer home and lower.** 43% signed first out of state (real 63%), from a median 149 miles (real 274). FBS signed 37% of them first (real at least 50%), FCS 23% (real at least 8%). They end up at the same places: 54% drafted from the Power 4 (real 48%), after moving school more often (48%, real 40%).
- **Why:** this is the raw kids' story below. A 2-star out of state is on an FBS board only through a high school coach who knows its staff, the tape he sends (FBS 0.3 × his visibility, `SENT_TAPE`) or an academic school's admissions read; and an early offer scores −6 × how far the program sits above his projected level against 1.5 for knowing his coach and 0.5 for closeness (`early_offers`), so his offers come from the level the services' projection puts him at, near home.

## The raw kids (world only)

A raw kid: a true ceiling at the median FBS scholarship signee's or better (60.5 in the class of 2026, 61.1 in 2027) on 2 stars or less, not a specialist. Real has no ceiling to read; its trace is the late bloomers above.

| Class | Raw kids | Signed Power 4 | Group of 5 | FCS | Lower | Nowhere | Any FBS offer | Offers (median) |
|---|---|---|---|---|---|---|---|---|
| 2026 | 5,577 | 10% | 8% | 12% | 45% | 24% | 26% | 1 |
| 2027 | 4,839 | 10% | 9% | 13% | 46% | 23% | 28% | 1 |

- **More raw kids than FBS places.** A class holds about 5,000-5,600 of them against about 3,900-4,300 FBS scholarship signees. 18% sign at FBS (65% of those from out of state); most go below FCS or nowhere.
- **Who finds them first:**

| Class | First early offer: raw kids with one | From the top 10 | 11-65 | 66 on | Below FBS | In his state | Days after the blue chips' first |
|---|---|---|---|---|---|---|---|
| 2026 | 1,590 | 0% | 4% | 20% | 75% | 58% | 189 |
| 2027 | 1,486 | 0% | 5% | 19% | 75% | 55% | 182 |

| Class | First dated contact: raw kids with one | From the top 10 | 11-65 | 66 on | Below FBS | In his state | Days after the blue chips' first |
|---|---|---|---|---|---|---|---|
| 2026 | 5,062 | 0% | 3% | 10% | 87% | 57% | 41 |
| 2027 | 4,335 | 0% | 3% | 11% | 86% | 56% | 48 |

- **Below FBS, near home, half a year after the blue chips.** Three in four first early offers and seven in eight first contacts come from FCS and lower staffs, over half of them in his own state. Why: early offers go only to the top 6% of a class by 0.6 × film + 0.4 × the services' read, and lean on the level his projection reads (`early_offers`); what a staff sees of a kid it doesn't know is his stars (the services' lists), his coach's word by its standing with the coach, and his tape (by level: FBS 0.3, FCS 0.6, Division II and NAIA 1.2, Division III and junior colleges 1.6, `SENT_TAPE`). Nothing reads his ceiling past the projection, which is DL6's lane.

## The staff's eye and the ceiling it signs (DL6's question)

Each FBS signee of 2026 and 2027 with the eye his signing staff brings to his position group (0.6 × the position coach's `Coach::evaluation` + 0.4 × the head coach's, as the board reads it). "Over" is his true ceiling minus what the services' projection predicts for it; a gem is a 2-star or unrated with the median signee's ceiling or better.

| Class | Eye third | Signees | Eye | Over (points) | Gems | Ceiling | Stars |
|---|---|---|---|---|---|---|---|
| 2026 | Dullest | 1,428 | 10.4 | -0.30 | 26% | 60.4 | 2.32 |
| 2026 | Middle | 1,415 | 12.9 | -0.11 | 22% | 61.0 | 2.39 |
| 2026 | Sharpest | 1,419 | 15.3 | +0.42 | 23% | 61.7 | 2.48 |
| 2027 | Dullest | 1,300 | 10.5 | -0.40 | 23% | 60.8 | 2.41 |
| 2027 | Middle | 1,296 | 13.0 | -0.12 | 22% | 61.1 | 2.43 |
| 2027 | Sharpest | 1,293 | 15.5 | +0.52 | 23% | 62.3 | 2.51 |

- **The sharpest staffs sign 0.7-0.9 points of ceiling over the projection more than the dullest, and almost all of it is who they are.** Eye and "over" correlate +0.05 and +0.07; with the program's prestige taken out of both, +0.02 and +0.04. Sharp-eyed staffs sit at bigger names, which sign better film, and film carries some ceiling past the projection.
- **No more gems.** 23% of the sharpest third's signees are gems, 23-26% of the dullest third's.
- **The first to reach a raw kid has the sharper eye half the time** (3,553 raw kids with two or more contacts in 2026 and 3,047 in 2027: the first contact's eye at his group beat the median of the later ones' 50% of the time each year). Chance.
- **Why:** an AI staff's board reads 0.6 × (film + noise) + 0.4 × (the services' projection + noise), with the eye only narrowing the noise, 3.5 − 0.15 × (eye − 10) points (`run_signing_stage`, `eval`). A sharp staff ranks the same blend more exactly; nothing it reads holds the ceiling the projection misses. This is "AI staffs read upside only through the services" in `GAPS.md`, now measured.

## What the lanes should move (proposed, not confirmed)

The same tool on a world built with the lanes, read the same way, against these lines:

- **NR15:** each tier's out-of-state share within 5 points of real's 65-67% (today 61-69%); the 500-1,000-mile band near real's 22% (today 15%) and the top 10's 1,000+ near 14% (today 23%); the Group of 5 near 67% out of state from a median near 286 miles (today 60% and 226); programs' in-state shares at a correlation of 0.80 or better with real (today 0.80, mean gap 10 points).
- **DL6:** the eye and the ceiling over the projection correlated clearly above zero with prestige taken out (today +0.02 to +0.04); sharp staffs signing more gems than dull ones (today 23% against 23-26%); the first contact to a raw kid from the sharper eye more often than chance (today 50%).
- **Both:** low-rated picks nearer real's 24% of the draft (today 17%), more of them starting at FBS (real at least 50%, today 37%) and from out of state (real 63%, today 43%).
- **Cost:** about 5¼ hours on one GitHub machine (this world built in 5 h 9 min), no cost to Cain's budget; the reading is a minute.

## The design's figure, corrected

`docs/design/national-recruiting.md` said "the top 10 programs sign 45% of their class out of state (real about 55%)". The 45% is the G9 world check's figure on four tenth-size worlds, where a class is a tenth as deep and every program signs nearer home; the "real about 55%" was main's own world number in the same line (`docs/reference/how-it-works/ground.md`, "The world check"), not real. At full size the top 10 sign 61% from out of state and real's top 10 66% (real's every tier 65-67%). The design doc now says so.

## The world

- Seed 411 (new), full size, 20 years of history (2006-2025 after the 12 spin-up seasons), every game on the stand-in, as `star_mix build` makes a world. Main at df71c5a. The history took 294 minutes on one GitHub machine (9-12 minutes a season), then the class of 2027 was played on (12 minutes): run 48409143324, 5 h 9 min in all.
- The tool: `national_check` (`crates/afm-tools/src/bin/national_check.rs`), run on GitHub by `.github/workflows/national-check.yml`. It builds the world, writes its rows as CSV, plays one more year and writes that class too.
- The rows: every program's place, prestige by year and its staff's eye by position group as each class signs; every FBS and FCS signee of the last classes with his high school's town, stars, the services' projection and his true ceiling (debug); the class that just signed with its offers, dated early offers and each program's first dated contact; every draft entrant with his stars, colleges and pick.
- Classes read: 2025, 2026 and 2027, the classes still whole. A player who has left the world (drafted, out of football) is an alumnus, not a person, so an older class in the people list is only the men still in it. Each class is read at its own year's divisions (North Dakota State and Sacramento State are FBS from 2027).
- The reader: `python3 -I tools/national/read.py <rows>`. The rows, the reader's output (`read.txt`) and the world job's log are in the project folder at `afm/national-reach/seed411-run48409143324/`.

## The real side

`data/real-world/national_reach.json`, from `data/real-world/scripts/national_reach.py` (open data, no key):

- **Signees:** the 12,460 rated FBS signees of classes 2021-2025 in the sportsdataverse `cfb_recruits` release that the cfbfastR rosters place by hometown (79% to 84% of a class, matched by name at his signing school in his class's season or the next). Out of state when his hometown's state isn't the campus's. Miles from his hometown to the campus, the campus placed where the world places it (`hs_towns.csv`, `world/geo.rs`), so both sides measure alike.
- **Tiers:** FBS programs ranked by their classes 2021-2025 (each class's best 15 grades averaged, a missing place at 70), top 10, 11-25, 26-65 and 66 on. The world is read on its own prestige ranks the season before each class signed, and on real's tiers put on its programs by name.
- **Draft picks:** the 3,077 picks of 2014-2025, each matched to a listed recruit two to six years earlier at his own college, or at another school whose rosters show he played there; never a lone name elsewhere.
- **Stars:** the world's star tiers follow this same release's counts a class (`rates.json`, "recruits per star"), so a star means the same on both sides.
- **What differs:** real's hometown is the rosters'; the world's is his high school's town (the family's home state gives the same share within a point). Real's list holds junior college signees too (the world's first went to junior college shown beside it). Real covers the signees the rosters place; the 16% to 21% they miss are spread over every program.

## Gaps noticed

Each is in `GAPS.md`; nothing was built.

**Logic**
- **AI recruiting's reach is at real overall but wrong in its mix** (medium): the 500-1,000-mile band a third short, the top 10 reaching far and skipping the middle, the Group of 5 too local, small talent states' programs too local. NR15's measured "before".
- **FBS classes lean on 2-stars** (medium): 57% of FBS scholarship signees are 2-stars or unrated (real 16%); 40% of 3-stars take no FBS scholarship. Traced 2026-12-11: mostly S5's speed floors filling the 3- and 4-star tiers, fixed (`docs/trials/fbs-two-stars-trace.md`).
- **AI staffs read upside only through the services** (medium-high, already logged): measured here (the eye adds 0.02-0.04 of correlation with the ceiling past the projection once prestige is out; gems flat; first contact by eye at chance).
- **Stars against the draft** (low, already logged): measured here (low-rated 17% of picks, real 24%; late bloomers start 43% out of state, real 63%).

**Tools**
- **An alumnus keeps no walk-on flag and no signing date** (low): a class can't be read whole once its first men leave the world, so this measure reads only the last three classes.
- **The repo names the same recruit ratings two ways** (low): `rates.json` and `talent_by_state` call the sportsdataverse `cfb_recruits` release ESPN's, `program_talent.py` and `fbs_classes_portal.py` 247Sports' composite. Its star counts match the ESPN counts in `rates.json` and its grades sit on 247's star cut-offs; a research thread quoting it should say which it means.

## Run it again

- **The world:** on a branch, set `.github/national-check/run.txt` (mode `build`, `seed`, `years`, `scale`, `minutes`, `on`), push it, then start the National reach check workflow by hand on that branch (Actions, Run workflow, or `gh api -X POST repos/cnbville/AFM/actions/workflows/national-check.yml/dispatches -f ref=<branch>`); a push alone never starts it. The rows come back to the branch at `national-out/<run id>/`; the world stays a week as the run's `national-world` artifact, and `mode=read` with `run=<id>` reads it again with a newer tool.
- **The real side:** `python3 -I data/real-world/scripts/national_reach.py <raw> data/real-world/national_reach.json` (the downloads are in its docstring; about 30 seconds).
- **The reading:** `python3 -I tools/national/read.py <rows>` (gunzip the rows first or not; a second).
- **Locally:** a scale-0.02 world with one history year takes 10 minutes after a 13-minute release build (LTO off, 16 codegen units); its numbers mean nothing (a tiny class signs nearly everyone), only that the tool runs.
