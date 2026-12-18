//! Behavioral tests for the paths that build or grow a `SmallVec` element by
//! element (`extend`, `collect`, `clone`, `clone_from`, `resize`,
//! `resize_with`, `extend_from_slice`, `push`): panic safety (no leak, no
//! double drop, correct length after an unwind), growth across the
//! inline/heap boundary, zero-sized types, and a differential test against
//! `Vec`.

#![allow(deprecated)]

use {
    smallvec::SmallVec,
    std::{
        cell::Cell,
        panic::{
            AssertUnwindSafe,
            catch_unwind
        },
        rc::Rc
    }
};

type Live = Rc<Cell<isize>>;

/// Counts how many instances are alive; `clone` panics once the shared budget
/// is exhausted.
struct Tracked {
    live: Live,
    budget: Rc<Cell<usize>>,
    id: u32
}

impl Tracked {
    fn new(live: &Live, budget: &Rc<Cell<usize>>, id: u32) -> Self {
        live.set(live.get() + 1);
        Tracked {
            live: live.clone(),
            budget: budget.clone(),
            id
        }
    }
}

impl Clone for Tracked {
    fn clone(&self) -> Self {
        if self.budget.get() == 0 {
            panic!("clone budget exhausted");
        }
        self.budget.set(self.budget.get() - 1);
        Tracked::new(&self.live, &self.budget, self.id)
    }
}

impl Drop for Tracked {
    fn drop(&mut self) { self.live.set(self.live.get() - 1); }
}

struct PanicIter {
    live: Live,
    budget: Rc<Cell<usize>>,
    produced: u32,
    panic_at: u32,
    end: u32,
    lower: usize,
    exact: bool
}

impl Iterator for PanicIter {
    type Item = Tracked;

    fn next(&mut self) -> Option<Tracked> {
        if self.produced == self.panic_at {
            panic!("iterator panicked");
        }
        if self.produced == self.end {
            return None;
        }
        self.produced += 1;
        Some(Tracked::new(&self.live, &self.budget, self.produced))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = (self.end - self.produced) as usize;
        if self.exact {
            (left, Some(left))
        } else {
            (self.lower.min(left), None)
        }
    }
}

fn fresh() -> (Live, Rc<Cell<usize>>) { (Rc::new(Cell::new(0)), Rc::new(Cell::new(usize::MAX))) }

fn filled<const N: usize>(live: &Live, budget: &Rc<Cell<usize>>, n: u32) -> SmallVec<Tracked, N> {
    (0..n).map(|i| Tracked::new(live, budget, i)).collect()
}

#[test]
fn extend_with_panicking_iterator_keeps_state_consistent() {
    for pre in [0u32, 3, 4, 5, 8, 20] {
        for panic_at in [0u32, 1, 3, 4, 5, 9, 30] {
            for (lower, exact) in [(0usize, false), (6, false), (1000, true)] {
                let (live, budget) = fresh();
                let mut v: SmallVec<Tracked, 4> = filled(&live, &budget, pre);
                let it = PanicIter {
                    live: live.clone(),
                    budget: budget.clone(),
                    produced: 0,
                    panic_at,
                    end: 50,
                    lower,
                    exact
                };
                let r = catch_unwind(AssertUnwindSafe(|| {
                    // `exact` hints would reserve a huge amount; keep them
                    // sane.
                    v.extend(it.take(40));
                }));
                assert!(r.is_err());
                assert_eq!(
                    v.len() as u32,
                    pre + panic_at,
                    "pre={pre} panic_at={panic_at}"
                );
                assert_eq!(live.get(), v.len() as isize, "leak or double drop");
                for (i, t) in v.iter().skip(pre as usize).enumerate() {
                    assert_eq!(t.id, i as u32 + 1);
                }
                drop(v);
                assert_eq!(live.get(), 0);
            }
        }
    }
}

#[test]
fn collect_with_panicking_iterator_does_not_leak() {
    for panic_at in [0u32, 1, 5, 9, 33] {
        let (live, budget) = fresh();
        let it = PanicIter {
            live: live.clone(),
            budget,
            produced: 0,
            panic_at,
            end: 100,
            lower: 0,
            exact: false
        };
        let r = catch_unwind(AssertUnwindSafe(|| {
            let _v: SmallVec<Tracked, 4> = it.collect();
        }));
        assert!(r.is_err());
        assert_eq!(live.get(), 0);
    }
}

#[test]
fn clone_with_panicking_clone_does_not_leak() {
    for n in [0u32, 1, 4, 5, 8, 17, 100] {
        for allowed in [0usize, 1, 3, 4, 5, 16, 99] {
            let (live, budget) = fresh();
            let v: SmallVec<Tracked, 4> = filled(&live, &budget, n);
            budget.set(allowed);
            let r = catch_unwind(AssertUnwindSafe(|| v.clone()));
            if (allowed as u32) >= n {
                let c = r.unwrap();
                assert_eq!(c.len() as u32, n);
                assert_eq!(live.get(), 2 * n as isize);
            } else {
                assert!(r.is_err());
                assert_eq!(
                    live.get(),
                    n as isize,
                    "partial clone leaked (n={n} allowed={allowed})"
                );
            }
            drop(v);
            assert_eq!(live.get(), 0);
        }
    }
}

#[test]
fn clone_from_with_panicking_clone_keeps_vectors_valid() {
    for dst_n in [0u32, 2, 4, 9, 20] {
        for src_n in [0u32, 3, 4, 9, 30] {
            for allowed in [0usize, 2, 5, 100] {
                let (live, budget) = fresh();
                let src: SmallVec<Tracked, 4> = filled(&live, &budget, src_n);
                let mut dst: SmallVec<Tracked, 4> = filled(&live, &budget, dst_n);
                budget.set(allowed);
                let r = catch_unwind(AssertUnwindSafe(|| dst.clone_from(&src)));
                if r.is_ok() {
                    assert_eq!(dst.len() as u32, src_n);
                    assert!(dst.iter().zip(src.iter()).all(|(a, b)| a.id == b.id));
                }
                assert_eq!(live.get(), (src.len() + dst.len()) as isize);
                drop(src);
                drop(dst);
                assert_eq!(live.get(), 0);
            }
        }
    }
}

#[test]
fn resize_and_resize_with_panic_safety() {
    for start in [0u32, 3, 4, 7] {
        for target in [0usize, 2, 4, 5, 9, 40] {
            for allowed in [0usize, 1, 3, 10, 100] {
                // resize: clone panics
                let (live, budget) = fresh();
                let mut v: SmallVec<Tracked, 4> = filled(&live, &budget, start);
                let value = Tracked::new(&live, &budget, 999);
                budget.set(allowed);
                let r = catch_unwind(AssertUnwindSafe(|| v.resize(target, value)));
                if r.is_ok() {
                    assert_eq!(v.len(), target);
                }
                assert_eq!(
                    live.get(),
                    v.len() as isize,
                    "resize leaked (start={start} target={target} allowed={allowed})"
                );
                drop(v);
                assert_eq!(live.get(), 0);

                // resize_with: closure panics after `allowed` calls
                let (live, budget) = fresh();
                let mut v: SmallVec<Tracked, 4> = filled(&live, &budget, start);
                let mut calls = 0usize;
                let r = catch_unwind(AssertUnwindSafe(|| {
                    v.resize_with(target, || {
                        if calls == allowed {
                            panic!("closure panicked");
                        }
                        calls += 1;
                        Tracked::new(&live, &budget, 7)
                    })
                }));
                if r.is_ok() {
                    assert_eq!(v.len(), target);
                }
                assert_eq!(live.get(), v.len() as isize);
                drop(v);
                assert_eq!(live.get(), 0);
            }
        }
    }
}

#[test]
fn extend_from_slice_with_panicking_clone() {
    for pre in [0u32, 3, 9] {
        for n in [0u32, 2, 6, 40] {
            for allowed in [0usize, 1, 5, 100] {
                let (live, budget) = fresh();
                let src: Vec<Tracked> = (0..n).map(|i| Tracked::new(&live, &budget, i)).collect();
                let mut v: SmallVec<Tracked, 4> = filled(&live, &budget, pre);
                budget.set(allowed);
                let r = catch_unwind(AssertUnwindSafe(|| v.extend_from_slice(&src)));
                if r.is_ok() {
                    assert_eq!(v.len() as u32, pre + n);
                }
                assert_eq!(live.get(), (src.len() + v.len()) as isize);
                drop(v);
                drop(src);
                assert_eq!(live.get(), 0);
            }
        }
    }
}

#[test]
fn into_iter_clone_matches() {
    for n in [0usize, 3, 4, 5, 30] {
        for skip in [0usize, 1, 3] {
            let v: SmallVec<String, 4> = (0..n).map(|i| i.to_string()).collect();
            let mut it = v.into_iter();
            for _ in 0..skip.min(n) {
                it.next();
            }
            let c = it.clone();
            assert_eq!(it.collect::<Vec<_>>(), c.collect::<Vec<_>>());
        }
    }
}

#[test]
fn zero_sized_types() {
    let mut v: SmallVec<(), 4> = SmallVec::new();
    v.extend(std::iter::repeat(()).take(1000));
    assert_eq!(v.len(), 1000);
    v.resize(2000, ());
    assert_eq!(v.len(), 2000);
    v.resize_with(2500, || ());
    assert_eq!(v.len(), 2500);
    let c = v.clone();
    assert_eq!(c.len(), 2500);
    v.truncate(3);
    assert_eq!(v.len(), 3);
    v.push(());
    assert_eq!(v.len(), 4);
    let c: SmallVec<(), 4> = std::iter::repeat(()).take(77).collect();
    assert_eq!(c.len(), 77);
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> usize { (self.next() % n) as usize }
}

fn differential<const N: usize>(seed: u64) {
    let mut rng = Rng(seed);
    let mut sv: SmallVec<u32, N> = SmallVec::new();
    let mut v: Vec<u32> = Vec::new();
    for step in 0..30_000u32 {
        match rng.below(16) {
            0 | 1 => {
                sv.push(step);
                v.push(step);
            }
            2 => {
                assert_eq!(sv.pop(), v.pop());
            }
            3 => {
                let n = rng.below(40) as u32;
                sv.extend(step..step + n);
                v.extend(step..step + n);
            }
            4 => {
                let n = rng.below(40) as u32;
                sv.extend((step..step + 2 * n).filter(|x| x % 2 == 0));
                v.extend((step..step + 2 * n).filter(|x| x % 2 == 0));
            }
            5 => {
                let n = rng.below(80);
                sv.resize(n, step);
                v.resize(n, step);
            }
            6 => {
                let n = rng.below(80);
                let mut a = 0;
                sv.resize_with(n, || {
                    a += 1;
                    a
                });
                let mut b = 0;
                v.resize_with(n, || {
                    b += 1;
                    b
                });
            }
            7 => {
                let n = rng.below(60);
                sv.truncate(n);
                v.truncate(n);
            }
            8 => {
                sv = sv.clone();
                v = v.clone();
            }
            9 => {
                let src: SmallVec<u32, N> = (0..rng.below(50) as u32).collect();
                let srcv: Vec<u32> = src.iter().copied().collect();
                sv.clone_from(&src);
                v.clone_from(&srcv);
            }
            10 => {
                if !v.is_empty() {
                    let i = rng.below(v.len() as u64);
                    sv.insert(i, step);
                    v.insert(i, step);
                }
            }
            11 => {
                if !v.is_empty() {
                    let i = rng.below(v.len() as u64);
                    assert_eq!(sv.remove(i), v.remove(i));
                }
            }
            12 => {
                let s: Vec<u32> = (0..rng.below(30) as u32).collect();
                sv.extend_from_slice(&s);
                v.extend_from_slice(&s);
            }
            13 => {
                let s: Vec<u32> = (0..rng.below(30) as u32).collect();
                sv.extend_from_slice_copy(&s);
                v.extend_from_slice(&s);
            }
            14 => {
                sv.retain(|x| x % 3 != 0);
                v.retain(|x| x % 3 != 0);
            }
            _ => {
                let c: SmallVec<u32, N> = v.iter().copied().collect();
                sv = c;
            }
        }
        assert_eq!(sv.as_slice(), v.as_slice(), "step {step}");
        assert!(sv.capacity() >= sv.len());
        if v.len() > 5000 {
            sv.clear();
            v.clear();
        }
    }
}

#[test]
fn differential_vs_vec_inline_0() { differential::<0>(1); }
#[test]
fn differential_vs_vec_inline_1() { differential::<1>(2); }
#[test]
fn differential_vs_vec_inline_4() { differential::<4>(3); }
#[test]
fn differential_vs_vec_inline_16() { differential::<16>(4); }
