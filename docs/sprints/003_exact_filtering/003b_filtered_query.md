# Lesson 003b — Implement the bounded filtered aggregate

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-09T17:18:01Z

> **Sprint:** 003 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — accepted · **Handoff:** “Lesson 003b ready” — granted 2026-12-09

**Requires:** Explicit human acceptance of [003a](003a_contract_and_fixture.md).
**Blocks:** 003c execution until explicit human acceptance.
**Parent record:** [Bundle overview](README.md); [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc), [secure SQL](../../../.rules/secure_sql.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/003-exact-filtering` → `main`; retain throughout this bundle.
**Ownership:** Human delegated 003b implementation on 2026-12-09 after reviewing the task. Agent implements, verifies and supplies the teaching walkthrough; human reviews and accepts the outcome.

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
affected work proceeds. The original draft was unexecuted; the retrospective below records subsequent delegated implementation.

**Label:** **Lesson 003b ready** — implementation/checks and limits reviewed,
with explicit human acceptance; final sprint handoff remains pending.
**Status / next action:** Accepted 2026-12-09 by the human’s instruction to proceed with 003c. 003c verification/handoff is delegated. See the [003b teaching walkthrough](003b_walkthrough.md).

## Lesson 003b retrospective (Phase 3 — review)

### Outcome and authorization

Human accepted the 003a checkpoint and delegated 003b on 2026-12-09. Agent added
`Bounds3D` and `query_filtered_points` to `src/query.rs`, nine focused library
tests, `examples/filtered_query.rs`, component documentation and the
[teaching companion](003b_walkthrough.md). Existing unfiltered behavior is retained.
No generator implementation, new dependency, manifest/lockfile change, dataset
file, external reader or dependent task is included.

### Contract-to-check map

| Criterion | Implementation/check |
|---|---|
| Inclusive axes AND class; individual membership | `filtered_individual_faces_edges_corners_and_outside` checks all 18 cases against explicit membership expectations; `filtered_fixture_preserves_duplicates_and_batch_independence` expects count 11, mean 1. |
| Parameter/axis order | `filtered_asymmetric_bounds_bind_each_axis_in_order` expects 1/22. |
| Degenerate bounds and alternate classes | `filtered_degenerate_bounds_and_second_class` expects centre 2/1, class 3 1/2, and valid matching codes 0/255. |
| Empty inputs/selections | `filtered_empty_inputs_and_selections`: no batches, typed empty batch, spatial miss, class miss; all 0/null. |
| Invalid bounds | `filtered_rejects_invalid_bounds_even_without_batches`: three reversed-axis cases and 18 nonfinite endpoint/axis cases; Plan errors. |
| Strict schema | `filtered_rejects_incompatible_declared_schemas_without_batches`: missing/extra/reordered fields, and nullable/wrong type/wrong name at each position; Plan errors. |
| Metadata and batch compatibility | `filtered_accepts_unconstrained_schema_and_field_metadata` accepts annotated fields/schema; `filtered_propagates_batch_schema_mismatch` retains a visible Plan error. |
| Output and regressions | Shared `assert_result` checks exact result names/types/nullability, one row, values/null state; original six tests and first_query retained. |
| SQL/tooling | Fixed seven-placeholder statement with six Float64 and one UInt8 values. Explicit Cargo targets, locked offline, two jobs. |

### Verification environment and results

2026-12-09, Darwin arm64; rustc 1.98.1, Cargo 1.98.1, DataFusion 56.0.0 from the
unchanged lockfile. Clean baseline `86bdcf3b894c5404f38816e1b7de8292baa4aabf` on
`feature/003-exact-filtering`, plus these uncommitted source/example/doc changes.
Starting `df -k .`: ~163.7 GiB available. `du -sk` target: 2,293,924 KiB;
Cargo registry/cache: 212,312 KiB. Existing target/cache and profile reused.
Retained 003a ceilings: two jobs; stop below 3 GiB observed free, 6 GiB additional
target growth and 2 GiB cache expansion. Snapshots do not enforce total memory.

- `cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2`:
  initial attempt compiled the test target but failed at linking (cc exit 69).
  Xcode reported its license agreement had not been accepted. No tests executed
  on that attempt. Asked the human to review/accept via `sudo xcodebuild -license`;
  no system configuration/license acceptance performed by the agent.
- `cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --example filtered_query --locked --offline --jobs 2 -- -D warnings`:
  passed initially (1.03 seconds), and after the assertion correction (0.96 seconds);
  no warnings.
- `rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs rust/spatial-core/examples/filtered_query.rs`:
  passed after formatting the new/changed source.

The human accepted the Xcode license in their own terminal and reported completion.
The next test run linked and executed: 14 passed, 1 failed because the existing
shared assertion compared whole schemas, including metadata. DataFusion preserved
schema metadata from the accepted annotated input. The output contract specifies
names/types/nullability, not empty metadata; the assertion was corrected to check
exactly those structural properties. Production logic/expected aggregate values
were unchanged. This is a test-contract correction, not a relaxed filtering check.
That run also emitted transient xcrun file-event/cache-directory diagnostics;
the final successful test run did not repeat them.

Final runtime evidence, all on 2026-12-09:

- Same `cargo test` command: **15 passed, 0 failed**, including all six original
  tests and nine added tests (test execution 0.16 seconds; build 3.72 seconds).
- `cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --offline --jobs 2`:
  passed, printed `point_count=4 mean_z=2` (4.00-second build).
- `cargo run --manifest-path rust/spatial-core/Cargo.toml --example filtered_query --locked --offline --jobs 2`:
  passed, printed `point_count=11 mean_z=1` (3.06-second build).
- Successful test/example links emitted the known nonfatal `__eh_frame` compact
  unwind-table size warning. Exception-unwind performance remains unmeasured.
- Final `rustfmt --check` and `git diff --check` passed. Local file-link checks
  passed across the bundle and component README. `git check-ignore` confirmed the
  new walkthrough is visible and unrelated bundle artifacts remain ignored.
- `tools/.venv/bin/python tools/repo_map.py` refreshed the map, followed by a passing
  `tools/.venv/bin/python tools/repo_map.py --check`.
- Final `df -k .`: ~163.7 GiB available; target 2,948,012 KiB (~2.81 GiB), growth
  654,088 KiB (~0.62 GiB). Registry/cache remained 212,312 KiB. Observed sizes stayed
  within agreed limits. No downloads, new environments or storage cleanup.

Xcode was needed for its active macOS linker/SDK tools, not for Swift source.
No benchmark, other platform, optimized build or arbitrary external
row validation is claimed. At this original handoff, human acceptance and 003c
delegation were pending; the subsequent acceptance below supersedes that status.
Generator implementation remains unassigned.


### Review checkpoint

All eight implementation acceptance criteria have passing scoped evidence above.
At this original handoff, human review/acceptance was pending and “Lesson 003b
ready” was not granted. No commits, pushes or merge were performed. The subsequent
acceptance below supersedes the pending status; the implementation/evidence above
remain unchanged.


### Human acceptance — 2026-12-09

After the 003b handoff, the human instructed: “Let's implement 003c (I read through
003c and approve)” and requested persistence of the generator design. This accepts
003b for the required transition and delegates 003c verification/documentation.
“Lesson 003b ready” is granted. Approval to execute 003c does not pre-accept its
resulting Sprint 003 closeout, authorize integration, or assign the generator's
implementation.
