# Sprint 006 — Conservative COPC candidate pruning

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-18T22:59:31Z

> **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 2 — execution · **Status:** Complete; Sprint 006 human-accepted 2026-12-18. Integration into `main` is a separate human Git step
> **Planning branch:** `feature/003-exact-filtering` · **Merge target:** `main`
> **Execution branch:** `feature/006-selective-copc`, from `main` at `7b14fd8` (Sprint 005 integrated)

## North star

Skip provably irrelevant COPC candidates while preserving the full-scan query answer and exact residual predicates.

This is one of the 004–007 drafts explicitly requested after the human accepted
Sprint 003 on 2026-12-09. The human approved keeping this multi-bundle planning
pass on the current branch as an exception to the normal one-branch-per-bundle
workflow. After separately authorized integration makes accepted prerequisites and
these drafts available on `main`, create the named execution branch from `main`
at kickoff and retain it for this bundle. No branch creation/commit/merge is
performed by writing this plan.

Design references: [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md),
[architecture](../../../.rules/architecture.mdc),
[co-authoring](../../../.rules/coauthoring_protocol.mdc),
[task-document format](../../../.rules/task_documents.mdc).

## Why this workstream exists

A useful index reduces candidate work without changing the query answer. COPC
already organizes point chunks for spatial access. Reuse that organization and a
suitable existing reader; do not construct another spatial index or equate
hierarchy overlap with exact point membership.

Inspected planning baseline: `d05055fdd96f62f936abc415759061b62d869af6`. It contains the accepted in-memory
filtering query and versioned Arrow generator, not this future capability. Its
21-test/three-example evidence lives in
[003d](../003_exact_filtering/003d_seeded_fixture_generator.md); no Cargo check was
rerun or attributed to future code during drafting. Later bundles must revalidate
the actual preceding implementation rather than assume these proposed paths/APIs
were delivered. No dates, sprint durations or deadlines are promised.

## Context primer and how to attempt the lessons

Learn AABB overlap as a necessary-condition test, false positives versus false
negatives, expression trees, residual predicates and Inexact filter support. Draw
a touching face and a disjoint candidate before reading code. All exact matches
must remain in the candidate set; residual evaluation can remove extra points but
cannot recover an omitted one.

The COPC fixture/reader is a real new gate if 004 used plain LAS. Library APIs,
compression costs, valid multichunk generation and full-resolution selection must
be established in 006a. An async non-Send reader is not made safe by putting it in
Arc or asserting an unsafe marker trait. Keep a same-source full-scan mode and
its independent row expectations throughout.

Human implementation is the default. Before starting a lesson, read its context
walkthrough, calculate its worked example, inspect the actual prerequisite APIs,
and identify its single stopping point. The staged route and hints are available
as needed; you do not need a compulsory unaided attempt. Ask the agent for a hint,
concept explanation or review without delegating the implementation. An explicit
request can delegate that lesson only, with the required teaching companion; no
empty post-implementation walkthroughs are created in advance.

## Sequencing

**Hard entry gate:** Accepted Sprint 005; review and explicitly assign 006a. Acceptance of 006a gates its implementation lessons.

Work in order: **006a → 006b → 006c**. Each lesson is an independently reviewable assignment;
its human acceptance gates the next. All four future drafts may be read now, but
that is planning, not authorization to execute them together. Refresh downstream
choices when reader/API/fixture feasibility changes. Split a newly discovered
supporting component instead of silently expanding a lesson.

## Lesson index

| ID | Topic | Tier | Status |
|---|---|---|---|
| 006a | [Reader/fixture/conservative-selection assessment](006a_copc_selection_contract.md) · [walkthrough](006a_walkthrough.md) | A | Complete; human accepted 2026-12-16 |
| 006b | [Candidate scan with exact residuals](006b_conservative_candidate_scan.md) · [walkthrough](006b_walkthrough.md) | B | Complete; human accepted 2026-12-18 |
| 006c | [Equivalence and observed skipped-work handoff](006c_pruning_verification_and_handoff.md) · [walkthrough](006c_walkthrough.md) | B | Complete; human accepted 2026-12-18 |

## Decisions and remaining gates

| Decision | Draft recommendation / entry gate |
|---|---|
| Reader | **Accepted 2026-12-16 (006a):** copc-rs 0.5.0 with `las` pinned `=0.9.5`; `las 0.11.2`+`laz` independent baseline; panics caught — [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md). |
| Fixture | **Generated (006a):** synthetic v1, 10 rows in 4 chunks incl. root and a face point; [layout and expected queries](006a_copc_selection_contract.md#7-fixture-v1-and-independent-expectations). |
| Predicate subset | **Accepted 2026-12-16, from observed DataFusion 56 forms:** finite `x/y/z >=`/`<=` Float64 literals Inexact; everything else Unsupported ([006a §4](006a_copc_selection_contract.md#4-expression-subset-from-actual-datafusion-56-plans)). |
| Correctness | Conservative native bounds, all-resolution record coverage, Inexact support and retained exact residual; class remains residual. |
| Evidence | **Accepted 2026-12-16:** planned decode count (`size_hint`) and decoder-requested bytes via a counting `Read`; neither is disk I/O ([006a §6](006a_copc_selection_contract.md#6-skipped-work-signals-by-layer)). |

Relevant primary background is the [COPC specification](https://copc.io/);
release/API choices and geometry/numeric behavior remain assessment questions.
No online source is proof that the project has integrated that reader.

Concrete file/module names in lessons are proposals. Finalize them at the first
assessment and update dependent drafts. Syntactic examples/pseudocode are partial
scaffolds, not compiler-checked patches or guaranteed third-party signatures.
Source claims identify the inspected release; current online docs are reading
pointers and must be pinned/rechecked before use.

## Resource and verification envelope

This planning pass authorizes documentation only: no installation, file generation,
external dataset access/download, compilation, benchmark or source implementation.
At the first lesson's kickoff, record actual selected versions/features/licenses,
cache/target locations, free disk, expected downloads/build cost and unknowns.
Retain the prior proposed starting allowance of 12 GiB free, two build jobs,
stop below 3 GiB observed free, and ceilings of 6 GiB additional target growth
and 2 GiB cache expansion unless a separately agreed need changes them. Available
space does not justify expanding the task. These are disk checks, not RAM limits.

Use the existing Cargo cache and `rust/spatial-core/target`; no duplicate build
tree or environment by default. If a required package is not cached, stop that
setup step for a concrete cost/access decision instead of silently retrying online.
Future fixture files stay ignored and use the agreed temporary/unique-run layout;
version code recipes and small human-readable metadata. Protect retained input
from overwrite. Any real source requires explicit asset/provenance agreement.

After an implementation lesson is assigned, the routine baseline check is:

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
```

This command may compile/write artifacts and is **not** an instruction to run
future tests during planning. Add only the actual new/affected example targets
to `cargo run` and scoped Clippy; use explicit changed Rust files for rustfmt so
historical learning binaries are not swept into the task. Dependency setup may
need one accepted offline lockfile update before locked checks. Record actual
commands, versions, source revision/dirty state, results and warnings in the lesson
that executed them; do not infer human acceptance from successful checks.

## Exclusions and ownership

No custom COPC writer/parser/index, temporal/class indexes, exact pushdown claim,
LOD/display sampling, remote range I/O, parallel fetch orchestration, benchmark
conclusions or source/ceiling expansion without agreement.

Preserve coursework and noncanonical benchmarks. No commit, push, integration,
publication or dependent capability is implied by drafting or task acceptance.
Agent assistance must not quietly become a completed human assignment.

## Handoff labels

Each lesson's ready label requires its stated evidence and explicit human
acceptance. The final lesson ready label also requires Sprint 006 acceptance:
selective and full-scan exact answers agree with independent fixture expectations,
residuals remain correct, and at least one real case demonstrably skips candidate
work under the accepted observation method. Future implementation is still a separate instruction. All labels are
currently ungranted; no execution/experiment or human understanding is asserted.

## Final acceptance — 2026-12-18

The human accepted Sprint 006 on 2026-12-18 (“I accept sprint 006”), granting
**Lesson 006c ready** and the bundle label. Delivered: `LocalPointTable::open_copc`
with Selective and FullScan modes over copc-rs 0.5.0 ([ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md)),
fixture v1 tooling, and 19 hand-derived cases that agree in both modes, 14 of which
plan fewer decodes. Evidence at `cc75299`: 70 library and 3 example tests, clippy,
rustfmt and the `copc_query_evidence` table. Retained limits: single-page sources
up to 1 MiB on synthetic fixture v1 only; no timing, memory, real-data or remote
claims; unprobed corrupt compressed bytes. See the
[006c handoff](006c_pruning_verification_and_handoff.md#gaps-and-handoff-to-sprint-007).
Acceptance does not authorize Sprint 007 implementation. The human performs the
merge into `main` and creates the 007 branch.

## Next review action

**2026-12-18:** The human accepted 006b (committed as `c13b2ac`) and delegated
006c. 006c is executed: 19 hand-derived cases agree in both modes, and 14 plan fewer
decodes. The human reviews the
[006c retrospective and Sprint 007 handoff](006c_pruning_verification_and_handoff.md#lesson-006c-retrospective-phase-3--review)
and [walkthrough](006c_walkthrough.md), then decides on 006c and Sprint 006
acceptance. The `target` directory has used about 5.3 of the bundle's 6 GiB growth
ceiling. The 006c diff is uncommitted.

Original planning note: review the first assessment lesson and revise proposed
decisions before kickoff. For later bundles, first accept the actual prerequisite
sprint and recheck this draft against its delivered code. This is the human attempt's preparation material,
not an agent-only work order or a claim that the future system already exists.
