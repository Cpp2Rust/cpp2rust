// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::rc::Rc;

// Zero-initialization ([dcl.init.general]/6): scalars are zero, pointers are
// null. It is also the storage of an object before its constructor runs, so
// creating it has no side effects.
pub trait ZeroInitialization {
    fn zero_init() -> Self;
}

pub trait ZeroInitializationUnsafe: Sized {
    /// # Safety
    /// Unless all zero bytes are a valid Self, the result must be overwritten
    /// before it is used or destroyed.
    unsafe fn zero_init() -> Self;
}

macro_rules! impl_zero_init {
    ($($ty:ty),* $(,)?) => {$(
        impl ZeroInitialization for $ty {
            #[inline]
            fn zero_init() -> Self {
                Default::default()
            }
        }
    )*};
}

impl_zero_init!(
    (),
    bool,
    u8,
    i8,
    u16,
    i16,
    u32,
    i32,
    u64,
    i64,
    u128,
    i128,
    usize,
    isize,
    f32,
    f64,
);

macro_rules! impl_zero_init_unsafe_by_default {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> ZeroInitializationUnsafe for $ty {
            #[inline]
            unsafe fn zero_init() -> Self {
                Default::default()
            }
        }
    )*};
}

impl_zero_init_unsafe_by_default!(
    <> (),
    <> bool,
    <> u8,
    <> i8,
    <> u16,
    <> i16,
    <> u32,
    <> i32,
    <> u64,
    <> i64,
    <> u128,
    <> i128,
    <> usize,
    <> isize,
    <> f32,
    <> f64,
    <T> Vec<T>,
    <T> Option<T>,
);

impl<A: ZeroInitializationUnsafe, B: ZeroInitializationUnsafe> ZeroInitializationUnsafe for (A, B) {
    #[inline]
    unsafe fn zero_init() -> Self {
        unsafe { (A::zero_init(), B::zero_init()) }
    }
}

impl<T: ZeroInitializationUnsafe, const N: usize> ZeroInitializationUnsafe for [T; N] {
    #[inline]
    unsafe fn zero_init() -> Self {
        std::array::from_fn(|_| unsafe { T::zero_init() })
    }
}

impl<T> ZeroInitializationUnsafe for *mut T {
    #[inline]
    unsafe fn zero_init() -> Self {
        std::ptr::null_mut()
    }
}

impl<T> ZeroInitializationUnsafe for *const T {
    #[inline]
    unsafe fn zero_init() -> Self {
        std::ptr::null()
    }
}

impl ZeroInitialization for std::cmp::Ordering {
    #[inline]
    fn zero_init() -> Self {
        std::cmp::Ordering::Equal
    }
}

impl<T> ZeroInitialization for Option<T> {
    #[inline]
    fn zero_init() -> Self {
        None
    }
}

impl<T> ZeroInitialization for Vec<T> {
    #[inline]
    fn zero_init() -> Self {
        Vec::new()
    }
}

impl<T> ZeroInitialization for Box<[T]> {
    #[inline]
    fn zero_init() -> Self {
        Box::new([])
    }
}

impl<K, V> ZeroInitialization for std::collections::BTreeMap<K, V> {
    #[inline]
    fn zero_init() -> Self {
        std::collections::BTreeMap::new()
    }
}

impl<T: ZeroInitialization> ZeroInitialization for Rc<RefCell<T>> {
    #[inline]
    fn zero_init() -> Self {
        Rc::new(RefCell::new(T::zero_init()))
    }
}

impl<T: ZeroInitialization, const N: usize> ZeroInitialization for [T; N] {
    #[inline]
    fn zero_init() -> Self {
        std::array::from_fn(|_| T::zero_init())
    }
}

impl<A: ZeroInitialization, B: ZeroInitialization> ZeroInitialization for (A, B) {
    #[inline]
    fn zero_init() -> Self {
        (A::zero_init(), B::zero_init())
    }
}
