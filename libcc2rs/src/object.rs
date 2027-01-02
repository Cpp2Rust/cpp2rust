// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The lifetime of a C++ object: construction picks its constructor from its
// source as C++ overload resolution does, assignment picks its operator= the
// same way, and a local object is destroyed at the end of its scope.
//
//     object!(a, Buffer(4));                        // Buffer a(4);
//     object!(a, Buffer::construct_2(4, 5));        // an overload of many
//     object!(b, Buffer::constructor_3(LvalueRef::bind(a.as_pointer())));  // Buffer b = a;
//     object!(e, Buffer, |e| make(Ptr::clone(e)));  // Buffer e = make();
//
// The last form constructs the object in any other way, from a reference to
// its storage (&Ptr<T>). An object that no pointer is made to is not stored in
// a Value:
//
//     object!(mut v, CxxVector<i32>, |v| CxxVector::construct(v, ()));
//
// Assignment (libcc2rs-macros):
//
//     assign!(d = a);          // d = a;
//     assign!(d = RvalueRef(a));  // d = std::move(a);
//     assign!(*p = a);         // *p = a;
//
// object_unsafe! and assign_unsafe! are the same in the unsafe model, whose
// object sources are LvalueRefUnsafe::bind(&a) and RvalueRefUnsafe::bind(&mut a),
// and whose storage is &mut T.

#![allow(private_bounds, clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::initialization::ZeroInitialization;
use crate::rc::{AsPointer, Ptr, Value};
use crate::reference::LvalueRefUnsafe;
use crate::reinterpret::ByteRepr;

// The pointer to an object of the assign! macro: a variable (Value) or a
// reference (Ptr) to it.
pub trait ObjectPtr<T: ByteRepr> {
    fn object_ptr(&self) -> Ptr<T>;
}

impl<T: ByteRepr> ObjectPtr<T> for Value<T> {
    #[inline(always)]
    fn object_ptr(&self) -> Ptr<T> {
        self.as_pointer()
    }
}

impl<T: ByteRepr> ObjectPtr<T> for Ptr<T> {
    #[inline(always)]
    fn object_ptr(&self) -> Ptr<T> {
        self.clone()
    }
}

#[inline(always)]
pub fn storage<T: ZeroInitialization>() -> Value<T> {
    Rc::new(RefCell::new(T::zero_init()))
}

// What gives access to an object for as long as a function runs: a borrow of an
// object that no pointer is made to, or a pointer or reference to it, which is
// then only borrowed during each access, since the program may access it too.
pub trait ObjectAccess<T> {
    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R;
    fn with_mut<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R;
}

// As ObjectAccess, in the unsafe model.
pub trait ObjectAccessUnsafe<T> {
    fn into_ptr(self) -> *mut T;
}

impl<T: LocalObject> ObjectAccess<T> for &mut Local<T> {
    #[inline]
    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        f(&self.0)
    }

    #[inline]
    fn with_mut<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R {
        f(&mut self.0)
    }
}

impl<T: ByteRepr> ObjectAccess<T> for Ptr<T> {
    #[inline]
    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        Ptr::with(self, f)
    }

    #[inline]
    fn with_mut<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R {
        Ptr::with_mut(self, f)
    }
}

impl<T> ObjectAccessUnsafe<T> for &mut T {
    #[inline]
    fn into_ptr(self) -> *mut T {
        self
    }
}

impl<T> ObjectAccessUnsafe<T> for LvalueRefUnsafe<T> {
    #[inline]
    fn into_ptr(self) -> *mut T {
        self.as_ptr()
    }
}

// The types whose constructors and destructor only need access to the object.
pub trait LocalObject: Sized {
    fn destroy_in(this: &mut impl ObjectAccess<Self>);
}

pub trait ConstructIn<Args>: Sized {
    fn construct_in(this: &mut impl ObjectAccess<Self>, args: Args);
}

// A local object that isn't stored in a Value. It is destroyed at the end of
// its scope.
pub struct Local<T: LocalObject>(T);

impl<T: LocalObject + ZeroInitialization> Local<T> {
    // The storage of the object, to construct it in.
    #[inline]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(T::zero_init())
    }
}

impl<T: LocalObject> std::ops::Deref for Local<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: LocalObject> Drop for Local<T> {
    #[inline]
    fn drop(&mut self) {
        let mut this = self;
        T::destroy_in(&mut this)
    }
}

// The destructor call at the end of the scope of a local object.
pub struct DestroyGuard<'a, T: Destructible>(&'a Value<T>);

impl<'a, T: Destructible> DestroyGuard<'a, T> {
    #[inline(always)]
    pub fn new(object: &'a Value<T>) -> Self {
        Self(object)
    }
}

impl<T: Destructible> Drop for DestroyGuard<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        T::destroy(crate::LvalueRef::bind(self.0.as_pointer()))
    }
}

pub struct DestroyGuardUnsafe<T: DestructibleUnsafe>(*mut T);

impl<T: DestructibleUnsafe> DestroyGuardUnsafe<T> {
    #[inline(always)]
    pub fn new(object: *mut T) -> Self {
        Self(object)
    }
}

impl<T: DestructibleUnsafe> Drop for DestroyGuardUnsafe<T> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { T::destroy(crate::LvalueRefUnsafe::bind(self.0)) }
    }
}

#[macro_export]
macro_rules! object {
    ($name:ident, $ty:ident :: $ctor:ident ($($arg:expr),* $(,)?)) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        $ty::$ctor($crate::AsPointer::<$ty>::as_pointer(&$name), $($arg),*);
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ident ($($arg:expr),* $(,)?)) => {
        $crate::object!($name, $ty::construct($($arg),*));
    };
    (mut $name:ident, $ty:ty, |$this:ident| $init:expr) => {
        let mut $name = $crate::Local::<$ty>::new();
        {
            let $this = &mut $name;
            $init;
        }
    };
    ($name:ident, $ty:ty, |$this:ident| $init:expr) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        {
            let $this: $crate::Ptr<$ty> = $crate::AsPointer::<$ty>::as_pointer(&$name);
            $init;
        }
        $crate::object!(@guard $name);
    };
    (@guard $name:ident) => {
        let _dtor = $crate::__object::DestroyGuard::new(&$name);
    };
}

#[macro_export]
macro_rules! object_unsafe {
    ($name:ident, $ty:ident :: $ctor:ident ($($arg:expr),* $(,)?)) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            <$ty>::$ctor(&raw mut $name, $($arg),*)
        };
        $crate::object_unsafe!(@guard $name);
    };
    ($name:ident, $ty:ident ($($arg:expr),* $(,)?)) => {
        $crate::object_unsafe!($name, $ty::construct($($arg),*));
    };
    ($name:ident, $ty:ty, |$this:ident| $init:expr) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        {
            let $this: *mut $ty = &raw mut $name;
            $init;
        }
        $crate::object_unsafe!(@guard $name);
    };
    (@guard $name:ident) => {
        let _dtor = $crate::__object::DestroyGuardUnsafe::new(&raw mut $name);
    };
}
