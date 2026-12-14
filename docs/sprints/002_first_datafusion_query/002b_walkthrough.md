# Lesson 002b walkthrough — From four points to a SQL answer

Created: 2026-12-03T19:05:20Z
Last updated: 2026-12-14T21:11:45Z

Navigation update — 2026-12-14: [005c](../005_local_source_sql/005c_walkthrough.md)
shares filtered-query internals and moves query unit tests to
[src/query/tests.rs](../../../rust/spatial-core/src/query/tests.rs).
The implementation/execution narrative below retains its original lesson context.

**Companion to:** [002b assignment and retrospective](002b_first_query.md).
**Audience:** A programmer learning Rust and building their first query integration.
**Status:** Teaching material for the 002b implementation snapshot. The human later
directed progression to 002c, then accepted Sprint 002 on 2026-12-03. This is
project documentation, not coursework.
**Branch:** `feature/002-first-query` → `main`; implementation is uncommitted above
context revision `5927302`. Source fingerprint and original execution evidence are
in the task retrospective. Code was inspected again on 2026-12-03; this walkthrough
does not represent a new build, benchmark, or execution of Sprint 002c.

## 1. Begin with the problem, not the syntax

We want a Rust program that treats points as a table and asks SQL questions about
them. Our first question is deliberately small:

```sql
SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points;
```

Before 002b, our library contained only Cargo's `add` scaffold. After 002b, our code
can expose generated points to DataFusion and obtain an actual aggregate result.
We have built the first integration around a SQL engine. We have not written a
SQL parser, optimizer, point-cloud decoder, or spatial index.

The result is useful because it joins three responsibilities we will need later:

1. Represent point attributes with explicit types and meaning.
2. Make those attributes available to a query engine.
3. Execute a query and distinguish its answer from an execution failure.

The input is hand-authored, synthetic, finite XYZ coordinates in metres. The frame
is Cartesian and deliberately has no geographic CRS. X and Y are carried through
the input contract even though this first query aggregates only Z. Nothing here
interprets Z as height above ground or transforms coordinates.

## 2. Read these files in this order

| File | What to look for |
|---|---|
| [examples/first_query.rs](../../../rust/spatial-core/examples/first_query.rs) | The executable story: prepare data, call the library, display the answer. |
| [src/query.rs](../../../rust/spatial-core/src/query.rs) | The integration boundary, followed by four focused tests. |
| [src/lib.rs](../../../rust/spatial-core/src/lib.rs) | `pub mod query;` makes that module accessible to the example. |
| [Cargo.toml](../../../rust/spatial-core/Cargo.toml) | Direct dependencies, selected features, and low-disk build profiles. |
| [Cargo.lock](../../../rust/spatial-core/Cargo.lock) | The actual resolved dependency graph, not an implementation you need to memorize. |
| [Component README](../../../rust/spatial-core/README.md) | The working contract and commands to return to later. |

The package name is `spatial-core`; Rust code imports its library as `spatial_core`.
The example is a separate Cargo target that uses our library. Inline tests in
`query.rs` belong to the library test target. Historical learning binaries elsewhere
in this package were preserved and are outside our selected verification targets.

Here is the path we created:

```text
four synthetic rows
    ↓ construct three typed columns
Arrow RecordBatch + schema
    ↓ query_points(schema, batches)
MemTable registered as "points" in a fresh SessionContext
    ↓ fixed SQL → DataFrame → collect().await
Arrow result batch(es): one row containing count and nullable mean
    ↓ example reads the two columns
point_count=4 mean_z=2
```

## 3. Understand the answer before executing anything

These are the example's complete input rows:

| Row | X | Y | Z |
|---|---:|---:|---:|
| 1 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 |
| 3 | 1 | 1 | 2 |
| 4 | 2 | 2 | 6 |

The first two rows are duplicates. SQL's `COUNT(*)` counts rows, so both count.
There is no `DISTINCT` in the query.

```text
count = 4
sum of Z = 0 + 0 + 2 + 6 = 8
mean Z = 8 / 4 = 2 metres
```

That calculation is our independent expectation. We do not ask the implementation
for an answer and then declare that same answer correct.

For zero input rows, the expected global aggregate still has one output row:
count `0`, mean `NULL`. There is no observation from which to compute a mean.
`NULL` is different from the legitimate numerical mean `0`. The executed empty
test checks this distinction, including the Arrow null flag.

## 4. A schema is a contract about columns

Actual excerpt from the example:

```rust
let schema = Arc::new(Schema::new(vec![
    Field::new("x", DataType::Float64, false),
    Field::new("y", DataType::Float64, false),
    Field::new("z", DataType::Float64, false),
]));
```

Read it from the inside outward:

- Each `Field::new` supplies a name, an Arrow data type, and a nullable flag.
  `false` means that field is declared non-nullable.
- `vec![...]` constructs a vector containing the three field definitions.
- `Schema::new` groups those fields into a table/batch description.
- `Arc::new` puts the schema behind a shared owning pointer.
- `let schema = ...;` binds that resulting value to the name `schema`.

`::` selects an item in a module/type namespace: `Schema::new` is an associated
function. A dot invokes a method on a value: `batch.schema()` asks a particular
batch for its schema. `vec!` is a macro, distinguished here by `!`.

The schema describes types and column order. Our documentation supplies the
coordinate meaning: synthetic Cartesian coordinates measured in metres. The words
`Float64` alone do not encode metres or establish a CRS. Neither this schema nor
the helper is a general finite-value or arbitrary-input validator.

## 5. Arrow changes the representation from rows to columns

The example constructs the batch like this:

```rust
let batch = RecordBatch::try_new(
    Arc::clone(&schema),
    vec![
        Arc::new(Float64Array::from(vec![0.0, 0.0, 1.0, 2.0])),
        Arc::new(Float64Array::from(vec![0.0, 0.0, 1.0, 2.0])),
        Arc::new(Float64Array::from(vec![0.0, 0.0, 2.0, 6.0])),
    ],
)?;
```

The three inner vectors are X, Y, and Z columns, respectively. Position 2 in each
column describes the third point. The outer vector contains columns, not points.

Arrow organizes arrays by column and separates type/schema information from value
buffers. Columnar storage makes scanning a particular attribute natural: an AVG
over Z can operate on Z values without a row-object interface. That is a reason
for this representation, not a benchmark claim about our four-point program.
[Arrow's columnar format](https://arrow.apache.org/docs/format/Columnar.html)

`Float64Array` is an Arrow array, not Rust's fixed-size `[f64; N]` array. A
`RecordBatch` combines a schema with equally sized typed columns. `try_new` can
fail if the supplied pieces do not satisfy its structural requirements. Our code
propagates that failure with `?`; it does not manufacture a default batch.

The batch also illustrates heterogeneous storage: input columns all happen to be
Float64, but the output combines an Int64 count and a Float64 mean. Arrow's common
array interface permits both in one vector of column references.

## 6. Ownership: what moves, what is shared, and what is borrowed?

The call from the example is:

```rust
let results = query_points(schema, vec![batch]).await?;
```

Our function accepts owned values. The caller moves its `schema` handle and vector
of batches into the operation; it cannot continue using those moved bindings
afterward. Returning `results` gives the caller ownership of the result vector.
Rust checks these moves and borrows when compiling. Moving a handle is not the
same as copying every number in the Arrow buffers.
[Rust ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

Earlier we used `Arc::clone(&schema)`. `&schema` borrows the existing handle so the
clone operation can inspect it without taking it away. Cloning an `Arc` creates
another owning handle to the same allocation, incrementing its atomic reference
count; it does not deep-copy the schema. The allocation is released when its last
owning handle is dropped. `Arc` makes ownership sharing thread-safe; it does not
make arbitrary interior mutation safe.
[Arc documentation](https://doc.rust-lang.org/std/sync/struct.Arc.html)

This is why we can retain a schema handle for the later query while putting a
shared schema into the batch. `SchemaRef` in the helper signature is Arrow's alias
for a shared schema reference. We did not invent a second schema wrapper.

Notice the distinction between sharing and mutation. We share immutable schema
information. There is no application-level lock, mutable global state, or custom
lifetime annotation needed for this small boundary.

## 7. The function signature tells you the boundary

Actual signature:

```rust
pub async fn query_points(
    schema: SchemaRef,
    batches: Vec<RecordBatch>,
) -> Result<Vec<RecordBatch>> {
    // Body explained below.
}
```

The comment above is an omission marker; the complete body is in `src/query.rs`.

| Piece | Meaning in this implementation |
|---|---|
| `pub` | The function is public through the public `query` module. |
| `async fn` | Calling it produces a future whose eventual output has the indicated result type. |
| `schema: SchemaRef` | The caller supplies the schema even if there are no data batches. |
| `Vec<RecordBatch>` | Zero or more input batches; no mandatory `Point3D` conversion. |
| `Result<Vec<RecordBatch>>` | On success, native result batches; on failure, a DataFusion error. |

`Result` here is imported from `datafusion::error`, rather than defining a new
error enum. Conceptually its success case is `Ok(batches)` and its failure case is
`Err(error)`. It is not a result table that sometimes contains an error row.

The signature accepts no SQL string. A caller can supply the trusted batches for
our declared contract, but cannot turn this helper into an arbitrary-SQL endpoint.
Supporting external files or untrusted query submission would require separately
designed interfaces and safeguards.

## 8. MemTable: turn batches into something SQL can name

Actual excerpt:

```rust
let table = MemTable::try_new(schema, vec![batches])?;
```

There are two levels of vector here. MemTable expects partitions, each containing
a sequence of batches:

```text
outer vector = partitions
    partition 0 = our input batch vector
        batch 0
        batch 1
        ...
```

Thus `vec![batches]` means one partition containing all our supplied batches. A
partition is a unit of query input organization; a batch is a block of columnar
rows. Neither is a point-cloud file in this implementation.

If `batches` is empty, this still creates one valid partition, containing no
batches. The separate schema still describes the empty table. Passing no
partitions is a construction error. The installed/tagged MemTable implementation
also checks that batch schemas fit the declared table schema.
[DataFusion 56 MemTable source](https://raw.githubusercontent.com/apache/datafusion/56.0.0/datafusion/catalog/src/memory/table.rs)

This is a useful general computer-science distinction: **an empty value of a
well-defined type is different from an invalidly constructed object**. An empty
table can answer a query. Failed setup cannot truthfully return an empty answer.

## 9. A session provides names, configuration, and engine state

Actual excerpt:

```rust
let context = SessionContext::new_with_config(
    SessionConfig::new().with_target_partitions(1)
);
context.register_table("points", Arc::new(table))?;
```

This is the same call as the source, line-wrapped for explanation. The session is
our entry point to DataFusion. Registration associates the SQL name `points` with
the in-memory table. Without that association, the query would not know which
table the name refers to. We make a fresh session for each helper call so this
prototype has no implicit session state shared between calls.

We request one target execution partition because our data is tiny. That setting
does not define an operating-system thread count, a memory limit, or a hard
sandbox. The Tokio runtime's two workers are a separate setting in the example
and tests. Input partitions, planned execution partitions, batches, and worker
threads are related execution concepts, but they are not interchangeable nouns.

## 10. SQL planning and execution are separate stages

Actual final expression in the helper:

```rust
context
    .sql("SELECT COUNT(*) AS point_count, AVG(z) AS mean_z FROM points;")
    .await?
    .collect()
    .await
```

For this SELECT, `sql(...).await?` produces a DataFrame describing the query.
`collect().await` drives execution and gathers the output batches into a vector.
DataFusion handles the SQL interpretation, planning, optimization, and aggregate
operators behind this API. We wrote the composition of those operations.
[SessionContext's SQL example](https://docs.rs/datafusion/56.0.0/datafusion/execution/context/struct.SessionContext.html)

This illustrates declarative programming: SQL specifies the answer we want, while
the engine chooses how to obtain it. Our code is procedural at the boundary—make
the table, register it, request the query—but delegates query execution details.
The flow shown here is conceptual; we did not capture or assert a particular
physical operator tree in 002b.

There is no semicolon after the helper's final `.await`. In Rust that final
expression is the function's return value. It already has the required
`Result<Vec<RecordBatch>>` type, so we return it directly rather than unpacking and
repacking it into another `Ok` value.

Collecting results here is appropriate for one aggregate row. It does not establish
bounded memory for a future query returning millions of rows. Likewise, the helper
accepts batches already in memory; we have not implemented streaming file ingestion.

## 11. Async does not mean “make a new thread for every call”

The example starts with:

```rust
#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // See the source for the complete body.
}
```

The attribute macro creates the runtime entry machinery around our async main.
Tokio runs the async work; the library function itself does not create a hidden
runtime. Two workers configure the runtime's worker pool, not a guarantee that
every operation uses two threads or that the process can have no other threads.

A future describes work that can make progress as it is polled. `.await` allows
the async operation to wait for another future and potentially suspend/resume.
It does not by itself spawn a task or parallelize every computation. Our helper
uses async because the engine APIs are async, even though this first input is
already in memory.
[Rust async fundamentals](https://doc.rust-lang.org/book/ch17-01-futures-and-syntax.html)

The practical ownership boundary is helpful: an application decides runtime
configuration, while a library exposes an async operation it can run. Creating a
new runtime inside every helper would hide cost and make composition less clear.
We did not need to invent a scheduler to use the engine.

## 12. `?` preserves the difference between failure and emptiness

Consider:

```rust
let table = MemTable::try_new(schema, vec![batches])?;
```

On success, `?` gives us the table inside `Ok`. On failure, it returns early from
the containing function, propagating a compatible error. As a conceptual sketch,
this resembles a `match` with one success arm and one early-return error arm.
The operator can also perform the required error conversion through Rust's
conversion machinery; it is not an exception-catching block.
[Recoverable errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)

Why does that matter here? A valid empty table returns `count=0, mean=NULL`. A
schema mismatch returns `Err(...)`. Returning the empty-table answer for a mismatch
would conceal a defect and make downstream analytics unreliable.

The library keeps DataFusion's error type. The example uses
`Box<dyn std::error::Error>` so its small application entry point can propagate
different compatible error types, including batch-construction and engine errors.
This does not install a logging framework or turn errors into printed result rows.

Tests use `unwrap()` because a failure to construct their known-valid fixture or
execute an expected-success case should fail the test. Production helper errors
use `?`. Those two contexts have different purposes; a test's `unwrap()` is not a
recommendation to panic on fallible external input in library code.

## 13. Reading a heterogeneous result requires a type check

Actual excerpt from the example:

```rust
let count = result
    .column(0)
    .as_any()
    .downcast_ref::<Int64Array>()
    .ok_or("unexpected count type")?;
```

Arrow exposes each column through a common array interface. Rust calls this kind
of type-erased interface a trait object; a value such as `Arc<dyn Array>` can own
different concrete array implementations while exposing common behavior. This
allows a single column vector to contain integer and floating-point arrays.
[Trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)

The read path checks the concrete type before accessing integer values:

1. `column(0)` borrows the first output column; our tested SQL result contract
   establishes its position.
2. `as_any()` exposes runtime type identification.
3. `downcast_ref::<Int64Array>()` asks for a borrowed view of the same array as
   that concrete type. This is not a numerical cast or a copy of the column.
4. It returns `Some(reference)` on a type match, otherwise `None`.
5. `.ok_or(...)` converts the missing-reference case into an error; `?` propagates it.

This is checked downcasting. We do not use `unsafe` to reinterpret arbitrary
memory. [Any::downcast_ref](https://doc.rust-lang.org/std/any/trait.Any.html#method.downcast_ref)

For the mean, the example checks `mean.is_null(row)` before reading the numeric
value. Arrow nullness is separate from the floating-point payload: a null mean is
not encoded by choosing a special numerical value such as zero.

## 14. The tests encode the contract, not just compilation success

At the 002b checkpoint, four query tests ran through actual engine behavior, plus
the original scaffold test. 002c later adds a fifth query test for one typed empty
batch; its [walkthrough](002c_walkthrough.md) explains that addition. Their purpose is easiest to see as possible wrong implementations:

| Test | A plausible mistake it would catch |
|---|---|
| Duplicate-preserving aggregate | Deduplicating points or returning the wrong count/type/mean. |
| Empty table | Losing the schema, returning no aggregate row, or treating an undefined mean as zero. |
| Uneven batch split | Accidentally making aggregation depend on batch layout. |
| Wrong Z type against the declared schema | Hiding table-construction failure behind an apparently successful answer. |

The common assertion helper checks total output rows, field names/types/nullability,
count nullness and value, and mean nullness/value. It permits the native vector of
result batches while requiring exactly one aggregate row across them.

The uneven split deserves a hand calculation. Its first batch has Z `[0]`; the
second has `[0,2,6]`:

```text
batch means: 0 and 8/3
wrong unweighted mean of means: (0 + 8/3) / 2 = 4/3
correct combined mean: (0 + 8) / (1 + 3) = 2
```

DataFusion returns 2. The test does not prove how every internal aggregate operator
is implemented, but it verifies the behavior our boundary promises. This same
count/sum reasoning will matter later if results are combined across workers.

Our selected numbers and the final mean are exactly representable in binary
floating point, so these assertions use exact equality. That deliberately avoids
making a tolerance choice obscure the first lesson. Real point-cloud decoding and
arbitrary means will require separately justified numerical contracts.

### Read the fixture builder as a Rust exercise

Shape of the actual helper, with its closure body and final construction elided:

```rust
fn batch(rows: &[[f64; 3]]) -> RecordBatch {
    let columns = (0..3)
        .map(|axis| {
            // Build one Float64Array from row[axis]; see the complete source.
        })
        .collect();
    // The complete source constructs and returns the batch here.
}
```

This excerpt is an annotated shape, not standalone runnable code. `[f64; 3]` is a
fixed-size Rust array containing one XYZ row. `&[[f64; 3]]` is a borrowed slice of
such rows: the function can inspect any slice length without owning the rows.
The test constant has type `[[f64; 3]; 4]`: four rows, each with three coordinates.

`0..3` visits axis indices 0, 1, and 2. `.map(|axis| ...)` is a closure that
constructs a column for each axis. Inside it, `rows.iter().map(|row| row[axis])`
walks the borrowed rows and selects that coordinate. This is a small row-to-column
transpose, performed only to construct our test fixture.

The completed closure returns an `Arc<dyn Array>`, erasing which concrete Arrow
array implementation it owns so all column references have one vector element
type. The outer iterator's `.collect()` gathers those references into a Rust
vector, with the expected type inferred from `RecordBatch::try_new`.

This `.collect()` is an ordinary iterator method. The earlier
`DataFrame::collect().await` is an engine execution API. Their shared name does not
make them the same operation or give the iterator an async runtime.

`ROWS[..1]` selects the first row and `ROWS[1..]` the remaining three. Borrowing
those slices tests two batch layouts without duplicating the expected arithmetic.
The `#[cfg(test)]` module is included for test compilation; its fixture helpers
are not a second public library API. Each async test gets a Tokio test entry point.

### Think about the reduction algorithm

A scalar illustration of a mean is to keep a count and running sum while visiting
Z values, then divide once. That straightforward scan takes O(N) value visits and
O(1) accumulator state for N points. This is a teaching model, not copied
DataFusion code or an inspected physical-plan claim: the engine can use batched,
partial, optimized aggregation and floating-point summation choices.

The caller already owns O(N) input values in this prototype; a small accumulator
does not make the whole program constant-memory. The output is one aggregate row,
but that alone does not prove anything about a future file scan's memory use.

No tests here establish malformed-file handling, arbitrary SQL security, CRS
transformation, non-finite/null input support, large-data scaling, or performance.

## 15. Why is a tiny program accompanied by about 2.2 GiB of build output?

The four points are not consuming gigabytes. They are constants used to construct
tiny arrays. Most disk use is compiled dependency code, compiler metadata, and
linked executables. Cargo's `target/` is a build cache, not our point dataset.
Development and test artifacts live under `debug/`; that directory name persists
even though our profiles set `debug = 0`.
[Cargo build cache](https://doc.rust-lang.org/cargo/reference/build-cache.html)

Snapshot inspected on 2026-12-03; sizes below are filesystem-accounted MiB
(`1 MiB = 2^20 bytes`), rounded, and names can change after a rebuild:

| Large artifact under `rust/spatial-core/target/debug/` | MiB | Meaning |
|---|---:|---|
| `deps/spatial_core-1184afd60efbd0b8` | 303.7 | Linked library test executable, including the engine code needed by those tests. |
| `examples/first_query` | 303.2 | Runnable example at its convenient stable path. |
| `examples/first_query-fb8889673babffae` | 303.2 | Byte-identical example artifact at Cargo's fingerprinted path. |
| `deps/libdatafusion_physical_plan-936588331fec0872.rlib` | 84.7 | Compiled physical-plan library archive. |
| `deps/libdatafusion_functions_aggregate-a27e7c7395d52240.rlib` | 66.1 | Compiled aggregate-function library archive. |
| `deps/libdatafusion_optimizer-f871adce3b2f6c7f.rlib` | 59.3 | Compiled optimizer library archive. |
| `deps/libdatafusion_physical_expr-3d4641867b0adcaf.rlib` | 41.0 | Compiled physical-expression library archive. |

Across this target tree, `.rlib` paths account for about 860.8 MiB and `.rmeta`
paths for about 358.9 MiB. The rest includes the executables above, dynamic
libraries used during compilation, build scripts, and small bookkeeping files.
The examples have distinct inodes and compare byte-for-byte equal. We did not
measure whether APFS shares their physical extents, so per-file allocation totals
should not be treated as proof of unique underlying disk blocks.

A Rust `.rlib` archive can contain object code and Rust compiler metadata. In the
physical-plan archive, `ar -t` showed `lib.rmeta`, a symbol index, and compiled
object members. A `.rmeta` file is compiler metadata, not an additional dataset
or a runnable application. Different build/check contexts can leave multiple
fingerprinted artifacts. [Rust linkage](https://doc.rust-lang.org/reference/linkage.html)

### A closer look at the 303 MiB example

`size -m` reported approximately 76.2 MiB of `__text` machine instructions,
19.8 MiB of `__eh_frame` unwind information, and 194.0 MiB in `__LINKEDIT`.
These are components of the same executable, not files to add to its size again.
`__LINKEDIT` holds linker information such as symbol/string tables and other
link-edit data; we have not attributed every byte within it.
[Apple's Mach-O segment definitions](https://github.com/apple-oss-distributions/xnu/blob/main/EXTERNAL_HEADERS/mach-o/loader.h)

`debug = 0` does not mean an unoptimized executable has no symbols or unwind
information. This helps explain how the example can be large even without the
ordinary debug-information setting. The existing macOS warning specifically
mentions the unwind section exceeding a compact-unwind encoding limit. Linking
and tests succeeded; exception-handling performance remains unmeasured.
[Cargo's separate debug and strip controls](https://doc.rust-lang.org/cargo/reference/profiles.html)

One trap: `size -m` also prints a 4 GiB zero-filled `__PAGEZERO` virtual address
reservation. That is not a 4 GiB contribution to this file's on-disk size or a
measurement of resident RAM. Do not read the command's summed virtual segment
sizes as the disk footprint.
[Apple's virtual-memory guide](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/ManagingMemory/Articles/VMPages.html)

This development cache is not a measured deployment-package requirement. We did
not build an optimized release, strip symbols, alter panic behavior, or benchmark
alternative linkers. Those would be new measurements with different tradeoffs.
We are retaining reusable artifacts and have not deleted anything during inspection.

### Inspect safely yourself

These commands inspect existing artifacts; they do not compile, download, extract,
delete, or run the example. Run them from the repository root:

```sh
du -sh rust/spatial-core/target/debug/deps rust/spatial-core/target/debug/examples
ls -lhS rust/spatial-core/target/debug/deps
file rust/spatial-core/target/debug/examples/first_query
size -m rust/spatial-core/target/debug/examples/first_query
ar -t rust/spatial-core/target/debug/deps/libdatafusion_physical_plan-936588331fec0872.rlib
```

Treat fingerprinted filenames as a snapshot. `ls` helps locate the current one.
Executables, rlibs, and rmeta files are binary artifacts; opening them as source
text is not a helpful way to understand their algorithms. Read our Rust source or
the corresponding dependency source under the Cargo source cache instead.

## 16. What the checks established, and what happens next

The 002b execution recorded five passing library tests, the example output
`point_count=4 mean_z=2`, passing scoped Clippy with warnings denied, and passing
formatting checks. The linker warning remains visible. The task retrospective is
the authoritative command/result and source-fingerprint record; this companion
explains how to understand it without maintaining another test log.

For an optional reading exercise, trace one duplicate row through its three input
columns and explain why it still contributes to COUNT. Then trace the empty input
without imagining that an empty table has lost its schema. Finally, locate where
a mismatched batch leaves the function as an error rather than becoming a result.
These are learning prompts, not a closed-book examination or a new acceptance gate.

The original walkthrough was prepared for human review of 002b. The human
subsequently directed progression to 002c, whose companion records final verification
and the remaining human acceptance decision. Understanding these few boundaries
gives us a sound base for later filtering and file access without treating those
future capabilities as implemented.
