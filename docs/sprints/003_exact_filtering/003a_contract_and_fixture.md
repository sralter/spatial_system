# Lesson 003a — Agree on the filtered-query contract

Created: 2026-12-03T21:42:11Z
Last updated: 2026-12-09T17:03:52Z

> **Sprint:** 003 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 3 — accepted · **Handoff:** “Lesson 003a ready” — granted 2026-12-09

**Requires:** Accepted Sprint 002 and human review of this draft assignment.
**Blocks:** 003b implementation until explicit human acceptance.
**Parent record:** [Bundle overview](README.md); [parent roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc), [secure SQL](../../../.rules/secure_sql.mdc), [testing](../../../.rules/testing.mdc).
**Working branch / merge target:** `feature/003-exact-filtering` → `main`; retain throughout this bundle.
**Ownership:** Human delegated 003a assessment on 2026-12-09 and explicitly chose generator design only. Agent completed the assessment and teaching companion; human owns final contract/resource acceptance. Human subsequently accepted 003a and delegated 003b on 2026-12-09; generator implementation remains deferred.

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

The following inventory describes the 003a assessment baseline; subsequent
implementation is recorded in [003b](003b_filtered_query.md).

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

### Assessed contract — accepted 2026-12-09

| Concern | Proposal |
|---|---|
| Data | Trusted, code-constructed in-memory synthetic coordinates, Cartesian XYZ in metres; no geographic CRS. Finite, non-null row values are caller preconditions, as in 002. No external-data validator or per-point sanitization pass. |
| Declared schema | Exactly `x`, `y`, `z`: non-null Float64, then `classification`: non-null UInt8, in that order. Reject missing/extra fields, wrong order/type or nullable fields explicitly, even with no batches. Dataset metadata is not a substitute for field validation; metadata contents need not match a synthetic template. |
| Batches | Must agree with the declared schema under the existing MemTable checks. Keep errors visible. All row data must honor the trusted caller preconditions. |
| Bounds | Finite minimum/maximum for each axis, minimum <= maximum. Reject NaN, either infinity and reversed bounds. Equal endpoints are valid. Comparisons are inclusive on all six faces, with no epsilon expansion. |
| Attribute | Exactly one UInt8 classification value, equality only. Treat it as a synthetic code; no LAS label mapping, reserved-code restrictions or classification flags. |
| Predicate | All six axis comparisons AND classification equality. No optional axes/classes or caller-selected identifiers/operators. |
| Output | One aggregate row: non-null Int64 `point_count`, nullable Float64 `mean_z`, as in 002. Preserve duplicate occurrences. |
| Empty | No rows, no batches or no matching rows: count 0, null mean; retain the declared schema. |
| Errors | Invalid request/schema is an explicit DataFusion error, `Plan`; table construction/planning/binding/execution errors propagate. Never replace errors with empty success. Assert categories or stable meaning rather than full engine message text. |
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

Assessed interface for 003b (not implemented during 003a; subsequently added in 003b):

```rust
pub struct Bounds3D {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

pub async fn query_filtered_points(
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
    bounds: Bounds3D,
    classification: u8,
) -> Result<Vec<RecordBatch>>;
```

Arrays are indexed XYZ. Validate all six endpoints for finiteness and each
minimum <= maximum at the start of every filtered call, before MemTable creation.
Public fields permit convenient construction but cannot bypass entry-point checks;
no constructor or private-field abstraction is needed. Validate declared fields
by name, order, data type and nullability, ignoring schema/field metadata for this
structural comparison. Then let MemTable check batch compatibility. Use
`DataFusionError::Plan` for request/declared-schema rejection.

Use the fixed SQL below with `with_param_values(Vec<ScalarValue>)`: six
`ScalarValue::Float64(Some(value))` entries ordered xmin, xmax, ymin, ymax,
zmin, zmax, followed by `ScalarValue::UInt8(Some(classification))`.
Keep setup local to the new helper unless clearly useful shared setup emerges;
preserve the unfiltered helper's narrower existing contract.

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

## Seeded generator design — future implementation

The human explicitly chose **design only** on 2026-12-09. The 18-row boundary
fixture above is already constructed in code; neither it nor generated random
rows need dataset storage. Keep those independent, deliberately chosen boundary
cases in 003b even when a generator becomes available.

Prefer Rust for this first generator because consumers already accept Arrow
batches in Rust. This avoids a second runtime, serialization and a Python/Arrow
boundary. No comparative speed benchmark was run; this is an integration choice,
not a claim that Python is always slower.

Proposed home: `rust/spatial-core/src/tools/point_cloud.rs`, exported through
`src/tools/mod.rs` and `pub mod tools` in `src/lib.rs`. This is a reusable library
module under the existing package, not the repository-maintenance `tools/`
environment or a new crate. Do not create those files until implementation is
separately assigned. Other Rust components could import
`spatial_core::tools::point_cloud`; cross-language consumers remain future work.

Proposed minimal version-1 interface: a generator constructed from `seed: u64`
and `point_count: usize`, exposing the four-field schema and producing Arrow
batches on explicit requests of a positive batch size. An exhausted generator
returns no further batch; zero total points still exposes the schema. Reject a
zero batch size explicitly. Generation retains RNG state across requests so the
ordered rows are independent of batch splitting. No global RNG, runtime, file
writes, CLI, configurable terrain model or concurrency layer.

Proposed reproducibility contract:

- Use named `ChaCha8Rng` from the installed `rand_chacha` 0.9.0 implementation,
  not an unspecified default RNG. Form its 32-byte seed with the u64's eight
  little-endian bytes followed by 24 zero bytes; start at default stream/position.
- Consume exactly four successive `next_u32()` words per row, ordered X, Y, Z,
  classification. Map each coordinate word as
  `f64::from(word >> 19) / 4.0 - 1024.0`, giving quarter-metre values in
  `[-1024, 1023.75]`. Map class from the fourth word's upper eight bits.
- These bounded integers and binary fractions are exactly representable as
  Float64. Emit finite, non-null Float64 XYZ and non-null UInt8 class, in the
  assessed schema order, with synthetic Cartesian metre meaning and no CRS.
- Identity is generator version + algorithm/dependency version + seed + row count.
  Batch size changes layout, not row identity. Preserve version-1 output when
  evolving mappings; introduce a new version rather than silently changing it.
  Promise identical ordered values, not byte-identical future file encodings.

Future checks: a small reviewed golden prefix independent of the generator under
test; same version/seed/count repeated exactly; distinct chosen seeds; zero rows;
zero batch-size rejection; finite values/range/schema; one batch versus uneven
batches and prefix stability. Keep hand-derived filtering answers independent of
this random stream. Generation is O(N) work and O(B) batch memory; accumulating all
returned batches would still consume O(N) memory, as the current MemTable caller
does. Random points alone do not guarantee faces, duplicates or rare classes.

`rand_chacha` 0.9.0 and `rand_core` 0.9.5 already occur in Cargo.lock and the local
cache, but are not direct package dependencies. Future implementation must declare
needed direct dependencies and agree on that exception to this bundle's current
no-new-dependencies scope. No manifest/lockfile changes or installations occurred.
Installed primary source: `rand_chacha-0.9.0/src/lib.rs` documents deterministic,
portable output; `src/chacha.rs` implements `from_seed` and `next_u32`.
A generator is not a LAS/COPC writer, physical LiDAR simulator or performance
benchmark. Review its utility and resource envelope before implementation.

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
implementation. The contract/resource envelope was subsequently accepted on
2026-12-09; the proposed generator implementation remains deferred.
Generated rows are original non-sensitive code literals; no legacy dataset used.

**Label:** **Lesson 003a ready** — reviewed contract, feasibility assessment and
resource plan explicitly accepted, with unresolved concerns closed or scoped.
**Status / next action:** Accepted on 2026-12-09 by the human’s instruction to proceed to 003b after reading the task. Agent implementation of 003b is delegated; generator design remains deferred for implementation.

## Lesson 003a retrospective (Phase 3 — review)

### Outcome and ownership

Agent completed the delegated assessment on 2026-12-09. Human explicitly selected
**design only** for the seeded generator. No production code, tests, examples,
packages or dependency declarations were added. The separate filtered API,
entry-point validation and typed SQL binding are concrete choices for review.
See [003a teaching walkthrough](003a_walkthrough.md) for the explanation.

### Assessment evidence

Baseline: clean `feature/003-exact-filtering` at
`e2956638909c040bb84bcf322235e246ce2276e0`; evidence applies to existing source plus
this uncommitted documentation change. Source assessment, not runtime validation:

| Check | Result |
|---|---|
| Current `src/query.rs`, `src/lib.rs`, `examples/first_query.rs`, manifest/lockfile; focused `rg -n 'query_points' rust/spatial-core --glob '*.rs'` | Only existing library tests and first_query call the helper. Preserve them; add the new API/tests/example in 003b. |
| Installed DataFusion 56.0.0 `src/dataframe/mod.rs:2640` | `with_param_values` consumes the DataFrame and returns a fallible new one; positional Vec binding is documented. |
| Installed datafusion-expr 56.0.0 `src/expr.rs:2235`, `src/logical_plan/plan.rs:1844` | Binary comparisons infer placeholder types from the opposing expression; binding replaces placeholders with typed literals. |
| Installed datafusion-common 56.0.0 `src/scalar/mod.rs:402,420` | Float64 and UInt8 optional scalar variants exist. Seven-parameter execution remains unverified until 003b. |
| Independent fixture enumeration | 18 rows; 11 selected, sum Z=11, mean=1. Degenerate centre: 2/1. Other inside class 3: 1/2. Class 255: 0/null. Asymmetric example: 1/22. Per-row boundary assertions remain required. |
| `df -k .`; `du -sk rust/spatial-core/target /Users/sra/.cargo/registry` | About 164.8 GiB free; target 2,293,924 KiB (~2.19 GiB); registry/cache 212,312 KiB (~0.20 GiB). Retain existing locations and proposed growth/stop ceilings. Snapshot, not ongoing enforcement. |
| `rustc --version`; `cargo --version` | rustc 1.98.1; Cargo 1.98.1; local macOS development environment. No compiler execution/build in this assessment. |
| `tools/.venv/bin/python tools/repo_map.py --check` before edits | Current map; refreshed and checked again after documentation edits. |

Local Beacon lookup initially failed with SQLite access error 14; the specifically
approved local retry succeeded. No memory changes, uploads or tool repairs.
No Cargo tests, example execution, Clippy or rustfmt were run: Rust is unchanged
and 003a authorizes source assessment only. Prior linker warnings remain historical.
Final documentation verification on 2026-12-09: an inline Python check passed
all 49 local file-link targets across five bundle documents and independently
checked the 18-row selection, degenerate centre, alternate/absent classes and
asymmetric example. `git check-ignore` confirmed the walkthrough is visible while
an unrelated bundle artifact remains ignored. `git diff --check` passed.
`tools/.venv/bin/python tools/repo_map.py` refreshed the navigation map and
`tools/.venv/bin/python tools/repo_map.py --check` passed for the final tree.

### Acceptance rubric and next action

Contract, affected callers, binding feasibility, independent arithmetic and resource
preflight are assessed. Generator implementation is deferred by explicit choice.
At the original 003a handoff, human acceptance was pending and “Lesson 003a
ready” was not granted. The subsequent acceptance below supersedes that status
and authorizes 003b under the scoped offline commands above. No commits, pushes
or merge were authorized by either checkpoint.


### Human acceptance — 2026-12-09

The human reviewed the task and instructed: “Please implement 003b, I've read
through the task and please proceed to implementation.” This accepts the 003a
checkpoint and delegates 003b under its assessed contract/resource envelope.
The preceding pending-review evidence describes the original 003a handoff;
this acceptance supersedes its pending status. “Lesson 003a ready” is granted.
The generator is still design only; suggested sequencing is a separate bounded
implementation task after Sprint 003 filtering closeout, subject to assignment.
