#[cfg(feature = "std")]
use std::alloc::System;
use {
    alloc::alloc::Global,
    core::alloc::Allocator
};

/// # Safety
///
/// Every allocation owned by the allocator must remain valid for the full
/// `'valid` lifetime, and the allocator must be usable to deallocate those
/// allocations for that entire lifetime.
pub unsafe trait Outlives<'valid> {}

// SAFETY: allocations made by `Global` remain valid until explicitly freed;
// `SmallVec::leak` intentionally never frees its returned allocation.
unsafe impl Outlives<'static> for Global {}

#[cfg(feature = "std")]
// SAFETY: allocations made by `System` remain valid until explicitly freed;
// `SmallVec::leak` intentionally never frees its returned allocation.
unsafe impl Outlives<'static> for System {}

// SAFETY: the allocator reference is valid for `'valid` and remains available
// to deallocate allocations for that lifetime.
unsafe impl<'valid, Heap: Allocator> Outlives<'valid> for &'valid Heap {}
// SAFETY: the mutable allocator reference is valid for `'valid` and remains
// available to deallocate allocations for that lifetime.
unsafe impl<'valid, Heap: Allocator> Outlives<'valid> for &'valid mut Heap {}
