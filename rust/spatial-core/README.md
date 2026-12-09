# Spatial Core

Created: 2026-12-03T16:46:50Z
Last updated: 2026-12-09T17:18:01Z

The first Rust/DataFusion integration for Spatial System. The
[Sprint 002 bundle](../../docs/sprints/002_first_datafusion_query/README.md)
records the unfiltered baseline. [Sprint 003](../../docs/sprints/003_exact_filtering/README.md)
adds inclusive spatial/classification filtering. 003b is human-accepted; 003c
verification passes and final Sprint 003 acceptance is pending.

## Query contract

`spatial_core::query::query_points(schema, batches)` registers trusted in-memory
Arrow batches as `points` and executes this fixed query:

```sql
SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points;
```

Supply non-null Float64 `x`, `y`, and `z` columns with finite synthetic Cartesian
coordinates in metres. This is a narrow caller contract, not validation of arbitrary
external schemas or data. There is no geographic CRS or transformation.

The async helper requires a caller-owned Tokio runtime. It returns native Arrow
batches with one aggregate row: non-null Int64 `point_count` and nullable Float64
`mean_z`. An empty batch vector with the declared schema returns count zero and
null mean. Duplicates count separately. Errors propagate; they are not converted
to empty answers. The library does not print or configure a runtime or logger.

## Filtered query contract

`spatial_core::query::query_filtered_points(schema, batches, bounds, classification)`
accepts `Bounds3D { min: [xmin, ymin, zmin], max: [xmax, ymax, zmax] }` and one
`u8` synthetic class code. The box includes all six faces; equal endpoints are
valid. All endpoints must be finite and each minimum <= maximum. Invalid bounds
return a DataFusion Plan error, even with no input batches.

Declare exactly `x`, `y`, `z` as non-null Float64 fields followed by
`classification` as non-null UInt8. Missing/extra fields, wrong names/order/types
and nullable fields are rejected before table construction, including with no
batches. Metadata contents are unconstrained; MemTable checks batch compatibility.
Actual row values are trusted finite/non-null caller inputs, not sanitized data.
Coordinates are synthetic Cartesian metres without a geographic CRS; class codes
are equality labels, with no LAS interpretation or reserved values.

The helper binds six Float64 endpoints and one UInt8 class to a fixed SQL
predicate. It returns the same count/mean schema as the unfiltered helper;
duplicates count separately. No input or no matches yields one row with count zero
and null mean. Library errors propagate without printing or creating a runtime.
See [003a](../../docs/sprints/003_exact_filtering/003a_contract_and_fixture.md)
for the accepted contract and independent boundary fixture.

## Run and verify

From the repository root, after the accepted setup has been installed:

```sh
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example filtered_query --locked --offline --jobs 2
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --example filtered_query --locked --offline --jobs 2 -- -D warnings
rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs rust/spatial-core/examples/filtered_query.rs
```

`first_query` constructs four hand-authored XYZ rows in code:
`(0,0,0)`, `(0,0,0)`, `(1,1,2)`, `(2,2,6)`. Their Z sum is 8 and the expected output is:

```text
point_count=4 mean_z=2
```

`filtered_query` constructs the accepted 18-row fixture in memory, with bounds
`[0,2]` on each axis and class 2. Eleven selected rows have Z sum 11:

```text
point_count=11 mean_z=1
```

Tests also cover a schema-preserving empty table both with no batches and with one
typed zero-row batch, uneven batch splitting, and a batch whose Z type disagrees
with the declared table schema. Selected values and
their mean are exactly representable; these tests do not claim general exact
floating-point arithmetic.

### Verification coverage and reading path

| Query test | Independently expected behavior |
|---|---|
| `preserves_duplicates_in_aggregate` | Four rows, including a duplicate: count 4, mean 2. |
| `empty_table_has_zero_count_and_null_mean` | Declared schema, no batches: one result row, count 0, null mean. |
| `empty_batch_has_zero_count_and_null_mean` | Same schema, one batch with zero rows: the same empty aggregate. |
| `aggregate_is_independent_of_batch_boundaries` | The four rows split 1+3 still yield count 4, mean 2. |
| `mismatched_batch_schema_is_an_error` | Int64 Z batch against declared Float64 Z schema returns an error. |

The shared assertions inspect result field names/types/nullability and exactly one
aggregate row. The original `add` scaffold test also remains, giving six library
tests in the 002c handoff. This is not a coverage percentage or exhaustive SQL test.

Nine filtered-query tests add the combined/per-row boundary fixture, asymmetric
axes, degenerate bounds, alternate classes (including codes 0 and 255), valid
emptiness, all invalid bound positions, strict declared fields, unconstrained
metadata and mismatched batches. See the
[003b retrospective](../../docs/sprints/003_exact_filtering/003b_filtered_query.md#lesson-003b-retrospective-phase-3--review)
for the criterion-to-check map and actual execution evidence. A listed test is
not itself evidence that it ran.

Start with the [002b code walkthrough](../../docs/sprints/002_first_datafusion_query/002b_walkthrough.md),
then read the [002c verification walkthrough](../../docs/sprints/002_first_datafusion_query/002c_walkthrough.md).
Continue with the [003b walkthrough](../../docs/sprints/003_exact_filtering/003b_walkthrough.md)
and [003c evidence walkthrough](../../docs/sprints/003_exact_filtering/003c_walkthrough.md).
The task retrospectives record executed commands, environment, revision context,
and results. The documented commands may compile missing/stale artifacts; after
setup is cached, the shown `--offline` flag prevents network access and makes
missing cached dependencies an explicit failure.

Use explicit targets: historical learning binaries under `src/bin/` remain intact
and are outside this workflow. Do not substitute unqualified `cargo test` or
`--all-targets` for the scoped commands above.

## Dependencies, storage, and limits

Cargo.toml selects DataFusion with default features disabled and SQL enabled;
Arrow types come from its re-export. Tokio is a dev dependency for example/test
entry points. Cargo.lock records the resolved graph. Optional Parquet/compression
features are not requested; this does not remove every transitive data-source crate.

Reuse the existing Cargo registry/cache and this package's `target/` directory.
Development/test profiles omit debug symbols and incremental compilation to reduce
disk use; repeat builds may be slower. Builds use two jobs, while the example/test
runtimes use two workers and query planning requests one target partition.

Start setup with at least 12 GiB free disk space, retaining the agreed cache/build
budgets and stop conditions in [002a](../../docs/sprints/002_first_datafusion_query/002a_contract_and_setup.md).
No datasets, file readers, generic SQL submission,
services, bindings, or performance/scaling claims are part of this integration.
All synthetic data is constructed in memory; no fixture/data files are generated.
The reusable seeded Rust fixture generator is proposed in
[ADR 0002](../../docs/decisions/0002-seeded-point-cloud-fixture-generator.md)
and deferred to a separately assigned task after filtering closeout. Current
hand-authored boundary rows remain independent correctness inputs.

The verified development test/example links on this Mac emit a nonfatal
`__eh_frame` compact-unwind size warning. Linking and execution succeed; unwind
performance, optimized deployment size, other platforms, and large-data behavior
remain unverified. Final Sprint 002 human acceptance is recorded in the bundle,
separately from successful commands.
