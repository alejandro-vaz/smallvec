use {
    super::SmallVec,
    malloc_size_of::{
        MallocShallowSizeOf,
        MallocSizeOf,
        MallocSizeOfOps
    },
    std::alloc::System
};

impl<Item, const INLINE: usize> MallocShallowSizeOf for SmallVec<Item, INLINE, System> {
    #[inline]
    fn shallow_size_of(&self, operations: &mut MallocSizeOfOps) -> usize {
        if self.spilled() {
            unsafe { operations.malloc_size_of(self.as_ptr()) }
        } else {
            0
        }
    }
}

impl<Item: MallocSizeOf, const INLINE: usize> MallocSizeOf for SmallVec<Item, INLINE, System> {
    #[inline(always)]
    fn size_of(&self, operations: &mut MallocSizeOfOps) -> usize {
        self.shallow_size_of(operations)
            + self
                .iter()
                .map(|item| item.size_of(operations))
                .sum::<usize>()
    }
}
