# Clearer player types: effort and work go together a bit more

Cain, 2026-12-26 ("yes"): "Effort and work go together a bit more than today. About 10 of the best 96 receivers would be high in both, instead of 6. Exceptions stay common, so a man who works all week and coasts on Sunday still exists." For new players only.

Read 2026-12-27 on four national classes of 250,000 boys for each row, no world. Every size is proposed, not confirmed.

## What was wrong

- Standard careers: a boy's work ethic was a roll of its own, so it had nothing to do with his Motor. Only growth brought the two a little together.
- Open development: worse. Motor at 14 followed how good he already was, and nothing he did on his own moved it later. The hard workers are the ones who catch up from behind, so among the best men the two pulled apart.

## What changed

- When a boy is made, his work ethic is 0.6 how hard he goes by nature and the rest his own roll (`player.rs`, `WORKS_AS_HE_PLAYS`).
- In an open career his own nature sets more of his Motor at 14 (`roots.rs`, `GOES_HARD`), and the hours he puts in on his own build it (`training/lived.rs`, `week`).
- Nobody who already exists changes, in a standard or an open save. An open career tells its new boys apart by one bit of their past (`Past::works_as_he_plays`).

## What it does

Of the 96 best NFL men at a spot, all spots together. High is 0.7 spreads over the usual man among them, low 0.7 under. "Split" is high in one and low in the other.

| | Together (r) | High in both | Low in both | Split |
| --- | --- | --- | --- | --- |
| Standard, before | -0.04 | 8.5 | 4.7 | 14.0 |
| Standard, now | 0.33 | 8.1 | 11.6 | 6.4 |
| Open, before | -0.32 | 3.0 | 2.5 | 17.0 |
| Open, now | 0.28 | 9.0 | 8.3 | 6.5 |

- By chance alone it is about 6, 6 and 11. The standard "before" row has more in both than that because the best men are picked for both, and more than twice as many split.
- The best FBS men: 9.4, 8.7 and 5.1 in a standard career (6.1, 4.6 and 12.2 before), 7.4, 8.4 and 6.0 in an open one (2.6, 1.8 and 18 before).
- At 14 the two go together at 0.31 in both. Every spot's work ethic stays at 10 with a spread of 3.5, and its Motor in an open career within 0.3 points of where it was, its spread within 0.7.

## What stays

| Overall | Standard, before | Now | Open, before | Now |
| --- | --- | --- | --- | --- |
| FBS men of 18 | 48.76 | 48.78 | 48.82 | 48.77 |
| FBS men of 22 | 58.20 | 58.19 | 57.51 | 57.41 |
| NFL men of 22 | 69.82 | 69.75 | 69.21 | 69.34 |
| NFL men of 25 | 72.24 | 72.16 | 70.84 | 70.75 |

- Four drafts' picks by stars, open: 4, 101, 467, 373 and 83 with no, two, three, four and five stars (7, 92, 441, 403 and 85 before).
- Motor of the men who make the NFL rises by 2 points in a standard career (58.0 to 60.2) and 3 in an open one (57.2 to 60.0): the hard workers are the ones who get there, and now they bring their Motor along. At the FBS it goes from 43.8 to 45.1 in a standard career and from 45.9 to 43.1 in an open one, so the two kinds stand closer together than they did.

## What was tried and dropped

- Only the tie at birth in an open career: still -0.21 at the NFL, and -0.24 with the two almost the same thing at birth.
- A stronger pull of his nature at 14 (2.9 points a spread): the same at the top, but Motor's spread at 14 grew by a fifth, which the test caught.
- Setting Motor at 14 mostly by nature with no hours: enough at the NFL only when high school boys were at 0.6 to 0.7, far too tight.

Held by `tests/work_and_effort.rs`, `roots/tests.rs` and `training/lived/tests.rs`.
