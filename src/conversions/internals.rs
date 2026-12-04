use {
    super::super::{
        SmallVec,
        locatedlength::LocatedLength,
        rawsmallvec::RawSmallVec
    },
    alloc::alloc::Global,
    core::{
        alloc::Allocator,
        mem::ManuallyDrop
    }
};

impl<Item, const INLINE: usize, Heap: Allocator> From<SmallVec<Item, INLINE, Heap>>
    for (LocatedLength<Item>, RawSmallVec<Item, INLINE>, Heap)
{
    #[inline(always)]
    fn from(value: SmallVec<Item, INLINE, Heap>) -> Self {
        let smallvec = ManuallyDrop::new(value);
        // SAFETY: `this` is never dropped or used again, so each field is moved
        // out exactly once and `Drop for SmallVec` never runs.
        (
            smallvec.length,
            unsafe { (&raw const smallvec.rawsmallvec).read() },
            unsafe { (&raw const smallvec.allocator).read() }
        )
    }
}

impl<Item, const INLINE: usize> From<SmallVec<Item, INLINE, Global>>
    for (LocatedLength<Item>, RawSmallVec<Item, INLINE>)
{
    #[inline(always)]
    fn from(value: SmallVec<Item, INLINE, Global>) -> Self {
        let (length, rawsmallvec, Global) = value.into();
        (length, rawsmallvec)
    }
}
