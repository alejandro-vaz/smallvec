pub mod references;

#[cfg(feature = "nightly")]
use core::iter::TrustedLen;
#[cfg(feature = "defmt")]
use defmt::{
    Format as DeFormat,
    Formatter as DeFormatter,
    write as dewrite
};
use {
    super::super::{
        DropDealloc,
        SmallVec,
        locatedlength::LocatedLength,
        rawsmallvec::RawSmallVec
    },
    alloc::alloc::Global,
    core::{
        alloc::Allocator,
        fmt::{
            Debug,
            Formatter,
            Result as Format
        },
        iter::FusedIterator,
        ptr::{
            NonNull,
            slice_from_raw_parts_mut
        }
    }
};

#[doc = include_str!("../../../docs/IntoIter.md")]
pub struct IntoIter<Item, const INLINE: usize, Heap: Allocator = Global> {
    #[doc = include_str!("../../../docs/IntoIter/rawsmallvec.md")]
    pub rawsmallvec: RawSmallVec<Item, INLINE>,
    #[doc = include_str!("../../../docs/IntoIter/allocator.md")]
    pub allocator: Heap,
    #[doc = include_str!("../../../docs/IntoIter/position.md")]
    pub position: usize,
    #[doc = include_str!("../../../docs/IntoIter/length.md")]
    pub length: LocatedLength<Item>
}

unsafe impl<Item: Send, const INLINE: usize, Heap: Allocator + Send> Send
    for IntoIter<Item, INLINE, Heap>
{
}
unsafe impl<Item: Sync, const INLINE: usize, Heap: Allocator + Sync> Sync
    for IntoIter<Item, INLINE, Heap>
{
}

impl<Item, const INLINE: usize, Heap: Allocator> Iterator for IntoIter<Item, INLINE, Heap> {
    type Item = Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        (self.position != self.length.len()).then(|| {
            let value = unsafe {
                self.rawsmallvec
                    .as_mut_ptr(self.length.spilled())
                    .add(self.position)
                    .read()
            };
            self.position += 1;
            value
        })
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let size = self.length.len() - self.position;
        (size, Some(size))
    }
}

impl<Item, const INLINE: usize, Heap: Allocator> DoubleEndedIterator
    for IntoIter<Item, INLINE, Heap>
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let end = self.length.len();
        (self.position != end).then(|| unsafe {
            self.length.decrease(1);
            self.rawsmallvec
                .as_mut_ptr(self.length.spilled())
                .add(end)
                .sub(1)
                .read()
        })
    }
}

impl<Item, const INLINE: usize, Heap: Allocator> ExactSizeIterator
    for IntoIter<Item, INLINE, Heap>
{
}

impl<Item, const INLINE: usize, Heap: Allocator> FusedIterator for IntoIter<Item, INLINE, Heap> {}

#[cfg(feature = "nightly")]
unsafe impl<Item, const INLINE: usize, Heap: Allocator> TrustedLen
    for IntoIter<Item, INLINE, Heap>
{
}

impl<Item, const INLINE: usize, Heap: Allocator> Drop for IntoIter<Item, INLINE, Heap> {
    #[inline]
    fn drop(&mut self) {
        let (end, spilled) = self.length.parts();
        // SAFETY: spilled gives the active variant
        let pointer = unsafe { self.rawsmallvec.as_mut_ptr(spilled) };
        _ = spilled.then(|| {
            DropDealloc {
                // SAFETY: pointer is guaranteed to be nonnull
                pointer: unsafe { NonNull::new_unchecked(pointer.cast()) },
                // SAFETY: active variant is heap since it is spilled
                size_bytes: unsafe { self.rawsmallvec.heap.len() } * size_of::<Item>(),
                align: align_of::<Item>(),
                allocator: &self.allocator
            }
        });
        // SAFETY: meets slice ptr requirements
        unsafe {
            slice_from_raw_parts_mut(pointer.add(self.position), end - self.position)
                .drop_in_place()
        }
    }
}

impl<Item: Clone, const INLINE: usize, Heap: Allocator + Clone> Clone
    for IntoIter<Item, INLINE, Heap>
{
    #[inline]
    fn clone(&self) -> IntoIter<Item, INLINE, Heap> {
        let mut smallvec = SmallVec::new_in(self.allocator.clone());
        smallvec.extend(self.as_ref());
        smallvec.into_iter()
    }
}

impl<Item: Debug, const INLINE: usize, Heap: Allocator> Debug for IntoIter<Item, INLINE, Heap> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Format {
        formatter
            .debug_tuple("IntoIter")
            .field(&self.as_ref())
            .finish()
    }
}

#[cfg(feature = "defmt")]
impl<Item: DeFormat, const INLINE: usize, Heap: Allocator> DeFormat
    for IntoIter<Item, INLINE, Heap>
{
    fn format(&self, formatter: DeFormatter<'_>) {
        dewrite!(formatter, "IntoIter({=[?]})", self.as_ref());
    }
}
