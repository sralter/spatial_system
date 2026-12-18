# Lesson 006b — Connect safe candidate selection to exact residual filtering

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-18T22:48:45Z

> **Sprint:** 006 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — complete; human accepted 2026-12-18 · **Handoff:** “Lesson 006b ready” — granted 2026-12-18

**Requires:** Explicit human acceptance of 006a — **met 2026-12-16** ([contract](006a_copc_selection_contract.md#assessment-result--accepted-contract-for-006b), [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md)).
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/006-selective-copc` → `main` (exists; created from `main` at `7b14fd8`).
**Ownership:** On 2026-12-18 the human approved this plan and delegated 006b implementation to the agent (“You can proceed to implementing 006b”), without a human attempt. Teaching companion: [006b walkthrough](006b_walkthrough.md). 006c is not delegated.

## Objective

Implement only the accepted COPC candidate adapter and narrow filter-support
contract, preserving full-scan fallback and exact SQL semantics.

**Done when:** Supported spatial bounds reduce candidate work on the accepted
fixture, while residual filtering gives the independent expected answer and
unsupported input still scans conservatively.

## Why this lesson exists

An optimization is a correctness-preserving reduction of work, not a different
query. The exact query remains DataFusion's responsibility; our integration only
chooses which source records might need to reach it.

## Context walkthrough — inspect actual contracts before editing

Read accepted 006a's [contract](006a_copc_selection_contract.md#assessment-result--accepted-contract-for-006b)
(§1–§7) and the implemented Sprint 005 provider in `src/source.rs`:
`LocalPointTable::open`, `load_batches` (row ceiling `MAX_MATERIALIZED_ROWS`, Arrow
byte ceiling `MAX_ARRAY_BYTES`) and `scan`, which currently ignores `_filters` and
`_limit`. `LocalPointTable` does not override `supports_filters_pushdown`, so every
filter is Unsupported today. `LocalPointReader::open` (`src/reader.rs`) rejects
COPC with `NotImplemented`; keep that behavior. A proposed `src/copc.rs` module may
own the copc-rs adapter; provider changes stay in `src/source.rs`.

The forms DataFusion 56 offers are already observed (006a §4): top-level `AND` is
split, integer literals arrive as `Float64`, `BETWEEN`, reversed operands and
`NOT (x < c)` are normalized to `col >=/<= lit`, while `OR`, casts and arithmetic
arrive unchanged. Match only `col(x|y|z) >= lit Float64(finite)` and
`col(x|y|z) <= lit Float64(finite)`; do not parse formatted SQL text or match
Debug strings. This is an expression-tree match over a small typed subset, not a
new SQL parser. Re-run `probe_filter_pushdown` if the DataFusion version changes.

## Approach and alternatives

Use copc-rs 0.5.0's existing selection: `CopcReader::points(LodSelection::All,
BoundsSelection::Within(bounds))`, or `BoundsSelection::All` when no bound was
extracted. Fill unbounded sides with the root cube and clamp every bound into it
before calling `points()` (a literal such as `1e12` otherwise fails with
`InvalidInverseTransform`). No special case is needed for min > max. Keep a
same-source full-scan mode (`BoundsSelection::All`) as the reference, under the same
application ceilings, and build the 005 schema/metadata contract from the COPC
header.

Ownership and errors follow 006a §1 and §5: open the reader, create the `PointIter`
and drain it inside one synchronous function (as `load_batches` does), never across
`.await`. Run the iteration under `catch_unwind(AssertUnwindSafe(..))` and turn a
panic into `DataFusionError::Execution`. Turn `new`/`points()` errors into
`External`. Add a static `Send` assertion for the reader type, which 006a did not
compile-check. Accept single-page hierarchies only (ADR 0003 risk).

Dependency setup: copc-rs and `las09` (`las =0.9.5`) move from dev-dependencies to
dependencies. They are already cached, so the change needs no download, but it
changes the library's dependency tree.

Return Inexact for a filter that actually contributes safe candidate pruning, not
Exact. Return Unsupported for the rest, including `>`, `<`, `=`, non-finite
literals (NaN would drop rows; 006a §4) and `classification`. The response vector
must correspond in order and length to input filters, and the function must be
pure: DataFusion called it twice per planning. Retain DataFusion residual evaluation; false
positives and another class must not leak into the aggregate. Even if a reader
claims exact point filtering, this first task does not upgrade that promise without
separate numeric/boundary evidence and agreement.

Apply projection only in a way consistent with filter needs. If the source itself
needs an axis to select/filter records, that column can be required internally even
when absent from final projection. Let DataFusion keep residual-filter columns in
its own scan projection; verify the resulting plan and behavior rather than
assuming every request contains all four fields. Preserve count-only row counts.
Ignore unsafe limit pushdown; a limit on final output is not a bound on raw rows
needed before residual filtering or aggregation.

## Sketches — incomplete extractor and scan flow

```text
analyze(filter):
  recognized direct finite axis bound -> safe constraint
  recognized positive AND -> combine only necessary constraints
  unsupported shape -> no pruning contribution, retain residual

scan:
  accepted safe constraints -> conservative candidates (or full scan fallback)
  read all required full-resolution candidate records
  enforce existing source/resource/error rules
  emit owned rows to delegated physical scan
  DataFusion residual predicate -> aggregate
```

Start with one direct x lower bound, then upper bound, then another axis, then
several filters on one side (take the maximum lower and minimum upper).
Intersecting necessary constraints is safe; interpreting an arbitrary OR as that
intersection is not. Contradictory bounds need no special case: copc-rs returns
zero rows after decoding a few overlapping nodes (observed in 006a). The safe
fallback is full scan plus residual.

Do not create a second manual point predicate solely to “make the tests pass.”
Candidate boxes can contain nonmatching points. The architecture is designed to
allow that, and the residual is what makes the final answer exact.

## Human implementation route and progressive hints

1. Implement extractor tests with explicit supported/unsupported typed expressions,
   before touching real I/O. Reversed operands are normalized by DataFusion before
   the provider sees them; a hand-built reversed `Expr` should fall back to
   Unsupported.
2. Test box selection using a small conceptual hierarchy: disjoint, touching,
   overlapping and unknown bounds. These fakes check the math, not the real format.
3. Connect the actual reader and run the accepted fixture v1 in both modes. Use
   Q1–Q5 and their hand-derived rows from 006a §7.
4. Register the provider and assert exact SQL answers plus presence/behavior of a
   residual predicate. A raw candidate count need not equal final count.
5. Add unavailable/corrupt chunk behavior and ensure no successful partial answer.

If counts drop unexpectedly, compare candidates against known expected row
occurrences before inspecting AVG. If class-6 points leak into a class-2 query, inspect filter-support
classification and the residual. If pruning selects nothing for an unknown
expression, the fallback is probably unsafe. If bytes/counters are zero, confirm
instrumentation is observing the reader rather than just the planner. The accepted
signals are `PointIter::size_hint` (planned decodes) and bytes requested through a
counting `Read` (006a §6); neither is disk I/O.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Narrow typed-expression analysis | Supported finite direct bounds and explicit unsupported cases. |
| 2 | Candidate adapter using existing hierarchy | Touching/unknown candidates kept; no new index or sampling. |
| 3 | Provider support/projection/limit integration | Inexact/Unsupported per input; residual semantics intact. |
| 4 | Real fixture and failure checks | Fixture v1 Q1–Q5 match hand rows; fewer planned decodes/requested bytes on a selective query; caught panic is an error. |

## Acceptance criteria

No false-negative pruning; all-resolution records and duplicates retained; exact
count/accepted-mean answers agree with independent rows and the full-scan mode;
unsupported filters fall back; resource/reader failures remain errors. Synthetic
hierarchy tests alone cannot establish real COPC integration. Record actual counters
with their layer/limitations, and run relevant regression/lint/format checks.

## Out of scope

Exact pushdown claims, arbitrary expression rewriting, custom hierarchy formats,
parallel fetch, remote/network I/O, early row limit and an optimization benchmark.

## Decisions before assignment (human, 2026-12-16)

1. **Fixture in tests — accepted.** Tests regenerate fixture v1 from the shared
   recipe with copc-rs's writer into a collision-safe temporary directory (rows and
   node membership are reproducible; byte offsets are not). The recipe moves out of
   `examples/common/` to a location both tests and examples can share; the examples
   are updated to use it. The retained run under `data/` stays as 006a evidence.
2. **COPC entry point — accepted.** An explicit COPC constructor; the accepted 005
   `open` and `LocalPointReader` keep rejecting COPC unchanged.
3. **Forking copc-rs — permitted when needed.** The human approved forking and
   improving copc-rs if that is what this project needs to use it correctly. This is
   a fallback, not the plan: 006b uses released 0.5.0 unless a concrete blocker is
   observed. A fork would be a scope change: stop, record the blocker and the
   smallest fix, update ADR 0003 (source, pin, licence notice, upstream plan) and get
   human agreement on the fork's location before changing the dependency. Known
   candidates are the unwrap-based panics (handled today by `catch_unwind`) and the
   untested multi-page seek (outside 006b's single-page scope).

## Assumptions and handoff

This lesson was refreshed on 2026-12-16 against revision `8194e0f` (006a, committed by the
human on the working branch). Recheck APIs if either changes. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 006b ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 006b retrospective (Phase 3 — review)

### Summary

Implemented by the agent on 2026-12-18 under explicit delegation. Selective COPC
scans now run through SQL: accepted `x|y|z >= / <=` bounds are Inexact, copc-rs
skips disjoint nodes, and DataFusion's retained residual gives the exact answer.
On fixture v1, every query matched its hand-derived rows in both Selective and
FullScan modes. Bounded queries planned 7, 8, 4 or 7 of 10 decodes, and the
decoder requested fewer bytes. **Human review and acceptance are pending.**

| Artifact | Purpose |
|---|---|
| `src/copc.rs` (+ `src/copc/tests.rs`, 12 tests) | Filter matcher, bounds/clamp, single-page and consistency guard, panic-safe scan, `CopcScanStats` |
| `src/source.rs` (+ 5 tests in `src/source/tests.rs`) | `open_copc`, `CopcScanMode`, `supports_filters_pushdown`, `load_copc_batches`, `last_copc_scan`; shared `Materialized` ceiling helper |
| `src/reader.rs` | `point_schema()` and crate-visible `MAX_SOURCE_BYTES`, shared with COPC; LAS behavior unchanged |
| `src/tools/copc_fixture.rs` | Fixture v1 recipe and writer, moved from `examples/common/`; test-only `TempFixture` |
| `examples/write_copc_fixture.rs`, `inspect_copc_fixture.rs`, `probe_filter_pushdown.rs` | Now use the library recipe; `examples/common/` removed |
| `Cargo.toml` | copc-rs `=0.5.0` and `las09` (`las =0.9.5`) moved to `[dependencies]`; lockfile unchanged |

### Agent decisions and deviations

- **Fork not needed.** Released copc-rs 0.5.0 met every 006b need; no blocker arose.
- **Single-page guard reads one field.** Before copc-rs opens the file, the guard
  reads each root-page entry's point count with the las 0.11 header. A `-1` (page
  pointer) is NotImplemented, so copc-rs never follows its suspect page seek. It
  also requires the counts to sum to the declared count; a mismatch would silently
  drop points. The guard refuses files and does no traversal. It inspects the last
  hierarchy record, as copc-rs does.
- **No fake-hierarchy tests** (plan step 2). The node-intersection test belongs to
  copc-rs, so a project copy would test code that never runs. Touching, disjoint
  and overlapping cases run against the real fixture instead (Q2 face, Q5 root
  only, clamped `x >= 1e12`).
- **Evidence API.** `last_copc_scan()` exposes the accepted signals for tests and
  006c. It is a diagnostic: concurrent scans overwrite it.
- **Per-scan revalidation.** Each scan re-reads the header and hierarchy (las 0.11,
  then copc-rs) before decoding. Those reads are not counted in `requested_bytes`,
  which covers point decoding only.
- **Behavior-preserving refactors.** The LAS row/byte ceiling loop moved into
  `Materialized` and the schema into `point_schema()`. All 52 earlier tests pass
  unchanged.
- **Corrected test expectation.** I first guessed 4 planned decodes for clamped
  `x >= 1e12`. The test failed; deriving it by hand gives 7: the face x = 1016
  touches the root (4), node (1,0,0) (1) and node (1,1,1) (2). The code was
  right and the guess was wrong.

### Acceptance rubric

| Criterion | Result | Evidence |
|---|---|---|
| No false-negative pruning | Every hand-derived match present, incl. touching face f1 | `selective_scans_keep_every_match…`; SQL matrix |
| All-resolution records and duplicates | Root and level-1 rows; a1/a2 both kept | `full_scan_returns_every_level…`; `batches_respect…` |
| Exact answers = independent rows = full scan | 8 SQL queries × 2 modes; COUNT/AVG 4 / 101.75 | `copc_selective_and_full_scan_sql_agree…`; `copc_count_mean_limit…` |
| Independent decoder | las 0.11 + laz 0.13 decode = recipe | `full_scan_returns_every_level…` |
| Unsupported filters fall back | `>`, `<`, `=`, NaN, class, OR, casts: Unsupported; plans 10/10 | `axis_bound_recognizes…`; `copc_filter_support…` |
| Residual retained | `FilterExec` present with Inexact filters | `copc_inexact_filters_keep…` |
| Failures are errors | Read failure inside copc-rs → Execution (caught panic), zero batches; truncation, size, plain LAS, multi-page, count mismatch, change, ceilings | `read_failure…`; `truncated…`; `multi_page…`; `copc_ceilings…` |
| Skipped work observed | Planned decodes 7/8/4/7 of 10; requested bytes below full scan | Adapter and SQL tests |
| `Send` checked | Compile-time assertion on `CopcReader<Counting<BufReader<File>>>` | `copc_reader_over_the_production_source_is_send` |
| Human acceptance | **Accepted 2026-12-18** | Human: “I read through the 006b work … and approve” |

### Verification — 2026-12-18

Revision `8f30670` on `feature/006-selective-copc` plus this uncommitted diff.
macOS ARM64; Cargo 1.100.1 (the toolchain changed since 006a's 1.98.1; invoking
`rustc` directly reported a missing rustup component, while Cargo builds worked);
DataFusion 56.0.0; copc-rs 0.5.0; las 0.9.5 / 0.11.2; laz 0.9.3 / 0.13.0. Commands
from `rust/spatial-core`, all `--offline --locked --jobs 2`:

- `cargo build --lib`: passed with no warnings and no lockfile change.
- `cargo test --lib`: **69 passed** (52 earlier + 17 new). A mutation check that
  removed bound clamping made 2 tests fail; the code was then restored.
- `cargo test --examples -- --test-threads=1`: **3 passed** (file_query 1, read_points 2).
- `cargo clippy --lib --tests --examples -- -D warnings`: passed after replacing
  `chunks_exact` with `as_chunks` (one lint).
- `rustfmt --edition 2024` on every changed Rust file: applied.
- `inspect_copc_fixture` on the retained 006a run (SHA-256 prefix `060c178e9c6386bd`,
  unchanged): **all checks passed**. `probe_filter_pushdown`: **all checks passed**.
- `write_copc_fixture` into a new scratch directory outside the repository:
  different byte offsets, same node membership as 006a.
- `file_query` on the COPC fixture: exit 1, `NotImplemented`, as accepted.
- Known warning: linker `__eh_frame section too large`; informational.
- Resources: free disk 126 → 124 GiB; registry unchanged (~264 MB); `target`
  ~8.8 → 10.3 GiB (inside the 6 GiB ceiling; the toolchain change likely forced
  rebuilds). No download.

Not run: multi-page or real-world COPC files, corrupt compressed bytes that decode
without an I/O error, release builds, or any benchmark.

### Gaps and next

Implementation is finished and its checks passed; the human accepted it on
2026-12-18 (committed by the human as `c13b2ac`), granting **Lesson 006b ready**.
These limits carry forward:
- Single-page, ≤ 1 MiB, format-6 sources only, verified on fixture v1 only.
- Each scan's header and hierarchy reads are not counted in `requested_bytes`.
- Stamps detect changes but don't guarantee an atomic snapshot (as in 005).
- The default panic hook prints caught panics to stderr.

006c was delegated the same day. The agent made no commit, push or merge.
