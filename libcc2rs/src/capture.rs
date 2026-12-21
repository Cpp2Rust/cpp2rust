// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The copy and move constructors of the captures of lambda! and
// lambda_unsafe!, synthesized from the type of each capture. The macros call
// `(&&&Capture(..)).copy_capture()` (or `move_capture()`), and autoref
// specialization picks, among the impls below, the one with the most `&`s
// whose bounds the capture's type satisfies:
//   - a lambda (a FnPtr) is copied and moved with its own constructors;
//   - a type with a C++ move constructor (MoveConstructible) is moved with it;
//   - any other type is copied with Clone, also when it is moved, as C++
//     copies the types without a move constructor;
//   - a type that is not Clone is not copyable, and neither is the lambda,
//     so its copy constructor is unreachable.
// Likewise, the destructor of the lambda (`destroy_capture()`) destroys the
// captures that have a C++ destructor (Destructible), in reverse order.
// In the refcount model, a capture by value is a Value, which is copied
// into a new Value, and a capture by reference is a Ptr, which is copied.

#![allow(private_bounds, clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::constructor::{
    CopyConstructible, CopyConstructibleUnsafe, MoveConstructible, MoveConstructibleUnsafe,
};
use crate::fn_ptr::{FnPtr, FnSig};
use crate::initialization::ZeroInitialization;
use crate::rc::{AsPointer, DecayPointer, Ptr, Value};
use crate::reinterpret::ByteRepr;

// The C++ destructor of a type, in the refcount model.
pub trait Destructible: ByteRepr + Sized {
    fn destroy(this: crate::LvalueRef<Self>);
}

// The C++ destructor of a type, in the unsafe model.
pub trait DestructibleUnsafe: Sized {
    /// # Safety
    /// `self` must be a live value.
    unsafe fn destroy(this: crate::LvalueRefUnsafe<Self>);
}

pub trait TriviallyDestructible: Destructible {}

pub trait TriviallyDestructibleUnsafe: DestructibleUnsafe {}

impl<T: FnSig> Destructible for FnPtr<T> {
    fn destroy(this: crate::LvalueRef<Self>) {
        this.as_pointer().with(|f| f.destroy())
    }
}

impl<T: FnSig> TriviallyDestructible for FnPtr<T> {}

impl<T: FnSig> DestructibleUnsafe for FnPtr<T> {
    unsafe fn destroy(this: crate::LvalueRefUnsafe<Self>) {
        unsafe { FnPtr::destroy(&*this.as_ptr()) }
    }
}

impl<T: FnSig> TriviallyDestructibleUnsafe for FnPtr<T> {}

macro_rules! impl_destructible_unsafe_fn {
    ($($arg:ident),*) => {
        impl<R, $($arg),*> DestructibleUnsafe for Option<unsafe fn($($arg),*) -> R> {
            unsafe fn destroy(_this: crate::LvalueRefUnsafe<Self>) {}
        }
    };
}

impl_destructible_unsafe_fn!();
impl_destructible_unsafe_fn!(A0);
impl_destructible_unsafe_fn!(A0, A1);
impl_destructible_unsafe_fn!(A0, A1, A2);
impl_destructible_unsafe_fn!(A0, A1, A2, A3);
impl_destructible_unsafe_fn!(A0, A1, A2, A3, A4);
impl_destructible_unsafe_fn!(A0, A1, A2, A3, A4, A5);
impl_destructible_unsafe_fn!(A0, A1, A2, A3, A4, A5, A6);
impl_destructible_unsafe_fn!(A0, A1, A2, A3, A4, A5, A6, A7);

impl<T: Destructible + ByteRepr> Destructible for Box<[T]> {
    fn destroy(this: crate::LvalueRef<Self>) {
        let elems = this.as_pointer().decay();
        for i in (0..elems.len()).rev() {
            T::destroy(crate::LvalueRef::bind(elems.offset(i)));
        }
    }
}

impl<T: TriviallyDestructible + ByteRepr> TriviallyDestructible for Box<[T]> {}

impl<T: DestructibleUnsafe, const N: usize> DestructibleUnsafe for [T; N] {
    unsafe fn destroy(this: crate::LvalueRefUnsafe<Self>) {
        let elems = this.as_ptr() as *mut T;
        for i in (0..N).rev() {
            unsafe { T::destroy(crate::LvalueRefUnsafe::bind(elems.add(i))) }
        }
    }
}

impl<T: TriviallyDestructibleUnsafe, const N: usize> TriviallyDestructibleUnsafe for [T; N] {}

// A capture of lambda!, which holds a Value or a Ptr.
pub struct Capture<'a, T>(pub &'a T);

pub trait CopyLambda<T> {
    fn copy_capture(&self) -> T;
}

impl<S: FnSig> CopyLambda<Value<FnPtr<S>>> for &&&Capture<'_, Value<FnPtr<S>>> {
    fn copy_capture(&self) -> Value<FnPtr<S>> {
        let dst: Value<FnPtr<S>> = Rc::new(RefCell::new(FnPtr::zero_init()));
        <FnPtr<S> as crate::Constructor<(crate::LvalueRef<crate::Const<FnPtr<S>>>,)>>::construct(
            AsPointer::<FnPtr<S>>::as_pointer(&dst),
            (crate::LvalueRef::bind(AsPointer::<FnPtr<S>>::as_pointer(
                self.0,
            )),),
        );
        dst
    }
}

pub trait CopyClone<T> {
    fn copy_capture(&self) -> T;
}

impl<T: Clone> CopyClone<Value<T>> for &&Capture<'_, Value<T>> {
    fn copy_capture(&self) -> Value<T> {
        Rc::new(RefCell::new(self.0.borrow().clone()))
    }
}

impl<T: ByteRepr> CopyClone<Ptr<T>> for &&Capture<'_, Ptr<T>> {
    fn copy_capture(&self) -> Ptr<T> {
        self.0.clone()
    }
}

// A type without Clone is copied by its copy constructor.
pub trait CopyCtor<T> {
    fn copy_capture(&self) -> T;
}

impl<T: ZeroInitialization + CopyConstructible> CopyCtor<Value<T>> for &Capture<'_, Value<T>> {
    fn copy_capture(&self) -> Value<T> {
        let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
        <T as crate::Constructor<(crate::LvalueRef<crate::Const<T>>,)>>::construct(
            AsPointer::<T>::as_pointer(&dst),
            (crate::LvalueRef::bind(AsPointer::<T>::as_pointer(self.0)),),
        );
        dst
    }
}

pub trait CopyNone<T> {
    fn copy_capture(&self) -> T;
}

impl<T> CopyNone<T> for Capture<'_, T> {
    fn copy_capture(&self) -> T {
        unreachable!("the lambda has no copy constructor")
    }
}

pub trait MoveWithCtor<T> {
    fn move_capture(&self) -> T;
}

impl<T: ZeroInitialization + MoveConstructible> MoveWithCtor<Value<T>> for &&Capture<'_, Value<T>> {
    fn move_capture(&self) -> Value<T> {
        let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
        <T as crate::Constructor<(crate::RvalueRef<T>,)>>::construct(
            AsPointer::<T>::as_pointer(&dst),
            (crate::RvalueRef::bind(AsPointer::<T>::as_pointer(self.0)),),
        );
        dst
    }
}

pub trait MoveClone<T> {
    fn move_capture(&self) -> T;
}

impl<T: Clone> MoveClone<Value<T>> for &Capture<'_, Value<T>> {
    fn move_capture(&self) -> Value<T> {
        Rc::new(RefCell::new(self.0.borrow().clone()))
    }
}

impl<T: ByteRepr> MoveClone<Ptr<T>> for &Capture<'_, Ptr<T>> {
    fn move_capture(&self) -> Ptr<T> {
        self.0.clone()
    }
}

pub trait MoveNone<T> {
    fn move_capture(&self) -> T;
}

impl<T> MoveNone<T> for Capture<'_, T> {
    fn move_capture(&self) -> T {
        unreachable!("the lambda has no move constructor")
    }
}

pub trait DestroyElems {
    fn destroy_capture(&self);
}

impl<T: Destructible> DestroyElems for &&Capture<'_, Value<Box<[T]>>> {
    fn destroy_capture(&self) {
        let p: Ptr<T> = self.0.decay();
        for i in (0..self.0.borrow().len()).rev() {
            T::destroy(crate::LvalueRef::bind(p.offset(i)));
        }
    }
}

pub trait DestroyWithDtor {
    fn destroy_capture(&self);
}

impl<T: Destructible> DestroyWithDtor for &Capture<'_, Value<T>> {
    fn destroy_capture(&self) {
        T::destroy(crate::LvalueRef::bind(AsPointer::<T>::as_pointer(self.0)))
    }
}

pub trait DestroyNone {
    fn destroy_capture(&self);
}

impl<T> DestroyNone for Capture<'_, T> {
    fn destroy_capture(&self) {}
}

// A capture of lambda_unsafe!. Its methods are unsafe because they read
// through its pointer, which must point to the capture.
pub struct CaptureUnsafe<T>(pub *mut T);

pub trait CopyLambdaUnsafe<T> {
    unsafe fn copy_capture(&self) -> T;
}

impl<S: FnSig> CopyLambdaUnsafe<FnPtr<S>> for &&&CaptureUnsafe<FnPtr<S>> {
    unsafe fn copy_capture(&self) -> FnPtr<S> {
        let mut dst = std::mem::MaybeUninit::<FnPtr<S>>::uninit();
        unsafe {
            <FnPtr<S> as crate::ConstructorUnsafe<(
                crate::LvalueRefUnsafe<crate::Const<FnPtr<S>>>,
            )>>::construct(
                &mut *dst.as_mut_ptr(),
                (crate::LvalueRefUnsafe::bind(self.0),),
            );
            dst.assume_init()
        }
    }
}

pub trait CopyCloneUnsafe<T> {
    unsafe fn copy_capture(&self) -> T;
}

impl<T: Clone> CopyCloneUnsafe<T> for &&CaptureUnsafe<T> {
    unsafe fn copy_capture(&self) -> T {
        unsafe { (*self.0).clone() }
    }
}

pub trait CopyCtorUnsafe<T> {
    unsafe fn copy_capture(&self) -> T;
}

impl<T: CopyConstructibleUnsafe> CopyCtorUnsafe<T> for &CaptureUnsafe<T> {
    unsafe fn copy_capture(&self) -> T {
        let mut dst = std::mem::MaybeUninit::<T>::uninit();
        unsafe {
            <T as crate::ConstructorUnsafe<(crate::LvalueRefUnsafe<crate::Const<T>>,)>>::construct(
                &mut *dst.as_mut_ptr(),
                (crate::LvalueRefUnsafe::bind(self.0),),
            );
            dst.assume_init()
        }
    }
}

pub trait CopyNoneUnsafe<T> {
    unsafe fn copy_capture(&self) -> T;
}

impl<T> CopyNoneUnsafe<T> for CaptureUnsafe<T> {
    unsafe fn copy_capture(&self) -> T {
        unreachable!("the lambda has no copy constructor")
    }
}

pub trait MoveWithCtorUnsafe<T> {
    unsafe fn move_capture(&self) -> T;
}

impl<T: MoveConstructibleUnsafe> MoveWithCtorUnsafe<T> for &&CaptureUnsafe<T> {
    unsafe fn move_capture(&self) -> T {
        let mut dst = std::mem::MaybeUninit::<T>::uninit();
        unsafe {
            <T as crate::ConstructorUnsafe<(crate::RvalueRefUnsafe<T>,)>>::construct(
                &mut *dst.as_mut_ptr(),
                (crate::RvalueRefUnsafe::bind(self.0),),
            );
            dst.assume_init()
        }
    }
}

pub trait MoveCloneUnsafe<T> {
    unsafe fn move_capture(&self) -> T;
}

impl<T: Clone> MoveCloneUnsafe<T> for &CaptureUnsafe<T> {
    unsafe fn move_capture(&self) -> T {
        unsafe { (*self.0).clone() }
    }
}

pub trait MoveNoneUnsafe<T> {
    unsafe fn move_capture(&self) -> T;
}

impl<T> MoveNoneUnsafe<T> for CaptureUnsafe<T> {
    unsafe fn move_capture(&self) -> T {
        unreachable!("the lambda has no move constructor")
    }
}

pub trait DestroyWithDtorUnsafe {
    unsafe fn destroy_capture(&self);
}

impl<T: DestructibleUnsafe> DestroyWithDtorUnsafe for &CaptureUnsafe<T> {
    unsafe fn destroy_capture(&self) {
        unsafe { T::destroy(crate::LvalueRefUnsafe::bind(self.0)) }
    }
}

pub trait DestroyNoneUnsafe {
    unsafe fn destroy_capture(&self);
}

impl<T> DestroyNoneUnsafe for CaptureUnsafe<T> {
    unsafe fn destroy_capture(&self) {}
}
