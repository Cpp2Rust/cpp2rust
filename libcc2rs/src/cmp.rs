// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The comparisons that the C++ standard library does with operator< and
// operator==.

use std::cmp::Ordering;

use crate::rc::{AsPointer, Ptr, Value};
use crate::reinterpret::ByteRepr;

pub trait LessThanComparable: Sized {
    fn less(this: Ptr<Self>, rhs: Ptr<Self>) -> bool;
}

pub trait LessThanComparableUnsafe: Sized {
    /// # Safety
    /// `this` and `rhs` must point to live values.
    unsafe fn less(this: *const Self, rhs: *const Self) -> bool;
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

macro_rules! impl_less_than_comparable {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::LessThanComparable for $ty
        where
            $ty: PartialOrd + $crate::ByteRepr,
        {
            fn less(this: $crate::Ptr<Self>, rhs: $crate::Ptr<Self>) -> bool {
                this.with(|a| rhs.with(|b| a < b))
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
            unsafe fn less(this: *const Self, rhs: *const Self) -> bool {
                unsafe { *this < *rhs }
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

impl<T: LessThanComparable + ByteRepr> LessThanComparable for Vec<T> {
    fn less(this: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        let (m, n) = (this.with(Vec::len), rhs.with(Vec::len));
        let (a, b) = (this.decay(), rhs.decay());
        for i in 0..m.min(n) {
            if T::less(a.offset(i), b.offset(i)) {
                return true;
            }
            if T::less(b.offset(i), a.offset(i)) {
                return false;
            }
        }
        m < n
    }
}

impl<T: LessThanComparable + ByteRepr> LessThanComparable for Box<[T]> {
    fn less(this: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        let (m, n) = (
            this.with(|elems| elems.len()),
            rhs.with(|elems| elems.len()),
        );
        let (a, b) = (this.decay(), rhs.decay());
        for i in 0..m.min(n) {
            if T::less(a.offset(i), b.offset(i)) {
                return true;
            }
            if T::less(b.offset(i), a.offset(i)) {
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
    fn less(this: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        let pointers = |pair: &Self| {
            (
                AsPointer::<A>::as_pointer(&pair.0),
                AsPointer::<B>::as_pointer(&pair.1),
            )
        };
        let (a0, a1) = this.with(pointers);
        let (b0, b1) = rhs.with(pointers);
        A::less(a0.clone(), b0.clone()) || (!A::less(b0, a0) && B::less(a1, b1))
    }
}

impl<T: LessThanComparableUnsafe> LessThanComparableUnsafe for Vec<T> {
    unsafe fn less(this: *const Self, rhs: *const Self) -> bool {
        unsafe {
            let (m, n) = ((*this).len(), (*rhs).len());
            let (a, b) = ((*this).as_ptr(), (*rhs).as_ptr());
            for i in 0..m.min(n) {
                if T::less(a.add(i), b.add(i)) {
                    return true;
                }
                if T::less(b.add(i), a.add(i)) {
                    return false;
                }
            }
            m < n
        }
    }
}

impl<T: LessThanComparableUnsafe, const N: usize> LessThanComparableUnsafe for [T; N] {
    unsafe fn less(this: *const Self, rhs: *const Self) -> bool {
        let (a, b) = (this as *const T, rhs as *const T);
        for i in 0..N {
            unsafe {
                if T::less(a.add(i), b.add(i)) {
                    return true;
                }
                if T::less(b.add(i), a.add(i)) {
                    return false;
                }
            }
        }
        false
    }
}

impl<A: LessThanComparableUnsafe, B: LessThanComparableUnsafe> LessThanComparableUnsafe for (A, B) {
    unsafe fn less(this: *const Self, rhs: *const Self) -> bool {
        unsafe {
            A::less(&raw const (*this).0, &raw const (*rhs).0)
                || (!A::less(&raw const (*rhs).0, &raw const (*this).0)
                    && B::less(&raw const (*this).1, &raw const (*rhs).1))
        }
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

impl_weakly_equality_comparable_with!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>, <T> Option<T>, <> crate::DataMemberPointer,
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
    <T> *mut T, <T> *const T, <T> Option<T>, <> crate::DataMemberPointer,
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

pub trait PartiallyOrderedWith<U: PartiallyOrderedWith<Self> = Self>: Sized {
    fn less(this: Ptr<Self>, rhs: Ptr<U>) -> bool;
    fn greater(this: Ptr<Self>, rhs: Ptr<U>) -> bool;
    fn less_equal(this: Ptr<Self>, rhs: Ptr<U>) -> bool;
    fn greater_equal(this: Ptr<Self>, rhs: Ptr<U>) -> bool;
}

pub trait PartiallyOrderedWithUnsafe<U: PartiallyOrderedWithUnsafe<Self> = Self>: Sized {
    /// # Safety
    /// `this` and `rhs` must point to live values.
    unsafe fn less(this: *const Self, rhs: *const U) -> bool;
    /// # Safety
    /// `this` and `rhs` must point to live values.
    unsafe fn greater(this: *const Self, rhs: *const U) -> bool;
    /// # Safety
    /// `this` and `rhs` must point to live values.
    unsafe fn less_equal(this: *const Self, rhs: *const U) -> bool;
    /// # Safety
    /// `this` and `rhs` must point to live values.
    unsafe fn greater_equal(this: *const Self, rhs: *const U) -> bool;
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

macro_rules! impl_partially_ordered_with {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::PartiallyOrderedWith for $ty
        where
            $ty: PartialOrd + $crate::ByteRepr,
        {
            fn less(this: $crate::Ptr<Self>, rhs: $crate::Ptr<Self>) -> bool {
                this.with(|a| rhs.with(|b| a < b))
            }
            fn greater(this: $crate::Ptr<Self>, rhs: $crate::Ptr<Self>) -> bool {
                this.with(|a| rhs.with(|b| a > b))
            }
            fn less_equal(this: $crate::Ptr<Self>, rhs: $crate::Ptr<Self>) -> bool {
                this.with(|a| rhs.with(|b| a <= b))
            }
            fn greater_equal(this: $crate::Ptr<Self>, rhs: $crate::Ptr<Self>) -> bool {
                this.with(|a| rhs.with(|b| a >= b))
            }
        }
    )*};
}

macro_rules! impl_partially_ordered_with_unsafe {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::PartiallyOrderedWithUnsafe for $ty
        where
            $ty: PartialOrd,
        {
            unsafe fn less(this: *const Self, rhs: *const Self) -> bool {
                unsafe { *this < *rhs }
            }
            unsafe fn greater(this: *const Self, rhs: *const Self) -> bool {
                unsafe { *this > *rhs }
            }
            unsafe fn less_equal(this: *const Self, rhs: *const Self) -> bool {
                unsafe { *this <= *rhs }
            }
            unsafe fn greater_equal(this: *const Self, rhs: *const Self) -> bool {
                unsafe { *this >= *rhs }
            }
        }
    )*};
}

impl_partially_ordered_with!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> Ptr<T>,
);

impl_partially_ordered_with_unsafe!(
    <> bool, <> i8, <> i16, <> i32, <> i64, <> i128, <> isize,
    <> u8, <> u16, <> u32, <> u64, <> u128, <> usize, <> f32, <> f64,
    <T> *mut T, <T> *const T,
);

pub trait ThreeWayComparable: EqualityComparable + PartiallyOrderedWith<Self> {
    type Category: Into<crate::PartialOrdering>;

    fn three_way(this: Ptr<Self>, rhs: Ptr<Self>) -> Self::Category;
}

pub trait ThreeWayComparableUnsafe:
    EqualityComparableUnsafe + PartiallyOrderedWithUnsafe<Self>
{
    type Category: Into<crate::PartialOrdering>;

    /// # Safety
    /// `this` and `rhs` must point to live values.
    unsafe fn three_way(this: *const Self, rhs: *const Self) -> Self::Category;
}

pub trait ThreeWayComparableWith<
    U: ThreeWayComparable
        + ThreeWayComparableWith<Self>
        + WeaklyEqualityComparableWith<Self>
        + PartiallyOrderedWith<Self>,
>: ThreeWayComparable + WeaklyEqualityComparableWith<U> + PartiallyOrderedWith<U>
{
    type CategoryWith: Into<crate::PartialOrdering>;

    fn three_way_with(this: Ptr<Self>, rhs: Ptr<U>) -> Self::CategoryWith;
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
    /// `this` and `rhs` must point to live values.
    unsafe fn three_way_with(this: *const Self, rhs: *const U) -> Self::CategoryWith;
}

impl<T: ThreeWayComparable> ThreeWayComparableWith<T> for T {
    type CategoryWith = T::Category;

    fn three_way_with(this: Ptr<Self>, rhs: Ptr<Self>) -> Self::CategoryWith {
        T::three_way(this, rhs)
    }
}

impl<T: ThreeWayComparableUnsafe> ThreeWayComparableWithUnsafe<T> for T {
    type CategoryWith = T::Category;

    unsafe fn three_way_with(this: *const Self, rhs: *const Self) -> Self::CategoryWith {
        unsafe { T::three_way(this, rhs) }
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

            fn three_way(this: $crate::Ptr<Self>, rhs: $crate::Ptr<Self>) -> Self::Category {
                this.with(|a| rhs.with(|b| $crate::$category::from($order::$compare(a, b))))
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

            unsafe fn three_way(this: *const Self, rhs: *const Self) -> Self::Category {
                unsafe { $crate::$category::from($order::$compare(&*this, &*rhs)) }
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
    if T::less(lhs.clone(), rhs.clone()) {
        Ordering::Less
    } else if T::less(rhs.clone(), lhs.clone()) {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}
