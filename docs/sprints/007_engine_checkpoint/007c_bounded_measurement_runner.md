# Lesson 007c — Collect small verified local observations

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-19T21:14:25Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — accepted by the human on 2026-12-19 · **Handoff:** “Lesson 007c ready” — **granted 2026-12-19**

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
**Ownership:** The human read and approved this draft and delegated it to the agent on 2026-12-19 with a waived attempt. Teaching companion: [007c_walkthrough.md](007c_walkthrough.md).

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

**Implemented 2026-12-19 (agent, delegated). Accepted by the human on 2026-12-19,** who also asked that process disk reads be tracked from then on. That's schema 2, added in 007d. Teaching
companion: [007c_walkthrough.md](007c_walkthrough.md).

**Delivered:**
- **Engine hooks:** `CopcScanStats` gains `decode_ns`, `arrow_bytes` and
  `revalidate_ns: Option<u64>`, all tested.
- **Runner:** `examples/engine_measurements.rs`, with 4 tests, including
  controlled wrong-answer cases.
- **Sweep script:** `scripts/measure_engine.sh`.
- **Dependency:** `libc = "=0.2.191"` as a dev-dependency.

**First run:** `data/final/engine_measurements/20261219T204057Z/` (156 KiB).
- 96 observations and 16 processes, all `ok`; the multiset check passed 16 of 16.
- Summary table and reading notes: [walkthrough §8](007c_walkthrough.md#8-reading-the-first-run).

**Verification** (`--locked --offline --jobs 2`, 2026-12-19):

| Check | Result |
|---|---|
| `cargo test --lib --examples` (debug) | 75 library + 4 runner + 3 existing example tests passed (one fix first: `TreeNode` import for `exists`) |
| clippy `--lib --tests` + `engine_measurements`, `write_copc_fixture_v2`, `copc_query_evidence`, `-D warnings` | Clean |
| rustfmt `--check` on the changed Rust files | Clean, after applying rustfmt |
| Debug smoke run (scratch CSV, discarded) | 6 of 6 `ok` |
| Release build + sweep via the script | Built in 15 m 10 s; sweep 4 s; exit 0 |

**Resources:**
- **`cargo clean` at the human's request:** removed 3.1 GiB before starting.
- **`cargo clean --profile dev`:** removed 2.6 GiB of debug artifacts before the
  release build, so only one artifact tree existed at a time.
- **Release tree:** 1.1 GiB, kept for 007d reruns. 126 GiB free.
- **Lockfile:** one line added, `"libc"` in `spatial-core`'s dependency list.
  007a had predicted no change. There was no download and no new package.

**Differences from the contract and draft:**
- `revalidate_ns` is `Option` (None outside the provider).
- The lockfile changed by one line.
- The script also keeps the raw per-process logs under `raw/`.
- Draft file name `measure_local_query.rs` became `engine_measurements.rs`, as
  agreed in 007a.

**Findings for 007d:**
- `arrow_bytes` counts reserved batch capacity (25.4 KiB per 1,024-row batch).
- Process memory is flat at about 35 MiB RSS.
- The first process has a 1.59 s launch outlier, outside all query timers.
- `ri_diskio_bytesread` could add process disk I/O in a later schema version.

**Not established:**
- no statistics, a single machine and run, and a warm, uncontrolled cache;
- the run comes from a dirty tree; a rerun after commit would carry a clean
  revision.

**Next:** the human reviews 007c and accepts it or asks for changes. 007d needs
its own assignment.
