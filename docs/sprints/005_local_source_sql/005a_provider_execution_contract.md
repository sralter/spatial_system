# Lesson 005a — Choose the full-scan provider and execution boundary

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-10T16:23:08Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 005a ready” — not granted

**Requires:** Accepted Sprint 004 and review of this draft.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/005-local-source-sql` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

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
now records actual `LocalPointReader` APIs, native-coordinate metadata and error
limits. Its result/final Sprint 004 acceptance is pending; this draft remains
unassigned. Revalidate the actual reader at 005a kickoff.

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

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 005a retrospective (Phase 3 — review)

**Not started.**
