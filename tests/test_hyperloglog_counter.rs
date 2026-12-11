/*
 * SPDX-FileCopyrightText: 2024 Matteo Dell'Acqua
 * SPDX-FileCopyrightText: 2025 Sebastiano Vigna
 *
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use card_est_array::{
    impls::{HyperLogLog, HyperLogLogBuilder, SliceEstimatorArray},
    traits::{
        EstimationLogic, Estimator, EstimatorArray, EstimatorArrayMut, EstimatorMut,
        MergeEstimationLogic, MergeEstimator, SliceEstimationLogic, Word,
    },
};
use xxhash_rust::xxh3::Xxh3Builder;
use zerocopy::FromZeros;

/// The number of trials to run to ensure a bad seed does not
/// fail the test
const NUM_TRIALS: u64 = 100;
/// The number of successes required for the test to pass
const REQUIRED_TRIALS: u64 = 90;

#[cfg(feature = "slow_tests")]
const SIZES: &[usize] = &[1, 10, 100, 1000, 100_000];
#[cfg(not(feature = "slow_tests"))]
const SIZES: &[usize] = &[1, 10, 100, 1000];

#[test]
fn test_min_log2_num_regs() {
    fn test_word<W: Word + FromZeros>() {
        let sizes = SIZES;

        for &size in sizes {
            let builder = HyperLogLogBuilder::new(size).word_type::<W>();
            let min_log2m = builder.min_log2_num_regs();

            let result = builder.clone().log2_num_regs(min_log2m).build::<()>();
            assert!(
                result.is_ok(),
                "size={size} with W={} gives min_log2m={min_log2m}, which is not valid",
                std::any::type_name::<W>()
            );

            // When min_log2m is already 4 (the absolute minimum enforced by
            // log2_num_regs), we cannot test a lower value without triggering
            // the precondition panic in log2_num_regs itself.
            if min_log2m > 4 {
                let result = builder.log2_num_regs(min_log2m - 1).build::<()>();
                assert!(
                    result.is_err(),
                    "size={size} with W={} gives min_log2m={min_log2m}, but log2m={} is valid too",
                    std::any::type_name::<W>(),
                    min_log2m - 1,
                );
            }
        }
    }

    test_word::<u16>();
    test_word::<u32>();
    test_word::<u64>();
    test_word::<u128>();
    test_word::<usize>();
}

fn do_test_single<const BETA: bool>() -> anyhow::Result<()> {
    let sizes = SIZES;
    let log2ms = [4, 6, 8, 12];

    for &size in sizes {
        for log2m in log2ms {
            let rsd = HyperLogLog::rel_std(log2m);
            let mut correct = 0;

            for trial in 0..NUM_TRIALS {
                let logic = HyperLogLogBuilder::new(size)
                    .word_type::<u16>()
                    .log2_num_regs(log2m)
                    .build_hasher(Xxh3Builder::new().with_seed(trial))
                    .beta::<BETA>()
                    .build()?;
                let mut est = logic.new_estimator();
                let incr = (1 << 32) / size as i64;
                let mut x = i64::MIN;
                for _ in 0..size {
                    est.add(x);
                    x += incr;
                }

                let float_size = size as f64;

                if (float_size - est.estimate()).abs() / float_size < 2.0 * rsd {
                    correct += 1;
                }
            }

            assert!(
                correct >= REQUIRED_TRIALS,
                "assertion failed for size {} and log2m {} (BETA={}): correct = {} < {}",
                size,
                log2m,
                BETA,
                correct,
                REQUIRED_TRIALS
            );
        }
    }
    Ok(())
}

#[test]
fn test_single() -> anyhow::Result<()> {
    do_test_single::<true>()?;
    do_test_single::<false>()
}

fn do_test_double<const BETA: bool>() -> anyhow::Result<()> {
    let sizes = SIZES;
    let log2ms = [4, 6, 8, 12];

    for &size in sizes {
        for log2m in log2ms {
            let rsd = HyperLogLog::rel_std(log2m);
            let mut correct_0 = 0;
            let mut correct_1 = 0;

            for trial in 0..NUM_TRIALS {
                let logic = HyperLogLogBuilder::new(size)
                    .word_type::<u16>()
                    .log2_num_regs(log2m)
                    .build_hasher(Xxh3Builder::new().with_seed(trial))
                    .beta::<BETA>()
                    .build()?;
                let mut est_0 = logic.new_estimator();
                let mut est_1 = logic.new_estimator();
                let incr = (1 << 32) / size as i64;
                let mut x = i64::MIN;
                for _ in 0..size {
                    est_0.add(x);
                    est_1.add(x);
                    x += incr;
                }

                let float_size = size as f64;

                if (float_size - est_0.estimate()).abs() / float_size < 2.0 * rsd {
                    correct_0 += 1;
                }
                if (float_size - est_1.estimate()).abs() / float_size < 2.0 * rsd {
                    correct_1 += 1;
                }
            }

            assert!(
                correct_0 >= REQUIRED_TRIALS,
                "assertion failed for size {} and log2m {} (BETA={}): correct_0 = {} < {}",
                size,
                log2m,
                BETA,
                correct_0,
                REQUIRED_TRIALS
            );
            assert!(
                correct_1 >= REQUIRED_TRIALS,
                "assertion failed for size {} and log2m {} (BETA={}): correct_1 = {} < {}",
                size,
                log2m,
                BETA,
                correct_1,
                REQUIRED_TRIALS
            );
        }
    }
    Ok(())
}

#[test]
fn test_double() -> anyhow::Result<()> {
    do_test_double::<true>()?;
    do_test_double::<false>()
}

fn do_test_merge<const BETA: bool>() -> anyhow::Result<()> {
    let sizes = SIZES;
    let log2ms = [4, 6, 8, 12];

    for &size in sizes {
        for log2m in log2ms {
            let rsd = HyperLogLog::rel_std(log2m);
            let mut correct_0 = 0;
            let mut correct_1 = 0;

            for trial in 0..NUM_TRIALS {
                let logic = HyperLogLogBuilder::new(size)
                    .word_type::<u16>()
                    .log2_num_regs(log2m)
                    .build_hasher(Xxh3Builder::new().with_seed(trial))
                    .beta::<BETA>()
                    .build()?;
                let mut est_0 = logic.new_estimator();
                let mut est_1 = logic.new_estimator();
                let incr = (1 << 32) / (size * 2) as i64;
                let mut x = i64::MIN;
                for _ in 0..size {
                    est_0.add(x);
                    x += incr;
                    est_1.add(x);
                    x += incr;
                }

                est_0.merge(est_1.as_ref());

                let float_size = size as f64;

                if (float_size * 2.0 - est_0.estimate()).abs() / (float_size * 2.0) < 2.0 * rsd {
                    correct_0 += 1;
                }
                if (float_size - est_1.estimate()).abs() / float_size < 2.0 * rsd {
                    correct_1 += 1;
                }
            }

            assert!(
                correct_0 >= REQUIRED_TRIALS,
                "assertion failed for size {} and log2m {} (BETA={}): correct_0 = {} < {}",
                size,
                log2m,
                BETA,
                correct_0,
                REQUIRED_TRIALS
            );
            assert!(
                correct_1 >= REQUIRED_TRIALS,
                "assertion failed for size {} and log2m {} (BETA={}): correct_1 = {} < {}",
                size,
                log2m,
                BETA,
                correct_1,
                REQUIRED_TRIALS
            );
        }
    }
    Ok(())
}

#[test]
fn test_merge() -> anyhow::Result<()> {
    do_test_merge::<true>()?;
    do_test_merge::<false>()
}

fn do_test_merge_array<const BETA: bool>() -> anyhow::Result<()> {
    let sizes = SIZES;
    let log2ms = [4, 6, 8, 12];

    for &size in sizes {
        for log2m in log2ms {
            let rsd = HyperLogLog::rel_std(log2m);
            let mut correct_0 = 0;
            let mut correct_1 = 0;

            for trial in 0..NUM_TRIALS {
                let logic = HyperLogLogBuilder::new(size)
                    .word_type::<u16>()
                    .log2_num_regs(log2m)
                    .build_hasher(Xxh3Builder::new().with_seed(trial))
                    .beta::<BETA>()
                    .build()?;
                let mut estimators = SliceEstimatorArray::new(logic, 2);
                let incr = (1 << 32) / (size * 2) as i64;
                let mut x = i64::MIN;
                for _ in 0..size {
                    estimators.get_estimator_mut(0).add(x);
                    x += incr;
                    estimators.get_estimator_mut(1).add(x);
                    x += incr;
                }

                let to_merge = estimators.get_backend(1).to_vec();
                let mut est = estimators.get_estimator_mut(0);
                est.merge(&to_merge);

                let float_size = size as f64;

                if (float_size * 2.0 - estimators.get_estimator(0).estimate()).abs()
                    / (float_size * 2.0)
                    < 2.0 * rsd
                {
                    correct_0 += 1;
                }
                if (float_size - estimators.get_estimator(1).estimate()).abs() / float_size
                    < 2.0 * rsd
                {
                    correct_1 += 1;
                }
            }

            assert!(
                correct_0 >= REQUIRED_TRIALS,
                "assertion failed for size {} and log2m {} (BETA={}): correct_0 = {} < {}",
                size,
                log2m,
                BETA,
                correct_0,
                REQUIRED_TRIALS
            );
            assert!(
                correct_1 >= REQUIRED_TRIALS,
                "assertion failed for size {} and log2m {} (BETA={}): correct_1 = {} < {}",
                size,
                log2m,
                BETA,
                correct_1,
                REQUIRED_TRIALS
            );
        }
    }
    Ok(())
}

#[test]
fn test_merge_array() -> anyhow::Result<()> {
    do_test_merge_array::<true>()?;
    do_test_merge_array::<false>()
}

/// Merges exactly one word type, checking backends rather than estimates.
///
/// Since `add` is deterministic, merging the backends of two estimators must
/// yield exactly the backend obtained by adding the union of their elements.
/// The upper bounds on the number of elements select 5-bit and (on 64-bit
/// platforms) 6-bit registers.
macro_rules! merge_exact {
    ($w:ty) => {
        for num_elements in [1000, usize::MAX] {
            for log2_num_regs in 4..=12 {
                let builder = HyperLogLogBuilder::new(num_elements).word_type::<$w>();
                if log2_num_regs < builder.min_log2_num_regs() {
                    continue;
                }
                let logic = builder
                    .log2_num_regs(log2_num_regs)
                    .build_hasher(Xxh3Builder::new().with_seed(log2_num_regs as u64))
                    .build::<u64>()?;
                let mut helper = logic.new_helper();
                for seed in 0..16_u64 {
                    let mut a = vec![0 as $w; logic.backend_len()];
                    let mut b = vec![0 as $w; logic.backend_len()];
                    let mut union = vec![0 as $w; logic.backend_len()];
                    // Different sizes, from empty to saturated registers
                    let size_a = (1_u64 << seed) - 1;
                    let size_b = size_a * 3 / 2;
                    for i in 0..size_a {
                        logic.add(&mut a, seed << 32 | i);
                        logic.add(&mut union, seed << 32 | i);
                    }
                    for i in 0..size_b {
                        logic.add(&mut b, !(seed << 32 | i));
                        logic.add(&mut union, !(seed << 32 | i));
                    }
                    logic.merge_with_helper(&mut a, &b, &mut helper);
                    assert_eq!(
                        a,
                        union,
                        "W={}, num_elements={num_elements}, log2_num_regs={log2_num_regs}, seed={seed}",
                        stringify!($w)
                    );
                }
            }
        }
    };
}

#[test]
fn test_merge_exact() -> anyhow::Result<()> {
    merge_exact!(u8);
    merge_exact!(u16);
    merge_exact!(u32);
    merge_exact!(u64);
    merge_exact!(u128);
    merge_exact!(usize);
    Ok(())
}
