// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// cpp_move!(p), or cpp_move_unsafe!(p), constructs a value from the one that
// p points to as C++ does with T(std::move(*p)): with the move constructor
// (MoveConstructible), or else with the copy constructor (CopyConstructible),
// as picked by autoref specialization.

#![allow(private_bounds, clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::mem::MaybeUninit;
use std::rc::Rc;

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::constructor::{
    CopyConstructible, CopyConstructibleUnsafe, Cpp17EmplaceConstructible,
    Cpp17EmplaceConstructibleUnsafe, MoveAssignable, MoveAssignableUnsafe, MoveConstructible,
    MoveConstructibleUnsafe,
};
use crate::initialization::{ZeroInitialization, ZeroInitializationUnsafe};
use crate::rc::{AsPointer, Ptr, Value};
use crate::reinterpret::ByteRepr;
use crate::{CxxAllocator, CxxAllocatorUnsafe};

#[macro_export]
macro_rules! cpp_move {
    ($p:expr) => {{
        #[allow(unused_imports)]
        use $crate::__swap::{ConstructCopy, ConstructMove};
        (&&&$crate::__swap::Construct(&$p)).construct()
    }};
}

#[macro_export]
macro_rules! cpp_move_unsafe {
    ($p:expr) => {{
        #[allow(unused_imports)]
        use $crate::__swap::{ConstructCopyUnsafe, ConstructMoveUnsafe};
        unsafe { (&&&$crate::__swap::ConstructUnsafe($p)).construct() }
    }};
}

pub fn pointer<T: ByteRepr>(value: &Value<T>) -> Ptr<T> {
    <Value<T> as AsPointer<T>>::as_pointer(value)
}

pub fn move_constructed<T: ZeroInitialization + MoveConstructible>(src: &Ptr<T>) -> T {
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Constructor<(crate::RvalueRef<T>,)>>::construct(
        pointer(&dst),
        (crate::RvalueRef::bind(src.clone()),),
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// TODO: remove me.
// A value constructed from forwarded arguments.
pub fn emplace_constructed<T, I, Args>(args: Args) -> T
where
    T: Cpp17EmplaceConstructible<CxxAllocator<T>, Args, I> + ZeroInitialization,
{
    let alloc: Value<CxxAllocator<T>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as Cpp17EmplaceConstructible<CxxAllocator<T>, Args, I>>::emplace_construct(
        crate::LvalueRef::bind(pointer(&alloc)),
        pointer(&dst),
        args,
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// TODO: remove me.
/// # Safety
/// `args` refer to live objects.
pub unsafe fn emplace_constructed_unsafe<T, I, Args>(args: Args) -> T
where
    T: Cpp17EmplaceConstructibleUnsafe<CxxAllocatorUnsafe<T>, Args, I> + ZeroInitializationUnsafe,
{
    unsafe {
        let mut alloc = CxxAllocatorUnsafe::<T>::zero_init();
        let mut dst = MaybeUninit::<T>::new(T::zero_init());
        <T as Cpp17EmplaceConstructibleUnsafe<CxxAllocatorUnsafe<T>, Args, I>>::emplace_construct(
            crate::LvalueRefUnsafe::bind(&raw mut alloc),
            dst.as_mut_ptr(),
            args,
        );
        dst.assume_init()
    }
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
    <T as crate::Constructor<(crate::LvalueRef<crate::Const<T>>,)>>::construct(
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
        <T as crate::ConstructorUnsafe<(crate::LvalueRefUnsafe<crate::Const<T>>,)>>::construct(
            &mut *dst.as_mut_ptr(),
            (crate::LvalueRefUnsafe::bind(src),),
        );
        dst.assume_init()
    }
}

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

pub struct Construct<'a, T: ByteRepr>(pub &'a Ptr<T>);

pub trait ConstructMove<T> {
    fn construct(self) -> T;
}

pub trait ConstructCopy<T> {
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

pub struct ConstructUnsafe<T>(pub *mut T);

pub trait ConstructMoveUnsafe<T> {
    unsafe fn construct(self) -> T;
}

pub trait ConstructCopyUnsafe<T> {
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

pub fn swap<T>(this: crate::LvalueRef<T>, other: crate::LvalueRef<T>)
where
    T: MoveConstructible + MoveAssignable + Destructible + ZeroInitialization,
{
    let storage: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    let tmp = AsPointer::<T>::as_pointer(&storage);
    <T as crate::Constructor<(crate::RvalueRef<T>,)>>::construct(
        tmp.clone(),
        (crate::RvalueRef::bind(this.as_pointer()),),
    );
    T::move_assign(this, crate::RvalueRef::bind(other.as_pointer()));
    T::move_assign(other, crate::RvalueRef::bind(tmp.clone()));
    T::destroy(crate::LvalueRef::bind(tmp.clone()));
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
