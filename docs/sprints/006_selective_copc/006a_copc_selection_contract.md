# Lesson 006a — Choose the COPC source and prove conservative selection rules

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 006 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 006a ready” — not granted

**Requires:** Accepted Sprint 005 and review of this draft.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/006-selective-copc` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

## Objective

Accept one local COPC reader/fixture route, a conservative candidate-selection
contract and the integration/resource changes needed before selective code.

**Done when:** The released API, all-resolution traversal, valid fixture,
independent expected rows, safe expression subset and observable skipped-work
signals are concrete and accepted. This is an assessment, not selective execution.

## Why this lesson exists

A spatial index can answer “could this chunk contain a match?” without answering
“does each point match?” Confusing those questions produces false results. We
want fewer candidate reads while preserving the exact full-scan answer, without
building a new hierarchy, parser or optimizer.

## Context walkthrough — establish the representation and reference

Read the accepted Sprint 005 full-scan implementation and its limits first.
Identify the provider's scan arguments, declared schema, Unsupported filter return
and exact residual filtering. Read [ADR 0001](../../decisions/0001-prioritize-selective-copc-sql.md)
for the accepted conservative direction. Its old benchmark evidence is not current
reader integration or permission to reuse historical data.

Consult the [COPC 1.0 specification](https://copc.io/) for the file's hierarchy/
chunk organization. Distinguish entries describing point chunks, child hierarchy
pages and empty entries; a page reference is not a point record. This is background
for selecting a library API, not an assignment to parse the format yourself.
The specification allows local sequential decoding of appropriately supported LAZ;
verify the chosen baseline decoder actually supports the file before relying on it.

Compare the [copc-rs reader API](https://docs.rs/copc-rs/latest/copc_rs/struct.CopcReader.html)
with [360-geo's copc-streaming](https://github.com/360-geo/copc). The planning source
view of copc-rs 0.5.0 exposes point selection by level/bounds and conditional Send
based on its input type; that does not prove hierarchy accounting or exact bound
semantics. 360-geo documents non-Send futures. Inspect the exact selected release,
not only its README, for full-resolution selection, candidate bounds, decoding,
I/O observability, ownership and error propagation. No production reader is
preselected by this draft.

## Approach and alternatives

Proposed route: reuse an existing reader's conservative hierarchy/chunk selection
and add a small adapter around the accepted provider. Keep a full-scan mode over
the same immutable COPC source. If the library already exposes reliable bounds
selection, use it; do not duplicate traversal to claim a project-owned algorithm.
If it filters points too, verify its exact boundary/numeric behavior, but still
retain DataFusion residual filtering for this first integration.

Sprint 004 may have selected plain LAS only. In that case, this lesson explicitly
assesses adding LAZ/COPC support, compression features and a valid tiny indexed
fixture. Do not assume an ordinary LAS writer or the seeded Arrow generator can
create COPC merely by changing an extension. Prefer a reviewed writer/converter
already capable of valid hierarchy construction. Agree on package/native/runtime
costs and file provenance before installation or generation. If no bounded fixture
route exists, split that blocker into a separately agreed task rather than coding
an index writer or downloading a convenient survey silently.

Choose a fixture with at least two spatially separated point-bearing candidates,
known boundary points, duplicates, another class and an internal-node contribution
if the format/reader uses one. Record all decoded expected rows, not only counts.
A very small file may collapse into one chunk; inspect its actual organization
before claiming it can demonstrate skipping. Files stay outside Git by default.

## Sketches — the safety proof to accept

For a query box Q and a trusted conservative candidate box C:

```text
skip C only if, for at least one axis,
  C.max < Q.min OR C.min > Q.max
otherwise keep C
```

Strict `<`/`>` exclusion preserves touching faces for an inclusive query. Missing,
invalid or insufficiently conservative candidate metadata means keep/fail according
to accepted reader validation, never guess a smaller box. Confirm coordinate frame,
scale/offset and rounding before applying the proof to actual library bounds.

The required invariant is `all exact matching points ⊆ decoded candidates`.
False-positive candidates are allowed and later removed. False-negative pruning
cannot be repaired by a residual filter. Full-resolution means no display sampling,
resolution cap, point-count cap or leaves-only assumption that omits points stored
at another level. Legitimate global resource ceilings still fail explicitly rather
than returning a sampled success.

Proposed expression support is deliberately narrow: direct x/y/z column comparisons
`>= finite Float64 literal` and `<= finite Float64 literal`, plus positive AND
combinations proven necessary for every match. Do not extract bounds from OR, NOT,
arithmetic, unknown casts or unsupported functions. Class equality remains a
residual predicate; there is no class index in this assignment. Unsupported
expressions fall back to full scan. Decide exact post-planning expression forms
and per-filter Inexact/Unsupported responses from actual DataFusion plans.

## Human assessment route and hints

Draw a query touching a chunk face. Change `<` to `<=` in the skip test and find
the lost point. Then draw an OR between two disjoint boxes: intersecting those
boxes would remove true matches, illustrating why the first extractor rejects OR.
Finally trace an internal node and its children and ask which contain distinct
records. Repeated coordinates are records, not evidence of double-reading.

Build a worksheet for actual library operations: full scan, selected scan, level
policy, chunk/page accounting and failure categories. Decide which signal can
prove work was skipped: chunk requests, decoded points, or returned candidate rows.
Do not label a planned-node count as measured physical disk I/O. If the selected
API cannot expose evidence needed for the lesson, resolve that gap here.

## Subtasks (Phase 2 checklist)

| # | Assessment | Evidence |
|---|---|---|
| 1 | Current reader/feature/Send/ownership audit | Exact release and accepted installation/resource changes. |
| 2 | Valid multichunk fixture/full-scan reference | Known rows/metadata and independent arithmetic; actual candidate layout. |
| 3 | Bound/expression/level/error contract | Conservative proof and explicit unsupported fallback. |
| 4 | Observability and execution plan | Available counters defined at their actual layer; accepted changes before 006b. |

## Acceptance criteria

A valid same-source baseline, full-resolution coverage, conservative native-frame
bounds, narrow supported expressions with retained residuals, visible errors and
an honest skipped-work signal. Record unresolved reader/fixture feasibility as a
blocker, not an assumed feature. Human accepts before implementation.

## Out of scope

Custom COPC parsing/writing/index construction, temporal indexing, remote range
requests, class-statistics pruning, adaptive sampling and performance claims.

## Assumptions and handoff

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 006a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 006a retrospective (Phase 3 — review)

**Not started.**
