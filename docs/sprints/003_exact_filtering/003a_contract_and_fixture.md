# Lesson 003a — Agree on the filtered-query contract

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-03T21:42:11Z

> **Sprint:** 003 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 003a ready” — not granted

**Requires:** Accepted Sprint 002 and human review of this draft assignment.
**Blocks:** 003b implementation until explicit human acceptance.
**Parent record:** [Bundle overview](README.md); [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc), [secure SQL](../../../.rules/secure_sql.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/003-exact-filtering` → `main`; retain throughout this bundle.
**Ownership:** Human owns decisions and implementation by default; agent assists with investigation, explanations and review. No implementation delegated.

## Objective

Agree on one concrete filtering contract, independent expected answers, affected
files, installed-API feasibility and resource limits. This lesson is an assessment;
it creates no production query or tests.

**Done when:**

1. The proposed contract below is accepted or revised with reasons.
2. Installed DataFusion APIs and all callers are inspected; final signature,
   validation responsibilities and binding types are recorded.
3. Fixture arithmetic and failure expectations are reviewed independently.
4. Ownership, scoped commands and resource limits are agreed before 003b.

## Why this lesson exists

A box can mean closed or half-open bounds; a classification can mean equality or
a set of labels. Empty selection and invalid input are different outcomes.
Settling those meanings first makes later reader/pruning comparisons trustworthy.

## Context walkthrough — what exists

| Location | Inspected responsibility / expected change |
|---|---|
| `rust/spatial-core/src/query.rs` | Existing unfiltered helper and query tests; proposed filtered API, request validation and focused tests belong here. |
| `rust/spatial-core/examples/first_query.rs` | Existing unfiltered caller; retain its behavior and documented output. |
| `rust/spatial-core/examples/filtered_query.rs` | Proposed new, small demonstration; file does not yet exist. |
| `rust/spatial-core/README.md` | Document both entry points, meanings, commands and limitations during implementation. |
| `rust/spatial-core/Cargo.toml`, `Cargo.lock` | Existing DataFusion 56.0.0/Tokio graph; no change proposed. |

Context revision and existing verification are in the overview. There are no
other current project callers of `query_points` beyond its tests and example;
recheck focused references before implementation.

## Approach and alternatives

### Proposed contract — pending acceptance

| Concern | Proposal |
|---|---|
| Data | Trusted, hand-authored in-memory synthetic coordinates, Cartesian XYZ in metres; no geographic CRS. Finite, non-null row values are caller preconditions, as in 002. No external-data validator or per-point sanitization pass. |
| Declared schema | Exactly `x`, `y`, `z`: non-null Float64, then `classification`: non-null UInt8, in that order. Reject missing/extra fields, wrong order/type or nullable fields explicitly, even with no batches. Dataset metadata is not a substitute for field validation; metadata contents need not match a synthetic template. |
| Batches | Must agree with the declared schema under the existing MemTable checks. Keep errors visible. All row data must honor the trusted caller preconditions. |
| Bounds | Finite minimum/maximum for each axis, minimum <= maximum. Reject NaN, either infinity and reversed bounds. Equal endpoints are valid. Comparisons are inclusive on all six faces, with no epsilon expansion. |
| Attribute | Exactly one UInt8 classification value, equality only. Treat it as a synthetic code; no LAS label mapping, reserved-code restrictions or classification flags. |
| Predicate | All six axis comparisons AND classification equality. No optional axes/classes or caller-selected identifiers/operators. |
| Output | One aggregate row: non-null Int64 `point_count`, nullable Float64 `mean_z`, as in 002. Preserve duplicate occurrences. |
| Empty | No rows, no batches or no matching rows: count 0, null mean; retain the declared schema. |
| Errors | Invalid request/schema is an explicit DataFusion error, proposed `Plan`; table construction/planning/binding/execution errors propagate. Never replace errors with empty success. Assert categories or stable meaning rather than full engine message text. |
| Compatibility | Retain `query_points` and `first_query` unchanged in observable behavior. Add one separate filtered entry point. |
| Lifecycle | Caller supplies the Tokio runtime. Reuse one target partition and existing two-worker tests/examples. No printing/logging inside the library. |

The strict declared-schema check covers structure, not every row's values. It does
not establish safe arbitrary external Arrow input. Null/nonfinite point support
requires another agreed contract; do not silently substitute zeros or drop rows.

Prefer one fixed SQL statement with typed bound values rather than SQL string
interpolation. Installed 56.0.0 `src/dataframe/mod.rs` documents
`DataFrame::with_param_values` (around lines 2580–2644). Inspect the installed
ScalarValue variants and planner parameter inference before finalizing binding.
Upstream source reference: [DataFusion 56.0.0 DataFrame](https://github.com/apache/datafusion/blob/56.0.0/datafusion/core/src/dataframe/mod.rs).
This is source evidence, not an executed query result.

Typed DataFusion expressions are an acceptable alternative if binding proves
unsuitable; explain the choice in this assessment before 003b. Neither approach
requires a parser or aggregate implementation. Extract only clearly shared table
setup if it improves readability; no generic query runner is required.

## Sketches

Conceptual request: `Bounds3D { min: [f64; 3], max: [f64; 3] }`, indexed XYZ.
Proposed new async function: `query_filtered_points(schema, batches, bounds,
classification: u8) -> Result<Vec<RecordBatch>>`. The schema/batch/result types
remain those used by `query_points`. Settle constructor versus entry-point bounds
validation in this assessment; public fields must not allow validation bypass.
These are interface sketches, not completed Rust code.

Conceptual SQL, with fixed identifiers and values bound in the listed order:

```sql
SELECT COUNT(*) AS point_count, AVG(z) AS mean_z
FROM points
WHERE x >= $1 AND x <= $2
  AND y >= $3 AND y <= $4
  AND z >= $5 AND z <= $6
  AND classification = $7;
```

Bounds use Float64 values; classification uses UInt8. Do not format the values
into this text. No user-submitted SQL string is added to the public API.

### Independent fixture proposal

Box: `[0,2]` on each axis; requested class: `2`. All numbers are hand-authored
and exactly representable in binary. Construct rows in Rust code, not data files.

| Group | XYZ rows | Class | Expected selection |
|---|---|---|---|
| Duplicate centre | `(1,1,1)` twice | 2 | Both included |
| X faces | `(0,1,1)`, `(2,1,1)` | 2 | Both included |
| Y faces | `(1,0,1)`, `(1,2,1)` | 2 | Both included |
| Z faces | `(1,1,0)`, `(1,1,2)` | 2 | Both included |
| Edge | `(0,0,1)` | 2 | Included |
| Corners | `(0,0,0)`, `(2,2,2)` | 2 | Both included |
| Other class inside box | `(1,1,2)` | 3 | Excluded |
| Outside X | `(-0.25,1,1)`, `(2.25,1,1)` | 2 | Both excluded |
| Outside Y | `(1,-0.25,1)`, `(1,2.25,1)` | 2 | Both excluded |
| Outside Z | `(1,1,-0.25)`, `(1,1,2.25)` | 2 | Both excluded |

There are 18 total rows; 11 match. Selected Z sum is
`2 + 2 + 2 + 2 + 1 + 2 = 11`, hence mean `1`. A degenerate box with all minima
and maxima equal to `1` selects the two centre occurrences: count 2, mean 1.
Class `255` selects none in this fixture; it is a valid code, not invalid input.

Verify individual face/outside cases as well as the combined result so errors
cannot cancel in aggregate statistics. Use a separate two-row asymmetric fixture
such as `(3,12,22)` and `(4,13,24)`, both class 2, with box X `[3,3]`, Y `[12,14]`,
Z `[21,23]`: only the first matches, count 1, mean 22. This detects swapped axes
and parameter positions that a symmetric cube can conceal.

All accepted expected means here are exactly representable; use exact comparisons
for them. Do not claim exact general floating-point means. Any later fixture with
non-exact expected arithmetic needs a justified tolerance before acceptance.

## Subtasks (Phase 2 checklist)

| # | Assessment | Evidence |
|---|---|---|
| 1 | Inspect implementation, callers and pinned dependency APIs. | Concrete final API/binding/validation choices and references. |
| 2 | Review schema/bounds/class semantics and fixture arithmetic. | Accepted contract or clearly recorded revisions. |
| 3 | Confirm existing cache, target, scoped checks and free disk. | Preflight observations and agreed limits; no downloads/builds in this assessment. |
| 4 | Update downstream drafts for the accepted choices. | Consistent lessons/index and explicit human acceptance. |

## Acceptance criteria

| # | Criterion | Verification |
|---|---|---|
| 1 | Inputs, output, invalid versus empty, and validation limits are unambiguous. | Human contract review. |
| 2 | Proposed integration is supported by inspected installed APIs. | Source assessment; runtime verification deferred to 003b. |
| 3 | Fixture expectations are independently derived. | Arithmetic and per-row selection review. |
| 4 | Scope, ownership and resource limits are accepted. | Explicit human acceptance recorded in retrospective. |

### Proposed resource and verification envelope

Reuse the existing Cargo cache and `rust/spatial-core/target`; no dependency,
profile or environment changes. Use locked offline Cargo commands in 003b/003c;
missing cached packages require a scope discussion, not an automatic online retry.
Retain 002's two-job compilation, at least 12 GiB starting free disk, interruption
below 3 GiB observed free, 6 GiB additional target-growth ceiling and 2 GiB cache
expansion ceiling. These are proposed retained ceilings, not measured future cost
or enforcement of total process memory. No downloads or dataset storage needed.

Proposed scoped commands from the repository root (may compile/write build artifacts):

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --offline --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example filtered_query --locked --offline --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --example filtered_query --locked --offline --jobs 2 -- -D warnings
rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs rust/spatial-core/examples/filtered_query.rs
```

The new example does not exist yet. Do not execute these as proof during planning
or broaden to historical binary targets. Reuse existing checks and add tests for
the new behavior; no new testing tool, CI or benchmark framework.

## Out of scope

Production implementation during this assessment; all bundle exclusions apply.
No data acquisition, schema-generalization framework, per-point external-input
sanitizer or performance claims.

## Assumptions

Accepted direction: in-memory exact filtering next, engine-first, human-owned
implementation. Everything labeled proposed above awaits this lesson's review.
Generated rows are original non-sensitive code literals; no legacy dataset used.

**Label:** **Lesson 003a ready** — reviewed contract, feasibility assessment and
resource plan explicitly accepted, with unresolved concerns closed or scoped.
**Status / next action:** Draft; human reviews assignment, then completes the
assessment with agent assistance as desired. No ready label or acceptance granted.

## Lesson 003a retrospective (Phase 3 — review)

**Not started.**
