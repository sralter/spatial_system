# Sprint 002 — First working DataFusion integration

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-03T15:56:55Z

> **Sprint:** 002 · **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 3 — 002a review · **Status:** Agent assessment complete; acceptance pending
> **Working branch:** `feature/sprint-002-planning` · **Merge target:** `main`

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
uncommitted relative to that revision. Engine execution remains unverified.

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

002a assessment executed on `feature/sprint-002-planning` and is now in Phase 3
review. No setup or engine implementation has started. Passing assessment checks
or accepting the bundle plan does not replace acceptance of individual lessons.
Continue this feature branch for document review; record the actual branch again
before 002b execution if integration changes it.

## Lesson index

| ID | Topic | File | Tier | Status |
|---|---|---|---|---|
| 002a | Contract and setup decision | [002a](002a_contract_and_setup.md) | A | Agent assessment complete; human acceptance pending |
| 002b | First SQL result and essential checks | [002b](002b_first_query.md) | B | Draft; blocked on accepted 002a |
| 002c | Verification and handoff | [002c](002c_verification_and_handoff.md) | B | Draft; blocked on accepted 002b |

Tier A reflects the Arrow/DataFusion boundary and dependency decision, not
permission to expand the sprint. The expected fixture is tiny and created in Rust
code; no dataset acquisition or separate binary fixture is needed.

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
| Lesson 002b ready | First query and essential checks executed, explained, and explicitly accepted; full sprint acceptance is pending. |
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
and scoped checks. These choices and the resource envelope await human acceptance.

A concrete preflight gap is disk space: about 7.0 GiB free was observed on
2026-12-03; the proposed first-build envelope starts at 12 GiB free. No cleanup,
relocation, dependency downloads, or installs are authorized. Review the contract and choose
the disk/resource approach before authorizing 002b setup. The 002a retrospective
records the actual assessment; 002b/002c remain `Not started`.

Planning verification on 2026-12-02: source/manifest and closeout inspected;
document links, template sections, ignore scope, diff whitespace, and repository-map
freshness checked before handoff. No Cargo builds, installs, benchmark runs, or
manual engine execution were performed. See each lesson for future evidence.
