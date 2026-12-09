# Lesson 004a — Choose the decoder, fixture and coordinate contract

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 004 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 004a ready” — not granted

**Requires:** Accepted Sprint 003 and review of this draft.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/004-local-reader` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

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
No candidate has been installed or compiled by this planning pass.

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

## Lesson 004a retrospective (Phase 3 — review)

**Not started.**
