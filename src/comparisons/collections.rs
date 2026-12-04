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
    alloc::{
        borrow::Cow,
        boxed::Box,
        collections::VecDeque,
        vec::Vec
    },
    core::{
        alloc::Allocator,
        cmp::Ordering
    }
};

implementation!([VecHeap: Allocator] for SmallVec<Item, INLINE, Heap> =? Vec<Other, VecHeap>);
implementation!([VecHeap: Allocator] for Vec<Item, VecHeap> =? SmallVec<Other, INLINE, Heap>);
implementation!([VecHeap: Allocator] for SmallVec<Item, INLINE, Heap> =?+ Vec<Other, VecHeap>);
implementation!([VecHeap: Allocator] for Vec<Item, VecHeap> =?+ SmallVec<Other, INLINE, Heap>);
implementation!([VecHeap: Allocator] for SmallVec<Item, INLINE, Heap> =<> Vec<Other, VecHeap>);
implementation!([VecHeap: Allocator] for Vec<Item, VecHeap> =<> SmallVec<Other, INLINE, Heap>);
implementation!([VecHeap: Allocator] for SmallVec<Item, INLINE, Heap> =<>+ Vec<Other, VecHeap>);
implementation!([VecHeap: Allocator] for Vec<Item, VecHeap> =<>+ SmallVec<Other, INLINE, Heap>);

implementation!([BoxHeap: Allocator] for SmallVec<Item, INLINE, Heap> =? Box<[Other], BoxHeap>);
implementation!([BoxHeap: Allocator] for Box<[Item], BoxHeap> =? SmallVec<Other, INLINE, Heap>);
implementation!([BoxHeap: Allocator] for SmallVec<Item, INLINE, Heap> =?+ Box<[Other], BoxHeap>);
implementation!([BoxHeap: Allocator] for Box<[Item], BoxHeap> =?+ SmallVec<Other, INLINE, Heap>);
implementation!([BoxHeap: Allocator] for SmallVec<Item, INLINE, Heap> =<> Box<[Other], BoxHeap>);
implementation!([BoxHeap: Allocator] for Box<[Item], BoxHeap> =<> SmallVec<Other, INLINE, Heap>);
implementation!([BoxHeap: Allocator] for SmallVec<Item, INLINE, Heap> =<>+ Box<[Other], BoxHeap>);
implementation!([BoxHeap: Allocator] for Box<[Item], BoxHeap> =<>+ SmallVec<Other, INLINE, Heap>);

implementation!([] for SmallVec<Item, INLINE, Heap> =? Cow<'_, [Other]> where Other: Clone);
implementation!([] for Cow<'_, [Item]> =? SmallVec<Other, INLINE, Heap> where Item: Clone);
implementation!([] for SmallVec<Item, INLINE, Heap> =?+ Cow<'_, [Other]> where Other: Clone);
implementation!([] for Cow<'_, [Item]> =?+ SmallVec<Other, INLINE, Heap> where Item: Clone);
implementation!([] for SmallVec<Item, INLINE, Heap> =<> Cow<'_, [Other]> where Other: Clone);
implementation!([] for Cow<'_, [Item]> =<> SmallVec<Other, INLINE, Heap> where Item: Clone);
implementation!([] for SmallVec<Item, INLINE, Heap> =<>+ Cow<'_, [Other]> where Other: Clone);
implementation!([] for Cow<'_, [Item]> =<>+ SmallVec<Other, INLINE, Heap> where Item: Clone);

impl<Item: PartialEq<Other>, Other, const INLINE: usize, Heap: Allocator>
    PartialEq<SmallVec<Other, INLINE, Heap>> for VecDeque<Item>
{
    #[inline]
    fn eq(&self, other: &SmallVec<Other, INLINE, Heap>) -> bool {
        let (first, second) = self.as_slices();
        let Some((before, after)) = other.split_at_checked(first.len()) else {
            return false;
        };
        first == before && second == after
    }
}
impl<Item: PartialEq<Other>, Other, const INLINE: usize, Heap: Allocator> PartialEq<VecDeque<Other>>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn eq(&self, other: &VecDeque<Other>) -> bool {
        let (first, second) = other.as_slices();
        let Some((before, after)) = self.split_at_checked(first.len()) else {
            return false;
        };
        before == first && after == second
    }
}
#[cfg(feature = "equivalent")]
impl<Item: Equivalent<Other>, Other, const INLINE: usize, Heap: Allocator>
    Equivalent<SmallVec<Other, INLINE, Heap>> for VecDeque<Item>
{
    #[inline]
    fn equivalent(&self, key: &SmallVec<Other, INLINE, Heap>) -> bool {
        let (first, second) = self.as_slices();
        let Some((before, after)) = key.split_at_checked(first.len()) else {
            return false;
        };
        first.len() == before.len()
            && first
                .iter()
                .zip(before)
                .all(|(item, key)| item.equivalent(key))
            && second.len() == after.len()
            && second
                .iter()
                .zip(after)
                .all(|(item, key)| item.equivalent(key))
    }
}
#[cfg(feature = "equivalent")]
impl<Item: Equivalent<Other>, Other, const INLINE: usize, Heap: Allocator>
    Equivalent<VecDeque<Other>> for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn equivalent(&self, key: &VecDeque<Other>) -> bool {
        let (first, second) = key.as_slices();
        let Some((before, after)) = self.split_at_checked(first.len()) else {
            return false;
        };
        first.len() == before.len()
            && first
                .iter()
                .zip(before)
                .all(|(item, key)| key.equivalent(item))
            && second.len() == after.len()
            && second
                .iter()
                .zip(after)
                .all(|(item, key)| key.equivalent(item))
    }
}
impl<Item: PartialOrd<Other>, Other, const INLINE: usize, Heap: Allocator>
    PartialOrd<SmallVec<Other, INLINE, Heap>> for VecDeque<Item>
{
    #[inline(always)]
    fn partial_cmp(&self, other: &SmallVec<Other, INLINE, Heap>) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}
impl<Item: PartialOrd<Other>, Other, const INLINE: usize, Heap: Allocator>
    PartialOrd<VecDeque<Other>> for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn partial_cmp(&self, other: &VecDeque<Other>) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}
#[cfg(feature = "equivalent")]
impl<Item: Comparable<Other>, Other, const INLINE: usize, Heap: Allocator>
    Comparable<SmallVec<Other, INLINE, Heap>> for VecDeque<Item>
{
    #[inline]
    fn compare(&self, key: &SmallVec<Other, INLINE, Heap>) -> Ordering {
        let (first, second) = self.as_slices();
        first
            .iter()
            .chain(second.iter())
            .map(|item| item)
            .zip(key.iter())
            .map(|(item, key)| item.compare(key))
            .find(|&ordering| ordering != Ordering::Equal)
            .unwrap_or_else(|| self.len().cmp(&key.len()))
    }
}
#[cfg(feature = "equivalent")]
impl<Item: Comparable<Other>, Other, const INLINE: usize, Heap: Allocator>
    Comparable<VecDeque<Other>> for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn compare(&self, key: &VecDeque<Other>) -> Ordering {
        let (first, second) = key.as_slices();
        self.iter()
            .zip(first.iter().chain(second.iter()))
            .map(|(item, key)| item.compare(key))
            .find(|&ordering| ordering != Ordering::Equal)
            .unwrap_or_else(|| self.len().cmp(&key.len()))
    }
}
