# The college sports law (Protect College Sports Act, S. 4668)

Built 2026-12-22 and switched off: it is not signed yet. Every size marked "proposed, not confirmed" is Claude's. The law's own text has not been read (the government's sites are closed to the build machine); what follows is from ESPN's breakdown (Dan Murphy, 20 December 2026), Front Office Sports, Wikipedia and law firms' summaries. Read the text before the first world that ships with it on.

## Where it stands
- Senate 77-22 on 28 September 2026. House 218-205 on 15 December, with changes. Senate 71-27 on the House's version, 19 December. It waits for the president's signature, expected around 1 January 2027.
- **The switch**: `world/sports_act.rs`, `SIGNED`. None: nothing in the game changes. On the day it is signed, put the date there (and in `tests/sports_act.rs`, which fails on purpose until you do): every world and save follows the law from that day.

## What it says, and what the game does
| The law | The game |
|---|---|
| One transfer between four-year schools as an undergraduate; each later one sits the next season | Built (`sports_act::sits`, `moved`; read by the portal, starters' pull, your portal screen) |
| Exceptions: a graduate, his head coach left (not a coordinator), his sport was dropped, harassment or assault; junior college moves don't count | Built but the last, which the game doesn't have |
| Division I only; counted from the signing, a clean slate for everyone | Built |
| Five-year window, from enrollment or the year after his 19th birthday | Already the NCAA's rule from 2026-27 (`eligibility.rs`) |
| $22.5M a year over the House cap, only for players who finished a season at the school | Built for the Power 4, the schools that share the whole cap (`settle`, `Collective::retention`) |
| $5M a year for sports that make no money | Not football's: not built |
| From 1 January 2028 collectives', boosters' and marketing partners' deals count toward the cap | Built (`put_on`) |

## How the pieces work
- **Leaving.** A man who has used his free move and would sit keeps 0.4 of his lean toward the portal on the day he reads it, 0.1 when the season he'd sit is his last. The rule stands outside the read's levelling, so the men it holds don't push others out. A starter's pull to a better offer keeps its own size for a man who sits (0.15).
- **Landing.** Schools bid 0.35 of what they would for a man who plays at once, and no staff takes one who would sit out his last season. Below Division I he plays at once.
- **The fund.** Football gets 75% of it, as of the cap. A school puts in 10% of what its department earns, up to the limit, so a $100M department has about $7.5M for football and only the richest reach $16.9M. The limit grows with the world's cap (`ncaa::revenue_cap`: the House settlement's resets every three years off the books, 4% between, and any ruling on it), so the law reads the same cap with it off and on.
- **What the fund does.** A school pays the men it has from the fund first, which frees the rest of its money for anyone. So its bids rise too. What it can't do is give recruits and transfers more than the money outside the fund (`newcomer_budget`; at your desk `Budget::for_new`, with the reason when a number doesn't fit).
- **2028.** Everything outside the fund fits football's 75% of the cap. Money over it goes into the fund while that has room, and is lost past it. The richest programs' player money falls: a $54M budget becomes about $35M. The Group of 5 and FCS are far under the cap and keep theirs.
- **The books.** The fund is on the department's revenue sharing line from the first money year that starts under the law.

## Still open
1. The signing date, and whether the transfer part starts that day. ESPN and Front Office Sports say at once; some outlets say January 2028.
2. Whether a move under an exception uses up the free one. No report says so; the game says no.
3. The NCAA must set portal windows of two to five weeks. The January 2027 window (4 to 13 January) is known, the later ones aren't.
4. How the fund's limit grows. The game grows it with the House cap (above).
5. How the College Sports Commission will count third-party deals in 2028, and which ones.
6. The first half-year of the fund. The law opens it at signing for the money year in play; the game pays players on 1 July, so it first pays in July 2027. The January portal and keep offers already read it.
