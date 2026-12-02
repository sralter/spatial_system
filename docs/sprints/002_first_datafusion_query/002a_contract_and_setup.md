# Lesson 002a — Agree on the query contract and setup

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-02T19:54:54Z

> **Sprint:** 002 · **Workstream:** [First DataFusion integration](README.md) · **Tier:** A
> **Phase:** 1 — assignment · **Handoff:** “Lesson 002a ready” — not granted

**Requires:** Accepted [Sprint 1 closeout](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Blocks:** [002b](002b_first_query.md); this is a hard acceptance dependency.
**Parent record:** [Bundle overview](README.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc),
[dependencies](../../../.rules/dependencies.mdc), and
[Cargo manifest](../../../rust/spatial-core/Cargo.toml).
**Working branch / merge target:** `feature/sprint-002-planning` → `main`;
record the actual execution branch before changing package setup.
**Ownership:** Human decides and accepts the contract/setup; agent assists with
bounded source/documentation investigation and explanations. No code is delegated.

## Objective

Turn the accepted first-query goal into one concrete, affordable implementation
assignment without installing dependencies or writing engine code in this lesson.

**Done when:**

1. Inputs, outputs, error behavior, and independent expected results are agreed.
2. Component location and the runnable example/test shape are agreed.
3. Compatible dependency versions/features, toolchain requirements, installation
   locations, expected download/disk/build costs, and material unknowns are recorded.
4. The human accepts the decisions and identifies what setup execution is authorized.

## Why this lesson exists

The first query should teach a visible path from typed columns to a SQL result.
Choosing unnecessary representations or broad default features could obscure that
path and repeat the old benchmark's setup overhead. Selecting packages and
authorizing their installation are separate decisions under the dependency rule.

## Context walkthrough — what exists

| Artifact | Inspected state / responsibility |
|---|---|
| [lib.rs](../../../rust/spatial-core/src/lib.rs) | `add` scaffold and one unit test; no engine interface. |
| [Cargo.toml](../../../rust/spatial-core/Cargo.toml) | Edition 2024, version 0.1.0, no dependencies. |
| [mise.toml](../../../mise.toml) | Rust `stable` policy; not evidence of the installed compiler version. |
| [Sprint 1](../spatial_edge_platform_sprint_1_v0.0.1.md) | Accepted outcome and boundaries; legacy tools retained, not required. |

Historical notes/binaries in the Rust package are not new engine components.
Inspect relevant Cargo target behavior before prescribing package-wide checks;
do not repair unrelated learning targets during this lesson.

## Approach and alternatives

Prefer using the existing Rust package if inspection confirms a clean, bounded
addition is possible. Confirm rather than assume its location. A new crate is an
alternative only if it avoids a demonstrated ownership/build conflict; do not
create a workspace or move learning files as incidental setup.

Use DataFusion's existing in-memory table path. Verify the selected version's
official documentation/examples for Arrow compatibility, async runtime needs,
minimum Rust version, and feature flags. Include direct dependencies only where
our code uses their APIs; avoid duplicate incompatible Arrow versions. No public
API shape or version is settled by this planning sketch.

## Sketches

Proposed contract for review, not an implemented schema:

| Boundary | Proposed shape |
|---|---|
| Input | Non-null, finite Float64 `x`, `y`, `z`; synthetic Cartesian frame, metres on all axes; no geographic CRS. |
| Table | Registered as `points`; preserve duplicates and the schema even with zero rows. |
| Query | Fixed `SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points;` |
| Output | Exactly one aggregate row; integer count and nullable floating-point mean. Confirm exact Arrow output types against the selected release. |
| Errors | Propagate construction, registration, planning, and execution failures; never turn failure into a valid zero/null answer. |

Do not add a generic input-validation API. Null/non-finite coordinates, arbitrary
schemas, and arbitrary user-submitted SQL are outside the proposed initial scope;
document this limit instead of claiming general support.

Suggested independent cases: Z values `[0, 0, 2, 6]` yield count 4 and mean 2;
zero rows yield count 0 and null mean. Make the first two complete XYZ rows equal
so duplicate preservation is actually checked. Agree on numerical tolerances
and whether a small multi-batch case adds useful coverage.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence to record |
|---|---|---|
| 1 | Confirm package location, relevant targets, and installed compiler/Cargo versions with read-only checks. | Actual paths, versions, and any target conflict. |
| 2 | Check compatible DataFusion/Arrow/runtime APIs using official sources. | Versioned references, features, direct dependencies, and rationale. |
| 3 | Estimate setup impact without installing; identify Cargo cache/build locations and any shared changes. | Expected ranges, basis, uncertainties, and an agreed stop condition if costs exceed scope. |
| 4 | Resolve schema, result types, error contract, fixture cases, interface, and example/test locations. | Accepted choices and concrete files to be changed in 002b/002c. |
| 5 | Update this record and downstream sketches, then present for human acceptance. | Acceptance or open issues; explicit setup authorization status. |

Do not run dependency fetch/build/install commands or modify manifests/lockfiles
as an investigation shortcut. If costs cannot be estimated without a download,
report that limitation and agree on a bounded download before proceeding.

## Acceptance criteria

| # | Criterion | Verification |
|---|---|---|
| 1 | Contract includes ordinary, duplicate, and empty inputs with meaningful expected answers. | Human reviews independent calculations and units. |
| 2 | One package/interface choice fits the existing repository without unrelated moves. | Source, target, caller, and planned file inspection. |
| 3 | Version/features and resource proposal is actionable and honest about unknowns. | Official compatibility evidence; installed tool versions distinguished from policy. |
| 4 | Setup authority and limits are explicit. | Human acceptance recorded; no install claimed or performed by this assessment. |

## Out of scope

Engine code, package installation, manifest/lockfile edits, full SQL security
interfaces, files, filtering, benchmarks, CI, legacy repair, and coursework changes.

## Assumptions

Accepted: human implementation, generated in-memory points, COUNT/AVG, duplicate
and empty semantics. Proposed: details in the sketch, package reuse, exact versions,
features, paths, and costs. No external dataset or committed fixture approval is
needed for synthetic points constructed directly in Rust code.

**Label:** **Lesson 002a ready** — human accepted the documented contract, setup
decision, and resource plan. It does not itself establish installation authority.
**Status / next action:** Draft; human reviews the assignment, then undertakes the
bounded assessment with agent assistance. 002b remains blocked on acceptance.

## Lesson 002a retrospective (Phase 3 — review)

**Not started.**
