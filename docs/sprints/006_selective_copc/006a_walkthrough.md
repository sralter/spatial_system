# Lesson 006a walkthrough — Choosing a COPC reader and proving pruning is safe

Created: 2026-12-15T22:11:18Z
Last updated: 2026-12-15T22:11:18Z

The human approved the 006a assignment, waived their attempt and delegated it to
the agent on 2026-12-15. This companion teaches the decisions and evidence. It
does not establish human understanding or acceptance; 006a review is pending.

Source context: `feature/006-selective-copc` at `7b14fd84a56edf73726d75e9498954bb744698c6`
plus the uncommitted 006a diff. Verification vintage: 2026-12-15, macOS ARM64,
Rust 1.98.1, DataFusion 56.0.0, copc-rs 0.5.0. The concise evidence record is the
[006a retrospective](006a_copc_selection_contract.md#lesson-006a-retrospective-phase-3--review);
the proposed contract is in the same file, and the reader decision is
[ADR 0003](../../decisions/0003-copc-rs-conservative-candidate-reader.md) (Proposed).

006a is an **assessment**. No library code changed. The Rust you will read is
three examples that generate evidence, not the 006b provider.

## 1. The problem in one picture

Sprint 005's `LocalPointTable` reads every point, then DataFusion's `FilterExec`
throws away the ones that don't match. Correct, but every query costs a full scan.

A COPC file stores points in an **octree**: a cube split into 8 child cubes, each
split again, and so on. Each cube ("node") has its points stored as one compressed
**chunk**. If a query box cannot touch a node's cube, we never need to decompress
that chunk.

The trap: "this cube touches the query" is a *necessary* condition for a point
inside it to match, not a *sufficient* one. So the reader may give us extra points
(false positives — fine, the residual filter removes them) but must never skip a
chunk containing a match (a false negative — no later step can bring it back).

```text
all exact matches  ⊆  decoded candidates  ⊆  all points
```

## 2. How COPC organises the file

A [COPC](https://copc.io/) file is a valid LAZ (compressed LAS 1.4) file plus:

- an **info VLR** giving the root cube's centre and half-size;
- a **hierarchy** listing entries keyed by `(level, x, y, z)`. Each entry has a
  chunk offset, byte size and `point_count`:
  - `> 0` — a chunk with that many points;
  - `0` — no points here, **but children may still have points**;
  - `-1` — the entry points to another hierarchy page.

Points are not only in the leaves. The root and other internal nodes hold a
coarse sample, and deeper nodes add detail. Viewers stop early for speed. An
analytic query must read every level (“full resolution”), or it silently drops
the points that happen to live in internal nodes.

Our fixture's actual layout (from `layout.txt`):

```text
level 0 (0,0,0)  cube x1000–1016 y2000–2016 z100–116   r1 r2 r3 r4      (root, internal)
level 1 (0,0,0)  cube x1000–1008 y2000–2008 z100–108   a1 a2 a3
level 1 (1,0,0)  cube x1008–1016 y2000–2008 z100–108   f1  (x = 1008, on the shared face)
level 1 (1,1,1)  cube x1008–1016 y2008–2016 z108–116   b1 b2
```

The key `(1,0,0)` at level 1 means "one cube-width along x from the root's
minimum corner": `min = root.min + key × side`, `side = 16 / 2^level = 8`.

## 3. Choosing the reader (and why we read source, not READMEs)

copc-rs 0.5.0 is the released crate that both reads and writes COPC. The docs
page lists `CopcReader`, `LodSelection` and `BoundsSelection` but says nothing
about boundaries or errors, so the decisions come from reading
`~/.cargo/registry/src/*/copc-rs-0.5.0/src/reader.rs` directly. What we found:

| Question | Answer in the source |
|---|---|
| Does `LodSelection::All` read every level? | Yes: level range `0..i32::MAX` |
| Are children of a 0-point node visited? | Yes: children are pushed before the `point_count > 0` check |
| Is a touching face kept? | Yes: `bounds_intersect` skips only on strict `<` / `>` |
| Are query bounds rounded safely? | `Transform::inverse` uses `round()`; proof in §4 |
| Do decode errors return `Err`? | **No**: `PointIter::next` calls `.unwrap()` three times |
| Multiple hierarchy pages? | Seek uses `offset - root_hier_offset`; looks wrong vs the spec, untested |

A good habit for third-party code: the README tells you what the author
intended, the source tells you what actually happens, and only running it tells
you what happens on your machine. 006a uses all three.

### A semver surprise

The first build failed inside copc-rs itself:

```text
error[E0308]: `?` operator has incompatible types
  --> copc-rs-0.5.0/src/writer.rs:359:52
```

copc-rs asks for `las = "0.9.2"`, which Cargo reads as "any 0.9.x ≥ 0.9.2", so it
picked the newest, 0.9.11. But `las` 0.9.6 and later switched its own dependency
from `laz` 0.9 to newer `laz` versions. A `LazVlr` from `laz` 0.12 and one from
`laz` 0.9 are **different types** to Rust, even with the same name. So copc-rs
received a type it couldn't use.

Checking every `las` 0.9.x's dependencies on crates.io showed 0.9.5 is the last
one on `laz ^0.9.1`. The fix is a renamed, exact dependency in `Cargo.toml`:

```toml
las09 = { package = "las", version = "=0.9.5" }
```

`package = "las"` with key `las09` lets one crate use two major-line versions:
our code calls `las09::Header` for copc-rs and `las::Reader` for 0.11. Cargo
allows only one 0.9.x in the build, so the pin also fixes copc-rs's copy.

## 4. The safety proof, worked through

### The node test

For query box Q and node cube C, skip C only if some axis has
`C.max < Q.min` or `C.min > Q.max`. This is copc-rs's `bounds_intersect`
(`reader.rs:315–322`, line breaks condensed):

```rust
!(a.max.x < b.min.x || a.max.y < b.min.y || a.max.z < b.min.z
  || a.min.x > b.max.x || a.min.y > b.max.y || a.min.z > b.max.z)
```

**Try it yourself on Q2** (`x>=1006 AND x<=1008 AND y<=2004 AND z<=104`). Node
(1,0,0) has `C.min.x = 1008` and `Q.max.x = 1008`. Is `1008 > 1008`? No, so the
node is kept, and it contains f1 at x = 1008, which matches. Now change `>` to
`>=`: `1008 >= 1008` is true, the node is skipped, and f1 is lost. The probe
confirmed Q2 decodes 8 of 10 points and returns exactly f1.

### Rounding to raw integers

LAS stores coordinates as integers: `value = raw × scale + offset`. copc-rs
converts your query bound into raw space with
`round((q − offset) / scale)`, then compares integers.

Let `q' = (q − offset) / scale`. For a **lower** bound, matching raw values are
the integers `r ≥ q'`, i.e. `r ≥ ceil(q')`. `round(q')` is never larger than
`ceil(q')`, so every match still passes `r ≥ round(q')`. For an **upper** bound,
matches are `r ≤ floor(q')`, and `round(q') ≥ floor(q')`. Rounding can only let
**extra** points in, never shut matches out. (Floor, ceil or truncation would also
be safe; only rounding *towards the inside* of the box would be dangerous.)

### Two numeric traps the probes caught

- **Huge finite literals.** `x >= 1e12` gives `q' ≈ 4×10¹²`, which doesn't fit in
  `i32`. copc-rs returns `InvalidInverseTransform`. The contract clamps each bound
  into the root cube first. That's safe because no point lies outside the root cube.
- **NaN.** Arrow orders NaN *above* every number, so `x <= NaN` matched all 10 rows
  in DataFusion. Rust's `NaN as i32` is `0`, so a NaN upper bound would become raw 0
  and drop almost everything. That's why only *finite* literals may become bounds.

## 5. What DataFusion actually hands a provider

A `TableProvider` answers `supports_filters_pushdown` for each filter:

- `Unsupported`: "I won't use it." DataFusion applies it later.
- `Inexact`: "I'll use it to read less, but you still check every row." DataFusion
  passes it to `scan` and **keeps** a `FilterExec` above the scan.
- `Exact`: "I guarantee it." DataFusion drops its own check. Not used here.

The plan said "decide forms from actual plans", so `probe_filter_pushdown` logs
what arrives. DataFusion simplifies before asking:

| You write | Provider receives |
|---|---|
| `x >= 1000 AND x <= 1005` | two filters `x >= 1000.0`, `x <= 1005.0` |
| `x BETWEEN 1000 AND 1005` | the same two filters |
| `1005 >= x` | `x <= 1005.0` |
| `NOT (x < 1006)` | `x >= 1006.0` |
| `x <= 1001 OR x >= 1015` | one `OR` expression, unchanged |
| `CAST(x AS INT) >= 1008` | the cast, unchanged |

So the 006b extractor only has to recognise one shape: a column, a comparison and
a finite `Float64` literal. It doesn't need to walk `AND` trees. `OR` is rejected
because the two boxes `x<=1001` and `x>=1015` are disjoint: intersecting them
would give an empty box and drop both true matches (r1 and r2).

## 6. Evidence that work was skipped, and at which layer

"We skipped work" needs a measurement. 006a found two signals without modifying
copc-rs:

1. **Planned decode count.** `PointIter::size_hint()` returns the sum of
   `point_count` over the selected nodes before any decoding. This is a *plan*.
2. **Decoder bytes.** `CopcReader::new` accepts any `R: Read + Seek`, so we hand it
   a wrapper that counts what the decoder asks for:

```rust
impl Read for Counting {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.fail.load(Relaxed) {
            return Err(io::Error::other("injected read failure"));
        }
        let count = self.inner.read(buffer)?;
        self.bytes.fetch_add(count as u64, Relaxed);
        self.calls.fetch_add(1, Relaxed);
        Ok(count)
    }
}
```

`Counting` implements the standard `Read` trait, so copc-rs can't tell it apart
from a file. The counters live in `Arc<AtomicU64>`. `Arc` lets the probe keep a
handle after the wrapper moves into the reader, and atomics allow updating
through a shared reference. The `fail` flag reuses the same wrapper to inject an
I/O error later.

The results matched the layout exactly. Q1 read 188 bytes = root chunk 98 +
low chunk 90, and the full scan read 348 = all four chunks. This counts what
the decoder *requested*, not physical disk reads. The OS cache, and any
`BufReader` underneath in 006b, can read more or less, and the records never
call it disk I/O.

Returned rows are **not** a skip signal: copc-rs also filters points inside each
chunk, so Q1 returned exactly the 4 matches either way.

## 7. Errors: panics versus `Result`

Rust has two failure channels. `Result` is a value the caller must handle; a
**panic** unwinds the stack and normally ends the thread. copc-rs's iterator does
`self.decompressor.decompress_one(..).unwrap()`. On a read error that becomes a
panic, not an `Err`. As a DataFusion query that would crash a worker rather
than return a clean error.

The chosen mitigation is `std::panic::catch_unwind`:

```rust
let outcome = panic::catch_unwind(AssertUnwindSafe(|| iter.count()));
```

`catch_unwind` runs a closure and turns a panic into `Err(payload)`. It requires
the closure to be `UnwindSafe`, meaning nothing it touches is left half-updated in
a way someone could later observe. Our iterator borrows the reader mutably, so the
compiler can't prove that. `AssertUnwindSafe` is our promise that it holds: after a
panic we **discard** the reader and never reuse it. The probe saw the panic
message on stderr (the default hook still prints it), then caught and converted
it. This only works with `panic = "unwind"`, the Cargo default.

## 8. Ownership: why 006b keeps reading synchronous

`PointIter<'a, R>` holds `&'a mut R`, a mutable borrow of the reader. Rust allows
one mutable borrow at a time, and the iterator can't outlive the reader. In an
async `scan`, anything held across an `.await` must be `Send` and must outlive the
pause. The simplest correct design is the one Sprint 005 already uses: open the
reader, iterate and collect batches in one synchronous function, and only then
return to async code.

The probe hit a small version of this. This earlier draft (since replaced in the
file) failed to compile:

```rust
let mut scanned = self.scanned.lock().expect("probe lock");
scanned.extend(filters.iter().map(shape));
drop(scanned);
self.inner.scan(state, projection, &[], limit).await
```

A `std::sync::MutexGuard` isn't `Send`, and the compiler's analysis treats it as
possibly alive at the `.await` even after `drop`. Wrapping the lock in its own
`{ ... }` block ends the guard's scope before the await, and the future becomes
`Send`. The same reasoning will apply to copc-rs's reader in 006b.

## 9. The fixture: deterministic by construction

copc-rs's writer has two filling strategies. The stochastic one uses
`fastrand` with no seed, so the same input could land in different nodes. Passing
`num_points = 0` selects greedy filling. The root takes the first 4 points in
input order (`max_size = 4`), then each later point goes to the first non-full
child whose **closed** cube contains it. Because the root fills first, the
fixture always has an internal-node contribution.

The recipe is hand-authored in
`examples/common/copc_fixture_v1.rs` (moved in 006b to [src/tools/copc_fixture.rs](../../../rust/spatial-core/src/tools/copc_fixture.rs)).
Every coordinate is a multiple of the 0.25 scale, so raw integers and decoded
`f64` values are exact. The generator then checks itself:

- reads the file back and requires the decoded rows to equal the recipe multiset;
- splits rows by node (decoding runs in ascending chunk offset) and checks each
  row lies inside its node's cube, which is the assumption pruning relies on;
- writes to `fixture.copc.laz.partial` and renames only after those checks.

One reproducibility caveat: the writer drains its unfinished chunks from a
`HashMap`, whose order varies between runs. Two runs can place child chunks at
different byte offsets, so the SHA-256 identifies *this run*, not the recipe.

`#[path = "common/copc_fixture_v1.rs"] mod recipe;` lets three examples share the
recipe file. Cargo only auto-discovers `examples/*.rs` and `examples/*/main.rs`, so
`examples/common/` isn't mistaken for a fourth example.

## 10. Independence of the expected answers

Every expected row comes from the hand-written recipe and hand-derived queries,
never from the code under test. Three readers then agree:

1. the recipe table (by hand);
2. `las 0.11.2` + `laz 0.13` reading the file as plain LAZ: no copc-rs traversal,
   different `laz` version;
3. copc-rs full scan, which is **bitwise** equal to (2).

## 11. Running it yourself

From the repository root, these compile examples (cached, no download):

```sh
# Read-only: inspects the retained fixture, prints checks and signals.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example inspect_copc_fixture --locked --offline --jobs 2 -- data/raw/synthetic_copc/v1/20261215T220546Z-006a-4257fb06/fixture.copc.laz

# In-memory only: prints the filter forms DataFusion offers.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example probe_filter_pushdown --locked --offline --jobs 2

# WRITES a new run directory under data/ (ignored by Git); choose a fresh name.
cargo run --manifest-path rust/spatial-core/Cargo.toml --example write_copc_fixture --locked --offline --jobs 2 -- data/raw/synthetic_copc/v1/<new-run-name>
```

Optional exercises: predict Q5's planned decode count before running (answer:
the root only, 4). Or add a query that touches face y = 2008 and predict which
nodes stay.

## 12. What is not established

- No provider, extractor or pruning exists in the library yet; that's 006b.
- `Send` for `CopcReader<File>` is inferred from source, not compile-checked.
- Multi-page hierarchies, corrupt-but-readable bytes and real survey files are untested.
- Decoder byte counts are not disk I/O; nothing here is a benchmark.
- Checks passing and this walkthrough existing do not mean the human has reviewed,
  understood or accepted 006a.
