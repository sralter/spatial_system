# Lesson 005d walkthrough — What the full-scan reference proves

Created: 2026-12-14T21:33:39Z
Last updated: 2026-12-14T21:37:49Z

The human accepted completed 005c, approved the 005d plan and delegated execution
on 2026-12-14. There was no solo human implementation attempt. The agent completed
the reference review, two bounded verification improvements and the scoped runs.
The human subsequently read this walkthrough and accepted completed 005d and
final Sprint 005 on 2026-12-14; the retrospective records that acceptance.

Verification context: `0a1b71aa7b3a37a713c1208ab6c2a86d6f10acc1` on
`feature/005-local-source-sql`, initially clean, plus this uncommitted example/
test/documentation change. macOS ARM64, Rust/Cargo 1.98.1; existing DataFusion
56.0.0, Arrow 60.2.0 and las 0.11.2. Verification vintage: 2026-12-14. The
[005d retrospective](005d_provider_verification_and_handoff.md#lesson-005d-retrospective-phase-3--review)
is the authoritative criterion/command/provenance record. This companion explains
how to interpret it rather than copying another log.

## The outcome is a trustworthy reference, not another engine feature

A future selective reader needs a baseline with known meaning. “The optimized
query agrees with our old query” is useful only if the old query's source,
predicates, duplicates, coordinate interpretation and failures are understood.
Otherwise both can agree on the same mistake.

005d inspects the delivered source-to-SQL path, reuses its existing independent
fixture tests, closes two actual gaps and executes the published demonstrations.
The library query/provider APIs, fixed SQL and resource ceilings are unchanged.
The resulting reference is a **capped eager full scan of accepted declared rows
from the supported plain-LAS source**, followed by exact DataFusion filtering and
aggregation. It is not a COPC implementation or a production-streaming promise.

## Read the path in responsibility order

| File/function | What to follow |
|---|---|
| [query.rs](../../../rust/spatial-core/src/query.rs), `query_filtered_source` | Validate the request, retain native-frame meaning and use the common typed query. |
| Same file, `query_filtered_table` | Register the provider, plan the fixed seven-parameter SQL and collect the aggregate. |
| [source.rs](../../../rust/spatial-core/src/source.rs), `scan/load_batches` | Reopen per scan, load within actual row/array ceilings, check changes, delegate MemTable projection/plan. |
| [reader.rs](../../../rust/spatial-core/src/reader.rs), `open/next_batch` | Accepted LAS support/preflight, scale/offset decoding, owned columns and declared-count EOF/errors. |
| [source tests](../../../rust/spatial-core/src/source/tests.rs) and [query source tests](../../../rust/spatial-core/src/query/tests/source.rs) | Projection, fresh scans, independent answers, invalid requests, errors and budgets. |
| [file_query.rs](../../../rust/spatial-core/examples/file_query.rs) and its [new test](../../../rust/spatial-core/examples/file_query/tests.rs) | Distinguish selected points, aggregate result rows, displayed nulls and completion. |

For the actual accepted provider, the important ordering is:

```text
request validation
   -> table registration / SQL planning
   -> poll scan: synchronous open, decode, cap/check, close reader
   -> owned one-partition MemTable physical plan
   -> exact residual filter and aggregate execution
   -> Arrow result
   -> example display and successful completion
```

The reader is gone before delegation awaits MemTable. The batches own their
arrays, so their values remain valid after reader closure. Existing tests even
drop the provider and remove its disposable source before collecting the
returned plan. A fresh scan has its own reader, not a shared cursor at EOF.
The [005b companion](005b_walkthrough.md) explains the Rust ownership and boxed
future in depth; the [005c companion](005c_walkthrough.md) explains the shared
query and parameters.

## First improvement: inspect a plan as a plan

Before this checkpoint, the provider test looked for the text `FilterExec` in
printed EXPLAIN output. That was a useful smoke check, but the assignment asks
for structural evidence rather than a snapshot of a renderer's output.

The existing test now still executes EXPLAIN and checks that it produces rows.
For the actual single-source query it additionally obtains a physical plan and
uses this assertion:

```rust
assert!(
    plan.exists(|node| Ok(node.downcast_ref::<FilterExec>().is_some()))
        .unwrap()
);
```

This is the actual assertion; the surrounding plan construction is omitted.
`exists` traverses physical plan nodes. The closure examines each node, and `Ok`
wraps its Boolean result in the fallible traversal API. `downcast_ref` asks
whether the node's concrete type is FilterExec. It returns an Option; `is_some`
turns a successful match into true. `unwrap` is appropriate in this test because
a traversal error should fail the check; production failures still propagate.
The test also finds the DataSourceExec node. This single-table query therefore
contains an actual residual filter and source, without freezing the full rendered
plan string.

The tested query is `SELECT x FROM points WHERE x > 1001`. The provider advertises
Unsupported filter pushdown, so DataFusion must retain the exact predicate. The
separate ordered-limit test confirms meaning: the first selected X is 1002,
even though earlier source records do not qualify. Merely finding a plan node
would not establish that its expression or the reader's values were correct.
This combination checks structure and independent results.

The method/type signatures used here come from installed DataFusion 56 source
and the compiled test, not an assumed current-main example. Also remember that
creating a physical plan for this prototype can already read the source: scan
materializes eagerly. EXPLAIN is not evidence of a no-I/O planning path.

## Second improvement: test empty output at the application boundary

The library already checked count zero/null mean. 005c explicitly recorded that
the new CLI formatting branch had not been exercised for an empty source. This
checkpoint closes that gap without adding a new query, option or fixture tool.

The example's existing operation was moved into a private function:

```rust
async fn query_source(path: &Path, output: &mut impl Write) -> Result<(), Box<dyn Error>>
```

This is its actual signature. `&Path` borrows a source name. `&mut impl Write`
borrows a writable destination; main passes stdout, while the test passes a
`Vec<u8>` to collect the same report. `impl Write` accepts an implementation of
Rust's byte-writer contract without introducing a custom output interface; see
[std::io::Write](https://doc.rust-lang.org/std/io/trait.Write.html). The helper
still awaits the real source query before displaying results, and its errors
return through the existing main/stderr/nonzero-exit boundary.

The single new test generates two original disposable inputs through las-rs:

- A valid zero-point LAS file, not an empty byte vector.
- A one-point class-2 LAS file at native origin, outside the demonstration box.

Both must produce exactly:

```text
scan=full frame=native_xyz units=unknown crs_records=0 classification=2
point_count=0 mean_z=NULL
complete result_rows=1
```

The zero counts refer to selected points. The one refers to the single aggregate
result row. Null mean does not mean zero elevation. A valid empty selection is
successful; an incomplete source is an error. The test compares source bytes
before/after, uses create-new names with a process/counter and removes only its
own temporary file. It neither guesses a real CRS nor reuses a retained survey.

No public API changed, and the executable still accepts only one explicit path
with its fixed demonstration bounds/class. The positive/truncated command-line
runs separately verify that the private extraction preserved real CLI behavior.

## Re-derive the fixture answer before trusting either path

[004a](../004_local_reader/004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic)
retains the independently defined raw-integer table. Take row B: raw X=4,
scale .25, offset 1000 gives X=1001. Its decoded Z is 101; identical C is a second
occurrence, not a record to deduplicate.

Under X [1000,1002], Y [-2000,-1998], Z [100,102], class 2:

| Record | Independent decision |
|---|---|
| A, Z=100, class 2 | Inside all bounds, include. |
| B, Z=101, class 2 | Include. |
| C, identical to B | Include separately. |
| D, class 3 | Exclude by class, although coordinates are inside. |
| E, X=1002.25 | Exclude by maximum X. |

Count is three, sum Z is 302, and mean is 302/3. Widen maximum X to 1003 and E
joins, giving four and 100.75. Request class 3 in the main box and D gives one
and 102. A disjoint box or absent class gives zero/null. A point-sized box at B
includes both B and C; one at E includes E exactly.

Counts, membership and binary-exact means are exact checks. Only 302/3 uses the
accepted tiny-fixture absolute tolerance 1e-12 in native Z units. The global
five-row arithmetic is 5/101; the existing unfiltered in-memory baseline checks
that oracle, while source tests independently check the file's five decoded rows.
We did not introduce another public unfiltered source entry for this assessment.

Agreement between two implementations is not an independent oracle if both use
the same wrong binding or decoder. Keeping explicit rows, axis-boundary cases,
duplicates and hand arithmetic addresses that risk for this fixture. A matching
count and mean alone also need not imply identical row membership in arbitrary
data; future candidate-pruning verification must retain independent membership
expectations rather than only comparing two printed aggregates.

## Failure is part of the reference

The low-cap test uses the five-row source with two-row batches. Candidate retained
totals are two, four, five. With a row ceiling four, the last total fails, the
whole load returns ResourcesExhausted and there is no plan for a successful
four-point prefix. A byte ceiling one below measured Arrow array accounting also
fails; equality succeeds. A new scan starts at row zero. These are existing
checks rerun in the library suite, not new cap controls.

A separate production-ceiling test uses 10,001 synthetic points and still fails
with zero-column projection and scan limit one. The public-query test also fails
when the requested class is absent. Neither projection, output limit nor a
no-match answer can bypass the accepted full-load ceiling.

For the retained demonstration, a separate working copy lacks the final byte.
The reader CLI reports two prior two-row batches, then exits 1 without completion.
The file-query CLI exits 1 without an aggregate. This distinction matters: the
reader can have delivered earlier batches to a caller, but the query cannot label
that prefix a complete table. Neither program repairs, overwrites or silently
skips the failed source.

## What was run and what the costs mean

The actual checkpoint passed 52 library tests, two reader-example tests and one
file-query example test: 55 total. Strict Clippy and scoped formatting passed.
The known reader-example timestamp helper still needs serial harness execution;
this checkpoint did not repair it or claim parallel test reliability.

All six relevant examples were exercised. A new 525-byte original fixture gave
2/2/1 reader batches and SQL count three/mean 302/3, with source bytes unchanged.
The working truncated copy failed honestly in both CLIs. First-query, filtered
and seeded-generator examples retained their accepted 4/2, 11/1 and 1/71 outputs.
The retrospective records exact commands, raw hash, the unique ignored run and
its bounded command/result report. No earlier retained input was inspected.

The existing package target grew by about 320.6 MiB; registry size was unchanged,
and free disk remained well above the accepted stop threshold. These are disk
observations, not peak memory or performance measurements. No package, feature,
environment, network source or dataset binary was added. The existing macOS
oversized unwind-table linker warning remains; no executed check failed.

For a read-only review, follow the evidence-map function names into current source
and tests. The documented Cargo checks compile/write artifacts and create their
own disposable test inputs. Runtime demonstrations generate/retain explicit raw
and working files; choose a new unused run when repeating fixture creation. Do
not overwrite an existing retained run merely to reproduce a command.

## The exact boundary of the handoff

The reference supports the accepted regular local file, <=1 MiB, plain LAS 1.4
format 6, no compression/extra bytes/EVLR/COPC. Reader batches are at most 1024
rows. Scan retains at most 10,000 actual rows and 1 MiB summed Arrow array
accounting in one partition. It preserves native values and opaque metadata;
units/CRS remain unknown unless separately established. Scale/offset is applied
once by the reader, never again by the provider/query helper.

“Full scan” means the accepted reader's declared rows, not a complete structural
LAS conformance audit. Array accounting excludes a transient batch, decoder and
metadata/container overhead, query intermediates and simultaneous queries. File
length/mtime and compared metadata detect some changes, not every replacement
or an atomic snapshot. This controlled-source prototype still requires immutable
input. A matching before/after hash establishes this demonstration's unchanged
input, not a universal concurrent-source guarantee.

The [DataFusion provider guide](https://datafusion.apache.org/library-user-guide/custom-table-providers.html)
places normal row production in execution streams. Our accepted eager planning
load remains a small correctness reference and blocks its polling worker. It does
not establish scalable streaming, responsive cancellation, global memory/spill
budgets or concurrent-source execution. Those readiness gates remain visible in
the existing backlog rather than being hidden by the word “bounded.”

005a–005d and final Sprint 005 are human-accepted as of 2026-12-14. The next conditional bundle still needs a separately assigned
006a assessment: this reader rejects COPC, so a future selective path needs a
full scan of the same actual COPC source and independent row expectations.
Plain-LAS agreement cannot certify a new compressed decoder or index traversal.
No 006 implementation, integration, commit or push follows automatically from
this handoff.
