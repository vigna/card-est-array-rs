/*
 * SPDX-FileCopyrightText: 2024 Matteo Dell'Acqua
 * SPDX-FileCopyrightText: 2025 Sebastiano Vigna
 *
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

//! Implementations of cardinality estimators and arrays of cardinality
//! estimators.
//!
//! We provide two [HyperLogLog] [estimation logics]:
//! [`HyperLogLog`], with packed 5- or 6-bit registers, and [`HyperLogLog8`],
//! with byte-sized registers, which is faster but uses more space.
//! [`SliceEstimatorArray`] (and its thread-safe counterpart
//! [`SyncSliceEstimatorArray`]) stores the backends of many estimators sharing
//! the same logic, and [`DefaultEstimator`] is a generic estimator combining a
//! logic and a backend.
//!
//! [HyperLogLog]: https://algo.inria.fr/flajolet/Publications/FlFuGaMe07.pdf
//! [estimation logics]: crate::traits::EstimationLogic

pub mod hyper_log_log;
pub use hyper_log_log::{HyperLogLog, HyperLogLogBuilder, HyperLogLogError, HyperLogLogHelper};

pub mod hyper_log_log8;
pub use hyper_log_log8::{HyperLogLog8, HyperLogLog8Builder};

mod slice_estimator_array;
pub use slice_estimator_array::*;

mod default_estimator;
pub use default_estimator::*;
