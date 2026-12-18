# Lesson 006c — Prove full-scan equivalence and explain skipped work

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-18T22:59:31Z

> **Sprint:** 006 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — complete; human accepted with Sprint 006 on 2026-12-18 · **Handoff:** “Lesson 006c ready” — granted 2026-12-18

**Requires:** Explicit human acceptance of 006b — **met 2026-12-18**.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/006-selective-copc` → `main` (exists; created from `main` at `7b14fd8`).
**Ownership:** On 2026-12-18 the human approved this plan, waived their attempt and delegated 006c to the agent. Teaching companion: [006c walkthrough](006c_walkthrough.md).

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
faces need either synthetic node-test cases or a reviewed fixture v2. *Resolved in
execution:* no new fixture. For each face of node (1,1,1), a real-file query box
touches only that face, and the planned decode count shows whether the node was
kept. A box 0.25 short of the face is the control. Include a bound that is not a multiple of the 0.25 scale to exercise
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

This lesson was refreshed on 2026-12-16 against accepted 006a and rechecked against
accepted 006b (`c13b2ac`) at execution on 2026-12-18. Scope stays single-page hierarchies and
fixture v1 (ADR 0003). It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 006c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 006c retrospective (Phase 3 — review)

### Summary

Executed by the agent on 2026-12-18 under explicit delegation; the human waived
their attempt. 006c adds verification only: no production code changed. On fixture
v1, all 19 hand-derived cases give the hand-derived answer in both FullScan and
Selective modes, every Selective plan keeps the residual `FilterExec`, and 14 of
them plan fewer decodes than a full scan. **Human review of 006c and Sprint 006
acceptance are pending.**

| Artifact | Purpose |
|---|---|
| `src/tools/copc_fixture.rs` | `ExpectedQuery` and `QUERIES` (19 hand-derived cases), shared by tests and the example |
| `src/source/tests.rs` | SQL matrix test now runs all 19 cases in both modes |
| `src/copc/tests.rs` | New off-grid test: raw rounding adds candidates, the residual removes them |
| `examples/copc_query_evidence.rs` | Read-only evidence table for one fixture file, incl. an independent decode |

### Criterion-to-evidence map

| Criterion | Code | Evidence |
|---|---|---|
| Finite native bounds only | `copc::axis_bound` | `axis_bound_recognizes…` (NaN, ±∞, NULL, Int refused) |
| Unknown shapes fall back | `supports_filters_pushdown` → Unsupported; `query_bounds` ignores them | Q3, Q4 and the strict-comparison case plan 10/10 with correct rows |
| Intersection only, clamped | `copc::query_bounds` | `query_bounds_intersect…`; clamped case plans 7 with 1 false positive |
| All-resolution coverage | `LodSelection::All` is the only selection (grep: `copc.rs:392`, `copc_fixture.rs:352`) | Root rows r1–r4 present; full scan 10/10 |
| No Exact claim | No `TableProviderFilterPushDown::Exact` in `src/` (grep) | `FilterExec` in every Selective plan (example column) |
| Closed node test (all six faces) | copc-rs `bounds_intersect` (strict `<`/`>`) | Each face of (1,1,1) plans 6; control 0.25 short plans 4; Q2 keeps f1 on the x = 1008 face |
| Raw rounding is conservative | copc-rs `Transform::inverse` (`round`) | Off-grid case: candidates a1, a2, a3 → exact a3 |
| Duplicates and class | Residual decides | a1/a2 both counted; class 6 excluded in the class-2 case |
| Failures are errors | `guarded`, guards, ceilings (006b) | 006b failure tests still pass |

### Evidence table — retained fixture (2026-12-18)

`copc_query_evidence` on `data/raw/synthetic_copc/v1/20261215T220546Z-006a-4257fb06/fixture.copc.laz`
(read-only). Rows: Selective result and FullScan result both equal the hand
labels in every case. Bytes are decoder requests, not disk I/O.

| Case | Exact | Candidates sel/full | Planned sel/full | Bytes sel/full |
|---|---|---|---|---|
| Q1 ordinary box | 4 | 4/10 | 7/10 | 188/348 |
| Q2 match on shared face | 1 | 1/10 | 8/10 | 266/348 |
| Q3 class only | 2 | 10/10 | 10/10 | 348/348 |
| Q4 OR | 2 | 10/10 | 10/10 | 348/348 |
| Q5 root only | 0 | 0/10 | 4/10 | 98/348 |
| Reversed operand + class | 3 | 4/10 | 7/10 | 188/348 |
| Strict comparisons | 3 | 10/10 | 10/10 | 348/348 |
| `x >= 1e12` (clamped) | 0 | 1/10 | 7/10 | 258/348 |
| Touch (1,1,1), each of six faces | 0 | 0/10 | 6/10 | 180/348 |
| Control: 0.25 short of −z face | 0 | 0/10 | 4/10 | 98/348 |
| Point box at b2 | 1 | 1/10 | 6/10 | 180/348 |
| Point box at centre | 1 | 1/10 | 10/10 | 348/348 |
| Off-grid bounds | 1 | 3/10 | 7/10 | 188/348 |
| Whole-source box | 10 | 10/10 | 10/10 | 348/348 |

Independent las 0.11 + laz 0.13 decode of the whole file equals the recipe.

### Agent decisions

- **Six faces without fixture v2.** f1 is the only fixture point on a shared face,
  so only the x = 1008 face can show a lost *answer*. The other faces are shown
  through *work*: a closed test keeps the touched node (plan 6), an open one would
  not (plan 4). The node sizes 3, 1 and 2 make every plan identify the kept nodes.
- **One matrix, three consumers.** The cases moved next to the recipe, since 006a
  made the recipe's tables the fixture's authoritative expectations.
- **No-benefit cases are kept on purpose.** Q3, Q4, strict comparisons, the centre
  point and the whole-source box show that unsupported or covering queries cost
  the same as a full scan, not less.

### Acceptance rubric

| Criterion | Result | Evidence |
|---|---|---|
| Correctness for the reviewed matrix | 19/19 cases, both modes, multiset labels | SQL matrix test; example |
| Residual preserved | `FilterExec` in all 19 Selective plans | Example `residual` column |
| Unsupported fallback conservative | Plans 10/10 with correct rows | Q3, Q4, strict case |
| No silently incomplete reads | Plan exhaustion and full-count checks; failures error (006b) | `copc::scan`; 006b tests |
| Honest skipped-work observation | 14 of 19 cases plan fewer decodes, with fewer requested bytes | Evidence table |
| Count and mean | 4 and 101.75 in both modes | `copc_count_mean_limit…` (006b) |
| Human acceptance of 006c and Sprint 006 | **Accepted 2026-12-18** | Human: “I accept sprint 006.” |

### Verification — 2026-12-18

Revision `c13b2ac` on `feature/006-selective-copc` plus this uncommitted diff. Same
environment as 006b (macOS ARM64, Cargo 1.100.1, DataFusion 56.0.0, copc-rs 0.5.0).
From `rust/spatial-core`, all `--offline --locked --jobs 2`:

- `cargo test --lib`: **70 passed** (69 + the off-grid test). The 19-case matrix
  passed on its first run.
- `cargo test --examples -- --test-threads=1`: **3 passed**.
- `cargo clippy --lib --tests --examples -- -D warnings`: passed.
- `rustfmt --edition 2024 --check` on changed files: passed.
- `copc_query_evidence` on the retained fixture: **all checks passed** (table above).
- Audit greps: no `Exact` pushdown; `LodSelection::All` is the only level selection.
- Known warning: linker `__eh_frame section too large`, now shown as the
  `linker_messages` lint; informational.
- Resources: free disk 123 GiB; no download; `target` 10.3 → 12.8 GiB. **Cumulative
  growth since 006a began (7.53 GiB) is about 5.3 GiB of the bundle's 6 GiB
  ceiling.** Further builds need either a clean of build artifacts or a raised
  ceiling, which is the human's decision.

Not run: multi-page or real COPC files, corrupt compressed bytes, release builds,
timing or memory measurements.

### Gaps and handoff to Sprint 007

Verification is finished and its checks passed; the human accepted 006c and
Sprint 006 on 2026-12-18 (006c committed by the human as `cc75299`). Sprint 007
should start from:

- **Established:** exact answers and fewer planned decodes and requested bytes on a
  10-point, 4-node synthetic file.
- **Not established:** wall-clock time, process memory, behavior on real or larger
  files, multi-page hierarchies, remote reads.
- **Measurement caveats:** each scan re-reads the header and hierarchy (not counted),
  loading is eager and capped at 10,000 rows and 1 MiB, and `last_copc_scan` keeps
  only the last scan.

The agent made no commit, push or merge.
