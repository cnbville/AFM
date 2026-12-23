# The 24-team College Football Playoff (from the 2027 season)

Research 2026-12-10, Cain asked. Research only: every pick below is **proposed, not confirmed**.

**Built 2026-12-10** (the 24-team playoff lane) with Cain's two answers below: how it works now is in `docs/reference/how-it-works/college-postseason.md`. Not yet measured on a world played into 2028 (it waits on Cain's cost yes).

Sources: [CFP release, 2026-11-09](https://collegefootballplayoff.com/news/2026/11/9/24-team-expansion) (seen through search only), [ESPN FAQ, Heather Dinich, 2026-11-09](https://www.espn.com/college-football/story/_/id/50433738/cfp-playoff-24-team-format-faq) (read in full), [NCAA.com, 2026-11-10](https://www.ncaa.com/news/football/article/2026-11-10/college-football-playoff-expand-24-teams-2027-28-season), [NCAA.com bracket explainer](https://www.ncaa.com/news/football/article/2026-11-11/everything-know-about-24-team-college-football-playoff-bracket), [FBSchedules on the scheduling standards](https://fbschedules.com/college-football-playoff-sets-scheduling-standards-for-24-team-era/), [Front Office Sports on the Group of 6](https://frontofficesports.com/article/cfp-expansion-raises-big-questions-for-group-of-6-conferences/), [WDSU](https://www.wdsu.com/article/college-football-playoff-expands-24-teams/74377137). collegefootballplayoff.com and fbschedules.com don't resolve from thread containers; ESPN does.

## 1. What real life is now

**The decision.** The CFP Management Committee (the ten FBS commissioners and Notre Dame's athletic director) approved it unanimously; announced Monday 2026-11-09. It runs from the 2027 season through the contract's end, the 2031-32 season, and stays at 24 for that whole term. ESPN stays sole rights holder (about $345M a year more on average, on top of about $1.3B; it can sublicense six of the twelve new games).

**The field.** 24 teams: the four Power 4 champions (ACC, Big Ten, Big 12, SEC), the highest-ranked Group of 6 champion (American, Conference USA, MAC, Mountain West, Pac-12, Sun Belt) and 19 at-large teams from the committee's final ranking. Straight seeding 1-24 by the ranking (no seed or bye guaranteed to a champion).

**The bracket.**
- Seeds 1-8: a bye, then a home game in round 2.
- Seeds 9-16 host 24-17 on campus in round 1. Seed 1 meets the 16-17 winner, seed 2 the 15-18 winner.
- Round 1 and round 2 on campus (16 home games); quarterfinals and semifinals at the six New Year's bowls; the title game at a bid site (New Orleans, Monday Jan 24, 2028).
- Most games for a team: 17 (12 + four playoff rounds + the final), as now for a conference title game team without a bye.

**The 2027-28 dates.**
- Regular season: Saturday Aug 28 (the old Week 0, now a full week) to Saturday Nov 27 (Thanksgiving weekend). 14 Saturdays, so every team has two open weeks.
- Army-Navy: moved to Saturday Dec 4, 2027 (first Saturday of December) in the old conference title game window. Heisman weekend Dec 3-5.
- Selection Day: "to be announced". ESPN says a service academy picked on Selection Day isn't moved by Army-Navy "the following week", which puts Selection Day on Sunday Nov 28 (inferred, not announced).
- Round 1: Thu-Sat Dec 9-11. Round 2: Thu-Sat Dec 16-18. Quarterfinals: Dec 31 and Jan 1. Semifinals: Thu-Fri Jan 13-14. Title: Mon Jan 24, 2028.

**Conference title games.**
- The SEC, Big Ten, Big 12 and ACC end theirs: the December 2026 games were the last. Each still names a champion from the regular season, by its own tiebreakers, and that champion takes the automatic bid. No league has published how the champion is named; the hard cases (three-way ties, teams that didn't meet) are open.
- The Group of 6 leagues haven't decided (as of early December 2026). The CFP leaves it to each league. Conference USA's commissioner says her schools want one but "timing might not allow"; the Mountain West could drop one of its two open weeks to fit one; if Selection Day is the day after the regular season, a December date is gone.
- Money: the SEC title game was worth about $80M; ESPN gets back about $140M a year from the SEC, Big 12 and ACC games it no longer pays for, Fox about $50M for the Big Ten's. The leagues "didn't lose money" overall. The revenue split isn't public.

**Scheduling standards (from 2027).**
- A Power 4 school plays at least 10 "qualifying" games: league games plus non-league games against Power 4 schools or Notre Dame.
- A Group of 6 school plays at least 10 against FBS schools (Group of 6, Power 4, Notre Dame or another independent).
- The committee gives no weight to a win over a second FCS team in a season. The policy "isn't binding" (Rich Clark); waivers in "extraordinary circumstances".
- Notre Dame loses its 2026 guarantee (in if ranked in the top 12): it gets in only as an at-large team.

**Knock-on effects.**
- Bowls: about 70 non-playoff bowl places stay; the best teams in them go to the playoff, so the bowls get weaker teams ("diluted for sure"). Bowl Season expects leagues to sign only tie-ins they can fill.
- Transfer portal: the January window (10 days from the first business day after Jan 1, so Jan 3-12, 2028) stays; the AFCA set it on its own data. It falls between the quarterfinals and semifinals, as now.
- Coaching carousel: the regular season ends on Thanksgiving weekend for everyone, so firings and hirings are no longer held back a week by title games; more coaches (24 staffs) are still coaching in mid-December, so more hires come while a team is alive.
- Heisman stays a regular-season award (Dec 4 weekend).
- The regular season: the bubble at 17-24 and the bye line at 8 give November its stakes; coaches say nobody rests starters, since the committee ranks the whole résumé.
- Non-league scheduling: more Power 4 against Power 4; Group of 6 leaders fear losing the home-and-home and guarantee games they now get (FOS).

## 2. What AFM does today

| Part | Today | Where |
|---|---|---|
| Format by era | Polls only to 1997, BCS 1998-2013, 4 teams 2014-2023, **12 teams from 2024 forever** | `calendar/anchors.rs`, `cfb_postseason`; `calendar/rules.rs`, `cfp_teams` |
| Expansion | A random "bigger college playoff" change, 25% a year from 2027, to 16 (60%) or 14 teams (topic 11's change 6) | `calendar/rules.rs`, `college_year`, `CHANGE_ODDS.bigger_cfp` |
| SEC-Big Ten breakaway | 2% a year from 2028 | same |
| Conference title games | Every FBS league with one keeps it every year (SEC from 1992, Big Ten 2011 ...) | `calendar/rules.rs`, `conference_rules` (since 2026-12-23 `world/league_rules.rs`) |
| Champion without a game | The best conference win-loss margin, then overall win share, then ranking; one champion only, no head-to-head, no co-champions (history too: Big Ten 2010 has one champion, real had three) | `world/college.rs`, `conference_order`, `regular_season_end` |
| Field | The five best-ranked conference champions, then the best of the rest; 2024 champions' byes, then the top four seeds | `world/college.rs`, `selection_day` |
| Bracket | Pads to a power of two, so 24 would make a 32 bracket with byes for 1-8 and 1 v 16-17 (right); but **both early rounds take the first round's dates** (rounds before the quarterfinals all read `cfp_first_round`) | `world/college.rs`, `selection_day`, `Bracket::new` |
| Dates | Title games the Saturday after rivalry week, selection the next day, Army-Navy the second Saturday of December, first round 12-13 days after selection, semis and title by the 2026 rule (2027 would give Jan 20-21 and Jan 31, real Jan 13-14 and Jan 24) | `calendar/anchors.rs` |
| Four byes written in | The power rating's playoff odds, the legacy résumé ("a seed with a bye" = rank 4 or better) | `world/power.rs`; `world/legacy/college.rs` |
| Notre Dame's 2026 top-12 rule | Not there | `world/college.rs`, `selection_day` |
| Committee | No FCS-win rule | `world/polls.rs`, `committee` |
| Schedules | Non-league mix fitted to real 2021-25 (a Power 4 school 0.83 FCS visitors, 1.23 Power 4 opponents, 1.17 Group of 5 visitors) | `world/schedule.rs` |
| Reads of "made the playoff" | Capital's fever (a playoff run 0.25), the legacy résumé, the staff review's "still contending" (field + 6), recruiting's playoff-team entrants (field) | `world/capital/fever.rs`, `world/legacy/college.rs`, `world/staff.rs`, `world/recruiting.rs` |

So the game doesn't know. A world started today plays 2026 right (12 teams, the last title games) and from 2027 keeps the 12-team format and every title game, with a random chance of 14 or 16 teams.

## 3. Proposal (proposed, not confirmed)

Real life is the default, so these follow it without a question:
- From the 2027 season: 24 teams, the four Power 4 champions and the best-ranked Group of 6 champion automatic, 19 at-large, straight seeding, byes for 1-8, campus games in rounds 1 and 2, quarterfinals and semifinals at the New Year's bowls, the real dates (2027 exact; later years by the same weekday rule).
- The Power 4 title games end after 2026. Each league names its champion by its own published tiebreak order (head-to-head among the tied, then records against common and next-best opponents, then the leagues' metrics), and the tiebreak winner takes the automatic bid.
- Shared titles count as shared, as before title games (the Big Ten 2010 had three co-champions): a co-champion's banner, coach's record and pitch all read it, the automatic bid goes to one. The same fix runs through history's seasons without a title game.
- The random 14/16-team change goes (24 stays after 2032 too, Cain's answer 2). The CFP's term runs through 2031-32, so the breakaway doesn't come before the 2032 season.
- Army-Navy on the first Saturday of December, the Heisman that evening, Selection Day the Sunday after the regular season (inferred; switch when the CFP announces it).
- Notre Dame's 2026 top-12 rule for 2026 only.
- The committee gives no weight to a second FCS win; from 2027, the schedule builder meets the 10-qualifying-game standards, so Power 4 schools buy fewer Group of 6 home games and Group of 6 schools lose that guarantee money (contracts already signed that break it are bought out like real ones).
- Money: Power 4 leagues lose the title game's income and the playoff pot grows by about the same, so their payouts stay about flat; Group of 6 lose guarantee-game money.
- Every read of "a playoff place" reads the seed's band, not a flat berth: a bye (1-8), a home first-round game (9-16), a road first-round game (17-24); the four-bye places read eight (power odds, the legacy résumé). Sizes proposed, not confirmed, measured on a world.
- Bowls keep their list and tie-ins; a bowl that can't fill isn't played, and opt-outs read the weaker stage through the built opt-out logic.
- No change needed: the portal window, the regular season's 14 Saturdays (already Week 0 to Thanksgiving weekend), the early signing period (first Wednesday of December; nothing announced moves it).

The build would be one engine lane (rule book, anchors, field, bracket dates, champions, committee, schedules, money, the reads above), measured on a small world played into 2028 with the bracket, the champions and the money checked against this page.

### Cain's answers (2026-12-10)

1. **Group of 6 title games from 2027: kept, with an opt-out.** Cain: "Let them keep it, with a option to opt out for teams that are in play-off contention. Technically the playoff is a better achievement for them than a weak league championship they often already won recently before." Agreed reading (the details are proposed, not confirmed): each Group of 6 league keeps its game on the last regular-season Saturday (each team gives up one of its two open weeks); a team that qualifies for it while in playoff contention may decline its place, and the next team in the standings plays instead; it decides by what it stands to gain (its playoff place and seed against the title, the automatic bid and a loss's risk), the AI by the same read and you by your own choice; a team that declines doesn't win the league title or its automatic bid.
2. **After the CFP's term: 24 teams stay.** Cain: "Just keep it, assuming this game is still around in 2032 i'll update it." No expansion roll and no world-made deal after 2031-32. The SEC-Big Ten breakaway (topic 11) keeps its roll, from 2032 because of the term (the proposal above).
