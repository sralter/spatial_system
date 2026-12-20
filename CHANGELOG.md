# Project changelog

Created: 2026-11-10T21:57:35Z

Last updated: 2026-12-20T18:26:02Z

Meaningful project changes and their practical effect. Historical commits are not
backfilled here; entries do not imply a release or human acceptance.

## 2026-12-20

- Drafted [Sprint 008](docs/sprints/008_streaming_scans/README.md): streaming,
  partitioned COPC and LAS scans with an own COPC node reader, 10M-point
  fixtures and memory bounds instead of size caps. Planning only; nothing
  assigned or built.

## 2026-12-19

- Human accepted 007d and closed [Sprint 007](docs/sprints/007_engine_checkpoint/README.md#final-acceptance--2026-12-19).
  Added a hands-on [guide to running the checks](docs/sprints/007_engine_checkpoint/running_the_checks.md).
  New backlog items: Sprint 008 streaming COPC decode (agreed next); edge,
  distributed and hybrid modes, including Spark and orchestrators; a day-long
  performance study; real-data evaluation; and a query API with a Docker-hosted
  database for the terminal-client item. Merging into `main` is a manual Git step.

- Human accepted 007c. Measurements now also record process disk reads (schema 2,
  [ADR 0004 amendment 1](docs/decisions/0004-engine-measurement-dataset.md#amendment-1--schema-2-adds-process-disk-reads-2026-12-19)).
  Delivered the delegated 007d
  [local engine checkpoint report](docs/reports/local_engine_checkpoint.md) in a
  new `docs/reports/` directory. Across two runs, 192 of 192 observations were
  correct. On the 10,000-point fixture, selective scans planned 6–32% of the
  decodes and were 3–12× faster on bounded boxes, and no different when nothing
  could be pruned. The OS cache served every query's reads (0 bytes from disk).
  The report recommends keeping the engine in this repository and proposes
  streaming decode as the next direction; Spark and orchestrators are future
  work. Sprint 007 acceptance pending.

- Human accepted 007b. Implemented the delegated
  [007c measurement runner](docs/sprints/007_engine_checkpoint/007c_bounded_measurement_runner.md);
  human review pending. `CopcScanStats` now reports decode time, Arrow bytes and
  revalidation time. A release-built `engine_measurements` example and
  `scripts/measure_engine.sh` record per-phase time and macOS memory into
  `data/final/engine_measurements/<run-id>/`. The first run has 96 of 96
  observations correct. On fixture v2, selective scans were 3–10× faster than full
  scans on the bounded boxes, and no different when nothing could be pruned.
  `libc` is a new dev-dependency.

- Human accepted 007a and the split of Sprint 007 into 007a–007d.
  [ADR 0004](docs/decisions/0004-engine-measurement-dataset.md) records the decision
  to keep time and memory as an append-only measurement dataset. Started the
  delegated [007b fixture v2](docs/sprints/007_engine_checkpoint/007b_copc_fixture_v2.md):
  a seeded 10,000-point COPC fixture with an oracle independent of the engine.
  v1's writer is now shared through `write_recipe`. The `copc_query_evidence` and
  `probe_filter_pushdown` examples no longer plan, and decode, twice. New backlog
  items cover COPC multi-page hierarchies and class-12/point-flag semantics.

- Delivered the delegated [007a measurement contract](docs/sprints/007_engine_checkpoint/007a_measurement_contract.md);
  human review pending. It adds a seeded 10,000-point fixture v2 with an
  independent oracle and timing for each phase of a query, including two new
  engine checkpoints. It also adds memory readings at those checkpoints, a release
  build, and an append-only measurement dataset under `data/final/`. Documentation
  only: nothing was built or measured.

## 2026-12-18

- Refreshed the [Sprint 007 drafts](docs/sprints/007_engine_checkpoint/README.md) against
  merged Sprint 006: the timed interval must include physical planning (where COPC
  decoding happens), the real work counters are named, and workload size, build
  profile and memory method are open choices for 007a. Documentation only.

- Human accepted 006c and [closed Sprint 006](docs/sprints/006_selective_copc/README.md#final-acceptance--2026-12-18):
  selective COPC scans with exact residual filtering on single-page fixture v1.
  Merging into `main` and creating the Sprint 007 branch are manual Git steps.

- Human accepted 006b. Executed the delegated [006c verification](docs/sprints/006_selective_copc/006c_pruning_verification_and_handoff.md);
  human review and Sprint 006 acceptance pending. 19 hand-derived fixture cases
  (including every face of one node, point boxes and off-grid bounds) give exact
  answers in both scan modes; 14 plan fewer decodes. Added the read-only
  `copc_query_evidence` example. No production code or query behavior change.

- Implemented the delegated [006b selective COPC scan](docs/sprints/006_selective_copc/006b_conservative_candidate_scan.md);
  human review pending. `LocalPointTable::open_copc` reads a small single-page COPC
  file. In Selective mode, finite `x|y|z >=`/`<=` filters let copc-rs skip disjoint
  nodes while DataFusion's retained filter keeps answers exact; FullScan mode is the
  reference. Setup change: copc-rs 0.5.0 and `las` 0.9.5 are now library
  dependencies (already cached; no download). The fixture recipe moved to
  `src/tools/copc_fixture.rs`. 69 library tests pass; LAS behavior is unchanged.

## 2026-12-16

- Human accepted [006a](docs/sprints/006_selective_copc/006a_copc_selection_contract.md#human-acceptance--2026-12-16)
  and [ADR 0003](docs/decisions/0003-copc-rs-conservative-candidate-reader.md):
  copc-rs 0.5.0 is the adopted COPC reader, with the narrow `>=`/`<=` bounds subset
  and single-page, fixture-only scope. Refreshed the 006b/006c drafts from that
  contract. No code or query behavior change; 006b is not yet assigned.

## 2026-12-15

- Executed the delegated [006a COPC selection assessment](docs/sprints/006_selective_copc/006a_copc_selection_contract.md);
  human review pending. Setup change: Spatial Core now builds `las` with its `laz`
  feature and adds dev-dependencies copc-rs 0.5.0 and `las` 0.9.5 (pinned because
  copc-rs fails against later 0.9.x). Added a synthetic COPC fixture generator and
  read-only probes; [ADR 0003](docs/decisions/0003-copc-rs-conservative-candidate-reader.md)
  proposes the reader. The 005 reader still rejects COPC input and all 52 library
  tests pass. No pruning provider or query behavior change.

## 2026-12-14

- Human accepted completed 005d and [closed Sprint 005](docs/sprints/005_local_source_sql/README.md#final-acceptance--2026-12-14),
  retaining the verified full-scan reference and its known limitations. Integration
  and preparation of the 006 bundle branch remain manual Git steps; no 006 lesson
  implementation is included.

- Completed [005d's full-scan reference verification](docs/sprints/005_local_source_sql/005d_provider_verification_and_handoff.md)
  after human acceptance of 005c: mapped contracts to evidence, strengthened the
  actual residual-plan check and covered zero/null example output. All 52 library
  and three example tests, strict scoped lint/formatting and six-example demos
  pass. Documented same-source COPC and resource/identity limits; final result and
  Sprint 005 acceptance remain pending. Core query/provider APIs and limits are unchanged.

- Added the fixed [005c file-backed query](docs/sprints/005_local_source_sql/005c_file_query_contract.md)
  after human acceptance of 005b. It shares bounds/schema validation and one typed
  SQL aggregate with the in-memory route, preserves native metadata and propagates
  source/budget errors. Added an explicit-path file_query example and moved query
  unit tests to child files. All 52 library tests, strict Clippy and the four query
  demonstrations pass; result acceptance remains pending. No new dependencies,
  pruning, streaming or arbitrary-SQL interface.

## 2026-12-11

- Implemented [005b's local point-cloud TableProvider](docs/sprints/005_local_source_sql/005b_full_scan_table_provider.md)
  after explicit 005a acceptance. It caps eager scans at 10,000 rows/1 MiB accounted
  arrays and delegates projection/execution to DataFusion, with explicit source
  change/decode failures and no filter pushdown. All 48 library tests pass,
  including 14 provider checks; result acceptance remains pending. No new
  dependencies, streaming or remote/client interface. A teaching companion and
  engine compatibility follow-ups distinguish this reference from production use.

- Human accepted [Sprint 004](docs/sprints/004_local_reader/README.md#final-acceptance--2026-12-11)
  and authorized local integration, followed by the Sprint 005 branch. Completed
  [005a's execution assessment](docs/sprints/005_local_source_sql/005a_provider_execution_contract.md#execution-assessment--2026-12-11)
  and teaching companion: capped eager load, explicit non-Send decoder lifetime,
  delegated MemTable plan and native metadata/query reuse contract. Result review
  remains pending; no provider code delivered. Added deferred terminal SQL and
  Docker/Apple container assessment to the backlog.

## 2026-12-10

- Completed [004c](docs/sprints/004_local_reader/004c_reader_verification_and_handoff.md)
  after human acceptance of 004b: checked opaque CRS metadata, public file paths
  and unsupported-source failures; added explicit safe fixture-writing/reading
  examples and moved reader unit tests into `reader/tests.rs`. All 34 library and
  two reader-example tests pass, with a working local 2/2/1 demo and honest truncated
  scan failure. Final result/Sprint 004 acceptance remains pending. CRS/ST_* reuse
  and survey-aware time slicing are deferred in the backlog; no dependencies added.

## 2026-12-09

- Adopted child files for substantial Rust unit-test suites, such as
  `src/reader.rs` with `src/reader/tests.rs`, under the
  [testing rule](.rules/testing.mdc#rust). Production modules remain organized by
  responsibility; this rule update does not relocate existing tests.

- Added the bounded LAS 1.4 format-6 reader after human acceptance of 004a's
  contract/setup. [004b](docs/sprints/004_local_reader/004b_bounded_arrow_reader.md)
  preserves native coordinates, class bytes and owned Arrow output, with explicit
  EOF/failure state. All 30 library tests and scoped library Clippy/formatting pass;
  004b human acceptance and 004c metadata/path/local-demo verification remain pending.

- Human accepted expanded Sprint 003, including the seeded generator. Drafted
  [004](docs/sprints/004_local_reader/README.md),
  [005](docs/sprints/005_local_source_sql/README.md),
  [006](docs/sprints/006_selective_copc/README.md) and
  [007](docs/sprints/007_engine_checkpoint/README.md) with worked examples,
  source-reading paths, partial sketches, staged human implementation routes and
  failure hints. Task-document guidance now preserves that preparation standard;
  future execution remains individually gated. The human approved a current-branch
  planning exception; no future code, dependency setup, dataset or experiment ran.

- Extended Sprint 003 with [003d](docs/sprints/003_exact_filtering/003d_seeded_fixture_generator.md)
  at the human's request after accepting the filtering handoff. Added a reusable
  versioned Rust point-cloud generator with seed/count identity, batch-independent
  Arrow output, independent reference-prefix tests and a generated-query example.
  All 21 library tests, three examples and scoped Clippy/formatting pass. The only
  dependency change is direct pinned rand_chacha already in the cached graph;
  expanded-bundle human review remains pending and no dataset files are stored.

- Completed agent-side [003c verification/handoff](docs/sprints/003_exact_filtering/003c_verification_and_handoff.md):
  current-source review found no missing criteria requiring code changes; 15 tests,
  both documented examples and scoped Clippy/formatting pass. 003b is human-accepted;
  filtering handoff subsequently accepted when the human added 003d. Preserved the seeded generator
  design in proposed [ADR 0002](docs/decisions/0002-seeded-point-cloud-fixture-generator.md)
  with a linked backlog follow-up; its subsequent 003d implementation is recorded above.

- Added inclusive XYZ-box and UInt8 classification filtering to Spatial Core's
  fixed count/mean query, with explicit request/schema errors and typed SQL values.
  [003b](docs/sprints/003_exact_filtering/003b_filtered_query.md) records 15 passing
  library tests, both working examples and passing Clippy/formatting. Human accepted 003b on 2026-12-09;
  the seeded generator is design only and the nonfatal macOS
  unwind-table linker warning remains.

## 2026-12-03

- Completed agent-side [002c verification and handoff](docs/sprints/002_first_datafusion_query/002c_verification_and_handoff.md):
  added a typed-zero-row-batch regression case, mapped the contract to tests,
  verified the documented example, and authored a teaching walkthrough. Six library
  tests and scoped Clippy/formatting pass; the human accepted Sprint 002 on
  2026-12-03. The production query helper and dependency setup are unchanged.

- Added teacher-style [002a](docs/sprints/002_first_datafusion_query/002a_walkthrough.md)
  and [002b](docs/sprints/002_first_datafusion_query/002b_walkthrough.md) companions,
  including an inspected build-artifact breakdown. Task rules now require a linked,
  in-depth teaching walkthrough when the human attempt is waived and the agent
  executes the task. Review/acceptance and implementation scope remain distinct.

- Implemented the first in-memory Rust/DataFusion COUNT/AVG query in
  [Spatial Core](rust/spatial-core/README.md), with a runnable example and focused
  duplicate, empty-input, batch-boundary, and schema-mismatch tests. Five library
  tests and scoped Clippy pass; the work was subsequently accepted in Sprint 002
  closeout. Successful
  macOS links emitted an unwind-table size warning, retained in the retrospective.
- Adopted one feature branch per sprint bundle across planning and implementation,
  with integration after passing checks and explicit human approval of the result.
  Sprint 002's approved planning branch was merged locally; remaining work uses
  `feature/002-first-query`. Retained prudent storage use and the 12 GiB starting
  free-disk allowance.

## 2026-12-02

- Moved sprint records and bundles to `docs/sprints/`, with corresponding rule,
  navigation, and ignore updates. Sprint 002 remains a draft awaiting review.

- Closed [Sprint 1](docs/sprints/spatial_edge_platform_sprint_1_v0.0.1.md) with explicit
  human acceptance of checkpoints 1A–1D. Historical artifacts are retained;
  inventory is deferred until reuse, change, cleanup, adoption, or disk pressure.
- Drafted the [Sprint 002 planning bundle](docs/sprints/002_first_datafusion_query/README.md)
  for the first in-memory DataFusion query: contract/setup decisions, implementation,
  and verification/handoff. Its outcome is agreed; detailed assignments await review.
  No engine code or dependencies were added.

- Integrated reusable guidance from the supplied `sra/` rules: new sprint bundles
  use a shared [task/lesson format](.rules/task_documents.mdc) with acceptance
  criteria, task-level review, and evidence-based retrospectives. Existing Sprint 1
  records retain their format; human implementation remains the default.
- Required feature branches from `main` for project edits and permitted explicitly
  approved synthetic fixtures in Git. No fixture is approved by this policy change.
  Clarified sensitive-metadata handling and platform-specific verification evidence.

## 2026-11-10

- Rewrote [Sprint 1](docs/sprints/spatial_edge_platform_sprint_1_v0.0.1.md) as a bounded
  research closeout and separated the proposed SQL engine, ingestion, pruning,
  measurement, edge, distributed and hybrid capabilities into sequential milestones.
  Later implementation requires its own scoped assignment. No engine code, tooling
  installations, datasets or legacy artifacts changed; human review remains pending.
