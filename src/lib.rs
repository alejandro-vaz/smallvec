#![doc = include_str!("../README.md")]
#![no_std]
#![cfg_attr(
    feature = "nightly",
    feature(
        deref_pure_trait,
        dropck_eyepatch,
        const_trait_impl,
        const_convert,
        const_alloc_error,
        trusted_len,
        derive_const,
        const_clone,
        const_default,
        allocator_ext
    )
)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "borsh")]
mod borsh;
mod comparisons;
mod conversions;
mod error;
mod extensions;
mod iterators;
mod locatedlength;
#[cfg(feature = "malloc-size-of")]
mod mallocsizeof;
mod multithreading;
mod outlives;
mod range;
mod rawsmallvec;
mod references;
#[cfg(feature = "rkyv")]
mod rkyv;
#[cfg(feature = "serde")]
mod serde;
#[cfg(feature = "zerocopy")]
mod zerocopy;

#[cfg(any(feature = "internals", feature = "nightly"))]
use add_syntax::prepend;
#[cfg(any(feature = "schemars", feature = "proptest"))]
use alloc::vec::Vec;
#[cfg(feature = "arbitrary")]
use arbitrary::{
    Arbitrary,
    Result as Random,
    Unstructured,
    size_hint::and
};
#[cfg(feature = "bytemuck")]
use bytemuck::Zeroable;
#[cfg(feature = "bytes")]
use bytes::{
    Buf,
    BufMut,
    buf::UninitSlice
};
#[cfg(feature = "defmt")]
use defmt::{
    Format,
    Formatter as DeFormatter,
    write as dewrite
};
#[cfg(feature = "encase")]
use encase::impl_rts_array;
pub use error::SmallVecError;
#[cfg(feature = "internals")]
pub use iterators::intoiter::IntoIter;
#[cfg(feature = "proptest")]
use proptest::{
    arbitrary::Arbitrary as Proptest,
    collection::{
        SizeRange,
        VecStrategy,
        vec as create_vec
    },
    strategy::{
        Map as StrategyMap,
        Strategy
    }
};
#[cfg(feature = "std")]
use std::io::{
    Result as IoResult,
    Write
};
#[cfg(feature = "zeroize")]
use zeroize::Zeroize;
use {
    alloc::alloc::Global,
    core::{
        alloc::{
            Allocator,
            Layout
        },
        fmt::{
            Debug,
            Formatter,
            Result as Formatted
        },
        hash::{
            Hash,
            Hasher
        },
        iter::{
            repeat_n,
            repeat_with
        },
        mem::{
            ManuallyDrop,
            MaybeUninit
        },
        ops::{
            Range,
            RangeBounds
        },
        ptr::{
            NonNull,
            copy,
            copy_nonoverlapping,
            drop_in_place,
            slice_from_raw_parts_mut,
            swap
        },
        slice::{
            from_raw_parts,
            from_raw_parts_mut
        }
    },
    outlives::Outlives,
    range::range
};
#[cfg(feature = "schemars")]
use {
    alloc::borrow::Cow,
    schemars::{
        JsonSchema,
        Schema,
        SchemaGenerator
    }
};
#[cfg_attr(feature = "internals", prepend(pub))]
use {
    iterators::{
        drain::Drain,
        extractif::ExtractIf,
        splice::Splice
    },
    locatedlength::LocatedLength,
    rawsmallvec::RawSmallVec
};

#[doc = include_str!("../docs/SmallVec.md")]
pub struct SmallVec<Item, const INLINE: usize, Heap: Allocator = Global> {
    #[cfg(not(feature = "internals"))]
    #[doc = include_str!("../docs/SmallVec/length.md")]
    length: LocatedLength<Item>,
    #[cfg(not(feature = "internals"))]
    #[doc = include_str!("../docs/SmallVec/rawsmallvec.md")]
    rawsmallvec: RawSmallVec<Item, INLINE>,
    #[cfg(not(feature = "internals"))]
    #[doc = include_str!("../docs/SmallVec/allocator.md")]
    allocator: Heap,
    #[cfg(feature = "internals")]
    #[doc = include_str!("../docs/SmallVec/length.md")]
    pub length: LocatedLength<Item>,
    #[cfg(feature = "internals")]
    #[doc = include_str!("../docs/SmallVec/rawsmallvec.md")]
    pub rawsmallvec: RawSmallVec<Item, INLINE>,
    #[cfg(feature = "internals")]
    #[doc = include_str!("../docs/SmallVec/allocator.md")]
    pub allocator: Heap
}

#[allow(missing_docs)]
impl<Item, const INLINE: usize> SmallVec<Item, INLINE, Global> {
    #[inline(always)]
    pub const fn new() -> SmallVec<Item, INLINE, Global> { Self::new_in(Global) }

    #[inline(always)]
    pub fn try_with_capacity(capacity: usize) -> Result<Self, SmallVecError> {
        Self::try_with_capacity_in(capacity, Global)
    }

    #[inline(always)]
    #[track_caller]
    pub fn with_capacity(capacity: usize) -> Self { Self::with_capacity_in(capacity, Global) }

    #[inline]
    pub const fn inline<const S: usize>(elements: [Item; S]) -> Self {
        const {
            assert!(S <= INLINE);
        }

        // Although we create a new buffer, since S and INLINE are known at
        // compile time, even with `-C opt-level=1`, it gets optimized
        // as best as it could be. (Checked with <godbolt.org>)
        let mut buf: [MaybeUninit<Item>; INLINE] = [const { MaybeUninit::uninit() }; INLINE];

        // The elements are moved into `buf` and will be dropped by SmallVec.
        let elements = ManuallyDrop::new(elements);

        // SAFETY: `S <= INLINE` (asserted above), so `buf` has room for one
        // `[Item; S]`, with the same alignment as `Item`. `buf` and `elements`
        // are distinct locals, so they do not overlap. `elements` is wrapped
        // in `ManuallyDrop`, so the array is dropped exactly once, by SmallVec.
        unsafe {
            copy_nonoverlapping(
                &raw const elements,
                buf.as_mut_ptr().cast::<ManuallyDrop<[Item; S]>>(),
                1
            );
        }

        // SAFETY: all the members in 0..S are initialized
        Self {
            length: LocatedLength::new(S, false),
            rawsmallvec: RawSmallVec {
                inline: ManuallyDrop::new(buf)
            },
            allocator: Global
        }
    }

    /// Constructs a new `SmallVec` on the stack from a buffer without copying
    /// elements. Also sets the length. The user is responsible for ensuring
    /// that `length <= INLINE`.
    ///
    /// # Examples
    ///
    /// ```
    /// use {
    ///     smallvec::SmallVec,
    ///     std::mem::MaybeUninit
    /// };
    ///
    /// let buf = [1, 2, 3, 4, 5, 0, 0, 0];
    /// let sv = unsafe { SmallVec::inline_with_length_unchecked(buf.map(MaybeUninit::new), 5) };
    ///
    /// assert_eq!(&*sv, &[1, 2, 3, 4, 5]);
    /// ```
    ///
    /// # Safety
    ///
    /// `length <= INLINE`, and all the elements in `buf[..length]` must be
    /// initialized
    #[inline(always)]
    pub const unsafe fn inline_with_length_unchecked(
        buffer: [MaybeUninit<Item>; INLINE],
        length: usize
    ) -> Self {
        Self {
            length: LocatedLength::new(length, false),
            rawsmallvec: RawSmallVec {
                inline: ManuallyDrop::new(buffer)
            },
            allocator: Global
        }
    }
}

#[allow(missing_docs)]
impl<Item, const INLINE: usize, Heap: Allocator> SmallVec<Item, INLINE, Heap> {
    /// # Safety
    /// 
    /// nothing here yet
    #[inline(always)]
    pub const unsafe fn set_len(&mut self, length: usize) {
        self.length = LocatedLength::new(length, self.length.spilled());
    }

    #[inline(always)]    
    /// # Safety
    /// 
    /// nothing here yet
    pub const unsafe fn relocate(&mut self, spilled: bool) {
        self.length = LocatedLength::new(self.length.len(), spilled);
    }

    #[inline(always)]
    pub const fn inline_capacity() -> usize {
        if size_of::<Item>() == 0 {
            usize::MAX
        } else {
            INLINE
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> usize { self.length.len() }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool { self.len() == 0 }

    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        // SAFETY: the tag tells which member is active
        unsafe { self.rawsmallvec.capacity(self.length.spilled()) }
    }

    #[inline(always)]
    pub const fn spilled(&self) -> bool { self.length.spilled() }

    #[track_caller]
    #[inline]
    pub fn drain(&mut self, bounds: impl RangeBounds<usize>) -> Drain<'_, Item, INLINE, Heap> {
        let length = self.len();
        let Range {
            start,
            end
        } = range(bounds, length);
        unsafe {
            // SAFETY: `start <= length`
            self.set_len(start);

            // SAFETY: all the elements in `start..end` are initialized
            let range_slice = from_raw_parts(self.as_ptr().add(start), end - start);

            // SAFETY: all the elements in `end..length` are initialized
            Drain {
                tail_start: end,
                tail_len: length - end,
                iter: range_slice.iter(),
                // Since self is a &mut, passing it to a function would
                // invalidate the slice iterator.
                vec: NonNull::new_unchecked(self)
            }
        }
    }

    /// Creates an iterator which uses a closure to determine if element in the
    /// range should be removed.
    ///
    /// If the closure returns true, then the element is removed and yielded.
    /// If the closure returns false, the element will remain in the vector and
    /// will not be yielded by the iterator.
    ///
    /// Only elements that fall in the provided range are considered for
    /// extraction, but any elements after the range will still have to be
    /// moved if any element has been extracted.
    ///
    /// If the returned `ExtractIf` is not exhausted, e.g. because it is dropped
    /// without iterating or the iteration short-circuits, then the
    /// remaining elements will be retained. Use [`retain`] with a negated
    /// predicate if you do not need the returned iterator.
    ///
    /// [`retain`]: SmallVec::retain
    ///
    /// Using this method is equivalent to the following code:
    /// ```
    /// # use smallvec::SmallVec;
    /// # use std::cmp::min;
    /// # let some_predicate = |x: &mut i32| { *x == 2 || *x == 3 || *x == 6 };
    /// # let mut vec: SmallVec<i32, 8> = SmallVec::from(&[1i32, 2, 3, 4, 5, 6]);
    /// # let range = 1..4;
    /// let mut i = 0;
    /// while i < min(vec.len(), range.end) {
    ///     if some_predicate(&mut vec[i]) {
    ///         let val = vec.remove(i);
    ///         // your code here
    ///     } else {
    ///         i += 1;
    ///     }
    /// }
    ///
    /// # assert_eq!(vec, SmallVec::<i32, 8>::from(&[1i32, 4, 5]));
    /// ```
    ///
    /// But `extract_if` is easier to use. `extract_if` is also more efficient,
    /// because it can backshift the elements of the array in bulk.
    ///
    /// Note that `extract_if` also lets you mutate the elements passed to the
    /// filter closure, regardless of whether you choose to keep or remove
    /// them.
    ///
    /// # Panics
    ///
    /// If `range` is out of bounds.
    ///
    /// # Examples
    ///
    /// Splitting an array into evens and odds, reusing the original allocation:
    ///
    /// ```
    /// # use smallvec::SmallVec;
    /// let mut numbers: SmallVec<i32, 16> =
    ///     SmallVec::from(&[1i32, 2, 3, 4, 5, 6, 8, 9, 11, 13, 14, 15]);
    ///
    /// let evens = numbers
    ///     .extract_if(.., |x| *x % 2 == 0)
    ///     .collect::<SmallVec<i32, 16>>();
    /// let odds = numbers;
    ///
    /// assert_eq!(evens, SmallVec::<i32, 16>::from(&[2i32, 4, 6, 8, 14]));
    /// assert_eq!(
    ///     odds,
    ///     SmallVec::<i32, 16>::from(&[1i32, 3, 5, 9, 11, 13, 15])
    /// );
    /// ```
    ///
    /// Using the range argument to only process a part of the vector:
    ///
    /// ```
    /// # use smallvec::SmallVec;
    /// let mut items: SmallVec<i32, 16> = SmallVec::from(&[0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 2, 1, 2]);
    /// let ones = items
    ///     .extract_if(7.., |x| *x == 1)
    ///     .collect::<SmallVec<i32, 16>>();
    /// assert_eq!(
    ///     items,
    ///     SmallVec::<i32, 16>::from(&[0, 0, 0, 0, 0, 0, 0, 2, 2, 2])
    /// );
    /// assert_eq!(ones.len(), 3);
    /// ```
    #[inline]
    pub fn extract_if<Filter>(
        &mut self,
        bounds: impl RangeBounds<usize>,
        filter: Filter
    ) -> ExtractIf<'_, Item, INLINE, Filter, Heap>
    where
        Filter: FnMut(&mut Item) -> bool
    {
        let old_length = self.len();
        let Range {
            start,
            end
        } = range(bounds, old_length);

        // Guard against us getting leaked (leak amplification)
        unsafe {
            self.set_len(0);
        }

        ExtractIf {
            vec: self,
            idx: start,
            end,
            del: 0,
            old_len: old_length,
            pred: filter
        }
    }

    #[track_caller]
    #[inline(always)]
    pub fn splice<Range: RangeBounds<usize>, Iterable: IntoIterator<Item = Item>>(
        &mut self,
        range: Range,
        replacement: Iterable
    ) -> Splice<'_, Iterable::IntoIter, INLINE, Heap> {
        Splice {
            drain: self.drain(range),
            replacement: replacement.into_iter()
        }
    }

    #[inline(always)]
    pub fn push(&mut self, value: Item) { _ = self.push_mut(value); }

    #[inline]
    #[must_use]
    pub fn push_mut(&mut self, value: Item) -> &mut Item {
        let length = self.len();
        if length == self.capacity() {
            self.reserve(1);
        }

        // SAFETY: `length < capacity` after the reserve,
        //         so the offset stays in bounds of the allocation.
        let pointer = unsafe { self.as_mut_ptr().add(length) };
        // SAFETY: we allocated enough space in case it wasn't enough, so the
        // address is valid for writes.
        unsafe { pointer.write(value) };

        // LEGAL: all elements in `0..length + 1` are initialized.
        {
            // This block is an exact copy of `self.set_len`.
            // We have to do this so that Miri doesn't report a "Stacked
            // Borrows" rule violation. See PR/406

            // SAFETY: we have wrote the value to the address already
            unsafe {
                self.length.increase(1);
            }
        }

        // SAFETY: `pointer` is aligned, non-null and points to the element
        // initialized         above; the borrow is tied to `&mut self`,
        // so it is exclusive.
        unsafe { &mut *pointer }
    }

    #[inline(always)]
    pub fn pop(&mut self) -> Option<Item> {
        let length = self.len();
        if length == 0 {
            return None;
        }
        let new_len = length - 1;
        // SAFETY: new_len < length since length is non-zero and
        // we are returning ownership of the current value.
        unsafe {
            self.length.decrease(1);
        }
        // SAFETY: this element was initialized and we just gave up ownership of
        // it, so we can give it away
        let value = unsafe { self.as_mut_ptr().add(new_len).read() };
        Some(value)
    }

    #[inline(always)]
    pub fn pop_if(&mut self, condition: impl FnOnce(&mut Item) -> bool) -> Option<Item> {
        condition(self.last_mut()?).then(|| self.pop()).flatten()
    }

    #[inline(always)]
    #[track_caller]
    pub fn grow(&mut self, new_capacity: usize) {
        self.try_grow(new_capacity)
            .unwrap_or_else(SmallVecError::handle)
    }

    pub fn try_grow(&mut self, new_capacity: usize) -> Result<(), SmallVecError> {
        if size_of::<Item>() == 0 {
            return Ok(());
        }

        let (length, spilled) = self.length.parts();
        if new_capacity <= length {
            return Ok(());
        }

        if new_capacity > Self::inline_capacity() {
            // SAFETY: we checked all the preconditions
            let result = unsafe {
                self.rawsmallvec
                    .try_grow_raw(self.length, new_capacity, &self.allocator)
            };

            if result.is_ok() {
                // SAFETY: the allocation succeeded, so self.raw.heap is now
                // active
                self.length.relocate::<true>();
            }
            result
        } else {
            // new_capacity <= Self::inline_size()
            if spilled {
                unsafe {
                    // SAFETY: heap member is active
                    let pointer = self.rawsmallvec.heap;

                    // inline member is now active

                    // SAFETY: length <= new_capacity <= Self::inline_size()
                    // so the copy is within bounds of the inline member
                    copy_nonoverlapping(
                        pointer.as_ptr().cast(),
                        self.rawsmallvec.as_mut_ptr_inline(),
                        length
                    );
                    drop(DropDealloc {
                        pointer: pointer.cast(),
                        size_bytes: pointer.len() * size_of::<Item>(),
                        align: align_of::<Item>(),
                        allocator: &self.allocator
                    });
                    self.length.relocate::<false>();
                }
            }
            Ok(())
        }
    }

    #[inline(always)]
    #[track_caller]
    pub fn reserve(&mut self, additional: usize) {
        self.try_reserve(additional)
            .unwrap_or_else(SmallVecError::handle)
    }

    #[inline]
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), SmallVecError> {
        if additional > self.capacity() - self.len() {
            let required = self
                .len()
                .checked_add(additional)
                .ok_or(SmallVecError::CapacityOverflow)?;

            let double_capacity = self.capacity().saturating_mul(2);

            let new_capacity = required
                .max(double_capacity)
                .checked_next_power_of_two()
                .ok_or(SmallVecError::CapacityOverflow)?;

            self.try_grow(new_capacity)
        } else {
            Ok(())
        }
    }

    #[inline]
    pub fn shrink_to_fit(&mut self) {
        let (length, spilled) = self.length.parts();
        if !spilled {
            return;
        }
        if length <= Self::inline_capacity() {
            // SAFETY: spilled is true, so the heap member is active
            unsafe {
                let pointer = self.rawsmallvec.heap;
                copy_nonoverlapping(
                    pointer.as_ptr().cast(),
                    self.rawsmallvec.as_mut_ptr_inline(),
                    length
                );
                self.length.relocate::<false>();
                Allocator::deallocate(
                    &self.allocator,
                    pointer.cast(),
                    Layout::from_size_align_unchecked(
                        pointer.len() * size_of::<Item>(),
                        align_of::<Item>()
                    )
                );
            }
        } else if length < self.capacity() {
            // SAFETY: length > Self::inline_size() >= 0
            // so new capacity is non zero, it is equal to the length
            // Item can't be a ZST because SmallVec<ZST, INLINE, Global> is
            // never spilled.
            unsafe {
                self.rawsmallvec
                    .try_grow_raw(self.length, length, &self.allocator)
                    .unwrap_or_else(SmallVecError::handle)
            };
        }
    }

    #[inline]
    pub fn shrink_to(&mut self, min_capacity: usize) {
        let (length, spilled) = self.length.parts();
        if !spilled {
            return;
        }
        // SAFETY: the vector is spilled, so the heap member is active
        let capacity = unsafe { self.rawsmallvec.heap.len() };
        if capacity > min_capacity {
            let target = length.max(min_capacity);
            if target <= Self::inline_capacity() {
                // SAFETY: spilled is true, so the heap member is active
                unsafe {
                    let pointer = self.rawsmallvec.heap;
                    copy_nonoverlapping(
                        pointer.as_ptr().cast(),
                        self.rawsmallvec.as_mut_ptr_inline(),
                        length
                    );
                    self.length.relocate::<false>();
                    Allocator::deallocate(
                        &self.allocator,
                        pointer.cast(),
                        Layout::from_size_align_unchecked(
                            pointer.len() * size_of::<Item>(),
                            align_of::<Item>()
                        )
                    );
                }
            } else if target < capacity {
                // SAFETY: length > Self::inline_size() >= 0
                // so new capacity is non zero, it is equal to the length
                // Item can't be a ZST because SmallVec<ZST, INLINE, Global> is
                // never spilled.
                unsafe {
                    self.rawsmallvec
                        .try_grow_raw(self.length, target, &self.allocator)
                        .unwrap_or_else(SmallVecError::handle)
                };
            }
        }
    }

    #[inline]
    pub fn truncate(&mut self, length: usize) {
        if let Some(slice) = self.get_mut(length..) {
            // SAFETY: we drop the elements in place and adjust the length
            unsafe {
                (&raw mut *slice).drop_in_place();
                self.set_len(length);
            }
        }
    }

    #[inline]
    #[track_caller]
    pub fn swap_remove(&mut self, index: usize) -> Item {
        let length = self.len();
        assert!(
            index < length,
            "swap_remove index (is {index}) should be < length (is {length})"
        );
        // This can't overflow since `length > index >= 0`
        let new_len = length - 1;
        unsafe {
            // We replace self[index] with the last element. Note that if the
            // bounds check above succeeds there must be a last element (which
            // can be self[index] itself).
            let value = self.as_ptr().add(index).read();
            let base_ptr = self.as_mut_ptr();
            copy(base_ptr.add(new_len), base_ptr.add(index), 1);
            self.length.decrease(1);
            value
        }
    }

    #[inline(always)]
    pub fn clear(&mut self) { self.truncate(0) }

    #[inline]
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> Item {
        let length = self.len();
        assert!(
            index < length,
            "removal index (is {index}) should be < length (is {length})"
        );
        let new_len = length - 1;
        unsafe {
            // SAFETY: new_len < length
            self.length.decrease(1);
            let pointer = self.as_mut_ptr();
            let ith = pointer.add(index);
            // This item is initialized since index < length
            let ith_item = ith.read();
            copy(ith.add(1), ith, new_len - index);
            ith_item
        }
    }

    #[inline(always)]
    #[track_caller]
    pub fn insert(&mut self, index: usize, value: Item) { _ = self.insert_mut(index, value); }

    #[inline]
    #[must_use]
    #[track_caller]
    pub fn insert_mut(&mut self, index: usize, value: Item) -> &mut Item {
        #[cold]
        #[inline(never)]
        #[track_caller]
        fn assert_failed(index: usize, length: usize) -> ! {
            panic!("insertion index (is {index}) should be <= length (is {length})");
        }

        let length = self.len();
        if index > length {
            assert_failed(index, length);
        }
        self.reserve(1);

        // SAFETY: `index <= length <= capacity`,
        //         so the offset stays in bounds of the allocation.
        let pointer = unsafe { self.as_mut_ptr().add(index) };

        if index < length {
            // SAFETY: `reserve(1)` guarantees capacity for `length + 1`
            // elements,         so shifting `length - index`
            // elements one slot up stays in bounds.         Source
            // and destination overlap, hence `copy` instead of
            // `copy_nonoverlapping`.
            unsafe { copy(pointer, pointer.add(1), length - index) };
        }

        // SAFETY: the slot at `index` is free and properly aligned for `Item`.
        unsafe { pointer.write(value) };

        // LEGAL: all elements in `0..length + 1` are initialized.
        {
            // This block is an exact copy of `self.set_len`.
            // We have to do this so that Miri doesn't report a "Stacked
            // Borrows" rule violation. See PR/406

            // SAFETY: we have wrote the value to the address already
            unsafe {
                self.length.increase(1);
            }
        }

        // SAFETY: `pointer` is aligned, non-null and points to the element
        // initialized         above; the borrow is tied to `&mut self`,
        // so it is exclusive.
        unsafe { &mut *pointer }
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *const Item {
        // SAFETY: the tag tells which member is active
        unsafe { self.rawsmallvec.as_ptr(self.length.spilled()) }
    }

    #[inline(always)]
    pub const fn as_mut_ptr(&mut self) -> *mut Item {
        // SAFETY: see above
        unsafe { self.rawsmallvec.as_mut_ptr(self.length.spilled()) }
    }

    #[inline(always)]
    pub fn retain<Condition: FnMut(&Item) -> bool>(&mut self, mut condition: Condition) {
        self.retain_mut(|item| condition(item))
    }

    #[inline]
    pub fn retain_mut<Condition: FnMut(&mut Item) -> bool>(&mut self, mut condition: Condition) {
        let original_len = self.len();

        if original_len == 0 {
            // Empty case: explicit return allows better optimization, vs
            // letting compiler infer it
            return;
        }

        // Vec: [Kept, Kept, Hole, Hole, Hole, Hole, Unchecked, Unchecked]
        //      |            ^- write                ^- read             |
        //      |<-              original_len                          ->|
        // Kept: Elements which predicate returns true on.
        // Hole: Moved or dropped element slot.
        // Unchecked: Unchecked valid elements.
        //
        // This drop guard will be invoked when predicate or `drop` of element
        // panicked. It shifts unchecked elements to cover holes and
        // `set_len` to the correct length. In cases when predicate and
        // `drop` never panic, it will be optimized out.
        struct Guard<'valid, Item, const INLINE: usize, Heap: Allocator> {
            v: &'valid mut SmallVec<Item, INLINE, Heap>,
            read: usize,
            write: usize,
            original_len: usize
        }

        impl<Item, const INLINE: usize, Heap: Allocator> Drop for Guard<'_, Item, INLINE, Heap> {
            #[cold]
            #[inline]
            fn drop(&mut self) {
                let remaining = self.original_len - self.read;
                // SAFETY: Trailing unchecked items must be valid since we never
                // touch them.
                unsafe {
                    let pointer = self.v.as_mut_ptr();
                    copy(pointer.add(self.read), pointer.add(self.write), remaining);
                }
                // SAFETY: After filling holes, all items are in contiguous
                // memory.
                unsafe {
                    self.v.set_len(self.write + remaining);
                }
            }
        }

        let mut read = 0;
        loop {
            // SAFETY: read < original_len
            let cur = unsafe { self.get_unchecked_mut(read) };
            if !condition(cur) {
                break;
            }
            read += 1;
            if read == original_len {
                // All elements are kept, return early.
                return;
            }
        }

        // Critical section starts here and at least one element is going to be
        // removed. Advance `g.read` early to avoid double drop if
        // `drop_in_place` panicked.
        let mut g = Guard {
            v: self,
            read: read + 1,
            write: read,
            original_len
        };
        // SAFETY: previous `read` is always less than original_len.
        unsafe { drop_in_place(g.v.as_mut_ptr().add(read)) }

        let pointer = g.v.as_mut_ptr();
        while g.read < g.original_len {
            // SAFETY: `read` is always less than original_len.
            let cur = unsafe { &mut *pointer.add(g.read) };
            if !condition(cur) {
                // Advance `read` early to avoid double drop if `drop_in_place`
                // panicked.
                g.read += 1;
                // SAFETY: We never touch this element again after dropped.
                unsafe { drop_in_place(cur) };
            } else {
                // SAFETY: `read` > `write`, so the slots don't overlap.
                // We use copy for move, and never touch the source element
                // again.
                unsafe {
                    let hole = pointer.add(g.write);
                    copy_nonoverlapping(cur, hole, 1);
                }
                g.write += 1;
                g.read += 1;
            }
        }

        // We are leaving the critical section and no panic happened,
        // Commit the length change and defuse the guard.
        // SAFETY: `write` is always less than or equal to original_len.
        unsafe { g.v.set_len(g.write) };
        _ = ManuallyDrop::new(g);
    }

    #[inline(always)]
    pub fn dedup(&mut self)
    where Item: PartialEq {
        self.dedup_by(|a, b| a == b);
    }

    #[inline(always)]
    pub fn dedup_by_key<Condition: FnMut(&mut Item) -> Key, Key: PartialEq<Key>>(
        &mut self,
        mut condition: Condition
    ) {
        self.dedup_by(|a, b| condition(a) == condition(b));
    }

    #[inline]
    pub fn dedup_by<F>(&mut self, mut same_bucket: F)
    where F: FnMut(&mut Item, &mut Item) -> bool {
        // See the implementation of Vec::dedup_by in the
        // standard library for an explanation of this algorithm.
        let length = self.len();
        if length <= 1 {
            return;
        }

        let pointer = self.as_mut_ptr();
        let mut w: usize = 1;

        unsafe {
            for r in 1..length {
                let p_r = pointer.add(r);
                let p_wm1 = pointer.add(w - 1);
                if !same_bucket(&mut *p_r, &mut *p_wm1) {
                    if r != w {
                        let p_w = p_wm1.add(1);
                        swap(p_r, p_w);
                    }
                    w += 1;
                }
            }
        }

        self.truncate(w);
    }

    #[inline]
    pub fn resize_with<Generator: FnMut() -> Item>(&mut self, to: usize, generator: Generator) {
        let length = self.len();
        if length < to {
            self.extend(repeat_with(generator).take(to - length));
        } else {
            self.truncate(to);
        }
    }

    #[track_caller]
    #[inline]
    pub fn leak<'valid>(self) -> &'valid mut [Item]
    where Heap: Outlives<'valid> {
        let (length, spilled) = self.length.parts();
        assert!(
            spilled,
            "SmallVec::leak() called on inline (stack) SmallVec, which cannot be safely leaked"
        );
        unsafe { from_raw_parts_mut(ManuallyDrop::new(self).rawsmallvec.as_mut_ptr(true), length) }
    }

    #[inline]
    pub fn spare_capacity_mut(&mut self) -> &mut [MaybeUninit<Item>] {
        let (length, spilled) = self.length.parts();
        // SAFETY: all preconditions checked
        unsafe {
            from_raw_parts_mut(
                self.rawsmallvec.as_mut_ptr(spilled).add(length).cast(),
                self.rawsmallvec.capacity(spilled) - length
            )
        }
    }

    #[inline]
    #[track_caller]
    pub fn extend_from_slice_copy(&mut self, other: &[Item])
    where Item: Copy {
        let length = other.len();
        let source = other.as_ptr();

        let l = self.len();
        self.reserve(length);

        // SAFETY: Additional memory has been reserved,
        // therefore the pointer access is valid.
        unsafe {
            let destination = self.as_mut_ptr().add(l);
            copy_nonoverlapping(source, destination, length);
            self.length.increase(length);
        }
    }

    #[track_caller]
    #[inline]
    pub fn extend_from_within_copy(&mut self, source: impl RangeBounds<usize>)
    where Item: Copy {
        let source = range(source, self.len());
        let Range {
            start,
            end
        } = source;
        let length = end - start;
        self.reserve(length);

        // SAFETY: The call to `reserve` ensures that the capacity is large
        // enough. The range is within bounds through the use of
        // `core::slice::range`.
        unsafe {
            let l = self.len();
            let pointer = self.as_mut_ptr();
            copy_nonoverlapping(pointer.add(start), pointer.add(l), length);
            self.length.increase(length);
        }
    }

    #[track_caller]
    #[inline]
    pub fn insert_from_slice_copy(&mut self, index: usize, other: &[Item])
    where Item: Copy {
        let l = self.len();
        let length = other.len();
        assert!(index <= l);
        self.reserve(length);
        unsafe {
            let base_ptr = self.as_mut_ptr();
            let ith_ptr = base_ptr.add(index);
            let shifted_ptr = base_ptr.add(index + length);
            // elements at `index + other_len..length + other_len` are now
            // initialized
            copy(ith_ptr, shifted_ptr, l - index);
            // elements at `index..index + other_len` are now initialized
            copy_nonoverlapping(other.as_ptr(), ith_ptr, length);

            // SAFETY: all the elements are initialized
            self.length.increase(length);
        }
    }

    #[inline(always)]
    pub const fn new_in(allocator: Heap) -> SmallVec<Item, INLINE, Heap> {
        Self {
            length: LocatedLength::new(0, false),
            rawsmallvec: RawSmallVec::new(),
            allocator
        }
    }

    #[inline]
    pub fn try_with_capacity_in(capacity: usize, allocator: Heap) -> Result<Self, SmallVecError> {
        let mut this = Self::new_in(allocator);
        if capacity > Self::inline_capacity() && size_of::<Item>() != 0 {
            // SAFETY: we checked all the preconditions
            unsafe {
                this.rawsmallvec.try_grow_raw(
                    LocatedLength::new(0, false),
                    capacity,
                    &this.allocator
                )
            }?;

            // SAFETY: the allocation succeeded, so self.raw.heap is now active
            this.length.relocate::<true>();
        }
        Ok(this)
    }

    #[track_caller]
    #[inline(always)]
    pub fn with_capacity_in(capacity: usize, allocator: Heap) -> Self {
        SmallVec::try_with_capacity_in(capacity, allocator).unwrap_or_else(SmallVecError::handle)
    }

    #[inline(always)]
    #[must_use = "dropping the parts leaks the elements and the heap buffer"]
    #[cfg_attr(feature = "internals", prepend(pub))]
    fn parts(self) -> (LocatedLength<Item>, RawSmallVec<Item, INLINE>, Heap) {
        let smallvec = ManuallyDrop::new(self);
        // SAFETY: `this` is never dropped or used again, so each field is moved
        // out exactly once and `Drop for SmallVec` never runs.
        (
            smallvec.length,
            unsafe { (&raw const smallvec.rawsmallvec).read() },
            unsafe { (&raw const smallvec.allocator).read() }
        )
    }

    #[inline(always)]
    pub fn resize(&mut self, to: usize, value: Item)
    where Item: Clone {
        if let Some(length) = to.checked_sub(self.len()) {
            self.extend(repeat_n(value, length));
        } else {
            self.truncate(to);
        }
    }

    #[track_caller]
    #[inline]
    pub fn extend_from_within(&mut self, bounds: impl RangeBounds<usize>)
    where Item: Clone {
        let source = range(bounds, self.len());
        self.reserve(source.len());
        let start = source.start;
        let length = source.len();

        // SAFETY: The caller ensures that the vector has spare capacity
        // for at least `source.len()` elements. This implies that the loop
        // operates on valid memory.
        unsafe {
            let pointer = self.as_mut_ptr();
            let destination = pointer.add(self.len());
            let source = pointer.add(start);
            let mut guard = DropGuard {
                pointer: destination,
                length: 0
            };
            for i in 0..length {
                let val = (*source.add(i)).clone();
                destination.add(i).write(val);
                guard.length += 1;
            }
            _ = ManuallyDrop::new(guard);
            self.length.increase(length);
        }
    }

    #[inline]
    #[track_caller]
    pub fn split_off(&mut self, position: usize) -> Self
    where Heap: Clone {
        let remaining = self.len().strict_sub(position);
        let mut smallvec = SmallVec::with_capacity_in(remaining, self.allocator.clone());
        // SAFETY: move the remaining elements from self to smallvec
        unsafe {
            copy_nonoverlapping(
                self.as_ptr().add(position),
                smallvec.as_mut_ptr(),
                remaining
            );
            self.set_len(position);
            smallvec.set_len(remaining);
        }
        smallvec
    }
}

struct DropGuard<Item> {
    pointer: *mut Item,
    length: usize
}
impl<Item> Drop for DropGuard<Item> {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            slice_from_raw_parts_mut(self.pointer, self.length).drop_in_place();
        }
    }
}

struct DropDealloc<'valid, Heap: Allocator> {
    pointer: NonNull<u8>,
    size_bytes: usize,
    align: usize,
    allocator: &'valid Heap
}

impl<Heap: Allocator> Drop for DropDealloc<'_, Heap> {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            if self.size_bytes > 0 {
                Allocator::deallocate(
                    self.allocator,
                    self.pointer,
                    Layout::from_size_align_unchecked(self.size_bytes, self.align)
                );
            }
        }
    }
}

#[cfg_attr(feature = "nightly", prepend(unsafe))]
impl<#[cfg_attr(feature = "nightly", may_dangle)] Item, const INLINE: usize, Heap: Allocator> Drop
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn drop(&mut self) {
        let (length, spilled) = self.length.parts();
        // SAFETY: the tag tells which member is active
        let pointer = unsafe { self.rawsmallvec.as_mut_ptr(spilled) };
        // SAFETY: see above
        unsafe {
            let _drop_dealloc = if spilled {
                let capacity = self.rawsmallvec.heap.len();
                Some(DropDealloc {
                    pointer: NonNull::new_unchecked(pointer as *mut u8),
                    size_bytes: capacity * size_of::<Item>(),
                    align: align_of::<Item>(),
                    allocator: &self.allocator
                })
            } else {
                None
            };
            slice_from_raw_parts_mut(pointer, length).drop_in_place();
        }
    }
}

impl<Item: Clone, const INLINE: usize, Heap: Allocator + Clone> Clone
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn clone(&self) -> SmallVec<Item, INLINE, Heap> {
        let mut smallvec = SmallVec::with_capacity_in(self.capacity(), self.allocator.clone());
        smallvec.extend(self);
        smallvec
    }

    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.truncate(source.len());
        let (initialized, tail) = unsafe { source.split_at_unchecked(self.len()) };
        self.clone_from_slice(initialized);
        self.extend(tail.iter().cloned());
    }
}

#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item, const INLINE: usize> Default for SmallVec<Item, INLINE, Global> {
    #[inline(always)]
    fn default() -> Self { Self::new() }
}

impl<Item: Hash, const INLINE: usize, Heap: Allocator> Hash for SmallVec<Item, INLINE, Heap> {
    fn hash<State: Hasher>(&self, state: &mut State) { self.as_ref().hash(state) }
}

impl<Item: Debug, const INLINE: usize, Heap: Allocator> Debug for SmallVec<Item, INLINE, Heap> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Formatted {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

#[cfg(feature = "zeroize")]
impl<Item: Zeroize, const INLINE: usize, Heap: Allocator> Zeroize for SmallVec<Item, INLINE, Heap> {
    #[inline]
    fn zeroize(&mut self) {
        self.clear();
        // SAFETY: pointer is valid
        unsafe {
            self.as_mut_ptr()
                .cast::<MaybeUninit<Item>>()
                .cast_slice(self.capacity())
                .as_mut_unchecked()
                .zeroize()
        };
        if self.spilled() {
            // SAFETY: see above
            unsafe {
                self.rawsmallvec
                    .as_mut_ptr_inline()
                    .cast::<MaybeUninit<Item>>()
                    .cast::<[MaybeUninit<Item>; INLINE]>()
                    .as_mut_unchecked()
                    .zeroize()
            };
        }
    }
}

#[cfg(feature = "arbitrary")]
impl<'valid, Item: Arbitrary<'valid>, const INLINE: usize> Arbitrary<'valid>
    for SmallVec<Item, INLINE, Global>
{
    #[inline(always)]
    fn arbitrary(unstructured: &mut Unstructured<'valid>) -> Random<Self> {
        unstructured.arbitrary_iter()?.collect()
    }

    #[inline(always)]
    fn arbitrary_take_rest(unstructured: Unstructured<'valid>) -> Random<Self> {
        unstructured.arbitrary_take_rest_iter()?.collect()
    }

    #[inline(always)]
    fn size_hint(depth: usize) -> (usize, Option<usize>) { and(usize::size_hint(depth), (0, None)) }
}

#[cfg(feature = "proptest")]
impl<Item: Proptest, const INLINE: usize> Proptest for SmallVec<Item, INLINE, Global> {
    type Parameters = SizeRange;
    type Strategy = StrategyMap<VecStrategy<Item::Strategy>, fn(Vec<Item>) -> Self>;

    #[inline(always)]
    fn arbitrary_with(arguments: Self::Parameters) -> Self::Strategy {
        create_vec(Item::arbitrary(), arguments).prop_map(SmallVec::from)
    }
}

#[cfg(feature = "std")]
impl<const INLINE: usize, Heap: Allocator> Write for SmallVec<u8, INLINE, Heap> {
    #[inline]
    fn write(&mut self, buffer: &[u8]) -> IoResult<usize> {
        self.extend(buffer);
        Ok(buffer.len())
    }

    #[inline(always)]
    fn write_all(&mut self, buffer: &[u8]) -> IoResult<()> { Ok(self.extend(buffer)) }

    #[inline(always)]
    fn flush(&mut self) -> IoResult<()> { Ok(()) }
}

#[cfg(feature = "bytes")]
unsafe impl<const INLINE: usize, Heap: Allocator> BufMut for SmallVec<u8, INLINE, Heap> {
    #[inline(always)]
    fn remaining_mut(&self) -> usize { isize::MAX as usize - self.len() }

    #[inline]
    unsafe fn advance_mut(&mut self, count: usize) {
        let remaining = self.capacity() - self.len() >= count;
        assert!(
            remaining,
            "advance out of bounds: the length is {remaining} but advancing by {count}"
        );
        // SAFETY: addition will not overflow since the sum is at most the
        // capacity
        unsafe {
            self.length.increase(count);
        }
    }

    #[inline]
    fn chunk_mut(&mut self) -> &mut UninitSlice {
        let (length, spilled) = self.length.parts();
        // SAFETY: tag tells which member is active
        let capacity = unsafe { self.rawsmallvec.capacity(spilled) };
        // SAFETY: see above
        let pointer = unsafe { self.rawsmallvec.as_mut_ptr(spilled) };
        // SAFETY: pointer is valid and capacity is guaranteed to be more than
        // length
        unsafe { UninitSlice::from_raw_parts_mut(pointer, capacity - length) }
    }

    #[inline]
    fn put<Item: Buf>(&mut self, mut source: Item) {
        self.reserve(source.remaining());
        while source.has_remaining() {
            let chunk = source.chunk();
            self.extend(chunk);
            source.advance(chunk.len());
        }
    }

    #[inline(always)]
    fn put_slice(&mut self, source: &[u8]) { self.extend(source); }

    #[inline(always)]
    fn put_bytes(&mut self, value: u8, count: usize) {
        self.resize(self.len().saturating_add(count), value);
    }
}

#[cfg(feature = "defmt")]
impl<Item: Format, const INLINE: usize, Heap: Allocator> Format for SmallVec<Item, INLINE, Heap> {
    fn format(&self, formatter: DeFormatter<'_>) {
        dewrite!(formatter, "{=[?]}", self.as_ref());
    }
}

#[cfg(feature = "encase")]
impl_rts_array!(
    SmallVec<T, INLINE, Heap>;
    (T, const INLINE: usize, Heap: Allocator);
    using len truncate
);

#[cfg(feature = "schemars")]
impl<Item: JsonSchema, const INLINE: usize, Heap: Allocator> JsonSchema
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn inline_schema() -> bool { Vec::<Item>::inline_schema() }

    #[inline(always)]
    fn schema_name() -> Cow<'static, str> { Vec::<Item>::schema_name() }

    #[inline(always)]
    fn schema_id() -> Cow<'static, str> { Vec::<Item>::schema_id() }

    #[inline(always)]
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        Vec::<Item>::json_schema(generator)
    }
}

#[cfg(feature = "bytemuck")]
unsafe impl<Item, const INLINE: usize> Zeroable for SmallVec<Item, INLINE, Global> {}
