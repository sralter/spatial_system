# Project changelog

Created: 2026-11-10T21:57:35Z

Last updated: 2026-12-02T19:54:54Z

Meaningful project changes and their practical effect. Historical commits are not
backfilled here; entries do not imply a release or human acceptance.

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
