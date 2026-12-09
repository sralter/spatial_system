# Lesson 003c walkthrough — Explain what the evidence establishes

Created: 2026-12-09T17:13:36Z
Last updated: 2026-12-09T17:18:01Z

The human reviewed 003c, approved its execution and asked to persist the generator
design. This companion teaches the verification/handoff; the
[003c retrospective](003c_verification_and_handoff.md#lesson-003c-retrospective-phase-3--review)
records exact commands, environment, outcomes and remaining acceptance.

Source context: `b775b2d47de11fbd67ec38383a2f01aff9d4fd97`, clean before this task,
on `feature/003-exact-filtering`. Inspected and checked on 2026-12-09. This task
changes documentation/links/ignore/navigation only, not the Rust implementation.
Fifteen tests, both demonstrations, scoped Clippy and rustfmt pass. Final Sprint
003 human acceptance is pending; approving execution did not pre-accept its result.

## 1. What this task adds

003b added executable behavior. 003c checks that the current implementation really
matches the accepted contract and that its demonstrations can be reproduced from
the published commands. It does not need another implementation or copy of the
tests when the existing ones cover the criteria.

The deliverables are the current-source evidence review, observed demonstrations,
this teaching companion and an accurate handoff. The generator proposal now has
its own [ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md),
linked from 003a, the component README and the backlog. This separates a reusable
future design's lifetime from the filtering sprint that first discussed it.

Read the [003b walkthrough](003b_walkthrough.md) for the detailed Rust syntax and
implementation tour. Read the [003a contract](003a_contract_and_fixture.md) for
what the program is required to mean. The three lessons serve different readers:
contract, implementation, and evidence for the reviewed result.

## 2. Trace the meaning through the code

Start at [query_filtered_points](../../../rust/spatial-core/src/query.rs:59).
Its inputs are a shared Arrow schema, owned batches, a small bounds value, and a
`u8` class. `SchemaRef` uses shared ownership through `Arc`; moving a
`Vec<RecordBatch>` into the call transfers ownership of the batch collection.
`Bounds3D` holds fixed arrays indexed XYZ. Its public fields are convenient, but
the function must validate them on every call.

The review followed this order:

1. Check all minimum/maximum endpoints are finite and ordered. Equality is valid.
2. Check the four declared fields' count, order, names, types and nullability,
   even if there are no rows. Metadata is outside this structural contract.
3. Give the declared schema and one partition of batches to MemTable, preserving
   schema information for emptiness and propagating compatibility failures.
4. Register the table and plan the fixed seven-condition SQL predicate.
5. Bind xmin/xmax, ymin/ymax, zmin/zmax as Float64 scalars, then UInt8 class.
6. Let DataFusion evaluate the predicate/aggregate and collect native Arrow results.

The actual binding uses `Some(value)`, meaning a present scalar rather than null.
No caller text becomes an identifier, operator or SQL fragment. The primary
installed [DataFusion binding implementation](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-56.0.0/src/dataframe/mod.rs:2640)
explains the positional parameter mechanism reused here; the executed tests
establish this project's integration beyond source-level feasibility.

The chaining syntax matters:

```rust
// Actual final steps in the helper; earlier planning/binding omitted here.
.collect()
.await
```

The async helper returns a future and relies on the caller's runtime; `.await`
waits for collection rather than creating another runtime. Earlier `?` operators
propagate failures. This separates computation from the example's responsibility
to create a runtime and format visible output. It also keeps an invalid request
from masquerading as a successful empty query.

## 3. Check membership before trusting an aggregate

For the unfiltered demonstration, the four Z values are 0, 0, 2 and 6. The sum is
8, giving count 4 and mean 2. The duplicate zero point counts twice.

The filtered demonstration has 18 records. For class 2 in the closed cube `[0,2]`,
the independently chosen groups contribute:

| Included group | Count | Z sum |
|---|---:|---:|
| Duplicate centre | 2 | 2 |
| Six faces | 6 | 6 |
| One edge | 1 | 1 |
| Two corners | 2 | 2 |
| Total | 11 | 11 |

The mean is 11/11=1. Six outside records and one inside record of class 3 do not
contribute. Both exact README demonstration commands produced those expected
answers in 003c, not just in an earlier handoff.

Why also test each record separately? Two membership mistakes can cancel in a
count or leave the same average. The existing per-row test supplies an explicit
true/false expectation for all 18 rows. A symmetric cube still cannot establish
axis order by itself, so the asymmetric two-row case independently expects just
`(3,12,22)` to match its unequal axis ranges, with count 1 and mean 22.

Exact comparisons are justified for these selected means, which are representable
binary values. The tests do not promise bit-exact arbitrary averages, numerical
stability at scale or realistic LiDAR distributions.

## 4. Error, empty and metadata cases have different meanings

A valid empty selection returns one aggregate row: count 0 and null mean. There
is no average of zero observations. No batches, a zero-row batch, a spatial miss
and a class miss all test this result without losing the declared schema.

A reversed bound, NaN, infinity or incompatible declared field is an invalid
request. Those tests expect a Plan error even with no batches. A mismatched batch
also remains an explicit error; the helper must not silently skip it.

The shared assertion checks exact output field names, types, nullability, total
row count and values/null state. It deliberately does not require empty metadata.
003b's first runtime review showed DataFusion carrying input schema metadata into
its output; the earlier whole-schema equality assertion was narrower than the
contract. The current structure-only assertion preserves the promised checks
while allowing that engine behavior. 003c inspected this actual assertion and
reran its annotated-schema case successfully.

Names/types/nullability checks are not an external-data sanitizer. The current
caller contract still requires finite, non-null coordinates and synthetic
Cartesian metre meaning. Other CRS/unit/null semantics need their own assignment.

## 5. Interpret successful checks at their actual scope

The 15 tests include the six original library tests and nine filtered tests. They
cover the accepted boundaries and errors; this is not a coverage percentage.
Clippy checks the selected library/examples; rustfmt checks formatting. Neither
substitutes for domain tests or proves that every possible input is safe.

All Cargo invocations were locked and offline with two jobs, reusing the existing
cache and target. The exact test/example commands can write build artifacts even
when no source is edited. These were cached invocations, not fresh builds; Cargo
replayed the known nonfatal unwind-table linker warning. Successful commands do
not measure exception-handling performance or establish another platform works.
The task did not force a rebuild just to observe linking again.

A small aggregate output does not bound input memory or execution work. The
current query holds supplied batches in memory. No spatial index, reader pruning,
external-input validator, process-wide memory ceiling or timing benchmark was
introduced. Disk snapshots stayed inside the retained envelope; their values do
not establish continuous budget enforcement.

For a safe source inspection without building, use:

```sh
rg -n 'pub async fn|async fn filtered_|fn assert_result' rust/spatial-core/src/query.rs
```

Then trace one face inclusion, one outside rejection, one invalid request and one
empty result from contract to code to test. The existing sources and the
retrospective are references, not a memorization exercise.

## 6. Keep the future generator design separate and findable

[ADR 0002](../../decisions/0002-seeded-point-cloud-fixture-generator.md) now owns
the proposed named RNG, exact seed encoding, four-word row mapping, fixed schema,
batch-independent sequence and version identity. The original 003a heading links
to it, preserving existing links without maintaining two design bodies.
The [backlog](../backlog.md) tracks the implementation follow-up.

A seed alone is insufficient when the algorithm or word-to-coordinate mapping can
change. The proposed generator version fixes those choices and requires independent
golden-prefix evidence. Generating all input afresh would remove a need for saved
dataset files, but would not remove the need for deliberately chosen correctness
fixtures. Random samples cannot guarantee every important face or rare case.

The record is Proposed and unimplemented. After final Sprint 003 acceptance,
the next bounded assignment can settle the generator API, dependency declarations,
golden-vector basis and resource limits before implementation. No new sprint
number, crate, placeholder module or reader work was started here.

Final acceptance now belongs to the human reviewing the current results and known
limits. No successful check or generated explanation certifies that review, and
neither task acceptance nor this handoff authorizes commits or integration.
