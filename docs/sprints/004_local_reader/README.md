# Sprint 004 — One local point-cloud reader

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-11T15:21:11Z

> **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 3 — closed · **Status:** All lessons and final Sprint 004 human-accepted 2026-12-11; integrated locally
> **Planning branch:** `feature/003-exact-filtering` · **Merge target:** `main`
> **Working execution branch:** `feature/004-local-reader`

## North star

Decode one agreed tiny local point-cloud source into bounded Arrow batches, preserving coordinate meaning before adding SQL integration.

This is one of the 004–007 drafts explicitly requested after the human accepted
Sprint 003 on 2026-12-09. The human approved keeping this multi-bundle planning
pass on the current branch as an exception to the normal one-branch-per-bundle
workflow. At 004a kickoff the human had created `feature/004-local-reader`; its
HEAD and merge-base with `main` were both `531cd30796fad09fb8de53dc14b2099ff9bc4996`.
Continue this execution branch for the bundle. The agent made no commit or merge.

Design references: [platform roadmap](../spatial_edge_platform_sprint_1_v0.0.1.md),
[architecture](../../../.rules/architecture.mdc),
[co-authoring](../../../.rules/coauthoring_protocol.mdc),
[task-document format](../../../.rules/task_documents.mdc).

## Why this workstream exists

The current generator starts with already decoded values. The next useful step
is interpreting one small local point-cloud source correctly, before SQL planning
or spatial pruning can obscure decoding mistakes. A reliable reader boundary is
the common foundation for later analytical queries and clients.

Inspected planning baseline: `d05055fdd96f62f936abc415759061b62d869af6`. It contains the accepted in-memory
filtering query and versioned Arrow generator, not this future capability. Its
21-test/three-example evidence lives in
[003d](../003_exact_filtering/003d_seeded_fixture_generator.md); no Cargo check was
rerun or attributed to future code during drafting. Later bundles must revalidate
the actual preceding implementation rather than assume these proposed paths/APIs
were delivered. No dates, sprint durations or deadlines are promised.

## Context primer and how to attempt the lessons

Start with row-versus-column representation, integer scale/offset decoding,
owned-versus-borrowed memory, `Result<Option<T>>` and clean EOF. You should be able
to calculate `raw * scale + offset` on each axis and explain why an Arrow array
must outlive a reused reader buffer. The lesson explicitly links current generator
and query functions, then gives a five-row table with independent answers.

The recommended first exercise is **plain LAS before COPC**, subject to 004a's
source/cost assessment. That deliberately narrows decoder/metadata learning.
COPC remains the indexed target; adopting it later is explicit work in 006, not
an implied capability of this reader. A valid zero-point file differs from an
empty byte vector; duplicate coordinates differ from duplicate file reads.

Human implementation is the default. Before starting a lesson, read its context
walkthrough, calculate its worked example, inspect the actual prerequisite APIs,
and identify its single stopping point. The staged route and hints are available
as needed; you do not need a compulsory unaided attempt. Ask the agent for a hint,
concept explanation or review without delegating the implementation. An explicit
request can delegate that lesson only, with the required teaching companion; no
empty post-implementation walkthroughs are created in advance.

## Sequencing

**Hard entry gate:** Accepted Sprint 003; review and explicitly assign 004a. Acceptance of 004a gates its implementation lessons.

Work in order: **004a → 004b → 004c**. Each lesson is an independently reviewable assignment;
its human acceptance gates the next. All four future drafts may be read now, but
that is planning, not authorization to execute them together. Refresh downstream
choices when reader/API/fixture feasibility changes. Split a newly discovered
supporting component instead of silently expanding a lesson.

## Lesson index

| ID | Topic | Tier | Status |
|---|---|---|---|
| 004a | [Reader, fixture and coordinate contract](004a_reader_and_fixture_contract.md) | A | Human-accepted 2026-12-09 |
| 004b | [Owned bounded Arrow decoding](004b_bounded_arrow_reader.md) | B | Human-accepted 2026-12-10 |
| 004c | [Metadata, errors and local-file handoff](004c_reader_verification_and_handoff.md) | B | Human-accepted 2026-12-11; see final acceptance below |

004a and 004b are accepted. The reader delivers las-rs 0.11.2 bounded column
reads, preserved metadata and a raw-header preflight.
[004c evidence](004c_reader_verification_and_handoff.md#lesson-004c-retrospective-phase-3--review)
and its [walkthrough](004c_walkthrough.md) add metadata/path/error checks and
an explicit local fixture writer/reader demonstration: 2/2/1 batches, unchanged
source and honest truncated-scan failure. Reader unit tests now live in
`src/reader/tests.rs`. No SQL provider, EPSG conversion or temporal slicing is added.

## Accepted reader decisions and remaining gates

| Decision | Accepted boundary / remaining evidence |
|---|---|
| Decoder/format | las-rs 0.11.2 without default/compression features, LAS 1.4 format 6; no custom parser. |
| Source | Original five-record encoded fixture <= 1 MiB; in-memory/task-owned temp unit data, unique ignored raw run for optional local demo. No survey download. |
| Coordinates | Decode once; preserve scale/offset and honest known/unknown CRS/units. A fixture recipe's declared metre frame is distinct from in-file evidence. |
| Batch/API | One synchronous reader, owned four-field Arrow output; supported requests 1..=1024 rows, implemented in 004b. Reject zero/over-budget requests explicitly. |
| Errors | Distinguish clean EOF, unsupported source, corrupt/decode failure and invalid request; terminal post-read failure implemented in 004b. |

The five-row arithmetic and fixture recipe have one home in
[004a](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic).
No metadata parser/CRS authority is presumed from a filename or scale value.

Concrete file/module names in lessons are proposals. Finalize them at the first
assessment and update dependent drafts. Syntactic examples/pseudocode are partial
scaffolds, not compiler-checked patches or guaranteed third-party signatures.
Source claims identify the inspected release; current online docs are reading
pointers and must be pinned/rechecked before use.

## Resource and verification envelope

The original drafting pass was documentation only. The human subsequently
accepted 004a's concrete setup and delegated 004b implementation, dependency fetch
and verification. Actual versions/features, cache/target locations, disk observations
and setup costs are recorded in 004b. The human subsequently accepted 004b and
approved/delegated 004c on 2026-12-10. Its executed costs/evidence are recorded
in 004c; no later implementation is authorized.
Retain the prior proposed starting allowance of 12 GiB free, two build jobs,
stop below 3 GiB observed free, and ceilings of 6 GiB additional target growth
and 2 GiB cache expansion unless a separately agreed need changes them. Available
space does not justify expanding the task. These are disk checks, not RAM limits.

Use the existing Cargo cache and `rust/spatial-core/target`; no duplicate build
tree or environment by default. If a required package is not cached, stop that
setup step for a concrete cost/access decision instead of silently retrying online.
Future fixture files stay ignored and use the agreed temporary/unique-run layout;
version code recipes and small human-readable metadata. Protect retained input
from overwrite. Any real source requires explicit asset/provenance agreement.

After an implementation lesson is assigned, the routine baseline check is:

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2
```

This command may compile/write artifacts and is **not** an instruction to run
future tests during planning. Add only the actual new/affected example targets
to `cargo run` and scoped Clippy; use explicit changed Rust files for rustfmt so
historical learning binaries are not swept into the task. Dependency setup may
need one accepted offline lockfile update before locked checks. Record actual
commands, versions, source revision/dirty state, results and warnings in the lesson
that executed them; do not infer human acceptance from successful checks.

## Exclusions and ownership

No SQL provider, pruning/index, compression/features not accepted in 004a,
custom binary parser/writer, file normalization/reprojection, real-data acquisition,
streaming workers, new benchmark framework or performance claim.

Preserve coursework and noncanonical benchmarks. No commit, push, integration,
publication or dependent capability is implied by drafting or task acceptance.
Agent assistance must not quietly become a completed human assignment.

## Handoff labels

Each lesson's ready label requires its stated evidence and explicit human
acceptance. The final lesson ready label also requires Sprint 004 acceptance:
one local reader has independent row/metadata/error evidence and a reproducible
small demonstration, with its support and validation limits understood. Future implementation is still a separate instruction. 004a's ready label was granted by human acceptance on 2026-12-09. 004b's label was granted on 2026-12-10. 004c and final Sprint 004 labels were granted by explicit human approval on
2026-12-11; see final acceptance below.

## Final acceptance — 2026-12-11

The human read the 004c walkthrough, explicitly approved the result and directed
integration before 005a. This closes 004c and the final Sprint 004 handoff. Local
`main` was fast-forwarded from `531cd30796fad09fb8de53dc14b2099ff9bc4996` to
`04fa82b082b971536ca150969be84767ac663603`; no push or branch deletion occurred.
Acceptance and this integration record are maintained on the successor bundle
branch, `feature/005-local-source-sql`, created from that integrated `main`.

The pre-integration recheck passed all 34 library tests. Parallel example tests
hit `AlreadyExists` in the timestamp-based temporary-name helper on two runs;
both example tests then passed with `--test-threads=1`. This is a test-helper
limitation, not evidence of a reader decode failure. The existing macOS linker
unwind-table warning remains. Historical 004c evidence is preserved; see its
[acceptance addendum](004c_reader_verification_and_handoff.md#human-acceptance-and-integration--2026-12-11).

Next: the human approved/delegated [005a](../005_local_source_sql/005a_provider_execution_contract.md).
EPSG/ST_*, survey-time selection and terminal/container access remain deferred in
the [backlog](../backlog.md). No later provider implementation follows automatically.
