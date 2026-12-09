# Lesson 003a walkthrough — Contracts before filtering

Created: 2026-12-09T14:28:15Z
Last updated: 2026-12-09T14:28:15Z

This companion explains the delegated assessment in
[003a](003a_contract_and_fixture.md). The human requested agent execution, then
explicitly chose **design only** for a reusable seeded generator. The outcome is
a concrete implementation contract and generator proposal for review. No new
Rust behavior exists yet. Human understanding and acceptance remain pending.

Source/verification vintage: 2026-12-09, clean baseline
`e2956638909c040bb84bcf322235e246ce2276e0` on `feature/003-exact-filtering`, plus
uncommitted 003a documentation changes. Exact commands, preflight sizes and results
live in the [retrospective](003a_contract_and_fixture.md#lesson-003a-retrospective-phase-3--review).

## 1. Where the current query begins and ends

Read [query.rs](../../../rust/spatial-core/src/query.rs) first. Its public helper
accepts a schema and batches, wraps them in one MemTable partition, registers
`points`, asks DataFusion to plan a fixed SQL aggregate, then collects the result.
[first_query.rs](../../../rust/spatial-core/examples/first_query.rs) supplies the
runtime and prints the answer. [lib.rs](../../../rust/spatial-core/src/lib.rs)
exports the query module. None of those files changed in this assessment.

Arrow represents data by columns: each X value is in one Float64 array, each Y
value in another, and so on. A RecordBatch groups arrays of equal length with a
schema describing their names, types and nullability. A `SchemaRef` is an
`Arc<Schema>`: callers can share ownership of one schema without copying its
contents each time. In the existing helper, `Arc::new(table)` similarly shares
the table with DataFusion.

`Vec<RecordBatch>` owns a growable collection of batches. Passing it by value
transfers ownership to the function. This differs from a borrowed slice, which
would merely permit temporary access. The function returns
`Result<Vec<RecordBatch>>`: either owned result batches or a DataFusion error.
Each `?` propagates an error to the caller rather than pretending it was an empty
answer.

`async fn` returns work represented by a future. The caller's Tokio runtime polls
it; `.await` allows asynchronous planning/collection to complete. This does not
require the library to start another runtime, nor imply every operation executes
in parallel. The existing helper requests one target partition; examples/tests
use two runtime workers.

## 2. Turn “inside a box” into a precise request

The proposed flow for 003b is:

```text
schema + batches + Bounds3D + classification
  -> validate request and declared fields
  -> construct/register MemTable
  -> plan fixed SQL and bind seven typed values
  -> collect count/mean batches, or propagate error
```

The [assessed interface](003a_contract_and_fixture.md#sketches) uses `[f64; 3]`
for each minimum/maximum. The `3` is part of the type, so each array always has
three elements, indexed XYZ. Public fields make construction simple, but cannot
prove that minimum <= maximum or reject NaN. Consequently **every query call**
must validate endpoints before table setup. A struct literal cannot bypass that
check. This is smaller than introducing a constructor and accessors solely to
establish the same invariant.

Inclusive bounds mean a point exactly on any face belongs to the box. Equal
minimum and maximum values describe a valid plane, line or single point. In
contrast, reversed endpoints and nonfinite values are invalid requests. NaN
requires an explicit finiteness check: ordinary comparisons alone do not supply
the desired validation semantics.

Classification is `u8`, an unsigned integer from 0 through 255. It is a synthetic
code, with equality semantics. No LAS classification meaning is assumed.

The new helper will require exactly four non-nullable fields, in order:
Float64 X/Y/Z and UInt8 classification. Even an empty table has a schema and can
therefore be rejected for incompatible structure. Compare those structural
properties, without requiring arbitrary metadata to equal a template.
MemTable still checks supplied batch compatibility. Neither check establishes
that every point value is finite or that arbitrary external data is trustworthy;
those remain caller preconditions in this bounded task.

## 3. Why typed binding is the chosen integration

The SQL structure is fixed in 003a. `$1` through `$6` are axis endpoints;
`$7` is classification. Values are supplied separately:

```rust
// Conceptual excerpt for 003b, not implemented:
vec![
    ScalarValue::Float64(Some(bounds.min[0])),
    // ... xmax, ymin, ymax, zmin, zmax ...
    ScalarValue::UInt8(Some(classification)),
]
```

`Some(value)` is the populated case of Rust's `Option`; the corresponding `None`
would represent a null scalar. The request has no null endpoints/classification,
so all seven bound values use `Some`.

Primary evidence is the installed, version-specific source:

- [DataFrame::with_param_values](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-56.0.0/src/dataframe/mod.rs:2640)
  accepts parameter values, builds a new logical plan and returns a fallible
  DataFrame. Its example maps Vec index zero to `$1`.
- [Expr::infer_placeholder_types](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-expr-56.0.0/src/expr.rs:2235)
  infers a binary comparison placeholder's type using its opposing expression.
- [LogicalPlan::replace_params_with_values](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-expr-56.0.0/src/logical_plan/plan.rs:1844)
  substitutes supplied typed literal values.
- [ScalarValue](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/datafusion-common-56.0.0/src/scalar/mod.rs:402)
  supplies Float64 and UInt8 variants.

This supports the approach without adding a parser, query builder or manual
aggregate. It does **not** demonstrate that the complete seven-parameter query
has run. 003b must establish that with the real engine and accepted tests.
Typed expressions remain a fallback only if actual compatibility evidence
requires revisiting the decision.

## 4. Work the expected answer without the engine

The complete row table lives in [003a](003a_contract_and_fixture.md#independent-fixture-proposal).
For the closed cube `[0,2]` and class 2:

| Selected group | Count | Z sum |
|---|---:|---:|
| Duplicate centre | 2 | 2 |
| X faces | 2 | 2 |
| Y faces | 2 | 2 |
| Z faces | 2 | 2 |
| Edge | 1 | 1 |
| Corners | 2 | 2 |
| Total | 11 | 11 |

Thus count=11 and mean=11/11=1. The other class and six outside points account
for the remaining seven of the 18 rows. A box collapsed to `(1,1,1)` still
includes two occurrences: duplicates are records, not a set to deduplicate.
Class 3 selects its one inside row with Z=2; class 255 selects none.

An aggregate alone can conceal mistakes: omitting one Z=1 point and adding a
wrong Z=1 point could leave the mean unchanged. Test individual faces and outside
cases too. A symmetric cube can also hide swapped axes, so the asymmetric fixture
uses X `[3,3]`, Y `[12,14]`, Z `[21,23]`. Only `(3,12,22)` matches; expected
count=1, mean=22.

Zero matches produce **one aggregate row** with count zero and a null mean.
There is no mean of an empty collection. Invalid input instead produces an error;
these outcomes must stay distinguishable. All selected arithmetic here is exactly
representable; this does not justify exact comparisons for arbitrary floating-point
averages later.

## 5. Reproducible data without retained dataset files

A fixture describes test input; it need not be a stored file. The boundary rows
can be rebuilt from source literals on every run. A seeded generator complements
those rows with varied, repeatable inputs. It cannot guarantee every important
boundary merely by generating more points.

The [generator design](003a_contract_and_fixture.md#seeded-generator-design-future-implementation)
places reusable Rust tooling inside the existing package. Rust is a good initial
fit because it can produce the exact Arrow types already consumed by the query.
There is no measured Rust-versus-Python speed result behind that choice.

A seed alone is insufficient for long-term repeatability. The algorithm, seed
encoding, order of random draws and mapping from words to fields also determine
the output. Version 1 proposes `ChaCha8Rng`, explicit little-endian seed bytes,
four u32 draws per point, and a fixed quarter-metre coordinate grid.
The installed [rand_chacha primary documentation](/Users/sra/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_chacha-0.9.0/src/lib.rs:20)
describes deterministic, portable generators. The future implementation still
needs reviewed golden vectors to freeze this project's mapping.

For example, a coordinate word whose upper 13 bits represent 4097 maps to
`4097 / 4 - 1024 = 0.25` metres. The integer and powers-of-two operations keep
these values exactly representable as Float64. Keeping one RNG state across batch
requests makes a sequence split 3+7 have the same ten rows as a single batch of
10. Resetting the seed for each batch would incorrectly repeat prefixes.

Generating N rows takes work proportional to N. Producing one batch of B rows
at a time needs memory proportional to B, but saving all batches in a Vec still
needs memory proportional to N. A generator cannot make the existing in-memory
MemTable query a streaming reader. No file format, LiDAR physics, geographic CRS,
spatial distribution realism or performance claim is included.

Although the named RNG is cached transitively, Rust code would need direct
package declarations to import it. That future dependency/scope change is recorded
rather than made during this design-only task.

## 6. Review boundary

Read the assessed contract, independent rows and resource envelope together. The
preflight found adequate free disk and existing artifacts; it did not compile,
download, measure runtime cost or enforce a process memory ceiling. All Cargo
commands remain future execution commands, bounded to explicit library/examples.
The original API/example and historical learning binaries remain untouched.

003a is ready for human review, not human-accepted. Review may revise the contract
or generator proposal. 003b requires explicit 003a acceptance and its own delegation;
generator implementation likewise requires an assignment. No commit or integration
was performed.
