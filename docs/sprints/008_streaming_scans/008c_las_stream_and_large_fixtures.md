# Lesson 008c — LAS stream, lifted caps and 10M-point fixtures

Created: 2026-12-20T18:26:02Z
Last updated: 2026-12-22T23:22:16Z

> **Sprint:** 008 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — assignment (draft; refresh after 008a/008b) · **Handoff:** “Lesson 008c ready”

**Requires:** Explicit acceptance of 008b.
**Blocks:** 008d.
**Parent record:** [Bundle overview](README.md).
**Reference:** [reader.rs](../../../rust/spatial-core/src/reader.rs), [source.rs](../../../rust/spatial-core/src/source.rs), [copc_fixture_v2.rs](../../../rust/spatial-core/src/tools/copc_fixture_v2.rs), [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md), [data rules](../../../.rules/pipeline_io.mdc).
**Working branch / merge target:** `feature/008-streaming-copc-decode` → `main`.
**Ownership:** Human by default; not yet assigned or delegated.

## Objective

Three things, in this order:
1. **LAS streams too.** The LAS path uses 008b's machinery. A partition is a range
   of record indices; each reads its range from its own file handle.
2. **Caps lifted.** Remove the 1 MiB source caps (`reader.rs`, `copc.rs`) and the
   10,000-row / 1 MiB Arrow caps (`source.rs`). Keep the contract's in-flight
   bound and hierarchy cap.
3. **10M fixtures.** Write COPC fixture v3 and a LAS fixture from **the same
   10,000,000 generator rows**, each with its oracle answers.

**Done when:**
1. LAS queries decode only during execution through the same `PointScanExec`
   (record-range partitions, C3), with exact answers on the existing LAS fixture
   and in tests, and the same failure-case tests as COPC. The LAS
   check-before-allocate rule (C4) is enforced.
2. No source-size or materialized-row cap remains. A test with a low in-flight
   setting shows memory stays bounded while more rows than the old cap stream.
3. `data/raw/synthetic_copc/v3/<run>/` and `data/raw/synthetic_las/v2/<run>/`
   (names to confirm in 008a) exist, written by examples, never by tests.
4. Both files give the same oracle answer for every v3 case, and both are read back
   and checked against the oracle before being published (the `.partial` → final
   rename pattern).

## Why this lesson exists

Streaming COPC alone still leaves LAS capped, and the caps can't go until both
paths are bounded. The 10M fixtures are what make a memory claim measurable in
008d. Matching rows let LAS full scans and COPC selective scans be compared on
identical data.

## Context walkthrough — what exists

| Piece | Today | Note |
|---|---|---|
| `LocalPointReader` | Synchronous, non-Send decoder; source ≤ 1 MiB | Create it inside the blocking thread, as in 008b |
| LAS layout | Format 6, 30-byte records, no EVLRs | Record *i* is at `offset_to_point_data + 30 × i`, so ranges seek directly |
| Fixture writers | v1/v2 via `write_recipe` (`.partial`, verify, rename) | v3 reuses it; the LAS writer needs the same publish pattern |
| Generator | `PointCloudGenerator`, seeded, batched | `rows()` builds a `Vec`: 10M × 32 B ≈ 320 MB. Stream instead |
| copc-rs writer | `write(points, num_points)`; ≥ max+min points uses *stochastic* placement with `fastrand` | **Decided 2026-12-21: seed it.** Call `fastrand::seed(SEED)` on the writing thread (fastrand 2.5.0, already locked); a test writes twice and compares node membership. File bytes still differ, because chunk order follows a `HashMap` |

## Unknowns to measure, not assume

- **Write cost:** copc-rs's writer time and memory at 10M points. It buffers open
  chunks in a `HashMap` of `Cursor<Vec<u8>>`.
- **Actual sizes:** COPC is estimated at ~75 MB from v2's ratio; LAS is
  ~300 MB (30 B × 10M plus header).
- **Node count:** ~40,000 if the recipe keeps 250 points per node. 008a or this
  lesson chooses the recipe.
- **Fixture-write time:** this decides whether a fixture is written once and
  retained (expected) or rewritten per sweep.

Stop and report, rather than push on, if writing needs more than a few GiB of RAM
or the fixtures would exceed about 1 GiB combined.

## Approach

1. LAS partitions plus stream; LAS tests mirror 008b's failure tests.
2. Remove the caps. Add the large-stream test with a low in-flight setting.
3. Streamed generator rows and the streamed oracle (count, exact z sum, and the
   C10 fingerprint). The fingerprint itself is verified on v2 in 008b.
4. Write v3 COPC, read back, verify, publish. Then the LAS file from the same rows.
5. Record sizes, write times, and the oracle answers for each v3 case.

## Sketch

The fingerprint is fixed by contract C10. The remaining hard part is keeping the
generator streamed end to end, so a 10M-row write never holds all rows. Recipe
and directory names are chosen at kickoff.

## Subtasks (Phase 2 checklist)

| # | Change | Tests / evidence |
|---|---|---|
| 1 | LAS partition planning and stream | Exact answers; cancel, `LIMIT`, file change |
| 2 | Remove caps; keep in-flight and hierarchy bounds | Large stream under a low bound |
| 3 | Streamed generator and oracle | Fingerprint agrees with the multiset on v2 |
| 4 | Fixture v3 COPC example + LAS example | Retained runs, layout, oracle lines |
| 5 | Runner accepts LAS sources (schema 3 `source_format`) | Runner tests |
| 6 | Docs: spatial-core README, data layout | Review |

## Acceptance criteria

| # | Behaviour | Verification |
|---|---|---|
| 1 | LAS exact and streaming | Tests on the existing LAS fixture and small generated files |
| 2 | No caps; memory bounded | Low-bound test; no cap constants remain (search) |
| 3 | Same rows in both 10M files | Both match the same oracle answers |
| 4 | Fixtures only from examples | Test suite writes nothing above v2's size |
| 5 | Sizes and costs recorded | Retrospective |

## Out of scope

Measurement sweeps and the report (008d); LAZ-compressed LAS; other formats;
multi-page hierarchies, which a 10M copc-rs write shouldn't produce because its
writer emits one page. Check this in the layout.

## Assumptions

- **Decided:** 10M points, same rows in both files, ~375 MB under `data/`; a seeded
  writer; fixtures never committed to Git.
- **Proposed:** names and recipe. The fingerprint is decided (C10).
- **Unverified:** writer cost and repeatability.

**Label:** **Lesson 008c ready**: both formats stream without caps, the 10M
fixtures exist with verified oracle answers, and the human has accepted it.
**Status / next action:** Draft; waiting on 008b.

## Lesson 008c retrospective (Phase 3 — review)

**Not started.**
