// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::capture::{
    Destructible, DestructibleUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe,
};
use crate::fn_ptr::{FnPtr, FnSig};
use crate::initialization::ZeroInitialization;
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::{Const, LvalueRef, RvalueRef};
use crate::reinterpret::ByteRepr;
use crate::void::AnyPtr;

pub trait DefaultConstructible: Sized {
    fn default_constructor(this: Ptr<Self>);

    // TODO: remove default_constructed.
    fn default_constructed() -> Self
    where
        Self: ZeroInitialization,
    {
        let dst: Value<Self> = std::rc::Rc::new(std::cell::RefCell::new(Self::zero_init()));
        Self::default_constructor(AsPointer::<Self>::as_pointer(&dst));
        std::rc::Rc::try_unwrap(dst).ok().unwrap().into_inner()
    }
}

pub trait MoveConstructible: ByteRepr + Sized {
    fn move_constructor(this: Ptr<Self>, src: RvalueRef<Self>);

    // Pushes to the vector that v points to an element that the move
    // constructor constructs in place from src. A type that moves by Clone, or
    // by take, pushes the moved value.
    fn push_moved(v: &Ptr<Vec<Self>>, src: Ptr<Self>)
    where
        Self: ZeroInitialization + ByteRepr,
    {
        let i = v.with_mut(|elems| {
            elems.push(Self::zero_init());
            elems.len() - 1
        });
        Self::move_constructor(v.decay().offset(i), RvalueRef::bind(src));
    }
}

pub trait TriviallyMoveConstructible: MoveConstructible {
    fn trivial_move(src: &mut Self) -> Self;
}

pub trait CopyConstructible: MoveConstructible {
    fn copy_constructor(this: Ptr<Self>, src: LvalueRef<Const<Self>>);

    // A copy of the value that src points to, made by the copy constructor,
    // which a type with Clone clones.
    fn copied(src: Ptr<Self>) -> Self
    where
        Self: ZeroInitialization,
    {
        crate::swap::copy_constructed_in_storage(src)
    }

    // Pushes to the vector that v points to an element that the copy
    // constructor constructs in place from src. A type with Clone pushes a
    // clone.
    fn push_copied(v: &Ptr<Vec<Self>>, src: Ptr<Self>)
    where
        Self: ZeroInitialization + ByteRepr,
    {
        let i = v.with_mut(|elems| {
            elems.push(Self::zero_init());
            elems.len() - 1
        });
        Self::copy_constructor(v.decay().offset(i), LvalueRef::bind(src));
    }

    // A copy of the elements of the vector that src points to, made by the
    // copy constructor, which a type with Clone clones.
    fn copied_elems(src: &Ptr<Vec<Self>>) -> Vec<Self>
    where
        Self: ZeroInitialization + ByteRepr,
    {
        let len = src.with(|elems| elems.len());
        let elems = src.decay();
        (0..len).map(|i| Self::copied(elems.offset(i))).collect()
    }
}

pub trait TriviallyCopyConstructible: CopyConstructible {
    fn trivial_copy(src: &Self) -> Self;
}

pub trait CopyAssignable: MoveAssignable {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self>;
}

pub trait TriviallyCopyAssignable: CopyAssignable {}

pub trait MoveAssignable: ByteRepr + Sized {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self>;
}

pub trait TriviallyMoveAssignable: MoveAssignable {}

pub trait Swappable: Sized {
    fn swap(this: Ptr<Self>, other: Ptr<Self>);
}

pub trait TriviallyDefaultConstructible: DefaultConstructible {}

pub trait DefaultInitializable: DefaultConstructible + Destructible {}

impl<T: DefaultConstructible + Destructible> DefaultInitializable for T {}

pub trait Movable: MoveConstructible + MoveAssignable + Swappable + Destructible {}

impl<T: MoveConstructible + MoveAssignable + Swappable + Destructible> Movable for T {}

pub trait Copyable: CopyConstructible + CopyAssignable + Movable {}

impl<T: CopyConstructible + CopyAssignable + Movable> Copyable for T {}

pub trait TriviallyCopyable:
    TriviallyCopyConstructible
    + TriviallyMoveConstructible
    + TriviallyCopyAssignable
    + TriviallyMoveAssignable
    + TriviallyDestructible
{
}

impl<
    T: TriviallyCopyConstructible
        + TriviallyMoveConstructible
        + TriviallyCopyAssignable
        + TriviallyMoveAssignable
        + TriviallyDestructible,
> TriviallyCopyable for T
{
}

pub trait DefaultConstructibleUnsafe {
    /// # Safety
    /// `self` must be valid for writes.
    unsafe fn default_constructor(this: *mut Self);

    // TODO: remove default_constructed.
    fn default_constructed() -> Self
    where
        Self: Sized,
    {
        let mut dst = std::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            Self::default_constructor(dst.as_mut_ptr());
            dst.assume_init()
        }
    }
}

pub trait MoveConstructibleUnsafe: Sized {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn move_constructor(this: *mut Self, src: crate::RvalueRefUnsafe<Self>);
}

pub trait CopyConstructibleUnsafe: MoveConstructibleUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn copy_constructor(this: *mut Self, src: crate::LvalueRefUnsafe<crate::Const<Self>>);
}

pub trait TriviallyMoveConstructibleUnsafe: MoveConstructibleUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn trivial_move(src: *mut Self) -> Self;
}

pub trait TriviallyCopyConstructibleUnsafe: CopyConstructibleUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn trivial_copy(src: *const Self) -> Self;
}

pub trait CopyAssignableUnsafe: MoveAssignableUnsafe {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn copy_assign(
        this: *mut Self,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> *mut Self;
}

pub trait TriviallyCopyAssignableUnsafe: CopyAssignableUnsafe {}

pub trait MoveAssignableUnsafe: Sized {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn move_assign(this: *mut Self, src: crate::RvalueRefUnsafe<Self>) -> *mut Self;
}

pub trait TriviallyMoveAssignableUnsafe: MoveAssignableUnsafe {}

pub trait SwappableUnsafe {
    /// # Safety
    /// `other` must point to a live value.
    unsafe fn swap(this: *mut Self, other: *mut Self);
}

pub trait TriviallyDefaultConstructibleUnsafe: DefaultConstructibleUnsafe {}

pub trait DefaultInitializableUnsafe: DefaultConstructibleUnsafe + DestructibleUnsafe {}

impl<T: DefaultConstructibleUnsafe + DestructibleUnsafe> DefaultInitializableUnsafe for T {}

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

pub trait TriviallyCopyableUnsafe:
    TriviallyCopyConstructibleUnsafe
    + TriviallyMoveConstructibleUnsafe
    + TriviallyCopyAssignableUnsafe
    + TriviallyMoveAssignableUnsafe
    + TriviallyDestructibleUnsafe
{
}

impl<
    T: TriviallyCopyConstructibleUnsafe
        + TriviallyMoveConstructibleUnsafe
        + TriviallyCopyAssignableUnsafe
        + TriviallyMoveAssignableUnsafe
        + TriviallyDestructibleUnsafe,
> TriviallyCopyableUnsafe for T
{
}

macro_rules! impl_copy_by_clone {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::CopyConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn copy_constructor(this: $crate::Ptr<Self>, src: $crate::LvalueRef<$crate::Const<Self>>) {
                this.write(src.as_pointer().with(Self::clone));
            }

            fn copied(src: $crate::Ptr<Self>) -> Self {
                src.with(Self::clone)
            }

            fn copied_elems(src: &$crate::Ptr<Vec<Self>>) -> Vec<Self> {
                src.with(|elems| elems.clone())
            }

            fn push_copied(v: &$crate::Ptr<Vec<Self>>, src: $crate::Ptr<Self>) {
                let value = src.with(Self::clone);
                v.with_mut(|elems| elems.push(value));
            }
        }

        impl<$($param),*> $crate::CopyAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn copy_assign(this: $crate::Ptr<Self>, src: $crate::LvalueRef<$crate::Const<Self>>) -> $crate::Ptr<Self> {
                this.write(src.as_pointer().with(Self::clone));
                this.clone()
            }
        }

        impl<$($param),*> $crate::CopyConstructibleUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn copy_constructor(this: *mut Self, src: $crate::LvalueRefUnsafe<$crate::Const<Self>>) {
 let src = src.as_const_ptr();
                unsafe { std::ptr::write(this, (*src).clone()) }
            }
        }

        impl<$($param),*> $crate::CopyAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn copy_assign(this: *mut Self, src: $crate::LvalueRefUnsafe<$crate::Const<Self>>) -> *mut Self {
 let src = src.as_const_ptr();
                unsafe { *this = (*src).clone() };
                this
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
            fn move_constructor(this: $crate::Ptr<Self>, src: $crate::RvalueRef<Self>) {
                this.write(src.as_pointer().with(Self::clone));
            }

            fn push_moved(v: &$crate::Ptr<Vec<Self>>, src: $crate::Ptr<Self>) {
                let value = src.with(Self::clone);
                v.with_mut(|elems| elems.push(value));
            }
        }

        impl<$($param),*> $crate::MoveAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn move_assign(this: $crate::Ptr<Self>, src: $crate::RvalueRef<Self>) -> $crate::Ptr<Self> {
                this.write(src.as_pointer().with(Self::clone));
                this.clone()
            }
        }

        impl<$($param),*> $crate::MoveConstructibleUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn move_constructor(this: *mut Self, src: $crate::RvalueRefUnsafe<Self>) {
 let src = src.as_ptr();
                unsafe { std::ptr::write(this, (*src).clone()) }
            }
        }

        impl<$($param),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn move_assign(this: *mut Self, src: $crate::RvalueRefUnsafe<Self>) -> *mut Self {
 let src = src.as_ptr();
                unsafe { *this = (*src).clone() };
                this
            }
        }

        impl<$($param),*> $crate::Swappable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn swap(this: $crate::Ptr<Self>, other: $crate::Ptr<Self>) {
                this.swap_with(&other, |p| p.with(Self::clone));
            }
        }

        impl<$($param),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(this: *mut Self, other: *mut Self) {
                unsafe { std::ptr::swap(this, other) }
            }
        }
    )*};
}
pub(crate) use impl_move_by_clone;

macro_rules! impl_trivially_copyable_by_clone {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> $crate::constructor::TriviallyCopyConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn trivial_copy(src: &Self) -> Self {
                src.clone()
            }
        }

        impl<$($param),*> $crate::constructor::TriviallyMoveConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn trivial_move(src: &mut Self) -> Self {
                src.clone()
            }
        }

        impl<$($param),*> $crate::constructor::TriviallyCopyConstructibleUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn trivial_copy(src: *const Self) -> Self {
                unsafe { (*src).clone() }
            }
        }

        impl<$($param),*> $crate::constructor::TriviallyMoveConstructibleUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn trivial_move(src: *mut Self) -> Self {
                unsafe { (*src).clone() }
            }
        }

        impl<$($param),*> $crate::constructor::TriviallyCopyAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
        }

        impl<$($param),*> $crate::constructor::TriviallyMoveAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
        }

        impl<$($param),*> $crate::constructor::TriviallyCopyAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
        }

        impl<$($param),*> $crate::constructor::TriviallyMoveAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
        }

        impl<$($param),*> $crate::Destructible for $ty {
            fn destroy(_this: $crate::Ptr<Self>) {}
        }

        impl<$($param),*> $crate::DestructibleUnsafe for $ty {
            unsafe fn destroy(_this: *mut Self) {}
        }

        impl<$($param),*> $crate::capture::TriviallyDestructible for $ty {}

        impl<$($param),*> $crate::capture::TriviallyDestructibleUnsafe for $ty {}
    )*};
}
pub(crate) use impl_trivially_copyable_by_clone;

macro_rules! impl_trivial_copy_move {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {
        $crate::constructor::impl_copy_by_clone!($(<$($param),*> $ty),*);
        $crate::constructor::impl_move_by_clone!($(<$($param),*> $ty),*);
        $crate::constructor::impl_trivially_copyable_by_clone!($(<$($param),*> $ty),*);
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
            fn move_constructor(this: $crate::Ptr<Self>, src: $crate::RvalueRef<Self>) {
                let value = src.as_pointer().with_mut(std::mem::take);
                this.with_mut(|dst| *dst = value);
            }

            fn push_moved(v: &$crate::Ptr<Vec<Self>>, src: $crate::Ptr<Self>) {
                let value = src.with_mut(std::mem::take);
                v.with_mut(|elems| elems.push(value));
            }
        }

        impl<$($param),*> $crate::MoveAssignable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn move_assign(this: $crate::Ptr<Self>, src: $crate::RvalueRef<Self>) -> $crate::Ptr<Self> {
                let value = src.as_pointer().with_mut(std::mem::take);
                this.with_mut(|dst| *dst = value);
                this.clone()
            }
        }

        impl<$($param),*> $crate::MoveConstructibleUnsafe for $ty
        where
            $ty: Default,
        {
            unsafe fn move_constructor(this: *mut Self, src: $crate::RvalueRefUnsafe<Self>) {
 let src = src.as_ptr();
                unsafe { std::ptr::write(this, std::mem::take(&mut *src)) }
            }
        }

        impl<$($param),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Default,
        {
            unsafe fn move_assign(this: *mut Self, src: $crate::RvalueRefUnsafe<Self>) -> *mut Self {
 let src = src.as_ptr();
                unsafe { *this = std::mem::take(&mut *src) };
                this
            }
        }

        impl<$($param),*> $crate::Swappable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn swap(this: $crate::Ptr<Self>, other: $crate::Ptr<Self>) {
                this.swap_with(&other, |p| p.with_mut(std::mem::take));
            }
        }

        impl<$($param),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(this: *mut Self, other: *mut Self) {
                unsafe { std::ptr::swap(this, other) }
            }
        }
    )*};
}
pub(crate) use impl_move_by_take;

macro_rules! impl_default_by_zeroed {
    ($($ty:ty),* $(,)?) => {$(
        impl $crate::DefaultConstructibleUnsafe for $ty {
            unsafe fn default_constructor(this: *mut Self) {
                unsafe { std::ptr::write(this, std::mem::zeroed()) }
            }
        }

        impl $crate::TriviallyDefaultConstructibleUnsafe for $ty {}
    )*};
}
pub(crate) use impl_default_by_zeroed;

macro_rules! impl_trivially_default_constructible {
    ($(<$($param:ident),*> $ty:ty),* $(,)?) => {$(
        impl<$($param),*> DefaultConstructible for $ty
        where
            $ty: Default + ByteRepr,
        {
            fn default_constructor(this: Ptr<Self>) {
                this.write(Self::default());
            }
        }

        impl<$($param),*> TriviallyDefaultConstructible for $ty where $ty: Default + ByteRepr {}

        impl<$($param),*> DefaultConstructibleUnsafe for $ty
        where
            $ty: Default,
        {
            unsafe fn default_constructor(this: *mut Self) {
                unsafe { std::ptr::write(this, Self::default()) }
            }
        }

        impl<$($param),*> TriviallyDefaultConstructibleUnsafe for $ty where $ty: Default {}
    )*};
}

impl_trivially_default_constructible!(
    <> (),
    <> bool,
    <> i8,
    <> u8,
    <> i16,
    <> u16,
    <> i32,
    <> u32,
    <> i64,
    <> u64,
    <> i128,
    <> u128,
    <> isize,
    <> usize,
    <> f32,
    <> f64,
    <> AnyPtr,
    <T> Ptr<T>,
);

impl<T: FnSig> TriviallyDefaultConstructible for FnPtr<T> {}

impl<T: FnSig> TriviallyDefaultConstructibleUnsafe for FnPtr<T> {}

impl<T: TriviallyDefaultConstructible + ByteRepr> TriviallyDefaultConstructible for Box<[T]> {}

impl<T: TriviallyDefaultConstructibleUnsafe, const N: usize> TriviallyDefaultConstructibleUnsafe
    for [T; N]
{
}

impl<T> TriviallyDefaultConstructibleUnsafe for *mut T {}

impl<T> TriviallyDefaultConstructibleUnsafe for *const T {}

impl<T: FnSig> DefaultConstructible for FnPtr<T> {
    fn default_constructor(this: Ptr<Self>) {
        this.with_mut(|dst| *dst = <Self as ZeroInitialization>::zero_init());
    }
}

impl<T: FnSig> DefaultConstructibleUnsafe for FnPtr<T> {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe { std::ptr::write(this, <Self as ZeroInitialization>::zero_init()) }
    }
}

impl<T: DefaultConstructible + ByteRepr> DefaultConstructible for Box<[T]> {
    fn default_constructor(this: Ptr<Self>) {
        let len = this.with(|elems| elems.len());
        let dst = this.decay();
        for i in 0..len {
            T::default_constructor(dst.offset(i));
        }
    }
}

impl<T: DefaultConstructibleUnsafe, const N: usize> DefaultConstructibleUnsafe for [T; N] {
    unsafe fn default_constructor(this: *mut Self) {
        let this = this as *mut T;
        for i in 0..N {
            unsafe { T::default_constructor(this.add(i)) }
        }
    }
}

impl<T> DefaultConstructibleUnsafe for *mut T {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe { std::ptr::write(this, std::ptr::null_mut()) }
    }
}

impl<T> DefaultConstructibleUnsafe for *const T {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe { std::ptr::write(this, std::ptr::null()) }
    }
}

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

impl_trivial_copy_move!(<T> Ptr<T>, <T> *mut T, <T> *const T);

// TODO: copy and move a pair memberwise, with the copy and move members of
// A and B, and then remove Clone from LvalueRef and RvalueRef.
impl_copy_by_clone!(<A, B> (A, B));
impl_move_by_clone!(<A, B> (A, B));

impl<A: TriviallyCopyConstructible, B: TriviallyCopyConstructible> TriviallyCopyConstructible
    for (A, B)
where
    Self: Clone + ByteRepr,
{
    fn trivial_copy(src: &Self) -> Self {
        (A::trivial_copy(&src.0), B::trivial_copy(&src.1))
    }
}

impl<A: TriviallyMoveConstructible, B: TriviallyMoveConstructible> TriviallyMoveConstructible
    for (A, B)
where
    Self: Clone + ByteRepr,
{
    fn trivial_move(src: &mut Self) -> Self {
        (A::trivial_move(&mut src.0), B::trivial_move(&mut src.1))
    }
}

impl<A: TriviallyCopyConstructibleUnsafe, B: TriviallyCopyConstructibleUnsafe>
    TriviallyCopyConstructibleUnsafe for (A, B)
where
    Self: Clone,
{
    unsafe fn trivial_copy(src: *const Self) -> Self {
        unsafe {
            (
                A::trivial_copy(&raw const (*src).0),
                B::trivial_copy(&raw const (*src).1),
            )
        }
    }
}

impl<A: TriviallyMoveConstructibleUnsafe, B: TriviallyMoveConstructibleUnsafe>
    TriviallyMoveConstructibleUnsafe for (A, B)
where
    Self: Clone,
{
    unsafe fn trivial_move(src: *mut Self) -> Self {
        unsafe {
            (
                A::trivial_move(&raw mut (*src).0),
                B::trivial_move(&raw mut (*src).1),
            )
        }
    }
}

impl<A: TriviallyCopyAssignable, B: TriviallyCopyAssignable> TriviallyCopyAssignable for (A, B) where
    Self: Clone + ByteRepr
{
}

impl<A: TriviallyMoveAssignable, B: TriviallyMoveAssignable> TriviallyMoveAssignable for (A, B) where
    Self: Clone + ByteRepr
{
}

impl<A: TriviallyCopyAssignableUnsafe, B: TriviallyCopyAssignableUnsafe>
    TriviallyCopyAssignableUnsafe for (A, B)
where
    Self: Clone,
{
}

impl<A: TriviallyMoveAssignableUnsafe, B: TriviallyMoveAssignableUnsafe>
    TriviallyMoveAssignableUnsafe for (A, B)
where
    Self: Clone,
{
}

impl<A: TriviallyDestructible, B: TriviallyDestructible> Destructible for (A, B) {
    fn destroy(_this: Ptr<Self>) {}
}

impl<A: TriviallyDestructible, B: TriviallyDestructible> TriviallyDestructible for (A, B) {}

impl<A: TriviallyDestructibleUnsafe, B: TriviallyDestructibleUnsafe> DestructibleUnsafe for (A, B) {
    unsafe fn destroy(_this: *mut Self) {}
}

impl<A: TriviallyDestructibleUnsafe, B: TriviallyDestructibleUnsafe> TriviallyDestructibleUnsafe
    for (A, B)
{
}

impl<T: FnSig> MoveConstructible for FnPtr<T> {
    fn move_constructor(this: Ptr<Self>, src: RvalueRef<Self>) {
        let value = src.as_pointer().with(FnPtr::move_from);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T: FnSig> TriviallyMoveConstructible for FnPtr<T> {
    fn trivial_move(src: &mut Self) -> Self {
        src.move_from()
    }
}

impl<T: FnSig> CopyConstructible for FnPtr<T> {
    fn copy_constructor(this: Ptr<Self>, src: LvalueRef<Const<Self>>) {
        let value = src.as_pointer().with(FnPtr::copy_from);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T: FnSig> TriviallyCopyConstructible for FnPtr<T> {
    fn trivial_copy(src: &Self) -> Self {
        src.copy_from()
    }
}

impl<T: FnSig> MoveAssignable for FnPtr<T> {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        <Self as MoveConstructible>::move_constructor(this.clone(), src);
        this
    }
}

impl<T: FnSig> TriviallyMoveAssignable for FnPtr<T> {}

impl<T: FnSig> CopyAssignable for FnPtr<T> {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        <Self as CopyConstructible>::copy_constructor(this.clone(), src);
        this
    }
}

impl<T: FnSig> TriviallyCopyAssignable for FnPtr<T> {}

impl<T: FnSig> Swappable for FnPtr<T> {
    fn swap(this: Ptr<Self>, other: Ptr<Self>) {
        this.swap_with(&other, |p| p.with(FnPtr::move_from));
    }
}

impl<T: FnSig> SwappableUnsafe for FnPtr<T> {
    unsafe fn swap(this: *mut Self, other: *mut Self) {
        unsafe { std::ptr::swap(this, other) }
    }
}

impl<T: FnSig> MoveConstructibleUnsafe for FnPtr<T> {
    unsafe fn move_constructor(this: *mut Self, src: crate::RvalueRefUnsafe<Self>) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).move_from()) }
    }
}

impl<T: FnSig> CopyConstructibleUnsafe for FnPtr<T> {
    unsafe fn copy_constructor(this: *mut Self, src: crate::LvalueRefUnsafe<crate::Const<Self>>) {
        let src = src.as_const_ptr();
        unsafe { std::ptr::write(this, (*src).copy_from()) }
    }
}

impl<T: FnSig> TriviallyMoveConstructibleUnsafe for FnPtr<T> {
    unsafe fn trivial_move(src: *mut Self) -> Self {
        unsafe { (*src).move_from() }
    }
}

impl<T: FnSig> TriviallyCopyConstructibleUnsafe for FnPtr<T> {
    unsafe fn trivial_copy(src: *const Self) -> Self {
        unsafe { (*src).copy_from() }
    }
}

impl<T: FnSig> MoveAssignableUnsafe for FnPtr<T> {
    unsafe fn move_assign(this: *mut Self, src: crate::RvalueRefUnsafe<Self>) -> *mut Self {
        let src = src.as_ptr();
        unsafe { *this = (*src).move_from() };
        this
    }
}

impl<T: FnSig> CopyAssignableUnsafe for FnPtr<T> {
    unsafe fn copy_assign(
        this: *mut Self,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> *mut Self {
        let src = src.as_const_ptr();
        unsafe { *this = (*src).copy_from() };
        this
    }
}

impl<T: FnSig> TriviallyMoveAssignableUnsafe for FnPtr<T> {}

impl<T: FnSig> TriviallyCopyAssignableUnsafe for FnPtr<T> {}

fn construct_elems<T: ZeroInitialization + ByteRepr>(
    this: &Ptr<Box<[T]>>,
    src: &Ptr<Box<[T]>>,
    construct: fn(Ptr<T>, Ptr<T>),
) {
    let len = src.with(|elems| elems.len());
    this.with_mut(|elems| *elems = (0..len).map(|_| T::zero_init()).collect());
    let (dst, src) = (this.decay(), src.decay());
    for i in 0..len {
        construct(dst.offset(i), src.offset(i));
    }
}

fn assign_elems<T: ByteRepr>(
    this: &Ptr<Box<[T]>>,
    src: &Ptr<Box<[T]>>,
    assign: fn(Ptr<T>, Ptr<T>) -> Ptr<T>,
) -> Ptr<Box<[T]>> {
    let len = src.with(|elems| elems.len());
    let (dst, src) = (this.decay(), src.decay());
    for i in 0..len {
        assign(dst.offset(i), src.offset(i));
    }
    this.clone()
}

impl<T: MoveConstructible + ZeroInitialization + ByteRepr> MoveConstructible for Box<[T]> {
    fn move_constructor(this: Ptr<Self>, src: RvalueRef<Self>) {
        construct_elems(&this, &src.as_pointer(), |dst, src| {
            T::move_constructor(dst, RvalueRef::bind(src))
        });
    }
}

impl<T: TriviallyMoveConstructible + ZeroInitialization + ByteRepr> TriviallyMoveConstructible
    for Box<[T]>
{
    fn trivial_move(src: &mut Self) -> Self {
        src.iter_mut().map(T::trivial_move).collect()
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> CopyConstructible for Box<[T]> {
    fn copy_constructor(this: Ptr<Self>, src: LvalueRef<Const<Self>>) {
        construct_elems(&this, &src.as_pointer(), |dst, src| {
            T::copy_constructor(dst, LvalueRef::bind(src))
        });
    }
}

impl<T: TriviallyCopyConstructible + ZeroInitialization + ByteRepr> TriviallyCopyConstructible
    for Box<[T]>
{
    fn trivial_copy(src: &Self) -> Self {
        src.iter().map(T::trivial_copy).collect()
    }
}

impl<T: MoveAssignable + ByteRepr> MoveAssignable for Box<[T]> {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        assign_elems(&this, &src.as_pointer(), |dst, src| {
            T::move_assign(dst, RvalueRef::bind(src))
        })
    }
}

impl<T: TriviallyMoveAssignable + ByteRepr> TriviallyMoveAssignable for Box<[T]> {}

impl<T: CopyAssignable + ByteRepr> CopyAssignable for Box<[T]> {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        assign_elems(&this, &src.as_pointer(), |dst, src| {
            T::copy_assign(dst, LvalueRef::bind(src))
        })
    }
}

impl<T: TriviallyCopyAssignable + ByteRepr> TriviallyCopyAssignable for Box<[T]> {}

impl<T: Swappable + ByteRepr> Swappable for Box<[T]> {
    fn swap(this: Ptr<Self>, other: Ptr<Self>) {
        let len = other.with(|elems| elems.len());
        let (dst, src) = (this.decay(), other.decay());
        for i in 0..len {
            T::swap(dst.offset(i), src.offset(i));
        }
    }
}

impl<T: SwappableUnsafe, const N: usize> SwappableUnsafe for [T; N] {
    unsafe fn swap(this: *mut Self, other: *mut Self) {
        let other = other as *mut T;
        let this = this as *mut T;
        for i in 0..N {
            unsafe { SwappableUnsafe::swap(this.add(i), other.add(i)) }
        }
    }
}

impl<T: MoveConstructibleUnsafe, const N: usize> MoveConstructibleUnsafe for [T; N] {
    unsafe fn move_constructor(this: *mut Self, src: crate::RvalueRefUnsafe<Self>) {
        let src = src.as_ptr();
        let src = src as *mut T;
        let this = this as *mut T;
        for i in 0..N {
            unsafe { T::move_constructor(this.add(i), crate::RvalueRefUnsafe::bind(src.add(i))) }
        }
    }
}

impl<T: CopyConstructibleUnsafe, const N: usize> CopyConstructibleUnsafe for [T; N] {
    unsafe fn copy_constructor(this: *mut Self, src: crate::LvalueRefUnsafe<crate::Const<Self>>) {
        let src = src.as_const_ptr();
        let src = src as *const T;
        let this = this as *mut T;
        for i in 0..N {
            unsafe { T::copy_constructor(this.add(i), crate::LvalueRefUnsafe::bind(src.add(i))) }
        }
    }
}

impl<T: TriviallyMoveConstructibleUnsafe, const N: usize> TriviallyMoveConstructibleUnsafe
    for [T; N]
{
    unsafe fn trivial_move(src: *mut Self) -> Self {
        let src = src as *mut T;
        std::array::from_fn(|i| unsafe { T::trivial_move(src.add(i)) })
    }
}

impl<T: TriviallyCopyConstructibleUnsafe, const N: usize> TriviallyCopyConstructibleUnsafe
    for [T; N]
{
    unsafe fn trivial_copy(src: *const Self) -> Self {
        let src = src as *const T;
        std::array::from_fn(|i| unsafe { T::trivial_copy(src.add(i)) })
    }
}

impl<T: MoveAssignableUnsafe, const N: usize> MoveAssignableUnsafe for [T; N] {
    unsafe fn move_assign(this: *mut Self, src: crate::RvalueRefUnsafe<Self>) -> *mut Self {
        let src = src.as_ptr();
        let src = src as *mut T;
        let dst = this as *mut T;
        for i in 0..N {
            unsafe { T::move_assign(dst.add(i), crate::RvalueRefUnsafe::bind(src.add(i))) };
        }
        this
    }
}

impl<T: CopyAssignableUnsafe, const N: usize> CopyAssignableUnsafe for [T; N] {
    unsafe fn copy_assign(
        this: *mut Self,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> *mut Self {
        let src = src.as_const_ptr();
        let src = src as *const T;
        let dst = this as *mut T;
        for i in 0..N {
            unsafe { T::copy_assign(dst.add(i), crate::LvalueRefUnsafe::bind(src.add(i))) };
        }
        this
    }
}

impl<T: TriviallyMoveAssignableUnsafe, const N: usize> TriviallyMoveAssignableUnsafe for [T; N] {}

impl<T: TriviallyCopyAssignableUnsafe, const N: usize> TriviallyCopyAssignableUnsafe for [T; N] {}
