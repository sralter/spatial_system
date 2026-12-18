# ADR 0003 — copc-rs 0.5.0 for conservative COPC candidate selection

Created: 2026-12-15T22:11:18Z
Last updated: 2026-12-18T22:24:20Z

**Status:** Accepted by the human on 2026-12-16. Produced by delegated Lesson 006a.
**Context revision:** `7b14fd84a56edf73726d75e9498954bb744698c6` (Sprint 005 closeout on
`main`), plus the uncommitted 006a dependency/example/documentation diff described in
the [006a retrospective](../sprints/006_selective_copc/006a_copc_selection_contract.md#lesson-006a-retrospective-phase-3--review).
**Implementation revision:** `8194e0f` (006a assessment probes only); library adoption in 006b, uncommitted on top of `8f30670` (2026-12-18) and pending review. No fork was needed.

## Context

[ADR 0001](0001-prioritize-selective-copc-sql.md) prioritizes conservative COPC
selection under SQL. The accepted Sprint 005 provider reads only uncompressed
LAS 1.4 format 6 (≤ 1 MiB), rejects COPC metadata and leaves every predicate to
DataFusion. Sprint 006 needs a released reader that can skip irrelevant COPC
chunks without changing the exact answer, and a valid multichunk fixture.

On 2026-12-15 the human approved downloading copc-rs and its dependency tree,
enabling the existing `las` crate's `laz` feature for an independent full scan,
a synthetic engineering-CRS label for the fixture, and converting copc-rs panics
into errors with `catch_unwind`.

## Decision

Use **copc-rs 0.5.0** (MIT/Apache-2.0, released 2025-05-15) as the COPC hierarchy
selector and decoder for Sprint 006, through `CopcReader::points(LodSelection::All,
BoundsSelection::Within(..) | All)`. Do not write a COPC parser, traversal or index.

- Pin `las09 = { package = "las", version = "=0.9.5" }`. copc-rs requires `las
  ^0.9.2`, but `las` ≥ 0.9.6 moved to `laz` ≥ 0.10 and copc-rs 0.5.0 then fails to
  compile (`LazVlr` type mismatch, observed). 0.9.5 is the last 0.9.x on `laz ^0.9.1`.
- Keep the project's `las =0.11.2` with `features = ["laz"]` as the independent
  full-scan baseline over the same immutable file (las 0.11 + laz 0.13 do not use
  copc-rs's traversal or its laz 0.9 decoder).
- Run copc-rs iteration inside `std::panic::catch_unwind`; convert a panic to a
  DataFusion `Execution` error and discard that reader.

## Rationale

copc-rs is the only released Rust crate inspected that both reads and writes
COPC. Source inspection of 0.5.0 (`src/reader.rs`) and the 006a probes show:

- Full-resolution traversal: `LodSelection::All` includes every level; children are
  visited even when a node has zero points (COPC semantics); internal-node points
  are returned. Observed: root 4 rows + level 1 6 rows = 10 of 10.
- Conservative node test: `bounds_intersect` skips only on strict `<`/`>`, so
  touching faces stay candidates. Observed in the fixture's touching-face query.
- Conservative raw conversion: query bounds become raw integers with
  `Transform::inverse` using `round()`. Any integer rounding lies between floor and
  ceil, so no point satisfying the native-frame inequality is excluded.
- Inclusive point filter in raw space; DataFusion's residual still decides results.
- A measurable skipped-work signal exists without forking: `PointIter::size_hint`
  (planned decode count) and bytes requested through a caller-supplied `Read`.

## Alternatives considered

- **360-geo copc-streaming**: documents non-Send async futures and was not adopted
  for local synchronous selection; not inspected at source level in 006a.
- **copc-rs with no independent baseline**: fewer crates, but selective and full
  scans would share one traversal/decoder. Rejected by the human for independence.
- **Custom traversal or `laz` chunk access**: duplicates hierarchy logic the plan
  excludes and would claim a project-owned algorithm without a need.
- **PDAL/untwine for fixtures**: native tools not installed; larger setup.

## Assumptions

- A COPC writer places every point inside its node's closed cube and the root cube
  contains all points. Verified only for the 006a fixture (writer containment
  check); copc-rs's own traversal also relies on it.
- The source is immutable while read; no snapshot identity is proven (as in 005).
- `panic = "unwind"` (Cargo default; the manifest sets no panic strategy).

## Invariants

- All exact matches ⊆ decoded candidates; DataFusion's residual filter is retained.
- No level, resolution, sampling or point-count cap is applied to analytic scans.
- Only finite native-frame Float64 literals become bounds; unbounded sides and
  out-of-range literals are clamped to the root cube before `points()`.
- copc-rs errors and caught panics surface as query errors, never empty success.

## Consequences and risks

- Two `las` (0.9.5, 0.11.2) and two `laz` (0.9.3, 0.13.0) versions build. Observed
  cost: ~55 MB registry, ~0.99 GiB target growth (including three example binaries).
- `PointIter::next` unwraps seek/decompress/parse errors (`reader.rs:386–397`);
  a corrupt or failing source panics inside copc-rs. Caught panics still print the
  default panic message to stderr.
- Hierarchy pages: `CopcReader::new` seeks child pages at `entry.offset -
  root_hier_offset` (`reader.rs:124`), while the COPC spec defines absolute offsets.
  Multi-page hierarchies may be misread. **Inference from source, not tested**; the
  fixture has one page. Treat any non-fixture COPC source as outside the verified
  envelope until checked.
- copc-rs 0.5.0 is the latest release; upstream maintenance cadence is uncertain.
- Corrupt compressed bytes may decode to wrong values rather than fail; not probed.

## Revisit when

The human permitted (2026-12-16) forking copc-rs if a concrete blocker requires it;
that would revise this ADR before the dependency changes. A copc-rs release fixes the panics/page offsets or moves to current `las`/`laz`;
real (non-fixture) COPC data is proposed; remote/range reads are scoped; or the
dual-version build cost becomes material.

## Evidence

[006a retrospective](../sprints/006_selective_copc/006a_copc_selection_contract.md#lesson-006a-retrospective-phase-3--review)
and [006a walkthrough](../sprints/006_selective_copc/006a_walkthrough.md).
