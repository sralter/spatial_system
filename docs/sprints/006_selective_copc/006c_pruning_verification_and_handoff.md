# Lesson 006c — Prove full-scan equivalence and explain skipped work

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 006 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 006c ready” — not granted

**Requires:** Explicit human acceptance of 006b.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/006-selective-copc` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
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

Read the accepted COPC fixture recipe/identity and independent row table; then
read the full-scan reference path; finally read the selective adapter and provider's
filter-support result. Do not take agreement between two paths sharing a decoder
as independent proof of every decoder behavior. The analytic fixture is essential.

Inspect all-level traversal and the relationship between page entries and point
chunks using the selected reader's source/documentation. Confirm current code does
not use a display-resolution helper, maximum-level shortcut or point cap as an
analytical success mode. Review every “Exact” return; the accepted first adapter
should retain Inexact spatial selection and an exact residual.

## Approach and alternatives

Build a criterion-to-case matrix, reusing 006b's tests. Cover ordinary/disjoint/
whole-source boxes, all six touching faces, a point-sized box, another class,
duplicates, unsupported expression shapes and an actual read/decode failure. Include
any quantization/axis-asymmetry case required by the source's bounds contract.

For the tiny known dataset, compare row occurrences as a multiset where ordering
is not promised, then compare count and mean. Sorting for this test is acceptable;
adding a production sort to hide lost/duplicated scan rows is not. Use coordinate
bit patterns or the accepted exact/tolerance contract when making the test key.
No arbitrary row identifier needs to be added to the engine schema.

Run a deliberately selective case where the inspected fixture actually contains
irrelevant point-bearing candidates, and a whole-source case that should retain
all candidates. A no-match query can still read metadata/hierarchy pages. Report
“zero point chunks selected” separately from “zero physical bytes read.” If only
emitted-candidate rows are observable, name that counter honestly and do not infer
compressed read sizes or OS disk traffic.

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

Explain why a touching chunk stays, why a chunk containing a class-3 point may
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

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 006c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 006c retrospective (Phase 3 — review)

**Not started.**
