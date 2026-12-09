# Sprint 003 — Exact spatial and classification filtering

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-09T17:18:01Z

> **Sprint:** 003 · **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 003c verified and handed off · **Status:** Final Sprint 003 human acceptance pending
> **Working branch:** `feature/003-exact-filtering` · **Merge target:** `main`

## North star

Return the same count/mean-Z aggregate established in Sprint 002, restricted to
points inside an inclusive XYZ box and equal to one requested classification.
Use generated in-memory Arrow data and DataFusion's existing SQL execution.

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
the 003a assessment, 003b implementation and 003c handoff, and otherwise drafts the bundle,
explains choices and reviews work. There is no deadline or agreed sprint duration.
Use this branch for planning, all lessons and final review; no separate planning
merge or temporary worktree is needed.

## Sequencing

| Task | Hard prerequisite | Reason |
|---|---|---|
| 003a | Accepted 002; review of this draft assignment | Agree on bounds, schema, fixture, API and costs before code. |
| 003b | Explicit human acceptance of 003a | Implement only the accepted contract and its focused checks. |
| 003c | Explicit human acceptance of 003b | Review evidence and demonstration, then accept the sprint. |

## Lesson index

| ID | Topic | File | Tier | Status |
|---|---|---|---|---|
| 003a | Contract, fixture and setup assessment | [003a](003a_contract_and_fixture.md) | A | Accepted 2026-12-09 |
| 003b | Bound filtered query and essential checks | [003b](003b_filtered_query.md) | B | Accepted 2026-12-09 |
| 003c | Verification, demonstration and handoff | [003c](003c_verification_and_handoff.md) | B | Verification complete; final human acceptance pending |

Tier A reflects the new public request/schema contract. The implementation remains
one bounded component, without a new package or query framework.

## Exclusions and ownership

No readers, LAS/COPC decoding, pushdown, spatial indexes, CRS transformations,
arbitrary SQL submission, nullable/missing-attribute query semantics, benchmarks,
CI setup, new dependencies, services, bindings, streaming, model inference,
orchestration, Swift UI or device integration. Preserve coursework, legacy
benchmarks and the existing unfiltered API/example. Terrain, models, weather and
Apple-device goals remain in the parent roadmap. No sibling implementation is
assigned by this bundle.

## Handoff labels

| Label | Establishes only |
|---|---|
| Lesson 003a ready | Concrete contract, fixture, source compatibility assessment and resource plan reviewed and explicitly accepted. No runtime implementation established. |
| Lesson 003b ready | Accepted implementation and essential checks, with actual evidence and human acceptance; full sprint review still pending. |
| Lesson 003c ready | Demonstration and verification reviewed; human explicitly accepts Sprint 003 with limitations recorded. |

“Lesson 003a ready” and “Lesson 003b ready” were granted on 2026-12-09;
003c/final sprint acceptance remains pending. Lesson acceptance does not grant
commits, pushes, integration, or implementation of a dependent lesson automatically.
If a human attempt is waived and implementation delegated, provide the teaching
companion required by [task documents](../../../.rules/task_documents.mdc); create
and narrowly allowlist it when that lesson executes, not as an empty placeholder.

## Known gaps and next review action

003a and 003b are human-accepted. The human approved 003c execution on 2026-12-09;
that approval does not pre-accept the resulting closeout. The
[003c retrospective](003c_verification_and_handoff.md#lesson-003c-retrospective-phase-3--review)
and [003c walkthrough](003c_walkthrough.md) record the final evidence review.
All 15 library tests, both exact README demonstrations, scoped Clippy and rustfmt
pass against current committed source. No implementation/test gap required Rust
changes. The known nonfatal macOS unwind-table warning remains; other platforms,
scale, optimized/unwind performance and external readers remain unverified.

The generator design is persisted as proposed [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md).
It remains unimplemented and is tracked in the [backlog](../backlog.md), with a
separate assignment proposed after filtering closeout and before reader work.

Planning evidence: current source, manifest, example, prior handoff, roadmap and
backlog inspected at the context revision above. Planning checks on 2026-12-03 verified local document targets, required lesson
sections, narrow ignore exceptions (four documents visible; other bundle artifacts
ignored), diff whitespace and regenerated repository-map freshness. No Cargo
execution or performance claim. These are documentation checks, not 003a acceptance.
The warning was historically observed during 003b linking and replayed by the
cached 003c commands; these checks do not establish a fresh link. [Backlog](../backlog.md) verification-tooling trigger is
addressed by reusing Cargo/rustfmt/Clippy; CI remains separately deferred.

**Next action:** Human reviews the 003c results/walkthrough and explicitly accepts
Sprint 003 or identifies a bounded remaining concern. Implementation and agent-side
verification are complete; acceptance and integration are distinct. After final
acceptance, separately instruct integration or scope the generator implementation.
No commit, push, merge, generator implementation or Sprint 004 execution is implied.
