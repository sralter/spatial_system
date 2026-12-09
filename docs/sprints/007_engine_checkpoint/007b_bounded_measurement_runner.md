# Lesson 007b — Collect small verified local observations

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 007b ready” — not granted

**Requires:** Explicit human acceptance of 007a.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/007-engine-checkpoint` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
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

Read the actual full/selective query entry points, source metadata/identity type,
and counter snapshots accepted by 006/007a. Locate the precise operation that
includes provider planning and decode. Proposed new file:
`rust/spatial-core/examples/measure_local_query.rs`, with a tiny helper only if
reused behavior genuinely belongs in the library. No new crate or broad CLI.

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

Reset per-query counters and create/reuse contexts exactly as the accepted protocol
specifies. Never accidentally accumulate “bytes read” across repetitions while
labeling each observation independent. Run the warm-up separately and label it;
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
counter scope and actual lack of pruning. If numbers are implausibly tiny, ensure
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

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 007b ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 007b retrospective (Phase 3 — review)

**Not started.**
