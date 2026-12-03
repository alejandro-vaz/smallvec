use {
    super::super::SmallVec,
    alloc::{
        alloc::Global,
        vec::Vec
    },
    core::{
        alloc::Allocator,
        mem::ManuallyDrop,
        ptr::copy_nonoverlapping
    }
};

impl<Item: Clone, const INLINE: usize, const LENGTH: usize> From<&[Item; LENGTH]>
    for SmallVec<Item, INLINE, Global>
{
    #[inline(always)]
    fn from(slice: &[Item; LENGTH]) -> Self { From::<&[Item]>::from(slice) }
}

impl<Item: Clone, const INLINE: usize, const LENGTH: usize> From<&mut [Item; LENGTH]>
    for SmallVec<Item, INLINE, Global>
{
    #[inline(always)]
    fn from(slice: &mut [Item; LENGTH]) -> Self { From::<&[Item]>::from(slice) }
}

impl<Item, const INLINE: usize, const LENGTH: usize> From<[Item; LENGTH]>
    for SmallVec<Item, INLINE, Global>
{
    #[inline]
    fn from(array: [Item; LENGTH]) -> Self {
        if const { LENGTH <= INLINE } {
            let mut smallvec = Self::new();
            // SAFETY: INLINE <= smallvec.capacity()
            unsafe {
                copy_nonoverlapping(
                    ManuallyDrop::new(array).as_ptr(),
                    smallvec.rawsmallvec.as_mut_ptr_inline(),
                    LENGTH
                );
                smallvec.set_len(LENGTH);
            }
            smallvec
        } else {
            Vec::from(array).into()
        }
    }
}
impl<Item, const INLINE: usize, Heap: Allocator> TryFrom<SmallVec<Item, INLINE, Heap>>
    for [Item; INLINE]
{
    type Error = SmallVec<Item, INLINE, Heap>;

    #[inline]
    fn try_from(
        smallvec: SmallVec<Item, INLINE, Heap>
    ) -> Result<[Item; INLINE], SmallVec<Item, INLINE, Heap>> {
        if !smallvec.spilled() && smallvec.len() == INLINE {
            let (_, rawsmallvec, _) = smallvec.parts();
            // SAFETY: inline is the active variant as the smallvec is not
            // spilled
            let array = ManuallyDrop::into_inner(unsafe { rawsmallvec.inline });
            // SAFETY: all items are initialized
            Ok(array.map(|item| unsafe { item.assume_init() }))
        } else {
            Err(smallvec)
        }
    }
}
