# Lesson 006a — Choose the COPC source and prove conservative selection rules

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-16T23:23:27Z

> **Sprint:** 006 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 3 — complete; human accepted 2026-12-16 · **Handoff:** “Lesson 006a ready” — granted 2026-12-16

**Requires:** Accepted Sprint 005 and review of this draft.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/006-selective-copc` → `main`; at kickoff it pointed at `main` = `7b14fd84a56edf73726d75e9498954bb744698c6` (Sprint 005 integrated).
**Ownership:** On 2026-12-15 the human approved this assignment, waived their attempt and delegated 006a only to the agent. Teaching companion: [006a walkthrough](006a_walkthrough.md). 006b/006c are not delegated.

## Objective

Accept one local COPC reader/fixture route, a conservative candidate-selection
contract and the integration/resource changes needed before selective code.

**Done when:** The released API, all-resolution traversal, valid fixture,
independent expected rows, safe expression subset and observable skipped-work
signals are concrete and accepted. This is an assessment, not selective execution.

## Why this lesson exists

A spatial index can answer “could this chunk contain a match?” without answering
“does each point match?” Confusing those questions produces false results. We
want fewer candidate reads while preserving the exact full-scan answer, without
building a new hierarchy, parser or optimizer.

## Context walkthrough — establish the representation and reference

Read the accepted Sprint 005 full-scan implementation and its limits first.
Identify the provider's scan arguments, declared schema, Unsupported filter return
and exact residual filtering. Read [ADR 0001](../../decisions/0001-prioritize-selective-copc-sql.md)
for the accepted conservative direction. Its old benchmark evidence is not current
reader integration or permission to reuse historical data.

Consult the [COPC 1.0 specification](https://copc.io/) for the file's hierarchy/
chunk organization. Distinguish entries describing point chunks, child hierarchy
pages and empty entries; a page reference is not a point record. This is background
for selecting a library API, not an assignment to parse the format yourself.
The specification allows local sequential decoding of appropriately supported LAZ;
verify the chosen baseline decoder actually supports the file before relying on it.

Compare the [copc-rs reader API](https://docs.rs/copc-rs/latest/copc_rs/struct.CopcReader.html)
with [360-geo's copc-streaming](https://github.com/360-geo/copc). The planning source
view of copc-rs 0.5.0 exposes point selection by level/bounds and conditional Send
based on its input type; that does not prove hierarchy accounting or exact bound
semantics. 360-geo documents non-Send futures. Inspect the exact selected release,
not only its README, for full-resolution selection, candidate bounds, decoding,
I/O observability, ownership and error propagation. No production reader is
preselected by this draft.

## Approach and alternatives

Proposed route: reuse an existing reader's conservative hierarchy/chunk selection
and add a small adapter around the accepted provider. Keep a full-scan mode over
the same immutable COPC source. If the library already exposes reliable bounds
selection, use it; do not duplicate traversal to claim a project-owned algorithm.
If it filters points too, verify its exact boundary/numeric behavior, but still
retain DataFusion residual filtering for this first integration.

Sprint 004 may have selected plain LAS only. In that case, this lesson explicitly
assesses adding LAZ/COPC support, compression features and a valid tiny indexed
fixture. Do not assume an ordinary LAS writer or the seeded Arrow generator can
create COPC merely by changing an extension. Prefer a reviewed writer/converter
already capable of valid hierarchy construction. Agree on package/native/runtime
costs and file provenance before installation or generation. If no bounded fixture
route exists, split that blocker into a separately agreed task rather than coding
an index writer or downloading a convenient survey silently.

Choose a fixture with at least two spatially separated point-bearing candidates,
known boundary points, duplicates, another class and an internal-node contribution
if the format/reader uses one. Record all decoded expected rows, not only counts.
A very small file may collapse into one chunk; inspect its actual organization
before claiming it can demonstrate skipping. Files stay outside Git by default.

## Sketches — the safety proof to accept

For a query box Q and a trusted conservative candidate box C:

```text
skip C only if, for at least one axis,
  C.max < Q.min OR C.min > Q.max
otherwise keep C
```

Strict `<`/`>` exclusion preserves touching faces for an inclusive query. Missing,
invalid or insufficiently conservative candidate metadata means keep/fail according
to accepted reader validation, never guess a smaller box. Confirm coordinate frame,
scale/offset and rounding before applying the proof to actual library bounds.

The required invariant is `all exact matching points ⊆ decoded candidates`.
False-positive candidates are allowed and later removed. False-negative pruning
cannot be repaired by a residual filter. Full-resolution means no display sampling,
resolution cap, point-count cap or leaves-only assumption that omits points stored
at another level. Legitimate global resource ceilings still fail explicitly rather
than returning a sampled success.

Proposed expression support is deliberately narrow: direct x/y/z column comparisons
`>= finite Float64 literal` and `<= finite Float64 literal`, plus positive AND
combinations proven necessary for every match. Do not extract bounds from OR, NOT,
arithmetic, unknown casts or unsupported functions. Class equality remains a
residual predicate; there is no class index in this assignment. Unsupported
expressions fall back to full scan. Decide exact post-planning expression forms
and per-filter Inexact/Unsupported responses from actual DataFusion plans.

## Human assessment route and hints

Draw a query touching a chunk face. Change `<` to `<=` in the skip test and find
the lost point. Then draw an OR between two disjoint boxes: intersecting those
boxes would remove true matches, illustrating why the first extractor rejects OR.
Finally trace an internal node and its children and ask which contain distinct
records. Repeated coordinates are records, not evidence of double-reading.

Build a worksheet for actual library operations: full scan, selected scan, level
policy, chunk/page accounting and failure categories. Decide which signal can
prove work was skipped: chunk requests, decoded points, or returned candidate rows.
Do not label a planned-node count as measured physical disk I/O. If the selected
API cannot expose evidence needed for the lesson, resolve that gap here.

## Subtasks (Phase 2 checklist)

| # | Assessment | Evidence |
|---|---|---|
| 1 | Current reader/feature/Send/ownership audit | Exact release and accepted installation/resource changes. |
| 2 | Valid multichunk fixture/full-scan reference | Known rows/metadata and independent arithmetic; actual candidate layout. |
| 3 | Bound/expression/level/error contract | Conservative proof and explicit unsupported fallback. |
| 4 | Observability and execution plan | Available counters defined at their actual layer; accepted changes before 006b. |

## Acceptance criteria

A valid same-source baseline, full-resolution coverage, conservative native-frame
bounds, narrow supported expressions with retained residuals, visible errors and
an honest skipped-work signal. Record unresolved reader/fixture feasibility as a
blocker, not an assumed feature. Human accepts before implementation.

## Out of scope

Custom COPC parsing/writing/index construction, temporal indexing, remote range
requests, class-statistics pruning, adaptive sampling and performance claims.

## Assumptions and handoff

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 006a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Assessment result — accepted contract for 006b

This section records what 006a established. Reader adoption is proposed in
[ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md); the
rows/queries below are the fixture's authoritative expectations. The human
accepted this contract and ADR 0003 on 2026-12-16 (see [acceptance](#human-acceptance--2026-12-16)).

### 1. Reader, API and ownership

| Item | Proposed contract | Basis |
|---|---|---|
| Release | copc-rs **0.5.0** with `las09` pinned `=0.9.5` (laz 0.9.3) | copc-rs fails to compile with las ≥ 0.9.6 (observed) |
| Calls | `CopcReader::new(R: Read + Seek)`, `points(LodSelection::All, BoundsSelection::Within(b))` or `BoundsSelection::All` | source `reader.rs` |
| Ownership | `PointIter<'a, R>` mutably borrows its reader. Open, iterate and drop both inside one synchronous function, as 005's `load_batches` does; never hold either across `.await` | type definition |
| Send | `CopcReader<R>` holds no `Rc`/`Cell` (inspected); expected `Send` when `R: Send`. **Not compile-checked**; 006b should add a static assertion | source inspection only |
| Baseline | Project `las 0.11.2` + `laz` feature reads the same file as ordinary LAZ | bitwise-equal rows observed |
| Production reader | `LocalPointReader` still rejects compressed/COPC input (`NotImplemented`) | `file_query` run on the COPC fixture |

### 2. Full resolution

Use `LodSelection::All` only. copc-rs pushes children even under zero-point
entries and returns internal-node points. Observed: level 0 = 4 rows, level 1 = 6,
level 2 = 0; total 10. A leaves-only reader would lose r1 from Q1's answer.

### 3. Bounds and numeric safety

- Node skip test (copc-rs `bounds_intersect`) is exactly this lesson's sketch:
  skip only if some axis has `C.max < Q.min` or `C.min > Q.max`.
- Query bounds convert to raw integers by `round((q − offset) / scale)`. Every
  integer rounding lies in `[floor, ceil]`, so for min bounds the raw limit is
  `≤ ceil` and for max bounds `≥ floor`: no matching integer is excluded.
- Clamp each extracted bound into the root cube before `points()`. A finite literal
  such as `1e12` otherwise makes `points()` fail with `InvalidInverseTransform`
  (observed). Clamping is conservative because candidates outside the cube cannot
  exist under the containment assumption below.
- Unsatisfiable intervals (min > max) return zero rows but still decode the root
  and overlapping nodes (observed 7 planned points). Correct; no special case required.
- Trust assumption: every point lies in its node's closed cube. Verified for this
  fixture by the generator's containment check; assumed for other files.
- Hierarchy pages: copc-rs computes child-page seeks as `offset − root_hier_offset`
  (`reader.rs:124`), contrary to the spec's absolute offsets (inference, untested).
  Restrict 006b to single-page sources such as this fixture.

### 4. Expression subset (from actual DataFusion 56 plans)

[probe_filter_pushdown](../../../rust/spatial-core/examples/probe_filter_pushdown.rs)
observed that DataFusion, before offering filters to a provider, splits top-level
`AND` into separate filters, turns integer literals into `Float64`, rewrites
`BETWEEN` into `>=`/`<=`, flips `1005 >= x` to `x <= 1005` and rewrites
`NOT (x < 1006)` to `x >= 1006`. `OR`, `CAST(x AS INT)` and `x + 1` arrive unchanged.

Proposed per-filter response:

| Offered filter | Response | Bound use |
|---|---|---|
| `col(x/y/z) >= lit Float64(finite)` | Inexact | lower bound |
| `col(x/y/z) <= lit Float64(finite)` | Inexact | upper bound |
| Several filters on one side | Inexact each | take max lower / min upper |
| `>`/`<`, `=` | Unsupported (narrow plan) | none; safe to relax later |
| `OR`, `NOT`, casts, arithmetic, functions, classification | Unsupported | none |
| Non-finite literal (NaN, ±∞) | Unsupported | none |

NaN must be rejected: Arrow orders NaN above all numbers, so `x <= NaN` returned all
10 rows, while a NaN bound becomes raw 0 and would drop rows. Inexact kept a
`FilterExec` residual in every probed plan. DataFusion called
`supports_filters_pushdown` twice per planning, so it must stay pure.

### 5. Errors

`CopcReader::new`/`points()` errors become `DataFusionError::External`. copc-rs
unwraps seek/decompress/parse errors inside `PointIter::next` (`reader.rs:386–397`);
iterate inside `catch_unwind(AssertUnwindSafe(..))`, convert a panic to
`Execution` and discard the reader. Observed with an injected read failure. The
default panic hook still prints to stderr. Requires `panic = "unwind"` (default).

### 6. Skipped-work signals, by layer

| Signal | Layer | Status |
|---|---|---|
| `PointIter::size_hint` before iterating | Planned decode count from hierarchy point counts | Planned, not measured |
| Bytes/read calls through a counting `Read` given to `CopcReader::new` | Decoder requests to its source | Measured; equals selected chunk bytes here; **not** disk I/O |
| Candidate rows returned | After copc-rs's inclusive point filter | Not a skip signal: equals exact rows here |

Use the first two in 006b/006c. With a `BufReader<File>` underneath, file reads can
be coarser than decoder requests; this fixture is smaller than one default buffer.

### 7. Fixture v1 and independent expectations

Recipe: originally `examples/common/copc_fixture_v1.rs`; moved in 006b to [src/tools/copc_fixture.rs](../../../rust/spatial-core/src/tools/copc_fixture.rs).
Scale 0.25; offsets 1000/2000/100; synthetic `LOCAL_CS` WKT (not georeferenced);
greedy fill, max 4 points per node. Retained run (ignored, read-only):
`data/raw/synthetic_copc/v1/20261215T220546Z-006a-4257fb06/` with `fixture.copc.laz`
(1,473 bytes, SHA-256 `060c178e…f8a30ea4`) and `layout.txt`. Byte offsets may
differ between runs (copc-rs drains open chunks from a `HashMap`); rows and node
membership are the reproducible content.

| Node (level; key) | Cube (x / y / z) | Chunk bytes | Rows |
|---|---|---|---|
| 0; (0,0,0) | 1000–1016 / 2000–2016 / 100–116 | 98 | r1 min corner, r2 max corner, r3 centre, r4 class 6 |
| 1; (0,0,0) | 1000–1008 / 2000–2008 / 100–108 | 90 | a1, a2 duplicate, a3 class 6 |
| 1; (1,0,0) | 1008–1016 / 2000–2008 / 100–108 | 78 | f1 on face x = 1008 |
| 1; (1,1,1) | 1008–1016 / 2008–2016 / 108–116 | 82 | b1, b2 |

| Query | Extracted | Hand-derived rows | Decode planned / full | Decoder bytes / full |
|---|---|---|---|---|
| Q1 `x>=1000 AND x<=1005 AND y<=2005` | yes | r1, a1, a2, a3 | 7 / 10 | 188 / 348 |
| Q2 `x>=1006 AND x<=1008 AND y<=2004 AND z<=104` | yes | f1 | 8 / 10 | 266 / 348 |
| Q3 `classification = 6` | no | r4, a3 | 10 / 10 | 348 / 348 |
| Q4 `x<=1001 OR x>=1015` | no | r1, r2 | 10 / 10 | 348 / 348 |
| Q5 `x>=1005 AND x<=1007 AND y>=2010` | yes | none | 4 / 10 | 98 / 348 |

Q2 keeps node (1,0,0) because `C.min.x = 1008` is not `> Q.max.x = 1008`; with
`>=` it would be skipped and f1 lost. Q5 decodes only the root: internal-node rows
are always candidates.

### 8. Open choices for the human (resolved 2026-12-16)

Resolved by the human's acceptance of 006a and ADR 0003 as proposed; no change
was requested, so choices 2 and 3 take the recommended options.

1. Accept ADR 0003 (reader, pin, baseline, panic conversion) or request changes.
2. Keep `>`/`<`/`=` Unsupported for 006b (recommended, per plan) or relax them.
3. Accept single-page-hierarchy restriction and fixture-only scope for 006b.

## Lesson 006a retrospective (Phase 3 — review)

### Summary

Assessment executed by the agent on 2026-12-15 under explicit delegation; the
human waived their attempt. No library source changed. Delivered: the proposed
contract above, [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md)
(Proposed), a synthetic COPC fixture recipe/generator, two read-only probes and the
[006a walkthrough](006a_walkthrough.md) teaching companion.

| Artifact | Purpose |
|---|---|
| `rust/spatial-core/Cargo.toml` / `Cargo.lock` | `las` gains `laz` feature; dev-deps `copc-rs =0.5.0`, `las09` (`las =0.9.5`) |
| `examples/common/copc_fixture_v1.rs` | Shared hand-authored recipe (10 rows, WKT, node sizes) |
| `examples/write_copc_fixture.rs` | Writes fixture into a new run dir; read-back, containment check, `layout.txt` |
| `examples/inspect_copc_fixture.rs` | Independent/full/selective scans, Q1–Q5, skipped-work signals, error probes |
| `examples/probe_filter_pushdown.rs` | DataFusion 56 offered-filter forms and residual retention |

### Agent implementation and decisions with the human

The human chose (2026-12-15): copc-rs plus the `las` `laz` feature for an
independent baseline; a local engineering WKT label; `catch_unwind` conversion.
During execution the agent found that copc-rs 0.5.0 does not compile against the
resolved `las 0.9.11` and pinned `las 0.9.5` (one extra ~100 KB download of the
already-approved crate, plus a crates.io index update). The agent also ran
`cargo fetch` without a target restriction, which downloaded crates for every
lockfile platform; total registry growth stayed ~55 MB. Both are recorded here
rather than silently absorbed.

### Acceptance rubric

| Criterion | Result | Evidence |
|---|---|---|
| Released API audited | copc-rs 0.5.0 selected; Send/ownership/error behavior described | Source `reader.rs`, `writer.rs`, `decompressor.rs`; contract §1, §5 |
| Valid same-source baseline | las/laz full scan = recipe; copc-rs full scan bitwise-equal | `inspect_copc_fixture` checks 1–2 |
| Full-resolution coverage | Level 0 + level 1 rows = 10 | Probe output; contract §2 |
| Conservative native-frame bounds | Strict skip test; rounding proof; clamp rule; containment verified | Contract §3; Q2 touching face |
| Narrow expressions, retained residual | Forms observed; FilterExec retained in all 14 cases | `probe_filter_pushdown`; contract §4 |
| Visible errors | Out-of-range literal → error; injected read failure panic caught | Probe output; contract §5 |
| Honest skipped-work signal | Planned decode and decoder bytes reduced on Q1/Q2/Q5 | Contract §6–7 |
| Blockers recorded, not assumed | Multi-page hierarchy, untested Send, corrupt-data values | ADR 0003 risks |
| Human acceptance | **Accepted 2026-12-16** | Human: “I accept 006a and ADR 0003.” |

### Verification — 2026-12-15

Revision `7b14fd84a56edf73726d75e9498954bb744698c6` on `feature/006-selective-copc`
plus this uncommitted diff: the files above, the documentation listed here,
refreshed `repo-map.json`, and the human-requested untracked `CLAUDE.md` pointers
(unrelated to engine code). macOS ARM64; Rust/Cargo 1.98.1; DataFusion 56.0.0;
las 0.11.2 (+laz 0.13.0); copc-rs 0.5.0; las 0.9.5; laz 0.9.3; tokio 1.54.1.
Commands run from `rust/spatial-core` unless a manifest path is shown:

- `cargo fetch` (online; one-time) and `cargo update -p las@0.9.11 --precise 0.9.5`.
  Lockfile diff: additions only plus the downgrade/removal of `laz 0.12.2`.
- First `cargo build --example write_copc_fixture --offline --jobs 2`: **failed**
  in copc-rs (`?` type mismatch, `writer.rs:359`, laz 0.12 vs 0.9). Resolved by
  the pin above; rebuilt without warnings.
- `cargo run --example write_copc_fixture --offline --jobs 2 -- data/raw/synthetic_copc/v1/20261215T220546Z-006a-4257fb06`:
  exit 0; layout matched the hand prediction. Fixture SHA-256
  `060c178e9c6386bdc25899291dbaec378eaee22d2422755d652df443f8a30ea4`; files then
  made read-only.
- `cargo run --example inspect_copc_fixture --offline --locked --jobs 2 -- <fixture>`:
  **all 12 checks passed**; probe results as in contract §3, §5–7.
- `cargo run --example probe_filter_pushdown --offline --locked --jobs 2`:
  **12 hand-expected counts passed, 2 NaN cases observed**; residual in all 14.
  First compile failed (non-Send `MutexGuard` across await; `Cast.field` API),
  fixed in the probe before it ran.
- `cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2`:
  **52 passed** (Sprint 005 baseline unchanged with `laz` enabled).
- `cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --tests --example write_copc_fixture --example inspect_copc_fixture --example probe_filter_pushdown --locked --offline --jobs 2 -- -D warnings`: passed.
  `rustfmt --edition 2024 --check` on the four example files: passed after formatting.
- `cargo run --manifest-path rust/spatial-core/Cargo.toml --example file_query --locked --offline --jobs 2 -- <COPC fixture>`:
  exit 1, `NotImplemented` (005 reader correctly rejects COPC).
- Known warning: linker `__eh_frame section too large` on large debug example
  binaries; informational, not a code defect.
- Resources: free disk 146.7 → 145.9 GiB; registry 0.204 → 0.258 GiB; `target`
  7.53 → 8.51 GiB (+0.99 GiB, inside the 6 GiB ceiling).

Not run: a static `Send` assertion, multi-page hierarchy files, corrupt-byte
(non-I/O) decoding, release-profile builds, or any benchmark.

### Gaps and next

Implementation of the assessment is finished and its checks passed; the human
accepted it on 2026-12-16. 006b/006c drafts were then refreshed from the accepted
contract; 006b still needs review and its own assignment. The agent made no
commit, push or merge; the human committed 006a as `8194e0f`.

### Human acceptance — 2026-12-16

The human accepted 006a and [ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md)
with no requested changes, granting **Lesson 006a ready**. The contract stands as
written: copc-rs 0.5.0 with `las` `=0.9.5`; finite `x/y/z` `>=`/`<=` Float64
literals as the only Inexact filters (`>`, `<`, `=` stay Unsupported); scope limited
to single-page hierarchies and the synthetic v1 fixture. Recorded limitations stand
(untested multi-page seek, no static `Send` check, unprobed corrupt-byte decoding).
Acceptance does not authorize 006b implementation, commits, pushes or merges.
