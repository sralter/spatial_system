# Lesson 004c — Verify metadata, failures and one local-file demonstration

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T22:50:49Z

> **Sprint:** 004 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 004c ready” — not granted

**Requires:** Explicit human acceptance of 004b.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/004-local-reader` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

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
human acceptance is pending. No implementation of 004c is assigned here. Reuse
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

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 004c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 004c retrospective (Phase 3 — review)

**Not started.**
