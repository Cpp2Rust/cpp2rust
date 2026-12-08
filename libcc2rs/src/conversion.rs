// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::rc::Ptr;
use crate::reference::{Cv, CvUnsafe, LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe};

pub trait Constructor<Args>: Sized {
    fn constructor(this: Ptr<Self>, args: Args);
}

pub trait ConstructorUnsafe<Args>: Sized {
    /// # Safety
    /// `self` is storage for an object, and `args` refer to live objects.
    unsafe fn constructor(this: *mut Self, args: Args);
}

// The requirements of generic rules that C++ meets by overload resolution,
// which the converter resolves for the types of each translated call, as
// Sema does. A rule that needs one bounds a generic by it and calls its
// method; the converter replaces the call with the code of the
// initialization, or of the assignment, that C++ does. The bound says the
// arguments: `LvalueRef<U>`, `LvalueRef<Const<U>>`, `RvalueRef<U>` and
// `RvalueRef<Const<U>>` are an lvalue or an xvalue of type `[const] U`, as
// `std::declval` gives, which the call passes as pointers to the objects.
// These traits have no impls, and their methods are never called.

// The pointer that an argument is passed as.
pub trait Argument {
    type Pointer;
}

impl<T: Cv> Argument for LvalueRef<T> {
    type Pointer = Ptr<T::Object>;
}

impl<T: Cv> Argument for RvalueRef<T> {
    type Pointer = Ptr<T::Object>;
}

pub trait ArgumentUnsafe {
    type Pointer;
}

impl<T: CvUnsafe> ArgumentUnsafe for LvalueRefUnsafe<T> {
    type Pointer = T::Pointer;
}

impl<T: CvUnsafe> ArgumentUnsafe for RvalueRefUnsafe<T> {
    type Pointer = T::Pointer;
}

// The pointers that a tuple of arguments is passed as.
pub trait Arguments {
    type Pointers;
}

pub trait ArgumentsUnsafe {
    type Pointers;
}

macro_rules! arguments {
    ($($name:ident),*) => {
        impl<$($name: Argument),*> Arguments for ($($name,)*) {
            type Pointers = ($($name::Pointer,)*);
        }

        impl<$($name: ArgumentUnsafe),*> ArgumentsUnsafe for ($($name,)*) {
            type Pointers = ($($name::Pointer,)*);
        }
    };
}

arguments!();
arguments!(A);
arguments!(A, B);
arguments!(A, B, C);
arguments!(A, B, C, D);
arguments!(A, B, C, D, E);
arguments!(A, B, C, D, E, F);

// std::constructible_from<T, Args...>: `T::construct(this, (args,...))`
// direct-initializes the object that `this` points to from `args`.
pub trait ConstructibleFrom<Args: Arguments>: Sized {
    fn construct(this: Ptr<Self>, args: Args::Pointers);
}

pub trait ConstructibleFromUnsafe<Args: ArgumentsUnsafe>: Sized {
    /// # Safety
    /// `this` is storage for an object, and `args` point to live objects.
    unsafe fn construct(this: *mut Self, args: Args::Pointers);
}

// std::assignable_from<T &, Rhs>: `T::assign_from(this, rhs)` assigns `rhs`
// to the object that `this` points to.
pub trait AssignableFrom<Rhs: Argument>: Sized {
    fn assign_from(this: Ptr<Self>, rhs: Rhs::Pointer);
}

pub trait AssignableFromUnsafe<Rhs: ArgumentUnsafe>: Sized {
    /// # Safety
    /// `this` and `rhs` point to live objects.
    unsafe fn assign_from(this: *mut Self, rhs: Rhs::Pointer);
}

#[macro_export]
macro_rules! cpp_type {
    ($cpp:literal, $rust:ty) => {
        $rust
    };
}
