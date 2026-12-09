# Sprint 003 — Exact spatial and classification filtering

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-09T14:28:15Z

> **Sprint:** 003 · **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 003a assessment complete · **Status:** Human acceptance pending; runtime implementation not started
> **Working branch:** `feature/003-exact-filtering` · **Merge target:** `main`

## North star

Return the same count/mean-Z aggregate established in Sprint 002, restricted to
points inside an inclusive XYZ box and equal to one requested classification.
Use generated in-memory Arrow data and DataFusion's existing SQL execution.

Design references: [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md#roadmap-clarification--2026-12-03),
[ADR 0001](../../decisions/0001-prioritize-selective-copc-sql.md),
[architecture](../../../.rules/architecture.mdc), and
[secure SQL](../../../.rules/secure_sql.mdc).
The proposed contract and independent fixture have one home in [003a](003a_contract_and_fixture.md).

## Why this workstream exists

At inspected context revision `87bda69f38208ad5689893e4df55f90c3bd61915`,
[Sprint 002](../002_first_datafusion_query/README.md) is accepted and integrated.
[query.rs](../../../rust/spatial-core/src/query.rs) registers caller-supplied XYZ
batches as a MemTable and executes one fixed unfiltered aggregate.
[first_query.rs](../../../rust/spatial-core/examples/first_query.rs) demonstrates it.
The existing tests cover duplicates, empty inputs, batch independence and a schema
mismatch. Six passing library tests are recorded in 002c; they were not rerun during
this planning pass. No filtered query or classification column is implemented.

The new learning outcome is precise selection semantics and safe query values,
not faster execution. The human implements by default; the agent was delegated
the 003a assessment and otherwise drafts the bundle, explains choices and reviews
work. There is no deadline or agreed sprint duration.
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
| 003a | Contract, fixture and setup assessment | [003a](003a_contract_and_fixture.md) | A | Assessment complete; human acceptance pending |
| 003b | Bound filtered query and essential checks | [003b](003b_filtered_query.md) | B | Draft; awaits accepted 003a |
| 003c | Verification, demonstration and handoff | [003c](003c_verification_and_handoff.md) | B | Draft; awaits accepted 003b |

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

None of these labels is granted by this draft. Lesson acceptance does not grant
commits, pushes, integration, or implementation of a dependent lesson automatically.
If a human attempt is waived and implementation delegated, provide the teaching
companion required by [task documents](../../../.rules/task_documents.mdc); create
and narrowly allowlist it when that lesson executes, not as an empty placeholder.

## Known gaps and next review action

The assessed API, schema and error choices in 003a await human acceptance. The installed
DataFusion 56.0.0 source documents `DataFrame::with_param_values`; the planned
seven-parameter query and UInt8 binding have not been executed. 003a source
assessment supports typed binding; runtime compatibility is checked in 003b
without new dependencies.

Planning evidence: current source, manifest, example, prior handoff, roadmap and
backlog inspected at the context revision above. Planning checks on 2026-12-03 verified local document targets, required lesson
sections, narrow ignore exceptions (four documents visible; other bundle artifacts
ignored), diff whitespace and regenerated repository-map freshness. No Cargo
execution or performance claim. These are documentation checks, not 003a acceptance.
The existing nonfatal macOS linker warning remains a prior limitation, not a
newly observed result. [Backlog](../backlog.md) verification-tooling trigger is
addressed by reusing Cargo/rustfmt/Clippy; CI remains separately deferred.

**Next action:** Review the [003a assessment and retrospective](003a_contract_and_fixture.md#lesson-003a-retrospective-phase-3--review)
and [teaching walkthrough](003a_walkthrough.md), then explicitly accept or request
revisions. The seeded Rust generator is designed in 003a only, per the human's
2026-12-09 choice; its later implementation needs a separate assignment and direct
dependency agreement. No generator or filtered-query code has been implemented.
003b/003c remain unexecuted and not delegated.
