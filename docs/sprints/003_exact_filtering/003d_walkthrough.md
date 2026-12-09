# Lesson 003d walkthrough — Regenerate point clouds from a seed

Created: 2026-12-09T18:57:06Z
Last updated: 2026-12-09T19:04:22Z

The human accepted the filtering handoff and asked to add generator implementation
as 003d within Sprint 003. This is the teaching companion for that delegated work.
The [task retrospective](003d_seeded_fixture_generator.md#lesson-003d-retrospective-phase-3--review)
records executed checks and costs; [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md)
owns the durable version/mapping contract. Implementation and expanded-bundle
human acceptance remain separate.

Source context: clean baseline `2529f3f6d53d94416884d48bc9c806ffdd75d2bd` on
`feature/003-exact-filtering`, plus these uncommitted 003d code/example/dependency/doc
changes. Inspection and verification vintage: 2026-12-09. This task does not change
`query.rs` or its hand-authored correctness fixtures.

## 1. What changed and where to read

Previously, reusable generation existed only as a proposal; examples constructed
specific rows themselves. Now a caller can select a seed and total row count,
request Arrow batches and recreate the same ordered values later. Nothing needs
to be written to a dataset file. The hand-authored face/corner/duplicate tests
remain valuable because random inputs cannot guarantee those cases.

| File | Responsibility |
|---|---|
| [src/tools/point_cloud.rs](../../../rust/spatial-core/src/tools/point_cloud.rs) | Version constant, generator state, schema, batch allocation/mapping, six focused tests. |
| [src/tools/mod.rs](../../../rust/spatial-core/src/tools/mod.rs) and [src/lib.rs](../../../rust/spatial-core/src/lib.rs) | Export `spatial_core::tools::point_cloud` for Rust consumers. |
| [examples/generated_query.rs](../../../rust/spatial-core/examples/generated_query.rs) | Generate four rows in two batches, pass them through the real filtered query, print identity/result. |
| [Cargo.toml](../../../rust/spatial-core/Cargo.toml) / Cargo.lock | Declare the pinned RNG already resolved transitively; preserve other versions. |
| [Component README](../../../rust/spatial-core/README.md#seeded-point-cloud-generator) | API usage, exact commands, expected outputs and limits. |

The module is inside the existing Rust package; repository-maintenance `tools/`
and coursework are unrelated. There is no extra crate, environment, file format,
Python process, command parser or generic fixture framework.

## 2. A generator is state that advances deliberately

The public API is small:

```rust
let mut generator = PointCloudGenerator::new(42, 1_000);
let schema = generator.schema();
while let Some(batch) = generator.next_batch(128)? {
    // Consume this batch.
}
```

This is a usage excerpt inside a compatible Result-returning function. `mut`
permits state changes. `next_batch(&mut self, ...)` temporarily borrows the
generator exclusively; it advances the RNG and decreases the remaining row count.
`schema(&self)` only borrows immutably and returns an `Arc` clone, sharing schema
ownership rather than cloning all its fields each time.

The return type `Result<Option<RecordBatch>>` separates three outcomes:

- `Ok(Some(batch))`: successfully generated rows.
- `Ok(None)`: successfully exhausted, with no additional batch.
- `Err(error)`: invalid batch size or a reported allocation/construction failure.

The `?` propagates an error; `while let Some(...)` continues only when a batch is
present. An empty cloud remains a valid typed input: its schema is available even
though its first positive request returns None. A zero-size request is always an
error, preventing a caller from repeatedly receiving a zero-row batch without
making progress. Batch size larger than the remaining count produces just the
remaining rows.

The generator has no async methods or runtime. Only the example's downstream SQL
query needs Tokio. This keeps data construction usable in ordinary synchronous
Rust consumers too.

## 3. A seed is only one part of reproducibility

The constructor performs this actual seed encoding:

```rust
let mut key = [0; 32];
key[..8].copy_from_slice(&seed.to_le_bytes());
```

The u64's eight little-endian bytes occupy the first eight positions; the other
24 remain zero. `ChaCha8Rng::from_seed(key)` starts the specified generator at its
default stream/position zero. This explicitly fixes the encoding rather than
relying on an unspecified seed-expansion algorithm.

For each row, the implementation consumes four successive u32 words: X, Y, Z,
then class. Each coordinate uses:

```rust
f64::from(word >> 19) / 4.0 - 1024.0
```

`>> 19` discards the lower 19 bits, leaving a number from 0 through 8191. Dividing
by four gives quarter units; subtracting 1024 centres the finite grid at the chosen
synthetic metre scale. These integers and binary fractions are exactly representable
as Float64. Class takes the fourth word's upper eight bits, giving 0..=255.
No LAS label meaning, classification flags or geographic CRS is implied.

All three coordinate vectors are filled in XYZ order before drawing class. Moving
that draw or resetting the RNG for every batch would change the corpus. Keeping
one RNG state across requests makes one batch of 137 identical in ordered values
to uneven requests of 1, 7, 53, 3 and 100 (the final request returns 73).
The tests cross the RNG's internal buffering boundaries too.

`GENERATOR_VERSION = "chacha8-grid-v1"` identifies this contract. Record version,
algorithm/dependency version, seed and total row count. Batch size only controls
grouping. A shorter run shares the longer run's prefix. If future work changes
the algorithm or mapping, introduce another version rather than silently changing
what an existing identity reconstructs. Arrow/file serialization bytes are not
part of that ordered-value promise.

## 4. Independent expectations rather than circular tests

The seed-0 and seed-1 prefixes come from ChaCha8, 256-bit-key, zero-IV blocks in
TC1/TC2 of [Strombergson's test-vector draft](https://datatracker.ietf.org/doc/html/draft-strombergson-chacha-test-vectors-00#section-3).
This is reference data in an expired informational draft, not an IETF standard.
The expected points were calculated separately by interpreting its bytes as
little-endian words and applying integer division/quarter-metre arithmetic.
They were not copied from the generator's output.

For example, the first seed-0 word is `0x2fef003e`. Its top 13 bits give 1533;
`1533 / 4 - 1024 = -640.75`. The test stores the resulting explicit point values.
Seed 1's expected values additionally distinguish little-endian seed placement
from placing its nonzero byte at the opposite end.

The four independently derived seed-0 records contain one with class 30 at
`(536.25, -548.25, 71)`. The demonstration selects X `[500,600]`, Y `[-600,-500]`,
Z `[0,100]`, class 30. Only that row matches: count 1, mean Z 71. Both the real
query integration test and example use this independently reasoned result.
The example prints the generator identity as well as the aggregate.

Other tests check repeated runs, different chosen seeds, prefix stability, uneven
batching, schema/types/nullability, coordinate range/grid, zero rows, invalid zero
size, partial/final batches and stable exhaustion. Original boundary tests still
establish the query's inclusivity and duplicate semantics. Success on generated
inputs does not independently re-prove every filtering rule.

## 5. Allocation and failures without hidden progress

Every coordinate column and the class column reserves capacity before random words
are consumed. `try_reserve_exact` reports impossible capacity or allocator errors;
the helper maps them to ResourcesExhausted. If a reserve fails, temporary vectors
drop and the generator's RNG/remaining state is untouched, so a smaller request
can resume the same sequence.

The capacity test sets the total count to `usize::MAX` and requests that impossible
many f64 values. Capacity arithmetic rejects it without constructing a huge cloud;
a subsequent four-row request must still equal the seed-0 golden prefix.
This tests an explicit failure path without deliberately exhausting the machine.

Actual filling is O(N) total work and O(B) storage for a batch of B rows. Allocation
checks cannot guarantee recovery from OS overcommit/process OOM. Callers must use
bounded sizes; collecting every batch into a Vec for MemTable still needs O(N)
input memory. The example collects only four rows. The generator creates no files,
threads, runtime or process-wide memory enforcement.

## 6. Reuse the installed RNG and keep evidence scoped

`rand_chacha` was already present in Cargo.lock/cache through other dependencies.
Direct code needs a direct declaration, so 003d adds one, pinned to 0.9.0 to freeze
the implementation behind version 1. Its public `rand_core` re-export supplies
`RngCore` and `SeedableRng`; no separate direct RNG dependency is necessary.
Installed [primary source](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_chacha-0.9.0/src/lib.rs:92)
shows those exports. The lockfile diff adds only the root package edge; normal std
feature unification nevertheless rebuilt some existing transitive artifacts.
No package download or new tool/environment was needed.

The task retrospective records all actual scoped Cargo commands, test counts,
example output, Clippy/format results and storage snapshots. Existing nonfatal
macOS unwind-table linker warnings remain. No performance benchmark, realistic
LiDAR simulation, external-reader integration or other-platform claim is made.
Rust was selected for direct Arrow integration, not a measured speed win over
Python. Review of this concrete implementation precedes expanded Sprint 003
acceptance and any separately authorized integration.
