#[cfg(feature = "std")]
use std::alloc::System;
use {
    alloc::alloc::Global,
    core::alloc::Allocator
};

pub trait Outlives<'valid> {}

impl Outlives<'static> for Global {}

#[cfg(feature = "std")]
impl Outlives<'static> for System {}

impl<'valid, Heap: Allocator> Outlives<'valid> for &'valid Heap {}
impl<'valid, Heap: Allocator> Outlives<'valid> for &'valid mut Heap {}
