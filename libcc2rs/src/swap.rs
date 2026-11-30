// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// cpp_move!(p), or cpp_move_unsafe!(p), constructs a value from the one that
// p points to as C++ does with T(std::move(*p)): with the move constructor
// (MoveConstructible), or else with the copy constructor (Clone), as picked
// by autoref specialization. Destroy destroys a temporary with its destructor,
// if any (Destructible).

#![allow(private_bounds, clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::constructor::{MoveConstructible, MoveConstructibleUnsafe};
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

pub fn pointer<T>(value: &Value<T>) -> Ptr<T> {
    <Value<T> as AsPointer<T>>::as_pointer(value)
}

fn move_constructed<T: ZeroInitialization + MoveConstructible>(src: &Ptr<T>) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    T::move_constructor(&pointer(&dst), src.clone());
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

unsafe fn move_constructed_unsafe<T: MoveConstructibleUnsafe>(src: *mut T) -> T {
    let mut dst = std::mem::MaybeUninit::<T>::uninit();
    unsafe {
        (*dst.as_mut_ptr()).move_constructor(src);
        dst.assume_init()
    }
}

pub struct Construct<'a, T>(pub &'a Ptr<T>);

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

impl<T: Clone + ByteRepr> ConstructCopy<T> for &&Construct<'_, T> {
    fn construct(self) -> T {
        self.0.read()
    }
}

impl<T> ConstructNone<T> for &Construct<'_, T> {
    fn construct(self) -> T {
        not_movable()
    }
}

pub struct Destroy<'a, T>(pub &'a Ptr<T>);

pub trait DestroyWithDtor {
    fn destroy(self);
}

pub trait DestroyNone {
    fn destroy(self);
}

impl<T: Destructible> DestroyWithDtor for &&Destroy<'_, T> {
    fn destroy(self) {
        T::destroy(self.0.clone())
    }
}

impl<T> DestroyNone for &Destroy<'_, T> {
    fn destroy(self) {}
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

impl<T: Clone> ConstructCopyUnsafe<T> for &&ConstructUnsafe<T> {
    unsafe fn construct(self) -> T {
        unsafe { (*self.0).clone() }
    }
}

impl<T> ConstructNoneUnsafe<T> for &ConstructUnsafe<T> {
    unsafe fn construct(self) -> T {
        not_movable()
    }
}

pub struct DestroyUnsafe<T>(pub *mut T);

pub trait DestroyWithDtorUnsafe {
    unsafe fn destroy(self);
}

pub trait DestroyNoneUnsafe {
    unsafe fn destroy(self);
}

impl<T: DestructibleUnsafe> DestroyWithDtorUnsafe for &&DestroyUnsafe<T> {
    unsafe fn destroy(self) {
        unsafe { T::destroy(self.0) }
    }
}

impl<T> DestroyNoneUnsafe for &DestroyUnsafe<T> {
    unsafe fn destroy(self) {}
}
