# The order check

Finds decimals added up in a random order, before they can make one seed build two worlds.

**Why.** A `HashMap` or `HashSet` walks in a new order on every run. Decimals added in another order can differ in the last bit, and that bit can decide between two equal men. In December 2026 it gave a recruiting area to one man in some runs and to the other in the rest, and seed 11 built two worlds (PR #1356). The same-seed test fails only when such a tie happens to flip (2 of its last 30 runs). This check reads the code instead, so it finds the sum every time.

**Run it.** `python3 tools/order-check/run.py` (every crate, tests left out, as CI's `order` job does: add `--workspace --lib --bins`), `run.py cases` (only the check's own cases, a second), or with cargo's own arguments (`run.py -p afm-tools --bins`). It is a `cargo check`, about 2 to 4 minutes for everything. Any finding fails it.

**Fix a finding.** Keep the map as a `BTreeMap`, or collect and sort by key before adding. For work shared out over threads (rayon), collect the parts and add them in their order. If the order truly can't matter, say why on the line above: `// order-ok: <reason>` (without a reason it doesn't count).

## What it follows

`order_check.rs` is a compiler driver: cargo runs it in place of `rustc` for our crates, so it knows the type of every expression.

- **Random orders:** hash maps and sets, channels, directory listings, `par_bridge`, and rayon's `sum`, `fold` and `reduce`.
- **Sums:** `sum`, `product`, `fold`, `reduce`, `+=` and its kin, `x = x + v`, our own types that add decimals (`impl AddAssign`), in loops and closures.
- **Lists:** a `Vec` filled in random order stays random, through names, fields and helpers, until it is sorted.
- **Helpers:** each function has a summary (what order it returns, which arguments it adds up, adds to or sorts), kept across crates. `mean(&v)` is reported where the random `v` is handed over.
- **Left alone:** whole numbers and short binary fractions (exact in any order), one add a key (`out[k] += v`), the largest or smallest, each item's own sum.

`cases.rs` has a case for each of these. `run.py` checks it first: every line marked `BAD` must be found and no other. Add a case before changing a rule.

## What it can't see

- Ties broken in a map's order without a sum (`max_by` over a map whose keys can be equal, a sort that leaves equal items as they came). On 2026-12-22 there were 210 such places. The 24 that pick a winner were read in the code. Of the 186 sorts, a script passed those whose last line shows a second key, the other 90 or so were gone through as a list, and only those that looked open were opened. The open ties found were closed; one among the sorts could have been missed, and a new one isn't caught.
- A sum behind a `dyn` iterator or a function pointer, or in a closure handed to one of our own functions.
- A list filled through a helper's `&mut Vec` argument.
- Rayon has no case in `cases.rs` (it is another crate). The first run found the two in `results_fit.rs`.

## The compiler version

The compiler's insides change with every version, so the check is tied to one (`TOOLCHAIN` in `run.py`), installed next to the normal one. If our code starts to need a newer compiler, this job fails with an ordinary compile error: raise `TOOLCHAIN`, run `run.py cases`, and fix what no longer compiles in `order_check.rs`.
