# Lesson 006b walkthrough — Selective COPC scans with exact residual filtering

Created: 2026-12-18T22:24:20Z
Last updated: 2026-12-18T22:24:20Z

The human approved the 006b plan and delegated its implementation to the agent on
2026-12-18, without a human attempt. This companion explains the code and its
evidence. It does not establish human understanding or acceptance; 006b review is
pending.

Source context: `feature/006-selective-copc` at `8f30670` plus the uncommitted 006b
diff. Verification vintage: 2026-12-18, macOS ARM64, Cargo 1.100.1, DataFusion
56.0.0, copc-rs 0.5.0. The concise evidence record is the
[006b retrospective](006b_conservative_candidate_scan.md#lesson-006b-retrospective-phase-3--review).
The contract it implements is
[accepted 006a](006a_copc_selection_contract.md#assessment-result--accepted-contract-for-006b),
and the reader decision is [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md).

## 1. Before and after

**Before:** `LocalPointTable` read only small uncompressed LAS files. It decoded
every row for every query and left all predicates to DataFusion. A COPC file was
rejected with `NotImplemented`.

**After:** `LocalPointTable::open_copc(path, CopcScanMode::Selective)` accepts the
synthetic COPC fixture. For

```sql
SELECT x, y, z, classification FROM points
WHERE x >= 1000 AND x <= 1005 AND y <= 2005
```

copc-rs decodes 7 of the file's 10 points: the root node and one child. The other
two children can't contain a match, so they are skipped. DataFusion's filter then
returns exactly r1, a1, a2 and a3. The same query in `CopcScanMode::FullScan`
decodes all 10 points and returns the same four rows. Equal answers with less
decoding is the lesson's whole claim. Speed is not claimed; that belongs to
Sprint 007.

## 2. Map of the change

| File | Role |
|---|---|
| [src/copc.rs](../../../rust/spatial-core/src/copc.rs) | New. Recognizes accepted filters, builds the query box, validates the file, runs copc-rs safely, counts work |
| [src/source.rs](../../../rust/spatial-core/src/source.rs) | Provider: `open_copc`, `CopcScanMode`, `supports_filters_pushdown`, `load_copc_batches`, `last_copc_scan` |
| [src/reader.rs](../../../rust/spatial-core/src/reader.rs) | Shares `point_schema()` and the 1 MiB ceiling; LAS behavior unchanged |
| [src/tools/copc_fixture.rs](../../../rust/spatial-core/src/tools/copc_fixture.rs) | Fixture v1 recipe and writer (moved from `examples/common/`), plus test-only `TempFixture` |
| [src/copc/tests.rs](../../../rust/spatial-core/src/copc/tests.rs), [src/source/tests.rs](../../../rust/spatial-core/src/source/tests.rs) | 12 adapter tests and 5 SQL tests |

Control flow for one query, as a sketch (simplified, not literal code):

```text
SQL text
  └─ DataFusion planner: splits AND, normalizes BETWEEN / reversed operands
       └─ supports_filters_pushdown(filters)   → Inexact for x/y/z >= or <=, else Unsupported
       └─ scan(projection, filters, limit)
            └─ load_copc_batches(filters)
                 ├─ check_stamp, copc::inspect (revalidate + single-page guard)
                 ├─ copc::query_bounds(cube, filters)  → Option<Bounds>
                 ├─ copc::scan(file, bounds, sink)      → batches + CopcScanStats
                 └─ check_stamp, store stats
            └─ MemTable scan (projection)
       └─ FilterExec (residual: the *whole* WHERE clause) → aggregate / output
```

The provider decides only which records might matter. The `FilterExec` above it
still evaluates the full predicate, so a candidate that doesn't match (or a class
6 point in a class 2 query) is removed there.

## 3. Reused machinery and where custom code begins

The project reuses:

- **copc-rs 0.5.0**: hierarchy loading, the node intersection test, raw-bound
  conversion and LAZ decoding. 006a read this code and found each part conservative.
- **DataFusion**: SQL parsing, filter normalization, the residual `FilterExec`,
  aggregation and projection through `MemTable`.
- **las 0.11 + laz 0.13**: header and VLR reading for validation, and an
  independent decoder for the tests.

The project's own code is small. There's a filter matcher (about 20 lines), a box
builder, a guard that reads one field per hierarchy entry, a panic wrapper, a byte
counter and batch building. Nothing here traverses the octree. That was a
deliberate choice: a second traversal would duplicate logic and could disagree
with copc-rs.

## 4. Recognizing a filter: `axis_bound`

```rust
pub(crate) fn axis_bound(expr: &Expr) -> Option<AxisBound> {
    let Expr::BinaryExpr(binary) = expr else {
        return None;
    };
    let Expr::Column(column) = binary.left.as_ref() else {
        return None;
    };
    let axis = AXES.iter().position(|name| *name == column.name)?;
    let lower = match binary.op {
        Operator::GtEq => true,
        Operator::LtEq => false,
        _ => return None,
    };
    let Expr::Literal(ScalarValue::Float64(Some(value)), _) = binary.right.as_ref() else {
        return None;
    };
    value.is_finite().then_some(AxisBound {
        axis,
        lower,
        value: *value,
    })
}
```

Rust notes:

- `Expr` is an **enum**: a value that is exactly one of several variants
  (`BinaryExpr`, `Column`, `Literal`, ...). `let PATTERN = value else { ... };`
  (**let-else**) destructures one expected variant and runs the `else` block,
  which must leave the function, for every other shape. It reads as "this must
  look like X, otherwise give up".
- `binary.left` is a `Box<Expr>`, a heap pointer. `.as_ref()` borrows the `Expr`
  inside so it can be matched without moving it.
- `?` on an `Option` returns `None` early. `position` returns `Some(0|1|2)` or
  `None`, so a column that isn't x/y/z ends the function.
- `Some(value)` inside the pattern skips a SQL `NULL` literal
  (`Float64(None)`), which is not a bound.
- `bool::then_some(v)` gives `Some(v)` if true, else `None`.

Why so narrow? 006a's probe showed that by the time filters reach a provider,
DataFusion has already rewritten `BETWEEN`, `1005 >= x` and `NOT (x < 1006)` into
this form. So recognizing one form covers several SQL spellings. NaN is excluded
because Arrow sorts NaN above every number (`x <= NaN` is true for all 10 rows),
while copc-rs would turn it into a raw bound that drops rows. Strict `>`/`<` and
`=` would be safe but were kept out by the accepted contract; their answers stay
correct, just without pruning (see the `x > 1000 AND x < 1005` row in the SQL test).

## 5. From filters to one box: `query_bounds`

Start with the root cube (the whole file's extent). For each recognized bound,
tighten one side: a lower bound raises the minimum (`max` of the old and new
values) and an upper bound lowers the maximum (`min`). Each value is first
**clamped** into the cube.

Why intersection is safe: DataFusion offers each top-level `AND` term as a separate
filter, so every row that satisfies the query satisfies **every** bound. Shrinking
the box to their intersection can't exclude a match. Taking an `OR` that way would
be wrong, which is why `OR` is never recognized.

Why clamping is safe and needed: copc-rs converts bounds to 32-bit raw integers,
and `x >= 1e12` overflows that conversion (006a observed `InvalidInverseTransform`).
No point lies outside the root cube (the containment assumption the fixture writer
checks), so clamping the value to 1016 keeps every possible match.

**Worked example (independently derived).** `x >= 1e12` clamps to the face
x = 1016. Using the fixture's node table (006a §7), the nodes whose closed cubes
touch x = 1016 are the root (4 points), (1,0,0) (1 point) and (1,1,1) (2 points),
so 7 points are planned. The test's first expectation was 4; it failed, the
hand derivation gave 7, and the expectation was corrected. The SQL result is
empty in both modes, as it must be.

Contradictory bounds (`x >= 1010 AND x <= 1002`) give min > max. No special case
is needed: copc-rs returns no rows, and an empty result is correct.

## 6. The single-page guard, and why it runs before copc-rs

006a found by reading the source that `CopcReader::new` seeks child hierarchy
pages at `entry.offset - root_hier_offset`, while the COPC specification uses
absolute offsets. That bug is inferred, not tested. The guard therefore makes sure
copc-rs never follows a page pointer:

1. Read the header and VLRs with **las 0.11**, not copc-rs.
2. From the COPC info VLR, read `root_hier_size` (a `u64` at byte 48).
3. Walk the root page in 32-byte entries, reading only the point count (bytes 28–31):
   - A count of `-1` means "another page lives elsewhere", so the guard returns
     `NotImplemented`.
   - A count below `-1` is invalid and returns `Execution`.
4. Check that the counts add up to the header's declared point count. A file whose
   hierarchy omits points would otherwise return a confident, incomplete answer.

`as_chunks::<32>()` splits a byte slice into fixed-size `[u8; 32]` arrays. The `.0`
takes the whole chunks (the page length was already checked to be a multiple of 32).

The test patches one count in the real fixture's bytes to `-1` and confirms the
`NotImplemented` error. It then patches the count to one less and confirms the
mismatch error.

## 7. Turning panics into errors: `guarded`

```rust
fn guarded<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
    panic::catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|payload| {
        Err(DataFusionError::Execution(format!(
            "COPC reader panicked and was discarded: {}",
            panic_message(payload.as_ref())
        )))
    })
}
```

- `impl FnOnce() -> Result<T>` accepts any closure that can be called once.
  `FnOnce` matters because the closure **moves** the reader into itself.
- A **panic** is Rust's "unrecoverable" path. copc-rs calls `.unwrap()` on read and
  decode errors inside its iterator, so an I/O failure panics instead of returning
  an `Err`. `catch_unwind` stops the unwinding at this boundary and returns
  `Err(payload)`, which we turn into a normal query error.
- `AssertUnwindSafe` tells the compiler we accept that state touched by the closure
  may be half-updated. That's acceptable because the reader lives only inside the
  closure and is dropped, never reused.
- This needs `panic = "unwind"`, which is Cargo's default. The default panic hook
  still prints the message to stderr; that's a known cosmetic limitation.

The test `read_failure_inside_copc_rs_iteration_is_an_error_not_a_partial_success`
wraps the fixture bytes in a reader that fails any read starting inside the point
chunks. The header and hierarchy load fine, the first chunk read fails, copc-rs
panics, and the result is an `Execution` error with zero batches emitted.

## 8. The scan loop, ownership and the sink

Excerpt (the stats construction at the end is omitted):

```rust
guarded(move || {
    let mut reader = CopcReader::new(counting).map_err(external)?;
    let declared_points = reader.header().number_of_points();
    bytes.store(0, Relaxed);
    calls.store(0, Relaxed);
    let bounded = bounds.is_some();
    let selection = bounds.map_or(BoundsSelection::All, BoundsSelection::Within);
    let mut points = reader
        .points(LodSelection::All, selection)
        .map_err(external)?;
    let planned_points = points.size_hint().0 as u64;
    // ... for point in points.by_ref() { check finite; push; flush full batches to sink }
    if points.size_hint().0 != 0 { /* Execution: ended early */ }
    if !bounded && candidate_rows != declared_points { /* Execution: incomplete full scan */ }
    // ...
})
```

- `map_or(default, f)` turns `Option<Bounds>` into a selection: `None` becomes
  `All`, and `Some(b)` becomes `Within(b)`. Enum variants that carry data, like
  `Within`, can be passed as functions.
- `LodSelection::All` means every level of detail. COPC stores points in internal
  nodes too (r1–r4 live in the root), so a leaves-only read would lose matches.
- `points` **mutably borrows** `reader` (its type is `PointIter<'a, R>`, and `'a`
  ties it to the reader). Both must stay in one synchronous function. Holding them
  across an `.await` would tie the borrow to a future that might move between
  threads. The scan therefore finishes completely before `scan()` returns to the
  async code in `source.rs`.
- `points.by_ref()` iterates without consuming `points`, so `size_hint` can be
  checked afterwards. copc-rs's `size_hint` is the exact number of planned points
  not yet decoded. A non-zero value after the loop means decoding stopped early.
- `sink: &mut dyn FnMut(RecordBatch) -> Result<()>` is a callback.
  `load_copc_batches` passes a closure that applies the same row and byte ceilings
  as LAS (`Materialized::push`). Its error (for example `ResourcesExhausted`) stops
  the scan through `?`. One ceiling implementation now serves both formats.

## 9. Counting work honestly

`Counting<R>` wraps the file reader and adds the number of bytes returned by each
`read` call to an `Arc<AtomicU64>`.

- `Arc` is a shared, reference-counted pointer: the wrapper moves into copc-rs, but
  our copy of the `Arc` still reaches the same counter.
- `AtomicU64` can be updated through a shared reference. `Relaxed` ordering is
  enough because one thread reads and writes it.
- The counters are reset after `CopcReader::new`, so they measure only point
  decoding.

What these numbers are and aren't:

- `planned_points`: from hierarchy point counts. It's a plan, not a measurement.
- `requested_bytes`: what the decoder asked for. The `BufReader<File>` beneath can
  read larger blocks, and the operating system has its own cache, so this is
  **not disk I/O**.
- Not counted: each scan first re-reads the header and hierarchy (las 0.11, then
  copc-rs) to revalidate the file.

`last_copc_scan()` exposes the last completed scan's numbers through a `Mutex`.
It's a diagnostic: two concurrent scans would overwrite each other.

## 10. The provider: `Inexact`, purity and LIMIT

```rust
if selective && copc::axis_bound(filter).is_some() {
    TableProviderFilterPushDown::Inexact
} else {
    TableProviderFilterPushDown::Unsupported
}
```

- **Inexact** means "I may use this to read less, but I may return extras; keep
  your filter". DataFusion then keeps the `FilterExec`, and
  `copc_inexact_filters_keep_the_residual_filter_exec` checks it in the real plan.
  **Exact** would let DataFusion drop the filter. That's never returned, because
  candidate boxes contain non-matching points by design.
- The function is **pure**: same input, same answer, no side effects. 006a saw
  DataFusion call it twice per query, and the test calls it twice to check.
- `CopcScanMode::FullScan` reports every filter `Unsupported` and always reads
  everything. It's the reference used to compare answers.
- `LIMIT` is ignored by the scan. `LIMIT 1` limits *output* rows, but the provider
  can't know which raw rows survive the residual. The test with
  `... AND z <= 104 LIMIT 1` still finds f1.

## 11. Fixture in tests

Tests can't rely on the Git-ignored `data/` run, so `TempFixture::new()` writes a
fresh fixture v1 for each test. The directory name combines the process id and an
atomic counter, and `write_fixture` refuses existing directories. If a name is
taken, the next number is tried, so parallel tests never collide. That avoids the
timestamp-collision problem recorded for an older test helper in the backlog.
`Drop` removes the files when the test ends.

Rows and node membership are reproducible, but byte offsets differ between runs.
So tests assert planned counts (7, 8, 4) and "fewer bytes than the full scan",
never exact byte totals.

## 12. Worked results (fixture v1)

The labels are hand-derived from the recipe, and the plans come from the node table
in 006a §7. The full scan always plans 10.

| WHERE | Exact rows | Selective plan |
|---|---|---|
| `x >= 1000 AND x <= 1005 AND y <= 2005` | r1, a1, a2, a3 | 7 (root + (0,0,0)) |
| `x BETWEEN 1006 AND 1008 AND y <= 2004 AND z <= 104` | f1 (on the shared face) | 8 (root + (0,0,0) + (1,0,0)) |
| `x >= 1005 AND x <= 1007 AND y >= 2010` | none | 4 (root only) |
| `1005 >= x AND x >= 1000 AND y <= 2005 AND classification = 2` | r1, a1, a2 (a3 is class 6) | 7 |
| `classification = 6` | r4, a3 | 10 (no bound) |
| `x <= 1001 OR x >= 1015` | r1, r2 | 10 (OR unsupported) |
| `x > 1000 AND x < 1005` | a1, a2, a3 | 10 (strict comparisons unsupported) |
| `x >= 1e12` | none | 7 (clamped face) |

COUNT/AVG on the first query returns 4 and 101.75, from (100 + 102 + 102 + 103) / 4.

## 13. Running it yourself

These commands are safe to run from `rust/spatial-core` and need no download.
Each one builds into the existing `target/`.

```sh
cargo test --lib --offline --locked --jobs 2 copc   # COPC adapter and SQL tests
cargo test --lib --offline --locked --jobs 2        # whole library (69 tests)
```

Optional exercise: in `src/copc.rs`, change `Operator::GtEq => true` to also accept
`Operator::Gt`. Predict which test fails and why the answer would still be correct.
Then revert the change.

## 14. What is not established

- Only fixture v1 is verified: single-page, at most 1 MiB, format 6. Real or
  multi-page COPC files are outside the envelope.
- Corrupt compressed bytes that decode without an I/O error were not probed.
- File stamps detect changes but don't prove an atomic snapshot (as in 005).
- There are no speed, memory or remote-source claims.
- Passing checks and this walkthrough are not human acceptance. 006b review is
  pending, and 006c (equivalence matrix and handoff) is not started.
