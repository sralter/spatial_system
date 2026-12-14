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
