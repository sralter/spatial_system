# Lesson 006b — Connect safe candidate selection to exact residual filtering

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 006 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 006b ready” — not granted

**Requires:** Explicit human acceptance of 006a.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/006-selective-copc` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

## Objective

Implement only the accepted COPC candidate adapter and narrow filter-support
contract, preserving full-scan fallback and exact SQL semantics.

**Done when:** Supported spatial bounds reduce candidate work on the accepted
fixture, while residual filtering gives the independent expected answer and
unsupported input still scans conservatively.

## Why this lesson exists

An optimization is a correctness-preserving reduction of work, not a different
query. The exact query remains DataFusion's responsibility; our integration only
chooses which source records might need to reach it.

## Context walkthrough — inspect actual contracts before editing

Read accepted 006a's expression/reader worksheet and the implemented Sprint 005
provider. Locate `supports_filters_pushdown`, scan input expressions, projection
handling, source opening and materialization ceiling. A proposed `src/copc.rs`
module may own the reader-specific candidate adapter; provider changes stay in
`src/source.rs`. Use actual accepted paths, not placeholder packages.

Inspect the engine's optimized expressions passed to scan. A parameterized SQL
comparison may arrive with a bound literal, a cast or another shape. Support only
forms whose semantics are proved here; do not parse formatted SQL text or match
Debug strings. This is an expression-tree visitor over a small typed subset,
not a new SQL parser.

## Approach and alternatives

Prefer the selected reader's existing candidate selection. Pass accepted native
bounds and the verified all-resolution policy; decode resulting point batches with
the accepted metadata/schema/error contract. Keep the same-source full-scan mode
as the reference, under the same application ceilings and query request.

Return Inexact for a filter that actually contributes safe candidate pruning, not
Exact. Return Unsupported for the rest. The response vector must correspond in
order and length to input filters. Retain DataFusion residual evaluation; false
positives and another class must not leak into the aggregate. Even if a reader
claims exact point filtering, this first task does not upgrade that promise without
separate numeric/boundary evidence and agreement.

Apply projection only in a way consistent with filter needs. If the source itself
needs an axis to select/filter records, that column can be required internally even
when absent from final projection. Let DataFusion keep residual-filter columns in
its own scan projection; verify the resulting plan and behavior rather than
assuming every request contains all four fields. Preserve count-only row counts.
Ignore unsafe limit pushdown; a limit on final output is not a bound on raw rows
needed before residual filtering or aggregation.

## Sketches — incomplete extractor and scan flow

```text
analyze(filter):
  recognized direct finite axis bound -> safe constraint
  recognized positive AND -> combine only necessary constraints
  unsupported shape -> no pruning contribution, retain residual

scan:
  accepted safe constraints -> conservative candidates (or full scan fallback)
  read all required full-resolution candidate records
  enforce existing source/resource/error rules
  emit owned rows to delegated physical scan
  DataFusion residual predicate -> aggregate
```

Start with one direct x lower bound, then upper bound, then another axis, then
accepted AND. Intersecting necessary constraints is safe; interpreting an arbitrary
OR as that intersection is not. If constraints are contradictory, decide whether
to emit an empty typed scan only after proving the contradiction under the same
finite comparison semantics. A safe initial fallback is full scan plus residual.

Do not create a second manual point predicate solely to “make the tests pass.”
Candidate boxes can contain nonmatching points. The architecture is designed to
allow that, and the residual is what makes the final answer exact.

## Human implementation route and progressive hints

1. Implement extractor tests with explicit supported/unsupported typed expressions,
   before touching real I/O. Include reversed operands only if explicitly supported;
   otherwise test their conservative fallback.
2. Test box selection using a small conceptual hierarchy: disjoint, touching,
   overlapping and unknown bounds. These fakes check the math, not the real format.
3. Connect the actual reader and run the accepted multichunk fixture in both modes.
4. Register the provider and assert exact SQL answers plus presence/behavior of a
   residual predicate. A raw candidate count need not equal final count.
5. Add unavailable/corrupt chunk behavior and ensure no successful partial answer.

If counts drop unexpectedly, compare candidates against known expected row
occurrences before inspecting AVG. If class-3 points leak, inspect filter-support
classification and the residual. If pruning selects nothing for an unknown
expression, the fallback is probably unsafe. If bytes/counters are zero, confirm
instrumentation is observing the reader rather than just the planner.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Narrow typed-expression analysis | Supported finite direct bounds and explicit unsupported cases. |
| 2 | Candidate adapter using existing hierarchy | Touching/unknown candidates kept; no new index or sampling. |
| 3 | Provider support/projection/limit integration | Inexact/Unsupported per input; residual semantics intact. |
| 4 | Real fixture and failure checks | Same-source independent results and actual skipped-work observation. |

## Acceptance criteria

No false-negative pruning; all-resolution records and duplicates retained; exact
count/accepted-mean answers agree with independent rows and the full-scan mode;
unsupported filters fall back; resource/reader failures remain errors. Synthetic
hierarchy tests alone cannot establish real COPC integration. Record actual counters
with their layer/limitations, and run relevant regression/lint/format checks.

## Out of scope

Exact pushdown claims, arbitrary expression rewriting, custom hierarchy formats,
parallel fetch, remote/network I/O, early row limit and an optimization benchmark.

## Assumptions and handoff

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 006b ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 006b retrospective (Phase 3 — review)

**Not started.**
