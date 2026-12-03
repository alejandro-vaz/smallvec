use {
    super::super::{
        SmallVec,
        locatedlength::LocatedLength,
        rawsmallvec::RawSmallVec
    },
    alloc::{
        alloc::Global,
        borrow::Cow,
        boxed::Box,
        vec::Vec
    },
    core::{
        alloc::Allocator,
        ptr::{
            NonNull,
            copy_nonoverlapping
        }
    }
};
#[cfg(feature = "nightly")]
use {
    alloc::collections::VecDeque,
    core::alloc::AllocatorNightly
};

impl<Item, const INLINE: usize, Heap: Allocator> From<Vec<Item, Heap>>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn from(vector: Vec<Item, Heap>) -> Self {
        let (pointer, length, capacity, allocator) = vector.into_parts_with_allocator();
        if size_of::<Item>() == 0 || capacity <= INLINE {
            let mut smallvec = SmallVec::new_in(allocator);
            // SAFETY: move elements to the smallvec
            unsafe {
                copy_nonoverlapping(pointer.as_ptr(), smallvec.as_mut_ptr(), smallvec.len());
                smallvec.set_len(length);
            };
            smallvec
        } else {
            SmallVec {
                length: LocatedLength::new(length, true),
                rawsmallvec: RawSmallVec {
                    heap: NonNull::slice_from_raw_parts(pointer.cast(), capacity)
                },
                allocator
            }
        }
    }
}
impl<Item, const INLINE: usize, Heap: Allocator> From<SmallVec<Item, INLINE, Heap>>
    for Vec<Item, Heap>
{
    #[inline]
    fn from(smallvec: SmallVec<Item, INLINE, Heap>) -> Self {
        let (length, rawsmallvec, allocator) = smallvec.parts();
        let (length, spilled) = length.parts();
        if !spilled {
            let mut vector = Vec::with_capacity_in(INLINE, allocator);
            unsafe {
                copy_nonoverlapping(rawsmallvec.as_ptr_inline(), vector.as_mut_ptr(), length);
                vector.set_len(length);
            }
            vector
        } else {
            // SAFETY: heap is the active variant
            let pointer = unsafe { rawsmallvec.heap };
            // SAFETY: build vec from smallvec components
            unsafe { Vec::from_parts_in(pointer.cast(), length, pointer.len(), allocator) }
        }
    }
}

impl<Item, const INLINE: usize, Heap: Allocator> From<SmallVec<Item, INLINE, Heap>>
    for Box<[Item], Heap>
{
    #[inline(always)]
    fn from(smallvec: SmallVec<Item, INLINE, Heap>) -> Self {
        Vec::from(smallvec).into_boxed_slice()
    }
}
impl<Item, const INLINE: usize, Heap: Allocator> From<Box<[Item], Heap>>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn from(boxed: Box<[Item], Heap>) -> Self { boxed.into_vec().into() }
}

impl<Item: Clone, const INLINE: usize> From<Cow<'_, [Item]>> for SmallVec<Item, INLINE, Global> {
    #[inline]
    fn from(value: Cow<'_, [Item]>) -> Self {
        match value {
            Cow::Owned(vector) => vector.into(),
            Cow::Borrowed(slice) => slice.into()
        }
    }
}
impl<Item: Clone, const INLINE: usize> From<SmallVec<Item, INLINE, Global>> for Cow<'_, [Item]> {
    #[inline(always)]
    fn from(value: SmallVec<Item, INLINE, Global>) -> Self { Cow::Owned(value.into()) }
}

#[cfg(feature = "nightly")]
impl<Item, const INLINE: usize, Heap: Allocator> From<VecDeque<Item, Heap>>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn from(value: VecDeque<Item, Heap>) -> Self { Vec::from(value).into() }
}
#[cfg(feature = "nightly")]
impl<Item, const INLINE: usize, Heap: Allocator + AllocatorNightly>
    From<SmallVec<Item, INLINE, Heap>> for VecDeque<Item, Heap>
{
    #[inline(always)]
    fn from(value: SmallVec<Item, INLINE, Heap>) -> Self { VecDeque::from(Vec::from(value)) }
}
