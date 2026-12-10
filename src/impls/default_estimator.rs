/*
 * SPDX-FileCopyrightText: 2024 Matteo Dell'Acqua
 * SPDX-FileCopyrightText: 2025 Sebastiano Vigna
 *
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use crate::traits::*;
use std::borrow::Borrow;
use std::fmt;

/// A default estimator for generic [`EstimationLogic`] and backends.
///
/// The estimator contains a logic `L`, or anything that can be borrowed as
/// such (e.g., a reference), and a backend.
pub struct DefaultEstimator<L: EstimationLogic, BL: Borrow<L>, B> {
    logic: BL,
    backend: B,
    _marker: std::marker::PhantomData<L>,
}

// We implement Debug manually because we do not want to require the trait on
// L, which appears only in PhantomData.

impl<L: EstimationLogic, BL: Borrow<L> + fmt::Debug, B: fmt::Debug> fmt::Debug
    for DefaultEstimator<L, BL, B>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DefaultEstimator")
            .field("logic", &self.logic)
            .field("backend", &self.backend)
            .finish()
    }
}

impl<L: EstimationLogic, BL: Borrow<L>, B> DefaultEstimator<L, BL, B> {
    /// Creates a new default estimator for the specified logic and backend.
    pub const fn new(logic: BL, backend: B) -> Self {
        Self {
            logic,
            backend,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<L: EstimationLogic + Clone, BL: Borrow<L>, B: AsRef<L::Backend>> Estimator<L>
    for DefaultEstimator<L, BL, B>
where
    for<'a> Box<L::Backend>: From<&'a L::Backend>,
{
    type OwnedEstimator = DefaultEstimator<L, L, Box<L::Backend>>;

    #[inline(always)]
    fn logic(&self) -> &L {
        self.logic.borrow()
    }

    #[inline(always)]
    fn estimate(&self) -> f64 {
        self.logic.borrow().estimate(self.backend.as_ref())
    }

    #[inline(always)]
    fn into_owned(self) -> Self::OwnedEstimator {
        DefaultEstimator::new(
            self.logic.borrow().clone(),
            Box::from(self.backend.as_ref()),
        )
    }
}

impl<L: EstimationLogic + Clone, BL: Borrow<L>, B: AsRef<L::Backend> + AsMut<L::Backend>>
    EstimatorMut<L> for DefaultEstimator<L, BL, B>
where
    for<'a> Box<L::Backend>: From<&'a L::Backend>,
{
    #[inline(always)]
    fn add(&mut self, element: impl Borrow<L::Item>) {
        self.logic.borrow().add(self.backend.as_mut(), element)
    }

    #[inline(always)]
    fn clear(&mut self) {
        self.logic.borrow().clear(self.backend.as_mut())
    }

    #[inline(always)]
    fn set(&mut self, backend: &L::Backend) {
        self.logic.borrow().set(self.backend.as_mut(), backend);
    }
}

impl<L: MergeEstimationLogic + Clone, BL: Borrow<L>, B: AsRef<L::Backend> + AsMut<L::Backend>>
    MergeEstimator<L> for DefaultEstimator<L, BL, B>
where
    for<'a> Box<L::Backend>: From<&'a L::Backend>,
{
    #[inline(always)]
    fn merge(&mut self, other: &L::Backend) {
        self.logic.borrow().merge(self.backend.as_mut(), other)
    }

    #[inline(always)]
    fn merge_with_helper(
        &mut self,
        other: &L::Backend,
        helper: &mut <L as MergeEstimationLogic>::Helper,
    ) {
        self.logic
            .borrow()
            .merge_with_helper(self.backend.as_mut(), other, helper)
    }
}

impl<L: EstimationLogic, BL: Borrow<L>, B: AsRef<L::Backend>> AsRef<L::Backend>
    for DefaultEstimator<L, BL, B>
{
    #[inline(always)]
    fn as_ref(&self) -> &L::Backend {
        self.backend.as_ref()
    }
}

impl<L: EstimationLogic, BL: Borrow<L>, B: AsMut<L::Backend>> AsMut<L::Backend>
    for DefaultEstimator<L, BL, B>
{
    #[inline(always)]
    fn as_mut(&mut self) -> &mut L::Backend {
        self.backend.as_mut()
    }
}
