# ADR 0004 — Record engine time and memory as an append-only measurement dataset

Created: 2026-12-19T19:46:31Z
Last updated: 2026-12-19T21:14:25Z

**Status:** Accepted by the human on 2026-12-19: decision 3 in
[Lesson 007a](../sprints/007_engine_checkpoint/007a_measurement_contract.md#human-decisions-2026-12-19),
formalized here at their request.
**Context revision:** `1c538757798e07a761c369d47b330b176a75eade` (committed 007a
contract on `feature/007-engine-checkpoint`).
**Implementation revision:** `31515aa` (Lesson 007c, schema 1, accepted
2026-12-19). Schema 2 is uncommitted on top of it, in Lesson 007d. First runs:
`20261219T204057Z` (schema 1) and `20261219T211357Z` (schema 2), under
`data/final/engine_measurements/`.

## Context

Sprint 007 measures the local engine for the first time. The 007a draft offered
three memory choices:
1. omit memory;
2. record one process-wide peak per run;
3. record memory as part of the measurement.

The human chose to **track time and memory as a dataset that grows while the engine
is built**. They will use it to back later comparisons with alternative engines and
to showcase the completed v1 engine. That requires readings at the engine's natural
boundaries, not one number per run. The draft had listed allocator instrumentation
and broad benchmark frameworks as out of scope.

Observed facts when this was decided:
- Sprint 006 decodes COPC points **inside `TableProvider::scan`, during physical
  planning**.
- Rust's standard library has no portable process-memory call. On macOS,
  `getrusage(RUSAGE_SELF).ru_maxrss` reports peak resident bytes, and
  `proc_pid_rusage(.., RUSAGE_INFO_V4)` reports the current physical footprint. Both
  are declared by `libc` 0.2.191, which is already in `Cargo.lock`.

## Decision

1. **Named checkpoints on the real query path.**
   - The runner times these phases: open, register, logical plan, physical plan,
     execute, plus one end-to-end interval.
   - The engine reports its own phases in `CopcScanStats`: `revalidate_ns`,
     `decode_ns` and `arrow_bytes`, alongside the existing work counters.
   - A future engine component adds its own named phases under the same schema.
2. **Memory at those checkpoints, labeled by layer.**
   - Engine: Arrow bytes materialized.
   - Process: current footprint at three checkpoints, and peak resident size.
   - External: `/usr/bin/time -l` for each process.
   - One process runs one (source, case, mode), so a peak belongs to one case.
3. **An append-only, self-describing dataset.**
   - Each run gets its own directory under `data/final/engine_measurements/<run-id>/`,
     created with `create_dir`, so a run can never overwrite another.
   - Each run holds a manifest, `observations.csv` with a `schema_version` column,
     and `processes.csv`.
   - The manifest records Git revision and dirty state, toolchain, profile, OS,
     CPU model and source hashes. It records no hostname or username.
   - The dataset stays outside Git; summaries enter Git through reports.
4. **Correctness is part of every record.** Each observation carries a status. A
   failed or mismatched observation is kept and never summarized as a time.
5. **The smallest mechanism.** `libc` is a dev-dependency used only by the runner,
   with two macOS FFI calls. The runner refuses other platforms rather than mislabel
   units.

The [007a contract §2–§4](../sprints/007_engine_checkpoint/007a_measurement_contract.md#2-metrics-and-operation-boundaries)
holds the field-level definitions and the protocol.

## Rationale

- **Phases explain a total.** A total time alone can't separate fixed per-scan
  costs from decode savings. 006 suggested that distinction will matter most.
- **One mechanism for many numbers.** Memory and time read at the same checkpoints
  can be compared without a second instrumentation scheme.
- **Lineage protects comparisons.** Append-only runs with manifests let a 2027
  comparison cite exactly which code and data produced each number. This follows
  [the data rules](../../.rules/pipeline_io.mdc).
- **Fewer tools to maintain.** Flat CSV is readable by Rust, Python, DuckDB or a
  spreadsheet, with no new tooling.

## Alternatives considered

- **Omit memory.** Rejected by the human: it leaves the planned showcase without
  memory evidence.
- **Process peak only (`/usr/bin/time -l`).** Kept as an external cross-check, but
  it can't show which phase used the memory.
- **A tracing or metrics framework** such as `tracing` spans or a metrics crate.
  These are new dependencies plus a design for exporting the data, for a handful
  of fixed checkpoints. Revisit when the engine has many components.
- **An allocator profiler or counting global allocator.** It would give exact
  allocation counts, but it changes the program being measured and is a larger
  build. Still out of scope.
- **A database or Parquet store for results.** Not needed at this size.

## Assumptions

- The macOS readings mean what their documentation says:
  - `ru_maxrss` is in bytes and only rises during a process;
  - `ri_phys_footprint` is the current footprint and is affected by allocator page
    retention.
- `std::time::Instant` is monotonic, and its resolution is fine enough for the
  phases of a 10,000-point query. This is unverified until the first sweep.
- Results come from one developer machine. Numbers aren't comparable across
  machines unless the manifest shows the same CPU, OS and profile.

## Invariants

- A run directory is never modified after its run completes. Corrections create a
  new run.
- A change to a column's meaning increments `schema_version`. Old rows keep the
  old meaning.
- An unavailable metric is recorded as unavailable, never zero.
- Timed intervals exclude fixture generation, compilation, the oracle and
  validation.
- Each observation executes the physical plan it just built. It never re-plans, so
  it never decodes twice.
- No private host details or absolute local paths are written to the dataset.

## Consequences and risks

- `CopcScanStats` gains three public fields. Library tests must cover them.
- There is a new `unsafe` FFI surface, limited to the runner. Each call has its
  safety promise stated.
- Memory differences between checkpoints are noisy, and peak includes runtime and
  library memory. Reports must say which layer a number belongs to.
- Over time the dataset can grow. Each run is expected to be under 10 MiB; a larger
  run stops for review.
- Results are macOS-only until a Linux reader is added and labeled.

## Revisit when

- The engine gains components beyond the COPC scan path, such as other sources,
  remote I/O or a distributed mode, and their phases don't fit this schema.
- Measurements are needed on another OS, or cross-machine comparison is planned.
- Checkpoint noise or timer resolution prevents interpretation at the agreed scale.
- Engine decoding moves out of physical planning, for example to lazy decode during
  execution. Phase boundaries and their meanings change, so that needs a schema
  version bump.

## Amendment 1 — schema 2 adds process disk reads (2026-12-19)

The human accepted 007c and asked that a per-process count of bytes read from
storage be tracked from now on. The decision itself is unchanged; this adds one
measurement under it.

- **New columns:** `disk_read_open_bytes`, `disk_read_physical_bytes` and
  `disk_read_execute_bytes` in `observations.csv`.
- **Source:** `ri_diskio_bytesread` from the same `proc_pid_rusage` call that
  gives the footprint.
- **Meaning:** cumulative bytes this process has read from storage since it
  started. Page-cache hits don't count. The difference between two checkpoints is
  what a phase read from disk.
- **Schema:** `schema_version` is now 2, following this ADR's invariant. Schema 1
  runs keep their meaning, and those columns are simply absent from them.
- **What it narrows:** 007a listed physical I/O as unavailable. It's now
  available per process, but it still isn't attributed per scan, and it still
  isn't the provider's revalidation bytes.
- **First observation:** in run `20261219T211357Z`, every query phase read 0
  bytes from storage, so the warm page cache served all fixture reads. Only the
  first process had read about 1.04 MiB before its first query, consistent with
  the new binary loading.

## Evidence

- [007a contract](../sprints/007_engine_checkpoint/007a_measurement_contract.md#measurement-contract-v1-accepted-2026-12-19)
  and [walkthrough](../sprints/007_engine_checkpoint/007a_walkthrough.md) §4 and §7.
- Pinned sources read: libc 0.2.191 (`getrusage`, `proc_pid_rusage`,
  `RUSAGE_INFO_V4`, `ri_phys_footprint`) and DataFusion 56.0.0
  `DataFrame::collect`.
