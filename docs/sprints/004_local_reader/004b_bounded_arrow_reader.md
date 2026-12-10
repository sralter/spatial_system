# Lesson 004b — Decode owned Arrow batches without losing rows

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-10T16:23:08Z

> **Sprint:** 004 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — human-accepted · **Handoff:** “Lesson 004b ready” — granted 2026-12-10

**Requires:** Explicit human acceptance of 004a.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / target:** `feature/004-local-reader` → `main`.
**Ownership:** Human accepted 004a and explicitly delegated 004b on 2026-12-09. Agent implements this bounded reader/test task and teaching companion; human reviews the result. 004c was separately assigned on 2026-12-10.

## Objective

Implement only the accepted reader-to-Arrow boundary and its basic row/batch tests.
Keep the synchronous reader usable without SQL or a Tokio runtime.

**Done when:** Accepted fixture rows decode once, remain owned after reader buffers
advance, preserve duplicates and arrive in bounded batches with explicit EOF/errors.

## Why this lesson exists

A decoder's point record and an Arrow column are different representations. The
adapter transposes a bounded sequence of rows into four arrays, preserving meaning.
It is not a query engine, a deduplicator or a coordinate transformation service.

## Context walkthrough — the implementation reading path

First re-read the accepted worksheet and [fixture](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic).
Then trace `PointCloudGenerator::next_batch` in
[point_cloud.rs](../../../rust/spatial-core/src/tools/point_cloud.rs): identify
validation before progress, bounded row count, separate XYZ/class arrays and the
final RecordBatch construction. Reuse that style, not its RNG or fixed coordinate
mapping. Reader state replaces RNG state; decoding failures introduce a new branch.

Proposed files are `rust/spatial-core/src/reader.rs` (adapter and focused tests),
`src/lib.rs` (module export), and only the manifest/lockfile edits accepted in 004a.
These files are proposed; do not create placeholder reader frameworks. Recheck
callers/exports at execution time. Existing query/generator tests remain intact.

A library may expose owned points, borrowed views, a record iterator, or reusable
slabs. Write down which exact selected API is used. Borrowed views cannot be
stored in a returned RecordBatch after the slab is refilled. Start by copying the
four required values into owned arrays; optimizing that copy is not this lesson.

## Accepted 004a assessment reconciliation

Use the [concrete 004a contract](004a_reader_and_fixture_contract.md#source-assessment-and-proposed-implementation-contract--2026-12-09)
accepted on 2026-12-09: las-rs 0.11.2 with no default/compression features; exactly tiny
uncompressed LAS 1.4 format 6, no extra bytes/EVLRs, 1 MiB source cap; raw-header
preflight before high-level opening; `read_points(B)` and borrowed XYZ/class column
iterators copied into owned Arrow arrays. Preserve every class byte, including 12,
without higher-level `Point` normalization. The matrix fixes metadata/error/state
behavior and request range 1..=1024. It supersedes exploratory point-loop sketches.
004a acceptance authorizes its bounded dependency setup with this 004b assignment;
004b result acceptance remains a separate human review.

## Approach and alternatives

Use one mutable reader, one declared schema and one per-call bounded accumulation.
The adapter returns all supported source rows, not only the rows inside a future
query box. It must not apply classification semantics beyond preserving the code.
No collecting the whole source inside `next_batch`, and no per-record RecordBatch.

A row-oriented loop is easiest to inspect for a five-row source. A block/column
reader could avoid intermediate Point objects, but only adopt it if it preserves
ownership/error clarity and the agreed API supports it. No zero-copy claim is
needed. Avoid cloning entire decoded chunks to satisfy unexplained lifetimes.

At the external boundary, check decoded XYZ finiteness and accepted class
conversion while building arrays. A decode error in the middle of a requested
batch must return error, not quietly emit a successful prefix and later report
clean EOF. Proposed post-error lifecycle: the reader becomes failed; further
requests report failure. Finalize the exact behavior with 004a if it differs.
Do not promise rollback/retry of arbitrary decoder state.

## Sketches — control flow to complete yourself

```text
next_batch(B):
  reject zero/over-budget B before reading or allocating
  if permanently failed: return the recorded failure category
  if clean EOF: return None
  prepare bounded owned columns
  repeat until B rows or clean EOF:
    obtain next decoded record  // distinguish record / EOF / failure
    validate the agreed row preconditions
    append x, y, z and class together
  if no rows and EOF: return None
  construct batch with all four arrays and declared schema
```

This is pseudocode, not a library-specific implementation. In Rust, be alert to
`Result<Option<T>>` versus `Iterator<Item = Result<T>>`: the placement of error
and EOF cases differs. Write their three-case match on paper before coding. `?`
propagates an error; it does not automatically mark your adapter failed, so make
that state transition explicit if the accepted lifecycle requires it.

For total rows N=5 and requested B=2, expected batch lengths are **2,2,1**, followed
by None. Requests B=10 yield one five-row batch. Repeated positive calls after EOF
remain None. A zero-point source still has the four-field schema. Do not return
an infinite sequence of zero-row batches.

## Human implementation sequence and progressive hints

1. Implement opening and schema/metadata access only. Compile that small boundary
   using the accepted offline/setup commands. Do not write the row loop yet.
2. Encode the five known rows with the accepted fixture helper in test code;
   assert one decoded row before building four columns. Read row E's 1002.25 value
   directly. A value such as 1250.5625 suggests scale/offset was applied twice.
3. Implement one batch and compare every row to the table, including B and C.
4. Add the loop/exhaustion cases and compare one-batch versus split outputs as a
   sequence or multiset according to the accepted decoder ordering contract.
5. Add row-validation/failure behavior, leaving metadata edge coverage to 004c.

If the borrow checker complains, identify who owns each buffer rather than adding
`clone` everywhere. If array lengths differ, ensure the record is fully validated
before any of its fields are appended. If a fixture round-trip differs, inspect
writer quantization before changing expected coordinates to match observed output.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Accepted dependency setup and exported adapter | Manifest/lockfile diff reviewed; no unrelated features/upgrades. |
| 2 | Owned columns and bounded per-call decoding | Five exact rows, duplicate preservation, 2/2/1 batching. |
| 3 | Empty/EOF/invalid-size lifecycle | Typed zero source, repeated EOF, zero size before/after EOF and over-budget requests. |
| 4 | Record/decode errors remain explicit | No silently successful partial batch; accepted post-error state. |

## Acceptance criteria

| Behavior | Independent check |
|---|---|
| Scale/offset applied once, class preserved | Exact five-row table from 004a, not values generated by our adapter. |
| Bounded batches and correct total | Sum batch lengths = 5; each length <= requested positive size. |
| Ownership is safe | A retained earlier batch still has its values after subsequent reads/reader drop. |
| Empty differs from failure | Valid empty returns None with schema; invalid/corrupt input returns the accepted error. |
| Existing capability intact | Scoped existing/new library tests and formatting; explicit targets only. |

## Out of scope

SQL/provider work, compression or formats not accepted in 004a, asynchronous
background workers, parallel decoding, full-file caching and performance tuning.

## Assumptions and handoff

The preparation above originated against revision
`d05055fdd96f62f936abc415759061b62d869af6`. 004a is now human-accepted and this
implementation was verified against baseline `1458a79049302671fa125fcc0b37d84e6d4a6dd9`
plus the changes recorded below. The human accepted 004b on 2026-12-10. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 004b ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 004b retrospective (Phase 3 — review)

**Implementation and checks complete; human-accepted on 2026-12-10.** The human
accepted 004a's contract/setup and delegated only 004b on 2026-12-09. The agent
implemented the reader, dependency setup, nine focused tests and
[teaching walkthrough](004b_walkthrough.md); no human attempt is claimed.
004c and Sprint 004 final acceptance remain separate gates.

### Outcome and acceptance evidence

`spatial_core::reader::LocalPointReader` now exposes `open`, `schema`, `metadata`
and `next_batch`, with private generic construction shared by in-memory tests.
The accepted four-column schema, bounded raw slab/column reads, class bytes,
metadata copies, preflight and terminal error lifecycle are implemented. The
existing query/generator code and callers are unchanged. No SQL or runtime is
needed for reading. The public local-path wrapper is implemented but its filesystem
verification and the local demonstration remain in 004c.

| Criterion / subtask | Actual evidence |
|---|---|
| Dependency setup and module export | Pinned las 0.11.2, no default/compression features; las and byteorder 1.5.1 added, existing versions unchanged; library check and Clippy pass |
| Exact coordinates/schema, duplicates and bounded batches | `exact_rows_schema_metadata_and_batch_boundaries`: every 004a row/class at B=1/2/10/1024, 2/2/1 split and stable EOF |
| Owned output | `earlier_batch_and_cloned_metadata_survive_reader_progress_and_drop`: first batch and cloned metadata checked after progress/drop |
| Empty/invalid request lifecycle | `invalid_requests_do_not_advance_and_remain_invalid_at_eof` and `valid_empty_retains_schema_but_empty_bytes_are_an_error`: Plan before progress, schema-preserving empty, malformed bytes remain External errors |
| Class preservation | `classification_preserves_all_bytes_including_overlap_code`: all 256 class bytes through library raw Point encoding and actual adapter |
| Transform and row validation | `invalid_transforms_are_rejected_before_decoding` and `finite_transform_can_overflow_a_row_and_poison_the_reader`: explicit Execution errors, no successful partial batch |
| Read failure remains terminal | `truncated_block_is_not_a_successful_prefix_and_failure_is_terminal`: read-time UnexpectedEof cause preserved, with/without earlier successful batch; later valid requests fail and invalid requests remain Plan |
| Initial source bounds | `preflight_rejects_unsupported_format_size_and_overflow`: unsupported format, >1 MiB before parsing, checked end-offset arithmetic |
| Existing capability intact | All previous 21 library tests still pass; total 30 passed, zero failures |

The raw header preflight checks the standard 375-byte 1.4 header and 30-byte format-6
record shape before high-level interpretation. Decoder point-count precedence is
mirrored before checked offset arithmetic; the full payload is deliberately not
validated at open so truncation is exercised at read time. Finite positive scales
can still overflow decoded coordinates, hence both header and row validation.
Every CRS regular VLR is cloned opaquely; this implementation is not yet evidence
that the broader metadata matrix has run. See the walkthrough for ownership,
error-latch, class-wrapper and numerical reasoning.

### Executed verification and setup

Date: 2026-12-09. Baseline `1458a79049302671fa125fcc0b37d84e6d4a6dd9` on
`feature/004-local-reader`, clean at entry; verified code is that baseline plus
uncommitted reader/module/manifest/lockfile changes. Documentation and navigation
records are updated in the same task. Environment: macOS `aarch64-apple-darwin`,
Rust/Cargo 1.98.1, existing Cargo registry and `rust/spatial-core/target`.

```sh
# Expected offline miss: las absent from the existing index/cache.
cargo update --manifest-path rust/spatial-core/Cargo.toml --package spatial-core --offline
# Approved network/cache setup under the accepted 004a envelope.
cargo update --manifest-path rust/spatial-core/Cargo.toml --package spatial-core
cargo fetch --manifest-path rust/spatial-core/Cargo.toml --locked --target aarch64-apple-darwin
# All subsequent build verification offline.
cargo check --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2 -- -D warnings
rustfmt --check --edition 2024 --config skip_children=true rust/spatial-core/src/lib.rs rust/spatial-core/src/reader.rs
```

The initial offline command exited 101 with no matching `las`; resolution then
used explicitly approved network/cache access, not an unattended online fallback.
The resolved lockfile adds only las/byteorder packages plus existing chrono JS/WASM
feature edges. No unrelated versions changed and no laz package/feature was enabled.
Archive sizes: las 162,126 bytes; byteorder 24,765 bytes; total 186,891 bytes.
No other crates were downloaded. Local Beacon lookup returned no matching reviewed
memory through the approved local SQLite access; nothing was uploaded.

Check passed (Cargo reported 19.36 s); test passed (30 tests, 0 failures, build
1 min 20 s, execution 0.11 s); library Clippy passed with warnings denied (1.06 s).
These are observed command timings, not benchmark claims. The successful test link
retains the known macOS `__eh_frame` compact-unwind size warning; no compiler/test
failure occurred. Scoped rustfmt passed; library lint did not include historical
binaries or a new example. Unchanged examples were not rerun in this lesson.

| Storage snapshot (`du -sk`, KiB) | Before | After verification | Growth |
|---|---:|---:|---:|
| Existing package target | 4,910,348 | 6,043,084 | 1,132,736 (about 1.08 GiB) |
| Existing Cargo registry | 212,312 | 213,452 | 1,140 (about 1.11 MiB) |

`df -h .` showed 161 GiB available initially, 159 GiB after verification (rounded).
The chrono feature union rebuilt existing Arrow/DataFusion artifacts; no second
environment or target was created. Setup stayed below the approved 20 MiB download,
100 MiB initial cache, 2 GiB outer cache and 6 GiB target-growth ceilings, with two
build jobs and well above the free-space stop condition. No cleanup was performed.

Final navigation/document checks: repository map refreshed and checked, local
Markdown file targets checked, `git diff --check` passed. They verify navigation
and formatting, not geospatial behavior. No commit, push or merge was performed.

### Gaps and next review

The human accepted 004b and separately approved/assigned 004c on 2026-12-10.
The checks above retain their original baseline and vintage. 004c owns
CRS VLR byte-preservation/unsupported-shape/path coverage and the explicit local
fixture writer/reader examples. The in-memory tests created no dataset files or
retained run. Allocator failure was not fault-injected; no process memory guarantee
is claimed. Other platforms, minimum Rust version, arbitrary hostile inputs,
complete LAS conformance, real datasets, compression/COPC, SQL integration and
performance/scaling remain unverified or out of scope. Same-library writer/reader
exercise against hand-derived rows does not independently certify LAS encoding.

### Acceptance and successor — 2026-12-10

The human explicitly approved 004b's completed work and assigned 004c. That grants
“Lesson 004b ready”; it does not accept the later result or authorize integration.
004c moves the existing unit suite to [reader/tests.rs](../../../rust/spatial-core/src/reader/tests.rs)
under the newly approved child-file convention; original 004b test evidence and
commands above are historical. See [004c](004c_reader_verification_and_handoff.md)
for additional metadata/path/example checks and the reader handoff.
