# National recruiting: the developer's loop beyond your state

Proposal, 2026-12-06. Thread "Gap test: rewarding the developer mindset". It replaces the developer's loop's DL13 and DL14 (`docs/design/developer-loop.md`), which Cain found too thin:

- "i don't want it to only show up during ground it needs a place in manual scouting searching too otherwise i'm at a severe dissavantage for out of state"
- "feels too limited, like we're promoting 90% in state and only 10% out of state. It needs to be equally detailed and exhaustive"

Everything here is the realistic default. Sizes are proposed, not confirmed, until each lane measures them. Each lane is one aspect with its own yes or no.

## The goal in one line

A staff that wants the raw 6-5 kid in Ohio, Houston or the Central Valley has as many ways to hear about him, see him, race for him and get credit for him as it has at home. It still costs more than at home: flights, time and a weaker name, as in real life.

## What happens today (logged)

Ground's mechanics are national. Any man can work any of the 208 areas, and a flight is priced (`ground/areas.rs`, `trip`; `ground/staff/beats.rs`, `set_areas`). But almost everything that starts a relationship or brings you a name reads your footprint or a distance cap. So the game copies your footprint forward, and growing it means grinding from zero by hand.

| What | Where it stops | Code |
|---|---|---|
| The coordinator's map plan | An area's worth is its talent × (your footprint there + 0.6 at home) × 0.25 if it's a flight. A talent-rich state where you have no footprint is worth about nothing, so no man is ever proposed there. | `ground/staff/beats.rs`, `worth` |
| Day-one standing | Pipelines, footprint and your men's own ties. Near 0 out of state. | `ground/standing.rs`, `derived` |
| Whose news you keep | Your men's areas, else your state, footprint 0.3+ and 400 miles. | `ground/news.rs`, `region` |
| Your clinic | Coaches within 400 miles. | `ground/scenes/coaches.rs`, `CLINIC_MILES` |
| The state convention | Your state's coaches only. | `ground/scenes/coaches.rs` |
| Spring game suite | Coaches within 400 miles. | `ground/scenes/campus.rs` |
| Your camp | Board recruits within 400 miles (before NR9, built 2026-12-22: anyone may sign up). | `scouting/camp.rs` |
| Regional showcases | Rated kids, kids with offers or a fast track time. An unrated raw kid can't get in. | `times.rs`, `regional` |
| Find recruits | Projection fields read "Not seen" without a file. No public sign of growth. | `lane_find/fields.rs`, `value` |
| Assignments to a state or a group | Ranked by 2 × stars + 3 × footprint. | `scouting/dept.rs`, `recruits_where` |
| The board | Offers, visits, commits, Ground leads, three-stars and up. | `scouting/dept.rs`, `watch` |

The people kinds a national staff leans on already exist (junior college and prep coaches, trainers, 7v7 directors, families; `ground/people.rs`, `Kind`). But you meet them only in the areas your men work.

**The AI side (measured 2026-12-09, `docs/trials/national-reach-seed411.md`):** at full size the AI's reach is at real overall (FBS signees 64% from out of state from a median 260 miles; real 66% from 295) and the top 10 sign 61% from out of state (real 66%). The earlier line here, "45% (real about 55%)", was the G9 check's tenth-size worlds against main's own world, not real. What is off is the mix: too few kids from 500-1,000 miles (15%, real 22%), the top 10 reaching far and skipping the middle (23% from 1,000 miles or more, real 14%), the Group of 5 too local (60% out of state, real 67%), and the raw kids found below FBS and near home (the first contact from below FBS 87% of the time, in his own state 57%).

## How real staffs recruit away from home

Each stage of the loop has its own national channels:

| Stage | At home (Ground, built) | Away from home (this proposal) |
|---|---|---|
| Who covers it | Your men's areas, day one from your pipelines | NR1 the map by talent, NR2 the national power schools |
| Who tells you | Head coaches, counselors, trainers, families you know | NR3 your tree, NR4 junior college and prep coaches, NR5 your players from away, NR6 7v7 directors and trainers |
| Who comes to you | Camp, junior days, clinic within 400 miles | NR7 the kids who reach out, NR8 the national convention and clinics, NR9 your camp by your name |
| Where you see him | School visits, Friday nights, evaluation days | NR10 satellite camps, NR11 the open combine circuit, NR12 track meets and basketball circuits |
| Your desk | The film room, Find recruits | NR13 signs of growth in Find, NR14 your staff's national film |
| The race, the clock, credit | DL5, DL6, DL9 | The same lanes, read wherever the kid is (below) |
| The AI | Ground's G9 | NR15 the same channels for every staff, measured |

## Each lane

### NR1: the map reads talent, not footprint

- **The coordinator's plan** weighs an area by its talent at the positions your class needs × your pull there. Your pull is what a kid from there weighs: your name at his level, the distance in his own closeness curve, and your pipelines. Flights cost what they cost. Footprint stops being a gate and becomes one part of your pull (`beats.rs`, `worth`).
- **The metro trip:** in an evaluation period, a man flies to a dense metro and works 4-6 schools a day for 2-3 days. The built schools-a-day already reads density; the plan now proposes the trip.
- **Whose news you keep** follows every area a man worked this year and every place you have a find, not only your state (`news.rs`, `region`).
- **Example:** "Hudson: Houston, three days in May. 22 of last year's FBS signees came from there; we're Known with two head coaches."
- **Built 2026-12-10** (thread "Build NR1"; how it works: `docs/reference/how-it-works/ground.md`, "National recruiting NR1: the map reads talent and your pull"). An area's worth is the talent its schools sent out in the last four classes at the positions your class needs (each kid at the AI's own weight for his stars at your level), times the chance a kid of his stars from there takes you over the school he'd usually sign with at your level: your level and name against that school's, the miles on his own closeness curve against the real median of 295, home against the real 34% of FBS signees who stay in their state (fading for a blue chip the country courts), your pipeline at his school and your footprint in his state (`staff/pull.rs`). A flight loses half its first day, and the map keeps no more far areas than the week's road money flies. The metro trip is the spring's: a man whose map holds a far metro of four or more schools a day that nobody of yours has worked in six weeks flies there Tuesday to Thursday, ahead of the board's days, with its own line in the Monday letter (`week/plan.rs`, `metro_for`). The fall's 42 evaluation days stay with the board's games. Whose news you keep adds every area your men worked in the last year and the area of every find from the last four (`news.rs`, `Region`). Your seat only; the AI keeps its footprint-gated map until NR15. Sizes proposed, not confirmed.

### NR2: the national power schools

- **Real:** IMG, Mater Dei, St. John Bosco, St. Thomas Aquinas and the like have kids from many states. Every top program's men go through there.
- **In the game:** the world's national schools (already in the hunt, `world/hunt/ai.rs`, `schools`) are a node on everyone's map. Standing there is crowded: many staffs are Known, and the head coach's attention is split.
- **What it pays:** word from there travels to the home areas of its kids, not only its own area. So a find there opens doors in three states.
- **Example:** "Bosco's coach is Known with 31 programs. You're one of them since the junior day."
- **Built 2026-12-10** (thread "Build national recruiting lane NR2"; `world/ground/power.rs`; how it works: `docs/reference/how-it-works/ground.md`, "National recruiting NR2: the national power schools"). The national schools are the world's eight real ones (`high_school::NATIONAL_POWERHOUSES`). The crowd is counted on the first of each month: the college staffs Known or better with its head coach from the world's own standing (your seat left out, so the world plays the same with your ground on or off). Up to Known a contact counts in full; past it, his attention's share, 12 staffs over the crowd when more than 12 know him, never under a quarter, for your staff and the AI's alike. Your why reads "he knows 31 programs, yours since April 2027". On your map each national school is its own node (its talent at your needs times your pull); one a flight away whose area the map left off, worth alone the map's last area, is a spring stop: one man, one day at that one school when your men haven't worked its area in six weeks, seeing up to a dozen of its prospects at your level, with a line in the Monday letter. Word from a national school reaches its own area and, three days later, the three home areas with the most of its kids from away (each kid's old school from his high school lines). The AI's map reaches the national schools through its footprint and national tier until NR15. Sizes proposed, not confirmed.

### NR3: your tree, nationally

- **Real:** your old players and assistants coach high school and junior college all over the country. They call their old coach first.
- **In the game:** day one already gives them points (`derived`: 30 for a former player, 40 for a man who coached him). Now they call: a tree man with a raw kid calls you as a Known or better coach would, wherever he is, and DL1's projection naming applies to him.
- **Grows by itself:** every player you coach who becomes a coach adds a node. A long career builds a national web.
- **Example:** "Marcus Bell, your linebacker in 2029, now coaches in Toledo: 'Coach, I've got a 6-6 sophomore who doesn't know how good he can be.'"
- **Built 2026-12-10** (thread "Build NR3 your tree nationally", night proxy; how it works: `docs/reference/how-it-works/ground.md`, "Lane NR3: your coaching tree, nationally"). The build's picks, proposed, not confirmed: a tree man who coaches high school (any role) calls on his own weekday, at most once a month (the same 30-day clock as his list on your man's visit), when your staff is Known or better with him and he holds no grudge; he names at most 3 kids at his school worth your level that you don't have, read two ways as every DL1 teller, the best claims first and a projection first among equals; Trusted adds the truth and his tape before you ask. One call on your desk with his first words (two new bank parts) and who he is to you. The tree grows on the first of each month with every former player you coached (college head and position coaches, the world's record) who coaches, trains or runs 7v7 since, on day one's terms, with a digest line. A tree tie at Known or better doesn't fade below Known by time (a grudge still fades it). Junior college men in your tree wait for NR4, trainers and 7v7 men for NR6.

### NR4: junior college and prep school coaches

- **Real:** the Kansas, Mississippi and California junior colleges, and post-grad prep schools, hold kids from every state: late bloomers, academic cases, the kid who grew a year late. That is the developer's gem's second chance.
- **In the game:** these coaches (`Kind::Juco`, `Kind::Prep`) are tellers whose kids come from everywhere. Their agenda is "homes for his kids moving up" (`people.rs`), so a staff that takes his raw kids and develops them gets his calls first.
- **Example:** "Hutchinson's coach: 'A 6-4 kid from Detroit, 210 last year, 245 now. Grades sent him here. Nobody's on him yet.'"
- **Built 2026-12-10** (thread "Build national recruiting lane NR4", night proxy; how it works: `docs/reference/how-it-works/ground.md`, "Lane NR4: junior college and prep school coaches"; `world/ground/movers.rs`). A mover is the world's recruiting pool's own kid moving up (a prep year's kid unsigned, or a junior college player unsigned, out of the portal, with a season on his clock), read against the senior class he signs beside; a lead on him stays open while he moves up, and tellers' reasons (growth, frame, a new spot) read him too. A junior college head coach's day one with a program is his kids on its roster now, more for the ones who play there (one kid Known, two who play Trusted, never Home on day one); a prep coach starts from your staff's looks at his kids. From 1 September to 30 April, each junior college and prep head coach (and each man of your tree on a junior college staff) Known or better with your staff and holding no grudge calls on his own weekday, at most once a month, from wherever he is, with up to 3 movers worth your level you don't have, read two ways as every DL1 teller. The staffs he trusts with his kids (Trusted, or playing a kid of his now) hear first, from 1 September, and hear about his raw kids; a Known staff hears 21 days later and only about kids whose film already sells them. Trusted adds the truth and his tape (college film for a junior college kid). Your man at a mover's game or on the phone about him gets his coach's list as a high school coach's. The build's picks, proposed, not confirmed: the window, 21 days, 3 names, the day-one sizes (0.25 a kid, 0.45 a kid who plays, at most 74). Not here: a list mailed to every staff, a prep school's record of who took its kids, the AI on these calls and the world measure (NR15).

### NR5: your players from away

- **Real:** an out-of-state player tells you about his old teammates, his 7v7 teammates, his cousin.
- **In the game:** each of your players is a person with his own ties back home (built for families and cousins, `ground/people.rs`). He becomes a teller for his home school and his 7v7 team. His word weighs by his bond with you and how he's doing with you.
- **Example:** "Your freshman from Tulsa: 'My old school has a sophomore corner, all arms. Nobody's seen him because he's on JV.'"
- **Built 2026-12-10** (thread "Build national recruiting lane NR5"; how it works: `docs/reference/how-it-works/ground.md`, "Lane NR5: your players from away"). Each player whose high school is out of state is a teller on Ground (`Who::Player`), never on the ladder: his standing is his bond with your staff's men (just met a Stranger up to in his corner Home). On the days your players are back from home (12 January and the first Monday of June) each speaks up by his best bond (10% just met, 30% knows you, 60% trusts you, 80% in his corner, 90% at the top) times his mood, and names one kid: his brother or cousin first, then a kid at his old school, then a kid from the 7v7 team he ran with one or two classes behind him. He reads them as every teller does (DL1: film and ceiling, his eye's miss), with the eye and straightness he keeps as a former player and an agenda that pushes his people at 0.7, less the closer he is to you. The lead names who told you and the man he told; one memo lists the day's names; his record settles like any teller's. Sizes proposed, not confirmed.

### NR6: 7v7 directors and trainers on the national circuit

- **Real:** NCAA rules keep college coaches away from non-scholastic 7v7 events (checked against each era's rules in the lane). The directors send tape and call instead. Trainers' clients span states.
- **In the game:** the directors and trainers (`Kind::SevenOnSeven`, `Kind::Trainer`) send their teams' tape and names to the staffs they know. Their agenda is "offers for his players" (`people.rs`), so they push their best-now kids first. A director you trust tells you about the raw one too.
- **Example:** "The Florida Fire director sends you 14 names. Your recruiting staff flags one: a receiver who has grown 3 inches since last spring."
- **Built 2026-12-10** (thread "Build national recruiting lane NR6"; `world/ground/circuit.rs`; how it works: `docs/reference/how-it-works/ground.md`, "Lane NR6: 7v7 directors and trainers on the national circuit"). The rule checked: college coaches may not attend non-scholastic 7v7 events since the NCAA Division I board's vote of January 2012, so the sheet and the phone are the channel. Every 7v7 director and trainer in the country who is Known or better with your staff (your program's former players and the men your staff coached are Known from day one) and holds no grudge sends his sheet twice a year: a director in March and June, a trainer in January and May, each on his own day. The sheet is his kids (the built `seven_of` and `trainer_of` rule) who are still recruits, best first, at most 20, with tape on each. He reads each two ways (DL1) and pushes the ones he claims on film, at most three; a Trusted man adds the raw one he believes in, with his reasons and the truth about him. Your free personnel staffer watches the rest of the tape by your department's sort instruction (NR7's read) and flags up to two more, each with a film look and one memo. Pushed kids are leads with the director as teller; flagged kids leads in the staffer's name. Your seat only; the AI gets it with NR15. Sizes proposed, not confirmed (the months, 20 names, 3 pushes, 1 raw for Trusted, 2 staff flags).

### NR7: the kids who reach out to you

- **Real:** every staff gets thousands of questionnaires, emailed Hudl links and social messages from kids nationwide. The recruiting staff sorts them, and a good sorter finds gems.
- **In the game:** each week, kids who want your school send their tape, more of them the bigger your name, by era (online film from 2008 as the film rules read; social messages from about 2012, proposed, not confirmed). Your recruiting staff (`world/departments.rs`) sorts them by its eye and your instruction (best now or projection). The ones that pass land on your desk with a film look attached.
- **Example:** "Monday: 212 kids reached out. Your director flagged 3. One is a 6-6 Kansas junior with basketball tape and a 4.7 laser time."
- **Built 2026-12-10** (thread "Build national recruiting lane NR7"; `world/scouting/reach.rs`; how it works: `docs/reference/how-it-works/scouting.md`, "The kids who reach out"). The recruiting staff that sorts is your personnel staff (`scouting/readers.rs`, `personnel`), the people who already study film on Mondays, not a support department. A kid of the next two classes who hopes to play in college (his film in the top 70% of his class) spreads a week's contacts over the levels he reads himself at, four times better than his film, Division I most and junior colleges least, and inside a level by each school's name and nearness, with a share to the national names he dreams of. Measured on two fresh classes (no offers yet), a January week at full size: FBS 435 a program (Michigan 1,420), FCS 229, Division II 134, NAIA 132, Division III 75, junior college 104; August about half. Your free staffers skim up to 250 tapes a week each by work rate, read each reel with their eye a quarter noisier than a full watch, and the department passes its best five a week (each staffer's best two): a film look, a lead ("He reached out") and one letter. The instruction (best now or projection) is on the department's Kids who reach out tab. Sizes proposed, not confirmed; the counts on a played world wait for NR15's world measure.

### NR8: the national convention and clinics

- **Real:** the AFCA convention in January draws coaches from every state, and staffs speak at clinics far from home.
- **In the game:** January's convention gives you an hour in the hallway with coaches from every state, the ones who know you or your tree first. You can speak at an out-of-state clinic in the spring and meet that state's coaches. Your own clinic draws by your name, not 400 miles (`coaches.rs`, `CLINIC_MILES`).
- **Example:** "At the convention, three Ohio head coaches stop you after your talk on your developmental lifting program."
- **Built 2026-12-10** (thread "Build national recruiting lane NR8"; `world/ground/scenes/coaches.rs`, "Away from home", and the networking trips in `world/folk/network.rs`; how it works: `docs/reference/how-it-works/ground.md`, "Lane NR8"). Your clinic fills its room (80 to 300 by prestige, as before) by a draw over every high school head coach in the country: his pull falls by e every 150 miles at the smallest name to 600 at the biggest (0.6 the program's prestige, 0.4 your own name), and a coach who knows you comes more readily. The AFCA convention is the second week of January through 2026 and mid-February from 2027 (the AFCA's own move to Indianapolis, February 14 to 16, 2027); about one in fourteen high school head coaches come, more near the host city, and your hour in its hallway is 8 of them, your tree first, then the ones who know you, then the ones who walk up: half an event each and their lists. The March clinic trip at a college seat offers the three states your coordinator's map reads best outside your own; you sit in or speak, and that state's coaches come by their miles to the clinic, your session by prestige as at your state's convention, the talk an event with each × the scheme fit, then the hallway. Sizes proposed, not confirmed; not measured on a world (NR15).

### NR9: your camp by your name

- **Real:** a big program's camp draws kids from 30 states; families pay to fly in.
- **In the game:** your camp's draw reads your name, the kid's family money and his distance, open to any kid who signs up, not only your board within 400 miles (`times::your_camp`). Each camper is measured and timed that day.
- **Example:** "June 14: 1,140 campers from 23 states. A 6-5 junior from Indiana with no offers ran a 4.6."
- **Built 2026-12-22** (thread "Make your camp draw by your name"; `world/scouting/camp.rs`; how it works: `docs/reference/how-it-works/scouting.md`, "Your June camp by your name"). Any high school kid of the next three classes may sign up. He spreads the June camps the world already gives him (his name, offers, stars and family money) over every FBS and FCS school's camp and yours: each school's name (0.6 the program's prestige, 0.4 the head coach's own, as your clinic's in NR8), how near it is, further out for the bigger name, and the trip, a day's drive free, a flight only for families with money. A school that wants him (your board, their offer) weighs six times as much. He comes to one of your two Saturdays, and never when he is at another school's camp that day. Every camper is measured and timed and has a look by his position coach; each position coach stops for his best two walk-ups by his own eye, eight a camp at most, and only those become leads. One letter that evening says how many came, from how many states, and who they stopped for. At a big camp your own hours cover part of it: 150 kids at the stations, 60 at the pit, 24 in your group. Measured with `camp_check` on a small world (seed 710, scale 0.02, one year of history, played on to June 13, 2026; expected kids on one Saturday read up to full size, so a single program's number is rough): Alabama 1,108 kids from 37 states, Ohio State 843 from 34, Clemson 695 from 33, Buffalo 215 from 25, Florida A&M 45 from 6 or 7; the middle FBS program about 360, FCS 144, Division II 92. Real one-day camps: Clemson over 500 from 32 states (June 3, 2025), Buffalo 559 from 18 states and Canada, 187 of them Canadian (June 6, 2026), Penn State 300 to 350, Florida A&M nearly 400 from Florida and its neighbours (read in search results, the pages not opened). Your seat only; the AI gets it with NR15. Sizes proposed, not confirmed.
- **Crowds at real, 2026-12-22** (thread "Bring summer camp crowds to real"). Checked on a full-size world (seed 421 played on to June 13, 2026), the first version was further off than the small world showed: Penn State and Ohio State about 1,500 kids a Saturday, Florida A&M 147, and a kid committed to you no likelier to come than any other on your board. Four causes, each fixed where it starts:
  1. A kid's miles to every rival were read from the middle of his state and to you from his own town, so a small school's own neighbours looked as near to the giants as to it.
  2. Every kid chased the big names alike. Nearly every camper is unrated; he goes to be found, so a coach who could take him counts nearly as much as a famous one who won't look. Rated kids still chase the names.
  3. A whole June's sign-ups were put into two Saturdays. Real big schools hold more dates (Ohio State four to nine one-day camps a June, Penn State three to six, Arkansas State four, Marshall three), so yours opens as many as its sign-ups need, about 450 kids a day; you run the Saturdays, your staff the rest.
  4. A kid who was yours still shopped everywhere, and an offer weighed no more than a place on a list of 320. Now an offer weighs 30 times, a board kid you asked 6, and your own commit hardly looks elsewhere.
  - Real: Alabama 560 at the first camp of a June (about 2010), Penn State over 300 (June 2, 2024) to nearly 350 (June 12, 2022), Nebraska over 300 (June 13, 2025), Marshall 217 at the largest of three and nearly 400 at a later one, Stephen F. Austin over 260 and over 200 on two days, Florida A&M nearly 400 (June 6, 2026) and over 200 (2024), Buffalo 559 with 187 Canadians, Saint Francis (NAIA) nearly 70. North Dakota State: 182 of 241 signees over eight classes had camped there; South Dakota State 20 of 22 (2019). All read in search results; the sites themselves can't be opened from the build machines.
  - Board kids came more often before NR9 (about half of those within 400 miles over a June, a flat chance). That was the wrong size: it put 100 or more of a 320-kid board at a big school's two Saturdays, where real ones see a handful of offered kids a day. Overall fewer is right; which ones was wrong, and cause 4 fixes it.
  - Measured with `camp_check` on a full-size world (seed 421, June 13, 2026), expected kids a camp: Penn State 395 at 4 camps, Ohio State 363 at 5, Alabama 385 at 3, Clemson 327 at 3, Toledo 384 at 3, Marshall 246 at 2, Buffalo 200 at 2, Stephen F. Austin 270 at 2, Florida A&M 206 at 2; the middle FBS program 355 at 3 (200 to 449 a camp), FCS 303 at 2, Division II 160, NAIA and Division III 212. Of a program's own commits 28% to 66% camp there in a June, of the kids it offered 11% to 26%, of its whole board 5% to 18%. Buffalo's and Florida A&M's one big day a year compares with their two Saturdays together (400 and 412). A kid has two or three Junes, so half of the commits a June is near the three in four signees who had camped. Sizes proposed, not confirmed.

### NR10: satellite camps

- **Real:** staffs work camps in other states, at other schools' camps. The NCAA's April 2016 ban was rescinded weeks later, and conference rules have changed over the years (checked by the lane).
- **In the game:** in June you can send a man to work a camp in another state, or co-host one with a partner school. Any kid in range can come, and each is measured and timed.
- **Example:** "A satellite camp in Atlanta with a Division II partner: 400 kids measured. Two of them are on nobody's board."
- **Built 2026-12-23** (thread "Build lane NR10, satellite camps"; `world/scouting/satellite.rs`; how it works: `docs/reference/how-it-works/scouting.md`, "Satellite camps"). Your college seat only; the AI gets it with NR15.
  - The rule book by era, as checked: before June 2016 the SEC and ACC kept their coaches to camps in their own state or within 50 miles, everyone else worked camps in two 15-day windows; the NCAA's ban of 8 April 2016 was rescinded on 28 April (the ACC dropped its own ban that day, the SEC at the end of May); from June 2017 a staff works camps on 10 days in June and July, its own included, and only on a college's campus (the April 2017 package). Read in search results (NBC Sports, CBS, SI, FootballScoop, ESPN, On3); the pages themselves can't be opened from the build machines.
  - On 1 May, with your own camp dates, your staff plans up to three satellite camps in the areas the coordinator's map reads best past where your own camp draws (more than 150 miles away, worth at least 0.3 of the best area), each at the nearest college outside the power conferences within 60 miles of the area's center, on a free Tuesday to Thursday from 1 to 25 June, inside the rule book's days and the road money's flights, with two men: the area's man and the position coaches with the most of your board there. You can add one in any far area or call one off on the camp page.
  - Who comes reads your own camp's crowd at the host's campus, with your name counted by the part of your camp's staff that works it: two men of about eleven. The first full-size read gave your whole name to the two men, and Alabama's camp in Chicago drew 2,436 kids, more than its own three Saturdays; a kid comes to be seen by the men there, so this was the cause, fixed where it starts. The host's own campers, who come for the host, aren't read.
  - The day: every camper timed on the host's gates, your board and live leads a camp look, the walk-ups in your men's groups read by their eyes, the ones they stop for leads, one letter that night.
  - Measured with `camp_check` on the full-size seed 421 world played on to 13 June 2026, expected kids at each program's three best areas: Alabama 438 to 595 (Los Angeles, Chicago, the Twin Cities), Ohio State and Penn State 376 to 632, Florida State 284 to 582, Iowa State 338 to 496, Boise State 220 to 423, Toledo 155 to 294, Buffalo 172 to 193, Marshall 143 to 157, North Dakota State 190 to 325, South Dakota State 162 to 272, Florida A&M 158 to 171, Stephen F. Austin 111 to 158. About four in five have no offer, and 0 to 16 are on your board. Real: Michigan's 2016 tour 409 at University School and 426 at South Florida, about 200 in Atlanta, over 700 at Valdosta State's own camp with Michigan there; Penn State works Georgia State's and Wayne State's camps (2025), Michigan Kennesaw State's and Mercer's.
  - Sizes proposed, not confirmed.

### NR11: the open combine circuit

- **Real:** regional combines are open to any kid who pays. Their results are public.
- **In the game:** regional showcases (`times.rs`, `regional`) take any kid whose family can make the trip, not only rated ones, offers or fast track times. Results are public in Find. A staff man at one sees every kid there, sorted by your instruction.
- **Example:** "Dallas regional: 640 tested. Your man's sheet has a 6-4 safety with a 38-inch vertical and no stars."
- **Built 2026-12-23** (thread "Add the open combine circuit"; `world/combines.rs`, `world/scouting/combines.rs`; how it works: `docs/reference/how-it-works/recruiting.md`, "Recorded times", and `scouting.md`, "The open combine circuit"). Your staff's side is your college seat only; the AI gets it with NR15.
  - The circuit: 14 Sundays in the Rivals circuit's 2019 cities and order, open to any kid of the next three classes who can make the trip. Real crowds, read in search results: Dallas 1,530 (24 March 2018), Chicago and Tampa more than 1,200, Miami nearly 1,000, Charlotte more than 700; more than 18,000 kids in 2019 over 14 combines and 12 invitation camps; Nike 14,000 at 17 events in 2009. Free or about $50.
  - Everyone is measured and tested (forty, split, vertical, broad, shuttle, 3-cone, height, weight, arm, hand, wingspan) and the results are public that night. Find reads them for any kid, stars or not, and can list everyone at a city.
  - **Different from the design above:** an FBS staff can't send a man. The NCAA barred football staffs from testing events on 1 August 2006 (Proposal 2005-151), and the FBS still is (2025-26 Division I Manual, 13.1.7.4.2.1). So an FBS staffer reads the posted sheet and pulls the film of the ones it puts first. FCS staffs (from 2008), Division II and III, NAIA and junior college staffs send the area's man when the city is a drive away, and he sees every kid there. Before August 2006 every staff may. Both are sorted by your department's instruction.
  - Measured on the full-size seed 421 world: played from 1 January to 13 June 2026, tested 14,574 kids, 1,041 a stop: Las Vegas 230, Los Angeles 596, Houston 619, Miami 640, Tampa 829, New Orleans 621, Dallas 970, Atlanta 1,641, Charlotte 1,398, Washington 1,745, Cincinnati 1,226, New Jersey 1,913, Chicago 1,259, St. Louis 887 (real 700 to 1,530). Three in four had no stars. Two causes found on the way: an unrated kid's wish took no account of where football matters, so the Northeast drew too many (it now follows his state's football culture), and any small college's offer counted as being recruited, which doubled the late stops (now a Division I offer). A run with 23,000 tested instead of 14,600 gave the same stars and the same offers to within 2%, so the posted times add names to find and leave the ratings where they were.
  - Sizes proposed, not confirmed.

### NR12: track meets and basketball circuits

- **Real:** state track results are public, and basketball circuits show big bodies who move.
- **In the game:** state meet results and the basketball circuit's top bodies become lists your recruiting staff reads each spring, sorted by your instruction. A name on a list gets a film look of his football tape, if he has any.
- **Example:** "From the Ohio state meet: a 6-5 hurdler, 14.2, plays football at a small school. One game of tape."

### NR13: signs of growth in Find recruits

- **Searchable with no file**, the signs real staffs see on a profile:
  - grew since last year (listed height and weight a year ago against today; the lane keeps last year's listing);
  - a parent who played college or pro football (the stored bloodline, `world/background.rs`);
  - the ones already there: young for his class, other sports and their marks, listed size, recorded times.
- **A saved search keeps watching** (built: `lane_find/saved.rs`), so a kid who grows three inches comes to you.
- **Built 2026-12-06** (how it works: `docs/reference/how-it-works/recruiting.md`, "Signs of growth in Find recruits"). Each high school season's line keeps his roster listing at no memory cost; "a year ago" is the newest roster at least half a year old; growth also reads against the median boy his age; growth past his age adds half a point an inch (up to 1.5, proposed, not confirmed) to NR14's one signs score, which Find shows as "Signs of growth (points)" and a projection assignment ranks by. A new column view, "Signs of growth", shows them. A world from before the lane reads its old seasons' listings from each kid's own growth curve.

### NR14: your staff's national film

- **Send to film from the search:** tick rows in Find and send them to your personnel's film study. They work that list first on Mondays (`dept.rs`, `college_day`). Or "Quick look" each from your own hours (`own.rs`, `watch_film`). Either way his file gets a film look, so "Could play", Frame and Room to grow fill in.
- **Assignments take what to look for:** best now (today's order) or projection. Projection ranks by your staff's ceiling read where it has one, else NR13's signs, never stars or footprint (`dept.rs`, `recruits_where`).
- **Example:** "Reed, Ohio, projection": on Thursday he's at a two-star 6-5 junior's practice, not the four-star's.
- **Built 2026-12-06** (thread "Send recruits to film from search"). Until NR13 lands, the signs are the ones the world already keeps: young for his class, his listed frame against his spot, another sport, a parent who played (`scouting/signs.rs`); NR13 adds "grew since last year" there. Quick looks work at the NFL too; sending to the staff's film list is the college's. How it works: `docs/reference/how-it-works/scouting.md`, the college seat's Mondays and assignments. Sizes proposed, not confirmed.

### NR15: every staff on the same channels

- **The AI:** every staff gets NR1-NR14 by its own makeup: a national brand works the metro trips and power schools, a developer staff sorts its inbox for projection, a regional staff stays near home.
- **The measure:** how far kids go (the share of each tier's class from out of state, against the real share) and who finds the raw kids. On a world before it merges (cost on the brief, Cain's yes first). It goes with DL6, which also changes the world's recruiting.
- **Before (2026-12-09, seed 411 at full size on main df71c5a; `docs/trials/national-reach-seed411.md`):** the tool is `national_check` (`national-check.yml`), the real side `data/real-world/national_reach.json`, the reading `tools/national/read.py`. Out of state by tier: top 10 61%, 11-25 67%, 26-65 69%, 66 on 61% (real 65-67% at every tier). Distance: 15% from 500-1,000 miles (real 22%), the top 10 23% from 1,000 or more (real 14%). Group of 5 60% out of state from a median 226 miles (real 67%, 286). Programs' in-state shares at a correlation of 0.80 with real, 10 points apart on average. The raw kids' first contact below FBS 87% of the time, in his state 57%; the drafted 2-stars and unrated started 43% out of state (real 63%). The marks the lane should reach are in the report (proposed, not confirmed).

- **Built 2026-12-24** (thread "Let AI staffs recruit nationally"; `world/ground/channels.rs`, `ground::ai::plan`; how it works: `docs/reference/how-it-works/ground.md`, "National recruiting NR15: AI staffs on every national channel"). Every AI staff has your coordinator's map (talent times its own pull, as many far areas as its road money flies to) with the national schools' spring stops, its tree's calls, its players from away, the convention and its own clinic, satellite camps by the rule book of the day, junior college coaches', 7v7 directors' and trainers' word, the posted combine sheets, and the film kids send. A kid now picks a June camp by its name, the miles, the cost and who wants him, at every school. Track and basketball lists wait for NR12, and an AI staff's own eye for a raw kid for DL6. Sizes proposed, not confirmed.
- **After (2026-12-24, the seed 661 summer world played on 590 days, the same world with and without the lane; `camp_check staffs`, `national_check read`, `tools/national/read.py`):**

| FBS scholarship signees, classes 2026-2027 | Before | After | Real |
|---|---|---|---|
| Out of state | 65% | 67% | 66% |
| Median miles | 286 | 315 | 295 |
| 500 to 1,000 miles | 18% | 19% | 22% |
| 1,000 miles or more | 15% | 17% | 13% |
| Top 10 out of state | 50% | 54% | 66% |
| 11-25 | 69% | 73% | 65% |
| 26-65 | 74% | 75% | 67% |
| 66 on | 61% | 64% | 66% |
| Group of 5 out of state, median miles | 63%, 260 | 65%, 289 | 67%, 286 |
| 5-stars out of state | 35% | 33% | 60% |
| 4-stars out of state | 52% | 53% | 61% |

  The Group of 5 reaches as far as real now. By name instead of by the world's own ranks, the real top 10 sign 68% out of state (61% before). The world's own top 10 stay short because their 4- and 5-stars stay home, which is the kid's own choice and not who finds him: the channels didn't move it, and home's pull is lane RW4's refit (`recruit-weights.md`). Classes and ceilings held (2,834 to 2,827 signees in the class of 2027, median ceiling 62.3 both times). A power program works 31 areas, 25 of them by air; a Division I staff goes to 2 to 3 satellite camps. 86 satellite camps were held in June 2026: 4 staffs and 260 kids in the middle, 615 kids one in ten from the top, 2,547 at the biggest (106 staffs; real: about 1,400 for 90 or more at Mercer's).

## The race, the clock and credit away from home

These lanes already exist in `docs/design/developer-loop.md`. They now read every kid wherever he is:

- **DL5, the clock:** on any kid you are ahead on, on his recruit file and the lead card. It names who is Home with his coach: "Ole Miss is Home with his coach. You're a Stranger. His camp is the 14th." Built 2026-12-06 (`world/ground/window.rs`): a kid known by a look in your file or a place on your board counts as well as a Ground lead.
- **DL6, rivals who project:** a far rival's men can find him too, through the same channels.
- **DL9, credit:** a bloom far from home reaches that area's coaches by word, and your tree. Your finder record shows where your finds came from.

## Lanes and order

One lane a fresh thread; lanes with no arrow between them run at once. The waves fit into the developer's loop's own waves.

| Wave | Lanes | Why then |
|---|---|---|
| 1 | NR13, NR14 | Your desk: only your seat's screens and staff, no world change. |
| 2 | NR1, NR3, NR5, NR7 | Your map and your people. Your seat only. They read DL1's projection naming. |
| 3 | NR2, NR4, NR6, NR8, NR9, NR10, NR11, NR12 | New national channels. They change who sees whom. |
| 3 | NR15 with DL6 | The AI on the same channels, one world measure for all of wave 3 (Cain's yes on its cost). |

## Cain's answers

- 2026-12-06, 17:04 UTC: "agreed" to this proposal at its depth. NR13 and NR14 go ahead with the developer's loop's wave 1 (decisions section 42). Sizes stay proposed, not confirmed.
- NR13 built 2026-12-06 (above).
- NR1 built 2026-12-10 (above).
- NR7 built 2026-12-10 (above), under the night proxy: sizes proposed, not confirmed.
- NR2 built 2026-12-10 (above), under the coordinator's proxy: sizes proposed, not confirmed.
- NR9 built 2026-12-22 (above), on Cain's go for the engine threads: sizes proposed, not confirmed.
- NR10 built 2026-12-23 (above), on the coordinator's start: sizes proposed, not confirmed.
- NR11 built 2026-12-23 (above), on the coordinator's start: sizes proposed, not confirmed.
