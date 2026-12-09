# Sprint 004 — One local point-cloud reader

Created: 2026-12-09T19:17:26Z
Last updated: 2026-12-09T22:29:36Z

> **Workstream:** Point-cloud query engine · **Tier:** A
> **Phase:** 3 — 004a assessment review · **Status:** 004a agent-delegated and assessed; human acceptance pending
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
| 004a | [Reader, fixture and coordinate contract](004a_reader_and_fixture_contract.md) | A | Assessment complete; contract/setup acceptance pending |
| 004b | [Owned bounded Arrow decoding](004b_bounded_arrow_reader.md) | B | Draft; human review pending |
| 004c | [Metadata, errors and local-file handoff](004c_reader_verification_and_handoff.md) | B | Draft; human review pending |

004a now recommends las-rs 0.11.2 without default/compression features, bounded
`PointData` column reads, and a raw-header preflight. Its detailed support,
metadata/error matrix and setup proposal supersede the exploratory table below;
no runtime capability or dependency installation is claimed.

## Proposed decisions and unresolved gates

| Decision | Draft recommendation / entry gate |
|---|---|
| Decoder/format | Evaluate released las-rs for uncompressed LAS 1.4 format 6; settle exact release/features and support in 004a. No parser implementation. |
| Source | Original five-record encoded fixture <= 1 MiB; in-memory/task-owned temp unit data, unique ignored raw run for optional local demo. No survey download. |
| Coordinates | Decode once; preserve scale/offset and honest known/unknown CRS/units. A fixture recipe's declared metre frame is distinct from in-file evidence. |
| Batch/API | One synchronous reader, owned four-field Arrow output; proposed supported requests 1..=1024 rows, finalized in 004a. Reject zero/over-budget requests explicitly. |
| Errors | Distinguish clean EOF, unsupported source, corrupt/decode failure and invalid request; decide terminal post-error lifecycle before coding. |

The five-row arithmetic and fixture recipe have one home in
[004a](004a_reader_and_fixture_contract.md#sketches-and-independent-fixture-arithmetic).
No metadata parser/CRS authority is presumed from a filename or scale value.

Concrete file/module names in lessons are proposals. Finalize them at the first
assessment and update dependent drafts. Syntactic examples/pseudocode are partial
scaffolds, not compiler-checked patches or guaranteed third-party signatures.
Source claims identify the inspected release; current online docs are reading
pointers and must be pinned/rechecked before use.

## Resource and verification envelope

This planning pass authorizes documentation only: no installation, file generation,
external dataset access/download, compilation, benchmark or source implementation.
At the first lesson's kickoff, record actual selected versions/features/licenses,
cache/target locations, free disk, expected downloads/build cost and unknowns.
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
small demonstration, with its support and validation limits understood. Future implementation is still a separate instruction. All labels are
currently ungranted. Only 004a source assessment is complete; no reader runtime
experiment or human understanding is asserted.

## Next review action

Review the completed [004a assessment](004a_reader_and_fixture_contract.md#source-assessment-and-proposed-implementation-contract--2026-12-09)
and [teaching walkthrough](004a_walkthrough.md). Accept or revise its concrete
contract/setup before separately assigning 004b. The existing execution branch
was confirmed based on current `main` at kickoff; no commit or integration occurred.

The planning-only resource prohibition above described the drafting pass. 004a
now authorizes source assessment and documentation, with no dependency installation,
fixture generation or compilation. Its proposed tighter setup ceiling awaits review.
For later bundles, first accept the actual prerequisite sprint and recheck this
draft against its delivered code. This is the human attempt's preparation material,
not an agent-only work order or a claim that the future system already exists.
