# Lesson 007a — Design measurements that answer a precise engine question

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-19T21:14:25Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 3 — accepted by the human on 2026-12-19 · **Handoff:** “Lesson 007a ready” — **granted 2026-12-19**

**Requires:** Accepted Sprint 006 — **met 2026-12-18**; draft reviewed and assigned 2026-12-19.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/007-engine-checkpoint` → `main` (exists; created from `main` at `9733807`, Sprint 006 merged).
**Ownership:** Delegated to the agent on 2026-12-19. The human reviewed this draft, decided its three open choices and asked the agent to proceed. Following the 006b/006c precedent, this is treated as a waived attempt, so the teaching companion is [007a_walkthrough.md](007a_walkthrough.md). The delegation covers 007a only, not the runner.

## Objective

Accept one small reproducible workload/measurement protocol, separating result
correctness from elapsed time, process memory and observable candidate work.

**Done when:** Source identity, query cases, exact reference answers, metric meanings,
run boundaries/repetitions, resource ceilings and reporting format are agreed.

## Why this lesson exists

A smaller candidate set may help a selective query but add overhead for a whole-
source query. A single fast number cannot explain that trade-off. This checkpoint
is about interpretable local evidence, not proving a product or speed advantage.

## Context walkthrough — inventory only what is already delivered

Read accepted Sprint 006's source identity, full/selective modes, counters and
limits ([bundle summary](README.md#why-this-workstream-exists),
[006c handoff](../006_selective_copc/006c_pruning_verification_and_handoff.md#gaps-and-handoff-to-sprint-007)).
006 confirmed the decode location: `LocalPointTable::scan` calls
`load_copc_batches` synchronously while DataFusion builds the physical plan, and
`collect` then reads in-memory batches. Timing only `collect` would omit the work
that differs between modes. The call path to draw is: `open_copc` (validation,
outside the query) → `context.sql` (logical plan) → `create_physical_plan`
(revalidation + copc-rs decode) → `collect` (residual filter, aggregate).

Read [the roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md), especially the
measured checkpoint and later operating modes. This sprint measures the local
engine, not simulated edge networking or distributed scheduling. The legacy
benchmark environment is not a required runner or fixture source.

Inventory existing counters without inventing availability. Delivered by 006:
`CopcScanStats` from `last_copc_scan()` — planned decodes (`size_hint` before
iteration), candidate rows, decoder-requested bytes and read calls during point
decoding. Not delivered: per-node chunk counts, revalidation reads, planning or
execution timing, and any memory measurement. Counters describe the layer that
produced them; a file's size is not bytes read during this query.

## Approach and alternatives

Proposed first workload is the accepted fixture v1 and three query shapes from its
`QUERIES` table: a selective box (Q1), a box that skips every child node (Q5 or the
0.25-short control) and the whole-source box. Their exact answers are already
hand-derived.

Fixture v1 is 10 points, so per-query time will almost certainly be fixed overhead
and timer noise. This assessment should decide, with a cost estimate, whether to
add a **seeded fixture v2**:
- Generate points with the existing `chacha8-grid-v1` generator and write them with
  copc-rs, as `tools::copc_fixture` does for v1.
- Up to about 10,000 points fits today's ceilings (≤ 1 MiB file, ≤ 10,000 rows,
  ≤ 1 MiB Arrow per scan), so no ceiling change is needed. Larger needs a separate
  ceiling decision.
- Expected answers need an independent oracle, e.g. decode with las 0.11 and filter
  in plain test code, because hand derivation doesn't scale.
- Confirm the writer produces a single-page hierarchy; `open_copc` rejects others.

The Arrow generator alone does not create a spatially indexed COPC workload. No
download or conversion is automatic.

For each query, compare full and selective modes on the same immutable source,
request, runtime/partition configuration and result contract. Proposed routine
budget: one clearly labeled warm-up plus five measured repetitions per case/mode,
inside the already accepted source/cap/batch ceilings. Finalize total wall/disk
limits here; if runs are effectively timer noise, report that rather than
increasing workload size or repetition counts without agreement.

Decide the build profile here. All 006 evidence used debug builds, which add
large constant factors; a release build of the runner is a new build cost to
measure against the envelope. Timing debug builds is acceptable only if labeled.

Use a monotonic timer (`std::time::Instant` in Rust) around the agreed operation.
Record whether setup/open/planning/decode/collect are included. Keep synthetic
fixture construction, compilation and optional independent reference generation
outside that query interval and report them separately. Do not include one mode's
setup while excluding the other's.

Memory choices need separate meaning. Final RSS is not peak RSS; process peak can
include runtime/dependencies and previous repetitions. If using an existing OS
process-level measurement facility (on this macOS machine, `/usr/bin/time -l`
reports a whole-process maximum resident set size), document its platform/units/
process boundary and availability before execution. Do not build an allocator profiler just to fill
a report column. An unavailable memory/I/O metric is unavailable, not zero.

## Sketches — protocol to fill before coding

```text
source identity + accepted version/config + case + mode + repetition
  -> begin agreed operation timer
  -> open/register/plan/decode/collect as defined by actual implementation
  -> end timer
  -> validate count/mean against independent reference
  -> retain one small result/metric record with status and limitations
```

Proposed record fields: case, mode, repetition, source/version identity, exact
count, nullable mean, elapsed duration/unit, available counter values, memory
value/method if known, and success/error. Avoid dumping point data or private
paths. Record failed correctness/run status rather than summarizing it as a fast
successful time.

## Human assessment route and hints

Write the scientific question first: “On this local file, does conservative spatial
selection reduce decoded work, and how does end-to-end query time compare for
selective versus whole-source requests?” Then list what would falsify an expected
benefit. Losing/noisy cases are valid results and should remain in the report.

Expect the fixed per-scan work 006 performs (revalidation, two copc-rs opens) to
dominate small cases; a selective scan can save decode work and still be no faster.
That would be a valid finding, not a defect to tune away.

If stuck on cache handling, distinguish a new SessionContext from cold OS caches.
Changing process state does not establish uncached disk reads. Do not require sudo,
cache flushing or system changes; label run order and uncontrolled cache state.
Consider alternating modes to reduce one-sided order effects, then document that
choice rather than pretending it removes every confounder.

If the provider's cap prevents a proposed workload, the measurement task cannot
raise it silently. Revisit its resource contract before deciding to scale. If
physical I/O is unavailable, retain a meaningful decoded-work counter and narrow
the conclusion accordingly.

## Subtasks (Phase 2 checklist)

| # | Assessment | Evidence |
|---|---|---|
| 1 | Workload/case/reference worksheet | Immutable source and independent expected answers for all cases. |
| 2 | Metric definitions and operation boundaries | Inclusion of planning/decode, units and unavailable fields explicit. |
| 3 | Repetition/order/resource plan | Small bounded run, no uncontrolled scale expansion. |
| 4 | Minimal runner/report design | Existing Rust/example/OS tools preferred; setup costs accepted first. |

## Acceptance criteria

The comparison changes only the intended execution mode, correctness is checked
for every observation, metrics are well defined, missing metrics and cache effects
are explicit, and costs/commands are accepted. Human acceptance precedes runner
implementation or measurements. No observed speed/memory claim by this draft.

## Out of scope

Large surveys, broad benchmark frameworks, allocator instrumentation, forced cold
cache/system configuration changes, remote I/O and performance-target promises.

## Human decisions (2026-12-19)

1. **Workload size:** add a seeded fixture v2 of 10,000 points, as recommended.
2. **Build profile:** release. The extra disk cost is accepted, still within the
   envelope's 6 GiB growth ceiling.
3. **Memory:** track it. The human wants memory and timing collected as a
   **dataset that grows** while the engine is built. It will back later comparisons
   with alternatives and the v1 showcase. That needs timing and memory checkpoints
   at the engine's natural boundaries, not only one number per process.

Decision 3 widens the draft, which listed allocator instrumentation and broad
benchmark frameworks as out of scope. The contract below takes the smallest form
that meets it:
- a fixed set of named checkpoints on the actual query path;
- OS memory readings at those checkpoints;
- a versioned, flat record format that later runs append to as new run directories.

There is no tracing framework, allocator profiler or general metrics library.
Later components add their own named phases under the same schema.

## Measurement contract v1 (accepted 2026-12-19)

### Question and what would falsify it

> On these local COPC files, does conservative spatial selection reduce decoded
> work, and how do end-to-end query time and memory compare between selective and
> whole-source scans of the same query?

- **Pruning defect:** a bounded Selective case plans at least as many decodes as
  FullScan when the hierarchy allows fewer. Stop and fix before interpreting time.
- **No time benefit (a valid finding):** planned decodes drop sharply but the query
  is no faster. Fixed per-scan work dominates, so the result is reported, not tuned.
- **Invalid observation:** any count, mean, multiset or plan-shape mismatch. The
  row is kept with its failure status and never summarized as a time.

### 1. Workload and independent references

| Source | Identity | Cases | Reference |
|---|---|---|---|
| `copc-v1` | Existing fixture v1 (recipe v1, 10 points, 4 nodes) | `v1-q1`, `v1-control` (0.25 short of node (1,1,1)), `v1-whole` | Hand-derived `QUERIES` rows |
| `copc-v2` | **New.** `chacha8-grid-v1`, seed 7, 10,000 points, scale 0.25, offset 0, copc-rs greedy fill, min/max node points 1/250 | `v2-small`, `v2-octant`, `v2-slab`, `v2-whole`, `v2-class` | Generator rows filtered by plain Rust predicates |

Fixture v2 facts checked by reading source; nothing has been built or generated:
- **Single page:** the copc-rs 0.5.0 writer keeps one `HierarchyPage` and writes it
  once, so `open_copc`'s single-page check is met by construction. About 73 entries
  (1 + 8 + 64) fit in about 2.3 KB.
- **Within the ceilings:** raw records are 30 bytes × 10,000 ≈ 293 KiB before
  compression, so the file is under 1 MiB. Arrow output is about 25 bytes × 10,000
  ≈ 244 KiB plus batch overhead, under 1 MiB. The limits are inclusive (`<=`), so
  `v2-whole`'s 10,000 rows are allowed.
- **Class 12 can't be written:** las 0.9's `Classification::new(12)` returns
  `OverlapClassification`, and copc-rs writes las 0.9 points. Recipe v2 maps
  generator class 12 to 1, and the oracle applies the same mapping. This is the only
  change from the generator's rows.
- **Node sizes:** a 250-point maximum gives three levels for uniform points: root
  250, level 1 about 8 × 250, and level 2 about 64 × 120. A small box can then skip
  most nodes. The writer's real layout goes in the fixture manifest, and cases are
  read against that, not against this estimate.

Fixture v2 is written to `data/raw/synthetic_copc/v2/<run>/` with a layout manifest,
following the v1 conventions: `create_dir`, a `.partial` file, then rename. Before
it's published, the writer checks:
- the las 0.11 decode equals the generator rows as a multiset;
- point counts sum to 10,000;
- `open_copc` accepts the file.

Planned v2 cases. Bounds use only the `>=`/`<=` forms the provider pushes down; row
fractions are rough volume ratios:

| Case | `WHERE` clause | Expected shape |
|---|---|---|
| `v2-small` | `x >= 100 AND x <= 500 AND y >= 100 AND y <= 500 AND z >= 100 AND z <= 500` | ~0.75% of rows; few nodes |
| `v2-octant` | same with 10 and 1000 | ~11%; mostly one level-1 subtree |
| `v2-slab` | `x <= -768` | ~12.5%; single-axis pruning |
| `v2-whole` | all three axes `>= -1024` and `<= 1024` | 100%; no benefit expected |
| `v2-class` | `classification < 128` | ~50%; Unsupported, so both modes scan fully (control) |

**Oracle independence:** v2 expected answers come from `PointCloudGenerator` rows
and a plain closure per case. No SQL, copc-rs or file read is involved. File
fidelity is checked separately by the las 0.11 decode.

### 2. Metrics and operation boundaries

Each observation is one query against a **freshly opened** table and a new
`SessionContext` with `target_partitions = 1`. Both modes follow the same sequence.
Timers are `std::time::Instant` intervals in integer nanoseconds.

| Field | Interval / meaning | Layer |
|---|---|---|
| `open_ns` | `LocalPointTable::open_copc` (validation); outside the query | runner |
| `register_ns` | new context + `register_table`; outside the query | runner |
| `logical_ns` | `context.sql(..)` | runner |
| `physical_ns` | `create_physical_plan()`; **includes the provider's revalidation and decode** | runner |
| `execute_ns` | `datafusion::physical_plan::collect(plan, task_ctx)`: residual filter and aggregate | runner |
| **`query_ns`** | one interval from before `sql` to after `execute`; **the primary time** | runner |
| `revalidate_ns` | stamp checks, `inspect`, metadata compare inside `load_copc_batches` | engine hook (new) |
| `decode_ns` | `copc::scan`: copc-rs open, hierarchy, decode, batch build | engine hook (new) |
| `arrow_bytes` | Arrow memory materialized by this scan (`Materialized.bytes`) | engine hook (new) |
| `planned_points`, `candidate_rows`, `requested_bytes`, `read_calls` | existing `CopcScanStats` | engine |
| `footprint_open_bytes`, `footprint_physical_bytes`, `footprint_execute_bytes` | current physical footprint (`proc_pid_rusage` `ri_phys_footprint`) before open, after physical planning, after execute | runner (OS) |
| `peak_rss_bytes` | `getrusage(RUSAGE_SELF).ru_maxrss` after execute: the process high-water mark, in bytes on macOS | runner (OS) |
| per process | `/usr/bin/time -l`: real/user/sys, maximum resident set size, peak memory footprint | OS, external |

Boundary rules:
- **Execute the plan just built.** `DataFrame::collect` plans again and would
  decode a second time. The existing `copc_query_evidence` example does this,
  harmlessly for correctness but wrongly for timing.
- **Planner overhead** is `physical_ns − revalidate_ns − decode_ns`. It's derived
  in analysis, not stored.
- **Not measured:** revalidation bytes, physical disk I/O, per-node chunk counts
  and allocator-level allocations. They're `unavailable`, never zero. Footprint
  differences are noisy because allocators keep freed pages. `ru_maxrss` only rises,
  so within a process only the first observations can move it.
- **Excluded from the query interval:** fixture generation, compilation, the oracle
  and validation. Fixture write time and bytes go in its manifest.

### 3. Correctness, repetitions, order and limits

- **Every observation:**
  - the timed query is `SELECT COUNT(*), AVG(z) FROM points WHERE <clause>`;
  - count and mean must equal the oracle exactly. Every z is a multiple of 0.25
    with |z| ≤ 1024, so each partial sum of ≤ 10,000 values is exact in `f64` in
    any order, and `sum / count` is bit-identical. An empty result needs a NULL mean;
  - every bounded Selective plan must contain `FilterExec`.
- **Once per process, after the measured repetitions:** an untimed
  `SELECT x, y, z, classification` whose multiset must equal the oracle rows. It
  compares sorted tuples, not `labels_for`, which is O(n²).
- **Status values:** `ok`, `mismatch:<check>` or `error:<kind>`. Every
  observation is kept.
- **Process layout:** one process per (source, case, mode), so `ru_maxrss` and
  `/usr/bin/time -l` describe that case alone. Each runs 1 warm-up (recorded,
  `warmup = true`) and 5 measured repetitions.
- **Sweep:** 8 cases × 2 modes = 16 processes, 96 observations.
- **Order:** modes alternate, and the starting mode flips each case (F,S then S,F),
  so neither mode always runs first. This reduces one-sided order effects; it
  doesn't remove them.
- **Cache:** the OS file cache is uncontrolled and probably warm, because the
  fixture was just written. It's labeled `cache = uncontrolled-warm`. No sudo,
  purge or system change.
- **Limits:**
  - one sweep per run. Stop if a sweep takes more than 10 minutes (expected:
    seconds) or a dataset run directory grows past 10 MiB;
  - no repetition or workload increase without agreement;
  - existing ceilings apply unchanged.

### 4. Dataset, runner and costs

The dataset lives under `data/final/engine_measurements/<run-id>/`, which is
ignored by Git; summaries enter Git only through the report. `run-id` is a UTC
timestamp, and the directory is made with `create_dir`, so a run never overwrites
another. Runs accumulate across sprints. Each run holds:
- `manifest.txt`:
  - schema version 1 and run id;
  - Git revision and dirty flag, rustc/cargo versions, release profile;
  - target triple, OS version and CPU model, but **no hostname or username**;
  - for each source: repo-relative path, size and `shasum -a 256`;
  - generator parameters, case clauses and command lines.
- `observations.csv`: one row per observation. Fields: `schema_version`, `run_id`,
  `source`, `case`, `mode`, `process`, `repetition`, `warmup`, the table §2 fields,
  `rows`, `mean_z`, `status`.
- `processes.csv`: one row per process with the `/usr/bin/time -l` values.
- **Schema 2 (2026-12-19, at the human's request after 007c):** adds
  `disk_read_open_bytes`, `disk_read_physical_bytes` and `disk_read_execute_bytes`,
  the process's cumulative storage reads. See
  [ADR 0004 amendment 1](../../decisions/0004-engine-measurement-dataset.md#amendment-1--schema-2-adds-process-disk-reads-2026-12-19).

Files that will be added or changed:
- `src/tools/copc_fixture_v2.rs` and `examples/write_copc_fixture_v2.rs`: the
  fixture writer and its oracle;
- `src/copc.rs` and `src/source.rs`: three new `CopcScanStats` fields, with tests;
- `examples/engine_measurements.rs`: one process runs one (source, case, mode) and
  appends rows;
- `scripts/measure_engine.sh`: makes the run directory and manifest, runs the 16
  processes under `/usr/bin/time -l`, and writes `processes.csv`;
- `libc = "=0.2.191"` as a **dev-dependency** only. It's already locked and cached,
  so the lockfile shouldn't change; `--locked` will confirm. Its two FFI calls are
  macOS-only, and the runner refuses other platforms rather than mislabel units.

Build profile and disk:
- The runner is built with `--release`. Library tests and clippy stay in the debug
  profile, so two artifact trees exist.
- The estimate, not measured, is about 2–3 GiB per tree. Target size is recorded
  after each build, and work stops at the 6 GiB growth ceiling.
- If debug and release together approach it, the fallback is to run the tests with
  `--release` too, for one tree. That's weaker, because overflow checks and debug
  assertions are off. Choosing it needs agreement.
- Cargo stays offline and locked; no download.

**Proposed lesson split.** These are separate, reviewable components, so this
contract proposes four lessons instead of three:
1. **007b:** fixture v2 and its oracle.
2. **007c:** engine hooks, runner, script and the first sweep.
3. **007d:** interpretation and handoff, today's 007c.

The human accepted the split on 2026-12-19. The
README and lesson files are renumbered to match:
- [007b](007b_copc_fixture_v2.md): fixture v2;
- [007c](007c_bounded_measurement_runner.md): runner;
- [007d](007d_engine_review_and_handoff.md): interpretation and handoff.

The memory decision is formalized as
[ADR 0004](../../decisions/0004-engine-measurement-dataset.md).

## Assumptions and handoff

Refreshed on 2026-12-18 and executed on 2026-12-19 against `main` at `9733807` plus
the committed 007 drafts (`8199f32`). Recheck APIs if the engine changes before its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 007a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 007a retrospective (Phase 3 — review)

**Delivered 2026-12-19 (agent, delegated). Accepted by the human on 2026-12-19.**

The human:
- accepted the lesson split and the `libc` dev-dependency;
- asked for the memory decision to be formalized as an ADR, now
  [ADR 0004](../../decisions/0004-engine-measurement-dataset.md);
- asked that the double decode be fixed. Both examples now execute the plan they
  built; the fix is recorded in [007b](007b_copc_fixture_v2.md#lesson-007b-retrospective-phase-3--review);
- assigned 007b with a waived attempt.

- **Outcome:** the [measurement contract v1](#measurement-contract-v1-accepted-2026-12-19)
  covering the human's three decisions, and the teaching companion
  [007a_walkthrough.md](007a_walkthrough.md).
- **Evidence:** facts were checked by reading pinned sources in the local Cargo
  cache, with nothing compiled, generated or run:
  - copc-rs 0.5.0 `writer.rs` (one hierarchy page, greedy fill);
  - las 0.9.5 `classification.rs` (class 12 rejected);
  - libc 0.2.191 (`getrusage`, `proc_pid_rusage`, `RUSAGE_INFO_V4`);
  - `source.rs` (inclusive ceilings, decode inside `scan`).
- **Discoveries:**
  - class 12 can't be written, so recipe v2 maps it to 1;
  - `DataFrame::collect` plans and decodes again, so the runner must execute the
    built plan;
  - decision 3 adds engine hooks and a dev-dependency, both scoped above.
- **Differences from the draft:**
  - memory and phase checkpoints added at the human's request;
  - a four-lesson split proposed;
  - no runner or measurement work done.
- **Unverified:**
  - the writer's real v2 layout;
  - real build sizes, which are estimates;
  - whether timer resolution matters at v2 scale.
- **Next:** the human reviews the contract, including the split and the `libc`
  dev-dependency, then accepts it or asks for changes. 007b needs its own
  assignment.
