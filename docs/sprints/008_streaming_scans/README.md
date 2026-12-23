# Sprint 008 — Streaming, partitioned point scans

Created: 2026-12-20T18:26:02Z
Last updated: 2026-12-23T18:39:29Z

> **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 1 — drafts written 2026-12-20, awaiting human review · **Status:** Not started; nothing assigned
> **Working branch:** `feature/008-streaming-copc-decode`, from `main` at `35c8068` (Sprint 007 merged) · **Merge target:** `main`

The branch name predates the scope decision below, which added LAS. It is kept
because it already exists on the remote; the bundle name reflects the actual scope.

## North star

Decode point data while a query executes, as a bounded stream split into
partitions, so memory stays flat as files grow. The engine can then read files
far beyond today's 1 MiB cap and has the partition shape that edge and
distributed execution will need.

Design references:
- [checkpoint report §10](../../reports/local_engine_checkpoint.md#10-next-bounded-direction-proposal), which proposed this direction;
- [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md), which this sprint partly supersedes;
- [ADR 0004](../../decisions/0004-engine-measurement-dataset.md), whose phase boundaries this sprint changes;
- the [backlog](../backlog.md) rows "Sprint 008 streaming COPC decode" and "Engine compatibility and execution readiness";
- [co-authoring](../../../.rules/coauthoring_protocol.mdc), [task documents](../../../.rules/task_documents.mdc), [dependencies](../../../.rules/dependencies.mdc).

Affected code: [source.rs](../../../rust/spatial-core/src/source.rs),
[copc.rs](../../../rust/spatial-core/src/copc.rs),
[reader.rs](../../../rust/spatial-core/src/reader.rs), the measurement runner
[engine_measurements.rs](../../../rust/spatial-core/examples/engine_measurements.rs)
and the examples that read `last_copc_scan()`.

## Why this workstream exists

Sprint 007 measured the engine. Its report found one root cause behind three
limits: decoding happens inside `TableProvider::scan`, during physical planning.

| Limit today | Where | Consequence |
|---|---|---|
| Planning decodes | `LocalPointTable::scan` calls `load_batches` / `load_copc_batches` | Planning twice decodes twice; EXPLAIN pays for a full decode |
| Eager memory | Results go into a one-partition `MemTable` | Memory grows with the matched data |
| Caps | 1 MiB source (`reader.rs`, `copc.rs`); 10,000 rows and 1 MiB of Arrow per scan (`source.rs`) | No real-size file can be read |
| One partition | `MemTable::try_new(.., vec![batches])` | No parallel decode; nothing for a future coordinator to hand out |

**Inspected baseline (2026-12-20, `35c8068`):**
- **copc-rs 0.5.0** decodes only through `CopcReader::points(..)`, which returns
  one iterator over every selected node. Its per-node pieces
  (`load_octree_for_query`, `CopcDecompressor`) are private, and the iterator
  borrows the reader (`PointIter<'a, R>` holds `&'a mut R`), so it can't simply be
  moved into an async stream.
- **copc-rs's decompressor** is 53 lines over `laz`'s
  `LayeredPointRecordDecompressor`: seek to a node's chunk, reset, decode
  `point_count` records. **laz 0.13.0** is already in `Cargo.lock` and the Cargo
  cache through `las 0.11.2`. We already parse the hierarchy entries ourselves in
  `copc::inspect_read`.
- **DataFusion 56.0.0** provides `PartitionStream` and `StreamingTableExec`
  (`datafusion-physical-plan/src/streaming.rs`), and
  `RecordBatchReceiverStream::builder(schema, capacity)` with `spawn_blocking`
  (`stream.rs`). The builder runs synchronous code on a blocking thread and feeds
  batches through a channel of fixed capacity. That's the in-flight memory bound.
- **The LAS reader** handles uncompressed LAS 1.4 format 6 (30-byte records, no
  EVLRs), so its records are contiguous and fixed-size: a partition is a range of
  record indices.
- **Exact answers** still hold at 10M points. Every z is a multiple of 0.25 with
  |z| ≤ 1024, so any partial sum of 10M values is below 2³⁶ quarters, far under
  f64's 2⁵³. The 007a argument extends, but 008a must restate it, because
  partitions now add partial sums in a different order.
- **Disk:** 124 GiB free, `target/` clean, `data/` 460 KiB.

No dates or durations are promised.

## Decisions made by the human (2026-12-20)

| Question | Decision |
|---|---|
| Formats | **COPC and LAS** both stream in this sprint |
| Partitions | **Octree-node partitions now** for COPC; record ranges for LAS |
| Node decoding | **Our own node reader on `laz =0.13.0`** as a direct dependency (already locked and cached; no download). copc-rs stays for writing fixtures and as an independent cross-check. Needs ADR 0005 |
| Fixture size | **10M points**: COPC fixture v3 (~75 MB) and a LAS fixture of **the same rows** (~300 MB), both under the Git-ignored `data/` |
| Limits | **Bound memory, not file size**: no source-file cap; a fixed number of in-flight batches per partition, plus a cap on hierarchy size |
| Lessons | **Four lessons**, as below |
| ADR 0003 | **Accepted 2026-12-21:** ADR 0005 will supersede ADR 0003's "do not write a COPC parser" rule for reading |
| Fixture randomness | **Accepted 2026-12-21:** the COPC writer is seeded (`fastrand::seed`), with a repeatability test. Fixtures stay out of Git (GitHub warns above 50 MB, rejects above 100 MB); real data stays after 008. See the [decision guide, Part 0](008a_decision_guide.md#part-0-your-fixture-questions) |

## Context primer and how to attempt the lessons

New ideas in this sprint, all explained in 008a's reading path:
- the difference between *building a plan* and *running it*;
- Rust `Stream`s (an async iterator) versus `Iterator`s;
- why synchronous decoding belongs on a blocking thread, not a runtime worker;
- bounded channels and **backpressure**: a full channel makes the decoder wait;
- cancellation by dropping a stream;
- partitions, and why the order of rows across them is not defined;
- reading a binary format by seeking to byte offsets.

Human implementation is the default. Before starting a lesson, read its context
walkthrough, work its example by hand, inspect the named APIs, and find its single
stopping point. Hints and staged routes are there if needed. You can ask for a
hint or a review without delegating. An explicit request can delegate one lesson,
with the required teaching walkthrough.

## Sequencing

**Entry gate:** Sprint 007 accepted and merged (**met 2026-12-20**, `35c8068`).

Work in order **008a → 008b → 008c → 008d**. Each lesson's human acceptance gates
the next.

| Lesson | Hard dependency | Why this order |
|---|---|---|
| 008a | Sprint 007 | Every later lesson implements its contract and ADRs |
| 008b | 008a | COPC is the harder half (our own decoder, node partitions) and is fully testable on fixtures v1/v2 |
| 008c | 008b | LAS reuses 008b's streaming machinery; the caps can only go once both formats stream; the 10M fixtures need the caps gone |
| 008d | 008c | Measures the finished engine on all three sizes and both formats |

## Lesson index

| ID | Topic | Tier | Status |
|---|---|---|---|
| 008a | [Streaming contract, ADR 0005 and schema 3](008a_streaming_contract.md) · [decision guide](008a_decision_guide.md) · [guide part 2 (C5–C8)](008a_decision_guide_c5_c8.md) | A | Decisions 1–6 recorded 2026-12-22; C5–C8 guide drafted 2026-12-23, awaiting decisions; delegated to the agent 2026-12-23 |
| 008b | [COPC node reader and partitioned stream](008b_copc_partitioned_stream.md) | A | Draft |
| 008c | [LAS stream, lifted caps and 10M fixtures](008c_las_stream_and_large_fixtures.md) | B | Draft |
| 008d | [Measured streaming checkpoint](008d_streaming_checkpoint_report.md) | B | Draft |

008a and 008b are Tier A: 008a sets a contract across several boundaries (provider,
decoder, measurements), and 008b replaces a reader and the execution path at once.

## Decisions recorded for 008a (2026-12-22)

The human answered all six on 2026-12-22, after reading the
[decision guide](008a_decision_guide.md). They are written up as
[Streaming contract v1](008a_streaming_contract.md#streaming-contract-v1-decisions-recorded-2026-12-22).
The table below is the original proposal list, kept for history; the decision
column is current.
The [008a decision guide](008a_decision_guide.md) teaches the background and
trade-offs for each, and updates two recommendations: the plan node, now a custom
`ExecutionPlan`, and the hierarchy cap, now "check stated sizes before allocating".

| Decision | Original draft recommendation → **decision (2026-12-22)** |
|---|---|
| Plan node | `StreamingTableExec` → **custom `ExecutionPlan`, `PointScanExec`** |
| Scan statistics | Keep `last_copc_scan()` → **plan metrics; `last_copc_scan()` retired** |
| Partition count | **`target_partitions`** (8 here), balanced contiguous groups |
| In-flight bound | **2 batches, configurable**; batch size 1,024 |
| Hierarchy cap | **Check every stated size before allocating; inside the file and ≤ 16 MiB** |
| 10M oracle | **Count + exact sum + fingerprint for v3; full multisets kept for v1/v2, which run both** |
| Measurement | **Full schema 3, including `partitions.csv`** |

## Resource and verification envelope

Drafting authorizes documents only: no build, dependency change, fixture or run.

At 008a kickoff, record versions, free disk and `target/` size. Envelope:
- 6 GiB target growth, 2 GiB Cargo cache growth, `--jobs 2`, `--offline --locked`;
- stop below 3 GiB free disk;
- a release build (~1.1 GiB) is expected in 008d;
- the 10M fixtures add about 375 MB under `data/`;
- adding `laz =0.13.0` changes one dependency line in `Cargo.lock` and should
  need no download. If anything uncached is needed, stop for a cost decision.

The 10M fixtures are written by examples, **never by the test suite**. Tests use
fixtures v1/v2 and small in-memory files, with low limits that exercise the same
code paths. Clean build artifacts at the end of the sprint.

Routine check after an implementation lesson is assigned (it compiles and writes
build artifacts; don't run it during planning):

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --examples --locked --offline --jobs 2
```

## Exclusions and ownership

Out of scope:
- distributed execution, Spark, orchestrators, a coordinator, plan serialization;
- edge or hybrid modes;
- an SQL client, server, query API or Docker database;
- real (non-synthetic) data and downloads;
- multi-page COPC hierarchies (still rejected; the backlog item is unchanged);
- LAS classification-12 and flag columns;
- LAZ-compressed plain LAS and other point formats;
- concurrency studies and the day-long performance study;
- spilling to disk.

The node reader makes multi-page support *easier* later, and partitions make
distribution *possible* later. Neither is delivered here.

## Handoff labels

- **Lesson 008a ready:** the contract, ADR 0005 and ADR 0004 amendment 2 are
  accepted, with every open decision above settled.
- **Lesson 008b ready:** COPC scans decode only during execution, across several
  partitions, with exact answers on v1/v2 and the contract's failure cases tested.
- **Lesson 008c ready:** LAS streams the same way, the caps are gone, and the two
  10M fixtures exist with their oracle answers.
- **Lesson 008d ready:** a measured report with before/after evidence and its
  limits, plus Sprint 008 acceptance.

Each label needs its evidence and the human's explicit acceptance. All are
currently ungranted.

## Next review action

**2026-12-22:** the human decided all six questions; they are recorded as
Streaming contract v1 in 008a, and 008b–008d were refreshed. The human
restated the production goal: real COPC and current LAS formats (colour, more
point formats, multi-page). That remains in the backlog, after 008. Next, the
human decides whether to attempt or delegate 008a.

**2026-12-21:** the human accepted the drafts' findings and the ADR 0005
supersession, required a seeded fixture generator, and asked for the
[decision guide](008a_decision_guide.md). Next, the human answers the six decisions.

**2026-12-20:** the human reviews these drafts, starting with 008a, settles the
open decisions above, and decides whether to attempt or delegate 008a. Nothing is
assigned yet.
