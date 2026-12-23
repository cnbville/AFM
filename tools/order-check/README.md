# The order check

Finds decimals added up in a random order, and ties a random order settles, before they can make one seed build two worlds.

**Why.** A `HashMap` or `HashSet` walks in a new order on every run. Decimals added in another order can differ in the last bit, and that bit can decide between two equal men. In December 2026 it gave a recruiting area to one man in some runs and to the other in the rest, and seed 11 built two worlds (PR #1356). The same-seed test fails only when such a tie happens to flip (2 of its last 30 runs). This check reads the code instead, so it finds the sum every time. A tie needs no sum: when two equal men come out of a map, the best of them, a sort by their score or the first match takes whoever came first in that run.

**Run it.** `python3 tools/order-check/run.py` (every crate, tests left out, as CI's `order` job does: add `--workspace --lib --bins`), `run.py cases` (only the check's own cases, a second), or with cargo's own arguments (`run.py -p afm-tools --bins`). It is a `cargo check`, about 2 to 4 minutes for everything. Any finding fails it.

**Fix a finding.** Keep the map as a `BTreeMap`, or collect and sort by key before adding. For work shared out over threads (rayon), collect the parts and add them in their order. For a tie, end the comparison with something of the item's own: the map's key, its `id`, or the rest of what the list holds of it. If the order truly can't matter, say why on the line above: `// order-ok: <reason>` (without a reason it doesn't count).

## What it follows

`order_check.rs` is a compiler driver: cargo runs it in place of `rustc` for our crates, so it knows the type of every expression.

- **Random orders:** hash maps and sets, channels, directory listings, `par_bridge`, and rayon's `sum`, `fold` and `reduce`.
- **Sums:** `sum`, `product`, `fold`, `reduce`, `+=` and its kin, `x = x + v`, our own types that add decimals (`impl AddAssign`), in loops and closures.
- **Lists:** a `Vec` filled in random order stays random, through names, fields and helpers, until it is sorted.
- **Helpers:** each function has a summary (what order it returns, which arguments it adds up, adds to, sorts or settles a tie in), kept across crates. `mean(&v)` is reported where the random `v` is handed over.
- **Left alone:** whole numbers and short binary fractions (exact in any order), one add a key (`out[k] += v`), the largest or smallest, each item's own sum.

Ties (`ties.rs`), on a walk or list in a hash map's random order:

- **Winners and sorts:** `max_by`, `min_by_key`, `sort_by` and the rest. It works out which parts of an item the comparison reads and passes it when they tell any two apart: the map's key (followed through `map`, `filter`, `push`, tuples, structs and patterns), a field named `id`, or all the item holds. `filter(|k| k.1 == year)` holds that part of the key to one value, so the rest is enough.
- **The first one:** `next`, `find`, `take`, `position`, `zip`, `enumerate` and their kin, and a `return` from the middle of a walk. Finding one item by its key is fine.
- **Winners by hand:** `if s > best { best = s; who = k; }`. What is kept has to be weighed whole, or with something of the item's own, against what was kept before.
- **Two on one key:** `out.insert(state, man)`, `entry(state).or_insert(man)` and `collect` into a map, where two men can share the state.
- **Random numbers** drawn from one source in a random order.

`cases.rs` has a case for each of these. `run.py` checks it first: every line marked `BAD` must be found and no other. Add a case before changing a rule.

## What it can't see

- Whether two items can share what isn't the map's key: a list grouped so that a man is in one group, or a row number that is its own. Those are flagged, and take a `BTreeMap` or an `order-ok`.
- A pick written as `fold` or `reduce` (`|a, b| if a.1 > b.1 { a } else { b }`).
- A field named `id` that isn't the item's own number, and one man listed twice under `people[i].id`.
- A sum behind a `dyn` iterator or a function pointer, or in a closure handed to one of our own functions.
- A list filled through a helper's `&mut Vec` argument.
- Rayon has no case in `cases.rs` (it is another crate). The first run found the two in `results_fit.rs`. Ties in the order threads finish aren't followed.

## The compiler version

The compiler's insides change with every version, so the check is tied to one (`TOOLCHAIN` in `run.py`), installed next to the normal one. If our code starts to need a newer compiler, this job fails with an ordinary compile error: raise `TOOLCHAIN`, run `run.py cases`, and fix what no longer compiles in `order_check.rs`.
