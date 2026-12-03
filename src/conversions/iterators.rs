use {
    super::super::{
        SmallVec,
        iterators::intoiter::IntoIter
    },
    alloc::alloc::Global,
    core::{
        alloc::Allocator,
        slice::{
            Iter,
            IterMut
        }
    }
};

impl<Item, const INLINE: usize, Heap: Allocator> IntoIterator for SmallVec<Item, INLINE, Heap> {
    type IntoIter = IntoIter<Item, INLINE, Heap>;
    type Item = Item;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        let (length, rawsmallvec, allocator) = self.parts();
        IntoIter {
            rawsmallvec,
            allocator,
            position: 0,
            length
        }
    }
}

impl<'valid, Item, const INLINE: usize, Heap: Allocator> IntoIterator
    for &'valid SmallVec<Item, INLINE, Heap>
{
    type IntoIter = Iter<'valid, Item>;
    type Item = &'valid Item;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

impl<'valid, Item, const INLINE: usize, Heap: Allocator> IntoIterator
    for &'valid mut SmallVec<Item, INLINE, Heap>
{
    type IntoIter = IterMut<'valid, Item>;
    type Item = &'valid mut Item;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter_mut() }
}

impl<Item, const INLINE: usize> FromIterator<Item> for SmallVec<Item, INLINE, Global> {
    #[inline]
    fn from_iter<Iterable: IntoIterator<Item = Item>>(iterable: Iterable) -> Self {
        let iterator = iterable.into_iter();
        let mut smallvec = Self::with_capacity(iterator.size_hint().0);
        smallvec.extend(iterator);
        smallvec
    }
}
