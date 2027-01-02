# The college sports law (Protect College Sports Act, S. 4668)

Built 2026-12-22 (transfers and money) and 2026-12-25 (coaches, agents, scholarships, tampering, players from abroad), and in force in the game from its signing on 4 January 2027. Every size marked "proposed, not confirmed" is Claude's. Built from quotes of the text (law firms, ESPN's breakdown by Dan Murphy, 20 December 2026, and Wikipedia), then checked on 2026-12-25 against the text both houses passed, the one the president signed: [govinfo.gov, BILLS-119s4668enr](https://www.govinfo.gov/content/pkg/BILLS-119s4668enr/html/BILLS-119s4668enr.htm). What that check changed is in its own section below.

## Where it stands
- Senate 77-22 on 28 September 2026. House 218-205 on 15 December, with changes. Senate 71-27 on the House's version, 19 December. Signed by the president at the White House on 4 January 2027, the day the winter transfer window opened.
- **The switch**: `world/sports_act.rs`, `SIGNED`. Every world and save follows the law from that day; the days before it play as they did.

## What it says, and what the game does
| The law | The game |
|---|---|
| One transfer between four-year schools as an undergraduate; each later one sits the next season | Built (`sports_act::sits`, `moved`; read by the portal, starters' pull, your portal screen) |
| Exceptions: a graduate, his head coach left (not a coordinator), his sport was dropped, harassment or assault; junior college moves don't count | Built. Harassment: a player who filed a complaint of abuse against you (`manner::abused_at`). The world keeps no abuse on other staffs and no assault |
| Every four-year school: sec. 112 names no division. Counted from the signing, a clean slate for everyone | Built |
| Five-year window in Division I and II, from enrollment or the school year after his 19th birthday, whichever is first | Already the NCAA's rule from 2026-27 (`eligibility.rs`) |
| $22.5M a year over the House cap, only for players who finished a season at the school. The figure never grows, and the fund ends nine years after the signing | Built for the Power 4, the schools that share the whole cap (`settle`, `Collective::retention`) |
| $5M a year for sports that make no money | Not football's: not built |
| From 1 January 2028 collectives', boosters' and marketing partners' deals count toward the cap | Built (`put_on`) |
| Sec. 110: a head coach or coordinator (offense, defense, special teams) who served at an FBS school at any point of a season can't do a head coach's work for another school that season, whatever his title. Position coaches are free. He doesn't coach his new team's own bowl either. Breaking it: ineligible as a head coach through that season and the next | Built (`coach_held_until`; an interim head coach counts, and the new team's bowl stays its interim's, `Program::sideline`). Nobody breaks it in the game: the job waits for him |
| Buyouts at most the average yearly base salary, for coaches, assistants and general managers. New deals only, both ways, at House settlement schools that took in over $80M the year before | Built (`buyout_cap`) |
| Athletic aid can't be ended, cut or tied to play, an injury or a roster decision; it ends with a transfer or bad standing. Former Division I athletes may come back to finish for ten years | Built but the return (`aid_rule`) |
| Agents: 5% of an endorsement at most, registered, no contract past his eligibility, and none may bring a player offers before he signs with that agent until he has a year in school or may transfer | The fee is built (`kept_income`). College players have no agents of their own in the game |
| Tampering: the associations may enforce contact rules, agents included, and may keep contact with other schools' players to windows of two to five weeks after the sport's last game, and only with players who opt in | Built as far as proof goes (`binds_agents`) |
| At most 20% of a roster from abroad from 1 July 2029, citizens and permanent residents apart | Shown on the Compliance screen. The college world has no players from abroad |

## How the pieces work
- **Leaving.** A man who has used his free move and would sit keeps 0.4 of his lean toward the portal on the day he reads it, 0.1 when the season he'd sit is his last. The rule stands outside the read's levelling, so the men it holds don't push others out. A starter's pull to a better offer keeps its own size for a man who sits (0.15).
- **Landing.** Schools bid 0.35 of what they would for a man who plays at once, and no staff takes one who would sit out his last season. That holds at every four-year school; at a junior college he plays at once.
- **The fund.** Football gets 75% of it, as of the cap. A school puts in 10% of what its department earns, up to the limit, so a $100M department has about $7.5M for football and only the richest reach $16.9M. The limit stays the same every year (`FUND_LIMIT`), and the fund closes with the last money year that begins inside its nine years (`FUND_YEARS`): 2035-36 if the law is signed around New Year. The House cap under it still grows (`ncaa::revenue_cap`), so the law reads the same cap with it off and on.
- **What the fund does.** A school pays the men it has from the fund first, which frees the rest of its money for anyone. So its bids rise too. What it can't do is give recruits and transfers more than the money outside the fund (`newcomer_budget`; at your desk `Budget::for_new`, with the reason when a number doesn't fit).
- **2028.** Everything outside the fund fits football's 75% of the cap. Money over it goes into the fund while that has room, and is lost past it. The richest programs' player money falls: a $54M budget becomes about $34M. The Group of 5 and FCS are far under the cap and keep theirs.
- **The books.** The fund is on the department's revenue sharing line from the first money year that starts under the law.

- **The head coach who must wait.** A search still picks the best man who says yes. If the law holds him, the job is his, both schools have the news, and he coaches his bowl or playoff first. The hiring school's interim coaches its own. A man fired in October waits for the same day. While his team can still get a postseason place, the date is the day after the title game.
- **The buyout cap.** What this corrects: our list said "a year of base pay" for everyone. The text covers new deals only, and only schools over $80M, so mostly the power conferences. Head coaches' base is often under a tenth of their pay today. A new deal would put it all in the base, since only that protects the coach, so the game caps at one year's whole pay (proposed, not confirmed).
- **Scholarships.** The NCAA has guaranteed them at every Division I school since 1 August 2024. The game had it only for the power conferences: fixed, whether the law is signed or not. The law then adds the schools below.
- **The agent's cut.** Without the law he takes 15% of an endorsement (reports give 10% to 20%), with it 5%. A junior weighs the difference against the draft. Proposed, not confirmed.
- **Tampering.** Word that an agent called proves nothing today, since the NCAA can't ask him. Under the law it counts half, as a booster's (proposed, not confirmed).
- **Where you see it.** An inbox line on the day it is signed, and its rules first on the Compliance screen's rules tab.

## Still open
1. The windows after 2027. The NCAA's Division I board moved January 2027's close from the 13th to 8 February, two weeks after the title game, for that school year only (28 December 2026). The law says contact with other schools' players may be held to two to five weeks after the sport's last game. The game keeps two weeks after the title game every year (`anchors::january_window`; proposed, not confirmed).
2. Who uses the extra weeks. No longer window has been played yet. The game keeps nearly every entrant in the first ten days, before the new term (`january_rush`; proposed, not confirmed). A man passed by a January newcomer doesn't go in again before the close.
3. The benchmarks for graduation and academic progress a school must meet to use the fund: the NCAA and the conferences haven't set them, so the game gives every school the fund.
4. The House settlement runs out in 2035. The cap and the fund then end unless Congress approves them within 30 days of the notice (sec. 115). The game keeps the cap.
5. How the College Sports Commission will count third-party deals in 2028, and which ones.
6. The first half-year of the fund. The law opens it at signing for the money year in play; the game pays players on 1 July, so it first pays in July 2027. The January portal and keep offers already read it.
7. Whether "base salary" in new deals will grow to the whole pay, as the game reads it, or the schools hold it small.

## What reading the text changed (2026-12-25)
- **Coaches.** Reports said anyone on an FBS staff. The text holds only the head coach and the coordinators, so a position coach may become another school's head coach at once.
- **Transfers.** Reports spoke of Division I. The text covers every four-year school, so a man who used his free move sits in Division II, III and the NAIA too.
- **The fund.** It stands at $22.5M and ends after nine years. The game had it growing with the cap for good.
- **Confirmed.** The transfer part starts the day it is signed: only the count of third-party deals waits for 1 January 2028 (sec. 123). An exception comes on top of the free move (sec. 112). Buyouts stop at the average yearly base salary, both ways, on new deals (sec. 114).
