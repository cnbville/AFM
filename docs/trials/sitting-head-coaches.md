# Why sitting head coaches rarely move: a trace

Thread "Trace why sitting head coaches rarely move", 2026-12-10, on main 6ef54f8. A trace only, no fix. The numbers come from the CL7 world measure's raw files (seed 529, scale 0.03, seasons 2016-2025, the world with the family pull; `docs/trials/cl7-family-moves.md`, PR 942; files in the project folder at `afm/cl7-family-moves/`). Cain agreed to the four proposals on 2026-12-10 ("agree on all 4"); their sizes are proposed, not confirmed.

## The finding

In the world 27% of new FBS head coaches were head coaches before (real 49%, 64 of 131 hires in the 2021-2025 cycles, `data/real-world/coach_moves.json`) and 63% were assistants (real 37%). A head coach in a job says yes to 2.3% of the FBS head jobs offered to him in another state.

## The cause

An FBS head search never asks whether the job is a step up for the man it calls. Its short list is the 15 hottest names on its whole list (`staff::candidate_pool`, `hottest`), and hotness is standing plus the last seasons (`Coach::hiring_buzz`), which the head coaches at the biggest programs lead. So a search calls the trade's best-known head coaches first, nearly all at programs as big as its own or bigger, and they answer no without a roll (`staff::weigh_offer`, a pull of 0.03 or less).

Acceptance is not the problem. When a head coach is offered a job that pulls him, he says yes at the expected rate.

## The numbers

259 FBS head searches called men in jobs in 2016-2025:

| | |
|---|---|
| Calls a search, median | 13 |
| First call to a sitting FBS head coach | 257 of 259 |
| Calls to sitting FBS head coaches | 2,585 of 3,264 (79%) |
| Of those, under the bar | 96% (median pull -0.17) |
| Searches that never called a head coach the job was a step up for | 173 of 259 (67%) |
| Searches that called only sitting FBS head coaches, all 20 no | 42 |
| Calls to FCS head coaches, ten seasons | 32 |

Who said yes when called:

| Called man | Calls | Yes |
|---|---|---|
| Sitting FBS head coach | 2,585 | 1.7% |
| Sitting head coach, pull over the bar | 144 | 42% (expected 43%) |
| FCS head coach | 32 | 53% |
| FBS offensive coordinator | 260 | 26% |
| FBS defensive coordinator | 261 | 23% |

So the men a real search hires (a Group of 5 winner for a Power job, an FCS winner for a Group of 5 job: Cignetti, Sumrall, Chadwell, Klieman's kind) are rarely on the phone. After about ten wasted calls the search reaches the coordinators of the big programs, whose first head job pulls them (+0.12) and who take it. A search that spends all 20 calls on head coaches above it falls to a man out of work or its own coordinator.

Real hires of sitting head coaches are almost all steps up: of the 64 in the real table, about 12 came from FCS and most of the rest from a smaller FBS program; a few were men just fired (Helton, Herman, Napier).

## The same cause elsewhere

Every college search uses the same list and score, and most of their calls fall under the bar too (2016-2025, men in jobs):

| Search | Calls | Under the bar | Yes |
|---|---|---|---|
| FBS position coach | 14,733 | 80% | 12.4% |
| FCS coordinator | 25,594 | 95% | 2.4% |
| FCS position coach | 30,611 | 87% | 6.2% |
| Division III position coach | 41,995 | 99% | 0.3% |

A search that runs out of names fills with a man out of work, a promotion or a young assistant, so this may also feed the world's high coordinator churn (56% a season at FBS, real about 40%) and its many hires after a firing. Not measured. NFL searches were not in the files.

## What it touches

- The coaching carousel at every college level (head, coordinator and position searches).
- Coaching trees and pipelines (who rises from FCS and Group of 5 jobs).
- Program fortunes (a rising Group of 5 coach moves up, his old school hires again).
- Your own seat only through the jobs that open; your offers run on `market`, not this list.

## Proposal (agreed 2026-12-10)

1. A search reads each man's likely interest before it calls him, as athletic directors and search firms do: the job against his own by level, prestige and pay, his seat, his age. A man for whom it is a clear step down is not called, unless his seat is hot or he is out of work.
2. A head job's short list takes its hottest names from the men the job would be a step up for (head coaches at smaller programs and a level down, coordinators, NFL coordinators), not from the hottest men in the trade.
3. The same interest read in every college search (coordinators and position coaches at every division) and in the NFL's.
4. Built after the lane that replaces the offer bar, and measured with `family_check` on seed 529 against real: where FBS head coaches come from (49% head coaches, 37% assistants, 5% NFL), FBS head and coordinator turnover.
