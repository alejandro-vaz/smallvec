use {
    super::SmallVec,
    core::{
        alloc::Allocator,
        ops::{
            Index,
            IndexMut
        },
        slice::SliceIndex
    }
};

impl<Item, const INLINE: usize, Heap: Allocator, Indexable: SliceIndex<[Item]>> Index<Indexable>
    for SmallVec<Item, INLINE, Heap>
{
    type Output = Indexable::Output;

    #[inline(always)]
    fn index(&self, index: Indexable) -> &Self::Output { &self.as_ref()[index] }
}

impl<Item, const INLINE: usize, Heap: Allocator, Indexable: SliceIndex<[Item]>> IndexMut<Indexable>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn index_mut(&mut self, index: Indexable) -> &mut Self::Output { &mut self.as_mut()[index] }
}
