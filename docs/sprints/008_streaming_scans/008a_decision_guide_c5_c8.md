# Lesson 008a decision guide, part 2 — file changes, errors, completeness and `LIMIT`

Created: 2026-12-23T18:39:29Z
Last updated: 2026-12-23T18:39:29Z

**What this is:** a teaching companion for sections C5–C8 of
[Streaming contract v1](008a_streaming_contract.md#streaming-contract-v1-decisions-recorded-2026-12-22).
The human asked for it on 2026-12-23 so they could see why the agent proposed what it
did, and decide. Like [part 1](008a_decision_guide.md), it explains; it doesn't
decide. Every "recommendation" is the agent's proposal.

**Grounding:** inspected on 2026-12-23 at `bac63cf` plus the uncommitted Sprint 008
edits. Sources:
- `rust/spatial-core/src/source.rs` and `src/copc.rs` (today's behaviour);
- DataFusion 56.0.0 and object_store, read in the local Cargo cache:
  - `datafusion-physical-plan` `stream.rs`: the receiver-stream builder;
  - `execution_plan.rs`: `LimitBehavior`, `with_fetch`;
  - `datafusion-optimizer` `push_down_limit.rs`.

Statements about PostgreSQL and Spark come from general knowledge and weren't
rechecked online; they're marked *(unverified)*. Nothing was built or run.

**How to use it:** read the [background](#background-what-streaming-changes) once.
Each decision then stands alone. The [summary](#summary-and-how-to-answer) lists
every choice in one table.

---

## Background: what streaming changes

Today `scan()` does everything while DataFusion is still **planning**:
1. check the file's stamp;
2. re-read the header (and, for COPC, the hierarchy) and compare it with what was
   seen at registration;
3. decode every candidate point into memory;
4. check the stamp again;
5. hand DataFusion a `MemTable`.

So by the time the query **executes**, every check has already passed or failed. A
failure means no batch ever left the scan. The answer is all-or-nothing by
construction.

With `PointScanExec`, steps 3–4 move into execution and split across `n`
partitions, each on its own blocking thread. Four things that used to be free
become questions:

| Question | Why it's new |
|---|---|
| C5. When is the file re-checked? | Planning and decoding are now separate, possibly far apart in time. A plan can even be executed twice. |
| C6. What does an error mean? | Some batches may already have reached the consumer before a partition fails. |
| C7. How do we know nothing was lost? | No single piece of code sees all the rows any more. |
| C8. What about `LIMIT`? | A consumer can stop early, and the scan must notice and stop too. |

Three facts about DataFusion 56, checked in source, shape every answer.

1. **Dropping the stream is cancellation.** When the consumer stops reading, for
   example after an error elsewhere or a satisfied `LIMIT`, it drops the stream.
   - The channel closes, so the producer's next `tx.blocking_send(..)` returns an
     error.
   - A running blocking thread is **not** killed; Rust can't stop a thread from
     outside. It has to notice the failed send and return.

   The builder's own doc comment says so (`stream.rs`, `spawn_blocking`).
2. **A panic in a blocking task is re-raised in the consumer.** The builder joins
   its tasks. If one panicked, it calls `std::panic::resume_unwind` on the
   consumer's thread (`stream.rs`, `build`). An uncaught panic in laz would
   therefore not become a query error. It would unwind through whoever is
   reading the query: the runner, a test, or later a server.
3. **`LIMIT` doesn't cross a filter.**
   - The logical limit push-down moves a limit into a `TableScan` only through
     projections, unions, sorts, joins and aliases, never through a `Filter`.
   - Physically, `FilterExec` keeps the default `LimitBehavior::Stops`.

   Our pushed filters are `Inexact`, so a residual `FilterExec` always sits above
   the scan. Any query with a `WHERE` clause therefore never passes a limit to our
   scan. Only queries without one do, such as `SELECT * FROM points LIMIT 10`.

---

## Decision C5. When and how the file is re-checked

### Background

**What a stamp is today.** `SourceStamp` holds the file's **size** and
**modification time** (`mtime`). Registration records it. Each scan compares the
current stamp with it before opening the file, after opening, and after the last
batch. On top of that, the scan re-reads the header and compares the coordinate
metadata (and, for COPC, the root cube). A stamp is a cheap *proxy* for "same
bytes", not proof. The code says so: "the stored path is not a verified content
identity".

**Why we bother.** A LAZ chunk decoded from changed bytes doesn't always fail.
It can decode into plausible but wrong points. And the partition plan (which nodes
go where) is computed from the hierarchy. If the file changes after planning,
offsets in the plan could point into the wrong bytes.

**What streaming adds:**
- **Time between planning and execution.** A plan can be created, held, then
  executed later, possibly more than once.
- **`n` readers.** Each partition opens the file itself.
- **Long decodes.** At about 2 µs per point, one partition of a 10M-point scan
  over 8 partitions decodes for roughly 2.5 s. That's a real window for a writer
  to touch the file.

### The options

**When the header and hierarchy are re-read:**
- **A. Once, at planning (the proposal).**
  - `scan()` re-reads them, compares them with registration, and builds the
    partition plan from the fresh copy.
  - Execution only compares stamps.
  - Cost: one header and hierarchy read per query, counted in `physical_ns`.
- **B. In every partition at execution.**
  - Each partition re-reads and compares.
  - This catches a change between planning and execution more strongly.
  - Cost: `n` hierarchy reads (8 by default). The plan was already cut from the
    old hierarchy, so a mismatch can only become an error anyway, which the
    stamp already gives.
- **C. Never after registration.** Trust the stamp alone. That's the cheapest,
  but planning would cut partitions from a hierarchy read at registration, which
  may be hours old.

**When stamps are compared during execution:**
- **1. Before opening and after the last batch, per partition (the proposal).**
  - A change during decoding is caught at the end of that partition, and the
    query fails (see C6).
  - Cost: two `stat` calls per partition, microseconds.
- **2. Also every k batches.**
  - Catches a change sooner, so less wasted work. It is no more correct: option 1
    already fails the query.
- **3. Only at planning.** That leaves a decode-time change undetected, which is
  the case streaming makes likelier. Not recommended.

**What the stamp contains:**
- **i. Size and `mtime` (today).**
  - Misses a rewrite that keeps the same size and restores `mtime`. Tools can
    do that on purpose: `touch -r`, `cp -p`, `rsync -t`.
  - On some file systems, `mtime` granularity can also miss two writes in quick
    succession.
- **ii. Add `ctime` and the inode number (Unix only).**
  - `ctime` ("status change time") is updated by the kernel on any write, rename
    or permission change. Unlike `mtime`, a user program can't set it back.
  - The inode number changes when a file is replaced by rename, the usual
    "write a temp file, then move it into place" pattern.
  - Cost: a few lines using `std::os::unix::fs::MetadataExt`, behind
    `#[cfg(unix)]`. Other platforms fall back to i.
  - False positive: `chmod` changes `ctime` and fails the next query. The fix
    is simply to register again.
- **iii. A content hash.** That would prove "same bytes", but it means reading
  the whole file on every query: about 75 MB for v3 COPC and 300 MB for the LAS
  file. It defeats the point of selective reading. Not recommended.

**Holding the file open instead.** On Unix, a file opened at planning keeps
reading the *old* bytes even if a new file is renamed over its path. Cons:
- it doesn't help with in-place writes;
- it ties a plan to an open file descriptor, which can't be sent to another
  machine, and the distributed goal needs plans that can be;
- partitions would share one handle and have to coordinate seeks.

Not recommended.

### How others do it

- **DataFusion's file scans:** each file is described by an `ObjectMeta` with
  `size` and `last_modified`, and optionally an `e_tag` and `version` (checked in
  object_store). That's the same kind of stamp, plus a content tag when the
  store supplies one.
- **Spark** *(unverified)*: caches file listings, and fails a query when files
  changed underneath it, with advice to `REFRESH TABLE`. That's the same "detect
  and fail, then re-register" contract.
- **PostgreSQL** *(unverified)*: owns its files, so it doesn't face this. It's
  the main difference between a database and an engine over external files.

### Recommendation

**A + 1 + ii:**
- re-read the header and hierarchy once at planning;
- compare stamps per partition before opening and after the last batch;
- add `ctime` and the inode number to the stamp on Unix.

The contract still says, as today, that a stamp is not a content identity.

**What would change it:**
- If real-data work brings object storage, the stamp becomes `ObjectMeta`, with
  `e_tag` where available.
- If measured decodes run for many seconds and users edit files mid-query, add
  option 2.

**Tests:**
- change the file between `create_physical_plan` and `execute`, and expect an
  error;
- re-execute the same plan after a change, and expect an error;
- a "same size, restored `mtime`" rewrite fails only with ii.

---

## Decision C6. What an error means

### Background

**How an error travels.** A partition's blocking closure returns
`Result<()>`. If it returns `Err`, the builder delivers that error through the
same stream as the batches. The consumer sees the error after any batches already
queued.

**How a multi-partition query ends.** DataFusion's `collect` merges the
partitions and returns the first error. That drops the merged stream, which drops
every partition's stream. Every other partition then fails its next send and
stops. Each wastes at most the batch it's building: about 1,024 points, or about
2 ms of decode.

**"Partial" depends on the consumer:**
- `collect` returns `Err` and no batches. All-or-nothing, as today.
- A **streaming** consumer (`execute_stream`, the runner's oracle fold, a future
  server or terminal client) may already have *seen* some rows when the error
  arrives. Those rows can't be recalled.

### The options

**What an error means:**
- **A. The query fails as a whole (the proposal).**
  - Any partition error fails the query.
  - Rows seen before the error are not an answer. The contract says consumers
    must discard them.
  - This is the standard SQL meaning. DataFusion's `collect` already does it.
- **B. Skip bad nodes and continue.**
  - Return what decoded, plus a warning or a "partial" flag.
  - Some point-cloud tools do this for damaged files.
  - It breaks the project's exactness guarantee: `AVG(z)` over a silently
    smaller set is wrong, and no oracle could check it. Not recommended for SQL
    results. A separate "repair or inspect" tool could do it later.
- **C. Retry a failed partition.**
  - Useful when failures are transient (a network read, a lost worker), which is
    why distributed engines do it. Spark retries a failed task a few times by
    default *(unverified)*.
  - A local file read that fails is almost never transient: corruption fails
    again.
  - Retrying also interacts with streaming, because a retried partition would
    resend rows the consumer already has.
  - Defer to the distributed sprint, where it belongs.

**How panics are handled:**
- **1. `guarded` inside each blocking thread (the proposal).**
  - The closure runs under `catch_unwind`. A panic becomes an `Execution` error
    ("reader panicked and was discarded"), and the reader is dropped, never
    reused.
  - We need it because of fact 2 above: without it, DataFusion re-raises the
    panic in the consumer.
  - Even with our own reader, laz is third-party code. It may still panic on
    malformed input, and copc-rs did so through its `.unwrap()`.
- **2. Let panics propagate.** Simpler, but a corrupt file would crash a test or
  server instead of failing one query. Not recommended.
- **3. Make the project abort on panic.** Changes every crate's behaviour.
  Not recommended.

**Error kinds** (unchanged from today):
- **`NotImplemented`:** a valid file using something we don't support yet: a
  multi-page hierarchy, or a point format other than 6.
- **`Execution`:** corrupt data, a changed file, a failed check (C5, C7), a
  panic.
- **`External`:** I/O errors from the operating system.

Messages never include the file path, so query errors stay safe to log or show
remotely (security rule).

### How others do it

- **PostgreSQL** *(unverified)*: an error aborts the statement. A client reading
  through a cursor may already have fetched rows, and must treat them as invalid.
  That's option A.
- **DataFusion's own file scans:** fail the query on a read or decode error,
  also A.
- **Spark** *(unverified)*: retries tasks, option C. It can do so safely only
  because each task's output is staged and not shown until the stage succeeds.

### Recommendation

**A + 1, error kinds unchanged.** The contract also states the consumer rule
explicitly: on error, discard everything seen. The runner already treats an
errored repetition as `status=error` and records no rows or mean; schema 3 keeps
that.

**What would change it:**
- Distributed execution brings C, with staged output so retries can't duplicate
  rows.
- A data-quality use case could bring B, in a separate inspection tool, never in
  SQL results.

**Tests:**
- a corrupt chunk in one partition fails the query, and the other partitions
  stop;
- a forced panic inside the decoder becomes an `Execution` error, not a test
  crash;
- no error message contains the path.

---

## Decision C7. How we know nothing was lost

### Background

**What today's code checks, at the end of `copc::scan`:**
1. **Planned decodes exhausted.** The iterator's remaining count is zero. This
   catches "stopped early".
2. **Full scan is complete.** On a full (unbounded) scan, the rows decoded equal
   the header's declared count. This catches "the plan missed some nodes".

Both work because one function sees every row. With `n` partitions, nothing does.
Check 2 can no longer be one runtime comparison.

**Failures worth catching:**
- a chunk that decodes fewer points than the hierarchy says it holds;
- a bug in our loop that stops a node early;
- a partition plan that skips or duplicates a node, or a LAS slice that leaves a
  gap or overlaps.

The streamed oracle (C10) catches these too, but only in the measurement runner
against our own fixtures. These checks run on every query, including over real
files that have no oracle.

### The options

**Check 1, made per node:**
- **A. Per node at runtime (the proposal).**
  - After decoding a node, the partition checks that it got exactly that node's
    `point_count` from the hierarchy. For LAS, a slice must decode exactly its
    length.
  - Cost: one comparison per node.
- **B. Per partition only.** Compare the partition's total with its planned
  total. Equally cheap, but a short node plus a duplicated one could cancel out.
  A is just as easy and more precise.

**Check 2, completeness of a full scan:**
- **i. At planning, by construction (the proposal).**
  - The hierarchy's counts already must sum to the declared total, which
    `inspect` checks today.
  - Planning additionally checks that a full scan's partitions together cover
    every node exactly once. For LAS, the slices must exactly tile
    `0..declared`.
  - With check A on every node, these together imply "a full scan returned every
    declared point".
- **ii. At runtime, with a shared counter.**
  - The partitions add to a shared total. The last one to finish compares it
    with the declared count.
  - Cons:
    - It needs cross-partition coordination, the kind of shared state we just
      removed with `last_copc_scan()`.
    - It depends on every partition of the plan being executed in this
      process. That's false once partitions run on different machines, and false
      if a caller runs only some partitions.
- **iii. Both.** Belt and braces, at the cost of ii.

**When the checks are skipped.** A partition can end early without anything
being wrong, in two ways:
- **Cancellation:** a send fails because the consumer has gone. This is
  unambiguous: the channel tells us.
- **`LIMIT` reached** inside the scan, if C8 pushes limits down.

In both cases the partition returns `Ok(())` quietly and skips the completeness
checks. It's not an error, because nobody is waiting for the rest. The risk is a
bug that wrongly believes it was cancelled and so hides a truncation. To prevent
it:
- only the failed send and the limit counter may end a partition early;
- tests cover each path.

### Recommendation

**A + i, with the two quiet early exits above.** They keep both of today's
guarantees, and need no shared state. They also stay true when partitions run in
different processes, which matters for the distributed goal.

**What would change it:** ii if planning ever stopped being able to see the whole
node list. With a multi-page hierarchy we might load pages lazily during
execution. That's a revisit trigger for multi-page support.

**Tests:**
- a fixture node whose chunk decodes short fails the query;
- the partition plans at 1, 2, 3 and 8 partitions cover every node exactly once;
- `LIMIT` and a dropped stream end quietly with no error;
- the v2 oracle still matches.

---

## Decision C8. `LIMIT`

### Background

**When DataFusion passes a limit to the scan.** Per fact 3, only when no filter
sits above it:
- through `TableProvider::scan(.., limit)` at logical planning;
- through `ExecutionPlan::with_fetch` at physical optimization.

In this project that means queries **without** `WHERE`, such as a quick preview
(`SELECT * FROM points LIMIT 10`). None of the measured workloads qualify: they
all filter or aggregate. Today `scan()` ignores the `limit` argument (`_limit`),
which is allowed. DataFusion's limit operator above the scan enforces it.

**What happens without a pushed limit, once we stream:**
1. The limit operator receives 10 rows and stops reading.
2. DataFusion drops the stream.
3. Each partition fails its next send and returns.

How much extra work? Each partition can be at most `channel_capacity + 1`
batches ahead: 2 queued and 1 being built. With 8 partitions that's up to 24
batches, about 25,000 points, or about 50 ms of decode across threads. The
bounded channel from Decision 3 already caps the waste. That's not true of
today's `MemTable` path, which decodes everything first.

**A subtlety either way.** Without `ORDER BY`, *which* rows `LIMIT 10` returns is
unspecified, in SQL generally and in DataFusion. With 8 partitions racing, it
really will differ between runs. Tests must check the row count, never which
rows.

### The options

- **A. Honour pushed limits (the earlier proposal).**
  - Accept `limit` in `scan()`, implement `with_fetch` and `fetch` on
    `PointScanExec`, and stop each partition after that many rows.
  - `partition_statistics` reports `min(planned, limit)`.
  - Benefit: saves at most about two batches per partition over B, a few
    milliseconds.
  - Cost:
    - another early-exit path through C7;
    - two more `ExecutionPlan` methods;
    - tests for both entry points.
- **B. Rely on the limit operator and cancellation.**
  - Keep ignoring the pushed limit. Correctness comes from the operator above,
    and early stopping from the failed send that C7 already handles.
  - Benefit: one fewer code path. `EXPLAIN` stays honest, because the scan never
    claims a fetch it doesn't apply.
  - Cost: the few milliseconds above.
- **C. B now, plus a test that proves the waste is bounded.**
  - Run `LIMIT 10` on the 10M LAS file. Check that `batches` in the plan metrics
    is at most `n × (channel_capacity + 2)`, and that the query returns in far
    less time than a full scan.

**How others do it:** DataFusion's Parquet and CSV scans accept a fetch and stop
early (option A). They're often read over object storage, where every avoided
request costs real time and money. PostgreSQL *(unverified)* pulls rows one at a
time on demand, so a limit stops the scan with almost no read-ahead: the
"cancellation" approach with a buffer of one.

### Recommendation

**Changed after checking the source: C, rather than A.** The earlier proposal
assumed a pushed limit would often save real work. In fact:
- the limit never reaches the scan when there's a `WHERE` clause;
- the bounded channel already caps the waste at a few milliseconds.

So A adds a code path, and another way for C7's checks to be skipped, for almost
no gain. C gets the same behaviour with evidence.

**What would change it:** distributed execution. When a partition runs on another
machine, cancellation has to travel over the network, and the remote worker keeps
decoding meanwhile. A limit sent with the work then saves real time. That's the
revisit trigger, recorded with the distributed backlog row.

---

## Summary and how to answer

| Decision | Options | Agent's recommendation |
|---|---|---|
| C5 when re-read | A planning once · B every partition · C never | **A** |
| C5 when stamps compared | 1 before and after per partition · 2 also every k batches · 3 planning only | **1** |
| C5 stamp contents | i size + `mtime` · ii add `ctime` + inode (Unix) · iii content hash | **ii** |
| C6 meaning of an error | A whole query fails · B skip bad nodes · C retry | **A** |
| C6 panics | 1 `guarded` in each thread · 2 propagate · 3 abort | **1** |
| C7 per-node check | A per node · B per partition | **A** |
| C7 full-scan completeness | i at planning · ii shared runtime counter · iii both | **i** |
| C8 `LIMIT` | A honour pushed limits · B cancellation only · C B plus a bounded-waste test | **C** (changed from A) |

Answer in any form, for example "C5 A/1/ii, C6 as recommended, C7 as recommended,
C8 A". Then the agent:
1. records the answers in the contract and marks C5–C8 decided;
2. updates 008b and 008c, adding the stamp change and the `LIMIT` test;
3. continues the delegated 008a work: the probe, pinning the laz API, and drafting
   ADR 0005 and ADR 0004 amendment 2.
