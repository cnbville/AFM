# Your ten coach attributes and the Headhunter: how it works today

Checked over main 0bdb4ade on 2027-01-01, with the ten taken off every coach but yours, before it merged. The archetype's own page added over main 8b6d71d on 2027-01-02, before it merged.

They are yours alone. Cain, 2027-01-01: "my new coach system was only meant for me, the user player. Never for the coaches in the game". From 31 December 2026 to 1 January 2027 every coach had them; now every other coach has the ratings he always had ([staff-and-coaches.md](staff-and-coaches.md), "The coach").

The design with Cain's rules is `docs/design/headhunter.md`. The code is `crates/afm-engine/src/world/ten/`; the ten are on Coach development (`app/ui/screens/coachdev.js`) and your archetype has a page of its own (`app/ui/screens/headhunter.js`), both fed by `crates/afm-game/src/lane_coach.rs`. Every size is in `world/ten/sizes.rs`, proposed, not confirmed.

## Quick answers

- Which attributes do I have? Ten, 1-20: Evaluation, Relationships, Negotiation, Player Development, Leadership, Scheme, Preparation, Adjustments, Game Management, Discipline (`ten/mod.rs`, `Attr`, `Ability`).
- Do other coaches have them? No. Not a rival, not your coordinators, not the head coach you work for. Each keeps his own ratings: teaching room by room, scheme, game management, motivation, discipline, recruiting, relationships (`world/coach.rs`, `Ratings`; `Coach.skill` is `Skill::His` for them and `Skill::Yours` for you).
- What do I see of a coach I might hire? Your staff's read of those ratings: how well he teaches each room, recruits and runs a scheme (`folk/coach_look.rs`; Cain 2027-01-01: "Your staff's read, as before").
- What is ordinary? 10 (`sizes::ORDINARY`). 5 is weak, 16 is rare.
- Is there a recruiting attribute? No. What you bring to recruiting is half Relationships, a quarter Evaluation, a quarter Negotiation (`Ability::recruiting`).
- How well do I call plays? As well as your Scheme (`Ability::calling`).
- How do mine grow? By what you do, every Monday (`growth::week`). Never by your age. They fall with age like anyone's (`Coach::age_one_year`).
- How do other coaches' ratings grow? Once a year, by age and job (`Coach::pace`; [staff-and-coaches.md](staff-and-coaches.md), "Ageing and learning").
- What is an archetype? Where you start in the ten, and two abilities nobody else can learn (`ten/archetype.rs`). One is built, the Headhunter. Without one you start at 10 in all ten.
- Do other coaches have archetypes? No.
- Where do I pick it? At the start of a career. A career from before 2026-12-30 picks once on the archetype's page, and its ten stay where they are (`archetype::choose`).
- Where do I see what it does? The sidebar line named after your archetype ("Archetype" without one), on top for every career (`app/ui/nav.js`, `archetype`).
- What became of an older career's ratings? They turn into the ten on the first load (`ten/old.rs`, `settle`): Leadership from motivation, Player Development from the mean of the eight rooms, Scheme from scheme and your play calling, Adjustments from your in-game adaptation, Negotiation from your negotiating; the network is `Coach::contacts`, no attribute. Nobody else's ratings turn into anything. In a file written from 31 December to 1 January the other coaches hold the ten; each turns back into ratings on the load (`world/coach_form.rs`, `AbilityFile::ratings`).

## What each one does

A size you can see counts from an ordinary 10. A size that moves with the level (how much players grow, how many flags are drawn, how soon a staff has its answers) is read against a fixed mark: your level's usual head coach and usual coordinator, put on your scale once from the ratings of the men who hold those jobs (`ten/usual.rs`, `HEADS`, `CALLERS`). Nothing any other coach does moves your mark, and one more point is worth the same everywhere. The marks for a head coach's Player Development: high school 6.2, a small college 9.3, FCS 9.0, FBS 11.3, NFL 12.2.

What your ten do happens on your team only. Every other team plays, grows and recruits by its coaches' own ratings, as it did before the ten.

**Two scales.** The ten are what you see. The world's older formulas were sized on the other coaches' ratings, which sit higher, so they read yours through `Coach::measured()`: 5 more in every attribute, 3 more in Evaluation (`sizes::measured`, `MEASURED_OVER`; `World::your_measured`). A screen always shows the ten. Your older file is turned into the ten the same way on the first load, with its last three points opened up again, since 20 was a wall there (`sizes::from_file`).

- **Evaluation**: how wrong your read of a man is, (20 − E) points of ten against an ordinary coach's (`sizes::misread`). Players: every read of your own (film, practice, the portal, walk-ons, a room at a position) misses by it (`scouting/readers.rs`, `portal_room.rs`). Coaches: how wide your read of them is (`folk/coach_look.rs`).
- **Relationships**: 11 − 0.5 R weeks until a man trusts you (`sizes::weeks_to_trust`). Everything that wins a man's trust in you wins 6 / those weeks of it (`ten::trust_won`; talks, team talks, meetings, the talk mind); bonds grow by the same (`folk/bonds.rs`). What you break breaks as fast for anybody.
- **Negotiation**: 2% off a man's price a point (`sizes::price`). College: a dollar from you is worth 1 / price to every player who weighs it (`ten::said`; recruits, transfers, raises). NFL: he asks you for less and hears more in your offer (`front_office/nfl.rs`, `pro/market.rs`, `ten::said_pro`). This holds when you set the offer yourself; when you send a coach, your Negotiation times his replaces it, and the two never add up (from the errands on, delegation step 5; `dealing::share`). Another coach's Negotiation is an ordinary rating (`Coach::negotiation`), never one of the ten: it moves what other colleges pay ([recruiting.md](recruiting.md), "Who bargains over the money"). Other NFL clubs bargain by their general manager's own skill.
- **Player Development**: every skill's growth in a year on your team × (1 + `GROWS` × your points over the level's usual head coach), and for a worse one the same share less a point, never below nothing (`ten::usual::develops`, `sizes::growth`, `development.rs`). In the staff's own teaching your part stands at the level's norm (`season::college_parts`, `staff::nfl_teaching`), so it never counts twice. Another head coach teaches as part of his staff, by his ratings. The body's growth is the weight room's.
- **Leadership**: 17 − L days until a loss is behind the team (`sizes::days_over_a_loss`, `folk/season_mood.rs`); until then it weighs `LOSS_WEIGHS` on the season's feel. It also moves how a talk lands and trust a year.
- **Scheme**: 2 + S of your 22 starters fit what you run (`sizes::starters_that_fit`). Against the level's usual coach each point makes one more man, the best fits first, play `FIT_POINTS` better on their skills and reads, never their bodies; each point short costs one (`ten/field.rs`, `Bench::coached`). And how well you call plays (`Bench::caller`).
- **Preparation**: how many of the opponent's 20 favorite plays your staff knows before the kickoff, with a part of what each coordinator is over the usual one (`Bench::coached`, `Staff::knows`). A play it knows and the level's usual staff doesn't, the defense reads `KNOWN_SOONER` seconds sooner, run or pass; one the usual staff knows and yours doesn't, as much later. In a game without you no staff knows more than another. Which of the 20 is luck of the week and holds all game (`game/flow.rs`, `reads_ahead`). It also sets how well the film before the game is counted (`Bench::film`; [play-calling.md](play-calling.md)).
- **Adjustments**: the minute your staff has the answer to what hurts it, 70 − 4 A (`sizes::answers_at`, `Staff::answers`). From your minute until the usual staff has its own, your defense reads every play `ANSWER_SOONER` seconds sooner and your offense is read as much later; a staff that is later than usual pays the same (`reads_ahead`). It also moves how fast your callers lean away from what was called before (`Bench::caller`, the caller's adaptation).
- **Game Management**: how often the advice on your screen is right in a hard decision, 3 + G of 20 (`sizes::advice_right`; hard: the two best choices within `HARD` of a win); an AI coach decides by his own game management, as he always did (`game/flow.rs`).
- **Discipline**: half a flag less a game a point, against the level's usual coach (`sizes::flags`, `Staff::flags`).

## The archetype's page

`archetype_page` (`lane_coach.rs`, `archetype_page`).

- **Counts**: free players First Call reaches today, those on your file (and how many of them are committed to you), who said yes elsewhere and listens, who First Call has signed and how many became stars, who Not Signed Yet has won.
- **The two abilities**: each step and how far you are from the next one.
- **First Call at work**: the players it reaches that you offered, that committed to you, called you or were brought by a man of yours (in the NFL every free starter it reaches), with your staff's read of your offer (`offer_read::shown`), never the true number.
- **Not Signed Yet at work**: who turned to you and hasn't signed, who said yes elsewhere and listens with the reason, and how many don't listen yet (`headhunter::working`).
- **What happened**: a dated log of the calls, teammates, flips, signings, stars, upgrades and yeses on the spot (`Hunter.log`, `Did`). A career from before 2027-01-02 starts it empty; who the abilities won was always kept.
- **Your ten since day one**.

## How you grow

- What you do yourself counts into the week in the one attribute it works: film into Evaluation, a talk into Relationships, an offer you set into Negotiation (`crates/afm-game/src/learn.rs`, `WORK`, for the game's commands; `growth::meeting` for the meetings you hold; `growth::lived` for stories and ambitions).
- Each Monday a full week's learning (`WEEK_LEARNS`) is split over the ten by what you did, so all ten never grow at once. The same thing over and over stops counting (`WEEK_ONE`), and each more piece of work on one attribute teaches less (`WEEK_FULL`). What your staff did for you still teaches you a little of everything (`WEEK_BASE`).
- The last points come slowest (`growth::room`). Out of work a week teaches a third.
- How long it takes (`ten_check weeks`): all of it left to your staff, 10 gains 0.3 in a year. A year with one attribute worked among many brings 0.8. With the page's plan, 2.4 in the first year: 5 to 10 in 1.5 years, 10 to 16 in 3.3 years, 16 to 18 in 2.5 more. Nearly every free hour in one attribute takes 10 to 16 in 2.2 years.
- Coach development shows each week's gains and the work behind them (`Learning::weeks`), where you started, where the season started and today.

## The Headhunter

He starts at Evaluation 14, Relationships 14, Negotiation 13, Player Development 10, Leadership 11, Scheme 7, Preparation 10, Adjustments 9, Game Management 6, Discipline 10 (`sizes::HEADHUNTER_START`). His abilities are in `ten/headhunter.rs`. They work where you hold a job in college or the NFL; an assistant's reach the men of his side or room; at a high school they wait.

- **First Call, college**: `FIRST_CALL` (0.14) of appeal for you with every 3- and 4-star, recruit or transfer, from your school's state and the states around it (`lean`, `transfer_lean`). It only adds. Every Monday up to three of them who are free and have no offer from you call you, each a lead on Ground (`callers`). From ten signed: the whole country. From five of those with all-conference honors or a Pro Bowl since: each who gives you his word brings a teammate, a 3-star or better from his school or within 60 miles, a 5-star too, who weighs you by `BRINGS` more (`brings`).
- **First Call, NFL**: `FIRST_CALL_NFL` (0.04) more in your offer's worth, as much as about 16% more money to most men, to a free agent who started eight games or more last season and was let go; from ten signed also one whose deal ran out (`offer_lean`). From five who became Pro Bowlers: once a season, while trades are open, a Pro Bowler of the last two seasons asks his club to trade him to you; it listens to you and he goes nowhere else (`star_asks`, `pro/asks.rs`).
- **Not Signed Yet, college**: a recruit's word to another school holds `LISTENS` (65%) less against you once something went wrong there since he gave it: its head coach, his coordinator or his position coach left, or another man at his position said yes to it (`Shake`, `lean`). Only what happens after the day of his own yes counts (`shaken`; before 2027-01-02 his own yes counted as another man at his position, so nearly every man listened at once). From five won this way every one of them listens.
- **Not Signed Yet, NFL**: a man who agreed with another club and hasn't signed takes your offer when it trails his by less than `LISTENS_NFL` (`sways`), on the same terms.
- **A yes on the spot**: once one of those you won was a 5-star or a Pro Bowler, once a year you may take one man's yes at once, from his file (`on_the_spot`, the game's `coach_spot`, a big action that asks first).
- The upgrades are counted from what the abilities won you, never stored (`Hunter::first`, `Hunter::second`); a letter says it the week you earn one.

## Measured

`cargo run --release --bin ten_check -- weeks | grow | world <file> | field <file> [games] [nfl|fbs] | pull <file> [program] | play <file> <days> <who> [program]`.

All read on 2026-12-30 on the summer 2025 world of seed 661 with South Carolina and a middle NFL club. Every size stays proposed, not confirmed.

**Points of margin a game against the same coach at 10** (on the match engine, 200 to 700 games an arm, each read good to 0.6 to 1.2 points). Five is weak, 16 is rare.

| Attribute | FBS at 5 | FBS at 16 | NFL at 5 | NFL at 16 |
|---|---|---|---|---|
| Scheme | −2.7 | +2.9 | −2.8 | +1.1 |
| Preparation | −2.1 | +2.3 | −1.9 | +2.0 |
| Adjustments (at `ANSWER_SOONER` 0.08; built at 0.12) | −2.0 | +1.5 | −1.3 | +0.5 |
| Discipline | −2.5 (8.4 flags) | +4.7 (4.1 flags) | −1.6 (9.0 flags) | +3.1 (4.5 flags) |
| Game Management | +0.2 | +1.6 | not read | not read |

**Two years under one head coach**, overall of starters from 5 to 16 of his Player Development:

| Who | Standard career | Open development |
|---|---|---|
| High school, 15 to 17 | 35.4 to 42.0 | 33.3 to 44.7 |
| College, 18 to 20 | 43.7 to 51.0 | 41.2 to 51.7 |
| College, 20 to 22 | 49.6 to 54.4 | 45.0 to 53.5 |
| NFL, 22 to 24 | 53.8 to 57.1 | 47.0 to 49.7 |
| NFL, 26 to 28 | 56.5 to 57.0 | 44.2 to 46.3 |

A pro past 25 learns little from anybody, so the attribute is felt on an NFL club's young men.

**First Call at South Carolina in July**, recruits of his state and the states around it, if he offers too: 3-stars who have him first 23.5% to 33.3%, in their top three 75% to 85%; 4-stars first 0% to 9%, in their top three 22% to 44%; 5-stars and the rest of the country unchanged on day one.

**A first season at South Carolina, staff running it** (8 July 2025 to early January 2026, one career each, same world): the Headhunter had 40 three-stars, 10 four-stars and a five-star committed or signed on 4 January, a coach with no archetype 34 three-stars and 4 four-stars. First Call brought 42 of them and Not Signed Yet won 14 who had said yes to another school first, so both abilities earn their first upgrade at the first signing day. Measured before the 2027-01-02 fix above, so Not Signed Yet wins fewer now; not measured again at full size. On a small world in August the fix took the men listening from 53 to 29.

**The marks yours are read against** (`ten_check world` on the same world, 8 July 2025; the other coaches' ratings put on your scale):

| Level | Player Development | Scheme, Preparation | Game Management, Adjustments | Discipline |
|---|---|---|---|---|
| High school | 6.2 | 5.9 | 5.7 | 6.0 |
| Small college | 9.3 | 9.3 | 8.7 | 9.2 |
| FCS | 9.0 | 8.9 | 8.4 | 9.0 |
| FBS | 11.3 | 11.7 | 11.3 | 11.8 |
| NFL | 12.2 | 12.3 | 11.8 | 12.8 |

**The others play as before.** One small world (seed 953) built on the game from just before the ten and on this one: after each of five seasons every other coach's ratings, every player, game and contract were the same to the last digit (2027-01-01).

## Where the knobs are

- `crates/afm-engine/src/world/ten/sizes.rs`: every size on this page, in one place.
- `crates/afm-engine/src/world/ten/usual.rs`: your level's marks. `ten::measured_head` reads `game::rules::coach_norm`, the match engine's own norm on the formulas' scale.
- `crates/afm-game/src/learn.rs`, `WORK`: what each thing you do is worth.

## Related pages

- [staff-and-coaches.md](staff-and-coaches.md), [recruiting.md](recruiting.md), [play-calling.md](play-calling.md), [scouting.md](scouting.md), [people.md](people.md)
