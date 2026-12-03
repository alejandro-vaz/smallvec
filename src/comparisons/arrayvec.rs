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
    arrayvec::ArrayVec,
    core::{
        alloc::Allocator,
        cmp::Ordering
    }
};

implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =? ArrayVec<Other, LENGTH>);
implementation!([const LENGTH: usize] for ArrayVec<Item, LENGTH> =? SmallVec<Other, INLINE, Heap>);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =?+ ArrayVec<Other, LENGTH>);
implementation!([const LENGTH: usize] for ArrayVec<Item, LENGTH> =?+ SmallVec<Other, INLINE, Heap>);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =<> ArrayVec<Other, LENGTH>);
implementation!([const LENGTH: usize] for ArrayVec<Item, LENGTH> =<> SmallVec<Other, INLINE, Heap>);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =<>+ ArrayVec<Other, LENGTH>);
implementation!([const LENGTH: usize] for ArrayVec<Item, LENGTH> =<>+ SmallVec<Other, INLINE, Heap>);
