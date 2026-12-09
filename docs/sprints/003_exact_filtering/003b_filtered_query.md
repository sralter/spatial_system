# Lesson 003b — Implement the bounded filtered aggregate

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-09T14:28:15Z

> **Sprint:** 003 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 003b ready” — not granted

**Requires:** Explicit human acceptance of [003a](003a_contract_and_fixture.md).
**Blocks:** 003c execution until explicit human acceptance.
**Parent record:** [Bundle overview](README.md); [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc), [secure SQL](../../../.rules/secure_sql.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/003-exact-filtering` → `main`; retain throughout this bundle.
**Ownership:** Human owns decisions and implementation by default; agent assists with investigation, explanations and review. No implementation delegated.

## Objective

Implement only the accepted 003a request/schema validation and filtered aggregate
through DataFusion, with essential independent checks and a small demonstration.

**Done when:**

1. The filtered helper returns the accepted result schema and values.
2. Invalid requests/schema fail explicitly, including schema-preserving emptiness.
3. Focused tests cover selection, boundaries, classes, duplicates and batching.
4. The 002 API/example retain their behavior, and checks/evidence are recorded.

## Why this lesson exists

This connects the accepted meanings to real engine execution. DataFusion owns
predicate evaluation and aggregates; our code validates the narrow request,
constructs/registers Arrow inputs and binds query values.

## Context walkthrough — what exists

Reuse `src/query.rs`, its native Arrow results and existing testing style.
`examples/first_query.rs` remains the unfiltered regression demonstration.
`examples/filtered_query.rs` is the proposed new caller. Actual paths/signatures
must follow accepted 003a findings. No new crate, dependency or runtime owner.

## Approach and alternatives

003a assessment selects fixed SQL with typed positional binding and entry-point
bounds/schema validation; use that choice once accepted. The seeded generator
is design only and is not a prerequisite or implementation assignment here.
Validate bounds and the declared schema before executing the query, even when no batches are supplied.
Keep the schema-preserving empty-table setup. Propagate engine errors and keep
classification/axis types explicit. Do not manually loop over points to implement
the production filter or compute expected results through the engine under test.

## Sketches

Flow: caller's schema + batches + bounds + class → request/schema validation →
MemTable → DataFusion filter and aggregate → native Arrow results or error.
The exact interface, SQL sketch and fixture are authoritative in 003a; do not
maintain a second copy here. Keep the library free of output formatting.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Add accepted bounds/request representation and schema validation in `src/query.rs`. | Invalid bounds/schema tests, no public bypass of required validation. |
| 2 | Add the separate filtered entry point and bound predicate. | Correct ordinary/asymmetric fixture results; errors propagate. |
| 3 | Extend focused library tests, retaining 002 coverage. | Independent expected values and result schema assertions. |
| 4 | Add the minimal filtered example and update the component README. | Document input units/class, bound request, expected output and exact commands. |
| 5 | Run accepted scoped checks and record retrospective. | Commands, date, platform/versions, revision/dirty state, outcomes and limits. |

## Acceptance criteria

| # | Behavior | Verification |
|---|---|---|
| 1 | Inclusive XYZ AND class equality selects exactly the accepted points. | Combined fixture plus isolated inside/face/edge/corner/outside/class cases; asymmetric axes/values and a second requested class. |
| 2 | Duplicates and batch boundaries do not change logical results. | Accepted duplicate fixture in one batch and uneven split; same count and mean. |
| 3 | Valid emptiness yields one row, count zero and null mean. | No batches, one zero-row batch, no spatial matches, and no class matches. |
| 4 | Invalid bounds fail rather than appearing empty. | Reversed bounds for each axis; NaN and positive/negative infinity in minimum/maximum positions; valid degenerate bounds succeed. |
| 5 | Incompatible declared schemas fail before emptiness can mask them. | Missing class, wrong class type, wrong coordinate type, nullable field, reordered/extra field; include no-batch rejection. |
| 6 | Batch/table mismatch propagates an error. | A focused mismatched-batch case using the accepted schema; preserve existing 002 case. |
| 7 | Result contract and existing behavior remain intact. | Names, types, nullability and one row checked; all existing library tests and `first_query` pass. |
| 8 | Safe query construction and scoped tooling. | Review fixed structure/bound values; accepted tests, both examples, Clippy and rustfmt pass. No new dependency/lockfile change. |

Use table-driven cases where they keep tests readable; do not create a general
fixture framework. Do not equate schema validation with scanning all row values.

## Out of scope

All bundle exclusions; arbitrary SQL, optional predicates, per-point Rust filtering,
reader integration and changes to 002's public contract. Do not create speculative
abstractions or extend a lesson when an unexpected compatibility issue appears.

## Assumptions

003a choices have been accepted before implementation. Its resource envelope and
scoped commands govern execution. Any necessary departure is discussed before
affected work proceeds. No implementation has occurred while drafting this lesson.

**Label:** **Lesson 003b ready** — implementation/checks and limits reviewed,
with explicit human acceptance; final sprint handoff remains pending.
**Status / next action:** Draft; await accepted 003a. Human implementation is the
default. A later explicit waiver/delegation requires its teaching walkthrough.

## Lesson 003b retrospective (Phase 3 — review)

**Not started.**
