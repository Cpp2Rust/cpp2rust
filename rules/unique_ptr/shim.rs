// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, MoveAssignable, MoveAssignableUnsafe, MoveConstructible, MoveConstructibleUnsafe,
    Ptr, Swappable, SwappableUnsafe, Value,
};

pub trait CppArray<T> {}

impl<T> MoveConstructible for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_constructor(this: Ptr<Self>, src: Ptr<Self>) {
        let value = src.with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(this: Ptr<Self>, src: Ptr<Self>) -> Ptr<Self> {
        let value = src.with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
        this.clone()
    }
}

impl<T: ?Sized> MoveConstructibleUnsafe for Option<Box<T>> {
    unsafe fn move_constructor(this: *mut Self, src: *mut Self) {
        unsafe { std::ptr::write(this, (*src).take()) }
    }
}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(this: *mut Self, src: *mut Self) -> *mut Self {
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
