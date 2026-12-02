# Project changelog

Created: 2026-11-10T21:57:35Z

Last updated: 2026-12-02T18:30:09Z

Meaningful project changes and their practical effect. Historical commits are not
backfilled here; entries do not imply a release or human acceptance.

## 2026-12-02

- Integrated reusable guidance from the supplied `sra/` rules: new sprint bundles
  use a shared [task/lesson format](.rules/task_documents.mdc) with acceptance
  criteria, task-level review, and evidence-based retrospectives. Existing Sprint 1
  records retain their format; human implementation remains the default.
- Required feature branches from `main` for project edits and permitted explicitly
  approved synthetic fixtures in Git. No fixture is approved by this policy change.
  Clarified sensitive-metadata handling and platform-specific verification evidence.

## 2026-11-10

- Rewrote [Sprint 1](sprints/spatial_edge_platform_sprint_1_v0.0.1.md) as a bounded
  research closeout and separated the proposed SQL engine, ingestion, pruning,
  measurement, edge, distributed and hybrid capabilities into sequential milestones.
  Later implementation requires its own scoped assignment. No engine code, tooling
  installations, datasets or legacy artifacts changed; human review remains pending.
