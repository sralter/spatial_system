# Lesson 002b — Execute the first SQL aggregate

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-03T21:18:22Z

> **Sprint:** 002 · **Workstream:** [First DataFusion integration](README.md) · **Tier:** B
> **Phase:** 3 — accepted · **Status:** Accepted in the human Sprint 002 closeout, 2026-12-03
> **Handoff:** “Lesson 002b ready” — granted by final human acceptance

**Requires:** Explicitly accepted [002a](002a_contract_and_setup.md), including
concrete files, compatible dependencies, resource limits, and setup authorization.
**Blocks:** [002c](002c_verification_and_handoff.md); hard acceptance dependency.
**Parent record:** [Bundle overview](README.md).
**Reference:** Accepted 002a contract;
[coding conventions](../../../.rules/coding_conventions.mdc),
[testing](../../../.rules/testing.mdc), and
[logging/errors](../../../.rules/logging_and_errors.mdc).
**Working branch / merge target:** `feature/002-first-query` → `main`; the approved
planning branch was merged locally first, by explicit request.
**Ownership:** Human reviewed/approved the assignment and delegated agent
implementation, verification, and retrospective on 2026-12-03, waiving the human
attempt for this lesson. Final review/acceptance of the result remains human-owned.

## Objective

Implement the smallest agreed Rust path that constructs synthetic point batches,
registers `points`, runs the fixed COUNT/AVG query, and returns a verified result.

**Done when:**

1. Approved setup is complete within agreed costs, with manifests/lockfile consistent.
2. One nonempty case and the empty-input case execute through DataFusion correctly.
3. Relevant failures are surfaced, not replaced with plausible aggregate values.
4. The human can follow the data path and accepts the implementation and checks.

## Why this lesson exists

The reusable SQL machinery already exists. This lesson establishes our integration
boundary and teaches where input construction, table registration, query planning,
execution, and result inspection occur. A small working path exposes mistakes
before file-format and spatial concerns are introduced.

## Context walkthrough — what exists

At drafting time the package contains only the `add` scaffold and historical
notes; no Arrow/DataFusion path existed. The human subsequently accepted 002a
and authorized setup/implementation after independent cleanup resolved disk space.
The implementation and observed results are recorded in the retrospective below.
Read [lib.rs](../../../rust/spatial-core/src/lib.rs) and
[Cargo.toml](../../../rust/spatial-core/Cargo.toml) again if they have changed.

## Approach and alternatives

Use existing Arrow and DataFusion APIs, preserving their native data and error
representations where practical. Keep the query path small; avoid a mandatory
`Point3D` layer, custom aggregation, service, or configuration framework. The assessed 002a shape is
`src/query.rs` with inline unit tests, one export in `src/lib.rs`, and
`examples/first_query.rs` in `rust/spatial-core/`. Use the native signature, exact
fixtures, dependencies/profiles, error check, and commands recorded in 002a after
acceptance; keep one authoritative setup specification there.
Do not expose a general arbitrary-SQL API merely to execute this fixed query.

Add meaningful tests with the implementation; 002c is not permission to postpone
all verification. Separate example output formatting from result correctness if
that improves clarity without creating an extra framework.

## Sketches

Conceptual flow, not production code:

```text
generated finite XYZ columns in declared units
  → typed Arrow batch(es) with an explicit schema
  → register in-memory table as points
  → plan and execute the agreed COUNT/AVG SQL
  → inspect aggregate schema, single row, count, and nullable mean
```

For the accepted Z values `[0, 0, 2, 6]`, expect count 4 and mean 2. For zero rows,
keep the table schema and expect one result row with count 0 and null mean.
These are the accepted 002a fixtures; a construction error is not empty input.
The wrong-Z-type rejection check described there is implemented.

## Subtasks (Phase 2 checklist)

| # | Change | Callers/checks/docs |
|---|---|---|
| 1 | Apply only the approved dependency setup and features. | Manifest/lockfile and actual build costs; stop on material overruns. |
| 2 | Construct agreed synthetic batches and register `points`. | Relevant library/example caller; ordinary and empty cases. |
| 3 | Execute fixed SQL and expose the agreed native result/error boundary. | Assert schema, exactly one row, count, and mean/null values. |
| 4 | Add essential tests and verify one relevant error path chosen in 002a. | No silent success fallback; no unrelated test framework. |
| 5 | Document the actual entry point and minimal usage, then request review. | Retrospective evidence, ownership, known gaps, and bundle status. |

## Acceptance criteria

| # | Behavior | Verification |
|---|---|---|
| 1 | Nonempty aggregate matches independent arithmetic. | Focused Rust test through the actual DataFusion path. |
| 2 | Empty input preserves schema and produces count 0 / null mean in one row. | Focused empty-case test; check nullness rather than substituting zero. |
| 3 | A relevant failure remains visible to the caller. | Deliberate failure check at the chosen interface, documented with expected error behavior. |
| 4 | Setup stays within accepted scope and uses consistent dependencies. | Actual versions/build outcome and changed manifest/lockfile inspection. |
| 5 | Human understands and accepts the working path. | Review of implementation, result, and evidence; explicit acceptance. |

## Out of scope

File I/O, SQL-provider implementation for custom formats, filtering, classification,
pruning, generic SQL submission, bindings, services, package moves not agreed in
002a, benchmark tooling, and unrelated historical target fixes.

## Assumptions

The human accepted 002a and explicitly delegated this lesson, including its
approved setup. Free disk was rechecked at approximately 60 GiB; the 12 GiB
starting condition and unchanged cache/build budgets apply.
Synthetic points are constructed in code. The first query demonstrates integration
only; no bounded-memory, large-data, or cross-platform performance claim follows.

**Label:** **Lesson 002b ready** — working query, essential checks, explanation,
and explicit human acceptance exist; final sprint verification remains in 002c.
**Status / next action:** Accepted and closed as part of Sprint 002 on 2026-12-03.
Historical execution/review-pending statements in the retrospective describe the
original handoff; the later final disposition below supersedes those status claims.
Branch integration and the next sprint remain separate actions.

## Lesson 002b retrospective (Phase 3 — review)

**Teaching companion:** [002b walkthrough](002b_walkthrough.md), prepared after
the waived human attempt. The companion explains the work; this retrospective
remains the execution/acceptance evidence record.

### Summary and ownership

On 2026-12-03 the human approved 002a and the 002b assignment, waived the human
attempt for 002b, and explicitly delegated implementation through Phase 3 and this
retrospective. The agent implemented the work; no human attempt occurred. Approval
of the assignment is not recorded as acceptance of the resulting code.

Implemented one async `query_points(schema, batches)` helper in `src/query.rs`,
exported by `src/lib.rs`, plus focused inline tests, `examples/first_query.rs`, and
the component README. Existing `add` and historical binaries/notes remain intact.
The function creates one MemTable partition, a fresh one-partition DataFusion
session, registers `points`, runs the fixed SQL, and returns native Arrow results.
Errors propagate without a successful-looking fallback.

### Acceptance rubric

| Criterion | Actual result / evidence |
|---|---|
| Nonempty aggregate | Passed: duplicate-preserving count 4 / mean 2; exact result schema asserted. |
| Empty input | Passed: one aggregate row, count 0 non-null, Float64 mean null; input schema retained with no batches. |
| Relevant failure | Passed: wrong-Z-type batch against the declared XYZ schema returns a DataFusion planning error. |
| Setup and resource scope | Passed for this Mac: locked versions compiled, selected root features verified, cache/build storage below budgets. |
| Human understanding/acceptance | Pending review of the implemented path and evidence. No readiness label or final integration granted. |

The uneven 1+3 batch split also passes with count 4 / mean 2. Expected values
come from the hand-authored rows and Z sum 8, not a second call to the query code.

### Verification

Executed 2026-12-03 on Darwin arm64 with rustc 1.98.1 (`48a229cea`) and cargo
1.98.1 (`797e8a9bc`), using mise shims. Resolved DataFusion 56.0.0, Arrow 60.2.0,
and Tokio 1.54.1. Arrow 60.2.0 is within the approved 60.1-compatible requirement;
there is no second Arrow major. No toolchain, linker, or system package was installed.

| Command from repository root | Observed result |
|---|---|
| `cargo generate-lockfile --manifest-path rust/spatial-core/Cargo.toml` | Success; 240 registry packages resolved under compatible-version requirements. |
| `cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --jobs 2` | Success; 5 passed, 0 failed/ignored: 4 query tests plus the retained scaffold test. Initial build 3m 00s; test execution 0.03s. |
| `cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --jobs 2` | Success; `point_count=4 mean_z=2`. Build 5.95s; actual documented command executed. |
| `cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --locked --jobs 2 -- -D warnings` | Success, no Clippy diagnostics; 45.55s. This checks library/example targets, not every historical target. |
| `rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs` | Passed; small lib.rs export edit also inspected. |
| `cargo tree --manifest-path rust/spatial-core/Cargo.toml --locked --offline -e features -i datafusion` | Only root SQL/datafusion-sql/sqlparser features enabled; default feature set not enabled. |
| `cargo tree --manifest-path rust/spatial-core/Cargo.toml --locked --offline -e features -i zstd` | Zstd still arrives through Arrow IPC defaults, despite the disabled top-level DataFusion compression feature. |

Both test/example links emitted the macOS warning that the `__eh_frame` section
exceeds the 16 MB compact-unwind offset limit and exception-handling performance
might be affected. Linking and execution succeeded. The warning was not suppressed;
Clippy is a check, not a link, and its success does not erase that warning. No
benchmark or exception-unwind performance claim was made. No build/test/lint failure,
assertion weakening, or engine-code remediation was needed in this execution.

Source context: `5927302` (approved planning/002a commit merged into local main),
with uncommitted 002b source/manifest/lockfile changes on `feature/002-first-query`.
Implementation SHA-256: `23a226b66d486a6697a4b2c563dbcd3fc79bf00ea16b7a847ef6cd11a0b2a73a`.
The digest concatenates sorted path + NUL + file bytes + NUL for Cargo.toml,
Cargo.lock, src/lib.rs, src/query.rs, and examples/first_query.rs, all relative to
`rust/spatial-core/` with that prefix included in each path. It does not identify
README/rule/status edits or imply these source changes are committed.

Final document checks verified 200 local links/anchors across 30 maintained
records, the unchanged tested-source fingerprint, source-file inclusion, and
002c's unstarted status. An initial `git diff --check` flagged an extra blank line
at this retrospective's EOF; it was removed before the final passing check.
The repository map was refreshed and its `--check` passed. No unrelated historical
Rust notes, coursework, ignore settings, or shared tool configuration changed.

### Storage and setup

Preflight observed about 60 GiB free after independent human cleanup, exceeding
the retained **12 GiB free-disk starting allowance**. This is disk space, not RAM.
The agent did not delete retained artifacts or use additional available space to
expand the budgets. During setup the registry grew from absent to about 207 MiB;
final observation was 212,312 KiB. Package target grew from 16,068 KiB to
2,293,644 KiB (about 2.19 GiB) including tests, example linking, and Clippy metadata.
About 58 GiB remained free. Periodic checks stayed below 2 GiB additional cache,
6 GiB additional target storage, and 30 minutes build time, with more than 3 GiB
free throughout observed checks; these observations are not enforced quotas.

The cache contains 214 compressed crate archives totaling approximately 24.4 MiB;
that is stored compressed size, not measured network traffic or the full expanded
cache. No reliable total network-byte measurement was taken. No Parquet crate is
in the lockfile. Required transitive CSV/JSON/IPC, nested-function, and compression
code remains in the dependency graph; default-feature disabling does not eliminate
all such code.

Only the existing Cargo cache and package target tree were used. Debug information
and incremental builds are disabled as approved. No fixture files, datasets, extra
environments, release builds, rustdoc builds, or separate verification framework
were created. Build products are ignored and reusable for subsequent checks.

### Teaching notes and next action

Arrow supplies the typed columns/batches; MemTable exposes those batches to a
session; DataFusion plans and executes COUNT/AVG. The helper composes these pieces
instead of implementing SQL parsing, aggregation, or a mandatory Point3D model.
Empty data still has a schema and a partition. Batch splitting must not change
counts or turn AVG into an unweighted average of batch means.

The four query tests exercise real DataFusion execution or its real schema
boundary, not mocked responses. The small synthetic fixture is inspectable and
constructed only in memory; the exact mean assertion applies to these selected
values, not arbitrary floating-point workloads.

Human review is next. No Windows/other-platform checks, file readers, filters,
COPC pruning, large-data tests, memory-scaling tests, or performance comparisons
were run. The Apple linker warning is a known limitation to revisit if it blocks
use or when performance/packaging becomes a scoped task. 002c remains unstarted;
reuse this evidence there rather than rebuilding the same harness. Keep the sprint
branch through remaining work and merge only after the resulting work is explicitly
approved; no automatic commits or pushes were performed.

### Subsequent disposition — 2026-12-03

After receiving the implementation and teaching walkthrough, the human requested,
“Please proceed with implementing 002c” and its retrospective walkthrough. This
direction is recorded as authorization to progress from 002b; it does not imply a
separate certification of understanding or final Sprint 002 acceptance. The
[002c handoff](002c_verification_and_handoff.md) records one additional test and
updated verification without rewriting the historical 002b results above.

### Final human acceptance — 2026-12-03

The human explicitly declared Sprint 002 accepted after reviewing the work and
teaching material and reporting the changes pushed. This includes Lesson 002b.
Accepted implementation/handoff revision: `9e0b63eb1ea270368d742912d0f657d002b686de`.
The original execution evidence, limitations, and pending-review vintage above
are preserved; final human acceptance supersedes the earlier pending status. No
new tests, commit, push, or merge occurred while recording this disposition.
