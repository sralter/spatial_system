# Lesson 003c — Verify and explain exact selection

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-03T21:42:11Z

> **Sprint:** 003 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 003c ready” — not granted

**Requires:** Explicit human acceptance of [003b](003b_filtered_query.md).
**Blocks:** Sprint 003 acceptance and dependent Sprint 004 implementation.
**Parent record:** [Bundle overview](README.md); [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc), [secure SQL](../../../.rules/secure_sql.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/003-exact-filtering` → `main`; retain throughout this bundle.
**Ownership:** Human owns decisions and implementation by default; agent assists with investigation, explanations and review. No implementation delegated.

## Objective

Complete the evidence review and runnable demonstration, confirm the human can
explain exact selection, and record sprint acceptance or bounded remaining concerns.

**Done when:**

1. Accepted 003a criteria map to actual implementation and verification evidence.
2. Both documented examples work and their results have independent expectations.
3. Relevant checks and limits are recorded without duplicate test machinery.
4. Human review explicitly accepts Sprint 003 or identifies the remaining concern.

## Why this lesson exists

Correct answers for a symmetric cube alone can conceal swapped parameters. A
successful aggregate can also hide omitted/extra rows. This handoff checks the
quality of evidence, not merely that an example prints a plausible number.

## Context walkthrough — what exists

003b supplies the filtered helper, tests, example and README. Inspect their actual
state and retrospective before choosing additional work. Existing 002 remains a
regression baseline. Contract/fixture/commands live in 003a; actual execution
results belong in the lesson that ran them, with links from this handoff.

## Approach and alternatives

Map existing tests to the accepted criteria and fill only meaningful gaps.
Reuse the 003b suite; do not duplicate it. Rerun relevant checks if documentation,
code changes or unresolved concerns require it, and execute the exact published
demonstration commands. Record source context so old evidence is not silently
attributed to changed code. No performance benchmark is required.

## Sketches

Review map: contract criterion → implementation location → test/manual command →
independent expected answer → observed result/limit. No new API sketch is needed.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Inspect accepted contract, production query and tests. | Criterion-to-evidence map, highlighting any uncovered behavior. |
| 2 | Resolve meaningful gaps within accepted scope. | Focused checks/review; report unexpected scope changes before proceeding. |
| 3 | Run the exact README demonstrations and relevant accepted checks. | Expected/observed results, commands, test count, date/platform/tool versions and revision/dirty context. |
| 4 | Explain input-to-result flow with the human. | Discuss validation, binding, each axis/class, emptiness, duplicates and coordinate meaning; record explicit acceptance separately from generated prose. |
| 5 | Update bundle index, backlog and meaningful change history at closeout. | Accurate retrospective, known limits, acceptance/review status and next owner. |

## Acceptance criteria

| # | Criterion | Verification |
|---|---|---|
| 1 | Selection evidence covers ordinary, per-boundary, asymmetric and class cases. | Actual test mapping against accepted 003a/003b criteria. |
| 2 | Invalid inputs remain distinguishable from valid emptiness. | Validation failure and empty aggregate evidence, including no-batch cases. |
| 3 | Both examples are reproducible using published scoped commands. | `first_query`: count 4, mean 2; filtered example: accepted fixture count 11, mean 1 unless 003a revises it. |
| 4 | Regressions/checks pass with limits stated honestly. | Relevant library tests, both examples, scoped Clippy/rustfmt; retain actual warnings and unrun checks. |
| 5 | Human accepts the outcome and limitations. | Explicit acceptance in retrospective, not inferred from successful checks or walkthrough delivery. |

## Out of scope

New features, representative external datasets, timing/scaling claims, CI setup,
reader work or starting 004. Acceptance does not authorize integration actions.

## Assumptions

003b has been accepted before execution. The existing Cargo/rustfmt/Clippy setup
and 003a resource envelope remain sufficient unless actual findings show otherwise.
No commands or human review are claimed by this draft.

**Label:** **Lesson 003c ready** — final verification/demonstration reviewed and
human explicitly accepts Sprint 003, with remaining limitations recorded.
**Status / next action:** Draft; await accepted 003b. After sprint acceptance,
review the resulting branch for separately authorized integration; scope 004's
reader boundary without implementing it here.

## Lesson 003c retrospective (Phase 3 — review)

**Not started.**
