# Sprint 003 — Exact spatial and classification filtering

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 003 · **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** Closed · **Status:** Expanded Sprint 003 explicitly human-accepted 2026-12-09
> **Working branch:** `feature/003-exact-filtering` · **Merge target:** `main`

## North star

Return the same count/mean-Z aggregate established in Sprint 002, restricted to
points inside an inclusive XYZ box and equal to one requested classification.
Use generated in-memory Arrow data and DataFusion's existing SQL execution.
The human extended this bundle on 2026-12-09 with a reusable, versioned seeded
Rust generator (003d), so varied inputs can be rebuilt without dataset files.

Design references: [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md#roadmap-clarification--2026-12-03),
[ADR 0001](../../decisions/0001-prioritize-selective-copc-sql.md),
[architecture](../../../.rules/architecture.mdc), and
[secure SQL](../../../.rules/secure_sql.mdc).
The accepted contract and independent fixture have one home in [003a](003a_contract_and_fixture.md).

## Why this workstream exists

At inspected context revision `87bda69f38208ad5689893e4df55f90c3bd61915`,
[Sprint 002](../002_first_datafusion_query/README.md) is accepted and integrated.
[query.rs](../../../rust/spatial-core/src/query.rs) registers caller-supplied XYZ
batches as a MemTable and executes one fixed unfiltered aggregate.
[first_query.rs](../../../rust/spatial-core/examples/first_query.rs) demonstrates it.
The existing tests cover duplicates, empty inputs, batch independence and a schema
mismatch. Six passing library tests are recorded in 002c; they were not rerun during
this planning pass. That baseline had no filtered query/classification column.
003b now adds the separate filtered helper and its focused tests/example.

The new learning outcome is precise selection semantics and safe query values,
not faster execution. The human implements by default; the agent was delegated
the 003a assessment, 003b implementation, 003c handoff and 003d generator, and otherwise drafts the bundle,
explains choices and reviews work. There is no deadline or agreed sprint duration.
Use this branch for planning, all lessons and final review; no separate planning
merge or temporary worktree is needed.

## Sequencing

| Task | Hard prerequisite | Reason |
|---|---|---|
| 003a | Accepted 002; review of this draft assignment | Agree on bounds, schema, fixture, API and costs before code. |
| 003b | Explicit human acceptance of 003a | Implement only the accepted contract and its focused checks. |
| 003c | Explicit human acceptance of 003b | Review filtering evidence and demonstration; accepted before the 003d extension. |
| 003d | Accepted 003c and explicit 2026-12-09 scope extension | Implement the ADR 0002 generator, then review the expanded bundle. |

## Lesson index

| ID | Topic | File | Tier | Status |
|---|---|---|---|---|
| 003a | Contract, fixture and setup assessment | [003a](003a_contract_and_fixture.md) | A | Accepted 2026-12-09 |
| 003b | Bound filtered query and essential checks | [003b](003b_filtered_query.md) | B | Accepted 2026-12-09 |
| 003c | Verification, demonstration and handoff | [003c](003c_verification_and_handoff.md) | B | Accepted filtering handoff 2026-12-09 |
| 003d | Seeded Rust fixture generator | [003d](003d_seeded_fixture_generator.md) | B | Accepted 2026-12-09 |

Tier A reflects the new public request/schema contract. The implementation remains
one bounded component, without a new package or query framework.

## Exclusions and ownership

No readers, LAS/COPC decoding, pushdown, spatial indexes, CRS transformations,
arbitrary SQL submission, nullable/missing-attribute query semantics, benchmarks,
CI setup, unrelated new dependencies, services, bindings, streaming, model inference,
orchestration, Swift UI or device integration. Preserve coursework, legacy
benchmarks and the existing unfiltered API/example. Terrain, models, weather and
Apple-device goals remain in the parent roadmap. No sibling implementation is
assigned by this bundle. 003d is the scoped exception to the original no-new-
dependencies exclusion: direct cached rand_chacha for the accepted generator
direction, with its version-1 contract in [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md).

## Handoff labels

| Label | Establishes only |
|---|---|
| Lesson 003a ready | Concrete contract, fixture, source compatibility assessment and resource plan reviewed and explicitly accepted. No runtime implementation established. |
| Lesson 003b ready | Accepted implementation and essential checks, with actual evidence and human acceptance; full sprint review still pending. |
| Lesson 003c ready | Filtering demonstration/verification accepted; originally the final label, amended when the human added 003d. |
| Lesson 003d ready | Added generator implementation/checks reviewed and human accepts the expanded Sprint 003 with limitations recorded. |

“Lesson 003a ready” and “Lesson 003b ready” were granted on 2026-12-09;
“Lesson 003c ready” was granted with the 003d extension. “Lesson 003d ready” and expanded Sprint 003 acceptance were granted on
2026-12-09 by the human’s explicit sprint approval. Lesson acceptance does not grant
commits, pushes, integration, or implementation of a dependent lesson automatically.
If a human attempt is waived and implementation delegated, provide the teaching
companion required by [task documents](../../../.rules/task_documents.mdc); create
and narrowly allowlist it when that lesson executes, not as an empty placeholder.

## Known gaps and next review action

003a–003c are human-accepted. The human then extended the bundle with 003d on
2026-12-09; the filtering evidence below retains its original scope/vintage. The
[003c retrospective](003c_verification_and_handoff.md#lesson-003c-retrospective-phase-3--review)
and [003c walkthrough](003c_walkthrough.md) record the final evidence review.
All 15 library tests, both exact README demonstrations, scoped Clippy and rustfmt
pass against current committed source. No implementation/test gap required Rust
changes. The known nonfatal macOS unwind-table warning remains; other platforms,
scale, optimized/unwind performance and external readers remain unverified.

The generator direction in [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md)
is assigned to [003d](003d_seeded_fixture_generator.md), tracked in the
[backlog](../backlog.md). That instruction supersedes the earlier proposed
separate-task sequencing. The bundle stays on this branch through review.

Planning evidence: current source, manifest, example, prior handoff, roadmap and
backlog inspected at the context revision above. Planning checks on 2026-12-03 verified local document targets, required lesson
sections, narrow ignore exceptions (four documents visible; other bundle artifacts
ignored), diff whitespace and regenerated repository-map freshness. No Cargo
execution or performance claim. These are documentation checks, not 003a acceptance.
The warning was historically observed during 003b linking and replayed by the
cached 003c commands; these checks do not establish a fresh link. [Backlog](../backlog.md) verification-tooling trigger is
addressed by reusing Cargo/rustfmt/Clippy; CI remains separately deferred.

## Final acceptance — 2026-12-09

The human explicitly approved Sprint 003, including 003d and its recorded limits.
Accepted context revision: `d05055fdd96f62f936abc415759061b62d869af6`. The
[003d retrospective](003d_seeded_fixture_generator.md#final-human-acceptance--2026-12-09)
records this acceptance. Twenty-one tests, three examples and scoped checks are
prior executed evidence, not newly rerun checks for this closeout. The nonfatal
macOS linker warning and unverified scale/other-platform behavior remain visible.

**Next action:** Review [Sprint 004](../004_local_reader/README.md) as the first of
the human-requested 004–007 drafts. The human approved a planning-only exception
on this branch; future execution uses one dedicated branch per bundle after
separately authorized prerequisite/planning integration. No merge or future
implementation is implied by sprint acceptance or drafting.
