// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::rc::Ptr;

pub trait CppFrom<S>: Sized {
    fn cpp_from(src: Ptr<S>) -> Self;

    fn cpp_from_move(src: Ptr<S>) -> Self {
        Self::cpp_from(src)
    }
}

pub trait CppFromUnsafe<S>: Sized {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn cpp_from(src: *const S) -> Self;

    /// # Safety
    /// `src` must point to a live value.
    unsafe fn cpp_from_move(src: *mut S) -> Self {
        unsafe { Self::cpp_from(src) }
    }
}

// The construction of a T from a T, by its copy or move constructor.
impl<T: crate::ZeroInitialization + crate::CopyConstructible> CppFrom<T> for T {
    fn cpp_from(src: Ptr<T>) -> T {
        crate::copy_constructed(src)
    }

    fn cpp_from_move(src: Ptr<T>) -> T {
        crate::move_constructed(&src)
    }
}

impl<T: crate::CopyConstructibleUnsafe> CppFromUnsafe<T> for T {
    unsafe fn cpp_from(src: *const T) -> T {
        unsafe { crate::copy_constructed_unsafe(src) }
    }

    unsafe fn cpp_from_move(src: *mut T) -> T {
        unsafe { crate::move_constructed_unsafe(src) }
    }
}

#[macro_export]
macro_rules! cpp_type {
    ($cpp:literal, $rust:ty) => {
        $rust
    };
}
