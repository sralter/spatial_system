# Lesson 003d — Implement the seeded Rust fixture generator

Created: 2026-12-09T18:57:06Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 003 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — accepted · **Handoff:** “Lesson 003d ready” — granted 2026-12-09

**Requires:** Accepted 003c filtering handoff and the human's 2026-12-09 bundle extension.
**Blocks:** Expanded Sprint 003 final acceptance; no reader work assigned.
**Parent record:** [Bundle](README.md); [backlog](../backlog.md).
**Reference:** [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Working branch / merge target:** `feature/003-exact-filtering` → `main`.
**Ownership:** Human requested generator implementation now as 003d. Agent implements/verifies/documents; human reviews the result and closes the expanded bundle.

## Objective

Generate repeatable trusted Cartesian XYZ/class Arrow batches directly in memory,
without retained dataset files, using ADR 0002's versioned seed/word mapping.

**Done when:** The reusable API, independent golden-prefix checks, batching/error
checks, real filtered-query integration and a runnable example pass; documentation
and teaching walkthrough explain the contract and actual evidence.

## Why this lesson exists

Tests and future Rust consumers can reconstruct a cloud from version/seed/count,
without dataset storage. Hand-authored 003b boundary rows remain independent
correctness fixtures; random inputs do not replace them.

## Context walkthrough — what exists

`src/query.rs` implements accepted filtering; `src/lib.rs` exports query only.
`src/tools/mod.rs` and `src/tools/point_cloud.rs` will expose the generator in the
existing package. `examples/generated_query.rs` will demonstrate generation/query
composition. Cargo.toml/lockfile declare/resolve its one direct RNG dependency.
No repository-maintenance tool, separate crate or file format is needed.

## Approach and alternatives

Use the cached `rand_chacha` 0.9.0 and its re-exported `rand_core` traits. Pin that
implementation for the version-1 corpus; no custom PRNG or distribution machinery.
This is the specifically scoped exception to the bundle's original no-new-
dependencies exclusion. It is already cached/compiled transitively (MIT OR
Apache-2.0, Rust minimum 1.63); no download, system/tool/environment change expected.
Cargo may update only the root dependency edge in the lockfile. Inspect that diff.

Reuse the existing target/cache, offline Cargo, two jobs and 003a storage ceilings:
12 GiB starting free, stop below 3 GiB observed free, 6 GiB target-growth ceiling,
2 GiB cache-expansion ceiling. Preflight ~163.3 GiB free; target 2,931,844 KiB,
registry/cache 212,312 KiB. Builds/examples may write artifacts; no benchmark or
large cloud generation. Examples/tests use small counts.

## Sketches

Planned public interface under `spatial_core::tools::point_cloud`:
`GENERATOR_VERSION`, `PointCloudGenerator::new(seed: u64, point_count: usize)`,
`schema(&self) -> SchemaRef`, and
`next_batch(&mut self, batch_size: usize) -> Result<Option<RecordBatch>>`.
Zero size is a Plan error even when exhausted; successful exhaustion is None.
Allocate columns fallibly before advancing the RNG; reported reserve failures
return ResourcesExhausted and leave the sequence unchanged. Counts/sizes are
caller-controlled; no process-wide memory guarantee. Large allocations can still
exhaust the process under OS overcommit; keep consumer requests bounded.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Add scoped RNG declaration and module exports. | Offline resolution; inspect lockfile for unrelated churn. |
| 2 | Implement ADR mapping, schema and bounded-by-request batching. | Independent seed-0/seed-1 golden prefixes, including seed byte order. |
| 3 | Cover repeatability, prefix/batch independence, schema/ranges, errors and exhaustion. | Small focused tests; RNG buffer boundary crossed. |
| 4 | Compose generated data with real filtered query and add example. | Hand-derived answer from a published reference prefix; existing API/tests intact. |
| 5 | Document usage, versions, limitations and teaching walkthrough. | Scoped checks and actual retrospective; no acceptance inferred from tests. |

## Acceptance criteria

| # | Contract | Verification |
|---|---|---|
| 1 | Version-1 seed/word mapping matches independent values. | Published ChaCha8 256-bit TC1/TC2 prefixes, mapped independently. |
| 2 | Same seed/count gives identical ordered values independent of batches; prefixes stable. | Repeated runs, uneven splits, shorter prefix and distinct seeds. |
| 3 | Required schema, finite quarter-metre grid/class range; no dataset writes. | Array/schema checks and source inspection. |
| 4 | Zero rows retain schema; positive requests exhaust cleanly; zero size fails. | Empty/partial/final batch tests, including errors after exhaustion. |
| 5 | Allocation-capacity failure is explicit and does not consume rows. | Deterministically impossible reserve then valid golden-prefix request. |
| 6 | Generated Arrow data works with filtered query and regressions remain intact. | Real query integration, all library tests, original/filtered/new examples. |
| 7 | Scoped lint/format/docs pass; costs and limits recorded. | Offline Cargo, rustfmt, link/ignore/map/diff checks. |

## Out of scope

LAS/COPC, geography/terrain simulation, configurable distributions, file outputs,
CLI argument parsing, bindings, parallel generation, benchmarks, broad dependency
upgrades or new environment/tool setup. No original-source datasets used.

## Assumptions

ADR 0002's version-1 mapping is the implementation direction authorized by the
003d request. Rust is selected for direct Arrow integration, without comparative
performance claims. Independent reference vectors establish expected values;
never regenerate expected results through the generator under test.

**Label:** **Lesson 003d ready** — implementation/evidence reviewed and human accepts
the added task and expanded Sprint 003, with limitations recorded.
**Status / next action:** Human accepted 003d and the expanded Sprint 003 on
2026-12-09. The [walkthrough](003d_walkthrough.md) and verification evidence remain
the handoff references. No integration action is authorized by acceptance.

## Lesson 003d retrospective (Phase 3 — review)

### Outcome and ownership

The human accepted the completed filtering handoff and explicitly requested the
Rust generator now as 003d within Sprint 003. This amends the original bundle
sequencing/no-new-dependencies exclusion; the expanded bundle remains open.
Agent implemented the ADR 0002 version-1 direction, its public module/API, six
focused tests, a small generated-query demonstration and the
[teaching walkthrough](003d_walkthrough.md). No query implementation or existing
boundary fixture was modified; no dataset files were generated.

### Acceptance rubric

| Criterion | Actual result/evidence |
|---|---|
| 1: Independent version/mapping | `golden_prefixes_match_independent_chacha8_vectors`: explicit 4-row seed-0 and 2-row seed-1 prefixes pass. Expected values came from published ChaCha8/256-bit TC1/TC2 blocks and separate arithmetic, not the generator under test. |
| 2: Stable sequence | `sequence_is_repeatable_batch_independent_and_prefix_stable`: 137 rows, repeated run, uneven 1/7/53/3/remainder batches across RNG buffer boundaries, 19-row prefix and distinct chosen seed all pass. |
| 3: Arrow/value contract | `schema_values_and_grid_follow_the_contract`: declared field names/order/types/nullability, non-null arrays, finite range and quarter-metre grid checked over 1,025 rows in bounded requests. Classes are native UInt8. Source has no dataset/file I/O. |
| 4: Empty/partial/errors | `zero_size_empty_partial_and_exhausted_requests_are_explicit`: zero total rows retain schema, zero size fails before/after exhaustion, requests truncate to remaining rows, repeated exhaustion is None. |
| 5: Capacity/state | `failed_capacity_request_does_not_advance_sequence`: impossible f64 capacity returns ResourcesExhausted; subsequent small request still matches golden prefix. No deliberate machine-memory exhaustion. |
| 6: Integration/regressions | `generated_batches_work_with_real_filtered_query`: seed-0 prefix through real filtering yields 1/71. All 15 prior tests and the 6 new tests pass. Three examples return independently expected results. |
| 7: Tooling/costs | Offline check/test/examples/Clippy and scoped rustfmt pass. Root lockfile adds only the rand_chacha edge; no resolved versions change. Documentation checks and final storage snapshots are below. |

Independent prefix source: [Strombergson test-vector draft, section 3](https://datatracker.ietf.org/doc/html/draft-strombergson-chacha-test-vectors-00#section-3),
ChaCha8 with 256-bit key and zero IV, first blocks of TC1/TC2. This is reference
data from an expired informational draft, not a standard. An independent inline
Python calculation interpreted published bytes with `struct.unpack('<16I', ...)`
(or 8 words for TC2) and integer division by 524,288 then by 4 for coordinates;
class used division by 16,777,216. Seed-0 expected rows are explicit in the test;
seed-1 rows include (-211, 610.75, 832.75), class 234. No expected values were
obtained by invoking the new generator. The walkthrough shows one worked mapping.

### Verification — 2026-12-09

Clean baseline `2529f3f6d53d94416884d48bc9c806ffdd75d2bd` on
`feature/003-exact-filtering`, plus uncommitted 003d generator/export/example,
manifest/root-lockfile edge and documentation changes. Darwin arm64,
rustc 1.98.1, Cargo 1.98.1. Existing DataFusion 56.0.0 and cache/target retained.

Commands run from repository root (Cargo commands write build/check artifacts):

```sh
cargo check --manifest-path rust/spatial-core/Cargo.toml --lib --offline --jobs 2
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example generated_query --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example filtered_query --locked --offline --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --example filtered_query --example generated_query --locked --offline --jobs 2 -- -D warnings
rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/src/lib.rs rust/spatial-core/src/tools/mod.rs rust/spatial-core/src/tools/point_cloud.rs rust/spatial-core/examples/first_query.rs rust/spatial-core/examples/filtered_query.rs rust/spatial-core/examples/generated_query.rs
```

| Check | Observed result |
|---|---|
| Initial offline check | Passed, 15.77 seconds reported by Cargo; intentionally not locked to record the new direct edge. Diff inspected: no version changes or unrelated churn. |
| Library tests | **21 passed, 0 failed** (15 prior + 6 new); build 31.54 seconds, tests 0.13 seconds. |
| generated_query | Exit 0; `generator=chacha8-grid-v1 seed=0 point_count=4`, then `point_count=1 mean_z=71`; build 4.36 seconds. |
| first_query | Exit 0; `point_count=4 mean_z=2`; build 2.92 seconds. |
| filtered_query | Exit 0; `point_count=11 mean_z=1`; build 5.00 seconds. |
| Clippy | Passed with -D warnings; 9.88 seconds, no warnings. |
| rustfmt | Passed, no differences. |

Test/example links emitted the known nonfatal `__eh_frame` compact-unwind warning;
no new Rust/test failures were observed. Local timings are command evidence, not
comparative performance measurements. std feature unification caused rebuilds of
existing transitive artifacts despite no added package versions; cached does not
mean zero build cost. No downloads, new tool/environment, large-cloud generation,
cleanup or changes to system configuration occurred.

Preflight: `df -k .` 171,200,000 KiB available (~163.3 GiB),
`du -sk` target 2,931,844 KiB (~2.80 GiB), registry/cache 212,312 KiB (~0.20 GiB).
Post-check snapshots: 169,600,000 KiB available (~161.7 GiB), target 4,940,292 KiB
(~4.71 GiB), registry/cache unchanged. Target growth 2,008,448 KiB (~1.92 GiB),
inside the retained 6 GiB growth ceiling; observed free space above the 3 GiB stop
and registry growth below 2 GiB. Two build jobs and the 12 GiB starting allowance
were retained. Snapshots are not continuous memory/disk enforcement.

Documentation verification passed for 153 local file-link targets and 17 heading/
explicit anchors across 13 documents. `git check-ignore` confirmed the new task,
walkthrough, source module and example are visible, while an unrelated bundle
artifact remains ignored. Trailing-whitespace/EOF checks and `git diff --check`
passed. The lesson index table was inspected and its new row kept in the same
table. `tools/.venv/bin/python tools/repo_map.py` refreshed the navigation map;
`tools/.venv/bin/python tools/repo_map.py --check` passed for the final tree.

### Limits and final review

Generator version fixes ordered values, not file encodings, geographic meaning,
realistic LiDAR distributions or cross-language output. Count/batch requests are
caller-budgeted; fallible reservation cannot guarantee recovery from OS overcommit
or enforce process memory. Source performs O(N) work and O(B) batch storage;
accumulating batches for MemTable still uses O(N) input memory. Other platforms,
optimized/unwind performance and large-cloud behavior remain unverified. The
original hand-authored boundary cases remain the independent query oracle.

003a–003c are accepted for their prior scope. Agent-side 003d is implemented and
verified; human acceptance of this concrete result and expanded Sprint 003 is
pending. No “Lesson 003d ready” label, commit, push, merge, reader work or later
sprint execution is granted by tests or this checkpoint.


### Final human acceptance — 2026-12-09

The human explicitly stated, “I approve sprint 003.” This accepts 003d and the
expanded bundle, including its recorded limitations. “Lesson 003d ready” is granted;
all four lessons are accepted. The prior pending-review wording describes the
original handoff and is superseded by this explicit acceptance.

Accepted source is present at `d05055fdd96f62f936abc415759061b62d869af6`; the earlier 003d checks
record 21 passing tests, all three examples and scoped Clippy/formatting. Those
checks were not rerun during this documentation-only closeout/planning pass.
Acceptance does not authorize a commit, push, merge or future implementation.
The human separately requested drafting 004–007 and approved the planning-branch
exception recorded in the parent roadmap/new bundle overviews.
