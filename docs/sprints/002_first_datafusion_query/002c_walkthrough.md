# Lesson 002c walkthrough — Establishing confidence in the first query

Created: 2026-12-03T21:00:56Z
Last updated: 2026-12-03T21:18:22Z

**Companion to:** [002c assignment and retrospective](002c_verification_and_handoff.md).
**Audience:** A Rust beginner learning how to verify and hand off a small system.
**Status:** 002c and Sprint 002 accepted by the human on 2026-12-03. This
walkthrough preserves the original verification explanation; review-pending prose
below describes the handoff before that subsequent acceptance.
**Branch:** `feature/002-first-query` → `main`.
**Source vintage:** Context revision `698d92e01372de14ecf415b1d80c1cf0b49b727a`,
plus the uncommitted 002c empty-batch test and handoff documentation. The exact
tested-source fingerprint and command results live in the retrospective.

## 1. What did this lesson accomplish?

002b connected four synthetic points to DataFusion and produced a count/mean
answer. In 002c we reviewed whether the evidence covered the agreed behavior,
added one missing boundary case, executed the documented demonstration, and
prepared a clear handoff for human acceptance.

The production query helper and example algorithm stayed the same. The code
addition is one test. Much of this lesson's value is deciding what already has
adequate coverage and what small addition increases confidence. A verification
task can be substantive without adding another application feature.

Read [the 002b walkthrough](002b_walkthrough.md) for the detailed introduction to
Arrow, ownership, `Arc`, async execution, error propagation, and result downcasting.
This companion concentrates on how we check that implementation and interpret
what the checks tell us.

## 2. Start with the behavioral contract

The first question in a verification task is “What did we promise?” Our promise
was specific: fixed COUNT/AVG SQL over trusted, generated XYZ batches, with clear
duplicate, empty-input, result-schema, and error behavior.

| Promise | Evidence now present |
|---|---|
| Preserve duplicate rows | Four rows with two identical points produce count 4. |
| Compute the selected mean correctly | Z sum 8 divided by count 4 produces mean 2. |
| Preserve a typed empty table | Both supported zero-row representations produce count 0 and null mean. |
| Aggregate across batch boundaries | A 1+3 split of the same rows produces the same answer. |
| Keep errors distinct from emptiness | A mismatched batch schema returns a planning error. |
| Return the expected output contract | Shared assertions check names, types, nullability, and one aggregate row. |
| Supply a runnable entry point | The exact README example command prints the expected result. |

This table is a map from requirements to evidence. It makes a missing case visible
more readily than saying “the test suite is green.” A test count alone does not
tell us whether the important behaviors were checked.

## 3. Two ways of representing zero rows

The existing empty-table test called:

```rust
let result = query_points(schema(), vec![]).await.unwrap();
assert_result(&result, 0, None);
```

The vector contains no batches. The schema is still supplied separately, and the
helper wraps that vector in one MemTable partition.

A caller can also supply one well-typed batch whose columns all have length zero:

```text
representation A: schema + []
representation B: schema + [batch with x=[], y=[], z=[]]
```

Both representations contain zero rows. The batch count differs: zero versus one.
This is the distinction behind the added test. A correct row aggregate should not
mistake “one batch” for “one point” or fail merely because an empty batch exists.

This is a small example of representation independence: different valid storage
layouts describe the same logical data, so the promised query answer should agree.
We established that property for these particular representations and query; we
did not prove equivalence for every possible schema or engine operation.

## 4. Read the new Rust test line by line

Actual new test in [src/query.rs](../../../rust/spatial-core/src/query.rs):

```rust
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn empty_batch_has_zero_count_and_null_mean() {
    let result = query_points(schema(), vec![batch(&[])]).await.unwrap();
    assert_result(&result, 0, None);
}
```

The attribute gives this async test a Tokio runtime entry point, with two worker
threads configured just as in the other query tests. We reuse the existing setup.

`&[]` is a borrowed empty slice. The parameter type of our `batch` fixture helper
is `&[[f64; 3]]`, so Rust infers this as an empty slice of XYZ rows. It does not
mean a single row with missing coordinates. An empty row slice has length zero.

`batch(&[])` reuses the existing fixture constructor. Its three Arrow columns all
have zero values while retaining the expected Float64 field types. The outer
`vec![...]` then owns exactly one RecordBatch. Read the nesting carefully:

```text
&[]                 zero fixture rows, borrowed
batch(&[])          one typed RecordBatch containing zero rows
vec![batch(&[])]    one-element vector of input batches
```

The test calls the public query helper and awaits its actual result. `unwrap()`
makes an unexpected error fail the test: success is required for this known-valid
fixture. It does not change the library's use of `Result` and `?` for real errors.

Finally, `&result` borrows the result vector for assertions. The expected count is
the integer 0. `None` is the expected absence of a mean value, represented by
`Option<f64>` in the assertion helper. The helper checks the Arrow null flag; it
does not compare the mean's payload to a made-up floating-point sentinel.

The test follows a familiar structure: prepare input, call the operation, and
assert the expected outcome. Rust's test runner reports a failed test when an
assertion or an expected-success unwrap fails. The official
[Rust testing introduction](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)
explains these basic mechanics; the particular fixture and expectations here
come from our project contract.

## 5. The expected answers need a basis outside the implementation

For the nonempty case, our hand calculation is:

```text
Z = [0, 0, 2, 6]
count = 4
sum = 8
mean = 8/4 = 2
```

For the empty cases, we apply the accepted aggregate contract: one result row,
count zero, undefined mean represented as null. We never generate the expectation
by querying the same helper and saving whatever it returns.

An independent expectation need not come from another large software system. A
small hand-inspectable fixture can supply stronger reasoning for a focused case
than a second opaque implementation. The strength is in knowing why the expected
answer is correct and what assumptions it uses.

These values avoid a numerical-tolerance distraction: the integers and final mean
2 are exactly representable as f64. This says nothing about the exactness of every
mean over decoded point-cloud coordinates. Those future workloads need their own
arithmetic assumptions and tolerance decisions.

## 6. One assertion helper checks several independent properties

The shared test helper begins with this actual assertion:

```rust
assert_eq!(batches.iter().map(RecordBatch::num_rows).sum::<usize>(), 1);
```

It adds the number of rows across every returned batch and requires one aggregate
row. We therefore check the logical result cardinality without demanding that a
particular number of RecordBatch objects be returned.

That difference matters. “One aggregate row” is part of the contract. “Exactly
one result batch” is an implementation-layout claim we did not need to impose.

The helper also compares the result schema to:

```rust
Schema::new(vec![
    Field::new("point_count", DataType::Int64, false),
    Field::new("mean_z", DataType::Float64, true),
])
```

This is an excerpt of the existing expected-schema construction. It checks field
order, names, data types, and declared nullability. The value assertions then
check whether the count is actually non-null and whether the mean's nullness/value
matches the case.

A numerical answer alone would miss some integration defects. For example, a
count printed as the text `4` could still have the wrong Arrow type or column
name. Tests at a typed boundary should check the aspects on which callers rely.
We kept those checks in one helper to avoid copying the same contract assertions
into every test, while leaving each input and expected answer explicit.

## 7. Why keep the other boundary tests?

The 1+3 batch test covers a different property from the new zero-row batch case.
It verifies that data partitioning into batches does not change a nonempty answer.
The invalid-schema test covers failure rather than valid empty input.

The latter constructs an Int64 Z batch but declares Float64 Z at the table boundary.
It expects a DataFusion planning error. That is a real MemTable/schema rejection,
not a fake error inserted by a mock. A failed setup must remain `Err(...)` rather
than becoming the same `count=0, mean=NULL` answer as valid emptiness.

The tests live in a Rust library unit-test module, yet they exercise real engine
behavior. Test-file location and the scope of behavior exercised are separate
questions. We did not need a new framework or another fixture directory to test
the existing boundary.

There are now five query tests plus the original scaffold test: six library tests.
The scaffold test still establishes only the tiny `add` example, not SQL behavior.

## 8. Exercise the documented entry point

The [component README](../../../rust/spatial-core/README.md) contains:

```sh
cargo run --manifest-path rust/spatial-core/Cargo.toml --example first_query --locked --jobs 2
```

We executed this exact command from the repository root during 002c. It printed:

```text
point_count=4 mean_z=2
```

This verifies that the public entry point, example target name, manifest path,
and expected output agree in the inspected working tree. The unit tests establish
the detailed assertions; the example run checks a user's practical path to the
result. These are complementary forms of evidence.

Cargo commands can compile stale/missing artifacts. The manifest and lockfile
stayed unchanged, and the existing dependency cache was reused. After setup,
adding `--offline` prevents network access and reports a missing cached dependency
as an error. We did not install another environment or generate dataset files to
perform the handoff.
[Cargo's locked/offline options](https://doc.rust-lang.org/cargo/commands/cargo-run.html#manifest-options)

## 9. Interpret each check at its actual scope

| Check | Establishes | Still leaves open |
|---|---|---|
| Rust compilation | The selected source/types/dependencies compile on this Mac. | Whether numerical results satisfy every possible domain contract. |
| Six passing library tests | The selected cases and assertions succeed. | Untested inputs, all SQL features, and arbitrary schemas. |
| Example command/output | The documented demonstration works here. | Another machine's setup or an optimized deployment package. |
| Clippy with warnings denied | The selected library/example check passes its enabled lints. | Exhaustive correctness, or absence of warnings from a separate link command. |
| Formatting check | The selected Rust files match rustfmt. | Runtime behavior. |
| Link/map/document checks | The handoff points to existing records and current navigation. | Human understanding or acceptance. |

The example and test links again emitted the existing macOS unwind-table-size
warning. They linked and ran successfully. Clippy succeeded, but it checks rather
than performing those same links, so it does not cancel the linker warning.
We kept that limitation visible without changing panic behavior, linkers, or
optimization profiles just to make a verification report look cleaner.

The test build completed in 9.23 seconds using cached dependencies, versus the
earlier cold dependency build in 002b. That is a build observation, not an engine
query-speed benchmark. The test runner's 0.05-second total likewise is not a
controlled measurement of query latency.

## 10. A reproducible handoff identifies the source and environment

The starting commit for this lesson already contained the earlier implementation
and walkthroughs. We added an uncommitted test and updated documentation. A commit
hash alone would therefore fail to identify the complete source actually tested.

The retrospective records the context commit, dirty-state limitation, and a digest
of named source/manifest/lockfile paths. The digest is a compact way to detect
whether those bytes differ; it is not a correctness proof or a substitute for Git
history. Our repository map is also a navigation aid rather than a semantic proof.

We record the installed Rust/Cargo versions, platform, and resolved DataFusion,
Arrow, and Tokio versions. The result is evidence for this Mac and this source
state. Successful local tests do not become Windows results through documentation.

Resource observations are part of the handoff too. This lesson reused the existing
Cargo cache and target tree. The 12 GiB free-disk starting condition stayed in force;
additional space on the machine did not authorize a larger experiment. No new
downloaded dataset, binary fixture, or persistent reporting database was needed.

## 11. Why final acceptance still belongs to you

Automated checks give you evidence to inspect. You can now read the code, follow
the small example, inspect a failure path, and ask questions about unfamiliar Rust.
The walkthrough supplies an explanation; it does not certify that you understand
or accept the result.

As optional reflection prompts, consider:

1. Why should zero batches and one zero-row batch return the same aggregate?
2. Which assertion detects confusing batch count with point count?
3. Why is a planning error different from a valid null mean?
4. What would need new evidence if we introduced point-cloud files?

These are open-book learning prompts, not a new examination. You may use the
source, 002b walkthrough, README, and task records while forming your explanation.

The remaining decision is final review/acceptance of 002c and Sprint 002. Branch
integration still requires your approval of the resulting work; passing tests and
producing this document do not merge the branch or authorize Sprint 003 code.

### Subsequent disposition

The human accepted Sprint 002 on 2026-12-03 after reviewing the work/walkthroughs.
The [bundle closeout](README.md#final-acceptance--2026-12-03) records the accepted
revision and current status. The discussion of why human acceptance is separate
from checks remains applicable; final integration and future implementation are
separate actions. No new runtime verification was performed for this status update.
