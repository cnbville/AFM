# Gen 2 player development decision log

**24 December 2026 · [Current AFM patch and checks](gen-2/build-day.md#current-afm-patch)**

**Owner priority** — Deliver a usable player development patch by 10:00 Berlin time on 24 December, ahead of the noon build window. Keep research tied to a working change. The new career switch, weekly instruction, injury plan and session history are now in the code on this branch. The engine and game passed a compilation check. The checks below distinguish earlier prototype data from verification of this patch.

**Latest injury test.** [Seven coaching plans](gen-2/first-change/training-time.md) compared 182,784 pairs on 2,176 players. On 512 EDGEs with an eight-week knee restriction, 15 extra minutes of film and 15 extra minutes of lifting raised play recognition by 0.2161 and strength by 0.0213 on average. Nine crossed a whole-number boundary upward on strength and one downward. The plan is a proposed starting choice for a seeded build. Six positions already settle strength at the annual checkpoint.

**Duration study.** [Sixteen schedules across all 14 positions](gen-2/first-change/stretches.md) used 2,176 players. After eight weeks off with a knee restriction, 498 of 512 EDGEs finished stronger with the revised plan. The mean advantage was 0.0158 points. Seven crossed a whole-number boundary. Repeated absences gave no consistent extra reward. Six positions had no strength response under the existing physical calculation.

A coach sees a 16-year-old with an extraordinary physical tool and a serious football weakness. Should he offer a scholarship? What can he do with that player in September? What could he teach over four years, and who loses practice time while he does it? A smaller program that answers well should have a chance. The player can refuse the plan, choose the wrong school, recover late or never make the league.

**The owner chose open development of teachable skills across all 14 positions.** The longer-term test is whether a coach can develop a complete player under that rule. The first Phase 1 trial varied **40 of 137 key position–skill combinations**. For example, every one of 192 offensive tackles gained five points in both blocking ratings. Six other key skills at tackle were held fixed. Calling those 192 players complete would be a measurement error.

**Phase 1B defense and special teams.** The first paired comparison now reaches all 14 positions. On 96 new teams, 277 of 1,344 listed defenders and specialists gained five points in both selected skills under an even split, compared with 270 when alternating. The third corners logged 6,487 man assignments without a recorded jam. Counting solo work improved coverage in a dedicated nickel test. The general exam was inconclusive for that role. See [the eight comparisons and the all-position evidence map](gen-2/defense.md).

**Phase 1B offense.** On 96 fresh teams, 236 of 1,056 original starters gained five points in both selected skills when coaching was split equally. Alternating the focus produced 234. This near tie follows from how credit was allocated. A practice rotation moved the third receiver's median jam-and-route opportunities from one to twelve at a measurable cost to the first receiver. See [the six offensive comparisons, depth chart experiment and evidence files](gen-2/offense.md).

**Deferred until the first build** — Across 137 key entries we can identify a task for 62, have only indirect evidence for 14 and still lack a specific observation for 61. The studies varied 52 distinct entries in total across separate trials. The [combined workload comparison](gen-2/phase-one.md) remains useful for tuning and retention. It no longer gates the first implementation. The implementation is opt-in for new careers. Existing saves stay on their original path.

## How to use this record

This page is the shared record for the owner, research and building team. It carries the current decisions and links to the evidence below. A reader can review the reasoning without a chat transcript, private season database or local handoff. The older [AFM decisions log](../decisions.md) records the historical contract, including individual ceilings and a hidden potential estimate. Those describe the baseline under review. Approval to investigate a replacement leaves the shipped contract in force until a build decision explicitly changes it.

| If you need… | Read |
|---|---|
| The latest test evidence, matched player rows, counterexamples and replay checks | [Evidence report](gen-2/first-change/evidence.md) · [Test output](gen-2/first-change/test-output.txt) · [Paired ratings](gen-2/first-change/paired-results.csv) |
| What to build first, how to run it and what to cut if time runs short | [24-hour implementation plan](gen-2/build-day.md) |
| Why this started, the player generator, the important backtracks and both team reviews | [Origins and review history](gen-2/history.md) |
| The competing formulas, opportunity counts, extreme outcomes and the all-position trials | [Development evidence](gen-2/development.md) |
| What a play can teach, Four Verticals, read order, RPOs and engine decisions R1–R9 | [On-field decisions](gen-2/plays.md) |
| Why staff can miss a good player, quiet positions, a 50-TD season, transfers and draft competition | [Scouting through the NFL](gen-2/pathway.md) |
| All-position baseline, missing skills by position, checks and planned tests | [Phase 1 notebook](gen-2/phase-one.md) |
| Shared practice, single-skill tradeoffs, receiver rotation and teammate effects | [Offensive trials](gen-2/offense.md) |
| Nickel coverage, linebacker rotation, kicking and protection, combined coverage across all 14 positions | [Defense and special teams](gen-2/defense.md) |
| A disagreement, proposed change, evidence request or new decision | [Review queue](#review-queue) and [change record](#change-record) |

## What has been decided

A decision here describes the football direction. Numbers in research tables are observations or test inputs. A recommendation becomes a decision when the owner accepts it. The team can challenge any assumption and report a contrary result against its ID.

| ID | Owner direction | Consequence for tests |
|---|---|---|
| D01 | Remove personal ceilings on teachable football and mental skills at every position. | Compare identical opportunities after changing only obsolete future information. A hidden lifetime learning rate, preassigned breakout age, fixed rank or secret NFL flag would recreate the problem. A common scale and increasing cost at the top remain possible. |
| D02 | Protect physical identity, particularly the work already done on speed. | Preserve frame, height, reach, physical rarity, maturation, conditioning and strength training. Separate raw power from its technical use. Keep the same physical path when comparing teaching choices. The exact power boundary is open. |
| D03 | Make a raw prospect worth investigating without giving away his entire profile. | Test exceptional complete athletes and exceptional specialists. Separate rarity among high-school peers from absolute readiness for the next level. Keep both the risk of a bust and a path to recovery. |
| D04 | Let teaching, scheme, actual work, opposition, teammates and the player's own choices change careers. | Measure attendance, availability, ambition, fit, competition and costs to other players. Early playing time, elite facilities or a famous school must each be capable of losing a comparison. Transfers must have consequences. |
| D05 | Spend the time once and recognize the actual work of every participant. | Multiple genuine lessons can share a snap. Include losses, mistakes and useful off-ball work. A call, starting label, target, touchdown or win alone earns no blanket increase. Repeated work should have diminishing returns and crowd out something else. |
| D06 | The call sets the read. Staff can create opportunities deliberately. | Honor personnel, formation, motion, progression, leverage and explicit alerts. The passer may make mistakes. Preserve a correct checkdown, missed shot, late opening, placement error, receiver error and displaced help as different events. Preserve the box score. |
| D07 | Preserve hot stretches, slumps and recovery. | Separate underlying learning from form, injury, fatigue, changing protection and supporting talent. Repeated pressure can affect a healthy player after protection improves. Coordinate with temporary ratings to prevent a second payment or penalty. |
| D08 | Require evidence for scouting, public reputation, recruiting and professional evaluation. | Dynamic stars, private staff opinions and role value can disagree. Maintain high-school information limits and earned film, including tape with zero attempts. Human and CPU evaluators need legitimate sources. A great season can force reconsideration. |
| D09 | Keep the coaching decision meaningful at schools of different resources. | Show what the coach recognizes, teaches or changes and what that costs. A staff with the right specialty can matter more at a smaller school. The owner controls the coach system. No new attribute, perk or effect size is settled here. |
| D10 | Test all positions and start Phase 1 with complete-player development. | Carry QB, RB, WR, TE, OT, IOL, EDGE, DT, LB, CB, S, K, P and LS separately. Report weak results and absent evidence. Retain the ability to isolate one group with unchanged teammates. |
| D11 | Keep one shared decision history in the repository. | Carry reasons, corrections, assumptions, tests and open questions forward here. Keep research, independent review and authorization to build distinct. Use aggregate synthetic evidence. Keep private saves, licensed records and raw conversations out of the log. |
| D12 | Coaches can redirect missed field time into film and strength work on an unaffected part of the body. | An EDGE with a leg injury can study film and train his upper body in the same week. Only completed work counts. Protect recovery and the physical development rules in D02. The time split is a coaching choice. |

## Where the project stands

| Phase | Question | Current position | Evidence needed to move on |
|---|---|---|---|
| 1 · Complete players | Can a real workload develop several skills together while leaving specialists and weaknesses? | Phase 1A covered all positions. Phase 1B tested one pair at every position in two cohorts. The combined workload, missing observations and upper tail remain open. | Whole profiles, different routes to improvement, retention, finite time, new cohorts and football results by job. |
| 2 · Career choices | Can the same prospect plausibly succeed or fail in different environments? | Earlier pilots exposed biases. A full comparison is pending. | Matched early starter, taught reserve, limited role, late starter, good and poor fit, transfer and stay. Track decisions and opportunity costs. |
| 3 · Connected world | Can the game discover, teach, recruit and employ these players fairly? | Separate recruiting, film and draft audits have results. Integration is open. | Mature classes from age 14 to retirement, observed information at each date, realistic vacancies, non-draftees, undrafted signings, roster survival and meaningful work. |
| 4 · Build and transition | Which behavior is worth shipping and how do existing careers survive? | [Opt-in career implementation under verification](gen-2/build-day.md#current-afm-patch). Production rollout remains open. | Owner choices, compatibility plan, implementation review, realism and cost comparisons, rollback and replay checks. |

The first build runs alongside Phase 1. The phases track outstanding questions through release. The older numbered scouting studies and 5A–5N were historical experiments. Their numbers do not indicate completion of this roadmap. There is no validated percentage complete.

## Review queue

| ID | Question still open | Research recommendation and what could change it |
|---|---|---|
| Q01 | Which capacities can teaching change? | Compare 56 open skills with nine physical attributes and three powers protected against alternatives. Reject a boundary that lets repetition create raw physical power or freezes legitimate technique. |
| Q02 | How does a 14-year-old arrive? | Separate preparation and prior experience from future learning. Test correlated skill groups, first exposure and age without an overall destination. Reject an intake that removes either raw projects or complete standouts. |
| Q03 | How does broad development coexist with focused teaching? | The [offensive trial](gen-2/offense.md) isolated shared work. The [nickel test](gen-2/defense.md) restored solo work for one role. Extend this to all positions, then test coached film, feedback after mistakes and continuity. Compare with equal minutes, competition and staff availability. No free gains for unobserved work. |
| Q04 | How should behavior, effort and form change? | Compare slow development of six behavioral skills with other treatments. Isolate voluntary work, refusals, recovery, injuries and temporary effects. No settled ±2 or ±3 adjustment. |
| Q05 | How should staff quality and school choice enter? | Reconcile with [coach guidelines](coach-system-guidelines.md), [recruiting decisions](coach-system-decisions.md) and [talent evaluation](coach-system-talent-evaluation-decisions.md). Diagnose, observe and teach before deciding how the game represents a coach. Legacy numerical tests are historical controls only. |
| Q06 | How much does the match engine need to change? | Compare narrow assignment and read corrections with the present physical simulation. Resolve [R1–R9](gen-2/plays.md) before permanent learning depends on them. |
| Q07 | What rates of exceptional players, busts, late risers and draft outcomes are believable? | Use fixed and contemporary standards, player stories and entire cohorts. Existing AFM distributions are diagnostic references. No owner-approved quotas, automatic grade boosts or guaranteed paths. |
| Q08 | Which decisions can consume each observation? | Trace information from first discovery through the draft. Test both human and CPU paths after changing hidden information alone, then change legitimate evidence alone. |
| Q09 | What happens to historical players, existing careers, old replays and performance? | Compare approaches on real save sizes and full weeks. Scope, migration, rollout, player-facing information and the implementation order all need explicit decisions. |

## Change record

| Date | Entry | Effect |
|---|---|---|
| 10–18 Oct 2026 | Historical AFM decisions introduced hidden potential, attribute ceilings, breakout adjustments and an expanded attribute set. | Retain Original as the reference for comparison. |
| 2–17 Dec 2026 | Owner-led coach design and talent evaluation established separate responsibilities for coaching background, school fit and recognition. | Defer representation to the linked owner records. |
| By 23 Dec 2026 | Attribute and progression studies, engineering review and two written challenges. | Pursue open football development. Withdraw the fixed five-skill budget, automatic starter reward and claims that prior trials proved a complete pipeline. See [history](gen-2/history.md). |
| 23 Dec 2026 | Play-reward trials and receiver diagnosis. | Specialization has evidence. The read order can deprive a player of a job. Increasing rewards alone does little for a missing opportunity. |
| 23 Dec 2026 | All-position comparison, separate recruiting and draft research. | Add package-specific opportunities, specialist work, fixed teammates and position-specific scouting checks. Keep the linebacker correction visible. |
| 23 Dec 2026 | Owner requested Phase 1 and this shared record. First balanced versus concentrated trial completed. | Build the missing evidence for whole players before selecting a formula. This is a research finding. |
| 23 Dec 2026 | Q03 · Finding · [Phase 1B offense](gen-2/offense.md). The owner requested offense first. | Compare shared and individual learning within the same schedule. Moving practice opportunities changed who developed. No bonus or growth formula approved. |
| 23 Dec 2026 | Q03 · Finding · [Phase 1B defense and specialists](gen-2/defense.md). | Preserve the opportunity to learn from solo work. A pair requirement excluded every nickel corner from his man assignments. The practice swaps moved work among players. The cost and size of any learning benefit remain open. |
| 23 Dec 2026 | Owner priority · D01, D10 and D11 · Use the next 24-hour window to build. | Stop broad exploration. A further Phase 1 comparison is no prerequisite for a first implementation. |
| 23 Dec 2026 | Proposal and finding · Q01, Q03 and Q09 · [Build plan and starter](gen-2/build-day.md). | Ten isolated Rust tests passed, including 14 pairs and all 68 attributes. The proposed price could underdevelop players with few recorded tasks. Check the actual weekly gain, missed work, CPU parity and save replay in the engine before making a rollout decision. |
| 23 Dec 2026 | Q03 and Q09 · Finding · [Scheduled work and replay](gen-2/build-day.md#what-is-ready-to-run). | The same September practice moved route running from 55 to 55.0540 alone or 55.0270 when shared with release. Both former ceilings produced the same gain. One generated player per position gained only in the assigned task. A player plus a weekly marker reloaded without paying twice. Integrate the actual drill evidence and test complete world saves next. |
| 23 Dec 2026 | Q03 and Q04 · Finding · [Field and film attendance](gen-2/build-day.md#field-and-film-attendance). | Using the first priority's minutes for both caused a backup corner to lose completed film work in the injury example. The module now checks each priority separately. Swapping the order gave identical results in all five scenarios. A missed session leaves its share unused. D12 below resolves the open reassignment question. |
| 23 Dec 2026 | D12 · Owner decision · [Injury and training time](gen-2/build-day.md#reassigning-practice-time-during-injury). | Allow the coach to split missed field time across additional film and training an unaffected area. This supersedes the assumption that all missed time has to stay unused. Without a change of plan it still earns nothing. |
| 23 Dec 2026 | D02, D05, D12 · Finding · [Paired EDGE tests](gen-2/first-change/engine_week.rs). | One generated player, two restrictions and 128 matched keys per restriction. Five extra film minutes and ten lifting minutes increased only play recognition and the selected strength rating in these tests. The split, permissions and effect sizes remain provisional. |
| 23 Dec 2026 | D12 · Finding · [64 players, two injury scenarios](gen-2/first-change/evidence.md). | The revised plan beat the control on strength for 54 of 64 players with the knee restriction and 57 of the same 64 with the shoulder restriction. Both comparisons had losses. The earlier 128 draws for one player remain useful for checking repeatability. They cannot establish a universal benefit. |
| 23 Dec 2026 | Owner request · [Show evidence with test results](#reporting-test-results). | Include measured differences, exceptions, denominators, raw evidence and limits when reporting completed tests. |
| 24 Dec 2026 | D12 · Finding · [Duration, recurrence and return to practice](gen-2/first-change/stretches.md). | The owner requested multiple stretches. Two restrictions and 16 patterns produced 69,632 paired results on 2,176 players. At the February endpoint, the mean upper strength advantage for 512 EDGEs was +0.0144 for eight weeks, +0.0142 for two four-week stretches and +0.0143 for four two-week stretches. Summer offered zero replacement sessions. Keep calendar limits and the original weekly ledger across every return. |
| 24 Dec 2026 | D02, D12 · Finding and proposal · [Position-specific results](gen-2/first-change/stretches.md#strength-by-position). | All 24,576 strength comparisons tied for QB, WR, CB, S, K and P. Their position weights block this weekly training route. Before offering a physical gain on those plans, check eligibility and make the limitation clear. Test any proposed change to the physical model separately. No new physical rule has been approved. |
| 24 Dec 2026 | D12 · Proposal and finding · [Allocation of released practice time](gen-2/first-change/training-time.md). | The tested starter can spend verified space after recovery on longer lifting without expanding film credit. For 512 EDGEs, 45 lifting minutes versus 15 with the same film tripled added load and bought another 0.0126 upper strength points over eight weeks. Start the demo with a 15 + 15 option when it fits. This is provisional. |
| 24 Dec 2026 | D02, D12 · Finding · [Annual strength settlement](gen-2/first-change/training-time.md#where-the-weekly-calculation-stops). | Of 768 QB, WR, CB, S, K and P players in the neutral-year check, 762 changed upper strength at opening and 765 changed lower strength. Neither rating changed between opening and closing. A weekly alternative must account for the original annual payment. |
| 24 Dec 2026 | D12, Q09 · Finding · [Reload and recurrence](gen-2/first-change/training-time.md#how-the-comparison-works). | One generated EDGE resumed the rush drill between two four-week absences. Ten reloads matched uninterrupted play. Ten duplicate and four stale payments were rejected. Full career persistence is still pending. |
| 24 Dec 2026 | D01, D02, D05, D10, D12 · [Implementation checkpoint](gen-2/build-day.md#current-afm-patch). | The owner requested a usable patch by 10:00 Berlin time. A new career can choose attended assignments and reassign missed field work. The proposed 15-minute increments fit the in-game week after treatment. The test target covers two sites and six injury patterns. Results from the earlier prototype remain separate. |

### Reporting test results

Show the owner the comparison alongside the test count. Give the starting values, control and changed outcomes, the number of distinct players and repeated draws, and the size of the difference. Include a counterexample or a failed check when one exists. Link the actual output, source and reproducible inputs. Name any assumptions and state which game paths remain untested. Keep the summary short enough to read in chat.

### How to add a response

Use one dated entry per question. Link the affected ID and any supporting commit or test. Record who made the judgment, which player group it affects, the strongest objection, the comparison that could settle it, the denominator and what remains uncertain. Mark the entry **owner decision**, **finding**, **proposal**, **disputed**, **superseded** or **implemented**. For a replacement, name the older entry and explain why it changed. Keep the old result with its original population and assumptions. For implementation, link the merged change and verification separately. An unanswered proposal stays open.

An example entry would read “Q03 · Finding · 23 Dec 2026. All 96 first tight ends developed their routes by at least five points. None did so in pass protection. Check assignment, help and actual contact before increasing the reward. See Phase 1A.”
