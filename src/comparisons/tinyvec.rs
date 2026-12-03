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
    tinyvec::{
        ArrayVec,
        TinyVec
    }
};

implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =? TinyVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for TinyVec<[Item; LENGTH]> =? SmallVec<Other, INLINE, Heap> where Item: Default);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =?+ TinyVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for TinyVec<[Item; LENGTH]> =?+ SmallVec<Other, INLINE, Heap> where Item: Default);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =<> TinyVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for TinyVec<[Item; LENGTH]> =<> SmallVec<Other, INLINE, Heap> where Item: Default);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =<>+ TinyVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for TinyVec<[Item; LENGTH]> =<>+ SmallVec<Other, INLINE, Heap> where Item: Default);

implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =? ArrayVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for ArrayVec<[Item; LENGTH]> =? SmallVec<Other, INLINE, Heap> where Item: Default);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =?+ ArrayVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for ArrayVec<[Item; LENGTH]> =?+ SmallVec<Other, INLINE, Heap> where Item: Default);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =<> ArrayVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for ArrayVec<[Item; LENGTH]> =<> SmallVec<Other, INLINE, Heap> where Item: Default);
implementation!([const LENGTH: usize] for SmallVec<Item, INLINE, Heap> =<>+ ArrayVec<[Other; LENGTH]> where Other: Default);
implementation!([const LENGTH: usize] for ArrayVec<[Item; LENGTH]> =<>+ SmallVec<Other, INLINE, Heap> where Item: Default);
