use {
    alloc::alloc::handle_alloc_error,
    core::{
        alloc::Layout,
        error::Error,
        fmt::{
            Debug,
            Display,
            Formatter,
            Result as Format
        }
    }
};

#[derive(Debug, Clone, Copy)]
/// Errors that can occur while reserving or allocating vector storage.
pub enum SmallVecError {
    /// The requested capacity or its layout exceeds the supported size.
    CapacityOverflow,
    /// The allocator failed to provide storage with the requested layout.
    AllocationError(Layout)
}

impl Display for SmallVecError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Format { write!(f, "Allocation error: {self:?}") }
}

impl Error for SmallVecError {}

impl SmallVecError {
    /// Handles the error by panicking on capacity overflow or invoking the
    /// allocation error handler for allocation failure.
    ///
    /// This is used by infallible `SmallVec` operations. The generic return
    /// type allows it to be used in expressions that diverge.
    ///
    /// # Panics
    ///
    /// Panics if the error is [`CapacityOverflow`](Self::CapacityOverflow).
    /// Allocation failures are passed to the allocation error handler.
    #[cold]
    #[inline(never)]
    #[track_caller]
    pub fn handle<Type>(self) -> Type {
        match self {
            SmallVecError::CapacityOverflow => panic!("capacity overflow"),
            SmallVecError::AllocationError(layout) => handle_alloc_error(layout)
        }
    }
}
