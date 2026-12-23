# Lesson 008a — Streaming contract, ADR 0005 and measurement schema 3

Created: 2026-12-20T18:26:02Z
Last updated: 2026-12-23T18:39:29Z

> **Sprint:** 008 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — assignment (draft, awaiting review) · **Handoff:** “Lesson 008a ready”

**Requires:** Sprint 007 accepted and merged (met, `35c8068`).
**Blocks:** 008b–008d (hard gate).
**Parent record:** [Bundle overview](README.md); [checkpoint report §10](../../reports/local_engine_checkpoint.md#10-next-bounded-direction-proposal).
**Reference:** [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md), [ADR 0004](../../decisions/0004-engine-measurement-dataset.md), [007a contract](../007_engine_checkpoint/007a_measurement_contract.md), [dependencies](../../../.rules/dependencies.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/008-streaming-copc-decode` → `main`.
**Ownership:** Human by default; not yet assigned or delegated.
**Decision guide:** [008a_decision_guide.md](008a_decision_guide.md) explains the background and trade-offs for questions 1–12. [Part 2](008a_decision_guide_c5_c8.md) (2026-12-23) covers C5–C8: file changes, errors, completeness and `LIMIT`.

## Objective

Write the contract that 008b–008d implement: where decoding runs, how a scan is
split into partitions, what bounds memory, how errors, cancellation, `LIMIT` and
file changes behave, and how the measurement dataset changes. Record the two
consequential choices as decisions.

**Done when:**
1. [Streaming contract v1](#streaming-contract-v1-decisions-recorded-2026-12-22)
   settles every open decision. The human's answers were recorded on 2026-12-22;
   the proposals in C5–C8 still need review.
2. **ADR 0005**, "Own COPC node reader and streaming partitioned scans", is drafted.
   It supersedes ADR 0003's "do not write a COPC parser, traversal or index" for
   *reading*, and keeps copc-rs for writing fixtures and as a cross-check.
3. **ADR 0004 amendment 2** defines schema 3.
4. One small feasibility probe (below) shows that `laz 0.13` decodes one fixture
   v2 node to the same points as copc-rs, or reports why it can't.
5. The human accepts the contract and both decision records.

## Why this lesson exists

Moving decoding changes what every timer, counter and error means. Partitions
change the order rows arrive in and the order sums are added. Writing our own
decoder reverses an accepted ADR. Settling all of that on paper first keeps 008b
and 008c from making contract decisions in the middle of the code.

## Context walkthrough — what exists

Reading path, in order:

| Read | What it tells you |
|---|---|
| [source.rs](../../../rust/spatial-core/src/source.rs) `scan` (~line 316) | Decoding happens *inside* the async `scan`; the result is wrapped in `MemTable` |
| `source.rs` `load_copc_batches`, `check_stamp`, `Materialized` | Revalidation, file-change checks and the 10,000-row / 1 MiB caps |
| [copc.rs](../../../rust/spatial-core/src/copc.rs) `inspect_read` | We already read the header and every hierarchy entry ourselves; the 1 MiB cap and the child-page guard live here |
| `copc.rs` `scan`, `guarded` | Today's copc-rs decode loop, the "must exhaust planned decodes" check, and panic-to-error conversion |
| copc-rs 0.5.0 `src/reader.rs` `points`, `PointIter::next` | One iterator over all nodes, borrowing the reader; `.unwrap()` inside `next` |
| copc-rs 0.5.0 `src/decompressor.rs` (53 lines) | The node decoder we'd reproduce: seek, `reset`, `set_fields_from`, `decompress_next` |
| laz 0.13.0 `src/record.rs` `LayeredPointRecordDecompressor` | The API our reader would call |
| las 0.11.2 `raw::Point::read_from` | Turns 30 decoded bytes into a raw point (integers before scaling) |
| DataFusion 56 `physical-plan/src/streaming.rs` | `PartitionStream { schema, execute(ctx) -> SendableRecordBatchStream }` and `StreamingTableExec::try_new(schema, partitions, projection, orderings, infinite, limit)` |
| DataFusion 56 `physical-plan/src/stream.rs` | `RecordBatchReceiverStream::builder(schema, capacity)`, `spawn_blocking`, and the sender it hands you |
| [engine_measurements.rs](../../../rust/spatial-core/examples/engine_measurements.rs) `observe` | Which phase timer would contain decoding after the change |

Paths for third-party crates are under `~/.cargo/registry/src/index.crates.io-*/`.
Reading them needs no network.

## Concepts you'll need

- **Plan versus execution.** `create_physical_plan` builds a tree of operators.
  `collect` (or `execute(partition)`) runs it. Today our leaf operator is built
  *from already-decoded data*. After this sprint, the leaf holds only a
  description (path, node list, bounds) and decodes when executed.
- **`Stream` versus `Iterator`.** An `Iterator` hands out items when you call
  `next`. A `Stream` is its async counterpart: `poll_next` may answer "not yet,
  I'll wake you", so the runtime can do other work meanwhile.
  `SendableRecordBatchStream` is a boxed `Stream` of `Result<RecordBatch>`.
- **Blocking work.** Decompressing is CPU and file work with no `.await`. Running
  it directly on a Tokio worker stalls every other task on that worker. A
  *blocking thread* (`spawn_blocking`) is the standard place for it.
- **Bounded channels and backpressure.** The decoder thread sends batches into a
  channel that holds at most `capacity` batches. When the consumer is slower, the
  send waits. That wait is what bounds memory: at most `capacity` batches plus the
  one being built, per partition.
- **Cancellation.** When a query stops early (`LIMIT`, an error elsewhere, the
  user dropping the result), DataFusion drops the stream. The decoder's next send
  then fails, which is its signal to stop.
- **Partitions.** DataFusion runs each partition's stream independently, possibly
  in parallel. Rows from different partitions interleave in no defined order.
  That's legal in SQL without `ORDER BY`, but it means test comparisons must be
  multisets, and sums are added in a new order.

## The questions the contract must answer

1. **Plan node.**
   - **A: `StreamingTableExec` plus our `PartitionStream`:** least code, but no
     custom metrics.
   - **B: a custom `ExecutionPlan`:** more code (`properties`, `children`,
     `with_new_children`, `execute`). It can carry a `MetricsSet`, so
     `EXPLAIN ANALYZE` would show planned points and decode time per partition.

   Recommendation: A in 008b unless B's metrics are wanted now.
2. **Statistics.** `last_copc_scan()` is read by the runner and two examples. With
   partitions, a scan is finished only when *every* partition is. Propose a
   per-scan accumulator shared by the partitions, published when the last one
   completes; an abandoned (cancelled) scan publishes nothing. Rename it if it
   also covers LAS.
3. **Partition plan.**
   - **When it's computed:** during planning, from the hierarchy and the bounds.
     Planning reads metadata only, never points.
   - **Grouping:** nodes in file order, split into `target_partitions` groups of
     roughly equal point counts.
   - **Small cases:** fewer nodes than partitions gives fewer partitions. Zero
     nodes gives one empty partition.
4. **Memory bound.** Channel capacity per partition (proposed 2) × batch size
   (1,024 rows), plus one batch under construction. The hierarchy, still read
   whole, gets its own cap (proposed 16 MiB). Nothing else is capped. Found
   2026-12-21: las 0.11 allocates each EVLR's *stated* length before reading it.
   So every stated size (EVLRs, hierarchy, node chunks, LAS point counts) must be
   checked against the file size and the caps **before** las or copc-rs reads the
   file. See [decision guide §4](008a_decision_guide.md#decision-4-the-cap-on-the-hierarchy-the-copc-index).
5. **File changes.** Each partition checks the file stamp when it opens the file
   and after its last batch. A change becomes an `Execution` error. Revalidation
   runs once per execution, not once per partition. Settle how it's shared.
6. **Errors.** Today a failed scan returns no batches. With streaming, some
   batches may already have gone downstream before an error. The query still
   fails as a whole, because `collect` returns the error. State this explicitly.
   Panics inside laz must still become errors, so `guarded` runs *inside* the
   blocking thread.
7. **Completeness checks.** Keep "a completed partition decoded exactly its
   planned points" and "a full scan returned every declared point". Skip both
   when the stream was cancelled, which is not an error.
8. **`LIMIT`.** Either pass `limit` to the plan node or rely on DataFusion's limit
   operator plus cancellation. Exactness is unaffected either way, because the
   residual `FilterExec` remains.
9. **Exact means across partitions.** Restate the 007a argument: partial sums of
   ≤ 10M quarter-multiples with |z| ≤ 1024 stay below 2³⁶ quarters, so f64 adds
   them exactly in any grouping.
10. **Oracle at 10M.** A sorted multiset of 10M rows needs about 320 MB per side.
    Propose a streamed oracle instead: count, exact sum of z, and an
    order-independent fingerprint, such as a wrapping sum of a hash of each row.
    Full multisets stay for v1/v2.
11. **Schema 3** (ADR 0004 amendment 2):
    - decode moves from `physical_ns` to `execute_ns`;
    - new `first_batch_ns` (time to first batch), `partitions` and
      `source_format` (`copc` | `las`);
    - `planned_points` becomes the sum over partitions.

    Unchanged: the "unavailable is empty, never zero" rule, and schema 1/2 runs,
    which stay as they are.
12. **ADR 0005 content.**
    - **Context:** copc-rs's private per-node API and borrowed iterator.
    - **Decision:** our node reader on `laz =0.13.0`, with these guards: format 6
      only, single page, chunk offsets inside the file, decoded counts match.
    - **Consequences:** we now own a decoder; copc-rs stays as a dev/fixture
      dependency and cross-check; two laz versions in the tree.
    - **Revisit:** a copc-rs release with a public node API, or multi-page support.

## Streaming contract v1 (decisions recorded 2026-12-22)

The human decided questions 1–6 of the [decision guide](008a_decision_guide.md) on
2026-12-22. This section turns those answers, and the agent's proposals for the
remaining questions, into one contract. It becomes binding when the human accepts
008a, after the probe and the two ADR drafts. Until then it's the recorded
decisions plus proposals, labeled as such.

### C1. Plan node: `PointScanExec` (decided: option B)

- **What it is:** one custom `ExecutionPlan`, used by both formats. It has no
  children.
- **What it holds:**
  - the source description (path, registration stamp, format, schema);
  - one work item per partition: a node list for COPC, a record range for LAS;
  - the projection;
  - `ScanOptions`;
  - its plan metrics.
- **Properties:**
  - `Partitioning::UnknownPartitioning(n)`;
  - incremental emission;
  - bounded;
  - no ordering promised.
- **`execute(partition, ctx)`:** builds a
  `RecordBatchReceiverStream::builder(schema, channel_capacity)`, then
  `spawn_blocking`s that partition's decode. The closure is a
  `FnOnce() -> Result<()>`, and returns that partition's `Sender`. The decoder is
  created inside the blocking thread.
- **Projection:** applied to each batch before sending. Today `MemTable` does this
  for us.
- **`EXPLAIN`:** one line, e.g. `PointScanExec: format=copc, partitions=8,
  planned_nodes=3, planned_points=637`.
- **`partition_statistics`:** row count `Inexact(planned points)`. It's an upper
  bound, because the conservative prefilter and the residual filter may drop rows.
- **Prefilter:** inside a selected node, the reader may drop points outside the
  bounds using the same closed comparisons as the SQL (`>=`, `<=` on the scaled
  values). That keeps `candidate_rows` meaningful. It must never drop a matching
  point, and the residual `FilterExec` stays.

### C2. Statistics: plan metrics; `last_copc_scan()` retired (decided)

- **Where they live:** each partition registers counters and timers in the node's
  `ExecutionPlanMetricsSet`.
- **Counters:** `planned_nodes`, `planned_points`, `candidate_rows`,
  `requested_bytes`, `read_calls`, `batches`, `inflight_peak`.
- **Timers:** `decode_time`, `first_batch_time`.
- **Also recorded:** DataFusion's baseline `output_rows` and `elapsed_compute`.
- **How the runner reads them:** from `plan.metrics()` after the stream is fully
  consumed. `EXPLAIN ANALYZE` shows them.
- **What goes away:** `last_copc_scan()` and its `Mutex` are removed. The runner,
  `copc_query_evidence` and `probe_filter_pushdown` move to metrics.
- **Revalidation time:** recorded once per plan, as `revalidate_time` (see C5).

### C3. Partitions (decided: follow `target_partitions`)

- **COPC:**
  - `n = min(target_partitions, selected nodes)`, and at least 1, where
    `target_partitions` comes from `state.config().target_partitions()` (8 on this
    M2 by default);
  - selected nodes are sorted by file offset, then cut into `n` contiguous runs of
    about equal point count: cut when the running total reaches `k × total / n`;
  - zero selected nodes gives one partition that emits nothing.
- **LAS:** `n = min(target_partitions, ceil(points / batch_size))`, and at least 1.
  The record range is split into `n` near-equal contiguous slices.
- **Planning reads metadata only:** headers and the hierarchy, never point data.
- **Tests** set `target_partitions` explicitly, to 1, 2, 3 and 8.

### C4. Memory bound and pre-allocation checks (decided: options 4 and 3)

- **`ScanOptions`:** `channel_capacity` (default 2, at least 1) and `batch_size`
  (default and maximum 1,024).
- **Per-partition bound:** at most `channel_capacity + 2` batches are alive: queued,
  being built, and held by the consumer. That's
  `(capacity + 2) × batch_size × 25 bytes`, about 100 KiB by default.
- **Whole-scan bound:** that figure × `n`, plus the hierarchy.
- **No caps on rows or file size.** The 1 MiB source caps and the 10,000-row /
  1 MiB Arrow caps are removed in 008c, once both formats stream.
- **Check before allocate.** Before las or copc-rs reads anything:
  - we walk the EVLR headers ourselves (60 bytes each);
  - every stated length must fit inside the file;
  - the hierarchy EVLR must be at most **16 MiB**;
  - every node chunk (offset + byte size) must lie inside the file;
  - for LAS, `offset_to_point_data + points × 30` must fit inside the file.

  A violation is an error, raised without allocating the stated size. COPC checks
  land in 008b; LAS checks in 008c.

### C5. File changes and revalidation (proposal)

Trade-offs: [guide part 2, C5](008a_decision_guide_c5_c8.md#decision-c5-when-and-how-the-file-is-re-checked).

- **During planning,** `scan()` revalidates once: it re-reads the header and
  hierarchy, compares them with registration, and plans partitions from the
  fresh hierarchy. That cost stays in `physical_ns`.
- **During execution,** each partition checks the file stamp before opening and
  after its last batch. A mismatch is an `Execution` error, "local point source
  changed since registration", with no path in the message.
- **Re-executing** the same plan later is safe, because the stamps catch any change
  in between.

### C6. Errors (proposal)

Trade-offs: [guide part 2, C6](008a_decision_guide_c5_c8.md#decision-c6-what-an-error-means).

- **The query fails as a whole.** A partition error reaches the consumer through the
  stream, and `collect` returns it. Batches already delivered don't make the
  answer "partial": the query has no answer.
- **Panics:** `guarded` (catch-unwind) runs inside each blocking thread, so a panic
  in laz becomes an `Execution` error.
- **Error kinds:** unchanged. `NotImplemented` for unsupported features (multi-page,
  formats other than 6); `Execution` for corrupt or changed data.

### C7. Completeness (proposal)

Trade-offs: [guide part 2, C7](008a_decision_guide_c5_c8.md#decision-c7-how-we-know-nothing-was-lost).

- **Per node:** a partition that ends normally has decoded exactly each node's
  `point_count`.
- **Full scan:** planning checks that the hierarchy's point counts sum to the
  declared total and that full-scan partitions cover every node exactly once.
  Together these imply that a full scan returns every declared point.
- **Cancellation:** a failed send means the consumer has gone. The partition stops
  quietly, skips the completeness checks, and is not an error.

### C8. `LIMIT` (proposal)

Trade-offs: [guide part 2, C8](008a_decision_guide_c5_c8.md#decision-c8-limit). After checking DataFusion 56, the agent now recommends relying on cancellation plus a bounded-waste test instead of honouring pushed limits.

`with_fetch` and any `limit` passed to `scan()` are honoured. Each partition stops
after that many rows, and DataFusion's limit operator trims the total. With residual
filters above the scan, DataFusion may pass no limit at all; then early stopping
happens through cancellation (C7). Exactness is unaffected either way.

### C9. Exact means (restated)

- **Why sums stay exact:** every z is a multiple of 0.25 with |z| ≤ 1024. A partial
  sum over at most 10M values is at most 1.024 × 10¹⁰ in magnitude: below 2³⁶
  quarters, far under f64's 2⁵³ exact-integer limit.
- **Consequence:** every partition's sum and their total are exact in any order or
  grouping, so `AVG(z)` stays bit-identical to the oracle.

### C10. Oracle (decided: option c, plus count and exact sum; option a kept for v1/v2)

- **Row hash:** `h = sm(x.to_bits()); h = sm(h ^ y.to_bits()); h = sm(h ^
  z.to_bits()); h = sm(h ^ class as u64)`, where `sm(v)` is the SplitMix64
  finalizer applied to `v + 0x9E3779B97F4A7C15`.
- **Fingerprint:** the wrapping sum of `h` over all rows.
- **Three oracle numbers per case:** `count`, exact `sum_z`, `fingerprint`.
- **Oracle side:** streams the generator, never holding all rows.
- **Engine side:** the runner folds batches from `execute_stream` without
  collecting them. It runs untimed, after the measured repetitions, with constant
  memory.
- **Which checks run where:**
  - v1/v2: both the fingerprint and the full sorted multiset;
  - v3 COPC and the 10M LAS file: fingerprint, count and sum only.
- **Trusting the fingerprint:** a test on v2 shows equal multisets give equal
  fingerprints, and that one flipped bit, one dropped row and one duplicated row
  each change it.

### C11. Schema 3 (decided: option 3, full)

`observations.csv` columns, in order:

```text
schema_version, run_id, source, source_format, case, mode, target_partitions,
partitions, channel_capacity, batch_size, process, repetition, warmup,
status, rows, mean_z,
open_ns, register_ns, logical_ns, physical_ns, execute_ns, query_ns,
revalidate_ns, decode_sum_ns, decode_max_ns, first_batch_ns, arrow_bytes,
planned_nodes, planned_points, candidate_rows, requested_bytes, read_calls,
inflight_peak_batches,
footprint_open_bytes, footprint_physical_bytes, footprint_execute_bytes,
peak_rss_bytes, disk_read_open_bytes, disk_read_physical_bytes, disk_read_execute_bytes
```

- **Changed meaning:**
  - `physical_ns` is planning only;
  - `execute_ns` includes decoding;
  - `decode_ns` is replaced by `decode_sum_ns` (total work) and `decode_max_ns`
    (slowest partition);
  - `first_batch_ns` is the earliest first batch among the partitions, measured
    from their `execute`;
  - `arrow_bytes` and the counters are sums over partitions.
- **Empty for LAS:** `planned_nodes`.
- **New `partitions.csv`:** `schema_version, run_id, process, repetition, warmup,
  partition, nodes, planned_points, candidate_rows, batches, decode_ns,
  first_batch_ns`.
- **`processes.csv`:** column `multiset` becomes `row_check`, with values such as
  `multiset=ok;fingerprint=ok` or `fingerprint=ok`.
- **Old runs:** schema 1 and 2 runs are unchanged and are read by their
  `schema_version`.

### C12. Decision records (to draft during 008a)

- **ADR 0005:** our COPC node reader on `laz =0.13.0` and `PointScanExec`
  streaming partitions. It supersedes ADR 0003's "do not write a COPC parser,
  traversal or index" for reading (accepted in principle by the human on
  2026-12-21).
- **ADR 0004 amendment 2:** schema 3 as in C11.

## Sketches (proposals, not compiled)

```rust
#[derive(Debug)]
pub struct PointScanExec {
    source: Arc<SourceDescription>,   // path, registration stamp, format, schema
    work: Vec<PartitionWork>,         // COPC: Vec<NodeEntry>; LAS: Range<u64> of records
    projection: Option<Vec<usize>>,
    options: ScanOptions,             // channel_capacity (2), batch_size (1,024)
    properties: Arc<PlanProperties>,  // UnknownPartitioning(work.len()), incremental, bounded
    metrics: ExecutionPlanMetricsSet,
}

impl ExecutionPlan for PointScanExec {
    fn execute(&self, partition: usize, _ctx: Arc<TaskContext>)
        -> Result<SendableRecordBatchStream>
    {
        let work = self.work[partition].clone();         // plain data only
        let source = Arc::clone(&self.source);
        let counters = ScanMetrics::new(&self.metrics, partition);
        let mut builder = RecordBatchReceiverStream::builder(
            self.schema(), self.options.channel_capacity);
        let tx = builder.tx();                           // tokio Sender<Result<RecordBatch>>
        builder.spawn_blocking(move || guarded(|| work.decode_into(&source, &tx, &counters)));
        Ok(builder.build())
    }
    // also: name, properties, children (none), with_new_children, metrics,
    // with_fetch, partition_statistics, and DisplayAs for EXPLAIN
}
```

Pinned 2026-12-22 in DataFusion 56's `stream.rs`: `tx()` returns
`Sender<Result<RecordBatch>>`, and `spawn_blocking` takes `F: FnOnce() ->
Result<()> + Send + 'static`. Still to pin: whether `laz 0.13`'s
`LayeredPointRecordDecompressor::new` wants `R` or `&mut R`, and how
`set_fields_from` takes the VLR items.

## Feasibility probe

A read-only example, `examples/probe_node_decode.rs`:
1. Open fixture v2.
2. Take one node's entry from our hierarchy parse.
3. Decode its `point_count` points with `laz 0.13`.
4. Compare the multiset with copc-rs's points for that node's cube.

It needs the `laz =0.13.0` direct dependency, a one-line `Cargo.lock` change.
This is the probe's only build and dependency cost. It writes nothing under
`data/`. Approving 008a's execution approves this probe; nothing else is built.

## Subtasks (Phase 2 checklist)

| # | Change |
|---|---|
| 1 | Kickoff record: versions, disk, `target/` size, revision |
| 2 | Read the path above and pin the unknown signatures |
| 3 | Add `laz =0.13.0`; write and run the probe; record its result |
| 4 | Recheck "Streaming contract v1" against the probe and pinned APIs; revise proposals C5–C8 if needed |
| 5 | Draft ADR 0005 and ADR 0004 amendment 2 (status Proposed) |
| 6 | Refresh 008b–008d where the contract changes them |
| 7 | Retrospective; present for review |

## Acceptance criteria

| # | Criterion | Verification |
|---|---|---|
| 1 | Every open decision has a stated answer and reason | Review |
| 2 | Memory bound is a formula, not a hope | Review: capacity × batch, plus hierarchy cap |
| 3 | Error, cancel, limit and file-change behaviour each have a planned test | The contract names the test for each |
| 4 | Exactness argument covers 10M rows and partitions | Review of the arithmetic |
| 5 | Probe agrees with copc-rs on one node, or the blocker is recorded | Probe output in the retrospective |
| 6 | ADR 0005 states what it supersedes in ADR 0003 | Review |
| 7 | Schema 3 keeps old runs valid and readable | Review against ADR 0004's invariants |

## Out of scope

Implementing the streaming scan (008b/008c), fixtures v3 (008c), sweeps (008d),
multi-page hierarchies, and anything distributed.

## Assumptions

- **Decided (2026-12-20):** both formats, node partitions, own laz 0.13 reader,
  10M fixtures, memory bounds instead of file caps, and four lessons.
- **Decided (2026-12-21/22):** ADR 0005 supersedes part of ADR 0003; seeded
  fixture writer; C1 custom plan node; C2 plan metrics; C3 `target_partitions`;
  C4 capacity 2 (configurable) and check-before-allocate with a 16 MiB hierarchy
  cap; C10 fingerprint + count + sum, with multisets kept on v1/v2; C11 full
  schema 3.
- **Proposals:** C5–C9 and C12 details.
- **Unverified:** the probe's feasibility, and the exact DataFusion builder signatures.

**Label:** **Lesson 008a ready**: the contract, ADR 0005 and ADR 0004 amendment 2
are accepted by the human. It does not establish that the streaming scan works.
**Status / next action:** Draft, with the human's decisions recorded on 2026-12-22. Remaining
for 008a execution: the probe, pinning the laz API, and the ADR 0005 and ADR 0004
amendment 2 drafts. The human decides whether to attempt or delegate.

## Lesson 008a retrospective (Phase 3 — review)

**Not started.**
