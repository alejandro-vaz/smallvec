use {
    super::SmallVec,
    core::alloc::Allocator
};

impl<Item, const INLINE: usize, Heap: Allocator> Extend<Item> for SmallVec<Item, INLINE, Heap> {
    #[inline]
    fn extend<Iterable: IntoIterator<Item = Item>>(&mut self, iterable: Iterable) {
        let mut iterator = iterable.into_iter();
        let mut capacity = self.capacity();
        while let Some(element) = iterator.next() {
            let length = self.len();
            if length == capacity {
                self.reserve(iterator.size_hint().0.saturating_add(1));
                capacity = self.capacity();
            }
            unsafe {
                self.as_mut_ptr().add(length).write(element);
                self.length.increase(1);
            }
        }
    }
}

impl<'valid, Item: Clone + 'valid, const INLINE: usize, Heap: Allocator> Extend<&'valid Item>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn extend<Iterable: IntoIterator<Item = &'valid Item>>(&mut self, iterable: Iterable) {
        self.extend(iterable.into_iter().cloned())
    }
}

impl<'valid, Item: Clone + 'valid, const INLINE: usize, Heap: Allocator> Extend<&'valid mut Item>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn extend<Iterable: IntoIterator<Item = &'valid mut Item>>(&mut self, iterable: Iterable) {
        self.extend(iterable.into_iter().map(|reference| &*reference).cloned())
    }
}
