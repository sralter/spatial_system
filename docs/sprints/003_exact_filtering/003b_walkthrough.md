# Lesson 003b walkthrough — Inclusive filtering through DataFusion

Created: 2026-12-09T16:57:55Z
Last updated: 2026-12-14T21:11:45Z

Navigation update — 2026-12-14: [005c](../005_local_source_sql/005c_walkthrough.md)
shares filtered-query internals and moves query unit tests to
[src/query/tests.rs](../../../rust/spatial-core/src/query/tests.rs).
The implementation/execution narrative below retains its original lesson context.

The human reviewed the task and delegated implementation on 2026-12-09. This
companion explains the added code; the [003b retrospective](003b_filtered_query.md#lesson-003b-retrospective-phase-3--review)
is the authoritative command/result record. Human review and acceptance remain
separate from implementation and successful checks.

Source context: baseline `86bdcf3b894c5404f38816e1b7de8292baa4aabf` on
`feature/003-exact-filtering`, plus uncommitted 003b changes. Source inspection and
verification vintage: 2026-12-09. The initial test build was blocked at linking by
an unaccepted Xcode license, which the human resolved. The final suite passes
15 tests; both examples, scoped Clippy and formatting pass. The known nonfatal
macOS unwind-table warning remains; details are in the retrospective.

## 1. The behavior added

Before this change, [query_points](../../../rust/spatial-core/src/query.rs)
aggregated every supplied point. That helper remains intact. The new
`query_filtered_points` performs the same count/mean aggregation after restricting
rows to an inclusive XYZ box and one requested classification.

For example, the closed cube `[0,2]` and class 2 include a class-2 point at
`(0,1,1)`, because the minimum X face belongs to the box. They exclude the point
`(-0.25,1,1)` and exclude an inside point with class 3. Duplicate input occurrences
remain separate records and contribute separately to COUNT and AVG.

| File | Responsibility |
|---|---|
| [src/query.rs](../../../rust/spatial-core/src/query.rs) | Public bounds type and query helper, input validation, fixed bound SQL, original/new library tests. |
| [examples/filtered_query.rs](../../../rust/spatial-core/examples/filtered_query.rs) | Build trusted synthetic Arrow input, own Tokio runtime, call helper, print count/mean or propagate errors. |
| [examples/first_query.rs](../../../rust/spatial-core/examples/first_query.rs) | Unchanged unfiltered demonstration. |
| [Component README](../../../rust/spatial-core/README.md) | Usage contracts, expected outputs, scoped verification commands and limitations. |

No new package, runtime library, dependency, query framework or dataset file is
needed. The seeded generator remains the separate design recorded in
[003a](003a_contract_and_fixture.md#seeded-generator-design--future-implementation).

## 2. Represent the request and validate it at entry

Actual request type:

```rust
#[derive(Debug, Clone, Copy)]
pub struct Bounds3D {
    pub min: [f64; 3],
    pub max: [f64; 3],
}
```

`pub` makes the type and fields available outside this module. `[f64; 3]` is an
array with exactly three 64-bit floating-point elements; its indices represent
X, Y and Z. `Debug` allows formatted debugging, `Clone` explicit duplication, and
`Copy` makes this small value copyable when passed by value. These derive
implementations do not validate anything.

At the beginning of every query, a loop visits each axis. The condition is:

```rust
if !bounds.min[axis].is_finite()
    || !bounds.max[axis].is_finite()
    || bounds.min[axis] > bounds.max[axis]
```

`!` negates a boolean; `||` means OR. Any nonfinite endpoint or reversed range
returns `DataFusionError::Plan`. Equality passes. Public fields therefore do not
provide a validation bypass: whatever construction method callers use, the query
checks the resulting values. Error text identifies the axis without printing
point records or bounds.

Next, the function requires exactly four declared fields and compares each field
against its expected name, data type and non-nullability. A length mismatch fails
before the paired-field loop can overlook an extra/missing column. `zip` pairs
actual fields with expected fields, while `any` reports whether any pair violates
the contract. Schema/field metadata is deliberately excluded from this comparison.

These operations inspect six endpoints and four fields. They are constant-size
request validation, not a pass over every row. Actual finite, non-null coordinates
remain a trusted caller precondition. Arrow schema validation alone cannot prove
all domain requirements for arbitrary external data.

## 3. Ownership and the input-to-result path

The actual helper signature is:

```rust
pub async fn query_filtered_points(
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
    bounds: Bounds3D,
    classification: u8,
) -> Result<Vec<RecordBatch>>
```

`SchemaRef` shares ownership of a schema using `Arc`; `Vec<RecordBatch>` transfers
ownership of the batch collection into the call. There is no input row copy just
to apply the predicate in Rust. `u8` expresses a class code in 0..=255 directly,
without parsing strings or narrowing a larger integer at this boundary.

After validation:

1. `MemTable::try_new(schema, vec![batches])?` supplies one partition containing
   the batches. Even no batches retains a declared schema and valid partition.
   MemTable checks compatibility and returns any error.
2. A SessionContext requests one target partition and registers the table as
   `points` using shared ownership.
3. DataFusion plans the fixed SQL, receives typed parameter values, evaluates
   the predicate/aggregate and collects native Arrow results.

`?` propagates errors without replacing them with empty success. `.await` waits
for the async planning/collection work inside a caller-owned Tokio runtime.
The library neither starts a runtime nor prints results. The example supplies
`#[tokio::main(flavor = "multi_thread", worker_threads = 2)]` at its entry point.
An async signature does not itself promise parallel row processing.

There is deliberately no extracted generic query runner: the original helper
keeps its existing narrower contract, while the new helper has its own explicit
validation and fixed statement.

## 4. Bind values while keeping SQL structure fixed

The actual statement is:

```sql
SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points
WHERE x >= $1 AND x <= $2
  AND y >= $3 AND y <= $4
  AND z >= $5 AND z <= $6
  AND classification = $7;
```

Every comparison is joined by AND; a point must satisfy all seven. `>=`/`<=`
include the faces with no epsilon enlargement. The code calls
`with_param_values` with a Vec ordered xmin, xmax, ymin, ymax, zmin, zmax, class.
The first six elements are `ScalarValue::Float64(Some(...))`; the final one is
`ScalarValue::UInt8(Some(classification))`. `Some` means a present value rather
than a null scalar. Callers cannot supply SQL identifiers/operators or arbitrary
SQL text through this helper.

Primary, installed source for this integration:

- [DataFrame::with_param_values](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-56.0.0/src/dataframe/mod.rs:2640):
  positional Vec binding and fallible plan replacement.
- [Placeholder type inference](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-expr-56.0.0/src/expr.rs:2235):
  comparison operands participate in placeholder inference.
- [Typed literal replacement](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-expr-56.0.0/src/logical_plan/plan.rs:1844):
  supplied scalar values replace placeholders in the plan.

Those links document machinery reused from DataFusion 56.0.0; runtime evidence
for this project's complete query belongs in the retrospective.

## 5. Independent correctness evidence

The hand-authored [003a fixture](003a_contract_and_fixture.md#independent-fixture-proposal)
contains 18 records. The duplicate centre contributes count 2 and Z sum 2. The
six faces contribute count 6 and Z sum 6. One edge contributes 1/1, and two
corners contribute 2/2. Thus 11 selected rows have Z sum 11 and mean 1. The seven
excluded records are six outside points and one wrong class.

The tests use that derivation rather than computing expectations through the SQL
helper or a second copy of its filtering algorithm. `filtered_individual_faces_edges_corners_and_outside`
queries each row separately against an explicit list of expected membership.
This catches omissions/additions that a combined mean might hide.

The asymmetric case uses two points `(3,12,22)` and `(4,13,24)` with X `[3,3]`,
Y `[12,14]`, Z `[21,23]`. Only the first point matches, giving count 1 and mean 22.
Its distinct axes catch binding mistakes a symmetric cube can conceal.

Other checks establish:

- One batch and a 3+15 split produce the same 11/1 answer, retaining duplicates.
- A point-sized box at `(1,1,1)` selects the duplicate occurrences: 2/1.
- Class 3 selects one inside row: 1/2. Both 0 and 255 can match trusted synthetic
  inputs; they are not rejected as reserved codes.
- No batches, a typed zero-row batch, no spatial matches and no class matches
  all produce one aggregate row with count 0 and null mean.
- Invalid endpoints are exercised on all axes and both minimum/maximum positions;
  incompatible declared field variants are rejected even with no batches.
- Nonempty annotated schemas are accepted, while incompatible batch structure
  remains an error.

A runtime test exposed that DataFusion propagates input schema metadata. The
original whole-schema equality assertion was corrected to compare the promised
field structure, leaving metadata unconstrained. The production query did not
need a change.

The shared result assertion checks one row across returned batches, exact field
names/types/nullability, count and mean/null state. These selected means are
exactly representable; this is not a general floating-point exactness guarantee.

The example constructs Arrow columns directly from the same documented synthetic
rows. A test-only builder stays private inside `#[cfg(test)]`; no public fixture
framework is introduced just to share a few example literals. Keeping the
18-row table small allows its correspondence with 003a to be reviewed directly.

## 6. Resource behavior, limits and next step

The helper owns an in-memory table, and `collect` materializes result batches.
Only the aggregate result is small; it does not imply that input storage or
processing cost is bounded by one result row. The code supplies no spatial index,
file pruning, reader or independent process memory enforcement. No performance
benchmark was part of this task.

All Cargo commands use the accepted cache/target, locked offline dependencies and
two build jobs. The exact commands live in the component README and retrospective;
executing them may write build artifacts. `first_query` should print
`point_count=4 mean_z=2`; `filtered_query` should print `point_count=11 mean_z=1`.
Formatting and Clippy can pass while a platform linker still prevents execution,
which is why the Xcode license failure is recorded separately.

The next checkpoint is human review of 003b and its actual verification results.
003c is the subsequent verification/explanation closeout, after explicit 003b
acceptance and assignment. The seeded generator can then be a separate bounded
implementation task before introducing external file readers. Its versioned
algorithm, seed encoding and batch-independent row sequence are already designed;
that design is not a hidden implementation dependency of this change.
