# Lesson 005a — Choose the full-scan provider and execution boundary

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-11T16:45:26Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 3 — human-accepted 2026-12-11 · **Handoff:** “Lesson 005a ready” — granted

**Requires:** Accepted Sprint 004 and review of this assignment — satisfied 2026-12-11.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / target:** `feature/005-local-source-sql` → `main`, created 2026-12-11 from integrated revision `04fa82b082b971536ca150969be84767ac663603`.
**Ownership:** Human approved the 005a assignment and explicitly delegated its execution on 2026-12-11. Agent performs this assessment and teaching companion; human reviews the completed decisions. Provider implementation remains 005b.

## Objective

Agree on the smallest honest DataFusion integration for the accepted local reader,
including execution timing, memory ceilings, Send compatibility and query API reuse.

**Done when:** Actual installed provider APIs, reader ownership, one full-scan
execution route, metadata/request policy and focused test plan are accepted.

## Why this lesson exists

A TableProvider describes a table to DataFusion; an ExecutionPlan describes how
its rows become available. Registering a filename is not enough to connect either.
The existing query helper constructs a MemTable internally, so a new provider
cannot be substituted merely by changing its caller's path string.

## Context walkthrough — bridge from current code to the new concept

Read `query_points` and `query_filtered_points` in
[query.rs](../../../rust/spatial-core/src/query.rs). Mark four responsibilities:
request/schema validation, table setup, fixed typed SQL, collection. The first,
third and result contract should remain authoritative when the table source changes.
Then read the accepted Sprint 004 adapter and its actual metadata/error types.
The [004c handoff](../004_local_reader/004c_reader_verification_and_handoff.md#outcome-and-source-of-truth-handoff)
records actual `LocalPointReader` APIs, native-coordinate metadata and error
limits. The human accepted final Sprint 004 on 2026-12-11; the execution assessment
below revalidates the actual reader.

Inspect the **installed 56.0.0** source at kickoff, not a current-main tutorial.
At the planning context, `datafusion-catalog/src/table.rs` re-exports the provider
trait from `datafusion-session/src/table.rs`; `MemTable` lives under the catalog
crate's `src/memory/table.rs`. Exact module locations can change on a later upgrade.

The inspected provider trait requires `Any + Debug + Sync + Send`. Its scan method
accepts `&dyn Session`, `Option<&[usize]>`, `&[Expr]`, and `Option<usize>`, returning
an `Arc<dyn ExecutionPlan>` through a fallible async method. The structured
`scan_with_args` alternative also exists. A Vec-based signature from another
release is not interchangeable. Use focused searches for `pub trait TableProvider`,
`scan`, `ScanArgs`, `supports_filters_pushdown` and `MemTable::scan_inner`.

Fill a compatibility worksheet: provider owned fields; reader construction scope;
what crosses an await; whether the returned future is Send; what is borrowed;
where errors and metadata reach the caller. `Arc` shares ownership, not automatic
thread safety. Do not add unsafe Send/Sync or move a non-Send future into a spawned
task to silence the compiler.

## Approach and alternatives

Proposed first implementation: a **fixture-scoped full-scan TableProvider** that
opens/fully decodes the accepted small source during scan planning, enforces an
explicit actual-row/byte ceiling, wraps owned Arrow batches in MemTable and delegates
its physical plan. Keep one partition. Report all filter pushdown Unsupported;
DataFusion retains exact filtering. Do not manually evaluate SQL in Rust.

This deliberately materializes all decoded source rows before the delegated plan
runs. Bounded reader batches do not make total query memory bounded. Proposed
initial ceiling: at most 10,000 decoded rows and a separately accepted byte budget
computed from actual buffers; enforce while reading, not just from header claims.
Finalize the numbers here. The five-row correctness fixture is far below them.
Synchronous reading during async planning can block its runtime worker; accept this
only for this explicitly capped local prototype, document the stage, and do not
claim cancellation responsiveness or concurrent large-source suitability.

Alternatives: loading into the existing helper without a provider is smaller but
would not establish the provider/pushdown boundary needed next. A deferred custom
ExecutionPlan and bounded blocking worker could improve lifecycle/scaling, but
introduces stream ownership, cancellation and concurrency responsibilities. Adopt
that route only through a revised bounded assignment if the capped route cannot
satisfy the actual next need. No general streaming framework or service is implied.

## Sketches — interfaces and lifetimes to settle

```text
LocalPointTable { source identity/path, declared schema, coordinate metadata,
                  accepted materialization ceiling }
schema() -> all four source fields
supports_filters_pushdown(filters) -> Unsupported for each input filter
scan(session, projection, filters, limit)
  -> bounded actual-row/byte load of full source
  -> owned batches -> MemTable physical plan with requested projection
```

This is conceptual, not a complete trait implementation. Store a source descriptor
in the provider, not a mutable decoder cursor shared by concurrent scans. Each scan
owns its reader. A local synchronous helper can finish decoding before the await
that delegates to MemTable, so borrowed/non-Send decoder state need not escape;
prove this with the selected concrete types rather than assuming it.

Ignore the scan limit initially rather than stopping early before residual filters.
Preserve projection ordering and zero-column row counts through the engine's own
projection machinery. Decide source identity policy: test/demo sources are
explicitly immutable; a path or matching mtime alone does not establish an atomic
snapshot against concurrent mutation. Reject detected change; document remaining
snapshot limitations without building a content-addressed store.

## Human assessment route and hints

First annotate the existing helper. Then draw provider → reader → owned batches
→ delegated plan → residual filter → aggregate. Place the memory ceiling and each
error on that drawing. Only then choose concrete signatures/files: proposed
`src/source.rs`, a small shared query setup extraction if justified, and focused
provider tests. Avoid duplicating the fixed SQL/parameter-order knowledge.

If stuck on async syntax, compare a future that owns its input with one retaining
`&mut reader` across await. If stuck on lifetime errors, ask which future has to
outlive which local table wrapper. The answer may be to return an owned plan after
awaiting delegation, not to make everything static or clone the whole source twice.
A compile-only probe belongs to this lesson only after its build scope is accepted.

## Subtasks (Phase 2 checklist)

| # | Assessment | Result |
|---|---|---|
| 1 | Installed trait/reader ownership worksheet | Version-specific signatures and Send/lifetime explanation. |
| 2 | Capped eager versus deferred plan decision | Memory/execution stage, ceiling enforcement and blocking limitation explicit. |
| 3 | Metadata/request/query reuse design | No CRS guess, SQL duplication or source-contract regression. |
| 4 | Setup/dependency/resource plan | Any async-trait/Tokio/import changes inspected and accepted, not presumed free. |

## Acceptance criteria

A concrete compile-feasible route, explicit full-scan/limit/projection behavior,
accepted materialization budgets, known source-identity limitations, and an
independent fixture-based test matrix. Human acceptance precedes 005b. No executed
provider capability is claimed merely because trait source was read.

## Out of scope

Provider implementation before acceptance, pruning, arbitrary public SQL, remote
sources, unsafe thread-safety assertions and a general task/channel framework.

## Assumptions and handoff

The original assignment was drafted against context revision
`d05055fdd96f62f936abc415759061b62d869af6`. The execution assessment below
supersedes its provisional decisions using the integrated actual reader.
Assignment approval does not imply acceptance of the completed assessment. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Execution assessment — 2026-12-11

This is the concrete assessment result for review, not an executed provider.
Context: `04fa82b082b971536ca150969be84767ac663603`, after local integration of
004 and creation of this bundle branch. No production Rust or manifest edits.

### Installed API and ownership worksheet

Source root: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.
These are inspected installed sources, not assumptions from latest documentation.

| Boundary | Actual source / selected use |
|---|---|
| Provider trait | `datafusion-session-56.0.0/src/table.rs:42`: `Any + Debug + Sync + Send`; required `schema`, `table_type`, `scan`. No required `as_any` method in this version. |
| Scan | Same file, line 180: `async fn scan(&self, state: &dyn Session, projection: Option<&[usize]>, filters: &[Expr], limit: Option<usize>) -> Result<Arc<dyn ExecutionPlan>>`, transformed by async-trait. Structured scan defaults delegate to it. |
| Filter contract | Same file, line 341: default returns one `Unsupported` per filter. Keep that default; test it. No exact statistics, sort order, skip or filter support advertised. |
| Delegation | `datafusion-catalog-56.0.0/src/memory/table.rs:185,283`: boxed Send future implementation and `scan_inner`; clones batch handles into `MemorySourceConfig`, passes projection, ignores filter/limit. One input partition remains one source partition. |
| Reader | `las-0.11.2/src/reader/mod.rs:72,144`: `Reader` stores `Box<dyn ReadPoints>`; `ReadPoints` has no Send/Sync supertraits. Thus the concrete reader cannot be stored in this shared provider or retained across a Send await. Constructor input Send/Sync bounds do not restore erased guarantees. |
| Adapter output | `reader.rs:158,163,175`: owned `SchemaRef`, cloned `CoordinateMetadata`, `Result<Option<RecordBatch>>`; four owned arrays. No borrowed decoder columns escape. |
| Arrow accounting | Locked `arrow-array` 60.2.0, `src/record_batch.rs:791`: `get_array_memory_size()` sums column memory sizes. It can overcount shared buffers; it does not measure whole-process usage. |

Use the installed MemTable's explicit boxed-future method shape, expressed with
`std::pin::Pin<Box<dyn std::future::Future<Output = Result<Arc<dyn ExecutionPlan>>> + Send + 'async_trait>>`.
Copy its four input lifetimes and `where 'lifeN: 'async_trait, Self: 'async_trait`
bounds in 005b. This avoids adding async-trait or futures as a direct dependency
solely for syntax. Required imports are available through `datafusion::{catalog,
logical_expr, physical_plan, error}` and std; `Session` is re-exported by catalog.
Retain compiler validation as an explicit 005b criterion. This lesson did not
compile a speculative provider or promise a tested trait implementation.

The future body calls a **synchronous** private loader, obtains owned batches,
constructs the local MemTable, then awaits that table's scan. The reader is a
local inside the loader and has been dropped when the loader returns. Fields
captured by the async body are Send-compatible descriptors, Arrow values and the
borrowed session/projection; `&self` requires the provider's Sync guarantee.
The local MemTable remains alive through delegation; the returned Arc owns its
physical plan. No unsafe implementation, thread spawn, runtime or channel.

### Concrete component and execution contract

Proposed files become the review contract: `src/source.rs` and child
`src/source/tests.rs`, exported as `pub mod source` in `src/lib.rs` in **005b**.
`LocalPointTable::open(path)` validates a source through `LocalPointReader::open`,
clones schema/metadata, records a filesystem stamp, and drops the reader. It does
not materialize point rows at construction. Its immutable fields are path,
schema, coordinate metadata and stamp; no decoder, cursor or batch cache. A
manual Debug implementation should summarize safe shape/count information rather
than dump a source path or opaque VLR bytes. `metadata()` borrows the preserved
coordinate record. Constructor/open errors remain explicit.

Each **polled scan future during physical planning** opens a fresh reader and
fully loads that accepted source in file order. Completion of `scan` returns a
MemTable plan over one partition; physical execution consumes owned arrays after
the reader closes. Registration alone does not perform this scan. Optimizer
elimination (for example LIMIT 0) can avoid scanning; there is no promise every
SQL statement touches the file or detects all source errors.

| Policy | Selected review contract |
|---|---|
| Format/source | Inherit 004 exactly: regular local file <=1 MiB, uncompressed LAS 1.4 format 6, no extra bytes/EVLR/COPC. No new source format or source acquisition. |
| Per-call rows | Loader requests at most 1024 via the existing reader. No shared mutable cursor; repeated scans reopen at row zero. |
| Retained load ceilings | At most **10,000 actual decoded rows** and **1,048,576 accounted Arrow bytes**, independently. Named module constants; private test-only lower budgets, no public option to raise ceilings. |
| Enforcement | Checked addition of actual `num_rows()` and `get_array_memory_size()` after each batch, before retaining it. Exceeding either ceiling or counter overflow returns `ResourcesExhausted`; discard the entire load. Header count may reject early but never substitutes for actual accounting. Equality with a ceiling is allowed. |
| Memory limits | Byte ceiling covers summed retained batch column accounting, before projection. One newly decoded batch plus LAS scratch/metadata can exist before rejection. Schema/container/allocator overhead, MemTable/DataFusion intermediates and simultaneous scans are outside that ceiling. No hard RSS, total runtime, global concurrency or cancellation bound is claimed. |
| Predicates/limits | All filter pushdown Unsupported. Delegate with no applied filters and limit None. Ignore requested scan limit; SQL retains its residual predicate and final limit. No early raw-row truncation. |
| Projection/empty | Pass requested indices to MemTable unchanged. Keep full source schema; one empty partition for zero-point files. Test z/x reorder and zero-column row count through real engine execution. |
| Completion | Only clean reader EOF yields a plan; open/decode/cap/change errors propagate. Previously loaded batches never produce a successful partial plan. |

Full scan means the accepted reader's declared rows; it does not strengthen 004's
LAS structural-validation/underdeclared-count guarantees.

This caps a small reference integration, not a production execution framework.
Synchronous I/O during async planning blocks its polling worker until the loader
returns; no cancellation responsiveness claim. Custom deferred ExecutionPlan,
blocking worker, caching and global budgets remain separate scoped work.

### Source identity and native-coordinate request policy

Only explicitly controlled immutable synthetic sources are in scope. Record file
length and fallible `modified()` time at construction; compare before and after
opening/decoding and compare newly opened coordinate metadata/schema against the
registered description. Reject a detected mismatch as Execution, with no cached
prefix or automatic retry. A failed metadata read remains an error, not an absent
stamp accepted by default. Test deterministic length changes and format/metadata
changes; do not depend on sleeps or subsecond timestamp resolution.

A path/length/mtime comparison is **change detection, not atomic snapshot proof**.
Same-size replacement with preserved timestamps, modification during a check/open
race and undetected in-place mutations remain outside the guarantee. A stronger
snapshot would need separately scoped handle/content identity work. The immutable
source precondition remains mandatory. No retained file is rewritten or copied
merely to query it.

No coordinate transformation or unit assumption is added. Metadata retains raw
VLRs, scales/offsets already applied once, and honest unknown CRS/units. For 005c,
`query_filtered_source(Arc<LocalPointTable>, Bounds3D, u8)` is the planned public
entry, returning the existing `Result<Vec<RecordBatch>>`. Taking a shared provider handle lets the caller retain a cloned Arc for
`metadata()` inspection and lets registration reuse the same descriptor; document bounds and
mean Z in that source's native frame. The existing in-memory API keeps its
synthetic-metre contract. Unknown CRS does not mean EPSG:4326.

In **005c**, extract private bounds/schema validation and one fixed registered-table
aggregate helper in `query.rs`. Keep the seven typed parameter bindings and SQL in
one authoritative helper. Validate bounds before source scan work; leave existing
public APIs and examples working. Do not publish a generic SQL runner. Move this
substantially touched module's existing tests to `src/query/tests.rs` at that
point under the testing rule; no unrelated migration now. `examples/file_query.rs`
is the proposed explicit-path demonstration after 005b acceptance.

### Independent verification plan and setup

| Lesson | Required meaningful checks |
|---|---|
| 005b | Five rows exactly and duplicates retained; batches 1/2/1024; zero-point schema; z/x projection; zero-column count 5; repeated independent scans; plan output survives reader closure; one partition; Unsupported per filter. |
| 005b failures | Missing/unsupported/truncated sources; truncation after a valid prefix; actual row cap 4 versus five records; byte cap below measured retained arrays; exact cap equality; detected source stamp/metadata change. Each error yields no successful plan, including small requested limit. |
| 005c | Existing in-memory regressions and independent 004a arithmetic: full count 5/mean 101; main box class 2 count 3/mean 302/3; wider box count 4/mean 100.75; class 3 count 1/mean 102; disjoint/empty count 0/null. Absolute error <=1e-12 source Z units only for the tiny nonbinary mean. |
| 005c boundaries | Field names/types/null semantics, invalid/nonfinite bounds before source work, error propagation and native metadata visibility; typed parameters retain endpoint/class order. |

Test budgets are private implementation details used to force rejection with tiny
fixtures; they do not authorize decoding large datasets. Reuse original generated
LAS recipe/hand arithmetic in task-owned temporary files, not retained surveys.
Use collision-safe create-new temporary names for new tests. No fixture binaries
are to be versioned. Runtime Send/ownership and real projection must be verified
in 005b, not inferred from this worksheet.

Existing versions/features remain DataFusion 56.0.0 (Apache-2.0, sql feature,
defaults off), las 0.11.2 (MIT, defaults off), locked Arrow 60.2.0 and dev-only
Tokio 1.54.1. No dependency additions, feature changes or downloads proposed.
Use existing Cargo registry (~208 MiB) and package target (~5.8 GiB); observed free
disk ~157 GiB. Retain two jobs, 12 GiB starting/3 GiB stop thresholds, <=6 GiB
target growth and <=2 GiB cache growth; these are disk budgets, not memory limits.
Future compilation costs remain unmeasured; stop on missing offline dependencies
or material new requirements instead of installing silently.

005b/005c verification: `cargo test --manifest-path rust/spatial-core/Cargo.toml
--lib --locked --offline --jobs 2`, scoped changed-file rustfmt and library Clippy;
run only affected examples as introduced. The existing reader-example tests need
`--test-threads=1` until the separately tracked temporary-helper issue is fixed.
No new tool, benchmark, runtime, Docker or Apple container setup is needed here.

## Lesson 005a retrospective (Phase 3 — review)

### Outcome and ownership

The human approved/delegated this assignment after accepting 004c, and explicitly
authorized the prerequisite merge/new branch. The agent inspected actual reader,
query and installed dependency source and completed the contract above. No human
implementation attempt was made. [005a walkthrough](005a_walkthrough.md) explains
the decisions and ownership model. No provider or file-backed query is delivered.

### Acceptance rubric

| Criterion | Actual evidence / state |
|---|---|
| Concrete feasible route | Installed trait, manual boxed future and MemTable source reviewed; compiler/runtime proof deferred to 005b. |
| Execution/resource policy | Synchronous eager scan, 10,000 rows/1 MiB accounted arrays, one partition, transient/global memory gaps explicit. |
| Metadata/query reuse | Native coordinates, source stamp limits, explicit provider query input and private fixed-query extraction specified. |
| Setup/test plan | Existing dependencies/features only; independent fixture cases and scoped offline checks defined. |
| Human result acceptance | Explicitly accepted 2026-12-11 after reading the walkthrough; human separately approved/delegated 005b. |

### Verification and limits

On 2026-12-11, inspected baseline `04fa82b082b971536ca150969be84767ac663603`
plus this documentation-only diff; unrelated refresher edit preserved. macOS ARM64,
Rust/Cargo 1.98.1. Installed source inspection is the assessment evidence; no new
compile probe/provider implementation was created. The pre-integration tests and
parallel-helper failure/serial resolution are preserved in the
[004c addendum](../004_local_reader/004c_reader_verification_and_handoff.md#human-acceptance-and-integration--2026-12-11).
Final documentation checks passed: 125 local Markdown link/heading targets resolve,
`git diff --check` is clean, and the refreshed repository map passes
`tools/.venv/bin/python tools/repo_map.py --check`.
No new runtime test claims, installation, generated dataset, real-source access,
benchmark, commit or push. Local Beacon recall returned no matching memory after
the instructed approved local database retry; uploads stayed off.

Online primary Rust Send/Arc docs support the teaching concepts; online docs.rs
56.0.0 pages were unavailable, so exact API claims use installed 56.0.0 source.
The human subsequently read the walkthrough and explicitly accepted completed
005a on 2026-12-11, then approved/delegated 005b. This grants the 005a ready label
and its dependency gate. See [005b](005b_full_scan_table_provider.md) for the actual
implementation and compiler/runtime evidence; original assessment evidence above
remains source-based.
