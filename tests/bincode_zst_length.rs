//! Regression tests: an untrusted bincode length prefix for zero-sized items
//! must not make `SmallVec` decoding loop for (up to) `u64::MAX` iterations.
#![cfg(feature = "impl_bincode")]

use {
    bincode::error::DecodeError,
    smallvec::SmallVec
};

// 253 announces an eight-byte little-endian u64 in bincode's standard varint
// encoding.
const U64_MAX_LEN: [u8; 9] = [253, 255, 255, 255, 255, 255, 255, 255, 255];

fn encode<T: bincode::Encode>(value: &T, max: usize) -> Vec<u8> {
    let mut buf = vec![0u8; max];
    let n = bincode::encode_into_slice(value, &mut buf[..], bincode::config::standard()).unwrap();
    buf.truncate(n);
    buf
}

#[test]
fn huge_length_of_zero_sized_items_is_an_error_not_a_hang() {
    let cfg = bincode::config::standard();
    // 2^36 and u64::MAX zero-sized items: must fail fast rather than loop.
    let mut big = vec![253u8];
    big.extend_from_slice(&(1u64 << 36).to_le_bytes());
    for input in [&big[..], &U64_MAX_LEN[..]] {
        assert!(matches!(
            bincode::decode_from_slice::<SmallVec<[(); 4]>, _>(input, cfg),
            Err(DecodeError::LimitExceeded)
        ));
        assert!(matches!(
            bincode::borrow_decode_from_slice::<SmallVec<[(); 4]>, _>(input, cfg),
            Err(DecodeError::LimitExceeded)
        ));
    }
}

#[test]
fn zero_sized_items_roundtrip() {
    let cfg = bincode::config::standard();
    for &n in &[0usize, 1, 4, 5, 1000] {
        let sv: SmallVec<[(); 4]> = (0..n).map(|_| ()).collect();
        let enc = encode(&sv, 16);
        let (a, used): (SmallVec<[(); 4]>, _) = bincode::decode_from_slice(&enc, cfg).unwrap();
        assert_eq!((a.len(), used), (n, enc.len()));
        let (b, used): (SmallVec<[(); 4]>, _) =
            bincode::borrow_decode_from_slice(&enc, cfg).unwrap();
        assert_eq!((b.len(), used), (n, enc.len()));
    }
}
