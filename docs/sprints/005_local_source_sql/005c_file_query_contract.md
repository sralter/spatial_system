# Lesson 005c — Run the fixed aggregate over the registered source

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-11T16:45:26Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 005c ready” — not granted

**Requires:** Explicit human acceptance of 005b.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working bundle branch / target:** `feature/005-local-source-sql` → `main`, created from integrated `main` on 2026-12-11. This lesson remains unassigned.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

The completed [005a assessment](005a_provider_execution_contract.md#execution-assessment--2026-12-11)
specifies the concrete execution/metadata/budget contract human-accepted on
2026-12-11. [005b](005b_full_scan_table_provider.md) now implements the provider;
its result acceptance remains pending. This dependent lesson remains unassigned.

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

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005c ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 005c retrospective (Phase 3 — review)

**Not started.**
