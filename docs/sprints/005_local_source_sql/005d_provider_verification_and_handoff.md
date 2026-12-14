# Lesson 005d — Explain and verify the complete full-scan path

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-14T21:37:49Z

> **Sprint:** 005 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — human-accepted 2026-12-14 · **Handoff:** “Lesson 005d ready” — granted; final Sprint 005 accepted

**Requires:** Explicit human acceptance of 005c — satisfied 2026-12-14.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working bundle branch / target:** `feature/005-local-source-sql` → `main`, created from integrated `main` on 2026-12-11. Verification baseline: `0a1b71aa7b3a37a713c1208ab6c2a86d6f10acc1` plus the scoped 005d diff.
**Ownership:** On 2026-12-14 the human accepted 005c, approved this assignment and explicitly delegated execution. Agent performs the source/evidence review, bounded verification improvements, demonstrations and teaching companion. Human reviews the completed 005d result and final Sprint 005 handoff.

The completed [005a assessment](005a_provider_execution_contract.md#execution-assessment--2026-12-11)
specifies the concrete execution/metadata/budget contract human-accepted on
2026-12-11. [005b](005b_full_scan_table_provider.md) now implements the provider;
its result was human-accepted on 2026-12-14.
[005c](005c_file_query_contract.md) now implements the fixed file-backed query;
its result was explicitly human-accepted on 2026-12-14. The original preparation
below is followed by actual execution/review evidence.

## Objective

Review the complete source-to-SQL behavior and its limitations, then accept a
trustworthy full-scan reference for later pruning comparisons.

**Done when:** The criterion-to-evidence map, demonstration, execution/resource
limits and human Sprint 005 acceptance are recorded. No selective-read claim yet.

## Why this lesson exists

Sprint 006 will compare an optimized path with this baseline. If the baseline
silently samples rows, shares an exhausted cursor or stops at a pre-filter limit,
matching its answer would not establish correct pruning. This checkpoint verifies
what the reference actually computes and what its tests do not prove.

## Context walkthrough — read the finished implementation, not just this plan

Trace the actual public file query into provider registration, fresh reader open,
owned batches, delegated plan, residual predicate and aggregate. Use the accepted
004 metadata contract and 005a execution drawing as the rubric. Inspect projection
and row/byte ceiling enforcement in current source. Re-read the original
[003b walkthrough](../003_exact_filtering/003b_walkthrough.md) only for shared SQL
concepts; it is not evidence of a file reader or provider.

Reuse existing tests where sufficient. Add a new case only for a concrete uncovered
criterion. Do not create a second duplicate verifier that computes its expected
answers through the provider under test.

## Approach and alternatives

The primary evidence is the small independent source table, actual query execution
and source inspection of full-scan behavior. Compare exact counts and membership;
apply only the accepted numeric tolerance for nonbinary means. Confirm every scan
has its own reader and that the source is treated as immutable for these runs.

Review one low-ceiling run and one truncated-source run. A Plan/IO/decoder failure
must stay visible at the application boundary. No source metric or cached row
vector should label a failed partial load as a complete table. Review the query
plan at the supported level: an enclosing exact filter is required when all
pushdown is Unsupported. Do not snapshot the entire unstable EXPLAIN string;
verify meaning using supported plan structure plus result behavior.

Explicitly disclose that the accepted first provider may decode/materialize during
planning and block a runtime worker for a capped source. The demonstration must
remain inside that ceiling. If the actual next use requires scalable streaming,
record a new bounded prerequisite instead of stretching this prototype silently.
Do not replace it with a broad asynchronous worker framework during handoff.

## Sketches — review without another implementation

```text
criterion -> authoritative source function -> existing test/manual command
          -> independent expected answer -> observed result -> remaining limit
```

Prepare a compact table covering provider schema/projection/count-only behavior,
fresh repeated scans, main/wide/empty/class queries, invalid request/source,
source/metadata identity and ceiling failure. Include original three in-memory/
generator examples and the new reader/file demonstrations relevant to the final
implementation. Choose exact Cargo example targets after their names exist.

## Human review route and debugging hints

Use the source and records to answer in your own words:

1. At what point does this implementation read the file, and what remains live?
2. Why can an Unsupported pushdown still produce the exact filtered answer?
3. What would break if the source applied `limit=1` before class filtering?
4. Why does an owned Arrow batch outlive its decoder buffer safely?
5. Which metadata is from the file, which is an external fixture declaration, and
   what remains unknown?

These are prompts for finding gaps, not an examination or an added approval ritual.
If the answer is unclear, trace one of the five known rows through the actual
code. If documentation claims bounded memory, compare it with the full retained
batch vector; qualify the claim before acceptance.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Map accepted contracts to actual tests/source | No uncovered correctness condition hidden by plan text. |
| 2 | Execute exact published demonstrations/checks | Results, versions, source revision/dirty state and actual warnings. |
| 3 | Record full-scan/reference limitations | Materialization/blocking/cap, source immutability, metadata and numerical scope. |
| 4 | Human accepts or scopes remaining concern | No Sprint 006 implementation inferred from the handoff. |

## Acceptance criteria

The independent expected answers and errors hold; projection/limit/duplicate/empty
semantics remain correct; relevant regressions and checks pass; the full-scan
reference and its resource restrictions are reproducible; human explicitly accepts
Sprint 005. An agreeing future optimized answer must still be checked against the
independent fixture, not only this provider.

## Out of scope

Selective reads, changing the accepted memory/concurrency contract, new benchmark
infrastructure, integration actions and automatic implementation of Sprint 006.

## Assumptions and handoff

The original draft used context revision
`d05055fdd96f62f936abc415759061b62d869af6`. This verification rechecked the actual
accepted 005a–005c implementation at `0a1b71aa7b3a37a713c1208ab6c2a86d6f10acc1`.
Execution is complete as recorded below; approval of this plan is not acceptance
of the resulting 005d/final bundle handoff. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 005d ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 005d retrospective (Phase 3 — review)

### Outcome and ownership

Completed the final full-scan reference assessment against the actual reader,
provider, public fixed query, tests and demonstrations. The human accepted 005c
and delegated 005d; there was no human solo attempt. The
[005d walkthrough](005d_walkthrough.md) explains the assessment, the two narrow
verification changes and the boundaries of a future comparison.

All core library APIs, reader/provider behavior, fixed SQL and limits remain
unchanged. Existing tests already covered the correctness matrix below. Two
concrete gaps were closed without creating a second verifier or framework:

1. The example's zero/null display was not exercised at 005c. Extracted its private
   `query_source(path, output)` operation and added one child-file example test
   covering a valid zero-point file and a nonempty source with no selected point.
   Both execute the real source query and assert the full `0 / NULL / one result
   row` report, preserved native/unknown metadata label and unchanged source.
2. The provider test checked for FilterExec in printed EXPLAIN text. It still
   smoke-checks EXPLAIN, but now inspects the physical plan through TreeNode::exists
   and a typed FilterExec downcast, plus its DataSourceExec node. This single-source
   query therefore retains a real exact residual filter; result tests separately
   establish its meaning. No complete plan-text snapshot.

### Criterion-to-evidence map

All tests listed here ran in this checkpoint's 52-test library suite or three
example tests. Function names below are in the linked current files; no new
expected values were calculated by the provider being tested.

| Contract | Authoritative implementation | Actual independent evidence |
|---|---|---|
| Four-field schema; owned native values and duplicates | reader.rs `schema/next_batch`; source.rs `schema/load_batches` | [source tests](../../../rust/spatial-core/src/source/tests.rs) `full_load_preserves_rows_batches_metadata_and_source` compares all five 004a rows/classes at batch sizes 1/2/1024; original reader tests cover scale/offset and every class byte. |
| Projection/order/count-only/empty | source.rs `scan` delegates MemTable projection, one partition | `delegated_projection_plan_outlives_provider_and_source`, `zero_column_projection_preserves_five_rows_and_invalid_projection_errors`, `zero_point_table_keeps_typed_schema_and_empty_partition`: z/x, five zero-column rows, invalid index error, typed empty partition; plan remains usable after provider/source removal. |
| Fresh repeated scans; no early limit truncation | source.rs synchronous fresh reader per load, scan ignores limit | `real_sql_repeats_count_and_residual_filter_with_limit`: repeated count five; X>1001 ordered limit one yields 1002. Direct projected scan with limit one still retains five rows. |
| Exact residual predicate | default Unsupported per filter; fixed typed query in query.rs | `every_filter_is_unsupported`; strengthened `engine_discovery_and_explain_preserve_the_provider_contract` inspects a real FilterExec/source node; independent filtered answers and limit test verify results. |
| Main/wide/class/empty/duplicate point requests | query.rs `query_filtered_source/query_filtered_table` | [query source tests](../../../rust/spatial-core/src/query/tests/source.rs) `fixture_answers_match_independent_arithmetic_and_in_memory_batches`: main 3 and 302/3, wide 4 and 100.75, class 3 gives 1 and 102, no match 0/null, degenerate B/C gives 2 and 101, E boundary 1 and 101. Compared with explicit in-memory rows under two batch layouts; unfiltered 5/101 oracle uses existing query_points. |
| Result schema, empty file, batch/class boundaries | same fixed COUNT/AVG and seven bindings | Common query assertion checks names/types/nullability and one result row. Source cases include zero rows, 1025 records (multiple batches), raw class values 0/255 and existing asymmetric-axis binding regression. |
| Invalid request before scan I/O | query.rs `validate_bounds/validate_filtered_schema` | `invalid_source_bounds_are_rejected_before_scan_io`: removed source plus invalid bounds still yields Plan; valid bounds then fail on missing source. Existing in-memory schema/finite endpoint cases pass. |
| Caps reject rather than sample | source.rs checked actual row/array-byte totals before retention | `actual_row_and_array_byte_ceilings_reject_prefix_and_allow_equality`: row cap four rejects five; byte cap one below measured total rejects, equality succeeds; fresh retry retains all rows. Production 10,001-row source fails even with limit one/zero columns or absent requested class. |
| Source/metadata/error integrity | reader validation; source.rs stamps and metadata comparison; `?` propagation | Missing/malformed/unsupported/truncated sources stay errors. Tests reject changed length and altered coordinate metadata even with restored length/mtime. Row/byte/decode failures never return a successful prefix or empty aggregate. Raw bytes remain unchanged in successful tests/demo. |
| Application completion | file_query.rs `query_source`; read_points.rs `read_source/main` | [new file-query test](../../../rust/spatial-core/examples/file_query/tests.rs) checks 0/null and `complete result_rows=1` for zero input and empty selection. Two existing reader-example tests cover 0/5 and incomplete reads. Actual demo succeeds with 2/2/1 batches then 3/302/3 SQL result; truncated copy exits 1 from both CLIs without completion. |
| Ordinary relational integration | DataFusion through registered provider | Existing group/join/discovery tests pass: groups four/one, duplicate self-join seven pairs, four discovered columns. These remain small engine-composition checks, not client/SQL certification. |

The independent fixture remains [004a's raw-integer table](../004_local_reader/004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic).
Exact counts/membership and binary-exact means are unchanged. Only the tiny
302/3 case allows absolute error <=1e-12 in source Z units; nullness is separate.

### Executed checks — 2026-12-14

Baseline `0a1b71aa7b3a37a713c1208ab6c2a86d6f10acc1`, initially clean working tree,
plus this example-output helper/test, structural-plan test and scoped documents/map.
macOS ARM64, Rust/Cargo 1.98.1. Existing DataFusion 56.0.0 (SQL feature only,
defaults off), Arrow 60.2.0, las 0.11.2 (defaults/compression off) and dev Tokio
1.54.1 unchanged. No installation, download or new environment.

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --example read_points --example file_query --locked --offline --jobs 2 -- --test-threads=1
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --tests --example first_query --example filtered_query --example generated_query --example read_points --example write_reader_fixture --example file_query --locked --offline --jobs 2 -- -D warnings
```

**Results:** 52/52 library, 2/2 read_points example, 1/1 file_query example tests
passed (**55 tests total**). Cargo reported 9.46 s test compilation; individual
test targets reported 0.31/0.00/0.06 s respectively. Serial harness avoids the
known timestamp-only read_points helper collision; it is not evidence that the
parallel helper was fixed. Clippy passed with `-D warnings` (3.77 s reported).
Scoped `rustfmt --edition 2024 --config skip_children=true --check` passed for
reader/provider/query modules and child tests plus the six actual examples and
their test files. Historical binaries and coursework were excluded.

No executed check failed. Both test link steps retain the known macOS warning
about oversized `__eh_frame` and possible exception-unwinding performance impact.
This is not new format, coordinate or query correctness evidence. Local Beacon
recall returned no match after the instructed approved SQLite retry; uploads stayed
off. No agent commit, push, merge or branch deletion.

### Runtime demonstrations and source provenance

All commands use the existing manifest/target/cache, `--locked --offline --jobs 2`.
The six selected examples are `write_reader_fixture`, `read_points`, `file_query`,
`first_query`, `filtered_query`, `generated_query`. Reader/file examples take an
explicit source path after `--`; writer takes a new run directory.

| Actual invocation/result | Independent expected / observed |
|---|---|
| write_reader_fixture on new raw run | Five-record original synthetic v1 recipe, 525-byte plain LAS 1.4 format 6; external synthetic metre frame, absent in-file CRS. Exit 0. |
| read_points on that source | Batch lengths 2/2/1, `complete rows=5`, native XYZ/unknown units; exit 0. |
| file_query on that source | `point_count=3 mean_z=100.66666666666667`, `complete result_rows=1`, full/native/unknown; exit 0. |
| read_points on separate truncated working copy | Two earlier two-row batches, then External `failed to fill whole buffer`; exit 1, no completion. |
| file_query on that truncated copy | Same decode failure; exit 1, no successful aggregate or completion. |
| first_query / filtered_query / generated_query | Exit 0 with 4/2, 11/1, and seed-0 chacha8-grid-v1 1/71 respectively, matching accepted prior evidence. |

New run: `20261214T212817Z-005d-2c5d709c`.

- Raw input: `data/raw/synthetic_reader/v1/20261214T212817Z-005d-2c5d709c/fixture.las`.
- SHA256: `caf667b71c55d22e3a11d0459733b644f6d9520859f2b6a102e897921d23e28c`.
  Raw bytes compared before/after all demonstrations, unchanged.
- Separate working copy/report:
  `data/working/synthetic_reader/v1/20261214T212817Z-005d-2c5d709c/truncated.las`
  (524 bytes) and `verification.json` (argument vectors, exit codes, bounded
  stdout and failure diagnostic tails). Both ignored and retained.
- New output-test inputs are task-owned temporary LAS files: a valid zero-point
  file and one original synthetic class-2 origin point outside the demo box.
  Create-new/counter naming preserves unrelated paths; owners clean up those
  disposable inputs. No retained earlier dataset was opened, overwritten or deleted.

Observed disk: existing package target 7,656,700 -> 7,984,960 KiB (+328,260 KiB,
about 320.6 MiB); registry unchanged at 213,452 KiB; rounded free disk 155 -> 154 GiB.
Within the accepted 12 GiB start, 3 GiB stop, <=6 GiB target/<=2 GiB cache growth
and two-build-job envelope. These are disk observations, not peak RAM, throughput
or hardware-independent performance results. No dataset binary is versioned.

### Documentation and repository checks

All 137 checked local Markdown link/heading targets resolve. The refreshed
repository map passes its freshness check with no parse warnings, and
`git diff --check` is clean. The worktree started clean; only the scoped 005d
example/test, acceptance/handoff/usage documents and generated map changed.
No `.gitignore`, policy, dependency, core library API or coursework changes.

### Delivered reference and remaining gates

The reproducible reference is the actual **capped eager full scan of accepted
LAS declared rows**, preserving native metadata, exact DataFusion residuals,
count/mean and explicit failure. It is not a structural certification that every
possible physical LAS record/header interpretation is validated.

Accepted limits remain: <=1 MiB plain LAS 1.4 format 6 source, reader requests
1..=1024, <=10,000 retained actual rows, <=1 MiB summed retained array accounting,
one source partition. Array accounting excludes a transient batch, decoder/
metadata/container overhead, DataFusion intermediates and concurrent queries.
Planning I/O blocks its worker. Cancellation/global-memory responsiveness and
atomic snapshot identity are not established. Length/mtime plus metadata reject
some changes, but the explicitly immutable-source precondition still applies.
No units/CRS guessed, no second scale/offset application, no compression/COPC,
pruning, real-survey result, remote access, external SQL endpoint/client support
or performance claim is added.

The existing [006 draft](../006_selective_copc/README.md) still needs a separately
assigned 006a reader/fixture/cost assessment. This reader rejects COPC. A future
optimized COPC path needs a **full scan of the same COPC source** and independent
row expectations; agreement with the current plain-LAS provider alone is not a
proof of correct compressed decoding or pruning. Revalidate metadata/numeric
semantics and execution costs rather than extending the prototype's support by
assertion. Deferred streaming/client work stays in the backlog.

At the verification checkpoint, human acceptance of completed 005d/final Sprint
005 was pending; passing checks did not grant either label.

### Human acceptance — 2026-12-14

The human read the 005d walkthrough, explicitly approved the completed result and
closed Sprint 005. This grants the 005d/final ready labels. Accepted implementation
context is commit `13053d3`; this acceptance update is uncommitted. All recorded
limits remain accepted. The human requested Git instructions for integration,
branch deletion and preparing/publishing the 006 bundle branch; the agent has not
performed those actions. No 006 lesson implementation is assigned by this request.
