# Lesson 007d — Interpret results and accept the local engine checkpoint

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-19T22:01:50Z

> **Sprint:** 007 · **Workstream:** [Bundle](README.md) · **Tier:** B
> **Phase:** 3 — accepted by the human on 2026-12-19 · **Handoff:** “Lesson 007d ready” — **granted 2026-12-19**

**Requires:** Explicit human acceptance of 007c (renumbered from 007b by the accepted 2026-12-19 split).
**Blocks:** Dependent lessons and final bundle acceptance until explicit task acceptance.
**Parent record:** [Bundle overview](README.md); [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md).
**Reference:** [Co-authoring](../../../.rules/coauthoring_protocol.mdc), [testing](../../../.rules/testing.mdc), [data](../../../.rules/pipeline_io.mdc).
**Planning branch:** `feature/003-exact-filtering` (human-approved multi-bundle planning exception).
**Working branch / merge target:** `feature/007-engine-checkpoint` → `main` (exists; created from `main` at `9733807`, Sprint 006 merged).
**Ownership:** The human approved this draft, with two edits, and delegated it to the agent on 2026-12-19 with a waived attempt. Teaching companion: [007d_walkthrough.md](007d_walkthrough.md).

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

Report home (human edit, 2026-12-19): **not** `docs/research/`, which holds
pre-project research on other open-source software. The report lives in a new
`docs/reports/` directory:
[`docs/reports/local_engine_checkpoint.md`](../../reports/local_engine_checkpoint.md). Choose one authoritative home for interpretation, link raw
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
candidates. **Spark and distributed orchestrators are a future task, explicitly
not included in this lesson** (human edit, 2026-12-19). Do not install or design
Spark, an orchestrator, Swift tooling or remote services as incidental handoff
work. Distributed aggregation later must combine appropriate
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
edge/distributed/hybrid execution, Spark and distributed orchestrators (future
task), publication and automatic next-sprint work.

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

**Implemented 2026-12-19 (agent, delegated). Accepted by the human on
2026-12-19,** together with the walkthrough and Sprint 007. The human:
- agreed the next direction (streaming decode, then autonomous edge, distributed
  and hybrid modes);
- asked for backlog items on Spark and distributed work, the query API and
  terminal client, real data, and a day-long performance study;
- asked for a hands-on guide, now [running_the_checks.md](running_the_checks.md). Teaching companion: [007d_walkthrough.md](007d_walkthrough.md).

**Delivered:**
- **Report:** [docs/reports/local_engine_checkpoint.md](../../reports/local_engine_checkpoint.md)
  covers question and answer, query path, workload, correctness, work and time,
  memory and disk, limits, reproduction, the extraction assessment ("not now",
  with triggers) and one next proposal (streaming decode).
- **New metric, at the human's request:** process disk reads, schema 2. See
  [ADR 0004 amendment 1](../../decisions/0004-engine-measurement-dataset.md#amendment-1--schema-2-adds-process-disk-reads-2026-12-19).

**Records audited:**
- runs `20261219T204057Z` (schema 1) and `20261219T211357Z` (schema 2);
- 192 of 192 observations `ok`, and 32 of 32 multiset checks `ok`;
- manifests carry both fixtures' SHA-256 and the release profile, with
  `git_dirty=true` on `5734316` and `31515aa`;
- no case is omitted, including the slower or noisy v1 cases and the run-2
  outlier.

**Verification** (`--locked --offline --jobs 2`, 2026-12-19):

| Check | Result |
|---|---|
| `cargo test --example engine_measurements` | 5 passed, including the new disk-read test |
| `cargo test --lib --examples` | 83 passed (75 + 5 + 1 + 2). **The first run reported 82 passed and 1 failed.** Output wasn't captured, so the test is unknown. 16 reruns all passed |
| clippy `--example engine_measurements --tests -D warnings`; rustfmt `--check` | Clean |
| Release sweep (schema 2) | Rebuild 44 s; 16 processes, exit 0 |

**Resources:**
- `target/` holds the release tree (~1.1 GiB) plus a rebuilt debug tree
  (~3.1 GiB). That's within the 6 GiB ceiling. 126 GiB free.
- The sprint-end `cargo clean` is suggested after acceptance.

**Differences from the draft:**
- The report home moved to `docs/reports/`, and Spark and distributed
  orchestrators are marked as future work (both human edits).
- The schema 2 metric and a second run were added at the human's request.
- No chart; the tables were enough.

**Open:** the one non-reproduced test failure. If it recurs, capture its output
and record it as a backlog item.

**Next:** the human reviews the report and decides on Sprint 007 acceptance and
on the proposed next direction. Nothing after 007 is assigned.
