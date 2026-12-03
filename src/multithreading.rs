use {
    super::SmallVec,
    core::alloc::Allocator
};

unsafe impl<Item: Send, const INLINE: usize, Heap: Allocator + Send> Send
    for SmallVec<Item, INLINE, Heap>
{
}
unsafe impl<Item: Sync, const INLINE: usize, Heap: Allocator + Sync> Sync
    for SmallVec<Item, INLINE, Heap>
{
}
