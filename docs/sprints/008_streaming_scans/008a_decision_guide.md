# Lesson 008a decision guide — background and trade-offs

Created: 2026-12-21T16:27:15Z
Last updated: 2026-12-23T18:39:29Z

**What this is:** a teaching companion for reviewing
[Lesson 008a](008a_streaming_contract.md). The human asked for one on 2026-12-21
so they could make the six open decisions with the background in hand. It explains;
it doesn't decide. Every "recommendation" below is the agent's proposal.

**Grounding:** inspected on 2026-12-21 at `35c8068` plus the uncommitted Sprint 008
drafts. Sources:
- DataFusion 56.0.0, copc-rs 0.5.0, las 0.11.2, laz 0.13.0 and fastrand 2.5.0, read
  in the local Cargo cache;
- the Sprint 007 measurements;
- this machine: Apple M2, 8 cores (4 performance + 4 efficiency), 24 GiB RAM.

Nothing was built or run to write it.

**Decided 2026-12-22:** the human chose 0 as recommended, 1B, 2 option 3, 3 option
4, 4 option 3, 5 option (c) with count and sum (option (a) kept for v1/v2), and 6
option 3 (full). See [Streaming contract v1](008a_streaming_contract.md#streaming-contract-v1-decisions-recorded-2026-12-22).
The [appendix](#appendix-how-production-engines-size-batches-buffers-and-parallelism)
answers the follow-up question about production engines. Contract sections C5–C8 have their own guide: [part 2](008a_decision_guide_c5_c8.md).

**How to use it:** read Part 1 once. Each decision section then stands alone:
- background;
- the options and their consequences;
- a recommendation, and what would change it.

The [summary](#summary-and-how-to-answer) at the end lists every choice in one table.

---

## Part 0. Your fixture questions

### Seeding the random-number generator

**Accepted (2026-12-21):** the fixture writer uses a seeded generator. Here is what
that does and doesn't buy.

- **Where the randomness is.** copc-rs's writer has two strategies. When there are
  fewer points than `max_node_size + min_node_size`, it fills nodes greedily, with
  no randomness. Otherwise it places each point *stochastically*: it picks the
  deepest node containing the point, or one of its parents, at weighted random.
  The one random call is `fastrand::f64()` in `get_random_weighted_index`
  (`writer.rs` line 816).
- **How to seed it.** `fastrand::f64()` uses a per-thread generator. fastrand 2.5.0
  has `fastrand::seed(u64)`, which resets that generator for the calling thread.
  Calling `fastrand::seed(SEED)` on the writing thread just before
  `CopcWriter::write` should make node membership repeatable.
- **Cost:** `fastrand` becomes a direct dependency. It's already in `Cargo.lock`
  (2.5.0) and cached, so there's no download.
- **Caveat 1, an undocumented detail.** This relies on copc-rs drawing from the
  per-thread `fastrand` generator. That's an implementation detail, not a promise,
  so a test must prove it: write twice, then compare `layout.txt` node by node.
- **Caveat 2, bytes still differ.** copc-rs keeps open chunks in a `HashMap`, whose
  iteration order is randomized per process, and writes chunks in that order. So
  even with the seed, two writes put the same nodes at different byte offsets, and
  the SHA-256 differs. Byte-identical files would need a change inside copc-rs.
- **What "repeatable" means, then:**
  - the same rows in the same nodes, which the recipe can reproduce;
  - one retained file, identified by its SHA-256, which every measurement uses.

  That's how v1 and v2 already work.
- **A loose end this closes.** Fixture v2 (10,000 points, min 1, max 250) was
  already written stochastically, *unseeded*. Yet 007b's rewrite gave identical
  node membership. That's probably because of how copc-rs uses its random number,
  but it was never proven. Seeding removes the doubt for v3. Whether to also
  re-record v2 is a minor question for 008c.

### Should we use a real dataset instead?

A real file is repeatable because its bytes never change. But a retained synthetic
file is equally repeatable. What a real file adds is *realism*, and for this sprint
realism would mostly add blockers:

| Issue | Today's engine | Consequence for a real file |
|---|---|---|
| Point format | Accepts only LAS 1.4 format 6 (30-byte records) | Real COPC is often format 7 or 8 (with colour), so it would be rejected |
| Hierarchy pages | Rejects multi-page hierarchies | Real files may be multi-page; that's an open backlog item |
| Class 12 and flags | Flags dropped; class 12 read as 1 | Open backlog item |
| Expected answers | Synthetic data has an oracle by construction: we know every row before writing the file | A real file's answers would come from *another decoder*, so we'd be comparing two readers, not checking against the truth |
| Getting it | Nothing to download | Needs a download, a cost decision, and agreed provenance and licence |

**Recommendation:** keep the seeded synthetic data for 008. The sprint's question is
"does memory stay bounded as data grows?", and synthetic data answers it with exact
expected answers. Real data stays the next item after 008, as the backlog already
says, and needs the format, page and flag work first. One cheap middle step is
possible later: once those land, the same seeded generator could imitate real
structure, for example clustered points, without a download.

### Can a 10M-row file go into Git without the large-file warning?

**No.** GitHub (this repository's remote) warns when a pushed file is over 50 MB
and rejects files over 100 MB
([GitHub: About large files](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github)).
- **COPC v3, ~75 MB:** triggers the warning.
- **LAS, ~300 MB:** rejected outright.

There's a second, permanent cost: Git keeps every version of a file forever.
Replacing a 75 MB fixture once leaves 150 MB in every clone, which is exactly the
"project ballooning" you want to avoid.

The project's data rule already keeps data out of Git: `data/` is ignored. What
*is* in Git is the recipe (code, seed, counts) and small text records (layout,
oracle answers, manifest hashes). Anyone can regenerate the files from those.
Under 50 MB, COPC could hold about 6.7M points, but the LAS twin only about 1.6M.
So fitting under the limit would mean giving up the 10M matching pair you chose.

**Recommendation:** don't commit the fixtures. If they ever need sharing, Git LFS
or a release attachment are the usual routes, each a separate decision with its
own storage limits.

---

## Part 1. Background: how DataFusion runs a query

You need this picture for every decision below.

**Two phases.**
1. **Planning** turns SQL into a tree of operators: the *physical plan*. Nothing
   should read data here, only metadata.
2. **Execution** asks the root operator for its results. Each operator pulls
   batches from its children. A batch is an Arrow `RecordBatch`: columns of up to
   *n* rows.

**Partitions.** Every operator says how many *partitions* (independent output
streams) it produces. `execute(partition_number)` returns one stream. DataFusion runs
streams on Tokio tasks, so different partitions can run on different cores at once.

**Our query today** (simplified; `count`/`avg` with a WHERE):

```text
AggregateExec (final)          combine partial results: total count, total sum
  └─ (merge partitions)
      └─ AggregateExec (partial)    per partition: count and sum so far
          └─ FilterExec             exact WHERE (our pushdown is only Inexact)
              └─ MemTable scan      ONE partition, already decoded during planning
```

The partial/final split is the important part: each partition computes its own
`(count, sum)`, and the final step adds them up. That's the same shape a distributed
system uses, with partitions on different machines. DataFusion may insert a
*repartition* step after a single-partition source to spread filtering across cores.
But decoding, which is about 96% of our query time, can't be spread, because it
already happened, serially, inside planning.

**After Sprint 008:**

```text
AggregateExec (final)
  └─ (merge)
      └─ AggregateExec (partial) × N
          └─ FilterExec × N
              └─ our scan node, N partitions; each decodes ITS nodes during execution
```

**Streams and blocking threads.** A partition's output is a `Stream`, the async
version of an iterator. Our decoder is synchronous: it reads files and decompresses,
with no `.await`. Running it on a Tokio worker would block that worker, so it runs on
a *blocking thread* and hands batches over a **bounded channel**. When the channel is
full, the decoder waits. That waiting is **backpressure**, and it's what bounds
memory.

**A number to keep in mind.** In Sprint 007, a full decode of v2 (10,000 points)
took about 21 ms, about 2 µs per point including copc-rs overhead. At that rate, a
10M-point full scan on **one** partition would take about **20 seconds**. Our own
reader may well be faster; 008d measures it. Partitions turn that 20 s into
roughly 20 s ÷ (cores used).

---

## Decision 1. Which DataFusion building block, and how statistics are reported

### Background

`TableProvider::scan` must return an `ExecutionPlan`: the leaf node of the tree
above. Today we build a `MemTable` from already-decoded batches and return *its*
plan. After the change we return a node that only *describes* the work: file,
partitions, node lists, bounds. It decodes when `execute` is called.

The `ExecutionPlan` trait in DataFusion 56 has **41 methods**. Most have defaults;
about six must be written (`name`, `properties`, `children`, `with_new_children`,
`execute`, plus the display method). DataFusion offers several ways to avoid writing
them all.

### The options

**A. `StreamingTableExec` + our `PartitionStream`.** DataFusion's generic "N
streams" node. We implement a two-method trait per partition: `schema()` and
`execute(ctx) -> stream`.
- **For:** least code; `LIMIT` handled for us (`with_fetch`); the node is
  DataFusion's, so it's maintained upstream.
- **Against:**
  - its metrics are only DataFusion's generic baseline (rows output, elapsed time,
    recorded when a limit applies), so our counters can't appear in
    `EXPLAIN ANALYZE`;
  - it can't tell the planner how many rows each partition holds, though we know
    from the hierarchy;
  - it was designed for unbounded and live streams, so our use is a slight
    mismatch;
  - for distribution, its partitions are opaque trait objects, which a plan
    serializer can't send to another machine without custom code.
- **You learn:** streams, blocking threads, channels. Not the operator trait itself.

**B. A custom `ExecutionPlan`** (proposed name `PointScanExec`). Our own node.
- **For:**
  - full control;
  - our own metrics (planned points, decode time, bytes, per partition) shown by
    `EXPLAIN ANALYZE`;
  - exact row counts per partition from the hierarchy, via `partition_statistics`;
  - our own `EXPLAIN` line ("PointScanExec: copc, 8 partitions, 637 planned points");
  - `LIMIT` via `with_fetch`.

  This is also the trait that distributed DataFusion systems work with: a custom
  node can be serialized by writing a codec.
- **Against:**
  - more code, roughly 150–250 lines;
  - more concepts: `PlanProperties`, `Partitioning`, `EquivalenceProperties`,
    emission type and boundedness;
  - the trait changes a little each DataFusion release. In 56,
    `properties()` returns `&Arc<PlanProperties>`.
- **You learn:** the core abstraction of DataFusion execution. Every later sprint
  (edge, distributed) builds on it.

**C. A `DataSource` inside DataFusion's `DataSourceExec`.** The newer route that
DataFusion's own sources (memory, files) use. We implement a `DataSource` trait:
about 10 required methods (`open`, `output_partitioning`, `partition_statistics`,
`with_fetch`, `fetch`, `eq_properties`, display), with optional hooks for
projection and filter pushdown and a serialization hook (`try_to_proto`).
- **For:** gets DataFusion's standard scan behaviour and the closest fit to
  built-in sources; metrics supported; a built-in serialization hook for later.
- **Against:** a younger, larger surface that has gained methods in recent
  releases (sort pushdown, sibling state, expression hooks). Its design centres on
  file scanning, so we'd use a fraction of it while still having to understand it.

**D. A full file format (`FileFormat` / `FileSource` with `ListingTable`).** The
route for "a directory of many files, possibly on object storage". Overkill for one
local file. It becomes relevant later, when a dataset is many real tiles.

### Comparison

| | A Streaming | B Custom plan | C DataSource | D File format |
|---|---|---|---|---|
| Code to write | Smallest | Medium | Medium | Largest |
| New concepts | Streams | + operator properties | + data-source hooks | + file groups, object store |
| Our metrics in `EXPLAIN ANALYZE` | No | Yes | Yes | Yes |
| Per-partition row counts for the planner | No | Yes | Yes | Yes |
| `LIMIT` | Built in | We implement `with_fetch` | We implement it | Built in |
| Path to sending plans to other machines | Hardest | Custom codec | Built-in hook | Built-in for files |
| API churn risk | Low | Medium | Higher | Higher |

### How statistics get reported

Today the table remembers the last scan's counters (`last_copc_scan()`), and the
runner reads them after the query. Two problems appear with streaming:
1. **Many partitions:** a scan is finished only when every partition is, so the
   table needs a shared accumulator and a "last one out publishes" rule.
2. **Concurrent queries:** two queries on the same table overwrite each other's
   numbers. 007 already noted this limit.

The alternative is **plan metrics**. DataFusion's `ExecutionPlanMetricsSet` lets
each partition add to named counters and timers *on the plan node*. After `collect`,
the runner reads `plan.metrics()`. These numbers belong to that one execution, so
there are no races and no "last scan", and `EXPLAIN ANALYZE` prints them for free.
Only options B and C support custom metrics.

### Recommendation

**B, a custom `ExecutionPlan` with plan metrics; retire `last_copc_scan()`.**
- **Why:** your stated direction is edge, then distributed. B teaches the trait
  that work rests on, gives honest per-execution statistics, and lets
  `EXPLAIN ANALYZE` show pruning. That's useful for you and for the future SQL
  client.
- **A instead:** pick A if you'd rather keep 008b as small as possible and accept
  rewriting the node later.
- **C instead:** consider C only if you want DataFusion's file-source machinery
  now.

This changes the earlier draft recommendation, which was A. That one was made before
weighing your distributed goal and the statistics problem.

---

## Decision 2. How many partitions

### Background

- **What a partition is here:** a group of octree nodes for COPC, or a range of
  records for LAS, decoded by one stream on one blocking thread.
- **What DataFusion expects:** the setting `target_partitions` tells operators how
  much parallelism to aim for. Its default is the machine's available parallelism,
  **8** on this M2.
- **Your cores aren't equal:** the M2's 4 efficiency cores are slower, so 8
  partitions won't be 8× faster than 1. Expect closer to 4–6× for decode, if the
  work is balanced.

**What more partitions cost:**
- **Memory:** in-flight memory scales with the count (Decision 3).
- **Open files:** each partition opens its own file handle, which is cheap.
- **Fixed costs:** per-partition setup, such as a decoder and a stamp check, paid N
  times.
- **Small queries:** a selective query may touch only 3 nodes. With node-level
  partitions, it gets at most 3 partitions, however many you ask for.
- **Merge:** final aggregation merges N partial results, which is trivial here.

**How to group nodes into partitions.** This matters as much as the count.

| Strategy | How | Effect |
|---|---|---|
| Round-robin | Node *i* goes to partition *i mod N* | Simple; ignores node sizes, so partitions can be unbalanced. Each partition jumps around the file |
| **Balanced, contiguous** | Walk nodes in file order; cut into N runs of about equal point count | Balanced work, and each partition reads a contiguous byte range of the file: sequential I/O |
| Spatial | Partition by octree subtree (for example the 8 children of the root) | Each partition is a region of space, which suits a future "this machine owns this region" design. Can be unbalanced for clustered real data |

LAS is simpler: split the record range into N equal slices.

### Options

1. **Fixed 1.** No parallel decode. Useful only as a baseline.
2. **Fixed number, e.g. 4.** Predictable, but ignores the session setting and the
   machine.
3. **Follow `target_partitions`** (default 8 here), capped by the number of selected
   nodes.
4. **Our own setting**, independent of DataFusion's.

### Recommendation

**Option 3, follow `target_partitions`, with balanced, contiguous grouping.** This
matches your lean towards "more than 1":
- every real query here runs with 8 partitions by default;
- tests pin `target_partitions` to 1, 2, 3 and 8, so they don't depend on the
  machine;
- 008d compares 1, 4 and 8 on v3, so you see the scaling.

It's also how DataFusion users already expect a table to behave. Spatial grouping
can be a later experiment, when distribution makes it meaningful.

---

## Decision 3. How many batches in flight

### Background

**What one batch costs.** Our batch is up to 1,024 rows. Each row has x, y, z (3 ×
8 bytes) and a class (1 byte), 25 bytes in total, so a full batch is about
**25 KiB**. Sprint 007 measured 25.4 KiB of reserved Arrow memory per batch.

**What's alive at once, per partition:**
- `capacity` batches waiting in the channel;
- one batch being built by the decoder;
- one batch being processed by the consumer.

So `capacity + 2` batches per partition, about `(capacity + 2) × 25 KiB`.

| Capacity | Per partition | × 8 partitions |
|---|---|---|
| 1 | ~75 KiB | ~0.6 MiB |
| **2** | ~100 KiB | **~0.8 MiB** |
| 8 | ~250 KiB | ~2 MiB |
| 64 | ~1.6 MiB | ~13 MiB |

For comparison, an eager scan of v3 would hold about **250 MB** (10M × 25 bytes),
and the process baseline is about 35 MiB.

**So: can your machine handle 2? Yes, by a factor of thousands.** With 24 GiB of RAM,
even 64 is trivial. Your machine isn't the reason to keep the number small. The
reasons are:
- **The claim we want to make:** "memory doesn't grow with the data" is clearest
  when the bound is small and stated.
- **The future:** edge devices in the later sprints have little memory. A design
  that's correct at capacity 2 stays correct there.
- **Diminishing returns:** a bigger buffer only helps when the consumer is
  *sometimes* slower than the decoder. Here it's the opposite. Decoding a batch
  takes about 2 ms (at 007's rate); filtering and aggregating it takes well under
  0.1 ms. The channel will almost always be nearly empty, whatever its capacity.
  A buffer matters when the consumer is slow, for example sending rows over a
  network to a client. That's the future SQL client, not 008.

**Batch size is the other knob.** DataFusion's default `batch_size` is 8,192 rows;
ours is fixed at 1,024 (`MAX_BATCH_SIZE`). Bigger batches mean fewer per-batch
overheads, but 8× the memory per in-flight slot. Keeping 1,024 makes 008's results
comparable with 007's.

**DataFusion's memory pool**, mentioned so you know it exists. A "production"
design would also *register* its buffers with DataFusion's memory pool, so one
global limit covers every operator. That's more than 008 needs, and it's already
in the backlog under "per-query and concurrent memory budgets".

### Options

1. **Capacity 1:** minimum memory; the decoder pauses whenever the consumer is
   busy.
2. **Capacity 2:** a little slack; still tiny.
3. **Larger (8–64):** no benefit expected for our queries.
4. **A setting, defaulting to 2,** with the sweep trying 1, 2 and 8 once.

### Recommendation

**Option 4: default 2, configurable, keep batch size 1,024.** 008d runs one v3 case
at capacity 1, 2 and 8 to *show* whether it matters, instead of guessing. I expect
no visible difference. Seeing that is itself a useful lesson in where bottlenecks
are.

---

## Decision 4. The cap on the hierarchy (the COPC index)

### Background

The hierarchy is the COPC file's table of contents: one 32-byte entry per octree
node, saying where its compressed points are and how many there are. After
streaming, it's the **one thing still read whole into memory**, because we need
every entry to plan partitions.

**Expected sizes:**
- **v3:** about 40,000 nodes × 32 B ≈ **1.3 MB**.
- **Real files:** a large real file has more nodes, but multi-page hierarchies exist
  precisely so readers don't need it all at once. A cap of 16 MiB allows 524,288
  entries in one page.

### Is the cap about your machine?

**No, it's about untrusted input.** That's the broader reason. While inspecting the
code for this guide, I found this:

- A COPC file stores its hierarchy in an EVLR (extended variable-length record)
  whose header states its length as a 64-bit number.
- When we open the file, the las crate reads each record by first allocating a
  buffer of the stated length, then reading into it
  (`las 0.11.2 src/raw/vlr.rs`: `vlr.data.resize(record_length_after_header, 0)`,
  then `read_exact`).
- A corrupt or malicious file can claim a 100 GB record in a 1 KB file. The
  allocation happens before the read fails, so the process can run out of memory
  or abort.
- Today, the 1 MiB source cap makes this mostly harmless, because we refuse big
  files before that point. Once 008c removes the file-size cap, that protection
  disappears.

This is a classic vulnerability class: *trusting a length field*. The project's
[security rule](../../../.rules/security.mdc) treats input files as untrusted. So
the real decision isn't "how big may the hierarchy be?", but **"check the stated
sizes before anything allocates them"**:
1. Walk the EVLR headers ourselves (60 bytes each) before handing the file to las or
   copc-rs.
2. Each record must fit inside the file: offset + length ≤ file size. That's free
   and always correct.
3. The hierarchy record must also be at most a fixed cap. A file can legitimately be
   10 GB, so "fits in the file" alone doesn't bound memory.
4. Each node's chunk must fit inside the file too, so the decoder never seeks past
   the end.

### Options

1. **No cap; trust the file.** Unsafe for the reason above.
2. **"Fits in the file" only.** Prevents lying lengths, but a huge real file could
   still make us allocate gigabytes.
3. **"Fits in the file" plus a fixed cap (proposed 16 MiB),** with a clear
   `NotImplemented`-style error above it. Multi-page support (backlog) is the real
   fix for very large indexes.
4. **Configurable cap.** Flexible, but nothing needs that yet.

### Recommendation

**Option 3, applied before las or copc-rs reads anything.** 16 MiB is 12× v3's
need, small for any machine, and generous for single-page files. I'll add the
allocation finding to 008a's contract and to 008c's tests: a file claiming a huge
EVLR must be refused without a large allocation. The same "check before allocate"
rule applies to the LAS header's point count and offsets.

---

## Decision 5. How the 10M-row answers are checked

### Background

An **oracle** is an independent source of the right answer. For v2, we know every row
before writing the file (the generator), and a plain Rust predicate decides which
rows match each query. Every engine answer is then checked two ways:
1. **Aggregate check:** `COUNT(*)` and `AVG(z)` must match bit for bit.
2. **Multiset check:** the returned rows, sorted, must equal the expected rows,
   sorted. That catches any wrong, missing or duplicated row.

**Why the multiset check doesn't scale to 10M:**
- **Memory:** 10M expected rows at 32 bytes is about 320 MB; 10M returned rows as
  Arrow is about 250 MB more; sorting needs working space on top. Call it about 1 GB.
- **It ruins the memory measurement:** the runner does this check in the *same
  process*, after the timed repetitions. `/usr/bin/time` and `ru_maxrss` record the
  process's *peak*. A 1 GB check would be the peak, burying the very number 008d
  wants to show.
- **Time:** sorting 10M rows twice takes seconds, per process.

### Options

**(a) Full multiset, as today.** Strongest, simplest, but about 1 GB and it
corrupts memory evidence. It could run in a separate, unmeasured process. That's
strong but slow, and doubles the processes.

**(b) Aggregates only** (count, exact sum of z, maybe min/max). Tiny memory, but
weak. For example, two rows with their x values swapped give the same count and sum,
so the check misses it.

**(c) Order-independent fingerprint.** For each row, compute a 64-bit hash of its
exact bits (x, y, z, class), then **add** the hashes with wrapping arithmetic.
- **Order-independent:** addition doesn't care about order, so partitions arriving
  in any order give the same total.
- **Duplicates still count:** a row returned twice adds its hash twice. That's why
  we use addition, not XOR, where two copies would cancel out.
- **Catches what (b) misses:** changing any bit of any row changes its hash
  unpredictably, so the total changes, except with odds of about 1 in 2⁶⁴.
- **Constant memory:** the oracle side streams the generator, and the engine side
  folds each batch as it arrives.

Combine it with count and exact sum, and you get three independent numbers.

**(d) Sampling:** check a random subset of rows. Weaker than (c) with no real
saving.

**A detail that matters for (c): which hash.**
- **Not** Rust's default `HashMap` hasher. It's randomly keyed per process, so the
  numbers would differ every run.
- **Not** `DefaultHasher::new()` either. Its algorithm may change between Rust
  releases, which would invalidate recorded fingerprints.
- Use a small, fixed, written-down mixing function, such as the SplitMix64
  finalizer (a few lines, no dependency). Its output for a given row never changes,
  so fingerprints in `layout.txt` stay comparable forever.

### Recommendation

**(c) plus count and exact sum for v3; keep (a) for v1 and v2, run against both.**
Verify the fingerprint itself on v2, where the full multiset is available:
- equal multisets must give equal fingerprints;
- deliberately corrupted results (one changed bit, one dropped row, one duplicated
  row) must give different ones.

That test is what earns the fingerprint your trust.

---

## Decision 6. The new columns (measurement schema 3)

### Background

[ADR 0004](../../decisions/0004-engine-measurement-dataset.md) defines an
append-only dataset with these rules:
- one row per observation;
- an empty field means unavailable, never zero;
- **any change of meaning bumps the schema version.**

Old runs are never rewritten. Schema 2's 31 columns, grouped:

| Group | Columns |
|---|---|
| Identity | `schema_version, run_id, source, case, mode, process, repetition, warmup` |
| Result | `status, rows, mean_z` |
| Phase times | `open_ns, register_ns, logical_ns, physical_ns, execute_ns, query_ns` |
| Engine work | `revalidate_ns, decode_ns, arrow_bytes, planned_points, candidate_rows, requested_bytes, read_calls` |
| Memory | `footprint_open/physical/execute_bytes, peak_rss_bytes` |
| Disk | `disk_read_open/physical/execute_bytes` |

Plus `processes.csv`: one row per process, with `/usr/bin/time` output.

### What changes *meaning* (this forces schema 3)

- **`physical_ns`:** planning only now, meaning reading the hierarchy and planning
  partitions. It should drop from ~22 ms to well under 1 ms on v2.
- **`execute_ns`:** now contains the decode.
- **`decode_ns`:** with N partitions decoding *in parallel*, the sum of their decode
  times can exceed the query's wall-clock time. Four partitions × 5 ms = 20 ms of
  decode inside a 6 ms query. Neither number is wrong; they answer different
  questions:
  - the **sum** is total work, like CPU time;
  - the **maximum** is the slowest partition, which sets the wall-clock time.
- **`disk_read_physical_bytes`:** should become about 0 (metadata only). That's a
  nice built-in check.
- **`footprint_physical_bytes`:** now measured *before* any decode.

### Candidate new columns

| Column | Meaning | Why you might want it |
|---|---|---|
| `source_format` | `copc` or `las` | LAS joins the dataset (008c) |
| `target_partitions` | The setting | Distinguishes 1 / 4 / 8 sweeps |
| `partitions` | Partitions actually created | Can be fewer than the target for small queries |
| `channel_capacity`, `batch_size` | The memory-bound settings | So Decision 3's sweep is self-describing |
| `planned_nodes` | Octree nodes selected (COPC; empty for LAS) | Pruning at node level, not just points |
| `decode_sum_ns`, `decode_max_ns` | Total and slowest-partition decode | Replaces `decode_ns`; shows parallel efficiency (sum ÷ max ≈ effective cores) |
| `first_batch_ns` | Time from execution start to the first batch reaching the consumer | Streaming's latency benefit: how soon results *start*, versus how soon they *finish* |
| `inflight_peak_batches` | Most batches outstanding at once, per partition (max) | Directly checks the memory bound instead of inferring it from process memory |

**Per-partition detail** is optional: a small side file, `partitions.csv`, with
one row per (process, repetition, partition): nodes, planned points, rows, decode
time. That's 8 partitions × 6 repetitions × a few dozen processes, a few thousand
small rows. It's the only way to see **imbalance**: one partition doing most of the
work. That's exactly what distributed scheduling cares about.

**The multiset column** in `processes.csv` becomes "multiset or fingerprint"
(Decision 5), named by what was checked.

### Options

1. **Minimal:** the meaning changes plus `source_format` and `partitions`. Enough
   for before/after; can't explain partition behaviour.
2. **Recommended set:** everything in the table above except `partitions.csv`.
3. **Full:** also `partitions.csv`.

### Recommendation

**Option 3, full.**
- **Size:** the side file is small (kilobytes per run).
- **Usefulness:** it answers the questions 008d will actually ask (is the work
  balanced? is the memory bound real?), and it starts the per-partition records the
  distributed sprints will want.
- **Smaller alternative:** if you want to keep the dataset smaller, Option 2 loses
  only the imbalance view.

---

## Summary and how to answer

| # | Decision | Recommendation | Main alternative |
|---|---|---|---|
| 0 | Fixture data | Seeded synthetic (`fastrand::seed`, with a repeatability test); not in Git; real data after 008 | Real file now: blocked by format, pages and oracle |
| 1 | Building block | **B**: custom `ExecutionPlan` with plan metrics; retire `last_copc_scan()` | A: `StreamingTableExec`, smallest |
| 2 | Partitions | Follow `target_partitions` (8 here), balanced contiguous groups; tests pin 1/2/3/8; sweep 1/4/8 | Fixed count |
| 3 | In-flight batches | Capacity 2, configurable; batch 1,024; sweep 1/2/8 once | Fixed 2 |
| 4 | Hierarchy cap | Check every stated size before allocating; within the file and ≤ 16 MiB | "Within the file" only |
| 5 | 10M oracle | Count + exact sum + SplitMix64 fingerprint; full multisets kept for v1/v2; fingerprint verified on v2 | Full multiset in a separate process |
| 6 | Schema 3 | Meaning changes + all new columns + `partitions.csv` | Without `partitions.csv` |

To answer, reply with numbers, for example "1B, 2 as recommended, 3 fixed at 2, …",
or ask about any section. Once you've decided, the agent writes "Streaming contract
v1" into 008a from your answers and refreshes 008b–008d. Implementation still waits
for your attempt-or-delegate decision on 008a.

---

## Appendix: how production engines size batches, buffers and parallelism

Added 2026-12-22 in answer to the human's question: could the system later allow
larger buffers dynamically for more throughput, and how do engines like PostgreSQL
handle batch sizes, buffer counts and partitions?

**Sources.** The DataFusion values were read in the local 56.0.0 source. The other
engines' behaviour is from their documentation and the morsel-driven parallelism
paper (Leis et al., SIGMOD 2014). It wasn't rechecked online for this guide, so
recheck the specific setting names before relying on them:
- [PostgreSQL: parallel query](https://www.postgresql.org/docs/current/parallel-query.html);
- [Spark: performance tuning and adaptive query execution](https://spark.apache.org/docs/latest/sql-performance-tuning.html).

### The short answer

**Yes, we could size buffers dynamically later.** But production engines rarely get
throughput from deeper buffers. They get it from three other things:
1. **parallelism:** about one worker per core, fed with small chunks of work handed
   out on demand;
2. **a good batch size:** chosen once, for the CPU;
3. **one global memory budget:** shared by all operators, so a big operation can use
   memory when it's free and spill to disk when it isn't.

Buffers between stages stay small, because their job is to absorb momentary
unevenness, not to carry throughput.

### How four engines do it

| | PostgreSQL | DuckDB | DataFusion | Spark |
|---|---|---|---|---|
| Unit of work flowing between operators | **One row** at a time (the classic iterator model) | Vectors of 2,048 values | `RecordBatch`, default **8,192 rows** (`batch_size`) | Rows or columnar batches inside tasks |
| How many workers | Planner picks by table size, adding workers as the table grows; capped by `max_parallel_workers_per_gather` (default **2**) | One thread per core by default | `target_partitions`, one per core by default (8 here) | One task per executor core; tasks per stage from data size |
| How work is split | Parallel scan: workers **grab the next block on demand** | **Morsels:** fixed chunks of rows grabbed from a shared queue | **Fixed partitions** decided at plan time | Partitions from file splits (around 128 MB by default); 200 shuffle partitions by default |
| Buffers between stages | Fixed-size shared-memory **tuple queues** from workers to the leader; a full queue makes the worker wait | Small, per pipeline | Channels between operators, such as repartition | Shuffle files and in-memory buffers |
| Memory control | `work_mem` per sort or hash; spills to temp files beyond it | One global `memory_limit`; spills | A memory pool (unlimited by default; can be limited); sort, aggregate and join can spill | Execution/storage memory regions per executor; spills |
| Adapts at run time? | Worker count is chosen at planning | Work-stealing via morsels | No, apart from the pool | **Adaptive query execution** re-plans between stages from measured sizes, merging small partitions and splitting skewed ones |

### What to take from it

1. **Batch size is chosen once, for the CPU.** 1,000–8,000 rows keeps a batch's
   columns in CPU cache while amortizing per-batch overhead. PostgreSQL's one row at
   a time is the outlier, and a main reason column engines are faster for analytics.
   Our 1,024 is in the normal range; DataFusion's 8,192 is too.
2. **Parallelism tracks cores; balance comes from small chunks handed out
   dynamically.** PostgreSQL blocks, DuckDB morsels and Spark tasks all let a fast
   worker take more work. This avoids the straggler problem: 7 workers idle while
   one finishes a big chunk. Our contract's fixed, balanced partitions are the
   *static* version. It's simpler and fine for uniform synthetic data, but real,
   clustered lidar is where it would hurt. `partitions.csv` will show imbalance if it
   appears.
3. **Inter-stage buffers are small and fixed.** PostgreSQL's tuple queue is our
   channel's twin: a worker that gets ahead waits. Nobody tunes it per query.
4. **"Dynamic larger caps" in practice means a shared memory budget.** An operator
   *asks* the pool for memory (a reservation). It gets more when memory is free and
   is refused, then spills or waits, when it isn't. That's how a large sort can use
   gigabytes on a quiet machine and still behave under load.
5. **Adaptivity lives in planning and scheduling,** not in buffers: how many workers,
   how big the chunks, re-planning from observed sizes (Spark AQE).

### What this could mean for our engine later

None of this is in Sprint 008 scope. The backlog row "Engine compatibility and
execution readiness" records it:
- **Memory-budget sizing:** derive `channel_capacity`, and possibly batch size and
  partition count, from one budget. For example,
  `capacity = budget ÷ (partitions × batch bytes) − 2`, clamped to at least 1.
- **Register with DataFusion's memory pool:** our buffers would take a
  `MemoryReservation`, so one engine-wide limit covers scans as well as sorts and
  aggregates.
- **Morsel-style node hand-out:** cut the selected octree nodes into many small work
  units on a shared queue, and let each partition's thread pull the next one. This
  balances clustered data automatically. It's also the natural shape for a
  distributed scheduler handing node groups to machines.
- **Size-aware partition count:** like PostgreSQL, use fewer partitions for small
  scans. A 3-node query doesn't need 8 threads; our contract already caps
  partitions at the number of selected nodes.
- **Batch size from the session:** follow DataFusion's `batch_size` instead of a
  fixed 1,024, with the memory bound recomputed from it.

008d's sweep of `channel_capacity` 1, 2 and 8 gives the first evidence. I expect no
throughput difference, because our consumer is much faster than our decoder. If
that holds, it confirms that buffers aren't where throughput comes from.
