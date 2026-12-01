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
    fn move_constructor(this: &Ptr<Self>, src: Ptr<Self>) {
        let value = src.with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
    }

    const BY_VALUE: bool = true;

    fn moved_value(src: &mut Self) -> Self {
        src.take()
    }
}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(this: &Ptr<Self>, src: Ptr<Self>) -> Ptr<Self> {
        let value = src.with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
        this.clone()
    }

    const BY_VALUE: bool = true;

    fn moved_value(src: &mut Self) -> Self {
        src.take()
    }
}

impl<T: ?Sized> MoveConstructibleUnsafe for Option<Box<T>> {
    unsafe fn move_constructor(&mut self, src: *mut Self) {
        unsafe { std::ptr::write(self, (*src).take()) }
    }
}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(&mut self, src: *mut Self) -> *mut Self {
        unsafe { *self = (*src).take() };
        self
    }
}

impl<T> Swappable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn swap(this: &Ptr<Self>, other: Ptr<Self>) {
        this.swap_with(&other, |p| p.with_mut(Option::take));
    }
}

impl<T: ?Sized> SwappableUnsafe for Option<Box<T>> {
    unsafe fn swap(&mut self, other: *mut Self) {
        unsafe { std::ptr::swap(self, other) }
    }
}
