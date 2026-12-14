# Lesson 001 — Returning to Rust

**Created:** October 30, 2026  
**Last updated:** December 14, 2026

**Status:** Revision needed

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

Run these commands from the repository root, `/Users/sra/files/projects/spatial_system`. The original starter compiled without behavior; your current attempt needs revision as recorded in section 3A. The executable goes into a temporary directory.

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

> Doing research, I learned that .get() retrieves an item by index, so .get(1) will retrieve the 1th item in the vector. I don't know what a panic or numeric sentinel is. I would think .get() is a pretty safe method of accessing data in a vector. Successful lookup by itself proves nothing related to geography, and certainly nothing about vertical datums.

I will pause here to run this workbook and refresher through the agent so that it can process my answers and add material and responses as needed.

## 3A. Instructor feedback and focused review — December 14, 2026

**Status:** Revision needed. This is a partial review of section 1's area prediction, R1–R3, and C1. G1–G6 have not been attempted or reviewed. Read this section in short passes, then use the revision spaces below; the added review can take a separate sitting.

### Area prediction — types and units answer different questions

Your observation about compatible numeric types addresses whether multiplication is valid Rust. For this calculation, the compiler infers `pixel_height_m` as `f64` and accepts the multiplication. The example prints an area of `24` square meters.

The geospatial assumption is stronger: the values must describe perpendicular sides of a rectangular pixel in compatible linear units, here meters. Two `f64` values could instead represent degrees and meters, or feet and meters, and Rust would still allow their multiplication. Names ending in `_m` communicate intent but do not enforce units. Even projected map area is not automatically true ground area without considering projection distortion. For this introductory example we assume the stated lengths are suitable for a rectangular area calculation.

### R1 — an operation's type is different from the function's result

You correctly noticed that both inputs are `u32`, so their multiplication is type-compatible. However, the function does **not** compile: the trailing semicolon in `width * height;` discards the product. With no value-producing tail expression, the body yields `()`, while `-> u32` requires a `u32` result. The smallest correction is to remove that semicolon. Explicit `return width * height;` is also valid, though unnecessary here.

Think of this as two checks: **can the arithmetic be typed?** and **does the body return the promised type?** In Python, a function that reaches its end without returning produces `None`; the Rust analogy here is a body producing `()` when a number was required.

There is no general “close enough” numeric rule. For ordinary primitive arithmetic, an `i32` variable and an `f64` variable do not automatically combine through numeric promotion. Literals can acquire types from context, which is different from converting an already typed variable. You do not need to learn operator traits to resolve this exercise.

### R2 — mutation, moves, and borrowing are separate

**A:** Your suspicion that access needs examination is useful, but binding one name from another is legal. `let destination = source;` moves this owned `String` into `destination`; it does not duplicate the string's bytes. The later print of `source` is the invalid use. Adding `mut` would not fix it: mutation permission does not restore ownership after a move. An immutable borrow can let another binding read the same string while the owner remains usable; `.clone()` creates independent owned contents when duplication is actually needed.

**B:** This program compiles. `let reader = &elevations;` creates a shared reference, not a copied vector or a frozen snapshot. Creating that shared borrow does not require `mut`. The `mut` on `elevations` is needed for the later `.push()`, which changes the vector.

The use that matters is `println!("{:?}", reader);`: it is the **last use of `reader`**. The borrow can end after that use, before `.push()`. The final print uses the owner, `elevations`, rather than `reader`. If a later statement used `reader` after the push, the shared borrow would span the mutation and conflict with it. A growing vector can relocate its allocation; the access rules prevent references from being used across incompatible changes.

A Python assignment often gives another name access to the same object. Rust asks you to distinguish three intentions: transfer ownership, temporarily borrow access, or explicitly duplicate contents. `mut` answers a separate question: may this binding's value be modified?

### R3 — named fields improve interpretation, not coordinate validation

You correctly identified that `Coordinate` names `x` and `y`, and that valid coordinate ranges depend on spatial context. Tuple field access is `.0` and `.1`; `[0]` and `[1]` are array/vector indexing syntax.

Named fields can be supplied in either textual order: `Coordinate { y: 2.0, x: 1.0 }` still associates the values with their field names. That is different from the **semantic axis order** question: does the data source use longitude/latitude, latitude/longitude, or easting/northing, and did we assign those meanings correctly?

The struct does not enforce a CRS, axis meaning, units, or valid ranges. `Coordinate { x: 9000.0, y: -8127.0 }` is valid Rust because both values fit `f64`. Whether those numbers describe valid coordinates depends on information absent from the type. For your revision, state two unenforced assumptions explicitly and separate field order from axis meaning.

### C1 — read the returned shape before writing the match

Your attempt correctly starts with the three elevations and uses `.get()` followed by `match`. Your prediction that index `1` is present and index `5` is absent is correct. Rust vectors, like Python lists, use **zero-based indexing**: index `0` is the first item and index `1` is the second. For these valid nonnegative index requests, `.get()` handles absence without a bounds panic. Your prediction still needs that explicit panic explanation.

Three terms to make the task concrete:

- A **panic** is a runtime failure that interrupts the normal path of execution. Out-of-bounds `values[index]` can panic. It is different from a compiler error: here the program has not compiled, so it has not reached a runtime panic.
- A **numeric sentinel** is an ordinary numeric value, such as `-9999`, assigned a special meaning like “missing.” Every consumer must know the convention, and the chosen number might also be a legitimate measurement.
- **`Option`** represents presence or absence explicitly: `Some(...)` contains a value, and `None` contains none. `.get()` returns this shape rather than inventing a measurement for a missing position.

Your vertical-datum answer is correct: safe collection access does not establish geospatial meaning or metadata.

#### Compiler findings in your submitted file

These line numbers refer to the unchanged [submitted attempt](refresher.rs), preserved below.

| Location | Finding and consequence | What to work on |
| --- | --- | --- |
| Line 6, `fn main(index: i32)` | `E0580`: this executable's entry point must take no parameters. A normal Rust function can take arguments; `main` is the special starting point. | Restore `fn main()`. Define the exercise's index values inside its body. No command-line argument parsing or helper function is needed. |
| Line 11, `.get(index)` | `E0277`: an `i32` cannot index this vector. An element index uses `usize`, an unsigned integer type used for sizes and positions. | Use a `usize` binding or let a literal's type be inferred by `.get()`. Do not add a cast just to hide the mismatch; the task only needs fixed indices `1` and `5`. |
| Line 14, the `18.2` pattern | `E0308`: the match input is an `Option` containing a reference, not a floating-point measurement. | Match presence/absence first. In the present arm, bind a name to the contained reference and print that name. Handle `None` explicitly. |
| Line 14, `elevation.index` | `E0609`: a `Vec` has no named field `index`; dot notation does not select the element at a variable's position. | Use the element already obtained from the present match arm. Re-indexing would defeat the purpose of handling the lookup result. |

There is also an **assignment gap**: the submitted program does not yet perform both requested lookups. Once one lookup works, add the other and handle both alternatives explicitly for each.

For **idiom**, `result` does not need `mut` because you never reassign it. The ending semicolon after this printing-only `match` is permitted; it is not the R1 return-value problem. Formatting already passes, so changing whitespace is not the route to resolving these errors.

#### A different example: unpack presence before using the contents

Before compiling this example, predict which message it prints and which branch introduces `name`:

```rust
fn main() {
    let station_name: Option<&str> = Some("north");

    match station_name {
        Some(name) => println!("Station: {}", name),
        None => println!("Station name is missing"),
    }
}
```

`Some(name)` is a **pattern**: if this alternative is present, it gives its contents the local name `name`. That name is available inside its arm. It is not a call that fetches a value or a test against a particular station name. `None` handles absence. Change the initializer to `None` only after recording a second prediction, then compare the behavior.

In C1, `.get()` supplies the optional value. With elevations represented as `f64`, the result is `Option<&f64>`; the present arm receives a borrowed elevation. `println!` can display that reference directly, so explicit dereferencing is not needed for this task. Borrowing the element does not copy the vector or transfer its ownership.

#### Original C1 attempt — preserved December 14, 2026

This is a verbatim snapshot of the submitted file before revision, not a corrected solution. You may now revise `refresher.rs` while keeping this record of your first approach.

```rust
// Lesson 001 exercise scratchpad. Read workbook.md before starting.
// Record predictions in the workbook before compiling or running.
// Add the C1 exercise inside main. Keep the original attempt when revising.
// This starter intentionally contains no exercise solution.

fn main(index: i32) {
    // C1: Write your elevation lookup exercise here.

    let elevation = vec![12.5, 18.2, 9.7];

    let mut result = elevation.get(index);

    match result {
        18.2 => println!("Elevation at index: {}: {}", index, elevation.index),
        _ => println!("Error! Requested index ({}) is out of range", index),
    };
}
```

### Revision checkpoint before section 4

Keep your original answers above. Add your revised reasoning here, rather than replacing it. Work on one compiler issue at a time and request another partial review if needed.

1. **R1 revision:** Explain why valid multiplication was insufficient and name the function's required result type and its original body's result type.

   > Write your revision here.

2. **R2 revision:** Explain what invalidates `source` in A, what `mut` permits, and which exact statement ends the shared borrow's needed use in B.

   > Write your revision here.

3. **R3 and area revision:** Name two spatial assumptions the struct does not enforce, explain named-field order versus axis meaning, and distinguish compatible Rust types from compatible spatial units.

   > Write your revision here.

4. **C1 prediction revision — before compiling:** Explain zero-based positions and predict presence/absence and panic behavior for both requested lookups. Explain how `Option` differs from a numeric sentinel.

   > Write your prediction here.

5. **C1 code and observations:** Revise `refresher.rs` yourself; use the section 3 commands from the repository root. Record the actual diagnostics or output after each meaningful change and explain how they compare with your prediction. If compilation fails, stop before trying to run a binary.

   ```text
   Paste revised observations here.
   ```

**Stop here for review of these revisions before attempting G1–G6.** No complete C1 implementation or geometry answers have been supplied.

### Checks performed for this partial review

On December 14, 2026, with `rustc 1.98.1` and `rustfmt 1.9.0-stable`, compiled the submitted file using `rustc --edition 2024 <lesson-path>/refresher.rs -o <temporary-dir>/refresher`: compilation failed with `E0580`, `E0277`, `E0308`, and `E0609` as recorded above. No submitted executable was run. `rustfmt --edition 2024 --check <lesson-path>/refresher.rs` passed without modifying it. The station-name teaching example was separately compiled and checked for both present and absent states in temporary files; both behaved as described. This is evidence about the examples, not a completed student revision. No engine checks or performance measurements were needed.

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

Partial review dated December 14, 2026 is recorded in [section 3A](#3a-instructor-feedback-and-focused-review--december-14-2026), before the unattempted geometry exercise. R1–R3 and C1 require revision; G1–G6 remain unanswered and unreviewed. No lesson completion is recorded.

## Student revisions after review

Leave original answers intact. For the December 14 partial review, use the labeled revision spaces in section 3A. This section remains available for later feedback.

## Resume record

**Current next action:** Student reads section 3A, adds R1–R3/area revisions, and revises C1 with predictions and observations; request another partial review before section 4.

**Unresolved:** Expression return values; ownership versus mutation and borrowing; named fields versus spatial semantics; zero-based indices and `Option` patterns; a working C1 attempt. All six historical geometry predictions still await student answers.

**Next lesson:** Not generated. After review, continue Unit 2 gradually with structured enum payloads and structs combined with enums.

## Refresher maintenance — December 10, 2026

Expanded the opening review at the student's request to start with the first program and revisit Unit 1 foundations before the existing Unit 2 recap. Checked the scope against the v0.2 syllabus, Unit 1 completion record, Unit 2 checkpoint, and historical code. The course remains at the same stopping point; no answers, mastery, or new lesson completion have been inferred from project work.

Optional official references, consulted for this review: [basic language concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html), [references and borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html), and [vectors and lookup behavior](https://doc.rust-lang.org/book/ch08-01-vectors.html). These chapters extend beyond this refresher; read only the sections you need and attempt the workbook before looking up matching exercise examples.

Verification on December 10, 2026 used installed `rustc 1.98.1` and `rustfmt 1.9.0-stable`. Extracted the five opening Rust examples into temporary files, wrapped excerpts in `fn main()` where needed, and compiled each with `rustc --edition 2024`; all five ran successfully. A temporary assertion also checked the `pixel_area` example. The unchanged, unsolved starter compiled and ran, and `rustfmt --edition 2024 --check` passed. Relative file links in this workbook and the course index resolved. No exercise solutions were generated or tested, and the engine test suite was not run for these documentation changes.

Prepared on `feature/rust-refresher-from-beginning`, targeting `main`, in a separate worktree to preserve active project edits. This maintenance review is separate from the pending instructor review of the student's attempt.
