# Project follow-ups

Created: 2026-11-10T15:55:25Z
Last updated: 2026-12-22T23:22:16Z

Deferred items from the project-rules review. Check the revisit triggers when
scoping new work; entries are not implementation authorization or scheduled jobs.
Update each item's status and link its agreed task or resolution when work begins.

## Backlog maintenance

Mark finished items `Complete` with a concise resolution and a link to the
relevant task, implementation, or decision. Do not delete them simply because
the work is finished. Keep recently completed items visible alongside active
items until a later backlog review.

Preserve unresolved parts explicitly. Implementation finished, human review
pending, and usefulness evaluation pending are distinct states; completing one
does not close the others. Keep remaining work visible in the item's status or
as a linked follow-up.

During backlog reviews, move older completed entries into a `Completed` section.
If that section becomes unwieldy, move its history into a linked yearly archive.
Create the section or archive when needed, retaining resolutions and links.

## Open and recently completed items

| Item | Status | Revisit trigger | Next bounded action |
|---|---|---|---|
| Repository intelligence | Callable map implemented; human review pending | Normal project navigation tasks | Use the file/callable map and context-efficiency guidance. Observe usefulness before adding a reference graph; token savings remain unmeasured. See tools/README.md and the implementation checkpoint below. |
| Index automation and storage | Pre-commit refresh implemented; human review pending | First commit with the tooling update | The hook generates from staged source and stages only repo-map.json. Watchers and CI remain separate decisions; new clones need explicit local hook setup. |
| Tool-specific rule loading | Deferred | Before using another agent/editor integration | Verify it reads root AGENTS.md and relevant topic rules. Add an entry point only if required, referencing the authoritative rules. |
| Verification tooling and CI | Deferred | When a component has meaningful code to verify | Select its formatter, linter, tests, and minimal CI checks using existing ecosystem tools. Do not standardize an unused language's stack in advance. |
| Additional navigation or token tools | Deferred | After a specific gap or repeated cost is observed | Evaluate one capability at a time; avoid overlapping memory systems and speculative agent orchestration. A repository MCP server is deferred; reconsider a query interface over the existing map if map size or repeated retrieval costs justify it. |
| Existing tracked datasets | Deferred; retained at accepted Sprint 1 closeout | Before reusing, modifying, deleting, or adopting legacy benchmark data | Inventory affected tracked fixtures/results and review retention or migration under the current data rule. No fixture approval, migration, deletion, untracking, or history rewrite is authorized by closeout. |
| Root changelog | Initial document established; human review pending | Current planning-document checkpoint | See [CHANGELOG.md](../../CHANGELOG.md). No historical backfill or release process was introduced. |
| Durable task records | Complete for the first bundle; format/location applied and human accepted Sprint 002 | When scoping another bundle | Continue the numbered docs/sprints/ format with retrospective and teaching companions as applicable. See [accepted Sprint 002](002_first_datafusion_query/README.md); no additional tracker was created. |
| Sprint 1 closeout and engine sequence | Complete; Sprint 1 and Sprint 002 explicitly accepted | Scope the next bounded sprint | Accepted [Sprint 1](spatial_edge_platform_sprint_1_v0.0.1.md) established the engine-first sequence; [Sprint 002](002_first_datafusion_query/README.md) now delivers the first in-memory SQL integration. Later milestones remain proposals requiring scoped assignments. |
| Legacy benchmark runtime footprint | Deferred by accepted checkpoint 1B; retain artifacts | Before reuse, modification, deletion, adoption, or when disk pressure requires a decision | Perform a focused read-only inventory of affected environments, caches, data, and evidence; agree on subsequent changes. No current footprint measurement, cleanup, package adoption, or benchmark rerun was performed. Tracked-data review remains separate. |
| Sprint 002 package and setup | Complete; Sprint 002 explicitly accepted by human on 2026-12-03 | Separate branch-integration instruction or Sprint 003 scoping | [Accepted closeout](002_first_datafusion_query/README.md#final-acceptance--2026-12-03) records the revision, six passing tests, working example, teaching companions, and retained linker/platform/storage limitations. No merge or future implementation is implied by acceptance. |
| Sprint 003 exact filtering and synthetic inputs | Complete; human accepted expanded Sprint 003 on 2026-12-09 | Review/integration instruction or next sprint kickoff | [Accepted 003 closeout](003_exact_filtering/README.md#final-acceptance--2026-12-09) retains 21-test/three-example evidence and limits. No merge or future implementation implied. |
| Seeded Rust point-cloud generator | Complete; human accepted 003d with Sprint 003 | New consumer, corpus version change or file-encoding requirement | [ADR 0002](../decisions/0002-seeded-point-cloud-fixture-generator.md) owns the accepted versioned design; [003d](003_exact_filtering/003d_seeded_fixture_generator.md) records implementation and acceptance. File encoding/COPC generation is not delivered by Arrow generation. |
| Sprint 004 local reader | Complete; human accepted 004c/final bundle 2026-12-11; integrated into local main | New source/format need or validation gap | [Final acceptance](004_local_reader/README.md#final-acceptance--2026-12-11) records integration and recheck: 34 library tests pass; 2 example tests pass serially, with the parallel helper issue tracked below. Reader limits remain. |
| Sprint 005 local-source SQL | Complete; all lessons/final bundle human-accepted 2026-12-14; on `main` at `7b14fd8` (observed 2026-12-15) | Human performs requested Git integration/branch preparation | [Accepted closeout](005_local_source_sql/README.md#final-acceptance--2026-12-14) retains 52 library + 3 example tests, six-example demos, independent oracle and source/resource limits. Git commands requested; no integration/branch deletion performed by the agent or Sprint 006 lesson assigned. |
| Sprint 006 selective COPC | Complete; human-accepted 2026-12-18; merged to `main` at `9733807` and branch deleted | New COPC source or scope need | [006 bundle](006_selective_copc/README.md): copc-rs 0.5.0 accepted ([ADR 0003](../decisions/0003-copc-rs-conservative-candidate-reader.md)); selective COPC provider (`open_copc`) on single-page fixture v1 only. |
| Sprint 007 engine checkpoint | Complete; human accepted 007a–007d and Sprint 007 on 2026-12-19 | Human merges `feature/007-engine-checkpoint` into `main` | [007 bundle](007_engine_checkpoint/README.md#final-acceptance--2026-12-19) and [checkpoint report](../reports/local_engine_checkpoint.md). Hands-on guide: [running the checks](007_engine_checkpoint/running_the_checks.md). |
| Sprint 008 streaming COPC decode | Drafted 2026-12-20 as [Sprint 008 — streaming, partitioned point scans](008_streaming_scans/README.md); 008a awaiting review | On branch `feature/008-streaming-copc-decode` | Human decisions 2026-12-20: COPC **and** LAS stream; octree-node partitions now; own COPC node reader on `laz =0.13.0` (ADR 0005 to supersede part of ADR 0003); 10M-point COPC and LAS fixtures with the same rows; memory bounds replace file-size caps; four lessons 008a–008d. Measured with ADR 0004 schema 3. |
| COPC multi-page hierarchies | Deferred 2026-12-19 after a human question in 007b | First real COPC source, any source above the 1 MiB ceiling, or a writer that emits child pages | `open_copc` rejects hierarchies with child pages (entries with point count −1). copc-rs 0.5.0's reader follows a child page by seeking the **file** to `entry.offset − root_hier_offset`, an offset relative to the hierarchy data rather than the file, which looks wrong (read in source, not tested). Next: check newer copc-rs releases, build a multi-page fixture by hand (the writer can't make one), reproduce, then fix upstream or fork under [ADR 0003](../decisions/0003-copc-rs-conservative-candidate-reader.md) and lift the guard. |
| LAS classification 12 and point flags | Deferred 2026-12-19 after a human question in 007b | Before adding any non-synthetic source or widening the point schema | The las crate (0.9 and 0.11) reads a raw class 12 as class 1 plus `is_overlap`, and won't write 12. In format 6–10, class 12 is reserved and overlap is a flag, so conforming files are unaffected. A non-conforming file would silently report class 1 instead of 12. The engine exposes only `classification`, so overlap, withheld, synthetic and key-point flags are also dropped. Decide whether to add flag columns and how to report the raw class; no reader change yet. |
| Edge, distributed and hybrid modes (incl. Spark and orchestrators) | Deferred by the human 2026-12-19; future sprints | After streaming decode (Sprint 008) is accepted | Human-agreed order: streaming decode → autonomous edge → distributed → hybrid. Goals: practise orchestration, data streaming, and running ML models onboard under constrained compute and memory. Spark and distributed orchestrators belong here and were explicitly excluded from Sprint 007. Likely prerequisites: a partitioned streaming scan (COPC octree nodes are natural partitions); DataFusion's partial/final aggregates, combining partial states such as sum and count; plan or task serialization; a coordinator; data locality. Evaluate existing DataFusion distribution projects before building one. Nothing installed or designed yet. |
| Long-duration performance study | Deferred by the human 2026-12-19 | After streaming decode, and before any performance claim beyond the 007 checkpoint | Run many sweeps across about a day (time-of-day and thermal effects, run-to-run variance), with enough repetitions for summary statistics. Separate cold and warm cache where possible without system changes, now that disk reads are measured (schema 2). Include real data once available. Size the disk, time and dataset budget first; the 007 runs show about 10% run-to-run spread. |
| Real point-cloud data evaluation | Deferred by the human 2026-12-19 | Once size caps are lifted (streaming decode) and the multi-page and class-12 items are resolved | Select one real COPC file with agreed provenance and licence, plus a download cost decision. Run the correctness and measurement protocol on it. Expect clustered data and multi-page hierarchies.  **2026-12-22:** the human restated the goal: a production-grade engine that reads real data as it is actually published. That means current LAS/COPC point formats (including colour, formats 7 and 8), multi-page hierarchies and flags. Sprint 008 adds streaming and check-before-allocate, but not these. |
| CRS transformations and spatial SQL functions | Deferred at human request on 2026-12-10 | Before extending native-coordinate SQL with EPSG conversion or ST_* operations | Scope a small function/CRS contract and evaluate existing Rust/DataFusion spatial machinery, especially SedonaDB, before custom UDFs. Check 2D/3D and vertical-datum semantics, unknown CRS/units, axis order, native dependencies, version compatibility and costs. See the source assessment below; no installation or integration authorized. |
| Survey-aware temporal slicing | Deferred at human request on 2026-12-10 | Before selecting newest/oldest/closest-to-X surveys from overlapping acquisitions | First define survey identity and the selection unit (whole survey, location/tile or individual point), time provenance and GPS-week/adjusted-standard-GPS interpretation, ties, missing times and overlap policy. Current four-column reader omits GPS time/source IDs; a scoped schema/metadata evolution and independent multi-survey fixture are prerequisites. No temporal filtering or indexing authorized. |
| Terminal SQL and container workflow | Deferred at human request 2026-12-11 | After the accepted local-source SQL reference, before adding an interactive engine interface | Scope an easy VSCode integrated-terminal SQL workflow with pgcli-like completion, highlighting, history and readable results. Evaluate reuse of DataFusion CLI machinery versus a PostgreSQL wire endpoint for actual pgcli compatibility; do not assume DataFusion speaks the PostgreSQL protocol. Evaluate Docker and Apple container/Containerization for packaging and local execution, including source mounts/read-only access, metadata visibility, resource limits, lifecycle and host/platform support. Start with one bounded CLI/packaging assessment; no shell, server, protocol or container implementation authorized. See source pointers below. **2026-12-19 (human):** also wanted: a query API, so that a Docker-hosted database of point cloud data can serve a pgcli-like terminal client. Recommended after streaming decode, and before the edge/distributed modes. |
| Engine compatibility and execution readiness | Deferred following human engine-practice/Zax question 2026-12-11 | Before expanding the eager reference to large sources or calling the engine complete | Assess deferred execution/streaming with blocking I/O off runtime workers, cancellation/backpressure, per-query and concurrent memory/spill budgets, and reproducible source identity. Define the supported DataFusion dialect/types/nulls/order/errors, namespaces/discovery/EXPLAIN, regression query corpus and chosen client/protocol tests. Evaluate SQLLogicTest reuse when the public SQL surface is scoped; do not add a framework now. See checkpoint below; no redesign/server/compatibility claim authorized by this entry. **2026-12-19:** COPC decoding inside `scan()` (during planning) also means planning twice decodes twice. The examples now execute the plan they built (007b), and moving decode into execution is part of this item, and is the next direction proposed by the [007d report](../reports/local_engine_checkpoint.md#10-next-bounded-direction-proposal). That change would also change the phase boundaries in [ADR 0004](../decisions/0004-engine-measurement-dataset.md).  **2026-12-22:** Sprint 008 fixes a per-partition buffer (default 2 batches of 1,024 rows). Future: derive buffer depth, batch size and partition count from one memory budget registered with DataFusion's memory pool, and consider morsel-style dynamic hand-out of octree nodes to handle skew (see [008a decision guide, appendix](008_streaming_scans/008a_decision_guide.md#appendix-how-production-engines-size-batches-buffers-and-parallelism)). |
| Reader example temporary names | Deferred; observed pre-integration 2026-12-11 | Before relying on parallel example tests or next touching their helper | Replace timestamp-only names in `examples/read_points/tests.rs` with collision-safe task-owned temporary creation. Parallel runs hit `AlreadyExists`; both tests pass serially. Preserve create-new/no-overwrite behavior and source cleanup ownership. See [004c addendum](004_local_reader/004c_reader_verification_and_handoff.md#human-acceptance-and-integration--2026-12-11). |
| Future language directories | Deferred | Before adding project Python or Swift source | Review the existing python/ and swift/ ignore rules and agree on the component layout before exposing intended source files to Git. |
| Logging framework and scrubber | Deferred | When diagnostic needs justify implementation | Scope the logging framework and automatic scrubber, including synthetic privacy checks. Define a separate access boundary if protected values must be inaccessible to the application. |

## Engine compatibility checkpoint — 2026-12-11

The human asked whether development follows normal SQL-engine practices and can
lead to familiar behavior such as Zax. The bounded primary-source check and
project assessment are recorded in the [005b walkthrough](005_local_source_sql/005b_walkthrough.md#how-this-fits-standard-sql-engine-practice).
The DataFusion provider/Arrow/relational reuse direction is sound. This is not a
promise of identical dialect/version behavior or client support. Zax SQL is also
DataFusion-backed but has its own source mapping, streaming and tested interfaces.

005b deliberately retains the accepted tiny eager loader as a correctness
reference. DataFusion's production guidance places row I/O in execution streams;
planning-time loading must be replaced before scaling this design. Keep that gate
visible alongside selective COPC work, rather than describing pruning alone as
production readiness. Client compatibility requires testing connection/session,
catalog/type discovery, parameter binding, result/null/error handling and
cancellation for the selected clients; a PostgreSQL wire endpoint alone is not
proof. Existing terminal/container follow-up remains the home for CLI/packaging.
No new installation, production architecture revision or external runtime trial
was performed during this source check.

## Deferred terminal/container source pointers — 2026-12-11

The requested experience is SQL from VSCode's terminal, similar to the human's
prior pgcli + Docker/PostgreSQL workflow. [pgcli](https://www.pgcli.com/) describes
a PostgreSQL client with completion and highlighting; using that client directly
would require an assessed compatible server interface. A similar interactive
experience may be smaller through native engine CLI reuse; neither is selected.

[Apple container](https://github.com/apple/container) runs Linux containers in
lightweight VMs on macOS and points to the supporting
[Containerization framework](https://github.com/apple/containerization). Evaluate
both alongside Docker when the interface is scoped. These are candidate tools,
not installed dependencies or a promise of image/network/mount compatibility.
The bounded source check read the official pgcli and Apple container pages only;
no runtime, image, download, server or trial was started.

## Deferred spatial SQL source check — 2026-12-10

The human asked whether an existing Rust SQL equivalent to PostGIS's ST_* suite
could be reused. [Apache SedonaDB](https://github.com/apache/sedona-db) is a Rust
engine built on Arrow/DataFusion. Its [SQL reference](https://sedona.apache.org/sedonadb/latest/reference/sql/)
lists spatial predicates, measurements, construction and aggregation functions,
and [ST_Transform](https://sedona.apache.org/sedonadb/latest/reference/sql/st_transform/)
accepts source/target CRS definitions, including EPSG identifiers. This is a
candidate for reuse assessment, not a selection or a claim of complete PostGIS
API/semantics coverage.

The [workspace manifest view inspected](https://github.com/apache/sedona-db/blob/main/Cargo.toml)
declares DataFusion 54.1.0 and GEOS/PROJ wrapper components; this project uses
DataFusion 56.0.0. Recheck a pinned release and its actual dependency graph before
any adoption. A Rust engine need not implement every spatial operation in pure
Rust. The bounded check read primary documentation/manifest only: no SedonaDB
installation, compilation, performance trial or interoperability test occurred.
Future assessment must settle required functions, geometry representation, XYZ/
vertical behavior and CRS correctness rather than assuming matching function
names imply compatibility. This does not expand Sprint 004 or supersede ADR 0001.

## Repository intelligence evaluation

Reviewed on 2026-11-10. This checkpoint covers repository inspection, upstream
documentation, and Codeix's language-feature declarations; neither indexer was
installed or executed. It does not establish local correctness or efficiency gains.

The current reusable Rust library remains the small `add` scaffold. Other Rust
files under its package include historical learning notes. Keep those distinct
from engine implementation when selecting a representative navigation task.

| Option | Relevant documented capability | Limitation or adoption cost |
|---|---|---|
| Existing ripgrep and direct inspection | Available now and reads the current working tree directly | Text matches do not establish compiler-resolved references. |
| [Codeindex](https://github.com/maxgfr/codeindex) | Rust/Python parsing, import/call navigation, explicit freshness checks, and scoped exclusions | Swift uses regex fallback; SQL-aware navigation is not established. Its JavaScript toolchain would need a runtime check and installation-cost review. |
| [Codeix](https://github.com/montanetech/codeix) | Portable JSONL index, MCP queries, change watching, and a documented standalone-binary distribution | Its documented language table and [Cargo features](https://github.com/montanetech/codeix/blob/main/Cargo.toml) include Rust/Python but do not list Swift or SQL. Generated text entries can duplicate comments and string literals. |

Retain ordinary search as the baseline. No current evidence requires adopting an
indexer. Codeindex is a candidate for richer structural navigation; Codeix is a
candidate when a portable map is the primary need. Neither is a verified solution
for all planned project languages.

The human's priority order is reduced repeated reading and context/token use,
then a portable repository map, then navigation precision. Tool evaluation should
therefore assess total retrieval overhead, not rank products by feature count.

First agree on retrieval discipline in the root instructions: reuse already-read
context while current, use compact maps and bounded searches to locate material,
expand only when needed for a complete answer, and preserve useful checkpoints.
This behavior is now recorded in the root instructions with compact-map usage.

Before any trial, agree on three representative retrieval questions, a pinned
version, installation location and estimated costs, and output storage. Compare
context supplied, repeated file reads, retrieval round trips, and answer quality.
Use actual token usage only if available; byte or character counts are proxies
and must be labeled as such. Exclude
coursework, legacy benchmarks, datasets, environments, and secrets from project
indexing. Check edits to uncommitted source, missed/ambiguous references, exclusion
behavior, and whether results are more useful than direct search. Token savings
and installation footprint remain unmeasured.

Keep trial outputs local. Watchers, hooks, CI, and persistent MCP registration
remain separate decisions. The goal is one useful capability, not installing
both products or the rest of the previously suggested tool stack.

## Deterministic map implementation

The human delegated the initial file map and subsequently requested callable
locations across Python, Rust, Swift, and SQL, plus automatic commit-time refresh.
The human approved an isolated parser environment and automatic staging of only
the map generated from staged files.

[tools/README.md](../../tools/README.md) is the authoritative setup and usage guide.
The parser set is declared in tools/pyproject.toml and tools/uv.lock; the ignored
local environment occupies approximately 18 MB. No external indexer, LLM-assisted
summaries, reference graph, watcher, or CI setup was introduced.

Fifteen tests passed, covering four-language extraction, explicit parse warnings,
working-tree freshness and exclusions, and the real pre-commit hook in isolated
repositories. Hook tests cover partial staging, staged ignore files and generator
modules, preservation of unstaged map edits, and failure without the environment.
Only temporary test repositories received test commits; this project has not been
staged or committed by the agent.

Human review remains pending. Usefulness and token savings remain unmeasured;
evaluate them during normal tasks before adding more retrieval infrastructure.

## Governing guidance

- [Root agent instructions](../../AGENTS.md) and the [rule index](../../.rules/rules.mdc).
- [Dependencies](../../.rules/dependencies.mdc) for tool evaluation and installation.
- [Data and artifacts](../../.rules/pipeline_io.mdc) for data preservation and migration.
- [Changelog](../../.rules/changelog.mdc) and [logging and errors](../../.rules/logging_and_errors.mdc).
