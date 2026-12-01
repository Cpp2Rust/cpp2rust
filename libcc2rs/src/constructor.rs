// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::fn_ptr::{FnPtr, FnSig};
use crate::initialization::ZeroInitialization;
use crate::rc::Ptr;
use crate::reinterpret::ByteRepr;
use crate::void::AnyPtr;

// The copy and move traits of the refcount model can also be done on values,
// without the objects in place, when they don't depend on the addresses of
// the objects, e.g., they don't run user-written constructors or operators,
// which see `this`. BY_VALUE says so, and then moved_value and copied_value
// give the value that the operation writes. Memberwise derives use them to
// move and copy all fields at once.

pub trait MoveConstructible: Sized {
    fn move_constructor(this: &Ptr<Self>, src: Ptr<Self>);

    const BY_VALUE: bool = false;

    /// The value that move_constructor writes, which leaves `src` moved-from.
    /// Only called when BY_VALUE.
    fn moved_value(_src: &mut Self) -> Self {
        unreachable!()
    }
}

pub trait CopyConstructible: Sized {
    fn copy_constructor(this: &Ptr<Self>, src: Ptr<Self>);

    const BY_VALUE: bool = false;

    /// The value that copy_constructor writes. Only called when BY_VALUE.
    fn copied_value(_src: &Self) -> Self {
        unreachable!()
    }
}

pub trait CopyAssignable: Sized {
    fn copy_assign(this: &Ptr<Self>, src: Ptr<Self>) -> Ptr<Self>;

    const BY_VALUE: bool = false;

    /// The value that copy_assign writes. Only called when BY_VALUE.
    fn copied_value(_src: &Self) -> Self {
        unreachable!()
    }
}

pub trait MoveAssignable: Sized {
    fn move_assign(this: &Ptr<Self>, src: Ptr<Self>) -> Ptr<Self>;

    const BY_VALUE: bool = false;

    /// The value that move_assign writes, which leaves `src` moved-from. Only
    /// called when BY_VALUE.
    fn moved_value(_src: &mut Self) -> Self {
        unreachable!()
    }
}

pub trait Swappable: Sized {
    fn swap(this: &Ptr<Self>, other: Ptr<Self>);
}

pub trait Movable: MoveConstructible + MoveAssignable + Swappable + Destructible {}

impl<T: MoveConstructible + MoveAssignable + Swappable + Destructible> Movable for T {}

pub trait Copyable: CopyConstructible + CopyAssignable + Movable {}

impl<T: CopyConstructible + CopyAssignable + Movable> Copyable for T {}

pub trait MoveConstructibleUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn move_constructor(&mut self, src: *mut Self);
}

pub trait CopyConstructibleUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn copy_constructor(&mut self, src: *const Self);
}

pub trait CopyAssignableUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn copy_assign(&mut self, src: *const Self) -> *mut Self;
}

pub trait MoveAssignableUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn move_assign(&mut self, src: *mut Self) -> *mut Self;
}

pub trait SwappableUnsafe {
    /// # Safety
    /// `other` must point to a live value.
    unsafe fn swap(&mut self, other: *mut Self);
}

pub trait MovableUnsafe:
    MoveConstructibleUnsafe + MoveAssignableUnsafe + SwappableUnsafe + DestructibleUnsafe
{
}

impl<T: MoveConstructibleUnsafe + MoveAssignableUnsafe + SwappableUnsafe + DestructibleUnsafe>
    MovableUnsafe for T
{
}

pub trait CopyableUnsafe: CopyConstructibleUnsafe + CopyAssignableUnsafe + MovableUnsafe {}

impl<T: CopyConstructibleUnsafe + CopyAssignableUnsafe + MovableUnsafe> CopyableUnsafe for T {}

macro_rules! impl_copy_by_clone {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::CopyConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn copy_constructor(this: &$crate::Ptr<Self>, src: $crate::Ptr<Self>) {
                this.write(src.read());
            }

            const BY_VALUE: bool = true;

            fn copied_value(src: &Self) -> Self {
                src.clone()
            }
        }

        impl<$($param),*> $crate::CopyAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn copy_assign(this: &$crate::Ptr<Self>, src: $crate::Ptr<Self>) -> $crate::Ptr<Self> {
                this.write(src.read());
                this.clone()
            }

            const BY_VALUE: bool = true;

            fn copied_value(src: &Self) -> Self {
                src.clone()
            }
        }

        impl<$($param),*> $crate::CopyConstructibleUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn copy_constructor(&mut self, src: *const Self) {
                unsafe { std::ptr::write(self, (*src).clone()) }
            }
        }

        impl<$($param),*> $crate::CopyAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn copy_assign(&mut self, src: *const Self) -> *mut Self {
                unsafe { *self = (*src).clone() };
                self
            }
        }
    )*};
}
pub(crate) use impl_copy_by_clone;

macro_rules! impl_move_by_clone {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::MoveConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn move_constructor(this: &$crate::Ptr<Self>, src: $crate::Ptr<Self>) {
                this.write(src.read());
            }

            const BY_VALUE: bool = true;

            fn moved_value(src: &mut Self) -> Self {
                src.clone()
            }
        }

        impl<$($param),*> $crate::MoveAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn move_assign(this: &$crate::Ptr<Self>, src: $crate::Ptr<Self>) -> $crate::Ptr<Self> {
                this.write(src.read());
                this.clone()
            }

            const BY_VALUE: bool = true;

            fn moved_value(src: &mut Self) -> Self {
                src.clone()
            }
        }

        impl<$($param),*> $crate::MoveConstructibleUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn move_constructor(&mut self, src: *mut Self) {
                unsafe { std::ptr::write(self, (*src).clone()) }
            }
        }

        impl<$($param),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn move_assign(&mut self, src: *mut Self) -> *mut Self {
                unsafe { *self = (*src).clone() };
                self
            }
        }

        impl<$($param),*> $crate::Swappable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn swap(this: &$crate::Ptr<Self>, other: $crate::Ptr<Self>) {
                this.swap_with(&other, $crate::Ptr::read);
            }
        }

        impl<$($param),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(&mut self, other: *mut Self) {
                unsafe { std::ptr::swap(self, other) }
            }
        }
    )*};
}
pub(crate) use impl_move_by_clone;

macro_rules! impl_trivial_copy_move {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {
        $crate::constructor::impl_copy_by_clone!($(<$($param),*> $ty),*);
        $crate::constructor::impl_move_by_clone!($(<$($param),*> $ty),*);
    };
    ($($ty:ty),* $(,)?) => {
        $crate::constructor::impl_trivial_copy_move!($(<> $ty),*);
    };
}
pub(crate) use impl_trivial_copy_move;

// The library types whose move leaves the source empty.
macro_rules! impl_move_by_take {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::MoveConstructible for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn move_constructor(this: &$crate::Ptr<Self>, src: $crate::Ptr<Self>) {
                let value = src.with_mut(std::mem::take);
                this.with_mut(|dst| *dst = value);
            }

            const BY_VALUE: bool = true;

            fn moved_value(src: &mut Self) -> Self {
                std::mem::take(src)
            }
        }

        impl<$($param),*> $crate::MoveAssignable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn move_assign(this: &$crate::Ptr<Self>, src: $crate::Ptr<Self>) -> $crate::Ptr<Self> {
                let value = src.with_mut(std::mem::take);
                this.with_mut(|dst| *dst = value);
                this.clone()
            }

            const BY_VALUE: bool = true;

            fn moved_value(src: &mut Self) -> Self {
                std::mem::take(src)
            }
        }

        impl<$($param),*> $crate::MoveConstructibleUnsafe for $ty
        where
            $ty: Default,
        {
            unsafe fn move_constructor(&mut self, src: *mut Self) {
                unsafe { std::ptr::write(self, std::mem::take(&mut *src)) }
            }
        }

        impl<$($param),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Default,
        {
            unsafe fn move_assign(&mut self, src: *mut Self) -> *mut Self {
                unsafe { *self = std::mem::take(&mut *src) };
                self
            }
        }

        impl<$($param),*> $crate::Swappable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn swap(this: &$crate::Ptr<Self>, other: $crate::Ptr<Self>) {
                this.swap_with(&other, |p| p.with_mut(std::mem::take));
            }
        }

        impl<$($param),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(&mut self, other: *mut Self) {
                unsafe { std::ptr::swap(self, other) }
            }
        }
    )*};
}
pub(crate) use impl_move_by_take;

impl_trivial_copy_move!(
    (),
    bool,
    i8,
    u8,
    i16,
    u16,
    i32,
    u32,
    i64,
    u64,
    i128,
    u128,
    isize,
    usize,
    f32,
    f64,
    std::cmp::Ordering,
    AnyPtr,
    crate::VaArg,
    std::rc::Rc<dyn std::any::Any>,
);

impl_trivial_copy_move!(
    <T> Ptr<T>,
    <T> *mut T,
    <T> *const T,
    <A, B> (A, B),
);

impl<T: FnSig> MoveConstructible for FnPtr<T> {
    fn move_constructor(this: &Ptr<Self>, src: Ptr<Self>) {
        let value = src.with(FnPtr::move_from);
        this.with_mut(|dst| *dst = value);
    }

    const BY_VALUE: bool = true;

    fn moved_value(src: &mut Self) -> Self {
        src.move_from()
    }
}

impl<T: FnSig> CopyConstructible for FnPtr<T> {
    fn copy_constructor(this: &Ptr<Self>, src: Ptr<Self>) {
        let value = src.with(FnPtr::copy_from);
        this.with_mut(|dst| *dst = value);
    }

    const BY_VALUE: bool = true;

    fn copied_value(src: &Self) -> Self {
        src.copy_from()
    }
}

impl<T: FnSig> MoveAssignable for FnPtr<T> {
    fn move_assign(this: &Ptr<Self>, src: Ptr<Self>) -> Ptr<Self> {
        <Self as MoveConstructible>::move_constructor(this, src);
        this.clone()
    }

    const BY_VALUE: bool = true;

    fn moved_value(src: &mut Self) -> Self {
        src.move_from()
    }
}

impl<T: FnSig> CopyAssignable for FnPtr<T> {
    fn copy_assign(this: &Ptr<Self>, src: Ptr<Self>) -> Ptr<Self> {
        <Self as CopyConstructible>::copy_constructor(this, src);
        this.clone()
    }

    const BY_VALUE: bool = true;

    fn copied_value(src: &Self) -> Self {
        src.copy_from()
    }
}

impl<T: FnSig> Swappable for FnPtr<T> {
    fn swap(this: &Ptr<Self>, other: Ptr<Self>) {
        this.swap_with(&other, |p| p.with(FnPtr::move_from));
    }
}

impl<T: FnSig> SwappableUnsafe for FnPtr<T> {
    unsafe fn swap(&mut self, other: *mut Self) {
        unsafe { std::ptr::swap(self, other) }
    }
}

impl<T: FnSig> MoveConstructibleUnsafe for FnPtr<T> {
    unsafe fn move_constructor(&mut self, src: *mut Self) {
        unsafe { std::ptr::write(self, (*src).move_from()) }
    }
}

impl<T: FnSig> CopyConstructibleUnsafe for FnPtr<T> {
    unsafe fn copy_constructor(&mut self, src: *const Self) {
        unsafe { std::ptr::write(self, (*src).copy_from()) }
    }
}

impl<T: FnSig> MoveAssignableUnsafe for FnPtr<T> {
    unsafe fn move_assign(&mut self, src: *mut Self) -> *mut Self {
        unsafe { *self = (*src).move_from() };
        self
    }
}

impl<T: FnSig> CopyAssignableUnsafe for FnPtr<T> {
    unsafe fn copy_assign(&mut self, src: *const Self) -> *mut Self {
        unsafe { *self = (*src).copy_from() };
        self
    }
}

fn construct_elems<T: ZeroInitialization + ByteRepr>(
    this: &Ptr<Box<[T]>>,
    src: &Ptr<Box<[T]>>,
    construct: fn(&Ptr<T>, Ptr<T>),
) {
    let len = src.with(|elems| elems.len());
    this.with_mut(|elems| *elems = (0..len).map(|_| T::zero_init()).collect());
    let (dst, src) = (this.decay(), src.decay());
    for i in 0..len {
        construct(&dst.offset(i), src.offset(i));
    }
}

fn assign_elems<T: ByteRepr>(
    this: &Ptr<Box<[T]>>,
    src: &Ptr<Box<[T]>>,
    assign: fn(&Ptr<T>, Ptr<T>) -> Ptr<T>,
) -> Ptr<Box<[T]>> {
    let len = src.with(|elems| elems.len());
    let (dst, src) = (this.decay(), src.decay());
    for i in 0..len {
        assign(&dst.offset(i), src.offset(i));
    }
    this.clone()
}

impl<T: MoveConstructible + ZeroInitialization + ByteRepr> MoveConstructible for Box<[T]> {
    fn move_constructor(this: &Ptr<Self>, src: Ptr<Self>) {
        construct_elems(this, &src, T::move_constructor);
    }

    const BY_VALUE: bool = T::BY_VALUE;

    fn moved_value(src: &mut Self) -> Self {
        src.iter_mut().map(T::moved_value).collect()
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> CopyConstructible for Box<[T]> {
    fn copy_constructor(this: &Ptr<Self>, src: Ptr<Self>) {
        construct_elems(this, &src, T::copy_constructor);
    }

    const BY_VALUE: bool = T::BY_VALUE;

    fn copied_value(src: &Self) -> Self {
        src.iter().map(T::copied_value).collect()
    }
}

impl<T: MoveAssignable + ByteRepr> MoveAssignable for Box<[T]> {
    fn move_assign(this: &Ptr<Self>, src: Ptr<Self>) -> Ptr<Self> {
        assign_elems(this, &src, T::move_assign)
    }

    const BY_VALUE: bool = T::BY_VALUE;

    fn moved_value(src: &mut Self) -> Self {
        src.iter_mut().map(T::moved_value).collect()
    }
}

impl<T: CopyAssignable + ByteRepr> CopyAssignable for Box<[T]> {
    fn copy_assign(this: &Ptr<Self>, src: Ptr<Self>) -> Ptr<Self> {
        assign_elems(this, &src, T::copy_assign)
    }

    const BY_VALUE: bool = T::BY_VALUE;

    fn copied_value(src: &Self) -> Self {
        src.iter().map(T::copied_value).collect()
    }
}

impl<T: Swappable + ByteRepr> Swappable for Box<[T]> {
    fn swap(this: &Ptr<Self>, other: Ptr<Self>) {
        let len = other.with(|elems| elems.len());
        let (dst, src) = (this.decay(), other.decay());
        for i in 0..len {
            T::swap(&dst.offset(i), src.offset(i));
        }
    }
}

impl<T: SwappableUnsafe, const N: usize> SwappableUnsafe for [T; N] {
    unsafe fn swap(&mut self, other: *mut Self) {
        let other = other as *mut T;
        for (i, elem) in self.iter_mut().enumerate() {
            unsafe { SwappableUnsafe::swap(elem, other.add(i)) }
        }
    }
}

impl<T: MoveConstructibleUnsafe, const N: usize> MoveConstructibleUnsafe for [T; N] {
    unsafe fn move_constructor(&mut self, src: *mut Self) {
        let src = src as *mut T;
        for (i, elem) in self.iter_mut().enumerate() {
            unsafe { elem.move_constructor(src.add(i)) }
        }
    }
}

impl<T: CopyConstructibleUnsafe, const N: usize> CopyConstructibleUnsafe for [T; N] {
    unsafe fn copy_constructor(&mut self, src: *const Self) {
        let src = src as *const T;
        for (i, elem) in self.iter_mut().enumerate() {
            unsafe { elem.copy_constructor(src.add(i)) }
        }
    }
}

impl<T: MoveAssignableUnsafe, const N: usize> MoveAssignableUnsafe for [T; N] {
    unsafe fn move_assign(&mut self, src: *mut Self) -> *mut Self {
        let src = src as *mut T;
        for (i, elem) in self.iter_mut().enumerate() {
            unsafe { elem.move_assign(src.add(i)) };
        }
        self
    }
}

impl<T: CopyAssignableUnsafe, const N: usize> CopyAssignableUnsafe for [T; N] {
    unsafe fn copy_assign(&mut self, src: *const Self) -> *mut Self {
        let src = src as *const T;
        for (i, elem) in self.iter_mut().enumerate() {
            unsafe { elem.copy_assign(src.add(i)) };
        }
        self
    }
}
