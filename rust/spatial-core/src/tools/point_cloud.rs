//! Versioned synthetic Cartesian metre coordinates and class codes, without a CRS.

use std::sync::Arc;

use datafusion::arrow::array::{Float64Array, UInt8Array};
use datafusion::arrow::datatypes::{DataType, Field, Schema, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::error::{DataFusionError, Result};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

/// Identifies the frozen ChaCha8 word-to-point mapping, backed by rand_chacha 0.9.0.
/// Record this version, the seed and total point count to reconstruct ordered rows.
pub const GENERATOR_VERSION: &str = "chacha8-grid-v1";

/// Generate finite, non-null Float64 XYZ and UInt8 classification Arrow columns.
///
/// XYZ are quarter-metre values in [-1024, 1023.75], in a synthetic Cartesian
/// frame with no geographic CRS. Classes are arbitrary codes 0..=255, not LAS
/// labels. Four successive ChaCha8 u32 words supply XYZ then class per row.
/// Batch boundaries never reset the sequence. No runtime, I/O or global RNG.
/// This is fixture tooling, not an unpredictable/security-sensitive RNG interface.
pub struct PointCloudGenerator {
    rng: ChaCha8Rng,
    remaining: usize,
    schema: SchemaRef,
}

impl PointCloudGenerator {
    /// Start version-1 generation at stream/position zero.
    ///
    /// The seed's eight little-endian bytes precede 24 zero bytes in the RNG key.
    /// Zero points is valid and retains the schema. Construction allocates only
    /// the small schema/RNG state; rows are allocated on explicit batch requests.
    pub fn new(seed: u64, point_count: usize) -> Self {
        let mut key = [0; 32];
        key[..8].copy_from_slice(&seed.to_le_bytes());
        Self {
            rng: ChaCha8Rng::from_seed(key),
            remaining: point_count,
            schema: Arc::new(Schema::new(vec![
                Field::new("x", DataType::Float64, false),
                Field::new("y", DataType::Float64, false),
                Field::new("z", DataType::Float64, false),
                Field::new("classification", DataType::UInt8, false),
            ])),
        }
    }

    /// Share the declared schema, including before generation and after exhaustion.
    pub fn schema(&self) -> SchemaRef {
        Arc::clone(&self.schema)
    }

    /// Produce at most `batch_size` rows, or `None` once exhausted.
    ///
    /// Zero size returns a Plan error even when empty/exhausted. Column reserve
    /// failures return ResourcesExhausted before consuming any random words/rows.
    /// Callers own count/size budgets: fallible reservation cannot guarantee
    /// recovery from OS overcommit or bound process memory. Storage is O(batch
    /// size), capped by remaining rows; retaining all batches uses O(total rows).
    pub fn next_batch(&mut self, batch_size: usize) -> Result<Option<RecordBatch>> {
        if batch_size == 0 {
            return Err(DataFusionError::Plan("batch size must be positive".into()));
        }
        let count = batch_size.min(self.remaining);
        if count == 0 {
            return Ok(None);
        }
        let mut x = Vec::<f64>::new();
        let mut y = Vec::<f64>::new();
        let mut z = Vec::<f64>::new();
        let mut classes = Vec::<u8>::new();
        // Reserve every column before mutating RNG state, so reported failures are retryable.
        for column in [&mut x, &mut y, &mut z] {
            column.try_reserve_exact(count).map_err(|error| {
                DataFusionError::ResourcesExhausted(format!(
                    "coordinate allocation failed: {error}"
                ))
            })?;
        }
        classes.try_reserve_exact(count).map_err(|error| {
            DataFusionError::ResourcesExhausted(format!(
                "classification allocation failed: {error}"
            ))
        })?;
        for _ in 0..count {
            for column in [&mut x, &mut y, &mut z] {
                column.push(f64::from(self.rng.next_u32() >> 19) / 4.0 - 1024.0);
            }
            classes.push((self.rng.next_u32() >> 24) as u8);
        }
        let batch = RecordBatch::try_new(
            self.schema(),
            vec![
                Arc::new(Float64Array::from(x)),
                Arc::new(Float64Array::from(y)),
                Arc::new(Float64Array::from(z)),
                Arc::new(UInt8Array::from(classes)),
            ],
        )?;
        self.remaining -= count;
        Ok(Some(batch))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::{Bounds3D, query_filtered_points};
    use datafusion::arrow::array::{Array, Int64Array};

    fn rows(batch: &RecordBatch) -> Vec<([f64; 3], u8)> {
        let coordinates: Vec<_> = batch.columns()[..3]
            .iter()
            .map(|column| column.as_any().downcast_ref::<Float64Array>().unwrap())
            .collect();
        let classes = batch
            .column(3)
            .as_any()
            .downcast_ref::<UInt8Array>()
            .unwrap();
        (0..batch.num_rows())
            .map(|i| {
                (
                    [
                        coordinates[0].value(i),
                        coordinates[1].value(i),
                        coordinates[2].value(i),
                    ],
                    classes.value(i),
                )
            })
            .collect()
    }

    // Independent ChaCha8/256-bit TC1 block-1 values mapped from little-endian words.
    // https://datatracker.ietf.org/doc/html/draft-strombergson-chacha-test-vectors-00#section-3
    const ZERO_PREFIX: [([f64; 3], u8); 4] = [
        ([-640.75, 690.0, 837.75], 161),
        ([536.25, -548.25, 71.0], 30),
        ([-105.0, -500.75, -197.5], 25),
        ([282.0, -1010.5, 455.75], 66),
    ];

    #[test]
    fn golden_prefixes_match_independent_chacha8_vectors() {
        assert_eq!(GENERATOR_VERSION, "chacha8-grid-v1");
        let mut zero = PointCloudGenerator::new(0, 4);
        assert_eq!(rows(&zero.next_batch(4).unwrap().unwrap()), ZERO_PREFIX);
        // TC2 has key byte 0 = 1, all other key/IV bytes zero: u64 seed 1 in LE.
        let mut one = PointCloudGenerator::new(1, 2);
        assert_eq!(
            rows(&one.next_batch(2).unwrap().unwrap()),
            vec![
                ([263.25, -242.75, 878.5], 75),
                ([-211.0, 610.75, 832.75], 234),
            ]
        );
    }

    #[test]
    fn sequence_is_repeatable_batch_independent_and_prefix_stable() {
        // More than the RNG's internal 64-word buffer, split at uneven positions.
        let seed = 0x0102_0304_0506_0708;
        let mut whole = PointCloudGenerator::new(seed, 137);
        let expected = rows(&whole.next_batch(200).unwrap().unwrap());
        let mut split = PointCloudGenerator::new(seed, 137);
        let mut actual = Vec::new();
        for size in [1, 7, 53, 3, 100] {
            actual.extend(rows(&split.next_batch(size).unwrap().unwrap()));
        }
        assert_eq!(actual, expected);
        assert!(split.next_batch(10).unwrap().is_none());
        let mut repeat = PointCloudGenerator::new(seed, 137);
        assert_eq!(rows(&repeat.next_batch(137).unwrap().unwrap()), expected);
        let mut prefix = PointCloudGenerator::new(seed, 19);
        assert_eq!(
            rows(&prefix.next_batch(100).unwrap().unwrap()),
            expected[..19]
        );
        let mut different = PointCloudGenerator::new(seed + 1, 137);
        assert_ne!(rows(&different.next_batch(137).unwrap().unwrap()), expected);
    }

    #[test]
    fn schema_values_and_grid_follow_the_contract() {
        let mut generator = PointCloudGenerator::new(u64::MAX, 1025);
        let expected = Schema::new(vec![
            Field::new("x", DataType::Float64, false),
            Field::new("y", DataType::Float64, false),
            Field::new("z", DataType::Float64, false),
            Field::new("classification", DataType::UInt8, false),
        ]);
        assert_eq!(generator.schema().as_ref(), &expected);
        while let Some(batch) = generator.next_batch(127).unwrap() {
            assert!(batch.num_rows() <= 127);
            assert_eq!(batch.schema().as_ref(), &expected);
            assert!(
                batch
                    .columns()
                    .iter()
                    .all(|column| column.null_count() == 0)
            );
            for (xyz, _) in rows(&batch) {
                for value in xyz {
                    assert!(value.is_finite());
                    assert!((-1024.0..=1023.75).contains(&value));
                    assert_eq!((value * 4.0).fract(), 0.0);
                }
            }
        }
        assert_eq!(generator.schema().as_ref(), &expected);
    }

    #[test]
    fn zero_size_empty_partial_and_exhausted_requests_are_explicit() {
        for total in [0, 3] {
            let mut generator = PointCloudGenerator::new(0, total);
            let schema = generator.schema();
            assert!(matches!(
                generator.next_batch(0),
                Err(DataFusionError::Plan(_))
            ));
            if total != 0 {
                assert_eq!(
                    rows(&generator.next_batch(2).unwrap().unwrap()),
                    ZERO_PREFIX[..2]
                );
                assert_eq!(
                    rows(&generator.next_batch(usize::MAX).unwrap().unwrap()),
                    ZERO_PREFIX[2..3]
                );
            }
            assert!(generator.next_batch(1).unwrap().is_none());
            assert!(generator.next_batch(1).unwrap().is_none());
            assert!(matches!(
                generator.next_batch(0),
                Err(DataFusionError::Plan(_))
            ));
            assert_eq!(generator.schema(), schema);
        }
    }

    #[test]
    fn failed_capacity_request_does_not_advance_sequence() {
        let mut generator = PointCloudGenerator::new(0, usize::MAX);
        assert!(matches!(
            generator.next_batch(usize::MAX),
            Err(DataFusionError::ResourcesExhausted(_))
        ));
        assert_eq!(
            rows(&generator.next_batch(4).unwrap().unwrap()),
            ZERO_PREFIX
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn generated_batches_work_with_real_filtered_query() {
        let mut generator = PointCloudGenerator::new(0, 4);
        let schema = generator.schema();
        let batches = vec![
            generator.next_batch(1).unwrap().unwrap(),
            generator.next_batch(3).unwrap().unwrap(),
        ];
        // Published seed-0 prefix: only its second row has class 30 in this box.
        let result = query_filtered_points(
            schema,
            batches,
            Bounds3D {
                min: [500.0, -600.0, 0.0],
                max: [600.0, -500.0, 100.0],
            },
            30,
        )
        .await
        .unwrap();
        assert_eq!(result.iter().map(RecordBatch::num_rows).sum::<usize>(), 1);
        let batch = result.iter().find(|batch| batch.num_rows() == 1).unwrap();
        assert_eq!(
            batch
                .column(0)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
                .value(0),
            1
        );
        let mean = batch
            .column(1)
            .as_any()
            .downcast_ref::<Float64Array>()
            .unwrap();
        assert!(!mean.is_null(0));
        assert_eq!(mean.value(0), 71.0);
    }
}
