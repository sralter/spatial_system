# Spatial Core

Created: 2026-12-03T16:46:50Z
Last updated: 2026-12-03T21:00:56Z

The first Rust/DataFusion integration for Spatial System. The
[Sprint 002 bundle](../../docs/sprints/002_first_datafusion_query/README.md)
records its scope, verification, and human-review status.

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

## Run and verify

From the repository root, after the accepted setup has been installed:

```sh
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --jobs 2
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --locked --jobs 2 -- -D warnings
rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs
```

The example constructs four hand-authored XYZ rows in code:
`(0,0,0)`, `(0,0,0)`, `(1,1,2)`, `(2,2,6)`. Their Z sum is 8 and the expected output is:

```text
point_count=4 mean_z=2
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

Start with the [002b code walkthrough](../../docs/sprints/002_first_datafusion_query/002b_walkthrough.md),
then read the [002c verification walkthrough](../../docs/sprints/002_first_datafusion_query/002c_walkthrough.md).
The task retrospectives record executed commands, environment, revision context,
and results. The documented commands may compile missing/stale artifacts; after
setup is cached, adding Cargo's `--offline` flag prevents network access and makes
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
No datasets, file readers, spatial/classification filters, generic SQL submission,
services, bindings, or performance/scaling claims are part of this integration.
All synthetic data is constructed in memory; no fixture/data files are generated.

The verified development test/example links on this Mac emit a nonfatal
`__eh_frame` compact-unwind size warning. Linking and execution succeed; unwind
performance, optimized deployment size, other platforms, and large-data behavior
remain unverified. Final Sprint 002 human acceptance is recorded in the bundle,
separately from successful commands.
