# ADR 0002 — Versioned, seeded Rust point-cloud fixture generator

Created: 2026-12-09T17:13:36Z
Last updated: 2026-12-09T17:18:01Z

**Status:** Proposed — persisted design; implementation not assigned.
**Context revision:** `b775b2d47de11fbd67ec38383a2f01aff9d4fd97`.
**Implementation revision:** Not applicable; no generator code exists.

## Context and provenance

The human requested repeatable synthetic point clouds without storing fixture
files, chose design only during 003a on 2026-12-09, and then explicitly requested
that the design be persisted during 003c. The original design was recorded in
[003a](../sprints/003_exact_filtering/003a_contract_and_fixture.md#seeded-generator-design-future-implementation).
This record carries that proposal forward as its authoritative home; persistence
does not authorize implementation or finalize the public API/dependency choices.
The context revision contains the implemented filtering baseline, not this new
uncommitted decision record or future generator implementation.

The implemented [Spatial Core](../../rust/spatial-core/README.md) consumes trusted
in-memory Arrow batches. Its small hand-authored boundary fixture already rebuilds
from code without dataset files. A generator would provide additional varied inputs
for later components, while preserving independently reasoned boundary tests.

## Proposed decision and rationale

Prefer Rust for this first generator because consumers already accept Arrow
batches in Rust. This avoids a second runtime, serialization and a Python/Arrow
boundary. No comparative speed benchmark was run; this is an integration choice,
not a claim that Python is always slower.

Proposed home: `rust/spatial-core/src/tools/point_cloud.rs`, exported through
`src/tools/mod.rs` and `pub mod tools` in `src/lib.rs`. This is reusable library
code in the existing package, separate from repository-maintenance `tools/`.
Do not create these modules until implementation is assigned. Other Rust
components could import `spatial_core::tools::point_cloud`; cross-language access
is not part of this proposal.

## Version-1 data and lifecycle contract

Construct a generator with `seed: u64` and `point_count: usize`. Expose its schema
independently of whether it has rows. Produce Arrow batches on explicit requests
of a positive batch size, returning no further batch after exhaustion. Reject a
zero batch size explicitly, including when empty/exhausted. Keep one RNG state
across requests; do not reset it per batch. Exact public method names and error
representation are settled in the implementation assignment.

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

No generator checks have run. Existing filtering tests establish neither RNG
correctness nor generator reproducibility.

## Dependencies, resource assumptions and consequences

`rand_chacha` 0.9.0 and `rand_core` 0.9.5 occur transitively in Cargo.lock and
were present in the inspected local cache during 003a. They are not declared
as direct Spatial Core dependencies. Future implementation must declare needed
direct dependencies/imports and agree on the exception to Sprint 003's
no-new-dependencies scope. Recheck versions/cache availability then; no manifest,
lockfile, package, environment or system-tool change is made by this record.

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

The [backlog](../sprints/backlog.md) tracks the next bounded action: after Sprint
003 final acceptance, scope generator implementation before external-reader work
(proposed sequencing). Confirm this contract, exact API/dependencies, golden-vector
basis and resource limits in that assignment. Do not reserve a sprint number,
create placeholder modules or begin implementation merely because this record
exists. Record human acceptance here when obtained; record the implementation
revision when one exists.
