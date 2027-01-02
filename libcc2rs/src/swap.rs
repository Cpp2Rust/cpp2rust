// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(private_bounds, clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::mem::MaybeUninit;
use std::rc::Rc;

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::constructor::{
    CopyConstructible, CopyConstructibleUnsafe, MoveAssignable, MoveAssignableUnsafe,
    MoveConstructible, MoveConstructibleUnsafe,
};
use crate::initialization::ZeroInitialization;
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::ConstPtr;
use crate::reinterpret::ByteRepr;

pub fn pointer<T: ByteRepr>(value: &Value<T>) -> Ptr<T> {
    <Value<T> as AsPointer<T>>::as_pointer(value)
}

// TODO: remove me.
pub fn move_constructed<T: ZeroInitialization + MoveConstructible>(src: &Ptr<T>) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Constructor<(crate::RvalueRef<T>,)>>::construct(
        pointer(&dst),
        (crate::RvalueRef::bind(src.clone()),),
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// TODO: remove me.
// A copy of the value that src points to, by its copy constructor, which a
// type with Clone clones.
pub fn copy_constructed<T: ZeroInitialization + CopyConstructible>(
    src: impl Into<ConstPtr<T>>,
) -> T {
    T::copied(src.into())
}

// TODO: remove me.
pub(crate) fn copy_constructed_in_storage<T: ZeroInitialization + CopyConstructible>(
    src: ConstPtr<T>,
) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Constructor<(crate::LvalueRef<crate::Const<T>>,)>>::construct(
        pointer(&dst),
        (crate::LvalueRef::bind(src),),
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// TODO: remove me.
/// # Safety
/// `src` must point to a live value.
pub unsafe fn copy_constructed_unsafe<T: CopyConstructibleUnsafe>(src: *const T) -> T {
    let mut dst = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::LvalueRefUnsafe<crate::Const<T>>,)>>::construct(
            &mut *dst.as_mut_ptr(),
            (crate::LvalueRefUnsafe::bind(src),),
        );
        dst.assume_init()
    }
}

// TODO: remove me.
pub unsafe fn move_constructed_unsafe<T: MoveConstructibleUnsafe>(src: *mut T) -> T {
    let mut dst = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<T>,)>>::construct(
            &mut *dst.as_mut_ptr(),
            (crate::RvalueRefUnsafe::bind(src),),
        );
        dst.assume_init()
    }
}

// What std::swap is passed: references, or two different variables with scalars.
pub trait SwapOperand {
    fn swap_with(self, other: Self);
}

impl<T> SwapOperand for &mut T {
    fn swap_with(self, other: Self) {
        std::mem::swap(self, other)
    }
}

impl<T> SwapOperand for crate::LvalueRef<T>
where
    T: MoveConstructible + MoveAssignable + Destructible + ZeroInitialization,
{
    fn swap_with(self, other: Self) {
        let storage: Value<T> = Rc::new(RefCell::new(T::zero_init()));
        let tmp = AsPointer::<T>::as_pointer(&storage);
        <T as crate::Constructor<(crate::RvalueRef<T>,)>>::construct(
            tmp.clone(),
            (crate::RvalueRef::bind(self.as_pointer()),),
        );
        T::move_assign(self, crate::RvalueRef::bind(other.as_pointer()));
        T::move_assign(other, crate::RvalueRef::bind(tmp.clone()));
        T::destroy(crate::LvalueRef::bind(tmp.clone()));
    }
}

pub fn swap<S: SwapOperand>(this: S, other: S) {
    this.swap_with(other)
}

/// # Safety
/// `other` must point to a live value.
pub unsafe fn swap_unsafe<T>(this: crate::LvalueRefUnsafe<T>, other: crate::LvalueRefUnsafe<T>)
where
    T: MoveConstructibleUnsafe + MoveAssignableUnsafe + DestructibleUnsafe,
{
    let mut tmp = MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<T>,)>>::construct(
            tmp.as_mut_ptr(),
            (crate::RvalueRefUnsafe::bind(this.as_ptr()),),
        );
        MoveAssignableUnsafe::move_assign(this, crate::RvalueRefUnsafe::bind(other.as_ptr()));
        MoveAssignableUnsafe::move_assign(other, crate::RvalueRefUnsafe::bind(tmp.as_mut_ptr()));
        T::destroy(crate::LvalueRefUnsafe::bind(tmp.as_mut_ptr()));
    }
}
