# Lesson 007d — Interpret results and accept the local engine checkpoint

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-19T19:46:31Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 1 — draft assignment, refreshed against accepted Sprint 006 on 2026-12-18 · **Handoff:** “Lesson 007d ready” — not granted

**Requires:** Explicit human acceptance of 007c (renumbered from 007b by the accepted 2026-12-19 split).
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/007-engine-checkpoint` → `main` (exists; created from `main` at `9733807`, Sprint 006 merged).
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

## Objective

Write a short reproducible engine demonstration/report that explains correctness,
observed work/time, missing evidence and the next bounded project choice.

**Done when:** The actual records support the stated conclusions, the engine path
can be demonstrated, deferred limits are visible and the human accepts Sprint 007.

## Why this lesson exists

A measured checkpoint should help another person understand the engine and decide
what to build next. It is not a claim that local simulation establishes device,
network or distributed performance. A slower/no-benefit case is part of the
engineering evidence, not something to omit from a portfolio explanation.

## Context walkthrough — separate records, interpretation and direction

Read the accepted protocol and the actual retained observations. Confirm their
source/config/revision identities match the demonstration code. Carry forward 006's
standing limits: single-page synthetic fixtures only, eager capped loading, per-scan
revalidation outside the work counters, and counters that are not disk I/O. Trace one query
from native point coordinates through the reader, provider, conservative selection,
residual filter and aggregate. Mark which stages were actually timed and which
counters were observed. The original roadmap is direction; it is not a result.

Proposed report home: `docs/research/local_engine_checkpoint.md` if a standalone
report is warranted by the observations; otherwise use this task's retrospective
and component README. Choose one authoritative home for interpretation, link raw
safe records in their agreed location, and do not copy a full dataset into docs.

## Approach and alternatives

Begin with correctness: all accepted cases have expected count/mean behavior and
preserve native metadata meaning. Then compare decoded/candidate work. Only then
summarize elapsed observations with units, repetition count, run order and spread.
For five observations, a median plus min/max or the individual values is usually
more interpretable than a single best time. Do not claim statistical significance
from that small local sample.

Include the selective, disjoint and whole-source cases even when one loses. If the
small workload is dominated by fixed overhead or timer noise, say that the current
experiment cannot establish a meaningful speed difference. Missing process memory
or physical I/O measurements narrow the conclusion; they do not justify inventing
or inferring those values from candidate counts.

Use a compact table for numeric lookup and a standard static chart only if it
clarifies the measured comparison; label axes/units/workload/mode and link records.
Do not produce a visualization from hypothetical draft values. No new reporting
framework, hosted dashboard or publication workflow is needed.

## Sketches — a report another maintainer can reproduce

```text
question and supported engine scope
source/fixture identity + native metadata + known expected answers
exact setup/run commands + version/revision/config/resource envelope
observations: result correctness, available work/time/memory measures
interpretation: benefit, no-benefit/noisy cases, missing measurements
limitations and one next bounded decision
```

A reproduction command may build or write artifacts; label those effects. Include
how to reconstruct the synthetic source using its accepted recipe/version and how
to choose a unique local destination. If any input is not reproducible or no longer
available, state that rather than presenting a stale command as verified.

## Human review route and next choices

Explain the result to someone who has not read the code: what a point means, what
SQL selects, why hierarchy overlap is only a candidate test, how exact residuals
preserve answers, and what the timing interval includes. Use the fixture and source
as references; generated prose alone does not establish your understanding.

Discuss repository extraction at this stable checkpoint as the roadmap requests.
Keeping the engine here is the default unless a concrete consumer/maintenance need
justifies the split. List package/API/dependency/data/documentation consequences
before recommending migration. An assessment does not authorize moving code or
rewriting history.

Select one next bounded direction after acceptance: a specific streaming/resource
limitation, autonomous local-worker experiment, a stable client boundary, or another
explicitly scoped gap. The roadmap's later edge/distributed/hybrid modes remain
candidates. Do not install Spark, an orchestrator, Swift tooling or remote services
as incidental handoff work. Distributed aggregation later must combine appropriate
partial state; this sprint does not build that coordinator.

## Subtasks (Phase 2 checklist)

| # | Work | Evidence |
|---|---|---|
| 1 | Audit actual records/identity/correctness | No failed/noisy/losing case hidden. |
| 2 | Write one concise interpretation/demo | Commands, measures, units, uncertainty and source metadata. |
| 3 | Review architectural limits/extraction question | Explicit decision or deferred trigger; no migration performed. |
| 4 | Human acceptance and next-owner checkpoint | Completed rubric, backlog/changelog links and one bounded next proposal. |

## Acceptance criteria

Report claims match actual records; independent correctness remains visible;
metric scope/cache/noise limits and missing values are explicit; the documented
small demonstration is reproducible; human accepts the local engine checkpoint
and its limitations. No speed target, extraction, client or later mode is accepted
merely by finishing the report.

## Out of scope

Engine tuning, extra experiments to chase a winning result, repository extraction,
edge/distributed/hybrid execution, publication and automatic next-sprint work.

## Assumptions and handoff

This lesson was refreshed on 2026-12-18 against `main` at `9733807` (accepted
Sprint 006). Recheck APIs if the engine changes before its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 007d ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 007d retrospective (Phase 3 — review)

**Not started.**
