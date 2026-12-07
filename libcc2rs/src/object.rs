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

use crate::capture::{
    Destructible, DestructibleUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe,
};
use crate::initialization::ZeroInitialization;
use crate::rc::{AsPointer, Ptr, Value};

// The pointer to an object of the assign! macro: a variable (Value) or a
// reference (Ptr) to it.
pub trait ObjectPtr<T> {
    fn object_ptr(&self) -> Ptr<T>;
}

impl<T> ObjectPtr<T> for Value<T> {
    #[inline(always)]
    fn object_ptr(&self) -> Ptr<T> {
        self.as_pointer()
    }
}

impl<T> ObjectPtr<T> for Ptr<T> {
    #[inline(always)]
    fn object_ptr(&self) -> Ptr<T> {
        self.clone()
    }
}

#[inline(always)]
pub fn storage<T: ZeroInitialization>() -> Value<T> {
    Rc::new(RefCell::new(T::zero_init()))
}

// The destructor call at the end of the scope of a local object, if its type
// has a destructor that does something, picked by autoref specialization.
pub struct Local<'a, T>(pub &'a Value<T>);

pub struct DestroyGuard<'a, T: Destructible>(&'a Value<T>);

impl<T: Destructible> Drop for DestroyGuard<'_, T> {
    #[inline(always)]
    fn drop(&mut self) {
        T::destroy(self.0.as_pointer())
    }
}

pub trait GuardTrivial {
    #[inline(always)]
    fn guard(&self) {}
}

impl<T: TriviallyDestructible> GuardTrivial for &&Local<'_, T> {}

pub trait GuardDestroy<'a, T: Destructible> {
    fn guard(&self) -> DestroyGuard<'a, T>;
}

impl<'a, T: Destructible> GuardDestroy<'a, T> for &Local<'a, T> {
    #[inline(always)]
    fn guard(&self) -> DestroyGuard<'a, T> {
        DestroyGuard(self.0)
    }
}

pub trait GuardNone {
    #[inline(always)]
    fn guard(&self) {}
}

impl<T> GuardNone for Local<'_, T> {}

pub struct LocalUnsafe<T>(pub *mut T);

pub struct DestroyGuardUnsafe<T: DestructibleUnsafe>(*mut T);

impl<T: DestructibleUnsafe> Drop for DestroyGuardUnsafe<T> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { DestructibleUnsafe::destroy(self.0) }
    }
}

pub trait GuardTrivialUnsafe {
    #[inline(always)]
    fn guard(&self) {}
}

impl<T: TriviallyDestructibleUnsafe> GuardTrivialUnsafe for &&LocalUnsafe<T> {}

pub trait GuardDestroyUnsafe<T: DestructibleUnsafe> {
    fn guard(&self) -> DestroyGuardUnsafe<T>;
}

impl<T: DestructibleUnsafe> GuardDestroyUnsafe<T> for &LocalUnsafe<T> {
    #[inline(always)]
    fn guard(&self) -> DestroyGuardUnsafe<T> {
        DestroyGuardUnsafe(self.0)
    }
}

pub trait GuardNoneUnsafe {
    #[inline(always)]
    fn guard(&self) {}
}

impl<T> GuardNoneUnsafe for LocalUnsafe<T> {}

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
        <$ty as $crate::CopyConstructible>::copy_constructor(
            $crate::AsPointer::<$ty>::as_pointer(&$name),
            $crate::LvalueRef::bind($src),
        );
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ty, RvalueRef::bind($src:expr)) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        $crate::MoveConstructible::move_constructor(
            $crate::AsPointer::<$ty>::as_pointer(&$name),
            $crate::RvalueRef::bind($src),
        );
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ty) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        <$ty as $crate::DefaultConstructible>::default_constructor(
            $crate::AsPointer::<$ty>::as_pointer(&$name),
        );
        $crate::object!(@guard $name);
    };
    (@guard $name:ident) => {
        #[allow(unused_imports)]
        use $crate::__object::{GuardDestroy as _, GuardNone as _, GuardTrivial as _};
        let _dtor = (&&&$crate::__object::Local(&$name)).guard();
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
            <$ty as $crate::CopyConstructibleUnsafe>::copy_constructor(
                &raw mut $name,
                $crate::LvalueRefUnsafe::bind::<$ty>($src),
            )
        };
        $crate::object_unsafe!(@guard $name);
    };
    ($name:ident, $ty:ty, RvalueRef::bind($src:expr)) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            <$ty as $crate::MoveConstructibleUnsafe>::move_constructor(
                &raw mut $name,
                $crate::RvalueRefUnsafe::bind::<$ty>($src),
            )
        };
        $crate::object_unsafe!(@guard $name);
    };
    ($name:ident, $ty:ty) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            <$ty as $crate::DefaultConstructibleUnsafe>::default_constructor(&raw mut $name)
        };
        $crate::object_unsafe!(@guard $name);
    };
    (@guard $name:ident) => {
        #[allow(unused_imports)]
        use $crate::__object::{
            GuardDestroyUnsafe as _, GuardNoneUnsafe as _, GuardTrivialUnsafe as _,
        };
        let _dtor = (&&&$crate::__object::LocalUnsafe(&raw mut $name)).guard();
    };
}

// A C++ temporary object, constructed in place and destroyed at the end of the
// full-expression, which is the end of the Rust statement that it is in:
//
//     f(temporary!(Buffer::constructor_1(4)));  // f(Buffer(4));
//     f(temporary!(Buffer, |b| make(b)));       // f(make());
//
// It is a pointer to the object. The storage is a temporary of the scrutinee,
// and the destructor guard one of the result, which is created after the
// storage and so is dropped before it. A temporary must not be in a block, a
// match arm or a closure whose end comes before that of the full-expression.
#[macro_export]
macro_rules! temporary_unsafe {
    ($ty:ident :: $ctor:ident ($($arg:expr),* $(,)?)) => {
        $crate::temporary_unsafe!($ty, |__this| <$ty>::$ctor(__this, $($arg),*))
    };
    ($ty:ident ($($arg:expr),* $(,)?)) => {
        $crate::temporary_unsafe!($ty::construct($($arg),*))
    };
    ($ty:ty, |$this:ident| $init:expr) => {
        (match &mut <$ty as $crate::ZeroInitializationUnsafe>::zero_init() {
            __storage => {
                let $this: *mut $ty = __storage;
                #[allow(unused_unsafe)]
                unsafe {
                    $init
                };
                #[allow(unused_imports)]
                use $crate::__object::{
                    GuardDestroyUnsafe as _, GuardNoneUnsafe as _, GuardTrivialUnsafe as _,
                };
                ($this, (&&&$crate::__object::LocalUnsafe($this)).guard())
            }
        })
        .0
    };
}
