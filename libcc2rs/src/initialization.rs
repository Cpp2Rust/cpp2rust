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
    ($($ty:ty => $value:expr),* $(,)?) => {$(
        impl ZeroInitialization for $ty {
            #[inline]
            fn zero_init() -> Self {
                $value
            }
        }
    )*};
}

impl_zero_init!(
    () => (),
    bool => false,
    u8 => 0,
    i8 => 0,
    u16 => 0,
    i16 => 0,
    u32 => 0,
    i32 => 0,
    u64 => 0,
    i64 => 0,
    u128 => 0,
    i128 => 0,
    usize => 0,
    isize => 0,
    f32 => 0.0,
    f64 => 0.0,
    std::cmp::Ordering => std::cmp::Ordering::Equal,
);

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
