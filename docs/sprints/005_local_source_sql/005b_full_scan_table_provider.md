# Lesson 005b — Register a capped full-scan source with DataFusion

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-14T21:11:45Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — human-accepted 2026-12-14 · **Handoff:** “Lesson 005b ready” — granted

**Requires:** Explicit human acceptance of 005a — satisfied 2026-12-11.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working bundle branch / target:** `feature/005-local-source-sql` → `main`, created from integrated `main` on 2026-12-11. Execution context: `3786d7cb4c735a3597c561a94c2e96141d12677f` plus this scoped diff.
**Ownership:** Human confirmed reading/accepting the 005a walkthrough and approving the 005b assignment on 2026-12-11, and explicitly requested 005b execution. Agent implements this provider, checks and teaching companion; human reviews the result.

The completed [005a assessment](005a_provider_execution_contract.md#execution-assessment--2026-12-11)
specifies the concrete execution/metadata/budget contract accepted on 2026-12-11.
The preparation below records the assignment; the retrospective records actual execution.

## Objective

Implement the accepted local TableProvider and its basic scan semantics, without
changing query meaning or pretending full materialization is streaming.

**Done when:** DataFusion can obtain the declared schema and an owned projected
physical plan from the local reader; repeat scans preserve rows and failures.

## Why this lesson exists

This is the first component that connects filesystem/decoder lifecycle to SQL
execution machinery. Keeping it small lets you inspect where I/O, copying and
memory ownership occur before optimizing anything.

## Context walkthrough — follow the two existing boundaries

Read the actual Sprint 004 constructor/next_batch contract and 005a's accepted
execution drawing. Then read installed `MemTable::scan_inner`: the planning
context's implementation builds memory-source configuration and delegates an
execution plan; our code need not reimplement physical Arrow projection.
Look at provider `schema`, `table_type` and filter-support signatures in the exact
selected DataFusion release. Obtain boilerplate from that version's source/examples,
then remove unrelated insert/update/statistics behavior.

Proposed `src/source.rs` owns the source descriptor/provider and scan-specific
loader, with a module export in `src/lib.rs`. Only extract a shared helper when
source and query really share one responsibility. Do not turn every operation into
a generic trait or introduce a format registry for one reader.

## Approach and alternatives

Implement the accepted capped full scan first. Open one reader per scan, read
positive-size batches, validate actual accumulated counts/buffer sizes against the
accepted ceiling, then delegate to MemTable. Keep the empty declared schema even
if there are no batches. Do not cache a partially successful load after an error.

The provider advertises no exact filter support. Returning Unsupported leaves the
filter above the scan; receiving an empty filter list can therefore be correct.
It is not proof that SQL lost its predicate. Keep the declared table schema
complete; return scan batches in the requested projected schema/order, using
DataFusion's delegation. Projected scans can legitimately omit x/y/class when
not needed by the enclosing plan.

Never treat the supplied scan limit as permission to decode only that many raw
rows while a residual filter still needs evaluation. Ignoring it is conservative
for this prototype; its eventual enforcement remains with DataFusion. Similarly,
do not advertise a sort order or exact statistics from a header unless actually
supported and required. Unverified optimizer promises can change query results.

## Sketches — implement one layer at a time

```text
load_owned_batches(source, budget):
  open a fresh reader
  read each bounded batch
  check actual accumulated rows and byte budget before retaining it
  on any error: discard this load and return error
  on clean EOF: return declared schema + owned batches

scan(...):
  load using accepted execution policy
  construct one-partition MemTable
  ask that table for the requested projected plan
  return the owned plan, not a borrow into a local decoder
```

The pseudocode intentionally leaves exact trait syntax to the accepted source
worksheet. For a trait method returning a fallible future, keep types visible
until it compiles; adding `Box::pin` or an async-trait attribute by rote is not a
substitute for knowing which return type the trait requires.

Projection exercise: the source fields are x,y,z,class. A requested projection
`[2,0]` must yield z then x. A zero-column projection must retain row count for
`COUNT(*)`; an Arrow batch is not defined solely by the number of visible arrays.
Delegate that case to the established engine implementation and test it at the SQL
boundary rather than inventing fake point columns.

## Human implementation route and progressive hints

1. Build the provider struct and schema/type methods; register it in a small test
   SessionContext. Do not add the application query wrapper yet.
2. Implement the loader using accepted reader batches; assert actual total 5.
3. Delegate an unprojected scan; then add projected and empty-source checks.
4. Repeat the same registered table's query. It must open a fresh source state,
   not resume a cursor already at EOF from the first scan.
5. Add ceiling and failure cases. Use a deliberately low row cap against the
   five-row source; the answer must be an error, not a count for the retained prefix.

If a future is non-Send, isolate the reader's lifetime and inspect all captures.
If values change with projection, trace projected field indices against the table
schema rather than assuming x is always output column zero. If a test only checks
that registration succeeds, it has not checked scan execution or lifetime safety.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Provider/schema/ownership implementation | Version-correct compile and registration. |
| 2 | Full-scan loader and MemTable delegation | Five source records preserved, one partition, no silent sampling. |
| 3 | Projection/empty/repeat behavior | z/x projection, count-only query, typed emptiness and fresh repeated scans. |
| 4 | Error/budget handling | Mid-source failure and low-cap rejection propagate; no successful prefix. |

## Acceptance criteria

Each scan reads all accepted source rows within the explicit prototype ceiling;
owned results survive reader closure; projection order and row count are correct;
filter support stays Unsupported; repeated scans are independent; row/byte ceiling
and reader failures remain errors. Run scoped library/format/lint checks agreed
in 005a and record exact command/revision context. No throughput claim.

## Out of scope

Application query API refactoring beyond necessary registration, pushed predicates,
custom execution operators, concurrent readers, caching and early limit pushdown.

## Assumptions and handoff

The original draft used context revision
`d05055fdd96f62f936abc415759061b62d869af6`. Execution rechecked the actual accepted
reader and installed APIs at `3786d7cb4c735a3597c561a94c2e96141d12677f`.
Implementation and checks are recorded below; human acceptance of this result
is still pending. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005b ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 005b retrospective (Phase 3 — review)

### Outcome and ownership

Implemented `LocalPointTable` in [source.rs](../../../rust/spatial-core/src/source.rs),
exported through `src/lib.rs`, with fourteen child-file
[provider tests](../../../rust/spatial-core/src/source/tests.rs). The human waived
a solo implementation attempt by explicitly delegating 005b after accepting 005a.
The [005b teaching walkthrough](005b_walkthrough.md) explains the code and the
human's engine-practice/Zax question. No query.rs refactor, file-query entry or
example is added; those remain 005c. No dependency/feature/lockfile changes.

The immutable provider stores path, schema, coordinate metadata and length/mtime.
Construction validates the header without reading points. Each polled scan loads
fresh declared rows in synchronous reader batches, checks actual accumulated rows
and array memory, rejects detected source/metadata changes, then delegates a
one-partition projected MemTable plan. Defaults advertise Unsupported for every
predicate; requested scan limits are ignored. No decoder crosses await or lives
inside the shared provider. Debug output omits paths and raw VLR content.

### Acceptance evidence

| Criterion | Actual evidence |
|---|---|
| Owned full scan | `full_load_preserves_rows_batches_metadata_and_source`: all four columns equal independent 004a rows, including B/C duplicates; sizes 1/2/1024 yield 1/1/1/1/1, 2/2/1, 5; metadata retained and bytes unchanged. |
| Projection/ownership | `delegated_projection_plan_outlives_provider_and_source`: z/x order, all five rows despite scan limit 1, one partition, collection succeeds after dropping provider and deleting its task-owned source. |
| Zero columns/empty | `zero_column_projection_preserves_five_rows_and_invalid_projection_errors`; `zero_point_table_keeps_typed_schema_and_empty_partition`: count-only row counts survive; invalid projection errors; empty typed scan has one partition and SQL count 0/null AVG. |
| Repeat/filter/limit | `every_filter_is_unsupported`; `real_sql_repeats_count_and_residual_filter_with_limit`: two independent count 5 scans; late matching X=1002 survives residual filter/order/limit. |
| Ceilings/completeness | `actual_row_and_array_byte_ceilings_reject_prefix_and_allow_equality`: lower private caps reject rows/bytes, equality allowed and retry restarts. `production_row_ceiling_cannot_be_bypassed_by_projection_or_limit`: actual 10,001-row synthetic input (<1 MiB) errors even with zero-column projection and limit 1. |
| Errors/change detection | Missing/malformed/unsupported input, read-time truncation after a potential good prefix, changed length, removed source and changed native metadata under deliberately restored length/mtime all remain errors. No successful partial plan. |
| Ordinary engine composition | `grouping_and_join_keep_sql_duplicate_semantics`: class groups 4/1 and independently derived self-join count 7. `engine_discovery_and_explain_preserve_the_provider_contract`: four ordered information_schema columns and retained FilterExec in EXPLAIN. These are small interoperability checks, not SQL/client certification. |

### Verification and resource observations — 2026-12-11

Baseline `3786d7cb4c735a3597c561a94c2e96141d12677f`, initially clean working tree,
plus the scoped provider/module/tests/docs/map changes. macOS ARM64 (Darwin),
Rust/Cargo 1.98.1, existing DataFusion 56.0.0/las 0.11.2/Arrow 60.2.0/Tokio 1.54.1.
Sources and build artifacts use the existing Cargo registry and package target.

| Command/check | Result |
|---|---|
| `cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2` | First pass: 46/46 (12 provider tests). After adding group/join/discovery/EXPLAIN cases: **48/48**, including 14 provider tests. Final test runtime 0.22 s; compilation 10.42 s reported by Cargo. |
| `cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --tests --locked --offline --jobs 2 -- -D warnings` | Passed before and after the additional SQL checks. |
| `rustfmt --edition 2024 --config skip_children=true --check rust/spatial-core/src/lib.rs rust/spatial-core/src/source.rs rust/spatial-core/src/source/tests.rs` | Passed; no historical/coursework formatting. |

Final documentation checks passed: 142 local Markdown link/heading targets
resolve; the refreshed repository map passes its freshness check with no parse
warnings; `git diff --check` is clean. No `.gitignore` or policy-rule change.

The existing macOS linker warning remains: oversized `__eh_frame` may affect
exception unwinding performance. No failing provider check, unsafe Send/Sync,
installation, new environment or download. Local Beacon memory lookup returned no
match after the instructed approved SQLite retry; uploads stayed off.

Observed target footprint grew from 6,025,248 to 6,042,052 KiB (+16,804 KiB,
approximately 16.4 MiB); Cargo registry stayed 213,452 KiB. Free disk remained
157 GiB rounded. These observations are within the accepted disk envelope; they
are not peak RAM measurements or a benchmark.

Fixtures were generated only in collision-safe task-owned OS temporary directories
and cleaned by their owners; the largest boundary fixture has 10,001 identical
synthetic points (about 300 KB). The deliberate mutation tests modify only their
own disposable inputs to challenge the immutable-source precondition. No retained
survey/demo data was read or modified, and no dataset binary is versioned.

### Engine practices and next review

The bounded source/document check confirms the accepted DataFusion extension
architecture is appropriate; it does not establish feature parity with Zax or
another engine. DataFusion recommends deferred row production during execution.
This accepted eager loader is explicitly a correctness reference and deviates from
that production execution recommendation. The
[walkthrough assessment](005b_walkthrough.md#how-this-fits-standard-sql-engine-practice)
explains dialect versus client protocol, inherited relational semantics and
remaining completion gates. Those follow-ups are recorded in the
[backlog](../backlog.md#engine-compatibility-checkpoint--2026-12-11), not silently
implemented here.

No large-source streaming, cancellation/global memory enforcement, complete LAS
validation, atomic snapshot proof, arbitrary public SQL, remote endpoint,
PostgreSQL/Flight SQL compatibility, SQL conformance suite, real-data performance
or cross-platform result is claimed. Existing reader-example/helper behavior is
unchanged; its known parallel temporary-name issue remains deferred. Those
examples were not rerun because they were untouched and provider integration is
covered by the library suite.

At the original implementation checkpoint, human result acceptance was pending;
no commit, push, merge or later lesson implementation was performed in that pass.

### Human acceptance — 2026-12-14

The human explicitly approved completed 005b, approved the 005c assignment, and
waived their implementation attempt/delegated 005c. This grants the 005b ready
label and its dependency gate. [005c](005c_file_query_contract.md) records the
subsequent query implementation; prior 005b evidence above remains historical.
