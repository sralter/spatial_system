# Sprint 007 — Measured local engine checkpoint

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-19T22:01:50Z

> **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 2 — 007a accepted 2026-12-19 · **Status:** Complete; human accepted Sprint 007 on 2026-12-19
> **Planning branch:** `feature/003-exact-filtering` · **Merge target:** `main`
> **Execution branch:** `feature/007-engine-checkpoint`, from `main` at `9733807` (Sprint 006 merged)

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

Originally drafted against `d05055fdd96f62f936abc415759061b62d869af6`. Refreshed on
2026-12-18 against `main` at `9733807`, which contains accepted
[Sprint 006](../006_selective_copc/README.md#final-acceptance--2026-12-18). What 006
actually delivered, as it bears on measurement:

- **Engine path:** `LocalPointTable::open_copc(path, CopcScanMode::{Selective,
  FullScan})`. Loading is eager and happens **inside `scan()`, during physical
  planning**; `collect` only reads the in-memory batches. A timer around `collect`
  alone would miss the decoding being compared.
- **Per-scan fixed work:** every scan revalidates the file (las 0.11 header and
  hierarchy read, then a copc-rs open for the root cube), then opens copc-rs again
  to decode. On a tiny file this fixed overhead likely dominates.
- **Work counters:** `last_copc_scan()` returns `CopcScanStats` (planned decodes,
  candidate rows, decoder-requested bytes and read calls) for the table's most
  recent completed scan. It doesn't count the revalidation reads, isn't disk I/O,
  and concurrent scans overwrite it.
- **Ceilings:** single-page COPC, LAS 1.4 format 6, ≤ 1 MiB source, ≤ 10,000
  materialized rows and ≤ 1 MiB of Arrow arrays per scan.
- **Workload and answers:** fixture v1 (10 points, 4 nodes, 1,473 bytes) with 19
  hand-derived cases in `tools::copc_fixture::QUERIES`; the read-only
  `copc_query_evidence` example already runs them in both modes.
- **Not yet available:** timing, memory measurement, a larger COPC workload, and
  any release-profile build.

No dates, sprint durations or deadlines are promised.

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

**Hard entry gate:** Accepted Sprint 006 — **met 2026-12-18**; review and explicitly assign 007a. Acceptance of 007a gates its implementation lessons.

Work in order: **007a → 007b → 007c → 007d** (split accepted 2026-12-19). Each lesson is an independently reviewable assignment;
its human acceptance gates the next. All four future drafts may be read now, but
that is planning, not authorization to execute them together. Refresh downstream
choices when reader/API/fixture feasibility changes. Split a newly discovered
supporting component instead of silently expanding a lesson.

## Lesson index

| ID | Topic | Tier | Status |
|---|---|---|---|
| 007a | [Workload and metric assessment](007a_measurement_contract.md) · [walkthrough](007a_walkthrough.md) | A | Accepted 2026-12-19 · [ADR 0004](../../decisions/0004-engine-measurement-dataset.md) |
| 007b | [Seeded fixture v2 and oracle](007b_copc_fixture_v2.md) · [walkthrough](007b_walkthrough.md) | B | Accepted 2026-12-19 |
| 007c | [Engine hooks, runner and first sweep](007c_bounded_measurement_runner.md) · [walkthrough](007c_walkthrough.md) | B | Accepted 2026-12-19 |
| 007d | [Interpretation and local engine checkpoint](007d_engine_review_and_handoff.md) · [walkthrough](007d_walkthrough.md) · [report](../../reports/local_engine_checkpoint.md) | B | Accepted 2026-12-19 |

## Proposed decisions and unresolved gates

| Decision | Draft recommendation / entry gate |
|---|---|
| Cases | Same-source selective, disjoint and whole-source requests with independent expected answers; retain no-benefit cases. Fixture v1 has these (Q1, Q5/control, whole-source box), but 10 points will be timer noise. |
| Workload size | **Decided 2026-12-19:** add seeded fixture v2, 10,000 points (seed 7, max 250 points per node; class 12 is written as 1). Oracle: generator rows plus plain Rust filters, and a las 0.11 decode check. See [contract §1](007a_measurement_contract.md#1-workload-and-independent-references). |
| Build profile | **Decided 2026-12-19:** the runner is a release build. Tests stay in debug. Disk is checked against the 6 GiB ceiling after each build. |
| Protocol | Proposed one labeled warm-up and five measured repetitions, accepted order/state reset and bounded total run cost. |
| Time | Monotonic interval from `sql()` through physical planning (where 006 decodes) to `collect`; table open/registration, fixture generation and compilation timed or reported separately. |
| Work/memory/I/O | **Decided 2026-12-19:** track memory as a growing dataset. The contract proposes phase timers plus engine hooks (`revalidate_ns`, `decode_ns`, `arrow_bytes`); memory footprint and peak at checkpoints via a `libc` dev-dependency; and `/usr/bin/time -l` per process. It is one process per case and mode, with append-only runs under `data/final/engine_measurements/`. See [contract §2 and §4](007a_measurement_contract.md#2-metrics-and-operation-boundaries). |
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
Baseline at refresh (2026-12-18): the human ran `cargo clean`, so
`rust/spatial-core/target` is empty and the 6 GiB growth ceiling restarts from
zero; 133 GiB free; Cargo 1.100.1; all 006 dependencies cached. Clean build
artifacts at the end of the sprint.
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

## Final acceptance — 2026-12-19

The human accepted 007a–007d and Sprint 007.
- **Delivered:**
  - a measured local engine checkpoint;
  - fixture v2 with an independent oracle;
  - engine timing hooks and a measurement runner;
  - an append-only dataset ([ADR 0004](../../decisions/0004-engine-measurement-dataset.md)
    with amendment 1);
  - the [checkpoint report](../../reports/local_engine_checkpoint.md);
  - a hands-on guide, [running_the_checks.md](running_the_checks.md).
- **Not delivered:** user-facing tools, real data, distributed execution, and
  any performance claim beyond the two recorded runs.
- **Follow-ups**, in [the backlog](../backlog.md):
  - Sprint 008 (streaming COPC decode);
  - edge, distributed and hybrid modes, including Spark and orchestrators;
  - a long-duration performance study;
  - real-data evaluation;
  - the query API and terminal client.
- **Remaining manual steps:** merging into `main` and creating the 008 branch.
  Clean build artifacts after merging.

## Next review action

**2026-12-19:** The human accepted 007a, the four-lesson split and the `libc`
dev-dependency. The memory decision is now
[ADR 0004](../../decisions/0004-engine-measurement-dataset.md). 007b is
implemented with the human's attempt waived. Fixture v2 is retained under
`data/raw/synthetic_copc/v2/`. The human accepted 007b and delegated 007c with a
waived attempt. 007c is implemented, and the first measurement run is
`data/final/engine_measurements/20261219T204057Z/`, with 96 of 96 observations
correct. The human accepted 007c and asked for process disk reads
(schema 2, [ADR 0004 amendment 1](../../decisions/0004-engine-measurement-dataset.md#amendment-1--schema-2-adds-process-disk-reads-2026-12-19)),
then delegated 007d with two edits:
- the report goes in `docs/reports/`;
- Spark and orchestrators are future work.

007d delivered the
[local engine checkpoint report](../../reports/local_engine_checkpoint.md) and a
second run, `20261219T211357Z`. Next, the human reviews the report and decides
on Sprint 007 acceptance and on the proposed next direction (streaming decode).
Nothing after 007 is assigned.
