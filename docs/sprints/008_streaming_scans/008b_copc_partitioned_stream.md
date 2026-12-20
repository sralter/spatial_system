# Lesson 008b — COPC node reader and partitioned stream

Created: 2026-12-20T18:26:02Z
Last updated: 2026-12-20T18:26:02Z

> **Sprint:** 008 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — assignment (draft; refresh after 008a) · **Handoff:** “Lesson 008b ready”

**Requires:** Explicit acceptance of 008a (contract, ADR 0005, schema 3).
**Blocks:** 008c, 008d.
**Parent record:** [Bundle overview](README.md).
**Reference:** 008a's "Streaming contract v1" (not yet written), ADR 0005 (not yet written), [source.rs](../../../rust/spatial-core/src/source.rs), [copc.rs](../../../rust/spatial-core/src/copc.rs).
**Working branch / merge target:** `feature/008-streaming-copc-decode` → `main`.
**Ownership:** Human by default; not yet assigned or delegated.

## Objective

For COPC tables, replace the eager decode in `scan()` with a plan that decodes
during execution. Our own node reader runs on blocking threads, one stream per
partition, under the contract's memory bound. Answers stay exactly as they are.

**Done when:**
1. `create_physical_plan` on a COPC query decodes no points: the read counters
   stay at zero and no stats are published.
2. Executing the plan returns exactly the oracle's rows on fixtures v1 and v2, in
   both modes, with more than one partition when the plan has enough nodes.
3. Every planned node is decoded exactly once per execution.
4. Cancellation, `LIMIT`, mid-query file change and a corrupt chunk each behave
   as the contract says, with tests.
5. The runner and the examples that read scan statistics work under schema 3.
6. copc-rs no longer decodes in the query path. It remains a cross-check in tests.

The LAS path and its caps stay unchanged here; that's 008c. The 1 MiB COPC source
cap may stay until 008c, which lifts all caps together.

## Why this lesson exists

It's the core of the sprint: the change that makes planning cheap, memory bounded
and partitions real. COPC goes first because it's the harder half and because
fixtures v1/v2 already have independent oracles.

## Context walkthrough — what exists

| Piece | Today | After |
|---|---|---|
| `LocalPointTable::scan` | `load_copc_batches` → `MemTable` | Build partitions from the hierarchy and bounds; return the plan node |
| `copc::scan` | copc-rs `points()` loop | Our node loop: seek, decode, push to columns, send batches |
| `copc::inspect_read` | Reads every hierarchy entry; rejects child pages | Also returns the entries for partition planning |
| Node selection | Inside copc-rs (`load_octree_for_query`, private) | Ours: keep a node when its closed cube touches the bounds. Must match copc-rs's choice; tests compare them |
| `CopcScanStats` | Set at the end of `scan()` | Accumulated across partitions; published at completion |
| `guarded` | Wraps the copc-rs call | Wraps each partition's decode, inside its blocking thread |

## Approach

A staged route, each stage with its own stopping point:

1. **Node selection, pure.** Write a function that, given the root cube, entries
   and optional bounds, returns the selected nodes. Test that it picks exactly
   the nodes copc-rs's `points()` plans on every v1 and v2 case. Compare
   `size_hint` sums, and node keys where available.
2. **Node decode, synchronous.** Promote the 008a probe to a library function:
   decode one node into columns. Test that its multiset equals copc-rs's for every
   v2 node, and that a truncated or corrupt chunk gives an error, not a panic.
3. **Partition planning.** Group selected nodes into partitions per the contract.
   Test balance and coverage: every node exactly once, no empty partitions except
   the zero-node case.
4. **One stream.** Implement the plan node with one partition and the bounded
   channel. Test: planning decodes nothing; execution gives the exact answers.
5. **Many partitions.** Turn on grouping. Test multisets and exact means with
   `target_partitions` set to 1, 2, 3 and 8.
6. **Failure cases.** Cancellation (drop the stream after one batch; the thread
   ends), `LIMIT 5`, a file changed between planning and execution, and a
   corrupt chunk.
7. **Callers.** Runner (schema 3), `copc_query_evidence` and
   `probe_filter_pushdown`.

## Hints and failure clues

- **The decoder is `!Send`?** Create it *inside* the blocking closure, never
  before. Only plain data (path, entries, bounds) crosses into the thread.
- **The test hangs:** a sender is probably still alive. The stream ends only when
  every sender is dropped, so check that the closure owns, and drops, its sender.
- **`blocking_send` panics "inside a runtime":** you called it from an async
  context. It belongs only inside `spawn_blocking`.
- **Answers differ by node:** compare our cube-intersection test with copc-rs's
  `bounds_intersect`, which treats touching cubes as intersecting.
- **Means differ in the last bit:** check that z is read as a raw integer and
  scaled exactly as before (scale 0.25, offset per the header).
- **Set `target_partitions` explicitly in tests**, so they don't depend on the
  machine's core count.

## Sketches

See [008a's sketch](008a_streaming_contract.md#sketches-proposals-not-compiled).
008a will refine it; this lesson adds no further code sketch until then.

## Subtasks (Phase 2 checklist)

| # | Change | Tests |
|---|---|---|
| 1 | Node selection function | Matches copc-rs on v1 (19 cases) and v2 (5 cases) |
| 2 | Node decoder (laz 0.13) | Per-node multiset vs copc-rs; corrupt and truncated chunk errors |
| 3 | Partition planner | Coverage, balance, edge counts |
| 4 | Plan node and `PartitionStream`, bounded channel | Planning reads 0 bytes; exact answers |
| 5 | Shared scan progress, stats publication | Stats only after completion; none after cancel |
| 6 | File-stamp checks per partition | Changed file → `Execution` error |
| 7 | Runner and examples on schema 3 | Runner tests (5) updated; examples run |
| 8 | Docs: spatial-core README, `running_the_checks`-style notes if commands change | Review |

## Acceptance criteria

| # | Behaviour | Verification |
|---|---|---|
| 1 | Planning decodes nothing | Test: read counters 0 after `create_physical_plan` |
| 2 | Exact answers, all cases, both modes, 1–8 partitions | Tests against the v1/v2 oracles |
| 3 | Each planned node decoded once | Test on per-partition stats |
| 4 | Memory bound holds | Test: a slow consumer never sees more than capacity + 1 batches outstanding |
| 5 | Cancel, `LIMIT`, file change, corrupt chunk | One test each |
| 6 | No panics escape | Corrupt-chunk test returns `Err` |
| 7 | Clippy, rustfmt on changed files, full test suite | Commands and output in the retrospective |

## Out of scope

LAS streaming and lifting the caps (008c), fixture v3 (008c), sweeps (008d),
multi-page hierarchies, custom metrics (unless 008a chooses a custom plan node).

## Assumptions

Everything here depends on 008a's contract. Expect this draft to be refreshed
when 008a is accepted.

**Label:** **Lesson 008b ready**: COPC scans decode only during execution, across
partitions, with exact answers and the contract's failure cases tested, and the
human has accepted it. It doesn't establish large-file behaviour; 008c and 008d do.
**Status / next action:** Draft; waiting on 008a.

## Lesson 008b retrospective (Phase 3 — review)

**Not started.**
