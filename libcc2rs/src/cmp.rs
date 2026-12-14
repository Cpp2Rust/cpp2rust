// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The comparisons that the C++ standard library does with operator< and
// operator==.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

use crate::conversion::{
    BooleanTestable, BooleanTestableUnsafe, ConvertibleTo, ConvertibleToUnsafe,
};
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::{
    Const, LvalueRef, LvalueRefUnsafe, RemoveCvref, RvalueRef, RvalueRefUnsafe,
};
use crate::reinterpret::ByteRepr;
use crate::type_traits::{FalseType, IsThreeWayComparable, TrueType};
use crate::{
    PartialOrdering, StrongOrdering, WEAK_ORDERING_EQUIVALENT, WEAK_ORDERING_GREATER,
    WEAK_ORDERING_LESS, WeakOrdering, ZeroInitialization, ZeroInitializationUnsafe,
};

pub trait LessThanComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type Result: BooleanTestable + ZeroInitialization;

    fn less(__return: Ptr<Self::Result>, a: L, b: R);

    fn is_less(a: L, b: R) -> bool {
        let __r: Value<Self::Result> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::less(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::Result as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait LessThanComparableUnsafe<
    U: ZeroInitializationUnsafe = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ZeroInitializationUnsafe + Sized
{
    type Result: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn less(__return: *mut Self::Result, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_less(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::Result = ZeroInitializationUnsafe::zero_init();
            Self::less(&raw mut __r, a, b);
            let mut __v = false;
            <Self::Result as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw const __r),
            );
            __v
        }
    }
}

pub trait Cpp17EqualityComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type EqualResult: BooleanTestable + ZeroInitialization;

    fn equal(__return: Ptr<Self::EqualResult>, a: L, b: R);

    fn is_equal(a: L, b: R) -> bool {
        let __r: Value<Self::EqualResult> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::equal(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::EqualResult as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait Cpp17EqualityComparableUnsafe<
    U: ZeroInitializationUnsafe = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ZeroInitializationUnsafe + Sized
{
    type EqualResult: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn equal(__return: *mut Self::EqualResult, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_equal(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::EqualResult = ZeroInitializationUnsafe::zero_init();
            Self::equal(&raw mut __r, a, b);
            let mut __v = false;
            <Self::EqualResult as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw const __r),
            );
            __v
        }
    }
}

pub trait NotEqualComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type NotEqualResult: BooleanTestable + ZeroInitialization;

    fn not_equal(__return: Ptr<Self::NotEqualResult>, a: L, b: R);

    fn is_not_equal(a: L, b: R) -> bool {
        let __r: Value<Self::NotEqualResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::not_equal(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::NotEqualResult as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait NotEqualComparableUnsafe<
    U: ZeroInitializationUnsafe = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ZeroInitializationUnsafe + Sized
{
    type NotEqualResult: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn not_equal(__return: *mut Self::NotEqualResult, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_not_equal(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::NotEqualResult = ZeroInitializationUnsafe::zero_init();
            Self::not_equal(&raw mut __r, a, b);
            let mut __v = false;
            <Self::NotEqualResult as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw const __r),
            );
            __v
        }
    }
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

pub trait WeaklyEqualityComparableWithUnsafe<U: ZeroInitializationUnsafe = Self>:
    Cpp17EqualityComparableUnsafe<U> + NotEqualComparableUnsafe<U>
{
}

impl<T, U: ZeroInitializationUnsafe> WeaklyEqualityComparableWithUnsafe<U> for T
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
    (@refs [$($gen:tt)*] $ty:ty;) => {};
    (@refs [$($gen:tt)*] $ty:ty; $l:ty, $r:ty; $($rest:tt)*) => {
        impl<$($gen)*> $crate::LessThanComparable<$ty, $l, $r> for $ty
        where
            $ty: PartialOrd + $crate::ByteRepr,
        {
            type Result = bool;

            fn less(__return: $crate::Ptr<bool>, a: $l, b: $r) {
                __return.write(<Self as $crate::LessThanComparable<$ty, $l, $r>>::is_less(a, b));
            }

            fn is_less(a: $l, b: $r) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a < b))
            }
        }
        impl_less_than_comparable!(@refs [$($gen)*] $ty; $($rest)*);
    };
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl_less_than_comparable!(@refs [$($param),*] $ty;
            $crate::LvalueRef<$ty>, $crate::LvalueRef<$ty>;
            $crate::LvalueRef<$ty>, $crate::LvalueRef<$crate::Const<$ty>>;
            $crate::LvalueRef<$crate::Const<$ty>>, $crate::LvalueRef<$ty>;
            $crate::LvalueRef<$crate::Const<$ty>>, $crate::LvalueRef<$crate::Const<$ty>>;);
    )*};
}

macro_rules! impl_less_than_comparable_unsafe {
    (@refs [$($gen:tt)*] $ty:ty;) => {};
    (@refs [$($gen:tt)*] $ty:ty; $l:ty, $r:ty; $($rest:tt)*) => {
        impl<$($gen)*> $crate::LessThanComparableUnsafe<$ty, $l, $r> for $ty
        where
            $ty: PartialOrd,
        {
            type Result = bool;

            unsafe fn less(__return: *mut bool, a: $l, b: $r) {
                unsafe {
                    __return.write(
                        <Self as $crate::LessThanComparableUnsafe<$ty, $l, $r>>::is_less(a, b),
                    );
                }
            }

            unsafe fn is_less(a: $l, b: $r) -> bool {
                unsafe { *(a.as_ptr() as *const $ty) < *(b.as_ptr() as *const $ty) }
            }
        }
        impl_less_than_comparable_unsafe!(@refs [$($gen)*] $ty; $($rest)*);
    };
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl_less_than_comparable_unsafe!(@refs [$($param),*] $ty;
            $crate::LvalueRefUnsafe<$ty>, $crate::LvalueRefUnsafe<$ty>;
            $crate::LvalueRefUnsafe<$ty>, $crate::LvalueRefUnsafe<$crate::Const<$ty>>;
            $crate::LvalueRefUnsafe<$crate::Const<$ty>>, $crate::LvalueRefUnsafe<$ty>;
            $crate::LvalueRefUnsafe<$crate::Const<$ty>>, $crate::LvalueRefUnsafe<$crate::Const<$ty>>;);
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
    (@refs [$($gen:tt)*] $ty:ty;) => {};
    (@refs [$($gen:tt)*] $ty:ty; $l:ty, $r:ty; $($rest:tt)*) => {
        impl<$($gen)*> $crate::Cpp17EqualityComparable<$ty, $l, $r> for $ty
        where
            $ty: PartialEq + $crate::ByteRepr,
        {
            type EqualResult = bool;

            fn equal(__return: $crate::Ptr<bool>, a: $l, b: $r) {
                __return.write(
                    <Self as $crate::Cpp17EqualityComparable<$ty, $l, $r>>::is_equal(a, b),
                );
            }

            fn is_equal(a: $l, b: $r) -> bool {
                a.as_pointer().with(|a| b.as_pointer().with(|b| a == b))
            }
        }
        impl_cpp17_equality_comparable!(@refs [$($gen)*] $ty; $($rest)*);
    };
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl_cpp17_equality_comparable!(@refs [$($param $(: $bound)?),*] $ty;
            $crate::LvalueRef<$ty>, $crate::LvalueRef<$ty>;
            $crate::LvalueRef<$ty>, $crate::LvalueRef<$crate::Const<$ty>>;
            $crate::LvalueRef<$crate::Const<$ty>>, $crate::LvalueRef<$ty>;
            $crate::LvalueRef<$crate::Const<$ty>>, $crate::LvalueRef<$crate::Const<$ty>>;);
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
    (@refs [$($gen:tt)*] $ty:ty;) => {};
    (@refs [$($gen:tt)*] $ty:ty; $l:ty, $r:ty; $($rest:tt)*) => {
        impl<$($gen)*> $crate::Cpp17EqualityComparableUnsafe<$ty, $l, $r> for $ty
        where
            $ty: PartialEq,
        {
            type EqualResult = bool;

            unsafe fn equal(__return: *mut bool, a: $l, b: $r) {
                unsafe {
                    __return.write(
                        <Self as $crate::Cpp17EqualityComparableUnsafe<$ty, $l, $r>>::is_equal(a, b),
                    );
                }
            }

            unsafe fn is_equal(a: $l, b: $r) -> bool {
                unsafe { *(a.as_ptr() as *const $ty) == *(b.as_ptr() as *const $ty) }
            }
        }
        impl_cpp17_equality_comparable_unsafe!(@refs [$($gen)*] $ty; $($rest)*);
    };
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl_cpp17_equality_comparable_unsafe!(@refs [$($param $(: $bound)?),*] $ty;
            $crate::LvalueRefUnsafe<$ty>, $crate::LvalueRefUnsafe<$ty>;
            $crate::LvalueRefUnsafe<$ty>, $crate::LvalueRefUnsafe<$crate::Const<$ty>>;
            $crate::LvalueRefUnsafe<$crate::Const<$ty>>, $crate::LvalueRefUnsafe<$ty>;
            $crate::LvalueRefUnsafe<$crate::Const<$ty>>, $crate::LvalueRefUnsafe<$crate::Const<$ty>>;);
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
    <T> Ptr<T>, <T> Option<T>, <> crate::DataMemberPointer,
);

impl_not_equal_comparable!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>, <T> Option<T>, <> crate::DataMemberPointer,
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
    <T> *mut T, <T> *const T, <T> Option<T>, <> crate::DataMemberPointer,
);

impl_not_equal_comparable_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T, <T> Option<T>, <> crate::DataMemberPointer,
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

pub trait GreaterThanComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type GreaterResult: BooleanTestable + ZeroInitialization;

    fn greater(__return: Ptr<Self::GreaterResult>, a: L, b: R);

    fn is_greater(a: L, b: R) -> bool {
        let __r: Value<Self::GreaterResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::greater(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::GreaterResult as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait GreaterThanComparableUnsafe<
    U: ZeroInitializationUnsafe = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ZeroInitializationUnsafe + Sized
{
    type GreaterResult: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn greater(__return: *mut Self::GreaterResult, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_greater(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::GreaterResult = ZeroInitializationUnsafe::zero_init();
            Self::greater(&raw mut __r, a, b);
            let mut __v = false;
            <Self::GreaterResult as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw const __r),
            );
            __v
        }
    }
}

pub trait LessEqualComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type LessEqualResult: BooleanTestable + ZeroInitialization;

    fn less_equal(__return: Ptr<Self::LessEqualResult>, a: L, b: R);

    fn is_less_equal(a: L, b: R) -> bool {
        let __r: Value<Self::LessEqualResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::less_equal(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::LessEqualResult as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait LessEqualComparableUnsafe<
    U: ZeroInitializationUnsafe = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ZeroInitializationUnsafe + Sized
{
    type LessEqualResult: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn less_equal(__return: *mut Self::LessEqualResult, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_less_equal(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::LessEqualResult = ZeroInitializationUnsafe::zero_init();
            Self::less_equal(&raw mut __r, a, b);
            let mut __v = false;
            <Self::LessEqualResult as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw const __r),
            );
            __v
        }
    }
}

pub trait GreaterEqualComparable<
    U: ByteRepr = Self,
    L: RemoveCvref<Type = Self> = LvalueRef<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRef<Const<U>>,
>: ByteRepr + Sized
{
    type GreaterEqualResult: BooleanTestable + ZeroInitialization;

    fn greater_equal(__return: Ptr<Self::GreaterEqualResult>, a: L, b: R);

    fn is_greater_equal(a: L, b: R) -> bool {
        let __r: Value<Self::GreaterEqualResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self::greater_equal(__r.as_pointer(), a, b);
        let __v: Value<bool> = Rc::new(RefCell::new(false));
        <Self::GreaterEqualResult as ConvertibleTo<bool>>::convert(
            __v.as_pointer(),
            RvalueRef::bind(__r.as_pointer()),
        );
        __v.as_pointer().read()
    }
}

pub trait GreaterEqualComparableUnsafe<
    U: ZeroInitializationUnsafe = Self,
    L: RemoveCvref<Type = Self> = LvalueRefUnsafe<Const<Self>>,
    R: RemoveCvref<Type = U> = LvalueRefUnsafe<Const<U>>,
>: ZeroInitializationUnsafe + Sized
{
    type GreaterEqualResult: BooleanTestableUnsafe + ZeroInitializationUnsafe;

    /// # Safety
    /// `__return` must point to writable storage for the result, and `a` and `b` must refer to
    /// live values.
    unsafe fn greater_equal(__return: *mut Self::GreaterEqualResult, a: L, b: R);
    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn is_greater_equal(a: L, b: R) -> bool {
        unsafe {
            let mut __r: Self::GreaterEqualResult = ZeroInitializationUnsafe::zero_init();
            Self::greater_equal(&raw mut __r, a, b);
            let mut __v = false;
            <Self::GreaterEqualResult as ConvertibleToUnsafe<bool>>::convert(
                &raw mut __v,
                RvalueRefUnsafe::bind(&raw const __r),
            );
            __v
        }
    }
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

pub trait PartiallyOrderedWithUnsafe<U: ZeroInitializationUnsafe = Self>:
    LessThanComparableUnsafe<U>
    + GreaterThanComparableUnsafe<U>
    + LessEqualComparableUnsafe<U>
    + GreaterEqualComparableUnsafe<U>
{
}

impl<T, U: ZeroInitializationUnsafe> PartiallyOrderedWithUnsafe<U> for T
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
    type Category: Into<crate::PartialOrdering> + ByteRepr + ZeroInitialization;

    fn three_way(
        __return: Ptr<Self::Category>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    );
}

pub trait ThreeWayComparableUnsafe:
    EqualityComparableUnsafe + PartiallyOrderedWithUnsafe<Self>
{
    type Category: Into<crate::PartialOrdering> + ZeroInitializationUnsafe;

    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn three_way(
        __return: *mut Self::Category,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    );
}

pub trait ThreeWayComparableWith<
    U: ThreeWayComparable
        + ThreeWayComparableWith<Self>
        + WeaklyEqualityComparableWith<Self>
        + PartiallyOrderedWith<Self>,
>: ThreeWayComparable + WeaklyEqualityComparableWith<U> + PartiallyOrderedWith<U>
{
    type CategoryWith: Into<crate::PartialOrdering> + ByteRepr + ZeroInitialization;

    fn three_way_with(
        __return: Ptr<Self::CategoryWith>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<U>>,
    );
}

pub trait ThreeWayComparableWithUnsafe<
    U: ThreeWayComparableUnsafe
        + ThreeWayComparableWithUnsafe<Self>
        + WeaklyEqualityComparableWithUnsafe<Self>
        + PartiallyOrderedWithUnsafe<Self>,
>:
    ThreeWayComparableUnsafe + WeaklyEqualityComparableWithUnsafe<U> + PartiallyOrderedWithUnsafe<U>
{
    type CategoryWith: Into<crate::PartialOrdering> + ZeroInitializationUnsafe;

    /// # Safety
    /// `a` and `b` must refer to live values.
    unsafe fn three_way_with(
        __return: *mut Self::CategoryWith,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<U>>,
    );
}

impl<T: ThreeWayComparable> ThreeWayComparableWith<T> for T {
    type CategoryWith = T::Category;

    fn three_way_with(
        __return: Ptr<Self::CategoryWith>,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        T::three_way(__return, a, b)
    }
}

impl<T: ThreeWayComparableUnsafe> ThreeWayComparableWithUnsafe<T> for T {
    type CategoryWith = T::Category;

    unsafe fn three_way_with(
        __return: *mut Self::CategoryWith,
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) {
        unsafe { T::three_way(__return, a, b) }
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
                __return: $crate::Ptr<Self::Category>,
                a: $crate::LvalueRef<$crate::Const<Self>>,
                b: $crate::LvalueRef<$crate::Const<Self>>,
            ) {
                let (a, b) = (a.as_pointer(), b.as_pointer());
                __return.write(a.with(|a| b.with(|b| $crate::$category::from($order::$compare(a, b)))));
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
                __return: *mut Self::Category,
                a: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
                b: $crate::LvalueRefUnsafe<$crate::Const<Self>>,
            ) {
                let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
                unsafe { __return.write($crate::$category::from($order::$compare(&*a, &*b))) }
            }
        }
    )*};
}

// [expos.only.entity]/2: synth-three-way compares with <=> when T models
// three_way_comparable, and otherwise with < in both directions, giving a
// weak_ordering. IsThreeWayComparable selects the implementation.
pub trait SynthThreeWay<T: ByteRepr> {
    type Result: Into<PartialOrdering> + From<StrongOrdering> + Copy + ByteRepr + ZeroInitialization;

    fn synth_three_way(t: LvalueRef<Const<T>>, u: LvalueRef<Const<T>>) -> Self::Result;
}

impl<T: ThreeWayComparable> SynthThreeWay<T> for TrueType
where
    T::Category: From<StrongOrdering> + Copy,
{
    type Result = T::Category;

    fn synth_three_way(t: LvalueRef<Const<T>>, u: LvalueRef<Const<T>>) -> T::Category {
        let __r: Value<T::Category> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        T::three_way(__r.as_pointer(), t, u);
        Rc::try_unwrap(__r).ok().unwrap().into_inner()
    }
}

impl<T: LessThanComparable> SynthThreeWay<T> for FalseType {
    type Result = WeakOrdering;

    fn synth_three_way(t: LvalueRef<Const<T>>, u: LvalueRef<Const<T>>) -> WeakOrdering {
        let (t, u) = (t.as_pointer(), u.as_pointer());
        if T::is_less(LvalueRef::bind(t.clone()), LvalueRef::bind(u.clone())) {
            WEAK_ORDERING_LESS
        } else if T::is_less(LvalueRef::bind(u), LvalueRef::bind(t)) {
            WEAK_ORDERING_GREATER
        } else {
            WEAK_ORDERING_EQUIVALENT
        }
    }
}

pub trait SynthThreeWayUnsafe<T> {
    type Result: Into<PartialOrdering> + From<StrongOrdering> + Copy + ZeroInitializationUnsafe;

    /// # Safety
    /// `t` and `u` must refer to live values.
    unsafe fn synth_three_way(
        t: LvalueRefUnsafe<Const<T>>,
        u: LvalueRefUnsafe<Const<T>>,
    ) -> Self::Result;
}

impl<T: ThreeWayComparableUnsafe> SynthThreeWayUnsafe<T> for TrueType
where
    T::Category: From<StrongOrdering> + Copy,
{
    type Result = T::Category;

    unsafe fn synth_three_way(
        t: LvalueRefUnsafe<Const<T>>,
        u: LvalueRefUnsafe<Const<T>>,
    ) -> T::Category {
        unsafe {
            let mut __r: T::Category = ZeroInitializationUnsafe::zero_init();
            T::three_way(&raw mut __r, t, u);
            __r
        }
    }
}

impl<T: LessThanComparableUnsafe> SynthThreeWayUnsafe<T> for FalseType {
    type Result = WeakOrdering;

    unsafe fn synth_three_way(
        t: LvalueRefUnsafe<Const<T>>,
        u: LvalueRefUnsafe<Const<T>>,
    ) -> WeakOrdering {
        let (t, u) = (t.as_const_ptr(), u.as_const_ptr());
        unsafe {
            if T::is_less(LvalueRefUnsafe::bind(t), LvalueRefUnsafe::bind(u)) {
                WEAK_ORDERING_LESS
            } else if T::is_less(LvalueRefUnsafe::bind(u), LvalueRefUnsafe::bind(t)) {
                WEAK_ORDERING_GREATER
            } else {
                WEAK_ORDERING_EQUIVALENT
            }
        }
    }
}

// [expos.only.entity]/3: synth-three-way-result<T>.
pub type SynthThreeWayResult<T> = <<T as IsThreeWayComparable>::Type as SynthThreeWay<T>>::Result;

pub type SynthThreeWayResultUnsafe<T> =
    <<T as IsThreeWayComparable>::Type as SynthThreeWayUnsafe<T>>::Result;

pub fn synth_three_way<T: IsThreeWayComparable + ByteRepr>(
    t: LvalueRef<Const<T>>,
    u: LvalueRef<Const<T>>,
) -> SynthThreeWayResult<T>
where
    T::Type: SynthThreeWay<T>,
{
    <T::Type as SynthThreeWay<T>>::synth_three_way(t, u)
}

/// # Safety
/// `t` and `u` must refer to live values.
pub unsafe fn synth_three_way_unsafe<T: IsThreeWayComparable>(
    t: LvalueRefUnsafe<Const<T>>,
    u: LvalueRefUnsafe<Const<T>>,
) -> SynthThreeWayResultUnsafe<T>
where
    T::Type: SynthThreeWayUnsafe<T>,
{
    unsafe { <T::Type as SynthThreeWayUnsafe<T>>::synth_three_way(t, u) }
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
