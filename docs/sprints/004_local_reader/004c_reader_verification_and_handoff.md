# Lesson 004c — Verify metadata, failures and one local-file demonstration

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-11T15:21:11Z

> **Sprint:** 004 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — human-accepted 2026-12-11 · **Handoff:** “Lesson 004c ready” — granted

**Requires:** Explicit human acceptance of 004b.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / target:** `feature/004-local-reader` → `main`.
**Ownership:** Human accepted 004b and approved/delegated 004c on 2026-12-10. Agent implements the agreed boundary checks, examples and teaching companion; human reviews the completed result and final Sprint 004 handoff.

## Objective

Complete the first reader's boundary evidence and a tiny local-file example, then
hand the reader contract to Sprint 005 for human acceptance.

**Done when:** The source metadata and failure matrix are checked, the documented
local example works, all affected checks pass and the human accepts Sprint 004.

## Why this lesson exists

Correct five-point coordinates are necessary but not sufficient. A reader that
silently invents a CRS, treats a truncated record as EOF or overwrites its source
is not a dependable query input. This lesson verifies those boundary properties
without adding a second decoder or a broad test framework.

## Context walkthrough — inspect actual 004b before adding tests

Read the implemented adapter's constructor, metadata access, row validation and
EOF/error transitions. Compare each to the accepted 004a matrix. Reuse its tests
where they already establish a criterion; list a gap before adding another case.
The new local example is proposed as `rust/spatial-core/examples/read_points.rs`.
It should open one explicitly supplied synthetic fixture path using the accepted
reader; fixture creation is a separate explicit step, not hidden in library open.

Inspect the [data rule](../../../.rules/pipeline_io.mdc) before creating any retained
file. Tests may use the agreed task-owned temporary resources; retained demo input
uses a unique `data/raw/synthetic_reader/v1/<run>/` location and is then read-only.
Version its recipe/expected table and safe metadata, not its binary dataset by
default. Existing ignored data is not permission to inspect or delete it.

## Accepted 004a contract and 004b evidence

Use the [concrete 004a contract](004a_reader_and_fixture_contract.md#source-assessment-and-proposed-implementation-contract--2026-12-09)
accepted on 2026-12-09: las-rs 0.11.2 with no default/compression features; exactly tiny
uncompressed LAS 1.4 format 6, no extra bytes/EVLRs, 1 MiB source cap; raw-header
preflight before high-level opening; `read_points(B)` and borrowed XYZ/class column
iterators copied into owned Arrow arrays. Preserve every class byte, including 12,
without higher-level `Point` normalization. The matrix fixes metadata/error/state
behavior and request range 1..=1024. It supersedes exploratory point-loop sketches.
004b is implemented with nine reader tests and 30 library tests passing; its
human acceptance was granted on 2026-12-10. 004c is now explicitly delegated. Reuse
the [004b coverage map](004b_bounded_arrow_reader.md#outcome-and-acceptance-evidence)
before adding missing cases.

The explicit fixture-creation example is proposed as `examples/write_reader_fixture.rs`,
separate from `examples/read_points.rs`. Raw CRS regular VLR bytes are preserved;
EVLRs are rejected. Reuse 004b class/batching/error coverage and add only missing
metadata, path, support-boundary, size and truncation cases.

## Approach and alternatives

Build a small verification matrix rather than asserting every possible LAS header
field. At minimum cover supported metadata preservation, absent/unknown CRS, one
unsupported format/feature, a missing path, a malformed header and a source
truncated in point data. Use deterministic byte truncation of a task-owned fixture,
not a confidential real source. Confirm the chosen library actually detects the
case; document detection limits rather than claiming complete format validation.

Do not recover by supplying scale 1, offset 0, class 0 or an assumed CRS. Reject an
invalid/unsupported interpretation explicitly. Unsupported metadata may be
preserved as opaque text or rejected according to 004a; neither option authorizes
silent coordinate transformation. The test fixture's externally declared metre
frame remains distinguishable from an absent in-file CRS/units declaration.

If the reader reports an error after previous successful batches, that execution
is incomplete. The example must return failure and not print a final success
summary for the earlier prefix. Successful EOF should print the total number of
rows, including zero, and identify the native/synthetic frame without dumping all
point records. Keep diagnostics separate from any machine-readable result stream.

## Sketches and expected observations

```text
fixture recipe + unique destination -> source identity / known five rows
read_points(explicit path, B=2)
  -> preserved metadata
  -> batch lengths 2,2,1
  -> successful EOF, total rows=5
truncated copy -> explicit failure, no successful completion summary
```

The example does not yet need SQL or a generic CLI framework. Decide whether to
accept exactly one path argument with standard-library parsing or use a documented
constant in an example; preserve explicit destination/source ownership either way.
Do not introduce a configurable application solely to demonstrate opening a file.

For metadata assertions, compare original scale/offset values exactly for this
binary-exact fixture. Compare raw CRS content according to the accepted library's
serialization behavior; distinguish preserved text from semantically equivalent
normalization. A byte-for-byte WKT expectation is inappropriate if the agreed
writer normalizes it and that behavior is documented. Never assert an EPSG code
that was not actually stored or externally established.

## Human review route and debugging hints

Follow one record all the way: raw integer 9, scale .25, offset 1000 → decoded X
1002.25 → owned Arrow Float64. Then follow one failed record: which call notices
truncation, which error crosses the adapter, and what the example reports. This
is a reading exercise with sources available, not a memorization test.

If a failure test passes only because opening failed for another reason, inspect
the error category and the stage reached. If an empty source fails, confirm the
writer finalized a valid zero-point file rather than producing an empty byte
vector. An empty file and a valid file with zero points are different inputs.

Before handoff, write a short source-of-truth table: supported format/features,
metadata states, ownership, batch/EOF/errors, known validation limits, executed
commands and exact source revision. Link earlier accepted arithmetic instead of
copying another expected dataset into a new report.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Map current tests to the accepted reader matrix | Existing coverage reused; specific uncovered behaviors identified. |
| 2 | Add focused metadata/corruption/path cases | Explicit expected error stage/category and no silent fallback. |
| 3 | Run the tiny local-file demonstration | Published commands, safe source identity, total 5 and batches 2/2/1. |
| 4 | Document contract/limits and request review | Actual retrospective, branch/versions/costs and human acceptance. |

## Acceptance criteria

| Criterion | Evidence |
|---|---|
| Coordinates and metadata retain meaning | Original arithmetic plus exact scale/offset and explicit known/unknown states. |
| Invalid/unsupported sources stay errors | Missing, malformed and truncated cases at relevant boundaries. |
| Example lifecycle is honest | Successful zero/nonzero completion and failed incomplete processing distinguishable. |
| Read-only source and reproducibility | No overwrite; ignored fixture location, recipe/version and independent expected rows. |
| Ready for SQL integration | Scoped checks pass; human explicitly accepts reader/metadata/limits before Sprint 005. |

## Out of scope

SQL provider, COPC hierarchy, real-data download, broad format conformance claims,
CI setup, benchmark tooling and cleanup of retained or historical files.

## Assumptions and handoff

The preparation originated against revision
`d05055fdd96f62f936abc415759061b62d869af6`. 004b is human-accepted; current execution
uses baseline `1057a4c2020bf56e06c336a8d24ddbe68ea30cdb` plus the scoped changes
recorded below. Approval of this assignment does not accept its later result. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 004c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 004c retrospective (Phase 3 — review)

**Implementation and checks complete; result and Sprint 004 acceptance pending.**
The human accepted 004b and approved/delegated this assignment on 2026-12-10.
Approval of the assignment was not acceptance of the resulting implementation.
The agent implemented the scoped checks/examples and
[teaching walkthrough](004c_walkthrough.md); no human attempt is claimed.

### Outcome and source-of-truth handoff

| Boundary | Delivered behavior / evidence |
|---|---|
| Decoder / support | Existing las 0.11.2, no default/compression features; local regular source <=1 MiB, LAS 1.4 format 6, standard header/30-byte records, no extra bytes/EVLRs/COPC. No manifest or lockfile changes. |
| Rows / batches | Owned non-null Float64 x/y/z + UInt8 class; 1..=1024 requested rows; native coordinates decoded once, duplicates/order/all class bytes preserved. Original 004b oracle and lifecycle tests reused. |
| Metadata | Original scales/offsets/count/version/format and supplied path; all regular LASF_Projection VLR identifiers/payloads cloned opaquely, including embedded NUL/non-text bytes and multiple records. Absent CRS stays absent; units/CRS axis semantics remain unknown. |
| Errors / EOF | Invalid size is Plan without progress; unsupported sources NotImplemented; malformed/I/O/decoder errors External with cause; invalid numeric interpretation Execution. A failed read discards its batch and permanently fails; declared clean EOF remains None. |
| Source ownership | Library opens read-only. Public-path test and demo compare original bytes before/after; fixture writer owns a newly created run and uses create-new partial output, explicit finalization/flush, then completion rename. |
| Local demonstration | Version-1 synthetic five-row fixture, 2/2/1 batches, complete rows=5; existing-run creation refused; truncated working copy exits 1 after two batches with no completion summary. |
| Limits | Caller keeps source immutable; path/mtime alone is not a snapshot. No full LAS conformance, semantic CRS validation, EPSG conversion, temporal filtering, complete corruption detection or arbitrary hostile-input guarantee. |

Production reader behavior did not need correction: only its unit-test module
location changed. Existing tests moved unchanged to `src/reader/tests.rs` before
four focused tests were added. The example is a separate crate root, so it uses
an explicit `#[path = "read_points/tests.rs"]` for its child tests. No helpers were
made public to support the move.

| Acceptance criterion | Actual check |
|---|---|
| Coordinates / metadata retain meaning | Existing exact five-row/schema/scale/class tests; new `crs_records_are_owned_opaque_and_do_not_change_coordinates` checks multiple opaque records survive reader drop and leave rows unchanged |
| Unsupported / invalid inputs stay errors | New `unsupported_versions_features_and_offsets_fail_at_open` checks old raw version, compressed flag, format 7, extra bytes, header/point offsets, EVLR declaration and COPC VLR; existing malformed/empty/overflow/transform tests retained |
| Public path behavior | New `local_open_preserves_identity_and_never_changes_source` and `local_missing_directory_oversized_and_malformed_sources_stay_errors` check successful path identity/read-only behavior, NotFound cause, directory/size/header rejection |
| Honest completion | Two `read_points` example tests check successful 0/5-row summaries, 2/2/1 batch lengths and read-time truncation after prior successful batches without a completion summary; actual CLI demo checks nonzero failure status |
| Reproducibility / no overwrite | New explicit writer/reader examples, ignored unique raw/working run, immutable source SHA256/byte comparisons, repeated writer invocation refused |
| Ready for downstream assessment | 34 library tests + 2 reader-example tests pass; scoped Clippy/format pass; actual APIs/limits handed off here. Human final acceptance still required before Sprint 005. |

### Executed checks and provenance

Date: 2026-12-10. Branch `feature/004-local-reader`; baseline
`1057a4c2020bf56e06c336a8d24ddbe68ea30cdb`, clean at entry. Verified state is that
baseline plus the test relocation/additions, two examples, child example tests and
documentation changes in this task. Environment: macOS ARM64, rustc 1.98.1
`48a229cea`, Cargo 1.98.1 `797e8a9bc`, existing target/registry, two build jobs.

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --example read_points --locked --offline --jobs 2
cargo build --manifest-path rust/spatial-core/Cargo.toml --example write_reader_fixture --example read_points --locked --offline --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example read_points --example write_reader_fixture --locked --offline --jobs 2 -- -D warnings
rustfmt --check --edition 2024 --config skip_children=true rust/spatial-core/src/reader.rs rust/spatial-core/src/reader/tests.rs rust/spatial-core/examples/read_points.rs rust/spatial-core/examples/read_points/tests.rs rust/spatial-core/examples/write_reader_fixture.rs
```

Initial formatting/test attempts failed on an extra closing delimiter in a new
path assertion, then on the example crate's test-module lookup. The delimiter was
fixed and the explicit child path added; assertions were not weakened. Final test
result: **34 library tests passed** (0 failures, 0.13 s execution) and **2 example
tests passed** (0 failures). Example build passed (2.51 s reported); scoped Clippy
passed with warnings denied (15.59 s reported). These command observations are not
benchmarks. The successful library-test link retained the existing nonfatal macOS
`__eh_frame` compact-unwind size warning. No dependency download/install, networked
Cargo command or unrelated example/binary suite ran.

The retained run used these actual commands (from repository root):

```sh
cargo run --manifest-path rust/spatial-core/Cargo.toml --locked --offline --jobs 2 --example write_reader_fixture -- data/raw/synthetic_reader/v1/20261210T162300Z-0aae8c34
cargo run --manifest-path rust/spatial-core/Cargo.toml --locked --offline --jobs 2 --example read_points -- data/raw/synthetic_reader/v1/20261210T162300Z-0aae8c34/fixture.las
```

Observed batch lengths: **2, 2, 1**, then `complete rows=5`. The writer identifies
its recipe as `synthetic_reader_v1`, externally declared Cartesian metres with no
geographic CRS. The reader reports native XYZ and unknown in-file units, not a
guessed CRS. Raw fixture is 525 bytes; SHA256
`caf667b71c55d22e3a11d0459733b644f6d9520859f2b6a102e897921d23e28c`.
Its ignored adjacent `manifest.json` records safe recipe/provenance and checks.
The explicit writer recipe lives in `examples/write_reader_fixture.rs`; the
[004a table](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
remains the independent numeric oracle. Writer header defaults may change byte
identity between runs; coordinate correctness does not require identical hashes.

An assert-based Python verification invoked the same writer a second time at the
existing run: exit 1, no success output, original bytes unchanged. It made only a
new **524-byte working copy**, missing its last byte, at
`data/working/synthetic_reader/v1/20261210T162300Z-0aae8c34/truncated.las` and ran the
same read example against it: exit 1, two 2-row batches, diagnostic on stderr and
no completion summary. Source bytes/hash were compared again afterward. No raw
source was edited or removed. Temp unit-test files are owned/disposable and cleaned
on drop; retained raw/working evidence remains ignored and local.

| Storage (`du -sk`, KiB) | Before | After | Growth |
|---|---:|---:|---:|
| Existing package target | 6,011,264 | 6,074,832 | 63,568 (about 62.1 MiB) |
| Existing Cargo registry | 213,452 | 213,452 | 0 |

Free disk (`df -h .`) remained 158 GiB, rounded. Costs are below the accepted cache/
target ceilings and free-space stop condition; no new environment or cleanup.
Repository-map freshness, local document targets, ignored retained artifacts,
scoped formatting and `git diff --check` were checked at final handoff. No commit,
push or merge was performed. Local Beacon recall returned no matching memory;
no uploads occurred.

### Gaps and next

Historical checkpoint; superseded for acceptance by the addendum below.

Human review of 004c's completed work and final Sprint 004 acceptance remain
pending. Same-library writer/reader plus hand-derived values checks our adapter,
not independent LAS-format certification. Unsupported/inconsistent headers can
still have library-specific interpretation limits; EOF follows declared counts,
not a complete structural audit. No allocator/disk-write fault injection,
concurrent-source snapshot, minimum-Rust/other-platform check, real dataset,
compression/COPC, SQL provider or performance claim is delivered.

The human's new requests for EPSG/ST_* support and survey-aware newest/oldest/
closest-time selection are [deferred backlog items](../backlog.md#deferred-spatial-sql-source-check--2026-12-10),
not additions to this implementation. Primary SedonaDB source/docs were checked
only to identify a reuse candidate; no integration was selected or installed.
After final Sprint 004 acceptance, a separately assigned 005a must assess actual
reader/metadata/Send and bounded SQL materialization. Its prerequisites are not
silently granted by this handoff.


### Human acceptance and integration — 2026-12-11

The human confirmed reading the walkthrough and approved completed 004c and the
004 bundle through the explicit instruction to integrate before 005a. Both ready
labels are granted. Local `main` was fast-forwarded to
`04fa82b082b971536ca150969be84767ac663603`, then the successor
`feature/005-local-source-sql` was created. No push, deletion or new commit.

Recheck on macOS ARM64, Rust/Cargo 1.98.1, accepted revision above; only the
human's unrelated uncommitted refresher edit was present:

- `cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --example read_points --locked --offline --jobs 2`:
  34 library tests passed; one example test failed with `AlreadyExists` in
  `examples/read_points/tests.rs:21`. Repeating with an isolated task-owned TMPDIR
  again passed the library suite and hit the same helper failure in the other
  concurrently running example test. Timestamp-only names can collide.
- `cargo test --manifest-path rust/spatial-core/Cargo.toml --example read_points --locked --offline --jobs 2 -- --test-threads=1`:
  both example tests passed. No assertions were removed or source changed.
- Existing linker warning: oversized `__eh_frame` may affect exception unwinding
  performance. No dependency or tool installation; retained datasets were not read.

The parallel test-helper issue is recorded in the backlog for a bounded fix.
The supported reader/metadata/format limitations above remain accepted. This
addendum records the actual new evidence without replacing the original checks.
