# Lesson 002b — Execute the first SQL aggregate

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-02T19:54:54Z

> **Sprint:** 002 · **Workstream:** [First DataFusion integration](README.md) · **Tier:** B
> **Phase:** 1 — assignment · **Handoff:** “Lesson 002b ready” — not granted

**Requires:** Explicitly accepted [002a](002a_contract_and_setup.md), including
concrete files, compatible dependencies, resource limits, and setup authorization.
**Blocks:** [002c](002c_verification_and_handoff.md); hard acceptance dependency.
**Parent record:** [Bundle overview](README.md).
**Reference:** Accepted 002a contract;
[coding conventions](../../../.rules/coding_conventions.mdc),
[testing](../../../.rules/testing.mdc), and
[logging/errors](../../../.rules/logging_and_errors.mdc).
**Working branch / merge target:** Planning on `feature/sprint-002-planning` →
`main`; confirm and record the execution feature branch before implementation.
**Ownership:** Human implements; agent explains and reviews. Specific agent code
changes require explicit delegation.

## Objective

Implement the smallest agreed Rust path that constructs synthetic point batches,
registers `points`, runs the fixed COUNT/AVG query, and returns a verified result.

**Done when:**

1. Approved setup is complete within agreed costs, with manifests/lockfile consistent.
2. One nonempty case and the empty-input case execute through DataFusion correctly.
3. Relevant failures are surfaced, not replaced with plausible aggregate values.
4. The human can follow the data path and accepts the implementation and checks.

## Why this lesson exists

The reusable SQL machinery already exists. This lesson establishes our integration
boundary and teaches where input construction, table registration, query planning,
execution, and result inspection occur. A small working path exposes mistakes
before file-format and spatial concerns are introduced.

## Context walkthrough — what exists

At drafting time the package contains only the `add` scaffold and historical
notes; no Arrow/DataFusion path exists. 002a must replace the proposed schema,
package/interface paths, and versions with accepted choices before execution.
Read [lib.rs](../../../rust/spatial-core/src/lib.rs) and
[Cargo.toml](../../../rust/spatial-core/Cargo.toml) again if they have changed.

## Approach and alternatives

Use existing Arrow and DataFusion APIs, preserving their native data and error
representations where practical. Keep the query path small; avoid a mandatory
`Point3D` layer, custom aggregation, service, or configuration framework. A library
helper plus a small example may be appropriate, but 002a decides the actual shape.
Do not expose a general arbitrary-SQL API merely to execute this fixed query.

Add meaningful tests with the implementation; 002c is not permission to postpone
all verification. Separate example output formatting from result correctness if
that improves clarity without creating an extra framework.

## Sketches

Conceptual flow, not production code:

```text
generated finite XYZ columns in declared units
  → typed Arrow batch(es) with an explicit schema
  → register in-memory table as points
  → plan and execute the agreed COUNT/AVG SQL
  → inspect aggregate schema, single row, count, and nullable mean
```

For the proposed Z values `[0, 0, 2, 6]`, expect count 4 and mean 2. For zero rows,
keep the table schema and expect one result row with count 0 and null mean.
Confirm these fixture choices in 002a; a construction error is not empty input.

## Subtasks (Phase 2 checklist)

| # | Change | Callers/checks/docs |
|---|---|---|
| 1 | Apply only the approved dependency setup and features. | Manifest/lockfile and actual build costs; stop on material overruns. |
| 2 | Construct agreed synthetic batches and register `points`. | Relevant library/example caller; ordinary and empty cases. |
| 3 | Execute fixed SQL and expose the agreed native result/error boundary. | Assert schema, exactly one row, count, and mean/null values. |
| 4 | Add essential tests and verify one relevant error path chosen in 002a. | No silent success fallback; no unrelated test framework. |
| 5 | Document the actual entry point and minimal usage, then request review. | Retrospective evidence, ownership, known gaps, and bundle status. |

## Acceptance criteria

| # | Behavior | Verification |
|---|---|---|
| 1 | Nonempty aggregate matches independent arithmetic. | Focused Rust test through the actual DataFusion path. |
| 2 | Empty input preserves schema and produces count 0 / null mean in one row. | Focused empty-case test; check nullness rather than substituting zero. |
| 3 | A relevant failure remains visible to the caller. | Deliberate failure check at the chosen interface, documented with expected error behavior. |
| 4 | Setup stays within accepted scope and uses consistent dependencies. | Actual versions/build outcome and changed manifest/lockfile inspection. |
| 5 | Human understands and accepts the working path. | Review of implementation, result, and evidence; explicit acceptance. |

## Out of scope

File I/O, SQL-provider implementation for custom formats, filtering, classification,
pruning, generic SQL submission, bindings, services, package moves not agreed in
002a, benchmark tooling, and unrelated historical target fixes.

## Assumptions

002a establishes the exact contract and setup authority; it has not done so yet.
Synthetic points are constructed in code. The first query demonstrates integration
only; no bounded-memory, large-data, or cross-platform performance claim follows.

**Label:** **Lesson 002b ready** — working query, essential checks, explanation,
and explicit human acceptance exist; final sprint verification remains in 002c.
**Status / next action:** Draft; blocked on accepted 002a and covered setup costs.
Record actual commands, failures/resolutions, environment, and revision context
under the testing rule before presenting execution for review.

## Lesson 002b retrospective (Phase 3 — review)

**Not started.**
