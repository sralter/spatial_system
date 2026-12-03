# Lesson 002a walkthrough — Designing a small query integration

Created: 2026-12-03T19:05:20Z
Last updated: 2026-12-03T19:05:20Z

**Companion to:** [002a contract, assessment, and retrospective](002a_contract_and_setup.md).
**Status:** 002a accepted by the human on 2026-12-03. This explanation was requested
after acceptance; it does not rerun the assessment or grant another task's acceptance.
**Audience:** A Rust beginner learning how to turn a goal into an implementable contract.
**Branch:** `feature/002-first-query` → `main`; the original assessment was completed
on the explicitly agreed planning predecessor. The task record preserves its source
context, historical measurements, and subsequent human disposition.

## 1. What did we build in an assessment-only task?

002a produced an implementation decision, not an engine. Its starting question was:
“What exactly will we implement in 002b, and what will it cost to get there?”

Without this step, “run SQL on points” could grow to include files, coordinate
transformation, a parser, an index, a client, and a service. Each is a separate
engineering responsibility. We selected one observable slice: generated points,
an existing SQL engine, and one count/mean answer.

The important product of 002a was a boundary we could explain and test. Read the
[assessment](002a_contract_and_setup.md#assessment-concrete-implementation-and-setup-proposal)
for the authoritative decisions and sources; this companion explains their purpose.

## 2. Define behavior before choosing an API

Our contract separates success from failure and empty input from invalid setup:

| Situation | Expected behavior |
|---|---|
| Four rows whose Z values are `0,0,2,6` | Count 4, mean 2. |
| Two identical rows | Both count; no implicit deduplication. |
| Empty table with its XYZ schema | One aggregate row with count 0 and null mean. |
| A batch whose type conflicts with the table schema | Explicit error, not a fabricated empty answer. |

These are independently inspectable outcomes. The calculation `8/4=2` does not
depend on DataFusion, so it can later help us verify DataFusion integration.
Choosing small examples is a way to reduce uncertainty, not a claim that they
represent large geospatial workloads.

The input contract says non-null Float64 XYZ, finite values, and synthetic
Cartesian metres. Those words exclude unresolved questions about null coordinates,
NaNs, axis conversion, and real-world CRS metadata. They are documented limits;
they do not imply we implemented a general validator for every excluded case.

## 3. Choose the seam where our code meets existing machinery

Our proposed signature, subsequently implemented in 002b, was:

```rust
pub async fn query_points(
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
) -> Result<Vec<RecordBatch>>;
```

This is a signature sketch, with imports and implementation omitted. The complete
current code is [src/query.rs](../../../rust/spatial-core/src/query.rs).

Three design decisions are visible even before writing the body:

1. The input is already Arrow-shaped. We avoid converting every point through a
   custom mandatory `Point3D` structure solely to use a columnar engine.
2. The schema is separate from the batches. An empty input can still have names
   and types, so emptiness does not destroy the table definition.
3. The result and error stay native to DataFusion/Arrow. A new wrapper or error
   hierarchy would need a concrete responsibility beyond renaming existing types.

That is an abstraction boundary: our helper composes a few operations and exposes
a useful behavior. It does not duplicate DataFusion's SQL parser or aggregate
implementation. The application owns the runtime; the library exposes an async
operation rather than secretly starting a runtime for each call.

## 4. Why keep the existing package?

We inspected [Cargo.toml](../../../rust/spatial-core/Cargo.toml) and the library
source, then used offline Cargo metadata. At assessment time the package had one
library, four discovered historical binary targets, and no dependencies.

A new crate or workspace would have added another package boundary before we had
evidence it was needed. Reusing the library lets the example call one clear public
function. Preserving the old binary targets avoids turning implementation into
unrelated course-note cleanup.

That preservation has a practical consequence: our checks select targets explicitly.
`cargo test --lib` exercises the library tests. `cargo run --example first_query`
selects the example. An unqualified command can pull historical binaries into the
build and distract from the contract we are verifying. The commands and actual
002b results are recorded in [its retrospective](002b_first_query.md).

## 5. A direct dependency and a resolved graph answer different questions

This is the configuration chosen for the integration:

```toml
[dependencies]
datafusion = { version = "56.0.0", default-features = false, features = ["sql"] }

[dev-dependencies]
tokio = { version = "1.54.1", default-features = false, features = ["macros", "rt-multi-thread"] }
```

`Cargo.toml` expresses our requested dependencies and constraints. `Cargo.lock`
records the versions actually selected, including transitive crates used by those
dependencies. The assessment selected the former; 002b resolved the latter.
Current actual resolution is DataFusion 56.0.0, Arrow 60.2.0, and Tokio 1.54.1.
The Arrow result is within the approved 60.1-compatible family.

DataFusion is a normal dependency because the library calls it. Tokio is directly
used by the example/test entry-point macros, so our declaration is a dev dependency.
That does not mean Tokio is absent from DataFusion's own runtime dependency graph.
We import Arrow through `datafusion::arrow` to use the same type family as the engine.

Disabling defaults is a request at that dependency boundary, not a command to
remove every optional-looking function elsewhere in the graph. For example, the
actual 002b feature inspection found Zstd through Arrow IPC. We did not infer a
compression-free build merely from our top-level setting. Nor did we edit other
crates to shrink the graph without an agreed integration need.

## 6. Compatibility evidence has levels

In 002a we compared release metadata with the installed compiler: DataFusion's
declared Rust floor was 1.95.0, while installed Rust was 1.98.1. That established
that the stated minimum did not force an upgrade. It did not prove the complete
graph would compile and run locally.

We also inspected the tagged MemTable and aggregate sources. Those are evidence
about the selected release's contracts. Some browser pages identified older cached
versions; we did not silently treat them as the newest release's source. The
assessment records the primary links and retrieval limits.

Finally, 002b compiled and exercised the selected path on this Mac. That is stronger
execution evidence for this environment, but still no Windows result, large-data
scaling proof, or performance comparison. A disciplined engineer can use all three
levels—metadata, source inspection, execution—without confusing their implications.

## 7. Resource planning is part of interface design

At assessment time about 7 GiB of disk was available. We proposed a 12 GiB starting
free-disk allowance, cache/build budgets, two compilation jobs, and a reassessment
point for a long first build. The human later cleared space independently; the
agent observed about 60 GiB free before 002b setup. We retained the original budgets
rather than treating the extra space as permission to expand the project.

These profile settings were part of that decision:

```toml
[profile.dev]
debug = 0
incremental = false

[profile.test]
debug = 0
incremental = false
```

They omit ordinary compiler debug information and incremental-compilation state
for this package's configured profiles. This trades debugger detail and some
repeat-build convenience for disk use. Debug information and symbol stripping are
separate controls; this does not promise tiny executables or eliminate unwind
metadata. [Cargo profile settings](https://doc.rust-lang.org/cargo/reference/profiles.html)

The actual 002b costs are now in its retrospective and
[artifact walkthrough](002b_walkthrough.md#15-why-is-a-tiny-program-accompanied-by-about-22-gib-of-build-output).
The four synthetic points created no dataset files. Compiled dependencies and
linked executables explain the large build directory; they are different from
the source checkout, Cargo downloads, runtime RAM, and deployment size.

## 8. What to take into the next review

002a's useful pattern is: define behavior, inspect the existing home, select the
smallest integration seam, establish independent expected results, and state costs
and remaining uncertainty before installation. This is broadly applicable systems
work, not ceremony unique to SQL engines.

An optional exercise is to ask what new decisions a file reader would introduce:
who owns the source, what metadata must survive decoding, how batches are bounded,
and how read failures differ from empty selections. Those questions explain why we
deferred readers rather than adding them to the first query lesson.

The human already accepted 002a. Reading this companion does not automatically
accept 002b, authorize 002c, or certify understanding. Continue with the
[002b code walkthrough](002b_walkthrough.md) and the actual source at your pace.
