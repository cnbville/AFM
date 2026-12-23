# Conference moves: how it works today

Checked over main 998a942 on 2026-12-23 (thread "Make big leagues invite the right schools"), before it merged.

Who changes FBS conference after 2026, what the networks pay for a school, and what a league with no team left holds. The history before 2026 is the real one (`college_history.csv`). Every size here is proposed, not confirmed; the targets are the real moves of 2005-2025 (`data/real-world/realign_real.json`, from `data/real-world/scripts/realign_real.py`).

## Quick answers

- What is a school worth to the networks? Its pull (0.55 × fans^1.5 + 0.25 × prestige + 0.2 × tradition) times its market, (its homes ÷ 2.5 million)^0.25 (`world/finance/college.rs`, `media_value`).
- Does a school count its whole state? No. Its homes are its state's people times its share of the pull of the Division I schools there that play: Rice brings the part of Texas that watches Rice, Nebraska all of Nebraska (`media_value`). Before 2026-12-23 every school counted its whole state.
- Who picks, the league or the school? The league. Its members read each school, invite the ones that clear their bar, and the school says yes or no (`world/finance/realign.rs`, `realign`, `case`, `yes_chance`).
- What does a league read? The school's TV draw and its last three seasons against who it played, each against the league's average member; whether it played worse than the league's weakest member; its academics; its miles to the three nearest members; its ties; members in its state with more pull (`realign::case`).
- When does a league shop? Always when it is under eight members, 80% of summers after it loses a member, 45% when its deal comes up within two seasons, 8% otherwise (`realign::shop_chance`).
- How many does it take? Up to four when it refills (under eight or a member lost), else two, and never past 18 members for a power league or 14 for the others (`realign::realign`, `POWER_MOST`, `OTHER_MOST`).
- Does a school ever say no? Yes. A power school never steps down; a school from below says yes to a power league 95% of the time; any other move needs more pay after the exit fee, or (inside the Group of 5) a league much nearer home for about the same money (`realign::yes_chance`).
- Can an FCS school be invited? Only by a league under eight members, which fills from below; its results read at 0.6 of an FBS season's (`realign::form`, `FCS_FORM`).
- Does a league of dropped programs still draw schools? No. A dropped program keeps its last conference (Wichita State's 1985 Missouri Valley, Pacific's Big West), but only schools that play count as members; a league with none holds no deal (`college::football_members`, `open_deals`, `run_deals`).
- Is Notre Dame ever invited? No: it stays independent (`realign::realign`).
- What does the brand page (L7) read? The same case: its target is the next level's league that reads you best, and "would vote you in" is that league's bar (`legacy/college.rs`, `target_conf`, `brand_vs`).
- What happens to an older file's deals? Their price per unit of pull is refit once on load on today's values, so what each league is paid today doesn't move (`college::reprice_deals`, `Deal::by_share`).

## A school's worth to the networks

- Pull: 0.55 × fans^1.5 + 0.25 × prestige + 0.2 × tradition (`college::pull`).
- Market: (people in its state, millions, 2020 Census × its pull ÷ the pull of every FBS and FCS school in the state that plays this season ÷ 2.5)^0.25 (`media_value`, `state_people`, `HOMES_TYPICAL`). The 2.5 is only a scale: deals are priced per unit of value, so it cancels out of every price.
- A deal pays `k` × the members' mean value × 1.035 a year from 2026; `k` is fit when the world opens its deals (each league's 2026 payout ÷ its mean value), and a deal sold again after it runs out pays `k` × its members' mean value then (`open_deals`, `run_deals`).
- `media_worth` is a school's own value at its league's `k`; below FBS, the league's payout shared by value among the members that play (`college::media_worth`).

## The league's read (`realign::case`)

Against the members it will have next season (those staying and those announced to join, `realign::roster`):

- 0.6 × its draw (its value ÷ the members' mean) + 0.4 × its form (its last three seasons' `season_share` ÷ the members' mean). 1 is an average member.
- −0.15 when its form is under the league's weakest member's (`UNDER_THE_LOWEST`).
- −0.5 × (the members' mean academics − its own, when lower) × the members' mean academics (`ACADEMICS`; AAU 1, R1 0.75, R2 0.5, other 0.25).
- −0.25 × (its mean miles to the three nearest members − 500) ÷ 1,000, from 0 to 1 (`MAP`, `MAP_FREE`, `MAP_SPAN`; campus places from `geo::campus`).
- +0.04 for each member (up to three) it has a listed rivalry with (`calendar::data::RIVALRIES`) or has shared a league with, in the world's seasons or its real past (`shared_league`).
- −0.04 for each member in its state with more value (`TURF`).
- The bar: 0.95, + 0.05 for each member past 14; 0.55 for a league under eight (`BAR`, `CROWDED`, `BAR_REBUILD`).

What it does not read: a school's budget, facilities or basketball, a reduced media share for a newcomer, or a vote member by member.

## The summer's moves (`realign::realign`)

- From 2027, each July with the money year (`college::money_year`). Leagues shop in order of their members' mean value, the richest first, each on its own draw.
- A shopping league reads every FBS school that fields a team (and the FCS when it is under eight), skips its own members, Notre Dame, schools already moving and a power school for a league below the power leagues, ranks those that clear the bar, and invites down the list up to its room. Each school is asked once a summer.
- The school's answer (`yes_chance`): 0 for a power school to a league below; 0.95 from below to a power league; else 0.4 to 0.8 when 0.85 × the new pay − its pay − a fifth of its exit fee (2 × its pay from a power league, 0.8 × otherwise) is above 0; else 0.4 for a Group of 5 school when the new league's members are 30% nearer and the pay within 10%.
- A move is announced that summer and takes effect on 1 July of the next season (`college::announce`, `switch`). An FCS school that moves up is FBS from that day.

## Where the knobs are

- `world/finance/realign.rs`: `DRAW_WEIGHT`, `FORM_WEIGHT`, `UNDER_THE_LOWEST`, `ACADEMICS`, `MAP`, `MAP_FREE`, `MAP_SPAN`, `TIE`, `TURF`, `BAR`, `CROWDED`, `BAR_REBUILD`, `POWER_MOST`, `OTHER_MOST`, `SHOP_REBUILD`, `SHOP_LOST`, `SHOP_DEAL`, `SHOP_IDLE`, `FCS_FORM`.
- `world/finance/college.rs`: `HOMES_TYPICAL`, `DEAL_ENDS`, `state_people`.
- The measure: `cargo run --release -p afm-tools --bin realign_check -- [seed] [history_years] [future_years] [scale]` (`AFM_LOAD` reads a world, `AFM_SAVE` writes it, `AFM_READS=1` prints each league's six best reads).

## Related pages

- [college-postseason.md](college-postseason.md): conference champions, title games and the playoff.
- [program-bar.md](program-bar.md): what a program's people expect.
- [new-teams.md](new-teams.md): colleges starting football.
