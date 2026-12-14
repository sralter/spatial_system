# Lesson 005c walkthrough — One fixed query, two point sources

Created: 2026-12-14T21:14:24Z
Last updated: 2026-12-14T21:31:23Z

The human approved completed 005b, approved the 005c assignment and explicitly
waived their implementation attempt on 2026-12-14. This companion explains the
implemented query/demo and its checks. It does not establish human understanding
or acceptance of the completed result by itself. The human subsequently
accepted 005c on 2026-12-14 and approved/delegated
[005d](005d_provider_verification_and_handoff.md).

Source context: implementation began at `deb23e29d45348de227ad32c4e042896b01550ad`
on `feature/005-local-source-sql`, with unrelated coursework edits present. During
work the human made coursework-only commit `eb6200148edb4dcf2617f76c6397ae06d9b3c497`;
the final CLI report uses that HEAD. Engine changes remained this uncommitted
query/example/test/documentation diff. Verification vintage: 2026-12-14, macOS
ARM64, Rust/Cargo 1.98.1, existing DataFusion 56.0.0/Arrow 60.2.0/las 0.11.2.
No dependency or feature changed.

The [005c retrospective](005c_file_query_contract.md#lesson-005c-retrospective-phase-3--review)
contains the concise criterion/command/result/provenance record. This document
explains why the code is shaped this way and how to follow it.

## What this lesson adds

005b supplied a table that DataFusion could scan. Our application query still
accepted only in-memory Arrow batches. 005c adds an explicit local-source entry
with the same inclusive-box/class/count/mean meaning, plus an executable example.
It also brings the common knowledge into one private helper, so a future fix to
parameter order or SQL semantics reaches both filtered query paths.

| File | Responsibility |
|---|---|
| [query.rs](../../../rust/spatial-core/src/query.rs) | Public Bounds3D and query functions; shared private validation and fixed filtered SQL. |
| [query/tests.rs](../../../rust/spatial-core/src/query/tests.rs) | Existing query tests moved from the inline module, plus common result assertions. |
| [query/tests/source.rs](../../../rust/spatial-core/src/query/tests/source.rs) | Four new real file-to-query tests with original synthetic fixture inputs. |
| [examples/file_query.rs](../../../rust/spatial-core/examples/file_query.rs) | Caller-owned runtime, explicit source path, fixed demonstration request and result/error display. |
| [source.rs](../../../rust/spatial-core/src/source.rs) | Existing accepted 005b descriptor, capped eager full load and MemTable delegation; unchanged. |
| [reader.rs](../../../rust/spatial-core/src/reader.rs) | Existing LAS validation/decoding and native metadata; unchanged. |

The unfiltered `query_points`, filtered in-memory public signature, three original
query examples and generator are retained. Existing query tests remain unit tests
under `mod tests`; moving their file does not turn them into separate-crate
integration tests or require publishing private helpers.

## The shared route

```text
trusted synthetic batches + schema          Arc<LocalPointTable>
              |                                    |
query_filtered_points                      query_filtered_source
              |                                    |
shared bounds/schema checks                shared bounds/schema checks
              |                                    |
construct MemTable                         accepted descriptor already exists
              |                                    |
              +------ Arc<dyn TableProvider> -------+
                                 |
                       private query_filtered_table
                                 |
                    register as points in one session
                                 |
                   fixed SQL + seven typed parameters
                                 |
              DataFusion plans/executes the chosen source
                                 |
                   Vec<RecordBatch> result or error
```

The left path still requires finite trusted synthetic Cartesian metre values.
The right path uses the accepted reader and the file's native coordinate frame.
Sharing their numeric request structure does not assert that every file is in
metres or in the same CRS.

The new public function is short because the reader and engine already own the
hard parts:

```rust
pub async fn query_filtered_source(
    source: Arc<LocalPointTable>,
    bounds: Bounds3D,
    classification: u8,
) -> Result<Vec<RecordBatch>> {
    validate_bounds(bounds)?;
    validate_filtered_schema(&source.schema())?;
    query_filtered_table(source, bounds, classification).await
}
```

This is the actual implementation. `Result` carries a successful vector or a
DataFusion error. `?` propagates validation errors immediately. `.await` waits
for the async shared query operation. The caller must supply a runtime; this
library creates neither a runtime nor logging/output configuration.

`Arc<LocalPointTable>` owns a shared handle to the immutable descriptor. Passing
it by value transfers that handle. A caller wanting metadata afterward passes
`Arc::clone(&source)`, keeping its original handle. The clone shares ownership;
it does not copy source point arrays or make a non-thread-safe decoder safe.
See [Rust's Arc documentation](https://doc.rust-lang.org/std/sync/struct.Arc.html)
for that ownership model. The existing provider keeps decoder lifetime entirely
inside its synchronous load before awaiting MemTable; 005c does not alter it.

The private helper accepts `Arc<dyn TableProvider>`. `dyn` lets either concrete
provider supply the same required operations through the TableProvider interface.
Rust coerces the shared concrete handle to that trait-object handle at the call.
This is enough abstraction for the demonstrated two sources. We did not introduce
a source registry, a public generic runner or configurable SQL strings.

## Validation timing is observable behavior

`validate_bounds` rejects NaN/infinity and any axis whose minimum exceeds its
maximum. It allows equal endpoints, so a point-sized box can select duplicate
occurrences. These checks run before registration/planning can ask the provider
to scan. `validate_filtered_schema` retains exactly the four non-null declared
fields: Float64 x/y/z and UInt8 classification, in that order. The old API's
schema error behavior remains covered by its original tests.

The new entry takes an already opened descriptor. Therefore “before scan I/O”
does not mean “before any file access”: `LocalPointTable::open` has already
validated its header and saved metadata. To test the distinction, a new test
opens a valid source, removes that disposable file, then calls the query with
invalid bounds. It still receives Plan, proving validation happened before a
scan tried the missing file. A valid request then reaches the missing source
and fails there.

That ordering keeps input errors separate from successful empty answers. It also
avoids doing an eager load merely to discover a malformed request afterward.
No new source-path query overload is introduced solely to rearrange constructor
I/O; that would change the accepted API and its metadata handoff.

## One authoritative SQL statement and binding order

Both filtered routes reach this fixed SQL in the private helper:

```sql
SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points
WHERE x >= $1 AND x <= $2
  AND y >= $3 AND y <= $4
  AND z >= $5 AND z <= $6
  AND classification = $7;
```

The alias `points` is fixed by library setup. Values are bound through typed
ScalarValue arguments, rather than inserted into SQL text:

| Placeholder | Bound value | Type |
|---|---|---|
| $1 / $2 | X minimum / maximum | Float64 |
| $3 / $4 | Y minimum / maximum | Float64 |
| $5 / $6 | Z minimum / maximum | Float64 |
| $7 | Requested raw class equality value | UInt8 |

The six comparisons are inclusive. Each matching occurrence contributes to COUNT
and AVG, including duplicate coordinates. The schema/validation and binding order
were extracted from the existing helper without changing that knowledge. Existing
asymmetric-axis tests still check that X/Y/Z endpoints do not get swapped.

The query has no GROUP BY, so a successful empty selection yields one aggregate
row: count zero and null mean. Null does not mean zero elevation. DataFusion's
[aggregate reference](https://datafusion.apache.org/user-guide/sql/aggregate_functions.html)
describes count/average behavior; our actual result names/types/nullability and
empty-source assertions verify the selected installed engine integration.

## Work the original fixture independently

The original [004a raw-integer table](../004_local_reader/004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
is the oracle. Here is its decoded form for this worked example:

| Row | X | Y | Z | Class |
|---|---:|---:|---:|---:|
| A | 1000 | -2000 | 100 | 2 |
| B | 1001 | -1999 | 101 | 2 |
| C | 1001 | -1999 | 101 | 2 |
| D | 1002 | -1998 | 102 | 3 |
| E | 1002.25 | -1999 | 101 | 2 |

For X [1000,1002], Y [-2000,-1998], Z [100,102], class 2, A/B/C match. D fails
class equality; E exceeds maximum X. Count is three and Z sum is 302, giving
mean 302/3 = approximately 100.66666666666667. B and C count separately.

Widen X to 1003 and E joins: count four, sum 403, mean 100.75. Keep the main box
and request class 3: D gives one and mean 102. An absent class or disjoint box
gives zero/null. A point-sized box at B selects both B and C, while one at E
selects E exactly. These expectations precede and independently check SQL.

All coordinates here are binary-exact quarters, and the integer sums are exact.
The division by three needs rounding, so only that tiny mean uses the accepted
absolute tolerance 1e-12 in native Z units. Other expected means remain exact.
This tolerance is not a general promise for large survey aggregates.

The test also runs these requests against the explicit decoded rows through the
existing in-memory API, with one batch and two batches. Agreement checks the
integration; the hand arithmetic supplies the independent oracle. A separate
1025-point case crosses the provider's 1024-row reader batch boundary and agrees
with a differently split in-memory input. It checks that batch grouping does not
change counts or means.

The five-row unfiltered answer 5/101 is checked via the existing `query_points`
fixture baseline. The new public source entry remains class-filtered; we did not
add an unfiltered source API merely to make a test table symmetrical.

## Native coordinates and completeness remain explicit

The new function does not transform coordinates. The reader has already applied
LAS scale/offset once, and metadata retains those original values. Tests verify
them and the absence of in-file CRS records after queries. Unknown units stay
unknown. An external fixture recipe's declared synthetic metre frame is different
from evidence stored in a file.

The provider still advertises Unsupported predicate pushdown, so DataFusion keeps
exact residual filtering after a capped full load. Actual 10,001-row input fails
that load even when requesting an absent class. Returning zero/null there would
hide an incomplete scan. Truncation and detected changes likewise propagate as
errors rather than turning a valid prefix into a successful aggregate.

The fixed query returns only count/mean columns, while the caller retains the
source Arc for metadata. This is a deliberate interface responsibility: interpreting
mean Z requires source-frame knowledge; the two result columns alone do not
establish metres, height above ground, or an EPSG code.

## Running and reading the example

The new example accepts exactly one source path. Bounds and class are the fixed
request above. It owns a two-worker Tokio runtime, opens the provider, calls the
library and only then displays a successful result. The output says full scan,
native XYZ and unknown units; it does not guess a CRS from the path.

From the repository root, choose a new unused run name:

```sh
file_query_run=data/raw/synthetic_reader/v1/my-first-file-query
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_reader_fixture --locked --offline --jobs 2 -- "$file_query_run"
cargo run --manifest-path rust/spatial-core/Cargo.toml --example file_query --locked --offline --jobs 2 -- "$file_query_run/fixture.las"
```

These commands compile/write artifacts and explicitly generate an ignored local
fixture. The writer refuses an existing run; opening/querying does not create or
modify a source. Expected output is:

```text
scan=full frame=native_xyz units=unknown crs_records=0 classification=2
point_count=3 mean_z=100.66666666666667
complete result_rows=1
```

The final one counts the single aggregate result row, not matching points. The
library itself prints nothing. The example uses fallible writes to locked stdout;
errors propagate to its main boundary, which prints a diagnostic to stderr and
exits nonzero. Query failure occurs before printing any result/completion.
Missing/truncated paths and missing/extra arguments were exercised that way.
Library zero/null behavior is tested; a separate empty-file CLI formatting run
was not performed.

Actual retained demo commands, raw hash/unchanged comparison, truncated working
copy and safe ignored verification report are recorded in the task retrospective.
The run used a new original synthetic fixture; no retained earlier survey/demo
source was inspected. Retained raw and working stages were not overwritten.

## Verification and stopping point

All 52 library tests pass, including four new source-query tests and the existing
48 tests. Strict scoped Clippy and changed-file rustfmt pass. The three existing
examples retain 4/2, 11/1 and generated 1/71 outputs. A temporary smoke script's
incorrect generator expectation was corrected against the accepted 003d record;
the program output and production code required no change. The task retrospective
preserves that failure and the rerun rather than calling every check first-pass.

The old macOS oversized unwind-table linker warning remains. We did not add
streaming, pruning, remote SQL/client protocols, new dependencies or arbitrary
SQL entry points. The provider's blocking planning I/O, transient/global memory
and source-snapshot limitations remain those accepted in 005a/005b. No performance
or other-platform result is established by these small tests.

For a read-only review, inspect the new public function, then the common helper's
seven bindings, then the fixture-answer and invalid-before-I/O tests. Reading
source does not generate data; the Cargo commands above do compile/write. Human
acceptance of completed 005c and the separate 005d instruction were given on
2026-12-14. The [005d walkthrough](005d_walkthrough.md) records the final checks
and closes the example zero/null formatting gap noted above. Sprint 005 final
result acceptance remains separate from the historical checks in this lesson.
