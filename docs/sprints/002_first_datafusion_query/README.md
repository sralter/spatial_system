# Sprint 002 — First working DataFusion integration

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-03T21:18:22Z

> **Sprint:** 002 · **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 3 — accepted · **Status:** Sprint 002 accepted and closed by the human on 2026-12-03
> **Working branch:** `feature/002-first-query` · **Merge target:** `main`

Parent: [Sprint 1 closeout and engine sequence](../spatial_edge_platform_sprint_1_v0.0.1.md).
Design: [architecture](../../../.rules/architecture.mdc),
[ADR 0001](../../decisions/0001-prioritize-selective-copc-sql.md).
Process: [task documents](../../../.rules/task_documents.mdc),
[co-authoring](../../../.rules/coauthoring_protocol.mdc).

## North star

Execute this query through DataFusion over a small, generated Arrow table:

```sql
SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points;
```

The human accepted this sprint's outcome and boundaries during Sprint 1 closeout.
This is a first working integration with an existing SQL engine, not a completed
point-cloud reader or a performance claim. DataFusion supplies SQL planning and
aggregation; our work constructs the input, connects it, and verifies the result.

## Why this workstream exists

Inspection at context revision `eca3860b98466409bc492c48c3f31e3915cc1a92`
found only the `add` scaffold and one test in
[lib.rs](../../../rust/spatial-core/src/lib.rs), with no dependencies declared in
[Cargo.toml](../../../rust/spatial-core/Cargo.toml). Historical binaries/learning notes
in that package do not establish engine capability. No runtime checks were run
while initially preparing this bundle. The later 002a assessment inspected context
revision `26e06db4b82ed5713ed2089b81e067e8ad457fb7`; its document updates are
uncommitted relative to that revision at the assessment handoff. Subsequent
002b/002c execution evidence is linked below; those earlier claims are historical.

The first observable outcome is a locally runnable SQL result with independently
known answers. Human implementation is the default; the agent drafts this bundle
and helps investigate, explain, and review. Any delegated implementation must be
explicit and bounded. The human reviewed and delegated the 002a assessment to the
agent on 2026-12-03, waiving the human attempt for that lesson only. No deadline
or sprint duration has been agreed.

## Sequencing

| Task | Hard prerequisite | Reason |
|---|---|---|
| 002a | Accepted Sprint 1 closeout; review of this draft assignment | Resolve the contract, package boundary, and dependency/build costs before downloads or implementation. |
| 002b | Explicit human acceptance of 002a and authorization covering setup costs | Implement only the agreed query path and its essential checks. |
| 002c | Explicit human acceptance of 002b | Complete contract verification, the runnable demonstration, and the human handoff. |

The human accepted 002a and the 002b assignment on 2026-12-03, delegated agent
execution of 002b through verification/retrospective, and waived its human attempt.
The human subsequently directed agent implementation and a teaching walkthrough
for 002c, satisfying the 002b progression gate. Agent-side 002c verification/handoff
is finished. The human explicitly accepted Sprint 002 on 2026-12-03 after
reviewing the work/walkthroughs and reporting that the changes were pushed.

The approved planning branch `feature/sprint-002-planning` was fast-forward merged
into local `main` at `5927302`; `feature/002-first-query` was then created for the
remaining Sprint 002 work, as explicitly requested. This one-time transition is
recorded rather than retroactively presenting planning and implementation as one
branch. Future bundles use one branch across all phases under the
[Git workflow](../../../.rules/documentation_commits.mdc#working-branches).
Keep this branch for the remaining lessons and final sprint review; merge only
when applicable checks pass and the human approves the resulting work.

## Lesson index

| ID | Topic | File | Tier | Status |
|---|---|---|---|---|
| 002a | Contract and setup decision | [002a](002a_contract_and_setup.md) | A | Accepted by human on 2026-12-03 |
| 002b | First SQL result and essential checks | [002b](002b_first_query.md) | B | Accepted as part of final Sprint 002 acceptance, 2026-12-03 |
| 002c | Verification and handoff | [002c](002c_verification_and_handoff.md) | B | Accepted as part of final Sprint 002 acceptance, 2026-12-03 |

Tier A reflects the Arrow/DataFusion boundary and dependency decision, not
permission to expand the sprint. The expected fixture is tiny and created in Rust
code; no dataset acquisition or separate binary fixture is needed.

## Teaching companions

The human requested in-depth retrospective teaching material after the waived
implementation attempts. Read the [002a decision walkthrough](002a_walkthrough.md)
for the assessment/design choices and the [002b code walkthrough](002b_walkthrough.md)
for the implemented Rust/Arrow/DataFusion path, tests, and measured build-artifact
sizes. The [002c verification walkthrough](002c_walkthrough.md) explains the added
empty-batch case and final evidence review. These share their task identities and
this sprint branch; they are not new assignments or proof of human acceptance.
Sprint acceptance is now recorded; branch integration remains a separate action.

## Exclusions and ownership

No file readers, spatial/classification predicates, COPC pruning, custom SQL
parser or aggregator, services, bindings, new CI, benchmark framework, or legacy
tooling cleanup. Preserve coursework and existing notes. The assessed 002a proposal reuses
`rust/spatial-core/` without reorganizing its historical notes or binary targets.

Later filtering belongs to proposed Sprint 003. Reader integration, performance,
edge/distributed/hybrid modes, and clients remain later scoped work. Neither the
agent nor the human has an additional sibling implementation assignment here.

## Handoff labels

| Label | Establishes only |
|---|---|
| Lesson 002a ready | Contract, location, versions/features, and resource plan are documented and explicitly accepted. Downloads still require covered authorization. |
| Lesson 002b ready | First query and essential checks executed, explained, and explicitly accepted; full sprint acceptance was subsequently granted on 2026-12-03. |
| Lesson 002c ready | Verification and demonstration evidence reviewed; human explicitly accepts the sprint handoff and records remaining gaps. |

No label is granted by drafting it. Task acceptance does not authorize a commit,
push, merge, installation outside agreed costs, or the next sprint's implementation.

## Evidence, open decisions, and next action

Accepted: in-memory XYZ data, declared units, duplicate preservation, count zero
and null mean for empty input, independent expected results, human implementation,
and no files/filtering in this sprint. See the accepted parent closeout.

The [002a assessment](002a_contract_and_setup.md#assessment-concrete-implementation-and-setup-proposal)
now proposes the exact schema, native helper interface, future file paths,
DataFusion 56.0.0 with SQL-only optional features, Tokio 1.54.1 for tests/examples,
and scoped checks. The human accepted these choices and the resource envelope
and authorized their execution in 002b.

The original disk constraint is resolved by independent human cleanup. Agent
preflight observed approximately 60 GiB free; the accepted 12 GiB starting
requirement, 2 GiB cache-growth and 6 GiB build budgets remain unchanged. Use one
existing Cargo cache/target tree and synthetic in-memory points; no generated data
files or unnecessary environments. The agent performed no cleanup.

Planning verification on 2026-12-02: source/manifest and closeout inspected;
document links, template sections, ignore scope, diff whitespace, and repository-map
freshness checked before handoff. No Cargo builds, installs, benchmark runs, or
manual engine execution were performed. See each lesson for future evidence.

002b verification on 2026-12-03: five scoped library tests passed, the example
printed `point_count=4 mean_z=2`, and scoped Clippy with warnings denied plus
formatting checks passed. Registry storage was about 207 MiB and package target
about 2.19 GiB, within the accepted budgets. Test/example links succeeded with an
Apple unwind-table warning; see the [002b retrospective](002b_first_query.md#lesson-002b-retrospective-phase-3--review)
for commands, source context, costs, known limits, and next review action.

002c verification on 2026-12-03: six scoped library tests passed (five query cases
plus scaffold), the exact README example printed `point_count=4 mean_z=2`, and
Clippy/formatting passed. One typed-zero-row-batch test was added; no production
query/example algorithm, dependency, or profile changed. See the
[002c retrospective](002c_verification_and_handoff.md#lesson-002c-retrospective-phase-3--review)
for source fingerprint, commands, resource observations, and the known linker warning.

## Final acceptance — 2026-12-03

The human stated, “We can now declare sprint 002 accepted,” after reporting that
changes were pushed and that the walkthroughs were helpful. Sprint 002 and its
lessons are accepted and closed. Accepted implementation/handoff revision:
`9e0b63eb1ea270368d742912d0f657d002b686de`. This acceptance entry is a later, uncommitted documentation update;
it is not part of that revision.

The six-test result, example output, known macOS linker warning, scope limitations,
and storage observations remain as recorded in 002c. No new runtime verification
is implied by acceptance. Branch integration is a separate action; no commit,
push, merge, or branch deletion was performed to record this disposition. The next
proposed assignment is scoping Sprint 003's exact in-memory filtering contract;
no Sprint 003 implementation or bundle drafting is authorized by this closeout.
