# Sprint 005 — SQL over one local point-cloud source

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-14T21:37:49Z

> **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 3 — closed · **Status:** All lessons and final Sprint 005 human-accepted 2026-12-14; integration pending
> **Planning branch:** `feature/003-exact-filtering` · **Merge target:** `main`
> **Working execution branch:** `feature/005-local-source-sql`, created from locally integrated `main` at `04fa82b082b971536ca150969be84767ac663603` on 2026-12-11

## North star

Register the accepted reader boundary with DataFusion and execute the existing fixed aggregate with a full scan before introducing pruning.

This is one of the 004–007 drafts explicitly requested after the human accepted
Sprint 003 on 2026-12-09. The human approved keeping this multi-bundle planning
pass on the current branch as an exception to the normal one-branch-per-bundle
workflow. After separately authorized integration makes accepted prerequisites and
these drafts available on `main`, create the named execution branch from `main`
at kickoff and retain it for this bundle. The human subsequently accepted Sprint 004 and explicitly authorized its local
integration and this new bundle branch on 2026-12-11. Both are complete; no push.

Design references: [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md),
[architecture](../../../.rules/architecture.mdc),
[co-authoring](../../../.rules/coauthoring_protocol.mdc),
[task-document format](../../../.rules/task_documents.mdc).

## Why this workstream exists

Reading rows and obtaining a SQL result are distinct integration boundaries.
This sprint makes the accepted local source available to DataFusion while retaining
the exact bounds/class/count/mean contract. Its full scan becomes the correctness
reference for selective reads.

Inspected planning baseline: `d05055fdd96f62f936abc415759061b62d869af6`. It contains the accepted in-memory
filtering query and versioned Arrow generator, not this future capability. Its
21-test/three-example evidence lives in
[003d](../003_exact_filtering/003d_seeded_fixture_generator.md); no Cargo check was
rerun or attributed to future code during drafting. Later bundles must revalidate
the actual preceding implementation rather than assume these proposed paths/APIs
were delivered. No dates, sprint durations or deadlines are promised.

## Context primer and how to attempt the lessons

Learn the difference between a table description, logical query plan and physical
execution plan. Start by annotating the current in-memory helper's validation,
registration, SQL binding and collection. Then inspect the actual provider trait
for the installed version. Rust ownership across an await is a real constraint:
shared ownership via Arc does not make a decoder Send or Sync.

The proposed first provider deliberately reuses MemTable execution **after a capped
full load**. This is a small correctness integration, with blocking/materialization
limitations stated up front. A chunked reader alone does not make the enclosing
provider streaming. The assessment must either accept this small prototype or
scope a deferred execution design separately before implementation.

Human implementation is the default. Before starting a lesson, read its context
walkthrough, calculate its worked example, inspect the actual prerequisite APIs,
and identify its single stopping point. The staged route and hints are available
as needed; you do not need a compulsory unaided attempt. Ask the agent for a hint,
concept explanation or review without delegating the implementation. An explicit
request can delegate that lesson only, with the required teaching companion; no
empty post-implementation walkthroughs are created in advance.

## Sequencing

**Hard entry gate:** Accepted Sprint 004; review and explicitly assign 005a. Acceptance of 005a gates its implementation lessons.

Work in order: **005a → 005b → 005c → 005d**. Each lesson is an independently reviewable assignment;
its human acceptance gates the next. All four future drafts may be read now, but
that is planning, not authorization to execute them together. Refresh downstream
choices when reader/API/fixture feasibility changes. Split a newly discovered
supporting component instead of silently expanding a lesson.

## Lesson index

| ID | Topic | Tier | Status |
|---|---|---|---|
| 005a | [Provider/Send/execution assessment](005a_provider_execution_contract.md) | A | Human-accepted 2026-12-11 |
| 005b | [Capped full-scan TableProvider](005b_full_scan_table_provider.md) | B | Human-accepted 2026-12-14 |
| 005c | [Fixed file-backed aggregate](005c_file_query_contract.md) | B | Human-accepted 2026-12-14 |
| 005d | [Full-scan reference review](005d_provider_verification_and_handoff.md) | B | Human-accepted 2026-12-14; final bundle accepted |

## Assessed decisions and remaining review gates

| Decision | Draft recommendation / entry gate |
|---|---|
| Physical execution | Accepted in 005a; implemented in 005b: synchronous eager fixture-scoped load during scan planning, then MemTable; one partition. 005b human-accepted 2026-12-14. |
| Limits | 005a selects <=10,000 actual rows and <=1,048,576 summed Arrow array bytes; check before retention. Transient/engine/global memory is outside this accounting. No silent truncation. |
| Pushdown | Unsupported for all filters; exact residuals remain with DataFusion. Ignore unsafe early scan limit. |
| Projection | Delegate established Arrow projection/order/zero-column row-count semantics. Test count-only and reordered projection. |
| Query API | New explicit local-source entry; share only the fixed SQL/request knowledge genuinely common with current helpers. |
| Source identity | Controlled immutable synthetic source; reject detected changes, disclose snapshot limitations without a storage service. |

[004a's independent table](../004_local_reader/004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
remains the oracle. Count 3/mean 302/3 introduces a deliberately justified small-
fixture tolerance; it is not a global floating-point precision promise.

Concrete file/module names in lessons are proposals. Finalize them at the first
assessment and update dependent drafts. Syntactic examples/pseudocode are partial
scaffolds, not compiler-checked patches or guaranteed third-party signatures.
Source claims identify the inspected release; current online docs are reading
pointers and must be pinned/rechecked before use.

## Resource and verification envelope

The original planning pass was documentation only. On 2026-12-11 the human
accepted 005a and approved/delegated 005b. The provider is now implemented and
checked with no dependency changes; its execution/cost evidence is in
[005b](005b_full_scan_table_provider.md#lesson-005b-retrospective-phase-3--review).
The accepted setup and test plan is recorded in
[005a](005a_provider_execution_contract.md#execution-assessment--2026-12-11).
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

No pruning, arbitrary public SQL, generic source/format registry, production-scale
streaming claim, custom DataFusion operator unless separately scoped, background
worker framework, remote source, cache service or concurrent-reader benchmark.

Preserve coursework and noncanonical benchmarks. No commit, push, integration,
publication or dependent capability is implied by drafting or task acceptance.
Agent assistance must not quietly become a completed human assignment.

## Handoff labels

Each lesson's ready label requires its stated evidence and explicit human
acceptance. The final lesson ready label also requires Sprint 005 acceptance:
the full-scan result, projection/error behavior, native metadata meaning and
materialization limits are accepted as the reference for the next optimization. Future implementation is still a separate instruction. The 005a label was
granted on explicit human acceptance 2026-12-11 and 005b/005c on 2026-12-14. The
005d/final labels were granted by explicit human acceptance on 2026-12-14. See final acceptance below.

## Final acceptance — 2026-12-14

The human confirmed reading the 005d walkthrough, explicitly accepted completed
005d and closed the full Sprint 005 series. Accepted implementation context:
`13053d3` (implement 005d), with this acceptance-record update still uncommitted.
[005d evidence](005d_provider_verification_and_handoff.md#lesson-005d-retrospective-phase-3--review)
retains 52 library + three example passing tests, six-example demonstrations,
independent fixture arithmetic, source/error checks and all known limits.

The human requested commands to integrate/delete the 005 branch and create/push
`feature/006-selective-copc` from updated main. These Git actions have not been
performed by the agent. Commit this closeout record before integration. Preparing
the 006 branch does not assign 006a or authorize COPC implementation.
The requested terminal SQL/Docker/Apple container workflow is deferred in the
[backlog](../backlog.md#deferred-terminalcontainer-source-pointers--2026-12-11).
