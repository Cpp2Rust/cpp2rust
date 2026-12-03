// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The lifetime of a C++ object: construction picks its constructor from its
// source as C++ overload resolution does, assignment picks its operator= the
// same way, and a local object is destroyed at the end of its scope.
//
//     object!(a, Buffer(4));                        // Buffer a(4);
//     object!(a, Buffer::construct_2(4, 5));        // an overload of many
//     object!(b, Buffer, a.as_pointer());           // Buffer b = a;
//     object!(c, Buffer, Moved(b.as_pointer()));    // Buffer c = std::move(b);
//     object!(d, Buffer);                           // Buffer d;
//     object!(e, Buffer, |e| make(Ptr::clone(e)));  // Buffer e = make();
//
// The last form constructs the object in any other way, from a reference to
// its storage (&Ptr<T>). Assignment (libcc2rs-macros):
//
//     assign!(d = a);          // d = a;
//     assign!(d = Moved(a));   // d = std::move(a);
//     assign!(*p = a);         // *p = a;
//
// object_unsafe! and assign_unsafe! are the same in the unsafe model, whose
// object sources are references or raw pointers (`&a`, `Moved(&mut a)`), and
// whose storage is &mut T.

#![allow(private_bounds, clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::capture::{
    Destructible, DestructibleUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe,
};
use crate::constructor::{
    CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe,
    MoveAssignable, MoveAssignableUnsafe, MoveConstructible, MoveConstructibleUnsafe,
};
use crate::initialization::ZeroInitialization;
use crate::rc::{AsPointer, Ptr, Value};

// The C++ std::move of a source: construction and assignment from it use the
// move constructor and the move operator=.
pub struct Moved<P>(pub P);

// Construction of *self from src, in the refcount model: copy from a Ptr<T>,
// move from a Moved<Ptr<T>>.
pub trait ConstructFrom<S> {
    fn construct_from(self, src: S);
}

impl<T: CopyConstructible> ConstructFrom<Ptr<T>> for Ptr<T> {
    #[inline(always)]
    fn construct_from(self, src: Ptr<T>) {
        T::copy_constructor(self, src)
    }
}

impl<T: MoveConstructible> ConstructFrom<Moved<Ptr<T>>> for Ptr<T> {
    #[inline(always)]
    fn construct_from(self, src: Moved<Ptr<T>>) {
        T::move_constructor(self, src.0)
    }
}

// The C++ operator= of *self from src, in the refcount model.
pub trait AssignFrom<S>: Sized {
    fn assign_from(self, src: S) -> Self;
}

impl<T: CopyAssignable> AssignFrom<Ptr<T>> for Ptr<T> {
    #[inline(always)]
    fn assign_from(self, src: Ptr<T>) -> Ptr<T> {
        T::copy_assign(self, src)
    }
}

impl<T: MoveAssignable> AssignFrom<Moved<Ptr<T>>> for Ptr<T> {
    #[inline(always)]
    fn assign_from(self, src: Moved<Ptr<T>>) -> Ptr<T> {
        T::move_assign(self, src.0)
    }
}

// Construction of self from src, in the unsafe model: copy from a reference or
// a raw pointer, move from a Moved one.
pub trait ConstructFromUnsafe<S> {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn construct_from(this: *mut Self, src: S);
}

// The C++ operator= of self from src, in the unsafe model.
pub trait AssignFromUnsafe<S> {
    /// # Safety
    /// `src` must point to a live value.
    unsafe fn assign_from(this: *mut Self, src: S) -> *mut Self;
}

// The sources of the unsafe model: a reference or a raw pointer copies, and a
// Moved one moves.
macro_rules! unsafe_sources {
    ($($src:ty),*) => {$(
        impl<'a, T: CopyConstructibleUnsafe> ConstructFromUnsafe<$src> for T {
            #[inline(always)]
            unsafe fn construct_from(this: *mut Self, src: $src) {
                unsafe { T::copy_constructor(this, src) }
            }
        }

        impl<'a, T: CopyAssignableUnsafe> AssignFromUnsafe<$src> for T {
            #[inline(always)]
            unsafe fn assign_from(this: *mut Self, src: $src) -> *mut T {
                unsafe { T::copy_assign(this, src) }
            }
        }
    )*};
}

unsafe_sources!(&'a T, &'a mut T, *const T, *mut T);

macro_rules! unsafe_moved_sources {
    ($($src:ty),*) => {$(
        impl<'a, T: MoveConstructibleUnsafe> ConstructFromUnsafe<Moved<$src>> for T {
            #[inline(always)]
            unsafe fn construct_from(this: *mut Self, src: Moved<$src>) {
                unsafe { T::move_constructor(this, src.0) }
            }
        }

        impl<'a, T: MoveAssignableUnsafe> AssignFromUnsafe<Moved<$src>> for T {
            #[inline(always)]
            unsafe fn assign_from(this: *mut Self, src: Moved<$src>) -> *mut T {
                unsafe { T::move_assign(this, src.0) }
            }
        }
    )*};
}

unsafe_moved_sources!(&'a mut T, *mut T);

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
    ($name:ident, $ty:ty, $src:expr) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        $crate::ConstructFrom::construct_from(
            $crate::AsPointer::<$ty>::as_pointer(&$name),
            $src,
        );
        $crate::object!(@guard $name);
    };
    ($name:ident, $ty:ty) => {
        let $name: $crate::Value<$ty> = $crate::__object::storage::<$ty>();
        $crate::DefaultConstructible::default_constructor(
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
    ($name:ident, $ty:ty, $src:expr) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            $crate::ConstructFromUnsafe::construct_from(&raw mut $name, $src)
        };
        $crate::object_unsafe!(@guard $name);
    };
    ($name:ident, $ty:ty) => {
        let mut $name: $ty = <$ty as $crate::ZeroInitializationUnsafe>::zero_init();
        #[allow(unused_unsafe)]
        unsafe {
            $crate::DefaultConstructibleUnsafe::default_constructor(&raw mut $name)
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
