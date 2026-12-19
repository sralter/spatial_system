# Lesson 007a walkthrough — Designing a measurement before writing a benchmark

Created: 2026-12-19T19:23:12Z
Last updated: 2026-12-19T19:23:12Z

On 2026-12-19 the human decided 007a's three open choices and delegated the
lesson. This companion explains how the
[measurement contract](007a_measurement_contract.md#measurement-contract-v1-delivered-2026-12-19-human-acceptance-pending)
was designed and why each rule is there. It doesn't establish human understanding
or acceptance; 007a review is pending.

Source context: `feature/007-engine-checkpoint` at `8199f32` plus this uncommitted
documentation. Nothing was compiled, generated or run. Every claim about a library
comes from reading its pinned source in the local Cargo cache: copc-rs 0.5.0, las
0.9.5 and 0.11.2, libc 0.2.191 and DataFusion 56.0.0.

## 1. The problem: a number needs a question

"Selective is 2× faster" means nothing until you know:
- what was timed;
- on which file and build;
- whether both answers were right;
- how much the number moves when you run it again.

007a fixes all of that **before** any code exists, so the 007c runner can't
quietly choose what to measure to fit the result.

The contract starts with a question and the outcomes that would count against the
expected benefit (§ Question). Writing the losing outcome down first matters.
Selective might do far less decoding and still be no faster, because every scan
pays fixed costs. That's a result to report, not a bug to tune away until the
numbers look nice.

## 2. Where the work actually happens

This is the most important diagram in the sprint:

```text
open_copc(path, mode)            validate header + hierarchy        open_ns
SessionContext + register        catalog bookkeeping                 register_ns
context.sql("SELECT ...")        parse + logical plan, no file I/O   logical_ns
frame.create_physical_plan()     ── calls LocalPointTable::scan ──   physical_ns
    load_copc_batches              revalidate (stamp, inspect)        revalidate_ns
    copc::scan                     copc-rs open, prune, decode        decode_ns
collect(plan, task_ctx)          residual FilterExec + aggregate     execute_ns
```

Sprint 006 decodes **eagerly during planning**. The provider's `scan()` reads the
points and wraps them in an in-memory table. So if you timed only the last step,
which feels like "running the query", you'd time the part that's nearly the same
in both modes, and miss the decoding the comparison is about. That's why the
primary metric, `query_ns`, runs from before `sql` to after `collect`.

### The double-planning trap

Reading DataFusion 56's source shows this:

```rust
// datafusion-56.0.0/src/dataframe/mod.rs
pub async fn collect(self) -> Result<Vec<RecordBatch>> {
    let task_ctx = Arc::new(self.task_ctx());
    let plan = self.create_physical_plan().await?;   // plans (and decodes) again
    collect(plan, task_ctx).await
}
```

`DataFrame::collect` builds a new physical plan. If you call
`create_physical_plan()` yourself to time it, then call `frame.collect()`, the
file is decoded **twice**. The existing `copc_query_evidence` example does exactly
this. That's harmless there, because it checks answers, but for timing it doubles
the measured work.

The runner will build the plan once and run that plan. It uses the free function
`datafusion::physical_plan::collect(plan, task_ctx)`. Here is an illustrative
sketch; it hasn't been compiled:

```rust
let task_ctx = Arc::new(frame.task_ctx());   // borrow before `frame` is consumed
let plan = frame.create_physical_plan().await?; // `self` by value: frame is moved here
let batches = datafusion::physical_plan::collect(plan, task_ctx).await?;
```

The Rust detail here is that `create_physical_plan(self)` takes the `DataFrame`
**by value**. After that call, `frame` is moved and can't be used. That's why the
task context is taken first. The compiler would reject the opposite order with
"use of moved value", which is ownership protecting you.

## 3. Two clocks inside the engine

`physical_ns` mixes three things:
- DataFusion's own planning;
- the provider re-checking the file;
- the decode.

The human asked for checkpoints at the system's real boundaries. So two
`Instant` intervals go inside `load_copc_batches`, around the revalidation block
and around `copc::scan`. Their values travel back in `CopcScanStats`, the struct
006 already returns from `last_copc_scan()`. Planner overhead is then a
subtraction: `physical_ns − revalidate_ns − decode_ns`.

`std::time::Instant` is a **monotonic** clock: it never jumps backwards when the
wall clock is adjusted. That makes it the right tool for durations. A timestamp
such as `2026-12-19T19:23:12Z` answers "when"; an `Instant` difference answers
"how long".

## 4. Three different "memory" numbers

Memory is easy to report and easy to misread. The contract records three kinds,
each labeled with its layer:

| Number | What it really is | Trap |
|---|---|---|
| `arrow_bytes` | Bytes of Arrow arrays this scan built. 006 already computes it for the 1 MiB ceiling. | Exact and repeatable, but only the engine's own data, not the process. |
| footprint (`ri_phys_footprint`) | The process's **current** physical memory, the figure Activity Monitor shows. | Allocators keep freed pages, so it may not fall after a query. Differences between checkpoints are noisy. |
| `ru_maxrss` / `/usr/bin/time -l` | The process's **highest** resident size so far. | It only ever rises, and it includes the runtime, the libraries and every earlier repetition. |

Because the peak only rises, a process that ran all 16 case/mode pairs would just
report the largest case 16 times. So the contract runs **one process per
(source, case, mode)**. Each peak then belongs to one case.

**Why `libc`?** Rust's standard library has no portable call for process memory.
The two macOS calls, `getrusage` and `proc_pid_rusage`, are C functions. The
`libc` crate declares them for Rust. It's already in `Cargo.lock` (0.2.191) as a
dependency of a dependency and already in the local cache, so making it a direct
dev-dependency should not change the lockfile.

Calling a C function from Rust is `unsafe`. The compiler can't check that the
buffer you pass is the right size, so you promise it. The runner will keep each
`unsafe` block to a single call, with a comment stating the promise. On macOS
`ru_maxrss` is in **bytes**, while Linux reports kibibytes. Rather than risk
mislabeling, the runner will refuse to run on anything other than macOS.

An allocator profiler would count every allocation and is explicitly out of scope.
Unavailable metrics, such as disk I/O and revalidation bytes, are recorded as
**unavailable, never zero**. Zero is a measurement; a missing value is not.

## 5. Making 10,000 points with answers you can trust

Fixture v1's 10 points were checked by hand. Hand-checking 10,000 points isn't
possible, so v2 needs an **oracle**: a second way to get the answer that shares no
code with the system being tested.

```text
PointCloudGenerator(seed 7, 10,000) ──► rows ──► plain Rust filter ──► expected answer
                │
                └──► copc-rs writer ──► fixture.copc.laz ──► engine SQL ──► observed answer
                                                │
                                                └──► las 0.11 decode == generator rows?
```

- **Expected answers:** a plain closure, such as
  `|x, y, z| (100.0..=500.0).contains(&x) && ...`, applied to the generator's rows.
  No SQL, no copc-rs and no file are involved.
- **File fidelity:** a separate check proves the file holds exactly those rows. A
  different decoder, las 0.11, reads it back and the rows are compared as a
  multiset.

### Why exact equality of the mean is safe

Floating-point addition usually depends on order, and DataFusion is free to add in
any order, so comparing an `AVG` exactly is normally a mistake. Here it's
justified:
- Every z is a multiple of 0.25 with |z| ≤ 1024. In units of 0.25, each value is an
  integer of at most 4,096.
- 10,000 of them sum to at most about 41 million, below 2²⁶.
- An `f64` holds integers exactly up to 2⁵³. So every partial sum, in any order, is
  exact, and the single division `sum / count` gives the same bits in both
  computations.

The contract states this argument instead of using a tolerance. A tolerance would
hide small errors.

### A discovery: class 12

The generator emits classes 0–255. copc-rs writes points using las 0.9, whose
`Classification::new(12)` returns `Err(OverlapClassification)`. LAS 1.4 retired
code 12 in favour of an "overlap" flag bit. So about 1 in 256 generated points
couldn't be written. Recipe v2 maps 12 → 1 ("unclassified"), and the oracle
applies the **same** mapping. It's recorded in the recipe, so the change from the
generator's rows is explicit.

### Node size and the shape of the tree

copc-rs's greedy writer puts each point in the first node that has space,
starting at the root. With uniform random points and at most 250 points per node:
- the root takes the first 250 points, spread over the whole cube;
- each of the 8 level-1 children takes 250 points;
- the remaining ~7,750 spread over 64 level-2 nodes, about 120 each.

A small box must still read the root and one child at each level, but it skips
most of the tree. That gives the selective mode something real to skip. These are
estimates. The writer's actual layout is recorded in the fixture manifest, and
results are read against that.

## 6. Repetition, order and caches

- **Warm-up:** the first query in a fresh process pays one-time costs, such as
  page faults and lazy initialization. It's recorded and flagged `warmup = true`,
  not discarded silently.
- **Five measured repetitions:** enough to see whether times are stable or noisy.
  That isn't enough for statistical significance, and the report won't claim any.
- **Alternating order:** if FullScan always ran first, it would always meet a
  colder cache. Flipping the starting mode for each case spreads that bias.
  It reduces order effects; it doesn't remove them.
- **Uncontrolled cache:** the fixture was just written, so the OS probably holds
  it in memory. Forcing a cold cache needs `sudo purge`, which the envelope
  excludes. The run is labeled `cache = uncontrolled-warm` instead.

## 7. A dataset that grows

The human wants these numbers to pile up across sprints, ready for a later
comparison with alternative engines and a v1 showcase. Three choices serve that:
1. **Append-only runs.** Each run gets its own directory, created with
   `create_dir`, which fails if the directory already exists. A rerun can never
   overwrite history, which is the project's data-preservation rule.
2. **Self-describing.** `manifest.txt` records:
   - Git revision and dirty state;
   - toolchain and release profile;
   - OS and CPU model;
   - a SHA-256 of each source file.

   A number from 2027 can then be traced to the exact code and data that produced
   it.
3. **Versioned flat schema.** CSV with a `schema_version` column. Any later tool
   can read it, whether Rust, Python, DuckDB or a spreadsheet. A new column means
   a new schema version, not a silent change to the meaning of old rows.

It lives under the Git-ignored `data/final/` directory, as the data rules require.
No hostname or username is recorded, because the dataset may be shown publicly
one day.

## 8. Why this sprint is split into more lessons

Fixture v2 and the measurement runner are each a component you should be able to
review and explain on its own. Combined, one lesson would carry:
- a writer;
- an oracle;
- engine hooks;
- an FFI dependency;
- a script;
- a dataset format.

So the contract proposes:
1. **007b:** fixture v2.
2. **007c:** hooks, runner and the first sweep.
3. **007d:** interpretation.

This follows the bundle rule to split a newly found supporting component rather
than silently growing a lesson.

## 9. What is not established

- Nothing ran. The v2 layout, file size, build sizes and timings are all estimates
  or unknowns until 007b/007c.
- Release build size (about 2–3 GiB) is an estimate; the 6 GiB ceiling is checked
  after each build.
- Whether nanosecond timer resolution and noise allow conclusions at 10,000 points
  is unknown. If they don't, that's the finding.
- This walkthrough and the contract are not acceptance. The human reviews 007a,
  including the lesson split and the `libc` dev-dependency.
