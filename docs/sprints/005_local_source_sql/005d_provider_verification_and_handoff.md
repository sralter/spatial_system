# Lesson 005d — Explain and verify the complete full-scan path

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-14T21:11:45Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 005d ready” — not granted

**Requires:** Explicit human acceptance of 005c.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working bundle branch / target:** `feature/005-local-source-sql` → `main`, created from integrated `main` on 2026-12-11. This lesson remains unassigned.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

The completed [005a assessment](005a_provider_execution_contract.md#execution-assessment--2026-12-11)
specifies the concrete execution/metadata/budget contract human-accepted on
2026-12-11. [005b](005b_full_scan_table_provider.md) now implements the provider;
its result was human-accepted on 2026-12-14.
[005c](005c_file_query_contract.md) now implements the fixed file-backed query;
its result acceptance remains pending. This lesson remains unassigned.

## Objective

Review the complete source-to-SQL behavior and its limitations, then accept a
trustworthy full-scan reference for later pruning comparisons.

**Done when:** The criterion-to-evidence map, demonstration, execution/resource
limits and human Sprint 005 acceptance are recorded. No selective-read claim yet.

## Why this lesson exists

Sprint 006 will compare an optimized path with this baseline. If the baseline
silently samples rows, shares an exhausted cursor or stops at a pre-filter limit,
matching its answer would not establish correct pruning. This checkpoint verifies
what the reference actually computes and what its tests do not prove.

## Context walkthrough — read the finished implementation, not just this plan

Trace the actual public file query into provider registration, fresh reader open,
owned batches, delegated plan, residual predicate and aggregate. Use the accepted
004 metadata contract and 005a execution drawing as the rubric. Inspect projection
and row/byte ceiling enforcement in current source. Re-read the original
[003b walkthrough](../003_exact_filtering/003b_walkthrough.md) only for shared SQL
concepts; it is not evidence of a file reader or provider.

Reuse existing tests where sufficient. Add a new case only for a concrete uncovered
criterion. Do not create a second duplicate verifier that computes its expected
answers through the provider under test.

## Approach and alternatives

The primary evidence is the small independent source table, actual query execution
and source inspection of full-scan behavior. Compare exact counts and membership;
apply only the accepted numeric tolerance for nonbinary means. Confirm every scan
has its own reader and that the source is treated as immutable for these runs.

Review one low-ceiling run and one truncated-source run. A Plan/IO/decoder failure
must stay visible at the application boundary. No source metric or cached row
vector should label a failed partial load as a complete table. Review the query
plan at the supported level: an enclosing exact filter is required when all
pushdown is Unsupported. Do not snapshot the entire unstable EXPLAIN string;
verify meaning using supported plan structure plus result behavior.

Explicitly disclose that the accepted first provider may decode/materialize during
planning and block a runtime worker for a capped source. The demonstration must
remain inside that ceiling. If the actual next use requires scalable streaming,
record a new bounded prerequisite instead of stretching this prototype silently.
Do not replace it with a broad asynchronous worker framework during handoff.

## Sketches — review without another implementation

```text
criterion -> authoritative source function -> existing test/manual command
          -> independent expected answer -> observed result -> remaining limit
```

Prepare a compact table covering provider schema/projection/count-only behavior,
fresh repeated scans, main/wide/empty/class queries, invalid request/source,
source/metadata identity and ceiling failure. Include original three in-memory/
generator examples and the new reader/file demonstrations relevant to the final
implementation. Choose exact Cargo example targets after their names exist.

## Human review route and debugging hints

Use the source and records to answer in your own words:

1. At what point does this implementation read the file, and what remains live?
2. Why can an Unsupported pushdown still produce the exact filtered answer?
3. What would break if the source applied `limit=1` before class filtering?
4. Why does an owned Arrow batch outlive its decoder buffer safely?
5. Which metadata is from the file, which is an external fixture declaration, and
   what remains unknown?

These are prompts for finding gaps, not an examination or an added approval ritual.
If the answer is unclear, trace one of the five known rows through the actual
code. If documentation claims bounded memory, compare it with the full retained
batch vector; qualify the claim before acceptance.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Map accepted contracts to actual tests/source | No uncovered correctness condition hidden by plan text. |
| 2 | Execute exact published demonstrations/checks | Results, versions, source revision/dirty state and actual warnings. |
| 3 | Record full-scan/reference limitations | Materialization/blocking/cap, source immutability, metadata and numerical scope. |
| 4 | Human accepts or scopes remaining concern | No Sprint 006 implementation inferred from the handoff. |

## Acceptance criteria

The independent expected answers and errors hold; projection/limit/duplicate/empty
semantics remain correct; relevant regressions and checks pass; the full-scan
reference and its resource restrictions are reproducible; human explicitly accepts
Sprint 005. An agreeing future optimized answer must still be checked against the
independent fixture, not only this provider.

## Out of scope

Selective reads, changing the accepted memory/concurrency contract, new benchmark
infrastructure, integration actions and automatic implementation of Sprint 006.

## Assumptions and handoff

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005d ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 005d retrospective (Phase 3 — review)

**Not started.**
