pub mod array;
#[cfg(feature = "arrayvec")]
pub mod arrayvec;
pub mod collections;
#[cfg(feature = "heapless")]
pub mod heapless;
#[cfg(feature = "rkyv")]
pub mod rkyv;
pub mod slice;
#[cfg(feature = "tinyvec")]
pub mod tinyvec;

use {
    super::SmallVec,
    core::{
        alloc::Allocator,
        cmp::Ordering
    }
};

#[cfg_attr(not(feature = "equivalent"), allow(unused_macro_rules))]
macro_rules! implementation {
    ([$($generics:tt)*] for $left:ty =? $right:ty $(where $typename:ty: $bound:ident)?) => {
        impl<
            Item: PartialEq<Other>,
            Other,
            Heap: Allocator,
            const INLINE: usize,
            $($generics)*
        > PartialEq<$right> for $left $(where $typename: $bound)? {
            #[inline(always)]
            fn eq(&self, other: &$right) -> bool {
                *AsRef::<[Item]>::as_ref(self) == *AsRef::<[Other]>::as_ref(other)
            }
        }
    };
    ([$($generics:tt)*] for $left:ty =<> $right:ty $(where $typename:ty: $bound:ident)?) => {
        impl<
            Item: PartialOrd<Other>,
            Other,
            Heap: Allocator,
            const INLINE: usize,
            $($generics)*
        > PartialOrd<$right> for $left $(where $typename: $bound)? {
            #[inline(always)]
            fn partial_cmp(&self, other: &$right) -> Option<Ordering> {
                AsRef::<[Item]>::as_ref(self).iter().partial_cmp(AsRef::<[Other]>::as_ref(other))
            }
        }
    };
    ([$($generics:tt)*] for $left:ty =?+ $right:ty $(where $typename:ty: $bound:ident)?) => {
        #[cfg(feature = "equivalent")]
        impl<
            Item: Equivalent<Other>,
            Other,
            Heap: Allocator,
            const INLINE: usize,
            $($generics)*
        > Equivalent<$right> for $left $(where $typename: $bound)? {
            #[inline]
            fn equivalent(&self, key: &$right) -> bool {
                self.len() == key.len() && self.iter()
                    .zip(AsRef::<[Other]>::as_ref(key))
                    .all(|(item, key)| item.equivalent(key))
            }
        }
    };
    ([$($generics:tt)*] for $left:ty =<>+ $right:ty $(where $typename:ty: $bound:ident)?) => {
        #[cfg(feature = "equivalent")]
        impl<
            Item: Comparable<Other>,
            Other,
            Heap: Allocator,
            const INLINE: usize,
            $($generics)*
        > Comparable<$right> for $left $(where $typename: $bound)? {
            #[inline]
            fn compare(&self, other: &$right) -> Ordering {
                self.iter()
                    .zip(AsRef::<[Other]>::as_ref(other))
                    .map(|(item, key)| item.compare(key))
                    .find(|&ordering| ordering != Ordering::Equal)
                    .unwrap_or_else(|| self.len().cmp(&other.len()))
            }
        }
    }
}
pub(crate) use implementation;

implementation!([const LENGTH: usize, Assigner: Allocator] for SmallVec<Item, INLINE, Heap> =? SmallVec<Other, LENGTH, Assigner>);
impl<Item: Eq, const INLINE: usize, Heap: Allocator> Eq for SmallVec<Item, INLINE, Heap> {}
implementation!([const LENGTH: usize, Assigner: Allocator] for SmallVec<Item, INLINE, Heap> =<> SmallVec<Other, LENGTH, Assigner>);
impl<Item: Ord, const INLINE: usize, Heap: Allocator> Ord for SmallVec<Item, INLINE, Heap> {
    #[inline(always)]
    fn cmp(&self, other: &SmallVec<Item, INLINE, Heap>) -> Ordering {
        self.as_ref().cmp(other.as_ref())
    }
}
