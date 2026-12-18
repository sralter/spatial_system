# Lesson 006c walkthrough — Proving selective scans are exact and do less work

Created: 2026-12-18T22:53:42Z
Last updated: 2026-12-18T22:53:42Z

The human approved the 006c plan, waived their attempt and delegated it to the agent
on 2026-12-18. This companion teaches how the evidence was designed and what it
shows. It does not establish human understanding or acceptance; 006c review and
Sprint 006 acceptance are pending.

Source context: `feature/006-selective-copc` at `c13b2ac` (accepted 006b) plus the
uncommitted 006c diff. Verification vintage: 2026-12-18, macOS ARM64, Cargo
1.100.1, DataFusion 56.0.0, copc-rs 0.5.0. The concise record is the
[006c retrospective](006c_pruning_verification_and_handoff.md#lesson-006c-retrospective-phase-3--review).
The code under test is explained in the [006b walkthrough](006b_walkthrough.md).

## 1. What 006c has to prove, and what it doesn't

An optimization makes two separate claims, and each needs its own evidence:

1. **Same answer.** Selective mode returns exactly the rows a full scan returns,
   including duplicates, and those rows equal answers derived without the code.
2. **Less work.** On at least one real query, fewer candidates are decoded.

006c adds no production code. It strengthens the evidence for both claims and
names what remains unknown: timing, memory and real data are Sprint 007's
questions.

Agreement between Selective and FullScan alone wouldn't be enough: both modes use
copc-rs's decoder, so one decoder bug could make both wrong in the same way. Two
independent checks break that tie:
- The expected rows are derived **by hand** from the recipe.
- A **different decoder** (las 0.11 + laz 0.13) reads the whole file, and its rows
  must equal the recipe.

## 2. Comparing rows as a multiset

A query result has no promised order, and the fixture deliberately contains a
duplicate (a1 and a2 are the same point). So results are compared as a
**multiset**: a set that counts repeats. `labels_for` does this by matching each
returned row to an unused recipe point:

```rust
let index = unused
    .iter()
    .position(|(_, point, point_class)| point == xyz && point_class == class)?;
labels.push(unused.remove(index).0);
```

Each recipe point can be used once, so a row read twice would find no unused match
and return `None`, and so would a foreign row. A lost row shows up as a missing
label. The sorted label list is then compared with the hand-derived list. Exact
`f64` equality is safe here because every coordinate is a multiple of 0.25, which
binary floating point represents exactly.

## 3. Using node sizes to read the plan

The fixture's root node holds 4 points, and its three level-1 nodes hold 3, 1 and 2.
Every combination gives a different sum:

| Kept level-1 nodes | Planned decodes |
|---|---|
| none | 4 |
| (1,0,0) | 5 |
| (1,1,1) | 6 |
| (0,0,0) | 7 |
| (0,0,0) + (1,0,0) | 8 |
| (0,0,0) + (1,1,1) | 9 |
| all three | 10 |

So one number, `planned_points`, tells exactly which nodes copc-rs kept. This trick
turns an internal decision we can't call directly (copc-rs's private
`bounds_intersect`) into something a test can observe.

## 4. Six touching faces without a new fixture

The safety rule says a node whose closed cube merely *touches* the query box must
be kept, because a point could sit on the shared face. Fixture v1 has only one such
point, f1 on x = 1008, which covers one face. The plan offered two routes for the
other five: synthetic tests or a reviewed fixture v2.

Instead, the tests use real boxes against the real file. Node (1,1,1) spans
x 1008–1016, y 2008–2016 and z 108–116. For its −z face, the box is:

```text
x 1010–1012, y 2010–2012, z 104–108
```

- It touches (1,1,1) only at z = 108.
- It misses (0,0,0) and (1,0,0): both stop at y = 2008, and the box starts at
  y = 2010.
- A closed test therefore keeps root + (1,1,1) = **6**. An open test would plan 4.

The control box ends at z = 107.75, one scale step short of the face, and plans
**4**. Seeing 6 next to 4 shows the boundary is treated as inside. The same holds
for all six faces.

The limit is worth naming. These five faces have no point on them, so they show the
node is *read*, not that a face point is *returned*. Only f1's case shows the answer
itself is protected.

## 5. Off-grid bounds: false positives on purpose

`x >= 1002.1 AND x <= 1007.9 AND y <= 2005` has one exact match, a3 at x = 1004.
copc-rs converts bounds to raw integers with `round((q − offset) / scale)`:

```text
round((1002.1 − 1000) / 0.25) = round(8.4)  = 8   → native 1002
round((1007.9 − 1000) / 0.25) = round(31.6) = 32  → native 1008
```

The raw box is slightly *wider*, so a1 and a2 (x = 1002) come back as candidates.
DataFusion's residual `x >= 1002.1` removes them. Could rounding ever *narrow* the
box and lose a match? No. A stored point has an integer raw value `r`. If it
satisfies `x >= q`, then `r >= (q − offset) / scale`, and because `r` is an integer,
`r >= ceil(...)`, which is at least `round(...)`. So the rounded lower bound keeps
it. Upper bounds work the same way with `floor`. The test is the observation that
matches this argument.

The same pattern appears with clamped `x >= 1e12`: r2 at x = 1016 is a candidate,
and the residual rejects it.

## 6. Cases with no benefit

Five cases plan all 10 points: `classification = 6`, the `OR`, the strict
comparisons, the box covering the whole file, and a point box at the exact centre,
which touches all eight octants. They're kept to show the method doesn't claim
benefit where there is none, and that unsupported queries fall back to a correct
full scan.

## 7. One matrix, many readers

The 19 cases live in `copc_fixture::QUERIES`, next to the recipe they're derived
from:

```rust
pub struct ExpectedQuery {
    pub name: &'static str,
    pub clause: &'static str,
    pub rows: &'static [&'static str],
    pub selective_plan: u64,
}
```

- `&'static str` is text that lives for the whole program, here a literal compiled
  into the binary. `&'static [&'static str]` is a fixed list of such strings.
- `const fn query(...)` is a constructor the compiler runs at compile time, so the
  array can be a `const`.

The SQL test and the `copc_query_evidence` example both iterate this one array, so
the expectations can't drift apart.

## 8. Reading the evidence table

```sh
# Read-only on an existing fixture; builds the example into target/ (no download).
cargo run --manifest-path rust/spatial-core/Cargo.toml --example copc_query_evidence --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v1/<run>/fixture.copc.laz"
```

The columns are:
- **exact rows:** how many hand-derived rows the case expects.
- **full = hand / selective = hand:** whether each mode's multiset equals them.
- **residual:** whether `FilterExec` is in the Selective plan.
- **candidates:** rows copc-rs returned before the residual.
- **planned:** decodes planned from the hierarchy.
- **bytes:** what the decoder requested from a buffered file reader. This is not
  disk I/O, and the header and hierarchy reads at the start of each scan aren't
  counted.

Note that "candidates" often equals the exact count. copc-rs applies the box to
each point as well as to each node, so most extra points are already filtered
out. That's why the work signal is planned decodes, not candidates.

## 9. What is not established

- Only one synthetic file: 10 points in 4 nodes on one hierarchy page.
- No timing, memory or larger-file results. Fewer decodes here doesn't prove
  faster queries in general.
- Corrupt compressed data that decodes without a read error was not probed.
- The build directory is close to the bundle's 6 GiB growth ceiling (about 5.3 GiB
  used since 006a), so further build-heavy work needs a decision first.
- Passing checks and this walkthrough are not acceptance. 006c review and Sprint 006
  acceptance are pending.
