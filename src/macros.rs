/// Creates a `SmallVec` from a list of values or a repeated value.
///
/// Deprecated; use [`SmallVec`](crate::SmallVec) and its `From` implementations
/// instead.
#[deprecated(since = "2.0.0-alpha.13", note = "use `SmallVec::from` instead")]
#[macro_export]
macro_rules! smallvec {
    ($elem:expr; $n:expr) => ({
        $crate::SmallVec::from_elem($elem, $n)
    });
    ($($($x:expr),+$(,)?)?) => ({
        $crate::SmallVec::from([$($($x),+)?])
    });
}

/// Creates a `SmallVec` with inline storage from a list or repeated value.
///
/// Deprecated; use [`SmallVec::inline`](crate::SmallVec::inline) instead.
#[deprecated(since = "2.0.0-alpha.13", note = "use `SmallVec::inline` instead")]
#[macro_export]
macro_rules! smallvec_inline {
    ($elem:expr; $n:expr) => ({
        $crate::SmallVec::<_, $n, $crate::Global>::inline([$elem; $n])
    });
    ($($($x:expr),+$(,)?)?) => ({
        $crate::SmallVec::inline([$($($x),+)?])
    });
}
