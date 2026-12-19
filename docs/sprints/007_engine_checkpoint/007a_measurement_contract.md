# Lesson 007a — Design measurements that answer a precise engine question

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-18T23:08:56Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** A
> **Phase:** 1 — draft assignment, refreshed against accepted Sprint 006 on 2026-12-18 · **Handoff:** “Lesson 007a ready” — not granted

**Requires:** Accepted Sprint 006 — **met 2026-12-18** — and review of this draft.
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/007-engine-checkpoint` → `main` (exists; created from `main` at `9733807`, Sprint 006 merged).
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
limits ([bundle summary](README.md#why-this-workstream-exists),
[006c handoff](../006_selective_copc/006c_pruning_verification_and_handoff.md#gaps-and-handoff-to-sprint-007)).
006 confirmed the decode location: `LocalPointTable::scan` calls
`load_copc_batches` synchronously while DataFusion builds the physical plan, and
`collect` then reads in-memory batches. Timing only `collect` would omit the work
that differs between modes. The call path to draw is: `open_copc` (validation,
outside the query) → `context.sql` (logical plan) → `create_physical_plan`
(revalidation + copc-rs decode) → `collect` (residual filter, aggregate).

Read [the roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md), especially the
measured checkpoint and later operating modes. This sprint measures the local
engine, not simulated edge networking or distributed scheduling. The legacy
benchmark environment is not a required runner or fixture source.

Inventory existing counters without inventing availability. Delivered by 006:
`CopcScanStats` from `last_copc_scan()` — planned decodes (`size_hint` before
iteration), candidate rows, decoder-requested bytes and read calls during point
decoding. Not delivered: per-node chunk counts, revalidation reads, planning or
execution timing, and any memory measurement. Counters describe the layer that
produced them; a file's size is not bytes read during this query.

## Approach and alternatives

Proposed first workload is the accepted fixture v1 and three query shapes from its
`QUERIES` table: a selective box (Q1), a box that skips every child node (Q5 or the
0.25-short control) and the whole-source box. Their exact answers are already
hand-derived.

Fixture v1 is 10 points, so per-query time will almost certainly be fixed overhead
and timer noise. This assessment should decide, with a cost estimate, whether to
add a **seeded fixture v2**:
- Generate points with the existing `chacha8-grid-v1` generator and write them with
  copc-rs, as `tools::copc_fixture` does for v1.
- Up to about 10,000 points fits today's ceilings (≤ 1 MiB file, ≤ 10,000 rows,
  ≤ 1 MiB Arrow per scan), so no ceiling change is needed. Larger needs a separate
  ceiling decision.
- Expected answers need an independent oracle, e.g. decode with las 0.11 and filter
  in plain test code, because hand derivation doesn't scale.
- Confirm the writer produces a single-page hierarchy; `open_copc` rejects others.

The Arrow generator alone does not create a spatially indexed COPC workload. No
download or conversion is automatic.

For each query, compare full and selective modes on the same immutable source,
request, runtime/partition configuration and result contract. Proposed routine
budget: one clearly labeled warm-up plus five measured repetitions per case/mode,
inside the already accepted source/cap/batch ceilings. Finalize total wall/disk
limits here; if runs are effectively timer noise, report that rather than
increasing workload size or repetition counts without agreement.

Decide the build profile here. All 006 evidence used debug builds, which add
large constant factors; a release build of the runner is a new build cost to
measure against the envelope. Timing debug builds is acceptable only if labeled.

Use a monotonic timer (`std::time::Instant` in Rust) around the agreed operation.
Record whether setup/open/planning/decode/collect are included. Keep synthetic
fixture construction, compilation and optional independent reference generation
outside that query interval and report them separately. Do not include one mode's
setup while excluding the other's.

Memory choices need separate meaning. Final RSS is not peak RSS; process peak can
include runtime/dependencies and previous repetitions. If using an existing OS
process-level measurement facility (on this macOS machine, `/usr/bin/time -l`
reports a whole-process maximum resident set size), document its platform/units/
process boundary and availability before execution. Do not build an allocator profiler just to fill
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

Expect the fixed per-scan work 006 performs (revalidation, two copc-rs opens) to
dominate small cases; a selective scan can save decode work and still be no faster.
That would be a valid finding, not a defect to tune away.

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

## Open choices before assignment

1. **Workload size.** Fixture v1 only (fast, but timing is likely noise), or add a
   seeded fixture v2 of up to ~10,000 points within today's ceilings (recommended
   to assess; needs an independent oracle and a disk/time estimate first).
2. **Build profile.** Debug (no new build cost, labeled as such) or release
   (realistic constant factors, new build cost measured against the envelope).
3. **Memory.** Omit it, or record whole-process peak RSS with macOS
   `/usr/bin/time -l` and label it process-wide.

## Assumptions and handoff

This lesson was refreshed on 2026-12-18 against `main` at `9733807` (accepted
Sprint 006). Recheck APIs if the engine changes before its entry gate. It claims no
implementation, dependency installation, dataset generation, experiment or human
acceptance. [Resource/setup boundaries](README.md#resource-and-verification-envelope)
apply; resolve missing prerequisites before dependent code. Optional questions and
hints are assistance, not a compulsory solo attempt or examination.

**Label:** **Lesson 007a ready** — the stated outcome/evidence and limitations
are reviewed and explicitly accepted by the human. Passing checks alone does not
grant it. Stop at this lesson; later implementation needs its own instruction.

## Lesson 007a retrospective (Phase 3 — review)

**Not started.**
