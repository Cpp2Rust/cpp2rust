// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, ConstructibleFrom, ConstructibleFromUnsafe, MoveAssignable, MoveAssignableUnsafe,
    MoveConstructible, MoveConstructibleUnsafe, Ptr, RvalueRef, RvalueRefUnsafe, Swappable,
    SwappableUnsafe, Value,
};

pub trait CppArray<T> {}

// TODO: destroy the owned object; this destructor does nothing.
impl<T> crate::Destructible for Option<Value<T>> {
    fn destroy(_this: Ptr<Self>) {}
}

// TODO: destroy the owned object; this destructor does nothing.
impl<T: ?Sized> crate::DestructibleUnsafe for Option<Box<T>> {
    unsafe fn destroy(_this: *mut Self) {}
}

impl<T> ConstructibleFrom<(RvalueRef<Self>,)> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T> MoveConstructible for Option<Value<T>> where Self: ByteRepr {}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        let value = src.as_pointer().with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
        this.clone()
    }
}

impl<T: ?Sized> ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Option<Box<T>> {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).take()) }
    }
}

impl<T: ?Sized> MoveConstructibleUnsafe for Option<Box<T>> {}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(this: *mut Self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        let src = src.as_ptr();
        unsafe { *this = (*src).take() };
        this
    }
}

impl<T> Swappable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn swap(this: Ptr<Self>, other: Ptr<Self>) {
        this.swap_with(&other, |p| p.with_mut(Option::take));
    }
}

impl<T: ?Sized> SwappableUnsafe for Option<Box<T>> {
    unsafe fn swap(this: *mut Self, other: *mut Self) {
        unsafe { std::ptr::swap(this, other) }
    }
}
