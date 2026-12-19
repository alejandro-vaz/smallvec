use crate::locatedlength::LocatedLength;

/// Keeps the length of a `SmallVec` in a local variable while elements are
/// being written, and commits it (keeping the storage tag) on drop, including
/// when unwinding because an iterator, `Clone` impl or closure panicked.
///
/// The storage location cannot change while this guard is alive.
pub struct SetLenOnDrop<'valid, Item> {
    length: &'valid mut LocatedLength<Item>,
    pub len: usize,
    spilled: bool
}

impl<'valid, Item> SetLenOnDrop<'valid, Item> {
    #[inline(always)]
    pub fn new(length: &'valid mut LocatedLength<Item>) -> Self {
        let (len, spilled) = length.parts();
        Self {
            length,
            len,
            spilled
        }
    }
}

impl<Item> Drop for SetLenOnDrop<'_, Item> {
    #[inline(always)]
    fn drop(&mut self) { *self.length = LocatedLength::new(self.len, self.spilled); }
}
