# Local engine checkpoint — selective COPC scans, measured

Created: 2026-12-19T21:14:25Z
Last updated: 2026-12-19T22:01:50Z

**Status:** Lesson 007d report, delivered 2026-12-19. Accepted by the human with
Sprint 007 on 2026-12-19. The human agreed the §10 proposal and the order
streaming decode → autonomous edge → distributed → hybrid (see
[backlog](../sprints/backlog.md)).
**Audience:** a maintainer or reviewer who hasn't read the engine code.
**Records:** two runs under the Git-ignored `data/final/engine_measurements/`:
`20261219T204057Z` (schema 1) and `20261219T211357Z` (schema 2). They aren't
copied here.
**Method:** [007a contract](../sprints/007_engine_checkpoint/007a_measurement_contract.md#measurement-contract-v1-accepted-2026-12-19)
and [ADR 0004](../decisions/0004-engine-measurement-dataset.md).

## 1. The question and the answer

> On these local COPC files, does conservative spatial selection reduce decoded
> work, and how do end-to-end query time and memory compare between selective and
> whole-source scans?

**Answer, for these two synthetic files on one machine:**
- **Correctness:** every answer was correct, in both modes and both runs.
- **10,000-point file:** selective scans planned 6–32% of the decodes and were
  **3–12× faster end to end** on bounded boxes. They were no different when
  nothing could be pruned.
- **10-point file:** fixed per-query costs of about 1–2 ms dominate, so the two
  modes can't be meaningfully separated.
- **Memory and disk:** process memory and disk reads showed no measurable
  difference at this scale.

## 2. What the engine does with one query

```text
SQL:  SELECT COUNT(*), AVG(z) FROM points WHERE x >= 100 AND x <= 500 AND ...
  │
  ├─ logical plan (DataFusion)          filters offered to the provider
  ├─ physical plan ── LocalPointTable::scan
  │     revalidate file (header, hierarchy)              revalidate_ns
  │     Selective: x/y/z >= / <= bounds → copc-rs box
  │     copc-rs keeps octree nodes whose closed cube
  │     touches the box, decodes their points            decode_ns, planned_points
  │     → in-memory Arrow batches                        arrow_bytes
  └─ execute: DataFusion's residual FilterExec           execute_ns
        re-applies the exact WHERE, then the aggregate
```

- **What a point is:** x, y, z in metres in a synthetic local frame (no real
  location), plus a classification byte.
- **Why answers stay exact:** the hierarchy only says a node *might* contain
  matches. That's a candidate test, never an answer. The provider declares its
  filters *Inexact*, so DataFusion always re-applies the exact predicate. Pruning
  can make a query cheaper but can't change its result. That property was the
  subject of Sprint 006, and here it's checked for every observation.
- **What the timer includes:** decoding happens during *physical planning*, not
  execution. So the main time, `query`, runs from SQL text to final result.
  Opening the table is timed separately, outside `query`.

## 3. Workload

| Source | Points | Nodes | File | Expected answers |
|---|---|---|---|---|
| Fixture v1 (006a) | 10 | 4 | 1,473 B | Derived by hand |
| Fixture v2 (007b), seed 7 | 10,000 | 73 (250 + 2,000 + 7,750) | 74,310 B | Generator rows + plain Rust predicates, no engine code |

The manifests record each file's SHA-256 (v1 `060c178e…`, v2 `490a7f64…`). Both
are single-page COPC 1.4 format 6 files, inside the engine's ≤ 1 MiB and ≤ 10,000
row limits.

## 4. Correctness

- **Observations:** all **192 of 192** are `ok`. That's 2 runs × 16 processes ×
  (1 warm-up + 5 measured).
- **What each observation checks:** it compares count and mean with the oracle
  bit for bit. It also checks that a bounded Selective plan keeps its exact
  residual filter, and that bounds were passed when expected.
- **Row-by-row check:** each process then compares every returned row with the
  oracle as a multiset; **32 of 32** were `ok`.
- **Failures kept:** a wrong answer would have been kept and labeled, not timed.
  The runner's tests show this with deliberately wrong answers.

## 5. Work and time

Medians of 5 measured repetitions. Query time is in milliseconds, selective /
full. The ratio is full ÷ selective (run 1 / run 2):

| Case | Rows | Planned decodes sel / full | Run 1 query | Run 2 query | Ratio |
|---|---|---|---|---|---|
| v2-small | 88 | 637 / 10,000 | 2.21 / 21.96 | 2.11 / 24.75 | 9.9 / 11.7 |
| v2-octant | 1,144 | 1,506 / 10,000 | 4.06 / 22.64 | 4.31 / 26.43 | 5.6 / 6.1 |
| v2-slab | 1,274 | 3,180 / 10,000 | 7.33 / 23.70 | 7.90 / 24.22 | 3.2 / 3.1 |
| v2-whole | 10,000 | 10,000 / 10,000 | 22.22 / 22.17 | 25.65 / 24.26 | 1.0 / 0.95 |
| v2-class (not pushed down) | 4,991 | 10,000 / 10,000 | 22.37 / 22.77 | 24.48 / 24.65 | 1.0 / 1.0 |
| v1-q1 | 4 | 7 / 10 | 1.51 / 2.36 | 1.53 / 5.04* | — |
| v1-control | 0 | 4 / 10 | 1.08 / 1.85 | 1.21 / 2.60 | — |
| v1-whole | 10 | 10 / 10 | 2.09 / 1.87 | 2.36 / 1.98 | — |

\* Run 2's v1-q1 full ran in the run's first process and was erratic: 42.8 ms in
its first measured repetition, then 2.3–6.1 ms. Run 1's same process ranged
2.3–2.7 ms.

How to read this:
- **Time follows decoded work on v2.** Almost all of `query` is `decode`. In run 1,
  for example, v2-small spent 1.18 of 2.21 ms decoding, and full scans about
  21.2 of 22 ms. Execution, meaning the residual filter and aggregate, is under
  0.1 ms in every case.
- **Fixed costs set the floor.** Revalidation is about 0.25–0.3 ms per query, and
  opening the table another 0.25–0.3 ms outside `query`. On v1 these fixed costs
  are a large share of the 1–2 ms total. The v1 differences, including Selective
  being slightly *slower* on v1-whole in both runs, are within the noise this
  small sample can show. **The v1 results don't establish a speed difference
  either way.**
- **No-benefit cases stay neutral.** When the box covers everything, or the
  filter isn't pushed down, both modes decode all 10,000 points and take the same
  time within the run-to-run spread.
- **Run-to-run spread.** Run 2 was about 10% slower across the board than run 1,
  minutes apart on the same machine. Treat any difference smaller than that as
  noise.

## 6. Memory and disk

| Measure | Observed | Meaning |
|---|---|---|
| `arrow_bytes` (engine) | 25.4 KiB per batch: 0–254 KiB | Reserved batch capacity (1,024 rows per batch), not bytes of data |
| Peak RSS (`getrusage`, process) | ~34–36 MiB everywhere | Mostly runtime and shared libraries; per-query data is too small to show |
| Peak footprint (`/usr/bin/time -l`) | ~11–13 MiB | Excludes shared pages, so it's lower than RSS |
| Disk reads during queries (schema 2) | **0 bytes** in every phase of every observation | The OS page cache served the fixtures: a measured warm cache |
| Disk reads before the first query | ~1.04 MiB in process 0 only | Consistent with the new binary loading, alongside its 1.6–1.7 s launch |

**Conclusion on memory:** at ≤ 10,000 points, the engine's own data is under
1% of process memory, so no mode difference is measurable. This is a limit of
the workload, not evidence that memory doesn't matter.

## 7. Limits of these results

- **Data:** synthetic only, two small files, single-page hierarchies, uniformly
  random points. Real lidar is clustered, much larger and often multi-page.
  Those are open [backlog items](../sprints/backlog.md).
- **Machine and repetitions:** one machine (Apple M2, macOS 27.2.1), release
  build, 5 repetitions, two runs, and no statistics. The cache was warm and
  uncontrolled, as the disk counter confirmed.
- **Engine design:**
  - loading is eager and capped, with decoding inside planning;
  - re-planning decodes again;
  - per-scan revalidation sits outside the work counters.
- **Dirty trees:** both runs came from dirty working trees on top of `5734316`
  and `31515aa`; the manifests record this. A rerun after commit would carry a
  clean revision.
- **Not measured:** remote I/O, concurrency, devices other than this one, and
  any distributed setting.

## 8. Reproduce

From the repository root, Cargo offline and locked:

```sh
# 1. Fixtures (each writes a NEW run directory; choose unused names).
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_copc_fixture --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v1/<new-run>"
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_copc_fixture_v2 --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v2/<new-run>"
# 2. Sweep: builds the release runner (~1.1 GiB in target/release; ~15 min from
#    empty), then writes data/final/engine_measurements/<run-id>/. macOS only.
rust/spatial-core/scripts/measure_engine.sh \
  "data/raw/synthetic_copc/v1/<run>/fixture.copc.laz" \
  "data/raw/synthetic_copc/v2/<run>/fixture.copc.laz"
```

- **Rewriting a fixture** reproduces its rows and node membership, but not its
  exact bytes, because copc-rs writes chunks in hash-map order. Compare a rerun's
  manifest hashes before treating its results as the same source.
- **Numbers will differ** on other machines, as with any timing.

## 9. Should the engine move to its own repository?

**Recommendation: no, not now.** Keep `rust/spatial-core` here.
- **No consumer:** there's no second consumer and no published crate.
- **Shared parts:** the engine shares its rules, task records, fixtures and data
  layout with this repository. Splitting would mean duplicating or
  cross-referencing all of them.
- **What extraction would need:**
  - a public API boundary (today `copc_fixture`, `CopcScanStats` and the provider
    are internal-shaped);
  - a crate name and license decision;
  - CI;
  - a fixture and data policy across repositories;
  - a documentation home;
  - a history-preserving move, for example `git filter-repo`.

  None of these is justified yet.
- **Revisit when** a second consumer needs the engine as a dependency, it's
  published, or the repository's mixed contents (coursework, legacy benchmarks)
  start slowing engine work.

## 10. Next bounded direction (proposal)

**Proposed:** move COPC decoding out of physical planning into a streaming
execution step.
- **Why first:** it's the root cause of three limits: decode-on-replan, eager
  whole-scan memory, and the 1 MiB / 10,000-row caps. Removing the caps is the
  prerequisite for any real-size file.
- **Measurement:** the dataset from this sprint can show the before/after
  directly. It needs a schema bump, because decode moves from `physical_ns` to
  `execute_ns`.
- **Scope:** it belongs to the existing "Engine compatibility and execution
  readiness" backlog item.

Alternatives, in suggested order after that:
1. **Real-data readiness:** COPC multi-page hierarchies, LAS flag/class-12
   handling, and one real file with agreed provenance.
2. **A stable client boundary:** the deferred terminal SQL workflow.

**Future work, explicitly not part of this sprint or the next proposal:** Spark,
distributed orchestrators, and the roadmap's edge, distributed and hybrid modes.
These remain candidates for later sprints with their own decisions. Nothing for
them was installed or designed here. Distributed aggregation will need to combine
partial states, such as sum and count for a mean; that coordinator is future work.
