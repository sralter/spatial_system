# Lesson 005c — Run the fixed aggregate over the registered source

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-14T21:31:23Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — human-accepted 2026-12-14 · **Handoff:** “Lesson 005c ready” — granted

**Requires:** Explicit human acceptance of 005b — satisfied 2026-12-14.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working bundle branch / target:** `feature/005-local-source-sql` → `main`, created from integrated `main` on 2026-12-11. Execution baseline: `deb23e29d45348de227ad32c4e042896b01550ad` plus this scoped diff.
**Ownership:** Human approved completed 005b and the 005c assignment on 2026-12-14, explicitly waived their attempt and delegated implementation. Agent implements the query/demo/tests and teaching companion; human reviews the result.

The completed [005a assessment](005a_provider_execution_contract.md#execution-assessment--2026-12-11)
specifies the concrete execution/metadata/budget contract human-accepted on
2026-12-11. [005b](005b_full_scan_table_provider.md) now implements the provider;
its result was human-accepted on 2026-12-14. Preparation below records the
assignment; the retrospective records completed execution.

## Objective

Expose one small file-backed query/demo path using the accepted bounds/class/result
contract and the new provider, with independent result/error assertions.

**Done when:** The file-backed aggregate preserves existing input validation and
returns the five-row fixture's expected answers; source and engine errors propagate.

## Why this lesson exists

An engine can register and scan a table correctly while an application binds the
wrong endpoint order or rejects an empty source incorrectly. This lesson verifies
the public input-to-result path instead of treating provider tests as sufficient.

## Context walkthrough — reuse the contract without copying its knowledge

Read the current [query helper](../../../rust/spatial-core/src/query.rs): schema
validation, six Float64 endpoint values, one UInt8 class and the two output fields.
Read the actual 005b registration path. Identify what must remain shared: one fixed
SQL statement and parameter order, bounds validation and aggregate result contract.
Identify what differs: MemTable construction versus local provider registration,
and the file source's metadata/ownership/ceiling policy.

Proposed change is a separately named `query_filtered_source` or equivalent
explicit application entry point, plus `examples/file_query.rs`. Final names and
argument types come from accepted 005a. Preserve `query_filtered_points`,
`first_query`, `filtered_query`, the seeded generator and `generated_query`.
A new public arbitrary-SQL interface is not part of this lesson.

## Approach and alternatives

Extract only the clearly shared fixed-query/request logic if needed. One helper
may accept a registered SessionContext or one table provider internally; do not
publish a broad generic runner solely to avoid a few setup lines. Keep coordinate
metadata attached to the source/handoff even though count/mean output has only two
fields. The caller must know the request box is in the source's native frame.

Source values now crossed an external input boundary in Sprint 004. Reuse its
validation and preserve its metadata states. Unknown CRS or units must remain
visible; no automatic assumption that request bounds are longitude/latitude or
that mean Z is metres for every file. For the synthetic demonstration, cite the
fixture's separately declared metre frame and lack/presence of in-file CRS honestly.

Validate invalid bounds before executing source work where possible. Invalid
request and missing/corrupt source are different errors; neither is count 0/null.
Preserve duplicates and the declared schema for valid zero-point files. The
provider's source ceiling is an application ceiling, not a caller option that can
be raised by SQL or a bounds argument.

## Sketches and independent expected results

```text
explicit local source + accepted native-frame metadata + bounds + class
  -> request/source contract validation
  -> register full-scan provider
  -> fixed SQL + typed values
  -> DataFusion residual predicate and COUNT/AVG
  -> native Arrow result, or explicit failure
```

Use the exact [004a fixture table](../004_local_reader/004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic),
not a regenerated expected answer from SQL:

| Request | Expected result |
|---|---|
| Unfiltered five records | count 5, mean Z 101 |
| X [1000,1002], Y [-2000,-1998], Z [100,102], class 2 | A/B/C: count 3, sum Z 302, mean 302/3 |
| Wider X [1000,1003], other bounds same, class 2 | A/B/C/E: count 4, mean 100.75 |
| Main box, class 3 | D only: count 1, mean 102 |
| Disjoint box or absent class | count 0, null mean |

Counts, membership and binary-exact coordinates remain exact assertions. The
nonbinary mean 302/3 introduces deliberate numerical reasoning: propose absolute
error <= 1e-12 in source Z units for this tiny fixture, whose coordinates and sum
302 are exact and whose only expected rounding is division by 3. Accept/revise
that narrow tolerance before execution; do not reuse it as a universal large-data
tolerance. Compare nullness separately from approximate values.

## Human implementation route and hints

Start with the ordinary fixture query and assert result field names, types,
nullability and one aggregate row. Then test the wider box/class change, then valid
empty input/selection, then invalid bounds and source failures. Compare file-backed
and in-memory queries on the same explicit decoded rows; their agreement checks
integration, while the hand arithmetic supplies the independent oracle.

If in-memory passes but file-backed fails, inspect decoded rows and metadata before
changing SQL. If both fail the same request, inspect shared endpoint binding. If
only zero-point files fail, trace where the declared schema is lost. If all counts
are correct but the mean comparison fails, confirm coordinate decoding and the
specified tolerance instead of rounding printed output to make the test pass.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Small shared request/fixed-SQL path | No duplicate parameter-order definition or public arbitrary SQL. |
| 2 | New explicit file-backed entry/demo | Accepted metadata/native bounds, independent printed answer. |
| 3 | Focused integration checks | Five-row table, batching, empty/invalid/source failure and output schema. |
| 4 | Regressions and component usage | Existing in-memory and generator behavior retained. |

## Acceptance criteria

Correct hand-derived result table within the accepted narrow tolerance; exact
counts/schema/null behavior; no hidden CRS transformation; no successful partial
result; and preserved original APIs/examples. The actual file-backed source uses
a full scan, which the documentation must state without suggesting pruning exists.

## Out of scope

Hierarchy/pushdown work, a format-general query language, arbitrary SQL submission,
source caching, remote paths, bindings and query-parameter CLI frameworks.

## Assumptions and handoff

The original assignment was drafted against context revision
`d05055fdd96f62f936abc415759061b62d869af6`. Execution revalidated the accepted
reader/provider at `deb23e29d45348de227ad32c4e042896b01550ad`. Actual scoped
implementation and verification are recorded below; human result acceptance is
pending. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 005c retrospective (Phase 3 — review)

### Outcome and ownership

Added `query_filtered_source(Arc<LocalPointTable>, Bounds3D, u8)` and the explicit
`examples/file_query.rs` demonstration. Existing `query_filtered_points` keeps
its signature and synthetic-metre contract. Both routes share private bounds/
schema validation and one fixed typed SQL/binding/collection helper. Bounds are
validated before scan I/O; construction of the supplied descriptor already did
header I/O. No provider/decoder/dependency changes or arbitrary-SQL interface.

Existing query tests moved from query.rs to `src/query/tests.rs` under the accepted
005a design/testing rule. Four new source-path tests live in
`src/query/tests/source.rs`; original finite exact cases retain zero tolerance.
Only the tiny 302/3 mean uses the accepted absolute tolerance 1e-12 in native Z
units. The human explicitly waived their attempt; no human implementation is
attributed. The [005c walkthrough](005c_walkthrough.md) teaches this change.

### Acceptance evidence

| Criterion | Actual evidence |
|---|---|
| Independent source answers | `fixture_answers_match_independent_arithmetic_and_in_memory_batches`: main class-2 box 3 and 302/3; wider box 4 and 100.75; class 3 gives 1 and 102; disjoint/absent class 0/null; duplicate point 2 and 101; exact E boundary 1 and 101. The unfiltered five-row arithmetic 5/101 is checked through existing query_points, not a newly invented unfiltered source API. |
| Shared API/batching | Every fixture request compared with independent explicit in-memory rows under one/two batch layouts. A 1025-row input crosses the reader's 1024-row batch boundary and agrees with split in-memory input; duplicates remain separate. All existing 48 library tests retained/passing. |
| Empty/schema/null/class | Valid zero-point file gives one aggregate row, non-null Int64 point_count=0, nullable Float64 mean_z=null. Result names/types/nullability checked by the common assertion. Source class bytes 0 and 255 remain equality values. |
| Validation/error behavior | All axes/min/max checked with NaN/infinities and reversed bounds after removing the opened source: Plan returned before scan I/O. Valid request then fails on missing source. Truncated source, changed source and actual 10,001-row ceiling errors remain failures, including an absent requested class; no partial/empty-success fallback. |
| Metadata/source preservation | Original scales/offsets/declared count and absent CRS VLRs remain inspectable through retained Arc; source bytes unchanged. Example labels full/native/unknown units rather than claiming metres from the file. |
| Application lifecycle | CLI success prints count 3/mean 100.66666666666667 and `complete result_rows=1`. Missing/truncated source and missing/extra arguments exit 1 with diagnostics and no result/completion. Existing three query examples retain accepted outputs. |

### Verification — 2026-12-14

Execution baseline `deb23e29d45348de227ad32c4e042896b01550ad` plus this scoped
query/example/test/documentation diff. Two unrelated pre-existing coursework edits
(refresher.rs and workbook.md) were preserved. During execution the human advanced
HEAD to `eb6200148edb4dcf2617f76c6397ae06d9b3c497` with a coursework-only commit;
ongoing coursework edits remained outside this implementation. Engine source was
unchanged by that commit. The final CLI report identifies that later HEAD. macOS ARM64, Rust/Cargo 1.98.1;
DataFusion 56.0.0, Arrow 60.2.0, las 0.11.2 and dev Tokio 1.54.1 unchanged.

- `cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2`:
  **52 passed**, including four new source-query tests and all 48 prior tests;
  Cargo reported 10.88 s compilation and 0.12 s test execution.
- `cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --tests --example file_query --locked --offline --jobs 2 -- -D warnings`:
  passed (4.03 s reported). Changed-file rustfmt check passed with
  `--edition 2024 --config skip_children=true` on query.rs, query/tests.rs,
  query/tests/source.rs and examples/file_query.rs.
- Ran `cargo run --manifest-path rust/spatial-core/Cargo.toml --example <name> --locked --offline --jobs 2`
  for `write_reader_fixture`, `file_query`, `first_query`, `filtered_query` and
  `generated_query`; file-based examples add `-- <explicit path>`.
  First-query output 4/2; filtered-query 11/1; seeded-generator 1/71, matching
  accepted 003d evidence. CLI error cases described above were also executed.

A temporary smoke-check script initially expected an incorrect generated-query
mean of 62.75. The program exited 0 with the correct accepted output 71; the
script assertion failed. The expected value was corrected against the existing
[003d evidence](../003_exact_filtering/003d_seeded_fixture_generator.md#lesson-003d-retrospective-phase-3--review),
without changing production code or weakening an assertion, and the bounded
smoke checks were rerun. Both unique fixture runs are retained rather than
silently overwritten or deleted. No library test or Clippy failure occurred.

The pre-existing macOS oversized `__eh_frame` linker warning remains. Local Beacon
recall returned no matching memory after its approved SQLite retry; uploads stayed
off. No dependency installs, new environment or downloads. The provider's 10,000
row/1 MiB-accounting and source/identity limits remain unchanged. Exact demo
provenance and final resource observations follow below.


### Demo provenance and resources

Final successful run: `20261214T210934Z-005c-766fb5e6`. Only the original version-1 synthetic
fixture was generated; no retained existing source or real survey was read.

- Raw immutable input: `data/raw/synthetic_reader/v1/20261214T210934Z-005c-766fb5e6/fixture.las` — 525 bytes.
- SHA256: `caf667b71c55d22e3a11d0459733b644f6d9520859f2b6a102e897921d23e28c`; compared raw bytes before/after all commands,
  unchanged.
- Truncated working copy: `data/working/synthetic_reader/v1/20261214T210934Z-005c-766fb5e6/truncated.las` — original minus its final
  byte, written separately with create-new semantics.
- Ignored command/result report: `data/working/synthetic_reader/v1/20261214T210934Z-005c-766fb5e6/verification.json`.
  Contains argument vectors, exit codes and bounded stdout for the explicit runs;
  no source point dump, environment secrets or uploaded artifacts.
- Prior smoke-script run `20261214T210834Z-005c-0fa1c3a6` is also retained;
  its generated-query expectation error is described above.

Existing package target grew from 6,024,680 to 7,656,700 KiB (+1,632,020 KiB,
about 1.56 GiB) while compiling/running the five example targets. Existing Cargo
registry stayed 213,452 KiB; rounded free disk fell from 156 to 155 GiB. These
observations remain within the accepted <=6 GiB target / <=2 GiB cache growth
and >=3 GiB free-space stop conditions; they are disk observations, not peak RAM
or performance claims. Two Cargo build jobs and existing caches/target were used.
Unit-test inputs were task-owned temporary files with collision-safe creation and
owner cleanup; raw/working demonstration runs remain ignored and retained.

### Final documentation checks

All 163 checked local Markdown links/heading anchors resolve. The refreshed
repository map passes its freshness check with no parse warnings; scoped rustfmt
and `git diff --check` pass. A comparison with the starting source confirms all
14 original query test functions remain in their child file. Older 002b/003b
teaching companions received dated navigation notes for that move; one stale 003a
heading link was corrected. No `.gitignore`, policy, dependency or coursework
file was edited by this implementation.

### Gaps and next

The demo uses one fixed native-coordinate box/class and accepts only an explicit
source path. A supplied file is not automatically known to use the fixture's
external synthetic metre frame. CLI zero/null formatting was not separately
exercised with an empty file; library zero/null behavior was checked through the
real source query. No pruning, scalable streaming, automatic CRS conversion,
real-data performance, external client/protocol support, hard global memory bound
or atomic snapshot guarantee is added.

At the original 005c checkpoint, result/final bundle acceptance was pending.
The agent made no commit, push, merge or dependent-lesson implementation in that pass.

### Human acceptance — 2026-12-14

The human explicitly accepted completed 005c, approved the 005d plan and delegated
its execution. This grants the 005c ready label and its dependency gate.
[005d](005d_provider_verification_and_handoff.md) records final reference checks;
its new result and final Sprint 005 acceptance remain pending. The prior
CLI-zero-formatting gap above is closed by 005d's example-output test.
