// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AssignableFrom, AssignableFromUnsafe, ByteRepr, Constructor, ConstructorUnsafe, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, Ptr, RvalueRef, RvalueRefUnsafe,
    Swappable, SwappableUnsafe, Value,
};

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
    fn destroy(self: LvalueRef<Self>) {}
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T: ?Sized> crate::DestructibleUnsafe for Option<Box<T>> {
    unsafe fn destroy(self: LvalueRefUnsafe<Self>) {}
}

impl<T> Constructor<(RvalueRef<Self>,)> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn construct(self: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with_mut(Option::take);
        self.with_mut(|dst| *dst = value);
    }
}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(self: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let value = src.as_pointer().with_mut(Option::take);
        self.as_pointer().with_mut(|dst| *dst = value);
        self
    }
}

impl<T: ?Sized> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for Option<Box<T>> {
    unsafe fn construct(self: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(self, (*src).take()) }
    }
}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(
        self: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe { *self.as_ptr() = (*src).take() };
        self
    }
}

impl<T: ByteRepr> AssignableFrom<RvalueRef<Self>> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn assign_from(self: LvalueRef<Self>, rhs: RvalueRef<Self>) -> LvalueRef<Self> {
        <Self as MoveAssignable>::move_assign(LvalueRef::bind(self.as_pointer()), rhs);
        self
    }
}

impl<T: ?Sized> AssignableFromUnsafe<RvalueRefUnsafe<Self>> for Option<Box<T>> {
    unsafe fn assign_from(
        self: LvalueRefUnsafe<Self>,
        rhs: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            <Self as MoveAssignableUnsafe>::move_assign(LvalueRefUnsafe::bind(self.as_ptr()), rhs)
        };
        self
    }
}

impl<T> Swappable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn swap(self: LvalueRef<Self>, other: LvalueRef<Self>) {
        self.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(Option::take));
    }
}

impl<T: ?Sized> SwappableUnsafe for Option<Box<T>> {
    unsafe fn swap(self: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(self.as_ptr(), other.as_ptr()) }
    }
}
