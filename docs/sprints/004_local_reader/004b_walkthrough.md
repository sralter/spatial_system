# Lesson 004b walkthrough — From LAS records to owned Arrow columns

Created: 2026-12-09T22:49:16Z
Last updated: 2026-12-10T16:23:08Z

This explains the agent-delegated implementation in
[004b](004b_bounded_arrow_reader.md#lesson-004b-retrospective-phase-3--review).
The human accepted [004a's contract](004a_reader_and_fixture_contract.md#source-assessment-and-proposed-implementation-contract--2026-12-09)
and assigned 004b on 2026-12-09. Source baseline:
`1458a79049302671fa125fcc0b37d84e6d4a6dd9` plus this task's uncommitted code,
manifest/lockfile and documentation changes on `feature/004-local-reader`.
Verification vintage is 2026-12-09 on macOS ARM64 with Rust/Cargo 1.98.1.
All 30 library tests and scoped library Clippy passed. The human accepted 004b on 2026-12-10 and assigned 004c. The evidence below retains
its 004b baseline; [004c](004c_reader_verification_and_handoff.md) records later checks.

## What changed and where it belongs

The existing generator starts with decoded numbers it controls. We now also have
an exported synchronous reader that decodes a supported tiny LAS source through
las-rs and returns bounded batches with the same four Arrow fields. This makes
file interpretation an explicit boundary before future SQL integration.

| File | Responsibility |
|---|---|
| [reader.rs](../../../rust/spatial-core/src/reader.rs) | Public metadata/reader contract, private preflight and bounded conversion |
| [reader/tests.rs](../../../rust/spatial-core/src/reader/tests.rs) | Original nine tests, relocated during 004c; later cases have 004c evidence |
| [lib.rs](../../../rust/spatial-core/src/lib.rs) | Exports `spatial_core::reader` |
| [Cargo.toml](../../../rust/spatial-core/Cargo.toml) / [Cargo.lock](../../../rust/spatial-core/Cargo.lock) | Pins las 0.11.2 without compression features; resolves las/byteorder and existing feature edges |
| [point_cloud.rs](../../../rust/spatial-core/src/tools/point_cloud.rs) | Existing generator; its owned array and fallible reservation style is reused |
| [query.rs](../../../rust/spatial-core/src/query.rs) | Existing trusted in-memory SQL contract; unchanged |

No reader framework, custom binary parser, background task or async runtime was
introduced. Tests construct encoded bytes in memory with the library writer.
The public filesystem wrapper exists, but file-path behavior and the retained
local demonstration are deliberately left for 004c verification.

## Opening a source is a sequence of fallible operations

The public method is:

```rust
pub fn open(path: impl AsRef<Path>) -> Result<Self>
```

`impl AsRef<Path>` lets callers supply a path-like value without requiring them
to build one particular string type. `Self` means `LocalPointReader` in this
implementation. `Result<Self>` is the project's existing DataFusion result type:
construction either produces a complete usable reader or returns an error.

`open` checks that the supplied path denotes a regular file, opens it read-only,
and wraps it in `BufReader`. Buffering lets small reads reuse a local byte buffer.
The private `from_read` helper accepts an owned seekable source; tests use
`Cursor<Vec<u8>>`, an in-memory byte vector with a movable read position. Its
`Read + Seek + Send + Sync + 'static` bounds come from the selected las-rs API.
Here `'static` means the owned source contains no temporary borrowed data; it
does not mean the reader lives forever. These bounds do not establish that the
whole future SQL provider will satisfy its own Send requirements.

Preflight asks for the source length before decoding and rejects anything over
1 MiB. It then uses `las::raw::Header::read_from`, rather than reading binary
fields ourselves. We check the accepted version, format byte, 30-byte record
length, standard header size, point-data offset and absent EVLRs. This prevents
the high-level decoder from quietly accepting a different declared version.
The accepted source remains immutable by caller agreement; these path checks do
not lock the file against replacement or concurrent writes.

The decoder follows a nonzero legacy point count when present, otherwise the
LAS 1.4 extended count. The adapter follows that same rule. Checked multiplication
and addition verify the declared end offset cannot overflow before the library
computes it internally. We intentionally do not require the complete point payload
to exist at open: a truncated source must be able to fail while reading records.
Neither this rule nor a clean declared EOF proves every possible LAS header is
truthful or that trailing bytes contain no additional points.

Three finite positive scales and three finite offsets are mandatory. Even those
conditions cannot guarantee finite decoded coordinates: a very large finite scale
multiplied by a nonzero integer can overflow to infinity. That is why there is
also a row check during conversion.

The helper rewinds the same source and transfers ownership into `las::Reader`.
There is no second path open between raw preflight and high-level interpretation.
It rejects differing high-level version/format or COPC metadata. `CoordinateMetadata`
copies scales/offsets/count and clones every regular `LASF_Projection` VLR.
Those CRS payloads remain opaque; there is no WKT parser or units inference.

## The three outcomes of a batch request

The public batch method returns:

```rust
pub fn next_batch(&mut self, batch_size: usize) -> Result<Option<RecordBatch>>
```

`&mut self` grants this call exclusive temporary access to reader state. `usize`
is the platform's indexing/count type. The outer `Result` separates success from
failure. Successful `Some(batch)` contains rows; successful `None` means declared
EOF. An error never doubles as EOF.

Validation comes first. A request of zero or more than 1024 is a `Plan` error,
including after EOF or failure, and does not advance the source. Then the method
rejects a previously failed reader. Otherwise it takes the smaller of requested
size and remaining declared rows. Zero remaining rows immediately returns `None`.
A finalized zero-point LAS file therefore retains a useful schema without
producing an infinite stream of empty batches. Empty bytes fail construction.

Next, four vectors reserve enough space before any source progress. `try_reserve_exact`
returns a recoverable allocation error when the allocator can report one. That
becomes `ResourcesExhausted`; it does not poison the reader because no data was
consumed. It cannot guarantee recovery from operating-system OOM termination.

The state transition before the actual read is deliberately conservative:

```rust
// Latch failure before consuming input; clear only after a complete batch.
self.failed = true;
let points = self.reader.read_points(count as u64).map_err(external)?;
```

`as u64` converts the already capped count to the decoder's count type.
`map_err(external)` wraps the underlying cause in an existing `External` error.
The `?` operator returns early on failure. Because `failed` is already true,
any early error after consumption leaves the reader permanently failed. After
successful Arrow construction, the code subtracts the consumed count and clears
the flag. This avoids building a retry/rollback protocol that the decoder does
not promise.

## Copying values is what gives the batch its own lifetime

`read_points` returns owned `PointData` with at most the requested records. Its
column accessors borrow that slab. We join the iterators with `zip` to visit the
same row's X, Y, Z and class together:

```rust
for (((px, py), pz), class) in points
    .x()
    .zip(points.y())
    .zip(points.z())
    .zip(points.classification())
```

Each `zip` pairs two streams, which explains the nested tuple pattern on the
left. All four accessors traverse the same slab record count. The decoder's X/Y/Z
accessors already apply `integer * scale + offset`. We validate the three numbers
before appending them and copy the class byte without interpreting it.

The [las-rs column source](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point_data.rs)
returns the extended-format classification byte directly. Its higher-level
[Point conversion](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point/mod.rs)
handles legacy overlap semantics and can normalize code 12. Selecting the column
accessor keeps our interface faithful to the stored byte, including 12 and 255.
We preserve those values without claiming all have valid ASPRS semantic labels.

Vectors move into Float64/UInt8 Arrow arrays, held by `Arc`s in the RecordBatch.
`Arc` shares ownership through reference counting. Once constructed, the batch
does not borrow `points` or the reader. The ownership test keeps the first batch,
reads the rest, drops the reader, then checks the first batch again. Metadata is
borrowed by `metadata()`; callers explicitly clone it when it must outlive the
reader, as another assertion demonstrates.

The row payload is bounded by B: the raw slab uses 30B bytes and logical output
values use 25B bytes, plus vectors, schema and Arrow overhead. This is an algorithmic
bound on row storage, not measured process memory or a zero-copy claim. Keeping
every returned batch still takes storage proportional to total source rows.

## Following the independent fixture through the code

The [004a table](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
is the oracle. Tests write its explicit decoded values with scale .25 and offsets
`[1000,-2000,100]`, using format 6 and GPS time `Some(0.0)`. `Some` supplies a
required optional field in the library's general Point type. `into_inner()`
explicitly finalizes the writer and returns the encoded cursor; failures are not
left to a destructor. `unwrap()` in this controlled fixture setup fails the test
if the fixture cannot be built; production input handling uses returned errors.

Row E's raw X is 9, so `9 × .25 + 1000 = 1002.25`. Rows B and C both decode to
`[1001,-1999,101]` with class 2; both remain in the sequence. The test compares all
five rows exactly at request sizes 1, 2, 10 and 1024. At size 2 the lengths must
be 2, 2, 1, then stable `None`. These binary-exact values need no tolerance.

Additional tests cover invalid requests before/midway/after exhaustion; all 256
class codes; malformed versus finalized-empty input; invalid transforms; numeric
overflow; source size/format/offset arithmetic; and terminal truncation errors.
The class-byte test uses library raw Point read/write methods to encode code 12,
so its setup bypasses the enum constructor without adding a custom parser.

For truncation, a fixture loses its last byte. One case requests all rows at once;
another first receives A/B, then requests the rest. The
[decoder block reader](https://github.com/gadomski/las-rs/blob/v0.11.2/src/reader/las.rs)
uses `read_exact`, so the failing call returns `UnexpectedEof`, wrapped in
`las::Error::Io`, rather than a successful partial block. Subsequent valid requests
must be `Execution` errors. The earlier successful batch remains valid data, but
the overall scan is incomplete. 004c's example must respect that distinction.

These tests exercise real library encoding/decoding against hand-derived expected
rows. They are not independent certification of the writer's LAS conformance.

## Evidence, costs and the next boundary

The initial offline resolution failed because las was absent from the index/cache.
The already accepted setup was then resolved/fetched with approved network/cache
access. Only las 0.11.2 and byteorder 1.5.1 were added; compressed archives totaled
186,891 bytes. las also enables chrono features, adding existing JS/WASM dependency
edges to the lockfile without changing their versions. This caused existing
Arrow/DataFusion artifacts to rebuild; the initial library check took 19.36 seconds
and the test build took 1 minute 20 seconds. These are this run's Cargo observations,
not promised performance.

All 30 library tests passed, including the existing 21. Library Clippy with warnings
denied and scoped rustfmt passed. The Mac linker emitted the previously recorded
nonfatal compact-unwind `__eh_frame` size warning. The retrospective holds exact
commands, resource snapshots and verification limits. No dataset file or retained
run was created, no existing source was overwritten, and no commit/push/merge ran.

004c still owns broader metadata preservation/rejection coverage, public path
failures and the reproducible local-file demonstration. No real dataset, compressed
source, COPC hierarchy, SQL provider, large-input behavior, minimum Rust version or
other platform was verified. Optional reading: follow the failure latch from
reservation to read to Arrow construction, and identify why an error before
consumption can be retryable while an error afterward cannot safely be retried.
