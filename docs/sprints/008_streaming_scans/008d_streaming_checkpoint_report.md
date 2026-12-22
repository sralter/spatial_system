# Lesson 008d — Measured streaming checkpoint

Created: 2026-12-20T18:26:02Z
Last updated: 2026-12-22T23:22:16Z

> **Sprint:** 008 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — assignment (draft) · **Handoff:** “Lesson 008d ready”

**Requires:** Explicit acceptance of 008c.
**Blocks:** Sprint 008 acceptance.
**Parent record:** [Bundle overview](README.md); [Sprint 007 report](../../reports/local_engine_checkpoint.md).
**Reference:** [ADR 0004](../../decisions/0004-engine-measurement-dataset.md) with amendment 2 (from 008a), [measure_engine.sh](../../../rust/spatial-core/scripts/measure_engine.sh).
**Working branch / merge target:** `feature/008-streaming-copc-decode` → `main`.
**Ownership:** Human by default; not yet assigned or delegated.

## Objective

Run schema 3 sweeps on fixtures v1, v2 and v3 (COPC) and the 10M LAS fixture.
Then write `docs/reports/streaming_scans_checkpoint.md`, answering:

> With decoding moved into execution and split into partitions, does memory stay
> bounded as data grows 1,000×, what did the change cost or save on the files
> the old engine could read, and how do COPC selective and LAS full scans compare
> on identical 10M-point data?

**Done when:**
1. At least two schema 3 runs are recorded, with every observation correct.
2. The report compares v1/v2 against the recorded Sprint 007 runs (same machine),
   shows memory against data size, and states its limits.
3. The report proposes one next direction.
4. The human accepts the report and Sprint 008.

## Why this lesson exists

The sprint's claim is about memory and scale. Without measurements, it's a design
argument. The 007 report set the standard: correctness first, medians with
spread, compare against measured noise, explain the mechanism.

## Planned evidence

| Question | Evidence |
|---|---|
| Is planning cheap now? | `physical_ns` before (007 runs) versus after, on v2 |
| Did streaming cost anything on small files? | `query_ns` medians on v1/v2, 007 versus 008 |
| Is memory bounded? | Peak RSS and footprint on v2 versus v3: ~1,000× the data, similar memory expected |
| What would eager have needed? | Arithmetic only: v3's Arrow size, ~250 MB. The old engine can't read v3, and this isn't a measured run |
| Do partitions help? | v3 query time at `target_partitions` 1, 4 and 8; `decode_sum_ns ÷ decode_max_ns` as effective parallelism |
| Is the work balanced? | `partitions.csv`: planned points and decode time per partition |
| Does buffer depth matter? | One v3 case at `channel_capacity` 1, 2 and 8; `inflight_peak_batches` |
| COPC versus LAS | Same cases on identical rows: selective COPC versus full LAS |
| Time to first result | `first_batch_ns`, new in schema 3 |
| Disk reads | Expect non-zero on a 300 MB file. State whether the cache was warm |

**Cost to check before running:** a 10M full scan may take seconds; 6 repetitions
× cases × modes × partition settings may take minutes. 008d's kickoff estimates
the sweep from one timed observation and agrees a case list that keeps it
bounded. That replaces the 600 s limit if needed.

## Subtasks (Phase 2 checklist)

| # | Change |
|---|---|
| 1 | Script: v3 and LAS sources, partition setting; release build |
| 2 | Pilot observation, cost estimate, agreed case list |
| 3 | Two runs, ideally from a clean tree (commit first) |
| 4 | Report under `docs/reports/` |
| 5 | Backlog, changelog and bundle closeout; clean build artifacts |

## Acceptance criteria

| # | Criterion | Verification |
|---|---|---|
| 1 | Every observation correct | Run records |
| 2 | Each claim tied to recorded numbers and a mechanism | Review |
| 3 | Limits stated: synthetic data, one machine, cache state, repetitions | Review |
| 4 | Next direction scoped, not started | Review |

## Out of scope

The day-long performance study, real data, cold-cache control, concurrency,
tuning to produce a result, and the distributed work itself.

## Assumptions

Schema 3 is fixed by contract C11. Cases and fixture names come from 008c.
Numbers aren't forecast here.

**Label:** **Lesson 008d ready**: a measured report and Sprint 008 acceptance by
the human.
**Status / next action:** Draft; waiting on 008c.

## Lesson 008d retrospective (Phase 3 — review)

**Not started.**
