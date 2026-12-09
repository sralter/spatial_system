# Lesson 007a — Design measurements that answer a precise engine question

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T19:39:23Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — draft assignment · **Handoff:** “Lesson 007a ready” — not granted

**Requires:** Accepted Sprint 006 and review of this draft.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Planned implementation branch / target:** `feature/007-engine-checkpoint` → `main`, created only at kickoff after prerequisite integration is separately authorized/completed.
**Ownership:** Human implements by default; agent explains, sketches and reviews. This draft delegates no implementation. A later explicit task delegation remains available and requires its teaching companion.

## Objective

Accept one small reproducible workload/measurement protocol, separating result
correctness from elapsed time, process memory and observable candidate work.

**Done when:** Source identity, query cases, exact reference answers, metric meanings,
run boundaries/repetitions, resource ceilings and reporting format are agreed.

## Why this lesson exists

A smaller candidate set may help a selective query but add overhead for a whole-
source query. A single fast number cannot explain that trade-off. This checkpoint
is about interpretable local evidence, not proving a product or speed advantage.

## Context walkthrough — inventory only what is already delivered

Read accepted Sprint 006's source identity, full/selective modes, counters and
limits. Identify where the implementation decodes data: the accepted early provider
may do it during scan planning. Timing only final `collect` would then omit work
that differentiates full and selected scans. Draw the actual call path and put a
timer around the entire operation being compared.

Read [the roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md), especially the
measured checkpoint and later operating modes. This sprint measures the local
engine, not simulated edge networking or distributed scheduling. The legacy
benchmark environment is not a required runner or fixture source.

Inventory existing counters without inventing availability: decoded candidate
points, chunk requests, logical bytes returned by an instrumented reader, planning
and execution timing, and externally observable process memory. Counters describe
the layer that produced them; a file's size is not bytes read during this query.

## Approach and alternatives

Proposed first workload is the already accepted small COPC source and three query
shapes: selective box/class, disjoint box/class, and whole-source box/class. Reuse
known exact answers. Add one deterministic larger synthetic local file only if the
small file is too short-lived for interpretable timing and a separate workload/
encoding/cost decision is accepted here. The Arrow generator alone does not create
a spatially indexed COPC workload. No download or conversion is automatic.

For each query, compare full and selective modes on the same immutable source,
request, runtime/partition configuration and result contract. Proposed routine
budget: one clearly labeled warm-up plus five measured repetitions per case/mode,
inside the already accepted source/cap/batch ceilings. Finalize total wall/disk
limits here; if runs are effectively timer noise, report that rather than
increasing workload size or repetition counts without agreement.

Use a monotonic timer (`std::time::Instant` in Rust) around the agreed operation.
Record whether setup/open/planning/decode/collect are included. Keep synthetic
fixture construction, compilation and optional independent reference generation
outside that query interval and report them separately. Do not include one mode's
setup while excluding the other's.

Memory choices need separate meaning. Final RSS is not peak RSS; process peak can
include runtime/dependencies and previous repetitions. If using an existing OS
process-level measurement facility, document its platform/units/process boundary
and availability before execution. Do not build an allocator profiler just to fill
a report column. An unavailable memory/I/O metric is unavailable, not zero.

## Sketches — protocol to fill before coding

```text
source identity + accepted version/config + case + mode + repetition
  -> begin agreed operation timer
  -> open/register/plan/decode/collect as defined by actual implementation
  -> end timer
  -> validate count/mean against independent reference
  -> retain one small result/metric record with status and limitations
```

Proposed record fields: case, mode, repetition, source/version identity, exact
count, nullable mean, elapsed duration/unit, available counter values, memory
value/method if known, and success/error. Avoid dumping point data or private
paths. Record failed correctness/run status rather than summarizing it as a fast
successful time.

## Human assessment route and hints

Write the scientific question first: “On this local file, does conservative spatial
selection reduce decoded work, and how does end-to-end query time compare for
selective versus whole-source requests?” Then list what would falsify an expected
benefit. Losing/noisy cases are valid results and should remain in the report.

If stuck on cache handling, distinguish a new SessionContext from cold OS caches.
Changing process state does not establish uncached disk reads. Do not require sudo,
cache flushing or system changes; label run order and uncontrolled cache state.
Consider alternating modes to reduce one-sided order effects, then document that
choice rather than pretending it removes every confounder.

If the provider's cap prevents a proposed workload, the measurement task cannot
raise it silently. Revisit its resource contract before deciding to scale. If
physical I/O is unavailable, retain a meaningful decoded-work counter and narrow
the conclusion accordingly.

## Subtasks (Phase 2 checklist)

| # | Assessment | Evidence |
|---|---|---|
| 1 | Workload/case/reference worksheet | Immutable source and independent expected answers for all cases. |
| 2 | Metric definitions and operation boundaries | Inclusion of planning/decode, units and unavailable fields explicit. |
| 3 | Repetition/order/resource plan | Small bounded run, no uncontrolled scale expansion. |
| 4 | Minimal runner/report design | Existing Rust/example/OS tools preferred; setup costs accepted first. |

## Acceptance criteria

The comparison changes only the intended execution mode, correctness is checked
for every observation, metrics are well defined, missing metrics and cache effects
are explicit, and costs/commands are accepted. Human acceptance precedes runner
implementation or measurements. No observed speed/memory claim by this draft.

## Out of scope

Large surveys, broad benchmark frameworks, allocator instrumentation, forced cold
cache/system configuration changes, remote I/O and performance-target promises.

## Assumptions and handoff

This lesson is a draft against context revision `d05055fdd96f62f936abc415759061b62d869af6`; upstream/API and
preceding-sprint decisions must be rechecked at its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 007a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 007a retrospective (Phase 3 — review)

**Not started.**
