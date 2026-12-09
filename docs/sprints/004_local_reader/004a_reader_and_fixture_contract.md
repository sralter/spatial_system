# Lesson 004a — Choose the decoder, fixture and coordinate contract

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T22:48:07Z

> **Sprint:** 004 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 3 — human-accepted · **Handoff:** “Lesson 004a ready” — granted 2026-12-09

**Requires:** Accepted Sprint 003 and review of this draft.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / target:** `feature/004-local-reader` → `main`; existing branch from integrated `main` confirmed at kickoff.
**Ownership:** Human approved the assignment shape and delegated 004a to the agent on 2026-12-09. Agent performs the assessment and teaching companion; human reviews the resulting contract and setup. Later lessons remain unassigned.

## Objective

Finish a source-based feasibility assessment and accept one concrete reader/fixture
contract before installing or writing the adapter. This is an assessment lesson,
not permission to implement all of Sprint 004.

**Done when:** A released reader/version/features, one fixture recipe, metadata and
error rules, actual API sketch, expected rows and installation envelope are accepted.

## Why this lesson exists

Our generator creates decoded Float64 values. A LAS-family file stores coordinates
using integer records plus scale/offset metadata. A reader is an interpretation
boundary: a numerically plausible value in the wrong frame can produce a plausible
but incorrect SQL answer. We need to know what the library already decodes and
what our adapter must preserve, rather than applying scale twice.

## Context walkthrough — read and explain before editing

1. Read `PointCloudGenerator::new`, `schema` and `next_batch` in
   [point_cloud.rs](../../../rust/spatial-core/src/tools/point_cloud.rs). Identify
   which guarantees come from constructing data ourselves. The generator is not a
   LAS/COPC encoder; do not save its Arrow bytes with a `.las` suffix.
2. Read the public contract and schema checks in
   [query.rs](../../../rust/spatial-core/src/query.rs). Downstream consumers expect
   Float64 XYZ and UInt8 class. They do not currently validate arbitrary file rows.
3. Read the reader row in the [roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md)
   and the reuse intent in [ADR 0001](../../decisions/0001-prioritize-selective-copc-sql.md).
   The old benchmark environment is historical evidence, not setup instructions.
4. Consult the [las-rs primary documentation](https://docs.rs/las/latest/las/)
   for Reader/Writer, Header, coordinate transforms and bounded reads. The planning
   source view reported 0.11.1; pin an actually available release at kickoff and
   inspect its source. Do not copy version numbers from prose examples blindly.
5. Compare the separate [copc-rs API](https://docs.rs/copc-rs/latest/copc_rs/)
   and [360-geo copc repository](https://github.com/360-geo/copc) only enough to
   understand the future extension. They are different projects. The latter
   documents non-Send futures; that is a compatibility question, not an error to
   suppress with an unsafe trait implementation.

Make a one-page worksheet: operation → exact selected method/type → owned or
borrowed result → failure type → source location. Include constructor, header
access, next-point or bounded-block read, class conversion and writer finalization.
Inspect defaults/features, Rust minimum, license, caches and expected build costs.
No candidate has been installed or compiled. The completed assessment below
supersedes the exploratory version/API pointers in this preparation section.

## Approach and alternatives

Proposed smallest first format: **uncompressed LAS 1.4, point format 6**, local
only, using a suitable released las-rs reader/writer. This separates row/metadata
correctness from compression/hierarchy complexity. It is a proposal for this
lesson, not a selected production dependency. If source inspection shows a simpler
compatible COPC route at comparable cost, revise the assignment before proceeding.

Compare three choices explicitly. Plain LAS gives an inspectable initial boundary
but requires a later COPC/LAZ extension. COPC immediately could reuse one decoder
later, but also requires a valid indexed fixture and hierarchy/LOD understanding.
A custom parser would teach binary formats at disproportionate cost and is outside
scope. Do not adopt an application/visualization importer that samples points.

Proposed adapter model: own a reader and a small `CoordinateMetadata` value; expose
its declared schema and `next_batch(positive_size)`. Proposed first-fixture maximum request is 1024 rows;
reject zero or over-budget requests before reading/allocating and finalize this
ceiling in the accepted matrix. Use a local-path constructor
for the example and a byte/cursor entry point only if the selected library already
supports it cleanly for tests. Decide the exact error representation here: invalid
request, unsupported source, decode/I/O failure and clean EOF must stay distinct.
Prefer existing error mechanisms; no general exception framework.

Metadata worksheet must settle: original scales/offsets; source identity/format;
raw CRS text if present; units and axis order as known, unknown or externally
declared; whether any normalization occurred (proposed: none). An absent CRS is
not EPSG:4326 and a numeric scale is not proof of metre units. For the deliberately
synthetic fixture, its recipe can declare Cartesian metres while file metadata
still honestly reports absent CRS/unknown in-file units. Keep those provenances
distinct. Preserve native coordinates; no reprojection or guessed WKT parser.

## Sketches and independent fixture arithmetic

Conceptual, deliberately incomplete contract:

```text
open(local source, agreed metadata policy) -> Reader or explicit error
reader.metadata() -> preserved source metadata
reader.schema() -> non-null Float64 x/y/z, UInt8 classification
reader.next_batch(B > 0) -> error | Some(owned batch <= B rows) | None at EOF
```

Use a five-record hand-authored fixture with scales `[0.25,0.25,0.25]` and offsets
`[1000,-2000,100]`. Each axis decodes as `raw_integer * scale + offset` once.

| Row | Raw XYZ integers | Class | Independently decoded XYZ |
|---|---|---:|---|
| A | (0,0,0) | 2 | (1000,-2000,100) |
| B | (4,4,4) | 2 | (1001,-1999,101) |
| C | (4,4,4) | 2 | (1001,-1999,101), duplicate occurrence |
| D | (8,8,8) | 3 | (1002,-1998,102) |
| E | (9,4,4) | 2 | (1002.25,-1999,101) |

All coordinates are exact binary fractions. Full data: count 5, Z sum 505, mean
101. Box X `[1000,1002]`, Y `[-2000,-1998]`, Z `[100,102]`, class 2 selects A/B/C:
count 3, sum 302, mean 302/3. E is deliberately outside X; D has another class.
These become later SQL expectations, not reader-side filtering behavior.

Use the selected writer to encode the fixture from the explicit decoded values
and transforms; verify its documented quantization and format settings. This tests
our adapter against hand-derived rows; same-library writer/reader round-tripping
alone is not independent proof of LAS format conformance. State that limitation.
Prefer in-memory unit fixtures. Agree on task-owned temporary resources for tests
and `data/raw/synthetic_reader/v1/<unique-run>/fixture.las` for an optional retained
local demonstration, created without overwriting prior runs. Do not generate now.

## Human implementation route, decisions and hints

Start with the worksheet, then calculate row E by hand, then fill the metadata/error
matrix, then propose the API. For each field, ask whether it is owned after the
reader closes. If not, where will the adapter copy it? `Arc<Schema>` shares
ownership; it does not make borrowed decoder buffers live longer.

If stuck on dependencies, inspect the candidate manifest before running Cargo.
If stuck on coordinate meaning, trace one raw integer through the library's
transform code and stop: do not guess from a method name. If a class wrapper has
reserved/legacy behavior, inspect its conversion API; never mask bits or silently
map unsupported values to zero. Decide which formats/codes the first adapter
supports and how it rejects the remainder.

## Subtasks (Phase 2 checklist)

| # | Assessment artifact | Stop/check |
|---|---|---|
| 1 | Exact candidate API/ownership/cost worksheet | No installation until the bounded setup is accepted. |
| 2 | Fixture/metadata/error matrix and five decoded rows | Arithmetic independent of reader output. |
| 3 | Final proposed files/signatures and tests | Downstream drafts revised to the selected boundary. |
| 4 | Source evidence and human decision in retrospective | Explicit acceptance before 004b. |

## Acceptance criteria

| Criterion | Evidence required |
|---|---|
| Source/format/features and costs are concrete | Exact release/source, compatibility notes, download/build/cache locations and ceilings. |
| Coordinate/class/metadata meaning is unambiguous | Five-row calculation, null/nonfinite/unknown handling and unsupported-format policy. |
| Batching/ownership/errors can be implemented | Actual method/type signatures and no escaping borrowed reader memory. |
| Setup and next step are accepted | Human review; no claim that source feasibility is executed correctness. |

## Out of scope

Adapter implementation, downloads/dataset generation before agreement, file SQL,
COPC pruning, custom decoding, format-generalization frameworks and legacy reuse.

## Assumptions and handoff

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 004a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Source assessment and proposed implementation contract — 2026-12-09

This section supersedes the exploratory recommendations above. It is the agent's
completed 004a assessment, **accepted by the human on 2026-12-09**. The human approved the
assignment's shape and delegated 004a on 2026-12-09; that authorizes this assessment,
not 004b, installation, fixture generation or bundle acceptance.

### Selected candidate and primary evidence

Recommend `las = { version = "=0.11.2", default-features = false }` for this first
boundary. The release listing reports 2026-10-27; the version-tagged manifest
confirms 0.11.2, MIT, Rust edition 2024, no default features, and optional `laz` /
`laz-parallel`. It declares no `rust-version`; edition 2024 alone is not a tested
minimum compiler version. Source uses let-chains, so do not infer Rust 1.85
compatibility from the edition. Local Rust 1.98.1 compatibility remains uncompiled.

Primary sources inspected (all las-rs source links pinned to `v0.11.2`):

- [Release listing](https://docs.rs/crate/las/0.11.2),
  [manifest](https://github.com/gadomski/las-rs/blob/v0.11.2/Cargo.toml),
  [MIT notice](https://github.com/gadomski/las-rs/blob/v0.11.2/LICENSE.txt).
- [Reader API](https://github.com/gadomski/las-rs/blob/v0.11.2/src/reader/mod.rs),
  [uncompressed reads](https://github.com/gadomski/las-rs/blob/v0.11.2/src/reader/las.rs),
  [column accessors](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point_data.rs).
- [Raw header](https://github.com/gadomski/las-rs/blob/v0.11.2/src/raw/header.rs),
  [high-level header](https://github.com/gadomski/las-rs/blob/v0.11.2/src/header/mod.rs),
  [builder](https://github.com/gadomski/las-rs/blob/v0.11.2/src/header/builder.rs),
  [CRS](https://github.com/gadomski/las-rs/blob/v0.11.2/src/crs.rs),
  [VLR](https://github.com/gadomski/las-rs/blob/v0.11.2/src/vlr.rs).
- [Transforms](https://github.com/gadomski/las-rs/blob/v0.11.2/src/transform.rs),
  [Point conversion](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point/mod.rs),
  [class wrapper](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point/classification.rs),
  [writer](https://github.com/gadomski/las-rs/blob/v0.11.2/src/writer/mod.rs),
  [format](https://github.com/gadomski/las-rs/blob/v0.11.2/src/point/format.rs).

| Operation | Exact selected API | Ownership / error | Source above |
|---|---|---|---|
| Raw preflight | `las::raw::Header::read_from<R: Read>(R) -> las::Result<raw::Header>` | Owned header; `las::Error`; rewind same handle afterward | Raw header |
| Local open | `las::Reader::new<R: Read + Seek + Send + Sync + 'static>(R) -> las::Result<Reader>` over `BufReader<File>` | Reader owns handle; `las::Error` | Reader API |
| Convenience open | `Reader::from_path<P: AsRef<Path>>(P) -> las::Result<Reader>` | Buffered internally, but our preflight uses `new` to keep one handle | Reader API |
| Header | `Reader::header(&self) -> &Header` | Borrowed; copy selected metadata before returning it | Reader API |
| Bounded block | `Reader::read_points(&mut self, n: u64) -> las::Result<PointData>` | Owned raw slab; zero length means exhausted; read error is distinct | Reader API / uncompressed reads |
| Coordinate columns | `PointData::{x,y,z}(&self) -> impl Iterator<Item = f64> + '_` | Iterators borrow slab; yielded values copied into owned Arrow arrays | Column accessors |
| Class column | `PointData::classification(&self) -> impl Iterator<Item = u8> + '_` | Format 6 returns original class byte, including 12; no fallible wrapper conversion | Column accessors |
| Higher-level class conversion (not chosen for reads) | `Classification::new(u8) -> las::Result<Classification>`; `u8::from(Classification)` | Owned; constructor rejects 12 | Class wrapper |
| Metadata | `Header::{transforms,vlrs,point_format}` return references; `version()` / `number_of_points()` return values | Clone CRS VLR data; copy transforms and counts | High-level header |
| Fixture header | `Builder::from((1,4))`, set `point_format = Format::new(6)?`, set transforms; `into_header() -> las::Result<Header>` | Owned; fallible format/header construction | Builder / format |
| Fixture writer | `Writer::new(Cursor<Vec<u8>>, Header)`; `write_point(Point) -> las::Result<()>` | Owns cursor; format 6 requires `gps_time: Some(0.0)` | Writer / Point conversion |
| Finalization | `Writer::into_inner(self) -> las::Result<W>` | Consumes writer, closes/re-writes header, returns cursor at start; propagate error | Writer |

Use the bounded slab and column accessors rather than `PointData::points()`.
The higher-level `Point::new` clears overlap class 12 before converting its class
wrapper. Direct format-6 class access preserves all 256 byte codes without masking
or normalization. Codes are bytes, not a promise that every code has a valid ASPRS
semantic label. Test code 12 and 255 through library raw-record/slab facilities in
004b/004c; the ordinary fixture writer only needs supported classes 2 and 3.
No handwritten binary offset decoder is needed in the adapter.

`read_points(B)` uses `read_exact` for the requested count capped by the header's
remaining count. A truncated requested block errors instead of yielding its
prefix; source inspection is not execution evidence. EOF follows the declared
point count, so bytes beyond it are not proof of extra valid points. This boundary
does not promise complete LAS conformance or detect every false header count.

### Support, metadata and failure matrix

| Boundary | Proposed rule for 004b/004c |
|---|---|
| Source | One immutable local regular file, or owned test bytes; <= 1 MiB. No URL, directory, device, compressed source or remote I/O. Enforce size before parsing. |
| Format | Exactly raw version 1.4, raw format byte 6, record length 30, no extra bytes or EVLRs. Reject other versions, compression bits, COPC and extensions explicitly. |
| Preflight | Use library raw header on the same handle, check signature/version/format/length, header size and point offset within file, and zero EVLR count; rewind before high-level open. Compare high-level version/format to the checked values. High-level `Header::new` can upgrade inconsistent version metadata, so it alone is insufficient evidence of original version. |
| Transforms | Preserve three original scales and offsets; require finite positive scales and finite offsets. No reprojection, unit conversion, axis swap, or second transform. |
| CRS | Copy every `LASF_Projection` regular VLR as opaque `las::Vlr` values (including record IDs and data bytes). Preserve WKT bytes, including terminators; no lossy text conversion or WKT/GeoTIFF interpretation. Multiple records remain multiple. EVLR CRS is unsupported at this stage. |
| Units / axes | In-file units and CRS axis semantics remain unknown even with opaque CRS records; array order is stored X/Y/Z. The fixture recipe separately declares synthetic Cartesian metres, no geographic CRS. Do not insert this declaration into inferred file metadata. |
| Identity | Preserve supplied path as `Option<PathBuf>` (None for test bytes), raw version/format and declared point count. A path is a locator, not an immutable content hash or permission to print it. |
| Null / numeric rows | Four non-null fields: Float64 x/y/z, UInt8 classification. LAS format 6 supplies all four. Reject nonfinite decoded XYZ; preserve class byte and duplicate occurrences in file order. Other point attributes are deliberately omitted, not used as filters. |
| Requests | `MAX_BATCH_SIZE = 1024`; reject 0 or >1024 before allocation/read/state inspection, including at EOF or after failure. Invalid request leaves state unchanged. |
| Success | Return owned `Some(RecordBatch)` with 1..=B rows, then stable `None`; valid zero-point source has schema and immediate `None`. Source remains read-only. |
| Invalid request | Existing `DataFusionError::Plan`; does not poison reader. |
| Unsupported source | `DataFusionError::NotImplemented`; failed constructor returns no reader. Includes format/features, oversized source and unsupported raw-header shape. |
| I/O or decoding | `DataFusionError::External` preserving boxed `std::io::Error` or `las::Error`; empty/malformed bytes are errors, not zero-point sources. |
| Invalid values | `DataFusionError::Execution` for invalid transforms/decoded values. Header rejection fails construction; row failure poisons reader. |
| Allocation / Arrow | Reuse `ResourcesExhausted` for fallible column reservation before reading; leave state unchanged there. Propagate Arrow construction failure and poison after consumption. |
| Post-read failure | Discard entire in-progress batch; permanently failed reader. Later valid requests return `Execution` explaining that a prior failure requires reopening; preserve original cause on first error. Never return `None` as recovery. |

The size/offset/EVLR restrictions bound this tiny exercise; they do not certify a
production parser for arbitrary hostile files or a process memory limit. Use
checked arithmetic for offset/count relationships. Do not prevalidate the entire
point payload at open: 004c must exercise a genuine read-time truncation error.

### Fixture recipe, files and API

Keep the [five-row arithmetic](#sketches-and-independent-fixture-arithmetic) as the
independent oracle. Row E is `9 * .25 + 1000 = 1002.25`; full Z sum is
`100+101+101+102+101 = 505`; selected A/B/C sum is `302`. Preserve B and C separately.
Writer inverse quantization is `round((decoded-offset)/scale)`; these exact binary
fractions map back to the specified integers with no rounding ambiguity.

Build the fixture only in the assigned implementation lesson: LAS 1.4 format 6,
quarter-unit transforms, the five explicit decoded rows/classes, GPS time 0 for
each point, other attributes left at matching defaults, no CRS VLRs or EVLRs.
Finalize explicitly with `into_inner()?`, then extract bytes. Valid empty uses the
same finalized header and no points. Recipes and expectations are versioned text;
no binary dataset is approved for Git. Temporary path tests use a task-owned unique
directory; a retained demonstration uses create-new semantics under
`data/raw/synthetic_reader/v1/<unique-run>/fixture.las`. No fixture exists yet.

Proposed signatures (design sketch, **not compiled or implemented**):

```rust
// In rust/spatial-core/src/reader.rs; imports omitted.
pub const MAX_BATCH_SIZE: usize = 1024;
pub struct LocalPointReader { /* private reader, metadata, schema, state */ }
pub struct CoordinateMetadata {
    pub source_path: Option<PathBuf>,
    pub las_version: (u8, u8),
    pub point_format: u8,
    pub declared_point_count: u64,
    pub scales: [f64; 3],
    pub offsets: [f64; 3],
    pub crs_vlrs: Vec<las::Vlr>,
    // Units and CRS axis meaning are unknown; native coordinates are unchanged.
}
impl LocalPointReader {
    pub fn open(path: impl AsRef<Path>) -> datafusion::error::Result<Self>;
    pub fn schema(&self) -> SchemaRef;
    pub fn metadata(&self) -> &CoordinateMetadata;
    pub fn next_batch(&mut self, batch_size: usize)
        -> datafusion::error::Result<Option<RecordBatch>>;
    // Private helper shares preflight/open for owned Cursor<Vec<u8>> unit fixtures.
}
```

Use `reader.rs` plus inline focused tests, `lib.rs` export, manifest and lockfile
in 004b. Keep byte construction private; no public generic reader framework.
004c adds `examples/read_points.rs` and a separate explicit fixture generation
example `examples/write_reader_fixture.rs` so opening never creates input.
Use the same explicit recipe; do not repurpose the seeded Arrow generator as LAS.
Neither query functions nor their metre-only contract change in this assessment.
Opaque file metadata alone does not authorize passing arbitrary rows to them.

Verification proposed for 004b: every expected row/class, 2/2/1 split, B=1/10/1024,
owned batch after reader drop, empty source, repeated EOF, invalid sizes without
progress, nonfinite transforms/rows, preserved class 12/255, terminal read failure.
004c adds CRS VLR byte preservation and missing CRS, unsupported raw version/format/
extra bytes/EVLR/compression, size/path/header failures, truncation after a prior
successful batch, and the explicit five-row local demo. Reuse coverage across
lessons; do not duplicate tests just to fill the tables.

### Alternatives and bounded setup proposal

Plain LAS is selected for this first exercise because it separates integer/metadata
correctness from compression and hierarchy. COPC immediately would add a compressed
indexed fixture and traversal/LOD decisions before this boundary is established.
A custom decoder duplicates established machinery and remains excluded.

[las-rs 0.11.2 docs](https://docs.rs/las/0.11.2/las/) now also expose a COPC reader;
that is a future evaluation option, not a promise to add another decoder.
[copc-rs 0.5.0](https://docs.rs/copc-rs/0.5.0/copc_rs/) is a separate
reader/writer project with bounds/LOD selection. The
[360-geo repository](https://github.com/360-geo/copc) instead describes async
`CopcStreamingReader` / `ByteSource` and futures without a Send requirement.
Neither has been installed or verified here. Choose the future COPC extension
only at its own gate; no unsafe Send implementation is justified by this comparison.

Observed local setup at assessment time:

| Item | Observation / proposed ceiling |
|---|---|
| Baseline | `531cd30796fad09fb8de53dc14b2099ff9bc4996`; branch `feature/004-local-reader`, same merge-base as `main`; clean before documentation edits |
| Toolchain | `rustc 1.98.1 (48a229cea 2026-09-01)`; `cargo 1.98.1 (797e8a9bc 2026-08-05)`; local macOS filesystem |
| Disk | `df -h .`: 161 GiB available; existing target 4.7 GiB; Cargo registry 207 MiB (rounded tool output) |
| Cache reuse | `~/.cargo/registry`, existing `rust/spatial-core/target`; no second environment/build tree |
| Missing | `las` and direct dependency `byteorder` absent from source cache and current lockfile |
| Available direct dependencies | Locked/cached chrono 0.4.45, log 0.4.35, num-traits 0.2.19, thiserror 2.0.21, uuid 1.29.3 satisfy manifest ranges |
| Expected change | las + byteorder plus any resolver-required missing packages; no laz/native compression build. Upstream dev-only criterion/tempfile are not our runtime dependencies. |
| Estimate | Source retrieval likely a few MiB; incremental build likely minutes using existing artifacts. Unmeasured estimates; changed features/platform linkage can cause larger rebuilds. |
| Setup ceiling proposed | <=20 MiB new compressed package downloads and <=100 MiB cache growth for initial fetch; stop for a revised decision if resolution exceeds it. Retain outer 2 GiB cache / 6 GiB target growth limits, two jobs, >=12 GiB starting free, stop below 3 GiB observed free. |

**No installation is authorized or performed by this assessment.** Accept this
concrete setup with 004a before fetching the missing packages in 004b. Request
network/cache access through supported permissions, review the resolved diff, then
use the existing locked/offline library test command in the bundle. Do not silently
retry an offline miss online. No new system tools or global configuration changes.

## Lesson 004a retrospective (Phase 3 — review)

**Assessment complete; human-accepted on 2026-12-09.** No human implementation attempt
was claimed. Agent assessed tagged source and current project interfaces, finalized
a proposed contract/setup and revised downstream preparation. The teaching
companion is [004a walkthrough](004a_walkthrough.md).

| Acceptance criterion | Actual evidence / status |
|---|---|
| Concrete source/features/costs | v0.11.2 manifest/license/APIs inspected; cache/disk/toolchain measured; bounded missing-package setup proposed, not accepted yet |
| Coordinate/class/metadata meaning | Existing five-row arithmetic independently rechecked; class-byte accessor avoids wrapper normalization; metadata/support/error matrix recorded |
| Implementable batching/ownership | Actual bounded slab and column APIs inspected; owned Arrow contract and terminal errors designed, not compiled |
| Setup and next step accepted | Human explicitly approved 004a and separately delegated 004b on 2026-12-09; “Lesson 004a ready” granted |

Verification on 2026-12-09 at baseline `531cd30796fad09fb8de53dc14b2099ff9bc4996`
with only the described documentation changes: `git status --short --branch`,
`git rev-parse HEAD`, `git merge-base HEAD main`, `df -h .`, `du -sh` for existing
target/registry, `rustc --version`, `cargo --version`, and focused source/cache/
lockfile inspection. `tools/.venv/bin/python tools/repo_map.py --check` passed at
entry. Final checks: `git diff --check`, local Markdown target/contract inspection,
independent five-row arithmetic, and refreshed repository-map freshness all passed
after the documentation edits. An initial diff check found a trailing blank line;
it was removed before the passing check.
Primary documentation was browsed; versioned source was read with bounded curl
requests into `/tmp/004a-*` when docs.rs detail pages failed or returned mixed
latest versions. These were source reads, not Cargo package installation.
Local Beacon lookup initially failed opening SQLite in the sandbox; the approved
local retry returned no matching reviewed memory. No uploads occurred.

No Cargo build/test, dependency resolution/fetch, fixture generation, benchmark or
adapter implementation ran. Source inspection does not prove runtime correctness,
minimum compiler compatibility, complete format conformance, or future Send/SQL
integration. These were the assessment limits at its checkpoint. The human subsequently
accepted 004a, including the concrete contract/setup, and separately assigned 004b
on 2026-12-09. See [004b execution](004b_bounded_arrow_reader.md) for setup and runtime
evidence; it does not retroactively change the assessment evidence above.
