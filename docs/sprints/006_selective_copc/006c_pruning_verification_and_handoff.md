# Lesson 006c — Prove full-scan equivalence and explain skipped work

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-16T23:23:27Z

> **Sprint:** 006 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment, refreshed from accepted 006a on 2026-12-16 · **Handoff:** “Lesson 006c ready” — not granted

**Requires:** Explicit human acceptance of 006b.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/006-selective-copc` → `main` (exists; created from `main` at `7b14fd8`).
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

## Objective

Establish that selective COPC execution preserves exact results and demonstrably
avoids some accepted candidate work, then hand off to measurement.

**Done when:** Real-file and edge-case evidence, independent expectations, residual
behavior, work counters and human Sprint 006 acceptance are recorded.

## Why this lesson exists

Equal aggregate results on one box can hide omitted/duplicated records. A selective
plan can also perform the same physical reads despite displaying a filter. This
handoff checks both correctness and the narrower claim that some candidate work
was actually skipped; timing advantages belong to Sprint 007.

## Context walkthrough — review three sources of evidence

Read the accepted fixture v1 recipe and identity, and its independent row and
query tables ([006a §7](006a_copc_selection_contract.md#7-fixture-v1-and-independent-expectations)); then
read the full-scan reference path; finally read the selective adapter and provider's
filter-support result. Do not take agreement between two paths sharing a decoder
as independent proof of every decoder behavior. The analytic fixture is essential,
and the project's `las 0.11` + `laz` full scan is the accepted independent decoder
(ADR 0003).

006a already inspected copc-rs 0.5.0's all-level traversal and node test
(`reader.rs`); recheck only if the version changed, and confirm 006b calls
`LodSelection::All`. Confirm current code does
not use a display-resolution helper, maximum-level shortcut or point cap as an
analytical success mode. Review every “Exact” return; the accepted first adapter
should retain Inexact spatial selection and an exact residual.

## Approach and alternatives

Build a criterion-to-case matrix, reusing 006b's tests. Cover ordinary/disjoint/
whole-source boxes, touching faces, a point-sized box, another class (6),
duplicates (a1/a2), unsupported expression shapes and an actual read failure.
Fixture v1 has a point on one shared face only (f1 at x = 1008); the other five
faces need either synthetic node-test cases or a reviewed fixture v2, decided at
assignment. Include a bound that is not a multiple of the 0.25 scale to exercise
raw rounding.

For the tiny known dataset, compare row occurrences as a multiset where ordering
is not promised, then compare count and mean. Sorting for this test is acceptable;
adding a production sort to hide lost/duplicated scan rows is not. Use coordinate
bit patterns or the accepted exact/tolerance contract when making the test key.
No arbitrary row identifier needs to be added to the engine schema.

Run a deliberately selective case where the inspected fixture actually contains
irrelevant point-bearing candidates, and a whole-source case that should retain
all candidates. A no-match query can still read metadata/hierarchy pages. Report
“zero point chunks selected” separately from “zero physical bytes read.” The
accepted signals are planned decodes (`PointIter::size_hint`) and bytes requested
by the decoder through a counting `Read`; neither is OS disk traffic. Returned
candidate rows are not a skip signal (they equalled exact rows on fixture v1).
006a's reference figures: Q1/Q2/Q5 planned 7, 8 and 4 of 10 decodes.

## Sketches — a useful evidence table

```text
case | independent result | full-scan result | selective result
     | candidate/chunk/decoded-row evidence | residual retained? | limitation
```

The main success condition is unchanged exact membership/count and accepted mean
accuracy. The work condition is at least one real case with fewer observed
candidate reads/decoded records than its full-scan baseline, using the signal
accepted in 006a. If the actual library cannot establish that signal, record a
remaining concern; an EXPLAIN label alone is not the missing observation.

## Human review route and debugging hints

Explain why a touching chunk stays, why a chunk containing a class-6 point may
still be read for a class-2 query, and why an unsupported OR must not narrow the
candidate set. Trace one expected match from its source record through candidate
selection to the exact residual. Then trace one false-positive candidate that is
removed later. Use code and fixture tables as references.

When a comparison fails, first ask whether the optimized path lost a match or
read an occurrence twice. Then inspect native coordinate interpretation and
candidate coverage. Only after exact counts/membership agree should an AVG-only
difference be attributed to arithmetic; use the accepted tolerance and source
values, not rounded console output.

Do not extend this handoff into a new reader repair, converter or metric framework.
A genuine library limitation should be scoped with smallest alternatives, retaining
the working full-scan reference until a revised path is accepted.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Map safety proof to current code/cases | Finite native bounds, unknown fallback and all-resolution coverage. |
| 2 | Verify independent/full/selective answers | Exact occurrences/count and accepted mean tolerance. |
| 3 | Demonstrate real skipped work and no-benefit case | Observed counters with precise definitions; no speed claim. |
| 4 | Record limits/checks and human handoff | Versions, immutable source identity, commands/revision and acceptance. |

## Acceptance criteria

Correctness for the reviewed matrix, residual filtering preserved, unsupported
fallback conservative, no silently incomplete reads, and at least one honest
real-source skipped-work observation. Relevant existing/new checks pass. Human
explicitly accepts before Sprint 007; a working optimization is not proof that it
is faster, uses less process memory or generalizes to remote sources.

## Out of scope

Performance conclusions, remote object storage, additional predicates/indexes,
reader replacement, CI/benchmark frameworks and automatic future implementation.

## Assumptions and handoff

This lesson was refreshed on 2026-12-16 against accepted 006a; it must be rechecked
against delivered 006b at its entry gate. Scope stays single-page hierarchies and
fixture v1 (ADR 0003). It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 006c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 006c retrospective (Phase 3 — review)

**Not started.**
