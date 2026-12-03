#[cfg(feature = "nightly")]
use add_syntax::prepend;
use core::{
    fmt::{
        Debug,
        Formatter,
        Result as Format
    },
    marker::PhantomData
};
#[cfg(feature = "defmt")]
use defmt::{
    Format as DeFormat,
    Formatter as DeFormatter,
    write as dewrite
};

#[repr(transparent)]
#[doc = include_str!("../docs/LocatedLength.md")]
pub struct LocatedLength<Item>(usize, PhantomData<Item>);

#[allow(clippy::len_without_is_empty)]
impl<Item> LocatedLength<Item> {
    const SHIFT: u32 = (size_of::<Item>() != 0) as u32;
    const TAG: usize = Self::SHIFT as usize;

    #[inline(always)]
    #[doc = include_str!("../docs/LocatedLength/new.md")]
    pub const fn new(length: usize, spilled: bool) -> Self {
        Self(
            (length << Self::SHIFT) | ((spilled as usize) & Self::TAG),
            PhantomData
        )
    }

    #[inline(always)]
    #[doc = include_str!("../docs/LocatedLength/len.md")]
    pub const fn len(self) -> usize { self.0 >> Self::SHIFT }

    #[inline(always)]
    #[doc = include_str!("../docs/LocatedLength/spilled.md")]
    pub const fn spilled(self) -> bool { self.0 & Self::TAG != 0 }

    #[inline(always)]
    #[doc = include_str!("../docs/LocatedLength/parts.md")]
    pub const fn parts(self) -> (usize, bool) { (self.0 >> Self::SHIFT, (self.0 & Self::TAG) != 0) }

    #[inline(always)]
    #[doc = include_str!("../docs/LocatedLength/relocate.md")]
    pub const fn relocate<const SPILLED: bool>(&mut self) {
        if Self::TAG != 0 {
            self.0 = (self.0 & !Self::TAG) | SPILLED as usize;
        }
    }

    #[inline(always)]
    #[doc = include_str!("../docs/LocatedLength/increase.md")]
    pub const unsafe fn increase(&mut self, amount: usize) {
        if const { size_of::<Item>() == 0 || !cfg!(target_pointer_width = "64") } {
            self.0 = self.0.strict_add(amount << Self::SHIFT)
        } else {
            self.0 += amount << Self::SHIFT;
        }
    }

    #[inline(always)]
    #[doc = include_str!("../docs/LocatedLength/decrease.md")]
    pub const unsafe fn decrease(&mut self, amount: usize) { self.0 -= amount << Self::SHIFT; }
}

impl<Item> Clone for LocatedLength<Item> {
    #[inline(always)]
    fn clone(&self) -> Self { LocatedLength(self.0, PhantomData) }
}

impl<Item> Copy for LocatedLength<Item> {}

#[cfg_attr(feature = "nightly", prepend(const))]
impl<Item> Default for LocatedLength<Item> {
    #[inline(always)]
    fn default() -> Self { LocatedLength(0, PhantomData) }
}

impl<Item> Debug for LocatedLength<Item> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Format {
        let (length, spilled) = self.parts();
        formatter
            .debug_struct("LocatedLength")
            .field("length", &length)
            .field("spilled", &spilled)
            .finish()
    }
}

#[cfg(feature = "defmt")]
impl<Item> DeFormat for LocatedLength<Item> {
    fn format(&self, formatter: DeFormatter<'_>) {
        let (length, spilled) = self.parts();
        dewrite!(
            formatter,
            "LocatedLength {{ length: {=usize}, spilled: {=bool} }}",
            length,
            spilled
        );
    }
}
