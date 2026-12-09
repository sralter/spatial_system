# Lesson 004b — Decode owned Arrow batches without losing rows

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T22:29:36Z

> **Sprint:** 004 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 004b ready” — not granted

**Requires:** Explicit human acceptance of 004a.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/004-local-reader` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

## Objective

Implement only the accepted reader-to-Arrow boundary and its basic row/batch tests.
Keep the synchronous reader usable without SQL or a Tokio runtime.

**Done when:** Accepted fixture rows decode once, remain owned after reader buffers
advance, preserve duplicates and arrive in bounded batches with explicit EOF/errors.

## Why this lesson exists

A decoder's point record and an Arrow column are different representations. The
adapter transposes a bounded sequence of rows into four arrays, preserving meaning.
It is not a query engine, a deduplicator or a coordinate transformation service.

## Context walkthrough — the implementation reading path

First re-read the accepted worksheet and [fixture](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic).
Then trace `PointCloudGenerator::next_batch` in
[point_cloud.rs](../../../rust/spatial-core/src/tools/point_cloud.rs): identify
validation before progress, bounded row count, separate XYZ/class arrays and the
final RecordBatch construction. Reuse that style, not its RNG or fixed coordinate
mapping. Reader state replaces RNG state; decoding failures introduce a new branch.

Proposed files are `rust/spatial-core/src/reader.rs` (adapter and focused tests),
`src/lib.rs` (module export), and only the manifest/lockfile edits accepted in 004a.
These files are proposed; do not create placeholder reader frameworks. Recheck
callers/exports at execution time. Existing query/generator tests remain intact.

A library may expose owned points, borrowed views, a record iterator, or reusable
slabs. Write down which exact selected API is used. Borrowed views cannot be
stored in a returned RecordBatch after the slab is refilled. Start by copying the
four required values into owned arrays; optimizing that copy is not this lesson.

## 004a assessment reconciliation — pending acceptance

Use the [concrete 004a contract](004a_reader_and_fixture_contract.md#source-assessment-and-proposed-implementation-contract--2026-12-09)
when accepted: las-rs 0.11.2 with no default/compression features; exactly tiny
uncompressed LAS 1.4 format 6, no extra bytes/EVLRs, 1 MiB source cap; raw-header
preflight before high-level opening; `read_points(B)` and borrowed XYZ/class column
iterators copied into owned Arrow arrays. Preserve every class byte, including 12,
without higher-level `Point` normalization. The matrix fixes metadata/error/state
behavior and request range 1..=1024. It supersedes exploratory point-loop sketches.
No acceptance, installation or implementation of this lesson is recorded here.

## Approach and alternatives

Use one mutable reader, one declared schema and one per-call bounded accumulation.
The adapter returns all supported source rows, not only the rows inside a future
query box. It must not apply classification semantics beyond preserving the code.
No collecting the whole source inside `next_batch`, and no per-record RecordBatch.

A row-oriented loop is easiest to inspect for a five-row source. A block/column
reader could avoid intermediate Point objects, but only adopt it if it preserves
ownership/error clarity and the agreed API supports it. No zero-copy claim is
needed. Avoid cloning entire decoded chunks to satisfy unexplained lifetimes.

At the external boundary, check decoded XYZ finiteness and accepted class
conversion while building arrays. A decode error in the middle of a requested
batch must return error, not quietly emit a successful prefix and later report
clean EOF. Proposed post-error lifecycle: the reader becomes failed; further
requests report failure. Finalize the exact behavior with 004a if it differs.
Do not promise rollback/retry of arbitrary decoder state.

## Sketches — control flow to complete yourself

```text
next_batch(B):
  reject zero/over-budget B before reading or allocating
  if permanently failed: return the recorded failure category
  if clean EOF: return None
  prepare bounded owned columns
  repeat until B rows or clean EOF:
    obtain next decoded record  // distinguish record / EOF / failure
    validate the agreed row preconditions
    append x, y, z and class together
  if no rows and EOF: return None
  construct batch with all four arrays and declared schema
```

This is pseudocode, not a library-specific implementation. In Rust, be alert to
`Result<Option<T>>` versus `Iterator<Item = Result<T>>`: the placement of error
and EOF cases differs. Write their three-case match on paper before coding. `?`
propagates an error; it does not automatically mark your adapter failed, so make
that state transition explicit if the accepted lifecycle requires it.

For total rows N=5 and requested B=2, expected batch lengths are **2,2,1**, followed
by None. Requests B=10 yield one five-row batch. Repeated positive calls after EOF
remain None. A zero-point source still has the four-field schema. Do not return
an infinite sequence of zero-row batches.

## Human implementation sequence and progressive hints

1. Implement opening and schema/metadata access only. Compile that small boundary
   using the accepted offline/setup commands. Do not write the row loop yet.
2. Encode the five known rows with the accepted fixture helper in test code;
   assert one decoded row before building four columns. Read row E's 1002.25 value
   directly. A value such as 1250.5625 suggests scale/offset was applied twice.
3. Implement one batch and compare every row to the table, including B and C.
4. Add the loop/exhaustion cases and compare one-batch versus split outputs as a
   sequence or multiset according to the accepted decoder ordering contract.
5. Add row-validation/failure behavior, leaving metadata edge coverage to 004c.

If the borrow checker complains, identify who owns each buffer rather than adding
`clone` everywhere. If array lengths differ, ensure the record is fully validated
before any of its fields are appended. If a fixture round-trip differs, inspect
writer quantization before changing expected coordinates to match observed output.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Accepted dependency setup and exported adapter | Manifest/lockfile diff reviewed; no unrelated features/upgrades. |
| 2 | Owned columns and bounded per-call decoding | Five exact rows, duplicate preservation, 2/2/1 batching. |
| 3 | Empty/EOF/invalid-size lifecycle | Typed zero source, repeated EOF, zero size before/after EOF and over-budget requests. |
| 4 | Record/decode errors remain explicit | No silently successful partial batch; accepted post-error state. |

## Acceptance criteria

| Behavior | Independent check |
|---|---|
| Scale/offset applied once, class preserved | Exact five-row table from 004a, not values generated by our adapter. |
| Bounded batches and correct total | Sum batch lengths = 5; each length <= requested positive size. |
| Ownership is safe | A retained earlier batch still has its values after subsequent reads/reader drop. |
| Empty differs from failure | Valid empty returns None with schema; invalid/corrupt input returns the accepted error. |
| Existing capability intact | Scoped existing/new library tests and formatting; explicit targets only. |

## Out of scope

SQL/provider work, compression or formats not accepted in 004a, asynchronous
background workers, parallel decoding, full-file caching and performance tuning.

## Assumptions and handoff

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 004b ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 004b retrospective (Phase 3 — review)

**Not started.**
