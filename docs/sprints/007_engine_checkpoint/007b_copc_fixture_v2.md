# Lesson 007b — A seeded 10,000-point COPC fixture with an independent oracle

Created: 2026-12-19T19:46:31Z
Last updated: 2026-12-19T20:25:57Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — accepted by the human on 2026-12-19 · **Handoff:** “Lesson 007b ready” — **granted 2026-12-19**

**Requires:** Accepted 007a (2026-12-19), including the lesson split that created
this lesson.
**Blocks:** 007c (runner) until explicit acceptance.
**Parent record:** [Bundle overview](README.md); [007a contract §1](007a_measurement_contract.md#1-workload-and-independent-references).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc), [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md), [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md).
**Working branch / merge target:** `feature/007-engine-checkpoint` → `main`.
**Ownership:** Delegated to the agent on 2026-12-19 with a waived human attempt.
Teaching companion: [007b_walkthrough.md](007b_walkthrough.md).

## Objective

Deliver fixture v2 as specified in the contract. It must be big enough that the
selective scan has real work to skip, with expected answers that don't depend on
the code being measured.

**Done when:**
- `tools::copc_fixture_v2` writes the fixture, refusing to publish it unless
  copc-rs, an independent las 0.11 decode and `open_copc` all agree with the recipe;
- library tests show that SQL answers in both modes equal the oracle exactly, and
  that Selective plans fewer decodes on the bounded cases;
- one retained fixture run exists under `data/raw/synthetic_copc/v2/`.

## Context walkthrough — what exists

| Piece | Delivered by | Role here |
|---|---|---|
| `PointCloudGenerator` (`chacha8-grid-v1`) | 003d, [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md) | Rows: quarter-metre XYZ in [-1024, 1023.75], classes 0–255 |
| `copc_fixture::write_fixture` | 006a/006b | Write, read back, check node containment, publish by rename |
| `LocalPointTable::open_copc` | 006b | Rejects multi-page, oversized or non-format-6 input |
| las 0.11 + laz | 006a | Independent decoder |

## Approach

- **Reuse, don't copy.** v1's writer becomes a crate-private
  `copc_fixture::write_recipe` with two callbacks: `verify` sees the unpublished
  file and its rows, and `describe` labels each node's rows. v1 and v2 differ only
  in those callbacks and their constants. v1's output is unchanged, except that its
  layout line now names the row source.
- **Recipe v2:**
  - rows: `chacha8-grid-v1`, seed 7, 10,000 points, offsets 0;
  - copc-rs greedy fill with node sizes 1/250;
  - class 12 written as 1 (contract §1).
- **Oracle:** `CASES` pairs each SQL clause with a plain Rust predicate.
  - `expected` filters the generator rows;
  - `count_and_mean_z` gives exact counts and means;
  - `same_multiset` compares sorted rows in O(n log n).
- **Retained run:** `write_copc_fixture_v2` writes once into a new run directory.
  An existing directory is never overwritten.

Alternatives not taken:
- **Copying v1's writer:** two copies would drift.
- **las 0.11's own COPC reader:** las 0.11 also ships a `CopcReader`. It isn't
  needed here, because the full-file decode is the independent check.

## Subtasks (Phase 2 checklist)

| # | Task | Evidence |
|---|---|---|
| 1 | Shared writer refactor; v1 unchanged | Existing v1 tests pass |
| 2 | Recipe v2 rows and class mapping | Rows repeat; only class 12 differs; grid exact |
| 3 | Oracle helpers and cases | Multiset/mean tests; cases select proper subsets |
| 4 | Write-time checks | Fixture under 1 MiB, multi-level, single page, independent decode equal |
| 5 | SQL agreement in both modes | Exact rows/count/mean; Selective plans fewer on bounded cases |
| 6 | One retained run | `data/raw/synthetic_copc/v2/<run>/` plus `layout.txt` |
| 7 | Remove double planning (human request) | Examples execute the plan they built |

## Acceptance criteria

- Fixture v2 matches contract §1.
- Every check passes and the commands that ran are recorded.
- The retained run's layout is described.
- Disk growth stays inside the envelope.
- Human acceptance of this lesson is required before 007c.

## Out of scope

- Engine timing hooks, the runner, `libc` and release builds (007c).
- Multi-page hierarchies, class-12 and flag semantics, and lazy decode. These are
  backlog items.

## Lesson 007b retrospective (Phase 3 — review)

**Implemented 2026-12-19 (agent, delegated). Accepted by the human on 2026-12-19,** together with the assignment of 007c (attempt waived). Teaching
companion: [007b_walkthrough.md](007b_walkthrough.md).

**Delivered:**
- `copc_fixture::write_recipe`, the shared writer;
- `tools::copc_fixture_v2`: recipe, `CASES`, `expected`, `count_and_mean_z`,
  `same_multiset`, `independent_decode` and `write_fixture`, with 5 tests;
- the `write_copc_fixture_v2` example;
- the double-plan fix in `copc_query_evidence` and `probe_filter_pushdown`;
- backlog items for multi-page hierarchies and class-12/flag semantics, plus a
  lazy-decode note on the existing engine-readiness item.

**Retained run:** `data/raw/synthetic_copc/v2/20261219T195342Z-007b-93d9f5b2/`
(74,310-byte fixture). It has 73 nodes: root 250, level 1 8 × 250, level 2 64
nodes totalling 7,750. Oracle row counts: small 88, octant 1,144, slab 1,274,
whole 10,000, class 4,991. A rerun in a throwaway directory reproduced rows,
node membership and layout except chunk offsets. The throwaway was deleted.

**Verification**, all `--locked --offline --jobs 2` from `rust/spatial-core`, on
2026-12-19:

| Check | Result |
|---|---|
| `cargo test --lib` (first build from empty `target/`: 108 s real) | First build failed: `is_null` needed the `Array` trait import. After the fix, 75 passed (70 existing + 5 new) |
| `cargo test --lib --examples` | 75 + 3 example tests passed |
| `cargo clippy --lib --tests` + the 4 touched examples, `-D warnings` | Clean |
| `rustfmt --edition 2024 --check` on the 8 changed Rust files | Clean, after applying rustfmt |
| `copc_query_evidence` on the v1 run `20261215T220546Z-006a-4257fb06` | All 19 cases PASS |
| `probe_filter_pushdown` | All checks passed; one scan per query |

**Resources:**
- `target/` grew from empty to 3.2 GiB, debug only. 125 GiB free.
- No download; the lockfile is unchanged.
- **Risk for 007c:** about 2.8 GiB of the 6 GiB ceiling remains for the release
  build. Options are deciding at 007c kickoff, cleaning the debug tree before the
  release build, or a ceiling change.

**Differences from the contract:**
- v1's layout line gains `source=`.
- The writer example also prints the oracle's answers.
- The double-plan fix was added here at the human's request.

**Not established:** per-case Selective planned decodes on the retained file
(tests only assert fewer), and any timing or memory.

**Next:** the human reviews 007b and accepts it or asks for changes. 007c needs
its own assignment.
