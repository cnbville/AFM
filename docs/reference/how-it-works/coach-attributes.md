# The ten coach attributes and the Headhunter: how it works today

Checked against main at 6b4fbc5 on 2026-12-30, with the ten attributes built over it, before they merged.

The design with Cain's rules is `docs/design/headhunter.md`. The code is `crates/afm-engine/src/world/ten/`; the page is Coach development (`crates/afm-game/src/lane_coach.rs`, `app/ui/screens/coachdev.js`). Every size is in `world/ten/sizes.rs`, proposed, not confirmed.

## Quick answers

- Which attributes does a coach have? Ten, 1-20, the same for you, your assistants and every rival: Evaluation, Relationships, Negotiation, Player Development, Leadership, Scheme, Preparation, Adjustments, Game Management, Discipline (`ten/mod.rs`, `Attr`, `Ability`).
- What is ordinary? 10 (`sizes::ORDINARY`). 5 is weak, 16 is rare.
- Is there a recruiting attribute? No. What a coach brings to recruiting is half Relationships, a quarter Evaluation, a quarter Negotiation (`Ability::recruiting`).
- How well does he call plays? As well as his Scheme (`Ability::calling`).
- How do mine grow? By what you do, every Monday (`growth::week`). Never by your age. They fall with age like anyone's (`Coach::age_one_year`).
- How do other coaches' grow? Once a year, by age and job (`Coach::pace`; [staff-and-coaches.md](staff-and-coaches.md), "Ageing and learning").
- What is an archetype? Where you start in the ten, and two abilities nobody else can learn (`ten/archetype.rs`). One is built, the Headhunter. Without one you start at 10 in all ten.
- Do other coaches have archetypes? No.
- Where do I pick it? At the start of a career. A career from before 2026-12-30 picks once on Coach development, and its ten stay where they are (`archetype::choose`).
- What became of an older career's ratings? They turn into the ten on the first load (`ten/old.rs`, `settle`): Leadership from motivation, Player Development from the mean of the eight rooms, Scheme from scheme and your play calling, Adjustments from your in-game adaptation, Negotiation from your negotiating; the network is `Coach::contacts`, no attribute. The other coaches' files read the same way.

## What each one does

A size a man can see counts from an ordinary 10. A size that would move a whole league is read against the men who hold the job at that level today: `World.usual`, the average head coach and the average coordinator of every level in each of the ten, counted on the first of each month without you (`ten/usual.rs`). So no level's games drift because its coaches get better, and one more point is worth the same everywhere.

**Two scales.** The ten are what you see (`Coach.ability`). The world's older formulas were sized on numbers that sat higher, so they read `Coach::measured()`: 5 more in every attribute, 3 more in Evaluation (`sizes::measured`, `MEASURED_OVER`). Yours are read the same way (`World::your_measured`), and so are the two ends of what you read about one of your coaches (`staff_read::ends`); a screen always shows the ten. A new coach is drawn on that older scale (`coach::level_ability`) and written down as his ten; an older file is turned into the ten the same way on the first load, with its last three points opened up again, since 20 was a wall there (`sizes::from_file`). Without this nearly every head coach in the NFL stood at 16 or more and a 16 meant nothing.

- **Evaluation**: how wrong his read of a man is, (20 − E) points of ten against an ordinary coach's (`sizes::misread`). Players: every read of his own (film, practice, the portal, walk-ons, a room at a position) misses by it (`scouting/readers.rs`, `portal_room.rs`). Coaches: how wide your read of them is (`folk/coach_look.rs`).
- **Relationships**: 11 − 0.5 R weeks until a man trusts him (`sizes::weeks_to_trust`). Everything that wins a man's trust in you wins 6 / those weeks of it (`ten::trust_won`; talks, team talks, meetings, the talk mind); bonds grow by the same (`folk/bonds.rs`). What you break breaks as fast for anybody.
- **Negotiation**: 2% off a man's price a point (`sizes::price`). College: a dollar from you is worth 1 / price to every player who weighs it (`ten::said`; recruits, transfers, raises). NFL: he asks you for less and hears more in your offer (`front_office/nfl.rs`, `pro/market.rs`, `ten::said_pro`). Every college head coach has it against his level's typical man; other NFL clubs bargain by their general manager's own skill.
- **Player Development**: every skill's growth in a year × (1 + `GROWS` × his points over the level's usual head coach), and for a worse one the same share less a point, never below nothing (`Usual::develops`, `sizes::growth`, `development.rs`). The body's growth is the weight room's.
- **Leadership**: 17 − L days until a loss is behind the team (`sizes::days_over_a_loss`, `folk/season_mood.rs`); until then it weighs `LOSS_WEIGHS` on the season's feel. It also moves how a talk lands and trust a year.
- **Scheme**: 2 + S of his 22 starters fit what he runs (`sizes::starters_that_fit`). Against the level's usual coach each point makes one more man, the best fits first, play `FIT_POINTS` better on his skills and reads, never his body; each point short costs one (`ten/field.rs`, `Bench::coached`). And how well he calls plays.
- **Preparation**: how many of the opponent's 20 favorite plays his staff knows before the kickoff, with a part of what each coordinator is over the usual one (`Bench::brings`, `Staff::knows`). A play it knows and the level's usual staff doesn't, the defense reads `KNOWN_SOONER` seconds sooner, run or pass; one the usual staff knows and yours doesn't, as much later. Which of the 20 is luck of the week and holds all game (`game/flow.rs`, `reads_ahead`). It also sets how well the film before the game is counted (`Bench::film`; [play-calling.md](play-calling.md)).
- **Adjustments**: the minute his staff has the answer to what hurts it, 70 − 4 A (`sizes::answers_at`, `Staff::answers`). From his minute until the usual staff has its own, his defense reads every play `ANSWER_SOONER` seconds sooner and his offense is read as much later; a staff that is later than usual pays the same (`reads_ahead`). It also moves how fast his callers lean away from what was called before (`Bench::caller`, the caller's adaptation).
- **Game Management**: how often the advice on your screen is right in a hard decision, 3 + G of 20 (`sizes::advice_right`; hard: the two best choices within `HARD` of a win); an AI coach decides by the same (`game/flow.rs`).
- **Discipline**: half a flag less a game a point, against the level's usual coach (`sizes::flags`, `Staff::flags`).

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
- **Not Signed Yet, college**: a recruit's word to another school holds `LISTENS` (65%) less against you once something went wrong there since he gave it: its head coach, his coordinator or his position coach left, or another man at his position said yes to it (`Shake`, `lean`). From five won this way every one of them listens.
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

**A first season at South Carolina, staff running it** (8 July 2025 to early January 2026, one career each, same world): the Headhunter had 40 three-stars, 10 four-stars and a five-star committed or signed on 4 January, a coach with no archetype 34 three-stars and 4 four-stars. First Call brought 42 of them and Not Signed Yet won 14 who had said yes to another school first, so both abilities earn their first upgrade at the first signing day.

**How the world's head coaches stand** (`ten_check world`): NFL about 12.2 on average, 0% to 9% of them at 16 or more in any attribute; FBS 11.7, FCS 9, below that 9.2, high school 5.9.

## Where the knobs are

- `crates/afm-engine/src/world/ten/sizes.rs`: every size on this page, in one place.
- `ten::usual`: who counts as a level's usual coach. `ten::measured_head` reads `game::rules::coach_norm`, the match engine's own norm on the formulas' scale.
- `crates/afm-game/src/learn.rs`, `WORK`: what each thing you do is worth.

## Related pages

- [staff-and-coaches.md](staff-and-coaches.md), [recruiting.md](recruiting.md), [play-calling.md](play-calling.md), [scouting.md](scouting.md), [people.md](people.md)
