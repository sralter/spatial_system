# Lesson 001 — Returning to Rust

**Created:** October 30, 2026  
**Last updated:** December 10, 2026

**Status:** Not started  
**Scope:** Review of Unit 1 and the covered portion of Unit 2  
**Time:** Approximately 30 minutes  
**Code:** [refresher.rs](refresher.rs)

This lesson resumes from the [Unit 2 checkpoint](../../progress/checkpoint/_CHECKPOINT_rust-for-geospatial-systems-unit-02-checkpoint-v3.md). Unit 1 is complete; we are rebuilding recall before continuing Unit 2. The final exercise is the exact unanswered geometry prediction exercise. No new concepts are required here.

Start at section 1 even if the syntax looks familiar: it reviews the course from the first program through the Unit 2 stopping point. Your earlier Unit 1 completion stays recorded; this is a return to the foundations after a break.

Aim for about 12 minutes reading, 6 minutes on recall questions, 6 minutes coding, and 6 minutes on the final predictions. If a topic is rusty, record the gap and pause there. You can resume this same workbook in another sitting; finishing within the estimate is not an assessment criterion. No next lesson is needed until this attempt has been reviewed.

## 1. Rebuild the mental model

### Start with a complete program

Rust source normally compiles into a native executable, which you then run. Compilation and execution are separate steps. Python also compiles source to bytecode in common implementations, but its normal workflow runs through an interpreter/runtime; many type errors surface only when the affected code executes.

Read this small example without running it first:

```rust
// A comment explains the code; it is not executed.
fn main() {
    let pixel_width_m: f64 = 4.0;
    let pixel_height_m = 6.0;
    let area_m2 = pixel_width_m * pixel_height_m;
    println!("Pixel area: {} m²", area_m2);
}
```

`fn` defines a function. `main` is the entry point for this executable. Braces delimit its body; execution proceeds through its statements. `let name: Type = value;` creates a binding, and the type annotation can be omitted when Rust can infer it. Inference still gives a concrete static type, not a dynamically typed variable.

`println!` prints a line; the `!` marks a macro invocation. `{}` formats a value for display. `{:?}` requests debug formatting for types that support it. Neither is Python f-string interpolation. `//` begins an ordinary comment; `///` documents the item that follows it.

**Pause and predict:** What value should the example print? What assumption makes multiplying the two lengths a meaningful area calculation? Say your prediction before experimenting; no written answer is required for this reading example.

MY THOUGHTS: I know you don't require a written answer, but my prediction on the assumption is that we assume that both pixel-width-m and pixel-height-m are using the same data type.

### Values, bindings, and precision

| Rust spelling | Meaning | Familiar bridge or caution |
| --- | --- | --- |
| `i32`, `i64` | Signed 32-bit / 64-bit integers | Fixed-width integers; Python integers normally grow as needed |
| `u32` | Unsigned 32-bit integer | Nonnegative counts within its representable range |
| `f32`, `f64` | 32-bit / 64-bit floating point | Approximate real-number representations |
| `bool` | `true` or `false` | Conditions require this type; no Python-style truthiness |
| `"station"` | String literal, used here as `&str` | Borrowed text; detailed string types come later |
| `String::from("station")` | Creates an owned `String` | Owned text used in the move recap below |

Unconstrained integer and floating literals normally default to `i32` and `f64`; surrounding context can select another type. `f64` uses 8 bytes and roughly 15–16 significant decimal digits; `f32` uses 4 bytes and roughly 7. These are significant digits across the whole value, not a guaranteed number of decimal places. Large projected coordinates can lose useful detail in `f32`.

`let` is immutable by default. Compare these distinct operations:

```rust
let mut count = 2;
count = count + 1;       // Reassign the same binding; its type stays the same.

let width = 8;
let width = width as f64; // Shadow with a new binding; its type can differ.

const TILE_SIDE: u32 = 256; // A constant requires an explicit type.
```

A primitive numeric cast uses `as`. For finite values within the destination integer's range, a float-to-integer cast discards the fractional part toward zero; it does not round. Calling `.round()` first expresses rounding. A permitted cast can still lose geospatial information. Integer division also matters: `5 / 2` produces an integer, while `5.0 / 2.0` uses floating-point division.

Braces introduce scope: a binding created inside a block is unavailable outside it. An inner block can use bindings from its surrounding scope.

### Functions and expression values

A function declares the types of its inputs and result:

```rust
fn pixel_area(width_m: f64, height_m: f64) -> f64 {
    width_m * height_m
}
```

The Python bridge is a function with parameter and return annotations, but Rust enforces these types at compilation. Call it with `pixel_area(4.0, 6.0)`. `-> f64` describes the return type.

Rust blocks can produce values. A final expression without a semicolon supplies the block's value. A semicolon discards that expression's result; a block without a value-producing tail expression produces the unit value `()`. Keep that distinction in mind for R1.

### Decisions, repetition, and patterns

An `if` can produce a value, so its branches must agree on the result type:

```rust
let count = 3;
let label = if count > 0 { "present" } else { "empty" };
```

This resembles a Python conditional expression or SQL `CASE`. Rust requires a Boolean condition, such as `count > 0`, rather than the integer `count` itself.

An array has one element type and a fixed length: `[2.0, 4.0, 8.0]` can have type `[f64; 3]`. Review the three loop forms:

```rust
for side_m in [2.0, 4.0, 8.0] {
    println!("{}", side_m);
}

let mut remaining = 2;
while remaining > 0 {
    remaining -= 1;
}

loop {
    break; // Without a stopping condition or break, loop repeats indefinitely.
}
```

`for` visits the supplied values; `while` tests its condition before each iteration; `loop` repeats until control exits. `break` exits a loop, and `break value` can supply a `loop` expression's result. A body can change a value past a threshold even if a `while` condition was true before that iteration. Ranges `0..3` and `0..=3` exclude and include the upper endpoint, respectively.

`match` chooses an arm by pattern, roughly like SQL `CASE` with exhaustive handling. The `=>` separates a pattern from its action. In a pattern, `1 | 2` means either alternative; `0..=3` is an inclusive range; `_` covers remaining cases. Boolean OR in an expression is `||`, a different operation. Later in this refresher, patterns also unpack the data carried by enum variants.

### The toolchain is layered feedback

`rustup` manages Rust toolchains; `rustc` compiles Rust; Cargo manages packages and their builds. A package is described by `Cargo.toml`; a crate is a compilation unit; a target is something Cargo builds, such as a library or executable.

| Check | What it tells you |
| --- | --- |
| `cargo check` | The selected code passes compilation checks without producing a final executable |
| `cargo fmt --check` | Formatting matches rustfmt without changing files |
| `cargo clippy` | Lints identify suspicious or non-idiomatic patterns |
| `cargo test` | Selected tests pass; coverage depends on what the tests assert |
| `cargo run --bin name` | The named executable builds and runs |

These Cargo commands run from a package directory. For this standalone lesson use the root-relative `rustc` and `rustfmt` commands in section 3; no Cargo package or external dependency is needed. `rustc --explain E0308` is one way to investigate a compiler diagnostic.

Tests use `#[test]` to mark test functions and macros such as `assert_eq!` to compare results. `#[cfg(test)]` includes code only in test builds. Attributes resemble Python decorators in placement, but they are different mechanisms. The old Unit 1 classifier tests are examples of checking category boundaries; you do not need to write a test module for this refresher.

The learning loop stays **predict → compile → read diagnostics → explain → revise**. Compilation, formatting, linting, tests, and execution answer different questions.

### Representation communicates meaning

A tuple groups positional fields; a struct gives fields names. For example, `let pair = (4.0, 6.0);` creates a pair accessed with `pair.0` and `pair.1`; `let (width, height) = pair;` destructures it into bindings, much like Python tuple unpacking. Both model values that exist together: an **AND**, or product, relationship. A database row or Python dataclass is a useful bridge. Named fields help distinguish quantities that happen to have the same primitive type.

The path syntax `Type::Variant` names a variant belonging to an enum; it is not a numeric cast. An enum selects one variant from alternatives: an **OR**, or sum, relationship. A variant can carry data specific to that alternative. An enum is therefore more expressive than a string label whose meaning every downstream function must remember.

For example, a sensor reading could be a measured value or an unavailable reading. `Option<T>` represents `Some(T)` or `None`, making absence explicit rather than reserving an ordinary measurement such as `-9999`. It resembles Python's `None` or a nullable SQL field conceptually, but Rust requires handling its alternatives through the type system.

`match` destructures values by pattern and must cover every possible case. A wildcard `_` covers remaining cases, but explicit enum arms make each alternative visible. Do not assume the compiler knows which branch will be selected at runtime merely because it knows all the possible variants.

### Ownership controls access and duplication

For a `Copy` type such as `f64`, assignment can implicitly duplicate a value and leave the original usable. A tuple is `Copy` when all its components are `Copy`. A `String` or `Vec<T>` is not `Copy`: ordinary assignment transfers ownership rather than duplicating its heap buffer. Moving one non-`Copy` field out of a tuple or struct can leave the original only partially usable.

For `String` and vectors of coordinate tuples, `.clone()` explicitly creates an independent copy of the contents. This is a data movement decision, potentially substantial for a large spatial buffer. A move transfers ownership; it does not mean the entire heap buffer is duplicated.

An immutable borrow (`&T`) permits temporary reading without ownership transfer. A mutable borrow (`&mut T`) permits temporary modification. Our introductory rule is **many readers OR one writer**, with overlap determined by where the references are used, not simply by the closing brace of a block. This matters when a growing vector might reallocate its buffer.

These are review concepts from Unit 2, not a claim that ownership is finished. Unit 3 will develop them more systematically.

### Collections and missing values

An array `[T; N]` has a fixed length that is part of its type. A `Vec<T>` can grow while keeping one element type. `values[index]` may panic for an out-of-bounds index; `values.get(index)` returns an `Option` containing a reference when present. For a vector of `f64` values, that return type is `Option<&f64>`: either a borrowed element or absence. `T` in `Vec<T>` and `Option<T>` stands for the contained type; writing your own generics comes later. Lookup failure must be handled deliberately.

### CS Lens: representation and invariants

A representation determines which states you can express. Replacing a raw code with a purpose-specific enum narrows the alternatives. Naming coordinate fields improves interpretation. Neither automatically proves that coordinates share a CRS, have the correct axis order, or fall within valid ranges.

Keep three questions separate:

1. **Compiler correctness:** Is the program valid Rust?
2. **Algorithmic correctness:** Does it implement the intended computation?
3. **Geospatial correctness:** Are its CRS, units, coordinate conventions, and spatial assumptions valid?

One precision reminder when returning to the old code notes: `f64` occupies **64 bits, or 8 bytes**. A comment in `unit2_notes.rs` calls this “8 bits”; use the corrected units here. Another historical comment labels enums “OR (product type)”; the correct term is **sum type**. Historical notes are preserved as written; this workbook supplies the corrections.

## 2. Recall and prediction — attempt before compiling

Keep your first responses below. If you change your mind, add a revision rather than replacing them.

### R1 — Expressions and types

```rust
fn cell_count(width: u32, height: u32) -> u32 {
    width * height;
}
```

Does this compile? Explain what the function body produces and what the signature requires. Describe the smallest correction, without running it first.

**Student response:**

> I think this compiles. I don't know if it's a rule that all elements in an operation need to have the same datatype, or maybe have a close-enough data type? Regardless, both width and height are in u32 so it should compile.

### R2 — Access and ownership

Treat these as two independent programs. Predict whether each compiles and explain why. For B, identify which use of `reader` matters to the borrow.

**A**

```rust
fn main() {
    let source = String::from("station-a");
    let destination = source;
    println!("{}", destination);
    println!("{}", source);
}
```

**B**

```rust
fn main() {
    let mut elevations = vec![12.5, 18.2];
    let reader = &elevations;
    println!("{:?}", reader);
    elevations.push(9.7);
    println!("{:?}", elevations);
}
```

**Student response — A:**

> This seems a little fishy to me. We're defining a binding based on another binding. I would think we'd need borrowing (`&`) or the `mut` operator here.

**Student response — B:**

> This seems to answer my suspicions with A. `elevations` is defined with `mut` so we can have reader be defined by a borrowed `elevations` with no issue. I'm not quite sure what you mean by "which use of reader matters", but I think in B, reader is essentially equal to `vec![12.5, 18.2]`.

### R3 — What does the model guarantee?

```rust
struct Coordinate {
    x: f64,
    y: f64,
}
```

What does this improve over an unnamed coordinate tuple? Name two geospatial assumptions that remain unenforced. Is `Coordinate { x: 9000.0, y: -8127.0 }` necessarily a Rust type error? Explain without assuming a CRS that the code has not specified.

**Student response:**

> This is a good question. I think one assumption is order? Like does `x` always have to come first when specifying a `Coordinate`? This formulation improves an unnamed coordinate tuple because Coordinate definitionally has x and y, rather than elements at the [0] and [1] location. A geospatial assumption... hmm... Maybe another geospatial assumption is that the coordinates are within bounds according to the projection.

## 3. C1 — Small runnable exercise

Use [refresher.rs](refresher.rs). Write a program that:

1. Creates a vector of elevations in meters: `12.5`, `18.2`, and `9.7`.
2. Uses `.get()` and `match` to inspect index `1`, printing the elevation if present or a clear absence message otherwise.
3. Repeats the lookup for index `5`, handling both alternatives explicitly.

Use the concepts already covered. No `unwrap`, external crates, or new abstractions are needed. Both outcomes should be handled as ordinary program states.

Before running, record which lookup should find a value, which should not, and whether either should panic. Then compile and compare the result with your prediction.

**Student prediction:**

> The index of 1 should find a value. Index of 5 will not find a value.

Run these commands from the repository root, `/Users/sra/files/projects/spatial_system`. The starter file compiles but has no behavior until you write your attempt. The executable goes into a temporary directory.

```sh
lesson_build_dir=$(mktemp -d /tmp/rust-lesson-001.XXXXXX)
rustc --edition 2024 rust/learn/0-rust-for-geospatial/001-returning-to-rust/refresher.rs -o "$lesson_build_dir/refresher"
# Run the next command only if compilation succeeds.
"$lesson_build_dir/refresher"
```

To inspect formatting without changing your submission:

```sh
rustfmt --edition 2024 --check rust/learn/0-rust-for-geospatial/001-returning-to-rust/refresher.rs
```

**Student observations — output or diagnostics, and how they compare with the prediction:**

```text
I was struggling to bug-fix the code. 
The compiler is helpful,
but I think I need more review/learning on Rust
to understand how to write good, working Rust code.
You can see my attempt in refresher.rs. 
```

**Student explanation:** What does `.get()` let you express that a panic or a numeric sentinel would not? Does a successful lookup by itself prove that the elevation has a known vertical datum?

> Write here.

## 4. G1–G6 — Resume the exact stopping exercise

These six questions were still unanswered at the October 1 checkpoint. Predict from the code before using compiler inspection or asking for solutions.

```rust
enum Geometry {
    Point(f64, f64),
    LineString(Vec<(f64, f64)>),
}

let a = Geometry::Point(-73.9857, 40.7484);

let b = Geometry::LineString(vec![
    (-73.9857, 40.7484),
    (-73.9840, 40.7490),
]);
```

The `let` bindings are an excerpt from a function body. If you later experiment with this code, put the bindings inside `fn main()`.

For comparison, the earlier model contained only labels:

```rust
enum GeometryType {
    Point,
    LineString,
    Polygon,
}
```

**G1. What is the type of `a`?**

> Write here.

**G2. What is the active variant of `a`?**

> Write here.

**G3. What are the payload types inside `Geometry::Point(...)`?**

> Write here.

**G4. What is the type of `b`?**

> Write here.

**G5. What is the payload type inside `Geometry::LineString(...)`?**

> Write here.

**G6. Why is this representation closer to WKT than the earlier `GeometryType` enum?**

> Write here.

## 5. Submit and resume

- [ ] Read the review from the first program onward; noted any unfamiliar syntax.
- [ ] Recorded R1–R3 predictions and explanations.
- [ ] Attempted C1 and recorded prediction plus observed behavior.
- [ ] Attempted G1–G6 without receiving solutions.
- [ ] Identified any uncertainty below.
- [ ] Changed the lesson status to `Awaiting review` when ready.

**Student questions or confidence gaps:**

> Write here, or say “none identified.”

Ask for review of Lesson 001 when ready. Your answers and code will be reviewed here, with your original attempt preserved. New material begins after that review and any needed revision.

## Instructor review

Pending student attempt. No assessment or completion has been recorded.

Future feedback will be dated and reference R1–R3, C1, and G1–G6. It will distinguish correctness, Rust idiom, and systems/geospatial reasoning as relevant.

## Student revisions after review

Leave original answers intact. Add question IDs and revised reasoning here after feedback.

## Resume record

**Current next action:** Student begins the refresher and submits an attempt.  
**Unresolved:** Review recall and code; all six historical geometry predictions await student answers.  
**Next lesson:** Not generated. After review, continue Unit 2 gradually with structured enum payloads and structs combined with enums.

## Refresher maintenance — December 10, 2026

Expanded the opening review at the student's request to start with the first program and revisit Unit 1 foundations before the existing Unit 2 recap. Checked the scope against the v0.2 syllabus, Unit 1 completion record, Unit 2 checkpoint, and historical code. The course remains at the same stopping point; no answers, mastery, or new lesson completion have been inferred from project work.

Optional official references, consulted for this review: [basic language concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html), [references and borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html), and [vectors and lookup behavior](https://doc.rust-lang.org/book/ch08-01-vectors.html). These chapters extend beyond this refresher; read only the sections you need and attempt the workbook before looking up matching exercise examples.

Verification on December 10, 2026 used installed `rustc 1.98.1` and `rustfmt 1.9.0-stable`. Extracted the five opening Rust examples into temporary files, wrapped excerpts in `fn main()` where needed, and compiled each with `rustc --edition 2024`; all five ran successfully. A temporary assertion also checked the `pixel_area` example. The unchanged, unsolved starter compiled and ran, and `rustfmt --edition 2024 --check` passed. Relative file links in this workbook and the course index resolved. No exercise solutions were generated or tested, and the engine test suite was not run for these documentation changes.

Prepared on `feature/rust-refresher-from-beginning`, targeting `main`, in a separate worktree to preserve active project edits. This maintenance review is separate from the pending instructor review of the student's attempt.
