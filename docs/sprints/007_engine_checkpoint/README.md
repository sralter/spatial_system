# Sprint 007 — Measured local engine checkpoint

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T19:39:23Z

> **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 1 — human-oriented draft · **Status:** Not started; no implementation delegated
> **Planning branch:** `feature/003-exact-filtering` · **Merge target:** `main`
> **Planned execution branch:** `feature/007-engine-checkpoint`

## North star

Produce a small reproducible correctness-and-measurement report that explains when local candidate pruning helps and when it does not.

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

Correctness and skipped candidate work do not establish a runtime benefit. A
small measured checkpoint makes local trade-offs interpretable and creates a
reproducible engine demonstration before edge/distributed experiments.

Inspected planning baseline: `d05055fdd96f62f936abc415759061b62d869af6`. It contains the accepted in-memory
filtering query and versioned Arrow generator, not this future capability. Its
21-test/three-example evidence lives in
[003d](../003_exact_filtering/003d_seeded_fixture_generator.md); no Cargo check was
rerun or attributed to future code during drafting. Later bundles must revalidate
the actual preceding implementation rather than assume these proposed paths/APIs
were delivered. No dates, sprint durations or deadlines are promised.

## Context primer and how to attempt the lessons

Learn operation boundaries, monotonic durations versus timestamps, per-query
versus process-wide counters, noisy repeated observations, warm/cache effects and
missing metrics. Draw the actual implementation's timed interval before writing
a runner. Provider planning may already decode the source; timing only final
collection can omit the work you intended to compare.

Use the accepted engine and file workload. A larger point count, new converter,
new profiler or new source ceiling is a new decision, not an automatic response
to an uninteresting timing result. The seeded generator can create ordered points,
but encoding/indexing them is a separate operation with its own costs.

Human implementation is the default. Before starting a lesson, read its context
walkthrough, calculate its worked example, inspect the actual prerequisite APIs,
and identify its single stopping point. The staged route and hints are available
as needed; you do not need a compulsory unaided attempt. Ask the agent for a hint,
concept explanation or review without delegating the implementation. An explicit
request can delegate that lesson only, with the required teaching companion; no
empty post-implementation walkthroughs are created in advance.

## Sequencing

**Hard entry gate:** Accepted Sprint 006; review and explicitly assign 007a. Acceptance of 007a gates its implementation lessons.

Work in order: **007a → 007b → 007c**. Each lesson is an independently reviewable assignment;
its human acceptance gates the next. All four future drafts may be read now, but
that is planning, not authorization to execute them together. Refresh downstream
choices when reader/API/fixture feasibility changes. Split a newly discovered
supporting component instead of silently expanding a lesson.

## Lesson index

| ID | Topic | Tier | Status |
|---|---|---|---|
| 007a | [Workload and metric assessment](007a_measurement_contract.md) | A | Draft; human review pending |
| 007b | [Minimal verified local observations](007b_bounded_measurement_runner.md) | B | Draft; human review pending |
| 007c | [Interpretation and local engine checkpoint](007c_engine_review_and_handoff.md) | B | Draft; human review pending |

## Proposed decisions and unresolved gates

| Decision | Draft recommendation / entry gate |
|---|---|
| Cases | Same-source selective, disjoint and whole-source requests with independent expected answers; retain no-benefit cases. |
| Protocol | Proposed one labeled warm-up and five measured repetitions, accepted order/state reset and bounded total run cost. |
| Time | Monotonic end-to-end interval including actual planning/decode/collect stages; generation/compilation separate. |
| Work/memory/I/O | Use only available counters at their actual layer; process peak != per-query allocation; unavailable != zero. |
| Report | Small records plus one concise interpretation; no statistical significance or cross-device claim from a tiny local run. |
| Next architecture choice | Review whether engine extraction is warranted; keep in this repository absent a concrete benefit. No migration authorized. |

No numeric timing/size results are forecast here. The future report must be based
on executed observations and identify the source/configuration/revision actually
measured.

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

No broad benchmark/metrics platform, forced cold-cache/system changes, large-data
acquisition, engine tuning to force a winning result, repository migration,
publication, remote service or edge/distributed/hybrid implementation.

Preserve coursework and noncanonical benchmarks. No commit, push, integration,
publication or dependent capability is implied by drafting or task acceptance.
Agent assistance must not quietly become a completed human assignment.

## Handoff labels

Each lesson's ready label requires its stated evidence and explicit human
acceptance. The final lesson ready label also requires Sprint 007 acceptance:
actual correctness/work/time observations and their limits support a reproducible
small local demonstration and one explicitly scoped next decision. Future implementation is still a separate instruction. All labels are
currently ungranted; no execution/experiment or human understanding is asserted.

## Next review action

Review the first assessment lesson and revise proposed decisions before kickoff.
For later bundles, first accept the actual prerequisite sprint and recheck this
draft against its delivered code. This is the human attempt's preparation material,
not an agent-only work order or a claim that the future system already exists.
