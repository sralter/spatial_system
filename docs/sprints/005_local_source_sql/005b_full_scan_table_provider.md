# Lesson 005b — Register a capped full-scan source with DataFusion

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-11T15:22:58Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 005b ready” — not granted

**Requires:** Explicit human acceptance of 005a.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working bundle branch / target:** `feature/005-local-source-sql` → `main`, created from integrated `main` on 2026-12-11. This lesson remains unassigned.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

The completed [005a assessment](005a_provider_execution_contract.md#execution-assessment--2026-12-11)
now specifies the proposed concrete execution/metadata/budget contract. Its result
acceptance remains pending; consult it before assigning this dependent lesson.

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

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005b ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 005b retrospective (Phase 3 — review)

**Not started.**
