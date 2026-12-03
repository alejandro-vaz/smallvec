use {
    super::super::SmallVec,
    alloc::alloc::Global,
    arrayvec::ArrayVec,
    core::{
        alloc::Allocator,
        mem::ManuallyDrop,
        ptr::copy_nonoverlapping
    }
};

impl<Item, const INLINE: usize, const LENGTH: usize> From<ArrayVec<Item, LENGTH>>
    for SmallVec<Item, INLINE, Global>
{
    #[inline]
    fn from(mut arrayvec: ArrayVec<Item, LENGTH>) -> Self {
        let length = arrayvec.len();
        // SAFETY: we move the elements out of the arrayvec
        unsafe {
            arrayvec.set_len(0);
        }
        let mut smallvec = if const { LENGTH <= INLINE } || length <= INLINE {
            SmallVec::new()
        } else {
            SmallVec::with_capacity(length)
        };
        // SAFETY: we move the elements to the smallvec which is guaranteed to
        // have a capacity of more the length
        unsafe {
            copy_nonoverlapping(arrayvec.as_ptr(), smallvec.as_mut_ptr(), length);
        }
        smallvec
    }
}
impl<Item, const INLINE: usize, Heap: Allocator> TryFrom<SmallVec<Item, INLINE, Heap>>
    for ArrayVec<Item, INLINE>
{
    type Error = SmallVec<Item, INLINE, Heap>;

    #[inline]
    fn try_from(
        smallvec: SmallVec<Item, INLINE, Heap>
    ) -> Result<ArrayVec<Item, INLINE>, SmallVec<Item, INLINE, Heap>> {
        if !smallvec.spilled() {
            let (length, rawsmallvec, _) = smallvec.parts();
            // SAFETY: inline is the active variant since smallvec is spilled
            let array = ManuallyDrop::into_inner(unsafe { rawsmallvec.inline });
            let mut arrayvec = ArrayVec::from(array);
            unsafe {
                arrayvec.set_len(length.len());
            }
            Ok(arrayvec
                .into_iter()
                .map(|item| unsafe { item.assume_init() })
                .collect())
        } else {
            Err(smallvec)
        }
    }
}
