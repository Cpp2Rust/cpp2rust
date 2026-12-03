// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The comparisons that the C++ standard library does with operator< and
// operator==.

use std::cmp::Ordering;

use crate::rc::{AsPointer, Ptr, Value};
use crate::reinterpret::ByteRepr;

// operator<. Records implement it with their comparison operators.
pub trait CppLess: Sized {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool;
}

// TODO: equal and not_equal return a boolean-testable type in C++
// ([concept.booleantestable]); replace bool with BooleanTestable.
pub trait WeaklyEqualityComparableWith<U: WeaklyEqualityComparableWith<Self> = Self>:
    Sized
{
    fn equal(this: Ptr<Self>, rhs: Ptr<U>) -> bool;

    fn not_equal(this: Ptr<Self>, rhs: Ptr<U>) -> bool {
        !Self::equal(this, rhs)
    }
}

pub trait WeaklyEqualityComparableWithUnsafe<U: WeaklyEqualityComparableWithUnsafe<Self> = Self>:
    Sized
{
    /// # Safety
    /// `rhs` must point to a live value.
    unsafe fn equal(this: *const Self, rhs: *const U) -> bool;

    /// # Safety
    /// `this` and `rhs` must point to live values.
    unsafe fn not_equal(this: *const Self, rhs: *const U) -> bool {
        unsafe { !Self::equal(this, rhs) }
    }
}

pub trait EqualityComparable: WeaklyEqualityComparableWith<Self> {}

impl<T: WeaklyEqualityComparableWith<T>> EqualityComparable for T {}

pub trait EqualityComparableUnsafe: WeaklyEqualityComparableWithUnsafe<Self> {}

impl<T: WeaklyEqualityComparableWithUnsafe<T>> EqualityComparableUnsafe for T {}

pub trait EqualityComparableWith<U: EqualityComparable + WeaklyEqualityComparableWith<Self>>:
    EqualityComparable + WeaklyEqualityComparableWith<U>
{
}

impl<T, U> EqualityComparableWith<U> for T
where
    T: EqualityComparable + WeaklyEqualityComparableWith<U>,
    U: EqualityComparable + WeaklyEqualityComparableWith<T>,
{
}

pub trait EqualityComparableWithUnsafe<
    U: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<Self>,
>: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<U>
{
}

impl<T, U> EqualityComparableWithUnsafe<U> for T
where
    T: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<U>,
    U: EqualityComparableUnsafe + WeaklyEqualityComparableWithUnsafe<T>,
{
}

impl<T: PartialOrd + ByteRepr> CppLess for T {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        lhs.with(|a| rhs.with(|b| a < b))
    }
}

macro_rules! impl_weakly_equality_comparable_with {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::WeaklyEqualityComparableWith for $ty
        where
            $ty: PartialEq + $crate::ByteRepr,
        {
            fn equal(this: $crate::Ptr<Self>, rhs: $crate::Ptr<Self>) -> bool {
                this.with(|a| rhs.with(|b| a == b))
            }
        }
    )*};
}
pub(crate) use impl_weakly_equality_comparable_with;

macro_rules! impl_weakly_equality_comparable_with_unsafe {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::WeaklyEqualityComparableWithUnsafe for $ty
        where
            $ty: PartialEq,
        {
            unsafe fn equal(this: *const Self, rhs: *const Self) -> bool {
                unsafe { *this == *rhs }
            }
        }
    )*};
}
pub(crate) use impl_weakly_equality_comparable_with_unsafe;

impl_weakly_equality_comparable_with!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>, <> crate::AnyPtr, <T: crate::fn_ptr::FnSig> crate::FnPtr<T>,
    <T> Option<T>,
);

impl<T: EqualityComparable + ByteRepr> WeaklyEqualityComparableWith for Vec<T> {
    fn equal(this: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        let len = this.with(Vec::len);
        let (a, b) = (this.decay(), rhs.decay());
        len == rhs.with(Vec::len) && (0..len).all(|i| T::equal(a.offset(i), b.offset(i)))
    }
}

impl<T: EqualityComparable + ByteRepr> WeaklyEqualityComparableWith for Box<[T]> {
    fn equal(this: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        let len = this.with(|elems| elems.len());
        let (a, b) = (this.decay(), rhs.decay());
        len == rhs.with(|elems| elems.len()) && (0..len).all(|i| T::equal(a.offset(i), b.offset(i)))
    }
}

impl<A: EqualityComparable, B: EqualityComparable> WeaklyEqualityComparableWith
    for (Value<A>, Value<B>)
where
    Self: ByteRepr,
{
    fn equal(this: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        let pointers = |pair: &Self| {
            (
                AsPointer::<A>::as_pointer(&pair.0),
                AsPointer::<B>::as_pointer(&pair.1),
            )
        };
        let (a0, a1) = this.with(pointers);
        let (b0, b1) = rhs.with(pointers);
        A::equal(a0, b0) && B::equal(a1, b1)
    }
}

impl_weakly_equality_comparable_with_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T, <T: crate::fn_ptr::FnSig> crate::FnPtr<T>,
    <T> Option<T>,
);

impl<T: EqualityComparableUnsafe> WeaklyEqualityComparableWithUnsafe for Vec<T> {
    unsafe fn equal(this: *const Self, rhs: *const Self) -> bool {
        unsafe {
            let (len, a, b) = ((*this).len(), (*this).as_ptr(), (*rhs).as_ptr());
            len == (*rhs).len() && (0..len).all(|i| T::equal(a.add(i), b.add(i)))
        }
    }
}

impl<T: EqualityComparableUnsafe, const N: usize> WeaklyEqualityComparableWithUnsafe for [T; N] {
    unsafe fn equal(this: *const Self, rhs: *const Self) -> bool {
        let (a, b) = (this as *const T, rhs as *const T);
        (0..N).all(|i| unsafe { T::equal(a.add(i), b.add(i)) })
    }
}

impl<A: EqualityComparableUnsafe, B: EqualityComparableUnsafe> WeaklyEqualityComparableWithUnsafe
    for (A, B)
{
    unsafe fn equal(this: *const Self, rhs: *const Self) -> bool {
        unsafe {
            A::equal(&raw const (*this).0, &raw const (*rhs).0)
                && B::equal(&raw const (*this).1, &raw const (*rhs).1)
        }
    }
}

// The order of two values that std::sort and std::map derive from operator<.
pub fn cpp_cmp<T: CppLess>(lhs: &Ptr<T>, rhs: &Ptr<T>) -> Ordering {
    if T::less(lhs.clone(), rhs.clone()) {
        Ordering::Less
    } else if T::less(rhs.clone(), lhs.clone()) {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}
