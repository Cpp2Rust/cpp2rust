// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The comparisons that the C++ standard library does with operator< and
// operator==.

use std::cmp::Ordering;

use crate::overload::{ConvertibleTo, ConvertibleToUnsafe};
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe};
use crate::reinterpret::ByteRepr;

pub trait BooleanTestable: ConvertibleTo<bool> {}

impl<T: ConvertibleTo<bool>> BooleanTestable for T {}

pub trait BooleanTestableUnsafe: ConvertibleToUnsafe<bool> {}

impl<T: ConvertibleToUnsafe<bool>> BooleanTestableUnsafe for T {}

pub trait LessThanComparable<U: ByteRepr = Self>: ByteRepr + Sized {
    type Result: BooleanTestable;

    fn less(__return: Ptr<Self::Result>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>);
    fn is_less(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>) -> bool;
}

pub trait LessThanComparableUnsafe<U = Self>: Sized {
    type Result: BooleanTestableUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn less(
        __return: *mut Self::Result,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    );
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_less(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<U>>) -> bool;
}

pub trait Cpp17EqualityComparable<U: ByteRepr = Self>: ByteRepr + Sized {
    type EqualResult: BooleanTestable;

    fn equal(__return: Ptr<Self::EqualResult>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>);
    fn is_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>) -> bool;
}

pub trait Cpp17EqualityComparableUnsafe<U = Self>: Sized {
    type EqualResult: BooleanTestableUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    );
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_equal(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<U>>) -> bool;
}

pub trait NotEqualComparable<U: ByteRepr = Self>: ByteRepr + Sized {
    type NotEqualResult: BooleanTestable;

    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<U>>,
    );
    fn is_not_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>) -> bool;
}

pub trait NotEqualComparableUnsafe<U = Self>: Sized {
    type NotEqualResult: BooleanTestableUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    );
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_not_equal(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<U>>) -> bool;
}

pub trait WeaklyEqualityComparableWith<U: ByteRepr = Self>:
    Cpp17EqualityComparable<U> + NotEqualComparable<U>
{
}

impl<T, U> WeaklyEqualityComparableWith<U> for T
where
    T: Cpp17EqualityComparable<U> + NotEqualComparable<U>,
    U: Cpp17EqualityComparable<T> + NotEqualComparable<T>,
{
}

pub trait WeaklyEqualityComparableWithUnsafe<U = Self>:
    Cpp17EqualityComparableUnsafe<U> + NotEqualComparableUnsafe<U>
{
}

impl<T, U> WeaklyEqualityComparableWithUnsafe<U> for T
where
    T: Cpp17EqualityComparableUnsafe<U> + NotEqualComparableUnsafe<U>,
    U: Cpp17EqualityComparableUnsafe<T> + NotEqualComparableUnsafe<T>,
{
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

macro_rules! impl_less_than_comparable {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::LessThanComparable for $ty
        where
            $ty: PartialOrd + $crate::ByteRepr,
        {
            type Result = bool;

            fn less(
                __return: $crate::Ptr<bool>,
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) {
                __return.write(<Self as $crate::LessThanComparable>::is_less(a, b));
            }

            fn is_less(
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a < b))
            }
        }
    )*};
}

macro_rules! impl_less_than_comparable_unsafe {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::LessThanComparableUnsafe for $ty
        where
            $ty: PartialOrd,
        {
            type Result = bool;

            unsafe fn less(
                __return: *mut bool,
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) {
                unsafe {
                    __return.write(<Self as $crate::LessThanComparableUnsafe>::is_less(a, b));
                }
            }

            unsafe fn is_less(
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) -> bool {
                unsafe { *a.as_const_ptr() < *b.as_const_ptr() }
            }
        }
    )*};
}

impl_less_than_comparable!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>,
);

impl_less_than_comparable_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T,
);

impl<T: LessThanComparable> LessThanComparable for Vec<T>
where
    Self: ByteRepr,
{
    type Result = bool;

    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_less(a, b));
    }

    fn is_less(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let (a, b) = (a.as_pointer(), b.as_pointer());
        let (m, n) = (a.with(Vec::len), b.with(Vec::len));
        let (a, b) = (a.decay(), b.decay());
        for i in 0..m.min(n) {
            let (x, y) = (LvalueRef::bind(a.offset(i)), LvalueRef::bind(b.offset(i)));
            if T::is_less(x, y) {
                return true;
            }
            let (x, y) = (LvalueRef::bind(b.offset(i)), LvalueRef::bind(a.offset(i)));
            if T::is_less(x, y) {
                return false;
            }
        }
        m < n
    }
}

impl<T: LessThanComparable> LessThanComparable for Box<[T]> {
    type Result = bool;

    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_less(a, b));
    }

    fn is_less(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let (a, b) = (a.as_pointer(), b.as_pointer());
        let (m, n) = (a.with(|elems| elems.len()), b.with(|elems| elems.len()));
        let (a, b) = (a.decay(), b.decay());
        for i in 0..m.min(n) {
            let (x, y) = (LvalueRef::bind(a.offset(i)), LvalueRef::bind(b.offset(i)));
            if T::is_less(x, y) {
                return true;
            }
            let (x, y) = (LvalueRef::bind(b.offset(i)), LvalueRef::bind(a.offset(i)));
            if T::is_less(x, y) {
                return false;
            }
        }
        m < n
    }
}

impl<A: LessThanComparable, B: LessThanComparable> LessThanComparable for (Value<A>, Value<B>)
where
    Self: ByteRepr,
{
    type Result = bool;

    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_less(a, b));
    }

    fn is_less(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let pointers = |pair: &Self| {
            (
                AsPointer::<A>::as_pointer(&pair.0),
                AsPointer::<B>::as_pointer(&pair.1),
            )
        };
        let (a0, a1) = a.as_pointer().with(pointers);
        let (b0, b1) = b.as_pointer().with(pointers);
        let (x, y) = (LvalueRef::bind(a0.clone()), LvalueRef::bind(b0.clone()));
        if A::is_less(x, y) {
            return true;
        }
        if A::is_less(LvalueRef::bind(b0), LvalueRef::bind(a0)) {
            return false;
        }
        B::is_less(LvalueRef::bind(a1), LvalueRef::bind(b1))
    }
}

impl<T: LessThanComparableUnsafe> LessThanComparableUnsafe for Vec<T> {
    type Result = bool;

    unsafe fn less(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_less(a, b)) }
    }

    unsafe fn is_less(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        unsafe {
            let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
            let (m, n) = ((*a).len(), (*b).len());
            let (a, b) = ((*a).as_ptr(), (*b).as_ptr());
            for i in 0..m.min(n) {
                let (x, y) = (
                    LvalueRefUnsafe::bind(a.add(i)),
                    LvalueRefUnsafe::bind(b.add(i)),
                );
                if T::is_less(x, y) {
                    return true;
                }
                let (x, y) = (
                    LvalueRefUnsafe::bind(b.add(i)),
                    LvalueRefUnsafe::bind(a.add(i)),
                );
                if T::is_less(x, y) {
                    return false;
                }
            }
            m < n
        }
    }
}

impl<T: LessThanComparableUnsafe, const N: usize> LessThanComparableUnsafe for [T; N] {
    type Result = bool;

    unsafe fn less(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_less(a, b)) }
    }

    unsafe fn is_less(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        let (a, b) = (a.as_const_ptr().cast::<T>(), b.as_const_ptr().cast::<T>());
        for i in 0..N {
            unsafe {
                let (x, y) = (
                    LvalueRefUnsafe::bind(a.add(i)),
                    LvalueRefUnsafe::bind(b.add(i)),
                );
                if T::is_less(x, y) {
                    return true;
                }
                let (x, y) = (
                    LvalueRefUnsafe::bind(b.add(i)),
                    LvalueRefUnsafe::bind(a.add(i)),
                );
                if T::is_less(x, y) {
                    return false;
                }
            }
        }
        false
    }
}

impl<A: LessThanComparableUnsafe, B: LessThanComparableUnsafe> LessThanComparableUnsafe for (A, B) {
    type Result = bool;

    unsafe fn less(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_less(a, b)) }
    }

    unsafe fn is_less(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        unsafe {
            let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
            let (a0, b0) = (&raw const (*a).0, &raw const (*b).0);
            let (a1, b1) = (&raw const (*a).1, &raw const (*b).1);
            let (x, y) = (LvalueRefUnsafe::bind(a0), LvalueRefUnsafe::bind(b0));
            if A::is_less(x, y) {
                return true;
            }
            let (x, y) = (LvalueRefUnsafe::bind(b0), LvalueRefUnsafe::bind(a0));
            if A::is_less(x, y) {
                return false;
            }
            let (x, y) = (LvalueRefUnsafe::bind(a1), LvalueRefUnsafe::bind(b1));
            B::is_less(x, y)
        }
    }
}

macro_rules! impl_cpp17_equality_comparable {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Cpp17EqualityComparable for $ty
        where
            $ty: PartialEq + $crate::ByteRepr,
        {
            type EqualResult = bool;

            fn equal(
                __return: $crate::Ptr<bool>,
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) {
                __return.write(<Self as $crate::Cpp17EqualityComparable>::is_equal(a, b));
            }

            fn is_equal(
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a == b))
            }
        }
    )*};
}

macro_rules! impl_not_equal_comparable {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::NotEqualComparable for $ty
        where
            $ty: PartialEq + $crate::ByteRepr,
        {
            type NotEqualResult = bool;

            fn not_equal(
                __return: $crate::Ptr<bool>,
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) {
                __return.write(<Self as $crate::NotEqualComparable>::is_not_equal(a, b));
            }

            fn is_not_equal(
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a != b))
            }
        }
    )*};
}

macro_rules! impl_cpp17_equality_comparable_unsafe {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Cpp17EqualityComparableUnsafe for $ty
        where
            $ty: PartialEq,
        {
            type EqualResult = bool;

            unsafe fn equal(
                __return: *mut bool,
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) {
                unsafe {
                    __return.write(<Self as $crate::Cpp17EqualityComparableUnsafe>::is_equal(a, b));
                }
            }

            unsafe fn is_equal(
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) -> bool {
                unsafe { *a.as_const_ptr() == *b.as_const_ptr() }
            }
        }
    )*};
}

macro_rules! impl_not_equal_comparable_unsafe {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::NotEqualComparableUnsafe for $ty
        where
            $ty: PartialEq,
        {
            type NotEqualResult = bool;

            unsafe fn not_equal(
                __return: *mut bool,
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) {
                unsafe {
                    __return.write(<Self as $crate::NotEqualComparableUnsafe>::is_not_equal(a, b));
                }
            }

            unsafe fn is_not_equal(
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) -> bool {
                unsafe { *a.as_const_ptr() != *b.as_const_ptr() }
            }
        }
    )*};
}

impl_cpp17_equality_comparable!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>, <T> Option<T>,
);

impl_not_equal_comparable!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>, <T> Option<T>,
);

impl<T: Cpp17EqualityComparable> Cpp17EqualityComparable for Vec<T>
where
    Self: ByteRepr,
{
    type EqualResult = bool;

    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(a, b));
    }

    fn is_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let (a, b) = (a.as_pointer(), b.as_pointer());
        let len = a.with(Vec::len);
        if len != b.with(Vec::len) {
            return false;
        }
        let (a, b) = (a.decay(), b.decay());
        (0..len).all(|i| {
            let (x, y) = (LvalueRef::bind(a.offset(i)), LvalueRef::bind(b.offset(i)));
            T::is_equal(x, y)
        })
    }
}

impl<T: Cpp17EqualityComparable> NotEqualComparable for Vec<T>
where
    Self: ByteRepr,
{
    type NotEqualResult = bool;

    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(a, b));
    }

    fn is_not_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        !Self::is_equal(a, b)
    }
}

impl<T: Cpp17EqualityComparable> Cpp17EqualityComparable for Box<[T]> {
    type EqualResult = bool;

    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(a, b));
    }

    fn is_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let (a, b) = (a.as_pointer(), b.as_pointer());
        let len = a.with(|elems| elems.len());
        if len != b.with(|elems| elems.len()) {
            return false;
        }
        let (a, b) = (a.decay(), b.decay());
        (0..len).all(|i| {
            let (x, y) = (LvalueRef::bind(a.offset(i)), LvalueRef::bind(b.offset(i)));
            T::is_equal(x, y)
        })
    }
}

impl<T: Cpp17EqualityComparable> NotEqualComparable for Box<[T]> {
    type NotEqualResult = bool;

    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(a, b));
    }

    fn is_not_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        !Self::is_equal(a, b)
    }
}

impl<A: Cpp17EqualityComparable, B: Cpp17EqualityComparable> Cpp17EqualityComparable
    for (Value<A>, Value<B>)
where
    Self: ByteRepr,
{
    type EqualResult = bool;

    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_equal(a, b));
    }

    fn is_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        let pointers = |pair: &Self| {
            (
                AsPointer::<A>::as_pointer(&pair.0),
                AsPointer::<B>::as_pointer(&pair.1),
            )
        };
        let (a0, a1) = a.as_pointer().with(pointers);
        let (b0, b1) = b.as_pointer().with(pointers);
        let (x, y) = (LvalueRef::bind(a0), LvalueRef::bind(b0));
        if !A::is_equal(x, y) {
            return false;
        }
        B::is_equal(LvalueRef::bind(a1), LvalueRef::bind(b1))
    }
}

impl<A: Cpp17EqualityComparable, B: Cpp17EqualityComparable> NotEqualComparable
    for (Value<A>, Value<B>)
where
    Self: ByteRepr,
{
    type NotEqualResult = bool;

    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        __return.write(Self::is_not_equal(a, b));
    }

    fn is_not_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> bool {
        !Self::is_equal(a, b)
    }
}

impl_cpp17_equality_comparable_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T, <T> Option<T>,
);

impl_not_equal_comparable_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T, <T> Option<T>,
);

impl<T: Cpp17EqualityComparableUnsafe> Cpp17EqualityComparableUnsafe for Vec<T> {
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(a, b)) }
    }

    unsafe fn is_equal(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        unsafe {
            let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
            let len = (*a).len();
            if len != (*b).len() {
                return false;
            }
            let (a, b) = ((*a).as_ptr(), (*b).as_ptr());
            (0..len).all(|i| {
                let (x, y) = (
                    LvalueRefUnsafe::bind(a.add(i)),
                    LvalueRefUnsafe::bind(b.add(i)),
                );
                T::is_equal(x, y)
            })
        }
    }
}

impl<T: Cpp17EqualityComparableUnsafe> NotEqualComparableUnsafe for Vec<T> {
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(a, b)) }
    }

    unsafe fn is_not_equal(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe { !Self::is_equal(a, b) }
    }
}

impl<T: Cpp17EqualityComparableUnsafe, const N: usize> Cpp17EqualityComparableUnsafe for [T; N] {
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(a, b)) }
    }

    unsafe fn is_equal(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        let (a, b) = (a.as_const_ptr().cast::<T>(), b.as_const_ptr().cast::<T>());
        (0..N).all(|i| unsafe {
            let (x, y) = (
                LvalueRefUnsafe::bind(a.add(i)),
                LvalueRefUnsafe::bind(b.add(i)),
            );
            T::is_equal(x, y)
        })
    }
}

impl<T: Cpp17EqualityComparableUnsafe, const N: usize> NotEqualComparableUnsafe for [T; N] {
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(a, b)) }
    }

    unsafe fn is_not_equal(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe { !Self::is_equal(a, b) }
    }
}

impl<A: Cpp17EqualityComparableUnsafe, B: Cpp17EqualityComparableUnsafe>
    Cpp17EqualityComparableUnsafe for (A, B)
{
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_equal(a, b)) }
    }

    unsafe fn is_equal(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<Self>>) -> bool {
        unsafe {
            let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
            let (x, y) = (
                LvalueRefUnsafe::bind(&raw const (*a).0),
                LvalueRefUnsafe::bind(&raw const (*b).0),
            );
            if !A::is_equal(x, y) {
                return false;
            }
            let (x, y) = (
                LvalueRefUnsafe::bind(&raw const (*a).1),
                LvalueRefUnsafe::bind(&raw const (*b).1),
            );
            B::is_equal(x, y)
        }
    }
}

impl<A: Cpp17EqualityComparableUnsafe, B: Cpp17EqualityComparableUnsafe> NotEqualComparableUnsafe
    for (A, B)
{
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { __return.write(Self::is_not_equal(a, b)) }
    }

    unsafe fn is_not_equal(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> bool {
        unsafe { !Self::is_equal(a, b) }
    }
}

pub trait GreaterThanComparable<U: ByteRepr = Self>: ByteRepr + Sized {
    type GreaterResult: BooleanTestable;

    fn greater(
        __return: Ptr<Self::GreaterResult>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<U>>,
    );
    fn is_greater(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>) -> bool;
}

pub trait GreaterThanComparableUnsafe<U = Self>: Sized {
    type GreaterResult: BooleanTestableUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    );
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_greater(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<U>>) -> bool;
}

pub trait LessEqualComparable<U: ByteRepr = Self>: ByteRepr + Sized {
    type LessEqualResult: BooleanTestable;

    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<U>>,
    );
    fn is_less_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>) -> bool;
}

pub trait LessEqualComparableUnsafe<U = Self>: Sized {
    type LessEqualResult: BooleanTestableUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    );
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_less_equal(a: LvalueRefUnsafe<Const<Self>>, b: LvalueRefUnsafe<Const<U>>) -> bool;
}

pub trait GreaterEqualComparable<U: ByteRepr = Self>: ByteRepr + Sized {
    type GreaterEqualResult: BooleanTestable;

    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<U>>,
    );
    fn is_greater_equal(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>) -> bool;
}

pub trait GreaterEqualComparableUnsafe<U = Self>: Sized {
    type GreaterEqualResult: BooleanTestableUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    );
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_greater_equal(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    ) -> bool;
}

pub trait PartiallyOrderedWith<U: ByteRepr = Self>:
    LessThanComparable<U>
    + GreaterThanComparable<U>
    + LessEqualComparable<U>
    + GreaterEqualComparable<U>
{
}

impl<T, U> PartiallyOrderedWith<U> for T
where
    T: LessThanComparable<U>
        + GreaterThanComparable<U>
        + LessEqualComparable<U>
        + GreaterEqualComparable<U>,
    U: LessThanComparable<T>
        + GreaterThanComparable<T>
        + LessEqualComparable<T>
        + GreaterEqualComparable<T>,
{
}

pub trait PartiallyOrderedWithUnsafe<U = Self>:
    LessThanComparableUnsafe<U>
    + GreaterThanComparableUnsafe<U>
    + LessEqualComparableUnsafe<U>
    + GreaterEqualComparableUnsafe<U>
{
}

impl<T, U> PartiallyOrderedWithUnsafe<U> for T
where
    T: LessThanComparableUnsafe<U>
        + GreaterThanComparableUnsafe<U>
        + LessEqualComparableUnsafe<U>
        + GreaterEqualComparableUnsafe<U>,
    U: LessThanComparableUnsafe<T>
        + GreaterThanComparableUnsafe<T>
        + LessEqualComparableUnsafe<T>
        + GreaterEqualComparableUnsafe<T>,
{
}

pub trait TotallyOrdered: EqualityComparable + PartiallyOrderedWith<Self> {}

impl<T: EqualityComparable + PartiallyOrderedWith<T>> TotallyOrdered for T {}

pub trait TotallyOrderedUnsafe:
    EqualityComparableUnsafe + PartiallyOrderedWithUnsafe<Self>
{
}

impl<T: EqualityComparableUnsafe + PartiallyOrderedWithUnsafe<T>> TotallyOrderedUnsafe for T {}

pub trait TotallyOrderedWith<
    U: TotallyOrdered + WeaklyEqualityComparableWith<Self> + PartiallyOrderedWith<Self>,
>: TotallyOrdered + EqualityComparableWith<U> + PartiallyOrderedWith<U>
{
}

impl<T, U> TotallyOrderedWith<U> for T
where
    T: TotallyOrdered + EqualityComparableWith<U> + PartiallyOrderedWith<U>,
    U: TotallyOrdered + WeaklyEqualityComparableWith<T> + PartiallyOrderedWith<T>,
{
}

pub trait TotallyOrderedWithUnsafe<
    U: TotallyOrderedUnsafe
        + WeaklyEqualityComparableWithUnsafe<Self>
        + PartiallyOrderedWithUnsafe<Self>,
>: TotallyOrderedUnsafe + EqualityComparableWithUnsafe<U> + PartiallyOrderedWithUnsafe<U>
{
}

impl<T, U> TotallyOrderedWithUnsafe<U> for T
where
    T: TotallyOrderedUnsafe + EqualityComparableWithUnsafe<U> + PartiallyOrderedWithUnsafe<U>,
    U: TotallyOrderedUnsafe + WeaklyEqualityComparableWithUnsafe<T> + PartiallyOrderedWithUnsafe<T>,
{
}

macro_rules! impl_greater_than_comparable {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::GreaterThanComparable for $ty
        where
            $ty: PartialOrd + $crate::ByteRepr,
        {
            type GreaterResult = bool;

            fn greater(
                __return: $crate::Ptr<bool>,
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) {
                __return.write(<Self as $crate::GreaterThanComparable>::is_greater(a, b));
            }

            fn is_greater(
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a > b))
            }
        }
    )*};
}

macro_rules! impl_greater_than_comparable_unsafe {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::GreaterThanComparableUnsafe for $ty
        where
            $ty: PartialOrd,
        {
            type GreaterResult = bool;

            unsafe fn greater(
                __return: *mut bool,
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) {
                unsafe {
                    __return.write(<Self as $crate::GreaterThanComparableUnsafe>::is_greater(a, b));
                }
            }

            unsafe fn is_greater(
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) -> bool {
                unsafe { *a.as_const_ptr() > *b.as_const_ptr() }
            }
        }
    )*};
}

macro_rules! impl_less_equal_comparable {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::LessEqualComparable for $ty
        where
            $ty: PartialOrd + $crate::ByteRepr,
        {
            type LessEqualResult = bool;

            fn less_equal(
                __return: $crate::Ptr<bool>,
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) {
                __return.write(<Self as $crate::LessEqualComparable>::is_less_equal(a, b));
            }

            fn is_less_equal(
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a <= b))
            }
        }
    )*};
}

macro_rules! impl_less_equal_comparable_unsafe {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::LessEqualComparableUnsafe for $ty
        where
            $ty: PartialOrd,
        {
            type LessEqualResult = bool;

            unsafe fn less_equal(
                __return: *mut bool,
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) {
                unsafe {
                    __return.write(
                        <Self as $crate::LessEqualComparableUnsafe>::is_less_equal(a, b),
                    );
                }
            }

            unsafe fn is_less_equal(
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) -> bool {
                unsafe { *a.as_const_ptr() <= *b.as_const_ptr() }
            }
        }
    )*};
}

macro_rules! impl_greater_equal_comparable {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::GreaterEqualComparable for $ty
        where
            $ty: PartialOrd + $crate::ByteRepr,
        {
            type GreaterEqualResult = bool;

            fn greater_equal(
                __return: $crate::Ptr<bool>,
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) {
                __return.write(<Self as $crate::GreaterEqualComparable>::is_greater_equal(a, b));
            }

            fn is_greater_equal(
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a >= b))
            }
        }
    )*};
}

macro_rules! impl_greater_equal_comparable_unsafe {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::GreaterEqualComparableUnsafe for $ty
        where
            $ty: PartialOrd,
        {
            type GreaterEqualResult = bool;

            unsafe fn greater_equal(
                __return: *mut bool,
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) {
                unsafe {
                    __return.write(
                        <Self as $crate::GreaterEqualComparableUnsafe>::is_greater_equal(a, b),
                    );
                }
            }

            unsafe fn is_greater_equal(
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) -> bool {
                unsafe { *a.as_const_ptr() >= *b.as_const_ptr() }
            }
        }
    )*};
}

impl_greater_than_comparable!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>,
);

impl_greater_than_comparable_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T,
);

impl_less_equal_comparable!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>,
);

impl_less_equal_comparable_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T,
);

impl_greater_equal_comparable!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>,
);

impl_greater_equal_comparable_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T,
);

pub trait ThreeWayComparable: EqualityComparable + PartiallyOrderedWith<Self> {
    type Category: Into<crate::PartialOrdering>;

    fn three_way(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> Self::Category;
}

pub trait ThreeWayComparableUnsafe:
    EqualityComparableUnsafe + PartiallyOrderedWithUnsafe<Self>
{
    type Category: Into<crate::PartialOrdering>;

    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn three_way(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> Self::Category;
}

pub trait ThreeWayComparableWith<
    U: ThreeWayComparable
        + ThreeWayComparableWith<Self>
        + WeaklyEqualityComparableWith<Self>
        + PartiallyOrderedWith<Self>,
>: ThreeWayComparable + WeaklyEqualityComparableWith<U> + PartiallyOrderedWith<U>
{
    type CategoryWith: Into<crate::PartialOrdering>;

    fn three_way_with(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<U>>) -> Self::CategoryWith;
}

pub trait ThreeWayComparableWithUnsafe<
    U: ThreeWayComparableUnsafe
        + ThreeWayComparableWithUnsafe<Self>
        + WeaklyEqualityComparableWithUnsafe<Self>
        + PartiallyOrderedWithUnsafe<Self>,
>:
    ThreeWayComparableUnsafe + WeaklyEqualityComparableWithUnsafe<U> + PartiallyOrderedWithUnsafe<U>
{
    type CategoryWith: Into<crate::PartialOrdering>;

    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn three_way_with(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    ) -> Self::CategoryWith;
}

impl<T: ThreeWayComparable> ThreeWayComparableWith<T> for T {
    type CategoryWith = T::Category;

    fn three_way_with(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> Self::CategoryWith {
        T::three_way(a, b)
    }
}

impl<T: ThreeWayComparableUnsafe> ThreeWayComparableWithUnsafe<T> for T {
    type CategoryWith = T::Category;

    unsafe fn three_way_with(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> Self::CategoryWith {
        unsafe { T::three_way(a, b) }
    }
}

macro_rules! impl_three_way_comparable {
    ($category:ident, $order:ident :: $compare:ident, $(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::ThreeWayComparable for $ty
        where
            $ty: $order
                + $crate::ByteRepr
                + $crate::EqualityComparable
                + $crate::PartiallyOrderedWith,
        {
            type Category = $crate::$category;

            fn three_way(
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) -> Self::Category {
                let (a, b) = (a.as_pointer(), b.as_pointer());
                a.with(|a| b.with(|b| $crate::$category::from($order::$compare(a, b))))
            }
        }
    )*};
}

macro_rules! impl_three_way_comparable_unsafe {
    ($category:ident, $order:ident :: $compare:ident, $(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::ThreeWayComparableUnsafe for $ty
        where
            $ty: $order,
        {
            type Category = $crate::$category;

            unsafe fn three_way(
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) -> Self::Category {
                let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
                unsafe { $crate::$category::from($order::$compare(&*a, &*b)) }
            }
        }
    )*};
}

impl_three_way_comparable!(
    StrongOrdering, Ord::cmp,
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize,
    <T> Ptr<T>,
);

impl_three_way_comparable!(PartialOrdering, PartialOrd::partial_cmp, <> f32, <> f64);

impl_three_way_comparable_unsafe!(
    StrongOrdering, Ord::cmp,
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize,
    <T> *mut T, <T> *const T,
);

impl_three_way_comparable_unsafe!(PartialOrdering, PartialOrd::partial_cmp, <> f32, <> f64);

// The order of two values that std::sort and std::map derive from operator<.
pub fn cpp_cmp<T: LessThanComparable>(lhs: &Ptr<T>, rhs: &Ptr<T>) -> Ordering {
    let (x, y) = (LvalueRef::bind(lhs.clone()), LvalueRef::bind(rhs.clone()));
    if T::is_less(x, y) {
        return Ordering::Less;
    }
    let (x, y) = (LvalueRef::bind(rhs.clone()), LvalueRef::bind(lhs.clone()));
    if T::is_less(x, y) {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

#[macro_export]
macro_rules! comparison {
    ($trait:path, $method:ident, $test:ident, $result:ident = bool, $rhs:ty,
     |$a:ident, $b:ident| $body:block) => {
        type $result = bool;
        fn $method(
            __return: $crate::Ptr<bool>,
            $a: $crate::LvalueRef<$crate::Const<Self>>,
            $b: $crate::LvalueRef<$crate::Const<$rhs>>,
        ) {
            __return.write(<Self as $trait>::$test($a, $b));
        }
        fn $test(
            $a: $crate::LvalueRef<$crate::Const<Self>>,
            $b: $crate::LvalueRef<$crate::Const<$rhs>>,
        ) -> bool {
            let $a = $a.as_pointer();
            let $b = $b.as_pointer();
            $body
        }
    };
    ($trait:path, $method:ident, $test:ident, $result:ident = $ty:ty, $rhs:ty,
     |$slot:ident, $a:ident, $b:ident| $slot_body:block,
     |$c:ident, $d:ident| $test_body:block) => {
        type $result = $ty;
        fn $method(
            $slot: $crate::Ptr<$ty>,
            $a: $crate::LvalueRef<$crate::Const<Self>>,
            $b: $crate::LvalueRef<$crate::Const<$rhs>>,
        ) {
            let $a = $a.as_pointer();
            let $b = $b.as_pointer();
            $slot_body
        }
        fn $test(
            $c: $crate::LvalueRef<$crate::Const<Self>>,
            $d: $crate::LvalueRef<$crate::Const<$rhs>>,
        ) -> bool {
            let $c = $c.as_pointer();
            let $d = $d.as_pointer();
            $test_body
        }
    };
    ($trait:path, $method:ident, $result:ident = $ty:ty, |$a:ident, $b:ident| $body:block) => {
        type $result = $ty;
        fn $method(
            $a: $crate::LvalueRef<$crate::Const<Self>>,
            $b: $crate::LvalueRef<$crate::Const<Self>>,
        ) -> $ty {
            let $a = $a.as_pointer();
            let $b = $b.as_pointer();
            $body
        }
    };
}

#[macro_export]
macro_rules! comparison_unsafe {
    ($trait:path, $method:ident, $test:ident, $result:ident = bool, $rhs:ty,
     |$a:ident, $b:ident| $body:block) => {
        type $result = bool;
        unsafe fn $method(
            __return: *mut bool,
            $a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            $b: $crate::LvalueRefUnsafe<$crate::Const<$rhs>>,
        ) {
            unsafe { __return.write(<Self as $trait>::$test($a, $b)) }
        }
        unsafe fn $test(
            $a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            $b: $crate::LvalueRefUnsafe<$crate::Const<$rhs>>,
        ) -> bool {
            let $a = $a.as_ptr() as *const Self;
            let $b = $b.as_ptr() as *const $rhs;
            $body
        }
    };
    ($trait:path, $method:ident, $test:ident, $result:ident = $ty:ty, $rhs:ty,
     |$slot:ident, $a:ident, $b:ident| $slot_body:block,
     |$c:ident, $d:ident| $test_body:block) => {
        type $result = $ty;
        unsafe fn $method(
            $slot: *mut $ty,
            $a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            $b: $crate::LvalueRefUnsafe<$crate::Const<$rhs>>,
        ) {
            let $a = $a.as_ptr() as *const Self;
            let $b = $b.as_ptr() as *const $rhs;
            $slot_body
        }
        unsafe fn $test(
            $c: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            $d: $crate::LvalueRefUnsafe<$crate::Const<$rhs>>,
        ) -> bool {
            let $c = $c.as_ptr() as *const Self;
            let $d = $d.as_ptr() as *const $rhs;
            $test_body
        }
    };
    ($trait:path, $method:ident, $result:ident = $ty:ty, |$a:ident, $b:ident| $body:block) => {
        type $result = $ty;
        unsafe fn $method(
            $a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            $b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
        ) -> $ty {
            let $a = $a.as_ptr() as *const Self;
            let $b = $b.as_ptr() as *const Self;
            $body
        }
    };
}
