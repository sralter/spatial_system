# ADR 0002 — Versioned, seeded Rust point-cloud fixture generator

Created: 2026-12-09T17:13:36Z
Last updated: 2026-12-09T19:39:23Z

**Status:** Accepted — implemented in 003d; human accepted expanded Sprint 003 on 2026-12-09.
**Context revision:** `b775b2d47de11fbd67ec38383a2f01aff9d4fd97`.
**Implementation revision:** `d05055fdd96f62f936abc415759061b62d869af6` contains the accepted
003d generator. Earlier execution evidence/dirty-state context remains in the
[003d retrospective](../sprints/003_exact_filtering/003d_seeded_fixture_generator.md).

## Context and provenance

The human requested repeatable synthetic point clouds without storing fixture
files, chose design only during 003a on 2026-12-09, and then explicitly requested
that the design be persisted during 003c. The original design was recorded in
[003a](../sprints/003_exact_filtering/003a_contract_and_fixture.md#seeded-generator-design-future-implementation).
This record carries the design forward as its authoritative home. Persistence
alone did not authorize implementation; the subsequent 003d assignment below
does. The original context revision identifies the filtering baseline inspected
while forming the design; the later 003d assessment context and accepted
implementation revision are distinguished above.

The implemented [Spatial Core](../../rust/spatial-core/README.md) consumes trusted
in-memory Arrow batches. Its small hand-authored boundary fixture already rebuilds
from code without dataset files. The generator provides additional varied inputs
for later components, while preserving independently reasoned boundary tests.

## Decision and rationale

Prefer Rust for this first generator because consumers already accept Arrow
batches in Rust. This avoids a second runtime, serialization and a Python/Arrow
boundary. No comparative speed benchmark was run; this is an integration choice,
not a claim that Python is always slower.

Implementation home: `rust/spatial-core/src/tools/point_cloud.rs`, exported through
`src/tools/mod.rs` and `pub mod tools` in `src/lib.rs`. This is reusable library
code in the existing package, separate from repository-maintenance `tools/`.
003d implements these modules; other Rust components can import `spatial_core::tools::point_cloud`; cross-language access
is outside this decision.

## Version-1 data and lifecycle contract

Construct a generator with `seed: u64` and `point_count: usize`. Expose its schema
independently of whether it has rows. Produce Arrow batches on explicit requests
of a positive batch size, returning no further batch after exhaustion. Reject a
zero batch size explicitly, including when empty/exhausted. Keep one RNG state
across requests; do not reset it per batch. 003d selects `PointCloudGenerator::new(seed, point_count)`, `schema(&self)` and
`next_batch(&mut self, batch_size) -> Result<Option<RecordBatch>>` under the
existing package’s `tools::point_cloud` module. Zero size is a DataFusion Plan
error, exhaustion is None, and column reserve failures are ResourcesExhausted
before random words/remaining rows are consumed. The human accepted this concrete implementation with Sprint 003 on 2026-12-09.

Emit exactly four non-null fields, in order: `x`, `y`, `z` as Float64, followed
by `classification` as UInt8. Coordinates represent synthetic Cartesian metres,
without geographic CRS, scale/offset encoding or LAS class semantics. No global
RNG, runtime, file writes, CLI, configurable terrain model or concurrency layer.

## Reproducibility invariants

- Use named `ChaCha8Rng` from the inspected `rand_chacha` 0.9.0 implementation.
  Form its 32-byte seed with the u64's eight little-endian bytes followed by
  24 zero bytes. Start at default stream/position; do not use an unspecified
  default RNG or OS entropy.
- Consume exactly four successive `next_u32()` words per row, ordered X, Y, Z,
  classification. Map each coordinate word with
  `f64::from(word >> 19) / 4.0 - 1024.0`; map classification from the fourth
  word's upper eight bits.
- The coordinate grid is `[-1024, 1023.75]` at quarter-metre spacing. Bounded
  integers and binary fractions are exactly representable as Float64; rows are
  finite and non-null. For example, upper bits 4097 map to 0.25 metres.
- Reproducible identity is generator version + algorithm/dependency version +
  seed + row count. Batch size changes layout, not ordered values. A shorter
  run is the prefix of a longer run with the same seed/version.
- Preserve version-1 sequences when evolving mappings; introduce a new version
  instead of silently changing existing output. Promise identical ordered values,
  not byte-identical hypothetical file encodings or cross-language equivalence.

## Verification required before implementation acceptance

1. Freeze a small reviewed golden prefix using an independent basis, such as
   published/installed ChaCha test vectors plus independently checked mapping
   arithmetic. Do not generate expected vectors through the generator under test.
2. Repeat the same version/seed/count exactly; compare selected distinct seeds.
3. Check prefix stability and row equality across one batch versus uneven batches.
4. Check schema/types/nullability, finite values, coordinate range/grid and class
   range; include zero rows and zero batch-size rejection.
5. Exercise the generator's Arrow output against the accepted query API, while
   keeping the hand-derived boundary/asymmetric fixtures as the correctness oracle.

Original design status: no generator checks had run. Actual generator execution
evidence now belongs to the [003d retrospective](../sprints/003_exact_filtering/003d_seeded_fixture_generator.md#lesson-003d-retrospective-phase-3--review);
filtering tests alone remain insufficient to establish RNG mapping correctness.

## Dependencies, resource assumptions and consequences

`rand_chacha` 0.9.0 and `rand_core` 0.9.5 occur transitively in Cargo.lock and
were present in the inspected local cache during 003a. They were not declared
as direct Spatial Core dependencies at design time. 003d declares the required
direct dependency under its explicit bundle-scope amendment below. No version
upgrade, new environment or system-tool change is included.

Generation requires O(N) work and O(B) memory for a batch of B rows (bounded by
remaining rows). Accumulating returned batches for the existing MemTable still
requires O(N) input memory. This is an algorithmic design expectation, not a
measured speed or memory result. Choose small explicit counts and batch sizes
in the future assignment and retain agreed build/cache/resource ceilings.
Allocation limits for unusually large requests need that assignment's decision;
this proposal does not promise process-wide memory enforcement.

Version source code, schema, generator identity and seed parameters; generated
rows need not be retained. If a future caller deliberately saves datasets, use
ignored `data/` locations with explicit run identities and preservation rules
under [pipeline I/O](../../.rules/pipeline_io.mdc). This design does not authorize
retained datasets, Git fixture exceptions or uploads.

## Alternatives and limits

Python remains an option for future analysis consumers; it would add a runtime
and a serialization/language boundary for the current Rust Arrow consumer.
No Rust-versus-Python benchmark was performed. Storing dataset fixtures is
unnecessary for these regenerated inputs. Hand-authored code rows remain best
for guaranteed faces, duplicates, rare codes and independent arithmetic.
An unspecified default RNG or mapping through changing distribution APIs would
leave sequence stability less explicit than the named algorithm/raw-word mapping.

This generator is not a LAS/COPC writer, physical LiDAR simulator, geographic
model, statistical-quality certification or performance benchmark. Random points
alone do not guarantee important boundaries. Revisit the grid, distribution,
class mapping or language choice when a concrete consumer requires different
units/CRS, realistic geometry, controlled selectivity, parallel generation or
interoperability. Version any change affecting the sequence.

## Evidence and next action

Installed primary source inspected in 003a:
[rand_chacha reproducibility documentation](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_chacha-0.9.0/src/lib.rs:20)
and [seed/word implementation](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_chacha-0.9.0/src/chacha.rs:99).
These are source evidence, not executed generator results.

Original proposed sequencing was a separate assignment after filtering closeout.
The human superseded it with the 003d extension below. The
[backlog](../sprints/backlog.md) now tracks implementation/review of that task;
no placeholder packages or later reader work are implied.

## Assignment amendment — 2026-12-09

The human accepted the 003c filtering handoff and requested implementing this
generator now as 003d in the same bundle. That instruction accepts this design
direction and supersedes the proposed after-closeout/separate-task sequencing
above. The [003d task](../sprints/003_exact_filtering/003d_seeded_fixture_generator.md)
owns execution/results and final bundle review. Original design context and
uncertainty above remain historical evidence where labeled.

003d declares only direct `rand_chacha = "=0.9.0"` (normal default std support),
using its public `rand_core` trait re-export; no separate direct rand/rand_core
package is needed. The exact pin freezes the implementation behind version 1.
Offline resolution added only the root lockfile edge; existing resolved versions
were retained. Source/license compatibility was inspected, without an independent
security audit or performance claim. Allocation requests remain caller-budgeted;
fallible reserve handles reported capacity/allocation errors but cannot guarantee
recovery from OS overcommit/process OOM. No global allocation cap or file output
is introduced.

Independent prefix basis: ChaCha8, 256-bit key, zero IV, block 1 in TC1 (zero key)
and TC2 (key byte 0 = 1) of
[Strombergson's published test-vector draft](https://datatracker.ietf.org/doc/html/draft-strombergson-chacha-test-vectors-00#section-3).
This is an expired informational draft used as reference data, not an IETF standard.
The point prefixes were calculated separately from its little-endian words with
integer division and quarter-metre arithmetic, not obtained from the generator.


## Implementation acceptance — 2026-12-09

The human explicitly approved Sprint 003 after the 003d implementation handoff.
The accepted generator’s evidence is retained in its task record; no generator
behavior or version mapping changed during this acceptance/planning update.
