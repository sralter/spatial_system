# Running the engine's checks yourself

Created: 2026-12-19T22:01:50Z
Last updated: 2026-12-19T22:01:50Z

A hands-on guide to the checks the agent ran during Sprints 006–007, in the order
it runs them. Every command is run from the repository root. Each one works
offline from the existing Cargo cache, because of `--offline --locked`; none
downloads anything. Commands that write files say where.

This is a companion to the Sprint 007 bundle, not a lesson. It reflects the
engine at the end of Sprint 007 (2026-12-19).

## 0. Before you start

- **Disk:** a first debug build uses about 2.6–3.2 GiB in
  `rust/spatial-core/target/`, and a release build about 1.1 GiB. Check with
  `du -sh rust/spatial-core/target` and `df -h .`.
- **Time:** after `cargo clean`, the first debug build takes about 2 minutes on
  this M2. The first release build takes about 15 minutes. Later builds take
  seconds.
- **`--jobs 2`:** keeps the build from using every core.
- **Cleaning:** `cargo clean --manifest-path rust/spatial-core/Cargo.toml` removes
  everything Cargo built. It never touches source code or `data/`.

## 1. The test suite (the main check)

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --examples --locked --offline --jobs 2
```

You'll see one block per test binary. The ones that matter:

```text
test result: ok. 75 passed; 0 failed; ...   ← the library: reader, SQL, COPC, fixtures
test result: ok. 5 passed; 0 failed; ...    ← the measurement runner (engine_measurements)
test result: ok. 1 passed; ...  /  2 passed; ...   ← two older examples
```

The other example binaries report `0 passed`, which is normal: they have no tests
of their own.

**What the tests do.** Most compare engine answers with answers worked out
independently: by hand (fixture v1), from the generator's rows with plain Rust
filters (fixture v2), or with a second decoder (las 0.11). Fixtures are written
to temporary directories and deleted afterwards, so the tests don't need
anything in `data/`.

**To run part of the suite**, add a name filter after `--`:

```sh
# Only fixture v2's tests (writes and checks a 10,000-point file 2 times)
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2 -- copc_fixture_v2
# Show println output from tests too
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --locked --offline --jobs 2 -- --nocapture
```

**If a test fails, capture the whole output** before rerunning, so it can be
diagnosed (see the
[007d walkthrough §6](007d_walkthrough.md#6-the-test-failure-that-didnt-come-back)):

```sh
cargo test --manifest-path rust/spatial-core/Cargo.toml --lib --examples --locked --offline --jobs 2 > /tmp/spatial-test.log 2>&1; echo exit=$?
```

## 2. Lint and format

```sh
cargo clippy --manifest-path rust/spatial-core/Cargo.toml --lib --tests --example engine_measurements --example write_copc_fixture_v2 --example copc_query_evidence --locked --offline --jobs 2 -- -D warnings
rustfmt --edition 2024 --check rust/spatial-core/src/copc.rs rust/spatial-core/src/source.rs rust/spatial-core/src/tools/copc_fixture.rs rust/spatial-core/src/tools/copc_fixture_v2.rs rust/spatial-core/examples/engine_measurements.rs
```

- **Clippy:** `-D warnings` turns every warning into a failure. A clean run ends
  with `Finished`. A linker warning about `__eh_frame` may appear; it is known,
  comes from the macOS linker, and is harmless.
- **rustfmt:** `--check` prints nothing when formatting is correct. The files are
  listed by name so older coursework files aren't swept in.

## 3. Make the fixtures and look at them

```sh
# Writes data/raw/synthetic_copc/v2/<name>/ (fails rather than overwrite)
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_copc_fixture_v2 --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v2/my-try-1"
```

The output shows:
- the octree: one line per node, with its level, cube and point count;
- one `oracle case=... rows=... mean_z=...` line per query case.

Those oracle lines are the answers the engine must reproduce. `layout.txt` in
the same directory keeps the node list. The v1 equivalent is the
`write_copc_fixture` example, which writes to `data/raw/synthetic_copc/v1/<name>`.

## 4. See exactness and pruning on fixture v1

```sh
cargo run --manifest-path rust/spatial-core/Cargo.toml --example copc_query_evidence --locked --offline --jobs 2 -- "data/raw/synthetic_copc/v1/20261215T220546Z-006a-4257fb06/fixture.copc.laz"
```

You'll get a table of 19 hand-derived SQL cases. For each case it shows:
- whether both modes returned exactly the expected rows;
- how many points copc-rs planned to decode, selective vs full;
- a `PASS`/`FAIL` verdict.

It ends with `result=all checks passed`.

## 5. Run a measurement sweep

```sh
rust/spatial-core/scripts/measure_engine.sh \
  data/raw/synthetic_copc/v1/20261215T220546Z-006a-4257fb06/fixture.copc.laz \
  data/raw/synthetic_copc/v2/20261219T195342Z-007b-93d9f5b2/fixture.copc.laz
```

- **What it does:** builds the release runner, then runs 16 processes in about 5
  seconds. Each process prints one line ending `exit=0 multiset=ok`.
- **What it writes:** a new run directory
  `data/final/engine_measurements/<UTC time>/`, never reusing an old one.
- **Wrong answers:** the script exits non-zero.
- **Dirty tree:** run it after committing, and the manifest records a clean
  revision.

Read the results:

```sh
R=data/final/engine_measurements/<run-id>
cat "$R/manifest.txt"                                    # what, where, which code
column -s, -t < "$R/observations.csv" | less -S          # every observation; arrow keys scroll
# Every measured query time (ms) by case and mode, warm-ups excluded:
awk -F, 'NR>1 && $8=="false" {print $4, $5, $17/1e6}' "$R/observations.csv" | sort | less
```

[ADR 0004](../../decisions/0004-engine-measurement-dataset.md) and the
[007a contract §2](007a_measurement_contract.md#2-metrics-and-operation-boundaries)
define the columns. An empty field means unavailable, never zero.

## 6. What you can't do yet

There is **no way to type your own SQL** against a COPC file without writing
Rust. The queries in the examples and tests are fixed in code. To try a
different query today, edit the `clause` of a case in
`rust/spatial-core/src/tools/copc_fixture_v2.rs`, together with its plain Rust
`matches` predicate so the oracle agrees, and rerun step 1. An interactive SQL
client is a backlog item
(["Terminal SQL and container workflow"](../backlog.md)).

## 7. Clean up

```sh
cargo clean --manifest-path rust/spatial-core/Cargo.toml   # frees all build space
rm -r "data/raw/synthetic_copc/v2/my-try-1"                 # only directories you created
```

Leave the retained runs used as evidence in place:
- `data/raw/synthetic_copc/v1/20261215T220546Z-006a-4257fb06`;
- `data/raw/synthetic_copc/v2/20261219T195342Z-007b-93d9f5b2`;
- both `data/final/engine_measurements/` runs.
