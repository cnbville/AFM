# Why we are changing player development

[Decision log](../gen-2-decisions.md) · [Development trials](development.md) · [Phase 1](phase-one.md)

**A rare tool should change a coach's decision without answering the rest of the scouting report.** Two different systems can defeat that goal. The generator can make an exceptional tool predict almost every other skill. The career model can make a coach's work mostly a way of arriving at a destination chosen at birth. Test them separately.

## Names and historical baseline

- **Original** means the actual AFM model on the revision named by the trial. Most later local experiments used [9b23a51d](https://github.com/cnbville/AFM/tree/9b23a51d8c45a668bb6d436209513cef084ce9f7). The building team's later review included [cbd4dcf7](https://github.com/cnbville/AFM/tree/cbd4dcf713dcb15947f1aad8b7ade674bf383ec6). Neither name means current main. Recheck the target revision before changing code.
- **Gen 1** was an early open-skill experiment with broad staff effects. **Gen 2** is the research direction connecting genuine assignments, player choices, coaching and time. Several rules have carried that name. A frozen skill, a flat points control and a player on a Gen 2 plan are three different comparisons. None reconstructs an Original career.
- **A, C and M** refer to particular experimental populations. A was Original in the removal study. C opened skills but retained several personal and annual drivers. M changed entry preparation and learning, including the response of mental skills. Results from M cannot be attributed solely to removing ceilings. The earlier linked field test began from M graduation states. The later all-position test used AFM's existing synthetic college generator.
- The [historical development notes](../../development-model.md), [attribute design](../attributes.md), [progression](../progression.md) and [everyday development](../progression-everyday.md) span different versions. Older documents refer to 67 visible attributes. The later comparison counts 68, including LowerBody. Use named attributes and verify their classification on the revision under test. The age and level-relative display scale is a separate concern from internal values and teaching costs.

## How rare is the project?

The [original arm study](../../../Codex%20Researches/QB/Armstrength.md) used two simulated worlds. It found 389 of 1,152 locally elite senior arms below “good” medium accuracy among 27,521 senior QBs. Of those 389, 358 had no stars. Four years of focused practice added 3.13 points of medium accuracy on average in that early comparison. These were local grades and an earlier model.

A separate two-world check found only 70 arms at an absolute 60 or higher among 1,971,533 rostered high-school players, including 40 seniors. Of those 40, just three missed the good medium mark. Across another 48 synthetic classes, 431 of 143,646 graduating QBs reached 60 arm strength. Of the same 431, **11 in Original, 41 in C and 122 in M** fell outside the top accuracy quarter. In M, 34 were below the median and eight in the bottom quarter. Those tests use different definitions, populations and thresholds. None estimates a real-world high-school rate.

### The same question beyond QB

In two simulated senior snapshots, take the best 1% at that position on the named tool. Then remove the physical ratings, powers and named companion from the grade and rank the remaining skills. The last column asks how much the physical outlier still predicts. “Good” used the midpoint between typical starter and elite on that class scale.

| Tool and companion | Tool outliers | Below good in companion | Top tenth in remaining skills |
|---|---:|---:|---:|
| QB arm / medium accuracy | 275 | 43 | 87% |
| RB speed / vision | 411 | 217 | 62% |
| WR speed / routes | 722 | 363 | 58% |
| WR height / contested catches | 722 | 567 | 22% |
| TE upper strength / run blocking | 224 | 49 | 95% |
| OT upper strength / protection | 585 | 117 | 94% |
| OT arm length / protection | 585 | 471 | 17% |
| IOL lower strength / run blocking | 482 | 56 | 93% |
| EDGE acceleration / finesse | 478 | 206 | 49% |
| DT upper strength / shedding | 346 | 25 | 93% |
| LB speed / recognition | 408 | 201 | 49% |
| CB speed / man coverage | 494 | 195 | 61% |
| S speed / zone coverage | 304 | 111 | 58% |
| K power / long accuracy | 87 | 29 | 54% |
| P power / placement | 73 | 11 | 88% |

The historical intake lacked a comparable natural LS group. Specialist tests with an explicitly generated long snapper answer a different question. A weak link between arm length and technique can coexist with a strong link between strength and the rest of the grade. Shared talent, position selection, starting preparation and later opportunity all matter. Breaking one pairwise correlation cannot settle this. Preserve the existing speed and body work while investigating preparation.

## What the earlier sequence taught us

| Historical study | Finding or correction carried forward |
|---|---|
| Scouting 1–4 | Predictability began at creation and strengthened during school. The strongest arms at graduation were not necessarily the strongest at entry. Power opened throws, while placement still mattered. Public judgments could depend on private future ability. |
| Before 5 | AFM picked an overall potential target before position in the reference generator. Opening only the final growth operation leaves inherited correlations and information channels. |
| 5A–5C | A player can look worse after losing protection or his best target with lasting ability unchanged. Role opportunities vary by position. Some apparently improved generator results disappeared when opposition was replayed. Keep temporary form and context separate. |
| 5D–5E | Open development moved individual players, but population quality and overlap with rare bodies changed. The larger tests used 24 classes of 50,000 prospects for the position comparison and 48 classes for the QB check. |
| 5F–5G | Among 12,207 two-year reserves, 12,192 improved relative to staying after moving to a strong vacancy, yet only 994 caught their own early-opportunity path. The near-automatic benefit is a warning. A limited role can be valuable even when the general rating falls. |
| 5H–5I | The line showed specialization. A 128-case repeated vertical test found +0.011 later yards per live play, interval −0.017 to +0.040. That experiment fixed the amount of growth. It could not prove an uncapped volume rule safe. |
| 5J | The early starter won 0 of 144 QB comparisons in Gen 1 and 144 of 144 in Gen 2. WR moved from 0 to 138. A broad starter bonus and the reserve selection distorted inference. Retire the bonus and track actual work. |
| 5K–5N | Observation showed routes, protection decisions, coverage and timing that the box score misses. Featured targets changed immediate production. Lasting skill transfer needed a separate test. See [play evidence](plays.md). |

## What changed after two rounds of review

**Correction 1 — The 75.4% claim mixed body and football skill.** At fixed Original thresholds the M comparison produced 11,064 technical, 11,672 mental and 9,163 overall standouts against 12,149 in each Original comparison. The overall count included the body. The separate combined football-skill count was 12,107 versus 12,149. Fewer outstanding skill profiles coincided with top-tenth physical tools. These counts describe the distributions at graduation. They say nothing about which individuals survived, who was drafted or which rate is desirable.

**Correction 2 — A lesson budget must add up across an entire position.** Thirty flexible points over three years spread over 14 key QB skills yield only 2.14 per skill, against a team estimate near 108 total. Nine WR skills get 3.33 each. The five-skill proposal failed this test. A replacement arithmetic example assumed 2.05 annual units per exercised skill and 4.65 flexible units. Starting at 45, a WR reached 54.36 with ordinary work, 70.04 with one focus and 59.40 in each of three focuses after four years. That calculation assumed full exposure, individual access and no missed work. It established feasibility on paper only.

**Correction 3 — The comeback result depended on the model.** In the main high-school removal comparison, low starters were evaluated against the Original QB median. The final column measures exceptional teachable profiles across positions.

| Treatment | QB crossings | Rate | Exceptional profiles |
|---|---:|---:|---:|
| Original | 362 | 2.82% | 12,149 |
| C reproduced | 872 | 6.79% | 11,095 |
| Common rule, fixed time | 0 | 0.00% | 367 |
| Variable school, attendance and minutes | 48 | 0.37% | 404 |
| Add representative practice | 55 | 0.43% | 506 |
| Double the spread between schools | 324 | 2.52% | 685 |

The mean teachable grade hardly moved, from 27.68 in Original to 27.57 in the representative-practice test. Restoring personal factors alone produced 210 crossings, annual variation alone 367 and both 445. C still differed in other ways. The old 6.79% cannot stand as proof that open development works without lifelong factors.

**Correction 4 — A coach can change who breaks through while the entire class remains too weak.** In a separate trial, continuing an imperfectly diagnosed weakness for two years moved 1,198 QBs over the accuracy mark versus 329 with annual changes. Only 351 cleared the exceptional combined-skill mark across positions versus 10,676 in that comparison's Original sample. Even an optimistic allocation bound was 2,554 under those constraints. Better lesson selection alone cannot repair a shortage of effective work.

**Correction 5 — Skills can move together for a reason.** Holding the size of annual variation constant in a different C test, increasing the shared fraction from 0%, 25%, 50%, 75% to 100% produced 6,448, 7,524, 8,615, 9,818 and 11,153 exceptional profiles. The weak QB crossing rate moved only from 6.07% to 6.53%. A shared random annual bonus is a diagnostic device. Candidates for a football explanation include sustained access to instruction, availability, accepted voluntary work, learning related jobs, continuity and changes of role.

## Constraints for another attempt

1. **Bodies and power, Q01.** The working split protects Speed, Acceleration, Agility, Strength, Balance, Flexibility, Jumping, Stamina and LowerBody plus ArmStrength, KickPower and PuntPower. These can mature, train physically, decline or suffer injury. Preserve height, frame, weight and reach on their existing paths. A technical rep should help use a tool. The split and the power boundary still need a decision.
2. **Starting preparation, Q02.** A proposed age-14 comparison uses 20% shared preparation, 30% related experience and 50% skill-specific variance before bounds. Compare 0% and 40% shared with the group share fixed. Change first exposure separately. Follow selection into positions and playing time. Do not select entry correlations to force a desired NFL total.
3. **People and form, Q04.** Work ethic can matter through accepted work. Change only a removed aptitude or bloom field while holding actual behavior and opportunities fixed. Then allow a real refusal and measure its cost. Motor, Toughness, Competitiveness, Physicality, Composure and Discipline are candidates for slower changes through sustained experience. Test a one-week lesson, a sustained role, a staff change and recovery from a setback. Separate a brief slump from a permanent change.
4. **Staff and history, Q05/Q09.** Earlier numerical teaching inputs and categorical specialties are experimental comparators. Follow the [owner's coach design](../coach-system-guidelines.md). For years with limited game detail, test compact histories of opportunity, availability and coaching continuity. Hide full data from known cohorts, reconstruct them, then move the cutoff a year. Check discontinuities in role supply, body, age and draft chances. Never grant a scout film of a reconstructed event.

[Return to the review queue](../gen-2-decisions.md#review-queue)
