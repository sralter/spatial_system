# Lesson 008a — Streaming contract, ADR 0005 and measurement schema 3

Created: 2026-12-20T18:26:02Z
Last updated: 2026-12-21T16:27:15Z

> **Sprint:** 008 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — assignment (draft, awaiting review) · **Handoff:** “Lesson 008a ready”

**Requires:** Sprint 007 accepted and merged (met, `35c8068`).
**Blocks:** 008b–008d (hard gate).
**Parent record:** [Bundle overview](README.md); [checkpoint report §10](../../reports/local_engine_checkpoint.md#10-next-bounded-direction-proposal).
**Reference:** [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md), [ADR 0004](../../decisions/0004-engine-measurement-dataset.md), [007a contract](../007_engine_checkpoint/007a_measurement_contract.md), [dependencies](../../../.rules/dependencies.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/008-streaming-copc-decode` → `main`.
**Ownership:** Human by default; not yet assigned or delegated.
**Decision guide:** [008a_decision_guide.md](008a_decision_guide.md) explains the background and trade-offs for questions 1–12.

## Objective

Write the contract that 008b–008d implement: where decoding runs, how a scan is
split into partitions, what bounds memory, how errors, cancellation, `LIMIT` and
file changes behave, and how the measurement dataset changes. Record the two
consequential choices as decisions.

**Done when:**
1. A "Streaming contract v1" section in this file settles every open decision
   in the [bundle table](README.md#open-decisions-carried-into-008a).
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

## Sketches (proposals, not compiled)

```rust
// One partition's description: built during planning, decodes nothing.
struct CopcPartition {
    path: PathBuf,
    nodes: Vec<NodeEntry>,          // offset, byte_size, point_count
    bounds: Option<Bounds>,         // for stats only; residual filter stays exact
    schema: SchemaRef,
    shared: Arc<ScanProgress>,      // stamp, accumulated stats
}

impl PartitionStream for CopcPartition {
    fn schema(&self) -> &SchemaRef { &self.schema }
    fn execute(&self, _ctx: Arc<TaskContext>) -> SendableRecordBatchStream {
        let mut builder = RecordBatchReceiverStream::builder(self.schema.clone(), CAPACITY);
        let sender = builder.tx();
        let work = self.clone_for_thread();
        builder.spawn_blocking(move || work.decode_into(sender)); // guarded inside
        builder.build()
    }
}
```

Unknowns to pin when reading the source: the exact signature of `builder.tx()`
and `spawn_blocking`'s closure return type in DataFusion 56; whether `laz 0.13`'s
`LayeredPointRecordDecompressor::new` wants `R` or `&mut R`; and how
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
| 4 | Write "Streaming contract v1" here, answering questions 1–12 |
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
- **Proposals:** everything in "questions the contract must answer".
- **Unverified:** the probe's feasibility, and the exact DataFusion builder signatures.

**Label:** **Lesson 008a ready**: the contract, ADR 0005 and ADR 0004 amendment 2
are accepted by the human. It does not establish that the streaming scan works.
**Status / next action:** Draft. The human reviews it and decides whether to
attempt or delegate.

## Lesson 008a retrospective (Phase 3 — review)

**Not started.**
