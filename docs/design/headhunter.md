# The coach system: ten attributes and the Headhunter

Designed with Cain 2026-12-26, built 2026-12-30. The words he agreed to: https://claude.ai/artifact/19bphrCi4gsmgf6drbVMaq

Cain, 2026-12-30: "I like the idea and i'm fine with implementing it now and removing the old because we have so much usage left, however i'll eventually finetune it or change it. Just make sure the old structure is removed and the headhunter is in, we'll eventually add different archetypes."

**Only for you.** Cain, 2027-01-01: "my new coach system was only meant for me, the user player. Never for the coaches in the game". The first build gave the ten to every coach in the world; since 2027-01-01 only your coach has them, and every other coach works by the ratings he had before.

How it works today, with files and functions: `docs/reference/how-it-works/coach-attributes.md`. Every size is **proposed, not confirmed** and sits in one file for him to tune: `crates/afm-engine/src/world/ten/sizes.rs`.

## His rules

- Your coach has ten attributes, 1 to 20, "with a direct causation". 5 is weak, 10 ordinary, 16 overpowered and a few years away.
- One attribute changes one direct thing. "Don't get too cute."
- They work in the NFL and in college.
- A number is no wall: no number punishes at 15 and gives nothing at 16. Every point is felt, and day one is not day 999.
- The price sits in the choice. Reward instead of punish.
- Recruiting is no attribute. It is an ability.
- Every archetype gets "2 powerful abilities" that make it "its own playstyle". No other archetype can learn them.
- The general manager and the athletic director only set goals.
- What he wants from recruiting: a first-year coach at Carolina can win a four- or five-star quarterback or edge "if the cards fall right" without throwing money at him; three- and four-stars are "just more attracted to me"; it never hurts with a player who wants you anyway; not "base line + luck".

## The ten

| Attribute | One more point | At 5, 10 and 16 |
|---|---|---|
| Evaluation (players and coaches) | your read of a man is one point closer to the truth | 15, 10 and 4 points off |
| Relationships | a man trusts you half a week sooner | 8½, 6 and 3 weeks |
| Negotiation | he signs for 2% less | 10% more, the market, 12% less |
| Player Development | your starter is one point better after two years | a 60 becomes 61.5, 64 and 70.5 (the draft said 67, 72 and 78; this is what the engine gives) |
| Leadership | your team is over a loss one day sooner | 12, 7 and 1 days |
| Scheme | one more of your 22 starters fits your system | 7, 12 and 18 |
| Preparation | you know one more of their 20 favorite plays before the game | 5, 10 and 16 |
| Adjustments | you find the answer to what hurts you four minutes sooner | the fourth quarter, halftime, after one drive |
| Game Management | the advice on your screen is right in one more of 20 hard decisions | 8, 13 and 19 of 20 |
| Discipline | half a flag less every game | 8½, 6 and 3 flags |

The first five build your team, the last five win you games. They grow by doing. You can grow all ten, but a week is too short to grow them all at once. Your archetype only sets where you start.

## The Headhunter

Modelled on Shane Beamer. He starts high in Evaluation, Relationships and Negotiation, low in Scheme and Game Management. The price: he wins players first and close games later.

**First Call.** Three- and four-stars want to play for you before you have called them, and every week some of them call you. It never takes anybody away.

- Day one: your state and the states around it. In the NFL, good starters other clubs let go.
- After ten men it brought you have signed: the whole country. In the NFL, good starters whose deals run out too.
- After five of them became all-conference players or Pro Bowlers: each one who comes brings a teammate, a five-star too. In the NFL, once a season a star asks his club to trade him to you.

**Not Signed Yet.** A yes to somebody else doesn't stop you until he has signed.

- Day one: he listens when something goes wrong there (his coach leaves, or another man signs at his position). In the NFL the same, between his yes and his signature.
- After five men won this way: he listens even when nothing went wrong.
- When one of them was a five-star or a Pro Bowler: once a year a man says yes to you on the spot.

## Decided while building (proposed, not confirmed)

- A size a man can see (points off, weeks, percent) counts from an ordinary 10. A size that would move a whole league (growth, flags, fits, plays known, answers) is read against a fixed mark for your level, taken once from the ratings of the men who hold that job.
- The first read of a full world put nearly every NFL head coach at 16 or more, so a 16 meant nothing. The ten sit lower: your mark is near 12 in the NFL, 11½ in the FBS, 9 below it and 6 at a high school. The world's older formulas still get the number they were sized on.
- Your two old play-calling numbers became one: how well you call plays is your Scheme.
- You learn by what you do, never by your age. Every other coach's ratings grow by his job each year.
- The eleven roads stay as who you were before: reputation, name, contacts, ties and the room you came up in. They set no attribute any more.
- You can also start without an archetype: an ordinary 10 in all ten, no abilities.
- An existing career keeps its coach: his old ratings become the ten on the first load, and he may pick the archetype once, on Coach development.
- Other coaches have no attributes of this kind and no archetypes. What a coach you might hire shows is your staff's read of his ratings, as before (Cain, 2027-01-01, confirmed). As an assistant your abilities reach the men of your side or room. At a high school they wait until you coach in college or the NFL, and the screen says so.

## Its own page (2027-01-02)

Cain: "I want a page that actively shows my headhunter archetypes and it's effects so i have a constant way to see and thrack progress". A sidebar line named after your archetype, with what the two abilities are doing today, how far each is from its next step, who they have won you and a dated log. The ability cards moved there from Coach development. It changes no size. The one change to results is a bug the page showed: Not Signed Yet counted a man's own yes as something gone wrong at that school, so nearly everyone listened at once; only later days count now. The sidebar line's place, its sections and the log are Claude's picks (proposed, not confirmed).

## Another archetype later

One row in `world/ten/archetype.rs` (its words and its start), its start in `sizes.rs` and its two abilities in a file of their own beside `headhunter.rs`. The career start, the pick on an older career and Coach development list whatever is there.
