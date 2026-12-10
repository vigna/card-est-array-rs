/*
 * SPDX-FileCopyrightText: 2024 Matteo Dell'Acqua
 * SPDX-FileCopyrightText: 2025 Sebastiano Vigna
 *
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 */

use super::DefaultEstimator;
use crate::traits::*;
use std::fmt;
use std::marker::PhantomData;
use sync_cell_slice::{SyncCell, SyncSlice};

/// An array of estimators sharing a [`SliceEstimationLogic`], whose backends
/// are concatenated in a single slice.
///
/// Note that we need a specific type for arrays of slice backends as one cannot
/// create a slice of slices.
///
/// The storage `S` of the backends is a boxed slice when the array is created
/// with [`new`], but any type implementing `AsRef<[W]>` (and, for mutable
/// access, `AsMut<[W]>`), such as a vector or a memory-mapped region, can be
/// used by creating the array with [`from_parts`].
///
/// [`new`]: SliceEstimatorArray::new
/// [`from_parts`]: SliceEstimatorArray::from_parts
#[derive(Debug, Clone)]
pub struct SliceEstimatorArray<L, W = usize, S = Box<[W]>> {
    logic: L,
    backend: S,
    _marker: PhantomData<W>,
}

/// A [`SyncEstimatorArray`] whose backends are concatenated in a single slice
/// of [`SyncCell`].
///
/// Usually, instances are views of a [`SliceEstimatorArray`] obtained with
/// [`as_sync_array`], but they can also be created directly with [`new`] or
/// [`from_parts`].
///
/// [`as_sync_array`]: AsSyncArray::as_sync_array
/// [`new`]: SyncSliceEstimatorArray::new
/// [`from_parts`]: SyncSliceEstimatorArray::from_parts
pub struct SyncSliceEstimatorArray<L, W = usize, S = Box<[SyncCell<W>]>> {
    logic: L,
    backend: S,
    _marker: PhantomData<W>,
}

impl<L: fmt::Debug, W, S: AsRef<[SyncCell<W>]>> fmt::Debug for SyncSliceEstimatorArray<L, W, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The content of the backend cannot be read safely, as other threads
        // might be modifying it.
        f.debug_struct("SyncSliceEstimatorArray")
            .field("logic", &self.logic)
            .field("backend_len", &self.backend.as_ref().len())
            .finish_non_exhaustive()
    }
}

/// Returns the offset of the backend of the estimator of given index in an
/// array of backends of given length.
///
/// # Panics
///
/// If the offset overflows, which implies that `index` is out of bounds. Other
/// out-of-bounds indices are caught by the subsequent slice indexing.
#[inline(always)]
const fn backend_offset(index: usize, backend_len: usize) -> usize {
    // The overflow check is a branch that is never taken: on x86-64 and
    // AArch64 it has no measurable cost.
    index
        .checked_mul(backend_len)
        .expect("estimator index out of bounds")
}

/// Returns the overall length of the backends of `len` estimators with
/// backends of given length.
///
/// # Panics
///
/// If the length overflows.
const fn array_backend_len(len: usize, backend_len: usize) -> usize {
    len.checked_mul(backend_len)
        .expect("the number of elements of the backend should fit a usize")
}

/// Asserts that the length of the concatenation of the backends of an array
/// is a multiple of the length of a backend.
fn assert_array_backend_len(array_backend_len: usize, backend_len: usize) {
    assert!(
        array_backend_len % backend_len == 0,
        "the length of the backend ({array_backend_len}) is not a multiple of the length of a backend of the logic ({backend_len})"
    );
}

impl<L: SliceEstimationLogic<W>, W: Word> SliceEstimatorArray<L, W, Box<[W]>> {
    /// Creates a new array of `len` empty estimators using the given logic.
    ///
    /// # Panics
    ///
    /// If the overall number of elements of the backends does not fit a
    /// `usize`.
    pub fn new(logic: L, len: usize) -> Self {
        let backend = vec![W::ZERO; array_backend_len(len, logic.backend_len())].into();
        Self {
            logic,
            backend,
            _marker: PhantomData,
        }
    }
}

impl<L: SliceEstimationLogic<W>, W, S: AsRef<[W]>> SliceEstimatorArray<L, W, S> {
    /// Creates an array of estimators from a logic and the concatenation of
    /// their backends.
    ///
    /// The content of `backend` is used as is: for example, if all elements
    /// are zero, all estimators are empty.
    ///
    /// # Panics
    ///
    /// If the length of `backend` is not a multiple of the [backend length]
    /// of `logic`.
    ///
    /// [backend length]: SliceEstimationLogic::backend_len
    pub fn from_parts(logic: L, backend: S) -> Self {
        assert_array_backend_len(backend.as_ref().len(), logic.backend_len());
        Self {
            logic,
            backend,
            _marker: PhantomData,
        }
    }
}

impl<L, W, S> SliceEstimatorArray<L, W, S> {
    /// Returns the logic and the concatenation of the backends of the
    /// estimators.
    pub fn into_parts(self) -> (L, S) {
        (self.logic, self.backend)
    }
}

impl<L: SliceEstimationLogic<W>, W: Word> SyncSliceEstimatorArray<L, W, Box<[SyncCell<W>]>> {
    /// Creates a new array of `len` empty estimators using the given logic.
    ///
    /// # Panics
    ///
    /// If the overall number of elements of the backends does not fit a
    /// `usize`.
    pub fn new(logic: L, len: usize) -> Self {
        let backend = (0..array_backend_len(len, logic.backend_len()))
            .map(|_| SyncCell::new(W::ZERO))
            .collect();
        Self {
            logic,
            backend,
            _marker: PhantomData,
        }
    }
}

impl<L: SliceEstimationLogic<W>, W, S: AsRef<[SyncCell<W>]>> SyncSliceEstimatorArray<L, W, S> {
    /// Creates an array of estimators from a logic and the concatenation of
    /// their backends.
    ///
    /// The content of `backend` is used as is: for example, if all elements
    /// are zero, all estimators are empty.
    ///
    /// # Panics
    ///
    /// If the length of `backend` is not a multiple of the [backend length]
    /// of `logic`.
    ///
    /// [backend length]: SliceEstimationLogic::backend_len
    pub fn from_parts(logic: L, backend: S) -> Self {
        assert_array_backend_len(backend.as_ref().len(), logic.backend_len());
        Self {
            logic,
            backend,
            _marker: PhantomData,
        }
    }
}

impl<L, W, S> SyncSliceEstimatorArray<L, W, S> {
    /// Returns the logic and the concatenation of the backends of the
    /// estimators.
    pub fn into_parts(self) -> (L, S) {
        (self.logic, self.backend)
    }
}

impl<L: SliceEstimationLogic<W> + Clone, W: Word, S: AsRef<[W]>> EstimatorArray<L>
    for SliceEstimatorArray<L, W, S>
{
    type Estimator<'a>
        = DefaultEstimator<L, &'a L, &'a [W]>
    where
        Self: 'a;

    #[inline(always)]
    fn get_backend(&self, index: usize) -> &L::Backend {
        let backend_len = self.logic.backend_len();
        &self.backend.as_ref()[backend_offset(index, backend_len)..][..backend_len]
    }

    #[inline(always)]
    fn logic(&self) -> &L {
        &self.logic
    }

    #[inline(always)]
    fn get_estimator(&self, index: usize) -> Self::Estimator<'_> {
        DefaultEstimator::new(&self.logic, self.get_backend(index))
    }

    #[inline(always)]
    fn len(&self) -> usize {
        let backend = self.backend.as_ref();
        debug_assert_eq!(backend.len() % self.logic.backend_len(), 0);
        backend.len() / self.logic.backend_len()
    }
}

impl<L: SliceEstimationLogic<W> + Clone, W: Word, S: AsRef<[W]> + AsMut<[W]>> EstimatorArrayMut<L>
    for SliceEstimatorArray<L, W, S>
{
    type EstimatorMut<'a>
        = DefaultEstimator<L, &'a L, &'a mut [W]>
    where
        Self: 'a;

    #[inline(always)]
    fn get_backend_mut(&mut self, index: usize) -> &mut L::Backend {
        let backend_len = self.logic.backend_len();
        &mut self.backend.as_mut()[backend_offset(index, backend_len)..][..backend_len]
    }

    #[inline(always)]
    fn get_estimator_mut(&mut self, index: usize) -> Self::EstimatorMut<'_> {
        // We have to extract manually the backend because get_backend_mut
        // borrows self mutably, but we need to borrow just self.backend.
        let backend_len = self.logic.backend_len();
        let backend =
            &mut self.backend.as_mut()[backend_offset(index, backend_len)..][..backend_len];
        DefaultEstimator::new(&self.logic, backend)
    }

    #[inline(always)]
    fn clear(&mut self) {
        self.backend.as_mut().fill(W::ZERO)
    }
}

impl<L: SliceEstimationLogic<W> + Clone + Sync, W: Word, S: AsMut<[W]>> AsSyncArray<L>
    for SliceEstimatorArray<L, W, S>
{
    type SyncEstimatorArray<'a>
        = SyncSliceEstimatorArray<L, W, &'a [SyncCell<W>]>
    where
        Self: 'a;

    fn as_sync_array(&mut self) -> SyncSliceEstimatorArray<L, W, &[SyncCell<W>]> {
        SyncSliceEstimatorArray {
            logic: self.logic.clone(),
            backend: self.backend.as_mut().as_sync_slice(),
            _marker: PhantomData,
        }
    }
}

impl<L: SliceEstimationLogic<W> + Sync, W: Word, S: AsRef<[SyncCell<W>]> + Sync>
    SyncEstimatorArray<L> for SyncSliceEstimatorArray<L, W, S>
{
    #[inline(always)]
    fn logic(&self) -> &L {
        &self.logic
    }

    unsafe fn set(&self, index: usize, content: &L::Backend) {
        assert_backend_len!(self.logic, content);
        let backend_len = self.logic.backend_len();
        let cells = &self.backend.as_ref()[backend_offset(index, backend_len)..][..backend_len];
        for (c, &b) in cells.iter().zip(content) {
            // SAFETY: the caller guarantees the absence of data races (see
            // the documentation of SyncEstimatorArray).
            unsafe { c.set(b) }
        }
    }

    unsafe fn get(&self, index: usize, content: &mut L::Backend) {
        assert_backend_len!(self.logic, content);
        let backend_len = self.logic.backend_len();
        let cells = &self.backend.as_ref()[backend_offset(index, backend_len)..][..backend_len];
        for (b, c) in content.iter_mut().zip(cells) {
            // SAFETY: the caller guarantees the absence of data races (see
            // the documentation of SyncEstimatorArray).
            *b = unsafe { c.get() }
        }
    }

    unsafe fn clear(&self) {
        self.backend
            .as_ref()
            .iter()
            // SAFETY: the caller guarantees the absence of data races (see
            // the documentation of SyncEstimatorArray).
            .for_each(|c| unsafe { c.set(W::ZERO) })
    }

    #[inline(always)]
    fn len(&self) -> usize {
        self.backend.as_ref().len() / self.logic.backend_len()
    }
}

impl<L, W, S: AsRef<[W]>> AsRef<[W]> for SliceEstimatorArray<L, W, S> {
    #[inline(always)]
    fn as_ref(&self) -> &[W] {
        self.backend.as_ref()
    }
}

impl<L, W, S: AsMut<[W]>> AsMut<[W]> for SliceEstimatorArray<L, W, S> {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut [W] {
        self.backend.as_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::impls::HyperLogLog8Builder;

    /// A `content` slice whose length does not match the logic must be
    /// rejected with a hard assertion; a `debug_assert` alone would let an
    /// over-long slice silently spill into the next counter in release
    /// builds.
    #[test]
    #[should_panic(expected = "does not match the expected length")]
    fn test_sync_set_wrong_length() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut array = SliceEstimatorArray::new(logic, 2);
        let sync = array.as_sync_array();
        let content = vec![0u8; 17];
        // SAFETY: no other thread accesses the array.
        unsafe { sync.set(0, &content) };
    }

    /// An out-of-bounds index must panic rather than silently do nothing
    /// (`index == len()` used to be a no-op, as the unbounded `[offset..]`
    /// slice is empty there).
    #[test]
    #[should_panic]
    fn test_sync_set_index_out_of_bounds() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut array = SliceEstimatorArray::new(logic, 2);
        let sync = array.as_sync_array();
        let content = vec![0u8; 16];
        // SAFETY: no other thread accesses the array.
        unsafe { sync.set(2, &content) };
    }

    /// An index so large that the offset of its backend overflows must
    /// panic, rather than wrap around and access another estimator (this
    /// happened in release builds). Backends have 16 elements, so the offset
    /// of `OVERFLOWING_INDEX` wraps around to zero.
    const OVERFLOWING_INDEX: usize = usize::MAX / 16 + 1;

    #[test]
    #[should_panic(expected = "estimator index out of bounds")]
    fn test_get_backend_index_overflow() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let array = SliceEstimatorArray::new(logic, 2);
        let _ = array.get_backend(OVERFLOWING_INDEX);
    }

    #[test]
    #[should_panic(expected = "estimator index out of bounds")]
    fn test_get_backend_mut_index_overflow() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut array = SliceEstimatorArray::new(logic, 2);
        let _ = array.get_backend_mut(OVERFLOWING_INDEX);
    }

    #[test]
    #[should_panic(expected = "estimator index out of bounds")]
    fn test_get_estimator_mut_index_overflow() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut array = SliceEstimatorArray::new(logic, 2);
        let _ = array.get_estimator_mut(OVERFLOWING_INDEX);
    }

    #[test]
    #[should_panic(expected = "estimator index out of bounds")]
    fn test_sync_set_index_overflow() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut array = SliceEstimatorArray::new(logic, 2);
        let sync = array.as_sync_array();
        // SAFETY: no other thread accesses the array.
        unsafe { sync.set(OVERFLOWING_INDEX, &[0; 16]) };
    }

    #[test]
    #[should_panic(expected = "estimator index out of bounds")]
    fn test_sync_get_index_overflow() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut array = SliceEstimatorArray::new(logic, 2);
        let sync = array.as_sync_array();
        let mut content = [0; 16];
        // SAFETY: no other thread accesses the array.
        unsafe { sync.get(OVERFLOWING_INDEX, &mut content) };
    }

    #[test]
    #[should_panic(expected = "the number of elements of the backend")]
    fn test_new_len_overflow() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let _ = SliceEstimatorArray::<_, u8>::new(logic, OVERFLOWING_INDEX);
    }

    #[test]
    fn test_from_parts_into_parts() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut array = SliceEstimatorArray::from_parts(logic.clone(), vec![0u8; 48]);
        assert_eq!(array.len(), 3);
        array.get_estimator_mut(1).add(42);
        assert!(!format!("{array:?}").is_empty());

        let (_, backend) = array.into_parts();
        assert_eq!(backend[..16], [0; 16]);
        assert_ne!(backend[16..32], [0; 16]);
        assert_eq!(backend[32..], [0; 16]);

        // The backend can be borrowed, too
        let mut storage = backend;
        let array = SliceEstimatorArray::from_parts(logic, storage.as_mut_slice());
        assert!(array.get_estimator(1).estimate() > 0.0);
    }

    #[test]
    #[should_panic(expected = "is not a multiple of the length of a backend")]
    fn test_from_parts_wrong_length() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let _ = SliceEstimatorArray::from_parts(logic, vec![0u8; 17]);
    }

    #[test]
    fn test_sync_new() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let sync = SyncSliceEstimatorArray::<_, u8>::new(logic, 3);
        assert_eq!(sync.len(), 3);
        assert!(!format!("{sync:?}").is_empty());

        std::thread::scope(|scope| {
            for index in 0..3 {
                let sync = &sync;
                scope.spawn(move || {
                    let mut content = [0; 16];
                    content[index] = index as u8 + 1;
                    // SAFETY: each thread accesses a different estimator.
                    unsafe { sync.set(index, &content) };
                });
            }
        });

        let (_, backend) = sync.into_parts();
        for index in 0..3 {
            for (i, cell) in backend[16 * index..][..16].iter().enumerate() {
                let expected = if i == index { index as u8 + 1 } else { 0 };
                // SAFETY: no other thread accesses the array.
                assert_eq!(unsafe { cell.get() }, expected);
            }
        }
    }

    #[test]
    #[should_panic(expected = "is not a multiple of the length of a backend")]
    fn test_sync_from_parts_wrong_length() {
        let logic = HyperLogLog8Builder::new().build::<u64>();
        let mut storage = [0u8; 17];
        let _ = SyncSliceEstimatorArray::from_parts(logic, storage.as_sync_slice());
    }
}
