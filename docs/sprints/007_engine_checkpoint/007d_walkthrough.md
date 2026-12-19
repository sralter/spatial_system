# Lesson 007d walkthrough — From measurements to a defensible conclusion

Created: 2026-12-19T21:14:25Z
Last updated: 2026-12-19T21:14:25Z

On 2026-12-19 the human approved the 007d draft with two edits, waived their
attempt and delegated it. The edits: the report goes in `docs/reports/`, not
`docs/research/`, and Spark and distributed orchestrators are future work. This
companion explains how the
[report](../../reports/local_engine_checkpoint.md) was reasoned and how the new
disk metric works. It doesn't establish human understanding, or acceptance of
007d or Sprint 007.

Source context: `feature/007-engine-checkpoint` at `31515aa` (accepted 007c) plus
the uncommitted 007d diff. Records: runs `20261219T204057Z` (schema 1) and
`20261219T211357Z` (schema 2). The concise record is the
[007d retrospective](007d_engine_review_and_handoff.md#lesson-007d-retrospective-phase-3--review).

## 1. The new metric: reading disk bytes

**What the human asked:** track a per-process count of bytes read from disk.
macOS keeps one in the same structure the runner already reads for the memory
footprint, `rusage_info_v4.ri_diskio_bytesread`. So the change reuses one FFI
call rather than adding another:

```rust
pub fn sample() -> super::Sample {
    let Some(info) = rusage_v4() else {
        return super::Sample::default();   // both fields None: unavailable
    };
    super::Sample {
        footprint: Some(info.ri_phys_footprint),
        disk_read: Some(info.ri_diskio_bytesread),
    }
}
```

- **`let ... else`:** `let Some(info) = rusage_v4() else { return ... };` binds
  `info` if the call succeeded. Otherwise the `else` block must leave the
  function, here by returning "unavailable". It avoids a nested `match`.
- **One call, two readings:** footprint and disk bytes come from the same instant.
  Two separate calls could straddle an I/O event.
- **Cumulative:** the counter counts since the process started, so a phase's disk
  reads are the difference between two checkpoints. The new test checks that a
  later reading is never smaller.
- **Schema 2:** a new column changes the file's shape, so `SCHEMA_VERSION` and the
  script's `schema=2` both moved, as ADR 0004's invariant requires. Old runs
  stay schema 1, and their meaning doesn't change. A tool reading the dataset
  later checks `schema_version` before looking for the `disk_read_*` columns.

**What it showed:** 0 bytes read from disk during every query, in every process.
The fixtures were already in the OS page cache, because they had just been
written and read. Before this, "warm cache" was an assumption on a label; now
it's measured. The only non-zero reading was about 1.04 MiB in process 0 before
its first query, which is the freshly built program being loaded from disk. That
also explains why the first process takes about 1.6 s.

**What it can't show:** page-cache hits, revalidation bytes alone, or anything
per scan. It's a process counter.

## 2. Reading timing data honestly

The report applies four rules. They're worth learning, because they apply to any
benchmark:

1. **Correctness first.** A fast wrong answer is worthless, so the report states
   192 of 192 correct before showing any time.
2. **Medians with spread, not best times.** With 5 repetitions, one slow
   observation such as the 42.8 ms outlier would wreck a mean. A median ignores
   it, and the min–max range still shows it happened. Hiding the outlier would
   be the mistake; the report footnotes it.
3. **Compare against the noise you measured.** Two runs minutes apart on the same
   machine differed by about 10% overall. Any difference smaller than that, such
   as everything on the 10-point fixture, isn't established. That's why the
   report says v1 can't separate the modes, even though one mode looks faster in
   most v1 rows.
4. **Explain the mechanism, not just the number.** v2 selective is faster
   *because* time is almost all decoding, and decoding follows planned decodes:
   637 vs 10,000 gives about 10×. When a number and a mechanism agree, the claim
   is much stronger than either alone. When they don't agree, as on v1-whole
   where Selective is slightly slower with identical decodes, the honest answer
   is "within noise", not a story.

## 3. Why the memory result is "no difference", and why that's fine

Per query, the engine holds at most 254 KiB of Arrow data, about 10 batches of
reserved capacity. The process sits around 35 MiB, mostly the program, the async
runtime and system libraries. A difference of a few hundred KiB inside 35 MiB is
too small to measure reliably. So the report says the workload is too small,
rather than "memory doesn't matter". Memory becomes measurable when data is
large, which is exactly what streaming decode, the proposed next direction, is
about.

## 4. The extraction question

The roadmap asks whether the engine should get its own repository at this
checkpoint. The report says not now, by listing what a split would cost:
- a public API;
- a crate name and license;
- CI;
- a fixture policy across repositories;
- a history-preserving move.

Against that, there's no consumer. A split is worth doing when someone outside
this repository needs the engine. The report names that and two other triggers.

## 5. Choosing one next direction

The report proposes streaming decode because one change removes three limits at
once:
- decode-on-replan, which 007b worked around in the examples;
- eager whole-scan memory;
- the 1 MiB / 10,000-row caps that block real files.

It also changes the measurement boundaries: decode would move from
`physical_ns` to `execute_ns`. The dataset would then need a schema bump, and it
can show the before and after directly.

**Following the human's edit,** Spark, distributed orchestrators and the
edge/distributed/hybrid modes are named explicitly as future work. They stay
outside this sprint and outside the proposal.

## 6. The test failure that didn't come back

One `cargo test --lib --examples` run reported 82 passed and 1 failed. The command
that ran it printed only a summary, so the failing test's name and message were
lost. Sixteen further runs passed 83 of 83.

The lesson: when a run fails, capture the full output before summarizing. The
retrospective records the failure as open, not as passed. If it recurs, the
captured output becomes a backlog item, because an intermittent test is either a
test bug or a real race.

## 7. What is not established

- Everything in §7 of the report: synthetic data only, one machine, warm cache,
  5 repetitions, and dirty trees.
- The cause of the one unreproduced test failure.
- Acceptance. The human decides on 007d, Sprint 007 and whether to take up the
  proposed next direction.
