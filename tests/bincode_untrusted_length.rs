//! Regression tests: an untrusted bincode length prefix must not make
//! `SmallVec` decoding panic or allocate far more than the input contains.
#![cfg(feature = "impl_bincode")]
#![cfg(not(miri))]

use {
    bincode::{
        de::read::Reader,
        error::DecodeError
    },
    smallvec::SmallVec
};

// 253 announces an eight-byte little-endian u64 in bincode's standard varint
// encoding.
const U64_MAX_LEN: [u8; 9] = [253, 255, 255, 255, 255, 255, 255, 255, 255];

/// A reader that cannot `peek_read`, like an `io::Read`-backed one, so the
/// decoder has to use its incremental fallback path.
struct NoPeek<'a>(&'a [u8]);

impl Reader for NoPeek<'_> {
    fn read(&mut self, out: &mut [u8]) -> Result<(), DecodeError> {
        if out.len() > self.0.len() {
            return Err(DecodeError::UnexpectedEnd {
                additional: out.len() - self.0.len()
            });
        }
        let (head, rest) = self.0.split_at(out.len());
        out.copy_from_slice(head);
        self.0 = rest;
        Ok(())
    }
}

fn encode<T: bincode::Encode>(value: &T, max: usize) -> Vec<u8> {
    let mut buf = vec![0u8; max];
    let n = bincode::encode_into_slice(value, &mut buf[..], bincode::config::standard()).unwrap();
    buf.truncate(n);
    buf
}

#[test]
fn huge_length_without_payload_is_an_error_not_a_panic() {
    let cfg = bincode::config::standard();
    assert!(bincode::decode_from_slice::<SmallVec<[u8; 16]>, _>(&U64_MAX_LEN, cfg).is_err());
    assert!(bincode::borrow_decode_from_slice::<SmallVec<[u8; 16]>, _>(&U64_MAX_LEN, cfg).is_err());
    assert!(bincode::decode_from_slice::<SmallVec<[u32; 4]>, _>(&U64_MAX_LEN, cfg).is_err());
    assert!(bincode::borrow_decode_from_slice::<SmallVec<[u32; 4]>, _>(&U64_MAX_LEN, cfg).is_err());
    assert!(
        bincode::decode_from_reader::<SmallVec<[u8; 16]>, _, _>(NoPeek(&U64_MAX_LEN), cfg).is_err()
    );
}

#[test]
fn truncated_payload_is_unexpected_end() {
    let cfg = bincode::config::standard();
    let sv: SmallVec<[u8; 16]> = (0..70_000u32).map(|i| i as u8).collect();
    let enc = encode(&sv, 70_100);
    let cut = &enc[..enc.len() - 1];
    let r = bincode::decode_from_slice::<SmallVec<[u8; 16]>, _>(cut, cfg);
    assert!(matches!(r, Err(DecodeError::UnexpectedEnd { .. })));
    let r = bincode::borrow_decode_from_slice::<SmallVec<[u8; 16]>, _>(cut, cfg);
    assert!(matches!(r, Err(DecodeError::UnexpectedEnd { .. })));
    let r = bincode::decode_from_reader::<SmallVec<[u8; 16]>, _, _>(NoPeek(cut), cfg);
    assert!(matches!(r, Err(DecodeError::UnexpectedEnd { .. })));
}

#[test]
fn roundtrip_across_chunk_and_prealloc_boundaries() {
    let cfg = bincode::config::standard();
    for &n in &[
        0usize, 1, 16, 17, 16_383, 16_384, 16_385, 32_769, 70_000, 300_000
    ] {
        let sv: SmallVec<[u8; 16]> = (0..n).map(|i| (i * 31 + 7) as u8).collect();
        let enc = encode(&sv, n + 16);
        let (a, used): (SmallVec<[u8; 16]>, _) = bincode::decode_from_slice(&enc, cfg).unwrap();
        assert_eq!((a.as_slice(), used), (sv.as_slice(), enc.len()));
        let (b, used): (SmallVec<[u8; 16]>, _) =
            bincode::borrow_decode_from_slice(&enc, cfg).unwrap();
        assert_eq!((b.as_slice(), used), (sv.as_slice(), enc.len()));
        let c: SmallVec<[u8; 16]> = bincode::decode_from_reader(NoPeek(&enc), cfg).unwrap();
        assert_eq!(c.as_slice(), sv.as_slice());
    }
    for &n in &[0usize, 3, 5, 262_143, 262_144, 262_145, 300_000] {
        let sv: SmallVec<[u32; 4]> = (0..n as u32).map(|i| i.wrapping_mul(2654435761)).collect();
        let enc = encode(&sv, n * 5 + 16);
        let (a, used): (SmallVec<[u32; 4]>, _) = bincode::decode_from_slice(&enc, cfg).unwrap();
        assert_eq!((a.as_slice(), used), (sv.as_slice(), enc.len()));
        let (b, used): (SmallVec<[u32; 4]>, _) =
            bincode::borrow_decode_from_slice(&enc, cfg).unwrap();
        assert_eq!((b.as_slice(), used), (sv.as_slice(), enc.len()));
    }
}
