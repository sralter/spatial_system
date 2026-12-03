# Lesson 002a — Agree on the query contract and setup

Created: 2026-12-02T19:49:36Z
Last updated: 2026-12-03T19:05:20Z

> **Sprint:** 002 · **Workstream:** [First DataFusion integration](README.md) · **Tier:** A
> **Phase:** 3 — review · **Status:** Accepted by the human on 2026-12-03
> **Handoff:** “Lesson 002a ready” — granted by explicit human acceptance

**Requires:** Accepted [Sprint 1 closeout](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Blocks:** [002b](002b_first_query.md); this is a hard acceptance dependency.
**Parent record:** [Bundle overview](README.md).
**Reference:** [Architecture](../../../.rules/architecture.mdc),
[dependencies](../../../.rules/dependencies.mdc), and
[Cargo manifest](../../../rust/spatial-core/Cargo.toml).
**Working branch / merge target:** Assessment completed on `feature/sprint-002-planning`,
merged locally into `main` at `5927302` by explicit request. Remaining Sprint 002
work continues on `feature/002-first-query` → `main`. This agreed transition is an
exception to the new one-branch-per-bundle default.
**Ownership:** On 2026-12-03 the human reviewed the assignment, delegated 002a to
the agent, and waived the human attempt for this lesson. The agent performed the
assessment and document updates. The human retains final acceptance and ownership
of subsequent lessons; no engine code or installation was delegated by this request.

## Objective

Turn the accepted first-query goal into one concrete, affordable implementation
assignment without installing dependencies or writing engine code in this lesson.

**Done when:**

1. Inputs, outputs, error behavior, and independent expected results are agreed.
2. Component location and the runnable example/test shape are agreed.
3. Compatible dependency versions/features, toolchain requirements, installation
   locations, expected download/disk/build costs, and material unknowns are recorded.
4. The human accepts the decisions and identifies what setup execution is authorized.

## Why this lesson exists

The first query should teach a visible path from typed columns to a SQL result.
Choosing unnecessary representations or broad default features could obscure that
path and repeat the old benchmark's setup overhead. Selecting packages and
authorizing their installation are separate decisions under the dependency rule.

## Context walkthrough — what exists

| Artifact | Inspected state / responsibility |
|---|---|
| [lib.rs](../../../rust/spatial-core/src/lib.rs) | `add` scaffold and one unit test; no engine interface. |
| [Cargo.toml](../../../rust/spatial-core/Cargo.toml) | Edition 2024, version 0.1.0, no dependencies. |
| [mise.toml](../../../mise.toml) | Rust `stable` policy; not evidence of the installed compiler version. |
| [Sprint 1](../spatial_edge_platform_sprint_1_v0.0.1.md) | Accepted outcome and boundaries; legacy tools retained, not required. |

Historical notes/binaries in the Rust package are not new engine components.
Inspect relevant Cargo target behavior before prescribing package-wide checks;
do not repair unrelated learning targets during this lesson.

## Approach and alternatives

Use the existing `rust/spatial-core/` package, subject to human acceptance below.
Offline Cargo metadata confirms one library and four automatically discovered
historical binary targets. Explicit `--lib` and `--example first_query` checks keep
this assignment separate from those binaries. Source inspection found note files
with commented-out entry points, so an unqualified package build/test would be an
unhelpful default. None of those targets was compiled or changed in this assessment.
A new crate/workspace and source moves have no demonstrated need at this stage.

Use DataFusion's existing in-memory table path. Verify the selected version's
official documentation/examples for Arrow compatibility, async runtime needs,
minimum Rust version, and feature flags. The assessment below proposes concrete
versions and a native Arrow/result boundary; runtime compatibility remains to be
tested in 002b after acceptance and setup authorization.

## Sketches

Assessment proposal for human acceptance, not an implemented schema:

| Boundary | Proposed shape |
|---|---|
| Input | Non-null, finite Float64 `x`, `y`, `z`; synthetic Cartesian frame, metres on all axes; no geographic CRS. |
| Table | Registered as `points`; preserve duplicates and the schema even with zero rows. |
| Query | Fixed `SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points;` |
| Output | Exactly one aggregate row across collected batches, columns in SQL order: `point_count` Int64 non-null, `mean_z` Float64 nullable. Count is exact; empty mean is null, never zero or NaN. |
| Errors | Propagate construction, registration, planning, and execution failures; never turn failure into a valid zero/null answer. |

Do not add a generic input-validation API. Null/non-finite coordinates, arbitrary
schemas, and arbitrary user-submitted SQL are outside the proposed initial scope;
document this limit instead of claiming general support.

Use hand-authored rows `(0,0,0)`, `(0,0,0)`, `(1,1,2)`, `(2,2,6)` in metres.
Z sum is 8, count is 4, and mean is 2. These integer-valued f64 examples are exactly
representable; assert the mean exactly for these selected cases, not as a general
floating-point guarantee. Zero rows yield count 0 and null mean. Include a second
representation of the same rows split into batches of one and three: the mean
remains 2, whereas averaging the two batch means would incorrectly give 4/3.

## Assessment: concrete implementation and setup proposal

### Interface, files, and failures

Keep one native async boundary, without a custom point or summary type:

```rust
// Signature sketch only; not compiled or implemented.
pub async fn query_points(
    schema: datafusion::arrow::datatypes::SchemaRef,
    batches: Vec<datafusion::arrow::record_batch::RecordBatch>,
) -> datafusion::error::Result<Vec<datafusion::arrow::record_batch::RecordBatch>>;
```

The caller supplies the declared, trusted XYZ schema and batches; arbitrary schemas
are not supported by contract. The helper creates a fresh session, registers one
in-memory table, and executes only the fixed SQL above. It returns native results
and propagates construction/registration/planning/execution errors without panic
or fallback values. No SQL string is accepted from a caller. The caller runs the
async helper inside Tokio; the library does not create or hide its own runtime.

The empty representation is the declared schema and an empty batch vector inside
one partition (`vec![vec![]]`), not zero partitions. For a rejection check, supply
the correct declared XYZ schema with a batch whose `z` is Int64 rather than Float64;
table construction should return an error. This checks an existing boundary,
without creating a generic schema-validation framework.

| Proposed file | Responsibility / lesson |
|---|---|
| `rust/spatial-core/Cargo.toml` and `Cargo.lock` | Approved dependencies and low-disk development profiles; 002b. |
| `rust/spatial-core/src/lib.rs` | Export `query`; retain existing scaffold/test; 002b. |
| `rust/spatial-core/src/query.rs` | One async helper and focused inline unit tests; 002b, completed in 002c. |
| `rust/spatial-core/examples/first_query.rs` | Small runnable example using the helper; first path in 002b, final demonstration in 002c. |
| `rust/spatial-core/README.md` | Component purpose, input contract/units, commands, and limitations; 002b/002c. |

These future paths are a plan, not files created by 002a. Inline unit tests permit
`cargo test --lib` without building the historical binary targets. Example output
prints count/nullable mean and propagates errors; it need not add a table renderer.

### Dependency selection

Candidate declarations for 002b; **not applied**:

```toml
[dependencies]
datafusion = { version = "56.0.0", default-features = false, features = ["sql"] }

[dev-dependencies]
tokio = { version = "1.54.1", default-features = false, features = ["macros", "rt-multi-thread"] }

[profile.dev]
debug = 0
incremental = false

[profile.test]
debug = 0
incremental = false
```

Cargo's normal compatible-version requirements apply; retain the actual resolution
in `Cargo.lock`, inspect its features, and use `--locked` after initial resolution.
The sampled DataFusion release requires Rust 1.95.0 and Arrow 60.1.0-compatible
crates. Installed Rust/Cargo 1.98.1 satisfy that declared Rust floor; this is not a
compiled compatibility result. Use `datafusion::arrow` re-exports so a separate
Arrow dependency cannot accidentally introduce another major version. No toolchain
upgrade, root workspace, Python environment, or change to `mise.toml` is proposed.

SQL is needed; Parquet, compression, and optional expression families are not needed
for this query. Disabling defaults reduces optional dependencies; it does not strip
all file/network-related transitive crates from DataFusion. Tokio is used directly
only by example/test macros, so it is a dev dependency. Its selected version meets
DataFusion's `^1.52` requirement. Runtime worker count and query target partitions
should both be small (propose 2 workers and 1 target partition) for this fixture.
Actual feature unification is still unverified until Cargo resolution.

The zero-debug, non-incremental profiles trade debugging information and faster
repeat compilation for less disk usage. Use development/test builds only; no
release build, documentation build, LTO, or new linker is proposed. Compiler/linker
availability for the resolved graph remains a first-build check; do not install
system tools automatically if it fails.

### Resource envelope and authorization

Observed on 2026-12-03: macOS/Darwin arm64; package `target/` approximately 16 MB;
`df -h` reports approximately **7.0 GiB available** on the project volume. No selected
DataFusion/Arrow/Tokio source directories were present in the existing Cargo source
cache. `CARGO_HOME` resolves to `/Users/sra/.cargo`; `CARGO_TARGET_DIR` is unset and
offline metadata identifies `rust/spatial-core/target/` as the build directory.
No Cargo config was present at the home, repository, or package paths inspected;
`RUSTFLAGS` was unset. Disk availability is a point-in-time measurement.

There is no resolved graph or cold-build measurement yet. Planning expectation,
with low confidence: hundreds of MiB of package/index downloads, several GiB of
expanded source/build artifacts, and a cold build measured in minutes to tens of
minutes. These are engineering estimates, not upstream guarantees or local results;
published rustdoc sizes/build durations are not our setup costs.

Proposed envelope for a separately authorized first setup:

| Resource | Proposed limit / stop condition |
|---|---|
| Downloads | Planning allowance of roughly 0.1–1 GiB of registry/index/crate traffic, unmeasured. Reassess if resolution reveals materially larger requirements. Expanded cache size is not network-byte accounting; no exact transfer quota is claimed. |
| Cache expansion | At most 2 GiB additional Cargo cache/source storage under `/Users/sra/.cargo`. |
| Build artifacts | At most 6 GiB additional package `target/` storage; limit compilation to 2 jobs. |
| Free space | Start only with at least 12 GiB free on the shared volume; interrupt if observed free space drops below 3 GiB. |
| Build time | Reassess after 30 minutes of active first-build time rather than silently continuing. |

These are an estimated download allowance and proposed local budgets, not a
guarantee that the build fits.
Check resources during execution; a threshold check is not a filesystem quota.
At assessment time the observed 7 GiB did **not** meet the starting condition.
The human subsequently reported independent cleanup and approved continuation;
a preflight on 2026-12-03 observed approximately 60 GiB free. The 12 GiB starting
requirement and existing budgets are retained. The agent performed no cleanup or
relocation.

The 002a delegation covers this assessment and document updates only. No Cargo
fetch, dependency resolution with downloads, build, installation, manifest/lockfile
edit, or engine implementation has been performed or authorized for 002b. Human
review must accept or revise this contract/resource proposal and explicitly cover
setup execution; existing authorization should not be requested twice.

### Planned commands after acceptance and authorized setup

Run from the repository root. Initial dependency/lockfile resolution happens only
after the accepted manifest edits; the commands below are future checks, **not run**:

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --jobs 2
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --jobs 2
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --example first_query --locked --jobs 2 -- -D warnings
rustfmt --check --edition 2024 rust/spatial-core/src/query.rs rust/spatial-core/examples/first_query.rs
```

Check the small `lib.rs` export edit as well. Do not run unqualified `cargo test`,
`--all-targets`, or a package-wide formatting rewrite over historical notes. If a
selected tool is unavailable, report it rather than installing it automatically.

### Primary-source evidence

Read on 2026-12-03; metadata/source inspection, not execution:

- [DataFusion 56.0.0 release manifest](https://raw.githubusercontent.com/apache/datafusion/56.0.0/Cargo.toml): Rust floor and Arrow family.
- [Published manifest](https://docs.rs/crate/datafusion/56.0.0/source/Cargo.toml)
  and [feature definitions](https://docs.rs/crate/datafusion/56.0.0/features): SQL feature and Tokio requirement. The browser served these through `latest` with a 56.0.0 header.
- [Tagged library source](https://raw.githubusercontent.com/apache/datafusion/56.0.0/datafusion/core/src/lib.rs): Arrow re-export.
- [Tagged MemTable source](https://raw.githubusercontent.com/apache/datafusion/56.0.0/datafusion/catalog/src/memory/table.rs): schema/batch checks and nonempty partition requirement.
- [Tagged COUNT](https://raw.githubusercontent.com/apache/datafusion/56.0.0/datafusion/functions-aggregate/src/count.rs)
  and [AVG](https://raw.githubusercontent.com/apache/datafusion/56.0.0/datafusion/functions-aggregate/src/average.rs): Int64 non-null count and Float64 return type for this AVG input.
- [SessionContext](https://docs.rs/datafusion/56.0.0/datafusion/execution/context/struct.SessionContext.html): registration and async SQL/collection path; browser `latest` response identified 56.0.0.
- [Tokio 1.54.1 features](https://docs.rs/crate/tokio/1.54.1/features): macros and multithread runtime features; no need for `full`.

Some browser requests to exact-version API/source URLs failed, and some `latest`
pages identified older 55.x releases. Those older pages were not treated as 56.0.0
proof. Four bounded tagged source files were subsequently retrieved directly from
the official repository to confirm the relevant contracts; no crate archive or
dependency was downloaded. Exact resolved APIs still need the 002b compile/test.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence to record |
|---|---|---|
| 1 | Confirm package location, relevant targets, and installed compiler/Cargo versions with read-only checks. | Actual paths, versions, and any target conflict. |
| 2 | Check compatible DataFusion/Arrow/runtime APIs using official sources. | Versioned references, features, direct dependencies, and rationale. |
| 3 | Estimate setup impact without installing; identify Cargo cache/build locations and any shared changes. | Expected ranges, basis, uncertainties, and an agreed stop condition if costs exceed scope. |
| 4 | Resolve schema, result types, error contract, fixture cases, interface, and example/test locations. | Accepted choices and concrete files to be changed in 002b/002c. |
| 5 | Update this record and downstream sketches, then present for human acceptance. | Acceptance or open issues; explicit setup authorization status. |

Do not run dependency fetch/build/install commands or modify manifests/lockfiles
as an investigation shortcut. If costs cannot be estimated without a download,
report that limitation and agree on a bounded download before proceeding.

## Acceptance criteria

| # | Criterion | Verification |
|---|---|---|
| 1 | Contract includes ordinary, duplicate, and empty inputs with meaningful expected answers. | Human reviews independent calculations and units. |
| 2 | One package/interface choice fits the existing repository without unrelated moves. | Source, target, caller, and planned file inspection. |
| 3 | Version/features and resource proposal is actionable and honest about unknowns. | Official compatibility evidence; installed tool versions distinguished from policy. |
| 4 | Setup authority and limits are explicit. | Human acceptance recorded; no install claimed or performed by this assessment. |

## Out of scope

Engine code, package installation, manifest/lockfile edits, full SQL security
interfaces, files, filtering, benchmarks, CI, legacy repair, and coursework changes.

## Assumptions

Accepted: the original sprint outcome and the explicit agent delegation for this
assessment. The concrete package/interface/schema/dependency/resource choices above
are now assessed proposals awaiting human acceptance, not approved installation
instructions. Later lessons retain human implementation ownership. No external
dataset or committed fixture approval is needed for points constructed in Rust code.

**Label:** **Lesson 002a ready** — human accepted the documented contract, setup
decision, and resource plan. It does not itself establish installation authority.
**Status / next action:** Human explicitly approved 002a and the 002b assignment on
2026-12-03, delegated 002b implementation through verification/retrospective, and
retained the 12 GiB free-disk preflight. Setup authority now covers the approved
002b dependency/build work within the recorded budgets. 002b results still require
human review; this is not advance acceptance of an implementation.

## Lesson 002a retrospective (Phase 3 — review)

**Teaching companion:** [002a walkthrough](002a_walkthrough.md), prepared after
the waived human attempt. The companion explains the work; this retrospective
remains the execution/acceptance evidence record.

### Summary and ownership

Assessment executed by the agent on 2026-12-03 after the human reviewed/delegated
002a and waived the human attempt. No human implementation attempt occurred.
Package reuse, a single native query boundary, exact synthetic expectations,
minimal features, scoped commands, and a proposed resource envelope are documented.
Downstream planning records were synchronized; their implementation did not begin.

### Acceptance rubric

| Criterion | Actual result / evidence |
|---|---|
| Contract and independent answers | Specified above: duplicate and split-batch count 4 / mean 2, empty count 0 / null mean, schema mismatch rejected. Human acceptance pending. |
| Package/interface fit | Offline metadata confirms the existing library and four binary targets; scoped checks avoid historical notes. Future paths/signature recorded, not created. |
| Compatibility and cost proposal | 56.0.0 manifest/tagged source and Tokio feature metadata inspected; installed compiler exceeds declared minimum. No resolution/build performed; costs remain estimates and budgets. |
| Setup authority | Assessment/document edits authorized. Setup remains unapproved; measured free disk is below the proposed precondition. |

### Verification evidence

Context revision: `26e06db4b82ed5713ed2089b81e067e8ad457fb7`; working tree was clean
when assessment began. Assessment document changes are uncommitted and are not
described by that hash. Environment: Darwin arm64, rustc 1.98.1
(`48a229cea`, 2026-09-01), cargo 1.98.1 (`797e8a9bc`, 2026-08-05).

Executed read-only checks on 2026-12-03:

- `rustc --version`, `cargo --version`, `command -v rustc cargo mise`, `uname -sm`:
  established versions, mise shims, and platform.
- `cargo metadata --offline --no-deps --format-version 1 --manifest-path rust/spatial-core/Cargo.toml`:
  success; zero dependencies, one library, four binary targets, target directory identified.
- Source/manifest/lockfile and relevant target declarations inspected; no compiler
  result inferred from source inspection.
- `du -sh /Users/sra/files/projects/spatial_system/rust/spatial-core/target`:
  approximately 16 MB. `df -h /Users/sra/files/projects/spatial_system`:
  approximately 7.0 GiB available. Selected Cargo source-cache directory checks:
  no DataFusion, Arrow, or Tokio sources found. No cache/environment was created.
- Beacon local recall returned no approved DataFusion memories after the supported
  SQLite-access retry; no uploads occurred.
- Official source/metadata retrieval: browser failures/stale versions noted above;
  sandbox DNS failure on the first direct-source request, followed by a successful
  approved read of four tagged source files. This was source research, not setup.

Handoff checks: `git diff --check` passed; a read-only Python check verified 50
local links/anchors across five planning records, whitespace, lesson sections,
and the unstarted 002b/002c status. `tools/.venv/bin/python tools/repo_map.py`
refreshed the map and its `--check` passed. `git diff --exit-code -- rust mise.toml
.gitignore .rules` confirmed those inputs unchanged. Cargo builds/tests, lockfile
resolution, installation, resource accounting
during a build, and all non-Mac execution were **not run**; they require 002b setup.

### Teaching notes, gaps, and next

The schema describes an empty table even when no batches exist; a missing partition
is a construction error rather than a valid empty table. Weighted aggregation across
batches is another reason to let DataFusion compute AVG rather than averaging batch
means ourselves. Arrow re-exports keep our batch types aligned with the engine.

Human review/acceptance pending. The setup proposal is concrete, but neither the
resolved graph nor actual cold-build costs are verified. Next owner: human reviews
002a and chooses the disk/resource approach; then separately authorizes the agreed
002b execution. No automatic cleanup, installation, or dependent implementation.

### Subsequent human disposition — 2026-12-03

The human explicitly approved 002a's work and the 002b assignment, waived the
human attempt for 002b, and authorized agent execution through Phase 3 and its
retrospective. Independent human cleanup resolved the disk precondition; the
agent rechecked approximately 60 GiB free before setup. No new resource budget
was inferred from the additional available space. The original assessment above
remains a historical record of what was and was not verified at that checkpoint.
