# Lesson 005b walkthrough — A local point-cloud table inside DataFusion

Created: 2026-12-11T16:47:18Z
Last updated: 2026-12-14T21:11:45Z

The human accepted the 005a assessment/walkthrough and approved/delegated 005b on
2026-12-11. This companion follows the completed
[provider](../../../rust/spatial-core/src/source.rs) and its
[tests](../../../rust/spatial-core/src/source/tests.rs). No solo human attempt
occurred. The implementation was checked at that checkpoint. The human explicitly accepted
005b on 2026-12-14 and approved/delegated [005c](005c_file_query_contract.md).

Source context: `3786d7cb4c735a3597c561a94c2e96141d12677f` on
`feature/005-local-source-sql`, plus this uncommitted provider/test/documentation
change. Verification vintage: 2026-12-11, macOS ARM64, Rust/Cargo 1.98.1,
DataFusion 56.0.0, Arrow 60.2.0 and las 0.11.2. There are no new dependencies.
The [task retrospective](005b_full_scan_table_provider.md#lesson-005b-retrospective-phase-3--review)
is the concise command/result record; this document teaches the code and decisions.

## Before and after

Previously, `LocalPointReader` could decode a file, and `query_filtered_points`
could query batches supplied by its caller. There was no local file table that
DataFusion could register and scan itself.

Now `LocalPointTable::open(path)` creates a table descriptor. A caller can put it
in an Arc, register it with DataFusion, and run SQL through that caller's session.
Our tests do this through real DataFusion planning and execution. The public
fixed file-query function and example remain 005c: 005b supplies the source
boundary rather than changing the existing application query helper.

This implementation deliberately follows the small-source contract accepted in
005a. It fully loads a capped source during scan planning, then reuses MemTable.
It does not stream source decoding. That distinction affects memory, cancellation
and what still needs to change before large-source use.

## File and control-flow map

| File | Responsibility |
|---|---|
| [source.rs](../../../rust/spatial-core/src/source.rs) | Immutable descriptor, change checks, capped synchronous loader, TableProvider delegation. |
| [source/tests.rs](../../../rust/spatial-core/src/source/tests.rs) | Fourteen provider tests, independent expected rows, disposable encoded LAS inputs and real SQL checks. |
| [reader.rs](../../../rust/spatial-core/src/reader.rs) | Existing validation/decoding, owned Arrow output and native coordinate metadata; unchanged. |
| [lib.rs](../../../rust/spatial-core/src/lib.rs) | Exports the new `source` module. |
| [query.rs](../../../rust/spatial-core/src/query.rs) | Existing in-memory fixed queries; unchanged. |

```text
explicit immutable synthetic local file
   |
LocalPointTable::open
   +-- length/mtime -> LocalPointReader header validation -> schema/metadata
   +-- close this initial reader; keep the immutable descriptor
   |
caller registers Arc<LocalPointTable> in SessionContext
   |
DataFusion polls scan during physical planning
   +-- check source -> fresh synchronous reader -> bounded owned batches
   +-- actual accumulated rows/array bytes -> clean EOF -> final source check
   +-- close reader -> MemTable(schema, one partition) -> projected physical plan
   |
physical execution over owned memory
   +-- DataFusion residual filter / sort / aggregate / join / limit as needed
   |
Arrow results, or an explicit propagated failure
```

Projection and filtering can be rearranged by DataFusion while preserving meaning.
The provider declares its full schema; the engine includes columns needed by
residual predicates even if the final SELECT does not return those columns.
There is no hand-written predicate evaluator in our source layer.

## Construction stores a description, not a cursor

The important fields are a PathBuf, SchemaRef, CoordinateMetadata and SourceStamp.
PathBuf owns the supplied path. SchemaRef shares an immutable Arrow schema.
CoordinateMetadata owns the retained scales/offsets and opaque CRS VLR bytes.
SourceStamp stores file length and a fallible modification time.

An excerpt from `open`, with its surrounding signature omitted:

```rust
let stamp = SourceStamp::read(path)?;
let reader = LocalPointReader::open(path)?;
let table = Self {
    path: path.to_path_buf(),
    schema: reader.schema(),
    metadata: reader.metadata().clone(),
    stamp,
};
table.check_stamp()?;
Ok(table)
```

`Self` here means LocalPointTable. `?` returns early with the error if a call fails;
it does not replace a failed open with an empty table. Schema sharing is cheap,
while cloning coordinate metadata copies the bounded metadata that must outlive
the initial reader. The local reader is dropped when `open` returns. Point rows
are not decoded by this constructor.

Every scan opens its own reader at the beginning. Two SQL queries against the
same registered descriptor therefore do not share an exhausted cursor. The
repeat-scan test verifies count five twice. The provider's manual Debug output
summarizes shape/count without dumping file paths or CRS record contents.

## Why a synchronous helper is important here

The installed LAS reader stores a `Box<dyn ReadPoints>` without Send/Sync
requirements on that trait object. It therefore cannot be retained inside the
shared provider or across the Send future's await boundary. This was established
from installed source in 005a; 005b now compiles the actual bridge.

Our `load_batches` is an ordinary synchronous function. Its result owns its
`Vec<RecordBatch>`; none of those arrays borrow decoder scratch memory. When the
function returns, its reader is gone. Only then does the scan body await MemTable:

```rust
let batches =
    self.load_batches(MAX_BATCH_SIZE, MAX_MATERIALIZED_ROWS, MAX_ARRAY_BYTES)?;
let table = MemTable::try_new(self.schema(), vec![batches])?;
table.scan(state, projection, &[], None).await
```

This is the real scan body with its wrapper omitted. The local MemTable remains
alive during delegation. The returned Arc owns its physical plan, which retains
batch handles after the local table and original reader go away. One test goes
further: it drops our provider and removes its disposable source before collecting
the returned plan. The projected values still arrive correctly.

`vec![batches]` means one partition containing the batch vector. It is different
from making one partition per batch. Zero-point input produces one empty partition
with the full declared schema, preserving valid typed emptiness.

The full trait signature has several lifetimes because it matches the installed
DataFusion 56 async-trait expansion. Its return type is:

```rust
Pin<Box<dyn Future<Output = Result<Arc<dyn ExecutionPlan>>> + Send + 'async_trait>>
```

Reading from inside outward: completion produces either an owned plan or an error;
Future describes the deferred operation; dyn hides its concrete future type; Box
owns that future; Pin gives the stable-location guarantee required by polling;
Send constrains what the future may retain across suspension. The lifetime bounds
prevent that future from outliving borrowed inputs. We used the installed
MemTable method shape and std types rather than introducing a new macro dependency.
Rust's [Future](https://doc.rust-lang.org/std/future/trait.Future.html),
[Pin](https://doc.rust-lang.org/std/pin/index.html), and
[Arc](https://doc.rust-lang.org/std/sync/struct.Arc.html) documentation provide the
general concepts; the installed release and compiled tests ground this signature.

Crucially, async syntax does not move this loader onto another thread. Its I/O
still blocks the worker polling scan. Avoiding a non-Send lifetime problem does
not solve scheduling or cancellation. That accepted shortcut is explicitly marked
in the code and remains a production-readiness follow-up.

## Actual accounting and honest failure

Inside the loader, `next_batch` returns a `Result<Option<RecordBatch>>`. The `?`
handles failure; `while let Some(batch)` continues with each returned batch and
ends only on successful None. The reader's declared-count EOF and validation
limits remain unchanged; this does not certify every possible LAS structure.

The retained-row check is:

```rust
rows = rows
    .checked_add(batch.num_rows())
    .filter(|total| *total <= row_limit)
    .ok_or_else(|| {
        DataFusionError::ResourcesExhausted(
            "local point scan exceeds its materialized row ceiling".into(),
        )
    })?;
```

`checked_add` produces None on arithmetic overflow. `filter` here is Option's
method, not a spatial filter: it keeps only a total within the ceiling. The closure
borrows the total, so `*total` reads that number. `ok_or_else` converts an absent
acceptable total into the resource error, constructed only when needed.

The byte check follows the same pattern using `get_array_memory_size()`. Both
checks occur before `batches.push(batch)`. Production scan always passes named
constants: 10,000 rows and 1,048,576 accounted array bytes. Only private test calls
use deliberately lower ceilings; no SQL argument or public setter raises them.

For the five-row fixture and batch size two, a row ceiling four permits candidate
totals two and four, then rejects five. The whole Result is Err. Earlier retained
batches are dropped, and scan never returns a plan for a successful prefix. The
next attempt reopens from row zero rather than resuming from four.

The byte test first measures the same batches under the selected Arrow accounting
API. An equal byte ceiling succeeds; one byte below fails. This checks boundary
semantics without pretending logical payload bytes equal physical allocation.
The actual production-row test uses 10,001 repeated original synthetic points,
about 300 KB of encoded source, and requests zero columns with limit one. It still
fails on actual decoded rows: projection and a result limit cannot disable the
materialization budget.

The cap is not total process memory. One transient batch already exists before
its check; decoder, metadata/container overhead, engine intermediates and
simultaneous scans are outside the sum. The loop takes time proportional to the
accepted source rows and retains memory proportional to those rows, subject to
its explicit accounting checks. No throughput or peak-RAM measurement was made.

## Projection and filter promises must be true

The provider inherits TableProvider's Unsupported-per-filter default. DataFusion
therefore keeps the exact filter. In a real query:

```sql
SELECT x FROM points WHERE x > 1001 ORDER BY x LIMIT 1;
```

The first qualifying X is 1002, even though earlier records do not qualify. A loader
that applied raw limit one before filtering would get this wrong. Our scan ignores
its supplied limit and delegates with limit None; the engine owns the SQL limit.
The test runs this query twice and obtains 1002 both times. EXPLAIN also retains a
FilterExec for a filtered scan.

A requested projection `[2,0]` returns Z then X. We pass that slice unchanged to
MemTable; we do not rebuild arrays in a new order ourselves. An empty index slice
returns zero-column batches with their row counts intact. That matters for
COUNT(*), which needs rows even when it needs none of the point arrays.
Invalid index four is an error for the four-field schema. No fake columns or
count adjustments are introduced to make an aggregate work.

## Worked SQL examples and independent answers

Use the [004a table](../004_local_reader/004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
as the coordinate oracle. The test encoder repeats its explicit decoded values;
the expected membership/counts below are derived independently, not from the SQL
answer being tested.

| Check | Independent expectation |
|---|---|
| Full scan / COUNT(*) | Five rows, including identical B and C separately. |
| X >1001, ordered by X, limit one | D at X=1002; E at 1002.25 comes later. |
| Group by classification | Class 2 has A/B/C/E = four; class 3 has D = one. |
| Self-join on equal XYZ | A, D, E each contribute one pair; B/C contribute B-B, B-C, C-B, C-C = four. Total seven. |
| Valid zero-point source | Zero scanned rows, full typed schema, SQL COUNT=0 and AVG=null. |
| Discovery | x, y, z, classification in ordinal order. |

SQL generally needs ORDER BY when a particular result order matters; our grouping,
limit and discovery tests request it. Direct scan tests check the adapter's source
order independently. These small grouping/join checks demonstrate composition with
DataFusion; they are not a claim that all SQL syntax, clients or edge cases work.
The existing fixed filtered-query arithmetic is still the application contract
for 005c, rather than a second custom SQL implementation in this provider.

## Source identity and coordinate meaning

Before opening, just after reopening, and after a completed load, the provider
checks length/mtime against registration. It also compares the newly opened schema,
version/format/count, scales/offsets and CRS VLRs. A test deliberately changes
length. Another changes X offset while restoring the old modification time and
keeping file length unchanged; the metadata comparison still rejects it.

This is useful change detection, not proof of an atomic snapshot. A same-size
mutation that restores timestamps and leaves the compared header fields unchanged
can evade it. Concurrent changes around checks/opening are also not fully excluded.
The immutable-source precondition remains necessary. The mutation tests only alter
their own disposable fixtures; retained sources are untouched.

Native coordinates remain native. Original scales/offsets are already applied by
the reader; the provider does not apply them again. Opaque test CRS bytes survive,
but they do not establish a real CRS, axis interpretation or unit. `metadata()`
keeps that distinction available to the caller. Source paths are descriptions,
not verified content identities. Stamp I/O errors propagate as DataFusion I/O
errors; reader/decoder errors preserve the reader's categories and causes.

## How this fits standard SQL-engine practice

The architecture is appropriate for a specialized analytical engine: retain
DataFusion's SQL/relational machinery and implement the point-cloud source boundary.
Apache's [provider guide](https://datafusion.apache.org/library-user-guide/custom-table-providers.html)
describes that extension path. It also recommends doing row I/O in execution
streams. Our planning-time eager load is an explicit small-reference exception;
it should be replaced before large-source production use. Passing the current
checks does not remove that gap.

[Zax SQL documentation](https://docs.earthmover.io/compute/sql) describes a
DataFusion-backed relational interface over its array sources, with streaming,
Postgres-wire and Flight SQL interfaces, and metadata discovery. It distinguishes
DataFusion's SQL dialect from PostgreSQL's protocol and warns that each client
needs testing. Our shared foundation is encouraging, but does not imply identical
behavior across versions, source mappings, types or supported clients. This is a
source/document comparison; we did not run Zax or compare query outputs against it.

For this project, familiar engine behavior needs explicit completion criteria:

| Area | What 005b establishes / what remains |
|---|---|
| SQL meaning | Real engine tests exercise grouping, duplicate-preserving joins, projection, filtering, sorting, limits and empty/null behavior. A wider documented query/type/error regression corpus remains to scope. |
| Discovery and plans | information_schema and EXPLAIN work in the controlled test session. A stable application namespace/catalog and client startup/discovery behavior remain to specify. |
| Execution | One capped eager reference is checked. Deferred row production, responsive cancellation/backpressure and global/concurrent memory/spill policies remain. Pruning alone does not deliver those properties. |
| External interface | Caller-owned SessionContext registration works. Choose and test the actual CLI/client/protocol contract later; no pgcli, PostgreSQL or Flight SQL endpoint is implemented here. |
| Reproducibility | Native metadata and some change detection are retained. Stronger snapshot identity and broader source validation need scoped work before their guarantees can be claimed. |

[DataFusion's testing guidance](https://datafusion.apache.org/contributor-guide/testing.html)
favors end-to-end SQL-visible checks and SQLLogicTest for SQL cases. Our small
Cargo tests already exercise the real optimizer/execution pipeline; adopting an
SLT corpus can be assessed when the public query surface grows, without installing
a framework for fourteen tests now.
[DataFusion's security guidance](https://datafusion.apache.org/library-user-guide/securing-datafusion.html)
places statement/access/resource policy with the embedding application. Thus
using DataFusion alone does not establish a safe arbitrary-SQL service. The
[backlog checkpoint](../backlog.md#engine-compatibility-checkpoint--2026-12-11)
keeps these future gates explicit. No production redesign is silently added to
this bounded assignment.

## Verification, limitations and next reading

All 48 library tests pass, including fourteen source/provider tests. Scoped
rustfmt and strict Clippy pass. The existing macOS linker unwind-table warning
remains. The task retrospective records the exact commands, source/dirty context,
disk observations and fourteen-test evidence map. No fixture binaries, dependencies,
runtimes, network service, benchmark or data download were introduced. Existing
reader examples were untouched and not rerun; their known parallel temporary-name
issue remains tracked separately.

For a read-only revisit, follow `LocalPointTable::open`, `load_batches`, then the
scan body in source.rs. Compare the cap test with the returned Err, and the
projection-lifetime test with the retained plan. Optional: calculate the seven
self-join pairs before reading its assertion. These are reading exercises, not
an extra acceptance examination.

Running the documented Cargo test/Clippy commands compiles and writes artifacts
to the existing target. Tests create/delete their own temporary synthetic files.
There is no reason to inspect retained survey data or start containers to review
this lesson. Human acceptance and the separate 005c instruction were provided on
2026-12-14; the [005c walkthrough](005c_walkthrough.md) explains the next change.
