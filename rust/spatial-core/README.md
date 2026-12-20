# Spatial Core

Created: 2026-12-03T16:46:50Z
Last updated: 2026-12-19T22:01:50Z

The first Rust/DataFusion integration for Spatial System. The
[Sprint 002 bundle](../../docs/sprints/002_first_datafusion_query/README.md)
records the unfiltered baseline. [Sprint 003](../../docs/sprints/003_exact_filtering/README.md)
adds inclusive spatial/classification filtering and the seeded generator. 003a–003c
and 003d are human-accepted as the completed Sprint 003.
[Sprint 004](../../docs/sprints/004_local_reader/README.md) adds a bounded LAS reader
in human-accepted 004b. 004c adds checked metadata/path behavior and explicit local
examples; final Sprint 004 was human-accepted on 2026-12-11.
[Sprint 005](../../docs/sprints/005_local_source_sql/README.md) now adds the checked
005b local TableProvider, human-accepted on 2026-12-14. 005c adds the checked fixed
file-backed application query, human-accepted on 2026-12-14. 005d now records
the checked full-scan reference; completed 005d/final Sprint 005 were human-accepted
on 2026-12-14.
Pruning is not delivered.

## Local reader contract

`spatial_core::reader::LocalPointReader::open(path)` opens an existing regular
local file read-only. Supported input is at most 1 MiB, uncompressed LAS 1.4 point
format 6 with standard header/30-byte records and no extra bytes or EVLRs.
`schema()` returns non-null Float64 x/y/z and UInt8 classification;
`next_batch(B)` returns owned batches for B in 1..=1024, then stable `None` at
declared EOF. Duplicates/file order and every classification byte are preserved.

`metadata()` retains the source path, raw version/format/count, original scales/
offsets and opaque regular CRS VLRs. Coordinates are already decoded once in
native X/Y/Z order. Units and CRS axis semantics remain unknown; the reader does
not infer metres, reproject, filter or invoke SQL. Keep its source immutable.

Invalid batch sizes return Plan without progress; unsupported sources return
NotImplemented; I/O/decoder errors preserve their causes as External. Invalid
transforms/decoded values return Execution. Any consumption-related error discards
the requested batch and permanently fails the reader; reopen for a new scan.
The interface is synchronous and creates no runtime.

[004b's evidence](../../docs/sprints/004_local_reader/004b_bounded_arrow_reader.md#lesson-004b-retrospective-phase-3--review)
and [walkthrough](../../docs/sprints/004_local_reader/004b_walkthrough.md) record the
original nine reader tests (30 total library tests at 004b), limits and setup
costs. [004c](../../docs/sprints/004_local_reader/004c_reader_verification_and_handoff.md)
adds four metadata/path/support tests and two reading-example tests: 34 library
plus 2 example tests pass. Reader unit tests live in `src/reader/tests.rs`.
A retained ignored local demo now exists with source/working-copy provenance.

### Local fixture demonstration

Choose an unused run directory; the writer refuses existing ones. These commands
build/run the two examples offline and create a small ignored local fixture:

```sh
reader_run_dir=data/raw/synthetic_reader/v1/my-first-run
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_reader_fixture --locked --offline --jobs 2 -- "$reader_run_dir"
cargo run --manifest-path rust/spatial-core/Cargo.toml --example read_points --locked --offline --jobs 2 -- "$reader_run_dir/fixture.las"
```

The writer reports its externally declared synthetic metre frame. The reader
reports native coordinates with unknown in-file units, batch lengths 2/2/1 and
`complete rows=5`. Opening never generates data. Failed scans emit a diagnostic
on stderr, exit nonzero and omit the completion summary. Retain the finalized
source unchanged; choose another run directory for another generation. The writer
uses a `.partial` name until explicit finalization/flush succeeds.

The [004c retrospective](../../docs/sprints/004_local_reader/004c_reader_verification_and_handoff.md#executed-checks-and-provenance)
records the actual run, hash, overwrite refusal and truncated-working-copy result.
For library plus reader-example tests, use the serial test flag to avoid the
[known example temporary-name collision](../../docs/sprints/004_local_reader/004c_reader_verification_and_handoff.md#human-acceptance-and-integration--2026-12-11):

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --example read_points --locked --offline --jobs 2 -- --test-threads=1
```

## Local SQL table provider

`spatial_core::source::LocalPointTable::open(path)` validates an explicitly
immutable tiny source using the reader contract above and retains its schema,
coordinate metadata and file length/mtime. Share it through an `Arc` and register
it with a caller-owned DataFusion SessionContext via `register_table`. The caller
owns the runtime and execution interface. `metadata()` keeps native-coordinate
meaning visible; no CRS or units are invented.

Each polled scan opens a fresh reader and loads all accepted declared rows during
physical planning. It checks at most 10,000 actual rows and 1 MiB summed Arrow
array accounting before retention, then delegates one MemTable partition and its
projection machinery. All filter pushdown is Unsupported; DataFusion applies exact
residuals. Scan limits do not authorize early raw-row truncation. Source/read/cap
errors and detected changes return failure rather than a successful prefix.

This eager reference blocks the planning worker. Its array cap excludes transient
batches, decoder/metadata/container overhead, engine intermediates and concurrent
scans. Length/mtime plus metadata checks detect some changes, not atomic snapshots;
keep the source immutable. It is not production streaming or a hard memory limit.

[005b evidence](../../docs/sprints/005_local_source_sql/005b_full_scan_table_provider.md#lesson-005b-retrospective-phase-3--review)
and [walkthrough](../../docs/sprints/005_local_source_sql/005b_walkthrough.md) record
the original 48-test checkpoint, including 14 provider tests for SQL composition,
projection/empty/repeat/error/budget behavior. No public arbitrary-SQL service,
Postgres/Flight SQL endpoint or new dependency was added. The fixed native-source
query entry/example is now delivered by 005c below.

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

## Fixed file-backed query

`query::query_filtered_source(Arc<LocalPointTable>, Bounds3D, classification)`
returns the same point_count/mean_z Arrow schema as the in-memory filtered query.
It shares finite/ordered bounds validation, four-field schema validation and one
fixed SQL statement/seven typed bindings with `query_filtered_points`. Existing
public signatures and synthetic-metre contracts are retained. Query unit tests
now live in `src/query/tests.rs`, with new file-path cases in
`src/query/tests/source.rs`; all 52 library tests pass.

For a local source, bounds and mean Z are in that source's **native frame/units**.
Inspect `source.metadata()` using a retained Arc; unknown units/CRS stay unknown.
No reprojection, class normalization or repeated scale/offset decoding occurs.
Invalid bounds fail before scan I/O, although constructing the provider already
validates the header. Source/decode/change/ceiling errors propagate, rather than
becoming an empty or partial aggregate. A valid zero-point source or empty
selection yields one row with count 0 and null mean. Every source scan remains
an eager, capped full scan; 005c adds neither pruning nor production streaming.

To run the explicit-path demo on a newly generated original fixture, choose an
unused run name (the writer refuses an existing run):

```sh
file_query_run=data/raw/synthetic_reader/v1/my-first-file-query
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_reader_fixture --locked --offline --jobs 2 -- "$file_query_run"
cargo run --manifest-path rust/spatial-core/Cargo.toml --example file_query --locked --offline --jobs 2 -- "$file_query_run/fixture.las"
```

These commands compile/write build artifacts and create the ignored 525-byte
fixture. The query does not modify it. The demo has fixed bounds X [1000,1002],
Y [-2000,-1998], Z [100,102] and class 2; only the source path is configurable.
The original recipe independently declares a synthetic metre frame, whereas the
file contains no CRS/units declaration. Expected output:

```text
scan=full frame=native_xyz units=unknown crs_records=0 classification=2
point_count=3 mean_z=100.66666666666667
complete result_rows=1
```

`result_rows=1` counts the aggregate row, not selected points. Failed queries/invalid
arguments exit nonzero, emit diagnostics on stderr and omit completion/results.
[005c evidence](../../docs/sprints/005_local_source_sql/005c_file_query_contract.md#lesson-005c-retrospective-phase-3--review)
and its [walkthrough](../../docs/sprints/005_local_source_sql/005c_walkthrough.md)
record the actual demo, independent arithmetic, errors and retained limitations.

## Full-scan reference checkpoint

[005d](../../docs/sprints/005_local_source_sql/005d_provider_verification_and_handoff.md#lesson-005d-retrospective-phase-3--review)
maps each contract to current source/tests and actual demonstrations. Its
[walkthrough](../../docs/sprints/005_local_source_sql/005d_walkthrough.md) explains
the reference's scope and remaining gates. All 52 library tests plus two reader
example tests and one file-query example test pass. The residual check inspects a
real physical FilterExec; the new example test confirms zero/null completion for
both zero input and empty selection. CLI behavior and public APIs are unchanged.

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --example read_points --example file_query --locked --offline --jobs 2 -- --test-threads=1
```

Serial test execution avoids the known reader-example temporary-name collision;
that helper remains unfixed. The retained new demo verifies 2/2/1 reader batches,
the expected fixed aggregate, unchanged source and nonzero truncated-source exits.
This reference scans accepted declared plain-LAS rows. A later COPC optimization
needs its own same-source full-scan mode and independent expectations; this
checkpoint adds no COPC decoder, pruning or production streaming guarantee.
Human final Sprint 005 acceptance was given on 2026-12-14; see the
[accepted closeout](../../docs/sprints/005_local_source_sql/README.md#final-acceptance--2026-12-14).

## Seeded point-cloud generator

`spatial_core::tools::point_cloud::{PointCloudGenerator, GENERATOR_VERSION}`
generates the filtered query's four-field Arrow schema directly in memory.

```rust
use spatial_core::tools::point_cloud::PointCloudGenerator;

let mut generator = PointCloudGenerator::new(42, 1_000); // seed, total rows
let schema = generator.schema();
while let Some(batch) = generator.next_batch(128)? {
    // Pass each batch to a consumer. No fixture files are created.
}
```

This is a usage fragment inside a function returning a compatible Result, not a
standalone program. `schema()` works even for zero rows or after exhaustion.
`next_batch` produces at most the requested rows and returns None when exhausted;
zero batch size returns a Plan error, including for empty/exhausted generators.
Reported column-reserve failures return ResourcesExhausted without consuming the
sequence. Callers own count/batch memory budgets; OS overcommit/process OOM is
not made recoverable by fallible reservation. Keeping all batches for MemTable
still requires memory proportional to total rows.

Version `chacha8-grid-v1` uses pinned rand_chacha 0.9.0, with the u64 seed's eight
little-endian bytes followed by 24 zeros, and default stream/position zero.
Four u32 draws per row map to X/Y/Z, then class. Coordinates are finite quarter-
metre Float64 values from -1024 through 1023.75; class is an arbitrary non-null
UInt8 code. There is no geographic CRS or LiDAR simulation. Retain the generator
version, algorithm/dependency version, seed and row count to reconstruct ordered
values. Batch size changes grouping, not those values. File-encoding identity
and cross-language equivalence are not promised.

The [003d task and walkthrough](../../docs/sprints/003_exact_filtering/003d_seeded_fixture_generator.md)
record independent golden prefixes, batch/prefix stability, empty/error cases and
real filtered-query integration. [ADR 0002](../../docs/decisions/0002-seeded-point-cloud-fixture-generator.md)
is the durable version/mapping decision. Existing hand-authored boundary cases
remain independent correctness inputs; random clouds do not guarantee boundaries.

## COPC sources (006a probes, 006b provider)

[Lesson 006b](../../docs/sprints/006_selective_copc/006b_conservative_candidate_scan.md)
adds `LocalPointTable::open_copc(path, CopcScanMode)` for a small single-page COPC
file (LAS 1.4, compressed format 6, at most 1 MiB), read through copc-rs 0.5.0
([ADR 0003](../../docs/decisions/0003-copc-rs-conservative-candidate-reader.md)).
006b is human-accepted; 006c verification is pending review.

- `CopcScanMode::Selective` reports finite `x|y|z >= / <=` Float64 filters as
  Inexact. Their clamped intersection lets copc-rs skip disjoint nodes, and every
  level of each selected node is decoded. All other filters are Unsupported.
- `CopcScanMode::FullScan` is the same-source reference. It decodes every point.
- DataFusion's residual filter always decides the exact answer. `LIMIT` never
  bounds the rows read before that filter.
- `last_copc_scan()` reports planned decodes and the bytes the decoder requested.
  Neither is disk I/O, and concurrent scans overwrite the value.
- `LocalPointTable::open` and `LocalPointReader` still reject COPC.

The fixture v1 recipe and the shared writer live in
[`src/tools/copc_fixture.rs`](src/tools/copc_fixture.rs).

Fixture v2 (007b) lives in
[`src/tools/copc_fixture_v2.rs`](src/tools/copc_fixture_v2.rs). It is 10,000
seeded `chacha8-grid-v1` rows (seed 7) with class 12 written as 1, plus an oracle
of plain Rust predicates for its five cases.

Tests regenerate both fixtures in temporary directories, so they don't need the
ignored `data/` runs.

```sh
# Writes a new ignored run directory; choose an unused name.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_copc_fixture --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v1/<new-run>"
# 007b: seeded fixture v2; prints its layout and the oracle's expected answers.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_copc_fixture_v2 --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v2/<new-run>"
# 006a read-only checks against the recipe; prints skipped-work signals.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example inspect_copc_fixture --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v1/<run>/fixture.copc.laz"
# In-memory: filter forms DataFusion 56 offers a provider.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example probe_filter_pushdown --locked --offline --jobs 2
# 006c read-only evidence table: 19 hand-derived cases in both scan modes.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example copc_query_evidence --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v1/<run>/fixture.copc.laz"
```

The [006a](../../docs/sprints/006_selective_copc/006a_walkthrough.md),
[006b](../../docs/sprints/006_selective_copc/006b_walkthrough.md) and
[006c](../../docs/sprints/006_selective_copc/006c_walkthrough.md) walkthroughs
explain the design and outputs.

## Engine measurements (007c)

[ADR 0004](../../docs/decisions/0004-engine-measurement-dataset.md) defines an
append-only dataset of query time and memory. `CopcScanStats` adds three engine
checkpoints:
- `decode_ns`: copc-rs open, pruning, decode and batch building;
- `arrow_bytes`: Arrow memory emitted by the scan;
- `revalidate_ns`: provider only.

The release-built `engine_measurements` example measures one (source, case, mode)
per process. It times the open, register, logical, physical and execute phases.
It takes macOS memory and process disk-read readings (dataset schema 2) through
the `libc` dev-dependency, checks every answer against the oracle, and appends
CSV rows. One sweep runs all 16
processes:

```sh
# From the repository root. Builds the release runner (target/release), creates
# data/final/engine_measurements/<run-id>/ and never overwrites an earlier run.
rust/spatial-core/scripts/measure_engine.sh \
  data/raw/synthetic_copc/v1/<run>/fixture.copc.laz \
  data/raw/synthetic_copc/v2/<run>/fixture.copc.laz
```

The [007c walkthrough](../../docs/sprints/007_engine_checkpoint/007c_walkthrough.md)
explains the fields and how to read a run.

## Run and verify

For the current, complete set of checks (tests, lint, fixtures, the evidence
table and the measurement sweep), with what to expect from each, see
[running the checks](../../docs/sprints/007_engine_checkpoint/running_the_checks.md).
The commands below are the original Sprint 002 smoke checks.

From the repository root, after the accepted setup has been installed:

```sh
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example filtered_query --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example generated_query --locked --offline --jobs 2
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --example filtered_query --example generated_query --example file_query --locked --offline --jobs 2 -- -D warnings
rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/src/query/tests.rs rust/spatial-core/src/query/tests/source.rs rust/spatial-core/examples/file_query.rs rust/spatial-core/examples/first_query.rs rust/spatial-core/examples/filtered_query.rs rust/spatial-core/examples/generated_query.rs rust/spatial-core/src/lib.rs rust/spatial-core/src/reader.rs rust/spatial-core/src/reader/tests.rs rust/spatial-core/src/tools/mod.rs rust/spatial-core/src/tools/point_cloud.rs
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

`generated_query` regenerates seed 0's first four rows in two batches; only the
second row matches class 30 and X `[500,600]`, Y `[-600,-500]`, Z `[0,100]`:

```text
generator=chacha8-grid-v1 seed=0 point_count=4
point_count=1 mean_z=71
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
The [003d walkthrough](../../docs/sprints/003_exact_filtering/003d_walkthrough.md)
explains stateful generation, independent vectors and resource behavior.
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
No source datasets, generic SQL submission, services, bindings or performance/
scaling claims are part of this integration. Synthetic test data is constructed
in memory, including encoded LAS unit fixtures. 004c also explicitly generates
an ignored retained local source and truncated working copy for its demonstration.
003d adds a direct, version-pinned rand_chacha dependency already present in the
cached graph; its rand_core traits are imported through the crate's re-export.
The lockfile adds only this package's direct edge, without changing resolved
versions. Normal std feature unification required rebuilding some existing
transitive artifacts; actual costs are in the 003d retrospective. No new tool,
Python environment, source dataset or file output is needed.

004b adds pinned las 0.11.2 without default/compression features. The lockfile adds
las and byteorder 1.5.1, with existing chrono JS/WASM feature edges and no unrelated
version updates. Its approved fetch reused the existing cache and target.

The verified development test/example links on this Mac emit a nonfatal
`__eh_frame` compact-unwind size warning. Linking and execution succeed; unwind
performance, optimized deployment size, other platforms, and large-data behavior
remain unverified. Final Sprint 002 human acceptance is recorded in the bundle,
separately from successful commands.
