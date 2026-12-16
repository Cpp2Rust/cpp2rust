// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// cpp_move!(p), or cpp_move_unsafe!(p), constructs a value from the one that
// p points to as C++ does with T(std::move(*p)): with the move constructor
// (MoveConstructible), or else with the copy constructor (Clone), as picked
// by autoref specialization.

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
use crate::reinterpret::ByteRepr;

#[macro_export]
macro_rules! cpp_move {
    ($p:expr) => {{
        #[allow(unused_imports)]
        use $crate::__swap::{ConstructCopy, ConstructMove, ConstructNone};
        (&&&$crate::__swap::Construct(&$p)).construct()
    }};
}

#[macro_export]
macro_rules! cpp_move_unsafe {
    ($p:expr) => {{
        #[allow(unused_imports)]
        use $crate::__swap::{ConstructCopyUnsafe, ConstructMoveUnsafe, ConstructNoneUnsafe};
        unsafe { (&&&$crate::__swap::ConstructUnsafe($p)).construct() }
    }};
}

#[cold]
#[inline(never)]
fn not_movable() -> ! {
    panic!("move of a type that can't be copied nor moved")
}

pub fn pointer<T: ByteRepr>(value: &Value<T>) -> Ptr<T> {
    <Value<T> as AsPointer<T>>::as_pointer(value)
}

pub fn move_constructed<T: ZeroInitialization + MoveConstructible>(src: &Ptr<T>) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Constructor<(crate::RvalueRef<T>,)>>::constructor(
        pointer(&dst),
        (crate::RvalueRef::bind(src.clone()),),
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// A copy of the value that src points to, by its copy constructor, which a
// type with Clone clones.
pub fn copy_constructed<T: ZeroInitialization + CopyConstructible>(src: Ptr<T>) -> T {
    T::copied(src)
}

pub(crate) fn copy_constructed_in_storage<T: ZeroInitialization + CopyConstructible>(
    src: Ptr<T>,
) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Constructor<(crate::LvalueRef<crate::Const<T>>,)>>::constructor(
        pointer(&dst),
        (crate::LvalueRef::bind(src),),
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

/// # Safety
/// `src` must point to a live value.
pub unsafe fn copy_constructed_unsafe<T: CopyConstructibleUnsafe>(src: *const T) -> T {
    let mut dst = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::LvalueRefUnsafe<crate::Const<T>>,)>>::constructor(
            &mut *dst.as_mut_ptr(),
            (crate::LvalueRefUnsafe::bind(src),),
        );
        dst.assume_init()
    }
}

pub unsafe fn move_constructed_unsafe<T: MoveConstructibleUnsafe>(src: *mut T) -> T {
    let mut dst = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<T>,)>>::constructor(
            &mut *dst.as_mut_ptr(),
            (crate::RvalueRefUnsafe::bind(src),),
        );
        dst.assume_init()
    }
}

pub struct Construct<'a, T: ByteRepr>(pub &'a Ptr<T>);

pub trait ConstructMove<T> {
    fn construct(self) -> T;
}

pub trait ConstructCopy<T> {
    fn construct(self) -> T;
}

pub trait ConstructNone<T> {
    fn construct(self) -> T;
}

impl<T: ZeroInitialization + MoveConstructible> ConstructMove<T> for &&&Construct<'_, T> {
    fn construct(self) -> T {
        move_constructed(self.0)
    }
}

impl<T: ZeroInitialization + CopyConstructible> ConstructCopy<T> for &&Construct<'_, T> {
    fn construct(self) -> T {
        copy_constructed(self.0.clone())
    }
}

impl<T: ByteRepr> ConstructNone<T> for &Construct<'_, T> {
    fn construct(self) -> T {
        not_movable()
    }
}

pub struct ConstructUnsafe<T>(pub *mut T);

pub trait ConstructMoveUnsafe<T> {
    unsafe fn construct(self) -> T;
}

pub trait ConstructCopyUnsafe<T> {
    unsafe fn construct(self) -> T;
}

pub trait ConstructNoneUnsafe<T> {
    unsafe fn construct(self) -> T;
}

impl<T: MoveConstructibleUnsafe> ConstructMoveUnsafe<T> for &&&ConstructUnsafe<T> {
    unsafe fn construct(self) -> T {
        unsafe { move_constructed_unsafe(self.0) }
    }
}

impl<T: CopyConstructibleUnsafe> ConstructCopyUnsafe<T> for &&ConstructUnsafe<T> {
    unsafe fn construct(self) -> T {
        unsafe { copy_constructed_unsafe(self.0) }
    }
}

impl<T> ConstructNoneUnsafe<T> for &ConstructUnsafe<T> {
    unsafe fn construct(self) -> T {
        not_movable()
    }
}

pub fn swap_by_move<T>(this: crate::LvalueRef<T>, other: crate::LvalueRef<T>)
where
    T: MoveConstructible + MoveAssignable + Destructible + ZeroInitialization,
{
    let this = this.as_pointer();
    let other = other.as_pointer();
    let storage: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    let tmp = AsPointer::<T>::as_pointer(&storage);
    <T as crate::Constructor<(crate::RvalueRef<T>,)>>::constructor(
        tmp.clone(),
        (crate::RvalueRef::bind(this.clone()),),
    );
    T::move_assign(this, crate::RvalueRef::bind(other.clone()));
    T::move_assign(other.clone(), crate::RvalueRef::bind(tmp.clone()));
    T::destroy(tmp.clone());
}

/// # Safety
/// `other` must point to a live value.
pub unsafe fn swap_by_move_unsafe<T>(
    this: crate::LvalueRefUnsafe<T>,
    other: crate::LvalueRefUnsafe<T>,
) where
    T: MoveConstructibleUnsafe + MoveAssignableUnsafe + DestructibleUnsafe,
{
    let this = this.as_ptr();
    let other = other.as_ptr();
    let mut tmp = MaybeUninit::<T>::uninit();
    unsafe {
        <T as crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<T>,)>>::constructor(
            tmp.as_mut_ptr(),
            (crate::RvalueRefUnsafe::bind(this),),
        );
        MoveAssignableUnsafe::move_assign(this, crate::RvalueRefUnsafe::bind(other));
        MoveAssignableUnsafe::move_assign(other, crate::RvalueRefUnsafe::bind(tmp.as_mut_ptr()));
        DestructibleUnsafe::destroy(tmp.as_mut_ptr());
    }
}
