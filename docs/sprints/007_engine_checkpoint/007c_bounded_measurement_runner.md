# Lesson 007c — Collect small verified local observations

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-19T19:46:31Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment, refreshed against accepted Sprint 006 on 2026-12-18 · **Handoff:** “Lesson 007c ready” — not granted

> **Superseding note (2026-12-19).** The human accepted the [007a contract](007a_measurement_contract.md#measurement-contract-v1-accepted-2026-12-19)
> and [ADR 0004](../../decisions/0004-engine-measurement-dataset.md), and the lesson
> split renumbered this lesson from 007b. Where the text below differs, the contract
> wins.
> - **Deliverables:** engine hooks (`revalidate_ns`, `decode_ns`, `arrow_bytes`),
>   `examples/engine_measurements.rs` (release build, `libc` dev-dependency),
>   `scripts/measure_engine.sh`, and the first sweep of 8 cases × 2 modes into
>   `data/final/engine_measurements/<run-id>/`.
> - **Already fixed:** the two examples no longer re-plan via `DataFrame::collect`.
> - **Assumes** fixture v2 from 007b.
> - The file name `measure_local_query.rs` below is replaced by the contract's names.

**Requires:** Explicit human acceptance of 007b (fixture v2).
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/007-engine-checkpoint` → `main` (exists; created from `main` at `9733807`, Sprint 006 merged).
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

## Objective

Implement the accepted minimal measurement runner and execute the bounded protocol,
checking correctness for every observation before interpreting its timing/counters.

**Done when:** Reproducible records exist for the accepted cases/modes/repetitions,
with failures/unavailable metrics preserved and no unexpected setup/resource growth.

## Why this lesson exists

Manually timing one example often mixes compilation, source generation and query
execution. A small explicit runner makes those boundaries repeatable without
creating a benchmark platform that becomes another project to maintain.

## Context walkthrough — compose delivered capabilities

Read the actual entry points: `LocalPointTable::open_copc` with
`CopcScanMode::{Selective, FullScan}`, `last_copc_scan()` returning
`CopcScanStats`, and `CoordinateMetadata` for source identity. Decoding happens in
`create_physical_plan` (via `scan` → `load_copc_batches`), so the timed operation
must include planning. The 006c example
[`copc_query_evidence.rs`](../../../rust/spatial-core/examples/copc_query_evidence.rs)
already runs cases in both modes, checks answers and reads the counters; start from
its structure. Proposed new file: `rust/spatial-core/examples/measure_local_query.rs`,
with a tiny helper only if reused behavior genuinely belongs in the library. No new
crate or broad CLI.

The [seeded generator](../../../rust/spatial-core/src/tools/point_cloud.rs) can
reconstruct additional point inputs, but source encoding/hierarchy costs remain
separate. Do not generate files inside each measured query or mistake a generated
Arrow table for the accepted file workload. Keep fixture recipes and run records
small and safe, with generated dataset files outside Git.

## Approach and alternatives

Use the accepted standard-library timer and existing query/counter APIs. A table
or small structured text record is enough; adopt a serialization dependency only
if an agreed consumer requires it and its cost is accepted. Keep result data and
diagnostics separate. Print elapsed units explicitly and source identity without
revealing protected locations. The runner is allowed to report a metric as absent.

Create/reuse contexts exactly as the accepted protocol specifies. `CopcScanStats`
is replaced on every completed scan rather than accumulated, so read it immediately
after each observation and before the next query on that table; a failed scan
leaves the previous value in place, so pair stats with the observation's status.
Never label stale or accumulated values as independent observations. Run the warm-up separately and label it;
retain actual measured observations rather than replacing them with a single best
number. Bound repetition counts and stop on the accepted error/resource condition.

Validate the result after timing (unless the agreed operation includes validation):
exact count/nullness and the agreed tolerance for mean. An incorrect answer must
fail the observation and stop/flag the comparison; it cannot become a performance
win because it skipped too much work. Include a controlled harness failure case
so this distinction is observable, without weakening production query semantics.

## Sketches — a minimal loop, not completed code

```text
for accepted case in fixed workload:
  for accepted mode/order/repetition:
    reset this observation's counters/state
    start monotonic timer
    run exactly the agreed source-to-result operation
    capture elapsed duration and counter snapshot
    check independent expected result
    emit small status/result/metric record
```

`Instant::elapsed` returns a Duration, not a UTC timestamp. Use UTC for the report's
execution vintage, and duration units for performance. Timing accumulation and
source identity can be ordinary typed values; do not introduce global mutable
state or a run orchestration service.

An existing OS process measurement may be invoked separately if accepted in 007a;
record whether it includes process startup and all repetitions. Do not assign one
process-wide peak to a single query without saying so. If an external command or
metric is unavailable, report the gap instead of installing a broad tool suite.

## Human implementation route and progressive hints

First emit a single correct observation with no summary statistics. Inspect its
count/mean and timer boundary against source. Add counter reset, then a second
mode, then the accepted repetition/order policy. Only after records are correct
should you add a small summary or formatting convenience.

If selective observations report every chunk again, distinguish reader caching,
counter scope and actual lack of pruning (an Unsupported filter shape plans 10 of
10 on fixture v1 by design). If numbers are implausibly tiny, ensure
planning/decode occurred inside the timer. If memory only grows between repeats,
check retained batches/results before calling it an engine memory leak; allocator
retention and peak process measurement are different phenomena.

Keep long logs/full point outputs out of the runner. Retain concise records under
an agreed ignored working/final run location, plus a safe human-readable summary in
the task/research report. Do not overwrite earlier retained runs to make rerunning
more convenient. Dispose only of temporary artifacts owned by this task.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | One observation path | Correct result, agreed timer boundaries and explicit units. |
| 2 | Counter/status/reset behavior | Independent observation values and a visible correctness failure path. |
| 3 | Accepted repetition protocol | Warm-up/order/repetitions labeled and bounded. |
| 4 | Run and retain concise evidence | Source/config/revision identity, actual records, costs and warnings. |

## Acceptance criteria

The runner uses the accepted operation and workloads, checks every result, resets
state/counters correctly, distinguishes missing metrics/failures from zero/success,
and produces small reproducible records within the agreed resource budget. Existing
engine/generator behavior and relevant lint/format/tests remain intact. Timings
are observations; interpretation comes next.

## Out of scope

A new benchmark framework, workload expansion, source-cap changes, profiling
infrastructure, auto-upload/publication and engine tuning to improve the chart.

## Assumptions and handoff

This lesson was refreshed on 2026-12-18 against `main` at `9733807` (accepted
Sprint 006). Recheck APIs if the engine changes before its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 007c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 007c retrospective (Phase 3 — review)

**Not started.**
