# Lesson 003c — Verify and explain exact selection

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-09T19:04:22Z

> **Sprint:** 003 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — accepted filtering handoff; bundle extended with 003d · **Handoff:** “Lesson 003c ready” — granted 2026-12-09

**Requires:** Explicit human acceptance of [003b](003b_filtered_query.md).
**Blocks:** Sprint 003 acceptance and dependent Sprint 004 implementation.
**Parent record:** [Bundle overview](README.md); [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc), [secure SQL](../../../.rules/secure_sql.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/003-exact-filtering` → `main`; retain throughout this bundle.
**Ownership:** Human accepted 003b and delegated 003c execution on 2026-12-09, additionally requesting durable generator-design tracking. Agent verifies and documents; human owns final Sprint 003 acceptance.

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
The original draft was unexecuted; actual execution and remaining review are recorded below.

**Label:** **Lesson 003c ready** — final verification/demonstration reviewed and
human explicitly accepts Sprint 003, with remaining limitations recorded.
**Status / next action:** Filtering handoff accepted; the human extended Sprint
003 with [003d](003d_seeded_fixture_generator.md). The original
[003c walkthrough](003c_walkthrough.md) preserves verification vintage. Expanded
bundle acceptance awaits 003d review. The generator design is persisted in [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md).

## Lesson 003c retrospective (Phase 3 — review)

### Outcome and delegation

On 2026-12-09 the human accepted the 003b transition and delegated 003c after
reading its task. Agent reviewed the current contract, implementation, tests,
examples and usage documentation, executed the published scoped checks, and
created the [003c teaching walkthrough](003c_walkthrough.md). No meaningful
implementation/test gap was found; no Rust source, tests, examples, dependency,
profile or runtime configuration needed modification. Existing tests were reused.

The separately requested generator design was moved from 003a's embedded proposal
into [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md), its
new authoritative home. 003a retains a link at the existing heading; the component
README, overview and backlog link the durable record. Status is **Proposed**,
implementation unassigned; no RNG dependency or generator code was added.
The design's sequencing remains a proposal, not an assigned sprint.

### Acceptance rubric and evidence review

| Criterion | Source/evidence reviewed | Result |
|---|---|---|
| 1: Ordinary/boundary/asymmetric/classes | `query_filtered_points` fixed seven-condition SQL and typed binding; individual 18-row membership test, combined 11/1 fixture, asymmetric 1/22 test, class 3 1/2 and codes 0/255 tests. | All corresponding tests pass; no missing boundary/class criterion found. |
| 2: Invalid versus empty | Bounds/declared-field validation precedes MemTable, including with no batches. Invalid bounds/schemas and incompatible batches return Plan errors. Four valid empty cases assert 0/null. | All corresponding tests pass; errors are propagated, not replaced by empty results. |
| 3: Published demonstrations | Exact component README commands; original four-row Z sum 8 gives mean 2; filtered 11-row Z sum 11 gives mean 1. Example literals inspected against the accepted fixture. | Observed outputs exactly match: `point_count=4 mean_z=2` and `point_count=11 mean_z=1`. |
| 4: Regression/tooling/limits | Original six and nine filtered tests, shared structural result assertions, both examples, Clippy/rustfmt; offline/two-job scoped targets. | 15 tests pass; both examples and checks pass. Existing nonfatal linker warning retained below. |
| 5: Human acceptance | Human approved execution of 003c; walkthrough and final results delivered for review. | **Pending final Sprint 003 acceptance**; no claim of confirmed understanding. |

The detailed test-name mapping remains in the
[003b retrospective](003b_filtered_query.md#contract-to-check-map); it was verified
against current source rather than copied into another test framework. Source
review confirms no caller-selected SQL or value interpolation, no Rust loop
implementing the production filter, and no public-field bypass of entry validation.
Batch splitting preserves record occurrences. Shared assertions verify exact
field names/types/nullability and one aggregate row, while allowing metadata.

### Verification — 2026-12-09

Context revision: clean `feature/003-exact-filtering` at
`b775b2d47de11fbd67ec38383a2f01aff9d4fd97`. Runtime checks apply to that committed
Rust source; this handoff adds only uncommitted documentation, its narrow ignore
exception and regenerated navigation map. Darwin arm64, rustc 1.98.1,
Cargo 1.98.1, unchanged DataFusion 56.0.0 lockfile.

Commands executed from the repository root:

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example filtered_query --locked --offline --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --example filtered_query --locked --offline --jobs 2 -- -D warnings
rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs rust/spatial-core/examples/filtered_query.rs
```

| Check | Observed result |
|---|---|
| Library tests | **15 passed, 0 failed**; test execution 0.27 seconds, Cargo preparation 0.41 seconds. |
| first_query | Exit 0; `point_count=4 mean_z=2`; Cargo preparation 0.11 seconds. |
| filtered_query | Exit 0; `point_count=11 mean_z=1`; Cargo preparation 0.16 seconds. |
| Scoped Clippy | Exit 0, no warnings; Cargo reported 0.28 seconds. |
| rustfmt | Exit 0, no formatting differences. |

Cached test/example invocations emitted the known nonfatal `__eh_frame` compact
unwind-table size warning. They were not clean rebuilds, and warning replay does
not establish that a fresh link occurred. No new Xcode license failure or test
failure was observed. The earlier blocker/metadata-assertion correction remains
preserved in 003b's retrospective. Reported timings are local command output,
not a performance benchmark.

Preflight `df -k .`: 171,600,000 KiB available (~163.7 GiB).
`du -sk rust/spatial-core/target /Users/sra/.cargo/registry`:
2,948,012 KiB target (~2.81 GiB), 212,312 KiB registry/cache (~0.20 GiB).
Existing artifacts reused; retained two-job, 12 GiB starting free, 3 GiB observed
free stop, 6 GiB target growth and 2 GiB cache expansion envelope. No downloads,
new environments, datasets, additional build tree or cleanup. Final `df -k`/`du -sk` snapshots were unchanged: 171,600,000 KiB available,
2,948,012 KiB target and 212,312 KiB registry/cache; no observed growth.

Final documentation verification: 122 local file-link targets and 14 heading/
explicit anchors passed across 11 documents. The anchor check exposed an existing
single-hyphen link to 003a's generator heading; an explicit stable anchor now
preserves that link while the section points to ADR 0002. The new ADR and 003c
walkthrough are visible to Git; an unrelated bundle artifact remains ignored.
`git diff --check` passed after correcting a trailing blank line.
`tools/.venv/bin/python tools/repo_map.py` refreshed the navigation map and
`tools/.venv/bin/python tools/repo_map.py --check` passed for the final tree.

### Teaching, limits and next action

The [003c walkthrough](003c_walkthrough.md) explains how to trace the validation,
parameter order, membership and aggregate evidence without duplicating 003b's
implementation narrative. Delivered prose/checks do not establish human
understanding or acceptance.

Other platforms, optimized builds, unwind performance, scale, external-data
validation, readers/pushdown, CRS transformations, nullable/nonfinite point
semantics and generator execution remain unverified or unimplemented. No new
benchmark, broad historical binary suite or CI setup was needed for this handoff.

Agent verification is complete. Human reviews the results and limitations and
explicitly accepts Sprint 003 or identifies a bounded concern. Until then,
“Lesson 003c ready” and final sprint acceptance remain pending. No commit, push,
merge, generator implementation or Sprint 004 execution is authorized by this
checkpoint.


### Acceptance and scope amendment — 2026-12-09

The human reported pushing the changes, stated they were ready to close out 003,
and requested generator implementation now as 003d within this bundle. This
accepts the completed filtering handoff and its stated limitations. “Lesson 003c
ready” is granted for that reviewed filtering scope. The original rubric/pending
status above records the earlier handoff, superseded by this acceptance.

Sprint 003 is extended, rather than marked finally closed: [003d](003d_seeded_fixture_generator.md)
now covers the generator and becomes the final implementation/review checkpoint.
This changes the original sequencing/exclusion and final-ready label scope; it
assigns no reader work, automatic commit, push or merge. No remote push was
performed or independently verified by the agent.
