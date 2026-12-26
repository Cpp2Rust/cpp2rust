// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    AsPointer, AssignableFrom, AssignableFromUnsafe, ByteRepr, ConstructibleFrom,
    ConstructibleFromUnsafe, Constructor, ConstructorUnsafe, LvalueRef, LvalueRefUnsafe,
    MoveAssignable, MoveAssignableUnsafe, Ptr, RvalueRef, RvalueRefUnsafe, Swappable,
    SwappableUnsafe, Value, ZeroInitialization, ZeroInitializationUnsafe,
};

// A new object on the heap, constructed in place from args.
pub fn new_object<T, O, Args>(args: Args) -> Value<T>
where
    T: ConstructibleFrom<Args, O> + ZeroInitialization,
{
    let object: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    T::construct_from(object.as_pointer(), args);
    object
}

/// # Safety
/// `args` refer to live objects.
pub unsafe fn new_object_unsafe<T, O, Args>(args: Args) -> Box<T>
where
    T: ConstructibleFromUnsafe<Args, O> + ZeroInitializationUnsafe,
{
    unsafe {
        let mut object = Box::new(T::zero_init());
        T::construct_from(&raw mut *object, args);
        object
    }
}

pub trait CppArray<T> {}

impl<T> crate::IsNothrowMoveConstructible for Option<Value<T>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Value<T>> {
    type Type = crate::FalseType;
}

impl<T> crate::IsNothrowMoveConstructible for Option<Box<T>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Box<T>> {
    type Type = crate::FalseType;
}

impl<T> crate::IsNothrowMoveConstructible for Option<Box<[T]>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Box<[T]>> {
    type Type = crate::FalseType;
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T: ByteRepr> crate::Destructible for Option<Value<T>> {
    fn destroy(_this: LvalueRef<Self>) {}
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T: ?Sized> crate::DestructibleUnsafe for Option<Box<T>> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

impl<T> Constructor<()> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(None);
    }
}

impl<T> Constructor<(RvalueRef<Self>,)> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let value = src.as_pointer().with_mut(Option::take);
        this.as_pointer().with_mut(|dst| *dst = value);
        this
    }
}

impl<T: ?Sized> ConstructorUnsafe<()> for Option<Box<T>> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(None) }
    }
}

impl<T: ?Sized> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for Option<Box<T>> {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).take()) }
    }
}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe { *this.as_ptr() = (*src).take() };
        this
    }
}

impl<T: ByteRepr> AssignableFrom<RvalueRef<Self>> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn assign_from(this: LvalueRef<Self>, rhs: RvalueRef<Self>) -> LvalueRef<Self> {
        <Self as MoveAssignable>::move_assign(LvalueRef::bind(this.as_pointer()), rhs);
        this
    }
}

impl<T: ?Sized> AssignableFromUnsafe<RvalueRefUnsafe<Self>> for Option<Box<T>> {
    unsafe fn assign_from(
        this: LvalueRefUnsafe<Self>,
        rhs: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            <Self as MoveAssignableUnsafe>::move_assign(LvalueRefUnsafe::bind(this.as_ptr()), rhs)
        };
        this
    }
}

impl<T> Swappable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(Option::take));
    }
}

impl<T: ?Sized> SwappableUnsafe for Option<Box<T>> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}
