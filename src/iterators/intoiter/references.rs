#[cfg(feature = "stable-deref")]
use stable_deref_trait::StableDeref;
use {
    super::IntoIter,
    core::{
        alloc::Allocator,
        borrow::{
            Borrow,
            BorrowMut
        },
        ops::{
            Deref,
            DerefMut
        },
        slice::{
            from_raw_parts,
            from_raw_parts_mut
        }
    }
};
#[cfg(feature = "nightly")]
use {
    add_syntax::prepend,
    core::ops::DerefPure as Pure
};

#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item, const INLINE: usize, Heap: Allocator> AsRef<[Item]> for IntoIter<Item, INLINE, Heap> {
    #[inline]
    fn as_ref(&self) -> &[Item] {
        let (end, spilled) = self.length.parts();
        // SAFETY: `end` tells which buffer is active, and the members in
        // `self.begin..end` are all initialized. So the pointer arithmetic is
        // valid, and so is the construction of the slice
        unsafe {
            from_raw_parts(
                self.rawsmallvec.as_ptr(spilled).add(self.position),
                end - self.position
            )
        }
    }
}
#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item, const INLINE: usize, Heap: Allocator> AsMut<[Item]> for IntoIter<Item, INLINE, Heap> {
    #[inline]
    fn as_mut(&mut self) -> &mut [Item] {
        let (end, spilled) = self.length.parts();
        // SAFETY: see above
        unsafe {
            from_raw_parts_mut(
                self.rawsmallvec.as_mut_ptr(spilled).add(self.position),
                end - self.position
            )
        }
    }
}

#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item, const INLINE: usize, Heap: Allocator> Borrow<[Item]> for IntoIter<Item, INLINE, Heap> {
    #[inline(always)]
    fn borrow(&self) -> &[Item] { self.as_ref() }
}
#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item, const INLINE: usize, Heap: Allocator> BorrowMut<[Item]>
    for IntoIter<Item, INLINE, Heap>
{
    #[inline(always)]
    fn borrow_mut(&mut self) -> &mut [Item] { self.as_mut() }
}

#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item, const INLINE: usize, Heap: Allocator> Deref for IntoIter<Item, INLINE, Heap> {
    type Target = [Item];

    #[inline(always)]
    fn deref(&self) -> &Self::Target { self.as_ref() }
}
#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item, const INLINE: usize, Heap: Allocator> DerefMut for IntoIter<Item, INLINE, Heap> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target { self.as_mut() }
}
#[cfg(feature = "nightly")]
unsafe impl<Item, const INLINE: usize, Heap: Allocator> Pure for IntoIter<Item, INLINE, Heap> {}
#[cfg(feature = "stable-deref")]
unsafe impl<Item, Heap: Allocator> StableDeref for IntoIter<Item, 0, Heap> {}
