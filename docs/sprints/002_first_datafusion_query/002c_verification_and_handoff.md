# Lesson 002c — Verify and explain the first query

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-03T16:46:50Z

> **Sprint:** 002 · **Workstream:** [First DataFusion integration](README.md) · **Tier:** B
> **Phase:** 1 — assignment · **Handoff:** “Lesson 002c ready” — not granted

**Requires:** Explicitly accepted [002b](002b_first_query.md) and its execution evidence.
**Blocks:** Sprint 002 acceptance and dependent Sprint 003 implementation.
**Parent record:** [Bundle overview](README.md).
**Reference:** [002a contract](002a_contract_and_setup.md),
[testing](../../../.rules/testing.mdc),
[human review](../../../.rules/documentation_review.mdc), and
[debrief](../../../.rules/documentation_debrief.mdc).
**Working branch / merge target:** `feature/002-first-query` → `main`; remain on
the Sprint 002 execution branch after accepted 002b. Record tested revision/dirty
state when this lesson executes; the planning transition is in the overview.
**Ownership:** Human completes tests/demonstration and confirms understanding;
agent assists with evidence review and explanations. No implementation is delegated.

## Objective

Finish the agreed verification and a small runnable demonstration, then hand off
the first integration with its limitations and human acceptance made explicit.

**Done when:**

1. Ordinary, duplicate, and empty cases have independent, recorded expectations.
2. A runnable example exposes the actual query/result using documented commands.
3. Relevant checks and gaps are recorded accurately, including platform limits.
4. Human review records acceptance or a bounded unresolved concern.

## Why this lesson exists

A successful query once is a useful milestone, but it does not show that empty
inputs, duplicates, or the result schema meet the contract. This lesson makes
the demonstration understandable and repeatable without creating a benchmark
framework or treating generated explanations as human acceptance.

## Context walkthrough — what exists

002b should supply the query path and essential nonempty/empty tests. Inspect its
actual code, callers, and results before deciding what additional checks are needed.
Reuse its tests rather than rebuilding equivalent coverage in a second harness.
The 002a contract remains authoritative for result types, units, and tolerance.

## Approach and alternatives

Prefer Cargo's existing test/example workflow and a small component README or
existing package documentation. A Cargo example is the proposed demonstration;
confirm its actual path in 002a instead of adding a CLI framework. Do not benchmark
or broaden to unrelated targets simply to make the handoff appear comprehensive.

## Sketches

Accepted 002a contract; verify against actual 002b coverage before adding tests:

| Case | Independent expectation | What it checks |
|---|---|---|
| Four rows with Z `0, 0, 2, 6`, first two complete XYZ rows identical | Count 4, mean 2 | Ordinary aggregation and duplicate preservation. |
| Zero rows with the same schema | One row: count 0, null mean | Empty aggregate semantics, not an empty result table. |
| Same four rows split into batches of one and three, as proposed in the assessment | Count 4, mean 2 | Result does not depend on batch boundaries; averaging batch means would be wrong. |
| Relevant error case selected in 002a | Explicit failure, not count 0 / null mean | Caller can distinguish failure from valid emptiness. |

The arithmetic is hand-calculated; do not derive expected answers by rerunning the
same implementation. 002a proposes exact mean comparison for these
exactly representable fixtures; this does not establish general numerical accuracy.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Map existing tests to the agreed criteria; fill meaningful gaps. | Criterion → test/check table, no duplicated harness. |
| 2 | Add or finalize the minimal runnable example and component instructions. | Exact command, input provenance/units, expected and observed result. |
| 3 | Run the agreed tests and relevant formatter/linter checks using established tooling. | Commands, date, versions/platform, counts/results, revision/dirty state. No automatic installs. |
| 4 | Walk through the real code from input columns to returned result. | Human discussion of roles, errors, empty/duplicate behavior, and limits. |
| 5 | Complete retrospective, update bundle status, and request final human review. | Acceptance or explicit concerns; next task remains separately scoped. |

## Acceptance criteria

| # | Criterion | Verification |
|---|---|---|
| 1 | Agreed ordinary, duplicate, and empty cases pass through the actual query path. | Focused tests with independently stated answers and result-schema assertions. |
| 2 | Demonstration is runnable through the documented entry point. | Run the exact documented command and retain expected/observed output summary. |
| 3 | Error behavior and meaningful limits remain visible. | Relevant failure evidence plus explicit untested/unimplemented cases. |
| 4 | Evidence identifies what was tested and where. | Date, platform/tool versions, source revision and changes; no inferred platform results. |
| 5 | Human accepts the sprint outcome. | Explicit acceptance recorded separately from passing checks. |

## Out of scope

New features, files, spatial/attribute filtering, COPC, large datasets, benchmarking,
cross-platform claims without execution, CI setup, release processes, automatic
commits/merges, and starting Sprint 003 implementation.

## Assumptions

002b's acceptance is required before this lesson executes. Existing scoped Cargo
tooling is sufficient unless inspection proves otherwise. The assessed paths, commands, and resource
preconditions were accepted in 002a. This lesson still requires accepted 002b. Use those scoped commands
when authorized rather than broadening to historical binary targets.

**Label:** **Lesson 002c ready** — reviewed demonstration and verification evidence
exist, limitations are recorded, and the human explicitly accepts Sprint 002.
**Status / next action:** Draft; blocked on accepted 002b. After acceptance, scope
the Sprint 003 filtering assignment; do not implement it as part of this handoff.

## Lesson 002c retrospective (Phase 3 — review)

**Not started.**
