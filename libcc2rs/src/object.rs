// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The lifetime of a C++ object: construction picks its constructor from its
// source as C++ overload resolution does, assignment picks its operator= the
// same way, and a local object is destroyed at the end of its scope.
//
//     object!(a, Buffer(4));                        // Buffer a(4);
//     object!(a, Buffer::construct_2(4, 5));        // an overload of many
//     object!(b, Buffer, LvalueRef::bind(a.as_pointer()));  // Buffer b = a;
//     object!(c, Buffer, RvalueRef::bind(b.as_pointer()));  // Buffer c = std::move(b);
//     object!(d, Buffer);                           // Buffer d;
//     object!(e, Buffer, |e| make(Ptr::clone(e)));  // Buffer e = make();
//
// The last form constructs the object in any other way, from a reference to
// its storage (&Ptr<T>). Assignment (libcc2rs-macros):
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
    ($name:ident, $ty:ty, |$this:ident| $init:expr) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        {
            let $this: $crate::Ptr<$ty> = $crate::AsPointer::<$ty>::as_pointer(&$name);
            $init;
        }
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ty, LvalueRef::bind($src:expr)) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        <$ty as $crate::Constructor<($crate::LvalueRef<$crate::Const<$ty>>,)>>::construct(
            $crate::AsPointer::<$ty>::as_pointer(&$name),
            ($crate::LvalueRef::bind($src),),
        );
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ty, RvalueRef::bind($src:expr)) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        <$ty as $crate::Constructor<($crate::RvalueRef<$ty>,)>>::construct(
            $crate::AsPointer::<$ty>::as_pointer(&$name),
            ($crate::RvalueRef::bind($src),),
        );
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ty) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        <$ty as $crate::Constructor<()>>::construct(
            $crate::AsPointer::<$ty>::as_pointer(&$name),
            (),
        );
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
    ($name:ident, $ty:ty, LvalueRef::bind($src:expr)) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            <$ty as $crate::ConstructorUnsafe<($crate::LvalueRefUnsafe<$crate::Const<$ty>>,)>>::construct(
                &raw mut $name,
                ($crate::LvalueRefUnsafe::bind::<$ty>($src),),
            )
        };
        $crate::object_unsafe!(@guard $name);
    };
    ($name:ident, $ty:ty, RvalueRef::bind($src:expr)) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            <$ty as $crate::ConstructorUnsafe<($crate::RvalueRefUnsafe<$ty>,)>>::construct(
                &raw mut $name,
                ($crate::RvalueRefUnsafe::bind::<$ty>($src),),
            )
        };
        $crate::object_unsafe!(@guard $name);
    };
    ($name:ident, $ty:ty) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            <$ty as $crate::ConstructorUnsafe<()>>::construct(
                &raw mut $name,
                (),
            )
        };
        $crate::object_unsafe!(@guard $name);
    };
    (@guard $name:ident) => {
        let _dtor = $crate::__object::DestroyGuardUnsafe::new(&raw mut $name);
    };
}
