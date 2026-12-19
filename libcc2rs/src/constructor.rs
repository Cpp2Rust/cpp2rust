// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::rc::Rc;

use crate::capture::{
    Destructible, DestructibleUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe,
};
use crate::conversion::{Constructor, ConstructorUnsafe};
use crate::fn_ptr::{FnPtr, FnSig};
use crate::initialization::{ZeroInitialization, ZeroInitializationUnsafe};
use crate::member_ptr::DataMemberPointer;
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::{Const, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;
use crate::type_traits::{
    IsCopyConstructible, IsNothrowMoveConstructible, MoveIfNoexceptType, MoveIfNoexceptTypeUnsafe,
};
use crate::void::AnyPtr;
use crate::{
    AllocatorTraits, AllocatorTraitsUnsafe, ConstructWith, ConstructWithUnsafe, DestroyWith,
    DestroyWithUnsafe, HasConstruct, HasDestroy,
};

pub trait DefaultConstructible: Constructor<()> + Sized {
    fn default_constructor(this: Ptr<Self>) {
        <Self as Constructor<()>>::constructor(this, ())
    }

    // TODO: remove default_constructed.
    fn default_constructed() -> Self
    where
        Self: ZeroInitialization,
    {
        let dst: Value<Self> = std::rc::Rc::new(std::cell::RefCell::new(Self::zero_init()));
        Self::constructor(AsPointer::<Self>::as_pointer(&dst), ());
        std::rc::Rc::try_unwrap(dst).ok().unwrap().into_inner()
    }
}

impl<T: Constructor<()>> DefaultConstructible for T {}

pub trait MoveConstructible: Constructor<(RvalueRef<Self>,)> + ByteRepr + Sized {
    fn move_constructor(this: Ptr<Self>, src: RvalueRef<Self>) {
        <Self as Constructor<(RvalueRef<Self>,)>>::constructor(this, (src,))
    }
}

impl<T: Constructor<(RvalueRef<T>,)> + ByteRepr> MoveConstructible for T {}

pub trait TriviallyMoveConstructible: MoveConstructible {
    fn trivial_move(src: &mut Self) -> Self;
}

pub trait CopyConstructible: MoveConstructible + Constructor<(LvalueRef<Const<Self>>,)> {
    fn copy_constructor(this: Ptr<Self>, src: LvalueRef<Const<Self>>) {
        <Self as Constructor<(LvalueRef<Const<Self>>,)>>::constructor(this, (src,))
    }

    // TODO: remove me.
    // A copy of the value that src points to, made by the copy constructor,
    // which a type with Clone clones.
    fn copied(src: Ptr<Self>) -> Self
    where
        Self: ZeroInitialization,
    {
        crate::swap::copy_constructed_in_storage(src)
    }

    // TODO: remove me.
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

impl<T: MoveConstructible + Constructor<(LvalueRef<Const<T>>,)>> CopyConstructible for T {}

// [container.alloc.reqmts]/2.5
pub trait Cpp17EmplaceConstructible<A: ByteRepr, Args>: ByteRepr + Sized {
    fn emplace_construct(a: LvalueRef<A>, p: Ptr<Self>, args: Args);
}

impl<T: ByteRepr, A, Args> Cpp17EmplaceConstructible<A, Args> for T
where
    A: AllocatorTraits + HasConstruct<T, Args>,
    <A as HasConstruct<T, Args>>::Type: ConstructWith<A, T, Args>,
{
    fn emplace_construct(a: LvalueRef<A>, p: Ptr<T>, args: Args) {
        <A as AllocatorTraits>::construct(a, p, args)
    }
}

// [container.alloc.reqmts]/2.1
pub trait Cpp17DefaultInsertable<A: ByteRepr>: Cpp17EmplaceConstructible<A, ()> {}

impl<T: Cpp17EmplaceConstructible<A, ()>, A: ByteRepr> Cpp17DefaultInsertable<A> for T {}

// [container.alloc.reqmts]/2.3
pub trait Cpp17MoveInsertable<A: ByteRepr>:
    IsNothrowMoveConstructible
    + IsCopyConstructible
    + Cpp17EmplaceConstructible<A, (RvalueRef<Self>,)>
    + Cpp17EmplaceConstructible<A, (MoveIfNoexceptType<Self>,)>
{
}

impl<T, A: ByteRepr> Cpp17MoveInsertable<A> for T where
    T: IsNothrowMoveConstructible
        + IsCopyConstructible
        + Cpp17EmplaceConstructible<A, (RvalueRef<T>,)>
        + Cpp17EmplaceConstructible<A, (MoveIfNoexceptType<T>,)>
{
}

// [container.alloc.reqmts]/2.4
pub trait Cpp17CopyInsertable<A: ByteRepr>:
    Cpp17MoveInsertable<A> + Cpp17EmplaceConstructible<A, (LvalueRef<Const<Self>>,)>
{
}

impl<T, A: ByteRepr> Cpp17CopyInsertable<A> for T where
    T: Cpp17MoveInsertable<A> + Cpp17EmplaceConstructible<A, (LvalueRef<Const<T>>,)>
{
}

// [container.alloc.reqmts]/2.6
pub trait Cpp17Erasable<A: ByteRepr>: ByteRepr + Sized {
    fn erase(a: LvalueRef<A>, p: Ptr<Self>);
}

impl<T: ByteRepr, A> Cpp17Erasable<A> for T
where
    A: AllocatorTraits + HasDestroy<T>,
    <A as HasDestroy<T>>::Type: DestroyWith<A, T>,
{
    fn erase(a: LvalueRef<A>, p: Ptr<T>) {
        <A as AllocatorTraits>::destroy(a, p)
    }
}

pub trait TriviallyCopyConstructible: CopyConstructible {
    fn trivial_copy(src: &Self) -> Self;
}

pub trait CopyAssignable: MoveAssignable {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self>;
}

pub trait TriviallyCopyAssignable: CopyAssignable {}

pub trait MoveAssignable: ByteRepr + Sized {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self>;
}

pub trait TriviallyMoveAssignable: MoveAssignable {}

pub trait Swappable: ByteRepr + Sized {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>);
}

pub trait TriviallyDefaultConstructible: DefaultConstructible {}

pub trait DefaultInitializable: DefaultConstructible + Destructible {}

impl<T: DefaultConstructible + Destructible> DefaultInitializable for T {}

// [dcl.init]/9: to value-initialize an object is to zero-initialize it and then
// default-initialize it.
pub trait ValueInitialization: ZeroInitialization + DefaultConstructible + ByteRepr {
    fn value_init(this: Ptr<Self>) {
        this.write(Self::zero_init());
        Self::default_constructor(this);
    }
}

impl<T: ZeroInitialization + DefaultConstructible + ByteRepr> ValueInitialization for T {}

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

pub trait DefaultConstructibleUnsafe: ConstructorUnsafe<()> + Sized {
    /// # Safety
    /// `this` is storage for an object.
    unsafe fn default_constructor(this: *mut Self) {
        unsafe { <Self as ConstructorUnsafe<()>>::constructor(this, ()) }
    }

    // TODO: remove default_constructed.
    fn default_constructed() -> Self {
        let mut dst = std::mem::MaybeUninit::<Self>::zeroed();
        unsafe {
            Self::constructor(dst.as_mut_ptr(), ());
            dst.assume_init()
        }
    }
}

impl<T: ConstructorUnsafe<()>> DefaultConstructibleUnsafe for T {}

pub trait MoveConstructibleUnsafe: ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> + Sized {
    /// # Safety
    /// `this` is storage for an object, and `src` refers to a live object.
    unsafe fn move_constructor(this: *mut Self, src: RvalueRefUnsafe<Self>) {
        unsafe { <Self as ConstructorUnsafe<(RvalueRefUnsafe<Self>,)>>::constructor(this, (src,)) }
    }
}

impl<T: ConstructorUnsafe<(RvalueRefUnsafe<T>,)>> MoveConstructibleUnsafe for T {}

pub trait CopyConstructibleUnsafe:
    MoveConstructibleUnsafe + ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
{
    /// # Safety
    /// `this` is storage for an object, and `src` refers to a live object.
    unsafe fn copy_constructor(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) {
        unsafe {
            <Self as ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)>>::constructor(this, (src,))
        }
    }
}

impl<T: MoveConstructibleUnsafe + ConstructorUnsafe<(LvalueRefUnsafe<Const<T>>,)>>
    CopyConstructibleUnsafe for T
{
}

// [container.alloc.reqmts]/2.5
pub trait Cpp17EmplaceConstructibleUnsafe<A, Args>: Sized {
    /// # Safety
    /// `a` refers to a live allocator, `p` is storage for an object, and `args` refer to live
    /// objects.
    unsafe fn emplace_construct(a: LvalueRefUnsafe<A>, p: *mut Self, args: Args);
}

impl<T, A, Args> Cpp17EmplaceConstructibleUnsafe<A, Args> for T
where
    A: AllocatorTraitsUnsafe + HasConstruct<T, Args>,
    <A as HasConstruct<T, Args>>::Type: ConstructWithUnsafe<A, T, Args>,
{
    unsafe fn emplace_construct(a: LvalueRefUnsafe<A>, p: *mut T, args: Args) {
        unsafe { <A as AllocatorTraitsUnsafe>::construct(a, p, args) }
    }
}

// [container.alloc.reqmts]/2.1
pub trait Cpp17DefaultInsertableUnsafe<A>: Cpp17EmplaceConstructibleUnsafe<A, ()> {}

impl<T: Cpp17EmplaceConstructibleUnsafe<A, ()>, A> Cpp17DefaultInsertableUnsafe<A> for T {}

// [container.alloc.reqmts]/2.3
pub trait Cpp17MoveInsertableUnsafe<A>:
    IsNothrowMoveConstructible
    + IsCopyConstructible
    + Cpp17EmplaceConstructibleUnsafe<A, (RvalueRefUnsafe<Self>,)>
    + Cpp17EmplaceConstructibleUnsafe<A, (MoveIfNoexceptTypeUnsafe<Self>,)>
{
}

impl<T, A> Cpp17MoveInsertableUnsafe<A> for T where
    T: IsNothrowMoveConstructible
        + IsCopyConstructible
        + Cpp17EmplaceConstructibleUnsafe<A, (RvalueRefUnsafe<T>,)>
        + Cpp17EmplaceConstructibleUnsafe<A, (MoveIfNoexceptTypeUnsafe<T>,)>
{
}

// [container.alloc.reqmts]/2.4
pub trait Cpp17CopyInsertableUnsafe<A>:
    Cpp17MoveInsertableUnsafe<A> + Cpp17EmplaceConstructibleUnsafe<A, (LvalueRefUnsafe<Const<Self>>,)>
{
}

impl<T, A> Cpp17CopyInsertableUnsafe<A> for T where
    T: Cpp17MoveInsertableUnsafe<A>
        + Cpp17EmplaceConstructibleUnsafe<A, (LvalueRefUnsafe<Const<T>>,)>
{
}

// [container.alloc.reqmts]/2.6
pub trait Cpp17ErasableUnsafe<A>: Sized {
    /// # Safety
    /// `a` refers to a live allocator, and `p` points to a live object.
    unsafe fn erase(a: LvalueRefUnsafe<A>, p: *mut Self);
}

impl<T, A> Cpp17ErasableUnsafe<A> for T
where
    A: AllocatorTraitsUnsafe + HasDestroy<T>,
    <A as HasDestroy<T>>::Type: DestroyWithUnsafe<A, T>,
{
    unsafe fn erase(a: LvalueRefUnsafe<A>, p: *mut T) {
        unsafe { <A as AllocatorTraitsUnsafe>::destroy(a, p) }
    }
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
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> crate::LvalueRefUnsafe<Self>;
}

pub trait TriviallyCopyAssignableUnsafe: CopyAssignableUnsafe {}

pub trait MoveAssignableUnsafe: Sized {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn move_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::RvalueRefUnsafe<Self>,
    ) -> crate::LvalueRefUnsafe<Self>;
}

pub trait TriviallyMoveAssignableUnsafe: MoveAssignableUnsafe {}

pub trait SwappableUnsafe: Sized {
    /// # Safety
    /// `other` must point to a live value.
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>);
}

pub trait TriviallyDefaultConstructibleUnsafe: DefaultConstructibleUnsafe {}

pub trait DefaultInitializableUnsafe: DefaultConstructibleUnsafe + DestructibleUnsafe {}

impl<T: DefaultConstructibleUnsafe + DestructibleUnsafe> DefaultInitializableUnsafe for T {}

pub trait ValueInitializationUnsafe: ZeroInitializationUnsafe + DefaultConstructibleUnsafe {
    /// # Safety
    /// `this` is storage for an object.
    unsafe fn value_init(this: *mut Self) {
        unsafe {
            this.write(Self::zero_init());
            Self::default_constructor(this);
        }
    }
}

impl<T: ZeroInitializationUnsafe + DefaultConstructibleUnsafe> ValueInitializationUnsafe for T {}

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

macro_rules! impl_copy_construct_by_clone {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::constructor::impl_copy_construct_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::constructor::impl_copy_construct_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Constructor<($crate::LvalueRef<$crate::Const<Self>>,)> for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
    fn constructor(this: $crate::Ptr<Self>, (src,): ($crate::LvalueRef<$crate::Const<Self>>,)) {
                this.write(src.as_pointer().with(Self::clone));
            }
}
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::ConstructorUnsafe<($crate::LvalueRefUnsafe<$crate::Const<Self>>,)> for $ty
        where
            $ty: Clone,
        {
    unsafe fn constructor(this: *mut Self, (src,): ($crate::LvalueRefUnsafe<$crate::Const<Self>>,)) {
 let src = src.as_const_ptr();
                unsafe { std::ptr::write(this, (*src).clone()) }
            }
}
    )*};
}
pub(crate) use impl_copy_construct_by_clone;

macro_rules! impl_move_construct_by_clone {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::constructor::impl_move_construct_by_clone!(refcount: $(<$($param $(: $bound)?),*> $ty),*);
        $crate::constructor::impl_move_construct_by_clone!(unsafe: $(<$($param $(: $bound)?),*> $ty),*);
    };
    (refcount: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Constructor<($crate::RvalueRef<Self>,)> for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
    fn constructor(this: $crate::Ptr<Self>, (src,): ($crate::RvalueRef<Self>,)) {
                this.write(src.as_pointer().with(Self::clone));
            }
}
    )*};
    (unsafe: $(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::ConstructorUnsafe<($crate::RvalueRefUnsafe<Self>,)> for $ty
        where
            $ty: Clone,
        {
    unsafe fn constructor(this: *mut Self, (src,): ($crate::RvalueRefUnsafe<Self>,)) {
 let src = src.as_ptr();
                unsafe { std::ptr::write(this, (*src).clone()) }
            }
}
    )*};
}
pub(crate) use impl_move_construct_by_clone;

macro_rules! impl_copy_by_clone {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(



        impl<$($param $(: $bound)?),*> $crate::CopyAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn copy_assign(this: $crate::LvalueRef<Self>, src: $crate::LvalueRef<$crate::Const<Self>>) -> $crate::LvalueRef<Self> {
                this.as_pointer().write(src.as_pointer().with(Self::clone));
                this
            }
        }



        impl<$($param $(: $bound)?),*> $crate::CopyAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn copy_assign(this: $crate::LvalueRefUnsafe<Self>, src: $crate::LvalueRefUnsafe<$crate::Const<Self>>) -> $crate::LvalueRefUnsafe<Self> {
 let src = src.as_const_ptr();
                unsafe { *this.as_ptr() = (*src).clone() };
                this
            }
        }
    )*};
}
pub(crate) use impl_copy_by_clone;

macro_rules! impl_move_by_clone {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(



        impl<$($param $(: $bound)?),*> $crate::MoveAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn move_assign(this: $crate::LvalueRef<Self>, src: $crate::RvalueRef<Self>) -> $crate::LvalueRef<Self> {
                this.as_pointer().write(src.as_pointer().with(Self::clone));
                this
            }
        }



        impl<$($param $(: $bound)?),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
            unsafe fn move_assign(this: $crate::LvalueRefUnsafe<Self>, src: $crate::RvalueRefUnsafe<Self>) -> $crate::LvalueRefUnsafe<Self> {
 let src = src.as_ptr();
                unsafe { *this.as_ptr() = (*src).clone() };
                this
            }
        }

        impl<$($param $(: $bound)?),*> $crate::Swappable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn swap(this: $crate::LvalueRef<Self>, other: $crate::LvalueRef<Self>) {
                this.as_pointer().swap_with(&other.as_pointer(), |p| p.with(Self::clone));
            }
        }

        impl<$($param $(: $bound)?),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(this: $crate::LvalueRefUnsafe<Self>, other: $crate::LvalueRefUnsafe<Self>) {
                unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
            }
        }
    )*};
}
pub(crate) use impl_move_by_clone;

macro_rules! impl_trivially_copyable_by_clone {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyCopyConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn trivial_copy(src: &Self) -> Self {
                src.clone()
            }
        }

        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyMoveConstructible for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            fn trivial_move(src: &mut Self) -> Self {
                src.clone()
            }
        }

        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyCopyConstructibleUnsafe for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            unsafe fn trivial_copy(src: *const Self) -> Self {
                unsafe { (*src).clone() }
            }
        }

        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyMoveConstructibleUnsafe for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
            unsafe fn trivial_move(src: *mut Self) -> Self {
                unsafe { (*src).clone() }
            }
        }

        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyCopyAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyMoveAssignable for $ty
        where
            $ty: Clone + $crate::ByteRepr,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyCopyAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::constructor::TriviallyMoveAssignableUnsafe for $ty
        where
            $ty: Clone,
        {
        }

        impl<$($param $(: $bound)?),*> $crate::Destructible for $ty
        where
            $ty: $crate::ByteRepr,
        {
            fn destroy(_this: $crate::LvalueRef<Self>) {}
        }

        impl<$($param $(: $bound)?),*> $crate::DestructibleUnsafe for $ty {
            unsafe fn destroy(_this: $crate::LvalueRefUnsafe<Self>) {}
        }

        impl<$($param $(: $bound)?),*> $crate::capture::TriviallyDestructible for $ty where $ty: $crate::ByteRepr {}

        impl<$($param $(: $bound)?),*> $crate::capture::TriviallyDestructibleUnsafe for $ty {}
    )*};
}
pub(crate) use impl_trivially_copyable_by_clone;

macro_rules! impl_trivial_copy_move {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        $crate::constructor::impl_copy_construct_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        $crate::constructor::impl_move_construct_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        $crate::constructor::impl_copy_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        $crate::constructor::impl_move_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        $crate::constructor::impl_trivially_copyable_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
    };
    ($($ty:ty),* $(,)?) => {
        $crate::constructor::impl_trivial_copy_move!($(<> $ty),*);
    };
}
pub(crate) use impl_trivial_copy_move;

// The library types whose move leaves the source empty.
macro_rules! impl_move_by_take {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> $crate::Constructor<($crate::RvalueRef<Self>,)> for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
    fn constructor(this: $crate::Ptr<Self>, (src,): ($crate::RvalueRef<Self>,)) {
                let value = src.as_pointer().with_mut(std::mem::take);
                this.with_mut(|dst| *dst = value);
            }
}


        impl<$($param $(: $bound)?),*> $crate::MoveAssignable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn move_assign(this: $crate::LvalueRef<Self>, src: $crate::RvalueRef<Self>) -> $crate::LvalueRef<Self> {
                let value = src.as_pointer().with_mut(std::mem::take);
                this.as_pointer().with_mut(|dst| *dst = value);
                this
            }
        }

        impl<$($param $(: $bound)?),*> $crate::ConstructorUnsafe<($crate::RvalueRefUnsafe<Self>,)> for $ty
        where
            $ty: Default,
        {
    unsafe fn constructor(this: *mut Self, (src,): ($crate::RvalueRefUnsafe<Self>,)) {
 let src = src.as_ptr();
                unsafe { std::ptr::write(this, std::mem::take(&mut *src)) }
            }
}


        impl<$($param $(: $bound)?),*> $crate::MoveAssignableUnsafe for $ty
        where
            $ty: Default,
        {
            unsafe fn move_assign(this: $crate::LvalueRefUnsafe<Self>, src: $crate::RvalueRefUnsafe<Self>) -> $crate::LvalueRefUnsafe<Self> {
 let src = src.as_ptr();
                unsafe { *this.as_ptr() = std::mem::take(&mut *src) };
                this
            }
        }

        impl<$($param $(: $bound)?),*> $crate::Swappable for $ty
        where
            $ty: Default + $crate::ByteRepr,
        {
            fn swap(this: $crate::LvalueRef<Self>, other: $crate::LvalueRef<Self>) {
                this.as_pointer().swap_with(&other.as_pointer(), |p| p.with_mut(std::mem::take));
            }
        }

        impl<$($param $(: $bound)?),*> $crate::SwappableUnsafe for $ty {
            unsafe fn swap(this: $crate::LvalueRefUnsafe<Self>, other: $crate::LvalueRefUnsafe<Self>) {
                unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
            }
        }
    )*};
}
pub(crate) use impl_move_by_take;

macro_rules! impl_default_by_zeroed {
    ($($ty:ty),* $(,)?) => {$(
        impl $crate::ConstructorUnsafe<()> for $ty {
    unsafe fn constructor(this: *mut Self, _: ()) {
                unsafe { std::ptr::write(this, std::mem::zeroed()) }
            }
}


        impl $crate::TriviallyDefaultConstructibleUnsafe for $ty {}

        impl $crate::ZeroInitializationUnsafe for $ty {
            #[inline]
            unsafe fn zero_init() -> Self {
                unsafe { std::mem::zeroed() }
            }
        }
    )*};
}
pub(crate) use impl_default_by_zeroed;

macro_rules! impl_trivially_default_constructible {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {$(
        impl<$($param $(: $bound)?),*> Constructor<()> for $ty
        where
            $ty: Default + ByteRepr,
        {
    fn constructor(this: Ptr<Self>, _: ()) {
                this.write(Self::default());
            }
}


        impl<$($param $(: $bound)?),*> TriviallyDefaultConstructible for $ty where $ty: Default + ByteRepr {}

        impl<$($param $(: $bound)?),*> ConstructorUnsafe<()> for $ty
        where
            $ty: Default,
        {
    unsafe fn constructor(this: *mut Self, _: ()) {
                unsafe { std::ptr::write(this, Self::default()) }
            }
}


        impl<$($param $(: $bound)?),*> TriviallyDefaultConstructibleUnsafe for $ty where $ty: Default {}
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
    <T: ByteRepr> Ptr<T>,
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

impl<T: FnSig> Constructor<()> for FnPtr<T> {
    fn constructor(this: Ptr<Self>, _: ()) {
        this.with_mut(|dst| *dst = <Self as ZeroInitialization>::zero_init());
    }
}

impl<T: FnSig> ConstructorUnsafe<()> for FnPtr<T> {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, <Self as ZeroInitialization>::zero_init()) }
    }
}

impl TriviallyDefaultConstructible for DataMemberPointer {}

impl TriviallyDefaultConstructibleUnsafe for DataMemberPointer {}

impl Constructor<()> for DataMemberPointer {
    fn constructor(this: Ptr<Self>, _: ()) {
        this.write(DataMemberPointer::null());
    }
}

impl ConstructorUnsafe<()> for DataMemberPointer {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, DataMemberPointer::null()) }
    }
}

impl<T: DefaultConstructible + ByteRepr> Constructor<()> for Box<[T]> {
    fn constructor(this: Ptr<Self>, _: ()) {
        let len = this.with(|elems| elems.len());
        let dst = this.decay();
        for i in 0..len {
            <T as Constructor<()>>::constructor(dst.offset(i), ());
        }
    }
}

impl<A: DefaultConstructible, B: DefaultConstructible> Constructor<()> for (Value<A>, Value<B>)
where
    Self: ByteRepr,
{
    fn constructor(this: Ptr<Self>, _: ()) {
        let (first, second) = this.with(|p| (p.0.as_pointer(), p.1.as_pointer()));
        A::default_constructor(first);
        B::default_constructor(second);
    }
}

impl<A: DefaultConstructibleUnsafe, B: DefaultConstructibleUnsafe> ConstructorUnsafe<()>
    for (A, B)
{
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            A::default_constructor(&raw mut (*this).0);
            B::default_constructor(&raw mut (*this).1);
        }
    }
}

impl<T: DefaultConstructibleUnsafe, const N: usize> ConstructorUnsafe<()> for [T; N] {
    unsafe fn constructor(this: *mut Self, _: ()) {
        for elem in unsafe { (*this).iter_mut() } {
            unsafe { <T as ConstructorUnsafe<()>>::constructor(elem, ()) }
        }
    }
}

impl<T> ConstructorUnsafe<()> for *mut T {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, std::ptr::null_mut()) }
    }
}

impl<T> ConstructorUnsafe<()> for *const T {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, std::ptr::null()) }
    }
}

// A scalar is constructed from a reference to any type that converts to it,
// which includes its copy and move.
macro_rules! impl_scalar_copy_move {
    ($(<$($param:ident $(: $bound:path)?),*> $ty:ty),* $(,)?) => {
        impl_copy_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        impl_move_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
        impl_trivially_copyable_by_clone!($(<$($param $(: $bound)?),*> $ty),*);
    };
}

impl_scalar_copy_move!(
    <> bool,
    <> i8,
    <> u8,
    <> i16,
    <> u16,
    <> i32,
    <> u32,
    <> i64,
    <> u64,
    <> isize,
    <> usize,
    <> f32,
    <> f64,
    <T: ByteRepr> Ptr<T>,
    <T> *mut T,
    <T> *const T,
);

// The conversions of a pointer are only in its own model.
impl_copy_construct_by_clone!(unsafe: <T: ByteRepr> Ptr<T>);
impl_move_construct_by_clone!(unsafe: <T: ByteRepr> Ptr<T>);
impl_copy_construct_by_clone!(refcount: <T> *mut T, <T> *const T);
impl_move_construct_by_clone!(refcount: <T> *mut T, <T> *const T);

impl_trivial_copy_move!(
    (),
    i128,
    u128,
    AnyPtr,
    DataMemberPointer,
    crate::VaArg,
    std::rc::Rc<dyn std::any::Any>,
);

// TODO: assign a pair memberwise, with the assignment members of A and B, and
// then remove Clone from LvalueRef and RvalueRef.
impl_copy_by_clone!(<A, B> (A, B));
impl_move_by_clone!(<A, B> (A, B));

impl<A: TriviallyCopyConstructible, B: TriviallyCopyConstructible> TriviallyCopyConstructible
    for (Value<A>, Value<B>)
{
    fn trivial_copy(src: &Self) -> Self {
        (
            Rc::new(RefCell::new(A::trivial_copy(&src.0.borrow()))),
            Rc::new(RefCell::new(B::trivial_copy(&src.1.borrow()))),
        )
    }
}

impl<A: TriviallyMoveConstructible, B: TriviallyMoveConstructible> TriviallyMoveConstructible
    for (Value<A>, Value<B>)
{
    fn trivial_move(src: &mut Self) -> Self {
        (
            Rc::new(RefCell::new(A::trivial_move(&mut src.0.borrow_mut()))),
            Rc::new(RefCell::new(B::trivial_move(&mut src.1.borrow_mut()))),
        )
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

// TODO: destroy the members; this destructor does nothing.
impl<A: ByteRepr, B: ByteRepr> Destructible for (A, B) {
    fn destroy(_this: LvalueRef<Self>) {}
}

impl<A: TriviallyDestructible, B: TriviallyDestructible> TriviallyDestructible for (A, B) {}

// TODO: destroy the members; this destructor does nothing.
impl<A, B> DestructibleUnsafe for (A, B) {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

impl<A: TriviallyDestructibleUnsafe, B: TriviallyDestructibleUnsafe> TriviallyDestructibleUnsafe
    for (A, B)
{
}

impl<T: FnSig> Constructor<(RvalueRef<Self>,)> for FnPtr<T> {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with(FnPtr::move_from);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T: FnSig> TriviallyMoveConstructible for FnPtr<T> {
    fn trivial_move(src: &mut Self) -> Self {
        src.move_from()
    }
}

impl<T: FnSig> Constructor<(LvalueRef<Const<Self>>,)> for FnPtr<T> {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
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
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        <Self as Constructor<(RvalueRef<Self>,)>>::constructor(this.as_pointer(), (src,));
        this
    }
}

impl<T: FnSig> TriviallyMoveAssignable for FnPtr<T> {}

impl<T: FnSig> CopyAssignable for FnPtr<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        <Self as Constructor<(LvalueRef<Const<Self>>,)>>::constructor(this.as_pointer(), (src,));
        this
    }
}

impl<T: FnSig> TriviallyCopyAssignable for FnPtr<T> {}

impl<T: FnSig> Swappable for FnPtr<T> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with(FnPtr::move_from));
    }
}

impl<T: FnSig> SwappableUnsafe for FnPtr<T> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

impl<T: FnSig> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for FnPtr<T> {
    unsafe fn constructor(this: *mut Self, (src,): (crate::RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).move_from()) }
    }
}

impl<T: FnSig> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for FnPtr<T> {
    unsafe fn constructor(this: *mut Self, (src,): (crate::LvalueRefUnsafe<crate::Const<Self>>,)) {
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
    unsafe fn move_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::RvalueRefUnsafe<Self>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe { *this.as_ptr() = (*src).move_from() };
        this
    }
}

impl<T: FnSig> CopyAssignableUnsafe for FnPtr<T> {
    unsafe fn copy_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        unsafe { *this.as_ptr() = (*src).copy_from() };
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

impl<T: MoveConstructible + ZeroInitialization + ByteRepr> Constructor<(RvalueRef<Self>,)>
    for Box<[T]>
{
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        construct_elems(&this, &src.as_pointer(), |dst, src| {
            <T as Constructor<(RvalueRef<T>,)>>::constructor(dst, (RvalueRef::bind(src),))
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

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> Constructor<(LvalueRef<Const<Self>>,)>
    for Box<[T]>
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        construct_elems(&this, &src.as_pointer(), |dst, src| {
            <T as Constructor<(LvalueRef<Const<T>>,)>>::constructor(dst, (LvalueRef::bind(src),))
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
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        assign_elems(&this.as_pointer(), &src.as_pointer(), |dst, src| {
            T::move_assign(LvalueRef::bind(dst), RvalueRef::bind(src)).as_pointer()
        });
        this
    }
}

impl<T: TriviallyMoveAssignable + ByteRepr> TriviallyMoveAssignable for Box<[T]> {}

impl<T: CopyAssignable + ByteRepr> CopyAssignable for Box<[T]> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        assign_elems(&this.as_pointer(), &src.as_pointer(), |dst, src| {
            T::copy_assign(LvalueRef::bind(dst), LvalueRef::bind(src)).as_pointer()
        });
        this
    }
}

impl<T: TriviallyCopyAssignable + ByteRepr> TriviallyCopyAssignable for Box<[T]> {}

impl<T: Swappable + ByteRepr> Swappable for Box<[T]> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        let other = other.as_pointer();
        let len = other.with(|elems| elems.len());
        let (dst, src) = (this.as_pointer().decay(), other.decay());
        for i in 0..len {
            T::swap(
                LvalueRef::bind(dst.offset(i)),
                LvalueRef::bind(src.offset(i)),
            );
        }
    }
}

impl<T: SwappableUnsafe, const N: usize> SwappableUnsafe for [T; N] {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        let other = other.as_ptr() as *mut T;
        let this = this.as_ptr() as *mut T;
        for i in 0..N {
            unsafe {
                T::swap(
                    LvalueRefUnsafe::bind(this.add(i)),
                    LvalueRefUnsafe::bind(other.add(i)),
                )
            }
        }
    }
}

impl<T: MoveConstructibleUnsafe, const N: usize> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)>
    for [T; N]
{
    unsafe fn constructor(this: *mut Self, (src,): (crate::RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        let src = src as *mut T;
        for (i, elem) in unsafe { (*this).iter_mut() }.enumerate() {
            unsafe {
                <T as ConstructorUnsafe<(RvalueRefUnsafe<T>,)>>::constructor(
                    elem,
                    (RvalueRefUnsafe::bind(src.add(i)),),
                )
            }
        }
    }
}

impl<T: CopyConstructibleUnsafe, const N: usize> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for [T; N]
{
    unsafe fn constructor(this: *mut Self, (src,): (crate::LvalueRefUnsafe<crate::Const<Self>>,)) {
        let src = src.as_const_ptr();
        let src = src as *const T;
        for (i, elem) in unsafe { (*this).iter_mut() }.enumerate() {
            unsafe {
                <T as ConstructorUnsafe<(LvalueRefUnsafe<Const<T>>,)>>::constructor(
                    elem,
                    (LvalueRefUnsafe::bind(src.add(i)),),
                )
            }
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
    unsafe fn move_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::RvalueRefUnsafe<Self>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        let src = src as *mut T;
        for (i, elem) in unsafe { (*this.as_ptr()).iter_mut() }.enumerate() {
            unsafe {
                T::move_assign(
                    crate::LvalueRefUnsafe::bind(elem),
                    crate::RvalueRefUnsafe::bind(src.add(i)),
                )
            };
        }
        this
    }
}

impl<T: CopyAssignableUnsafe, const N: usize> CopyAssignableUnsafe for [T; N] {
    unsafe fn copy_assign(
        this: crate::LvalueRefUnsafe<Self>,
        src: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> crate::LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        let src = src as *const T;
        for (i, elem) in unsafe { (*this.as_ptr()).iter_mut() }.enumerate() {
            unsafe {
                T::copy_assign(
                    crate::LvalueRefUnsafe::bind(elem),
                    crate::LvalueRefUnsafe::bind(src.add(i)),
                )
            };
        }
        this
    }
}

impl<T: TriviallyMoveAssignableUnsafe, const N: usize> TriviallyMoveAssignableUnsafe for [T; N] {}

impl<T: TriviallyCopyAssignableUnsafe, const N: usize> TriviallyCopyAssignableUnsafe for [T; N] {}
