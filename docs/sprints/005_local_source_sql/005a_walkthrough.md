# Lesson 005a walkthrough — Connecting a reader to SQL without hiding its limits

Created: 2026-12-11T15:24:16Z
Last updated: 2026-12-11T16:45:26Z

This companion explains the completed [005a assessment](005a_provider_execution_contract.md#execution-assessment--2026-12-11).
The human delegated the assessment after reading/approving the assignment; there
was no human implementation attempt. The result is a concrete design for review,
not a working file-backed SQL provider. 005b remains unassigned.

Source context: `04fa82b082b971536ca150969be84767ac663603`, integrated locally into
`main`, then used to create `feature/005-local-source-sql`. This document accompanies
uncommitted project documentation; the human's unrelated refresher edit is
preserved. Source inspection and verification vintage: 2026-12-11, macOS ARM64,
Rust/Cargo 1.98.1. No dependency or engine code changed in 005a.

## What changed, and why there is no provider code yet

Before 005a, the project had two useful but separate paths. The accepted
[reader](../../../rust/spatial-core/src/reader.rs) could decode a tiny local LAS
source into owned Arrow batches. The [query helper](../../../rust/spatial-core/src/query.rs)
could aggregate already supplied in-memory batches. Registering a filename cannot
connect those paths automatically: DataFusion needs an object explaining the
schema and supplying a physical scan plan.

After 005a, the bridge has a specified ownership model, execution stage, limits,
error policy and test plan. This removes ambiguity before writing 005b. It also
avoids confusing three distinct results: a plausible design, code that compiles,
and real queries whose answers have been checked. This assessment establishes
the first through installed source inspection. 005b must establish the latter two
for the provider; 005c must establish the public fixed-query path.

## A reading map

| Read | What to follow |
|---|---|
| `src/query.rs`, `query_filtered_points` | Bounds/schema validation, MemTable construction, registration, fixed SQL, seven bindings and collection. |
| `src/reader.rs`, `LocalPointReader` | Constructor validation, separate coordinate metadata and owned `next_batch` output. |
| Installed `datafusion-session-56.0.0/src/table.rs` | Required provider methods and Unsupported filter default. |
| Installed `datafusion-catalog-56.0.0/src/memory/table.rs` | Explicit boxed-future scan signature and delegation through MemorySourceConfig. |
| Installed `las-0.11.2/src/reader/mod.rs` | The private `ReadPoints` trait and the boxed decoder field. |
| Installed `arrow-array-60.2.0/src/record_batch.rs` | Projection and batch array-memory accounting. |
| Proposed `src/source.rs` | Does not exist yet. 005b will own the provider and synchronous loader here, with child tests. |

Installed sources are under `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.
The exact release matters: this TableProvider has `Option<&[usize]>` projection,
not an owned Vec parameter, and it does not require an `as_any` method. Borrowed
slice syntax means a view of indices, with a lifetime tied to its owner.

## Three objects with different jobs

A **TableProvider** describes a source: its schema, table kind and what scan it
can supply. Our planned provider stores a path, schema, preserved metadata and a
small change-detection stamp. It stores no open reader and no mutable scan cursor.

An **ExecutionPlan** describes physical work. The proposed provider creates this
by loading the capped source and asking a MemTable for its existing plan. We do
not need to implement Arrow projection, filtering or aggregation ourselves.

An Arrow **RecordBatch** owns a set of arrays and a row count under a schema.
The reader copies decoded columns into those arrays. The decoder can then be
dropped without invalidating their values. This ownership is the bridge between
synchronous decoding and DataFusion's async machinery.

The planned flow is:

```text
LocalPointTable::open(path)              [005b, not implemented]
  -> validate header and preserve schema/metadata/stamp
  -> close the initial reader; retain the descriptor

DataFusion polls provider scan during physical planning
  -> synchronous loader opens a fresh reader
  -> decode all accepted declared rows in bounded batches
  -> check actual rows and accounted array bytes before retaining each batch
  -> clean EOF + change checks -> owned batches; close reader
  -> MemTable(schema, one partition of batches)
  -> await delegated scan with requested projection
  -> return owned physical plan

physical execution
  -> projected memory source -> exact DataFusion residual filter -> aggregate
```

The word **full** means scanning the accepted reader's declared rows, rather than
selecting spatial candidates. It does not add structural LAS validation: the 004
reader's EOF follows declared point counts. Extra/underdeclared records and other
accepted validation limitations remain unchanged. Registration itself does not
read every point, and an optimizer may eliminate an unnecessary scan entirely.

## Why the reader cannot cross the async boundary

This is the consequential installed-source finding. The LAS reader contains:

```rust
// Excerpts from las 0.11.2; methods and other items omitted.
trait ReadPoints {
    // decoder operations
}

pub struct Reader {
    point_reader: Box<dyn ReadPoints>,
}
```

`Box` owns its contents. `dyn ReadPoints` means the concrete backend is hidden
behind the trait's operations. This trait does not require Send or Sync, so its
boxed object does not preserve those guarantees. The constructor's requirement
that the original file input is Send and Sync does not change the stored field's
trait-object type.

Rust's [Send documentation](https://doc.rust-lang.org/std/marker/trait.Send.html)
describes transfer across threads. An async operation may retain values while
suspended, so the Send requirement on DataFusion's returned future matters even
without an explicit thread spawn in our code. A shared provider must also meet
Sync. Wrapping the decoder in Arc cannot supply missing guarantees; see the
[Arc thread-safety documentation](https://doc.rust-lang.org/std/sync/struct.Arc.html#thread-safety).

The planned solution is a normal synchronous helper:

```text
load_owned_batches(...) -> Result<owned schema/metadata/batches>
```

This is conceptual pseudocode, not a completed Rust function. The helper creates
and drops its reader before returning. The async body never owns that reader at
an await point. It keeps only the returned owned Arrow objects and a local
MemTable while awaiting delegation. If the loader fails, `?` propagates its error
and no plan is returned.

DataFusion's installed MemTable already shows an explicit boxed Send future
implementation of the trait method. Following that method shape lets 005b use
std's `Future`, `Pin` and `Box` without adding a macro dependency solely for
async syntax. Lifetimes in that signature constrain the returned future to the
borrowed inputs' validity. They do not make a borrowed session live forever.
Compiler validation of the actual provider remains necessary in 005b.

## Batches and total materialization are different limits

The reader can return at most 1024 rows per call. Keeping every batch still uses
memory proportional to the whole decoded source. A five-row file with batch size
two produces 2, 2, 1 rows; keeping all three batches keeps all five rows.

The assessment selects two independent ceilings for review:

- At most 10,000 actual decoded rows retained per scan.
- At most 1,048,576 bytes from the sum of `get_array_memory_size()` on retained batches.

For each newly returned batch, compute candidate totals with checked addition.
Reject overflow or a total above either ceiling before pushing it into the retained
vector. With a row cap of four, batches of 2, 2, 1 reach candidate totals 2, 4, 5.
The last batch makes the entire load fail; returning count four would falsely
claim completeness. Exactly four is allowed if EOF is reached there.

Three Float64 values plus one UInt8 value require 25 logical value bytes per row:
8 + 8 + 8 + 1. Five rows therefore have 125 logical bytes. That arithmetic is useful
for understanding representation, but is **not** the byte-cap measurement. Actual
array accounting includes capacities/array representation and may count shared
buffers more than once. Tests should derive threshold cases from the selected
accounting API and test rejection/equality, rather than asserting 125 as physical
allocation size.

One transient batch already exists when it is checked. Decoder scratch, metadata,
container overhead, DataFusion intermediates and simultaneous scans lie outside
the retained-array ceiling. Thus 1 MiB is not a process memory guarantee. Reading
synchronously also blocks the worker polling the future until that load returns;
this design does not promise prompt cancellation. A deferred streaming operator
or worker would bring more lifecycle responsibilities and belongs to a separate
assignment when the small reference stops meeting the need.

## Let SQL decide membership

A provider saying `Unsupported` for a predicate means DataFusion must retain the
exact predicate outside the scan. It does not mean the query ignores its WHERE
clause. The provider should not duplicate SQL evaluation in Rust.

The [004a independent table](../004_local_reader/004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
has rows A through E, with B and C identical. Under X [1000,1002], Y [-2000,-1998],
Z [100,102] and class 2:

| Row | Outcome |
|---|---|
| A, Z=100, class 2 | Included. |
| B, Z=101, class 2 | Included. |
| C, identical to B | Included separately. |
| D, class 3 | Excluded by class. |
| E, X=1002.25 | Excluded by X. |

The independent result is count 3, Z sum 302 and mean 302/3. Widen X to 1003 and
E joins, making count 4 and mean 100.75. All five rows have mean 101. A disjoint
selection gives one aggregate row with count zero and null mean, not a failed
execution and not a mean of zero. The proposed 1e-12 absolute tolerance applies
only to the tiny fixture's nonbinary mean, not arbitrary survey aggregates.

For the same reason, a scan limit cannot become permission to stop after that
many raw records before residual filtering. This reference loader ignores it.
DataFusion retains final query limit semantics. A LIMIT 0 query may be optimized
away, so it is unsuitable as proof that corrupt input was actually read.

## Projection, row counts and query reuse

A projection `[2,0]` means output Z then X. Keep the full declared schema and
pass this index list to MemTable. A zero-column projection is also meaningful:
COUNT(*) needs row counts even if it needs no point arrays. Arrow batches have
an explicit row count; tests must verify that delegation preserves it.

005c should share the fixed SQL and typed parameter order already in
`query_filtered_points`. The existing code binds X min/max, Y min/max, Z min/max
as Float64 values, then class as UInt8. Duplicating those seven positions in a
second function creates an avoidable chance of axis-order mistakes.

The planned file entry accepts `Arc<LocalPointTable>` so registration can share
the immutable descriptor. Callers can retain a cloned Arc to inspect metadata
before and after querying; cloning this handle does not copy point arrays. It reuses Bounds3D's numeric structure, but its bounds
and mean are in native source coordinates. The old in-memory API retains its
synthetic-metre contract. The reader has already applied scale/offset once; no
second transform, EPSG guess or invented unit is appropriate.

## Source checks and failures

A controlled immutable fixture is still the source precondition. Length/modified
time comparisons before and after a scan can reject detected changes, but cannot
prove an atomic snapshot or identify every same-size replacement. Compare the
reopened schema and coordinate metadata too. A failed metadata lookup is an error,
not permission to proceed with no comparison.

Missing files, unsupported headers, truncated point data, exceeded caps and detected
changes must fail before a plan for that load is returned. Owned successful
batches from an earlier part of a failed load do not justify a successful prefix.
No source is overwritten. Stronger content/handle identity remains separately
scoped rather than being implied by a path or timestamp.

## What was actually verified

This lesson inspected installed APIs and current project source; it did not create
or compile a provider probe. Before the requested integration, all 34 library
tests passed. Two parallel example runs each encountered a temporary-name
`AlreadyExists` error in the existing test helper. Both example tests passed when
run serially. The [004c addendum](../004_local_reader/004c_reader_verification_and_handoff.md#human-acceptance-and-integration--2026-12-11)
records commands, failure and resolution. The helper issue is deferred in the
backlog. The pre-existing macOS linker unwind-table warning remains.

For a read-only revisit, inspect the functions and installed files in the reading
map. Future Cargo test/Clippy commands compile and write to the existing target;
the assessment's test plan lists their scope and disk ceilings. No dataset download,
container installation or performance trial is needed for this contract review.

The human read and accepted this assessment/walkthrough on 2026-12-11, including
its finalized contract, and separately approved/delegated 005b. The new
[005b walkthrough](005b_walkthrough.md) follows the implemented provider; this
005a companion retains the assessment-stage source/verification context.
The new terminal SQL/container idea remains a backlog item and does not expand
this provider assignment.
