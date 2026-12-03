#[cfg(feature = "equivalent")]
use equivalent::{
    Comparable,
    Equivalent
};
use {
    super::{
        super::SmallVec,
        implementation
    },
    core::{
        alloc::Allocator,
        cmp::Ordering
    },
    rkyv::vec::ArchivedVec
};

implementation!([] for ArchivedVec<Item> =? SmallVec<Other, INLINE, Heap>);
implementation!([] for SmallVec<Item, INLINE, Heap> =? ArchivedVec<Other>);
implementation!([] for ArchivedVec<Item> =?+ SmallVec<Other, INLINE, Heap>);
implementation!([] for SmallVec<Item, INLINE, Heap> =?+ ArchivedVec<Other>);
implementation!([] for ArchivedVec<Item> =<> SmallVec<Other, INLINE, Heap>);
implementation!([] for SmallVec<Item, INLINE, Heap> =<> ArchivedVec<Other>);
implementation!([] for ArchivedVec<Item> =<>+ SmallVec<Other, INLINE, Heap>);
implementation!([] for SmallVec<Item, INLINE, Heap> =<>+ ArchivedVec<Other>);
