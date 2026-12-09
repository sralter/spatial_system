# Lesson 004a walkthrough — Reading a file without changing its meaning

Created: 2026-12-09T22:29:36Z
Last updated: 2026-12-09T22:48:07Z

This companion explains the agent-delegated assessment in
[004a](004a_reader_and_fixture_contract.md#source-assessment-and-proposed-implementation-contract--2026-12-09).
Verification vintage: 2026-12-09, source baseline
`531cd30796fad09fb8de53dc14b2099ff9bc4996` plus this assessment's documentation changes
on `feature/004-local-reader`. No adapter, fixture or new dependency was built.
The human accepted this contract and setup on 2026-12-09 and separately assigned
004b. This narrative retains the assessment-time evidence; later runtime evidence
lives in [004b](004b_bounded_arrow_reader.md).

## The problem and the outcome

Until now, our project has supplied its own trusted floating-point coordinates.
[PointCloudGenerator](../../../rust/spatial-core/src/tools/point_cloud.rs) chooses
quarter-metre values and places them directly into Arrow arrays. It controls the
schema, missing-value policy and coordinate frame because it creates the values.
A file reader receives bytes whose meaning comes from a header and record format.
That boundary introduces failure and interpretation questions the generator never
had to answer.

004a's outcome is a concrete recommendation: las-rs 0.11.2 without compression
features, one tiny LAS 1.4 format-6 fixture, a maximum of 1024 rows per request,
explicit metadata uncertainty and errors. The source assessment has exact APIs,
resource observations and the proposed public signatures. The manifest and Rust
source remain unchanged. This is the design we can review before paying setup
costs or introducing code that depends on it.

## A map of the boundary

| Location | Responsibility |
|---|---|
| [point_cloud.rs](../../../rust/spatial-core/src/tools/point_cloud.rs) | Existing owned Arrow construction style; generates values rather than encoding LAS |
| [query.rs](../../../rust/spatial-core/src/query.rs) | Existing SQL over trusted metre-frame batches; not an arbitrary external-data validator |
| Proposed `src/reader.rs` | Read-only opening/preflight, preserved metadata, bounded file-to-Arrow conversion and state |
| Proposed inline reader tests | Encode explicit fixture with library writer; compare to hand-derived rows and failures |
| Proposed `examples/write_reader_fixture.rs` | Explicit creation of a unique synthetic demonstration source in 004c |
| Proposed `examples/read_points.rs` | Read an explicit existing path; summarize success only after clean EOF |

Future input flow is path → same opened file handle → library raw-header preflight
→ rewind → library reader → bounded `PointData` slab → copied XYZ/class columns
→ owned Arrow batch. Metadata travels beside the rows. SQL integration is later
work because a correct schema alone does not establish compatible coordinate units.

## Two representations of the same coordinate

LAS stores each axis as an integer with a scale and offset. Arrow Float64 stores
the decoded number our queries use. These are different representations, not two
sets of points. The inspected
[Transform::direct](https://github.com/gadomski/las-rs/blob/v0.11.2/src/transform.rs)
performs this exact operation:

```rust
self.scale * f64::from(n) + self.offset
```

`self` is the transform being used. `n` is an `i32`, a signed 32-bit integer.
`f64::from(n)` converts that integer to a 64-bit floating-point value before
multiplication. The expression returns the decoded coordinate.

For row E's X axis, integer 9 becomes `9 × 0.25 + 1000 = 1002.25`. The selected
[PointData::x accessor](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point_data.rs)
already calls this transform. Our adapter must copy its result, not transform it
again. Applying the transform twice would yield `1250.5625`, a plausible-looking
number in the wrong place.

The fixture writer does the inverse: subtract offset, divide by scale, round,
then store an integer. Here `(1002.25 - 1000) / .25 = 9` exactly. Quarter-units
are binary fractions, so the five rows need no fuzzy tolerance. That convenience
is deliberate fixture design; it is not a general claim that floating-point
geospatial operations are exact.

The complete [expected table](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
is independent of reader output. Duplicate B and C both count. Their identical
coordinates do not make either occurrence redundant. Full Z sum is 505 across
five rows; the later class-and-box query selects A/B/C with sum 302. The reader
itself applies no query filter.

## Why choose the column accessors?

las-rs offers a higher-level `Point` with a `Classification` enum. An enum names
possible alternatives, such as Ground; it does not necessarily preserve every
underlying byte without interpretation. The
[classification source](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point/classification.rs)
rejects constructing code 12. The
[Point conversion](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point/mod.rs)
clears that code while handling overlap semantics.

Our four-column boundary needs the stored class code, not that interpretation.
For extended format 6, `PointData::classification()` yields the original `u8`
byte. A `u8` is an unsigned 8-bit integer, so it represents 0 through 255.
Keeping this value avoids a silent class change and avoids writing a decoder.
The first fixture uses ordinary classes 2 and 3, but later focused tests must
also check 12 and 255 to establish the preservation claim at the actual boundary.
The recipe's writer can construct 2 and 3 through `Classification::new`; special
class-byte tests use library raw-record/slab APIs instead of that enum constructor.

This choice also makes the adapter narrower: it reads only the four fields we
need. GPS time and other format-6 attributes remain in the source, but are not
columns in this interface. No point is removed based on those omitted attributes.

## Ownership: the batch must survive the read

The selected `read_points(&mut self, n: u64) -> las::Result<PointData>` returns an
owned slab of records. `&mut self` means the method temporarily borrows the reader
exclusively while it advances its cursor. `n` is the maximum requested row count.
`Result` distinguishes a returned slab from an error.

A column accessor returns `impl Iterator<Item = f64> + '_`. `impl Iterator` means
“a concrete iterator type supplied by this function.” `Item = f64` describes the
values produced. The `'_` lifetime says the iterator borrows from the slab and
cannot outlive that borrow. Each yielded number is a value we can copy.

The future adapter collects those values into its own vectors and transfers them
into Arrow arrays. An `Arc<Schema>` shares ownership of a small schema using a
reference count; it does not prolong the life of unrelated decoder memory.
Returning borrowed slab storage as if it belonged to Arrow would violate this
boundary. The ownership test therefore retains an earlier batch, advances and
drops the reader, then checks that earlier batch's values again.

With B rows, the format-6 slab uses 30B payload bytes and the four output columns
use 25B logical payload bytes (three eight-byte coordinates plus one class byte).
There are additional allocations and metadata, so this is not an exact memory
measurement. B ≤ 1024 bounds per-call row storage; retaining all batches still
uses memory proportional to total rows. No zero-copy or performance claim follows.

## Errors, EOF and state are different ideas

The proposed return type is:

```rust
Result<Option<RecordBatch>>
```

The outer `Result` says whether the operation succeeded. Inside success, `Some`
contains a nonempty batch and `None` means clean exhaustion. Thus there are three
normal branches: `Ok(Some(batch))`, `Ok(None)`, and `Err(error)`. A valid finalized
zero-point file immediately produces `Ok(None)` with its schema still available;
an empty byte vector fails parsing.

For B=2, the five-row fixture produces lengths 2, 2, 1, then `None`. Further valid
calls remain `None`. Zero or oversized requests always error before reading,
even after EOF. This makes invalid requests consistent and prevents a zero-size
request from being mistaken for exhaustion.

[Uncompressed block reads](https://github.com/gadomski/las-rs/blob/v0.11.2/src/reader/las.rs)
use `read_exact`: the complete declared block must be present. If the last record
is truncated, the operation fails. Any already-built prefix of that requested
batch is discarded. Earlier batches may have escaped to a caller, but the full
execution is incomplete, so the example must not print a final success summary.

After a consumption-related error, the adapter stays failed. Rust's `?` operator
can propagate an error but does not set this state for us. The implementation must
make that transition explicitly. Reopening is the recovery route; retrying a
half-consumed decoder without a rollback protocol would be misleading.

Reuse existing `DataFusionError` variants so callers can distinguish invalid
requests, unsupported sources and actual failures without a new error framework.
The first decoding error preserves its cause; later valid requests report that
the reader previously failed. Fallible column reservation before reading can
remain retryable because no source progress occurred.

## Metadata honesty and the raw preflight

Scale .25 does not mean metres: it describes a numerical transform. The fixture
recipe declares Cartesian metres, but its file has no CRS record. Those facts
have different provenance. We preserve the file's transform and opaque CRS VLR
bytes while leaving interpreted units and axis semantics unknown. No missing CRS
becomes EPSG:4326, and no WKT string is parsed by guesswork.

A source-inspection surprise was that the high-level header reader can upgrade an
inconsistent declared version. We therefore propose a library raw-header preflight
on the same file handle before high-level opening. It checks the small supported
shape, then rewinds. “Raw” here is still a supplied library parser, not permission
to implement binary decoding ourselves. Rejecting EVLRs and extra record bytes
keeps this first boundary small and avoids claiming unsupported metadata handling.
Source limits and checked offsets matter before library allocations, not just
before Arrow allocation. These checks are scoped safeguards, not a full adversarial
parser certification.

## Why stop before setup and implementation?

Plain LAS needs no compression build or hierarchy fixture. It is the smallest
first boundary consistent with the longer-term COPC direction. Source inspection
also revealed las-rs now has its own COPC API; future assessment can compare it
with copc-rs and the separate 360-geo async project without installing them now.
Their future Send/runtime compatibility remains a question for the consuming task.

The current cache lacks las and byteorder. Selecting a library and accepting its
installation are separate decisions in this assignment. The assessment records
exact cache paths, free space, proposed download/cache/build limits and the
uncertainty around incremental compilation. The required next review is concrete:
accept or revise that proposal before 004b fetches or builds anything.

No tests establish this new behavior yet. The evidence is tagged source,
independent arithmetic and inspected current project interfaces. Same-library
writer/reader tests in the next lesson will check our adapter against independent
rows; they still will not independently certify the LAS format implementation.
Optional review exercise: trace row E through stored integer → decoder accessor
→ Arrow value, then explain which metadata justifies calling the result metres.
