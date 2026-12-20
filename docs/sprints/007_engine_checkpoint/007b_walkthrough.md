# Lesson 007b walkthrough — Building a bigger fixture whose answers you can trust

Created: 2026-12-19T19:56:05Z
Last updated: 2026-12-19T19:56:05Z

On 2026-12-19 the human waived their attempt and delegated 007b. This companion
explains the code and evidence. It doesn't establish human understanding or
acceptance; 007b review is pending.

Source context: `feature/007-engine-checkpoint` at `1c53875` plus the uncommitted
007b diff. Verification vintage: 2026-12-19, macOS ARM64, Cargo 1.100.1,
DataFusion 56.0.0, copc-rs 0.5.0, las 0.11.2. The concise record is the
[007b retrospective](007b_copc_fixture_v2.md#lesson-007b-retrospective-phase-3--review).

## 1. Before and after

- **Before:** the only COPC file was fixture v1, with 10 points in 4 nodes.
  Selective mode could skip at most 6 of 10 decodes, and any timing would be noise.
- **After:** fixture v2 has 10,000 points in 73 nodes on one hierarchy page. Every
  query against it has an expected answer computed without SQL, copc-rs or the file.
  In tests, Selective mode decodes fewer points on every bounded case and returns
  exactly the oracle's rows, count and mean.

## 2. File map and flow

```text
tools/point_cloud.rs           PointCloudGenerator (003d): seeded rows
        │ rows(): class 12 → 1
tools/copc_fixture_v2.rs       recipe constants, CASES, oracle helpers, write_fixture
        │ Recipe + two callbacks
tools/copc_fixture.rs          write_recipe: write → read back → verify → check nodes
                               → layout.txt → rename .partial to final name
examples/write_copc_fixture_v2.rs   one retained run + the oracle's answers
tools/copc_fixture_v2/tests.rs      5 tests, including SQL in both modes
```

## 3. Sharing the writer: callbacks

v1's `write_fixture` already did the careful steps:
- create a **new** directory, failing if it exists;
- write `fixture.copc.laz.partial`;
- read it back and check each node's rows lie inside its cube;
- write `layout.txt`;
- **only then** rename the file to its final name.

A crash or failed check leaves a `.partial` file, never a file that looks
finished.

v2 needs exactly those steps with different checks, so they became one function:

```rust
pub(crate) fn write_recipe(
    directory: &Path,
    recipe: &Recipe<'_>,
    verify: &dyn Fn(&Path, &[Row]) -> Result<()>,
    describe: &dyn Fn(&[Row]) -> Result<String>,
) -> Result<(PathBuf, String)>
```

Rust details worth knowing:
- `&dyn Fn(&Path, &[Row]) -> Result<()>` is a *reference to any closure* with that
  shape. `dyn` means the exact closure type is chosen at run time. One
  `write_recipe` can therefore take v1's label check or v2's multiset check without
  generics.
- `Recipe<'a>` holds borrowed data (`rows: &'a [Row]`). The lifetime `'a` says the
  recipe can't outlive the rows it points to. `Recipe<'_>` in a signature means
  "some lifetime; let the compiler infer it".
- `pub(crate)` makes `write_recipe` usable anywhere in `spatial-core` but invisible
  to outside users, so it isn't a public API we must keep stable.

v2's `verify` closure captures `rows` from its surrounding function and runs three
independent checks before publishing:

```rust
&|partial, decoded| {
    if !same_multiset(decoded, &rows) { ... }                        // copc-rs read-back
    if !same_multiset(&independent_decode(partial)?, &rows) { ... }  // las 0.11
    LocalPointTable::open_copc(partial, CopcScanMode::Selective)?;   // engine accepts it
    Ok(())
}
```

The `?` after `independent_decode(partial)` returns early with the error if
decoding fails, and the error propagates out of `write_recipe`. v1's output is
unchanged, apart from a new `source=` field on its first layout line.

## 4. The recipe and the class-12 mapping

`rows()` drains the generator in batches of 1,024 and copies each row into a
`([f64; 3], u8)` tuple. The `match` maps one value:

```rust
let class = match classes.value(index) {
    UNWRITABLE_CLASS => REPLACEMENT_CLASS, // 12 → 1
    class => class,                        // any other value: keep it
};
```

The second arm's `class` is a *binding pattern*: it matches anything and names it.

**Why it's needed, and the real-world implication.** The las crate (0.9 and 0.11)
returns `Err(OverlapClassification)` for class 12. When **reading**, it quietly
turns raw 12 into class 1 plus an `is_overlap` flag. In LAS 1.4 formats 6–10, the
only ones the engine accepts, code 12 is reserved and overlap is a separate bit,
so conforming files are unaffected. The real risk is a non-conforming file whose
raw 12 would show up as class 1. The engine also drops the overlap and other flag
bits entirely. Both are now a [backlog item](../backlog.md) to resolve before any
real source. v2's mapping produces exactly what las reports on read, so the
fixture and real-world behaviour agree.

The test `rows_are_repeatable_mapped_and_exact_on_the_quarter_grid` proves that
seed 7 actually produces some class-12 points, so the mapping is exercised. It
also proves nothing else differs from the generator.

## 5. The oracle

```rust
pub struct Case {
    pub name: &'static str,
    pub clause: &'static str,          // the SQL text
    pub matches: fn(&Row) -> bool,     // the same predicate in plain Rust
}
```

`fn(&Row) -> bool` is a **function pointer**. In the `const CASES` array, each
`matches: |row| inside(row, 100.0, 500.0)` is a closure that captures nothing, and
Rust lets such closures coerce to plain function pointers, even in a `const`.

**Multiset comparison.** v1 matched rows to labels one by one, which is fine for
10 rows but would take about 100 million comparisons for 10,000. `same_multiset`
sorts both lists and compares them pairwise, so the cost is O(n log n). Sorting
needs a total order, but `f64` has none, because `NaN` isn't comparable. So
`row_order` uses `f64::total_cmp`, which defines one: x, then y, then z, then
class. Equal lists after sorting means the same multiset, with duplicates counted.

**Exact means.** `count_and_mean_z` relies on the argument in
[007a §3](007a_measurement_contract.md#3-correctness-repetitions-order-and-limits):
every partial sum is an exact quarter-integer below 2²⁶, so summation order can't
change the bits. The test checks that claim directly. It reverses the rows, and
re-sorts every case's rows, then requires identical results.

## 6. What the retained run shows

Retained run: `data/raw/synthetic_copc/v2/20261219T195342Z-007b-93d9f5b2/`
(`fixture.copc.laz` 74,310 bytes, `layout.txt` 10,746 bytes).

| Level | Nodes | Points |
|---|---|---|
| 0 (root) | 1 | 250 |
| 1 | 8 | 2,000 |
| 2 | 64 | 7,750 |

This is exactly the 007a estimate. The root cube's centre is (−0.125, −0.25, 0)
with half-size 1023.875: copc-rs centres the cube on the data's bounds.

The oracle's answers, printed by `write_copc_fixture_v2`:

| Case | Rows | Mean z |
|---|---|---|
| `v2-small` | 88 | 284.2216 |
| `v2-octant` | 1,144 | 501.1053 |
| `v2-slab` | 1,274 | −12.3956 |
| `v2-whole` | 10,000 | −1.932775 |
| `v2-class` | 4,991 | 10.6236 |

**Reproducibility.** A second write into a throwaway directory gave identical
rows, node membership and layout lines except chunk byte offsets, so the file
bytes differ. As 006a noted for v1, copc-rs writes chunks in `HashMap` order. The
contract identifies a source by its manifest hash, so 007c hashes the retained run
rather than assuming any rerun matches it byte for byte.

## 7. The double-decode fix

The human asked that the planning trap from 007a §2 be fixed. Two examples built
a physical plan to inspect it, then called `frame.collect()`, which plans again
and, with COPC, decodes again. Both now run the plan they built:

```rust
let task_ctx = Arc::new(frame.task_ctx());           // before `frame` is moved
let plan = frame.create_physical_plan().await?;     // consumes `frame`
let batches = collect(plan, task_ctx).await?;        // datafusion::physical_plan::collect
```

In `probe_filter_pushdown`, `scan_filters` now shows one scan per query. `offered`
still lists the filters twice, because DataFusion asks
`supports_filters_pushdown` more than once during planning. That's expected, and
it's why that method must stay pure.

The **root cause** remains: the provider decodes during planning, so any caller
that plans twice pays twice. Moving decode into execution is part of the
existing "Engine compatibility and execution readiness" backlog item. It would
also change ADR 0004's phase boundaries.

## 8. A compiler lesson from this work

The first build failed with this error:

```text
error[E0599]: no method named `is_null` found for reference `&PrimitiveArray<Float64Type>`
help: trait `Array` which provides `is_null` is implemented but not in scope
```

`is_null` is defined on the `Array` **trait**, not on the array type itself. In
Rust, a trait's methods are callable only when the trait is imported, so the fix
was `use datafusion::arrow::array::Array;`. This keeps method names from different
traits from colliding silently.

## 9. COPC hierarchy pages, the human's question

A COPC file's index, the **hierarchy**, lists nodes as 32-byte entries: key, file
offset, byte size and point count. Entries are grouped into **pages**. A huge
file can split its hierarchy so a reader loads only the top page first. An entry
with point count −1 isn't a point chunk; it points to another page.

- `open_copc` rejects any child page. This is a deliberate guard from 006b.
- Reading copc-rs 0.5.0's `reader.rs` shows why. It follows a child page by
  seeking the **file** to `entry.offset − root_hier_offset`. That is an offset
  relative to the hierarchy data, used against the whole file, so it looks wrong.
  It hasn't been tested.
- The copc-rs writer always writes a single page, so neither fixture can exercise
  the bug.

Real COPC files of meaningful size can have several pages. So supporting them is
a prerequisite for real data, but not for 007's synthetic files under 1 MiB. The
[backlog entry](../backlog.md) sets the trigger and route:
1. check newer copc-rs releases;
2. hand-build a multi-page fixture;
3. reproduce the bug;
4. fix it upstream, or fork under ADR 0003.

## 10. What is not established

- Per-case Selective planned decodes on the retained run aren't recorded here.
  The tests assert only that they're fewer. 007c's sweep records them.
- No timing or memory. No release build. No `libc`.
- The build directory grew to 3.2 GiB from empty, leaving about 2.8 GiB of the
  6 GiB ceiling for 007c's release build. That may not be enough. See the
  retrospective.
- Passing checks and this walkthrough are not acceptance.
