# Sprint 1 — research closeout and the point-cloud engine sequence

Created: Unknown (original local creation time was not recorded; first tracked on 2026-10-30T22:02:19Z)

Last updated: 2026-12-10T16:23:08Z

**Status:** Closed with explicit human acceptance on 2026-12-02; historical-tooling inventory deferred.

**Current assignment:** 004a/004b are human-accepted. The human approved/delegated [004c](004_local_reader/004c_reader_verification_and_handoff.md); its metadata/path checks, explicit local-file demo and teaching companion are complete. All 34 library and two reader-example tests pass; completed 004c/final Sprint 004 acceptance remains pending. EPSG/ST_* and survey-time requests are deferred in the backlog. No dependent implementation is assigned.

**First project objective:** A Rust point-cloud SQL query engine using Apache DataFusion.

**Scheduling:** Capability-sized sprints; no calendar duration or deadline has been agreed.

**Version:** The filename is historical; this plan does not assign a package version or release tag.

## 1. Purpose and current state

Build a small, understandable query engine that demonstrates professional engineering
and becomes reusable in later edge, distributed, and hybrid experiments. Learning,
portfolio quality, correctness, and downstream usefulness justify this work. Existing
OSS implementations are references and potential dependencies; proving a market gap
or beating them is not an entry requirement.

The [architecture rule](../../.rules/architecture.mdc) is authoritative for project
boundaries. [ADR 0001](../decisions/0001-prioritize-selective-copc-sql.md) records
the earlier research direction; its historical baseline and gap-oriented revisit
language do not make legacy tooling or a novelty claim prerequisites for this sequence.
Any consequential change to an accepted architectural decision needs its own scoped
ADR under the [decision rule](../../.rules/documentation_decisions.mdc).

What exists and what does not:

- At the research-closeout baseline the package contained Cargo’s `add` scaffold.
  Accepted Sprint 002/003 now deliver in-memory SQL aggregates, inclusive XYZ/class
  filtering and a seeded Arrow generator. 004b adds a bounded LAS reader with
  in-memory decoding tests; 004c adds checked file/metadata handoff and an explicit
  local demo, with final human acceptance pending. A SQL file provider, spatial pruning, point-summary API and later
  operating modes remain unimplemented.
- The [ecosystem review](../research/1-point-cloud-rust-ecosystem-review.md),
  [query landscape](../research/point-cloud-query-landscape.md), and
  [retrospective](../research/sprint-1-retrospective.md) preserve earlier work.
- Earlier PDAL/DuckDB results are recorded experiments. They do not establish
  DataFusion integration, independent reproduction, or human acceptance. They were
  not rerun for this planning rewrite.
- `benchmarks/` is noncanonical historical material. Its packages, environments,
  fixtures, runners, and setup steps are not requirements for new project work.
- The colocated Rust coursework has its own instructions. Do not edit, move, or
  promote exercises into the project as part of this sprint.

**This rewrite replaces the previous oversized active plan, not the historical
experiment.** The full previous sprint text, including its embedded original
specification, remains in Git at context revision
`c19bdea48d10789d1ae4006c00dfcad593d50590`:

```text
git show c19bdea48d10789d1ae4006c00dfcad593d50590:sprints/spatial_edge_platform_sprint_1_v0.0.1.md
```

That reference identifies the pre-rewrite document, not an implementation commit
for this revision. Nothing in the retrospective or benchmark evidence is rewritten.

## 2. One engine, three later operating modes

The user-provided screenshot, `Screenshot 2026-11-05 at 10.19.06.png`, was reviewed
on 2026-11-10. It illustrates one virtual laboratory on a laptop, with three modes:

| Mode | Role of the later query engine | Eventual evidence |
|---|---|---|
| Distributed — cooperation | Coordinated workers query assigned point-cloud partitions and combine results. | Compare the combined answer with one equivalent local query. |
| Edge — autonomy | A node can query its local data and produce a useful result without central availability. | Demonstrate local operation while coordination/connectivity is unavailable. |
| Hybrid — cooperation plus autonomy | Nodes retain local processing while a central component requests and combines selected results. | Show local operation continuing and coordinated results agreeing with a reference. |

Spark appears in the picture as an example coordinator. It is **not a selected
project dependency**. Runtime, transport, coordinator, resource simulation, and
failure contracts will be chosen when those experiments are scoped. Multiple
local processes can investigate behavior but do not prove real device or network
performance. The engine comes first; this sprint installs none of that infrastructure.

Keep the engine in this repository now. Reconsider a separate repository at a
stable engine handoff before downstream integration, rather than splitting it during
research. Python and Swift remain later consumers where a concrete task needs them.

## 3. Sprint 1: close the research pass and agree on the first query

**One reviewable outcome:** an accepted, small first-query assignment grounded in
understood evidence, with historical-tooling disposition visible. No engine code.

Work through **one checkpoint at a time**. Planning all checkpoints does not authorize
executing every one in a single session. If a checkpoint reveals a new investigation
or supporting component, defer it rather than expanding the assignment silently.

| Checkpoint | Human responsibility | Agent assistance | Completion evidence |
|---|---|---|---|
| 1A — understand the useful evidence | Explain one small fixture selection and the meaning/limits of one recorded comparison. | Point to existing sources, explain unfamiliar concepts, review the explanation. No benchmark rerun. | Human explanation or a concise agreed summary linked in the checkpoint log; gaps remain explicit. |
| 1B — decide historical-tooling disposition | Review an inventory and decide which retention/cleanup questions remain deferred. | Prepare a read-only inventory only when this checkpoint is agreed; distinguish tracked evidence, generated data, environments and caches. | Inventory/decision in this record. No deletion, movement, untracking, reinstallation or history rewrite. |
| 1C — agree on the first engine query | Review the small proposed contract below and approve or revise the bounded Sprint 2 assignment. | Explain DataFusion/Arrow responsibilities and identify the package/dependency questions to resolve at Sprint 2 kickoff. | Agreed input, result, verification, ownership and resource boundaries; unresolved items named. |
| 1D — review and close | Confirm understanding and acceptance, consulting documents and code as needed. | Review the actual artifacts and record remaining findings. | Explicit human acceptance or a bounded follow-up. Passing tests or generated prose is not acceptance. |

The walkthrough is open-book and proportionate. You do not need to learn or adopt
the entire legacy benchmark toolchain to close Sprint 1; identify what the evidence
supports and what remains outside the project.

### First-query proposal to review at 1C

The proposed first executable outcome is one local SQL aggregate over a handful of
synthetic points generated in test/example code:

```sql
SELECT COUNT(*) AS point_count, AVG(z) AS mean_z
FROM points;
```

- The initial table has numeric Cartesian `x`, `y`, and `z` coordinates. Use a
  declared synthetic frame with known axis units; add no geographic transformation.
- Preserve duplicates. Empty input produces count zero and null mean Z.
- Use DataFusion for SQL planning and aggregation and Arrow for table batches.
  Do not implement a SQL parser, custom aggregate engine, or a mandatory `Point3D`
  conversion layer simply to reach this query.
- Verify against hand-calculated answers, including empty input and duplicates;
  explain any floating-point tolerance. Spatial/class filters follow in Sprint 3.
- No file reader, database service, network source, CLI framework, Python binding,
  Swift client, or large dataset is needed for this first outcome.

This is a **proposal**, not an API/package decision or installation authorization.
At Sprint 2 kickoff, agree where the Rust component belongs, compatible dependency
versions, manifest changes, and expected build/cache costs before installing anything.
Use Cargo for Rust; do not revive the old conda environment as an engine prerequisite.

### Data and historical evidence boundaries

Autzen was an externally downloaded airborne survey of Autzen Stadium and the
surrounding University of Oregon campus in Eugene, Oregon. `boundaries` was a
14-point synthetic fixture authored locally, not a downloaded survey. The
[historical manifest](../../benchmarks/pointcloud/datasets.json) records their origins.
Acknowledging that history does not authorize another download or ongoing dataset use.

Keep all current local artifacts for now, as previously requested. The inventory
checkpoint may identify these categories without removing anything:

- `.env/` and `.duckdb-env/`: related legacy runtime environments.
- `.tools/`: bootstrap tools, package caches, and the SQL extension.
- `data/`: downloaded source data and generated fixture binaries.
- `runs/` and `research-cache/`: recorded outputs and source snapshots.
- Tracked benchmark fixtures/results: a separate migration question, not incidental
  cleanup. The [backlog](backlog.md) preserves that unresolved policy issue.

Protect the retrospective and original evidence. Do not copy tracked legacy data
into new canonical locations as a workaround. New datasets and generated fixture
files belong outside Git under the [data rule](../../.rules/pipeline_io.mdc), with
agreed provenance, locations, retention and costs. Code-based fixture generation
can be versioned. A specific dataset choice and acquisition authorization must
precede future downloads.

### Sprint 1 acceptance

- [x] Human can distinguish the project goal, existing Rust scaffold, and legacy experiments.
- [x] One recorded query/result and its limitations have been discussed; no novelty requirement remains.
- [x] Data origins and future acquisition boundaries are understood.
- [x] Historical-tooling inventory/disposition is reviewed, or explicitly deferred with a revisit trigger.
- [x] A bounded first-query assignment is agreed without authorizing later sprints.
- [x] Human review and acceptance are explicitly recorded; no remaining concern is silently closed.

Accepted in the 2026-12-02 closeout discussion. Preserve the historical evidence
and local environments/caches; do not maintain them as engine prerequisites.
Revisit inventory before reusing, modifying, deleting, or adopting legacy tooling
or data, or when disk pressure requires a decision. Tracked benchmark data remains
a separately scoped review; this acceptance does not approve its migration or
retroactively approve fixtures under the later synthetic-fixture exception.

No engine dependency installation, dataset acquisition, benchmark execution, cleanup,
repository extraction, release, staging or commit is part of Sprint 1 closeout.

## 4. Proposed sequential sprints after closeout

These are **candidate capability milestones**, not calendar promises or implementation
authorization. The original plan scoped one next bundle at a time. On 2026-12-09,
the human explicitly requested the next handful (004–007) as comprehensive drafts;
that planning amendment below permits those documents now. Each actual execution
still waits for prerequisite/task acceptance and its own instruction. No placeholder
operational crates/directories or later-mode implementation is authorized.

| Sprint | One principal outcome | Relevant verification and stopping point |
|---|---|---|
| 2 — first local SQL result | Execute the aggregate above over a small generated in-memory Arrow table through DataFusion. | Hand-calculated aggregate, duplicates and empty result; explain the path from points to result. Stop before filtering or files. |
| 3 — exact spatial/attribute query | Add inclusive XYZ bounds and one classification predicate over generated in-memory data. | Inside/outside/face points, duplicates and empty selections; exact counts and documented mean tolerance. Stop before readers or indexes. |
| 4 — one point-cloud reader boundary | Use a suitable existing reader to decode one agreed small local source into bounded Arrow batches while retaining coordinate metadata. | Verify decoded coordinates, attributes, scale/offset, CRS/units, and one relevant failure case. Agree on format/fixture and reader costs first; COPC is the intended indexed target, not a reason to build a parser. No SQL-provider integration yet. |
| 5 — SQL over a local point-cloud source | Connect the accepted reader boundary to DataFusion for the same small query, initially with a full scan. | Compare with the fixture/reference answer; verify required columns and errors. Resolve reader/Send compatibility within a separately bounded assignment if needed. Stop before pruning. |
| 6 — selective COPC reads | Reuse an existing COPC hierarchy to skip irrelevant candidates while preserving exact query results. | Compare with the accepted full-scan result, especially boundaries. Keep residual filters unless exact filtering is guaranteed. Do not implement a new spatial index. |
| 7 — measured engine checkpoint | Record interpretable local execution measurements and a short reproducible engine demonstration. | Separate correctness, wall time, memory and available I/O counters. Report unavailable metrics and losing cases. No new benchmark framework; agree on workload/tool costs first. Review possible repository extraction here, without assuming it is necessary. |
| 8 — autonomous edge mode | Run the accepted query/reduction locally in one worker under one agreed resource or connectivity constraint. | Demonstrate useful local output without a coordinator. A process simulation does not establish hardware performance. Stop before retries, fleet management or multiple constraints. |
| 9 — distributed mode | Coordinate two local workers over distinct partitions and combine one query's results. | Compare with the same query over the union; combine counts/sums correctly rather than averaging averages. Handle a worker failure explicitly. No general distributed query planner or Spark adoption by default. |
| 10 — hybrid mode | Reuse autonomous and coordinated modes together for one query/reduction workload. | Demonstrate local operation during one agreed coordination interruption and a defined return to cooperation; specify duplicate/missing-result semantics before implementation. Stop before general orchestration or additional workloads. |

Before each kickoff, turn its row into one independently reviewable assignment with
human/agent ownership, concrete files, interfaces, exclusions, costs, tests and a
stopping point. If a row is too large after inspection, split it again. Resolve
one blocker before starting the next capability; do not carry hidden infrastructure
work into the same sprint.

Remote object storage, Python interoperability, Swift visualization, architectural
feature classification, weather streams, and richer failure/recovery experiments
are later workstreams. Their inclusion in the platform vision does not put them in
these initial engine assignments.

### Roadmap clarification — 2026-12-03

The human reaffirmed slow, engine-first progression while Sprint 002c is being
worked on in a separate thread. This clarification records priorities and future
interests; it does not establish Sprint 002 acceptance, authorize implementation,
or accept every candidate sprint above as a detailed assignment.

**Planning branch / merge target:** `feature/engine-roadmap` → `main`, in an
isolated worktree based on local `main`. This updates the existing parent roadmap,
not a new sprint bundle; future bundles retain their own branch across planning
and implementation. The concurrent Sprint 002 working tree is outside this edit.

#### Near-term emphasis

Build the general point-cloud query capability before selecting a specialized
application. Here, general means reusable across point-cloud questions, not an
immediate commitment to arbitrary formats, user-submitted SQL, or a universal
processing framework. Preserve native coordinates and metadata as already agreed.

The proposed first batch remains 003–005: exact in-memory spatial/classification
filtering, one independently verified local reader, then SQL over that local
source using a full scan. The proposed second batch remains 006–007: conservative
COPC candidate pruning with exact results, then a measured engine checkpoint.
At that clarification, full future lesson bundles were not assigned. The later
2026-12-09 request below authorizes 004–007 drafting only. Confirm actual execution
scopes after their prerequisites are accepted and split feasibility blockers.

At Sprint 003 kickoff, a proposed lesson split is contract and fixture, filtered
query implementation, then verification and explanation. Its contract should
resolve inclusive bounds, classification representation, invalid bounds, missing
values, duplicates, empty selections, and batch independence before implementation.
These are planning questions, not newly accepted API decisions.

#### Future workloads and devices

Retain all three interests as future workstreams:

- Terrain/elevation summaries within a selected area.
- Object or vegetation classification and model inference. Decide separately
  whether future model work includes training; no model/runtime is selected.
- Weather data, including asynchronous streaming and processing under resource
  constraints. This broadens the eventual platform beyond point clouds, but does
  not add streaming or weather support to the current query-engine assignments.

Begin simulated edge execution on one Mac using several local worker processes.
Later device interests include an iPhone, Apple Watch, iPad, and possibly a work
laptop. These are exploration targets, not promised equivalent worker roles.
Evaluate each device's execution, connectivity, resource, and platform constraints
when its experiment is scoped. Local process simulations do not establish behavior
on those devices or across real networks.

Introduce orchestration after a useful local workload exists. Preserve the
candidate progression through autonomous, coordinated, and hybrid behavior;
choose the exact orchestration insertion point at that checkpoint. Dagster,
Airflow, and Kubernetes remain learning interests, with no installation or stack
selection authorized. Workflow orchestration and container scheduling are distinct
boundaries to investigate separately.

A future Swift client remains part of the platform direction. A bounded local
client could be considered once a useful operation and stable interface exist;
completion of distributed execution is not an assumed prerequisite. Transport,
bindings, UI scope, and device roles remain undecided.

**Historical next action at the 2026-12-03 clarification:** review the then-draft
Sprint 003. It has since been implemented and accepted. The current planning
assignment is the 004–007 amendment below; model inference, weather, orchestration
and device integration remain outside these engine bundles.

### Planning amendment — 2026-12-09

The human explicitly accepted expanded Sprint 003 and requested the next handful
of task bundles with substantially deeper teaching material for personal attempts.
The bounded draft set is:

| Draft | One outcome | First human action |
|---|---|---|
| [004 — Local reader](004_local_reader/README.md) | One independently verified native-coordinate reader boundary | Review 004a’s decoder/fixture/metadata assessment. |
| [005 — Local-source SQL](005_local_source_sql/README.md) | Exact fixed SQL over that source, initially full scan | Reconcile draft 005a with accepted actual 004. |
| [006 — Selective COPC](006_selective_copc/README.md) | Conservative candidates with exact residual results | Resolve valid reader/COPC fixture/observability gate in 006a after accepted 005. |
| [007 — Engine checkpoint](007_engine_checkpoint/README.md) | Small interpretable correctness/work/time report | Accept a bounded measurement protocol after accepted 006. |

The human approved “Use current branch for planning” after being shown the normal
one-branch-per-bundle rule. **Planning exception:** retain these drafts and 003
acceptance records on `feature/003-exact-filtering`. Integration/commits are still
separate instructions. Planned execution branches, each from `main` after accepted
prerequisite/planning integration: `feature/004-local-reader`,
`feature/005-local-source-sql`, `feature/006-selective-copc`,
`feature/007-engine-checkpoint`. No new branch or worktree was created for drafting.
This exception does not change the normal branch convention for future work.

Human implementation remains the default; explicit delegation of an individual
task remains available. Draft lessons now include specific reading paths, conceptual
representation/ownership/control-flow explanations, worked independent examples,
trade-offs, partial sketches, staged implementation and progressively stronger
hints/common failure clues. This preparation precedes a human attempt; it is not
replaced by an agent’s post-implementation walkthrough. No mandatory solo attempt
or closed-book examination is introduced.

Planning context: `d05055fdd96f62f936abc415759061b62d869af6`, with later uncommitted
acceptance/draft/guidance changes. Current source/manifests, accepted 003 evidence,
reader primary-documentation pointers and installed DataFusion 56.0.0 provider
source were inspected. New reader/API signatures, fixture routes and setup costs
remain explicit first-lesson gates; no reader was installed, file generated,
source implemented, benchmark run or Cargo check rerun by this planning pass.
Later drafts are conditional on actual predecessor delivery, not promises that
future architecture/API details have already been accepted.

Draft verification on 2026-12-09: 17 new documents (four overviews, 13 lessons).
An inline check passed 276 local file links and 26 heading/explicit anchors across
26 maintained/draft documents, all required lesson sections/Not started retrospectives,
and table column widths. Links inside illustrative code-fenced templates were
excluded from file-target validation. Narrow ignore checks confirmed intended
bundle documents are visible while unrelated local artifacts in all four bundles
remain ignored. `git diff --check` passed. The working-tree repository map was
refreshed with `tools/.venv/bin/python tools/repo_map.py` and its `--check` passed.
No Rust/Cargo manifests, implementation sources, datasets or coursework changed;
no runtime tests, installations or benchmarks were run for this planning pass.

## 5. Checkpoint log

| Date | Checkpoint | Outcome / remaining work |
|---|---|---|
| 2026-12-09 | Sprint 003 accepted; 004–007 drafting assigned | Accepted generator/filtering handoff; comprehensive human-attempt drafts on the explicitly approved current planning branch. No future implementation/integration authorized. |
| 2026-10-30 | Historical agent-led research/baseline | See linked research and retrospective. Evidence exists; human understanding/acceptance was not certified. |
| 2026-11-02 | Scope clarification | Engine learning/portfolio value affirmed without an OSS-gap prerequisite. Research closeout selected; local artifacts retained pending an inventory-only task. |
| 2026-11-10 | Rules-aligned plan rewrite | Sprint 1 bounded to closeout; later capabilities separated into provisional sprints. Screenshot interpreted as operating modes, not tool selection. Document review and 1A agreement pending. |
| 2026-12-02 | 1A accepted | Human explicitly accepted the walkthrough: synthetic narrow bounds select six points with Z sum 10 and mean 10/6; the recorded Autzen comparison establishes selected PDAL behavior, not future Rust performance or general scaling. |
| 2026-12-02 | 1B accepted | Human agreed to retain artifacts and defer a fresh inventory until reuse, modification, cleanup, adoption, or disk pressure. No inventory, deletion, or benchmark rerun was performed. |
| 2026-12-02 | 1C accepted | Human accepted the bounded in-memory COUNT/AVG assignment, human implementation ownership, and setup/cost decisions in 002a. Detailed planning is delegated; installation and engine implementation are not. See [Sprint 002](002_first_datafusion_query/README.md). |
| 2026-12-02 | 1D accepted; sprint closed | Human explicitly stated, “I accept sprint 1 as closed. Let's proceed.” The next action is drafting and reviewing Sprint 002; deferred legacy work remains open. |

**Rewrite verification:** current rules, backlog, ADR/research context, screenshot,
repository map freshness and current Rust scaffold inspected. Document links, scope
and diff checked at handoff. No engine, benchmark, network or package-installation
checks were run; the local Beacon recall only queried reviewed memory with uploads off.
No human checkpoint or future implementation was marked complete by that rewrite.
The later human acceptance is recorded separately above.

## 27. AI coding-agent contract for Sprint 1

Use the [co-authoring protocol](../../.rules/coauthoring_protocol.mdc) for the actual
rules; this section records the assignment boundary rather than a parallel policy.

- This request delegates **the planning-document rewrite**, not engine implementation.
  The human remains the default implementer of later project assignments.
- Before a new assignment, agree on its one outcome, files, ownership, important
  contracts, verification, resource limits and stopping point.
- The agent provides investigation, explanations and sketches for human work.
  Review does not authorize fixes; edits need explicit delegation.
- Unexpected dependencies, environments, supporting components, experiments or
  material costs pause the affected assignment for a scope discussion.
- Keep implementation finished, checks passed, human review pending, and human
  acceptance distinct. Review is open-book and conversational, not memorization.
- Do not modify coursework, legacy benchmarks, datasets or retained evidence while
  implementing a planning task. Do not create infrastructure to represent the roadmap.
- Stop at the agreed checkpoint; proposing the next sprint does not authorize it.
