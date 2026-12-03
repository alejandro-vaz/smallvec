use {
    super::super::{
        SmallVec,
        locatedlength::LocatedLength,
        rawsmallvec::RawSmallVec
    },
    alloc::alloc::Global,
    core::{
        alloc::Allocator,
        mem::{
            ManuallyDrop,
            MaybeUninit
        }
    },
    heapless::{
        Deque,
        vec::Vec
    }
};

impl<Item, const INLINE: usize> From<Vec<Item, INLINE, usize>> for SmallVec<Item, INLINE, Global> {
    #[inline]
    fn from(value: Vec<Item, INLINE, usize>) -> Self {
        let mut vector = ManuallyDrop::new(value);
        SmallVec {
            length: LocatedLength::new(vector.len(), false),
            rawsmallvec: RawSmallVec {
                inline: ManuallyDrop::new(unsafe {
                    vector
                        .as_mut_ptr()
                        .cast::<[MaybeUninit<Item>; INLINE]>()
                        .read()
                })
            },
            allocator: Global
        }
    }
}
impl<Item, const INLINE: usize, Heap: Allocator> TryFrom<SmallVec<Item, INLINE, Heap>>
    for Vec<Item, INLINE, usize>
{
    type Error = SmallVec<Item, INLINE, Heap>;

    #[inline]
    fn try_from(
        smallvec: SmallVec<Item, INLINE, Heap>
    ) -> Result<Vec<Item, INLINE, usize>, SmallVec<Item, INLINE, Heap>> {
        if !smallvec.spilled() {
            let mut vector = Vec::new();
            vector.extend(smallvec);
            Ok(vector)
        } else {
            Err(smallvec)
        }
    }
}

impl<Item, const INLINE: usize> From<Deque<Item, INLINE>> for SmallVec<Item, INLINE, Global> {
    #[inline]
    fn from(value: Deque<Item, INLINE>) -> Self {
        let mut deque = ManuallyDrop::new(value);
        let pointer = {
            let reference = deque.make_contiguous();
            &raw const *reference
        };
        SmallVec {
            length: LocatedLength::new(pointer.len(), false),
            rawsmallvec: RawSmallVec {
                inline: ManuallyDrop::new(unsafe {
                    pointer.cast::<[MaybeUninit<Item>; INLINE]>().read()
                })
            },
            allocator: Global
        }
    }
}
impl<Item, const INLINE: usize, Heap: Allocator> TryFrom<SmallVec<Item, INLINE, Heap>>
    for Deque<Item, INLINE>
{
    type Error = SmallVec<Item, INLINE, Heap>;

    #[inline]
    fn try_from(
        smallvec: SmallVec<Item, INLINE, Heap>
    ) -> Result<Deque<Item, INLINE>, SmallVec<Item, INLINE, Heap>> {
        if !smallvec.spilled() {
            let mut deque = Deque::new();
            deque.extend(smallvec);
            Ok(deque)
        } else {
            Err(smallvec)
        }
    }
}
