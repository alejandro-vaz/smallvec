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
    heapless::{
        LenType,
        deque::Deque,
        vec::Vec
    }
};

implementation!([const LENGTH: usize, Length: LenType] for SmallVec<Item, INLINE, Heap> =? Vec<Other, LENGTH, Length>);
implementation!([const LENGTH: usize, Length: LenType] for Vec<Item, LENGTH, Length> =? SmallVec<Other, INLINE, Heap>);
implementation!([const LENGTH: usize, Length: LenType] for SmallVec<Item, INLINE, Heap> =?+ Vec<Other, LENGTH, Length>);
implementation!([const LENGTH: usize, Length: LenType] for Vec<Item, LENGTH, Length> =?+ SmallVec<Other, INLINE, Heap>);
implementation!([const LENGTH: usize, Length: LenType] for SmallVec<Item, INLINE, Heap> =<> Vec<Other, LENGTH, Length>);
implementation!([const LENGTH: usize, Length: LenType] for Vec<Item, LENGTH, Length> =<> SmallVec<Other, INLINE, Heap>);
implementation!([const LENGTH: usize, Length: LenType] for SmallVec<Item, INLINE, Heap> =<>+ Vec<Other, LENGTH, Length>);
implementation!([const LENGTH: usize, Length: LenType] for Vec<Item, LENGTH, Length> =<>+ SmallVec<Other, INLINE, Heap>);

impl<Item: PartialEq<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    PartialEq<SmallVec<Other, INLINE, Heap>> for Deque<Item, LENGTH>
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
impl<Item: PartialEq<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    PartialEq<Deque<Other, LENGTH>> for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn eq(&self, other: &Deque<Other, LENGTH>) -> bool {
        let (first, second) = other.as_slices();
        let Some((before, after)) = self.split_at_checked(first.len()) else {
            return false;
        };
        before == first && after == second
    }
}
impl<Item: Equivalent<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    Equivalent<SmallVec<Other, INLINE, Heap>> for Deque<Item, LENGTH>
{
    #[inline]
    fn equivalent(&self, key: &SmallVec<Other, INLINE, Heap>) -> bool {
        self.len() == key.len()
            && self
                .iter()
                .zip(key.iter())
                .all(|(item, key)| item.equivalent(key))
    }
}
impl<Item: Equivalent<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    Equivalent<Deque<Other, LENGTH>> for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn equivalent(&self, key: &Deque<Other, LENGTH>) -> bool {
        self.len() == key.len()
            && self
                .iter()
                .zip(key.iter())
                .all(|(item, key)| item.equivalent(key))
    }
}
impl<Item: PartialOrd<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    PartialOrd<SmallVec<Other, INLINE, Heap>> for Deque<Item, LENGTH>
{
    #[inline]
    fn partial_cmp(&self, other: &SmallVec<Other, INLINE, Heap>) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}
impl<Item: PartialOrd<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    PartialOrd<Deque<Other, LENGTH>> for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn partial_cmp(&self, other: &Deque<Other, LENGTH>) -> Option<Ordering> {
        self.iter().partial_cmp(other.iter())
    }
}
impl<Item: Comparable<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    Comparable<SmallVec<Other, INLINE, Heap>> for Deque<Item, LENGTH>
{
    #[inline]
    fn compare(&self, key: &SmallVec<Other, INLINE, Heap>) -> Ordering {
        self.iter()
            .zip(key.iter())
            .map(|(item, key)| item.compare(key))
            .find(|&ordering| ordering != Ordering::Equal)
            .unwrap_or_else(|| self.len().cmp(&key.len()))
    }
}
impl<Item: Comparable<Other>, Other, const INLINE: usize, const LENGTH: usize, Heap: Allocator>
    Comparable<Deque<Other, LENGTH>> for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn compare(&self, key: &Deque<Other, LENGTH>) -> Ordering {
        self.iter()
            .zip(key.iter())
            .map(|(item, key)| item.compare(key))
            .find(|&ordering| ordering != Ordering::Equal)
            .unwrap_or_else(|| self.len().cmp(&key.len()))
    }
}
