use {
    super::super::{
        DropGuard,
        SmallVec
    },
    alloc::{
        alloc::Global,
        vec::Vec
    },
    core::mem::ManuallyDrop
};

impl<Item: Clone, const INLINE: usize> From<&[Item]> for SmallVec<Item, INLINE, Global> {
    #[inline]
    fn from(slice: &[Item]) -> Self {
        if size_of::<Item>() == 0 || slice.len() <= INLINE {
            let mut smallvec = Self::new();
            let destination = smallvec.as_mut_ptr();
            let mut guard = DropGuard {
                pointer: destination,
                length: 0
            };
            let length = slice.len();
            for index in 0..length {
                // SAFETY: The caller ensures that the slice length is smaller
                // than or equal to the inline length.
                unsafe {
                    destination
                        .add(index)
                        .write((*slice.as_ptr().add(index)).clone());
                }
                guard.length += 1;
            }
            _ = ManuallyDrop::new(guard);
            // SAFETY: The elements were initialized in the loop above.
            unsafe {
                smallvec.set_len(length);
            }
            smallvec
        } else {
            Vec::from(slice).into()
        }
    }
}

impl<Item: Clone, const INLINE: usize> From<&mut [Item]> for SmallVec<Item, INLINE, Global> {
    #[inline(always)]
    fn from(slice: &mut [Item]) -> Self { From::<&[Item]>::from(slice) }
}
