# Lesson 004c walkthrough — Proving the file boundary and its completion state

Created: 2026-12-10T16:23:08Z
Last updated: 2026-12-10T16:23:08Z

This accompanies [004c's execution evidence](004c_reader_verification_and_handoff.md#lesson-004c-retrospective-phase-3--review).
The human accepted 004b and approved this assignment on 2026-12-10. Baseline:
`1057a4c2020bf56e06c336a8d24ddbe68ea30cdb` plus this task's uncommitted test/module,
example and documentation changes on `feature/004-local-reader`. Verification
vintage is 2026-12-10, macOS ARM64, Rust/Cargo 1.98.1. The result and final Sprint
004 acceptance await human review; plan approval is not acceptance of later work.

## Why rows alone were not enough

004b proved the five decoded rows and their batch/error lifecycle. Those tests
used owned memory. We still needed to check that opening a real path preserves
source identity and bytes, that metadata is not silently interpreted, and that
a command-line consumer distinguishes a complete scan from a successful prefix.

004c adds that evidence without changing the production decoding algorithm.
Thirty-four library tests and two reader-example tests now pass. A retained
525-byte source was read in batches 2/2/1; a separate truncated working copy failed
after two batches, with no completion summary. Existing-run creation was refused.
The authoritative [004a row table](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
remains the numerical oracle; these new checks close different gaps.

## A file map that separates implementation from evidence

| File | Role |
|---|---|
| [reader.rs](../../../rust/spatial-core/src/reader.rs) | Production metadata/open/batch/error behavior, unchanged except for declaring a child test module |
| [reader/tests.rs](../../../rust/spatial-core/src/reader/tests.rs) | Original nine tests plus four metadata/support/path tests |
| [write_reader_fixture.rs](../../../rust/spatial-core/examples/write_reader_fixture.rs) | Explicit creation of the five-row fixture in a new run |
| [read_points.rs](../../../rust/spatial-core/examples/read_points.rs) | Open a supplied path, show safe selected metadata/batch counts, report completion only at EOF |
| [read_points/tests.rs](../../../rust/spatial-core/examples/read_points/tests.rs) | Consumer success/empty/failure-output tests |

At the bottom of `reader.rs`:

```rust
#[cfg(test)]
mod tests;
```

`cfg(test)` means this child is compiled for tests. The child file uses
`use super::*;` to refer to its parent module's names, including private helpers.
Moving the test file therefore required no new public API or integration-test
framework. This is the project's newly accepted layout applied to the module
already being revised, not an unrelated repository-wide refactor.

Examples are separate crate roots. Their `mod tests;` would normally look for
`examples/tests.rs`, so `read_points.rs` explicitly supplies
`#[path = "read_points/tests.rs"]`. That small path attribute keeps each example's
suite with its own named directory. The initial compiler failure exposed this
lookup distinction; the final check verifies the explicit location works.

## Preserving metadata without inventing meaning

`CoordinateMetadata` keeps numeric transforms and owned copies of regular
`LASF_Projection` records. A VLR is a variable-length record: identifiers say what
its bytes might mean, while the payload is just bytes until an appropriate parser
interprets it. The test supplies two projection records and one unrelated record.
Only the projection records belong in `crs_vlrs`, in their original order, including
an embedded NUL and a payload containing non-UTF8 bytes. After reading rows and
dropping the reader, the cloned metadata must still match every selected record.

The WKT-like and GeoTIFF-like payloads in this test are deliberately opaque synthetic
metadata, not claims that a coordinate system has been validated. The adapter does
not call a parser or discard bytes it cannot convert to text. Its output rows
must still equal the five-row oracle. A metadata record must not secretly trigger
axis swapping, unit conversion or another scale/offset application.

Absent CRS is covered by the original test. Unknown in-file units remain unknown.
The writer recipe externally declares synthetic Cartesian metres; that fact has
different provenance from an in-file CRS. The reader prints `frame=native_xyz
units=unknown`, while the writer identifies its known fixture recipe separately.
The existing metre-only query functions cannot safely infer units merely from
matching Arrow field types. That remains part of the future SQL assessment.

## Checking the failure category and the stage

The new rejection table covers a raw version below 1.4, compression flag, another
point format, extra bytes, invalid header/point offsets, an EVLR declaration and
COPC metadata. These are deliberately unsupported source shapes; they should fail
opening with `NotImplemented`, before any batch is produced. Library raw-header
read/write methods create the variants, so the test does not contain another
binary parser.

A missing path differs: the adapter returns `External` around an actual
`std::io::Error`, whose kind must be `NotFound`. Directory and oversized sources
are unsupported; malformed bytes are decoder errors. Testing the category/cause
prevents a test from passing simply because *some* unrelated opening error occurred.
The successful path case checks `source_path` and every row, then compares the
original file bytes again after closing the reader.

Temporary directories/files belong solely to individual tests. Their wrapper
implements Rust's `Drop` trait to remove only those disposable resources when the
wrapper leaves scope. `create_dir` / `create_new` ensure a naming collision fails
rather than reusing another test's resource. These temporary cleanup rules do not
authorize removing the retained raw/working demonstration artifacts.

## The writer makes source creation explicit

The writer accepts exactly one path: a new run directory. Standard-library argument
handling is enough; no CLI package or hidden fixture creation is needed.

Its lifecycle is new directory → create-new `fixture.las.partial` → library header/
point writer → explicit finalization and buffer flush → rename to `fixture.las`
→ success output. Existing runs are refused. An interrupted/failed write can leave
a partial name rather than a misleading finalized source; no power-loss durability
or disk-failure fault-injection claim is made.

The relevant finalization is:

```rust
writer.into_inner()?.flush()?;
fs::rename(partial, directory.join("fixture.las"))?;
```

`into_inner` consumes the writer, finalizes its count/bounds/header and returns the
buffered file. `?` propagates a failure. `flush` makes buffered bytes reach the file
before the rename; the success line follows those operations. This does not mean
all storage hardware failures are impossible.

The fixture sets LAS 1.4 format 6, scale .25, offsets `[1000,-2000,100]`, the exact
five decoded rows and class codes, and `Some(0.0)` for required GPS time. That GPS
value is merely a valid encoding field for this fixture, not a real acquisition
time. Row E's X encodes `(1002.25-1000)/.25 = 9`, then decodes back to 1002.25.
Duplicate B/C remain two records. Writer/reader agreement is checked against the
hand calculation; it is not independent proof of full LAS specification conformance.

## Why a prefix must never be called a complete scan

The reading helper accepts a path and a mutable output writer:

```rust
fn read_source(path: &Path, output: &mut impl Write) -> Result<(), Box<dyn Error>>
```

A production call supplies locked stdout; a test supplies `Vec<u8>` so it can
inspect emitted text. The helper returns unit `()` on success and a boxed error
on failure. Both standard I/O and DataFusion errors can propagate through this
example boundary; the reusable library keeps its structured errors.

The loop asks for two rows, prints each returned batch length and accumulates a
count. `complete rows=...` is written only after `next_batch` returns `None`.
The `?` on each read exits on failure, skipping that final line. The CLI catches
the error once, writes its diagnostic to stderr and exits 1. It never manufactures
an empty batch or resets failure to EOF.

Two example tests check a finalized zero-point source and a five-point source,
including source bytes remaining unchanged. A second test removes the last byte
from a synthetic source: two 2-row batches succeed, but the third requested block
fails. The test confirms the output contains those progress lines and no line
starting with `complete `. The actual CLI demonstration independently checks the
nonzero process exit and stderr diagnostic for a truncated working copy.

A caller may retain the four earlier rows as a prefix, but a full-resolution
aggregate would be incomplete. That distinction is why the upcoming SQL layer
must propagate read failure instead of returning an apparently complete aggregate.

## Reproducing the bounded demonstration

The [retrospective](004c_reader_verification_and_handoff.md#executed-checks-and-provenance)
has exact executed commands, paths, source SHA256, costs and failures. The raw
source and local manifest are under ignored `data/raw/synthetic_reader/v1/`;
only its derived truncated copy is under ignored `data/working/`. No retained
source was overwritten, deleted, committed or uploaded. Choose a fresh run name
for another writer invocation; the recorded directory is intentionally read-only.

Checks were locked/offline with two jobs and the existing target/cache. No
manifest/lockfile or dependency installation was needed. All 34 library tests,
two example tests, both example builds, scoped Clippy and formatting passed.
The known nonfatal Mac unwind-table linker warning remains. Other platforms,
minimum Rust version, allocator/write-failure injection, arbitrary source mutation,
complete corrupt-header detection and large-data behavior were not verified.

The new EPSG/ST_* and survey-time requests are deferred in the
[backlog](../backlog.md#deferred-spatial-sql-source-check--2026-12-10). SedonaDB is a
Rust/Arrow/DataFusion spatial SQL reuse candidate with documented ST_Transform;
its package compatibility, native dependencies and needed 2D/3D semantics still
require an assessment. Survey selection also needs real time provenance and an
explicit definition of “newest at a location.” Our four columns intentionally
omit acquisition time/source identity. None of those functions is quietly added
by this verification lesson.

Optional reading: trace the truncated copy from its third block read to the
error return, then identify the one statement that would incorrectly label its
prefix complete if it were moved inside the loop. The task is ready for human
review; final Sprint 004 acceptance remains distinct from passing these checks.
