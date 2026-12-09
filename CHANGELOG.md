# Project changelog

Created: 2026-11-10T21:57:35Z

Last updated: 2026-12-09T17:18:01Z

Meaningful project changes and their practical effect. Historical commits are not
backfilled here; entries do not imply a release or human acceptance.

## 2026-12-09

- Completed agent-side [003c verification/handoff](docs/sprints/003_exact_filtering/003c_verification_and_handoff.md):
  current-source review found no missing criteria requiring code changes; 15 tests,
  both documented examples and scoped Clippy/formatting pass. 003b is human-accepted;
  final Sprint 003 acceptance remains pending. Preserved the seeded generator
  design in proposed [ADR 0002](docs/decisions/0002-seeded-point-cloud-fixture-generator.md)
  with a linked backlog follow-up; generator implementation remains unassigned.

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
