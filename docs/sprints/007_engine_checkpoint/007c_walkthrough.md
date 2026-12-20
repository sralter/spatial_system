# Lesson 007c walkthrough — Turning a contract into measurements

Created: 2026-12-19T20:25:57Z
Last updated: 2026-12-19T20:47:00Z

On 2026-12-19 the human approved the 007c draft, waived their attempt and
delegated it. This companion explains the code and the first sweep. It doesn't
establish human understanding or acceptance, and it doesn't interpret the
results; that's 007d's job.

Source context: `feature/007-engine-checkpoint` at `5734316` (accepted 007b) plus
the uncommitted 007c diff. Verification vintage: 2026-12-19, macOS ARM64, Cargo
and rustc 1.100.1, DataFusion 56.0.0, copc-rs 0.5.0, libc 0.2.191. The concise
record is the
[007c retrospective](007c_bounded_measurement_runner.md#lesson-007c-retrospective-phase-3--review).

## 1. Before and after

- **Before:** the engine could say how much work a scan did (planned decodes,
  bytes requested), but not how long anything took or how much memory it used.
- **After:**
  - three new engine checkpoints;
  - a runner that measures one (source, case, mode) per process;
  - a script that runs the 16-process sweep;
  - the first run, recorded under `data/final/engine_measurements/<run-id>/` as
    ADR 0004 defines.

## 2. File map and control flow

```text
scripts/measure_engine.sh             build release runner → new run dir → manifest
  └─ 16 × /usr/bin/time -l engine_measurements <run> <source> <fixture> <case> <mode> <n> observations.csv
        resolve(case) → oracle rows (v1 hand-derived, v2 generator + predicate)
        6 × observe(): open → register → sql → create_physical_plan → collect
                       └─ provider scan: revalidate_ns │ copc::scan: decode_ns, arrow_bytes
                       check(): count, mean (bitwise), FilterExec, bounded
                       → one CSV row (empty field = unavailable)
        multiset_status(): untimed row-by-row check → stdout
  └─ parse /usr/bin/time output → processes.csv
```

## 3. The engine hooks

`CopcScanStats` gained three fields:

```rust
pub decode_ns: u64,             // measured inside copc::scan
pub arrow_bytes: u64,           // sum of get_array_memory_size() of emitted batches
pub revalidate_ns: Option<u64>, // set only by the provider
```

Why `Option` for one of them? `copc::scan` can be called directly, as the unit
tests do, without the provider's revalidation step. Writing `0` there would claim
"revalidation took no time", which is false. `None` says "this step didn't
happen". This is ADR 0004's rule that unavailable is never zero, applied in the
type system.

`arrow_bytes` is counted by wrapping the sink in a small closure:

```rust
let mut emit = |batch: RecordBatch| {
    arrow_bytes += batch.get_array_memory_size() as u64;
    sink(batch)
};
```

The closure **mutably borrows** `arrow_bytes` and `sink` for as long as it lives.
Rust allows this because nothing else touches them until `emit` is last used,
just before the struct is built. The `as u64` converts from `usize`, which can't
lose information on a 64-bit machine.

`nanos(duration)` converts a `Duration` with `u64::try_from(..).unwrap_or(u64::MAX)`.
`as_nanos()` returns a `u128`, and a plain `as u64` would silently wrap around for
huge values. Saturating at the maximum is honest, though no real query comes
close: `u64` nanoseconds is about 584 years.

## 4. One observation

`observe` follows the 007a §2 table exactly. The key lines are:

```rust
let query = Instant::now();
let frame = context.sql(&sql).await?;                 // logical_ns
let task_ctx = Arc::new(frame.task_ctx());
let plan = frame.create_physical_plan().await?;       // physical_ns: decode happens here
let batches = collect(Arc::clone(&plan), task_ctx).await?; // execute_ns
observation.query_ns = nanos(query);                  // one interval, not a sum
```

- `Arc::clone(&plan)` gives `collect` its own reference-counted handle while the
  runner keeps one to check for `FilterExec` afterwards. Cloning an `Arc` copies
  a pointer and bumps a counter; the plan itself isn't copied.
- Every check comes **after** the timer stops, so validation never inflates a
  time.
- The `async { ... }.await` block lets `?` exit early from any step. The status is
  then set from the error's **variant name** only, such as `error:Execution`. An
  error message could contain a local path, and the dataset must hold none.

`check` compares the mean with `f64::to_bits`, which compares the exact 64-bit
patterns. That's stricter than `==`, and it's justified by the exactness argument
in 007a §3.

## 5. Memory readings and `unsafe`

```rust
let mut usage = MaybeUninit::<libc::rusage>::zeroed();
// SAFETY: getrusage writes one `rusage` into this correctly sized buffer.
let status = unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) };
```

- `MaybeUninit<T>` is memory that is *allowed* to be uninitialized. You hand it
  to C, and then promise, with `assume_init`, that C filled it in. That promise
  is only made after checking `status == 0`.
- Each `unsafe` block holds a single FFI call. Its `// SAFETY:` comment states
  what the caller guarantees, a Rust convention reviewers rely on.
- `proc_pid_rusage` takes its buffer as `rusage_info_t *`, which is a
  `void **` in C. That's why the pointer is cast with `.cast::<libc::rusage_info_t>()`.
- The `#[cfg(target_os = "macos")]` module holds the real calls. A stub module
  for other platforms returns `None`, and `run` refuses to start off macOS.

## 6. The script

`measure_engine.sh` is plain POSIX `sh`:
- It refuses absolute fixture paths, so no `/Users/...` path reaches the manifest.
- It builds the release runner **before** creating the run directory, so
  compilation is never inside a measurement.
- `mkdir "$dir"` fails if the run exists. It uses no `-p` on that directory, on
  purpose.
- It alternates the starting mode per case: `full selective`, then
  `selective full`, and so on.
- It parses three things from `/usr/bin/time -l`: the `real/user/sys` line,
  `maximum resident set size` and `peak memory footprint`.
- It stops on a correctness failure (exit status) or after 600 seconds.

## 7. The lockfile correction

007a predicted that adding `libc` would leave `Cargo.lock` unchanged. That was
wrong in one detail. `Cargo.lock` lists each workspace package's own
dependencies, including dev-dependencies, so the `spatial-core` entry gained one
line, `"libc"`. No package was added or downloaded. `cargo metadata --offline`
wrote the change and `--locked` builds then accepted it.

## 8. Reading the first run

Run `data/final/engine_measurements/20261219T204057Z/`:
- **Size and duration:** 156 KiB; the sweep took 4 s.
- **Machine:** Apple M2, macOS 27.2.1, release build.
- **Code and data:** Git `5734316` plus the uncommitted 007c diff, so
  `git_dirty=true`. The manifest records the SHA-256 of both fixtures.
- **Correctness:** all 96 observations are `ok`, and all 16 multiset checks are
  `ok`.

Medians of the 5 measured repetitions, in milliseconds (the full ranges are in
the CSV). "Planned" is the number of points copc-rs planned to decode:

| Case | Rows | Planned sel / full | `query` sel / full | `decode` sel / full | `revalidate` | Arrow KiB sel / full |
|---|---|---|---|---|---|---|
| v1-q1 | 4 | 7 / 10 | 1.51 / 2.36 | 0.76 / 1.57 | ~0.3 | 25.4 / 25.4 |
| v1-control | 0 | 4 / 10 | 1.08 / 1.85 | 0.42 / 1.19 | ~0.25 | 0 / 25.4 |
| v1-whole | 10 | 10 / 10 | 2.09 / 1.87 | 1.30 / 1.18 | ~0.26 | 25.4 / 25.4 |
| v2-small | 88 | 637 / 10,000 | 2.21 / 21.96 | 1.18 / 21.21 | ~0.27 | 25.4 / 253.8 |
| v2-octant | 1,144 | 1,506 / 10,000 | 4.06 / 22.64 | 3.29 / 21.56 | ~0.3 | 50.8 / 253.8 |
| v2-slab | 1,274 | 3,180 / 10,000 | 7.33 / 23.70 | 6.59 / 22.48 | ~0.29 | 50.8 / 253.8 |
| v2-whole | 10,000 | 10,000 / 10,000 | 22.22 / 22.17 | 21.42 / 21.38 | ~0.28 | 253.8 / 253.8 |
| v2-class | 4,991 | 10,000 / 10,000 | 22.37 / 22.77 | 21.55 / 21.78 | ~0.3 | 253.8 / 253.8 |

How to read it, without interpreting (that's 007d):
- **Where time goes.** `physical_ns` holds almost all of `query_ns`, and
  `decode_ns` almost all of `physical_ns`. Execution, meaning the residual filter
  and aggregate, is under 0.1 ms everywhere.
- **v1 is overhead-sized.** A 10-point query takes 1–2 ms. About 0.25 ms of that is
  revalidation, and opening the table, which is outside the query interval, adds
  another 0.25 ms or so. That's the fixed cost 007a expected.
  On `v1-whole`, Selective is slightly slower than FullScan with the same 10
  decodes. Whether that's noise or the cost of passing bounds is a 007d question.
- **On v2, planned decodes and time track each other.** On v2 the pruning
  savings are large relative to fixed costs.
- **When nothing is pruned, both modes match:** `v2-whole` (box covers the cube)
  and `v2-class` (filter not pushed down).
- **`arrow_bytes` comes in 25.4 KiB steps.** The batch builder reserves capacity
  for 1,024 rows (`MAX_BATCH_SIZE`), and `get_array_memory_size` counts reserved
  capacity, not rows used. So 88 rows and 10 rows both cost one batch, and the
  number counts batches. That is a real property of the engine, worth knowing
  before using `arrow_bytes` as "data size".
- **Process memory is flat.** Peak RSS is about 34–36 MiB in every process.
  `/usr/bin/time`'s peak footprint is about 11–13 MiB. The two differ because RSS
  counts shared system-library pages that the footprint doesn't. Per-scan Arrow
  memory (at most 254 KiB) is too small to show at process level. That's
  expected, not a measurement failure.
- **First-process outlier.** Process 0 took 1.59 s wall time versus about 0.02 s
  for the others, with only 0.03 s of user CPU. That's most likely the first
  launch of a newly built binary (loading and verifying it). It's outside every
  query timer, which is exactly why the contract keeps process time separate.

## 9. Something found along the way

`rusage_info_v4` also has `ri_diskio_bytesread`, a per-process count of bytes
read from disk. 007a listed physical disk I/O as unavailable. This field could
fill that gap at process level in a future schema version. It isn't added now,
because the schema v1 fields were agreed and a new column is a new version.

## 10. What is not established

- One run, one machine, uncontrolled warm cache, 5 repetitions. There are no
  statistics and no claims beyond this file.
- The run was recorded from a dirty working tree. A rerun after commit would give
  a clean revision; the manifest makes this explicit either way.
- Interpretation, including whether the small v1 differences are real, belongs
  to 007d.
- Passing checks and this walkthrough are not acceptance.
