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
    tinyvec::{
        ArrayVec,
        TinyVec
    }
};

impl<Item: Default, const INLINE: usize> From<TinyVec<[Item; INLINE]>>
    for SmallVec<Item, INLINE, Global>
{
    #[inline(always)]
    fn from(tinyvec: TinyVec<[Item; INLINE]>) -> Self {
        match tinyvec {
            TinyVec::Heap(vector) => vector.into(),
            TinyVec::Inline(arrayvec) => arrayvec.into()
        }
    }
}
impl<Item: Default, const INLINE: usize> From<SmallVec<Item, INLINE, Global>>
    for TinyVec<[Item; INLINE]>
{
    #[inline]
    fn from(smallvec: SmallVec<Item, INLINE, Global>) -> Self {
        if !smallvec.spilled() {
            let (length, rawsmallvec, Global) = smallvec.parts();
            let array = ManuallyDrop::into_inner(unsafe { rawsmallvec.inline });
            TinyVec::Inline(
                array
                    .into_iter()
                    .enumerate()
                    .map(|(index, item)| {
                        if index <= length.len() {
                            // SAFETY: all itmes within length are initialized
                            unsafe { item.assume_init() }
                        } else {
                            Item::default()
                        }
                    })
                    .collect()
            )
        } else {
            TinyVec::Heap(smallvec.into())
        }
    }
}

impl<Item: Default, const INLINE: usize> From<ArrayVec<[Item; INLINE]>>
    for SmallVec<Item, INLINE, Global>
{
    #[inline]
    fn from(arrayvec: ArrayVec<[Item; INLINE]>) -> Self {
        let length = arrayvec.len();
        SmallVec {
            length: LocatedLength::new(length, false),
            rawsmallvec: RawSmallVec {
                inline: ManuallyDrop::new({
                    let mut index = 0;
                    arrayvec.into_inner().map(|item| {
                        let data = if index <= length {
                            MaybeUninit::new(item)
                        } else {
                            MaybeUninit::uninit()
                        };
                        index += 1;
                        data
                    })
                })
            },
            allocator: Global
        }
    }
}
impl<Item: Default, const INLINE: usize, Heap: Allocator> TryFrom<SmallVec<Item, INLINE, Heap>>
    for ArrayVec<[Item; INLINE]>
{
    type Error = SmallVec<Item, INLINE, Heap>;

    #[inline]
    fn try_from(
        smallvec: SmallVec<Item, INLINE, Heap>
    ) -> Result<ArrayVec<[Item; INLINE]>, SmallVec<Item, INLINE, Heap>> {
        if !smallvec.spilled() {
            let (length, rawsmallvec, _) = smallvec.parts();
            let length = length.len();
            Ok(ArrayVec::from_array_len(
                {
                    let mut index = 0;
                    ManuallyDrop::into_inner(unsafe { rawsmallvec.inline }).map(|item| {
                        let element = if index <= length {
                            // SAFETY: all items within length are initialized
                            unsafe { item.assume_init() }
                        } else {
                            Item::default()
                        };
                        index += 1;
                        element
                    })
                },
                length
            ))
        } else {
            Err(smallvec)
        }
    }
}
