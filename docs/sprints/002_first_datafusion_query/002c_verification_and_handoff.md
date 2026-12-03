# Lesson 002c — Verify and explain the first query

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-03T21:18:22Z

> **Sprint:** 002 · **Workstream:** [First DataFusion integration](README.md) · **Tier:** B
> **Phase:** 3 — accepted · **Status:** Accepted in the human Sprint 002 closeout, 2026-12-03
> **Handoff:** “Lesson 002c ready” — granted by final human acceptance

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
**Ownership:** The human explicitly requested agent implementation of 002c and its
teaching walkthrough on 2026-12-03. The agent performed the work; no human attempt
occurred. Human understanding and final acceptance remain human-owned.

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

002b supplied the query path, example, README, and four query tests plus the
original scaffold test at context revision `698d92e`. The human directed progression
to 002c. This lesson reused that coverage and added one missing representation
case: a typed zero-row batch, alongside the existing no-batches empty-table test.
The 002a contract remains authoritative for result types, units, and tolerance.

## Approach and alternatives

Prefer Cargo's existing test/example workflow and a small component README or
existing package documentation. The accepted demonstration is
`rust/spatial-core/examples/first_query.rs`; its exact README command was run. Do not benchmark
or broaden to unrelated targets simply to make the handoff appear comprehensive.

## Sketches

Accepted 002a contract; verify against actual 002b coverage before adding tests:

| Case | Independent expectation | What it checks |
|---|---|---|
| Four rows with Z `0, 0, 2, 6`, first two complete XYZ rows identical | Count 4, mean 2 | Ordinary aggregation and duplicate preservation. |
| Zero rows with the same schema, both no batches and one zero-row batch | One row: count 0, null mean | Empty aggregate semantics independent of these batch representations. |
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

The human directed progression from the reviewed 002b work into agent-implemented
002c on 2026-12-03. That direction satisfies the dependency gate for this execution;
no separate claim of human understanding is inferred. Existing Cargo tooling and
accepted resource limits were retained. Final 002c/Sprint 002 acceptance is pending.

**Label:** **Lesson 002c ready** — reviewed demonstration and verification evidence
exist, limitations are recorded, and the human explicitly accepts Sprint 002.
**Status / next action:** Accepted and closed as part of Sprint 002 on 2026-12-03.
Historical execution/review-pending statements in the retrospective describe the
original handoff; the later final disposition below supersedes those status claims.
Branch integration and the next sprint remain separate actions.

## Lesson 002c retrospective (Phase 3 — review)

**Teaching companion:** [002c verification walkthrough](002c_walkthrough.md).

### Summary and ownership

The human requested agent implementation and a retrospective walkthrough after
receiving the 002b work and its teaching material. The agent executed 002c on
2026-12-03; no human attempt occurred. Direction to proceed is recorded as the
002b progression gate, not a certification of human understanding or advance
acceptance of the final sprint.

Existing coverage already checked duplicates, a schema-preserving table with no
batches, uneven batching, schema mismatch, and output schema/cardinality. Added
`empty_batch_has_zero_count_and_null_mean` to cover a typed batch with zero rows.
The production query helper and example algorithm are unchanged. The component
README now maps criteria to test names and records the warning/limitations and
teaching reading path. No second harness or fixture files were introduced.

### Acceptance rubric and traceability

| Criterion | Evidence / actual result |
|---|---|
| Ordinary/duplicate input | `preserves_duplicates_in_aggregate`: 4 rows, Z sum 8, count 4, mean 2; passed. |
| Empty logical input | Existing `empty_table_has_zero_count_and_null_mean` and new `empty_batch_has_zero_count_and_null_mean`: count 0, mean null, one aggregate row; both passed. |
| Batch-boundary invariance | `aggregate_is_independent_of_batch_boundaries`: uneven 1+3 split still yields count 4 / mean 2; passed. |
| Relevant rejection | `mismatched_batch_schema_is_an_error`: Int64 Z batch against Float64 Z declaration returns a planning error; passed. |
| Output contract | Shared assertions verify column names/order/types/nullability, count/mean values/nullness, and total result cardinality 1. |
| Runnable demonstration | Exact component README command printed `point_count=4 mean_z=2`; succeeded. |
| Evidence provenance | Date/platform/versions, source context and dirty-state fingerprint, commands, storage, and warning recorded below. |
| Human acceptance | Pending final review of 002c and Sprint 002; readiness label not granted. |

### Verification

Executed 2026-12-03 on Darwin arm64; rustc 1.98.1 (`48a229cea`), cargo 1.98.1
(`797e8a9bc`). Dependencies remain locked at DataFusion 56.0.0, Arrow 60.2.0, and
Tokio 1.54.1. Manifest and lockfile were not changed during 002c.

| Command from repository root | Observed result |
|---|---|
| `cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --jobs 2` | 6 passed, 0 failed/ignored/filtered: five query cases plus the scaffold. Cached-dependency build 9.23s; test execution 0.05s. |
| `cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --jobs 2` | Success, `point_count=4 mean_z=2`; build 6.45s. This is the exact README demonstration command. |
| `cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --locked --jobs 2 -- -D warnings` | Passed; 1.43s. |
| `rustfmt --check --edition 2024 rust/spatial-core/src/lib.rs rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs` | Passed. |

Both link commands again emitted the known macOS `__eh_frame` compact-unwind
size warning; linking/execution succeeded. The warning was retained without
suppression or linker/profile changes. Clippy success is not absence of a warning
from those separate links. No build/test/lint failure or weakened assertion occurred.
No timings above are engine performance benchmarks.

Context revision: `698d92e01372de14ecf415b1d80c1cf0b49b727a`, with an initially clean
working tree. Tested source includes the uncommitted 002c test addition; the hash
alone does not describe it. Implementation SHA-256:
`633116c8d1cc15c4f610c44cf30f2e87b9a684693205e69451e06d37ef520c76`.
Method: concatenate sorted repository-relative path + NUL + bytes + NUL for
`rust/spatial-core/Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/query.rs`, and
`examples/first_query.rs`, keeping the package prefix on every path. Documentation
and repository-map changes are outside this digest.

Final checks verified 232 local links/anchors across 33 maintained records,
whitespace, the tested-source fingerprint, the unchanged production helper, and
the narrow walkthrough ignore exception. `git diff --check` and repository-map
refresh/`--check` passed. No unrelated target suite, Windows/device check,
benchmark, release build, or new dependency installation was run. Production helper,
example algorithm, historical notes, and coursework were preserved.

### Storage and limits

Preflight observed approximately 149 GiB free disk, exceeding the retained 12 GiB
starting condition. Build jobs stayed at two, debug/incremental settings unchanged.
The existing Cargo registry remained 212,312 KiB (about 207 MiB). Package target
was 2,293,756 KiB at start and 2,310,304 KiB after checks (about 2.20 GiB), about
16.2 MiB growth. Approximately 147 GiB free was observed afterward; volume free
space also reflects activity outside these measured directories and is not a
measurement of this task's storage delta.

Both directories remained within the agreed cache/target budgets. No generated
point files, downloaded datasets, duplicate environment/build tree, report database,
cleanup, or archive extraction was required. No total network-byte claim is made.

### Teaching and final review

The new case teaches why a batch is a representation of rows rather than an
observation to count. The walkthrough follows its Rust syntax, the shared assertion
contract, independent expected answers, exact-command verification, evidence
provenance, and the limits of successful checks. It links the deeper 002b code
lesson rather than duplicating the full engine introduction.

Agent-side verification/handoff is finished. Human reviews this task and companion
and decides final Sprint 002 acceptance or bounded concerns. Final branch integration
requires explicit approval of the resulting work. No commit, push, merge, or Sprint
003 implementation occurred during 002c. The macOS warning and untested external
input/platform/performance capabilities remain visible limitations.

### Final human acceptance — 2026-12-03

The human explicitly declared Sprint 002 accepted after reviewing the work and
teaching material and reporting the changes pushed. This includes Lesson 002c.
Accepted implementation/handoff revision: `9e0b63eb1ea270368d742912d0f657d002b686de`.
The original execution evidence, limitations, and pending-review vintage above
are preserved; final human acceptance supersedes the earlier pending status. No
new tests, commit, push, or merge occurred while recording this disposition.
